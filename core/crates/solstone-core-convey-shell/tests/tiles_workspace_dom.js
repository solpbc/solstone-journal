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

function flush() {
  return new Promise((resolve) => setTimeout(resolve, 0));
}

function makeEnv({ fetchImpl, navigatorImpl, hostImpl, framed = false, nowImpl }) {
  const root = makeNode('main');
  root.setAttribute('id', 'tiles-root');
  const modalRoot = makeNode('div');
  modalRoot.setAttribute('id', 'tiles-modal-root');
  const docListeners = {};
  const doc = {
    createElement: (tag) => makeNode(tag),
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

  let registered = null;
  const dispatchedEvents = [];
  const winListeners = {};
  const win = journalContext({
    document: doc,
    navigator: navigatorImpl || { platform: 'Linux x86_64', userAgent: 'Mozilla/5.0 (X11; Linux x86_64)', maxTouchPoints: 0 },
    fetch: fetchImpl,
    SolViews: { register(name, def) { registered = { name, def }; } },
    solWindowRequest: (_url, opts) => Object.assign({}, opts, { headers: Object.assign({ 'X-Solstone-Locale': 'en-US' }, (opts && opts.headers) || {}) }),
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
    setTimeout,
    clearTimeout,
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

  vm.runInContext(hostJs, win);
  vm.runInContext(tilesJs, win);
  assert.strictEqual(registered && registered.name, 'tiles');

  const controller = new AbortController();
  const readyPhases = [];
  const ctx = {
    disposed: false,
    signal: controller.signal,
    ready: (phase) => readyPhases.push(phase),
    on: (target, type, fn) => target.addEventListener(type, fn),
    now: nowImpl,
  };

  async function mount() {
    registered.def.mount(ctx);
    await win.__tilesReady;
    await flush();
  }

  return { win, doc, root, modalRoot, ctx, controller, readyPhases, dispatchedEvents, mount };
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
  return Promise.resolve({
    ok: status >= 200 && status < 300,
    status,
    json: () => Promise.resolve(body),
  });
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
        return Promise.resolve({
          ok: false,
          status: 413,
          text: () => Promise.resolve('length limit exceeded'),
        });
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
  assert.strictEqual(upload.headers['Content-Type'], 'application/vnd.ipld.car');
  assert.strictEqual(upload.headers['X-Tile-Filename'], 'cdbad.tile');
  assert.strictEqual(upload.body, rawFile);
  const errEl = env.modalRoot.querySelector('[data-add-error="cid_mismatch"]');
  assert(errEl);
  assert(errEl.textContent.includes(env.win.JournalI18n.render('journal.window.tiles.err.cidmismatch')));

  // Successful upload closes dialog and sets pinned receipt.
  mode = 'ok';
  env.modalRoot.querySelector('[data-action="submit-add"]').click();
  await flush(); await flush();
  assert.strictEqual(env.modalRoot.querySelector('[data-modal-kind="add"]'), null);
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
  assert.strictEqual(env.modalRoot.querySelector('[data-modal-kind="add"]'), null);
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
          return Promise.resolve({
            ok: false,
            status: 413,
            text: () => Promise.resolve('length limit exceeded'),
          });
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
  assert(upCall && upCall.headers['Content-Type'] === 'application/vnd.ipld.car');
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

  // Hidden visibilitychange does not fetch.
  clock += 2000;
  env.doc.hidden = true;
  env.doc.fire('visibilitychange');
  await flush();
  assert.strictEqual(listCalls, 1);

  // Visible visibilitychange within 1000 ms throttle does not fetch.
  clock = 5500;
  env.doc.hidden = false;
  env.doc.fire('visibilitychange');
  await flush();
  assert.strictEqual(listCalls, 1);

  // Visible visibilitychange after 1000 ms refreshes and drops removed tile.
  installed = [];
  clock = 6100;
  env.doc.fire('visibilitychange');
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
  assert.strictEqual(env.modalRoot.querySelector('[data-modal-kind="add"]'), null);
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

test('failed suggested tile action shows inline card receipt without duplicate alert and clears on dismiss', async () => {
  const suggested = [sampleSuggested()];
  const env = makeEnv({
    fetchImpl: (url) => {
      if (url === '/app/tiles/api/list') return jsonResp(200, { pins_rev: 'r1', suggested, offers: [], installed: [] });
      if (url.endsWith('/approve')) return jsonResp(500, { error: 'could not install right now' });
      return jsonResp(200, {});
    },
  });
  await env.mount();

  env.root.querySelector('[data-action="approve"][data-tile-id="tl_a10000000000000000000001"]').click();
  await flush(); await flush();

  const cardReceipt = env.root.querySelector('[data-tiles-card-receipt="tl_a10000000000000000000001"]');
  assert.ok(cardReceipt, 'inline card receipt renders on the failed suggestion card');
  assert.strictEqual(cardReceipt.textContent, 'could not install right now');
  assert.strictEqual(cardReceipt.getAttribute('role'), null, 'inline card receipt does not duplicate top alert role');
  const topReceipt = env.root.querySelector('[data-tiles-receipt]');
  assert.ok(topReceipt && topReceipt.getAttribute('role') === 'alert');

  topReceipt.querySelector('.tiles-band-close').click();
  assert.strictEqual(env.root.querySelector('[data-tiles-card-receipt="tl_a10000000000000000000001"]'), null, 'dismissing top receipt clears inline card receipts');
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
