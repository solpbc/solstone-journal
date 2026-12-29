// SPDX-License-Identifier: AGPL-3.0-only
// Copyright (c) 2026 sol pbc

const assert = require('assert');
const fs = require('fs');
const path = require('path');
const vm = require('vm');
const { journalContext } = require('./journal_catalog_dom.js');
globalThis.JournalI18n = journalContext({}).JournalI18n;
const { addMoves } = require('./view_moves.js');
const { firstReads } = require('./view_needs.js');
globalThis.SolStore = { createAbort: () => new AbortController() };
const items = require(path.join(__dirname, '../assets/items/items.js'));

function matches(node, sel) {
  const both = sel.match(/^(\.[\w-]+)(\[.+\])$/);
  if (both) return matches(node, both[1]) && matches(node, both[2]);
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
    html: '',
    parent: null,
    value: '',
  };
  Object.defineProperty(node, 'textContent', {
    get() {
      return node.text + node.children.map((child) => child.textContent).join('');
    },
    set(value) {
      node.text = value == null ? '' : String(value);
      node.children.forEach((child) => { child.parent = null; });
      node.children = [];
    },
  });
  Object.defineProperty(node, 'innerHTML', {
    get() { return node.html; },
    set(value) { node.html = String(value || ''); },
  });
  node.setAttribute = (key, value) => { node.attrs[key] = String(value); };
  node.removeAttribute = (key) => { delete node.attrs[key]; };
  node.getAttribute = (key) => (Object.prototype.hasOwnProperty.call(node.attrs, key) ? node.attrs[key] : null);
  node.hasAttribute = (key) => Object.prototype.hasOwnProperty.call(node.attrs, key);
  node.appendChild = (child) => {
    if (child.parent) child.parent.children = child.parent.children.filter((c) => c !== child);
    child.parent = node;
    node.children.push(child);
    return child;
  };
  node.remove = () => {
    if (node.parent) node.parent.children = node.parent.children.filter((c) => c !== node);
    node.parent = null;
  };
  node.insertBefore = (child, before) => {
    child.remove();
    child.parent = node;
    node.children.splice(node.children.indexOf(before), 0, child);
    return child;
  };
  node.addEventListener = (type, fn) => { (node.listeners[type] = node.listeners[type] || []).push(fn); };
  node.fire = (type, event) => (node.listeners[type] || []).forEach((fn) => fn(event || { preventDefault() {} }));
  node.click = () => node.fire('click');
  node.querySelectorAll = (sel) => walk(node, []).filter((item) => matches(item, sel));
  node.querySelector = (sel) => node.querySelectorAll(sel)[0] || null;
  return node;
}

const SAMPLE_LIST = {
  kind: 'documents',
  sub: 'all',
  scope: { kind: 'all', id: null, label: 'all', enabled_kinds: null, missing: false },
  scopes: {
    folders: [{ id: 'cedar-1', name: 'Cedar Creek', kinds: ['documents', 'notes', 'photos'], count: 4 }],
    imports: [{ id: '20261201_140000', label: 'report.pdf', source_type: 'document', count: 1 }],
  },
  counts: { documents: 2, notes: 1, transcripts: 1, photos: 1, screenshots: 0 },
  sub_counts: { all: 2, pdf: 1, 'word-other': 1, text: 0 },
  total_all: 5,
  total_matching: 2,
  has_more: false,
  degraded: false,
  items: [
    {
      id: '20261201|laptop_dl|140000_300|doc:0',
      kind: 'documents',
      sub: 'pdf',
      title: 'Trail Map',
      filename: 'maps/trail.pdf',
      source_kind: 'folder',
      source_id: 'cedar-1',
      source_label: 'Cedar Creek',
      day: '20261201',
      time: '14:00',
      stream: 'laptop_dl',
      segment: '140000_300',
      facet: { name: 'work', title: 'Work' },
      format_label: 'PDF',
      pages: 2,
      size_bytes: 2048,
      snippet: 'North loop overview.',
      media_url: null,
      audio_url: null,
      day_href: '/app/memories/20261201?stream=laptop_dl#140000_300/transcript',
    },
    {
      id: '20261201|laptop_dl|140000_300|doc:1',
      kind: 'documents',
      sub: 'word-other',
      title: 'Budget',
      filename: 'finance/budget.docx',
      source_kind: 'folder',
      source_id: 'cedar-1',
      source_label: 'Cedar Creek',
      day: '20261201',
      time: '14:02',
      stream: 'laptop_dl',
      segment: '140000_300',
      facet: null,
      format_label: 'DOCX',
      pages: null,
      size_bytes: 1024,
      snippet: 'Totals.',
      media_url: null,
      audio_url: null,
      day_href: '/app/memories/20261201?stream=laptop_dl#140000_300/transcript',
    },
  ],
};

const SAMPLE_DETAIL = {
  id: '20261201|laptop_dl|140000_300|doc:0',
  kind: 'documents',
  sub: 'pdf',
  title: 'Trail Map',
  filename: 'maps/trail.pdf',
  source_kind: 'folder',
  source_id: 'cedar-1',
  source_label: 'Cedar Creek',
  day: '20261201',
  time: '14:00',
  stream: 'laptop_dl',
  segment: '140000_300',
  facet: { name: 'work', title: 'Work' },
  format_label: 'PDF',
  pages: 2,
  size_bytes: 2048,
  day_href: '/app/memories/20261201?stream=laptop_dl#140000_300/transcript',
  markdown: '# Trail Map\n\n## Page 1\n\nOverview.\n\n## Page 2\n\nDetails.\n',
  turns: [],
  audio_url: null,
  media_url: null,
  caption_markdown: null,
  caption_source: null,
  truncated: false,
  merged_fallback: false,
};

let cases = 0;
let chain = Promise.resolve();
function test(name, fn) {
  chain = chain.then(async () => {
    try {
      await fn();
      cases += 1;
    } catch (error) {
      console.error(`FAILED: ${name}`);
      throw error;
    }
  });
}

function draw(model, extraOpts) {
  const root = make('main');
  const doc = { createElement: make };
  const calls = [];
  const opts = Object.assign({
    setScope: (v) => calls.push(['scope', v]),
    setKind: (v) => calls.push(['kind', v]),
    setSub: (v) => calls.push(['sub', v]),
    setQuery: (v) => calls.push(['q', v]),
    clearFilter: (given) => calls.push(given ? ['clear', given] : ['clear']),
    setDates: (from, to) => calls.push(['dates', from, to]),
    selectItem: (v) => calls.push(['select', v]),
    loadMore: () => calls.push(['more']),
    reload: () => calls.push(['reload']),
    retryItem: () => calls.push(['retryItem']),
  }, extraOpts);
  const readiness = items.render(doc, root, model, opts);
  return { root, calls, readiness };
}

test('URL state parses and serializes defaults cleanly', () => {
  assert.deepStrictEqual(items.stateFromSearch(''), { scope: 'all', kind: null, sub: 'all', q: '', from: '', to: '', item: null });
  assert.deepStrictEqual(
    items.stateFromSearch('?scope=folder:cedar-1&kind=documents&sub=pdf&q=trail'),
    { scope: 'folder:cedar-1', kind: 'documents', sub: 'pdf', q: 'trail', from: '', to: '', item: null },
  );
  assert.deepStrictEqual(
    items.stateFromSearch('?kind=bogus&sub=pdf'),
    { scope: 'all', kind: null, sub: 'all', q: '', from: '', to: '', item: null },
  );
  assert.strictEqual(items.urlFor({ scope: 'all', kind: null, sub: 'all', q: '', from: '', to: '', item: null }), '/app/items/');
  assert.strictEqual(
    items.urlFor({ scope: 'folder:cedar-1', kind: 'notes', sub: 'folders', q: '', from: '', to: '', item: null }),
    '/app/items/?scope=folder%3Acedar-1&kind=notes&sub=folders',
  );
});

test('two-pane render displays kind tabs, sub-tabs, rows, and reader day link', () => {
  const pinOffers = [];
  globalThis.solShellChrome = { mountPinOffer: (host, cfg) => pinOffers.push(cfg.view) };
  globalThis.AppServices = { renderMarkdown: (md) => `<div>${md}</div>` };
  const { root, calls, readiness } = draw({
    state: items.stateFromSearch(''),
    listStatus: 'ready',
    payload: SAMPLE_LIST,
    items: SAMPLE_LIST.items,
    selectedId: SAMPLE_LIST.items[0].id,
    detail: { status: 'ready', id: SAMPLE_DETAIL.id, data: SAMPLE_DETAIL },
  });
  assert.strictEqual(readiness, 'content');
  assert.deepStrictEqual(pinOffers, ['items']);
  const kindTabs = root.querySelectorAll('.items-kind-tab');
  assert.strictEqual(kindTabs.length, 5);
  assert.strictEqual(kindTabs[0].getAttribute('aria-selected'), 'true');
  const subTabs = root.querySelectorAll('.items-sub-tab');
  assert.deepStrictEqual(subTabs.map((b) => b.getAttribute('data-sub')), ['all', 'pdf', 'word-other']);
  const rows = root.querySelectorAll('.items-row');
  assert.strictEqual(rows.length, 2);
  assert.strictEqual(rows[0].getAttribute('aria-selected'), 'true');
  const dayLink = root.querySelector('.items-day-link');
  assert.strictEqual(dayLink.getAttribute('href'), SAMPLE_DETAIL.day_href);

  kindTabs[1].click();
  subTabs[1].click();
  rows[1].click();
  assert.deepStrictEqual(calls, [
    ['kind', 'notes'],
    ['sub', 'pdf'],
    ['select', SAMPLE_LIST.items[1].id],
  ]);
  delete globalThis.solShellChrome;
});

test('chips are left out when they hold nothing or offer no choice', () => {
  const chips = (search, sub, subCounts) => draw({
    state: items.stateFromSearch(search),
    listStatus: 'ready',
    payload: Object.assign({}, SAMPLE_LIST, { sub, sub_counts: subCounts }),
    items: SAMPLE_LIST.items,
    selectedId: null,
    detail: { status: 'idle', id: null, data: null },
  }).root.querySelectorAll('.items-sub-tab').map((b) => b.getAttribute('data-sub'));
  assert.deepStrictEqual(chips('', 'all', { all: 2, pdf: 2, 'word-other': 0, text: 0 }), []);
  assert.deepStrictEqual(chips('', 'all', { all: 3, pdf: 2, 'word-other': 0, text: 1 }), ['all', 'pdf', 'text']);
  // A chip that is selected stays, so there is always a way back to all.
  assert.deepStrictEqual(
    chips('?kind=documents&sub=text', 'text', { all: 2, pdf: 2, 'word-other': 0, text: 0 }),
    ['all', 'pdf', 'text'],
  );
});

test('note rows show one date, and the folder only where two titles match', () => {
  const note = (n, title, filename) => ({
    id: `note:${n}`,
    kind: 'notes',
    title,
    filename,
    source_kind: 'import',
    source_id: '20260530_090000',
    source_label: 'vault · 2026-05-30',
    day: '20260529',
    time: '16:48',
    snippet: '',
  });
  const notes = [
    note(1, 'to do', 'home/garden/list.md'),
    note(2, 'to do', 'home/kitchen/list.md'),
    note(3, 'seed order', 'home/garden/seeds.md'),
  ];
  const { root } = draw({
    state: items.stateFromSearch('?kind=notes'),
    listStatus: 'ready',
    payload: Object.assign({}, SAMPLE_LIST, {
      kind: 'notes',
      scopes: {
        folders: [],
        imports: [{ id: '20260530_090000', label: 'vault · 2026-05-30', source_title: 'vault', has_filename: false, count: 3 }],
      },
    }),
    items: notes,
    selectedId: 'note:1',
    detail: { status: 'ready', id: 'note:1', data: Object.assign({ markdown: 'Water the beans.', turns: [] }, notes[0]) },
  });
  const metas = root.querySelectorAll('.items-row-meta').map((m) => m.textContent);
  assert.deepStrictEqual(metas.map((m) => m.includes('garden')), [true, false, false]);
  assert.deepStrictEqual(metas.map((m) => m.includes('kitchen')), [false, true, false]);
  metas.forEach((m) => assert.ok(m.includes('29') && !m.includes('30'), `only the note's own day: ${m}`));
  const opened = root.querySelector('.items-reader-meta').textContent;
  ['29', '30', 'home/garden/list.md'].forEach((part) => assert.ok(opened.includes(part), opened));
  // The source menu still tells one import from the next by its date.
  assert.ok(root.querySelectorAll('option')[1].textContent.includes('30'));
});

test('an opened transcript reads on the owner clock, with seconds only where lines share a minute', () => {
  const { root } = draw({
    state: items.stateFromSearch('?kind=transcripts'),
    listStatus: 'ready',
    payload: Object.assign({}, SAMPLE_LIST, { kind: 'transcripts' }),
    items: SAMPLE_LIST.items,
    selectedId: 'x',
    detail: {
      status: 'ready',
      id: 'x',
      data: Object.assign({}, SAMPLE_DETAIL, {
        kind: 'transcripts',
        markdown: null,
        turns: [
          { speaker: 'Alex', clock: '14:17:58', time: '14:17:58', text: 'one' },
          { speaker: 'Rosa', clock: '14:17:58', time: '14:17:58', text: 'two' },
          { speaker: 'Alex', clock: '14:17:59', time: '14:17:59', text: 'three' },
          { speaker: 'Rosa', clock: '14:18:03', time: '14:18:03', text: 'four' },
          { speaker: 'Alex', clock: null, time: '00:41', text: 'five' },
        ],
      }),
    },
  });
  const times = root.querySelectorAll('.items-turn').map((turn) => turn.querySelectorAll('span')[1].textContent);
  assert.deepStrictEqual(times, ['2:17\u00a0PM', '2:17\u00a0PM', '2:17:59\u00a0PM', '2:18\u00a0PM', '00:41']);
});

test('a screenshot with no words is named by its time on the owner clock', () => {
  const shot = {
    id: 'shot', kind: 'screenshots', title: '', source_label: 'phone', day: '20261201', time: '14:04', media_url: '/x.png',
  };
  const { root } = draw({
    state: items.stateFromSearch('?kind=screenshots'),
    listStatus: 'ready',
    payload: Object.assign({}, SAMPLE_LIST, { kind: 'screenshots' }),
    items: [shot],
    selectedId: 'shot',
    detail: { status: 'ready', id: 'shot', data: shot },
  });
  const title = root.querySelector('.items-tile-title').textContent;
  assert.ok(title.includes('2:04'), title);
  assert.strictEqual(root.querySelector('.items-reader-title').textContent, title);
  assert.strictEqual(root.querySelector('.items-tile-img').getAttribute('alt'), title);
});

test('folder kind-off empty state distinguishes disabled kinds from enabled empty kinds', () => {
  const kindOff = draw({
    state: items.stateFromSearch('?scope=folder:cedar-1&kind=screenshots'),
    listStatus: 'ready',
    payload: Object.assign({}, SAMPLE_LIST, {
      kind: 'screenshots',
      scope: { kind: 'folder', id: 'cedar-1', label: 'Cedar Creek', enabled_kinds: ['documents', 'notes', 'photos'], missing: false },
      items: [],
    }),
    items: [],
    selectedId: null,
    detail: { status: 'idle', id: null, data: null },
  });
  assert.strictEqual(kindOff.root.querySelector('.items-empty').getAttribute('data-empty-reason'), 'folder-kind-off');

  const kindOn = draw({
    state: items.stateFromSearch('?scope=folder:cedar-1&kind=photos'),
    listStatus: 'ready',
    payload: Object.assign({}, SAMPLE_LIST, {
      kind: 'photos',
      scope: { kind: 'folder', id: 'cedar-1', label: 'Cedar Creek', enabled_kinds: ['documents', 'notes', 'photos'], missing: false },
      items: [],
    }),
    items: [],
    selectedId: null,
    detail: { status: 'idle', id: null, data: null },
  });
  assert.strictEqual(kindOn.root.querySelector('.items-empty').getAttribute('data-empty-reason'), 'scope-kind-empty');
});

test('photos gallery renders tiles and inline inspector with AI caption label and truncation notice', () => {
  const photoItem = {
    id: '20261201|laptop_dl|140000_300|img:photo_aabbccddeeff.jpg',
    kind: 'photos',
    sub: 'folders',
    title: 'bridge.jpg',
    source_label: 'Cedar Creek',
    day: '20261201',
    time: '14:04',
    media_url: '/app/transcripts/api/serve_file/20261201/laptop_dl/140000_300/photo_aabbccddeeff.jpg',
    day_href: '/app/memories/20261201?stream=laptop_dl#140000_300/image',
  };
  const { root } = draw({
    state: items.stateFromSearch('?kind=photos'),
    listStatus: 'ready',
    payload: Object.assign({}, SAMPLE_LIST, { kind: 'photos', degraded: true, items: [photoItem] }),
    items: [photoItem],
    selectedId: photoItem.id,
    detail: {
      status: 'ready',
      id: photoItem.id,
      data: Object.assign({}, photoItem, {
        caption_markdown: 'Wooden footbridge over a creek.',
        caption_source: 'ai_description',
        truncated: true,
        merged_fallback: false,
      }),
    },
  });
  assert.ok(root.querySelector('[data-notice="degraded"]'));
  assert.strictEqual(root.querySelectorAll('.items-tile').length, 1);
  assert.ok(root.querySelector('.items-inspector-img'));
  assert.ok(root.querySelector('.items-caption-label'));
  assert.strictEqual(root.querySelector('.items-day-link').getAttribute('href'), photoItem.day_href);
});

// The view's context as `views.js` and the shared moves give it. `answer(url)`
// returns what a read answers, or throws.
function viewCtx(answer, extra) {
  const go = (url) => { globalThis.location.search = url.includes('?') ? url.slice(url.indexOf('?')) : ''; };
  // The tab's history from the page the view opened on.
  const entries = [`/app/items/${globalThis.location.search}`];
  let at = 0;
  const listeners = [];
  const step = (by) => {
    if (!entries[at + by]) return;
    at += by;
    go(entries[at]);
    listeners.forEach((fn) => fn());
  };
  globalThis.history = { back: () => setImmediate(() => step(-1)), forward: () => setImmediate(() => step(1)) };
  const ctx = Object.assign({
    disposed: false,
    asked: [],
    pushed: [],
    ready: () => {},
    on: (target, type, fn) => { if (type === 'popstate') listeners.push(fn); },
    onReturn: (fn) => { ctx.returned = fn; },
    sameJournal: async () => true,
    entries,
    setTimeout: (fn, ms) => { if (ms < 1000) fn(); return 1; },
    clearTimeout: () => {},
    read: async (url, opts) => {
      ctx.asked.push(url);
      return answer(url, opts);
    },
    history: {
      push: (url) => {
        ctx.pushed.push(url);
        at += 1;
        entries.splice(at, entries.length, url);
        go(url);
      },
      replace: (url) => {
        entries[at] = url;
        go(url);
      },
    },
  }, extra);
  return addMoves(ctx);
}

const isList = (url) => url.startsWith('/app/items/api/list?');
const lost = (outcome) => Object.assign(new Error('no answer'), { outcome: outcome || 'transient' });
globalThis.readOutcome = (error) => error.outcome || 'failed';
const ticks = async () => { for (let i = 0; i < 6; i += 1) await new Promise((r) => setImmediate(r)); };

function page(search) {
  const root = make('main');
  globalThis.document = {
    createElement: make,
    getElementById: (id) => (id === 'items-root' ? root : null),
    activeElement: null,
  };
  globalThis.location = { search: search || '' };
  globalThis.AppServices = { renderMarkdown: (md) => `<p>${md}</p>` };
  return root;
}

test('mounted view loads list then auto-selects first document and handles popstate', async () => {
  const root = page();
  const ready = [];
  const listeners = {};
  const responses = [SAMPLE_LIST, SAMPLE_DETAIL, Object.assign({}, SAMPLE_LIST, { kind: 'notes', items: [] })];
  const ctx = viewCtx(() => responses.shift() || SAMPLE_LIST, {
    ready: (r) => ready.push(r),
    on: (target, type, fn) => { listeners[type] = fn; },
  });
  const { asked, pushed } = ctx;
  items.mount(ctx);
  for (let i = 0; i < 6; i += 1) await new Promise((r) => setImmediate(r));
  assert.strictEqual(asked.length, 2);
  assert.ok(asked[0].startsWith('/app/items/api/list?'));
  assert.ok(asked[1].startsWith('/app/items/api/item?id='));
  assert.deepStrictEqual(ready, ['content']);

  root.querySelector('[data-kind="notes"]').click();
  for (let i = 0; i < 6; i += 1) await new Promise((r) => setImmediate(r));
  assert.strictEqual(pushed[0], '/app/items/?kind=notes');
  assert.strictEqual(asked.length, 3);

  globalThis.location.search = '';
  listeners.popstate();
  await ticks();
  assert.strictEqual(pushed.length, 1, 'going back adds no entry');
  assert.strictEqual(root.querySelectorAll('.items-row').length, 2, 'going back draws the list it went back to');
});

test('narrow viewport skips auto-select, keeps close reachable on loading/error, and cancels in-flight detail on close', async () => {
  const prevMatchMedia = globalThis.matchMedia;
  globalThis.matchMedia = (q) => ({ matches: q === '(max-width: 820px)' || q === '(max-width: 640px)' });
  const root = page();
  let resolveSlowDetail = null;
  let detailAttempt = 0;
  const ctx = viewCtx((url) => {
    if (isList(url)) return SAMPLE_LIST;
    detailAttempt += 1;
    if (detailAttempt === 1) return new Promise((resolve) => { resolveSlowDetail = () => resolve(SAMPLE_DETAIL); });
    throw lost('failed');
  });
  const { asked } = ctx;

  try {
    items.mount(ctx);
    for (let i = 0; i < 6; i += 1) await new Promise((r) => setImmediate(r));
    assert.strictEqual(asked.length, 1, 'narrow viewport fetches list without auto-selecting first item');
    assert.strictEqual(root.querySelector('.items-split').getAttribute('data-has-selection'), 'false');

    // Open first item -> enters loading state with reachable close button.
    root.querySelectorAll('.items-row')[0].click();
    assert.strictEqual(root.querySelector('.items-split').getAttribute('data-has-selection'), 'true');
    const loadingClose = root.querySelector('.items-reader-close');
    assert.ok(loadingClose, 'close control renders while item detail is loading');

    // Closing while loading returns to list and ignores the late response.
    loadingClose.click();
    assert.strictEqual(root.querySelector('.items-split').getAttribute('data-has-selection'), 'false');
    resolveSlowDetail();
    for (let i = 0; i < 6; i += 1) await new Promise((r) => setImmediate(r));
    assert.strictEqual(root.querySelector('.items-split').getAttribute('data-has-selection'), 'false');
    assert.strictEqual(root.querySelector('.items-reader-title'), null, 'stale detail response does not overwrite closed reader');

    // Opening second item -> fails with 500 -> error state keeps close reachable.
    root.querySelectorAll('.items-row')[1].click();
    for (let i = 0; i < 6; i += 1) await new Promise((r) => setImmediate(r));
    assert.strictEqual(root.querySelector('.items-split').getAttribute('data-has-selection'), 'true');
    const errorClose = root.querySelector('.items-reader-close');
    assert.ok(errorClose, 'close control renders when item detail fetch fails');
    errorClose.click();
    assert.strictEqual(root.querySelector('.items-split').getAttribute('data-has-selection'), 'false');
  } finally {
    if (prevMatchMedia === undefined) delete globalThis.matchMedia;
    else globalThis.matchMedia = prevMatchMedia;
  }
});

test('the filter button shows its state, and a new drawing keeps the focus', async () => {
  const root = make('main');
  const doc = {
    getElementById: (id) => (id === 'items-root' ? root : null),
    activeElement: null,
  };
  // Focus as a browser has it: a control that is gone or out of sight can't take it.
  const attached = (node) => node === root || Boolean(node.parent && attached(node.parent));
  let narrow = false;
  doc.createElement = (tag) => {
    const node = make(tag);
    node.focus = () => {
      const inFilters = ['items-scope', 'items-filter'].includes(node.attrs.id);
      const open = root.querySelector('#items-controls');
      if (!attached(node) || (inFilters && narrow && open.attrs['data-open'] !== 'true')) return;
      doc.activeElement = node;
    };
    return node;
  };
  globalThis.document = doc;
  globalThis.location = { search: '?q=trail' };
  const lists = [];
  let page = SAMPLE_LIST;
  items.mount(viewCtx((url) => {
    if (isList(url)) lists.push(url);
    return isList(url) ? page : SAMPLE_DETAIL;
  }));
  const focusIs = (node, why) => assert.ok(
    node && doc.activeElement === node,
    `${why || 'focus'}: ${JSON.stringify(doc.activeElement && doc.activeElement.attrs)}`,
  );
  const settle = async () => { for (let i = 0; i < 6; i += 1) await new Promise((r) => setImmediate(r)); };
  await settle();
  const toggle = () => root.querySelector('.items-filters-toggle');
  assert.strictEqual(toggle().getAttribute('data-on'), 'true', 'a text filter in the address shows on the button');
  assert.strictEqual(toggle().getAttribute('aria-expanded'), 'false');
  toggle().click();
  assert.strictEqual(toggle().getAttribute('aria-expanded'), 'true');
  assert.strictEqual(root.querySelector('#items-controls').getAttribute('data-open'), 'true');

  const press = async (sel) => {
    const node = root.querySelector(sel);
    node.focus();
    node.click();
    await settle();
  };
  await press('[data-kind="notes"]');
  focusIs(root.querySelector('[data-kind="notes"]'));
  assert.strictEqual(root.querySelector('#items-controls').getAttribute('data-open'), 'true', 'open filters stay open');

  // The chip that was pressed is gone once nothing is in its row.
  await press('[data-kind="documents"]');
  page = Object.assign({}, SAMPLE_LIST, { sub: 'all', sub_counts: { all: 1, pdf: 1, 'word-other': 0, text: 0 } });
  await press('[data-sub="pdf"]');
  assert.strictEqual(root.querySelector('[data-sub="pdf"]'), null);
  focusIs(root.querySelector('[data-kind="documents"]'));

  // A space typed before the next word is still there when the list is drawn.
  const field = root.querySelector('#items-filter');
  field.focus();
  Object.assign(field, { value: 'fern ', selectionStart: 5, selectionEnd: 5 });
  field.fire('input');
  await settle();
  assert.ok(root.querySelector('#items-filter') !== field);
  assert.strictEqual(root.querySelector('#items-filter').value, 'fern ');

  // Clearing takes its own button away, and the filters may be out of sight.
  page = Object.assign({}, SAMPLE_LIST, { items: [], total_matching: 0 });
  root.querySelector('#items-filter').value = 'fern';
  root.querySelector('#items-filter').fire('input');
  await settle();
  toggle().click();
  narrow = true;
  page = SAMPLE_LIST;
  await press('[data-focus-key="clear"]');
  assert.strictEqual(lists[lists.length - 1].includes('q='), false);
  focusIs(toggle());
  assert.strictEqual(toggle().getAttribute('data-on'), 'false');
});

test('a list read that gets no answer leaves the list drawn, and is asked again on the return', async () => {
  const root = page();
  let answer = () => SAMPLE_LIST;
  const ctx = viewCtx((url) => (isList(url) ? answer() : SAMPLE_DETAIL));
  items.mount(ctx);
  await ticks();
  const type = async (text) => {
    root.querySelector('#items-filter').value = text;
    root.querySelector('#items-filter').fire('input');
    await ticks();
  };
  answer = () => { throw lost(); };
  await type('trail');
  assert.strictEqual(root.querySelectorAll('.items-row').length, 2, 'the list stays');
  assert.ok(root.querySelector('.items-error'), 'and says it could not be read');
  assert.strictEqual(root.querySelector('#items-filter').getAttribute('value') || root.querySelector('#items-filter').value, 'trail');
  assert.ok(globalThis.location.search.includes('q=trail'));

  answer = () => Object.assign({}, SAMPLE_LIST, { items: SAMPLE_LIST.items.slice(0, 1), total_matching: 1 });
  const before = ctx.asked.filter(isList).length;
  ctx.returned();
  await ticks();
  assert.strictEqual(ctx.asked.filter(isList).length, before + 1, 'one read on the return');
  assert.ok(ctx.asked.filter(isList).pop().includes('q=trail'));
  assert.strictEqual(root.querySelector('.items-error'), null);
  assert.strictEqual(root.querySelectorAll('.items-row').length, 1);
  ctx.returned();
  await ticks();
  assert.strictEqual(ctx.asked.filter(isList).length, before + 1, 'nothing to ask again once all is read');

  answer = () => { throw lost('denied'); };
  await type('map');
  assert.strictEqual(root.querySelectorAll('.items-row').length, 0, 'a refusal leaves nothing drawn');
  assert.strictEqual(root.querySelector('.items-reader-title'), null);
});

test('typing dims the list at once, and each new word cuts off the read before it', async () => {
  const root = page();
  const timers = [];
  const reads = [];
  const ctx = viewCtx((url, opts) => {
    if (!isList(url)) return SAMPLE_DETAIL;
    if (!url.includes('q=')) return SAMPLE_LIST;
    return new Promise((resolve, reject) => {
      reads.push({ url, fresh: opts.fresh, signal: opts.signal, answer: () => resolve(SAMPLE_LIST) });
      opts.signal.addEventListener('abort', () => reject(new DOMException('cut', 'AbortError')));
    });
  }, {
    setTimeout: (fn, ms) => { timers.push({ fn, ms, on: true }); return timers.length; },
    clearTimeout: (id) => { timers[id - 1].on = false; },
  });
  items.mount(ctx);
  await ticks();
  const dimmed = () => {
    const busy = root.querySelector('.items-list-col').getAttribute('aria-busy') === 'true';
    assert.strictEqual(root.hasAttribute('data-stale'), busy, 'what is seen is also said');
    return busy;
  };
  const pause = async () => {
    const typing = timers.filter((timer) => timer.on && timer.ms === 160);
    typing.forEach((timer) => { timer.on = false; timer.fn(); });
    await ticks();
  };
  const type = (text) => {
    root.querySelector('#items-filter').value = text;
    root.querySelector('#items-filter').fire('input');
  };
  assert.strictEqual(dimmed(), false);

  type('trail');
  assert.strictEqual(dimmed(), true, 'before anything is asked');
  assert.strictEqual(reads.length, 0);
  await pause();
  assert.strictEqual(dimmed(), true);
  assert.strictEqual(reads.length, 1);

  type('trails');
  await pause();
  assert.strictEqual(reads[0].signal.aborted, true, 'the read for the word before is cut off');
  assert.strictEqual(root.querySelector('.items-error'), null, 'which is not a failure');
  assert.strictEqual(dimmed(), true);

  // The same words again: the read that was cut off can't answer for them.
  type('trail');
  type('trails');
  await pause();
  assert.strictEqual(reads.length, 3);
  assert.strictEqual(reads[2].fresh, true);
  reads[2].answer();
  await ticks();
  assert.strictEqual(dimmed(), false);
  assert.strictEqual(root.querySelectorAll('.items-row').length, 2);
  assert.strictEqual(root.querySelector('.items-error'), null);
});

test('words a move cut the read for are read again, not shared with it', async () => {
  const root = page();
  const timers = [];
  const out = [];
  // The page's own reads, which share an answer that is still on its way.
  const window = {
    location: new URL('https://journal.example/app/items/'),
    apiJson: (url, opts) => new Promise((resolve, reject) => {
      out.push({ url, resolve, signal: opts.signal });
      opts.signal.addEventListener('abort', () => reject(new DOMException('cut', 'AbortError')));
      if (!isList(url)) resolve(SAMPLE_DETAIL);
      else if (!url.includes('q=')) resolve(SAMPLE_LIST);
    }),
  };
  vm.runInNewContext(fs.readFileSync(path.join(__dirname, '../assets/static/store.js'), 'utf8'), {
    window, URL, Map, Object, Promise, AbortController, AbortSignal, DOMException,
  });
  const scope = window.SolStore.scope(new AbortController().signal);
  const moves = [];
  const ctx = viewCtx(() => SAMPLE_LIST, {
    read: (url, opts) => scope.read(url, opts),
    setTimeout: (fn, ms) => { timers.push({ fn, ms, on: true }); return timers.length; },
    clearTimeout: (id) => { timers[id - 1].on = false; },
  });
  const { move } = ctx;
  ctx.move = (url, opts, handler) => move(url, opts, (step) => handler({
    commit: () => step.commit(),
    read: () => new Promise((resolve) => { moves.push(() => resolve(SAMPLE_LIST)); }),
  }));
  items.mount(ctx);
  await ticks();
  const type = async (text) => {
    root.querySelector('#items-filter').value = text;
    root.querySelector('#items-filter').fire('input');
    timers.filter((timer) => timer.on && timer.ms === 160).forEach((timer) => { timer.on = false; timer.fn(); });
    await ticks();
  };
  const reads = () => out.filter((read) => read.url.includes('q=trails'));

  root.querySelectorAll('.items-row')[1].click();
  await type('trail');
  globalThis.history.back();
  await ticks();
  assert.strictEqual(moves.length, 1, 'going back is still being read');
  await type('trails');
  assert.strictEqual(reads().length, 1);
  moves[0]();
  await ticks();
  assert.strictEqual(reads()[0].signal.aborted, true);
  assert.strictEqual(reads().length, 2, 'the words are asked for again');
  assert.strictEqual(root.querySelector('.items-error'), null);
  reads()[1].resolve(SAMPLE_LIST);
  await ticks();
  assert.strictEqual(root.querySelector('.items-error'), null);
  assert.strictEqual(root.hasAttribute('data-stale'), false);
});

test('the first and last day stay in the address, on every tab, until they are cleared', async () => {
  const root = page('?q=trail');
  const ctx = viewCtx((url) => (isList(url) ? Object.assign({}, SAMPLE_LIST, { kind: new URLSearchParams(url.split('?')[1]).get('kind') || 'documents' }) : SAMPLE_DETAIL));
  items.mount(ctx);
  await ticks();
  const field = (name) => root.querySelector(`#items-${name}`);
  const lists = () => ctx.asked.filter(isList).map((url) => new URLSearchParams(url.split('?')[1]));
  const days = (asked) => [asked.get('day_from'), asked.get('day_to')];
  const pick = async (name, value) => {
    field(name).value = value;
    field(name).fire('change');
    await ticks();
  };
  const from = field('from');

  // A year half typed asks for nothing.
  await pick('from', '0202-12-01');
  assert.strictEqual(lists().length, 1);
  await pick('from', '2026-12-01');
  await pick('to', '2026-12-05');
  assert.deepStrictEqual(days(lists().at(-1)), ['20261201', '20261205']);
  const address = new URLSearchParams(globalThis.location.search);
  assert.deepStrictEqual(['q', 'from', 'to'].map((name) => address.get(name)), ['trail', '2026-12-01', '2026-12-05']);
  // A calendar open on the field would close if the field were drawn anew.
  assert.strictEqual(field('from'), from);
  assert.strictEqual(root.querySelector('.items-filters-toggle').getAttribute('data-on'), 'true');

  root.querySelector('[data-kind="photos"]').click();
  await ticks();
  assert.deepStrictEqual(days(lists().at(-1)), ['20261201', '20261205']);
  assert.strictEqual(lists().at(-1).get('kind'), 'photos');

  // The wrong way round is said, and the list stays on the days before.
  const asked = lists().length;
  await pick('to', '2026-11-20');
  assert.ok(root.querySelector('.items-dates-error'));
  assert.strictEqual(lists().length, asked);
  await pick('to', '');
  assert.strictEqual(root.querySelector('.items-dates-error'), null);
  assert.deepStrictEqual(days(lists().at(-1)), ['20261201', null]);

  // Going back to other days shows them in the field too, though it has the focus.
  globalThis.document.activeElement = field('to');
  globalThis.history.back();
  await ticks();
  assert.strictEqual(field('to').value, '2026-12-05');
});

test('a list that arrives while a date is typed leaves the date alone', async () => {
  const root = page('?from=2026-12-01');
  let release = null;
  const ctx = viewCtx((url) => (isList(url) ? new Promise((resolve) => { release = () => resolve(SAMPLE_LIST); }) : SAMPLE_DETAIL));
  items.mount(ctx);
  await ticks();
  release();
  await ticks();
  const field = root.querySelector('#items-from');
  globalThis.document.activeElement = field;
  const type = async (value) => {
    field.value = value;
    field.fire('change');
    await ticks();
  };
  await type('2026-11-01');
  const read = release;
  await type('0002-11-01');
  read();
  await ticks();
  assert.strictEqual(field.value, '0002-11-01');
  assert.ok(root.querySelector('#items-from') === field);
});

test('days with nothing in them can be cleared, and are not taken for an empty journal', () => {
  const none = { counts: { documents: 0 }, sub_counts: {}, total_all: 0, total_matching: 0, items: [] };
  const { root, calls } = draw({
    state: items.stateFromSearch('?from=2026-01-01&to=2026-01-02'),
    listStatus: 'ready',
    payload: Object.assign({}, SAMPLE_LIST, none),
    items: [],
  });
  root.querySelector('[data-focus-key="clear"]').click();
  assert.deepStrictEqual(calls, [['clear', { dates: true }]]);
  assert.strictEqual(root.querySelector('.items-action-link'), null);
});

test('a list that could not be read in full names the days, while they are few', () => {
  const said = (days) => draw({
    state: items.stateFromSearch(''),
    listStatus: 'ready',
    payload: Object.assign({}, SAMPLE_LIST, { degraded: true, degraded_days: days }),
    items: SAMPLE_LIST.items,
    detail: { status: 'idle', id: null, data: null },
  }).root.querySelector('[data-notice="degraded"]').textContent;
  const general = said([]);
  assert.ok(said(['20261205']).includes('5') && said(['20261205']) !== general);
  assert.strictEqual(said(['20261205', '20261204', '20261203', '20261202']), general);
});

test('a first list that failed and is then read reports itself as content', async () => {
  const root = page();
  let answer = () => { throw lost('failed'); };
  const ready = [];
  const ctx = viewCtx((url) => (isList(url) ? answer() : SAMPLE_DETAIL), { ready: (state) => ready.push(state) });
  items.mount(ctx);
  await ticks();
  assert.deepStrictEqual(ready, ['error']);
  answer = () => SAMPLE_LIST;
  root.querySelector('[data-focus-key="retry"]').click();
  await ticks();
  assert.strictEqual(root.querySelectorAll('.items-row').length, 2);
  assert.deepStrictEqual(ready, ['error', 'content'], 'so a return no longer opens it afresh');
});

test('a first list that never came leaves the filter to change or clear, and the error to open', async () => {
  for (const clears of [false, true]) {
    const root = page('?q=trail');
    const failure = lost();
    const lists = [];
    let answer = () => { throw failure; };
    globalThis.SurfaceState = { errorDetail: (error) => (error === failure ? '<details>what is known of it</details>' : '') };
    items.mount(viewCtx((url) => {
      if (!isList(url)) return SAMPLE_DETAIL;
      lists.push(url);
      return answer();
    }));
    await ticks();
    const field = () => root.querySelector('#items-filter');
    assert.strictEqual(field().value, 'trail');
    assert.ok(root.querySelector('.items-error-detail').innerHTML.includes('what is known of it'));
    let arrive;
    answer = () => new Promise((resolve) => { arrive = () => resolve(SAMPLE_LIST); });
    if (clears) root.querySelector('[data-focus-key="clear"]').click();
    else {
      field().value = 'creek';
      field().fire('input');
    }
    await ticks();
    assert.strictEqual(new URLSearchParams(lists.at(-1).split('?')[1]).get('q'), clears ? null : 'creek');
    assert.strictEqual(root.querySelector('.items-error'), null);
    assert.strictEqual(field().value, clears ? '' : 'creek', 'still there to type in while the list is read');
    arrive();
    await ticks();
    assert.strictEqual(root.querySelectorAll('.items-row').length, 2);
    assert.strictEqual(root.querySelectorAll('#items-filter').length, 1);
  }
  delete globalThis.SurfaceState;
});

test('after a first failure, edit both dates or clear the days and words together', async () => {
  for (const words of ['', '&q=trail']) {
    const root = page('?kind=documents&scope=folder:cedar&from=2026-12-01&to=2026-12-05' + words);
    let ready = false;
    const ctx = viewCtx((url) => {
      if (!isList(url)) return SAMPLE_DETAIL;
      if (!ready) throw lost();
      return SAMPLE_LIST;
    });
    items.mount(ctx);
    await ticks();
    const from = root.querySelector('#items-from');
    const to = root.querySelector('#items-to');
    assert.strictEqual(root.querySelector('#items-controls').getAttribute('data-open'), 'true');
    assert.strictEqual(from.value, '2026-12-01');
    assert.strictEqual(to.value, '2026-12-05');
    const lists = () => ctx.asked.filter(isList).map((url) => new URLSearchParams(url.split('?')[1]));
    to.value = '2026-11-30';
    to.fire('change');
    await ticks();
    assert.strictEqual(lists().length, 1);
    assert.ok(root.querySelector('.items-dates-error'));
    assert.strictEqual(root.querySelector('#items-to').value, '2026-11-30');
    from.value = '2026-11-28';
    from.fire('change');
    await ticks();
    assert.strictEqual(root.querySelector('.items-dates-error'), null);
    root.querySelector('[data-focus-key="retry"]').click();
    await ticks();
    assert.strictEqual(lists().length, 3);
    for (const request of lists().slice(1)) {
      assert.strictEqual(request.get('day_from'), '20261128');
      assert.strictEqual(request.get('day_to'), '20261130');
    }
    ready = true;
    root.querySelector('[data-focus-key="clear"]').click();
    await ticks();
    for (const params of [lists().at(-1), new URLSearchParams(globalThis.location.search)]) {
      assert.strictEqual(params.get('scope'), 'folder:cedar');
      assert.strictEqual(params.get('kind'), 'documents');
      for (const key of ['from', 'to', 'day_from', 'day_to', 'q']) assert.ok(!params.has(key));
    }
    assert.strictEqual(root.querySelector('#items-from'), from);
    assert.strictEqual(from.value, '');
    assert.strictEqual(to.value, '');
    assert.strictEqual(root.querySelectorAll('.items-row').length, 2);
  }
});

test('a move that is cancelled or fails changes nothing, and typed text is still looked for', async () => {
  const root = page();
  let answer = () => SAMPLE_LIST;
  const timers = [];
  const ctx = viewCtx((url) => (isList(url) ? answer() : SAMPLE_DETAIL), {
    setTimeout: (fn, ms) => { timers.push({ fn, ms, on: true }); return timers.length; },
    clearTimeout: (id) => { timers[id - 1].on = false; },
  });
  items.mount(ctx);
  await ticks();
  const shown = () => root.querySelector('[data-kind="documents"]').getAttribute('aria-selected');

  let late;
  answer = () => new Promise((resolve) => { late = () => resolve(Object.assign({}, SAMPLE_LIST, { kind: 'notes', items: [] })); });
  root.querySelector('[data-kind="notes"]').click();
  await ticks();
  assert.strictEqual(root.querySelectorAll('.items-row').length, 2, 'the list stays while the next is read');
  ctx.cancelMove();
  late();
  await ticks();
  assert.strictEqual(shown(), 'true');
  assert.strictEqual(root.querySelectorAll('.items-row').length, 2);
  assert.deepStrictEqual(ctx.pushed, []);

  answer = () => { throw lost('failed'); };
  root.querySelector('#items-filter').value = 'trail';
  root.querySelector('#items-filter').fire('input');
  const { length } = ctx.asked;
  root.querySelector('[data-kind="notes"]').click();
  // The move's own read fails; the filter's, asked after it, is answered.
  for (let i = 0; ctx.asked.length === length && i < 10; i += 1) await Promise.resolve();
  answer = () => SAMPLE_LIST;
  await ticks();
  assert.strictEqual(shown(), 'true');
  assert.deepStrictEqual(ctx.pushed, []);
  assert.ok(globalThis.location.search.includes('q=trail'), 'what was typed is still looked for');
  assert.strictEqual(timers.filter((timer) => timer.on && timer.ms === 160).length, 0);
});

test('words typed while another tab is being read are looked for in the tab that opens', async () => {
  const root = page();
  let late = null;
  const ctx = viewCtx((url) => {
    if (!isList(url)) return SAMPLE_DETAIL;
    if (!url.includes('kind=notes')) return SAMPLE_LIST;
    const notes = Object.assign({}, SAMPLE_LIST, { kind: 'notes' });
    return url.includes('q=trail') ? notes : new Promise((resolve) => { late = () => resolve(notes); });
  });
  items.mount(ctx);
  await ticks();
  root.querySelector('[data-kind="notes"]').click();
  await ticks();
  root.querySelector('#items-filter').value = 'trail';
  root.querySelector('#items-filter').fire('input');
  await ticks();
  late();
  await ticks();
  assert.strictEqual(root.querySelector('[data-kind="notes"]').getAttribute('aria-selected'), 'true');
  assert.strictEqual(root.querySelector('#items-filter').value, 'trail');
  const asked = ctx.asked.filter(isList).at(-1);
  assert.ok(asked.includes('kind=notes') && asked.includes('q=trail'), asked);
  assert.ok(globalThis.location.search.includes('kind=notes') && globalThis.location.search.includes('q=trail'));
});

test('a page of more that arrives after the list has changed is left out', async () => {
  const root = page();
  const more = Object.assign({}, SAMPLE_LIST, { has_more: true, total_matching: 4 });
  let late = null;
  const ctx = viewCtx((url) => {
    if (!isList(url)) return SAMPLE_DETAIL;
    if (url.includes('offset=')) return new Promise((resolve) => { late = () => resolve(more); });
    return url.includes('kind=notes') ? Object.assign({}, SAMPLE_LIST, { kind: 'notes' }) : more;
  });
  items.mount(ctx);
  await ticks();
  root.querySelector('.items-more-btn').click();
  root.querySelector('[data-kind="notes"]').click();
  await ticks();
  late();
  await ticks();
  assert.strictEqual(root.querySelector('[data-kind="notes"]').getAttribute('aria-selected'), 'true');
  assert.strictEqual(root.querySelectorAll('.items-row').length, 2);
});

const PHOTOS = Object.assign({}, SAMPLE_LIST, {
  kind: 'photos',
  sub_counts: { all: 4, devices: 4, folders: 0, imported: 0 },
  total_matching: 4,
  has_more: true,
  items: ['ridge', 'creek'].map((name) => ({
    id: name, kind: 'photos', sub: 'devices', title: name, source_kind: 'device', source_label: 'Photos', day: '20261201', time: '14:04', media_url: `/${name}.jpg`,
  })),
});
// What the journal answers from the last of those on.
const MORE_PHOTOS = Object.assign({}, PHOTOS, {
  has_more: false,
  offset: 1,
  items: ['creek', 'meadow', 'summit'].map((name) => Object.assign({}, PHOTOS.items[0], { id: name, title: name })),
});

// The photos tab with its second page loaded and the page scrolled down.
async function photosPage(search) {
  const root = page(search);
  const seen = { focused: [], scrolled: [] };
  const { createElement } = globalThis.document;
  globalThis.document.createElement = (tag) => {
    const node = createElement(tag);
    node.focus = () => seen.focused.push(node.getAttribute('data-item-id'));
    return node;
  };
  globalThis.scrollTo = (_, y) => seen.scrolled.push(y);
  const ctx = viewCtx((url) => {
    if (isList(url)) return url.includes('offset=') ? MORE_PHOTOS : PHOTOS;
    return Object.assign({}, PHOTOS.items[0], { id: new URL(url, 'https://journal.example').searchParams.get('id') });
  });
  items.mount(ctx);
  await ticks();
  root.querySelector('.items-more-btn').click();
  await ticks();
  const tile = (id) => root.querySelector(`[data-item-id="${id}"]`);
  return { root, ctx, seen, tile, lists: () => ctx.asked.filter(isList).length };
}

test('closing a photo and going back both return to it in the list as it was', async () => {
  for (const leave of ['close', 'back']) {
    globalThis.scrollY = 2400;
    const { root, ctx, seen, tile, lists } = await photosPage('?kind=photos');
    const read = lists();
    tile('summit').click();
    await ticks();
    assert.strictEqual(ctx.entries.length, 2, 'opening is one step');
    assert.ok(globalThis.location.search.includes('item=summit'));
    assert.ok(root.querySelector('.items-inspector'));

    globalThis.scrollY = 0;
    if (leave === 'close') root.querySelector('.items-inspector').querySelector('.items-btn').click();
    else globalThis.history.back();
    await ticks();
    assert.ok(!root.querySelector('.items-inspector'), leave);
    assert.strictEqual(globalThis.location.search, '?kind=photos', leave);
    assert.strictEqual(root.querySelectorAll('.items-tile').length, 4, 'all that was loaded is still there');
    assert.strictEqual(lists(), read, 'the list is not read again');
    assert.deepStrictEqual(seen.scrolled, [2400], leave);
    assert.deepStrictEqual(seen.focused, ['summit'], leave);

    globalThis.history.forward();
    await ticks();
    assert.ok(root.querySelector('.items-inspector'), 'forward opens it again');
    globalThis.history.back();
    await ticks();
    assert.ok(!root.querySelector('.items-inspector'));
  }
  delete globalThis.scrollY;
  delete globalThis.scrollTo;
});

test('a step to an item reads it once the journal has said it is still this one, and not when it is another', async () => {
  for (const same of [true, false]) {
    const { root, ctx, tile } = await photosPage('?kind=photos');
    tile('summit').click();
    await ticks();
    tile('ridge').click();
    await ticks();
    globalThis.history.back();
    await ticks();
    let say = null;
    ctx.sameJournal = () => new Promise((done) => { say = done; });
    ctx.entries[1] = ctx.entries[1].replace('ridge', 'summit');
    const read = () => ctx.asked.filter((url) => url.startsWith('/app/items/api/item?')).length;
    const before = read();
    globalThis.history.forward();
    await ticks();
    assert.ok(root.querySelector('.items-inspector'), 'it opens at once');
    assert.strictEqual(read(), before, 'and asks for nothing yet');
    say(same);
    await ticks();
    assert.strictEqual(read(), before + (same ? 1 : 0));
    if (same) continue;
    ctx.returned();
    await ticks();
    assert.strictEqual(read(), before, 'the link coming back asks nothing by itself');
    root.querySelector('.items-inspector').querySelector('.items-state-actions').querySelector('.items-btn').click();
    await ticks();
    assert.strictEqual(read(), before, 'a press asks who answers again');
    say(true);
    await ticks();
    assert.strictEqual(read(), before + 1);
  }
});

test('a step back to the list beside its reader waits for the journal before it reads the first item', async () => {
  const root = page('?kind=documents');
  const ctx = viewCtx(deepAnswer);
  items.mount(ctx);
  await ticks();
  root.querySelector('[data-item-id="doc-3"]').click();
  await ticks();
  let say = null;
  ctx.sameJournal = () => new Promise((done) => { say = done; });
  const read = () => ctx.asked.filter((url) => url.startsWith('/app/items/api/item?')).length;
  const before = read();
  globalThis.history.back();
  await ticks();
  assert.ok(say, 'it asks who answers');
  assert.strictEqual(read(), before);
  say(true);
  await ticks();
  assert.strictEqual(read(), before + 1);
});

test('closing an item before the journal has said who it is reads the first one only after that', async () => {
  const root = page('?kind=documents');
  const ctx = viewCtx(deepAnswer);
  items.mount(ctx);
  await ticks();
  root.querySelector('[data-item-id="doc-3"]').click();
  await ticks();
  globalThis.history.back();
  await ticks();
  const says = [];
  ctx.sameJournal = () => new Promise((done) => { says.push(done); });
  const read = () => ctx.asked.filter((url) => url.startsWith('/app/items/api/item?')).length;
  const before = read();
  globalThis.history.forward();
  await ticks();
  root.querySelector('.items-reader-close').click();
  await ticks();
  assert.strictEqual(says.length, 2, 'control: both were waiting');
  assert.strictEqual(read(), before);
  for (const say of says) say(true);
  await ticks();
  assert.strictEqual(read(), before + 1);
});

test('going from one open photo to another is no extra step back', async () => {
  const { root, ctx, seen, tile } = await photosPage('?kind=photos');
  tile('ridge').click();
  await ticks();
  tile('meadow').click();
  await ticks();
  assert.strictEqual(tile('meadow').getAttribute('aria-selected'), 'true');
  assert.strictEqual(ctx.entries.length, 2);
  globalThis.history.back();
  await ticks();
  assert.ok(!root.querySelector('.items-inspector'));
  assert.deepStrictEqual(seen.focused, ['meadow']);
});

test('closing an item gives up what a link in it was opening', async () => {
  try {
    const { root, tile } = await photosPage('?kind=photos');
    tile('summit').click();
    await ticks();
    let given = 0;
    globalThis.solMoves = { current: () => null, giveUp: () => { given += 1; }, forgetFailed() {} };
    root.querySelector('.items-inspector').querySelector('.items-btn').click();
    await ticks();
    assert.strictEqual(given, 1);
    assert.ok(!root.querySelector('.items-inspector'));
    assert.ok(!globalThis.location.search.includes('item='));
  } finally {
    delete globalThis.solMoves;
  }
});

test('opening another item gives up what a link in the first was opening, before the address changes', async () => {
  try {
    const { root, tile } = await photosPage('?kind=photos');
    tile('summit').click();
    await ticks();
    const seen = [];
    const forgot = [];
    globalThis.solMoves = { current: () => null, giveUp: (from) => seen.push(`${from} ${globalThis.location.search}`), forgetFailed: (from) => forgot.push(from) };
    tile('summit').click();
    await ticks();
    assert.deepStrictEqual(forgot, [], 'the same item stays');
    seen.length = 0;
    tile('meadow').click();
    await ticks();
    assert.strictEqual(seen.length, 1);
    assert.ok(seen[0].startsWith('item ') && seen[0].includes('item=summit'), 'only what was asked for in the item');
    assert.ok(globalThis.location.search.includes('item=meadow'));
    assert.strictEqual(tile('meadow').getAttribute('aria-selected'), 'true');
    assert.strictEqual(root.querySelector('.items-inspector').getAttribute('data-asked-from'), 'item');
    assert.deepStrictEqual(forgot, ['item']);
  } finally {
    delete globalThis.solMoves;
  }
});

test('closing an item the page was opened on leaves nothing to go back over', async () => {
  const { root, ctx, seen } = await photosPage('?kind=photos&item=creek');
  root.querySelector('.items-inspector').querySelector('.items-btn').click();
  await ticks();
  assert.ok(!root.querySelector('.items-inspector'));
  assert.deepStrictEqual(ctx.entries, ['/app/items/?kind=photos']);
  assert.deepStrictEqual(seen.focused, ['creek']);
});

test('going back from a row beside its reader shows what was there before', async () => {
  const root = page();
  const ctx = viewCtx((url) => (isList(url) ? SAMPLE_LIST : SAMPLE_DETAIL));
  items.mount(ctx);
  await ticks();
  const selected = () => root.querySelectorAll('.items-row').map((row) => row.getAttribute('aria-selected'));
  assert.deepStrictEqual(selected(), ['true', 'false']);
  root.querySelectorAll('.items-row')[1].click();
  await ticks();
  assert.deepStrictEqual(selected(), ['false', 'true']);
  globalThis.history.back();
  await ticks();
  assert.deepStrictEqual(selected(), ['true', 'false']);
  assert.strictEqual(ctx.asked.filter(isList).length, 1);
});

test('a photo says where it is from only beside photos from elsewhere', () => {
  const meta = (list) => draw({
    state: items.stateFromSearch('?kind=photos'),
    listStatus: 'ready',
    payload: PHOTOS,
    items: list,
    selectedId: null,
    detail: { status: 'idle', id: null, data: null },
  }).root.querySelectorAll('.items-tile-meta').map((node) => node.textContent);
  meta(PHOTOS.items).forEach((text) => assert.ok(!text.includes('Photos'), text));
  const other = Object.assign({}, PHOTOS.items[1], { source_label: 'Cedar Creek' });
  const mixed = meta([PHOTOS.items[0], other]);
  assert.ok(mixed[0].includes('Photos') && mixed[1].includes('Cedar Creek'), mixed.join());
});

test('an opened picture keeps what was written about it apart from the words in it', () => {
  const read = (extra) => {
    const item = Object.assign({}, PHOTOS.items[0], { filename: 'original.jpg', format_label: 'JPEG', size_bytes: 74752 }, extra);
    return draw({
      state: items.stateFromSearch(`?kind=${item.kind}`),
      listStatus: 'ready',
      payload: PHOTOS,
      items: [item],
      selectedId: item.id,
      detail: { status: 'ready', id: item.id, data: item },
    }).root;
  };
  const labels = (root) => root.querySelectorAll('.items-caption-label').map((node) => node.textContent);

  const photo = read({ caption_markdown: 'A trail sign.', caption_source: 'ai_description', photo_text: 'CEDAR CREEK' });
  assert.strictEqual(labels(photo).length, 2);
  assert.strictEqual(new Set(labels(photo)).size, 2);
  assert.strictEqual(photo.querySelectorAll('.items-prose').length, 2);

  // Words alone are not "no description saved".
  const lede = (root) => root.querySelector('.items-inspector').querySelector('.items-lede');
  assert.strictEqual(lede(read({ photo_text: 'CEDAR CREEK' })), null);
  assert.ok(lede(read({})));

  const shot = read({ kind: 'screenshots', description: 'A map of a walk.', caption_markdown: '- one', caption_source: 'screen_text' });
  assert.strictEqual(shot.querySelector('.items-caption-text').textContent, 'A map of a walk.');
  assert.ok(shot.querySelector('.items-screen-text'));
});

test('a small copy is called one, without the name and type of a file nobody chose', () => {
  const meta = (extra) => {
    const item = Object.assign({}, PHOTOS.items[0], { filename: 'original.jpg', format_label: 'JPEG', size_bytes: 74752 }, extra);
    return draw({
      state: items.stateFromSearch('?kind=photos'),
      listStatus: 'ready',
      payload: PHOTOS,
      items: [item],
      selectedId: item.id,
      detail: { status: 'ready', id: item.id, data: item },
    }).root.querySelector('.items-reader-meta').textContent;
  };
  const small = globalThis.JournalI18n.render('journal.window.items.reader.small.copy');
  assert.ok(meta({ small_copy: true }).includes(small));
  assert.ok(!meta({ small_copy: true }).includes('original.jpg'));
  assert.ok(!meta({ small_copy: false }).includes(small));
  assert.ok(meta({ small_copy: false }).includes('original.jpg'));
});

test('a tile says the time once', () => {
  const tile = (title) => draw({
    state: items.stateFromSearch('?kind=photos'),
    listStatus: 'ready',
    payload: PHOTOS,
    items: [Object.assign({}, PHOTOS.items[0], { title })],
    selectedId: null,
    detail: { status: 'idle', id: null, data: null },
  }).root.querySelector('.items-tile-caption').textContent;
  assert.strictEqual(tile('ridge').split('2:04').length, 2, tile('ridge'));
  assert.strictEqual(tile('').split('2:04').length, 2, tile(''));
});

test('the text in a screenshot waits in a fold, which stays as the owner left it', async () => {
  const shot = Object.assign({}, PHOTOS.items[0], {
    id: 'shot', kind: 'screenshots', caption_markdown: '- one\n- two', caption_source: 'screen_text',
  });
  const root = page('?kind=screenshots&item=shot');
  const list = Object.assign({}, PHOTOS, { kind: 'screenshots', items: [shot] });
  const ctx = viewCtx((url) => (isList(url) ? list : shot));
  items.mount(ctx);
  await ticks();
  const fold = () => root.querySelector('.items-screen-text');
  assert.strictEqual(fold().open, false);
  assert.ok(fold().querySelector('.items-prose'));
  fold().open = true;
  fold().fire('toggle');
  root.querySelector('.items-more-btn').click();
  await ticks();
  assert.strictEqual(fold().open, true);
});

// Rows answered a page at a time as the journal does: at the place asked for, or
// where the row it names is.
function pageOf(rows, url, base) {
  const asked = new URL(url, 'https://journal.example').searchParams;
  const limit = Number(asked.get('limit'));
  let offset = Number(asked.get('offset')) || 0;
  const index = rows.findIndex((row) => row.id === asked.get('item'));
  if (index >= 0 && (index < offset || index >= offset + limit)) offset = Math.floor(index / limit) * limit;
  const page = rows.slice(offset, offset + limit);
  return Object.assign({}, base, { offset, items: page, total_matching: rows.length, has_more: offset + page.length < rows.length });
}
const DEEP = Array.from({ length: 300 }, (_, n) => Object.assign({}, SAMPLE_LIST.items[0], { id: `doc-${n}`, title: `Plan ${n}` }));
function deepAnswer(url) {
  if (isList(url)) return pageOf(DEEP, url, SAMPLE_LIST);
  const found = DEEP.find((row) => row.id === new URL(url, 'https://journal.example').searchParams.get('id'));
  if (!found) throw Object.assign(lost('failed'), { reasonCode: 'item_not_found' });
  return Object.assign({}, SAMPLE_DETAIL, found);
}
const loaded = (root) => root.querySelectorAll('.items-row').map((row) => row.getAttribute('data-item-id'));

test('an address that names an item further down opens that item, in its place in the list', async () => {
  for (const narrow of [false, true]) {
    globalThis.matchMedia = () => ({ matches: narrow });
    const root = page('?kind=documents&item=doc-260');
    const ctx = viewCtx(deepAnswer);
    items.mount(ctx);
    await ticks();
    assert.strictEqual(root.querySelector('.items-reader-title').textContent, 'Plan 260');
    const row = root.querySelector('[data-item-id="doc-260"]');
    assert.strictEqual(row.getAttribute('aria-selected'), 'true');
    const first = Number(loaded(root)[0].slice(4));
    assert.ok(first > 0);

    // The rows before it are there to be asked for, down to the first.
    for (let press = 0; press < 6 && root.querySelector('[data-focus-key="newer"]'); press += 1) {
      root.querySelector('[data-focus-key="newer"]').click();
      await ticks();
    }
    assert.strictEqual(loaded(root)[0], 'doc-0');
    assert.strictEqual(new Set(loaded(root)).size, loaded(root).length);
    assert.strictEqual(root.querySelector('.items-reader-title').textContent, 'Plan 260');
  }
  delete globalThis.matchMedia;
});

test('an item that is gone says so, and no other opens in its place', async () => {
  const root = page('?kind=documents&item=doc-gone');
  const ctx = viewCtx(deepAnswer);
  items.mount(ctx);
  await ticks();
  const said = root.querySelector('.items-reader').querySelector('[role="alert"]');
  assert.ok(said);
  assert.strictEqual(root.querySelector('.items-reader-title'), null);
  assert.ok(!ctx.asked.some((url) => url.includes('id=doc-0')));
  assert.strictEqual(loaded(root).length, 200);
});

test('coming back reads as much of the list as was loaded, in one read', async () => {
  const root = page('?kind=documents&item=doc-240');
  const place = { start: 0, loaded: 300, row: 'doc-235', filters: true };
  const ctx = viewCtx(deepAnswer, { place });
  items.mount(ctx);
  await ticks();
  assert.strictEqual(loaded(root).length, 300);
  assert.strictEqual(root.querySelector('.items-reader-title').textContent, 'Plan 240');
  assert.strictEqual(root.querySelector('#items-controls').getAttribute('data-open'), 'true');
  assert.strictEqual(ctx.asked.filter(isList).length, 1);
  assert.deepStrictEqual(await firstReads((route, read) => items.needs({ ...route, place }, read), '/app/items/?kind=documents&item=doc-240'), ctx.asked.slice(0, 1));
});

test('the open item is counted in the whole list, not in what is loaded of it', async () => {
  const saved = async (search) => {
    const root = page(search);
    let hooks = null;
    const ctx = Object.assign(viewCtx(deepAnswer), { keep: (given) => { hooks = given; } });
    items.mount(ctx);
    await ticks();
    assert.ok(loaded(root).length > 0);
    return hooks.save().position;
  };
  assert.deepStrictEqual(await saved('?kind=documents&item=doc-260'), { at: 261, of: 300 });
  // One that is gone has no place in it.
  assert.strictEqual(await saved('?kind=documents&item=doc-gone'), null);
});

test('what arrives between two reads leaves no gap and hides nothing', async () => {
  let rows = DEEP;
  const list = (url) => (isList(url) ? pageOf(rows, url, SAMPLE_LIST) : deepAnswer(url));
  const arrive = (n, name) => { rows = Array.from({ length: n }, (_, i) => Object.assign({}, DEEP[0], { id: `${name}-${i}`, title: `New ${i}` })).concat(rows); };
  const whole = (root) => {
    const first = rows.findIndex((row) => row.id === loaded(root)[0]);
    assert.deepStrictEqual(loaded(root), rows.slice(first, first + loaded(root).length).map((row) => row.id));
  };
  const press = async (root, key) => { root.querySelector(`[data-focus-key="${key}"]`).click(); await ticks(); };

  // Above the first row loaded, as many as a page and more.
  for (const arrived of [1, 3, 250]) {
    rows = DEEP;
    const root = page('?kind=documents&item=doc-260');
    items.mount(viewCtx(list));
    await ticks();
    arrive(arrived, `a${arrived}`);
    for (let i = 0; i < 6 && root.querySelector('[data-focus-key="newer"]'); i += 1) { await press(root, 'newer'); whole(root); }
    assert.strictEqual(loaded(root)[0], rows[0].id);
  }
  // One press on "show more" shows more, whatever came or went since the last read.
  const many = Array.from({ length: 1000 }, (_, n) => Object.assign({}, DEEP[0], { id: `doc-${n}` }));
  const without = (...gone) => { rows = rows.filter((row) => !gone.includes(row.id)); };
  const between = (...at) => { rows = rows.slice(); at.forEach((n) => rows.splice(n, 0, Object.assign({}, DEEP[0], { id: `between-${n}` }))); };
  const since = {
    'nothing': [DEEP, () => {}],
    'a page exactly': [DEEP, () => arrive(200, 'b')],
    'a page and the row after it': [DEEP, () => arrive(201, 'b')],
    'more than a page': [DEEP, () => arrive(230, 'b')],
    'two gone above': [DEEP, () => without('doc-3', 'doc-4')],
    'the last row gone': [DEEP, () => without('doc-199')],
    'the last row and two above': [DEEP, () => without('doc-3', 'doc-4', 'doc-199')],
    'one in between': [DEEP, () => between(100)],
    'one in between, and three above': [DEEP, () => { between(100); arrive(3, 'c'); }],
    'one in between, and the first gone': [DEEP, () => { between(100, 120); without('doc-0'); }],
    'one in between more than one answer holds': [many, () => between(100), 3],
    'two gone from more than one answer holds': [many, () => without('doc-3', 'doc-4'), 2],
  };
  for (const [what, [from, happen, pages = 0]] of Object.entries(since)) {
    rows = from;
    const root = page('?kind=documents');
    items.mount(viewCtx(list));
    await ticks();
    for (let i = 0; i < pages; i += 1) await press(root, 'more');
    const end = Number(loaded(root).at(-1).slice(4));
    happen();
    await press(root, 'more');
    whole(root);
    assert.ok(Number(loaded(root).at(-1).slice(4)) > end, what);
  }
});

test('show more leaves the focus on the first new row, and only where the button had it', async () => {
  for (const [total, from] of [[1000, 'more'], [300, 'more'], [1000, 'query']]) {
    const rows = Array.from({ length: total }, (_, n) => Object.assign({}, DEEP[0], { id: `doc-${n}` }));
    const root = page('?kind=documents');
    const doc = globalThis.document;
    const { createElement } = doc;
    doc.createElement = (tag) => {
      const node = createElement(tag);
      node.focus = () => { doc.activeElement = node; };
      return node;
    };
    items.mount(viewCtx((url) => (isList(url) ? pageOf(rows, url, SAMPLE_LIST) : deepAnswer(url))));
    await ticks();
    const had = loaded(root).length;
    root.querySelector(`[data-focus-key="${from}"]`).focus();
    root.querySelector('[data-focus-key="more"]').click();
    await ticks();
    assert.ok(loaded(root).length > had);
    assert.strictEqual(Boolean(root.querySelector('[data-focus-key="more"]')), total === 1000, 'control: whether there is more');
    const on = doc.activeElement;
    if (from === 'more') assert.strictEqual(on.getAttribute('data-item-id'), `doc-${had}`);
    else assert.strictEqual(on.getAttribute('data-focus-key'), from);
  }
});

test('a place is never kept from one list for another, and one that has shrunk opens at its start', async () => {
  const root = page('?kind=documents&item=doc-260');
  let hooks = null;
  let hold = null;
  const ctx = Object.assign(viewCtx((url) => (isList(url) && url.includes('q=') ? new Promise((done) => { hold = done; }) : deepAnswer(url))), { keep: (given) => { hooks = given; } });
  items.mount(ctx);
  await ticks();
  assert.ok(hooks.save().state.start > 0);
  const query = root.querySelector('#items-filter');
  query.value = 'plan';
  query.fire('input');
  await ticks();
  assert.ok(hold, 'the filtered list is on its way');
  assert.strictEqual(hooks.save().state.start, undefined, 'the rows on the page are of the list before');

  const few = page('?kind=documents');
  const short = Object.assign({}, SAMPLE_LIST, { total_matching: SAMPLE_LIST.items.length, has_more: false });
  items.mount(viewCtx((url) => (!isList(url) ? deepAnswer(url) : Number(new URL(url, 'https://journal.example').searchParams.get('offset')) ? Object.assign({}, short, { offset: 200, items: [] }) : Object.assign({}, short, { offset: 0 })), { place: { start: 200, loaded: 100, row: 'doc-gone' } }));
  await ticks();
  assert.strictEqual(loaded(few).length, SAMPLE_LIST.items.length);
});

test('a list left again before it was read is left as it was found', async () => {
  for (const read of [() => new Promise(() => {}), () => { throw lost(); }]) {
    page('?kind=documents');
    let hooks = null;
    const place = { filters: true, start: 200, loaded: 144, row: 'doc-210' };
    const ctx = Object.assign(viewCtx(read), { place, keep: (given) => { hooks = given; } });
    items.mount(ctx);
    await ticks();
    assert.deepStrictEqual(hooks.save().state, place);
  }
});

test('what it needs to open is the list it then asks for', async () => {
  for (const search of ['', '?kind=photos&scope=folder:trip&item=a', '?q=two words&sub=nope']) {
    page(new URL(search, 'https://journal.example/app/items/').search);
    const ctx = viewCtx(() => SAMPLE_LIST);
    items.mount(ctx);
    await ticks();
    assert.deepStrictEqual(await firstReads(items.needs, `/app/items/${search}`), ctx.asked.slice(0, 1));
  }
});

chain.then(() => {
  console.log(`DOM CASES: ${cases} passed`);
}, (error) => {
  console.error(error);
  process.exit(1);
});
