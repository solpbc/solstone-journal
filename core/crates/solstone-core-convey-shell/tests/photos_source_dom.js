// SPDX-License-Identifier: AGPL-3.0-only
// Copyright (c) 2026 sol pbc

// End-to-end DOM tests for `/app/sources/photos` running on the shared
// selective-sync frame (`SolSelectiveSync`) under plain Node.
// Asserts state transitions, attributes, API requests, and i18n keys
// without pinning copy prose or styling tokens.

const assert = require('assert');
const fs = require('fs');
const path = require('path');
const vm = require('vm');
const { journalContext } = require('./journal_catalog_dom.js');
const sourceShell = require('./source_shell.js');

const NOW = Date.parse('2026-11-25T22:10:00Z');
const ZONE = 'America/Denver';
const MIN = 60 * 1000;

let cases = 0;
async function test(name, fn) {
  try {
    await fn();
    cases += 1;
  } catch (error) {
    error.message = `photos_source_dom: ${name}: ${error.message}`;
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
  const re = /([a-zA-Z][a-zA-Z0-9-]*)|#([\w-]+)|\.([\w-]+)|\[([\w-]+)(?:=["']?([^\]"']*)["']?)?\]/g;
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
  contains(node) {
    for (let at = node; at; at = at.parentNode) if (at === this) return true;
    return false;
  }
  get children() { return this.childNodes.filter((n) => n.nodeType === 1); }
  get className() { return this.getAttribute('class') || ''; }
  set className(v) { this.setAttribute('class', v); }
  get id() { return this.getAttribute('id') || ''; }
  setAttribute(k, v) { this.attrs.set(k, String(v)); if (k === 'open') this.open = true; }
  getAttribute(k) { return this.attrs.has(k) ? this.attrs.get(k) : null; }
  hasAttribute(k) { return this.attrs.has(k); }
  removeAttribute(k) { this.attrs.delete(k); if (k === 'open') this.open = false; }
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
async function settle() { for (let i = 0; i < 10; i += 1) await flush(); }

function makeHarness(manifestDir, routes, opts) {
  const doc = new Document();
  const root = doc.createElement('main');
  root.setAttribute('id', 'sources-root');
  doc.body.appendChild(root);

  const requests = [];
  const readyStates = [];

  async function answer({ url, method, body }) {
    requests.push({ method, url, body });
    const handler = routes[`${method} ${url}`] || routes[`${method} ${url.split('?')[0]}`];
    if (!handler) return { status: 404, body: { code: 'not_found' } };
    return typeof handler === 'function' ? handler(body, url) : handler;
  }

  const sandbox = journalContext({
    document: doc,
    window: null,
    sessionStorage: opts && opts.sessionStorage,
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
    JSON,
    encodeURIComponent,
    decodeURIComponent,
  });
  sandbox.window = sandbox;
  vm.createContext(sandbox);
  const shell = sourceShell(manifestDir, {
    context: sandbox, window: sandbox, document: doc, answer,
    extras: { now: () => NOW, timeZone: (opts && opts.timeZone) || ZONE },
  });

  const frameSrc = fs.readFileSync(path.join(manifestDir, 'assets/sources/selective_sync_frame.js'), 'utf8');
  const photosSrc = fs.readFileSync(path.join(manifestDir, 'assets/sources/photos_source.js'), 'utf8');
  vm.runInContext(frameSrc, sandbox, { filename: 'selective_sync_frame.js' });
  vm.runInContext(photosSrc, sandbox, { filename: 'photos_source.js' });
  const mounted = shell.mount('photos', root, (kind) => readyStates.push(kind));

  return {
    doc,
    root,
    sandbox,
    shell,
    ctx: mounted.ctx,
    requests,
    timers: shell.timers,
    readyStates,
    frame: sandbox.SolSelectiveSync,
    i18n: sandbox.JournalI18n,
    dispose: shell.dispose,
  };
}

function sampleRanges({ coveredUpTo = null } = {}) {
  const isCovered = (k) => {
    if (!coveredUpTo) return false;
    const order = ['30d', '6m', '1y', 'all'];
    return order.indexOf(k) !== -1 && order.indexOf(k) <= order.indexOf(coveredUpTo);
  };
  return {
    '30d': {
      photos: 42, days: 11, thoughts: 42,
      delta_photos: isCovered('30d') ? 0 : 42, delta_days: isCovered('30d') ? 0 : 11, delta_thoughts: isCovered('30d') ? 0 : 42,
      covered: isCovered('30d'), earliest_date: '2026-10-27',
      left_out: { total: 18, reasons: { near_duplicates: 9, videos: 5, screenshots: 4 } },
    },
    '6m': {
      photos: 140, days: 48, thoughts: 140,
      delta_photos: isCovered('6m') ? 0 : 98, delta_days: isCovered('6m') ? 0 : 37, delta_thoughts: isCovered('6m') ? 0 : 98,
      covered: isCovered('6m'), earliest_date: '2026-05-26',
      left_out: { total: 64, reasons: { near_duplicates: 30, videos: 16, saved_and_shared: 10, screenshots: 8 } },
    },
    '1y': {
      photos: 240, days: 85, thoughts: 240,
      delta_photos: isCovered('1y') ? 0 : 100, delta_days: isCovered('1y') ? 0 : 37, delta_thoughts: isCovered('1y') ? 0 : 100,
      covered: isCovered('1y'), earliest_date: '2025-11-26',
      left_out: { total: 115, reasons: { near_duplicates: 52, videos: 25, saved_and_shared: 18, busy_moments: 12, screenshots: 8 } },
    },
    'all': {
      photos: 920, days: 310, thoughts: 920,
      delta_photos: isCovered('all') ? 0 : 680, delta_days: isCovered('all') ? 0 : 225, delta_thoughts: isCovered('all') ? 0 : 680,
      covered: isCovered('all'), earliest_date: '2021-03-10',
      left_out: { total: 430, reasons: { near_duplicates: 200, videos: 90, saved_and_shared: 70, busy_moments: 40, screenshots: 30 } },
    },
    'none': {
      photos: 0, days: 0, thoughts: 0, delta_photos: 0, delta_days: 0, delta_thoughts: 0,
      covered: false, earliest_date: null, left_out: { total: 0, reasons: {} },
    },
  };
}

function baseState(overrides = {}) {
  return Object.assign({
    source: 'photos',
    state: 'setting_up',
    substate: 'choose',
    attention_reason: null,
    devices: [{
      cid: 'cid-phone-1',
      name: 'Test Phone',
      kind: 'iphone',
      connected: true,
      access_state: 'authorized',
      last_scan_at: new Date(NOW - 12 * MIN).toISOString(),
      last_upload_at: new Date(NOW - 15 * MIN).toISOString(),
      icloud_waiting_count: 0,
    }],
    scan: {
      items_checked: 4500,
      items_total: 4500,
      earliest_item_at: '2021-03-10T00:00:00Z',
      photos_brought_in_so_far: 0,
      paused: false,
    },
    choice: { range: null, range_start_at: null, can_widen: true },
    ranges: sampleRanges(),
    left_out: { total: 115, reasons: { near_duplicates: 52, videos: 25, saved_and_shared: 18, busy_moments: 12, screenshots: 8 } },
    progress: { chosen_total: 0, arrived: 0, in_journal: 0, waiting_on_phone: 0, moved_to_trash_by_owner: 0 },
    band4_paused: false,
    thinking_ready: true,
    profile_pics_enabled: true,
  }, overrides);
}

module.exports = async function photosSourceDomCases(manifestDir) {
  await test('choose state preselects 1y, switches ranges live, and posts choose-range', async () => {
    let posted = null;
    const h = makeHarness(manifestDir, {
      'GET /app/sources/photos/api/state': { status: 200, body: baseState({ thinking_ready: false }) },
      'POST /app/sources/photos/api/choose-range': (body) => {
        posted = body;
        return {
          status: 200,
          body: baseState({
            state: 'on',
            substate: 'bringing_in',
            choice: { range: body.range, range_start_at: '2026-05-26T00:00:00Z', can_widen: true },
            progress: { chosen_total: 140, arrived: 10, in_journal: 10, waiting_on_phone: 130, moved_to_trash_by_owner: 0 },
          }),
        };
      },
    });
    await settle();

    assert.strictEqual(h.root.querySelector('.ss-pill').getAttribute('data-state'), 'setting_up');
    const selectedRadio = h.root.querySelector('input[type="radio"][checked="checked"]');
    assert.strictEqual(selectedRadio.getAttribute('value'), '1y', 'the last year is preselected');
    assert.strictEqual(h.root.querySelectorAll('.ss-est-unit').length, 3, 'three-unit non-money estimate');
    assert.ok(h.root.textContent.includes(h.i18n.render('journal.window.sources.photos.estimate.no.thinking')), 'shows no-thinking notice');

    // Switch to `6m` and confirm
    const sixMonth = h.root.querySelector('[data-range="6m"] input');
    sixMonth.checked = true;
    sixMonth.fire({ type: 'change', target: sixMonth });
    const confirmBtn = h.root.querySelector('[data-action="choose-confirm"]');
    confirmBtn.click();
    await settle();

    assert.deepStrictEqual(posted, { range: '6m' });
    assert.strictEqual(h.root.querySelector('[data-photos-substate]').getAttribute('data-photos-substate'), 'bringing_in');
    assert.strictEqual(h.timers.size, 1, 'schedules poll while bringing_in');
    h.dispose();
  });

  await test('bringing_in shows status link flipping on band4_paused, offline/iCloud notices, and pause/resume', async () => {
    let current = baseState({
      state: 'on',
      substate: 'bringing_in',
      devices: [{
        cid: 'cid-phone-1', name: 'Test Phone', kind: 'iphone',
        connected: false, access_state: 'authorized', icloud_waiting_count: 3,
      }],
      choice: { range: '1y', range_start_at: '2025-11-26T00:00:00Z', can_widen: true },
      progress: { chosen_total: 240, arrived: 80, in_journal: 78, waiting_on_phone: 160, moved_to_trash_by_owner: 0 },
      band4_paused: true,
    });
    const h = makeHarness(manifestDir, {
      'GET /app/sources/photos/api/state': () => ({ status: 200, body: current }),
      'POST /app/sources/photos/api/pause': () => {
        current = Object.assign({}, current, { state: 'paused', substate: 'paused' });
        return { status: 200, body: current };
      },
      'POST /app/sources/photos/api/resume': () => {
        current = Object.assign({}, current, { state: 'on', substate: 'bringing_in' });
        return { status: 200, body: current };
      },
      'GET /app/sources/photos/api/photos': { status: 200, body: { months: [], items: [], next_cursor: null } },
    });
    await settle();

    assert.ok(h.root.querySelector('a[href="/app/health/"]') !== null, 'links to /app/health/');
    assert.ok(h.root.textContent.includes(h.i18n.render('journal.window.sources.photos.bringing.status.paused.link')), 'paused Band 4 link');
    assert.ok(h.root.querySelector('.ss-notice.warn') !== null, 'offline notice shown');

    h.root.querySelector('[data-action="pause"]').click();
    await settle();
    assert.strictEqual(h.root.querySelector('.ss-pill').getAttribute('data-state'), 'paused');

    h.root.querySelector('[data-action="resume"]').click();
    await settle();
    assert.strictEqual(h.root.querySelector('.ss-pill').getAttribute('data-state'), 'on');
    h.dispose();
  });

  await test('steady state widens range with covered presets disabled and trashes chosen set only (never select-all)', async () => {
    let widenPosted = null;
    let trashPosted = null;
    let current = baseState({
      state: 'on',
      substate: 'steady',
      choice: { range: '1y', range_start_at: '2025-11-26T00:00:00Z', can_widen: true },
      ranges: sampleRanges({ coveredUpTo: '1y' }),
      left_out: { total: 120, reasons: { near_duplicates: 52, videos: 25, saved_and_shared: 18, busy_moments: 12, screenshots: 8, noise: 5 } },
      progress: { chosen_total: 240, arrived: 240, in_journal: 235, waiting_on_phone: 0, moved_to_trash_by_owner: 2 },
    });
    const photoPage = {
      months: ['2026-11', '2026-10'],
      items: [
        { day: '20261120', stream: 'photos', segment: '091500_0', captured_at: '2026-11-20T09:15:00Z', thumb_url: '/app/transcripts/api/serve_file/20261120/photos/091500_0/original.jpg', caption: 'coffee cup', has_location: false, device_name: 'Test Phone' },
        { day: '20261014', stream: 'photos', segment: '140000_0', captured_at: '2026-10-14T14:00:00Z', thumb_url: '/app/transcripts/api/serve_file/20261014/photos/140000_0/original.jpg', caption: 'trail sign', has_location: true, device_name: 'Test Phone' },
      ],
      next_cursor: null,
    };

    const h = makeHarness(manifestDir, {
      'GET /app/sources/photos/api/state': () => ({ status: 200, body: current }),
      'GET /app/sources/photos/api/photos': () => ({ status: 200, body: photoPage }),
      'POST /app/sources/photos/api/widen-range': (body) => {
        widenPosted = body;
        return { status: 200, body: current };
      },
      'POST /app/sources/photos/api/trash': (body) => {
        trashPosted = body;
        photoPage.items = photoPage.items.slice(1);
        current.progress.in_journal -= 1;
        current.progress.moved_to_trash_by_owner += 1;
        return { status: 200, body: { moved: body.segments.length, failed: 0, trash_ids: ['tr-1'] } };
      },
    });
    await settle();

    // Facts & chosen-set picker rendered; strictly no select-all button
    assert.ok(h.root.querySelector('[data-fact="trashed"]') !== null, 'trashed fact shown when > 0');
    assert.strictEqual(h.root.querySelectorAll('[data-photo-checkbox]').length, 2, 'two individual checkboxes');
    assert.ok(h.root.querySelector('[data-action="select-all"]') === null, 'no select-all control');

    // Select one photo and trash via confirmation modal
    const chk = h.root.querySelector('[data-photo-checkbox="20261120/photos/091500_0"]');
    chk.checked = true;
    chk.fire({ type: 'change', target: chk });
    h.root.querySelector('[data-action="picker-trash"]').click();
    const modal = h.root.querySelector('[data-modal="trash-chosen-photos"]');
    assert.ok(modal !== null, 'trash confirm modal opened');
    const more = modal.querySelector('details');
    assert.ok(more && !more.open, 'the rest of what changes waits in a closed fold');
    modal.querySelector('[data-modal-confirm="true"]').click();
    await settle();

    assert.deepStrictEqual(trashPosted, { segments: [{ day: '20261120', stream: 'photos', segment: '091500_0' }] });
    assert.ok(h.root.querySelector('a[href="/app/settings/#trash"]') !== null, 'receipt links to trash');

    // Open widen panel -> covered ranges disabled, `all` selectable
    h.root.querySelector('[data-action="open-widen"]').click();
    const widenPanel = h.root.querySelector('[data-widen-panel="true"]');
    assert.ok(widenPanel !== null, 'widen panel opened');
    assert.strictEqual(widenPanel.querySelector('[data-range="1y"] input').disabled, true, 'covered range disabled');
    assert.strictEqual(widenPanel.querySelector('[data-range="all"] input').disabled, false, 'wider range enabled');
    widenPanel.querySelector('[data-action="widen-confirm"]').click();
    await settle();
    assert.deepStrictEqual(widenPosted, { range: 'all' });
    h.dispose();
  });

  await test('turn off confirms in modal and transitions cleanly to off state', async () => {
    const h = makeHarness(manifestDir, {
      'GET /app/sources/photos/api/state': { status: 200, body: baseState({ state: 'needs_attention', substate: 'album_contract_error', attention_reason: 'smart_album_contract_failed', progress: { chosen_total: 10, arrived: 10, in_journal: 10, waiting_on_phone: 0, moved_to_trash_by_owner: 0 } }) },
      'GET /app/sources/photos/api/photos': { status: 200, body: { months: [], items: [], next_cursor: null } },
      'POST /app/sources/photos/api/turn-off': {
        status: 200,
        body: baseState({ state: 'off', substate: 'off', devices: [], progress: { chosen_total: 0, arrived: 0, in_journal: 10, waiting_on_phone: 0, moved_to_trash_by_owner: 0 } }),
      },
    });
    await settle();

    assert.strictEqual(h.root.querySelector('.ss-pill').getAttribute('data-state'), 'needs_attention');
    h.root.querySelector('[data-action="turn-off"]').click();
    const modal = h.root.querySelector('[data-modal="turn-off-photos"]');
    assert.ok(modal !== null, 'turn-off modal opened');
    modal.querySelector('[data-modal-confirm="true"]').click();
    await settle();

    assert.strictEqual(h.root.querySelector('.ss-pill').getAttribute('data-state'), 'off');
    assert.ok(h.root.textContent.includes(h.i18n.render('journal.window.sources.photos.off.reentry.nodevice')), 'falls back cleanly when devices list is empty after turn-off');
    h.dispose();
  });

  await test('scanning distinguishes initial setup from second-device rescan', async () => {
    const h1 = makeHarness(manifestDir, {
      'GET /app/sources/photos/api/state': {
        status: 200,
        body: baseState({
          state: 'setting_up',
          substate: 'scanning',
          choice: { range: null, range_start_at: null, can_widen: true },
          scan: { items_checked: 200, items_total: 1000, earliest_item_at: '2023-04-01T00:00:00Z', photos_brought_in_so_far: 0, paused: false },
        }),
      },
    });
    await settle();
    assert.ok(h1.root.textContent.includes(h1.i18n.render('journal.window.sources.photos.scan.note')));
    h1.dispose();

    const h2 = makeHarness(manifestDir, {
      'GET /app/sources/photos/api/state': {
        status: 200,
        body: baseState({
          state: 'setting_up',
          substate: 'scanning',
          choice: { range: '1y', range_start_at: '2025-11-26T00:00:00Z', can_widen: true },
          scan: { items_checked: 200, items_total: 1000, earliest_item_at: '2023-04-01T00:00:00Z', photos_brought_in_so_far: 40, paused: false },
        }),
      },
    });
    await settle();
    assert.ok(h2.root.textContent.includes(h2.i18n.render('journal.window.sources.photos.scan.note.rescan')));
    assert.strictEqual(h2.root.textContent.includes(h2.i18n.render('journal.window.sources.photos.scan.note')), false);
    h2.dispose();
  });

  await test('restricted access uses non-Settings notice, thinking-off uses no-thinking notice, and zero-total scan_paused uses empty paused key', async () => {
    const hRestricted = makeHarness(manifestDir, {
      'GET /app/sources/photos/api/state': {
        status: 200,
        body: baseState({
          state: 'needs_attention',
          substate: 'access_off',
          attention_reason: 'access_off',
          devices: [{
            cid: 'cid-1',
            name: 'Sample iPad',
            kind: 'ipad',
            connected: true,
            access_state: 'restricted',
            last_scan_at: null,
            last_upload_at: null,
            icloud_waiting_count: 0,
          }],
        }),
      },
    });
    await settle();
    assert.ok(hRestricted.root.textContent.includes(
      hRestricted.i18n.render('journal.window.sources.photos.attention.restricted', [['device', 'Sample iPad']])
    ));
    hRestricted.dispose();

    const hThinkingOff = makeHarness(manifestDir, {
      'GET /app/sources/photos/api/state': {
        status: 200,
        body: baseState({
          state: 'on',
          substate: 'bringing_in',
          thinking_ready: false,
          band4_paused: true,
          progress: { chosen_total: 10, arrived: 2, in_journal: 2, waiting_on_phone: 8, moved_to_trash_by_owner: 0 },
        }),
      },
    });
    await settle();
    assert.ok(hThinkingOff.root.textContent.includes(
      hThinkingOff.i18n.render('journal.window.sources.photos.estimate.no.thinking')
    ));
    hThinkingOff.dispose();

    const hScanPausedZero = makeHarness(manifestDir, {
      'GET /app/sources/photos/api/state': {
        status: 200,
        body: baseState({
          state: 'setting_up',
          substate: 'scan_paused',
          scan: { items_checked: 0, items_total: 0, earliest_item_at: null, photos_brought_in_so_far: 0, paused: true },
        }),
      },
    });
    await settle();
    assert.ok(hScanPausedZero.root.textContent.includes(
      hScanPausedZero.i18n.render('journal.window.sources.photos.scan.paused.empty', [['device', 'Test Phone']])
    ));
    hScanPausedZero.dispose();

    // Multi-device attention names only the affected device, not authorized siblings.
    const hMultiAttn = makeHarness(manifestDir, {
      'GET /app/sources/photos/api/state': {
        status: 200,
        body: baseState({
          state: 'needs_attention',
          substate: 'access_limited',
          attention_reason: 'access_limited',
          devices: [
            { cid: 'cid-ok', name: 'Healthy Phone', kind: 'iphone', connected: true, access_state: 'authorized', last_scan_at: null, last_upload_at: null, icloud_waiting_count: 0 },
            { cid: 'cid-bad', name: 'Limited Pad', kind: 'ipad', connected: true, access_state: 'limited', last_scan_at: null, last_upload_at: null, icloud_waiting_count: 0 },
          ],
        }),
      },
    });
    await settle();
    assert.ok(hMultiAttn.root.textContent.includes(
      hMultiAttn.i18n.render('journal.window.sources.photos.attention.access', [['device', 'Limited Pad']])
    ));
    assert.strictEqual(hMultiAttn.root.textContent.includes('Healthy Phone, Limited Pad is'), false);
    hMultiAttn.dispose();

    // Re-enable scan with existing journal photos preserves existing count rather than 0 (details only).
    const hReenableScan = makeHarness(manifestDir, {
      'GET /app/sources/photos/api/state': {
        status: 200,
        body: baseState({
          state: 'setting_up',
          substate: 'scanning',
          choice: { range: null, range_start_at: null, can_widen: true },
          scan: { items_checked: 100, items_total: 500, earliest_item_at: null, photos_brought_in_so_far: 0, paused: false },
          progress: { chosen_total: 0, arrived: 0, in_journal: 50, waiting_on_phone: 0, moved_to_trash_by_owner: 0 },
        }),
      },
    });
    await settle();
    assert.strictEqual(
      hReenableScan.root.textContent.includes(hReenableScan.i18n.render('journal.window.sources.photos.scan.stat.brought.zero')),
      false
    );
    hReenableScan.dispose();
  });

  await test('ready state branches strictly on single capable_device_kinds with zero action buttons', async () => {
    const emptyState = baseState({
      state: 'ready_to_set_up',
      substate: 'never_set_up',
      devices: [],
      capable_device_kinds: [],
      progress: { chosen_total: 0, arrived: 0, in_journal: 0, waiting_on_phone: 0, moved_to_trash_by_owner: 0 },
    });

    // Zero capable devices -> neutral ready.lede, zero buttons.
    const hEmpty = makeHarness(manifestDir, {
      'GET /app/sources/photos/api/state': { status: 200, body: emptyState },
    });
    await settle();
    assert.strictEqual(hEmpty.root.querySelector('.ss-pill').getAttribute('data-state'), 'ready_to_set_up');
    assert.strictEqual(
      hEmpty.root.querySelector('.ss-detail-lede').textContent,
      hEmpty.i18n.render('journal.window.sources.photos.ready.lede')
    );
    assert.strictEqual(hEmpty.root.querySelectorAll('button').length, 0);
    assert.deepStrictEqual(hEmpty.readyStates, ['content']);
    hEmpty.dispose();

    // Exactly one capable kind (ipad) -> ready.lede.device with ipad kind label.
    const hIpad = makeHarness(manifestDir, {
      'GET /app/sources/photos/api/state': {
        status: 200,
        body: Object.assign({}, emptyState, { capable_device_kinds: ['ipad'] }),
      },
    });
    await settle();
    const expectedIpadLede = hIpad.i18n.render('journal.window.sources.photos.ready.lede.device', [
      ['device_kind', hIpad.i18n.render('journal.window.sources.devices.kind.label', [['kind', 'ipad']])],
    ]);
    assert.strictEqual(hIpad.root.querySelector('.ss-detail-lede').textContent, expectedIpadLede);
    assert.strictEqual(hIpad.root.querySelectorAll('button').length, 0);
    hIpad.dispose();

    // Two capable kinds -> neutral ready.lede (never picks one over the other).
    const hMulti = makeHarness(manifestDir, {
      'GET /app/sources/photos/api/state': {
        status: 200,
        body: Object.assign({}, emptyState, { capable_device_kinds: ['iphone', 'ipad'] }),
      },
    });
    await settle();
    assert.strictEqual(
      hMulti.root.querySelector('.ss-detail-lede').textContent,
      hMulti.i18n.render('journal.window.sources.photos.ready.lede')
    );
    assert.strictEqual(hMulti.root.querySelectorAll('button').length, 0);
    hMulti.dispose();
  });

  await test('explicit photos_library_disabled renders off state with zero buttons and clears active poll and modal', async () => {
    const h = makeHarness(manifestDir, {
      'GET /app/sources/photos/api/state': {
        status: 404,
        body: { reason_code: 'photos_library_disabled', error: 'Not Found', detail: '' },
      },
    });
    await settle();
    assert.strictEqual(h.root.querySelector('.ss-pill').getAttribute('data-state'), 'off');
    assert.strictEqual(
      h.root.querySelector('.ss-detail-lede').textContent,
      h.i18n.render('journal.window.sources.photos.unavailable.lede')
    );
    assert.strictEqual(h.root.querySelectorAll('button').length, 0);
    assert.deepStrictEqual(h.readyStates, ['empty']);
    h.dispose();

    // Mid-session disable while polling with an open confirm modal clears poll timer and closes modal.
    let disabledNow = false;
    const hMid = makeHarness(manifestDir, {
      'GET /app/sources/photos/api/state': () => (disabledNow
        ? { status: 404, body: { reason_code: 'photos_library_disabled', error: 'Not Found', detail: '' } }
        : {
          status: 200,
          body: baseState({
            state: 'on',
            substate: 'bringing_in',
            choice: { range: '1y', range_start_at: '2025-11-26T00:00:00Z', can_widen: true },
            progress: { chosen_total: 40, arrived: 10, in_journal: 10, waiting_on_phone: 30, moved_to_trash_by_owner: 0 },
          }),
        }),
    });
    await settle();
    assert.strictEqual(hMid.timers.size, 1, 'poll timer active during bringing_in');
    const turnOffBtn = hMid.root.querySelector('[data-action="turn-off"]');
    assert.ok(turnOffBtn !== null);
    turnOffBtn.click();
    assert.ok(hMid.root.querySelector('[data-modal="turn-off-photos"]') !== null, 'confirm modal opened');

    disabledNow = true;
    const pollEntries = [...hMid.timers.values()];
    hMid.timers.clear();
    pollEntries[0].fn();
    await settle();

    assert.strictEqual(hMid.timers.size, 0, 'poll timer cleared on mid-session disable');
    assert.ok(hMid.root.querySelector('[data-modal="turn-off-photos"]') === null, 'confirm modal closed on mid-session disable');
    assert.strictEqual(hMid.root.querySelector('.ss-pill').getAttribute('data-state'), 'off');
    assert.strictEqual(hMid.root.querySelectorAll('button').length, 0);
    hMid.dispose();
  });

  await test('generic 404 and 503 render unavailable error with retry button and recover cleanly', async () => {
    for (const firstReply of [
      { status: 404, body: { reason_code: 'not_found' } },
      { status: 503, body: null },
    ]) {
      let down = true;
      const h = makeHarness(manifestDir, {
        'GET /app/sources/photos/api/state': () => {
          if (down) return firstReply;
          return {
            status: 200,
            body: baseState({
              state: 'ready_to_set_up',
              substate: 'never_set_up',
              devices: [],
              capable_device_kinds: [],
              progress: { chosen_total: 0, arrived: 0, in_journal: 0, waiting_on_phone: 0, moved_to_trash_by_owner: 0 },
            }),
          };
        },
      });
      await settle();
      assert.strictEqual(h.root.querySelector('.ss-pill').getAttribute('data-state'), 'unavailable');
      assert.strictEqual(
        h.root.querySelector('.ss-notice.err').textContent,
        h.i18n.render('journal.window.sources.photos.error.load')
      );
      const retry = h.root.querySelector('[data-action="retry-load"]');
      assert.ok(retry !== null);
      assert.deepStrictEqual(h.readyStates, ['error']);

      down = false;
      retry.click();
      await settle();
      assert.deepStrictEqual(h.readyStates, ['error', 'content']);
      assert.strictEqual(h.root.querySelector('.ss-pill').getAttribute('data-state'), 'ready_to_set_up');
      assert.ok(h.root.querySelector('[data-action="retry-load"]') === null);
      h.dispose();
    }
  });

  await test('M4 Mac dashboard copy branches: ready, choose, bringing_in, multi-device nodevice, and per-device attention', async () => {
    // 1. Single capable `mac` uses ready.lede.device with mac kind label; `['iphone', 'mac']` falls back to neutral.
    const hMacReady = makeHarness(manifestDir, {
      'GET /app/sources/photos/api/state': {
        status: 200,
        body: baseState({
          state: 'ready_to_set_up',
          substate: 'never_set_up',
          devices: [],
          capable_device_kinds: ['mac'],
          progress: { chosen_total: 0, arrived: 0, in_journal: 0, waiting_on_phone: 0, moved_to_trash_by_owner: 0 },
        }),
      },
    });
    await settle();
    assert.strictEqual(
      hMacReady.root.querySelector('.ss-detail-lede').textContent,
      hMacReady.i18n.render('journal.window.sources.photos.ready.lede.device', [
        ['device_kind', hMacReady.i18n.render('journal.window.sources.devices.kind.label', [['kind', 'mac']])],
      ])
    );
    hMacReady.dispose();

    const hBothReady = makeHarness(manifestDir, {
      'GET /app/sources/photos/api/state': {
        status: 200,
        body: baseState({
          state: 'ready_to_set_up',
          substate: 'never_set_up',
          devices: [],
          capable_device_kinds: ['iphone', 'mac'],
          progress: { chosen_total: 0, arrived: 0, in_journal: 0, waiting_on_phone: 0, moved_to_trash_by_owner: 0 },
        }),
      },
    });
    await settle();
    assert.strictEqual(
      hBothReady.root.querySelector('.ss-detail-lede').textContent,
      hBothReady.i18n.render('journal.window.sources.photos.ready.lede')
    );
    assert.strictEqual(hBothReady.root.textContent.includes('iphone or ipad'), false);
    hBothReady.dispose();

    // 2. Choose state: iPhone-only omits choose.rules.imports; Mac adds choose.rules.imports + choose.range.helper.mac.
    const hPhoneChoose = makeHarness(manifestDir, {
      'GET /app/sources/photos/api/state': {
        status: 200,
        body: baseState({
          state: 'setting_up',
          substate: 'choose',
          capable_device_kinds: ['iphone'],
          devices: [{ cid: 'p1', name: 'Test Phone', kind: 'iphone', connected: true, access_state: 'authorized', last_scan_at: null, last_upload_at: null, icloud_waiting_count: 0 }],
        }),
      },
    });
    await settle();
    assert.strictEqual(
      hPhoneChoose.root.textContent.includes(hPhoneChoose.i18n.render('journal.window.sources.photos.choose.rules.imports')),
      false
    );
    assert.ok(hPhoneChoose.root.textContent.includes(hPhoneChoose.i18n.render('journal.window.sources.photos.choose.range.helper')));
    hPhoneChoose.dispose();

    const hMacChoose = makeHarness(manifestDir, {
      'GET /app/sources/photos/api/state': {
        status: 200,
        body: baseState({
          state: 'setting_up',
          substate: 'choose',
          capable_device_kinds: ['iphone', 'mac'],
          devices: [
            { cid: 'p1', name: 'Test Phone', kind: 'iphone', connected: true, access_state: 'authorized', last_scan_at: null, last_upload_at: null, icloud_waiting_count: 0 },
            { cid: 'm1', name: 'Studio Mac', kind: 'mac', connected: true, access_state: 'authorized', last_scan_at: null, last_upload_at: null, icloud_waiting_count: 0 },
          ],
        }),
      },
    });
    await settle();
    assert.strictEqual(hMacChoose.root.querySelector('.ss-detail-sub').textContent, 'Test Phone, Studio Mac');
    assert.strictEqual(hMacChoose.root.textContent.includes('duplicates skipped automatically'), false);
    const chooseTxt = hMacChoose.root.textContent;
    const rulesIdx = chooseTxt.indexOf(hMacChoose.i18n.render('journal.window.sources.photos.choose.rules'));
    const importsIdx = chooseTxt.indexOf(hMacChoose.i18n.render('journal.window.sources.photos.choose.rules.imports'));
    assert.ok(rulesIdx >= 0 && importsIdx > rulesIdx, 'choose.rules.imports renders after choose.rules');
    assert.ok(chooseTxt.includes(hMacChoose.i18n.render('journal.window.sources.photos.choose.range.helper.mac')));
    hMacChoose.dispose();

    // 3. Bringing in with Mac + iPhone uses bringing.honesty.mac, neutral pause caption, and neutral turnoff modal.
    const hBringingMulti = makeHarness(manifestDir, {
      'GET /app/sources/photos/api/state': {
        status: 200,
        body: baseState({
          state: 'on',
          substate: 'bringing_in',
          capable_device_kinds: ['iphone', 'mac'],
          devices: [
            { cid: 'p1', name: 'Test Phone', kind: 'iphone', connected: true, access_state: 'authorized', last_scan_at: null, last_upload_at: null, icloud_waiting_count: 0 },
            { cid: 'm1', name: 'Studio Mac', kind: 'mac', connected: true, access_state: 'authorized', last_scan_at: null, last_upload_at: null, icloud_waiting_count: 0 },
          ],
          choice: { range: '1y', range_start_at: '2025-11-26T00:00:00Z', can_widen: true },
          progress: { chosen_total: 40, arrived: 10, in_journal: 10, waiting_on_phone: 30, moved_to_trash_by_owner: 0 },
        }),
      },
    });
    await settle();
    assert.ok(hBringingMulti.root.textContent.includes(hBringingMulti.i18n.render('journal.window.sources.photos.bringing.honesty.mac')));
    assert.ok(hBringingMulti.root.textContent.includes(hBringingMulti.i18n.render('journal.window.sources.photos.bringing.pause.caption.nodevice')));
    hBringingMulti.root.querySelector('[data-action="turn-off"]').click();
    assert.ok(
      hBringingMulti.root.querySelector('[data-modal="turn-off-photos"]').textContent.includes(
        hBringingMulti.i18n.render('journal.window.sources.photos.turnoff.modal.body.nodevice')
      )
    );
    hBringingMulti.dispose();

    // 4. Off state with two named devices uses neutral off.reentry.nodevice.
    const hOffMulti = makeHarness(manifestDir, {
      'GET /app/sources/photos/api/state': {
        status: 200,
        body: baseState({
          state: 'off',
          substate: 'off',
          devices: [
            { cid: 'p1', name: 'Test Phone', kind: 'iphone', connected: true, access_state: 'authorized', last_scan_at: null, last_upload_at: null, icloud_waiting_count: 0 },
            { cid: 'm1', name: 'Studio Mac', kind: 'mac', connected: true, access_state: 'authorized', last_scan_at: null, last_upload_at: null, icloud_waiting_count: 0 },
          ],
        }),
      },
    });
    await settle();
    assert.ok(hOffMulti.root.textContent.includes(hOffMulti.i18n.render('journal.window.sources.photos.off.reentry.nodevice')));
    hOffMulti.dispose();

    // 5. Per-device attention: denied Mac beside healthy iPhone uses attention.access.mac (System Settings, no "limited").
    const hMacAttn = makeHarness(manifestDir, {
      'GET /app/sources/photos/api/state': {
        status: 200,
        body: baseState({
          state: 'needs_attention',
          substate: 'access_off',
          attention_reason: 'access_off',
          devices: [
            { cid: 'p1', name: 'Test Phone', kind: 'iphone', connected: true, access_state: 'authorized', attention_reason: null, last_scan_at: null, last_upload_at: null, icloud_waiting_count: 0 },
            { cid: 'm1', name: 'Studio Mac', kind: 'mac', connected: true, access_state: 'denied', attention_reason: 'access_off', last_scan_at: null, last_upload_at: null, icloud_waiting_count: 0 },
          ],
        }),
      },
    });
    await settle();
    const macErr = hMacAttn.root.querySelector('.ss-notice.err').textContent;
    assert.strictEqual(
      macErr,
      hMacAttn.i18n.render('journal.window.sources.photos.attention.access.mac', [['device', 'Studio Mac']])
    );
    assert.ok(macErr.includes('System Settings'));
    assert.strictEqual(macErr.includes('limited'), false);
    hMacAttn.dispose();

    // 6. Both iPhone and Mac denied -> neutral attention.access.nodevice.
    const hBothAttn = makeHarness(manifestDir, {
      'GET /app/sources/photos/api/state': {
        status: 200,
        body: baseState({
          state: 'needs_attention',
          substate: 'access_off',
          attention_reason: 'access_off',
          devices: [
            { cid: 'p1', name: 'Test Phone', kind: 'iphone', connected: true, access_state: 'denied', attention_reason: 'access_off', last_scan_at: null, last_upload_at: null, icloud_waiting_count: 0 },
            { cid: 'm1', name: 'Studio Mac', kind: 'mac', connected: true, access_state: 'denied', attention_reason: 'access_off', last_scan_at: null, last_upload_at: null, icloud_waiting_count: 0 },
          ],
        }),
      },
    });
    await settle();
    assert.strictEqual(
      hBothAttn.root.querySelector('.ss-notice.err').textContent,
      hBothAttn.i18n.render('journal.window.sources.photos.attention.access.nodevice')
    );
    hBothAttn.dispose();

    // 7. Album contract error on Mac only beside healthy iPhone names only Studio Mac.
    const hMacAlbum = makeHarness(manifestDir, {
      'GET /app/sources/photos/api/state': {
        status: 200,
        body: baseState({
          state: 'needs_attention',
          substate: 'album_contract_error',
          attention_reason: 'smart_album_contract_failed',
          devices: [
            { cid: 'p1', name: 'Test Phone', kind: 'iphone', connected: true, access_state: 'authorized', attention_reason: null, last_scan_at: null, last_upload_at: null, icloud_waiting_count: 0 },
            { cid: 'm1', name: 'Studio Mac', kind: 'mac', connected: true, access_state: 'authorized', attention_reason: 'smart_album_contract_failed', last_scan_at: null, last_upload_at: null, icloud_waiting_count: 0 },
          ],
        }),
      },
    });
    await settle();
    assert.strictEqual(
      hMacAlbum.root.querySelector('.ss-notice.err').textContent,
      hMacAlbum.i18n.render('journal.window.sources.photos.attention.album', [['device', 'Studio Mac']])
    );
    hMacAlbum.dispose();
  });

  await test('shared date and range helpers preserve timezone boundaries, localized labels, and Escape modal close in photos_source.js', async () => {
    const steadyWithTz = baseState({
      state: 'on',
      substate: 'steady',
      scan: { items_checked: 20, items_total: 20, earliest_item_at: '2024-03-01T00:00:00Z', photos_brought_in_so_far: 20, paused: false },
      choice: { range: '1y', range_start_at: '2024-03-01T00:00:00Z', can_widen: true },
      ranges: sampleRanges({ coveredUpTo: '30d' }),
      progress: { chosen_total: 20, arrived: 20, in_journal: 20, waiting_on_phone: 0, moved_to_trash_by_owner: 0 },
    });

    const hDenver = makeHarness(manifestDir, {
      'GET /app/sources/photos/api/state': { status: 200, body: steadyWithTz },
      'GET /app/sources/photos/api/photos': {
        status: 200,
        body: {
          items: [{ day: '20240301', stream: 'photos', segment: 's1', thumb_url: '/t.jpg', captured_at: null }],
          months: ['2024-03'],
          next_cursor: null,
        },
      },
    }, { timeZone: 'America/Denver' });
    await settle();

    const feb = hDenver.i18n.render('journal.window.sources.months.label.february');
    const mar = hDenver.i18n.render('journal.window.sources.months.label.march');

    // UTC-midnight range_start_at shifts to Feb 29, 2024 in America/Denver; date-only month filter '2024-03' stays March 2024.
    assert.strictEqual(
      hDenver.root.querySelector('[data-fact="range"] dd').textContent,
      hDenver.i18n.render('journal.window.sources.photos.fact.range.since', [['start', `${feb} 29, 2024`]])
    );
    const monthOptDenver = hDenver.root.querySelector('#ph-month-filter option[value="2024-03"]');
    assert.strictEqual(monthOptDenver.textContent, `${mar} 2024`);
    assert.strictEqual(hDenver.root.querySelector('.ph-pick-card img').getAttribute('alt'), `${mar} 1, 2024`);

    // Open widen chooser to confirm shared WIDEN_ORDER + rangeLabel + firstUncoveredRange.
    hDenver.root.querySelector('[data-action="open-widen"]').click();
    await flush();
    assert.ok(hDenver.root.querySelector('[data-widen-panel]') !== null);
    assert.strictEqual(hDenver.root.querySelector('input[name="photos-widen-range"][value="6m"]').checked, true);
    assert.ok(hDenver.root.querySelector('[data-widen-panel]').textContent.includes(
      hDenver.i18n.render('journal.window.sources.selective.range.six.months')
    ));

    // Escape closes turn-off confirmation modal.
    hDenver.root.querySelector('[data-action="turn-off"]').click();
    await flush();
    assert.ok(hDenver.root.querySelector('[data-modal="turn-off-photos"]') !== null);
    hDenver.doc.fire({ type: 'keydown', key: 'Escape' });
    await flush();
    assert.ok(hDenver.root.querySelector('[data-modal="turn-off-photos"]') === null);
    hDenver.dispose();

    // Same snapshot under UTC renders March 1, 2024 for range_start_at and March 2024 for month filter.
    const hUtc = makeHarness(manifestDir, {
      'GET /app/sources/photos/api/state': { status: 200, body: steadyWithTz },
      'GET /app/sources/photos/api/photos': {
        status: 200,
        body: { items: [], months: ['2024-03'], next_cursor: null },
      },
    }, { timeZone: 'UTC' });
    await settle();
    assert.strictEqual(
      hUtc.root.querySelector('[data-fact="range"] dd').textContent,
      hUtc.i18n.render('journal.window.sources.photos.fact.range.since', [['start', `${mar} 1, 2024`]])
    );
    assert.strictEqual(hUtc.root.querySelector('#ph-month-filter option[value="2024-03"]').textContent, `${mar} 2024`);
    hUtc.dispose();
  });

  await test('scanning and scan_paused render turn-off action in ss-act-row and confirm turns Photos off', async () => {
    for (const substate of ['scanning', 'scan_paused']) {
      let turnedOff = false;
      const h = makeHarness(manifestDir, {
        'GET /app/sources/photos/api/state': () => ({
          status: 200,
          body: baseState({
            state: turnedOff ? 'off' : 'setting_up',
            substate: turnedOff ? 'off' : substate,
            scan: {
              items_checked: 600,
              items_total: 4500,
              earliest_item_at: '2021-03-10T00:00:00Z',
              photos_brought_in_so_far: 0,
              paused: substate === 'scan_paused',
            },
          }),
        }),
        'POST /app/sources/photos/api/turn-off': () => {
          turnedOff = true;
          return {
            status: 200,
            body: baseState({
              state: 'off',
              substate: 'off',
              progress: { chosen_total: 0, arrived: 0, in_journal: 0, waiting_on_phone: 0, moved_to_trash_by_owner: 0 },
            }),
          };
        },
      });
      await settle();

      const btn = h.root.querySelector('.ss-act-row [data-action="turn-off"]');
      assert.ok(btn !== null, `${substate}: renders turn-off inside ss-act-row`);
      btn.click();
      await flush();
      const modal = h.root.querySelector('[data-modal="turn-off-photos"]');
      assert.ok(modal !== null, `${substate}: opens turn-off confirm modal`);
      modal.querySelector('[data-modal-confirm]').click();
      await settle();

      assert.strictEqual(turnedOff, true, `${substate}: posts /api/turn-off`);
      assert.strictEqual(h.root.querySelector('.ss-pill').getAttribute('data-state'), 'off');
      assert.strictEqual(h.timers.size, 0, `${substate}: clears polling after turning off`);
      h.dispose();
    }
  });

  await test('scanning 2s poll keeps open turn-off modal mounted and ignores stale poll after confirm', async () => {
    let checked = 500;
    let resolveStalePoll = null;
    let pollCalls = 0;
    const h = makeHarness(manifestDir, {
      'GET /app/sources/photos/api/state': () => {
        pollCalls += 1;
        if (pollCalls === 1) {
          return {
            status: 200,
            body: baseState({
              state: 'setting_up',
              substate: 'scanning',
              scan: { items_checked: checked, items_total: 4500, earliest_item_at: null, photos_brought_in_so_far: 0, paused: false },
            }),
          };
        }
        if (pollCalls === 2) {
          checked = 1200;
          return {
            status: 200,
            body: baseState({
              state: 'setting_up',
              substate: 'scanning',
              scan: { items_checked: checked, items_total: 4500, earliest_item_at: null, photos_brought_in_so_far: 0, paused: false },
            }),
          };
        }
        return new Promise((resolve) => {
          resolveStalePoll = () => resolve({
            status: 200,
            body: baseState({
              state: 'setting_up',
              substate: 'scanning',
              scan: { items_checked: 1800, items_total: 4500, earliest_item_at: null, photos_brought_in_so_far: 0, paused: false },
            }),
          });
        });
      },
      'POST /app/sources/photos/api/turn-off': {
        status: 200,
        body: baseState({
          state: 'off',
          substate: 'off',
          progress: { chosen_total: 0, arrived: 0, in_journal: 0, waiting_on_phone: 0, moved_to_trash_by_owner: 0 },
        }),
      },
    });
    await settle();

    // Open confirm modal, then fire the 2s scan poll with updated progress.
    h.root.querySelector('[data-action="turn-off"]').click();
    await flush();
    const modalBefore = h.root.querySelector('[data-modal="turn-off-photos"]');
    assert.ok(modalBefore !== null);

    assert.strictEqual(h.timers.size, 1);
    const [firstId, firstTimer] = [...h.timers.entries()][0];
    h.timers.delete(firstId);
    firstTimer.fn();
    await settle();

    // Modal must still be mounted (not wiped by poll repaint).
    assert.ok(h.root.querySelector('[data-modal="turn-off-photos"]') === modalBefore);

    // Cancelling flushes the deferred repaint with the updated checked count (1,200).
    modalBefore.querySelector('[data-modal-cancel]').click();
    await flush();
    assert.ok(h.root.querySelector('[data-modal="turn-off-photos"]') === null);
    assert.ok(h.root.textContent.includes('1,200'));

    // Re-open modal, start a 3rd poll (in-flight), confirm turn-off, then resolve the stale poll.
    h.root.querySelector('[data-action="turn-off"]').click();
    await flush();
    const [secondId, secondTimer] = [...h.timers.entries()][0];
    h.timers.delete(secondId);
    secondTimer.fn();
    await flush();
    assert.ok(resolveStalePoll !== null, 'stale poll is in flight');

    h.root.querySelector('[data-modal="turn-off-photos"] [data-modal-confirm]').click();
    await settle();
    assert.strictEqual(h.root.querySelector('.ss-pill').getAttribute('data-state'), 'off');
    assert.strictEqual(h.timers.size, 0);

    // Resolving the stale scanning poll afterward must not overwrite `off` or restart polling.
    resolveStalePoll();
    await settle();
    assert.strictEqual(h.root.querySelector('.ss-pill').getAttribute('data-state'), 'off');
    assert.strictEqual(h.timers.size, 0);
    h.dispose();
  });

  await test('failed POST during bringing_in keeps 2s poll scheduled and fetchPhotosPage does not close modal', async () => {
    let arriving = true;
    let resolvePhotosFetch = null;
    const h = makeHarness(manifestDir, {
      'GET /app/sources/photos/api/state': () => {
        if (arriving) {
          return {
            status: 200,
            body: baseState({
              state: 'on',
              substate: 'bringing_in',
              choice: { range: '1y', range_start_at: '2025-11-26T00:00:00Z', can_widen: true },
              progress: { chosen_total: 20, arrived: 5, in_journal: 5, waiting_on_phone: 15, moved_to_trash_by_owner: 0 },
            }),
          };
        }
        return {
          status: 200,
          body: baseState({
            state: 'on',
            substate: 'steady',
            choice: { range: '1y', range_start_at: '2025-11-26T00:00:00Z', can_widen: true },
            progress: { chosen_total: 20, arrived: 20, in_journal: 20, waiting_on_phone: 0, moved_to_trash_by_owner: 0 },
          }),
        };
      },
      'POST /app/sources/photos/api/pause': { status: 500, body: { code: 'err' } },
      'GET /app/sources/photos/api/photos': () => new Promise((resolve) => {
        resolvePhotosFetch = () => resolve({
          status: 200,
          body: {
            items: [{ day: '20261125', stream: 'photos', segment: 's1', thumb_url: '/t.jpg', captured_at: null }],
            months: ['2026-11'],
            next_cursor: null,
          },
        });
      }),
    });
    await settle();

    // Failed pause POST during bringing_in must keep polling alive.
    h.root.querySelector('[data-action="pause"]').click();
    await settle();
    assert.ok(h.root.querySelector('.ss-notice.err') !== null);
    assert.strictEqual(h.timers.size, 1, 'poll timer restored after POST failure');

    // Open turn-off modal, then fire poll transitioning bringing_in -> steady (triggers fetchPhotosPage).
    h.root.querySelector('[data-action="turn-off"]').click();
    await flush();
    const modal = h.root.querySelector('[data-modal="turn-off-photos"]');
    assert.ok(modal !== null);

    arriving = false;
    const [tid, timer] = [...h.timers.entries()][0];
    h.timers.delete(tid);
    timer.fn();
    await settle();
    assert.ok(resolvePhotosFetch !== null, 'steady poll triggered fetchPhotosPage');

    // Resolving fetchPhotosPage while modal is open must keep modal mounted.
    resolvePhotosFetch();
    await settle();
    assert.ok(h.root.querySelector('[data-modal="turn-off-photos"]') === modal);

    // Dismissing flushes deferred paint and shows the loaded picker card.
    modal.querySelector('[data-modal-cancel]').click();
    await flush();
    assert.ok(h.root.querySelector('[data-modal="turn-off-photos"]') === null);
    assert.ok(h.root.querySelector('.ph-pick-card') !== null);
    h.dispose();
  });

  await test('turn-off modal reconciles HTTP 400 cross-device turn-off cleanly and surfaces HTTP 500 errors', async () => {
    let stateCall = 0;
    const h400 = makeHarness(manifestDir, {
      'GET /app/sources/photos/api/state': () => {
        stateCall += 1;
        if (stateCall === 1) {
          return {
            status: 200,
            body: baseState({
              state: 'on',
              substate: 'steady',
              choice: { range: '1y', range_start_at: '2025-11-26T00:00:00Z', can_widen: true },
              progress: { chosen_total: 10, arrived: 10, in_journal: 10, waiting_on_phone: 0, moved_to_trash_by_owner: 0 },
            }),
          };
        }
        return {
          status: 200,
          body: baseState({
            state: 'off',
            substate: 'off',
            progress: { chosen_total: 0, arrived: 0, in_journal: 10, waiting_on_phone: 0, moved_to_trash_by_owner: 0 },
          }),
        };
      },
      'GET /app/sources/photos/api/photos': { status: 200, body: { items: [], months: [], next_cursor: null } },
      'POST /app/sources/photos/api/turn-off': { status: 400, body: { reason_code: 'invalid_request' } },
    });
    await settle();

    h400.root.querySelector('[data-action="turn-off"]').click();
    await flush();
    h400.root.querySelector('[data-modal="turn-off-photos"] [data-modal-confirm]').click();
    await settle();
    assert.strictEqual(h400.root.querySelector('.ss-pill').getAttribute('data-state'), 'off');
    assert.ok(h400.root.querySelector('.ss-notice.err') === null, 'no error banner when already turned off');
    h400.dispose();

    // Negative twin: HTTP 500 during scanning after a deferred poll renders updated state + error,
    // restores the 2s poll timer, and clears paintDeferred so a later open+cancel does not repaint.
    let scanPoll = 0;
    const h500 = makeHarness(manifestDir, {
      'GET /app/sources/photos/api/state': () => {
        scanPoll += 1;
        return {
          status: 200,
          body: baseState({
            state: 'setting_up',
            substate: 'scanning',
            scan: {
              items_checked: scanPoll === 1 ? 300 : 900,
              items_total: 4500,
              earliest_item_at: null,
              photos_brought_in_so_far: 0,
              paused: false,
            },
          }),
        };
      },
      'POST /app/sources/photos/api/turn-off': { status: 500, body: { code: 'err' } },
    });
    await settle();

    h500.root.querySelector('[data-action="turn-off"]').click();
    await flush();
    const [pollId500, pollTimer500] = [...h500.timers.entries()][0];
    h500.timers.delete(pollId500);
    pollTimer500.fn();
    await settle();
    assert.ok(h500.root.querySelector('[data-modal="turn-off-photos"]') !== null);

    h500.root.querySelector('[data-modal="turn-off-photos"] [data-modal-confirm]').click();
    await settle();
    assert.strictEqual(h500.root.querySelector('.ss-pill').getAttribute('data-state'), 'setting_up');
    assert.ok(h500.root.textContent.includes('900'), 'renders deferred scanning count on error paint');
    assert.ok(h500.root.querySelector('.ss-notice.err') !== null);
    assert.strictEqual(h500.timers.size, 1, 'restores 2s poll timer after turn-off HTTP 500');

    const cardBefore = h500.root.querySelector('[data-photos-substate]');
    h500.root.querySelector('[data-action="turn-off"]').click();
    await flush();
    h500.root.querySelector('[data-modal="turn-off-photos"] [data-modal-cancel]').click();
    await flush();
    assert.ok(h500.root.querySelector('[data-photos-substate]') === cardBefore, 'paintDeferred was cleared by paint() so cancel does not spuriously repaint');
    h500.dispose();
  });

  await test('choose omits /app/health/ trap link and zero-backfill gloss, while bringing_in keeps status link; folds, unchanged polls, visibilitychange, and draft persist', async () => {
    const store = new Map();
    const sessionStorage = {
      getItem: (k) => (store.has(k) ? store.get(k) : null),
      setItem: (k, v) => { store.set(k, String(v)); },
      removeItem: (k) => { store.delete(k); },
    };

    // 1. Choose omits /app/health/ link; non-zero renders plain gloss2; fold stays open across range toggles; none omits gloss2; draft persists across remount.
    const chooseBody = baseState({ state: 'setting_up', substate: 'choose' });
    const h1 = makeHarness(manifestDir, {
      'GET /app/sources/photos/api/state': { status: 200, body: chooseBody },
    }, { sessionStorage });
    await settle();
    assert.strictEqual(h1.root.querySelectorAll('a[href="/app/health/"]').length, 0, 'choose must not link to /app/health/');
    assert.ok(h1.root.textContent.includes(h1.i18n.render('journal.window.sources.photos.estimate.gloss2')), 'non-zero choose renders plain gloss2');
    const chooseFold = h1.root.querySelector('[data-fold-id="choose-left-out"]');
    assert.ok(chooseFold !== null);
    chooseFold.open = true;
    chooseFold.fire({ type: 'toggle', target: chooseFold });
    const sixRadio = h1.root.querySelector('[data-range="6m"] input');
    sixRadio.checked = true;
    sixRadio.fire({ type: 'change', target: sixRadio });
    assert.strictEqual(h1.root.querySelector('[data-fold-id="choose-left-out"]').hasAttribute('open'), true, 'choose-left-out fold stays open across range change');
    const noneRadio = h1.root.querySelector('[data-range="none"] input');
    noneRadio.checked = true;
    noneRadio.fire({ type: 'change', target: noneRadio });
    assert.strictEqual(h1.root.querySelectorAll('a[href="/app/health/"]').length, 0);
    assert.strictEqual(h1.root.textContent.includes(h1.i18n.render('journal.window.sources.photos.estimate.gloss2')), false, 'none range omits older-history pause gloss2');
    h1.dispose();

    const h2 = makeHarness(manifestDir, {
      'GET /app/sources/photos/api/state': { status: 200, body: chooseBody },
      'POST /app/sources/photos/api/choose-range': { status: 200, body: baseState({ state: 'on', substate: 'steady', choice: { range: 'none' } }) },
    }, { sessionStorage });
    await settle();
    assert.strictEqual(h2.root.querySelector('[data-range="none"] input').checked, true, 'sessionStorage draft restores range on remount');
    h2.root.querySelector('[data-action="choose-confirm"]').click();
    await settle();
    assert.strictEqual(store.size, 0, 'draft cleared after choose submit');
    h2.dispose();

    // 2. Bringing_in keeps /app/health/ link, skips DOM rebuild on unchanged poll, repaints on changed poll, and pauses on visibilitychange hidden.
    let pollN = 0;
    const hBring = makeHarness(manifestDir, {
      'GET /app/sources/photos/api/state': () => {
        pollN += 1;
        return {
          status: 200,
          body: baseState({
            state: 'on',
            substate: 'bringing_in',
            choice: { range: '1y', range_start_at: '2025-11-26T00:00:00Z', can_widen: true },
            progress: { chosen_total: 40, arrived: pollN >= 3 ? 15 : 10, in_journal: pollN >= 3 ? 15 : 10, waiting_on_phone: 25, moved_to_trash_by_owner: 0 },
          }),
        };
      },
    });
    await settle();
    assert.ok(hBring.root.querySelectorAll('a[href="/app/health/"]').length >= 1, 'committed bringing_in retains /app/health/ link');

    // Unchanged poll keeps exact DOM node identity.
    const cardBefore = hBring.root.querySelector('[data-photos-substate]');
    const [tid1, t1] = [...hBring.timers.entries()][0];
    hBring.timers.delete(tid1);
    t1.fn();
    await settle();
    assert.ok(hBring.root.querySelector('[data-photos-substate]') === cardBefore, 'unchanged bringing_in poll skips DOM rebuild');

    // Changed poll repaints with updated count.
    const [tid2, t2] = [...hBring.timers.entries()][0];
    hBring.timers.delete(tid2);
    t2.fn();
    await settle();
    assert.ok(hBring.root.textContent.includes('15'), 'changed bringing_in poll repaints updated count');

    // Visibility hidden clears poll timer; visible re-arms polling.
    hBring.doc.visibilityState = 'hidden';
    hBring.doc.fire({ type: 'visibilitychange' });
    assert.strictEqual(hBring.timers.size, 0, 'hidden tab pauses polling');
    hBring.doc.visibilityState = 'visible';
    hBring.doc.fire({ type: 'visibilitychange' });
    await settle();
    assert.strictEqual(hBring.timers.size, 1, 'visible tab re-arms polling');
    hBring.dispose();
  });

  const PHOTO = (day, segment) => ({ day, stream: 'photos', segment, captured_at: null, thumb_url: '/t.jpg', caption: '' });
  const UNSURE = 'journal.window.shared.write.unconfirmed';
  const FAILED = 'journal.window.sources.photos.error.action';
  const REFUSED = { status: 403, body: { error: 'Forbidden', reason_code: 'pl_revoked' } };

  // A journal in memory. `fate` is what becomes of the next change: carried out
  // and answered (null), carried out with its reply lost ('500', 'cut',
  // 'silent'), not carried out and not answered ('gone'), carried out only when
  // `land()` is called ('late'), or an answer of its own.
  function journal({ snap, photos = [] }) {
    const j = { snap: baseState(snap), photos, fate: null, made: 0, sent: [], land: null, readFails: null, listFails: null, stuck: [] };
    const set = (patch) => { j.snap = { ...j.snap, ...patch }; };
    const make = (name, body) => {
      j.made += 1;
      if (name === 'choose-range' || name === 'widen-range') {
        set({ state: 'on', substate: 'bringing_in', choice: { range: body.range, range_start_at: null, can_widen: body.range !== 'all' } });
      }
      if (name === 'pause') set({ state: 'paused', substate: 'paused' });
      if (name === 'resume') set({ state: 'on', substate: 'steady' });
      if (name === 'turn-off') set({ state: 'off', substate: 'off' });
      if (name !== 'trash') return j.snap;
      const chosen = body.segments.map((one) => one.day + one.segment);
      const goes = (one) => chosen.includes(one.day + one.segment) && !j.stuck.includes(one.segment);
      const moved = j.photos.filter(goes).length;
      j.photos = j.photos.filter((one) => !goes(one));
      return { moved, failed: chosen.length - moved, trash_ids: [] };
    };
    const routes = {
      'GET /app/sources/photos/api/state': () => j.readFails || { status: 200, body: j.snap },
      'GET /app/sources/photos/api/photos': (_body, url) => {
        if (j.listFails) return j.listFails;
        const query = new URL(url, 'http://journal.test').searchParams;
        const month = (query.get('month') || '').replace('-', '');
        const place = ({ captured_at, day, segment }) =>
          [captured_at || day.slice(0, 4) + '-' + day.slice(4, 6) + '-' + day.slice(6), day, segment].join('|');
        const months = [...new Set(j.photos.map(({ day }) => day.slice(0, 4) + '-' + day.slice(4, 6)))];
        const all = j.photos.filter((one) => one.day.startsWith(month))
          .sort((a, b) => place(a) < place(b) ? 1 : place(a) > place(b) ? -1 : 0);
        const from = Number(query.get('cursor') || 0);
        const items = all.slice(from, from + Number(query.get('limit')));
        const end = from + items.length;
        if (from === j.failAt) return sourceShell.LOST;
        return { status: 200, body: { months, items, next_cursor: end < all.length ? String(end) : null } };
      },
    };
    for (const name of ['choose-range', 'widen-range', 'pause', 'resume', 'turn-off', 'trash']) {
      routes[`POST /app/sources/photos/api/${name}`] = (body) => {
        const { fate } = j;
        j.sent.push({ name, body });
        if (fate === 'gone') return sourceShell.LOST;
        if (fate === 'late') {
          j.land = () => make(name, body);
          return sourceShell.LOST;
        }
        if (fate && typeof fate === 'object') return fate;
        if (fate === 'slow') return new Promise((resolve) => { j.answer = () => resolve({ status: 200, body: make(name, body) }); j.turnAway = () => resolve(sourceShell.TURNED_AWAY); });
        const out = make(name, body);
        if (fate === 'held') return new Promise((resolve) => { j.answer = () => resolve({ status: 200, body: out }); });
        if (fate === '500') return { status: 500, body: { error: 'Internal Server Error', reason_code: 'photos_library_error' } };
        if (fate === 'cut') return { cut: true };
        if (fate === 'silent') return sourceShell.LOST;
        return { status: 200, body: out };
      };
    }
    return { j, routes };
  }
  const STEADY = { progress: { chosen_total: 20, arrived: 20, in_journal: 20, waiting_on_phone: 0, moved_to_trash_by_owner: 0 }, state: 'on', substate: 'steady', choice: { range: '30d', range_start_at: null, can_widen: true } };
  const press = async (h, selector) => {
    const button = h.root.querySelector(selector);
    assert.ok(button, selector);
    button.click();
    await settle();
  };
  const says = (h, key) => h.root.querySelectorAll('.ss-notice.err').some((one) => one.textContent === h.i18n.render(key));
  const pick = (h, key) => {
    const box = h.root.querySelector(`[data-photo-checkbox="${key}"]`);
    box.checked = !box.checked;
    box.fire({ type: 'change', target: box });
  };
  const status = (h) => h.root.querySelector('[data-photos-substate]').getAttribute('data-photos-substate');

  const CHANGES = {
    choose: {
      snap: { state: 'setting_up', substate: 'choose' },
      fill(h) {
        const pickRange = h.root.querySelector('[data-range="6m"]').querySelector('input');
        pickRange.checked = true;
        pickRange.fire({ type: 'change', target: pickRange });
      },
      async press(h) {
        this.fill(h);
        await press(h, '[data-action="choose-confirm"]');
      },
      made: (h, j) => status(h) === 'bringing_in' && j.snap.choice.range === '6m',
      kept: (h) => h.root.querySelector('[data-range="6m"]').querySelector('input').checked,
    },
    widen: {
      snap: STEADY,
      async fill(h) {
        if (h.root.querySelector('[data-action="widen-confirm"]')) return;
        await press(h, '[data-action="open-widen"]');
        const pickRange = h.root.querySelector('[data-range="1y"]').querySelector('input');
        pickRange.checked = true;
        pickRange.fire({ type: 'change', target: pickRange });
      },
      async press(h) {
        await this.fill(h);
        await press(h, '[data-action="widen-confirm"]');
      },
      made: (h, j) => status(h) === 'bringing_in' && j.snap.choice.range === '1y',
      kept: (h) => h.root.querySelector('[data-range="1y"]').querySelector('input').checked,
    },
    pause: { snap: STEADY, press: (h) => press(h, '[data-action="pause"]'), made: (h) => status(h) === 'paused', again: true },
    resume: { snap: { ...STEADY, state: 'paused', substate: 'paused' }, press: (h) => press(h, '[data-action="resume"]'), made: (h) => status(h) === 'steady', again: true },
    turnOff: {
      snap: STEADY,
      ask: (h) => press(h, '[data-action="turn-off"]'),
      async press(h) {
        await this.ask(h);
        await press(h, '[data-modal-confirm]');
      },
      made: (h) => status(h) === 'off',
    },
    trash: {
      snap: STEADY,
      photos: [PHOTO('20261120', 'a'), PHOTO('20261119', 'b'), PHOTO('20261118', 'c')],
      fill(h) {
        if (h.root.querySelector('[data-picker-bar]')) return;
        pick(h, '20261120/photos/a');
        pick(h, '20261118/photos/c');
      },
      async press(h) {
        this.fill(h);
        await press(h, '[data-action="picker-trash"]');
        await press(h, '[data-modal-confirm]');
      },
      made: (h) => h.root.querySelectorAll('.ph-pick-card').length === 1 && !h.root.querySelector('[data-picker-bar]')
        && h.root.querySelectorAll('.ss-notice.ok').some((one) => one.textContent.includes(h.i18n.render('journal.window.sources.photos.trash.receipt', [['quantity', 2], ['count', '2']]))),
      kept: (h) => h.root.querySelectorAll('.ph-pick-card.picked').length === 2,
    },
  };
  const open = async (change) => {
    const { j, routes } = journal(change);
    const h = makeHarness(manifestDir, routes, change.opts);
    await settle();
    return { h, j };
  };

  for (const [name, change] of Object.entries(CHANGES)) {
    for (const fate of ['500', 'cut', 'silent']) {
      await test(`${name}: made, and its reply lost (${fate}), it is shown as made`, async () => {
        const { h, j } = await open(change);
        j.fate = fate;
        await change.press(h);
        assert.ok(change.made(h, j), h.root.textContent.slice(0, 300));
        assert.ok(!says(h, UNSURE) && !says(h, FAILED));
        assert.deepStrictEqual([j.sent.length, j.made], [1, 1]);
        h.dispose();
      });
    }

    await test(`${name}: with no answer and nothing made, it says so, keeps the choice, and asks before it goes again`, async () => {
      const { h, j } = await open(change);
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

    await test(`${name}: one that lands later is shown on return, or when its answer comes`, async () => {
      const { h, j } = await open(change);
      j.fate = 'late';
      await change.press(h);
      assert.ok(says(h, UNSURE));
      j.land();
      await h.shell.show(false);
      await h.shell.show(true);
      assert.ok(change.made(h, j));
      assert.ok(!says(h, UNSURE));
      h.dispose();
    });

    await test(`${name}: refused, it says why`, async () => {
      const { h, j } = await open(change);
      j.fate = { status: 403, body: { error: 'access has ended here', reason_code: 'pl_revoked' } };
      await change.press(h);
      assert.deepStrictEqual(h.shell.endings, ['denied']);
      assert.ok(h.root.textContent.includes('access has ended here'));
      assert.ok(!says(h, UNSURE));
      j.fate = { status: 400, body: { error: 'Bad Request', reason_code: 'invalid_request', detail: 'no photo range is chosen yet' } };
      await change.press(h);
      // A set of photos can be begun and still be answered this way.
      assert.ok(says(h, name === 'trash' ? UNSURE : FAILED));
      assert.strictEqual(j.sent.length, 2);
      j.fate = { status: 404, body: { error: 'Not Found', reason_code: 'photos_library_disabled' } };
      h.shell.say(true);
      await change.press(h);
      assert.strictEqual(h.root.querySelector('.ss-pill').getAttribute('data-state'), 'off');
      assert.ok(!h.root.querySelector('[data-photos-substate]') && !h.root.querySelector('[data-modal-confirm]'), 'the source is off on this journal');
      h.dispose();
    });
  }

  await sourceShell.lockCases(test, CHANGES, {
    open,
    unsure: (h) => says(h, UNSURE),
    status: '/app/sources/photos/api/state',
    idle: Object.fromEntries([['steady', 'steady'], ['while it polls', 'bringing_in']].map(([name, substate]) => [name, {
      change: { ...CHANGES.pause, snap: { ...STEADY, substate } },
      move(j) { j.snap = { ...j.snap, progress: { ...j.snap.progress, in_journal: 4321, chosen_total: 5000 } }; },
      shows: (h) => /4,321|5,000/.test(h.root.textContent),
    }])),
  });

  await test('photos moved only in part, with a lock before the answer: those that are gone leave the page', async () => {
    const { h, j } = await open(CHANGES.trash);
    j.stuck = ['c'];
    j.fate = 'held';
    await CHANGES.trash.press(h);
    await h.shell.lock();
    await h.shell.unlock();
    assert.ok(says(h, UNSURE));
    assert.deepStrictEqual(h.root.querySelectorAll('.ph-pick-card').map((one) => one.getAttribute('data-photo-key')), ['20261119/photos/b', '20261118/photos/c']);
    assert.strictEqual(h.root.querySelectorAll('.ph-pick-card.picked').length, 1);
    h.dispose();
  });

  await test('a choice that another window has made already is shown as made', async () => {
    const { h, j } = await open(CHANGES.turnOff);
    j.snap = { ...j.snap, state: 'off', substate: 'off' };
    j.fate = { status: 400, body: { error: 'Bad Request', reason_code: 'invalid_request' } };
    await CHANGES.turnOff.press(h);
    assert.strictEqual(status(h), 'off');
    assert.ok(!says(h, FAILED));
    h.dispose();
  });

  await test('a first choice sent after another window chose and widened gives way to the range that is saved', async () => {
    const drafts = new Map();
    const sessionStorage = {
      getItem: (key) => (drafts.has(key) ? drafts.get(key) : null),
      setItem: (key, value) => { drafts.set(key, String(value)); },
      removeItem: (key) => { drafts.delete(key); },
    };
    const errors = (h) => h.root.querySelectorAll('.ss-notice.err').length;
    const old = async () => {
      const page = await open({ ...CHANGES.choose, opts: { sessionStorage } });
      // Chosen in another window, then widened there.
      page.j.snap = { ...page.j.snap, ...STEADY, choice: { range: '1y', range_start_at: null, can_widen: true } };
      page.j.fate = { status: 400, body: { error: 'Bad Request', reason_code: 'choice_already_saved', detail: 'x' } };
      return page;
    };
    const drawn = (h) => {
      assert.strictEqual(status(h), 'steady');
      assert.ok(!h.root.querySelector('[data-action="choose-confirm"]'), 'the chooser is gone');
      assert.ok(h.root.textContent.includes(h.i18n.render('journal.window.sources.selective.range.one.year')));
      assert.strictEqual(errors(h), 0);
      assert.strictEqual(drafts.size, 0);
    };

    const { h, j } = await old();
    await CHANGES.choose.press(h);
    drawn(h);
    assert.deepStrictEqual([j.sent.length, j.made], [1, 0]);
    h.dispose();

    // The saved range can't be read just then.
    const later = await old();
    later.j.readFails = { status: 500, body: {} };
    await CHANGES.choose.press(later.h);
    assert.ok(CHANGES.choose.kept(later.h));
    assert.ok(says(later.h, 'journal.window.sources.photos.error.load'));
    later.j.readFails = null;
    await later.h.shell.show(false);
    await later.h.shell.show(true);
    await settle();
    drawn(later.h);
    later.h.dispose();
  });

  await test('a late answer to one change leaves the next one its turn', async () => {
    const { h, j } = await open(CHANGES.pause);
    const held = () => {
      let answer = null;
      const fate = new Promise((resolve) => { answer = resolve; });
      return { fate, answer };
    };
    const first = held();
    j.fate = first.fate;
    await press(h, '[data-action="pause"]');
    await h.shell.wait(61000);
    assert.ok(says(h, UNSURE));
    const second = held();
    j.fate = second.fate;
    await CHANGES.widen.press(h);
    const old = j.snap;
    j.snap = { ...j.snap, state: 'paused', substate: 'paused' };
    const before = h.requests.filter((one) => one.url.endsWith('/api/state')).length;
    first.answer({ status: 200, body: old });
    await settle();
    assert.strictEqual(status(h), 'paused', 'what the journal has by now');
    assert.strictEqual(h.requests.filter((one) => one.url.endsWith('/api/state')).length - before, 1, 'one new read');
    assert.ok(h.root.querySelector('[data-action="turn-off"]').disabled, 'the other change is still on its way');
    second.answer({ status: 400, body: { error: 'Bad Request', reason_code: 'invalid_request' } });
    await settle();
    assert.ok(!h.root.querySelector('[data-action="turn-off"]').disabled);
    h.dispose();
  });

  await test('photos that couldn’t be moved stay picked, and the move isn’t called done', async () => {
    const { h, j } = await open(CHANGES.trash);
    j.stuck = ['c'];
    await CHANGES.trash.press(h);
    assert.ok(says(h, FAILED));
    assert.deepStrictEqual(h.root.querySelectorAll('.ph-pick-card').map((one) => one.getAttribute('data-photo-key')), ['20261119/photos/b', '20261118/photos/c']);
    assert.deepStrictEqual(h.root.querySelectorAll('.ph-pick-card.picked').map((one) => one.getAttribute('data-photo-key')), ['20261118/photos/c']);

    // One that is gone already is no failure.
    j.stuck = [];
    j.photos = j.photos.filter((one) => one.segment !== 'c');
    await press(h, '[data-action="picker-trash"]');
    await press(h, '[data-modal-confirm]');
    assert.ok(!says(h, FAILED));
    assert.strictEqual(h.root.querySelectorAll('.ph-pick-card').length, 1);
    h.dispose();

    // Which ones they were can't be read: none is called gone.
    const unread = await open(CHANGES.trash);
    unread.j.stuck = ['c'];
    CHANGES.trash.fill(unread.h);
    unread.j.listFails = sourceShell.LOST;
    await CHANGES.trash.press(unread.h);
    assert.ok(says(unread.h, FAILED) && CHANGES.trash.kept(unread.h));
    unread.h.dispose();

    // So are those that a first copy of the request has moved.
    const twice = await open(CHANGES.trash);
    let answer = null;
    twice.j.fate = new Promise((resolve) => { answer = resolve; });
    await CHANGES.trash.press(twice.h);
    twice.j.photos = twice.j.photos.filter((one) => one.segment === 'b');
    answer({ status: 200, body: { moved: 0, failed: 2, trash_ids: [] } });
    await settle();
    assert.ok(CHANGES.trash.made(twice.h));
    twice.h.dispose();
  });

  for (const [what, fate, line] of [['gets no answer', 'gone', UNSURE], ['fails', null, FAILED]]) {
    await test(`a photo from further down the list couldn’t be moved, and the next move ${what}: it isn’t called moved`, async () => {
      const picked = (h) => Boolean(h.root.querySelector('[data-picker-bar]'));
      const { h, j } = await open({ snap: STEADY, photos: Array.from({ length: 60 }, (_, at) => PHOTO('20261120', String(1000 - at))) });
      await press(h, '[data-action="picker-load-more"]');
      pick(h, '20261120/photos/945');
      j.stuck = ['945'];
      await press(h, '[data-action="picker-trash"]');
      await press(h, '[data-modal-confirm]');
      assert.ok(says(h, FAILED) && picked(h));
      assert.ok(!h.root.querySelector('[data-photo-key="20261120/photos/945"]'), 'the list starts over');
      j.fate = fate;
      await press(h, '[data-action="picker-trash"]');
      await press(h, '[data-modal-confirm]');
      assert.strictEqual(h.root.querySelectorAll('.ss-notice.ok').length, 0, 'none is called moved');
      assert.ok(picked(h), 'it stays picked');
      assert.ok(says(h, line));
      h.dispose();
    });
  }

  await test('a move whose reply was lost is looked for as far down the list as its photos go', async () => {
    const many = Array.from({ length: 260 }, (_, at) => ({ ...PHOTO('20261120', String(1000 - at)), captured_at: '2026-11-20T09:00:00Z' }));
    const { h, j } = await open({ snap: STEADY, photos: many });
    for (let i = 0; i < 5; i += 1) await press(h, '[data-action="picker-load-more"]');
    pick(h, '20261120/photos/745');
    j.fate = 'gone';
    await press(h, '[data-action="picker-trash"]');
    await press(h, '[data-modal-confirm]');
    assert.ok(says(h, UNSURE), 'it is still there, on the second page');
    h.dispose();
  });

  const filter = (h, value) => {
    const select = h.root.querySelector('#ph-month-filter');
    select.value = value;
    select.fire({ type: 'change', target: select });
  };

  await test('switching months retires the old grid and its picks before the new reply', async () => {
    const may = PHOTO('20260530', 'a');
    const june = { ...PHOTO('20260601', 'b'), captured_at: '2026-05-31T23:00:00Z' };
    const { h, j } = await open({ snap: STEADY, photos: [may, june] });
    filter(h, '2026-05');
    await settle();
    pick(h, '20260530/photos/a');
    const old = h.root.querySelector('[data-photo-checkbox]');
    let release;
    j.listFails = new Promise((resolve) => { release = resolve; });
    filter(h, '2026-06');
    assert.ok(!h.root.querySelector('[data-photo-checkbox]'));
    assert.ok(!h.root.querySelector('[data-picker-bar]'));
    old.fire({ type: 'change', target: old });
    await settle();
    j.listFails = null;
    release({ status: 200, body: { items: [june], months: ['2026-06', '2026-05'], next_cursor: null } });
    await settle();
    assert.ok(!h.root.querySelector('[data-picker-bar]'));
    pick(h, '20260601/photos/b');
    j.fate = 'gone';
    await press(h, '[data-action="picker-trash"]');
    assert.strictEqual(j.sent.length, 0);
    await press(h, '[data-modal-confirm]');
    assert.deepStrictEqual(j.sent, [{ name: 'trash', body: { segments: [{ day: june.day, stream: 'photos', segment: 'b' }] } }]);
    assert.ok(says(h, UNSURE) && h.root.querySelector('[data-photo-checkbox]').checked);
    assert.ok(!h.root.querySelector('.ss-notice.ok'));
    filter(h, 'all');
    await settle();
    old.fire({ type: 'change', target: old });
    assert.ok(!h.root.querySelector('[data-picker-bar]'));
    pick(h, '20260530/photos/a');
    assert.ok(h.root.querySelector('[data-picker-bar]'));
    h.dispose();
  });

  await test('a partial move checks the selected month through the last pick, even across pages', async () => {
    for (const losePage of [false, true]) {
      const photos = Array.from({ length: 202 }, (_, i) => PHOTO('20260601', String(100 + i)));
      photos.push({ ...PHOTO('20260602', 'later'), captured_at: '2026-05-31T23:00:00Z' });
      photos.push(PHOTO('20260531', 'outside'));
      const { h, j } = await open({ snap: STEADY, photos });
      filter(h, '2026-06');
      await settle();
      pick(h, '20260601/photos/301');
      for (let i = 0; i < 4; i += 1) await press(h, '[data-action="picker-load-more"]');
      pick(h, '20260602/photos/later');
      j.stuck = ['later'];
      if (losePage) j.failAt = 200;
      await press(h, '[data-action="picker-trash"]');
      await press(h, '[data-modal-confirm]');
      const check = h.requests.find(({ url }) => url.includes('cursor=200'));
      assert.ok(check && check.url.includes('month=2026-06'));
      assert.ok(says(h, FAILED));
      assert.ok(j.photos.some((item) => item.segment === '300'));
      assert.ok(!j.photos.some((item) => item.segment === '301'));
      await press(h, '[data-action="picker-trash"]');
      await press(h, '[data-modal-confirm]');
      assert.deepStrictEqual(j.sent[1].body.segments.map((item) => item.segment), losePage ? ['301', 'later'] : ['later']);
      h.dispose();
    }
  });

  await test('a new month takes over from a page on its way, and one that fails to load isn’t called empty', async () => {
    const photos = [PHOTO('20261120', 'a'), PHOTO('20261019', 'b')];
    const { h, j } = await open({ snap: STEADY, photos });
    const real = j.listFails;
    let release = null;
    j.listFails = new Promise((resolve) => { release = resolve; });
    filter(h, '2026-11');
    await settle();
    j.listFails = real;
    filter(h, '2026-10');
    await settle();
    release({ status: 200, body: { months: ['2026-11', '2026-10'], items: [photos[0]], next_cursor: null } });
    await settle();
    assert.deepStrictEqual(h.root.querySelectorAll('.ph-pick-card').map((one) => one.getAttribute('data-photo-key')), ['20261019/photos/b']);

    j.listFails = sourceShell.LOST;
    filter(h, '2026-11');
    await settle();
    assert.ok(!h.root.textContent.includes(h.i18n.render('journal.window.sources.photos.picker.empty')));
    assert.ok(says(h, 'journal.window.sources.photos.error.load'));
    j.listFails = null;
    await press(h, '[data-action="picker-retry"]');
    assert.deepStrictEqual(h.root.querySelectorAll('.ph-pick-card').map((one) => one.getAttribute('data-photo-key')), ['20261120/photos/a']);
    h.dispose();
  });

  await test('on a link slower than the poll there is one read at a time, and its answer is drawn', async () => {
    const { h, j } = await open({ snap: { ...STEADY, substate: 'bringing_in' } });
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
    release({ status: 200, body: { ...STEADY, substate: 'scanning' } });
    await settle();
    assert.strictEqual(status(h), 'scanning');
    await h.shell.tick();
    assert.strictEqual(asked, 2, 'and the next one follows');
    h.dispose();
  });

  await test('missed and refused reads leave the page and its poll alone; idle, it reads on return', async () => {
    const { h, j } = await open({ snap: { ...STEADY, substate: 'bringing_in' } });
    j.readFails = sourceShell.LOST;
    for (let i = 0; i < 3; i += 1) await h.shell.tick();
    assert.strictEqual(status(h), 'bringing_in');
    j.readFails = null;
    j.snap = { ...j.snap, substate: 'steady' };
    await h.shell.tick();
    assert.strictEqual(status(h), 'steady');
    assert.strictEqual(h.timers.size, 0);
    await h.shell.show(false);
    j.snap = { ...j.snap, state: 'paused', substate: 'paused' };
    await h.shell.show(true);
    assert.strictEqual(status(h), 'paused');
    j.readFails = REFUSED;
    await h.shell.show(false);
    await h.shell.show(true);
    assert.strictEqual(h.sandbox.location.href, '/', 'the shell takes a page whose access has ended away');
    assert.strictEqual(status(h), 'paused');
    j.readFails = null;
    j.snap = { ...j.snap, ...STEADY, substate: 'bringing_in' };
    await h.shell.show(false);
    await h.shell.show(true);
    assert.strictEqual(status(h), 'bringing_in');
    j.readFails = REFUSED;
    await h.shell.tick();
    j.readFails = null;
    j.snap = { ...j.snap, substate: 'steady' };
    await h.shell.tick();
    assert.strictEqual(status(h), 'steady', 'the poll goes on');
    h.dispose();
  });

  await test('photos that couldn’t be listed are asked for again on return', async () => {
    const { h, j } = await open({ snap: { ...STEADY, substate: 'bringing_in' }, photos: [PHOTO('20261120', 'a')] });
    j.listFails = sourceShell.LOST;
    j.snap = { ...j.snap, substate: 'steady' };
    await h.shell.tick();
    assert.ok(says(h, 'journal.window.sources.photos.error.load'));
    j.listFails = null;
    await h.shell.show(false);
    await h.shell.show(true);
    assert.ok(h.root.querySelector('[data-photo-key="20261120/photos/a"]'));
    assert.ok(!says(h, 'journal.window.sources.photos.error.load'));
    h.dispose();
  });

  await test('a return while a change is out is read for once that change has ended', async () => {
    const { h, j } = await open(CHANGES.trash);
    let answer = null;
    j.fate = new Promise((resolve) => { answer = resolve; });
    await CHANGES.trash.press(h);
    await h.shell.show(false);
    j.snap = { ...j.snap, substate: 'bringing_in' };
    await h.shell.show(true);
    assert.strictEqual(status(h), 'steady');
    answer(sourceShell.LOST);
    await settle();
    assert.ok(says(h, UNSURE));
    assert.strictEqual(status(h), 'bringing_in');
    h.dispose();
  });

  await test('a read already under way never draws over a change, and a redraw keeps focus', async () => {
    const { h, j } = await open({ snap: { ...STEADY, substate: 'bringing_in' } });
    const old = j.snap;
    let release = null;
    j.readFails = new Promise((resolve) => { release = () => resolve({ status: 200, body: old }); });
    await h.shell.tick();
    j.readFails = null;
    await press(h, '[data-action="pause"]');
    release();
    await settle();
    assert.strictEqual(status(h), 'paused');
    h.dispose();

    const poll = await open({ snap: { ...STEADY, substate: 'bringing_in' } });
    const button = poll.h.root.querySelector('[data-action="pause"]');
    button.focus();
    poll.j.snap = { ...poll.j.snap, progress: { ...poll.j.snap.progress, arrived: 7 } };
    await poll.h.shell.tick();
    const again = poll.h.root.querySelector('[data-action="pause"]');
    assert.ok(again !== button && poll.h.doc.activeElement === again);
    poll.h.dispose();
  });

  await test('a range the owner picked after one was sent stays while that one is brought in, and the one that was sent closes', async () => {
    const steady = (range, more) => ({ ...STEADY, choice: { range, range_start_at: null, can_widen: true, ...more } });
    for (const [newer, choice, stays] of [[true, {}, true], [false, {}, false], [true, { can_widen: false }, false]]) {
      const { h, j } = await open(CHANGES.widen);
      j.fate = 'late';
      await CHANGES.widen.press(h);
      assert.ok(says(h, UNSURE));
      if (newer) {
        const pickRange = h.root.querySelector('[data-range="all"]').querySelector('input');
        pickRange.checked = true;
        pickRange.fire({ type: 'change', target: pickRange });
      }
      j.land();
      await h.shell.show(false);
      await h.shell.show(true);
      assert.strictEqual(status(h), 'bringing_in');
      j.snap = { ...j.snap, ...steady('1y', choice) };
      await h.shell.tick();
      assert.strictEqual(status(h), 'steady');
      assert.strictEqual(Boolean(h.root.querySelector('[data-action="widen-confirm"]')), stays, `${newer} ${stays}`);
      if (stays) assert.ok(h.root.querySelector('[data-range="all"]').querySelector('input').checked);
      h.dispose();
    }
  });

  await test('a late reply ends the doubt, and leaves what is newer as it is', async () => {
    const inDoubt = async (name) => {
      const box = await open(CHANGES[name]);
      let answer = null;
      box.j.fate = new Promise((resolve) => { answer = resolve; });
      await CHANGES[name].press(box.h);
      await box.h.shell.wait(61000);
      assert.ok(says(box.h, UNSURE), name);
      box.j.fate = null;
      return { ...box, async reply(body) { answer({ status: 200, body }); await settle(); } };
    };

    const { h, j, reply } = await inDoubt('widen');
    await press(h, '[data-action="pause"]');
    assert.strictEqual(status(h), 'paused');
    await reply({ ...j.snap, state: 'on', substate: 'bringing_in', choice: { range: '1y', range_start_at: null, can_widen: true } });
    assert.strictEqual(status(h), 'paused');
    assert.ok(CHANGES.widen.kept(h), 'it isn’t so, and the choice is still open');
    j.fate = 'gone';
    await CHANGES.resume.press(h);
    assert.ok(says(h, UNSURE));
    h.dispose();

    // The words are about the newest press.
    const two = await inDoubt('pause');
    two.j.fate = 'gone';
    await CHANGES.turnOff.press(two.h);
    assert.ok(says(two.h, UNSURE));
    await two.reply(two.j.snap);
    assert.ok(says(two.h, UNSURE), 'the newer one is still in doubt');
    two.h.dispose();

    // Chosen, and widened in another window since. The owner has the editor open.
    const first = await inDoubt('choose');
    first.j.snap = { ...first.j.snap, ...STEADY, choice: { range: '1y', range_start_at: null, can_widen: true } };
    await first.h.shell.show(false);
    await first.h.shell.show(true);
    await press(first.h, '[data-action="open-widen"]');
    await first.reply({ ...first.j.snap, substate: 'bringing_in', choice: { range: '6m', range_start_at: null, can_widen: true } });
    assert.strictEqual(status(first.h), 'steady');
    assert.ok(first.h.root.querySelector('[data-action="widen-confirm"]'), 'it stays open');
    first.h.dispose();

    // And back to what was chosen, as the reply's own read says.
    const back = await inDoubt('choose');
    const chosen = { ...back.j.snap, ...STEADY, choice: { range: '6m', range_start_at: null, can_widen: true } };
    back.j.snap = { ...chosen, choice: { ...chosen.choice, range: '1y' } };
    await back.h.shell.show(false);
    await back.h.shell.show(true);
    await press(back.h, '[data-action="open-widen"]');
    back.j.snap = chosen;
    await back.reply(chosen);
    assert.ok(!says(back.h, UNSURE));
    assert.ok(back.h.root.querySelector('[data-action="widen-confirm"]'), 'it stays open');
    back.h.dispose();

    const moved = await inDoubt('trash');
    moved.j.photos = moved.j.photos.filter((one) => one.segment === 'b');
    await moved.reply({ moved: 2, failed: 0, trash_ids: [] });
    assert.ok(CHANGES.trash.made(moved.h) && !says(moved.h, UNSURE));
    moved.h.dispose();

    // The line is about the newest move, and so are the words.
    const next = await inDoubt('trash');
    ['20261120/photos/a', '20261118/photos/c', '20261119/photos/b'].forEach((key) => pick(next.h, key));
    await press(next.h, '[data-action="picker-trash"]');
    await press(next.h, '[data-modal-confirm]');
    next.j.fate = 'gone';
    await CHANGES.pause.press(next.h);
    assert.ok(says(next.h, UNSURE));
    next.j.photos = [];
    await next.reply({ moved: 2, failed: 0, trash_ids: [] });
    const line = (quantity) => next.h.i18n.render('journal.window.sources.photos.trash.receipt', [['quantity', quantity], ['count', String(quantity)]]);
    assert.ok(next.h.root.textContent.includes(line(1)) && !next.h.root.textContent.includes(line(2)));
    assert.ok(says(next.h, UNSURE), 'the newer one is still in doubt');
    next.h.dispose();
  });

  return cases;
};
