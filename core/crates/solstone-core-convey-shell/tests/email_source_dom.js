// SPDX-License-Identifier: AGPL-3.0-only
// Copyright (c) 2026 sol pbc

// End-to-end DOM tests for `/app/sources/email` running on the shared
// selective-sync frame (`SolSelectiveSync`) under plain Node.

const assert = require('assert');
const fs = require('fs');
const path = require('path');
const vm = require('vm');
const { journalContext } = require('./journal_catalog_dom.js');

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
  }
  get children() { return this.childNodes.filter((n) => n.nodeType === 1); }
  get className() { return this.getAttribute('class') || ''; }
  set className(v) { this.setAttribute('class', v); }
  get id() { return this.getAttribute('id') || ''; }
  setAttribute(k, v) { this.attrs.set(k, String(v)); }
  getAttribute(k) { return this.attrs.has(k) ? this.attrs.get(k) : null; }
  hasAttribute(k) { return this.attrs.has(k); }
  removeAttribute(k) { this.attrs.delete(k); }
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
  const requests = [];
  const timers = new Map();
  let nextTimer = 1;
  const ready = [];
  const win = {
    document: doc,
    location: { pathname: '/app/sources/email', href: 'http://journal.test/app/sources/email' },
    logError: () => {},
  };
  if (opts.oauthBroker) win.solstoneOAuthBroker = opts.oauthBroker;
  const ctx = journalContext({
    window: win, document: doc, location: win.location,
    Map, Set, Promise, Intl, Date, Math, Number, String, Object, Array, Boolean, JSON, Error, RegExp, encodeURIComponent, decodeURIComponent,
  });
  ctx.globalThis = win;
  vm.runInContext(fs.readFileSync(path.join(manifestDir, 'assets/sources/selective_sync_frame.js'), 'utf8'), ctx);
  vm.runInContext(fs.readFileSync(path.join(manifestDir, 'assets/sources/email_source.js'), 'utf8'), ctx);

  const viewCtx = {
    disposed: false,
    route: { pathname: '/app/sources/email' },
    now: () => NOW,
    timeZone: ZONE,
    ready: (s) => ready.push(s),
    on(target, type, fn) {
      target.addEventListener(type, fn);
      return () => target.removeEventListener(type, fn);
    },
    setTimeout(fn, ms) {
      const id = nextTimer++;
      timers.set(id, { fn, ms });
      return id;
    },
    clearTimeout(id) { timers.delete(id); },
    async fetch(url, init = {}) {
      const method = String(init.method || 'GET').toUpperCase();
      const body = init.body ? JSON.parse(init.body) : null;
      requests.push({ url: String(url), method, body });
      const res = await handler({ url: String(url), method, body });
      return {
        ok: res.status >= 200 && res.status < 300,
        status: res.status,
        json: async () => res.body,
      };
    },
  };

  const detail = win.SolSelectiveSync.getDetail('email');
  assert.notStrictEqual(detail, null, 'email detail registered on SolSelectiveSync');
  const handle = detail.mount(viewCtx, root, win.SolSelectiveSync);
  return { doc, root, requests, timers, ready, viewCtx, handle };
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
    assert.ok(h.root.textContent.includes('a Google app password gives full access to your Google account'), 'surface trust claim');
    assert.ok(h.root.textContent.includes('how this works and how to revoke it'), 'trust disclosure fold');
    assert.ok(h.root.textContent.includes("don't see app passwords in Google?"), 'help fold');
    const googleLink = h.root.querySelectorAll('a').find((a) => a.getAttribute('href') === 'https://myaccount.google.com/apppasswords');
    assert.notStrictEqual(googleLink, null, 'direct Google app passwords link');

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
    assert.strictEqual(h.doc.activeElement, h.root.querySelector('#email-app-password'), 'focuses password input on auth error');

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
    assert.notStrictEqual(statusLink, null, 'reuses /app/health/ status link');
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
    assert.strictEqual(h.root.querySelector('[data-fact="deleted"]'), null, 'deleted by you hidden at 0');
    assert.ok(h.root.textContent.includes('16,443'), 'sent total');
    assert.ok(h.root.textContent.includes('1,740'), 'in journal');
    assert.ok(h.root.textContent.includes('14,670'), 'outside choice');
    assert.ok(h.root.textContent.includes('to move an email to trash, open it in transcripts and delete it.'));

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
    assert.notStrictEqual(h.root.querySelector('[data-untick-note]'), null, 'untick future-only note shown');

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
    assert.notStrictEqual(h.root.querySelector('[data-fact="deleted"]'), null, 'deleted by you shown when > 0');

    h.root.querySelector('[data-email-action="recover-run"]').click();
    await settle();
    assert.ok(h.root.textContent.includes('recovered messages from trash.'));

    // Disconnect modal -> disconnected state -> reconnect prefills account
    h.root.querySelector('[data-email-action="disconnect"]').click();
    assert.ok(h.root.textContent.includes('disconnect Gmail?'));
    h.root.querySelector('[data-modal-confirm]').click();
    await settle();
    assert.ok(h.root.textContent.includes('Gmail is disconnected. 1,740 messages already in your journal stay.'));
    h.root.querySelector('[data-email-action="reconnect"]').click();
    assert.strictEqual(h.root.querySelector('#email-address').value, 'maya.chen@gmail.com');
    h.handle.dispose();
  });

  await test('needs_attention splits password_rejected (inline password form, no check now) from all_mail_hidden (try again, no password prompt)', async () => {
    // 1. password_rejected
    const pw = harness(manifestDir, async ({ url, method, body }) => {
      if (url === '/app/sources/api/email' && method === 'GET') {
        return {
          status: 200,
          body: { source: 'email', state: 'needs_attention', phase: 'needs_attention', provider: 'gmail', account: 'maya.chen@gmail.com', attention_reason: 'password_rejected', connected: true, syncing: false },
        };
      }
      if (url === '/app/sources/api/email/password' && method === 'PUT') {
        assert.strictEqual(body.app_password, 'newp assw ord1 2345');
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
    assert.strictEqual(pw.root.querySelector('[data-email-action="check-now"]'), null, 'check now hidden on password_rejected');
    assert.notStrictEqual(pw.root.querySelector('#email-new-password'), null, 'password field auto-opened');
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
    assert.strictEqual(imap.root.querySelector('#email-new-password'), null, 'no password prompt for IMAP block');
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
    assert.strictEqual(filesRow(h, 'names').querySelector('.ss-choice-row-r'), null, 'names only carries no file count');
    const band = h.root.querySelector('[data-files-estimate]');
    assert.notStrictEqual(band, null, 'file work shown in its own band');
    assert.ok(band.textContent.includes(k('journal.window.sources.email.files.estimate.files', [['quantity', 8], ['count', '8']])), 'readable files for the sent side');
    assert.strictEqual(band.querySelectorAll('.ss-est-unit').length, 1, 'file estimate carries single file-count unit');
    assert.notStrictEqual(h.root.querySelector('[data-files-breakdown]'), null, 'candidate breakdown fold');

    filesRow(h, 'both').querySelector('input').change();
    await settle();
    assert.ok(h.root.querySelector('[data-files-estimate]').textContent.includes(k('journal.window.sources.email.files.estimate.files', [['quantity', 14], ['count', '14']])), 'both sides adds answered files');
    assert.strictEqual(h.root.querySelector('[data-files-estimate]').querySelectorAll('.ss-est-unit').length, 1, 'single file-count unit only');

    filesRow(h, 'names').querySelector('input').change();
    await settle();
    assert.strictEqual(h.root.querySelector('[data-files-estimate]'), null, 'names only adds no file work');
    assert.strictEqual(h.root.querySelector('[data-keep-originals]'), null, 'no originals choice with names only');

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
    assert.strictEqual(h.root.querySelector('[data-files-estimate]'), null, 'no file work until the owner widens files');
    assert.strictEqual(confirmText(h), k('journal.window.sources.selective.action.save.choice'));

    filesRow(h, 'sent').querySelector('input').change();
    await settle();
    const band = h.root.querySelector('[data-files-estimate]');
    assert.notStrictEqual(band, null, 'file work shown although no messages are newly selected');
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
    assert.notStrictEqual(h.root.querySelector('[data-files-note="narrow"]'), null, 'narrowing says files already in the journal stay');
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
    assert.strictEqual(h.root.querySelector('[data-fact="files_thoughts"]'), null, 'no attachment thought-accounting row in steady state');
    h.handle.dispose();

    progress = { exchanges_done: 400, exchanges_total: 400 };
    h = mk();
    await settle();
    assert.strictEqual(h.root.querySelector('[data-fact="files_thoughts"]'), null, 'no attachment thought-accounting row once done');
    h.handle.dispose();

    choice.attachments = 'names';
    h = mk();
    await settle();
    assert.strictEqual(h.root.querySelector('[data-fact="files_history"]'), null, 'no file progress for names only');
    assert.strictEqual(h.root.querySelector('[data-fact="files"]').querySelector('.ss-fact-sub'), null, 'no originals line for names only');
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
    assert.notStrictEqual(fpEl, null, 'loopback fingerprint shown');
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
    assert.notStrictEqual(appPw.root.querySelector('#email-new-password'), null, 'password field shown for app_password_required');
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
    assert.strictEqual(certChanged.root.querySelector('#email-new-password'), null, 'no password field for changed local certificate');
    certChanged.handle.dispose();
  });

  await test('discovery detects Fastmail OAuth with read-write scope disclosure and completes broker sign-in into scanning', async () => {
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
    const h = harness(manifestDir, async ({ url, method, body }) => {
      if (url === '/app/sources/api/email' && method === 'GET') {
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
      if (url === '/app/sources/api/email/oauth/finish/att-1' && method === 'POST') {
        seenFinishes.push(body);
        return {
          status: 200,
          body: {
            success: true,
            status: {
              source: 'email', state: 'setting_up', phase: 'scanning', provider: 'imap', auth_mode: 'oauth',
              oauth_provider_id: 'fastmail', oauth_issuer: 'https://api.fastmail.com',
              account: 'maya@fastmail.com', host: 'imap.fastmail.com', port: 993, tls_mode: 'implicit_tls',
              connected: true, syncing: true,
              scan: { complete: false, paused: false, checked: 0, total: 120, sent_found: 0, eligible_sent: 0, bodies_read: 0 },
              sync: { active: false, done: 0, total: 0 },
              accounting: { sent_total: 0, in_journal: 0, removed_by_owner: 0, outside_choice: 0, left_out: { total: 0 } },
              runs: [],
            },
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
    assert.notStrictEqual(disc, null, 'oauth discovery card shown');
    assert.notStrictEqual(disc.querySelector('[data-oauth-scope-disclosure]'), null, 'read-write scope disclosure rendered');
    assert.ok(disc.textContent.includes('Fastmail'), 'mentions Fastmail');
    assert.ok(disc.textContent.includes('never sends, marks read, moves, or deletes mail'), 'read-only guarantee in disclosure');

    disc.querySelector('[data-email-action="oauth-start"]').click();
    await settle();

    assert.strictEqual(brokerOpts.preferences.length, 2, 'passes loopback + custom_scheme preferences');
    assert.strictEqual(brokerOpts.preferences[0].host, '127.0.0.1');
    assert.strictEqual(brokerOpts.preferences[1].uri, 'app.solstone:/callback');
    assert.strictEqual(seenStarts.length, 1);
    assert.strictEqual(seenStarts[0].issuer, 'https://api.fastmail.com');
    assert.strictEqual(seenStarts[0].broker_redirect_uri, 'http://127.0.0.1:43210/callback');
    assert.strictEqual(seenFinishes.length, 1);
    assert.ok(h.root.textContent.includes('scanning your mailbox headers'), 'transitions straight to scanning');
    h.handle.dispose();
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
    assert.notStrictEqual(h.root.querySelector('[data-discovery-card="split_choice"]'), null);
    h.root.querySelector('[data-split-choice="comcast_yahoo"]').click();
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
    assert.notStrictEqual(h.root.querySelector('[data-discovery-card="unsupported"]'), null);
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
    assert.notStrictEqual(h.root.querySelector('[data-discovery-card="forwarder"]'), null);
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
    assert.strictEqual(steady.root.querySelector('[data-email-action="toggle-password"]'), null, 'change password hidden for OAuth');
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
    assert.strictEqual(attn.root.querySelector('#email-new-password'), null, 'no password prompt for OAuth attention');
    const signInAgain = attn.root.querySelector('[data-email-action="oauth-reconnect"]');
    assert.notStrictEqual(signInAgain, null, 'sign in again button shown');
    signInAgain.click();
    await settle();
    assert.strictEqual(reconnected, true, 'OAuth reconnect invoked broker');
    assert.strictEqual(attn.root.querySelector('[data-email-action="toggle-password"]'), null, 'returned to OAuth steady');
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
          sign_in_custody: { tier: 'memory_only', mechanism: 'memory_only' },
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
      assert.notStrictEqual(band, null, tc.label + ': recovery band rendered');
      const heading = band.querySelector('h2');
      assert.notStrictEqual(heading, null, tc.label + ': heading rendered');
      assert.strictEqual(heading.textContent, copy.render(tc.headingKey), tc.label + ': heading key matches');
      const paragraphs = band.querySelectorAll('p');
      assert.ok(paragraphs.length >= 2, tc.label + ': intro and scope paragraphs rendered');
      assert.strictEqual(paragraphs[0].textContent, copy.render(tc.introKey), tc.label + ': intro key matches');
      assert.strictEqual(
        paragraphs[1].textContent,
        copy.render('journal.window.sources.email.gmail.recover.scope'),
        tc.label + ': scope key follows intro',
      );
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
    const googleFold = connect.root.querySelector('[data-gmail-trust-fold]');
    assert.notStrictEqual(googleFold, null, 'Google trust fold rendered');
    assert.ok(
      googleFold.textContent.includes(copy.render('journal.window.sources.email.gmail.fold.index')),
      'Google trust fold includes gmail.fold.index key',
    );
    const passwordRoute = connect.root.querySelector('[data-gmail-password-route]');
    assert.notStrictEqual(passwordRoute, null, 'app password fallback route rendered');
    assert.ok(
      passwordRoute.textContent.includes(copy.render('journal.window.sources.email.gmail.password.fold.index')),
      'app password fallback fold includes gmail.password.fold.index key',
    );
    connect.handle.dispose();
  });

  await test('pollEmailOAuthStatus stops polling on HTTP 403 and 404 without scheduling another timer', async () => {
    for (const errStatus of [403, 404]) {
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
            body: { code: errStatus === 403 ? 'attempt_owner_mismatch' : 'not_found' },
          };
        }
        if (url === '/app/sources/api/email/gmail/cancel' && method === 'POST') {
          return { status: 200, body: { success: true } };
        }
        throw new Error('unexpected ' + method + ' ' + url);
      });
      await settle();
      const btn = h.root.querySelector('[data-email-action="gmail-connect"]');
      assert.notStrictEqual(btn, null, 'gmail-connect button rendered for ' + errStatus);
      btn.fire({ type: 'click', preventDefault() {} });
      await settle();
      await settle();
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
    assert.notStrictEqual(hStorage.root.querySelector('[data-email-action="retry-sync"]'), null);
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
      assert.strictEqual(hDead.root.querySelector('[data-email-action="retry-sync"]'), null, reason + ' omits dead-end retry-sync');
      const disc = hDead.root.querySelector('[data-email-action="disconnect"]');
      assert.notStrictEqual(disc, null, reason + ' keeps disconnect');
      assert.ok(disc.className.includes('pri'), reason + ' promotes disconnect to primary');
      hDead.handle.dispose();
    }
  });

  return cases;
};
