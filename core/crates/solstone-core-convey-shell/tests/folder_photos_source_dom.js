// SPDX-License-Identifier: AGPL-3.0-only
// Copyright (c) 2026 sol pbc

// End-to-end DOM tests for `/app/sources/folders/{folder_id}?device_cid=...`
// running on the shared selective-sync frame (`SolSelectiveSync`) under plain Node.
// Asserts state transitions, attributes, API requests, and i18n keys
// without pinning copy prose or styling tokens.

const assert = require('assert');
const fs = require('fs');
const path = require('path');
const vm = require('vm');
const { journalContext } = require('./journal_catalog_dom.js');

const NOW = Date.parse('2026-12-08T12:00:00Z');
const ZONE = 'America/Denver';

let cases = 0;
async function test(name, fn) {
  try {
    await fn();
    cases += 1;
  } catch (error) {
    error.message = `folder_photos_source_dom: ${name}: ${error.message}`;
    throw error;
  }
}

class Target {
  constructor() { this.listeners = new Map(); }
  addEventListener(type, fn) {
    const list = this.listeners.get(type) || [];
    if (!list.includes(fn)) list.push(fn);
    this.listeners.set(type, list);
  }
  removeEventListener(type, fn) {
    const list = this.listeners.get(type) || [];
    this.listeners.set(type, list.filter((f) => f !== fn));
  }
  fire(event) {
    for (const fn of [...(this.listeners.get(event.type) || [])]) fn.call(this, event);
  }
}

class TextNode {
  constructor(text) { this.nodeType = 3; this.data = String(text); this.parentNode = null; }
  get textContent() { return this.data; }
}

function simpleMatch(el, part) {
  const re = /([a-zA-Z][a-zA-Z0-9-]*)|#([\w-]+)|\.([\w-]+)|\[([\w-]+)(?:=["']?([^\]"']*)["']?)?\]|:(checked)/g;
  let m;
  let any = false;
  while ((m = re.exec(part))) {
    any = true;
    if (m[1] && el.tagName !== m[1].toUpperCase()) return false;
    if (m[2] && el.getAttribute('id') !== m[2]) return false;
    if (m[3] && !(el.getAttribute('class') || '').split(/\s+/).includes(m[3])) return false;
    if (m[4]) {
      if (!el.hasAttribute(m[4])) return false;
      if (m[5] !== undefined && el.getAttribute(m[4]) !== m[5]) return false;
    }
    if (m[6] === 'checked' && !el.checked) return false;
  }
  return any;
}

class Element extends Target {
  constructor(doc, tagName) {
    super();
    this.ownerDocument = doc;
    this.nodeType = 1;
    this.tagName = tagName.toUpperCase();
    this.attrs = new Map();
    this.childNodes = [];
    this.parentNode = null;
    this.style = {};
    this.value = '';
    this.checked = false;
    this.disabled = false;
    this.open = false;
  }
  get children() { return this.childNodes.filter((n) => n.nodeType === 1); }
  get className() { return this.getAttribute('class') || ''; }
  set className(v) { this.setAttribute('class', v); }
  get id() { return this.getAttribute('id') || ''; }
  setAttribute(k, v) {
    this.attrs.set(k, String(v));
    if (k === 'open') this.open = true;
    if (k === 'value') this.value = String(v);
    if (k === 'checked') this.checked = true;
    if (k === 'disabled') this.disabled = true;
  }
  getAttribute(k) { return this.attrs.has(k) ? this.attrs.get(k) : null; }
  hasAttribute(k) { return this.attrs.has(k); }
  removeAttribute(k) {
    this.attrs.delete(k);
    if (k === 'open') this.open = false;
    if (k === 'checked') this.checked = false;
    if (k === 'disabled') this.disabled = false;
  }
  get textContent() { return this.childNodes.map((n) => n.textContent).join(''); }
  set textContent(v) {
    [...this.childNodes].forEach((n) => this.removeChild(n));
    if (String(v ?? '')) this.appendChild(new TextNode(v));
  }
  appendChild(node) {
    if (node.parentNode) node.parentNode.removeChild(node);
    node.parentNode = this;
    this.childNodes.push(node);
    return node;
  }
  removeChild(node) {
    const i = this.childNodes.indexOf(node);
    if (i !== -1) { this.childNodes.splice(i, 1); node.parentNode = null; }
    return node;
  }
  click() {
    if (this.disabled) return;
    this.fire({ type: 'click', target: this, preventDefault() {} });
  }
  focus() { this.ownerDocument.activeElement = this; }
  querySelectorAll(sel) {
    const groups = sel.split(',').map((s) => s.trim()).filter(Boolean);
    const out = [];
    const walk = (n) => {
      for (const c of n.childNodes) {
        if (c.nodeType !== 1) continue;
        if (groups.some((g) => {
          const parts = g.split(/\s+/);
          if (!simpleMatch(c, parts[parts.length - 1])) return false;
          let p = c.parentNode;
          for (let i = parts.length - 2; i >= 0; i -= 1) {
            while (p && p.nodeType === 1 && !simpleMatch(p, parts[i])) p = p.parentNode;
            if (!p || p.nodeType !== 1) return false;
            p = p.parentNode;
          }
          return true;
        })) out.push(c);
        walk(c);
      }
    };
    walk(this);
    return out;
  }
  querySelector(sel) { return this.querySelectorAll(sel)[0] || null; }
}

class Document extends Target {
  constructor() {
    super();
    this.body = new Element(this, 'body');
    this.activeElement = this.body;
  }
  createElement(tag) { return new Element(this, tag); }
}

function flush() { return new Promise((r) => setImmediate(r)); }
async function settle() { for (let i = 0; i < 12; i += 1) await flush(); }

function baseSnap(overrides) {
  const o = overrides || {};
  const dash = Object.assign({
    chosen_range: null,
    range_start_at: null,
    facet: null,
    scan_items_checked: 20,
    scan_items_total: 20,
    last_scan_at: '2026-12-08T11:55:00Z',
    last_upload_at: null,
    duplicates_matched: 0,
    availability_breakdown: {
      cloud_only: 0,
      offline_referenced: 0,
      unavailable: 0,
      cloud_waiting: 0,
      unsupported_original: 0,
    },
    extra_kept_by_range: { '30d': 0, '6m': 0, '1y': 0, all: 0, none: 0 },
    reviewable_counts: { undated: 0, uncertain: 0, left_out: 0 },
    upgraded_from_existing_folder: false,
    thinking_ready: true,
    band4_paused: false,
    device_label: 'Work Laptop',
    has_legacy_folder_activity: false,
    is_mixed_file_folder: true,
  }, o.dashboard || {});
  const counts = Object.assign({
    selected: 0,
    selected_originals: 0,
    received: 0,
    in_journal: 0,
    pending_analysis: 0,
    waiting_on_device: 0,
    available: 0,
    unavailable: 0,
    left_out: 0,
    moved_to_trash_by_owner: 0,
    left_out_reasons: {},
  }, o.counts || {});
  return Object.assign({
    contract_version: 1,
    collection: { kind: 'folder', device_cid: 'sha256:dev1', folder_id: 'f-trips' },
    display_name: 'Trips',
    state: 'setting_up',
    substate: 'choose',
    interpretation: 'mixed',
    keep_originals: false,
    selection_revision: 'srev-1',
    attention: null,
    device_attention: [{
      cid: 'sha256:dev1',
      name: 'Work Laptop',
      device_kind: 'linux',
      connected: true,
      access_state: 'authorized',
      waiting_on_device: 0,
      attention_code: null,
    }],
    history_estimates: {
      '30d': { photos: 4, segments: 2, days: 2, thoughts: 4, delta_photos: 4, delta_segments: 2, delta_days: 2, delta_thoughts: 4, covered: false, earliest_date: null },
      '6m': { photos: 8, segments: 3, days: 4, thoughts: 8, delta_photos: 8, delta_segments: 3, delta_days: 4, delta_thoughts: 8, covered: false, earliest_date: null },
      '1y': { photos: 12, segments: 5, days: 6, thoughts: 12, delta_photos: 12, delta_segments: 5, delta_days: 6, delta_thoughts: 12, covered: false, earliest_date: null },
      all: { photos: 20, segments: 9, days: 11, thoughts: 20, delta_photos: 20, delta_segments: 9, delta_days: 11, delta_thoughts: 20, covered: false, earliest_date: '2024-03-01T00:00:00Z' },
      none: { photos: 0, segments: 0, days: 0, thoughts: 0, delta_photos: 0, delta_segments: 0, delta_days: 0, delta_thoughts: 0, covered: false, earliest_date: null },
    },
    upgrade_state: 'pending_choice',
    recognized_export: null,
  }, o, { counts, dashboard: dash });
}

function makeHarness(manifestDir, routes, locOpts) {
  const doc = new Document();
  const root = doc.createElement('main');
  root.setAttribute('id', 'sources-root');
  doc.body.appendChild(root);

  const requests = [];
  const timers = new Map();
  let nextTimer = 1;
  const readyStates = [];
  const i18nCalls = [];
  let badgeRefreshes = 0;

  const location = Object.assign({
    pathname: '/app/sources/folders/f-trips',
    search: '?device_cid=sha256%3Adev1',
  }, locOpts || {});

  const winTarget = new Target();

  const ctx = {
    disposed: false,
    timeZone: (locOpts && locOpts.timeZone) || ZONE,
    now: () => NOW,
    route: { pathname: location.pathname },
    ready: (s) => readyStates.push(s),
    setTimeout(fn, ms) {
      const id = nextTimer++;
      timers.set(id, { fn, ms });
      return id;
    },
    clearTimeout(id) { timers.delete(id); },
    on(target, type, fn) {
      if (target && typeof target.addEventListener === 'function') {
        target.addEventListener(type, fn);
        return () => target.removeEventListener(type, fn);
      }
      return () => {};
    },
    async fetch(url, init) {
      const method = (init && init.method) || 'GET';
      const body = init && init.body ? JSON.parse(init.body) : null;
      requests.push({ method, url, body });
      const handler = routes[`${method} ${url}`] || routes[`${method} ${url.split('?')[0]}`];
      if (!handler) return { ok: false, status: 404, json: async () => ({ code: 'not_found' }) };
      const out = typeof handler === 'function' ? await handler(body, url) : handler;
      const status = out.status || 200;
      return { ok: status >= 200 && status < 300, status, json: async () => out.body };
    },
  };

  const sandbox = journalContext({
    document: doc,
    window: null,
    location,
    sessionStorage: locOpts && locOpts.sessionStorage,
    Intl,
    Date,
    Number,
    Math,
    Array,
    Object,
    String,
    Boolean,
    Map,
    Set,
    Promise,
    Error,
    RegExp,
    JSON,
    encodeURIComponent,
    decodeURIComponent,
    addEventListener: (t, fn) => winTarget.addEventListener(t, fn),
    removeEventListener: (t, fn) => winTarget.removeEventListener(t, fn),
    dispatchEvent: (ev) => {
      if (ev && ev.type === 'sol:refresh-shell-badges') badgeRefreshes += 1;
      winTarget.fire(ev);
    },
    CustomEvent: function CustomEvent(type, init) {
      this.type = type;
      this.detail = init && init.detail;
    },
  });
  sandbox.window = sandbox;

  const realRender = sandbox.JournalI18n.render;
  sandbox.JournalI18n = Object.assign({}, sandbox.JournalI18n, {
    render(key, args) {
      i18nCalls.push({ key, args: args || [] });
      return realRender(key, args || []);
    },
  });

  const frameCode = fs.readFileSync(path.join(manifestDir, 'assets/sources/selective_sync_frame.js'), 'utf8');
  const detailCode = fs.readFileSync(path.join(manifestDir, 'assets/sources/folder_photos_source.js'), 'utf8');
  vm.runInContext(frameCode, sandbox, { filename: 'selective_sync_frame.js' });
  vm.runInContext(detailCode, sandbox, { filename: 'folder_photos_source.js' });

  const detail = sandbox.SolSelectiveSync.getDetail('folder-photos');
  const disposeFn = detail.mount(ctx, root, sandbox.SolSelectiveSync, { slug: 'folder-photos', folderId: location.pathname.split('/').pop() });

  return {
    doc,
    root,
    ctx,
    location,
    requests,
    timers,
    readyStates,
    i18nCalls,
    i18n: { render: realRender },
    frame: sandbox.SolSelectiveSync,
    badgeRefreshes: () => badgeRefreshes,
    firePopstate: () => winTarget.fire({ type: 'popstate' }),
    dispose() {
      ctx.disposed = true;
      if (typeof disposeFn === 'function') disposeFn();
    },
    runTimers() {
      const list = [...timers.entries()];
      timers.clear();
      list.forEach(([, item]) => item.fn());
    },
  };
}

module.exports = async function folderPhotosSourceCases(manifestDir) {
  cases = 0;

  await test('disabled (404 folder_photos_disabled) and ambiguous (400) render calm fallbacks', async () => {
    const hDisabled = makeHarness(manifestDir, {
      'GET /app/sources/api/folders/f-trips/photos/status': {
        status: 404,
        body: { reason_code: 'folder_photos_disabled' },
      },
    });
    await settle();
    assert.deepStrictEqual(hDisabled.readyStates, ['empty']);
    assert.strictEqual(hDisabled.root.querySelector('.ss-pill').getAttribute('data-state'), 'off');
    assert.ok(hDisabled.i18nCalls.some((c) => c.key === 'journal.window.sources.folders.photos.disabled.body'));

    const hAmb = makeHarness(manifestDir, {
      'GET /app/sources/api/folders/f-trips/photos/status': {
        status: 400,
        body: { error: 'multiple devices' },
      },
    }, { search: '' });
    await settle();
    assert.deepStrictEqual(hAmb.readyStates, ['error']);
    assert.strictEqual(hAmb.root.querySelector('.ss-btn.pri').getAttribute('href'), '/app/sources/');
    assert.ok(hAmb.i18nCalls.some((c) => c.key === 'journal.window.sources.folders.photos.ambiguous.body'));
  });

  await test('ready_to_set_up and scanning states handle upgraded copy, determinate vs counting progress, pause, and 2s poll', async () => {
    const hReady = makeHarness(manifestDir, {
      'GET /app/sources/api/folders/f-trips/photos/status': {
        status: 200,
        body: baseSnap({
          state: 'ready_to_set_up',
          substate: 'never_set_up',
          device_attention: [],
          dashboard: { has_legacy_folder_activity: true, device_label: '' },
        }),
      },
    });
    await settle();
    assert.ok(hReady.i18nCalls.some((c) => c.key === 'journal.window.sources.folders.photos.ready.upgraded.nodevice'));

    // Scanning with total === 0 renders counting line without fake progress bar, schedules 2s poll.
    let pollCount = 0;
    const hScan = makeHarness(manifestDir, {
      'GET /app/sources/api/folders/f-trips/photos/status': () => {
        pollCount += 1;
        if (pollCount === 1) {
          return {
            status: 200,
            body: baseSnap({
              state: 'setting_up',
              substate: 'scanning',
              dashboard: { scan_items_checked: 7, scan_items_total: 0 },
            }),
          };
        }
        return {
          status: 200,
          body: baseSnap({
            state: 'setting_up',
            substate: 'scanning',
            dashboard: { scan_items_checked: 15, scan_items_total: 40 },
          }),
        };
      },
    });
    await settle();
    assert.strictEqual(hScan.root.querySelector('[role="progressbar"]'), null, 'no fake 0% bar when total === 0');
    assert.strictEqual(hScan.timers.size, 1);
    hScan.runTimers();
    await settle();
    assert.notStrictEqual(hScan.root.querySelector('[role="progressbar"]'), null, 'bar appears once total > 0');
  });

  await test('choose state handles fresh vs upgraded defaults, request-generation guard on live interpretation, extra_kept CTA, and atomic submit', async () => {
    let resolveSlow;
    const slowPromise = new Promise((r) => { resolveSlow = r; });
    let interpCalls = 0;
    const snapChoose = baseSnap({
      state: 'setting_up',
      substate: 'choose',
      interpretation: 'mixed',
      recognized_export: { kind: 'google_takeout' },
      dashboard: {
        has_legacy_folder_activity: true,
        thinking_ready: false,
        extra_kept_by_range: { '30d': 1, '6m': 1, '1y': 1, all: 1, none: 1 },
      },
    });
    const h = makeHarness(manifestDir, {
      'GET /app/sources/api/folders/f-trips/photos/status': { status: 200, body: snapChoose },
      'POST /app/sources/api/folders/f-trips/photos/configure': async (body) => {
        if (body.range) {
          return {
            status: 200,
            body: baseSnap({
              state: 'on',
              substate: 'bringing_in',
              interpretation: body.interpretation,
              keep_originals: body.keep_originals,
              counts: { selected: 5, received: 1, in_journal: 0, pending_analysis: 1, waiting_on_device: 4 },
              dashboard: { chosen_range: body.range },
            }),
          };
        }
        interpCalls += 1;
        if (interpCalls === 1) {
          await slowPromise;
          // Stale response with 99 photos MUST be ignored because call 2 superseded it!
          return {
            status: 200,
            body: baseSnap({
              state: 'setting_up',
              substate: 'choose',
              interpretation: 'personal_photo_collection',
              history_estimates: Object.assign({}, snapChoose.history_estimates, {
                '30d': { photos: 99, segments: 9, days: 9, thoughts: 99, delta_photos: 99, delta_segments: 9, delta_days: 9, delta_thoughts: 99, covered: false },
              }),
            }),
          };
        }
        return {
          status: 200,
          body: baseSnap({
            state: 'setting_up',
            substate: 'choose',
            interpretation: 'mixed',
            dashboard: { has_legacy_folder_activity: true, extra_kept_by_range: { '30d': 1, '6m': 1, '1y': 1, all: 1, none: 1 } },
          }),
        };
      },
    });
    await settle();

    // Orthogonal Google Takeout notice + upgraded banner + preselected 'none' range + segments subline + thinking-not-ready note.
    assert.strictEqual(h.root.querySelector('[data-recognized-export]').getAttribute('data-recognized-export'), 'google_takeout');
    assert.strictEqual(h.root.querySelector('a[href="/app/import/"]'), null, 'no dead-end import link on recognized export notice');
    assert.notStrictEqual(h.root.querySelector('[data-upgraded-banner]'), null);
    assert.strictEqual(h.root.querySelector('input[name="folder-photos-range"]:checked').value, 'none');
    assert.notStrictEqual(h.root.querySelector('[data-estimate-segments]'), null);
    assert.ok(h.i18nCalls.some((c) => c.key === 'journal.window.sources.folders.photos.estimate.no.thinking'));

    // With 'none' + extra_kept_by_range.none === 1 -> CTA uses choose.confirm (quantity 1), NOT start.from.today!
    assert.ok(h.i18nCalls.some((c) => c.key === 'journal.window.sources.folders.photos.choose.confirm' && c.args.some(([k, v]) => k === 'count' && v === '1')));

    // Trigger overlapping interpretation switches: slow call 1 (personal), then fast call 2 (mixed).
    const personalRadio = h.root.querySelector('input[name="folder-photos-kind"][value="personal_photo_collection"]');
    personalRadio.checked = true;
    personalRadio.fire({ type: 'change', target: personalRadio });
    await flush();
    const mixedRadio = h.root.querySelector('input[name="folder-photos-kind"][value="mixed"]');
    mixedRadio.checked = true;
    mixedRadio.fire({ type: 'change', target: mixedRadio });
    await settle();
    resolveSlow();
    await settle();
    // Stale 99-photo response was discarded; selected interpretation remains mixed.
    assert.strictEqual(h.root.querySelector('input[name="folder-photos-kind"]:checked').value, 'mixed');

    // Pick 30d + check keep_originals -> atomic submit sends { device_cid, interpretation, keep_originals: true, range: '30d' }.
    const r30 = h.root.querySelector('input[name="folder-photos-range"][value="30d"]');
    r30.checked = true;
    r30.fire({ type: 'change', target: r30 });
    await flush();
    const origChk = h.root.querySelector('[data-keep-originals="choose"]');
    origChk.checked = true;
    origChk.fire({ type: 'change', target: origChk });
    const form = h.root.querySelector('[data-folder-choose-form]');
    form.fire({ type: 'submit', target: form, preventDefault() {} });
    await settle();

    const submitReq = h.requests.filter((r) => r.method === 'POST').slice(-1)[0];
    assert.deepStrictEqual(submitReq.body, {
      device_cid: 'sha256:dev1',
      interpretation: 'mixed',
      keep_originals: true,
      range: '30d',
    });
    assert.ok(h.badgeRefreshes() >= 1, 'notifyBadgesRefresh called after configure');
  });

  await test('steady state: &action=history auto-opens widen panel on upgraded range=none, Tier 2 kind modal, Tier 1 originals, facts, journal link, and 3-beat turn-off', async () => {
    const steadySnap = baseSnap({
      state: 'on',
      substate: 'steady',
      interpretation: 'mixed',
      keep_originals: false,
      counts: {
        selected: 5,
        selected_originals: 2,
        received: 5,
        in_journal: 4,
        pending_analysis: 0,
        waiting_on_device: 0,
        unavailable: 2,
        moved_to_trash_by_owner: 1,
        left_out: 3,
        left_out_reasons: { screenshots: 3 },
      },
      dashboard: {
        chosen_range: 'none',
        duplicates_matched: 1,
        availability_breakdown: { cloud_only: 1, offline_referenced: 0, unavailable: 0, cloud_waiting: 0, unsupported_original: 1 },
        reviewable_counts: { undated: 0, uncertain: 0, left_out: 3 },
        is_mixed_file_folder: true,
      },
    });
    let current = steadySnap;
    const h = makeHarness(manifestDir, {
      'GET /app/sources/api/folders/f-trips/photos/status': () => ({ status: 200, body: current }),
      'GET /app/sources/api/folders/f-trips/photos/review': { status: 200, body: { candidates: [] } },
      'POST /app/sources/api/folders/f-trips/photos/configure': (body) => {
        if (body.turn_off) {
          current = baseSnap({ state: 'off', substate: 'off', counts: {} });
        } else if (body.widen_range) {
          current = Object.assign({}, current, {
            dashboard: Object.assign({}, current.dashboard, { chosen_range: body.widen_range }),
          });
        } else if (typeof body.keep_originals === 'boolean') {
          current = Object.assign({}, current, { keep_originals: body.keep_originals });
        } else if (body.interpretation) {
          current = Object.assign({}, current, { interpretation: body.interpretation });
        }
        return { status: 200, body: current };
      },
    }, { search: '?device_cid=sha256%3Adev1&action=history' });
    await settle();

    // &action=history opens widen panel immediately WITHOUT auto-committing any POST!
    assert.notStrictEqual(h.root.querySelector('[data-widen-panel]'), null);
    assert.strictEqual(h.requests.filter((r) => r.method === 'POST').length, 0);

    // Confirm widen -> sends widen_range.
    h.root.querySelector('[data-action="widen-confirm"]').click();
    await settle();
    assert.strictEqual(h.requests.filter((r) => r.method === 'POST')[0].body.widen_range, '30d');

    // Facts list carries originals, duplicates, unavailable breakdown, trashed, and journal link points to /app/items/?kind=photos.
    assert.notStrictEqual(h.root.querySelector('[data-fact="originals"]'), null);
    assert.notStrictEqual(h.root.querySelector('[data-fact="duplicates"]'), null);
    assert.notStrictEqual(h.root.querySelector('[data-fact="unavailable"]'), null);
    assert.notStrictEqual(h.root.querySelector('[data-fact="trashed"]'), null);
    assert.strictEqual(h.root.querySelector('.fp-view-journal').getAttribute('href'), '/app/items/?kind=photos');

    // Routine-only review card starts collapsed inside <details> and does not fetch /review until opened.
    assert.strictEqual(h.requests.filter((r) => r.url.includes('/photos/review')).length, 0);
    const fold = h.root.querySelector('[data-folder-review-card] details');
    assert.notStrictEqual(fold, null);

    // Tier 1 keep_originals saves immediately and displays .ss-toggle-saved.
    const steadyOrig = h.root.querySelector('[data-keep-originals="steady"]');
    steadyOrig.checked = true;
    steadyOrig.fire({ type: 'change', target: steadyOrig });
    await settle();
    assert.notStrictEqual(h.root.querySelector('.ss-toggle-saved'), null);

    // Tier 2 steady interpretation change requires modal confirmation before POST.
    const postsBeforeModal = h.requests.filter((r) => r.method === 'POST').length;
    const steadyPersonal = h.root.querySelector('input[name="folder-photos-kind-steady"][value="personal_photo_collection"]');
    steadyPersonal.checked = true;
    steadyPersonal.fire({ type: 'change', target: steadyPersonal });
    await flush();
    assert.notStrictEqual(h.root.querySelector('[data-modal="change-folder-kind"]'), null);
    assert.strictEqual(h.requests.filter((r) => r.method === 'POST').length, postsBeforeModal);
    h.root.querySelector('[data-modal-confirm]').click();
    await settle();
    assert.strictEqual(h.requests.filter((r) => r.method === 'POST').slice(-1)[0].body.interpretation, 'personal_photo_collection');

    // Turn off opens 3-beat modal including mixed-folder paragraph, then transitions to calm off.
    h.root.querySelector('[data-action="turn-off"]').click();
    await flush();
    const modal = h.root.querySelector('[data-modal="turn-off-folder-photos"]');
    assert.notStrictEqual(modal, null);
    assert.strictEqual(modal.querySelectorAll('.ss-modal-body p').length, 4, 'includes conditional mixed-folder paragraph');
    modal.querySelector('[data-modal-confirm]').click();
    await settle();
    assert.strictEqual(h.root.querySelector('.ss-pill').getAttribute('data-state'), 'off');
    assert.strictEqual(h.root.querySelector('[data-action="turn-off"]'), null);
  });

  await test('405 read-only, 409 restore, paused/resume, bringing_in offline + band4_paused, and needs_attention', async () => {
    const pausedSnap = baseSnap({ state: 'paused', substate: 'paused', counts: { selected: 5, received: 2, waiting_on_device: 3, in_journal: 2 } });
    const h405 = makeHarness(manifestDir, {
      'GET /app/sources/api/folders/f-trips/photos/status': { status: 200, body: pausedSnap },
      'POST /app/sources/api/folders/f-trips/photos/configure': { status: 405, body: { reason_code: 'read_only' } },
    });
    await settle();
    h405.root.querySelector('[data-action="resume"]').click();
    await settle();
    assert.ok(h405.i18nCalls.some((c) => c.key === 'journal.window.sources.folders.photos.error.readonly'));

    const h409 = makeHarness(manifestDir, {
      'GET /app/sources/api/folders/f-trips/photos/status': { status: 200, body: pausedSnap },
      'POST /app/sources/api/folders/f-trips/photos/configure': { status: 409, body: { code: 'journal_write_failed' } },
    });
    await settle();
    h409.root.querySelector('[data-action="resume"]').click();
    await settle();
    assert.ok(h409.i18nCalls.some((c) => c.key === 'journal.window.sources.folders.photos.error.restore'));

    const hBring = makeHarness(manifestDir, {
      'GET /app/sources/api/folders/f-trips/photos/status': {
        status: 200,
        body: baseSnap({
          state: 'on',
          substate: 'bringing_in',
          device_attention: [{ cid: 'sha256:dev1', name: 'Work Laptop', connected: false }],
          counts: { selected: 6, received: 2, in_journal: 1, pending_analysis: 1, waiting_on_device: 4 },
          dashboard: { band4_paused: true },
        }),
      },
    });
    await settle();
    assert.ok(hBring.i18nCalls.some((c) => c.key === 'journal.window.sources.folders.photos.bringing.offline'));
    assert.ok(hBring.i18nCalls.some((c) => c.key === 'journal.window.sources.folders.photos.bringing.status.paused'));
    assert.notStrictEqual(hBring.root.querySelector('[data-fact="in_journal"]'), null, 'facts stay visible while bringing in');

    const hAttn = makeHarness(manifestDir, {
      'GET /app/sources/api/folders/f-trips/photos/status': {
        status: 200,
        body: baseSnap({
          state: 'needs_attention',
          substate: 'grant_lost',
          attention: { code: 'grant_lost', detail: 'internal_os_err_123' },
          dashboard: { reviewable_counts: { undated: 1, uncertain: 0, left_out: 1 } },
        }),
      },
      'GET /app/sources/api/folders/f-trips/photos/review': {
        status: 200,
        body: {
          candidates: [{ candidate_id: 'c1', relative_path: 'u.jpg', bucket: 'undated', reason: 'missing_capture_time', detail: 'internal_detail' }],
        },
      },
    });
    await settle();
    assert.ok(hAttn.i18nCalls.some((c) => c.key === 'journal.window.sources.folders.photos.attn.grant.lost'));
    assert.ok(!hAttn.root.textContent.includes('internal_os_err_123'), 'never render raw attention.detail');
    assert.strictEqual(hAttn.root.querySelector('[data-action="retry-load"]'), null, 'zero fake retry button in needs_attention');
    assert.strictEqual(hAttn.root.querySelector('[data-action="review-include"]'), null, 'review include buttons hidden in needs_attention');
  });

  await test('reviewable photos card: tablist keyboard nav, 25-row pagination, include POST, zero raw detail/reason, and popstate device_cid reload', async () => {
    const many = [];
    for (let i = 0; i < 30; i += 1) {
      many.push({
        candidate_id: `u-${i}`,
        item_id: `u-${i}`,
        relative_path: `sub/photo_${i}.jpg`,
        bucket: 'undated',
        reason: 'missing_capture_time_raw',
        detail: 'raw_engine_detail_hidden',
        owner_marked: i === 0,
        availability: i === 1 ? 'cloud_only' : 'local_available',
        captured_at: null,
      });
    }
    const snap = baseSnap({
      state: 'setting_up',
      substate: 'choose',
      counts: { left_out: 31, left_out_reasons: { undated: 30, uncertain: 1 } },
      dashboard: { reviewable_counts: { undated: 30, uncertain: 1, left_out: 31 } },
    });
    const h = makeHarness(manifestDir, {
      'GET /app/sources/api/folders/f-trips/photos/status': (body, url) => ({
        status: 200,
        body: url.includes('dev2')
          ? baseSnap({ collection: { kind: 'folder', device_cid: 'sha256:dev2', folder_id: 'f-trips' }, display_name: 'Trips Dev2', dashboard: { device_label: 'Phone B' } })
          : snap,
      }),
      'GET /app/sources/api/folders/f-trips/photos/review': (body, url) => ({
        status: 200,
        body: { candidates: url.includes('bucket=uncertain') ? [many[0]] : many },
      }),
      'POST /app/sources/api/folders/f-trips/photos/configure': { status: 200, body: snap },
    });
    await settle();

    // 25 rows initially shown + show more button; raw engine detail/reason never rendered.
    assert.strictEqual(h.root.querySelectorAll('.fp-review-row').length, 25);
    assert.ok(!h.root.textContent.includes('raw_engine_detail_hidden'));
    assert.ok(!h.root.textContent.includes('missing_capture_time_raw'));
    h.root.querySelector('[data-action="review-show-more"]').click();
    await flush();
    assert.strictEqual(h.root.querySelectorAll('.fp-review-row').length, 30);

    // Keyboard ArrowRight switches tab from undated -> uncertain.
    const firstTab = h.root.querySelector('[data-review-tab="undated"]');
    firstTab.fire({ type: 'keydown', key: 'ArrowRight', preventDefault() {} });
    await settle();
    assert.strictEqual(h.root.querySelector('[data-review-tab="uncertain"]').getAttribute('aria-selected'), 'true');

    // Include action sends keep_candidate_ids with exact device_cid.
    h.root.querySelector('[data-action="review-include"]').click();
    await settle();
    const incReq = h.requests.filter((r) => r.method === 'POST').slice(-1)[0];
    assert.deepStrictEqual(incReq.body, { device_cid: 'sha256:dev1', keep_candidate_ids: ['u-0'] });

    // popstate with updated ?device_cid= reloads cleanly for the second device!
    h.location.search = '?device_cid=sha256%3Adev2';
    h.firePopstate();
    await settle();
    assert.strictEqual(h.root.querySelector('.sources-detail-card').getAttribute('data-device-cid'), 'sha256:dev2');
  });

  await test('same-path popstate isolates delayed device A configure and form edits so device B submits once with fresh defaults', async () => {
    let releaseA = null;
    const snapA = baseSnap({
      collection: { kind: 'folder', device_cid: 'sha256:dev1', folder_id: 'f-trips' },
      display_name: 'Trips A',
      state: 'setting_up',
      substate: 'choose',
      interpretation: 'mixed',
      keep_originals: false,
      dashboard: { device_label: 'Laptop A', has_legacy_folder_activity: false },
    });
    const snapB = baseSnap({
      collection: { kind: 'folder', device_cid: 'sha256:dev2', folder_id: 'f-trips' },
      display_name: 'Trips B',
      state: 'setting_up',
      substate: 'choose',
      interpretation: 'mixed',
      keep_originals: false,
      dashboard: { device_label: 'Desktop B', has_legacy_folder_activity: false },
    });

    const h = makeHarness(manifestDir, {
      'GET /app/sources/api/folders/f-trips/photos/status': (_body, url) => ({
        status: 200,
        body: url.includes('dev2') ? snapB : snapA,
      }),
      'POST /app/sources/api/folders/f-trips/photos/configure': (body) => {
        if (body && body.device_cid === 'sha256:dev1' && body.range) {
          return new Promise((resolve) => {
            releaseA = () => resolve({
              status: 200,
              body: baseSnap({
                collection: { kind: 'folder', device_cid: 'sha256:dev1', folder_id: 'f-trips' },
                display_name: 'Trips A',
                state: 'on',
                substate: 'steady',
                interpretation: body.interpretation,
                keep_originals: body.keep_originals,
                dashboard: { device_label: 'Laptop A', chosen_range: body.range },
              }),
            });
          });
        }
        return {
          status: 200,
          body: baseSnap({
            collection: { kind: 'folder', device_cid: 'sha256:dev2', folder_id: 'f-trips' },
            display_name: 'Trips B',
            state: 'on',
            substate: 'steady',
            interpretation: body.interpretation,
            keep_originals: body.keep_originals,
            dashboard: { device_label: 'Desktop B', chosen_range: body.range },
          }),
        };
      },
    });
    await settle();

    // Mutate A's form away from defaults (range='all', keep_originals=true), then submit A.
    const rangeAllA = h.root.querySelector('input[name="folder-photos-range"][value="all"]');
    rangeAllA.checked = true;
    rangeAllA.fire({ type: 'change', target: rangeAllA });
    await flush();
    const keepOrigA = h.root.querySelector('[data-keep-originals="choose"]');
    keepOrigA.checked = true;
    keepOrigA.fire({ type: 'change', target: keepOrigA });
    const formA = h.root.querySelector('[data-folder-choose-form]');
    formA.fire({ type: 'submit', target: formA, preventDefault() {} });
    await flush();
    assert.strictEqual(h.root.querySelector('[data-action="choose-submit"]').disabled, true, 'device A submit is busy');
    assert.strictEqual(typeof releaseA, 'function', 'device A configure is delayed');

    // Switch via same-path popstate to device B while A is still in flight.
    h.location.search = '?device_cid=sha256%3Adev2';
    h.firePopstate();
    await settle();

    // B has fresh defaults and enabled controls (zero bleed from A).
    assert.strictEqual(h.root.querySelector('.sources-detail-card').getAttribute('data-device-cid'), 'sha256:dev2');
    assert.strictEqual(h.root.querySelector('[data-action="choose-submit"]').disabled, false, 'device B submit is enabled');
    assert.strictEqual(h.root.querySelector('input[name="folder-photos-range"][value="1y"]').checked, true, 'device B range reset to default 1y');
    assert.strictEqual(h.root.querySelector('[data-keep-originals="choose"]').checked, false, 'device B keep_originals reset to false');

    // Late resolution from A must not alter B's rendered device, substate, or controls.
    releaseA();
    await settle();
    assert.strictEqual(h.root.querySelector('.sources-detail-card').getAttribute('data-device-cid'), 'sha256:dev2');
    assert.strictEqual(h.root.querySelector('[data-action="choose-submit"]').disabled, false, 'late A reply does not disable B');

    // Submitting B sends exactly one POST for A and one POST for B with B's own defaults.
    const formB = h.root.querySelector('[data-folder-choose-form]');
    formB.fire({ type: 'submit', target: formB, preventDefault() {} });
    await settle();
    const posts = h.requests.filter((r) => r.method === 'POST' && r.url.endsWith('/photos/configure'));
    assert.strictEqual(posts.length, 2, 'exactly one configure POST per device');
    assert.deepStrictEqual(posts[0].body, {
      device_cid: 'sha256:dev1',
      interpretation: 'mixed',
      keep_originals: true,
      range: 'all',
    });
    assert.deepStrictEqual(posts[1].body, {
      device_cid: 'sha256:dev2',
      interpretation: 'mixed',
      keep_originals: false,
      range: '1y',
    });
    assert.strictEqual(h.root.querySelector('.sources-detail-card').getAttribute('data-device-cid'), 'sha256:dev2');
    h.dispose();
  });

  await test('late status, mutation, modal, poll, and review responses (success and errors) from A never affect active B', async () => {
    const deferred = () => {
      let resolveFn = null;
      const promise = new Promise((resolve) => { resolveFn = resolve; });
      return { promise, resolve: resolveFn };
    };

    // Sub-case 1: A has delayed review GET + delayed turn-off modal confirm POST (failing 405) + delayed poll;
    // B is active with an open turn-off modal and loaded review rows.
    const aReviewDef = deferred();
    const aModalDef = deferred();
    const aSnap = baseSnap({
      collection: { kind: 'folder', device_cid: 'sha256:dev1', folder_id: 'f-trips' },
      display_name: 'Trips A',
      state: 'on',
      substate: 'steady',
      counts: { in_journal: 5, left_out: 1, left_out_reasons: { undated: 1 } },
      dashboard: { device_label: 'Laptop A', chosen_range: '1y', reviewable_counts: { undated: 1, uncertain: 0, left_out: 1 } },
    });
    const bSnap = baseSnap({
      collection: { kind: 'folder', device_cid: 'sha256:dev2', folder_id: 'f-trips' },
      display_name: 'Trips B',
      state: 'on',
      substate: 'steady',
      counts: { in_journal: 8, left_out: 1, left_out_reasons: { undated: 1 } },
      dashboard: { device_label: 'Desktop B', chosen_range: '6m', reviewable_counts: { undated: 1, uncertain: 0, left_out: 1 } },
    });

    const h1 = makeHarness(manifestDir, {
      'GET /app/sources/api/folders/f-trips/photos/status': (_b, url) => ({
        status: 200,
        body: url.includes('dev2') ? bSnap : aSnap,
      }),
      'GET /app/sources/api/folders/f-trips/photos/review': (_b, url) => {
        if (url.includes('dev1')) return aReviewDef.promise;
        return {
          status: 200,
          body: { candidates: [{ candidate_id: 'b-cand-1', item_id: 'b-cand-1', relative_path: 'b_only.jpg', bucket: 'undated', captured_at: null }] },
        };
      },
      'POST /app/sources/api/folders/f-trips/photos/configure': (body) => {
        if (body && body.device_cid === 'sha256:dev1') return aModalDef.promise;
        return { status: 200, body: bSnap };
      },
    });
    await settle();

    // Open A's turn-off modal and click confirm (leaves A's modal confirm POST in flight).
    h1.root.querySelector('[data-action="turn-off"]').click();
    await flush();
    h1.root.querySelector('[data-modal="turn-off-folder-photos"] [data-modal-confirm]').click();
    await flush();

    // Switch via popstate to B, wait for B's status + review rows, then open B's turn-off modal.
    h1.location.search = '?device_cid=sha256%3Adev2';
    h1.firePopstate();
    await settle();
    assert.strictEqual(h1.root.querySelector('.sources-detail-card').getAttribute('data-device-cid'), 'sha256:dev2');
    assert.notStrictEqual(h1.root.querySelector('[data-review-candidate="b-cand-1"]'), null, 'B review row loaded');
    h1.root.querySelector('[data-action="turn-off"]').click();
    await flush();
    assert.notStrictEqual(h1.root.querySelector('[data-modal="turn-off-folder-photos"]'), null, 'B confirm modal open');

    // Now settle A's delayed review (200) and A's delayed turn-off confirm (405 error).
    aReviewDef.resolve({
      status: 200,
      body: { candidates: [{ candidate_id: 'a-stale-cand', item_id: 'a-stale-cand', relative_path: 'a_stale.jpg', bucket: 'undated', captured_at: null }] },
    });
    aModalDef.resolve({ status: 405, body: { reason_code: 'read_only' } });
    await settle();

    // B's modal, review rows, device, and absence of error banner are completely untouched.
    assert.strictEqual(h1.root.querySelector('.sources-detail-card').getAttribute('data-device-cid'), 'sha256:dev2');
    assert.notStrictEqual(h1.root.querySelector('[data-modal="turn-off-folder-photos"]'), null, 'late A confirm error must not close or repaint over B modal');
    assert.notStrictEqual(h1.root.querySelector('[data-review-candidate="b-cand-1"]'), null, 'B review row preserved');
    assert.strictEqual(h1.root.querySelector('[data-review-candidate="a-stale-cand"]'), null, 'A stale review row never rendered on B');
    assert.strictEqual(h1.root.querySelector('.ss-notice.warn'), null, 'A 405 error never shown on B');

    // B's modal still closes via Escape keyboard control.
    h1.doc.fire({ type: 'keydown', key: 'Escape' });
    await flush();
    assert.strictEqual(h1.root.querySelector('[data-modal="turn-off-folder-photos"]'), null, 'Escape closes B modal');
    h1.dispose();

    // Sub-case 2: A has delayed review-include POST (failing 500) + delayed GET /status (404 disabled / 400 ambiguous);
    // B has its own in-flight review-include POST.
    const aIncDef = deferred();
    const bIncDef = deferred();
    const h2 = makeHarness(manifestDir, {
      'GET /app/sources/api/folders/f-trips/photos/status': (_b, url) => ({
        status: 200,
        body: url.includes('dev2') ? bSnap : aSnap,
      }),
      'GET /app/sources/api/folders/f-trips/photos/review': (_b, url) => ({
        status: 200,
        body: {
          candidates: [url.includes('dev2')
            ? { candidate_id: 'b-cand-1', item_id: 'b-cand-1', relative_path: 'b_only.jpg', bucket: 'undated', captured_at: null }
            : { candidate_id: 'a-cand-1', item_id: 'a-cand-1', relative_path: 'a_only.jpg', bucket: 'undated', captured_at: null }],
        },
      }),
      'POST /app/sources/api/folders/f-trips/photos/configure': (body) => {
        if (body && body.device_cid === 'sha256:dev1') return aIncDef.promise;
        return bIncDef.promise;
      },
    });
    await settle();
    h2.root.querySelector('[data-action="review-include"][data-candidate-id="a-cand-1"]').click();
    await flush();

    // Switch to B and start B's own review-include.
    h2.location.search = '?device_cid=sha256%3Adev2';
    h2.firePopstate();
    await settle();
    const bIncBtn = h2.root.querySelector('[data-action="review-include"][data-candidate-id="b-cand-1"]');
    assert.strictEqual(bIncBtn.disabled, false, 'B review-include starts enabled');
    bIncBtn.click();
    await flush();
    assert.strictEqual(h2.root.querySelector('[data-action="review-include"][data-candidate-id="b-cand-1"]').disabled, true, 'B review-include busy while in flight');

    // Settle A's delayed review-include with 500 AND verify B's busy state and error banner are untouched.
    aIncDef.resolve({ status: 500, body: { code: 'folders_write_failed' } });
    await settle();
    assert.strictEqual(h2.root.querySelector('[data-action="review-include"][data-candidate-id="b-cand-1"]').disabled, true, 'late A error must not clear B reviewBusyId');
    assert.strictEqual(h2.root.querySelector('.ss-notice.err'), null, 'late A 500 error never shown on B');

    // Now resolve B's own review-include -> completes cleanly.
    bIncDef.resolve({ status: 200, body: bSnap });
    await settle();
    assert.strictEqual(h2.root.querySelector('[data-action="review-include"][data-candidate-id="b-cand-1"]').disabled, false, 'B review-include re-enables after B reply');
    h2.dispose();

    // Sub-case 3: delayed status errors (400 ambiguous and 404 folder_photos_disabled) from A never hijack B,
    // and A's scanning poll timer is cancelled on popstate.
    for (const staleResp of [
      { status: 400, body: { reason_code: 'invalid_request' } },
      { status: 404, body: { reason_code: 'folder_photos_disabled' } },
      { status: 500, body: { reason_code: 'folders_read_failed' } },
    ]) {
      const aStatusDef = deferred();
      const h3 = makeHarness(manifestDir, {
        'GET /app/sources/api/folders/f-trips/photos/status': (_b, url) => {
          if (url.includes('dev1')) return aStatusDef.promise;
          return { status: 200, body: bSnap };
        },
        'GET /app/sources/api/folders/f-trips/photos/review': { status: 200, body: { candidates: [] } },
      });
      await flush();
      h3.location.search = '?device_cid=sha256%3Adev2';
      h3.firePopstate();
      await settle();
      assert.strictEqual(h3.root.querySelector('.sources-detail-card').getAttribute('data-device-cid'), 'sha256:dev2');
      aStatusDef.resolve(staleResp);
      await settle();
      assert.strictEqual(h3.root.querySelector('.sources-detail-card').getAttribute('data-device-cid'), 'sha256:dev2', `late A status ${staleResp.status} must not replace B`);
      assert.strictEqual(h3.root.querySelector('.ss-pill').getAttribute('data-state'), 'on', `B stays on after late A ${staleResp.status}`);
      h3.dispose();
    }

    // Scanning poll timer on A is cancelled when popstate switches to steady B.
    const hPoll = makeHarness(manifestDir, {
      'GET /app/sources/api/folders/f-trips/photos/status': (_b, url) => ({
        status: 200,
        body: url.includes('dev2')
          ? bSnap
          : baseSnap({ state: 'setting_up', substate: 'scanning', dashboard: { device_label: 'Laptop A', scan_items_checked: 1, scan_items_total: 10 } }),
      }),
      'GET /app/sources/api/folders/f-trips/photos/review': { status: 200, body: { candidates: [] } },
    });
    await settle();
    assert.strictEqual(hPoll.timers.size, 1, 'scanning A schedules poll timer');
    hPoll.location.search = '?device_cid=sha256%3Adev2';
    hPoll.firePopstate();
    await settle();
    assert.strictEqual(hPoll.timers.size, 0, 'switching from scanning A to steady B clears poll timer');
    hPoll.dispose();
  });

  await test('same-collection live interpretation superseded by review include or turn-off never leaves controls stuck', async () => {
    let releaseInterp = null;
    const chooseSnap = baseSnap({
      state: 'setting_up',
      substate: 'choose',
      interpretation: 'mixed',
      counts: { left_out: 1, left_out_reasons: { undated: 1 } },
      dashboard: { reviewable_counts: { undated: 1, uncertain: 0, left_out: 1 } },
    });
    const h = makeHarness(manifestDir, {
      'GET /app/sources/api/folders/f-trips/photos/status': { status: 200, body: chooseSnap },
      'GET /app/sources/api/folders/f-trips/photos/review': {
        status: 200,
        body: { candidates: [{ candidate_id: 'c-sup', item_id: 'c-sup', relative_path: 'sup.jpg', bucket: 'undated', captured_at: null }] },
      },
      'POST /app/sources/api/folders/f-trips/photos/configure': (body) => {
        if (body && body.interpretation && !body.range) {
          return new Promise((resolve) => {
            releaseInterp = () => resolve({
              status: 200,
              body: baseSnap({ state: 'setting_up', substate: 'choose', interpretation: body.interpretation }),
            });
          });
        }
        return {
          status: 200,
          body: body && body.range
            ? baseSnap({ state: 'on', substate: 'steady', interpretation: body.interpretation, dashboard: { chosen_range: body.range } })
            : chooseSnap,
        };
      },
    });
    await settle();

    // Start live interpretation POST (blocks choose-submit while in flight, review-include stays enabled).
    const personalRadio = h.root.querySelector('input[name="folder-photos-kind"][value="personal_photo_collection"]');
    personalRadio.checked = true;
    personalRadio.fire({ type: 'change', target: personalRadio });
    await flush();
    assert.strictEqual(h.root.querySelector('[data-action="choose-submit"]').disabled, true);
    assert.strictEqual(typeof releaseInterp, 'function');

    // Supersede with review-include before live interpretation returns.
    h.root.querySelector('[data-action="review-include"][data-candidate-id="c-sup"]').click();
    await settle();

    // Now settle the older live interpretation reply; choose-submit must be enabled and usable.
    releaseInterp();
    await settle();
    assert.strictEqual(h.root.querySelector('[data-action="choose-submit"]').disabled, false, 'choose-submit unblocked after supersede');
    const formSup = h.root.querySelector('[data-folder-choose-form]');
    formSup.fire({ type: 'submit', target: formSup, preventDefault() {} });
    await settle();
    assert.strictEqual(h.root.querySelector('.ss-pill').getAttribute('data-state'), 'on');
    h.dispose();
  });

  await test('same-path popstate history deep-link sends zero POSTs and resets widen/action state across switches', async () => {
    const steadyWithWiden = (cid) => baseSnap({
      collection: { kind: 'folder', device_cid: cid, folder_id: 'f-trips' },
      state: 'on',
      substate: 'steady',
      dashboard: { device_label: cid, chosen_range: '30d' },
      history_estimates: {
        '30d': { photos: 10, segments: 2, days: 2, thoughts: 3, delta_photos: 0, delta_segments: 0, delta_days: 0, delta_thoughts: 0, covered: true, earliest_date: '2026-11-10' },
        '6m': { photos: 40, segments: 6, days: 5, thoughts: 8, delta_photos: 30, delta_segments: 4, delta_days: 3, delta_thoughts: 5, covered: false, earliest_date: '2026-06-10' },
        '1y': { photos: 40, segments: 6, days: 5, thoughts: 8, delta_photos: 30, delta_segments: 4, delta_days: 3, delta_thoughts: 5, covered: false, earliest_date: '2026-06-10' },
        all: { photos: 40, segments: 6, days: 5, thoughts: 8, delta_photos: 30, delta_segments: 4, delta_days: 3, delta_thoughts: 5, covered: false, earliest_date: '2026-06-10' },
      },
    });
    const chooseC = baseSnap({
      collection: { kind: 'folder', device_cid: 'sha256:dev3', folder_id: 'f-trips' },
      state: 'setting_up',
      substate: 'choose',
      dashboard: { device_label: 'Phone C' },
    });

    const h = makeHarness(manifestDir, {
      'GET /app/sources/api/folders/f-trips/photos/status': (_b, url) => {
        if (url.includes('dev3')) return { status: 200, body: chooseC };
        if (url.includes('dev2')) return { status: 200, body: steadyWithWiden('sha256:dev2') };
        return { status: 200, body: steadyWithWiden('sha256:dev1') };
      },
    }, { search: '?device_cid=sha256%3Adev1&action=history' });
    await settle();

    assert.notStrictEqual(h.root.querySelector('[data-widen-panel]'), null, 'initial dev1 &action=history opens widen');
    assert.strictEqual(h.requests.filter((r) => r.method === 'POST').length, 0);

    // Switch to dev2 WITHOUT action=history -> widen resets closed, zero POSTs.
    h.location.search = '?device_cid=sha256%3Adev2';
    h.firePopstate();
    await settle();
    assert.strictEqual(h.root.querySelector('.sources-detail-card').getAttribute('data-device-cid'), 'sha256:dev2');
    assert.strictEqual(h.root.querySelector('[data-widen-panel]'), null, 'leaving &action=history closes widen');
    assert.strictEqual(h.requests.filter((r) => r.method === 'POST').length, 0);

    // Switch to dev2 WITH action=history -> widen opens for dev2, zero POSTs.
    h.location.search = '?device_cid=sha256%3Adev2&action=history';
    h.firePopstate();
    await settle();
    assert.strictEqual(h.root.querySelector('.sources-detail-card').getAttribute('data-device-cid'), 'sha256:dev2');
    assert.notStrictEqual(h.root.querySelector('[data-widen-panel]'), null, 'popstate to dev2&action=history opens widen');
    assert.strictEqual(h.requests.filter((r) => r.method === 'POST').length, 0);

    // Switch to dev3 (choose) WITH action=history -> focuses range input, zero POSTs.
    h.location.search = '?device_cid=sha256%3Adev3&action=history';
    h.firePopstate();
    await settle();
    assert.strictEqual(h.root.querySelector('.sources-detail-card').getAttribute('data-device-cid'), 'sha256:dev3');
    assert.strictEqual(h.doc.activeElement && h.doc.activeElement.getAttribute('name'), 'folder-photos-range', 'choose &action=history focuses range radio');
    assert.strictEqual(h.requests.filter((r) => r.method === 'POST').length, 0);
    h.dispose();
  });

  await test('shared date/range helpers preserve timezone boundaries, localized keys, and dispose cleanup', async () => {
    const mkSnap = (rangeStart, earliestDate, candDate) => baseSnap({
      state: 'on',
      substate: 'steady',
      counts: { in_journal: 2, left_out: 1, left_out_reasons: { undated: 1 } },
      dashboard: {
        chosen_range: '1y',
        range_start_at: rangeStart,
        reviewable_counts: { undated: 1, uncertain: 0, left_out: 1 },
      },
      history_estimates: {
        '30d': { photos: 2, segments: 1, days: 1, thoughts: 1, delta_photos: 0, delta_segments: 0, delta_days: 0, delta_thoughts: 0, covered: true, earliest_date: earliestDate },
        '6m': { photos: 4, segments: 2, days: 2, thoughts: 2, delta_photos: 2, delta_segments: 1, delta_days: 1, delta_thoughts: 1, covered: false, earliest_date: earliestDate },
        '1y': { photos: 4, segments: 2, days: 2, thoughts: 2, delta_photos: 2, delta_segments: 1, delta_days: 1, delta_thoughts: 1, covered: false, earliest_date: earliestDate },
        all: { photos: 4, segments: 2, days: 2, thoughts: 2, delta_photos: 2, delta_segments: 1, delta_days: 1, delta_thoughts: 1, covered: false, earliest_date: earliestDate },
      },
      _candDate: candDate,
    });

    // UTC-midnight ISO crosses leap-day boundary in America/Denver (Feb 29, 2024) vs UTC (Mar 1, 2024).
    const hDenver = makeHarness(manifestDir, {
      'GET /app/sources/api/folders/f-trips/photos/status': { status: 200, body: mkSnap('2024-03-01T00:00:00Z', '2024-03-01T00:00:00Z') },
      'GET /app/sources/api/folders/f-trips/photos/review': {
        status: 200,
        body: { candidates: [{ candidate_id: 'tz-1', item_id: 'tz-1', relative_path: 'tz.jpg', bucket: 'undated', captured_at: '2024-03-01T00:00:00Z' }] },
      },
    }, { timeZone: 'America/Denver' });
    await settle();

    const feb = hDenver.i18n.render('journal.window.sources.months.label.february');
    const mar = hDenver.i18n.render('journal.window.sources.months.label.march');
    assert.strictEqual(hDenver.frame.formatFullDate('2024-03-01T00:00:00Z', 'America/Denver'), `${feb} 29, 2024`);
    assert.strictEqual(hDenver.frame.formatFullDate('2024-03-01T00:00:00Z', 'UTC'), `${mar} 1, 2024`);
    assert.strictEqual(hDenver.frame.formatMonthYear('2024-03-01T00:00:00Z', 'America/Denver'), `${feb} 2024`);
    assert.strictEqual(hDenver.frame.formatMonthYear('2024-03-01T00:00:00Z', 'UTC'), `${mar} 2024`);
    // Date-only strings stay calendar-invariant across time zones.
    assert.strictEqual(hDenver.frame.formatFullDate('2024-03-01', 'America/Denver'), `${mar} 1, 2024`);
    assert.strictEqual(hDenver.frame.formatFullDate('2024-03-01', 'UTC'), `${mar} 1, 2024`);
    assert.strictEqual(hDenver.frame.formatMonthYear('2024-03', 'America/Denver'), `${mar} 2024`);
    assert.strictEqual(hDenver.frame.formatMonthYear('2024-03', 'UTC'), `${mar} 2024`);
    assert.strictEqual(hDenver.frame.rangeLabel('1y'), hDenver.i18n.render('journal.window.sources.selective.range.one.year'));
    assert.strictEqual(hDenver.frame.firstUncoveredRange({ '30d': { covered: true }, '6m': { covered: false } }), '6m');
    assert.strictEqual(hDenver.frame.hasUncoveredWidenRange({ '30d': { covered: true }, '6m': { covered: true }, '1y': { covered: true }, all: { covered: true } }), false);

    // Rendered range fact and review candidate date reflect America/Denver boundary.
    assert.ok(hDenver.root.querySelector('[data-fact="range"]').textContent.includes(`${feb} 29, 2024`));
    assert.ok(hDenver.root.querySelector('.fp-review-meta').textContent.includes(`${feb} 29, 2024`));

    // Open confirm modal and verify returned dispose() closes it cleanly.
    hDenver.root.querySelector('[data-action="turn-off"]').click();
    await flush();
    assert.notStrictEqual(hDenver.root.querySelector('[data-modal="turn-off-folder-photos"]'), null);
    hDenver.dispose();
    assert.strictEqual(hDenver.root.querySelector('[data-modal="turn-off-folder-photos"]'), null, 'dispose closes open confirm modal');

    const hUtc = makeHarness(manifestDir, {
      'GET /app/sources/api/folders/f-trips/photos/status': { status: 200, body: mkSnap('2024-03-01T00:00:00Z', '2024-03-01T00:00:00Z') },
      'GET /app/sources/api/folders/f-trips/photos/review': {
        status: 200,
        body: { candidates: [{ candidate_id: 'tz-1', item_id: 'tz-1', relative_path: 'tz.jpg', bucket: 'undated', captured_at: '2024-03-01T00:00:00Z' }] },
      },
    }, { timeZone: 'UTC' });
    await settle();
    assert.ok(hUtc.root.querySelector('[data-fact="range"]').textContent.includes(`${mar} 1, 2024`));
    assert.ok(hUtc.root.querySelector('.fp-review-meta').textContent.includes(`${mar} 1, 2024`));
    hUtc.dispose();
  });

  await test('calm on + volume_offline renders neutral notice without needs_attention pill and keeps controls usable', async () => {
    const h = makeHarness(manifestDir, {
      'GET /app/sources/api/folders/f-trips/photos/status': {
        status: 200,
        body: baseSnap({
          state: 'on',
          substate: 'volume_offline',
          attention: null,
          counts: { in_journal: 12, selected: 14, received: 12, waiting_on_device: 2 },
          dashboard: { device_label: 'Work Mac' },
        }),
      },
      'GET /app/sources/api/folders/f-trips/photos/review': {
        status: 200,
        body: { candidates: [] },
      },
    });
    await settle();
    assert.strictEqual(h.root.querySelector('.ss-pill').getAttribute('data-state'), 'on');
    assert.strictEqual(h.root.querySelector('.ss-notice.err'), null, 'volume_offline must not render red error notice');
    assert.notStrictEqual(h.root.querySelector('.ss-notice'), null, 'volume_offline renders calm neutral notice');
    assert.ok(h.i18nCalls.some((c) => c.key === 'journal.window.sources.folders.photos.attn.volume.offline'));
    assert.notStrictEqual(h.root.querySelector('[data-action="pause"]'), null, 'controls remain usable while drive is offline');
    h.dispose();
  });

  await test('choose omits /app/health/ and zero-backfill gloss, review fold toggle does not loop, modal survives 2s polls, and failed interpretation rolls back', async () => {
    const store = new Map();
    const sessionStorage = {
      getItem: (k) => (store.has(k) ? store.get(k) : null),
      setItem: (k, v) => { store.set(k, String(v)); },
      removeItem: (k) => { store.delete(k); },
    };

    // 1. Choose: zero /app/health/, plain gloss on non-zero, omitted on none, sessionStorage draft survives remount, failed interpretation rolls back.
    let failInterp = true;
    const chooseSnap = baseSnap({ state: 'setting_up', substate: 'choose', interpretation: 'mixed' });
    const hChoose = makeHarness(manifestDir, {
      'GET /app/sources/api/folders/f-trips/photos/status': { status: 200, body: chooseSnap },
      'POST /app/sources/api/folders/f-trips/photos/configure': () => (
        failInterp ? { status: 500, body: { code: 'err' } } : { status: 200, body: baseSnap({ state: 'on', substate: 'steady', dashboard: { chosen_range: 'none' } }) }
      ),
    }, { sessionStorage });
    await settle();
    assert.strictEqual(hChoose.root.querySelectorAll('a[href="/app/health/"]').length, 0, 'choose must not render /app/health/ link');
    assert.ok(hChoose.root.textContent.includes(hChoose.i18n.render('journal.window.sources.folders.photos.estimate.gloss.two')));

    const noneRadio = hChoose.root.querySelector('input[name="folder-photos-range"][value="none"]');
    noneRadio.checked = true;
    noneRadio.fire({ type: 'change', target: noneRadio });
    assert.strictEqual(hChoose.root.textContent.includes(hChoose.i18n.render('journal.window.sources.folders.photos.estimate.gloss.two')), false, 'none range omits older-history pause gloss');

    const keepCb = hChoose.root.querySelector('input[data-choose-keep-originals]');
    if (keepCb) {
      keepCb.checked = true;
      keepCb.fire({ type: 'change', target: keepCb });
    }

    // Failed live interpretation rolls back radio to 'mixed'.
    const personalRadio = hChoose.root.querySelector('input[name="folder-photos-kind"][value="personal_photo_collection"]');
    personalRadio.checked = true;
    personalRadio.fire({ type: 'change', target: personalRadio });
    await settle();
    assert.strictEqual(hChoose.root.querySelector('input[name="folder-photos-kind"][value="mixed"]').checked, true, 'failed interpretation POST rolls back selectedInterpretation');
    hChoose.dispose();

    // Remount restores sessionStorage range draft.
    const hRemount = makeHarness(manifestDir, {
      'GET /app/sources/api/folders/f-trips/photos/status': { status: 200, body: chooseSnap },
    }, { sessionStorage });
    await settle();
    assert.strictEqual(hRemount.root.querySelector('input[name="folder-photos-range"][value="none"]').checked, true, 'sessionStorage draft restores range');
    hRemount.dispose();

    // 2. Collapsed Reviewable Photos <details> recreated with `open` firing synthetic toggle does NOT loop;
    // unchanged 2s poll skips rebuild; open modal survives changed 2s poll & flushes on cancel; visibilitychange pauses/resumes.
    let pollCount = 0;
    let bringingReviewCalls = 0;
    const hBring = makeHarness(manifestDir, {
      'GET /app/sources/api/folders/f-trips/photos/status': () => {
        pollCount += 1;
        return {
          status: 200,
          body: baseSnap({
            state: 'on',
            substate: 'bringing_in',
            selection_revision: pollCount >= 3 ? 2 : 1,
            counts: { selected: 20, received: pollCount >= 3 ? 12 : 8, in_journal: pollCount >= 3 ? 12 : 8, waiting_on_device: 8, left_out: 2, left_out_reasons: { videos: 2 } },
            dashboard: { chosen_range: '1y', reviewable_counts: { undated: 0, uncertain: 0, left_out: 2 } },
          }),
        };
      },
      'GET /app/sources/api/folders/f-trips/photos/review': () => {
        bringingReviewCalls += 1;
        return { status: 200, body: { candidates: [{ candidate_id: 'c-1', item_id: 'c-1', relative_path: 'a.jpg', bucket: 'left_out', captured_at: null }] } };
      },
    });
    await settle();
    assert.ok(hBring.root.querySelectorAll('a[href="/app/health/"]').length >= 1, 'committed bringing_in retains /app/health/ link');

    // Open collapsed review fold; firing synthetic toggle on the recreated `<details open>` must NOT re-trigger fetchReview.
    const revFold = hBring.root.querySelector('[data-fold-id="review-collapsed"]');
    assert.notStrictEqual(revFold, null, 'bringing_in with only left_out renders collapsed reviewable photos fold');
    revFold.open = true;
    revFold.fire({ type: 'toggle', target: revFold });
    await settle();
    assert.strictEqual(bringingReviewCalls, 1, 'opening collapsed review fold fetches review once');
    const recreatedRevFold = hBring.root.querySelector('[data-fold-id="review-collapsed"]');
    assert.strictEqual(recreatedRevFold.open, true);
    recreatedRevFold.fire({ type: 'toggle', target: recreatedRevFold });
    await settle();
    assert.strictEqual(bringingReviewCalls, 1, 'synthetic toggle on already-open recreated fold does not loop');

    // Open left-out fold and verify unchanged poll skips rebuild; open Turn-Off modal and verify changed poll defers repaint until Cancel.
    const loFold = hBring.root.querySelector('[data-fold-id="left-out"]');
    assert.notStrictEqual(loFold, null);
    loFold.open = true;
    loFold.fire({ type: 'toggle', target: loFold });

    const cardBefore = hBring.root.querySelector('.sources-detail-card');
    const [tid1, t1] = [...hBring.timers.entries()][0];
    hBring.timers.delete(tid1);
    t1.fn();
    await settle();
    assert.strictEqual(hBring.root.querySelector('.sources-detail-card'), cardBefore, 'unchanged poll skips DOM rebuild');

    hBring.root.querySelector('[data-action="turn-off"]').click();
    await flush();
    assert.notStrictEqual(hBring.root.querySelector('[data-modal="turn-off-folder-photos"]'), null);
    const [tid2, t2] = [...hBring.timers.entries()][0];
    hBring.timers.delete(tid2);
    t2.fn();
    await settle();
    assert.notStrictEqual(hBring.root.querySelector('[data-modal="turn-off-folder-photos"]'), null, 'changed 2s poll does not destroy open modal');
    assert.strictEqual(bringingReviewCalls, 1, 'review reload deferred while modal is open');
    hBring.root.querySelector('[data-modal="turn-off-folder-photos"] [data-modal-cancel]').click();
    await settle();
    assert.strictEqual(hBring.root.querySelector('[data-modal="turn-off-folder-photos"]'), null);
    assert.strictEqual(bringingReviewCalls, 2, 'deferred selection_revision review reload flushes on modal cancel');
    assert.strictEqual(hBring.root.querySelector('[data-fold-id="left-out"]').hasAttribute('open'), true, 'left-out fold survives deferred repaint');

    // Visibility hidden pauses polling; visible re-arms polling.
    hBring.doc.visibilityState = 'hidden';
    hBring.doc.fire({ type: 'visibilitychange' });
    assert.strictEqual(hBring.timers.size, 0, 'hidden tab pauses folder photos polling');
    hBring.doc.visibilityState = 'visible';
    hBring.doc.fire({ type: 'visibilitychange' });
    assert.strictEqual(hBring.timers.size, 1, 'visible tab re-arms folder photos polling');
    hBring.dispose();
  });

  return cases;
};
