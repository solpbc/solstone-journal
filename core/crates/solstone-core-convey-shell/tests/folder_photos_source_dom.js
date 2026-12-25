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
const sourceShell = require('./source_shell.js');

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
  const readyStates = [];
  const i18nCalls = [];
  let badgeRefreshes = 0;

  const location = Object.assign({
    pathname: '/app/sources/folders/f-trips',
    search: '?device_cid=sha256%3Adev1',
  }, locOpts || {});

  const winTarget = new Target();

  async function answer({ url, method, body }) {
    requests.push({ method, url, body });
    const handler = routes[`${method} ${url}`] || routes[`${method} ${url.split('?')[0]}`];
    if (!handler) return { status: 404, body: { code: 'not_found' } };
    return typeof handler === 'function' ? handler(body, url) : handler;
  }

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

  const shell = sourceShell(manifestDir, {
    context: sandbox, window: sandbox, document: doc, answer,
    extras: { now: () => NOW, timeZone: (locOpts && locOpts.timeZone) || ZONE },
  });
  const { ctx } = shell.mount('folder-photos', root, (one) => readyStates.push(one), { slug: 'folder-photos', folderId: location.pathname.split('/').pop() });

  return {
    doc,
    root,
    ctx,
    location,
    requests,
    shell,
    timers: shell.timers,
    readyStates,
    i18nCalls,
    i18n: { render: realRender },
    frame: sandbox.SolSelectiveSync,
    badgeRefreshes: () => badgeRefreshes,
    firePopstate: () => winTarget.fire({ type: 'popstate' }),
    dispose: shell.dispose,
    runTimers: () => shell.tick(),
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
    assert.ok(hScan.root.querySelector('[role="progressbar"]') === null, 'no fake 0% bar when total === 0');
    assert.strictEqual(hScan.timers.size, 1);
    hScan.runTimers();
    await settle();
    assert.ok(hScan.root.querySelector('[role="progressbar"]') !== null, 'bar appears once total > 0');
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
    assert.ok(h.root.querySelector('a[href="/app/import/"]') === null, 'no dead-end import link on recognized export notice');
    assert.ok(h.root.querySelector('[data-upgraded-banner]') !== null);
    assert.strictEqual(h.root.querySelector('input[name="folder-photos-range"]:checked').value, 'none');
    assert.ok(h.root.querySelector('[data-estimate-segments]') !== null);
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
    assert.ok(h.root.querySelector('[data-widen-panel]') !== null);
    assert.strictEqual(h.requests.filter((r) => r.method === 'POST').length, 0);

    // Confirm widen -> sends widen_range.
    h.root.querySelector('[data-action="widen-confirm"]').click();
    await settle();
    assert.strictEqual(h.requests.filter((r) => r.method === 'POST')[0].body.widen_range, '30d');

    // Facts list carries originals, duplicates, unavailable breakdown, trashed, and journal link points to /app/items/?kind=photos.
    assert.ok(h.root.querySelector('[data-fact="originals"]') !== null);
    assert.ok(h.root.querySelector('[data-fact="duplicates"]') !== null);
    assert.ok(h.root.querySelector('[data-fact="unavailable"]') !== null);
    assert.ok(h.root.querySelector('[data-fact="trashed"]') !== null);
    assert.strictEqual(h.root.querySelector('.fp-view-journal').getAttribute('href'), '/app/items/?kind=photos');

    // Routine-only review card starts collapsed inside <details> and does not fetch /review until opened.
    assert.strictEqual(h.requests.filter((r) => r.url.includes('/photos/review')).length, 0);
    const fold = h.root.querySelector('[data-folder-review-card] details');
    assert.ok(fold !== null);

    // This folder holds originals from before, so it isn't said to keep only small copies.
    const note = () => h.root.querySelector('.ss-boundary-notes').textContent;
    const smallCopies = globalThis.JournalI18n.render('journal.window.sources.folders.photos.steady.boundary.small.copy');
    assert.ok(!note().includes(smallCopies));
    const none = Object.assign({}, steadySnap, { counts: Object.assign({}, steadySnap.counts, { selected_originals: 0 }) });
    const without = makeHarness(manifestDir, {
      'GET /app/sources/api/folders/f-trips/photos/status': { status: 200, body: none },
      'GET /app/sources/api/folders/f-trips/photos/review': { status: 200, body: { candidates: [] } },
    }, { search: '?device_cid=sha256%3Adev1' });
    await settle();
    assert.ok(without.root.querySelector('.ss-boundary-notes').textContent.includes(smallCopies));
    without.dispose();

    // Tier 1 keep_originals saves immediately and displays .ss-toggle-saved.
    const steadyOrig = h.root.querySelector('[data-keep-originals="steady"]');
    steadyOrig.checked = true;
    steadyOrig.fire({ type: 'change', target: steadyOrig });
    await settle();
    assert.ok(h.root.querySelector('.ss-toggle-saved') !== null);

    // Tier 2 steady interpretation change requires modal confirmation before POST.
    const postsBeforeModal = h.requests.filter((r) => r.method === 'POST').length;
    const steadyPersonal = h.root.querySelector('input[name="folder-photos-kind-steady"][value="personal_photo_collection"]');
    steadyPersonal.checked = true;
    steadyPersonal.fire({ type: 'change', target: steadyPersonal });
    await flush();
    assert.ok(h.root.querySelector('[data-modal="change-folder-kind"]') !== null);
    assert.strictEqual(h.requests.filter((r) => r.method === 'POST').length, postsBeforeModal);
    h.root.querySelector('[data-modal-confirm]').click();
    await settle();
    assert.strictEqual(h.requests.filter((r) => r.method === 'POST').slice(-1)[0].body.interpretation, 'personal_photo_collection');

    // Turn off opens 3-beat modal including mixed-folder paragraph, then transitions to calm off.
    h.root.querySelector('[data-action="turn-off"]').click();
    await flush();
    const modal = h.root.querySelector('[data-modal="turn-off-folder-photos"]');
    assert.ok(modal !== null);
    assert.strictEqual(modal.querySelectorAll('.ss-modal-body p').length, 4, 'includes conditional mixed-folder paragraph');
    modal.querySelector('[data-modal-confirm]').click();
    await settle();
    assert.strictEqual(h.root.querySelector('.ss-pill').getAttribute('data-state'), 'off');
    assert.ok(h.root.querySelector('[data-action="turn-off"]') === null);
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
      'POST /app/sources/api/folders/f-trips/photos/configure': { status: 409, body: { reason_code: 'journal_write_failed' } },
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
    assert.ok(hBring.root.querySelector('[data-fact="in_journal"]') !== null, 'facts stay visible while bringing in');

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
    assert.ok(hAttn.root.querySelector('[data-action="retry-load"]') === null, 'zero fake retry button in needs_attention');
    assert.ok(hAttn.root.querySelector('[data-action="review-include"]') === null, 'review include buttons hidden in needs_attention');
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
    assert.ok(h1.root.querySelector('[data-review-candidate="b-cand-1"]') !== null, 'B review row loaded');
    h1.root.querySelector('[data-action="turn-off"]').click();
    await flush();
    assert.ok(h1.root.querySelector('[data-modal="turn-off-folder-photos"]') !== null, 'B confirm modal open');

    // Now settle A's delayed review (200) and A's delayed turn-off confirm (405 error).
    aReviewDef.resolve({
      status: 200,
      body: { candidates: [{ candidate_id: 'a-stale-cand', item_id: 'a-stale-cand', relative_path: 'a_stale.jpg', bucket: 'undated', captured_at: null }] },
    });
    aModalDef.resolve({ status: 405, body: { reason_code: 'read_only' } });
    await settle();

    // B's modal, review rows, device, and absence of error banner are completely untouched.
    assert.strictEqual(h1.root.querySelector('.sources-detail-card').getAttribute('data-device-cid'), 'sha256:dev2');
    assert.ok(h1.root.querySelector('[data-modal="turn-off-folder-photos"]') !== null, 'late A confirm error must not close or repaint over B modal');
    assert.ok(h1.root.querySelector('[data-review-candidate="b-cand-1"]') !== null, 'B review row preserved');
    assert.ok(h1.root.querySelector('[data-review-candidate="a-stale-cand"]') === null, 'A stale review row never rendered on B');
    assert.ok(h1.root.querySelector('.ss-notice.warn') === null, 'A 405 error never shown on B');

    // B's modal still closes via Escape keyboard control.
    h1.doc.fire({ type: 'keydown', key: 'Escape' });
    await flush();
    assert.ok(h1.root.querySelector('[data-modal="turn-off-folder-photos"]') === null, 'Escape closes B modal');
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
    assert.ok(h2.root.querySelector('.ss-notice.err') === null, 'late A 500 error never shown on B');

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

    assert.ok(h.root.querySelector('[data-widen-panel]') !== null, 'initial dev1 &action=history opens widen');
    assert.strictEqual(h.requests.filter((r) => r.method === 'POST').length, 0);

    // Switch to dev2 WITHOUT action=history -> widen resets closed, zero POSTs.
    h.location.search = '?device_cid=sha256%3Adev2';
    h.firePopstate();
    await settle();
    assert.strictEqual(h.root.querySelector('.sources-detail-card').getAttribute('data-device-cid'), 'sha256:dev2');
    assert.ok(h.root.querySelector('[data-widen-panel]') === null, 'leaving &action=history closes widen');
    assert.strictEqual(h.requests.filter((r) => r.method === 'POST').length, 0);

    // Switch to dev2 WITH action=history -> widen opens for dev2, zero POSTs.
    h.location.search = '?device_cid=sha256%3Adev2&action=history';
    h.firePopstate();
    await settle();
    assert.strictEqual(h.root.querySelector('.sources-detail-card').getAttribute('data-device-cid'), 'sha256:dev2');
    assert.ok(h.root.querySelector('[data-widen-panel]') !== null, 'popstate to dev2&action=history opens widen');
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
    assert.ok(hDenver.root.querySelector('[data-modal="turn-off-folder-photos"]') !== null);
    hDenver.dispose();
    assert.ok(hDenver.root.querySelector('[data-modal="turn-off-folder-photos"]') === null, 'dispose closes open confirm modal');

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
    assert.ok(h.root.querySelector('.ss-notice.err') === null, 'volume_offline must not render red error notice');
    assert.ok(h.root.querySelector('.ss-notice') !== null, 'volume_offline renders calm neutral notice');
    assert.ok(h.i18nCalls.some((c) => c.key === 'journal.window.sources.folders.photos.attn.volume.offline'));
    assert.ok(h.root.querySelector('[data-action="pause"]') !== null, 'controls remain usable while drive is offline');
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
    assert.ok(revFold !== null, 'bringing_in with only left_out renders collapsed reviewable photos fold');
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
    assert.ok(loFold !== null);
    loFold.open = true;
    loFold.fire({ type: 'toggle', target: loFold });

    const cardBefore = hBring.root.querySelector('.sources-detail-card');
    const [tid1, t1] = [...hBring.timers.entries()][0];
    hBring.timers.delete(tid1);
    t1.fn();
    await settle();
    assert.ok(hBring.root.querySelector('.sources-detail-card') === cardBefore, 'unchanged poll skips DOM rebuild');

    hBring.root.querySelector('[data-action="turn-off"]').click();
    await flush();
    assert.ok(hBring.root.querySelector('[data-modal="turn-off-folder-photos"]') !== null);
    const [tid2, t2] = [...hBring.timers.entries()][0];
    hBring.timers.delete(tid2);
    t2.fn();
    await settle();
    assert.ok(hBring.root.querySelector('[data-modal="turn-off-folder-photos"]') !== null, 'changed 2s poll does not destroy open modal');
    assert.strictEqual(bringingReviewCalls, 1, 'review reload deferred while modal is open');
    hBring.root.querySelector('[data-modal="turn-off-folder-photos"] [data-modal-cancel]').click();
    await settle();
    assert.ok(hBring.root.querySelector('[data-modal="turn-off-folder-photos"]') === null);
    assert.strictEqual(bringingReviewCalls, 2, 'deferred selection_revision review reload flushes on modal cancel');
    assert.strictEqual(hBring.root.querySelector('[data-fold-id="left-out"]').hasAttribute('open'), true, 'left-out fold survives deferred repaint');

    // Visibility hidden pauses polling; visible re-arms polling.
    hBring.doc.visibilityState = 'hidden';
    hBring.doc.fire({ type: 'visibilitychange' });
    assert.strictEqual(hBring.timers.size, 0, 'hidden tab pauses folder photos polling');
    await hBring.shell.show(true);
    assert.strictEqual(hBring.timers.size, 1, 'visible tab re-arms folder photos polling');
    hBring.dispose();
  });

  const { LOST } = sourceShell;
  const REFUSED = { status: 403, body: { error: 'access has ended here', reason_code: 'pl_revoked' } };
  const UNSURE = 'journal.window.shared.write.unconfirmed';
  const ERROR = 'journal.window.sources.folders.photos.error.';
  const PHOTO = (id) => ({ candidate_id: id, item_id: id, relative_path: `${id}.jpg`, bucket: 'undated', captured_at: null });
  const CHOOSE = { state: 'setting_up', substate: 'choose' };
  const STEADY = { state: 'on', substate: 'steady', dashboard: { chosen_range: '30d' } };
  const LEFT = { counts: { left_out: 2, left_out_reasons: { undated: 2 } }, dashboard: { chosen_range: '30d', reviewable_counts: { undated: 2, uncertain: 0, left_out: 2 } } };

  // A journal in memory, with one folder of each of two devices. `fate` is what becomes of the next
  // change: carried out and answered (null), carried out with its reply lost
  // ('500', 'cut', 'silent'), not carried out and not answered ('gone'),
  // carried out only when `land()` is called ('late'), or an answer of its own.
  async function open(patch, readFails = null) {
    const j = {
      snap: baseSnap(patch),
      other: baseSnap({ ...STEADY, display_name: 'Scans', collection: { kind: 'folder', device_cid: 'sha256:dev2', folder_id: 'f-trips' } }),
      left: [PHOTO('p1'), PHOTO('p2')], fate: null, made: 0, sent: [], land: null, readFails, reviewFails: null,
    };
    function make(body) {
      j.made += 1;
      const snap = { ...j.snap, dashboard: { ...j.snap.dashboard } };
      if (body.interpretation) snap.interpretation = body.interpretation;
      if (body.keep_originals !== undefined) snap.keep_originals = body.keep_originals;
      if (body.range || body.widen_range) {
        snap.dashboard.chosen_range = body.range || body.widen_range;
        Object.assign(snap, { state: 'on', substate: 'steady' });
      }
      if (body.paused !== undefined) Object.assign(snap, body.paused ? { state: 'paused', substate: 'paused' } : { state: 'on', substate: 'steady' });
      if (body.turn_off) Object.assign(snap, { state: 'off', substate: 'off' });
      if (body.keep_candidate_ids) {
        j.left = j.left.filter((one) => !body.keep_candidate_ids.includes(one.candidate_id));
        const { none = 0 } = snap.dashboard.extra_kept_by_range || {};
        snap.dashboard.extra_kept_by_range = { none: none + 1 };
      }
      j.snap = snap;
      return snap;
    }
    const base = '/app/sources/api/folders/f-trips/photos/';
    const routes = {
      [`GET ${base}status`]: (_body, url) => j.readFails || { status: 200, body: url.includes('dev2') ? j.other : j.snap },
      [`GET ${base}review`]: () => j.reviewFails || { status: 200, body: { candidates: j.left } },
      [`POST ${base}configure`]: (body) => {
        const { fate } = j;
        j.sent.push(body);
        if (fate === 'gone') return LOST;
        if (fate === 'late') {
          j.land = () => make(body);
          return LOST;
        }
        if (fate && typeof fate === 'object') return fate;
        if (fate === 'slow') return new Promise((resolve) => { j.answer = () => resolve({ status: 200, body: make(body) }); j.turnAway = () => resolve(sourceShell.TURNED_AWAY); });
        const out = make(body);
        if (fate === 'held') return new Promise((resolve) => { j.answer = () => resolve({ status: 200, body: out }); });
        if (fate === '500') return { status: 500, body: { error: 'x', reason_code: 'folders_write_failed' } };
        if (fate === 'cut') return { cut: true };
        if (fate === 'silent') return LOST;
        return { status: 200, body: out };
      },
    };
    const h = makeHarness(manifestDir, routes);
    await settle();
    return { h, j };
  }
  const press = async (h, selector) => {
    const button = h.root.querySelector(selector);
    assert.ok(button, selector);
    button.click();
    await settle();
  };
  const tick = async (h, selector, on = true) => {
    const box = h.root.querySelector(selector);
    assert.ok(box, selector);
    box.checked = on;
    box.fire({ type: 'change', target: box });
    await settle();
  };
  const text = (h) => h.root.textContent;
  const says = (h, key) => text(h).includes(h.i18n.render(key));
  const pill = (h) => h.root.querySelector('.ss-pill').getAttribute('data-state');
  const go = async (h, device) => {
    h.location.search = `?device_cid=sha256%3A${device}`;
    h.firePopstate();
    await settle();
  };
  const comeBack = async (h) => {
    await h.shell.show(false);
    await h.shell.show(true);
    await settle();
  };

  const CHANGES = {
    choose: {
      snap: CHOOSE,
      async fill(h) {
        await tick(h, 'input[name="folder-photos-range"][value="6m"]');
        await tick(h, '[data-keep-originals="choose"]');
      },
      async press(h) {
        await this.fill(h);
        const form = h.root.querySelector('[data-folder-choose-form]');
        form.fire({ type: 'submit', target: form, preventDefault() {} });
        await settle();
      },
      made: (h, j) => pill(h) === 'on' && j.snap.dashboard.chosen_range === '6m',
      kept: (h) => h.root.querySelector('input[name="folder-photos-range"]:checked').value === '6m' && h.root.querySelector('[data-keep-originals="choose"]').checked,
    },
    interpretation: {
      snap: CHOOSE,
      press: (h) => tick(h, 'input[name="folder-photos-kind"][value="personal_photo_collection"]'),
      made: (h) => h.root.querySelector('input[name="folder-photos-kind"]:checked').value === 'personal_photo_collection',
      again: true,
    },
    widen: {
      snap: STEADY,
      async fill(h) {
        if (h.root.querySelector('[data-widen-panel]')) return;
        await press(h, '[data-action="widen-open"]');
        await tick(h, 'input[name="folder-photos-widen-range"][value="1y"]');
      },
      async press(h) {
        await this.fill(h);
        await press(h, '[data-action="widen-confirm"]');
      },
      made: (h, j) => !h.root.querySelector('[data-widen-panel]') && j.snap.dashboard.chosen_range === '1y',
      kept: (h) => h.root.querySelector('input[name="folder-photos-widen-range"]:checked').value === '1y',
    },
    pause: { snap: STEADY, press: (h) => press(h, '[data-action="pause"]'), made: (h) => pill(h) === 'paused', again: true },
    resume: { snap: { ...STEADY, state: 'paused', substate: 'paused' }, press: (h) => press(h, '[data-action="resume"]'), made: (h) => pill(h) === 'on', again: true },
    originals: {
      snap: STEADY,
      press: (h) => tick(h, '[data-keep-originals="steady"]'),
      made: (h) => h.root.querySelector('[data-keep-originals="steady"]').checked && says(h, 'journal.window.sources.folders.photos.originals.saved'),
      again: true,
    },
    kind: {
      snap: STEADY,
      press: async (h) => {
        await tick(h, 'input[name="folder-photos-kind-steady"][value="personal_photo_collection"]');
        await press(h, '[data-modal-confirm]');
      },
      made: (h) => h.root.querySelector('input[name="folder-photos-kind-steady"]:checked').value === 'personal_photo_collection',
      again: true,
    },
    turnOff: {
      snap: STEADY,
      ask: (h) => press(h, '[data-action="turn-off"]'),
      async press(h) {
        await this.ask(h);
        await press(h, '[data-modal-confirm]');
      },
      made: (h) => pill(h) === 'off',
    },
    include: {
      snap: { ...STEADY, ...LEFT },
      press: (h) => press(h, '[data-candidate-id="p1"]'),
      made: (h) => !h.root.querySelector('[data-review-candidate="p1"]') && says(h, 'journal.window.sources.folders.photos.review.included.active'),
    },
  };

  for (const [name, change] of Object.entries(CHANGES)) {
    for (const fate of ['500', 'cut', 'silent']) {
      await test(`${name}: made, and its reply lost (${fate}), it is shown as made`, async () => {
        const { h, j } = await open(change.snap);
        j.fate = fate;
        await change.press(h);
        assert.ok(change.made(h, j), text(h).slice(0, 300));
        assert.ok(!says(h, UNSURE) && !says(h, `${ERROR}action`));
        assert.deepStrictEqual([j.sent.length, j.made], [1, 1]);
        h.dispose();
      });
    }

    await test(`${name}: with no answer and nothing made, it says so, keeps what was picked, and asks before it goes again`, async () => {
      const { h, j } = await open(change.snap);
      j.fate = 'gone';
      await change.press(h);
      assert.ok(says(h, UNSURE));
      assert.ok(!change.made(h, j));
      if (change.kept) assert.ok(change.kept(h));
      assert.strictEqual(h.root.querySelectorAll('button').filter((button) => button.disabled).length, 0);
      j.fate = null;
      await change.press(h);
      if (!change.again) {
        assert.strictEqual(h.shell.questions.length, 1);
        assert.strictEqual(j.sent.length, 1, 'nothing goes without a yes');
        h.shell.say(true);
        await change.press(h);
      }
      assert.deepStrictEqual([j.sent.length, j.made], [2, 1]);
      assert.ok(change.made(h, j));
      assert.ok(!says(h, UNSURE));
      h.dispose();
    });

    await test(`${name}: one that lands later is shown on return`, async () => {
      const { h, j } = await open(change.snap);
      j.fate = 'late';
      await change.press(h);
      assert.ok(says(h, UNSURE));
      j.land();
      await comeBack(h);
      assert.ok(change.made(h, j));
      assert.ok(!says(h, UNSURE));
      h.dispose();
    });

    await test(`${name}: refused, it says why`, async () => {
      for (const [status, reason, line] of [
        [403, 'pl_revoked', ''], [400, 'invalid_request', 'action'], [405, 'read_only', 'readonly'], [409, 'journal_write_failed', 'restore'],
      ]) {
        const { h, j } = await open(change.snap);
        j.fate = { status, body: { error: 'access has ended here', reason_code: reason } };
        await change.press(h);
        assert.ok(line ? says(h, ERROR + line) : text(h).includes('access has ended here'), reason);
        assert.ok(!says(h, UNSURE) && !change.made(h, j), reason);
        assert.deepStrictEqual(h.shell.endings, [reason === 'pl_revoked' ? 'denied' : 'refused']);
        assert.deepStrictEqual([j.sent.length, j.made], [1, 0]);
        h.dispose();
      }
    });
  }

  await sourceShell.lockCases(test, CHANGES, {
    open: (change) => open(change.snap),
    unsure: (h) => says(h, UNSURE),
    status: '/app/sources/api/folders/f-trips/photos/status',
    idle: Object.fromEntries([['steady', 'steady'], ['while it polls', 'bringing_in']].map(([name, substate]) => [name, {
      change: { ...CHANGES.pause, snap: { ...STEADY, substate } },
      move(j) { j.snap = { ...j.snap, display_name: 'Trips since' }; },
      shows: (h) => text(h).includes('Trips since'),
    }])),
  });

  await test('a photo that is gone from the list for another reason, or another one that was added, doesn’t show it as added', async () => {
    for (const [left, none] of [[['p2'], 0], [['p1'], 1]]) {
      const { h, j } = await open(CHANGES.include.snap);
      let answer = null;
      j.fate = new Promise((resolve) => { answer = resolve; });
      await CHANGES.include.press(h);
      j.left = left.map(PHOTO);
      j.snap.dashboard.extra_kept_by_range = { none };
      answer(LOST);
      await settle();
      assert.ok(says(h, UNSURE));
      assert.ok(!says(h, 'journal.window.sources.folders.photos.review.included.active'));
      h.dispose();
    }
  });

  await test('an owner who leaves before a photo could be added is told that it wasn’t', async () => {
    const { h, j } = await open(CHANGES.include.snap);
    let release = null;
    j.reviewFails = new Promise((resolve) => { release = () => resolve({ status: 200, body: { candidates: j.left } }); });
    await CHANGES.include.press(h);
    h.dispose();
    release();
    await settle();
    assert.deepStrictEqual(j.sent, []);
    assert.deepStrictEqual(h.shell.notices.map((notice) => notice.title), [h.i18n.render('journal.window.shared.write.not.sent')]);
  });

  await test('a return while a change is out is read for once that change has ended', async () => {
    const { h, j } = await open(STEADY);
    let answer = null;
    j.fate = new Promise((resolve) => { answer = resolve; });
    await press(h, '[data-action="pause"]');
    await h.shell.show(false);
    j.snap = { ...j.snap, display_name: 'Trips since' };
    await h.shell.show(true);
    assert.ok(!text(h).includes('Trips since'));
    answer(REFUSED);
    await settle();
    assert.ok(text(h).includes('Trips since'));
    h.dispose();
  });

  await test('a choice is confirmed only by the very one that was sent', async () => {
    for (const other of [
      { substate: 'choose', state: 'setting_up' }, { interpretation: 'personal_photo_collection' }, { keep_originals: false }, { dashboard: { chosen_range: '1y' } },
    ]) {
      const { h, j } = await open(CHOOSE);
      j.fate = 'gone';
      j.snap = baseSnap({ state: 'on', substate: 'steady', keep_originals: true, dashboard: { chosen_range: '6m' }, ...other });
      await CHANGES.choose.press(h);
      assert.ok(says(h, UNSURE), JSON.stringify(other));
      h.dispose();
    }
  });

  await test('a change of a folder the owner has left stays off the one on the page, and is told by name only when it didn’t go well', async () => {
    const trips = '?device_cid=sha256%3Adev1';
    for (const [fate, told] of [['gone', true], [{ status: 400, body: { error: 'x', reason_code: 'invalid_request' } }, true], ['silent', false], [null, false]]) {
      const { h, j } = await open(STEADY);
      j.fate = new Promise((resolve) => { j.answer = resolve; });
      await press(h, '[data-action="pause"]');
      const paused = { ...j.snap, state: 'paused', substate: 'paused' };
      if (!told) j.snap = paused;
      await go(h, 'dev2');
      j.answer(fate === null ? { status: 200, body: paused } : typeof fate === 'object' ? fate : LOST);
      await settle();
      assert.strictEqual(h.root.querySelector('.sources-detail-card').getAttribute('data-device-cid'), 'sha256:dev2');
      assert.strictEqual(pill(h), 'on');
      assert.strictEqual(h.root.querySelectorAll('.ss-notice.err').length, 0);
      assert.strictEqual(h.shell.notices.length, told ? 1 : 0);
      if (told) {
        const [notice] = h.shell.notices;
        assert.strictEqual(notice.message, 'Trips');
        assert.strictEqual(notice.action, '/app/sources/folders/f-trips' + trips);
        assert.strictEqual(notice.title, h.i18n.render(fate === 'gone' ? UNSURE : `${ERROR}action`));
      }
      h.dispose();
    }
  });

  await test('an owner who left a folder and came back sees there what became of the change', async () => {
    for (const fate of ['silent', 'gone']) {
      const { h, j } = await open(STEADY);
      j.fate = new Promise((resolve) => { j.answer = resolve; });
      await press(h, '[data-action="pause"]');
      await go(h, 'dev2');
      await go(h, 'dev1');
      assert.strictEqual(pill(h), 'on');
      if (fate === 'silent') j.snap = { ...j.snap, state: 'paused', substate: 'paused' };
      j.answer(LOST);
      await settle();
      assert.strictEqual(pill(h), fate === 'silent' ? 'paused' : 'on');
      assert.strictEqual(says(h, UNSURE), fate === 'gone');
      assert.strictEqual(h.shell.notices.length, 0);
      h.dispose();
    }
  });

  await test('two changes of one folder that overlap both end up on the page, whichever is answered first', async () => {
    const { h, j } = await open({ ...CHOOSE, ...LEFT, dashboard: { reviewable_counts: { undated: 2, uncertain: 0, left_out: 2 } } });
    const answers = [];
    const hold = () => { j.fate = new Promise((resolve) => { answers.push(resolve); }); };
    hold();
    await tick(h, 'input[name="folder-photos-kind"][value="personal_photo_collection"]');
    const before = j.snap;
    hold();
    await press(h, '[data-candidate-id="p1"]');
    // The later one is answered from before the first was made.
    j.left = [PHOTO('p2')];
    answers[1]({ status: 200, body: before });
    await settle();
    j.snap = { ...before, interpretation: 'personal_photo_collection' };
    answers[0]({ status: 200, body: j.snap });
    await settle();
    assert.strictEqual(h.root.querySelector('input[name="folder-photos-kind"]:checked').value, 'personal_photo_collection');
    assert.ok(!h.root.querySelector('[data-review-candidate="p1"]'));
    assert.ok(!h.root.querySelector('[data-action="choose-submit"]').disabled);
    h.dispose();
  });

  await test('a late reply from before a newer one doesn’t undo it', async () => {
    const { h, j } = await open({ ...CHOOSE, ...LEFT, dashboard: { reviewable_counts: { undated: 2, uncertain: 0, left_out: 2 } } });
    let answer = null;
    j.fate = new Promise((resolve) => { answer = resolve; });
    await tick(h, 'input[name="folder-photos-kind"][value="personal_photo_collection"]');
    const older = { ...j.snap, interpretation: 'personal_photo_collection' };
    j.snap = { ...older, display_name: 'Trips since' };
    j.fate = null;
    await press(h, '[data-candidate-id="p1"]');
    answer({ status: 200, body: older });
    await settle();
    assert.ok(text(h).includes('Trips since'));
    h.dispose();
  });

  await test('a write that failed part-way isn’t taken for a refusal', async () => {
    const { h, j } = await open(STEADY);
    j.fate = { status: 500, body: { error: 'x', reason_code: 'folders_write_failed' } };
    await CHANGES.turnOff.press(h);
    assert.ok(says(h, UNSURE));
    h.dispose();
  });

  await test('a change of one folder is not taken for one of another', async () => {
    const { h, j } = await open(STEADY);
    j.fate = 'gone';
    await CHANGES.turnOff.press(h);
    await go(h, 'dev2');
    j.fate = null;
    await CHANGES.turnOff.press(h);
    assert.strictEqual(h.shell.questions.length, 0);
    assert.strictEqual(j.sent.length, 2);
    h.dispose();
  });

  await test('two presses are one request', async () => {
    const { h, j } = await open(CHOOSE);
    let answer = null;
    j.fate = new Promise((resolve) => { answer = resolve; });
    const form = h.root.querySelector('[data-folder-choose-form]');
    form.fire({ type: 'submit', target: form, preventDefault() {} });
    form.fire({ type: 'submit', target: form, preventDefault() {} });
    await settle();
    assert.strictEqual(j.sent.length, 1);
    answer({ status: 500, body: {} });
    await settle();
    h.dispose();
  });

  await test('photos that couldn’t be read aren’t called none, those on the page stay, and the owner can ask again', async () => {
    const { h, j } = await open({ ...STEADY, ...LEFT });
    assert.ok(h.root.querySelector('[data-review-candidate="p1"]'));
    j.reviewFails = { status: 500, body: {} };
    j.snap = { ...j.snap, selection_revision: 'srev-2' };
    await comeBack(h);
    assert.ok(h.root.querySelector('[data-review-candidate="p1"]'));
    assert.ok(!says(h, 'journal.window.sources.folders.photos.review.empty'));
    j.reviewFails = null;
    j.left = [PHOTO('p2')];
    await comeBack(h);
    assert.ok(!h.root.querySelector('[data-review-candidate="p1"]'), 'it is asked for again on return');
    h.dispose();

    const first = await open(CHOOSE);
    first.j.reviewFails = { status: 500, body: {} };
    first.j.snap = baseSnap({ ...STEADY, ...LEFT });
    await comeBack(first.h);
    assert.ok(!says(first.h, 'journal.window.sources.folders.photos.review.empty'));
    assert.ok(says(first.h, `${ERROR}load`));
    first.j.reviewFails = null;
    await press(first.h, '[data-action="review-retry"]');
    assert.ok(first.h.root.querySelector('[data-review-candidate="p1"]'));
    assert.ok(!says(first.h, `${ERROR}load`));
    first.h.dispose();
  });

  await test('on a link slower than the poll there is one read at a time, and its answer is drawn', async () => {
    const { h, j } = await open({ state: 'on', substate: 'bringing_in', dashboard: { chosen_range: '30d' } });
    let release = null;
    let asked = 0;
    Object.defineProperty(j, 'readFails', {
      get() {
        asked += 1;
        return new Promise((resolve) => { release = resolve; });
      },
    });
    for (let i = 0; i < 5; i += 1) await h.shell.tick();
    assert.strictEqual(asked, 1);
    release({ status: 200, body: baseSnap({ ...STEADY, state: 'on', substate: 'bringing_in', counts: { ...baseSnap(STEADY).counts, received: 7654, in_journal: 7654 } }) });
    await settle();
    assert.ok(/7,?654/.test(h.root.textContent), 'the late answer is drawn');
    await h.shell.tick();
    assert.strictEqual(asked, 2, 'and the next one follows');
    h.dispose();
  });

  await test('missed and refused reads leave the page and its poll alone, and content after a failed first load is reported', async () => {
    const { h, j } = await open({ state: 'on', substate: 'bringing_in', dashboard: { chosen_range: '30d' } });
    j.readFails = LOST;
    for (let i = 0; i < 3; i += 1) await h.shell.tick();
    assert.strictEqual(pill(h), 'on');
    j.readFails = null;
    // A change that isn't made leaves the poll going too.
    j.fate = 'gone';
    await press(h, '[data-action="pause"]');
    assert.strictEqual(h.timers.size, 1);
    j.snap = baseSnap({ ...STEADY, state: 'paused', substate: 'paused' });
    await h.shell.tick();
    await settle();
    assert.strictEqual(pill(h), 'paused');
    assert.strictEqual(h.timers.size, 0);
    j.readFails = LOST;
    await comeBack(h);
    assert.strictEqual(pill(h), 'paused');
    j.readFails = REFUSED;
    await comeBack(h);
    assert.strictEqual(h.location.href, '/', 'the shell takes a page whose access has ended away');
    assert.ok(pill(h) === 'paused' && !says(h, `${ERROR}load`));
    j.readFails = null;
    j.snap = baseSnap({ state: 'on', substate: 'bringing_in', dashboard: { chosen_range: '30d' } });
    await comeBack(h);
    j.readFails = REFUSED;
    await h.shell.tick();
    j.readFails = null;
    j.snap = baseSnap({ ...STEADY, state: 'paused', substate: 'paused' });
    await h.shell.tick();
    assert.strictEqual(pill(h), 'paused', 'the poll goes on');
    // A second folder that couldn't be read is asked for again on return.
    j.readFails = LOST;
    await go(h, 'dev2');
    assert.ok(says(h, `${ERROR}load`));
    j.readFails = null;
    await comeBack(h);
    assert.ok(text(h).includes('Scans') && !says(h, `${ERROR}load`));
    h.dispose();

    const first = await open(STEADY, { status: 500, body: {} });
    assert.ok(says(first.h, `${ERROR}load`));
    first.j.readFails = null;
    await press(first.h, '[data-action="retry-load"]');
    assert.deepStrictEqual(first.h.readyStates, ['error', 'content']);
    first.h.dispose();
  });

  await test('a photo that was added after the owner was told of the doubt is found on the next press, and not asked about', async () => {
    const { h, j } = await open({ ...STEADY, ...LEFT });
    j.fate = 'late';
    await CHANGES.include.press(h);
    assert.ok(says(h, UNSURE));
    j.land();
    j.fate = null;
    await CHANGES.include.press(h);
    assert.deepStrictEqual([j.sent.length, h.shell.questions.length], [1, 0]);
    assert.ok(CHANGES.include.made(h) && !says(h, UNSURE));
    h.shell.dispose();
  });

  await test('a redraw keeps focus, and an answer leaves an open question open', async () => {
    const { h, j } = await open({ ...STEADY, ...LEFT });
    const button = h.root.querySelector('[data-action="pause"]');
    button.focus();
    j.snap = { ...j.snap, display_name: 'Trips 2' };
    await comeBack(h);
    const again = h.root.querySelector('[data-action="pause"]');
    assert.ok(again !== button && h.doc.activeElement === again);
    h.dispose();

    const late = await open(CHOOSE);
    let answer = null;
    late.j.fate = new Promise((resolve) => { answer = resolve; });
    await tick(late.h, 'input[name="folder-photos-kind"][value="personal_photo_collection"]');
    await press(late.h, '[data-action="turn-off"]');
    const question = late.h.root.querySelector('[data-modal-confirm]');
    answer({ status: 200, body: { ...late.j.snap, interpretation: 'personal_photo_collection' } });
    await settle();
    assert.ok(question && late.h.root.querySelector('[data-modal-confirm]') === question);
    late.h.dispose();
  });

  await test('a late reply ends the doubt with one new read, and leaves what is newer as it is', async () => {
    const readsOf = (h) => h.requests.filter((one) => one.method === 'GET' && one.url.includes('/photos/status')).length;
    const inDoubt = async (name) => {
      const box = await open(CHANGES[name].snap);
      let answer = null;
      box.j.fate = new Promise((resolve) => { answer = resolve; });
      await CHANGES[name].press(box.h);
      await box.h.shell.wait(61000);
      assert.ok(says(box.h, UNSURE), name);
      box.j.fate = null;
      return { ...box, async reply(body) { answer({ status: 200, body }); await settle(); } };
    };

    const { h, j, reply } = await inDoubt('widen');
    const before = readsOf(h);
    j.snap = { ...j.snap, state: 'paused', substate: 'paused' };
    await reply({ ...j.snap, ...STEADY, dashboard: { chosen_range: '1y' } });
    assert.strictEqual(pill(h), 'paused');
    assert.ok(!says(h, UNSURE));
    assert.strictEqual(readsOf(h) - before, 1, 'one new read');
    h.dispose();

    const two = await inDoubt('pause');
    two.j.fate = 'gone';
    await tick(two.h, '[data-keep-originals="steady"]');
    await two.reply(two.j.snap);
    assert.ok(says(two.h, UNSURE), 'the newer one is still in doubt');
    two.h.dispose();

    // It was turned back since, in another window.
    const kept = await inDoubt('originals');
    await kept.reply({ ...kept.j.snap, keep_originals: true });
    assert.ok(!says(kept.h, 'journal.window.sources.folders.photos.originals.saved') && !says(kept.h, UNSURE));
    kept.h.dispose();

    // Chosen, and widened in another window since. The owner has the editor open.
    const first = await inDoubt('choose');
    first.j.snap = baseSnap({ ...STEADY, dashboard: { chosen_range: '1y' } });
    await comeBack(first.h);
    await press(first.h, '[data-action="widen-open"]');
    first.j.snap = baseSnap({ ...STEADY, dashboard: { chosen_range: '6m' }, interpretation: first.j.snap.interpretation, keep_originals: true });
    await first.reply(first.j.snap);
    assert.ok(first.h.root.querySelector('[data-widen-panel]'), 'it stays open');
    first.h.dispose();
  });

  await test('turning a folder off isn’t asked about while another change is on its way', async () => {
    const { h, j } = await open(STEADY);
    j.fate = 'slow';
    await CHANGES.pause.press(h);
    await press(h, '[data-action="turn-off"]');
    assert.ok(!h.root.querySelector('[data-modal-confirm]'));
    j.answer();
    await settle();
    await press(h, '[data-action="turn-off"]');
    assert.ok(h.root.querySelector('[data-modal-confirm]'));
    h.dispose();

    // The page behind an open dialog isn't drawn as busy.
    const kind = await open(STEADY);
    kind.j.fate = 'slow';
    await CHANGES.kind.press(kind.h);
    const asked = kind.h.root.querySelector('[data-modal-confirm]');
    await press(kind.h, '[data-action="turn-off"]');
    assert.ok(asked && kind.h.root.querySelector('[data-modal-confirm]') === asked, 'the open one stays');
    kind.j.answer();
    await settle();
    assert.ok(CHANGES.kind.made(kind.h) && !kind.h.root.querySelector('[data-modal-confirm]'));
    assert.strictEqual(kind.j.sent.length, 1);
    kind.h.dispose();
  });

  return cases;
};
