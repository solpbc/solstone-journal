// SPDX-License-Identifier: AGPL-3.0-only
// Copyright (c) 2026 sol pbc

// End-to-end DOM tests for `/app/sources/bluesky` running on `SolSelectiveSync`.

const assert = require('assert');
const fs = require('fs');
const path = require('path');
const vm = require('vm');
const { journalContext } = require('./journal_catalog_dom.js');

const API = '/app/settings/api/bluesky';

let cases = 0;
async function test(name, fn) {
  try {
    await fn();
    cases += 1;
  } catch (error) {
    error.message = `bluesky_source_dom: ${name}: ${error.message}`;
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
  dispatchEvent(event) { this.fire(event); return true; }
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
    this.hidden = false;
    this.open = false;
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
    if (i >= 0) this.childNodes.splice(i, 1);
    node.parentNode = null;
    return node;
  }
  replaceChildren(...nodes) {
    [...this.childNodes].forEach((n) => this.removeChild(n));
    nodes.forEach((n) => this.appendChild(typeof n === 'string' ? new TextNode(n) : n));
  }
  querySelectorAll(selector) {
    const parts = selector.split(',').map((one) => one.trim());
    const out = [];
    const stack = [this];
    while (stack.length) {
      const node = stack.pop();
      if (node !== this) {
        for (const part of parts) {
          if (simpleMatch(node, part)) { out.push(node); break; }
        }
      }
      const kids = node.children;
      for (let i = kids.length - 1; i >= 0; i -= 1) stack.push(kids[i]);
    }
    return out;
  }
  querySelector(selector) { return this.querySelectorAll(selector)[0] || null; }
  focus() { this.ownerDocument.activeElement = this; }
  click() {
    if (this.disabled) return;
    this.fire({ type: 'click', target: this, preventDefault() {} });
  }
}

function makeEnv(manifestDir) {
  const frameScript = fs.readFileSync(path.join(manifestDir, 'assets/sources/selective_sync_frame.js'), 'utf8');
  const bskyScript = fs.readFileSync(path.join(manifestDir, 'assets/sources/bluesky_source.js'), 'utf8');
  const doc = new Target();
  doc.visibilityState = 'visible';
  doc.createElement = (tag) => new Element(doc, tag);
  doc.createTextNode = (text) => new TextNode(text);
  const root = doc.createElement('main');
  root.setAttribute('id', 'sources-root');
  doc.getElementById = (id) => (id === 'sources-root' ? root : root.querySelector('#' + id));
  doc.activeElement = root;

  const openedUrls = [];
  const badgeEvents = [];
  const win = new Target();
  win.document = doc;
  win.open = (u) => { openedUrls.push(u); };
  win.CustomEvent = function CustomEvent(name) { this.type = name; };
  win.addEventListener('sol:refresh-shell-badges', (e) => badgeEvents.push(e.type));

  const context = journalContext({
    window: win,
    document: doc,
    URL,
    AbortController,
    Map,
    Set,
    Promise,
    console,
    Math,
    Number,
    String,
    Object,
    Array,
    Boolean,
    Date,
    Intl,
    JSON,
    Error,
    RegExp,
  });
  context.globalThis = win;
  vm.runInContext(frameScript, context, { filename: 'selective_sync_frame.js' });
  vm.runInContext(bskyScript, context, { filename: 'bluesky_source.js' });
  const t = (key, args) => win.JournalI18n.render(key, args || []);

  const timers = new Map();
  let nextTimer = 1;
  const requests = [];
  const responders = [];
  let nowVal = Date.parse('2026-12-11T16:00:00Z');

  function makeCtx() {
    const ready = [];
    const ctx = {
      disposed: false,
      now: () => nowVal,
      timeZone: 'UTC',
      ready: (kind) => ready.push(kind),
      setTimeout: (fn) => {
        const id = nextTimer++;
        timers.set(id, fn);
        return id;
      },
      clearTimeout: (id) => { timers.delete(id); },
      on: (target, type, fn) => {
        target.addEventListener(type, fn);
        return () => target.removeEventListener(type, fn);
      },
      fetch: async (url, init = {}) => {
        const method = String(init.method || 'GET').toUpperCase();
        const bodyObj = init.body ? JSON.parse(init.body) : null;
        requests.push({ url: String(url), method, body: bodyObj });
        for (let i = responders.length - 1; i >= 0; i -= 1) {
          const r = responders[i](String(url), method, bodyObj);
          if (r !== undefined) {
            return { ok: r.status >= 200 && r.status < 300, status: r.status, json: async () => r.body };
          }
        }
        return { ok: true, status: 200, json: async () => ({ accounts: [] }) };
      },
    };
    return { ctx, ready };
  }

  async function settle() {
    for (let i = 0; i < 8; i += 1) {
      await new Promise((r) => setImmediate(r));
    }
  }

  async function flushOneTimer() {
    const first = timers.entries().next();
    if (first.done) return false;
    const [id, fn] = first.value;
    timers.delete(id);
    await fn();
    await settle();
    return true;
  }

  return {
    win, doc, root, t, requests, responders, openedUrls, badgeEvents, timers,
    makeCtx, settle, flushOneTimer,
    mount(ctx) {
      return win.SolSelectiveSync.getDetail('bluesky').mount(ctx, root, win.SolSelectiveSync);
    },
    setNow(ms) { nowVal = ms; },
  };
}

function mkAccount(overrides) {
  return Object.assign({
    did: 'did:plc:alice123',
    handle: 'alice.bsky.social',
    pds: 'https://bsky.social',
    connected: true,
    paused: false,
    state: 'on',
    phase: 'steady',
    selection: { kinds: ['post', 'article', 'repost', 'like'], since: null, future_only: false, cutoff_at: null },
    counts: { post: 12, article: 2, repost: 5, like: 31, unreadable: 0, media_pending: 0, media_missing: 0, removed_by_owner: 0 },
    progress: { active: false, fetched: 0, target: null, collection: null },
    last_success: '2026-12-11T15:55:00Z',
    last_checked: '2026-12-11T15:55:00Z',
    error: null,
    unsupported_collections: [],
    retry_after: null,
  }, overrides);
}

module.exports = async function blueskySourceCases(manifestDir) {
  await test('browser sign-in resumes after returning from the provider tab', async () => {
    const env = makeEnv(manifestDir);
    let verified = false;
    env.win.solstoneOAuthBroker = {
      run: async options => {
        await options.start({});
        return { ok: true, strategy: 'journal_loopback' };
      },
    };
    env.responders.push((url, method) => {
      if (url === API + '/signin' && method === 'POST') {
        return { status: 200, body: { attempt_id: 'loopback', authorize_url: 'https://bsky.social/' } };
      }
      if (url === API + '/signin/loopback') {
        return { status: 200, body: verified
          ? { state: 'signed_in', did: 'did:plc:owner', handle: 'owner.example' }
          : { state: 'pending' } };
      }
      return undefined;
    });
    const view = env.mount(env.makeCtx().ctx);
    await env.settle();
    const input = env.root.querySelector('#bsky-handle-input');
    input.value = 'owner.example';
    input.fire({ type: 'input' });
    env.root.querySelector('[data-action="start-signin"]').click();
    await env.settle();
    assert.ok(env.timers.size > 0, 'the browser keeps checking a pending loopback handoff');
    env.doc.visibilityState = 'hidden';
    env.doc.fire({ type: 'visibilitychange' });
    assert.strictEqual(env.timers.size, 0);
    verified = true;
    env.doc.visibilityState = 'visible';
    env.doc.fire({ type: 'visibilitychange' });
    await env.flushOneTimer();
    assert.ok(env.root.querySelector('[data-action="confirm-account"]'));
    view.dispose();
  });

  await test('ready state renders trust disclosure and handle input, starts sign-in, cancels cleanly', async () => {
    const env = makeEnv(manifestDir);
    env.responders.push((url, method) => {
      if (url === API && method === 'GET') return { status: 200, body: { accounts: [] } };
      if (url === API + '/signin' && method === 'POST') {
        return {
          status: 200,
          body: {
            attempt_id: 'att-1',
            authorize_url: 'https://bsky.social/oauth/authorize?req=1',
            expected_state: 'st-1',
            redirect_uri: 'http://127.0.0.1:4123/callback',
          },
        };
      }
      if (url === API + '/signin/att-1' && method === 'DELETE') {
        return { status: 200, body: { ok: true } };
      }
      return undefined;
    });

    const { ctx, ready } = env.makeCtx();
    const view = env.mount(ctx);
    await env.settle();

    assert.deepStrictEqual(ready, ['empty']);
    assert.strictEqual(env.root.querySelector('.ss-pill').getAttribute('data-state'), 'ready_to_set_up');
    assert.ok(env.root.textContent.includes(env.t('journal.window.sources.bluesky.trust.surface')));

    const input = env.root.querySelector('#bsky-handle-input');
    input.value = '@alice.bsky.social';
    input.fire({ type: 'input' });
    env.root.querySelector('[data-action="start-signin"]').click();
    await env.settle();

    const signinReq = env.requests.find((r) => r.url === API + '/signin' && r.method === 'POST');
    assert.deepStrictEqual(signinReq.body, { handle: 'alice.bsky.social' });
    assert.strictEqual(env.openedUrls[0], 'https://bsky.social/oauth/authorize?req=1');
    assert.notStrictEqual(env.root.querySelector('[data-section="waiting"]'), null);

    env.root.querySelector('[data-action="cancel-signin"]').click();
    await env.settle();
    const delReq = env.requests.find((r) => r.url === API + '/signin/att-1' && r.method === 'DELETE');
    assert.ok(delReq, 'DELETE /signin/{id} issued on cancel');
    assert.ok(env.root.textContent.includes(env.t('journal.window.sources.bluesky.err.canceled')));

    view.dispose();
    assert.strictEqual(env.timers.size, 0, 'zero timers after dispose');
  });

  await test('manual callback enters confirm with null preview counts, confirm stays enabled, bounded polling stops', async () => {
    const env = makeEnv(manifestDir);
    let previewReads = 0;
    env.responders.push((url, method) => {
      if (url === API && method === 'GET') return { status: 200, body: { accounts: [] } };
      if (url === API + '/signin' && method === 'POST') {
        return { status: 200, body: { attempt_id: 'att-2', authorize_url: 'https://pds.example/auth', expected_state: 's', redirect_uri: 'http://127.0.0.1:9/cb' } };
      }
      if (url === API + '/callback' && method === 'POST') {
        return {
          status: 200,
          body: {
            state: 'signed_in',
            did: 'did:plc:bob999',
            handle: 'bob.example',
            pds: 'https://pds.example',
            granted_scope: 'atproto',
            already_connected: false,
            counts: { post: null, article: null, repost: null, like: null },
            unsupported_collections: [{ collection: 'app.bsky.graph.follow', count: null }],
            estimate: null,
          },
        };
      }
      if (url === API + '/signin/att-2' && method === 'GET') {
        previewReads += 1;
        return {
          status: 200,
          body: {
            state: 'signed_in',
            did: 'did:plc:bob999',
            handle: 'bob.example',
            pds: 'https://pds.example',
            granted_scope: 'atproto',
            already_connected: false,
            counts: { post: null, article: null, repost: null, like: null },
            unsupported_collections: [{ collection: 'app.bsky.graph.follow', count: null }],
            estimate: null,
          },
        };
      }
      if (url === API + '/confirm' && method === 'POST') {
        return { status: 200, body: { accounts: [mkAccount({ did: 'did:plc:bob999', handle: 'bob.example', pds: 'https://pds.example' })] } };
      }
      return undefined;
    });

    const { ctx } = env.makeCtx();
    const view = env.mount(ctx);
    await env.settle();

    const input = env.root.querySelector('#bsky-handle-input');
    input.value = 'bob.example';
    input.fire({ type: 'input' });
    env.root.querySelector('[data-action="start-signin"]').click();
    await env.settle();

    const paste = env.root.querySelector('#bsky-redirect-paste');
    paste.value = 'http://127.0.0.1:9/cb?state=s&code=ok';
    paste.fire({ type: 'input' });
    env.root.querySelector('[data-action="submit-callback"]').click();
    await env.settle();

    assert.notStrictEqual(env.root.querySelector('[data-section="confirm"]'), null);
    assert.ok(env.root.textContent.includes(env.t('journal.window.sources.bluesky.confirm.count.unknown')));
    assert.ok(env.root.textContent.includes('app.bsky.graph.follow'));
    const confirmBtn = env.root.querySelector('[data-action="confirm-account"]');
    assert.strictEqual(confirmBtn.disabled, false, 'confirm is never blocked by null counts/estimate');

    // Run bounded preview polls until they stop cleanly (max 8).
    let ticks = 0;
    while (await env.flushOneTimer() && ticks < 20) ticks += 1;
    assert.strictEqual(previewReads, 8, 'bounded preview polling stops after 8 polls');
    assert.strictEqual(env.timers.size, 0, 'no further preview poll scheduled');

    // Unchecking all 4 kinds disables Confirm and shows validation error.
    ['post', 'article', 'repost', 'like'].forEach((k) => {
      const cb = env.root.querySelector(`[data-kind="${k}"]`).querySelector('input');
      cb.checked = false;
      cb.fire({ type: 'change' });
    });
    assert.strictEqual(env.root.querySelector('[data-action="confirm-account"]').disabled, true);
    assert.ok(env.root.textContent.includes(env.t('journal.window.sources.bluesky.confirm.kinds.err')));

    // Re-check post + switch to future-only range and confirm.
    const postCb = env.root.querySelector('[data-kind="post"]').querySelector('input');
    postCb.checked = true;
    postCb.fire({ type: 'change' });
    const futureRadio = env.root.querySelector('[data-range="future"]').querySelector('input');
    futureRadio.checked = true;
    futureRadio.fire({ type: 'change' });
    assert.strictEqual(
      env.root.querySelector('[data-action="confirm-account"]').textContent,
      env.t('journal.window.sources.bluesky.confirm.action.future'),
    );
    env.root.querySelector('[data-action="confirm-account"]').click();
    await env.settle();

    const confReq = env.requests.find((r) => r.url === API + '/confirm' && r.method === 'POST');
    assert.deepStrictEqual(confReq.body, {
      attempt_id: 'att-2',
      selection: { kinds: ['post'], since: null, future_only: true },
    });
    assert.strictEqual(env.root.querySelectorAll('.bsky-account-card').length, 1);
    assert.ok(env.badgeEvents.length >= 1, 'badges refresh notified');

    view.dispose();
  });

  await test('multi-account management: syncing NSID mapping, Status link, widen, pause, and Tier-2 disconnect modal', async () => {
    const env = makeEnv(manifestDir);
    let currentAccounts = [
      mkAccount({
        did: 'did:plc:alice123',
        handle: 'alice.bsky.social',
        phase: 'syncing',
        progress: { active: true, fetched: 40, target: null, collection: 'app.bsky.feed.post' },
        counts: { post: 40, article: 0, repost: 0, like: 0, unreadable: 1, media_pending: 2, media_missing: 1, removed_by_owner: 3 },
      }),
      mkAccount({
        did: 'did:web:bob.example',
        handle: '',
        pds: 'https://pds.bob.example',
        paused: true,
        state: 'paused',
        phase: 'paused',
      }),
    ];

    env.responders.push((url, method, body) => {
      if (url === API && method === 'GET') return { status: 200, body: { accounts: currentAccounts } };
      if (url === API + '/pause' && method === 'POST') {
        currentAccounts = currentAccounts.map((a) => (a.did === body.did ? Object.assign({}, a, { paused: body.paused, state: body.paused ? 'paused' : 'on', phase: body.paused ? 'paused' : 'steady' }) : a));
        return { status: 200, body: { accounts: currentAccounts } };
      }
      if (url === API + '/selection' && method === 'POST') {
        currentAccounts = currentAccounts.map((a) => (a.did === body.did ? Object.assign({}, a, { selection: body.selection }) : a));
        return { status: 200, body: { accounts: currentAccounts } };
      }
      if (url === API + '/disconnect' && method === 'POST') {
        currentAccounts = currentAccounts.map((a) => (a.did === body.did ? Object.assign({}, a, { connected: false, state: 'off', phase: 'disconnected', progress: { active: false, fetched: 0, target: null, collection: null } }) : a));
        return { status: 200, body: { accounts: currentAccounts } };
      }
      return undefined;
    });

    const { ctx } = env.makeCtx();
    const view = env.mount(ctx);
    await env.settle();

    const cards = env.root.querySelectorAll('.bsky-account-card');
    assert.strictEqual(cards.length, 2);
    // Syncing card maps raw NSID `app.bsky.feed.post` to localized label and links to /app/health/
    assert.ok(cards[0].textContent.includes(env.t('journal.window.sources.bluesky.prog.col.post')));
    assert.strictEqual(cards[0].textContent.includes('app.bsky.feed.post'), false, 'raw NSID not shown directly in progress line');
    const healthLink = cards[0].querySelector('a[href="/app/health/"]');
    assert.notStrictEqual(healthLink, null, 'links to /app/health/ for older processing pause');
    assert.ok(healthLink.textContent.trim(), 'the link has its words');
    assert.ok(
      cards[0].textContent.includes(env.t('journal.window.sources.bluesky.prog.separate', [['status_start', ''], ['status_end', '']])),
      'the link sits inside its sentence on the syncing card',
    );
    assert.ok(cards[0].textContent.includes(env.t('journal.window.sources.bluesky.fact.removed')));
    // DID fallback when handle is empty (never @null)
    assert.ok(cards[1].querySelector('h2').textContent === 'did:web:bob.example');

    // Resume second account
    cards[1].querySelector('[data-action="resume"]').click();
    await env.settle();
    const pauseReq = env.requests.find((r) => r.url === API + '/pause' && r.method === 'POST');
    assert.deepStrictEqual(pauseReq.body, { did: 'did:web:bob.example', paused: false });

    // Open inline widen panel on second account and save
    env.root.querySelectorAll('.bsky-account-card')[1].querySelector('[data-action="change-selection"]').click();
    assert.notStrictEqual(env.root.querySelector('[data-section="widen"]'), null);
    env.root.querySelector('[data-action="save-selection"]').click();
    await env.settle();
    assert.ok(env.requests.some((r) => r.url === API + '/selection' && r.method === 'POST'));

    // Disconnect first account while 2 are connected -> uses disc.safe.many copy
    env.root.querySelectorAll('.bsky-account-card')[0].querySelector('[data-action="disconnect"]').click();
    const modal = env.root.querySelector('[data-modal="bluesky-disconnect"]');
    assert.notStrictEqual(modal, null);
    assert.ok(modal.textContent.includes(env.t('journal.window.sources.bluesky.disc.safe.many', [['account', '@alice.bsky.social']])));
    modal.querySelector('[data-modal-confirm="true"]').click();
    await env.settle();
    assert.ok(env.root.textContent.includes(env.t('journal.window.sources.bluesky.disc.receipt', [['account', '@alice.bsky.social']])));

    // Disconnect remaining connected account -> uses disc.safe.one copy
    env.root.querySelectorAll('.bsky-account-card')[1].querySelector('[data-action="disconnect"]').click();
    const modal2 = env.root.querySelector('[data-modal="bluesky-disconnect"]');
    assert.ok(modal2.textContent.includes(env.t('journal.window.sources.bluesky.disc.safe.one', [['account', 'did:web:bob.example']])));

    view.dispose();
    assert.strictEqual(env.root.querySelector('[data-modal="bluesky-disconnect"]'), null, 'dispose closes open modal');
  });

  await test('needs_attention classifies storage vs account vs host cleanly, promotes check-now, formats retry clock, and surfaces checkAccountNow errors', async () => {
    const env = makeEnv(manifestDir);
    const baseNow = Date.parse('2026-12-11T16:00:00Z');
    env.setNow(baseNow);
    env.responders.push((url, method) => {
      if (url === API && method === 'GET') {
        return {
          status: 200,
          body: {
            accounts: [
              mkAccount({
                did: 'did:plc:storage1',
                handle: 'disk.example',
                state: 'needs_attention',
                phase: 'needs_attention',
                error: { code: 'storage' },
              }),
              mkAccount({
                did: 'did:plc:acct1',
                handle: 'gone.example',
                state: 'needs_attention',
                phase: 'needs_attention',
                error: { code: 'account_unavailable' },
              }),
              mkAccount({
                did: 'did:plc:host1',
                handle: 'host.example',
                pds: 'https://pds.host.example',
                state: 'needs_attention',
                phase: 'needs_attention',
                error: { code: 'host_migration_failed' },
              }),
              mkAccount({
                did: 'did:plc:rate1',
                handle: 'slow.example',
                state: 'on',
                phase: 'retrying',
                error: { code: 'rate_limited' },
                retry_after: '2026-12-11T16:45:00Z',
              }),
            ],
          },
        };
      }
      if (url === API + '/sync' && method === 'POST') {
        return { status: 503, body: { error_code: 'network' } };
      }
      return undefined;
    });

    const { ctx } = env.makeCtx();
    const view = env.mount(ctx);
    await env.settle();

    const cards = env.root.querySelectorAll('.bsky-account-card');
    assert.strictEqual(cards.length, 4);

    // Storage card: storage copy, NO verify-again button, primary check-now button.
    assert.ok(cards[0].textContent.includes(env.t('journal.window.sources.bluesky.state.attn.storage', [['account', '@disk.example']])));
    assert.strictEqual(cards[0].querySelector('[data-action="verify-again"]'), null);
    assert.ok(cards[0].querySelector('[data-action="check-now"]').className.includes('pri'));

    // Account unavailable card: account copy + primary verify-again button.
    assert.ok(cards[1].textContent.includes(env.t('journal.window.sources.bluesky.state.attn.account', [['account', '@gone.example']])));
    assert.notStrictEqual(cards[1].querySelector('[data-action="verify-again"]'), null);

    // Host fault card: host copy, NO verify-again button, primary check-now button.
    assert.ok(cards[2].textContent.includes(env.t('journal.window.sources.bluesky.state.attn.host', [['pds', 'https://pds.host.example']])));
    assert.strictEqual(cards[2].querySelector('[data-action="verify-again"]'), null);
    assert.ok(cards[2].querySelector('[data-action="check-now"]').className.includes('pri'));

    // Rate-limited card uses clock time from formatRetryTime (not bare calendar date).
    const sameDay = env.win.SolSelectiveSync.formatRetryTime('2026-12-11T16:45:00Z', baseNow, 'UTC');
    assert.ok(sameDay.includes('4:45'), 'same-day retry formats clock time: ' + sameDay);
    assert.ok(cards[3].textContent.includes(sameDay));
    const nextDay = env.win.SolSelectiveSync.formatRetryTime('2026-12-12T09:05:00Z', baseNow, 'UTC');
    assert.ok(nextDay.includes('9:05') && nextDay.includes('12'), 'cross-day retry includes date and clock time: ' + nextDay);

    // Non-ok check-now surfaces actionNotice instead of dropping silently.
    cards[0].querySelector('[data-action="check-now"]').click();
    await env.settle();
    assert.ok(env.root.textContent.includes(env.t('journal.window.sources.bluesky.err.network')));

    view.dispose();
  });

  await test('confirm step has no status link, preserves open and closed folds across polls and toggles, and skips unchanged poll rebuilds', async () => {
    const env = makeEnv(manifestDir);
    let pollStep = 0;
    const baseVerified = {
      attempt_id: 'att-fold',
      state: 'signed_in',
      did: 'did:plc:fold1',
      handle: 'alice.example',
      pds: 'https://pds.example',
      granted_scope: 'atproto',
      already_connected: false,
      counts: { post: null, article: null, repost: null, like: null },
      unsupported_collections: [
        { collection: 'org.v-it.skill', count: null },
        { collection: 'social.colibri.beta.actor.appview', count: null },
      ],
      estimate: null,
      preview_done: false,
    };
    const updatedVerified = Object.assign({}, baseVerified, {
      counts: { post: 42, article: 3, repost: 5, like: 11 },
      estimate: { segments: 61, days: 19, thoughts: 61, selection: 'all_history' },
      preview_done: true,
    });
    env.responders.push((url, method) => {
      if (url === API && method === 'GET') {
        return { status: 200, body: { accounts: [], pending_setup: baseVerified } };
      }
      if (url === API + '/signin/att-fold' && method === 'GET') {
        pollStep += 1;
        return { status: 200, body: pollStep === 1 ? baseVerified : updatedVerified };
      }
      return undefined;
    });

    const { ctx, ready } = env.makeCtx();
    const view = env.mount(ctx);
    await env.settle();

    assert.deepStrictEqual(ready, ['content'], 'pending_setup reports content readiness');
    assert.notStrictEqual(env.root.querySelector('[data-section="confirm"]'), null);

    // Unknown-estimate branch: zero /app/health/ links, plain-text gloss present.
    assert.strictEqual(env.root.querySelector('a[href="/app/health/"]'), null, 'confirm step never links to /app/health/');
    assert.ok(env.root.textContent.includes(env.t('journal.window.sources.bluesky.confirm.est.unknown.gloss')));

    // Expand the unsupported-collections fold and trust fold.
    const unsupBefore = env.root.querySelector('[data-fold-id="confirm-unsupported"]');
    const trustBefore = env.root.querySelector('[data-fold-id="trust"]');
    assert.notStrictEqual(unsupBefore, null);
    unsupBefore.open = true;
    unsupBefore.setAttribute('open', '');
    unsupBefore.fire({ type: 'toggle' });
    trustBefore.open = true;
    trustBefore.setAttribute('open', '');
    trustBefore.fire({ type: 'toggle' });

    // Poll 1 returns unchanged data: DOM node identity is preserved (no rebuild).
    assert.strictEqual(await env.flushOneTimer(), true);
    assert.strictEqual(env.root.querySelector('[data-fold-id="confirm-unsupported"]'), unsupBefore, 'unchanged preview poll does not rebuild DOM');
    assert.strictEqual(unsupBefore.open, true);

    // Poll 2 returns updated counts + estimate + preview_done: true.
    assert.strictEqual(await env.flushOneTimer(), true);
    assert.strictEqual(env.timers.size, 0, 'polling stops once preview_done is true');
    const unsupAfterUpdate = env.root.querySelector('[data-fold-id="confirm-unsupported"]');
    const trustAfterUpdate = env.root.querySelector('[data-fold-id="trust"]');
    assert.strictEqual(unsupAfterUpdate.open, true, 'unsupported fold stays open after updated poll');
    assert.strictEqual(unsupAfterUpdate.hasAttribute('open'), true);
    assert.strictEqual(trustAfterUpdate.open, true, 'trust fold stays open after updated poll');

    // Known-estimate branch: zero /app/health/ links, plain-text gloss present.
    assert.strictEqual(env.root.querySelector('a[href="/app/health/"]'), null, 'known-estimate confirm has no /app/health/ link');
    assert.ok(env.root.textContent.includes(env.t('journal.window.sources.bluesky.confirm.est.gloss')));

    // Negative twin: closing a fold keeps it closed across checkbox/radio re-renders.
    unsupAfterUpdate.open = false;
    unsupAfterUpdate.removeAttribute('open');
    unsupAfterUpdate.fire({ type: 'toggle' });
    const futureRadio = env.root.querySelector('[data-range="future"]').querySelector('input');
    futureRadio.checked = true;
    futureRadio.fire({ type: 'change' });
    const unsupAfterClose = env.root.querySelector('[data-fold-id="confirm-unsupported"]');
    assert.strictEqual(unsupAfterClose.open, false, 'closed fold stays closed across re-renders');
    assert.strictEqual(unsupAfterClose.hasAttribute('open'), false);
    assert.strictEqual(env.root.querySelector('[data-fold-id="trust"]').open, true);

    // Future-only branch: zero /app/health/ links and no older-history gloss.
    assert.strictEqual(env.root.querySelector('a[href="/app/health/"]'), null, 'future-only confirm has no /app/health/ link');
    assert.strictEqual(env.root.textContent.includes(env.t('journal.window.sources.bluesky.confirm.est.gloss')), false);

    view.dispose();
  });

  await test('resumes pending waiting and signed_in setups, preserves sessionStorage draft, auto-opens pasteError fold, and preserves syncing folds', async () => {
    const env = makeEnv(manifestDir);
    const storeMap = new Map();
    env.win.sessionStorage = {
      getItem: (k) => (storeMap.has(k) ? storeMap.get(k) : null),
      setItem: (k, v) => { storeMap.set(k, String(v)); },
      removeItem: (k) => { storeMap.delete(k); },
    };
    const verifiedSetup = {
      attempt_id: 'att-resume',
      state: 'signed_in',
      did: 'did:plc:resume1',
      handle: 'resume.example',
      pds: 'https://bsky.social',
      granted_scope: 'atproto',
      already_connected: false,
      counts: { post: 10, article: 0, repost: 0, like: 5 },
      unsupported_collections: [],
      estimate: { segments: 15, days: 4, thoughts: 15, selection: 'all_history' },
      preview_done: true,
    };
    let deleteResponses = [
      { status: 503, body: { error_code: 'storage' } },
      { status: 410, body: { state: 'expired' } },
    ];
    env.responders.push((url, method) => {
      if (url === API && method === 'GET') {
        return { status: 200, body: { accounts: [], pending_setup: verifiedSetup } };
      }
      if (url === API + '/signin/att-resume' && method === 'DELETE') {
        return deleteResponses.shift() || { status: 200, body: { state: 'expired' } };
      }
      return undefined;
    });

    // Mount 1: tweak kinds and range -> saved in sessionStorage.
    const view1 = env.mount(env.makeCtx().ctx);
    await env.settle();
    const likeCb = env.root.querySelector('[data-kind="like"]').querySelector('input');
    likeCb.checked = false;
    likeCb.fire({ type: 'change' });
    const radio30d = env.root.querySelector('[data-range="30d"]').querySelector('input');
    radio30d.checked = true;
    radio30d.fire({ type: 'change' });
    view1.dispose();

    // Mount 2 (navigated away and returned): restores confirm step + draft kinds/range.
    const view2 = env.mount(env.makeCtx().ctx);
    await env.settle();
    assert.notStrictEqual(env.root.querySelector('[data-section="confirm"]'), null);
    assert.strictEqual(env.root.querySelector('[data-kind="like"]').querySelector('input').checked, false, 'draft kinds restored');
    assert.strictEqual(env.root.querySelector('[data-range="30d"]').querySelector('input').checked, true, 'draft range restored');

    // Failed DELETE (503 storage) keeps confirm step open, surfaces err.storage, and keeps draft.
    const badgesBeforeFail = env.badgeEvents.length;
    env.root.querySelector('[data-action="cancel-confirm"]').click();
    await env.settle();
    assert.notStrictEqual(env.root.querySelector('[data-section="confirm"]'), null, 'failed cancel keeps confirm open');
    assert.ok(env.root.textContent.includes(env.t('journal.window.sources.bluesky.err.storage')), 'failed cancel surfaces storage error');
    assert.strictEqual(storeMap.size, 1, 'failed cancel preserves sessionStorage draft');
    assert.strictEqual(env.badgeEvents.length, badgesBeforeFail, 'failed cancel does not refresh badges as cleared');

    // Subsequent 410 (already expired/cleared) exits confirm, clears draft, and notifies badges refresh.
    const badgesBefore = env.badgeEvents.length;
    env.root.querySelector('[data-action="cancel-confirm"]').click();
    await env.settle();
    assert.strictEqual(env.root.querySelector('[data-section="confirm"]'), null, '410 cancel exits confirm');
    assert.strictEqual(storeMap.size, 0, 'cancel clears sessionStorage draft');
    assert.ok(env.badgeEvents.length > badgesBefore, 'cancel refreshes shell badges');
    view2.dispose();

    // Resumable pending waiting state auto-opens waiting-fallback fold on pasteError and routes storage errors cleanly.
    const envWait = makeEnv(manifestDir);
    envWait.responders.push((url, method) => {
      if (url === API && method === 'GET') {
        return {
          status: 200,
          body: {
            accounts: [],
            pending_setup: {
              attempt_id: 'att-wait',
              state: 'pending',
              handle: 'wait.example',
              authorize_url: 'https://bsky.social/auth',
              expected_state: 's',
              redirect_uri: 'http://127.0.0.1:9999/callback',
            },
          },
        };
      }
      if (url === API + '/callback' && method === 'POST') {
        return { status: 503, body: { error_code: 'storage' } };
      }
      return undefined;
    });
    const viewWait = envWait.mount(envWait.makeCtx().ctx);
    await envWait.settle();
    assert.notStrictEqual(envWait.root.querySelector('[data-section="waiting"]'), null);
    const pasteInput = envWait.root.querySelector('#bsky-redirect-paste');
    pasteInput.value = 'http://127.0.0.1:9999/callback?state=s&code=1';
    pasteInput.fire({ type: 'input' });
    envWait.root.querySelector('[data-action="submit-callback"]').click();
    await envWait.settle();
    const waitFold = envWait.root.querySelector('[data-fold-id="waiting-fallback"]');
    assert.strictEqual(waitFold.open, true, 'pasteError auto-opens waiting-fallback fold');
    assert.ok(envWait.root.textContent.includes(envWait.t('journal.window.sources.bluesky.err.storage')));
    viewWait.dispose();

    // Unchanged active-sync poll does not rebuild DOM or close open account details fold.
    const envSync = makeEnv(manifestDir);
    const syncingAcct = mkAccount({
      did: 'did:plc:syncfold',
      handle: 'sync.example',
      phase: 'syncing',
      progress: { active: true, fetched: 12, target: 50, collection: 'app.bsky.feed.post' },
    });
    envSync.responders.push((url, method) => {
      if (url === API && method === 'GET') return { status: 200, body: { accounts: [syncingAcct] } };
      return undefined;
    });
    const viewSync = envSync.mount(envSync.makeCtx().ctx);
    await envSync.settle();
    const acctFold = envSync.root.querySelector('[data-fold-id="acct-details:did:plc:syncfold"]');
    assert.notStrictEqual(acctFold, null);
    acctFold.open = true;
    acctFold.setAttribute('open', '');
    acctFold.fire({ type: 'toggle' });
    assert.strictEqual(await envSync.flushOneTimer(), true);
    assert.strictEqual(
      envSync.root.querySelector('[data-fold-id="acct-details:did:plc:syncfold"]'),
      acctFold,
      'unchanged active-sync poll keeps DOM node and open fold',
    );
    assert.strictEqual(acctFold.open, true);
    viewSync.dispose();

    // The plural follows how many there are, not how many are in.
    const envFew = makeEnv(manifestDir);
    const fewAcct = mkAccount({ did: 'did:plc:few', handle: 'few.example', phase: 'syncing', progress: { active: true, fetched: 1, target: 2, collection: 'app.bsky.feed.post' } });
    envFew.responders.push((url, method) => url === API && method === 'GET' ? { status: 200, body: { accounts: [fewAcct] } } : undefined);
    const viewFew = envFew.mount(envFew.makeCtx().ctx);
    await envFew.settle();
    assert.ok(envFew.root.textContent.includes(envFew.t('journal.window.sources.bluesky.prog.of.count', [['quantity', 2], ['fetched', '1'], ['target', '2']])));
    viewFew.dispose();
  });

  return cases;
};
