// SPDX-License-Identifier: AGPL-3.0-only
// Copyright (c) 2026 sol pbc

const assert = require('assert');
const fs = require('fs');
const path = require('path');
const vm = require('vm');
const { journalContext } = require('./journal_catalog_dom.js');

const hostJs = fs.readFileSync(path.join(__dirname, '../assets/static/journal-web-host.js'), 'utf8');
const tilesJs = fs.readFileSync(path.join(__dirname, '../assets/tiles/tiles.js'), 'utf8');
const workspaceHtml = fs.readFileSync(path.join(__dirname, '../assets/tiles/workspace.html'), 'utf8');
// Reads, changes and the view's lifetime are the shell's own.
const shellJs = ['api.js', 'store.js', 'continuity.js', 'views.js', 'writes.js'].map((name) => [
  name, fs.readFileSync(path.join(__dirname, '../assets/static', name), 'utf8'),
]);

function matches(node, sel) {
  if (!node || !node.tagName) return false;
  if (sel.startsWith('#')) return node.attrs.id === sel.slice(1);
  if (sel.startsWith('.')) return node.className.split(/\s+/).includes(sel.slice(1));
  const multi = sel.match(/^\[([^\]=]+)="([^"]*)"\]\[([^\]=]+)="([^"]*)"\]$/);
  if (multi) return node.attrs[multi[1]] === multi[2] && node.attrs[multi[3]] === multi[4];
  const eq = sel.match(/^\[([^\]=]+)="([^"]*)"\]$/);
  if (eq) return node.attrs[eq[1]] === eq[2];
  const has = sel.match(/^\[([^\]]+)\]$/);
  if (has) return Object.prototype.hasOwnProperty.call(node.attrs, has[1]);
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
    parentNode: null,
    checked: false,
    disabled: false,
    value: '',
    files: null,
  };
  Object.defineProperty(node, 'firstChild', {
    get() { return node.children.length ? node.children[0] : null; },
  });
  Object.defineProperty(node, 'textContent', {
    get() { return node.text + node.children.map((c) => c.textContent).join(''); },
    set(v) {
      node.text = v == null ? '' : String(v);
      node.children.forEach((c) => { c.parentNode = null; });
      node.children = [];
    },
  });
  node.setAttribute = (k, v) => {
    node.attrs[k] = String(v);
    if (k === 'disabled') node.disabled = true;
  };
  node.removeAttribute = (k) => {
    delete node.attrs[k];
    if (k === 'disabled') node.disabled = false;
  };
  node.getAttribute = (k) => (Object.prototype.hasOwnProperty.call(node.attrs, k) ? node.attrs[k] : null);
  node.hasAttribute = (k) => Object.prototype.hasOwnProperty.call(node.attrs, k);
  node.appendChild = (child) => {
    if (child.parentNode) child.parentNode.removeChild(child);
    child.parentNode = node;
    node.children.push(child);
    return child;
  };
  node.removeChild = (child) => {
    const idx = node.children.indexOf(child);
    if (idx >= 0) {
      node.children.splice(idx, 1);
      child.parentNode = null;
    }
    return child;
  };
  node.addEventListener = (type, fn) => { (node.listeners[type] = node.listeners[type] || []).push(fn); };
  node.removeEventListener = (type, fn) => {
    if (!node.listeners[type]) return;
    node.listeners[type] = node.listeners[type].filter((item) => item !== fn);
  };
  node.fire = (type, ev) => {
    const e = Object.assign({ target: node, preventDefault() {} }, ev || {});
    (node.listeners[type] || []).slice().forEach((fn) => fn(e));
  };
  node.click = () => { if (!node.disabled) node.fire('click'); };
  node.scrollIntoView = () => { node._scrolled = true; };
  node.querySelectorAll = (sel) => walk(node, []).filter((c) => matches(c, sel));
  node.querySelector = (sel) => node.querySelectorAll(sel)[0] || null;
  return node;
}

async function flush() {
  for (let i = 0; i < 25; i += 1) await new Promise((resolve) => setImmediate(resolve));
}

function makeEnv({ fetchImpl, navigatorImpl, hostImpl, framed = false, nowImpl }) {
  const root = makeNode('main');
  root.setAttribute('id', 'tiles-root');
  const modalRoot = makeNode('div');
  modalRoot.setAttribute('id', 'tiles-modal-root');
  const docListeners = {};
  // Focus stays on what has it until that is taken out, or is inside a closed list.
  const body = makeNode('body');
  let focused = null;
  const isShown = (node) => {
    for (let at = node; at; at = at.parentNode) {
      if (at === root || at === modalRoot) return true;
      const list = at.parentNode;
      if (list && list.tagName === 'DETAILS' && !list.hasAttribute('open') && at.tagName !== 'SUMMARY') return false;
    }
    return false;
  };
  const withFocus = (node) => Object.assign(node, { focus() { if (!node.disabled && isShown(node)) focused = node; } });
  withFocus(root);
  const doc = {
    body,
    get activeElement() { return focused && !focused.disabled && isShown(focused) ? focused : body; },
    createElement: (tag) => withFocus(makeNode(tag)),
    createElementNS: (_ns, tag) => makeNode(tag),
    getElementById: (id) => (id === 'tiles-root' ? root : id === 'tiles-modal-root' ? modalRoot : null),
    addEventListener: (type, fn) => { (docListeners[type] = docListeners[type] || []).push(fn); },
    removeEventListener: (type, fn) => {
      if (!docListeners[type]) return;
      docListeners[type] = docListeners[type].filter((item) => item !== fn);
    },
    fire: (type, ev) => {
      const e = Object.assign({ preventDefault() {} }, ev || {});
      (docListeners[type] || []).slice().forEach((fn) => fn(e));
    },
  };

  const dispatchedEvents = [];
  const winListeners = {};
  const waits = [];
  const win = journalContext({
    document: doc,
    navigator: navigatorImpl || { platform: 'Linux x86_64', userAgent: 'Mozilla/5.0 (X11; Linux x86_64)', maxTouchPoints: 0 },
    fetch: (url, opts) => Promise.resolve().then(() => fetchImpl(url, opts || {})),
    location: { origin: 'http://journal.test', pathname: '/app/tiles/', search: '', hash: '', href: 'http://journal.test/app/tiles/' },
    sessionStorage: { getItem: () => null, setItem() {} },
    console: { log() {}, warn() {}, error() {} },
    appEvents: {
      buildChanged: () => false,
      linkLost: () => false,
      onLink: () => () => {},
      verify: () => Promise.resolve(true),
    },
    AbortController, AbortSignal, DOMException, Headers, Response, ReadableStream, TextDecoder, TextEncoder, URL, URLSearchParams, WeakMap, Map,
    solWindowRequest: (_url, opts) => {
      const headers = new Headers(opts && opts.headers);
      headers.set('X-Solstone-Locale', 'en-US');
      return Object.assign({}, opts, { headers });
    },
    CustomEvent: function CustomEvent(name, init) { this.type = name; this.detail = init && init.detail; },
    dispatchEvent: (ev) => { dispatchedEvents.push(ev.type); },
    addEventListener: (type, fn) => { (winListeners[type] = winListeners[type] || []).push(fn); },
    removeEventListener: (type, fn) => {
      if (!winListeners[type]) return;
      winListeners[type] = winListeners[type].filter((item) => item !== fn);
    },
    fire: (type, ev) => {
      const e = Object.assign({ preventDefault() {} }, ev || {});
      (winListeners[type] || []).slice().forEach((fn) => fn(e));
    },
    // A long wait is the test's to end.
    setTimeout: (fn, ms, ...args) => {
      if (ms < 5000 || ms === undefined) return setTimeout(fn, ms, ...args);
      waits.push(fn);
      return null;
    },
    clearTimeout,
    setInterval,
    clearInterval,
    Date,
    Promise,
    TypeError,
    Array,
    Object,
    Number,
    String,
    Boolean,
    Math,
    Set,
    JSON,
    encodeURIComponent,
  });
  win.window = win;
  win.self = win;
  win.top = framed ? {} : win;
  if (hostImpl) win.solstoneJournalHost = hostImpl;

  for (const [name, source] of shellJs) vm.runInContext(source, win, { filename: name });
  const readyPhases = [];
  const register = win.SolViews.register;
  win.SolViews.register = (name, def) => register(name, {
    ...def,
    mount(ctx) {
      if (nowImpl) ctx.now = nowImpl;
      return def.mount(ctx);
    },
  });
  vm.runInContext(hostJs, win);
  vm.runInContext(tilesJs, win);
  assert(win.SolViews.registered('tiles'));

  async function mount() {
    await win.SolViews.mount('tiles', { reportReady: (phase) => readyPhases.push(phase) });
    await win.__tilesReady;
    await flush();
  }

  return { win, doc, root, modalRoot, waits, leave: () => win.SolViews.dispose(), readyPhases, dispatchedEvents, mount };
}

function sampleSuggested() {
  return {
    tile_id: 'tl_a10000000000000000000001',
    state: { kind: 'suggested' },
    origin: { kind: 'agent', authority_id: 'oauth:claude-1', source_key: 'sk1', label: 'Claude' },
    active: {
      manifest_cid: 'bafyreig7x2kq4m9p8w3v5z1n6t2r4y8u0a3b',
      manifest_bytes: 256,
      source_format: 'inline_masl',
      name: 'who i talked with this month',
      description: 'speaker counts',
      icons: [],
      theme_color: '#E8913A',
      resources: [],
      total_bytes: 4096,
      has_wasm_asset: false,
    },
    created_at_ms: 1,
    updated_at_ms: 1,
  };
}

function sampleInstalledAgentPending() {
  return {
    tile_id: 'tl_b20000000000000000000001',
    state: { kind: 'installed', pinned: true, installed_at_ms: 1 },
    origin: { kind: 'agent', authority_id: 'oauth:claude-1', source_key: 'sk1', label: 'Claude' },
    active: {
      manifest_cid: 'bafyreic3k9j2h4g6f8d0s2a4p6o8i0u2y4t6',
      manifest_bytes: 256,
      source_format: 'inline_masl',
      name: 'where my week took me',
      icons: [],
      theme_color: '#466155',
      resources: [],
      total_bytes: 12000,
      has_wasm_asset: false,
    },
    pending: {
      package: {
        manifest_cid: 'bafyreih9q4w2e6r8t0y2u4i6o8p0a2s48c2d',
        manifest_bytes: 256,
        source_format: 'inline_masl',
        name: 'where my week took me',
        icons: [],
        theme_color: '#466155',
        resources: [],
        total_bytes: 14000,
        has_wasm_asset: true,
      },
      submitted_at_ms: 2,
      submitted_by: 'oauth:claude-1',
    },
    created_at_ms: 1,
    updated_at_ms: 2,
  };
}

function sampleInstalledAtproto() {
  return {
    tile_id: 'tl_b20000000000000000000002',
    state: { kind: 'installed', pinned: false, installed_at_ms: 1 },
    origin: {
      kind: 'atproto_record',
      uri: 'at://did:plc:example0000000000000001/ing.dasl.masl/3mcjwwoqjqs2v',
      did: 'did:plc:example0000000000000001',
      handle_hint: 'alice.example',
      rkey: '3mcjwwoqjqs2v',
      record_cid: 'bafyreirec1234',
      fetched_at_ms: 1,
    },
    active: {
      manifest_cid: 'bafyreif5t7y9u1i3o5p7a9s1d3f5g7h9j1k3',
      manifest_bytes: 200,
      source_format: 'atproto_record',
      name: 'minesweeper',
      icons: [],
      resources: [],
      total_bytes: 8192,
      has_wasm_asset: true,
    },
    created_at_ms: 1,
    updated_at_ms: 1,
  };
}

function sampleInstalledFile() {
  return {
    tile_id: 'tl_b20000000000000000000003',
    state: { kind: 'installed', pinned: false, installed_at_ms: 1 },
    origin: { kind: 'owner_file', filename_hint: 'gib.tile' },
    active: {
      manifest_cid: 'bafyreia2s4d6f8g0h2j4k6l8q0w2e4r6t8y0',
      manifest_bytes: 180,
      source_format: 'car_v1',
      name: 'gib the cat',
      icons: [],
      background_color: 'javascript:alert(1)',
      resources: [],
      total_bytes: 5000,
      has_wasm_asset: false,
    },
    created_at_ms: 1,
    updated_at_ms: 1,
  };
}

function jsonResp(status, body) {
  return Promise.resolve(new Response(JSON.stringify(body), { status }));
}

const cases = [];
function test(name, fn) { cases.push({ name, fn }); }

test('workspace fragment declares view contract and first-read directive', () => {
  assert(workspaceHtml.includes('<!-- first-read: /app/tiles/ -> /app/tiles/api/list -->'));
  assert(workspaceHtml.includes('<!-- view-contract -->'));
  assert(workspaceHtml.includes('id="tiles-root"'));
  assert(workspaceHtml.includes('/app/tiles/static/tiles.js'));
});

test('pure helpers validate hex colors, filenames, at URIs, tile IDs, and Mac detection', () => {
  const env = makeEnv({ fetchImpl: () => jsonResp(200, { pins_rev: '0', suggested: [], installed: [] }) });
  const h = env.win.__SolTilesTestHooks;
  assert.strictEqual(h.validHex('#E8913A'), '#E8913A');
  assert.strictEqual(h.validHex('#abc'), '#abc');
  assert.strictEqual(h.validHex('javascript:alert(1)'), null);
  assert.strictEqual(h.validHex('#12345'), null);
  assert.strictEqual(h.contrastInk('#E8913A'), '#1A1A1A');
  assert.strictEqual(h.contrastInk('#1A1A1A'), '#FFFFFF');
  assert.strictEqual(h.sanitizeAsciiFilename('my/t\u00e9st\\file.tile'), 'mytstfile.tile');
  assert.strictEqual(h.isValidAtUri('at://alice.example/ing.dasl.masl/3mcjwwoqjqs2v'), true);
  assert.strictEqual(h.isValidAtUri('https://example.com/tile'), false);
  assert.strictEqual(h.isValidAtUri('at://alice.example/other.col/123'), false);
  assert.strictEqual(h.isValidAtUri('at://alice.example/ing.dasl.masl/123?x=1'), false);
  assert.strictEqual(h.macDeepLinkFor('tl_0123456789abcdef01234567'), 'solstone://tile/tl_0123456789abcdef01234567');
  assert.strictEqual(h.macDeepLinkFor('tl_bad'), null);
  assert.strictEqual(h.isMacDesktopBrowser({ userAgentData: { platform: 'macOS' }, maxTouchPoints: 0 }), true);
  assert.strictEqual(h.isMacDesktopBrowser({ userAgentData: { platform: 'Linux' }, maxTouchPoints: 0 }), false);
  assert.strictEqual(h.isMacDesktopBrowser({ platform: 'MacIntel', maxTouchPoints: 0 }), true);
  // iPadOS Safari reports MacIntel with multi-touch.
  assert.strictEqual(h.isMacDesktopBrowser({ platform: 'MacIntel', maxTouchPoints: 5 }), false);
  assert.strictEqual(h.isMacDesktopBrowser({ platform: 'Win32', maxTouchPoints: 0 }), false);
});

test('viewer alone keeps manual imports without agent prompts', async () => {
  const env = makeEnv({
    fetchImpl: () => jsonResp(200, { pins_rev: 'r0', suggested: [], installed: [] }),
  });
  await env.mount();
  assert(env.root.querySelector('[data-action="open-add-file"]'));
  assert(env.root.querySelector('[data-action="open-add-address"]'));
  assert(!env.root.querySelector('[data-copy-prompt]'));
});

test('empty state renders copyable starter prompts and add CTAs', async () => {
  const copied = [];
  const env = makeEnv({
    fetchImpl: () => jsonResp(200, { authoring: true, pins_rev: 'r0', suggested: [], installed: [] }),
    navigatorImpl: { platform: 'Linux', maxTouchPoints: 0, clipboard: { writeText: (s) => { copied.push(s); return Promise.resolve(); } } },
  });
  await env.mount();
  assert.deepStrictEqual(env.readyPhases, ['content']);
  assert(env.root.querySelector('[data-tiles-empty]'));
  const copyBtn = env.root.querySelector('[data-copy-prompt="0"]');
  assert(copyBtn);
  copyBtn.click();
  await flush();
  assert.strictEqual(copied.length, 1);
  assert.strictEqual(
    env.root.querySelector('[data-copy-prompt="0"]').getAttribute('data-i18n-key'),
    'journal.window.tiles.action.copied',
  );
});

test('populated view attributes suggested tiles, renders pending update, WASM hint, and unsafe color fallback', async () => {
  const env = makeEnv({
    fetchImpl: () => jsonResp(200, {
      pins_rev: 'r1',
      suggested: [sampleSuggested()],
      installed: [sampleInstalledAgentPending(), sampleInstalledAtproto(), sampleInstalledFile()],
    }),
  });
  await env.mount();
  assert(env.root.querySelector('[data-tiles-suggested]'));
  assert(env.root.querySelector('[data-tile-state="suggested"]'));
  assert.strictEqual(env.root.querySelectorAll('[data-tile-state="installed"]').length, 3);
  assert(env.root.querySelector('[data-pending-update="tl_b20000000000000000000001"]'));
  // Agent pending attribution uses the tile's agent label, not the raw authority_id.
  const pendMeta = env.root.querySelector('[data-i18n-key="journal.window.tiles.update.meta.agent"]');
  assert(pendMeta);
  assert(pendMeta.textContent.includes('Claude'));
  assert(!pendMeta.textContent.includes('oauth:claude-1'));
  // WASM hints render for both pending and active flagged packages.
  assert(env.root.querySelector('[data-i18n-key="journal.window.tiles.wasm.hint"]'));
  assert(env.root.querySelector('[data-i18n-key="journal.window.tiles.update.wasm.hint"]'));
  // Invalid background_color falls back to the safe fallback chip without inline background.
  const fileRow = env.root.querySelector('[data-tile-id="tl_b20000000000000000000003"]');
  const chip = fileRow.querySelector('.tiles-chip');
  assert(chip.className.includes('is-fallback'));
  assert.strictEqual(chip.style.backgroundColor, undefined);
  // No per-tile grant controls exist anywhere.
  assert.strictEqual(env.root.querySelector('[data-grant-sheet]'), null);
});

test('offers stay separate and use the reviewed version on owner action', async () => {
  const calls = [];
  const offers = [
    { id: 'gib', name: 'cat', manifest_cid: 'local' },
    { id: 'minesweeper', name: 'game', uri: 'at://test', manifest_cid: 'public' },
  ];
  let fail = true;
  const env = makeEnv({
    fetchImpl: (url, opts) => {
      if (url === '/app/tiles/api/list') return jsonResp(200, { offers, suggested: [sampleSuggested()], installed: [] });
      calls.push({ url, body: JSON.parse(opts.body) });
      if (fail) return jsonResp(503, { reason_code: 'pds_fetch_failed', error: 'offline' });
      offers.splice(offers.findIndex(item => url.endsWith('/' + item.id)), 1);
      return jsonResp(200, { ok: true });
    },
  });
  await env.mount();
  assert.strictEqual(calls.length, 0);
  const section = env.root.querySelector('[data-tiles-offers]');
  assert(section.querySelector('[data-i18n-key="journal.window.tiles.offers.public"]'));
  assert(!section.querySelector('[data-tile-id]'));
  assert(!section.querySelector('[data-i18n-key="journal.window.tiles.suggested.meta"]'));
  const game = () => env.root.querySelector('[data-action="approve-pin"][data-offer-id="minesweeper"]');
  game().click();
  await flush();
  assert(env.root.querySelector('[data-tiles-receipt="pds_fetch_failed"]'));
  fail = false;
  game().click();
  await flush();
  assert.strictEqual(game(), null);
  assert.deepStrictEqual(calls[1], { url: '/app/tiles/api/offers/minesweeper',
    body: { action: 'add', manifest_cid: 'public', pin: true } });
  env.root.querySelector('[data-action="dismiss-suggested"][data-offer-id="gib"]').click();
  await flush();
  assert.deepStrictEqual(calls[2], { url: '/app/tiles/api/offers/gib',
    body: { action: 'dismiss', manifest_cid: 'local' } });
  assert(!env.root.querySelector('[data-tiles-offers]'));
  assert(env.root.querySelector('[data-tiles-suggested]'));
});

test('offer load failure preserves installed tiles and retries independently', async () => {
  let offers = null;
  const env = makeEnv({
    fetchImpl: () => jsonResp(200, { offers, suggested: [], installed: [sampleInstalledFile()] }),
  });
  await env.mount();
  assert(env.root.querySelector('[data-tiles-installed]'));
  offers = [{ id: 'gib', name: 'cat', manifest_cid: 'local' }];
  env.root.querySelector('[data-action="retry-offers"]').click();
  await flush();
  assert(env.root.querySelector('[data-tiles-offers]'));
  assert(!env.root.querySelector('[data-action="retry-offers"]'));
});

test('approve, approve-pin, dismiss suggested, pin toggle, update approve/dismiss call journal tile endpoints', async () => {
  const calls = [];
  let suggested = [sampleSuggested()];
  let installed = [sampleInstalledAgentPending()];
  const env = makeEnv({
    fetchImpl: (url, opts) => {
      calls.push({ url, method: opts.method, headers: opts.headers, body: opts.body });
      if (url === '/app/tiles/api/list') return jsonResp(200, { pins_rev: 'r2', suggested, installed });
      if (url.endsWith('/approve') && !url.includes('/update/')) {
        const parsed = JSON.parse(opts.body);
        const item = suggested.shift();
        installed.push(Object.assign({}, item, { state: { kind: 'installed', pinned: parsed.pin, installed_at_ms: 5 } }));
        return jsonResp(200, { tile: installed[installed.length - 1] });
      }
      if (url.endsWith('/pin')) {
        const parsed = JSON.parse(opts.body);
        installed[0].state.pinned = parsed.pinned;
        return jsonResp(200, { tile: installed[0] });
      }
      if (url.endsWith('/update/approve')) {
        installed[0].active = installed[0].pending.package;
        delete installed[0].pending;
        return jsonResp(200, { tile: installed[0] });
      }
      if (opts.method === 'DELETE') {
        installed = installed.filter((x) => !url.endsWith(x.tile_id));
        return jsonResp(200, { removed: true, cleanup_pending: true });
      }
      return jsonResp(200, {});
    },
  });
  await env.mount();

  // The two adds and the dismiss say which tile, each in its own words.
  const names = ['approve', 'approve-pin', 'dismiss-suggested'].map((action) =>
    env.root.querySelector(`[data-action="${action}"]`).getAttribute('aria-label'));
  assert(new Set(names).size === 3 && names.every((name) => name.includes(sampleSuggested().active.name)), names.join(' | '));

  env.root.querySelector('[data-action="dismiss-suggested"]').click();
  await flush(); await flush();
  assert.strictEqual(JSON.parse(calls.find((c) => c.url.endsWith('/dismiss')).body).manifest_cid, sampleSuggested().active.manifest_cid);
  env.root.querySelector('[data-action="update-dismiss"]').click();
  await flush(); await flush();
  assert.strictEqual(JSON.parse(calls.find((c) => c.url.endsWith('/update/dismiss')).body).manifest_cid, sampleInstalledAgentPending().pending.package.manifest_cid);

  env.root.querySelector('[data-action="approve-pin"][data-tile-id="tl_a10000000000000000000001"]').click();
  await flush(); await flush();
  const appCall = calls.find((c) => c.url === '/app/tiles/api/tiles/tl_a10000000000000000000001/approve');
  assert.strictEqual(JSON.parse(appCall.body).manifest_cid, sampleSuggested().active.manifest_cid);
  assert(appCall && appCall.method === 'POST' && JSON.parse(appCall.body).pin === true);
  assert(env.dispatchedEvents.includes('sol:refresh-shell-badges'));

  env.root.querySelector('[data-action="pin"][data-tile-id="tl_b20000000000000000000001"]').click();
  await flush(); await flush();
  const pinCall = calls.find((c) => c.url === '/app/tiles/api/tiles/tl_b20000000000000000000001/pin');
  assert(pinCall && pinCall.method === 'PUT' && JSON.parse(pinCall.body).pinned === false);

  env.root.querySelector('[data-action="update-approve"][data-tile-id="tl_b20000000000000000000001"]').click();
  await flush(); await flush();
  assert.strictEqual(JSON.parse(calls.find((c) => c.url.endsWith('/update/approve')).body).manifest_cid, sampleInstalledAgentPending().pending.package.manifest_cid);
  assert(calls.some((c) => c.url === '/app/tiles/api/tiles/tl_b20000000000000000000001/update/approve' && c.method === 'POST'));
  assert.strictEqual(env.root.querySelector('[data-pending-update="tl_b20000000000000000000001"]'), null);

  assert.strictEqual(env.root.querySelector('[data-tiles-cleanup-warning]'), null);

  // Open details, click remove, cancel first, then confirm.
  env.root.querySelector('[data-action="details"][data-tile-id="tl_b20000000000000000000001"]').click();
  env.root.querySelector('[data-action="remove"][data-tile-id="tl_b20000000000000000000001"]').click();
  assert.strictEqual(env.modalRoot.querySelector('[data-modal-kind="remove"]') !== null, true);
  env.modalRoot.querySelector('[data-action="keep-tile"]').click();
  assert.strictEqual(env.modalRoot.querySelector('[data-modal-kind="remove"]'), null);
  env.root.querySelector('[data-action="remove"][data-tile-id="tl_b20000000000000000000001"]').click();
  env.modalRoot.querySelector('[data-action="confirm-remove"]').click();
  await flush(); await flush();
  assert(calls.some((c) => c.url === '/app/tiles/api/tiles/tl_b20000000000000000000001' && c.method === 'DELETE'));
  assert(env.root.querySelector('[data-tiles-receipt="journal.window.tiles.remove.receipt"]'));
  const warning = env.root.querySelector('[data-tiles-cleanup-warning]');
  assert.strictEqual(warning.getAttribute('role'), 'alert');
  assert.strictEqual(warning.textContent, env.win.JournalI18n.render('journal.window.settings.settings.feedback.cleanup.failed'));
});

test('raw CAR upload enforces 6 MiB pre-check, sends application/vnd.ipld.car, sanitizes filename, handles 413 fallback, and displays CID mismatch inline', async () => {
  const calls = [];
  let mode = 'cid';
  const env = makeEnv({
    fetchImpl: (url, opts) => {
      calls.push({ url, method: opts.method, headers: opts.headers, body: opts.body });
      if (url === '/app/tiles/api/list') return jsonResp(200, { pins_rev: 'r1', suggested: [], installed: [] });
      if (mode === 'plain413') {
        return Promise.resolve(new Response('length limit exceeded', { status: 413 }));
      }
      if (mode === 'cid') {
        return jsonResp(400, {
          reason_code: 'cid_mismatch',
          error: env.win.JournalI18n.render('journal.window.tiles.err.cidmismatch'),
          detail: 'digest mismatch',
        });
      }
      return jsonResp(201, { tile: sampleInstalledFile() });
    },
  });
  await env.mount();

  env.root.querySelector('[data-action="open-add"]').click();
  const fileInput = env.modalRoot.querySelector('#tiles-file-input');
  // Oversized file (> 6 MiB) rejected client-side without fetch.
  fileInput.files = [{ name: 'huge.tile', size: 6 * 1024 * 1024 + 1 }];
  fileInput.fire('change');
  assert.strictEqual(env.modalRoot.querySelector('[data-add-error="file_too_large"]') !== null, true);
  env.modalRoot.querySelector('[data-action="submit-add"]').click();
  await flush();
  assert.strictEqual(calls.filter((c) => c.url.includes('/import/file')).length, 0);

  // Exact 6 MiB boundary passes client pre-check and reaches fetch; plain-text 413 renders too-large copy.
  mode = 'plain413';
  const fileInputExact = env.modalRoot.querySelector('#tiles-file-input');
  fileInputExact.files = [{ name: 'exact6m.tile', size: 6 * 1024 * 1024 }];
  fileInputExact.fire('change');
  assert.strictEqual(env.modalRoot.querySelector('[data-add-error="file_too_large"]'), null);
  env.modalRoot.querySelector('[data-action="submit-add"]').click();
  await flush(); await flush();
  const err413 = env.modalRoot.querySelector('[data-add-error]');
  assert(err413);
  assert(err413.textContent.includes(env.win.JournalI18n.render('journal.window.tiles.add.file.too.large')));

  // Valid size CAR hitting CID mismatch renders error inline with raw CAR header (never multipart).
  mode = 'cid';
  const rawFile = { name: 'c\u00e9d/bad.tile', size: 2048 };
  const fileInput2 = env.modalRoot.querySelector('#tiles-file-input');
  fileInput2.files = [rawFile];
  fileInput2.fire('change');
  const pinCheck = env.modalRoot.querySelector('#tiles-add-pin');
  pinCheck.checked = true;
  pinCheck.fire('change');
  env.modalRoot.querySelector('[data-action="submit-add"]').click();
  await flush(); await flush();

  const upload = calls.find((c) => c.url === '/app/tiles/api/import/file?pin=true');
  assert(upload);
  assert.strictEqual(new Headers(upload.headers).get('Content-Type'), 'application/vnd.ipld.car');
  assert.strictEqual(new Headers(upload.headers).get('X-Tile-Filename'), 'cdbad.tile');
  assert.strictEqual(upload.body, rawFile);
  const errEl = env.modalRoot.querySelector('[data-add-error="cid_mismatch"]');
  assert(errEl);
  assert(errEl.textContent.includes(env.win.JournalI18n.render('journal.window.tiles.err.cidmismatch')));

  // Successful upload closes dialog and sets pinned receipt.
  mode = 'ok';
  env.modalRoot.querySelector('[data-action="submit-add"]').click();
  await flush(); await flush();
  assert.ok(!env.modalRoot.querySelector('[data-modal-kind="add"]'));
  assert(env.root.querySelector('[data-tiles-receipt="journal.window.tiles.add.receipt.pinned"]'));
});

test('public address add validates URI, handles 409 duplicate jump, and imports Minesweeper', async () => {
  const calls = [];
  const existing = sampleInstalledAtproto();
  let dup = true;
  const env = makeEnv({
    fetchImpl: (url, opts) => {
      calls.push({ url, method: opts.method, body: opts.body });
      if (url === '/app/tiles/api/list') return jsonResp(200, { pins_rev: 'r1', suggested: [], installed: [existing] });
      if (dup) {
        return jsonResp(409, {
          reason_code: 'duplicate_tile',
          error: env.win.JournalI18n.render('journal.window.tiles.err.duplicatetile'),
          detail: '',
          meta: { existing_tile_id: existing.tile_id },
        });
      }
      return jsonResp(201, { tile: existing });
    },
  });
  await env.mount();

  env.root.querySelector('[data-action="open-add"]').click();
  env.modalRoot.querySelector('[data-add-tab="address"]').click();
  const input = env.modalRoot.querySelector('#tiles-at-input');
  input.value = 'https://not-atproto.example';
  input.fire('input');
  env.modalRoot.querySelector('[data-action="submit-add"]').click();
  await flush();
  assert(env.modalRoot.querySelector('[data-add-error="invalid_at_uri"]'));
  assert.strictEqual(calls.filter((c) => c.url.includes('/import/atproto')).length, 0);

  const input2 = env.modalRoot.querySelector('#tiles-at-input');
  input2.value = 'at://alice.example/ing.dasl.masl/3mcjwwoqjqs2v';
  input2.fire('input');
  env.modalRoot.querySelector('[data-action="submit-add"]').click();
  await flush(); await flush();
  const jump = env.modalRoot.querySelector('[data-action="jump-duplicate"]');
  assert(jump);
  jump.click();
  assert.ok(!env.modalRoot.querySelector('[data-modal-kind="add"]'));
  assert(env.root.querySelector(`[data-tile-details="${existing.tile_id}"]`));

  // Import succeeds when not duplicate.
  dup = false;
  env.root.querySelector('[data-action="open-add"]').click();
  env.modalRoot.querySelector('[data-add-tab="address"]').click();
  const input3 = env.modalRoot.querySelector('#tiles-at-input');
  input3.value = 'at://alice.example/ing.dasl.masl/3mcjwwoqjqs2v';
  input3.fire('input');
  env.modalRoot.querySelector('[data-action="submit-add"]').click();
  await flush(); await flush();
  const imp = calls.filter((c) => c.url === '/app/tiles/api/import/atproto').pop();
  assert.deepStrictEqual(JSON.parse(imp.body), {
    uri: 'at://alice.example/ing.dasl.masl/3mcjwwoqjqs2v',
    pin: false,
  });
  assert(env.root.querySelector('[data-tiles-receipt="journal.window.tiles.add.receipt"]'));
});

test('open uses tile.open with id (never requestId) and handles opened, unsupported, unavailable, offline, mismatch, and TypeError', async () => {
  const sent = [];
  let responder = (msg) => ({ type: 'tile.result', id: msg.id, status: 'opened' });
  const env = makeEnv({
    fetchImpl: () => jsonResp(200, { pins_rev: 'r1', suggested: [], installed: [sampleInstalledAtproto()] }),
    hostImpl: {
      version: 2,
      types: ['tile.open'],
      send: (msg) => { sent.push(msg); return responder(msg); },
    },
  });
  await env.mount();

  const openBtn = () => env.root.querySelector('[data-action="open"]');
  openBtn().click();
  await flush(); await flush();
  assert.strictEqual(sent.length, 1);
  assert.strictEqual(sent[0].type, 'tile.open');
  assert.strictEqual(typeof sent[0].id, 'string');
  assert.strictEqual(sent[0].requestId, undefined);
  assert.strictEqual(sent[0].tileId, 'tl_b20000000000000000000002');
  assert(env.root.querySelector('[data-tiles-receipt="journal.window.tiles.receipt.opened"]'));

  // Top-level {type: "unsupported"}
  responder = (msg) => ({ type: 'unsupported', id: msg.id });
  openBtn().click();
  await flush(); await flush();
  assert.strictEqual(env.modalRoot.querySelector('[data-placeholder-variant="unsupported"]') !== null, true);
  env.modalRoot.querySelector('[data-modal-close]').click();

  // {type: "tile.result", status: "unsupported", reason: "platform_gate"}
  responder = (msg) => ({ type: 'tile.result', id: msg.id, status: 'unsupported', reason: 'platform_gate' });
  openBtn().click();
  await flush(); await flush();
  assert(env.modalRoot.querySelector('[data-placeholder-variant="unsupported"]'));
  env.modalRoot.querySelector('[data-modal-close]').click();

  // journal_offline maps to offline corpus key
  responder = (msg) => ({ type: 'tile.result', id: msg.id, status: 'unavailable', reason: 'journal_offline' });
  openBtn().click();
  await flush(); await flush();
  assert(env.modalRoot.querySelector('[data-placeholder-variant="offline"]'));
  assert(env.modalRoot.querySelector('[data-i18n-key="journal.window.tiles.placeholder.offline.body"]'));
  env.modalRoot.querySelector('[data-modal-close]').click();

  // busy maps to unavailable with retry
  responder = (msg) => ({ type: 'tile.result', id: msg.id, status: 'unavailable', reason: 'busy' });
  openBtn().click();
  await flush(); await flush();
  assert(env.modalRoot.querySelector('[data-placeholder-variant="unavailable"]'));
  assert(env.modalRoot.querySelector('[data-action="retry-open"]'));
  env.modalRoot.querySelector('[data-modal-close]').click();

  // TypeError on legacy shim falls back cleanly to unsupported
  responder = () => { throw new TypeError('missing id'); };
  openBtn().click();
  await flush(); await flush();
  assert(env.modalRoot.querySelector('[data-placeholder-variant="unsupported"]'));
});

test('native host without tile.open in types shows unsupported modal without calling send()', async () => {
  let called = false;
  const env = makeEnv({
    fetchImpl: () => jsonResp(200, { pins_rev: 'r1', suggested: [], installed: [sampleInstalledAtproto()] }),
    hostImpl: { version: 2, types: ['import.pick'], send: () => { called = true; } },
  });
  await env.mount();
  env.root.querySelector('[data-action="open"]').click();
  await flush();
  assert.strictEqual(called, false);
  assert(env.modalRoot.querySelector('[data-placeholder-variant="unsupported"]'));
});

test("a tile the app can't open can still be pinned and removed from its explanation", async () => {
  const tile = sampleInstalledAtproto();
  const env = makeEnv({
    hostImpl: { version: 2, types: ['import.pick'], send: () => {} },
    fetchImpl: (url, opts) => {
      if (url.endsWith('/pin')) {
        tile.state.pinned = JSON.parse(opts.body).pinned;
        return jsonResp(200, { tile });
      }
      return jsonResp(200, { pins_rev: 'r1', suggested: [], installed: [tile] });
    },
  });
  await env.mount();
  env.root.querySelector('[data-action="open"]').click();
  await flush();
  const pin = () => env.modalRoot.querySelector('[data-action="placeholder-pin"]');
  const before = pin().getAttribute('aria-pressed');
  pin().click();
  await flush(); await flush();
  assert.notStrictEqual(pin().getAttribute('aria-pressed'), before);
  assert.strictEqual(pin().getAttribute('aria-pressed'), String(tile.state.pinned));
  env.modalRoot.querySelector('[data-action="placeholder-remove"]').click();
  assert(env.modalRoot.querySelector('[data-modal-kind="remove"]'));
});

test('a web browser offers no open button and says where tiles open; the app is unchanged', async () => {
  const listImpl = () => jsonResp(200, { pins_rev: 'r1', suggested: [], installed: [sampleInstalledAtproto()] });
  const browser = makeEnv({ fetchImpl: listImpl });
  await browser.mount();
  assert.strictEqual(browser.root.querySelector('[data-action="open"]'), null);
  assert(browser.root.querySelector('[data-action="pin"]'));
  assert(browser.root.querySelector('[data-i18n-key="journal.window.tiles.lede.browser"]'));

  const app = makeEnv({
    fetchImpl: listImpl,
    hostImpl: { version: 2, types: ['tile.open'], send: () => {} },
  });
  await app.mount();
  assert(app.root.querySelector('[data-action="open"]'));
  assert(app.root.querySelector('[data-i18n-key="journal.window.tiles.lede"]'));
});

test("a tile's details link to solstone://tile/<id> in a browser on a Mac only", async () => {
  const tile = sampleInstalledAtproto();
  const macLink = async (options) => {
    const env = makeEnv({
      fetchImpl: () => jsonResp(200, { pins_rev: 'r1', suggested: [], installed: [tile] }),
      ...options,
    });
    await env.mount();
    env.root.querySelector('[data-action="details"]').click();
    assert(env.root.querySelector('[data-tile-details]'));
    return env.root.querySelector('[data-mac-open-link]');
  };
  const mac = { platform: 'MacIntel', maxTouchPoints: 0 };
  const link = await macLink({ navigatorImpl: mac });
  assert.strictEqual(link.getAttribute('href'), `solstone://tile/${tile.tile_id}`);
  assert.strictEqual(link.hasAttribute('data-solstone-outside'), false);
  assert.strictEqual(await macLink({ navigatorImpl: { platform: 'Linux x86_64', maxTouchPoints: 0 } }), null);
  assert.strictEqual(await macLink({
    navigatorImpl: mac,
    hostImpl: { version: 2, types: ['tile.open'], send: () => {} },
  }), null);
});

test('read-only 405 disables mutating controls and open; corrupt registry renders alert with retry', async () => {
  const roEnv = makeEnv({
    hostImpl: { version: 2, types: ['tile.open'], send: () => {} },
    fetchImpl: (url, opts) => {
      if (url === '/app/tiles/api/list') return jsonResp(200, { pins_rev: 'r1', suggested: [], installed: [sampleInstalledAtproto()] });
      if (opts.method === 'PUT') return jsonResp(405, { reason_code: 'read_only', error: 'read only' });
      return jsonResp(200, {});
    },
  });
  await roEnv.mount();
  roEnv.root.querySelector('[data-action="pin"]').click();
  await flush(); await flush();
  assert(roEnv.root.querySelector('[data-tiles-readonly]'));
  assert.strictEqual(roEnv.root.querySelector('[data-action="open"]').disabled, true);
  assert.strictEqual(roEnv.root.querySelector('[data-action="pin"]').disabled, true);
  assert.strictEqual(roEnv.root.querySelector('[data-action="open-add"]').disabled, true);

  const errEnv = makeEnv({
    fetchImpl: () => jsonResp(503, {
      reason_code: 'registry_corrupt',
      error: errEnv.win.JournalI18n.render('journal.window.tiles.err.registrycorrupt'),
    }),
  });
  await errEnv.mount();
  assert(errEnv.root.querySelector('[data-tiles-load-error="registry_corrupt"]'));
  assert(errEnv.root.querySelector('[data-action="retry-load"]'));
});

test('details triggers update/check for ATProto and raw CAR update/file (with 6 MiB pre-check and 413 fallback) for owner files', async () => {
  const calls = [];
  let updateMode = 'ok';
  const env = makeEnv({
    fetchImpl: (url, opts) => {
      calls.push({ url, method: opts.method, headers: opts.headers, body: opts.body });
      if (url === '/app/tiles/api/list') {
        return jsonResp(200, { pins_rev: 'r1', suggested: [], installed: [sampleInstalledAtproto(), sampleInstalledFile()] });
      }
      if (url.endsWith('/update/check')) return jsonResp(200, { updated: false, already_current: true });
      if (url.endsWith('/update/file')) {
        if (updateMode === 'plain413') {
          return Promise.resolve(new Response('length limit exceeded', { status: 413 }));
        }
        return jsonResp(200, { status: 'pending' });
      }
      return jsonResp(200, {});
    },
  });
  await env.mount();

  env.root.querySelector('[data-action="details"][data-tile-id="tl_b20000000000000000000002"]').click();
  env.root.querySelector('[data-action="update-check"]').click();
  await flush(); await flush();
  assert(calls.some((c) => c.url === '/app/tiles/api/tiles/tl_b20000000000000000000002/update/check' && c.method === 'POST'));
  assert(env.root.querySelector('[data-tiles-receipt="journal.window.tiles.receipt.up.to.date"]'));

  env.root.querySelector('[data-action="details"][data-tile-id="tl_b20000000000000000000003"]').click();
  // Oversized update file (> 6 MiB) is refused client-side without fetch and shows too-large receipt.
  env.root.querySelector('[data-action="update-file"]').click();
  const updOver = env.modalRoot.querySelector('[data-tiles-update-input]');
  updOver.files = [{ name: 'huge-v2.tile', size: 6 * 1024 * 1024 + 1 }];
  updOver.fire('change');
  await flush();
  assert.strictEqual(calls.filter((c) => c.url.endsWith('/update/file')).length, 0);
  assert(env.root.querySelector('[data-tiles-receipt="journal.window.tiles.add.file.too.large"]'));

  // Exact 6 MiB boundary reaches fetch; plain-text 413 renders too-large receipt (not offline).
  updateMode = 'plain413';
  env.root.querySelector('[data-action="update-file"]').click();
  const upd413 = env.modalRoot.querySelector('[data-tiles-update-input]');
  upd413.files = [{ name: 'exact6m-v2.tile', size: 6 * 1024 * 1024 }];
  upd413.fire('change');
  await flush(); await flush();
  assert.strictEqual(calls.filter((c) => c.url.endsWith('/update/file')).length, 1);
  const receipt413 = env.root.querySelector('[data-tiles-receipt]');
  assert(receipt413);
  assert.strictEqual(receipt413.textContent, env.win.JournalI18n.render('journal.window.tiles.add.file.too.large'));

  // Valid CAR update succeeds.
  updateMode = 'ok';
  env.root.querySelector('[data-action="update-file"]').click();
  const updInput = env.modalRoot.querySelector('[data-tiles-update-input]');
  const carFile = { name: 'gib-v2.tile', size: 1024 };
  updInput.files = [carFile];
  updInput.fire('change');
  await flush(); await flush();
  const upCall = calls.find((c) => c.url === '/app/tiles/api/tiles/tl_b20000000000000000000003/update/file' && c.body === carFile);
  assert(upCall && new Headers(upCall.headers).get('Content-Type') === 'application/vnd.ipld.car');
  assert(env.root.querySelector('[data-tiles-receipt="journal.window.tiles.update.file.loaded"]'));
});

test('more.js keeps MORE_STATE_FIELDS dark-clean and summarizes tiles only when its card is present', () => {
  const moreJs = fs.readFileSync(path.join(__dirname, '../assets/more/more.js'), 'utf8');
  const m = moreJs.match(/const MORE_STATE_FIELDS = (\[[\s\S]*?\]);/);
  assert(m, 'MORE_STATE_FIELDS present');
  const fields = JSON.parse(m[1]);
  assert.strictEqual(fields.some((f) => f.view === 'tiles' || String(f.url).includes('/app/tiles/')), false);
  assert(moreJs.includes('.more-card[data-app-name="tiles"]'));
  assert(moreJs.includes('journal.window.more.tiles.state.counts'));
  assert(moreJs.includes('journal.window.more.tiles.state.suggested'));
  assert(moreJs.includes('journal.window.more.tiles.state.updates'));
  assert(moreJs.includes('journal.window.more.tiles.state.empty'));
});

test('tiles.js refreshes on visibility/focus/pageshow when idle and protects modals, errors, throttle, and ordering', async () => {
  let clock = 5000;
  let installed = [sampleInstalledFile()];
  let listCalls = 0;
  let nextMode = 'ok';
  let deferredResolvers = [];

  const env = makeEnv({
    nowImpl: () => clock,
    fetchImpl: async (url, opts) => {
      if (url === '/app/tiles/api/tiles/tl_b20000000000000000000003' && opts && opts.method === 'DELETE') {
        installed = [];
        return jsonResp(200, { ok: true, tile_id: 'tl_b20000000000000000000003' });
      }
      if (url === '/app/tiles/api/list') {
        listCalls += 1;
        if (nextMode === 'defer') {
          return new Promise((resolve) => { deferredResolvers.push(resolve); });
        }
        if (nextMode === '500') {
          return jsonResp(500, { error: 'boom', reason_code: 'internal' });
        }
        if (nextMode === 'throw') {
          throw new Error('offline');
        }
        return jsonResp(200, { suggested: [], offers: [], installed, authoring: false });
      }
      throw new Error(`unexpected url ${url}`);
    },
  });

  await env.mount();
  assert.strictEqual(listCalls, 1);
  assert(env.root.querySelector('[data-tile-id="tl_b20000000000000000000003"]'));

  // Neither going out of sight nor focus on the way back fetches by itself.
  clock += 2000;
  env.doc.hidden = true;
  env.doc.fire('visibilitychange');
  await flush();
  assert.strictEqual(listCalls, 1);

  // Back in sight: read once, and the removed tile goes.
  installed = [];
  env.doc.hidden = false;
  env.doc.fire('visibilitychange');
  env.win.fire('focus');
  await flush(); await flush();
  assert.strictEqual(listCalls, 2);
  assert.strictEqual(env.root.querySelector('[data-tile-id="tl_b20000000000000000000003"]'), null);

  // focus triggers refresh after throttle.
  installed = [sampleInstalledFile()];
  clock += 1500;
  env.win.fire('focus');
  await flush(); await flush();
  assert.strictEqual(listCalls, 3);
  assert(env.root.querySelector('[data-tile-id="tl_b20000000000000000000003"]'));

  // pageshow with persisted=false skips; persisted=true refreshes.
  clock += 1500;
  env.win.fire('pageshow', { persisted: false });
  await flush();
  assert.strictEqual(listCalls, 3);
  env.win.fire('pageshow', { persisted: true });
  await flush(); await flush();
  assert.strictEqual(listCalls, 4);

  // Background 500 and network error preserve the existing rendered list without showing loadError.
  for (const mode of ['500', 'throw']) {
    nextMode = mode;
    clock += 1500;
    env.win.fire('focus');
    await flush(); await flush();
    assert(env.root.querySelector('[data-tile-id="tl_b20000000000000000000003"]'));
    assert.strictEqual(env.root.querySelector('[data-action="retry-load"]'), null);
  }
  assert.strictEqual(listCalls, 6);

  // Slow background refresh arriving while Add modal is open does not wipe modal DOM or input.
  nextMode = 'defer';
  clock += 1500;
  env.win.fire('focus');
  await flush();
  assert.strictEqual(listCalls, 7);
  assert.strictEqual(deferredResolvers.length, 1);

  env.root.querySelector('[data-action="open-add"]').click();
  const modalBefore = env.modalRoot.querySelector('[data-modal-kind="add"]');
  assert(modalBefore);
  const fileInput = env.modalRoot.querySelector('#tiles-file-input');
  assert(fileInput);
  fileInput.value = 'draft.tile';

  // Resolving the deferred background refresh leaves modal intact and skips render.
  deferredResolvers.shift()(await jsonResp(200, { suggested: [], offers: [], installed: [], authoring: false }));
  await flush(); await flush();
  assert.strictEqual(env.modalRoot.querySelector('[data-modal-kind="add"]'), modalBefore);
  assert.strictEqual(fileInput.value, 'draft.tile');

  // Focus while modal is open does not fetch.
  clock += 1500;
  env.win.fire('focus');
  await flush();
  assert.strictEqual(listCalls, 7);

  // Close modal with Escape, start a slow background refresh, remove the tile (explicit loadList),
  // then resolve the stale background refresh containing the deleted tile: it must be discarded.
  env.doc.fire('keydown', { key: 'Escape' });
  assert.ok(!env.modalRoot.querySelector('[data-modal-kind="add"]'));
  nextMode = 'defer';
  clock += 1500;
  env.win.fire('focus');
  await flush();
  assert.strictEqual(listCalls, 8);
  const staleResolve = deferredResolvers.shift();
  // While request 8 is in flight, another focus is skipped (dedup).
  clock += 1500;
  env.win.fire('focus');
  await flush();
  assert.strictEqual(listCalls, 8);
  // Explicit remove succeeds and triggers a newer loadList() (call 9) returning empty list.
  nextMode = 'ok';
  env.root.querySelector('[data-action="details"][data-tile-id="tl_b20000000000000000000003"]').click();
  env.root.querySelector('[data-action="remove"][data-tile-id="tl_b20000000000000000000003"]').click();
  const confirmRemove = env.modalRoot.querySelector('[data-action="confirm-remove"]');
  assert(confirmRemove);
  confirmRemove.click();
  await flush(); await flush();
  assert.strictEqual(listCalls, 9);
  assert.strictEqual(env.root.querySelector('[data-tile-id="tl_b20000000000000000000003"]'), null);
  // Late stale response 8 with the deleted tile is discarded.
  staleResolve(await jsonResp(200, { suggested: [], offers: [], installed: [sampleInstalledFile()], authoring: false }));
  await flush(); await flush();
  assert.strictEqual(env.root.querySelector('[data-tile-id="tl_b20000000000000000000003"]'), null);
});

test('failed suggested tile action is told once, and closing the message ends it', async () => {
  const suggested = [sampleSuggested()];
  const env = makeEnv({
    fetchImpl: (url) => {
      if (url === '/app/tiles/api/list') return jsonResp(200, { pins_rev: 'r1', suggested, offers: [], installed: [] });
      if (url.endsWith('/approve')) return jsonResp(507, { error: 'could not install right now', reason_code: 'library_quota_exceeded' });
      return jsonResp(200, {});
    },
  });
  await env.mount();

  env.root.querySelector('[data-action="approve"][data-tile-id="tl_a10000000000000000000001"]').click();
  await flush(); await flush();

  const [told, ...more] = env.root.querySelectorAll('[role="alert"]');
  assert.strictEqual(told.textContent, 'could not install right now');
  assert.strictEqual(more.length, 0);

  told.querySelector('.tiles-band-close').click();
  assert.strictEqual(env.root.querySelector('[role="alert"]'), null);
});

// ---- changes whose reply is lost


// A journal that keeps its library and counts what it commits. `mode` is what
// becomes of the reply to the next change.
function tileJournal() {
  const offer = { id: 'gib', name: 'cat', manifest_cid: 'offered', theme_color: '#466155' };
  const aside = { id: 'kite', name: 'kite', manifest_cid: 'aside', theme_color: '#466155' };
  const journal = {
    mode: 'ok',
    commits: [],
    sent: [],
    bodies: [],
    late: [],
    reads: 0,
    suggested: [sampleSuggested()],
    offers: [offer],
    dismissed: [aside],
    installed: [sampleInstalledAgentPending(), sampleInstalledFile()],
  };
  const find = (id) => journal.installed.find((tile) => tile.tile_id === id);

  function commit(url, method, body) {
    const id = url.split('/')[5];
    journal.commits.push(`${method} ${url.replace('/app/tiles/api/', '')}`);
    if (url.includes('/offers/')) {
      const item = [...journal.offers, ...journal.dismissed].find((one) => one.id === id);
      journal.offers = journal.offers.filter((one) => one !== item);
      journal.dismissed = journal.dismissed.filter((one) => one !== item);
      if (body.action === 'dismiss') journal.dismissed.push(item);
      if (body.action === 'restore') journal.offers.push(item);
      if (body.action === 'add') {
        journal.installed.push({ ...sampleInstalledFile(), tile_id: 'tl_b2000000000000000000000f', active: { ...sampleInstalledFile().active, manifest_cid: offer.manifest_cid, name: offer.name }, state: { kind: 'installed', pinned: body.pin } });
      }
    } else if (url.includes('/import/file')) {
      journal.installed.push({ ...sampleInstalledFile(), tile_id: 'tl_b2000000000000000000000e', origin: { kind: 'owner_file', filename_hint: 'new.tile' }, state: { kind: 'installed', pinned: url.endsWith('?pin=true') } });
    } else if (url.includes('/import/atproto')) {
      journal.installed.push({ ...sampleInstalledAtproto(), tile_id: 'tl_b2000000000000000000000d', state: { kind: 'installed', pinned: body.pin } });
    } else if (url.endsWith('/update/approve')) {
      find(id).active = find(id).pending.package;
      delete find(id).pending;
    } else if (url.endsWith('/update/dismiss')) {
      delete find(id).pending;
    } else if (url.endsWith('/pin')) {
      find(id).state.pinned = body.pinned;
    } else if (method === 'DELETE') {
      journal.installed = journal.installed.filter((tile) => tile.tile_id !== id);
    } else {
      const [tile] = journal.suggested.splice(0, 1);
      if (url.endsWith('/approve')) journal.installed.push({ ...tile, state: { kind: 'installed', pinned: body.pin } });
    }
  }

  journal.fetch = (url, opts) => {
    const method = opts.method || 'GET';
    if (method === 'GET') {
      journal.reads += 1;
      if (journal.readFails) return Promise.reject(new TypeError('Failed to fetch'));
      return Promise.resolve(journal.readWait)
        .then(() => jsonResp(200, { suggested: journal.suggested, offers: journal.offers, dismissed_offers: journal.dismissed, installed: journal.installed }));
    }
    journal.sent.push(`${method} ${url}`);
    const body = typeof opts.body === 'string' ? JSON.parse(opts.body) : {};
    journal.bodies.push(body);
    const mode = journal.mode;
    if (mode === 'held-refused') {
      return new Promise((resolve) => { journal.late.push(() => resolve(jsonResp(400, { error: 'no', reason_code: 'invalid_request' }))); });
    }
    if (mode === 'sent-twice' || mode === 'there') {
      if (mode === 'sent-twice') commit(url, method, body);
      return jsonResp(409, { error: 'already present', reason_code: 'duplicate_tile', meta: { existing_tile_id: journal.installed.at(-1).tile_id } });
    }
    if (mode === 'held') {
      return new Promise((resolve) => { journal.late.push(() => { commit(url, method, body); resolve(jsonResp(200, {})); }); });
    }
    if (mode === 'late') journal.late.push(() => commit(url, method, body));
    else if (mode !== 'never' && mode !== 'refuse') commit(url, method, body);
    if (mode === 'answered') return jsonResp(200, { ok: true });
    if (mode === 'refuse') return jsonResp(409, { error: 'the pending version changed', reason_code: 'invalid_state' });
    if (mode === 'commit-500') return jsonResp(500, { error: 'boom' });
    if (mode === 'commit-held') return new Promise(() => {});
    if (mode === 'commit-503' || mode === 'late') return jsonResp(503, { error: 'store', reason_code: 'store_unavailable' });
    if (mode === 'commit-lost-body') {
      return Promise.resolve(new Response(new ReadableStream({ start(c) { c.error(new TypeError('network error')); } }), { status: 200 }));
    }
    return Promise.reject(new TypeError('Failed to fetch'));
  };
  return journal;
}

const SUGGESTED = 'tl_a10000000000000000000001';
const PENDING = 'tl_b20000000000000000000001';
const ADDRESS = 'at://did:plc:example0000000000000001/ing.dasl.masl/3mcjwwoqjqs2v';
const typeAddress = (env, text) => {
  const field = () => env.modalRoot.querySelector('#tiles-at-input');
  if (!env.modalRoot.querySelector('[data-modal-kind="add"]')) env.root.querySelector('[data-action="open-add"]').click();
  if (!field()) env.modalRoot.querySelector('[data-add-tab="address"]').click();
  field().value = text;
  field().fire('input');
};
const submitAdd = (env) => env.modalRoot.querySelector('[data-action="submit-add"]').click();
const typed = (env) => env.modalRoot.querySelector('#tiles-at-input')?.value;
const lookAway = async (env) => {
  for (const hidden of [true, false]) {
    env.doc.hidden = hidden;
    env.doc.fire('visibilitychange');
    await flush();
  }
  await flush();
};
const TILE_CHANGES = {
  pin: (env) => env.root.querySelector(`[data-action="pin"][data-tile-id="${PENDING}"]`).click(),
  'add a suggestion': (env) => env.root.querySelector(`[data-action="approve"][data-tile-id="${SUGGESTED}"]`).click(),
  'dismiss a suggestion': (env) => env.root.querySelector('[data-action="dismiss-suggested"]').click(),
  'dismiss an offer': (env) => env.root.querySelector('[data-action="dismiss-suggested"][data-offer-id="gib"]').click(),
  'bring an offer back': (env) => env.root.querySelector('[data-action="restore-offer"]').click(),
  'use an update': (env) => env.root.querySelector(`[data-action="update-approve"][data-tile-id="${PENDING}"]`).click(),
  'dismiss an update': (env) => env.root.querySelector('[data-action="update-dismiss"]').click(),
  remove: (env) => {
    const button = () => env.root.querySelector(`[data-action="remove"][data-tile-id="${PENDING}"]`);
    if (!button()) env.root.querySelector(`[data-action="details"][data-tile-id="${PENDING}"]`).click();
    button().click();
    env.modalRoot.querySelector('[data-action="confirm-remove"]').click();
  },
  'add a file': (env) => {
    env.root.querySelector('[data-action="open-add"]').click();
    const input = env.modalRoot.querySelector('#tiles-file-input');
    input.files = [{ name: 'new.tile', size: 10 }];
    input.fire('change');
    submitAdd(env);
  },
  'add an address': (env) => {
    typeAddress(env, ADDRESS);
    submitAdd(env);
  },
};

// As dashboard-lock.js and moves.js do it.
function lock(env) {
  env.win.solDashboardLock = { covered: true };
  env.win.fire('sol-dashboard-pin-needed');
  env.win.SolWrites.lock();
}
function unlock(env) {
  env.win.solDashboardLock.covered = false;
  env.win.fire('sol-dashboard-unlocked');
}
const waiting = (env) => [env.root, env.modalRoot].flatMap((root) => Array.from(root.querySelectorAll('button')))
  .filter((button) => button.disabled).map((button) => button.textContent);

async function tilePage() {
  const journal = tileJournal();
  const env = makeEnv({ fetchImpl: journal.fetch });
  await env.mount();
  const band = () => env.root.querySelector('[data-tiles-receipt]');
  return { env, journal, band, said: () => band()?.textContent || env.modalRoot.textContent };
}

// The view as it is opened again where the owner left it, with what `save()` said.
async function returned(journal, state) {
  const env = makeEnv({ fetchImpl: journal.fetch });
  env.win.solPlaces = { arriving: () => state && JSON.parse(JSON.stringify(state)), drew() {} };
  await env.mount();
  return env;
}
const kept = (env) => env.win.SolViews.current().ctx.kept;

const offerIds = (env, state) => env.root.querySelectorAll(`[data-tile-state="${state}"]`).map((row) => row.getAttribute('data-offer-id'));
const dismissedList = (env) => env.root.querySelector('[data-tiles-dismissed]');
const undoDismiss = (env) => env.root.querySelector('[data-action="undo-dismiss"]');
// A press with the button focused, as a browser's is.
const pressOn = async (env, button) => {
  button.focus();
  button.click();
  await flush(); await flush();
};
const offerButton = (env, action, id) => env.root.querySelectorAll(`[data-action="${action}"]`).find((button) => button.getAttribute('data-offer-id') === id);
const focusedOn = (env) => {
  const at = env.doc.activeElement;
  return at.hasAttribute('data-tiles-dismissed-summary') ? 'the dismissed list' : at.getAttribute('data-action') ? `${at.getAttribute('data-action')} ${at.getAttribute('data-offer-id') || at.getAttribute('data-tile-id')}` : at.getAttribute('id') || at.tagName;
};

test('a dismissed offer comes back by the "undo" in its message, or from a closed list, and is never added', async () => {
  const { env, journal, band } = await tilePage();
  const installed = journal.installed.length;
  journal.mode = 'answered';
  journal.dismissed = [];
  await lookAway(env);
  assert.strictEqual(dismissedList(env), null, 'no list while nothing is dismissed');
  await pressOn(env, offerButton(env, 'dismiss-suggested', 'gib'));
  assert.deepStrictEqual([offerIds(env, 'offer'), offerIds(env, 'dismissed')], [[], ['gib']]);
  assert.ok(!dismissedList(env).hasAttribute('open'));
  undoDismiss(env).click();
  await flush(); await flush();
  assert.deepStrictEqual([offerIds(env, 'offer'), dismissedList(env)], [['gib'], null]);
  assert.ok(band() && !undoDismiss(env), 'told, with nothing more to undo');

  await pressOn(env, offerButton(env, 'dismiss-suggested', 'gib'));
  env.waits.splice(0).forEach((end) => end());
  assert.strictEqual(undoDismiss(env), null, 'the message goes, and its "undo" with it');
  offerButton(env, 'restore-offer', 'gib').click();
  await flush(); await flush();
  assert.deepStrictEqual([offerIds(env, 'offer'), dismissedList(env)], [['gib'], null]);
  assert.strictEqual(journal.installed.length, installed);
  assert.deepStrictEqual(journal.bodies, [
    { manifest_cid: 'offered', action: 'dismiss' }, { manifest_cid: 'offered', action: 'restore' },
    { manifest_cid: 'offered', action: 'dismiss' }, { manifest_cid: 'offered', action: 'restore' },
  ]);
  env.leave();
});

test('with every offer dismissed, and nothing else in the view, the dismissed list is still there', async () => {
  const { env, journal } = await tilePage();
  journal.offers = [];
  journal.suggested = [];
  journal.installed = [];
  await lookAway(env);
  assert.ok(env.root.querySelector('[data-tiles-empty]'));
  assert.deepStrictEqual(offerIds(env, 'dismissed'), ['kite']);
  env.leave();
});

test('an agent\'s suggestion leaves the journal when it is dismissed, so nothing offers it back', async () => {
  const { env, journal, band } = await tilePage();
  journal.mode = 'answered';
  await pressOn(env, env.root.querySelector(`[data-action="dismiss-suggested"][data-tile-id="${SUGGESTED}"]`));
  assert.ok(band() && !undoDismiss(env));
  assert.deepStrictEqual(offerIds(env, 'dismissed'), ['kite']);
  env.leave();
});

test('focus goes on from where the owner was after a dismiss, an "undo" and a tile brought back', async () => {
  const { env, journal } = await tilePage();
  journal.mode = 'answered';
  const extra = (id) => ({ id, name: id, manifest_cid: id, theme_color: '#466155' });
  journal.offers.push(extra('lamp'), extra('moth'));
  await lookAway(env);
  await pressOn(env, offerButton(env, 'dismiss-suggested', 'lamp'));
  assert.strictEqual(focusedOn(env), 'dismiss-suggested moth', 'the next one');
  await pressOn(env, offerButton(env, 'dismiss-suggested', 'moth'));
  assert.strictEqual(focusedOn(env), 'dismiss-suggested gib', 'the one before, after the last');
  await pressOn(env, undoDismiss(env));
  assert.strictEqual(focusedOn(env), 'dismiss-suggested moth', 'the one that is back');
  await pressOn(env, offerButton(env, 'dismiss-suggested', 'moth'));
  await pressOn(env, offerButton(env, 'dismiss-suggested', 'gib'));
  assert.strictEqual(focusedOn(env), 'the dismissed list', 'where the last one went');

  const list = dismissedList(env);
  list.setAttribute('open', '');
  list.open = true;
  list.fire('toggle');
  await pressOn(env, offerButton(env, 'restore-offer', 'kite'));
  assert.ok(dismissedList(env).hasAttribute('open'), 'the list stays as the owner had it');
  assert.strictEqual(focusedOn(env), 'restore-offer lamp', 'the next one in the list');
  for (const id of ['lamp', 'moth', 'gib']) await pressOn(env, offerButton(env, 'restore-offer', id));
  assert.strictEqual(dismissedList(env), null);
  assert.strictEqual(focusedOn(env), 'dismiss-suggested gib', 'the last one that came back');
  env.leave();
});

test('a return opens the row that was open and the address that was typed, and sends nothing', async () => {
  const { env, journal } = await tilePage();
  const id = sampleInstalledFile().tile_id;
  assert.ok(!kept(env).save().unfinished && !kept(env).blocks());
  env.root.querySelector(`[data-action="details"][data-tile-id="${id}"]`).click();
  env.root.querySelector('[data-action="open-add"]').click();
  assert.ok(!kept(env).save().unfinished, 'an empty dialog is nothing to miss');
  env.modalRoot.querySelector('[data-add-tab="address"]').click();
  const input = env.modalRoot.querySelector('#tiles-at-input');
  input.value = 'at://alice.example/ing';
  input.fire('input');
  const pin = env.modalRoot.querySelector('#tiles-add-pin');
  pin.checked = true;
  pin.fire('change');
  const { state, unfinished } = kept(env).save();
  assert.ok(unfinished && !kept(env).blocks(), 'it is kept, so nobody has to be asked');
  env.leave();

  const again = await returned(journal, state);
  assert.strictEqual(again.root.querySelector(`[data-action="details"][data-tile-id="${id}"]`).getAttribute('aria-expanded'), 'true');
  assert.strictEqual(again.modalRoot.querySelector('#tiles-at-input').value, 'at://alice.example/ing');
  assert.strictEqual(again.modalRoot.querySelector('#tiles-add-pin').checked, true);
  assert.deepStrictEqual(journal.sent, []);
  again.modalRoot.querySelector('[data-action="cancel-add"]').click();
  assert.strictEqual(again.modalRoot.querySelector('[data-modal-kind]'), null);
  assert.ok(!kept(again).save().unfinished);
  // A link names the view and no place.
  again.leave();
  const linked = await returned(journal, null);
  assert.strictEqual(linked.root.querySelector('[data-action="details"][aria-expanded="true"]'), null);
  assert.strictEqual(linked.modalRoot.querySelector('[data-modal-kind]'), null);
});

test('leaving asks about a chosen file, which is never kept, until it is sent', async () => {
  const { env, journal } = await tilePage();
  env.root.querySelector('[data-action="open-add"]').click();
  const input = env.modalRoot.querySelector('#tiles-file-input');
  input.files = [{ name: 'mine.tile', size: 10 }];
  input.fire('change');
  assert.strictEqual(kept(env).blocks(), true);
  const { state } = kept(env).save();
  assert.ok(!JSON.stringify(state).includes('mine.tile'));
  env.modalRoot.querySelector('[data-action="submit-add"]').click();
  assert.strictEqual(kept(env).blocks(), false, 'it goes on without the page');
  assert.strictEqual(kept(env).save().state.add, null);
  await flush(); await flush();
  assert.strictEqual(journal.commits.length, 1);
  env.leave();
  const again = await returned(journal, state);
  assert.ok(again.modalRoot.querySelector('#tiles-file-input'), 'the file is chosen again there');
  assert.strictEqual(kept(again).blocks(), false);
});

test('a question about removing a tile is never kept, nor a row whose tile has gone', async () => {
  const { env, journal } = await tilePage();
  const id = sampleInstalledFile().tile_id;
  env.root.querySelector(`[data-action="details"][data-tile-id="${id}"]`).click();
  env.root.querySelector('[data-action="remove"]').click();
  assert.ok(env.modalRoot.querySelector('[data-modal-kind="remove"]'));
  const { state, unfinished } = kept(env).save();
  assert.deepStrictEqual([JSON.parse(JSON.stringify(state)), unfinished, kept(env).blocks()], [{ expanded: id, add: null }, false, false]);
  env.leave();
  const again = await returned(journal, state);
  assert.strictEqual(again.modalRoot.querySelector('[data-modal-kind]'), null);
  again.leave();
  journal.installed = journal.installed.filter((tile) => tile.tile_id !== id);
  const gone = await returned(journal, state);
  assert.strictEqual(kept(gone).save().state.expanded, null);
});

test('every tile and every button in it has a name that puts the owner back on it', async () => {
  const { env, journal } = await tilePage();
  const rows = env.root.querySelectorAll('[data-place]').map((row) => row.getAttribute('data-place'));
  assert.strictEqual(rows.length, journal.suggested.length + journal.offers.length + journal.dismissed.length + journal.installed.length);
  assert.strictEqual(new Set(rows).size, rows.length);
  const buttons = env.root.querySelectorAll('[data-action]');
  assert.ok(buttons.length && buttons.every((button) => button.getAttribute('data-place-part') === button.getAttribute('data-action')));
});

test('a lock with the add dialog open: what is typed stays, and the library behind it is read again', async () => {
  const { env, journal } = await tilePage();
  env.root.querySelector('[data-action="open-add"]').click();
  const dialog = env.modalRoot.querySelector('[data-modal-kind="add"]');
  const input = env.modalRoot.querySelector('#tiles-file-input');
  input.value = 'draft.tile';
  journal.installed = [];
  const reads = journal.reads;
  lock(env);
  unlock(env);
  await flush(); await flush();
  assert.strictEqual(journal.reads, reads + 1);
  assert.strictEqual(env.modalRoot.querySelector('[data-modal-kind="add"]'), dialog);
  assert.strictEqual(input.value, 'draft.tile');
  assert.ok(!env.root.querySelector(`[data-tile-id="${PENDING}"]`), 'the page shows what the journal holds');
  env.leave();
});

test('a file the browser sent twice: the second copy says it is there, and it is told as added', async () => {
  const { env, journal, band } = await tilePage();
  journal.mode = 'sent-twice';
  TILE_CHANGES['add a file'](env);
  await flush(); await flush();
  assert.strictEqual(journal.sent.length, 1);
  assert(band() && band().getAttribute('role') === 'status', 'a receipt, not an alert');
  assert.ok(!env.modalRoot.querySelector('[data-modal-kind="add"]'));
  env.leave();
});

test('a question opened while the return read is out: it stays, and the library is read again after it', async () => {
  const { env, journal } = await tilePage();
  env.root.querySelector(`[data-action="details"][data-tile-id="${PENDING}"]`).click();
  const { reads } = journal;
  let answer;
  journal.readWait = new Promise((resolve) => { answer = resolve; });
  lock(env);
  unlock(env);
  await flush();
  assert.strictEqual(journal.reads, reads + 1);
  env.root.querySelector(`[data-action="remove"][data-tile-id="${PENDING}"]`).click();
  const button = env.modalRoot.querySelector('[data-action="confirm-remove"]');
  answer();
  await flush(); await flush();
  assert.strictEqual(env.modalRoot.querySelector('[data-action="confirm-remove"]'), button);
  env.doc.fire('keydown', { key: 'Escape' });
  await flush();
  assert.strictEqual(journal.reads, reads + 2);
  env.leave();
});

test('a lock with a question open: the question stays, and the library is read once it is answered', async () => {
  const { env, journal } = await tilePage();
  env.root.querySelector(`[data-action="details"][data-tile-id="${PENDING}"]`).click();
  env.root.querySelector(`[data-action="remove"][data-tile-id="${PENDING}"]`).click();
  const button = env.modalRoot.querySelector('[data-action="confirm-remove"]');
  const reads = journal.reads;
  lock(env);
  unlock(env);
  await flush(); await flush();
  assert.strictEqual(journal.reads, reads);
  assert.strictEqual(env.modalRoot.querySelector('[data-action="confirm-remove"]'), button);
  env.doc.fire('keydown', { key: 'Escape' });
  await flush();
  assert.strictEqual(journal.reads, reads + 1);
  env.leave();
});

for (const [name, press] of Object.entries(TILE_CHANGES)) {
  // Another file can have the same name, so the library can't show that this one is in it.
  const shows = name !== 'add a file';
  for (const mode of ['commit-500', 'commit-503', 'commit-lost-body', 'commit-no-answer']) {
    test(`${name}, ${mode}: ${shows ? 'told as done, from what the journal holds' : 'said to be unconfirmed'}, and sent once`, async () => {
      const { env, journal, band, said } = await tilePage();
      journal.mode = mode;
      press(env);
      await flush();
      assert.strictEqual(journal.commits.length, 1);
      assert.strictEqual(journal.sent.length, 1);
      if (!shows) {
        assert(!band(), 'nothing is told as done');
        assert(said().includes(env.win.SolWrites.unsettledText('unconfirmed')));
        env.leave();
        return;
      }
      assert(band() && band().getAttribute('role') === 'status', 'a receipt, not an alert');
      assert.ok(!env.modalRoot.querySelector('[data-modal-kind="add"]'));
      env.leave();
    });
  }

  // The owner can lock the page, or its PIN can be asked for again, with a
  // change on its way. The page they unlock is the same one.
  for (const lands of ['before the lock', 'only after the unlock']) {
    test(`${name}, a lock while it is out, made ${lands}: nothing is told behind it, then the library is read again and shows it`, async () => {
      const { env, journal, band, said } = await tilePage();
      const drawn = env.root.textContent;
      journal.mode = lands === 'before the lock' ? 'commit-held' : 'held';
      press(env);
      await flush();
      lock(env);
      await flush();
      const reads = journal.reads;
      assert(!band(), 'nothing is told behind the lock');
      unlock(env);
      await flush(); await flush();
      assert.strictEqual(journal.reads, reads + 1, 'read once');
      assert.deepStrictEqual(waiting(env), []);
      if (journal.late.length) {
        assert(said().includes(env.win.SolWrites.unsettledText('unconfirmed')));
        journal.late.splice(0).forEach((land) => land());
        await flush();
        assert(said().includes(env.win.SolWrites.unsettledText('unconfirmed')), 'its late answer tells nothing');
        lock(env);
        unlock(env);
        await flush(); await flush();
      }
      if (shows) assert(band() && band().getAttribute('role') === 'status', 'a receipt, not an alert');
      else assert(said().includes(env.win.SolWrites.unsettledText('unconfirmed')));
      assert.notStrictEqual(env.root.textContent, drawn, 'the page shows what the journal holds');
      assert.strictEqual(journal.sent.length, 1);
      env.leave();
    });
  }

  test(`${name}, no answer and nothing to show for it: said to be unconfirmed, sent once, and free to press again`, async () => {
    const { env, journal, said } = await tilePage();
    journal.mode = 'never';
    press(env);
    await flush();
    assert.strictEqual(journal.sent.length, 1);
    assert(said().includes(env.win.SolWrites.unsettledText('unconfirmed')));
    assert.strictEqual(env.root.querySelectorAll('[disabled]').length, 0);
    env.leave();
  });

  for (const ends of ['refused', 'out for good']) {
    test(`${name}, a lock while it is out, ${ends}: the next press asks first and doesn't pass it, ${ends === 'refused' ? 'and goes once that is known' : 'and says that nothing was sent'}`, async () => {
      const { env, journal, said } = await tilePage();
      let asked = 0;
      env.win.SolQuestion = { ask: async () => { asked += 1; return true; } };
      const waits = [];
      const setTimeoutNow = env.win.setTimeout;
      env.win.setTimeout = (fn, ms, ...args) => (ms === 30000 ? waits.push(fn) : setTimeoutNow(fn, ms, ...args));
      const again = async () => {
        const submit = env.modalRoot.querySelector('[data-action="submit-add"]');
        if (submit) submit.click();
        else press(env);
        await flush(); await flush();
      };
      journal.mode = 'held-refused';
      press(env);
      await flush();
      lock(env);
      unlock(env);
      await flush(); await flush();
      journal.mode = 'commit-500';
      await again();
      assert.deepStrictEqual([asked, journal.sent.length, journal.commits.length], [1, 1, 0], 'nothing passes the one that is out');
      if (ends === 'out for good') {
        waits.splice(0).forEach((fn) => fn());
        await flush(); await flush();
        assert.deepStrictEqual([journal.sent.length, journal.commits.length], [1, 0], 'nothing goes');
        assert(said().includes(env.win.SolWrites.unsettledText('not_sent')), said());
        assert.strictEqual(env.root.querySelectorAll('[disabled]').length, 0);
      }
      journal.late.splice(0).forEach((answer) => answer());
      await flush(); await flush();
      if (ends === 'out for good') {
        assert.strictEqual(journal.sent.length, 1, 'nor by itself');
        await again();
      }
      assert.deepStrictEqual([asked, journal.sent.length, journal.commits.length], [1, 2, 1]);
      env.leave();
    });
  }

  test(`${name}, back in sight while it is out: the library is read once it has been answered`, async () => {
    const { env, journal } = await tilePage();
    journal.mode = 'held-refused';
    press(env);
    await flush();
    const { reads } = journal;
    for (const hidden of [true, false]) {
      env.doc.hidden = hidden;
      env.doc.fire('visibilitychange');
      await flush();
    }
    assert.strictEqual(journal.reads, reads, 'not while it is out');
    journal.late.splice(0).forEach((land) => land());
    await flush(); await flush();
    assert.strictEqual(journal.reads, reads + 1);
    assert.deepStrictEqual(waiting(env), []);
    env.leave();
  });

  if (name === 'pin') continue;
  for (const yes of [false, true]) {
    test(`${name}, pressed again after that: ${yes ? 'sent once more on a yes' : 'nothing is sent without a yes'}`, async () => {
      const { env, journal } = await tilePage();
      let asked = 0;
      env.win.SolQuestion = { ask: async () => { asked += 1; return yes || null; } };
      journal.mode = 'never';
      press(env);
      await flush();
      // The add dialog is still open with its file; the others are pressed anew.
      const submit = env.modalRoot.querySelector('[data-action="submit-add"]');
      if (submit) submit.click();
      else press(env);
      await flush();
      assert.strictEqual(asked, 1);
      assert.strictEqual(journal.sent.length, yes ? 2 : 1);
      env.leave();
    });
  }
}

for (const [name, first, own] of [
  ['a remove', TILE_CHANGES.remove, null],
  ['an address added', TILE_CHANGES['add an address'], ADDRESS],
]) {
  test(`${name} is found done while another address is being typed: it is told, and what is typed stays`, async () => {
    const { env, journal, band } = await tilePage();
    journal.mode = 'late';
    first(env);
    await flush();
    assert.strictEqual(typed(env), own || undefined);
    typeAddress(env, 'at://another');
    journal.late.shift()();
    await lookAway(env);
    assert.strictEqual(typed(env), 'at://another');
    assert.ok(!env.modalRoot.querySelector('[data-add-error]'), 'the doubt about the first is gone');
    env.doc.fire('keydown', { key: 'Escape' });
    await flush();
    assert.strictEqual(band()?.getAttribute('role'), 'status');
    env.leave();
  });
}

test('a second address with no answer, sent from the dialog of a first one that was added: both endings are told', async () => {
  const { env, journal, band } = await tilePage();
  journal.mode = 'late';
  TILE_CHANGES['add an address'](env);
  await flush();
  journal.late.shift()();
  journal.mode = 'never';
  const other = ADDRESS.replace('3mcjwwoqjqs2v', '3another');
  typeAddress(env, other);
  submitAdd(env);
  await flush(); await flush();
  assert.strictEqual(journal.sent.length, 2);
  assert.strictEqual(typed(env), other);
  assert(env.modalRoot.querySelector('[data-add-error]')?.textContent.includes(env.win.SolWrites.unsettledText('unconfirmed')));
  assert.strictEqual(band()?.getAttribute('role'), 'status');
  assert.ok(kept(env).save().state.add === null && !kept(env).save().unfinished, 'what may be added already is not kept as typed');
  typeAddress(env, `${other}x`);
  assert.strictEqual(kept(env).save().state.add.address, `${other}x`);
  env.leave();
});

test('a suggestion added without its answer, then "add and pin" refused: it is never told as pinned', async () => {
  const { env, journal, band } = await tilePage();
  journal.mode = 'late';
  TILE_CHANGES['add a suggestion'](env);
  await flush();
  journal.late.shift()();
  journal.mode = 'refuse';
  env.root.querySelector(`[data-action="approve-pin"][data-tile-id="${SUGGESTED}"]`).click();
  await flush(); await flush();
  assert.strictEqual(journal.installed.at(-1).state.pinned, false);
  assert.strictEqual(band()?.getAttribute('role'), 'alert');
  env.leave();
});

for (const name of ['add a file', 'add an address']) {
  test(`${name}, made without its pin, then sent again with it and refused as there: it is never told as pinned`, async () => {
    const { env, journal, band } = await tilePage();
    env.win.SolQuestion = { ask: async () => true };
    journal.mode = 'late';
    TILE_CHANGES[name](env);
    await flush();
    journal.late.shift()();
    const pin = env.modalRoot.querySelector('#tiles-add-pin');
    pin.checked = true;
    pin.fire('change');
    journal.mode = 'there';
    submitAdd(env);
    await flush(); await flush();
    assert.strictEqual(journal.installed.at(-1).state.pinned, false);
    assert(!band()?.getAttribute('data-tiles-receipt').includes('pinned'));
    assert(env.modalRoot.querySelector('[data-add-error]'), 'told as done without the pin that was asked for');
    env.leave();
  });
}

test('another file of the same name came in elsewhere, and this one never arrives: it isn\'t told as added', async () => {
  const { env, journal, band, said } = await tilePage();
  journal.installed.push({ ...sampleInstalledFile(), tile_id: 'tl_b2000000000000000000000e', origin: { kind: 'owner_file', filename_hint: 'new.tile' } });
  journal.mode = 'never';
  TILE_CHANGES['add a file'](env);
  await flush(); await flush();
  assert(!band());
  assert(said().includes(env.win.SolWrites.unsettledText('unconfirmed')));
  env.leave();
});

for (const which of ['approve', 'dismiss']) {
  test(`an update's two buttons are off while ${which} is out, and one change is sent`, async () => {
    const { env, journal, band } = await tilePage();
    const button = (action) => env.root.querySelector(`[data-action="update-${action}"][data-tile-id="${PENDING}"]`);
    journal.mode = 'held';
    button(which).click();
    await flush();
    assert.deepStrictEqual([button('approve').disabled, button('dismiss').disabled], [true, true]);
    journal.late.splice(0).forEach((land) => land());
    await flush(); await flush();
    assert.strictEqual(journal.sent.length, 1);
    assert.strictEqual(band()?.getAttribute('role'), 'status');
    env.leave();
  });
}

test('setting a pin again after a lost one is sent without a question', async () => {
  const { env, journal } = await tilePage();
  env.win.SolQuestion = { ask: () => { throw new Error('asked'); } };
  journal.mode = 'never';
  TILE_CHANGES.pin(env);
  await flush();
  journal.mode = 'commit-500';
  TILE_CHANGES.pin(env);
  await flush();
  assert.strictEqual(journal.sent.length, 2);
  env.leave();
});

test('a file loaded as an update can\'t be told from another waiting version, so a lost reply is unconfirmed', async () => {
  const { env, journal, said } = await tilePage();
  journal.mode = 'commit-500';
  const own = journal.installed.find((tile) => tile.origin.kind === 'owner_file').tile_id;
  env.root.querySelector(`[data-action="details"][data-tile-id="${own}"]`).click();
  env.root.querySelector(`[data-action="update-file"][data-tile-id="${own}"]`).click();
  const input = env.modalRoot.querySelector('[data-tiles-update-input]');
  input.files = [{ name: 'newer.tile', size: 10, lastModified: 1 }];
  input.fire('change');
  await flush();
  assert.strictEqual(journal.sent.length, 1);
  assert(said().includes(env.win.SolWrites.unsettledText('unconfirmed')));
  env.leave();
});

test('a change that lands after the check is told as done by the next read', async () => {
  let clock = 5000;
  const journal = tileJournal();
  const env = makeEnv({ fetchImpl: journal.fetch, nowImpl: () => clock });
  await env.mount();
  journal.mode = 'late';
  TILE_CHANGES.pin(env);
  await flush();
  assert(env.root.querySelector('[data-tiles-receipt]').textContent.includes(env.win.SolWrites.unsettledText('unconfirmed')));
  journal.late.shift()();
  clock += 2000;
  env.win.fire('focus');
  await flush();
  assert.strictEqual(env.root.querySelector('[data-tiles-receipt]').getAttribute('role'), 'status');
  assert.strictEqual(journal.sent.length, 1);
  env.leave();
});

test('a refusal is told in the journal\'s words, and a double press sends once', async () => {
  const { env, journal, band } = await tilePage();
  journal.mode = 'refuse';
  const button = env.root.querySelector(`[data-action="update-approve"][data-tile-id="${PENDING}"]`);
  button.click();
  button.click();
  await flush();
  assert.strictEqual(journal.sent.length, 1);
  assert.strictEqual(band().getAttribute('role'), 'alert');
  assert(band().textContent.includes('the pending version changed'));
  env.leave();
});

test('what became of a change is told outside the list, and good news leaves by itself', async () => {
  const { env, journal, band } = await tilePage();
  const inList = () => env.root.children.filter((node) => node.querySelector('[data-tiles-receipt]')).length;
  const others = () => env.root.children.filter((node) => !node.className.includes('tiles-notices')).length;
  const before = others();
  TILE_CHANGES.pin(env);
  await flush();
  assert.strictEqual(band().getAttribute('role'), 'status');
  assert.strictEqual(inList(), 1);
  assert.strictEqual(others(), before, 'nothing is added among the tiles');
  env.waits.splice(0).forEach((end) => end());
  assert(!band(), 'gone after its time');

  // The list is read before it is told, and that can take longer than its time.
  journal.mode = 'held';
  TILE_CHANGES.pin(env);
  await flush();
  let answer;
  journal.readWait = new Promise((resolve) => { answer = resolve; });
  journal.late.splice(0).forEach((reply) => reply());
  await flush();
  assert(!band(), 'the list is still being read');
  env.waits.splice(0).forEach((end) => end());
  answer();
  await flush();
  assert(band(), 'told once it can be read');
  env.waits.splice(0).forEach((end) => end());
  assert(!band());

  journal.mode = 'refuse';
  TILE_CHANGES['use an update'](env);
  await flush();
  assert.strictEqual(others(), before);
  env.waits.splice(0).forEach((end) => end());
  assert.strictEqual(band().getAttribute('role'), 'alert', 'a failure stays until it is closed');
  env.leave();
});

test('trying again after an unconfirmed change the journal did make says it is done', async () => {
  const { env, journal, band } = await tilePage();
  journal.mode = 'never';
  TILE_CHANGES['use an update'](env);
  await flush();
  const tile = journal.installed.find((item) => item.tile_id === PENDING);
  tile.active = tile.pending.package;
  delete tile.pending;
  journal.mode = 'refuse';
  TILE_CHANGES['use an update'](env);
  await flush();
  assert.strictEqual(band().getAttribute('role'), 'status');
  env.leave();
});

test('an update another window already used is told as done, not as an error', async () => {
  const { env, journal, band } = await tilePage();
  const tile = journal.installed.find((item) => item.tile_id === PENDING);
  tile.active = tile.pending.package;
  delete tile.pending;
  journal.mode = 'refuse';
  TILE_CHANGES['use an update'](env);
  await flush();
  assert.strictEqual(journal.sent.length, 1);
  assert.strictEqual(band().getAttribute('role'), 'status');
  env.leave();
});

test('adding the same file again after an unconfirmed add: the journal says it has it, and it is told as added', async () => {
  const { env, journal, band } = await tilePage();
  let asked = 0;
  env.win.SolQuestion = { ask: async () => { asked += 1; return true; } };
  journal.mode = 'late';
  TILE_CHANGES['add a file'](env);
  await flush();
  journal.late.shift()();
  journal.mode = 'there';
  submitAdd(env);
  await flush(); await flush();
  assert.strictEqual(asked, 1);
  assert.strictEqual(journal.commits.length, 1);
  assert.strictEqual(band()?.getAttribute('role'), 'status');
  env.leave();
});

test('a library already on the page stays when the read after a change gets no answer', async () => {
  const { env, journal } = await tilePage();
  const setTimeoutNow = env.win.setTimeout;
  env.win.setTimeout = (fn, ms, ...args) => setTimeoutNow(fn, 0, ...args);
  const fetch = journal.fetch;
  env.win.fetch = fetch;
  journal.mode = 'refuse';
  journal.readFails = true;
  env.root.querySelector(`[data-action="update-approve"][data-tile-id="${PENDING}"]`).click();
  await new Promise((resolve) => setTimeout(resolve, 60));
  await flush();
  assert(env.root.querySelector('[data-tiles-installed]'));
  assert.ok(!env.root.querySelector('[data-tiles-load-error]'));
  env.leave();
});

test('a reply that redraws the page leaves an address being typed alone', async () => {
  const { env, journal } = await tilePage();
  let answer;
  const held = new Promise((resolve) => { answer = resolve; });
  const fetch = journal.fetch;
  journal.fetch = fetch;
  env.win.fetch = (url, opts = {}) => (opts.method === 'PUT' ? held.then(() => jsonResp(200, { tile: {} })) : fetch(url, opts));
  TILE_CHANGES.pin(env);
  env.root.querySelector('[data-action="open-add"]').click();
  env.modalRoot.querySelector('[data-add-tab="address"]').click();
  const input = env.modalRoot.querySelector('#tiles-at-input');
  input.value = 'at://did:plc:exam';
  input.fire('input');
  answer();
  await flush();
  assert.strictEqual(env.modalRoot.querySelector('#tiles-at-input'), input, 'the same field, so its caret and focus stay');
  assert.strictEqual(input.value, 'at://did:plc:exam');
  env.leave();
});

const dropFile = (env, name) => {
  const zone = env.modalRoot.querySelector('[data-tile-dropzone]');
  zone.fire('drop', { dataTransfer: { files: [{ name, size: 11, lastModified: 2 }] } });
};
const stuck = (env) => Array.from(env.modalRoot.querySelectorAll('button')).filter((b) => b.disabled).map((b) => b.getAttribute('data-action') || (b.hasAttribute('data-modal-close') ? 'close' : b.getAttribute('data-add-tab')));

for (const mode of ['ok', 'held-refused', 'never-held']) {
  test(`another file dropped while the first is on its way (${mode}): it isn't taken, and the dialog can be used after the ending`, async () => {
    const { env, journal } = await tilePage();
    const fetch = journal.fetch;
    let end;
    journal.mode = mode === 'ok' ? 'held' : 'held-refused';
    env.win.fetch = (url, opts = {}) => {
      if ((opts.method || 'GET') === 'GET') return fetch(url, opts);
      if (mode === 'never-held') return new Promise((_r, reject) => { end = () => reject(new TypeError('Failed to fetch')); });
      return fetch(url, opts);
    };
    TILE_CHANGES['add a file'](env);
    await flush();
    dropFile(env, 'second.tile');
    await flush();
        if (end) end(); else journal.late.splice(0).forEach((land) => land());
    await flush(); await flush();
    if (mode === 'ok') assert.ok(!env.modalRoot.querySelector('[data-modal-kind="add"]'), 'added, and closed');
    else assert.ok(env.modalRoot.textContent.includes('new.tile'), 'still the file that was sent');
    assert.deepStrictEqual(stuck(env), []);
    env.leave();
  });
}

test('a lost add of one address, then a tile with the same last part from another maker: it isn\'t taken for the one asked for', async () => {
  const { env, journal, band } = await tilePage();
  const mine = 'at://did:plc:example0000000000000009/ing.dasl.masl/self';
  const other = { ...sampleInstalledAtproto(), tile_id: 'tl_b2000000000000000000000c' };
  other.origin = { ...other.origin, uri: 'at://did:plc:example0000000000000005/ing.dasl.masl/self', did: 'did:plc:example0000000000000005', handle_hint: 'bob.example', rkey: 'self' };
  other.active = { ...other.active, name: 'the other tile' };
  journal.mode = 'never';
  typeAddress(env, mine);
  submitAdd(env);
  await flush();
  assert(env.modalRoot.querySelector('[data-add-error]'));
  journal.installed.push(other); // from another window
  await lookAway(env);
  assert.notStrictEqual(band()?.getAttribute('role'), 'status');
  env.leave();
});

test('a refusal that may be of the second copy, and the read after it is missed: not told as refused', async () => {
  for (const name of ['add a file', 'remove']) {
    const { env, journal, said } = await tilePage();
    const real = env.win.setTimeout;
    env.win.setTimeout = (fn, ms, ...a) => real(fn, 0, ...a);
    const fetch = journal.fetch;
    env.win.fetch = (url, opts = {}) => {
      if ((opts.method || 'GET') === 'GET') return fetch(url, opts);
      journal.mode = 'commit-500';
      return fetch(url, opts).then(() => {
        journal.readFails = true;
        return name === 'remove'
          ? jsonResp(404, { error: 'that tile is not here', reason_code: 'tile_not_found' })
          : jsonResp(409, { error: 'already present', reason_code: 'duplicate_tile', meta: { existing_tile_id: 'tl_b2000000000000000000000e' } });
      });
    };
    TILE_CHANGES[name](env);
    await new Promise((resolve) => setTimeout(resolve, 80));
    await flush();
    assert(said().includes(env.win.SolWrites.unsettledText('unconfirmed')), name);
    env.leave();
  }
});

test('a device whose access has ended: denied, so its access is looked at', async () => {
  const { env, journal, said } = await tilePage();
  const asked = [];
  const fetch = journal.fetch;
  env.win.fetch = (url, opts = {}) => {
    asked.push(`${opts.method || 'GET'} ${url}`);
    if ((opts.method || 'GET') === 'GET') return url === '/api/shell' ? jsonResp(403, { error: 'access ended', reason_code: 'pl_revoked' }) : fetch(url, opts);
    return jsonResp(403, { error: 'access ended', reason_code: 'pl_revoked' });
  };
  const states = [];
  const settle = env.win.SolWrites.settle;
  env.win.SolWrites.settle = async (...a) => { const r = await settle(...a); states.push(r.state); return r; };
  TILE_CHANGES.pin(env);
  await flush(); await flush();
  assert.deepStrictEqual(states, ['denied']);
  assert(asked.includes('GET /api/shell'));
  env.leave();
});

test('an open that is answered after the add dialog was opened leaves what is typed', async () => {
  const journal = tileJournal();
  let answer;
  const env = makeEnv({ fetchImpl: journal.fetch, hostImpl: { types: ['tile.open'], send: (m) => new Promise((resolve) => { answer = () => resolve({ type: 'tile.result', id: m.id, status: 'opened' }); }) } });
  await env.mount();
  env.root.querySelector('[data-action="open"]').click();
  await flush();
  typeAddress(env, ADDRESS);
  answer();
  await flush();
  assert.strictEqual(typed(env), ADDRESS);
  env.leave();
});

test('pressing a lost add and pin again, once it is there: told as pinned, by its name', async () => {
  const { env, journal, band } = await tilePage();
  journal.mode = 'late';
  typeAddress(env, ADDRESS);
  const pin = env.modalRoot.querySelector('#tiles-add-pin');
  pin.checked = true; pin.fire('change');
  submitAdd(env);
  await flush();
  journal.late.shift()();
  submitAdd(env);
  await flush(); await flush();
  assert(band()?.getAttribute('data-tiles-receipt').includes('pinned'));
  assert(band().textContent.includes('minesweeper'));
  env.leave();
});

test('two pins out at a lock, one made and one never: something still says the other is in doubt', async () => {
  const { env, journal, band } = await tilePage();
  const other = journal.installed[1].tile_id;
  const fetch = journal.fetch;
  env.win.fetch = (url, opts = {}) => {
    if ((opts.method || 'GET') === 'GET') return fetch(url, opts);
    if (url.includes(other)) { fetch(url, opts); return new Promise(() => {}); }
    return new Promise(() => {}); // never made
  };
  journal.mode = 'commit-held';
  TILE_CHANGES.pin(env); // never made
  env.root.querySelector(`[data-action="pin"][data-tile-id="${other}"]`).click();
  await flush();
  lock(env); unlock(env);
  await flush(); await flush();
  assert(env.root.textContent.includes(env.win.SolWrites.unsettledText('unconfirmed')));
  env.leave();
});

test('the look for one change is overtaken by the read after another: no doubt about what the page shows', async () => {
  const { env, journal, band } = await tilePage();
  const other = journal.installed[1].tile_id;
  const fetch = journal.fetch;
  let give; let hold = false; const held = [];
  env.win.fetch = (url, opts = {}) => {
    if ((opts.method || 'GET') === 'GET') {
      if (hold) { hold = false; const now = fetch(url, opts); return new Promise((resolve) => { held.push(() => resolve(now)); }); }
      return fetch(url, opts);
    }
    if (url.includes(other)) { journal.mode = 'commit-500'; const p = fetch(url, opts); hold = true; return p; }
    return new Promise((resolve) => { give = () => { journal.mode = 'commit-500'; fetch(url, opts); resolve(jsonResp(200, {})); }; });
  };
  TILE_CHANGES.pin(env);
  await flush();
  env.root.querySelector(`[data-action="pin"][data-tile-id="${other}"]`).click();
  await flush();
  assert.strictEqual(held.length, 1, 'the look for the second is out');
  give(); // the first is answered, and its read overtakes
  await flush();
  held[0]();
  await flush(); await flush();
  const shown = env.root.querySelector(`[data-action="pin"][data-tile-id="${other}"]`).getAttribute('aria-pressed');
  assert.strictEqual(shown, 'true');
  assert.notStrictEqual(band()?.textContent.includes(env.win.SolWrites.unsettledText('unconfirmed')), true);
  env.leave();
});

test('two pins with no answer, then the second is saved: the first is still in doubt', async () => {
  const { env, journal, band } = await tilePage();
  const [a, b] = journal.installed.map((tile) => tile.tile_id);
  journal.mode = 'never';
  env.root.querySelector(`[data-action="pin"][data-tile-id="${a}"]`).click();
  await flush();
  journal.mode = 'ok';
  env.root.querySelector(`[data-action="pin"][data-tile-id="${b}"]`).click();
  await flush(); await flush();
  assert(env.root.textContent.includes(env.win.SolWrites.unsettledText('unconfirmed')), 'the first is still in doubt, and nothing says so');
  env.leave();
});

test('a file sent as an update again after a lost reply, and taken: nothing is in doubt any more', async () => {
  const { env, journal } = await tilePage();
  env.win.SolQuestion = { ask: async () => true };
  const own = journal.installed.find((tile) => tile.origin.kind === 'owner_file').tile_id;
  env.root.querySelector(`[data-action="details"][data-tile-id="${own}"]`).click();
  const doubt = () => env.root.textContent.includes(env.win.SolWrites.unsettledText('unconfirmed'));
  for (const mode of ['commit-500', 'held']) {
    journal.mode = mode;
    env.root.querySelector(`[data-action="update-file"][data-tile-id="${own}"]`).click();
    const input = env.modalRoot.querySelector('[data-tiles-update-input]');
    input.files = [{ name: 'newer.tile', size: 10, lastModified: 1 }];
    input.fire('change');
    await flush(); await flush();
    if (mode === 'commit-500') assert(doubt());
  }
  journal.late.splice(0).forEach((land) => land());
  await flush(); await flush();
  assert.strictEqual(journal.sent.length, 2);
  assert(!doubt());
  env.leave();
});

test('the look for one change is overtaken by a newer read, and then fails: what the newer one shows counts', async () => {
  const { env, journal, band } = await tilePage();
  const other = journal.installed[1].tile_id;
  const { fetch } = journal;
  let give; let hold = false; let fail;
  env.win.fetch = (url, opts = {}) => {
    if ((opts.method || 'GET') === 'GET') {
      if (!hold) return fetch(url, opts);
      hold = false;
      return new Promise((resolve) => { fail = () => resolve(jsonResp(500, { error: 'boom' })); });
    }
    if (url.includes(other)) { journal.mode = 'commit-500'; hold = true; return fetch(url, opts); }
    return new Promise((resolve) => { give = () => { journal.mode = 'commit-500'; fetch(url, opts); resolve(jsonResp(200, {})); }; });
  };
  const button = () => env.root.querySelector(`[data-action="pin"][data-tile-id="${other}"]`);
  TILE_CHANGES.pin(env);
  await flush();
  button().click();
  await flush();
  give();
  await flush();
  fail();
  await flush(); await flush();
  assert.strictEqual(button().getAttribute('aria-pressed'), 'true');
  assert.strictEqual(button().disabled, false, 'the change is still being looked for');
  assert(band().getAttribute('data-tiles-receipt').includes('pinned'));
  env.leave();
});

test('add-tile modal hides the drop hint inside a native import host, keeps it in browsers, and blocks host-drop hijacking while open', async () => {
  // 1. Plain browser keeps the drop hint.
  const browser = await tilePage();
  browser.env.root.querySelector('[data-action="open-add"]').click();
  await flush();
  assert.ok(
    browser.env.modalRoot.querySelector('.tiles-dropzone-drop'),
    'browser add-tile modal should keep the drop hint'
  );
  browser.env.leave();

  // 2. Native host advertising import.pick omits the drop hint and cancels host drops while open.
  let hostSends = 0;
  const hosted = makeEnv({
    fetchImpl: () => jsonResp(200, { tiles: [], suggested: [], offers: [], read_only: false, authoring: false }),
    hostImpl: {
      version: 2,
      types: ['import.pick', 'tile.open'],
      async send() { hostSends += 1; return { outcome: 'queued', items: [] }; },
    },
  });
  await hosted.mount();

  // Modal closed: host drop event is NOT cancelled by tiles.js so shell can handle it.
  let preventedClosed = false;
  hosted.win.fire('solstone-journal-host-drop', {
    detail: { token: 'drop-closed' },
    preventDefault() { preventedClosed = true; },
  });
  assert.strictEqual(preventedClosed, false, 'tiles.js should not cancel host drops when add modal is closed');

  // Open add modal: drop hint must be absent.
  hosted.root.querySelector('[data-action="open-add"]').click();
  await flush();
  assert.strictEqual(
    hosted.modalRoot.querySelector('.tiles-dropzone-drop'),
    null,
    'hosted add-tile modal should not promise drag-and-drop when native host intercepts drops'
  );
  assert.ok(hosted.modalRoot.querySelector('[data-action="pick-file"]'), 'choose file button stays present');

  // Switch to address tab, then drop a file onto the open modal: must preventDefault,
  // switch back to file tab, show status hint, and never invoke host.send.
  hosted.modalRoot.querySelector('[data-add-tab="address"]').click();
  await flush();
  let preventedOpen = false;
  hosted.win.fire('solstone-journal-host-drop', {
    detail: { token: 'drop-open' },
    preventDefault() { preventedOpen = true; },
  });
  await flush();
  assert.strictEqual(preventedOpen, true, 'add-tile modal must prevent native fallback from hijacking dropped .tile file');
  assert.strictEqual(hostSends, 0, 'blocked tile modal drop must not call host.send');
  assert.ok(hosted.modalRoot.querySelector('[data-tile-dropzone]'), 'should switch back to file tab');
  assert.ok(hosted.modalRoot.querySelector('[data-add-drop-blocked="true"]'), 'should show calm guidance inside modal');

  // Re-locked dashboard or already-prevented drop must not mutate modal state behind the lock.
  hosted.modalRoot.querySelector('[data-add-tab="address"]').click();
  await flush();
  hosted.win.solDashboardLock = { covered: true };
  hosted.win.fire('solstone-journal-host-drop', {
    detail: { token: 'drop-locked' },
    preventDefault() {},
  });
  await flush();
  assert.strictEqual(hosted.modalRoot.querySelector('[data-tile-dropzone]'), null, 'locked drop must not switch tabs behind the lock');
  hosted.leave();

  // 3. A host object without an array `types` fails closed: browser drop hint remains.
  const noTypes = makeEnv({
    fetchImpl: () => jsonResp(200, { tiles: [], suggested: [], offers: [], read_only: false, authoring: false }),
    hostImpl: {
      version: 2,
      async send() { return { outcome: 'queued', items: [] }; },
    },
  });
  await noTypes.mount();
  noTypes.root.querySelector('[data-action="open-add"]').click();
  await flush();
  assert.ok(
    noTypes.modalRoot.querySelector('.tiles-dropzone-drop'),
    'host lacking array types must fail closed as non-import host'
  );
  noTypes.leave();
});

(async () => {
  let passed = 0;
  for (const tc of cases) {
    try {
      await tc.fn();
      passed += 1;
    } catch (err) {
      console.error(`FAIL: ${tc.name}`);
      console.error(err);
      process.exit(1);
    }
  }
  console.log(`DOM CASES: ${passed} passed`);
})();
