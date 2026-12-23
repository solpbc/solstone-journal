// SPDX-License-Identifier: AGPL-3.0-only
// Copyright (c) 2026 sol pbc

const assert = require('assert');
const path = require('path');
const { journalContext } = require('./journal_catalog_dom.js');
globalThis.JournalI18n = journalContext({}).JournalI18n;
const sources = require(path.join(__dirname, '../assets/sources/sources.js'));

const NOW = Date.parse('2026-03-04T08:00:00Z');
const ZONE = 'America/Denver';
const MIN = 60 * 1000;

function iso(ms) {
  return new Date(ms).toISOString().replace('.000Z', 'Z');
}

function client(label, fields) {
  return Object.assign({
    display_label: label,
    owner_label: '',
    device_label: label,
    kind: 'cert',
    last_accepted_ingest_at: null,
    source_delivery: null,
    reported: { platform: 'linux', device_type: 'desktop' },
    capture_state: 'active',
    unassessed_reason: null,
  }, fields);
}

function at(ms, extra) {
  return Object.assign({
    state: 'current',
    elapsed_ms: 1,
    last_accepted_ingest_at: iso(ms),
    ingest_rejection: null,
  }, extra);
}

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

function make(tag) {
  const node = {
    tagName: String(tag).toUpperCase(),
    className: '',
    children: [],
    attrs: {},
    listeners: {},
    text: '',
  };
  Object.defineProperty(node, 'textContent', {
    get() {
      return node.text + node.children.map((child) => child.textContent).join('');
    },
    set(value) {
      node.text = value == null ? '' : String(value);
      node.children = [];
    },
  });
  node.setAttribute = (key, value) => { node.attrs[key] = String(value); };
  node.getAttribute = (key) => (Object.prototype.hasOwnProperty.call(node.attrs, key) ? node.attrs[key] : null);
  node.appendChild = (child) => { node.children.push(child); return child; };
  node.addEventListener = (type, fn) => { (node.listeners[type] = node.listeners[type] || []).push(fn); };
  node.click = () => Promise.all((node.listeners.click || []).map((fn) => fn()));
  node.querySelectorAll = (sel) => walk(node, []).filter((item) => matches(item, sel));
  node.querySelector = (sel) => node.querySelectorAll(sel)[0] || null;
  return node;
}

function documentFor() {
  const root = make('main');
  root.attrs.id = 'sources-root';
  return {
    root,
    doc: {
      createElement: make,
      getElementById: (id) => (id === 'sources-root' ? root : root.querySelector('#' + id)),
    },
  };
}

function render(payload, layout, now) {
  const { doc, root } = documentFor();
  sources.render(doc, root, payload, { now: now == null ? NOW : now, timeZone: ZONE, layout: layout || 'wide' });
  return root;
}

function ok(clients) {
  return { status: 200, body: { clients } };
}

function deviceBox(root, label) {
  return root.querySelectorAll('.sources-device').find((node) => node.getAttribute('data-device') === label);
}

function cell(root, source, label) {
  const box = deviceBox(root, label);
  if (!box) return undefined;
  const row = box.querySelectorAll('[data-source]').find((node) => node.getAttribute('data-source') === source);
  if (!row) return undefined;
  const found = row.querySelector('.sources-cell');
  return found ? found.textContent : '';
}

function deviceRowLabels(root, label) {
  const box = deviceBox(root, label);
  if (!box) return [];
  return box.querySelectorAll('li').filter((node) => node.getAttribute('data-source')).map((node) => node.getAttribute('data-source'));
}

function rowLabels(root) {
  const seen = [];
  root.querySelectorAll('[data-source]').forEach((node) => {
    if (node.tagName !== 'LI') return;
    const label = node.getAttribute('data-source');
    if (seen.indexOf(label) === -1) seen.push(label);
  });
  return seen;
}

function count(root, phrase) {
  const text = root.textContent;
  let found = 0;
  let index = 0;
  while (text.indexOf(phrase, index) !== -1) {
    found += 1;
    index = text.indexOf(phrase, index) + phrase.length;
  }
  return found;
}

function controls(root) {
  return root.querySelectorAll('button').concat(root.querySelectorAll('input')).map((node) => node.textContent);
}

const tests = [];
function test(name, fn) { tests.push([name, fn]); }

test('relative scale uses the caller clock and zone', () => {
  assert.strictEqual(sources.relative(NOW - 59 * 1000, NOW, ZONE), 'just now');
  assert.strictEqual(sources.relative(NOW - 60 * 1000, NOW, ZONE), '1 minute ago');
  assert.strictEqual(sources.relative(NOW - 90 * MIN, NOW, ZONE), '1 hour ago');
  assert.strictEqual(sources.relative(NOW - 119 * MIN, NOW, ZONE), '1 hour ago');
  assert.strictEqual(sources.relative(NOW + 5 * 3600000, NOW, ZONE), 'just now');
  assert.strictEqual(
    sources.relative('2026-03-03T06:00:00Z', NOW, ZONE),
    new Intl.DateTimeFormat('en-US', { month: 'long', day: 'numeric', timeZone: ZONE }).format(new Date('2026-03-03T06:00:00Z')),
  );
  assert.notStrictEqual(sources.relative('2026-03-03T06:00:00Z', NOW, ZONE), 'yesterday');
  const evening = Date.parse('2026-03-04T06:30:00Z');
  assert.strictEqual(sources.relative('2026-03-02T19:00:00Z', evening, ZONE), 'yesterday');
  assert.strictEqual(
    sources.relative('2025-03-03T18:00:00Z', NOW, ZONE),
    new Intl.DateTimeFormat('en-US', { month: 'long', day: 'numeric', year: 'numeric', timeZone: ZONE }).format(new Date('2025-03-03T18:00:00Z')),
  );
  assert.strictEqual(sources.relative('not-a-date', NOW, ZONE), '');
});

test('a named source five minutes before the clock reads 5 minutes ago', () => {
  const root = render(ok([client('studio', {
    last_accepted_ingest_at: iso(NOW - 5 * MIN),
    source_delivery: { audio: at(NOW - 5 * MIN) },
  })]));
  assert.strictEqual(cell(root, 'audio', 'studio'), '5 minutes ago');
});

test('rows follow the named order and fold only the mapped keys', () => {
  const root = render(ok([client('studio', {
    last_accepted_ingest_at: iso(NOW - 10 * MIN),
    source_delivery: {
      watch: at(NOW - 30 * MIN),
      'watch-audio': at(NOW - 10 * MIN),
      audio: at(NOW - 40 * MIN),
      tmux: at(NOW - 8 * MIN),
      terminal: at(NOW - 50 * MIN),
      browser: at(NOW - 20 * MIN),
      obsidian: at(NOW - 15 * MIN),
      'browser-safari': at(NOW - 12 * MIN),
      mic: at(NOW - 11 * MIN),
      share: at(NOW - 9 * MIN),
      mobile: at(NOW - 9 * MIN),
      'mobile-segment': at(NOW - 9 * MIN),
      '': at(NOW - 9 * MIN),
      screen: { state: 'unknown', elapsed_ms: null, last_accepted_ingest_at: 'not-a-date', ingest_rejection: null },
    },
  })]));
  assert.deepStrictEqual(rowLabels(root), ['audio', 'terminal', 'browsers', 'Obsidian', 'watch', 'other sources']);
  assert.strictEqual(cell(root, 'terminal', 'studio'), sources.relative(NOW - 8 * MIN, NOW, ZONE));
  assert.strictEqual(cell(root, 'watch', 'studio'), sources.relative(NOW - 10 * MIN, NOW, ZONE));
  assert.strictEqual(cell(root, 'audio', 'studio'), sources.relative(NOW - 40 * MIN, NOW, ZONE));
  assert.strictEqual(rowLabels(root).indexOf('tmux'), -1);
  assert.strictEqual(rowLabels(root).indexOf('screen'), -1);
  assert.strictEqual(root.textContent.includes('needs_attention'), false);
  assert.strictEqual(root.textContent.includes('cert'), false);
});

test('watch-glow folds into the glow row with the newest timestamp', () => {
  const root = render(ok([client('phone', {
    last_accepted_ingest_at: iso(NOW - 4 * MIN),
    source_delivery: {
      glow: at(NOW - 20 * MIN),
      'watch-glow': at(NOW - 4 * MIN),
    },
    reported: { platform: 'ios', device_type: 'phone' },
  })]));
  assert.deepStrictEqual(rowLabels(root), ['glow']);
  assert.strictEqual(cell(root, 'glow', 'phone'), sources.relative(NOW - 4 * MIN, NOW, ZONE));
  assert.strictEqual(rowLabels(root).indexOf('watch-glow'), -1);
});

test('an unparseable sibling does not blank a parseable one', () => {
  const root = render(ok([client('studio', {
    last_accepted_ingest_at: iso(NOW - 8 * MIN),
    source_delivery: {
      terminal: at(NOW - 8 * MIN),
      tmux: { state: 'unknown', elapsed_ms: null, last_accepted_ingest_at: 'not-a-date', ingest_rejection: null },
    },
  })]));
  assert.strictEqual(cell(root, 'terminal', 'studio'), sources.relative(NOW - 8 * MIN, NOW, ZONE));
});

test('folds stay on the device that named the key', () => {
  const root = render(ok([
    client('studio', {
      last_accepted_ingest_at: iso(NOW - 20 * MIN),
      source_delivery: { browser: at(NOW - 20 * MIN) },
    }),
    client('phone', {
      last_accepted_ingest_at: iso(NOW - 5 * MIN),
      source_delivery: { browsers: at(NOW - 5 * MIN) },
      reported: { platform: 'ios', device_type: 'phone' },
    }),
  ]));
  assert.strictEqual(cell(root, 'browsers', 'studio'), sources.relative(NOW - 20 * MIN, NOW, ZONE));
  assert.strictEqual(cell(root, 'browsers', 'phone'), sources.relative(NOW - 5 * MIN, NOW, ZONE));
});

test('safari source maps into timestamp-only browsers cells and surfaces device attention without raw wire tokens', () => {
  const root = render(ok([
    client('phone', {
      cid: 'sha256:aaaa1111222233334444555566667777',
      last_accepted_ingest_at: iso(NOW - 4 * MIN),
      source_delivery: {
        safari: {
          state: 'needs_attention',
          elapsed_ms: 4 * MIN,
          last_accepted_ingest_at: iso(NOW - 4 * MIN),
          ingest_rejection: { reason_code: 'browser_record_invalid', first: iso(NOW - MIN), latest: iso(NOW - MIN), active_count: 1 },
        },
      },
      reported: { platform: 'ios', device_type: 'phone' },
    }),
  ]));
  assert.strictEqual(cell(root, 'browsers', 'phone'), sources.relative(NOW - 4 * MIN, NOW, ZONE));
  assert.strictEqual(rowLabels(root).indexOf('safari'), -1);
  const card = deviceBox(root, 'phone');
  assert.ok(card.className.includes('is-attention'));
  assert.strictEqual(card.querySelector('.ss-pill').getAttribute('data-state'), 'needs_attention');
  assert.ok(card.querySelector('.sources-device-attn').textContent.includes('browsers'));
  assert.ok(card.querySelector('.sol-device-card-head').getAttribute('href').startsWith('/app/network/devices/'));
  for (const rawToken of ['needs_attention', 'paused', 'browser_record_invalid']) {
    assert.strictEqual(root.textContent.includes(rawToken), false, rawToken);
  }
});

test('an unnamed accept that says nothing it carried is the device time and not a source cell', () => {
  for (const key of ['', 'mobile-segment']) {
    const root = render(ok([client('studio', {
      last_accepted_ingest_at: iso(NOW - 5 * MIN),
      source_delivery: { [key]: at(NOW - 5 * MIN) },
    })]));
    assert.strictEqual(root.querySelector('table'), null, key);
    assert.strictEqual(deviceBox(root, 'studio').querySelector('.sources-device-time').textContent, '5 minutes ago');
    assert.strictEqual(count(root, 'nothing added yet'), 0, key);
    assert.strictEqual(rowLabels(root).indexOf('audio'), -1);
    assert.strictEqual(rowLabels(root).indexOf('screen'), -1);
    assert.strictEqual(rowLabels(root).indexOf('location'), -1);
  }
});

test('a device\'s own capture fills only that device\'s card rows', () => {
  const root = render(ok([
    client('studio', {
      last_accepted_ingest_at: iso(NOW - 2 * MIN),
      source_delivery: {
        '': at(NOW - 2 * MIN, { carried: ['audio', 'screen'] }),
        browser: at(NOW - 30 * MIN),
      },
      reported: { platform: 'macos', device_type: 'desktop' },
    }),
    client('phone', {
      last_accepted_ingest_at: iso(NOW - 6 * MIN),
      source_delivery: { 'mobile-segment': at(NOW - 6 * MIN, { carried: ['audio', 'location'] }) },
      reported: { platform: 'ios', device_type: 'phone' },
    }),
  ]));
  assert.strictEqual(root.querySelector('table'), null);
  assert.deepStrictEqual(deviceRowLabels(root, 'studio'), ['audio', 'screen', 'browsers']);
  assert.deepStrictEqual(deviceRowLabels(root, 'phone'), ['audio', 'location']);
  assert.strictEqual(cell(root, 'screen', 'studio'), '2 minutes ago');
  assert.strictEqual(cell(root, 'audio', 'studio'), '2 minutes ago');
  assert.strictEqual(cell(root, 'location', 'studio'), undefined);
  assert.strictEqual(cell(root, 'audio', 'phone'), '6 minutes ago');
  assert.strictEqual(cell(root, 'location', 'phone'), '6 minutes ago');
  assert.strictEqual(cell(root, 'screen', 'phone'), undefined);
  // The device time equals its newest cell, so the heading does not repeat it.
  assert.strictEqual(deviceBox(root, 'studio').querySelector('.sources-device-time'), null);
  assert.strictEqual(count(root, 'nothing added yet'), 0);
  // Each card carries an honest scope note with zero fake toggle inputs.
  assert.notStrictEqual(deviceBox(root, 'studio').querySelector('.sources-device-scope'), null);
  assert.notStrictEqual(deviceBox(root, 'phone').querySelector('.sources-device-scope'), null);
  assert.strictEqual(root.querySelectorAll('input').length, 0);
});

test('each kind sent lately is listed with its own time, and only the latest upload can be refused', () => {
  const card = (row) => {
    const own = client('phone', {
      last_accepted_ingest_at: iso(NOW - 6 * MIN),
      source_delivery: { 'mobile-segment': at(NOW - 6 * MIN, row) },
    });
    return SolDeviceCard.sourceBadges(own).map((badge) => [badge.key, badge.lastMs, badge.needsAttention]);
  };
  const recently = { audio: null, location: iso(NOW - 40 * MIN), screen: iso(NOW - 7 * MIN) };
  assert.deepStrictEqual(card({ carried: ['screen'], carried_recently: recently, state: 'needs_attention' }), [
    // It was sent, and nothing says when.
    ['audio', null, false],
    ['screen', NOW - 6 * MIN, true],
    ['location', NOW - 40 * MIN, false],
  ]);
  // What the device itself sent decides, and without it the latest upload does.
  assert.deepStrictEqual(card({ carried: ['audio', 'screen'], carried_recently: { screen: null } }), [['screen', NOW - 6 * MIN, false]]);
  assert.deepStrictEqual(card({ carried: ['screen'], carried_recently: null }), [['screen', NOW - 6 * MIN, false]]);
  const root = render(ok([client('phone', {
    last_accepted_ingest_at: iso(NOW - 6 * MIN),
    source_delivery: { 'mobile-segment': at(NOW - 6 * MIN, { carried: ['screen'], carried_recently: recently }) },
  })]));
  assert.deepStrictEqual(deviceRowLabels(root, 'phone'), ['audio', 'screen', 'location']);
  assert.strictEqual(deviceBox(root, 'phone').querySelector('.sources-device-time'), null);
});

test('a named source newer than the own capture keeps its own time', () => {
  const root = render(ok([client('studio', {
    last_accepted_ingest_at: iso(NOW - 1 * MIN),
    source_delivery: {
      '': at(NOW - 20 * MIN, { carried: ['audio'] }),
      audio: at(NOW - 1 * MIN),
      share: at(NOW - 1 * MIN, { carried: ['screen'] }),
    },
  })]));
  assert.strictEqual(cell(root, 'audio', 'studio'), '1 minute ago');
  assert.strictEqual(rowLabels(root).indexOf('screen'), -1);
});

test('another device does not blank this device time', () => {
  const root = render(ok([
    client('studio', {
      last_accepted_ingest_at: iso(NOW - 119 * MIN),
      source_delivery: { 'mobile-segment': at(NOW - 119 * MIN) },
    }),
    client('phone', {
      last_accepted_ingest_at: iso(NOW - 90 * MIN),
      source_delivery: { browser: at(NOW - 90 * MIN) },
      reported: { platform: 'android', device_type: 'phone' },
    }),
  ]));
  assert.strictEqual(cell(root, 'browsers', 'studio'), undefined);
  assert.strictEqual(deviceBox(root, 'studio').querySelector('.sources-device-time').textContent, '1 hour ago');
  assert.strictEqual(count(root, 'nothing added yet'), 0);
  assert.strictEqual(deviceBox(root, 'studio').textContent.includes('desktop'), false);
});

test('the same words still show when the device time is newer', () => {
  const root = render(ok([client('studio', {
    last_accepted_ingest_at: iso(NOW - 90 * MIN),
    source_delivery: { audio: at(NOW - 119 * MIN) },
    reported: { platform: 'macos', device_type: 'desktop' },
  })]));
  assert.strictEqual(cell(root, 'audio', 'studio'), '1 hour ago');
  assert.strictEqual(deviceBox(root, 'studio').querySelector('.sources-device-time').textContent, '1 hour ago');
  assert.strictEqual(deviceBox(root, 'studio').textContent.includes('desktop'), false);
  assert.strictEqual(deviceBox(root, 'studio').querySelector('.sources-kind').textContent, 'mac');
});

test('an equal device time is not repeated', () => {
  const root = render(ok([client('studio', {
    last_accepted_ingest_at: iso(NOW - 5 * MIN),
    source_delivery: { audio: at(NOW - 5 * MIN) },
  })]));
  assert.strictEqual(cell(root, 'audio', 'studio'), '5 minutes ago');
  assert.strictEqual(deviceBox(root, 'studio').querySelector('.sources-device-time'), null);
  assert.strictEqual(count(deviceBox(root, 'studio'), '5 minutes ago'), 1);
});

test('a source time without a device time is not nothing added yet', () => {
  const root = render(ok([client('studio', {
    last_accepted_ingest_at: null,
    source_delivery: { audio: at(NOW - 5 * MIN) },
  })]));
  assert.strictEqual(cell(root, 'audio', 'studio'), '5 minutes ago');
  assert.strictEqual(count(root, 'nothing added yet'), 0);
});

test('a device that has added nothing says so once', () => {
  const root = render(ok([client('studio', {
    last_accepted_ingest_at: null,
    capture_state: 'no_capture',
    unassessed_reason: null,
    source_delivery: null,
  })]));
  assert.strictEqual(count(root, 'nothing added yet'), 1);
  assert.strictEqual(root.querySelector('table'), null);
});

test('a cell does not carry a rejection', () => {
  const root = render(ok([client('studio', {
    last_accepted_ingest_at: iso(NOW - 5 * MIN),
    source_delivery: {
      audio: at(NOW - 5 * MIN, {
        state: 'needs_attention',
        ingest_rejection: { reason_code: 'event_append_failed' },
      }),
    },
  })]));
  assert.strictEqual(cell(root, 'audio', 'studio'), '5 minutes ago');
  assert.strictEqual(root.textContent.includes('event_append_failed'), false);
  assert.strictEqual(root.textContent.includes('needs_attention'), false);
});

test('kind words come from platform and device type', () => {
  const cases = [
    [{ platform: 'ipados', device_type: 'tablet' }, 'ipad'],
    [{ platform: 'macos', device_type: 'desktop' }, 'mac'],
    [{ platform: 'linux', device_type: 'desktop' }, 'computer'],
    [{ platform: 'windows', device_type: null }, 'computer'],
    [{ platform: 'ios', device_type: 'phone' }, 'iphone'],
    [{ platform: 'android', device_type: 'phone' }, 'phone'],
    [{ platform: 'android', device_type: 'tablet' }, 'tablet'],
    [{ platform: 'android', device_type: null }, null],
    [{ platform: 'windows', device_type: 'phone' }, 'phone'],
    [{ platform: 'linux', device_type: 'tablet' }, 'tablet'],
    [{ platform: 'watchos', device_type: 'watch' }, 'watch'],
    [{ platform: 'ios', device_type: 'tablet' }, 'ipad'],
  ];
  cases.forEach(([reported, word]) => {
    const row = client('studio', { reported });
    assert.strictEqual(sources.kindWord(row), word, JSON.stringify(reported));
    const root = render(ok([row]));
    const kind = deviceBox(root, 'studio').querySelector('.sources-kind');
    if (word) assert.strictEqual(kind.textContent, word);
    else assert.strictEqual(kind, null);
    assert.strictEqual(root.textContent.includes('cert'), false);
  });
});

test('the heading uses the first non-empty label', () => {
  const root = render(ok([client('', {
    display_label: '   ',
    owner_label: '  kitchen  ',
    device_label: 'ignored',
    last_accepted_ingest_at: null,
  })]));
  assert.strictEqual(deviceBox(root, 'kitchen').querySelector('.sources-name').textContent, 'kitchen');
  assert.strictEqual(root.textContent.includes('ignored'), false);
});

test('device cards keep client order, never draw a table, and isolate disjoint sources per device', () => {
  const clients = [
    client('zeta', { last_accepted_ingest_at: iso(NOW - 5 * MIN), source_delivery: { audio: at(NOW - 5 * MIN) } }),
    client('alpha', { last_accepted_ingest_at: iso(NOW - 8 * MIN), source_delivery: { screen: at(NOW - 8 * MIN) } }),
  ];
  for (const layout of ['wide', 'cards']) {
    const root = render(ok(clients), layout);
    assert.strictEqual(root.querySelector('table'), null, layout);
    const cards = root.querySelectorAll('.sources-device');
    assert.ok(cards.every((node) => node.tagName === 'ARTICLE'), layout);
    assert.deepStrictEqual(cards.map((node) => node.getAttribute('data-device')), ['zeta', 'alpha']);
    assert.strictEqual(cell(root, 'audio', 'zeta'), '5 minutes ago');
    assert.strictEqual(cell(root, 'screen', 'zeta'), undefined);
    assert.strictEqual(cell(root, 'screen', 'alpha'), sources.relative(NOW - 8 * MIN, NOW, ZONE));
    assert.strictEqual(cell(root, 'audio', 'alpha'), undefined);
  }
});

test('empty, unreadable, and failed reads stay distinct', () => {
  const empty = render({ status: 200, body: { clients: [] } });
  assert.strictEqual(empty.textContent.includes(globalThis.JournalI18n.render('journal.window.sources.copy.empty.no.devices.are.paired.yet')), true);
  const pair = empty.querySelector('.sources-pair');
  assert.strictEqual(pair.textContent, globalThis.JournalI18n.render('journal.window.sources.copy.pair.pair.a.device'));
  assert.strictEqual(pair.getAttribute('href'), '/app/network/');
  assert.strictEqual(empty.textContent.includes(globalThis.JournalI18n.render('journal.window.sources.copy.error.this.didn.t.load')), false);

  [
    { status: 503, body: { reason_code: 'authorization_ledger_unreadable' } },
    { status: 200, body: { clients: null } },
    { status: 200, body: {} },
    { status: 200, body: { clients: [client('studio', { capture_state: 'unknown', unassessed_reason: 'activity_unreadable', last_accepted_ingest_at: null })] } },
    { status: 200, body: { clients: [client('studio', { capture_state: 'unknown', unassessed_reason: 'activity_malformed', last_accepted_ingest_at: null })] } },
  ].forEach((payload) => {
    const root = render(payload);
    assert.strictEqual(root.textContent.includes(globalThis.JournalI18n.render('journal.window.sources.copy.error.this.didn.t.load')), true, JSON.stringify(payload.body));
    assert.strictEqual(root.textContent.includes(globalThis.JournalI18n.render('journal.window.sources.copy.empty.no.devices.are.paired.yet')), false);
    assert.strictEqual(count(root, globalThis.JournalI18n.render('journal.window.sources.copy.nothing.nothing.added.yet')), 0);
  });
});

test('try again replaces the error with the device it gets back', async () => {
  const { doc, root } = documentFor();
  const calls = [];
  let clientAttempts = 0;
  const opts = {
    now: NOW,
    timeZone: ZONE,
    layout: 'wide',
    fetch: async (url, init) => {
      calls.push({ url, method: init && init.method });
      if (url === '/app/settings/api/plaud' || url === '/app/settings/api/granola') {
        return { status: 200, json: async () => ({ connected: false, syncing: false }) };
      }
      if (url === '/app/settings/api/garmin') {
        return { status: 200, json: async () => ({ available: true, connected: false, syncing: false }) };
      }
      if (url === '/app/settings/api/bluesky') {
        return { status: 200, json: async () => ({ accounts: [] }) };
      }
      if (url === '/app/sources/api/email') {
        return { status: 200, json: async () => ({ source: 'email', state: 'ready_to_set_up', phase: 'not_connected', connected: false, syncing: false }) };
      }
      if (url === '/app/sources/photos/api/state') {
        return { status: 404, json: async () => ({ reason_code: 'photos_library_disabled' }) };
      }
      if (url === '/app/sources/api/folders') {
        return { status: 200, json: async () => ({ folders: [] }) };
      }
      if (url === '/app/import/api/list?needs_review=1&per_page=100') {
        return { status: 200, json: async () => ({ imports: [], active_uploads: [] }) };
      }
      if (url === '/app/sources/api/catalog') {
        return { status: 200, json: async () => ({ version: 1, waiting: { repairs_count: 0, staged_reviews: [], active_uploads_count: 0 }, syncs: [], categories: [], importers: [], devices: [], devices_unavailable: false, device_sources: [] }) };
      }
      clientAttempts += 1;
      if (clientAttempts === 1) return { status: 503, json: async () => ({ reason_code: 'authorization_ledger_unreadable' }) };
      return { status: 200, json: async () => ok([client('studio', { last_accepted_ingest_at: iso(NOW - 5 * MIN) })]).body };
    },
  };
  await sources.load(doc, root, opts);
  assert.strictEqual(root.textContent.includes(globalThis.JournalI18n.render('journal.window.sources.copy.error.this.didn.t.load')), true);
  await root.querySelector('[data-retry]').click();
  assert.strictEqual(root.textContent.includes(globalThis.JournalI18n.render('journal.window.sources.copy.error.this.didn.t.load')), false);
  assert.strictEqual(deviceBox(root, 'studio').querySelector('.sources-device-time').textContent, '5 minutes ago');
  assert.deepStrictEqual(calls.map((call) => call.url), [
    '/app/network/api/clients',
    '/app/settings/api/plaud',
    '/app/settings/api/granola',
    '/app/settings/api/garmin',
    '/app/settings/api/bluesky',
    '/app/sources/api/email',
    '/app/sources/photos/api/state',
    '/app/sources/api/folders',
    '/app/import/api/list?needs_review=1&per_page=100',
    '/app/sources/api/catalog',
    '/app/network/api/clients',
  ]);
  assert.ok(calls.every((call) => call.method === 'GET'));
});

test('a paired device links to network and has no pairing controls', () => {
  const root = render(ok([client('studio', { last_accepted_ingest_at: iso(NOW - 5 * MIN) })]));
  const link = root.querySelector('.sources-manage');
  assert.strictEqual(link.textContent, globalThis.JournalI18n.render('journal.window.sources.copy.manage.manage.devices'));
  assert.strictEqual(link.getAttribute('href'), '/app/network/');
  assert.deepStrictEqual(controls(root), []);
  ['rename', 'forget', 'unpair', globalThis.JournalI18n.render('journal.window.sources.copy.pair.pair.a.device')].forEach((word) => {
    assert.strictEqual(root.textContent.includes(word), false, word);
  });
});

test('framed switcher links sources and imports across empty, paired, and error states', () => {
  const sourcesLabel = globalThis.JournalI18n.render('journal.window.sources.copy.title.sources');
  const importsLabel = globalThis.JournalI18n.render('journal.window.sources.switcher.tab.imports');
  const lede = globalThis.JournalI18n.render('journal.window.sources.switcher.lede');
  [ok([]), ok([client('studio', { last_accepted_ingest_at: iso(NOW - 5 * MIN) })]), { status: 503, body: {} }].forEach((payload) => {
    ['wide', 'cards'].forEach((layout) => {
      const root = render(payload, layout);
      const current = root.querySelectorAll('.sources-current');
      const imports = root.querySelectorAll('.sources-import');
      assert.strictEqual(current.length, 1, layout);
      assert.strictEqual(current[0].tagName, 'A');
      assert.strictEqual(current[0].getAttribute('href'), '/app/sources/');
      assert.strictEqual(current[0].getAttribute('aria-current'), 'page');
      assert.strictEqual(current[0].textContent, sourcesLabel);
      assert.strictEqual(imports.length, 1, layout);
      assert.strictEqual(imports[0].tagName, 'A');
      assert.strictEqual(imports[0].getAttribute('href'), '/app/import/');
      assert.strictEqual(imports[0].getAttribute('aria-current'), null);
      assert.strictEqual(imports[0].textContent, importsLabel);
      assert.strictEqual(root.querySelector('.intake-switcher-lede').textContent, lede);
    });
  });
  assert.strictEqual(render(ok([])).querySelector('.sources-manage'), null);
  assert.strictEqual(render({ status: 503, body: {} }).querySelector('.sources-manage'), null);
  assert.notStrictEqual(render(ok([client('studio', {})])).querySelector('.sources-manage'), null);
});

test('unified journal syncs band lists Photos, Email, Granola, Plaud, and Garmin with 1-hop /app/sources/<slug> links and zero /app/settings/#sync links', () => {
  const heading = globalThis.JournalI18n.render('journal.window.sources.syncs.heading');
  [
    ok([client('studio', { last_accepted_ingest_at: iso(NOW - 5 * MIN) })]),
    ok([]),
    { status: 503, body: {} },
  ].forEach((clientsPayload) => {
    const root = render({
      clients: clientsPayload,
      plaud: { status: 200, body: { connected: false, syncing: false } },
      granola: { status: 200, body: { connected: false, syncing: false } },
      garmin: { status: 200, body: { available: true, connected: false, syncing: false } },
    });
    const syncs = root.querySelector('.sources-syncs');
    assert.notStrictEqual(syncs, null);
    assert.strictEqual(syncs.querySelector('.sources-syncs-title').textContent, heading);
    assert.strictEqual(root.querySelectorAll('a').some((a) => String(a.getAttribute('href') || '').includes('#sync')), false, 'zero links to /app/settings/#sync');
    const rows = syncs.querySelectorAll('.sources-sync-row');
    assert.deepStrictEqual(rows.map((r) => r.getAttribute('data-sync')), ['photos', 'email', 'granola', 'plaud', 'garmin', 'bluesky']);
    assert.strictEqual(rows[0].querySelector('.sources-sync-action-photos').getAttribute('href'), '/app/sources/photos');
    assert.strictEqual(rows[1].querySelector('.sources-sync-action-email').getAttribute('href'), '/app/sources/email');
    assert.strictEqual(rows[2].querySelector('.sources-sync-action-granola').getAttribute('href'), '/app/sources/granola');
    assert.strictEqual(rows[3].querySelector('.sources-sync-action-plaud').getAttribute('href'), '/app/sources/plaud');
    assert.strictEqual(rows[4].querySelector('.sources-sync-action-garmin').getAttribute('href'), '/app/sources/garmin');
    assert.strictEqual(rows[5].querySelector('.sources-sync-action-bluesky').getAttribute('href'), '/app/sources/bluesky');
    rows.forEach((r) => {
      assert.strictEqual(r.querySelector('.ss-pill').getAttribute('data-state'), 'ready_to_set_up');
    });
  });
});

test('connected Plaud and Granola rows cover last_added, nothing added yet, syncing, paused, last_sync, and disconnected off state', () => {
  const root = render({
    clients: ok([client('studio', { last_accepted_ingest_at: iso(NOW - 5 * MIN) })]),
    plaud: {
      status: 200,
      body: {
        connected: true,
        enabled: false,
        syncing: false,
        recordings: 9,
        last_added: iso(NOW - 14 * MIN),
        last_sync: iso(NOW - 2 * MIN),
        attention: null,
        attention_code: null,
      },
    },
    granola: {
      status: 200,
      body: {
        connected: true,
        syncing: true,
        meetings: 0,
        last_added: null,
        last_sync: iso(NOW - 8 * MIN),
        attention: null,
        attention_code: null,
      },
    },
  });
  const granolaRow = root.querySelector('[data-sync="granola"]');
  const plaudRow = root.querySelector('[data-sync="plaud"]');
  assert.strictEqual(plaudRow.querySelector('.ss-pill').getAttribute('data-state'), 'paused');
  assert.ok(plaudRow.textContent.includes(globalThis.JournalI18n.render('journal.window.sources.syncs.last.added', [['when', '14 minutes ago']])));
  assert.ok(plaudRow.textContent.includes(globalThis.JournalI18n.render('journal.window.sources.syncs.state.paused')));
  assert.strictEqual(plaudRow.querySelector('.sources-sync-action-plaud').getAttribute('href'), '/app/sources/plaud');

  assert.strictEqual(granolaRow.querySelector('.ss-pill').getAttribute('data-state'), 'on');
  assert.ok(granolaRow.textContent.includes(globalThis.JournalI18n.render('journal.window.sources.copy.nothing.nothing.added.yet')));
  assert.ok(granolaRow.textContent.includes(globalThis.JournalI18n.render('journal.window.sources.syncs.state.syncing')));
  assert.strictEqual(granolaRow.querySelector('.sources-sync-action-granola').getAttribute('href'), '/app/sources/granola');

  // Disconnected with kept data renders `off` state + reconnect action.
  const disconnected = render({
    clients: ok([]),
    plaud: { status: 200, body: { connected: false, enabled: false, syncing: false, recordings: 4 } },
    granola: { status: 200, body: { connected: false, syncing: false, meetings: 2 } },
  });
  assert.strictEqual(disconnected.querySelector('[data-sync="plaud"]').querySelector('.ss-pill').getAttribute('data-state'), 'off');
  assert.strictEqual(disconnected.querySelector('[data-sync="granola"]').querySelector('.ss-pill').getAttribute('data-state'), 'off');
});

test('sync attention maps Granola attention_code via catalog, falls back on unknown, routes 1-hop to /app/sources/<slug>, and handles disconnected Plaud storage attention', () => {
  const mapped = render({
    clients: ok([]),
    plaud: {
      status: 200,
      body: {
        connected: true,
        enabled: true,
        syncing: false,
        last_added: null,
        last_sync: null,
        attention: 'server localized plaud message',
        attention_code: 'auth',
      },
    },
    granola: {
      status: 200,
      body: {
        connected: true,
        syncing: false,
        last_added: null,
        last_sync: null,
        attention: 'raw persisted english error',
        attention_code: 'invalid_key',
      },
    },
  });
  const plaudRow = mapped.querySelector('[data-sync="plaud"]');
  assert.strictEqual(plaudRow.querySelector('.ss-pill').getAttribute('data-state'), 'needs_attention');
  assert.ok(plaudRow.textContent.includes('server localized plaud message'));
  assert.strictEqual(plaudRow.querySelector('.sources-sync-action-plaud').getAttribute('href'), '/app/sources/plaud');

  const granolaRow = mapped.querySelector('[data-sync="granola"]');
  assert.strictEqual(granolaRow.querySelector('.ss-pill').getAttribute('data-state'), 'needs_attention');
  assert.ok(granolaRow.textContent.includes(globalThis.JournalI18n.render('journal.window.settings.granola.response.invalidkey')));
  assert.strictEqual(granolaRow.querySelector('.sources-sync-action-granola').getAttribute('href'), '/app/sources/granola');

  // Disconnected Plaud with attention_code (e.g. storage) still surfaces needs_attention in both syncs and waiting strip.
  const plaudDisconnectedAttn = render({
    clients: ok([]),
    plaud: {
      status: 200,
      body: {
        connected: false,
        enabled: false,
        syncing: false,
        recordings: 2,
        attention: 'disk full',
        attention_code: 'storage',
      },
    },
  });
  assert.strictEqual(plaudDisconnectedAttn.querySelector('[data-sync="plaud"]').querySelector('.ss-pill').getAttribute('data-state'), 'needs_attention');
  assert.notStrictEqual(plaudDisconnectedAttn.querySelector('.sources-waiting').querySelector('[data-waiting-kind="repair"]'), null);

  const fallback = render({
    clients: ok([]),
    plaud: { status: 200, body: { connected: false, syncing: false } },
    granola: {
      status: 200,
      body: {
        connected: true,
        syncing: false,
        last_added: null,
        last_sync: null,
        attention: 'legacy granola fault text',
        attention_code: 'unknown',
      },
    },
  });
  assert.ok(fallback.querySelector('[data-sync="granola"]').textContent.includes('legacy granola fault text'));
});

test('sync endpoint failure isolates per tool, routes to /app/sources/<slug>, and retry refetches clients plus failed syncs only', async () => {
  const { doc, root } = documentFor();
  const calls = [];
  let clientAttempts = 0;
  let granolaAttempts = 0;
  const opts = {
    now: NOW,
    timeZone: ZONE,
    layout: 'wide',
    fetch: async (url, init) => {
      calls.push({ url, method: init && init.method });
      if (url === '/app/network/api/clients') {
        clientAttempts += 1;
        if (clientAttempts === 1) return { status: 503, json: async () => ({}) };
        return { status: 200, json: async () => ({ clients: [client('studio', { last_accepted_ingest_at: iso(NOW - 4 * MIN) })] }) };
      }
      if (url === '/app/settings/api/plaud') {
        return { status: 200, json: async () => ({ connected: false, enabled: false, syncing: false }) };
      }
      if (url === '/app/settings/api/garmin') {
        return { status: 200, json: async () => ({ available: true, connected: false, syncing: false }) };
      }
      if (url === '/app/settings/api/bluesky') {
        return { status: 200, json: async () => ({ accounts: [] }) };
      }
      if (url === '/app/sources/api/email') {
        return { status: 200, json: async () => ({ source: 'email', state: 'ready_to_set_up', phase: 'not_connected', connected: false, syncing: false }) };
      }
      if (url === '/app/sources/photos/api/state') {
        return { status: 404, json: async () => ({ reason_code: 'photos_library_disabled' }) };
      }
      if (url === '/app/sources/api/folders') {
        return { status: 200, json: async () => ({ folders: [] }) };
      }
      if (url === '/app/import/api/list?needs_review=1&per_page=100') {
        return { status: 200, json: async () => ({ imports: [], active_uploads: [] }) };
      }
      if (url === '/app/sources/api/catalog') {
        return { status: 200, json: async () => ({ version: 1, waiting: { repairs_count: 0, staged_reviews: [], active_uploads_count: 0 }, syncs: [], categories: [], importers: [], devices: [], devices_unavailable: false, device_sources: [] }) };
      }
      granolaAttempts += 1;
      if (granolaAttempts === 1) return { status: 400, json: async () => ({ error: 'storage', code: 'storage' }) };
      return {
        status: 200,
        json: async () => ({ connected: true, syncing: false, last_added: iso(NOW - 10 * MIN), last_sync: iso(NOW - 1 * MIN), attention: null, attention_code: null }),
      };
    },
  };
  await sources.load(doc, root, opts);
  assert.notStrictEqual(root.querySelector('[data-retry]'), null);
  const unavailableRow = root.querySelector('[data-sync="granola"]');
  const unavailableLink = unavailableRow.querySelector('.sources-sync-unavailable-granola');
  assert.notStrictEqual(unavailableLink, null);
  assert.strictEqual(unavailableLink.getAttribute('href'), '/app/sources/granola');
  assert.ok(unavailableRow.textContent.includes(globalThis.JournalI18n.render('journal.window.sources.syncs.unavailable')));

  // Clicking retry refetches clients + failed Granola, skipping healthy Plaud/Garmin/Email/Imports/Catalog.
  await root.querySelector('[data-retry]').click();
  assert.strictEqual(root.querySelector('[data-retry]'), null);
  assert.strictEqual(deviceBox(root, 'studio').querySelector('.sources-device-time').textContent, '4 minutes ago');
  assert.strictEqual(root.querySelector('.sources-sync-unavailable-granola'), null);
  const connectedRow = root.querySelector('[data-sync="granola"]');
  assert.ok(connectedRow.textContent.includes(globalThis.JournalI18n.render('journal.window.sources.syncs.last.added', [['when', '10 minutes ago']])));
  assert.deepStrictEqual(calls.map((c) => c.url), [
    '/app/network/api/clients',
    '/app/settings/api/plaud',
    '/app/settings/api/granola',
    '/app/settings/api/garmin',
    '/app/settings/api/bluesky',
    '/app/sources/api/email',
    '/app/sources/photos/api/state',
    '/app/sources/api/folders',
    '/app/import/api/list?needs_review=1&per_page=100',
    '/app/sources/api/catalog',
    '/app/network/api/clients',
    '/app/settings/api/granola',
  ]);
});

test('Garmin sync row renders on desktop, links to /app/sources/garmin, isolates failures, and hides cleanly when unavailable on mobile', () => {
  // Desktop unconfigured shows Garmin row linking to /app/sources/garmin.
  const desktopEmpty = render({
    clients: ok([]),
    plaud: { status: 200, body: { connected: false, syncing: false } },
    granola: { status: 200, body: { connected: false, syncing: false } },
    garmin: { status: 200, body: { available: true, connected: false, syncing: false } },
  });
  const desktopGarmin = desktopEmpty.querySelector('[data-sync="garmin"]');
  assert.notStrictEqual(desktopGarmin, null);
  assert.strictEqual(desktopGarmin.querySelector('.sources-sync-action-garmin').getAttribute('href'), '/app/sources/garmin');

  // Embedded mobile (available: false) omits Garmin cleanly from both syncs and waiting strip.
  const mobileHidden = render({
    clients: ok([]),
    plaud: { status: 200, body: { connected: false, syncing: false } },
    granola: { status: 200, body: { connected: false, syncing: false } },
    garmin: { status: 200, body: { available: false, connected: false, syncing: false, key_expiring_soon: true } },
  });
  assert.strictEqual(mobileHidden.querySelector('[data-sync="garmin"]'), null);
  assert.strictEqual(mobileHidden.querySelector('.sources-waiting'), null);

  // Connected Garmin row with key_expiring_soon surfaces needs_attention and links to /app/sources/garmin.
  const connected = render({
    clients: ok([]),
    plaud: { status: 200, body: { connected: false, syncing: false } },
    granola: { status: 200, body: { connected: false, syncing: false } },
    garmin: {
      status: 200,
      body: {
        available: true,
        connected: true,
        syncing: false,
        last_added: iso(NOW - 12 * MIN),
        last_sync: iso(NOW - 2 * MIN),
        attention: null,
        attention_code: null,
        key_expiring_soon: true,
      },
    },
  });
  const row = connected.querySelector('[data-sync="garmin"]');
  assert.notStrictEqual(row, null);
  assert.strictEqual(row.querySelector('.ss-pill').getAttribute('data-state'), 'needs_attention');
  assert.ok(row.textContent.includes(globalThis.JournalI18n.render('journal.window.sources.syncs.garmin.expiring')));
  assert.strictEqual(row.querySelector('.sources-sync-action-garmin').getAttribute('href'), '/app/sources/garmin');

  // Endpoint error isolates to Garmin row only.
  const failedGarmin = render({
    clients: ok([]),
    plaud: { status: 200, body: { connected: true, enabled: true, syncing: false, last_added: iso(NOW - 5 * MIN), last_sync: iso(NOW - 1 * MIN) } },
    granola: { status: 200, body: { connected: false, syncing: false } },
    garmin: { status: 503, body: null },
  });
  assert.notStrictEqual(failedGarmin.querySelector('.sources-sync-unavailable-garmin'), null);
  assert.strictEqual(failedGarmin.querySelector('[data-sync="garmin"]').querySelector('.sources-sync-action-garmin').getAttribute('href'), '/app/sources/garmin');
});

test('waiting on you strip collapses when calm, pins repairs + staged reviews + active uploads, and degrades honestly on imports read failure', () => {
  // 1. Calm -> zero DOM for .sources-waiting.
  const calm = render({
    clients: ok([client('studio', { last_accepted_ingest_at: iso(NOW - 5 * MIN) })]),
    plaud: { status: 200, body: { connected: false, syncing: false } },
    granola: { status: 200, body: { connected: false, syncing: false } },
    garmin: { status: 200, body: { available: true, connected: false, syncing: false } },
    imports: { status: 200, body: { imports: [], active_uploads: [] } },
  });
  assert.strictEqual(calm.querySelector('.sources-waiting'), null);

  // 2. Repairs + staged review + active uploads (sending, paused, checking, total_bytes: 0).
  const active = render({
    clients: ok([]),
    email: { status: 200, body: { source: 'email', state: 'needs_attention', phase: 'needs_attention', attention_reason: 'password_rejected', connected: true } },
    granola: { status: 200, body: { connected: true, syncing: false, attention_code: 'key', attention: 'expired' } },
    plaud: { status: 200, body: { connected: true, syncing: false, attention_code: 'auth', attention: 'sign in again' } },
    garmin: { status: 200, body: { available: true, connected: true, syncing: false, key_expiring_soon: true } },
    imports: {
      status: 200,
      body: {
        imports: [
          { timestamp: '2026-12-01T10-00-00', source: 'dayone', source_label: 'Day One', filename: 'journal.zip', needs_review: true },
          { timestamp: '2026-11-30T09-00-00', source: 'daylio', needs_review: false },
        ],
        active_uploads: [
          { upload_id: 'u1', status: 'open', phase: 'sending', filename: 'takeout.zip', total_bytes: 2000, next_offset: 1000, device_noun: 'mac' },
          { upload_id: 'u2', status: 'open', phase: 'paused', filename: 'photos.zip', total_bytes: 0, next_offset: 0, device_noun: 'iphone' },
          { upload_id: 'u3', status: 'open', phase: 'checking', filename: 'notes.zip', total_bytes: 1000, next_offset: 1000 },
          { upload_id: 'u4', status: 'open', phase: 'sending', filename: 'web.zip', total_bytes: 1000, next_offset: 400, device_noun: 'browser', imported_via: 'web_dashboard' },
        ],
      },
    },
  });
  const strip = active.querySelector('.sources-waiting');
  assert.notStrictEqual(strip, null);
  assert.strictEqual(
    strip.querySelector('.sources-waiting-title').textContent,
    globalThis.JournalI18n.render('journal.window.sources.waiting.heading'),
  );
  // Placed before devices band (at the top of the page after switcher).
  const children = active.children;
  const waitingIdx = children.indexOf(strip);
  const devicesIdx = children.findIndex((c) => c.className.includes('sources-devices-band'));
  assert.ok(waitingIdx >= 0 && waitingIdx < devicesIdx, 'waiting strip appears above devices band');

  const repairs = strip.querySelectorAll('[data-waiting-kind="repair"]');
  assert.strictEqual(repairs.length, 4, 'email, granola, plaud, garmin repairs');
  assert.deepStrictEqual(
    repairs.map((r) => r.querySelector('.sources-waiting-action').getAttribute('href')),
    ['/app/sources/email', '/app/sources/granola', '/app/sources/plaud', '/app/sources/garmin'],
  );

  const staged = strip.querySelectorAll('[data-waiting-kind="staged"]');
  assert.strictEqual(staged.length, 1, 'only needs_review=true staged import appears');
  assert.strictEqual(staged[0].querySelector('.sources-waiting-action').getAttribute('href'), '/app/import/2026-12-01T10-00-00');

  const uploads = strip.querySelectorAll('[data-waiting-kind="upload"]');
  assert.strictEqual(uploads.length, 4, 'device sending, paused, checking, and browser sending uploads');
  uploads.forEach((u) => {
    assert.strictEqual(u.querySelector('.sources-waiting-action').getAttribute('href'), '/app/import/');
    assert.strictEqual(u.textContent.includes('NaN'), false, 'never renders NaN');
    assert.strictEqual(u.textContent.includes('Infinity'), false, 'never renders Infinity');
  });
  const leaveText = globalThis.JournalI18n.render('journal.window.sources.waiting.upload.leave');
  const fromBrowserText = globalThis.JournalI18n.render('journal.window.sources.waiting.upload.from.browser');
  assert.strictEqual(uploads[0].textContent.includes(leaveText), true, 'paired-device sending shows leave note');
  assert.strictEqual(uploads[1].textContent.includes(leaveText), false, 'paused omits leave note');
  assert.strictEqual(uploads[2].textContent.includes(leaveText), true, 'checking shows leave note');
  assert.strictEqual(uploads[3].textContent.includes(fromBrowserText), true, 'browser upload uses browser label');
  assert.strictEqual(uploads[3].textContent.includes(leaveText), false, 'browser sending omits leave-page claim');

  // 2b. Only an active sending upload uses the in-progress heading instead of "waiting on you".
  const sendingOnly = render({
    clients: ok([]),
    imports: {
      status: 200,
      body: {
        imports: [],
        active_uploads: [{ upload_id: 'u1', status: 'open', phase: 'sending', filename: 'takeout.zip', total_bytes: 2000, next_offset: 500, device_noun: 'mac' }],
      },
    },
  });
  assert.strictEqual(
    sendingOnly.querySelector('.sources-waiting-title').textContent,
    globalThis.JournalI18n.render('journal.window.sources.waiting.heading.active'),
  );
  assert.strictEqual(sendingOnly.querySelector('.sources-waiting-lede'), null);

  // 3. Degraded state when /app/import/api/list fails: never silently collapses!
  const degraded = render({
    clients: ok([]),
    imports: { status: 503, body: null },
  });
  assert.notStrictEqual(degraded.querySelector('.sources-waiting'), null);
  assert.strictEqual(
    degraded.querySelector('.sources-waiting-title').textContent,
    globalThis.JournalI18n.render('journal.window.sources.waiting.heading.check'),
  );
  assert.notStrictEqual(degraded.querySelector('.sources-waiting-degraded'), null);
  assert.notStrictEqual(degraded.querySelector('[data-retry-waiting]'), null);
});

test('email selective-sync row covers all 8 states, inline left-out counts-only fold, and isolated API failure', () => {
  // 1. ready_to_set_up
  const ready = render({
    clients: ok([]),
    email: { status: 200, body: { source: 'email', state: 'ready_to_set_up', phase: 'not_connected', connected: false, syncing: false } },
  });
  const readyRow = ready.querySelector('[data-sync="email"]');
  assert.strictEqual(readyRow.querySelector('.ss-pill').textContent, 'ready to set up');
  assert.ok(readyRow.textContent.includes('connect a mailbox to bring in messages you sent.'));
  assert.strictEqual(readyRow.querySelector('.sources-sync-action-email').getAttribute('href'), '/app/sources/email');

  // 2. scanning
  const scanning = render({
    clients: ok([]),
    email: {
      status: 200,
      body: {
        source: 'email', state: 'setting_up', phase: 'scanning', account: 'maya.chen@gmail.com',
        connected: true, syncing: true,
        scan: { complete: false, paused: false, checked: 142800, total: 287063, bodies_read: 0 },
      },
    },
  });
  const scanRow = scanning.querySelector('[data-sync="email"]');
  assert.strictEqual(scanRow.querySelector('.ss-pill').textContent, 'setting up');
  assert.ok(scanRow.textContent.includes('142,800 of 287,063 messages. no message bodies read yet.'));
  assert.strictEqual(scanRow.querySelector('.sources-sync-action-email').textContent, 'open email');

  // 3. awaiting_choice
  const awaiting = render({
    clients: ok([]),
    email: {
      status: 200,
      body: {
        source: 'email', state: 'setting_up', phase: 'awaiting_choice', account: 'maya.chen@gmail.com',
        connected: true, syncing: false, scan: { complete: true, eligible_sent: 16410 },
      },
    },
  });
  const awaitRow = awaiting.querySelector('[data-sync="email"]');
  assert.ok(awaitRow.textContent.includes('scan done. 16,410 sent messages ready to choose.'));
  assert.strictEqual(awaitRow.querySelector('.sources-sync-action-email').textContent, 'choose what comes in');

  // 4. fetching (with status link)
  const fetching = render({
    clients: ok([]),
    email: {
      status: 200,
      body: {
        source: 'email', state: 'on', phase: 'fetching', account: 'maya.chen@gmail.com',
        connected: true, syncing: true, sync: { active: true, done: 612, total: 1740 },
      },
    },
  });
  const fetchRow = fetching.querySelector('[data-sync="email"]');
  assert.strictEqual(fetchRow.querySelector('.ss-pill').textContent, 'on');
  assert.ok(fetchRow.textContent.includes('bringing in 612 of 1,740 messages'));
  assert.strictEqual(fetchRow.querySelector('.ss-inline-link').getAttribute('href'), '/app/health/');

  // 5. steady on with inline left-out counts-only fold
  const steady = render({
    clients: ok([]),
    email: {
      status: 200,
      body: {
        source: 'email', state: 'on', phase: 'steady', account: 'maya.chen@gmail.com',
        connected: true, syncing: false,
        sync: { active: false, done: 1740, total: 1740, last_added_at: iso(NOW - 14 * MIN), last_checked_at: iso(NOW - 6 * MIN) },
        accounting: {
          sent_total: 16443, in_journal: 1740, removed_by_owner: 0, outside_choice: 14670,
          left_out: { total: 33, calendar_responses: 24, automatic_replies: 5, drafts: 3, delivery_reports: 1 },
        },
      },
    },
  });
  const steadyRow = steady.querySelector('[data-sync="email"]');
  assert.ok(steadyRow.textContent.includes('1,740 in your journal · last added 14 minutes ago · last checked 6 minutes ago'));
  const fold = steadyRow.querySelector('details');
  assert.notStrictEqual(fold, null);
  assert.strictEqual(fold.querySelector('summary').textContent, '33 left out');
  assert.ok(fold.textContent.includes('calendar responses'));
  assert.ok(fold.textContent.includes('no message content is kept for mail left out.'));
  assert.strictEqual(steadyRow.querySelector('.sources-sync-action-email').textContent, 'manage email');

  // 6 & 7. needs_attention split: password_rejected vs all_mail_hidden
  const pwAttn = render({
    clients: ok([]),
    email: {
      status: 200,
      body: { source: 'email', state: 'needs_attention', phase: 'needs_attention', account: 'maya.chen@gmail.com', attention_reason: 'password_rejected', connected: true, syncing: false },
    },
  });
  assert.ok(pwAttn.querySelector('[data-sync="email"]').textContent.includes('Gmail stopped accepting this app password. nothing new is coming in.'));
  assert.strictEqual(pwAttn.querySelector('.sources-sync-action-email').textContent, 'fix in email');

  const imapAttn = render({
    clients: ok([]),
    email: {
      status: 200,
      body: { source: 'email', state: 'needs_attention', phase: 'needs_attention', account: 'maya.chen@gmail.com', attention_reason: 'all_mail_hidden', connected: true, syncing: false },
    },
  });
  assert.ok(imapAttn.querySelector('[data-sync="email"]').textContent.includes("Gmail isn't letting your journal read All Mail over IMAP. nothing new is coming in."));

  // Generic IMAP provider needs_attention rows never mention Gmail and split password vs non-password reasons
  const imapPwAttn = render({
    clients: ok([]),
    email: {
      status: 200,
      body: { source: 'email', provider: 'imap', state: 'needs_attention', phase: 'needs_attention', account: 'maya@example.org', attention_reason: 'password_rejected', connected: true, syncing: false },
    },
  });
  assert.ok(imapPwAttn.querySelector('[data-sync="email"]').textContent.includes('your mail server stopped accepting this password. nothing new is coming in.'));
  assert.strictEqual(imapPwAttn.querySelector('[data-sync="email"]').textContent.includes('Gmail'), false);

  const imapCertAttn = render({
    clients: ok([]),
    email: {
      status: 200,
      body: { source: 'email', provider: 'imap', state: 'needs_attention', phase: 'needs_attention', account: 'maya@example.org', attention_reason: 'tls_untrusted_cert', connected: true, syncing: false },
    },
  });
  assert.ok(imapCertAttn.querySelector('[data-sync="email"]').textContent.includes('email needs attention before syncing can resume. nothing new is coming in.'));
  assert.strictEqual(imapCertAttn.querySelector('[data-sync="email"]').textContent.includes('password'), false);

  // 8. disconnected (off) & isolated API failure
  const off = render({
    clients: ok([]),
    email: {
      status: 200,
      body: { source: 'email', state: 'off', phase: 'disconnected', account: 'maya.chen@gmail.com', connected: false, syncing: false, accounting: { in_journal: 1740 } },
    },
  });
  const offRow = off.querySelector('[data-sync="email"]');
  assert.strictEqual(offRow.querySelector('.ss-pill').textContent, 'off');
  assert.ok(offRow.textContent.includes('disconnected. 1,740 messages already in your journal stay.'));
  assert.strictEqual(offRow.querySelector('.sources-sync-action-email').textContent, 'reconnect email');

  const broken = render({
    clients: ok([]),
    email: { status: 503, body: null },
  });
  assert.notStrictEqual(broken.querySelector('.sources-sync-unavailable-email'), null);
});

test('photos sync row stays visible across empty, folder/import, legacy, disabled, error, and configured states', async () => {
  const realI18n = globalThis.JournalI18n;
  const spyRender = (payload) => {
    const calls = [];
    globalThis.JournalI18n = {
      cardinalQuantity: (n) => realI18n.cardinalQuantity(n),
      list: (items) => realI18n.list(items),
      render: (key, args) => {
        calls.push([key, args || []]);
        return realI18n.render(key, args);
      },
    };
    try {
      return { root: render(payload), calls };
    } finally {
      globalThis.JournalI18n = realI18n;
    }
  };

  // 1. Empty journal: single ready_to_set_up row using neutral row.ready (no device kind fabricated).
  const emptySpy = spyRender({
    clients: ok([]),
    photos: { status: 200, body: { source: 'photos', state: 'ready_to_set_up', substate: 'never_set_up', capable_device_kinds: [], devices: [], scan: {}, ranges: {}, left_out: { total: 0, reasons: {} }, progress: {} } },
  });
  assert.strictEqual(emptySpy.root.querySelectorAll('[data-sync="photos"]').length, 1);
  const readyRow = emptySpy.root.querySelector('[data-sync="photos"]');
  assert.strictEqual(readyRow.querySelector('.ss-pill').getAttribute('data-state'), 'ready_to_set_up');
  assert.strictEqual(readyRow.querySelector('.sources-sync-action-photos').getAttribute('href'), '/app/sources/photos');
  assert.strictEqual(emptySpy.calls.some(([k]) => k === 'journal.window.sources.photos.row.ready'), true);
  assert.strictEqual(emptySpy.calls.some(([k]) => k === 'journal.window.sources.photos.row.ready.device'), false);

  // 2. Non-Apple folder alongside Photos row: both render cleanly with zero duplicate Photos rows.
  const folderAndPhotos = render({
    clients: ok([]),
    folders: {
      status: 200,
      body: {
        folders: [{ id: 'f-photos', name: 'Pictures', state: 'on', kinds: ['photos'], items_count: 5, segments_count: 2 }],
      },
    },
    photos: { status: 200, body: { source: 'photos', state: 'ready_to_set_up', substate: 'never_set_up', capable_device_kinds: [], devices: [], scan: {}, ranges: {}, left_out: { total: 0, reasons: {} }, progress: {} } },
  });
  assert.strictEqual(folderAndPhotos.querySelectorAll('[data-sync="photos"]').length, 1);
  assert.notStrictEqual(folderAndPhotos.querySelector('.sources-folders'), null);

  // 3. Paired legacy iPhone (never checked in as photos-capable) -> neutral row.ready, never row.ready.device.
  const oldIphoneClient = {
    display_label: 'Old Phone',
    reported: { platform: 'ios', device_type: 'phone' },
    sources: [],
  };
  const legacySpy = spyRender({
    clients: ok([oldIphoneClient]),
    photos: { status: 200, body: { source: 'photos', state: 'ready_to_set_up', substate: 'never_set_up', capable_device_kinds: [], devices: [], scan: {}, ranges: {}, left_out: { total: 0, reasons: {} }, progress: {} } },
  });
  assert.strictEqual(legacySpy.calls.some(([k]) => k === 'journal.window.sources.photos.row.ready'), true);
  assert.strictEqual(legacySpy.calls.some(([k]) => k === 'journal.window.sources.photos.row.ready.device'), false);

  // 4. Single capable iPad alongside legacy iPhone -> row.ready.device with kind=ipad (not iphone).
  const capableIpadSpy = spyRender({
    clients: ok([oldIphoneClient]),
    photos: {
      status: 200,
      body: {
        source: 'photos',
        state: 'ready_to_set_up',
        substate: 'never_set_up',
        capable_device_kinds: ['ipad'],
        devices: [],
        scan: {},
        ranges: {},
        left_out: { total: 0, reasons: {} },
        progress: {},
      },
    },
  });
  assert.strictEqual(capableIpadSpy.calls.some(([k]) => k === 'journal.window.sources.photos.row.ready.device'), true);
  assert.strictEqual(
    capableIpadSpy.calls.some(([k, a]) => k === 'journal.window.sources.devices.kind.label' && a.some(([ak, av]) => ak === 'kind' && av === 'ipad')),
    true
  );
  assert.strictEqual(
    capableIpadSpy.calls.some(([k, a]) => k === 'journal.window.sources.photos.row.ready.device' && a.some(([, av]) => av === realI18n.render('journal.window.sources.devices.kind.label', [['kind', 'iphone']]))),
    false
  );

  // 5. Multiple capable kinds (iphone + ipad) -> neutral row.ready (not row.ready.device).
  const multiCapableSpy = spyRender({
    clients: ok([oldIphoneClient]),
    photos: {
      status: 200,
      body: {
        source: 'photos',
        state: 'ready_to_set_up',
        substate: 'never_set_up',
        capable_device_kinds: ['iphone', 'ipad'],
        devices: [],
        scan: {},
        ranges: {},
        left_out: { total: 0, reasons: {} },
        progress: {},
      },
    },
  });
  assert.strictEqual(multiCapableSpy.calls.some(([k]) => k === 'journal.window.sources.photos.row.ready'), true);
  assert.strictEqual(multiCapableSpy.calls.some(([k]) => k === 'journal.window.sources.photos.row.ready.device'), false);

  // 5b. Single capable Mac -> row.ready.device with kind=mac; Mac + iPhone -> neutral row.ready;
  //     per-device Mac access_off beside healthy iPhone -> row.attention.access.mac (no "limited").
  const capableMacSpy = spyRender({
    clients: ok([]),
    photos: {
      status: 200,
      body: {
        source: 'photos',
        state: 'ready_to_set_up',
        substate: 'never_set_up',
        capable_device_kinds: ['mac'],
        devices: [],
        scan: {},
        ranges: {},
        left_out: { total: 0, reasons: {} },
        progress: {},
      },
    },
  });
  assert.strictEqual(capableMacSpy.calls.some(([k]) => k === 'journal.window.sources.photos.row.ready.device'), true);
  assert.strictEqual(
    capableMacSpy.calls.some(([k, a]) => k === 'journal.window.sources.devices.kind.label' && a.some(([ak, av]) => ak === 'kind' && av === 'mac')),
    true
  );
  const macAndPhoneSpy = spyRender({
    clients: ok([]),
    photos: {
      status: 200,
      body: {
        source: 'photos',
        state: 'ready_to_set_up',
        substate: 'never_set_up',
        capable_device_kinds: ['iphone', 'mac'],
        devices: [],
        scan: {},
        ranges: {},
        left_out: { total: 0, reasons: {} },
        progress: {},
      },
    },
  });
  assert.strictEqual(macAndPhoneSpy.calls.some(([k]) => k === 'journal.window.sources.photos.row.ready'), true);
  assert.strictEqual(macAndPhoneSpy.calls.some(([k]) => k === 'journal.window.sources.photos.row.ready.device'), false);

  const macAttnRow = render({
    clients: ok([]),
    photos: {
      status: 200,
      body: {
        source: 'photos',
        state: 'needs_attention',
        substate: 'access_off',
        attention_reason: 'access_off',
        capable_device_kinds: ['iphone', 'mac'],
        devices: [
          { cid: 'p1', name: 'My Phone', kind: 'iphone', connected: true, access_state: 'authorized', attention_reason: null },
          { cid: 'm1', name: 'Studio Mac', kind: 'mac', connected: true, access_state: 'denied', attention_reason: 'access_off' },
        ],
        scan: {},
        ranges: {},
        left_out: { total: 0, reasons: {} },
        progress: {},
      },
    },
  }).querySelector('[data-sync="photos"]');
  assert.strictEqual(
    macAttnRow.querySelector('.sources-sync-status').textContent,
    realI18n.render('journal.window.sources.photos.row.attention.access.mac', [['device', 'Studio Mac']])
  );
  assert.strictEqual(macAttnRow.querySelector('.sources-sync-status').textContent.includes('limited'), false);

  const bothAttnRow = render({
    clients: ok([]),
    photos: {
      status: 200,
      body: {
        source: 'photos',
        state: 'needs_attention',
        substate: 'access_off',
        attention_reason: 'access_off',
        capable_device_kinds: ['iphone', 'mac'],
        devices: [
          { cid: 'p1', name: 'My Phone', kind: 'iphone', connected: true, access_state: 'denied', attention_reason: 'access_off' },
          { cid: 'm1', name: 'Studio Mac', kind: 'mac', connected: true, access_state: 'denied', attention_reason: 'access_off' },
        ],
        scan: {},
        ranges: {},
        left_out: { total: 0, reasons: {} },
        progress: {},
      },
    },
  }).querySelector('[data-sync="photos"]');
  assert.strictEqual(
    bothAttnRow.querySelector('.sources-sync-status').textContent,
    realI18n.render('journal.window.sources.photos.row.attention.access.nodevice')
  );

  // 6. Explicit photos_library_disabled (404 + reason_code) renders off row (not hidden, not unavailable).
  const disabled = render({
    clients: ok([]),
    photos: { status: 404, body: { reason_code: 'photos_library_disabled', error: 'Not Found', detail: '' } },
  });
  const disabledRow = disabled.querySelector('[data-sync="photos"]');
  assert.notStrictEqual(disabledRow, null);
  assert.strictEqual(disabledRow.querySelector('.ss-pill').getAttribute('data-state'), 'off');
  assert.strictEqual(disabledRow.querySelector('.sources-sync-unavailable-photos'), null);
  assert.strictEqual(
    disabledRow.querySelector('.sources-sync-status').textContent,
    realI18n.render('journal.window.sources.photos.unavailable.lede')
  );
  assert.strictEqual(disabledRow.querySelector('.sources-sync-action-photos').getAttribute('href'), '/app/sources/photos');

  // 7. Backend failures (503, generic 404 without photos_library_disabled, 404 null) render unavailable.
  for (const failedPhotos of [
    { status: 503, body: null },
    { status: 404, body: { reason_code: 'not_found' } },
    { status: 404, body: null },
  ]) {
    const broken = render({ clients: ok([]), photos: failedPhotos });
    const brokenRow = broken.querySelector('[data-sync="photos"]');
    assert.notStrictEqual(brokenRow, null);
    assert.strictEqual(brokenRow.querySelector('.ss-pill').getAttribute('data-state'), 'unavailable');
    assert.notStrictEqual(brokenRow.querySelector('.sources-sync-unavailable-photos'), null);
    assert.strictEqual(
      brokenRow.querySelector('.sources-sync-status').textContent,
      realI18n.render('journal.window.sources.syncs.unavailable')
    );
  }

  // 8. Generic 404 IS retried by sources.load and recovers to 200, while photos_library_disabled is NOT retried.
  {
    const { doc, root } = documentFor();
    let clientAttempts = 0;
    let photosAttempts = 0;
    const opts = {
      now: NOW,
      timeZone: ZONE,
      layout: 'wide',
      fetch: async (url) => {
        if (url === '/app/network/api/clients') {
          clientAttempts += 1;
          return clientAttempts === 1
            ? { status: 503, json: async () => ({ reason_code: 'unavailable' }) }
            : { status: 200, json: async () => ({ clients: [] }) };
        }
        if (url === '/app/sources/photos/api/state') {
          photosAttempts += 1;
          return photosAttempts === 1
            ? { status: 404, json: async () => ({ reason_code: 'not_found' }) }
            : { status: 200, json: async () => ({ source: 'photos', state: 'ready_to_set_up', substate: 'never_set_up', capable_device_kinds: [], devices: [], scan: {}, ranges: {}, left_out: { total: 0, reasons: {} }, progress: {} }) };
        }
        if (url === '/app/sources/api/email') return { status: 200, json: async () => ({ source: 'email', state: 'ready_to_set_up', phase: 'not_connected', connected: false, syncing: false }) };
        if (url === '/app/settings/api/garmin') return { status: 200, json: async () => ({ available: false, connected: false, syncing: false }) };
        if (url === '/app/settings/api/bluesky') return { status: 200, json: async () => ({ accounts: [] }) };
        if (url === '/app/sources/api/folders') return { status: 200, json: async () => ({ folders: [] }) };
        if (url.startsWith('/app/import/api/list')) return { status: 200, json: async () => ({ imports: [], active_uploads: [] }) };
        if (url === '/app/sources/api/catalog') return { status: 200, json: async () => ({ version: 1, waiting: { repairs_count: 0, staged_reviews: [], active_uploads_count: 0 }, syncs: [], categories: [], importers: [], devices: [], devices_unavailable: false, device_sources: [] }) };
        return { status: 200, json: async () => ({ connected: false, syncing: false }) };
      },
    };
    await sources.load(doc, root, opts);
    assert.strictEqual(root.querySelector('[data-sync="photos"]').querySelector('.ss-pill').getAttribute('data-state'), 'unavailable');
    await root.querySelector('[data-retry]').click();
    assert.strictEqual(photosAttempts, 2, 'generic 404 must be refetched on retry');
    assert.strictEqual(root.querySelector('[data-sync="photos"]').querySelector('.ss-pill').getAttribute('data-state'), 'ready_to_set_up');
  }

  // 9. Discovery #add hides status:"off" in default browse, shows it on search with localized off chip.
  const offLabel = realI18n.render('journal.window.sources.catalog.sync.status.off');
  const catalogOff = {
    status: 200,
    body: {
      version: 1,
      waiting: { repairs_count: 0, staged_reviews: [], active_uploads_count: 0 },
      syncs: [
        { slug: 'photos', name: realI18n.render('journal.window.sources.photos.title'), description: realI18n.render('journal.window.sources.catalog.sync.photos.desc'), icon: 'image', status: 'off', status_label: offLabel, href: '/app/sources/photos', synonyms: ['apple photos', 'library'] },
      ],
      categories: [{ slug: 'all', label: 'all' }],
      importers: [],
      devices: [],
      devices_unavailable: false,
      device_sources: [],
    },
  };
  const browseOff = render({ clients: ok([]), catalog: catalogOff });
  assert.strictEqual(browseOff.querySelector('[data-discovery-slug="photos"]'), null, 'status:off stays out of default #add browse');
  const { doc: searchDoc, root: searchOff } = documentFor();
  sources.render(searchDoc, searchOff, { clients: ok([]), catalog: catalogOff }, { now: NOW, timeZone: ZONE, layout: 'wide', discoveryQuery: 'photos' });
  const searchCard = searchOff.querySelector('[data-discovery-slug="photos"]');
  assert.notStrictEqual(searchCard, null, 'status:off appears when searching photos');
  assert.strictEqual(searchCard.getAttribute('href'), '/app/sources/photos');
  assert.strictEqual(searchCard.querySelector('.sources-discovery-chip').textContent, offLabel);

  // 10. Configured states (choose, bringing_in, steady, needs_attention, off) preserved.
  const choose = render({
    clients: ok([]),
    photos: { status: 200, body: { source: 'photos', state: 'setting_up', substate: 'choose', devices: [{ name: 'Test Phone' }], scan: { items_checked: 200, items_total: 200 }, ranges: { '1y': { photos: 40 } }, left_out: { total: 0, reasons: {} }, progress: {} } },
  });
  assert.ok(choose.querySelector('.sources-sync-action-photos').className.includes('accent'));

  const bringing = render({
    clients: ok([]),
    photos: { status: 200, body: { source: 'photos', state: 'on', substate: 'bringing_in', devices: [{ name: 'Test Phone' }], scan: {}, ranges: {}, left_out: { total: 0, reasons: {} }, progress: { chosen_total: 40, arrived: 12, in_journal: 12, waiting_on_phone: 28 } } },
  });
  const bringingRow = bringing.querySelector('[data-sync="photos"]');
  assert.strictEqual(bringingRow.querySelector('.ss-inline-link').getAttribute('href'), '/app/health/');

  const steady = render({
    clients: ok([]),
    photos: { status: 200, body: { source: 'photos', state: 'on', substate: 'steady', devices: [{ name: 'Test Phone', last_upload_at: iso(NOW - 10 * MIN), last_scan_at: iso(NOW - 5 * MIN) }], scan: {}, ranges: {}, left_out: { total: 15, reasons: { near_duplicates: 10, videos: 5 } }, progress: { in_journal: 38 } } },
  });
  assert.notStrictEqual(steady.querySelector('[data-sync="photos"]').querySelector('details'), null);

  const attn = render({
    clients: ok([]),
    photos: { status: 200, body: { source: 'photos', state: 'needs_attention', substate: 'access_limited', attention_reason: 'access_limited', devices: [{ name: 'Test Phone' }], scan: {}, ranges: {}, left_out: { total: 0, reasons: {} }, progress: {} } },
  });
  assert.strictEqual(attn.querySelector('[data-sync="photos"]').querySelector('.ss-pill').getAttribute('data-state'), 'needs_attention');

  const off = render({
    clients: ok([]),
    photos: { status: 200, body: { source: 'photos', state: 'off', substate: 'off', devices: [], scan: {}, ranges: {}, left_out: { total: 0, reasons: {} }, progress: { in_journal: 38 } } },
  });
  assert.strictEqual(off.querySelector('[data-sync="photos"]').querySelector('.ss-pill').getAttribute('data-state'), 'off');
});

test('folders band hides when empty or 404 and renders active, backfill, and attention rows', () => {
  const empty = render({
    clients: ok([client('work laptop', { source_delivery: { folder: { last_accepted_ingest_at: iso(NOW - 3 * MIN) } } })]),
    folders: { status: 200, body: { folders: [] } },
  });
  assert.strictEqual(empty.querySelector('.sources-folders'), null);

  const missing = render({
    clients: ok([]),
    folders: { status: 404, body: null },
  });
  assert.strictEqual(missing.querySelector('.sources-folders'), null);

  const populated = render({
    clients: ok([client('work laptop', { source_delivery: { folder: { last_accepted_ingest_at: iso(NOW - 3 * MIN) } } })]),
    folders: {
      status: 200,
      body: {
        folders: [
          {
            id: 'dl-1',
            name: 'Downloads',
            device_id: 'dev-1',
            device_label: 'work laptop',
            state: 'on',
            facet: { name: 'work', title: 'Work', color: '#2E6F9E', icon: null, emoji: null },
            kinds: ['notes', 'documents', 'other'],
            items_count: 14,
            segments_count: 3,
            last_added_at: iso(NOW - 3 * MIN),
            backfill_active: true,
          },
          {
            id: 'docs-2',
            name: 'Docs',
            device_id: 'dev-1',
            device_label: 'work laptop',
            state: 'needs_attention',
            facet: null,
            kinds: ['documents'],
            items_count: 1,
            segments_count: 1,
            last_added_at: null,
            backfill_active: false,
          },
        ],
      },
    },
  });
  const band = populated.querySelector('.sources-folders');
  assert.notStrictEqual(band, null);
  const rows = band.querySelectorAll('.sources-folder-row');
  assert.strictEqual(rows.length, 2);
  assert.strictEqual(rows[0].querySelector('.sources-folder-name').textContent, 'Downloads');
  assert.notStrictEqual(rows[0].querySelector('.fchip'), null);
  assert.strictEqual(rows[0].querySelectorAll('.sources-folder-kind').length, 3);
  const statusLink = rows[0].querySelector('.sources-folder-status');
  assert.notStrictEqual(statusLink, null);
  assert.strictEqual(statusLink.getAttribute('href'), '/app/health/');
  const browseLink = rows[0].querySelector('.sources-folder-browse');
  assert.notStrictEqual(browseLink, null);
  assert.strictEqual(browseLink.getAttribute('href'), '/app/items/?scope=folder:dl-1');
  assert.strictEqual(rows[0].querySelector('.sources-folder-attn'), null);

  assert.ok(rows[1].className.includes('is-attention'));
  assert.strictEqual(rows[1].querySelector('.sources-folder-status'), null);
  const attnBrowse = rows[1].querySelector('.sources-folder-browse');
  assert.notStrictEqual(attnBrowse, null);
  assert.strictEqual(attnBrowse.getAttribute('href'), '/app/items/?scope=folder:docs-2');
  assert.notStrictEqual(rows[1].querySelector('.sources-folder-attn'), null);

  const zeroFolder = render({
    clients: ok([client('work laptop')]),
    folders: {
      status: 200,
      body: {
        folders: [
          {
            id: 'empty-3',
            name: 'Empty',
            device_id: 'dev-1',
            device_label: 'work laptop',
            state: 'on',
            facet: null,
            kinds: ['documents'],
            items_count: 0,
            segments_count: 0,
            last_added_at: null,
            backfill_active: false,
          },
        ],
      },
    },
  });
  assert.strictEqual(zeroFolder.querySelector('.sources-folder-browse'), null);
});

test('concept 1A add-to-your-journal band renders drop entry, unconnected syncs, importers, read-only device sources, and filters all groups together', () => {
  const catalogBody = {
    version: 1,
    waiting: { repairs_count: 0, staged_reviews: [], active_uploads_count: 0 },
    syncs: [
      { slug: 'email', name: 'Email', description: 'Gmail or IMAP', icon: 'mail', status: 'connected', status_label: 'connected', href: '/app/sources/email', synonyms: ['gmail', 'imap'] },
      { slug: 'granola', name: 'Granola', description: 'meeting notes', icon: 'file-text', status: 'available', status_label: 'not connected', href: '/app/sources/granola', synonyms: ['meetings'] },
    ],
    categories: [{ slug: 'popular', label: 'popular' }, { slug: 'all', label: 'all' }],
    importers: [
      { slug: 'day_one', name: 'Day One', description: 'journal zip', icon: 'book-open', scope_label: 'one-time import', categories: ['popular', 'journals'], synonyms: ['diary'], family: [], popular: true, heavy_desktop: false, href: '/app/import/#guide/day_one' },
      { slug: 'old_blogs', name: 'blogs', description: 'blog exports', icon: 'rss', scope_label: 'blog export', categories: ['popular', 'blogs'], synonyms: ['wordpress', 'tumblr'], family: ['WordPress', 'Blogger', 'Tumblr', 'LiveJournal', 'Dreamwidth'], popular: true, heavy_desktop: false, href: '/app/import/#guide/old_blogs' },
      { slug: 'evernote', name: 'Evernote', description: 'enex notebooks', icon: 'file-text', scope_label: 'one-time import', categories: ['notes'], synonyms: ['enex'], family: [], popular: false, heavy_desktop: false, href: '/app/import/#guide/evernote' },
    ],
    devices: [
      { client_id: 'cid-mac', label: 'work mac', platform: 'macos', kind: 'mac', last_seen_at: iso(NOW - 2 * MIN), active_sources: ['terminal'] },
    ],
    devices_unavailable: false,
    device_sources: [
      { slug: 'terminal', name: 'terminal', description: 'shell sessions', icon: 'terminal', platforms: ['macos', 'linux'], scope_label: 'solstone app on mac & linux', synonyms: ['tmux', 'shell'], active_on: ['cid-mac'] },
      { slug: 'obsidian', name: 'Obsidian', description: 'vault notes', icon: 'book-open', platforms: ['macos'], scope_label: 'solstone app on all devices', synonyms: ['vault', 'markdown'], active_on: [] },
    ],
  };

  const { doc, root } = documentFor();
  const opts = { now: NOW, timeZone: ZONE, discoveryQuery: '', discoveryShowAll: false };
  sources.render(doc, root, { clients: ok([]), catalog: { status: 200, body: catalogBody } }, opts);

  const band = root.querySelector('#add');
  assert.notStrictEqual(band, null, 'discovery band rendered');
  assert.strictEqual(band.querySelector('[data-discovery-drop]').getAttribute('href'), '/app/import/?action=drop');

  // Unconnected sync shown by default; connected sync hidden until searched.
  assert.notStrictEqual(band.querySelector('[data-discovery-slug="granola"]'), null);
  assert.strictEqual(band.querySelector('[data-discovery-slug="email"]'), null);
  assert.strictEqual(band.querySelector('[data-discovery-slug="granola"]').getAttribute('href'), '/app/sources/granola');

  // Popular importers shown by default with family badges + toggle for non-popular.
  assert.notStrictEqual(band.querySelector('[data-discovery-slug="day_one"]'), null);
  assert.strictEqual(band.querySelector('[data-discovery-slug="day_one"]').getAttribute('href'), '/app/import/#guide/day_one');
  assert.strictEqual(band.querySelector('[data-discovery-slug="evernote"]'), null);
  assert.strictEqual(band.querySelectorAll('.sources-discovery-badge').length, 5);

  // Toggle expands all importers.
  band.querySelector('[data-discovery-toggle-all]').click();
  assert.notStrictEqual(band.querySelector('[data-discovery-slug="evernote"]'), null);

  // Device sources are read-only with active device label and zero fake checkboxes/toggles.
  const termCard = band.querySelector('[data-discovery-slug="terminal"]');
  assert.strictEqual(termCard.tagName, 'ARTICLE');
  assert.ok(termCard.textContent.includes('work mac'));
  assert.strictEqual(band.querySelectorAll('input').filter((n) => n.getAttribute('type') === 'checkbox').length, 0, 'zero fake toggles in discovery');

  // Search filters across syncs (including connected syncs!), importers (by synonym), and device sources.
  const search = band.querySelector('.sources-discovery-search');
  const fireInput = () => (search.listeners.input || []).forEach((fn) => fn());
  search.value = 'gmail';
  fireInput();
  assert.notStrictEqual(band.querySelector('[data-discovery-slug="email"]'), null, 'search finds connected syncs too');

  search.value = 'wordpress';
  fireInput();
  assert.notStrictEqual(band.querySelector('[data-discovery-slug="old_blogs"]'), null);
  assert.strictEqual(band.querySelector('[data-discovery-slug="day_one"]'), null);

  search.value = 'tmux';
  fireInput();
  assert.notStrictEqual(band.querySelector('[data-discovery-slug="terminal"]'), null);

  // Empty search renders reset button that restores everything.
  search.value = 'zzznomatch';
  fireInput();
  band.querySelector('[data-discovery-clear-search]').click();
  assert.strictEqual(search.value, '');
  assert.notStrictEqual(band.querySelector('[data-discovery-slug="day_one"]'), null);
});

test('concept 1A catalog 404 degrades silently without error/retry; 500 shows retry that re-fetches and paints on 200', async () => {
  // 404 (older journal): calm import link only, no retry button.
  const root404 = render({ clients: ok([]), catalog: { status: 404, body: {} } });
  const band404 = root404.querySelector('#add');
  assert.notStrictEqual(band404, null);
  assert.strictEqual(band404.querySelector('[data-retry-discovery]'), null, '404 shows no retry button');
  assert.strictEqual(band404.querySelector('.sources-discovery-fallback-link').getAttribute('href'), '/app/import/');

  // 500 -> shows retry button -> clicking retry re-fetches only catalog and paints discovery on 200.
  const { doc, root } = documentFor();
  let catalogAttempts = 0;
  const calls = [];
  const opts = {
    now: NOW,
    timeZone: ZONE,
    discoveryQuery: '',
    discoveryShowAll: false,
    fetch: async (url) => {
      calls.push(url);
      if (url === '/app/network/api/clients') return { status: 200, json: async () => ({ clients: [] }) };
      if (url === '/app/settings/api/plaud' || url === '/app/settings/api/granola') return { status: 200, json: async () => ({ connected: false, syncing: false }) };
      if (url === '/app/settings/api/garmin') return { status: 200, json: async () => ({ available: false, connected: false, syncing: false }) };
      if (url === '/app/settings/api/bluesky') return { status: 200, json: async () => ({ accounts: [] }) };
      if (url === '/app/sources/api/email') return { status: 200, json: async () => ({ source: 'email', state: 'ready_to_set_up', phase: 'not_connected', connected: false, syncing: false }) };
      if (url === '/app/sources/photos/api/state') return { status: 404, json: async () => ({ reason_code: 'photos_library_disabled' }) };
      if (url === '/app/sources/api/folders') return { status: 200, json: async () => ({ folders: [] }) };
      if (url === '/app/import/api/list?needs_review=1&per_page=100') return { status: 200, json: async () => ({ imports: [], active_uploads: [] }) };
      catalogAttempts += 1;
      if (catalogAttempts === 1) return { status: 500, json: async () => ({ error: 'catalog_read_failed' }) };
      return {
        status: 200,
        json: async () => ({
          version: 1,
          waiting: { repairs_count: 0, staged_reviews: [], active_uploads_count: 0 },
          syncs: [],
          categories: [{ slug: 'all', label: 'all' }],
          importers: [{ slug: 'day_one', name: 'Day One', description: 'journal', icon: 'book-open', scope_label: 'one-time import', categories: ['popular'], synonyms: [], family: [], popular: true, heavy_desktop: false, href: '/app/import/#guide/day_one' }],
          devices: [],
          devices_unavailable: false,
          device_sources: [],
        }),
      };
    },
  };
  await sources.load(doc, root, opts);
  const retryBtn = root.querySelector('[data-retry-discovery]');
  assert.notStrictEqual(retryBtn, null, '500 shows discovery retry button');
  await retryBtn.click();
  assert.strictEqual(root.querySelector('[data-retry-discovery]'), null);
  assert.notStrictEqual(root.querySelector('[data-discovery-slug="day_one"]'), null);
  assert.strictEqual(calls.filter((u) => u === '/app/sources/api/catalog').length, 2);
});

test('malformed ?add query with CSS selector characters never throws', async () => {
  const { doc, root } = documentFor();
  const opts = {
    now: NOW,
    timeZone: ZONE,
    discoveryQuery: '',
    discoveryShowAll: false,
    location: { search: '?add=bad%22%5D%5Bslug', hash: '#add' },
    fetch: async (url) => {
      if (url === '/app/network/api/clients') return { status: 200, json: async () => ({ clients: [] }) };
      if (url === '/app/sources/photos/api/state') return { status: 404, json: async () => ({ reason_code: 'photos_library_disabled' }) };
      if (url === '/app/sources/api/folders') return { status: 200, json: async () => ({ folders: [] }) };
      if (url.startsWith('/app/import/api/list')) return { status: 200, json: async () => ({ imports: [], active_uploads: [] }) };
      if (url === '/app/sources/api/catalog') {
        return {
          status: 200,
          json: async () => ({
            version: 1,
            waiting: { repairs_count: 0, staged_reviews: [], active_uploads_count: 0 },
            syncs: [],
            categories: [{ slug: 'all', label: 'all' }],
            importers: [{ slug: 'day_one', name: 'Day One', description: 'journal', icon: 'book-open', scope_label: 'export ZIP', categories: ['popular'], synonyms: [], family: [], popular: true, heavy_desktop: false, href: '/app/import/#guide/day_one' }],
            devices: [],
            devices_unavailable: false,
            device_sources: [],
          }),
        };
      }
      return { status: 200, json: async () => ({ connected: false, syncing: false }) };
    },
  };
  await sources.load(doc, root, opts);
  assert.notStrictEqual(root.querySelector('#add'), null);
  assert.strictEqual(root.querySelector('[data-highlighted="true"]'), null);
});

test('device kind badge, scope note, and photos ready row route through catalog keys', () => {
  const realI18n = globalThis.JournalI18n;
  const calls = [];
  globalThis.JournalI18n = {
    cardinalQuantity: (n) => realI18n.cardinalQuantity(n),
    list: (items) => realI18n.list(items),
    render: (key, args) => {
      calls.push([key, args || []]);
      if (key === 'journal.window.sources.devices.kind.label') {
        const pair = (args || []).find(([k]) => k === 'kind');
        return 'KIND:' + (pair ? pair[1] : '');
      }
      if (key === 'journal.window.sources.devices.scope.by.kind') {
        const pair = (args || []).find(([k]) => k === 'kind');
        return 'SCOPE:' + (pair ? pair[1] : '');
      }
      if (key === 'journal.window.sources.devices.scope.generic') {
        return 'SCOPE:GENERIC';
      }
      if (key === 'journal.window.sources.photos.row.ready.device') {
        const pair = (args || []).find(([k]) => k === 'device_kind');
        return 'PHOTOS:' + (pair ? pair[1] : '');
      }
      return realI18n.render(key, args);
    },
  };
  try {
    const phone = client('pixel', { reported: { platform: 'android', device_type: 'phone' } });
    const iphone = client('pocket', { reported: { platform: 'ios', device_type: 'phone' } });
    const unknown = client('mystery', { reported: { platform: 'android', device_type: null } });
    const photosEntry = { status: 200, body: { state: 'ready_to_set_up', capable_device_kinds: ['iphone'] } };
    const root = render({ clients: ok([phone, iphone, unknown]), photos: photosEntry });

    assert.strictEqual(deviceBox(root, 'pixel').querySelector('.sources-kind').textContent, 'KIND:phone');
    assert.strictEqual(deviceBox(root, 'pixel').querySelector('.sources-device-scope').textContent, 'SCOPE:phone');
    assert.strictEqual(deviceBox(root, 'pocket').querySelector('.sources-kind').textContent, 'KIND:iphone');
    assert.strictEqual(deviceBox(root, 'pocket').querySelector('.sources-device-scope').textContent, 'SCOPE:iphone');

    // Negative twin: unknown device kind omits .sources-kind and uses scope.generic.
    assert.strictEqual(deviceBox(root, 'mystery').querySelector('.sources-kind'), null);
    assert.strictEqual(deviceBox(root, 'mystery').querySelector('.sources-device-scope').textContent, 'SCOPE:GENERIC');
    assert.strictEqual(
      calls.some(([k, a]) => (k === 'journal.window.sources.devices.kind.label' || k === 'journal.window.sources.devices.scope.by.kind') && a.some(([, v]) => v === null || v === '')),
      false
    );

    // Ready-to-set-up photos row passes localized kind.label into $device_kind.
    assert.ok(root.textContent.includes('PHOTOS:KIND:iphone'), 'expected localized kind.label in photos ready status');
  } finally {
    globalThis.JournalI18n = realI18n;
  }
});

test('folder photos sub-blocks, scan-only state pills, multi-device sha256 focus restoration, and waiting repairs', () => {
  const cidA = 'sha256:1111aaaa';
  const cidB = 'sha256:2222bbbb';
  const payload = {
    clients: ok([client('Laptop A'), client('Desktop B')]),
    folders: {
      status: 200,
      body: {
        folders: [
          {
            id: 'f-shared',
            name: 'Trips',
            device_id: cidA,
            device_label: 'Laptop A',
            state: 'on',
            facet: null,
            kinds: ['notes', 'photos'],
            items_count: 5,
            segments_count: 2,
            last_added_at: iso(NOW - 5 * MIN),
            backfill_active: false,
            photo_status: {
              collection: { kind: 'folder', device_cid: cidA, folder_id: 'f-shared' },
              display_name: 'Trips',
              state: 'setting_up',
              substate: 'choose',
              counts: { in_journal: 0, selected: 0, received: 0, waiting_on_device: 0 },
              history_estimates: { '1y': { photos: 9, segments: 3, days: 4, thoughts: 9 } },
              device_attention: [{ cid: cidA, name: 'Laptop A', connected: true }],
            },
          },
          {
            id: 'f-shared',
            name: 'Trips',
            device_id: cidB,
            device_label: 'Desktop B',
            state: 'ready_to_set_up',
            facet: null,
            kinds: ['photos'],
            items_count: 0,
            segments_count: 0,
            last_added_at: null,
            backfill_active: false,
            photo_status: {
              collection: { kind: 'folder', device_cid: cidB, folder_id: 'f-shared' },
              display_name: 'Trips',
              state: 'ready_to_set_up',
              substate: 'never_set_up',
              counts: { in_journal: 0, selected: 0, received: 0, waiting_on_device: 0 },
              history_estimates: {},
              device_attention: [{ cid: cidB, name: 'Desktop B', connected: true }],
            },
          },
          {
            id: 'f-attn',
            name: 'Drive Photos',
            device_id: cidA,
            device_label: 'Laptop A',
            state: 'on',
            facet: null,
            kinds: ['notes', 'photos'],
            items_count: 2,
            segments_count: 1,
            last_added_at: iso(NOW - 10 * MIN),
            backfill_active: false,
            photo_status: {
              collection: { kind: 'folder', device_cid: cidA, folder_id: 'f-attn' },
              display_name: 'Drive Photos',
              state: 'needs_attention',
              substate: 'grant_lost',
              attention: { code: 'grant_lost', detail: 'raw detail must not leak' },
              counts: { in_journal: 4, selected: 4, received: 4, waiting_on_device: 0 },
              history_estimates: {},
              device_attention: [{ cid: cidA, name: 'Laptop A', connected: true }],
            },
          },
          {
            id: 'f-offline',
            name: 'External Drive',
            device_id: cidA,
            device_label: 'Laptop A',
            state: 'on',
            facet: null,
            kinds: ['photos'],
            items_count: 0,
            segments_count: 0,
            last_added_at: null,
            backfill_active: false,
            photo_status: {
              collection: { kind: 'folder', device_cid: cidA, folder_id: 'f-offline' },
              display_name: 'External Drive',
              state: 'on',
              substate: 'volume_offline',
              attention: null,
              counts: { in_journal: 4, selected: 4, received: 4, waiting_on_device: 2 },
              history_estimates: {},
              device_attention: [{ cid: cidA, name: 'Laptop A', connected: true }],
            },
          },
        ],
      },
    },
  };

  const { doc, root } = documentFor();
  root.contains = (target) => target === root || walk(root, []).includes(target);
  const attachFocus = (tree) => {
    walk(tree, []).forEach((n) => { n.focus = () => { doc.activeElement = n; }; });
  };
  root.focus = () => { doc.activeElement = root; };

  sources.render(doc, root, payload, { now: NOW, timeZone: ZONE, layout: 'wide' });
  attachFocus(root);

  // Permanent Photos row remains present alongside folder rows.
  assert.notStrictEqual(root.querySelector('[data-sync="photos"]'), null);

  const rows = root.querySelectorAll('.sources-folder-row');
  assert.strictEqual(rows.length, 4);

  // Row 0: mixed folder on device A keeps counts + choose accent link with encoded sha256 device_cid.
  assert.strictEqual(rows[0].getAttribute('data-folder-id'), 'f-shared');
  assert.strictEqual(rows[0].getAttribute('data-device-cid'), cidA);
  assert.notStrictEqual(rows[0].querySelector('.sources-folder-counts'), null);
  const linkA = rows[0].querySelector('.sources-folder-photos-action');
  assert.strictEqual(linkA.getAttribute('href'), '/app/sources/folders/f-shared?device_cid=sha256%3A1111aaaa');
  assert.ok(linkA.className.includes('accent'));
  assert.strictEqual(linkA.getAttribute('data-focus-key'), 'folder-photos|sha256:1111aaaa|f-shared');

  // Row 1: scan-only photo row on device B mirrors ready_to_set_up pill and omits redundant counts line.
  assert.strictEqual(rows[1].getAttribute('data-device-cid'), cidB);
  assert.strictEqual(rows[1].querySelector('.sources-folder-state').getAttribute('data-state'), 'ready_to_set_up');
  assert.strictEqual(rows[1].querySelector('.sources-folder-counts'), null);
  const linkB = rows[1].querySelector('.sources-folder-photos-action');
  assert.strictEqual(linkB.getAttribute('href'), '/app/sources/folders/f-shared?device_cid=sha256%3A2222bbbb');
  assert.strictEqual(linkB.getAttribute('data-focus-key'), 'folder-photos|sha256:2222bbbb|f-shared');

  // Row 2: promoted to needs_attention with single attention line (no duplicate .sources-folder-attn) + waiting repair.
  assert.ok(rows[2].className.includes('is-attention'));
  assert.strictEqual(rows[2].querySelector('.sources-folder-state').getAttribute('data-state'), 'needs_attention');
  assert.strictEqual(rows[2].querySelector('.sources-folder-attn'), null, 'must not duplicate attention line');
  assert.ok(rows[2].querySelector('.sources-folder-photos').className.includes('is-attention'));
  assert.ok(!rows[2].textContent.includes('raw detail must not leak'));

  const waitingFolder = root.querySelector('[data-focus-key="waiting-folder|sha256:1111aaaa|f-attn"]');
  assert.notStrictEqual(waitingFolder, null, 'waiting strip surfaces folder-photo repair');
  assert.strictEqual(waitingFolder.getAttribute('href'), '/app/sources/folders/f-attn?device_cid=sha256%3A1111aaaa');

  // Row 3: unplugged external drive (state=on, substate=volume_offline) stays calm with zero red alarm or waiting-strip entry.
  assert.strictEqual(rows[3].className.includes('is-attention'), false);
  assert.strictEqual(rows[3].querySelector('.sources-folder-state').getAttribute('data-state'), 'on');
  assert.strictEqual(rows[3].querySelector('.sources-folder-photos').className.includes('is-attention'), false);
  assert.strictEqual(root.querySelector('[data-focus-key="waiting-folder|sha256:1111aaaa|f-offline"]'), null);
  assert.strictEqual(root.querySelector('[data-focus-key="waiting-folder-decl|sha256:1111aaaa|f-offline"]'), null);

  // Even when folder.state says needs_attention on an upgraded photo-only folder whose photo_status
  // is calm on/volume_offline, both the folder row AND waiting strip honor photo_status calmly.
  payload.folders.body.folders[3].state = 'needs_attention';
  const { doc: docPO, root: rootPO } = documentFor();
  sources.render(docPO, rootPO, payload, { now: NOW, timeZone: ZONE, layout: 'wide' });
  const rowsPO = rootPO.querySelectorAll('.sources-folder-row');
  assert.strictEqual(rowsPO[3].className.includes('is-attention'), false);
  assert.strictEqual(rowsPO[3].querySelector('.sources-folder-state').getAttribute('data-state'), 'on');
  assert.strictEqual(rootPO.querySelector('[data-waiting-id="waiting-folder-decl|sha256:1111aaaa|f-offline"]'), null);
  payload.folders.body.folders[3].state = 'on';

  // Focus restoration on a link carrying a sha256:... device_cid re-focuses the exact control without CSS selector errors.
  linkB.focus();
  assert.strictEqual(doc.activeElement, linkB);
  sources.render(doc, root, payload, { now: NOW, timeZone: ZONE, layout: 'wide' });
  assert.strictEqual(doc.activeElement.getAttribute('data-focus-key'), 'folder-photos|sha256:2222bbbb|f-shared');
});

test('progressive load paints loading state immediately and renders devices while photos is still pending', async () => {
  const { doc, root } = documentFor();
  let releasePhotos;
  const photosGate = new Promise((resolve) => { releasePhotos = resolve; });
  const readyCalls = [];
  const opts = {
    now: NOW,
    timeZone: ZONE,
    layout: 'wide',
    ready: (state) => readyCalls.push(state),
    fetch: async (url) => {
      if (url === '/app/sources/photos/api/state') {
        await photosGate;
        return { status: 404, json: async () => ({ reason_code: 'photos_library_disabled' }) };
      }
      if (url === '/app/network/api/clients') {
        return { status: 200, json: async () => ok([client('studio', { last_accepted_ingest_at: iso(NOW - 5 * MIN) })]).body };
      }
      if (url === '/app/settings/api/plaud' || url === '/app/settings/api/granola') {
        return { status: 200, json: async () => ({ connected: false, syncing: false }) };
      }
      if (url === '/app/settings/api/garmin') {
        return { status: 200, json: async () => ({ available: false, connected: false, syncing: false }) };
      }
      if (url === '/app/settings/api/bluesky') {
        return { status: 200, json: async () => ({ accounts: [] }) };
      }
      if (url === '/app/sources/api/email') {
        return { status: 200, json: async () => ({ source: 'email', state: 'ready_to_set_up', phase: 'not_connected', connected: false, syncing: false }) };
      }
      if (url === '/app/sources/api/folders') {
        return { status: 200, json: async () => ({ folders: [] }) };
      }
      if (url.startsWith('/app/import/api/list')) {
        return { status: 200, json: async () => ({ imports: [], active_uploads: [] }) };
      }
      return { status: 404, json: async () => ({}) };
    },
  };

  const pendingLoad = sources.load(doc, root, opts);
  // Immediately upon starting load, the switcher and loading status are already mounted (never blank).
  assert.notStrictEqual(root.querySelector('.sources-loading'), null);
  assert.strictEqual(root.querySelector('[data-sync="photos"]').getAttribute('data-loading'), 'true');

  // Let all non-photos endpoints settle while photos stays pending.
  for (let i = 0; i < 6; i += 1) {
    await new Promise((resolve) => setImmediate(resolve));
  }
  assert.strictEqual(root.querySelector('.sources-loading'), null, 'devices finished loading');
  assert.notStrictEqual(deviceBox(root, 'studio'), null, 'paired device rendered before photos settled');
  assert.strictEqual(root.querySelector('[data-sync="photos"]').getAttribute('data-loading'), 'true', 'photos row stays calmly loading');
  assert.strictEqual(root.querySelector('.sources-sync-unavailable'), null, 'pending photos does not flash unavailable');
  assert.deepStrictEqual(readyCalls, ['content'], 'ready fires once clients settles');

  releasePhotos();
  await pendingLoad;
  assert.strictEqual(root.querySelector('[data-sync="photos"]').getAttribute('data-loading'), null);
  assert.deepStrictEqual(readyCalls, ['content'], 'ready is still reported only once');
});

test('Bluesky sync row covers steady, multi-account, syncing, paused, off, unavailable, and waiting-on-you attention', () => {
  const t = (key, args) => globalThis.JournalI18n.render(key, args || []);
  const ready = render({
    clients: ok([]),
    bluesky: { status: 200, body: { accounts: [] } },
  });
  assert.strictEqual(ready.querySelector('[data-sync="bluesky"]').querySelector('.ss-pill').getAttribute('data-state'), 'ready_to_set_up');

  const steadyMany = render({
    clients: ok([]),
    bluesky: {
      status: 200,
      body: {
        accounts: [
          { did: 'did:plc:1', handle: 'a.bsky.social', connected: true, paused: false, state: 'on', phase: 'steady', counts: { post: 4, article: 1, repost: 0, like: 5 }, last_success: iso(NOW - 10 * MIN) },
          { did: 'did:plc:2', handle: 'b.example', connected: true, paused: false, state: 'on', phase: 'steady', counts: { post: 2, article: 0, repost: 1, like: 0 }, last_success: iso(NOW - 5 * MIN) },
        ],
      },
    },
  });
  const manyRow = steadyMany.querySelector('[data-sync="bluesky"]');
  assert.strictEqual(manyRow.querySelector('.ss-pill').getAttribute('data-state'), 'on');
  assert.ok(manyRow.textContent.includes(t('journal.window.sources.bluesky.row.steady.accounts', [['accounts', '2'], ['quantity', 13], ['count', '13'], ['when', '5 minutes ago']])));

  // The plural follows the total, or what is in so far when nobody knows it.
  for (const [target, id, args] of [
    [5, 'of.count', [['quantity', 5], ['done', '1'], ['total', '5']]],
    [null, 'count', [['quantity', 1], ['count', '1']]],
  ]) {
    const syncing = render({ clients: ok([]), bluesky: { status: 200, body: { accounts: [
      { did: 'did:plc:1', handle: 'alice.example', phase: 'syncing', connected: true, progress: { active: true, fetched: 1, target }, counts: {} },
    ] } } });
    assert.ok(syncing.querySelector('[data-sync="bluesky"]').textContent.includes(
      t(`journal.window.sources.bluesky.row.syncing.${id}`, [['account', '@alice.example'], ...args])));
  }

  const attn = render({
    clients: ok([]),
    bluesky: {
      status: 200,
      body: {
        accounts: [
          { did: 'did:plc:1', handle: 'a.bsky.social', pds: 'https://bsky.social', connected: true, paused: false, state: 'needs_attention', phase: 'needs_attention', error: { code: 'pds_unreachable' }, counts: { post: 4 } },
        ],
      },
    },
  });
  assert.strictEqual(attn.querySelector('[data-sync="bluesky"]').querySelector('.ss-pill').getAttribute('data-state'), 'needs_attention');
  const waitRow = attn.querySelector('[data-waiting-id="waiting-bluesky|did:plc:1"]');
  assert.notStrictEqual(waitRow, null, 'Bluesky attention surfaces in waiting-on-you strip');
  assert.strictEqual(waitRow.querySelector('a').getAttribute('href'), '/app/sources/bluesky');
});

test('glow device source renders in NAMED order ahead of unlisted keys, omits null ingest, and matches discovery synonyms', () => {
  const glowLabel = globalThis.JournalI18n.render('journal.window.sources.source.or.date.unit.label.glow');
  const root = render({
    clients: ok([
      client('pocket', {
        last_accepted_ingest_at: iso(NOW - 3 * MIN),
        source_delivery: {
          aaa_custom: at(NOW - 10 * MIN),
          glow: at(NOW - 3 * MIN),
        },
      }),
      client('desk', {
        last_accepted_ingest_at: iso(NOW - 20 * MIN),
        source_delivery: {
          audio: at(NOW - 20 * MIN),
          glow: { state: 'current', last_accepted_ingest_at: null },
        },
      }),
    ]),
    catalog: {
      status: 200,
      body: {
        version: 1,
        waiting: { repairs_count: 0, staged_reviews: [], active_uploads_count: 0 },
        syncs: [],
        categories: [],
        importers: [],
        devices: [{ client_id: 'c1', label: 'pocket', active_sources: ['glow'] }],
        device_sources: [{
          slug: 'glow',
          name: globalThis.JournalI18n.render('journal.window.sources.catalog.device.glow.name'),
          description: globalThis.JournalI18n.render('journal.window.sources.catalog.device.glow.desc'),
          scope_label: globalThis.JournalI18n.render('journal.window.sources.catalog.scope.all.apps'),
          synonyms: ['voice', 'camera', 'notes', 'thoughts'],
          active_on: ['c1'],
        }],
      },
    },
  });

  // Active glow row is ordered via NAMED ahead of alphabetically earlier unlisted key aaa_custom.
  const pocketRows = deviceRowLabels(root, 'pocket');
  assert.deepStrictEqual(pocketRows, [
    glowLabel,
    globalThis.JournalI18n.render('journal.window.sources.source.or.date.unit.label.other'),
  ]);
  assert.strictEqual(cell(root, glowLabel, 'pocket'), '3 minutes ago');

  // Device with last_accepted_ingest_at: null omits the glow row completely.
  assert.strictEqual(cell(root, glowLabel, 'desk'), undefined);

  // Discovery search matches glow by synonym.
  const band = root.querySelector('#add');
  const search = band.querySelector('.sources-discovery-search');
  search.value = 'thoughts';
  (search.listeners.input || []).forEach((fn) => fn());
  const glowCard = band.querySelector('[data-discovery-slug="glow"]');
  assert.notStrictEqual(glowCard, null, 'discovery search finds glow via synonyms');
  assert.ok(glowCard.textContent.includes('pocket'));
});

test('devices sort newest-first including source-only activity, fold unused devices, disambiguate duplicate names, and deduplicate catalog syncs', () => {
  const clients = [
    client('Phone', { cid: 'c-unused', last_accepted_ingest_at: null }),
    client('Phone', { cid: 'c-older', last_accepted_ingest_at: iso(NOW - 30 * MIN) }),
    client('Laptop', { cid: 'c-source-only', last_accepted_ingest_at: null, source_delivery: { browser: at(NOW - 2 * MIN) } }),
  ];
  const root = render({
    clients: ok(clients),
    plaud: { status: 200, body: { connected: false, syncing: false } },
    catalog: {
      status: 200,
      body: {
        version: 1,
        waiting: { repairs_count: 0, staged_reviews: [], active_uploads_count: 0 },
        syncs: [
          { slug: 'plaud', name: 'Plaud', description: '', icon: 'mic', status: 'available', status_label: 'ready', href: '/app/sources/plaud', synonyms: [] },
        ],
        categories: [{ slug: 'all', label: 'all' }],
        importers: [],
        devices: [
          { client_id: 'c-unused', display_label: 'Phone', kind: 'phone' },
          { client_id: 'c-older', display_label: 'Phone', kind: 'phone' },
        ],
        devices_unavailable: false,
        device_sources: [{
          slug: 'audio',
          name: 'Audio',
          description: '',
          scope_label: '',
          synonyms: [],
          active_on: ['c-older'],
        }, {
          slug: 'location',
          name: 'Location',
          description: '',
          scope_label: '',
          synonyms: [],
          active_on: ['c-unused'],
        }],
      },
    },
  });

  const activeGrid = root.querySelector('.sources-device-grid');
  const activeNames = activeGrid.querySelectorAll('.sources-device').map((n) => n.getAttribute('data-device'));
  assert.deepStrictEqual(activeNames, ['Laptop', 'Phone (c-olde)'], 'source-only newest device sorts ahead of older device with canonical cid6 disambiguation');

  const unusedFold = root.querySelector('.sources-devices-unused');
  assert.ok(unusedFold && unusedFold.tagName === 'DETAILS', 'unused devices tuck into a collapsible details fold');
  const unusedNames = unusedFold.querySelectorAll('.sources-device').map((n) => n.getAttribute('data-device'));
  assert.deepStrictEqual(unusedNames, ['Phone (c-unus)'], 'duplicate paired device names are disambiguated with cid6');

  const addBand = root.querySelector('#add');
  const audioDiscovery = addBand.querySelector('[data-discovery-slug="audio"]');
  const locationDiscovery = addBand.querySelector('[data-discovery-slug="location"]');
  assert.ok(audioDiscovery && audioDiscovery.textContent.includes('Phone (c-olde)'), 'active duplicate carries canonical cid6 label in discovery');
  assert.ok(locationDiscovery && locationDiscovery.textContent.includes('Phone (c-unus)'), 'unused duplicate carries canonical cid6 label in discovery matching devices band');

  const syncsBand = root.querySelector('.sources-syncs');
  assert.strictEqual(syncsBand ? syncsBand.querySelector('[data-sync="plaud"]') : null, null, 'unconnected sync in catalog is omitted from top syncs list');
  assert.ok(addBand.querySelector('[data-discovery-slug="plaud"]'), 'unconnected sync appears once in discovery');
});

test('source signal honesty: Oura attention, non-photo folder repair, degraded device card, photos restricted, email scan_paused/storage, plaud unreadable, and calm active-upload waiting strip', () => {
  const t = (key, args) => globalThis.JournalI18n.render(key, args || []);

  // 1. Oura auth attention + non-photo folder needs_attention + degraded device (incl. never-ingested failing device stays out of unused fold) + Photos restricted (access_state) + Email storage + Plaud credentials_unreadable.
  const root = render({
    clients: ok([
      client('work mac', {
        cid: 'sha256:dev1111122223333',
        last_accepted_ingest_at: iso(NOW - 5 * MIN),
        capture_state: 'degraded',
        source_delivery: {
          audio: { state: 'needs_attention', last_accepted_ingest_at: iso(NOW - 5 * MIN) },
        },
      }),
      client('healthy phone', {
        last_accepted_ingest_at: iso(NOW - 2 * MIN),
        source_delivery: {
          location: at(NOW - 2 * MIN),
        },
      }),
      client('new failing tablet', {
        last_accepted_ingest_at: null,
        failing: true,
      }),
      client('idle ipad', {
        last_accepted_ingest_at: null,
      }),
    ]),
    plaud: {
      status: 200,
      body: { connected: false, enabled: false, syncing: false, recordings: 3, attention: 'unreadable', attention_code: 'credentials_unreadable' },
    },
    email: {
      status: 200,
      body: {
        source: 'email', state: 'needs_attention', phase: 'needs_attention', provider: 'gmail',
        account: 'owner@example.com', connected: true, syncing: false, attention_reason: 'storage',
      },
    },
    photos: {
      status: 200,
      body: {
        source: 'photos', state: 'needs_attention', substate: 'access_restricted',
        capable_device_kinds: ['iphone'],
        devices: [{ cid: 'sha256:aaa', name: 'Pocket Phone', kind: 'iphone', access_state: 'restricted' }],
        scan: {}, choice: {}, ranges: {}, left_out: { total: 0, reasons: {} }, progress: {},
      },
    },
    folders: {
      status: 200,
      body: {
        folders: [{
          id: 'docs-1', name: 'Work Notes', device_id: 'sha256:dev1', device_label: 'work mac',
          state: 'needs_attention', facet: null, kinds: ['notes'], items_count: 5, segments_count: 2,
          last_added_at: iso(NOW - 10 * MIN), backfill_active: false,
        }],
      },
    },
    catalog: {
      status: 200,
      body: {
        version: 1,
        waiting: { repairs_count: 5, staged_reviews: [], active_uploads_count: 0 },
        syncs: [{
          slug: 'oura', name: 'Oura', status: 'attention', attention_code: 'auth',
          status_label: 'needs attention', href: '/app/sources/oura',
        }],
        categories: [], importers: [], devices: [], device_sources: [],
      },
    },
  });

  // Oura in waiting strip & sync row with auth copy + sign in again CTA.
  const ouraWait = root.querySelector('[data-waiting-id="oura"]');
  assert.notStrictEqual(ouraWait, null);
  assert.ok(ouraWait.textContent.includes(t('journal.window.sources.oura.attention.auth')));
  assert.strictEqual(ouraWait.querySelector('a').getAttribute('href'), '/app/sources/oura');
  const ouraRow = root.querySelector('[data-sync="oura"]');
  assert.strictEqual(ouraRow.querySelector('.ss-pill').getAttribute('data-state'), 'needs_attention');
  assert.strictEqual(ouraRow.querySelector('.ss-action-link').textContent, t('journal.window.sources.syncs.action.sign.in.again'));

  // Non-photo folder needs_attention surfaces in waiting strip AND renders /app/network/ link on the folder row.
  const folderWait = root.querySelector('[data-waiting-id="waiting-folder-decl|sha256:dev1|docs-1"]');
  assert.notStrictEqual(folderWait, null);
  assert.strictEqual(folderWait.querySelector('a').getAttribute('href'), '/app/network/');
  const folderRow = root.querySelector('.sources-folder-row');
  assert.strictEqual(folderRow.querySelector('.sources-folder-attn-row').querySelector('a').getAttribute('href'), '/app/network/');

  // Degraded device card surfaces needs_attention pill, affected source copy, and direct Device Detail link; healthy device stays calm; never-ingested failing device stays out of unused fold.
  const badDev = deviceBox(root, 'work mac');
  assert.ok(badDev.className.includes('is-attention'));
  assert.strictEqual(badDev.querySelector('.ss-pill').getAttribute('data-state'), 'needs_attention');
  assert.ok(badDev.querySelector('.sol-device-card-head').getAttribute('href').startsWith('/app/network/devices/'));
  assert.ok(badDev.querySelector('.sources-device-attn').textContent.includes(t('journal.window.sources.source.or.date.unit.label.audio')));
  const okDev = deviceBox(root, 'healthy phone');
  assert.strictEqual(okDev.className.includes('is-attention'), false);
  assert.strictEqual(okDev.querySelector('.sources-device-attn'), null);
  const activeGridNames = root.querySelector('.sources-device-grid').querySelectorAll('.sources-device').map((n) => n.getAttribute('data-device'));
  assert.ok(activeGridNames.includes('new failing tablet'), 'failing never-ingested device stays promoted out of unused fold');
  const unusedFoldNames = root.querySelector('.sources-devices-unused').querySelectorAll('.sources-device').map((n) => n.getAttribute('data-device'));
  assert.deepStrictEqual(unusedFoldNames, ['idle ipad']);

  // Photos restricted reads d.access_state === 'restricted' and names the device.
  const photosRow = root.querySelector('[data-sync="photos"]');
  assert.ok(photosRow.textContent.includes(t('journal.window.sources.photos.attention.restricted', [['device', 'Pocket Phone']])));

  // Email storage attention uses dedicated storage key.
  const emailRow = root.querySelector('[data-sync="email"]');
  assert.ok(emailRow.textContent.includes(t('journal.window.sources.email.row.attention.storage')));

  // Plaud credentials_unreadable prompts sign in again.
  const plaudRow = root.querySelector('[data-sync="plaud"]');
  assert.strictEqual(plaudRow.querySelector('.ss-pill').getAttribute('data-state'), 'needs_attention');
  assert.strictEqual(plaudRow.querySelector('.ss-action-link').textContent, t('journal.window.sources.syncs.action.sign.in.again'));

  // 2. Email scan_paused uses paused notice rather than "scanning headers".
  const pausedRoot = render({
    clients: ok([]),
    email: {
      status: 200,
      body: {
        source: 'email', state: 'setting_up', phase: 'scan_paused', provider: 'gmail',
        account: 'owner@example.com', connected: true, syncing: false,
        scan: { checked: 40, total: 100 },
      },
    },
  });
  const pausedEmailRow = pausedRoot.querySelector('[data-sync="email"]');
  assert.ok(pausedEmailRow.textContent.includes(t('journal.window.sources.email.scan.paused.notice', [['checked', '40'], ['total', '100']])));

  // 3. Waiting strip with ONLY active uploads uses neutral `.is-active-only` (never red alarm chrome).
  const uploadOnly = render({
    clients: ok([]),
    imports: {
      status: 200,
      body: {
        imports: [],
        active_uploads: [{
          upload_id: 'u-1', filename: 'export.zip', phase: 'sending',
          bytes_received: 500, total_bytes: 1000, device_kind: 'mac',
        }],
      },
    },
  });
  const waitingBand = uploadOnly.querySelector('.sources-waiting');
  assert.notStrictEqual(waitingBand, null);
  assert.ok(waitingBand.className.includes('is-active-only'), 'active-upload-only waiting strip uses neutral style');
});

test('the open Sources list refreshes only a locked email row and stops when it recovers', async () => {
  const { doc, root } = documentFor();
  const pending = [];
  const calls = [];
  let locked = true;
  const opts = {
    now: NOW, timeZone: ZONE, layout: 'wide',
    later: (fn) => pending.push(fn),
    fetch: async (url) => {
      calls.push(url);
      if (url !== '/app/sources/api/email') return { status: 404, json: async () => ({}) };
      return { status: 200, json: async () => ({
        source: 'email', state: locked ? 'needs_attention' : 'on', phase: locked ? 'needs_attention' : 'steady',
        provider: 'microsoft', auth_mode: 'microsoft_graph', account: 'maya@example.com', connected: true,
        sign_in_custody: { system: 'ubuntu 24.04' }, attention_reason: locked ? 'keyring_locked' : null,
      }) };
    },
  };
  await sources.load(doc, root, opts);
  const label = globalThis.JournalI18n.render('journal.window.sources.email.keyring.row', [['system', 'ubuntu 24.04']]);
  assert.ok(root.textContent.includes(label));
  calls.length = 0;
  locked = false;
  await pending.shift()();
  assert.deepStrictEqual(calls, ['/app/sources/api/email']);
  assert.ok(!root.textContent.includes(label));
  assert.strictEqual(pending.length, 0);
});

test('sources email row renders Microsoft stopped, needed, and unreachable attention copy by offer and custody tier', () => {
  const i18n = journalContext({}).JournalI18n;
  const t = (key, args) => i18n.render(key, args || []);
  const cases = [
    {
      body: {
        source: 'email', state: 'needs_attention', phase: 'needs_attention',
        provider: 'microsoft', auth_mode: 'microsoft_graph', account: 'maya.chen@outlook.com',
        attention_reason: 'microsoft_sign_in_stopped', microsoft_sign_in_offered: true,
      },
      key: 'journal.window.sources.email.microsoft.stopped.row',
    },
    {
      body: {
        source: 'email', state: 'needs_attention', phase: 'needs_attention',
        provider: 'microsoft', auth_mode: 'microsoft_graph', account: 'maya.chen@outlook.com',
        attention_reason: 'microsoft_sign_in_stopped', microsoft_sign_in_offered: false,
      },
      key: 'journal.window.sources.email.microsoft.stopped.row.nooffer',
    },
    {
      body: {
        source: 'email', state: 'needs_attention', phase: 'needs_attention',
        provider: 'microsoft', auth_mode: 'microsoft_graph', account: 'maya.chen@outlook.com',
        attention_reason: 'microsoft_sign_in_needed', microsoft_sign_in_offered: true,
        sign_in_custody: { tier: 'hardware', mechanism: 'tpm' },
      },
      key: 'journal.window.sources.email.microsoft.needed.row',
    },
    {
      body: {
        source: 'email', state: 'needs_attention', phase: 'needs_attention',
        provider: 'microsoft', auth_mode: 'microsoft_graph', account: 'maya.chen@outlook.com',
        attention_reason: 'microsoft_sign_in_needed', microsoft_sign_in_offered: true,
        sign_in_custody: { tier: 'memory_only', mechanism: 'ram' },
      },
      key: 'journal.window.sources.email.microsoft.needed.row',
    },
    {
      body: {
        source: 'email', state: 'needs_attention', phase: 'needs_attention',
        provider: 'microsoft', auth_mode: 'microsoft_graph', account: 'maya.chen@outlook.com',
        attention_reason: 'unreachable', microsoft_sign_in_offered: true,
      },
      key: 'journal.window.sources.email.microsoft.row.attention.unreachable',
    },
    {
      body: {
        source: 'email', state: 'needs_attention', phase: 'needs_attention',
        provider: null, auth_mode: 'microsoft_graph', account: 'maya.chen@outlook.com',
        attention_reason: 'password_rejected', microsoft_sign_in_offered: true,
      },
      key: 'journal.window.sources.email.microsoft.row.attention.general',
    },
  ];
  for (const c of cases) {
    const root = render({ clients: ok([]), email: { status: 200, body: c.body } });
    const row = root.querySelector('[data-sync="email"]');
    assert.ok(row.textContent.includes(t(c.key)), 'expected ' + c.key);
  }
});

test('stopped Google mail row offers only available recovery routes', () => {
  const copy = journalContext({}).JournalI18n;
  for (const offered of [true, false]) {
    const body = {
      source: 'email', state: 'needs_attention', phase: 'needs_attention',
      provider: 'gmail', auth_mode: 'gmail_api', account: 'maya.chen@gmail.com',
      attention_reason: 'gmail_sign_in_stopped', connected: true, gmail_sign_in_offered: offered,
    };
    const root = render({ clients: ok([]), email: { status: 200, body } });
    const row = root.querySelector('[data-sync="email"]');
    const key = 'journal.window.sources.email.gmail.stopped.row' + (offered ? '' : '.nooffer');
    assert.ok(row.textContent.includes(copy.render(key)));
  }
});

test('steady email row shows syncing instead of last checked when data.syncing is true', () => {
  const i18n = journalContext({}).JournalI18n;
  const t = (key, args) => i18n.render(key, args || []);
  const baseBody = {
    source: 'email', state: 'on', phase: 'steady',
    provider: 'gmail', auth_mode: 'gmail_api', account: 'maya.chen@gmail.com',
    connected: true,
    accounting: { sent_total: 10, in_journal: 3, removed_by_owner: 0, outside_choice: 7, left_out: { total: 0 } },
    sync: { last_added_at: '2026-04-12T10:00:00Z', last_checked_at: '2026-04-12T10:05:00Z' },
  };
  const checkedPrefix = t('journal.window.sources.syncs.last.checked', [['when', '']]).trim();
  const idleRoot = render({ clients: ok([]), email: { status: 200, body: Object.assign({}, baseBody, { syncing: false }) } });
  const idleRow = idleRoot.querySelector('[data-sync="email"]');
  assert.ok(idleRow.textContent.includes(checkedPrefix), 'idle email row shows last checked');

  const syncingRoot = render({ clients: ok([]), email: { status: 200, body: Object.assign({}, baseBody, { syncing: true }) } });
  const syncingRow = syncingRoot.querySelector('[data-sync="email"]');
  assert.ok(syncingRow.textContent.includes(t('journal.window.sources.syncs.state.syncing')), 'syncing label present');
  assert.ok(!syncingRow.textContent.includes(checkedPrefix), 'last checked omitted while syncing');
});

test('Bluesky pending setup renders setting_up row in syncs band, excludes discovery duplicate, and yields to needs_attention', () => {
  const i18n = journalContext({}).JournalI18n;
  const t = (key, args) => i18n.render(key, args || []);
  const catalogWithAvailableBluesky = {
    status: 200,
    body: {
      version: 1,
      waiting: { repairs_count: 0, staged_reviews: [], active_uploads_count: 0 },
      syncs: [
        {
          slug: 'bluesky',
          name: 'Bluesky',
          description: 'posts',
          icon: 'message-circle',
          status: 'available',
          status_label: 'not connected',
          href: '/app/sources/bluesky',
          synonyms: ['atproto'],
        },
      ],
      categories: [{ slug: 'all', label: 'all' }],
      importers: [],
      devices: [],
      devices_unavailable: false,
      device_sources: [],
    },
  };

  // Baseline control: without pending_setup, available Bluesky lives in discovery and not in syncs.
  const baselineRoot = render({
    clients: ok([]),
    bluesky: { status: 200, body: { accounts: [] } },
    catalog: catalogWithAvailableBluesky,
  });
  const baselineDisc = baselineRoot.querySelector('.sources-discovery');
  assert.notStrictEqual(baselineDisc, null, 'discovery band renders on baseline');
  assert.notStrictEqual(
    baselineDisc.querySelector('[data-discovery-slug="bluesky"]'),
    null,
    'baseline available Bluesky renders inside discovery band',
  );
  assert.strictEqual(baselineRoot.querySelector('[data-sync="bluesky"]'), null, 'available Bluesky hidden from syncs band');

  // Signed-in pending_setup: shown in syncs band with setting_up pill and choose action, omitted from discovery.
  const signedInRoot = render({
    clients: ok([]),
    bluesky: {
      status: 200,
      body: {
        accounts: [],
        pending_setup: {
          attempt_id: 'att-1',
          state: 'signed_in',
          did: 'did:plc:abc',
          handle: 'alice.example',
          pds: 'https://bsky.social',
        },
      },
    },
    catalog: catalogWithAvailableBluesky,
  });
  const signedInRow = signedInRoot.querySelector('[data-sync="bluesky"]');
  assert.notStrictEqual(signedInRow, null, 'Bluesky row shown in syncs band when signed_in pending_setup exists');
  assert.strictEqual(signedInRow.querySelector('.ss-pill').getAttribute('data-state'), 'setting_up');
  assert.ok(signedInRow.textContent.includes(t('journal.window.sources.bluesky.row.setting.up', [['account', '@alice.example']])));
  const chooseAction = signedInRow.querySelector('.sources-sync-action-bluesky');
  assert.strictEqual(chooseAction.getAttribute('href'), '/app/sources/bluesky');
  assert.strictEqual(chooseAction.textContent, t('journal.window.sources.bluesky.row.action.choose'));
  const signedInDisc = signedInRoot.querySelector('.sources-discovery');
  assert.notStrictEqual(signedInDisc, null, 'discovery band still renders');
  assert.strictEqual(signedInDisc.querySelector('[data-discovery-slug="bluesky"]'), null, 'deduped out of discovery');

  // Pending (in-flight loopback) setup: also shown as setting_up in syncs band even while catalog is available.
  const pendingRoot = render({
    clients: ok([]),
    bluesky: {
      status: 200,
      body: {
        accounts: [],
        pending_setup: {
          attempt_id: 'att-2',
          state: 'pending',
          handle: 'alice.bsky.social',
        },
      },
    },
    catalog: catalogWithAvailableBluesky,
  });
  const pendingRow = pendingRoot.querySelector('[data-sync="bluesky"]');
  assert.notStrictEqual(pendingRow, null);
  assert.strictEqual(pendingRow.querySelector('.ss-pill').getAttribute('data-state'), 'setting_up');
  assert.ok(pendingRow.textContent.includes(t('journal.window.sources.bluesky.waiting.body', [['handle', 'alice.bsky.social']])));
  const pendingDisc = pendingRoot.querySelector('.sources-discovery');
  assert.notStrictEqual(pendingDisc, null);
  assert.strictEqual(pendingDisc.querySelector('[data-discovery-slug="bluesky"]'), null);

  // Connected account needing attention still takes priority over pending_setup.
  const attnRoot = render({
    clients: ok([]),
    bluesky: {
      status: 200,
      body: {
        accounts: [
          {
            did: 'did:plc:broken',
            handle: 'broken.example',
            connected: true,
            state: 'needs_attention',
            phase: 'needs_attention',
            error: { code: 'account_unavailable' },
          },
        ],
        pending_setup: {
          attempt_id: 'att-3',
          state: 'signed_in',
          did: 'did:plc:second',
          handle: 'second.example',
        },
      },
    },
    catalog: catalogWithAvailableBluesky,
  });
  const attnRow = attnRoot.querySelector('[data-sync="bluesky"]');
  assert.strictEqual(attnRow.querySelector('.ss-pill').getAttribute('data-state'), 'needs_attention');
});

test('renderLeftOutDisclosure folds stay open across re-renders via opts.openFolds and search input preserves caret selection', () => {
  const { doc, root } = documentFor();
  doc.activeElement = null;
  let selectionRestored = null;
  const origCreate = doc.createElement;
  doc.createElement = (tag) => {
    const el = origCreate(tag);
    el.open = false;
    el.contains = (node) => {
      if (node === el) return true;
      return walk(el, []).includes(node);
    };
    el.focus = () => { doc.activeElement = el; };
    if (String(tag).toLowerCase() === 'input') {
      el.selectionStart = 0;
      el.selectionEnd = 0;
      el.setSelectionRange = (s, e) => {
        el.selectionStart = s;
        el.selectionEnd = e;
        selectionRestored = [s, e];
      };
    }
    return el;
  };
  root.contains = (node) => node === root || walk(root, []).includes(node);
  root.focus = () => { doc.activeElement = root; };

  const opts = { now: NOW, timeZone: ZONE, layout: 'wide', openFolds: new Set() };
  const payload = {
    clients: ok([]),
    email: {
      status: 200,
      body: {
        source: 'email', state: 'on', phase: 'steady', provider: 'gmail', account: 'alex@example.com',
        connected: true, syncing: false,
        scan: { complete: true },
        sync: { active: false, last_added_at: iso(NOW - 10 * MIN) },
        accounting: { sent_total: 20, in_journal: 15, removed_by_owner: 0, outside_choice: 0, left_out: { total: 5, calendar_responses: 5 } },
      },
    },
    catalog: {
      status: 200,
      body: {
        version: 1,
        waiting: { repairs_count: 0, staged_reviews: [], active_uploads_count: 0 },
        syncs: [
          { slug: 'granola', name: 'Granola', description: 'notes', icon: 'file-text', status: 'available', status_label: 'not connected', href: '/app/sources/granola', synonyms: [] },
        ],
        categories: [{ slug: 'all', label: 'all' }],
        importers: [],
        devices: [],
        devices_unavailable: false,
        device_sources: [],
      },
    },
  };
  sources.render(doc, root, payload, opts);
  const fold = root.querySelector('[data-fold-id="left-out-email"]');
  assert.notStrictEqual(fold, null);
  assert.strictEqual(fold.getAttribute('open'), null);
  fold.open = true;
  (fold.listeners.toggle || []).forEach((fn) => fn());
  assert.strictEqual(opts.openFolds.has('email'), true);

  const search = root.querySelector('.sources-discovery-search');
  assert.notStrictEqual(search, null);
  search.focus();
  search.selectionStart = 2;
  search.selectionEnd = 4;

  // Re-render preserves both open fold and search input selection range.
  sources.render(doc, root, payload, opts);
  assert.strictEqual(root.querySelector('[data-fold-id="left-out-email"]').getAttribute('open'), '', 'left-out fold stays open across rerender');
  assert.deepStrictEqual(selectionRestored, [2, 4], 'search input selection range preserved across rerender');
});

test('Plaud pending_setup and Oura setting_up/paused map cleanly in /app/sources/ syncs band', () => {
  const i18n = journalContext({}).JournalI18n;
  const t = (key, args) => i18n.render(key, args || []);
  const root = render({
    clients: ok([]),
    plaud: {
      status: 200,
      body: {
        connected: false,
        enabled: false,
        syncing: false,
        recordings: 0,
        pending_setup: {
          attempt_id: 'plaud-att-1',
          authorize_url: 'https://auth.plaud.test/a',
          redirect_uri: 'http://127.0.0.1:41234/auth/callback',
          mode: 'loopback',
        },
      },
    },
    catalog: {
      status: 200,
      body: {
        version: 1,
        waiting: { repairs_count: 0, staged_reviews: [], active_uploads_count: 0 },
        syncs: [
          { slug: 'plaud', name: 'Plaud', description: 'voice', icon: 'mic', status: 'available', status_label: 'not connected', href: '/app/sources/plaud', synonyms: [] },
          { slug: 'oura', name: 'Oura', description: 'ring', icon: 'activity', status: 'setting_up', status_label: 'setting up', href: '/app/sources/oura', synonyms: [] },
        ],
        categories: [{ slug: 'all', label: 'all' }],
        importers: [],
        devices: [],
        devices_unavailable: false,
        device_sources: [],
      },
    },
  });
  const plaudRow = root.querySelector('[data-sync="plaud"]');
  assert.notStrictEqual(plaudRow, null);
  assert.strictEqual(plaudRow.querySelector('.ss-pill').getAttribute('data-state'), 'setting_up');
  assert.ok(plaudRow.textContent.includes(t('journal.window.settings.plaud.signin.waiting')));
  const ouraRow = root.querySelector('[data-sync="oura"]');
  assert.notStrictEqual(ouraRow, null);
  assert.strictEqual(ouraRow.querySelector('.ss-pill').getAttribute('data-state'), 'setting_up');
  const disc = root.querySelector('.sources-discovery');
  assert.strictEqual(disc.querySelector('[data-discovery-slug="plaud"]'), null, 'setting_up Plaud deduped out of discovery');

  const pausedOuraRoot = render({
    clients: ok([]),
    catalog: {
      status: 200,
      body: {
        version: 1,
        waiting: { repairs_count: 0, staged_reviews: [], active_uploads_count: 0 },
        syncs: [
          { slug: 'oura', name: 'Oura', description: 'ring', icon: 'activity', status: 'paused', status_label: 'paused', href: '/app/sources/oura', synonyms: [] },
        ],
        categories: [{ slug: 'all', label: 'all' }],
        importers: [],
        devices: [],
        devices_unavailable: false,
        device_sources: [],
      },
    },
  });
  assert.strictEqual(pausedOuraRoot.querySelector('[data-sync="oura"]').querySelector('.ss-pill').getAttribute('data-state'), 'paused');

  // Owner B multi-device Plaud row: catalog reports setting_up while /api/plaud omits Owner A's pending_setup.
  const ownerBPlaudRoot = render({
    clients: ok([]),
    plaud: {
      status: 200,
      body: { connected: false, enabled: false, syncing: false, recordings: 0 },
    },
    catalog: {
      status: 200,
      body: {
        version: 1,
        waiting: { repairs_count: 0, staged_reviews: [], active_uploads_count: 0 },
        syncs: [
          { slug: 'plaud', name: 'Plaud', description: 'voice', icon: 'mic', status: 'setting_up', status_label: 'setting up', href: '/app/sources/plaud', synonyms: [] },
        ],
        categories: [{ slug: 'all', label: 'all' }],
        importers: [],
        devices: [],
        devices_unavailable: false,
        device_sources: [],
      },
    },
  });
  const ownerBPlaudRow = ownerBPlaudRoot.querySelector('[data-sync="plaud"]');
  assert.notStrictEqual(ownerBPlaudRow, null, 'multi-device setting_up Plaud renders in syncs band');
  assert.strictEqual(ownerBPlaudRow.querySelector('.ss-pill').getAttribute('data-state'), 'setting_up');
  assert.strictEqual(ownerBPlaudRoot.querySelector('.sources-discovery').querySelector('[data-discovery-slug="plaud"]'), null, 'multi-device setting_up Plaud omitted from discovery');

  // Connected Plaud with active reconnect pending_setup also renders setting_up cleanly.
  const reconnectPlaudRoot = render({
    clients: ok([]),
    plaud: {
      status: 200,
      body: {
        connected: true,
        enabled: true,
        syncing: false,
        recordings: 4,
        pending_setup: {
          attempt_id: 'plaud-reconn-1',
          authorize_url: 'https://auth.plaud.test/reconn',
          redirect_uri: 'http://127.0.0.1:41234/auth/callback',
          mode: 'loopback',
        },
      },
    },
  });
  assert.strictEqual(
    reconnectPlaudRoot.querySelector('[data-sync="plaud"]').querySelector('.ss-pill').getAttribute('data-state'),
    'setting_up',
    'connected Plaud reconnect renders setting_up',
  );
});

test('quiet single-warning rule on Sources: security update pill on affected card only, zero waiting-on-you security banner, F-8 suppression, CLI/peer filter, and declared_quiet visibility', () => {
  const cidFlagged = 'sha256:aaaa111122223333444455556666777788889999aaaabbbbccccddddeeeeffff';
  const cidQuiet = 'sha256:bbbb22223333444455556666777788889999aaaabbbbccccddddeeeeffff1111';
  const cidCli = 'sha256:cccc3333444455556666777788889999aaaabbbbccccddddeeeeffff11112222';
  const cidPeer = 'sha256:dddd444455556666777788889999aaaabbbbccccddddeeeeffff111122223333';
  const cidSuppressed = 'sha256:eeee55556666777788889999aaaabbbbccccddddeeeeffff1111222233334444';
  const root = render(ok([
    client('studio', {
      cid: cidFlagged,
      cid_short: 'aaaa111122223333',
      disambiguated_label: 'studio',
      last_accepted_ingest_at: null,
      capture_state: 'no_capture',
      security_advisory: { version: '2.0.38', fixed_in: '2.0.75', notes: 'https://solstone.app/n' },
      reported: { platform: 'linux', device_type: 'desktop' },
    }),
    client('Declared Phone', {
      cid: cidQuiet,
      cid_short: 'bbbb222233334444',
      disambiguated_label: 'Declared Phone',
      last_accepted_ingest_at: null,
      capture_state: 'no_capture',
      declared_quiet: true,
    }),
    client('solstone-cli', {
      cid: cidCli,
      capture_state: 'no_capture',
      last_accepted_ingest_at: null,
      reported: { app_id: 'solstone', platform: 'cli', device_type: null },
    }),
    client('Other Journal', {
      cid: cidPeer,
      role: 'peer',
      kind: 'peer',
      capture_state: 'no_capture',
      last_accepted_ingest_at: null,
    }),
    client('Suppressed Off Source', {
      cid: cidSuppressed,
      disambiguated_label: 'Suppressed Off Source',
      last_accepted_ingest_at: iso(NOW - 5 * MIN),
      failing: false,
      capture_state: 'active',
      ingest_rejection: { reason_code: 'old_suppressed' },
      source_delivery: { audio: at(NOW - 5 * MIN) },
    }),
  ]));

  // Zero waiting-on-you banner for device security advisory (single warning lives on card only).
  assert.strictEqual(root.querySelector('.sources-waiting'), null, 'Sources must not render a duplicate waiting-on-you security banner');

  // Affected card shows security update needed pill + version line + Device Detail link.
  const secCard = deviceBox(root, 'studio');
  assert.ok(secCard, 'flagged device promoted out of unused fold');
  assert.ok(secCard.querySelector('[data-device-security-pill="true"]'), 'shows security update needed pill');
  assert.ok(secCard.querySelector('[data-device-security-version="true"]').textContent.includes('2.0.38'), 'shows installed version');
  assert.ok(secCard.querySelector('[data-device-security-version="true"]').textContent.includes('2.0.75'), 'shows fixed_in floor');
  assert.strictEqual(secCard.querySelector('.sol-device-card-head').getAttribute('href'), '/app/network/devices/aaaa111122223333');

  // declared_quiet stays visible above fold; CLI no-capture and peer are filtered on Sources.
  assert.ok(deviceBox(root, 'Declared Phone'), 'declared_quiet stays visible above unused fold');
  assert.strictEqual(deviceBox(root, 'solstone-cli'), undefined, 'CLI no-capture filtered on Sources');
  assert.strictEqual(deviceBox(root, 'Other Journal'), undefined, 'peer filtered on Sources');

  // F-8: bare ingest_rejection without failing/degraded/needs_attention does not trigger attention.
  const calmCard = deviceBox(root, 'Suppressed Off Source');
  assert.strictEqual(calmCard.className.includes('is-attention'), false, 'bare ingest_rejection does not mark card as attention');
});

(async () => {
  let passed = 0;
  for (let i = 0; i < tests.length; i += 1) {
    await tests[i][1]();
    passed += 1;
  }
  passed += await require(path.join(__dirname, 'sources_contract_dom.js'))(path.join(__dirname, '..'));
  passed += await require(path.join(__dirname, 'email_source_dom.js'))(path.join(__dirname, '..'));
  passed += await require(path.join(__dirname, 'photos_source_dom.js'))(path.join(__dirname, '..'));
  passed += await require(path.join(__dirname, 'folder_photos_source_dom.js'))(path.join(__dirname, '..'));
  passed += await require(path.join(__dirname, 'granola_source_dom.js'))(path.join(__dirname, '..'));
  passed += await require(path.join(__dirname, 'plaud_source_dom.js'))(path.join(__dirname, '..'));
  passed += await require(path.join(__dirname, 'garmin_source_dom.js'))(path.join(__dirname, '..'));
  passed += await require(path.join(__dirname, 'bluesky_source_dom.js'))(path.join(__dirname, '..'));
  passed += await require('./home_assistant_dom.js')(path.join(__dirname, '..'));
  passed += await require('./lunchmoney_dom.js')(path.join(__dirname, '..'));
  passed += await require(path.join(__dirname, 'oura_source_dom.js'))(path.join(__dirname, '..'));
  console.log('DOM CASES: ' + passed + ' passed');
})().catch((error) => {
  console.error(error);
  process.exit(1);
});
