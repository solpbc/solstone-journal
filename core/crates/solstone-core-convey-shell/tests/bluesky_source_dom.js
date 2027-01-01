// SPDX-License-Identifier: AGPL-3.0-only
// Copyright (c) 2026 sol pbc

// End-to-end DOM tests for `/app/sources/bluesky` running on `SolSelectiveSync`.

const assert = require('assert');
const fs = require('fs');
const path = require('path');
const vm = require('vm');
const { journalContext } = require('./journal_catalog_dom.js');
const sourceShell = require('./source_shell.js');

const { LOST } = sourceShell;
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
  setSelectionRange(start, end) { this.selectionStart = start; this.selectionEnd = end; }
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
    URLSearchParams,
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

  const requests = [];
  const responders = [];
  let nowVal = Date.parse('2026-12-11T16:00:00Z');

  async function answer({ url, method, body }) {
    requests.push({ url, method, body });
    for (let i = responders.length - 1; i >= 0; i -= 1) {
      const r = responders[i](url, method, body);
      if (r !== undefined) return r;
    }
    return { status: 200, body: { accounts: [] } };
  }
  const shell = sourceShell(manifestDir, {
    context, window: win, document: doc, answer, extras: { now: () => nowVal, timeZone: 'UTC' },
  });
  const { timers, flush: settle } = shell;

  async function flushOneTimer() {
    const first = timers.entries().next();
    if (first.done) return false;
    const [id, entry] = first.value;
    timers.delete(id);
    entry.fn();
    await settle();
    return true;
  }

  return {
    win, doc, root, t, shell, requests, responders, openedUrls, badgeEvents, timers,
    settle, flushOneTimer,
    mount(ready = []) {
      shell.mount('bluesky', root, (kind) => ready.push(kind));
      return { dispose: shell.dispose };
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
    const view = env.mount();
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
    await env.settle();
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

    const ready = [];
    const view = env.mount(ready);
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
    assert.ok(env.root.querySelector('[data-section="waiting"]') !== null);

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

    const view = env.mount();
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

    assert.ok(env.root.querySelector('[data-section="confirm"]') !== null);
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
        counts: { post: 40, article: 0, repost: 0, like: 0, unreadable: 1, media_pending: 2, media_failing: 4, media_missing: 1, removed_by_owner: 3 },
      }),
      mkAccount({
        did: 'did:web:bob.example',
        handle: '',
        pds: 'https://pds.bob.example',
        paused: true,
        state: 'paused',
        phase: 'paused',
        counts: { post: 1, article: 0, repost: 0, like: 0, unreadable: 0, media_pending: 5, media_failing: 6, media_missing: 0, removed_by_owner: 0 },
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

    const view = env.mount();
    await env.settle();

    const cards = env.root.querySelectorAll('.bsky-account-card');
    assert.strictEqual(cards.length, 2);
    // Syncing card maps raw NSID `app.bsky.feed.post` to localized label and links to /app/health/
    assert.ok(cards[0].textContent.includes(env.t('journal.window.sources.bluesky.prog.col.post')));
    assert.strictEqual(cards[0].textContent.includes('app.bsky.feed.post'), false, 'raw NSID not shown directly in progress line');
    const healthLink = cards[0].querySelector('a[href="/app/health/"]');
    assert.ok(healthLink !== null, 'links to /app/health/ for older processing pause');
    assert.ok(healthLink.textContent.trim(), 'the link has its words');
    assert.ok(
      cards[0].textContent.includes(env.t('journal.window.sources.bluesky.prog.separate', [['status_start', ''], ['status_end', '']])),
      'the link sits inside its sentence on the syncing card',
    );
    assert.ok(cards[0].textContent.includes(env.t('journal.window.sources.bluesky.fact.removed')));
    // One that keeps failing is said to, apart from those on their way.
    const says = (card, kind, n) => card.textContent.includes(
      env.t(`journal.window.sources.bluesky.state.media.${kind}.count`, [['quantity', n], ['count', String(n)]]),
    );
    assert.ok(says(cards[0], 'pending', 2) && says(cards[0], 'failing', 4));
    // A paused account tries nothing, so neither is said of it.
    assert.ok(!says(cards[1], 'pending', 5) && !says(cards[1], 'failing', 6));
    // DID fallback when handle is empty (never @null)
    assert.ok(cards[1].querySelector('h2').textContent === 'did:web:bob.example');

    // Resume second account
    cards[1].querySelector('[data-action="resume"]').click();
    await env.settle();
    const pauseReq = env.requests.find((r) => r.url === API + '/pause' && r.method === 'POST');
    assert.deepStrictEqual(pauseReq.body, { did: 'did:web:bob.example', paused: false });

    // Open inline widen panel on second account and save
    env.root.querySelectorAll('.bsky-account-card')[1].querySelector('[data-action="change-selection"]').click();
    assert.ok(env.root.querySelector('[data-section="widen"]') !== null);
    env.root.querySelector('[data-action="save-selection"]').click();
    await env.settle();
    assert.ok(env.requests.some((r) => r.url === API + '/selection' && r.method === 'POST'));

    // Disconnect first account while 2 are connected -> uses disc.safe.many copy
    env.root.querySelectorAll('.bsky-account-card')[0].querySelector('[data-action="disconnect"]').click();
    const modal = env.root.querySelector('[data-modal="bluesky-disconnect"]');
    assert.ok(modal !== null);
    assert.ok(modal.textContent.includes(env.t('journal.window.sources.bluesky.disc.safe.many', [['account', '@alice.bsky.social']])));
    modal.querySelector('[data-modal-confirm="true"]').click();
    await env.settle();
    assert.ok(env.root.textContent.includes(env.t('journal.window.sources.bluesky.disc.receipt', [['account', '@alice.bsky.social']])));

    // Disconnect remaining connected account -> uses disc.safe.one copy
    env.root.querySelectorAll('.bsky-account-card')[1].querySelector('[data-action="disconnect"]').click();
    const modal2 = env.root.querySelector('[data-modal="bluesky-disconnect"]');
    assert.ok(modal2.textContent.includes(env.t('journal.window.sources.bluesky.disc.safe.one', [['account', 'did:web:bob.example']])));

    view.dispose();
    assert.ok(env.root.querySelector('[data-modal="bluesky-disconnect"]') === null, 'dispose closes open modal');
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
        return { status: 404, body: { error_code: 'account' } };
      }
      return undefined;
    });

    const view = env.mount();
    await env.settle();

    const cards = env.root.querySelectorAll('.bsky-account-card');
    assert.strictEqual(cards.length, 4);

    // Storage card: storage copy, NO verify-again button, primary check-now button.
    assert.ok(cards[0].textContent.includes(env.t('journal.window.sources.bluesky.state.attn.storage', [['account', '@disk.example']])));
    assert.ok(cards[0].querySelector('[data-action="verify-again"]') === null);
    assert.ok(cards[0].querySelector('[data-action="check-now"]').className.includes('pri'));

    // Account unavailable card: account copy + primary verify-again button.
    assert.ok(cards[1].textContent.includes(env.t('journal.window.sources.bluesky.state.attn.account', [['account', '@gone.example']])));
    assert.ok(cards[1].querySelector('[data-action="verify-again"]') !== null);

    // Host fault card: host copy, NO verify-again button, primary check-now button.
    assert.ok(cards[2].textContent.includes(env.t('journal.window.sources.bluesky.state.attn.host', [['pds', 'https://pds.host.example']])));
    assert.ok(cards[2].querySelector('[data-action="verify-again"]') === null);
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

    const ready = [];
    const view = env.mount(ready);
    await env.settle();

    assert.deepStrictEqual(ready, ['content'], 'pending_setup reports content readiness');
    assert.ok(env.root.querySelector('[data-section="confirm"]') !== null);

    // Unknown-estimate branch: zero /app/health/ links, plain-text gloss present.
    assert.ok(env.root.querySelector('a[href="/app/health/"]') === null, 'confirm step never links to /app/health/');
    assert.ok(env.root.textContent.includes(env.t('journal.window.sources.bluesky.confirm.est.unknown.gloss')));

    // Expand the unsupported-collections fold and trust fold.
    const unsupBefore = env.root.querySelector('[data-fold-id="confirm-unsupported"]');
    const trustBefore = env.root.querySelector('[data-fold-id="trust"]');
    assert.ok(unsupBefore !== null);
    unsupBefore.open = true;
    unsupBefore.setAttribute('open', '');
    unsupBefore.fire({ type: 'toggle' });
    trustBefore.open = true;
    trustBefore.setAttribute('open', '');
    trustBefore.fire({ type: 'toggle' });

    // Poll 1 returns unchanged data: DOM node identity is preserved (no rebuild).
    assert.strictEqual(await env.flushOneTimer(), true);
    assert.ok(env.root.querySelector('[data-fold-id="confirm-unsupported"]') === unsupBefore, 'unchanged preview poll does not rebuild DOM');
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
    assert.ok(env.root.querySelector('a[href="/app/health/"]') === null, 'known-estimate confirm has no /app/health/ link');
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
    assert.ok(env.root.querySelector('a[href="/app/health/"]') === null, 'future-only confirm has no /app/health/ link');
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
      if (url === API + '/signin/att-resume' && method === 'GET') return { status: 200, body: verifiedSetup };
      if (url === API + '/signin/att-resume' && method === 'DELETE') {
        return deleteResponses.shift() || { status: 200, body: { state: 'expired' } };
      }
      return undefined;
    });

    // Mount 1: tweak kinds and range -> saved in sessionStorage.
    const view1 = env.mount();
    await env.settle();
    const likeCb = env.root.querySelector('[data-kind="like"]').querySelector('input');
    likeCb.checked = false;
    likeCb.fire({ type: 'change' });
    const radio30d = env.root.querySelector('[data-range="30d"]').querySelector('input');
    radio30d.checked = true;
    radio30d.fire({ type: 'change' });
    view1.dispose();

    // Mount 2 (navigated away and returned): restores confirm step + draft kinds/range.
    const view2 = env.mount();
    await env.settle();
    assert.ok(env.root.querySelector('[data-section="confirm"]') !== null);
    assert.strictEqual(env.root.querySelector('[data-kind="like"]').querySelector('input').checked, false, 'draft kinds restored');
    assert.strictEqual(env.root.querySelector('[data-range="30d"]').querySelector('input').checked, true, 'draft range restored');

    // A DELETE the journal may not have carried out (503 storage, the setup still there) keeps
    // the confirm step open, says so, and keeps the draft.
    const badgesBeforeFail = env.badgeEvents.length;
    env.root.querySelector('[data-action="cancel-confirm"]').click();
    await env.settle();
    assert.ok(env.root.querySelector('[data-section="confirm"]') !== null, 'failed cancel keeps confirm open');
    assert.ok(env.root.textContent.includes(env.t('journal.window.shared.write.unconfirmed')), 'failed cancel says it could not be confirmed');
    const drafts = () => [...storeMap.keys()].filter((key) => key.startsWith('solstone.bluesky.confirmDraft.')).length;
    assert.strictEqual(drafts(), 1, 'failed cancel preserves sessionStorage draft');
    assert.strictEqual(env.badgeEvents.length, badgesBeforeFail, 'failed cancel does not refresh badges as cleared');

    // Subsequent 410 (already expired/cleared) exits confirm, clears draft, and notifies badges refresh.
    const badgesBefore = env.badgeEvents.length;
    env.root.querySelector('[data-action="cancel-confirm"]').click();
    await env.settle();
    assert.ok(env.root.querySelector('[data-section="confirm"]') === null, '410 cancel exits confirm');
    assert.strictEqual(storeMap.size, 0, 'cancel clears the draft and leaves no change open');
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
      if (url === API + '/signin/att-wait') {
        return { status: 200, body: { attempt_id: 'att-wait', state: 'failed', error_code: 'storage' } };
      }
      return undefined;
    });
    const viewWait = envWait.mount();
    await envWait.settle();
    assert.ok(envWait.root.querySelector('[data-section="waiting"]') !== null);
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
    const viewSync = envSync.mount();
    await envSync.settle();
    const acctFold = envSync.root.querySelector('[data-fold-id="acct-details:did:plc:syncfold"]');
    assert.ok(acctFold !== null);
    acctFold.open = true;
    acctFold.setAttribute('open', '');
    acctFold.fire({ type: 'toggle' });
    assert.strictEqual(await envSync.flushOneTimer(), true);
    assert.ok(envSync.root.querySelector('[data-fold-id="acct-details:did:plc:syncfold"]') === acctFold, 'unchanged active-sync poll keeps DOM node and open fold');
    assert.strictEqual(acctFold.open, true);
    viewSync.dispose();

    // The plural follows how many there are, not how many are in.
    const envFew = makeEnv(manifestDir);
    const fewAcct = mkAccount({ did: 'did:plc:few', handle: 'few.example', phase: 'syncing', progress: { active: true, fetched: 1, target: 2, collection: 'app.bsky.feed.post' } });
    envFew.responders.push((url, method) => url === API && method === 'GET' ? { status: 200, body: { accounts: [fewAcct] } } : undefined);
    const viewFew = envFew.mount();
    await envFew.settle();
    assert.ok(envFew.root.textContent.includes(envFew.t('journal.window.sources.bluesky.prog.of.count', [['quantity', 2], ['fetched', '1'], ['target', '2']])));
    viewFew.dispose();
  });

  // A journal in memory. `fate` is what becomes of the next change: carried out
  // and answered (null), carried out with its reply lost ('500', 'cut',
  // 'silent'), not carried out and not answered ('gone'), carried out only when
  // `land()` is called ('late'), or an answer of its own.
  function journal(env, { accounts = [mkAccount({})], pending = null } = {}) {
    const j = { accounts, pending, fate: null, made: 0, sent: [], land: null, readFails: null };
    const edit = (did, patch) => {
      j.accounts = j.accounts.map((a) => (a.did === did ? { ...a, ...patch } : a));
    };
    const make = (url, method, body) => {
      j.made += 1;
      if (url === API + '/disconnect') edit(body.did, { connected: false, state: 'off', phase: 'disconnected' });
      if (url === API + '/pause') edit(body.did, { paused: body.paused, state: body.paused ? 'paused' : 'on', phase: body.paused ? 'paused' : 'steady' });
      if (url === API + '/selection') edit(body.did, { selection: { cutoff_at: null, ...body.selection } });
      if (url === API + '/sync') {
        edit(body.did, { last_checked: '2026-12-11T16:00:00Z' });
        return { accepted: true };
      }
      if (url === API + '/signin') {
        j.pending = {
          attempt_id: `att-${j.made}`, state: 'pending', handle: body.handle, authorize_url: 'https://bsky.social/auth',
          expected_state: 's', redirect_uri: 'http://127.0.0.1:9/callback',
        };
        const { state, handle, ...started } = j.pending;
        return started;
      }
      if (url === API + '/callback') {
        j.pending = VERIFIED(j.pending.attempt_id);
        return j.pending;
      }
      if (url === API + '/confirm') {
        j.accounts = j.accounts.filter((a) => a.did !== j.pending.did)
          .concat(mkAccount({ did: j.pending.did, handle: j.pending.handle, selection: { cutoff_at: null, ...body.selection } }));
        j.pending = null;
      }
      if (method === 'DELETE') {
        j.pending = null;
        return { state: 'expired' };
      }
      return { accounts: j.accounts };
    };
    env.responders.push((url, method, body) => {
      if (method === 'GET') {
        if (j.readFails) return j.readFails;
        if (url === API) return { body: { accounts: j.accounts, ...(j.pending ? { pending_setup: j.pending } : {}) } };
        const id = url.split('/').pop();
        return { body: j.pending && j.pending.attempt_id === id ? j.pending : { state: 'expired' } };
      }
      const { fate } = j;
      j.sent.push({ url, body });
      if (fate === 'gone') return LOST;
      if (fate === 'late') {
        j.land = () => make(url, method, body);
        return LOST;
      }
      if (fate && typeof fate === 'object') return fate;
      if (fate === 'slow') return new Promise((resolve) => { j.answer = () => resolve({ body: make(url, method, body) }); j.turnAway = () => resolve(sourceShell.TURNED_AWAY); });
      const answer = make(url, method, body);
      if (fate === 'held') return new Promise((resolve) => { j.answer = () => resolve({ body: answer }); });
      // For a check that answer says that none was started.
      if (fate === '500' && url === API + '/sync') return { status: 500, body: { error: 'x' } };
      if (fate === '500') return { status: 503, body: { error: 'storage', error_code: 'storage' } };
      if (fate === 'cut') return { cut: true };
      if (fate === 'silent') return LOST;
      return { body: answer };
    });
    return j;
  }
  const VERIFIED = (id) => ({
    attempt_id: id, state: 'signed_in', did: 'did:plc:new1', handle: 'new.example', pds: 'https://pds.example',
    granted_scope: 'atproto', already_connected: false, counts: { post: 1, article: 1, repost: 1, like: 1 },
    unsupported_collections: [], estimate: { segments: 1, days: 1, thoughts: 1 }, preview_done: true,
  });
  const press = async (env, action, at = 0) => {
    env.root.querySelectorAll(`[data-action="${action}"]`)[at].click();
    await env.settle();
  };
  const type = (env, id, value) => {
    const input = env.root.querySelector('#' + id);
    input.value = value;
    input.fire({ type: 'input' });
  };
  const says = (env, key, args) => env.root.textContent.includes(env.t(key, args));
  const unsure = (env) => says(env, 'journal.window.shared.write.unconfirmed');
  const REFUSED = { status: 403, body: { error: 'access has ended here', reason_code: 'pl_revoked' } };
  const ALICE = [['account', '@alice.bsky.social']];

  // Each change of an account: how it is pressed, and what shows that it is made.
  const CHANGES = {
    disconnect: {
      ask: (env) => press(env, 'disconnect'),
      async press(env) {
        await this.ask(env);
        env.root.querySelector('[data-modal-confirm="true"]').click();
        await env.settle();
      },
      made: (env) => says(env, 'journal.window.sources.bluesky.disc.receipt', ALICE)
        && env.root.querySelector('[data-action="reconnect"]') !== null,
    },
    pause: {
      press: (env) => press(env, 'pause'),
      made: (env) => env.root.querySelector('[data-action="resume"]') !== null,
      again: true,
    },
    resume: {
      accounts: [mkAccount({ paused: true, state: 'paused', phase: 'paused' })],
      press: (env) => press(env, 'resume'),
      made: (env) => env.root.querySelector('[data-action="pause"]') !== null,
    },
    selection: {
      async fill(env) {
        if (env.root.querySelector('[data-section="widen"]')) return;
        await press(env, 'change-selection');
        const like = env.root.querySelector('[data-section="widen"]').querySelector('[data-kind="like"]').querySelector('input');
        like.checked = false;
        like.fire({ type: 'change' });
      },
      async press(env) {
        await this.fill(env);
        await press(env, 'save-selection');
      },
      made: (env) => env.root.querySelector('[data-section="widen"]') === null,
      kept: (env) => env.root.querySelector('[data-section="widen"]').querySelector('[data-kind="like"]').querySelector('input').checked === false,
    },
    check: {
      press: (env) => press(env, 'check-now'),
      made: (env) => env.root.querySelector('[data-action="check-now"]').disabled === false && !env.root.querySelector('.ss-notice.err'),
    },
    signIn: {
      accounts: [],
      fill: (env) => type(env, 'bsky-handle-input', 'new.example'),
      async press(env) {
        this.fill(env);
        await press(env, 'start-signin');
      },
      made: (env) => env.root.querySelector('[data-section="waiting"]') !== null,
      kept: (env) => env.root.querySelector('#bsky-handle-input').value === 'new.example',
    },
    callback: {
      accounts: [],
      pending: { attempt_id: 'att-0', state: 'pending', handle: 'new.example', authorize_url: 'https://bsky.social/auth' },
      async press(env) {
        type(env, 'bsky-redirect-paste', 'http://127.0.0.1:9/callback?code=1');
        await press(env, 'submit-callback');
      },
      made: (env) => env.root.querySelector('[data-section="confirm"]') !== null,
      kept: (env) => env.root.querySelector('#bsky-redirect-paste').value === 'http://127.0.0.1:9/callback?code=1',
    },
    confirm: {
      accounts: [],
      pending: VERIFIED('att-0'),
      press: (env) => press(env, 'confirm-account'),
      made: (env) => env.root.querySelector('.bsky-account-card') !== null,
    },
    cancel: {
      accounts: [],
      pending: VERIFIED('att-0'),
      press: (env) => press(env, 'cancel-confirm'),
      made: (env) => env.root.querySelector('[data-section="connect"]') !== null,
      again: true,
    },
  };
  const open = async (change) => {
    const env = makeEnv(manifestDir);
    const j = journal(env, { accounts: change.accounts, pending: change.pending });
    env.mount();
    await env.settle();
    return { env, j };
  };

  await test('review, cancel, exclude across days and recover with sync disconnected', async () => {
    const account = mkAccount({ connected: false, phase: 'disconnected' });
    const { env, j } = await open({ accounts: [account] });
    const posts = [];
    env.responders.push((url, method, body) => {
      if (url.startsWith(API + '/likes?')) {
        const i = Number(new URL(url, 'https://example.org').searchParams.get('offset'));
        return { body: {
          token: 'review', operation: 'receipt', did: account.did, start: 0, end: 2, days: 30,
          first: '20260101', last: '20260102',
          rows: [{ index: i, day: i ? '20260101' : '20260102', time: '010203_1', target: 'post' + i }],
        } };
      }
      if (url !== API + '/likes' || method !== 'POST') return undefined;
      posts.push(body);
      j.accounts = [{ ...account, likes_job: { operation: 'receipt', recovering: !!body.operation, total: 1, done: 0, left: 1 } }];
      return LOST;
    });
    await press(env, 'likes-review');
    await press(env, 'likes-all');
    env.root.querySelector('[data-modal-cancel]').click();
    assert.strictEqual(posts.length, 0);
    await press(env, 'likes-review');
    await press(env, 'likes-all');
    await press(env, 'likes-next');
    const input = env.root.querySelector('.bsky-like').querySelector('input');
    assert.ok(input.checked);
    input.checked = false;
    input.fire({ type: 'change' });
    await press(env, 'likes-previous');
    assert.ok(env.root.querySelector('.bsky-like').querySelector('input').checked);
    env.root.querySelector('[data-modal-confirm]').click();
    await env.settle();
    assert.deepStrictEqual(posts, [{ token: 'review', choice: { start: 0, end: 2, all: true, exceptions: [1] } }]);
    const help = env.t('journal.window.sources.bluesky.likes.retry');
    assert.strictEqual(env.root.querySelectorAll('.ss-helper-note').filter((note) => note.textContent === help).length, 1,
      'the help sits on its own line, apart from the progress count');
    j.accounts[0].likes_job = { operation: 'receipt', done: 1, left: 0, total: 1 };
    await env.flushOneTimer();
    await press(env, 'likes-undo');
    assert.deepStrictEqual(posts[1], { did: account.did, operation: 'receipt' });
    env.shell.dispose();
  });

  for (const [name, change] of Object.entries(CHANGES)) {
    for (const fate of ['500', 'cut', 'silent']) {
      await test(`${name}: made, and its reply lost (${fate}), it is shown as made`, async () => {
        const { env, j } = await open(change);
        j.fate = fate;
        await change.press(env);
        assert.ok(change.made(env), env.root.textContent.slice(0, 400));
        assert.ok(!unsure(env));
        assert.deepStrictEqual([j.sent.length, j.made], [1, 1]);
        env.shell.dispose();
      });
    }

    await test(`${name}: with no answer and nothing made, it says so, keeps the work, and asks before it goes again`, async () => {
      const { env, j } = await open(change);
      j.fate = 'gone';
      await change.press(env);
      assert.ok(unsure(env), env.root.textContent.slice(0, 400));
      assert.ok(!change.made(env) || name === 'check');
      if (change.kept) assert.ok(change.kept(env), 'the work stays');
      assert.strictEqual(env.root.querySelectorAll('button').filter((button) => button.disabled).length, 0, 'every control works at once');
      j.fate = null;
      await change.press(env);
      if (!change.again) {
        assert.strictEqual(env.shell.questions.length, 1);
        assert.strictEqual(j.sent.length, 1, 'nothing goes without a yes');
        env.shell.say(true);
        await change.press(env);
      }
      assert.deepStrictEqual([j.sent.length, j.made], [2, 1]);
      assert.ok(change.made(env));
      assert.ok(!unsure(env));
      env.shell.dispose();
    });

    await test(`${name}: refused for ended access, it gives that reason`, async () => {
      const { env, j } = await open(change);
      j.fate = REFUSED;
      await change.press(env);
      assert.deepStrictEqual(env.shell.endings, ['denied']);
      assert.ok(env.root.textContent.includes('access has ended here'));
      assert.ok(!unsure(env));
      env.shell.dispose();
    });
  }

  await sourceShell.lockCases(test, CHANGES, {
    async open(change) {
      const { env, j } = await open(change);
      return { h: env, j };
    },
    unsure,
    status: API,
    idle: {
      steady: {
        change: CHANGES.pause,
        move(j) { j.accounts = [mkAccount({ handle: 'since.example' })]; },
        shows: (env) => env.root.textContent.includes('since.example'),
      },
      'while it polls': {
        change: { ...CHANGES.pause, accounts: [mkAccount({ phase: 'syncing', progress: { active: true, fetched: 1, target: null, collection: null } })] },
        move(j) { j.accounts = [{ ...j.accounts[0], handle: 'since.example' }]; },
        shows: (env) => env.root.textContent.includes('since.example'),
      },
    },
  });

  for (const fate of ['gone', 'slow']) {
    const when = fate === 'gone' ? 'once it is in doubt' : 'while it is out';
    await test(`an address the app handed over, and a lock ${when}: it isn't drawn, and a press doesn't send it again`, async () => {
      const env = makeEnv(manifestDir);
      const j = journal(env, { accounts: [] });
      env.win.solstoneOAuthBroker = {
        supportsNativeBroker: () => true,
        async run({ start, finish }) {
          await start({ redirectUri: 'app.solstone:/callback' });
          j.fate = fate;
          return { ok: true, result: await finish({ callbackUrl: 'app.solstone:/callback?code=zq7' }) };
        },
      };
      env.mount();
      await env.settle();
      await CHANGES.signIn.press(env);
      const sent = j.sent.length;
      const holds = () => env.root.textContent.includes('zq7')
        || env.root.querySelectorAll('input').some((input) => String(input.value).includes('zq7'));
      await env.shell.lock();
      assert.ok(!holds());
      await env.shell.unlock();
      assert.ok(unsure(env));
      assert.ok(!holds());
      await press(env, 'submit-callback');
      assert.ok(says(env, 'journal.window.sources.bluesky.err.callback'));
      assert.strictEqual(j.sent.length, sent);
      env.shell.dispose();
    });

    await test(`an address the owner typed, and a lock ${when}: it is still there, and goes again only when the owner says so`, async () => {
      const { env, j } = await open(CHANGES.callback);
      j.fate = fate;
      await CHANGES.callback.press(env);
      const typed = env.root.querySelector('#bsky-redirect-paste').value;
      assert.ok(typed);
      await env.shell.lock();
      await env.shell.unlock();
      assert.ok(unsure(env));
      assert.strictEqual(env.root.querySelector('#bsky-redirect-paste').value, typed);
      env.shell.say(false);
      await press(env, 'submit-callback');
      assert.strictEqual(env.shell.questions.length, 1);
      assert.strictEqual(j.sent.length, 1);
      assert.strictEqual(env.root.querySelector('#bsky-redirect-paste').value, typed);
      env.shell.dispose();
    });
  }

  await test('a confirm that was made late, and its account cut off since, isn’t called expired on the next press', async () => {
    const { env, j } = await open(CHANGES.confirm);
    j.fate = 'late';
    await CHANGES.confirm.press(env);
    assert.ok(unsure(env));
    j.land();
    j.accounts = j.accounts.map((acct) => ({ ...acct, state: 'needs_attention', phase: 'needs_attention', error: 'account' }));
    j.fate = { status: 410, body: { error: 'expired', error_code: 'expired' } };
    env.shell.say(true);
    await CHANGES.confirm.press(env);
    assert.strictEqual(j.sent.length, 2);
    assert.ok(unsure(env) && !says(env, 'journal.window.sources.bluesky.err.expired'));
    assert.strictEqual(env.root.querySelectorAll('.bsky-account-card').length, 1);
    env.shell.dispose();
  });

  await test('an address the app handed over, answered with a fault that can follow a save: the sign-in goes on', async () => {
    const env = makeEnv(manifestDir);
    const j = journal(env, { accounts: [] });
    env.win.solstoneOAuthBroker = {
      supportsNativeBroker: () => true,
      async run({ start, finish }) {
        await start({ redirectUri: 'app.solstone:/callback' });
        j.fate = { status: 503, body: { error: 'storage', error_code: 'storage' } };
        return { ok: true, result: await finish({ callbackUrl: 'app.solstone:/callback?code=1' }) };
      },
    };
    env.mount();
    await env.settle();
    await CHANGES.signIn.press(env);
    assert.ok(unsure(env) && CHANGES.signIn.made(env));
    env.shell.dispose();
  });

  await test('a handle that isn’t there is told so also when the page was hidden meanwhile, and the next one goes', async () => {
    const { env, j } = await open(CHANGES.signIn);
    let answer = null;
    j.fate = new Promise((resolve) => { answer = resolve; });
    type(env, 'bsky-handle-input', 'nobody.example');
    await press(env, 'start-signin');
    await env.shell.show(false);
    await env.shell.show(true);
    answer({ status: 400, body: { error: 'account_unavailable', error_code: 'account_unavailable' } });
    await env.settle();
    assert.ok(says(env, 'journal.window.sources.bluesky.err.notfound', [['handle', 'nobody.example']]) && !unsure(env));
    j.fate = null;
    await CHANGES.signIn.press(env);
    assert.ok(CHANGES.signIn.made(env));
    assert.deepStrictEqual([j.sent.length, env.shell.questions.length], [2, 0]);
    env.shell.dispose();
  });

  await test('a change that lands after its own check is shown by the next read of the accounts', async () => {
    for (const name of ['disconnect', 'pause', 'selection', 'confirm', 'signIn']) {
      const change = CHANGES[name];
      const { env, j } = await open(change);
      j.fate = 'late';
      await change.press(env);
      assert.ok(unsure(env), name);
      j.land();
      await env.shell.show(false);
      await env.shell.show(true);
      assert.ok(change.made(env), name);
      assert.ok(!unsure(env), name);
      env.shell.dispose();
    }
  });

  await test('a listed refusal gives its reason, unless what was asked for is already so', async () => {
    const refusals = [
      ['pause', { status: 409, body: { error: 'changed', error_code: 'changed' } }, 'journal.window.sources.bluesky.err.network'],
      ['selection', { status: 409, body: { error: 'changed', error_code: 'changed' } }, 'journal.window.sources.bluesky.err.network'],
      ['check', { status: 503, body: { error: 'storage', error_code: 'storage' } }, 'journal.window.sources.bluesky.err.storage'],
      ['signIn', { status: 409, body: { error: 'busy', error_code: 'busy' } }, 'journal.window.sources.bluesky.err.busy'],
      ['signIn', { status: 400, body: { error: 'host_unsupported', error_code: 'host_unsupported' } }, 'journal.window.sources.bluesky.err.unsupported'],
      ['callback', { status: 400, body: { error: 'callback', error_code: 'callback' } }, 'journal.window.sources.bluesky.err.callback'],
      ['callback', { status: 410, body: { error: 'expired', error_code: 'expired' } }, 'journal.window.sources.bluesky.err.expired'],
      ['confirm', { status: 409, body: { error: 'proof_required', error_code: 'proof_required' } }, 'journal.window.sources.bluesky.err.expired'],
      ['confirm', { status: 400, body: { error: 'invalid', error_code: 'invalid' } }, 'journal.window.sources.bluesky.err.network'],
    ];
    // Called off in another window: gone, and no account came of it.
    const gone = await open(CHANGES.confirm);
    gone.j.pending = null;
    gone.j.fate = { status: 410, body: { error: 'expired', error_code: 'expired' } };
    await press(gone.env, 'confirm-account');
    assert.ok(says(gone.env, 'journal.window.sources.bluesky.err.expired'));
    gone.env.shell.dispose();

    for (const [name, answer, key] of refusals) {
      const { env, j } = await open(CHANGES[name]);
      j.fate = answer;
      await CHANGES[name].press(env);
      assert.ok(says(env, key), `${name} ${answer.body.error}`);
      assert.ok(!unsure(env), name);
      assert.strictEqual(j.sent.length, 1, name);
      j.fate = null;
      if (env.root.querySelector('[data-section="confirm"], .bsky-account-card')) {
        await CHANGES[name].press(env);
        assert.strictEqual(env.shell.questions.length, 0, 'nothing is open, so nothing is asked');
        assert.strictEqual(j.sent.length, 2, name);
      }
      env.shell.dispose();
    }

    // The setup is gone because another window confirmed it.
    const { env, j } = await open(CHANGES.confirm);
    j.accounts = [mkAccount({ did: 'did:plc:new1', handle: 'new.example', selection: { kinds: ['post', 'article', 'repost', 'like'], since: null, future_only: false } })];
    j.pending = null;
    j.fate = { status: 410, body: { error: 'expired', error_code: 'expired' } };
    await press(env, 'confirm-account');
    assert.ok(CHANGES.confirm.made(env));
    assert.ok(!says(env, 'journal.window.sources.bluesky.err.expired'));
    env.shell.dispose();
  });

  await test('a check the journal made by itself before the press doesn’t pass for this one', async () => {
    const checked = mkAccount({ last_checked: '2026-12-11T15:59:00Z' });
    const checking = mkAccount({ phase: 'syncing', progress: { active: true, fetched: 1, target: null, collection: null } });
    for (const [now, fate, key] of [
      [checked, 'gone', 'journal.window.shared.write.unconfirmed'],
      [checked, { status: 503, body: { error: 'storage', error_code: 'storage' } }, 'journal.window.sources.bluesky.err.storage'],
      [checking, 'gone', 'journal.window.shared.write.unconfirmed'],
    ]) {
      const { env, j } = await open({});
      j.accounts = [now];
      j.fate = fate;
      await press(env, 'check-now');
      assert.ok(says(env, key), key);
      assert.strictEqual(env.timers.size, now === checking ? 1 : 0, 'what is running is followed');
      env.shell.dispose();
    }
  });

  await test('an owner who leaves before a check could go is told that it wasn’t sent', async () => {
    const { env, j } = await open({});
    let release = null;
    j.readFails = new Promise((resolve) => { release = () => resolve({ body: { accounts: j.accounts } }); });
    await press(env, 'check-now');
    env.shell.dispose();
    release();
    await env.settle();
    assert.deepStrictEqual(j.sent, []);
    assert.deepStrictEqual(env.shell.notices.map((notice) => notice.title), [env.t('journal.window.shared.write.not.sent')]);
  });

  await test('a check goes only once the journal has said what is there, and a second press is a new one', async () => {
    const { env, j } = await open({});
    j.readFails = LOST;
    await press(env, 'check-now');
    assert.ok(says(env, 'journal.window.shared.write.not.sent'));
    assert.deepStrictEqual(j.sent, []);
    assert.strictEqual(env.root.querySelectorAll('button').filter((button) => button.disabled).length, 0);
    j.readFails = null;
    j.fate = 'gone';
    await press(env, 'check-now');
    assert.ok(unsure(env));
    assert.strictEqual(env.shell.questions.length, 0);
    // It was made after all, and is over.
    j.accounts = [mkAccount({ last_checked: '2026-12-11T15:59:00Z' })];
    j.fate = null;
    await press(env, 'check-now');
    assert.deepStrictEqual([j.sent.length, j.made, env.shell.questions.length], [2, 1, 0]);
    assert.ok(!unsure(env));
    env.shell.dispose();
  });

  await test('an account that was connected this way before doesn’t show that it was connected again', async () => {
    const { env, j } = await open({
      accounts: [mkAccount({ did: 'did:plc:new1', handle: 'new.example', selection: { kinds: ['post', 'article', 'repost', 'like'], since: null, future_only: false } })],
      pending: VERIFIED('att-0'),
    });
    let answer = null;
    j.fate = new Promise((resolve) => { answer = resolve; });
    await press(env, 'confirm-account');
    // Called off in another window.
    j.pending = null;
    answer(LOST);
    await env.settle();
    assert.ok(unsure(env));
    env.shell.dispose();

  });

  const ALL = { kinds: ['post', 'article', 'repost', 'like'], since: null, future_only: false };
  const NEW = (patch) => mkAccount({ did: 'did:plc:new1', handle: 'new.example', selection: ALL, ...patch });
  const SICK = NEW({ state: 'needs_attention', phase: 'needs_attention', error: { code: 'account' } });
  const GONE = NEW({ connected: false, state: 'off', phase: 'disconnected' });
  const SYNCING = NEW({ phase: 'syncing', progress: { active: true, fetched: 1, target: null, collection: null } });
  const EXPIRED = 'journal.window.sources.bluesky.err.expired';
  const OVER = { status: 410, body: { error: 'expired', error_code: 'expired' } };
  const phaseOf = (env) => env.root.querySelector('.bsky-account-card').getAttribute('data-phase');
  const accountReads = (env) => env.requests.filter((one) => one.method === 'GET' && one.url === API).length;
  // An account on the page, and its sign-in done once more.
  const verified = async (account) => {
    const { env, j } = await open({ accounts: [account] });
    await press(env, account === SICK ? 'verify-again' : 'show-add-another');
    await CHANGES.signIn.press(env);
    await CHANGES.callback.press(env);
    Object.assign(j, { sent: [], made: 0 });
    return { env, j };
  };

  await test('a sign-in that is over by the time it is confirmed: the accounts say whether it is as the owner asked', async () => {
    for (const [was, now, done] of [
      // A first copy of the request connected it.
      [SICK, SYNCING, true],
      [NEW(), NEW(), true],
      // Called off or replaced in another window.
      [SICK, SICK, false],
      [NEW(), GONE, false],
      [NEW(), SICK, false],
      [NEW(), NEW({ selection: { ...ALL, kinds: ['post'] } }), false],
    ]) {
      const { env, j } = await verified(was);
      j.accounts = [now];
      j.pending = null;
      j.fate = OVER;
      const before = accountReads(env);
      await press(env, 'confirm-account');
      const name = `${was.phase} then ${now.phase}`;
      assert.strictEqual(accountReads(env) - before, 1, 'one new read');
      assert.strictEqual(says(env, EXPIRED), !done, name);
      assert.strictEqual(phaseOf(env), now.phase, name);
      assert.ok(!env.root.querySelector('[data-section="confirm"]') && !unsure(env));
      assert.strictEqual(env.timers.size, now === SYNCING ? 1 : 0, 'what is running is followed');
      env.shell.dispose();
    }

    const { env, j } = await verified(SICK);
    j.accounts = [NEW()];
    j.pending = null;
    j.fate = OVER;
    j.readFails = LOST;
    await press(env, 'confirm-account');
    assert.ok(unsure(env) && !says(env, EXPIRED), 'nothing could say what came of it');
    j.readFails = null;
    await env.shell.show(false);
    await env.shell.show(true);
    assert.strictEqual(phaseOf(env), 'steady');
    env.shell.dispose();
  });

  await test('a confirm in doubt whose sign-in is found to be over leads to the accounts, not to an expired sign-in', async () => {
    const counting = { ...VERIFIED('att-0'), counts: { post: null, article: null, repost: null, like: null }, estimate: null, preview_done: false };
    for (const [now, done] of [[NEW(), true], [SYNCING, true], [SICK, false], [GONE, false]]) {
      const { env, j } = await open({ accounts: [NEW()], pending: counting });
      j.fate = '500';
      await press(env, 'confirm-account');
      assert.ok(unsure(env) && env.root.querySelector('[data-section="confirm"]'));
      j.accounts = [now];
      // It is asked again after a read that failed.
      env.responders.push((url, method) => (method === 'GET' && url === API && !j.back ? LOST : undefined));
      await env.shell.tick();
      assert.ok(env.root.querySelector('[data-section="confirm"]') && !says(env, EXPIRED));
      j.back = true;
      await env.shell.tick();
      assert.ok(!says(env, EXPIRED), now.phase);
      assert.strictEqual(unsure(env), !done, now.phase);
      assert.ok(!env.root.querySelector('[data-section="confirm"]'));
      assert.strictEqual(phaseOf(env), now.phase);
      env.shell.dispose();
    }

    // With no change in doubt it has expired.
    const { env, j } = await open({ accounts: [NEW()], pending: counting });
    j.pending = null;
    await env.shell.tick();
    assert.ok(says(env, EXPIRED));
    env.shell.dispose();

    const found = await open({ accounts: [NEW()], pending: VERIFIED('att-0') });
    found.j.pending = null;
    found.j.accounts = [SICK];
    found.j.fate = OVER;
    await press(found.env, 'confirm-account');
    assert.ok(says(found.env, EXPIRED) && phaseOf(found.env) === 'needs_attention');
    found.env.shell.dispose();
  });

  await test('a sign-in called off in doubt is over, not expired, when the journal has it no more', async () => {
    const { env, j } = await open(CHANGES.callback);
    j.fate = 'late';
    await press(env, 'cancel-signin');
    assert.ok(unsure(env));
    j.land();
    await env.shell.tick();
    assert.ok(CHANGES.cancel.made(env) && !says(env, EXPIRED) && !unsure(env), env.root.textContent.slice(0, 300));
    env.shell.dispose();

    // A clear no to the second press leaves the first in doubt.
    const twice = await open(CHANGES.callback);
    twice.j.fate = 'gone';
    await press(twice.env, 'cancel-signin');
    assert.ok(unsure(twice.env));
    twice.j.fate = REFUSED;
    await press(twice.env, 'cancel-signin');
    assert.ok(!unsure(twice.env));
    twice.j.pending = null;
    await twice.env.shell.tick();
    assert.ok(!says(twice.env, EXPIRED), twice.env.root.textContent.slice(0, 300));
    twice.env.shell.dispose();
  });

  // A press the owner is told is in doubt, and what answers it afterwards.
  const inDoubt = async (change, name) => {
    const box = await open(change);
    let answer = null;
    box.j.fate = new Promise((resolve) => { answer = resolve; });
    await CHANGES[name].press(box.env);
    await box.env.shell.wait(31000);
    await box.env.shell.wait(31000);
    assert.ok(unsure(box.env), name);
    box.j.fate = null;
    return { ...box, async reply(body) { answer({ body }); await box.env.settle(); } };
  };

  await test('a reply that comes after the owner was told of the doubt ends it, and what the journal has by now is drawn', async () => {
    for (const [name, old] of [
      ['pause', { paused: true, state: 'paused', phase: 'paused' }],
      ['selection', { selection: { ...ALL, kinds: ['post'] } }],
      ['disconnect', { connected: false, state: 'off', phase: 'disconnected' }],
    ]) {
      const { env, j, reply } = await inDoubt({}, name);
      // Another window has changed it again.
      j.accounts = [mkAccount({ handle: 'since.example', phase: 'syncing', progress: { active: true, fetched: 1, target: null, collection: null } })];
      const before = accountReads(env);
      await reply({ accounts: [mkAccount(old)] });
      assert.strictEqual(accountReads(env) - before, 1, 'one new read');
      assert.ok(env.root.textContent.includes('since.example') && phaseOf(env) === 'syncing', name);
      assert.ok(!unsure(env), name);
      assert.ok(!says(env, 'journal.window.sources.bluesky.disc.receipt', ALICE), 'it isn’t disconnected any more');
      assert.strictEqual(env.timers.size, 1, 'what is running is followed');
      env.shell.dispose();
    }

    // As the owner asked, and still so.
    const { env, j, reply } = await inDoubt({}, 'disconnect');
    j.accounts = [mkAccount({ connected: false, state: 'off', phase: 'disconnected' })];
    await reply({ accounts: j.accounts });
    assert.ok(CHANGES.disconnect.made(env));
    env.shell.dispose();
  });

  await test('a reply that comes while the page is hidden, unread or left waits for the next read, and that is drawn', async () => {
    const since = () => [mkAccount({ handle: 'since.example' })];
    const old = { accounts: [mkAccount({ paused: true, state: 'paused', phase: 'paused' })] };
    const hidden = await inDoubt({}, 'pause');
    await hidden.env.shell.show(false);
    hidden.j.accounts = since();
    const before = accountReads(hidden.env);
    await hidden.reply(old);
    assert.strictEqual(accountReads(hidden.env), before, 'nothing is read while it is hidden');
    await hidden.env.shell.show(true);
    assert.strictEqual(accountReads(hidden.env) - before, 1, 'one new read');
    assert.ok(phaseOf(hidden.env) === 'steady' && !unsure(hidden.env));
    hidden.env.shell.dispose();

    const unread = await inDoubt({}, 'pause');
    unread.j.readFails = LOST;
    await unread.reply(old);
    assert.ok(phaseOf(unread.env) === 'steady' && unsure(unread.env));
    unread.j.readFails = null;
    unread.j.accounts = since();
    await unread.env.shell.show(false);
    await unread.env.shell.show(true);
    assert.ok(unread.env.root.textContent.includes('since.example') && !unsure(unread.env));
    unread.env.shell.dispose();

    // Left, and answered meanwhile. The same press again asks about that one.
    const same = {};
    const left = await inDoubt(same, 'selection');
    left.env.shell.dispose();
    await left.reply({ accounts: [mkAccount({ handle: 'old.example' })] });
    left.j.accounts = since();
    left.env.mount();
    await left.env.settle();
    await CHANGES.selection.press(left.env);
    assert.ok(left.env.root.textContent.includes('since.example') && !left.env.root.textContent.includes('old.example'));
    left.env.shell.dispose();
  });

  await test('a late reply leaves a newer change, and the words about it, as they are', async () => {
    const { env, j, reply } = await inDoubt({}, 'selection');
    const old = j.accounts;
    await press(env, 'pause');
    assert.strictEqual(phaseOf(env), 'paused');
    j.fate = 'gone';
    await press(env, 'resume');
    assert.ok(unsure(env));
    await reply({ accounts: old });
    assert.strictEqual(phaseOf(env), 'paused');
    assert.ok(unsure(env), 'the newer one is still in doubt');
    env.shell.dispose();

    // A reason for the older one says nothing about the newer.
    const other = await inDoubt({}, 'selection');
    await press(other.env, 'pause');
    await other.reply({ accounts: other.j.accounts });
    assert.strictEqual(phaseOf(other.env), 'paused');
    other.env.shell.dispose();
  });

  await test('a late reply to a check, a pause or a disconnect says nothing of the newer change, and is read about once', async () => {
    for (const [name, body] of [
      ['check', { accepted: false, phase: 'paused' }], ['pause', { accounts: [mkAccount({})] }], ['disconnect', { accounts: [mkAccount({})] }],
    ]) {
      const { env, j, reply } = await inDoubt({}, name);
      j.fate = 'gone';
      await CHANGES.selection.press(env);
      const before = accountReads(env);
      await reply(body);
      assert.ok(unsure(env), `${name}: the newer one is still in doubt`);
      assert.ok(CHANGES.selection.kept(env), `${name}: its choice stays open`);
      assert.strictEqual(accountReads(env) - before, 1, name);
      env.shell.dispose();
    }

    // Paused when it was asked for, and not any more.
    const { env, reply } = await inDoubt({}, 'check');
    await reply({ accepted: false, phase: 'paused' });
    assert.ok(!unsure(env) && !says(env, 'journal.window.sources.bluesky.state.paused'));
    env.shell.dispose();
  });

  await test('a sign-in the journal began late leaves a newer change where it is', async () => {
    const { env, j } = await open({});
    await press(env, 'show-add-another');
    let answer = null;
    j.fate = new Promise((resolve) => { answer = resolve; });
    await CHANGES.signIn.press(env);
    await env.shell.wait(31000);
    await env.shell.wait(31000);
    assert.ok(unsure(env));
    j.fate = null;
    await press(env, 'pause');
    j.pending = { attempt_id: 'att-9', state: 'pending', handle: 'new.example', authorize_url: 'https://bsky.social/auth' };
    answer({ body: j.pending });
    await env.settle();
    assert.ok(CHANGES.pause.made(env) && !CHANGES.signIn.made(env));
    env.shell.dispose();
  });

  await test('a late reply to a callback is told by what has become of the sign-in since', async () => {
    const { env, j, reply } = await inDoubt(CHANGES.callback, 'callback');
    j.pending = { ...j.pending, state: 'failed', error_code: 'denied' };
    await reply(VERIFIED('att-0'));
    assert.ok(!CHANGES.callback.made(env) && !unsure(env));
    env.shell.dispose();
  });

  await test('a confirm is proved by the account and by its setup being gone, also when that is seen later', async () => {
    const there = [mkAccount({ did: 'did:plc:new1', handle: 'new.example' })];
    const { env, j } = await open(CHANGES.confirm);
    let answer = null;
    j.fate = new Promise((resolve) => { answer = resolve; });
    await CHANGES.confirm.press(env);
    j.accounts = there;
    answer(LOST);
    await env.settle();
    assert.ok(unsure(env), 'its setup is still there');
    env.shell.dispose();

    const later = await open({ ...CHANGES.confirm, pending: { ...VERIFIED('att-0'), preview_done: false, counts: { post: 1 }, estimate: null } });
    later.j.fate = 'gone';
    await CHANGES.confirm.press(later.env);
    later.j.pending = null;
    await later.env.shell.tick();
    assert.ok(unsure(later.env) && !later.env.root.querySelector('[data-section="confirm"]'));
    later.j.accounts = there;
    await later.env.shell.show(false);
    await later.env.shell.show(true);
    assert.ok(CHANGES.confirm.made(later.env) && !unsure(later.env));
    later.env.shell.dispose();
  });

  await test('a sign-in the journal began late is waited for only while it is still there', async () => {
    for (const there of [true, false]) {
      const { env, j, reply } = await inDoubt(CHANGES.signIn, 'signIn');
      const started = { attempt_id: 'att-9', state: 'pending', handle: 'new.example', authorize_url: 'https://bsky.social/auth' };
      j.pending = there ? { ...started, handle: '@new.example' } : null;
      await reply(started);
      assert.strictEqual(CHANGES.signIn.made(env), there);
      assert.ok(!unsure(env));
      env.shell.dispose();
    }
  });

  await test('a check answered with a reason after it was made is shown as made', async () => {
    const { env, j } = await open({});
    j.fate = new Promise((resolve) => {
      j.answer = () => {
        j.accounts = [mkAccount({ phase: 'syncing', progress: { active: true, fetched: 1, target: null, collection: null } })];
        resolve({ status: 503, body: { error: 'storage', error_code: 'storage' } });
      };
    });
    await press(env, 'check-now');
    j.answer();
    await env.settle();
    assert.ok(!says(env, 'journal.window.sources.bluesky.err.storage') && phaseOf(env) === 'syncing');
    env.shell.dispose();
  });

  await test('a dialog that is still open when its answer has been dealt with can be answered again', async () => {
    const { env } = await open({});
    let asked = 0;
    for (const fails of [false, true]) {
      const { confirmBtn, cancelBtn, close } = env.win.SolSelectiveSync.openConfirmModal(env.doc, null, env.root, {
        title: 'x',
        body: 'x',
        confirmLabel: 'x',
        async onConfirm() {
          asked += 1;
          if (fails) throw new Error('x');
        },
      });
      confirmBtn.click();
      assert.ok(confirmBtn.disabled && cancelBtn.disabled);
      await env.settle();
      assert.ok(!confirmBtn.disabled && !cancelBtn.disabled);
      confirmBtn.click();
      await env.settle();
      close(false);
    }
    assert.strictEqual(asked, 4);
    env.shell.dispose();
  });

  await test('a disconnect isn’t asked about while another change is on its way', async () => {
    const { env, j } = await open({});
    j.fate = 'slow';
    await press(env, 'pause');
    await press(env, 'disconnect');
    assert.ok(!env.root.querySelector('[data-modal-confirm="true"]'));
    j.answer();
    await env.settle();
    await press(env, 'disconnect');
    assert.ok(env.root.querySelector('[data-modal-confirm="true"]'));
    env.shell.dispose();
  });

  await test('a sign-in that was over before isn’t called canceled, and an account it connected is shown', async () => {
    for (const accounts of [[], [mkAccount({ did: 'did:plc:new1', handle: 'new.example' })]]) {
      const { env, j } = await open(CHANGES.callback);
      j.pending = null;
      j.accounts = accounts;
      j.fate = { status: 410, body: { error: 'expired', error_code: 'expired' } };
      await press(env, 'cancel-signin');
      assert.ok(!says(env, 'journal.window.sources.bluesky.err.canceled'));
      assert.strictEqual(env.root.querySelectorAll('.bsky-account-card').length, accounts.length);
      env.shell.dispose();
    }
  });

  await test('a return while a change is out is read for once that change has ended', async () => {
    const { env, j } = await open({});
    let answer = null;
    j.fate = new Promise((resolve) => { answer = resolve; });
    await press(env, 'pause');
    await env.shell.show(false);
    j.accounts = [mkAccount({ phase: 'partial' })];
    await env.shell.show(true);
    answer(REFUSED);
    await env.settle();
    assert.strictEqual(env.root.querySelector('.bsky-account-card').getAttribute('data-phase'), 'partial');
    env.shell.dispose();
  });

  await test('a sign-in that was there before the press doesn’t pass for a new one', async () => {
    const { env, j } = await open({ accounts: [mkAccount({ phase: 'syncing', progress: { active: true, fetched: 1, target: null, collection: null } })] });
    j.pending = { attempt_id: 'att-other', state: 'pending', handle: 'new.example', authorize_url: 'https://bsky.social/auth' };
    await env.shell.tick();
    await press(env, 'show-add-another');
    j.fate = 'gone';
    await CHANGES.signIn.press(env);
    assert.ok(unsure(env));
    assert.ok(!CHANGES.signIn.made(env));
    env.shell.dispose();
  });

  await test('two presses are one request, and Enter while a sign-in starts is none', async () => {
    const { env, j } = await open(CHANGES.signIn);
    type(env, 'bsky-handle-input', 'new.example');
    const input = env.root.querySelector('#bsky-handle-input');
    env.root.querySelector('[data-action="start-signin"]').click();
    input.fire({ type: 'keydown', key: 'Enter', preventDefault() {} });
    type(env, 'bsky-handle-input', 'other.example');
    env.root.querySelector('#bsky-handle-input').fire({ type: 'keydown', key: 'Enter', preventDefault() {} });
    await env.settle();
    assert.strictEqual(j.sent.length, 1);
    env.shell.dispose();
  });

  await test('a choice for one account leaves a newer choice, and another account’s, as they are', async () => {
    const env = makeEnv(manifestDir);
    const j = journal(env, { accounts: [mkAccount({}), mkAccount({ did: 'did:plc:bob', handle: 'bob.example' })] });
    let release = null;
    env.responders.push((url, method, body) => (url === API + '/selection'
      ? new Promise((resolve) => { release = () => { j.made += 1; resolve({ body: { accounts: j.accounts.map((a) => (a.did === body.did ? { ...a, selection: body.selection } : a)) } }); }; })
      : undefined));
    env.mount();
    await env.settle();
    await press(env, 'change-selection', 0);
    env.root.querySelector('[data-action="save-selection"]').click();
    await env.settle();
    await press(env, 'change-selection', 1);
    release();
    await env.settle();
    const cards = env.root.querySelectorAll('.bsky-account-card');
    assert.ok(cards[0].querySelector('[data-section="widen"]') === null);
    assert.ok(cards[1].querySelector('[data-section="widen"]'), 'the other account’s stays open');

    env.root.querySelector('[data-action="save-selection"]').click();
    await env.settle();
    const like = env.root.querySelector('[data-section="widen"]').querySelector('[data-kind="like"]').querySelector('input');
    like.checked = false;
    like.fire({ type: 'change' });
    release();
    await env.settle();
    const panel = env.root.querySelector('[data-section="widen"]');
    assert.ok(panel, 'a choice made while the last one was being saved stays open');
    assert.strictEqual(panel.querySelector('[data-kind="like"]').querySelector('input').checked, false);
    env.shell.dispose();
  });

  await test('a read already under way never draws over a change', async () => {
    const { env, j } = await open({ accounts: [mkAccount({ progress: { active: true, fetched: 1, target: null, collection: null } })] });
    let release = null;
    const old = j.accounts;
    env.responders.push((url, method) => (url === API && method === 'GET' && !release
      ? new Promise((resolve) => { release = () => resolve({ body: { accounts: old } }); })
      : undefined));
    await env.shell.tick();
    assert.ok(release, 'the poll is out');
    await press(env, 'pause');
    assert.ok(CHANGES.pause.made(env));
    release();
    await env.settle();
    await press(env, 'show-add-another');
    assert.ok(CHANGES.pause.made(env), 'the older read is dropped');
    env.shell.dispose();
  });

  await test('on a link slower than the poll there is one read at a time, and its answer is drawn', async () => {
    const busy = mkAccount({ phase: 'syncing', progress: { active: true, fetched: 1, target: null, collection: null } });
    const { env, j } = await open({ accounts: [busy] });
    let release = null;
    const before = env.requests.length;
    const asked = () => env.requests.length - before;
    j.readFails = new Promise((resolve) => { release = resolve; });
    for (let i = 0; i < 5; i += 1) await env.shell.tick();
    assert.strictEqual(asked(), 1);
    release({ body: { accounts: [{ ...busy, phase: 'partial' }] } });
    await env.settle();
    assert.strictEqual(env.root.querySelector('.bsky-account-card').getAttribute('data-phase'), 'partial');
    await env.shell.tick();
    assert.strictEqual(asked(), 2, 'and the next one follows');
    env.shell.dispose();
  });

  await test('missed and refused reads leave the accounts alone and the poll running', async () => {
    const busy = mkAccount({ phase: 'syncing', progress: { active: true, fetched: 1, target: null, collection: null } });
    const { env, j } = await open({ accounts: [busy] });
    j.readFails = LOST;
    for (let i = 0; i < 3; i += 1) await env.shell.tick();
    assert.strictEqual(env.root.querySelectorAll('.bsky-account-card').length, 1);
    assert.ok(!says(env, 'journal.window.sources.bluesky.err.load'));
    j.readFails = null;
    j.accounts = [{ ...busy, phase: 'steady', progress: { active: false } }];
    await env.shell.tick();
    assert.strictEqual(env.root.querySelector('.bsky-account-card').getAttribute('data-phase'), 'steady', 'the poll went on');
    assert.strictEqual(env.timers.size, 0, 'and stops when there is nothing to follow');

    // Idle, it reads once on return.
    const before = env.requests.length;
    await env.shell.show(false);
    j.accounts = [{ ...busy, phase: 'partial', progress: { active: false } }];
    await env.shell.show(true);
    assert.strictEqual(env.requests.length, before + 1);
    assert.strictEqual(env.root.querySelector('.bsky-account-card').getAttribute('data-phase'), 'partial');

    j.readFails = REFUSED;
    await env.shell.show(false);
    await env.shell.show(true);
    assert.strictEqual(env.win.location.href, '/', 'the shell takes a page whose access has ended away');
    assert.ok(env.root.querySelector('.bsky-account-card') !== null);
    assert.ok(!says(env, 'journal.window.sources.bluesky.err.load'));
    j.readFails = null;
    j.accounts = [busy];
    await env.shell.show(false);
    await env.shell.show(true);
    j.readFails = REFUSED;
    await env.shell.tick();
    j.readFails = null;
    j.accounts = [{ ...busy, phase: 'steady', progress: { active: false } }];
    await env.shell.tick();
    assert.strictEqual(env.root.querySelector('.bsky-account-card').getAttribute('data-phase'), 'steady', 'the poll goes on');
    env.shell.dispose();
  });

  await test('a poll that redraws keeps the typed handle, focus and caret, and an open question', async () => {
    const busy = mkAccount({ phase: 'syncing', progress: { active: true, fetched: 1, target: null, collection: null } });
    const { env, j } = await open({ accounts: [busy] });
    await press(env, 'show-add-another');
    type(env, 'bsky-handle-input', 'someone.example');
    const input = env.root.querySelector('#bsky-handle-input');
    input.focus();
    input.setSelectionRange(3, 5);
    j.accounts = [{ ...busy, progress: { active: true, fetched: 2, target: null, collection: null } }];
    await env.shell.tick();
    const again = env.root.querySelector('#bsky-handle-input');
    assert.ok(again !== input, 'the page was redrawn');
    assert.ok(env.doc.activeElement === again);
    assert.deepStrictEqual([again.value, again.selectionStart, again.selectionEnd], ['someone.example', 3, 5]);

    await press(env, 'disconnect');
    j.accounts = [{ ...busy, progress: { active: true, fetched: 3, target: null, collection: null } }];
    await env.shell.tick();
    assert.ok(env.root.querySelector('[data-modal="bluesky-disconnect"]'), 'the question stays open');
    env.root.querySelector('[data-modal-confirm="true"]').click();
    await env.settle();
    assert.ok(CHANGES.disconnect.made(env));
    env.shell.dispose();
  });

  await test('a disconnect on its way can’t be called off from its dialog', async () => {
    const { env, j } = await open({});
    let release = null;
    env.responders.push((url) => (url === API + '/disconnect'
      ? new Promise((resolve) => { release = () => { j.accounts = [{ ...j.accounts[0], connected: false, phase: 'disconnected' }]; resolve({ body: { accounts: j.accounts } }); }; })
      : undefined));
    await press(env, 'disconnect');
    const modal = env.root.querySelector('[data-modal="bluesky-disconnect"]');
    modal.querySelector('[data-modal-confirm="true"]').click();
    modal.querySelector('[data-modal-cancel="true"]').click();
    env.doc.fire({ type: 'keydown', key: 'Escape' });
    modal.fire({ type: 'click', target: modal });
    await env.settle();
    assert.ok(env.root.querySelector('[data-modal="bluesky-disconnect"]'));
    release();
    await env.settle();
    assert.ok(CHANGES.disconnect.made(env));
    assert.ok(env.root.querySelector('[data-modal="bluesky-disconnect"]') === null);
    env.shell.dispose();
  });

  await test('a sign-in outlives a lost callback in the app, and time away from the page', async () => {
    const env = makeEnv(manifestDir);
    const j = journal(env, { accounts: [] });
    const kept = new Map();
    env.win.sessionStorage = {
      getItem: (key) => (kept.has(key) ? kept.get(key) : null),
      setItem: (key, value) => { kept.set(key, value); },
      removeItem: (key) => { kept.delete(key); },
    };
    env.win.solstoneOAuthBroker = {
      supportsNativeBroker: () => true,
      async run({ start, finish }) {
        await start({ redirectUri: 'app.solstone:/callback' });
        j.fate = 'late';
        return { ok: true, result: await finish({ callbackUrl: 'app.solstone:/callback?code=1' }) };
      },
    };
    env.mount();
    await env.settle();
    await CHANGES.signIn.press(env);
    assert.ok(env.root.querySelector('[data-section="waiting"]'), 'the sign-in goes on being watched');
    assert.ok(unsure(env));
    // Long past the time a sign-in is given, the journal still has it finished.
    env.setNow(Date.parse('2026-12-11T19:00:00Z'));
    await env.shell.show(false);
    j.land();
    await env.shell.show(true);
    assert.ok(env.root.querySelector('[data-section="confirm"]'));
    assert.strictEqual(kept.size, 0, 'no change is left open');
    env.shell.dispose();

    const late = await open(CHANGES.callback);
    late.env.setNow(Date.parse('2026-12-11T19:00:00Z'));
    late.j.pending = null;
    await late.env.shell.tick();
    assert.ok(says(late.env, 'journal.window.sources.bluesky.err.expired'), 'and says when a sign-in has expired');
    late.env.shell.dispose();
  });

  await test('the address a sign-in came back to in the app is sent again until the journal has it, and is kept nowhere else', async () => {
    const env = makeEnv(manifestDir);
    const j = journal(env, { accounts: [] });
    const url = 'app.solstone:/callback?code=once';
    const stored = [];
    const kept = new Map();
    env.win.sessionStorage = {
      getItem: (key) => kept.get(key) ?? null,
      setItem(key, value) { stored.push(value); kept.set(key, value); },
      removeItem: (key) => { kept.delete(key); },
    };
    env.win.solstoneOAuthBroker = {
      supportsNativeBroker: () => true,
      async run({ start, finish }) {
        await start({ redirectUri: 'app.solstone:/callback' });
        j.fate = 'gone';
        return { ok: true, result: await finish({ callbackUrl: url }) };
      },
    };
    env.mount();
    await env.settle();
    await CHANGES.signIn.press(env);
    assert.ok(unsure(env));
    assert.strictEqual(env.root.querySelector('#bsky-redirect-paste').value, '', 'it isn’t shown');
    env.shell.say(true);
    await press(env, 'submit-callback');
    const handed = () => j.sent.filter((one) => one.url === API + '/callback').map((one) => one.body.callback_url);
    assert.deepStrictEqual(handed(), [url, url]);
    assert.ok(unsure(env));

    // It goes with its sign-in, and so does the doubt about it.
    assert.strictEqual(kept.size, 1);
    j.fate = null;
    await press(env, 'cancel-signin');
    assert.strictEqual(kept.size, 0);
    env.win.solstoneOAuthBroker = null;
    await CHANGES.signIn.press(env);
    assert.ok(CHANGES.signIn.made(env));
    await press(env, 'submit-callback');
    assert.strictEqual(handed().length, 2);
    assert.ok(says(env, 'journal.window.sources.bluesky.err.callback'));
    assert.ok(!stored.concat(env.shell.notices.map((notice) => JSON.stringify(notice))).some((text) => text.includes('once')));
    env.shell.dispose();
  });

  // A sign-in in the app: it gets ready, and brings back the address the sign-in
  // page ended on, each when the test says so.
  const appSignIn = async () => {
    const env = makeEnv(manifestDir);
    const j = journal(env, { accounts: [] });
    const url = 'app.solstone:/callback?code=zq7';
    const stored = [];
    const kept = new Map();
    env.win.sessionStorage = {
      getItem: (key) => kept.get(key) ?? null,
      setItem(key, value) { stored.push(value); kept.set(key, value); },
      removeItem: (key) => { kept.delete(key); },
    };
    const step = () => {
      let done;
      const wait = new Promise((resolve) => { done = resolve; });
      return { wait, async done() { done(); await env.settle(); } };
    };
    const ready = step();
    const back = step();
    env.win.solstoneOAuthBroker = {
      supportsNativeBroker: () => true,
      async run({ start, finish }) {
        await ready.wait;
        await start({ redirectUri: 'app.solstone:/callback' });
        await back.wait;
        return { ok: true, result: await finish({ callbackUrl: url }) };
      },
    };
    env.mount();
    await env.settle();
    await CHANGES.signIn.press(env);
    const sent = (to) => j.sent.filter((one) => one.url === API + to).map((one) => one.body);
    // The address is nowhere but in the page's memory.
    const hidden = () => !env.root.textContent.includes('zq7') && !env.win.location.href.includes('zq7') && !stored.join().includes('zq7')
      && !env.root.querySelectorAll('input').some((input) => String(input.value).includes('zq7'));
    return { env, j, url, ready: ready.done, back: back.done, sent, hidden };
  };
  const unsent = (env) => says(env, 'journal.window.shared.write.not.sent');
  const LOCKS = {
    'a lock that stays': async (env, next) => { await env.shell.lock(); await next(); await env.shell.unlock(); },
    'a lock that is over': async (env, next) => { await env.shell.lock(); await env.shell.unlock(); await next(); },
  };
  for (const [lock, during] of Object.entries(LOCKS)) {
    await test(`a sign-in in the app isn’t begun after ${lock}, until the owner presses again`, async () => {
      const { env, ready, sent } = await appSignIn();
      await during(env, async () => {
        await ready();
        assert.strictEqual(sent('/signin').length, 0);
      });
      assert.strictEqual(sent('/signin').length, 0);
      assert.ok(unsent(env) && CHANGES.signIn.kept(env));
      await press(env, 'start-signin');
      assert.strictEqual(sent('/signin').length, 1);
      assert.ok(CHANGES.signIn.made(env));
      env.shell.dispose();
    });

    await test(`the address a sign-in in the app came back with goes after ${lock} only when the owner presses, and once`, async () => {
      const { env, url, ready, back, sent, hidden } = await appSignIn();
      await ready();
      await during(env, async () => {
        await back();
        assert.ok(hidden());
        assert.strictEqual(sent('/callback').length, 0);
      });
      assert.strictEqual(sent('/callback').length, 0);
      assert.ok(unsent(env) && hidden());
      await env.shell.lock();
      await env.shell.unlock();
      assert.strictEqual(sent('/callback').length, 0);
      await press(env, 'submit-callback');
      assert.deepStrictEqual(sent('/callback').map((body) => body.callback_url), [url]);
      assert.ok(CHANGES.callback.made(env) && hidden());
      env.shell.dispose();
    });
  }

  await test('an address that was held goes with its sign-in: sent, called off, or left', async () => {
    const held = async () => {
      const page = await appSignIn();
      await page.ready();
      await page.env.shell.lock();
      await page.env.shell.unlock();
      await page.back();
      assert.ok(unsent(page.env));
      return page;
    };
    // There is no address to send.
    const none = async ({ env, sent }) => {
      const before = sent('/callback').length;
      await press(env, 'submit-callback');
      assert.strictEqual(sent('/callback').length, before);
      assert.ok(says(env, 'journal.window.sources.bluesky.err.callback'));
      env.shell.dispose();
    };
    const again = async (page) => {
      page.j.fate = null;
      page.env.win.solstoneOAuthBroker = null;
      await CHANGES.signIn.press(page.env);
      assert.ok(CHANGES.signIn.made(page.env));
      await none(page);
    };
    const refused = await held();
    refused.j.fate = { status: 400, body: { error: 'callback', error_code: 'callback' } };
    await press(refused.env, 'submit-callback');
    assert.strictEqual(refused.sent('/callback').length, 1);
    await none(refused);

    // Sent, and locked before it was answered.
    const out = await held();
    out.j.fate = 'slow';
    await press(out.env, 'submit-callback');
    await out.env.shell.lock();
    await out.env.shell.unlock();
    assert.strictEqual(out.sent('/callback').length, 1);
    await none(out);

    const cancelled = await held();
    await press(cancelled.env, 'cancel-signin');
    await again(cancelled);

    const left = await held();
    left.env.shell.dispose();
    left.env.mount();
    await left.env.settle();
    assert.ok(left.hidden());
    if (left.env.root.querySelector('[data-action="submit-callback"]')) await none(left);
    else await again(left);
  });

  await test('what a read has shown leaves no doubt behind', async () => {
    const { env, j } = await open(CHANGES.callback);
    const kept = new Map();
    env.win.sessionStorage = {
      getItem: (key) => kept.get(key) ?? null,
      setItem: (key, value) => { kept.set(key, value); },
      removeItem: (key) => { kept.delete(key); },
    };
    j.fate = 'late';
    await CHANGES.callback.press(env);
    assert.strictEqual(kept.size, 1);
    j.land();
    await env.shell.tick();
    assert.ok(CHANGES.callback.made(env));
    assert.strictEqual(kept.size, 0);
    env.shell.dispose();

    const other = await open(CHANGES.resume);
    other.j.fate = 'late';
    await CHANGES.resume.press(other.env);
    other.j.land();
    await other.env.shell.show(false);
    await other.env.shell.show(true);
    assert.ok(CHANGES.resume.made(other.env));
    // Paused again in another window.
    other.j.accounts = CHANGES.resume.accounts;
    await other.env.shell.show(false);
    await other.env.shell.show(true);
    other.j.fate = null;
    await CHANGES.resume.press(other.env);
    assert.ok(CHANGES.resume.made(other.env));
    assert.strictEqual(other.env.shell.questions.length, 0);
    other.env.shell.dispose();
  });

  await test('an address the journal wouldn’t take, or that came with no access left, isn’t sent again', async () => {
    for (const fate of [{ status: 400, body: { error: 'callback', error_code: 'callback' } }, REFUSED]) {
      const { env, j } = await open(CHANGES.callback);
      j.fate = fate;
      await CHANGES.callback.press(env);
      type(env, 'bsky-redirect-paste', '');
      await press(env, 'submit-callback');
      assert.strictEqual(j.sent.length, 1);
      env.shell.dispose();
    }
  });

  await test('syncing progress maps com.whtwnd.blog.entry to article progress copy without raw NSID', async () => {
    const env = makeEnv(manifestDir);
    env.responders.push((url, method) => {
      if (url === API && method === 'GET') {
        return {
          status: 200,
          body: {
            accounts: [
              mkAccount({
                did: 'did:plc:wwsync1',
                handle: 'writer.example',
                phase: 'syncing',
                progress: { active: true, fetched: 7, target: null, collection: 'com.whtwnd.blog.entry' },
              }),
            ],
          },
        };
      }
      return undefined;
    });
    const view = env.mount();
    await env.settle();
    const card = env.root.querySelector('.bsky-account-card');
    assert.ok(card, 'syncing card rendered');
    assert.ok(card.textContent.includes(env.t('journal.window.sources.bluesky.prog.col.article')));
    assert.strictEqual(card.textContent.includes('com.whtwnd.blog.entry'), false, 'raw WhiteWind NSID not shown directly in progress line');
    view.dispose();
  });

  await test('content after a first load that failed is reported', async () => {
    const env = makeEnv(manifestDir);
    const j = journal(env, {});
    j.readFails = { status: 500, body: {} };
    const ready = [];
    env.mount(ready);
    await env.settle();
    assert.ok(says(env, 'journal.window.sources.bluesky.err.load'));
    j.readFails = null;
    env.root.querySelector('button').click();
    await env.settle();
    assert.strictEqual(env.root.querySelectorAll('.bsky-account-card').length, 1);
    assert.deepStrictEqual(ready, ['error', 'content']);
    env.shell.dispose();
  });



  return cases;
};
