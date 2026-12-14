// SPDX-License-Identifier: AGPL-3.0-only
// Copyright (c) 2026 sol pbc

const assert = require('assert');
const fs = require('fs');
const path = require('path');
const vm = require('vm');

const assets = path.join(__dirname, '../assets');
const repo = path.join(__dirname, '../../../..');
require(path.join(assets, 'static/notice_context.js'));
const notices = require(path.join(assets, 'notifications/notifications.js'));
const SolNotice = global.SolNotice;
global.window = global;
const ftlSource = fs.readFileSync(path.join(repo, 'i18n/catalog/source/en-US.ftl'), 'utf8');
const ftlValues = new Map();
{
  let currentId = null;
  let currentLines = [];
  for (const line of ftlSource.split(/\r?\n/)) {
    const match = line.match(/^([a-z][a-z0-9]*(?:\.[a-z][a-z0-9]*)+)\s*=\s*(.*)$/);
    if (match) {
      if (currentId) ftlValues.set(currentId, currentLines.join('\n').trim());
      currentId = match[1];
      currentLines = [match[2]];
    } else if (currentId && (/^\s+/.test(line) || line === '')) {
      currentLines.push(line);
    } else if (currentId) {
      ftlValues.set(currentId, currentLines.join('\n').trim());
      currentId = null;
      currentLines = [];
    }
  }
  if (currentId) ftlValues.set(currentId, currentLines.join('\n').trim());
}
const ftlIds = new Set(ftlValues.keys());
global.JournalI18n = {
  render(id) {
    if (!ftlIds.has(id)) throw new Error('Unknown message ' + id);
    return id;
  },
  renderHtml(id) { return id; },
  cardinalQuantity(n) { return String(n); },
};
vm.runInThisContext(
  fs.readFileSync(path.join(repo, 'core/crates/solstone-core-home-web/assets/week.js'), 'utf8'),
  { filename: 'week.js' },
);

const A = 'a'.repeat(32);
const B = 'b'.repeat(32);
const C = 'c'.repeat(32);
const OP = 'd'.repeat(32);
let cases = 0;

function test(name, fn) {
  return Promise.resolve()
    .then(fn)
    .then(() => {
      cases += 1;
    })
    .catch((error) => {
      error.message = name + ': ' + error.message;
      throw error;
    });
}

function decode(value) {
  return String(value)
    .replace(/&quot;/g, '"')
    .replace(/&#39;/g, "'")
    .replace(/&lt;/g, '<')
    .replace(/&gt;/g, '>')
    .replace(/&amp;/g, '&');
}

class TextNode {
  constructor(data, doc) {
    this.nodeType = 3;
    this.data = data;
    this.ownerDocument = doc;
    this.parentElement = null;
  }
  get textContent() { return this.data; }
}

class Element {
  constructor(tag, doc) {
    this.nodeType = 1;
    this.tagName = String(tag).toUpperCase();
    this.ownerDocument = doc;
    this.parentElement = null;
    this.childNodes = [];
    this.attrs = new Map();
    this._listeners = {};
    this.clientWidth = 0;
  }
  get children() { return this.childNodes.filter((node) => node.nodeType === 1); }
  get id() { return this.getAttribute('id') || ''; }
  set id(value) { this.setAttribute('id', value); }
  get className() { return this.getAttribute('class') || ''; }
  set className(value) { this.setAttribute('class', value); }
  get classList() {
    const el = this;
    const names = () => el.className.split(/\s+/).filter(Boolean);
    return {
      contains: (name) => names().includes(name),
      add: (name) => { if (!names().includes(name)) el.className = names().concat(name).join(' '); },
      remove: (name) => { el.className = names().filter((item) => item !== name).join(' '); },
    };
  }
  get hidden() { return this.hasAttribute('hidden'); }
  set hidden(value) { if (value) this.setAttribute('hidden', ''); else this.removeAttribute('hidden'); }
  get textContent() { return this.childNodes.map((node) => node.textContent).join(''); }
  set textContent(value) {
    this.childNodes = [];
    if (value != null && value !== '') this.appendChild(new TextNode(String(value), this.ownerDocument));
  }
  set innerHTML(html) {
    this.childNodes = [];
    parseFragment(html, this.ownerDocument).forEach((node) => this.appendChild(node));
  }
  appendChild(node) {
    node.parentElement = this;
    this.childNodes.push(node);
    return node;
  }
  getAttribute(name) { return this.attrs.has(name) ? this.attrs.get(name) : null; }
  setAttribute(name, value) { this.attrs.set(name, String(value)); }
  hasAttribute(name) { return this.attrs.has(name); }
  removeAttribute(name) { this.attrs.delete(name); }
  addEventListener(type, fn) { (this._listeners[type] || (this._listeners[type] = [])).push(fn); }
  focus() { this.ownerDocument.activeElement = this; }
  closest(selector) {
    let node = this;
    while (node && node.nodeType === 1) {
      if (matches(node, selector)) return node;
      node = node.parentElement;
    }
    return null;
  }
  contains(node) {
    let at = node;
    while (at) {
      if (at === this) return true;
      at = at.parentElement;
    }
    return false;
  }
  removeChild(node) {
    const index = this.childNodes.indexOf(node);
    if (index >= 0) {
      this.childNodes.splice(index, 1);
      node.parentElement = null;
    }
    return node;
  }
  replaceWith(node) {
    const parent = this.parentElement;
    if (!parent) return;
    if (node.parentElement && node.parentElement !== parent) node.parentElement.removeChild(node);
    const index = parent.childNodes.indexOf(this);
    this.parentElement = null;
    node.parentElement = parent;
    if (index >= 0) parent.childNodes.splice(index, 1, node);
    else parent.childNodes.push(node);
  }
  removeEventListener(type, fn) {
    const list = this._listeners[type];
    if (!list) return;
    const index = list.indexOf(fn);
    if (index >= 0) list.splice(index, 1);
  }
  get style() {
    if (!this._style) this._style = {};
    return this._style;
  }
  getClientRects() {
    let at = this;
    while (at && at.nodeType === 1) {
      if (at.hidden) return [];
      at = at.parentElement;
    }
    return [{}];
  }
  querySelector(selector) { return query(this, selector, true); }
  querySelectorAll(selector) { return query(this, selector, false); }
}

function parseAttrs(el, raw) {
  const re = /([^\s=\/>]+)(?:\s*=\s*"([^"]*)")?/g;
  let match;
  while ((match = re.exec(raw))) {
    el.setAttribute(match[1], match[2] == null ? '' : decode(match[2]));
  }
}

function parseFragment(html, doc) {
  const root = new Element('div', doc);
  const stack = [root];
  const re = /<(\/?)([A-Za-z][\w-]*)([^>]*?)>/g;
  let cursor = 0;
  let match;
  while ((match = re.exec(html))) {
    if (match.index > cursor) {
      const text = decode(html.slice(cursor, match.index));
      if (text) stack[stack.length - 1].appendChild(new TextNode(text, doc));
    }
    if (match[1] === '/') stack.pop();
    else {
      const el = new Element(match[2], doc);
      parseAttrs(el, match[3]);
      stack[stack.length - 1].appendChild(el);
      stack.push(el);
    }
    cursor = re.lastIndex;
  }
  if (cursor < html.length) {
    const text = decode(html.slice(cursor));
    if (text) stack[stack.length - 1].appendChild(new TextNode(text, doc));
  }
  return root.childNodes.slice();
}

function matches(el, selector) {
  return selector.trim().split(/\s*,\s*/).some((choice) => {
    const parts = choice.trim().split(/\s+/);
    if (parts.length !== 1) return false;
    return matchSimple(el, parts[0]);
  });
}

function matchSimple(el, sel) {
  if (!el || el.nodeType !== 1 || !sel) return false;
  let rest = sel;
  const tag = rest.match(/^[A-Za-z][\w-]*/);
  if (tag) {
    if (el.tagName !== tag[0].toUpperCase()) return false;
    rest = rest.slice(tag[0].length);
  }
  while (rest) {
    if (rest[0] === '.') {
      const found = rest.match(/^\.([^\s#.\[:]+)/);
      if (!found || !el.classList.contains(found[1])) return false;
      rest = rest.slice(found[0].length);
    } else if (rest[0] === '#') {
      const found = rest.match(/^#([^\s#.\[:]+)/);
      if (!found || el.id !== found[1]) return false;
      rest = rest.slice(found[0].length);
    } else if (rest[0] === '[') {
      const found = rest.match(/^\[([^\]=~|^$*]+)(?:([~|^$*]?=)"([^"]*)")?\]/);
      if (!found) return false;
      const value = el.getAttribute(found[1]);
      if (value == null) return false;
      if (found[2] && value !== found[3]) return false;
      rest = rest.slice(found[0].length);
    } else return false;
  }
  return sel.length > 0;
}

function query(start, selector, one) {
  const parts = selector.trim().split(/\s+/).filter(Boolean);
  const found = [];
  function walk(node, depth) {
    if (depth >= parts.length) return;
    for (const child of node.children) {
      const matched = matchSimple(child, parts[depth]);
      if (matched && depth + 1 === parts.length && !found.includes(child)) {
        found.push(child);
        if (one) return;
      }
      walk(child, depth);
      if (one && found.length) return;
      if (matched && depth + 1 < parts.length) {
        walk(child, depth + 1);
        if (one && found.length) return;
      }
    }
  }
  walk(start, 0);
  return one ? (found[0] || null) : found;
}

function createDocument() {
  const doc = {
    nodeType: 9,
    hidden: false,
    activeElement: null,
    createElement: (tag) => new Element(tag, doc),
  };
  const html = new Element('html', doc);
  const body = new Element('body', doc);
  html.appendChild(body);
  doc.documentElement = html;
  doc.body = body;
  doc._listeners = {};
  doc.addEventListener = (type, fn) => {
    (doc._listeners[type] || (doc._listeners[type] = [])).push(fn);
  };
  doc.removeEventListener = (type, fn) => {
    const list = doc._listeners[type];
    if (!list) return;
    const index = list.indexOf(fn);
    if (index >= 0) list.splice(index, 1);
  };
  doc.getElementById = (id) => {
    const all = [];
    (function walk(node) {
      if (node.nodeType === 1 && node.id === id) all.push(node);
      (node.children || []).forEach(walk);
    })(html);
    return all[0] || null;
  };
  doc.querySelector = (selector) => query(html, selector, true);
  doc.querySelectorAll = (selector) => query(html, selector, false);
  return doc;
}

function fire(node, type, extras) {
  const event = Object.assign({ type, target: node, preventDefault() {}, stopPropagation() {} }, extras);
  let at = node;
  while (at) {
    (at._listeners && at._listeners[type] || []).slice().forEach((fn) => fn(event));
    at = at.parentElement || null;
  }
  return event;
}

function item(fields) {
  return Object.assign({
    id: A,
    kind: 'week',
    title: 'storage is tight',
    body: 'the journal disk is nearly full and this sentence is long enough to tell it from another notice',
    created_at: '2026-03-02T18:00:00Z',
    target: '/app/settings#storage',
    state: 'active',
    read: false,
    viewed_at: null,
    revision: 4,
    attention_revision: 7,
  }, fields);
}

function collection(rows, extra) {
  return Object.assign({
    protocol_version: 1,
    items: rows,
    total: rows.length,
    cursor: null,
    unread_total: rows.filter((row) => !row.read && row.kind !== 'test').length,
    generation: 'g1',
    revision: 5,
  }, extra);
}

function http(status, body) {
  return { status, body };
}

function router(routes) {
  const calls = [];
  const fn = async (url, opts = {}) => {
    const body = opts.body ? JSON.parse(opts.body) : null;
    const call = { url: String(url), method: (opts.method || 'GET').toUpperCase(), body };
    calls.push(call);
    const path = call.url.split('?')[0];
    const handler = routes[call.method + ' ' + path];
    if (!handler) throw new Error('unexpected ' + call.method + ' ' + call.url);
    const result = await handler(call);
    if (result === 'throw') throw new Error('network');
    return {
      status: result.status,
      ok: result.status >= 200 && result.status < 300,
      json: async () => {
        if (result.body === 'bad') throw new Error('not json');
        return result.body;
      },
    };
  };
  fn.calls = calls;
  return fn;
}

function memory() {
  const box = new Map();
  return {
    box,
    store: {
      getItem: (key) => (box.has(key) ? box.get(key) : null),
      setItem: (key, value) => box.set(key, String(value)),
      removeItem: (key) => box.delete(key),
    },
  };
}

async function boot(options) {
  const doc = createDocument();
  const root = doc.createElement('main');
  root.id = 'notices-root';
  root.clientWidth = options.width == null ? 800 : options.width;
  doc.body.appendChild(root);
  const location = options.location || { pathname: options.path || '/app/notifications/', hash: options.hash || '' };
  const bag = options.storage || memory();
  const history = options.history || {
    push(path) { location.pathname = path; },
    replace(path) { location.pathname = path; },
  };
  const page = options.page || { addEventListener() {}, appEvents: options.events || null };
  page.document = doc;
  const ctl = notices.create({
    document: doc,
    location,
    fetch: options.fetch,
    history,
    storage: { store: bag.store, durable: options.durable !== false },
    global: page,
    ctx: options.ctx || null,
    now: options.now,
  });
  if (options.ready !== false) await ctl.ready;
  return { doc, root, ctl, location, bag, page };
}

function authContract() {
  const source = fs.readFileSync(path.join(assets, 'static/journal-web-host.js'), 'utf8');
  const prefix = 'window.solstoneAuthContract = Object.freeze(';
  const line = source.split('\n').find((row) => row.startsWith(prefix));
  if (!line || !line.endsWith(');')) throw new Error('auth contract shape');
  return Object.freeze(JSON.parse(line.slice(prefix.length, -2)));
}

function noticePage(extra) {
  return Object.assign({
    addEventListener() {},
    solstoneAuthContract: authContract(),
    solstoneOutside: { capableHost() { return false; } },
  }, extra || {});
}

function historyRoutes() {
  return {
    'GET /api/notifications': () => http(200, collection([item()])),
    ['GET /api/notifications/' + A]: () => http(200, { protocol_version: 1, item: item(), unread_total: 1 }),
    ['POST /api/notifications/' + A + '/view']: () => http(200, {
      protocol_version: 1,
      item: item({ read: true, viewed_at: '2026-03-02T19:00:00Z' }),
      unread_total: 0,
    }),
    ['POST /api/notifications/' + A + '/read']: (call) => http(200, {
      protocol_version: 1,
      item: item({ read: Boolean(call.body && call.body.read) }),
      unread_total: call.body && call.body.read ? 0 : 1,
    }),
  };
}

function viewPosts(fetch) {
  return fetch.calls.filter((call) => call.method === 'POST' && call.url.endsWith('/view')).length;
}

function rows(doc) {
  return doc.querySelectorAll('.notices-row');
}

function state(doc) {
  const node = doc.querySelector('[data-notice-state]');
  return node ? node.getAttribute('data-notice-state') : null;
}

const WEEK = '/app/home/week/20260302';

function weekPage(extra) {
  const page = Object.assign({ addEventListener() {}, removeEventListener() {}, observers: [] }, extra || {});
  function Observer(cb) {
    this.cb = cb;
    page.observers.push(this);
  }
  Observer.prototype.observe = function observe() {};
  Observer.prototype.disconnect = function disconnect() { this.disconnected = true; };
  page.MutationObserver = Observer;
  page.ping = () => page.observers.forEach((obs) => obs.cb());
  page.renderWeekPage = global.renderWeekPage;
  return page;
}

function weekBody(day, extra) {
  return Object.assign({
    day,
    title: 'the week',
    intro: '',
    cells: [{ state: 'noted', accessible_name: 'Monday', weekday: 'Mon', day_number: '2' }],
    rows: [],
  }, extra || {});
}

function viewCalls(fetch, id) {
  const suffix = '/' + (id || A) + '/view';
  return fetch.calls.filter((call) => call.method === 'POST' && call.url.endsWith(suffix));
}

function poke(doc) {
  (doc._listeners.visibilitychange || []).forEach((fn) => fn({ type: 'visibilitychange' }));
}

async function main() {
  delete global.solDashboardLock;

  await test('a row shows its kind, words, time, and text state, and markup stays text', async () => {
    const first = item({ title: '<b>no</b>', body: 'alpha notice body that is unique', state: 'resolved', target: '/app/home/week/20260302' });
    const second = item({
      id: B, title: 'yesterday', body: 'beta notice body that is unique', created_at: '2026-03-01T18:00:00Z', state: 'withdrawn', target: 'https://example.test/nope',
    });
    const fetch = router({
      'GET /api/notifications': () => http(200, collection([first, second], { unread_total: 6 })),
      ['POST /api/notifications/' + A + '/view']: () => http(200, { protocol_version: 1, item: first, unread_total: 6 }),
      ['POST /api/notifications/' + B + '/view']: () => http(200, { protocol_version: 1, item: second, unread_total: 6 }),
      'GET /app/home/api/week/20260302': () => http(200, weekBody('20260302')),
    });
    const page = await boot({ fetch, page: weekPage(), now: new Date('2026-03-02T20:00:00') });
    const shown = rows(page.doc);
    assert.strictEqual(shown.length, 2);
    assert.strictEqual(shown[0].querySelector('.notices-kind').textContent, 'week');
    assert.strictEqual(shown[0].querySelector('.notices-title').textContent, '<b>no</b>');
    assert.strictEqual(shown[0].querySelectorAll('b').length, 0);
    assert.ok(shown[0].querySelector('.notices-body').textContent.includes('alpha'));
    assert.ok(shown[0].querySelector('.notices-time').textContent.length > 0);
    assert.strictEqual(shown[0].querySelector('.notices-time').getAttribute('data-created-at'), first.created_at);
    assert.ok(shown[0].querySelector('.notices-read').textContent.includes('unread'));
    assert.ok(shown[0].querySelector('.notices-read').textContent.includes('resolved'));
    assert.ok(shown[1].querySelector('.notices-read').textContent.includes('withdrawn'));
    assert.strictEqual(page.doc.querySelectorAll('h2').length, 2);
    assert.strictEqual(page.doc.querySelector('.notices-live').getAttribute('data-unread-total'), '6');
    assert.strictEqual(page.doc.querySelector('[data-action="open"]'), null);
    assert.ok(!fetch.calls.some((call) => call.url.includes('/view')));
    fire(shown[0], 'click');
    await new Promise((resolve) => setTimeout(resolve, 0));
    const message = page.doc.querySelector('.notices-message');
    assert.strictEqual(message.querySelector('.notices-title').textContent, '<b>no</b>');
    assert.strictEqual(message.querySelector('h1'), null);
    assert.strictEqual(message.querySelector('h2'), null);
    assert.strictEqual(message.querySelector('.notices-kind').textContent, 'journal.window.health.status.weekly.reflection');
    assert.ok(message.querySelector('.notices-body').textContent.includes('alpha'));
    assert.strictEqual(page.doc.querySelector('[data-action="open-today"]').getAttribute('href'), '/app/home/week/20260302');
    assert.strictEqual(page.bag.store.getItem(SolNotice.INTENT_KEY), null);
    assert.strictEqual(page.doc.querySelector('.week-dashboard').getAttribute('data-week-day'), '20260302');
    assert.strictEqual(fetch.calls.filter((call) => call.url.includes('/view')).length, 1);
    fire(rows(page.doc)[1], 'click');
    await new Promise((resolve) => setTimeout(resolve, 0));
    assert.strictEqual(page.doc.querySelector('.notices-state').textContent, 'journal.window.notifications.state.withdrawn');
    assert.strictEqual(page.doc.querySelector('.week-dashboard'), null);
  });

  await test('the list does not select or record a view, and a failed next page keeps earlier rows', async () => {
    let pageNo = 0;
    const fetch = router({
      'GET /api/notifications': (call) => {
        pageNo += 1;
        if (call.url.includes('cursor=next')) return 'throw';
        return http(200, collection([item()], { total: 3, cursor: 'next', unread_total: 2 }));
      },
    });
    const page = await boot({ fetch });
    assert.ok(rows(page.doc).every((row) => row.getAttribute('aria-pressed') === 'false'));
    assert.ok(!fetch.calls.some((call) => call.method !== 'GET'));
    const before = rows(page.doc).length;
    fire(page.doc.querySelector('[data-action="more"]'), 'click');
    await page.ctl.ready;
    await new Promise((resolve) => setTimeout(resolve, 0));
    assert.strictEqual(rows(page.doc).length, before);
    assert.notStrictEqual(state(page.doc), 'offline');
    assert.ok(page.doc.querySelector('[data-notice-stale]'));
    assert.ok(pageNo >= 2);
  });

  await test('a later page stays, a direct address opens, and coming back shows that message', async () => {
    const fetch = router({
      'GET /api/notifications': (call) => {
        if (call.url.includes('cursor=next')) {
          return http(200, collection([item({ id: B, title: 'earlier one', body: 'earlier full message' })], { cursor: null, unread_total: 1, revision: 6 }));
        }
        return http(200, collection([item()], { total: 2, cursor: 'next', unread_total: 2 }));
      },
      ['GET /api/notifications/' + C]: () => http(200, {
        protocol_version: 1,
        item: item({ id: C, title: 'off the page', body: 'the full off-page message' }),
        unread_total: 2,
      }),
      ['GET /api/notifications/' + A]: () => http(200, {
        protocol_version: 1,
        item: item(),
        unread_total: 2,
      }),
      ['POST /api/notifications/' + C + '/view']: () => http(200, {
        protocol_version: 1,
        item: item({ id: C, title: 'off the page', body: 'the full off-page message' }),
        unread_total: 2,
      }),
      ['POST /api/notifications/' + A + '/view']: () => http(200, {
        protocol_version: 1,
        item: item(),
        unread_total: 2,
      }),
    });
    const page = await boot({ fetch });
    fire(page.doc.querySelector('[data-action="more"]'), 'click');
    await new Promise((resolve) => setTimeout(resolve, 20));
    const titles = rows(page.doc).map((row) => row.querySelector('.notices-title').textContent);
    assert.deepStrictEqual(titles, ['storage is tight', 'earlier one']);
    const direct = await boot({
      fetch,
      path: '/app/notifications/' + C,
    });
    assert.strictEqual(direct.doc.querySelector('.notices-message .notices-body').textContent, 'the full off-page message');
    const back = await boot({ fetch, path: '/app/notifications/' + A });
    assert.strictEqual(back.doc.querySelector('.notices-message h2').textContent, 'storage is tight');
  });

  await test('empty, filtered, offline, old, locked, and failed reads stay distinct and post nothing', async () => {
    async function paint(status, body, path) {
      const fetch = router({
        'GET /api/notifications': () => http(status, body),
        ['GET /api/notifications/' + A]: () => http(500, {}),
      });
      const page = await boot({ fetch, path });
      return { page, fetch };
    }
    const empty = await paint(200, collection([]));
    assert.strictEqual(state(empty.page.doc), 'empty');
    assert.ok(empty.page.doc.querySelector('a[href="/app/home/"]'));
    const unread = await boot({
      fetch: router({
        'GET /api/notifications': (call) => http(200, call.url.includes('unread=1') ? collection([]) : collection([item({ read: true })])),
      }),
    });
    fire(unread.doc.querySelector('[data-action="filter"]'), 'click');
    await new Promise((resolve) => setTimeout(resolve, 20));
    assert.strictEqual(state(unread.doc), 'unread-empty');
    const offline = await paint(500, {});
    assert.strictEqual(state(offline.page.doc), 'offline');
    assert.ok(offline.page.doc.querySelector('[data-action="retry"]'));
    const old = await paint(404, {});
    assert.strictEqual(state(old.page.doc), 'old');
    const bad = await paint(200, { protocol_version: 0 });
    assert.strictEqual(state(bad.page.doc), 'old');
    const locked = await paint(401, {});
    assert.strictEqual(state(locked.page.doc), 'locked');
    const failedFetch = router({
      'GET /api/notifications': () => http(200, collection([])),
      ['GET /api/notifications/' + A]: () => http(500, 'bad'),
    });
    const failed = await boot({
      fetch: failedFetch,
      path: '/app/notifications/' + A,
    });
    assert.ok(failed.doc.querySelector('[data-notice-state="failed"]'));
    assert.strictEqual(failed.doc.querySelector('[data-notice-state="old"]'), null);
    for (const sample of [empty, offline, old, bad, locked]) {
      assert.ok(!sample.fetch.calls.some((call) => call.url.includes('/view') || call.url.includes('/read')));
    }
    assert.ok(!failedFetch.calls.some((call) => call.url.includes('/view') || call.url.includes('/read')));
    let lists = 0;
    const seen = await boot({
      fetch: router({
        'GET /api/notifications': () => {
          lists += 1;
          if (lists > 1) return 'throw';
          return http(200, collection([item()], { unread_total: 4 }));
        },
      }),
    });
    seen.ctl.loadList(null);
    await new Promise((resolve) => setTimeout(resolve, 20));
    assert.strictEqual(seen.doc.querySelector('.notices-live').getAttribute('data-unread-total'), '4');
    assert.ok(seen.doc.querySelector('[data-notice-stale]'));
    assert.strictEqual(rows(seen.doc).length, 1);
  });

  await test('opening, keyboard, width, arrival, and the unread filter follow the row', async () => {
    const css = fs.readFileSync(path.join(assets, 'notifications/workspace.html'), 'utf8');
    assert.ok(css.includes('min-width: 720px'));
    assert.ok(css.includes('min-height: 46px'));
    let current = item({ read: true });
    const fetch = router({
      'GET /api/notifications': () => http(200, collection([current, item({ id: B, kind: 'test', title: 'probe', read: false })], { unread_total: 1 })),
      ['POST /api/notifications/' + A + '/read']: (call) => {
        current = item({ read: call.body.read, revision: 8 });
        return http(200, { protocol_version: 1, item: current, unread_total: call.body.read ? 0 : 1 });
      },
      ['POST /api/notifications/' + A + '/view']: () => http(200, { protocol_version: 1, item: current, unread_total: 1 }),
    });
    const page = await boot({ fetch, width: 400 });
    assert.strictEqual(page.doc.activeElement, null);
    const row = rows(page.doc)[0];
    fire(row, 'keydown', { key: 'Enter' });
    await new Promise((resolve) => setTimeout(resolve, 20));
    assert.strictEqual(page.doc.querySelector('.notices-message .notices-body').textContent, current.body);
    assert.strictEqual(page.doc.querySelector('.notices-message').getAttribute('data-notice-focus'), 'message');
    assert.strictEqual(page.doc.activeElement, page.doc.querySelector('.notices-message'));
    assert.strictEqual(page.doc.querySelector('.notices-list').hidden, true);
    page.root.clientWidth = 720;
    page.ctl.paint();
    assert.strictEqual(page.doc.querySelector('.notices-list').hidden, false);
    assert.strictEqual(page.doc.querySelector('.notices-detail').hidden, false);
    const readButton = page.doc.querySelector('[data-action="read"]');
    fire(readButton, 'keydown', { key: ' ' });
    await new Promise((resolve) => setTimeout(resolve, 20));
    assert.ok(fetch.calls.some((call) => call.url.endsWith('/read') && call.body.read === false));
    assert.ok(rows(page.doc).some((candidate) => candidate.getAttribute('data-id') === A));
    page.root.clientWidth = 400;
    page.ctl.paint();
    fire(page.doc.querySelector('[data-action="back"]'), 'click');
    assert.strictEqual(page.ctl.openId(), null);
    assert.strictEqual(page.doc.activeElement.getAttribute('data-id'), A);
    fire(page.doc.querySelector('[data-action="filter"]'), 'click');
    await new Promise((resolve) => setTimeout(resolve, 20));
    assert.ok(!rows(page.doc).some((candidate) => candidate.querySelector('.notices-kind').textContent === 'test'));
    current = item({ title: 'arrived title', body: 'arrived body', revision: 9 });
    const focused = page.doc.activeElement.getAttribute('data-notice-focus');
    await page.ctl.onChanged({ tract: 'notifications', event: 'changed', generation: 'g1', revision: 9 });
    assert.strictEqual(page.ctl.openId(), null);
    assert.ok(!page.doc.querySelector('.notices-live').textContent.includes('arrived title'));
    assert.ok(!page.doc.querySelector('.notices-live').textContent.includes('arrived body'));
    assert.strictEqual(page.doc.activeElement.getAttribute('data-notice-focus'), focused);
    assert.strictEqual(global.Notification, undefined);
  });

  await test('a view waits for a real open and paints the returned read state', async () => {
    const opened = item({ viewed_at: null });
    let views = 0;
    const fetch = router({
      'GET /api/notifications': () => http(200, collection([opened])),
      ['GET /api/notifications/' + A]: () => http(200, { protocol_version: 1, item: Object.assign({}, opened, { revision: 99 }), unread_total: 1 }),
      ['POST /api/notifications/' + A + '/view']: (call) => {
        views += 1;
        assert.strictEqual(call.body.protocol_version, 1);
        assert.strictEqual(call.body.generation, 'g1');
        assert.strictEqual(call.body.revision, 4);
        assert.strictEqual(call.body.attention_revision, 7);
        assert.strictEqual(call.body.operation_id.length, 32);
        return http(200, {
          protocol_version: 1,
          item: Object.assign({}, opened, { read: false, viewed_at: '2026-03-02T19:00:00Z', attention_revision: 8 }),
          unread_total: 3,
        });
      },
      ['POST /api/notifications/' + A + '/read']: () => http(200, { protocol_version: 1, item: Object.assign({}, opened, { read: true }), unread_total: 0 }),
    });
    const hidden = await boot({ fetch });
    hidden.doc.hidden = true;
    fire(rows(hidden.doc)[0], 'click');
    await new Promise((resolve) => setTimeout(resolve, 20));
    assert.strictEqual(views, 0);
    hidden.doc.hidden = false;
    hidden.doc.documentElement.setAttribute('data-dashboard-covered', '');
    fire(rows(hidden.doc)[0], 'click');
    await new Promise((resolve) => setTimeout(resolve, 20));
    assert.strictEqual(views, 0);
    hidden.doc.documentElement.removeAttribute('data-dashboard-covered');
    global.solDashboardLock = { covered: true };
    fire(rows(hidden.doc)[0], 'click');
    await new Promise((resolve) => setTimeout(resolve, 20));
    assert.strictEqual(views, 0);
    delete global.solDashboardLock;
    const quiet = await boot({ fetch });
    await quiet.ctl.setHost({ v: 1, visible: false, id: A, intent: OP });
    assert.strictEqual(views, 0);
    fire(quiet.doc.querySelector('[data-action="read"]'), 'click');
    await new Promise((resolve) => setTimeout(resolve, 20));
    assert.ok(fetch.calls.some((call) => call.url.endsWith('/read')));
    assert.strictEqual(views, 0);
    const open = await boot({ fetch });
    fire(rows(open.doc)[0], 'click');
    await new Promise((resolve) => setTimeout(resolve, 30));
    assert.strictEqual(views, 1);
    assert.strictEqual(open.doc.querySelector('[data-viewed-at]').getAttribute('data-viewed-at'), '2026-03-02T19:00:00Z');
    assert.strictEqual(open.doc.querySelector('.notices-live').getAttribute('data-unread-total'), '3');
    assert.ok(open.doc.querySelector('.notices-message .notices-read').textContent.includes('unread'));
    open.ctl.paint();
    assert.strictEqual(views, 1);
    const mismatched = await boot({ fetch, path: '/app/notifications/' + A });
    assert.strictEqual(views, 1);
    assert.ok(mismatched.doc.querySelector('.notices-message'));
  });

  await test('read, unread, a stale view, and a rejected write keep the later intent', async () => {
    let releaseView;
    let reads = 0;
    let current = item({ read: true, revision: 4 });
    const fetch = router({
      'GET /api/notifications': () => http(200, collection([current])),
      ['GET /api/notifications/' + A]: () => http(200, { protocol_version: 1, item: Object.assign({}, current, { revision: 11 }), unread_total: 1 }),
      ['POST /api/notifications/' + A + '/view']: () => new Promise((resolve) => {
        releaseView = () => resolve(http(200, { protocol_version: 1, item: Object.assign({}, current, { read: true }), unread_total: 0 }));
      }),
      ['POST /api/notifications/' + A + '/read']: (call) => {
        reads += 1;
        if (reads === 1) return http(409, {});
        current = item({ read: call.body.read, revision: call.body.revision });
        return http(200, { protocol_version: 1, item: current, unread_total: call.body.read ? 0 : 1 });
      },
    });
    const page = await boot({ fetch });
    fire(rows(page.doc)[0], 'click');
    await new Promise((resolve) => setTimeout(resolve, 10));
    fire(page.doc.querySelector('[data-action="read"]'), 'click');
    await new Promise((resolve) => setTimeout(resolve, 30));
    assert.strictEqual(reads, 1);
    assert.strictEqual(page.doc.querySelector('.notices-message .notices-read').textContent, 'journal.window.notifications.read');
    assert.strictEqual(fetch.calls.filter((call) => call.url.endsWith('/view')).length, 1);
    releaseView();
    await new Promise((resolve) => setTimeout(resolve, 20));
    assert.strictEqual(page.doc.querySelector('.notices-message .notices-read').textContent, 'journal.window.notifications.read');
    const viewCalls = fetch.calls.filter((call) => call.url.endsWith('/view'));
    assert.strictEqual(viewCalls.length, 1);
    assert.strictEqual(reads, 1);
    assert.strictEqual(fetch.calls.filter((call) => call.url.endsWith('/read')).length, 1);
  });

  await test('a failed write keeps one pending body and a read-only rejection is shown', async () => {
    let fail = true;
    let forbid = false;
    const current = item();
    const fetch = router({
      'GET /api/notifications': () => http(200, collection([current])),
      ['POST /api/notifications/' + A + '/view']: () => http(200, { protocol_version: 1, item: current, unread_total: 1 }),
      ['POST /api/notifications/' + A + '/read']: (call) => {
        if (forbid) return http(403, {});
        if (fail) return 'throw';
        return http(200, { protocol_version: 1, item: Object.assign({}, current, { read: true }), unread_total: 0 });
      },
    });
    const page = await boot({ fetch });
    fire(rows(page.doc)[0], 'click');
    await new Promise((resolve) => setTimeout(resolve, 20));
    const notice = SolNotice.create({ document: page.doc, location: page.location, fetch, storage: { store: page.bag.store, durable: true } });
    notice.setPending({ id: A, op: 'view', operation_id: OP, generation: 'g1', revision: 4, attention_revision: 7 });
    fire(page.doc.querySelector('[data-action="read"]'), 'click');
    await new Promise((resolve) => setTimeout(resolve, 20));
    const pending = JSON.parse(page.bag.store.getItem(SolNotice.PENDING_KEY));
    assert.strictEqual(pending.op, 'read');
    assert.ok(!('title' in pending) && !('body' in pending));
    fail = false;
    fire(page.doc.querySelector('[data-action="read"]'), 'click');
    await new Promise((resolve) => setTimeout(resolve, 20));
    const again = fetch.calls.filter((call) => call.url.endsWith('/read'));
    assert.strictEqual(again[0].body.operation_id, again[1].body.operation_id);
    assert.strictEqual(page.bag.store.getItem(SolNotice.PENDING_KEY), null);
    forbid = true;
    fail = false;
    fire(page.doc.querySelector('[data-action="read"]'), 'click');
    await new Promise((resolve) => setTimeout(resolve, 20));
    assert.strictEqual(page.doc.querySelector('[data-notice-write]').getAttribute('data-notice-write'), 'rejected');
  });

  await test('two sessions keep their own open notice', async () => {
    let bodyA = 'message for A';
    const fetch = router({
      'GET /api/notifications': () => http(200, collection([
        item({ body: bodyA }),
        item({ id: B, title: 'bee', body: 'message for B' }),
      ])),
      ['GET /api/notifications/' + A]: () => http(200, { protocol_version: 1, item: item({ body: bodyA }), unread_total: 2 }),
      ['GET /api/notifications/' + B]: () => http(200, { protocol_version: 1, item: item({ id: B, title: 'bee', body: 'message for B' }), unread_total: 2 }),
      ['POST /api/notifications/' + A + '/view']: () => http(200, { protocol_version: 1, item: item({ body: bodyA }), unread_total: 2 }),
      ['POST /api/notifications/' + B + '/view']: () => http(200, { protocol_version: 1, item: item({ id: B, body: 'message for B' }), unread_total: 2 }),
    });
    const left = await boot({ fetch, path: '/app/notifications/' + A });
    const right = await boot({ fetch, path: '/app/notifications/' + B });
    bodyA = 'message for A changed';
    await left.ctl.onChanged({ tract: 'notifications', event: 'changed', generation: 'g1', revision: 8 });
    assert.strictEqual(left.doc.querySelector('.notices-message .notices-body').textContent, 'message for A changed');
    assert.strictEqual(left.ctl.openId(), A);
    assert.strictEqual(right.ctl.openId(), B);
    assert.strictEqual(right.doc.querySelector('.notices-message .notices-body').textContent, 'message for B');
    assert.ok(!fs.readFileSync(path.join(assets, 'notifications/notifications.js'), 'utf8').includes("event === 'cancel'"));
    assert.ok(!fs.readFileSync(path.join(assets, 'notifications/notifications.js'), 'utf8').includes("event === 'reset'"));
  });

  await test('a destination posts only after its own success render, and a failed post keeps the operation', async () => {
    const bag = memory();
    const doc = createDocument();
    const location = { pathname: '/app/home/week/20260302/', hash: '' };
    const calls = [];
    let mode = '503';
    const fetch = async (url, opts) => {
      calls.push({ url, body: JSON.parse(opts.body) });
      if (mode === 'throw') throw new Error('network');
      if (mode === 'bad') return { status: 500, ok: false, json: async () => { throw new Error('not json'); } };
      if (mode === '503') return { status: 503, ok: false, json: async () => ({ protocol_version: 1 }) };
      if (mode === '404') return { status: 404, ok: false, json: async () => ({}) };
      return { status: 200, ok: true, json: async () => ({ protocol_version: 1, item: item({ read: false, viewed_at: '2026-03-02T19:00:00Z' }), unread_total: 1 }) };
    };
    const surface = { sessionStorage: bag.store };
    const ctx = SolNotice.create({ document: doc, location, fetch, storage: { store: bag.store, durable: true }, global: surface });
    ctx.setIntent({ id: A, intent: OP, target: '/app/home/week/20260302', generation: 'g1', revision: 4, attention_revision: 7 });
    doc.body.innerHTML = '<p class="surface-state--loading"></p><div data-week-days></div>';
    await ctx.scan();
    assert.strictEqual(calls.length, 0);
    assert.ok(ctx.intent());
    doc.body.innerHTML = '<p class="surface-state--error"></p><div class="week-dashboard" data-week-day="20260302"></div>';
    await ctx.scan();
    assert.strictEqual(calls.length, 0);
    doc.body.innerHTML = '<div class="week-dashboard" data-week-day="20260301"></div>';
    await ctx.scan();
    assert.strictEqual(calls.length, 0);
    doc.body.innerHTML = '<div class="week-dashboard" data-week-day="20260302"></div>';
    await ctx.scan();
    assert.strictEqual(calls.length, 1);
    assert.strictEqual(calls[0].body.operation_id, OP);
    await ctx.scan();
    assert.strictEqual(calls.length, 2);
    assert.strictEqual(calls[1].body.operation_id, OP);
    mode = 'bad';
    await ctx.scan();
    mode = 'throw';
    await ctx.scan();
    assert.strictEqual(calls[3].body.operation_id, OP);
    mode = '200';
    await ctx.scan();
    assert.strictEqual(ctx.intent(), null);
    await ctx.scan();
    assert.strictEqual(calls.length, 5);
    ctx.setIntent({ id: A, intent: OP, target: '/app/settings#storage', generation: 'g1', revision: 4, attention_revision: 7 });
    location.pathname = '/app/home/';
    location.hash = '';
    await ctx.scan();
    assert.strictEqual(ctx.intent(), null);
    assert.strictEqual(calls.length, 5);
    ctx.setIntent({ id: A, intent: OP, target: '/app/settings#storage', generation: 'g1', revision: 4, attention_revision: 7 });
    location.pathname = '/app/settings/';
    location.hash = '#storage';
    doc.body.innerHTML = '<section id="section-storage"></section>';
    await ctx.scan();
    assert.strictEqual(calls.length, 5);
    doc.getElementById('section-storage').classList.add('active');
    mode = '404';
    await ctx.scan();
    assert.strictEqual(calls.length, 6);
    assert.strictEqual(ctx.intent(), null);
    ctx.setIntent({ id: A, intent: OP, target: '/app/health/#registeredClientsCard', generation: 'g1', revision: 4, attention_revision: 7 });
    location.pathname = '/app/health';
    location.hash = '#registeredClientsCard';
    doc.body.innerHTML = '<section id="registeredClientsCard" class="hidden"><p data-read-state="unavailable"></p></section>';
    await ctx.scan();
    assert.strictEqual(calls.length, 6);
    doc.getElementById('registeredClientsCard').classList.remove('hidden');
    await ctx.scan();
    assert.strictEqual(calls.length, 6);
    doc.getElementById('registeredClientsCard').textContent = '';
    mode = '200';
    await ctx.scan();
    assert.strictEqual(calls.length, 7);
    assert.strictEqual(calls[6].body.operation_id, OP);
    const beforeCover = calls.length;
    surface.__solstoneNoticeHost = { v: 1, visible: false, id: A, intent: OP };
    ctx.setIntent({ id: A, intent: OP, target: '/app/home/week/20260302', generation: 'g1', revision: 4, attention_revision: 7 });
    location.pathname = '/app/home/week/20260302/';
    location.hash = '';
    doc.body.innerHTML = '<div class="week-dashboard" data-week-day="20260302"></div>';
    await ctx.scan();
    assert.strictEqual(calls.length, beforeCover);
    surface.__solstoneNoticeHost = { v: 1, visible: true, id: A, intent: OP };
    await ctx.scan();
    assert.strictEqual(calls.length, beforeCover);
    doc.hidden = true;
    await ctx.scan();
    assert.strictEqual(calls.length, beforeCover);
    doc.hidden = false;
    doc.documentElement.setAttribute('data-dashboard-covered', '');
    await ctx.scan();
    assert.strictEqual(calls.length, beforeCover);
    doc.documentElement.removeAttribute('data-dashboard-covered');
    await ctx.scan();
    assert.strictEqual(calls.length, beforeCover);
    const stored = JSON.stringify(bag.box);
    assert.ok(!stored.includes('storage is tight'));
  });

  function readLine(doc) {
    const message = doc.querySelector('.notices-message');
    const line = message && message.querySelector('.notices-read');
    return line ? line.textContent : '';
  }

  async function bootHeldView(routes) {
    let releaseView = null;
    const events = {
      listen(tract, cb) { events.changed = cb; assert.strictEqual(tract, 'notifications'); },
      onConnectionState(cb) { cb({ connected: true }); },
    };
    const fetch = router(Object.assign({
      ['POST /api/notifications/' + A + '/view']: () => new Promise((resolve) => {
        releaseView = () => resolve(http(200, {
          protocol_version: 1,
          item: item({ read: true, viewed_at: '2026-12-13T21:53:56Z', attention_revision: 8 }),
          unread_total: 0,
          generation: 'g1',
          revision: 8,
        }));
      }),
    }, routes));
    const page = await boot({ fetch, events, path: '/app/notifications/' + A });
    assert.strictEqual(typeof releaseView, 'function');
    assert.strictEqual(fetch.calls.filter((call) => call.url.endsWith('/view')).length, 1);
    assert.strictEqual(page.page.__solstoneNoticeSelection, null);
    return { page, fetch, events, releaseView };
  }

  await test('a held view stays when nothing newer arrives', async () => {
    const held = await bootHeldView({
      'GET /api/notifications': () => http(200, collection([item()], { unread_total: 1, revision: 7 })),
      ['GET /api/notifications/' + A]: () => http(200, {
        protocol_version: 1,
        item: item(),
        unread_total: 1,
        generation: 'g1',
        revision: 7,
      }),
    });
    held.releaseView();
    await new Promise((resolve) => setTimeout(resolve, 0));
    assert.strictEqual(readLine(held.page.doc), 'journal.window.notifications.read');
    assert.strictEqual(held.page.doc.querySelector('.notices-live').getAttribute('data-unread-total'), '0');
    assert.strictEqual(held.fetch.calls.filter((call) => call.url.endsWith('/view')).length, 1);
  });

  await test('a held view cannot replace a newer attention decision', async () => {
    let stage = 'boot';
    const newer = {
      protocol_version: 1,
      item: item({ read: false, viewed_at: '2026-12-13T21:53:56Z', attention_revision: 9 }),
      unread_total: 1,
      generation: 'g1',
      revision: 9,
    };
    const held = await bootHeldView({
      'GET /api/notifications': () => http(200, stage === 'boot'
        ? collection([item()], { unread_total: 1, revision: 7 })
        : collection([newer.item], { unread_total: 1, revision: 9 })),
      ['GET /api/notifications/' + A]: () => http(200, stage === 'boot' ? {
        protocol_version: 1,
        item: item(),
        unread_total: 1,
        generation: 'g1',
        revision: 7,
      } : newer),
    });
    stage = 'newer';
    await held.events.changed({ tract: 'notifications', event: 'changed', generation: 'g1', revision: 9 });
    assert.strictEqual(readLine(held.page.doc), 'journal.window.notifications.unread');
    assert.strictEqual(held.page.doc.querySelector('.notices-live').getAttribute('data-unread-total'), '1');
    held.releaseView();
    await new Promise((resolve) => setTimeout(resolve, 0));
    assert.strictEqual(readLine(held.page.doc), 'journal.window.notifications.unread');
    assert.strictEqual(held.page.doc.querySelector('.notices-live').getAttribute('data-unread-total'), '1');
    assert.strictEqual(held.fetch.calls.filter((call) => call.url.endsWith('/view')).length, 1);
  });

  await test('device rows, permission, and the settings and status doors', async () => {
    const doc = createDocument();
    const button = doc.createElement('button');
    button.id = 'notice-permission';
    const devices = doc.createElement('div');
    devices.id = 'notice-devices';
    const retry = doc.createElement('button');
    retry.id = 'notice-devices-retry';
    retry.hidden = true;
    doc.body.appendChild(button);
    doc.body.appendChild(devices);
    doc.body.appendChild(retry);
    let permission = 'granted';
    let asks = 0;
    let embedded = false;
    const bound = SolNotice.bindNotices({
      document: doc,
      fetch: async (url) => {
        if (String(url).includes('/api/push/paired-alerts')) return { ok: false, status: 404, json: async () => ({}) };
        return { ok: true, status: 200, json: async () => ({ items: [{ platform: 'Android', registered_at: 'Monday', target: 'phone.example', environment: 'prod' }], total: 1, cursor: null }) };
      },
      permission: () => permission,
      embedded: () => embedded,
      requestPermission: async () => { asks += 1; permission = 'granted'; },
    });
    await bound.load();
    const row = devices.querySelector('li');
    assert.strictEqual(row.textContent, 'Android Monday');
    assert.ok(!row.textContent.includes('phone.example'));
    assert.ok(!row.textContent.includes('prod'));
    assert.strictEqual(devices.querySelector('[data-notice-pause]'), null);
    assert.strictEqual(devices.querySelector('[data-notice-ambiguous]'), null);
    assert.ok(!devices.textContent.toLowerCase().includes('this device'));
    fire(button, 'click');
    assert.strictEqual(asks, 0);
    permission = 'default';
    fire(button, 'click');
    await new Promise((resolve) => setTimeout(resolve, 0));
    assert.strictEqual(asks, 1);
    SolNotice.renderDevices(devices, []);
    assert.strictEqual(devices.querySelector('[data-notice-devices]').getAttribute('data-notice-devices'), 'failed');
    SolNotice.renderDevices(devices, { devices: [] });
    assert.strictEqual(devices.querySelector('[data-notice-devices]').getAttribute('data-notice-devices'), 'failed');
    const settings = fs.readFileSync(path.join(repo, 'core/crates/solstone-core-settings-web/assets/workspace.html'), 'utf8');
    const section = settings.slice(settings.indexOf('id="section-notices"'), settings.indexOf('id="section-about"'));
    assert.ok(section.indexOf('href="/app/notifications/"') < section.indexOf('id="notice-permission"'));
    assert.ok(section.indexOf('id="notice-permission"') < section.indexOf('id="notice-devices"'));
    assert.ok(settings.includes('aria-selected="true"'));
    assert.ok(settings.includes("sectionId = 'guide'"));
    assert.ok(!settings.includes('id="storage"'));
    assert.ok(!settings.includes('PushManager.subscribe'));
    const shell = fs.readFileSync(path.join(assets, 'static/shell.html'), 'utf8');
    assert.ok(shell.indexOf('id="notice-history-link"') < shell.indexOf('id="notification-history"'));
    const status = fs.readFileSync(path.join(assets, 'static/status_pane.js'), 'utf8');
    assert.ok(!status.includes('requestNotificationPermission'));
    assert.ok(!status.includes('updateBellState'));
    assert.ok(!status.includes('notif-bell'));
    assert.ok(!shell.includes('id="notif-bell"'));
    assert.ok(shell.includes('id="notice-history-link"'));
    permission = 'absent';
    bound.label();
    assert.strictEqual(button.hidden, true);
    fire(button, 'click');
    await new Promise((resolve) => setTimeout(resolve, 0));
    assert.strictEqual(asks, 1);
    embedded = true;
    permission = 'default';
    bound.label();
    assert.strictEqual(button.hidden, true);
    fire(button, 'click');
    await new Promise((resolve) => setTimeout(resolve, 0));
    assert.strictEqual(asks, 1);
    embedded = false;
    permission = 'granted';
    bound.label();
    assert.strictEqual(button.hidden, false);
    assert.strictEqual(button.disabled, true);
    fire(button, 'click');
    await new Promise((resolve) => setTimeout(resolve, 0));
    assert.strictEqual(asks, 1);
    permission = 'denied';
    bound.label();
    assert.strictEqual(button.disabled, true);
    const home = fs.readFileSync(path.join(repo, 'core/crates/solstone-core-home-web/assets/home.js'), 'utf8');
    const css = fs.readFileSync(path.join(repo, 'core/crates/solstone-core-home-web/assets/workspace.html'), 'utf8');
    assert.ok(home.includes('class="pulse-vitals-notices-link"'));
    assert.ok(css.includes('pulse-vitals-notices-link'));
    assert.ok(fs.readFileSync(path.join(assets, 'static/websocket.js'), 'utf8').includes("addListenerRecord('notification'"));
  });

  await test('a changed event refetches, an older revision loses, and reconnect does not record a view', async () => {
    let constructed = 0;
    global.Notification = function Notification() { constructed += 1; };
    let revision = 5;
    let listTitle = 'current title';
    let detailTitle = 'current title';
    let detailRevision = 4;
    const events = {
      listen(tract, cb) { events.changed = cb; assert.strictEqual(tract, 'notifications'); },
      onConnectionState(cb) { events.connection = cb; cb({ connected: true }); },
    };
    const fetch = router({
      'GET /api/notifications': () => http(200, collection([item({ title: listTitle })], { revision, unread_total: 2 })),
      ['GET /api/notifications/' + A]: () => http(200, { protocol_version: 1, item: item({ title: detailTitle, revision: detailRevision }), unread_total: 2 }),
      ['POST /api/notifications/' + A + '/view']: () => http(200, { protocol_version: 1, item: item({ title: detailTitle, revision: detailRevision, read: false }), unread_total: 2 }),
    });
    const page = await boot({ fetch, events, path: '/app/notifications/' + A });
    const afterFirst = fetch.calls.filter((call) => call.url.endsWith('/view')).length;
    listTitle = 'stale title';
    detailTitle = 'stale title';
    detailRevision = 3;
    revision = 4;
    await events.changed({ tract: 'notifications', event: 'changed', generation: 'g1', revision: 4 });
    assert.strictEqual(page.doc.querySelector('.notices-title').textContent, 'current title');
    listTitle = 'newer title';
    detailTitle = 'newer title';
    detailRevision = 6;
    revision = 9;
    await events.changed({ tract: 'notifications', event: 'changed', generation: 'g1', revision: 9 });
    assert.strictEqual(page.doc.querySelector('.notices-title').textContent, 'newer title');
    const beforeCancel = fetch.calls.length;
    await events.changed({ tract: 'notifications', event: 'cancel', op: 'cancel' });
    assert.strictEqual(fetch.calls.length, beforeCancel);
    assert.strictEqual(constructed, 0);
    const viewsBefore = fetch.calls.filter((call) => call.url.endsWith('/view')).length;
    events.connection({ connected: false });
    events.connection({ connected: true });
    await new Promise((resolve) => setTimeout(resolve, 20));
    assert.ok(fetch.calls.length > beforeCancel);
    assert.strictEqual(fetch.calls.filter((call) => call.url.endsWith('/view')).length, viewsBefore);
    assert.strictEqual(afterFirst, viewsBefore);
    delete global.Notification;
  });

  await test('the host selects only the latest visible intent', async () => {
    let release = [];
    const fetch = router({
      'GET /api/notifications': () => http(200, collection([item(), item({ id: B, title: 'bee' })])),
      ['POST /api/notifications/' + A + '/view']: () => new Promise((resolve) => { release.push(() => resolve(http(200, { protocol_version: 1, item: item({ read: false }), unread_total: 1 }))); }),
      ['POST /api/notifications/' + B + '/view']: () => new Promise((resolve) => { release.push(() => resolve(http(200, { protocol_version: 1, item: item({ id: B, read: false }), unread_total: 1 }))); }),
    });
    const page = await boot({ fetch });
    page.doc.documentElement.setAttribute('data-dashboard-covered', '');
    await page.ctl.setHost({ v: 1, visible: true, id: A, intent: OP });
    assert.strictEqual(page.page.__solstoneNoticeSelection, null);
    assert.ok(!fetch.calls.some((call) => call.url.endsWith('/view')));
    page.doc.documentElement.removeAttribute('data-dashboard-covered');
    const first = page.ctl.setHost({ v: 1, visible: true, id: A, intent: OP });
    const second = page.ctl.setHost({ v: 1, visible: true, id: B, intent: C });
    assert.strictEqual(page.doc.querySelector('.notices-message').getAttribute('data-id'), B);
    assert.strictEqual(page.page.__solstoneNoticeSelection.id, B);
    assert.strictEqual(page.page.__solstoneNoticeSelection.intent, C);
    assert.strictEqual(page.page.__solstoneNoticeSelection.v, 1);
    assert.strictEqual(release.length, 2);
    assert.strictEqual(fetch.calls.filter((call) => call.url.endsWith('/' + A + '/view')).length, 1);
    assert.strictEqual(fetch.calls.filter((call) => call.url.endsWith('/' + B + '/view')).length, 1);
    const settled = await Promise.race([
      page.ctl.ready.then(() => 'ready'),
      new Promise((resolve) => setTimeout(() => resolve('timeout'), 50)),
    ]);
    assert.strictEqual(settled, 'ready');
    release.forEach((fn) => fn());
    await first;
    await second;
    assert.strictEqual(page.page.__solstoneNoticeSelection.id, B);
    assert.strictEqual(page.page.__solstoneNoticeSelection.intent, C);
    assert.strictEqual(page.page.__solstoneNoticeSelection.v, 1);
    assert.strictEqual(fetch.calls.filter((call) => call.url.endsWith('/' + B + '/view')).length, 1);
  });

  await test('delete removes that notice and leaves the other session open', async () => {
    const fetch = router({
      'GET /api/notifications': () => http(200, collection([item(), item({ id: B, title: 'bee', body: 'stay' })])),
      ['GET /api/notifications/' + A]: () => http(200, { protocol_version: 1, item: item(), unread_total: 2 }),
      ['GET /api/notifications/' + B]: () => http(200, { protocol_version: 1, item: item({ id: B, title: 'bee', body: 'stay' }), unread_total: 2 }),
      ['POST /api/notifications/' + A + '/view']: () => http(200, { protocol_version: 1, item: item(), unread_total: 2 }),
      ['POST /api/notifications/' + B + '/view']: () => http(200, { protocol_version: 1, item: item({ id: B, title: 'bee', body: 'stay' }), unread_total: 2 }),
      ['POST /api/notifications/' + A + '/read']: (call) => http(200, { protocol_version: 1, item: item({ read: true }), unread_total: 1 }),
      ['DELETE /api/notifications/' + A]: (call) => {
        assert.strictEqual(call.body.generation, 'g1');
        assert.strictEqual(call.body.revision, 4);
        assert.strictEqual(call.body.attention_revision, 7);
        assert.strictEqual(call.body.operation_id.length, 32);
        assert.ok(!('read' in call.body));
        return http(200, { protocol_version: 1 });
      },
    });
    const left = await boot({ fetch, path: '/app/notifications/' + A });
    const right = await boot({ fetch, path: '/app/notifications/' + B });
    assert.ok(left.doc.querySelector('.notices-remove-note').textContent.includes('journal.window.notifications.remove.note'));
    assert.strictEqual(left.doc.querySelector('[data-action="undo"]'), null);
    fire(left.doc.querySelector('[data-action="remove-ask"]'), 'click');
    fire(left.doc.querySelector('[data-action="remove"]'), 'click');
    await new Promise((resolve) => setTimeout(resolve, 20));
    assert.ok(!rows(left.doc).some((row) => row.getAttribute('data-id') === A));
    assert.strictEqual(right.ctl.openId(), B);
    assert.strictEqual(right.doc.querySelector('.notices-message .notices-body').textContent, 'stay');
    const registry = fs.readFileSync(path.join(assets, '../src/registry.rs'), 'utf8');
    assert.ok(registry.includes('"notifications"'));
    assert.ok(registry.includes('"bell"'));
    assert.ok(registry.includes('FocusGroup::Runs'));
    assert.ok(registry.includes('if cfg!(all(feature = "journal-pds", not(target_os = "ios")))'));
    const gate = fs.readFileSync(path.join(assets, '../src/session_gate.rs'), 'utf8');
    assert.ok(gate.includes('is_exempt("/app/notifications/")'));
  });

  await test('a held view still lays out the open notice and reports ready', async () => {
    let releaseA;
    let readyState = null;
    const fetch = router({
      'GET /api/notifications': () => http(200, collection([item(), item({ id: B, title: 'bee', body: 'bee body' })])),
      ['GET /api/notifications/' + A]: () => http(200, { protocol_version: 1, item: item(), unread_total: 2 }),
      ['POST /api/notifications/' + A + '/view']: () => new Promise((resolve) => {
        releaseA = () => resolve(http(200, {
          protocol_version: 1,
          item: item({ read: true, viewed_at: '2026-03-02T19:00:00Z' }),
          unread_total: 1,
        }));
      }),
      ['POST /api/notifications/' + B + '/view']: () => http(200, {
        protocol_version: 1,
        item: item({ id: B, title: 'bee', body: 'bee body', read: false }),
        unread_total: 2,
      }),
      ['GET /api/notifications/' + B]: () => http(200, {
        protocol_version: 1,
        item: item({ id: B, title: 'bee', body: 'bee body' }),
        unread_total: 2,
      }),
    });
    const hostPage = {
      addEventListener() {},
      __solstoneNoticeHost: { v: 1, visible: true, id: A, intent: OP },
    };
    const pending = boot({
      fetch,
      path: '/app/notifications/' + A,
      page: hostPage,
      ctx: { ready(state) { readyState = state; } },
    });
    const which = await Promise.race([
      pending.then(() => 'ready'),
      new Promise((resolve) => setTimeout(() => resolve('held'), 300)),
    ]);
    assert.strictEqual(which, 'ready');
    const page = await pending;
    assert.ok(readyState === 'content' || readyState === 'empty' || readyState === 'error');
    assert.strictEqual(page.doc.querySelector('.notices-message').getAttribute('data-id'), A);
    assert.strictEqual(page.page.__solstoneNoticeSelection.id, A);
    assert.strictEqual(page.page.__solstoneNoticeSelection.intent, OP);
    assert.strictEqual(page.page.__solstoneNoticeSelection.v, 1);
    assert.strictEqual(fetch.calls.filter((call) => call.url.endsWith('/view')).length, 1);
    assert.strictEqual(page.doc.querySelector('[data-viewed-at]'), null);
    releaseA();
    await new Promise((resolve) => setTimeout(resolve, 30));
    assert.strictEqual(page.page.__solstoneNoticeSelection.id, A);
    assert.strictEqual(page.doc.querySelector('[data-viewed-at]').getAttribute('data-viewed-at'), '2026-03-02T19:00:00Z');
  });

  await test('a delayed address view cannot replace a newer notice or a left page', async () => {
    const heldA = [];
    const fetch = router({
      'GET /api/notifications': () => http(200, collection([item(), item({ id: B, title: 'bee', body: 'bee body' })])),
      ['GET /api/notifications/' + A]: () => http(200, { protocol_version: 1, item: item(), unread_total: 2 }),
      ['GET /api/notifications/' + B]: () => http(200, { protocol_version: 1, item: item({ id: B, title: 'bee', body: 'bee body' }), unread_total: 2 }),
      ['POST /api/notifications/' + A + '/view']: () => new Promise((resolve) => {
        heldA.push(() => resolve(http(200, {
          protocol_version: 1,
          item: item({ read: true, viewed_at: '2026-03-02T19:00:00Z' }),
          unread_total: 0,
        })));
      }),
      ['POST /api/notifications/' + B + '/view']: () => http(200, {
        protocol_version: 1,
        item: item({ id: B, title: 'bee', body: 'bee body', read: false }),
        unread_total: 2,
      }),
    });
    const page = await boot({ fetch, path: '/app/notifications/' + A });
    assert.strictEqual(page.ctl.openId(), A);
    assert.strictEqual(page.doc.querySelector('.notices-message').getAttribute('data-id'), A);
    fire(rows(page.doc).find((row) => row.getAttribute('data-id') === B), 'click');
    await new Promise((resolve) => setTimeout(resolve, 30));
    assert.strictEqual(page.ctl.openId(), B);
    assert.strictEqual(page.doc.querySelector('.notices-message .notices-body').textContent, 'bee body');
    assert.strictEqual(fetch.calls.filter((call) => call.url.endsWith('/' + B + '/view')).length, 1);
    heldA[0]();
    await new Promise((resolve) => setTimeout(resolve, 30));
    assert.strictEqual(page.ctl.openId(), B);
    assert.strictEqual(page.doc.querySelector('.notices-message').getAttribute('data-id'), B);
    assert.ok(page.doc.querySelector('.notices-message .notices-read').textContent.includes('unread'));
    const readRow = rows(page.doc).find((row) => row.getAttribute('data-id') === A);
    assert.ok(readRow.querySelector('.notices-read').textContent.includes('journal.window.notifications.read'));
    assert.strictEqual(fetch.calls.filter((call) => call.url.endsWith('/' + B + '/view')).length, 1);

    const stored = memory();
    stored.store.setItem(SolNotice.INTENT_KEY, JSON.stringify({
      id: A,
      intent: OP,
      target: '/app/home/week/20260302',
      operation_id: OP,
      generation: 'g1',
      revision: 4,
      attention_revision: 7,
    }));
    const hostPage = {
      addEventListener() {},
      __solstoneNoticeHost: { v: 1, visible: true, id: A, intent: OP },
    };
    const again = await boot({
      fetch,
      path: '/app/notifications/' + A,
      storage: stored,
      page: hostPage,
    });
    assert.strictEqual(again.page.__solstoneNoticeSelection.id, A);
    again.root.clientWidth = 400;
    again.ctl.paint();
    fire(again.doc.querySelector('[data-action="back"]'), 'click');
    assert.strictEqual(again.ctl.openId(), null);
    assert.strictEqual(again.page.__solstoneNoticeSelection, null);
    assert.strictEqual(again.doc.querySelector('.notices-message'), null);
    const parked = JSON.parse(again.bag.store.getItem(SolNotice.INTENT_KEY));
    assert.strictEqual(parked.target, '/app/home/week/20260302');
    heldA[1]();
    await new Promise((resolve) => setTimeout(resolve, 30));
    assert.strictEqual(again.ctl.openId(), null);
    assert.strictEqual(again.doc.querySelector('.notices-message'), null);
    assert.strictEqual(JSON.parse(again.bag.store.getItem(SolNotice.INTENT_KEY)).target, '/app/home/week/20260302');
    const leftRow = rows(again.doc).find((row) => row.getAttribute('data-id') === A);
    assert.ok(leftRow.querySelector('.notices-read').textContent.includes('journal.window.notifications.read'));
    fire(rows(again.doc).find((row) => row.getAttribute('data-id') === A), 'click');
    await new Promise((resolve) => setTimeout(resolve, 30));
    assert.strictEqual(again.ctl.openId(), A);
    assert.strictEqual(again.doc.querySelector('.notices-message').getAttribute('data-id'), A);
  });

  await test('a newer host choice during the first list load replaces the address', async () => {
    let releaseList;
    const fetch = router({
      'GET /api/notifications': () => new Promise((resolve) => {
        releaseList = () => resolve(http(200, collection([
          item(),
          item({ id: B, title: 'bee', body: 'bee body' }),
        ])));
      }),
      ['GET /api/notifications/' + A]: () => http(200, { protocol_version: 1, item: item({ read: true }), unread_total: 1 }),
      ['GET /api/notifications/' + B]: () => http(200, {
        protocol_version: 1,
        item: item({ id: B, title: 'bee', body: 'bee body' }),
        unread_total: 2,
      }),
      ['POST /api/notifications/' + A + '/view']: () => http(200, { protocol_version: 1, item: item({ read: true }), unread_total: 1 }),
      ['POST /api/notifications/' + B + '/view']: () => http(200, {
        protocol_version: 1,
        item: item({ id: B, title: 'bee', body: 'bee body', read: false }),
        unread_total: 2,
      }),
    });
    const hostPage = { addEventListener() {} };
    const page = await boot({ fetch, path: '/app/notifications/' + A, page: hostPage, ready: false });
    const chosen = page.ctl.setHost({ v: 1, visible: true, id: B, intent: C });
    releaseList();
    await chosen;
    await page.ctl.ready;
    assert.strictEqual(page.ctl.openId(), B);
    assert.strictEqual(page.doc.querySelector('.notices-message').getAttribute('data-id'), B);
    assert.strictEqual(page.doc.querySelector('.notices-message .notices-body').textContent, 'bee body');
    assert.strictEqual(page.page.__solstoneNoticeSelection.id, B);
    assert.strictEqual(page.page.__solstoneNoticeSelection.intent, C);
    assert.strictEqual(fetch.calls.filter((call) => call.url.endsWith('/' + A + '/view')).length, 0);
    assert.strictEqual(fetch.calls.filter((call) => call.url.endsWith('/' + B + '/view')).length, 1);
  });

  await test('a slow unread view does not mark the other session read', async () => {
    let releaseA;
    const fetch = router({
      'GET /api/notifications': () => http(200, collection([
        item({ body: 'message for A' }),
        item({ id: B, title: 'bee', body: 'message for B' }),
      ])),
      ['GET /api/notifications/' + A]: () => http(200, { protocol_version: 1, item: item({ body: 'message for A' }), unread_total: 2 }),
      ['GET /api/notifications/' + B]: () => http(200, { protocol_version: 1, item: item({ id: B, title: 'bee', body: 'message for B' }), unread_total: 2 }),
      ['POST /api/notifications/' + A + '/view']: () => new Promise((resolve) => {
        releaseA = () => resolve(http(200, {
          protocol_version: 1,
          item: item({ body: 'message for A', read: false, viewed_at: '2026-03-02T19:00:00Z' }),
          unread_total: 2,
        }));
      }),
      ['POST /api/notifications/' + B + '/view']: () => http(200, {
        protocol_version: 1,
        item: item({ id: B, title: 'bee', body: 'message for B', read: false }),
        unread_total: 2,
      }),
    });
    const left = boot({ fetch, path: '/app/notifications/' + A });
    const opened = await Promise.race([
      left.then(() => 'ready'),
      new Promise((resolve) => setTimeout(() => resolve('held'), 300)),
    ]);
    assert.strictEqual(opened, 'ready');
    const right = await boot({ fetch, path: '/app/notifications/' + B });
    assert.strictEqual(right.ctl.openId(), B);
    assert.ok(right.doc.querySelector('.notices-message .notices-read').textContent.includes('unread'));
    releaseA();
    await new Promise((resolve) => setTimeout(resolve, 30));
    assert.strictEqual(right.ctl.openId(), B);
    assert.strictEqual(right.doc.querySelector('.notices-message').getAttribute('data-id'), B);
    assert.ok(right.doc.querySelector('.notices-message .notices-read').textContent.includes('unread'));
    assert.strictEqual(fetch.calls.filter((call) => call.url.endsWith('/' + B + '/view')).length, 1);
    await left;
  });

  await test('the shell registry mounts the notices workspace and dispose clears the selection', async () => {
    const workspace = fs.readFileSync(path.join(assets, 'notifications/workspace.html'), 'utf8');
    assert.ok(workspace.includes('<!-- view-contract -->'));
    const fetch = router({
      'GET /api/notifications': () => http(200, collection([item()])),
      ['GET /api/notifications/' + A]: () => http(200, { protocol_version: 1, item: item(), unread_total: 1 }),
      ['POST /api/notifications/' + A + '/view']: () => http(200, { protocol_version: 1, item: item({ read: false }), unread_total: 1 }),
    });
    const doc = createDocument();
    const root = doc.createElement('main');
    root.id = 'notices-root';
    root.clientWidth = 800;
    doc.body.appendChild(root);
    doc.title = '';
    const prior = {
      window: global.window,
      document: global.document,
      location: global.location,
      history: global.history,
      SolStore: global.SolStore,
      SolViews: global.SolViews,
      host: global.__solstoneNoticeHost,
      selection: global.__solstoneNoticeSelection,
    };
    try {
      global.window = global;
      global.document = doc;
      global.location = { pathname: '/app/notifications/' + A, search: '', hash: '' };
      global.history = { state: null, pushState() {}, replaceState() {} };
      global.__solstoneNoticeHost = { v: 1, visible: true, id: A, intent: OP };
      global.SolStore = {
        createAbort() { return new AbortController(); },
        scope() { return { read() {}, fetch, inflightCount() { return 0; } }; },
      };
      vm.runInThisContext(fs.readFileSync(path.join(assets, 'static/views.js'), 'utf8'), { filename: 'views.js' });
      const noticePath = require.resolve(path.join(assets, 'notifications/notifications.js'));
      delete require.cache[noticePath];
      require(noticePath);
      assert.strictEqual(global.SolViews.registered('notifications'), true);
      const instance = await global.SolViews.mount('notifications');
      const ready = await global.SolViews.whenReady(instance, 500);
      assert.strictEqual(ready, 'content');
      assert.strictEqual(global.SolViews.current().name, 'notifications');
      assert.strictEqual(doc.querySelector('.notices-message').getAttribute('data-id'), A);
      assert.strictEqual(global.__solstoneNoticeSelection.id, A);
      assert.strictEqual(global.__solstoneNoticeSelection.intent, OP);
      global.SolViews.dispose();
      assert.strictEqual(global.__solstoneNoticeSelection, null);
      assert.strictEqual(global.SolViews.current(), null);
    } finally {
      if (prior.window === undefined) delete global.window;
      else global.window = prior.window;
      if (prior.document === undefined) delete global.document;
      else global.document = prior.document;
      if (prior.location === undefined) delete global.location;
      else global.location = prior.location;
      if (prior.history === undefined) delete global.history;
      else global.history = prior.history;
      if (prior.SolStore === undefined) delete global.SolStore;
      else global.SolStore = prior.SolStore;
      if (prior.SolViews === undefined) delete global.SolViews;
      else global.SolViews = prior.SolViews;
      if (prior.host === undefined) delete global.__solstoneNoticeHost;
      else global.__solstoneNoticeHost = prior.host;
      if (prior.selection === undefined) delete global.__solstoneNoticeSelection;
      else global.__solstoneNoticeSelection = prior.selection;
    }
  });

  await test('a cover during the detail read posts no view, and uncovering does not either', async () => {
    let releaseDetail;
    const fetch = router({
      'GET /api/notifications': () => http(200, collection([item()])),
      ['GET /api/notifications/' + A]: () => new Promise((resolve) => {
        releaseDetail = () => resolve(http(200, { protocol_version: 1, item: item(), unread_total: 1 }));
      }),
      ['POST /api/notifications/' + A + '/view']: () => http(200, { protocol_version: 1, item: item({ read: true }), unread_total: 0 }),
    });
    const hostPage = { addEventListener() {} };
    const page = await boot({ fetch, path: '/app/notifications/' + A, page: hostPage, ready: false });
    await new Promise((resolve) => setTimeout(resolve, 20));
    page.doc.hidden = true;
    hostPage.__solstoneNoticeHost = { v: 1, visible: false, id: A, intent: OP };
    page.doc.documentElement.setAttribute('data-dashboard-covered', '');
    releaseDetail();
    await page.ctl.ready;
    assert.strictEqual(page.doc.querySelector('.notices-message').getAttribute('data-id'), A);
    assert.strictEqual(fetch.calls.filter((call) => call.url.endsWith('/view')).length, 0);
    page.doc.hidden = false;
    hostPage.__solstoneNoticeHost = { v: 1, visible: true, id: A, intent: OP };
    page.doc.documentElement.removeAttribute('data-dashboard-covered');
    await new Promise((resolve) => setTimeout(resolve, 30));
    assert.strictEqual(fetch.calls.filter((call) => call.url.endsWith('/view')).length, 0);
  });

  await test('the open message is focused again after the shell moves focus', async () => {
    let readyState = null;
    const hostPage = { addEventListener() {} };
    const fetch = router({
      'GET /api/notifications': () => http(200, collection([item()])),
      ['GET /api/notifications/' + A]: () => http(200, { protocol_version: 1, item: item(), unread_total: 1 }),
      ['POST /api/notifications/' + A + '/view']: () => http(200, { protocol_version: 1, item: item({ read: false }), unread_total: 1 }),
    });
    const page = await boot({
      fetch,
      path: '/app/notifications/' + A,
      page: hostPage,
      ctx: {
        ready(state) {
          readyState = state;
          queueMicrotask(() => { hostPage.document.activeElement = hostPage.document.body; });
        },
      },
    });
    assert.strictEqual(readyState, 'content');
    assert.strictEqual(page.doc.activeElement, page.doc.querySelector('.notices-message'));
  });

  await test('disposing the view drops a late view response', async () => {
    let releaseA;
    const fetch = router({
      'GET /api/notifications': () => http(200, collection([item()])),
      ['GET /api/notifications/' + A]: () => http(200, { protocol_version: 1, item: item(), unread_total: 1 }),
      ['POST /api/notifications/' + A + '/view']: () => new Promise((resolve) => {
        releaseA = () => resolve(http(200, {
          protocol_version: 1,
          item: item({ read: true, viewed_at: '2026-03-02T19:00:00Z' }),
          unread_total: 0,
        }));
      }),
    });
    const doc = createDocument();
    const root = doc.createElement('main');
    root.id = 'notices-root';
    root.clientWidth = 800;
    doc.body.appendChild(root);
    doc.title = '';
    const prior = {
      window: global.window,
      document: global.document,
      location: global.location,
      history: global.history,
      SolStore: global.SolStore,
      SolViews: global.SolViews,
      host: global.__solstoneNoticeHost,
      selection: global.__solstoneNoticeSelection,
    };
    try {
      global.window = global;
      global.document = doc;
      global.location = { pathname: '/app/notifications/' + A, search: '', hash: '' };
      global.history = { state: null, pushState() {}, replaceState() {} };
      global.__solstoneNoticeHost = { v: 1, visible: true, id: A, intent: OP };
      global.SolStore = {
        createAbort() { return new AbortController(); },
        scope() { return { read() {}, fetch, inflightCount() { return 0; } }; },
      };
      vm.runInThisContext(fs.readFileSync(path.join(assets, 'static/views.js'), 'utf8'), { filename: 'views.js' });
      const noticePath = require.resolve(path.join(assets, 'notifications/notifications.js'));
      delete require.cache[noticePath];
      require(noticePath);
      const instance = await global.SolViews.mount('notifications');
      const ready = await global.SolViews.whenReady(instance, 500);
      assert.strictEqual(ready, 'content');
      assert.strictEqual(global.__solstoneNoticeSelection.id, A);
      global.SolViews.dispose();
      assert.strictEqual(global.__solstoneNoticeSelection, null);
      releaseA();
      await new Promise((resolve) => setTimeout(resolve, 30));
      assert.strictEqual(global.__solstoneNoticeSelection, null);
      assert.strictEqual(doc.querySelector('[data-viewed-at]'), null);
    } finally {
      if (prior.window === undefined) delete global.window;
      else global.window = prior.window;
      if (prior.document === undefined) delete global.document;
      else global.document = prior.document;
      if (prior.location === undefined) delete global.location;
      else global.location = prior.location;
      if (prior.history === undefined) delete global.history;
      else global.history = prior.history;
      if (prior.SolStore === undefined) delete global.SolStore;
      else global.SolStore = prior.SolStore;
      if (prior.SolViews === undefined) delete global.SolViews;
      else global.SolViews = prior.SolViews;
      if (prior.host === undefined) delete global.__solstoneNoticeHost;
      else global.__solstoneNoticeHost = prior.host;
      if (prior.selection === undefined) delete global.__solstoneNoticeSelection;
      else global.__solstoneNoticeSelection = prior.selection;
    }
  });

  await test('loading the notice script twice keeps one destination view', async () => {
    const doc = createDocument();
    doc.body.innerHTML = '<div class="week-dashboard" data-week-day="20260302"></div>';
    const store = memory().store;
    store.setItem(SolNotice.INTENT_KEY, JSON.stringify({
      id: A,
      intent: OP,
      target: '/app/home/week/20260302',
      operation_id: OP,
      generation: 'g1',
      revision: 4,
      attention_revision: 7,
    }));
    let posts = 0;
    const heard = [];
    const prior = {
      window: global.window,
      document: global.document,
      location: global.location,
      fetch: global.fetch,
      sessionStorage: global.sessionStorage,
      addEventListener: global.addEventListener,
      MutationObserver: global.MutationObserver,
      boot: global.__solstoneNoticeBoot,
      SolNotice: global.SolNotice,
    };
    try {
      global.window = global;
      global.document = doc;
      global.location = { pathname: '/app/home/week/20260302/', hash: '' };
      global.sessionStorage = store;
      global.fetch = async () => {
        posts += 1;
        return { status: 200, ok: true, json: async () => ({ protocol_version: 1, item: item({ read: false }) }) };
      };
      global.addEventListener = (type) => { heard.push(type); };
      global.MutationObserver = class { observe() {} disconnect() {} };
      delete global.__solstoneNoticeBoot;
      const source = fs.readFileSync(path.join(assets, 'static/notice_context.js'), 'utf8');
      vm.runInThisContext(source, { filename: 'notice_context.js' });
      vm.runInThisContext(source, { filename: 'notice_context.js' });
      await new Promise((resolve) => setTimeout(resolve, 30));
      assert.strictEqual(posts, 1);
      assert.deepStrictEqual(heard, ['hashchange', 'solstone:notice-host']);
    } finally {
      if (prior.window === undefined) delete global.window;
      else global.window = prior.window;
      if (prior.document === undefined) delete global.document;
      else global.document = prior.document;
      if (prior.location === undefined) delete global.location;
      else global.location = prior.location;
      if (prior.fetch === undefined) delete global.fetch;
      else global.fetch = prior.fetch;
      if (prior.sessionStorage === undefined) delete global.sessionStorage;
      else global.sessionStorage = prior.sessionStorage;
      if (prior.addEventListener === undefined) delete global.addEventListener;
      else global.addEventListener = prior.addEventListener;
      if (prior.MutationObserver === undefined) delete global.MutationObserver;
      else global.MutationObserver = prior.MutationObserver;
      if (prior.boot === undefined) delete global.__solstoneNoticeBoot;
      else global.__solstoneNoticeBoot = prior.boot;
      global.SolNotice = prior.SolNotice;
    }
  });

  await test('the same address and host intent keeps one held view, and a repeat does not undo unread', async () => {
    let releaseView;
    const readItem = item({ read: true });
    const fetch = router({
      'GET /api/notifications': () => http(200, collection([readItem], { unread_total: 0 })),
      ['GET /api/notifications/' + A]: () => http(200, { protocol_version: 1, item: readItem, unread_total: 0 }),
      ['POST /api/notifications/' + A + '/view']: () => new Promise((resolve) => {
        releaseView = () => resolve(http(200, {
          protocol_version: 1,
          item: item({ read: true, viewed_at: '2026-03-02T19:00:00Z' }),
          unread_total: 0,
        }));
      }),
      ['POST /api/notifications/' + A + '/read']: (call) => {
        assert.strictEqual(call.body.read, false);
        return http(200, {
          protocol_version: 1,
          item: item({ read: false }),
          unread_total: 1,
        });
      },
    });
    const host = { v: 1, visible: true, id: A, intent: OP };
    const page = await boot({
      fetch,
      path: '/app/notifications/' + A,
      page: { addEventListener() {}, __solstoneNoticeHost: host },
    });
    const views = () => fetch.calls.filter((call) => call.url.endsWith('/view')).length;
    assert.strictEqual(views(), 1);
    assert.strictEqual(fetch.calls.filter((call) => call.method === 'GET' && call.url.endsWith('/' + A)).length, 1);
    assert.deepStrictEqual(page.page.__solstoneNoticeSelection, { v: 1, intent: OP, id: A });
    await page.ctl.setHost(host);
    assert.strictEqual(views(), 1);
    assert.deepStrictEqual(page.page.__solstoneNoticeSelection, { v: 1, intent: OP, id: A });
    fire(page.doc.querySelector('[data-action="read"]'), 'click');
    await new Promise((resolve) => setTimeout(resolve, 20));
    assert.strictEqual(page.doc.querySelector('.notices-message .notices-read').textContent, 'journal.window.notifications.unread');
    releaseView();
    await new Promise((resolve) => setTimeout(resolve, 30));
    assert.strictEqual(page.doc.querySelector('.notices-message .notices-read').textContent, 'journal.window.notifications.unread');
    assert.strictEqual(views(), 1);
    await page.ctl.setHost({ v: 1, visible: true, id: A, intent: OP });
    await new Promise((resolve) => setTimeout(resolve, 30));
    assert.strictEqual(views(), 1);
    assert.strictEqual(page.doc.querySelector('.notices-message .notices-read').textContent, 'journal.window.notifications.unread');
    assert.deepStrictEqual(page.page.__solstoneNoticeSelection, { v: 1, intent: OP, id: A });
  });

  await test('css-hidden and detached messages post no view and keep the intent', async () => {
    const intent = {
      id: A,
      intent: OP,
      target: '/app/home/week/20260302',
      operation_id: OP,
      generation: 'g1',
      revision: 4,
      attention_revision: 7,
    };
    let layoutMode = null;
    const priorRects = Element.prototype.getClientRects;
    const priorConnected = Object.getOwnPropertyDescriptor(Element.prototype, 'isConnected');
    const priorStyle = global.getComputedStyle;
    Element.prototype.getClientRects = function getClientRects() {
      if ((layoutMode === 'rects' || layoutMode === 'detached') && this.classList.contains('notices-message')) return [];
      return [{ width: 12, height: 12 }];
    };
    Object.defineProperty(Element.prototype, 'isConnected', {
      configurable: true,
      get() {
        if (layoutMode === 'detached' && this.classList && this.classList.contains('notices-message')) return false;
        return true;
      },
    });
    global.getComputedStyle = (el) => {
      if (layoutMode === 'css' && el && el.classList && el.classList.contains('notices-message')) {
        return { display: 'none', visibility: 'visible' };
      }
      if (layoutMode === 'visibility' && el && el.classList && el.classList.contains('notices-detail')) {
        return { display: 'block', visibility: 'hidden' };
      }
      return { display: 'block', visibility: 'visible' };
    };
    async function hiddenBoot(mode) {
      const stored = memory();
      stored.store.setItem(SolNotice.INTENT_KEY, JSON.stringify(intent));
      const fetch = router({
        'GET /api/notifications': () => http(200, collection([item()])),
        ['GET /api/notifications/' + A]: () => http(200, { protocol_version: 1, item: item(), unread_total: 1 }),
        ['POST /api/notifications/' + A + '/view']: () => http(200, { protocol_version: 1, item: item({ read: true }), unread_total: 0 }),
      });
      layoutMode = mode;
      const page = await boot({
        fetch,
        path: '/app/notifications/' + A,
        storage: stored,
        page: { addEventListener() {}, __solstoneNoticeHost: { v: 1, visible: true, id: A, intent: OP } },
      });
      assert.strictEqual(page.doc.querySelector('.notices-message').getAttribute('data-id'), A, mode);
      assert.strictEqual(page.page.__solstoneNoticeSelection, null, mode);
      assert.strictEqual(fetch.calls.filter((call) => call.url.endsWith('/view')).length, 0, mode);
      assert.strictEqual(JSON.parse(stored.store.getItem(SolNotice.INTENT_KEY)).intent, OP, mode);
      await page.ctl.setHost({ v: 1, visible: true, id: A, intent: OP });
      assert.strictEqual(fetch.calls.filter((call) => call.url.endsWith('/view')).length, 0, mode);
      assert.strictEqual(page.page.__solstoneNoticeSelection, null, mode);
      assert.strictEqual(JSON.parse(stored.store.getItem(SolNotice.INTENT_KEY)).intent, OP, mode);
    }
    try {
      await hiddenBoot('css');
      await hiddenBoot('visibility');
      await hiddenBoot('rects');
      await hiddenBoot('detached');
      layoutMode = null;
      const fetch = router({
        'GET /api/notifications': () => http(200, collection([item()])),
        ['GET /api/notifications/' + A]: () => http(200, { protocol_version: 1, item: item(), unread_total: 1 }),
        ['POST /api/notifications/' + A + '/view']: () => http(200, { protocol_version: 1, item: item({ read: true }), unread_total: 0 }),
      });
      const shown = await boot({
        fetch,
        path: '/app/notifications/' + A,
        page: { addEventListener() {}, __solstoneNoticeHost: { v: 1, visible: true, id: A, intent: OP } },
      });
      assert.strictEqual(fetch.calls.filter((call) => call.url.endsWith('/view')).length, 1);
      assert.deepStrictEqual(shown.page.__solstoneNoticeSelection, { v: 1, intent: OP, id: A });
    } finally {
      if (priorRects) Element.prototype.getClientRects = priorRects;
      else delete Element.prototype.getClientRects;
      if (priorConnected) Object.defineProperty(Element.prototype, 'isConnected', priorConnected);
      else delete Element.prototype.isConnected;
      if (priorStyle === undefined) delete global.getComputedStyle;
      else global.getComputedStyle = priorStyle;
    }
  });

  await test('a weekly detail hides internal state, the raw view time, and the problem note', async () => {
    const weekly = item({
      kind: 'weekly',
      title: 'a later notice',
      body: 'Opened after the first week.',
      state: 'event',
      read: true,
      viewed_at: '2026-12-13T21:53:56Z',
      target: '/app/home/week/20261213',
    });
    const problem = item({
      id: B,
      kind: 'disk_low',
      title: 'space is low',
      body: 'free some up',
      state: 'active',
      target: '/app/health/',
    });
    const fetch = router({
      'GET /api/notifications': () => http(200, collection([weekly, problem])),
      ['GET /api/notifications/' + A]: () => http(200, { protocol_version: 1, item: weekly, unread_total: 1 }),
      ['GET /api/notifications/' + B]: () => http(200, { protocol_version: 1, item: problem, unread_total: 1 }),
      'GET /app/home/api/week/20261213': () => http(200, weekBody('20261213')),
      ['POST /api/notifications/' + A + '/view']: () => http(200, { protocol_version: 1, item: weekly, unread_total: 1 }),
      ['POST /api/notifications/' + B + '/view']: () => http(200, { protocol_version: 1, item: problem, unread_total: 1 }),
    });
    const page = await boot({ fetch, page: weekPage(), width: 800 });
    fire(rows(page.doc)[0], 'click');
    await new Promise((resolve) => setTimeout(resolve, 0));
    const message = page.doc.querySelector('.notices-message');
    assert.strictEqual(message.querySelector('.notices-kind').textContent, 'journal.window.health.status.weekly.reflection');
    assert.strictEqual(message.querySelector('.notices-state'), null);
    assert.strictEqual(message.querySelector('.notices-viewed'), null);
    assert.ok(!message.textContent.includes('2026-12-13T21:53:56Z'));
    assert.strictEqual(message.querySelector('.notices-remove-note'), null);
    assert.strictEqual(message.querySelector('.notices-time').getAttribute('data-created-at'), weekly.created_at);
    assert.ok(message.querySelector('.notices-time').textContent.length > 0);
    assert.strictEqual(page.doc.querySelector('[data-action="back"]'), null);
    assert.ok(message.querySelector('[data-action="remove-ask"]'));
    assert.strictEqual(page.doc.querySelector('.week-dashboard').getAttribute('data-week-day'), '20261213');
    const row = rows(page.doc).find((node) => node.getAttribute('data-id') === B);
    assert.strictEqual(row.querySelector('.notices-kind'), null);
    assert.ok(!row.textContent.includes('disk_low'));
    fire(row, 'click');
    await new Promise((resolve) => setTimeout(resolve, 0));
    const problemMessage = page.doc.querySelector('.notices-message');
    assert.ok(problemMessage.querySelector('.notices-remove-note').textContent.includes('journal.window.notifications.remove.note'));
    assert.strictEqual(problemMessage.querySelector('.notices-kind'), null);
    assert.strictEqual(problemMessage.querySelector('.notices-state'), null);
  });

  await test('a frozen auth contract is standalone, and a host capability or capableHost waits for visibility', async () => {
    const contract = authContract();
    assert.strictEqual(contract.version, 2);
    assert.strictEqual(contract.capability, 'solstoneJournalHost');
    const doc = createDocument();
    const standalone = noticePage();
    const byCapability = noticePage({ solstoneJournalHost: {} });
    const byCapable = noticePage({ solstoneOutside: { capableHost() { return true; } } });
    assert.strictEqual(standalone.solstoneJournalHost, undefined);
    assert.strictEqual(byCapable.solstoneJournalHost, undefined);
    assert.strictEqual(standalone.solstoneOutside.capableHost(), false);
    assert.strictEqual(byCapable.solstoneOutside.capableHost(), true);
    assert.strictEqual(SolNotice.viewAllowed(doc, null, standalone), true);
    assert.strictEqual(SolNotice.viewAllowed(doc, null, byCapability), false);
    assert.strictEqual(SolNotice.viewAllowed(doc, null, byCapable), false);
    assert.strictEqual(SolNotice.embeddedHost(standalone), false);
    assert.strictEqual(SolNotice.embeddedHost(byCapability), true);
    assert.strictEqual(SolNotice.embeddedHost(byCapable), true);
    const alone = router(historyRoutes());
    await boot({ fetch: alone, path: '/app/notifications/' + A, page: standalone });
    assert.strictEqual(viewPosts(alone), 1);

    async function waits(surface) {
      const fetch = router(historyRoutes());
      const page = await boot({ fetch, path: '/app/notifications/' + A, page: surface });
      assert.strictEqual(viewPosts(fetch), 0);
      await page.ctl.setHost({ v: 1, visible: true, intent: null });
      assert.strictEqual(viewPosts(fetch), 1);
      await page.ctl.setHost({ v: 1, visible: true, intent: null });
      assert.strictEqual(viewPosts(fetch), 1);
    }

    await waits(byCapability);
    await waits(byCapable);
  });

  await test('settings asks SolNotice whether the host is embedded', async () => {
    const workspace = fs.readFileSync(path.join(repo, 'core/crates/solstone-core-settings-web/assets/workspace.html'), 'utf8');
    const notice = fs.readFileSync(path.join(assets, 'static/notice_context.js'), 'utf8');
    const guard = workspace.indexOf("if (window.SolNotice && typeof window.SolNotice.bindNotices === 'function'");
    const call = workspace.indexOf('SolNotice.embeddedHost(window)');
    assert.ok(guard !== -1);
    assert.ok(call > guard);
    assert.ok(!workspace.includes('function noticeHostEmbedded'));
    assert.ok(!workspace.includes('contract.version === 2'));
    assert.ok(workspace.includes('setPortalLanguage'));
    assert.ok(notice.includes('contract.version === 2'));
    assert.ok(notice.includes('capableHost'));
    assert.strictEqual(typeof SolNotice.embeddedHost, 'function');
  });

  await test('an embedded open with no intent views once when visibility arrives, and mark read does not', async () => {
    const fetch = router(historyRoutes());
    const page = await boot({
      fetch,
      path: '/app/notifications/' + A,
      page: noticePage({ solstoneJournalHost: {} }),
    });
    assert.strictEqual(viewPosts(fetch), 0);
    fire(page.doc.querySelector('[data-action="read"]'), 'click');
    await new Promise((resolve) => setTimeout(resolve, 20));
    assert.strictEqual(fetch.calls.filter((call) => call.method === 'POST' && call.url.endsWith('/read')).length, 1);
    assert.strictEqual(viewPosts(fetch), 0);
    await page.ctl.setHost({ v: 1, visible: true, intent: null });
    assert.strictEqual(viewPosts(fetch), 1);
    await page.ctl.setHost({ v: 1, visible: true, intent: null });
    assert.strictEqual(viewPosts(fetch), 1);
  });

  await test('an embedded selection stays empty until the open notice is visible', async () => {
    const fetch = router(historyRoutes());
    const page = await boot({
      fetch,
      path: '/app/notifications/' + A,
      page: noticePage({ solstoneOutside: { capableHost() { return true; } } }),
    });
    assert.strictEqual(page.page.__solstoneNoticeSelection, null);
    assert.strictEqual(viewPosts(fetch), 0);
    await page.ctl.setHost({ v: 1, visible: false, id: A, intent: OP });
    assert.strictEqual(page.page.__solstoneNoticeSelection, null);
    assert.strictEqual(viewPosts(fetch), 0);
    await page.ctl.setHost({ v: 1, visible: true, id: A, intent: OP });
    assert.deepStrictEqual(page.page.__solstoneNoticeSelection, { v: 1, id: A, intent: OP });
    assert.strictEqual(viewPosts(fetch), 1);
  });

  function targetFixture(kind) {
    const doc = createDocument();
    if (kind === 'week') {
      doc.body.innerHTML = '<div class="week-dashboard" data-week-day="20260302"></div>';
      return { doc, target: '/app/home/week/20260302', pathname: '/app/home/week/20260302/', hash: '' };
    }
    if (kind === 'storage') {
      doc.body.innerHTML = '<section id="section-storage" class="active"></section>';
      return { doc, target: '/app/settings#storage', pathname: '/app/settings/', hash: '#storage' };
    }
    doc.body.innerHTML = '<section id="registeredClientsCard"></section>';
    return { doc, target: '/app/health#registeredClientsCard', pathname: '/app/health', hash: '#registeredClientsCard' };
  }

  await test('a ready destination views once when the host publishes visibility', async () => {
    async function once(kind) {
      const fixture = targetFixture(kind);
      const store = memory();
      store.store.setItem(SolNotice.INTENT_KEY, JSON.stringify({
        id: A,
        intent: OP,
        target: fixture.target,
        operation_id: OP,
        generation: 'g1',
        revision: 4,
        attention_revision: 7,
      }));
      const posts = [];
      const listeners = [];
      const keys = [
        'window', 'document', 'location', 'fetch', 'sessionStorage', 'addEventListener',
        'MutationObserver', '__solstoneNoticeBoot', 'SolNotice', '__solstoneNoticeHost',
        'solstoneAuthContract', 'solstoneJournalHost', 'solstoneOutside',
      ];
      const prior = {};
      keys.forEach((key) => { prior[key] = global[key]; });
      try {
        global.window = global;
        global.document = fixture.doc;
        global.location = { pathname: fixture.pathname, hash: fixture.hash };
        global.sessionStorage = store.store;
        global.fetch = async (url) => {
          posts.push(String(url));
          return { status: 200, ok: true, json: async () => ({ protocol_version: 1, item: item({ read: false }) }) };
        };
        global.addEventListener = (type, fn) => { listeners.push({ type, fn }); };
        global.MutationObserver = class { observe() {} disconnect() {} };
        delete global.__solstoneNoticeBoot;
        delete global.__solstoneNoticeHost;
        global.solstoneAuthContract = authContract();
        global.solstoneJournalHost = {};
        global.solstoneOutside = { capableHost() { return false; } };
        vm.runInThisContext(fs.readFileSync(path.join(assets, 'static/notice_context.js'), 'utf8'), { filename: 'notice_context.js' });
        await new Promise((resolve) => setTimeout(resolve, 30));
        assert.deepStrictEqual(posts, [], kind);
        global.__solstoneNoticeHost = { v: 1, visible: true };
        listeners.filter((entry) => entry.type === 'solstone:notice-host').forEach((entry) => entry.fn({ type: 'solstone:notice-host' }));
        await new Promise((resolve) => setTimeout(resolve, 30));
        assert.deepStrictEqual(posts, ['/api/notifications/' + A + '/view'], kind);
        listeners.filter((entry) => entry.type === 'solstone:notice-host').forEach((entry) => entry.fn({ type: 'solstone:notice-host' }));
        await new Promise((resolve) => setTimeout(resolve, 30));
        assert.deepStrictEqual(posts, ['/api/notifications/' + A + '/view'], kind);
      } finally {
        keys.forEach((key) => {
          if (prior[key] === undefined) delete global[key];
          else global[key] = prior[key];
        });
      }
    }
    await once('week');
    await once('storage');
    await once('health');
  });

  await test('a hidden, covered, or not-visible embedded page does not view when it becomes visible', async () => {
    async function armed(kind) {
      const fixture = targetFixture('week');
      const store = memory();
      store.store.setItem(SolNotice.INTENT_KEY, JSON.stringify({
        id: A,
        intent: OP,
        target: fixture.target,
        operation_id: OP,
        generation: 'g1',
        revision: 4,
        attention_revision: 7,
      }));
      const posts = [];
      const listeners = [];
      const keys = [
        'window', 'document', 'location', 'fetch', 'sessionStorage', 'addEventListener',
        'MutationObserver', '__solstoneNoticeBoot', 'SolNotice', '__solstoneNoticeHost',
        'solstoneAuthContract', 'solstoneJournalHost', 'solstoneOutside', 'solDashboardLock',
      ];
      const prior = {};
      keys.forEach((key) => { prior[key] = global[key]; });
      try {
        global.window = global;
        global.document = fixture.doc;
        global.location = { pathname: fixture.pathname, hash: fixture.hash };
        global.sessionStorage = store.store;
        global.fetch = async (url) => {
          posts.push(String(url));
          return { status: 200, ok: true, json: async () => ({ protocol_version: 1, item: item({ read: false }) }) };
        };
        global.addEventListener = (type, fn) => { listeners.push({ type, fn }); };
        global.MutationObserver = class { observe() {} disconnect() {} };
        delete global.__solstoneNoticeBoot;
        delete global.__solstoneNoticeHost;
        delete global.solDashboardLock;
        global.solstoneAuthContract = authContract();
        global.solstoneJournalHost = {};
        global.solstoneOutside = { capableHost() { return false; } };
        if (kind === 'hidden') fixture.doc.hidden = true;
        if (kind === 'covered') fixture.doc.documentElement.setAttribute('data-dashboard-covered', '');
        vm.runInThisContext(fs.readFileSync(path.join(assets, 'static/notice_context.js'), 'utf8'), { filename: 'notice_context.js' });
        await new Promise((resolve) => setTimeout(resolve, 30));
        assert.deepStrictEqual(posts, [], kind);
        if (kind === 'hidden') fixture.doc.hidden = false;
        if (kind === 'covered') fixture.doc.documentElement.removeAttribute('data-dashboard-covered');
        if (kind === 'unpublished') {
          global.__solstoneNoticeHost = { v: 1, visible: false };
          listeners.filter((entry) => entry.type === 'solstone:notice-host').forEach((entry) => entry.fn({ type: 'solstone:notice-host' }));
          await new Promise((resolve) => setTimeout(resolve, 30));
          assert.deepStrictEqual(posts, [], kind);
        }
        global.__solstoneNoticeHost = { v: 1, visible: true };
        listeners.filter((entry) => entry.type === 'solstone:notice-host').forEach((entry) => entry.fn({ type: 'solstone:notice-host' }));
        await new Promise((resolve) => setTimeout(resolve, 30));
        assert.deepStrictEqual(posts, [], kind);
      } finally {
        keys.forEach((key) => {
          if (prior[key] === undefined) delete global[key];
          else global[key] = prior[key];
        });
      }
    }
    await armed('hidden');
    await armed('covered');
    await armed('unpublished');
  });

  await test('an incoming week opens that week with its notice and posts one view', async () => {
    let releaseView;
    const row = item({ target: WEEK, attention_revision: 7, revision: 4 });
    const fetch = router({
      'GET /api/notifications': () => http(200, collection([row])),
      ['GET /api/notifications/' + A]: () => http(200, { protocol_version: 1, item: row, unread_total: 1, generation: 'g1' }),
      'GET /app/home/api/week/20260302': () => http(200, weekBody('20260302')),
      ['POST /api/notifications/' + A + '/view']: () => new Promise((resolve) => {
        releaseView = () => resolve(http(200, {
          protocol_version: 1,
          item: item({ target: WEEK, read: true, viewed_at: '2026-03-02T19:00:00Z' }),
          unread_total: 0,
        }));
      }),
    });
    const hostPage = weekPage({ __solstoneNoticeHost: { v: 1, visible: true, id: A, intent: OP } });
    const opened = await boot({ fetch, path: '/app/notifications/' + A, page: hostPage });
    const header = opened.doc.querySelector('.notices-message');
    assert.strictEqual(header.getAttribute('data-id'), A);
    assert.strictEqual(header.querySelector('.notices-title').textContent, row.title);
    assert.strictEqual(header.querySelector('.notices-kind').textContent, 'journal.window.health.status.weekly.reflection');
    assert.strictEqual(header.querySelector('h1'), null);
    assert.strictEqual(header.querySelector('h2'), null);
    assert.ok(header.querySelector('.notices-body').textContent.includes(row.body.slice(0, 24)));
    assert.strictEqual(header.querySelector('.notices-time').getAttribute('data-created-at'), row.created_at);
    assert.strictEqual(opened.doc.activeElement, header);
    const dashboard = opened.doc.querySelector('.week-dashboard');
    assert.strictEqual(dashboard.getAttribute('data-week-day'), '20260302');
    assert.ok(dashboard.querySelector('.week-cell'));
    assert.strictEqual(opened.location.pathname, '/app/notifications/' + A);
    assert.strictEqual(opened.bag.store.getItem(SolNotice.INTENT_KEY), null);
    assert.strictEqual(viewCalls(fetch).length, 1);
    const body = viewCalls(fetch)[0].body;
    assert.strictEqual(body.protocol_version, 1);
    assert.strictEqual(body.generation, 'g1');
    assert.strictEqual(body.revision, 4);
    assert.strictEqual(body.attention_revision, 7);
    assert.strictEqual(body.operation_id.length, 32);
    assert.deepStrictEqual(opened.page.__solstoneNoticeSelection, { v: 1, intent: OP, id: A });
    assert.strictEqual(opened.ctl.items().find((entry) => entry.id === A).viewed_at, null);
    opened.ctl.paint();
    assert.strictEqual(viewCalls(fetch).length, 1);
    releaseView();
    await new Promise((resolve) => setTimeout(resolve, 20));
    assert.strictEqual(viewCalls(fetch).length, 1);
    assert.strictEqual(opened.ctl.items().find((entry) => entry.id === A).viewed_at, '2026-03-02T19:00:00Z');
  });

  await test('a week with no day cells still counts, and a week url with no host still posts', async () => {
    const row = item({ target: WEEK });
    const fetch = router({
      'GET /api/notifications': () => http(200, collection([row])),
      ['GET /api/notifications/' + A]: () => http(200, { protocol_version: 1, item: row, unread_total: 1, generation: 'g1' }),
      'GET /app/home/api/week/20260302': () => http(200, weekBody('20260302', { cells: [] })),
      ['POST /api/notifications/' + A + '/view']: () => http(200, { protocol_version: 1, item: item({ target: WEEK, read: true }), unread_total: 0 }),
    });
    const opened = await boot({ fetch, path: '/app/notifications/' + A, page: weekPage() });
    assert.strictEqual(opened.doc.querySelector('.week-dashboard').getAttribute('data-week-day'), '20260302');
    assert.strictEqual(opened.doc.querySelector('.week-cell'), null);
    assert.strictEqual(viewCalls(fetch).length, 1);
    assert.strictEqual(opened.page.__solstoneNoticeSelection, null);
  });

  await test('a held week posts nothing until the matching week is visible', async () => {
    let releaseWeek;
    let releaseView;
    const row = item({ target: WEEK });
    const fetch = router({
      'GET /api/notifications': () => http(200, collection([row])),
      ['GET /api/notifications/' + A]: () => http(200, { protocol_version: 1, item: row, unread_total: 1, generation: 'g1' }),
      'GET /app/home/api/week/20260302': () => new Promise((resolve) => {
        releaseWeek = () => resolve(http(200, weekBody('20260302')));
      }),
      ['POST /api/notifications/' + A + '/view']: () => new Promise((resolve) => {
        releaseView = () => resolve(http(200, {
          protocol_version: 1,
          item: item({ target: WEEK, read: true, viewed_at: '2026-03-02T19:00:00Z' }),
          unread_total: 0,
        }));
      }),
    });
    const hostPage = weekPage({ __solstoneNoticeHost: { v: 1, visible: true, id: A, intent: OP } });
    const opened = await boot({ fetch, path: '/app/notifications/' + A, page: hostPage, ready: false });
    await new Promise((resolve) => setTimeout(resolve, 30));
    assert.ok(fetch.calls.some((call) => call.url.includes('/app/home/api/week/20260302')));
    assert.strictEqual(opened.doc.querySelector('[data-notice-week-state]').getAttribute('data-notice-week-state'), 'loading');
    assert.strictEqual(opened.doc.querySelector('.week-dashboard'), null);
    assert.strictEqual(opened.page.__solstoneNoticeSelection, null);
    assert.strictEqual(viewCalls(fetch).length, 0);
    releaseWeek();
    await new Promise((resolve) => setTimeout(resolve, 30));
    assert.strictEqual(opened.doc.querySelector('.week-dashboard').getAttribute('data-week-day'), '20260302');
    assert.deepStrictEqual(opened.page.__solstoneNoticeSelection, { v: 1, intent: OP, id: A });
    assert.strictEqual(viewCalls(fetch).length, 1);
    assert.strictEqual(opened.ctl.items().find((entry) => entry.id === A).viewed_at, null);
    releaseView();
    await new Promise((resolve) => setTimeout(resolve, 20));
    assert.strictEqual(opened.ctl.items().find((entry) => entry.id === A).viewed_at, '2026-03-02T19:00:00Z');
  });

  await test('a newer open wins over a late week, and a late week after back posts nothing', async () => {
    let releaseWeek;
    const rowA = item({ target: WEEK });
    const rowB = item({ id: B, title: 'bee', body: 'bee body', target: '/app/settings#storage' });
    const fetch = router({
      'GET /api/notifications': () => http(200, collection([rowA, rowB])),
      ['GET /api/notifications/' + A]: () => http(200, { protocol_version: 1, item: rowA, unread_total: 2, generation: 'g1' }),
      ['GET /api/notifications/' + B]: () => http(200, { protocol_version: 1, item: rowB, unread_total: 2, generation: 'g1' }),
      'GET /app/home/api/week/20260302': () => new Promise((resolve) => {
        releaseWeek = () => resolve(http(200, weekBody('20260302')));
      }),
      ['POST /api/notifications/' + A + '/view']: () => http(200, { protocol_version: 1, item: item({ target: WEEK, read: true }), unread_total: 1 }),
      ['POST /api/notifications/' + B + '/view']: () => http(200, { protocol_version: 1, item: item({ id: B, read: true }), unread_total: 1 }),
    });
    const hostPage = weekPage({ __solstoneNoticeHost: { v: 1, visible: true, id: A, intent: OP } });
    const opened = await boot({ fetch, path: '/app/notifications/' + A, page: hostPage, ready: false });
    await new Promise((resolve) => setTimeout(resolve, 30));
    await opened.ctl.setHost({ v: 1, visible: true, id: B, intent: C });
    releaseWeek();
    await new Promise((resolve) => setTimeout(resolve, 30));
    assert.strictEqual(opened.doc.querySelector('.notices-message').getAttribute('data-id'), B);
    assert.strictEqual(opened.doc.querySelector('.week-dashboard'), null);
    assert.strictEqual(viewCalls(fetch, A).length, 0);
    assert.strictEqual(viewCalls(fetch, B).length, 1);
    assert.strictEqual(opened.page.__solstoneNoticeSelection.id, B);

    let lateWeek;
    const againFetch = router({
      'GET /api/notifications': () => http(200, collection([rowA])),
      ['GET /api/notifications/' + A]: () => http(200, { protocol_version: 1, item: rowA, unread_total: 1, generation: 'g1' }),
      'GET /app/home/api/week/20260302': () => new Promise((resolve) => {
        lateWeek = () => resolve(http(200, weekBody('20260302')));
      }),
      ['POST /api/notifications/' + A + '/view']: () => http(200, { protocol_version: 1, item: item({ target: WEEK, read: true }), unread_total: 0 }),
    });
    const againPage = weekPage({ __solstoneNoticeHost: { v: 1, visible: true, id: A, intent: OP } });
    const again = await boot({ fetch: againFetch, path: '/app/notifications/' + A, page: againPage, ready: false, width: 400 });
    await new Promise((resolve) => setTimeout(resolve, 30));
    fire(again.doc.querySelector('[data-action="back"]'), 'click');
    await new Promise((resolve) => setTimeout(resolve, 20));
    lateWeek();
    await new Promise((resolve) => setTimeout(resolve, 30));
    assert.strictEqual(again.doc.querySelector('.week-dashboard'), null);
    assert.strictEqual(again.doc.querySelector('.notices-message'), null);
    assert.strictEqual(again.ctl.openId(), null);
    const before = viewCalls(againFetch).length;
    await new Promise((resolve) => setTimeout(resolve, 20));
    assert.strictEqual(viewCalls(againFetch).length, before);
  });

  await test('an older attention revision is what the week view sends', async () => {
    let releaseWeek;
    let attention = 7;
    const fetch = router({
      'GET /api/notifications': () => http(200, collection([item({ target: WEEK, attention_revision: attention })])),
      ['GET /api/notifications/' + A]: () => http(200, {
        protocol_version: 1,
        item: item({ target: WEEK, attention_revision: attention }),
        unread_total: 1,
        generation: 'g1',
      }),
      'GET /app/home/api/week/20260302': () => new Promise((resolve) => {
        releaseWeek = () => resolve(http(200, weekBody('20260302')));
      }),
      ['POST /api/notifications/' + A + '/view']: () => http(409, { protocol_version: 1 }),
    });
    const hostPage = weekPage({ __solstoneNoticeHost: { v: 1, visible: true, id: A, intent: OP } });
    const opened = await boot({ fetch, path: '/app/notifications/' + A, page: hostPage, ready: false });
    await new Promise((resolve) => setTimeout(resolve, 30));
    attention = 9;
    await opened.ctl.onChanged({ tract: 'notifications', event: 'changed' });
    releaseWeek();
    await new Promise((resolve) => setTimeout(resolve, 30));
    assert.strictEqual(viewCalls(fetch).length, 1);
    assert.strictEqual(viewCalls(fetch)[0].body.attention_revision, 7);
    await new Promise((resolve) => setTimeout(resolve, 20));
    assert.strictEqual(viewCalls(fetch).length, 1);
  });

  await test('a failed week keeps the notice unread and does not post a view', async () => {
    const failures = [
      ['locked', () => http(401, {})],
      ['forbidden', () => http(403, {})],
      ['broken', () => http(500, {})],
      ['not json', () => http(200, 'bad')],
      ['network', () => 'throw'],
    ];
    for (const [, result] of failures) {
      const row = item({ target: WEEK });
      const fetch = router({
        'GET /api/notifications': () => http(200, collection([row])),
        ['GET /api/notifications/' + A]: () => http(200, { protocol_version: 1, item: row, unread_total: 1, generation: 'g1' }),
        'GET /app/home/api/week/20260302': () => result(),
        ['POST /api/notifications/' + A + '/view']: () => http(200, { protocol_version: 1, item: item({ target: WEEK, read: true }), unread_total: 0 }),
      });
      const hostPage = weekPage({ __solstoneNoticeHost: { v: 1, visible: true, id: A, intent: OP } });
      const opened = await boot({ fetch, path: '/app/notifications/' + A, page: hostPage });
      const message = opened.doc.querySelector('.notices-message');
      assert.strictEqual(message.getAttribute('data-notice-week-state'), 'failed');
      assert.strictEqual(opened.page.__solstoneNoticeSelection, null);
      assert.strictEqual(viewCalls(fetch).length, 0);
      assert.strictEqual(message.querySelector('h1'), null);
      assert.strictEqual(message.querySelector('h2'), null);
      assert.ok(message.textContent.includes(row.body.slice(0, 24)));
      assert.ok(message.textContent.includes('journal.window.notifications.week.failed.title'));
      assert.ok(opened.doc.querySelector('[data-action="retry-week"]'));
      assert.strictEqual(opened.doc.querySelector('[data-action="open-today"]').getAttribute('href'), WEEK);
      assert.ok(opened.doc.querySelector('[data-action="read"]'));
      assert.ok(opened.doc.querySelector('[data-action="remove-ask"]'));
      assert.strictEqual(opened.doc.querySelector('[data-action="show-detail"]'), null);
      assert.strictEqual(opened.ctl.items().find((entry) => entry.id === A).read, false);
      fire(opened.doc.querySelector('[data-action="retry-week"]'), 'click');
      await new Promise((resolve) => setTimeout(resolve, 20));
      assert.strictEqual(viewCalls(fetch).length, 0);
      assert.strictEqual(opened.doc.querySelector('[data-notice-week-state]').getAttribute('data-notice-week-state'), 'failed');
    }

    const row = item({ target: WEEK });
    const missing = router({
      'GET /api/notifications': () => http(200, collection([row])),
      ['GET /api/notifications/' + A]: () => http(200, { protocol_version: 1, item: row, unread_total: 1, generation: 'g1' }),
      'GET /app/home/api/week/20260302': () => http(200, weekBody('20260302')),
      ['POST /api/notifications/' + A + '/view']: () => http(200, { protocol_version: 1, item: row, unread_total: 1 }),
    });
    const bare = { addEventListener() {} };
    const noRenderer = await boot({ fetch: missing, path: '/app/notifications/' + A, page: bare });
    assert.strictEqual(viewCalls(missing).length, 0);
    assert.strictEqual(noRenderer.doc.querySelector('[data-notice-week-state]').getAttribute('data-notice-week-state'), 'failed');
    assert.strictEqual(noRenderer.doc.querySelector('[data-action="show-detail"]'), null);

    const thrown = router({
      'GET /api/notifications': () => http(200, collection([row])),
      ['GET /api/notifications/' + A]: () => http(200, { protocol_version: 1, item: row, unread_total: 1, generation: 'g1' }),
      'GET /app/home/api/week/20260302': () => http(200, weekBody('20260302')),
      ['POST /api/notifications/' + A + '/view']: () => http(200, { protocol_version: 1, item: row, unread_total: 1 }),
    });
    const exploding = weekPage();
    exploding.renderWeekPage = () => { throw new Error('render'); };
    const blew = await boot({ fetch: thrown, path: '/app/notifications/' + A, page: exploding });
    assert.strictEqual(viewCalls(thrown).length, 0);
    assert.strictEqual(blew.doc.querySelector('[data-notice-week-state]').getAttribute('data-notice-week-state'), 'failed');

    let sawDay = null;
    const mismatchFetch = router({
      'GET /api/notifications': () => http(200, collection([row])),
      ['GET /api/notifications/' + A]: () => http(200, { protocol_version: 1, item: row, unread_total: 1, generation: 'g1' }),
      'GET /app/home/api/week/20260302': () => http(200, weekBody('20260309')),
      ['POST /api/notifications/' + A + '/view']: () => http(200, { protocol_version: 1, item: row, unread_total: 1 }),
    });
    const mismatchPage = weekPage();
    const realRender = mismatchPage.renderWeekPage;
    mismatchPage.renderWeekPage = (container, model) => {
      realRender(container, model);
      const node = container.querySelector('.week-dashboard');
      sawDay = node ? node.getAttribute('data-week-day') : null;
    };
    const mismatch = await boot({ fetch: mismatchFetch, path: '/app/notifications/' + A, page: mismatchPage });
    assert.strictEqual(sawDay, '20260309');
    assert.strictEqual(viewCalls(mismatchFetch).length, 0);
    assert.strictEqual(mismatch.doc.querySelector('.week-dashboard'), null);
    assert.strictEqual(mismatch.doc.querySelector('[data-notice-week-state]').getAttribute('data-notice-week-state'), 'failed');
  });

  await test('a covered week posts when it becomes visible, and a covered fallback does not', async () => {
    let releaseWeek;
    const row = item({ target: WEEK });
    const fetch = router({
      'GET /api/notifications': () => http(200, collection([row])),
      ['GET /api/notifications/' + A]: () => http(200, { protocol_version: 1, item: row, unread_total: 1, generation: 'g1' }),
      'GET /app/home/api/week/20260302': () => new Promise((resolve) => {
        releaseWeek = () => resolve(http(200, weekBody('20260302')));
      }),
      ['POST /api/notifications/' + A + '/view']: () => http(200, { protocol_version: 1, item: item({ target: WEEK, read: true }), unread_total: 0 }),
    });
    const hostPage = weekPage({ __solstoneNoticeHost: { v: 1, visible: true, id: A, intent: OP } });
    const opened = await boot({ fetch, path: '/app/notifications/' + A, page: hostPage, ready: false });
    opened.doc.hidden = true;
    await new Promise((resolve) => setTimeout(resolve, 30));
    releaseWeek();
    await new Promise((resolve) => setTimeout(resolve, 30));
    assert.strictEqual(opened.doc.querySelector('.week-dashboard').getAttribute('data-week-day'), '20260302');
    assert.strictEqual(opened.page.__solstoneNoticeSelection, null);
    assert.strictEqual(viewCalls(fetch).length, 0);
    opened.doc.hidden = false;
    poke(opened.doc);
    await new Promise((resolve) => setTimeout(resolve, 20));
    assert.strictEqual(viewCalls(fetch).length, 1);
    assert.deepStrictEqual(opened.page.__solstoneNoticeSelection, { v: 1, intent: OP, id: A });

    global.solDashboardLock = { covered: true };
    const lockedFetch = router({
      'GET /api/notifications': () => http(200, collection([row])),
      ['GET /api/notifications/' + A]: () => http(200, { protocol_version: 1, item: row, unread_total: 1, generation: 'g1' }),
      'GET /app/home/api/week/20260302': () => http(200, weekBody('20260302')),
      ['POST /api/notifications/' + A + '/view']: () => http(200, { protocol_version: 1, item: item({ target: WEEK, read: true }), unread_total: 0 }),
    });
    const lockedPage = weekPage({ __solstoneNoticeHost: { v: 1, visible: false, id: A, intent: OP } });
    const locked = await boot({ fetch: lockedFetch, path: '/app/notifications/' + A, page: lockedPage });
    assert.strictEqual(viewCalls(lockedFetch).length, 0);
    assert.strictEqual(locked.page.__solstoneNoticeSelection, null);
    delete global.solDashboardLock;
    await locked.ctl.setHost({ v: 1, visible: true, id: A, intent: OP });
    assert.strictEqual(viewCalls(lockedFetch).length, 1);

    const coveredFetch = router({
      'GET /api/notifications': () => http(200, collection([row])),
      ['GET /api/notifications/' + A]: () => http(200, { protocol_version: 1, item: row, unread_total: 1, generation: 'g1' }),
      'GET /app/home/api/week/20260302': () => http(404, {}),
      ['POST /api/notifications/' + A + '/view']: () => http(200, { protocol_version: 1, item: item({ target: WEEK, read: true }), unread_total: 0 }),
    });
    const coveredPage = weekPage({ __solstoneNoticeHost: { v: 1, visible: true, id: A, intent: OP } });
    const covered = await boot({ fetch: coveredFetch, path: '/app/notifications/' + A, page: coveredPage });
    covered.doc.documentElement.setAttribute('data-dashboard-covered', '');
    const message = covered.doc.querySelector('.notices-message');
    assert.strictEqual(message.getAttribute('data-notice-week-state'), 'deleted');
    assert.ok(!message.textContent.includes(row.body.slice(0, 24)));
    assert.ok(message.textContent.includes('journal.window.notifications.week.deleted.title'));
    const control = covered.doc.querySelector('[data-action="open-today"]');
    assert.strictEqual(control.getAttribute('aria-disabled'), 'true');
    assert.strictEqual(control.getAttribute('href'), null);
    fire(control, 'click');
    await new Promise((resolve) => setTimeout(resolve, 20));
    assert.strictEqual(viewCalls(coveredFetch).length, 0);
    assert.strictEqual(covered.bag.store.getItem(SolNotice.INTENT_KEY), null);
    covered.doc.documentElement.removeAttribute('data-dashboard-covered');
    covered.page.ping();
    await new Promise((resolve) => setTimeout(resolve, 20));
    assert.strictEqual(viewCalls(coveredFetch).length, 0);
    assert.strictEqual(covered.doc.querySelector('[data-notice-week-state]').getAttribute('data-notice-week-state'), 'deleted');
    assert.strictEqual(covered.ctl.items().find((entry) => entry.id === A).read, false);
  });

  await test('back from the week returns to the list and the same intent stays there', async () => {
    let listed = item({ target: WEEK, read: false });
    const fetch = router({
      'GET /api/notifications': () => http(200, collection([listed], { unread_total: listed.read ? 0 : 1 })),
      ['GET /api/notifications/' + A]: () => http(200, { protocol_version: 1, item: listed, unread_total: 1, generation: 'g1' }),
      'GET /app/home/api/week/20260302': () => http(200, weekBody('20260302')),
      ['POST /api/notifications/' + A + '/view']: () => {
        listed = item({ target: WEEK, read: true, viewed_at: '2026-03-02T19:00:00Z' });
        return http(200, { protocol_version: 1, item: listed, unread_total: 0 });
      },
    });
    const hostPage = weekPage({ __solstoneNoticeHost: { v: 1, visible: true, id: A, intent: OP } });
    const opened = await boot({ fetch, path: '/app/notifications/' + A, page: hostPage, width: 719 });
    assert.strictEqual(viewCalls(fetch).length, 1);
    assert.strictEqual(opened.doc.querySelector('[data-action="back"]').textContent, 'journal.window.notifications.back');
    fire(opened.doc.querySelector('[data-action="filter"]'), 'click');
    await new Promise((resolve) => setTimeout(resolve, 20));
    assert.ok(rows(opened.doc).some((row) => row.getAttribute('data-id') === A));
    fire(opened.doc.querySelector('[data-action="filter-all"]'), 'click');
    await new Promise((resolve) => setTimeout(resolve, 20));
    fire(opened.doc.querySelector('.notices-detail [data-action="back"]'), 'click');
    assert.strictEqual(opened.location.pathname, '/app/notifications/');
    assert.strictEqual(opened.doc.querySelector('.week-dashboard'), null);
    assert.strictEqual(opened.doc.querySelector('.notices-message'), null);
    assert.strictEqual(opened.ctl.openId(), null);
    assert.strictEqual(opened.doc.activeElement, opened.doc.querySelector('[data-notice-focus="row-' + A + '"]'));
    assert.strictEqual(viewCalls(fetch).length, 1);
    fire(opened.doc.querySelector('[data-action="filter"]'), 'click');
    await new Promise((resolve) => setTimeout(resolve, 20));
    assert.ok(!rows(opened.doc).some((row) => row.getAttribute('data-id') === A));
    await opened.ctl.setHost({ v: 1, visible: true, id: A, intent: OP });
    assert.strictEqual(opened.doc.querySelector('.week-dashboard'), null);
    assert.strictEqual(viewCalls(fetch).length, 1);
    await opened.ctl.setHost({ v: 1, visible: true, id: A, intent: C });
    await new Promise((resolve) => setTimeout(resolve, 20));
    assert.strictEqual(opened.doc.querySelector('.week-dashboard').getAttribute('data-week-day'), '20260302');
  });

  await test('home and the notice page use one week sheet', async () => {
    const home = fs.readFileSync(path.join(repo, 'core/crates/solstone-core-home-web/assets/workspace.html'), 'utf8');
    const notice = fs.readFileSync(path.join(assets, 'notifications/workspace.html'), 'utf8');
    const sheet = fs.readFileSync(path.join(repo, 'core/crates/solstone-core-home-web/assets/week.css'), 'utf8');
    const href = '/app/home/static/week.css';
    assert.ok(home.includes('href="' + href + '"'));
    assert.ok(notice.includes('href="' + href + '"'));
    assert.strictEqual(home.includes('.week-dashboard'), false);
    assert.strictEqual(notice.includes('.week-dashboard'), false);
    assert.ok(sheet.includes('.week-menu-btn'));
    assert.ok(sheet.includes('min-height: 28px'));
    assert.ok(sheet.includes('.week-day-open'));
    const marked = notice.indexOf('marked.min.js');
    const purify = notice.indexOf('dompurify.min.js');
    const week = notice.indexOf('/app/home/static/week.js');
    const script = notice.indexOf('/app/notifications/static/notifications.js');
    assert.ok(marked > -1 && marked < purify && purify < week && week < script);
  });

  await test('a hidden week posts nothing, and neither does its visible back control', async () => {
    const row = item({ target: WEEK });
    function hiddenFetch() {
      return router({
        'GET /api/notifications': () => http(200, collection([row])),
        ['GET /api/notifications/' + A]: () => http(200, { protocol_version: 1, item: row, unread_total: 1, generation: 'g1' }),
        'GET /app/home/api/week/20260302': () => http(200, weekBody('20260302')),
        ['POST /api/notifications/' + A + '/view']: () => http(200, { protocol_version: 1, item: item({ target: WEEK, read: true }), unread_total: 0 }),
      });
    }
    const host = { __solstoneNoticeHost: { v: 1, visible: true, id: A, intent: OP } };
    const hiddenPage = weekPage(host);
    const realRender = hiddenPage.renderWeekPage;
    hiddenPage.renderWeekPage = (container, model) => {
      realRender(container, model);
      container.querySelector('.week-dashboard').hidden = true;
    };
    const hiddenRoutes = hiddenFetch();
    const hidden = await boot({ fetch: hiddenRoutes, path: '/app/notifications/' + A, page: hiddenPage, width: 400 });
    const header = hidden.doc.querySelector('.notices-message');
    assert.strictEqual(header.getAttribute('data-id'), A);
    assert.strictEqual(header.hidden, false);
    assert.strictEqual(hidden.doc.querySelector('.week-dashboard').hidden, true);
    assert.strictEqual(hidden.doc.querySelector('[data-action="show-detail"]'), null);
    assert.strictEqual(viewCalls(hiddenRoutes).length, 0);
    assert.strictEqual(hidden.page.__solstoneNoticeSelection, null);
    fire(hidden.doc.querySelector('[data-action="back"]'), 'click');
    await new Promise((resolve) => setTimeout(resolve, 20));
    assert.strictEqual(viewCalls(hiddenRoutes).length, 0);
    assert.strictEqual(hidden.page.__solstoneNoticeSelection, null);

    const rectPage = weekPage(host);
    const rectRender = rectPage.renderWeekPage;
    rectPage.renderWeekPage = (container, model) => {
      rectRender(container, model);
      const dash = container.querySelector('.week-dashboard');
      dash.getClientRects = () => [];
    };
    const rectFetch = hiddenFetch();
    const rects = await boot({ fetch: rectFetch, path: '/app/notifications/' + A, page: rectPage });
    assert.strictEqual(rects.doc.querySelector('.week-dashboard').hidden, false);
    assert.strictEqual(viewCalls(rectFetch).length, 0);
    assert.strictEqual(rects.page.__solstoneNoticeSelection, null);
    rects.doc.querySelector('.week-dashboard').getClientRects = () => [{}];
    poke(rects.doc);
    await new Promise((resolve) => setTimeout(resolve, 20));
    assert.strictEqual(viewCalls(rectFetch).length, 1);
    assert.deepStrictEqual(rects.page.__solstoneNoticeSelection, { v: 1, intent: OP, id: A });

    const coverPage = weekPage(host);
    const coverRender = coverPage.renderWeekPage;
    coverPage.renderWeekPage = (container, model) => {
      coverRender(container, model);
      container.querySelector('.week-dashboard').hidden = true;
    };
    const coverFetch = hiddenFetch();
    const covered = await boot({ fetch: coverFetch, path: '/app/notifications/' + A, page: coverPage });
    assert.strictEqual(viewCalls(coverFetch).length, 0);
    covered.doc.querySelector('.week-dashboard').hidden = false;
    poke(covered.doc);
    await new Promise((resolve) => setTimeout(resolve, 20));
    assert.strictEqual(viewCalls(coverFetch).length, 1);
    assert.deepStrictEqual(covered.page.__solstoneNoticeSelection, { v: 1, intent: OP, id: A });
  });

  await test('a notice refresh keeps the week the renderer last drew', async () => {
    let releaseView;
    const row = item({ target: WEEK });
    const original = weekBody('20260302', {
      rows: [{ key: 'mem-1', day_label: 'Monday', text: 'the original line', menu_href: '/app/home/' }],
    });
    const updated = weekBody('20260302', { title: 'after leave-out', rows: [] });
    const fetch = router({
      'GET /api/notifications': () => http(200, collection([row])),
      ['GET /api/notifications/' + A]: () => http(200, { protocol_version: 1, item: row, unread_total: 1, generation: 'g1' }),
      'GET /app/home/api/week/20260302': () => http(200, original),
      ['POST /api/notifications/' + A + '/view']: () => new Promise((resolve) => {
        releaseView = () => resolve(http(200, {
          protocol_version: 1,
          item: item({ target: WEEK, read: true, viewed_at: '2026-03-02T19:00:00Z' }),
          unread_total: 0,
        }));
      }),
    });
    const hostPage = weekPage({ __solstoneNoticeHost: { v: 1, visible: true, id: A, intent: OP } });
    const opened = await boot({ fetch, path: '/app/notifications/' + A, page: hostPage });
    const slot = opened.doc.querySelector('[data-notice-week]');
    assert.strictEqual(slot.querySelector('.week-title').textContent, 'the week');
    assert.ok(slot.querySelector('[data-memory-key="mem-1"]'));
    hostPage.renderWeekPage(slot, updated);
    assert.strictEqual(slot.querySelector('.week-title').textContent, 'after leave-out');
    assert.strictEqual(slot.querySelector('[data-memory-key="mem-1"]'), null);
    releaseView();
    await new Promise((resolve) => setTimeout(resolve, 20));
    const kept = opened.doc.querySelector('[data-notice-week]');
    assert.strictEqual(kept.querySelector('.week-title').textContent, 'after leave-out');
    assert.strictEqual(kept.querySelector('[data-memory-key="mem-1"]'), null);
    await opened.ctl.onChanged({ tract: 'notifications', event: 'changed', generation: 'g1' });
    const after = opened.doc.querySelector('[data-notice-week]');
    assert.strictEqual(after.querySelector('.week-title').textContent, 'after leave-out');
    assert.strictEqual(after.querySelector('[data-memory-key="mem-1"]'), null);
    assert.strictEqual(viewCalls(fetch).length, 1);
  });

  await test('leave-out, escape, and an outside click use the shared week handler', async () => {
    const row = item({ target: WEEK });
    const original = weekBody('20260302', {
      rows: [{ key: 'mem-1', day_label: 'Monday', text: 'the original line', menu_href: '/app/home/' }],
    });
    const updated = weekBody('20260302', {
      title: 'left out',
      rows: [{ key: 'mem-1', left_out: true, day_label: 'Monday' }],
    });
    const fetch = router({
      'GET /api/notifications': () => http(200, collection([row])),
      ['GET /api/notifications/' + A]: () => http(200, { protocol_version: 1, item: row, unread_total: 1, generation: 'g1' }),
      'GET /app/home/api/week/20260302': () => http(200, original),
      ['POST /api/notifications/' + A + '/view']: () => http(200, { protocol_version: 1, item: item({ target: WEEK, read: true }), unread_total: 0 }),
    });
    const priorFetch = global.fetch;
    global.fetch = async (url) => {
      if (String(url).includes('/leave-out')) {
        return { ok: true, status: 200, json: async () => updated };
      }
      throw new Error('unexpected ' + url);
    };
    try {
      const opened = await boot({ fetch, path: '/app/notifications/' + A, page: weekPage() });
      const menu = opened.doc.querySelector('.week-menu-btn');
      fire(menu, 'click');
      assert.strictEqual(menu.getAttribute('aria-expanded'), 'true');
      const dropdown = opened.doc.querySelector('.week-menu-dropdown');
      assert.strictEqual(dropdown.hidden, false);
      (opened.doc._listeners.keydown || []).forEach((fn) => fn({ key: 'Escape', preventDefault() {}, target: menu }));
      assert.strictEqual(menu.getAttribute('aria-expanded'), 'false');
      assert.strictEqual(dropdown.hidden, true);
      fire(menu, 'click');
      assert.strictEqual(menu.getAttribute('aria-expanded'), 'true');
      const outside = opened.doc.querySelector('.notices-message');
      (opened.doc._listeners.click || []).forEach((fn) => fn({ target: outside }));
      assert.strictEqual(menu.getAttribute('aria-expanded'), 'false');
      fire(opened.doc.querySelector('[data-action="leave-out"]'), 'click');
      await new Promise((resolve) => setTimeout(resolve, 30));
      assert.strictEqual(opened.doc.querySelector('.week-title').textContent, 'left out');
      assert.ok(opened.doc.querySelector('[data-action="undo"]'));
      assert.strictEqual(opened.doc.querySelector('.week-row-text'), null);
      await opened.ctl.onChanged({ tract: 'notifications', event: 'changed', generation: 'g1' });
      assert.strictEqual(opened.doc.querySelector('.week-title').textContent, 'left out');
      assert.ok(opened.doc.querySelector('[data-action="undo"]'));
    } finally {
      global.fetch = priorFetch;
    }
  });

  await test('unmount drops the week document listeners and the cover observer', async () => {
    const row = item({ target: WEEK });
    const fetch = router({
      'GET /api/notifications': () => http(200, collection([row])),
      ['GET /api/notifications/' + A]: () => http(200, { protocol_version: 1, item: row, unread_total: 1, generation: 'g1' }),
      'GET /app/home/api/week/20260302': () => http(200, weekBody('20260302')),
      ['POST /api/notifications/' + A + '/view']: () => http(200, { protocol_version: 1, item: item({ target: WEEK, read: true }), unread_total: 0 }),
    });
    const disposers = [];
    const added = [];
    const observed = [];
    const ctx = {
      on(target, type, fn) {
        target.addEventListener(type, fn);
        added.push({ target, type, fn });
      },
      onDispose(fn) { disposers.push(fn); },
      observe(observer) { observed.push(observer); },
      teardown() {
        disposers.splice(0).forEach((fn) => fn());
        added.splice(0).forEach((entry) => entry.target.removeEventListener(entry.type, entry.fn));
        observed.forEach((observer) => observer.disconnect());
      },
    };
    const opened = await boot({
      fetch,
      path: '/app/notifications/' + A,
      page: weekPage(),
      ctx,
    });
    assert.ok(opened.doc._listeners.click.length > 0);
    assert.ok(opened.doc._listeners.keydown.length > 0);
    assert.ok(opened.doc._listeners.visibilitychange.length > 0);
    const observer = observed[0];
    assert.ok(observer);
    ctx.teardown();
    assert.strictEqual(observer.disconnected, true);
    assert.strictEqual(opened.doc._listeners.click.length, 0);
    assert.strictEqual(opened.doc._listeners.keydown.length, 0);
    assert.strictEqual(opened.doc._listeners.visibilitychange.length, 0);
    assert.strictEqual(opened.page.__solstoneNoticeSelection, null);
  });


  await test('an identical host intent holds the week read until that week is visible', async () => {
    let releaseWeek;
    const row = item({ target: WEEK });
    const fetch = router({
      'GET /api/notifications': () => http(200, collection([row])),
      ['GET /api/notifications/' + A]: () => http(200, { protocol_version: 1, item: row, unread_total: 1, generation: 'g1' }),
      'GET /app/home/api/week/20260302': () => new Promise((resolve) => {
        releaseWeek = () => resolve(http(200, weekBody('20260302')));
      }),
      ['POST /api/notifications/' + A + '/view']: () => http(200, { protocol_version: 1, item: item({ target: WEEK, read: true }), unread_total: 0 }),
    });
    const host = { v: 1, visible: true, id: A, intent: OP };
    const opened = await boot({
      fetch,
      path: '/app/notifications/' + A,
      page: weekPage({ __solstoneNoticeHost: host }),
      ready: false,
    });
    const weekGets = () => fetch.calls.filter((call) => call.url.includes('/app/home/api/week/')).length;
    for (let i = 0; i < 40 && weekGets() < 1; i += 1) {
      await new Promise((resolve) => setTimeout(resolve, 10));
    }
    assert.strictEqual(weekGets(), 1);
    assert.strictEqual(viewCalls(fetch).length, 0);
    assert.strictEqual(opened.page.__solstoneNoticeSelection, null);
    await opened.ctl.setHost({ v: 1, visible: true, id: A, intent: OP });
    assert.strictEqual(weekGets(), 1);
    assert.strictEqual(viewCalls(fetch).length, 0);
    assert.strictEqual(opened.page.__solstoneNoticeSelection, null);
    releaseWeek();
    await opened.ctl.ready;
    assert.strictEqual(weekGets(), 1);
    assert.strictEqual(viewCalls(fetch).length, 1);
    assert.deepStrictEqual(opened.page.__solstoneNoticeSelection, { v: 1, intent: OP, id: A });
    assert.strictEqual(opened.doc.querySelector('.notices-message').hidden, false);
    assert.strictEqual(opened.doc.querySelector('.week-dashboard').hidden, false);
    assert.strictEqual(opened.doc.querySelector('.week-dashboard').getAttribute('data-week-day'), '20260302');
  });

  await test('a named changed event keeps a live omission', async () => {
    const row = item({ target: WEEK });
    const original = weekBody('20260302', {
      rows: [{ key: 'mem-1', day_label: 'Monday', text: 'the original line', menu_href: '/app/home/' }],
    });
    const updated = weekBody('20260302', { title: 'kept through the change', rows: [] });
    const fetch = router({
      'GET /api/notifications': () => http(200, collection([row])),
      ['GET /api/notifications/' + A]: () => http(200, { protocol_version: 1, item: row, unread_total: 1, generation: 'g1' }),
      'GET /app/home/api/week/20260302': () => http(200, original),
      ['POST /api/notifications/' + A + '/view']: () => http(200, { protocol_version: 1, item: item({ target: WEEK, read: true }), unread_total: 0 }),
    });
    const listeners = [];
    const page = weekPage({
      __solstoneNoticeHost: { v: 1, visible: true, id: A, intent: OP },
      appEvents: {
        listen(tract, fn) {
          if (tract === 'notifications') listeners.push(fn);
        },
      },
    });
    const opened = await boot({ fetch, path: '/app/notifications/' + A, page });
    const slot = opened.doc.querySelector('[data-notice-week]');
    page.renderWeekPage(slot, updated);
    assert.strictEqual(listeners.length, 1);
    const raw = JSON.stringify({ tract: 'notifications', event: 'changed', generation: 'g1' });
    let msg = null;
    try {
      msg = JSON.parse(raw);
    } catch (_) {
      msg = null;
    }
    if (msg && msg.tract === 'notifications' && msg.event === 'changed') listeners[0](msg);
    await new Promise((resolve) => setTimeout(resolve, 30));
    const after = opened.doc.querySelector('[data-notice-week]');
    assert.strictEqual(after.querySelector('.week-title').textContent, 'kept through the change');
    assert.strictEqual(after.querySelector('[data-memory-key="mem-1"]'), null);
    assert.strictEqual(viewCalls(fetch).length, 1);
  });

  await test('a wide week has no back control and a narrow one returns to the list', async () => {
    function routes() {
      const row = item({ target: WEEK });
      return router({
        'GET /api/notifications': () => http(200, collection([row])),
        ['GET /api/notifications/' + A]: () => http(200, { protocol_version: 1, item: row, unread_total: 1, generation: 'g1' }),
        'GET /app/home/api/week/20260302': () => http(200, weekBody('20260302')),
        ['POST /api/notifications/' + A + '/view']: () => http(200, { protocol_version: 1, item: item({ target: WEEK, read: true }), unread_total: 0 }),
      });
    }
    const wideFetch = routes();
    const wide = await boot({
      fetch: wideFetch,
      path: '/app/notifications/' + A,
      page: weekPage({ __solstoneNoticeHost: { v: 1, visible: true, id: A, intent: OP } }),
      width: 720,
    });
    assert.strictEqual(wide.doc.querySelector('[data-action="back"]'), null);
    assert.strictEqual(wide.doc.querySelector('.week-title').textContent, 'the week');
    const narrowFetch = routes();
    const narrow = await boot({
      fetch: narrowFetch,
      path: '/app/notifications/' + A,
      page: weekPage({ __solstoneNoticeHost: { v: 1, visible: true, id: A, intent: OP } }),
      width: 719,
    });
    const control = narrow.doc.querySelector('[data-action="back"]');
    assert.strictEqual(control.textContent, 'journal.window.notifications.back');
    fire(control, 'click');
    assert.strictEqual(narrow.location.pathname, '/app/notifications/');
    assert.strictEqual(narrow.doc.querySelector('.week-dashboard'), null);
    assert.strictEqual(narrow.doc.activeElement.getAttribute('data-notice-focus'), 'row-' + A);
    assert.strictEqual(viewCalls(narrowFetch).length, 1);
  });

  await test('a cold open keeps the week address and one pop returns to the list', async () => {
    const row = item({ target: WEEK });
    const fetch = router({
      'GET /api/notifications': () => http(200, collection([row])),
      ['GET /api/notifications/' + A]: () => http(200, { protocol_version: 1, item: row, unread_total: 1, generation: 'g1' }),
      'GET /app/home/api/week/20260302': () => http(200, weekBody('20260302')),
      ['POST /api/notifications/' + A + '/view']: () => http(200, { protocol_version: 1, item: item({ target: WEEK, read: true }), unread_total: 0 }),
    });
    const stack = ['/app/notifications/' + A];
    const location = { pathname: '/app/notifications/' + A, hash: '' };
    const history = {
      replace(path) { stack[stack.length - 1] = path; location.pathname = path; },
      push(path) { stack.push(path); location.pathname = path; },
    };
    const opened = await boot({
      fetch,
      location,
      page: weekPage({ __solstoneNoticeHost: { v: 1, visible: true, id: A, intent: OP } }),
      history,
    });
    assert.deepStrictEqual(stack, ['/app/notifications/', '/app/notifications/' + A]);
    assert.strictEqual(opened.location.pathname, '/app/notifications/' + A);
    assert.strictEqual(viewCalls(fetch).length, 1);
    opened.location.pathname = '/app/notifications/';
    await opened.ctl.syncPath();
    assert.strictEqual(opened.ctl.openId(), null);
    assert.strictEqual(opened.doc.querySelector('.week-dashboard'), null);
    assert.strictEqual(opened.doc.activeElement.getAttribute('data-notice-focus'), 'row-' + A);
    assert.strictEqual(viewCalls(fetch).length, 1);
  });

  await test('choosing a week from the list pushes that week once', async () => {
    const row = item({ target: WEEK });
    const fetch = router({
      'GET /api/notifications': () => http(200, collection([row])),
      'GET /app/home/api/week/20260302': () => http(200, weekBody('20260302')),
      ['POST /api/notifications/' + A + '/view']: () => http(200, { protocol_version: 1, item: item({ target: WEEK, read: true }), unread_total: 0 }),
    });
    const stack = [];
    const opened = await boot({
      fetch,
      page: weekPage(),
      history: {
        push(path) { stack.push(path); opened && (opened.location.pathname = path); },
        replace(path) { stack.push('replace:' + path); },
      },
    });
    fire(rows(opened.doc)[0], 'click');
    await new Promise((resolve) => setTimeout(resolve, 0));
    assert.deepStrictEqual(stack, ['/app/notifications/' + A]);
    assert.strictEqual(opened.doc.querySelector('.week-dashboard').getAttribute('data-week-day'), '20260302');
    assert.strictEqual(viewCalls(fetch).length, 1);
  });

  await test('remove on the week asks, and cancel writes nothing', async () => {
    const row = item({ target: WEEK });
    const fetch = router({
      'GET /api/notifications': () => http(200, collection([row])),
      ['GET /api/notifications/' + A]: () => http(200, { protocol_version: 1, item: row, unread_total: 1, generation: 'g1' }),
      'GET /app/home/api/week/20260302': () => http(500, {}),
      ['POST /api/notifications/' + A + '/view']: () => http(200, { protocol_version: 1, item: item({ target: WEEK, read: true }), unread_total: 0 }),
      ['DELETE /api/notifications/' + A]: () => http(200, { protocol_version: 1 }),
    });
    const opened = await boot({
      fetch,
      path: '/app/notifications/' + A,
      page: weekPage({ __solstoneNoticeHost: { v: 1, visible: true, id: A, intent: OP } }),
    });
    fire(opened.doc.querySelector('[data-action="remove-ask"]'), 'click');
    assert.ok(opened.doc.querySelector('[data-notice-confirm="remove"]').textContent.includes('journal.window.notifications.remove.confirm.title'));
    assert.strictEqual(opened.doc.querySelector('[data-notice-warning="active"]'), null);
    assert.ok(!opened.doc.querySelector('[data-notice-confirm="remove"]').textContent.includes('journal.window.notifications.remove.warning'));
    assert.strictEqual(fetch.calls.filter((call) => call.method === 'DELETE').length, 0);
    fire(opened.doc.querySelector('[data-action="remove-cancel"]'), 'click');
    assert.strictEqual(opened.doc.querySelector('[data-notice-confirm="remove"]'), null);
    assert.strictEqual(opened.ctl.openId(), A);
    assert.strictEqual(fetch.calls.filter((call) => call.method === 'DELETE').length, 0);
    fire(opened.doc.querySelector('[data-action="remove-ask"]'), 'click');
    fire(opened.doc.querySelector('[data-action="remove"]'), 'click');
    await new Promise((resolve) => setTimeout(resolve, 20));
    assert.strictEqual(fetch.calls.filter((call) => call.method === 'DELETE').length, 1);
    assert.strictEqual(viewCalls(fetch).length, 0);
    assert.strictEqual(opened.ctl.openId(), null);
  });

  await test('try again loads the week and then posts one view', async () => {
    let attempt = 0;
    const row = item({ target: WEEK });
    const fetch = router({
      'GET /api/notifications': () => http(200, collection([row])),
      ['GET /api/notifications/' + A]: () => http(200, { protocol_version: 1, item: row, unread_total: 1, generation: 'g1' }),
      'GET /app/home/api/week/20260302': () => {
        attempt += 1;
        return attempt === 1 ? http(500, {}) : http(200, weekBody('20260302'));
      },
      ['POST /api/notifications/' + A + '/view']: () => http(200, { protocol_version: 1, item: item({ target: WEEK, read: true }), unread_total: 0 }),
    });
    const opened = await boot({
      fetch,
      path: '/app/notifications/' + A,
      page: weekPage({ __solstoneNoticeHost: { v: 1, visible: true, id: A, intent: OP } }),
    });
    assert.strictEqual(viewCalls(fetch).length, 0);
    fire(opened.doc.querySelector('[data-action="retry-week"]'), 'click');
    await new Promise((resolve) => setTimeout(resolve, 20));
    assert.strictEqual(opened.doc.querySelector('.week-dashboard').getAttribute('data-week-day'), '20260302');
    assert.strictEqual(viewCalls(fetch).length, 1);
    assert.strictEqual(viewCalls(fetch)[0].body.attention_revision, 7);
    assert.strictEqual(viewCalls(fetch)[0].body.revision, 4);
  });

  await test('mark read on a failed week writes the read and posts no view', async () => {
    let stored = item({ target: WEEK, read: false });
    const fetch = router({
      'GET /api/notifications': () => http(200, collection([stored])),
      ['GET /api/notifications/' + A]: () => http(200, { protocol_version: 1, item: stored, unread_total: 1, generation: 'g1' }),
      'GET /app/home/api/week/20260302': () => http(500, {}),
      ['POST /api/notifications/' + A + '/read']: () => {
        stored = item({ target: WEEK, read: true });
        return http(200, { protocol_version: 1, item: stored, unread_total: 0, generation: 'g1', revision: 5 });
      },
      ['POST /api/notifications/' + A + '/view']: () => http(200, { protocol_version: 1, item: stored, unread_total: 0 }),
    });
    const opened = await boot({
      fetch,
      path: '/app/notifications/' + A,
      page: weekPage({ __solstoneNoticeHost: { v: 1, visible: true, id: A, intent: OP } }),
    });
    fire(opened.doc.querySelector('[data-action="read"]'), 'click');
    await new Promise((resolve) => setTimeout(resolve, 20));
    assert.strictEqual(viewCalls(fetch).length, 0);
    assert.strictEqual(opened.ctl.items().find((entry) => entry.id === A).read, true);
    assert.strictEqual(opened.doc.querySelector('[data-notice-week-state]').getAttribute('data-notice-week-state'), 'failed');
  });

  await test('mark unread sticks while a view response is still in flight', async () => {
    let releaseView;
    const row = item({ target: WEEK, read: true });
    const fetch = router({
      'GET /api/notifications': () => http(200, collection([row])),
      ['GET /api/notifications/' + A]: () => http(200, { protocol_version: 1, item: row, unread_total: 0, generation: 'g1' }),
      'GET /app/home/api/week/20260302': () => http(200, weekBody('20260302')),
      ['POST /api/notifications/' + A + '/view']: () => new Promise((resolve) => {
        releaseView = () => resolve(http(200, {
          protocol_version: 1,
          item: item({ target: WEEK, read: true, viewed_at: '2026-03-02T19:00:00Z' }),
          unread_total: 0,
        }));
      }),
      ['POST /api/notifications/' + A + '/read']: () => http(200, {
        protocol_version: 1,
        item: item({ target: WEEK, read: false }),
        unread_total: 1,
        generation: 'g1',
        revision: 5,
      }),
    });
    const opened = await boot({
      fetch,
      path: '/app/notifications/' + A,
      page: weekPage({ __solstoneNoticeHost: { v: 1, visible: true, id: A, intent: OP } }),
      ready: false,
    });
    await new Promise((resolve) => setTimeout(resolve, 30));
    assert.strictEqual(viewCalls(fetch).length, 1);
    fire(opened.doc.querySelector('[data-action="read"]'), 'click');
    await new Promise((resolve) => setTimeout(resolve, 20));
    releaseView();
    await new Promise((resolve) => setTimeout(resolve, 20));
    assert.strictEqual(opened.ctl.items().find((entry) => entry.id === A).read, false);
    poke(opened.doc);
    await new Promise((resolve) => setTimeout(resolve, 20));
    assert.strictEqual(viewCalls(fetch).length, 1);
  });

  await test('wide placeholder, narrow back, and local day groups', async () => {
    const today = item({ title: 'today row', created_at: '2026-03-02T18:00:00Z' });
    const yesterday = item({ id: B, title: 'yesterday row', created_at: '2026-03-01T18:00:00Z', read: true });
    const fetch = router({
      'GET /api/notifications': () => http(200, collection([today, yesterday], { unread_total: 1 })),
      ['GET /api/notifications/' + A]: () => http(200, { protocol_version: 1, item: today, unread_total: 1 }),
      ['POST /api/notifications/' + A + '/view']: () => http(200, { protocol_version: 1, item: today, unread_total: 1 }),
    });
    const backs = [];
    const page = await boot({
      fetch,
      width: 720,
      now: new Date('2026-03-02T20:00:00'),
      history: {
        push(path) { backs.push('push:' + path); page.location.pathname = path; },
        replace(path) { backs.push('replace:' + path); },
        back() { backs.push('back'); },
      },
    });
    assert.strictEqual(viewCalls(fetch).length, 0);
    assert.strictEqual(page.ctl.openId(), null);
    assert.strictEqual(page.doc.querySelector('.notices-list').hidden, false);
    assert.strictEqual(page.doc.querySelector('.notices-detail').hidden, false);
    assert.ok(page.doc.querySelector('[data-notice-state="placeholder"] .notices-title'));
    assert.strictEqual(page.doc.querySelector('[data-action="back"]'), null);
    assert.deepStrictEqual(page.doc.querySelectorAll('h2').map((node) => node.textContent), [
      'journal.window.notifications.group.today',
      'journal.window.notifications.group.yesterday',
    ]);
    assert.strictEqual(rows(page.doc)[0].getAttribute('data-unread'), 'true');
    assert.strictEqual(rows(page.doc)[1].getAttribute('data-unread'), 'false');
    const css = fs.readFileSync(path.join(assets, 'notifications/workspace.html'), 'utf8');
    assert.ok(css.includes('font-weight: 650'));
    assert.ok(css.includes('.notices-row .notices-title { font-weight: 400; }'));
    assert.ok(!css.includes('font-weight: 700'));
    assert.ok(css.includes('text-decoration: none'));
    assert.ok(!css.includes('text-decoration: underline'));
    assert.ok(css.includes('.notices-message:focus-visible'));
    page.root.clientWidth = 390;
    page.ctl.paint();
    fire(rows(page.doc)[0], 'click');
    await new Promise((resolve) => setTimeout(resolve, 20));
    assert.strictEqual(page.doc.querySelector('.notices-list').hidden, true);
    assert.strictEqual(page.doc.querySelectorAll('[data-action="back"]').length, 1);
    fire(page.doc.querySelector('[data-action="back"]'), 'click');
    assert.ok(backs.includes('push:/app/notifications/'));
    assert.ok(!backs.includes('back'));
    assert.strictEqual(page.ctl.openId(), null);
    assert.strictEqual(page.doc.activeElement.getAttribute('data-id'), A);
    const coldBacks = [];
    const coldLocation = { pathname: '/app/notifications/' + A, hash: '' };
    const cold = await boot({
      fetch,
      width: 390,
      now: new Date('2026-03-02T20:00:00'),
      location: coldLocation,
      history: {
        push(path) { coldBacks.push('push:' + path); coldLocation.pathname = path; },
        replace(path) { coldBacks.push('replace:' + path); coldLocation.pathname = path; },
        back() { coldBacks.push('back'); },
      },
    });
    assert.deepStrictEqual(coldBacks, ['replace:/app/notifications/', 'push:/app/notifications/' + A]);
    coldLocation.pathname = '/app/notifications/';
    await cold.ctl.syncPath();
    assert.strictEqual(cold.ctl.openId(), null);
    assert.strictEqual(cold.doc.activeElement.getAttribute('data-notice-focus'), 'row-' + A);
    assert.ok(!coldBacks.includes('back'));
  });

  await test('undo keeps the joined attention when a newer read arrives', async () => {
    let stored = item({ read: false, revision: 4, attention_revision: 7 });
    let arrived = null;
    const fetch = router({
      'GET /api/notifications': () => http(200, collection(arrived ? [stored, arrived] : [stored], {
        unread_total: 9,
        generation: 'g1',
        revision: arrived ? 100 : 40,
      })),
      ['POST /api/notifications/' + A + '/read']: (call) => {
        if (call.body.read === true) {
          if (call.body.revision !== 4 || call.body.attention_revision !== 7) {
            return http(200, {
              protocol_version: 1,
              revision: 99,
              generation: 'g1',
              item: item({ read: true, revision: 4, attention_revision: 99 }),
              unread_total: 9,
            });
          }
          stored = item({ read: true, revision: 4, attention_revision: 8 });
          return http(200, {
            protocol_version: 1,
            revision: 99,
            generation: 'g1',
            item: stored,
            unread_total: 9,
          });
        }
        if (call.body.attention_revision === 10) {
          return http(200, {
            protocol_version: 1,
            revision: 100,
            item: item({ read: false, revision: 4, attention_revision: 11 }),
            unread_total: 9,
          });
        }
        return http(409, { protocol_version: 1 });
      },
    });
    const page = await boot({ fetch, width: 800, now: new Date('2026-03-02T20:00:00') });
    fire(page.doc.querySelector('[data-action="mark-shown"]'), 'click');
    await new Promise((resolve) => setTimeout(resolve, 30));
    const reads = () => fetch.calls.filter((call) => call.method === 'POST' && call.url.endsWith('/read'));
    assert.strictEqual(reads().length, 1);
    assert.strictEqual(reads()[0].body.read, true);
    assert.strictEqual(reads()[0].body.revision, 4);
    assert.strictEqual(reads()[0].body.attention_revision, 7);
    assert.strictEqual(reads()[0].body.generation, 'g1');
    assert.strictEqual(reads()[0].body.protocol_version, 1);
    assert.strictEqual(reads()[0].body.operation_id.length, 32);
    assert.strictEqual(page.doc.querySelector('[data-notice-undo]').getAttribute('data-undo-count'), '1');
    arrived = item({ id: B, title: 'arrived', read: false, revision: 2, attention_revision: 3 });
    stored = item({ read: true, revision: 4, attention_revision: 10 });
    await page.ctl.onChanged({ tract: 'notifications', event: 'changed', generation: 'g1', revision: 100 });
    assert.strictEqual(page.ctl.items().find((row) => row.id === A).read, true);
    assert.strictEqual(page.ctl.items().find((row) => row.id === A).attention_revision, 10);
    fire(page.doc.querySelector('[data-action="filter"]'), 'click');
    await new Promise((resolve) => setTimeout(resolve, 20));
    fire(page.doc.querySelector('[data-action="filter-all"]'), 'click');
    await new Promise((resolve) => setTimeout(resolve, 20));
    const beforeUndo = reads().length;
    fire(page.doc.querySelector('[data-notice-undo] [data-action="undo"]'), 'click');
    await new Promise((resolve) => setTimeout(resolve, 30));
    const undoReads = reads().slice(beforeUndo);
    assert.strictEqual(undoReads.length, 1);
    assert.strictEqual(undoReads[0].body.read, false);
    assert.strictEqual(undoReads[0].body.revision, 4);
    assert.strictEqual(undoReads[0].body.attention_revision, 8);
    assert.ok(!reads().some((call) => call.body.attention_revision === 10));
    assert.ok(!reads().some((call) => call.url.endsWith('/' + B + '/read')));
    assert.strictEqual(page.ctl.items().find((row) => row.id === A).read, true);
    assert.strictEqual(page.ctl.items().find((row) => row.id === A).attention_revision, 10);
    const posted = await SolNotice.postNoticeWrite({
      fetch: async (url, opts) => ({
        status: 200,
        json: async () => ({ echoed: JSON.parse(opts.body), url }),
      }),
      id: A,
      op: 'read',
      read: true,
      generation: 'g1',
      revision: 4,
      attention_revision: 7,
    });
    assert.strictEqual(posted.status, 200);
    assert.strictEqual(posted.body.echoed.revision, 4);
    assert.strictEqual(posted.body.echoed.attention_revision, 7);
    assert.strictEqual(posted.body.echoed.read, true);
    assert.ok(fs.readFileSync(path.join(assets, 'notifications/notifications.js'), 'utf8').includes('notice.postNoticeWrite'));
  });

  await test('remove asks, cancel writes nothing, and a resolved row has no warning', async () => {
    const active = item({ state: 'active' });
    const resolved = item({ id: B, state: 'resolved', title: 'done' });
    const fetch = router({
      'GET /api/notifications': () => http(200, collection([active, resolved])),
      ['GET /api/notifications/' + A]: () => http(200, { protocol_version: 1, item: active, unread_total: 2 }),
      ['GET /api/notifications/' + B]: () => http(200, { protocol_version: 1, item: resolved, unread_total: 1 }),
      ['POST /api/notifications/' + A + '/view']: () => http(200, { protocol_version: 1, item: active, unread_total: 2 }),
      ['POST /api/notifications/' + B + '/view']: () => http(200, { protocol_version: 1, item: resolved, unread_total: 1 }),
      ['DELETE /api/notifications/' + A]: (call) => {
        assert.strictEqual(call.body.revision, 4);
        assert.strictEqual(call.body.attention_revision, 7);
        return http(200, { protocol_version: 1 });
      },
    });
    const page = await boot({ fetch, path: '/app/notifications/' + A, width: 800 });
    assert.strictEqual(fetch.calls.filter((call) => call.method === 'DELETE').length, 0);
    fire(page.doc.querySelector('[data-action="remove-ask"]'), 'click');
    assert.ok(page.doc.querySelector('[data-notice-confirm="remove"]'));
    assert.ok(page.doc.querySelector('[data-notice-warning="active"]'));
    fire(page.doc.querySelector('[data-action="remove-cancel"]'), 'click');
    assert.strictEqual(page.doc.querySelector('[data-notice-confirm="remove"]'), null);
    assert.strictEqual(fetch.calls.filter((call) => call.method === 'DELETE').length, 0);
    fire(page.doc.querySelector('[data-action="remove-ask"]'), 'click');
    fire(page.doc.querySelector('[data-action="remove"]'), 'click');
    await new Promise((resolve) => setTimeout(resolve, 20));
    assert.strictEqual(fetch.calls.filter((call) => call.method === 'DELETE').length, 1);
    fire(rows(page.doc).find((row) => row.getAttribute('data-id') === B), 'click');
    await new Promise((resolve) => setTimeout(resolve, 20));
    assert.strictEqual(page.doc.querySelector('[data-notice-warning="active"]'), null);
    assert.strictEqual(page.doc.querySelector('.notices-remove-note'), null);
  });

  await test('the status door fetches only while shown and keeps a failed count digit-free', async () => {
    async function door(body, failing) {
      const doc = createDocument();
      const pane = doc.createElement('section');
      pane.id = 'status-pane';
      pane.hidden = true;
      const slot = doc.createElement('span');
      slot.id = 'notice-history-count';
      const historyNode = doc.createElement('div');
      historyNode.id = 'notification-history';
      doc.body.appendChild(pane);
      pane.appendChild(slot);
      doc.body.appendChild(historyNode);
      let calls = 0;
      const bound = SolNotice.bindStatusDoor({
        document: doc,
        fetch: async () => {
          calls += 1;
          if (failing) throw new Error('down');
          return { status: 200, json: async () => body };
        },
      });
      assert.strictEqual(calls, 0);
      pane.hidden = false;
      bound.sync();
      await new Promise((resolve) => setTimeout(resolve, 20));
      return { calls, text: slot.textContent };
    }
    const zero = await door({ protocol_version: 1, unread_total: 0, items: [], total: 0, cursor: null }, false);
    assert.strictEqual(zero.calls, 1);
    assert.strictEqual(zero.text, 'journal.window.notifications.door.zero');
    assert.ok(!/\d/.test(ftlValues.get('journal.window.notifications.door.zero')));
    const counted = await door({ protocol_version: 1, unread_total: 3, items: [], total: 3, cursor: null }, false);
    assert.strictEqual(counted.calls, 1);
    assert.strictEqual(counted.text, 'journal.window.notifications.door.count');
    const missing = await door({ protocol_version: 1 }, false);
    assert.strictEqual(missing.calls, 1);
    assert.strictEqual(missing.text, 'journal.window.notifications.door.unknown');
    assert.ok(!/\d/.test(ftlValues.get('journal.window.notifications.door.unknown')));
    const failed = await door(null, true);
    assert.strictEqual(failed.calls, 1);
    assert.strictEqual(failed.text, 'journal.window.notifications.door.unknown');
    const shell = fs.readFileSync(path.join(assets, 'static/shell.html'), 'utf8');
    assert.ok(shell.indexOf('id="notice-history-link"') < shell.indexOf('id="notice-history-count"'));
    assert.ok(shell.indexOf('id="notice-history-count"') < shell.indexOf('id="notification-history"'));
  });

  await test('settings puts notifications under overview, keeps retry on empty/failed devices, and binds on notice-ready', async () => {
    const settings = fs.readFileSync(path.join(repo, 'core/crates/solstone-core-settings-web/assets/workspace.html'), 'utf8');
    const mobile = settings.slice(settings.indexOf('id="navSelect"'), settings.indexOf('id="settingsNav"'));
    assert.ok(mobile.indexOf('value="guide"') < mobile.indexOf('value="notices"'));
    assert.ok(mobile.indexOf('{{journal.window.settings.group.label.overview}}') < mobile.indexOf('value="notices"'));
    assert.ok(!mobile.includes('group.label.notices'));
    assert.ok(settings.indexOf('id="tab-guide"') < settings.indexOf('id="tab-notices"'));
    assert.ok(settings.indexOf('id="tab-notices"') < settings.indexOf('id="tab-about"'));
    const section = settings.slice(settings.indexOf('id="section-notices"'), settings.indexOf('id="section-about"'));
    assert.ok(section.indexOf('data-notice-card="history"') < section.indexOf('data-notice-card="browser"'));
    assert.ok(section.indexOf('data-notice-card="browser"') < section.indexOf('data-notice-card="devices"'));
    assert.ok(!section.toLowerCase().includes('pause'));
    assert.ok(settings.includes("ctx.on(window, 'solstone:notice-ready'"));
    assert.ok(settings.includes('ensureNoticeSettings()?.load()'));
    assert.ok(settings.includes('settingsFetch(url, options)'));
    const doc = createDocument();
    const button = doc.createElement('button');
    button.id = 'notice-permission';
    const copy = doc.createElement('p');
    copy.id = 'notice-browser-copy';
    const devices = doc.createElement('div');
    devices.id = 'notice-devices';
    const retry = doc.createElement('button');
    retry.id = 'notice-devices-retry';
    retry.hidden = true;
    doc.body.appendChild(button);
    doc.body.appendChild(copy);
    doc.body.appendChild(devices);
    doc.body.appendChild(retry);
    let mode = 'empty';
    const bound = SolNotice.bindNotices({
      document: doc,
      fetch: async (url) => {
        if (String(url).includes('/api/push/paired-alerts')) return { ok: false, status: 404, json: async () => ({}) };
        if (mode === 'http-fail') return { ok: false, status: 500, json: async () => ({}) };
        if (mode === 'malformed') return { ok: true, status: 200, json: async () => ({ devices: [] }) };
        if (mode === 'populated') {
          return { ok: true, status: 200, json: async () => ({ items: [{ platform: 'iOS', registered_at: 'Monday' }], total: 1, cursor: null }) };
        }
        return { ok: true, status: 200, json: async () => ({ items: [], total: 0, cursor: null }) };
      },
      permission: () => 'granted',
      embedded: () => false,
    });
    bound.label();
    assert.strictEqual(copy.textContent, 'journal.window.notifications.settings.browser.granted');
    assert.strictEqual(button.textContent, 'journal.window.notifications.permission.allowed');
    for (const id of [
      'journal.window.notifications.settings.browser.default',
      'journal.window.notifications.settings.browser.granted',
      'journal.window.notifications.settings.browser.denied',
      'journal.window.notifications.settings.browser.embedded',
      'journal.window.notifications.settings.browser.unsupported',
      'journal.window.notifications.permission.allowed',
      'journal.window.notifications.permission.blocked',
      'journal.window.notifications.settings.browser.turn.on',
    ]) {
      const value = (ftlValues.get(id) || '').toLowerCase();
      assert.ok(!value.includes('this tab'), id);
      assert.ok(!value.includes('another tab'), id);
      assert.ok(!value.includes('pause'), id);
      assert.ok(!value.includes('test'), id);
      assert.ok(!value.includes('turn off'), id);
    }
    mode = 'empty';
    await bound.load();
    assert.strictEqual(devices.querySelector('[data-notice-devices]').getAttribute('data-notice-devices'), 'empty');
    assert.strictEqual(retry.hidden, false, 'empty device state keeps retry');
    mode = 'malformed';
    await bound.load();
    assert.strictEqual(devices.querySelector('[data-notice-devices]').getAttribute('data-notice-devices'), 'failed');
    assert.strictEqual(retry.hidden, false, 'malformed 200 device payload keeps retry');
    mode = 'http-fail';
    await bound.load();
    assert.strictEqual(devices.querySelector('[data-notice-devices]').getAttribute('data-notice-devices'), 'failed');
    assert.strictEqual(retry.hidden, false, 'HTTP 500 device failure keeps retry');
    mode = 'populated';
    await bound.load();
    assert.ok(devices.querySelector('li'));
    assert.strictEqual(retry.hidden, true, 'populated device list hides retry');
  });

  await test('highlight opens only one exact network or agents row', async () => {
    const hex = A;
    assert.deepStrictEqual(SolNotice.parseTarget('/app/network?highlight=' + hex), { kind: 'network', path: '/app/network', highlight: hex });
    assert.deepStrictEqual(SolNotice.parseTarget('/app/agents?highlight=' + hex).kind, 'agents');
    assert.strictEqual(SolNotice.parseTarget('/app/network?highlight=' + hex + '&extra=1'), null);
    assert.strictEqual(SolNotice.parseTarget('/app/network?highlight=' + hex.toUpperCase()), null);
    assert.strictEqual(SolNotice.parseTarget('/app/network?highlight=' + hex.slice(0, 31)), null);
    assert.strictEqual(SolNotice.parseTarget('/app/network?highlight=' + hex + '#storage'), null);
    assert.strictEqual(SolNotice.parseTarget('/app/access/' + hex), null);
    assert.strictEqual(SolNotice.parseTarget('/app/backup'), null);
    assert.strictEqual(SolNotice.parseTarget('/app/home'), null);
    assert.ok(SolNotice.parseTarget('/app/home/week/20260302'));
    const bag = memory();
    const doc = createDocument();
    const location = { pathname: '/app/network', hash: '', search: '?highlight=' + hex };
    let calls = 0;
    const fetch = async () => {
      calls += 1;
      return { status: 200, ok: true, json: async () => ({ protocol_version: 1, item: item({ read: true }), unread_total: 0 }) };
    };
    const ctx = SolNotice.create({ document: doc, location, fetch, storage: { store: bag.store, durable: true }, global: {} });
    ctx.setIntent({ id: A, intent: OP, target: '/app/network?highlight=' + hex, generation: 'g1', revision: 4, attention_revision: 7 });
    await ctx.scan();
    assert.strictEqual(calls, 0);
    doc.body.innerHTML = '<p data-notice-highlight="' + hex + '"></p><p data-notice-highlight="' + hex + '"></p>';
    await ctx.scan();
    assert.strictEqual(calls, 0);
    doc.body.innerHTML = '<section data-read-state="unavailable"><p data-notice-highlight="' + hex + '"></p></section>';
    await ctx.scan();
    assert.strictEqual(calls, 0);
    doc.body.innerHTML = '<p data-notice-highlight="' + hex + '" hidden></p>';
    await ctx.scan();
    assert.strictEqual(calls, 0);
    doc.body.innerHTML = '<p data-notice-highlight="' + hex + '"></p>';
    await ctx.scan();
    assert.strictEqual(calls, 1);
  });

  await test('the visible id follows the open message and selection still needs a host intent', async () => {
    const fetch = router({
      'GET /api/notifications': () => http(200, collection([item()])),
      ['GET /api/notifications/' + A]: () => http(200, { protocol_version: 1, item: item(), unread_total: 1 }),
      ['POST /api/notifications/' + A + '/view']: () => http(200, { protocol_version: 1, item: item({ read: true }), unread_total: 0 }),
    });
    const page = await boot({ fetch, width: 800 });
    assert.strictEqual(page.page.__solstoneVisibleNoticeId(), null);
    const before = fetch.calls.length;
    fire(rows(page.doc)[0], 'click');
    await new Promise((resolve) => setTimeout(resolve, 20));
    assert.strictEqual(page.page.__solstoneVisibleNoticeId(), A);
    assert.strictEqual(page.page.__solstoneNoticeSelection, null);
    const after = fetch.calls.length;
    assert.strictEqual(page.page.__solstoneVisibleNoticeId(), A);
    assert.strictEqual(fetch.calls.length, after);
    page.doc.hidden = true;
    assert.strictEqual(page.page.__solstoneVisibleNoticeId(), null);
    page.doc.hidden = false;
    assert.strictEqual(page.page.__solstoneVisibleNoticeId(), A);
    page.doc.documentElement.setAttribute('data-dashboard-covered', '');
    assert.strictEqual(page.page.__solstoneVisibleNoticeId(), null);
    assert.strictEqual(fetch.calls.length, before + 1);
    const disposers = [];
    const ctx = { on() {}, onDispose(fn) { disposers.push(fn); }, listen() {}, onConnectionState() {} };
    const hosted = await boot({
      fetch,
      path: '/app/notifications/' + A,
      width: 800,
      ctx,
      page: { addEventListener() {}, __solstoneNoticeHost: { v: 1, visible: true, id: A, intent: OP } },
    });
    assert.strictEqual(hosted.page.__solstoneVisibleNoticeId(), A);
    assert.strictEqual(hosted.page.__solstoneNoticeSelection.id, A);
    disposers.forEach((fn) => fn());
    assert.strictEqual(hosted.page.__solstoneVisibleNoticeId(), null);
  });

  await test('a detail address is not a visible item, and a null host intent still is', async () => {
    let release;
    const gate = new Promise((resolve) => { release = resolve; });
    const waiting = router({
      'GET /api/notifications': () => http(200, collection([item()])),
      ['GET /api/notifications/' + A]: async () => {
        await gate;
        return http(500, {});
      },
    });
    const loading = await boot({
      fetch: waiting,
      path: '/app/notifications/' + A,
      ready: false,
    });
    await new Promise((resolve) => setTimeout(resolve, 20));
    assert.strictEqual(loading.location.pathname, '/app/notifications/' + A);
    assert.strictEqual(loading.page.__solstoneVisibleNoticeId(), null);
    assert.strictEqual(loading.page.__solstoneNoticeSelection, null);
    const during = waiting.calls.length;
    assert.strictEqual(loading.page.__solstoneVisibleNoticeId(), null);
    assert.strictEqual(waiting.calls.length, during);
    release();
    await loading.ctl.ready;
    assert.ok(loading.doc.querySelector('[data-notice-state="failed"]'));
    assert.strictEqual(loading.page.__solstoneVisibleNoticeId(), null);
    assert.strictEqual(viewPosts(waiting), 0);

    const fetch = router(historyRoutes());
    const page = await boot({
      fetch,
      path: '/app/notifications/' + A,
      page: noticePage({ solstoneJournalHost: {} }),
    });
    assert.strictEqual(page.location.pathname, '/app/notifications/' + A);
    assert.ok(page.doc.querySelector('.notices-message'));
    assert.strictEqual(page.page.__solstoneVisibleNoticeId(), null);
    assert.strictEqual(page.page.__solstoneNoticeSelection, null);
    assert.strictEqual(viewPosts(fetch), 0);
    const before = fetch.calls.length;
    assert.strictEqual(page.page.__solstoneVisibleNoticeId(), null);
    assert.strictEqual(fetch.calls.length, before);
    await page.ctl.setHost({ v: 1, visible: true, intent: null });
    assert.strictEqual(page.page.__solstoneVisibleNoticeId(), A);
    assert.strictEqual(page.page.__solstoneNoticeSelection, null);
    assert.strictEqual(viewPosts(fetch), 1);
    await page.ctl.setHost({ v: 1, visible: true, intent: null });
    assert.strictEqual(viewPosts(fetch), 1);
  });

  await test('a failed write can retry the same versions, and a remote read stays marked', async () => {
    let fail = true;
    const seen = [];
    let listed = item({ read: false });
    let listRev = 5;
    const fetch = router({
      'GET /api/notifications': () => http(200, collection([listed], { revision: listRev, generation: 'g1' })),
      ['GET /api/notifications/' + A]: () => http(200, { protocol_version: 1, item: listed, unread_total: listed.read ? 0 : 1 }),
      ['POST /api/notifications/' + A + '/view']: () => http(200, { protocol_version: 1, item: listed, unread_total: 1 }),
      ['POST /api/notifications/' + A + '/read']: (call) => {
        seen.push(call.body);
        if (fail) return 'throw';
        if (call.body && call.body.read === false) return http(403, {});
        listed = item({ read: true, revision: 4, attention_revision: 8 });
        return http(200, { protocol_version: 1, item: listed, unread_total: 0, generation: 'g1', revision: 8 });
      },
    });
    const page = await boot({ fetch, path: '/app/notifications/' + A, width: 400 });
    assert.strictEqual(page.doc.querySelector('[data-action="unlock"]'), null);
    fire(page.doc.querySelector('[data-action="read"]'), 'click');
    await new Promise((resolve) => setTimeout(resolve, 20));
    fail = false;
    fire(page.doc.querySelector('[data-action="read"]'), 'click');
    await new Promise((resolve) => setTimeout(resolve, 20));
    assert.strictEqual(seen.length, 2);
    assert.strictEqual(seen[0].operation_id, seen[1].operation_id);
    assert.strictEqual(seen[1].revision, 4);
    assert.strictEqual(seen[1].attention_revision, 7);
    assert.strictEqual(page.doc.querySelector('[data-notice-undo]'), null);
    listed = item({ read: false, revision: 4, attention_revision: 9 });
    listRev = 9;
    await page.ctl.onChanged({ tract: 'notifications', event: 'changed', generation: 'g1', revision: 9 });
    assert.strictEqual(page.doc.querySelector('[data-notice-remote]').getAttribute('data-notice-remote'), 'sync');
    assert.strictEqual(page.ctl.items().find((row) => row.id === A).read, false);
    const locked = await boot({
      fetch: router({ 'GET /api/notifications': () => http(401, {}) }),
    });
    assert.strictEqual(locked.doc.querySelector('[data-action="unlock"]'), null);
    assert.ok(!locked.doc.querySelector('.notices-list').textContent.toLowerCase().includes('unlock'));
  });

  await test('producer pages open on the exact stored path once that page is showing', async () => {
    const hex = A;
    assert.deepStrictEqual(SolNotice.parseTarget('/app/backup/'), { kind: 'backup', path: '/app/backup' });
    assert.deepStrictEqual(SolNotice.parseTarget('/app/home/'), { kind: 'home', path: '/app/home' });
    assert.deepStrictEqual(SolNotice.parseTarget('/app/thinking'), { kind: 'thinking', path: '/app/thinking' });
    assert.deepStrictEqual(SolNotice.parseTarget('/app/network'), { kind: 'network', path: '/app/network' });
    assert.deepStrictEqual(SolNotice.parseTarget('/app/agents'), { kind: 'agents', path: '/app/agents' });
    [
      '/app/backup',
      '/app/backup/?',
      '/app/backup/#key',
      '/app/backup/extra',
      '/app/home',
      '/app/home/?x=1',
      '/app/thinking/',
      '/app/thinking?x=1',
      '/app/network/',
      '/app/agents/',
      '/app/access/' + hex,
      'https://example.test/app/backup/',
    ].forEach((target) => assert.strictEqual(SolNotice.parseTarget(target), null, target));

    async function seen(location, target, html) {
      const bag = memory();
      const doc = createDocument();
      let calls = 0;
      const fetch = async () => {
        calls += 1;
        return { status: 200, ok: true, json: async () => ({ protocol_version: 1, item: item({ read: true }), unread_total: 0 }) };
      };
      const ctx = SolNotice.create({ document: doc, location, fetch, storage: { store: bag.store, durable: true }, global: {} });
      ctx.setIntent({ id: A, intent: OP, target, generation: 'g1', revision: 4, attention_revision: 7 });
      doc.body.innerHTML = html;
      const result = await ctx.scan();
      return { calls, result, intent: ctx.intent() };
    }

    const waiting = await seen(
      { pathname: '/app/backup/', hash: '', search: '' },
      '/app/backup/',
      '<section data-backup-root><p data-backup-loading></p></section>',
    );
    assert.strictEqual(waiting.calls, 0);
    assert.strictEqual(waiting.result.waiting, true);
    const backup = await seen(
      { pathname: '/app/backup/', hash: '#key', search: '' },
      '/app/backup/',
      '<section data-backup-root><p data-backup-loading hidden></p></section>',
    );
    assert.strictEqual(backup.calls, 1);
    const backupError = await seen(
      { pathname: '/app/backup/', hash: '', search: '' },
      '/app/backup/',
      '<section data-backup-root><div class="surface-state surface-state--error"></div><p data-backup-loading hidden></p></section>',
    );
    assert.strictEqual(backupError.calls, 0);
    const left = await seen(
      { pathname: '/app/export/', hash: '', search: '' },
      '/app/backup/',
      '<section data-backup-root><p data-backup-loading hidden></p></section>',
    );
    assert.strictEqual(left.calls, 0);
    assert.strictEqual(left.intent, null);

    const thinkingWait = await seen(
      { pathname: '/app/thinking/', hash: '', search: '' },
      '/app/thinking',
      '<div id="thinkingApp" hidden></div>',
    );
    assert.strictEqual(thinkingWait.calls, 0);
    const thinking = await seen(
      { pathname: '/app/thinking/', hash: '', search: '' },
      '/app/thinking',
      '<div id="thinkingApp"></div>',
    );
    assert.strictEqual(thinking.calls, 1);

    const homeWait = await seen(
      { pathname: '/app/home/', hash: '', search: '' },
      '/app/home/',
      '<section id="security-banner" hidden></section>',
    );
    assert.strictEqual(homeWait.calls, 0);
    const homeEmpty = await seen(
      { pathname: '/app/home/', hash: '', search: '' },
      '/app/home/',
      '<section id="security-banner"></section>',
    );
    assert.strictEqual(homeEmpty.calls, 0);
    const home = await seen(
      { pathname: '/app/home/', hash: '', search: '' },
      '/app/home/',
      '<section id="security-banner"><p>ready</p></section>',
    );
    assert.strictEqual(home.calls, 1);
    const weekPath = await seen(
      { pathname: '/app/home/week/20260302', hash: '', search: '' },
      '/app/home/',
      '<section id="security-banner"><p>ready</p></section>',
    );
    assert.strictEqual(weekPath.calls, 0);
    assert.strictEqual(weekPath.intent, null);

    const networkWait = await seen(
      { pathname: '/app/network/', hash: '', search: '' },
      '/app/network',
      '<div id="link-dashboard-content" hidden></div>',
    );
    assert.strictEqual(networkWait.calls, 0);
    const network = await seen(
      { pathname: '/app/network/', hash: '', search: '' },
      '/app/network',
      '<div id="link-dashboard-content"></div>',
    );
    assert.strictEqual(network.calls, 1);
    const networkQuery = await seen(
      { pathname: '/app/network', hash: '', search: '?highlight=' + hex },
      '/app/network',
      '<div id="link-dashboard-content"></div>',
    );
    assert.strictEqual(networkQuery.calls, 0);
    assert.strictEqual(networkQuery.intent, null);

    const agentsWait = await seen(
      { pathname: '/app/agents/', hash: '', search: '' },
      '/app/agents',
      '<div id="agents-view"><p class="lead">loading</p></div>',
    );
    assert.strictEqual(agentsWait.calls, 0);
    const agentsError = await seen(
      { pathname: '/app/agents/', hash: '', search: '' },
      '/app/agents',
      '<div id="agents-view"><h1>agents</h1><p class="lead"><span class="error notice">could not open</span></p></div>',
    );
    assert.strictEqual(agentsError.calls, 0);
    const agents = await seen(
      { pathname: '/app/agents/', hash: '', search: '' },
      '/app/agents',
      '<div id="agents-view"><p class="brandlock"></p><h1>agents</h1><section class="lanes"></section></div>',
    );
    assert.strictEqual(agents.calls, 1);

    const labels = [
      ['/app/settings#storage', 'journal.window.notifications.open.storage'],
      ['/app/health#registeredClientsCard', 'journal.window.notifications.open.status'],
      ['/app/network?highlight=' + hex, 'journal.window.notifications.open.device'],
      ['/app/network', 'journal.window.notifications.open.network'],
      ['/app/agents?highlight=' + hex, 'journal.window.notifications.open.agents'],
      ['/app/agents', 'journal.window.notifications.open.agents'],
      ['/app/thinking', 'journal.window.notifications.open.thinking'],
      ['/app/backup/', 'journal.window.notifications.open.backup'],
      ['/app/home/', 'journal.window.notifications.open'],
    ];
    for (const pair of labels) {
      const target = pair[0];
      const label = pair[1];
      const row = item({ target, kind: 'note' });
      const fetch = router({
        'GET /api/notifications': () => http(200, collection([row])),
        ['GET /api/notifications/' + A]: () => http(200, { protocol_version: 1, item: row, unread_total: 1 }),
        ['POST /api/notifications/' + A + '/view']: () => http(200, { protocol_version: 1, item: Object.assign({}, row, { read: true }), unread_total: 0 }),
      });
      const page = await boot({ fetch });
      fire(rows(page.doc)[0], 'click');
      await new Promise((resolve) => setTimeout(resolve, 0));
      const link = page.doc.querySelector('[data-action="open"]');
      assert.ok(link, target);
      assert.strictEqual(link.getAttribute('href'), target, target);
      assert.strictEqual(link.textContent, label, target);
    }
    const denied = item({ target: '/app/access/' + hex, kind: 'access' });
    const deniedFetch = router({
      'GET /api/notifications': () => http(200, collection([denied])),
      ['GET /api/notifications/' + A]: () => http(200, { protocol_version: 1, item: denied, unread_total: 1 }),
      ['POST /api/notifications/' + A + '/view']: () => http(200, { protocol_version: 1, item: Object.assign({}, denied, { read: true }), unread_total: 0 }),
    });
    const deniedPage = await boot({ fetch: deniedFetch });
    fire(rows(deniedPage.doc)[0], 'click');
    await new Promise((resolve) => setTimeout(resolve, 0));
    assert.strictEqual(deniedPage.doc.querySelector('[data-action="open"]'), null);
  });

  await test('double tapping mark-shown or undo keeps one batch write and preserves undo', async () => {
    for (const taps of [1, 2]) {
      const writes = [];
      const fetch = router({
        'GET /api/notifications': () => http(200, collection([item({ kind: 'storage' })])),
        ['POST /api/notifications/' + A + '/read']: (call) => new Promise((resolve) => writes.push({ call, resolve })),
      });
      const page = await boot({ fetch });
      const tap = () => page.doc.querySelector('[data-action="mark-shown"]');
      const undo = () => page.doc.querySelector('[data-action="undo"]');
      const flush = () => new Promise((resolve) => setImmediate(resolve));
      assert.ok(tap());
      for (let i = 0; i < taps; i += 1) fire(tap(), 'click');
      await flush();
      assert.strictEqual(writes.length, 1);
      const changed = item({ kind: 'storage', read: true, attention_revision: 8 });
      writes[0].resolve(http(200, { protocol_version: 1, generation: 'g1', revision: 6, item: changed, unread_total: 0 }));
      await flush();
      assert.ok(undo());
      assert.strictEqual(writes.length, 1);
      for (let i = 0; i < taps; i += 1) if (undo()) fire(undo(), 'click');
      await flush();
      assert.strictEqual(writes.length, 2);
      assert.strictEqual(writes[1].call.body.attention_revision, 8);
      assert.strictEqual(writes[1].call.body.read, false);
      writes[1].resolve(http(200, { protocol_version: 1, generation: 'g1', revision: 7, item: item({ kind: 'storage', attention_revision: 9 }), unread_total: 1 }));
      await flush();
      assert.strictEqual(page.ctl.items()[0].read, false);
    }
  });

  await test('the all and unread filters stay selected without toggling and carry selected styles', async () => {
    const css = fs.readFileSync(path.join(assets, 'notifications/workspace.html'), 'utf8');
    assert.ok(css.includes('.notices-filter[aria-pressed="true"]'));
    assert.ok(css.includes('var(--orange-wash)'));
    assert.ok(css.includes('var(--orange-ink)'));
    const unreadRow = item({ id: A, read: false });
    const readRow = item({ id: B, read: true, title: 'already read' });
    const fetch = router({
      'GET /api/notifications': (call) => http(200, collection(
        call.url.includes('unread=1') ? [unreadRow] : [unreadRow, readRow],
        { unread_total: 1 },
      )),
    });
    const page = await boot({ fetch });
    const allBtn = () => page.doc.querySelector('[data-action="filter-all"]');
    const unreadBtn = () => page.doc.querySelector('[data-action="filter"]');
    assert.strictEqual(allBtn().getAttribute('aria-pressed'), 'true');
    assert.strictEqual(unreadBtn().getAttribute('aria-pressed'), 'false');
    assert.strictEqual(rows(page.doc).length, 2);
    fire(unreadBtn(), 'click');
    await new Promise((resolve) => setTimeout(resolve, 20));
    assert.strictEqual(allBtn().getAttribute('aria-pressed'), 'false');
    assert.strictEqual(unreadBtn().getAttribute('aria-pressed'), 'true');
    assert.strictEqual(rows(page.doc).length, 1);
    fire(unreadBtn(), 'click');
    await new Promise((resolve) => setTimeout(resolve, 20));
    assert.strictEqual(allBtn().getAttribute('aria-pressed'), 'false');
    assert.strictEqual(unreadBtn().getAttribute('aria-pressed'), 'true');
    assert.strictEqual(rows(page.doc).length, 1);
    assert.ok(fetch.calls[fetch.calls.length - 1].url.includes('unread=1'));
    fire(allBtn(), 'click');
    await new Promise((resolve) => setTimeout(resolve, 20));
    assert.strictEqual(allBtn().getAttribute('aria-pressed'), 'true');
    assert.strictEqual(unreadBtn().getAttribute('aria-pressed'), 'false');
    assert.strictEqual(rows(page.doc).length, 2);
    assert.ok(!fetch.calls[fetch.calls.length - 1].url.includes('unread=1'));
  });

  await test('weekly controls use catalog strings, shared remove copy, and compact metadata and action rows', async () => {
    const src = fs.readFileSync(path.join(assets, 'notifications/notifications.js'), 'utf8');
    assert.strictEqual(src.includes('weekPhrase'), false);
    const row = item({ target: WEEK, body: 'december 6 through december 12.' });
    const fetch = router({
      'GET /api/notifications': () => http(200, collection([row])),
      ['GET /api/notifications/' + A]: () => http(200, { protocol_version: 1, item: row, unread_total: 1, generation: 'g1' }),
      'GET /app/home/api/week/20260302': () => http(200, weekBody('20260302')),
      ['POST /api/notifications/' + A + '/view']: () => http(200, { protocol_version: 1, item: item({ target: WEEK, body: row.body, read: true }), unread_total: 0 }),
    });
    const page = await boot({
      fetch,
      path: '/app/notifications/' + A,
      page: weekPage({ __solstoneNoticeHost: { v: 1, visible: true, id: A, intent: OP } }),
      width: 390,
    });
    const bar = page.doc.querySelector('.notices-message.notices-week-bar');
    assert.ok(bar);
    const meta = bar.querySelector('.notices-meta');
    assert.ok(meta);
    assert.strictEqual(meta.querySelector('.notices-kind').textContent, 'journal.window.health.status.weekly.reflection');
    assert.ok(meta.querySelector('.notices-time'));
    assert.ok(meta.querySelector('.notices-read'));
    assert.strictEqual(bar.querySelector('.notices-body').textContent, 'december 6 through december 12.');
    const actions = bar.querySelector('.notices-actions');
    assert.ok(actions);
    assert.strictEqual(actions.querySelector('[data-action="remove-ask"]').textContent, 'journal.window.notifications.remove.short');
    assert.strictEqual(actions.querySelector('[data-action="open-today"]').textContent, 'journal.window.notifications.week.open');
    assert.strictEqual(page.doc.querySelector('[data-action="back"]').textContent, 'journal.window.notifications.back');
    assert.strictEqual(bar.querySelector('h1'), null);
    assert.strictEqual(bar.querySelector('h2'), null);
    fire(actions.querySelector('[data-action="remove-ask"]'), 'click');
    const confirm = page.doc.querySelector('.notices-message.notices-week-bar [data-notice-confirm="remove"]');
    assert.ok(confirm);
    assert.ok(confirm.querySelector('.notices-actions'));
    assert.strictEqual(confirm.querySelector('[data-action="remove"]').textContent, 'journal.window.notifications.remove.confirm.ok');
    assert.strictEqual(confirm.querySelector('[data-action="remove-cancel"]').textContent, 'journal.window.notifications.remove.confirm.cancel');
    assert.strictEqual(confirm.querySelector('[data-notice-warning="active"]'), null);
  });

  await test('batch mark shown excludes attention mismatch, 409, 404, thrown fetch, and test rows from undo', async () => {
    const D = 'd'.repeat(32);
    const E = 'e'.repeat(32);
    const F = 'f'.repeat(32);
    const list = [
      item({ id: A, kind: 'storage', revision: 4, attention_revision: 7, read: false }),
      item({ id: B, kind: 'storage', revision: 4, attention_revision: 7, read: false }),
      item({ id: C, kind: 'storage', revision: 4, attention_revision: 7, read: false }),
      item({ id: D, kind: 'storage', revision: 4, attention_revision: 7, read: false }),
      item({ id: E, kind: 'storage', revision: 4, attention_revision: 7, read: false }),
      item({ id: F, kind: 'test', revision: 4, attention_revision: 7, read: false }),
    ];
    const readCalls = [];
    const fetch = router({
      'GET /api/notifications': () => http(200, collection(list, { unread_total: 5 })),
      ['POST /api/notifications/' + A + '/read']: (call) => {
        readCalls.push(call);
        return http(200, {
          protocol_version: 1,
          generation: 'g1',
          revision: call.body.read ? 8 : 9,
          item: item({ id: A, kind: 'storage', revision: 4, attention_revision: call.body.read ? 8 : 9, read: call.body.read }),
          unread_total: call.body.read ? 4 : 5,
        });
      },
      ['POST /api/notifications/' + B + '/read']: (call) => {
        readCalls.push(call);
        return http(200, {
          protocol_version: 1,
          generation: 'g1',
          revision: 9,
          item: item({ id: B, kind: 'storage', revision: 4, attention_revision: 9, read: true }),
          unread_total: 3,
        });
      },
      ['POST /api/notifications/' + C + '/read']: (call) => {
        readCalls.push(call);
        return http(409, { protocol_version: 1, error: 'conflict' });
      },
      ['POST /api/notifications/' + D + '/read']: (call) => {
        readCalls.push(call);
        return http(404, { protocol_version: 1, error: 'not_found' });
      },
      ['POST /api/notifications/' + E + '/read']: (call) => {
        readCalls.push(call);
        return 'throw';
      },
    });
    const page = await boot({ fetch });
    fire(page.doc.querySelector('[data-action="mark-shown"]'), 'click');
    await new Promise((resolve) => setTimeout(resolve, 30));
    assert.deepStrictEqual(
      readCalls.map((c) => c.url),
      [
        '/api/notifications/' + A + '/read',
        '/api/notifications/' + B + '/read',
        '/api/notifications/' + C + '/read',
        '/api/notifications/' + D + '/read',
        '/api/notifications/' + E + '/read',
      ],
    );
    assert.ok(page.doc.querySelector('[data-action="undo"]'));
    readCalls.length = 0;
    fire(page.doc.querySelector('[data-action="undo"]'), 'click');
    await new Promise((resolve) => setTimeout(resolve, 30));
    assert.strictEqual(readCalls.length, 1);
    assert.strictEqual(readCalls[0].url, '/api/notifications/' + A + '/read');
    assert.strictEqual(readCalls[0].body.read, false);
    assert.strictEqual(readCalls[0].body.attention_revision, 8);
  });

  await test('destination intent survives notifications-page mutations before pushState and clears off-target', async () => {
    const bag = memory();
    const doc = createDocument();
    doc.body.innerHTML = '<div data-backup-root><div data-backup-loading hidden></div></div>';
    const loc = { pathname: '/app/notifications/' + A, hash: '', search: '' };
    const posts = [];
    const ctx = SolNotice.create({
      document: doc,
      location: loc,
      storage: bag,
      fetch: async (url) => {
        posts.push(url);
        return { status: 200, ok: true, json: async () => ({ protocol_version: 1, item: item({ id: A, read: true }), unread_total: 0 }) };
      },
    });
    ctx.setIntent({
      id: A,
      intent: OP,
      target: '/app/backup/',
      generation: 'g1',
      revision: 4,
      attention_revision: 7,
    });
    doc.documentElement.setAttribute('data-dashboard-covered', '');
    const beforeLeave = await ctx.scan();
    assert.strictEqual(beforeLeave.posted, false);
    assert.strictEqual(beforeLeave.cleared, undefined);
    assert.ok(ctx.intent(), 'intent must survive pre-navigation mutations on /app/notifications/{id}');
    assert.strictEqual(posts.length, 0);

    doc.documentElement.removeAttribute('data-dashboard-covered');
    loc.pathname = '/app/backup/';
    const arrived = await ctx.scan();
    assert.strictEqual(arrived.posted, true);
    assert.strictEqual(posts.length, 1);
    assert.strictEqual(ctx.intent(), null);

    ctx.setIntent({
      id: A,
      intent: OP,
      target: '/app/backup/',
      generation: 'g1',
      revision: 4,
      attention_revision: 7,
    });
    loc.pathname = '/app/settings/';
    const wrongPage = await ctx.scan();
    assert.strictEqual(wrongPage.cleared, true);
    assert.strictEqual(ctx.intent(), null);
  });

  await test('home readiness accepts loaded pulse vitals without security banner and highlight rejects hidden ancestor', async () => {
    async function probe(loc, target, markup) {
      const bag = memory();
      const doc = createDocument();
      doc.body.innerHTML = markup;
      let calls = 0;
      const ctx = SolNotice.create({
        document: doc,
        location: loc,
        storage: bag,
        fetch: async () => {
          calls += 1;
          return { status: 200, ok: true, json: async () => ({ protocol_version: 1, item: item({ id: A, read: true }), unread_total: 0 }) };
        },
      });
      ctx.setIntent({ id: A, intent: OP, target, generation: 'g1', revision: 4, attention_revision: 7 });
      await ctx.scan();
      return { calls, intent: ctx.intent() };
    }
    const homeLoading = await probe(
      { pathname: '/app/home/', hash: '', search: '' },
      '/app/home/',
      '<section id="security-banner" hidden></section><div data-pulse-surface><div class="surface-state--loading"></div></div>',
    );
    assert.strictEqual(homeLoading.calls, 0);
    const homeError = await probe(
      { pathname: '/app/home/', hash: '', search: '' },
      '/app/home/',
      '<section id="security-banner" hidden></section><div data-pulse-surface><div class="surface-state--error"></div><div id="pulse-vitals"></div></div>',
    );
    assert.strictEqual(homeError.calls, 0);
    const homeVitals = await probe(
      { pathname: '/app/home/', hash: '', search: '' },
      '/app/home/',
      '<section id="security-banner" hidden></section><div data-pulse-surface><div id="pulse-vitals"><p>all clear</p></div></div>',
    );
    assert.strictEqual(homeVitals.calls, 1);

    const hiddenAncestor = await probe(
      { pathname: '/app/network', hash: '', search: '?highlight=' + A },
      '/app/network?highlight=' + A,
      '<div id="link-dashboard-content" hidden><div data-notice-highlight="' + A + '">row</div></div>',
    );
    assert.strictEqual(hiddenAncestor.calls, 0);
    const visibleAncestor = await probe(
      { pathname: '/app/network', hash: '', search: '?highlight=' + A },
      '/app/network?highlight=' + A,
      '<div id="link-dashboard-content"><div data-notice-highlight="' + A + '">row</div></div>',
    );
    assert.strictEqual(visibleAncestor.calls, 1);
  });

  await test('confirmed remove on open weekly notice resets state, URL, selection, writeNote, and ignores repeated host intent', async () => {
    const rowA = item({ id: A, target: WEEK, body: 'week summary' });
    const rowB = item({ id: B, title: 'other notice', body: 'second notice' });
    let deleted = false;
    let getACount = 0;
    const fetch = router({
      'GET /api/notifications': () => http(200, collection(deleted ? [rowB] : [rowA, rowB], { unread_total: deleted ? 1 : 2 })),
      ['GET /api/notifications/' + A]: () => {
        getACount += 1;
        return deleted ? http(404, { protocol_version: 1, error: 'not_found' }) : http(200, { protocol_version: 1, item: rowA, unread_total: 2, generation: 'g1' });
      },
      ['GET /api/notifications/' + B]: () => http(200, { protocol_version: 1, item: rowB, unread_total: 1, generation: 'g1' }),
      'GET /app/home/api/week/20260302': () => http(200, weekBody('20260302')),
      ['POST /api/notifications/' + A + '/view']: () => http(200, { protocol_version: 1, item: item({ id: A, target: WEEK, body: rowA.body, read: true }), unread_total: 1 }),
      ['POST /api/notifications/' + B + '/view']: () => http(200, { protocol_version: 1, item: item({ id: B, title: rowB.title, body: rowB.body, read: true }), unread_total: 0 }),
      ['DELETE /api/notifications/' + A]: () => {
        deleted = true;
        return http(200, { protocol_version: 1, generation: 'g1', revision: 9, unread_total: 1 });
      },
      ['POST /api/notifications/' + B + '/read']: () => http(403, { protocol_version: 1, error: 'forbidden' }),
    });
    const replaced = [];
    const loc = { pathname: '/app/notifications/' + A, hash: '', search: '' };
    const pageObj = weekPage({ __solstoneNoticeHost: { v: 1, visible: true, id: A, intent: OP } });
    const page = await boot({
      fetch,
      path: loc.pathname,
      location: loc,
      history: {
        push(url) { loc.pathname = url; },
        replace(url) { loc.pathname = url; replaced.push(url); },
      },
      page: pageObj,
      width: 390,
    });
    assert.strictEqual(page.page.__solstoneVisibleNoticeId(), A);
    assert.strictEqual(page.page.__solstoneNoticeSelection.id, A);
    const getBeforeDelete = getACount;
    fire(page.doc.querySelector('[data-action="remove-ask"]'), 'click');
    fire(page.doc.querySelector('[data-action="remove"]'), 'click');
    await new Promise((resolve) => setTimeout(resolve, 30));
    assert.strictEqual(page.ctl.openId(), null);
    assert.strictEqual(page.page.__solstoneVisibleNoticeId(), null);
    assert.strictEqual(page.page.__solstoneNoticeSelection, null);
    assert.strictEqual(loc.pathname, '/app/notifications/');
    assert.ok(replaced.includes('/app/notifications/'));
    assert.strictEqual(page.doc.querySelector('[data-notice-state="failed"]'), null);
    assert.strictEqual(page.doc.querySelector('.notices-list').hidden, false);

    await page.ctl.setHost({ v: 1, visible: true, id: A, intent: OP });
    assert.strictEqual(getACount, getBeforeDelete, 'repeated host intent for deleted item must not re-fetch');
    assert.strictEqual(page.ctl.openId(), null);
    assert.strictEqual(page.doc.querySelector('[data-notice-state="failed"]'), null);
    assert.strictEqual(page.doc.querySelector('.notices-list').hidden, false);

    await page.ctl.open(B);
    await new Promise((resolve) => setTimeout(resolve, 20));
    fire(page.doc.querySelector('[data-action="read"]'), 'click');
    await new Promise((resolve) => setTimeout(resolve, 20));
    assert.ok(page.doc.querySelector('[data-notice-write="rejected"]'));
    fire(page.doc.querySelector('[data-action="back"]'), 'click');
    assert.strictEqual(page.doc.querySelector('[data-notice-write="rejected"]'), null, 'writeNote clears on leave');
  });

  await test('onKey leaves embedded week controls and enabled notice links to native activation', async () => {
    const rowWeek = item({ id: A, target: WEEK, body: 'week summary' });
    const rowOrd = item({ id: B, target: '/app/backup/', title: 'backup alert', body: 'details' });
    const fetch = router({
      'GET /api/notifications': () => http(200, collection([rowWeek, rowOrd], { unread_total: 2 })),
      ['GET /api/notifications/' + A]: () => http(200, { protocol_version: 1, item: rowWeek, unread_total: 2, generation: 'g1' }),
      ['GET /api/notifications/' + B]: () => http(200, { protocol_version: 1, item: rowOrd, unread_total: 1, generation: 'g1' }),
      'GET /app/home/api/week/20260302': () => http(200, weekBody('20260302')),
      ['POST /api/notifications/' + A + '/view']: () => http(200, { protocol_version: 1, item: item({ id: A, target: WEEK, read: true }), unread_total: 1 }),
      ['POST /api/notifications/' + B + '/view']: () => http(200, { protocol_version: 1, item: item({ id: B, target: '/app/backup/', read: true }), unread_total: 0 }),
      ['POST /api/notifications/' + B + '/read']: () => http(200, { protocol_version: 1, item: item({ id: B, target: '/app/backup/', read: false }), unread_total: 1 }),
    });
    const page = await boot({
      fetch,
      path: '/app/notifications/' + A,
      page: weekPage({ __solstoneNoticeHost: { v: 1, visible: true, id: A, intent: OP } }),
      width: 390,
    });
    const slot = page.doc.querySelector('[data-notice-week]');
    const leaveBtn = page.doc.createElement('button');
    leaveBtn.setAttribute('data-action', 'leave-out');
    const undoBtn = page.doc.createElement('button');
    undoBtn.setAttribute('data-action', 'undo');
    slot.appendChild(leaveBtn);
    slot.appendChild(undoBtn);
    for (const key of ['Enter', ' ']) {
      for (const btn of [leaveBtn, undoBtn]) {
        const ev = fire(btn, 'keydown', { key, prevented: false, preventDefault() { this.prevented = true; } });
        assert.strictEqual(ev.prevented, false, key + ' inside week must not call preventDefault');
      }
    }
    const openToday = page.doc.querySelector('[data-action="open-today"]');
    const enterToday = fire(openToday, 'keydown', { key: 'Enter', prevented: false, preventDefault() { this.prevented = true; } });
    assert.strictEqual(enterToday.prevented, false, 'Enter on enabled open-today link must not call preventDefault');
    openToday.setAttribute('aria-disabled', 'true');
    const enterDisabled = fire(openToday, 'keydown', { key: 'Enter', prevented: false, preventDefault() { this.prevented = true; } });
    assert.strictEqual(enterDisabled.prevented, true, 'Enter on disabled open-today link must call preventDefault');

    await page.ctl.open(B);
    await new Promise((resolve) => setTimeout(resolve, 20));
    const openDest = page.doc.querySelector('[data-action="open"]');
    const enterDest = fire(openDest, 'keydown', { key: 'Enter', prevented: false, preventDefault() { this.prevented = true; } });
    assert.strictEqual(enterDest.prevented, false, 'Enter on destination link must not call preventDefault');
    const readBtn = page.doc.querySelector('[data-action="read"]');
    const spaceRead = fire(readBtn, 'keydown', { key: ' ', prevented: false, preventDefault() { this.prevented = true; } });
    assert.strictEqual(spaceRead.prevented, true, 'Space on notice read button remains handled');
  });

  await test('background refresh preserves weekly visibility and cold open renders weekly bar even when acceptItem drops', async () => {
    const row = item({ id: A, target: WEEK, body: 'week summary', revision: 4 });
    let holdDetail = null;
    let detailMode = 'ok';
    const fetch = router({
      'GET /api/notifications': () => http(200, collection([row], { revision: 8, unread_total: 1 })),
      ['GET /api/notifications/' + A]: () => {
        if (detailMode === 'hold') {
          return new Promise((resolve) => { holdDetail = resolve; });
        }
        return http(200, { protocol_version: 1, generation: 'g1', revision: 3, item: row, unread_total: 1 });
      },
      'GET /app/home/api/week/20260302': () => http(200, weekBody('20260302')),
      ['POST /api/notifications/' + A + '/view']: () => http(200, { protocol_version: 1, generation: 'g1', revision: 9, item: item({ id: A, target: WEEK, read: true }), unread_total: 0 }),
    });
    const page = await boot({
      fetch,
      path: '/app/notifications/' + A,
      page: weekPage({ __solstoneNoticeHost: { v: 1, visible: true, id: A, intent: OP } }),
      width: 390,
    });
    assert.ok(page.doc.querySelector('.notices-week-bar'), 'cold open loads week even when detail revision < listRevision');
    assert.ok(page.doc.querySelector('[data-notice-week] .week-dashboard'));
    assert.strictEqual(page.page.__solstoneVisibleNoticeId(), A);
    assert.strictEqual(page.page.__solstoneNoticeSelection.id, A);

    detailMode = 'hold';
    const liveWeekBefore = page.doc.querySelector('[data-notice-week] .week-dashboard');
    const changedPromise = page.ctl.onChanged({ tract: 'notifications', event: 'changed', generation: 'g1', revision: 9 });
    await new Promise((resolve) => setTimeout(resolve, 20));
    assert.ok(holdDetail, 'background refresh detail GET is held in flight');
    assert.strictEqual(page.page.__solstoneVisibleNoticeId(), A, 'visibleNoticeId stays A during background refresh');
    assert.strictEqual(page.page.__solstoneNoticeSelection.id, A, 'selection stays A during background refresh');
    assert.strictEqual(page.doc.querySelector('[data-notice-week] .week-dashboard'), liveWeekBefore);

    holdDetail(http(500, { protocol_version: 1, error: 'boom' }));
    await changedPromise;
    assert.strictEqual(page.page.__solstoneVisibleNoticeId(), null);
    assert.strictEqual(page.page.__solstoneNoticeSelection, null);
    assert.ok(page.doc.querySelector('[data-notice-state="failed"]'));
  });

  await test('in-flight view and batch writes hold localTouch across SSE sync and ordinary notices resume view on reveal', async () => {
    const row = item({ id: A, kind: 'storage', revision: 4, attention_revision: 7, read: false });
    let holdView = null;
    let holdBatch = null;
    let rowRead = false;
    let listRev = 7;
    let attRev = 7;
    const fetch = router({
      'GET /api/notifications': () => http(200, collection([item({ ...row, read: rowRead, attention_revision: attRev })], { unread_total: rowRead ? 0 : 1, revision: listRev })),
      ['GET /api/notifications/' + A]: () => http(200, { protocol_version: 1, generation: 'g1', revision: listRev, item: item({ ...row, read: rowRead, attention_revision: attRev }), unread_total: rowRead ? 0 : 1 }),
      ['POST /api/notifications/' + A + '/view']: () => new Promise((resolve) => { holdView = resolve; }),
      ['POST /api/notifications/' + A + '/read']: (call) => new Promise((resolve) => { holdBatch = { body: call.body, resolve }; }),
    });
    const page = await boot({ fetch });
    const doc = page.doc;
    doc.hidden = true;
    await page.ctl.open(A);
    await new Promise((resolve) => setTimeout(resolve, 20));
    assert.strictEqual(holdView, null, 'hidden ordinary notice posts zero /view');
    assert.strictEqual(page.page.__solstoneVisibleNoticeId(), null);

    doc.hidden = false;
    fire(doc, 'visibilitychange');
    await new Promise((resolve) => setTimeout(resolve, 20));
    assert.ok(holdView, 'revealing hidden ordinary notice resumes /view');
    assert.strictEqual(page.page.__solstoneVisibleNoticeId(), A);

    rowRead = true;
    listRev = 8;
    attRev = 8;
    await page.ctl.onChanged({ tract: 'notifications', event: 'changed', generation: 'g1', revision: 8 });
    assert.strictEqual(doc.querySelector('[data-notice-remote="sync"]'), null, 'SSE arriving while /view is in flight must not show remote sync note');
    holdView(http(200, { protocol_version: 1, generation: 'g1', revision: 8, item: item({ ...row, read: true, attention_revision: 8 }), unread_total: 0 }));
    await new Promise((resolve) => setTimeout(resolve, 20));
    assert.strictEqual(doc.querySelector('[data-notice-remote="sync"]'), null);

    rowRead = false;
    listRev = 9;
    attRev = 9;
    await page.ctl.loadList(null);
    fire(doc.querySelector('[data-action="mark-shown"]'), 'click');
    await new Promise((resolve) => setTimeout(resolve, 20));
    assert.ok(holdBatch, 'mark-shown write is in flight');
    rowRead = true;
    listRev = 10;
    attRev = 10;
    await page.ctl.onChanged({ tract: 'notifications', event: 'changed', generation: 'g1', revision: 10 });
    assert.strictEqual(doc.querySelector('[data-notice-remote="sync"]'), null, 'SSE arriving while mark-shown is in flight must not show remote sync note');
    const firstBatch = holdBatch;
    holdBatch = null;
    firstBatch.resolve(http(200, { protocol_version: 1, generation: 'g1', revision: 10, item: item({ ...row, read: true, attention_revision: 10 }), unread_total: 0 }));
    await new Promise((resolve) => setTimeout(resolve, 20));
    assert.strictEqual(doc.querySelector('[data-notice-remote="sync"]'), null);

    fire(doc.querySelector('[data-action="undo"]'), 'click');
    await new Promise((resolve) => setTimeout(resolve, 20));
    assert.ok(holdBatch, 'undo write is in flight');
    rowRead = false;
    listRev = 11;
    attRev = 11;
    await page.ctl.onChanged({ tract: 'notifications', event: 'changed', generation: 'g1', revision: 11 });
    assert.strictEqual(doc.querySelector('[data-notice-remote="sync"]'), null, 'SSE arriving while undo is in flight must not show remote sync note');
    holdBatch.resolve(http(200, { protocol_version: 1, generation: 'g1', revision: 11, item: item({ ...row, read: false, attention_revision: 11 }), unread_total: 1 }));
    await new Promise((resolve) => setTimeout(resolve, 20));
    assert.strictEqual(doc.querySelector('[data-notice-remote="sync"]'), null);
  });

  await test('confirmed remove on a live week resets state, selection, history, and ignores stale list or repeat host', async () => {
    const weekRow = item({ id: A, kind: 'weekly', target: WEEK, read: false, revision: 4, attention_revision: 7 });
    const otherRow = item({ id: B, kind: 'storage', target: '/app/settings#storage', title: 'storage ok', read: false, revision: 2, attention_revision: 3 });
    let listCalls = 0;
    let releaseStaleList = null;
    const staleListGate = new Promise((resolve) => { releaseStaleList = resolve; });
    const historyOps = [];
    const location = { pathname: '/app/notifications/' + A, hash: '' };
    const history = {
      push(p) { historyOps.push({ op: 'push', path: p }); location.pathname = p; },
      replace(p) { historyOps.push({ op: 'replace', path: p }); location.pathname = p; },
    };
    const fetch = router({
      'GET /api/notifications': async () => {
        listCalls += 1;
        if (listCalls === 2) {
          await staleListGate;
          return http(200, collection([weekRow, otherRow], { revision: 5 }));
        }
        return http(200, collection([weekRow, otherRow], { revision: 5 }));
      },
      ['GET /api/notifications/' + A]: () => http(200, { protocol_version: 1, item: weekRow, unread_total: 2, generation: 'g1', revision: 5 }),
      ['GET /api/notifications/' + B]: () => http(200, { protocol_version: 1, item: otherRow, unread_total: 1, generation: 'g1', revision: 6 }),
      'GET /app/home/api/week/20260302': () => http(200, weekBody('20260302')),
      ['POST /api/notifications/' + A + '/view']: () => http(200, {
        protocol_version: 1,
        item: Object.assign({}, weekRow, { read: true, attention_revision: 8 }),
        unread_total: 1,
        generation: 'g1',
        revision: 6,
      }),
      ['POST /api/notifications/' + B + '/view']: () => http(200, {
        protocol_version: 1,
        item: Object.assign({}, otherRow, { read: true, attention_revision: 4 }),
        unread_total: 0,
        generation: 'g1',
        revision: 7,
      }),
      ['DELETE /api/notifications/' + A]: () => http(200, {
        protocol_version: 1,
        item: null,
        unread_total: 1,
        generation: 'g1',
        revision: 7,
      }),
    });
    const host = { v: 1, visible: true, id: A, intent: OP };
    const page = await boot({
      fetch,
      location,
      history,
      page: weekPage({ __solstoneNoticeHost: host }),
      width: 390,
    });
    assert.strictEqual(page.page.__solstoneVisibleNoticeId(), A);
    assert.strictEqual(page.page.__solstoneNoticeSelection.id, A);

    const staleListPromise = page.ctl.loadList(null);
    await new Promise((resolve) => setTimeout(resolve, 10));

    fire(page.doc.querySelector('[data-action="remove-ask"]'), 'click');
    const protoDesc = Object.getOwnPropertyDescriptor(Object.getPrototypeOf(page.root), 'innerHTML');
    let innerHtmlWrites = 0;
    Object.defineProperty(page.root, 'innerHTML', {
      configurable: true,
      get() { return protoDesc.get.call(this); },
      set(v) { innerHtmlWrites += 1; return protoDesc.set.call(this, v); },
    });
    historyOps.length = 0;
    const getsBeforeDelete = fetch.calls.filter((call) => call.method === 'GET' && call.url === '/api/notifications/' + A).length;
    fire(page.doc.querySelector('[data-action="remove"]'), 'click');
    await new Promise((resolve) => setTimeout(resolve, 20));

    assert.strictEqual(innerHtmlWrites, 1);
    assert.strictEqual(page.ctl.openId(), null);
    assert.strictEqual(page.ctl.unread(), 1);
    assert.strictEqual(page.page.__solstoneVisibleNoticeId(), null);
    assert.strictEqual(page.page.__solstoneNoticeSelection, null);
    assert.strictEqual(page.doc.querySelector('[data-notice-week]'), null);
    assert.strictEqual(page.doc.querySelector('[data-notice-confirm="remove"]'), null);
    assert.strictEqual(page.doc.querySelector('.notices-list').hidden, false);
    assert.deepStrictEqual(historyOps, [{ op: 'replace', path: '/app/notifications/' }]);
    assert.strictEqual(page.location.pathname, '/app/notifications/');

    releaseStaleList();
    await staleListPromise;
    assert.ok(!rows(page.doc).some((r) => r.getAttribute('data-id') === A));

    await page.ctl.setHost(host);
    assert.strictEqual(fetch.calls.filter((call) => call.method === 'GET' && call.url === '/api/notifications/' + A).length, getsBeforeDelete);
    assert.strictEqual(page.doc.querySelector('.notices-list').hidden, false);
    assert.strictEqual(page.doc.querySelector('[data-notice-state="failed"]'), null);

    await page.ctl.setHost({ v: 1, visible: true, id: null, intent: null });
    fire(rows(page.doc).find((r) => r.getAttribute('data-id') === B), 'click');
    await new Promise((resolve) => setTimeout(resolve, 20));
    assert.strictEqual(page.ctl.openId(), B);
    assert.strictEqual(page.doc.querySelector('[data-notice-confirm="remove"]'), null);
    assert.strictEqual(fetch.calls.filter((call) => call.url === '/api/notifications/' + B + '/view').length, 1);
  });

  await test('delete after dispose, on 409 conflict, and on 404 already-deleted behaves cleanly', async () => {
    let releaseDel;
    const delGate = new Promise((resolve) => { releaseDel = resolve; });
    const disposers = [];
    const ctx = { on() {}, onDispose(fn) { disposers.push(fn); }, listen() {}, onConnectionState() {} };
    const histOps = [];
    const loc = { pathname: '/app/notifications/' + A, hash: '' };
    const disposedPage = await boot({
      fetch: router({
        'GET /api/notifications': () => http(200, collection([item({ id: A, kind: 'weekly', target: WEEK })])),
        ['GET /api/notifications/' + A]: () => http(200, { protocol_version: 1, item: item({ id: A, kind: 'weekly', target: WEEK }), unread_total: 1, generation: 'g1' }),
        'GET /app/home/api/week/20260302': () => http(200, weekBody('20260302')),
        ['POST /api/notifications/' + A + '/view']: () => http(200, { protocol_version: 1, item: item({ id: A, kind: 'weekly', target: WEEK, read: true }), unread_total: 0, generation: 'g1' }),
        ['DELETE /api/notifications/' + A]: async () => { await delGate; return http(200, { protocol_version: 1 }); },
      }),
      location: loc,
      history: { push(p) { histOps.push(['push', p]); loc.pathname = p; }, replace(p) { histOps.push(['replace', p]); loc.pathname = p; } },
      ctx,
      page: weekPage({ __solstoneNoticeHost: { v: 1, visible: true, id: A, intent: OP } }),
      width: 390,
    });
    fire(disposedPage.doc.querySelector('[data-action="remove-ask"]'), 'click');
    const protoDesc = Object.getOwnPropertyDescriptor(Object.getPrototypeOf(disposedPage.root), 'innerHTML');
    let writesAfterDispose = 0;
    Object.defineProperty(disposedPage.root, 'innerHTML', {
      configurable: true,
      get() { return protoDesc.get.call(this); },
      set(v) { writesAfterDispose += 1; return protoDesc.set.call(this, v); },
    });
    histOps.length = 0;
    fire(disposedPage.doc.querySelector('[data-action="remove"]'), 'click');
    disposers.forEach((fn) => fn());
    releaseDel();
    await new Promise((resolve) => setTimeout(resolve, 20));
    assert.strictEqual(writesAfterDispose, 0);
    assert.strictEqual(histOps.length, 0);

    let delAttempt = 0;
    const seenAttention = [];
    const conflictPage = await boot({
      fetch: router({
        'GET /api/notifications': () => http(200, collection([item({ id: A, kind: 'weekly', target: WEEK, attention_revision: 7 })])),
        ['GET /api/notifications/' + A]: () => http(200, {
          protocol_version: 1,
          item: item({ id: A, kind: 'weekly', target: WEEK, read: true, attention_revision: delAttempt ? 9 : 7 }),
          unread_total: 0,
          generation: 'g1',
          revision: delAttempt ? 9 : 5,
        }),
        'GET /app/home/api/week/20260302': () => http(200, weekBody('20260302')),
        ['POST /api/notifications/' + A + '/view']: () => http(200, {
          protocol_version: 1,
          item: item({ id: A, kind: 'weekly', target: WEEK, read: true, attention_revision: 8 }),
          unread_total: 0,
          generation: 'g1',
          revision: 6,
        }),
        ['DELETE /api/notifications/' + A]: (call) => {
          delAttempt += 1;
          seenAttention.push(call.body.attention_revision);
          return delAttempt === 1 ? http(409, {}) : http(200, { protocol_version: 1, unread_total: 0, generation: 'g1', revision: 10 });
        },
      }),
      path: '/app/notifications/' + A,
      page: weekPage({ __solstoneNoticeHost: { v: 1, visible: true, id: A, intent: OP } }),
      width: 390,
    });
    fire(conflictPage.doc.querySelector('[data-action="remove-ask"]'), 'click');
    fire(conflictPage.doc.querySelector('[data-action="remove"]'), 'click');
    await new Promise((resolve) => setTimeout(resolve, 20));
    assert.strictEqual(conflictPage.doc.querySelector('[data-notice-confirm="remove"]'), null);
    assert.strictEqual(conflictPage.ctl.openId(), A);
    fire(conflictPage.doc.querySelector('[data-action="remove-ask"]'), 'click');
    fire(conflictPage.doc.querySelector('[data-action="remove"]'), 'click');
    await new Promise((resolve) => setTimeout(resolve, 20));
    assert.deepStrictEqual(seenAttention, [8, 9]);
    assert.strictEqual(conflictPage.ctl.openId(), null);

    const gonePage = await boot({
      fetch: router({
        'GET /api/notifications': () => http(200, collection([item({ id: A, kind: 'weekly', target: WEEK })])),
        ['GET /api/notifications/' + A]: () => http(200, { protocol_version: 1, item: item({ id: A, kind: 'weekly', target: WEEK }), unread_total: 1, generation: 'g1' }),
        'GET /app/home/api/week/20260302': () => http(200, weekBody('20260302')),
        ['POST /api/notifications/' + A + '/view']: () => http(200, { protocol_version: 1, item: item({ id: A, kind: 'weekly', target: WEEK, read: true }), unread_total: 0, generation: 'g1' }),
        ['DELETE /api/notifications/' + A]: () => http(404, {}),
      }),
      path: '/app/notifications/' + A,
      page: weekPage({ __solstoneNoticeHost: { v: 1, visible: true, id: A, intent: OP } }),
      width: 390,
    });
    fire(gonePage.doc.querySelector('[data-action="remove-ask"]'), 'click');
    fire(gonePage.doc.querySelector('[data-action="remove"]'), 'click');
    await new Promise((resolve) => setTimeout(resolve, 20));
    assert.strictEqual(gonePage.ctl.openId(), null);
    assert.strictEqual(gonePage.doc.querySelector('[data-notice-confirm="remove"]'), null);
    assert.strictEqual(gonePage.page.__solstoneNoticeSelection, null);
    assert.strictEqual(gonePage.location.pathname, '/app/notifications/');
  });

  await test('onKey leaves live week controls and enabled links to native browser behavior without spurious intents or reads', async () => {
    const weekRow = item({ id: A, kind: 'weekly', target: WEEK, read: false, revision: 4, attention_revision: 7 });
    const otherRow = item({ id: B, kind: 'storage', target: '/app/settings#storage', title: 'disk', read: false, revision: 2, attention_revision: 3 });
    const fetch = router({
      'GET /api/notifications': () => http(200, collection([weekRow, otherRow])),
      ['GET /api/notifications/' + A]: () => http(200, { protocol_version: 1, item: weekRow, unread_total: 2, generation: 'g1' }),
      ['GET /api/notifications/' + B]: () => http(200, { protocol_version: 1, item: otherRow, unread_total: 1, generation: 'g1' }),
      'GET /app/home/api/week/20260302': () => http(200, weekBody('20260302')),
      ['POST /api/notifications/' + A + '/view']: () => http(200, { protocol_version: 1, item: Object.assign({}, weekRow, { read: true, attention_revision: 8 }), unread_total: 1, generation: 'g1' }),
      ['POST /api/notifications/' + B + '/view']: () => http(200, { protocol_version: 1, item: Object.assign({}, otherRow, { read: true, attention_revision: 4 }), unread_total: 0, generation: 'g1' }),
      ['POST /api/notifications/' + B + '/read']: (call) => http(200, {
        protocol_version: 1,
        item: Object.assign({}, otherRow, { read: call.body.read, attention_revision: call.body.attention_revision + 1 }),
        unread_total: call.body.read ? 0 : 1,
        generation: 'g1',
      }),
    });
    const page = await boot({
      fetch,
      path: '/app/notifications/' + A,
      page: weekPage({
        renderWeekPage(slot, model) {
          slot.innerHTML = '<div class="week-dashboard" data-week-day="' + model.day + '">'
            + '<button type="button" class="week-leave-out-btn" data-action="leave-out">leave out</button>'
            + '<button type="button" class="week-undo-btn" data-action="undo">undo</button>'
            + '</div>';
        },
      }),
      width: 800,
    });
    fire(page.doc.querySelector('[data-action="mark-shown"]'), 'click');
    await new Promise((resolve) => setTimeout(resolve, 20));
    assert.ok(page.doc.querySelector('[data-notice-undo="true"]'));
    const readsBefore = fetch.calls.filter((c) => c.url.endsWith('/read')).length;

    const leaveOutBtn = page.doc.querySelector('.week-leave-out-btn');
    const weekUndoBtn = page.doc.querySelector('.week-undo-btn');
    for (const key of ['Enter', ' ']) {
      let prevented = 0;
      fire(leaveOutBtn, 'keydown', { key, preventDefault() { prevented += 1; } });
      assert.strictEqual(prevented, 0);
      fire(weekUndoBtn, 'keydown', { key, preventDefault() { prevented += 1; } });
      assert.strictEqual(prevented, 0);
    }
    await new Promise((resolve) => setTimeout(resolve, 20));
    assert.strictEqual(fetch.calls.filter((c) => c.url.endsWith('/read')).length, readsBefore);

    const openToday = page.doc.querySelector('[data-action="open-today"]');
    for (const key of ['Enter', ' ']) {
      let prevented = 0;
      fire(openToday, 'keydown', { key, preventDefault() { prevented += 1; } });
      assert.strictEqual(prevented, 0);
    }

    fire(rows(page.doc).find((r) => r.getAttribute('data-id') === B), 'click');
    await new Promise((resolve) => setTimeout(resolve, 20));
    const openLink = page.doc.querySelector('[data-action="open"]');
    assert.ok(openLink);
    for (const key of ['Enter', ' ']) {
      let prevented = 0;
      fire(openLink, 'keydown', { key, preventDefault() { prevented += 1; } });
      assert.strictEqual(prevented, 0);
      assert.strictEqual(page.bag.store.getItem(SolNotice.INTENT_KEY), null);
    }

    const deletedPage = await boot({
      fetch: router({
        'GET /api/notifications': () => http(200, collection([weekRow])),
        ['GET /api/notifications/' + A]: () => http(200, { protocol_version: 1, item: weekRow, unread_total: 1, generation: 'g1' }),
        'GET /app/home/api/week/20260302': () => http(404, {}),
      }),
      path: '/app/notifications/' + A,
      page: weekPage(),
      width: 390,
    });
    const disabledToday = deletedPage.doc.querySelector('[data-action="open-today"]');
    let enterPrevented = 0;
    let spacePrevented = 0;
    fire(disabledToday, 'keydown', { key: 'Enter', preventDefault() { enterPrevented += 1; } });
    fire(disabledToday, 'keydown', { key: ' ', preventDefault() { spacePrevented += 1; } });
    assert.strictEqual(enterPrevented, 1);
    assert.strictEqual(spacePrevented, 0);
  });

  await test('background onChanged and onConnection refreshes keep visible id and selection, and recover after 500 failure', async () => {
    let weekRow = item({ id: A, kind: 'weekly', target: WEEK, read: false, revision: 4, attention_revision: 7 });
    let listRev = 5;
    let detailMode = 'ok';
    let releaseDetail = null;
    let weekGets = 0;
    const fetch = router({
      'GET /api/notifications': () => http(200, collection([weekRow], { revision: listRev })),
      ['GET /api/notifications/' + A]: async () => {
        if (detailMode === 'hold-200' || detailMode === 'hold-500') {
          await new Promise((resolve) => { releaseDetail = resolve; });
          if (detailMode === 'hold-500') return http(500, {});
        }
        return http(200, { protocol_version: 1, item: weekRow, unread_total: weekRow.read ? 0 : 1, generation: 'g1', revision: listRev });
      },
      'GET /app/home/api/week/20260302': () => {
        weekGets += 1;
        return http(200, weekBody('20260302'));
      },
      ['POST /api/notifications/' + A + '/view']: () => {
        weekRow = Object.assign({}, weekRow, { read: true, attention_revision: 8 });
        listRev = 6;
        return http(200, { protocol_version: 1, item: weekRow, unread_total: 0, generation: 'g1', revision: listRev });
      },
    });
    const host = { v: 1, visible: true, id: A, intent: OP };
    const page = await boot({
      fetch,
      path: '/app/notifications/' + A,
      page: weekPage({ __solstoneNoticeHost: host }),
      width: 390,
    });
    const initialSlot = page.doc.querySelector('[data-notice-week]');
    assert.ok(initialSlot);
    assert.strictEqual(page.page.__solstoneVisibleNoticeId(), A);
    assert.strictEqual(page.page.__solstoneNoticeSelection.id, A);
    assert.strictEqual(viewPosts(fetch), 1);

    weekRow = Object.assign({}, weekRow, { read: false, attention_revision: 9 });
    listRev = 7;
    detailMode = 'hold-200';
    const onChangedP = page.ctl.onChanged({ tract: 'notifications', event: 'changed', generation: 'g1', revision: listRev });
    await new Promise((resolve) => setTimeout(resolve, 20));
    assert.strictEqual(page.page.__solstoneVisibleNoticeId(), A);
    assert.strictEqual(page.page.__solstoneNoticeSelection.id, A);
    assert.strictEqual(page.doc.querySelector('[data-notice-week]'), initialSlot);
    releaseDetail();
    await onChangedP;
    assert.strictEqual(page.doc.querySelector('[data-notice-week]'), initialSlot);
    assert.strictEqual(page.doc.querySelector('.notices-week-bar .notices-read').textContent, 'journal.window.notifications.unread');
    assert.strictEqual(page.page.__solstoneVisibleNoticeId(), A);
    assert.strictEqual(page.page.__solstoneNoticeSelection.id, A);
    assert.strictEqual(viewPosts(fetch), 1);

    page.ctl.onConnection({ connected: true });
    page.ctl.onConnection({ connected: false });
    detailMode = 'hold-200';
    releaseDetail = null;
    page.ctl.onConnection({ connected: true });
    await new Promise((resolve) => setTimeout(resolve, 20));
    assert.strictEqual(page.page.__solstoneVisibleNoticeId(), A);
    assert.strictEqual(page.page.__solstoneNoticeSelection.id, A);
    releaseDetail();
    await new Promise((resolve) => setTimeout(resolve, 20));
    assert.strictEqual(page.doc.querySelector('[data-notice-week]'), initialSlot);
    assert.strictEqual(viewPosts(fetch), 1);

    detailMode = 'hold-500';
    releaseDetail = null;
    const failP = page.ctl.onChanged({ tract: 'notifications', event: 'changed', generation: 'g1', revision: listRev });
    await new Promise((resolve) => setTimeout(resolve, 20));
    assert.strictEqual(page.page.__solstoneVisibleNoticeId(), A);
    const protoDesc = Object.getOwnPropertyDescriptor(Object.getPrototypeOf(page.root), 'innerHTML');
    let failWrites = 0;
    Object.defineProperty(page.root, 'innerHTML', {
      configurable: true,
      get() { return protoDesc.get.call(this); },
      set(v) { failWrites += 1; return protoDesc.set.call(this, v); },
    });
    releaseDetail();
    await failP;
    assert.strictEqual(failWrites, 1);
    assert.ok(page.doc.querySelector('[data-notice-state="failed"]'));
    assert.strictEqual(page.page.__solstoneVisibleNoticeId(), null);
    assert.strictEqual(page.page.__solstoneNoticeSelection, null);

    detailMode = 'ok';
    const weekGetsBeforeRetry = weekGets;
    fire(page.doc.querySelector('[data-action="retry-detail"]'), 'click');
    await new Promise((resolve) => setTimeout(resolve, 30));
    assert.strictEqual(weekGets, weekGetsBeforeRetry + 1);
    assert.strictEqual(page.doc.querySelector('.week-dashboard').getAttribute('data-week-day'), '20260302');
    assert.strictEqual(page.page.__solstoneVisibleNoticeId(), A);
    assert.strictEqual(page.page.__solstoneNoticeSelection.id, A);
  });

  await test('a failed phone notification can return to history without a read', async () => {
    for (const code of [404, 500]) {
      const fetch = router({
        'GET /api/notifications': () => http(200, collection([item({ id: B })])),
        ['GET /api/notifications/' + A]: () => http(code, {}),
      });
      const page = await boot({ fetch, path: '/app/notifications/' + A, width: 390 });
      assert.ok(page.doc.querySelector('[data-notice-state="failed"]'));
      assert.strictEqual(page.doc.querySelector('.notices-list').hidden, true);
      const back = page.doc.querySelector('[data-action="back"]');
      assert.ok(back, 'missing history action after HTTP ' + code);
      fire(back, 'click');
      assert.strictEqual(page.doc.querySelector('.notices-list').hidden, false);
      assert.strictEqual(page.ctl.openId(), null);
      assert.strictEqual(page.location.pathname, '/app/notifications/');
      assert.strictEqual(viewPosts(fetch), 0);
    }
  });

  await test('boot observes data-notice-highlight attribute attachment and dispatches solstone:notice-ready for late Settings bind', async () => {
    const prior = {
      document: global.document,
      location: global.location,
      fetch: global.fetch,
      addEventListener: global.addEventListener,
      dispatchEvent: global.dispatchEvent,
      CustomEvent: global.CustomEvent,
      MutationObserver: global.MutationObserver,
      sessionStorage: global.sessionStorage,
      SolNotice: global.SolNotice,
      __solstoneNoticeBoot: global.__solstoneNoticeBoot,
    };
    try {
      const doc = createDocument();
      doc.readyState = 'complete';
      doc.body.innerHTML = '<div id="link-dashboard-content"><div id="target-row">row</div></div>';
      const loc = { pathname: '/app/network', hash: '', search: '?highlight=' + A };
      const store = memory().store;
      store.setItem(SolNotice.INTENT_KEY, JSON.stringify({
        id: A,
        intent: OP,
        target: '/app/network?highlight=' + A,
        generation: 'g1',
        revision: 4,
        attention_revision: 7,
      }));
      const posts = [];
      let observedConfig = null;
      let observerCb = null;
      const dispatched = [];
      const listeners = [];
      global.document = doc;
      global.location = loc;
      global.sessionStorage = store;
      global.fetch = async (url) => {
        posts.push(url);
        return { status: 200, ok: true, json: async () => ({ protocol_version: 1, item: item({ id: A, read: true }), unread_total: 0 }) };
      };
      global.addEventListener = (type, fn) => { listeners.push({ type, fn }); };
      global.CustomEvent = class { constructor(type) { this.type = type; } };
      global.dispatchEvent = (ev) => {
        dispatched.push(ev.type);
        listeners.filter((l) => l.type === ev.type).forEach((l) => l.fn(ev));
      };
      global.MutationObserver = class {
        constructor(cb) { observerCb = cb; }
        observe(_el, cfg) { observedConfig = cfg; }
        disconnect() {}
      };
      delete global.__solstoneNoticeBoot;
      delete global.SolNotice;

      // Simulate Settings cold-mounted on #notices BEFORE notice_context.js arrives:
      const settingsDoc = createDocument();
      const section = settingsDoc.createElement('section');
      section.id = 'section-notices';
      section.setAttribute('class', 'settings-section active');
      const copy = settingsDoc.createElement('p');
      copy.id = 'notice-browser-copy';
      const permBtn = settingsDoc.createElement('button');
      permBtn.id = 'notice-permission';
      const devices = settingsDoc.createElement('div');
      devices.id = 'notice-devices';
      const retry = settingsDoc.createElement('button');
      retry.id = 'notice-devices-retry';
      retry.hidden = true;
      section.appendChild(copy);
      section.appendChild(permBtn);
      section.appendChild(devices);
      section.appendChild(retry);
      settingsDoc.body.appendChild(section);
      const settingsFetchCalls = [];
      let lateBound = null;
      const ensureLate = () => {
        if (!lateBound && global.SolNotice && typeof global.SolNotice.bindNotices === 'function') {
          lateBound = global.SolNotice.bindNotices({
            document: settingsDoc,
            fetch: async (url) => {
              settingsFetchCalls.push(url);
              return { ok: true, status: 200, json: async () => ({ items: [], total: 0, cursor: null }) };
            },
            permission: () => 'default',
            embedded: () => false,
          });
        }
        return lateBound;
      };
      assert.strictEqual(ensureLate(), null, 'SolNotice absent before rest bundle loads');
      global.addEventListener('solstone:notice-ready', () => {
        const b = ensureLate();
        if (b && settingsDoc.getElementById('section-notices').classList.contains('active')) b.load();
      });

      vm.runInThisContext(fs.readFileSync(path.join(assets, 'static/notice_context.js'), 'utf8'), { filename: 'notice_context.js' });
      await new Promise((resolve) => setTimeout(resolve, 20));
      assert.ok(observedConfig && observedConfig.attributeFilter.includes('data-notice-highlight'), 'observer watches data-notice-highlight');
      assert.ok(dispatched.includes('solstone:notice-ready'), 'boot dispatches solstone:notice-ready');
      assert.ok(lateBound, 'late Settings listener binds on solstone:notice-ready');
      assert.strictEqual(copy.textContent, 'journal.window.notifications.settings.browser.default');
      assert.deepStrictEqual(settingsFetchCalls, ['/api/push/paired-alerts']);
      assert.strictEqual(retry.hidden, false);

      assert.strictEqual(posts.length, 0, 'no /view before highlight attribute attaches');
      doc.getElementById('target-row').setAttribute('data-notice-highlight', A);
      observerCb();
      await new Promise((resolve) => setTimeout(resolve, 20));
      assert.deepStrictEqual(posts, ['/api/notifications/' + A + '/view'], 'attribute-only highlight attachment posts one /view');
    } finally {
      Object.keys(prior).forEach((k) => {
        if (prior[k] === undefined) delete global[k];
        else global[k] = prior[k];
      });
    }
  });

  await test('a lost pause reply reads back the saved choice without writing twice', async () => {
    const doc = createDocument();
    const devices = doc.createElement('div');
    devices.id = 'notice-devices';
    doc.body.appendChild(devices);
    let paused = false;
    const fetch = router({
      'GET /api/push/paired-alerts': () => http(200, { items: [
        { label: 'Office', registered_at: '2026-03-01T18:04:00Z', this_device: false, handle: A, paused },
      ] }),
      'POST /api/push/paired-alerts': ({ body }) => {
        paused = body.paused;
        return 'throw';
      },
    });
    const bound = SolNotice.bindNotices({ document: doc, fetch });
    await bound.load();
    fire(devices.querySelector('[data-notice-pause]'), 'click');
    await new Promise((resolve) => setImmediate(resolve));
    assert.strictEqual(devices.querySelector('[data-notice-pause]').getAttribute('data-notice-paused'), 'true');
    assert.ok(devices.querySelector('[role="status"]'));
    assert.deepStrictEqual(fetch.calls.map((call) => call.method), ['GET', 'POST', 'GET']);
  });

  await test('confirmed paired pause and resume toggle cleanly and ignore stale loads', async () => {
    const doc = createDocument();
    const devices = doc.createElement('div');
    devices.id = 'notice-devices';
    doc.body.appendChild(devices);
    let paused = false;
    let releaseStale;
    let getCount = 0;
    const fetch = router({
      'GET /api/push/paired-alerts': async () => {
        getCount += 1;
        if (getCount === 1) {
          await new Promise((resolve) => { releaseStale = resolve; });
          return http(200, { items: [
            { label: 'Office', registered_at: '2026-03-01T18:04:00Z', this_device: false, handle: A, paused: false },
          ] });
        }
        return http(200, { items: [
          { label: 'Office', registered_at: '2026-03-01T18:04:00Z', this_device: false, handle: A, paused },
        ] });
      },
      'POST /api/push/paired-alerts': ({ body }) => {
        paused = body.paused;
        return http(200, { ok: true, paused });
      },
    });
    const bound = SolNotice.bindNotices({ document: doc, fetch });
    const staleLoad = bound.load();
    await bound.load();
    fire(devices.querySelector('[data-notice-pause]'), 'click');
    await new Promise((resolve) => setTimeout(resolve, 20));
    assert.strictEqual(devices.querySelector('[data-notice-pause]').getAttribute('data-notice-paused'), 'true');
    assert.strictEqual(devices.querySelector('[role="status"]'), null);
    releaseStale();
    await staleLoad;
    assert.strictEqual(devices.querySelector('[data-notice-pause]').getAttribute('data-notice-paused'), 'true');
    fire(devices.querySelector('[data-notice-pause]'), 'click');
    await new Promise((resolve) => setTimeout(resolve, 20));
    assert.strictEqual(devices.querySelector('[data-notice-pause]').getAttribute('data-notice-paused'), 'false');
    assert.strictEqual(devices.querySelector('[role="status"]'), null);
    const posts = fetch.calls.filter((call) => call.method === 'POST').map((call) => call.body);
    assert.deepStrictEqual(posts, [{ handle: A, paused: true }, { handle: A, paused: false }]);
  });

  await test('paired alerts toggle only when handle and paused are both present', async () => {
    const doc = createDocument();
    const devices = doc.createElement('div');
    devices.id = 'notice-devices';
    const retry = doc.createElement('button');
    retry.id = 'notice-devices-retry';
    retry.hidden = true;
    doc.body.appendChild(devices);
    doc.body.appendChild(retry);
    const markup = '<b>kitchen</b>';
    let gets = 0;
    let release;
    const gate = new Promise((resolve) => { release = resolve; });
    const fetch = router({
      'GET /api/push/paired-alerts': () => {
        gets += 1;
        if (gets > 1) {
          return http(200, { items: [{ label: "Maya's iPad", registered_at: '2026-03-02T18:04:00Z', this_device: false, handle: C, paused: false }] });
        }
        return http(200, { items: [
          { label: "Maya's iPad", registered_at: '2026-03-02T18:04:00Z', this_device: false, handle: A, paused: false, platform: 'iOS', target: 'secret.example' },
          { label: 'iPad', registered_at: '2026-03-01T18:04:00Z', this_device: true },
          { label: 'phone', registered_at: '2026-03-01T18:04:00Z', this_device: false, handle: B },
          { label: markup, registered_at: 'not-a-date', this_device: false, handle: 'AA', paused: false },
          { label: 'desk', registered_at: '2026-03-01T18:04:00Z', this_device: false, handle: B, paused: true },
        ] });
      },
      'POST /api/push/paired-alerts': async () => {
        await gate;
        return http(409, {});
      },
    });
    let asks = 0;
    const bound = SolNotice.bindNotices({
      document: doc,
      fetch,
      permission: () => 'granted',
      embedded: () => false,
      requestPermission: async () => { asks += 1; },
    });
    await bound.load();
    const rows = devices.querySelectorAll('li');
    assert.strictEqual(rows.length, 5);
    assert.ok(devices.textContent.includes('journal.window.notifications.settings.devices.lede'));
    assert.strictEqual(rows[0].querySelector('[data-notice-pause]').getAttribute('data-notice-pause'), A);
    assert.strictEqual(rows[0].querySelector('[data-notice-pause]').getAttribute('data-notice-paused'), 'false');
    assert.ok(rows[0].textContent.includes('journal.window.notifications.settings.devices.pause'));
    assert.ok(!rows[0].textContent.includes('settings.devices.paused'));
    assert.ok(!rows[0].textContent.includes('secret.example'));
    assert.ok(!rows[0].textContent.includes('iOS'));
    assert.strictEqual(rows[0].querySelector('b'), null);
    assert.ok(rows[1].textContent.includes('journal.window.notifications.settings.devices.this'));
    assert.ok(rows[1].textContent.includes('journal.window.notifications.settings.devices.ambiguous'));
    assert.strictEqual(rows[1].querySelector('[data-notice-pause]'), null);
    assert.strictEqual(rows[2].querySelector('[data-notice-pause]'), null);
    assert.ok(rows[2].textContent.includes('journal.window.notifications.settings.devices.ambiguous'));
    assert.strictEqual(rows[3].querySelector('b'), null);
    assert.ok(rows[3].textContent.includes(markup));
    assert.strictEqual(rows[3].querySelector('[data-notice-pause]'), null);
    assert.ok(rows[4].textContent.includes('journal.window.notifications.settings.devices.resume'));
    assert.ok(rows[4].textContent.includes('journal.window.notifications.settings.devices.paused.note'));
    assert.strictEqual(devices.querySelector('a').getAttribute('href'), '/app/network');
    const button = rows[0].querySelector('[data-notice-pause]');
    fire(button, 'click');
    fire(button, 'click');
    await new Promise((resolve) => setTimeout(resolve, 20));
    const posts = fetch.calls.filter((call) => call.method === 'POST');
    assert.strictEqual(posts.length, 1);
    assert.deepStrictEqual(posts[0].body, { handle: A, paused: true });
    assert.deepStrictEqual(Object.keys(posts[0].body).sort(), ['handle', 'paused']);
    release();
    await new Promise((resolve) => setTimeout(resolve, 20));
    assert.strictEqual(fetch.calls.filter((call) => call.method === 'POST').length, 1);
    assert.ok(!fetch.calls.some((call) => call.body && call.body.handle === C));
    assert.strictEqual(devices.querySelector('[data-notice-pause]').getAttribute('data-notice-pause'), C);
    assert.strictEqual(asks, 0);
    assert.ok(!fetch.calls.some((call) => call.url.includes('/read') || call.url.includes('/api/notifications/test') || call.url.includes('/api/push/status') || call.url.includes('/view')));
    const failed = createDocument();
    const failedDevices = failed.createElement('div');
    failedDevices.id = 'notice-devices';
    const failedRetry = failed.createElement('button');
    failedRetry.id = 'notice-devices-retry';
    failedRetry.hidden = true;
    failed.body.appendChild(failedDevices);
    failed.body.appendChild(failedRetry);
    const failedFetch = router({
      'GET /api/push/paired-alerts': () => http(503, {}),
    });
    const failedBound = SolNotice.bindNotices({
      document: failed,
      fetch: failedFetch,
      permission: () => 'granted',
      embedded: () => false,
    });
    await failedBound.load();
    assert.strictEqual(failedDevices.querySelector('[data-notice-devices]').getAttribute('data-notice-devices'), 'failed');
    assert.ok(failedDevices.textContent.includes('journal.window.notifications.settings.devices.failed'));
    assert.ok(!failedDevices.textContent.includes('journal.window.notifications.settings.devices.lede'));
    assert.strictEqual(failedRetry.hidden, false);
    assert.strictEqual(failedDevices.querySelector('[data-notice-pause]'), null);
    assert.ok(!failedFetch.calls.some((call) => call.url.includes('/api/push/status')));

    const statesDoc = createDocument();
    const statesDevices = statesDoc.createElement('div');
    statesDevices.id = 'notice-devices';
    const statesRetry = statesDoc.createElement('button');
    statesRetry.id = 'notice-devices-retry';
    statesRetry.hidden = true;
    statesDoc.body.appendChild(statesDevices);
    statesDoc.body.appendChild(statesRetry);
    let pairedMode = 'empty';
    const statesBound = SolNotice.bindNotices({
      document: statesDoc,
      fetch: router({
        'GET /api/push/paired-alerts': () => {
          if (pairedMode === 'malformed') return http(200, { devices: [] });
          if (pairedMode === 'error') return http(503, {});
          if (pairedMode === 'populated') {
            return http(200, { items: [{ label: 'Desk', registered_at: '2026-03-01T18:04:00Z', this_device: false, handle: A, paused: false }] });
          }
          return http(200, { items: [] });
        },
      }),
      permission: () => 'granted',
      embedded: () => false,
    });
    await statesBound.load();
    assert.strictEqual(statesDevices.querySelector('[data-notice-devices]').getAttribute('data-notice-devices'), 'empty');
    assert.strictEqual(statesRetry.hidden, false, 'empty paired-alerts keeps retry visible');
    pairedMode = 'malformed';
    await statesBound.load();
    assert.strictEqual(statesDevices.querySelector('[data-notice-devices]').getAttribute('data-notice-devices'), 'failed');
    assert.ok(!statesDevices.textContent.includes('journal.window.notifications.settings.devices.lede'), 'malformed paired-alerts omits lede');
    assert.strictEqual(statesRetry.hidden, false, 'malformed paired-alerts keeps retry visible');
    pairedMode = 'error';
    await statesBound.load();
    assert.strictEqual(statesDevices.querySelector('[data-notice-devices]').getAttribute('data-notice-devices'), 'failed');
    assert.strictEqual(statesRetry.hidden, false, '503 paired-alerts keeps retry visible');
    pairedMode = 'populated';
    await statesBound.load();
    assert.ok(statesDevices.querySelector('[data-notice-pause]'));
    assert.strictEqual(statesRetry.hidden, true, 'populated paired-alerts hides retry');
  });

  await test('the settings test button records a local test and skips a native host', async () => {
    const doc = createDocument();
    const button = doc.createElement('button');
    button.id = 'notice-permission';
    const testButton = doc.createElement('button');
    testButton.id = 'notice-test';
    testButton.hidden = true;
    const result = doc.createElement('p');
    result.id = 'notice-test-result';
    result.hidden = true;
    doc.body.appendChild(button);
    doc.body.appendChild(testButton);
    doc.body.appendChild(result);
    const settings = fs.readFileSync(path.join(repo, 'core/crates/solstone-core-settings-web/assets/workspace.html'), 'utf8');
    const section = settings.slice(settings.indexOf('id="section-notices"'), settings.indexOf('id="section-about"'));
    const browser = section.slice(section.indexOf('data-notice-card="browser"'), section.indexOf('data-notice-card="devices"'));
    assert.ok(browser.includes('id="notice-test"'));
    assert.ok(browser.includes('hidden'));
    assert.ok(!browser.includes('this tab'));
    assert.ok(!browser.includes('another tab'));
    assert.ok(settings.includes('notes.presentTest'));
    let permission = 'granted';
    let embedded = false;
    const presentedRecords = [];
    let release;
    const gate = new Promise((resolve) => { release = resolve; });
    const fetch = router({
      'POST /api/notifications/test': async () => {
        await gate;
        return http(200, { v: 1, id: A, requested: true });
      },
    });
    const bound = SolNotice.bindNotices({
      document: doc,
      fetch,
      permission: () => permission,
      embedded: () => embedded,
      requestPermission: async () => { permission = 'granted'; },
      presentTest: async (record) => { presentedRecords.push(record); },
    });
    bound.label();
    assert.strictEqual(testButton.hidden, false);
    fire(testButton, 'click');
    fire(testButton, 'click');
    await new Promise((resolve) => setTimeout(resolve, 20));
    assert.strictEqual(fetch.calls.length, 1);
    release();
    await new Promise((resolve) => setTimeout(resolve, 20));
    assert.strictEqual(fetch.calls[0].method, 'POST');
    assert.strictEqual(fetch.calls[0].url, '/api/notifications/test');
    assert.deepStrictEqual(fetch.calls[0].body, { delivery: 'local' });
    assert.deepStrictEqual(presentedRecords, [{ id: A }]);
    assert.ok(result.textContent.includes('test.saved'));
    assert.ok(!fetch.calls.some((call) => call.url.includes('/api/push/test') || call.url.includes('/view')));
    embedded = true;
    bound.label();
    assert.strictEqual(testButton.hidden, true);
    const before = fetch.calls.length;
    fire(testButton, 'click');
    await new Promise((resolve) => setTimeout(resolve, 20));
    assert.strictEqual(fetch.calls.length, before);
    embedded = false;
    permission = 'default';
    bound.label();
    assert.strictEqual(testButton.hidden, true);
    fire(testButton, 'click');
    await new Promise((resolve) => setTimeout(resolve, 20));
    assert.strictEqual(fetch.calls.length, before);
    const refusedDoc = createDocument();
    const refusedButton = refusedDoc.createElement('button');
    refusedButton.id = 'notice-test';
    const refusedResult = refusedDoc.createElement('p');
    refusedResult.id = 'notice-test-result';
    refusedDoc.body.appendChild(refusedButton);
    refusedDoc.body.appendChild(refusedResult);
    const refusedFetch = router({
      'POST /api/notifications/test': () => http(404, { reason_code: 'not_found' }),
    });
    const refusedRecords = [];
    const refused = SolNotice.bindNotices({
      document: refusedDoc,
      fetch: refusedFetch,
      permission: () => 'granted',
      embedded: () => false,
      presentTest: async (record) => { refusedRecords.push(record); },
    });
    refused.label();
    fire(refusedButton, 'click');
    await new Promise((resolve) => setTimeout(resolve, 20));
    assert.strictEqual(refusedFetch.calls.length, 1);
    assert.deepStrictEqual(refusedRecords, []);
    assert.ok(refusedResult.textContent.includes('test.failed'));
    assert.ok(!refusedFetch.calls.some((call) => call.url.includes('/api/push/test') || call.url.includes('/view')));
  });

  await test('observe.describe uses the thinking label in list and detail and hides unmapped dotted kinds', async () => {
    const describe = item({
      id: A,
      kind: 'observe.describe',
      title: 'screen descriptions are paused',
      body: 'add an AI provider key to resume.',
      state: 'active',
      target: '/app/thinking',
    });
    const dotted = item({
      id: B,
      kind: 'internal.probe',
      title: 'other notice',
      body: 'details',
      state: 'active',
      target: '/app/settings',
    });
    const fetch = router({
      'GET /api/notifications': () => http(200, collection([describe, dotted])),
      ['GET /api/notifications/' + A]: () => http(200, { protocol_version: 1, item: describe, unread_total: 2 }),
      ['GET /api/notifications/' + B]: () => http(200, { protocol_version: 1, item: dotted, unread_total: 2 }),
      ['POST /api/notifications/' + A + '/view']: () => http(200, { protocol_version: 1, item: describe, unread_total: 1 }),
      ['POST /api/notifications/' + B + '/view']: () => http(200, { protocol_version: 1, item: dotted, unread_total: 0 }),
    });
    const page = await boot({ fetch, width: 800 });
    const rowA = rows(page.doc).find((node) => node.getAttribute('data-id') === A);
    const rowB = rows(page.doc).find((node) => node.getAttribute('data-id') === B);
    assert.strictEqual(rowA.querySelector('.notices-kind').textContent, 'journal.window.view.thinking.label');
    assert.ok(!rowA.textContent.includes('observe.describe'));
    assert.strictEqual(rowB.querySelector('.notices-kind'), null);
    assert.ok(!rowB.textContent.includes('internal.probe'));
    fire(rowA, 'click');
    await new Promise((resolve) => setTimeout(resolve, 20));
    const detailA = page.doc.querySelector('.notices-message');
    assert.strictEqual(detailA.querySelector('.notices-kind').textContent, 'journal.window.view.thinking.label');
    assert.ok(!detailA.textContent.includes('observe.describe'));
    fire(rowB, 'click');
    await new Promise((resolve) => setTimeout(resolve, 20));
    const detailB = page.doc.querySelector('.notices-message');
    assert.strictEqual(detailB.querySelector('.notices-kind'), null);
    assert.ok(!detailB.textContent.includes('internal.probe'));
  });

  await test('paired pause visibly disables all device toggles without dropping focus until the follow-up load returns', async () => {
    const settings = fs.readFileSync(path.join(repo, 'core/crates/solstone-core-settings-web/assets/workspace.html'), 'utf8');
    assert.ok(settings.includes('.btn-secondary:disabled'), 'settings styles disabled .btn-secondary buttons visibly');
    assert.ok(settings.includes('#section-notices, #section-trash'), 'settings busy rule covers #section-notices');
    assert.ok(settings.includes('#section-notices [data-notice-pause][aria-disabled="true"]:not([aria-busy="true"])'), 'settings dims sibling notice toggles while a write is out');
    const doc = createDocument();
    const devices = doc.createElement('div');
    devices.id = 'notice-devices';
    const retry = doc.createElement('button');
    retry.id = 'notice-devices-retry';
    retry.hidden = true;
    doc.body.appendChild(devices);
    doc.body.appendChild(retry);
    const state = { [A]: false, [B]: false };
    let releasePost = null;
    let releaseFollowupGet = null;
    let getCount = 0;
    let failNextPost = false;
    let failNextGet = false;
    const fetch = router({
      'GET /api/push/paired-alerts': async () => {
        getCount += 1;
        if (failNextGet) {
          failNextGet = false;
          return http(503, {});
        }
        if (getCount === 3) {
          await new Promise((resolve) => { releaseFollowupGet = resolve; });
        }
        return http(200, { items: [
          { label: "Maya's iPad", registered_at: '2026-03-01T18:04:00Z', this_device: false, handle: A, paused: state[A] },
          { label: 'Work Phone', registered_at: '2026-03-01T18:04:00Z', this_device: false, handle: B, paused: state[B] },
        ] });
      },
      'POST /api/push/paired-alerts': async ({ body }) => {
        if (failNextPost) {
          failNextPost = false;
          return 'throw';
        }
        if (body.handle === A && releasePost === null) {
          await new Promise((resolve) => { releasePost = resolve; });
        }
        state[body.handle] = body.paused;
        return http(200, { ok: true, paused: body.paused });
      },
    });
    const bound = SolNotice.bindNotices({ document: doc, fetch });
    await bound.load();
    const buttons = () => devices.querySelectorAll('[data-notice-pause]');
    assert.strictEqual(buttons().length, 2);
    assert.ok(!buttons()[0].disabled);
    assert.ok(!buttons()[1].disabled);
    buttons()[0].focus();
    fire(buttons()[0], 'click');
    await new Promise((resolve) => setTimeout(resolve, 10));
    // Clicked toggle stays focusable (not natively disabled) with aria-busy + aria-disabled; sibling has aria-disabled only.
    assert.ok(!buttons()[0].disabled);
    assert.ok(!buttons()[1].disabled);
    assert.strictEqual(doc.activeElement, buttons()[0]);
    assert.strictEqual(buttons()[0].getAttribute('aria-disabled'), 'true');
    assert.strictEqual(buttons()[0].getAttribute('aria-busy'), 'true');
    assert.strictEqual(buttons()[1].getAttribute('aria-disabled'), 'true');
    assert.strictEqual(buttons()[1].getAttribute('aria-busy'), null);
    fire(buttons()[1], 'click');
    assert.strictEqual(fetch.calls.filter((c) => c.method === 'POST').length, 1);
    // An overlapping external load mid-POST keeps newly rendered toggles visibly disabled.
    await bound.load();
    assert.ok(!buttons()[0].disabled);
    assert.ok(!buttons()[1].disabled);
    assert.strictEqual(buttons()[0].getAttribute('aria-disabled'), 'true');
    assert.strictEqual(buttons()[0].getAttribute('aria-busy'), 'true');
    assert.strictEqual(buttons()[1].getAttribute('aria-disabled'), 'true');
    assert.strictEqual(buttons()[1].getAttribute('aria-busy'), null);
    releasePost();
    await new Promise((resolve) => setTimeout(resolve, 20));
    // Follow-up load is still in flight; both toggles remain unavailable and clicks are blocked.
    assert.ok(releaseFollowupGet, 'follow-up GET started after POST settled');
    assert.strictEqual(buttons()[0].getAttribute('aria-disabled'), 'true');
    assert.strictEqual(buttons()[0].getAttribute('aria-busy'), 'true');
    assert.strictEqual(buttons()[1].getAttribute('aria-disabled'), 'true');
    fire(buttons()[1], 'click');
    assert.strictEqual(fetch.calls.filter((c) => c.method === 'POST').length, 1);
    releaseFollowupGet();
    await new Promise((resolve) => setTimeout(resolve, 20));
    assert.strictEqual(buttons()[0].getAttribute('aria-disabled'), null);
    assert.strictEqual(buttons()[1].getAttribute('aria-disabled'), null);
    assert.strictEqual(buttons()[0].getAttribute('aria-busy'), null);
    assert.strictEqual(buttons()[1].getAttribute('aria-busy'), null);
    assert.strictEqual(buttons()[0].getAttribute('data-notice-paused'), 'true');
    assert.strictEqual(buttons()[1].getAttribute('data-notice-paused'), 'false');
    // Focus restores to the toggled device button after renderPaired replaces the list.
    assert.strictEqual(doc.activeElement, buttons()[0]);
    // Once load finishes, clicking device B succeeds cleanly.
    fire(buttons()[1], 'click');
    await new Promise((resolve) => setTimeout(resolve, 20));
    assert.strictEqual(buttons()[1].getAttribute('data-notice-paused'), 'true');
    assert.strictEqual(buttons()[0].getAttribute('aria-disabled'), null);
    assert.strictEqual(buttons()[1].getAttribute('aria-disabled'), null);
    // Failure twin 1: thrown POST followed by GET 200 clears busy/disabled and keeps toggles usable.
    failNextPost = true;
    fire(buttons()[1], 'click');
    await new Promise((resolve) => setTimeout(resolve, 20));
    assert.ok(devices.querySelector('[role="status"]'));
    assert.strictEqual(buttons()[0].getAttribute('aria-disabled'), null);
    assert.strictEqual(buttons()[1].getAttribute('aria-disabled'), null);
    assert.strictEqual(buttons()[1].getAttribute('aria-busy'), null);
    // Failure twin 2: POST 200 followed by failed follow-up GET 503 clears busy, shows retry, and recovers.
    failNextGet = true;
    fire(buttons()[1], 'click');
    await new Promise((resolve) => setTimeout(resolve, 20));
    assert.strictEqual(retry.hidden, false);
    fire(retry, 'click');
    await new Promise((resolve) => setTimeout(resolve, 20));
    assert.strictEqual(retry.hidden, true);
    assert.strictEqual(buttons()[1].getAttribute('data-notice-paused'), 'false');
    assert.strictEqual(buttons()[1].getAttribute('aria-disabled'), null);
    assert.strictEqual(buttons()[1].getAttribute('aria-busy'), null);
    // A subsequent toggle works after recovery from both failures.
    fire(buttons()[0], 'click');
    await new Promise((resolve) => setTimeout(resolve, 20));
    assert.strictEqual(buttons()[0].getAttribute('data-notice-paused'), 'false');
    const postBodies = fetch.calls.filter((c) => c.method === 'POST').map((c) => c.body);
    assert.deepStrictEqual(postBodies, [
      { handle: A, paused: true },
      { handle: B, paused: true },
      { handle: B, paused: false },
      { handle: B, paused: false },
      { handle: A, paused: false },
    ]);
  });

  await test('device history kinds use the existing device label, omit open links, and keep unmapped underscore kinds hidden', async () => {
    const D = 'dddddddddddddddddddddddddddddddd';
    const E = 'eeeeeeeeeeeeeeeeeeeeeeeeeeeeeeee';
    const mac = item({
      id: A,
      kind: 'mac_update',
      title: 'mac title',
      body: 'mac body',
      state: 'event',
      target: null,
    });
    const perm = item({
      id: B,
      kind: 'windows_permission',
      title: 'permission title',
      body: 'permission body',
      state: 'event',
      target: null,
    });
    const stopped = item({
      id: C,
      kind: 'windows_stopped',
      title: 'stopped title',
      body: 'stopped body',
      state: 'resolved',
      target: null,
    });
    const offline = item({
      id: D,
      kind: 'windows_offline',
      title: 'offline title',
      body: 'offline body',
      state: 'event',
      target: null,
    });
    const unknown = item({
      id: E,
      kind: 'device_unknown',
      title: 'unknown title',
      body: 'unknown body',
      state: 'active',
      target: null,
    });
    const all = [mac, perm, stopped, offline, unknown];
    const routes = {
      'GET /api/notifications': () => http(200, collection(all)),
    };
    for (const row of all) {
      routes['GET /api/notifications/' + row.id] = () => http(200, { protocol_version: 1, item: row, unread_total: all.length });
      routes['POST /api/notifications/' + row.id + '/view'] = () => http(200, { protocol_version: 1, item: { ...row, read: true }, unread_total: all.length - 1 });
    }
    const fetch = router(routes);
    const page = await boot({ fetch, width: 800 });
    for (const row of [mac, perm, stopped, offline]) {
      const listRow = rows(page.doc).find((node) => node.getAttribute('data-id') === row.id);
      assert.strictEqual(listRow.querySelector('.notices-kind').textContent, 'journal.window.settings.field.label.device');
      assert.ok(!listRow.textContent.includes(row.kind));
      fire(listRow, 'click');
      await new Promise((resolve) => setTimeout(resolve, 20));
      const detail = page.doc.querySelector('.notices-message');
      assert.strictEqual(detail.getAttribute('data-id'), row.id);
      assert.strictEqual(detail.querySelector('.notices-kind').textContent, 'journal.window.settings.field.label.device');
      assert.ok(!detail.textContent.includes(row.kind));
      assert.strictEqual(detail.querySelector('[data-action="open"]'), null);
      if (row.state === 'resolved') {
        assert.strictEqual(detail.querySelector('.notices-state').textContent, 'journal.window.notifications.state.resolved');
      } else {
        assert.strictEqual(detail.querySelector('.notices-state'), null);
      }
    }
    const unknownRow = rows(page.doc).find((node) => node.getAttribute('data-id') === E);
    assert.strictEqual(unknownRow.querySelector('.notices-kind'), null);
    assert.ok(!unknownRow.textContent.includes('device_unknown'));
    fire(unknownRow, 'click');
    await new Promise((resolve) => setTimeout(resolve, 20));
    const unknownDetail = page.doc.querySelector('.notices-message');
    assert.strictEqual(unknownDetail.querySelector('.notices-kind'), null);
    assert.ok(!unknownDetail.textContent.includes('device_unknown'));
  });

  console.log('DOM CASES: ' + cases + ' passed');
}

main().catch((error) => {
  console.error(error);
  process.exit(1);
});
