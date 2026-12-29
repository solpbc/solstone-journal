// SPDX-License-Identifier: AGPL-3.0-only
// Copyright (c) 2026 sol pbc

// End-to-end DOM tests for `/app/sources/email` running on the shared
// selective-sync frame (`SolSelectiveSync`) under plain Node.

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
    error.message = `email_source_dom: ${name}: ${error.message}`;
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
  append(...nodes) {
    nodes.forEach((n) => this.appendChild(typeof n === 'string' ? new TextNode(n) : n));
  }
  removeChild(node) {
    const i = this.childNodes.indexOf(node);
    if (i >= 0) this.childNodes.splice(i, 1);
    node.parentNode = null;
    return node;
  }
  querySelectorAll(selector) {
    const parts = selector.split(',').map((one) => one.trim());
    const out = [];
    const pending = [this];
    while (pending.length) {
      const el = pending.pop();
      if (el !== this) {
        for (const part of parts) {
          if (simpleMatch(el, part)) { out.push(el); break; }
        }
      }
      const kids = el.children;
      for (let i = kids.length - 1; i >= 0; i -= 1) pending.push(kids[i]);
    }
    return out;
  }
  querySelector(selector) { return this.querySelectorAll(selector)[0] || null; }
  focus() { this.ownerDocument.activeElement = this; }
  setSelectionRange(start, end) { this.selectionStart = start; this.selectionEnd = end; }
  click() {
    if (this.disabled) return;
    const event = { type: 'click', target: this, preventDefault() {} };
    this.fire(event);
    if (this.tagName === 'BUTTON' && this.getAttribute('type') === 'submit') {
      for (let at = this.parentNode; at; at = at.parentNode) {
        if (at.tagName === 'FORM') {
          at.fire({ type: 'submit', target: at, preventDefault() {} });
          break;
        }
      }
    }
  }
  input(val) {
    this.value = val;
    this.fire({ type: 'input', target: this });
  }
  change() {
    this.fire({ type: 'change', target: this });
  }
}

function makeDoc() {
  const doc = new Target();
  doc.createElement = (tag) => new Element(doc, tag);
  doc.createTextNode = (text) => new TextNode(text);
  doc.body = new Element(doc, 'body');
  const root = doc.createElement('main');
  root.setAttribute('id', 'sources-root');
  doc.body.appendChild(root);
  doc.activeElement = doc.body;
  doc.getElementById = (id) => (id === 'sources-root' ? root : doc.body.querySelector('#' + id));
  return { doc, root };
}

function flush() { return new Promise((r) => setImmediate(r)); }
async function settle() { for (let i = 0; i < 8; i += 1) await flush(); }

function harness(manifestDir, handler, opts = {}) {
  const { doc, root } = makeDoc();
  if (opts.lang) doc.documentElement = { lang: opts.lang };
  const requests = [];
  const ready = [];
  const dispatchedEvents = [];
  const win = {
    document: doc,
    location: opts.location || { pathname: '/app/sources/email', href: 'http://journal.test/app/sources/email', protocol: 'http:', hostname: 'journal.test' },
    logError: () => {},
    JournalFormat: { namedMonth: (label) => label && `shown ${label}` },
    CustomEvent: class CustomEvent {
      constructor(type, init) { this.type = type; this.detail = init ? init.detail : null; }
    },
    dispatchEvent(ev) {
      dispatchedEvents.push(ev && ev.type ? ev.type : String(ev));
      return true;
    },
  };
  win.top = win;
  if (opts.winExtras) Object.assign(win, opts.winExtras);
  if (opts.navigator) win.navigator = opts.navigator;
  if (opts.oauthBroker) win.solstoneOAuthBroker = opts.oauthBroker;
  if (opts.sessionStorage) win.sessionStorage = opts.sessionStorage;
  const ctx = journalContext({
    window: win, document: doc, location: win.location, navigator: win.navigator,
    sessionStorage: opts.sessionStorage,
    AbortController: globalThis.AbortController,
    URL: globalThis.URL,
    setTimeout: globalThis.setTimeout,
    clearTimeout: globalThis.clearTimeout,
    Map, Set, Promise, Intl, Date, Math, Number, String, Object, Array, Boolean, JSON, Error, RegExp, encodeURIComponent, decodeURIComponent,
  });
  ctx.globalThis = win;
  if (opts.useRealBroker) {
    vm.runInContext(fs.readFileSync(path.join(manifestDir, 'assets/static/oauth-broker.js'), 'utf8'), ctx);
  }
  vm.runInContext(fs.readFileSync(path.join(manifestDir, 'assets/sources/selective_sync_frame.js'), 'utf8'), ctx);
  // `pageState` shows a test what the page holds and doesn't draw.
  vm.runInContext(fs.readFileSync(path.join(manifestDir, 'assets/sources/email_source.js'), 'utf8')
    .replace('const state = {', 'const state = window.pageState = {'), ctx);

  async function answer({ url, method, body }) {
    requests.push({ url, method, body });
    return handler({ url, method, body });
  }
  const shell = sourceShell(manifestDir, {
    context: ctx, window: win, document: doc, answer,
    extras: { now: typeof opts.now === 'function' ? opts.now : () => NOW, timeZone: ZONE },
  });
  const { timers } = shell;
  const mounted = shell.mount('email', root, (s) => ready.push(s));
  async function firePollTimer() {
    const entries = [...timers.entries()];
    assert.ok(entries.length > 0, 'expected an armed poll timer');
    const [id, entry] = entries[0];
    timers.delete(id);
    entry.fn();
    await settle();
  }
  return { win, doc, root, location: win.location, requests, shell, timers, ready, dispatchedEvents, viewCtx: mounted.ctx, handle: { dispose: shell.dispose }, firePollTimer };
}

function iso(ms) { return new Date(ms).toISOString().replace('.000Z', 'Z'); }

module.exports = async function emailSourceDomCases(manifestDir) {
  await test('connect screen renders Trust Claim Disclosure, 3-step guide, handles typed errors, and transitions to scanning', async () => {
    let connectAttempt = 0;
    const h = harness(manifestDir, async ({ url, method, body }) => {
      if (url === '/app/sources/api/email' && method === 'GET') {
        return { status: 200, body: { source: 'email', state: 'ready_to_set_up', phase: 'not_connected', provider: 'gmail', connected: false, syncing: false } };
      }
      if (url === '/app/sources/api/email/connect' && method === 'POST') {
        connectAttempt += 1;
        if (connectAttempt === 1) {
          return { status: 400, body: { code: 'auth_failed', error: 'bad pw' } };
        }
        if (connectAttempt === 2) {
          return { status: 400, body: { code: 'all_mail_hidden', error: 'hidden' } };
        }
        assert.strictEqual(body.provider, 'gmail');
        assert.strictEqual(body.email, 'maya.chen@gmail.com');
        return {
          status: 200,
          body: {
            success: true,
            status: {
              source: 'email', state: 'setting_up', phase: 'scanning', provider: 'gmail', account: 'maya.chen@gmail.com',
              connected: true, syncing: true,
              scan: { complete: false, paused: false, checked: 500, total: 2000, sent_found: 42, eligible_sent: 40, earliest_month: 'march 2020', bodies_read: 0 },
              sync: { active: false, done: 0, total: 0 },
              accounting: { sent_total: 42, in_journal: 0, removed_by_owner: 0, outside_choice: 40, left_out: { total: 2, calendar_responses: 2, automatic_replies: 0, drafts: 0, delivery_reports: 0 } },
              runs: [],
            },
          },
        };
      }
      throw new Error('unexpected ' + method + ' ' + url);
    });
    await settle();

    // Check Trust Claim Disclosure, link to Google app passwords, help fold, show/hide toggle
    assert.ok(h.root.textContent.includes(journalContext({}).JournalI18n.render('journal.window.sources.email.connect.trust.surface')));
    assert.ok(h.root.textContent.includes('how this works and how to revoke it'), 'trust disclosure fold');
    assert.ok(h.root.textContent.includes("don't see app passwords in Google?"), 'help fold');
    const googleLink = h.root.querySelectorAll('a').find((a) => a.getAttribute('href') === 'https://myaccount.google.com/apppasswords');
    assert.ok(googleLink !== null, 'direct Google app passwords link');
    const step = h.root.querySelector('.ss-guide-steps').children[0];
    assert.strictEqual(step.textContent, journalContext({}).JournalI18n.render('journal.window.sources.email.connect.guide.step1.sentence',
      [['link_start', ''], ['link_end', '']]), 'the first step is one sentence with its link inside');
    assert.ok(step.querySelectorAll('a').length === 1 && googleLink.textContent.length < step.textContent.length);

    // Toggle password visibility
    const pwToggle = h.root.querySelector('[data-pw-toggle="email-app-password"]');
    assert.strictEqual(h.root.querySelector('#email-app-password').getAttribute('type'), 'password');
    pwToggle.click();
    assert.strictEqual(h.root.querySelector('#email-app-password').getAttribute('type'), 'text');

    // Fill inputs & trigger auth_failed error (keeps focus on password input)
    h.root.querySelector('#email-address').input('maya.chen@gmail.com');
    h.root.querySelector('#email-app-password').input('wrong pass');
    h.root.querySelector('[data-email-action="connect"]').click();
    await settle();
    assert.ok(h.root.textContent.includes("Gmail didn't accept this email and app password"), 'auth_failed inline error');
    assert.ok(h.doc.activeElement === h.root.querySelector('#email-app-password'), 'focuses password input on auth error');

    // Second attempt: all_mail_hidden error
    h.root.querySelector('[data-email-action="connect"]').click();
    await settle();
    assert.ok(h.root.textContent.includes("couldn't read All Mail over IMAP"), 'all_mail_hidden error');

    // Third attempt: succeeds and enters scanning state (with bodies_read = 0)
    h.root.querySelector('#email-app-password').input('abcd efgh ijkl mnop');
    h.root.querySelector('[data-email-action="connect"]').click();
    await settle();
    assert.ok(h.root.textContent.includes('scanning your mailbox headers'), 'scanning heading');
    assert.ok(h.root.textContent.includes('500 of 2,000 messages checked'), 'scan progress');
    assert.ok(h.root.textContent.includes('message bodies read'), '0 bodies read stat');
    assert.ok(h.root.textContent.includes('shown march 2020'));
    assert.strictEqual(h.timers.size, 1, 'poll timer active while scanning');
    h.handle.dispose();
  });

  await test('choice-before-sync previews ranges/types, validates non-empty types, shows 3-unit estimate without money, and confirms into fetching', async () => {
    const h = harness(manifestDir, async ({ url, method, body }) => {
      if (url === '/app/sources/api/email' && method === 'GET') {
        return {
          status: 200,
          body: {
            source: 'email', state: 'setting_up', phase: 'awaiting_choice', provider: 'gmail', account: 'maya.chen@gmail.com',
            connected: true, syncing: false,
            scan: { complete: true, paused: false, checked: 10000, total: 10000, sent_found: 16443, eligible_sent: 16410, earliest_month: 'march 2011', bodies_read: 0, folder_cap_warning: 10000 },
            sync: { active: false, done: 0, total: 0 },
            accounting: { sent_total: 16443, in_journal: 0, removed_by_owner: 0, outside_choice: 16410, left_out: { total: 33, calendar_responses: 24, automatic_replies: 5, drafts: 3, delivery_reports: 1 } },
            runs: [],
          },
        };
      }
      if (url.startsWith('/app/sources/api/email/choice-preview') && method === 'GET') {
        const is1y = url.includes('range=1y');
        const isNone = url.includes('range=none');
        const emptyTypes = url.endsWith('types=');
        return {
          status: 200,
          body: {
            range: isNone ? 'none' : (is1y ? '1y' : '30d'),
            types: emptyTypes ? [] : ['replies', 'new_messages', 'forwards'],
            ranges: { '30d': 184, '6m': 912, '1y': 1740, all: 16410, none: 0 },
            range_deltas: { '30d': 184, '6m': 912, '1y': 1740, all: 16410, none: 0 },
            types_in_selected_range: { replies: 1042, new_messages: 386, forwards: 312 },
            selected_messages: emptyTypes || isNone ? 0 : (is1y ? 1740 : 184),
            delta_messages: emptyTypes || isNone ? 0 : (is1y ? 1740 : 184),
            estimate: emptyTypes || isNone ? { segments: 0, days: 0, thoughts: 0 } : (is1y ? { segments: 1510, days: 318, thoughts: 1660 } : { segments: 160, days: 24, thoughts: 176 }),
            delta_estimate: emptyTypes || isNone ? { segments: 0, days: 0, thoughts: 0 } : (is1y ? { segments: 1510, days: 318, thoughts: 1660 } : { segments: 160, days: 24, thoughts: 176 }),
            left_out: { total: 33, calendar_responses: 24, automatic_replies: 5, drafts: 3, delivery_reports: 1 },
            folder_cap_warning: 10000,
            earliest_month: 'march 2011',
          },
        };
      }
      if (url === '/app/sources/api/email/choice' && method === 'POST') {
        assert.strictEqual(body.range, '1y');
        assert.deepStrictEqual(body.types, ['replies', 'new_messages', 'forwards']);
        return {
          status: 200,
          body: {
            success: true,
            status: {
              source: 'email', state: 'on', phase: 'fetching', provider: 'gmail', account: 'maya.chen@gmail.com',
              connected: true, syncing: true,
              scan: { complete: true, paused: false, checked: 10000, total: 10000, sent_found: 16443, eligible_sent: 16410, earliest_month: 'march 2011', bodies_read: 0 },
              choice: { range: '1y', types: ['replies', 'new_messages', 'forwards'], covered_ranges: ['30d', '6m', '1y'], updated_at: iso(NOW) },
              sync: { active: true, done: 612, total: 1740 },
              accounting: { sent_total: 16443, in_journal: 612, removed_by_owner: 0, outside_choice: 15798, left_out: { total: 33, calendar_responses: 24, automatic_replies: 5, drafts: 3, delivery_reports: 1 } },
              runs: [],
            },
          },
        };
      }
      throw new Error('unexpected ' + method + ' ' + url);
    });
    await settle();

    assert.ok(h.root.textContent.includes('choose what comes in'));
    assert.ok(h.root.textContent.includes('IMAP folder limit'), 'folder cap advisory shown');
    assert.ok(h.root.querySelector('[data-range="all"]').textContent.includes('shown march 2011'), "the oldest month is in the reader's language");
    assert.ok(h.root.textContent.includes('33 left out automatically'), 'left out fold');
    assert.ok(h.root.textContent.includes('~160 segments'), '30d estimate');
    assert.strictEqual(h.root.textContent.includes('$'), false, 'never mentions money');
    assert.strictEqual(h.root.querySelector('[data-email-action="confirm-choice"]').textContent, 'bring in 184 messages');

    // Select `none` -> zero state + `start from today`
    h.root.querySelector('[data-range="none"]').querySelector('input').change();
    await settle();
    assert.ok(h.root.textContent.includes('0 older segments · 0 past days · 0 thoughts to catch up'));
    assert.strictEqual(h.root.querySelector('[data-email-action="confirm-choice"]').textContent, 'start from today');

    // Untick all 3 types -> inline validation + disabled confirm
    ['replies', 'new_messages', 'forwards'].forEach((mt) => {
      h.root.querySelector(`[data-type="${mt}"]`).querySelector('input').change();
    });
    await settle();
    assert.ok(h.root.textContent.includes('choose at least one type of message.'));
    assert.strictEqual(h.root.querySelector('[data-email-action="confirm-choice"]').disabled, true);

    // Re-tick all 3 types + choose 1y -> confirms into fetching
    ['replies', 'new_messages', 'forwards'].forEach((mt) => {
      h.root.querySelector(`[data-type="${mt}"]`).querySelector('input').change();
    });
    h.root.querySelector('[data-range="1y"]').querySelector('input').change();
    await settle();
    assert.ok(h.root.textContent.includes('~1,510 segments'));
    assert.strictEqual(h.root.querySelector('[data-email-action="confirm-choice"]').textContent, 'bring in 1,740 messages');

    h.root.querySelector('[data-email-action="confirm-choice"]').click();
    await settle();
    assert.ok(h.root.textContent.includes('bringing in your chosen messages'));
    assert.ok(h.root.textContent.includes('612 of 1,740 messages in your journal'));
    const statusLink = h.root.querySelectorAll('a').find((a) => a.getAttribute('href') === '/app/health/');
    assert.ok(statusLink !== null, 'reuses /app/health/ status link');
    assert.strictEqual(h.root.textContent.includes('pause'), true, 'link mentions follow and pause on status');
    assert.strictEqual(h.root.querySelectorAll('button').length, 0, 'no second pause button on fetching screen');
    h.handle.dispose();
  });

  await test('steady state renders AC 5 facts, widen delta + untick note, per-run Trash modal + recover receipt, and disconnect modal', async () => {
    let removedByOwner = 0;
    let runs = [{ id: 'run_261125_01', synced_at: iso(NOW - 3 * 60 * MIN), range_label: '1y', messages: 1740, live_messages: 1740, live_segments: 1510 }];
    let inJournal = 1740;
    const h = harness(manifestDir, async ({ url, method, body }) => {
      if (url === '/app/sources/api/email' && method === 'GET') {
        return {
          status: 200,
          body: {
            source: 'email', state: 'on', phase: 'steady', provider: 'gmail', account: 'maya.chen@gmail.com',
            connected: true, syncing: false,
            scan: { complete: true, paused: false, checked: 287063, total: 287063, sent_found: 16443, eligible_sent: 16410, earliest_month: 'march 2011', bodies_read: 0 },
            choice: { range: '1y', types: ['replies', 'new_messages', 'forwards'], covered_ranges: ['30d', '6m', '1y'], updated_at: iso(NOW - 60 * MIN) },
            sync: { active: false, done: 1740, total: 1740, last_added_at: iso(NOW - 14 * MIN), last_checked_at: iso(NOW - 6 * MIN) },
            accounting: { sent_total: 16443, in_journal: inJournal, removed_by_owner: removedByOwner, outside_choice: 14670, left_out: { total: 33, calendar_responses: 24, automatic_replies: 5, drafts: 3, delivery_reports: 1 } },
            runs,
          },
        };
      }
      if (url.startsWith('/app/sources/api/email/choice-preview') && method === 'GET') {
        const isAll = url.includes('range=all');
        return {
          status: 200,
          body: {
            range: isAll ? 'all' : '1y',
            types: ['replies', 'new_messages', 'forwards'],
            ranges: { '30d': 184, '6m': 912, '1y': 1740, all: 16410, none: 0 },
            range_deltas: { '30d': 0, '6m': 0, '1y': 0, all: 14670, none: 0 },
            types_in_selected_range: { replies: 10000, new_messages: 4000, forwards: 2410 },
            selected_messages: isAll ? 16410 : 1740,
            delta_messages: isAll ? 14670 : 0,
            estimate: { segments: 14202, days: 4172, thoughts: 15600 },
            delta_estimate: isAll ? { segments: 12692, days: 3854, thoughts: 13940 } : { segments: 0, days: 0, thoughts: 0 },
            left_out: { total: 33, calendar_responses: 24, automatic_replies: 5, drafts: 3, delivery_reports: 1 },
            covered_ranges: ['30d', '6m', '1y'],
            earliest_month: 'march 2011',
          },
        };
      }
      if (url === '/app/sources/api/email/runs/run_261125_01/delete' && method === 'GET') {
        return { status: 200, body: { id: 'run_261125_01', synced_at: iso(NOW - 3 * 60 * MIN), range_label: '1y', messages: 1740, segments: 1510, erase_after_days: 7 } };
      }
      if (url === '/app/sources/api/email/runs/run_261125_01' && method === 'DELETE') {
        assert.deepStrictEqual(body, { erase: false, backups: false });
        inJournal = 0;
        removedByOwner = 1740;
        runs = [];
        return { status: 200, body: { success: true, id: 'run_261125_01', moved_messages: 1740, moved_segments: 1510, trash_ids: ['tr_1', 'tr_2'] } };
      }
      if (url === '/app/settings/api/trash/recover' && method === 'POST') {
        assert.deepStrictEqual(body, { ids: ['tr_1', 'tr_2'] });
        inJournal = 1740;
        removedByOwner = 0;
        return { status: 200, body: { done: ['tr_1', 'tr_2'], failed: [] } };
      }
      if (url === '/app/sources/api/email' && method === 'DELETE') {
        return {
          status: 200,
          body: {
            success: true,
            status: {
              source: 'email', state: 'off', phase: 'disconnected', provider: 'gmail', account: 'maya.chen@gmail.com',
              connected: false, syncing: false,
              scan: { complete: true, paused: false, checked: 287063, total: 287063, sent_found: 16443, eligible_sent: 16410, earliest_month: 'march 2011', bodies_read: 0 },
              sync: { active: false, done: 0, total: 0 },
              accounting: { sent_total: 16443, in_journal: 1740, removed_by_owner: 0, outside_choice: 14670, left_out: { total: 33, calendar_responses: 24, automatic_replies: 5, drafts: 3, delivery_reports: 1 } },
              runs: [],
            },
          },
        };
      }
      throw new Error('unexpected ' + method + ' ' + url);
    });
    await settle();

    // Steady facts block: deleted by you hidden when 0
    assert.ok(h.root.querySelector('[data-fact="deleted"]') === null, 'deleted by you hidden at 0');
    assert.ok(h.root.textContent.includes('16,443'), 'sent total');
    assert.ok(h.root.textContent.includes('shown march 2011'));
    assert.ok(h.root.textContent.includes('1,740'), 'in journal');
    assert.ok(h.root.textContent.includes('14,670'), 'outside choice');
    assert.ok(h.root.textContent.includes(journalContext({}).JournalI18n.render('journal.window.sources.email.steady.boundary3')));

    // Open widen mode -> covered ranges + delta + untick note
    h.root.querySelector('[data-email-action="open-widen"]').click();
    await settle();
    assert.ok(h.root.querySelector('[data-range="1y"]').textContent.includes('already brought in'));
    assert.ok(h.root.querySelector('[data-range="all"]').textContent.includes('+14,670 more messages'));
    assert.strictEqual(h.root.querySelector('[data-email-action="confirm-choice"]').textContent, 'save choice');

    h.root.querySelector('[data-range="all"]').querySelector('input').change();
    await settle();
    assert.ok(h.root.textContent.includes('~12,692 new segments'));
    assert.strictEqual(h.root.querySelector('[data-email-action="confirm-choice"]').textContent, 'bring in 14,670 more messages');

    h.root.querySelector('[data-type="forwards"]').querySelector('input').change();
    await settle();
    assert.ok(h.root.querySelector('[data-untick-note]') !== null, 'untick future-only note shown');

    // Cancel back to steady
    h.root.querySelector('[data-email-action="cancel-widen"]').click();
    await settle();

    // Past syncs -> move to trash modal -> inline receipt + deleted by you > 0 -> recover
    h.root.querySelector('[data-trash-run="run_261125_01"]').click();
    await settle();
    assert.ok(h.root.textContent.includes("move this sync's messages to trash?"));
    h.root.querySelector('[data-modal-confirm]').click();
    await settle();
    assert.ok(h.root.textContent.includes('moved 1,740 messages to trash.'));
    assert.ok(h.root.querySelector('[data-fact="deleted"]') !== null, 'deleted by you shown when > 0');

    h.root.querySelector('[data-email-action="recover-run"]').click();
    await settle();
    assert.ok(h.root.textContent.includes('recovered messages from trash.'));

    // Disconnect modal -> disconnected state -> reconnect prefills account
    h.root.querySelector('[data-email-action="disconnect"]').click();
    assert.ok(h.root.textContent.includes('disconnect Gmail?'));
    assert.ok(!h.root.textContent.includes(journalContext({}).JournalI18n.render('journal.window.sources.email.gmail.signout.warning')));
    // The owner learns before confirming that reconnecting scans the mailbox again.
    assert.ok(h.root.textContent.includes(journalContext({}).JournalI18n.render('journal.window.sources.email.disconnect.modal.body')));
    h.root.querySelector('[data-modal-confirm]').click();
    await settle();
    assert.ok(h.root.textContent.includes('Gmail is disconnected. 1,740 messages already in your journal stay.'));
    assert.ok(h.root.querySelector('[data-email-rescan-note]') !== null, 'disconnected screen says a reconnect scans again');
    h.root.querySelector('[data-email-action="reconnect"]').click();
    assert.strictEqual(h.root.querySelector('#email-address').value, 'maya.chen@gmail.com');
    h.handle.dispose();
  });

  await test('a replacement password stays with its connection across status updates', async () => {
    const snap = { source: 'email', state: 'needs_attention', phase: 'needs_attention', provider: 'imap',
      account: 'maya@example.test', host: 'mail.example.test', connection: 'before',
      attention_reason: 'password_rejected', connected: true, syncing: false };
    const h = harness(manifestDir, async () => ({ status: 200, body: { ...snap } }));
    await settle();
    const field = () => h.root.querySelector('#email-new-password');
    field().input('draft for the old mailbox');
    async function refresh() {
      const before = h.requests.length;
      await h.shell.show(false);
      h.doc.visibilityState = 'visible';
      h.doc.fire({ type: 'visibilitychange' });
      await settle();
      assert.strictEqual(h.requests.length, before + 1);
    }
    await refresh();
    assert.strictEqual(field().value, 'draft for the old mailbox');
    snap.connection = 'after';
    await refresh();
    assert.strictEqual(field().value, '', 'a reconnect drops the earlier password');
    field().input('another draft');
    snap.host = 'other.example.test';
    await refresh();
    assert.strictEqual(field().value, '', 'a different server starts with an empty field');
    h.handle.dispose();
  });

  await test('needs_attention splits password_rejected (inline password form, no check now) from all_mail_hidden (try again, no password prompt)', async () => {
    // 1. password_rejected
    const pw = harness(manifestDir, async ({ url, method, body }) => {
      if (url === '/app/sources/api/email' && method === 'GET') {
        return {
          status: 200,
          body: { source: 'email', state: 'needs_attention', phase: 'needs_attention', provider: 'gmail', account: 'maya.chen@gmail.com', connection: 'here', attention_reason: 'password_rejected', connected: true, syncing: false },
        };
      }
      if (url === '/app/sources/api/email/password' && method === 'PUT') {
        assert.strictEqual(body.app_password, 'newp assw ord1 2345');
        assert.strictEqual(body.connection, 'here');
        return {
          status: 200,
          body: {
            success: true,
            status: { source: 'email', state: 'on', phase: 'steady', provider: 'gmail', account: 'maya.chen@gmail.com', connected: true, syncing: false, scan: { complete: true }, sync: { active: false }, accounting: { sent_total: 10, in_journal: 10, removed_by_owner: 0, outside_choice: 0, left_out: { total: 0 } }, runs: [] },
          },
        };
      }
      throw new Error('unexpected ' + method + ' ' + url);
    });
    await settle();
    assert.ok(pw.root.textContent.includes('changing your Google password revokes app passwords automatically'));
    assert.ok(pw.root.querySelector('[data-email-action="check-now"]') === null, 'check now hidden on password_rejected');
    assert.ok(pw.root.querySelector('#email-new-password') !== null, 'password field auto-opened');
    pw.root.querySelector('#email-new-password').input('newp assw ord1 2345');
    pw.root.querySelector('[data-email-action="save-password"]').click();
    await settle();
    assert.ok(pw.root.textContent.includes('new app password saved.'));
    pw.handle.dispose();

    // 2. all_mail_hidden
    let retried = false;
    const imap = harness(manifestDir, async ({ url, method }) => {
      if (url === '/app/sources/api/email' && method === 'GET') {
        return {
          status: 200,
          body: { source: 'email', state: 'needs_attention', phase: 'needs_attention', provider: 'gmail', account: 'maya.chen@gmail.com', attention_reason: 'all_mail_hidden', connected: true, syncing: false },
        };
      }
      if (url === '/app/sources/api/email/sync' && method === 'POST') {
        retried = true;
        return {
          status: 200,
          body: {
            success: true,
            status: { source: 'email', state: 'on', phase: 'steady', provider: 'gmail', account: 'maya.chen@gmail.com', connected: true, syncing: false, scan: { complete: true }, sync: { active: false }, accounting: { sent_total: 10, in_journal: 10, removed_by_owner: 0, outside_choice: 0, left_out: { total: 0 } }, runs: [] },
          },
        };
      }
      throw new Error('unexpected ' + method + ' ' + url);
    });
    await settle();
    assert.ok(imap.root.textContent.includes("couldn't read All Mail over IMAP"));
    assert.ok(imap.root.querySelector('#email-new-password') === null, 'no password prompt for IMAP block');
    imap.root.querySelector('[data-email-action="retry-sync"]').click();
    await settle();
    assert.strictEqual(retried, true, 'try again triggers sync');
    imap.handle.dispose();
  });

  // ---- attached files: selection, migration, retention, widening with zero new messages ----

  const copy = journalContext({}).JournalI18n;
  const k = (key, args) => copy.render(key, args || []);
  const FILES = {
    sent: { files: 12, encoded_bytes: 9400000, unsupported: 2, too_large: 1, uncertain: 1, images: 5, pdfs: 3, already_synced: 0 },
    answered: { files: 7, encoded_bytes: 5100000, unsupported: 1, too_large: 0, uncertain: 0, images: 4, pdfs: 2, already_synced: 0 },
    automatic_limit: 8388608,
    hard_limit: 33554432,
  };
  const SYNCED_FILES = {
    sent: Object.assign({}, FILES.sent, { already_synced: 12 }),
    answered: Object.assign({}, FILES.answered, { already_synced: 7 }),
    automatic_limit: FILES.automatic_limit,
    hard_limit: FILES.hard_limit,
  };
  const SCAN = { complete: true, paused: false, checked: 10000, total: 10000, sent_found: 200, eligible_sent: 184, earliest_month: 'march 2011', bodies_read: 0 };
  const ACC = { sent_total: 200, in_journal: 0, removed_by_owner: 0, outside_choice: 184, left_out: { total: 0 } };
  function choicePreview(files, deltaMessages) {
    return {
      range: '30d', types: ['replies', 'new_messages', 'forwards'],
      ranges: { '30d': 184, '6m': 184, '1y': 184, all: 184, none: 0 },
      range_deltas: { '30d': deltaMessages, '6m': deltaMessages, '1y': deltaMessages, all: deltaMessages, none: 0 },
      types_in_selected_range: { replies: 100, new_messages: 50, forwards: 34 },
      selected_messages: 184, delta_messages: deltaMessages,
      estimate: { segments: 160, days: 24, thoughts: 176 },
      delta_estimate: deltaMessages ? { segments: 160, days: 24, thoughts: 176 } : { segments: 0, days: 0, thoughts: 0 },
      left_out: { total: 0 }, earliest_month: 'march 2011', covered_ranges: ['30d'],
      files,
    };
  }
  const filesRow = (h, scope) => h.root.querySelector(`[data-files="${scope}"]`);
  const filesChecked = (h) => ['names', 'sent', 'both'].filter((scope) => filesRow(h, scope).querySelector('input').checked);
  const confirmText = (h) => h.root.querySelector('[data-email-action="confirm-choice"]').textContent;

  await test('new choice preselects files on sent mail, keeps originals off, scopes counts by side, and saves both fields', async () => {
    let posted = null;
    const h = harness(manifestDir, async ({ url, method, body }) => {
      if (url === '/app/sources/api/email' && method === 'GET') {
        return { status: 200, body: { source: 'email', state: 'setting_up', phase: 'awaiting_choice', provider: 'gmail', account: 'maya.chen@gmail.com', connected: true, syncing: false, scan: SCAN, sync: { active: false, done: 0, total: 0 }, accounting: ACC, runs: [] } };
      }
      if (url.startsWith('/app/sources/api/email/choice-preview') && method === 'GET') {
        return { status: 200, body: choicePreview(FILES, 184) };
      }
      if (url === '/app/sources/api/email/choice' && method === 'POST') {
        posted = body;
        return { status: 200, body: { success: true, status: { source: 'email', state: 'on', phase: 'fetching', provider: 'gmail', account: 'maya.chen@gmail.com', connected: true, syncing: true, scan: SCAN, choice: { range: '30d', types: body.types, attachments: body.attachments, keep_originals: body.keep_originals, covered_ranges: ['30d'], updated_at: iso(NOW) }, sync: { active: true, done: 0, total: 184 }, accounting: ACC, runs: [] } } };
      }
      throw new Error('unexpected ' + method + ' ' + url);
    });
    await settle();

    assert.deepStrictEqual(filesChecked(h), ['sent'], 'files on sent mail preselected on a new choice');
    assert.strictEqual(h.root.querySelector('[data-keep-originals]').querySelector('input').checked, false, 'originals off initially');
    assert.ok(filesRow(h, 'sent').textContent.includes(k('journal.window.sources.email.files.option.count', [['quantity', 12], ['count', '12']])), 'sent count is the sent side only');
    assert.ok(filesRow(h, 'both').textContent.includes(k('journal.window.sources.email.files.option.count', [['quantity', 19], ['count', '19']])), 'both sides adds the answered side');
    assert.ok(filesRow(h, 'names').querySelector('.ss-choice-row-r') === null, 'names only carries no file count');
    const band = h.root.querySelector('[data-files-estimate]');
    assert.ok(band !== null, 'file work shown in its own band');
    assert.ok(band.textContent.includes(k('journal.window.sources.email.files.estimate.files', [['quantity', 8], ['count', '8']])), 'readable files for the sent side');
    assert.strictEqual(band.querySelectorAll('.ss-est-unit').length, 1, 'file estimate carries single file-count unit');
    assert.ok(h.root.querySelector('[data-files-breakdown]') !== null, 'candidate breakdown fold');

    filesRow(h, 'both').querySelector('input').change();
    await settle();
    assert.ok(h.root.querySelector('[data-files-estimate]').textContent.includes(k('journal.window.sources.email.files.estimate.files', [['quantity', 14], ['count', '14']])), 'both sides adds answered files');
    assert.strictEqual(h.root.querySelector('[data-files-estimate]').querySelectorAll('.ss-est-unit').length, 1, 'single file-count unit only');

    filesRow(h, 'names').querySelector('input').change();
    await settle();
    assert.ok(h.root.querySelector('[data-files-estimate]') === null, 'names only adds no file work');
    assert.ok(h.root.querySelector('[data-keep-originals]') === null, 'no originals choice with names only');

    filesRow(h, 'sent').querySelector('input').change();
    await settle();
    h.root.querySelector('[data-keep-originals]').querySelector('input').change();
    await settle();
    assert.strictEqual(confirmText(h), k('journal.window.sources.email.choose.confirm', [['quantity', 184], ['count', '184']]), 'message confirm unchanged by the file choice');
    h.root.querySelector('[data-email-action="confirm-choice"]').click();
    await settle();
    assert.deepStrictEqual(posted, { range: '30d', types: ['replies', 'new_messages', 'forwards'], attachments: 'sent', keep_originals: true });
    h.handle.dispose();
  });

  async function widenCase(savedChoice, filesPreview, deltaMessages, onPost) {
    const h = harness(manifestDir, async ({ url, method, body }) => {
      if (url === '/app/sources/api/email' && method === 'GET') {
        return { status: 200, body: { source: 'email', state: 'on', phase: 'steady', provider: 'gmail', account: 'maya.chen@gmail.com', connected: true, syncing: false, scan: SCAN, choice: savedChoice, sync: { active: false, done: 184, total: 184, last_added_at: iso(NOW - 14 * MIN) }, accounting: Object.assign({}, ACC, { in_journal: 184, outside_choice: 0 }), runs: [] } };
      }
      if (url.startsWith('/app/sources/api/email/choice-preview') && method === 'GET') {
        return { status: 200, body: choicePreview(filesPreview, deltaMessages) };
      }
      if (url === '/app/sources/api/email/choice' && method === 'POST') {
        onPost(body);
        return { status: 200, body: { success: true, status: { source: 'email', state: 'on', phase: 'steady', provider: 'gmail', account: 'maya.chen@gmail.com', connected: true, syncing: true, scan: SCAN, choice: Object.assign({}, savedChoice, { attachments: body.attachments, keep_originals: body.keep_originals }), sync: { active: true, done: 184, total: 184 }, accounting: ACC, runs: [] } } };
      }
      throw new Error('unexpected ' + method + ' ' + url);
    });
    await settle();
    h.root.querySelector('[data-email-action="open-widen"]').click();
    await settle();
    return h;
  }

  await test('an existing choice saved before files existed restores names only, and widening files with zero new messages still brings them in', async () => {
    let posted = null;
    const legacy = { range: '30d', types: ['replies', 'new_messages', 'forwards'], covered_ranges: ['30d'], updated_at: iso(NOW - 60 * MIN) };
    const h = await widenCase(legacy, SYNCED_FILES, 0, (body) => { posted = body; });

    assert.deepStrictEqual(filesChecked(h), ['names'], 'a choice with no file field restores names only');
    assert.ok(h.root.querySelector('[data-files-estimate]') === null, 'no file work until the owner widens files');
    assert.strictEqual(confirmText(h), k('journal.window.sources.selective.action.save.choice'));

    filesRow(h, 'sent').querySelector('input').change();
    await settle();
    const band = h.root.querySelector('[data-files-estimate]');
    assert.ok(band !== null, 'file work shown although no messages are newly selected');
    assert.ok(band.textContent.includes(k('journal.window.sources.email.files.estimate.files', [['quantity', 8], ['count', '8']])), 'every readable sent file on already-synced mail is new work');
    assert.ok(h.root.querySelector('[data-files-breakdown]').textContent.includes(k('journal.window.sources.email.files.already.synced')), 'files on mail already in the journal are told apart');
    assert.strictEqual(confirmText(h), k('journal.window.sources.email.files.confirm'), 'confirm brings in files when no messages are added');
    assert.strictEqual(h.root.querySelector('[data-email-action="confirm-choice"]').disabled, false);

    h.root.querySelector('[data-email-action="confirm-choice"]').click();
    await settle();
    assert.deepStrictEqual(posted, { range: '30d', types: ['replies', 'new_messages', 'forwards'], attachments: 'sent', keep_originals: false });
    h.handle.dispose();
  });

  await test('widening restores the saved file choice and originals, counts only new files on covered sides, and notes a narrowing', async () => {
    let posted = null;
    const saved = { range: '30d', types: ['replies', 'new_messages', 'forwards'], attachments: 'sent', keep_originals: true, covered_ranges: ['30d'], updated_at: iso(NOW - 60 * MIN) };
    const h = await widenCase(saved, SYNCED_FILES, 0, (body) => { posted = body; });

    assert.deepStrictEqual(filesChecked(h), ['sent'], 'saved file choice restored');
    assert.strictEqual(h.root.querySelector('[data-keep-originals]').querySelector('input').checked, true, 'saved originals choice restored');
    assert.ok(h.root.querySelector('[data-files-estimate]').textContent.includes(k('journal.window.sources.email.files.estimate.zero')), 'sent files on synced mail are not counted again');
    assert.strictEqual(confirmText(h), k('journal.window.sources.selective.action.save.choice'));

    filesRow(h, 'both').querySelector('input').change();
    await settle();
    assert.strictEqual(confirmText(h), k('journal.window.sources.email.files.confirm'), 'the answered side is new work');
    assert.ok(h.root.querySelector('[data-files-estimate]').textContent.includes(k('journal.window.sources.email.files.estimate.files', [['quantity', 6], ['count', '6']])), 'only the answered side counts');

    filesRow(h, 'names').querySelector('input').change();
    await settle();
    assert.ok(h.root.querySelector('[data-files-note="narrow"]') !== null, 'narrowing says files already in the journal stay');
    h.root.querySelector('[data-email-action="confirm-choice"]').click();
    await settle();
    assert.deepStrictEqual(posted, { range: '30d', types: ['replies', 'new_messages', 'forwards'], attachments: 'names', keep_originals: true }, 'originals choice retained through names only');
    h.handle.dispose();
  });

  await test('remaining counts from the preview drive the file estimate without PDF deferral or thought totals', async () => {
    const remaining = {
      sent: Object.assign({}, SYNCED_FILES.sent, { remaining_files: 3, remaining_images: 2 }),
      answered: Object.assign({}, SYNCED_FILES.answered, { remaining_files: 4, remaining_images: 4 }),
      automatic_limit: FILES.automatic_limit,
      hard_limit: FILES.hard_limit,
    };
    const saved = { range: '30d', types: ['replies', 'new_messages', 'forwards'], attachments: 'sent', keep_originals: false, covered_ranges: ['30d'], updated_at: iso(NOW - 60 * MIN) };
    const h = await widenCase(saved, remaining, 0, () => {});
    let band = h.root.querySelector('[data-files-estimate]');
    assert.ok(band.textContent.includes(k('journal.window.sources.email.files.estimate.files', [['quantity', 3], ['count', '3']])), 'remaining sent files, not a proration');
    assert.ok(!band.textContent.includes('journal.window.sources.email.files.estimate.thoughts'), 'no attachment thought estimate');
    assert.strictEqual(confirmText(h), k('journal.window.sources.email.files.confirm'));
    assert.ok(!h.root.querySelector('[data-files-breakdown]').textContent.includes('journal.window.sources.email.files.pdfs.deferred'), 'no PDF deferral line');

    filesRow(h, 'both').querySelector('input').change();
    await settle();
    band = h.root.querySelector('[data-files-estimate]');
    assert.ok(band.textContent.includes(k('journal.window.sources.email.files.estimate.files', [['quantity', 7], ['count', '7']])), 'both sides add their remaining files');
    h.handle.dispose();
  });

  await test('steady state shows the file choice and history progress without thought-accounting row', async () => {
    let progress = { exchanges_done: 120, exchanges_total: 400 };
    const choice = { range: '30d', types: ['replies', 'new_messages', 'forwards'], attachments: 'both', keep_originals: false, covered_ranges: ['30d'], updated_at: iso(NOW - 60 * MIN) };
    const mk = () => harness(manifestDir, async ({ url, method }) => {
      if (url === '/app/sources/api/email' && method === 'GET') {
        return { status: 200, body: { source: 'email', state: 'on', phase: 'steady', provider: 'gmail', account: 'maya.chen@gmail.com', connected: true, syncing: false, scan: SCAN, choice, file_progress: progress, sync: { active: false, done: 184, total: 184, last_added_at: iso(NOW - 14 * MIN) }, accounting: Object.assign({}, ACC, { in_journal: 184, outside_choice: 0 }), runs: [] } };
      }
      throw new Error('unexpected ' + method + ' ' + url);
    });
    let h = mk();
    await settle();
    const files = h.root.querySelector('[data-fact="files"]');
    assert.ok(files.textContent.includes(k('journal.window.sources.email.files.option.both')));
    assert.ok(files.textContent.includes(k('journal.window.sources.email.steady.fact.files.originals.not.kept')));
    assert.ok(h.root.querySelector('[data-fact="files_history"]').textContent.includes(k('journal.window.sources.email.steady.fact.files.history.value', [['done', '120'], ['total', '400']])));
    assert.ok(h.root.querySelector('[data-fact="files_thoughts"]') === null, 'no attachment thought-accounting row in steady state');
    h.handle.dispose();

    progress = { exchanges_done: 400, exchanges_total: 400 };
    h = mk();
    await settle();
    assert.ok(h.root.querySelector('[data-fact="files_thoughts"]') === null, 'no attachment thought-accounting row once done');
    h.handle.dispose();

    choice.attachments = 'names';
    h = mk();
    await settle();
    assert.ok(h.root.querySelector('[data-fact="files_history"]') === null, 'no file progress for names only');
    assert.ok(h.root.querySelector('[data-fact="files"]').querySelector('.ss-fact-sub') === null, 'no originals line for names only');
    h.handle.dispose();
  });

  await test('generic IMAP provider switcher, STARTTLS port default, loopback certificate fingerprint pin, steady/attention/disconnect copy, and reconnect prefill', async () => {
    const fp = 'ab'.repeat(32);
    const postedConnects = [];
    const h = harness(manifestDir, async ({ url, method, body }) => {
      if (url === '/app/sources/api/email' && method === 'GET') {
        return { status: 200, body: { source: 'email', state: 'ready_to_set_up', phase: 'not_connected', provider: 'gmail', connected: false, syncing: false } };
      }
      if (url === '/app/sources/api/email/connect' && method === 'POST') {
        postedConnects.push(body);
        if (postedConnects.length === 1) {
          return { status: 400, body: { code: 'tls_untrusted_cert', error: 'untrusted', fingerprint: fp, loopback: true } };
        }
        return {
          status: 200,
          body: {
            success: true,
            status: {
              source: 'email', state: 'on', phase: 'steady', provider: 'imap', account: 'maya@example.org',
              host: '127.0.0.1', port: 1143, tls_mode: 'starttls', username: 'jdoe', sent_folder_override: 'Sent', extra_owner_aliases: ['maya@work.org'],
              connected: true, syncing: false,
              scan: { complete: true, paused: false, checked: 40, total: 40, sent_found: 5, eligible_sent: 5, earliest_month: 'january 2026', bodies_read: 0 },
              choice: { range: '30d', types: ['replies', 'new_messages', 'forwards'], covered_ranges: ['30d'], updated_at: iso(NOW) },
              sync: { active: false, done: 5, total: 5, last_added_at: iso(NOW - 5 * MIN) },
              accounting: { sent_total: 5, in_journal: 5, removed_by_owner: 0, outside_choice: 0, left_out: { total: 0 } },
              runs: [],
            },
          },
        };
      }
      if (url === '/app/sources/api/email/password' && method === 'PUT') {
        assert.strictEqual(body.password, 'my-hyphenated-pass');
        return {
          status: 200,
          body: {
            success: true,
            status: {
              source: 'email', state: 'on', phase: 'steady', provider: 'imap', account: 'maya@example.org', host: '127.0.0.1', port: 1143, tls_mode: 'starttls',
              connected: true, syncing: false, scan: { complete: true }, sync: { active: false }, accounting: { sent_total: 5, in_journal: 5, removed_by_owner: 0, outside_choice: 0, left_out: { total: 0 } }, runs: [],
            },
          },
        };
      }
      if (url === '/app/sources/api/email' && method === 'DELETE') {
        return {
          status: 200,
          body: {
            success: true,
            status: {
              source: 'email', state: 'off', phase: 'disconnected', provider: 'imap', account: 'maya@example.org',
              host: '127.0.0.1', port: 1143, tls_mode: 'starttls', username: 'jdoe', sent_folder_override: 'Sent', extra_owner_aliases: ['maya@work.org'],
              connected: false, syncing: false, accounting: { in_journal: 5 }, runs: [],
            },
          },
        };
      }
      throw new Error('unexpected ' + method + ' ' + url);
    });
    await settle();

    // Switch provider to IMAP -> Google guide hidden, IMAP trust & server fields shown
    h.root.querySelector('[data-provider="imap"]').click();
    assert.strictEqual(h.root.querySelectorAll('a').some((a) => a.getAttribute('href') === 'https://myaccount.google.com/apppasswords'), false, 'no Google link in IMAP mode');
    assert.ok(h.root.textContent.includes('an IMAP password or app password usually gives full access'), 'IMAP trust disclosure shown');
    assert.strictEqual(h.root.querySelector('#email-imap-port').value, '993', 'implicit TLS default port');

    // Switch TLS mode to STARTTLS -> default port updates to 143 automatically
    const tlsSelect = h.root.querySelector('#email-imap-tls');
    tlsSelect.value = 'starttls';
    tlsSelect.change();
    assert.strictEqual(h.root.querySelector('#email-imap-port').value, '143', 'STARTTLS default port');

    // Fill IMAP fields including custom bridge port and optional server settings
    h.root.querySelector('#email-address').input('maya@example.org');
    h.root.querySelector('#email-app-password').input('ab-cd-ef');
    h.root.querySelector('#email-imap-host').input('127.0.0.1');
    h.root.querySelector('#email-imap-port').input('1143');
    h.root.querySelector('#email-imap-username').input('jdoe');
    h.root.querySelector('#email-imap-sent').input('Sent');
    h.root.querySelector('#email-imap-aliases').input('maya@work.org');
    h.root.querySelector('[data-email-action="connect"]').click();
    await settle();

    // Loopback untrusted cert surfaces exact SHA-256 fingerprint & trust button
    const fpEl = h.root.querySelector('[data-cert-fingerprint]');
    assert.ok(fpEl !== null, 'loopback fingerprint shown');
    assert.strictEqual(fpEl.getAttribute('data-cert-fingerprint'), fp);
    h.root.querySelector('[data-email-action="trust-cert"]').click();
    await settle();

    assert.strictEqual(postedConnects.length, 2);
    assert.strictEqual(postedConnects[1].provider, 'imap');
    assert.strictEqual(postedConnects[1].cert_sha256, fp);
    assert.strictEqual(postedConnects[1].username, 'jdoe');
    assert.strictEqual(postedConnects[1].password, 'ab-cd-ef');
    assert.strictEqual(postedConnects[1].port, 1143);
    assert.strictEqual(postedConnects[1].tls_mode, 'starttls');
    assert.deepStrictEqual(postedConnects[1].extra_owner_aliases, ['maya@work.org']);

    // Steady state uses server-neutral copy (never says Gmail)
    const imapCopy = journalContext({}).JournalI18n;
    assert.ok(h.root.textContent.includes('maya@example.org · 127.0.0.1'), 'host shown in subtitle');
    assert.ok(
      h.root.textContent.includes(imapCopy.render('journal.window.sources.email.imap.steady.boundary1')),
      'de-Gmailed boundary note',
    );
    assert.ok(h.root.textContent.includes(imapCopy.render('journal.window.sources.email.imap.steady.boundary.fold.body')));
    assert.strictEqual(h.root.textContent.includes('Gmail'), false, 'steady IMAP view never mentions Gmail');

    // Inline password rotation on IMAP uses { password } and omits Google link
    h.root.querySelector('[data-email-action="toggle-password"]').click();
    assert.strictEqual(h.root.querySelectorAll('a').some((a) => a.getAttribute('href') === 'https://myaccount.google.com/apppasswords'), false);
    h.root.querySelector('#email-new-password').input('my-hyphenated-pass');
    h.root.querySelector('[data-email-action="save-password"]').click();
    await settle();
    assert.ok(h.root.textContent.includes('new password saved.'));

    // Disconnect modal & disconnected screen are de-Gmailed; reconnect prefills IMAP settings
    h.root.querySelector('[data-email-action="disconnect"]').click();
    assert.ok(h.root.textContent.includes('disconnect email?'));
    h.root.querySelector('[data-modal-confirm]').click();
    await settle();
    assert.ok(h.root.textContent.includes('email is disconnected. 5 messages already in your journal stay.'));
    h.root.querySelector('[data-email-action="reconnect"]').click();
    assert.strictEqual(h.root.querySelector('#email-imap-host').value, '127.0.0.1');
    assert.strictEqual(h.root.querySelector('#email-imap-port').value, '1143');
    assert.strictEqual(h.root.querySelector('#email-imap-username').value, 'jdoe');
    h.handle.dispose();
  });

  await test('generic IMAP needs_attention handles auth_app_password_required, auth_oauth_required, and tls_untrusted_cert cleanly', async () => {
    const appPw = harness(manifestDir, async ({ url, method }) => {
      if (url === '/app/sources/api/email' && method === 'GET') {
        return { status: 200, body: { source: 'email', state: 'needs_attention', phase: 'needs_attention', provider: 'imap', account: 'maya@icloud.com', host: 'imap.mail.me.com', attention_reason: 'auth_app_password_required', connected: true, syncing: false } };
      }
      throw new Error('unexpected ' + method + ' ' + url);
    });
    await settle();
    assert.ok(appPw.root.textContent.includes('requires an app-specific password for IMAP'));
    assert.ok(appPw.root.querySelector('#email-new-password') !== null, 'password field shown for app_password_required');
    assert.strictEqual(appPw.root.querySelectorAll('a').some((a) => a.getAttribute('href') === 'https://myaccount.google.com/apppasswords'), false, 'no Google link on IMAP');
    appPw.handle.dispose();

    const certChanged = harness(manifestDir, async ({ url, method }) => {
      if (url === '/app/sources/api/email' && method === 'GET') {
        return { status: 200, body: { source: 'email', state: 'needs_attention', phase: 'needs_attention', provider: 'imap', account: 'maya@example.org', host: '127.0.0.1', attention_reason: 'tls_untrusted_cert', connected: true, syncing: false } };
      }
      throw new Error('unexpected ' + method + ' ' + url);
    });
    await settle();
    assert.ok(certChanged.root.textContent.includes('presented a different certificate than the one you trusted'));
    assert.ok(certChanged.root.querySelector('#email-new-password') === null, 'no password field for changed local certificate');
    certChanged.handle.dispose();
  });

  await test('an address cleared during reconnect stays empty on return', async () => {
    const h = harness(manifestDir, async () => ({ status: 200, body: {
      source: 'email', state: 'off', phase: 'disconnected', provider: 'imap', account: 'maya@example.org',
      host: 'mail.example.org', connected: false, syncing: false, accounting: { in_journal: 0 }, runs: [],
    } }));
    await settle();
    h.root.querySelector('[data-email-action="reconnect"]').click();
    assert.strictEqual(h.root.querySelector('#email-address').value, 'maya@example.org');
    h.root.querySelector('#email-address').input('');
    const before = h.requests.length;
    await h.shell.show(false);
    h.doc.visibilityState = 'visible';
    h.doc.fire({ type: 'visibilitychange' });
    await settle();
    assert.strictEqual(h.requests.length, before + 1);
    h.root.querySelector('[data-email-action="discover"]').click();
    await settle();
    assert.strictEqual(h.requests.length, before + 1, 'no discovery for the cleared address');
    assert.strictEqual(h.root.querySelector('#email-address').value, '');
    assert.strictEqual(h.root.querySelector('#email-imap-host').value, '');
    h.handle.dispose();
  });

  await test('mail setup keeps discovery and passwords with the current form', async () => {
    let reply;
    const posted = [];
    const h = harness(manifestDir, async ({url, body}) => {
      if (url.endsWith('/discover')) return new Promise(resolve => { reply = resolve; });
      if (url.endsWith('/connect')) {
        posted.push(body);
        if (posted.length > 1) return new Promise(resolve => { reply = resolve; });
        return {status: 400, body: {code: 'auth_failed'}};
      }
      return {status: 200, body: {source: 'email', phase: 'not_connected', provider: 'gmail'}};
    });
    await settle();
    const field = id => h.root.querySelector('#email-' + id);
    const action = name => h.root.querySelector('[data-email-action="' + name + '"]').click();
    const provider = name => h.root.querySelector('[data-provider="' + name + '"]').click();
    field('address').input('first@example.org');
    field('app-password').input('first secret');
    provider('imap');
    assert.strictEqual(field('app-password').value, '');
    action('discover');
    await settle();
    field('address').input('second@example.org');
    field('imap-host').input('mail.example.org');
    field('app-password').input('second secret');
    reply({status: 200, body: {kind: 'gmail', imap: {host: 'imap.gmail.com'}}});
    await settle();
    assert.strictEqual(field('imap-host').value, 'mail.example.org');
    action('discover');
    await settle();
    field('imap-host').input('manual.example.org');
    assert.strictEqual(field('app-password').value, '');
    field('app-password').input('manual secret');
    reply({status: 200, body: {kind: 'gmail', imap: {host: 'imap.gmail.com'}}});
    await settle();
    assert.strictEqual(field('imap-host').value, 'manual.example.org');
    action('connect');
    await settle();
    assert.strictEqual(posted[0].host, 'manual.example.org');
    assert.strictEqual(posted[0].email, 'second@example.org');
    assert.strictEqual(posted[0].password, 'manual secret');
    action('connect');
    await settle();
    field('imap-host').input('new.example.org');
    reply({ status: 400, body: { code: 'tls_untrusted_cert', fingerprint: 'ab'.repeat(32), loopback: true } });
    await settle();
    assert.ok(!h.root.querySelector('[data-cert-fingerprint]'), 'discard stale certificate reply');
    field('address').input('third@example.org');
    assert.strictEqual(field('imap-host').value, '');
    assert.strictEqual(field('app-password').value, '');
    field('imap-host').input('mail.example.org');
    field('app-password').input('third secret');
    provider('gmail');
    assert.strictEqual(field('app-password').value, '');
    provider('imap');
    assert.strictEqual(field('imap-host').value, '');
    h.handle.dispose();
  });

  await test('refused paste cancellation follows the listener to completion', async () => {
    let polls = 0;
    let released = false;
    const h = harness(manifestDir, async ({url, body}) => {
      if (url.endsWith('/email')) return {status: 200, body: {
        phase: 'not_connected', provider: 'gmail', microsoft_sign_in_offered: true,
      }};
      if (url.endsWith('/microsoft/start')) return {status: 200, body: {
        attempt_id: 'paste', mode: 'browser', authorize_url: 'https://example.org/authorize',
        expected_state: 'abc', redirect_uri: 'http://localhost:50000/auth/callback',
      }};
      if (url.endsWith('/microsoft/cancel') && body.attempt_id === 'paste') {
        return {status: 409, body: {code: 'busy'}};
      }
      if (url.endsWith('/microsoft/status/paste')) {
        return {status: 200, body: {state: ++polls === 1 ? 'pending' : 'completed'}};
      }
      throw new Error(url);
    }, {oauthBroker: {
      async run(opts) {
        const started = await opts.start({redirectUri: null});
        await opts.onPasteFallback(started);
        released = true;
        return {ok: false, outcome: 'cancelled'};
      },
      cancelActive() {},
    }});
    await settle();
    h.root.querySelector('[data-provider="microsoft"]').click();
    await settle();
    h.root.querySelector('[data-email-action="microsoft-connect"]').click();
    await settle();
    h.root.querySelector('[data-email-action="oauth-cancel"]').click();
    await settle();
    assert.ok(polls > 0, 'cancel checks the named attempt');
    if (polls === 1) await h.firePollTimer();
    assert.ok(polls >= 2);
    assert.ok(released);
    assert.ok(!h.root.querySelector('[data-email-action="oauth-cancel"]'));
    h.handle.dispose();
  });

  await test('discovery detects Fastmail OAuth with read-write scope disclosure and completes broker sign-in into scanning', async () => {
    for (const finishMode of ['direct', 'missing', 'lost', 'busy']) {
      let polls = 0;
      let brokerOpts = null;
      const broker = {
        async run(options) {
          brokerOpts = options;
          const started = await options.start({ strategy: 'native_broker', redirectUri: 'http://127.0.0.1:43210/callback' });
          assert.strictEqual(started.available, true);
          const finished = await options.finish({
            strategy: 'native_broker',
            attemptId: started.attemptId,
            callbackUrl: 'http://127.0.0.1:43210/callback?code=auth-code-1&state=st-1&iss=https%3A%2F%2Fapi.fastmail.com',
          });
          return { ok: true, strategy: 'native_broker', started, result: finished };
        },
        cancelActive() {},
      };
      const seenStarts = [];
      const seenFinishes = [];
      const scanning = {
        source: 'email', state: 'setting_up', phase: 'scanning', provider: 'imap', auth_mode: 'oauth',
        oauth_provider_id: 'fastmail', oauth_issuer: 'https://api.fastmail.com',
        account: 'maya@fastmail.com', host: 'imap.fastmail.com', port: 993, tls_mode: 'implicit_tls',
        connected: true, syncing: true,
        scan: { complete: false, paused: false, checked: 0, total: 120, sent_found: 0, eligible_sent: 0, bodies_read: 0 },
        sync: { active: false, done: 0, total: 0 },
        accounting: { sent_total: 0, in_journal: 0, removed_by_owner: 0, outside_choice: 0, left_out: { total: 0 } },
        runs: [],
      };
      let reloads = 0;
      const h = harness(manifestDir, async ({ url, method, body }) => {
        if (url === '/app/sources/api/email' && method === 'GET') {
          if (seenFinishes.length) {
            reloads += 1;
            return { status: 200, body: scanning };
          }
          return { status: 200, body: { source: 'email', state: 'ready_to_set_up', phase: 'not_connected', provider: 'gmail', connected: false, syncing: false } };
        }
        if (url === '/app/sources/api/email/discover' && method === 'POST') {
          assert.strictEqual(body.email, 'maya@fastmail.com');
          return {
            status: 200,
            body: {
              kind: 'oauth_and_password',
              email: 'maya@fastmail.com',
              domain: 'fastmail.com',
              provider_id: 'fastmail',
              provider_name: 'Fastmail',
              source: 'preset',
              imap: { host: 'imap.fastmail.com', port: 993, tls_mode: 'implicit_tls', username: 'maya@fastmail.com', username_required_override: false },
              oauth: { issuer: 'https://api.fastmail.com', resource: 'imap.fastmail.com', scopes: ['urn:ietf:params:oauth:scope:mail', 'offline_access'], read_write_scope: true },
              help_url: 'https://app.fastmail.com/settings/security/apps',
              hint_code: 'fastmail_plan_and_scope',
            },
          };
        }
        if (url === '/app/sources/api/email/oauth/start' && method === 'POST') {
          seenStarts.push(body);
          return {
            status: 200,
            body: {
              attempt_id: 'att-1',
              authorize_url: 'https://api.fastmail.com/oauth/authorize?state=st-1',
              expected_state: 'st-1',
              redirect_uri: 'http://127.0.0.1:43210/callback',
            },
          };
        }
        if (url === '/app/sources/api/email/oauth/status/att-1' && method === 'GET') {
          return {status: 200, body: ++polls === 1 ? {state: 'pending'} : {state: 'signed_in', status: scanning}};
        }
        if (url === '/app/sources/api/email/oauth/finish/att-1' && method === 'POST') {
          seenFinishes.push(body);
          if (finishMode === 'lost') throw new Error('dropped reply');
          if (finishMode === 'busy') return { status: 409, body: { code: 'busy' } };
          return {
            status: 200,
            body: {
              success: true,
              status: finishMode === 'direct' ? scanning : null,
            },
          };
        }
        throw new Error('unexpected ' + method + ' ' + url);
      }, { oauthBroker: broker });
      await settle();

      h.root.querySelector('[data-provider="imap"]').click();
      h.root.querySelector('#email-address').input('maya@fastmail.com');
      h.root.querySelector('[data-email-action="discover"]').click();
      await settle();

      assert.strictEqual(h.root.querySelector('#email-imap-host').value, 'imap.fastmail.com');
      assert.strictEqual(h.root.querySelector('#email-imap-port').value, '993');
      const disc = h.root.querySelector('[data-discovery-card="oauth_and_password"]');
      assert.ok(disc !== null, 'oauth discovery card shown');
      assert.ok(disc.querySelector('[data-oauth-scope-disclosure]') !== null, 'read-write scope disclosure rendered');
      assert.ok(disc.textContent.includes('Fastmail'), 'mentions Fastmail');
      assert.ok(disc.textContent.includes('never sends, marks read, moves, or deletes mail'), 'read-only guarantee in disclosure');

      disc.querySelector('[data-email-action="oauth-start"]').click();
      await settle();

      if (finishMode === 'lost' || finishMode === 'busy') {
        assert.ok(polls > 0, 'finish checks the named attempt');
        if (polls === 1) await h.firePollTimer();
        assert.ok(polls >= 2);
      }
      assert.strictEqual(brokerOpts.preferences.length, 2, 'passes loopback + custom_scheme preferences');
      assert.strictEqual(brokerOpts.preferences[0].host, '127.0.0.1');
      assert.strictEqual(brokerOpts.preferences[1].uri, 'app.solstone:/callback');
      assert.strictEqual(seenStarts.length, 1);
      assert.strictEqual(seenStarts[0].issuer, 'https://api.fastmail.com');
      assert.strictEqual(seenStarts[0].broker_redirect_uri, 'http://127.0.0.1:43210/callback');
      assert.strictEqual(seenFinishes.length, 1);
      assert.strictEqual(reloads, finishMode === 'missing' ? 1 : 0, 'only missing status requires reload');
      assert.ok(h.root.textContent.includes('scanning your mailbox headers'), 'transitions straight to scanning');
      h.handle.dispose();
    }
  });

  await test('discovery handles iCloud+ primary login prompt, Comcast split choice, Proton Bridge prefill, forwarders, and unsupported notices', async () => {
    const responses = {
      'alex@custom.example': {
        kind: 'app_password', email: 'alex@custom.example', domain: 'custom.example',
        provider_id: 'icloud_custom_domain', provider_name: 'iCloud+ Custom Domain', source: 'mx',
        imap: { host: 'imap.mail.me.com', port: 993, tls_mode: 'implicit_tls', username: '', username_required_override: true },
        help_url: 'https://account.apple.com', hint_code: 'icloud_custom_domain',
      },
      'pat@comcast.net': {
        kind: 'split_choice', email: 'pat@comcast.net', domain: 'comcast.net',
        provider_id: 'comcast', provider_name: 'Comcast Xfinity Mail', source: 'preset',
        hint_code: 'comcast_split',
        choices: [
          {
            id: 'comcast_xfinity', kind: 'password', provider_name: 'Xfinity Mail',
            imap: { host: 'imap.comcast.net', port: 993, tls_mode: 'implicit_tls', username: 'pat@comcast.net', username_required_override: false },
            help_url: 'https://connect.xfinity.com', hint_code: 'comcast_xfinity',
          },
          {
            id: 'comcast_yahoo', kind: 'app_password', provider_name: 'Yahoo Mail (upgraded Xfinity)',
            imap: { host: 'imap.mail.yahoo.com', port: 993, tls_mode: 'implicit_tls', username: 'pat@comcast.net', username_required_override: false },
            help_url: 'https://login.yahoo.com/account/security', hint_code: 'yahoo_app_password',
          },
        ],
      },
      'sam@proton.me': {
        kind: 'proton_bridge', email: 'sam@proton.me', domain: 'proton.me',
        provider_id: 'proton', provider_name: 'Proton Mail', source: 'preset',
        imap: { host: '127.0.0.1', port: 1143, tls_mode: 'starttls', username: 'sam@proton.me', username_required_override: false },
        help_url: 'https://proton.me/mail/bridge', hint_code: 'proton_bridge',
      },
      'lee@spectrum.net': {
        kind: 'unsupported', email: 'lee@spectrum.net', domain: 'spectrum.net',
        provider_id: 'spectrum', provider_name: 'Spectrum Mail', source: 'preset',
        unsupported_reason: 'spectrum_legacy_tls',
      },
      'kai@tuta.com': {
        kind: 'unsupported', email: 'kai@tuta.com', domain: 'tuta.com',
        provider_id: 'tuta', provider_name: 'Tuta', source: 'preset',
        unsupported_reason: 'tuta_no_imap',
      },
      'alias@routed.example': {
        kind: 'forwarder', email: 'alias@routed.example', domain: 'routed.example',
        provider_id: 'cloudflare_routing', provider_name: 'Cloudflare Email Routing', source: 'mx',
        hint_code: 'forwarder',
      },
    };
    const h = harness(manifestDir, async ({ url, method, body }) => {
      if (url === '/app/sources/api/email' && method === 'GET') {
        return { status: 200, body: { source: 'email', state: 'ready_to_set_up', phase: 'not_connected', provider: 'gmail', connected: false, syncing: false } };
      }
      if (url === '/app/sources/api/email/discover' && method === 'POST') {
        return { status: 200, body: responses[body.email] };
      }
      throw new Error('unexpected ' + method + ' ' + url);
    });
    await settle();
    h.root.querySelector('[data-provider="imap"]').click();

    // 1. iCloud+ custom domain opens advanced settings & prompts for primary @icloud.com
    h.root.querySelector('#email-address').input('alex@custom.example');
    h.root.querySelector('[data-email-action="discover"]').click();
    await settle();
    assert.strictEqual(h.root.querySelector('#email-imap-host').value, 'imap.mail.me.com');
    assert.strictEqual(h.root.querySelector('[data-imap-advanced]').hasAttribute('open'), true, 'advanced fold auto-opened for primary @icloud.com login');
    assert.ok(h.root.textContent.includes('primary @icloud.com address'));

    // 2. Comcast split choice -> pick Yahoo upgraded option -> prefills Yahoo IMAP
    h.root.querySelector('#email-address').input('pat@comcast.net');
    h.root.querySelector('[data-email-action="discover"]').click();
    await settle();
    assert.ok(h.root.querySelector('[data-discovery-card="split_choice"]') !== null);
    h.root.querySelector('[data-split-choice="comcast_xfinity"]').click();
    assert.strictEqual(h.root.querySelector('#email-imap-host').value, 'imap.comcast.net');
    h.root.querySelector('#email-app-password').input('first server');
    h.root.querySelector('[data-email-action="discover"]').click();
    await settle();
    h.root.querySelector('[data-split-choice="comcast_yahoo"]').click();
    assert.strictEqual(h.root.querySelector('#email-app-password').value, '');
    const beforeConnect = h.requests.length;
    h.root.querySelector('[data-email-action="connect"]').click();
    await settle();
    assert.strictEqual(h.requests.length, beforeConnect, 'a password for the previous server cannot be sent');
    assert.strictEqual(h.root.querySelector('#email-imap-host').value, 'imap.mail.yahoo.com');
    assert.strictEqual(h.root.querySelector('[data-discovery-help]').getAttribute('href'), 'https://login.yahoo.com/account/security');

    // 3. Proton Mail Bridge -> 127.0.0.1:1143 STARTTLS
    h.root.querySelector('#email-address').input('sam@proton.me');
    h.root.querySelector('[data-email-action="discover"]').click();
    await settle();
    assert.strictEqual(h.root.querySelector('#email-imap-host').value, '127.0.0.1');
    assert.strictEqual(h.root.querySelector('#email-imap-port').value, '1143');
    assert.strictEqual(h.root.querySelector('#email-imap-tls').value, 'starttls');
    assert.ok(h.root.textContent.includes('Proton Mail Export Tool'));

    // 4. Spectrum legacy TLS unsupported notice
    h.root.querySelector('#email-address').input('lee@spectrum.net');
    h.root.querySelector('[data-email-action="discover"]').click();
    await settle();
    assert.ok(h.root.querySelector('[data-discovery-card="unsupported"]') !== null);
    assert.ok(h.root.textContent.includes('older TLS setup'));

    // 5. Tuta unsupported notice
    h.root.querySelector('#email-address').input('kai@tuta.com');
    h.root.querySelector('[data-email-action="discover"]').click();
    await settle();
    assert.ok(h.root.textContent.includes('Tuta desktop app'));

    // 6. Cloudflare forwarder notice
    h.root.querySelector('#email-address').input('alias@routed.example');
    h.root.querySelector('[data-email-action="discover"]').click();
    await settle();
    assert.ok(h.root.querySelector('[data-discovery-card="forwarder"]') !== null);
    assert.ok(h.root.textContent.includes('Cloudflare Email Routing'));
    h.handle.dispose();
  });

  await test('OAuth steady hides change password, uses sign-in disconnect copy, and OAuth needs_attention offers sign in again without password input', async () => {
    const steady = harness(manifestDir, async ({ url, method }) => {
      if (url === '/app/sources/api/email' && method === 'GET') {
        return {
          status: 200,
          body: {
            source: 'email', state: 'on', phase: 'steady', provider: 'imap', auth_mode: 'oauth',
            oauth_provider_id: 'fastmail', oauth_issuer: 'https://api.fastmail.com',
            account: 'maya@fastmail.com', host: 'imap.fastmail.com', port: 993, tls_mode: 'implicit_tls',
            connected: true, syncing: false, scan: { complete: true }, sync: { active: false },
            accounting: { sent_total: 10, in_journal: 10, removed_by_owner: 0, outside_choice: 0, left_out: { total: 0 } }, runs: [],
          },
        };
      }
      throw new Error('unexpected ' + method + ' ' + url);
    });
    await settle();
    assert.ok(steady.root.querySelector('[data-email-action="toggle-password"]') === null, 'change password hidden for OAuth');
    steady.root.querySelector('[data-email-action="disconnect"]').click();
    assert.ok(steady.root.textContent.includes('removes your saved sign-in'), 'OAuth disconnect copy mentions saved sign-in');
    steady.handle.dispose();

    let reconnected = false;
    const broker = {
      async run(options) {
        const started = await options.start({ strategy: 'native_broker', redirectUri: 'http://127.0.0.1:43211/callback' });
        const finished = await options.finish({
          strategy: 'native_broker',
          attemptId: started.attemptId,
          callbackUrl: 'http://127.0.0.1:43211/callback?code=renew-1&state=st-2',
        });
        reconnected = true;
        return { ok: true, strategy: 'native_broker', started, result: finished };
      },
      cancelActive() {},
    };
    const attn = harness(manifestDir, async ({ url, method }) => {
      if (url === '/app/sources/api/email' && method === 'GET') {
        return {
          status: 200,
          body: {
            source: 'email', state: 'needs_attention', phase: 'needs_attention', provider: 'imap', auth_mode: 'oauth',
            oauth_provider_id: 'fastmail', oauth_issuer: 'https://api.fastmail.com',
            account: 'maya@fastmail.com', host: 'imap.fastmail.com', port: 993, tls_mode: 'implicit_tls',
            attention_reason: 'auth_oauth_required', connected: true, syncing: false,
          },
        };
      }
      if (url === '/app/sources/api/email/oauth/start' && method === 'POST') {
        return { status: 200, body: { attempt_id: 'att-2', authorize_url: 'https://api.fastmail.com/oauth/authorize', expected_state: 'st-2', redirect_uri: 'http://127.0.0.1:43211/callback' } };
      }
      if (url === '/app/sources/api/email/oauth/finish/att-2' && method === 'POST') {
        return {
          status: 200,
          body: {
            success: true,
            status: {
              source: 'email', state: 'on', phase: 'steady', provider: 'imap', auth_mode: 'oauth',
              oauth_provider_id: 'fastmail', oauth_issuer: 'https://api.fastmail.com',
              account: 'maya@fastmail.com', host: 'imap.fastmail.com', port: 993, tls_mode: 'implicit_tls',
              connected: true, syncing: false, scan: { complete: true }, sync: { active: false },
              accounting: { sent_total: 10, in_journal: 10, removed_by_owner: 0, outside_choice: 0, left_out: { total: 0 } }, runs: [],
            },
          },
        };
      }
      throw new Error('unexpected ' + method + ' ' + url);
    }, { oauthBroker: broker });
    await settle();
    assert.ok(attn.root.querySelector('#email-new-password') === null, 'no password prompt for OAuth attention');
    const signInAgain = attn.root.querySelector('[data-email-action="oauth-reconnect"]');
    assert.ok(signInAgain !== null, 'sign in again button shown');
    signInAgain.click();
    await settle();
    assert.strictEqual(reconnected, true, 'OAuth reconnect invoked broker');
    assert.ok(attn.root.querySelector('[data-email-action="toggle-password"]') === null, 'returned to OAuth steady');
    attn.handle.dispose();
  });

  await test('Gmail recovery band shows offer-off heading and intro keys, and connect folds use catalog keys', async () => {
    const copy = journalContext({}).JournalI18n;
    const casesToCheck = [
      {
        label: 'stopped offer-off',
        snap: {
          source: 'email', state: 'needs_attention', phase: 'needs_attention',
          provider: 'gmail', auth_mode: 'gmail_api', gmail_sign_in_offered: false,
          account: 'maya.chen@gmail.com', attention_reason: 'gmail_sign_in_stopped',
          sign_in_custody: { tier: 'hardware', mechanism: 'tpm' },
          connected: true, syncing: false,
        },
        headingKey: 'journal.window.sources.email.gmail.recover.heading.nooffer',
        introKey: 'journal.window.sources.email.gmail.recover.intro.nooffer',
      },
      {
        label: 'needed hardware offer-off',
        snap: {
          source: 'email', state: 'needs_attention', phase: 'needs_attention',
          provider: 'gmail', auth_mode: 'gmail_api', gmail_sign_in_offered: false,
          account: 'maya.chen@gmail.com', attention_reason: 'gmail_sign_in_needed',
          sign_in_custody: { tier: 'hardware', mechanism: 'tpm' },
          connected: true, syncing: false,
        },
        headingKey: 'journal.window.sources.email.gmail.recover.heading.nooffer',
        introKey: 'journal.window.sources.email.gmail.recover.intro.nooffer',
      },
      {
        label: 'needed memory_only offer-off',
        snap: {
          source: 'email', state: 'needs_attention', phase: 'needs_attention',
          provider: 'gmail', auth_mode: 'gmail_api', gmail_sign_in_offered: false,
          account: 'maya.chen@gmail.com', attention_reason: 'gmail_sign_in_needed',
          sign_in_custody: { tier: 'memory_only', mechanism: 'memory_only', temporary_ended: true },
          connected: true, syncing: false,
        },
        headingKey: 'journal.window.sources.email.gmail.recover.heading.nooffer',
        introKey: 'journal.window.sources.email.gmail.needed.memory.password.intro',
      },
      {
        label: 'stopped offer-on',
        snap: {
          source: 'email', state: 'needs_attention', phase: 'needs_attention',
          provider: 'gmail', auth_mode: 'gmail_api', gmail_sign_in_offered: true,
          account: 'maya.chen@gmail.com', attention_reason: 'gmail_sign_in_stopped',
          sign_in_custody: { tier: 'hardware', mechanism: 'tpm' },
          connected: true, syncing: false,
        },
        headingKey: 'journal.window.sources.email.gmail.recover.heading',
        introKey: 'journal.window.sources.email.gmail.recover.intro',
      },
    ];

    for (const tc of casesToCheck) {
      const h = harness(manifestDir, async ({ url, method }) => {
        if (url === '/app/sources/api/email' && method === 'GET') {
          return { status: 200, body: tc.snap };
        }
        throw new Error('unexpected ' + method + ' ' + url);
      });
      await settle();
      const band = h.root.querySelector('[data-gmail-password-recovery]');
      assert.ok(band !== null, tc.label + ': recovery band rendered');
      const heading = band.querySelector('h2');
      assert.ok(heading !== null, tc.label + ': heading rendered');
      assert.strictEqual(heading.textContent, copy.render(tc.headingKey), tc.label + ': heading key matches');
      const paragraphs = band.querySelectorAll('p');
      assert.ok(paragraphs.length >= 2, tc.label + ': intro and scope paragraphs rendered');
      assert.strictEqual(paragraphs[0].textContent, copy.render(tc.introKey), tc.label + ': intro key matches');
      assert.strictEqual(
        paragraphs[1].textContent,
        copy.render('journal.window.sources.email.gmail.recover.scope'),
        tc.label + ': scope key follows intro',
      );
      const warning = copy.render('journal.window.sources.email.gmail.signout.warning');
      assert.ok(band.textContent.includes(copy.render('journal.window.sources.email.gmail.recover.warning')));
      assert.ok(band.textContent.indexOf(warning) >= 0);
      assert.ok(band.textContent.indexOf(warning) < band.textContent.indexOf(copy.render('journal.window.sources.email.gmail.recover.submit')));
      const before = h.requests.length;
      h.root.querySelector('[data-email-action="disconnect"]').click();
      const modal = h.root.querySelector('[data-modal="disconnect-gmail"]');
      assert.ok(modal.textContent.includes(warning));
      modal.querySelector('[data-modal-cancel]').click();
      await settle();
      assert.strictEqual(h.requests.length, before);
      h.handle.dispose();
    }

    const connect = harness(manifestDir, async ({ url, method }) => {
      if (url === '/app/sources/api/email' && method === 'GET') {
        return {
          status: 200,
          body: {
            source: 'email', state: 'ready_to_set_up', phase: 'not_connected',
            provider: 'gmail', gmail_sign_in_offered: true,
            sign_in_custody: { tier: 'hardware', mechanism: 'tpm' },
            connected: false, syncing: false,
          },
        };
      }
      throw new Error('unexpected ' + method + ' ' + url);
    });
    await settle();
    assert.ok(connect.root.querySelector('[data-email-action="gmail-connect"]'));
    const googleFold = connect.root.querySelector('[data-gmail-trust-fold]');
    assert.ok(googleFold !== null, 'Google trust fold rendered');
    assert.ok(
      googleFold.textContent.includes(copy.render('journal.window.sources.email.gmail.fold.index')),
      'Google trust fold includes gmail.fold.index key',
    );
    const passwordRoute = connect.root.querySelector('[data-gmail-password-route]');
    assert.ok(passwordRoute !== null, 'app password fallback route rendered');
    assert.ok(
      passwordRoute.textContent.includes(copy.render('journal.window.sources.email.gmail.password.fold.index')),
      'app password fallback fold includes gmail.password.fold.index key',
    );
    const uses = connect.root.querySelectorAll('[data-email-use]');
    assert.strictEqual(uses.length, 1, 'statement of use renders once on the Google sign-in page');
    assert.strictEqual(uses[0].textContent, copy.render('journal.window.sources.email.connect.use.surface'));
    assert.ok(connect.root.querySelector('[data-gmail-trust]').querySelector('[data-email-use]') !== null, 'statement of use sits with the Google sign-in statement');
    assert.ok(passwordRoute.querySelector('[data-email-use]') === null, 'app password fold does not repeat the statement of use');
    connect.handle.dispose();

    const passwordOnly = harness(manifestDir, async ({ url, method }) => {
      if (url === '/app/sources/api/email' && method === 'GET') {
        return {
          status: 200,
          body: {
            source: 'email', state: 'ready_to_set_up', phase: 'not_connected',
            provider: 'gmail', gmail_sign_in_offered: false,
            connected: false, syncing: false,
          },
        };
      }
      throw new Error('unexpected ' + method + ' ' + url);
    });
    await settle();
    const passwordUses = passwordOnly.root.querySelectorAll('[data-email-use]');
    assert.strictEqual(passwordUses.length, 1, 'statement of use renders once on the app password page');
    assert.strictEqual(passwordUses[0].textContent, copy.render('journal.window.sources.email.connect.use.surface'));
    passwordOnly.root.querySelector('[data-provider="imap"]').click();
    await settle();
    assert.ok(passwordOnly.root.querySelector('#email-imap-host') !== null, 'IMAP route rendered');
    assert.strictEqual(passwordOnly.root.querySelectorAll('[data-email-use]').length, 1,
      'statement of use renders once on the IMAP page');
    passwordOnly.handle.dispose();

    const switchable = harness(manifestDir, async ({ url, method }) => {
      if (url === '/app/sources/api/email' && method === 'GET') {
        return {
          status: 200,
          body: {
            source: 'email', state: 'on', phase: 'steady', provider: 'gmail', auth_mode: 'password',
            account: 'maya@gmail.com', gmail_sign_in_offered: true,
            sign_in_custody: { tier: 'hardware', mechanism: 'tpm' },
            connected: true, syncing: false,
          },
        };
      }
      return { status: 200, body: {} };
    });
    await settle();
    const switchCard = switchable.root.querySelector('[data-gmail-switch-card]');
    assert.ok(switchCard !== null, 'switch to Google sign-in card rendered');
    assert.strictEqual(switchCard.querySelectorAll('[data-email-use]').length, 1,
      'switch card carries the statement of use before Google sign-in');
    switchable.handle.dispose();
  });

  await test('Gmail polling reports temporary verification failure and stops on terminal errors', async () => {
    for (const errStatus of [403, 404, 200]) {
      let statusCalls = 0;
      const h = harness(manifestDir, async ({ url, method }) => {
        if (url === '/app/sources/api/email' && method === 'GET') {
          return {
            status: 200,
            body: {
              source: 'email', state: 'ready_to_set_up', phase: 'not_connected',
              provider: 'gmail', gmail_sign_in_offered: true,
              sign_in_custody: { tier: 'hardware', mechanism: 'tpm' },
              connected: false, syncing: false,
            },
          };
        }
        if (url === '/app/sources/api/email/gmail/start' && method === 'POST') {
          return {
            status: 200,
            body: {
              attempt_id: 'att-' + errStatus,
              authorize_url: 'https://accounts.google.com/o/oauth2/v2/auth?state=s1',
              expected_state: 's1',
              redirect_uri: 'http://127.0.0.1:49152/callback',
            },
          };
        }
        if (url === '/app/sources/api/email/gmail/status/att-' + errStatus && method === 'GET') {
          statusCalls += 1;
          return {
            status: errStatus,
            body: errStatus === 200
              ? { state: 'failed', reason: 'verify_failed', error_code: 'unreachable' }
              : { code: errStatus === 403 ? 'attempt_owner_mismatch' : 'not_found' },
          };
        }
        if (url === '/app/sources/api/email/gmail/cancel' && method === 'POST') {
          return { status: 200, body: { success: true } };
        }
        throw new Error('unexpected ' + method + ' ' + url);
      });
      await settle();
      const btn = h.root.querySelector('[data-email-action="gmail-connect"]');
      assert.ok(btn !== null, 'gmail-connect button rendered for ' + errStatus);
      btn.fire({ type: 'click', preventDefault() {} });
      await settle();
      await settle();
      if (errStatus === 200) {
        const copy = journalContext({}).JournalI18n;
        assert.ok(h.root.textContent.includes(copy.render('journal.window.sources.email.gmail.error.network')));
      }
      assert.strictEqual(statusCalls, 1, 'status polled exactly once on HTTP ' + errStatus);
      assert.strictEqual(h.timers.size, 0, 'no follow-up poll timer scheduled on HTTP ' + errStatus);
      h.handle.dispose();
    }
  });

  await test('needs_attention maps storage fault and omits dead-end retry-sync on tls_untrusted_cert and password oauth_required', async () => {
    const copy = journalContext({}).JournalI18n;

    // 1. storage fault shows storage error copy + retry-sync.
    const hStorage = harness(manifestDir, async ({ url, method }) => {
      if (url === '/app/sources/api/email' && method === 'GET') {
        return {
          status: 200,
          body: {
            source: 'email', state: 'needs_attention', phase: 'needs_attention',
            provider: 'gmail', account: 'owner@example.com', connected: true, syncing: false,
            attention_reason: 'storage',
            accounting: { sent_total: 10, in_journal: 5, removed_by_owner: 0, outside_choice: 5, left_out: { total: 0 } },
            runs: [],
          },
        };
      }
      throw new Error('unexpected ' + method + ' ' + url);
    });
    await settle();
    assert.ok(hStorage.root.textContent.includes(copy.render('journal.window.sources.email.error.storage')));
    assert.ok(hStorage.root.querySelector('[data-email-action="retry-sync"]') !== null);
    hStorage.handle.dispose();

    // 2. tls_untrusted_cert omits retry-sync and promotes disconnect to primary.
    for (const reason of ['tls_untrusted_cert', 'auth_oauth_required']) {
      const hDead = harness(manifestDir, async ({ url, method }) => {
        if (url === '/app/sources/api/email' && method === 'GET') {
          return {
            status: 200,
            body: {
              source: 'email', state: 'needs_attention', phase: 'needs_attention',
              provider: 'imap', auth_mode: 'password', account: 'owner@mail.example',
              connected: true, syncing: false, attention_reason: reason,
              accounting: { sent_total: 10, in_journal: 5, removed_by_owner: 0, outside_choice: 5, left_out: { total: 0 } },
              runs: [],
            },
          };
        }
        throw new Error('unexpected ' + method + ' ' + url);
      });
      await settle();
      assert.ok(hDead.root.querySelector('[data-email-action="retry-sync"]') === null, reason + ' omits dead-end retry-sync');
      const disc = hDead.root.querySelector('[data-email-action="disconnect"]');
      assert.ok(disc !== null, reason + ' keeps disconnect');
      assert.ok(disc.className.includes('pri'), reason + ' promotes disconnect to primary');
      hDead.handle.dispose();
    }
  });

  await test('Sign in with Microsoft stays dark when microsoft_sign_in_offered is false', async () => {
    const copy = journalContext({}).JournalI18n;
    const h = harness(manifestDir, async ({ url, method }) => {
      if (url === '/app/sources/api/email' && method === 'GET') {
        return {
          status: 200,
          body: {
            source: 'email', state: 'ready_to_set_up', phase: 'not_connected',
            provider: 'gmail', connected: false, syncing: false,
            gmail_sign_in_offered: true, microsoft_sign_in_offered: false,
          },
        };
      }
      if (url === '/app/sources/api/email/discover' && method === 'POST') {
        return {
          status: 200,
          body: {
            kind: 'microsoft_work', provider_id: 'microsoft',
            provider_name: 'Microsoft 365', unsupported_reason: 'microsoft_work_unsupported',
          },
        };
      }
      throw new Error('unexpected ' + method + ' ' + url);
    });
    await settle();
    assert.ok(h.root.querySelector('[data-provider="microsoft"]') === null, 'Outlook picker hidden when offer is off');
    h.root.querySelector('[data-provider="imap"]').fire({ type: 'click', preventDefault() {} });
    await settle();
    const emailInput = h.root.querySelector('#email-address');
    emailInput.value = 'maya@contoso-work.example';
    emailInput.fire({ type: 'input', target: emailInput });
    h.root.querySelector('[data-email-action="discover"]').fire({ type: 'click', preventDefault() {} });
    await settle();
    assert.ok(
      h.root.textContent.includes(copy.render('journal.window.sources.email.discover.unsupported.microsoft')),
      'offer-off keeps baseline Microsoft unsupported notice'
    );
    h.handle.dispose();
  });

  await test('Google storage help follows the journal OS and disappears on unlock', async () => {
    for (const [platform, slug] of [['linux', 'mail-sign-ins-on-linux'], ['macos', 'mail-sign-ins-on-a-mac'],
      ['windows', 'mail-sign-ins-on-windows'], ['linux', 'unlock-the-keyring-your-journal-uses']]) {
      let locked = slug.startsWith('unlock');
      const h = harness(manifestDir, async () => ({ status: 200, body: {
        source: 'email', state: 'ready_to_set_up', phase: 'not_connected',
        provider: 'gmail', gmail_sign_in_offered: true,
        sign_in_custody: { tier: !locked && slug.startsWith('unlock') ? 'os_store' : 'memory_only',
          system: platform, platform, keyring_locked: locked },
      } }));
      await settle();
      const notice = h.root.querySelector('[data-storage-notice]');
      assert.ok(notice.textContent.includes(platform));
      assert.strictEqual(notice.querySelector('a').getAttribute('href'), 'https://support.solstone.app/kb/' + slug);
      if (locked) {
        locked = false;
        await h.firePollTimer();
        assert.ok(h.root.querySelector('[data-storage-notice]') === null);
      }
      h.handle.dispose();
    }
  });

  await test('a temporary sign-in ended only with prior evidence, never on host tier alone', async () => {
    const copy = journalContext({}).JournalI18n;
    for (const ended of [false, true]) {
      const h = harness(manifestDir, async () => ({ status: 200, body: {
        source: 'email', state: 'needs_attention', phase: 'needs_attention', attention_reason: 'gmail_sign_in_needed',
        provider: 'gmail', auth_mode: 'gmail_api', account: 'maya@example.com', gmail_sign_in_offered: true,
        sign_in_custody: { tier: 'memory_only', system: 'ubuntu 24.04', platform: 'linux', temporary_ended: ended },
      } }));
      await settle();
      assert.strictEqual(h.root.textContent.includes(copy.render('journal.window.sources.email.storage.lost')), ended);
      assert.strictEqual(h.root.querySelectorAll('[data-storage-notice]').length, 1);
      assert.ok(h.root.querySelector('[data-email-action="gmail-reconnect"]'));
      h.handle.dispose();
    }
  });

  await test('a saved locked sign-in acknowledges only visible help and recovers in place', async () => {
    let locked = true;
    let seen = 0;
    const h = harness(manifestDir, async ({ url, method }) => {
      if (method === 'POST' && url.endsWith('/keyring-seen')) {
        seen++;
        return { status: 200, body: {} };
      }
      return { status: 200, body: {
        source: 'email', state: locked ? 'needs_attention' : 'on', phase: locked ? 'needs_attention' : 'steady',
        provider: 'microsoft', auth_mode: 'microsoft_graph', account: 'maya@example.com',
        connected: true, attention_reason: locked ? 'keyring_locked' : null,
        sign_in_custody: { tier: 'os_store', system: 'ubuntu 24.04', platform: 'linux', keyring_locked: locked },
      } };
    });
    await h.shell.show(false);
    assert.strictEqual(seen, 0);
    h.doc.visibilityState = 'visible';
    h.doc.fire({ type: 'visibilitychange' });
    await settle();
    assert.strictEqual(seen, 1);
    assert.ok(h.root.querySelector('[data-storage-notice]').textContent.includes('ubuntu 24.04'));
    assert.ok(h.root.querySelector('[data-email-action="microsoft-reconnect"]') === null);
    await h.firePollTimer();
    assert.strictEqual(seen, 1);
    locked = false;
    await h.firePollTimer();
    assert.ok(h.root.querySelector('[data-storage-notice]') === null);
    h.handle.dispose();
  });

  await test('Sign in with Microsoft connect surface, custody tiers, no password route, and personal vs work discovery', async () => {
    const copy = journalContext({}).JournalI18n;
    let discoverKind = 'microsoft_personal';
    const h = harness(manifestDir, async ({ url, method }) => {
      if (url === '/app/sources/api/email' && method === 'GET') {
        return {
          status: 200,
          body: {
            source: 'email', state: 'ready_to_set_up', phase: 'not_connected',
            provider: 'gmail', connected: false, syncing: false,
            microsoft_sign_in_offered: true,
            sign_in_custody: { tier: 'memory_only', mechanism: 'ram', system: 'ubuntu 24.04', platform: 'linux' },
          },
        };
      }
      if (url === '/app/sources/api/email/discover' && method === 'POST') {
        if (discoverKind === 'microsoft_personal') {
          return {
            status: 200,
            body: {
              kind: 'microsoft_personal', provider_id: 'microsoft',
              provider_name: 'Microsoft Outlook', unsupported_reason: null,
            },
          };
        }
        return {
          status: 200,
          body: {
            kind: 'microsoft_work', provider_id: 'microsoft',
            provider_name: 'Microsoft 365', unsupported_reason: 'microsoft_work_unsupported',
          },
        };
      }
      throw new Error('unexpected ' + method + ' ' + url);
    });
    await settle();

    // 3-provider picker + personal Outlook panel has trust surface, fold, code entry, and zero password form.
    const msProv = h.root.querySelector('[data-provider="microsoft"]');
    assert.ok(msProv !== null, 'Outlook option rendered when offer is on');
    msProv.fire({ type: 'click', preventDefault() {} });
    await settle();
    const msTrust = h.root.querySelector('[data-microsoft-trust="true"]');
    assert.ok(msTrust !== null, 'Microsoft trust block rendered');
    assert.ok(msTrust.textContent.includes(copy.render('journal.window.sources.email.microsoft.trust.surface')));
    const msUses = h.root.querySelectorAll('[data-email-use]');
    assert.strictEqual(msUses.length, 1, 'statement of use renders once on the Outlook connect page');
    assert.strictEqual(msUses[0].textContent, copy.render('journal.window.sources.email.connect.use.surface'));
    assert.ok(msTrust.querySelector('[data-email-use]') !== null, 'statement of use sits inside the Microsoft trust block');
    assert.ok(h.root.textContent.includes(copy.render('journal.window.sources.email.microsoft.fold.services')));
    assert.ok(h.root.textContent.includes(copy.render('journal.window.sources.email.storage.file', [['system', 'ubuntu 24.04']])));
    assert.ok(h.root.querySelector('[data-storage-notice]') === null);
    assert.ok(h.root.querySelector('[data-email-action="microsoft-connect"]') !== null);
    assert.ok(h.root.querySelector('[data-email-action="microsoft-code-connect"]') !== null);
    assert.ok(h.root.querySelector('#email-app-password') === null, 'no password input on Outlook connect');
    assert.ok(h.root.querySelector('[data-gmail-password-route="true"]') === null, 'no password fold on Outlook connect');

    // IMAP discovery: work Microsoft 365 stays at work unsupported notice; personal Outlook offers switch button.
    h.root.querySelector('[data-provider="imap"]').fire({ type: 'click', preventDefault() {} });
    await settle();
    discoverKind = 'microsoft_work';
    const emailInput = h.root.querySelector('#email-address');
    emailInput.value = 'maya@contoso-work.example';
    emailInput.fire({ type: 'input', target: emailInput });
    h.root.querySelector('[data-email-action="discover"]').fire({ type: 'click', preventDefault() {} });
    await settle();
    assert.ok(h.root.textContent.includes(copy.render('journal.window.sources.email.discover.unsupported.microsoft.work')));
    assert.ok(h.root.querySelector('[data-email-action="switch-to-microsoft"]') === null);

    discoverKind = 'microsoft_personal';
    emailInput.value = 'maya.chen@hotmail.com';
    emailInput.fire({ type: 'input', target: emailInput });
    h.root.querySelector('[data-email-action="discover"]').fire({ type: 'click', preventDefault() {} });
    await settle();
    const switchBtn = h.root.querySelector('[data-email-action="switch-to-microsoft"]');
    assert.ok(switchBtn !== null, 'personal Outlook discovery offers switch button');
    switchBtn.fire({ type: 'click', preventDefault() {} });
    await settle();
    assert.ok(h.root.querySelector('[data-microsoft-trust="true"]') !== null, 'switch button opens Outlook setup');
    h.handle.dispose();
  });

  await test('Sign in with Microsoft short-code flow: display, honest clipboard copy, advancing-clock countdown, expiry recovery, and completion', async () => {
    const copy = journalContext({}).JournalI18n;
    let startCount = 0;
    let statusCalls = 0;
    let clockMs = NOW;
    const startBodies = [];
    const copiedValues = [];
    let rejectClipboard = true;
    const h = harness(manifestDir, async ({ url, method, body }) => {
      if (url === '/app/sources/api/email' && method === 'GET') {
        return {
          status: 200,
          body: {
            source: 'email', state: 'ready_to_set_up', phase: 'not_connected',
            provider: 'gmail', connected: false, syncing: false,
            microsoft_sign_in_offered: true,
            sign_in_custody: { tier: 'hardware', mechanism: 'tpm' },
          },
        };
      }
      if (url === '/app/sources/api/email/microsoft/start' && method === 'POST') {
        startCount += 1;
        startBodies.push(body);
        return {
          status: 200,
          body: {
            attempt_id: 'ms-dc-' + startCount,
            mode: 'device_code',
            user_code: startCount === 1 ? 'C9M4K2P7' : 'H7T3N8W5',
            verification_uri: 'https://www.microsoft.com/link',
            verification_uri_complete: null,
            expires_in: 900,
            interval: 5,
          },
        };
      }
      if (url === '/app/sources/api/email/microsoft/status/ms-dc-1' && method === 'GET') {
        statusCalls += 1;
        if (statusCalls === 1) {
          return { status: 200, body: { state: 'pending', mode: 'device_code', expires_in_remaining: 900 } };
        }
        if (statusCalls === 2) {
          return { status: 200, body: { state: 'pending', mode: 'device_code', expires_in_remaining: 420 } };
        }
        if (statusCalls === 3) {
          return { status: 200, body: { state: 'pending', mode: 'device_code', expires_in_remaining: 45 } };
        }
        return { status: 200, body: { state: 'failed', reason_code: 'expired' } };
      }
      if (url === '/app/sources/api/email/microsoft/status/ms-dc-2' && method === 'GET') {
        return {
          status: 200,
          body: {
            state: 'completed',
            snapshot: {
              source: 'email', state: 'setting_up', phase: 'scanning',
              provider: 'microsoft', auth_mode: 'microsoft_graph',
              account: 'maya.chen@outlook.com', connected: true, syncing: true,
              microsoft_sign_in_offered: true,
              scan: { checked: 10, total: 50, sent_found: 4 },
            },
          },
        };
      }
      if (url === '/app/sources/api/email/microsoft/cancel' && method === 'POST') {
        return { status: 200, body: { cancelled: true } };
      }
      throw new Error('unexpected ' + method + ' ' + url);
    }, {
      now: () => clockMs,
      navigator: {
        clipboard: {
          async writeText(val) {
            if (rejectClipboard) throw new Error('clipboard denied');
            copiedValues.push(val);
          },
        },
      },
    });
    await settle();
    h.root.querySelector('[data-provider="microsoft"]').fire({ type: 'click', preventDefault() {} });
    await settle();
    h.root.querySelector('[data-email-action="microsoft-code-connect"]').fire({ type: 'click', preventDefault() {} });
    await settle();

    assert.strictEqual(startBodies[0].mode, 'device_code');
    assert.strictEqual(startBodies[0].purpose, 'connect');
    assert.strictEqual(startBodies[0].replace_existing, false);
    const pill = h.root.querySelector('[data-email-action="microsoft-code-copy"]');
    assert.ok(pill !== null);
    assert.strictEqual(pill.textContent, 'C9M4 K2P7', 'code renders spaced');
    assert.strictEqual(pill.getAttribute('data-device-code'), 'C9M4K2P7', 'clean code stored for copy');
    const openLink = h.root.querySelector('[data-email-action="microsoft-code-open"]');
    assert.strictEqual(openLink.getAttribute('href'), 'https://www.microsoft.com/link');
    assert.ok(h.root.textContent.includes(copy.render('journal.window.sources.email.microsoft.code.expires', [['quantity', 15], ['count', '15']])));

    // Advance real wall clock +8 min in lockstep with server expires_in_remaining=420 -> DOM updates to 7 min in place!
    const statusTextBefore = h.root.querySelector('[data-code-status-text="true"]');
    assert.ok(statusTextBefore !== null);
    clockMs += 480 * 1000;
    for (const [id, entry] of [...h.timers.entries()]) { h.timers.delete(id); entry.fn(); }
    await settle();
    assert.ok(h.root.querySelector('[data-code-status-text="true"]') === statusTextBefore, 'countdown updates in place without wiping DOM or closing modals');
    assert.ok(
      statusTextBefore.textContent.includes(copy.render('journal.window.sources.email.microsoft.code.expires', [['quantity', 7], ['count', '7']])),
      'countdown updates in DOM when wall clock advances in lockstep with server remaining time'
    );

    // Advance wall clock to final 45s -> DOM updates to expires.soon!
    clockMs += 375 * 1000;
    for (const [id, entry] of [...h.timers.entries()]) { h.timers.delete(id); entry.fn(); }
    await settle();
    assert.ok(h.root.textContent.includes(copy.render('journal.window.sources.email.microsoft.code.expires.soon')));

    // Clipboard rejection does not falsely claim copied.
    h.root.querySelector('[data-email-action="microsoft-code-copy-btn"]').fire({ type: 'click', preventDefault() {} });
    await settle();
    assert.strictEqual(
      h.root.querySelector('[data-email-action="microsoft-code-copy-btn"]').textContent,
      copy.render('journal.window.sources.email.microsoft.code.copy'),
      'rejected clipboard does not claim copied'
    );

    // Succeeding clipboard writes clean unspaced code and flips button + polite live region in place without wiping focus.
    rejectClipboard = false;
    const copyBtnBefore = h.root.querySelector('[data-email-action="microsoft-code-copy-btn"]');
    copyBtnBefore.fire({ type: 'click', preventDefault() {} });
    await settle();
    assert.deepStrictEqual(copiedValues, ['C9M4K2P7'], 'clipboard wrote clean unspaced code');
    assert.ok(h.root.querySelector('[data-email-action="microsoft-code-copy-btn"]') === copyBtnBefore, 'copy receipt updates in place without re-rendering DOM and dropping focus');
    assert.strictEqual(
      copyBtnBefore.textContent,
      copy.render('journal.window.sources.email.microsoft.code.copied')
    );
    const copyLive = h.root.querySelector('[data-code-copy-live="true"]');
    assert.ok(copyLive !== null);
    assert.strictEqual(copyLive.getAttribute('aria-live'), 'polite');
    assert.strictEqual(copyLive.textContent, copy.render('journal.window.sources.email.microsoft.code.copied'));

    // Advance poll timer -> code expires -> 1-click get a new code completes into scanning.
    for (const [id, entry] of [...h.timers.entries()]) { h.timers.delete(id); entry.fn(); }
    await settle();
    assert.ok(h.root.textContent.includes(copy.render('journal.window.sources.email.microsoft.code.expired')));
    const newCodeBtn = h.root.querySelector('[data-email-action="microsoft-code-new"]');
    assert.ok(newCodeBtn !== null);
    newCodeBtn.fire({ type: 'click', preventDefault() {} });
    await settle();
    assert.strictEqual(startCount, 2);
    assert.ok(h.root.textContent.includes('maya.chen@outlook.com'));
    h.handle.dispose();
  });

  await test('One-mailbox switch confirmation gates replace_existing and no_mailbox retries with prompt_select_account', async () => {
    const copy = journalContext({}).JournalI18n;
    const startBodies = [];
    let attemptSeq = 0;
    const h = harness(manifestDir, async ({ url, method, body }) => {
      if (url === '/app/sources/api/email' && method === 'GET') {
        return {
          status: 200,
          body: {
            source: 'email', state: 'on', phase: 'steady',
            provider: 'gmail', auth_mode: 'gmail_api', account: 'maya.chen@gmail.com',
            connected: true, syncing: false,
            gmail_sign_in_offered: true, microsoft_sign_in_offered: true,
            accounting: { sent_total: 20, in_journal: 12, removed_by_owner: 0, outside_choice: 8, left_out: { total: 0 } },
            choice: { range: '6m', types: ['replies'], attachments: 'names', keep_originals: false },
            sync: { last_added_at: null, last_checked_at: null },
            runs: [],
          },
        };
      }
      if (url === '/app/sources/api/email/microsoft/start' && method === 'POST') {
        attemptSeq += 1;
        startBodies.push(body);
        return {
          status: 200,
          body: {
            attempt_id: 'ms-sw-' + attemptSeq,
            mode: 'device_code',
            user_code: 'P8K2M4N6',
            verification_uri: 'https://www.microsoft.com/link',
            verification_uri_complete: null,
            expires_in: 900,
            interval: 5,
          },
        };
      }
      if (url === '/app/sources/api/email/sync' && method === 'POST') {
        return {
          status: 200,
          body: {
            started: true,
            status: {
              source: 'email', state: 'connected', phase: 'steady',
              provider: 'gmail', auth_mode: 'gmail_api', account: 'maya.chen@gmail.com',
              connected: true, syncing: true, microsoft_sign_in_offered: true,
              accounting: { in_journal: 42 },
            },
          },
        };
      }
      if (url === '/app/sources/api/email/microsoft/status/ms-sw-1' && method === 'GET') {
        return {
          status: 200,
          body: { state: 'failed', reason_code: 'no_mailbox', actual_account: 'maya.xbox@gmail.com' },
        };
      }
      if (url === '/app/sources/api/email/microsoft/status/ms-sw-2' && method === 'GET') {
        return {
          status: 200,
          body: {
            state: 'completed',
            snapshot: {
              source: 'email', state: 'connected', phase: 'steady',
              provider: 'microsoft', auth_mode: 'microsoft_graph', account: 'maya.chen@outlook.com',
              connected: true, syncing: false, microsoft_sign_in_offered: true,
              accounting: { in_journal: 42 },
            },
          },
        };
      }
      if (url === '/app/sources/api/email/microsoft/cancel' && method === 'POST') {
        return { status: 200, body: { cancelled: true } };
      }
      throw new Error('unexpected ' + method + ' ' + url);
    });
    await settle();

    // Trigger check-now on steady Gmail first to populate state.noticeText.
    h.root.querySelector('[data-email-action="check-now"]').fire({ type: 'click', preventDefault() {} });
    await settle();
    assert.ok(
      h.root.textContent.includes(copy.render('journal.window.sources.email.steady.check.started')),
      'Gmail check-now banner rendered before switch'
    );

    // Open switch mode from steady Gmail -> verify state-neutral banner -> click short code -> modal gates start.
    const switchAction = h.root.querySelector('[data-email-action="open-switch"]');
    assert.ok(switchAction !== null, 'switch mailbox action shown on steady Gmail when Outlook offered');
    switchAction.fire({ type: 'click', preventDefault() {} });
    await settle();
    assert.ok(h.root.textContent.includes(copy.render('journal.window.sources.email.switch.banner', [['account', 'maya.chen@gmail.com']])));
    const switchUses = h.root.querySelectorAll('[data-email-use]');
    assert.strictEqual(switchUses.length, 1, 'statement of use renders once on the Outlook switch screen');
    assert.strictEqual(switchUses[0].textContent, copy.render('journal.window.sources.email.connect.use.surface'));

    h.root.querySelector('[data-email-action="microsoft-code-connect"]').fire({ type: 'click', preventDefault() {} });
    await settle();
    assert.strictEqual(startBodies.length, 0, 'start not posted before modal confirmation');
    const modal = h.root.querySelector('[data-modal="switch-to-microsoft"]');
    assert.ok(modal !== null, 'Tier 2 switch confirmation modal opens');
    const warning = copy.render('journal.window.sources.email.gmail.signout.warning');
    assert.ok(h.root.querySelector('[data-switch-banner]').textContent.includes(warning));
    assert.ok(modal.textContent.includes(warning));
    assert.ok(modal.textContent.includes(copy.render('journal.window.sources.email.microsoft.switch.modal.title', [['current', 'maya.chen@gmail.com']])));
    assert.ok(modal.textContent.includes(copy.render('journal.window.sources.email.microsoft.switch.modal.change', [['current', 'maya.chen@gmail.com']])));

    // Confirm modal -> sends replace_existing: true -> hits no_mailbox -> retry sends prompt_select_account: true.
    modal.querySelector('[data-modal-confirm="true"]').fire({ type: 'click', preventDefault() {} });
    await settle();
    await settle();
    assert.strictEqual(startBodies.length, 1);
    assert.strictEqual(startBodies[0].replace_existing, true);
    assert.ok(
      h.root.textContent.includes(copy.render('journal.window.sources.email.microsoft.error.no.mailbox.account', [['account', 'maya.xbox@gmail.com']])),
      'no_mailbox error names actual account'
    );

    h.root.querySelector('[data-email-action="microsoft-code-connect"]').fire({ type: 'click', preventDefault() {} });
    await settle();
    h.root.querySelector('[data-modal="switch-to-microsoft"]').querySelector('[data-modal-confirm="true"]').fire({ type: 'click', preventDefault() {} });
    await settle();
    await settle();
    assert.strictEqual(startBodies.length, 2);
    assert.strictEqual(startBodies[1].prompt_select_account, true, 'retry after no_mailbox passes prompt_select_account');
    assert.ok(h.root.textContent.includes('maya.chen@outlook.com'), 'completed switch renders new Outlook mailbox');
    assert.ok(
      !h.root.textContent.includes(copy.render('journal.window.sources.email.steady.check.started')),
      'prior Gmail noticeText is cleared after in-place switch completes'
    );
    h.handle.dispose();
  });

  await test('Microsoft stopped/needed recovery, wrong-account error, steady Outlook, and disconnect consent link', async () => {
    const copy = journalContext({}).JournalI18n;

    // 1. microsoft_sign_in_stopped with offer ON -> no password fallback, no check-now, account_mismatch handled.
    const hStop = harness(manifestDir, async ({ url, method }) => {
      if (url === '/app/sources/api/email' && method === 'GET') {
        return {
          status: 200,
          body: {
            source: 'email', state: 'needs_attention', phase: 'needs_attention',
            provider: 'microsoft', auth_mode: 'microsoft_graph', account: 'maya.chen@outlook.com',
            connected: true, syncing: false, attention_reason: 'microsoft_sign_in_stopped',
            microsoft_sign_in_offered: true,
            sign_in_custody: { tier: 'hardware', mechanism: 'tpm' },
            accounting: { sent_total: 10, in_journal: 8, removed_by_owner: 0, outside_choice: 2, left_out: { total: 0 } },
            runs: [],
          },
        };
      }
      if (url === '/app/sources/api/email/microsoft/start' && method === 'POST') {
        return {
          status: 200,
          body: {
            attempt_id: 'ms-rec-1', mode: 'device_code', user_code: 'Q2W3E4R5',
            verification_uri: 'https://www.microsoft.com/link', expires_in: 900, interval: 5,
          },
        };
      }
      if (url === '/app/sources/api/email/microsoft/status/ms-rec-1' && method === 'GET') {
        return {
          status: 200,
          body: {
            state: 'failed', reason_code: 'account_mismatch',
            expected_account: 'maya.chen@outlook.com', actual_account: 'other@outlook.com',
          },
        };
      }
      throw new Error('unexpected ' + method + ' ' + url);
    });
    await settle();
    assert.ok(hStop.root.textContent.includes(copy.render('journal.window.sources.email.microsoft.stopped.alert')));
    assert.ok(hStop.root.querySelector('[data-email-action="check-now"]') === null, 'check now hidden on stopped');
    assert.ok(hStop.root.querySelector('#email-new-password') === null, 'no password fallback on Outlook stopped');
    hStop.root.querySelector('[data-email-action="microsoft-code-reconnect"]').fire({ type: 'click', preventDefault() {} });
    await settle();
    await settle();
    assert.ok(hStop.root.textContent.includes(copy.render('journal.window.sources.email.microsoft.reconnect.error.account', [
      ['actual', 'other@outlook.com'], ['expected', 'maya.chen@outlook.com'],
    ])));
    hStop.handle.dispose();

    // 2. microsoft_sign_in_needed on a fallback host uses ordinary reconnect (never blames Microsoft).
    const hNeed = harness(manifestDir, async ({ url, method }) => {
      if (url === '/app/sources/api/email' && method === 'GET') {
        return {
          status: 200,
          body: {
            source: 'email', state: 'needs_attention', phase: 'needs_attention',
            provider: 'microsoft', auth_mode: 'microsoft_graph', account: 'maya.chen@outlook.com',
            connected: true, syncing: false, attention_reason: 'microsoft_sign_in_needed',
            microsoft_sign_in_offered: true,
            sign_in_custody: { tier: 'memory_only', mechanism: 'ram', system: 'ubuntu 24.04', platform: 'linux' },
          },
        };
      }
      throw new Error('unexpected ' + method + ' ' + url);
    });
    await settle();
    assert.ok(hNeed.root.textContent.includes(copy.render('journal.window.sources.email.microsoft.needed.alert')));
    hNeed.handle.dispose();

    // 3. Steady Outlook -> disconnect modal carries Microsoft consent link -> disconnected card carries consent link.
    const hSteady = harness(manifestDir, async ({ url, method }) => {
      if (url === '/app/sources/api/email' && method === 'GET') {
        return {
          status: 200,
          body: {
            source: 'email', state: 'on', phase: 'steady',
            provider: 'microsoft', auth_mode: 'microsoft_graph', account: 'maya.chen@outlook.com',
            connected: true, syncing: false, microsoft_sign_in_offered: true,
            accounting: { sent_total: 20, in_journal: 14, removed_by_owner: 0, outside_choice: 6, left_out: { total: 0 } },
            choice: { range: '6m', types: ['replies'], attachments: 'names', keep_originals: false },
            sync: { last_added_at: null, last_checked_at: null },
            runs: [],
          },
        };
      }
      if (url === '/app/sources/api/email' && method === 'DELETE') {
        return {
          status: 200,
          body: {
            status: {
              source: 'email', state: 'off', phase: 'disconnected',
              provider: 'microsoft', auth_mode: 'microsoft_graph', account: 'maya.chen@outlook.com',
              connected: false, syncing: false, microsoft_sign_in_offered: true,
              accounting: { sent_total: 20, in_journal: 14, removed_by_owner: 0, outside_choice: 6, left_out: { total: 0 } },
            },
          },
        };
      }
      throw new Error('unexpected ' + method + ' ' + url);
    });
    await settle();
    assert.ok(hSteady.root.textContent.includes(copy.render('journal.window.sources.email.steady.fact.connected.microsoft')));
    assert.ok(hSteady.root.textContent.includes(copy.render('journal.window.sources.email.steady.fact.connected.microsoft.sub')));
    assert.ok(hSteady.root.textContent.includes(copy.render('journal.window.sources.email.microsoft.steady.boundary1')));
    assert.ok(hSteady.root.querySelector('[data-email-action="toggle-password"]') === null, 'no password button on Outlook steady');

    hSteady.root.querySelector('[data-email-action="disconnect"]').fire({ type: 'click', preventDefault() {} });
    await settle();
    const discModal = hSteady.root.querySelector('[data-modal="disconnect-microsoft"]');
    assert.ok(discModal !== null);
    assert.strictEqual(
      discModal.querySelector('[data-microsoft-consent-link="true"]').getAttribute('href'),
      'https://account.live.com/consent/Manage'
    );
    discModal.querySelector('[data-modal-confirm="true"]').fire({ type: 'click', preventDefault() {} });
    await settle();
    assert.ok(hSteady.root.textContent.includes(copy.render('journal.window.sources.email.microsoft.disconnected.revoke.note')));
    assert.strictEqual(
      hSteady.root.querySelector('[data-microsoft-consent-link="true"]').getAttribute('href'),
      'https://account.live.com/consent/Manage'
    );
    assert.strictEqual(
      hSteady.root.querySelector('[data-email-action="reconnect"]').textContent,
      copy.render('journal.window.sources.email.microsoft.disconnected.reconnect')
    );
    hSteady.handle.dispose();
  });

  await test('Real oauth-broker.js handles Microsoft 409 switch guard, typed start errors, wait-to-code race, and no-password attention guards', async () => {
    const copy = journalContext({}).JournalI18n;

    // 1. Real oauth-broker.js on remote origin (Strategy 4 Device Code):
    //    (a) typed `network` start error aborts cleanly with exactly 1 POST;
    //    (b) `409 mailbox_switch_confirmation_required` aborts cleanly with 1 POST and keeps modal open;
    //    (c) `microsoft_sign_in_unavailable` renders once;
    //    (d) Strategy 4 `onDeviceCode` + `waitForCompletion` completes into scanning!
    const startCalls = [];
    let nextStart = 'network';
    const hReal = harness(manifestDir, async ({ url, method, body }) => {
      if (url === '/app/sources/api/email' && method === 'GET') {
        return {
          status: 200,
          body: {
            source: 'email', state: 'ready_to_set_up', phase: 'not_connected',
            provider: 'gmail', connected: false, syncing: false,
            microsoft_sign_in_offered: true,
            sign_in_custody: { tier: 'os_store', mechanism: 'keychain' },
          },
        };
      }
      if (url === '/app/sources/api/email/microsoft/start' && method === 'POST') {
        startCalls.push(body);
        if (nextStart === 'network') {
          nextStart = '409';
          return { status: 502, body: { reason_code: 'network' } };
        }
        if (nextStart === '409') {
          nextStart = 'ok';
          return {
            status: 409,
            body: {
              reason_code: 'mailbox_switch_confirmation_required',
              current_provider: 'gmail',
              current_account: 'maya.chen@gmail.com',
              current_auth_mode: 'gmail_api',
            },
          };
        }
        return {
          status: 200,
          body: {
            attempt_id: 'ms-s4-1',
            mode: 'device_code',
            user_code: 'W3K9P2L4',
            verification_uri: 'https://www.microsoft.com/link',
            verification_uri_complete: null,
            expires_in: 900,
            interval: 5,
          },
        };
      }
      if (url === '/app/sources/api/email/microsoft/status/ms-s4-1' && method === 'GET') {
        return {
          status: 200,
          body: {
            state: 'completed',
            snapshot: {
              source: 'email', state: 'setting_up', phase: 'scanning',
              provider: 'microsoft', auth_mode: 'microsoft_graph',
              account: 'maya.chen@outlook.com', connected: true, syncing: true,
              microsoft_sign_in_offered: true,
              scan: { checked: 1, total: 5, sent_found: 1 },
            },
          },
        };
      }
      if (url === '/app/sources/api/email/microsoft/cancel' && method === 'POST') {
        return { status: 200, body: { cancelled: true } };
      }
      throw new Error('unexpected ' + method + ' ' + url);
    }, {
      useRealBroker: true,
      location: { pathname: '/app/sources/email', href: 'https://journal.example/app/sources/email', protocol: 'https:', hostname: 'journal.example' },
    });
    await settle();
    hReal.root.querySelector('[data-provider="microsoft"]').fire({ type: 'click', preventDefault() {} });
    await settle();
    assert.ok(hReal.root.textContent.includes(copy.render('journal.window.sources.email.microsoft.fold.storage.osstore')));

    // (a) Real broker handles typed `network` start error in 1 POST without falling through.
    hReal.root.querySelector('[data-email-action="microsoft-connect"]').fire({ type: 'click', preventDefault() {} });
    await settle();
    await settle();
    assert.strictEqual(startCalls.length, 1, 'real broker stops after typed network start error');
    assert.ok(hReal.root.textContent.includes(copy.render('journal.window.sources.email.microsoft.error.network')));

    // (b) Real broker handles 409 switch guard in 1 POST, modal stays open, confirm completes!
    hReal.root.querySelector('[data-email-action="microsoft-connect"]').fire({ type: 'click', preventDefault() {} });
    await settle();
    await settle();
    assert.strictEqual(startCalls.length, 2, 'real broker stops after 409 without redundant starts');
    const modal = hReal.root.querySelector('[data-modal="switch-to-microsoft"]');
    assert.ok(modal !== null, '409 switch modal stays open after real broker exits');
    assert.ok(modal.textContent.includes(copy.render('journal.window.sources.email.gmail.signout.warning')));
    modal.querySelector('[data-modal-confirm="true"]').fire({ type: 'click', preventDefault() {} });
    await settle();
    await settle();
    assert.strictEqual(startCalls.length, 3);
    assert.strictEqual(startCalls[2].replace_existing, true);
    assert.ok(hReal.root.textContent.includes('maya.chen@outlook.com'), 'completed into scanning after 409 confirm');
    hReal.handle.dispose();

    // (c) Direct Strategy 4 completion + single unavailable banner through real oauth-broker.js.
    let s4Calls = 0;
    let s4FailFirst = true;
    const hS4 = harness(manifestDir, async ({ url, method }) => {
      if (url === '/app/sources/api/email' && method === 'GET') {
        return {
          status: 200,
          body: {
            source: 'email', state: 'ready_to_set_up', phase: 'not_connected',
            provider: 'gmail', connected: false, syncing: false,
            microsoft_sign_in_offered: true,
          },
        };
      }
      if (url === '/app/sources/api/email/microsoft/start' && method === 'POST') {
        s4Calls += 1;
        if (s4FailFirst) {
          s4FailFirst = false;
          return { status: 403, body: { reason_code: 'microsoft_sign_in_unavailable' } };
        }
        return {
          status: 200,
          body: {
            attempt_id: 'ms-s4-direct',
            mode: 'device_code',
            user_code: 'K4L8M2N6',
            verification_uri: 'https://www.microsoft.com/link',
            expires_in: 900,
            interval: 5,
          },
        };
      }
      if (url === '/app/sources/api/email/microsoft/status/ms-s4-direct' && method === 'GET') {
        return {
          status: 200,
          body: {
            state: 'completed',
            snapshot: {
              source: 'email', state: 'setting_up', phase: 'scanning',
              provider: 'microsoft', auth_mode: 'microsoft_graph',
              account: 'maya.s4@outlook.com', connected: true, syncing: true,
              microsoft_sign_in_offered: true,
              scan: { checked: 2, total: 6, sent_found: 1 },
            },
          },
        };
      }
      throw new Error('unexpected ' + method + ' ' + url);
    }, {
      useRealBroker: true,
      location: { pathname: '/app/sources/email', href: 'https://journal.example/app/sources/email', protocol: 'https:', hostname: 'journal.example' },
    });
    await settle();
    hS4.root.querySelector('[data-provider="microsoft"]').fire({ type: 'click', preventDefault() {} });
    await settle();
    hS4.root.querySelector('[data-email-action="microsoft-connect"]').fire({ type: 'click', preventDefault() {} });
    await settle();
    await settle();
    assert.strictEqual(s4Calls, 1, 'real broker stops after unavailable in 1 POST');
    const unavailCopy = copy.render('journal.window.sources.email.microsoft.error.unavailable');
    assert.strictEqual(hS4.root.textContent.split(unavailCopy).length - 1, 1, 'unavailable renders once without duplicate banner');
    hS4.handle.dispose();

    // Direct real-broker Strategy 4 onDeviceCode + waitForCompletion happy path.
    const hS4Ok = harness(manifestDir, async ({ url, method }) => {
      if (url === '/app/sources/api/email' && method === 'GET') {
        return {
          status: 200,
          body: {
            source: 'email', state: 'ready_to_set_up', phase: 'not_connected',
            provider: 'gmail', connected: false, syncing: false,
            microsoft_sign_in_offered: true,
          },
        };
      }
      if (url === '/app/sources/api/email/microsoft/start' && method === 'POST') {
        return {
          status: 200,
          body: {
            attempt_id: 'ms-s4-happy',
            mode: 'device_code',
            user_code: 'K4L8M2N6',
            verification_uri: 'https://www.microsoft.com/link',
            expires_in: 900,
            interval: 5,
          },
        };
      }
      if (url === '/app/sources/api/email/microsoft/status/ms-s4-happy' && method === 'GET') {
        return {
          status: 200,
          body: {
            state: 'completed',
            snapshot: {
              source: 'email', state: 'setting_up', phase: 'scanning',
              provider: 'microsoft', auth_mode: 'microsoft_graph',
              account: 'maya.s4@outlook.com', connected: true, syncing: true,
              microsoft_sign_in_offered: true,
              scan: { checked: 2, total: 6, sent_found: 1 },
            },
          },
        };
      }
      throw new Error('unexpected ' + method + ' ' + url);
    }, {
      useRealBroker: true,
      location: { pathname: '/app/sources/email', href: 'https://journal.example/app/sources/email', protocol: 'https:', hostname: 'journal.example' },
    });
    await settle();
    hS4Ok.root.querySelector('[data-provider="microsoft"]').fire({ type: 'click', preventDefault() {} });
    await settle();
    hS4Ok.root.querySelector('[data-email-action="microsoft-connect"]').fire({ type: 'click', preventDefault() {} });
    await settle();
    await settle();
    assert.ok(hS4Ok.root.textContent.includes('maya.s4@outlook.com'), 'real broker Strategy 4 completes end-to-end');
    hS4Ok.handle.dispose();

    // (d) Disconnecting during an active Microsoft reconnect cancels poller and leaves reconnect Outlook enabled.
    let cancelCalls = 0;
    const hDiscActive = harness(manifestDir, async ({ url, method }) => {
      if (url === '/app/sources/api/email' && method === 'GET') {
        return {
          status: 200,
          body: {
            source: 'email', state: 'needs_attention', phase: 'needs_attention',
            provider: 'microsoft', auth_mode: 'microsoft_graph', account: 'maya.chen@outlook.com',
            connected: true, syncing: false, attention_reason: 'microsoft_sign_in_stopped',
            microsoft_sign_in_offered: true,
          },
        };
      }
      if (url === '/app/sources/api/email/microsoft/start' && method === 'POST') {
        return {
          status: 200,
          body: {
            attempt_id: 'ms-rec-active', mode: 'device_code', user_code: 'Z9X8C7V6',
            verification_uri: 'https://www.microsoft.com/link', expires_in: 900, interval: 5,
          },
        };
      }
      if (url === '/app/sources/api/email/microsoft/status/ms-rec-active' && method === 'GET') {
        return { status: 200, body: { state: 'pending', mode: 'device_code', expires_in_remaining: 890 } };
      }
      if (url === '/app/sources/api/email/microsoft/cancel' && method === 'POST') {
        cancelCalls += 1;
        return { status: 200, body: { state: 'cancelled' } };
      }
      if (url === '/app/sources/api/email' && method === 'DELETE') {
        return {
          status: 200,
          body: {
            status: {
              source: 'email', state: 'off', phase: 'disconnected',
              provider: 'microsoft', auth_mode: 'microsoft_graph', account: 'maya.chen@outlook.com',
              connected: false, syncing: false, microsoft_sign_in_offered: true,
              accounting: { sent_total: 10, in_journal: 5, removed_by_owner: 0, outside_choice: 5, left_out: { total: 0 } },
            },
          },
        };
      }
      throw new Error('unexpected ' + method + ' ' + url);
    });
    await settle();
    hDiscActive.root.querySelector('[data-email-action="microsoft-code-reconnect"]').fire({ type: 'click', preventDefault() {} });
    await settle();
    assert.strictEqual(hDiscActive.timers.size, 1, 'reconnect poll active');
    hDiscActive.root.querySelector('[data-email-action="disconnect"]').fire({ type: 'click', preventDefault() {} });
    await settle();
    hDiscActive.root.querySelector('[data-modal="disconnect-microsoft"]').querySelector('[data-modal-confirm="true"]').fire({ type: 'click', preventDefault() {} });
    await settle();
    assert.strictEqual(cancelCalls, 1, 'disconnect cancels active Microsoft reconnect attempt');
    assert.strictEqual(hDiscActive.timers.size, 0, 'no background poll timer left after disconnect');
    hDiscActive.root.querySelector('[data-email-action="reconnect"]').fire({ type: 'click', preventDefault() {} });
    await settle();
    const connectBtn = hDiscActive.root.querySelector('[data-email-action="microsoft-connect"]');
    assert.ok(connectBtn !== null);
    assert.strictEqual(Boolean(connectBtn.disabled), false, 'sign in with Microsoft is enabled after disconnecting an active reconnect');
    hDiscActive.handle.dispose();

    // 2. Switching from active browser/paste waiting (`microsoft-wait-to-code`) keeps the new short code intact.
    const waitStarts = [];
    const hSwitchCode = harness(manifestDir, async ({ url, method, body }) => {
      if (url === '/app/sources/api/email' && method === 'GET') {
        return {
          status: 200,
          body: {
            source: 'email', state: 'ready_to_set_up', phase: 'not_connected',
            provider: 'gmail', connected: false, syncing: false,
            microsoft_sign_in_offered: true,
          },
        };
      }
      if (url === '/app/sources/api/email/microsoft/start' && method === 'POST') {
        waitStarts.push(body);
        if (body.mode === 'browser') {
          return {
            status: 200,
            body: {
              attempt_id: 'ms-br-1',
              mode: 'browser',
              authorize_url: 'https://login.microsoftonline.com/consumers/oauth2/v2.0/authorize?state=1',
              expected_state: '1',
              redirect_uri: 'http://localhost:50000/auth/callback',
              expires_in: 600,
            },
          };
        }
        return {
          status: 200,
          body: {
            attempt_id: 'ms-dc-after-wait',
            mode: 'device_code',
            user_code: 'N2M4P6Q8',
            verification_uri: 'https://www.microsoft.com/link',
            expires_in: 900,
            interval: 5,
          },
        };
      }
      if (url === '/app/sources/api/email/microsoft/status/ms-br-1' && method === 'GET') {
        return { status: 200, body: { state: 'pending', mode: 'browser', expires_in_remaining: 590 } };
      }
      if (url === '/app/sources/api/email/microsoft/status/ms-dc-after-wait' && method === 'GET') {
        return { status: 200, body: { state: 'pending', mode: 'device_code', expires_in_remaining: 880 } };
      }
      if (url === '/app/sources/api/email/microsoft/cancel' && method === 'POST') {
        return { status: 200, body: { state: 'cancelled' } };
      }
      throw new Error('unexpected ' + method + ' ' + url);
    }, {
      oauthBroker: {
        async run(opts) {
          const started = await opts.start({ redirectUri: null });
          const paste = await opts.onPasteFallback(started);
          return { ok: false, strategy: 'paste_url', outcome: paste && paste.outcome };
        },
        cancelActive() {},
      },
    });
    await settle();
    hSwitchCode.root.querySelector('[data-provider="microsoft"]').fire({ type: 'click', preventDefault() {} });
    await settle();
    hSwitchCode.root.querySelector('[data-email-action="microsoft-connect"]').fire({ type: 'click', preventDefault() {} });
    await settle();
    const toCodeBtn = hSwitchCode.root.querySelector('[data-email-action="microsoft-wait-to-code"]');
    assert.ok(toCodeBtn !== null, 'browser waiting renders switch-to-short-code link');
    toCodeBtn.fire({ type: 'click', preventDefault() {} });
    await settle();
    await settle();
    assert.strictEqual(waitStarts.length, 2);
    assert.strictEqual(waitStarts[1].mode, 'device_code');
    assert.ok(hSwitchCode.root.querySelector('[data-microsoft-device-code="true"]') !== null, 'superseded browser sign-in cancellation does not wipe active short-code card');
    hSwitchCode.handle.dispose();

    // 3. Microsoft mailbox in needs_attention with null or auth_failed never renders password fallback.
    for (const reason of [null, 'auth_failed']) {
      const hNoPw = harness(manifestDir, async ({ url, method }) => {
        if (url === '/app/sources/api/email' && method === 'GET') {
          return {
            status: 200,
            body: {
              source: 'email', state: 'needs_attention', phase: 'needs_attention',
              provider: 'microsoft', auth_mode: 'microsoft_graph', account: 'maya.chen@outlook.com',
              connected: true, syncing: false, attention_reason: reason,
              microsoft_sign_in_offered: true,
            },
          };
        }
        throw new Error('unexpected ' + method + ' ' + url);
      });
      await settle();
      assert.ok(hNoPw.root.querySelector('#email-new-password') === null, 'no password box for Microsoft reason=' + reason);
      assert.ok(hNoPw.root.querySelector('[data-email-action="open-switch"]') !== null, 'switch mailbox available on attention');
      hNoPw.handle.dispose();
    }

    // 4. Steady Microsoft mailbox without auth_mode never renders update-password;
    // switchMode hides Gmail/IMAP provider radios and sets prompt_select_account when switching from Outlook.
    const msSwitchStarts = [];
    const hMsSteady = harness(manifestDir, async ({ url, method, body }) => {
      if (url === '/app/sources/api/email' && method === 'GET') {
        return {
          status: 200,
          body: {
            source: 'email', state: 'connected', phase: 'steady',
            provider: 'microsoft', auth_mode: null, account: 'maya.chen@outlook.com',
            connected: true, syncing: false, microsoft_sign_in_offered: true,
            accounting: { in_journal: 5 },
          },
        };
      }
      if (url === '/app/sources/api/email/microsoft/start' && method === 'POST') {
        msSwitchStarts.push(body);
        return {
          status: 200,
          body: {
            attempt_id: 'ms-sw-out-1', mode: 'browser',
            authorize_url: 'https://login.microsoftonline.com/consumers/oauth2/v2.0/authorize?state=s',
            expected_state: 's', redirect_uri: 'http://localhost:50000/auth/callback', expires_in: 600,
          },
        };
      }
      if (url === '/app/sources/api/email/microsoft/cancel' && method === 'POST') {
        return { status: 200, body: { state: 'cancelled' } };
      }
      throw new Error('unexpected ' + method + ' ' + url);
    }, {
      oauthBroker: {
        async run(opts) {
          await opts.start({ redirectUri: 'http://localhost:50000/auth/callback' });
          return { ok: false, strategy: 'native_broker', outcome: 'cancelled', reason: null };
        },
        cancelActive() {},
      },
    });
    await settle();
    assert.ok(hMsSteady.root.querySelector('[data-email-action="toggle-password"]') === null, 'steady Microsoft never renders update-password');
    hMsSteady.root.querySelector('[data-email-action="open-switch"]').fire({ type: 'click', preventDefault() {} });
    await settle();
    assert.ok(hMsSteady.root.querySelector('[data-provider="gmail"]') === null, 'switchMode hides Gmail provider radio');
    assert.ok(hMsSteady.root.querySelector('[data-provider="imap"]') === null, 'switchMode hides IMAP provider radio');
    assert.ok(hMsSteady.root.querySelector('[data-email-action="gmail-connect"]') === null, 'switchMode cannot trigger unconfirmed Gmail connect');
    hMsSteady.root.querySelector('[data-email-action="microsoft-connect"]').fire({ type: 'click', preventDefault() {} });
    await settle();
    assert.strictEqual(msSwitchStarts.length, 0, 'no start before switch modal confirmation');
    hMsSteady.root.querySelector('[data-modal="switch-to-microsoft"]').querySelector('[data-modal-confirm="true"]').fire({ type: 'click', preventDefault() {} });
    await settle();
    assert.strictEqual(msSwitchStarts.length, 1);
    assert.strictEqual(msSwitchStarts[0].replace_existing, true);
    assert.strictEqual(msSwitchStarts[0].prompt_select_account, true, 'switching from Outlook prompts account picker');
    hMsSteady.handle.dispose();

    // 5. Native-broker cancellation (even with a diagnostic reason) releases server attempt lock
    //    via POST /microsoft/cancel and surfaces no error banner.
    const nativeCancels = [];
    const hNativeCancel = harness(manifestDir, async ({ url, method, body }) => {
      if (url === '/app/sources/api/email' && method === 'GET') {
        return {
          status: 200,
          body: { source: 'email', state: 'not_connected', phase: 'not_connected', microsoft_sign_in_offered: true },
        };
      }
      if (url === '/app/sources/api/email/microsoft/start' && method === 'POST') {
        return {
          status: 200,
          body: {
            attempt_id: 'ms-native-1', mode: 'browser',
            authorize_url: 'https://login.microsoftonline.com/consumers/oauth2/v2.0/authorize?state=n',
            expected_state: 'n', redirect_uri: 'solstone://oauth/callback', expires_in: 600,
          },
        };
      }
      if (url === '/app/sources/api/email/microsoft/cancel' && method === 'POST') {
        nativeCancels.push(body);
        return { status: 200, body: { state: 'cancelled' } };
      }
      throw new Error('unexpected ' + method + ' ' + url);
    }, {
      oauthBroker: {
        async run(opts) {
          await opts.start({ redirectUri: 'solstone://oauth/callback' });
          return { ok: false, strategy: 'native_broker', outcome: 'cancelled', reason: 'user_cancelled' };
        },
        cancelActive() {},
      },
    });
    await settle();
    hNativeCancel.root.querySelector('[data-provider="microsoft"]').fire({ type: 'click', preventDefault() {} });
    await settle();
    hNativeCancel.root.querySelector('[data-email-action="microsoft-connect"]').fire({ type: 'click', preventDefault() {} });
    await settle();
    assert.deepStrictEqual(nativeCancels, [{ attempt_id: 'ms-native-1' }], 'native_broker cancel releases server attempt');
    assert.ok(hNativeCancel.root.querySelector('.ss-alert.err') === null, 'owner cancel renders no error banner');
    hNativeCancel.handle.dispose();

    // 6. Native-broker timeout releases server attempt lock and surfaces expired copy (not exchange_failed).
    const timeoutCancels = [];
    const hNativeTimeout = harness(manifestDir, async ({ url, method, body }) => {
      if (url === '/app/sources/api/email' && method === 'GET') {
        return {
          status: 200,
          body: { source: 'email', state: 'not_connected', phase: 'not_connected', microsoft_sign_in_offered: true },
        };
      }
      if (url === '/app/sources/api/email/microsoft/start' && method === 'POST') {
        return {
          status: 200,
          body: {
            attempt_id: 'ms-native-to-1', mode: 'browser',
            authorize_url: 'https://login.microsoftonline.com/consumers/oauth2/v2.0/authorize?state=t',
            expected_state: 't', redirect_uri: 'solstone://oauth/callback', expires_in: 600,
          },
        };
      }
      if (url === '/app/sources/api/email/microsoft/cancel' && method === 'POST') {
        timeoutCancels.push(body);
        return { status: 200, body: { state: 'cancelled' } };
      }
      throw new Error('unexpected ' + method + ' ' + url);
    }, {
      oauthBroker: {
        async run(opts) {
          await opts.start({ redirectUri: 'solstone://oauth/callback' });
          return { ok: false, strategy: 'native_broker', outcome: 'timeout', reason: null };
        },
        cancelActive() {},
      },
    });
    await settle();
    hNativeTimeout.root.querySelector('[data-provider="microsoft"]').fire({ type: 'click', preventDefault() {} });
    await settle();
    hNativeTimeout.root.querySelector('[data-email-action="microsoft-connect"]').fire({ type: 'click', preventDefault() {} });
    await settle();
    assert.deepStrictEqual(timeoutCancels, [{ attempt_id: 'ms-native-to-1' }], 'native_broker timeout releases server attempt');
    assert.ok(
      hNativeTimeout.root.textContent.includes(copy.render('journal.window.sources.email.microsoft.error.expired')),
      'native_broker timeout surfaces expired error copy'
    );
    hNativeTimeout.handle.dispose();

    // 7. Terminal paste-back error survives an in-flight /status poll resolving afterward.
    let resolveInFlightPoll = null;
    const hPasteRace = harness(manifestDir, async ({ url, method }) => {
      if (url === '/app/sources/api/email' && method === 'GET') {
        return {
          status: 200,
          body: { source: 'email', state: 'not_connected', phase: 'not_connected', microsoft_sign_in_offered: true },
        };
      }
      if (url === '/app/sources/api/email/microsoft/start' && method === 'POST') {
        return {
          status: 200,
          body: {
            attempt_id: 'ms-paste-race-1', mode: 'browser',
            authorize_url: 'https://login.microsoftonline.com/consumers/oauth2/v2.0/authorize?state=r',
            expected_state: 'r', redirect_uri: 'http://localhost:50000/auth/callback', expires_in: 600,
          },
        };
      }
      if (url === '/app/sources/api/email/microsoft/status/ms-paste-race-1' && method === 'GET') {
        return new Promise((resolve) => { resolveInFlightPoll = resolve; });
      }
      if (url === '/app/sources/api/email/microsoft/finish/ms-paste-race-1' && method === 'POST') {
        return { status: 400, body: { reason_code: 'no_mailbox' } };
      }
      throw new Error('unexpected ' + method + ' ' + url);
    }, {
      oauthBroker: {
        async run(opts) {
          const started = await opts.start({ redirectUri: null });
          const res = await opts.waitForCompletion({ attemptId: started.attemptId, strategy: 'journal_loopback' });
          return { ok: Boolean(res && res.ok), strategy: 'journal_loopback', result: res };
        },
        cancelActive() {},
      },
    });
    await settle();
    hPasteRace.root.querySelector('[data-provider="microsoft"]').fire({ type: 'click', preventDefault() {} });
    await settle();
    hPasteRace.root.querySelector('[data-email-action="microsoft-connect"]').fire({ type: 'click', preventDefault() {} });
    await settle();
    assert.strictEqual(typeof resolveInFlightPoll, 'function', 'status poll is in flight while paste form is available');
    const pasteInput = hPasteRace.root.querySelector('#email-oauth-callback-url');
    pasteInput.value = 'http://localhost:50000/auth/callback?code=abc&state=r';
    pasteInput.fire({ type: 'input', target: pasteInput });
    hPasteRace.root.querySelector('[data-email-action="oauth-paste-submit"]').fire({ type: 'click', preventDefault() {} });
    await settle();
    assert.ok(
      hPasteRace.root.textContent.includes(copy.render('journal.window.sources.email.microsoft.error.no.mailbox')),
      'terminal paste-back error renders immediately'
    );
    // Now resolve the trailing in-flight /status poll — it must NOT wipe state.oauthError.
    resolveInFlightPoll({ status: 200, body: { state: 'pending', mode: 'browser', expires_in_remaining: 580 } });
    await settle();
    assert.ok(
      hPasteRace.root.textContent.includes(copy.render('journal.window.sources.email.microsoft.error.no.mailbox')),
      'trailing in-flight status poll does not erase terminal paste-back error'
    );
    hPasteRace.handle.dispose();

    // 8. Real oauth-broker.js Step 1 invalid_redirect_uri falls through to Step 4 device_code.
    const fallbackStarts = [];
    const hFallback = harness(manifestDir, async ({ url, method, body }) => {
      if (url === '/app/sources/api/email' && method === 'GET') {
        return {
          status: 200,
          body: { source: 'email', state: 'not_connected', phase: 'not_connected', microsoft_sign_in_offered: true },
        };
      }
      if (url === '/app/sources/api/email/microsoft/start' && method === 'POST') {
        fallbackStarts.push(body);
        if (body.mode === 'browser' && body.broker_redirect_uri) {
          return { status: 400, body: { reason_code: 'invalid_redirect_uri' } };
        }
        if (body.mode === 'device_code') {
          return {
            status: 200,
            body: {
              attempt_id: 'ms-fb-dc-1', mode: 'device_code', user_code: 'B2C3D4E5',
              verification_uri: 'https://www.microsoft.com/link', expires_in: 900, interval: 5,
            },
          };
        }
        return { status: 400, body: { reason_code: 'exchange_failed' } };
      }
      if (url === '/app/sources/api/email/microsoft/status/ms-fb-dc-1' && method === 'GET') {
        return { status: 200, body: { state: 'pending', mode: 'device_code', expires_in_remaining: 895 } };
      }
      throw new Error('unexpected ' + method + ' ' + url);
    }, {
      useRealBroker: true,
      winExtras: {
        solstoneAuthContract: {
          version: 2,
          capability: 'solstoneNativeAuth',
          prepare: 'prepare',
          prepared: 'prepared',
          authorize: 'authorize',
          result: 'result',
          cancel: 'cancel',
          unsupported: 'unsupported',
        },
        solstoneNativeAuth: {
          version: 2,
          types: ['prepare', 'authorize', 'cancel'],
          async send(msg) {
            if (msg.type === 'prepare') {
              return {
                id: msg.id,
                type: 'prepared',
                outcome: 'ready',
                mode: 'custom_scheme',
                session_id: 'sess-1',
                redirect_uri: 'solstone://oauth/callback',
              };
            }
            return { id: msg.id, type: 'cancelled' };
          },
        },
      },
    });
    await settle();
    hFallback.root.querySelector('[data-provider="microsoft"]').fire({ type: 'click', preventDefault() {} });
    await settle();
    hFallback.root.querySelector('[data-email-action="microsoft-connect"]').fire({ type: 'click', preventDefault() {} });
    await settle();
    await settle();
    assert.strictEqual(fallbackStarts.length, 2, 'Step 1 invalid_redirect_uri advances to Step 4 device_code');
    assert.strictEqual(fallbackStarts[0].mode, 'browser');
    assert.strictEqual(fallbackStarts[0].broker_redirect_uri, 'solstone://oauth/callback');
    assert.strictEqual(fallbackStarts[1].mode, 'device_code');
    assert.ok(hFallback.root.querySelector('[data-microsoft-device-code="true"]') !== null, 'short-code card renders after native_broker invalid_redirect_uri fallback');
    hFallback.handle.dispose();
  });

  await test('initial steady load with syncing=true polls until settled, shows checking state, and refreshes shell badges', async () => {
    const copy = journalContext({}).JournalI18n;
    let gets = 0;
    const h = harness(manifestDir, async ({ url, method }) => {
      if (url === '/app/sources/api/email' && method === 'GET') {
        gets += 1;
        if (gets === 1) {
          return {
            status: 200,
            body: {
              source: 'email', state: 'on', phase: 'steady',
              provider: 'gmail', auth_mode: 'gmail_api', account: 'maya.chen@gmail.com',
              connected: true, syncing: true,
              accounting: { sent_total: 10, in_journal: 0, removed_by_owner: 0, outside_choice: 7, left_out: { total: 0 } },
              choice: { range: '30d', types: ['replies', 'new_messages'], attachments: 'names', keep_originals: false },
              sync: { last_added_at: null, last_checked_at: null },
              runs: [],
            },
          };
        }
        return {
          status: 200,
          body: {
            source: 'email', state: 'on', phase: 'steady',
            provider: 'gmail', auth_mode: 'gmail_api', account: 'maya.chen@gmail.com',
            connected: true, syncing: false,
            accounting: { sent_total: 10, in_journal: 3, removed_by_owner: 0, outside_choice: 7, left_out: { total: 0 } },
            choice: { range: '30d', types: ['replies', 'new_messages'], attachments: 'names', keep_originals: false },
            sync: { last_added_at: iso(NOW - 5 * 1000), last_checked_at: iso(NOW - 2 * 1000) },
            runs: [{ id: 'run-1', synced_at: iso(NOW - 5 * 1000), range_label: '30d', messages: 3, live_messages: 3 }],
          },
        };
      }
      throw new Error('unexpected ' + method + ' ' + url);
    });
    await settle();

    assert.strictEqual(h.timers.size, 1, 'initial syncing=true arms a poll timer');
    assert.ok(h.root.textContent.includes(copy.render('journal.window.sources.email.steady.check.started')));
    assert.ok(h.root.textContent.includes(copy.render('journal.window.settings.granola.checking.now')));
    const checkBtn = h.root.querySelector('[data-email-action="check-now"]');
    assert.strictEqual(checkBtn.textContent, copy.render('journal.window.settings.settings.feedback.checking'));
    assert.strictEqual(checkBtn.disabled, true);
    assert.strictEqual(checkBtn.getAttribute('aria-busy'), 'true');
    assert.strictEqual(h.dispatchedEvents.filter((e) => e === 'sol:refresh-shell-badges').length, 0);

    await h.firePollTimer();
    assert.strictEqual(h.timers.size, 0, 'polling stops once syncing returns to false');
    assert.ok(!h.root.textContent.includes(copy.render('journal.window.sources.email.steady.check.started')), 'checking notice clears when sync finishes');
    assert.ok(!h.root.textContent.includes(copy.render('journal.window.settings.granola.checking.now')), 'checking now clears when sync finishes');
    assert.strictEqual(h.root.querySelector('[data-fact="in_journal"]').textContent.includes('3'), true, 'in_journal updates automatically');
    assert.ok(h.root.querySelector('[data-past-syncs="true"]') !== null, 'past syncs fold renders after completion');
    const checkBtnAfter = h.root.querySelector('[data-email-action="check-now"]');
    assert.strictEqual(checkBtnAfter.textContent, copy.render('journal.window.sources.email.steady.action.check'));
    assert.strictEqual(checkBtnAfter.disabled, false);
    assert.ok(checkBtnAfter.getAttribute('aria-busy') === null);
    assert.strictEqual(h.dispatchedEvents.filter((e) => e === 'sol:refresh-shell-badges').length, 1, 'badge refresh fires on sync completion');
    h.handle.dispose();
  });

  await test('POST /choice returning steady with syncing=true polls until counts, timestamps, and past syncs appear', async () => {
    const copy = journalContext({}).JournalI18n;
    let pollStep = 0;
    const h = harness(manifestDir, async ({ url, method }) => {
      if (url === '/app/sources/api/email' && method === 'GET') {
        pollStep += 1;
        if (pollStep === 1) {
          return {
            status: 200,
            body: {
              source: 'email', state: 'setting_up', phase: 'awaiting_choice',
              provider: 'microsoft', auth_mode: 'microsoft_graph', account: 'maya.chen@outlook.com',
              connected: true, syncing: false, microsoft_sign_in_offered: true,
              scan: { complete: true, checked: 10, total: 10, sent_found: 5, eligible_sent: 5, earliest_month: 'november 2026' },
              accounting: { sent_total: 5, in_journal: 0, removed_by_owner: 0, outside_choice: 5, left_out: { total: 0 } },
              sync: { last_added_at: null, last_checked_at: null },
              runs: [],
            },
          };
        }
        return {
          status: 200,
          body: {
            source: 'email', state: 'on', phase: 'steady',
            provider: 'microsoft', auth_mode: 'microsoft_graph', account: 'maya.chen@outlook.com',
            connected: true, syncing: false, microsoft_sign_in_offered: true,
            accounting: { sent_total: 5, in_journal: 3, removed_by_owner: 0, outside_choice: 2, left_out: { total: 0 } },
            choice: { range: '30d', types: ['replies', 'new_messages', 'forwards'], attachments: 'names', keep_originals: false },
            sync: { last_added_at: iso(NOW - 3 * 1000), last_checked_at: iso(NOW - 2 * 1000) },
            runs: [{ id: 'ms-run-1', synced_at: iso(NOW - 3 * 1000), range_label: '30d', messages: 3, live_messages: 3 }],
          },
        };
      }
      if (url.startsWith('/app/sources/api/email/choice-preview') && method === 'GET') {
        return {
          status: 200,
          body: {
            selected_messages: 3, delta_messages: 3, ranges: { '30d': 3, '6m': 5, '1y': 5, all: 5, none: 0 },
            earliest_month: 'november 2026',
            left_out: { total: 0 },
          },
        };
      }
      if (url === '/app/sources/api/email/choice' && method === 'POST') {
        return {
          status: 200,
          body: {
            success: true,
            status: {
              source: 'email', state: 'on', phase: 'steady',
              provider: 'microsoft', auth_mode: 'microsoft_graph', account: 'maya.chen@outlook.com',
              connected: true, syncing: true, microsoft_sign_in_offered: true,
              accounting: { sent_total: 5, in_journal: 0, removed_by_owner: 0, outside_choice: 2, left_out: { total: 0 } },
              choice: { range: '30d', types: ['replies', 'new_messages', 'forwards'], attachments: 'names', keep_originals: false },
              sync: { last_added_at: null, last_checked_at: null },
              runs: [],
            },
          },
        };
      }
      throw new Error('unexpected ' + method + ' ' + url);
    });
    await settle();

    h.root.querySelector('[data-email-action="confirm-choice"]').click();
    await settle();
    assert.strictEqual(h.timers.size, 1, 'choice sync arms poll timer');
    assert.ok(h.root.textContent.includes(copy.render('journal.window.sources.email.microsoft.steady.check.started')));
    assert.strictEqual(h.root.querySelector('[data-fact="in_journal"]').textContent.includes('0'), true);
    assert.ok(h.root.textContent.includes(copy.render('journal.window.settings.granola.checking.now')));

    await h.firePollTimer();
    assert.strictEqual(h.timers.size, 0);
    assert.strictEqual(h.root.querySelector('[data-fact="in_journal"]').textContent.includes('3'), true);
    assert.ok(!h.root.textContent.includes(copy.render('journal.window.sources.email.microsoft.steady.check.started')));
    assert.ok(h.root.querySelector('[data-past-syncs="true"]') !== null);
    assert.strictEqual(h.dispatchedEvents.filter((e) => e === 'sol:refresh-shell-badges').length, 1);
    h.handle.dispose();
  });

  await test('POST /sync covers Gmail/Outlook/IMAP check-now lifecycle, 0-new settle, already-settled response, attention fault, and duplicate-click guard', async () => {
    const copy = journalContext({}).JournalI18n;
    // 1. IMAP check-now with 0 new messages + in-flight duplicate-click guard.
    let syncPosts = 0;
    let resolveSyncPost = null;
    let imapPolls = 0;
    const hImap = harness(manifestDir, async ({ url, method }) => {
      if (url === '/app/sources/api/email' && method === 'GET') {
        imapPolls += 1;
        return {
          status: 200,
          body: {
            source: 'email', state: 'on', phase: 'steady',
            provider: 'imap', auth_mode: 'password', account: 'maya@fastmail.com', host: 'imap.fastmail.com',
            connected: true, syncing: false,
            accounting: { sent_total: 10, in_journal: 4, removed_by_owner: 0, outside_choice: 6, left_out: { total: 0 } },
            choice: { range: '30d', types: ['replies'], attachments: 'names', keep_originals: false },
            sync: { last_added_at: iso(NOW - 60 * MIN), last_checked_at: iso(NOW - (imapPolls === 1 ? 30 * MIN : 0)) },
            runs: [],
          },
        };
      }
      if (url === '/app/sources/api/email/sync' && method === 'POST') {
        syncPosts += 1;
        return new Promise((resolve) => {
          resolveSyncPost = () => resolve({
            status: 200,
            body: {
              started: true,
              status: {
                source: 'email', state: 'on', phase: 'steady',
                provider: 'imap', auth_mode: 'password', account: 'maya@fastmail.com', host: 'imap.fastmail.com',
                connected: true, syncing: true,
                accounting: { sent_total: 10, in_journal: 4, removed_by_owner: 0, outside_choice: 6, left_out: { total: 0 } },
                choice: { range: '30d', types: ['replies'], attachments: 'names', keep_originals: false },
                sync: { last_added_at: iso(NOW - 60 * MIN), last_checked_at: iso(NOW - 30 * MIN) },
                runs: [],
              },
            },
          });
        });
      }
      throw new Error('unexpected ' + method + ' ' + url);
    });
    await settle();

    const firstCheckBtn = hImap.root.querySelector('[data-email-action="check-now"]');
    firstCheckBtn.fire({ type: 'click', preventDefault() {} });
    await flush();
    // Clicking again while POST /sync is in flight must not emit a duplicate POST.
    const busyCheckBtn = hImap.root.querySelector('[data-email-action="check-now"]');
    assert.strictEqual(busyCheckBtn.disabled, true);
    assert.strictEqual(busyCheckBtn.getAttribute('aria-busy'), 'true');
    assert.strictEqual(busyCheckBtn.textContent, copy.render('journal.window.settings.settings.feedback.checking'));
    busyCheckBtn.fire({ type: 'click', preventDefault() {} });
    await flush();
    assert.strictEqual(syncPosts, 1, 'in-flight POST /sync ignores duplicate clicks');

    resolveSyncPost();
    await settle();
    assert.ok(hImap.root.textContent.includes(copy.render('journal.window.sources.email.imap.steady.check.started')));
    // Clicking again while syncing=true must not emit a duplicate POST.
    hImap.root.querySelector('[data-email-action="check-now"]').fire({ type: 'click', preventDefault() {} });
    await flush();
    assert.strictEqual(syncPosts, 1, 'syncing=true ignores duplicate check-now clicks');

    await hImap.firePollTimer();
    assert.strictEqual(hImap.timers.size, 0);
    assert.ok(!hImap.root.textContent.includes(copy.render('journal.window.sources.email.imap.steady.check.started')), 'IMAP checking notice clears on 0-new-messages completion');
    assert.strictEqual(hImap.root.querySelector('[data-email-action="check-now"]').disabled, false);
    hImap.handle.dispose();

    // 2. Already-settled POST /sync (syncing: false) leaves no stuck checking notice.
    const hFast = harness(manifestDir, async ({ url, method }) => {
      if (url === '/app/sources/api/email' && method === 'GET') {
        return {
          status: 200,
          body: {
            source: 'email', state: 'on', phase: 'steady',
            provider: 'gmail', auth_mode: 'gmail_api', account: 'maya.chen@gmail.com',
            connected: true, syncing: false,
            accounting: { sent_total: 10, in_journal: 4, removed_by_owner: 0, outside_choice: 6, left_out: { total: 0 } },
            choice: { range: '30d', types: ['replies'], attachments: 'names', keep_originals: false },
            sync: { last_added_at: null, last_checked_at: iso(NOW - 30 * MIN) },
            runs: [],
          },
        };
      }
      if (url === '/app/sources/api/email/sync' && method === 'POST') {
        return {
          status: 200,
          body: {
            started: true,
            status: {
              source: 'email', state: 'on', phase: 'steady',
              provider: 'gmail', auth_mode: 'gmail_api', account: 'maya.chen@gmail.com',
              connected: true, syncing: false,
              accounting: { sent_total: 10, in_journal: 5, removed_by_owner: 0, outside_choice: 5, left_out: { total: 0 } },
              choice: { range: '30d', types: ['replies'], attachments: 'names', keep_originals: false },
              sync: { last_added_at: iso(NOW), last_checked_at: iso(NOW) },
              runs: [],
            },
          },
        };
      }
      throw new Error('unexpected ' + method + ' ' + url);
    });
    await settle();
    hFast.root.querySelector('[data-email-action="check-now"]').click();
    await settle();
    assert.strictEqual(hFast.timers.size, 0);
    assert.ok(!hFast.root.textContent.includes(copy.render('journal.window.sources.email.steady.check.started')), 'already-settled sync does not stick a checking notice');
    assert.strictEqual(hFast.root.querySelector('[data-fact="in_journal"]').textContent.includes('5'), true);
    hFast.handle.dispose();

    // 3. Check-now polling into needs_attention surfaces fault and fires badge refresh.
    let faultPolls = 0;
    const hFault = harness(manifestDir, async ({ url, method }) => {
      if (url === '/app/sources/api/email' && method === 'GET') {
        faultPolls += 1;
        if (faultPolls === 1) {
          return {
            status: 200,
            body: {
              source: 'email', state: 'on', phase: 'steady',
              provider: 'gmail', auth_mode: 'gmail_api', account: 'maya.chen@gmail.com',
              connected: true, syncing: false,
              accounting: { sent_total: 10, in_journal: 4, removed_by_owner: 0, outside_choice: 6, left_out: { total: 0 } },
              choice: { range: '30d', types: ['replies'], attachments: 'names', keep_originals: false },
              sync: { last_added_at: null, last_checked_at: iso(NOW - 30 * MIN) },
              runs: [],
            },
          };
        }
        return {
          status: 200,
          body: {
            source: 'email', state: 'needs_attention', phase: 'needs_attention',
            provider: 'gmail', auth_mode: 'gmail_api', account: 'maya.chen@gmail.com',
            connected: true, syncing: false, attention_reason: 'unreachable',
          },
        };
      }
      if (url === '/app/sources/api/email/sync' && method === 'POST') {
        return {
          status: 200,
          body: {
            started: true,
            status: {
              source: 'email', state: 'on', phase: 'steady',
              provider: 'gmail', auth_mode: 'gmail_api', account: 'maya.chen@gmail.com',
              connected: true, syncing: true,
              accounting: { sent_total: 10, in_journal: 4, removed_by_owner: 0, outside_choice: 6, left_out: { total: 0 } },
              choice: { range: '30d', types: ['replies'], attachments: 'names', keep_originals: false },
              sync: { last_added_at: null, last_checked_at: iso(NOW - 30 * MIN) },
              runs: [],
            },
          },
        };
      }
      throw new Error('unexpected ' + method + ' ' + url);
    });
    await settle();
    hFault.root.querySelector('[data-email-action="check-now"]').click();
    await settle();
    await hFault.firePollTimer();
    assert.strictEqual(hFault.timers.size, 0);
    assert.ok(hFault.root.querySelector('[data-email-action="retry-sync"]') !== null, 'fault switches steady screen to needs_attention');
    assert.ok(!hFault.root.textContent.includes(copy.render('journal.window.sources.email.steady.check.started')));
    assert.strictEqual(hFault.dispatchedEvents.filter((e) => e === 'sol:refresh-shell-badges').length, 1);
    hFault.handle.dispose();
  });

  await test('needs_attention retry-sync polls across re-failure and recovery, and PUT /password polls while keeping saved receipt', async () => {
    const copy = journalContext({}).JournalI18n;
    // 1. Retryable needs_attention -> re-failure with same reason clears checking -> retry -> recovery to steady.
    let retryPosts = 0;
    const hRetry = harness(manifestDir, async ({ url, method }) => {
      if (url === '/app/sources/api/email' && method === 'GET') {
        if (retryPosts < 2) {
          return {
            status: 200,
            body: {
              source: 'email', state: 'needs_attention', phase: 'needs_attention',
              provider: 'microsoft', auth_mode: 'microsoft_graph', account: 'maya.chen@outlook.com',
              connected: true, syncing: false, attention_reason: 'unreachable',
            },
          };
        }
        return {
          status: 200,
          body: {
            source: 'email', state: 'on', phase: 'steady',
            provider: 'microsoft', auth_mode: 'microsoft_graph', account: 'maya.chen@outlook.com',
            connected: true, syncing: false,
            accounting: { sent_total: 5, in_journal: 5, removed_by_owner: 0, outside_choice: 0, left_out: { total: 0 } },
            choice: { range: '30d', types: ['replies'], attachments: 'names', keep_originals: false },
            sync: { last_added_at: iso(NOW), last_checked_at: iso(NOW) },
            runs: [],
          },
        };
      }
      if (url === '/app/sources/api/email/sync' && method === 'POST') {
        retryPosts += 1;
        return {
          status: 200,
          body: {
            started: true,
            status: {
              source: 'email', state: 'needs_attention', phase: 'needs_attention',
              provider: 'microsoft', auth_mode: 'microsoft_graph', account: 'maya.chen@outlook.com',
              connected: true, syncing: true, attention_reason: 'unreachable',
            },
          },
        };
      }
      throw new Error('unexpected ' + method + ' ' + url);
    });
    await settle();
    hRetry.root.querySelector('[data-email-action="retry-sync"]').click();
    await settle();
    assert.strictEqual(hRetry.timers.size, 1);
    assert.ok(hRetry.root.textContent.includes(copy.render('journal.window.sources.email.microsoft.steady.check.started')));
    const retryBusy = hRetry.root.querySelector('[data-email-action="retry-sync"]');
    assert.strictEqual(retryBusy.disabled, true);
    assert.strictEqual(retryBusy.getAttribute('aria-busy'), 'true');
    assert.strictEqual(retryBusy.textContent, copy.render('journal.window.settings.settings.feedback.checking'));
    // Duplicate click ignored while syncing=true.
    retryBusy.fire({ type: 'click', preventDefault() {} });
    await flush();
    assert.strictEqual(retryPosts, 1);

    // First poll settles back to needs_attention with the same reason.
    await hRetry.firePollTimer();
    assert.strictEqual(hRetry.timers.size, 0);
    assert.ok(!hRetry.root.textContent.includes(copy.render('journal.window.sources.email.microsoft.steady.check.started')));
    const retryAfterFail = hRetry.root.querySelector('[data-email-action="retry-sync"]');
    assert.strictEqual(retryAfterFail.disabled, false);
    assert.strictEqual(retryAfterFail.textContent, copy.render('journal.window.sources.selective.action.try.again'));

    // Second retry recovers to steady.
    retryAfterFail.click();
    await settle();
    await hRetry.firePollTimer();
    assert.strictEqual(hRetry.timers.size, 0);
    assert.ok(hRetry.root.querySelector('[data-email-action="check-now"]') !== null, 'recovered to steady screen');
    hRetry.handle.dispose();

    // 2. PUT /password returning syncing=true polls while showing saved receipt + checking, then keeps saved receipt.
    let pwPolls = 0;
    const hPw = harness(manifestDir, async ({ url, method }) => {
      if (url === '/app/sources/api/email' && method === 'GET') {
        pwPolls += 1;
        if (pwPolls === 1) {
          return {
            status: 200,
            body: {
              source: 'email', state: 'needs_attention', phase: 'needs_attention',
              provider: 'gmail', auth_mode: 'password', account: 'maya.chen@gmail.com',
              connected: true, syncing: false, attention_reason: 'password_rejected',
            },
          };
        }
        return {
          status: 200,
          body: {
            source: 'email', state: 'on', phase: 'steady',
            provider: 'gmail', auth_mode: 'password', account: 'maya.chen@gmail.com',
            connected: true, syncing: false,
            accounting: { sent_total: 10, in_journal: 8, removed_by_owner: 0, outside_choice: 2, left_out: { total: 0 } },
            choice: { range: '30d', types: ['replies'], attachments: 'names', keep_originals: false },
            sync: { last_added_at: iso(NOW), last_checked_at: iso(NOW) },
            runs: [],
          },
        };
      }
      if (url === '/app/sources/api/email/password' && method === 'PUT') {
        return {
          status: 200,
          body: {
            success: true,
            status: {
              source: 'email', state: 'on', phase: 'steady',
              provider: 'gmail', auth_mode: 'password', account: 'maya.chen@gmail.com',
              connected: true, syncing: true,
              accounting: { sent_total: 10, in_journal: 6, removed_by_owner: 0, outside_choice: 4, left_out: { total: 0 } },
              choice: { range: '30d', types: ['replies'], attachments: 'names', keep_originals: false },
              sync: { last_added_at: iso(NOW - 60 * MIN), last_checked_at: null },
              runs: [],
            },
          },
        };
      }
      throw new Error('unexpected ' + method + ' ' + url);
    });
    await settle();
    hPw.root.querySelector('#email-new-password').input('abcd efgh ijkl mnop');
    hPw.root.querySelector('[data-email-action="save-password"]').click();
    await settle();
    assert.strictEqual(hPw.timers.size, 1);
    assert.ok(hPw.root.textContent.includes(copy.render('journal.window.sources.email.attention.password.saved')));
    assert.ok(hPw.root.textContent.includes(copy.render('journal.window.sources.email.steady.check.started')));

    await hPw.firePollTimer();
    assert.strictEqual(hPw.timers.size, 0);
    assert.ok(hPw.root.textContent.includes(copy.render('journal.window.sources.email.attention.password.saved')), 'saved receipt persists after sync settles');
    assert.ok(!hPw.root.textContent.includes(copy.render('journal.window.sources.email.steady.check.started')), 'checking notice clears after sync settles');
    assert.strictEqual(hPw.root.querySelector('[data-fact="in_journal"]').textContent.includes('8'), true);
    hPw.handle.dispose();
  });

  await test('gmail_switch_receipt latches across syncing polls and clears on account switch or disconnect', async () => {
    const copy = journalContext({}).JournalI18n;
    let gets = 0;
    const h = harness(manifestDir, async ({ url, method }) => {
      if (url === '/app/sources/api/email' && method === 'GET') {
        gets += 1;
        if (gets === 1) {
          return {
            status: 200,
            body: {
              source: 'email', state: 'on', phase: 'steady',
              provider: 'gmail', auth_mode: 'gmail_api', account: 'maya.chen@gmail.com',
              connected: true, syncing: true, gmail_switch_receipt: true,
              accounting: { sent_total: 10, in_journal: 5, removed_by_owner: 0, outside_choice: 5, left_out: { total: 0 } },
              choice: { range: '30d', types: ['replies'], attachments: 'names', keep_originals: false },
              sync: { last_added_at: iso(NOW - 10 * MIN), last_checked_at: null },
              runs: [],
            },
          };
        }
        if (gets === 2) {
          return {
            status: 200,
            body: {
              source: 'email', state: 'on', phase: 'steady',
              provider: 'gmail', auth_mode: 'gmail_api', account: 'maya.chen@gmail.com',
              connected: true, syncing: false, gmail_switch_receipt: false,
              accounting: { sent_total: 10, in_journal: 6, removed_by_owner: 0, outside_choice: 4, left_out: { total: 0 } },
              choice: { range: '30d', types: ['replies'], attachments: 'names', keep_originals: false },
              sync: { last_added_at: iso(NOW), last_checked_at: iso(NOW) },
              runs: [],
            },
          };
        }
        return {
          status: 200,
          body: {
            source: 'email', state: 'on', phase: 'steady',
            provider: 'gmail', auth_mode: 'gmail_api', account: 'other.account@gmail.com',
            connected: true, syncing: false, gmail_switch_receipt: false,
            accounting: { sent_total: 3, in_journal: 3, removed_by_owner: 0, outside_choice: 0, left_out: { total: 0 } },
            choice: { range: '30d', types: ['replies'], attachments: 'names', keep_originals: false },
            sync: { last_added_at: iso(NOW), last_checked_at: iso(NOW) },
            runs: [],
          },
        };
      }
      if (url === '/app/sources/api/email' && method === 'DELETE') {
        return {
          status: 200,
          body: {
            status: {
              source: 'email', state: 'off', phase: 'disconnected',
              provider: 'gmail', auth_mode: 'gmail_api', account: 'maya.chen@gmail.com',
              connected: false, syncing: false, gmail_switch_receipt: false,
              accounting: { sent_total: 10, in_journal: 6, removed_by_owner: 0, outside_choice: 4, left_out: { total: 0 } },
            },
          },
        };
      }
      throw new Error('unexpected ' + method + ' ' + url);
    });
    await settle();
    assert.ok(h.root.textContent.includes(copy.render('journal.window.sources.email.gmail.switch.receipt')));

    await h.firePollTimer();
    assert.ok(
      h.root.textContent.includes(copy.render('journal.window.sources.email.gmail.switch.receipt')),
      'one-time gmail_switch_receipt survives subsequent poll where backend already consumed it'
    );
    assert.strictEqual(h.root.querySelector('[data-fact="in_journal"]').textContent.includes('6'), true);

    // Account change clears the latched receipt.
    await h.shell.show(false);
    h.doc.visibilityState = 'visible';
    h.doc.fire({ type: 'visibilitychange' });
    await settle();
    assert.ok(!h.root.textContent.includes(copy.render('journal.window.sources.email.gmail.switch.receipt')), 'receipt clears on account change');

    // Separate disconnect case clears a latched receipt too.
    let dGets = 0;
    const hDisc = harness(manifestDir, async ({ url, method }) => {
      if (url === '/app/sources/api/email' && method === 'GET') {
        dGets += 1;
        return {
          status: 200,
          body: {
            source: 'email', state: 'on', phase: 'steady',
            provider: 'gmail', auth_mode: 'gmail_api', account: 'maya.chen@gmail.com',
            connected: true, syncing: false, gmail_switch_receipt: dGets === 1,
            accounting: { sent_total: 10, in_journal: 6, removed_by_owner: 0, outside_choice: 4, left_out: { total: 0 } },
            choice: { range: '30d', types: ['replies'], attachments: 'names', keep_originals: false },
            sync: { last_added_at: iso(NOW), last_checked_at: iso(NOW) },
            runs: [],
          },
        };
      }
      if (url === '/app/sources/api/email' && method === 'DELETE') {
        return {
          status: 200,
          body: {
            status: {
              source: 'email', state: 'off', phase: 'disconnected',
              provider: 'gmail', auth_mode: 'gmail_api', account: 'maya.chen@gmail.com',
              connected: false, syncing: false, gmail_switch_receipt: false,
              accounting: { sent_total: 10, in_journal: 6, removed_by_owner: 0, outside_choice: 4, left_out: { total: 0 } },
            },
          },
        };
      }
      throw new Error('unexpected ' + method + ' ' + url);
    });
    await settle();
    assert.ok(hDisc.root.textContent.includes(copy.render('journal.window.sources.email.gmail.switch.receipt')));
    hDisc.root.querySelector('[data-email-action="disconnect"]').click();
    await settle();
    hDisc.root.querySelector('[data-modal-confirm="true"]').click();
    await settle();
    assert.ok(!hDisc.root.textContent.includes(copy.render('journal.window.sources.email.gmail.switch.receipt')), 'receipt clears on disconnect');
    // Falsifiability check: returning to steady for the same account with gmail_switch_receipt:false must NOT resurrect the latched receipt.
    await hDisc.shell.show(false);
    hDisc.doc.visibilityState = 'visible';
    hDisc.doc.fire({ type: 'visibilitychange' });
    await settle();
    assert.strictEqual(dGets, 2);
    assert.ok(hDisc.root.querySelector('[data-email-action="check-now"]') !== null, 're-rendered steady screen for same account');
    assert.ok(
      !hDisc.root.textContent.includes(copy.render('journal.window.sources.email.gmail.switch.receipt')),
      'disconnect cleared latched gmailSwitchReceiptAccount rather than merely hiding it on disconnected screen'
    );
    hDisc.handle.dispose();
    h.handle.dispose();
  });

  await test('stale in-flight polls (200 and 500) are dropped across mutations, and failed mutations re-arm active polling', async () => {
    const copy = journalContext({}).JournalI18n;
    // 1. In-flight GET /email (200 syncing:false) resolving after POST /sync (syncing:true) does not clobber syncing.
    let getCalls = 0;
    let resolveStaleGet = null;
    const hRace = harness(manifestDir, async ({ url, method }) => {
      if (url === '/app/sources/api/email' && method === 'GET') {
        getCalls += 1;
        if (getCalls === 1) {
          return {
            status: 200,
            body: {
              source: 'email', state: 'on', phase: 'steady',
              provider: 'gmail', auth_mode: 'gmail_api', account: 'maya.chen@gmail.com',
              connected: true, syncing: false,
              accounting: { sent_total: 10, in_journal: 2, removed_by_owner: 0, outside_choice: 8, left_out: { total: 0 } },
              choice: { range: '30d', types: ['replies'], attachments: 'names', keep_originals: false },
              sync: { last_added_at: null, last_checked_at: iso(NOW - 10 * MIN) },
              runs: [],
            },
          };
        }
        if (getCalls === 2) {
          return new Promise((resolve) => {
            resolveStaleGet = () => resolve({
              status: 200,
              body: {
                source: 'email', state: 'on', phase: 'steady',
                provider: 'gmail', auth_mode: 'gmail_api', account: 'maya.chen@gmail.com',
                connected: true, syncing: false,
                accounting: { sent_total: 10, in_journal: 2, removed_by_owner: 0, outside_choice: 8, left_out: { total: 0 } },
                choice: { range: '30d', types: ['replies'], attachments: 'names', keep_originals: false },
                sync: { last_added_at: null, last_checked_at: iso(NOW - 10 * MIN) },
                runs: [],
              },
            });
          });
        }
        return {
          status: 200,
          body: {
            source: 'email', state: 'on', phase: 'steady',
            provider: 'gmail', auth_mode: 'gmail_api', account: 'maya.chen@gmail.com',
            connected: true, syncing: false,
            accounting: { sent_total: 10, in_journal: 9, removed_by_owner: 0, outside_choice: 1, left_out: { total: 0 } },
            choice: { range: '30d', types: ['replies'], attachments: 'names', keep_originals: false },
            sync: { last_added_at: iso(NOW), last_checked_at: iso(NOW) },
            runs: [],
          },
        };
      }
      if (url === '/app/sources/api/email/sync' && method === 'POST') {
        return {
          status: 200,
          body: {
            started: true,
            status: {
              source: 'email', state: 'on', phase: 'steady',
              provider: 'gmail', auth_mode: 'gmail_api', account: 'maya.chen@gmail.com',
              connected: true, syncing: true,
              accounting: { sent_total: 10, in_journal: 2, removed_by_owner: 0, outside_choice: 8, left_out: { total: 0 } },
              choice: { range: '30d', types: ['replies'], attachments: 'names', keep_originals: false },
              sync: { last_added_at: null, last_checked_at: iso(NOW - 10 * MIN) },
              runs: [],
            },
          },
        };
      }
      throw new Error('unexpected ' + method + ' ' + url);
    });
    await settle();
    // Kick off a visibilitychange poll and hold it open while user clicks check-now.
    await hRace.shell.show(false);
    hRace.doc.visibilityState = 'visible';
    hRace.doc.fire({ type: 'visibilitychange' });
    await settle();
    assert.strictEqual(getCalls, 2);
    hRace.root.querySelector('[data-email-action="check-now"]').click();
    await settle();
    assert.strictEqual(hRace.timers.size, 1);
    assert.ok(hRace.root.textContent.includes(copy.render('journal.window.sources.email.steady.check.started')));
    // Stale 200 poll resolves after POST /sync -> must be dropped.
    resolveStaleGet();
    await settle();
    assert.strictEqual(hRace.timers.size, 1, 'stale 200 poll does not stop active sync polling');
    assert.ok(hRace.root.textContent.includes(copy.render('journal.window.sources.email.steady.check.started')));
    // Fresh poll settles.
    await hRace.firePollTimer();
    assert.strictEqual(hRace.root.querySelector('[data-fact="in_journal"]').textContent.includes('9'), true);
    hRace.handle.dispose();

    // 2. Stale 500 poll resolving mid-mutation must NOT re-arm a cleared timer while mutation is in flight.
    let errGetCalls = 0;
    let resolveStaleErr = null;
    let resolveSyncMut = null;
    const hStaleErr = harness(manifestDir, async ({ url, method }) => {
      if (url === '/app/sources/api/email' && method === 'GET') {
        errGetCalls += 1;
        if (errGetCalls !== 2) {
          return {
            status: 200,
            body: {
              source: 'email', state: 'setting_up', phase: 'scanning',
              provider: 'gmail', auth_mode: 'gmail_api', account: 'maya.chen@gmail.com',
              connected: true, syncing: false,
              scan: { complete: false, checked: 5, total: 20 },
            },
          };
        }
        return new Promise((resolve) => {
          resolveStaleErr = () => resolve({ status: 500, body: { code: 'internal' } });
        });
      }
      if (url === '/app/sources/api/email/scan/cancel' && method === 'POST') {
        return new Promise((resolve) => {
          resolveSyncMut = () => resolve({ status: 500, body: { code: 'storage' } });
        });
      }
      throw new Error('unexpected ' + method + ' ' + url);
    });
    await settle();
    assert.strictEqual(hStaleErr.timers.size, 1);
    // Fire poll timer so GET #2 is in flight.
    const [[pollId, pollEntry]] = [...hStaleErr.timers.entries()];
    hStaleErr.timers.delete(pollId);
    pollEntry.fn();
    await flush();
    assert.strictEqual(errGetCalls, 2);
    // Start cancel-scan mutation (clears timers and bumps statusSeq).
    hStaleErr.root.querySelector('[data-email-action="cancel-scan"]').click();
    await flush();
    assert.strictEqual(hStaleErr.timers.size, 0);
    // Stale 500 poll resolves while mutation is still in flight -> must NOT re-arm timer.
    resolveStaleErr();
    await settle();
    assert.strictEqual(hStaleErr.timers.size, 0, 'stale 500 poll does not re-arm timer mid-mutation');
    // Mutation itself fails -> error notice renders AND active scan polling is re-scheduled.
    resolveSyncMut();
    await settle();
    assert.strictEqual(hStaleErr.timers.size, 1, 'failed mutation re-arms polling on scanning phase');
    hStaleErr.handle.dispose();

    // 3. Failed PUT /password (409 busy) while syncing=true re-arms polling.
    const hBusyPw = harness(manifestDir, async ({ url, method }) => {
      if (url === '/app/sources/api/email' && method === 'GET') {
        return {
          status: 200,
          body: {
            source: 'email', state: 'on', phase: 'steady',
            provider: 'gmail', auth_mode: 'password', account: 'maya.chen@gmail.com',
            connected: true, syncing: true,
            accounting: { sent_total: 10, in_journal: 2, removed_by_owner: 0, outside_choice: 8, left_out: { total: 0 } },
            choice: { range: '30d', types: ['replies'], attachments: 'names', keep_originals: false },
            sync: { last_added_at: null, last_checked_at: null },
            runs: [],
          },
        };
      }
      if (url === '/app/sources/api/email/password' && method === 'PUT') {
        return { status: 409, body: { code: 'busy' } };
      }
      throw new Error('unexpected ' + method + ' ' + url);
    });
    await settle();
    assert.strictEqual(hBusyPw.timers.size, 1);
    hBusyPw.root.querySelector('[data-email-action="toggle-password"]').click();
    await settle();
    hBusyPw.root.querySelector('#email-new-password').input('abcd efgh ijkl mnop');
    hBusyPw.root.querySelector('[data-email-action="save-password"]').click();
    await settle();
    assert.strictEqual(hBusyPw.timers.size, 1, '409 busy PUT /password re-arms active sync polling');
    hBusyPw.handle.dispose();
  });

  await test('poll dedup preserves open details node, modal cancel flushes deferred repaint, phase fault interrupts inline form, and visibilitychange respects dispose', async () => {
    const copy = journalContext({}).JournalI18n;
    let gets = 0;
    const h = harness(manifestDir, async ({ url, method }) => {
      if (url === '/app/sources/api/email' && method === 'GET') {
        gets += 1;
        if (gets <= 2) {
          return {
            status: 200,
            body: {
              source: 'email', state: 'on', phase: 'steady',
              provider: 'gmail', auth_mode: 'password', account: 'maya.chen@gmail.com',
              connected: true, syncing: true,
              accounting: { sent_total: 10, in_journal: 2, removed_by_owner: 0, outside_choice: 8, left_out: { total: 0 } },
              choice: { range: '30d', types: ['replies'], attachments: 'names', keep_originals: false },
              sync: { last_added_at: iso(NOW - 5 * MIN), last_checked_at: null },
              runs: [{ id: 'run-1', synced_at: iso(NOW - 5 * MIN), range_label: '30d', messages: 2, live_messages: 2 }],
            },
          };
        }
        if (gets === 3) {
          return {
            status: 200,
            body: {
              source: 'email', state: 'on', phase: 'steady',
              provider: 'gmail', auth_mode: 'password', account: 'maya.chen@gmail.com',
              connected: true, syncing: false,
              accounting: { sent_total: 10, in_journal: 5, removed_by_owner: 0, outside_choice: 5, left_out: { total: 0 } },
              choice: { range: '30d', types: ['replies'], attachments: 'names', keep_originals: false },
              sync: { last_added_at: iso(NOW), last_checked_at: iso(NOW) },
              runs: [{ id: 'run-1', synced_at: iso(NOW - 5 * MIN), range_label: '30d', messages: 2, live_messages: 2 }],
            },
          };
        }
        return {
          status: 200,
          body: {
            source: 'email', state: 'needs_attention', phase: 'needs_attention',
            provider: 'gmail', auth_mode: 'password', account: 'maya.chen@gmail.com',
            connected: true, syncing: false, attention_reason: 'unreachable',
          },
        };
      }
      throw new Error('unexpected ' + method + ' ' + url);
    });
    await settle();

    // 1. Unchanged poll preserves exact <details data-past-syncs="true"> DOM node identity.
    const detailsBefore = h.root.querySelector('[data-past-syncs="true"]');
    assert.ok(detailsBefore !== null);
    detailsBefore.setAttribute('open', 'open');
    await h.firePollTimer();
    assert.ok(h.root.querySelector('[data-past-syncs="true"]') === detailsBefore, 'unchanged poll does not rebuild DOM');
    assert.strictEqual(detailsBefore.hasAttribute('open'), true);

    // 2. Open disconnect modal while syncing=true -> poll settles syncing=false -> modal stays intact -> Cancel flushes deferred paint.
    h.root.querySelector('[data-email-action="disconnect"]').click();
    await settle();
    const modal = h.root.querySelector('[data-modal="disconnect-gmail"]');
    assert.ok(modal !== null);
    await h.firePollTimer();
    assert.ok(h.root.querySelector('[data-modal="disconnect-gmail"]') === modal, 'modal stays open while poll finishes');
    assert.strictEqual(h.timers.size, 0);
    modal.querySelector('[data-modal-cancel="true"]').click();
    await settle();
    assert.ok(h.root.querySelector('[data-modal="disconnect-gmail"]') === null);
    assert.strictEqual(h.root.querySelector('[data-fact="in_journal"]').textContent.includes('5'), true, 'deferred repaint flushes on modal cancel');
    assert.ok(!h.root.textContent.includes(copy.render('journal.window.sources.email.steady.check.started')));

    // 3. visibilitychange: hidden clears an armed poll timer and suppresses re-arming while hidden; visible resumes catch-up.
    let visGets = 0;
    const hVis = harness(manifestDir, async ({ url, method }) => {
      if (url === '/app/sources/api/email' && method === 'GET') {
        visGets += 1;
        return {
          status: 200,
          body: {
            source: 'email', state: 'on', phase: 'steady',
            provider: 'gmail', auth_mode: 'gmail_api', account: 'maya.chen@gmail.com',
            connected: true, syncing: visGets <= 3,
            accounting: { sent_total: 10, in_journal: visGets <= 3 ? 2 : 7, removed_by_owner: 0, outside_choice: 3, left_out: { total: 0 } },
            choice: { range: '30d', types: ['replies'], attachments: 'names', keep_originals: false },
            sync: { last_added_at: iso(NOW), last_checked_at: iso(NOW) },
            runs: [],
          },
        };
      }
      throw new Error('unexpected ' + method + ' ' + url);
    });
    await settle();
    assert.strictEqual(hVis.timers.size, 1, 'poll timer armed while syncing and visible');
    hVis.doc.visibilityState = 'hidden';
    hVis.doc.fire({ type: 'visibilitychange' });
    await settle();
    assert.strictEqual(hVis.timers.size, 0, 'hidden clears the armed poll timer');
    // Returning to visible fires catch-up fetch #2 (still syncing: true) -> re-arms timer.
    hVis.doc.visibilityState = 'visible';
    hVis.doc.fire({ type: 'visibilitychange' });
    await settle();
    assert.strictEqual(visGets, 2);
    assert.strictEqual(hVis.timers.size, 1, 'visible return resumes polling while syncing');
    // If hidden again before an in-flight syncing:true poll resolves, schedulePollIfNeeded does not re-arm.
    const [[, visTimerEntry]] = [...hVis.timers.entries()];
    visTimerEntry.fn();
    await hVis.shell.show(false);
    assert.strictEqual(visGets, 3);
    assert.strictEqual(hVis.timers.size, 0, 'hidden prevents poll timer re-arm even when response has syncing: true');
    // Returning visible fetches GET #4 (syncing: false) and updates in_journal.
    hVis.doc.visibilityState = 'visible';
    hVis.doc.fire({ type: 'visibilitychange' });
    await settle();
    assert.strictEqual(visGets, 4);
    assert.strictEqual(hVis.timers.size, 0);
    assert.strictEqual(hVis.root.querySelector('[data-fact="in_journal"]').textContent.includes('7'), true);
    hVis.handle.dispose();

    // 4. Phase fault interrupts open inline password form on visible return.
    h.root.querySelector('[data-email-action="toggle-password"]').click();
    await settle();
    assert.ok(h.root.querySelector('#email-new-password') !== null);
    await h.shell.show(false);
    h.doc.visibilityState = 'visible';
    h.doc.fire({ type: 'visibilitychange' });
    await settle();
    assert.ok(h.root.querySelector('#email-new-password') === null, 'needs_attention phase change repaints over inline password form');
    assert.ok(h.root.querySelector('[data-email-action="retry-sync"]') !== null);

    // 5. After dispose(), visibilitychange fires 0 additional fetches.
    const getsBeforeDispose = gets;
    h.handle.dispose();
    h.doc.visibilityState = 'visible';
    h.doc.fire({ type: 'visibilitychange' });
    await settle();
    assert.strictEqual(gets, getsBeforeDispose, 'visibilitychange listener is cleaned up on dispose()');
  });

  await test('disconnect/trash set busy against visibilitychange, stale non-poll fetchStatus is dropped, and background poll preserves switchMode', async () => {
    const copy = journalContext({}).JournalI18n;
    // 1. In-flight DELETE /email blocks visibilitychange poll.
    let discGets = 0;
    let resolveDelete = null;
    let gone = null;
    const hDisc = harness(manifestDir, async ({ url, method }) => {
      if (url === '/app/sources/api/email' && method === 'GET') {
        discGets += 1;
        return {
          status: 200,
          body: gone || {
            source: 'email', state: 'on', phase: 'steady',
            provider: 'gmail', auth_mode: 'gmail_api', account: 'maya.chen@gmail.com',
            connected: true, syncing: false,
            accounting: { sent_total: 10, in_journal: 5, removed_by_owner: 0, outside_choice: 5, left_out: { total: 0 } },
            choice: { range: '30d', types: ['replies'], attachments: 'names', keep_originals: false },
            sync: { last_added_at: iso(NOW), last_checked_at: iso(NOW) },
            runs: [],
          },
        };
      }
      if (url === '/app/sources/api/email' && method === 'DELETE') {
        return new Promise((resolve) => {
          resolveDelete = () => {
            gone = {
              source: 'email', state: 'off', phase: 'disconnected',
              provider: 'gmail', auth_mode: 'gmail_api', account: 'maya.chen@gmail.com',
              connected: false, syncing: false,
              accounting: { sent_total: 10, in_journal: 5, removed_by_owner: 0, outside_choice: 5, left_out: { total: 0 } },
            };
            resolve({ status: 200, body: { status: gone } });
          };
        });
      }
      throw new Error('unexpected ' + method + ' ' + url);
    });
    await settle();
    hDisc.root.querySelector('[data-email-action="disconnect"]').click();
    await settle();
    hDisc.root.querySelector('[data-modal-confirm="true"]').click();
    await flush();
    await hDisc.shell.show(false);
    hDisc.doc.visibilityState = 'visible';
    hDisc.doc.fire({ type: 'visibilitychange' });
    await settle();
    assert.strictEqual(discGets, 1, 'visibilitychange does not fire GET while DELETE /email is in flight');
    resolveDelete();
    await settle();
    assert.ok(hDisc.root.textContent.includes(copy.render('journal.window.sources.email.disconnected.reconnect')));
    hDisc.handle.dispose();

    // 2. Stale non-poll fetchStatus(false) after trash-run resolving after concurrent POST /sync does not clobber syncing: true.
    let trashGets = 0;
    let resolvePostTrashGet = null;
    const hTrash = harness(manifestDir, async ({ url, method }) => {
      if (url === '/app/sources/api/email' && method === 'GET') {
        trashGets += 1;
        if (trashGets !== 2) {
          return {
            status: 200,
            body: {
              source: 'email', state: 'on', phase: 'steady',
              provider: 'gmail', auth_mode: 'gmail_api', account: 'maya.chen@gmail.com',
              connected: true, syncing: false,
              accounting: { sent_total: 10, in_journal: 5, removed_by_owner: 0, outside_choice: 5, left_out: { total: 0 } },
              choice: { range: '30d', types: ['replies'], attachments: 'names', keep_originals: false },
              sync: { last_added_at: iso(NOW), last_checked_at: iso(NOW) },
              runs: [{ id: 'run-1', synced_at: iso(NOW), range_label: '30d', messages: 2, live_messages: 2 }],
            },
          };
        }
        return new Promise((resolve) => {
          resolvePostTrashGet = () => resolve({
            status: 200,
            body: {
              source: 'email', state: 'on', phase: 'steady',
              provider: 'gmail', auth_mode: 'gmail_api', account: 'maya.chen@gmail.com',
              connected: true, syncing: false,
              accounting: { sent_total: 10, in_journal: 3, removed_by_owner: 2, outside_choice: 5, left_out: { total: 0 } },
              choice: { range: '30d', types: ['replies'], attachments: 'names', keep_originals: false },
              sync: { last_added_at: iso(NOW), last_checked_at: iso(NOW) },
              runs: [],
            },
          });
        });
      }
      if (url === '/app/sources/api/email/runs/run-1/delete' && method === 'GET') {
        return { status: 200, body: { messages: 2, synced_at: iso(NOW) } };
      }
      if (url === '/app/sources/api/email/runs/run-1' && method === 'DELETE') {
        return { status: 200, body: { moved_messages: 2, trash_ids: ['t1'] } };
      }
      if (url === '/app/sources/api/email/sync' && method === 'POST') {
        return {
          status: 200,
          body: {
            started: true,
            status: {
              source: 'email', state: 'on', phase: 'steady',
              provider: 'gmail', auth_mode: 'gmail_api', account: 'maya.chen@gmail.com',
              connected: true, syncing: true,
              accounting: { sent_total: 10, in_journal: 3, removed_by_owner: 2, outside_choice: 5, left_out: { total: 0 } },
              choice: { range: '30d', types: ['replies'], attachments: 'names', keep_originals: false },
              sync: { last_added_at: iso(NOW), last_checked_at: iso(NOW) },
              runs: [],
            },
          },
        };
      }
      throw new Error('unexpected ' + method + ' ' + url);
    });
    await settle();
    hTrash.root.querySelector('[data-trash-run="run-1"]').click();
    await settle();
    hTrash.root.querySelector('[data-modal-confirm="true"]').click();
    await flush();
    await flush();
    await flush();
    assert.strictEqual(trashGets, 2, 'post-trash fetchStatus(false) is in flight');
    // Concurrent check-now starts syncing=true while post-trash GET is still in flight.
    hTrash.root.querySelector('[data-email-action="check-now"]').click();
    await settle();
    assert.strictEqual(hTrash.timers.size, 1);
    assert.ok(hTrash.root.textContent.includes(copy.render('journal.window.sources.email.steady.check.started')));
    // Stale fetchStatus(false) resolves -> must be dropped!
    resolvePostTrashGet();
    await settle();
    assert.strictEqual(hTrash.timers.size, 1, 'stale non-poll fetchStatus(false) does not clobber syncing=true');
    assert.ok(hTrash.root.textContent.includes(copy.render('journal.window.sources.email.steady.check.started')));
    hTrash.handle.dispose();

    // 3. Background poll transitioning needs_attention -> steady while switchMode is open keeps switchMode intact.
    let swGets = 0;
    const hSw = harness(manifestDir, async ({ url, method }) => {
      if (url === '/app/sources/api/email' && method === 'GET') {
        swGets += 1;
        if (swGets === 1) {
          return {
            status: 200,
            body: {
              source: 'email', state: 'needs_attention', phase: 'needs_attention',
              provider: 'gmail', auth_mode: 'gmail_api', account: 'maya.chen@gmail.com',
              connected: true, syncing: true, attention_reason: 'unreachable',
              microsoft_sign_in_offered: true,
            },
          };
        }
        return {
          status: 200,
          body: {
            source: 'email', state: 'on', phase: 'steady',
            provider: 'gmail', auth_mode: 'gmail_api', account: 'maya.chen@gmail.com',
            connected: true, syncing: false, microsoft_sign_in_offered: true,
            accounting: { sent_total: 10, in_journal: 5, removed_by_owner: 0, outside_choice: 5, left_out: { total: 0 } },
            choice: { range: '30d', types: ['replies'], attachments: 'names', keep_originals: false },
            sync: { last_added_at: iso(NOW), last_checked_at: iso(NOW) },
            runs: [],
          },
        };
      }
      throw new Error('unexpected ' + method + ' ' + url);
    });
    await settle();
    assert.strictEqual(hSw.timers.size, 1);
    hSw.root.querySelector('[data-email-action="open-switch"]').click();
    await settle();
    assert.ok(hSw.root.querySelector('[data-switch-banner]') !== null);
    await hSw.firePollTimer();
    assert.ok(hSw.root.querySelector('[data-switch-banner]') !== null, 'background poll phase change does not yank user out of switchMode');
    // Leaving switchMode paints the recovered steady screen immediately.
    hSw.root.querySelector('[data-email-action="switch-cancel"]').click();
    await settle();
    assert.ok(hSw.root.querySelector('[data-email-action="check-now"]') !== null, 'cancel switchMode paints recovered steady screen');
    hSw.handle.dispose();

    // 4. Hidden -> visible while oauthWaiting -> cancel while syncing: true re-arms active polling.
    let oauthPollGets = 0;
    const hOAuth = harness(manifestDir, async ({ url, method }) => {
      if (url === '/app/sources/api/email' && method === 'GET') {
        oauthPollGets += 1;
        return {
          status: 200,
          body: {
            source: 'email', state: 'on', phase: 'steady',
            provider: 'gmail', auth_mode: 'gmail_api', account: 'maya.chen@gmail.com',
            connected: true, syncing: oauthPollGets === 1, microsoft_sign_in_offered: true,
            accounting: { sent_total: 10, in_journal: oauthPollGets === 1 ? 0 : 4, removed_by_owner: 0, outside_choice: 6, left_out: { total: 0 } },
            choice: { range: '30d', types: ['replies'], attachments: 'names', keep_originals: false },
            sync: { last_added_at: null, last_checked_at: null },
            runs: [],
          },
        };
      }
      if (url === '/app/sources/api/email/microsoft/start' && method === 'POST') {
        return {
          status: 200,
          body: {
            attempt_id: 'ms-wait-1',
            mode: 'device_code',
            user_code: 'W4X5Y6Z7',
            verification_uri: 'https://www.microsoft.com/link',
            verification_uri_complete: null,
            expires_in: 900,
            interval: 5,
          },
        };
      }
      if (url === '/app/sources/api/email/microsoft/status/ms-wait-1' && method === 'GET') {
        return { status: 200, body: { state: 'pending' } };
      }
      if (url === '/app/sources/api/email/microsoft/cancel' && method === 'POST') {
        return { status: 200, body: { cancelled: true } };
      }
      throw new Error('unexpected ' + method + ' ' + url);
    });
    await settle();
    assert.strictEqual(hOAuth.timers.size, 1, 'initial syncing arms poll timer');
    hOAuth.root.querySelector('[data-email-action="open-switch"]').click();
    await settle();
    hOAuth.root.querySelector('[data-email-action="microsoft-code-connect"]').click();
    await settle();
    hOAuth.root.querySelector('[data-modal-confirm="true"]').click();
    await settle();
    // Tab hides while OAuth is waiting (clears sync poll timer) and returns visible while still waiting.
    hOAuth.doc.visibilityState = 'hidden';
    hOAuth.doc.fire({ type: 'visibilitychange' });
    await settle();
    hOAuth.doc.visibilityState = 'visible';
    hOAuth.doc.fire({ type: 'visibilitychange' });
    await settle();
    assert.strictEqual(oauthPollGets, 1, 'visible return skipped sync poll while oauthWaiting');
    // Canceling switch/OAuth re-arms active sync polling so the syncing page catches up.
    hOAuth.root.querySelector('[data-email-action="switch-cancel"]').click();
    await settle();
    assert.strictEqual(hOAuth.timers.size, 1, 'canceling OAuth/switch re-arms active sync poll timer');
    await hOAuth.firePollTimer();
    assert.strictEqual(hOAuth.root.querySelector('[data-fact="in_journal"]').textContent.includes('4'), true, 're-armed poll catches up counts');
    hOAuth.handle.dispose();
  });

  await test('uncommitted choose/widen omit status trap links and zero-backfill pause gloss, while fetching keeps status link', async () => {
    const i18n = journalContext({}).JournalI18n;
    const mkPreview = (isZero) => ({
      range: isZero ? 'none' : '30d',
      types: ['replies', 'new_messages', 'forwards'],
      ranges: { '30d': 14, '6m': 20, '1y': 20, all: 20, none: 0 },
      range_deltas: { '30d': 14, '6m': 20, '1y': 20, all: 20, none: 0 },
      types_in_selected_range: { replies: isZero ? 0 : 14, new_messages: 0, forwards: 0 },
      selected_messages: isZero ? 0 : 14,
      delta_messages: isZero ? 0 : 14,
      estimate: isZero ? { segments: 0, days: 0, thoughts: 0 } : { segments: 12, days: 5, thoughts: 14 },
      delta_estimate: isZero ? { segments: 0, days: 0, thoughts: 0 } : { segments: 12, days: 5, thoughts: 14 },
      left_out: { total: 0 },
      files: {
        sent: { files: 3, already_synced: 0, unsupported: 1, too_large: 0, uncertain: 0, total_bytes: 1200000, remaining_files: 2 },
        answered: { files: 0, already_synced: 0, unsupported: 0, too_large: 0, uncertain: 0, total_bytes: 0, remaining_files: 0 },
      },
    });
    let phase = 'awaiting_choice';
    const h = harness(manifestDir, async ({ url, method }) => {
      if (url === '/app/sources/api/email' && method === 'GET') {
        return {
          status: 200,
          body: {
            source: 'email', state: 'setting_up', phase: 'awaiting_choice', provider: 'gmail', account: 'maya.chen@gmail.com',
            connected: true, syncing: false,
            scan: { complete: true, checked: 200, total: 200, sent_found: 20, eligible_sent: 20, earliest_month: 'january 2026', bodies_read: 0 },
            sync: { active: false, done: 0, total: 0 },
            accounting: { sent_total: 20, in_journal: 0, removed_by_owner: 0, outside_choice: 20, left_out: { total: 0 } },
            runs: [],
          },
        };
      }
      if (url.startsWith('/app/sources/api/email/choice-preview') && method === 'GET') {
        return { status: 200, body: mkPreview(url.includes('range=none')) };
      }
      throw new Error('unexpected ' + method + ' ' + url);
    });
    await settle();

    // Non-zero uncommitted choose: zero /app/health/ links, plain-text gloss2 rendered.
    assert.strictEqual(h.root.querySelectorAll('a[href="/app/health/"]').length, 0, 'choose must not render /app/health/ link');
    assert.ok(h.root.textContent.includes(i18n.render('journal.window.sources.email.choose.estimate.gloss2')), 'non-zero choose renders plain gloss2');

    // Open files-breakdown fold, toggle range to none: fold stays open and zero-backfill omits gloss2.
    const sentFilesRadio = h.root.querySelector('input[name="email-files"][value="sent"]');
    sentFilesRadio.checked = true;
    sentFilesRadio.change();
    await settle();
    const breakdownFold = h.root.querySelector('[data-fold-id="files-breakdown"]');
    assert.ok(breakdownFold !== null);
    breakdownFold.open = true;
    breakdownFold.fire({ type: 'toggle', target: breakdownFold });
    const noneRadio = h.root.querySelector('input[name="email-range"][value="none"]');
    noneRadio.checked = true;
    noneRadio.change();
    await settle();
    assert.strictEqual(h.root.querySelectorAll('a[href="/app/health/"]').length, 0, 'zero-backfill choose has no /app/health/ link');
    assert.strictEqual(h.root.textContent.includes(i18n.render('journal.window.sources.email.choose.estimate.gloss2')), false, 'zero-backfill omits pause gloss2');
    assert.strictEqual(h.root.querySelector('[data-fold-id="files-breakdown"]').hasAttribute('open'), true, 'files-breakdown fold stays open across rerender');
    h.handle.dispose();

    // Committed fetching screen keeps /app/health/ status link.
    phase = 'fetching';
    const hFetch = harness(manifestDir, async ({ url, method }) => {
      if (url === '/app/sources/api/email' && method === 'GET') {
        return {
          status: 200,
          body: {
            source: 'email', state: 'on', phase, provider: 'gmail', account: 'maya.chen@gmail.com',
            connected: true, syncing: true,
            scan: { complete: true, checked: 200, total: 200, sent_found: 20, eligible_sent: 20, earliest_month: 'january 2026', bodies_read: 4 },
            choice: { range: '30d', types: ['replies'], attachments: 'names', keep_originals: false, covered_ranges: ['30d'] },
            sync: { active: true, done: 4, total: 20 },
            accounting: { sent_total: 20, in_journal: 4, removed_by_owner: 0, outside_choice: 0, left_out: { total: 0 } },
            runs: [],
          },
        };
      }
      throw new Error('unexpected ' + method + ' ' + url);
    });
    await settle();
    assert.ok(hFetch.root.querySelectorAll('a[href="/app/health/"]').length >= 1, 'committed fetching retains /app/health/ link');
    hFetch.handle.dispose();
  });

  await test('sessionStorage preserves awaiting_choice draft across remount, paste error auto-opens paste fold, and failed explicit cancel preserves waiting UI', async () => {
    const store = new Map();
    const sessionStorage = {
      getItem: (k) => (store.has(k) ? store.get(k) : null),
      setItem: (k, v) => { store.set(k, String(v)); },
      removeItem: (k) => { store.delete(k); },
    };
    const mkChoiceHandler = () => async ({ url, method }) => {
      if (url === '/app/sources/api/email' && method === 'GET') {
        return {
          status: 200,
          body: {
            source: 'email', state: 'setting_up', phase: 'awaiting_choice', provider: 'gmail', account: 'draft@gmail.com',
            connected: true, syncing: false,
            scan: { complete: true, checked: 100, total: 100, sent_found: 10, eligible_sent: 10, earliest_month: 'january 2026', bodies_read: 0 },
            sync: { active: false, done: 0, total: 0 },
            accounting: { sent_total: 10, in_journal: 0, removed_by_owner: 0, outside_choice: 10, left_out: { total: 0 } },
            runs: [],
          },
        };
      }
      if (url.startsWith('/app/sources/api/email/choice-preview') && method === 'GET') {
        return {
          status: 200,
          body: {
            range: '1y', types: ['replies', 'new_messages', 'forwards'],
            ranges: { '30d': 4, '6m': 8, '1y': 10, all: 10, none: 0 },
            range_deltas: { '30d': 4, '6m': 8, '1y': 10, all: 10, none: 0 },
            types_in_selected_range: { replies: 10, new_messages: 0, forwards: 0 },
            selected_messages: 10, delta_messages: 10,
            estimate: { segments: 10, days: 4, thoughts: 10 },
            delta_estimate: { segments: 10, days: 4, thoughts: 10 },
            left_out: { total: 0 },
          },
        };
      }
      if (url === '/app/sources/api/email/choice' && method === 'POST') {
        return {
          status: 200,
          body: {
            status: {
              source: 'email', state: 'on', phase: 'steady', provider: 'gmail', account: 'draft@gmail.com',
              connected: true, syncing: false,
              scan: { complete: true }, choice: { range: '1y', types: ['replies', 'new_messages', 'forwards'], attachments: 'sent', keep_originals: true },
              sync: { active: false, done: 10, total: 10 },
              accounting: { sent_total: 10, in_journal: 10, removed_by_owner: 0, outside_choice: 0, left_out: { total: 0 } },
              runs: [],
            },
          },
        };
      }
      throw new Error('unexpected ' + method + ' ' + url);
    };

    const h1 = harness(manifestDir, mkChoiceHandler(), { sessionStorage });
    await settle();
    const r1y = h1.root.querySelector('input[name="email-range"][value="1y"]');
    r1y.checked = true;
    r1y.change();
    await settle();
    const fSent = h1.root.querySelector('input[name="email-files"][value="sent"]');
    fSent.checked = true;
    fSent.change();
    await settle();
    const keepCb = h1.root.querySelector('input[name="email-keep-originals"]');
    keepCb.checked = true;
    keepCb.change();
    await settle();
    h1.handle.dispose();

    // Remount restores draft choices and clears draft on commit.
    const h2 = harness(manifestDir, mkChoiceHandler(), { sessionStorage });
    await settle();
    assert.strictEqual(h2.root.querySelector('input[name="email-range"][value="1y"]').checked, true, 'draft range restored');
    assert.strictEqual(h2.root.querySelector('input[name="email-files"][value="sent"]').checked, true, 'draft files restored');
    assert.strictEqual(h2.root.querySelector('input[name="email-keep-originals"]').checked, true, 'draft keepOriginals restored');
    h2.root.querySelector('[data-email-action="confirm-choice"]').click();
    await settle();
    assert.strictEqual(store.size, 0, 'draft cleared on commit');
    h2.handle.dispose();

    // Paste error auto-opens paste fold; failed explicit cancel keeps waiting UI and surfaces error.
    const cancelIds = [];
    const hWait = harness(manifestDir, async ({ url, method, body }) => {
      if (url === '/app/sources/api/email' && method === 'GET') {
        return {
          status: 200,
          body: {
            source: 'email', state: 'ready_to_set_up', phase: 'not_connected',
            provider: 'gmail', gmail_sign_in_offered: true,
            sign_in_custody: { tier: 'hardware', mechanism: 'tpm' },
            connected: false, syncing: false,
          },
        };
      }
      if (url === '/app/sources/api/email/gmail/start' && method === 'POST') {
        return {
          status: 200,
          body: {
            attempt_id: 'g-1',
            authorize_url: 'https://accounts.google.com/o/oauth2/auth?state=abc',
            expected_state: 'abc',
            redirect_uri: 'http://127.0.0.1:49152/callback',
          },
        };
      }
      if (url === '/app/sources/api/email/gmail/status/g-1' && method === 'GET') {
        return { status: 200, body: { state: 'pending' } };
      }
      if (url === '/app/sources/api/email/gmail/finish/g-1' && method === 'POST') {
        return { status: 400, body: { code: 'callback_invalid', reason: 'callback_invalid' } };
      }
      if (url === '/app/sources/api/email/gmail/cancel' && method === 'POST') {
        cancelIds.push(body.attempt_id);
        return { status: 503, body: { code: 'unavailable' } };
      }
      throw new Error('unexpected ' + method + ' ' + url);
    }, {
      useRealBroker: true,
      location: { pathname: '/app/sources/email', href: 'http://127.0.0.1:5015/app/sources/email', protocol: 'http:', hostname: '127.0.0.1', origin: 'http://127.0.0.1:5015' },
      winExtras: { open: () => ({ closed: false, close() {}, location: { href: '' } }) },
    });
    await settle();
    hWait.root.querySelector('[data-email-action="gmail-connect"]').click();
    await settle();
    const pasteFold = hWait.root.querySelector('[data-oauth-paste-fold]');
    assert.ok(pasteFold !== null);
    assert.strictEqual(pasteFold.hasAttribute('open'), false, 'paste fold starts closed');
    const pasteInput = hWait.root.querySelector('#email-oauth-callback-url');
    pasteInput.input('http://127.0.0.1:9999/cb?bad=1');
    hWait.root.querySelector('[data-email-action="oauth-paste-submit"]').click();
    await settle();
    assert.strictEqual(hWait.root.querySelector('[data-oauth-paste-fold]').hasAttribute('open'), true, 'non-terminal paste error opens paste fold');

    // Explicit Cancel failing with 503 keeps waiting screen open and shows error.
    hWait.root.querySelector('[data-email-action="oauth-cancel"]').click();
    await settle();
    assert.ok(hWait.root.querySelector('[data-email-action="oauth-cancel"]') !== null, 'failed cancel keeps waiting screen');
    assert.ok(hWait.root.querySelector('.ss-notice.err') !== null, 'failed cancel shows inline error');
    assert.deepStrictEqual(cancelIds, ['g-1']);
    hWait.handle.dispose();
  });


  const UNSURE = 'journal.window.shared.write.unconfirmed';
  const NOT_SENT = 'journal.window.shared.write.not.sent';
  const FAILED = 'journal.window.sources.email.error.action';
  const { LOST } = sourceShell;
  const REFUSED = { status: 403, body: { error: 'access has ended here', reason_code: 'pl_revoked' } };
  const RUNS = [{ id: 'run_1', synced_at: iso(NOW - 60 * MIN), range_label: '30d', messages: 12, live_messages: 12, live_segments: 3 }];
  const STEADY = {
    source: 'email', state: 'on', phase: 'steady', provider: 'gmail', auth_mode: 'password', account: 'maya@example.com',
    connected: true, syncing: false,
    scan: { complete: true, paused: false, checked: 100, total: 100, sent_found: 12, eligible_sent: 12 },
    sync: { active: false, done: 0, total: 0, last_added_at: null, last_checked_at: iso(NOW - 60 * MIN) },
    choice: { range: '30d', types: ['replies', 'new_messages', 'forwards'], attachments: 'names', keep_originals: false, covered_ranges: ['30d'], updated_at: 'before' },
    accounting: { sent_total: 12, in_journal: 12, removed_by_owner: 0, outside_choice: 0, left_out: { total: 0 } },
    runs: RUNS,
  };
  const CHECKED = { ...STEADY, sync: { ...STEADY.sync, last_checked_at: iso(NOW) } };
  const CHOOSE = { ...STEADY, state: 'setting_up', phase: 'awaiting_choice', choice: null, runs: [] };
  await test('only the current estimate can confirm a choice, including zero', async () => {
    const pending = [];
    const posts = [];
    let connection = 'first';
    const h = harness(manifestDir, async ({ url, method, body }) => {
      if (url.includes('/choice-preview')) {
        assert.ok(url.includes('connection=' + connection));
        return new Promise((resolve) => pending.push(resolve));
      }
      if (method === 'POST') {
        posts.push(body);
        return { status: 200, body: { success: true, status: STEADY } };
      }
      return { status: 200, body: { ...CHOOSE, connection } };
    });
    const estimate = (n) => ({ status: 200, body: { selected_messages: n, delta_messages: n,
      ranges: {}, estimate: { segments: n, days: n, thoughts: n } } });
    const choose = (range) => h.root.querySelector('[data-range="' + range + '"]').querySelector('input').change();
    const button = () => h.root.querySelector('[data-email-action="confirm-choice"]');
    await settle();
    assert.strictEqual(button().disabled, true);
    pending.shift()(estimate(0));
    await settle();
    assert.strictEqual(button().textContent, 'start from today');
    choose('6m');
    assert.strictEqual(button().disabled, true);
    assert.ok(!h.root.textContent.includes('0 older segments'));
    choose('all');
    await settle();
    pending.pop()({ status: 503, body: {} });
    await settle();
    pending.shift()(estimate(412));
    await settle();
    assert.strictEqual(button().disabled, true);
    assert.ok(!h.root.textContent.includes('412'));
    button().click();
    assert.strictEqual(posts.length, 0);
    h.root.querySelector('[data-email-action="retry-preview"]').click();
    await settle();
    pending.shift()(estimate(0));
    await settle();
    assert.strictEqual(button().disabled, false);
    choose('6m');
    await settle();
    connection = 'second';
    await h.shell.show(false);
    await h.shell.show(true);
    await settle();
    assert.strictEqual(button().disabled, true);
    pending.shift()(estimate(412));
    await settle();
    assert.ok(!h.root.textContent.includes('412'));
    assert.strictEqual(button().disabled, true);
    pending.shift()(estimate(0));
    await settle();
    button().click();
    await settle();
    assert.strictEqual(posts[0].connection, 'second');
    assert.strictEqual(posts[0].range, '30d');
    h.handle.dispose();
  });

  await test('editing from the first confirmation keeps the local day and adds only new types', async () => {
    for (const old of [false, true]) {
      const choice = { ...STEADY.choice, range: 'none', types: ['replies'], covered_ranges: [],
        updated_at: '2026-11-28T12:00:00Z', confirmed_at_ms: old ? undefined : Date.parse('2026-11-16T00:30:00Z') };
      let posted;
      const h = harness(manifestDir, async ({ url, method, body }) => {
        if (url.includes('/choice-preview')) {
          const n = url.includes('forwards') ? 2 : 0;
          return { status: 200, body: { selected_messages: 10 + n, delta_messages: n, ranges: { none: 10 + n },
            range_deltas: old ? undefined : { none: n }, delta_estimate: { segments: n, days: n, thoughts: n } } };
        }
        if (method === 'POST') posted = body;
        return { status: 200, body: method === 'POST' ? { success: true, status: STEADY } : { ...STEADY, choice,
          connection: '2026-11-16T00:00:00Z',
          runs: [{ ...RUNS[0], synced_at: '2026-10-05T12:00:00Z', range_label: 'none' }] } };
      });
      await settle();
      const past = h.root.querySelector('[data-run-id="run_1"]').textContent.toLowerCase();
      assert.ok(past.includes('from when you started') && !past.includes('nov 15'), past);
      const label = old ? 'from when you started' : 'since nov 15, 2026';
      assert.ok(h.root.textContent.toLowerCase().includes(label), h.root.textContent);
      h.root.querySelector('[data-email-action="open-widen"]').click();
      await settle();
      const row = () => h.root.querySelector('[data-range="none"]').textContent.toLowerCase();
      assert.ok(row().includes(label) && row().includes('0 messages'), row());
      h.root.querySelector('[data-type="forwards"]').querySelector('input').change();
      await settle();
      assert.ok(row().includes('+2 more messages'), row());
      const button = h.root.querySelector('[data-email-action="confirm-choice"]');
      assert.strictEqual(button.textContent, 'bring in 2 more messages');
      button.click();
      await settle();
      assert.deepStrictEqual([posted.range, ...posted.types], ['none', 'replies', 'forwards']);
      h.handle.dispose();
    }
  });

  const NONE = { source: 'email', state: 'ready_to_set_up', phase: 'not_connected', provider: 'gmail', connected: false, syncing: false };

  // A journal in memory. `fate` is what becomes of the next change: carried out
  // and answered (null), carried out with its reply lost ('500', 'cut',
  // 'silent'), not carried out and not answered ('gone'), carried out only when
  // `land()` is called ('late'), turned away before the journal sees it
  // ('barred'), or an answer of its own, for one that is carried out too if it
  // has `made`.
  function mailbox(snap, readFails = null, opts = {}) {
    const j = {
      snap: { ...snap }, fate: null, made: 0, sent: [], land: null, readFails, hold: null,
      attempt: { id: '', state: 'expired' }, begun: 0, bodies: [], asked: 0, unsaid: false, wait: null, statusFails: null,
    };
    const set = (patch) => { j.snap = { ...j.snap, ...patch }; };
    // As the journal answers for a sign-in that is over, and for one that isn't.
    const ends = (state, more) => { j.attempt = { ...j.attempt, state, ...more }; };
    const make = {
      connect: (body) => set({ ...STEADY, provider: body.provider, phase: 'scanning', state: 'setting_up', syncing: true, account: body.email.toLowerCase(), choice: null, runs: [] }),
      password: () => set({ ...STEADY, provider: j.snap.provider, auth_mode: 'password' }),
      start: () => { j.attempt = { id: `at-${++j.begun}`, state: 'pending' }; },
      finish: () => {
        const microsoft = j.snap.microsoft_sign_in_offered;
        set({ ...STEADY, ...(microsoft ? { provider: 'microsoft', auth_mode: 'microsoft_graph' } : { auth_mode: 'gmail_api' }) });
        ends(microsoft ? 'completed' : 'signed_in', j.unsaid ? {} : { [microsoft ? 'snapshot' : 'status']: j.snap });
      },
      cancel: () => ends('cancelled'),
      choice: (body) => set({ state: 'on', phase: 'steady', syncing: true, choice: { ...body, updated_at: String(j.made) } }),
      sync: () => set({ syncing: true }),
      'scan/cancel': () => set({ phase: 'scan_paused', syncing: false }),
      'scan/resume': () => set({ phase: 'scanning', syncing: true }),
      disconnect: () => set({ state: 'off', phase: 'disconnected', connected: false, runs: [] }),
      trash: (body, id) => set({ runs: j.snap.runs.filter((run) => run.id !== id) }),
      recover: () => set({ runs: [...RUNS, ...j.snap.runs.filter((run) => run.id !== 'run_1')] }),
    };
    const replies = {
      trash: () => ({ success: true, moved_messages: 12, moved_segments: 3, failed_segments: 0, trash_ids: ['t1', 't2', 't3'] }),
      recover: () => ({ done: ['t1', 't2', 't3'], failed: [] }),
      start: (body) => ({
        attempt_id: j.attempt.id,
        ...(body.mode === 'device_code'
          ? { user_code: 'W4X5Y6Z7', verification_uri: 'https://www.microsoft.com/link', expires_in: 900, interval: 5 }
          : { authorize_url: 'https://accounts.example/auth', expected_state: 's', redirect_uri: 'r' }),
      }),
      finish: () => j.attempt,
      cancel: () => j.attempt,
    };
    const nameOf = (method, url) => {
      if (method === 'DELETE') return url.includes('/runs/') ? 'trash' : 'disconnect';
      if (url.endsWith('/trash/recover')) return 'recover';
      const step = url.match(/\/(?:gmail|microsoft)\/(start|finish|cancel)/);
      return step ? step[1] : url.split('/api/email/')[1];
    };
    const h = harness(manifestDir, async ({ url, method, body }) => {
      if (method === 'GET') {
        if (url === '/app/sources/api/email') {
          const { snap: now, readFails: fails, hold } = j;
          await hold;
          return fails || { status: 200, body: now };
        }
        if (url.includes('/choice-preview')) return { status: 200, body: { selected_messages: 0, delta_messages: 0, covered_ranges: [], ranges: {}, range_deltas: {} } };
        if (url.endsWith('/delete')) {
          await j.wait;
          return { status: 200, body: { id: 'run_1', messages: 12, synced_at: RUNS[0].synced_at } };
        }
        if (url.includes('/status/')) {
          j.asked += 1;
          await j.wait;
          if (j.statusFails) return j.statusFails;
          return { status: 200, body: url.endsWith(`/${j.attempt.id}`) ? j.attempt : { state: 'expired' } };
        }
        return { status: 200, body: {} };
      }
      const name = nameOf(method, url);
      j.bodies.push(body);
      const { fate } = j;
      if (fate === 'barred') return { status: 403, headers: { 'X-SPL-Loopback-Refused': '1' } };
      const act = () => {
        j.made += 1;
        make[name](body, url.split('/').pop());
        return replies[name] ? replies[name](body) : { success: true, status: j.snap };
      };
      j.sent.push(name);
      if (fate === 'gone') return LOST;
      if (fate === 'late') {
        j.land = act;
        return LOST;
      }
      if (fate && typeof fate === 'object') {
        if (fate.made) act();
        return fate;
      }
      if (fate === 'slow') return new Promise((resolve) => { j.answer = () => resolve({ status: 200, body: act() }); j.turnAway = () => resolve(sourceShell.TURNED_AWAY); });
      const out = act();
      if (fate === 'held') return new Promise((resolve) => { j.answer = () => resolve({ status: 200, body: out }); });
      if (fate === '500') return { status: 500, body: { error: 'x', code: 'storage' } };
      if (fate === 'cut') return { cut: true };
      if (fate === 'silent') return LOST;
      return { status: 200, body: out };
    }, opts);
    return { h, j };
  }
  const open = async (snap, readFails, opts) => {
    const box = mailbox(snap, readFails, opts);
    await settle();
    return box;
  };
  const press = async (h, selector) => {
    const button = h.root.querySelector(selector);
    assert.ok(button, selector);
    button.click();
    await settle();
  };
  const act = (h, name) => press(h, `[data-email-action="${name}"]`);
  const says = (h, key) => h.root.textContent.includes(copy.render(key));
  const pill = (h) => h.root.querySelector('.ss-pill').getAttribute('data-state');

  const PASSWORD = 'abcd efgh ijkl mnop';
  const MADE = {
    connect: {
      snap: NONE,
      async fill(h) {
        h.root.querySelector('#email-address').input('Maya@example.com');
        h.root.querySelector('#email-app-password').input(PASSWORD);
        await settle();
      },
      async press(h) {
        await this.fill(h);
        await act(h, 'connect');
      },
      made: (h) => Boolean(h.root.querySelector('[data-email-action="cancel-scan"]')) && !h.root.querySelector('#email-app-password'),
      kept: (h) => h.root.querySelector('#email-app-password').value === PASSWORD,
    },
    recoverPassword: {
      snap: { ...STEADY, state: 'needs_attention', phase: 'needs_attention', attention_reason: 'gmail_sign_in_stopped', auth_mode: 'gmail_api' },
      async fill(h) {
        h.root.querySelector('#email-new-password').input(PASSWORD);
        await settle();
      },
      async press(h) {
        await this.fill(h);
        await act(h, 'save-password');
      },
      made: (h) => pill(h) === 'on' && !h.root.querySelector('#email-new-password'),
      kept: (h) => h.root.querySelector('#email-new-password').value === PASSWORD,
    },
    choice: {
      snap: CHOOSE,
      async fill(h) {
        const box = h.root.querySelector('[data-type="forwards"]').querySelector('input');
        if (!box.checked) return;
        box.checked = false;
        box.change();
        await settle();
      },
      async press(h) {
        await this.fill(h);
        await act(h, 'confirm-choice');
      },
      made: (h, j) => pill(h) === 'on' && j.snap.choice.types.join() === 'replies,new_messages',
      kept: (h) => !h.root.querySelector('[data-type="forwards"]').querySelector('input').checked,
    },
    check: {
      snap: STEADY,
      press: (h) => act(h, 'check-now'),
      made: (h) => says(h, 'journal.window.sources.email.steady.check.started'),
    },
    cancelScan: {
      snap: { ...CHOOSE, phase: 'scanning', syncing: true },
      press: (h) => act(h, 'cancel-scan'),
      made: (h) => Boolean(h.root.querySelector('[data-email-action="resume-scan"]')),
      again: true,
    },
    resumeScan: {
      snap: { ...CHOOSE, phase: 'scan_paused' },
      press: (h) => act(h, 'resume-scan'),
      made: (h) => Boolean(h.root.querySelector('[data-email-action="cancel-scan"]')),
    },
    disconnect: {
      snap: STEADY,
      ask: (h) => act(h, 'disconnect'),
      async press(h) {
        await this.ask(h);
        await press(h, '[data-modal-confirm]');
      },
      made: (h) => pill(h) === 'off' && Boolean(h.root.querySelector('[data-email-rescan-note]')),
    },
    trash: {
      snap: STEADY,
      press: async (h) => {
        await press(h, '[data-trash-run="run_1"]');
        await press(h, '[data-modal-confirm]');
      },
      made: (h) => !h.root.querySelector('[data-trash-run="run_1"]') && h.root.querySelectorAll('.ss-notice.ok').length === 1,
    },
  };

  for (const [name, change] of Object.entries(MADE)) {
    for (const fate of ['500', 'cut', 'silent']) {
      await test(`${name}: made, and its reply lost (${fate}), it is shown as made`, async () => {
        const { h, j } = await open(change.snap);
        j.fate = fate;
        await change.press(h);
        assert.ok(change.made(h, j), h.root.textContent.slice(0, 300));
        assert.ok(!says(h, UNSURE) && !says(h, FAILED));
        assert.deepStrictEqual([j.sent.length, j.made], [1, 1]);
        h.handle.dispose();
      });
    }

    await test(`${name}: with no answer and nothing made, it says so, keeps what was typed, and asks before it goes again`, async () => {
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
      h.handle.dispose();
    });

    await test(`${name}: one that lands later is shown on return`, async () => {
      const { h, j } = await open(change.snap);
      j.fate = 'late';
      await change.press(h);
      assert.ok(says(h, UNSURE));
      j.land();
      await h.shell.show(false);
      await h.shell.show(true);
      await settle();
      assert.ok(change.made(h, j));
      assert.ok(!says(h, UNSURE));
      h.handle.dispose();
    });

    await test(`${name}: refused for ended access, it gives that reason`, async () => {
      const { h, j } = await open(change.snap);
      j.fate = REFUSED;
      await change.press(h);
      assert.deepStrictEqual(h.shell.endings, ['denied']);
      assert.ok(h.root.textContent.includes('access has ended here'));
      assert.ok(!says(h, UNSURE));
      assert.deepStrictEqual([j.sent.length, j.made], [1, 0]);
      h.handle.dispose();
    });
  }

  await sourceShell.lockCases(test, {
    ...MADE,
    recover: {
      snap: STEADY,
      trashed: true,
      press: (h) => act(h, 'recover-run'),
      made: (h) => says(h, 'journal.window.sources.email.runs.receipt.recovered') && Boolean(h.root.querySelector('[data-trash-run="run_1"]')),
    },
  }, {
    async open(change) {
      const box = await open(change.snap);
      if (change.trashed) {
        await MADE.trash.press(box.h);
        Object.assign(box.j, { sent: [], made: 0 });
      }
      return box;
    },
    unsure: (h) => says(h, UNSURE),
    status: '/app/sources/api/email',
    idle: {
      steady: {
        change: MADE.check,
        move(j) { j.snap = { ...j.snap, account: 'other@example.com' }; },
        shows: (h) => h.root.textContent.includes('other@example.com'),
      },
      'while it polls': {
        change: MADE.cancelScan,
        move(j) { j.snap = { ...j.snap, scan: { ...j.snap.scan, sent_found: 4321 } }; },
        shows: (h) => h.root.textContent.includes('4,321'),
      },
    },
  });

  await test('a check that a lock found still reading what is there never goes, and is said not to be sent', async () => {
    for (const behind of [true, false]) {
      const { h, j } = await open(STEADY);
      let release = null;
      j.hold = new Promise((resolve) => { release = resolve; });
      await act(h, 'check-now');
      j.hold = null;
      await h.shell.lock();
      if (behind) release();
      await settle();
      await h.shell.unlock();
      release();
      await settle();
      assert.deepStrictEqual(j.sent, []);
      assert.ok(says(h, NOT_SENT) && !says(h, UNSURE));
      await act(h, 'check-now');
      assert.strictEqual(h.shell.questions.length, 0);
      assert.ok(MADE.check.made(h));
      h.handle.dispose();
    }
  });

  await test('a change answered with a refusal after it was made is shown as made, and one stopped part-way isn’t', async () => {
    for (const [name, answer] of [
      ['connect', { status: 409, body: { code: 'busy' } }],
      ['recoverPassword', { status: 409, body: { code: 'busy' } }],
      ['choice', { status: 409, body: { code: 'busy' } }],
      ['choice', { status: 200, body: { code: 'cancelled', error: 'x' } }],
      ['disconnect', { status: 409, body: { code: 'busy' } }],
    ]) {
      const made = await open(MADE[name].snap);
      made.j.fate = { ...answer, made: true };
      await MADE[name].press(made.h);
      assert.ok(MADE[name].made(made.h, made.j), `${name} ${answer.body.code}`);
      made.h.handle.dispose();
      if (name === 'disconnect') continue;

      const not = await open(MADE[name].snap);
      not.j.fate = answer;
      await MADE[name].press(not.h);
      assert.ok(!MADE[name].made(not.h, not.j));
      assert.ok(says(not.h, answer.status === 409 ? 'journal.window.sources.email.error.busy' : FAILED), `${name} ${answer.body.code}`);
      not.h.handle.dispose();
    }
  });

  await test('two presses are one request', async () => {
    for (const name of ['choice', 'check', 'disconnect']) {
      const { h, j } = await open(MADE[name].snap);
      let release = null;
      j.fate = new Promise((resolve) => { release = resolve; });
      const action = { choice: 'confirm-choice', check: 'check-now', disconnect: 'disconnect' }[name];
      const button = h.root.querySelector(`[data-email-action="${action}"]`);
      button.click();
      const send = name === 'disconnect' ? h.root.querySelector('[data-modal-confirm]') : button;
      send.click();
      send.click();
      await settle();
      assert.strictEqual(j.sent.length, 1, name);
      release({ status: 500, body: {} });
      await settle();
      h.handle.dispose();
    }
  });

  await test('a choice for one mailbox is not taken for one of another', async () => {
    const { h, j } = await open(CHOOSE);
    j.fate = 'gone';
    await act(h, 'confirm-choice');
    assert.ok(says(h, UNSURE));
    j.snap = { ...CHOOSE, account: 'other@example.com' };
    await h.shell.show(false);
    await h.shell.show(true);
    await settle();
    j.fate = null;
    await act(h, 'confirm-choice');
    assert.strictEqual(h.shell.questions.length, 0);
    assert.strictEqual(j.sent.length, 2);
    h.handle.dispose();
  });

  await test('a sync that moved only in part, or not at all, isn’t called done', async () => {
    const none = await open(STEADY);
    none.j.fate = { status: 200, body: { success: true, moved_messages: 0, moved_segments: 0, failed_segments: 3, trash_ids: [] } };
    await MADE.trash.press(none.h);
    assert.ok(says(none.h, FAILED));
    assert.strictEqual(none.h.root.querySelectorAll('.ss-notice.ok').length, 0);
    none.h.handle.dispose();

    const some = await open(STEADY);
    some.j.fate = { status: 200, body: { success: true, moved_messages: 5, moved_segments: 1, failed_segments: 2, trash_ids: ['t1'] } };
    await MADE.trash.press(some.h);
    assert.ok(says(some.h, FAILED));
    assert.strictEqual(some.h.root.querySelectorAll('.ss-notice.ok').length, 1);
    assert.ok(some.h.root.querySelector('.ss-notice.ok').textContent.includes('5'));
    assert.ok(some.h.root.querySelector('[data-email-action="recover-run"]'));
    some.h.handle.dispose();

    const zero = await open(STEADY);
    zero.j.fate = { status: 200, body: { success: true, moved_messages: 0, moved_segments: 1, failed_segments: 2, trash_ids: ['t1'] } };
    await MADE.trash.press(zero.h);
    assert.ok(says(zero.h, FAILED));
    assert.ok(!zero.h.root.querySelector('.ss-notice.ok').textContent.includes('12 messages'));
    assert.ok(zero.h.root.querySelector('.ss-notice.ok').textContent.includes('0 messages'));
    zero.h.handle.dispose();

    // The journal knows none by that name, and still lists it.
    const odd = await open(STEADY);
    odd.j.fate = { status: 404, body: { code: 'not_found' } };
    await MADE.trash.press(odd.h);
    assert.ok(says(odd.h, FAILED) && !says(odd.h, UNSURE));
    odd.h.handle.dispose();

    const gone = await open(STEADY);
    gone.j.snap = { ...gone.j.snap, runs: [] };
    gone.j.fate = { status: 404, body: { code: 'not_found' } };
    await MADE.trash.press(gone.h);
    assert.ok(MADE.trash.made(gone.h), 'it was gone already');
    assert.ok(!gone.h.root.querySelector('[data-email-action="recover-run"]'));
    assert.ok(!gone.h.root.querySelector('.ss-notice.ok').textContent.includes('12'));
    gone.h.handle.dispose();
  });

  await test('messages brought back from trash are shown so when the reply was lost, and not when they weren’t', async () => {
    const { h, j } = await open(STEADY);
    await MADE.trash.press(h);
    j.fate = 'gone';
    await act(h, 'recover-run');
    assert.ok(says(h, UNSURE));
    assert.ok(!says(h, 'journal.window.sources.email.runs.receipt.recovered'));
    j.fate = 'cut';
    h.shell.say(true);
    await act(h, 'recover-run');
    assert.ok(!says(h, UNSURE));
    assert.ok(says(h, 'journal.window.sources.email.runs.receipt.recovered'));
    assert.strictEqual(j.made, 2);
    h.handle.dispose();
  });

  await test('messages that aren’t in trash any more, because a first copy of the request brought them back, are called back', async () => {
    const { h, j } = await open(STEADY);
    await MADE.trash.press(h);
    j.fate = { made: true, status: 200, body: { done: [], failed: ['t1', 't2', 't3'] } };
    await act(h, 'recover-run');
    assert.ok(says(h, 'journal.window.sources.email.runs.receipt.recovered'));
    assert.ok(!says(h, 'journal.window.sources.email.runs.receipt.recover.failed'));
    h.handle.dispose();
  });

  await test('messages of a sync that is still listed are called back only when they are back', async () => {
    const { h, j } = await open(STEADY);
    j.snap = { ...STEADY, runs: [{ ...RUNS[0], live_messages: 8, live_segments: 2 }] };
    j.fate = { status: 200, body: { success: true, moved_messages: 4, moved_segments: 1, failed_segments: 2, trash_ids: ['t1'] } };
    await MADE.trash.press(h);
    j.fate = 'gone';
    await act(h, 'recover-run');
    assert.ok(!says(h, 'journal.window.sources.email.runs.receipt.recovered'));
    assert.ok(says(h, UNSURE));
    h.shell.say(true);
    j.fate = 'cut';
    await act(h, 'recover-run');
    assert.ok(says(h, 'journal.window.sources.email.runs.receipt.recovered'));
    assert.ok(!says(h, UNSURE));
    h.handle.dispose();
  });

  await test('a sync that a newer one pushed off a full list isn’t called moved', async () => {
    const run = (id) => ({ ...RUNS[0], id });
    const listed = Array.from({ length: 49 }, (_, at) => run(`run_${at + 2}`)).concat(run('run_1'));
    const { h, j } = await open({ ...STEADY, runs: listed });
    let answer = null;
    j.fate = new Promise((resolve) => { answer = resolve; });
    await MADE.trash.press(h);
    j.snap = { ...j.snap, runs: [run('run_new'), ...listed.slice(0, 49)] };
    answer(LOST);
    await settle();
    assert.strictEqual(h.root.querySelectorAll('.ss-notice.ok').length, 0);
    assert.ok(says(h, UNSURE));
    h.handle.dispose();
  });

  await test('messages that could not be brought back are not called back, and another sync’s receipt is left as it is', async () => {
    const some = await open(STEADY);
    await MADE.trash.press(some.h);
    some.j.fate = { status: 200, body: { done: [], failed: ['t1'] } };
    await act(some.h, 'recover-run');
    assert.ok(says(some.h, 'journal.window.sources.email.runs.receipt.recover.failed'));
    assert.ok(!says(some.h, 'journal.window.sources.email.runs.receipt.recovered'));
    some.h.handle.dispose();

    const { h, j } = await open({ ...STEADY, runs: [...RUNS, { ...RUNS[0], id: 'run_2' }] });
    await MADE.trash.press(h);
    j.fate = 'late';
    await act(h, 'recover-run');
    j.fate = null;
    await press(h, '[data-trash-run="run_2"]');
    await press(h, '[data-modal-confirm]');
    j.land();
    await h.shell.show(false);
    await h.shell.show(true);
    await settle();
    assert.ok(h.root.querySelector('[data-trash-run="run_1"]'));
    assert.ok(!says(h, 'journal.window.sources.email.runs.receipt.recovered'));
    h.handle.dispose();
  });

  await test('a choice is confirmed only by the very one that was sent', async () => {
    for (const other of [
      { updated_at: 'before' },
      { range: '6m' },
      { types: ['replies'] },
      { attachments: 'both' },
      { keep_originals: true },
      {},
    ]) {
      const { h, j } = await open(STEADY);
      await act(h, 'open-widen');
      j.fate = 'gone';
      j.snap = { ...STEADY, choice: { ...STEADY.choice, updated_at: 'since', ...other } };
      await act(h, 'confirm-choice');
      const same = Object.keys(other).length === 0;
      assert.strictEqual(says(h, UNSURE), !same, JSON.stringify(other));
      assert.strictEqual(Boolean(h.root.querySelector('[data-email-action="cancel-widen"]')), !same, JSON.stringify(other));
      h.handle.dispose();
    }
  });

  await test('a check that is over before it could be confirmed is shown as made', async () => {
    const { h, j } = await open(STEADY);
    let answer = null;
    j.fate = new Promise((resolve) => { answer = resolve; });
    await act(h, 'check-now');
    j.snap = CHECKED;
    answer(LOST);
    await settle();
    assert.ok(!says(h, UNSURE) && !says(h, FAILED));
    h.handle.dispose();
  });

  await test('a check the journal made by itself before the press doesn’t pass for this one', async () => {
    for (const [now, fate, line] of [
      [CHECKED, 'gone', UNSURE],
      [CHECKED, { status: 409, body: { error: 'x', code: 'busy' } }, 'journal.window.sources.email.error.busy'],
      [{ ...STEADY, syncing: true }, 'gone', UNSURE],
    ]) {
      const { h, j } = await open(STEADY);
      j.snap = now;
      j.fate = fate;
      await act(h, 'check-now');
      assert.ok(says(h, line), line);
      assert.strictEqual(h.timers.size, now.syncing ? 1 : 0, 'what is running is followed');
      h.handle.dispose();
    }
  });

  await test('an owner who leaves before a check could go is told that it wasn’t sent', async () => {
    const { h, j } = await open(STEADY);
    let release = null;
    j.hold = new Promise((resolve) => { release = resolve; });
    await act(h, 'check-now');
    h.handle.dispose();
    release();
    await settle();
    assert.deepStrictEqual(j.sent, []);
    assert.deepStrictEqual(h.shell.notices.map((notice) => notice.title), [copy.render(NOT_SENT)]);
  });

  await test('a check goes only once the journal has said what is there, and a second press is a new one', async () => {
    const { h, j } = await open(STEADY);
    j.readFails = LOST;
    await act(h, 'check-now');
    assert.ok(says(h, NOT_SENT));
    assert.deepStrictEqual(j.sent, []);
    assert.strictEqual(h.root.querySelectorAll('button').filter((button) => button.disabled).length, 0);
    j.readFails = null;
    j.fate = 'gone';
    await act(h, 'check-now');
    assert.ok(says(h, UNSURE));
    assert.strictEqual(h.shell.questions.length, 0);
    // It was made after all, and is over.
    j.snap = CHECKED;
    j.fate = null;
    await act(h, 'check-now');
    assert.deepStrictEqual([j.sent.length, j.made, h.shell.questions.length], [2, 1, 0]);
    assert.ok(MADE.check.made(h));
    h.handle.dispose();
  });

  await test('a press that couldn’t go leaves the check before it open, and a later read still shows that one', async () => {
    const { h, j } = await open(STEADY);
    j.fate = 'late';
    await act(h, 'check-now');
    assert.ok(says(h, UNSURE));
    j.readFails = LOST;
    await act(h, 'check-now');
    assert.ok(says(h, UNSURE));
    assert.strictEqual(j.sent.length, 1);
    j.readFails = null;
    j.land();
    await h.shell.show(false);
    await h.shell.show(true);
    assert.ok(MADE.check.made(h) && !says(h, UNSURE));
    h.handle.dispose();
  });

  await test('a scan of a mailbox that has been disconnected isn’t called resumed', async () => {
    const { h, j } = await open(MADE.resumeScan.snap);
    j.snap = { ...j.snap, state: 'off', phase: 'disconnected', connected: false };
    j.fate = 'gone';
    await MADE.resumeScan.press(h);
    assert.deepStrictEqual(h.shell.endings, ['unconfirmed']);
    h.handle.dispose();
  });

  await test('a return while a change is out is read for once that change has ended', async () => {
    const { h, j } = await open(STEADY);
    let answer = null;
    j.fate = new Promise((resolve) => { answer = resolve; });
    await MADE.disconnect.press(h);
    await h.shell.show(false);
    j.snap = { ...STEADY, state: 'needs_attention', attention_reason: 'keyring_locked' };
    await h.shell.show(true);
    assert.strictEqual(pill(h), 'on');
    answer(REFUSED);
    await settle();
    assert.strictEqual(pill(h), 'needs_attention');
    h.handle.dispose();
  });

  await test('a refusal the journal gives before it begins is its reason, and one it can give afterwards isn’t', async () => {
    for (const [name, status, code, known, line = 'busy'] of [
      ['connect', 500, 'storage', false], ['connect', 409, 'busy', true],
      ['recoverPassword', 500, 'storage', false], ['recoverPassword', 409, 'busy', true],
      ['connect', 503, 'unreachable', true, 'unreachable'], ['recoverPassword', 502, 'protocol', true, 'action'],
      ['choice', 500, 'storage', false], ['check', 500, 'storage', false], ['resumeScan', 500, 'storage', false],
      ['disconnect', 409, 'busy', false], ['check', 409, 'busy', true], ['resumeScan', 409, 'busy', true],
    ]) {
      const { h, j } = await open(MADE[name].snap);
      j.fate = { status, body: { error: 'x', code } };
      await MADE[name].press(h);
      assert.strictEqual(says(h, UNSURE), !known, `${name} ${code}`);
      if (known) assert.ok(says(h, `journal.window.sources.email.error.${line}`));
      h.handle.dispose();
    }
  });

  await test('while a change is out nothing is polled, and a read from before its reply doesn’t undo it', async () => {
    const { h, j } = await open({ ...STEADY, syncing: true });
    let answer = null;
    j.fate = new Promise((resolve) => { answer = resolve; });
    await MADE.disconnect.press(h);
    await h.shell.wait(31000);
    assert.strictEqual(h.timers.size, 0);
    h.handle.dispose();

    const slow = await open(STEADY);
    slow.j.fate = new Promise((resolve) => { answer = resolve; });
    let release = null;
    await MADE.disconnect.press(slow.h);
    slow.j.hold = new Promise((resolve) => { release = resolve; });
    await slow.h.shell.wait(31000);
    slow.j.snap = { ...STEADY, state: 'off', phase: 'disconnected', connected: false, runs: [] };
    answer({ status: 200, body: { success: true, status: slow.j.snap } });
    await settle();
    release();
    await settle();
    assert.strictEqual(pill(slow.h), 'off');
    slow.h.handle.dispose();
  });

  await test('on a link slower than the poll there is one read at a time, and its answer is drawn', async () => {
    const { h, j } = await open({ ...STEADY, syncing: true });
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
    release({ status: 200, body: { ...STEADY, syncing: true, attention_reason: 'keyring_locked', state: 'needs_attention' } });
    await settle();
    assert.ok(pill(h) !== 'on', 'the late answer is drawn');
    await h.shell.tick();
    assert.strictEqual(asked, 2, 'and the next one follows');
    h.handle.dispose();
  });

  await test('missed and refused reads leave the page and its poll alone, and content after a failed first load is reported', async () => {
    const { h, j } = await open({ ...STEADY, syncing: true });
    j.readFails = LOST;
    for (let i = 0; i < 3; i += 1) await h.shell.tick();
    assert.strictEqual(pill(h), 'on');
    j.readFails = null;
    const pace = () => [...h.timers.values()].map((timer) => timer.ms);
    const quick = pace();
    j.snap = { ...j.snap, syncing: false, attention_reason: 'keyring_locked' };
    await h.shell.tick();
    assert.ok(pace().length === 1 && pace()[0] > quick[0], 'it asks less often once nothing is under way');
    j.snap = { ...j.snap, attention_reason: null };
    await h.shell.tick();
    await settle();
    assert.strictEqual(h.timers.size, 0);
    // The read after a change that was made.
    j.readFails = LOST;
    await MADE.trash.press(h);
    assert.ok(says(h, 'journal.window.sources.email.title') && pill(h) === 'on');
    assert.ok(!says(h, 'journal.window.sources.email.error.load'));
    j.readFails = REFUSED;
    await h.shell.show(false);
    await h.shell.show(true);
    await settle();
    assert.strictEqual(h.location.href, '/', 'the shell takes a page whose access has ended away');
    assert.ok(pill(h) === 'on' && !says(h, 'journal.window.sources.email.error.load'));
    j.readFails = null;
    j.snap = { ...STEADY, syncing: true };
    await h.shell.show(false);
    await h.shell.show(true);
    await settle();
    j.readFails = REFUSED;
    await h.shell.tick();
    j.readFails = null;
    j.snap = { ...j.snap, state: 'needs_attention', attention_reason: 'keyring_locked' };
    await h.shell.tick();
    assert.strictEqual(pill(h), 'needs_attention', 'the poll goes on');
    h.handle.dispose();

    const first = await open(STEADY, { status: 500, body: {} });
    assert.ok(says(first.h, 'journal.window.sources.email.error.load'));
    first.j.readFails = null;
    await act(first.h, 'retry-load');
    assert.deepStrictEqual(first.h.ready, ['error', 'content']);
    first.h.handle.dispose();
  });

  await test('a redraw keeps focus and caret, and a finished change leaves an open question open', async () => {
    const { h, j } = await open(NONE);
    const field = h.root.querySelector('#email-address');
    field.input('maya@example.com');
    field.focus();
    field.setSelectionRange(2, 4);
    j.snap = { ...NONE, microsoft_sign_in_offered: true };
    await h.shell.show(false);
    await h.shell.show(true);
    await settle();
    const again = h.root.querySelector('#email-address');
    assert.ok(again !== field && h.doc.activeElement === again);
    assert.deepStrictEqual([again.value, again.selectionStart, again.selectionEnd], ['maya@example.com', 2, 4]);
    h.handle.dispose();

    const late = await open(STEADY);
    late.j.fate = 'late';
    await act(late.h, 'check-now');
    await act(late.h, 'disconnect');
    const question = late.h.root.querySelector('[data-modal-confirm]');
    late.j.land();
    await late.h.shell.show(false);
    await late.h.shell.show(true);
    await settle();
    assert.ok(late.h.root.querySelector('[data-modal-confirm]') === question);
    late.h.handle.dispose();
  });

  // A press the owner is told is in doubt, and what answers it afterwards.
  const inDoubt = async (name, snap, opts) => {
    const box = await open(snap || MADE[name].snap, null, opts);
    let answer = null;
    box.j.fate = new Promise((resolve) => { answer = resolve; });
    await MADE[name].press(box.h);
    await box.h.shell.wait(181000);
    await box.h.shell.wait(181000);
    assert.ok(says(box.h, UNSURE), name);
    box.j.fate = null;
    return { ...box, async reply(body, status = 200) { answer({ status, body }); await settle(); } };
  };
  const statusReads = (h) => h.requests.filter((one) => one.method === 'GET' && one.url === '/app/sources/api/email').length;
  const pickType = async (h, type, on) => {
    const box = h.root.querySelector(`[data-type="${type}"]`).querySelector('input');
    box.checked = on;
    box.change();
    await settle();
  };
  const isEditing = (h) => Boolean(h.root.querySelector('[data-email-action="cancel-widen"]'));

  await test('a reply that comes after the owner was told of the doubt ends it, and what the journal has by now is drawn', async () => {
    const { h, j, reply } = await inDoubt('choice');
    await MADE.disconnect.press(h);
    const before = statusReads(h);
    await reply({ success: true, status: { ...STEADY, syncing: true } });
    assert.strictEqual(pill(h), 'off');
    assert.strictEqual(statusReads(h) - before, 1, 'one new read');
    assert.strictEqual(h.timers.size, 0);
    assert.ok(!says(h, UNSURE));
    assert.strictEqual(j.sent.length, 2);
    h.handle.dispose();

    // The words are about the newest press.
    const two = await inDoubt('check');
    two.j.fate = 'gone';
    await MADE.disconnect.press(two.h);
    assert.ok(says(two.h, UNSURE));
    await two.reply({ success: true, status: { ...STEADY, syncing: true } });
    assert.ok(says(two.h, UNSURE), 'the newer one is still in doubt');
    await two.h.shell.show(false);
    await two.h.shell.show(true);
    two.h.handle.dispose();

    // A reason for the older one says nothing about the newer.
    const late = await inDoubt('check');
    await MADE.disconnect.press(late.h);
    await late.reply({ code: 'busy' }, 409);
    assert.ok(pill(late.h) === 'off' && !says(late.h, 'journal.window.sources.email.error.busy'));
    late.h.handle.dispose();

    // Stopped part-way.
    const part = await inDoubt('choice');
    const reads = statusReads(part.h);
    await part.reply({ code: 'cancelled', error: 'x' });
    assert.ok(says(part.h, FAILED) && !says(part.h, UNSURE) && !MADE.choice.made(part.h, part.j));
    assert.strictEqual(statusReads(part.h) - reads, 1, 'one new read');
    part.h.handle.dispose();

    const other = await inDoubt('choice');
    other.j.fate = 'gone';
    await MADE.disconnect.press(other.h);
    await other.reply({ code: 'cancelled', error: 'x' });
    assert.ok(says(other.h, UNSURE) && !says(other.h, FAILED), 'the newer one is still in doubt');
    other.h.handle.dispose();
  });

  await test('a late reply to a choice that isn’t so any more leaves the editor open', async () => {
    const { h, j } = await open(STEADY);
    await act(h, 'open-widen');
    await pickType(h, 'forwards', false);
    let answer = null;
    j.fate = new Promise((resolve) => { answer = resolve; });
    await act(h, 'confirm-choice');
    await h.shell.wait(31000);
    await h.shell.wait(31000);
    assert.ok(says(h, UNSURE));
    answer({ status: 200, body: { success: true, status: { ...STEADY, syncing: true } } });
    await settle();
    assert.ok(isEditing(h) && !says(h, UNSURE));
    h.handle.dispose();
  });

  await test('messages moved to trash with a late reply can be brought back, and a newer move keeps its own line', async () => {
    const MOVED = { success: true, moved_messages: 12, moved_segments: 3, failed_segments: 0, trash_ids: ['t1', 't2', 't3'] };
    const { h, j, reply } = await inDoubt('trash', { ...STEADY, runs: [...RUNS, { ...RUNS[0], id: 'run_2' }] });
    j.snap = { ...j.snap, runs: [{ ...RUNS[0], id: 'run_2' }] };
    const before = statusReads(h);
    await reply(MOVED);
    assert.ok(h.root.querySelector('[data-email-action="recover-run"]') && !says(h, UNSURE));
    assert.strictEqual(statusReads(h) - before, 1, 'one new read');

    // Bringing them back can be answered late as well.
    let answer = null;
    j.fate = new Promise((resolve) => { answer = resolve; });
    await act(h, 'recover-run');
    await h.shell.wait(31000);
    await h.shell.wait(31000);
    j.fate = 'gone';
    await MADE.check.press(h);
    assert.ok(says(h, UNSURE));
    const then = statusReads(h);
    answer({ status: 200, body: { done: ['t1', 't2', 't3'], failed: [] } });
    await settle();
    assert.ok(says(h, UNSURE), 'the newer one is still in doubt');
    assert.strictEqual(statusReads(h) - then, 1, 'one new read');
    h.handle.dispose();

    // The owner can press again while it is out. That press only waits for it.
    const back = await inDoubt('trash');
    back.j.snap = { ...back.j.snap, runs: [] };
    await back.reply(MOVED);
    let found = null;
    back.j.fate = new Promise((resolve) => { found = resolve; });
    await act(back.h, 'recover-run');
    await back.h.shell.wait(31000);
    await back.h.shell.wait(31000);
    assert.ok(says(back.h, UNSURE));
    await act(back.h, 'recover-run');
    back.j.snap = { ...back.j.snap, runs: RUNS };
    found({ status: 200, body: { done: [], failed: ['t1', 't2', 't3'] } });
    await settle();
    assert.ok(says(back.h, 'journal.window.sources.email.runs.receipt.recovered') && !says(back.h, UNSURE));
    assert.strictEqual(back.j.sent.length, 2);
    back.h.handle.dispose();

    const one = await inDoubt('trash');
    one.j.fate = 'gone';
    await MADE.check.press(one.h);
    await one.reply(MOVED);
    assert.ok(says(one.h, UNSURE), 'the newer one is still in doubt');
    one.h.handle.dispose();

    const two = await inDoubt('trash', { ...STEADY, runs: [...RUNS, { ...RUNS[0], id: 'run_2' }] });
    await press(two.h, '[data-trash-run="run_2"]');
    await press(two.h, '[data-modal-confirm]');
    two.j.snap = { ...two.j.snap, runs: [] };
    await two.reply({ success: true, moved_messages: 7, moved_segments: 1, failed_segments: 0, trash_ids: ['old'] });
    await act(two.h, 'recover-run');
    assert.deepStrictEqual(two.h.requests.filter((one) => one.url.endsWith('/trash/recover')).map((one) => one.body.ids), [['t1', 't2', 't3']]);
    two.h.handle.dispose();
  });

  await test('a disconnect that turns out to be made leaves a sign-in begun since alone', async () => {
    const { h, j, reply } = await inDoubt('disconnect', { ...STEADY, state: 'needs_attention', phase: 'needs_attention', attention_reason: 'gmail_sign_in_stopped', auth_mode: 'gmail_api', gmail_sign_in_offered: true });
    j.fate = { status: 200, body: { attempt_id: 'at-1', authorize_url: 'https://accounts.example/auth', expected_state: 's', redirect_uri: 'r' } };
    await act(h, 'gmail-reconnect');
    j.snap = { ...STEADY, connected: false, state: 'off', phase: 'disconnected' };
    await reply({ success: true, status: { ...STEADY, connected: false, state: 'off', phase: 'disconnected' } });
    assert.strictEqual(pill(h), 'off');
    assert.deepStrictEqual(j.sent, ['disconnect', 'start'], 'it isn’t called off');
    h.handle.dispose();
  });

  await test('picks the owner changed after a choice was sent stay open, and those that were sent close', async () => {
    for (const how of ['slow', 'late']) {
      for (const newer of [true, false]) {
        const { h, j } = await open(STEADY);
        await act(h, 'open-widen');
        await pickType(h, 'forwards', false);
        j.fate = how;
        await act(h, 'confirm-choice');
        if (newer) await pickType(h, 'new_messages', false);
        if (how === 'slow') j.answer();
        else {
          j.land();
          await h.shell.show(false);
          await h.shell.show(true);
        }
        await settle();
        assert.strictEqual(isEditing(h), newer, `${how} ${newer}`);
        assert.strictEqual(j.snap.choice.types.join(), 'replies,new_messages');
        if (newer) {
          assert.ok(!h.root.querySelector('[data-type="new_messages"]').querySelector('input').checked);
          // Nor do they go while the sent choice is brought in.
          j.snap = { ...j.snap, phase: 'fetching' };
          await h.shell.tick();
          j.snap = { ...j.snap, phase: 'steady', syncing: false };
          await h.shell.tick();
          assert.ok(isEditing(h) && !h.root.querySelector('[data-type="new_messages"]').querySelector('input').checked);
        }
        h.handle.dispose();
      }
    }
  });

  await test('a disconnect or a move to trash isn’t asked about while another change is on its way', async () => {
    for (const ask of ['[data-email-action="disconnect"]', '[data-trash-run="run_1"]']) {
      const { h, j } = await open(STEADY);
      j.fate = 'slow';
      await act(h, 'check-now');
      const asked = h.root.querySelector(ask);
      asked.click();
      await settle();
      assert.ok(!h.root.querySelector('[data-modal-confirm]'), ask);
      assert.ok(!h.requests.some((one) => one.url.endsWith('/delete')), 'nor read about');
      j.answer();
      await settle();
      j.snap = CHECKED;
      await h.shell.tick();
      j.fate = null;
      await press(h, ask);
      await press(h, '[data-modal-confirm]');
      assert.strictEqual(j.sent.length, 2, ask);
      h.handle.dispose();
    }
  });

  await test('a move to trash isn’t asked about when something else began while it was read about', async () => {
    const { h, j } = await open(STEADY);
    let release = null;
    j.wait = new Promise((resolve) => { release = resolve; });
    await press(h, '[data-trash-run="run_1"]');
    j.fate = 'slow';
    await act(h, 'check-now');
    release();
    await settle();
    assert.ok(!h.root.querySelector('[data-modal-confirm]'));
    j.answer();
    await settle();
    h.handle.dispose();
  });

  await test('a check answered busy after a first copy began it is shown as made, and one that found another running isn’t', async () => {
    const BUSY = 'journal.window.sources.email.error.busy';
    const begun = await open(STEADY);
    begun.j.fate = { status: 409, body: { code: 'busy' }, made: true };
    await act(begun.h, 'check-now');
    assert.ok(MADE.check.made(begun.h) && !says(begun.h, BUSY));
    begun.h.handle.dispose();

    const { h, j } = await open(STEADY);
    j.fate = { status: 409, body: { code: 'busy' } };
    await act(h, 'check-now');
    assert.ok(says(h, BUSY) && !says(h, UNSURE) && !MADE.check.made(h));
    h.handle.dispose();
  });

  // ---- Signing in with a browser ----

  const ADDRESS = 'app.solstone:/callback?code=once-only';
  const OFFERED = { ...NONE, gmail_sign_in_offered: true };
  const MICROSOFT = { ...NONE, microsoft_sign_in_offered: true };
  const EXCHANGE = 'journal.window.sources.email.gmail.error.exchange';
  // The app's own step hands the address back. `j.back` holds it until then.
  const nativeBroker = (j) => ({
    async run({ start, finish }) {
      const started = await start({ redirectUri: 'app.solstone:/callback' });
      if (!started.available) return { ok: false, outcome: 'unavailable' };
      await j.back;
      j.fate = j.then || null;
      const result = await finish({ attemptId: started.attemptId, callbackUrl: ADDRESS });
      return { ok: true, strategy: 'native_broker', result };
    },
    cancelActive() {},
  });
  // The journal hears from the provider itself, and the page waits.
  const waitingBroker = {
    async run({ start, waitForCompletion }) {
      const started = await start({ redirectUri: null });
      if (!started.available) return { ok: false, outcome: 'unavailable' };
      const result = await waitForCompletion({ attemptId: started.attemptId, strategy: 'journal_loopback' });
      return { ok: result.ok, strategy: 'journal_loopback', result };
    },
    cancelActive() {},
  };
  const kept = new Map();
  const storage = { getItem: (key) => kept.get(key) ?? null, setItem: (key, value) => kept.set(key, value), removeItem: (key) => kept.delete(key) };
  const offer = async (snap = OFFERED) => {
    kept.clear();
    return open(snap, null, { oauthBroker: waitingBroker, sessionStorage: storage });
  };
  const signIn = async (h) => {
    if (h.root.querySelector('[data-email-action="gmail-connect"]')) return act(h, 'gmail-connect');
    await press(h, '[data-provider="microsoft"]');
    return act(h, 'microsoft-connect');
  };
  const waiting = async (snap) => {
    const box = await offer(snap);
    await signIn(box.h);
    assert.strictEqual(box.h.root.querySelectorAll('[data-oauth-waiting], [data-microsoft-device-code]').length, 1);
    return box;
  };
  // As with the app's own broker, which asks the owner for the address when it
  // can't hear of it. The page doesn't ask the journal meanwhile.
  const pasting = async () => {
    kept.clear();
    const box = await open(OFFERED, null, { useRealBroker: true, sessionStorage: storage });
    await signIn(box.h);
    assert.ok(box.h.root.querySelector('[data-oauth-waiting]'));
    return box;
  };
  const paste = async (h, address = ADDRESS) => {
    h.root.querySelector('#email-oauth-callback-url').input(address);
    await act(h, 'oauth-paste-submit');
  };
  const reads = (h) => h.requests.filter((one) => one.method === 'GET' && one.url === '/app/sources/api/email').length;
  const isWaiting = (h) => Boolean(h.root.querySelector('[data-email-action="oauth-cancel"]'));
  const works = (h) => h.root.querySelectorAll('button').every((button) => !button.disabled);
  // Waiting, with everything the owner can do about it.
  const canGoOn = (h) => ['oauth-paste-submit', 'oauth-cancel'].every((name) => {
    const button = h.root.querySelector(`[data-email-action="${name}"]`);
    return Boolean(button) && !button.disabled;
  });
  // Neither the page, its storage, its address nor what it told the owner has it.
  const holds = (h, once) => {
    const every = (el) => [el, ...el.children.flatMap(every)];
    const drawn = every(h.doc.body).map((el) => [el.textContent, el.value, ...el.attrs.values()].join(' ')).join(' ');
    return [drawn, JSON.stringify([...kept]), h.location.href, JSON.stringify(h.shell.notices), JSON.stringify(h.shell.questions.map((one) => one.message))]
      .some((place) => place.includes(once));
  };

  for (const fate of ['500', 'cut', 'silent', 'gone']) {
    await test(`sign-in, start: with no reply (${fate}) it is in doubt, nothing goes by itself, and the next press begins a new one`, async () => {
      const { h, j } = await offer();
      j.fate = fate;
      await signIn(h);
      assert.ok(says(h, UNSURE) && !says(h, EXCHANGE), h.root.textContent.slice(0, 300));
      assert.ok(works(h) && !isWaiting(h));
      j.fate = null;
      await h.shell.tick();
      await h.shell.show(false);
      await h.shell.show(true);
      assert.deepStrictEqual(j.sent, ['start']);
      await signIn(h);
      assert.deepStrictEqual([j.sent, h.shell.questions.length], [['start', 'start'], 0]);
      assert.ok(isWaiting(h) && !says(h, UNSURE));
      await paste(h);
      assert.strictEqual(pill(h), 'on');
      h.handle.dispose();
    });
  }

  await test('sign-in, start: a reason the journal gives is told, and nothing else is', async () => {
    for (const [status, code, key] of [
      [409, 'busy', EXCHANGE], [503, 'unreachable', 'journal.window.sources.email.gmail.error.network'], [502, 'exchange_failed', EXCHANGE],
    ]) {
      const { h, j } = await offer();
      j.fate = { status, body: { error: 'x', code } };
      await signIn(h);
      assert.ok(says(h, key) && !says(h, UNSURE), code);
      h.handle.dispose();
    }
    const { h, j } = await offer();
    j.fate = REFUSED;
    await signIn(h);
    assert.ok(h.root.textContent.includes('access has ended here') && !says(h, EXCHANGE) && !says(h, UNSURE));
    h.handle.dispose();
  });

  await test('sign-in, start: one that never left is said not to be sent, and the next press begins one', async () => {
    for (const snap of [OFFERED, MICROSOFT]) {
      const { h, j } = await offer(snap);
      j.fate = 'barred';
      await signIn(h);
      assert.ok(says(h, NOT_SENT) && !says(h, UNSURE) && works(h) && !isWaiting(h));
      j.fate = null;
      await signIn(h);
      assert.ok(isWaiting(h) && !says(h, NOT_SENT));
      assert.deepStrictEqual([j.sent, h.shell.questions.length], [['start'], 0]);
      h.handle.dispose();
    }
  });

  for (const behind of [true, false]) {
    await test(`sign-in, start: locked while it is out, and answered ${behind ? 'behind the lock' : 'after the unlock'}: in doubt, and only a press begins another`, async () => {
      const { h, j } = await offer();
      j.fate = 'held';
      await signIn(h);
      await h.shell.lock();
      const drawn = h.root.textContent;
      const before = reads(h);
      if (behind) j.answer();
      await h.shell.flush();
      assert.deepStrictEqual([h.root.textContent, reads(h), j.asked], [drawn, before, 0]);
      await h.shell.unlock();
      if (!behind) j.answer();
      await h.shell.flush();
      assert.strictEqual(reads(h) - before, 1, 'one new read');
      assert.ok(says(h, UNSURE) && works(h) && !isWaiting(h));
      assert.deepStrictEqual([j.sent, h.shell.notices.length], [['start'], 0]);
      j.fate = null;
      h.shell.say(true);
      await signIn(h);
      assert.ok(isWaiting(h) && j.sent.length === 2);
      h.handle.dispose();
    });
  }

  await test('sign-in, start: the owner went to another tab and back, or left the page', async () => {
    const away = await offer();
    away.j.fate = 'held';
    await signIn(away.h);
    const before = reads(away.h);
    await away.h.shell.show(false);
    await away.h.shell.show(true);
    assert.strictEqual(reads(away.h), before, 'not while it is out');
    away.j.answer();
    await away.h.shell.flush();
    assert.ok(isWaiting(away.h) && !says(away.h, UNSURE));
    assert.deepStrictEqual([away.j.sent, reads(away.h) - before], [['start'], 1]);
    away.h.handle.dispose();

    const { h, j } = await offer();
    j.fate = 'held';
    await signIn(h);
    h.handle.dispose();
    j.answer();
    await settle();
    assert.deepStrictEqual([j.sent, h.shell.notices.length], [['start'], 0]);
    j.fate = null;
    h.shell.mount('email', h.root, () => {});
    await settle();
    await signIn(h);
    assert.ok(isWaiting(h) && j.sent.length === 2 && h.shell.questions.length === 0);
    h.handle.dispose();
  });

  for (const [who, snap] of [['Google', OFFERED], ['Microsoft', MICROSOFT]]) {
    for (const fate of ['500', 'cut', 'silent']) {
      await test(`sign-in with ${who}, finish: made, and its reply lost (${fate}), the mailbox is shown`, async () => {
        const { h, j } = await waiting(snap);
        j.fate = fate;
        await paste(h);
        assert.strictEqual(pill(h), 'on', h.root.textContent.slice(0, 300));
        assert.ok(!says(h, UNSURE) && !says(h, 'journal.window.sources.email.oauth.error.callback'));
        assert.deepStrictEqual(j.sent, ['start', 'finish']);
        h.handle.dispose();
      });
    }

    await test(`sign-in with ${who}, finish: with no answer it is watched on, and the same address goes again only when the owner says so`, async () => {
      const { h, j } = await waiting(snap);
      j.fate = 'gone';
      await paste(h);
      assert.ok(says(h, UNSURE) && canGoOn(h));
      assert.ok(!says(h, 'journal.window.sources.email.oauth.error.callback'));
      await h.shell.tick();
      assert.ok(isWaiting(h));
      j.fate = null;
      await act(h, 'oauth-paste-submit');
      assert.deepStrictEqual([j.sent, h.shell.questions.length], [['start', 'finish'], 1]);
      await paste(h);
      assert.deepStrictEqual([j.sent, h.shell.questions.length], [['start', 'finish'], 2]);
      h.shell.say(true);
      await paste(h);
      assert.deepStrictEqual(j.sent, ['start', 'finish', 'finish']);
      assert.strictEqual(pill(h), 'on');
      h.handle.dispose();

      const late = await waiting(snap);
      late.j.fate = 'late';
      await paste(late.h);
      assert.ok(says(late.h, UNSURE));
      late.j.land();
      await late.h.shell.tick();
      assert.ok(pill(late.h) === 'on' && !says(late.h, UNSURE));
      late.h.handle.dispose();
    });
  }

  await test('sign-in, finish: what the app hands back and gets no reply for is watched to its end', async () => {
    for (const [then, end] of [['500', 'on'], ['cut', 'on'], ['silent', 'on'], ['late', 'waits'], ['gone', 'waits'], ['barred', 'ends']]) {
      const { h, j } = await offer();
      h.win.solstoneOAuthBroker = nativeBroker(j);
      j.then = then;
      await signIn(h);
      if (end === 'ends') {
        assert.ok(says(h, NOT_SENT) && !isWaiting(h) && works(h));
        assert.deepStrictEqual(j.sent, ['start']);
        h.handle.dispose();
        continue;
      }
      if (end === 'waits') {
        assert.ok(isWaiting(h) && says(h, UNSURE) && !says(h, EXCHANGE), then);
        if (then === 'late') j.land();
        else j.attempt = { ...j.attempt, state: 'failed', reason: 'denied', error_code: 'denied' };
        await h.shell.tick();
      }
      if (then === 'gone') assert.ok(says(h, 'journal.window.sources.email.gmail.error.denied') && !isWaiting(h) && !says(h, UNSURE));
      else assert.strictEqual(pill(h), 'on', then);
      assert.deepStrictEqual(j.sent, ['start', 'finish']);
      h.handle.dispose();
    }
  });

  await test('sign-in, finish: one that never left is said not to be sent, and can go again', async () => {
    const { h, j } = await waiting();
    j.fate = 'barred';
    await paste(h);
    assert.ok(says(h, NOT_SENT) && !says(h, UNSURE), h.root.textContent.slice(0, 400));
    assert.ok(canGoOn(h));
    j.fate = null;
    await h.shell.tick();
    assert.deepStrictEqual(j.sent, ['start']);
    await paste(h);
    assert.deepStrictEqual([j.sent, h.shell.questions.length, pill(h)], [['start', 'finish'], 0, 'on']);
    h.handle.dispose();
  });

  await test('sign-in, finish: a reason the journal gives is told, and an address it has already is watched', async () => {
    const { h, j } = await waiting();
    j.fate = { status: 400, body: { code: 'callback_invalid', reason: 'callback_invalid' } };
    const before = reads(h);
    await paste(h);
    assert.ok(says(h, 'journal.window.sources.email.oauth.error.callback') && isWaiting(h) && !says(h, UNSURE));
    assert.strictEqual(reads(h), before, 'the reason is told without a read');
    for (const code of ['busy', 'signed_in']) {
      j.fate = { status: code === 'busy' ? 409 : 400, body: { code } };
      await paste(h, `${ADDRESS}-${code}`);
      assert.ok(isWaiting(h) && says(h, UNSURE), code);
      h.shell.say(true);
    }
    j.fate = { status: 400, body: { code: 'signed_in' }, made: true };
    await paste(h);
    assert.strictEqual(pill(h), 'on');
    h.handle.dispose();
  });

  for (const behind of [true, false]) {
    await test(`sign-in, finish: locked while it is out, and answered ${behind ? 'behind the lock' : 'after the unlock'}: the mailbox is shown`, async () => {
      const { h, j } = await waiting();
      j.fate = 'held';
      await paste(h);
      const before = [reads(h), j.asked];
      await h.shell.lock();
      const drawn = h.root.textContent;
      if (behind) j.answer();
      await h.shell.tick();
      assert.deepStrictEqual([h.root.textContent, reads(h), j.asked], [drawn, ...before], 'nothing is read or told behind the lock');
      await h.shell.unlock();
      if (!behind) j.answer();
      await h.shell.flush();
      assert.strictEqual(pill(h), 'on');
      assert.deepStrictEqual([j.sent, j.asked - before[1], h.shell.notices.length], [['start', 'finish'], 1, 0]);
      h.handle.dispose();
    });
  }

  await test('sign-in, finish: locked while it is out and not made, it is in doubt and still watched', async () => {
    const { h, j } = await waiting();
    j.fate = 'slow';
    await paste(h);
    await h.shell.lock();
    await h.shell.unlock();
    assert.ok(says(h, UNSURE) && canGoOn(h));
    assert.strictEqual(h.root.querySelector('#email-oauth-callback-url').value, ADDRESS);
    j.answer();
    await h.shell.tick();
    assert.strictEqual(pill(h), 'on');
    assert.deepStrictEqual(j.sent, ['start', 'finish']);
    h.handle.dispose();
  });

  // Holds a step of the app's until the lock has come, and maybe gone.
  const overLock = async (h, ended, go) => {
    await h.shell.lock();
    if (ended) await h.shell.unlock();
    go();
    await h.shell.tick();
    if (!ended) await h.shell.unlock();
    await h.shell.flush();
  };
  for (const ended of [false, true]) {
    const when = ended ? 'after a lock that is over' : 'behind a lock';

    await test(`sign-in, finish: an address the app hands back ${when} waits in its field, and goes once the owner says so`, async () => {
      const { h, j } = await offer();
      h.win.solstoneOAuthBroker = nativeBroker(j);
      let back = null;
      j.back = new Promise((resolve) => { back = resolve; });
      await signIn(h);
      await overLock(h, ended, () => {
        back();
        if (!ended) assert.ok(!holds(h, 'once-only'));
      });
      assert.deepStrictEqual(j.sent, ['start']);
      assert.ok(says(h, NOT_SENT) && !says(h, UNSURE) && canGoOn(h));
      assert.strictEqual(h.root.querySelector('#email-oauth-callback-url').value, ADDRESS);
      assert.ok(h.root.querySelector('[data-oauth-paste-fold]').open);
      await act(h, 'oauth-paste-submit');
      assert.deepStrictEqual([j.sent, h.shell.questions.length, pill(h)], [['start', 'finish'], 0, 'on']);
      h.handle.dispose();
    });

    await test(`sign-in: a step that comes up ${when} doesn’t go by itself`, async () => {
      for (const [snap, before, step] of [
        [OFFERED, 0, (run) => run.start({ redirectUri: null })],
        [MICROSOFT, 1, (run) => run.start({ redirectUri: null })],
        [MICROSOFT, 1, (run) => run.startDeviceCode({})],
      ]) {
        const { h, j } = await offer(snap);
        let ready = null;
        const wait = new Promise((resolve) => { ready = resolve; });
        h.win.solstoneOAuthBroker = {
          async run(steps) {
            j.fate = { status: 400, body: { code: 'invalid_redirect_uri' } };
            if (before) await steps.start({ redirectUri: 'app.solstone:/callback' });
            j.fate = null;
            await wait;
            const { available } = await step(steps);
            return { ok: false, outcome: available ? 'cancelled' : 'unavailable' };
          },
          cancelActive() {},
        };
        await signIn(h);
        await overLock(h, ended, ready);
        assert.strictEqual(j.sent.length, before);
        assert.ok(says(h, NOT_SENT) && !isWaiting(h) && works(h));
        h.win.solstoneOAuthBroker = waitingBroker;
        await signIn(h);
        assert.ok(isWaiting(h) && j.sent.length === before + 1, 'the next press goes');
        h.handle.dispose();
      }
    });

    await test(`sign-in: one the app gives up ${when} isn’t called off by itself`, async () => {
      for (const outcome of ['error', 'cancelled', 'thrown']) {
        const { h, j } = await offer();
        let give = null;
        const wait = new Promise((resolve) => { give = resolve; });
        h.win.solstoneOAuthBroker = {
          async run({ start }) {
            await start({ redirectUri: 'app.solstone:/callback' });
            await wait;
            if (outcome === 'thrown') throw new Error('the app is gone');
            return { ok: false, strategy: 'native_broker', outcome };
          },
          cancelActive() {},
        };
        await signIn(h);
        await overLock(h, ended, give);
        assert.deepStrictEqual(j.sent, ['start'], outcome);
        assert.ok(!isWaiting(h) && works(h), outcome);
        h.handle.dispose();
      }
    });
  }

  await test('a disconnect found to be made only after a lock leaves the sign-in begun before it, and calls nothing off', async () => {
    const { h, j } = await open({ ...STEADY, state: 'needs_attention', phase: 'needs_attention', attention_reason: 'gmail_sign_in_stopped', auth_mode: 'gmail_api', gmail_sign_in_offered: true });
    h.win.solstoneOAuthBroker = nativeBroker(j);
    let back = null;
    j.back = new Promise((resolve) => { back = resolve; });
    await act(h, 'gmail-reconnect');
    j.fate = 'held';
    await MADE.disconnect.press(h);
    await h.shell.lock();
    await h.shell.unlock();
    await h.shell.tick();
    assert.deepStrictEqual([pill(h), j.sent], ['off', ['start', 'disconnect']]);
    j.fate = null;
    back();
    await h.shell.flush();
    assert.ok(canGoOn(h) && j.sent.length === 2);
    h.handle.dispose();
  });

  await test('sign-in: a page that is only hidden goes on with it, also when a PIN covers it', async () => {
    const { h, j } = await offer();
    h.win.solstoneOAuthBroker = nativeBroker(j);
    let back = null;
    j.back = new Promise((resolve) => { back = resolve; });
    await signIn(h);
    h.win.solDashboardLock = { covered: true };
    await h.shell.show(false);
    back();
    await settle();
    assert.deepStrictEqual(j.sent, ['start', 'finish']);
    h.handle.dispose();
  });

  await test('sign-in, finish: the owner went to another tab and back, or left the page', async () => {
    const away = await waiting();
    away.j.fate = 'held';
    await paste(away.h);
    const before = reads(away.h);
    await away.h.shell.show(false);
    await away.h.shell.show(true);
    assert.strictEqual(reads(away.h), before, 'not while it is out');
    away.j.answer();
    await away.h.shell.flush();
    assert.strictEqual(pill(away.h), 'on');
    assert.ok(reads(away.h) - before <= 1);
    assert.deepStrictEqual(away.j.sent, ['start', 'finish']);
    away.h.handle.dispose();

    const { h, j } = await waiting();
    j.fate = 'slow';
    await paste(h);
    const { answer } = j;
    j.fate = null;
    h.handle.dispose();
    await settle();
    assert.deepStrictEqual(j.sent, ['start', 'finish', 'cancel'], 'leaving calls it off, as before');
    answer();
    await settle();
    h.shell.mount('email', h.root, () => {});
    await settle();
    assert.ok(!holds(h, 'once-only'));
    assert.strictEqual(pill(h), 'on', 'the page shows what the journal has');
    h.handle.dispose();
  });

  await test('sign-in: a mailbox saved before the last step failed is shown, and one that was there before is no proof', async () => {
    const signedIn = { ...STEADY, gmail_sign_in_offered: true, auth_mode: 'gmail_api' };
    const failed = (j, code) => { j.attempt = { ...j.attempt, state: 'failed', reason: code, error_code: code }; };
    for (const [code, now, shown] of [
      ['storage', signedIn, true],
      ['storage', { ...signedIn, state: 'needs_attention', phase: 'needs_attention', attention_reason: 'gmail_sign_in_needed' }, false],
      ['storage', { ...signedIn, auth_mode: 'password' }, false],
      ['denied', OFFERED, false],
    ]) {
      const { h, j } = await waiting();
      failed(j, code);
      j.snap = now;
      await h.shell.tick();
      assert.strictEqual(says(h, code === 'denied' ? 'journal.window.sources.email.gmail.error.denied' : EXCHANGE), !shown, JSON.stringify([code, now.state, now.auth_mode]));
      if (shown) assert.strictEqual(pill(h), 'on');
      assert.ok(!isWaiting(h));
      h.handle.dispose();
    }

    // The same from a pasted address: the reply gives the reason.
    const { h, j } = await waiting();
    j.fate = { status: 400, body: { code: 'imap_failed', reason: 'storage' } };
    j.snap = signedIn;
    await paste(h);
    assert.strictEqual(pill(h), 'on');
    h.handle.dispose();
  });

  await test('sign-in: done, but told without its mailbox, that is read, and it is never called expired', async () => {
    for (const snap of [OFFERED, MICROSOFT]) {
      for (const fails of [null, LOST]) {
        const { h, j } = await waiting(snap);
        j.unsaid = true;
        j.readFails = fails;
        await paste(h);
        if (fails) assert.ok(says(h, UNSURE) && !says(h, 'journal.window.sources.email.gmail.error.expired'));
        else assert.strictEqual(pill(h), 'on');
        h.handle.dispose();

        const polled = await waiting(snap);
        polled.j.unsaid = true;
        polled.j.fate = 'late';
        await paste(polled.h);
        polled.j.land();
        polled.j.readFails = fails;
        await polled.h.shell.tick();
        if (fails) {
          assert.ok(says(polled.h, UNSURE), polled.h.root.textContent.slice(0, 300));
          assert.ok(!says(polled.h, 'journal.window.sources.email.gmail.error.expired') && !says(polled.h, 'journal.window.sources.email.microsoft.error.expired'));
        } else assert.strictEqual(pill(polled.h), 'on');
        polled.h.handle.dispose();
      }
    }
  });

  for (const fate of ['500', 'cut', 'silent']) {
    await test(`sign-in, cancel: made, and its reply lost (${fate}), it is called off`, async () => {
      for (const snap of [OFFERED, MICROSOFT]) {
        const { h, j } = await waiting(snap);
        j.fate = fate;
        await act(h, 'oauth-cancel');
        assert.ok(!isWaiting(h) && !says(h, UNSURE) && works(h));
        assert.deepStrictEqual(j.sent, ['start', 'cancel']);
        assert.deepStrictEqual(j.bodies[1], { attempt_id: 'at-1' });
        h.handle.dispose();
      }
    });
  }

  await test('sign-in, cancel: with no answer the attempt stays open and watched, and the next press goes', async () => {
    const { h, j } = await waiting();
    j.fate = 'gone';
    await act(h, 'oauth-cancel');
    assert.ok(says(h, UNSURE) && canGoOn(h));
    j.fate = null;
    await act(h, 'oauth-cancel');
    assert.ok(!isWaiting(h) && !says(h, UNSURE));
    assert.deepStrictEqual([j.sent, h.shell.questions.length], [['start', 'cancel', 'cancel'], 0]);
    h.handle.dispose();

    const lost = await waiting();
    lost.j.fate = 'barred';
    await act(lost.h, 'oauth-cancel');
    assert.ok(says(lost.h, NOT_SENT) && canGoOn(lost.h));
    assert.deepStrictEqual(lost.j.sent, ['start']);
    lost.h.handle.dispose();
  });

  await test('sign-in, cancel: one that had ended by then isn’t called off, and an answer that it is over is', async () => {
    const { h, j } = await waiting();
    j.fate = { status: 409, body: { code: 'busy' } };
    await act(h, 'oauth-cancel');
    assert.ok(isWaiting(h) && says(h, EXCHANGE) && !says(h, UNSURE));
    j.fate = { status: 500, body: { code: 'storage' } };
    j.snap = { ...STEADY, auth_mode: 'gmail_api' };
    j.attempt = { ...j.attempt, state: 'signed_in', status: j.snap };
    await act(h, 'oauth-cancel');
    await h.shell.tick();
    assert.strictEqual(pill(h), 'on');
    h.handle.dispose();

    // The journal has it no more.
    const gone = await waiting();
    gone.j.fate = 'gone';
    gone.j.attempt = { ...gone.j.attempt, state: 'expired' };
    await act(gone.h, 'oauth-cancel');
    assert.ok(!isWaiting(gone.h) && !says(gone.h, UNSURE));
    gone.h.handle.dispose();

    for (const status of [404, 410]) {
      const over = await waiting();
      over.j.fate = { status, body: { code: 'expired' } };
      await act(over.h, 'oauth-cancel');
      assert.ok(!isWaiting(over.h) && !says(over.h, UNSURE));
      over.h.handle.dispose();
    }
  });

  for (const behind of [true, false]) {
    await test(`sign-in, cancel: locked while it is out, and answered ${behind ? 'behind the lock' : 'after the unlock'}: the attempt shows it`, async () => {
      const { h, j } = await waiting();
      j.fate = 'held';
      await act(h, 'oauth-cancel');
      const before = j.asked;
      await h.shell.lock();
      if (behind) j.answer();
      await h.shell.tick();
      assert.strictEqual(j.asked, before);
      await h.shell.unlock();
      if (!behind) j.answer();
      await h.shell.flush();
      assert.ok(!isWaiting(h) && !says(h, UNSURE), h.root.textContent.slice(0, 300));
      assert.deepStrictEqual([j.sent, j.asked - before, h.shell.notices.length], [['start', 'cancel'], 1, 0]);
      h.handle.dispose();
    });
  }

  await test('sign-in, cancel: the owner went to another tab and back, or left the page', async () => {
    const away = await waiting();
    away.j.fate = 'held';
    await act(away.h, 'oauth-cancel');
    const before = reads(away.h);
    await away.h.shell.show(false);
    await away.h.shell.show(true);
    assert.strictEqual(reads(away.h), before);
    away.j.answer();
    await away.h.shell.flush();
    assert.ok(!isWaiting(away.h) && reads(away.h) - before === 1);
    away.h.handle.dispose();

    const { h, j } = await waiting();
    j.fate = 'held';
    await act(h, 'oauth-cancel');
    const { answer } = j;
    j.fate = null;
    h.handle.dispose();
    answer();
    await settle();
    assert.strictEqual(h.shell.notices.length, 0);
    h.shell.mount('email', h.root, () => {});
    await settle();
    assert.ok(!isWaiting(h) && h.root.querySelector('[data-email-action="gmail-connect"]'));
    h.handle.dispose();
  });

  await test('an address the owner entered is still there after a lock, sent or not, and goes again only when the owner says so', async () => {
    const field = (h) => h.root.querySelector('#email-oauth-callback-url').value;
    for (const snap of [OFFERED, MICROSOFT]) {
      const { h, j } = await waiting(snap);
      h.root.querySelector('#email-oauth-callback-url').input(ADDRESS);
      await h.shell.lock();
      await h.shell.unlock();
      assert.strictEqual(field(h), ADDRESS);
      j.fate = 'gone';
      await act(h, 'oauth-paste-submit');
      assert.ok(says(h, UNSURE));
      await h.shell.lock();
      await h.shell.unlock();
      assert.ok(says(h, UNSURE) && canGoOn(h));
      assert.strictEqual(field(h), ADDRESS);
      j.fate = null;
      h.shell.say(false);
      await act(h, 'oauth-paste-submit');
      assert.deepStrictEqual([j.sent, h.shell.questions.length], [['start', 'finish'], 1]);
      assert.strictEqual(field(h), ADDRESS);
      h.shell.say(true);
      await act(h, 'oauth-paste-submit');
      assert.deepStrictEqual(j.sent, ['start', 'finish', 'finish']);
      assert.strictEqual(pill(h), 'on');
      assert.ok(!holds(h, 'once-only'));
      h.handle.dispose();
    }
  });

  await test('a short code isn’t drawn after a lock, and the sign-in goes on', async () => {
    const { h, j } = await waiting(MICROSOFT);
    await act(h, 'microsoft-wait-to-code');
    assert.ok(holds(h, 'W4X5Y6Z7'));
    const begun = j.begun;
    await h.shell.lock();
    assert.ok(!holds(h, 'W4X5Y6Z7') && !h.root.textContent.includes('W4X5'));
    await h.shell.unlock();
    assert.ok(!holds(h, 'W4X5Y6Z7') && !h.root.textContent.includes('W4X5'));
    assert.ok(isWaiting(h) && says(h, 'journal.window.sources.email.microsoft.code.waiting'));
    assert.ok(!says(h, 'journal.window.sources.email.microsoft.code.expired'));
    assert.strictEqual(j.begun, begun, 'no new code without a press');
    await act(h, 'microsoft-code-new');
    assert.ok(j.begun === begun + 1 && holds(h, 'W4X5Y6Z7'));
    await h.shell.lock();
    await h.shell.unlock();
    j.snap = { ...STEADY, provider: 'microsoft', auth_mode: 'microsoft_graph' };
    j.attempt = { ...j.attempt, state: 'completed', snapshot: j.snap };
    await h.shell.tick();
    assert.strictEqual(pill(h), 'on');
    h.handle.dispose();
  });

  await test('no address, code or attempt of a sign-in is kept outside memory', async () => {
    for (const step of ['start', 'finish', 'cancel']) {
      for (const fate of ['500', 'gone', 'silent']) {
        const { h, j } = await offer();
        if (step === 'start') j.fate = fate;
        await signIn(h);
        j.fate = fate;
        if (step === 'finish') await paste(h);
        if (step === 'cancel') await act(h, 'oauth-cancel');
        const open = JSON.stringify([...kept]);
        assert.ok(!open.includes('at-1') && !open.includes('once-only') && !open.includes('accounts.example'), open);
        j.fate = null;
        h.handle.dispose();
        await settle();
        h.shell.mount('email', h.root, () => {});
        await settle();
        assert.ok(!holds(h, 'once-only') && !holds(h, 'at-1'));
        h.handle.dispose();
      }
    }
  });

  await test('sign-in: another address than the one in doubt is a new one, and stays unsent when the owner says no', async () => {
    const { h, j } = await waiting();
    j.fate = 'gone';
    await paste(h);
    h.shell.say(false);
    await paste(h, `${ADDRESS}-other`);
    assert.ok(says(h, NOT_SENT) && !says(h, UNSURE) && canGoOn(h));
    assert.deepStrictEqual(j.sent, ['start', 'finish']);
    h.handle.dispose();
  });

  await test('sign-in: one that has ended leaves no question for the next, also after a lock', async () => {
    const { h, j } = await waiting();
    j.fate = 'gone';
    await paste(h);
    j.attempt = { ...j.attempt, state: 'failed', reason: 'denied', error_code: 'denied' };
    await h.shell.tick();
    assert.ok(!isWaiting(h));
    await h.shell.lock();
    await h.shell.unlock();
    j.fate = null;
    await signIn(h);
    await paste(h);
    assert.deepStrictEqual([j.sent, h.shell.questions.length, pill(h)], [['start', 'finish', 'start', 'finish'], 0, 'on']);
    h.handle.dispose();
  });

  await test('sign-in: a start in doubt asks nothing when the owner takes another way, and once after a lock', async () => {
    const { h, j } = await offer(MICROSOFT);
    j.fate = 'gone';
    await signIn(h);
    assert.ok(says(h, UNSURE));
    j.fate = null;
    await act(h, 'microsoft-code-connect');
    assert.ok(isWaiting(h));
    assert.deepStrictEqual([j.sent, h.shell.questions.length], [['start', 'start'], 0]);
    h.handle.dispose();

    const both = await offer({ ...OFFERED, ...MICROSOFT });
    both.j.fate = 'slow';
    await act(both.h, 'gmail-connect');
    await both.h.shell.lock();
    await both.h.shell.unlock();
    both.j.fate = null;
    both.h.shell.say(true);
    await act(both.h, 'gmail-connect');
    assert.deepStrictEqual([both.h.shell.questions.length, both.j.sent.length], [1, 1], 'not past the one that is out');
    both.j.turnAway();
    await both.h.shell.flush();
    assert.deepStrictEqual([both.h.shell.questions.length, both.j.sent.length], [1, 2]);
    await act(both.h, 'oauth-cancel');
    await press(both.h, '[data-provider="microsoft"]');
    await act(both.h, 'microsoft-connect');
    assert.ok(isWaiting(both.h));
    assert.strictEqual(both.h.shell.questions.length, 1);
    both.h.handle.dispose();
  });

  await test('sign-in: what the journal says of it behind a lock is asked for again after the unlock', async () => {
    const { h, j } = await waiting();
    let release = null;
    j.wait = new Promise((resolve) => { release = resolve; });
    await h.shell.tick();
    const { asked } = j;
    j.snap = { ...STEADY, auth_mode: 'gmail_api', gmail_sign_in_offered: true };
    j.attempt = { ...j.attempt, state: 'signed_in', status: j.snap };
    await h.shell.lock();
    const drawn = h.root.textContent;
    j.wait = null;
    release();
    await h.shell.flush();
    assert.deepStrictEqual([h.root.textContent, j.asked], [drawn, asked]);
    await h.shell.unlock();
    assert.deepStrictEqual([pill(h), j.asked], ['on', asked + 1]);
    h.handle.dispose();
  });

  await test('sign-in, cancel: one that ended by itself, and whose cancel is answered later, leaves the next alone', async () => {
    const { h, j } = await waiting();
    let answer = null;
    j.fate = new Promise((resolve) => { answer = resolve; });
    await act(h, 'oauth-cancel');
    j.fate = null;
    j.attempt = { ...j.attempt, state: 'failed', reason: 'denied', error_code: 'denied' };
    await h.shell.tick();
    assert.ok(!isWaiting(h));
    await signIn(h);
    assert.ok(isWaiting(h));
    answer({ status: 200, body: { success: true } });
    await settle();
    assert.ok(isWaiting(h) && canGoOn(h));
    h.handle.dispose();
  });

  await test('sign-in: done in the browser, but its mailbox can’t be read: that is said, not that it failed', async () => {
    for (const [snap, code] of [[OFFERED], [MICROSOFT], [MICROSOFT, true]]) {
      const { h, j } = await waiting(snap);
      if (code) await act(h, 'microsoft-wait-to-code');
      j.attempt = { ...j.attempt, state: snap === MICROSOFT ? 'completed' : 'signed_in' };
      j.readFails = LOST;
      await h.shell.tick();
      assert.ok(says(h, UNSURE) && !isWaiting(h) && works(h));
      h.handle.dispose();
    }
  });

  await test('sign-in: the mailbox that was signed in before is no proof, unless the journal calls this one done', async () => {
    const there = { ...STEADY, provider: 'microsoft', auth_mode: 'microsoft_graph', account: 'maya@outlook.com', microsoft_sign_in_offered: true };
    for (const state of ['failed', 'completed']) {
      const { h, j } = await offer(there);
      await act(h, 'open-switch');
      await act(h, 'microsoft-connect');
      await press(h, '[data-modal-confirm]');
      assert.ok(isWaiting(h));
      j.attempt = { ...j.attempt, state, ...(state === 'failed' ? { reason: 'storage', reason_code: 'storage' } : {}) };
      await h.shell.tick();
      assert.ok(!isWaiting(h));
      assert.strictEqual(h.root.querySelectorAll('.ss-notice.err').length, state === 'failed' ? 1 : 0, state);
      h.handle.dispose();
    }
  });

  await test('a mail provider that takes two minutes isn’t called unconfirmed', async () => {
    const slow = async (h, j, press) => {
      j.fate = 'slow';
      await press();
      await h.shell.wait(120000);
      assert.ok(!says(h, UNSURE));
      j.answer();
      await settle();
      assert.ok(!says(h, UNSURE));
      h.handle.dispose();
    };
    const start = await offer();
    await slow(start.h, start.j, () => signIn(start.h));
    const finish = await waiting();
    await slow(finish.h, finish.j, () => paste(finish.h));
    for (const name of ['connect', 'recoverPassword']) {
      const { h, j } = await open(MADE[name].snap);
      await slow(h, j, () => MADE[name].press(h));
    }
  });

  await test('sign-in, finish: made after the owner called it off or began another, its mailbox is shown', async () => {
    const off = await waiting();
    off.j.fate = 'slow';
    await paste(off.h);
    off.j.fate = null;
    await act(off.h, 'oauth-cancel');
    assert.ok(!isWaiting(off.h) && pill(off.h) !== 'on');
    off.j.answer();
    await settle();
    assert.strictEqual(pill(off.h), 'on');
    off.h.handle.dispose();

    const lost = await waiting();
    let drop = null;
    lost.j.fate = new Promise((resolve) => { drop = resolve; });
    await paste(lost.h);
    lost.j.fate = null;
    await act(lost.h, 'oauth-cancel');
    lost.j.snap = { ...STEADY, auth_mode: 'gmail_api', gmail_sign_in_offered: true };
    drop(LOST);
    await settle();
    assert.strictEqual(pill(lost.h), 'on');
    lost.h.handle.dispose();

    // Seen to be made before its reply, there is nothing more to look up.
    const seen = await waiting();
    seen.j.fate = 'held';
    await paste(seen.h);
    await seen.h.shell.tick();
    assert.strictEqual(pill(seen.h), 'on');
    const before = reads(seen.h);
    seen.j.answer();
    await settle();
    assert.strictEqual(reads(seen.h), before);
    seen.h.handle.dispose();

    const { h, j } = await waiting(MICROSOFT);
    let answer = null;
    j.fate = new Promise((resolve) => { answer = resolve; });
    await paste(h);
    j.fate = null;
    await act(h, 'microsoft-wait-to-code');
    j.snap = { ...STEADY, provider: 'microsoft', auth_mode: 'microsoft_graph', microsoft_sign_in_offered: true };
    answer({ status: 200, body: { state: 'completed', snapshot: j.snap } });
    await settle();
    assert.ok(isWaiting(h) && holds(h, 'W4X5Y6Z7'), 'the newer one goes on');
    await act(h, 'oauth-cancel');
    assert.strictEqual(pill(h), 'on');
    h.handle.dispose();
  });

  await test('sign-in: an answer that isn’t the journal’s own ends nothing', async () => {
    const { h, j } = await waiting();
    j.statusFails = { status: 403, headers: { 'X-SPL-Loopback-Refused': '1' } };
    await h.shell.tick();
    assert.ok(isWaiting(h) && !says(h, 'journal.window.sources.email.gmail.error.denied'));
    j.statusFails = null;
    j.fate = { status: 503, body: { error: 'x', reason: 'service_busy', reason_code: 'service_busy' } };
    await paste(h);
    assert.ok(isWaiting(h) && says(h, UNSURE) && !says(h, EXCHANGE));
    j.attempt = { ...j.attempt, state: 'signed_in', status: { ...STEADY, auth_mode: 'gmail_api' } };
    await h.shell.tick();
    assert.strictEqual(pill(h), 'on');
    h.handle.dispose();
  });

  await test('sign-in, finish: called expired while the address is still being taken, the mailbox is waited for, but not for ever', async () => {
    const EXPIRED = { status: 410, body: { code: 'expired', reason: 'expired' } };
    for (const lands of [true, false]) {
      const { h, j } = await waiting();
      j.fate = EXPIRED;
      j.attempt = { ...j.attempt, state: 'expired', reason: 'expired', error_code: 'expired' };
      await paste(h);
      assert.ok(isWaiting(h) && says(h, UNSURE) && !says(h, 'journal.window.sources.email.gmail.error.expired'));
      await h.shell.tick();
      assert.ok(isWaiting(h));
      if (lands) {
        j.snap = { ...STEADY, auth_mode: 'gmail_api', gmail_sign_in_offered: true };
        await h.shell.tick();
        assert.strictEqual(pill(h), 'on');
      } else {
        for (let look = 0; look < 40; look += 1) await h.shell.tick();
        assert.ok(!isWaiting(h) && says(h, UNSURE) && !says(h, 'journal.window.sources.email.gmail.error.expired'));
        const { asked } = j;
        await h.shell.tick();
        assert.strictEqual(j.asked, asked);
      }
      h.handle.dispose();
    }

    // In the step for the address alone nobody else can have handed it over,
    // unless an earlier press did.
    const { h, j } = await pasting();
    j.fate = EXPIRED;
    await paste(h);
    assert.ok(says(h, 'journal.window.sources.email.gmail.error.expired') && !says(h, UNSURE) && !isWaiting(h));
    h.handle.dispose();

    const twice = await pasting();
    twice.j.fate = 'gone';
    await paste(twice.h);
    assert.ok(says(twice.h, UNSURE));
    twice.j.fate = EXPIRED;
    twice.h.shell.say(true);
    await act(twice.h, 'oauth-paste-submit');
    assert.deepStrictEqual(twice.j.sent, ['start', 'finish', 'finish']);
    assert.ok(says(twice.h, UNSURE) && !says(twice.h, 'journal.window.sources.email.gmail.error.expired') && isWaiting(twice.h));
    twice.h.handle.dispose();
  });

  await test('sign-in, cancel: made behind a lock in the step for the address, the box goes', async () => {
    const { h, j } = await pasting();
    j.fate = 'held';
    await act(h, 'oauth-cancel');
    await h.shell.lock();
    j.answer();
    await h.shell.flush();
    await h.shell.unlock();
    await h.shell.flush();
    await h.shell.tick();
    assert.ok(!isWaiting(h) && !says(h, UNSURE) && works(h));
    assert.deepStrictEqual(j.sent, ['start', 'cancel']);
    h.handle.dispose();

    const other = await pasting();
    other.j.fate = 'gone';
    await act(other.h, 'oauth-cancel');
    assert.ok(isWaiting(other.h) && says(other.h, UNSURE));
    other.j.snap = { ...STEADY, auth_mode: 'gmail_api', gmail_sign_in_offered: true };
    other.j.attempt = { ...other.j.attempt, state: 'signed_in', status: other.j.snap };
    await other.h.shell.tick();
    assert.strictEqual(pill(other.h), 'on');
    other.h.handle.dispose();

    for (const [state, told] of [['failed', true], ['expired', false]]) {
      const over = await pasting();
      over.j.fate = 'gone';
      await act(over.h, 'oauth-cancel');
      over.j.attempt = { ...over.j.attempt, state, ...(told ? { reason: 'denied', error_code: 'denied' } : {}) };
      await over.h.shell.tick();
      assert.ok(!isWaiting(over.h) && works(over.h), state);
      assert.strictEqual(says(over.h, 'journal.window.sources.email.gmail.error.denied'), told, state);
      assert.strictEqual(over.h.root.querySelectorAll('.ss-notice.err').length, told ? 1 : 0, state);
      over.h.handle.dispose();
    }
  });

  await test('sign-in, finish: a reason told meanwhile isn’t replaced by a doubt', async () => {
    const { h, j } = await waiting();
    let answer = null;
    j.fate = new Promise((resolve) => { answer = resolve; });
    await paste(h);
    j.attempt = { ...j.attempt, state: 'failed', reason: 'denied', error_code: 'denied' };
    await h.shell.tick();
    assert.ok(says(h, 'journal.window.sources.email.gmail.error.denied') && !isWaiting(h));
    answer(LOST);
    await settle();
    assert.ok(says(h, 'journal.window.sources.email.gmail.error.denied') && !says(h, UNSURE));
    h.handle.dispose();
  });

  // The journal's own reason counts also when the page was hidden while it was
  // on its way, as when the provider's page opens in a tab of its own.
  const CERTIFICATE = { status: 400, body: { code: 'tls_untrusted_cert', error: 'x', fingerprint: 'AA:BB:CC', loopback: true } };
  const connectImap = async (h) => {
    await press(h, '[data-provider="imap"]');
    h.root.querySelector('#email-address').input('maya@example.org');
    await settle();
    h.root.querySelector('#email-imap-host').input('127.0.0.1');
    h.root.querySelector('#email-app-password').input(PASSWORD);
    const form = h.root.querySelector('form');
    form.fire({ type: 'submit', target: form, preventDefault() {} });
    await settle();
  };
  const REJECTED = { ...STEADY, state: 'needs_attention', phase: 'needs_attention', attention_reason: 'password_rejected' };
  const REASONS = {
    'start with Google': [OFFERED, (h) => signIn(h), { status: 409, body: { error: 'x', code: 'busy' } }, (h) => says(h, EXCHANGE)],
    'start with Microsoft': [
      MICROSOFT, (h) => signIn(h),
      { status: 409, body: { error: 'x', reason_code: 'mailbox_switch_confirmation_required', current_account: 'old@example.com', current_auth_mode: 'gmail_api' } },
      (h) => Boolean(h.root.querySelector('[data-modal="switch-to-microsoft"]')),
    ],
    'connect, a certificate': [NONE, connectImap, CERTIFICATE, (h) => h.root.textContent.includes('AA:BB:CC')],
    'connect, a wrong password': [NONE, (h) => MADE.connect.press(h), { status: 400, body: { error: 'x', code: 'auth_failed' } }, (h) => says(h, 'journal.window.sources.email.error.auth')],
    'a wrong new password': [REJECTED, (h) => MADE.recoverPassword.press(h), { status: 400, body: { error: 'x', code: 'auth_failed' } }, (h) => says(h, 'journal.window.sources.email.error.auth')],
  };
  for (const [name, [snap, go, reason, told]] of Object.entries(REASONS)) {
    await test(`${name}: the reason is told also when the page was hidden meanwhile`, async () => {
      kept.clear();
      const { h, j } = await open(snap, null, { oauthBroker: waitingBroker, sessionStorage: storage });
      let answer = null;
      j.fate = new Promise((resolve) => { answer = resolve; });
      await go(h);
      await h.shell.show(false);
      await h.shell.show(true);
      answer(reason);
      await settle();
      assert.ok(told(h) && !says(h, UNSURE), h.root.textContent.slice(0, 400));
      h.handle.dispose();
    });
  }

  await test('a reason that comes after the owner was told of the doubt is told', async () => {
    const wrong = { error: 'x', code: 'auth_failed' };
    for (const [name, snap] of [['connect'], ['recoverPassword', REJECTED]]) {
      const { h, reply } = await inDoubt(name, snap);
      h.doc.activeElement = h.doc.body;
      await reply(wrong, 400);
      assert.ok(says(h, 'journal.window.sources.email.error.auth') && !says(h, UNSURE), name);
      assert.ok(MADE[name].kept(h) && works(h), name);
      const field = h.root.querySelector('#email-app-password') || h.root.querySelector('#email-new-password');
      assert.ok(h.doc.activeElement !== field, 'the owner can be somewhere else by now');
      h.handle.dispose();
    }

    const { h, j } = await open(NONE);
    let answer = null;
    j.fate = new Promise((resolve) => { answer = resolve; });
    await connectImap(h);
    await h.shell.wait(181000);
    await h.shell.wait(181000);
    assert.ok(says(h, UNSURE));
    answer(CERTIFICATE);
    await settle();
    assert.ok(h.root.textContent.includes('AA:BB:CC') && !says(h, UNSURE));
    h.handle.dispose();

    const pasted = await waiting();
    let late = null;
    pasted.j.fate = new Promise((resolve) => { late = resolve; });
    await paste(pasted.h);
    await pasted.h.shell.wait(181000);
    await pasted.h.shell.wait(181000);
    assert.ok(says(pasted.h, UNSURE));
    late({ status: 400, body: { code: 'callback_invalid', reason: 'callback_invalid' } });
    await settle();
    assert.ok(says(pasted.h, 'journal.window.sources.email.oauth.error.callback') && !says(pasted.h, UNSURE) && canGoOn(pasted.h));
    pasted.h.handle.dispose();
  });

  // ---- Connecting with a password ----

  await test('a new password for the same sign-in stays in doubt without a reply, and what the mailbox came to is shown', async () => {
    const rejected = { ...STEADY, state: 'needs_attention', phase: 'needs_attention', attention_reason: 'password_rejected' };
    const saved = 'journal.window.sources.email.attention.password.saved';
    for (const lock of [false, true]) {
      const { h, j } = await open(rejected);
      h.root.querySelector('#email-new-password').input(PASSWORD);
      j.fate = lock ? 'held' : 'cut';
      const before = reads(h);
      await act(h, 'save-password');
      if (lock) {
        await h.shell.lock();
        j.answer();
        await h.shell.unlock();
      }
      assert.ok(says(h, UNSURE) && !says(h, saved) && works(h), h.root.textContent.slice(0, 300));
      assert.strictEqual(pill(h), 'on');
      assert.deepStrictEqual([j.sent, reads(h) - before], [['password'], 1]);
      h.handle.dispose();
    }

    const lost = await open(MADE.recoverPassword.snap);
    lost.j.fate = 'cut';
    await MADE.recoverPassword.press(lost.h);
    assert.ok(says(lost.h, 'journal.window.sources.email.gmail.recover.saved') && !says(lost.h, UNSURE));
    lost.h.handle.dispose();

    const busy = await open(rejected);
    busy.h.root.querySelector('#email-new-password').input(PASSWORD);
    busy.j.fate = { status: 409, body: { code: 'busy' } };
    await act(busy.h, 'save-password');
    assert.ok(says(busy.h, 'journal.window.sources.email.error.busy') && !says(busy.h, UNSURE));
    assert.ok(busy.h.doc.activeElement === busy.h.root.querySelector('#email-new-password'));
    busy.j.fate = null;
    await act(busy.h, 'save-password');
    assert.ok(says(busy.h, saved) && pill(busy.h) === 'on');
    busy.h.handle.dispose();
  });

  await test('connecting goes at the press, and only this address, newly connected, proves it', async () => {
    const { h, j } = await open(NONE);
    j.hold = new Promise(() => {});
    await MADE.connect.press(h);
    assert.deepStrictEqual(j.sent, ['connect']);
    assert.ok(MADE.connect.made(h));
    h.handle.dispose();

    const there = { ...STEADY, account: 'maya@example.com' };
    for (const [now, shown] of [
      [there, true],
      [{ ...there, account: 'other@example.com' }, false],
      [{ ...there, auth_mode: 'gmail_api' }, false],
      [{ ...there, provider: 'imap' }, false],
      [{ ...there, state: 'needs_attention', phase: 'needs_attention', attention_reason: 'password_rejected' }, false],
    ]) {
      const one = await open(NONE);
      let answer = null;
      one.j.fate = new Promise((resolve) => { answer = resolve; });
      await MADE.connect.press(one.h);
      one.j.snap = now;
      answer(LOST);
      await settle();
      assert.strictEqual(says(one.h, UNSURE), !shown, JSON.stringify(now));
      one.h.handle.dispose();
    }
  });

  for (const name of ['connect', 'recoverPassword']) {
    await test(`${name}: one that never left is said not to be sent, and goes on the next press; one the owner left is there on return`, async () => {
      const { h, j } = await open(MADE[name].snap);
      j.fate = 'barred';
      await MADE[name].press(h);
      assert.ok(says(h, NOT_SENT) && !says(h, UNSURE) && works(h) && MADE[name].kept(h));
      j.fate = null;
      await MADE[name].press(h);
      assert.ok(MADE[name].made(h) && !says(h, NOT_SENT));
      assert.deepStrictEqual([j.sent.length, h.shell.questions.length], [1, 0]);
      h.handle.dispose();

      const left = await open(MADE[name].snap);
      left.j.fate = 'held';
      await MADE[name].press(left.h);
      left.h.handle.dispose();
      left.j.answer();
      await settle();
      left.h.shell.mount('email', left.h.root, () => {});
      await settle();
      assert.ok(MADE[name].made(left.h));
      assert.deepStrictEqual([left.j.sent.length, left.h.shell.notices.length], [1, 0]);
      left.h.handle.dispose();
    });
  }

  await test('a password typed while the one before is out stays', async () => {
    const { h, j } = await open(STEADY);
    await act(h, 'toggle-password');
    h.root.querySelector('#email-new-password').input(PASSWORD);
    j.fate = 'slow';
    await act(h, 'save-password');
    h.root.querySelector('#email-new-password').input('newer pass word');
    j.answer();
    await settle();
    assert.ok(says(h, 'journal.window.sources.email.attention.password.saved'));
    assert.strictEqual(h.root.querySelector('#email-new-password').value, 'newer pass word');
    j.fate = null;
    await act(h, 'save-password');
    assert.ok(!h.root.querySelector('#email-new-password') && !says(h, UNSURE));
    assert.deepStrictEqual([j.sent, h.shell.questions.length], [['password', 'password'], 0]);
    h.handle.dispose();
  });

  await test('another password than the one in doubt goes, also when that one was taken', async () => {
    const { h, j } = await open(NONE);
    j.fate = 'late';
    await MADE.connect.press(h);
    assert.ok(says(h, UNSURE));
    h.root.querySelector('#email-app-password').input('newer pass word');
    j.land();
    j.fate = null;
    await act(h, 'connect');
    assert.deepStrictEqual([j.sent, h.shell.questions.length], [['connect', 'connect'], 0]);
    assert.strictEqual(j.bodies[1].app_password, 'newer pass word');
    h.handle.dispose();
  });

  await test('another password isn’t called saved for the one before it, which landed meanwhile', async () => {
    for (const [name, field, button] of [
      ['connect', '#email-app-password', 'connect'], ['recoverPassword', '#email-new-password', 'save-password'],
    ]) {
      const { h, j } = await open(MADE[name].snap);
      j.fate = 'late';
      await MADE[name].press(h);
      assert.ok(says(h, UNSURE), name);
      h.root.querySelector(field).input('newer pass word');
      j.land();
      j.fate = 'gone';
      await act(h, button);
      assert.deepStrictEqual([j.sent.length, h.shell.questions.length], [2, 0], name);
      assert.ok(says(h, UNSURE) && !says(h, 'journal.window.sources.email.gmail.recover.saved'), name);
      h.handle.dispose();
    }
  });

  await test('another password that is lost isn’t called saved for the first one, which lands late', async () => {
    for (const [name, field, button] of [
      ['connect', '#email-app-password', 'connect'], ['recoverPassword', '#email-new-password', 'save-password'],
    ]) {
      const saved = (h) => says(h, 'journal.window.sources.email.gmail.recover.saved') || !says(h, UNSURE);
      const again = async (h) => {
        if (name === 'connect') h.root.querySelector('#email-address').input('Maya@example.com');
        h.root.querySelector(field).input('newer pass word');
        await act(h, button);
      };

      const { h, j } = await open(MADE[name].snap);
      let drop = null;
      j.fate = 'late';
      await MADE[name].press(h);
      j.fate = new Promise((resolve) => { drop = resolve; });
      h.shell.say(true);
      await again(h);
      j.land();
      drop(LOST);
      await settle();
      assert.deepStrictEqual([j.sent.length, h.shell.questions.length, saved(h)], [2, 1, false], name);
      h.handle.dispose();

      // The first one is answered only after the owner has left and come back.
      const back = await open(MADE[name].snap);
      back.j.fate = 'slow';
      await MADE[name].press(back.h);
      back.h.handle.dispose();
      back.h.shell.mount('email', back.h.root, () => {});
      await settle();
      back.j.fate = 'gone';
      await again(back.h);
      back.j.answer();
      await settle();
      assert.deepStrictEqual([back.j.sent.length, saved(back.h)], [2, false], name);
      back.h.handle.dispose();
    }
  });

  await test('a password the owner was asked about, also after a reload, is called saved only by its own reply', async () => {
    for (const [name, field, button, landed] of [
      ['connect', '#email-app-password', 'connect', { ...STEADY, account: 'maya@example.com' }],
      ['recoverPassword', '#email-new-password', 'save-password', STEADY],
    ]) {
      // The first time it is turned away before the journal sees it, and the
      // second press isn't asked about any more.
      for (const barred of [false, true]) {
        kept.clear();
        const gone = await open(MADE[name].snap, null, { sessionStorage: storage });
        gone.j.fate = 'gone';
        await MADE[name].press(gone.h);
        assert.ok(says(gone.h, UNSURE), name);

        const { h, j } = await open(MADE[name].snap, null, { sessionStorage: storage });
        h.shell.say(true);
        if (name === 'connect') h.root.querySelector('#email-address').input('Maya@example.com');
        h.root.querySelector(field).input('newer pass word');
        if (barred) {
          j.fate = 'barred';
          await act(h, button);
          assert.ok(says(h, NOT_SENT), name);
        }
        let drop = null;
        j.fate = new Promise((resolve) => { drop = resolve; });
        await act(h, button);
        j.snap = landed;
        drop(LOST);
        await settle();
        assert.deepStrictEqual([j.sent.length, h.shell.questions.length], [1, 1], name);
        assert.ok(says(h, UNSURE) && !says(h, 'journal.window.sources.email.gmail.recover.saved'), name);
        h.handle.dispose();
        gone.h.handle.dispose();
      }

      // Its own reply proves it.
      kept.clear();
      const gone = await open(MADE[name].snap, null, { sessionStorage: storage });
      gone.j.fate = 'gone';
      await MADE[name].press(gone.h);
      const { h, j } = await open(MADE[name].snap, null, { sessionStorage: storage });
      h.shell.say(true);
      await MADE[name].press(h);
      assert.deepStrictEqual([j.sent.length, h.shell.questions.length], [1, 1], name);
      assert.ok(MADE[name].made(h) && !says(h, UNSURE), name);
      h.handle.dispose();
      gone.h.handle.dispose();

      // The same one again, in the same visit, after the question.
      const same = await open(MADE[name].snap);
      same.j.fate = 'gone';
      await MADE[name].press(same.h);
      same.h.shell.say(true);
      same.j.fate = 'silent';
      await act(same.h, button);
      assert.deepStrictEqual([same.j.sent.length, same.h.shell.questions.length], [2, 1], name);
      assert.ok(says(same.h, UNSURE), name);
      same.h.handle.dispose();

      // Without a question a read does.
      const plain = await open(MADE[name].snap);
      plain.j.fate = 'silent';
      await MADE[name].press(plain.h);
      assert.ok(MADE[name].made(plain.h) && !says(plain.h, UNSURE), name);
      assert.strictEqual(plain.h.shell.questions.length, 0, name);
      plain.h.handle.dispose();
    }
  });

  await test('the same password for another server isn’t called connected for the first one, which lands late', async () => {
    const send = async (h) => {
      const form = h.root.querySelector('form');
      form.fire({ type: 'submit', target: form, preventDefault() {} });
      await settle();
    };
    for (const barred of [false, true]) {
      const { h, j } = await open(NONE);
      j.fate = 'late';
      await connectImap(h);
      assert.ok(says(h, UNSURE));
      h.root.querySelector('#email-imap-host').input('mail.example.org');
      assert.strictEqual(h.root.querySelector('#email-app-password').value, '');
      h.root.querySelector('#email-app-password').input(PASSWORD);
      h.shell.say(true);
      if (barred) {
        j.fate = 'barred';
        await send(h);
        assert.ok(says(h, NOT_SENT));
      }
      let drop = null;
      j.fate = new Promise((resolve) => { drop = resolve; });
      await send(h);
      j.land();
      drop(LOST);
      await settle();
      assert.deepStrictEqual([j.sent.length, h.shell.questions.length, j.bodies.pop().host], [2, 1, 'mail.example.org']);
      assert.ok(says(h, UNSURE));
      h.handle.dispose();
    }
  });

  await test('a password that was refused leaves no doubt about the next one', async () => {
    const { h, j } = await open(NONE);
    j.fate = { status: 400, body: { error: 'x', code: 'auth_failed' } };
    await MADE.connect.press(h);
    h.root.querySelector('#email-app-password').input('newer pass word');
    j.fate = 'silent';
    await act(h, 'connect');
    assert.ok(MADE.connect.made(h) && !says(h, UNSURE));
    h.handle.dispose();

    const late = await inDoubt('connect');
    await late.reply({ error: 'x', code: 'auth_failed' }, 400);
    late.h.root.querySelector('#email-app-password').input('newer pass word');
    late.j.fate = 'silent';
    await act(late.h, 'connect');
    assert.ok(MADE.connect.made(late.h) && !says(late.h, UNSURE));
    late.h.handle.dispose();
  });

  await test('another password, typed after leaving while the first is out, goes as well', async () => {
    for (const [name, field, button] of [
      ['connect', '#email-app-password', 'connect'], ['recoverPassword', '#email-new-password', 'save-password'],
    ]) {
      const { h, j } = await open(MADE[name].snap);
      j.fate = 'slow';
      await MADE[name].press(h);
      h.handle.dispose();
      h.shell.mount('email', h.root, () => {});
      await settle();
      if (name === 'connect') h.root.querySelector('#email-address').input('Maya@example.com');
      h.root.querySelector(field).input('newer pass word');
      j.fate = null;
      await act(h, button);
      j.answer();
      await settle();
      assert.strictEqual(j.sent.length, 2, name);
      assert.strictEqual(Object.values(j.bodies[1]).includes('newer pass word'), true, name);
      assert.ok(MADE[name].made(h) && !says(h, UNSURE), name);
      h.handle.dispose();
    }
  });

  await test('a reason for a sign-in the page isn’t about any more is told with its mailbox, and the page stays as it is', async () => {
    const wrong = { status: 400, body: { error: 'x', code: 'auth_failed' } };
    const toGmail = async (h) => {
      await press(h, '[data-provider="gmail"]');
      h.root.querySelector('#email-app-password').input('newer pass word');
    };
    const toServer = async (h) => {
      h.root.querySelector('#email-imap-host').input('mail.example.org');
      h.root.querySelector('#email-app-password').input('newer pass word');
    };
    for (const [reason, moveOn, title] of [
      [wrong, toGmail, 'journal.window.sources.email.error.imap.auth'],
      [wrong, toServer, 'journal.window.sources.email.error.imap.auth'],
      [CERTIFICATE, toServer, FAILED],
    ]) {
      for (const late of [true, false]) {
        const { h, j } = await open(NONE);
        let answer = null;
        j.fate = new Promise((resolve) => { answer = resolve; });
        await connectImap(h);
        if (late) {
          await h.shell.wait(181000);
          await h.shell.wait(181000);
          assert.ok(says(h, UNSURE));
        }
        await moveOn(h);
        answer(reason);
        await settle();
        assert.strictEqual(h.root.querySelectorAll('.ss-notice.err, [data-cert-fingerprint], [data-email-action="trust-cert"]').length, 0, title);
        assert.deepStrictEqual(h.shell.notices.map((one) => [one.title, one.message]), [[copy.render(title), 'maya@example.org']]);
        assert.ok(h.root.querySelector('#email-app-password').value === 'newer pass word' && works(h), title);
        h.handle.dispose();
      }
    }

    const { h, j, reply } = await inDoubt('recoverPassword', REJECTED);
    j.snap = { ...REJECTED, account: 'other@example.com' };
    await h.shell.show(false);
    await h.shell.show(true);
    await settle();
    await reply(wrong.body, 400);
    assert.ok(!says(h, UNSURE) && !says(h, 'journal.window.sources.email.error.auth'));
    assert.deepStrictEqual(h.shell.notices.map((one) => [one.title, one.message]), [
      [copy.render('journal.window.sources.email.error.auth'), 'maya@example.com'],
    ]);
    h.handle.dispose();
  });

  await test('a password or an address in doubt isn’t kept once the owner has left', async () => {
    for (const [field, secret, go] of [
      ['#email-app-password', PASSWORD, async () => {
        const box = await open(NONE);
        box.j.fate = 'gone';
        await MADE.connect.press(box.h);
        return box.h;
      }],
      ['#email-new-password', PASSWORD, async () => {
        const box = await open(REJECTED);
        box.j.fate = 'gone';
        await MADE.recoverPassword.press(box.h);
        return box.h;
      }],
      ['#email-oauth-callback-url', ADDRESS, async () => {
        const box = await waiting();
        box.j.fate = 'gone';
        await paste(box.h);
        return box.h;
      }],
    ]) {
      const h = await go();
      const input = h.root.querySelector(field);
      const held = () => [input.value === secret, Object.values(h.win.pageState).includes(secret)];
      assert.ok(says(h, UNSURE), field);
      assert.deepStrictEqual(held(), [true, true], field);
      h.handle.dispose();
      assert.deepStrictEqual(held(), [false, false], field);
    }
  });

  await test('a late reply to a connect whose mailbox is gone again leaves what the owner typed', async () => {
    const { h, reply } = await inDoubt('connect');
    await reply({ success: true, status: STEADY });
    assert.ok(MADE.connect.kept(h) && !says(h, UNSURE));
    h.handle.dispose();
  });

  await test('a password is kept with no change in doubt, and two presses are one request', async () => {
    kept.clear();
    const { h, j } = await open(NONE, null, { sessionStorage: storage });
    await MADE.connect.fill(h);
    let answer = null;
    j.fate = new Promise((resolve) => { answer = resolve; });
    const form = h.root.querySelector('form');
    form.fire({ type: 'submit', target: form, preventDefault() {} });
    form.fire({ type: 'submit', target: form, preventDefault() {} });
    await settle();
    assert.deepStrictEqual(j.sent, ['connect']);
    answer(LOST);
    await settle();
    assert.ok(says(h, UNSURE));
    assert.ok(kept.size > 0 && !JSON.stringify([...kept]).includes('abcd') && !JSON.stringify([...kept]).toLowerCase().includes('maya'));
    h.handle.dispose();
  });

  // ---- A sign-in, and a change that was in doubt before it ----

  await test('a disconnect that turns out to be made leaves a newer sign-in where the owner can go on with it', async () => {
    const off = { ...STEADY, connected: false, state: 'off', phase: 'disconnected', gmail_sign_in_offered: true, microsoft_sign_in_offered: true };
    const google = { ...STEADY, state: 'needs_attention', phase: 'needs_attention', attention_reason: 'gmail_sign_in_stopped', auth_mode: 'gmail_api', gmail_sign_in_offered: true };
    const microsoft = { ...google, provider: 'microsoft', attention_reason: 'microsoft_sign_in_stopped', auth_mode: 'microsoft_graph', microsoft_sign_in_offered: true };
    for (const [snap, action, end] of [
      [google, 'gmail-reconnect', 'paste'], [google, 'gmail-reconnect', 'fail'], [google, 'gmail-reconnect', 'cancel'],
      [microsoft, 'microsoft-reconnect', 'paste'], [microsoft, 'microsoft-code-reconnect', 'cancel'],
    ]) {
      const { h, j, reply } = await inDoubt('disconnect', snap, { oauthBroker: waitingBroker });
      await act(h, action);
      assert.ok(isWaiting(h), action);
      const code = h.root.querySelector('[data-microsoft-device-code]');
      j.snap = { ...off, provider: snap.provider };
      await reply({ success: true, status: j.snap });
      const name = `${action} ${end}`;
      assert.strictEqual(pill(h), 'off', name);
      assert.ok(!says(h, UNSURE), name);
      assert.ok(isWaiting(h), `${name}: its box is still there`);
      assert.strictEqual(h.root.querySelectorAll('[data-oauth-waiting], [data-microsoft-device-code]').length, 1);
      assert.strictEqual(Boolean(h.root.querySelector('[data-microsoft-device-code]')), Boolean(code));
      assert.deepStrictEqual(j.sent, ['disconnect', 'start'], 'it isn’t called off');
      if (end === 'paste') {
        j.fate = 'gone';
        await paste(h);
        assert.ok(says(h, UNSURE) && canGoOn(h));
        h.shell.say(true);
        j.fate = null;
        await paste(h);
        assert.ok(pill(h) === 'on' && !isWaiting(h) && !says(h, UNSURE));
      } else if (end === 'fail') {
        j.attempt = { ...j.attempt, state: 'failed', reason: 'denied', error_code: 'denied' };
        await h.shell.tick();
        assert.ok(says(h, 'journal.window.sources.email.gmail.error.denied') && !isWaiting(h) && pill(h) === 'off');
        // The next one is told of in its own place alone.
        j.fate = { status: 409, body: { error: 'x', code: 'busy' } };
        await act(h, 'reconnect');
        await signIn(h);
        assert.strictEqual(h.root.querySelectorAll('.ss-notice.err').length, 1);
      } else {
        await act(h, 'oauth-cancel');
        assert.ok(!isWaiting(h) && pill(h) === 'off' && works(h));
        assert.deepStrictEqual(j.sent, ['disconnect', 'start', 'cancel']);
      }
      h.handle.dispose();
    }
  });

  await test('a disconnect that is made while no newer sign-in is there calls the open one off, as before', async () => {
    const { h, j } = await open({ ...STEADY, state: 'needs_attention', phase: 'needs_attention', attention_reason: 'gmail_sign_in_stopped', auth_mode: 'gmail_api', gmail_sign_in_offered: true }, null, { oauthBroker: waitingBroker });
    await act(h, 'gmail-reconnect');
    await MADE.disconnect.press(h);
    assert.ok(!isWaiting(h) && pill(h) === 'off');
    assert.deepStrictEqual(j.sent, ['start', 'disconnect', 'cancel']);
    h.handle.dispose();
  });

  await test('sign-in, cancel: after an address went, or when it was over already, the mailbox is read once', async () => {
    for (const first of ['handed', 'over', 'neither']) {
      const { h, j } = await waiting();
      if (first === 'handed') {
        j.fate = 'gone';
        await paste(h);
      }
      const before = reads(h);
      j.fate = first === 'over' ? { status: 410, body: { code: 'expired' } } : null;
      if (first !== 'neither') j.snap = { ...STEADY, auth_mode: 'gmail_api', gmail_sign_in_offered: true };
      await act(h, 'oauth-cancel');
      assert.ok(!isWaiting(h) && !says(h, UNSURE), first);
      assert.strictEqual(reads(h) - before, first === 'neither' ? 0 : 1, first);
      assert.strictEqual(pill(h) === 'on', first !== 'neither', first);
      h.handle.dispose();
    }
  });

  await test('a password that is typed after one was sent stays when that one is answered late', async () => {
    const rejected = { ...STEADY, state: 'needs_attention', phase: 'needs_attention', attention_reason: 'password_rejected' };
    const same = await inDoubt('recoverPassword', rejected);
    await same.reply({ success: true, status: same.j.snap });
    assert.ok(!says(same.h, UNSURE));
    assert.strictEqual(same.h.root.querySelector('#email-new-password').value, '', 'the one that was sent goes');
    same.h.handle.dispose();

    const { h, j, reply } = await inDoubt('recoverPassword', rejected);
    h.root.querySelector('#email-new-password').input('newer pass word');
    await reply({ success: true, status: j.snap });
    assert.ok(!says(h, UNSURE));
    assert.strictEqual(h.root.querySelector('#email-new-password').value, 'newer pass word');
    assert.ok(!JSON.stringify(h.shell.notices).includes('newer pass'));
    h.handle.dispose();
  });

  await test('attachment size formatting follows the journal locale, including zero bytes and Burmese Latin digits', async () => {
    const scan = { complete: true, paused: false, checked: 100, total: 100, sent_found: 20, eligible_sent: 18, earliest_month: 'march 2024', bodies_read: 0 };
    const acc = { sent_total: 20, in_journal: 0, removed_by_owner: 0, outside_choice: 18, left_out: { total: 0 } };
    const preview = (encodedBytes) => ({
      range: '30d', types: ['replies', 'new_messages', 'forwards'],
      ranges: { '30d': 18, '6m': 18, '1y': 18, all: 18, none: 0 },
      range_deltas: { '30d': 18, '6m': 18, '1y': 18, all: 18, none: 0 },
      types_in_selected_range: { replies: 10, new_messages: 5, forwards: 3 },
      selected_messages: 18, delta_messages: 18,
      estimate: { segments: 12, days: 4, thoughts: 12 },
      delta_estimate: { segments: 12, days: 4, thoughts: 12 },
      left_out: { total: 0 }, earliest_month: 'march 2024', covered_ranges: ['30d'],
      files: {
        sent: { files: 1, encoded_bytes: encodedBytes, unsupported: 0, too_large: 0, uncertain: 0, images: 1, pdfs: 0, already_synced: 0 },
        answered: { files: 0, encoded_bytes: 0, unsupported: 0, too_large: 0, uncertain: 0, images: 0, pdfs: 0, already_synced: 0 },
        automatic_limit: 8388608,
        hard_limit: 33554432,
      },
    });
    const casesToCheck = [
      ['en-US', 9400000, '9.4 MB'],
      ['de', 9400000, '9,4 MB'],
      ['fr', 9400000, '9,4\u202fMo'],
      ['my', 9400000, '9.4 MB'],
      ['fr', 0, '0\u202fMo'],
      ['my', 0, '0 MB'],
    ];
    for (const [lang, bytes, expected] of casesToCheck) {
      const h = harness(manifestDir, async ({ url, method }) => {
        if (url === '/app/sources/api/email' && method === 'GET') {
          return { status: 200, body: { source: 'email', state: 'setting_up', phase: 'awaiting_choice', provider: 'gmail', account: 'maya.chen@gmail.com', connected: true, syncing: false, scan, sync: { active: false, done: 0, total: 0 }, accounting: acc, runs: [] } };
        }
        if (url.startsWith('/app/sources/api/email/choice-preview') && method === 'GET') {
          return { status: 200, body: preview(bytes) };
        }
        throw new Error('unexpected ' + method + ' ' + url);
      }, { lang });
      await settle();
      const fold = h.root.querySelector('[data-files-breakdown]');
      assert.ok(fold !== null, `${lang}/${bytes}: expected breakdown fold`);
      assert.ok(fold.textContent.includes(expected), `${lang}/${bytes}: expected ${JSON.stringify(expected)} in ${JSON.stringify(fold.textContent)}`);
      if (lang === 'my') {
        assert.doesNotMatch(fold.textContent, /[\u1040-\u1049]/, `${lang}/${bytes}: unexpected Myanmar digits`);
      }
      h.handle.dispose();
    }
  });

  return cases;
};
