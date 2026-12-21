// SPDX-License-Identifier: AGPL-3.0-only
// Copyright (c) 2026 sol pbc

const assert = require('assert');
const path = require('path');
const { journalContext } = require('./journal_catalog_dom.js');
globalThis.JournalI18n = journalContext({}).JournalI18n;
const items = require(path.join(__dirname, '../assets/items/items.js'));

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
      day_href: '/app/transcripts/20261201?stream=laptop_dl#140000_300/transcript',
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
      day_href: '/app/transcripts/20261201?stream=laptop_dl#140000_300/transcript',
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
  day_href: '/app/transcripts/20261201?stream=laptop_dl#140000_300/transcript',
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
    clearFilter: () => calls.push(['clear']),
    selectItem: (v) => calls.push(['select', v]),
    loadMore: () => calls.push(['more']),
    reload: () => calls.push(['reload']),
    retryItem: () => calls.push(['retryItem']),
  }, extraOpts);
  const readiness = items.render(doc, root, model, opts);
  return { root, calls, readiness };
}

test('URL state parses and serializes defaults cleanly', () => {
  assert.deepStrictEqual(items.stateFromSearch(''), { scope: 'all', kind: null, sub: 'all', q: '', item: null });
  assert.deepStrictEqual(
    items.stateFromSearch('?scope=folder:cedar-1&kind=documents&sub=pdf&q=trail'),
    { scope: 'folder:cedar-1', kind: 'documents', sub: 'pdf', q: 'trail', item: null },
  );
  assert.deepStrictEqual(
    items.stateFromSearch('?kind=bogus&sub=pdf'),
    { scope: 'all', kind: null, sub: 'all', q: '', item: null },
  );
  assert.strictEqual(items.urlFor({ scope: 'all', kind: null, sub: 'all', q: '', item: null }), '/app/items/');
  assert.strictEqual(
    items.urlFor({ scope: 'folder:cedar-1', kind: 'notes', sub: 'folders', q: '', item: null }),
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
  assert.deepStrictEqual(subTabs.map((b) => b.getAttribute('data-sub')), ['all', 'pdf', 'word-other', 'text']);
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
    day_href: '/app/transcripts/20261201?stream=laptop_dl#140000_300/image',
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

test('mounted view loads list then auto-selects first document and handles popstate', async () => {
  const root = make('main');
  const asked = [];
  const pushed = [];
  const ready = [];
  const listeners = {};
  globalThis.document = {
    createElement: make,
    getElementById: (id) => (id === 'items-root' ? root : null),
    activeElement: null,
  };
  globalThis.location = { search: '' };
  globalThis.AppServices = { renderMarkdown: (md) => `<p>${md}</p>` };

  const responses = [
    { status: 200, body: SAMPLE_LIST },
    { status: 200, body: SAMPLE_DETAIL },
    { status: 200, body: Object.assign({}, SAMPLE_LIST, { kind: 'notes', items: [] }) },
  ];
  const ctx = {
    disposed: false,
    fetch: async (url) => {
      asked.push(url);
      const next = responses.shift() || { status: 200, body: SAMPLE_LIST };
      return { status: next.status, json: async () => next.body };
    },
    ready: (r) => ready.push(r),
    on: (target, type, fn) => { listeners[type] = fn; },
    setTimeout: (fn) => { fn(); return 1; },
    clearTimeout: () => {},
    history: {
      push: (u) => { pushed.push(u); globalThis.location.search = u.includes('?') ? u.slice(u.indexOf('?')) : ''; },
      replace: (u) => { globalThis.location.search = u.includes('?') ? u.slice(u.indexOf('?')) : ''; },
    },
  };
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
});

test('narrow viewport skips auto-select, keeps close reachable on loading/error, and cancels in-flight detail on close', async () => {
  const root = make('main');
  const asked = [];
  const prevMatchMedia = globalThis.matchMedia;
  globalThis.matchMedia = (q) => ({ matches: q === '(max-width: 820px)' || q === '(max-width: 640px)' });
  globalThis.document = {
    createElement: make,
    getElementById: (id) => (id === 'items-root' ? root : null),
    activeElement: null,
  };
  globalThis.location = { search: '' };
  globalThis.AppServices = { renderMarkdown: (md) => `<p>${md}</p>` };

  let resolveSlowDetail = null;
  let detailAttempt = 0;
  const ctx = {
    disposed: false,
    fetch: async (url) => {
      asked.push(url);
      if (url.startsWith('/app/items/api/list?')) {
        return { status: 200, json: async () => SAMPLE_LIST };
      }
      detailAttempt += 1;
      if (detailAttempt === 1) {
        return new Promise((resolve) => {
          resolveSlowDetail = () => resolve({ status: 200, json: async () => SAMPLE_DETAIL });
        });
      }
      return { status: 500, json: async () => ({}) };
    },
    ready: () => {},
    on: () => {},
    setTimeout: (fn) => { fn(); return 1; },
    clearTimeout: () => {},
    history: {
      push: (u) => { globalThis.location.search = u.includes('?') ? u.slice(u.indexOf('?')) : ''; },
      replace: (u) => { globalThis.location.search = u.includes('?') ? u.slice(u.indexOf('?')) : ''; },
    },
  };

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

chain.then(() => {
  console.log(`DOM CASES: ${cases} passed`);
}, (error) => {
  console.error(error);
  process.exit(1);
});
