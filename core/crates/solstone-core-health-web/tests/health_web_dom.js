// SPDX-License-Identifier: AGPL-3.0-only
// Copyright (c) 2026 sol pbc

const assert = require('assert');
const fs = require('fs');
const path = require('path');
const vm = require('vm');
const { webcrypto } = require('crypto');
const { loadWindowCatalog } = require('../../solstone-core-convey-shell/tests/journal_catalog_dom.js');
const { served, standings } = require('../../solstone-core-backup-web/tests/served_status.js');

const crateDir = process.argv[2];
assert.ok(crateDir, 'crate directory argument is required');
const dateFormatSource = fs.readFileSync(path.resolve(crateDir, '../solstone-core-convey-shell/assets/static/date_format.js'), 'utf8');
const shellScripts = ['api.js', 'store.js', 'continuity.js', 'views.js', 'writes.js', 'focus.js'].map(name => new vm.Script(
  fs.readFileSync(path.resolve(crateDir, '../solstone-core-convey-shell/assets/static', name), 'utf8'), { filename: name }));

class ClassList {
  constructor(element) {
    this.element = element;
    this.values = new Set();
  }

  setFromString(value) {
    this.values = new Set(String(value || '').split(/\s+/).filter(Boolean));
  }

  sync() {
    if (this.values.size) this.element.attributes.class = Array.from(this.values).join(' ');
    else delete this.element.attributes.class;
  }

  add(...names) {
    names.forEach((name) => this.values.add(name));
    this.sync();
  }

  remove(...names) {
    names.forEach((name) => this.values.delete(name));
    this.sync();
  }

  toggle(name, force) {
    const present = force === undefined ? !this.values.has(name) : force;
    if (present) this.values.add(name);
    else this.values.delete(name);
    this.sync();
    return present;
  }

  contains(name) {
    return this.values.has(name);
  }
}

function dataKey(attribute) {
  return attribute.slice(5).replace(/-([a-z])/g, (_, letter) => letter.toUpperCase());
}

function selectorMatches(element, selector) {
  const attributes = [...selector.matchAll(/\[([^\]=]+)(?:=["']?([^\]"']+)["']?)?\]/g)];
  const simple = selector.replace(/\[[^\]]+\]/g, '');
  const tag = simple.match(/^[a-zA-Z][\w-]*/);
  const id = simple.match(/#([\w-]+)/);
  const classes = [...simple.matchAll(/\.([\w-]+)/g)];
  if (tag && element.tagName !== tag[0].toUpperCase()) return false;
  if (id && element.id !== id[1]) return false;
  if (classes.some((match) => !element.classList.contains(match[1]))) return false;
  return attributes.every((match) => {
    if (!element.hasAttribute(match[1])) return false;
    return match[2] === undefined || element.getAttribute(match[1]) === match[2];
  });
}

function matchesSelector(element, selector) {
  return selector.split(',').some((part) => selectorMatches(element, part.trim()));
}

function queryAll(root, selector) {
  const pieces = selector.trim().split(/\s+/);
  let candidates = [root];
  let directChild = false;
  for (const piece of pieces) {
    if (piece === '>') {
      directChild = true;
      continue;
    }
    const next = [];
    for (const candidate of candidates) {
      if (directChild) {
        for (const kid of candidate.children) {
          if (matchesSelector(kid, piece)) next.push(kid);
        }
        continue;
      }
      // A loop, not a closure: a closure over `next` keeps the matches, and
      // through `parentNode` their tree, while the engine compiles it.
      const pending = [candidate];
      while (pending.length) {
        const node = pending.pop();
        if (node !== candidate && matchesSelector(node, piece)) next.push(node);
        const kids = node.children;
        for (let i = kids.length - 1; i >= 0; i -= 1) pending.push(kids[i]);
      }
    }
    directChild = false;
    candidates = next;
  }
  return candidates;
}

class Element {
  constructor(tagName, ownerDocument) {
    this.tagName = tagName.toUpperCase();
    this.ownerDocument = ownerDocument;
    this.attributes = {};
    this.children = [];
    this.parentElement = null;
    this.listeners = {};
    this.dataset = {};
    this.classList = new ClassList(this);
    this.style = {};
    this.value = '';
    this.disabled = false;
    this._textContent = '';
  }

  get id() { return this.getAttribute('id') || ''; }
  get isConnected() { return this === this.ownerDocument.body || Boolean(this.parentElement?.isConnected); }
  set id(value) { this.setAttribute('id', value); }
  get href() { return this.getAttribute('href') || ''; }
  set href(value) { this.setAttribute('href', value); }
  get className() { return this.getAttribute('class') || ''; }
  set className(value) { this.setAttribute('class', value); }
  get parentNode() { return this.parentElement; }
  get nextSibling() {
    if (!this.parentElement) return null;
    const siblings = this.parentElement.children;
    const idx = siblings.indexOf(this);
    return idx >= 0 && idx < siblings.length - 1 ? siblings[idx + 1] : null;
  }
  get open() { return this.hasAttribute('open'); }
  set open(value) { if (value) this.setAttribute('open', ''); else this.removeAttribute('open'); }
  get hidden() { return this.hasAttribute('hidden'); }
  set hidden(value) { if (value) this.setAttribute('hidden', ''); else this.removeAttribute('hidden'); }
  get textContent() {
    if (this.children.length > 0) {
      return this.children.map((c) => c.textContent).join('');
    }
    return this._textContent;
  }
  set textContent(value) {
    this.children = [];
    this._textContent = String(value);
  }
  set innerHTML(value) {
    assert.strictEqual(value, '', 'this DOM harness uses element APIs for content');
    this.replaceChildren();
  }

  setAttribute(name, value) {
    this.attributes[name] = String(value);
    if (name === 'class') this.classList.setFromString(value);
    if (name.startsWith('data-')) this.dataset[dataKey(name)] = String(value);
  }

  getAttribute(name) {
    if (name.startsWith('data-')) {
      return Object.prototype.hasOwnProperty.call(this.dataset, dataKey(name)) ? this.dataset[dataKey(name)] : null;
    }
    return Object.prototype.hasOwnProperty.call(this.attributes, name) ? this.attributes[name] : null;
  }

  hasAttribute(name) { return this.getAttribute(name) !== null; }

  removeAttribute(name) {
    delete this.attributes[name];
    if (name === 'class') this.classList.setFromString('');
    if (name.startsWith('data-')) delete this.dataset[dataKey(name)];
  }

  appendChild(child) {
    if (child.tagName === '#DOCUMENT-FRAGMENT') {
      child.children.splice(0).forEach((node) => this.appendChild(node));
      return child;
    }
    child.parentElement = this;
    this.children.push(child);
    return child;
  }

  append(...children) {
    children.forEach((child) => this.appendChild(
      typeof child === 'string' ? this.ownerDocument.createTextNode(child) : child));
  }
  prepend(child) {
    if (child.parentElement) child.parentElement.removeChild(child);
    child.parentElement = this;
    this.children.unshift(child);
  }

  replaceChildren(...children) {
    this.children.forEach((child) => { child.parentElement = null; });
    this.children = [];
    this.append(...children);
  }

  removeChild(child) {
    this.children = this.children.filter(item => item !== child);
    child.parentElement = null;
    return child;
  }

  remove() { if (this.parentElement) this.parentElement.removeChild(this); }

  insertBefore(node, child) {
    if (node.parentElement) node.parentElement.removeChild(node);
    node.parentElement = this;
    if (!child) {
      this.children.push(node);
    } else {
      const idx = this.children.indexOf(child);
      if (idx === -1) this.children.push(node);
      else this.children.splice(idx, 0, node);
    }
    return node;
  }

  querySelector(selector) { return queryAll(this, selector)[0] || null; }
  querySelectorAll(selector) { return queryAll(this, selector); }
  matches(selector) { return matchesSelector(this, selector); }

  closest(selector) {
    let current = this;
    while (current) {
      if (current.matches(selector)) return current;
      current = current.parentElement;
    }
    return null;
  }

  addEventListener(type, listener) { (this.listeners[type] ||= []).push(listener); }
  removeEventListener(type, listener) {
    this.listeners[type] = (this.listeners[type] || []).filter((candidate) => candidate !== listener);
  }

  dispatchEvent(event) {
    event.target ||= this;
    event.currentTarget = this;
    for (const listener of this.listeners[event.type] || []) listener.call(this, event);
    if (event.bubbles && !event.cancelBubble && this.parentElement) this.parentElement.dispatchEvent(event);
    return !event.defaultPrevented;
  }

  focus() { this.ownerDocument.activeElement = this; }
  click() {
    if (this.tagName === 'A' && this.download) {
      this.ownerDocument.downloads.push({
        url: this.href,
        name: this.download,
        connected: this.isConnected,
        element: this,
      });
    }
    this.dispatchEvent(domEvent('click', true));
  }
  scrollIntoView() { this.scrolledIntoView = true; }
  // A box while it and every ancestor are shown and it is in the page.
  getClientRects() {
    for (let node = this; node; node = node.parentElement) if (node.hidden) return [];
    return this.isConnected ? [{}] : [];
  }
}

class Document {
  constructor() {
    this.readyState = 'complete';
    this.documentElement = new Element('html', this);
    this.body = new Element('body', this);
    this.documentElement.appendChild(this.body);
    this.activeElement = this.body;
    this.listeners = {};
    this.downloads = [];
  }

  createElement(tagName) { return new Element(tagName, this); }
  createDocumentFragment() { return new Element('#document-fragment', this); }
  createTextNode(text) {
    const node = new Element('#text', this);
    node.textContent = text;
    return node;
  }
  getElementById(id) { return this.querySelector('#' + id); }
  querySelector(selector) {
    if (selector === 'body') return this.body;
    return this.documentElement.querySelector(selector);
  }
  querySelectorAll(selector) { return this.documentElement.querySelectorAll(selector); }
  addEventListener(type, listener) { (this.listeners[type] ||= []).push(listener); }
  removeEventListener(type, listener) {
    this.listeners[type] = (this.listeners[type] || []).filter((candidate) => candidate !== listener);
  }
  dispatchEvent(event) {
    for (const listener of this.listeners[event.type] || []) listener.call(this, event);
    return true;
  }
}

function loadHealthSource() {
  return fs.readFileSync(path.join(crateDir, 'assets/static/health.js'), 'utf8');
}

function createHealthDOM() {
  const doc = new Document();
  const backlogVerdict = doc.createElement('div');
  backlogVerdict.id = 'backlogVerdict';

  const verdictLine = doc.createElement('p');
  verdictLine.setAttribute('class', 'backlog-verdict-line');
  backlogVerdict.appendChild(verdictLine);

  const unfinishedLine = doc.createElement('p');
  unfinishedLine.setAttribute('class', 'backlog-unfinished-line');
  unfinishedLine.hidden = true;
  backlogVerdict.appendChild(unfinishedLine);

  const searchLine = doc.createElement('p');
  searchLine.setAttribute('class', 'backlog-search-line');
  searchLine.hidden = true;
  backlogVerdict.appendChild(searchLine);

  doc.body.appendChild(backlogVerdict);

  const stuckRowsContainer = doc.createElement('div');
  stuckRowsContainer.setAttribute('data-backlog-stuck-rows', '');
  const rowsHost = doc.createElement('div');
  rowsHost.setAttribute('data-backlog-rows', '');
  stuckRowsContainer.appendChild(rowsHost);
  doc.body.appendChild(stuckRowsContainer);

  return doc;
}

let cases = 0;
const asyncCases = [];
function test(name, fn) {
  cases += 1;
  asyncCases.push(async () => {
    try {
      await fn();
    } catch (err) {
      console.error(`FAILED: ${name}`);
      throw err;
    }
  });
}

// A reply as a stub gives it (`ok`, `status`, `json()`), with what the shell
// reads besides. A real Response is left as it is.
function shellReply(reply, url) {
  if (reply instanceof Response) return reply;
  return Object.assign(Object.create(reply), {
    status: reply.status ?? (reply.ok ? 200 : 500), statusText: '', redirected: false, url, headers: new Headers(), body: null,
    text: async () => (reply.json ? JSON.stringify(await reply.json()) : ''),
  });
}

// The shell's own reads, changes, returns and focus under the page's code. What
// a case puts in place of `fetch` stands for the journal.
const shells = new WeakMap();
function loadShell(context) {
  const { window } = context;
  if (!context.document || window.SolWrites) return;
  const links = new Set();
  const shell = {
    lost: false,
    answers: true,
    async link(up) {
      shell.lost = !up;
      shell.answers = up;
      links.forEach(fn => fn(!up));
      for (let i = 0; i < 6; i += 1) await new Promise(resolve => setImmediate(resolve));
    },
    // The error of a read nobody answered, and of one answered with an error.
    missed: () => window.apiJson('/missed', { retry: false }).then(() => assert.fail('it answered'), error => error),
    failed: () => window.apiJson('/failed', { retry: false }).then(() => assert.fail('it answered'), error => error),
  };
  shells.set(context, shell);
  let journal = context.fetch;
  const ask = async (url, options) => {
    if (url === '/missed') throw new Error('no answer');
    if (url === '/failed') return shellReply({ ok: false, json: async () => ({ error: 'unreadable' }) }, url);
    return shellReply(await journal(url, options), url);
  };
  Object.defineProperty(context, 'fetch', { configurable: true, enumerable: true, get: () => ask, set: (fn) => { journal = fn; } });
  for (const [name, value] of Object.entries({ AbortController, AbortSignal, DOMException, Headers, URL, URLSearchParams, setTimeout, clearTimeout })) {
    if (!(name in context)) context[name] = value;
  }
  window.setTimeout ??= setTimeout;
  window.clearTimeout ??= clearTimeout;
  window.addEventListener ??= () => {};
  window.location ??= {};
  window.location.pathname ??= '/app/health/';
  window.crypto ??= webcrypto;
  window.SolQuestion ??= { ask: async () => null };
  window.appEvents = {
    linkLost: () => shell.lost,
    onLink: (fn) => { links.add(fn); return () => links.delete(fn); },
    verify: async () => shell.answers,
    ...window.appEvents,
  };
  shellScripts.forEach(script => script.runInContext(context));
  // A case that runs a part of the view's script gets a context as a mount does.
  window.SolViews.register('health', { mount(ctx) { context.ctx = ctx; } });
  window.SolViews.mount('health');
}

// What the journal answers when it takes a change.
const TOOK = {
  retry: { status: 'saved', message: 'your retry request is saved' },
  day: { status: 'queued', day: '20261120' },
  pause: { ok: true, paused: true },
  settings: { config: {}, key_validation: {}, success: true },
  search: (action) => ({ status: 'queued', action, supervisor_notified: true }),
};
const heldReply = (message) => ({ ok: false, status: 409, json: async () => ({ status: 'held', message }) });

// The readings the headline rests on besides its own, with nothing wrong in them.
function readWell(context, brain = { state: 'ready' }, others = ['state', 'devices', 'backup']) {
  context.brainRead = brain;
  context.otherReads = others.map(name => [name, name === 'state' ? { backlog: { not_yet: null, freshness: { state: 'fresh' } }, work: { inventory: {} } } : {}]);
  vm.runInContext("answered('brain', brainRead); otherReads.forEach(([name, value]) => answered(name, value))", context);
}

// The page's own read of the state, over a part of the page. What that part
// doesn't have draws nothing.
function loadStateRead(context) {
  for (const name of ['renderStoragePrivacy', 'renderWorkProgress', 'renderIntegrityCard', 'keepReceipt', 'drawIntegrity', 'renderBacklogState',
    'renderAgentErrorsState', 'seedAgentErrors', 'renderHealthStateError', 'updateStatusSummary', 'loadMediaBacklog', 'reportHealthReady']) {
    if (typeof context[name] !== 'function') context[name] = () => {};
  }
  context.elements ??= {};
  context.logHealthError ??= () => {};
  vm.runInContext(sourceBlock(loadHealthSource(), 'function loadHealthState(', 'function renderStoragePrivacy('), context);
}

function loadHealthCatalog(context) {
  loadWindowCatalog(context);
  loadShell(context);
  // How the page was opened, for the parts of it that ask: afresh.
  Object.assign(context, { kept: null, cameBack: false });
  vm.runInContext(sourceBlock(loadHealthSource(), 'function renderCount(', 'function logHealthError('), context);
}

function extractRenderFunctions(source) {
  // Extract renderBacklogState and renderBacklogVerdict
  const start = source.indexOf('function renderBacklogVerdict(');
  const end = source.indexOf('function renderMediaBacklog(');
  assert.ok(start >= 0 && end > start, 'renderBacklog functions found in health.js');
  return source.slice(start, end);
}

const healthCode = extractRenderFunctions(loadHealthSource());

function createEnvironment() {
  const doc = createHealthDOM();
  const context = vm.createContext({
    reportHealthReady() {},
    document: doc,
    state: {},
    renderHeldWork: () => {},
    window: { createViewReady: () => () => {},
      location: { href: '' },
    },
    console,
    encodeURIComponent,
    Number,
    String,
    Array,
    Object,
  });
  loadHealthCatalog(context);
  vm.runInContext(dateFormatSource, context);
  context.window.JournalFormat.day = (d) => `Apr 3, 2026`;

  const glue = `
    let backlogCopy = {};
    function clearHealthStateError() {}
    ${healthCode}
  `;
  vm.runInContext(glue, context);
  return { doc, context };
}

test('unfinished activities renders single day with template_one', async () => {
  const { doc, context } = createEnvironment();
  const payload = {
    verdict: "your journal's caught up.",
    unfinished_activities: { activities: 1, day_count: 1, oldest_day: "20260403" },
    copy: {
      unfinished_template_one: "an activity from {day} couldn't finish processing",
      unfinished_template_many_one_day: "{n} activities from {day} couldn't finish processing",
      unfinished_template_many_days: "{n} activities couldn't finish processing. oldest: {day}",
    },
  };
  context.payload = payload;
  vm.runInContext('renderBacklogState(payload, null);', context);

  const unfinishedLine = doc.querySelector('#backlogVerdict .backlog-unfinished-line');
  assert.strictEqual(unfinishedLine.hidden, false);
  const link = unfinishedLine.querySelector('a');
  assert.ok(link, 'link is rendered');
  assert.strictEqual(link.textContent, "an activity from Apr 3, 2026 couldn't finish processing →");
  assert.strictEqual(link.getAttribute('href'), '/app/thinking/#runs/20260403');
});

test('unfinished activities with missing template renders nothing', async () => {
  const { doc, context } = createEnvironment();
  const payload = {
    verdict: "your journal's caught up.",
    unfinished_activities: { activities: 1, day_count: 1, oldest_day: "20260403" },
    copy: {}, // No templates
  };
  context.payload = payload;
  vm.runInContext('renderBacklogState(payload, null);', context);

  const unfinishedLine = doc.querySelector('#backlogVerdict .backlog-unfinished-line');
  assert.strictEqual(unfinishedLine.hidden, true);
  assert.strictEqual(unfinishedLine.children.length, 0);
});

test('unfinished activities renders multiple activities across multiple days', async () => {
  const { doc, context } = createEnvironment();
  const payload = {
    verdict: "your journal's caught up.",
    unfinished_activities: { activities: 3, day_count: 2, oldest_day: "20260401" },
    copy: {
      unfinished_template_many_days: "{n} activities couldn't finish processing. oldest: {day}",
    },
  };
  context.payload = payload;
  vm.runInContext('renderBacklogState(payload, null);', context);

  const unfinishedLine = doc.querySelector('#backlogVerdict .backlog-unfinished-line');
  assert.strictEqual(unfinishedLine.hidden, false);
  const link = unfinishedLine.querySelector('a');
  assert.ok(link);
  assert.strictEqual(link.textContent, "3 activities couldn't finish processing. oldest: Apr 3, 2026 →");
});

test('search index line renders when present and hides when absent', async () => {
  const { doc, context } = createEnvironment();
  const searchIndex = {
    state: 'failing',
    text: "some journal updates couldn't be added to search.",
  };
  context.payload = { verdict: "your journal's caught up." };
  context.searchIndex = searchIndex;
  vm.runInContext('renderBacklogState(payload, searchIndex);', context);

  const searchLine = doc.querySelector('#backlogVerdict .backlog-search-line');
  assert.strictEqual(searchLine.hidden, false);
  assert.strictEqual(
    searchLine.textContent,
    "some journal updates couldn't be added to search.",
  );

  vm.runInContext('renderBacklogState(payload, { state: "unknown", text: "" });', context);
  assert.strictEqual(searchLine.hidden, true);

  vm.runInContext('renderBacklogState(payload, null);', context);
  assert.strictEqual(searchLine.hidden, true);
});

test('the last search check lists only what it changed', () => {
  const { doc, context } = createEnvironment();
  const { render, cardinalQuantity } = context.window.JournalI18n;
  const counted = (id, count) => render('journal.window.health.search.' + id, [['count', String(count)], ['quantity', cardinalQuantity(count)]]);
  const searchLine = doc.querySelector('#backlogVerdict .backlog-search-line');
  const draw = (index) => {
    context.searchIndex = { state: 'ok', text: 'search status.', index: { queued: 0, failed_deletions: 0, check_indexed: 0, check_removed: 0, ...index } };
    vm.runInContext('renderBacklogState({}, searchIndex);', context);
    return searchLine.textContent;
  };
  // A check on time isn't news; one that's overdue is, with what it last did.
  assert.strictEqual(draw({ last_finished_check_at_ms: Date.now() - 60000, check_indexed: 1 }), 'search status.');
  const quiet = draw({ check_overdue: true, last_finished_check_at_ms: Date.now() - 60000 });
  assert.ok(quiet.includes(render('journal.window.health.search.checked.recent')), quiet);
  assert.ok(!quiet.includes(counted('checked.updated', 0)) && !quiet.includes(counted('checked.removed', 0)), quiet);
  const busy = draw({ check_overdue: true, last_finished_check_at_ms: Date.now() - 2.5 * 3600000, check_indexed: 1, check_removed: 4 });
  for (const part of [counted('checked.elapsed', 2), counted('checked.updated', 1), counted('checked.removed', 4)]) {
    assert.ok(busy.includes(part), `${part} in ${busy}`);
  }
});

function extractGlanceFunction(source) {
  const start = source.indexOf('function queuedWorkHolds(');
  const end = source.indexOf('function formatGlanceSentence(');
  assert.ok(start >= 0 && end > start, 'selectGlanceSentence found in health.js');
  return source.slice(start, end);
}

function glanceFor(crashed, staleHeartbeats, searchIndex = null, attention = {}) {
  const context = vm.createContext({
    reportHealthReady() {}, Array, Object, String, Number, Math, Set, Map, window: {} });
  loadHealthCatalog(context);
  context.crashedEntries = crashed;
  context.staleHeartbeats = staleHeartbeats;
  context.searchIndex = searchIndex;
  readWell(context, attention.brain);
  context.deviceVerdict = attention.device || null;
  context.clients = attention.clients || [];
  context.backup = attention.backup || { tone: 'neutral' };
  context.checking = Boolean(attention.checking);
  vm.runInContext(`
    const connectError = false;
    const GLANCE_DEVICES_ACTION = {};
    const STALE_MS = 1;
    const SERVICE_NAMES = {};
    function serviceName(internal) { return String(internal || '').replace(/[_:-]+/g, ' '); }
    function selectDeviceVerdict() { return deviceVerdict; }
    function relativeTime() { return ''; }
    function ageAgo() { return ''; }
    const state = {
      agents: new Map(), imports: new Map(), clients: new Map(clients), services: new Map([['observe', {}]]),
      crashed: new Map(crashedEntries.map(name => [name, {}])),
      health: { stale_heartbeats: staleHeartbeats },
      searchIndex,
      connected: true, heldWorkCurrent: true, heldWorkSnapshot: null,
      backupView: backup, searchChecking: checking,
    };
    ${extractGlanceFunction(loadHealthSource())}
    result = selectGlanceSentence(state, 0);
  `, context);
  return context.result;
}

test('a stale check-in is not counted as a failing service', async () => {
  const both = glanceFor(['observe'], ['work-laptop (/home/owner/journal)']);
  assert.strictEqual(both.key, 'HEALTH_GLANCE_SERVICE_ATTENTION');
  assert.ok(!both.vars.services.includes('laptop'), both.vars.services);

  const staleOnly = glanceFor([], ['work-laptop (/home/owner/journal)']);
  assert.strictEqual(staleOnly.key, 'HEALTH_GLANCE_CHECKIN_STALE');
  assert.strictEqual(staleOnly.vars.run, 'work-laptop (/home/owner/journal)');

  const none = glanceFor([], []);
  assert.strictEqual(none.key, 'HEALTH_GLANCE_OK');
});

test('failing search prevents an otherwise healthy headline; catching up does not', async () => {
  const failing = { state: 'failing', text: 'search needs attention' };
  const selection = glanceFor([], [], failing);
  assert.notStrictEqual(selection.key, 'HEALTH_GLANCE_OK');
  assert.strictEqual(selection.vars.headline, failing.text);
  for (const searchState of ['ok', 'behind', 'building']) {
    assert.strictEqual(glanceFor([], [], { state: searchState, text: 'search line' }).key, 'HEALTH_GLANCE_OK');
  }
  assert.strictEqual(glanceFor(['observe'], [], { state: 'failing', text: 'search needs attention' }).key, 'HEALTH_GLANCE_SERVICE_ATTENTION');
  const search = { state: 'failing', text: 'search needs attention' };
  const thinking = glanceFor([], [], search, { brain: { state: 'blocked', headline: 'thinking needs attention' } });
  assert.strictEqual(thinking.vars.headline, 'thinking needs attention');
  const device = { key: 'HEALTH_GLANCE_DEVICE_FAILING', vars: { device: 'work laptop' } };
  assert.strictEqual(glanceFor([], [], search, { device }).key, device.key);
  const quietClient = glanceFor([], [], search, { clients: [['work laptop', { lastSeen: -10 }]] });
  assert.strictEqual(quietClient.vars.headline, search.text);
  const clients = [['old', { lastSeen: -10 }]];
  for (const key of ['HEALTH_GLANCE_DEVICE_SILENT','HEALTH_GLANCE_DEVICE_SILENT_NO_AGE','HEALTH_GLANCE_DEVICES_SILENT']) {
    const quiet = { key };
    const backup = { tone: 'attention', text: 'backup stopped' };
    assert.strictEqual(glanceFor([], [], null, { device: quiet, clients, backup }).key, 'HEALTH_GLANCE_BACKUP');
    assert.strictEqual(glanceFor([], [], null, { device: quiet, clients }).key, key);
  }
  for (const setup of [{ progressing: true }, { reason_code: 'thinking_engine_not_chosen' }]) {
    const brain = { state: 'blocked', headline: 'setup', ...setup };
    assert.strictEqual(glanceFor([], [], null, { brain, device }).key, device.key);
    assert.strictEqual(glanceFor([], [], null, { brain, clients }).key, 'HEALTH_GLANCE_CLIENT_SILENT');
    assert.strictEqual(glanceFor([], [], null, { brain, checking: true }).key, 'HEALTH_GLANCE_CHECKING');
    const unknown = { key: 'HEALTH_GLANCE_DEVICES_UNAVAILABLE' };
    assert.strictEqual(glanceFor([], [], null, { brain, device: unknown }).key, unknown.key);
    const selected = glanceFor([], [], null, { brain });
    assert.strictEqual(selected.key, 'HEALTH_GLANCE_BRAIN_SETUP');
    assert.strictEqual(selected.vars.headline, brain.headline);
  }
});

test('folder privacy needs an explicit choice and quiets only after it is saved', async () => {
  const { context, doc } = createEnvironment();
  const section = doc.createElement('section');
  section.id = 'storagePrivacy';
  const message = doc.createElement('p'); message.setAttribute('data-storage-privacy-message', '');
  const button = doc.createElement('button'); button.setAttribute('data-storage-privacy-consent', '');
  const result = doc.createElement('p'); result.setAttribute('data-storage-privacy-result', '');
  section.appendChild(message); section.appendChild(button); section.appendChild(result); doc.body.appendChild(section);
  context.state = {};
  context.updateStatusSummary = () => {};
  const source = loadHealthSource();
  vm.runInContext(sourceBlock(source, 'function renderStoragePrivacy(', 'let timeoutFired'), context);
  const privacy = { private: false, consented: false, filesystem_type: 'fat', message: 'unprotected' };
  context.privacy = privacy;
  let posts = 0;
  context.fetch = async (url, options) => {
    posts += 1;
    assert.strictEqual(url, '/app/health/api/storage-privacy/consent');
    assert.strictEqual(options.method, 'POST');
    assert.deepStrictEqual(JSON.parse(options.body), { filesystem_type: 'fat' });
    return { ok: true, json: async () => ({ ...privacy, consented: true, message: 'chosen' }) };
  };
  vm.runInContext('renderStoragePrivacy(privacy)', context);
  assert.strictEqual(section.hidden, false);
  assert.strictEqual(button.hidden, false);
  assert.strictEqual(posts, 0);
  await button.onclick();
  assert.strictEqual(posts, 1);
  assert.strictEqual(button.hidden, true);
  assert.strictEqual(context.state.storagePrivacy.consented, true);
  vm.runInContext('renderStoragePrivacy(privacy)', context);
  context.fetch = async () => ({ ok: false, status: 409, json: async () => ({ error: 'save failed' }) });
  await button.onclick();
  assert.strictEqual(result.hidden, false);
  assert.strictEqual(result.textContent, 'save failed', 'the journal says why');
  assert.strictEqual(button.hidden, false);
  assert.strictEqual(context.state.storagePrivacy.consented, false);
});

test('loaded search status reaches the headline and survives a later state-read error', async () => {
  const { context } = createEnvironment();
  const source = loadHealthSource();
  const loaderStart = source.indexOf('function loadHealthState(');
  const loaderEnd = source.indexOf('let timeoutFired', loaderStart);
  const errorsStart = source.indexOf('function renderAgentErrorsState(');
  const errorsEnd = source.indexOf('function renderMediaBacklog(', errorsStart);
  assert.ok(loaderStart >= 0 && loaderEnd > loaderStart && errorsStart >= 0 && errorsEnd > errorsStart);
  context.state = {};
  context.elements = {};
  context.loadMediaBacklog = () => {};
  context.renderWorkProgress = () => {};
  context.seedAgentErrors = () => {};
  context.updateStatusSummary = () => { context.selection = glanceFor([], [], context.state.searchIndex); };
  context.renderHealthStateError = (error) => { context.readError = error; };
  const search = { state: 'failing', text: 'search needs attention' };
  Object.assign(context, { renderStoragePrivacy() {}, keepReceipt() {}, drawIntegrity() {} });
  context.window.apiJson = async (route) => {
    assert.strictEqual(route, '/app/health/api/state');
    return { backlog: {}, search_index: search, agent_errors: {} };
  };
  vm.runInContext(source.slice(errorsStart, errorsEnd) + source.slice(loaderStart, loaderEnd), context);
  await vm.runInContext('loadHealthState()', context);
  assert.strictEqual(context.state.searchIndex, search);
  assert.notStrictEqual(context.selection.key, 'HEALTH_GLANCE_OK');
  assert.strictEqual(context.selection.vars.headline, search.text);
  const readError = new Error('state unavailable');
  context.window.apiJson = async () => { throw readError; };
  await vm.runInContext('loadHealthState()', context);
  assert.strictEqual(context.readError, readError);
  assert.strictEqual(context.state.searchIndex, search);
});

function sourceBlock(source, startToken, endToken) {
  const start = source.indexOf(startToken);
  const end = source.indexOf(endToken, start);
  assert.ok(start >= 0 && end > start, `production block found: ${startToken}`);
  return source.slice(start, end);
}

function vitalsSweepEnvironment() {
  const source = loadHealthSource();
  const timers = [];
  const handlers = [];
  const context = vm.createContext({
    sweeps: 0,
    state: { crashed: new Map() },
    window: {
      appEvents: {
        listen() {},
        onConnectionState(fn) {
          handlers.push(fn);
          fn({ connected: false, state: 'disconnected' });
        },
      },
    },
    setTimeout: (fn, ms) => { timers.push({ fn, ms }); return timers.length; },
  });
  context.ctx = { onDispose() {}, onConnectionState: (fn) => context.window.appEvents.onConnectionState(fn) };
  vm.runInContext(`
    let timeoutFired = false;
    function sweepUnresolvedSkeletons() { if (timeoutFired) return; timeoutFired = true; sweeps += 1; }
    function invalidateRealtime() {}
    function handleEvent() {}
    ${sourceBlock(source, '// The supervisor reports status every 5 s', '// Utility functions')}
    ${sourceBlock(source, 'function initHealthRealtime() {', 'function initHealth() {')}
    initHealthRealtime();
  `, context);
  const emit = (state) => handlers.forEach((fn) => fn({ connected: state === 'connected', state }));
  return { context, timers, emit };
}

test('vitals stay loading while the stream opens, and time out 7 s after it connects', async () => {
  const env = vitalsSweepEnvironment();
  assert.strictEqual(env.timers.length, 0, 'no clock before the stream is attempted');
  env.emit('connecting');
  assert.strictEqual(env.timers.length, 0, 'a slow stream open is still loading');
  assert.strictEqual(env.context.sweeps, 0);
  env.emit('connected');
  assert.strictEqual(env.timers.length, 1);
  assert.strictEqual(env.timers[0].ms, 7000);
  env.emit('connected');
  assert.strictEqual(env.timers.length, 1, 'armed once');
  env.timers[0].fn();
  assert.strictEqual(env.context.sweeps, 1);
});

test('vitals turn unavailable at once when the stream fails', async () => {
  const env = vitalsSweepEnvironment();
  env.emit('connecting');
  env.emit('disconnected');
  assert.strictEqual(env.context.sweeps, 1, 'a failed stream leaves nothing on its way');
  assert.strictEqual(env.timers.length, 0);
});

function createDeviceEnvironment() {
  const source = loadHealthSource();
  const doc = new Document();
  const elements = {};
  const observeCode = sourceBlock(source, 'function observeQuietState(', 'function updateClients(');
  const names = new Set(['registeredClientsCard', 'registeredClientsStrip',
    ...Array.from(observeCode.matchAll(/elements\.(\w+)/g), match => match[1])]);
  for (const name of names) {
    elements[name] = doc.createElement('div');
    elements[name].id = name;
    if (name !== 'registeredClientsStrip') doc.body.appendChild(elements[name]);
  }
  elements.registeredClientsCard.appendChild(elements.registeredClientsStrip);
  const observeCard = doc.createElement('div');
  observeCard.className = 'observe-card';
  doc.body.appendChild(observeCard);
  const heading = doc.createElement('p');
  heading.className = 'surface-state-heading';
  elements.observeEmpty.appendChild(heading);
  const clock = { now: 120000 };
  class ControlledDate extends Date { static now() { return clock.now; } }
  const state = {
    registeredClients: null, registeredClientsObservedAt: null,
    clients: new Map(), localHost: 'local', hostCapabilities: {desktop_capture: true}, agents: new Map(), imports: new Map(),
    services: new Map([['observe', {}]]), crashed: new Map(), health: {}, connected: true,
    heldWorkCurrent: true, heldWorkSnapshot: null,
    backupView: { tone: 'neutral' },
  };
  const context = vm.createContext({
    reportHealthReady() {},
    document: doc, elements, state, Date: ControlledDate, clock, console: { warn() {} },
    window: { createViewReady: () => () => {}, location: { hash: '' } },
    requestAnimationFrame: fn => fn(), CustomEvent: class { constructor(type) { this.type = type; } },
    STALE_MS: 30000, connectError: false, updateClients() {},
    serviceName: value => value, relativeTime: value => String(value), ageAgo: value => String(value),
    fetch: async () => ({ ok: true, json: async () => ({ clients: [] }) }),
    // A read's own second tries come at once; its limits don't.
    setTimeout: (fn, ms) => setTimeout(fn, ms < 10000 ? 0 : ms), clearTimeout,
  });
  loadHealthCatalog(context);
  readWell(context, undefined, ['state', 'backup']);
  vm.runInContext(dateFormatSource, context);
  context.updateStatusSummary = () => {
    context.selection = vm.runInContext('selectGlanceSentence(state, Date.now())', context);
  };
  vm.runInContext([
    sourceBlock(source, 'const HEALTH_GLANCE_COPY =', 'let backlogCopy ='),
    sourceBlock(source, 'function registeredClientName(', 'function formatGlanceSentence('),
    sourceBlock(source, 'const sinceDay =', 'let devicesDeepLinkScrolled ='),
    observeCode,
    sourceBlock(source, 'let devicesDeepLinkScrolled =', '// Update cortex grid'),
  ].join('\n'), context);
  const verdict = () => vm.runInContext('selectGlanceSentence(state, Date.now())', context);
  const render = () => vm.runInContext('renderRegisteredClients(state.registeredClients)', context);
  const observe = () => vm.runInContext('updateObserve()', context);
  const load = async clients => {
    context.fetch = async route => {
      assert.strictEqual(route, '/app/network/api/clients');
      return { ok: true, json: async () => ({ clients }) };
    };
    await vm.runInContext('loadRegisteredClients()', context);
  };
  return { context, doc, elements, state, clock, verdict, render, observe, load };
}

function device(cid, sourceDelivery = null) {
  return { cid, display_label: cid, capture_state: 'active', failing: false, source_delivery: sourceDelivery };
}

// The journal answers the device list with an error.
async function failedDevices(env) {
  env.context.readError = await shells.get(env.context).failed();
  vm.runInContext("missed('devices', readError)", env.context);
}

function rejection(reason = 'synthetic-rejection') {
  return { state: 'needs_attention', ingest_rejection: { active_count: 1, reason_code: reason } };
}

test('source rejection stays visible through sibling success and clears only with that source', async () => {
  const env = createDeviceEnvironment();
  for (const sources of [{ audio: rejection() }, { audio: rejection(), location: { state: 'current' } }]) {
    await env.load([device('phone', sources)]);
    assert.strictEqual(env.verdict().key, 'HEALTH_GLANCE_DEVICE_FAILING');
    assert.ok(env.verdict().vars.device.includes('audio'));
    const rows = env.doc.querySelectorAll('.registered-client-row');
    assert.strictEqual(rows.length, 1);
    assert.ok(rows[0].querySelector('.registered-client-detail').textContent.includes('audio'));
    assert.ok(rows[0].querySelector('.registered-client-tech').textContent.includes('synthetic-rejection'));
    assert.strictEqual(rows[0].querySelector('a').getAttribute('href'), '/app/network/devices/phone');
  }
  await env.load([device('phone', { audio: rejection(), location: { state: 'current', elapsed_ms: 0 } })]);
  assert.strictEqual(env.verdict().key, 'HEALTH_GLANCE_DEVICE_FAILING');
  await env.load([device('phone', { audio: { state: 'current' }, location: { state: 'current' } })]);
  assert.strictEqual(env.verdict().key, 'HEALTH_GLANCE_OK');
  assert.strictEqual(env.doc.querySelector('.registered-client-detail'), null);
});

test('attention counts devices and keeps global rejection when sources are absent', async () => {
  const env = createDeviceEnvironment();
  const phone = device('phone', { audio: rejection(), location: rejection() });
  await env.load([phone]);
  assert.strictEqual(env.verdict().key, 'HEALTH_GLANCE_DEVICE_FAILING');
  assert.strictEqual(env.doc.querySelectorAll('.registered-client-detail').length, 2);
  const laptop = { ...device('laptop'), capture_state: 'degraded', failing: true,
    ingest_rejection: { active_count: 2, reason_code: 'global-rejection' } };
  await env.load([phone, laptop]);
  assert.strictEqual(env.verdict().vars.count, 2);
  assert.strictEqual(env.doc.querySelectorAll('.registered-client-row').length, 2);
  assert.ok(env.verdict().vars.devices.includes('laptop'));
  assert.ok(env.doc.querySelectorAll('.registered-client-tech').some(el => el.textContent.includes('global-rejection')));
});

test('quiet source unknown and setup controls add no rejected-source diagnosis', async () => {
  const env = createDeviceEnvironment();
  for (const clients of [[], [device('phone')], [device('phone', {})],
    [{ ...device('new phone'), capture_state: 'no_capture' }],
    [device('phone', { audio: { state: 'unknown', ingest_rejection: null }, location: { state: 'current' } })]]) {
    await env.load(clients);
    assert.strictEqual(env.verdict().key, 'HEALTH_GLANCE_OK');
    assert.strictEqual(env.doc.querySelector('.registered-client-detail'), null);
  }
  await env.load([device('phone', { audio: rejection(), location: { state: 'current' } })]);
  assert.strictEqual(env.verdict().key, 'HEALTH_GLANCE_DEVICE_FAILING');
  for (const capture_state of ['offline', 'stale']) {
    await env.load([{ ...device('phone'), capture_state }]);
    assert.strictEqual(env.verdict().key, 'HEALTH_GLANCE_DEVICE_SILENT_NO_AGE');
  }
});

test('failed refresh retains evidence and observation time until a new successful read', async () => {
  const env = createDeviceEnvironment();
  const clients = [device('phone', { audio: rejection() })];
  await env.load(clients);
  const observedAt = env.state.registeredClientsObservedAt;
  const before = env.doc.querySelectorAll('.registered-client-detail').map(el => el.textContent);
  env.doc.querySelector('.registered-client-tech').open = true;
  env.doc.querySelector('.registered-client-tech summary').focus();
  env.clock.now += 60000;
  env.clock.now += 180000;
  env.context.fetch = async () => ({ ok: false, status: 503 });
  await vm.runInContext('loadRegisteredClients()', env.context);
  assert.strictEqual(env.state.registeredClients.map(client => client.cid).join(), 'phone');
  assert.strictEqual(env.state.registeredClientsObservedAt, observedAt);
  assert.strictEqual(env.verdict().key, 'HEALTH_GLANCE_DEVICES_UNAVAILABLE');
  assert.deepStrictEqual(env.doc.querySelectorAll('.registered-client-detail').map(el => el.textContent), before);
  assert.ok(env.doc.querySelector('[data-read-state="unavailable"]'));
  assert.strictEqual(env.doc.querySelectorAll('.registered-client-row').length, 1);
  assert.strictEqual(env.doc.querySelector('.registered-client-tech').open, true);
  assert.strictEqual(env.doc.activeElement, env.doc.querySelector('.registered-client-tech summary'));
  env.clock.now += 60000;
  await env.load([device('phone', { audio: { state: 'current' } })]);
  assert.strictEqual(env.state.registeredClientsObservedAt, env.clock.now);
  assert.strictEqual(env.verdict().key, 'HEALTH_GLANCE_OK');
  assert.strictEqual(env.doc.querySelector('[data-read-state="unavailable"]'), null);
  assert.strictEqual(env.doc.querySelector('.registered-client-detail'), null);
  const healthyReadAt = env.state.registeredClientsObservedAt;
  env.clock.now += 180000;
  env.context.fetch = async () => { throw new Error('request failed after healthy read'); };
  await vm.runInContext('loadRegisteredClients()', env.context);
  assert.strictEqual(env.state.registeredClientsObservedAt, healthyReadAt);
  assert.strictEqual(env.verdict().key, 'HEALTH_GLANCE_DEVICES_UNAVAILABLE');
  assert.strictEqual(env.doc.querySelectorAll('.registered-client-row').length, 0);
  assert.ok(env.doc.querySelector('[data-read-state="unavailable"]'));
  assert.strictEqual(env.doc.querySelector('.registered-client-label.connected'), null);
});

test('initial empty and malformed failed reads have a reachable unavailable destination', async () => {
  for (const failure of [async () => { throw new Error('network unavailable'); },
    async () => ({ ok: true, json: async () => ({ clients: null }) }),
    async () => ({ ok: true, json: async () => { throw new Error('invalid JSON'); } })]) {
    const env = createDeviceEnvironment();
    env.context.window.location.hash = '#registeredClientsCard';
    env.context.fetch = failure;
    await vm.runInContext('loadRegisteredClients()', env.context);
    assert.strictEqual(env.verdict().key, 'HEALTH_GLANCE_DEVICES_UNAVAILABLE');
    assert.strictEqual(env.state.registeredClientsObservedAt, null);
    assert.strictEqual(env.elements.registeredClientsCard.classList.contains('hidden'), false);
    assert.ok(env.doc.querySelector('[data-read-state="unavailable"]'));
    assert.strictEqual(env.doc.querySelectorAll('.registered-client-row').length, 0);
    assert.strictEqual(env.elements.registeredClientsCard.scrolledIntoView, true);
    await env.load([]);
    env.clock.now += 180000;
    env.context.fetch = failure;
    await vm.runInContext('loadRegisteredClients()', env.context);
    assert.ok(env.doc.querySelector('[data-read-state="unavailable"]'));
    assert.strictEqual(env.doc.querySelectorAll('.registered-client-row').length, 0);
  }
});

test('paired device quiet under two hours stays calm without triggering a top-of-page alert', async () => {
  const env = createDeviceEnvironment();
  await env.load([{ ...device('phone'), capture_state: 'stale', capture_elapsed_ms: 11 * 60 * 1000, state: 'disconnected' }]);
  assert.strictEqual(env.verdict().key, 'HEALTH_GLANCE_OK');
  assert.ok(env.doc.querySelector('.registered-client-label.quiet'), 'briefly quiet device gets calm quiet badge');
  assert.strictEqual(env.doc.querySelector('.registered-client-label.disconnected'), null);

  await env.load([{ ...device('phone'), capture_state: 'offline', capture_elapsed_ms: 3 * 60 * 60 * 1000, state: 'disconnected' }]);
  assert.strictEqual(env.verdict().key, 'HEALTH_GLANCE_DEVICE_SILENT');
  assert.strictEqual(env.verdict().vars.device, 'phone');
  assert.ok(env.doc.querySelector('.registered-client-label.disconnected'));
});

test('briefly quiet devices sit under their own heading, apart from the ones that need something', async () => {
  const env = createDeviceEnvironment();
  const quiet = { ...device('quiet'), capture_state: 'stale', capture_elapsed_ms: 11 * 60 * 1000, state: 'disconnected' };
  const silent = { ...device('silent'), capture_state: 'offline', capture_elapsed_ms: 3 * 60 * 60 * 1000, state: 'disconnected' };
  const active = { ...device('active'), capture_state: 'active' };
  const order = () => env.elements.registeredClientsStrip.children
    .map(node => node.dataset.deviceGroup || node.dataset.cid).filter(Boolean);
  await env.load([active, quiet, silent]);
  assert.deepStrictEqual(order(), ['attention', 'silent', 'quiet', 'quiet']);
  await env.load([active, quiet]);
  assert.deepStrictEqual(order(), ['quiet', 'quiet'], 'nothing is said to need attention');
});

test('unknown device knowledge cannot mute a diagnosed fault or fabricate a failure', async () => {
  const env = createDeviceEnvironment();
  await env.load([{ ...device('phone'), capture_state: 'unknown' }]);
  assert.strictEqual(env.verdict().key, 'HEALTH_GLANCE_DEVICES_UNKNOWN');
  await env.load([{ ...device('phone'), capture_state: 'unknown' }, device('laptop', { audio: rejection() })]);
  assert.strictEqual(env.verdict().key, 'HEALTH_GLANCE_DEVICE_FAILING');
  for (const unavailable of ['failed-read', 'unknown-device']) {
    env.state.registeredClients = [{ ...device('phone'), capture_state: 'unknown' }];
    if (unavailable === 'failed-read') await failedDevices(env);
    env.state.crashed.set('observe', {});
    assert.strictEqual(env.verdict().key, 'HEALTH_GLANCE_SERVICE_ATTENTION');
    env.state.crashed.clear();
    readWell(env.context, { state: 'blocked', headline: 'brain diagnosis' }, []);
    assert.strictEqual(env.verdict().vars.headline, 'brain diagnosis');
    readWell(env.context, undefined, []);
    env.state.searchIndex = { state: 'failing', text: 'index diagnosis' };
    assert.strictEqual(env.verdict().vars.headline, 'index diagnosis');
    env.state.clients.set('local', { lastSeen: env.clock.now - 30000 });
    assert.strictEqual(env.verdict().vars.headline, 'index diagnosis');
    env.state.clients.clear();
    env.state.searchIndex = null;
  }
  await env.load([device('phone')]);
  env.state.agents.set('task', { event: 'start' });
  assert.strictEqual(env.verdict().key, 'HEALTH_GLANCE_CATCHING_UP');
});

test('quiet audio and a quiet device can have different labels', async () => {
  const env = createDeviceEnvironment();
  const catalog = env.context.window.JournalI18n;
  env.context.window.JournalI18n = { ...catalog, render(id, ...args) {
    if (id === 'journal.window.health.capture.audio.quiet') return 'audio label';
    if (id === 'journal.window.health.status.quiet') return 'device label';
    return catalog.render(id, ...args);
  } };
  await env.load([{ ...device('local'), capture_state: 'stale' }]);
  assert.strictEqual(vm.runInContext('observeQuietState().badge', env.context), 'device label');
  for (const audio of [undefined, { threshold_hits: 0 }, { threshold_hits: 7 }]) {
    env.state.clients.set('local', { lastSeen: env.clock.now, mode: 'screencast', audio });
    env.observe();
    assert.strictEqual(env.elements.observeContent.classList.contains('hidden'), false);
    if (audio?.threshold_hits) assert.ok(env.elements.audioStatus.textContent.includes('7'));
    else assert.strictEqual(env.elements.audioStatus.textContent, 'audio label');
  }
});

test('phone host does not expect a local desktop source while showing another device', async () => {
  const env = createDeviceEnvironment();
  await env.load([device('phone')]);
  env.state.clients.set('remote', {lastSeen: env.clock.now, mode: 'screencast', audio: {threshold_hits: 7}});
  env.state.hostCapabilities = {desktop_capture: false};
  env.observe();
  assert.strictEqual(env.elements.observeSourceNote.classList.contains('hidden'), true);
  assert.strictEqual(env.elements.observeContent.classList.contains('hidden'), false);
  assert.ok(env.elements.audioStatus.textContent.includes('7'));
  env.state.hostCapabilities = null;
  env.observe();
  assert.strictEqual(env.elements.observeSourceNote.classList.contains('hidden'), true);
});

test('observe uses fresh selected evidence rather than a stale populated map', async () => {
  const env = createDeviceEnvironment();
  await env.load([device('phone')]);
  await failedDevices(env);
  for (const clients of [new Map(), new Map([['local', { lastSeen: env.clock.now - 30000, mode: 'screencast', audio: { threshold_hits: 999 } }]])]) {
    env.state.clients = clients;
    env.observe();
    assert.strictEqual(env.doc.querySelector('.observe-card').dataset.unavailable, 'true');
    assert.strictEqual(env.elements.observeContent.classList.contains('hidden'), true);
  }
  env.state.clients.set('remote', { lastSeen: env.clock.now, mode: 'screencast', audio: { threshold_hits: 7 } });
  env.observe();
  assert.strictEqual(env.doc.querySelector('.observe-card').dataset.unavailable, 'false');
  assert.strictEqual(env.elements.observeContent.classList.contains('hidden'), false);
  assert.ok(env.elements.observeSourceNote.textContent.includes('local') === false);
  assert.ok(env.elements.audioStatus.textContent.includes('7'));
  assert.ok(!env.elements.audioStatus.textContent.includes('999'));
  env.state.localHost = null;
  env.observe();
  assert.ok(!env.elements.observeSourceNote.textContent.includes('remote'));
  env.context.window.JournalFormat.installStreamLabels({ status: 'complete', labels: { ja1r: 'LABEL-ONE' } });
  env.state.clients.delete('remote');
  env.state.clients.set('ja1r', { lastSeen: env.clock.now, mode: 'screencast', audio: { threshold_hits: 7 } });
  env.observe();
  assert.ok(env.elements.observeSourceNote.textContent.includes('LABEL-ONE'));
  assert.ok(!env.elements.observeSourceNote.textContent.includes('ja1r'));
  const labelSpan = env.elements.observeSourceNote.querySelector('span');
  assert.strictEqual(labelSpan.textContent, 'LABEL-ONE');
  assert.strictEqual(labelSpan.title, 'ja1r');
  env.state.clients = new Map();
  env.state.registeredClients = [];
  env.observe();
  assert.strictEqual(env.doc.querySelector('.observe-card').dataset.unavailable, 'true');
});

test('rejection details preserve disclosure and keyboard focus without taking outside focus', async () => {
  const env = createDeviceEnvironment();
  const client = device('<phone>', { '<audio>': rejection('<reason>') });
  await env.load([client]);
  const detail = env.doc.querySelector('.registered-client-tech');
  detail.open = true;
  detail.querySelector('summary').focus();
  env.render();
  const refreshed = env.doc.querySelector('.registered-client-tech');
  assert.strictEqual(refreshed.open, true);
  assert.strictEqual(env.doc.activeElement, refreshed.querySelector('summary'));
  assert.ok(refreshed.textContent.includes('<reason>'));
  assert.strictEqual(env.doc.querySelector('script'), null);
  env.doc.body.focus();
  env.render();
  assert.strictEqual(env.doc.activeElement, env.doc.body);
});

// The two parts of the set-aside list, as the page's markup has them: what can
// be tried again or is waiting, and the files no retry can help.
function addHeldLists(doc, section) {
  for (const [part, line, rows] of [['work', 'data-held-work-label', 'data-held-work-rows'], ['files', 'data-held-files-line', 'data-held-file-rows']]) {
    const list = doc.createElement('details'); list.setAttribute('data-held-list', part);
    const summary = doc.createElement('summary'); summary.setAttribute(line, '');
    const host = doc.createElement('div'); host.setAttribute(rows, '');
    const pager = doc.createElement('nav');
    for (const attr of ['data-held-previous', null, 'data-held-next']) {
      const element = doc.createElement(attr ? 'button' : 'span');
      if (attr) element.setAttribute(attr, '');
      pager.appendChild(element);
    }
    list.append(summary, host, pager);
    section.appendChild(list);
  }
}

function heldPart(env, part) {
  const list = env.doc.querySelector(`[data-held-list="${part}"]`);
  return { list, line: list.querySelector('summary').textContent, pager: list.querySelector('nav'),
    previous: list.querySelector('[data-held-previous]'), next: list.querySelector('[data-held-next]'),
    keys: () => list.querySelectorAll('.held-work-row').map(row => row.dataset.key) };
}

function createHeldWorkEnvironment() {
  const env = createDeviceEnvironment();
  const { doc, context, state } = env;
  vm.runInContext("answered('devices', [])", context);
  state.heldWorkCurrent = false;
  state.cortexSeen = true;
  const section = doc.createElement('section');
  section.id = 'processingHolds';
  for (const attr of ['summary', 'notice', 'support']) {
    const child = doc.createElement('div');
    child.setAttribute('data-held-work-' + attr, '');
    section.appendChild(child);
  }
  addHeldLists(doc, section);
  doc.body.appendChild(section);
  context.scheduleName = () => null;
  context.updateVitals = () => {
    vm.runInContext('renderHeldWork()', context);
    context.updateStatusSummary();
  };
  for (const name of ['updateCortexGrid', 'updateImporterGrid', 'updateThinkCard',
    'updateObserve', 'updateConnectionHealth', 'updateAllQuiet']) context[name] = () => {};
  state.schedules = [];
  const source = loadHealthSource();
  vm.runInContext(sourceBlock(source, 'const TALENT_NAMES =', 'const SCHEDULE_NAMES ='), context);
  vm.runInContext(sourceBlock(source, 'function integritySegmentHref(', 'function setIntegrityStatus('), context);
  vm.runInContext(sourceBlock(source, 'function handleSupervisorEvent(', 'function handleCortexEvent(')
    + sourceBlock(source, 'function invalidateRealtime(', 'function initHealthRealtime(')
    + sourceBlock(source, 'function updateConnectionHealth(', '// Sweep stale agents')
      .replace('function updateConnectionHealth(', 'function expireRealtime('), context);
  env.receive = payload => {
    context.message = { event: 'status', services: [{name: 'convey'}], queues: {}, ...payload };
    vm.runInContext('handleSupervisorEvent(message)', context);
  };
  env.section = section;
  return env;
}

test('large hold lists stay bounded and every page is reachable', async () => {
  const env = createHeldWorkEnvironment();
  const { pager } = heldPart(env, 'work');
  env.state.work = { inventory: { as_of_ms: env.clock.now, holds: Array.from({length: 75}, (_, i) => ({
    day: String(i), reason: 'spending_confirmation', count: 1000,
  })) } };
  env.receive({ queues: {} });
  assert.strictEqual(env.doc.querySelectorAll('.held-work-row').length, 30);
  assert.strictEqual(pager.hidden, false);
  assert.strictEqual(pager.querySelector('[data-held-previous]').disabled, true);
  pager.querySelector('[data-held-next]').onclick();
  pager.querySelector('[data-held-next]').onclick();
  assert.strictEqual(env.doc.querySelectorAll('.held-work-row').length, 15);
  assert.strictEqual(pager.querySelector('[data-held-next]').disabled, true);
  assert.ok(env.doc.querySelector('.held-work-row pre').textContent.includes('1000'));
});

test('live sources tolerate unloaded names and keep equal labels as separate devices', async () => {
  const { doc, context } = createEnvironment();
  context.elements = { clientsCard: doc.createElement('div'), clientsGrid: doc.createElement('div') };
  context.STALE_MS = 30000;
  context.state = { registeredClients: null, clients: new Map([
    ['opaque', { cid: 'one', lastSeen: Date.now() }],
    ['other', { cid: 'two', lastSeen: Date.now() }],
  ]) };
  vm.runInContext(
    sourceBlock(loadHealthSource(), 'function deviceDetailHref(', 'function registeredClientDisambiguator(')
    + sourceBlock(loadHealthSource(), 'function updateClients(', 'const sinceDay ='),
    context,
  );
  context.window.JournalFormat.installStreamLabels({ status: 'complete', labels: { opaque: 'LABEL-TWO' } });
  vm.runInContext('updateClients()', context);
  assert.strictEqual(context.elements.clientsGrid.children.length, 2);
  const qualEls = context.elements.clientsGrid.querySelectorAll('.client-stream-qualifier');
  assert.strictEqual(qualEls[0].textContent, 'LABEL-TWO');
  assert.strictEqual(qualEls[0].title, 'opaque');
  assert.strictEqual(context.elements.clientsGrid.children.length, 2);
});

test('a stream first met on the socket re-reads the label table once and renders what it learned', async () => {
  const env = createDeviceEnvironment();
  await env.load([device('phone')]);
  const tables = [];
  let reads = 0;
  env.context.fetch = async (route) => {
    if (route === '/api/streams/labels') {
      reads += 1;
      return { ok: true, json: async () => tables.shift() };
    }
    return { ok: true, json: async () => ({ clients: [] }) };
  };
  let clientRenders = 0;
  env.context.updateClients = () => { clientRenders += 1; };
  vm.runInContext(sourceBlock(loadHealthSource(), 'function handleObserveEvent(', 'function handleImporterEvent('), env.context);
  const receive = async (stream) => {
    vm.runInContext(`handleObserveEvent(${JSON.stringify({ stream, mode: 'screencast', audio: { threshold_hits: 3 } })})`, env.context);
    await new Promise((resolve) => setImmediate(resolve));
    await new Promise((resolve) => setImmediate(resolve));
  };
  const unknown = env.context.window.JournalFormat.stream('_default');

  tables.push({ status: 'complete', labels: { ja1r: 'LABEL-ONE' } });
  await receive('ja1r');
  assert.strictEqual(reads, 1);
  const span = env.elements.observeSourceNote.querySelector('span');
  assert.strictEqual(span.textContent, 'LABEL-ONE');
  assert.strictEqual(span.title, 'ja1r');

  // A known stream re-reads nothing and renders once per message.
  const before = clientRenders;
  await receive('ja1r');
  assert.strictEqual(reads, 1);
  assert.strictEqual(clientRenders, before + 1);

  // A second new stream gets its own re-read; one the registry lacks is
  // unknown, and the note then says nothing about what it shows.
  env.state.clients.delete('ja1r');
  tables.push({ status: 'complete', labels: { ja1r: 'LABEL-ONE' } });
  await receive('device_new');
  assert.strictEqual(reads, 2);
  assert.strictEqual(env.context.window.JournalFormat.stream('device_new'), unknown);
  assert.strictEqual(env.elements.observeSourceNote.querySelector('span'), null);
  assert.ok(!env.elements.observeSourceNote.textContent.includes('device_new'));
  await receive('device_new');
  assert.strictEqual(reads, 2, 'a name gets one re-read');
});

test('holds require queued work at their scope even while unrelated work is active', async () => {
  const env = createHeldWorkEnvironment();
  const hold = { partition: 'daily', ref: 'day-task', reasons: ['root_live'] };
  env.state.agents.set('busy', { event: 'start' });
  env.receive({ held: [hold], queues: { daily: 2, activity: 1 } });
  assert.strictEqual(env.verdict().key, 'HEALTH_GLANCE_WORK_HELD');
  assert.strictEqual(env.verdict().action.href, '#processingHolds');
  assert.strictEqual(env.doc.querySelectorAll('.held-work-row').length, 1);
  assert.ok(env.doc.querySelector('pre').textContent.includes('day-task'));
  env.receive({ held: [hold], queues: { activity: 1 } });
  assert.strictEqual(env.verdict().key, 'HEALTH_GLANCE_CATCHING_UP');
  assert.strictEqual(env.section.hidden, true);
  env.receive({ held: [hold], queues: {}, queue_hold: { reason: 'records_unreadable', detail: 'read error' } });
  assert.strictEqual(env.section.hidden, true);
  env.receive({ held: [hold, { ...hold, partition: 'activity', ref: 'activity-task' }],
    queues: { daily: 2, activity: 1 }, queue_hold: { reason: 'records_unreadable', detail: '<unsafe>' } });
  assert.strictEqual(env.doc.querySelectorAll('.held-work-row').length, 3);
  assert.deepStrictEqual(Array.from(env.doc.querySelectorAll('.held-work-row'), row => row.dataset.key),
    ['queue', 'partition:daily', 'partition:activity']);
  assert.ok(env.doc.querySelector('pre').textContent.includes('<unsafe>'));
  assert.strictEqual(env.doc.querySelector('unsafe'), null);
});

test('failed or expired status retains dated hold evidence and only a snapshot clears it', async () => {
  const env = createHeldWorkEnvironment();
  env.state.loadedAt = env.clock.now;
  assert.strictEqual(env.verdict().key, 'HEALTH_GLANCE_CHECKING');
  env.context.window.location.hash = '#processingHolds';
  env.receive({ held: [{ partition: 'daily', reasons: ['root_live'] }], queues: { daily: 1 } });
  assert.strictEqual(env.section.scrolledIntoView, true);
  const at = env.state.heldWorkSnapshot.observedAt;
  const details = env.doc.querySelector('.held-work-row details');
  details.open = true;
  details.querySelector('summary').focus();
  env.clock.now += 1000;
  env.receive({ event: 'status-error' });
  assert.strictEqual(env.verdict().key, 'HEALTH_GLANCE_WORK_UNAVAILABLE');
  assert.strictEqual(env.state.heldWorkSnapshot.observedAt, at);
  assert.strictEqual(env.section.dataset.current, 'false');
  assert.strictEqual(env.doc.querySelector('.held-work-row details'), details);
  assert.strictEqual(details.open, true);
  assert.strictEqual(env.doc.activeElement, details.querySelector('summary'));
  env.receive({ event: 'held', service: 'daily', reasons: ['root_live'] });
  assert.strictEqual(env.state.heldWorkCurrent, false);
  env.state.cortexSeen = true;
  env.receive({ queues: { daily: 1 } }); // omitted optional fields are a supported clearance
  assert.strictEqual(env.section.hidden, true);
  assert.strictEqual(env.doc.querySelectorAll('.held-work-row').length, 0);
  assert.strictEqual(env.verdict().key, 'HEALTH_GLANCE_OK');
  assert.strictEqual(env.state.heldWorkSnapshot.observedAt, env.clock.now);
  env.clock.now += 30000;
  vm.runInContext('expireRealtime()', env.context);
  assert.strictEqual(env.verdict().key, 'HEALTH_GLANCE_WORK_UNAVAILABLE');
  assert.strictEqual(env.state.heldWorkCurrent, false);
});

test('held work grace window suppresses unavailable verdict before first authority status', async () => {
  const env = createHeldWorkEnvironment();
  assert.strictEqual(env.verdict().key, 'HEALTH_GLANCE_WORK_UNAVAILABLE');

  env.state.loadedAt = env.clock.now;
  assert.strictEqual(env.verdict().key, 'HEALTH_GLANCE_CHECKING');

  env.state.work = { error: 'unreadable' };
  assert.strictEqual(env.verdict().key, 'HEALTH_GLANCE_WORK_UNAVAILABLE');

  env.state.work = { inventory: { as_of_ms: env.clock.now - 180000 } };
  assert.strictEqual(env.verdict().key, 'HEALTH_GLANCE_WORK_UNAVAILABLE');

  env.state.work = null;
  env.receive({ held: [{ partition: 'daily', reasons: ['root_live'] }], queues: { daily: 1 } });
  assert.strictEqual(env.verdict().key, 'HEALTH_GLANCE_WORK_HELD');

  const envExpired = createHeldWorkEnvironment();
  envExpired.state.loadedAt = envExpired.clock.now;
  envExpired.state.work = null;
  envExpired.clock.now += 15000;
  assert.strictEqual(envExpired.verdict().key, 'HEALTH_GLANCE_WORK_UNAVAILABLE');
});

test('set-aside units share one list, retain focus, and render retry errors as text', async () => {
  const env = createHeldWorkEnvironment();
  const id = 'a'.repeat(64);
  env.state.work = { inventory: { as_of_ms: env.clock.now, holds: [{ retry_unit: id, day: '20260101', reason: 'schema_invalid' }] },
    retry_records: [{ id, unit: { talent: 'documents' }, reason: 'schema_invalid' }] };
  env.state.legacyHolds = [{ day: '20260101', reason: 'legacy duplicate' }];
  env.receive({ held: [{ partition: 'daily', reasons: ['root_live'] }], queues: { daily: 1 } });
  assert.strictEqual(env.doc.querySelectorAll('.held-work-row').length, 2);
  const row = env.doc.querySelectorAll('.held-work-row')[1];
  const button = row.querySelector('button');
  button.focus();
  row.querySelector('details').open = true;
  let posted;
  env.context.fetch = async (url, options) => {
    posted = [url, JSON.parse(options.body)];
    return { ok: false, status: 409, json: async () => ({ status: 'held', message: '<script>held</script>' }) };
  };
  env.context.loadHealthState = async () => vm.runInContext('renderHeldWork()', env.context);
  await button.onclick();
  assert.strictEqual(posted[0], '/app/health/api/retry-work');
  assert.strictEqual(posted[1].unit, id);
  assert.strictEqual(row.querySelector('[data-retry-feedback]').textContent, '<script>held</script>');
  assert.strictEqual(env.doc.querySelector('script'), null);
  assert.strictEqual(env.doc.activeElement, button);
  assert.strictEqual(row.querySelector('details').open, true);
  assert.strictEqual(button.disabled, false);
});

test('backlog guidance keeps the server wording when the locale uses no spaces', async () => {
  const env = createHeldWorkEnvironment();
  env.state.legacyHolds = [{ day: '20260101', reason: '再試行してください' }];
  env.receive({ held: [], queues: {} });
  const row = env.doc.querySelector('.held-work-row');
  assert.ok(row.querySelector('p').textContent.endsWith('再試行してください'));
});

test('held entities:detection is retryable and backfill consolidation failure surfaces without a manual retry button', async () => {
  const env = createHeldWorkEnvironment();
  const id = 'b'.repeat(64);
  env.state.work = {
    inventory: {
      as_of_ms: env.clock.now,
      holds: [{ retry_unit: id, day: '20261129', segment: '120000_300', reason: 'entities:detection' }],
    },
    retry_records: [{ id, unit: { talent: 'entities:detection' }, reason: 'entities:detection' }],
    backfill: {
      paused: false,
      consolidation_error: 'work entities 20210510: invalid JSON',
      consolidation_error_kind: 'failed',
    },
  };
  env.receive({ held: [], queues: {} });
  assert.strictEqual(env.verdict().key, 'HEALTH_GLANCE_OK');
  const rows = env.doc.querySelectorAll('.held-work-row');
  assert.strictEqual(rows.length, 2);

  // Row 0: held entities:detection shows localized name and a working retry button.
  const detectionRow = rows[0];
  assert.ok(detectionRow.querySelector('p').textContent.includes('entity detection'));
  const detectionRetry = detectionRow.querySelector('button');
  assert.strictEqual(detectionRetry.hidden, false);
  let posted;
  env.context.fetch = async (url, options) => {
    posted = [url, JSON.parse(options.body)];
    return { ok: true, json: async () => TOOK.retry };
  };
  env.context.loadHealthState = async () => {};
  await detectionRetry.onclick();
  assert.strictEqual(posted[0], '/app/health/api/retry-work');
  assert.strictEqual(posted[1].unit, id);

  // Row 1: backfill consolidation failure surfaces with details and hides the retry button
  // without displaying the corrupt-media guidance note.
  const backfillRow = rows[1];
  assert.ok(backfillRow.querySelector('p').textContent.includes('older history entities'));
  assert.ok(backfillRow.querySelector('p').textContent.includes("couldn't finish"));
  assert.ok(backfillRow.querySelector('pre').textContent.includes('work entities 20210510: invalid JSON'));
  assert.strictEqual(backfillRow.querySelector('button').hidden, true);
  assert.strictEqual(backfillRow.querySelector('[data-hold-guidance]').hidden, true);

  // Unreadable backfill state uses distinct unreadable wording and keeps retry hidden.
  env.state.work.backfill = {
    paused: false,
    consolidation_error: 'backfill_span_state.json: EOF',
    consolidation_error_kind: 'unreadable',
  };
  env.receive({ held: [], queues: {} });
  const unreadableRow = env.doc.querySelectorAll('.held-work-row')[1];
  assert.ok(unreadableRow.querySelector('p').textContent.includes("couldn't be read"));
  assert.strictEqual(unreadableRow.querySelector('button').hidden, true);
});

test('known service device brain and index faults retain priority over held work', async () => {
  const env = createHeldWorkEnvironment();
  env.receive({ held: [{ partition: 'daily', reasons: ['root_live'] }], queues: { daily: 1 } });
  env.state.crashed.set('convey', {});
  assert.strictEqual(env.verdict().key, 'HEALTH_GLANCE_SERVICE_ATTENTION');
  env.state.crashed.clear();
  readWell(env.context, { state: 'blocked', headline: 'known brain fault' }, []);
  assert.strictEqual(env.verdict().vars.headline, 'known brain fault');
  readWell(env.context, undefined, []);
  env.state.registeredClients = [device('phone', { audio: rejection() })];
  assert.strictEqual(env.verdict().key, 'HEALTH_GLANCE_DEVICE_FAILING');
  env.state.registeredClients = [];
  env.state.searchIndex = { state: 'failing', text: 'known index fault' };
  assert.strictEqual(env.verdict().vars.headline, 'known index fault');
});

test('work progress keeps unknown and stale reach honest and only confirms after a saved choice', async () => {
  const { doc, context } = createEnvironment();
  const section = doc.createElement('section');
  section.id = 'workProgress';
  for (const key of ['reach', 'history', 'bands', 'confirm', 'cost', 'details', 'allow', 'allow-confirm', 'allow-confirm-body', 'allow-confirm-btn', 'allow-cancel-btn', 'action-result']) {
    const child = doc.createElement('div');
    child.setAttribute('data-work-' + key, '');
    if (key === 'allow-confirm') child.hidden = true;
    section.appendChild(child);
    if (key === 'details') child.appendChild(doc.createElement('pre'));
  }
  doc.body.appendChild(section);
  const now = 1800000000000;
  context.Date = class extends Date { static now() { return now; } };
  context.setAsideHolds = () => [];
  let refreshed = 0;
  context.loadHealthState = async () => { refreshed += 1; };
  vm.runInContext(sourceBlock(loadHealthSource(), 'function renderWorkProgress(', 'function loadHealthState('), context);
  context.work = { inventory: null, history_confirmed: false, confirmation_available: true };
  vm.runInContext('renderWorkProgress(work)', context);
  assert.strictEqual(section.querySelector('[data-work-bands]').children.length, 0);
  assert.strictEqual(section.querySelector('[data-work-confirm]').hidden, false);
  context.work.confirmation_available = false;
  vm.runInContext('renderWorkProgress(work)', context);
  assert.strictEqual(section.querySelector('[data-work-confirm]').hidden, true);
  context.work.confirmation_available = true;
  vm.runInContext('renderWorkProgress(work)', context);
  const button = section.querySelector('[data-work-allow]');
  const confirmBox = section.querySelector('[data-work-allow-confirm]');
  const confirmBtn = section.querySelector('[data-work-allow-confirm-btn]');
  let submitted = null;
  context.fetch = async (route, options) => {
    if (!options.body) return { ok: true, json: async () => ({}) };
    assert.strictEqual(route, '/app/settings/api/config');
    submitted = JSON.parse(options.body);
    return { ok: false, status: 503, json: async () => ({ reason_code: 'config_busy', error: 'try later' }) };
  };
  await button.onclick();
  assert.strictEqual(submitted, null, 'clicking allow older work opens inline confirm without submitting');
  assert.strictEqual(confirmBox.hidden, false, 'inline confirm box is shown');
  await confirmBtn.onclick();
  assert.strictEqual(submitted.data.history_confirmed, true);
  assert.strictEqual(refreshed, 0);
  assert.strictEqual(context.work.history_confirmed, false);
  assert.strictEqual(section.querySelector('[data-work-confirm]').hidden, false);
  context.fetch = async () => ({ ok: true, json: async () => TOOK.settings });
  await confirmBtn.onclick();
  assert.strictEqual(refreshed, 1);
  assert.strictEqual(confirmBox.hidden, true, 'inline confirm hides on success');
  context.work.history_confirmed = true;
  context.work.inventory = { as_of_ms: now - 200000, complete: true, oldest_day: '19990101', newest_day: '20261011', days_inspected: 1, days_total: 2, unreadable: [], bands: Array.from({ length: 6 }, () => ({ segments_complete: 1, segments_owed: 2, daily_units_complete: 3, daily_units_owed: 4 })) };
  vm.runInContext('renderWorkProgress(work)', context);
  assert.strictEqual(section.querySelector('[data-work-bands]').children.length, 6);
  assert.strictEqual(section.querySelector('[data-work-confirm]').hidden, true);
  const stale = section.querySelector('[data-work-reach]').textContent;
  // A finished pass resting until its next one is due is still current.
  context.work.inventory.next_pass_ms = now + 600000;
  vm.runInContext('renderWorkProgress(work)', context);
  const resting = section.querySelector('[data-work-reach]').textContent;
  assert.notStrictEqual(resting, stale);
  delete context.work.inventory.next_pass_ms;
  context.work.inventory.as_of_ms = now;
  context.work.inventory.complete = false;
  vm.runInContext('renderWorkProgress(work)', context);
  assert.notStrictEqual(section.querySelector('[data-work-reach]').textContent, stale);
  context.work.inventory.complete = true;
  vm.runInContext('renderWorkProgress(work)', context);
  const cost = section.querySelector('[data-work-cost]');
  assert.deepStrictEqual(cost.textContent.match(/\d+/g), ['4', '8', '0']);
  context.work.inventory.bands[5].segments_owed = 11;
  vm.runInContext('renderWorkProgress(work)', context);
  assert.deepStrictEqual(cost.textContent.match(/\d+/g), ['13', '8', '0']);
  context.work.inventory.complete = false;
  vm.runInContext('renderWorkProgress(work)', context);
  assert.strictEqual(cost.textContent.match(/\d+/g), null);
  const history = section.querySelector('[data-work-history]');
  assert.strictEqual(history.hidden, true);
  context.work.inventory.history = { caught_up_since: '20260918', through_day: '20261011',
    segments_owed: 223701, daily_units_owed: 10161, net_per_hour: null, set_aside_units: 2, unreadable_days: 1 };
  vm.runInContext('renderWorkProgress(work)', context);
  assert.strictEqual(history.hidden, false);
  assert(history.textContent.includes((223701).toLocaleString()));
  assert(history.textContent.includes((10161).toLocaleString()));
  const noRate = history.textContent;
  context.work.inventory.history.net_per_hour = 311;
  vm.runInContext('renderWorkProgress(work)', context);
  assert.notStrictEqual(history.textContent, noRate);
  context.work.inventory.history.net_per_hour = 0.25;
  vm.runInContext('renderWorkProgress(work)', context);
  assert(history.textContent.includes((0.25).toLocaleString()));
  context.work.inventory.as_of_ms = now - 200000;
  vm.runInContext('renderWorkProgress(work)', context);
  assert(!history.textContent.includes((0.25).toLocaleString()));
  // A rest whose next pass was moved back reads current until the new time;
  // once a stopped worker misses its last promised time, it reads as checked.
  context.work.inventory.next_pass_ms = now + 600000;
  vm.runInContext('renderWorkProgress(work)', context);
  assert(history.textContent.includes((0.25).toLocaleString()));
  // Which sentence it is, by the words before its day and numbers.
  const reads = (id) => history.textContent.startsWith(context.window.JournalI18n.render(
    'journal.window.health.history.summary.' + id, [['metrics', '@'], ['through_day', '@']]).split('@')[0]);
  assert(reads('current') && !reads('stale'));
  context.work.inventory.next_pass_ms = now - 180000;
  vm.runInContext('renderWorkProgress(work)', context);
  assert(reads('stale') && !reads('current'));
  assert(!history.textContent.includes((0.25).toLocaleString()));
  // A number is listed only when there is some, and nothing at all to say is no line.
  const { render: say, cardinalQuantity } = context.window.JournalI18n;
  const excluded = say('journal.window.health.history.left.excluded');
  assert(history.textContent.includes(excluded));
  Object.assign(context.work.inventory.history, { segments_owed: 0, daily_units_owed: 1, net_per_hour: null });
  vm.runInContext('renderWorkProgress(work)', context);
  assert(history.textContent.includes(say('journal.window.health.history.left.outputs', [['count', '1'], ['quantity', cardinalQuantity(1)]])));
  assert(!history.textContent.includes(say('journal.window.health.history.left.segments', [['count', '0'], ['quantity', cardinalQuantity(0)]])));
  context.work.inventory.history.daily_units_owed = 0;
  vm.runInContext('renderWorkProgress(work)', context);
  assert.strictEqual(history.hidden, false, 'how far back it is caught up is still news');
  assert(!history.textContent.includes(excluded));
  Object.assign(context.work.inventory.history, { caught_up_since: null, through_day: '19980101' });
  vm.runInContext('renderWorkProgress(work)', context);
  assert.strictEqual(history.hidden, true);
  Object.assign(context.work.inventory.history, { caught_up_since: '20260918', through_day: '20261011',
    segments_owed: 223701, daily_units_owed: 10161, net_per_hour: 0.25 });
  // Nothing left: one sentence says how far back, and names the day that
  // couldn't be checked without showing the raw error.
  context.window.JournalFormat.day = (key) => `day-${key}`;
  const reach = section.querySelector('[data-work-reach]');
  const busy = context.work.inventory;
  const done = () => ({ segments_complete: 1, segments_owed: 0, daily_units_complete: 3, daily_units_owed: 0 });
  context.work.inventory = { ...busy, as_of_ms: now, next_pass_ms: undefined, complete: false, days_inspected: 2, days_total: 2,
    unreadable: ['20250711: No such file or directory (os error 2)'], bands: Array.from({ length: 6 }, done) };
  vm.runInContext('renderWorkProgress(work)', context);
  assert.ok(reach.textContent.includes('day-20260918'), reach.textContent);
  assert.ok(reach.textContent.includes('day-20250711'), reach.textContent);
  assert.ok(!reach.textContent.includes('os error'));
  assert.strictEqual(history.hidden, true);
  assert.ok(section.querySelector('pre').textContent.includes('os error 2'), 'the error stays under inspection details');
  assert.strictEqual(section.querySelector('[data-work-details]').hidden, false);
  // Several errors on one day are one day.
  const finished = context.work.inventory;
  const claim = reach.textContent;
  context.work.inventory = { ...finished, days_inspected: 5, days_total: 5, history: null,
    unreadable: ['20250711: one', '20250711: two', '20250711: three'] };
  vm.runInContext('renderWorkProgress(work)', context);
  assert.ok(reach.textContent.startsWith('4 '), reach.textContent);
  // Work the bands don't count still means it isn't finished.
  for (const [inventory, backfill] of [
    [{ history: null }, null],
    [{ history: { ...finished.history, caught_up_since: null } }, null],
    [{}, { owed_segments: 2 }],
    [{}, { email_exchanges_done: 1, email_exchanges_total: 4 }],
  ]) {
    context.work.inventory = { ...finished, ...inventory };
    context.work.backfill = backfill;
    vm.runInContext('renderWorkProgress(work)', context);
    assert.notStrictEqual(reach.textContent, claim, JSON.stringify([inventory, backfill]));
  }
  delete context.work.backfill;
  context.work.inventory = busy;
  delete context.work.inventory.next_pass_ms;
  context.work.inventory.history = null;
  vm.runInContext('renderWorkProgress(work)', context);
  assert.strictEqual(history.hidden, true);
  assert.strictEqual(history.textContent, '');

  context.work.error = '<unreadable>';
  vm.runInContext('renderWorkProgress(work)', context);
  assert.strictEqual(section.querySelector('[data-work-details]').hidden, false);
  assert.strictEqual(section.querySelector('pre').textContent, '<unreadable>');
});

test('the import band gets its own calm row with a pause that only covers older work', async () => {
  const { doc, context } = createEnvironment();
  const section = doc.createElement('section');
  section.id = 'workProgress';
  for (const key of ['reach', 'history', 'bands', 'confirm', 'cost', 'details', 'allow', 'allow-confirm', 'allow-confirm-body', 'allow-confirm-btn', 'allow-cancel-btn', 'action-result']) {
    const child = doc.createElement('div');
    child.setAttribute('data-work-' + key, '');
    if (key === 'allow-confirm') child.hidden = true;
    section.appendChild(child);
    if (key === 'details') child.appendChild(doc.createElement('pre'));
  }
  const block = doc.createElement('div');
  block.setAttribute('data-work-backfill', '');
  const bar = doc.createElement('div');
  bar.setAttribute('data-work-backfill-bar', '');
  const fill = doc.createElement('div');
  fill.setAttribute('data-work-backfill-fill', '');
  bar.appendChild(fill);
  block.appendChild(bar);
  for (const key of ['line', 'toggle', 'result']) {
    const child = doc.createElement(key === 'toggle' ? 'button' : 'p');
    child.setAttribute('data-work-backfill-' + key, '');
    block.appendChild(child);
  }
  // Use the shipped labels and destinations when constructing this fixture.
  const template = fs.readFileSync(path.join(crateDir, 'assets/workspace.html'), 'utf8');
  for (const [, key, html] of template.matchAll(/<p [^>]*data-backfill-wait="([^"]+)" hidden>(.*?)<\/p>/g)) {
    const row = doc.createElement('p');
    row.setAttribute('data-backfill-wait', key);
    const href = /href="([^"]+)"/.exec(html);
    const label = href ? doc.createElement('a') : row;
    if (href) { label.href = href[1]; row.appendChild(label); }
    label.textContent = context.window.JournalI18n.render(/\{\{([^}]+)\}\}/.exec(html)[1]);
    block.appendChild(row);
  }
  section.appendChild(block);
  doc.body.appendChild(section);
  const now = 1800000000000;
  context.Date = class extends Date { static now() { return now; } };
  let refreshed = 0;
  context.loadHealthState = async () => { refreshed += 1; };
  vm.runInContext(sourceBlock(loadHealthSource(), 'function renderWorkProgress(', 'function loadHealthState('), context);
  const bands = Array.from({ length: 6 }, () => ({ segments_complete: 1, segments_owed: 2, daily_units_complete: 3, daily_units_owed: 4 }));
  const inventory = { as_of_ms: now, complete: true, oldest_day: '20210101', newest_day: '20261124', days_inspected: 2, days_total: 2, unreadable: [], bands };
  const backfill = { paused: false, landed_segments: 1420, interpreted_segments: 612, owed_segments: 808, activities_owed: 4, daily_units_owed: 0, permission_held: 0 };
  const line = block.querySelector('[data-work-backfill-line]');
  const toggle = block.querySelector('[data-work-backfill-toggle]');

  // Older work in flight: its own row, and the band list doesn't repeat it.
  context.work = { inventory, backfill };
  vm.runInContext('renderWorkProgress(work)', context);
  assert.strictEqual(block.hidden, false);
  assert.strictEqual(section.querySelector('[data-work-bands]').children.length, 5);
  assert.strictEqual(bar.getAttribute('aria-valuenow'), '612');
  assert.strictEqual(bar.getAttribute('aria-valuemax'), '1420');
  assert.ok(Math.abs(parseFloat(fill.style.width) - (612 / 1420) * 100) < 0.001);
  assert.ok(line.textContent.includes((612).toLocaleString()) && line.textContent.includes((1420).toLocaleString()));
  assert.strictEqual(block.classList.contains('is-paused'), false);
  const running = line.textContent;
  const pauseLabel = toggle.textContent;

  const visibleWaits = () => block.querySelectorAll('[data-backfill-wait]')
    .filter(node => !node.hidden).map(node => node.getAttribute('data-backfill-wait'));
  const exercise = (changes, expected) => {
    context.work.backfill = { ...backfill, ...changes };
    vm.runInContext('renderWorkProgress(work)', context);
    assert.deepStrictEqual(visibleWaits(), expected);
  };
  const mixed = {
    segment_waits: {daily: 1, retry: 1, thinking_unavailable: 1}, model_missing: true,
    email_exchanges_done: 0, email_exchanges_total: 2, email_needs_owner: true,
  };
  exercise(mixed, ['daily', 'retry', 'model', 'emailaction']);
  for (const [key, destination] of Object.entries({
    model: '/app/thinking/', schedule: '/app/thinking/#local-setup', emailaction: '/app/sources/email',
  })) {
    assert.strictEqual(block.querySelector('[data-backfill-wait="' + key + '"]').querySelector('a').href, destination);
  }
  for (const [gate, reason] of Object.entries({needs_schedule: 'schedule', off_hours: 'offhours',
    battery: 'battery', restore: 'restore', sleep: 'sleep', unreadable: 'unreadable'})) {
    exercise({segment_waits: {photo: 1}, processing_wait: gate}, [reason]);
    if (reason !== 'schedule') assert.strictEqual(block.querySelector('[data-backfill-wait="' + reason + '"]').querySelector('a'), null);
  }
  for (const reason of ['daily', 'retry', 'email']) {
    assert.strictEqual(block.querySelector('[data-backfill-wait="' + reason + '"]').querySelector('a'), null);
  }
  inventory.as_of_ms = now - 200000;
  exercise(mixed, ['emailaction']);
  inventory.as_of_ms = now;
  exercise({...mixed, paused: true}, ['emailaction']);
  exercise({...mixed, owed_segments: 0, email_needs_owner: false}, ['email']);
  exercise({...mixed, email_exchanges_done: 2, model_missing: false}, ['daily', 'retry']);
  exercise({}, []);

  // Pausing posts the flip and refreshes; a refused save says so and keeps the button.
  let posted;
  context.fetch = async (route, options) => {
    if (!options.body) return { ok: true, json: async () => ({}) };
    assert.strictEqual(route, '/app/health/api/work/pause-backfill');
    assert.strictEqual(options.method, 'POST');
    posted = JSON.parse(options.body);
    return { ok: false, status: 400, json: async () => ({ reason_code: 'missing_required_field', error: 'paused is missing' }) };
  };
  await toggle.onclick();
  assert.deepStrictEqual(posted, { paused: true });
  assert.strictEqual(refreshed, 0);
  assert.strictEqual(block.querySelector('[data-work-backfill-result]').hidden, false);
  assert.strictEqual(context.window.SolFocus.isBusy(toggle), false);
  context.fetch = async (route, options) => { posted = JSON.parse(options.body); return { ok: true, json: async () => TOOK.pause }; };
  await toggle.onclick();
  assert.strictEqual(refreshed, 1);
  assert.strictEqual(block.querySelector('[data-work-backfill-result]').hidden, true);

  // Paused: different words and button, same counts; resume posts the reverse.
  // Older bands held by the pause say paused, not that permission is owed.
  const permissionLine = section.querySelector('[data-work-bands]').children[4].textContent;
  inventory.bands.forEach((band) => { band.permission_held = 2; });
  context.work.backfill = { ...backfill, paused: true, permission_held: 3 };
  vm.runInContext('renderWorkProgress(work)', context);
  assert.strictEqual(block.classList.contains('is-paused'), true);
  assert.notStrictEqual(line.textContent, running);
  assert.notStrictEqual(toggle.textContent, pauseLabel);
  const pausedBand = section.querySelector('[data-work-bands]').children[4].textContent;
  assert.notStrictEqual(pausedBand, permissionLine);
  assert.ok(!pausedBand.includes('2 waiting'));
  assert.ok(section.querySelector('[data-work-bands]').children[0].textContent.includes('2 waiting'));
  await toggle.onclick();
  assert.deepStrictEqual(posted, { paused: false });

  // Paused before anything arrived: no bar, still a way back.
  context.work.backfill = { paused: true, landed_segments: 0, interpreted_segments: 0, owed_segments: 0 };
  vm.runInContext('renderWorkProgress(work)', context);
  assert.strictEqual(block.hidden, false);
  assert.strictEqual(bar.hidden, true);

  // Finished, only day outputs left, or never started: the list keeps all six bands.
  context.work.backfill = { ...backfill, landed_segments: 0, interpreted_segments: 0, owed_segments: 0, email_exchanges_done: 2, email_exchanges_total: 7 };
  vm.runInContext('renderWorkProgress(work)', context);
  assert.strictEqual(block.hidden, false);
  assert.strictEqual(bar.getAttribute('aria-valuenow'), '2');
  assert.strictEqual(bar.getAttribute('aria-valuemax'), '7');
  context.work.backfill.email_exchanges_done = 7;
  vm.runInContext('renderWorkProgress(work)', context);
  assert.strictEqual(block.hidden, true);

  for (const finished of [{ paused: false, landed_segments: 1420, interpreted_segments: 1420, owed_segments: 0 },
    { paused: false, landed_segments: 0, interpreted_segments: 0, owed_segments: 0, daily_units_owed: 5, activities_owed: 2 }, undefined]) {
    context.work.backfill = finished;
    vm.runInContext('renderWorkProgress(work)', context);
    assert.strictEqual(block.hidden, true);
    assert.strictEqual(section.querySelector('[data-work-bands]').children.length, 6);
  }
});

function createBackupEnvironment() {
  const env = createDeviceEnvironment();
  const { doc, context, state } = env;
  vm.runInContext("answered('devices', [])", context);
  const section = doc.createElement('section');
  section.id = 'backup';
  const summary = doc.createElement('p');
  summary.setAttribute('data-backup-summary', '');
  const facts = doc.createElement('div');
  facts.setAttribute('data-backup-facts', '');
  const wayOut = doc.createElement('div');
  wayOut.setAttribute('data-backup-way-out', '');
  const manage = doc.createElement('a');
  manage.setAttribute('data-backup-manage', '');
  section.append(summary, wayOut, facts, manage);
  doc.body.appendChild(section);
  Object.assign(context, { AbortController, setTimeout, clearTimeout, logHealthError() {} });
  vm.runInContext(fs.readFileSync(path.resolve(crateDir, '..', 'solstone-core-backup-web', 'assets', 'backup-status.js'), 'utf8'), context);
  vm.runInContext(sourceBlock(loadHealthSource(), 'const backupSection =', 'function clearHealthStateError('), context);
  const read = async payload => {
    context.getJson = async path => {
      assert.strictEqual(path, '/app/backup/status');
      if (payload instanceof Error) throw payload;
      return served(payload);
    };
    await vm.runInContext('loadBackupStatus()', context);
  };
  return { ...env, section, summary, facts, wayOut, manage, read };
}

const successfulBackup = { status: 'ok', time: 1770000000, snapshot_id: 'copy-a' };
const backupSnapshot = attempt => ({ success: true, enabled: true, operation: null,
  last_backup: attempt, last_verification: { status: 'ok', time: 1770000100, checked_subset: '1/52' } });

test('backup producer facts survive failed refresh and recover without a misleading Health verdict', async () => {
  const env = createBackupEnvironment();
  const failed = { status: 'error', time: 1770000200, error_reason: 'timeout', last_success: successfulBackup };
  await env.read(backupSnapshot(failed));
  assert.strictEqual(env.state.backupView.tone, 'attention');
  assert.strictEqual(env.verdict().key, 'HEALTH_GLANCE_BACKUP');
  const rows = env.facts.querySelectorAll('dd');
  const fmtBackupDate = (t) => env.context.window.JournalFormat.relativeTimestamp(t * 1000);
  assert.ok(rows.at(-3).textContent.includes(fmtBackupDate(failed.time)));
  assert.ok(rows.at(-2).textContent.includes(fmtBackupDate(successfulBackup.time)));
  assert.ok(rows.at(-1).textContent.includes('1 of 52 parts'));
  assert.ok(!rows.at(-1).textContent.includes('1/52'), 'the raw part selector never reaches the owner');
  assert.strictEqual(env.wayOut.querySelector('details').open, false);
  env.wayOut.querySelector('details').open = true;
  env.wayOut.querySelector('summary').focus();
  await env.read(backupSnapshot(failed));
  assert.strictEqual(env.wayOut.querySelector('details').open, true);
  assert.strictEqual(env.doc.activeElement, env.wayOut.querySelector('summary'));
  await env.read(new Error('failed read'));
  assert.strictEqual(env.state.backupView.tone, 'unavailable');
  assert.strictEqual(env.facts.querySelectorAll('dd').length, rows.length, 'the dated facts stay under it');
  assert.strictEqual(env.wayOut.querySelector('pre').textContent, '/app/backup/status: no answer');
  assert.strictEqual(env.doc.activeElement, env.wayOut.querySelector('summary'));
  assert.strictEqual(env.verdict().key, 'HEALTH_GLANCE_BACKUP');
  await env.read(backupSnapshot(successfulBackup));
  assert.strictEqual(env.state.backupView.tone, 'neutral');
  assert.strictEqual(env.verdict().key, 'HEALTH_GLANCE_OK');
  await env.read(backupSnapshot(failed));
  env.wayOut.querySelector('summary').focus();
  await env.read(backupSnapshot(successfulBackup));
  assert.strictEqual(env.wayOut.querySelector('details'), null);
  assert.strictEqual(env.doc.activeElement, env.summary,
    'removing resolved technical details keeps keyboard focus at the backup status');
});

test('the backup card has its own link beside the way out, and last without one', async () => {
  const env = createBackupEnvironment();
  const failed = { ...backupSnapshot({ status: 'error', time: 1770000200, error_reason: 'timeout' }),
    next: { reason: 'timeout', step: 'wait', guidance: null } };
  await env.read(failed);
  const article = env.wayOut.querySelector('.backup-way-out-article');
  const help = env.wayOut.querySelector('.backup-way-out-help');
  assert.ok(article);
  assert.strictEqual(article.href, 'https://support.solstone.app/kb/when-encrypted-backup-keeps-failing');
  assert.strictEqual(article.target, '_blank');
  assert.strictEqual(article.rel, 'noopener noreferrer');
  assert.strictEqual(article.hasAttribute('data-solstone-outside'), true);
  assert.deepStrictEqual([...help.parentNode.children], [env.manage, article, help]);
  env.manage.focus();
  await env.read({ ...failed, last_backup: { ...failed.last_backup, error_text: 'said by the tool' } });
  assert.strictEqual(env.doc.activeElement, env.manage);
  const refreshedArticle = env.wayOut.querySelector('.backup-way-out-article');
  refreshedArticle.focus();
  await env.read({ ...failed, last_backup: { ...failed.last_backup, error_text: 'said again' } });
  assert.strictEqual(env.doc.activeElement, env.wayOut.querySelector('.backup-way-out-article'));
  // Damage (even alongside a failed attempt) omits the failing-backup guide and returns focus to summary.
  await env.read({ ...failed, answer: 'check_failed',
    last_verification: { status: 'error', time: 1770000300, reason: 'integrity_failed' },
    next: { reason: null, step: 'leave_damaged', guidance: null } });
  assert.strictEqual(env.wayOut.querySelector('.backup-way-out-article'), null);
  const checkHelp = env.wayOut.querySelector('.backup-way-out-help');
  assert.deepStrictEqual([...checkHelp.parentNode.children], [env.manage, checkHelp]);
  assert.strictEqual(env.doc.activeElement, env.summary);
  // Transitioning from an eligible failure directly to working returns focus to summary and places manage last.
  await env.read(failed);
  env.wayOut.querySelector('.backup-way-out-article').focus();
  await env.read(backupSnapshot(successfulBackup));
  assert.strictEqual(env.wayOut.hidden, true);
  assert.strictEqual(env.section.children.at(-1), env.manage);
  assert.strictEqual(env.doc.activeElement, env.summary);
  await env.read(Object.assign(new Error('unreadable'), { status: 500 }));
  assert.strictEqual(env.wayOut.querySelector('.backup-way-out-article'), null);
  const errorHelp = env.wayOut.querySelector('.backup-way-out-help');
  assert.deepStrictEqual([...errorHelp.parentNode.children], [env.manage, errorHelp]);
  assert.strictEqual(env.wayOut.querySelector('pre').textContent, '/app/backup/status: HTTP 500');
});

test('a check that could not finish says another comes only while one does', async () => {
  const env = createBackupEnvironment();
  const said = async (extra) => {
    await env.read({ ...backupSnapshot(successfulBackup), checks_scheduled: true,
      last_verification: { status: 'error', time: 1770000100, reason: 'timeout', finished: false }, ...extra });
    return env.facts.querySelectorAll('dd').at(-1).textContent;
  };
  const again = await said({});
  assert.ok(again.includes('every week'));
  for (const extra of [{ checks_scheduled: false }, { paused_at: 1770000000 }, { enabled: false }]) {
    assert.ok(!(await said(extra)).includes('every week'));
  }
});

test('a backup paused today says so with a date', async () => {
  const env = createBackupEnvironment();
  const paused_at = Math.floor(Date.now() / 1000);
  await env.read({ ...backupSnapshot(successfulBackup), paused_at });
  const format = env.context.window.JournalFormat;
  const now = new Date(paused_at * 1000);
  const key = [now.getFullYear(), now.getMonth() + 1, now.getDate()].map((n) => String(n).padStart(2, '0')).join('');
  assert.ok(env.summary.textContent.includes(format.dayFull(key)), env.summary.textContent);
  assert.ok(env.facts.querySelector('dd').textContent.includes(format.relativeTimestamp(paused_at * 1000)));
});

test('every operation the journal can send is one Health knows', async () => {
  const env = createBackupEnvironment();
  for (const { phase, reason_code, standing, tone } of standings) {
    await env.read({ ...backupSnapshot(successfulBackup), operation: { kind: 'restore', phase, reason_code, standing } });
    assert.strictEqual(env.state.backupView.tone, tone, `${phase} ${reason_code}`);
  }
});

test('Health backup verification describes one checked part and rejects invalid selectors', async () => {
  const env = createBackupEnvironment();
  const readSubset = async checked_subset => {
    const snapshot = backupSnapshot(successfulBackup);
    snapshot.last_verification.checked_subset = checked_subset;
    await env.read(snapshot);
    return env.facts.querySelectorAll('dd').at(-1).textContent;
  };
  const first = await readSubset('1/52');
  assert.strictEqual(await readSubset('42/52'), first);
  assert.ok(first.includes('1 of 52'));
  assert.ok(!first.includes('1/52'));
  assert.ok((await readSubset('1/1')).includes('all of your backup'));
  const unknown = await readSubset(undefined);
  for (const invalid of ['/1', '0/1', '2/1', '1.5/52', '1/0', '-1/52', '1/9007199254740992']) {
    assert.strictEqual(await readSubset(invalid), unknown);
  }
});

test('backup off, unknown, incomplete, active and changed-destination history stay distinct', async () => {
  const env = createBackupEnvironment();
  await env.read({ ...backupSnapshot(null), enabled: false });
  assert.strictEqual(env.state.backupView.tone, 'neutral');
  await env.read(backupSnapshot(null));
  assert.strictEqual(env.state.backupView.tone, 'unavailable');
  const incomplete = { ...successfulBackup, error_reason: 'incomplete', detail: '<img src=x onerror=evil()>' };
  await env.read(backupSnapshot(incomplete));
  assert.strictEqual(env.state.backupView.tone, 'attention');
  assert.strictEqual(env.wayOut.querySelectorAll('img').length, 0);
  assert.ok(env.wayOut.querySelector('details').textContent.includes(incomplete.detail));
  const failure = { status: 'error', time: 1770000200, last_success: incomplete };
  const active = { ...backupSnapshot(failure), operation: { kind: 'restore', phase: 'restoring' }, destination: { repository: 'changed' } };
  await env.read(active);
  assert.strictEqual(env.state.backupView.tone, 'attention');
  assert.strictEqual(env.state.backupView.snapshot.operation.phase, 'restoring');
  assert.strictEqual(env.state.backupView.snapshot.last_backup.last_success.error_reason, 'incomplete');
  const fmtBackupDate = (t) => env.context.window.JournalFormat.relativeTimestamp(t * 1000);
  await env.read(backupSnapshot({ ...successfulBackup, last_success: null }));
  assert.ok(!env.facts.querySelectorAll('dd').at(-2).textContent.includes(fmtBackupDate(successfulBackup.time)));
  await env.read({ ...backupSnapshot(successfulBackup), enabled: 'false' });
  assert.strictEqual(env.state.backupView.tone, 'unavailable');
  await env.read({ ...backupSnapshot(successfulBackup), operation: { kind: 'restore', phase: 'future-phase' } });
  assert.strictEqual(env.state.backupView.tone, 'unavailable');
  await env.read({ ...backupSnapshot(successfulBackup), operation: { kind: 'restore', phase: 'error', reason_code: 'integrity_failed' } });
  assert.strictEqual(env.state.backupView.tone, 'attention');
  await env.read({ ...backupSnapshot(successfulBackup), operation: { kind: 'restore', phase: 'error', reason_code: 'cancelled' } });
  assert.strictEqual(env.state.backupView.tone, 'neutral');
  await env.read(backupSnapshot({ ...successfulBackup, last_success: { ...successfulBackup, time: 'yesterday' } }));
  assert.ok(!env.facts.querySelectorAll('dd').at(-2).textContent.includes(fmtBackupDate(successfulBackup.time)));
  await env.read(backupSnapshot({ status: 'toString', time: 1770000000 }));
  assert.strictEqual(env.state.backupView.tone, 'unavailable');
});

test('backup history qualifies the saved copy independently of the latest attempt', async () => {
  const env = createBackupEnvironment();
  const read = async (copyMatches, schedule) => {
    await env.read({
      ...backupSnapshot({ ...successfulBackup, last_success: successfulBackup }),
      last_success_current_setup: copyMatches,
      schedule,
    });
    return {
      copy: env.facts.querySelectorAll('dd').at(-2).textContent,
      schedule: env.facts.querySelector('p').textContent,
    };
  };
  const earlier = await read(false, { enabled: false });
  const current = await read(true, { enabled: true });
  const unknown = await read(null, null);
  assert.notStrictEqual(earlier.copy, current.copy);
  assert.notStrictEqual(unknown.copy, current.copy);
  assert.notStrictEqual(earlier.copy, unknown.copy);
  assert.strictEqual(new Set([earlier.schedule, current.schedule, unknown.schedule]).size, 3);
  assert.strictEqual(env.state.backupView.tone, 'neutral');

  await env.read({
    ...backupSnapshot({ status: 'error', time: successfulBackup.time, last_success: successfulBackup }),
    answer: 'earlier_setup',
    last_success_current_setup: false,
  });
  assert.strictEqual(env.state.backupView.tone, 'neutral');
  assert.strictEqual(env.facts.querySelectorAll('dd').at(-2).textContent, earlier.copy);
});

test('backup facts name an operation only while there is one, and give the next backup once', async () => {
  const env = createBackupEnvironment();
  const now = Math.floor(Date.now() / 1000);
  const copy = { ...successfulBackup, time: now - 600 };
  const snapshot = { ...backupSnapshot({ ...copy, last_success: copy }),
    last_success_current_setup: true, schedule: { enabled: true, every: 'hourly', next_due: now + 1800 } };
  const due = env.context.window.JournalFormat.relativeTimestamp(snapshot.schedule.next_due * 1000);
  const given = element => element.textContent.split(due).length - 1;
  await env.read(snapshot);
  const rows = env.facts.querySelectorAll('dd').length;
  assert.strictEqual(given(env.summary), 1);
  assert.strictEqual(given(env.facts), 0, 'the line above already says it');
  await env.read({ ...snapshot, operation: { kind: 'restore', phase: 'restoring' } });
  assert.strictEqual(env.facts.querySelectorAll('dd').length, rows + 1);
  assert.strictEqual(given(env.summary) + given(env.facts), 0);
  await env.read({ ...snapshot,
    last_backup: { status: 'error', time: now - 60, error_reason: 'timeout', last_success: copy } });
  assert.strictEqual(given(env.summary), 0);
  assert.strictEqual(given(env.facts), 1);
});

test('backup read cannot repaint a replacement workspace and the deep link reaches detail', async () => {
  const env = createBackupEnvironment();
  let finish;
  env.context.getJson = () => new Promise(resolve => { finish = resolve; });
  const pending = vm.runInContext('loadBackupStatus()', env.context);
  env.doc.body.removeChild(env.section);
  const before = env.state.backupView;
  finish(served(backupSnapshot(successfulBackup)));
  await pending;
  assert.strictEqual(env.state.backupView, before);
  const replacement = env.doc.createElement('section');
  replacement.id = 'backup';
  env.doc.body.appendChild(replacement);
  let reads = 0;
  env.context.getJson = async () => { reads++; return served(backupSnapshot(successfulBackup)); };
  await vm.runInContext('loadBackupStatus()', env.context);
  assert.strictEqual(reads, 0, 'a detached consumer cannot start reads against a replacement');
  env.doc.body.removeChild(replacement);
  env.doc.body.appendChild(env.section);
  env.context.window.location.hash = '#backup';
  vm.runInContext('focusBackupDetails()', env.context);
  assert.strictEqual(env.section.scrolledIntoView, true);
});

test('a proved backup problem precedes unassessed devices, and service failure still wins', async () => {
  const env = createBackupEnvironment();
  await env.read(backupSnapshot({ status: 'error', time: 1770000200 }));
  env.state.registeredClients = null;
  assert.strictEqual(env.verdict().key, 'HEALTH_GLANCE_BACKUP');
  env.state.crashed.set('observe', {});
  assert.strictEqual(env.verdict().key, 'HEALTH_GLANCE_SERVICE_ATTENTION');
});

if (process.env.BACKUP_STATUS_FIXTURES) {
  test('actual persisted backup status feeds the shared Health renderer', async () => {
    for (const fixture of JSON.parse(process.env.BACKUP_STATUS_FIXTURES)) {
      const env = createBackupEnvironment();
      await env.read(fixture.payload);
      assert.strictEqual(env.state.backupView.tone, fixture.tone);
      if (fixture.success_time) {
        assert.ok(env.facts.querySelectorAll('dd').at(-2).textContent.includes(env.context.window.JournalFormat.relativeTimestamp(fixture.success_time * 1000)));
      }
    }
  });
}

test('registered clients card state choices', async () => {
  const env = createDeviceEnvironment();

  // A count sentence is present only when at least one client has capture_state active.
  await env.load([]);
  assert.strictEqual(env.doc.querySelector('.registered-clients-count'), null);
  await env.load([{ ...device('phone'), capture_state: 'degraded' }]);
  assert.strictEqual(env.doc.querySelector('.registered-clients-count'), null);
  await env.load([{ ...device('phone'), capture_state: 'active' }]);
  assert.ok(env.doc.querySelector('.registered-clients-count'));

  // An empty list shows no devices are paired yet. and a pair link to /app/network/#devices, and the card stays visible.
  await env.load([]);
  assert.strictEqual(env.elements.registeredClientsCard.classList.contains('hidden'), false);
  const emptyP = env.doc.querySelector('.registered-clients-empty');
  assert.ok(emptyP && emptyP.textContent.includes('no devices are paired yet.'));
  const pairLink = env.doc.querySelector('.registered-clients-manage');
  assert.ok(pairLink && pairLink.getAttribute('href') === '/app/network/#devices');

  // A failed read shows delivery status couldn't be checked., no count sentence, no empty-state sentence,
  // and the rows below show that last check. only when an attention row exists.
  // 1) When attention row exists from previous check:
  await env.load([{ ...device('phone'), capture_state: 'degraded' }]);
  assert.strictEqual(env.doc.querySelectorAll('.registered-client-row').length, 1);
  env.context.fetch = async () => ({ ok: false, status: 500 });
  await vm.runInContext('loadRegisteredClients()', env.context);
  assert.strictEqual(env.doc.querySelector('.registered-clients-count'), null);
  assert.strictEqual(env.doc.querySelector('.registered-clients-empty'), null);
  const failNotice1 = env.doc.querySelector('[data-read-state="unavailable"]');
  assert.ok(failNotice1 && failNotice1.textContent.includes("delivery status couldn't be checked."));
  assert.ok(failNotice1.textContent.includes('the rows below show that last check.'));
  assert.strictEqual(env.doc.querySelectorAll('.registered-client-row').length, 1);

  // 2) When no attention row existed (healthy read fails):
  await env.load([device('phone')]); // healthy active -> 0 attention rows
  assert.strictEqual(env.doc.querySelectorAll('.registered-client-row').length, 0);
  env.context.fetch = async () => ({ ok: false, status: 500 });
  await vm.runInContext('loadRegisteredClients()', env.context);
  assert.strictEqual(env.doc.querySelector('.registered-clients-count'), null);
  assert.strictEqual(env.doc.querySelector('.registered-clients-empty'), null);
  const failNotice2 = env.doc.querySelector('[data-read-state="unavailable"]');
  assert.ok(failNotice2 && failNotice2.textContent.includes("delivery status couldn't be checked."));
  assert.ok(!failNotice2.textContent.includes('the rows below show that last check.'));
  assert.strictEqual(env.doc.querySelectorAll('.registered-client-row').length, 0);

  // A degraded client with no rejected sources is a row, and the glance action href is still #registeredClientsCard.
  await env.load([{ ...device('laptop'), capture_state: 'degraded', failing: true, source_delivery: null }]);
  assert.strictEqual(env.doc.querySelectorAll('.registered-client-row').length, 1);
  assert.strictEqual(env.verdict().action.href, '#registeredClientsCard');

  // no_capture plus rejected uploads is a row and is not in the count.
  await env.load([{ ...device('phone', { audio: rejection() }), capture_state: 'no_capture' }]);
  assert.strictEqual(env.doc.querySelectorAll('.registered-client-row').length, 1);
  assert.strictEqual(env.doc.querySelector('.registered-clients-count'), null);

  // active plus clock_skew is in the count and is a row.
  await env.load([{ ...device('phone'), capture_state: 'active', clock_skew: { skew_ms: 5000 } }]);
  assert.strictEqual(env.doc.querySelectorAll('.registered-client-row').length, 1);
  assert.ok(env.doc.querySelector('.registered-clients-count'));

  // active with no problem is in the count and is not a row.
  await env.load([device('phone')]);
  assert.strictEqual(env.doc.querySelectorAll('.registered-client-row').length, 0);
  assert.ok(env.doc.querySelector('.registered-clients-count'));
});

function createSpeechEnvironment(applicable = true) {
  const source = loadHealthSource();
  const doc = new Document();
  doc.hidden = false;

  const brain = doc.createElement('section');
  brain.id = 'brain';
  doc.body.appendChild(brain);

  const brainHealthStatus = doc.createElement('div');
  brainHealthStatus.id = 'brainHealthStatus';
  brain.appendChild(brainHealthStatus);

  const speechSetup = doc.createElement('div');
  speechSetup.id = 'speechSetup';
  speechSetup.setAttribute('data-applicable', String(applicable));
  speechSetup.hidden = true;

  const stateP = doc.createElement('p');
  const speechLabel = doc.createElement('span');
  speechLabel.textContent = 'local speech recognition';
  const stateEl = doc.createElement('span');
  stateEl.id = 'speechSetupState';
  stateP.append(speechLabel, doc.createTextNode(': '), stateEl);
  speechSetup.appendChild(stateP);

  const expEl = doc.createElement('p');
  expEl.id = 'speechSetupExplanation';
  expEl.hidden = true;
  speechSetup.appendChild(expEl);

  const bytesEl = doc.createElement('div');
  bytesEl.id = 'speechSetupBytes';
  bytesEl.hidden = true;
  speechSetup.appendChild(bytesEl);

  const detailsEl = doc.createElement('details');
  detailsEl.id = 'speechSetupDetails';

  const summaryEl = doc.createElement('summary');
  summaryEl.id = 'speechSetupSummary';
  detailsEl.appendChild(summaryEl);

  const causeEl = doc.createElement('p');
  causeEl.id = 'speechSetupCause';
  causeEl.hidden = true;
  detailsEl.appendChild(causeEl);

  const instructionEl = doc.createElement('p');
  instructionEl.id = 'speechSetupInstruction';
  instructionEl.hidden = true;
  detailsEl.appendChild(instructionEl);

  const commandWrapper = doc.createElement('pre');
  commandWrapper.id = 'speechSetupCommandWrapper';
  commandWrapper.hidden = true;
  const commandEl = doc.createElement('code');
  commandEl.id = 'speechSetupCommand';
  commandWrapper.appendChild(commandEl);
  detailsEl.appendChild(commandWrapper);

  speechSetup.appendChild(detailsEl);
  brain.appendChild(speechSetup);

  const timers = [];
  const customSetTimeout = (fn, delay) => {
    const timer = { fn, delay, active: true };
    timers.push(timer);
    return timer;
  };
  const customClearTimeout = (timer) => {
    if (timer) timer.active = false;
  };

  const loggedErrors = [];

  const context = vm.createContext({
    reportHealthReady() {},
    document: doc,
    window: { createViewReady: () => () => {},
      location: { hash: '' },
      addEventListener: () => {},
      removeEventListener: () => {},
    },
    console: { warn() {}, error() {}, log() {} },
    AbortController,
    CustomEvent: class { constructor(type, detail) { this.type = type; this.detail = detail; } },
    setTimeout: customSetTimeout,
    clearTimeout: customClearTimeout,
    setInterval: () => 1,
    clearInterval() {},
    logHealthError: (err, msg) => { loggedErrors.push({ err, msg }); },
    loadRegisteredClients: () => {},
    loadBackupStatus: () => {},
    getJson: async () => ({
      applicable: true,
      visible: true,
      state: 'downloading',
      tone: 'neutral',
    }),
  });

  loadHealthCatalog(context);
  context.state = {hostCapabilities: {terminal_speech_setup: true}};
  const speechCode = sourceBlock(source, 'const SPEECH_SETUP_COPY =', 'function clearHealthStateError(');
  vm.runInContext(speechCode, context);

  return {
    doc,
    context,
    brain,
    speechSetup,
    bytesEl,
    detailsEl,
    summaryEl,
    causeEl,
    timers,
    loggedErrors,
    source,
  };
}

test('refreshStatusReads records fetch of /app/health/api/speech-setup and does not fetch a state just read', async () => {
  const env = createSpeechEnvironment();
  readWell(env.context);
  const fetchedUrls = [];
  env.context.getJson = async (url) => {
    fetchedUrls.push(url);
    return { applicable: false, visible: false };
  };
  env.context.fetch = async (url) => {
    fetchedUrls.push(url);
    return { ok: true, json: async () => ({}) };
  };
  await vm.runInContext('refreshStatusReads()', env.context);
  assert.ok(fetchedUrls.includes('/app/health/api/speech-setup'));
  assert.ok(!fetchedUrls.includes('/app/health/api/state'));
});

test('phone host hides terminal speech repair without reading a desktop setup path', async () => {
  const env = createSpeechEnvironment();
  env.context.state.hostCapabilities = {terminal_speech_setup: false};
  env.speechSetup.hidden = false;
  env.context.getJson = async () => { throw new Error('desktop setup must not be requested'); };
  await vm.runInContext('loadSpeechSetup()', env.context);
  assert.strictEqual(env.speechSetup.hidden, true);
  assert.strictEqual(env.loggedErrors.length, 0);
});

test('speech setup stage change updates in place keeping same node', async () => {
  const env = createSpeechEnvironment();
  const originalNode = env.speechSetup;

  let currentPayload = {
    applicable: true,
    visible: true,
    state: 'downloading',
    tone: 'neutral',
    bytes_received: 1000,
    bytes_total: 5000,
    cause: null,
    recovery_representable: true,
    command: null,
  };
  env.context.getJson = async () => currentPayload;

  await vm.runInContext('loadSpeechSetup()', env.context);
  assert.strictEqual(env.doc.getElementById('speechSetup'), originalNode);
  assert.strictEqual(originalNode.hidden, false);
  assert.strictEqual(originalNode.getAttribute('data-state'), 'downloading');
  assert.ok(originalNode.classList.contains('speech-setup-tone-neutral'));

  currentPayload = {
    applicable: true,
    visible: true,
    state: 'verifying',
    tone: 'neutral',
    bytes_received: 5000,
    bytes_total: 5000,
    cause: null,
    recovery_representable: true,
    command: null,
  };
  await vm.runInContext('loadSpeechSetup()', env.context);
  assert.strictEqual(env.doc.getElementById('speechSetup'), originalNode);
  assert.strictEqual(originalNode.hidden, false);
  assert.strictEqual(originalNode.getAttribute('data-state'), 'verifying');
  assert.ok(originalNode.classList.contains('speech-setup-tone-neutral'));
});

test('speech setup visible: false with applicable: true sets hidden on the row', async () => {
  const env = createSpeechEnvironment();
  env.context.getJson = async () => ({
    applicable: true,
    visible: false,
    state: null,
    tone: null,
    bytes_received: null,
    bytes_total: null,
    cause: null,
    recovery_representable: false,
    command: null,
  });
  await vm.runInContext('loadSpeechSetup()', env.context);
  assert.strictEqual(env.speechSetup.hidden, true);
  assert.strictEqual(env.speechSetup.getAttribute('data-state'), null);
});

test('after applicable visible success, rejected getJson shows unavailable and releases guard', async () => {
  const env = createSpeechEnvironment();
  env.context.getJson = async () => ({
    applicable: true,
    visible: true,
    state: 'downloading',
    tone: 'neutral',
    bytes_received: 1000,
    bytes_total: 5000,
    cause: null,
    recovery_representable: true,
    command: null,
  });
  await vm.runInContext('loadSpeechSetup()', env.context);
  assert.strictEqual(env.speechSetup.hidden, false);
  assert.strictEqual(env.speechSetup.getAttribute('data-state'), 'downloading');
  assert.strictEqual(env.bytesEl.getAttribute('data-received'), '1000');
  assert.strictEqual(env.bytesEl.getAttribute('data-total'), '5000');

  let fetchCount = 0;
  env.context.getJson = async () => {
    fetchCount++;
    throw new Error('network down');
  };
  await vm.runInContext('loadSpeechSetup()', env.context);
  assert.strictEqual(fetchCount, 1);
  assert.strictEqual(env.speechSetup.hidden, false);
  assert.strictEqual(env.speechSetup.getAttribute('data-state'), 'unavailable');
  assert.ok(env.speechSetup.classList.contains('speech-setup-tone-unavailable'));
  assert.strictEqual(env.bytesEl.hasAttribute('data-received'), false);
  assert.strictEqual(env.bytesEl.hasAttribute('data-total'), false);
  assert.strictEqual(env.bytesEl.hidden, true);

  await vm.runInContext('loadSpeechSetup()', env.context);
  assert.strictEqual(fetchCount, 2);
});

test('never settling getJson times out at 10000ms callback, releases guard, and ignores late resolve', async () => {
  const env = createSpeechEnvironment();
  let resolvePromise;
  env.context.getJson = () => new Promise(resolve => { resolvePromise = resolve; });

  const loadPromise = vm.runInContext('loadSpeechSetup()', env.context);

  const timer = env.timers.find(t => t.delay === 10000 && t.active);
  assert.ok(timer, 'timeout timer with 10000ms delay registered');

  timer.fn();

  assert.strictEqual(env.speechSetup.hidden, false);
  assert.strictEqual(env.speechSetup.getAttribute('data-state'), 'unavailable');
  assert.ok(env.speechSetup.classList.contains('speech-setup-tone-unavailable'));
  assert.strictEqual(env.bytesEl.hidden, true);
  assert.strictEqual(env.bytesEl.hasAttribute('data-received'), false);

  resolvePromise({
    applicable: true,
    visible: true,
    state: 'downloading',
    tone: 'neutral',
    bytes_received: 2000,
    bytes_total: 5000,
    cause: null,
    recovery_representable: true,
    command: null,
  });
  await loadPromise;
  assert.strictEqual(env.speechSetup.getAttribute('data-state'), 'unavailable');

  env.context.getJson = async () => ({
    applicable: true,
    visible: true,
    state: 'verifying',
    tone: 'neutral',
    bytes_received: 5000,
    bytes_total: 5000,
    cause: null,
    recovery_representable: true,
    command: null,
  });
  await vm.runInContext('loadSpeechSetup()', env.context);
  assert.strictEqual(env.speechSetup.getAttribute('data-state'), 'verifying');
  assert.ok(env.speechSetup.classList.contains('speech-setup-tone-neutral'));
});

test('meaningful speech details keep their open state and focus across refresh', async () => {
  const env = createSpeechEnvironment();
  env.context.getJson = async () => ({
    applicable: true,
    visible: true,
    state: 'paused',
    tone: 'calm',
    bytes_received: null,
    bytes_total: null,
    cause: 'install_cancelled',
    recovery_representable: true,
    command: 'solstone journal install-provider parakeet',
  });
  await vm.runInContext('loadSpeechSetup()', env.context);

  env.detailsEl.open = true;
  env.summaryEl.focus();
  assert.strictEqual(env.detailsEl.open, true);
  assert.strictEqual(env.doc.activeElement, env.summaryEl);

  env.context.getJson = async () => ({
    applicable: true,
    visible: true,
    state: 'paused',
    tone: 'calm',
    bytes_received: null,
    bytes_total: null,
    cause: 'install_cancelled',
    recovery_representable: true,
    command: 'solstone journal install-provider parakeet',
  });
  await vm.runInContext('loadSpeechSetup()', env.context);

  assert.strictEqual(env.detailsEl.open, true);
  assert.strictEqual(env.doc.activeElement, env.summaryEl);
  assert.strictEqual(env.detailsEl.hidden, false);
});

test('applicable: false leaves row hidden and later rejection also leaves it hidden', async () => {
  const env = createSpeechEnvironment();
  env.context.getJson = async () => ({
    applicable: false,
    visible: false,
    state: null,
    tone: null,
    bytes_received: null,
    bytes_total: null,
    cause: null,
    recovery_representable: false,
    command: null,
  });
  await vm.runInContext('loadSpeechSetup()', env.context);
  assert.strictEqual(env.speechSetup.hidden, true);

  env.context.getJson = async () => {
    throw new Error('fetch error');
  };
  await vm.runInContext('loadSpeechSetup()', env.context);
  assert.strictEqual(env.speechSetup.hidden, true);
});

test('mediaBacklogLine remains after speechSetup in brain card', async () => {
  const env = createSpeechEnvironment();
  const mediaBacklog = env.doc.createElement('div');
  mediaBacklog.id = 'mediaBacklogLine';
  env.brain.appendChild(mediaBacklog);

  env.context.getJson = async () => ({
    applicable: true,
    visible: true,
    state: 'downloading',
    tone: 'neutral',
    bytes_received: 1000,
    bytes_total: 5000,
    cause: null,
    recovery_representable: true,
    command: null,
  });
  await vm.runInContext('loadSpeechSetup()', env.context);
  assert.strictEqual(env.speechSetup.nextSibling, mediaBacklog);
  const children = env.brain.children;
  assert.ok(children.indexOf(env.speechSetup) < children.indexOf(mediaBacklog));
});

test('primary Health settles before its independent media read, which renders positive and zero counts', async () => {
  const env = createSpeechEnvironment();
  const calls = [];
  let finishPrimary;
  let finishMedia;
  env.context.window.apiJson = url => {
    calls.push(url);
    return new Promise(resolve => {
      if (url === '/app/health/api/state') finishPrimary = resolve;
      else finishMedia = resolve;
    });
  };
  Object.assign(env.context, {
    clearHealthStateError() {}, renderWorkProgress() {}, renderBacklogState() {},
    renderAgentErrorsState() {}, renderHealthStateError() {}, keepReceipt() {}, drawIntegrity() {}, updateStatusSummary() {},
  });
  vm.runInContext(sourceBlock(env.source, 'function renderMediaBacklog(', 'function renderWorkProgress('), env.context);
  vm.runInContext(sourceBlock(env.source, 'function loadHealthState(', 'let timeoutFired ='), env.context);
  const primary = vm.runInContext('loadHealthState()', env.context);
  assert.deepStrictEqual(calls, ['/app/health/api/state']);
  finishPrimary({ work: {}, search_index: {}, backlog: {}, agent_errors: {} });
  await primary;
  assert.deepStrictEqual(calls, ['/app/health/api/state', '/app/health/api/media-backlog']);
  assert.strictEqual(env.doc.getElementById('mediaBacklogLine'), null);
  finishMedia({ segment_backlog: { not_sensed: 7 } });
  await settled();
  assert.ok(env.doc.getElementById('mediaBacklogLine').textContent.includes('7'));
  env.context.window.apiJson = async url => {
    calls.push(url);
    return { segment_backlog: { not_sensed: 0 } };
  };
  await vm.runInContext('loadMediaBacklog()', env.context);
  assert.strictEqual(env.doc.getElementById('mediaBacklogLine'), null);
  let reportedError = false;
  const mediaCallsBeforeFailure = calls.filter(url => url === '/app/health/api/media-backlog').length;
  env.context.window.apiJson = async url => {
    calls.push(url);
    throw new Error('primary failed');
  };
  env.context.renderHealthStateError = () => { reportedError = true; };
  await vm.runInContext('loadHealthState()', env.context);
  await settled();
  assert.ok(reportedError);
  assert.strictEqual(calls.filter(url => url === '/app/health/api/media-backlog').length, mediaCallsBeforeFailure + 1);
  assert.ok(!calls.includes('/api/health/summary'));
});

test('initHealth fires health:initial-ready while speech setup read is still pending', async () => {
  const env = createSpeechEnvironment();
  let initialReadyFired = false;
  env.doc.addEventListener('health:initial-ready', () => {
    initialReadyFired = true;
  });

  env.context.getJson = () => new Promise(() => {});
  env.context.requestAnimationFrame = (fn) => fn();
  env.context.healthInfoReady = Promise.resolve();
  env.context.registeredClientsReady = Promise.resolve();
  env.context.loadHealthState = () => Promise.resolve();
  env.context.loadBackupStatus = () => Promise.resolve();
  env.context.applyHealthCopy = () => {};
  env.context.focusBackupDetails = () => {};
  env.context.focusTechnicalDetails = () => {};
  env.context.focusRecentErrors = () => {};
  env.context.runRecentErrorsFocus = () => {};
  env.context.initHealthRealtime = () => {};
  env.context.healthInitialized = false;

  const initHealthCode = sourceBlock(env.source, 'function initHealth()', "// The shell's status block stands");
  vm.runInContext(initHealthCode, env.context);

  vm.runInContext('initHealth()', env.context);

  await new Promise(resolve => setImmediate(resolve));
  await new Promise(resolve => setImmediate(resolve));

  assert.strictEqual(initialReadyFired, true);
  assert.strictEqual(vm.runInContext('speechReadPending', env.context), true);
});

test('after successful applicable visible downloading payload, later getJson result of {} paints unavailable, clears bytes, and leaves row shown', async () => {
  const env = createSpeechEnvironment();
  env.context.getJson = async () => ({
    applicable: true,
    visible: true,
    state: 'downloading',
    tone: 'neutral',
    bytes_received: 1000,
    bytes_total: 5000,
    cause: null,
    recovery_representable: true,
    command: null,
  });
  await vm.runInContext('loadSpeechSetup()', env.context);
  assert.strictEqual(env.speechSetup.hidden, false);
  assert.strictEqual(env.speechSetup.getAttribute('data-state'), 'downloading');
  assert.strictEqual(env.bytesEl.getAttribute('data-received'), '1000');
  assert.strictEqual(env.bytesEl.getAttribute('data-total'), '5000');

  env.context.getJson = async () => ({});
  await vm.runInContext('loadSpeechSetup()', env.context);

  assert.strictEqual(env.speechSetup.hidden, false);
  assert.strictEqual(env.speechSetup.getAttribute('data-state'), 'unavailable');
  assert.ok(env.speechSetup.classList.contains('speech-setup-tone-unavailable'));
  assert.strictEqual(env.bytesEl.hasAttribute('data-received'), false);
  assert.strictEqual(env.bytesEl.hasAttribute('data-total'), false);
  assert.strictEqual(env.bytesEl.hidden, true);
});

test('first load returning {} on an applicable host shows unavailable', async () => {
  const env = createSpeechEnvironment();
  env.context.getJson = async () => ({});
  await vm.runInContext('loadSpeechSetup()', env.context);

  assert.strictEqual(env.speechSetup.hidden, false);
  assert.strictEqual(env.speechSetup.getAttribute('data-state'), 'unavailable');
});

test('after successful applicable visible: false payload, later {applicable: 1} paints unavailable and does not leave row hidden', async () => {
  const env = createSpeechEnvironment();
  env.context.getJson = async () => ({
    applicable: true,
    visible: false,
    state: null,
    tone: null,
    bytes_received: null,
    bytes_total: null,
    cause: null,
    recovery_representable: false,
    command: null,
  });
  await vm.runInContext('loadSpeechSetup()', env.context);
  assert.strictEqual(env.speechSetup.hidden, true);

  env.context.getJson = async () => ({ applicable: 1 });
  await vm.runInContext('loadSpeechSetup()', env.context);

  assert.strictEqual(env.speechSetup.hidden, false);
  assert.strictEqual(env.speechSetup.getAttribute('data-state'), 'unavailable');
  assert.ok(env.speechSetup.classList.contains('speech-setup-tone-unavailable'));
});

test('an initial rejected speech read is unavailable on an applicable host', async () => {
  const env = createSpeechEnvironment();
  env.context.getJson = async () => { throw new Error('read failed'); };
  await vm.runInContext('loadSpeechSetup()', env.context);
  assert.strictEqual(env.speechSetup.hidden, false);
  assert.strictEqual(env.speechSetup.dataset.state, 'unavailable');
  assert.strictEqual(env.bytesEl.hidden, true);
});

test('an initial rejected speech read stays absent on an unsupported host', async () => {
  const env = createSpeechEnvironment(false);
  env.context.getJson = async () => { throw new Error('read failed'); };
  await vm.runInContext('loadSpeechSetup()', env.context);
  assert.strictEqual(env.speechSetup.hidden, true);
});

test('malformed visible speech presentations clear progress and become unavailable', async () => {
  const env = createSpeechEnvironment();
  const progress = { applicable: true, visible: true, state: 'downloading', tone: 'neutral',
    bytes_received: 10, bytes_total: 20, cause: null, recovery_representable: true, command: null };
  for (const bad of [
    { ...progress, visible: null },
    { ...progress, state: 'future-state' },
    { ...progress, state: 'toString' },
    { ...progress, tone: 'future-tone' },
    { ...progress, bytes_received: -1 },
    { ...progress, command: {} },
  ]) {
    env.context.getJson = async () => progress;
    await vm.runInContext('loadSpeechSetup()', env.context);
    env.context.getJson = async () => bad;
    await vm.runInContext('loadSpeechSetup()', env.context);
    assert.strictEqual(env.speechSetup.dataset.state, 'unavailable');
    assert.strictEqual(env.bytesEl.hidden, true);
  }
});

test('empty speech details disappear and resolved setup keeps focus in processing', async () => {
  const env = createSpeechEnvironment();
  const paused = { applicable: true, visible: true, state: 'paused', tone: 'calm',
    bytes_received: null, bytes_total: null, cause: 'install_cancelled', recovery_representable: true,
    command: 'solstone journal install-provider parakeet' };
  env.context.getJson = async () => paused;
  await vm.runInContext('loadSpeechSetup()', env.context);
  assert.strictEqual(env.detailsEl.hidden, false);
  env.summaryEl.focus();
  env.context.getJson = async () => ({ ...paused, state: 'downloading', tone: 'neutral', cause: null, command: null });
  await vm.runInContext('loadSpeechSetup()', env.context);
  assert.strictEqual(env.detailsEl.hidden, true);
  assert.strictEqual(env.doc.activeElement, env.doc.getElementById('speechSetupState'));
  env.context.getJson = async () => ({ ...paused, visible: false, state: null, tone: null, command: null });
  await vm.runInContext('loadSpeechSetup()', env.context);
  assert.strictEqual(env.speechSetup.hidden, true);
  assert.strictEqual(env.doc.activeElement, env.doc.getElementById('brainHealthStatus'));
});


// The closed fold as the page's markup has it, with the status pane still
// outside it, as it is until the page has mounted.
function addTechnicalDetails(doc) {
  const fold = doc.createElement('details'); fold.id = 'technicalDetails';
  const parts = {};
  for (const id of ['localPrograms', 'systemVitals', 'serviceLogs', 'healthSystemDetails']) {
    parts[id] = doc.createElement('section'); parts[id].id = id; fold.appendChild(parts[id]);
  }
  const pane = doc.createElement('section'); pane.id = 'status-pane';
  parts['quiet-notifs-section'] = doc.createElement('div'); parts['quiet-notifs-section'].id = 'quiet-notifs-section';
  pane.appendChild(parts['quiet-notifs-section']);
  const outside = doc.createElement('section'); outside.id = 'workProgress';
  doc.body.append(outside, fold, pane);
  return { fold, parts, outside };
}

test('the technical parts of the page are inside one closed fold', () => {
  const markup = fs.readFileSync(path.join(crateDir, 'assets/workspace.html'), 'utf8');
  const [before, fold] = markup.split('<details class="technical-details" id="technicalDetails" data-place="technical">');
  assert.ok(fold, 'the fold is there, and closed');
  for (const id of ['localPrograms', 'systemVitals', 'serviceLogs', 'healthSystemDetails']) {
    assert.ok(fold.includes(`id="${id}"`) && !before.includes(`id="${id}"`), id);
  }
  const summary = fold.slice(0, fold.indexOf('</summary>'));
  assert.ok(summary.includes('id="logErrorBadge"'), 'log errors show on the closed fold');
  assert.ok(before.includes('id="healthVersionNotice"'), 'a version that needs you shows above it');
});

function createTechnicalDetailsEnvironment() {
  const env = createSpeechEnvironment();
  const listeners = {};
  env.context.window.location = { hash: '' };
  env.context.window.addEventListener = (type, listener) => { (listeners[type] ||= []).push(listener); };
  env.context.getJson = () => new Promise(() => {});
  env.context.requestAnimationFrame = (fn) => fn();
  env.context.healthInfoReady = Promise.resolve();
  env.context.registeredClientsReady = Promise.resolve();
  env.context.loadHealthState = () => Promise.resolve();
  env.context.loadBackupStatus = () => Promise.resolve();
  for (const name of ['applyHealthCopy', 'focusBackupDetails', 'focusRecentErrors', 'runRecentErrorsFocus', 'initHealthRealtime']) env.context[name] = () => {};
  vm.runInContext(sourceBlock(env.source, 'function openTechnicalDetails()', 'const SPEECH_SETUP_COPY ='), env.context);
  vm.runInContext(sourceBlock(env.source, 'function initHealth()', "// The shell's status block stands"), env.context);
  const { fold, parts, outside } = addTechnicalDetails(env.doc);
  const open = async (hash) => {
    fold.open = false;
    for (const part of [...Object.values(parts), outside, fold]) part.scrolledIntoView = false;
    env.context.window.location.hash = hash;
    env.context.healthInitialized = false;
    vm.runInContext('initHealth()', env.context);
  };
  return { env, listeners, fold, parts, outside, open };
}

test('a link to anything under technical details opens the fold and scrolls to it', async () => {
  const { env, listeners, fold, parts, open } = createTechnicalDetailsEnvironment();
  for (const [id, part] of Object.entries(parts)) {
    await open('#' + id);
    assert.strictEqual(fold.open, true, `${id} opens as the page starts`);
    assert.strictEqual(part.scrolledIntoView, true, `${id} is scrolled to`);
    // What loads above it moves it, so it is scrolled to again.
    part.scrolledIntoView = false;
    await new Promise(resolve => setImmediate(resolve));
    assert.strictEqual(part.scrolledIntoView, true, `${id} is scrolled to once the page has loaded`);
  }
  for (const hash of ['', '#workProgress', '#focus=recent-errors&day=today', '#nothing']) {
    await open(hash);
    await new Promise(resolve => setImmediate(resolve));
    assert.strictEqual(fold.open, false, `${hash || 'no link'} leaves it closed`);
  }
  env.context.window.location.hash = '#serviceLogs';
  listeners.hashchange.forEach(listener => listener());
  assert.strictEqual(fold.open, true, 'a link followed on the page opens it too');
});

test('a link to the version lands on it above the fold, and opens the fold only when it is inside', async () => {
  for (const needsYou of [true, false]) {
    const { env, fold, parts, open } = createTechnicalDetailsEnvironment();
    const usual = parts.healthSystemDetails;
    const notice = env.doc.createElement('section'); notice.id = 'healthVersionNotice'; notice.hidden = true;
    env.doc.body.appendChild(notice);
    const landed = () => [notice, usual].map(part => Boolean(part.scrolledIntoView));
    await open('#healthSystemDetails');
    await new Promise(resolve => setImmediate(resolve));
    assert.deepStrictEqual([fold.open, ...landed()], [false, false, false], 'it waits until the shell says where the version is');
    notice.hidden = !needsYou;
    notice.dataset.placed = 'true';
    env.doc.dispatchEvent({ type: 'health:version-placed' });
    assert.deepStrictEqual([fold.open, ...landed()], [!needsYou, needsYou, !needsYou]);
    notice.scrolledIntoView = false;
    await open('#healthSystemDetails');
    assert.deepStrictEqual([fold.open, ...landed()], [!needsYou, needsYou, !needsYou], 'and the same once it is known');
    await open('#serviceLogs');
    assert.strictEqual(fold.open, true, 'other links still open the fold');
  }
});

test('programs that load late are scrolled to once, when they arrive', async () => {
  const { doc, context } = createEnvironment();
  const { fold, parts } = addTechnicalDetails(doc);
  const rows = doc.createElement('div'); rows.setAttribute('data-local-programs', '');
  parts.localPrograms.appendChild(rows);
  parts.localPrograms.hidden = true;
  context.window.location = { hash: '#localPrograms' };
  context.healthInfoReady = Promise.resolve(); context.state.localProgramsAvailable = true;
  context.window.apiJson = async () => ({ items: [] });
  vm.runInContext(sourceBlock(loadHealthSource(), 'function openTechnicalDetails()', 'const SPEECH_SETUP_COPY ='), context);
  vm.runInContext(sourceBlock(loadHealthSource(), 'async function loadLocalPrograms()', 'function refreshStatusReads()'), context);
  await vm.runInContext('loadLocalPrograms()', context);
  assert.strictEqual(fold.open, true);
  assert.strictEqual(parts.localPrograms.scrolledIntoView, true);
  fold.open = false; parts.localPrograms.scrolledIntoView = false;
  await vm.runInContext('loadLocalPrograms()', context);
  assert.strictEqual(fold.open, false, 'a refresh never opens it again');
  assert.strictEqual(parts.localPrograms.scrolledIntoView, false);
});

test('local TCP programs render untrusted product names as text and replace stale rows', async () => {
  const { doc, context } = createEnvironment();
  const section = doc.createElement('section'); section.id = 'localPrograms';
  const rows = doc.createElement('div'); rows.setAttribute('data-local-programs', '');
  section.appendChild(rows); doc.body.appendChild(section);
  context.healthInfoReady = Promise.resolve(); context.state.localProgramsAvailable = true;
  const product = '<img src=x onerror=bad()>';
  context.window.apiJson = async () => ({ items: [{ program: product, count: 12, last_seen: 1 }] });
  vm.runInContext(sourceBlock(loadHealthSource(), 'async function loadLocalPrograms()', 'function refreshStatusReads()'), context);
  await vm.runInContext('loadLocalPrograms()', context);
  assert.strictEqual(section.hidden, false);
  assert.strictEqual(rows.children.length, 1);
  assert.ok(rows.children[0].textContent.includes(product));
  context.window.apiJson = async () => ({ items: [] });
  await vm.runInContext('loadLocalPrograms()', context);
  assert.strictEqual(rows.children.length, 0);
});

test('local TCP programs do not request unavailable transports and surface read failures', async () => {
  const { doc, context } = createEnvironment();
  const section = doc.createElement('section'); section.id = 'localPrograms';
  const rows = doc.createElement('div'); rows.setAttribute('data-local-programs', '');
  section.appendChild(rows); doc.body.appendChild(section);
  context.healthInfoReady = Promise.resolve(); context.state.localProgramsAvailable = false;
  let requests = 0; context.window.apiJson = async () => { requests += 1; throw new Error('offline'); };
  vm.runInContext(sourceBlock(loadHealthSource(), 'async function loadLocalPrograms()', 'function refreshStatusReads()'), context);
  await vm.runInContext('loadLocalPrograms()', context);
  assert.strictEqual(requests, 0); assert.strictEqual(section.hidden, true);
  context.state.localProgramsAvailable = true;
  await vm.runInContext('loadLocalPrograms()', context);
  assert.strictEqual(requests, 1); assert.strictEqual(section.hidden, false);
  assert.ok(rows.textContent.length > 0);
});

// A clock the cases move by hand: timers run in due order, one at a time.
function manualClock() {
  let now = 0;
  let nextId = 1;
  const timers = new Map();
  return {
    setTimeout: (fn, ms) => {
      const id = nextId++;
      timers.set(id, { fn, due: now + Math.max(0, Number(ms) || 0) });
      return id;
    },
    clearTimeout: (id) => { timers.delete(id); },
    pending: () => timers.size,
    now: () => now,
    advance(ms) {
      const until = now + ms;
      for (;;) {
        let next = null;
        for (const [id, timer] of timers) if (timer.due <= until && (!next || timer.due < next[1].due)) next = [id, timer];
        if (!next) break;
        timers.delete(next[0]);
        now = next[1].due;
        next[1].fn();
      }
      now = until;
    },
  };
}

function domEvent(type, bubbles = false) {
  return { type, bubbles, cancelBubble: false, defaultPrevented: false,
    preventDefault() { this.defaultPrevented = true; }, stopPropagation() { this.cancelBubble = true; } };
}

function listenerCount(target) {
  return Object.values(target.listeners).reduce((total, list) => total + list.length, 0);
}

// The log card's filters and lines, with the page's own change handlers and
// the shell's focus helpers over a hand-moved clock.
function logFilterEnvironment() {
  const source = loadHealthSource();
  const doc = new Document();
  const clock = manualClock();
  const requests = [];
  const ask = (url) => { requests.push(String(url)); return new Promise(() => {}); };
  const card = doc.createElement('section');
  card.setAttribute('class', 'logs-card');
  doc.body.appendChild(card);
  const controls = doc.createElement('div');
  controls.setAttribute('class', 'logs-controls');
  card.appendChild(controls);
  const select = (id, values) => {
    const el = doc.createElement('select');
    el.id = id;
    for (const value of values) {
      const option = doc.createElement('option');
      option.value = value;
      el.appendChild(option);
    }
    el.value = values[0];
    controls.appendChild(el);
    return el;
  };
  const part = (tag) => { const el = doc.createElement(tag); card.appendChild(el); return el; };
  const elements = {
    logServiceFilter: select('logServiceFilter', ['all']),
    logLevelFilter: select('logLevelFilter', ['all', 'error', 'warning', 'info']),
    logStreamFilter: select('logStreamFilter', ['all', 'stdout', 'stderr']),
    logsViewport: part('div'),
    logsAnnouncer: part('p'),
    logErrorBadge: part('span'),
    logsSummaryBadge: part('span'),
    logsCollapseIndicator: part('span'),
  };
  const window = { setTimeout: clock.setTimeout, clearTimeout: clock.clearTimeout, fetch: ask, apiJson: ask, location: { search: '' } };
  const context = vm.createContext({
    window, document: doc, elements, console, CSS: { escape: String },
    state: { logLevelFilter: 'all', serviceLogs: new Map(), logCollapsedServices: new Map(), logTotalCount: 0,
      logErrorCount: 0, lastLogTs: null, lastLogFilter: null, logsCollapsed: false, deepLinkMode: false,
      logFollow: true, pendingLogAnchor: null },
    setTimeout: clock.setTimeout, clearTimeout: clock.clearTimeout, requestAnimationFrame: (fn) => fn(),
    fetch: ask, getJson: ask, updateLogsBadge() {},
  });
  loadHealthCatalog(context);
  vm.runInContext(sourceBlock(source, 'const HEALTH_LOGS_COPY =', 'const HEALTH_GLANCE_COPY ='), context);
  vm.runInContext(sourceBlock(source, 'const SERVICE_NAMES =', '// Readable names for talent ids'), context);
  vm.runInContext('let programmaticScroll = false;', context);
  vm.runInContext(sourceBlock(source, 'function isAtBottom(', 'function recentErrorGroupKey('), context);
  vm.runInContext(sourceBlock(source, 'const LOG_BUFFER_SIZE =', '// Event handlers by tract'), context);
  const logLine = (name, line, stream = 'stdout') => context.handleLogsEvent({ event: 'line', name, line, stream, ts: 1 });
  logLine('cortex', 'INFO cortex ready');
  logLine('observer', 'WARNING observer slow', 'stderr');
  vm.runInContext(sourceBlock(source, '// Log controls', "elements.logsViewport.addEventListener('scroll'"), context);
  const pick = (el, value) => {
    el.focus();
    el.value = value;
    el.dispatchEvent(domEvent('change', true));
  };
  // A phone's late blur: focus goes to the page, with nothing pressed.
  const lateBlur = (el) => {
    doc.activeElement = doc.body;
    el.dispatchEvent(domEvent('blur'));
    // focusout reaches the document too, as in a browser (this model's
    // bubbling stops at the root element).
    const out = domEvent('focusout', true);
    el.dispatchEvent(out);
    doc.dispatchEvent(out);
  };
  const listeners = () => listenerCount(doc) + Object.values(elements).reduce((total, el) => total + listenerCount(el), 0);
  return { doc, elements, clock, requests, logLine, pick, lateBlur, listeners };
}

const LOG_FILTER_PICKS = [
  { id: 'logServiceFilter', value: 'cortex', blurAt: 865 },
  { id: 'logLevelFilter', value: 'error', blurAt: 729 },
  { id: 'logStreamFilter', value: 'stderr', blurAt: 865 },
];

for (const { id, value, blurAt } of LOG_FILTER_PICKS) {
  test(`a phone's late blur after a pick from ${id} lands back on that same filter`, () => {
    const env = logFilterEnvironment();
    const filter = env.doc.getElementById(id);
    const before = env.listeners();
    env.pick(filter, value);
    assert.ok(env.doc.activeElement === filter, 'the pick leaves focus on the filter');
    env.clock.advance(400);
    // A log line from a service not seen yet adds an option to the service filter.
    const options = env.elements.logServiceFilter.children.length;
    env.logLine('importer', 'INFO importer started');
    assert.strictEqual(env.elements.logServiceFilter.children.length, options + 1);
    env.clock.advance(blurAt - 400);
    env.lateBlur(filter);
    assert.ok(env.doc.activeElement === env.doc.body, 'the blur leaves focus on the page');
    env.clock.advance(0);
    assert.ok(env.doc.activeElement === filter, 'focus is back on the filter it left');
    assert.ok(env.doc.getElementById(id) === filter, 'the filter was not drawn again');
    assert.strictEqual(env.listeners(), before);
    assert.strictEqual(env.clock.pending(), 0);
  });

  test(`a pick from ${id} with no late blur keeps focus, leaves no wait behind and asks the server for nothing`, () => {
    const env = logFilterEnvironment();
    const filter = env.doc.getElementById(id);
    const before = env.listeners();
    env.pick(filter, value);
    env.clock.advance(2000);
    assert.ok(env.doc.activeElement === filter, 'focus stays on the filter');
    assert.strictEqual(env.listeners(), before);
    assert.strictEqual(env.clock.pending(), 0);
    assert.strictEqual(env.requests.length, 0);
  });
}

test('a tap after a level pick and before the late blur leaves focus on the page', () => {
  const env = logFilterEnvironment();
  const filter = env.elements.logLevelFilter;
  const before = env.listeners();
  env.pick(filter, 'warning');
  env.clock.advance(300);
  env.doc.dispatchEvent(domEvent('pointerdown'));
  env.clock.advance(429);
  env.lateBlur(filter);
  env.clock.advance(0);
  assert.ok(env.doc.activeElement === env.doc.body, 'the tap ended the wait');
  assert.strictEqual(env.listeners(), before);
  assert.strictEqual(env.clock.pending(), 0);
});

function createIntegrityEnvironment() {
  const source = loadHealthSource();
  const doc = new Document();
  const section = doc.createElement('section');
  section.id = 'integrity';
  const badge = doc.createElement('span'); badge.id = 'integrityBadge';
  const actions = doc.createElement('div'); actions.id = 'integrityActions';
  const headline = doc.createElement('p'); headline.id = 'integrityHeadline';
  const meta = doc.createElement('p'); meta.id = 'integrityMeta';
  const checksumLine = doc.createElement('p'); checksumLine.id = 'integrityChecksumLine';
  const scopeNote = doc.createElement('p'); scopeNote.id = 'integrityScopeNote';
  const actionStatus = doc.createElement('p'); actionStatus.id = 'integrityActionStatus';
  const findings = doc.createElement('div'); findings.id = 'integrityFindings';
  const older = doc.createElement('div'); older.id = 'integrityOlderMissing';
  const coverage = doc.createElement('details'); coverage.id = 'integrityCoverage';
  section.append(badge, actions, headline, meta, checksumLine, scopeNote, actionStatus, findings, older, coverage);
  doc.body.appendChild(section);

  const posts = [];
  const confirms = [];
  let confirmAnswer = true;
  let nextResponse = { status: 200, ok: true, body: { status: 'ok', integrity: { state: 'ok', checked_at_ms: 1778760000000, days_checked: 1, days_total: 1, days_unreadable: 0, incomplete: false, findings: [], older_missing_originals: [] } } };
  let summaryUpdates = 0;

  const context = vm.createContext({
    document: doc,
    window: {
      JournalFormat: {
        day: (d) => `day-${d}`,
        timestamp: (iso) => `ts-${iso}`,
      },
      SolQuestion: {
        async ask(opts) {
          confirms.push(opts);
          return confirmAnswer;
        },
      },
    },
    state: { backupConfigured: false, integrity: null, journalDisk: null, integrityBusy: false },
    fetch: async (url, init = {}) => {
      posts.push({ url, method: init.method || 'GET', body: init.body ? JSON.parse(init.body) : null });
      const r = nextResponse;
      return {
        status: r.status,
        ok: r.ok,
        json: async () => r.body,
      };
    },
    updateStatusSummary: () => { summaryUpdates += 1; },
    logHealthError: () => {},
    console,
    encodeURIComponent,
    Date,
    Math,
    Number,
    String,
    Array,
    Object,
    Set,
  });
  loadHealthCatalog(context);
  // The page's own clock, beside this page's plain days and dates, and its own help.
  const { day, timestamp } = context.window.JournalFormat;
  vm.runInContext(dateFormatSource, context);
  context.window.JournalFormat = { day, timestamp, segmentTimeOfDay: context.window.JournalFormat.segmentTimeOfDay };
  vm.runInContext(fs.readFileSync(path.resolve(crateDir, '../solstone-core-backup-web/assets/backup-status.js'), 'utf8'), context);
  vm.runInContext(
    sourceBlock(source, '// ========== JOURNAL INTEGRITY ==========', '// ========== END JOURNAL INTEGRITY =========='),
    context,
  );
  return {
    doc,
    context,
    section,
    badge,
    actions,
    headline,
    meta,
    checksumLine,
    scopeNote,
    actionStatus,
    findings,
    older,
    coverage,
    posts,
    confirms,
    setConfirm: (val) => { confirmAnswer = val; },
    setNextResponse: (resp) => { nextResponse = resp; },
    summaryUpdates: () => summaryUpdates,
  };
}

test('integrity card renders all 7 verdict states and synthesizes live low disk even when not_checked_yet', () => {
  const env = createIntegrityEnvironment();
  const render = (receipt, disk = null) => {
    env.context.r = receipt;
    env.context.d = disk;
    vm.runInContext('renderIntegrityCard(r, d);', env.context);
  };

  // 1. ok routine (checksums null)
  render({ state: 'ok', checked_at_ms: 1778760000000, days_checked: 10, days_total: 10, days_unreadable: 0, incomplete: false, findings: [], older_missing_originals: [], checksums: null });
  assert.strictEqual(env.section.dataset.verdict, 'ok');
  assert.strictEqual(env.badge.dataset.tone, 'ok');
  assert.strictEqual(env.scopeNote.hidden, false);
  assert.strictEqual(env.checksumLine.hidden, true);

  // 2. ok deep checksums full
  render({ state: 'ok', checked_at_ms: 1778760000000, days_checked: 10, days_total: 10, days_unreadable: 0, incomplete: false, findings: [], older_missing_originals: [], checksums: { verified_at_ms: 1778760000000, checksums_verified: 5, checksums_total_kept: 5, checksums_unavailable_older: 0, mismatches: 0, incomplete: false } });
  assert.strictEqual(env.section.dataset.verdict, 'ok');
  assert.strictEqual(env.checksumLine.hidden, false);
  assert.strictEqual(env.scopeNote.hidden, true);

  // 2b. ok checksums with 0 kept originals keeps routine headline (never claims "all kept originals match")
  render({ state: 'ok', checked_at_ms: 1778760000000, days_checked: 10, days_total: 10, days_unreadable: 0, incomplete: false, findings: [], older_missing_originals: [], checksums: { verified_at_ms: 1778760000000, checksums_verified: 0, checksums_total_kept: 0, checksums_unavailable_older: 0, mismatches: 0, incomplete: false } });
  assert.strictEqual(env.headline.textContent, env.context.window.JournalI18n.render('journal.window.health.integrity.headline.ok.routine'));
  assert.strictEqual(env.checksumLine.hidden, false);

  // 3. ok deep checksums partial
  render({ state: 'ok', checked_at_ms: 1778760000000, days_checked: 10, days_total: 10, days_unreadable: 0, incomplete: false, findings: [], older_missing_originals: [], checksums: { verified_at_ms: 1778760000000, checksums_verified: 5, checksums_total_kept: 8, checksums_unavailable_older: 3, mismatches: 0, incomplete: false } });
  assert.strictEqual(env.section.dataset.verdict, 'ok');
  assert.strictEqual(env.headline.textContent, env.context.window.JournalI18n.render('journal.window.health.integrity.headline.ok.checksums.partial'));

  // 4. incomplete (never green; offers finish-check + check-from-start actions)
  render({ state: 'incomplete', checked_at_ms: 1778760000000, days_checked: 4, days_total: 10, days_unreadable: 2, incomplete: true, findings: [], older_missing_originals: [] });
  assert.strictEqual(env.section.dataset.verdict, 'incomplete');
  assert.strictEqual(env.badge.dataset.tone, 'warn');
  assert.ok(env.actions.querySelector('[data-integrity-action="finish-check"]'));
  assert.ok(env.actions.querySelector('[data-integrity-action="check-from-start"]'));
  assert.strictEqual(env.scopeNote.hidden, false);

  // 5. not_checked_yet (calm neutral hollow ring, never green)
  render({ state: 'not_checked_yet', checked_at_ms: null, days_checked: 0, days_total: 0, days_unreadable: 0, incomplete: false, findings: [], older_missing_originals: [] });
  assert.strictEqual(env.section.dataset.verdict, 'not_checked_yet');
  assert.strictEqual(env.badge.dataset.tone, 'neutral');
  assert.ok(env.badge.querySelector('.integrity-badge-ring'));
  assert.strictEqual(env.meta.textContent, '', 'a check that never ran has no date');

  // 5b. not_checked_yet + live journal_disk.low promotes to needs_attention with /app/settings/#storage
  render(
    { state: 'not_checked_yet', checked_at_ms: null, days_checked: 0, days_total: 0, days_unreadable: 0, incomplete: false, findings: [], older_missing_originals: [] },
    { free_bytes: 5000000000, total_bytes: 100000000000, floor_bytes: 20000000000, percent_used: 95, low: true },
  );
  assert.strictEqual(env.section.dataset.verdict, 'needs_attention');
  assert.strictEqual(env.badge.dataset.tone, 'danger');
  assert.ok(env.findings.querySelector('[data-finding-kind="low_disk_space"] a[href="/app/settings/#storage"]'));

  // 6. unavailable (amber, never green)
  render({ state: 'unavailable', unavailable: true, checked_at_ms: null, findings: [] });
  assert.strictEqual(env.section.dataset.verdict, 'unavailable');
  assert.strictEqual(env.badge.dataset.tone, 'warn');
  assert.strictEqual(env.coverage.hidden, true);

  // 7. maintenance (0 Tier 1, 1 Tier 2 undeclared facet)
  render({ state: 'maintenance', checked_at_ms: 1778760000000, days_checked: 5, days_total: 5, days_unreadable: 0, incomplete: false, findings: [{ tier: 2, kind: 'undeclared_facet', facet: 'garden', path: 'facets/garden' }], older_missing_originals: [] });
  assert.strictEqual(env.section.dataset.verdict, 'maintenance');
  assert.strictEqual(env.badge.dataset.tone, 'warn');
  assert.strictEqual(env.findings.querySelector('[data-facet="garden"] .integrity-facet-name')?.textContent, 'garden');
  assert.strictEqual(env.findings.querySelector('.integrity-maintenance-more'), null);

  // 8. unlisted facets share one closed line, however many, and it stays open across refreshes
  const manyMaintenance = Array.from({ length: 7 }, (_, i) => ({
    tier: 2,
    kind: 'undeclared_facet',
    facet: `folder${i + 1}`,
    path: `facets/folder${i + 1}`,
  }));
  render({ state: 'maintenance', checked_at_ms: 1778760000000, days_checked: 5, days_total: 5, days_unreadable: 0, incomplete: false, findings: manyMaintenance, older_missing_originals: [] });
  const fold = env.findings.querySelector('.integrity-facets');
  const { render: say, cardinalQuantity } = env.context.window.JournalI18n;
  assert.strictEqual(fold.open, false);
  assert.strictEqual(fold.querySelector('summary').textContent,
    say('journal.window.health.integrity.facets.fold', [['count', '7'], ['quantity', cardinalQuantity(7)]]));
  assert.strictEqual(fold.querySelectorAll('.integrity-facet-row').length, 7);
  assert.strictEqual(env.findings.querySelectorAll('.integrity-finding').length, 1);
  fold.open = true;
  render({ state: 'maintenance', checked_at_ms: 1778760000000, days_checked: 5, days_total: 5, days_unreadable: 0, incomplete: false, findings: manyMaintenance, older_missing_originals: [] });
  assert.strictEqual(env.findings.querySelector('.integrity-facets').open, true);
});

test('integrity findings wire recovery actions, confirm dialogs, non-chronicle import safety, backup gating, and older_missing_originals', async () => {
  const env = createIntegrityEnvironment();
  env.context.state.backupConfigured = true;
  env.context.r = {
    state: 'needs_attention',
    checked_at_ms: 1778760000000,
    days_checked: 4,
    days_total: 10,
    days_unreadable: 0,
    incomplete: true,
    findings: [
      { tier: 1, kind: 'damaged_transcript_jsonl', path: 'chronicle/20261120/import.chatgpt/090000_60/conversation_transcript.jsonl', day: '20261120', stream: 'import.chatgpt', segment: '090000_60', valid_lines: 3, damaged_lines: 1, truncated_tail: true, interior_damaged: 0 },
      { tier: 1, kind: 'missing_original', path: 'chronicle/20261120/default/100000_60', day: '20261120', stream: 'default', segment: '100000_60', files: ['audio.ogg'] },
      { tier: 1, kind: 'zero_byte_original', path: 'chronicle/20261120/default/110000_60/audio.ogg', day: '20261120', stream: 'default', segment: '110000_60', file: 'audio.ogg' },
      { tier: 1, kind: 'checksum_mismatch', path: 'imports/imp1/originals/file.m4a', file: 'file.m4a' },
      { tier: 1, kind: 'quarantined_ingest', path: 'chronicle/20261120/observer/failed/bad.flac', day: '20261120', file: 'bad.flac' },
      { tier: 1, kind: 'damaged_core_record', path: 'entities/retired.json' },
      { tier: 1, kind: 'operational_heal_recurrence', heal_count: 3, logs: ['health/a.jsonl'] },
      { tier: 1, kind: 'search_index_issue', search_reason: 'retained_prune_guarded' },
      { tier: 1, kind: 'search_index_issue', search_reason: 'edges_failed' },
      { tier: 1, kind: 'search_index_issue', search_reason: 'newer_generation' },
      { tier: 1, kind: 'search_index_issue', search_reason: 'repeated_rebuild' },
      { tier: 1, kind: 'search_index_issue', search_reason: 'check_overdue' },
      { tier: 2, kind: 'undeclared_facet', facet: 'garden', path: 'facets/garden' },
    ],
    older_missing_originals: [
      { path: 'chronicle/20260701/default/080000_60', day: '20260701', stream: 'default', segment: '080000_60', files: ['audio.ogg'] },
    ],
  };
  vm.runInContext('renderIntegrityCard(r, null);', env.context);

  assert.strictEqual(env.section.dataset.verdict, 'needs_attention');
  assert.ok(!env.section.querySelector('a[href*="/app/entities"]'), 'no Entities duplicate link inside Status integrity');
  assert.ok(env.findings.querySelector('[data-finding-kind="missing_original"] a[href="/app/health/#backup"]'), 'backup link shown when configured');

  // Non-chronicle import checksum_mismatch shows /app/import/ link and NO trash-original button.
  const importMismatch = env.findings.querySelector('[data-finding-kind="checksum_mismatch"]');
  assert.ok(importMismatch.querySelector('a[href="/app/import/"]'));
  assert.strictEqual(importMismatch.querySelector('[data-integrity-action="trash-original"]'), null);

  // newer_generation and repeated_rebuild search findings have NO rebuild button; check_overdue uses search-update.
  const searchRows = env.findings.querySelectorAll('[data-finding-kind="search_index_issue"]');
  assert.strictEqual(searchRows.length, 5);
  assert.ok(searchRows[0].querySelector('[data-integrity-action="search-clear-removed"]'));
  assert.ok(searchRows[1].querySelector('[data-integrity-action="search-update"]'));
  assert.strictEqual(searchRows[2].querySelector('button'), null);
  assert.strictEqual(searchRows[3].querySelector('button'), null);
  assert.ok(searchRows[4].querySelector('[data-integrity-action="search-update"]'));

  // Set-aside button fires SolQuestion confirm and POSTs to set-aside-lines.
  const setAsideBtn = env.findings.querySelector('[data-integrity-action="set-aside-lines"]');
  assert.ok(setAsideBtn, 'conversation_transcript.jsonl is set-aside eligible');
  setAsideBtn.dispatchEvent(domEvent('click'));
  await new Promise(r => setTimeout(r, 10));
  assert.strictEqual(env.confirms.length, 1);
  assert.strictEqual(env.posts[0].url, '/app/health/api/integrity/set-aside-lines');
  assert.deepStrictEqual(env.posts[0].body, { paths: ['chronicle/20261120/import.chatgpt/090000_60/conversation_transcript.jsonl'] });
  assert.strictEqual(env.summaryUpdates(), 1);
});

test('integrity offers the repair for per-display and per-source transcripts, not for set-aside lines', () => {
  const offers = (leaf) => {
    const env = createIntegrityEnvironment();
    env.context.r = {
      state: 'needs_attention', checked_at_ms: 1778760000000, days_checked: 1, days_total: 1, days_unreadable: 0, incomplete: false,
      findings: [{ tier: 1, kind: 'damaged_transcript_jsonl', path: `chronicle/20261120/desktop/090000_60/${leaf}`, day: '20261120', stream: 'desktop', segment: '090000_60', valid_lines: 3, damaged_lines: 1, truncated_tail: true, interior_damaged: 0 }],
      older_missing_originals: [],
    };
    vm.runInContext('renderIntegrityCard(r, null);', env.context);
    return env.findings.querySelector('[data-integrity-action="set-aside-lines"]') !== null;
  };
  for (const leaf of ['090000_60_audio.jsonl', 'center_DP-3_screen.jsonl', 'mic_audio.jsonl']) {
    assert.ok(offers(leaf), leaf);
  }
  assert.ok(!offers('browser_pages.wedged-1700000000-lines.jsonl'));
});

test('selectGlanceSentence folds urgent, incomplete, and unavailable integrity states', () => {
  const source = loadHealthSource();
  const context = vm.createContext({
    window: { JournalI18n: null },
    connectError: false,
    document: new Document(),
    STALE_MS: 30000,
    GLANCE_DEVICES_ACTION: { href: '#registeredClientsCard', label: 'view devices' },
    selectDeviceVerdict: () => null,
    heldWorkVerdict: () => null,
    serviceName: (s) => s,
    relativeTime: (ms) => `${ms}ms`,
    ageAgo: () => 'now',
    Array,
    Set,
    Map,
    Number,
    String,
  });
  loadHealthCatalog(context);
  readWell(context);
  vm.runInContext(sourceBlock(source, 'function selectIntegrityGlance(', 'function formatGlanceSentence('), context);

  const base = () => ({
    agents: new Map(),
    imports: new Map(),
    crashed: new Map(),
    clients: new Map(),
    services: new Map([['convey', {}]]),
    connected: true,
    heldWorkCurrent: true,
    health: {},
    backupView: { tone: 'neutral', text: '' },
    searchIndex: null,
    storagePrivacy: null,
    integrity: null,
    journalDisk: null,
  });

  context.s = { ...base(), integrity: { state: 'ok', findings: [] } };
  assert.strictEqual(vm.runInContext('selectGlanceSentence(s, 1000).key', context), 'HEALTH_GLANCE_OK');

  context.s = { ...base(), integrity: { state: 'incomplete', incomplete: true, findings: [] } };
  assert.strictEqual(vm.runInContext('selectGlanceSentence(s, 1000).key', context), 'HEALTH_GLANCE_INTEGRITY_INCOMPLETE');

  context.s = { ...base(), integrity: { state: 'unavailable', unavailable: true, findings: [] } };
  assert.strictEqual(vm.runInContext('selectGlanceSentence(s, 1000).key', context), 'HEALTH_GLANCE_INTEGRITY_UNAVAILABLE');

  context.s = { ...base(), integrity: { state: 'not_checked_yet', findings: [] }, journalDisk: { low: true } };
  assert.strictEqual(vm.runInContext('selectGlanceSentence(s, 1000).key', context), 'HEALTH_GLANCE_INTEGRITY_ATTENTION');
});

test('an unlisted facet says what it holds, and add or trash answers on its own row', async () => {
  const env = createIntegrityEnvironment();
  const facet = (name, extra = {}) => ({ tier: 2, kind: 'undeclared_facet', facet: name, path: `facets/${name}`, ...extra });
  const snapshot = (...findings) => ({ state: findings.length ? 'maintenance' : 'ok', checked_at_ms: 1778760000000, days_checked: 1, days_total: 1, days_unreadable: 0, incomplete: false, findings, older_missing_originals: [] });
  const garden = facet('garden', { file_count: 12, newest_day: '20261120' });
  env.context.r = env.context.state.integrity = snapshot(garden, facet('attic'));
  vm.runInContext('renderIntegrityCard(r, null);', env.context);
  const row = (name) => env.findings.querySelector(`[data-facet="${name}"]`);
  const result = (name) => row(name).querySelector('[data-integrity-result]');
  const press = async (name, action) => {
    row(name).querySelector(`[data-integrity-action="${action}"]`).dispatchEvent(domEvent('click'));
    await new Promise(resolve => setTimeout(resolve, 10));
  };
  const top = env.section.querySelector('#integrityActionStatus') || env.doc.getElementById('integrityActionStatus');
  const holds = row('garden').querySelector('.integrity-facet-holds').textContent;
  assert.ok(holds.includes('12') && holds.includes('day-20261120'), holds);
  assert.strictEqual(row('garden').querySelector('details'), null);

  env.setNextResponse({ status: 500, ok: false, body: { error: { message: 'no' } } });
  await press('garden', 'facet-discard');
  assert.strictEqual(result('garden').dataset.tone, 'error');
  assert.strictEqual(result('garden').hidden, false);
  assert.ok(!top.textContent, 'the far-away status line stays empty');
  assert.strictEqual(row('garden').querySelector('[data-integrity-action="facet-discard"]').disabled, false);

  env.setNextResponse({ status: 200, ok: true, body: { status: 'ok', integrity: snapshot(facet('attic')), facets: [], items: [] } });
  await press('garden', 'facet-add');
  assert.strictEqual(result('garden').dataset.tone, 'info', 'the row stays to say what happened');
  assert.strictEqual(row('garden').querySelector('button'), null);
  assert.ok(row('attic').querySelector('button'), 'the others still offer both actions');
  assert.ok(!top.textContent);
  env.setNextResponse({ status: 200, ok: true, body: { status: 'ok', integrity: snapshot(), facets: [], items: [] } });
  await press('attic', 'facet-add');
  assert.strictEqual(result('attic').dataset.tone, 'info');
  assert.strictEqual(env.findings.querySelector('.integrity-facets'), null, 'with none left there is no line that counts them');
  // A later check that finds the folder again offers both actions again.
  env.context.r = { ...snapshot(garden, facet('attic')), checked_at_ms: 1778760000001 };
  vm.runInContext('renderIntegrityCard(r, null);', env.context);
  assert.ok(row('garden').querySelector('[data-integrity-action="facet-add"]'));
});

test('the two folders the journal made for unfiled activities say so, by exact name', async () => {
  const env = createIntegrityEnvironment();
  const { render, cardinalQuantity } = env.context.window.JournalI18n;
  const facet = (name, extra = {}) => ({ tier: 2, kind: 'undeclared_facet', facet: name, path: `facets/${name}`, file_count: 9, ...extra });
  // Names an owner could have given, however close to the two.
  const owned = ['_', '___', '__work__', '__runtime_facets__', '__RUNTIME_FACET__'];
  env.context.r = { state: 'maintenance', checked_at_ms: 1778760000000, days_checked: 1, days_total: 1, days_unreadable: 0, incomplete: false, older_missing_originals: [],
    findings: [facet('__', { activity_count: 14 }), facet('__RUNTIME_FACETS__', { activity_count: 1 }), ...owned.map(name => facet(name))] };
  vm.runInContext('renderIntegrityCard(r, null);', env.context);
  const row = (name) => env.findings.querySelectorAll('.integrity-facet-row').find(item => item.dataset.facet === name);
  const named = (name) => row(name).querySelector('.integrity-facet-name').textContent;
  const action = (name, kind) => row(name).querySelector(`[data-integrity-action="${kind}"]`);
  const counted = (id, count) => render('journal.window.health.integrity.facets.' + id, [['count', String(count)], ['quantity', cardinalQuantity(count)]]);
  for (const [name, count] of [['__', 14], ['__RUNTIME_FACETS__', 1]]) {
    assert.strictEqual(named(name), render('journal.window.health.integrity.facets.leftover.name', [['folder', name]]));
    // A folder can hold more than activities, so the files are counted too.
    assert.strictEqual(row(name).querySelector('.integrity-facet-holds').textContent, [counted('activities', count), counted('files', 9)].join(' · '));
    assert.strictEqual(action(name, 'facet-add'), null, 'adding it would make a facet with that name');
    assert.ok(action(name, 'facet-discard'));
  }
  for (const name of owned) {
    assert.strictEqual(named(name), name);
    assert.strictEqual(row(name).querySelector('.integrity-facet-holds').textContent, counted('files', 9));
    assert.ok(action(name, 'facet-add') && action(name, 'facet-discard'), name);
  }
  const cards = env.findings.querySelectorAll('[data-finding-kind="undeclared_facet"]');
  const titles = cards.map(card => card.querySelector('.integrity-finding-head').textContent);
  assert.deepStrictEqual(titles, [counted('title', owned.length), counted('leftover.title', 2)], 'the leftovers are not counted as facets');

  // The trash still asks first.
  env.setConfirm(false);
  action('__', 'facet-discard').dispatchEvent(domEvent('click'));
  await new Promise(resolve => setTimeout(resolve, 10));
  assert.strictEqual(env.confirms.length, 1);
  assert.ok(env.confirms[0].message.includes(render('journal.window.health.integrity.facets.leftover.confirm.body', [['facet', '__']])));
  assert.strictEqual(env.posts.length, 0, 'saying no moves nothing');

  // A check from before activities were counted still says what it knows.
  env.context.r = { ...env.context.r, findings: [facet('__')] };
  vm.runInContext('renderIntegrityCard(r, null);', env.context);
  assert.strictEqual(row('__').querySelector('.integrity-facet-holds').textContent, counted('files', 9));
});

// A leftover folder on the page, with a journal behind it that lists what the
// folder holds and takes one move. `reply` is what the move is answered with,
// `after` the receipt that later reads of the state find.
function leftoverEnvironment({ facets, activities, unread = 0, count = activities.length, folder = '__', like = {} } = {}) {
  const env = createIntegrityEnvironment();
  const receipt = (left, at) => ({ state: 'maintenance', checked_at_ms: at, days_checked: 1, days_total: 1, days_unreadable: 0, incomplete: false, older_missing_originals: [],
    findings: [{ tier: 2, kind: 'undeclared_facet', facet: folder, path: `facets/${folder}`, file_count: 9, activity_count: left, ...like }] });
  const journal = { receipt, sent: [], reads: 0, unfiled: null, reply: null, after: receipt(count, 1000) };
  env.context.fetch = async (url, init = {}) => {
    if (init.method === 'POST') {
      journal.sent.push({ url, body: JSON.parse(init.body) });
      return journal.reply();
    }
    if (url.startsWith('/app/health/api/integrity/facets/unfiled')) {
      journal.reads += 1;
      if (journal.unfiled) return journal.unfiled();
      return { ok: true, status: 200, json: async () => ({ activities, days_unreadable: unread, facets }) };
    }
    return { ok: true, status: 200, json: async () => ({ integrity: journal.after }) };
  };
  env.context.state.integrity = receipt(count, 1000);
  vm.runInContext('drawIntegrity();', env.context);
  const { render, cardinalQuantity } = env.context.window.JournalI18n;
  const wait = () => new Promise(resolve => setTimeout(resolve, 20));
  const row = () => env.findings.querySelectorAll('.integrity-facet-row').find(item => item.dataset.facet === folder);
  const click = async (selector) => {
    row().querySelector(selector).dispatchEvent(domEvent('click'));
    await wait();
  };
  return {
    ...env, journal, row, wait,
    text: (key, ...args) => render(`journal.window.health.integrity.facets.leftover.move.${key}`, args),
    counted: (key, n, ...args) => render(`journal.window.health.integrity.facets.leftover.move.${key}`, [['count', String(n)], ['quantity', cardinalQuantity(n)], ...args]),
    open: () => click('[data-leftover-open]'),
    submit: () => click('[data-integrity-action="leftover-move"]'),
    boxes: () => row().querySelectorAll('input'),
    // By place in the list; the first of several is the one for all of them.
    tick(at, on = true) {
      const box = row().querySelectorAll('input')[at];
      box.checked = on;
      box.dispatchEvent(domEvent('change'));
    },
    choose(name) {
      const select = row().querySelector('select');
      select.value = name;
      select.dispatchEvent(domEvent('change'));
    },
    said: () => row().querySelector('[data-leftover-result]')?.querySelectorAll('p').map(line => line.textContent),
    error: () => row().querySelector('[data-leftover-result]')?.querySelector('details')?.querySelector('ul').textContent,
  };
}
const WORK = { name: 'work', title: 'Work & play', id: 'id-work' };
const HOME = { name: 'home', title: 'Home', id: 'id-home' };
const LEFT_ACTIVITIES = Array.from({ length: 7 }, (_, i) => ({ day: `2026112${i}`, id: `one_${i}`, title: i ? `activity ${i}` : '', hidden: i === 2 }));
const okReply = (body) => () => ({ ok: true, status: 200, json: async () => body });
const refusal = (status, code) => () => ({ ok: false, status, json: async () => ({ error: 'the server says', reason_code: code, detail: '' }) });

test('a leftover folder lists its activities and asks before it moves them to the facet chosen', async () => {
  const env = leftoverEnvironment({ facets: [HOME, WORK], activities: LEFT_ACTIVITIES, unread: 1 });
  assert.strictEqual(env.journal.reads, 0, 'nothing is read until it is asked for');
  await env.open();
  const [all, ...items] = env.row().querySelectorAll('li').map(item => item.textContent);
  assert.strictEqual(all, env.counted('all', 7));
  assert.strictEqual(items.length, LEFT_ACTIVITIES.length);
  assert.ok(items[1].includes('activity 1') && items[1].includes('day-20261121'));
  assert.ok(items[0].length > 'day-20261120'.length, 'one without a title still has a name');
  assert.ok(items[2].endsWith(env.text('hidden', ['day', 'day-20261122'])), 'a hidden one says so');
  assert.ok(env.row().textContent.includes(env.counted('unread', 1)));

  // Which ones go, and where, is the owner's to say.
  const ticked = () => env.boxes().map(box => Boolean(box.checked));
  assert.ok(!ticked().includes(true));
  await env.submit();
  assert.ok(env.row().textContent.includes(env.text('none.chosen')));
  env.tick(0);
  assert.ok(!ticked().includes(false));
  env.tick(1, false);
  assert.deepStrictEqual([ticked()[0], env.boxes()[0].indeterminate], [false, true]);
  env.tick(0, false);
  env.tick(2);
  env.tick(4);
  await env.submit();
  const select = env.row().querySelector('select');
  assert.strictEqual(select.getAttribute('aria-invalid'), 'true');
  assert.strictEqual(env.doc.activeElement, select);
  assert.strictEqual(env.confirms.length, 0);

  env.choose('work');
  // A newer check draws the row again, and the panel is as the owner left it.
  env.context.state.integrity = env.journal.receipt(7, 1500);
  vm.runInContext('drawIntegrity();', env.context);
  await env.wait();
  assert.notStrictEqual(env.row().querySelector('select'), select);
  assert.deepStrictEqual(ticked(), [false, false, true, false, true, false, false, false]);
  env.setConfirm(false);
  await env.submit();
  const [question] = env.confirms;
  assert.ok(question.message.includes(env.counted('confirm.title', 2, ['facet', WORK.title])));
  assert.ok(question.message.includes(env.text('confirm.body', ['facet', WORK.title])));
  assert.strictEqual(question.action, env.text('confirm.action', ['facet', WORK.title]));
  assert.strictEqual(question.cancelLabel, env.text('confirm.cancel'));
  assert.strictEqual(env.journal.sent.length, 0, 'saying no moves nothing');
  assert.strictEqual(env.row().querySelector('select').value, 'work', 'and keeps the choice');

  env.setConfirm(true);
  env.journal.reply = okReply({ status: 'ok', days: { 20261121: { status: 'filed', moved: 1, conflicts: 0 }, 20261123: { status: 'filed', moved: 1, conflicts: 0 } }, refresh_failed: false, integrity: env.journal.receipt(5, 2000) });
  await env.submit();
  await env.wait();
  assert.deepStrictEqual(env.journal.sent, [{ url: '/app/health/api/integrity/facets/move-activities',
    body: { source: '__', destination: 'work', destination_id: 'id-work', confirm_sharing: true,
      activities: [{ day: '20261121', id: 'one_1' }, { day: '20261123', id: 'one_3' }] } }]);
  assert.deepStrictEqual(env.said(), [env.counted('done', 2, ['facet', WORK.title])]);
  assert.strictEqual(env.journal.reads, 2, 'the folder is read again for the others');
  assert.ok(!ticked().includes(true) && env.row().querySelector('select').value === '');
  assert.ok(env.row().querySelector('[data-integrity-action="facet-discard"]'), 'the folder is still there');
  // A newer check draws the row again, and it still says what was done.
  env.context.state.integrity = env.journal.receipt(0, 3000);
  vm.runInContext('drawIntegrity();', env.context);
  assert.strictEqual(env.said().length, 1);
  assert.strictEqual(env.row().querySelector('[data-leftover-open]'), null, 'none are left to move');
});

test('only a leftover folder that holds activities offers to move them, and one facet needs no choosing', async () => {
  const empty = leftoverEnvironment({ facets: [WORK], activities: [] });
  assert.strictEqual(empty.row().querySelector('[data-leftover-open]'), null);
  const owned = leftoverEnvironment({ facets: [WORK], activities: LEFT_ACTIVITIES, folder: '__work__' });
  assert.strictEqual(owned.row().querySelector('[data-leftover-open]'), null);

  const uncounted = leftoverEnvironment({ facets: [WORK], activities: LEFT_ACTIVITIES, count: null });
  assert.ok(uncounted.row().querySelector('[data-leftover-open]'), 'a check that could not count them says nothing of none');

  const one = leftoverEnvironment({ facets: [WORK], activities: LEFT_ACTIVITIES.slice(1, 2), folder: '__RUNTIME_FACETS__' });
  assert.strictEqual(one.boxes().length, 0);
  await one.open();
  assert.strictEqual(one.boxes().length, 1);
  one.journal.reply = refusal(409, 'invalid_destination');
  await one.submit();
  assert.deepStrictEqual(one.journal.sent[0].body, { source: '__RUNTIME_FACETS__', destination: 'work', destination_id: 'id-work', confirm_sharing: true,
    activities: [{ day: '20261121', id: 'one_1' }] });

  const none = leftoverEnvironment({ facets: [], activities: LEFT_ACTIVITIES });
  await none.open();
  assert.strictEqual(none.row().querySelector('select'), null);
  assert.ok(none.row().textContent.includes(none.text('facet.none')));
  assert.ok(none.row().querySelectorAll('a').some(link => link.href === '/app/settings/#facets'));

  const unread = leftoverEnvironment({ facets: [WORK], activities: LEFT_ACTIVITIES });
  unread.journal.unfiled = refusal(500, 'unavailable');
  await unread.open();
  assert.ok(unread.row().textContent.includes(unread.text('load.failed')));
  assert.ok(unread.row().querySelector('details').textContent.includes('unavailable'), 'the actual error can be opened');
  assert.strictEqual(unread.row().querySelector('select'), null);
});

test('a folder named like a facet moves its activities there, and says why it cannot when that facet is muted', async () => {
  const said = (env, key) => env.context.window.JournalI18n.render(`journal.window.health.integrity.facets.${key}`, [['facet', WORK.title]]);
  const like = { like_facet: WORK.title, like_facet_muted: false };
  const env = leftoverEnvironment({ facets: [WORK], activities: LEFT_ACTIVITIES.slice(0, 2), folder: 'Work, play', like });
  const holds = () => env.row().querySelector('.integrity-facet-holds').textContent;
  assert.ok(holds().startsWith(said(env, 'like')));
  const toggle = env.row().querySelector('[data-leftover-open]');
  assert.strictEqual(toggle.textContent, env.text('like', ['facet', WORK.title]));
  assert.ok(!/\s/.test(toggle.getAttribute('aria-controls')), 'an id takes no spaces');
  assert.ok(env.row().querySelector('[data-integrity-action="facet-add"]'), 'the owner may still have meant a facet of its own');
  await env.open();
  assert.strictEqual(env.row().querySelector('select').value, 'work', 'where they go is known');
  env.tick(0);
  env.journal.reply = okReply({ status: 'ok', days: { 20261120: { status: 'filed', moved: 2, conflicts: 0 } }, refresh_failed: false, integrity: env.journal.receipt(0, 2000) });
  await env.submit();
  await env.wait();
  assert.strictEqual(env.journal.sent[0].body.source, 'Work, play');
  assert.strictEqual(env.journal.sent[0].body.destination, 'work');
  assert.deepStrictEqual(env.said(), [env.counted('done', 2, ['facet', WORK.title])], 'the emptied folder still says what was moved');
  assert.strictEqual(env.row().querySelector('[data-leftover-open]'), null);

  const [none, unknown] = [0, null].map(count => leftoverEnvironment({ facets: [WORK], activities: [], count, folder: 'Work, play', like }));
  assert.strictEqual(none.row().querySelector('[data-leftover-open]'), null, 'nothing to move');
  assert.ok(unknown.row().querySelector('[data-leftover-open]'), 'a day it could not count may still hold some');

  const muted = leftoverEnvironment({ facets: [], activities: LEFT_ACTIVITIES, folder: 'Work, play', like: { ...like, like_facet_muted: true } });
  assert.strictEqual(muted.row().querySelector('[data-leftover-open]'), null);
  assert.ok(muted.row().querySelector('.integrity-facet-holds').textContent.startsWith(said(muted, 'like.muted')));
});

test('a move of leftover activities says what became of every part of it', async () => {
  const facet = ['facet', WORK.title];
  const filed = (moved, conflicts) => ({ status: 'filed', moved, conflicts });
  const answer = (days, extra = {}) => (env) => okReply({ status: 'partial', days, refresh_failed: false, integrity: env.journal.receipt(2, 2000), ...extra });
  const unrefreshed = { refresh_failed: true, integrity: null };
  const holds = (env) => env.row().querySelector('.integrity-facet-holds').textContent;
  const activities = (env, n) => env.context.window.JournalI18n.render('journal.window.health.integrity.facets.activities',
    [['count', String(n)], ['quantity', env.context.window.JournalI18n.cardinalQuantity(n)]]);
  const CASES = {
    'some stayed': [answer({ 20261120: filed(3, 2), 20261121: filed(2, 0) }),
      env => [env.counted('done', 5, facet), env.counted('conflicts', 2, facet)], ''],
    'the folder still lists them': [answer({ 20261120: { status: 'cleanup_pending', filed: 2, conflicts: 0, detail: 'no space left' } }),
      env => [env.text('unfinished', facet)], 'work', 'no space left'],
    'all of it at once': [answer({ 20261120: { status: 'failed', detail: 'a damaged line' }, 20261121: filed(1, 1), 20261122: { status: 'cleanup_pending', filed: 1, conflicts: 1, detail: 'no space left' } }),
      env => [env.counted('done', 1, facet), env.text('unfinished', facet), env.counted('conflicts', 2, facet)], 'work', 'a damaged line'],
    'nothing was there': [answer({ 20261120: filed(0, 0) }, { status: 'ok' }), env => [env.text('gone')], ''],
    'the facet changed': [() => refusal(409, 'invalid_destination'), env => [env.text('changed', facet)], ''],
    'the folder changed': [() => refusal(409, 'invalid_source'), env => [env.text('gone')], ''],
    'the journal cannot say': [() => refusal(500, 'unavailable'), env => [env.text('unfinished', facet)], 'work', 'unavailable'],
    'the folder was not checked again': [answer({ 20261120: filed(5, 2) }, unrefreshed),
      env => [env.counted('done', 5, facet), env.counted('conflicts', 2, facet)], '', undefined, true],
  };
  for (const [name, [reply, lines, kept, error, uncounted]] of Object.entries(CASES)) {
    const env = leftoverEnvironment({ facets: [HOME, WORK], activities: LEFT_ACTIVITIES });
    await env.open();
    env.tick(0);
    env.choose('work');
    env.journal.reply = reply(env);
    await env.submit();
    await env.wait();
    assert.strictEqual(env.journal.sent.length, 1, name);
    assert.deepStrictEqual(env.said(), lines(env), name);
    assert.deepStrictEqual([env.row().querySelector('select').value, Boolean(env.boxes()[1].checked)], [kept, Boolean(kept)],
      `${name}: the choice is kept only where the same move finishes it`);
    assert.strictEqual(env.journal.reads > 1, true, `${name}: the folder is read again before another move`);
    if (error) assert.ok(env.error().includes(error), name);
    assert.strictEqual(holds(env).includes(activities(env, 7)) || holds(env).includes(activities(env, 2)), !uncounted, name);
  }
});

test('a move of leftover activities whose answer is lost is told by what the folder still holds', async () => {
  const rest = LEFT_ACTIVITIES.slice(1);
  // What the folder still lists, whether that says it moved, and how many days can't be read before and after.
  for (const [stays, seen, before = 0, after = before] of [[[], true], [rest, true], [LEFT_ACTIVITIES.slice(0, 1), false], [rest, true, 1], [rest, false, 1, 2]]) {
    const env = leftoverEnvironment({ facets: [WORK], activities: LEFT_ACTIVITIES, unread: before });
    await env.open();
    env.tick(1);
    env.journal.reply = () => {
      env.journal.unfiled = okReply({ activities: stays, days_unreadable: after, facets: [WORK] });
      throw new Error('cut');
    };
    await env.submit();
    await env.wait();
    assert.strictEqual(env.journal.sent.length, 1);
    const facet = ['facet', WORK.title];
    assert.deepStrictEqual(env.said(), [seen ? env.counted('done', 1, facet) : env.text('unfinished', facet)], `${stays.length} left, ${before} then ${after} unread`);
    if (seen) continue;
    // The journal knows its own copies, so the same move again asks one question.
    // What the folder doesn't list any more can't be asked about or sent.
    const listed = stays.includes(LEFT_ACTIVITIES[0]);
    env.confirms.length = 0;
    env.journal.reply = okReply({ status: 'ok', days: { 20261120: { status: 'filed', moved: 1, conflicts: 0 } }, refresh_failed: false, integrity: env.journal.receipt(6, 2000) });
    await env.submit();
    assert.deepStrictEqual([env.confirms.length, env.journal.sent.length], listed ? [1, 2] : [0, 1]);
    if (listed) assert.deepStrictEqual(env.said(), [env.counted('done', 1, facet)]);
  }
});

test('media backlog error renders honest message instead of silent 0', async () => {
  const doc = new Document();
  const brain = doc.createElement('section');
  brain.id = 'brain';
  doc.body.appendChild(brain);
  const context = vm.createContext({
    document: doc,
    state: {},
    updateStatusSummary() {},
    window: {
      apiJson: async () => { throw new Error('network down'); },
    },
    fetch: async () => { throw new Error('network down'); },
    Number,
    String,
  });
  loadHealthCatalog(context);
  vm.runInContext(sourceBlock(loadHealthSource(), 'function renderMediaBacklog(', 'function renderWorkProgress('), context);
  await vm.runInContext('loadMediaBacklog()', context);
  const line = doc.getElementById('mediaBacklogLine');
  assert.ok(line, 'error line is rendered');
  assert.strictEqual(line.dataset.state, 'error');
  assert.strictEqual(line.textContent, context.window.JournalI18n.render('journal.window.health.backlog.media.error'));
});

test('processing holds hide try again for unretryable corrupt_input and no_audio_stream reasons', () => {
  const source = loadHealthSource();
  const doc = new Document();
  const section = doc.createElement('section'); section.id = 'processingHolds';
  const notice = doc.createElement('p'); notice.setAttribute('data-held-work-notice', '');
  const support = doc.createElement('p'); support.setAttribute('data-held-work-support', '');
  section.append(notice, support);
  addHeldLists(doc, section);
  doc.body.appendChild(section);

  const context = vm.createContext({
    document: doc,
    window: { location: { hash: '' } },
    state: {
      work: {
        inventory: {
          as_of_ms: Date.now(),
          holds: [
            { retry_unit: 'u1', day: '20261120', stream: 'default', segment: '100000_60', reason: 'corrupt_input', count: 1 },
            { retry_unit: 'u2', day: null, stream: 'default', segment: '103000_60', reason: 'no_audio_stream', count: 1 },
            { retry_unit: 'u3', day: '20261120', stream: 'default', segment: '110000_60', reason: 'analysis_failed', count: 1 },
          ],
        },
        retry_records: [],
      },
      legacyHolds: [],
      heldWorkSnapshot: null,
      heldWorkCurrent: true,
    },
    talentName: () => '',
    scheduleName: (s) => s,
    loadHealthState: async () => {},
    requestAnimationFrame: (fn) => fn(),
    fetch: async () => ({ ok: true, json: async () => ({}) }),
    Date,
    JSON,
    Array,
    Set,
    Map,
    Number,
    String,
    Math,
    encodeURIComponent,
  });
  loadHealthCatalog(context);
  vm.runInContext(sourceBlock(source, 'function integritySegmentHref(', 'function setIntegrityStatus(')
    + sourceBlock(source, 'function queuedWorkHolds(', 'function selectIntegrityGlance('), context);
  vm.runInContext('renderHeldWork();', context);

  const rowEls = section.querySelectorAll('.held-work-row');
  assert.strictEqual(rowEls.length, 3);
  const corruptRow = rowEls.find(r => r.dataset.key === 'unit:u1');
  const noAudioRow = rowEls.find(r => r.dataset.key === 'unit:u2');
  const retryableRow = rowEls.find(r => r.dataset.key === 'unit:u3');
  assert.strictEqual(corruptRow.querySelector('button').hidden, true, 'try again hidden for corrupt_input');
  assert.strictEqual(corruptRow.querySelector('[data-hold-guidance]').hidden, false);
  assert.ok(corruptRow.querySelector('[data-hold-guidance] a[href="/app/memories/20261120?stream=default#100000_60"]'), 'links to the item itself');
  assert.strictEqual(noAudioRow.querySelector('button').hidden, true, 'try again hidden for no_audio_stream');
  assert.strictEqual(noAudioRow.querySelector('[data-hold-guidance]').hidden, true, 'no dead link when day absent');
  assert.strictEqual(noAudioRow.querySelector('[data-hold-guidance] a'), null);
  assert.ok(!/undefined|null|^:/.test(noAudioRow.querySelector('p').textContent), noAudioRow.querySelector('p').textContent);
  assert.strictEqual(retryableRow.querySelector('button').hidden, false, 'try again visible for retryable hold');
  assert.strictEqual(retryableRow.querySelector('[data-hold-guidance]').hidden, true);
});

test('backlog search note surfaces retained_prune_guarded and edges_failed with link to #integrity', () => {
  const { doc, context } = createEnvironment();
  const note = doc.createElement('p');
  note.setAttribute('class', 'backlog-search-note');
  note.hidden = true;
  doc.getElementById('backlogVerdict').appendChild(note);

  context.payload = { verdict: 'caught up' };
  context.searchIndex = {
    state: 'ok',
    text: '',
    index: { retained_prune_guarded: true, gone_days: 5, indexed_days: 12, edges_failed: true },
  };
  vm.runInContext('renderBacklogState(payload, searchIndex);', context);
  assert.strictEqual(note.hidden, false);
  assert.ok(note.querySelector('a[href="#integrity"]'));
});

test('the card is plain only when everything is caught up', () => {
  const { doc, context } = createEnvironment();
  const plain = (payload = {}, index = {}, search = {}) => {
    context.payload = { verdict: 'caught up', degraded: false, freshness: { state: 'fresh' }, pending_days: 0, ...payload };
    context.searchIndex = { state: 'ok', text: '', index, ...search };
    vm.runInContext('renderBacklogState(payload, searchIndex);', context);
    return doc.getElementById('backlogVerdict').classList.contains('is-caught-up');
  };
  assert.strictEqual(plain(), true);
  assert.strictEqual(plain({ freshness: { state: 'stale' } }), false);
  assert.strictEqual(plain({ degraded: true }), false);
  assert.strictEqual(plain({ pending_days: 1 }), false);
  assert.strictEqual(plain({ not_yet: 'tonight' }), false);
  assert.strictEqual(plain({}, { edges_failed: true }), false);
  assert.strictEqual(plain({}, { retained_prune_guarded: true }), false);
  assert.strictEqual(plain({}, {}, { state: 'checking' }), false, 'no answer yet');
  assert.strictEqual(plain({}, { refreshing_age_seconds: 86400 }), true, 'a good answer being checked again');
});

test('importer card renders open-import link instead of dead retry-import POST', () => {
  const source = loadHealthSource();
  assert.ok(!source.includes('/app/health/api/retry-import'), 'dead retry-import endpoint is no longer called by health.js');
  assert.ok(source.includes('data-action", "open-import"') || source.includes("setAttribute('data-action', 'open-import')"), 'failed import card renders open-import link');
});


// The set-aside list with the real holds code, plus the verdict and the
// allow-older-work confirm it leads to.
function createSetAsideEnvironment(work = {}, history = undefined) {
  const source = loadHealthSource();
  const doc = new Document();
  const section = doc.createElement('section'); section.id = 'processingHolds';
  const summary = doc.createElement('p'); summary.setAttribute('data-held-work-summary', ''); summary.hidden = true;
  const notice = doc.createElement('p'); notice.setAttribute('data-held-work-notice', '');
  const support = doc.createElement('p'); support.setAttribute('data-held-work-support', '');
  const retryAll = doc.createElement('div'); retryAll.setAttribute('data-held-retry-all', ''); retryAll.hidden = true;
  const retryConfirm = doc.createElement('div'); retryConfirm.setAttribute('data-held-retry-all-confirm', ''); retryConfirm.hidden = true;
  const retryBody = doc.createElement('p'); retryBody.setAttribute('data-held-retry-all-body', '');
  const retryOpen = doc.createElement('button'); retryOpen.setAttribute('data-held-retry-all-open', '');
  const retryGo = doc.createElement('button'); retryGo.setAttribute('data-held-retry-all-confirm-button', '');
  const retryCancel = doc.createElement('button'); retryCancel.setAttribute('data-held-retry-all-cancel', '');
  retryConfirm.append(retryBody, retryGo, retryCancel);
  retryAll.append(retryOpen, retryConfirm);
  const retryResult = doc.createElement('p'); retryResult.setAttribute('data-held-retry-all-result', ''); retryResult.hidden = true;
  section.append(summary, notice, retryAll, retryResult, support);
  addHeldLists(doc, section);
  const list = section.querySelector('[data-held-list="work"]');
  const progress = doc.createElement('section'); progress.id = 'workProgress';
  for (const key of ['allow', 'allow-confirm', 'allow-confirm-btn', 'allow-cancel-btn']) {
    const child = doc.createElement(key === 'allow-confirm' ? 'div' : 'button');
    child.setAttribute('data-work-' + key, '');
    if (key === 'allow-confirm') child.hidden = true;
    progress.appendChild(child);
  }
  const verdictLine = doc.createElement('p');
  doc.body.append(verdictLine, progress, section);
  const fetches = [];
  const reloads = [];
  let respond = null;
  const context = vm.createContext({
    document: doc,
    window: { location: { hash: '' }, history },
    state: { work: { inventory: { as_of_ms: Date.now(), holds: [] }, retry_records: [], ...work },
      legacyHolds: [], heldWorkSnapshot: null, heldWorkCurrent: true },
    talentName: (name) => name,
    scheduleName: (s) => s,
    loadHealthState: async () => { reloads.push(fetches.length); },
    requestAnimationFrame: (fn) => fn(),
    fetch: async (route, options) => {
      fetches.push({ route, body: options && JSON.parse(options.body) });
      if (respond) return respond(route, options && JSON.parse(options.body), fetches.length);
      return { ok: true, json: async () => ({}) };
    },
    Date, JSON, Array, Set, Map, Number, String, Math, encodeURIComponent, verdictLine,
  });
  loadHealthCatalog(context);
  vm.runInContext(dateFormatSource, context);
  vm.runInContext([
    sourceBlock(source, 'function renderBacklogVerdict(', 'function renderBacklogState('),
    sourceBlock(source, 'function openAllowConfirm(', 'function renderWorkBackfill('),
    sourceBlock(source, 'function integritySegmentHref(', 'function setIntegrityStatus('),
    sourceBlock(source, 'function queuedWorkHolds(', 'function selectIntegrityGlance('),
  ].join('\n'), context);
  const render = () => vm.runInContext('renderHeldWork();', context);
  const text = (id) => context.window.JournalI18n.render(id);
  const click = (element) => element.dispatchEvent({ type: 'click', preventDefault() { this.defaultPrevented = true; } });
  const retry = { block: retryAll, confirm: retryConfirm, body: retryBody, open: retryOpen, go: retryGo, cancel: retryCancel, result: retryResult };
  const setRespond = (fn) => { respond = fn; };
  return { doc, context, section, list, progress, verdictLine, fetches, reloads, setRespond, retry, render, text, click };
}

test('verdict link leads to the waiting work, chosen when clicked, and never scrolls back', async () => {
  const env = createSetAsideEnvironment();
  env.context.data = { verdict: '2 days are still catching up.', oldest_pending_day: '20261129', pending_days: 2 };
  vm.runInContext('renderBacklogVerdict(verdictLine, data, 0)', env.context);
  const link = env.verdictLine.querySelector('a');
  assert.strictEqual(link.getAttribute('href'), '#processingHolds');
  assert.ok(env.verdictLine.textContent.endsWith("see what's waiting →"), env.verdictLine.textContent);
  assert.ok(!env.verdictLine.textContent.includes('oldest'), 'the link no longer names a day it does not open');

  // Nothing held yet: the click goes to the work in progress.
  env.render();
  assert.strictEqual(env.section.hidden, true);
  env.click(link);
  assert.strictEqual(env.progress.scrolledIntoView, true);
  assert.notStrictEqual(env.list.open, true);

  // Held work arrives after the verdict rendered: the same link now opens it.
  env.context.state.work.inventory.holds = [{ day: '20261129', reason: 'thinking_unavailable', count: 2 }];
  env.render();
  assert.strictEqual(env.section.hidden, false);
  env.click(link);
  assert.strictEqual(env.list.open, true);
  assert.strictEqual(env.section.scrolledIntoView, true);

  // The owner closes the list; a later status render leaves it closed and still.
  env.list.open = false;
  env.section.scrolledIntoView = false;
  env.context.window.location.hash = '#processingHolds';
  env.render();
  assert.strictEqual(env.list.open, false);
  assert.strictEqual(env.section.scrolledIntoView, false);

  // One pending day is a link to that day, and held work still comes first.
  env.context.data = { verdict: '1 day is still catching up.', oldest_pending_day: '20261129', pending_days: 1 };
  vm.runInContext('renderBacklogVerdict(verdictLine, data, 0)', env.context);
  const single = env.verdictLine.querySelector('a');
  assert.strictEqual(single.getAttribute('href'), '/app/thinking/#runs/20261129');
  env.click(single);
  assert.strictEqual(env.list.open, true);
});

test('a stuck day names its failing step and links to that run', async () => {
  const env = createSetAsideEnvironment();
  env.context.state.legacyHolds = [{ day: '20261201', reason: 'a processing step keeps failing. try again', talent: 'entities:detection' }];
  env.render();
  const row = env.doc.querySelector('.held-work-row');
  assert.ok(!row.querySelector('p').textContent.includes('20261201'), 'raw YYYYMMDD stays out of owner-facing hold line');
  assert.ok(row.querySelector('p').textContent.includes('entities:detection'));
  assert.ok(row.querySelector('pre').textContent.includes('20261201'), 'raw day stays in technical details');
  const link = row.querySelector('[data-hold-guidance] a');
  assert.strictEqual(link.getAttribute('href'), '/app/thinking/#runs/20261201/entities%3Adetection');
  assert.strictEqual(link.textContent, env.text('journal.window.health.work.hold.see.what.went.wrong'));
  assert.strictEqual(row.querySelector('[data-hold-guidance]').hidden, false);
  env.context.state.legacyHolds = [{ day: '20261201', reason: 'a processing step keeps failing. try again' }];
  env.render();
  assert.strictEqual(row.querySelector('[data-hold-guidance] a'), null);
  assert.strictEqual(row.querySelector('[data-hold-guidance]').hidden, true);
});

test('a day held for permission offers its own run and the one allow, which only opens the confirm', async () => {
  const env = createSetAsideEnvironment({ confirmation_available: true, history_confirmed: false });
  env.context.state.work.inventory.holds = [{ day: '20261104', reason: 'spending_confirmation', count: 3 }];
  env.render();
  const row = env.doc.querySelector('.held-work-row');
  const button = row.querySelector('button');
  assert.strictEqual(button.hidden, false);
  assert.strictEqual(button.textContent, env.text('journal.window.health.backlog.action.process.now'));
  const allow = row.querySelector('[data-hold-guidance] a');
  assert.strictEqual(allow.getAttribute('href'), '#workProgress');
  assert.strictEqual(allow.textContent, env.text('journal.window.health.work.hold.allow.older.work'));
  env.click(allow);
  assert.strictEqual(env.progress.querySelector('[data-work-allow-confirm]').hidden, false);
  assert.strictEqual(env.progress.scrolledIntoView, true);
  assert.deepStrictEqual(env.fetches, [], 'opening the confirm saves nothing');
  await button.onclick();
  assert.deepStrictEqual(env.fetches[0], { route: '/app/health/api/reprocess', body: { day: '20261104', flavor: 'process-now' } });

  // Once older work is allowed, the same row is back to its ordinary action.
  env.context.state.work.history_confirmed = true;
  env.render();
  assert.strictEqual(button.textContent, env.text('journal.window.health.visible.text.try.again'));
  assert.strictEqual(row.querySelector('[data-hold-guidance] a'), null);
});

test('without the confirm markup the allow link never saves on its own', async () => {
  const env = createSetAsideEnvironment({ confirmation_available: true, history_confirmed: false });
  for (const key of ['allow-confirm', 'allow-confirm-btn', 'allow-cancel-btn']) {
    env.progress.removeChild(env.progress.querySelector('[data-work-' + key + ']'));
  }
  env.context.state.work.inventory.holds = [{ day: '20261104', reason: 'spending_confirmation', count: 1 }];
  env.render();
  env.click(env.doc.querySelector('.held-work-row [data-hold-guidance] a'));
  assert.deepStrictEqual(env.fetches, []);
  assert.strictEqual(env.doc.activeElement, env.progress.querySelector('[data-work-allow]'));
});

test('what can be tried again comes first, and files no retry can help are one closed line', async () => {
  const env = createSetAsideEnvironment();
  env.context.state.work.inventory.holds = [
    { day: '20261118', reason: 'segment_prerequisites', count: 1 },
    { day: '20261119', reason: 'corrupt_input', count: 1200 },
    { retry_unit: 'u1', day: '20261120', reason: 'corrupt_input', count: 1 },
    { retry_unit: 'u2', day: '20261120', reason: 'no_audio_stream', count: 1 },
    { retry_unit: 'u3', day: '20261122', reason: 'analysis_failed', count: 1 },
  ];
  env.context.state.work.backfill = { consolidation_error: 'unreadable entry', consolidation_error_kind: 'failed' };
  env.context.state.legacyHolds = [{ day: '20261123', reason: 'a processing step keeps failing. try again' }];
  env.context.state.heldWorkSnapshot = { held: [{ partition: 'daily', reasons: ['root_live'] }], queues: { daily: 1 }, observedAt: Date.now() };
  env.render();
  const work = heldPart(env, 'work');
  const files = heldPart(env, 'files');
  assert.deepStrictEqual(work.keys(), ['partition:daily', 'unit:u3', 'day:20261123', 'work:20261118:::segment_prerequisites', 'backfill:consolidation']);
  assert.deepStrictEqual(files.keys(), ['work:20261119:::corrupt_input', 'unit:u1', 'unit:u2']);
  assert.notStrictEqual(files.list.open, true);
  const { render, cardinalQuantity } = env.context.window.JournalI18n;
  assert.strictEqual(files.line, render('journal.window.health.work.hold.files.aside', [
    ['count', '1,202'], ['quantity', cardinalQuantity(1202)], ['days', '2'], ['days_quantity', cardinalQuantity(2)]]));
  assert.strictEqual(work.line, render('journal.window.health.disclosure.label.review.items.on.hold'));

  // Work that fails later joins at its place, and the row in use stays put.
  const button = work.list.querySelectorAll('.held-work-row')[1].querySelector('button');
  button.focus();
  env.context.state.work.inventory.holds.push({ retry_unit: 'u4', day: '20261101', reason: 'analysis_failed', count: 1 });
  env.render();
  assert.deepStrictEqual(work.keys().slice(0, 3), ['partition:daily', 'unit:u4', 'unit:u3']);
  assert.strictEqual(env.doc.activeElement, button);

  // With nothing set aside, what the queue holds goes by its own name.
  env.context.state.work = { inventory: { as_of_ms: Date.now(), holds: [] } };
  env.context.state.legacyHolds = [];
  env.render();
  assert.strictEqual(files.list.hidden, true);
  assert.strictEqual(heldPart(env, 'work').line, render('journal.window.health.label.view.queued.work'));
});

test('turning a page brings the top of that part into view and keeps focus on a button that works', async () => {
  const env = createSetAsideEnvironment();
  env.context.state.work.inventory.holds = [
    { retry_unit: 'u1', day: '20261122', reason: 'analysis_failed', count: 1 },
    ...Array.from({ length: 65 }, (_, i) => ({ day: String(20260101 + i), reason: 'corrupt_input', count: 1 })),
  ];
  env.render();
  const work = heldPart(env, 'work');
  const files = heldPart(env, 'files');
  assert.strictEqual(work.pager.hidden, true, 'one page needs no buttons');
  assert.strictEqual(files.pager.hidden, false);
  assert.deepStrictEqual([files.previous.disabled, files.next.disabled], [true, false]);
  const turn = (button) => { files.list.scrolledIntoView = false; button.focus(); button.onclick(); };
  turn(files.next);
  assert.strictEqual(files.keys()[0], 'work:20260131:::corrupt_input');
  assert.strictEqual(files.list.scrolledIntoView, true);
  assert.deepStrictEqual([files.previous.disabled, files.next.disabled], [false, false]);
  assert.strictEqual(env.doc.activeElement, files.next);
  turn(files.next);
  assert.strictEqual(files.keys().length, 5);
  assert.strictEqual(files.next.disabled, true);
  assert.strictEqual(env.doc.activeElement, files.previous, 'the last page has no next');
  turn(files.previous);
  turn(files.previous);
  assert.strictEqual(env.doc.activeElement, files.next, 'the first page has no previous');
  assert.deepStrictEqual(work.keys(), ['unit:u1'], 'the other part never moved');
});

test('steps that failed on one day share a row, and one press retries each of them', async () => {
  const env = createSetAsideEnvironment();
  env.context.state.work.inventory.holds = [
    { retry_unit: 'u3', day: '20261122', reason: 'talent_stage_failed' },
    { retry_unit: 'u1', day: '20261120', reason: 'talent_stage_failed' },
    { retry_unit: 'u2', day: '20261120', reason: 'analysis_failed' },
  ];
  env.context.state.work.retry_records = [
    { id: 'u1', unit: { talent: 'flow' }, reason: 'talent_stage_failed' },
    { id: 'u2', unit: { talent: 'documents' }, reason: 'analysis_failed' },
  ];
  env.render();
  const rows = env.doc.querySelectorAll('.held-work-row');
  assert.deepStrictEqual(rows.map(row => row.dataset.key), ['units:20261120', 'unit:u3']);
  const line = rows[0].querySelector('p').textContent;
  assert.ok(line.includes('2') && line.includes('flow') && line.includes('documents'), line);
  env.setRespond(async (route, body) => (body.unit === 'u1' ? { ok: true, json: async () => TOOK.retry } : heldReply('still held')));
  await rows[0].querySelector('button').onclick();
  assert.deepStrictEqual(env.fetches.map(call => call.body.unit), ['u1', 'u2']);
  assert.deepStrictEqual(env.reloads, [2], 'one reload, after both');
  const feedback = rows[0].querySelector('[data-retry-feedback]').textContent;
  assert.ok(feedback.includes('1') && feedback.includes('2') && feedback.endsWith('still held'), feedback);
  // A request nobody answered may have been taken: it isn't called refused,
  // and the others wait for the owner.
  env.fetches.length = 0;
  env.setRespond(async (route, body) => {
    if (body.unit === 'u4') throw new Error('offline');
    return { ok: true, json: async () => TOOK.retry };
  });
  // The owner says no to the one on hold, which may have been saved.
  env.context.state.work.inventory.holds.push(...['u4', 'u5'].map(unit => ({ retry_unit: unit, day: '20261120', reason: 'analysis_failed' })));
  env.render();
  await env.doc.querySelectorAll('.held-work-row')[0].querySelector('button').onclick();
  assert.deepStrictEqual(env.fetches.map(call => call.body.unit), ['u4']);
  assert.ok(env.doc.querySelectorAll('.held-work-row')[0].querySelector('[data-retry-feedback]').textContent.endsWith(`${unconfirmedText(env.context)} ${notSentText(env.context)}`));
  assert.strictEqual(env.reloads.length, 2, 'the list still reloads');
});

test('an unreadable day opens at its first recording, and back returns to its row', async () => {
  const holds = Array.from({ length: 40 }, (_, i) => ({
    day: String(20260101 + i), reason: 'corrupt_input', count: 3, first: { stream: 'desk', segment: '101500_60' },
  }));
  const env = createSetAsideEnvironment();
  env.context.state.work.inventory.holds = holds;
  let saved = null;
  env.context.window.history = { state: { solRoute: { id: 'entry-1' } }, replaceState(next) { saved = next; } };
  env.render();
  heldPart(env, 'files').next.onclick();
  const row = env.doc.querySelectorAll('.held-work-row')[2];
  const link = row.querySelector('[data-hold-guidance] a');
  assert.strictEqual(link.getAttribute('href'), `/app/memories/${holds[32].day}?stream=desk#101500_60`);
  env.click(link);
  assert.strictEqual(saved.solRoute.id, 'entry-1', 'the entry keeps what the router put there');

  const back = createSetAsideEnvironment({}, { state: saved });
  back.context.state.work.inventory.holds = holds;
  back.render();
  assert.strictEqual(heldPart(back, 'files').list.open, true);
  const landed = back.doc.querySelectorAll('.held-work-row').find(item => item.dataset.key === row.dataset.key);
  assert.strictEqual(landed?.scrolledIntoView, true);
  const landedLink = landed.querySelector('[data-hold-guidance] a');
  back.render();
  assert.strictEqual(landed.querySelector('[data-hold-guidance] a'), landedLink, 'a refresh keeps the link, and focus on it');

  // A later visit copies the state but is another entry, so it opens as usual.
  const later = createSetAsideEnvironment({}, { state: { ...saved, solRoute: { id: 'entry-2' } } });
  later.context.state.work.inventory.holds = holds;
  later.render();
  assert.notStrictEqual(heldPart(later, 'files').list.open, true);
});

test('the note counts only set-aside work a retry can help', () => {
  const env = createHeldWorkEnvironment();
  const unreadable = { day: '20260101', reason: 'corrupt_input', count: 1500 };
  env.state.work = { inventory: { as_of_ms: env.clock.now, holds: [unreadable] } };
  env.receive({ held: [], queues: {} });
  assert.strictEqual(env.verdict().key, 'HEALTH_GLANCE_OK');
  // Waiting work clears itself, and older work waits on a choice shown elsewhere.
  const waiting = { day: '20260104', reason: 'segment_prerequisites', count: 1 };
  const unapproved = { day: '20260105', reason: 'spending_confirmation', count: 4000 };
  env.state.work.inventory.holds = [unreadable, waiting, unapproved];
  env.receive({ held: [], queues: {} });
  assert.strictEqual(env.verdict().key, 'HEALTH_GLANCE_OK');
  env.state.work.inventory.holds = [unreadable, waiting, unapproved,
    { retry_unit: 'u1', day: '20260102', reason: 'analysis_failed' },
    { retry_unit: 'u2', day: '20260103', reason: 'analysis_failed' }];
  env.receive({ held: [], queues: {} });
  assert.strictEqual(env.verdict().key, 'HEALTH_GLANCE_OK');
  assert.strictEqual(vm.runInContext('heldWorkVerdict()', env.context).vars.count, 2);
  const summary = env.doc.querySelector('[data-held-work-summary]').textContent;
  assert.ok(/\b2 can be tried again/.test(summary), `the list counts the same work as the headline: ${summary}`);

  // A day that keeps failing counts, and its row says why, whatever else is
  // set aside on the same day.
  const failing = 'processing failed three times';
  const sameDay = [
    ['segment_prerequisites', null, 1], ['spending_confirmation', null, 1], ['awaits_owner', null, 1],
    ['corrupt_input', null, 2], ['no_audio_stream', null, 2], ['corrupt_input', 'u-corrupt', 2],
  ];
  for (const [reason, retry_unit, rows] of sameDay) {
    env.state.legacyHolds = [{ day: '20260106', reason: failing }];
    env.state.work.inventory.holds = [{ day: '20260106', reason, retry_unit, count: 3 }];
    env.receive({ held: [], queues: {} });
    assert.strictEqual(env.verdict().key, 'HEALTH_GLANCE_WORK_RETRY', reason);
    assert.strictEqual(env.verdict().vars.count, 1, reason);
    const drawn = env.doc.querySelectorAll('.held-work-row');
    assert.strictEqual(drawn.length, rows, reason);
    assert.strictEqual(drawn.filter(row => row.querySelector('p').textContent.includes(failing)).length, 1, reason);
  }
});

async function runAsyncCases() {
  for (const runCase of asyncCases) await runCase();
  console.log('DOM CASES: ' + cases + ' passed');
}

// Health's own step and guide link for each status another crate's test recorded.
async function recordedSteps(file) {
  const steps = [];
  for (const { status } of JSON.parse(fs.readFileSync(file, 'utf8'))) {
    const env = createBackupEnvironment();
    await env.read(status);
    steps.push({
      step: [...env.wayOut.children].find((line) => line.tagName === 'P')?.textContent ?? '',
      guide: Boolean(env.wayOut.querySelector('.backup-way-out-article')),
    });
  }
  console.log(JSON.stringify(steps));
}

const recordedStatuses = process.env.BACKUP_RECORDED_STATUSES;
(recordedStatuses ? recordedSteps(recordedStatuses) : runAsyncCases()).catch((error) => {
  console.error(error.stack || error);
  process.exitCode = 1;
});

// "Try all": unit holds a retry can help, two of them at least.
function retryAllWork(units, extra = []) {
  return {
    thinking_available: true,
    inventory: { as_of_ms: Date.now(), holds: [
      ...units.map((unit, i) => ({ day: '2026112' + i, segment: 'seg' + i, reason: 'analysis_failed', retry_unit: unit })),
      ...extra,
    ] },
  };
}
const flush = () => new Promise(resolve => setImmediate(resolve));
const retryAllText = (env, id, count) => env.context.window.JournalI18n.render(id, [['count', String(count)], ['quantity', env.context.window.JournalI18n.cardinalQuantity(count)]]);

test('try all is offered only for two or more retryable units while thinking is available', () => {
  let env = createSetAsideEnvironment(retryAllWork([]));
  env.context.state.legacyHolds = [{ day: '20261101', reason: 'a processing step keeps failing. try again' },
    { day: '20261102', reason: 'a processing step keeps failing. try again' }];
  env.render();
  assert.strictEqual(env.retry.block.hidden, true, 'two day rows are not units');
  env = createSetAsideEnvironment(retryAllWork(['u1']));
  env.context.state.legacyHolds = [{ day: '20261101', reason: 'a processing step keeps failing. try again' }];
  env.render();
  assert.strictEqual(env.retry.block.hidden, true, 'one unit plus one day row');
  env = createSetAsideEnvironment({ ...retryAllWork(['u1', 'u2']), thinking_available: false });
  env.render();
  assert.strictEqual(env.retry.block.hidden, true, 'a saved retry would never run');
  env = createSetAsideEnvironment(retryAllWork(['u1', 'u2']));
  env.render();
  assert.strictEqual(env.retry.block.hidden, false);
});

test('try all counts only retryable units and asks before anything is sent', () => {
  const env = createSetAsideEnvironment(retryAllWork(['u1', 'u2'],
    [{ day: '20261119', segment: 'bad', reason: 'corrupt_input', retry_unit: 'u-corrupt' }]));
  env.context.state.legacyHolds = [{ day: '20261101', reason: 'a processing step keeps failing. try again' },
    { day: '20261102', reason: 'a processing step keeps failing. try again' }];
  env.render();
  assert.strictEqual(env.retry.open.textContent, retryAllText(env, 'journal.window.health.work.hold.retry.all.open', 2));
  env.retry.open.onclick();
  assert.strictEqual(env.retry.confirm.hidden, false);
  assert.strictEqual(env.retry.go.textContent, retryAllText(env, 'journal.window.health.work.hold.retry.all.confirm', 2));
  assert.strictEqual(env.retry.body.textContent, retryAllText(env, 'journal.window.health.work.hold.retry.all.body', 2));
  assert.strictEqual(env.fetches.length, 0);
  env.retry.cancel.onclick();
  assert.strictEqual(env.retry.confirm.hidden, true);
  assert.strictEqual(env.fetches.length, 0);
});

test('try all names the provider charge on the owner\'s own keys', () => {
  const env = createSetAsideEnvironment({ ...retryAllWork(['u1', 'u2']), confirmation_available: true });
  env.render();
  env.retry.open.onclick();
  assert.ok(env.retry.body.textContent.endsWith(env.text('journal.window.health.work.hold.retry.all.charge')));
});

test('try all sends one unit at a time, counts only saved, and reloads once', async () => {
  const env = createSetAsideEnvironment(retryAllWork(['u1', 'u2', 'u3', 'u4']));
  let release;
  const first = new Promise(resolve => { release = resolve; });
  env.setRespond(async (route, body, n) => {
    if (n === 1) { await first; return { ok: true, json: async () => TOOK.retry }; }
    if (n === 2) return { ok: true, json: async () => ({ status: 'changed', message: 'that work has changed' }) };
    if (n === 3) return heldReply('still held');
    return heldReply('held too');
  });
  env.render();
  env.retry.open.onclick();
  // Work that arrives while the confirm is open is not part of what was confirmed.
  env.context.state.work.inventory.holds.push({ day: '20261130', segment: 'late', reason: 'analysis_failed', retry_unit: 'u5' });
  env.retry.go.onclick();
  env.retry.go.onclick();
  await flush();
  assert.strictEqual(env.fetches.length, 1, 'no second POST before the first answers');
  assert.ok(env.retry.result.textContent.includes('1') && env.retry.result.hidden === false, 'progress shows while running');
  // A status render mid-loop leaves the confirm and its buttons alone.
  env.render();
  assert.strictEqual(env.retry.confirm.hidden, false);
  const busy = control => env.context.window.SolFocus.isBusy(control);
  assert.strictEqual(busy(env.retry.go), true);
  assert.strictEqual(busy(env.retry.cancel), true);
  release();
  for (let i = 0; i < 10; i += 1) await flush();
  assert.deepStrictEqual(env.fetches.map(f => f.body.unit), ['u1', 'u2', 'u3', 'u4'], 'the confirmed set, each once');
  assert.ok(env.fetches.every(f => f.route === '/app/health/api/retry-work'));
  assert.deepStrictEqual(env.reloads, [4], 'one reload, after the last POST');
  assert.strictEqual(env.retry.result.textContent, env.context.window.JournalI18n.render('journal.window.health.work.hold.retry.all.result',
    [['saved', '1'], ['total', '4'], ['saved_quantity', env.context.window.JournalI18n.cardinalQuantity(1)], ['total_quantity', env.context.window.JournalI18n.cardinalQuantity(4)]]));
  const row = (unit) => env.doc.querySelectorAll('.held-work-row').find(r => r.dataset.key === 'unit:' + unit);
  assert.strictEqual(row('u2').querySelector('[data-retry-feedback]').textContent, 'that work has changed');
  assert.strictEqual(row('u3').querySelector('[data-retry-feedback]').textContent, 'still held');
  assert.strictEqual(env.retry.confirm.hidden, true);
});

test('the try-all receipt stays after the list shrinks', async () => {
  const env = createSetAsideEnvironment(retryAllWork(['u1', 'u2']));
  env.setRespond(async () => ({ ok: true, json: async () => TOOK.retry }));
  env.render();
  env.retry.open.onclick();
  env.retry.go.onclick();
  for (let i = 0; i < 10; i += 1) await flush();
  env.context.state.work.inventory.holds = env.context.state.work.inventory.holds.slice(0, 1);
  env.render();
  assert.strictEqual(env.retry.block.hidden, true);
  assert.strictEqual(env.retry.result.hidden, false);
  assert.ok(env.retry.result.textContent.length > 0);
});

test('try all reaches units on later pages', () => {
  const units = Array.from({ length: 31 }, (_, i) => 'u' + i);
  const env = createSetAsideEnvironment(retryAllWork(units));
  env.render();
  assert.strictEqual(env.retry.open.textContent, retryAllText(env, 'journal.window.health.work.hold.retry.all.open', 31));
});

test('speech packs sibling stays hidden on 404 old server and leaves #speechSetup untouched', async () => {
  const env = createSpeechEnvironment();
  env.context.getJson = async (url) => {
    if (url === '/app/health/api/speech-packs') {
      const err = new Error('HTTP 404');
      err.status = 404;
      throw err;
    }
    return { applicable: false, visible: false };
  };
  await vm.runInContext('loadSpeechPacks()', env.context);
  const host = env.doc.getElementById('speechPacksStatus');
  assert.ok(!host || host.hidden === true, 'older server 404 keeps #speechPacksStatus hidden');
  assert.strictEqual(env.loggedErrors.length, 0, '404 on old server logs no error');
  assert.strictEqual(env.speechSetup.hidden, true, 'baseline #speechSetup remains untouched');
});

test('speech packs byte parity, progress honesty, non-tick aria-live, latched failure, and focus recovery', async () => {
  const env = createSpeechEnvironment();
  const title = env.doc.createElement('h2');
  title.className = 'card-title';
  env.brain.prepend(title);

  const fmt = (n) => vm.runInContext(`formatSpeechPacksBytes(${n})`, env.context);
  assert.strictEqual(fmt(660678093), '661 MB');
  assert.strictEqual(fmt(148000000), '148 MB');
  assert.strictEqual(fmt(512000), '512 KB');
  assert.strictEqual(fmt(0), '0 MB');

  let payload = {
    schema_version: 1,
    applicable: true,
    visible: true,
    overall_tone: 'neutral',
    items: [
      {
        tag: 'te',
        autonym: 'తెలుగు',
        state: 'downloading',
        usable_now: false,
        update_status: 'none',
        tone: 'neutral',
        waiting_count: 2,
        bytes_received: 148000000,
        bytes_total: null,
        total_bytes_complete: false,
        next_action: 'open_status',
      },
    ],
  };
  env.context.getJson = async () => payload;

  await vm.runInContext('loadSpeechPacks()', env.context);
  const host = env.doc.getElementById('speechPacksStatus');
  const live = env.doc.getElementById('speechPacksLive');
  assert.ok(host && host.hidden === false, '#speechPacksStatus mounted and visible');
  assert.strictEqual(env.speechSetup.nextSibling, host, 'mounted directly under #speechSetup');
  const prog1 = host.querySelector('progress');
  assert.ok(prog1 && !prog1.hasAttribute('value'), 'indeterminate progress when bytes_total is null');
  assert.ok(!prog1.hasAttribute('aria-live'), 'progress never carries aria-live');
  const links1 = host.querySelectorAll('a').map((a) => a.getAttribute('href'));
  assert.ok(links1.includes('/app/settings/#transcription'), 'links to transcription settings');
  assert.ok(links1.includes('/app/memories/'), 'links to transcripts when waiting_count > 0');

  // Track writes to #speechPacksLive: byte tick must emit 0 writes; discrete transition emits 1.
  let liveWrites = 0;
  const origDesc = Object.getOwnPropertyDescriptor(Object.getPrototypeOf(live), 'textContent');
  Object.defineProperty(live, 'textContent', {
    get() { return origDesc.get.call(this); },
    set(v) { liveWrites += 1; origDesc.set.call(this, v); },
  });

  payload = {
    ...payload,
    items: [{ ...payload.items[0], bytes_received: 240000000, bytes_total: 739000000, total_bytes_complete: true }],
  };
  await vm.runInContext('loadSpeechPacks()', env.context);
  assert.strictEqual(liveWrites, 0, 'byte-only progress tick emits 0 aria-live writes');
  const prog2 = host.querySelector('progress');
  assert.strictEqual(prog2.getAttribute('value'), '240000000');
  assert.strictEqual(prog2.getAttribute('max'), '739000000');

  // Discrete transition to ready + update_status: 'failed' emits 1 aria-live write and stays calm
  payload = {
    ...payload,
    overall_tone: 'calm',
    items: [{
      tag: 'te',
      autonym: 'తెలుగు',
      state: 'ready',
      usable_now: true,
      update_status: 'failed',
      tone: 'calm',
      waiting_count: 0,
      next_action: 'open_settings',
    }],
  };
  await vm.runInContext('loadSpeechPacks()', env.context);
  assert.strictEqual(liveWrites, 1, 'discrete state change emits 1 aria-live write');
  assert.strictEqual(host.querySelector('[data-role="pack-state"]').textContent,
    env.context.window.JournalI18n.render('journal.window.health.speech.packs.state.update.failed', [['language', 'తెలుగు']]));

  // Discrete transition to ready + update_status: 'metered_hold'
  payload = {
    ...payload,
    overall_tone: 'calm',
    items: [{
      tag: 'te',
      autonym: 'తెలుగు',
      state: 'ready',
      usable_now: true,
      update_status: 'metered_hold',
      tone: 'calm',
      waiting_count: 0,
      next_action: 'open_settings',
    }],
  };
  await vm.runInContext('loadSpeechPacks()', env.context);
  assert.strictEqual(host.querySelector('[data-role="pack-state"]').textContent,
    env.context.window.JournalI18n.render('journal.window.health.speech.packs.state.update.metered', [['language', 'తెలుగు']]));
  assert.strictEqual(host.querySelector('[data-role="pack-explanation"]').textContent,
    env.context.window.JournalI18n.render('journal.window.health.speech.packs.explanation.update.metered', [['language', 'తెలుగు']]));
  assert.ok(host.querySelectorAll('a').some((a) => a.getAttribute('href') === '/app/settings/#transcription'));

  // hosted_unavailable with next_action: 'none' vs 'open_thinking'
  payload = {
    ...payload,
    items: [{ tag: 'te', autonym: 'తెలుగు', state: 'hosted_unavailable', update_status: 'none', tone: 'calm', waiting_count: 1, next_action: 'none' }],
  };
  await vm.runInContext('loadSpeechPacks()', env.context);
  assert.ok(!host.querySelectorAll('a').some((a) => a.getAttribute('href') === '/app/thinking/'), 'no thinking link when this computer has no engine for it');

  payload = {
    ...payload,
    items: [{ tag: 'te', autonym: 'తెలుగు', state: 'hosted_unavailable', update_status: 'none', tone: 'calm', waiting_count: 1, next_action: 'open_thinking' }],
  };
  await vm.runInContext('loadSpeechPacks()', env.context);
  assert.ok(host.querySelectorAll('a').some((a) => a.getAttribute('href') === '/app/thinking/'), 'thinking link present when open_thinking');

  // Transient 500 AFTER applicable: true latches to unavailable using language-less generic unknown copy
  env.context.getJson = async () => { const err = new Error('HTTP 500'); err.status = 500; throw err; };
  await vm.runInContext('loadSpeechPacks()', env.context);
  assert.strictEqual(host.hidden, false, 'latched failure stays visible as unavailable');
  assert.strictEqual(host.getAttribute('data-overall-tone'), 'unavailable');
  assert.strictEqual(host.querySelector('[data-role="pack-state"]').textContent,
    env.context.window.JournalI18n.render('journal.window.health.speech.packs.state.unknown.generic'));
  assert.strictEqual(host.querySelector('[data-role="pack-explanation"]').textContent,
    env.context.window.JournalI18n.render('journal.window.health.speech.packs.explanation.unknown.generic'));

  // Hiding while focus is inside #speechPacksStatus moves focus to #brain .card-title
  const focusableLink = host.querySelector('a') || host;
  focusableLink.focus();
  assert.strictEqual(env.doc.activeElement, focusableLink);
  env.context.getJson = async () => ({ applicable: true, visible: false, items: [] });
  await vm.runInContext('loadSpeechPacks()', env.context);
  assert.strictEqual(host.hidden, true);
  assert.strictEqual(env.doc.activeElement, title, 'focus recovers to #brain .card-title');
});

test('dual-enrolled speech packs filters calm ready/unneeded siblings and never renders unknown for healthy sibling', async () => {
  const env = createSpeechEnvironment();
  let payload = {
    schema_version: 1,
    applicable: true,
    visible: true,
    overall_tone: 'neutral',
    items: [
      {
        tag: 'te',
        autonym: 'తెలుగు',
        state: 'ready',
        usable_now: true,
        update_status: 'none',
        tone: 'ok',
        waiting_count: 0,
        next_action: 'none',
      },
      {
        tag: 'hi',
        autonym: 'हिन्दी',
        state: 'downloading',
        usable_now: false,
        update_status: 'none',
        tone: 'neutral',
        waiting_count: 1,
        bytes_received: 120000000,
        bytes_total: 660680214,
        total_bytes_complete: true,
        next_action: 'open_status',
      },
    ],
  };
  env.context.getJson = async () => payload;

  await vm.runInContext('loadSpeechPacks()', env.context);
  const host = env.doc.getElementById('speechPacksStatus');
  assert.strictEqual(host.hidden, false);
  const rows = host.querySelectorAll('.speech-packs-item');
  assert.strictEqual(rows.length, 1, 'healthy ready sibling is filtered out instead of rendering unknown');
  assert.strictEqual(rows[0].getAttribute('data-pack-tag'), 'hi');
  assert.ok(rows[0].querySelector('span[lang="hi"]'), 'Hindi row carries lang="hi"');
  assert.strictEqual(
    rows[0].querySelector('[data-role="pack-state"]').textContent,
    env.context.window.JournalI18n.render('journal.window.health.speech.packs.state.downloading', [['language', 'हिन्दी']]),
  );

  // When only calm ready/not_installed_auto (0 waiting) items remain, host hides cleanly
  payload = {
    schema_version: 1,
    applicable: true,
    visible: true,
    overall_tone: 'ok',
    items: [
      { tag: 'te', autonym: 'తెలుగు', state: 'ready', usable_now: true, update_status: 'none', tone: 'ok', waiting_count: 0 },
      { tag: 'hi', autonym: 'हिन्दी', state: 'not_installed_auto', usable_now: false, update_status: 'none', tone: 'ok', waiting_count: 0 },
    ],
  };
  await vm.runInContext('loadSpeechPacks()', env.context);
  assert.strictEqual(host.hidden, true, 'all-calm items hide #speechPacksStatus cleanly');
});

test('recordings waiting for a language that is not offered yet are said to wait for it, not to be missing it', async () => {
  const env = createSpeechEnvironment();
  env.context.getJson = async () => ({
    schema_version: 1, applicable: true, visible: true, overall_tone: 'calm',
    items: [{ tag: 'ko', autonym: '한국어', state: 'not_offered_yet', usable_now: false, update_status: 'none', tone: 'calm', waiting_count: 3, next_action: 'none' }],
  });
  await vm.runInContext('loadSpeechPacks()', env.context);
  const row = env.doc.getElementById('speechPacksStatus').querySelector('[data-pack-tag="ko"]');
  const words = (id) => env.context.window.JournalI18n.render(id, [['language', '한국어']]);
  assert.ok(row.textContent.includes(words('journal.window.health.speech.packs.explanation.not.offered.yet')), row.textContent);
  assert.ok(!row.textContent.includes(words('journal.window.health.speech.packs.explanation.unsupported.language')));
});

test('all-five speech packs filters calm Mandarin/Thai/Indic siblings and renders Burmese hosted_unavailable with lang="my"', async () => {
  const env = createSpeechEnvironment();
  env.context.getJson = async () => ({
    schema_version: 1,
    applicable: true,
    visible: true,
    overall_tone: 'attention',
    items: [
      { tag: 'zh-Hans', autonym: '中文（简体）', state: 'ready', usable_now: true, update_status: 'none', tone: 'ok', waiting_count: 0, next_action: 'none' },
      { tag: 'th', autonym: 'ไทย', state: 'ready', usable_now: true, update_status: 'none', tone: 'ok', waiting_count: 0, next_action: 'none' },
      { tag: 'te', autonym: 'తెలుగు', state: 'ready', usable_now: true, update_status: 'none', tone: 'ok', waiting_count: 0, next_action: 'none' },
      { tag: 'hi', autonym: 'हिन्दी', state: 'ready', usable_now: true, update_status: 'none', tone: 'ok', waiting_count: 0, next_action: 'none' },
      { tag: 'my', autonym: 'မြန်မာ', state: 'hosted_unavailable', usable_now: false, update_status: 'none', tone: 'attention', waiting_count: 2, next_action: 'open_thinking' },
    ],
  });

  await vm.runInContext('loadSpeechPacks()', env.context);
  const host = env.doc.getElementById('speechPacksStatus');
  assert.strictEqual(host.hidden, false);
  const rows = host.querySelectorAll('.speech-packs-item');
  assert.strictEqual(rows.length, 1, 'calm Mandarin/Thai/Telugu/Hindi siblings are filtered out');
  assert.strictEqual(rows[0].getAttribute('data-pack-tag'), 'my');
  assert.ok(rows[0].querySelector('span[lang="my"]'), 'Burmese row carries lang="my"');
  assert.strictEqual(
    rows[0].querySelector('[data-role="pack-state"]').textContent,
    env.context.window.JournalI18n.render('journal.window.health.speech.packs.state.hosted.unavailable', [['language', 'မြန်မာ']]),
  );
  assert.strictEqual(
    rows[0].querySelector('[data-role="pack-explanation"]').textContent,
    env.context.window.JournalI18n.render('journal.window.health.speech.packs.explanation.hosted.unavailable.can.local', [['language', 'မြန်မာ']]),
  );
  const links = rows[0].querySelectorAll('a');
  assert.ok(links.some((a) => a.getAttribute('href') === '/app/thinking/'), 'Burmese hosted_unavailable links to /app/thinking/');
});

function logExportEnvironment() {
  const source = loadHealthSource();
  const doc = new Document();
  const card = doc.createElement('div');
  card.setAttribute('class', 'dashboard-card logs-card');
  doc.body.appendChild(card);
  const controls = doc.createElement('div');
  controls.setAttribute('class', 'logs-controls');
  card.appendChild(controls);
  const select = (id, values) => {
    const el = doc.createElement('select');
    el.id = id;
    for (const value of values) {
      const option = doc.createElement('option');
      option.value = value;
      el.appendChild(option);
    }
    el.value = values[0];
    controls.appendChild(el);
    return el;
  };
  const part = (tag, id) => {
    const el = doc.createElement(tag);
    if (id) el.id = id;
    card.appendChild(el);
    return el;
  };
  const elements = {
    logServiceFilter: select('logServiceFilter', ['all']),
    logLevelFilter: select('logLevelFilter', ['all', 'error', 'warning', 'info']),
    logStreamFilter: select('logStreamFilter', ['all', 'stdout', 'stderr']),
    logsViewport: part('div', 'logsViewport'),
    logsAnnouncer: part('p', 'logsAnnouncer'),
    logErrorBadge: part('span', 'logErrorBadge'),
    logsSummaryBadge: part('span', 'logsSummaryBadge'),
    logsCollapseIndicator: part('span', 'logsCollapseIndicator'),
    logClearBtn: part('button', 'logClearBtn'),
    logExportBtn: part('button', 'logExportBtn'),
  };
  const blobs = new Map();
  const revoked = [];
  const clickSnapshots = [];
  let urlSeq = 0;
  class FakeBlob {
    constructor(parts, options = {}) {
      this.parts = parts;
      this.type = options.type || '';
      this.text = parts.map(String).join('');
    }
  }
  const FakeURL = {
    createObjectURL(blob) {
      urlSeq += 1;
      const url = `blob:http://127.0.0.1:5015/export-${urlSeq}`;
      blobs.set(url, blob);
      return url;
    },
    revokeObjectURL(url) {
      revoked.push(url);
    },
  };
  doc.body.addEventListener('click', (ev) => {
    if (ev.target && ev.target.tagName === 'A') {
      clickSnapshots.push({
        href: ev.target.href,
        download: ev.target.download,
        connected: ev.target.isConnected,
        revokedAtClick: revoked.includes(ev.target.href),
      });
    }
  });
  const context = vm.createContext({
    window: { location: { search: '' } },
    document: doc,
    elements,
    console,
    CSS: { escape: String },
    Blob: FakeBlob,
    URL: FakeURL,
    state: {
      logLevelFilter: 'all',
      serviceLogs: new Map(),
      logCollapsedServices: new Map(),
      logTotalCount: 0,
      logErrorCount: 0,
      lastLogTs: null,
      lastLogFilter: null,
      logsCollapsed: false,
      deepLinkMode: false,
      logFollow: true,
      pendingLogAnchor: null,
    },
    setTimeout() { return 0; },
    clearTimeout() {},
    updateLogsBadge() {},
  });
  loadHealthCatalog(context);
  vm.runInContext(sourceBlock(source, 'const HEALTH_LOGS_COPY =', 'const HEALTH_GLANCE_COPY ='), context);
  vm.runInContext(sourceBlock(source, 'const SERVICE_NAMES =', '// Readable names for talent ids'), context);
  vm.runInContext('let programmaticScroll = false;', context);
  vm.runInContext(sourceBlock(source, 'function isAtBottom(', 'function recentErrorGroupKey('), context);
  vm.runInContext(sourceBlock(source, 'const LOG_BUFFER_SIZE =', '// Event handlers by tract'), context);
  vm.runInContext(
    sourceBlock(source, "elements.logClearBtn.addEventListener('click'", '// Deep-link: display log file content if ?log= param is present'),
    context,
  );
  const logLine = (name, line, stream = 'stdout') =>
    context.handleLogsEvent({ event: 'line', name, line, stream, ts: 1700000000000 });
  const exportNow = () => {
    const beforeClicks = clickSnapshots.length;
    elements.logExportBtn.click();
    assert.strictEqual(clickSnapshots.length, beforeClicks + 1, 'export clicked a download anchor');
    const snap = clickSnapshots[clickSnapshots.length - 1];
    const blob = blobs.get(snap.href);
    assert.ok(blob, 'exported blob was registered with URL.createObjectURL');
    return { snap, blob };
  };
  return { doc, elements, context, blobs, revoked, clickSnapshots, logLine, exportNow };
}

test('service log export joins headers and entries with newlines, keeps plain text MIME, and respects anchor click ordering', () => {
  const env = logExportEnvironment();
  env.logLine('convey', '2026-12-16T18:00:00Z INFO convey ready');
  env.logLine('cortex', '2026-12-16T18:00:01Z INFO cortex started');
  // Incremental append after initial render
  env.logLine('convey', '2026-12-16T18:00:02Z WARN carrier closed', 'stderr');

  const { snap, blob } = env.exportNow();
  assert.strictEqual(blob.type, 'text/plain', 'Android OwnerDownloads allowlist requires bare text/plain MIME');
  assert.strictEqual(snap.connected, true, 'anchor must be connected to document.body while click runs');
  assert.strictEqual(snap.revokedAtClick, false, 'blob URL must remain live during click before revokeObjectURL');
  assert.strictEqual(env.doc.body.querySelectorAll('a').length, 0, 'temporary anchor is removed after click');
  assert.ok(env.revoked.includes(snap.href), 'blob URL is revoked after click');
  assert.ok(/^solstone-logs-\d{4}-\d{2}-\d{2}T\d{6}\.txt$/.test(snap.download), `unexpected filename: ${snap.download}`);
  assert.ok(blob.text.endsWith('\n'), 'non-empty export ends with a trailing newline');

  const lines = blob.text.slice(0, -1).split('\n');
  assert.strictEqual(lines.length, env.elements.logsViewport.children.length, 'one exported line per visible viewport row');
  assert.ok(lines.includes('2026-12-16T18:00:00Z INFO convey ready'));
  assert.ok(lines.includes('2026-12-16T18:00:01Z INFO cortex started'));
  assert.ok(lines.includes('2026-12-16T18:00:02Z WARN carrier closed'));
  assert.ok(lines.every((line) => !line.includes('INFO convey ready2026-')), 'lines are never concatenated');
});

test('service log export respects active filters and omits collapsed service lines until expanded again', () => {
  const env = logExportEnvironment();
  env.logLine('convey', '2026-12-16T18:00:00Z INFO convey line 1');
  env.logLine('convey', '2026-12-16T18:00:01Z ERROR convey fail', 'stderr');
  env.logLine('cortex', '2026-12-16T18:00:02Z INFO cortex line 1');

  // Filter to errors only
  env.elements.logLevelFilter.value = 'error';
  env.context.state.logLevelFilter = 'error';
  env.context.renderLogs();
  const filtered = env.exportNow().blob.text;
  assert.ok(filtered.includes('ERROR convey fail\n'));
  assert.ok(!filtered.includes('INFO convey line 1'));
  assert.ok(!filtered.includes('INFO cortex line 1'));

  // Reset filter, collapse cortex, export, then expand cortex and re-export
  env.elements.logLevelFilter.value = 'all';
  env.context.state.logLevelFilter = 'all';
  env.context.toggleLogServiceCollapse('cortex');
  const collapsedHeader = env.elements.logsViewport.querySelector('[data-svc="cortex"]').textContent;
  const whileCollapsed = env.exportNow().blob.text;
  const collapsedLines = whileCollapsed.slice(0, -1).split('\n');
  assert.ok(collapsedLines.includes(collapsedHeader), 'collapsed service summary header stays visible in export');
  assert.ok(!collapsedLines.includes('2026-12-16T18:00:02Z INFO cortex line 1'), 'collapsed service hidden lines are omitted');
  assert.ok(collapsedLines.includes('2026-12-16T18:00:00Z INFO convey line 1'), 'expanded service lines remain in export');

  env.context.toggleLogServiceCollapse('cortex');
  const afterExpand = env.exportNow().blob.text;
  const expandedLines = afterExpand.slice(0, -1).split('\n');
  assert.ok(expandedLines.includes('2026-12-16T18:00:02Z INFO cortex line 1'), 're-expanding restores service lines to export');
});

test('service log export returns empty string when empty and strips trailing LF, CRLF, and lone CR', () => {
  const env = logExportEnvironment();
  assert.strictEqual(env.exportNow().blob.text, '', 'empty viewport exports empty string with no stray newline');

  env.logLine('convey', 'line-with-lf\n');
  env.logLine('convey', 'line-with-crlf\r\n');
  env.logLine('convey', 'line-with-lone-cr\r');
  const exported = env.exportNow().blob.text;
  assert.ok(!exported.includes('\r'), 'no CR bytes survive export');
  assert.ok(!exported.includes('\n\n'), 'trailing terminators do not produce blank lines');
  const lines = exported.slice(0, -1).split('\n');
  assert.ok(lines.includes('line-with-lf'));
  assert.ok(lines.includes('line-with-crlf'));
  assert.ok(lines.includes('line-with-lone-cr'));

  // Clearing buffered logs and re-rendering resets viewport back to empty export
  env.context.state.serviceLogs.clear();
  env.context.renderLogs();
  assert.strictEqual(env.exportNow().blob.text, '', 'cleared viewport exports empty string');
});

test('thinking vital stays loading across supervisor ticks, times out to unavailable, and clears on cortex crash', () => {
  const source = loadHealthSource();
  const doc = new Document();
  const vitalsContent = doc.createElement('div');
  vitalsContent.className = 'vitals-content';
  const sections = [];
  for (let i = 0; i < 6; i += 1) {
    const s = doc.createElement('div');
    s.className = 'vitals-section';
    vitalsContent.append(s);
    sections.push(s);
  }
  doc.body.append(vitalsContent);
  const makeVital = () => {
    const el = doc.createElement('span');
    const sk = doc.createElement('span');
    sk.className = 'skeleton';
    el.append(sk);
    return el;
  };
  const elements = {
    vitalsStatus: doc.createElement('span'),
    serviceDots: makeVital(),
    healthValue: makeVital(),
    agentsValue: makeVital(),
    tasksValue: makeVital(),
    queuesValue: makeVital(),
    schedulesValue: makeVital(),
    vitalsDot: doc.createElement('span'),
  };
  const context = vm.createContext({
    document: doc,
    window: {},
    elements,
    state: {
      connected: true,
      supervisorSeen: false,
      supervisorStatusAt: null,
      cortexSeen: false,
      cortexStatusAt: null,
      agentCount: 0,
      agents: new Map(),
      services: new Map(),
      crashed: new Map(),
      tasks: [],
      health: null,
      queues: {},
      schedules: [],
      heldWorkSnapshot: null,
      heldWorkCurrent: false,
      queuedWorkAuthoritySeen: false,
      thinkingRetryAt: null,
    },
    cortexGridUpdates: 0,
    connectError: false,
    timeoutFired: false,
    serviceName: (n) => n,
    scheduleName: (n) => n,
    renderCount: (id, n) => context.window.JournalI18n.render(id, [
      ['count', String(n)],
      ['quantity', context.window.JournalI18n.cardinalQuantity(n)],
    ]),
    updateVitalsStatus: () => {},
    updateStatusSummary: () => {},
    updateCortexGrid: () => { context.cortexGridUpdates += 1; },
    renderBrainHealth: () => {},
    invalidateRealtime: () => {},
    armSkeletonTimeout: () => {},
    updateAllQuiet: () => {},
    Date, JSON, Array, Set, Map, Number, String, Math, Object,
  });
  loadHealthCatalog(context);
  vm.runInContext([
    sourceBlock(source, 'function vitalPending(', '// The supervisor reports status every 5 s'),
    sourceBlock(source, 'function updateVitalsA11y(', 'function updateVitalsStatus('),
    sourceBlock(source, 'function handleSupervisorEvent(', 'function handleCortexEvent('),
  ].join('\n'), context);

  // Supervisor sees cortex running, before cortex emits its first status tick:
  // repeated supervisor ticks must keep "loading" rather than flipping to "unavailable".
  vm.runInContext(`handleSupervisorEvent({ event: 'status', services: [{ name: 'cortex' }], crashed: [], tasks: [], queues: {}, schedules: [] });`, context);
  const loadingText = context.window.JournalI18n.render('journal.window.health.status.loading');
  const unavailableText = context.window.JournalI18n.render('journal.window.health.visible.text.unavailable');
  assert.strictEqual(elements.agentsValue.textContent, loadingText, 'first supervisor tick shows loading');
  vm.runInContext(`handleSupervisorEvent({ event: 'status', services: [{ name: 'cortex' }], crashed: [], tasks: [], queues: {}, schedules: [] });`, context);
  assert.strictEqual(elements.agentsValue.textContent, loadingText, 'second supervisor tick keeps loading before timeout');
  assert.ok(sections[1].getAttribute('aria-label').includes(loadingText), 'a11y announces loading while awaiting cortex');

  // 7 s timeout fires while still loading -> must transition to unavailable even though .skeleton was replaced.
  vm.runInContext('sweepUnresolvedSkeletons();', context);
  assert.strictEqual(elements.agentsValue.textContent, unavailableText, '7 s sweep transitions loading to unavailable');
  assert.ok(elements.agentsValue.classList.contains('unavailable'));
  assert.ok(sections[1].getAttribute('aria-label').includes(unavailableText), 'a11y announces unavailable after timeout');

  // Cortex reports live count + active agent -> resolves cleanly.
  context.timeoutFired = false;
  context.state.cortexSeen = true;
  context.state.agentCount = 2;
  context.state.agents.set('use-1', { use_id: 'use-1', name: 'summary' });
  vm.runInContext('updateVitals();', context);
  assert.ok(elements.agentsValue.textContent.includes('2'), `live count rendered: ${elements.agentsValue.textContent}`);
  assert.strictEqual(elements.agentsValue.classList.contains('unavailable'), false);

  // Cortex crashes in a later supervisor status -> immediately drops stale count,
  // clears stale agent cards, refreshes the grid, and announces unavailable.
  context.cortexGridUpdates = 0;
  vm.runInContext(`handleSupervisorEvent({ event: 'status', services: [], crashed: [{ name: 'cortex', phase: 'crashed' }], tasks: [], queues: {}, schedules: [] });`, context);
  assert.strictEqual(context.state.cortexSeen, false, 'cortex crash clears cortexSeen');
  assert.strictEqual(context.state.agents.size, 0, 'cortex crash clears active agents');
  assert.strictEqual(context.cortexGridUpdates, 1, 'cortex crash refreshes cortex grid');
  assert.strictEqual(elements.agentsValue.textContent, unavailableText, 'cortex crash immediately shows unavailable');
  assert.ok(sections[1].getAttribute('aria-label').includes(unavailableText), 'a11y announces unavailable when cortex crashes');

  // ReadOnlyLive sequence: supervisor emits only supervisor (no cortex, nothing crashed),
  // followed by cortex:status running_uses=0 and repeat supervisor ticks -> keeps 0 running.
  context.state.services.clear();
  context.state.crashed.clear();
  context.state.cortexSeen = false;
  context.state.supervisorSeen = false;
  context.timeoutFired = false;
  vm.runInContext(`handleSupervisorEvent({ event: 'status', services: [{ name: 'supervisor' }], crashed: [], tasks: [], queues: {}, schedules: [] });`, context);
  context.state.cortexSeen = true;
  context.state.agentCount = 0;
  vm.runInContext('updateVitals();', context);
  assert.ok(elements.agentsValue.textContent.includes('0'), `ReadOnlyLive renders 0 running: ${elements.agentsValue.textContent}`);
  assert.strictEqual(elements.agentsValue.classList.contains('unavailable'), false);
  vm.runInContext(`handleSupervisorEvent({ event: 'status', services: [{ name: 'supervisor' }], crashed: [], tasks: [], queues: {}, schedules: [] });`, context);
  assert.strictEqual(context.state.cortexSeen, true, 'repeat ReadOnlyLive supervisor tick keeps cortexSeen');
  assert.ok(elements.agentsValue.textContent.includes('0'), `repeat ReadOnlyLive tick keeps 0 running: ${elements.agentsValue.textContent}`);
  assert.ok(sections[1].getAttribute('aria-label').includes('0'), 'ReadOnlyLive a11y announces 0 running');
});

test('SPA initHealthRealtime refuses to replay cached cortex when supervisor reports cortex down', () => {
  const source = loadHealthSource();
  for (const cachedCortex of [
    { tract: 'cortex', event: 'status', running_uses: 0, uses: [] },
    { tract: 'cortex', event: 'status', running_uses: 2, uses: [{ use_id: 'stale-1' }] },
  ]) {
    const received = [];
    const context = vm.createContext({
      window: {
        appEvents: {
          listen() {},
          onConnectionState() {},
          latestStatus(tract) {
            if (tract === 'supervisor') {
              return { tract: 'supervisor', event: 'status', services: [], crashed: [{ name: 'cortex', phase: 'crashed' }] };
            }
            if (tract === 'cortex') return cachedCortex;
            return null;
          },
        },
      },
      state: {
        supervisorSeen: false,
        cortexSeen: false,
        services: new Map(),
        crashed: new Map(),
        agents: new Map(),
      },
      armSkeletonTimeout() {},
      invalidateRealtime() {},
      sweepUnresolvedSkeletons() {},
      handleEvent(msg) {
        received.push(msg);
        if (msg.tract === 'supervisor' && msg.event === 'status') {
          context.state.supervisorSeen = true;
          context.state.services.clear();
          context.state.crashed.clear();
          (msg.services || []).forEach((s) => context.state.services.set(s.name, s));
          (msg.crashed || []).forEach((s) => context.state.crashed.set(s.name, s));
        } else if (msg.tract === 'cortex' && msg.event === 'status') {
          context.state.cortexSeen = true;
          (msg.uses || []).forEach((u) => context.state.agents.set(u.use_id, u));
        }
      },
    });
    context.ctx = { onDispose() {}, onConnectionState: () => {} };
    vm.runInContext(sourceBlock(source, 'function initHealthRealtime() {', 'function initHealth() {'), context);
    vm.runInContext('initHealthRealtime();', context);
    assert.strictEqual(received.length, 1, 'only supervisor status replayed when cortex is crashed');
    assert.strictEqual(received[0].tract, 'supervisor');
    assert.strictEqual(context.state.cortexSeen, false, 'stale cached cortex never resurrects cortexSeen');
    assert.strictEqual(context.state.agents.size, 0, 'stale cached cortex never resurrects dead agents');
  }
});

test('held work summary counts queued holds apart from set-aside work and verdict routing respects single-day vs multi-day scope', () => {
  const env = createSetAsideEnvironment();
  // One queued hold and one file no retry can help.
  env.context.state.heldWorkSnapshot = {
    queues: { daily_pass: 1 },
    held: [{ partition: 'daily_pass', reason: 'safety_paused', detail: 'paused' }],
    queueHold: null,
    observedAt: Date.now(),
  };
  env.context.state.work.inventory.holds = [
    { day: '20261110', reason: 'corrupt_input', count: 1 },
  ];
  env.render();
  const summaryEl = env.section.querySelector('[data-held-work-summary]');
  assert.strictEqual(summaryEl.hidden, false);
  const { render, cardinalQuantity } = env.context.window.JournalI18n;
  const total = (id, count) => render('journal.window.health.work.hold.summary.' + id, [['total', String(count)], ['quantity', cardinalQuantity(count)]]);
  assert.strictEqual(summaryEl.textContent, `${total('aside', 1)} ${total('all', 1)}`, 'held work and set-aside work keep their own names');

  // Simultaneous queueHold + partition holds must not double-count queued items in summary.
  env.context.state.heldWorkSnapshot = {
    queues: { daily: 2, activity: 1 },
    held: [
      { partition: 'daily', reason: 'safety_paused', detail: 'paused' },
      { partition: 'activity', reason: 'safety_paused', detail: 'paused' },
    ],
    queueHold: { reason: 'safety_paused', detail: 'queue paused' },
    observedAt: Date.now(),
  };
  env.context.state.work.inventory.holds = [];
  env.render();
  assert.strictEqual(summaryEl.textContent, total('all', 3), 'the aggregate alone, without double counting');

  // Single pending day with no hold for that day and no queued hold -> its own link, to that day.
  env.context.state.heldWorkSnapshot = null;
  env.context.state.work.inventory.holds = [
    { day: '20261110', reason: 'thinking_unavailable', count: 2 },
  ];
  env.render();
  env.context.data = { verdict: '1 day is still catching up.', oldest_pending_day: '20261219', pending_days: 1 };
  vm.runInContext('renderBacklogVerdict(verdictLine, data, 0)', env.context);
  env.progress.scrolledIntoView = false;
  env.list.open = false;
  const toDay = env.verdictLine.querySelector('a');
  env.click(toDay);
  assert.strictEqual(toDay.getAttribute('href'), '/app/thinking/#runs/20261219');
  assert.strictEqual(env.progress.scrolledIntoView, false, 'the link is left to open the day');
  assert.strictEqual(env.list.open, false);

  // Multi-day backlog where a different pending day (or backfill_consolidation_failed) is held -> opens #processingHolds.
  env.context.data = { verdict: '2 days are still catching up.', oldest_pending_day: '20261217', pending_days: 2 };
  vm.runInContext('renderBacklogVerdict(verdictLine, data, 0)', env.context);
  env.progress.scrolledIntoView = false;
  env.list.open = false;
  env.click(env.verdictLine.querySelector('a'));
  assert.strictEqual(env.list.open, true, 'multi-day backlog with set-aside holds opens processingHolds');
});

test('ocr pack health row: hidden on 404/default/ready, calm non-urgent tone, /app/settings/#profile link, non-tick aria-live, unknown.free, latched failure, and focus recovery', async () => {
  const env = createSpeechEnvironment();
  env.context.setInterval = (fn, delay) => ({ fn, delay, active: true });
  env.context.clearInterval = (t) => { if (t) t.active = false; };
  const title = env.doc.createElement('h2');
  title.className = 'card-title';
  env.brain.prepend(title);

  // 1. 404 on old server keeps #ocrPackHealthStatus hidden with 0 logged errors.
  env.context.getJson = async () => {
    const err = new Error('HTTP 404');
    err.status = 404;
    throw err;
  };
  await vm.runInContext('loadOcrPackHealth()', env.context);
  let host = env.doc.getElementById('ocrPackHealthStatus');
  assert.ok(!host || host.hidden === true, '404 keeps #ocrPackHealthStatus hidden');
  assert.strictEqual(env.loggedErrors.length, 0);

  // 2. Default locale (applicable: false) and calm ready (visible: false) keep row hidden.
  env.context.getJson = async () => ({ applicable: false, visible: false });
  await vm.runInContext('loadOcrPackHealth()', env.context);
  host = env.doc.getElementById('ocrPackHealthStatus');
  assert.ok(!host || host.hidden === true);

  env.context.getJson = async () => ({ applicable: true, visible: false, pack_id: 'hi', language_tag: 'hi', state: 'ready' });
  await vm.runInContext('loadOcrPackHealth()', env.context);
  host = env.doc.getElementById('ocrPackHealthStatus');
  assert.ok(!host || host.hidden === true, 'ready hides #ocrPackHealthStatus');

  // 3. Downloading uses calm tone (never attention/danger), 1-decimal MB, /app/settings/#profile, 0 live writes on byte tick!
  let payload = {
    applicable: true,
    visible: true,
    pack_id: 'hi',
    language_tag: 'hi',
    state: 'downloading',
    downloaded_bytes: 3900000,
    total_bytes: 7897077,
    size_bytes: 7897077,
    auto_download: true,
  };
  env.context.getJson = async () => payload;
  await vm.runInContext('loadOcrPackHealth()', env.context);
  host = env.doc.getElementById('ocrPackHealthStatus');
  const live = env.doc.getElementById('ocrPackHealthLive');
  assert.ok(host && host.hidden === false);
  const row1 = host.querySelector('.ocr-pack-health-item');
  assert.ok(row1.classList.contains('speech-packs-tone-calm'), 'downloading uses calm tone');
  assert.ok(!row1.classList.contains('speech-packs-tone-attention'), 'never uses urgent danger tone');
  assert.strictEqual(row1.querySelector('a[data-role="open-profile-settings"]').getAttribute('href'), '/app/settings/#profile');
  assert.ok(row1.querySelector('[data-role="ocr-health-explanation"]').textContent.includes('7.9 MB'));

  let liveWrites = 0;
  const origDesc = Object.getOwnPropertyDescriptor(Object.getPrototypeOf(live), 'textContent');
  Object.defineProperty(live, 'textContent', {
    get() { return origDesc.get.call(this); },
    set(v) { liveWrites += 1; origDesc.set.call(this, v); },
  });

  payload = { ...payload, downloaded_bytes: 5500000 };
  await vm.runInContext('loadOcrPackHealth()', env.context);
  assert.strictEqual(liveWrites, 0, 'byte-only progress tick emits 0 aria-live writes');

  // 4. Discrete transition to low_disk with available_bytes: null uses unknown.free & warm amber unavailable tone.
  payload = {
    applicable: true,
    visible: true,
    pack_id: 'hi',
    language_tag: 'hi',
    state: 'low_disk',
    required_bytes: 20000000,
    available_bytes: null,
  };
  await vm.runInContext('loadOcrPackHealth()', env.context);
  assert.strictEqual(liveWrites, 1, 'discrete state change emits 1 aria-live write');
  const rowLowDisk = host.querySelector('.ocr-pack-health-item');
  assert.ok(rowLowDisk.classList.contains('speech-packs-tone-unavailable'));
  assert.ok(!rowLowDisk.classList.contains('speech-packs-tone-attention'));
  assert.strictEqual(
    rowLowDisk.querySelector('[data-role="ocr-health-explanation"]').textContent,
    env.context.window.JournalI18n.render('journal.window.health.ocr.packs.explanation.low.disk.unknown.free', [['required', '20.0 MB']]),
  );

  // 5. Offline in manual mode uses offline.manual copy (never promises auto-retry).
  payload = {
    applicable: true,
    visible: true,
    pack_id: 'hi',
    language_tag: 'hi',
    state: 'offline',
    auto_download: false,
    resumable_bytes: 0,
  };
  await vm.runInContext('loadOcrPackHealth()', env.context);
  assert.strictEqual(
    host.querySelector('[data-role="ocr-health-explanation"]').textContent,
    env.context.window.JournalI18n.render('journal.window.health.ocr.packs.explanation.offline.manual.zero.saved'),
  );

  // 6. Transient 500 after applicable: true latches unavailable, and hiding rescues focus to #brain .card-title.
  env.context.getJson = async () => {
    const err = new Error('HTTP 500');
    err.status = 500;
    throw err;
  };
  await vm.runInContext('loadOcrPackHealth()', env.context);
  assert.strictEqual(host.hidden, false);
  assert.strictEqual(host.querySelector('.ocr-pack-health-item').getAttribute('data-ocr-pack-state'), 'unknown');

  const link = host.querySelector('a');
  link.focus();
  assert.strictEqual(env.doc.activeElement, link);
  env.context.getJson = async () => ({ applicable: true, visible: false, pack_id: 'hi', language_tag: 'hi', state: 'ready' });
  await vm.runInContext('loadOcrPackHealth()', env.context);
  assert.strictEqual(host.hidden, true);
  assert.strictEqual(env.doc.activeElement, title, 'hiding #ocrPackHealthStatus rescues focus to #brain .card-title');

  // 7. Korean OCR pack shows its own name (한국어) in [lang="ko"], status text, and aria-label.
  env.context.getJson = async () => ({
    applicable: true,
    visible: true,
    pack_id: 'korean',
    language_tag: 'ko',
    language_name: '한국어',
    state: 'downloading',
    downloaded_bytes: 6700000,
    total_bytes: 13478429,
    size_bytes: 13478429,
    auto_download: true,
  });
  await vm.runInContext('loadOcrPackHealth()', env.context);
  assert.strictEqual(host.hidden, false);
  const koRow = host.querySelector('.ocr-pack-health-item');
  assert.strictEqual(koRow.getAttribute('data-ocr-pack-tag'), 'ko');
  const koLangSpan = koRow.querySelector('[lang="ko"]');
  assert.ok(koLangSpan, 'Korean OCR health row renders [lang="ko"] span');
  assert.strictEqual(koLangSpan.textContent, '한국어');
  assert.ok(koRow.getAttribute('aria-label').includes('한국어'), 'Korean aria-label uses autonym');
  assert.ok(!/\bko\b/.test(koRow.getAttribute('aria-label')), 'Korean aria-label never leaks raw tag');
  assert.ok(koRow.querySelector('[data-role="ocr-health-state"]').textContent.includes('한국어'));
  assert.ok(koRow.querySelector('[data-role="ocr-health-explanation"]').textContent.includes('13.5 MB'));

  // 8. Japanese OCR pack shows its own name (日本語) in [lang="ja"], status text, and aria-label.
  env.context.getJson = async () => ({
    applicable: true,
    visible: true,
    pack_id: 'japanese',
    language_tag: 'ja',
    language_name: '日本語',
    state: 'downloading',
    downloaded_bytes: 10600000,
    total_bytes: 21246501,
    size_bytes: 21246501,
    auto_download: true,
  });
  await vm.runInContext('loadOcrPackHealth()', env.context);
  assert.strictEqual(host.hidden, false);
  const jaRow = host.querySelector('.ocr-pack-health-item');
  assert.strictEqual(jaRow.getAttribute('data-ocr-pack-tag'), 'ja');
  const jaLangSpan = jaRow.querySelector('[lang="ja"]');
  assert.ok(jaLangSpan, 'Japanese OCR health row renders [lang="ja"] span');
  assert.strictEqual(jaLangSpan.textContent, '日本語');
  assert.ok(jaRow.getAttribute('aria-label').includes('日本語'), 'Japanese aria-label uses autonym');
  assert.ok(!/\bja\b/.test(jaRow.getAttribute('aria-label')), 'Japanese aria-label never leaks raw tag');
  assert.ok(jaRow.querySelector('[data-role="ocr-health-state"]').textContent.includes('日本語'));
  assert.ok(jaRow.querySelector('[data-role="ocr-health-explanation"]').textContent.includes('21.2 MB'));

  // 9. Hindi and Marathi share the Devanagari pack. A Marathi journal's row says मराठी.
  env.context.getJson = async () => ({
    applicable: true,
    visible: true,
    pack_id: 'devanagari',
    language_tag: 'mr',
    language_name: 'मराठी',
    state: 'downloading',
    downloaded_bytes: 3900000,
    total_bytes: 7926454,
    size_bytes: 7926454,
    auto_download: true,
  });
  await vm.runInContext('loadOcrPackHealth()', env.context);
  const mrRow = host.querySelector('.ocr-pack-health-item');
  assert.strictEqual(mrRow.getAttribute('data-ocr-pack-tag'), 'mr');
  assert.strictEqual(mrRow.querySelector('[lang="mr"]').textContent, 'मराठी');
  assert.ok(mrRow.getAttribute('aria-label').includes('मराठी'));
  assert.ok(!mrRow.getAttribute('aria-label').includes('हिन्दी'));

  // 10. The Vietnamese reader's row says tiếng Việt, never the raw tag.
  env.context.getJson = async () => ({
    applicable: true,
    visible: true,
    pack_id: 'vietnamese',
    language_tag: 'vi',
    language_name: 'tiếng Việt',
    state: 'downloading',
    downloaded_bytes: 1100000,
    total_bytes: 2300000,
    size_bytes: 2300000,
    auto_download: true,
  });
  await vm.runInContext('loadOcrPackHealth()', env.context);
  const viRow = host.querySelector('.ocr-pack-health-item');
  assert.strictEqual(viRow.getAttribute('data-ocr-pack-tag'), 'vi');
  assert.strictEqual(viRow.querySelector('[lang="vi"]').textContent, 'tiếng Việt');
  assert.ok(viRow.getAttribute('aria-label').includes('tiếng Việt'));
  assert.ok(!/\bvi\b/.test(viRow.getAttribute('aria-label')));
});

test('security advisory device (including no_capture) drives real glance attention verdict and #registeredClientsCard row with Device Detail link', async () => {
  const env = createDeviceEnvironment();
  const cid1 = 'sha256:aaaa111122223333444455556666777788889999aaaabbbbccccddddeeeeffff';
  const cid2 = 'sha256:bbbb22223333444455556666777788889999aaaabbbbccccddddeeeeffff1111';
  const flaggedOne = {
    ...device(cid1),
    cid_short: 'aaaa111122223333',
    disambiguated_label: 'studio (aaaa11)',
    capture_state: 'no_capture',
    security_advisory: { version: '2.0.38', fixed_in: '2.0.75', notes: 'https://solstone.app/security/linux' },
  };
  await env.load([flaggedOne]);

  // Exercise the real glance pipeline: HEALTH_GLANCE_MESSAGES + GLANCE_ATTENTION_KEYS + formatGlanceSentence + renderGlanceVerdict.
  const healthSource = loadHealthSource();
  env.elements.healthGlance = env.doc.createElement('div');
  env.elements.healthGlanceSentence = env.doc.createElement('p');
  vm.runInContext(
    sourceBlock(healthSource, 'function formatGlanceSentence(', 'function updateStatusSummary('),
    env.context,
  );
  const selection = env.verdict();
  assert.strictEqual(selection.key, 'HEALTH_GLANCE_DEVICE_SECURITY');
  assert.strictEqual(selection.vars.device, 'studio (aaaa11)');
  assert.strictEqual(selection.action.href, '/app/network/devices/aaaa111122223333');
  vm.runInContext('renderGlanceVerdict(selectGlanceSentence(state, Date.now()))', env.context);
  assert.strictEqual(env.elements.healthGlance.classList.contains('glance-attention'), true, 'security advisory sets .glance-attention');
  const expectedGlance = env.context.window.JournalI18n.render('journal.window.health.glance.device.security', [['device', 'studio (aaaa11)']]);
  assert.strictEqual(env.elements.healthGlanceSentence._textContent, expectedGlance);
  assert.strictEqual(env.elements.healthGlanceSentence.querySelector('a').getAttribute('href'), '/app/network/devices/aaaa111122223333');

  const rows = env.doc.querySelectorAll('.registered-client-row');
  assert.strictEqual(rows.length, 1, 'no_capture device with security_advisory is included in #registeredClientsCard');
  assert.strictEqual(rows[0].querySelector('.registered-client-name').getAttribute('href'), '/app/network/devices/aaaa111122223333');
  assert.strictEqual(rows[0].querySelector('.registered-clients-manage').getAttribute('href'), '/app/network/devices/aaaa111122223333');
  assert.ok(rows[0].textContent.includes(env.context.window.JournalI18n.render('journal.window.devices.security.update.needed')));
  assert.ok(rows[0].textContent.includes('2.0.38'));

  // Two flagged devices produce plural verdict pointing to #registeredClientsCard.
  const flaggedTwo = {
    ...device(cid2),
    cid_short: 'bbbb222233334444',
    disambiguated_label: 'studio (bbbb22)',
    capture_state: 'offline',
    security_advisory: { version: '2.0.38', fixed_in: '2.0.75', notes: 'https://solstone.app/security/linux' },
  };
  await env.load([flaggedOne, flaggedTwo]);
  const multi = env.verdict();
  assert.strictEqual(multi.key, 'HEALTH_GLANCE_DEVICES_SECURITY');
  assert.strictEqual(multi.vars.count, 2);
  assert.strictEqual(multi.action.href, '#registeredClientsCard');
});

// ========== What became of a change ==========

// A journal that can make a change and then lose its answer. `mode` is what the
// next change meets. `reads` answers a read, told whether a change was made;
// `instead` may answer one its own way, with a status and a body.
function journalOf(context, { success = {}, reads = {} } = {}) {
  const json = (status, body) => new Response(JSON.stringify(body), { status });
  const journal = { success, mode: 'ok', refusal: null, instead: () => null, writes: [], commits: 0, reads: [], waiting: [] };
  context.fetch = async (url, options = {}) => {
    if ((options.method || 'GET') === 'GET') {
      journal.reads.push(url);
      const answer = json(...(journal.instead(url) || [200, reads[url] ? reads[url](journal.commits > 0) : {}]));
      if (journal.holdRead) {
        journal.holdRead = false;
        await new Promise(resolve => journal.waiting.push(resolve));
      }
      return answer;
    }
    let { mode } = journal;
    journal.writes.push({ url, body: options.body ? JSON.parse(options.body) : null, noRedirect: options.noAuthRedirect });
    if (mode === 'hold') {
      await new Promise(resolve => journal.waiting.push(resolve));
      mode = journal.mode;
    }
    if (mode === 'denied') return json(403, { status: 'error', error: 'this device was removed', reason_code: 'pl_revoked' });
    // The browser sent it twice, and this answers the second.
    if (mode === 'copied') journal.commits += 1;
    if (mode === 'refused' || mode === 'copied') return json(journal.refusal[0], journal.refusal[1]);
    if (mode !== 'gone') journal.commits += 1;
    if (mode === 'gone' || mode === 'commit-gone') throw new Error('no answer');
    if (mode === 'commit-500') return json(500, { status: 'error', error: 'it broke', reason_code: 'internal_error' });
    if (mode === 'commit-cut') return new Response(new ReadableStream({ pull(body) { body.error(new Error('cut off')); } }), { status: 200 });
    return json(200, journal.success);
  };
  return journal;
}

async function settled() {
  for (let i = 0; i < 40; i += 1) await flush();
}

function parts(doc, parent, tag, prefix, keys) {
  return Object.fromEntries(keys.map((key) => {
    const child = doc.createElement(tag);
    child.setAttribute(prefix + key, '');
    parent.appendChild(child);
    return [key, child];
  }));
}

function workChangeEnvironment(work) {
  const { doc, context } = createEnvironment();
  const section = doc.createElement('section');
  section.id = 'workProgress';
  const own = parts(doc, section, 'button', 'data-work-', ['reach', 'history', 'bands', 'confirm', 'cost', 'details',
    'allow', 'allow-confirm', 'allow-confirm-body', 'allow-confirm-btn', 'allow-cancel-btn', 'action-result', 'backfill']);
  own.details.appendChild(doc.createElement('pre'));
  own['allow-confirm'].hidden = true;
  const older = parts(doc, own.backfill, 'button', 'data-work-backfill-', ['bar', 'line', 'toggle', 'result']);
  older.bar.appendChild(doc.createElement('i')).setAttribute('data-work-backfill-fill', '');
  doc.body.appendChild(section);
  const env = { doc, context, own, older };
  context.setAsideHolds = () => [];
  vm.runInContext(sourceBlock(loadHealthSource(), 'function renderWorkProgress(', 'function loadHealthState('), context);
  loadStateRead(context);
  context.work = { inventory: null, history_confirmed: false, confirmation_available: true, ...work };
  vm.runInContext('renderWorkProgress(work)', context);
  return env;
}

const STATE_READ = '/app/health/api/state';
const FACETS_READ = '/app/settings/api/facets?all=true';
const TRASH_READ = '/app/settings/api/trash';
const messageOf = (context, id, args) => context.window.JournalI18n.render(id, args);

function allowOlderChange() {
  const env = workChangeEnvironment();
  const result = env.own['action-result'];
  return {
    ...env,
    journal: journalOf(env.context, { success: TOOK.settings, reads: { [STATE_READ]: made => ({ work: { history_confirmed: made } }) } }),
    control: () => env.own['allow-confirm-btn'],
    said: () => (result.hidden ? '' : result.textContent),
    done: () => env.context.state.work.history_confirmed
      && result.textContent === messageOf(env.context, 'journal.window.health.visible.text.older.work.is.allowed.to.use'),
    refusals: [[400, { reason_code: 'invalid_config_value', error: 'not a choice' }, 'not a choice']],
  };
}

function pauseOlderChange() {
  const env = workChangeEnvironment({
    inventory: { as_of_ms: Date.now(), complete: true, unreadable: [], bands: [] },
    backfill: { paused: false, landed_segments: 4, interpreted_segments: 1, owed_segments: 3 },
  });
  return {
    ...env,
    journal: journalOf(env.context, {
      success: TOOK.pause, reads: { [STATE_READ]: made => ({ work: { backfill: { paused: made } } }) } }),
    control: () => env.older.toggle,
    said: () => (env.older.result.hidden ? '' : env.older.result.textContent),
    done: () => env.context.state.work.backfill.paused && env.older.result.hidden,
    refusals: [[400, { reason_code: 'missing_required_field', error: 'paused is missing' }, 'paused is missing']],
  };
}

function folderPrivacyChange() {
  const { doc, context } = createEnvironment();
  const section = doc.createElement('section');
  section.id = 'storagePrivacy';
  const own = parts(doc, section, 'button', 'data-storage-privacy-', ['message', 'consent', 'result']);
  doc.body.appendChild(section);
  context.updateStatusSummary = () => {};
  vm.runInContext(sourceBlock(loadHealthSource(), 'function renderStoragePrivacy(', 'let timeoutFired'), context);
  loadStateRead(context);
  const privacy = consented => ({ private: false, consented, filesystem_type: 'fat', message: consented ? 'chosen' : 'unprotected' });
  context.privacy = privacy(false);
  vm.runInContext('renderStoragePrivacy(privacy)', context);
  return {
    doc, context,
    journal: journalOf(context, { success: privacy(true), reads: { [STATE_READ]: made => ({ storage_privacy: privacy(made) }) } }),
    control: () => own.consent,
    said: () => (own.result.hidden ? '' : own.result.textContent),
    done: () => own.result.hidden && own.consent.hidden,
    refusals: [[409, { error: 'the folder has changed' }, 'the folder has changed']],
  };
}

// One action of the integrity card, over the receipt before it and after it.
// `listed`: what the settings lists hold once it is done, and what the trash
// held `before`.
function integrityChange({ before, after, action, message, refusal, listed = {}, failed = 'journal.window.health.integrity.action.failed' }) {
  const env = createIntegrityEnvironment();
  const receipt = (extra) => ({ state: 'needs_attention', checked_at_ms: 1000, scope_kind: 'routine', full_coverage_complete: true,
    days_checked: 3, days_total: 3, days_unreadable: 0, incomplete: false, findings: [], older_missing_originals: [], ...extra });
  env.context.r = receipt(before);
  env.context.state.integrity = env.context.r;
  loadStateRead(env.context);
  vm.runInContext('renderIntegrityCard(r, null)', env.context);
  const button = env.section.querySelector(`[data-integrity-action="${action}"]`);
  const journal = journalOf(env.context, {
    success: { status: 'ok', integrity: receipt({ checked_at_ms: 2000, ...after }) },
    reads: {
      [STATE_READ]: made => ({ integrity: made ? receipt({ checked_at_ms: 2000, ...after }) : receipt(before) }),
      [FACETS_READ]: made => ({ facets: (made && listed.facets) || [] }),
      [TRASH_READ]: made => ({ items: [...(listed.before || []), ...((made && listed.trash) || [])], stopped: [] }),
    },
  });
  const said = () => [...env.section.querySelectorAll('[data-integrity-result]'), env.actionStatus]
    .filter(el => !el.hidden).map(el => el.textContent).join('');
  return {
    doc: env.doc, context: env.context, journal, said,
    control: () => button,
    done: () => env.context.state.integrity.checked_at_ms === 2000 && said() === (message ? message(env.context) : ''),
    refusals: refusal ? [[refusal[0], { status: 'error', reason_code: refusal[1], error: 'english only' }, messageOf(env.context, failed)]] : [],
  };
}

const damagedFinding = (extra) => ({ tier: 1, day: '20261120', stream: 'desktop', segment: '090000_60', ...extra });
const missingFinding = (extra) => damagedFinding({ kind: 'missing_original', path: 'chronicle/20261120/desktop/090000_60/audio.flac', file: 'audio.flac', ...extra });
const oldFacet = { tier: 2, kind: 'undeclared_facet', facet: 'garden', path: 'facets/garden' };
const failedUpload = { tier: 2, kind: 'quarantined_ingest', day: '20261120', segment: '090000_60', stamp: 'one', file: 'one.bin', size_bytes: 40, path: 'observer/failed/one.bin' };
const emptyOriginal = (extra) => damagedFinding({ kind: 'zero_byte_original', path: 'chronicle/20261120/desktop/090000_60/audio.flac', file: 'audio.flac', modality: 'audio', ...extra });
const emptyDocument = (extra) => emptyOriginal({ path: 'chronicle/20261120/desktop/090000_60/original.pdf', file: 'original.pdf', modality: 'document', ...extra });
// An empty one its segment doesn't list as its own.
const strayDocument = (extra) => emptyDocument({ path: 'chronicle/20261120/desktop/090000_60/stray.pdf', file: 'stray.pdf', can_trash: false, ...extra });
// What the trash says of each.
const trashRow = (kind, extra) => ({ id: 'new', kind, bytes: 40, ...extra });
const audioInTrash = (extra) => trashRow('originals', { day: '20261120', stream: 'desktop', segment: '090000_60', modalities: ['audio'], bytes: 0, ...extra });
const documentInTrash = (extra) => audioInTrash({ modalities: ['document'], ...extra });
const doneWith = (id, args) => context => messageOf(context, id, args);

const INTEGRITY_CHANGES = {
  'a check': () => integrityChange({
    before: { state: 'ok' }, after: { state: 'ok' }, action: 'check-now', refusal: [400, 'invalid_mode'],
    failed: 'journal.window.health.integrity.check.failed',
  }),
  'a check of the originals': () => integrityChange({
    before: { state: 'ok', checksums: { verified_at_ms: 500, incomplete: false } },
    after: { state: 'ok', checksums: { verified_at_ms: 1500, incomplete: false } }, action: 'verify-originals', refusal: null,
  }),
  'setting damaged lines aside': () => integrityChange({
    before: { findings: [damagedFinding({ kind: 'damaged_transcript_jsonl', path: 'chronicle/20261120/desktop/090000_60/mic_audio.jsonl', valid_lines: 3, damaged_lines: 1 })] },
    after: {}, action: 'set-aside-lines', refusal: [400, 'invalid_path'],
    message: context => messageOf(context, 'journal.window.health.integrity.finding.damaged.transcript.done', [['quantity', context.window.JournalI18n.cardinalQuantity(1)]]),
  }),
  'recording a missing original': () => integrityChange({
    before: { findings: [missingFinding()] }, after: {}, action: 'record-missing', refusal: [400, 'invalid_path'],
    message: doneWith('journal.window.health.integrity.finding.missing.original.done'),
  }),
  'moving a damaged original to trash': () => integrityChange({
    before: { findings: [emptyOriginal()] }, listed: { trash: [audioInTrash()] },
    after: {}, action: 'trash-original', refusal: [409, 'original_unreadable'],
    message: doneWith('journal.window.health.integrity.finding.trash.original.done'),
  }),
  'moving a damaged document to trash': () => integrityChange({
    before: { findings: [emptyDocument()] }, listed: { trash: [documentInTrash()] },
    after: {}, action: 'trash-original', refusal: [409, 'original_unreadable'],
    message: doneWith('journal.window.health.integrity.finding.trash.original.done'),
  }),
  'moving a failed upload to trash': () => integrityChange({
    before: { findings: [failedUpload] }, listed: { trash: [trashRow('quarantined_ingest', { day: '20261120', segment: '090000_60', file: 'one.bin' })] },
    after: { state: 'ok' }, action: 'trash-quarantined-ingest', refusal: [400, 'invalid_path'],
    message: doneWith('journal.window.health.integrity.finding.quarantined.ingest.done'),
  }),
  'listing a facet': () => integrityChange({
    before: { findings: [oldFacet] }, listed: { facets: [{ name: 'garden' }] },
    after: { state: 'ok', full_coverage_complete: false }, action: 'facet-add', refusal: [409, 'record_damaged'],
    message: doneWith('journal.window.health.integrity.finding.undeclared.facet.added', [['facet', 'garden']]),
  }),
  'moving a facet folder to trash': () => integrityChange({
    before: { findings: [oldFacet] }, listed: { trash: [trashRow('facet', { name: 'garden' })] },
    after: { state: 'ok', full_coverage_complete: false }, action: 'facet-discard', refusal: [400, 'invalid_facet'],
    message: doneWith('journal.window.health.integrity.finding.undeclared.facet.trashed', [['facet', 'garden']]),
  }),
  'recording every older missing original': () => integrityChange({
    before: { older_missing_originals: [missingFinding({ kind: undefined }), missingFinding({ kind: undefined, segment: '100000_60', path: 'chronicle/20261120/desktop/100000_60/audio.flac' })] },
    after: { state: 'ok' }, action: 'record-all-older-missing', refusal: [400, 'invalid_request'],
    message: doneWith('journal.window.health.integrity.older.missing.bulk.done'),
  }),
};
INTEGRITY_CHANGES['recording one older missing original'] = () => integrityChange({
  before: { older_missing_originals: [missingFinding({ kind: undefined }), missingFinding({ kind: undefined, segment: '100000_60', path: 'chronicle/20261120/desktop/100000_60/audio.flac' })] },
  after: { older_missing_originals: [missingFinding({ kind: undefined, segment: '100000_60', path: 'chronicle/20261120/desktop/100000_60/audio.flac' })] },
  action: 'record-older-missing-one', refusal: [400, 'invalid_path'],
  message: doneWith('journal.window.health.integrity.finding.missing.original.done'),
});

function brainCheckEnvironment() {
  const { doc, context } = createEnvironment();
  const box = doc.createElement('div');
  const button = doc.createElement('button');
  doc.body.append(box, button);
  const brain = (observed) => ({ state: 'blocked', headline: 'thinking is waiting', evidence: { observed_at: observed },
    action: { label: 'check again', refresh: true }, progressing: false });
  Object.assign(context, { elements: { brainHealthStatus: box, brainCheckBtn: button }, updateStatusSummary() {}, updateObserve() {}, ageAgo: String,
    connectError: false, timeoutFired: false });
  vm.runInContext(sourceBlock(loadHealthSource(), 'let healthInfoRead = false;', 'function updateAllQuiet('), context);
  context.brainRead = brain('first');
  vm.runInContext("answered('brain', brainRead)", context);
  const note = () => box.querySelector('[data-brain-check-note]');
  return { doc, context, box, button, brain, note, known: () => vm.runInContext("reading('brain')", context) };
}

function brainCheckChange() {
  const env = brainCheckEnvironment();
  return {
    doc: env.doc, context: env.context,
    journal: journalOf(env.context, {
      success: { ok: true, brain: env.brain('second') },
      reads: { '/app/health/api/info': made => ({ brain: env.brain(made ? 'second' : 'first') }) },
    }),
    control: () => env.button,
    said: () => env.note()?.textContent || '',
    known: env.known,
    done: () => env.note() === null && env.known().evidence.observed_at === 'second',
    refusals: [],
  };
}

// Nothing the page can read says who did these: the finding is gone either way.
const REPLY_ONLY = ['setting damaged lines aside', 'recording a missing original', 'recording every older missing original', 'recording one older missing original'];
const integrityChanges = (replyOnly) => Object.fromEntries(Object.entries(INTEGRITY_CHANGES).filter(([name]) => REPLY_ONLY.includes(name) === replyOnly));

// Changes that a read of the journal can show.
const SHOWN_CHANGES = {
  'allowing older work': allowOlderChange,
  'pausing older work': pauseOlderChange,
  'the folder privacy choice': folderPrivacyChange,
  ...integrityChanges(false),
  'a check of thinking': brainCheckChange,
};

function searchChange(action, reason) {
  return () => {
    const change = integrityChange({
      before: { findings: [{ tier: 1, kind: 'search_index_issue', search_reason: reason }] }, after: {}, action, refusal: null });
    change.journal.success = TOOK.search(action.replace('search-', '').replace('-', '_'));
    return { ...change, done: () => change.said() === messageOf(change.context, 'journal.window.health.integrity.finding.search.queued') };
  };
}

function retryChange(hold, refusal, saved = TOOK.retry) {
  return () => {
    const env = createSetAsideEnvironment();
    env.context.state.work.inventory.holds = [hold];
    env.render();
    const row = env.doc.querySelector('.held-work-row');
    return {
      doc: env.doc, context: env.context,
      journal: journalOf(env.context, { success: saved }),
      control: () => row.querySelector('button'),
      said: () => row.querySelector('[data-retry-feedback]').textContent,
      done: () => row.querySelector('[data-retry-feedback]').textContent
        === (saved.message || messageOf(env.context, 'journal.window.health.visible.text.your.request.is.saved')),
      refusals: [refusal],
    };
  };
}

// Changes that nothing the page can read shows.
const UNSHOWN_CHANGES = {
  ...integrityChanges(true),
  'a search update': searchChange('search-update', 'edges_failed'),
  'clearing removed days from search': searchChange('search-clear-removed', 'retained_prune_guarded'),
  'a search rebuild': searchChange('search-rebuild', 'damaged'),
  'one step tried again': retryChange({ retry_unit: 'u1', day: '20261120', reason: 'analysis_failed' },
    [409, { status: 'held', message: 'still on hold' }, 'still on hold']),
  'one day processed again': retryChange({ day: '20261120', reason: 'thinking_unavailable', count: 2 },
    [400, { status: 'error', reason_code: 'reprocess_past_only', error: 'only past days' }, 'only past days'], TOOK.day),
};

const unconfirmedText = context => messageOf(context, 'journal.window.shared.write.unconfirmed');
const notSentText = context => messageOf(context, 'journal.window.shared.write.not.sent');
// The page's own question before a change is always answered yes here. Whether
// one that may be done already goes again is answered no.
function answerQuestions(change) {
  const again = messageOf(change.context, 'journal.window.shared.write.again.question');
  change.asked = [];
  change.context.window.SolQuestion.ask = async ({ message }) => {
    change.asked.push(message);
    return message === again ? null : true;
  };
  change.press = () => {
    const button = change.control();
    if (button.onclick) button.onclick();
    else button.dispatchEvent(domEvent('click', true));
    return settled();
  };
  // Focus stays on it and it takes presses again.
  change.usable = () => {
    const button = change.control();
    return !button.disabled && button.getAttribute('aria-disabled') !== 'true' && button.getAttribute('aria-busy') !== 'true';
  };
  return change;
}

for (const [name, make] of Object.entries({ ...SHOWN_CHANGES, ...UNSHOWN_CHANGES })) {
  const shown = name in SHOWN_CHANGES;
  test(`${name}: a normal answer is one request and says it is done`, async () => {
    const change = answerQuestions(make());
    await change.press();
    assert.strictEqual(change.journal.writes.length, 1);
    assert.ok(change.done(), change.said());
  });

  for (const mode of ['commit-500', 'commit-cut', 'commit-gone']) {
    test(`${name}: ${mode} ${shown ? 'is seen to be done' : 'is left open, not called failed'}, with one request`, async () => {
      const change = answerQuestions(make());
      change.journal.mode = mode;
      await change.press();
      assert.deepStrictEqual([change.journal.writes.length, change.journal.commits], [1, 1]);
      if (shown) assert.ok(change.done(), change.said());
      else assert.strictEqual(change.said(), unconfirmedText(change.context));
      assert.ok(change.usable());
    });
  }

  test(`${name}: with no answer and no change the page says it can't tell, and asks before another`, async () => {
    const change = answerQuestions(make());
    change.journal.mode = 'gone';
    await change.press();
    assert.strictEqual(change.said(), unconfirmedText(change.context));
    assert.strictEqual(change.journal.writes.length, 1);
    assert.ok(change.usable());
    change.journal.mode = 'ok';
    await change.press();
    // Setting the same value again is harmless, so only that goes unasked.
    const repeatable = [allowOlderChange, pauseOlderChange, folderPrivacyChange].includes(make);
    assert.strictEqual(change.journal.writes.length, repeatable ? 2 : 1);
    if (!repeatable) {
      assert.strictEqual(change.asked[change.asked.length - 1], messageOf(change.context, 'journal.window.shared.write.again.question'));
      assert.ok(change.usable());
    }
  });

  test(`${name}: two presses send one request, and the button keeps focus while it is out`, async () => {
    const change = answerQuestions(make());
    change.journal.mode = 'hold';
    const button = change.control();
    button.focus();
    await change.press();
    await change.press();
    assert.strictEqual(change.journal.writes.length, 1);
    assert.strictEqual(button.disabled, false);
    assert.strictEqual(button.getAttribute('aria-busy'), 'true');
    assert.ok(change.doc.activeElement === button);
    change.journal.waiting.shift()();
    await settled();
    assert.strictEqual(change.journal.writes.length, 1);
    assert.ok(change.done(), change.said());
  });

  test(`${name}: a removed device is told so, not that the change is unknown`, async () => {
    const change = answerQuestions(make());
    change.journal.mode = 'denied';
    const label = change.control().textContent;
    await change.press();
    assert.strictEqual(change.said(), 'this device was removed');
    assert.ok(change.journal.writes[0]);
    assert.notStrictEqual(change.context.window.location.href, '/');
    assert.ok(change.usable());
    assert.strictEqual(change.control().textContent, label);
  });

  const refusals = make().refusals;
  if (refusals.length) {
    test(`${name}: a refusal says so at once, without the wording for a lost answer`, async () => {
      for (const [index, [status, body, said]] of refusals.entries()) {
        const change = answerQuestions(make());
        change.journal.mode = 'refused';
        change.journal.refusal = [status, body];
        await change.press();
        assert.strictEqual(change.said(), said, String(index));
        assert.strictEqual(change.journal.writes.length, 1);
        assert.ok(change.usable());
      }
    });
  }
}

test('a refusal because it was done already elsewhere is shown as done', async () => {
  const change = answerQuestions(INTEGRITY_CHANGES['listing a facet']());
  change.journal.commits = 1;
  change.journal.mode = 'refused';
  change.journal.refusal = [409, { status: 'error', reason_code: 'already_declared', error: 'english only' }];
  await change.press();
  assert.ok(change.done(), change.said());
  assert.strictEqual(change.journal.writes.length, 1);
});

test('a conflict after a damaged original may have moved is not called failed', async () => {
  const change = answerQuestions(INTEGRITY_CHANGES['moving a damaged original to trash']());
  change.journal.mode = 'refused';
  change.journal.refusal = [409, { status: 'error', reason_code: 'conflict', error: 'english only' }];
  await change.press();
  assert.strictEqual(change.said(), unconfirmedText(change.context));
});

test('a 200 that says nothing of the change is not success', async () => {
  for (const make of [INTEGRITY_CHANGES['a check'], ...Object.values(UNSHOWN_CHANGES), brainCheckChange]) {
    const change = answerQuestions(make());
    change.journal.success = {};
    await change.press();
    assert.strictEqual(change.said(), unconfirmedText(change.context));
    assert.ok(change.usable());
  }
});

test('a check of thinking that did not start says so, and shows what the journal knows', async () => {
  const change = answerQuestions(brainCheckChange());
  change.journal.success = { ok: false, error: 'check_not_started', brain: { state: 'blocked', headline: 'still waiting', evidence: { observed_at: 'first' }, action: { label: 'check again', refresh: true } } };
  await change.press();
  assert.strictEqual(change.said(), messageOf(change.context, 'journal.window.shared.write.not.sent'));
  assert.strictEqual(change.known().headline, 'still waiting');
  assert.ok(change.usable());
});

test('a long check keeps its progress for as long as it may run, and its late answer is still drawn', async () => {
  const change = answerQuestions(INTEGRITY_CHANGES['a check of the originals']());
  const { context } = change;
  const clock = manualClock();
  context.Date = class extends Date { static now() { return 1800000000000 + clock.now(); } };
  Object.assign(context.window, { setTimeout: clock.setTimeout, clearTimeout: clock.clearTimeout });
  const after = async (ms) => {
    for (let left = ms; left > 0; left -= 5000) {
      clock.advance(5000);
      await settled();
    }
  };
  change.journal.mode = 'hold';
  change.press();
  await after(290000);
  assert.strictEqual(change.control().getAttribute('aria-busy'), 'true');
  assert.strictEqual(change.said(), '');
  await after(20000);
  assert.strictEqual(change.said(), unconfirmedText(context));
  assert.ok(change.usable());
  change.journal.waiting.shift()();
  await settled();
  assert.strictEqual(context.state.integrity.checksums.verified_at_ms, 1500);
  assert.strictEqual(change.journal.writes.length, 1);
});

test('try all stops at the first request nobody answered, and says what was saved and what is not known', async () => {
  const env = createSetAsideEnvironment(retryAllWork(['u1', 'u2', 'u3']));
  env.setRespond(async (route, body) => {
    if (body.unit === 'u2') throw new Error('no answer');
    return { ok: true, json: async () => TOOK.retry };
  });
  env.render();
  env.retry.open.onclick();
  await env.retry.go.onclick();
  assert.deepStrictEqual(env.fetches.map(call => call.body.unit), ['u1', 'u2']);
  const result = env.retry.result.textContent;
  assert.ok(result.includes('1') && result.includes('3') && result.endsWith(`${unconfirmedText(env.context)} ${notSentText(env.context)}`), result);
  const row = env.doc.querySelectorAll('.held-work-row').find(item => item.dataset.key === 'unit:u2');
  assert.strictEqual(row.querySelector('[data-retry-feedback]').textContent, unconfirmedText(env.context));
  assert.strictEqual(env.reloads.length, 1);
  assert.strictEqual(env.retry.confirm.hidden, true);
  assert.strictEqual(env.context.window.SolFocus.isBusy(env.retry.open), false);
});

test('a second press on a day with several steps sends none of them again', async () => {
  const env = createSetAsideEnvironment();
  env.context.state.work.inventory.holds = ['u1', 'u2'].map(unit => ({ retry_unit: unit, day: '20261120', reason: 'analysis_failed' }));
  env.render();
  let release;
  env.setRespond(async (route, body) => {
    if (body.unit === 'u2') await new Promise(resolve => { release = resolve; });
    return { ok: true, json: async () => TOOK.retry };
  });
  const button = env.doc.querySelector('.held-work-row button');
  button.onclick();
  await settled();
  button.onclick();
  await settled();
  release();
  await settled();
  assert.deepStrictEqual(env.fetches.map(call => call.body.unit), ['u1', 'u2']);
  assert.strictEqual(env.reloads.length, 1);
});

test('the same receipt read again leaves the integrity card as the owner has it', () => {
  const env = createIntegrityEnvironment();
  const draw = (extra = {}) => {
    env.context.r = { state: 'needs_attention', checked_at_ms: 1000, findings: [missingFinding()],
      older_missing_originals: [missingFinding({ kind: undefined, path: 'chronicle/older.flac' })], ...extra };
    vm.runInContext('renderIntegrityCard(r, null)', env.context);
  };
  draw();
  const older = env.older.querySelector('details');
  older.open = true;
  const button = env.findings.querySelector('[data-integrity-action="record-missing"]');
  button.focus();
  draw();
  assert.ok(env.older.querySelector('details') === older && older.open);
  assert.ok(env.doc.activeElement === button && button.isConnected);
  draw({ checked_at_ms: 2000, findings: [] });
  assert.ok(env.findings.querySelector('[data-integrity-action="record-missing"]') === null);
});

// ========== Reads that got no answer ==========

test('a missed backup read keeps the last status; after three minutes the page says it does not know', async () => {
  const env = createBackupEnvironment();
  await env.read(backupSnapshot(successfulBackup));
  const text = env.summary.textContent;
  const rows = env.facts.querySelectorAll('dd').length;
  env.state.backupConfigured = true;
  await env.read(await shells.get(env.context).missed());
  assert.strictEqual(env.summary.textContent, text);
  assert.strictEqual(env.state.backupView.tone, 'neutral');
  env.clock.now += 180000;
  await env.read(await shells.get(env.context).missed());
  assert.strictEqual(env.state.backupView.tone, 'unavailable');
  assert.strictEqual(env.facts.querySelectorAll('dd').length, rows, 'dated facts stay');
  assert.strictEqual(env.state.backupConfigured, true, 'a failed read does not turn backup off');
});

const PACK_DOWNLOADING = { applicable: true, visible: true, schema_version: 1, overall_tone: 'neutral', items: [{ tag: 'te', autonym: 'te',
  state: 'downloading', usable_now: false, update_status: 'none', tone: 'neutral', waiting_count: 0, bytes_received: 1, bytes_total: 2,
  total_bytes_complete: true, next_action: 'open_status' }] };
const OCR_DOWNLOADING = { applicable: true, visible: true, pack_id: 'hi', language_tag: 'hi', state: 'downloading', tone: 'neutral',
  bytes_received: 1, bytes_total: 2 };

test('a missed read of speech setup, speech packs or the reading pack keeps what is drawn', async () => {
  const env = createSpeechEnvironment();
  const kinds = [
    ['loadSpeechSetup()', { state: 'downloading', tone: 'neutral', bytes_received: 1000, bytes_total: 5000, cause: null, recovery_representable: true, command: null },
      () => env.speechSetup.getAttribute('data-state'), 'downloading', 'unavailable'],
    ['loadSpeechPacks()', PACK_DOWNLOADING,
      () => env.doc.getElementById('speechPacksStatus').querySelectorAll('progress').length, 1, 0],
    ['loadOcrPackHealth()', OCR_DOWNLOADING,
      () => env.doc.getElementById('ocrPackHealthStatus').querySelectorAll('progress').length, 1, 0],
  ];
  const start = 1800000000000;
  let now = start;
  env.context.Date = class extends Date { static now() { return now; } };
  for (const [load, payload, shown, kept, given] of kinds) {
    now = start;
    env.context.getJson = async () => ({ applicable: true, visible: true, ...payload });
    await vm.runInContext(load, env.context);
    assert.strictEqual(shown(), kept);
    const missed = await shells.get(env.context).missed();
    env.context.getJson = async () => { throw missed; };
    await vm.runInContext(load, env.context);
    assert.strictEqual(shown(), kept, load);
    // The page's own ten seconds are a missed read too.
    env.context.getJson = () => new Promise(() => {});
    vm.runInContext(load, env.context);
    env.timers.filter(timer => timer.active && timer.delay === 10000).pop().fn();
    assert.strictEqual(shown(), kept, load);
    now = start + 180000;
    env.context.getJson = async () => { throw missed; };
    await vm.runInContext(load, env.context);
    assert.strictEqual(shown(), given, load);
  }
});

test('a failed read never ends the poll that follows a download', async () => {
  for (const [load, payload] of [['loadSpeechPacks()', PACK_DOWNLOADING], ['loadOcrPackHealth()', OCR_DOWNLOADING]]) {
    const env = createSpeechEnvironment();
    const shell = shells.get(env.context);
    const armed = new Map();
    let id = 0;
    Object.assign(env.context, { setInterval: (fn) => { armed.set(id += 1, fn); return id; }, clearInterval: (timer) => armed.delete(timer) });
    env.context.getJson = async () => payload;
    await vm.runInContext(load, env.context);
    assert.strictEqual(armed.size, 1);
    for (const error of [await shell.missed(), await shell.failed()]) {
      env.context.getJson = async () => { throw error; };
      await vm.runInContext(load, env.context);
      assert.strictEqual(armed.size, 1, load);
    }
    // It asks nothing while the link is known to be lost.
    let reads = 0;
    env.context.getJson = async () => { reads += 1; return { applicable: false, visible: false }; };
    await shell.link(false);
    Array.from(armed.values()).forEach(fn => fn());
    assert.strictEqual(reads, 0);
    await shell.link(true);
    Array.from(armed.values()).forEach(fn => fn());
    await settled();
    assert.strictEqual(reads, 1);
    assert.strictEqual(armed.size, 0, 'an answer without a download ends it');
  }
});

test('a missed read keeps the local programs and the media line; an error is said beside the list', async () => {
  const { doc, context } = createEnvironment();
  const section = doc.createElement('section'); section.id = 'localPrograms';
  const rows = doc.createElement('div'); rows.setAttribute('data-local-programs', '');
  const brain = doc.createElement('section'); brain.id = 'brain';
  section.appendChild(rows); doc.body.append(section, brain);
  context.healthInfoReady = Promise.resolve(); context.state.localProgramsAvailable = true;
  const source = loadHealthSource();
  vm.runInContext(sourceBlock(source, 'async function loadLocalPrograms()', 'function refreshStatusReads()')
    + sourceBlock(source, 'function renderMediaBacklog(', 'function renderWorkProgress('), context);
  const shell = shells.get(context);
  const load = async (answer) => {
    context.window.apiJson = answer;
    await vm.runInContext('Promise.all([loadLocalPrograms(), loadMediaBacklog()])', context);
  };
  const missed = await shell.missed();
  const failed = await shell.failed();
  await load(async (url) => (url.endsWith('local-programs')
    ? { items: [{ program: 'editor', count: 2, last_seen: 1770000000 }] } : { segment_backlog: { not_sensed: 3 } }));
  const list = rows.textContent;
  const line = () => doc.getElementById('mediaBacklogLine');
  const media = line().textContent;
  await load(async () => { throw missed; });
  assert.strictEqual(rows.textContent, list);
  assert.strictEqual(line().textContent, media);
  await load(async () => { throw failed; });
  await load(async () => { throw failed; });
  assert.strictEqual(rows.textContent, list + messageOf(context, 'journal.window.health.visible.text.this.list.could.not.be.read'), 'said once, after the list');
  assert.strictEqual(line().dataset.state, 'error');
});

test('a change is not looked for in a read that was out before it', async () => {
  for (const [make, url] of [[allowOlderChange, STATE_READ], [INTEGRITY_CHANGES['listing a facet'], STATE_READ],
    [brainCheckChange, '/app/health/api/info']]) {
    const change = answerQuestions(make());
    change.journal.holdRead = true;
    vm.runInContext(url === STATE_READ ? 'loadHealthState()' : 'loadHealthInfo()', change.context);
    await settled();
    change.journal.mode = 'commit-500';
    await Promise.race([change.press(), new Promise(resolve => setTimeout(resolve, 1000))]);
    assert.ok(change.done(), change.said());
    change.journal.waiting.shift()();
  }
});

// ========== The whole page ==========

const pageMarkup = fs.readFileSync(path.join(crateDir, 'assets/workspace.html'), 'utf8')
  // The journal puts this card in where its folder can be private.
  .replace('{{STORAGE_PRIVACY}}', `<section id="storagePrivacy" hidden><p data-storage-privacy-message></p>
    <button type="button" data-storage-privacy-consent></button><p data-storage-privacy-result hidden></p></section>`)
  .replace(/<!--[\s\S]*?-->|<style[\s\S]*?<\/style>|<script[\s\S]*?<\/script>|<link[^>]*>/g, '');
const VOID_TAGS = new Set(['br', 'hr', 'img', 'input', 'path', 'circle', 'line', 'rect', 'polyline']);

// The view's own markup, as elements of this suite's DOM.
function addMarkup(doc, parent, html) {
  let at = parent;
  for (const [, close, tag, attributes, slash, text] of html.matchAll(/<(\/?)([\w-]+)((?:\s+[\w:-]+(?:="[^"]*")?)*)\s*(\/?)>|([^<]+)/g)) {
    if (text !== undefined) {
      if (text.trim()) at.appendChild(doc.createTextNode(text.trim()));
    } else if (close) at = at.parentElement;
    else {
      const el = doc.createElement(tag);
      for (const [, name, value = ''] of attributes.matchAll(/([\w:-]+)(?:="([^"]*)")?/g)) el.setAttribute(name, value);
      at.appendChild(el);
      if (!slash && !VOID_TAGS.has(tag)) at = el;
    }
  }
}

const pageScripts = [
  '../solstone-core-convey-shell/assets/static/relative-time.js',
  '../solstone-core-convey-shell/assets/static/date_format.js',
  '../solstone-core-backup-web/assets/backup-status.js',
].map(file => new vm.Script(fs.readFileSync(path.resolve(crateDir, file), 'utf8'), { filename: path.basename(file) }));
// With the page's own state and reads, which only its script can reach.
const pageScript = new vm.Script(loadHealthSource().replace(/initHealth\(\);\s*\}\s*\}\);\s*$/, 'window.pageState = state; window.pageReading = reading; window.pageGlance = () => { const chosen = selectGlanceSentence(state, Date.now()); return [chosen?.key, chosen?.action ? ` ${chosen.action.label} →` : formatGlanceSentence(chosen)]; };\ninitHealth();\n}\n});'), { filename: 'health.js' });

// What thinking reports every few seconds while it runs nothing.
const IDLE_THINKING = { event: 'status', running_uses: 0, uses: [] };

const PAGE_READS = {
  '/app/health/api/info': { hostname: 'local', local_tcp_programs: true, host_capabilities: { desktop_capture: true },
    brain: { state: 'ready', headline: 'thinking is ready' } },
  '/app/health/api/state': {
    storage_privacy: { private: true, consented: false, filesystem_type: 'ext4', message: 'private' },
    // A pass done as the page opens, and the next one a day later.
    work: { inventory: { days_inspected: 1, days_total: 1, complete: true, bands: [], unreadable: [], holds: [], as_of_ms: 1800000000000, next_pass_ms: 1800086400000 },
      error: null, retry_records: [], retry_errors: [], history_confirmed: true, confirmation_available: false },
    search_index: { state: 'ok', text: '' }, journal_disk: null,
    backlog: { verdict: 'caught up', not_yet: null, pending_days: 0, freshness: { state: 'fresh', generated_at: '2027-01-15T00:00:00Z' }, stuck_rows: [] },
    integrity: { state: 'ok', checked_at_ms: 1000, scope_kind: 'routine', full_coverage_complete: true, days_checked: 1, days_total: 1,
      days_unreadable: 0, incomplete: false, findings: [], older_missing_originals: [] },
    agent_errors: { items: [], ok: true, count: 0, label: 'errors today' },
  },
  '/app/health/api/local-programs': { items: [] },
  '/app/health/api/media-backlog': { segment_backlog: { not_sensed: 3 } },
  '/app/health/api/speech-setup': { applicable: false, visible: false },
  '/app/health/api/speech-packs': { applicable: false, visible: false },
  '/app/health/api/ocr-packs': { applicable: false, visible: false },
  '/app/network/api/clients': { clients: [] },
};

async function openHealth(reads = {}, { hash = '', arrival = null, place = null } = {}) {
  const doc = new Document();
  doc.hidden = false;
  const markup = doc.createElement('main');
  doc.body.appendChild(markup);
  addMarkup(doc, markup, pageMarkup);
  const clock = manualClock();
  class PageDate extends Date {
    constructor(...args) { super(...(args.length ? args : [PageDate.now()])); }
    static now() { return 1800000000000 + clock.now(); }
  }
  const repeat = (fn, ms) => {
    const entry = { id: null };
    const next = () => { entry.id = clock.setTimeout(() => { next(); fn(); }, ms); };
    next();
    return entry;
  };
  const answers = { ...PAGE_READS, ...reads };
  const asked = [];
  let up = true;
  const live = { event: null, connection: null };
  const heard = new Map();
  const timers = {
    setTimeout: clock.setTimeout, clearTimeout: clock.clearTimeout,
    setInterval: repeat, clearInterval: (entry) => { if (entry) clock.clearTimeout(entry.id); },
  };
  const window = {
    ...timers,
    location: { href: `http://journal.test/app/health/${hash}`, origin: 'http://journal.test', pathname: '/app/health/', hash, search: '' },
    solRouter: { arrival: () => arrival },
    solPlaces: { arriving: () => place, drew() {} },
    createViewReady: () => () => {},
    addEventListener: (type, fn) => heard.set(type, [...(heard.get(type) || []), fn]),
    AppServices: { escapeHtml: String },
    requestAnimationFrame: (fn) => fn(),
    SurfaceState: { error: () => '' },
    appEvents: {
      listen(tract, fn) { live.event = fn; return () => { live.event = null; }; },
      onConnectionState(fn) {
        live.connection = fn;
        fn({ connected: false, state: 'connecting' });
        return () => { live.connection = null; };
      },
    },
  };
  const context = vm.createContext({
    ...timers, window, document: doc, Date: PageDate, console: { log() {}, warn() {}, error() {} },
    CustomEvent: class { constructor(type, init) { this.type = type; this.detail = init?.detail; } },
    CSS: { escape: String }, requestAnimationFrame: (fn) => fn(),
    async fetch(url, { signal, ...options } = {}) {
      const route = String(url).split('?')[0];
      asked.push(route);
      if (!up) throw new Error('no answer');
      const given = answers[route];
      const answer = await Promise.race([typeof given === 'function' ? given(options) : given,
        new Promise((_, stop) => signal?.addEventListener('abort', () => stop(signal.reason)))]);
      if (answer instanceof Response) return answer;
      if (typeof answer === 'number') return new Response(JSON.stringify({ status: 'error', error: 'unreadable' }), { status: answer });
      return new Response(JSON.stringify(answer ?? {}), { status: 200 });
    },
  });
  loadWindowCatalog(context);
  loadShell(context);
  pageScripts.forEach(script => script.runInContext(context));
  pageScript.runInContext(context);
  window.SolViews.mount('health');
  await settled();
  const shell = shells.get(context);
  const page = {
    doc, context, clock, answers, asked, shell, live, state: window.pageState,
    // The owner opens another view, and then this one again.
    leave() { window.SolViews.dispose(); },
    async comeBack() {
      markup.replaceChildren();
      addMarkup(doc, markup, pageMarkup);
      await window.SolViews.mount('health');
      live.connection({ connected: true, state: 'connected' });
      await settled();
    },
    // The headline's key, once the page has drawn it. Of a sentence with a link,
    // this suite's DOM keeps the link.
    glance() {
      const [key, text] = window.pageGlance();
      const drawn = page.el('#healthGlanceSentence').textContent;
      return drawn === text ? key : `${key}, and the page still says: ${drawn}`;
    },
    reading: window.pageReading,
    el: (selector) => doc.querySelector(selector),
    count: (route) => asked.filter(item => item === route).length,
    say: (tract, message) => live.event({ tract, ...message }),
    async advance(ms) {
      for (let left = ms; left > 0; left -= 1000) {
        clock.advance(Math.min(left, 1000));
        await settled();
      }
    },
    async link(value, stream = value ? 'connected' : 'disconnected') {
      up = value;
      // The journal answers a question before its stream is open again.
      if (value) await shell.link(true);
      live.connection({ connected: value, state: stream });
      if (!value) await shell.link(false);
      await settled();
    },
    async show(visible) {
      doc.hidden = !visible;
      doc.dispatchEvent({ type: 'visibilitychange' });
      await settled();
    },
    // The cover comes down over the page, and goes up for the same owner.
    async lock(covered) {
      window.solDashboardLock = { covered, pinNeeded: covered };
      const types = covered ? ['sol-dashboard-lock-engaged', 'sol-dashboard-pin-needed'] : ['sol-dashboard-unlocked'];
      types.forEach(type => (heard.get(type) || []).forEach(fn => fn({ type })));
      if (covered) window.SolWrites.lock();
      await settled();
    },
    // The journal stops answering before the page knows.
    silence(value) { up = !value; shell.answers = !value; },
  };
  live.connection({ connected: true, state: 'connected' });
  await settled();
  return page;
}

test('leaving ends every timer, listener and read of the view, and a late answer draws nothing', async () => {
  const page = await openHealth({ [BACKUP_READ]: okBackup() });
  sayRunning(page);
  let answer;
  page.answers['/app/network/api/clients'] = () => new Promise(resolve => { answer = resolve; });
  await page.advance(61000);
  assert.ok(answer, 'a read is out as the owner leaves');
  const { ctx } = page.context.window.SolViews.current();
  const drawn = page.doc.body.textContent;
  let leaving = 0;
  page.doc.addEventListener('health:leaving', () => { leaving += 1; });
  page.leave();
  assert.strictEqual(leaving, 1, 'the shell is told while its block is still here');
  const { listeners, timeouts, intervals, observers } = ctx.held();
  assert.deepStrictEqual({ listeners, timeouts, intervals, observers }, { listeners: 0, timeouts: 0, intervals: 0, observers: 0 });
  assert.deepStrictEqual([page.live.event, page.live.connection], [null, null]);
  const asked = page.asked.length;
  answer({ clients: [{ name: 'late', fingerprint: 'late' }] });
  await page.advance(200000);
  await page.show(false);
  await page.show(true);
  assert.strictEqual(page.asked.length, asked, 'nothing is asked for any more');
  assert.strictEqual(page.doc.body.textContent, drawn);
});

test('a second visit reads afresh and polls no more often than the first', async () => {
  const page = await openHealth({ [BACKUP_READ]: okBackup() });
  const reads = async () => {
    const from = page.asked.length;
    await page.advance(181000);
    return page.asked.slice(from).sort();
  };
  const first = await reads();
  assert.ok(first.length > 0);
  page.leave();
  page.answers['/app/health/api/state'] = { ...PAGE_READS['/app/health/api/state'], agent_errors: { items: [], ok: true, count: 3, label: 'errors today' } };
  const before = page.count('/app/health/api/state');
  await page.comeBack();
  assert.strictEqual(page.count('/app/health/api/state'), before + 1, 'the state is read again, once');
  assert.deepStrictEqual(await reads(), first);
  assert.strictEqual(page.context.window.pageReading('state').agent_errors.count, 3, 'and nothing from the first visit is kept');
});

test('a link to a part of the page is followed once the shell has placed the page, and a way back is not', async () => {
  for (const [arrival, followed] of [['push', true], [null, true], ['pop', undefined]]) {
    for (const id of ['backlogVerdict', 'integrity', 'backup']) {
      const page = await openHealth({ [BACKUP_READ]: okBackup() }, { hash: `#${id}`, arrival });
      page.el(`#${id}`).scrolledIntoView = undefined;
      await page.advance(1000);
      assert.strictEqual(page.el(`#${id}`).scrolledIntoView, followed, `${id}, ${arrival}`);
      assert.strictEqual(page.el('#healthSystemDetails').dataset.read, 'true', 'the shell can tell when it comes later');
    }
  }
});

test('back from the menu or by the return button, the page is as it was left, and its address does not move it', async () => {
  const holds = Array.from({ length: 75 }, (_, i) => ({ day: String(20260101 + i), reason: 'spending_confirmation', count: 1 }));
  const reads = { [BACKUP_READ]: okBackup(), '/app/health/api/state': { ...PAGE_READS['/app/health/api/state'],
    work: { ...PAGE_READS['/app/health/api/state'].work, inventory: { ...PAGE_READS['/app/health/api/state'].work.inventory, holds } } } };
  const keys = (page) => page.doc.querySelectorAll('.held-work-row').map(row => row.dataset.key);
  const page = await openHealth(reads, { hash: '#processingHolds', arrival: 'push' });
  await page.advance(1000);
  assert.strictEqual(page.el('#processingHolds').scrolledIntoView, true, 'a link leads to it');
  const first = keys(page);
  page.el('[data-held-list="work"] [data-held-next]').onclick();
  page.el('#technicalDetails').open = true;
  page.el('#logLevelFilter').value = 'error';
  page.el('#logLevelFilter').dispatchEvent({ type: 'change' });
  const shown = keys(page);
  assert.ok(shown.length === 30, 'the second page');
  page.doc.querySelectorAll('.held-work-row').forEach(row => assert.strictEqual(row.dataset.place, `held:${row.dataset.key}`));
  const { state: place } = JSON.parse(JSON.stringify(page.context.window.SolViews.current().ctx.kept.save()));

  const back = await openHealth(reads, { hash: '#processingHolds', arrival: 'push', place });
  await back.advance(1000);
  assert.deepStrictEqual(keys(back), shown);
  assert.deepStrictEqual(['[data-held-list="work"]', '#technicalDetails'].map(fold => Boolean(back.el(fold).open)), [true, true]);
  assert.strictEqual(back.el('#logLevelFilter').value, 'error');
  assert.strictEqual(back.state.logLevelFilter, 'error');
  assert.ok(!back.el('#processingHolds').scrolledIntoView, 'the shell puts it where it was');
  assert.deepStrictEqual(JSON.parse(JSON.stringify(back.context.window.SolViews.current().ctx.kept.save())).state, place, 'and it can be left again');

  // The list is drawn before the work in it is read, with nothing in it.
  let answer = null;
  const late = new Promise((resolve) => { answer = () => resolve(reads['/app/health/api/state']); });
  const slow = await openHealth({ ...reads, '/app/health/api/state': () => late }, { hash: '#processingHolds', arrival: 'push', place });
  await slow.advance(1000);
  assert.deepStrictEqual(keys(slow), []);
  assert.deepStrictEqual({ ...slow.context.window.SolViews.current().ctx.kept.save().state.heldPages }, place.heldPages);
  answer();
  await slow.advance(1000);
  assert.deepStrictEqual(keys(slow), shown);

  // Once it is all read, a list with no second page any more is on its first, also when it grows again.
  for (const [length, drawn] of [[75, shown], [20, first.slice(0, 20)], [75, first]]) {
    slow.state.work.inventory.holds = holds.slice(0, length);
    slow.say('supervisor', { event: 'status', services: [{ name: 'cortex' }], held: [], queues: {} });
    assert.strictEqual(slow.state.heldWorkCurrent, true);
    assert.deepStrictEqual(keys(slow), drawn, `${length} of them`);
  }
});

test('coming back, technical details the owner had closed stay closed, whatever the address names', async () => {
  for (const hash of ['#healthSystemDetails', '#localPrograms', '#serviceLogs']) {
    const open = async (options) => {
      const page = await openHealth({}, { hash, arrival: 'push', ...options });
      await page.advance(1000);
      // The shell says where the version is: in its usual place.
      page.el('#healthVersionNotice').dataset.placed = 'true';
      page.doc.dispatchEvent({ type: 'health:version-placed' });
      return page;
    };
    assert.ok((await open({ arrival: 'pop' })).el('#technicalDetails').open, `a back to ${hash} opens them when no place is left of it`);
    const link = await open();
    assert.ok(link.el('#technicalDetails').open, `a link to ${hash} opens them`);
    link.el('#technicalDetails').open = false;
    const { state: place } = JSON.parse(JSON.stringify(link.context.window.SolViews.current().ctx.kept.save()));
    assert.ok(!(await open({ place })).el('#technicalDetails').open, hash);
  }
});

test('the link to where the page is goes there again, and stays with the page', async () => {
  const page = await openHealth({ [BACKUP_READ]: okBackup() }, { hash: '#integrity', arrival: 'push' });
  await page.advance(1000);
  const link = page.doc.createElement('a');
  page.el('#healthGlanceSentence').appendChild(link);
  const press = (href) => {
    link.href = `http://journal.test/app/health/${href}`;
    link.setAttribute('href', link.href);
    page.el('#integrity').scrolledIntoView = false;
    const event = domEvent('click', true);
    link.dispatchEvent(event);
    return [Boolean(event.defaultPrevented), page.el('#integrity').scrolledIntoView];
  };
  assert.deepStrictEqual(press('#integrity'), [true, true]);
  assert.deepStrictEqual(press('#backup'), [false, false], 'another part is the browser\'s');
});

test('a choice still on its way from the last visit is read again when its answer comes', async () => {
  const state = { ...PAGE_READS['/app/health/api/state'], storage_privacy: { private: false, consented: false, filesystem_type: 'exfat', message: 'open' } };
  let release;
  const page = await openHealth({ [BACKUP_READ]: okBackup(), '/app/health/api/state': state,
    '/app/health/api/storage-privacy/consent': () => new Promise(resolve => { release = resolve; }) });
  const consent = () => page.el('#storagePrivacy [data-storage-privacy-consent]').onclick();
  consent();
  await settled();
  page.leave();
  await page.comeBack();
  const pressed = consent();
  await settled();
  page.answers['/app/health/api/state'] = { ...state, storage_privacy: { ...state.storage_privacy, consented: true } };
  release({ ...state.storage_privacy, consented: true, message: 'open' });
  await pressed;
  assert.strictEqual(page.el('#storagePrivacy [data-storage-privacy-consent]').hidden, true);
  assert.strictEqual(page.asked.filter(route => route.endsWith('/consent')).length, 1);
});

test('leaving while all the set-aside work is being tried says how many were not sent', async () => {
  const state = PAGE_READS['/app/health/api/state'];
  const { inventory, ...work } = retryAllWork(['u1', 'u2', 'u3']);
  const page = await openHealth({ [BACKUP_READ]: okBackup(), '/app/health/api/retry-work': () => new Promise(() => {}),
    '/app/health/api/state': { ...state, work: { ...state.work, ...work, inventory: { ...state.work.inventory, ...inventory } } } });
  const notices = [];
  page.context.window.AppServices.notifications = { show: (notice) => notices.push(notice) };
  page.el('#processingHolds [data-held-retry-all-open]').onclick();
  page.el('#processingHolds [data-held-retry-all-confirm-button]').onclick();
  await settled();
  assert.strictEqual(page.count('/app/health/api/retry-work'), 1);
  page.leave();
  assert.deepStrictEqual(notices.map(({ message, action }) => [/\d+/.exec(message)[0], action]), [['2', '/app/health/#processingHolds']]);
});

test('trying all the set-aside work ends with the view, after the one already sent', async () => {
  const env = createSetAsideEnvironment(retryAllWork(['u1', 'u2', 'u3']));
  let release;
  env.setRespond(async () => {
    await new Promise(resolve => { release = resolve; });
    return { ok: true, json: async () => TOOK.retry };
  });
  env.render();
  env.retry.open.onclick();
  env.retry.go.onclick();
  await flush();
  assert.strictEqual(env.fetches.length, 1);
  env.context.window.SolViews.dispose();
  release();
  for (let i = 0; i < 10; i += 1) await flush();
  assert.deepStrictEqual(env.fetches.map(f => f.body.unit), ['u1']);
  assert.deepStrictEqual(env.reloads, []);
});

const BACKUP_READ = '/app/backup/status';
const okBackup = () => served(backupSnapshot(successfulBackup));
// Everything the live stream can draw, as the journal reports it.
function sayRunning(page) {
  page.say('supervisor', { event: 'status', services: [{ name: 'cortex' }, { name: 'observe' }], crashed: [],
    tasks: [{ name: 'one' }, { name: 'two' }], queues: { daily: 3 }, schedules: [], stale_heartbeats: [] });
  page.say('cortex', { event: 'start', use_id: 'use-1', name: 'flow', provider: 'local', ts: 1800000000000 + page.clock.now() });
  page.say('cortex', { event: 'status', running_uses: 1, uses: [{ use_id: 'use-1', name: 'flow', provider: 'local', elapsed_seconds: 5 }] });
  page.say('importer', { event: 'started', import_id: 'import-1', stage: 'transcribing' });
  page.say('observe', { event: 'status', stream: 'desk', mode: 'screencast', audio: { threshold_hits: 7 } });
  page.say('think', { event: 'status', mode: 'daily', day: '20261120', current_agents: ['flow'] });
}

const liveCards = (page) => ({
  runs: page.el('#cortexSection').classList.contains('hidden') ? 0 : page.el('#cortexGrid').children.length,
  imports: page.el('#importerSection').classList.contains('hidden') ? 0 : page.el('#importerGrid').children.length,
  thinking: !page.el('#thinkCard').classList.contains('hidden'),
  devices: page.el('#clientsGrid').children.length,
  services: page.el('#serviceDots').children.length,
});
const allCards = { runs: 1, imports: 1, thinking: true, devices: 1, services: 2 };

test('a link lost for a moment keeps what live updates drew, and none of it reads as current', async () => {
  const page = await openHealth({ [BACKUP_READ]: okBackup() });
  sayRunning(page);
  await settled();
  assert.deepStrictEqual(liveCards(page), allCards);
  assert.strictEqual(page.doc.querySelectorAll('#serviceDots .active').length, 2);
  const tasks = page.el('#tasksValue').textContent;
  assert.ok(tasks.includes('2'), tasks);

  await page.link(false);
  const unavailable = messageOf(page.context, 'journal.window.health.status.unavailable');
  assert.deepStrictEqual(liveCards(page), allCards, 'nothing is taken away');
  assert.strictEqual(page.el('#tasksValue').textContent, unavailable);
  assert.strictEqual(page.el('#queuesValue').textContent, unavailable);
  assert.strictEqual(page.el('#schedulesValue').textContent, unavailable, 'an empty list too');
  assert.strictEqual(page.doc.querySelectorAll('#serviceDots .active').length, 0, 'no service is shown running');
  assert.strictEqual(page.el('#healthValue').textContent, messageOf(page.context, 'journal.window.health.visible.text.unavailable'));
  assert.ok(page.el('#cortexGrid').textContent.includes(unavailable));
  assert.ok(page.el('#importerGrid').textContent.includes(unavailable));
  assert.strictEqual(page.el('#thinkAgents').textContent, unavailable);
  assert.strictEqual(page.el('#observeModeLabel').textContent, unavailable);
  assert.strictEqual(page.doc.querySelectorAll('#clientsGrid .client-host-card.active').length, 0);
  assert.strictEqual(page.el('#clientsGrid .stale-badge').getAttribute('aria-label'),
    messageOf(page.context, 'journal.window.health.accessible.label.stale'), 'a device is not blamed for the lost link');
  assert.strictEqual(page.glance(), 'HEALTH_GLANCE_WORK_UNAVAILABLE');
  const elapsed = page.el('#cortexGrid').textContent;
  await page.advance(150000);
  assert.strictEqual(page.el('#cortexGrid').textContent, elapsed, 'an unheard run gets no older');
  assert.strictEqual(page.glance(), 'HEALTH_GLANCE_WORK_UNAVAILABLE', 'nor is a device called silent');

  await page.link(true);
  page.say('supervisor', { event: 'status', services: [{ name: 'cortex' }, { name: 'observe' }], queues: {} });
  assert.strictEqual(page.glance(), 'HEALTH_GLANCE_CHECKING', 'until thinking reports, too');
  page.say('cortex', IDLE_THINKING);
  assert.strictEqual(page.glance(), 'HEALTH_GLANCE_OK', 'old imports are not counted as work now');
  sayRunning(page);
  await settled();
  assert.deepStrictEqual(liveCards(page), allCards);
  assert.strictEqual(page.doc.querySelectorAll('#serviceDots .active').length, 2);
  assert.ok(!page.el('#cortexGrid').textContent.includes(unavailable));
  assert.ok(!page.el('#importerGrid').textContent.includes(unavailable));
  assert.notStrictEqual(page.el('#observeModeLabel').textContent, unavailable);
  assert.strictEqual(page.doc.querySelectorAll('#clientsGrid .client-host-card.active').length, 1);
  assert.strictEqual(page.glance(), 'HEALTH_GLANCE_CATCHING_UP');
});

test('a backup still running after the link comes back is said again', async () => {
  const page = await openHealth({ [BACKUP_READ]: okBackup() });
  let last = null;
  page.context.window.appEvents.latestStatus = (tract) => (tract === 'supervisor' ? last : null);
  const runs = async () => {
    last = { event: 'status', services: [{ name: 'cortex' }], queues: {}, tasks: [{ name: 'maintenance:backup:run' }] };
    page.say('supervisor', last);
    await settled();
  };
  const summary = () => page.el('[data-backup-summary]').textContent;
  const idle = summary();
  await runs();
  const running = summary();
  assert.notStrictEqual(running, idle);
  last = null;
  await page.link(false);
  await page.link(true);
  assert.strictEqual(summary(), idle, 'nothing has said so since');
  await runs();
  assert.strictEqual(summary(), running);
});

test('what is not heard again soon after the link is back goes away', async () => {
  const page = await openHealth({ [BACKUP_READ]: okBackup() });
  sayRunning(page);
  await page.link(false);
  await page.advance(400000);
  assert.deepStrictEqual(liveCards(page), allCards, 'a long outage alone takes nothing away');
  await page.link(true);
  const status = () => page.say('supervisor', { event: 'status', services: [{ name: 'cortex' }, { name: 'observe' }], queues: {} });
  status();
  page.say('importer', { event: 'started', import_id: 'import-2', stage: 'transcribing' });
  await page.advance(10000);
  assert.strictEqual(liveCards(page).runs, 1, 'a run gets time to be reported again');
  for (let i = 0; i < 5; i += 1) {
    await page.advance(5000);
    status();
  }
  assert.deepStrictEqual(liveCards(page), { ...allCards, runs: 0, imports: 1, thinking: false });
  assert.strictEqual(page.state.imports.has('import-2'), true, 'the one that was heard stays');
  assert.strictEqual(page.glance(), 'HEALTH_GLANCE_CLIENT_SILENT', 'by now it is the device that says nothing');
});

test('an old crash or an old check-in is not reported as one now', async () => {
  const page = await openHealth({ [BACKUP_READ]: okBackup() });
  page.say('supervisor', { event: 'status', services: [{ name: 'cortex' }], crashed: [{ name: 'observe', phase: 'crashed' }], queues: {}, stale_heartbeats: ['laptop'] });
  await settled();
  assert.strictEqual(page.glance(), 'HEALTH_GLANCE_SERVICE_ATTENTION');
  await page.link(false);
  assert.strictEqual(page.glance(), 'HEALTH_GLANCE_WORK_UNAVAILABLE');
});

test('a lost link never leaves the page saying all is well', async () => {
  const page = await openHealth({ [BACKUP_READ]: okBackup() });
  page.say('supervisor', { event: 'status', services: [{ name: 'cortex' }], queues: {} });
  page.say('cortex', IDLE_THINKING);
  await settled();
  assert.strictEqual(page.glance(), 'HEALTH_GLANCE_OK');
  await page.link(false);
  assert.strictEqual(page.glance(), 'HEALTH_GLANCE_WORK_UNAVAILABLE');
});

test('work never taken stock of is unknown, except on a read-only journal, which has none', async () => {
  const page = await openHealth({ [BACKUP_READ]: okBackup(),
    [STATE_READ]: stateWith({ work: { ...PAGE_READS[STATE_READ].work, inventory: null } }) });
  const status = { event: 'status', services: [{ name: 'cortex' }], crashed: [], queues: {} };
  page.say('supervisor', status);
  page.say('cortex', IDLE_THINKING);
  await settled();
  assert.strictEqual(page.glance(), 'HEALTH_GLANCE_WORK_UNAVAILABLE');
  page.say('supervisor', { ...status, read_only: true });
  await settled();
  assert.strictEqual(page.glance(), 'HEALTH_GLANCE_OK');
  await page.link(false);
  assert.strictEqual(page.glance(), 'HEALTH_GLANCE_WORK_UNAVAILABLE', 'a lost link is still unknown');
});

test('timed reads rest while the link is lost, and the return reads everything once', async () => {
  const page = await openHealth({ [BACKUP_READ]: okBackup() });
  await page.advance(60000);
  assert.ok(page.count(BACKUP_READ) > 1, 'the minute read runs while the link is there');
  await page.link(false);
  page.asked.length = 0;
  await page.advance(200000);
  assert.deepStrictEqual(page.asked, []);
  await page.link(true);
  const once = ['/app/health/api/state', '/app/health/api/info', BACKUP_READ, '/app/network/api/clients', '/app/health/api/local-programs'];
  assert.deepStrictEqual(once.map(route => page.count(route)), once.map(() => 1));
});

test('a tab shown again reads its statuses once, not again when the return is told', async () => {
  const page = await openHealth({ [BACKUP_READ]: okBackup() });
  await page.show(false);
  page.asked.length = 0;
  await page.advance(200000);
  assert.deepStrictEqual(page.asked, []);
  await page.show(true);
  assert.deepStrictEqual([BACKUP_READ, '/app/health/api/state', '/app/network/api/clients'].map(route => page.count(route)), [1, 1, 1]);
});

test('a return told only once the statuses are in does not ask for them again', async () => {
  const page = await openHealth({ [BACKUP_READ]: okBackup() });
  await page.show(false);
  page.asked.length = 0;
  let answer;
  page.context.window.appEvents.verify = () => new Promise(resolve => { answer = resolve; });
  await page.show(true);
  assert.strictEqual(page.count(BACKUP_READ), 1);
  answer(true);
  await settled();
  assert.deepStrictEqual([BACKUP_READ, '/app/health/api/state', '/app/network/api/clients'].map(route => page.count(route)), [1, 1, 1]);
});

test('a tab shown again over a dead link reads what it missed when the link is back', async () => {
  const page = await openHealth({ [BACKUP_READ]: okBackup() });
  await page.show(false);
  await page.link(false);
  await page.show(true);
  page.asked.length = 0;
  await page.link(true);
  assert.strictEqual(page.count(BACKUP_READ), 1);
  assert.strictEqual(page.count('/app/health/api/state'), 1);
});

test('a tab shown again just as the link goes reads its statuses when the link is back', async () => {
  const page = await openHealth({ [BACKUP_READ]: okBackup() });
  await page.show(false);
  page.silence(true);
  await page.show(true);
  await page.link(false);
  page.asked.length = 0;
  await page.link(true);
  assert.strictEqual(page.count(BACKUP_READ), 1);
});

test('a missed state read leaves the page as it is; a refused one says so beside it', async () => {
  const page = await openHealth({ [BACKUP_READ]: okBackup() });
  const reread = async () => {
    await page.show(false);
    await page.show(true);
  };
  const errorBlocks = () => page.doc.querySelectorAll('[data-health-state-error]').filter(el => !el.hidden).length;
  const verdict = page.el('#integrity').dataset.verdict;
  assert.strictEqual(verdict, 'ok');
  const drawn = page.el('#integrityActions').children[0];
  page.answers['/app/health/api/state'] = 503;
  await reread();
  await page.advance(10000);
  assert.strictEqual(page.el('#integrity').dataset.verdict, 'ok');
  assert.ok(page.el('#integrityActions').children[0] === drawn, 'the buttons are the same ones');
  assert.strictEqual(errorBlocks(), 0);
  page.answers['/app/health/api/state'] = 500;
  await reread();
  await page.advance(10000);
  assert.strictEqual(page.el('#integrity').dataset.verdict, 'unavailable', 'an answer that is an error ends it at once');
  assert.ok(page.el('#integrityActions').children[0] === drawn);
  assert.strictEqual(errorBlocks(), 1);
  page.answers['/app/health/api/state'] = PAGE_READS['/app/health/api/state'];
  await reread();
  assert.strictEqual(errorBlocks(), 0);
});

test('an error the owner dismissed stays away when the state is read again', async () => {
  const errors = [{ id: 'e1', type: 'agent', name: 'flow', error: 'it broke', ts: 1800000000000 }];
  const page = await openHealth({ [BACKUP_READ]: okBackup(),
    '/app/health/api/state': { ...PAGE_READS['/app/health/api/state'], agent_errors: { ok: true, errors, items: errors } } });
  assert.strictEqual(page.state.recentErrors.length, 1);
  const dismiss = page.doc.createElement('button');
  dismiss.setAttribute('data-action', 'dismiss');
  dismiss.setAttribute('data-error-index', '0');
  page.el('#errorSummaryContent').appendChild(dismiss);
  dismiss.dispatchEvent(domEvent('click', true));
  assert.strictEqual(page.state.recentErrors.length, 0);
  await page.show(false);
  await page.show(true);
  assert.strictEqual(page.state.recentErrors.length, 0);
});

test('a page link is not opened by the page while the link to the journal is lost', async () => {
  const page = await openHealth({ [BACKUP_READ]: okBackup(), '/app/health/api/info': { hostname: 'local',
    brain: { state: 'blocked', headline: 'choose a model', action: { label: 'open thinking', href: '/app/thinking/' } } } });
  const here = page.context.window.location.href;
  await page.link(false);
  page.el('#brainCheckBtn').onclick();
  assert.strictEqual(page.context.window.location.href, here);
  await page.link(true);
  page.el('#brainCheckBtn').onclick();
  assert.strictEqual(page.context.window.location.href, '/app/thinking/');
});

test('a page link goes to the router first, which holds it while the link is lost', async () => {
  const page = await openHealth({ [BACKUP_READ]: okBackup(), '/app/health/api/info': { hostname: 'local',
    brain: { state: 'blocked', headline: 'choose a model', action: { label: 'open thinking', href: '/app/thinking/' } } } });
  const here = page.context.window.location.href;
  const opened = [];
  page.context.window.solRouter = { navigate: (href) => { opened.push(href); return true; } };
  page.el('#brainCheckBtn').onclick();
  await page.link(false);
  page.el('#brainCheckBtn').onclick();
  assert.deepStrictEqual(opened, ['/app/thinking/', '/app/thinking/']);
  assert.strictEqual(page.context.window.location.href, here);
});

// ========== Whose doing it was, and since when ==========

// One finding's action, where something else decides what the lists hold.
function findingChange(finding, action, { after = {}, listed, ...rest } = {}) {
  return answerQuestions(integrityChange({ before: { findings: [finding] }, after, action, listed, refusal: null, ...rest }));
}
const refusedAs = (change, status, reason) => {
  change.journal.commits = 1;
  change.journal.mode = 'refused';
  change.journal.refusal = [status, { status: 'error', reason_code: reason, error: 'english only' }];
};
const integrityFailed = context => messageOf(context, 'journal.window.health.integrity.action.failed');
const startOf = (context, segment, seconds) => context.window.JournalI18n.dateInSentence(
  context.window.JournalFormat.segmentTimeOfDay(segment, { seconds }));
const originalNamed = (context, file) => `${file} (day-20261120 · ${startOf(context, '090000_60')})`;
// What each card says it is about, wherever its lines may break.
const contextLines = (within) => within.querySelectorAll('.integrity-finding-context').map(el => el.textContent.replaceAll('\u00a0', ' '));
const notDamaged = (file, id = '.unlisted') => context => messageOf(context,
  `journal.window.health.integrity.finding.trash.original.not.damaged${id}`, [['file', originalNamed(context, file)]]);

test('a finding something else removed is never called done by this action', async () => {
  const cases = [
    // Listed in another window, then moved to the trash here, and the other way round.
    [oldFacet, 'facet-discard', { listed: { facets: [{ name: 'garden' }] } }, [409, 'conflict'], unconfirmedText],
    [oldFacet, 'facet-add', { listed: { trash: [trashRow('facet', { name: 'garden' })] } }, [404, 'not_found'], integrityFailed],
    [emptyOriginal(), 'trash-original', {}, [409, 'original_not_damaged'], notDamaged('audio.flac')],
    [emptyDocument(), 'trash-original', {}, [409, 'original_not_damaged'], notDamaged('original.pdf')],
    [emptyDocument(), 'trash-original', {}, [409, 'original_unreadable'], integrityFailed],
    [failedUpload, 'trash-quarantined-ingest', {}, [404, 'not_found'], unconfirmedText],
    [missingFinding(), 'record-missing', {}, [404, 'not_found'], integrityFailed],
  ];
  const wrong = [];
  for (const [finding, action, options, [status, reason], said] of cases) {
    const change = findingChange(finding, action, options);
    refusedAs(change, status, reason);
    await change.press();
    if (change.said() !== said(change.context)) wrong.push([action, change.said()]);
    assert.strictEqual(change.context.state.integrity.findings.length, 0, 'the card is drawn from what is there now');
    assert.strictEqual(change.journal.writes.length, 1);
  }
  assert.deepStrictEqual(wrong, []);
});

test('after a refusal takes its card away, focus is on what the page says of it, in a plain tone', async () => {
  const change = findingChange(emptyDocument(), 'trash-original');
  refusedAs(change, 409, 'original_not_damaged');
  change.control().focus();
  await change.press();
  const line = change.doc.getElementById('integrityActionStatus');
  assert.strictEqual(line.textContent, notDamaged('original.pdf')(change.context));
  assert.strictEqual(line.dataset.tone, 'info');
  assert.ok(change.doc.activeElement === line);
});

test('after a move takes its card away, focus is on the line that says so', async () => {
  const change = findingChange(emptyDocument(), 'trash-original', { listed: { trash: [documentInTrash()] } });
  change.control().focus();
  await change.press();
  const line = change.doc.getElementById('integrityActionStatus');
  assert.strictEqual(line.textContent, messageOf(change.context, 'journal.window.health.integrity.finding.trash.original.done'));
  assert.ok(change.doc.activeElement === line);
});

test('a move to the trash is asked about with how long the trash keeps it, and without when that is not known', async () => {
  for (const [finding, action] of [[emptyDocument(), 'trash-original'], [failedUpload, 'trash-quarantined-ingest'], [oldFacet, 'facet-discard']]) {
    for (const [said, ends] of [[async () => 'seven days.', true], [() => new Promise(() => {}), false]]) {
      const change = findingChange(finding, action);
      change.context.window.TrashDays = { said };
      const { setTimeout: later } = change.context;
      change.context.setTimeout = (fn, ms) => (ms === 1000 ? setImmediate(fn) : later(fn, ms));
      await change.press();
      assert.strictEqual(change.asked.length, 1, action);
      assert.strictEqual(change.asked[0].endsWith(' seven days.'), ends, change.asked[0]);
    }
  }
});

test('a refusal says its file is off the list only when it is', async () => {
  // The read after it is lost, so the card is still there.
  const kept = findingChange(emptyDocument(), 'trash-original');
  refusedAs(kept, 409, 'original_not_damaged');
  kept.journal.instead = () => [500, {}];
  kept.control().focus();
  await kept.press();
  assert.strictEqual(kept.said(), notDamaged('original.pdf', '')(kept.context));
  assert.ok(kept.doc.activeElement === kept.control());
  // An older check let it have a button. Now its card says why it has none.
  const stays = findingChange(strayDocument({ can_trash: undefined }), 'trash-original', { after: { findings: [strayDocument()] } });
  refusedAs(stays, 409, 'original_not_damaged');
  await stays.press();
  assert.strictEqual(stays.said(), '');
  assert.strictEqual(stays.doc.querySelector('[data-integrity-action="trash-original"]'), null);
});

test('a facet that was listed is not said to be in the trash when a lost add is followed by a trash', async () => {
  const change = findingChange(oldFacet, 'facet-add', { listed: { facets: [{ name: 'garden' }] } });
  const { context, journal } = change;
  const discard = change.doc.querySelector('[data-integrity-action="facet-discard"]');
  // The reply and the read after it are lost, and then the journal is back.
  journal.instead = () => (journal.commits ? [500, {}] : null);
  journal.mode = 'commit-gone';
  await change.press();
  assert.strictEqual(change.said(), unconfirmedText(context));
  journal.instead = () => null;
  refusedAs(change, 409, 'conflict');
  discard.dispatchEvent(domEvent('click', true));
  await settled();
  assert.deepStrictEqual(journal.writes.map(call => call.url.split('/').pop()), ['add', 'discard']);
  assert.strictEqual(change.said(), unconfirmedText(context));
});

test('a facet listed before is said to be so even when the state could not be read', async () => {
  const change = findingChange(oldFacet, 'facet-add');
  refusedAs(change, 409, 'already_declared');
  change.journal.instead = () => [500, {}];
  await change.press();
  assert.strictEqual(change.said(), messageOf(change.context, 'journal.window.health.integrity.finding.undeclared.facet.added', [['facet', 'garden']]));
});

test('a check whose own first read is slow waits for it before it says anything', async () => {
  for (const make of [INTEGRITY_CHANGES['a check'], brainCheckChange]) {
    const change = answerQuestions(make());
    change.journal.holdRead = true;
    change.journal.mode = 'commit-500';
    await change.press();
    assert.strictEqual(change.said(), '');
    change.journal.waiting.shift()();
    await settled();
    assert.ok(change.done(), change.said());
  }
});

test('an earlier check that turns up does not close the one that is out', async () => {
  const change = answerQuestions(INTEGRITY_CHANGES['a check']());
  const { context, journal } = change;
  journal.mode = 'gone';
  await change.press();
  let asked = 0;
  context.window.SolQuestion.ask = async () => { asked += 1; return true; };
  journal.mode = 'hold';
  await change.press();
  assert.deepStrictEqual([asked, journal.writes.length], [1, 2]);
  context.read = { integrity: { ...context.state.integrity, checked_at_ms: 1700 } };
  vm.runInContext('settleOpen(read)', context);
  await settled();
  journal.mode = 'gone';
  journal.waiting.shift()();
  await settled();
  await change.press();
  assert.strictEqual(asked, 2, 'the second one is still open');
});

test('a scan that was already done when the button was pressed is not taken for this one', async () => {
  const scans = {
    'a check': { checked_at_ms: 2000 },
    'a check of the originals': { checksums: { verified_at_ms: 1500, incomplete: false } },
  };
  for (const [name, newer] of Object.entries(scans)) {
    const change = answerQuestions(INTEGRITY_CHANGES[name]());
    // It ran after this page was drawn and before the press.
    change.journal.instead = () => [200, { integrity: { ...change.context.state.integrity, ...newer } }];
    change.journal.mode = 'gone';
    await change.press();
    assert.strictEqual(change.said(), unconfirmedText(change.context), name);
    assert.strictEqual(change.journal.writes.length, 1);
  }
});

test('a check whose journal was not read just before it is left open', async () => {
  for (const make of [INTEGRITY_CHANGES['a check'], INTEGRITY_CHANGES['a check of the originals'], brainCheckChange]) {
    const change = answerQuestions(make());
    change.journal.instead = () => (change.journal.writes.length ? null : [500, {}]);
    change.journal.mode = 'commit-500';
    await change.press();
    assert.strictEqual(change.said(), unconfirmedText(change.context));
    assert.ok(change.usable());
  }
});

test('thinking that was checked before the press is not taken for this check', async () => {
  // It is under way, and wasn't when it was asked for.
  const begun = answerQuestions(brainCheckChange());
  begun.journal.instead = () => [200, { brain: { ...begun.known(), progressing: begun.journal.commits > 0 } }];
  begun.journal.mode = 'commit-500';
  await begun.press();
  assert.strictEqual(begun.said(), '');
  for (const now of [{ evidence: { observed_at: 'second' } }, { progressing: true }]) {
    const change = answerQuestions(brainCheckChange());
    change.journal.instead = () => [200, { brain: { ...change.known(), ...now } }];
    change.journal.mode = 'gone';
    await change.press();
    assert.strictEqual(change.said(), unconfirmedText(change.context));
  }
});

// ========== Several requests, one of them unanswered ==========

const sentUnits = env => env.fetches.map(call => call.body.unit);
function groupedRetries(units) {
  const env = createSetAsideEnvironment();
  env.context.state.work.inventory.holds = units.map(unit => ({ retry_unit: unit, day: '20261120', reason: 'analysis_failed' }));
  env.lost = new Set();
  env.setRespond(async (route, body) => {
    if (env.lost.has(body.unit)) throw new Error('no answer');
    return { ok: true, json: async () => TOOK.retry };
  });
  env.render();
  env.asked = 0;
  env.answer = null;
  env.context.window.SolQuestion.ask = async () => { env.asked += 1; return env.answer; };
  env.press = async () => {
    env.doc.querySelector('.held-work-row button').onclick();
    await settled();
  };
  env.said = () => env.doc.querySelector('.held-work-row [data-retry-feedback]').textContent;
  env.pressAll = async () => {
    env.retry.open.onclick();
    env.offered = env.retry.body.textContent;
    await env.retry.go.onclick();
    await settled();
  };
  return env;
}
const counted = (env, saved, total) => messageOf(env.context, 'journal.window.health.work.hold.retry.all.result', [
  ['saved', String(saved)], ['total', String(total)],
  ['saved_quantity', env.context.window.JournalI18n.cardinalQuantity(saved)], ['total_quantity', env.context.window.JournalI18n.cardinalQuantity(total)]]);

test('a day with several steps never asks twice for one that was saved, and gets to the rest', async () => {
  const env = groupedRetries(['u1', 'u2', 'u3']);
  env.lost.add('u2');
  await env.press();
  assert.deepStrictEqual(sentUnits(env), ['u1', 'u2']);
  assert.ok(env.said().startsWith(counted(env, 1, 3)), env.said());
  // The open one waits for the owner's word, who doesn't give it.
  await env.press();
  assert.deepStrictEqual(sentUnits(env), ['u1', 'u2', 'u3']);
  assert.strictEqual(env.asked, 1);
  assert.ok(env.said().startsWith(counted(env, 2, 3)) && env.said().endsWith(unconfirmedText(env.context)), env.said());
  env.lost.clear();
  env.answer = true;
  await env.press();
  assert.deepStrictEqual(sentUnits(env), ['u1', 'u2', 'u3', 'u2']);
  assert.ok(env.said().startsWith(counted(env, 3, 3)), env.said());
  // With nothing left to ask for, a press asks for the work anew.
  env.fetches.length = 0;
  await env.press();
  assert.deepStrictEqual(sentUnits(env), ['u1', 'u2', 'u3']);
  env.lost.add('u1');
  await env.press();
  assert.ok(env.said().startsWith(counted(env, 0, 3)), env.said());
});

test('trying all of them anew asks for each once', async () => {
  const env = groupedRetries(['u1', 'u2']);
  Object.assign(env.context.state.work, retryAllWork(['u1', 'u2']));
  env.render();
  await env.pressAll();
  await env.pressAll();
  assert.deepStrictEqual(sentUnits(env), ['u1', 'u2', 'u1', 'u2']);
  assert.ok(env.retry.result.textContent.startsWith(counted(env, 2, 2)));
});

test('a unit saved from its row while all are being tried is not asked for twice', async () => {
  const env = groupedRetries(['u1', 'u2']);
  Object.assign(env.context.state.work, retryAllWork(['u1', 'u2']));
  env.render();
  env.retry.open.onclick();
  const rows = env.doc.querySelectorAll('.held-work-row');
  await rows[0].querySelector('button').onclick();
  await settled();
  assert.strictEqual(env.fetches.length, 1);
  await env.retry.go.onclick();
  assert.deepStrictEqual(sentUnits(env).sort(), ['u1', 'u2']);
  assert.ok(env.retry.result.textContent.startsWith(counted(env, 2, 2)), env.retry.result.textContent);
});

test('one open request the owner leaves open does not keep a later open one from its question', async () => {
  const env = groupedRetries(['u1', 'u2', 'u3']);
  env.lost.add('u1').add('u2');
  await env.press();
  await env.press();
  assert.deepStrictEqual([sentUnits(env).join(), env.asked], ['u1,u2', 1], 'a newly lost reply ends the round');
  await env.press();
  assert.deepStrictEqual(sentUnits(env), ['u1', 'u2', 'u3']);
  assert.strictEqual(env.asked, 3, 'both open ones are asked about');
});

test('try all leaves out what was saved, counts only what it sends, and passes over the open one', async () => {
  const env = groupedRetries(['u1', 'u2', 'u3']);
  Object.assign(env.context.state.work, retryAllWork(['u1', 'u2', 'u3']));
  env.render();
  env.lost.add('u2');
  await env.pressAll();
  assert.deepStrictEqual(sentUnits(env), ['u1', 'u2']);
  const three = env.offered;
  await env.pressAll();
  assert.deepStrictEqual(sentUnits(env), ['u1', 'u2', 'u3']);
  assert.notStrictEqual(env.offered, three, 'the question names two, not three');
  assert.ok(env.retry.result.textContent.startsWith(counted(env, 1, 2)), env.retry.result.textContent);
  assert.ok(env.retry.result.textContent.endsWith(unconfirmedText(env.context)));
});

test('a request still on hold, or whose work left the list, can be made again', async () => {
  const env = groupedRetries(['u1', 'u2']);
  // It may have been saved all the same, so the owner is asked first.
  env.answer = true;
  env.setRespond(async (route, body) => {
    if (body.unit === 'u1') return heldReply('still on hold');
    return { ok: true, json: async () => TOOK.retry };
  });
  await env.press();
  await env.press();
  assert.deepStrictEqual(sentUnits(env), ['u1', 'u2', 'u1'], 'the one on hold is asked for again, the saved one is not');
  assert.strictEqual(env.asked, 1);
  // The saved one ran, and a later failure put it back on the list.
  const holds = env.context.state.work.inventory.holds;
  env.context.state.work.inventory.holds = holds.slice(0, 1);
  env.render();
  env.context.state.work.inventory.holds = holds;
  env.render();
  env.fetches.length = 0;
  await env.press();
  assert.deepStrictEqual(sentUnits(env), ['u1', 'u2']);
});

test('a request the journal turned away is not an open one, so losing it later ends the round', async () => {
  const env = groupedRetries(['u1', 'u2']);
  env.setRespond(async () => ({ ok: false, status: 403, json: async () => ({ error: 'this device was removed', reason_code: 'pl_revoked' }) }));
  await env.press();
  env.fetches.length = 0;
  env.setRespond(async () => { throw new Error('no answer'); });
  await env.press();
  assert.deepStrictEqual([sentUnits(env), env.asked], [['u1'], 0]);
});

// ========== What is out of date says so by the clock ==========

const word = (page, id) => messageOf(page.context, id);
const unavailableWords = page => [word(page, 'journal.window.health.status.unavailable'), word(page, 'journal.window.health.visible.text.unavailable')];
const VITALS = { services: 0, thinking: 1, tasks: 2, status: 3, queues: 4, schedules: 5 };
const vitalLabel = (page, name) => page.doc.querySelectorAll('.vitals-content > .vitals-section')[VITALS[name]].getAttribute('aria-label');
const vitalLabelWith = (page, name, status) => messageOf(page.context, `journal.window.health.vitals.${name}.accessible`, [['status', status]]);
const summaryOf = (page) => page.el('#schedulesValue').querySelector('summary').textContent;
const oneSchedule = [{ name: 'daily', next_run: 1800000900000, due: false }];

test('thinking, tasks, queues and schedules say they are unavailable as soon as their status is out of date, and so do their labels', async () => {
  const page = await openHealth({ [BACKUP_READ]: okBackup() });
  // Only the schedule list is written as markup.
  const create = page.doc.createElement.bind(page.doc);
  page.doc.createElement = (tag) => {
    const el = create(tag);
    if (tag === 'ul') Object.defineProperty(el, 'innerHTML', { set(value) { el.textContent = value; } });
    return el;
  };
  const status = () => page.say('supervisor', { event: 'status', services: [{ name: 'cortex' }], crashed: [],
    tasks: [{ name: 'one' }, { name: 'two' }], queues: { daily: 3 }, schedules: oneSchedule, stale_heartbeats: [] });
  const running = () => page.say('cortex', { event: 'status', running_uses: 1, uses: [{ use_id: 'use-1', name: 'flow', provider: 'local', elapsed_seconds: 5 }] });
  const outOfDate = (names) => {
    const words = unavailableWords(page);
    for (const name of names) {
      const text = name === 'schedules' ? summaryOf(page) : page.el({ thinking: '#agentsValue', tasks: '#tasksValue', queues: '#queuesValue' }[name]).textContent;
      assert.ok(words.includes(text), `${name}: ${text}`);
      assert.ok(words.some(value => vitalLabel(page, name) === vitalLabelWith(page, name, value)), vitalLabel(page, name));
    }
  };
  status();
  running();
  page.el('#schedulesValue').querySelector('details').open = true;
  // The stream breaks off and tries again before the page gave up on anything.
  await page.link(false, 'connecting');
  outOfDate(['thinking', 'tasks', 'queues', 'schedules']);
  await page.link(true);
  status();
  running();
  await page.advance(10000);
  assert.ok(page.el('#agentsValue').textContent.includes('1'));
  await page.link(false);
  outOfDate(['thinking', 'tasks', 'queues', 'schedules']);
  assert.strictEqual(page.el('#schedulesValue').querySelector('details').open, true, 'the list stays as the owner has it');
  await page.link(true);
  status();
  running();
  assert.ok(!unavailableWords(page).includes(summaryOf(page)));
  assert.ok(page.el('#tasksValue').textContent.includes('2') && page.el('#queuesValue').textContent.includes('3'));
  // Only the supervisor goes silent: what thinking reports itself still stands.
  for (let i = 0; i < 8; i += 1) {
    await page.advance(5000);
    running();
  }
  outOfDate(['tasks', 'queues', 'schedules']);
  assert.ok(page.el('#agentsValue').textContent.includes('1'));
});

test('while the link stays lost, what was read last stops standing after three minutes', async () => {
  const active = { cid: 'phone', display_label: 'phone', capture_state: 'active', failing: false, source_delivery: null };
  const inventory = { as_of_ms: 1800000000000, holds: [], bands: [], unreadable: [], complete: true };
  const page = await openHealth({ [BACKUP_READ]: okBackup(), '/app/network/api/clients': { clients: [active] },
    '/app/health/api/state': { ...PAGE_READS['/app/health/api/state'], work: { inventory, history_confirmed: true, confirmation_available: false } },
    '/app/health/api/local-programs': { items: [{ program: 'editor', count: 1, last_seen: 1800000000 }] } });
  const shown = () => ({
    devices: page.reading('devices') === null,
    brain: page.el('#brainHealthStatus').textContent !== word(page, 'journal.window.health.visible.text.processing.status.unavailable'),
    backup: page.state.backupView.tone,
    state: page.el('[data-health-state-error]').hidden,
    programs: !page.el('[data-local-programs]').textContent.includes(word(page, 'journal.window.health.visible.text.this.list.could.not.be.read')),
    work: page.el('[data-work-reach]').textContent === reach,
  });
  const reach = page.el('[data-work-reach]').textContent;
  const standing = { devices: false, brain: true, backup: 'neutral', state: true, programs: true, work: true };
  assert.deepStrictEqual(shown(), standing);
  const strip = page.el('#registeredClientsStrip').textContent;
  let drawn = 0;
  page.context.window.SurfaceState.error = () => { drawn += 1; return ''; };
  await page.link(false);
  await page.advance(170000);
  assert.deepStrictEqual(shown(), standing, 'three minutes are not up');
  await page.advance(15000);
  assert.deepStrictEqual(shown(), { devices: true, brain: false, backup: 'unavailable', state: false, programs: false, work: false });
  assert.notStrictEqual(page.el('#registeredClientsStrip').textContent, strip, 'no device is said to be adding now');
  await page.advance(60000);
  assert.strictEqual(drawn, 1, 'it says so once, so its button stays under the owner');
  inventory.as_of_ms += page.clock.now();
  await page.link(true);
  await page.advance(1000);
  assert.deepStrictEqual(shown(), standing);
});

test('a tab shown again after three minutes over a dead link does not draw what it last read as current', async () => {
  const page = await openHealth({ [BACKUP_READ]: okBackup() });
  await page.link(false);
  await page.show(false);
  await page.advance(200000);
  const unknown = word(page, 'journal.window.health.visible.text.processing.status.unavailable');
  assert.notStrictEqual(page.el('#brainHealthStatus').textContent, unknown, 'nobody looks, nothing is drawn');
  await page.show(true);
  assert.strictEqual(page.el('#brainHealthStatus').textContent, unknown);
  assert.strictEqual(page.el('[data-health-state-error]').hidden, false);
});

test('downloads and counts stop standing by the clock too', async () => {
  const page = await openHealth({ [BACKUP_READ]: okBackup(),
    '/app/health/api/speech-setup': { applicable: true, visible: true, state: 'downloading', tone: 'neutral', bytes_received: 1000, bytes_total: 5000, cause: null, recovery_representable: true, command: null },
    '/app/health/api/speech-packs': PACK_DOWNLOADING, '/app/health/api/ocr-packs': OCR_DOWNLOADING });
  const shown = () => [page.el('#speechSetup').getAttribute('data-state'),
    ...['#speechPacksStatus', '#ocrPackHealthStatus'].map(id => page.el(id).querySelectorAll('progress').length), page.el('#mediaBacklogLine').dataset.state === 'error'];
  await page.advance(60000);
  assert.deepStrictEqual(shown(), ['downloading', 1, 1, false]);
  await page.link(false);
  await page.advance(110000);
  assert.deepStrictEqual(shown(), ['downloading', 1, 1, false]);
  await page.advance(80000);
  assert.deepStrictEqual(shown(), ['unavailable', 0, 0, true]);
  await page.link(true);
  await page.advance(1000);
  assert.deepStrictEqual(shown(), ['downloading', 1, 1, false]);
});

test('a value is not called unknown for its age alone while the journal can be read', async () => {
  const page = await openHealth({ [BACKUP_READ]: okBackup() });
  await page.advance(600000);
  assert.ok(page.el('[data-health-state-error]').hidden);
  assert.notStrictEqual(page.el('#brainHealthStatus').textContent, word(page, 'journal.window.health.visible.text.processing.status.unavailable'));
});

test('one missed read of the devices keeps the device line and the verdict', async () => {
  const active = { cid: 'phone', display_label: 'phone', capture_state: 'active', failing: false, source_delivery: null };
  const page = await openHealth({ [BACKUP_READ]: okBackup(), '/app/network/api/clients': { clients: [active] } });
  page.say('supervisor', { event: 'status', services: [{ name: 'cortex' }], queues: {} });
  page.say('cortex', IDLE_THINKING);
  const strip = page.el('#registeredClientsStrip').textContent;
  assert.strictEqual(page.glance(), 'HEALTH_GLANCE_OK');
  const keepAlive = async (ms) => {
    for (let left = ms; left > 0; left -= 5000) {
      await page.advance(5000);
      page.say('supervisor', { event: 'status', services: [{ name: 'cortex' }], queues: {} });
      page.say('cortex', IDLE_THINKING);
    }
  };
  page.answers['/app/network/api/clients'] = 503;
  await keepAlive(70000);
  assert.ok(page.reading('devices') !== null);
  assert.strictEqual(page.el('#registeredClientsStrip').textContent, strip);
  assert.strictEqual(page.glance(), 'HEALTH_GLANCE_OK');
  await keepAlive(180000);
  assert.strictEqual(page.glance(), 'HEALTH_GLANCE_DEVICES_UNAVAILABLE');
  page.answers['/app/network/api/clients'] = { clients: [active] };
  await keepAlive(60000);
  assert.strictEqual(page.glance(), 'HEALTH_GLANCE_OK');
  // An answer that isn't the list says so at once.
  page.answers['/app/network/api/clients'] = 500;
  await keepAlive(60000);
  assert.strictEqual(page.glance(), 'HEALTH_GLANCE_DEVICES_UNAVAILABLE');
});

test('one run or import heard again says nothing of the others', async () => {
  const page = await openHealth({ [BACKUP_READ]: okBackup() });
  sayRunning(page);
  const unavailable = word(page, 'journal.window.health.status.unavailable');
  const card = (grid, id) => page.el(grid).children.find(item => item.textContent.includes(id)).textContent;
  await page.link(false);
  await page.advance(1000);
  await page.link(true);
  page.say('supervisor', { event: 'status', services: [{ name: 'cortex' }, { name: 'observe' }], queues: {} });
  page.say('cortex', { event: 'start', use_id: 'use-2', name: 'other', provider: 'local', ts: 1800000000000 + page.clock.now() });
  page.say('importer', { event: 'started', import_id: 'import-2', stage: 'transcribing' });
  await settled();
  assert.ok(card('#cortexGrid', 'se-1').includes(unavailable), 'the old run is not called running');
  assert.ok(card('#importerGrid', 'rt-1').includes(unavailable), 'nor the old import');
  assert.ok(!card('#importerGrid', 'rt-2').includes(unavailable));
  page.say('importer', { event: 'completed', import_id: 'import-2' });
  page.say('cortex', IDLE_THINKING);
  assert.strictEqual(page.glance(), 'HEALTH_GLANCE_OK', 'nor is it counted as work now');
  page.say('cortex', { event: 'status', running_uses: 1, uses: [{ use_id: 'use-2', name: 'other', provider: 'local', elapsed_seconds: 1 }] });
  assert.strictEqual(liveCards(page).runs, 1);
  assert.ok(!page.el('#cortexGrid').textContent.includes(unavailable));
});

test('a change that was not sent leaves its button to be pressed again', async () => {
  const change = findingChange(oldFacet, 'facet-add');
  const discard = change.doc.querySelector('[data-integrity-action="facet-discard"]');
  change.journal.mode = 'gone';
  await change.press();
  discard.dispatchEvent(domEvent('click', true));
  await settled();
  assert.strictEqual(change.said(), messageOf(change.context, 'journal.window.shared.write.not.sent'));
  assert.strictEqual(change.journal.writes.length, 1);
  assert.strictEqual(change.context.window.SolFocus.isBusy(discard), false);
  assert.ok(change.usable());
});


// ========== Whether a reading still holds ==========

const INFO_READ = '/app/health/api/info';
const NO_ANSWER = new Promise(() => {});
const blockedBrain = (extra) => ({ ...PAGE_READS[INFO_READ], brain: { state: 'blocked', headline: 'choose a model', ...extra } });
const stateWith = (extra) => ({ ...PAGE_READS[STATE_READ], ...extra });
const integrityWith = (extra) => stateWith({ integrity: { ...PAGE_READS[STATE_READ].integrity, ...extra } });
const thinkingUnknown = (page) => page.el('#brainHealthStatus').textContent === word(page, 'journal.window.health.visible.text.processing.status.unavailable');
// The page over a journal whose services all report.
async function openWell(reads = {}) {
  const page = await openHealth({ [BACKUP_READ]: okBackup(), ...reads });
  page.report = () => {
    page.say('supervisor', { event: 'status', services: [{ name: 'cortex' }], crashed: [], queues: {} });
    page.say('cortex', IDLE_THINKING);
  };
  page.stay = async (ms) => {
    for (let left = ms; left > 0; left -= 10000) {
      page.report();
      page.clock.advance(Math.min(left, 10000));
      await settled();
    }
    page.report();
  };
  page.back = async () => {
    await page.show(false);
    await page.show(true);
    await settled();
    page.report();
  };
  page.report();
  await settled();
  return page;
}

test('a thinking problem is said by headline and card until its reading ends, and then neither says all is well', async () => {
  const ways = {
    'the link is lost for four minutes and the read after it gets no answer': async (page) => {
      await page.link(false);
      page.clock.advance(240000);
      page.answers[INFO_READ] = NO_ANSWER;
      await page.link(true);
      await page.stay(5000);
    },
    'one read is missed, and three minutes go by': async (page) => {
      page.answers[INFO_READ] = 503;
      await page.back();
      await page.stay(170000);
      assert.deepStrictEqual([page.glance(), thinkingUnknown(page)], ['HEALTH_GLANCE_BRAIN_ATTENTION', false], 'not before');
      await page.stay(15000);
    },
    'the journal answers with an error': async (page) => {
      page.answers[INFO_READ] = 500;
      await page.back();
    },
    'no answer comes at all, and three minutes go by': async (page) => {
      page.answers[INFO_READ] = NO_ANSWER;
      await page.back();
      await page.stay(185000);
    },
  };
  for (const [way, lose] of Object.entries(ways)) {
    const page = await openWell({ [INFO_READ]: blockedBrain() });
    assert.deepStrictEqual([page.glance(), thinkingUnknown(page)], ['HEALTH_GLANCE_BRAIN_ATTENTION', false], way);
    await lose(page);
    assert.deepStrictEqual([page.glance(), thinkingUnknown(page)], ['HEALTH_GLANCE_BRAIN_UNAVAILABLE', true], way);
    await page.stay(60000);
    assert.deepStrictEqual([page.glance(), thinkingUnknown(page)], ['HEALTH_GLANCE_BRAIN_UNAVAILABLE', true], `${way}, a minute later`);
  }
});

test('a missed read ends what the one before it showed after three minutes, in card and headline, and an error at once', async () => {
  for (const missing of [503, 500, NO_ANSWER]) {
    const thinking = await openWell();
    await thinking.stay(185000);
    assert.deepStrictEqual([thinking.glance(), thinkingUnknown(thinking)], ['HEALTH_GLANCE_OK', false]);
    thinking.answers[INFO_READ] = missing;
    await thinking.back();
    await thinking.stay(10000);
    if (missing !== 500) {
      assert.deepStrictEqual([thinking.glance(), thinkingUnknown(thinking)], ['HEALTH_GLANCE_OK', false]);
      await thinking.stay(180000);
    }
    assert.deepStrictEqual([thinking.glance(), thinkingUnknown(thinking)], ['HEALTH_GLANCE_BRAIN_UNAVAILABLE', true]);
    const page = await openWell();
    await page.stay(185000);
    page.answers[STATE_READ] = missing;
    await page.back();
    await page.stay(missing === 500 ? 10000 : 190000);
    assert.deepStrictEqual([page.glance(), thinkingUnknown(page)], ['HEALTH_GLANCE_WORK_UNAVAILABLE', false]);
    assert.strictEqual(page.el('#integrity').dataset.verdict, 'unavailable');
    assert.strictEqual(page.el('[data-health-state-error]').hidden, false);
    assert.ok(page.el('#backlogVerdict').hidden);
    assert.ok(page.el('#healthGlanceSentence').hidden);
    assert.ok(page.el('#integrityHeadline').hidden);
  }
});

test('while thinking or the state is unknown the page asks again each minute, and says so once', async () => {
  const page = await openWell();
  let drawn = 0;
  page.context.window.SurfaceState.error = () => { drawn += 1; return ''; };
  page.answers[INFO_READ] = page.answers[STATE_READ] = 500;
  await page.back();
  await page.stay(130000);
  assert.strictEqual(drawn, 1);
  page.answers[INFO_READ] = PAGE_READS[INFO_READ];
  page.answers[STATE_READ] = PAGE_READS[STATE_READ];
  await page.stay(65000);
  assert.deepStrictEqual([page.glance(), thinkingUnknown(page), page.el('[data-health-state-error]').hidden], ['HEALTH_GLANCE_OK', false, true]);
  const reads = [INFO_READ, STATE_READ].map(page.count);
  await page.stay(130000);
  assert.deepStrictEqual([INFO_READ, STATE_READ].map(page.count), reads.map(count => count + 1), 'an answer is only renewed');
});

test('what the last receipt found stays listed when the state is unknown, with its actions', async () => {
  const page = await openWell({ [STATE_READ]: integrityWith({ state: 'needs_attention', findings: [emptyOriginal()] }) });
  const button = page.el('[data-integrity-action="trash-original"]');
  page.answers[STATE_READ] = 500;
  await page.back();
  assert.deepStrictEqual([page.el('#integrity').dataset.verdict, page.glance()], ['needs_attention', 'HEALTH_GLANCE_WORK_UNAVAILABLE'], 'the card dates it, and the headline can not');
  assert.ok(page.el('[data-integrity-action="trash-original"]') === button);
});

test('a part that can not be drawn is said to be unknown, and the others are drawn', async () => {
  const page = await openWell();
  page.answers[STATE_READ] = stateWith({ work: { inventory: { as_of_ms: 1800000000000 } } });
  page.answers[INFO_READ] = blockedBrain();
  await page.back();
  assert.strictEqual(page.el('[data-health-state-error]').hidden, false);
  assert.strictEqual(page.glance(), 'HEALTH_GLANCE_BRAIN_ATTENTION');

  // Nor when what fails is saying that it is unknown.
  const late = await openWell();
  late.answers[INFO_READ] = late.answers[STATE_READ] = 503;
  await late.back();
  late.context.window.SurfaceState.error = () => { throw new Error('not drawn'); };
  await late.stay(185000);
  assert.deepStrictEqual([late.glance(), thinkingUnknown(late)], ['HEALTH_GLANCE_WORK_UNAVAILABLE', true]);
});

test('the headline and the cards call a reading unknown at the same moment', async () => {
  const page = await openWell();
  // Read between two of the page's own looks at the clock, which are 5 s apart.
  page.clock.advance(2000);
  await page.lock(true);
  await page.lock(false);
  page.answers[INFO_READ] = 503;
  await page.lock(true);
  await page.lock(false);
  await page.stay(170000);
  page.clock.advance(9000);
  page.report();
  assert.deepStrictEqual([page.glance(), thinkingUnknown(page)], ['HEALTH_GLANCE_OK', false]);
  page.clock.advance(2000);
  page.report();
  assert.deepStrictEqual([page.glance(), thinkingUnknown(page)], ['HEALTH_GLANCE_BRAIN_UNAVAILABLE', true]);
});

test('a read that is out is shared, not asked for twice', async () => {
  const page = await openWell();
  await page.stay(40000);
  page.answers[STATE_READ] = NO_ANSWER;
  await page.lock(true);
  await page.lock(false);
  const reads = page.count(STATE_READ);
  // In doubt since it is out for ten seconds, and the minute comes round.
  await page.stay(30000);
  assert.strictEqual(page.count(STATE_READ), reads);
});

test('an answer to an earlier read never replaces a later one', async () => {
  const work = (paused) => stateWith({ work: { ...PAGE_READS[STATE_READ].work, backfill: { paused, landed_segments: 4, interpreted_segments: 1, owed_segments: 3 } } });
  const page = await openWell({ [STATE_READ]: work(false) });
  const label = () => page.el('[data-work-backfill-toggle]').textContent;
  const running = label();
  let answer;
  page.answers[STATE_READ] = new Promise(resolve => { answer = resolve; });
  await page.back();
  // The pause is made, its reply is lost, and the read after it shows it.
  page.answers['/app/health/api/work/pause-backfill'] = () => { page.answers[STATE_READ] = work(true); return 500; };
  page.el('[data-work-backfill-toggle]').onclick();
  await settled();
  const paused = label();
  assert.notStrictEqual(paused, running);
  answer(work(false));
  await settled();
  assert.strictEqual(label(), paused);
});

// ========== What proves a change ==========

test('a damaged original has the same name on its card, in the question and in the result', async () => {
  const at = (segment, extra) => emptyDocument({ segment, path: `chronicle/20261120/import.document/${segment}/original.pdf`, ...extra });
  const env = createIntegrityEnvironment();
  const cards = (findings) => {
    env.context.r = { state: 'needs_attention', checked_at_ms: 1000 + findings.length, findings, older_missing_originals: [] };
    vm.runInContext('renderIntegrityCard(r, null);', env.context);
    return contextLines(env.findings);
  };
  const card = (segment, seconds, file = 'original.pdf') => `day-20261120 · ${startOf(env.context, segment, seconds)} · ${file}`;
  assert.deepStrictEqual(cards([at('090000_0'), at('090500_0')]), [card('090000_0'), card('090500_0')]);
  // Two that start a second apart, and one of another name in the same minute.
  const close = [at('090000_0'), at('090001_0', { kind: 'checksum_mismatch', size_bytes: 40 }), at('090002_0', { file: 'original.docx' })];
  const named = cards(close);
  assert.deepStrictEqual(named, [card('090000_0', true), card('090001_0', true), card('090002_0', false, 'original.docx')]);
  assert.strictEqual(new Set(named).size, 3);
  // A day of recordings that all came out empty is still quick to draw.
  const format = env.context.window.JournalFormat;
  const { segmentTimeOfDay } = format;
  let written = 0;
  format.segmentTimeOfDay = (...args) => { written += 1; return segmentTimeOfDay(...args); };
  const day = Array.from({ length: 288 }, (_, i) => at(`${String(Math.floor(i / 12)).padStart(2, '0')}${String((i % 12) * 5).padStart(2, '0')}00_300`));
  assert.strictEqual(new Set(cards(day)).size, day.length);
  assert.strictEqual(written, day.length);
  format.segmentTimeOfDay = segmentTimeOfDay;

  const change = integrityChange({ before: { findings: close }, after: { findings: [close[0], close[2]] }, action: 'trash-original', refusal: null });
  answerQuestions(change);
  refusedAs(change, 409, 'original_not_damaged');
  const second = change.doc.querySelectorAll('[data-integrity-action="trash-original"]')[1];
  second.dispatchEvent(domEvent('click', true));
  await settled();
  const file = [['file', `original.pdf (day-20261120 · ${startOf(change.context, '090001_0', true)})`]];
  const said = id => messageOf(change.context, `journal.window.health.integrity.finding.trash.original.${id}`, file);
  assert.ok(change.asked[0].includes(said('confirm.body')), change.asked[0]);
  assert.strictEqual(change.said(), said('not.damaged.unlisted'));
  // The one that is left doesn't take the name of the one that went.
  assert.deepStrictEqual(contextLines(change.doc),
    [card('090000_0', true), card('090002_0', false, 'original.docx')]);
});

test('a damaged original has a button to move it unless its card says it stays', () => {
  const text = (env, id) => messageOf(env.context, `journal.window.health.integrity.${id}`);
  for (const backupConfigured of [false, true]) {
    const env = createIntegrityEnvironment();
    env.context.state.backupConfigured = backupConfigured;
    const draw = (finding) => {
      env.context.r = { state: 'needs_attention', checked_at_ms: 1778760000000, days_checked: 1, days_total: 1, days_unreadable: 0, incomplete: false, findings: [finding], older_missing_originals: [] };
      vm.runInContext('renderIntegrityCard(r, null);', env.context);
      const card = env.findings.querySelector('[data-finding-kind]');
      const links = card.querySelectorAll('a').map(link => link.getAttribute('href') || link.href);
      return { card, links, button: card.querySelector('[data-integrity-action="trash-original"]') };
    };
    const reports = [];
    env.context.window.convey = { reportError: report => reports.push(report) };
    const kept = draw(emptyDocument());
    assert.ok(kept.button);
    assert.strictEqual(kept.card.querySelector('.backup-way-out-help'), null);
    assert.ok(kept.card.textContent.includes(text(env, 'finding.zero.byte.title')));
    assert.ok(kept.card.textContent.includes(text(env, 'finding.zero.byte.body')));
    assert.ok(!kept.links.includes('https://support.solstone.app/'));
    assert.ok(draw(emptyDocument({ kind: 'checksum_mismatch', size_bytes: 40 })).button);

    const stray = draw(strayDocument());
    assert.strictEqual(stray.button, null);
    assert.ok(stray.card.textContent.includes(text(env, 'finding.zero.byte.body.stays')));
    assert.ok(!stray.card.textContent.includes(text(env, 'finding.zero.byte.body')));
    assert.strictEqual(stray.links.includes('/app/health/#backup'), backupConfigured);
    assert.strictEqual(stray.card.querySelectorAll('.integrity-link-sep').length, stray.links.length);
    // Help opens a report of this finding, which names no file.
    stray.card.querySelector('.backup-way-out-help').dispatchEvent(domEvent('click', true));
    assert.strictEqual(reports.length, 1);
    assert.strictEqual(reports[0].app, 'health');
    assert.strictEqual(reports[0].heading, text(env, 'finding.zero.byte.title'));
    assert.strictEqual(reports[0].apiError.reasonCode, 'zero_byte_original');
    assert.ok(!JSON.stringify(reports).includes('stray.pdf'));
    // Without reports, it's a link to the support page.
    env.context.window.CONVEY_SETTINGS = { reportingEnabled: false };
    env.context.state.backupConfigured = !backupConfigured;
    assert.strictEqual(draw(strayDocument()).links.at(-1), 'https://support.solstone.app/');
  }
});

test('only a new trash row with all that the finding knows is proof that its file was moved', async () => {
  const upload = (extra) => trashRow('quarantined_ingest', { day: '20261120', segment: '090000_60', file: 'one.bin', ...extra });
  const garden = (extra) => trashRow('facet', { name: 'garden', ...extra });
  const twin = emptyOriginal({ path: 'chronicle/20261120/desktop/090000_60/mic.flac', file: 'mic.flac' });
  const screen = emptyOriginal({ path: 'chronicle/20261120/desktop/090000_60/screen.webm', file: 'screen.webm', modality: 'screen' });
  const otherDocument = emptyDocument({ path: 'chronicle/20261120/desktop/090000_60/notes.docx', file: 'notes.docx' });
  const changed = (extra) => emptyDocument({ kind: 'checksum_mismatch', size_bytes: 812345, ...extra });
  const missing = missingFinding({ file: 'one.bin', path: 'chronicle/20261120/desktop/090000_60/one.bin' });
  const cases = [
    // action, findings, new trash rows, what is listed afterwards, proven
    ['trash-original', [emptyOriginal()], [audioInTrash()], {}, true],
    ['trash-original', [emptyOriginal()], [], { before: [audioInTrash()] }, false],
    ['trash-original', [emptyOriginal()], [audioInTrash()], { before: [audioInTrash({ id: 'old' })] }, true],
    ['trash-original', [emptyOriginal()], [audioInTrash({ bytes: 812345 })], {}, false],
    ['trash-original', [emptyOriginal()], [audioInTrash({ modalities: ['screen'] })], {}, false],
    ['trash-original', [emptyOriginal()], [audioInTrash({ stream: 'phone' })], {}, false],
    ['trash-original', [emptyOriginal()], [audioInTrash({ kind: 'segment' })], {}, false],
    ['trash-original', [emptyOriginal(), twin], [audioInTrash()], { findings: [twin] }, false],
    ['trash-original', [emptyOriginal(), screen], [audioInTrash()], { findings: [screen] }, true],
    ['trash-original', [emptyOriginal()], [audioInTrash()], { findings: [emptyOriginal()] }, false],
    ['trash-original', [emptyOriginal()], [audioInTrash()], { findings: [emptyOriginal()], checked_at_ms: 1000 }, true],
    // A finding saved before sizes were kept can't tell its row from another's.
    ['trash-original', [emptyOriginal({ kind: 'checksum_mismatch' })], [audioInTrash({ bytes: 812345 })], {}, false],
    ['trash-original', [emptyDocument()], [documentInTrash()], {}, true],
    ['trash-original', [emptyDocument()], [audioInTrash({ modalities: ['screen'] })], {}, false],
    ['trash-original', [emptyDocument()], [documentInTrash({ bytes: 40 })], {}, false],
    ['trash-original', [emptyDocument(), otherDocument], [documentInTrash()], { findings: [otherDocument] }, false],
    ['trash-original', [emptyDocument(), emptyOriginal()], [documentInTrash()], { findings: [emptyOriginal()] }, true],
    ['trash-original', [changed()], [documentInTrash({ bytes: 812345 })], {}, true],
    ['trash-original', [changed()], [documentInTrash({ bytes: 812346 })], {}, false],
    ['trash-original', [changed(), otherDocument], [documentInTrash({ bytes: 812345 })], { findings: [otherDocument] }, true],
    ['trash-original', [changed(), otherDocument], [documentInTrash()], { findings: [otherDocument] }, false],
    ['trash-quarantined-ingest', [failedUpload], [upload()], {}, true],
    ['trash-quarantined-ingest', [failedUpload], [upload({ file: 'two.bin' })], {}, false],
    ['trash-quarantined-ingest', [failedUpload], [upload({ bytes: 41 })], {}, false],
    ['trash-quarantined-ingest', [{ ...failedUpload, size_bytes: undefined }], [upload()], {}, false],
    ['trash-quarantined-ingest', [failedUpload, { ...failedUpload, stamp: 'two', path: 'observer/failed/two/one.bin' }], [upload()], {}, false],
    ['trash-quarantined-ingest', [failedUpload, missing], [upload()], { findings: [missing] }, true],
    ['facet-discard', [oldFacet], [garden()], {}, true],
    ['facet-discard', [oldFacet], [garden({ name: 'kitchen' })], {}, false],
    ['facet-discard', [oldFacet], [], { before: [garden()] }, false],
  ];
  const wrong = [];
  for (const [index, [action, findings, trash, { before, ...after }, proven]] of cases.entries()) {
    const change = answerQuestions(integrityChange({ before: { findings }, after, action, listed: { trash, before }, refusal: null }));
    change.journal.mode = 'commit-500';
    await change.press();
    if ((change.said() !== unconfirmedText(change.context)) !== proven) wrong.push([index, action, change.said()]);
  }
  assert.deepStrictEqual(wrong, []);
});

test('a facet listed before the press, or another one listed since, is no proof that this one was', async () => {
  for (const listed of [{ facets: [{ name: 'kitchen' }] }, { facets: [{ name: 'garden' }], always: true }]) {
    const change = answerQuestions(integrityChange({ before: { findings: [oldFacet] }, after: {}, action: 'facet-add', listed, refusal: null }));
    if (listed.always) change.journal.instead = (url) => (url === FACETS_READ ? [200, { facets: listed.facets }] : null);
    change.journal.mode = 'commit-500';
    await change.press();
    assert.strictEqual(change.said(), unconfirmedText(change.context));
  }
});

test('an answer for a second copy of the change leads to a read: done when it shows that, or else unconfirmed', async () => {
  const gone = [404, { status: 'error', reason_code: 'not_found', error: 'english only' }];
  const cases = [
    ['moving a damaged original to trash', gone], ['moving a failed upload to trash', gone], ['moving a facet folder to trash', gone],
    ['listing a facet', [409, { status: 'error', reason_code: 'already_declared', error: 'english only' }]],
    ['allowing older work', [503, { status: 'error', reason_code: 'config_busy', error: 'settings are busy' }]],
    ['pausing older work', [500, {}]], ['the folder privacy choice', [500, {}]], ['a check', [500, {}]], ['a check of thinking', [500, {}]],
  ];
  for (const [name, answer] of cases) {
    const change = answerQuestions({ ...SHOWN_CHANGES, ...UNSHOWN_CHANGES }[name]());
    change.journal.mode = 'copied';
    change.journal.refusal = answer;
    await change.press();
    if (name in SHOWN_CHANGES) assert.ok(change.done(), `${name}: ${change.said()}`);
    else assert.strictEqual(change.said(), unconfirmedText(change.context), name);
    assert.strictEqual(change.journal.writes.length, 1, name);
  }
});

// ========== What a read settles ==========

test('a receipt older than the one held is not drawn, whichever read brings it', async () => {
  const old = integrityWith({ state: 'needs_attention', findings: [emptyOriginal()] });
  const page = await openWell({ [STATE_READ]: old });
  page.context.window.SolQuestion.ask = async () => true;
  let answer;
  page.answers[STATE_READ] = new Promise(resolve => { answer = resolve; });
  await page.back();
  page.answers['/app/health/api/integrity/trash-original'] = { status: 'ok', integrity: { ...old.integrity, state: 'ok', checked_at_ms: 5000, findings: [] } };
  page.el('[data-integrity-action="trash-original"]').dispatchEvent(domEvent('click', true));
  await settled();
  answer(old);
  await settled();
  page.answers[STATE_READ] = old;
  await page.back();
  assert.deepStrictEqual([page.state.integrity.checked_at_ms, page.el('#integrity').dataset.verdict, page.el('[data-integrity-action="trash-original"]') === null],
    [5000, 'ok', true]);

  // A check of the originals makes a receipt newer, too, though the scan is the same.
  const seen = await openWell();
  seen.answers[STATE_READ] = new Promise(resolve => { answer = resolve; });
  await seen.back();
  const verified = (at) => integrityWith({ checksums: { verified_at_ms: at, verified: 1, mismatched: 0 } });
  seen.answers['/app/health/api/integrity/verify-originals'] = { status: 'ok', integrity: verified(9000).integrity };
  await press(seen, '[data-integrity-action="verify-originals"]');
  assert.strictEqual(seen.state.integrity.checksums.verified_at_ms, 9000);
  answer(verified(2000));
  await settled();
  assert.strictEqual(seen.state.integrity.checksums.verified_at_ms, 9000);
});

const press = async (page, selector) => {
  const button = page.el(selector);
  assert.ok(button, selector);
  if (button.onclick) button.onclick();
  else button.dispatchEvent(domEvent('click', true));
  await settled();
};
const pressAction = (action) => (page) => press(page, `[data-integrity-action="${action}"]`);
const shownText = (page, selector) => page.doc.querySelectorAll(selector).filter(el => !el.hidden).map(el => el.textContent).join('');
const integritySaid = (page) => shownText(page, '[data-integrity-result]') + shownText(page, '#integrityActionStatus');
const olderWork = (extra) => stateWith({ work: { inventory: { as_of_ms: 1800000000000, holds: [], bands: [], unreadable: [], complete: true },
  backfill: { paused: false, landed_segments: 4, interpreted_segments: 1, owed_segments: 3 }, history_confirmed: false, confirmation_available: true, ...extra } });
const privacyState = (consented) => ({ private: false, consented, filesystem_type: 'fat', message: consented ? 'chosen' : 'unprotected' });
const checkedBrain = (observed) => blockedBrain({ evidence: { observed_at: observed }, action: { label: 'check again', refresh: true } });
const heldWork = (...holds) => olderWork({ thinking_available: true, inventory: { as_of_ms: 1800000000000, holds, bands: [], unreadable: [], complete: true } });
const unitHold = (unit, day = '20261120') => ({ retry_unit: unit, day, reason: 'analysis_failed' });

// A change of the integrity card on the page. `after` is the next receipt, and
// `lists` what the settings lists hold once the change is made.
const cardChange = (route, action, before, after, { lists = {}, done, gone } = {}) => {
  const receipt = (extra) => integrityWith({ state: extra.findings?.length ? 'needs_attention' : 'ok', ...extra });
  return {
    route: `/app/health/api/${route}`, press: pressAction(action), said: integritySaid, done, gone,
    before: { [STATE_READ]: receipt(before), '/app/settings/api/facets': { facets: [] }, '/app/settings/api/trash': { items: [], stopped: [] } },
    after: { [STATE_READ]: receipt({ checked_at_ms: 2000, ...after }), ...lists },
    reply: { status: 'ok', integrity: receipt({ checked_at_ms: 2000, ...after }).integrity },
  };
};
const inTrash = (row) => ({ lists: { '/app/settings/api/trash': { items: [row], stopped: [] } } });
const damagedLines = damagedFinding({ kind: 'damaged_transcript_jsonl', path: 'chronicle/20261120/desktop/090000_60/mic_audio.jsonl', valid_lines: 3, damaged_lines: 1 });
const olderMissing = (...segments) => ({ older_missing_originals: segments.map(segment => missingFinding({ kind: undefined, segment, path: `chronicle/20261120/desktop/${segment}/audio.flac` })) });

// The changes a read of the page can show, on the whole page. `done` is what
// the page says of one that was made.
const READABLE = {
  'allowing older work': {
    route: '/app/settings/api/config', reply: TOOK.settings,
    before: { [STATE_READ]: olderWork() }, after: { [STATE_READ]: olderWork({ history_confirmed: true }) },
    press: async (page) => {
      await press(page, '[data-work-allow]');
      await press(page, '[data-work-allow-confirm-btn]');
    },
    said: page => shownText(page, '[data-work-action-result]'),
    done: page => word(page, 'journal.window.health.visible.text.older.work.is.allowed.to.use'),
  },
  'pausing older work': {
    route: '/app/health/api/work/pause-backfill', reply: TOOK.pause,
    before: { [STATE_READ]: olderWork() },
    after: { [STATE_READ]: olderWork({ backfill: { paused: true, landed_segments: 4, interpreted_segments: 1, owed_segments: 3 } }) },
    press: page => press(page, '[data-work-backfill-toggle]'),
    said: page => shownText(page, '[data-work-backfill-result]'),
    drawn: page => page.state.work.backfill.paused,
  },
  'the folder privacy choice': {
    route: '/app/health/api/storage-privacy/consent', reply: privacyState(true),
    before: { [STATE_READ]: stateWith({ storage_privacy: privacyState(false) }) }, after: { [STATE_READ]: stateWith({ storage_privacy: privacyState(true) }) },
    press: page => press(page, '[data-storage-privacy-consent]'),
    said: page => shownText(page, '[data-storage-privacy-result]'),
    drawn: page => page.el('[data-storage-privacy-consent]').hidden,
  },
  'a check of thinking': {
    // The check has only been asked for by then, so the reply says what was known before.
    route: '/app/health/api/brain/check', reply: { ok: true, brain: checkedBrain('first').brain },
    before: { [INFO_READ]: checkedBrain('first') }, after: { [INFO_READ]: checkedBrain('second') },
    press: page => press(page, '#brainCheckBtn'),
    said: page => shownText(page, '[data-brain-check-note]'),
    drawn: page => page.reading('brain').evidence.observed_at === 'second',
  },
  'a check': cardChange('integrity/check', 'check-now', {}, {}),
  'a check of the originals': cardChange('integrity/verify-originals', 'verify-originals', { checksums: { verified_at_ms: 500 } },
    { checked_at_ms: 1000, checksums: { verified_at_ms: 1500 } }),
  'moving a damaged original to trash': cardChange('integrity/trash-original', 'trash-original', { findings: [emptyOriginal()] }, {},
    { ...inTrash(audioInTrash()), done: page => word(page, 'journal.window.health.integrity.finding.trash.original.done') }),
  'moving a failed upload to trash': cardChange('integrity/observer-failed/trash', 'trash-quarantined-ingest', { findings: [failedUpload] }, {},
    { ...inTrash(trashRow('quarantined_ingest', { day: '20261120', segment: '090000_60', file: 'one.bin' })),
      done: page => word(page, 'journal.window.health.integrity.finding.quarantined.ingest.done') }),
  'listing a facet': cardChange('integrity/facets/add', 'facet-add', { findings: [oldFacet] }, {},
    { lists: { '/app/settings/api/facets': { facets: [{ name: 'garden' }] } },
      done: page => messageOf(page.context, 'journal.window.health.integrity.finding.undeclared.facet.added', [['facet', 'garden']]) }),
  'moving a facet folder to trash': cardChange('integrity/facets/discard', 'facet-discard', { findings: [oldFacet] }, {},
    { ...inTrash(trashRow('facet', { name: 'garden' })),
      done: page => messageOf(page.context, 'journal.window.health.integrity.finding.undeclared.facet.trashed', [['facet', 'garden']]) }),
};

// `change` on a page of its own. Its questions are answered yes, but for the
// one about a change that may be done already.
async function openChange(change) {
  const page = await openWell(change.before);
  const again = word(page, 'journal.window.shared.write.again.question');
  page.again = 0;
  page.context.window.SolQuestion.ask = async ({ message }) => {
    if (message !== again) return true;
    page.again += 1;
    return null;
  };
  page.land = () => Object.assign(page.answers, change.after);
  page.unconfirmed = () => change.said(page) === word(page, 'journal.window.shared.write.unconfirmed');
  page.told = () => change.said(page) === (change.done ? change.done(page) : '') && (!change.drawn || change.drawn(page));
  page.free = () => page.doc.querySelectorAll('button').every(button => button.getAttribute('aria-busy') !== 'true' && button.getAttribute('aria-disabled') !== 'true');
  return page;
}

test('a read that shows an unconfirmed change takes "couldn\'t confirm" away and says what was done', async () => {
  for (const [name, change] of Object.entries(READABLE)) {
    const page = await openChange(change);
    page.answers[change.route] = 500;
    await change.press(page);
    assert.ok(page.unconfirmed(), `${name}: ${change.said(page)}`);
    await page.back();
    assert.ok(page.unconfirmed(), `${name}: a read that does not show it leaves the line`);
    page.land();
    await page.back();
    assert.ok(page.told(), `${name}: ${change.said(page)}`);
    assert.strictEqual(page.count(change.route), 1, name);
  }
});

test('a check that a later read showed is closed, so the next press starts another without a question', async () => {
  for (const name of ['a check', 'a check of the originals', 'a check of thinking']) {
    const change = READABLE[name];
    const page = await openChange(change);
    page.answers[change.route] = 500;
    await change.press(page);
    await change.press(page);
    assert.deepStrictEqual([page.count(change.route), page.again], [1, 1], `${name}: no read has shown it, so the owner is asked`);
    page.land();
    await page.back();
    await change.press(page);
    assert.deepStrictEqual([page.count(change.route), page.again], [2, 1], name);
  }
});

test('the settings lists are read with the page only while a change that needs them is open', async () => {
  const change = READABLE['moving a damaged original to trash'];
  const page = await openChange(change);
  const lists = () => page.count('/app/settings/api/trash');
  await page.back();
  assert.strictEqual(lists(), 0);
  page.answers[change.route] = 500;
  await change.press(page);
  const read = lists();
  page.land();
  await page.back();
  assert.strictEqual(lists(), read + 1);
  await page.back();
  assert.strictEqual(lists(), read + 1);
});

test('while an action of the integrity card is out, a new receipt waits for it and the card is drawn when it ends', async () => {
  const issue = { state: 'needs_attention', findings: [{ tier: 1, kind: 'search_index_issue', search_reason: 'edges_failed' }] };
  const kinds = [
    ['/app/health/api/integrity/check', 'check-now', {}, { ...issue, checked_at_ms: 2000 }],
    ['/app/health/api/search/update', 'search-update', issue, { state: 'ok', findings: [], checked_at_ms: 3000 }],
  ];
  for (const [route, action, before, after] of kinds) {
    const page = await openWell({ [STATE_READ]: integrityWith(before) });
    let answer;
    page.answers[route] = new Promise(resolve => { answer = resolve; });
    await pressAction(action)(page);
    const button = page.el(`[data-integrity-action="${action}"]`);
    const verdict = page.el('#integrity').dataset.verdict;
    page.answers[STATE_READ] = integrityWith(after);
    await page.back();
    assert.ok(page.el(`[data-integrity-action="${action}"]`) === button && page.el('#integrity').dataset.verdict === verdict);
    answer(403);
    await settled();
    assert.strictEqual(page.el('#integrity').dataset.verdict, after.state);
  }
});

test('while one integrity action is out the others are marked busy, and pressing one asks and sends nothing', async () => {
  const page = await openWell({ [STATE_READ]: integrityWith({ state: 'needs_attention', findings: [emptyOriginal(), oldFacet] }) });
  let asked = 0;
  page.context.window.SolQuestion.ask = async () => { asked += 1; return true; };
  let answer;
  page.answers['/app/health/api/integrity/check'] = new Promise(resolve => { answer = resolve; });
  await pressAction('check-now')(page);
  const buttons = () => page.doc.querySelectorAll('[data-integrity-action]').map(button => button.getAttribute('aria-disabled') === 'true');
  assert.ok(buttons().length > 3 && buttons().every(Boolean));
  await pressAction('trash-original')(page);
  assert.deepStrictEqual([asked, page.count('/app/health/api/integrity/trash-original')], [0, 0]);
  answer(500);
  await settled();
  assert.ok(!buttons().some(Boolean));
  // An open question keeps the others from being pressed, too.
  let say;
  page.context.window.SolQuestion.ask = () => new Promise(resolve => { say = resolve; });
  await pressAction('trash-original')(page);
  assert.ok(buttons().every(Boolean));
  say(null);
  await settled();
  assert.ok(!buttons().some(Boolean));
  assert.strictEqual(page.count('/app/health/api/integrity/trash-original'), 0);
});

// ========== A grouped row counts its own press ==========

test('a step whose answer says nothing of it stops the row, as a lost one does', async () => {
  const env = groupedRetries(['u1', 'u2']);
  env.setRespond(async () => ({ ok: true, json: async () => ({}) }));
  await env.press();
  assert.deepStrictEqual(sentUnits(env), ['u1']);
  assert.strictEqual(env.said(), `${counted(env, 0, 2)} ${unconfirmedText(env.context)} ${notSentText(env.context)}`);
});

// Three steps on one row, of which the second gets no answer in time.
async function lateSecond(reply) {
  const env = groupedRetries(['u1', 'u2', 'u3']);
  const clock = manualClock();
  env.context.Date = class extends Date { static now() { return 1800000000000 + clock.now(); } };
  env.context.state.work.inventory.as_of_ms = 1800000000000;
  Object.assign(env.context.window, { setTimeout: clock.setTimeout, clearTimeout: clock.clearTimeout });
  let answer;
  env.setRespond(async (route, body) => {
    if (body.unit === 'u2') {
      await new Promise(resolve => { answer = resolve; });
      return reply;
    }
    return { ok: true, json: async () => TOOK.retry };
  });
  env.press();
  await settled();
  for (let i = 0; i < 14; i += 1) {
    clock.advance(5000);
    await settled();
  }
  return { env, answer };
}

test('a change that a late answer told of is not told again by the next read', async () => {
  const change = READABLE['moving a damaged original to trash'];
  const page = await openChange(change);
  let answer;
  page.answers[change.route] = () => new Promise(resolve => { answer = resolve; });
  await change.press(page);
  await page.stay(310000);
  assert.ok(page.unconfirmed(), change.said(page));
  page.land();
  answer(change.reply);
  await settled();
  assert.ok(page.told(), change.said(page));
  let closed = 0;
  const { SolWrites } = page.context.window;
  const { settled: close } = SolWrites;
  page.context.window.SolWrites = { ...SolWrites, settled: (...args) => { closed += 1; return close(...args); } };
  await page.back();
  assert.ok(page.told(), change.said(page));
  assert.strictEqual(closed, 0);
});

test('a late answer for one step counts the whole row again', async () => {
  const cases = [
    [{ ok: true, json: async () => TOOK.retry }, 2],
    [{ ok: false, status: 400, json: async () => ({ status: 'error', reason_code: 'reprocess_past_only', error: 'only past days' }) }, 1],
  ];
  for (const [reply, saved] of cases) {
    const { env, answer } = await lateSecond(reply);
    assert.strictEqual(env.said(), `${counted(env, 1, 3)} ${unconfirmedText(env.context)} ${notSentText(env.context)}`);
    answer();
    await settled();
    assert.ok(env.said().startsWith(counted(env, saved, 3)), env.said());
    assert.deepStrictEqual(sentUnits(env), ['u1', 'u2']);
  }
});

test('work that ran and left the list while its row was being sent is not counted, and the rest still is', async () => {
  const env = groupedRetries(['u1', 'u2', 'u3']);
  let answer;
  env.setRespond(async (route, body) => {
    if (body.unit === 'u3') await new Promise(resolve => { answer = resolve; });
    return { ok: true, json: async () => TOOK.retry };
  });
  env.press();
  await settled();
  const { inventory } = env.context.state.work;
  inventory.holds = inventory.holds.slice(1);
  env.render();
  answer();
  await settled();
  assert.strictEqual(env.said(), counted(env, 2, 2));

  // The same for one that an earlier press saved.
  const later = groupedRetries(['u1', 'u2', 'u3']);
  later.lost.add('u2');
  await later.press();
  later.answer = true;
  later.setRespond(async (route, body) => {
    if (body.unit === 'u2') await new Promise(resolve => { answer = resolve; });
    return { ok: true, json: async () => TOOK.retry };
  });
  later.press();
  await settled();
  const left = later.context.state.work.inventory;
  left.holds = left.holds.slice(1);
  later.render();
  answer();
  await settled();
  assert.strictEqual(later.said(), counted(later, 2, 2));
});

test('work the journal still holds is told in its words, and asking again is the owner\'s to say', async () => {
  const env = groupedRetries(['u1']);
  env.setRespond(async () => heldReply('this work is still held'));
  await env.press();
  assert.strictEqual(env.said(), 'this work is still held');
  await env.press();
  assert.deepStrictEqual([env.asked, sentUnits(env)], [1, ['u1']]);
  env.answer = true;
  await env.press();
  assert.deepStrictEqual([env.asked, sentUnits(env)], [2, ['u1', 'u1']]);

  // Declined for one, it is still asked for the next.
  const two = groupedRetries(['u1', 'u2']);
  two.setRespond(async () => heldReply('this work is still held'));
  await two.press();
  await two.press();
  assert.deepStrictEqual([two.asked, sentUnits(two)], [2, ['u1', 'u2']]);
});

// ========== The headline while the page is being read ==========

const DEVICES_READ = '/app/network/api/clients';
const GLANCE_READS = { [INFO_READ]: PAGE_READS[INFO_READ], [STATE_READ]: PAGE_READS[STATE_READ],
  [DEVICES_READ]: PAGE_READS[DEVICES_READ], [BACKUP_READ]: okBackup() };
const NOT_KNOWN = { [INFO_READ]: 'HEALTH_GLANCE_BRAIN_UNAVAILABLE', [STATE_READ]: 'HEALTH_GLANCE_WORK_UNAVAILABLE',
  [DEVICES_READ]: 'HEALTH_GLANCE_DEVICES_UNAVAILABLE', [BACKUP_READ]: 'HEALTH_GLANCE_BACKUP' };
const warns = (page) => page.el('#healthGlance').classList.contains('glance-attention');
const headline = (page) => [page.glance(), warns(page)];
// A page whose reads wait until the case answers them. Every read of a part gets
// the same answer, whenever it was asked.
async function openWaiting(routes = Object.keys(GLANCE_READS)) {
  const answer = {};
  const page = await openHealth({ ...GLANCE_READS,
    ...Object.fromEntries(routes.map(route => [route, new Promise(resolve => { answer[route] = resolve; })])) });
  page.answer = async (route, value = GLANCE_READS[route]) => {
    answer[route](value);
    await settled();
  };
  page.report = async () => {
    page.say('supervisor', { event: 'status', services: [{ name: 'cortex' }], crashed: [], queues: {} });
    page.say('cortex', IDLE_THINKING);
    await settled();
  };
  return page;
}

test('the open view follows cold and refreshing checks to completion and keeps failures visible', async () => {
  const media = '/app/health/api/media-backlog';
  for (const cold of [true, false]) {
    const page = await openWaiting([STATE_READ]);
    const checking = cold ? { state: 'checking' } : { refreshing_age_seconds: 86400, not_sensed: 37 };
    page.answers[media] = { segment_backlog: checking };
    await page.report();
    await page.answer(STATE_READ, stateWith({ search_index: { state: cold ? 'checking' : 'ok', text: cold ? 'checking' : 'caught up', index: checking } }));
    assert.strictEqual(page.glance(), 'HEALTH_GLANCE_CHECKING');
    if (!cold) {
      const segment = page.el('#mediaBacklogLine').textContent;
      const search = page.el('#backlogVerdict .backlog-search-line').textContent;
      assert.match(segment, /37.*last segment check started .+checking again/);
      assert.match(search, /caught up.*last search check started .+checking again/);
    }
    page.answers[STATE_READ] = GLANCE_READS[STATE_READ];
    await page.advance(5000);
    assert.strictEqual(page.glance(), 'HEALTH_GLANCE_CHECKING');
    const count = page.count(STATE_READ);
    page.answers[media] = { segment_backlog: { not_sensed: 0, errors: [] } };
    await page.advance(5000);
    assert.strictEqual(page.glance(), 'HEALTH_GLANCE_OK');
    assert.strictEqual(page.count(STATE_READ), count);
  }
  const page = await openWaiting([STATE_READ]);
  page.answers[media] = { segment_backlog: { not_sensed: 0, errors: ['unreadable day'] } };
  await page.report();
  await page.answer(STATE_READ);
  assert.strictEqual(page.glance(), 'HEALTH_GLANCE_WORK_UNAVAILABLE');
});

test('the headline says it is checking until every part has answered, whichever is last', async () => {
  const LIVE = 'the live status';
  const parts = [LIVE, ...Object.keys(GLANCE_READS)];
  for (const last of parts) {
    const page = await openWaiting();
    assert.deepStrictEqual(headline(page), ['HEALTH_GLANCE_CHECKING', false]);
    for (const part of [...parts.filter(item => item !== last), last]) {
      if (part === LIVE) await page.report(); else await page.answer(part);
      assert.deepStrictEqual(headline(page), [part === last ? 'HEALTH_GLANCE_OK' : 'HEALTH_GLANCE_CHECKING', false], `${part} in, ${last} last`);
    }
    assert.strictEqual(page.el('#healthGlanceSentence').textContent, word(page, 'journal.window.home.health.ready'));
  }
});

test('a problem that is known is said while other parts are still out', async () => {
  const page = await openWaiting();
  const text = 'search needs attention';
  await page.answer(STATE_READ, stateWith({ search_index: { state: 'failing', text } }));
  assert.deepStrictEqual([...headline(page), page.el('#healthGlanceSentence').textContent], ['HEALTH_GLANCE_BRAIN_ATTENTION', true, text]);
  // So is a part that isn't known.
  for (const [route, key] of Object.entries(NOT_KNOWN)) {
    const failed = await openWaiting(Object.keys(GLANCE_READS).filter(item => item !== route));
    failed.answers[route] = 500;
    await failed.show(false);
    await failed.show(true);
    assert.deepStrictEqual(headline(failed), [key, true], route);
  }
});

test('a part that fails is unavailable in the headline until an answer comes', async () => {
  for (const [route, key] of Object.entries(NOT_KNOWN)) {
    const page = await openWell({ [route]: 500 });
    assert.deepStrictEqual(headline(page), [key, true], route);
    page.answers[route] = GLANCE_READS[route];
    await page.stay(65000);
    assert.deepStrictEqual(headline(page), ['HEALTH_GLANCE_OK', false], `${route} answered`);
  }
});

test('a part still out after thirty seconds is unavailable until its answer comes', async () => {
  // The state may take a minute, so its read is still out here.
  const page = await openWaiting([STATE_READ]);
  await page.report();
  page.stay = async (ms) => {
    for (let left = ms; left > 0; left -= 5000) {
      page.clock.advance(5000);
      await page.report();
    }
  };
  await page.stay(25000);
  assert.deepStrictEqual(headline(page), ['HEALTH_GLANCE_CHECKING', false]);
  await page.stay(10000);
  assert.deepStrictEqual([...headline(page), page.el('[data-health-state-error]').hidden, page.count(STATE_READ)],
    ['HEALTH_GLANCE_WORK_UNAVAILABLE', true, false, 1]);
  assert.ok(page.el('#healthGlanceSentence').hidden && page.el('#backlogVerdict').hidden);
  assert.ok(page.el('#integrityHeadline').hidden);
  assert.strictEqual(page.el('#integrityActions').children.length, 0);
  await page.answer(STATE_READ);
  assert.ok(!page.el('#healthGlanceSentence').hidden && !page.el('#backlogVerdict').hidden);
  assert.ok(!page.el('#integrityHeadline').hidden);
  assert.deepStrictEqual([...headline(page), page.el('[data-health-state-error]').hidden, page.count(STATE_READ)],
    ['HEALTH_GLANCE_OK', false, true, 1]);
});

test('only an answer saying the saved check is unavailable offers to replace it', async () => {
  const page = await openWaiting([STATE_READ]);
  await page.report();
  await page.advance(31000);
  assert.ok(page.el('#integrityHeadline').hidden);
  assert.strictEqual(page.el('#integrityActions').children.length, 0);
  await page.answer(STATE_READ, stateWith({ integrity: { state: 'unavailable' } }));
  assert.ok(page.el('[data-health-state-error]').hidden);
  assert.ok(!page.el('#integrityHeadline').hidden);
  assert.ok(page.el('#integrityActions').querySelector('[data-integrity-action="check-now"]'));
});

test('the thirty seconds count from the read of this visit, and an earlier read that ends says nothing', async () => {
  for (const route of [INFO_READ, STATE_READ]) {
    const page = await openWell({ [route]: NO_ANSWER });
    await page.stay(20000);
    await page.lock(true);
    await page.lock(false);
    assert.strictEqual(page.count(route), 2);
    await page.stay(20000);
    assert.deepStrictEqual(headline(page), ['HEALTH_GLANCE_CHECKING', false], route);
    await page.stay(15000);
    assert.deepStrictEqual(headline(page), [NOT_KNOWN[route], true], route);
  }
});

test('a good headline stays through a return until its reads end, and never says it is checking again', async () => {
  const page = await openWell();
  for (const route of [INFO_READ, STATE_READ]) page.answers[route] = NO_ANSWER;
  await page.lock(true);
  await page.lock(false);
  for (let at = 0; at < 160000; at += 20000) {
    assert.deepStrictEqual(headline(page), ['HEALTH_GLANCE_OK', false], `${at / 1000} s`);
    await page.stay(20000);
  }
  await page.stay(30000);
  assert.deepStrictEqual(headline(page), ['HEALTH_GLANCE_WORK_UNAVAILABLE', true]);
});

test('a search problem leads the headline only while the state it came with holds', async () => {
  const text = 'search needs attention';
  const failing = stateWith({ search_index: { state: 'failing', text } });
  const hold = (page) => page.say('supervisor', { event: 'status', services: [{ name: 'cortex' }], held: [{ partition: 'daily', reasons: ['root_live'] }], queues: { daily: 1 } });
  const page = await openWell({ [STATE_READ]: failing });
  const line = page.el('#backlogVerdict .backlog-search-line');
  hold(page);
  assert.deepStrictEqual([...headline(page), line.textContent, line.hidden], ['HEALTH_GLANCE_BRAIN_ATTENTION', true, text, false]);
  page.answers[STATE_READ] = 500;
  await page.back();
  assert.deepStrictEqual([...headline(page), line.hidden], ['HEALTH_GLANCE_WORK_UNAVAILABLE', true, true]);
  hold(page);
  assert.deepStrictEqual(headline(page), ['HEALTH_GLANCE_WORK_HELD', true]);
  page.answers[STATE_READ] = failing;
  await page.back();
  assert.deepStrictEqual([...headline(page), line.hidden], ['HEALTH_GLANCE_BRAIN_ATTENTION', true, false]);
});

// What the journal says of the days behind, with one that keeps failing.
const backlogWith = (extra) => ({ backlog: { ...PAGE_READS[STATE_READ].backlog, ...extra } });
const failingDay = () => backlogWith({ verdict: 'one day needs help', stuck_rows: [{ day: '20260104', reason: 'a processing step keeps failing' }] });

// Two pieces of work a retry could finish, in a list that is good for an hour.
function asideState(page, extra) {
  const now = vm.runInContext('Date.now()', page.context);
  return stateWith({ work: { ...PAGE_READS[STATE_READ].work, inventory: { days_inspected: 1, days_total: 1, complete: true, bands: [], unreadable: [],
    as_of_ms: now, next_pass_ms: now + 3600000, holds: ['u1', 'u2'].map((unit, i) => ({ retry_unit: unit, day: `2026010${i + 2}`, reason: 'analysis_failed' })) } }, ...extra });
}
const noteOf = (page) => {
  const note = page.el('#healthGlanceNote');
  return note.hidden ? null : note.querySelector('span').textContent;
};
const twoAside = (page) => page.context.window.JournalI18n.render('journal.window.health.glance.work.retry',
  [['count', '2'], ['quantity', page.context.window.JournalI18n.cardinalQuantity(2)]]);
async function openAside(extra) {
  const page = await openWell();
  page.answers[STATE_READ] = asideState(page, extra);
  await page.back();
  return page;
}

test('work that can be tried again is a note under the good line, and a warning only for a day that keeps failing', async () => {
  const page = await openAside();
  assert.deepStrictEqual([...headline(page), noteOf(page)], ['HEALTH_GLANCE_OK', false, twoAside(page)]);
  assert.strictEqual(page.el('#healthGlanceNote a').getAttribute('href'), '#processingHolds');

  // What is wrong still leads.
  page.say('supervisor', { event: 'status', services: [{ name: 'cortex' }], held: [{ partition: 'daily', reasons: ['root_live'] }], queues: { daily: 1 } });
  assert.deepStrictEqual([...headline(page), noteOf(page)], ['HEALTH_GLANCE_WORK_HELD', true, null]);
  page.report();
  page.answers[STATE_READ] = asideState(page, { search_index: { state: 'failing', text: 'search needs attention' } });
  await page.back();
  assert.deepStrictEqual(headline(page), ['HEALTH_GLANCE_BRAIN_ATTENTION', true]);

  const days = await openAside(failingDay());
  assert.deepStrictEqual([...headline(days), noteOf(days)], ['HEALTH_GLANCE_WORK_RETRY', true, null], 'one place says it');
});

test('an old count of work to try again is neither a note nor the headline', async () => {
  const ways = {
    'the journal answers with an error': async (page) => { page.answers[STATE_READ] = 500; await page.back(); },
    'one read is missed, and three minutes go by': async (page) => {
      page.answers[STATE_READ] = 503;
      await page.back();
      await page.stay(170000);
      assert.deepStrictEqual([...headline(page), noteOf(page)], ['HEALTH_GLANCE_OK', false, twoAside(page)], 'not before');
      await page.stay(15000);
    },
    'the live status is lost': async (page) => { page.say('supervisor', { event: 'status-error' }); },
  };
  for (const [way, lose] of Object.entries(ways)) {
    for (const extra of [{}, failingDay()]) {
      if (extra.backlog && way.startsWith('one read')) continue;
      const page = await openAside(extra);
      await lose(page);
      // A day that keeps failing is known from the state, not from the live status.
      const known = extra.backlog && way === 'the live status is lost';
      assert.deepStrictEqual([...headline(page), noteOf(page)], [known ? 'HEALTH_GLANCE_WORK_RETRY' : 'HEALTH_GLANCE_WORK_UNAVAILABLE', true, null], way);
    }
  }
});

const workWith = (extra) => ({ work: { ...PAGE_READS[STATE_READ].work, ...extra } });

test('a day that keeps failing leads the headline and is on the list, whatever else holds that day', async () => {
  const reason = 'a processing step keeps failing';
  for (const other of [null, 'corrupt_input', 'no_audio_stream', 'awaits_owner', 'segment_prerequisites', 'spending_confirmation']) {
    const holds = other ? [{ day: '20260104', reason: other, count: 1, first: { segment: '090000_60', stream: 'desk' } }] : [];
    const page = await openWell({ [STATE_READ]: stateWith({ ...workWith({ inventory: { ...PAGE_READS[STATE_READ].work.inventory, holds } }), ...failingDay() }) });
    assert.deepStrictEqual([...headline(page), noteOf(page)], ['HEALTH_GLANCE_WORK_RETRY', true, null], `${other}`);
    const row = page.doc.querySelectorAll('.held-work-row').find(item => item.querySelector('p').textContent.includes(reason));
    assert.ok(row && !row.querySelector('button').hidden, `${other}`);
  }
});

test('an answer that says it does not know never ends in the good line', async () => {
  const verdict = 'no recent answer about the days behind';
  const summary = (state, not_yet = null, extra = {}) => backlogWith({ verdict, not_yet, freshness: { state, generated_at: null }, ...extra });
  const degraded = (extra = {}) => summary('fresh', null, {
    verdict: 'estado incierto sobre los dias pendientes',
    freshness: { state: 'fresh', generated_at: '2027-01-15T00:00:00Z' },
    degraded: true,
    ...extra,
  });
  const unlisted = workWith({ inventory: null });
  const said = (page) => [...headline(page), page.el('#healthGlanceSentence').textContent];
  const opened = async (extra) => openWell({ [STATE_READ]: stateWith(extra) });
  const good = ['HEALTH_GLANCE_OK', false];

  for (const state of ['stale', 'unknown']) {
    const page = await opened(summary(state));
    assert.deepStrictEqual(said(page), ['HEALTH_GLANCE_BRAIN_ATTENTION', true, verdict], state);
    page.answers[STATE_READ] = PAGE_READS[STATE_READ];
    await page.back();
    assert.deepStrictEqual(headline(page), good, state);
  }
  // A fresh degraded reading keeps its real age and still never ends in the
  // good line, without inferring anything from translated text.
  {
    const freshDegraded = degraded();
    const page = await opened(freshDegraded);
    assert.deepStrictEqual(said(page), ['HEALTH_GLANCE_BRAIN_ATTENTION', true, freshDegraded.backlog.verdict], 'fresh degraded');
    // Priority-slot pin: stays above unlisted work inventory and active-agent catch-up.
    assert.deepStrictEqual(
      said(await opened({ ...freshDegraded, ...unlisted })),
      ['HEALTH_GLANCE_BRAIN_ATTENTION', true, freshDegraded.backlog.verdict],
      'fresh degraded over null inventory',
    );
    const activeControl = await opened({});
    sayRunning(activeControl);
    assert.deepStrictEqual(headline(activeControl), ['HEALTH_GLANCE_CATCHING_UP', false], 'active control');
    const catchingUp = await opened(freshDegraded);
    sayRunning(catchingUp);
    assert.deepStrictEqual(
      said(catchingUp),
      ['HEALTH_GLANCE_BRAIN_ATTENTION', true, freshDegraded.backlog.verdict],
      'fresh degraded over catching up',
    );
    // Next good pass recovers (both explicit degraded: false and old replies without degraded).
    for (const recovered of [stateWith(backlogWith({ degraded: false })), PAGE_READS[STATE_READ]]) {
      page.answers[STATE_READ] = stateWith(freshDegraded);
      await page.back();
      assert.deepStrictEqual(said(page), ['HEALTH_GLANCE_BRAIN_ATTENTION', true, freshDegraded.backlog.verdict]);
      page.answers[STATE_READ] = recovered;
      await page.back();
      assert.deepStrictEqual(headline(page), good);
    }
    // Non-boolean degraded values on a fresh reply never falsely trigger attention.
    for (const nonBool of ['true', 1, null, false]) {
      assert.deepStrictEqual(headline(await opened(backlogWith({ degraded: nonBool }))), good, String(nonBool));
    }
  }
  assert.deepStrictEqual(headline(await opened(unlisted)), ['HEALTH_GLANCE_WORK_UNAVAILABLE', true]);
  // Before the first night there is nothing to know yet.
  for (const not_yet of ['first_night', 'awaiting_engine']) {
    assert.deepStrictEqual(headline(await opened({ ...summary('unknown', not_yet), ...unlisted })), good, not_yet);
    assert.deepStrictEqual(headline(await opened({ ...degraded({ not_yet }), ...unlisted })), good, `${not_yet} degraded`);
  }
  // What is known to be wrong still leads (including over fresh degraded with freshness kept fresh).
  const text = 'search needs attention';
  assert.deepStrictEqual(said(await opened({ ...summary('stale'), ...unlisted, search_index: { state: 'failing', text } })), ['HEALTH_GLANCE_BRAIN_ATTENTION', true, text]);
  assert.deepStrictEqual(said(await opened({ ...degraded(), search_index: { state: 'failing', text } })), ['HEALTH_GLANCE_BRAIN_ATTENTION', true, text], 'failing search over fresh degraded');
  assert.deepStrictEqual(
    headline(await opened({ ...degraded(), integrity: { ...PAGE_READS[STATE_READ].integrity, state: 'needs_attention', findings: [emptyOriginal()] } })),
    ['HEALTH_GLANCE_INTEGRITY_ATTENTION', true],
    'urgent integrity over fresh degraded',
  );
  assert.deepStrictEqual(
    headline(await opened({ backlog: { ...degraded().backlog, stuck_rows: failingDay().backlog.stuck_rows } })),
    ['HEALTH_GLANCE_WORK_RETRY', true],
    'failing day over fresh degraded',
  );
});

test('a check of thinking reads as one for thirty seconds, and then as unavailable until it has ended', async () => {
  const checking = ['HEALTH_GLANCE_CHECKING', false];
  const late = ['HEALTH_GLANCE_BRAIN_UNAVAILABLE', true];
  const page = await openWell({ [INFO_READ]: brainAs('checking', 'first') });
  assert.deepStrictEqual(headline(page), checking);
  await page.stay(20000);
  assert.deepStrictEqual(headline(page), checking);
  await page.stay(10000);
  assert.deepStrictEqual(headline(page), late);
  // The journal saying so once more is no new check.
  await page.back();
  assert.deepStrictEqual(headline(page), late);
  // A press is.
  page.answers[CHECK_ROUTE] = { ok: true, brain: brainAs('checking', 'first').brain };
  await press(page, '#brainCheckBtn');
  assert.deepStrictEqual(headline(page), checking);
  await page.stay(30000);
  assert.deepStrictEqual(headline(page), late);
  page.answers[INFO_READ] = brainAs('ready', 'second');
  await page.back();
  assert.deepStrictEqual(headline(page), ['HEALTH_GLANCE_OK', false]);
});

test('how a check of thinking ended is read within thirty seconds, with nobody at the page', async () => {
  const good = ['HEALTH_GLANCE_OK', false];
  // Over soon after the page opened, or after a read that found one going on.
  for (const opened of ['checking', 'ready']) {
    const page = await openWell({ [INFO_READ]: brainAs(opened, 'first') });
    if (opened === 'ready') {
      page.answers[INFO_READ] = brainAs('checking', 'first');
      await page.back();
    }
    assert.deepStrictEqual(headline(page), ['HEALTH_GLANCE_CHECKING', false], opened);
    page.answers[INFO_READ] = brainAs('ready', 'second');
    for (let at = 10; at <= 200; at += 10) {
      await page.stay(10000);
      const said = headline(page);
      assert.ok(said[0] === good[0] || (at < 30 && said[0] === 'HEALTH_GLANCE_CHECKING'), `${opened}, ${at} s: ${said}`);
    }
  }

  // Asked for by a press, whose reply says what was known before it.
  const page = await openWell({ [INFO_READ]: brainAs('blocked', 'first') });
  page.answers[CHECK_ROUTE] = { ok: true, brain: brainAs('blocked', 'first').brain };
  await press(page, '#brainCheckBtn');
  page.answers[INFO_READ] = brainAs('ready', 'second');
  await page.stay(30000);
  assert.deepStrictEqual([page.reading('brain').state, ...headline(page)], ['ready', ...good]);
  // And then it is read no more often than before.
  const asked = page.count(INFO_READ);
  await page.stay(60000);
  assert.ok(page.count(INFO_READ) <= asked + 1);

  // One that takes longer is unavailable from the thirty seconds to its end.
  const long = await openWell({ [INFO_READ]: brainAs('checking', 'first') });
  await long.stay(60000);
  assert.deepStrictEqual(headline(long), ['HEALTH_GLANCE_BRAIN_UNAVAILABLE', true]);
  long.answers[INFO_READ] = brainAs('ready', 'second');
  await long.stay(20000);
  assert.deepStrictEqual(headline(long), good);
});

test('a few unread days are named under the line, and work that cannot be told apart takes it', async () => {
  const { inventory } = PAGE_READS[STATE_READ].work;
  const unread = { ...inventory, complete: false, days_inspected: 3, days_total: 5 };
  const unknown = ['HEALTH_GLANCE_WORK_UNAVAILABLE', true];
  const days = (...errors) => ({ inventory: { ...unread, unreadable: errors } });
  for (const [work, expected, named] of [
    // The rest of the page still says how it is, and the days are named.
    [days('20260102: no', '20260101: no', '20260101: nor this'), ['HEALTH_GLANCE_OK', false], ['20260101', '20260102']],
    // Every day it looked at, or a thing that has no day: how the work stands isn't known.
    [days('20260101: no', '20260102: no', '20260103: no'), unknown],
    [days('20260101: no', 'an id: no'), unknown],
    [{ retry_errors: ['no'] }, unknown],
    [{ inventory: unread }, ['HEALTH_GLANCE_OK', false]],
  ]) {
    const page = await openWell({ [STATE_READ]: stateWith(workWith(work)) });
    assert.deepStrictEqual(headline(page), expected, JSON.stringify(work));
    const note = page.el('#healthGlanceUnread');
    assert.strictEqual(note.hidden, !named, JSON.stringify(work));
    if (!named) continue;
    const { render, list, dateInSentence } = page.context.window.JournalI18n;
    const shown = named.map(day => dateInSentence(page.context.window.JournalFormat.day(day)));
    assert.strictEqual(note.querySelector('span').textContent, render('journal.window.health.work.unchecked.days', [['days', list(shown)]]));
  }
  // What is known to be wrong still leads.
  const text = 'search needs attention';
  const page = await openWell({ [STATE_READ]: stateWith({ ...workWith({ retry_errors: ['no'] }), search_index: { state: 'failing', text } }) });
  assert.strictEqual(page.el('#healthGlanceSentence').textContent, text);
});

// ========== The page is locked, and unlocked by the same owner ==========

const searchChangeOnPage = (route, action, reason) => {
  const issue = { state: 'needs_attention', findings: [{ tier: 1, kind: 'search_index_issue', search_reason: reason }] };
  return { ...cardChange(route, action, issue, { ...issue, checked_at_ms: 1000 }), reply: TOOK.search(route.replace('search/', '').replace('-', '_')) };
};
const heldSaid = page => shownText(page, '[data-retry-feedback]');
const retried = { route: '/app/health/api/retry-work', reply: TOOK.retry, after: {}, said: heldSaid,
  press: page => press(page, '.held-work-row button') };

// The changes that no read can show, on the whole page. The finding is `gone`, or
// nothing changes, whoever did it.
const UNREADABLE = {
  'setting damaged lines aside': cardChange('integrity/set-aside-lines', 'set-aside-lines', { findings: [damagedLines] }, {}, { gone: true }),
  'recording a missing original': cardChange('integrity/record-missing', 'record-missing', { findings: [missingFinding()] }, {}, { gone: true }),
  'recording one older missing original': cardChange('integrity/record-missing', 'record-older-missing-one', olderMissing('090000_60', '100000_60'), olderMissing('100000_60'), { gone: true }),
  'recording every older missing original': cardChange('integrity/record-missing', 'record-all-older-missing', olderMissing('090000_60', '100000_60'), {}, { gone: true }),
  'a search update': searchChangeOnPage('search/update', 'search-update', 'edges_failed'),
  'clearing removed days from search': searchChangeOnPage('search/clear-removed', 'search-clear-removed', 'retained_prune_guarded'),
  'a search rebuild': searchChangeOnPage('search/rebuild', 'search-rebuild', 'damaged'),
  'one step tried again': { ...retried, before: { [STATE_READ]: heldWork(unitHold('u1')) } },
  'several steps of one day tried again': { ...retried, before: { [STATE_READ]: heldWork(unitHold('u1'), unitHold('u2')) } },
  'everything set aside tried again': {
    ...retried, before: { [STATE_READ]: heldWork(unitHold('u1'), unitHold('u2', '20261121')) },
    press: async (page) => {
      await press(page, '[data-held-retry-all-open]');
      await press(page, '[data-held-retry-all-confirm-button]');
    },
    // It counts while it runs.
    said: page => (page.el('[data-held-retry-all-confirm]').hidden ? shownText(page, '[data-held-retry-all-result]') : ''),
  },
  'one day processed again': { ...retried, route: '/app/health/api/reprocess', reply: TOOK.day,
    before: { [STATE_READ]: heldWork({ day: '20261120', reason: 'thinking_unavailable', count: 2 }) } },
};

const readsOf = page => [STATE_READ, INFO_READ].map(page.count);

// Sends a change and covers the page before its answer comes. The journal makes
// the change at once, or when `late.land` says so.
async function lockedWith(name, change, lands) {
  const page = await openChange(change);
  const late = { answers: [], land: page.land };
  page.answers[change.route] = () => {
    if (lands !== 'after the unlock') page.land();
    return new Promise(resolve => late.answers.push(() => resolve(change.reply)));
  };
  await change.press(page);
  assert.strictEqual(page.count(change.route), 1, name);
  late.answer = async () => {
    late.answers.forEach(fn => fn());
    await settled();
  };
  await page.lock(true);
  const covered = page.doc.body.textContent;
  const read = readsOf(page);
  if (lands === 'behind the lock') await late.answer();
  page.clock.advance(60000);
  await settled();
  assert.ok(page.doc.body.textContent === covered, `${name}: nothing is told behind the lock`);
  assert.deepStrictEqual(readsOf(page), read, `${name}: nor read`);
  await page.lock(false);
  assert.deepStrictEqual(readsOf(page), read.map(count => count + 1), `${name}: the page is read once`);
  assert.ok(page.free(), `${name}: its controls can be used`);
  return { page, late };
}
// Of several, the rest is told as not sent after it.
const saysUnconfirmed = (page, change) => change.said(page).replace(` ${notSentText(page.context)}`, '').endsWith(unconfirmedText(page.context));

test('a page locked and unlocked with nothing out is read once, is current, and takes the next press', async () => {
  const change = READABLE['a check'];
  const page = await openChange(change);
  const read = readsOf(page);
  await page.lock(true);
  page.answers[INFO_READ] = blockedBrain();
  page.answers[STATE_READ] = olderWork({ backfill: { paused: true, landed_segments: 4, interpreted_segments: 1, owed_segments: 3 } });
  await page.advance(120000);
  assert.deepStrictEqual(readsOf(page), read);
  await page.lock(false);
  assert.deepStrictEqual(readsOf(page), read.map(count => count + 1));
  page.report();
  assert.deepStrictEqual([page.glance(), page.state.work.backfill.paused], ['HEALTH_GLANCE_BRAIN_ATTENTION', true]);
  page.answers[change.route] = change.reply;
  await change.press(page);
  assert.deepStrictEqual([page.count(change.route), page.state.integrity.checked_at_ms, page.again], [1, 2000, 0]);
});

test('a change made before a lock is shown as made by the one read after it, and its late answer tells nothing', async () => {
  for (const [name, change] of Object.entries(READABLE)) {
    const { page, late } = await lockedWith(name, change, 'before the lock');
    assert.ok(page.told(), `${name}: ${change.said(page)}`);
    const text = page.doc.body.textContent;
    await late.answer();
    assert.ok(page.doc.body.textContent === text, name);
    assert.strictEqual(page.count(change.route), 1, name);
  }
});

test('a change whose answer comes behind a lock is shown as made by the one read after it', async () => {
  for (const [name, change] of Object.entries(READABLE)) {
    const { page } = await lockedWith(name, change, 'behind the lock');
    assert.ok(page.told(), `${name}: ${change.said(page)}`);
    assert.strictEqual(page.count(change.route), 1, name);
  }
});

test('a change made only after the unlock is unconfirmed until the next return reads it', async () => {
  for (const [name, change] of Object.entries(READABLE)) {
    const { page, late } = await lockedWith(name, change, 'after the unlock');
    assert.ok(saysUnconfirmed(page, change), `${name}: ${change.said(page)}`);
    const text = page.doc.body.textContent;
    late.land();
    await late.answer();
    assert.ok(page.doc.body.textContent === text, `${name}: the late answer tells nothing`);
    const read = readsOf(page);
    await page.back();
    assert.deepStrictEqual(readsOf(page), read.map(count => count + 1), name);
    assert.ok(page.told(), `${name}: ${change.said(page)}`);
    assert.strictEqual(page.count(change.route), 1, name);
  }
});

test('a change that no read shows is never called done after a lock, and is not sent again without a question', async () => {
  for (const [name, change] of Object.entries(UNREADABLE)) {
    for (const lands of ['before the lock', 'behind the lock', 'after the unlock']) {
      const { page, late } = await lockedWith(name, change, lands);
      const gone = change.gone && lands !== 'after the unlock';
      // A finding that went with the read took along what was said on it.
      assert.ok(saysUnconfirmed(page, change) || (gone && change.said(page) === ''), `${name}: ${change.said(page)}`);
      const text = page.doc.body.textContent;
      await late.answer();
      assert.ok(page.doc.body.textContent === text, `${name}: the late answer tells nothing`);
      if (!gone) {
        await change.press(page);
        assert.ok(page.again > 0, name);
      }
      assert.strictEqual(page.count(change.route), 1, name);
    }
  }
});

test('what was open before a lock is still open after it, over a new read', async () => {
  // Older work, and all that is set aside: each asks on the page itself.
  const page = await openWell({ [STATE_READ]: heldWork(unitHold('u1'), unitHold('u2', '20261121')) });
  await press(page, '[data-work-allow]');
  await press(page, '[data-held-retry-all-open]');
  await page.lock(true);
  await page.lock(false);
  assert.deepStrictEqual(['[data-work-allow-confirm]', '[data-held-retry-all-confirm]'].map(id => page.el(id).hidden), [false, false]);
  page.answers['/app/health/api/retry-work'] = TOOK.retry;
  await press(page, '[data-held-retry-all-confirm-button]');
  assert.strictEqual(page.count('/app/health/api/retry-work'), 2);
  // A question about a finding, while the read brings a newer receipt.
  const card = await openWell({ [STATE_READ]: integrityWith({ state: 'needs_attention', findings: [emptyOriginal()] }) });
  let say;
  card.context.window.SolQuestion.ask = () => new Promise(resolve => { say = resolve; });
  await pressAction('trash-original')(card);
  const button = card.el('[data-integrity-action="trash-original"]');
  await card.lock(true);
  card.answers[STATE_READ] = integrityWith({ state: 'maintenance', checked_at_ms: 2000, findings: [emptyOriginal(), oldFacet] });
  await card.lock(false);
  assert.ok(card.el('[data-integrity-action="trash-original"]') === button, 'the card waits for the answer');
  assert.ok(card.el('[data-integrity-action="facet-add"]') === null);
  say(null);
  await settled();
  assert.ok(card.el('[data-integrity-action="facet-add"]'), 'and is drawn after it');
  assert.strictEqual(card.count('/app/health/api/integrity/trash-original'), 0);
});

// Trying work again, with one request open from an earlier press: what `press`
// goes on to ask for by itself once a lock has ended the first of them, as its
// question was open or as it was on its way.
async function lockedAtFirst(at, holds, press) {
  const page = await openWell({ [STATE_READ]: heldWork(...holds) });
  const retry = '/app/health/api/retry-work';
  page.answers[retry] = 500;
  await press(page);
  assert.strictEqual(page.count(retry), 1);
  let refuse = null;
  const outForNow = new Promise((resolve) => {
    refuse = () => resolve(new Response(JSON.stringify({ status: 'error', error: 'no', reason_code: 'invalid_day' }), { status: 400 }));
  });
  page.answers[retry] = at === 'request' ? outForNow : TOOK.retry;
  let asked = 0;
  page.context.window.SolQuestion.ask = ({ signal }) => new Promise((resolve) => {
    asked += 1;
    if (at === 'request' && asked === 1) resolve(true);
    signal.addEventListener('abort', () => resolve(null));
  });
  await press(page);
  const sent = at === 'request' ? 2 : 1;
  assert.deepStrictEqual([page.count(retry), asked], [sent, 1], 'the open one waits for the owner');
  await page.lock(true);
  await page.lock(false);
  await page.stay(60000);
  assert.deepStrictEqual([page.count(retry), asked], [sent, 1], `${at}: nothing goes, or is asked about, by itself`);
  assert.ok(page.doc.querySelectorAll('button').every(button => button.getAttribute('aria-busy') !== 'true'), at);
  page.locked = `${counted(page, 0, 2)} ${unconfirmedText(page.context)} ${notSentText(page.context)}`;
  page.again = async () => {
    page.answers[retry] = TOOK.retry;
    page.context.window.SolQuestion.ask = async () => true;
    if (at === 'request') {
      await press(page);
      assert.strictEqual(page.count(retry), sent, 'nothing passes the one that is out');
      // Half a minute for the one in doubt, and for the one after it.
      await page.stay(61000);
      assert.ok(page.doc.querySelectorAll('button').every(button => button.getAttribute('aria-busy') !== 'true'), 'nothing is left off');
      assert.strictEqual(page.count(retry), sent, 'nothing goes');
      refuse();
      await settled();
    }
    await press(page);
    assert.strictEqual(page.count(retry), sent + 2, at);
  };
  return page;
}

test('a day with several steps asks for no further one after a lock', async () => {
  for (const at of ['question', 'request']) {
    const page = await lockedAtFirst(at, [unitHold('u1'), unitHold('u2')], item => press(item, '.held-work-row button'));
    assert.strictEqual(heldSaid(page), page.locked, at);
    await page.again();
    assert.strictEqual(heldSaid(page), counted(page, 2, 2), at);
  }
});

test('trying all that is set aside asks for no further one after a lock', async () => {
  const said = page => shownText(page, '[data-held-retry-all-result]');
  for (const at of ['question', 'request']) {
    const page = await lockedAtFirst(at, [unitHold('u1'), unitHold('u2', '20261121')], UNREADABLE['everything set aside tried again'].press);
    assert.strictEqual(said(page), page.locked, at);
    await page.again();
    assert.strictEqual(said(page), counted(page, 2, 2), at);
  }
});

test('recording every older missing original sends nothing when a lock comes while its list is read again', async () => {
  const change = UNREADABLE['recording every older missing original'];
  for (const reads of ['behind the lock', 'after the unlock']) {
    const page = await openChange(change);
    const saved = page.answers[STATE_READ];
    let read;
    page.answers[change.route] = change.reply;
    page.answers[STATE_READ] = new Promise(resolve => { read = resolve; });
    await change.press(page);
    await page.lock(true);
    if (reads === 'behind the lock') read(saved);
    await settled();
    await page.lock(false);
    read(saved);
    await settled();
    assert.deepStrictEqual([page.count(change.route), change.said(page)], [0, notSentText(page.context)], reads);
    assert.ok(page.free(), reads);
    await change.press(page);
    assert.strictEqual(page.count(change.route), 1, reads);
  }
});

// ========== What a change must never mistake ==========

test('a day the journal has queued is told as saved', async () => {
  const change = UNREADABLE['one day processed again'];
  const page = await openChange(change);
  page.answers[change.route] = change.reply;
  await change.press(page);
  assert.strictEqual(heldSaid(page), word(page, 'journal.window.health.visible.text.your.request.is.saved'));
});

test('a transcript or segment that is not there is a refusal, because nothing was written before it', async () => {
  for (const name of ['setting damaged lines aside', 'recording a missing original', 'recording one older missing original']) {
    const change = UNREADABLE[name];
    const page = await openChange(change);
    page.answers[change.route] = async () => new Response(JSON.stringify({ status: 'error', reason_code: 'not_found', error: 'not found' }), { status: 404 });
    await change.press(page);
    assert.strictEqual(change.said(page), word(page, 'journal.window.health.integrity.action.failed'), name);
    await change.press(page);
    assert.deepStrictEqual([page.count(change.route), page.again], [2, 0], `${name}: the next press needs no question`);
  }
});

test('adding and discarding one facet folder ask about each other by one read, in either order', async () => {
  const add = READABLE['listing a facet'];
  const discard = READABLE['moving a facet folder to trash'];
  for (const [first, second] of [[add, discard], [discard, add]]) {
    for (const landed of [false, true]) {
      const page = await openChange({ ...first, after: { ...first.after, [STATE_READ]: first.before[STATE_READ] } });
      const { ask } = page.context.window.SolQuestion;
      page.context.window.SolQuestion.ask = async (question) => { await ask(question); return true; };
      page.answers[first.route] = 500;
      await first.press(page);
      assert.ok(page.unconfirmed(), first.said(page));
      if (landed) page.land();
      page.answers[second.route] = second.reply;
      await second.press(page);
      const what = `${first.route} before ${second.route}, ${landed ? 'made' : 'not made'}`;
      assert.deepStrictEqual([page.count(second.route), page.again], [1, landed ? 0 : 1], what);
      assert.strictEqual(second.said(page), second.done(page), what);
    }
  }
});

test('pressed again after it was made, a change is told as done and not sent again', async () => {
  for (const [name, change] of Object.entries(READABLE)) {
    const page = await openChange(change);
    page.answers[change.route] = 500;
    await change.press(page);
    assert.ok(page.unconfirmed(), name);
    page.land();
    await change.press(page);
    assert.deepStrictEqual([page.count(change.route), page.again], [1, 0], name);
    assert.ok(page.told() && page.free(), `${name}: ${change.said(page)}`);
  }
});

test('a change made while the page asks whether to send it again is told as done and not sent again', async () => {
  for (const [name, change] of Object.entries(READABLE)) {
    const page = await openChange(change);
    const { ask } = page.context.window.SolQuestion;
    page.answers[change.route] = 500;
    await change.press(page);
    page.context.window.SolQuestion.ask = async (question) => {
      if (await ask(question) === null) page.land();
      return true;
    };
    await change.press(page);
    // Setting a value to the same again needs no question.
    if (!page.again) continue;
    assert.strictEqual(page.count(change.route), 1, name);
    assert.ok(page.told() && page.free(), `${name}: ${change.said(page)}`);
  }
});

// ========== A reply is as old as its press ==========

const CHECK_ROUTE = '/app/health/api/brain/check';
const brainAs = (state, seen, extra) => ({ ...PAGE_READS[INFO_READ], brain: { state, headline: `thinking is ${state}`, evidence: { observed_at: seen }, action: { label: 'check again', refresh: true }, ...extra } });

test('setup is calm and leaves the headline to delivery problems and quiet devices', async () => {
  const phone = device('phone', { audio: rejection(), screen: { state: 'current' } });
  phone.source_delivery.audio.ingest_rejection.first = '2026-09-06T10:00:00Z';
  const quiet = { ...device('tablet'), capture_state: 'offline', capture_elapsed_ms: 3 * 86400000 };
  const downloading = brainAs('blocked', 'first', { progressing: true });
  const unchosen = brainAs('blocked', 'first', { reason_code: 'thinking_engine_not_chosen' });
  const page = await openWell({ [INFO_READ]: downloading, [DEVICES_READ]: { clients: [phone] } });
  assert.deepStrictEqual(headline(page), ['HEALTH_GLANCE_DEVICE_FAILING', true]);
  const strip = page.el('#registeredClientsStrip');
  assert.ok(strip.textContent.includes('audio'));
  assert.ok(strip.textContent.includes(word(page, 'journal.window.shared.status.pane.status.text.update.or.restart.it.on.that')));
  assert.ok(strip.querySelector('a').getAttribute('href').includes('/devices/phone'));
  page.answers[DEVICES_READ] = { clients: [device('phone'), quiet] };
  await page.back();
  assert.deepStrictEqual(headline(page), ['HEALTH_GLANCE_DEVICE_SILENT', false]);
  assert.ok(page.el('#registeredClientsStrip').textContent.includes('tablet'));
  const paired = { ...device('new'), capture_state: 'no_capture' };
  for (const info of [unchosen, downloading]) {
    const ready = await openWell({ [INFO_READ]: info, [DEVICES_READ]: { clients: [paired] } });
    assert.deepStrictEqual(headline(ready), ['HEALTH_GLANCE_BRAIN_SETUP', false]);
    assert.strictEqual(ready.el('#healthGlanceSentence').textContent, info.brain.headline);
  }
});

test('a slow reply to a check of thinking never replaces what the page read since', async () => {
  for (const wait of [10000, 70000]) {
    const page = await openWell({ [INFO_READ]: brainAs('ready', 'first') });
    let reply;
    page.answers[CHECK_ROUTE] = new Promise(resolve => { reply = resolve; });
    await press(page, '#brainCheckBtn');
    await page.stay(wait - 5000);
    page.answers[INFO_READ] = brainAs('blocked', 'first');
    await page.back();
    await page.stay(5000);
    assert.deepStrictEqual(headline(page), ['HEALTH_GLANCE_BRAIN_ATTENTION', true], `${wait}`);
    const asked = page.count(INFO_READ);
    reply({ ok: true, brain: brainAs('ready', 'first').brain });
    await settled();
    page.report();
    assert.deepStrictEqual([...headline(page), page.reading('brain').state], ['HEALTH_GLANCE_BRAIN_ATTENTION', true, 'blocked'], `${wait}`);
    assert.strictEqual(page.count(INFO_READ), asked + 1, 'and it reads anew');
  }
});

test('a reply to a check of thinking is drawn when nothing was read since, whatever was still out before it', async () => {
  const page = await openWell({ [INFO_READ]: brainAs('blocked', 'first') });
  let early;
  page.answers[INFO_READ] = new Promise(resolve => { early = resolve; });
  await page.back();
  page.answers[INFO_READ] = NO_ANSWER;
  page.answers[CHECK_ROUTE] = { ok: true, brain: brainAs('ready', 'second').brain };
  await press(page, '#brainCheckBtn');
  assert.strictEqual(page.reading('brain').state, 'ready');
  early(brainAs('blocked', 'first'));
  await settled();
  assert.strictEqual(page.reading('brain').state, 'ready');
});

test('a slow reply to the folder choice leaves what was read since, and an earlier read leaves the reply', async () => {
  const consent = '/app/health/api/storage-privacy/consent';
  const chosen = () => page.el('#storagePrivacy [data-storage-privacy-consent]').hidden;
  let reply;
  let page = await openWell({ [STATE_READ]: stateWith({ storage_privacy: privacyState(false) }) });
  page.answers[consent] = new Promise(resolve => { reply = resolve; });
  await press(page, '[data-storage-privacy-consent]');
  // The folder is private by the time the page looks again.
  page.answers[STATE_READ] = stateWith({});
  await page.back();
  assert.strictEqual(page.el('#storagePrivacy').hidden, true);
  reply(privacyState(true));
  await settled();
  assert.strictEqual(page.el('#storagePrivacy').hidden, true);

  page = await openWell({ [STATE_READ]: stateWith({ storage_privacy: privacyState(false) }) });
  let early;
  page.answers[STATE_READ] = new Promise(resolve => { early = resolve; });
  await page.back();
  page.answers[consent] = privacyState(true);
  page.answers[STATE_READ] = NO_ANSWER;
  await press(page, '[data-storage-privacy-consent]');
  assert.strictEqual(chosen(), true);
  early(stateWith({ storage_privacy: privacyState(false) }));
  await settled();
  assert.strictEqual(chosen(), true);
});

test('a late receipt older than the one held says nothing of the disk either', async () => {
  const disk = (low) => ({ low, available_bytes: low ? 1 : 1000, total_bytes: 2000 });
  const page = await openWell();
  let reply;
  page.answers['/app/health/api/integrity/check'] = new Promise(resolve => { reply = resolve; });
  await press(page, '[data-integrity-action="check-now"]');
  page.answers[STATE_READ] = { ...integrityWith({ checked_at_ms: 9000, journal_disk: disk(true) }), journal_disk: disk(true) };
  await page.back();
  assert.deepStrictEqual(headline(page), ['HEALTH_GLANCE_INTEGRITY_ATTENTION', true]);
  reply({ status: 'ok', integrity: { ...PAGE_READS[STATE_READ].integrity, checked_at_ms: 2000, journal_disk: disk(false) } });
  await settled();
  assert.deepStrictEqual(headline(page), ['HEALTH_GLANCE_INTEGRITY_ATTENTION', true]);
});

// ========== What a page that stays open says ==========

// The page's clock moved by `off.ms`, as when the computer's own is set.
function movedClock(page) {
  const off = { ms: 0 };
  const { now } = page.context.Date;
  page.context.Date.now = () => now() + off.ms;
  return off;
}

test('a page left open on a good link hears of new trouble within minutes', async () => {
  const page = await openWell();
  await page.stay(600000);
  assert.deepStrictEqual(headline(page), ['HEALTH_GLANCE_OK', false]);
  page.answers[STATE_READ] = integrityWith({ state: 'needs_attention', findings: [emptyOriginal()] });
  await page.stay(150000);
  assert.deepStrictEqual(headline(page), ['HEALTH_GLANCE_INTEGRITY_ATTENTION', true]);
  page.answers[INFO_READ] = blockedBrain();
  await page.stay(150000);
  assert.deepStrictEqual(headline(page), ['HEALTH_GLANCE_BRAIN_ATTENTION', true]);
});

test('a work list that is out of date is read again', async () => {
  const listed = (page) => workWith({ inventory: { ...PAGE_READS[STATE_READ].work.inventory, as_of_ms: vm.runInContext('Date.now()', page.context),
    next_pass_ms: vm.runInContext('Date.now()', page.context) + 300000 } });
  const page = await openWell();
  page.answers[STATE_READ] = stateWith(listed(page));
  await page.back();
  await page.stay(500000);
  assert.deepStrictEqual(headline(page), ['HEALTH_GLANCE_WORK_UNAVAILABLE', true]);
  page.answers[STATE_READ] = stateWith(listed(page));
  await page.stay(150000);
  assert.deepStrictEqual(headline(page), ['HEALTH_GLANCE_OK', false]);
});

test('renewing the state never calls it unknown while the answer takes its time', async () => {
  const page = await openWell();
  for (const route of [STATE_READ, INFO_READ]) {
    page.answers[route] = () => new Promise(resolve => { page.context.setTimeout(() => resolve(PAGE_READS[route]), 25000); });
  }
  const asked = page.count(STATE_READ);
  for (let at = 0; at < 600000; at += 10000) {
    await page.stay(10000);
    assert.deepStrictEqual(headline(page), ['HEALTH_GLANCE_OK', false], `${at / 1000} s`);
  }
  assert.ok(page.count(STATE_READ) > asked + 2);
});

test('renewing a state that says the same leaves every control, focus and what a press left to say as they were', async () => {
  const search = { state: 'failing', text: 'search needs attention', index: { retained_prune_guarded: true, edges_failed: true, last_finished_check_at_ms: 1800000000000 } };
  const agents = { ok: true, count: 1, label: 'errors today', items: [{ id: 'use-9', type: 'agent', name: 'flow', error: 'failed', ts: 1800000000000 }] };
  const states = {
    'days behind': { ...heldWork(unitHold('u1'), unitHold('u2', '20261121'), { day: '20261119', reason: 'corrupt_input', count: 1 }),
      ...backlogWith({ oldest_pending_day: '20261120', pending_days: 2, unfinished_activities: { activities: 2, day_count: 1, oldest_day: '20261119' } }),
      search_index: search, agent_errors: agents, storage_privacy: privacyState(false),
      integrity: { ...PAGE_READS[STATE_READ].integrity, state: 'needs_attention', findings: [emptyOriginal(), oldFacet, damagedLines], ...olderMissing('090000_60') } },
    'one day behind': { ...olderWork(), ...backlogWith({ oldest_pending_day: '20261120', pending_days: 1 }) },
  };
  for (const [name, saved] of Object.entries(states)) {
    const again = () => JSON.parse(JSON.stringify(saved));
    const page = await openWell({ [STATE_READ]: again });
    page.answers['/app/health/api/retry-work'] = 500;
    if (name === 'days behind') await press(page, '.held-work-row button');
    if (name === 'days behind') await press(page, '[data-held-retry-all-open]');
    // The headline is drawn with each live status, and the devices each minute.
    const drawn = () => ['a', 'button', 'summary', 'input', 'select'].flatMap(tag => page.doc.querySelectorAll(tag)).filter(control => !control.closest('#registeredClientsStrip') && !control.closest('#healthGlance'));
    const controls = drawn();
    const said = shownText(page, '[data-retry-feedback]');
    const link = page.el('.backlog-verdict-day');
    link.focus();
    const asked = page.count(STATE_READ);
    await page.stay(130000);
    assert.ok(page.count(STATE_READ) > asked);
    const shown = new Set(drawn());
    assert.deepStrictEqual(controls.filter(control => !shown.has(control)).map(control => `${control.className} ${control.textContent}`), [], name);
    assert.ok(page.doc.activeElement === link, name);
    assert.strictEqual(shownText(page, '[data-retry-feedback]'), said);
    assert.strictEqual(page.el('[data-held-retry-all-confirm]').hidden, name !== 'days behind', 'an open question stays');
  }
});

test('a clock set back makes what was read before it old, not new', async () => {
  for (const back of [600000, 3600000]) {
    const page = await openWell();
    page.answers[INFO_READ] = page.answers[STATE_READ] = 503;
    await page.back();
    assert.deepStrictEqual(headline(page), ['HEALTH_GLANCE_OK', false]);
    const off = movedClock(page);
    off.ms = -back;
    await page.stay(10000);
    assert.deepStrictEqual([...headline(page), thinkingUnknown(page)], ['HEALTH_GLANCE_WORK_UNAVAILABLE', true, true], `${back}`);
    // Nor is it new again once the clock is right.
    off.ms = 0;
    await page.stay(10000);
    assert.deepStrictEqual([...headline(page), thinkingUnknown(page)], ['HEALTH_GLANCE_WORK_UNAVAILABLE', true, true], `${back}`);
  }
});

test('a clock set back never keeps an old live status, or a device that stopped reporting', async () => {
  const page = await openWell();
  movedClock(page).ms = -3600000;
  // Other events go on, and nothing says how the services are.
  for (let i = 0; i < 4; i += 1) {
    page.say('logs', { event: 'line', line: 'x', stream: 'stdout', name: 'cortex' });
    page.clock.advance(5000);
    await settled();
  }
  assert.deepStrictEqual(headline(page), ['HEALTH_GLANCE_WORK_UNAVAILABLE', true]);

  const devices = await openWell();
  devices.say('observe', { event: 'status', stream: 'desk', mode: 'screencast', audio: { threshold_hits: 7 } });
  assert.deepStrictEqual(headline(devices), ['HEALTH_GLANCE_OK', false]);
  movedClock(devices).ms = -3600000;
  await devices.stay(10000);
  assert.deepStrictEqual(headline(devices), ['HEALTH_GLANCE_CLIENT_SILENT', false]);
});

test('an answer that slept with the device is as old as its asking', async () => {
  let old;
  const page = await openHealth({ [BACKUP_READ]: okBackup(), [STATE_READ]: new Promise(resolve => { old = resolve; }) });
  const off = movedClock(page);
  const report = async () => {
    page.say('supervisor', { event: 'status', services: [{ name: 'cortex' }], crashed: [], queues: {} });
    page.say('cortex', IDLE_THINKING);
    await settled();
  };
  await report();
  await page.show(false);
  page.answers[STATE_READ] = 503;
  // No timer runs meanwhile.
  off.ms = 7200000;
  old(stateWith({}));
  await page.show(true);
  await report();
  assert.deepStrictEqual(headline(page), ['HEALTH_GLANCE_WORK_UNAVAILABLE', true]);
  page.answers[STATE_READ] = PAGE_READS[STATE_READ];
  page.clock.advance(60000);
  await report();
  assert.deepStrictEqual(headline(page), ['HEALTH_GLANCE_OK', false], 'one asked for since is new');
});

test('what the state said leads the headline only while it holds', async () => {
  for (const extra of [integrityWith({ state: 'needs_attention', findings: [emptyOriginal()] }), stateWith({ storage_privacy: privacyState(false) }),
    { ...PAGE_READS[STATE_READ], journal_disk: { low: true } }]) {
    const page = await openWell({ [STATE_READ]: extra });
    const [first] = headline(page);
    assert.ok(['HEALTH_GLANCE_INTEGRITY_ATTENTION', 'HEALTH_GLANCE_STORAGE_PRIVACY'].includes(first), first);
    await page.link(false);
    assert.strictEqual(page.glance(), first);
    page.clock.advance(3600000);
    await settled();
    assert.strictEqual(page.glance(), 'HEALTH_GLANCE_DEVICES_UNAVAILABLE');
  }
});

test('thinking that stopped reporting is no part of the good line', async () => {
  const page = await openHealth({ [BACKUP_READ]: okBackup() });
  const services = async (ms) => {
    for (let left = ms; left >= 0; left -= 5000) {
      page.say('supervisor', { event: 'status', services: [{ name: 'cortex' }], crashed: [], queues: {} });
      if (left) page.clock.advance(5000);
      await settled();
    }
  };
  await services(25000);
  assert.deepStrictEqual(headline(page), ['HEALTH_GLANCE_CHECKING', false]);
  await services(10000);
  assert.deepStrictEqual(headline(page), ['HEALTH_GLANCE_BRAIN_UNAVAILABLE', true]);
  page.say('cortex', IDLE_THINKING);
  assert.deepStrictEqual(headline(page), ['HEALTH_GLANCE_OK', false]);
  await services(25000);
  assert.deepStrictEqual(headline(page), ['HEALTH_GLANCE_OK', false]);
  await services(10000);
  assert.deepStrictEqual(headline(page), ['HEALTH_GLANCE_BRAIN_UNAVAILABLE', true], 'as the vitals say');
});

test('a problem that is known leads every part that is not', async () => {
  const wrong = {
    'a search problem': [stateWith({ search_index: { state: 'failing', text: 'search needs attention' } }), 'HEALTH_GLANCE_BRAIN_ATTENTION'],
    'an urgent finding': [integrityWith({ state: 'needs_attention', findings: [emptyOriginal()] }), 'HEALTH_GLANCE_INTEGRITY_ATTENTION'],
    'an unfinished check': [integrityWith({ state: 'incomplete', incomplete: true, days_checked: 1, days_total: 5 }), 'HEALTH_GLANCE_INTEGRITY_INCOMPLETE'],
    'a day that keeps failing': [stateWith(failingDay()), 'HEALTH_GLANCE_WORK_RETRY'],
  };
  const unsure = { ...PAGE_READS[INFO_READ], brain: { state: 'unknown', headline: 'thinking status unavailable' } };
  const unknown = {
    'the devices': (page) => { page.answers[DEVICES_READ] = 500; },
    'the backup': (page) => { page.answers[BACKUP_READ] = 500; },
    thinking: (page) => { page.answers[INFO_READ] = 500; },
    'thinking, by its own word': (page) => { page.answers[INFO_READ] = unsure; },
    'the live status': (page) => { page.report = () => page.say('supervisor', { event: 'status-error' }); },
    'the work list': (page) => { page.answers[STATE_READ] = { ...page.answers[STATE_READ], work: { ...PAGE_READS[STATE_READ].work, inventory: { ...PAGE_READS[STATE_READ].work.inventory, next_pass_ms: 1 } } }; page.clock.advance(200000); },
    'the days behind': (page) => { page.answers[STATE_READ] = { ...page.answers[STATE_READ], backlog: { ...page.answers[STATE_READ].backlog, freshness: { state: 'stale' } } }; },
  };
  for (const [problem, [state, key]] of Object.entries(wrong)) {
    const page = await openWell({ [STATE_READ]: state });
    const said = () => [...headline(page), page.el('#healthGlanceSentence').textContent];
    const known = said();
    assert.deepStrictEqual(known.slice(0, 2), [key, true]);
    // One after the other, until nothing else is known.
    for (const [part, lose] of Object.entries(unknown)) {
      lose(page);
      await page.back();
      assert.deepStrictEqual(said(), known, `${problem}, without ${part}`);
    }
  }
  // Said by itself, what isn't known still leads.
  const page = await openWell({ [INFO_READ]: unsure });
  assert.deepStrictEqual([...headline(page), page.el('#healthGlanceSentence').textContent], ['HEALTH_GLANCE_BRAIN_ATTENTION', true, unsure.brain.headline]);
});

// ========== A row stays the row of its steps ==========

test('a request that ends after its row has changed is told on the row that has its step now', async () => {
  const page = await openWell({ [STATE_READ]: heldWork(unitHold('u1'), unitHold('u2')) });
  const answers = [TOOK.retry, new Promise(resolve => { page.second = resolve; })];
  page.answers['/app/health/api/retry-work'] = () => answers.shift();
  const button = page.el('.held-work-row button');
  button.focus();
  await press(page, '.held-work-row button');
  // The first has run by the time the page looks again.
  page.answers[STATE_READ] = heldWork(unitHold('u2'));
  await page.back();
  assert.strictEqual(page.el('.held-work-row').dataset.key, 'unit:u2');
  assert.ok(page.doc.activeElement === button, 'and focus stays');
  page.second(500);
  await settled();
  assert.ok(heldSaid(page).endsWith(word(page, 'journal.window.shared.write.unconfirmed')), heldSaid(page));
});

test('a row says of a retry only what the steps it has now were asked for', async () => {
  const retry = '/app/health/api/retry-work';
  const open = async (...units) => {
    const page = await openWell({ [STATE_READ]: heldWork(...units.map(unit => unitHold(unit))) });
    page.sent = [];
    page.answers[retry] = ({ body }) => { page.sent.push(JSON.parse(body).unit); return TOOK.retry; };
    page.list = (...listed) => { page.answers[STATE_READ] = heldWork(...listed.map(unit => unitHold(unit))); };
    await press(page, '.held-work-row button');
    return page;
  };

  // One step becomes two while nobody touches the page.
  const page = await open('u1');
  assert.strictEqual(heldSaid(page), TOOK.retry.message);
  page.list('u1', 'u2');
  await page.stay(200000);
  assert.strictEqual(page.doc.querySelectorAll('.held-work-row').length, 1);
  assert.strictEqual(heldSaid(page), counted(page, 1, 2));
  await press(page, '.held-work-row button');
  assert.deepStrictEqual([page.sent, heldSaid(page)], [['u1', 'u2'], counted(page, 2, 2)]);
  // One of them has run.
  page.list('u2');
  await page.back();
  assert.strictEqual(heldSaid(page), TOOK.retry.message);

  // Two steps are replaced by two others, and one by one other.
  for (const [before, after] of [[['u1', 'u2'], ['u3', 'u4']], [['u1'], ['u3']]]) {
    const other = await open(...before);
    assert.notStrictEqual(heldSaid(other), '');
    other.list(...after);
    await other.back();
    assert.deepStrictEqual([other.sent, heldSaid(other)], [before, '']);
  }
});

test('a day tried again keeps what became of it when something else holds the day', async () => {
  const change = UNREADABLE['one day processed again'];
  const page = await openChange(change);
  let end;
  page.answers[change.route] = () => new Promise(resolve => { end = resolve; });
  await change.press(page);
  page.answers[STATE_READ] = heldWork({ day: '20261120', reason: 'segment_prerequisites', count: 1 }, { day: '20261120', reason: 'corrupt_input', count: 1 });
  await page.back();
  end(500);
  await settled();
  const said = page.doc.querySelectorAll('.held-work-row').map(row => [row.dataset.key.split(':').at(-1), row.querySelector('[data-retry-feedback]').textContent !== '']);
  assert.deepStrictEqual(said, [['segment_prerequisites', true], ['corrupt_input', false]]);
});

test('a press on several that stops at a lost reply says what was saved, what is not known and what was not sent', async () => {
  const retry = '/app/health/api/retry-work';
  const open = async (press, ...holds) => {
    const page = await openWell({ [STATE_READ]: heldWork(...holds) });
    page.sent = [];
    page.out = [];
    page.answers[retry] = ({ body }) => { page.sent.push(JSON.parse(body).unit); return new Promise(resolve => page.out.push(resolve)); };
    page.end = async (reply) => { page.out.shift()(reply); await settled(); };
    page.said = (saved, total) => `${counted(page, saved, total)} ${unconfirmedText(page.context)} ${notSentText(page.context)}`;
    await press(page);
    return page;
  };
  const row = page => press(page, '.held-work-row button');
  const { press: all } = UNREADABLE['everything set aside tried again'];

  // The first has run, and left the list, by the time its reply is lost. The
  // page may also see it leave only after that.
  for (const leaves of ['before', 'after']) {
    const page = await open(row, unitHold('u1'), unitHold('u2'), unitHold('u3'));
    const ran = async () => {
      page.answers[STATE_READ] = heldWork(unitHold('u2'), unitHold('u3'));
      await page.back();
    };
    if (leaves === 'before') await ran();
    await page.end(500);
    if (leaves === 'after') {
      assert.strictEqual(heldSaid(page), page.said(0, 3));
      await ran();
    }
    assert.strictEqual(heldSaid(page), page.said(0, 2), leaves);
    await page.stay(200000);
    assert.deepStrictEqual([page.sent, heldSaid(page)], [['u1'], page.said(0, 2)], `${leaves}: nothing goes by itself`);
    // The next press asks for the rest, and says only what became of that.
    page.answers[retry] = ({ body }) => { page.sent.push(JSON.parse(body).unit); return TOOK.retry; };
    page.context.window.SolQuestion.ask = async () => true;
    await row(page);
    assert.deepStrictEqual([page.sent, heldSaid(page)], [['u1', 'u2', 'u3'], counted(page, 2, 2)], leaves);
  }

  // One that was saved before it is counted.
  const second = await open(row, unitHold('u1'), unitHold('u2'), unitHold('u3'));
  await second.end(TOOK.retry);
  await second.end(500);
  assert.deepStrictEqual([second.sent, heldSaid(second)], [['u1', 'u2'], second.said(1, 3)]);

  // All that is set aside, on one row and on three.
  for (const days of [['20261120', '20261120', '20261120'], ['20261120', '20261121', '20261122']]) {
    const page = await open(all, ...days.map((day, i) => unitHold(`u${i + 1}`, day)));
    page.answers[STATE_READ] = heldWork(unitHold('u2', days[1]), unitHold('u3', days[2]));
    await page.back();
    await page.end(500);
    await page.stay(200000);
    assert.deepStrictEqual([page.sent, shownText(page, '[data-held-retry-all-result]')], [['u1'], page.said(0, 3)]);
  }
});

// The page with work held on it, whose requests wait for `end` to answer them.
async function openRetries(...holds) {
  const page = await openWell({ [STATE_READ]: heldWork(...holds) });
  page.sent = [];
  const out = new Map();
  page.answers['/app/health/api/retry-work'] = ({ body }) => {
    const { unit } = JSON.parse(body);
    page.sent.push(unit);
    return new Promise(resolve => out.set(unit, resolve));
  };
  page.end = async (unit, reply) => { out.get(unit)(reply); await settled(); };
  page.list = async (...listed) => { page.answers[STATE_READ] = heldWork(...listed); await page.back(); };
  const rowOf = unit => page.doc.querySelectorAll('.held-work-row').find(row => row.heldUnits.includes(unit));
  page.pressRow = async (unit) => { rowOf(unit).querySelector('button').onclick(); await settled(); };
  page.rowSays = unit => rowOf(unit).querySelector('[data-retry-feedback]').textContent;
  page.allSays = () => shownText(page, '[data-held-retry-all-result]');
  return page;
}

// Two steps of two days, both tried again, and `v1` from its own row, too.
const u1 = unitHold('u1');
const v1 = unitHold('v1', '20261121');
const all = page => UNREADABLE['everything set aside tried again'].press(page);
const doubt = page => unconfirmedText(page.context);

test('trying all leaves a step to its own answer when its row has sent it and it is still out', async () => {
  // Whichever press came first.
  for (const first of ['all', 'its row']) {
    const page = await openRetries(u1, v1);
    if (first === 'its row') await page.pressRow('v1');
    await all(page);
    if (first === 'all') await page.pressRow('v1');
    await page.end('u1', 500);
    assert.strictEqual(page.allSays(), `${counted(page, 0, 2)} ${doubt(page)}`, first);
    await page.end('v1', TOOK.retry);
    assert.strictEqual(page.allSays(), `${counted(page, 1, 2)} ${doubt(page)}`, first);
    await page.list(u1);
    assert.strictEqual(page.allSays(), `${counted(page, 1, 2)} ${doubt(page)}`, `${first}: and it has run`);
    assert.strictEqual(page.sent.length, 2);
  }
});

test('trying all counts a step that its row had saved, and that ran and left the list before the end', async () => {
  const ran = await openRetries(u1, v1);
  await all(ran);
  await ran.pressRow('v1');
  await ran.end('v1', TOOK.retry);
  await ran.list(u1);
  await ran.end('u1', 500);
  assert.strictEqual(ran.allSays(), `${counted(ran, 1, 2)} ${doubt(ran)}`);

  // The same when the other is saved: it is not asked for again.
  const both = await openRetries(u1, v1);
  await all(both);
  await both.pressRow('v1');
  await both.end('v1', TOOK.retry);
  await both.list(u1);
  await both.end('u1', TOOK.retry);
  assert.deepStrictEqual([both.sent.join(), both.allSays()], ['u1,v1', counted(both, 2, 2)]);
});

test('the result of trying all takes the answer of a step that its row sends afterwards', async () => {
  const later = await openRetries(u1, v1);
  await all(later);
  await later.end('u1', 500);
  assert.strictEqual(later.allSays(), `${counted(later, 0, 2)} ${doubt(later)} ${notSentText(later.context)}`);
  later.context.window.SolQuestion.ask = async () => true;
  await later.pressRow('v1');
  assert.strictEqual(later.allSays(), `${counted(later, 0, 2)} ${doubt(later)}`, 'and says no more that it was not sent once it is on its way');
  await later.end('v1', TOOK.retry);
  assert.strictEqual(later.allSays(), `${counted(later, 1, 2)} ${doubt(later)}`);
});

test('trying all never sends a step again that its row saved while the question was open', async () => {
  for (const [reply, says] of [[TOOK.retry, page => counted(page, 2, 2)], [500, page => `${counted(page, 1, 2)} ${doubt(page)}`]]) {
    const page = await openRetries(u1, v1);
    await press(page, '[data-held-retry-all-open]');
    await page.pressRow('v1');
    await page.end('v1', TOOK.retry);
    await page.list(u1);
    await press(page, '[data-held-retry-all-confirm-button]');
    await page.end('u1', reply);
    assert.deepStrictEqual([page.sent.join(), page.allSays()], ['v1,u1', says(page)]);
  }
});

test('a row never sends a step again that trying all saved after the press', async () => {
  const refused = () => new Response(JSON.stringify({ status: 'error', reason_code: 'reprocess_past_only', error: 'only past days' }), { status: 400 });
  const u2 = unitHold('u2');
  for (const left of [false, true]) {
    const page = await openRetries(u1, u2, v1);
    await all(page);
    await page.end('u1', refused());
    await page.pressRow('u1');
    await page.end('u2', TOOK.retry);
    // It may have run by then.
    if (left) await page.list(u1, v1);
    await page.end('u1', TOOK.retry);
    assert.strictEqual(page.sent.join(), 'u1,u2,u1,v1', `left: ${left}`);
    assert.strictEqual(page.rowSays('u1'), left ? TOOK.retry.message : counted(page, 2, 2));
    await page.end('v1', TOOK.retry);
    assert.strictEqual(page.allSays(), counted(page, 3, 3), `left: ${left}`);
    // A later press asks for all of the row anew.
    await page.pressRow('u1');
    assert.strictEqual(page.sent.join(), 'u1,u2,u1,v1,u1');
    await page.end('u1', TOOK.retry);
    assert.strictEqual(page.sent.join(), `u1,u2,u1,v1,u1${left ? '' : ',u2'}`);
  }
});

test('a row leaves a step to its own answer when trying all has sent it', async () => {
  const w2 = unitHold('w2', '20261121');
  const x1 = unitHold('x1', '20261122');
  // The day gets another step while the question about all of them is open.
  const page = await openRetries(w2, x1);
  await press(page, '[data-held-retry-all-open]');
  await page.list(unitHold('w1', '20261121'), w2, x1);
  await page.pressRow('w1');
  await press(page, '[data-held-retry-all-confirm-button]');
  assert.deepStrictEqual(page.sent, ['w1', 'w2']);
  await page.end('w1', 500);
  assert.strictEqual(page.rowSays('w2'), `${counted(page, 0, 2)} ${unconfirmedText(page.context)}`);
  await page.end('w2', TOOK.retry);
  assert.strictEqual(page.rowSays('w2'), `${counted(page, 1, 2)} ${unconfirmedText(page.context)}`);
});

test('what a row said of a step that was not sent goes when the step does', async () => {
  const again = await openRetries(unitHold('u1'), unitHold('u2'));
  again.context.window.SolQuestion.ask = async () => null;
  await again.pressRow('u1');
  await again.end('u1', 500);
  assert.ok(again.rowSays('u2').endsWith(notSentText(again.context)));
  await all(again);
  assert.deepStrictEqual(again.sent, ['u1', 'u2']);
  assert.strictEqual(again.rowSays('u2'), `${counted(again, 0, 2)} ${unconfirmedText(again.context)}`);
});

test('a day whose request was lost still says so when a step of it is listed', async () => {
  const day = '20260104';
  const listed = (...holds) => ({ ...heldWork(...holds), ...failingDay() });
  const reprocess = '/app/health/api/reprocess';
  for (const lost of ['before the step is listed', 'after it']) {
    const page = await openWell({ [STATE_READ]: listed() });
    let end;
    page.answers[reprocess] = () => new Promise(resolve => { end = resolve; });
    page.answers['/app/health/api/retry-work'] = TOOK.retry;
    const button = page.el('.held-work-row button');
    button.focus();
    await press(page, '.held-work-row button');
    if (lost.startsWith('before')) {
      end(500);
      await settled();
    }
    page.answers[STATE_READ] = listed(unitHold('u1', day));
    await page.back();
    assert.deepStrictEqual(page.doc.querySelectorAll('.held-work-row').map(row => row.dataset.key), ['unit:u1'], lost);
    assert.ok(page.doc.activeElement === button, `${lost}: focus stays`);
    end(500);
    await settled();
    assert.strictEqual(heldSaid(page), word(page, 'journal.window.shared.write.unconfirmed'), lost);
    // The next press is for the step, and says what became of that.
    await press(page, '.held-work-row button');
    assert.deepStrictEqual([page.count('/app/health/api/retry-work'), heldSaid(page)], [1, TOOK.retry.message], lost);
  }

  // A day that was saved is no word on a step nobody asked for.
  const page = await openWell({ [STATE_READ]: listed() });
  page.answers[reprocess] = TOOK.day;
  await press(page, '.held-work-row button');
  assert.notStrictEqual(heldSaid(page), '');
  page.answers[STATE_READ] = listed(unitHold('u1', day));
  await page.back();
  assert.strictEqual(heldSaid(page), '');
});

test('a finding that is still listed keeps what a press on it left to say, whatever else a newer receipt brings', async () => {
  const older = olderMissing('090000_60', '100000_60').older_missing_originals;
  const another = missingFinding({ segment: '110000_60', path: 'chronicle/20261120/desktop/110000_60/audio.flac' });
  const receipt = (at, findings, older_missing_originals = older) => integrityWith({ state: 'needs_attention', checked_at_ms: at, findings, older_missing_originals });
  const kinds = {
    'an empty original': [emptyOriginal(), 'trash-original', 'integrity/trash-original'],
    'an unlisted facet': [oldFacet, 'facet-discard', 'integrity/facets/discard'],
    'an older missing original': [null, 'record-older-missing-one', 'integrity/record-missing'],
  };
  for (const [name, [finding, action, route]] of Object.entries(kinds)) {
    const found = finding ? [finding] : [];
    const page = await openWell({ [STATE_READ]: receipt(1000, found) });
    page.context.window.SolQuestion.ask = async () => true;
    page.answers['/app/settings/api/facets'] = { facets: [] };
    page.answers['/app/settings/api/trash'] = { items: [], stopped: [] };
    page.answers[`/app/health/api/${route}`] = 500;
    page.el('#integrityOlderMissing details').open = true;
    await pressAction(action)(page);
    const unconfirmed = word(page, 'journal.window.shared.write.unconfirmed');
    // For each row that says something, whether it is the one pressed.
    const said = () => page.doc.querySelectorAll('[data-integrity-host]').filter(row => row.querySelector('[data-integrity-result]')?.textContent)
      .map(row => Boolean(row.querySelector(`[data-integrity-action="${action}"]`)));
    assert.deepStrictEqual([said(), integritySaid(page)], [[true], unconfirmed], name);

    // Nobody touches the page.
    page.answers[STATE_READ] = receipt(2000, [...found, another]);
    await page.stay(200000);
    assert.ok(page.el('[data-integrity-action="record-missing"]'), name);
    assert.deepStrictEqual([said(), integritySaid(page)], [[true], unconfirmed], name);
    assert.ok(page.el('#integrityOlderMissing details').open, `${name}: the open list stays open`);

    // Another row's action is done.
    page.answers['/app/health/api/integrity/record-missing'] = { status: 'ok', integrity: receipt(3000, found).integrity };
    page.answers[STATE_READ] = receipt(3000, found);
    await pressAction('record-missing')(page);
    assert.deepStrictEqual([said(), shownText(page, '[data-integrity-result]')], [[true], unconfirmed], name);

    // Gone, and then found again, it is a new finding.
    page.answers[STATE_READ] = receipt(4000, [], []);
    await page.back();
    page.answers[STATE_READ] = receipt(5000, found);
    await page.back();
    assert.ok(page.el(`[data-integrity-action="${action}"]`), name);
    assert.strictEqual(shownText(page, '[data-integrity-result]'), '', name);
  }
});

test('a request that ends while its row is on another page of the list is told when the row is back', async () => {
  const many = Array.from({ length: 31 }, (_, i) => unitHold(`u${i}`, String(20261101 + i)));
  const page = await openWell({ [STATE_READ]: heldWork(...many) });
  let end;
  page.answers['/app/health/api/retry-work'] = () => new Promise(resolve => { end = resolve; });
  await press(page, '.held-work-row button');
  await press(page, '[data-held-list="work"] [data-held-next]');
  assert.strictEqual(page.doc.querySelectorAll('.held-work-row').length, 1);
  await press(page, '[data-held-list="work"] [data-held-previous]');
  await press(page, '.held-work-row button');
  assert.strictEqual(page.count('/app/health/api/retry-work'), 1, 'it is still busy when its page is back');
  await press(page, '[data-held-list="work"] [data-held-next]');
  end(500);
  await settled();
  await press(page, '[data-held-list="work"] [data-held-previous]');
  assert.strictEqual(heldSaid(page), word(page, 'journal.window.shared.write.unconfirmed'));
});

test('recording every older missing original records the list the question named, and no other', async () => {
  const change = UNREADABLE['recording every older missing original'];
  const page = await openChange(change);
  page.answers[change.route] = change.reply;
  const asked = [];
  const lists = [['090000_60', '100000_60', '110000_60'], null];
  page.context.window.SolQuestion.ask = async ({ message }) => {
    asked.push(message);
    // The journal's list grows while the first question is open.
    const next = lists.shift();
    if (next) page.answers[STATE_READ] = integrityWith({ checked_at_ms: 1500, ...olderMissing(...next) });
    return true;
  };
  await change.press(page);
  const title = (count) => page.context.window.JournalI18n.render('journal.window.health.integrity.older.missing.bulk.confirm.title',
    [['count', String(count)], ['quantity', page.context.window.JournalI18n.cardinalQuantity(count)]]);
  assert.deepStrictEqual(asked.map(message => message.split('\n')[0]), [title(2), title(3)]);
  assert.strictEqual(page.count(change.route), 1);
});

test('recording every older missing original sends nothing when its list can\'t be read again', async () => {
  const change = UNREADABLE['recording every older missing original'];
  const page = await openChange(change);
  page.answers[STATE_READ] = 500;
  await change.press(page);
  assert.deepStrictEqual([page.count(change.route), change.said(page)], [0, word(page, 'journal.window.shared.write.not.sent')]);
  assert.ok(page.free());
});

test('automatic-retry waiting days stay calm on status while owner-actionable stuck rows alarm', async () => {
  const retryWaitHolds = [
    { day: '20260103', reason: 'retry_wait', count: 1 },
    { day: '20260104', reason: 'retry_wait', count: 1 },
  ];
  const pendingVerdict = '2 days are still catching up.';
  const calmPage = await openWell({
    [STATE_READ]: stateWith({
      ...workWith({ inventory: { ...PAGE_READS[STATE_READ].work.inventory, holds: retryWaitHolds } }),
      ...backlogWith({
        verdict: pendingVerdict,
        pending_days: 2,
        oldest_pending_day: '20260103',
        stuck_rows: [],
      }),
    }),
  });
  assert.deepStrictEqual([...headline(calmPage), noteOf(calmPage)], ['HEALTH_GLANCE_OK', false, null]);
  const verdictLine = calmPage.el('#backlogVerdict .backlog-verdict-line');
  assert.ok(
    verdictLine.textContent.includes(pendingVerdict),
    'status shows the pending catching-up verdict',
  );
  assert.strictEqual(
    verdictLine.querySelector('a')?.getAttribute('href'),
    '#processingHolds',
    'multi-day pending verdict links to held work',
  );
  assert.strictEqual(calmPage.doc.querySelectorAll('.held-work-row').length, 2, 'both retry_wait holds stay visible');

  // Negative twin: when a day is stuck for an owner-actionable reason, stuck_rows surfaces it as failing.
  const actionableReason = 'your AI provider turned down your key. check it on the thinking page';
  const stuckPage = await openWell({
    [STATE_READ]: stateWith({
      ...workWith({ inventory: { ...PAGE_READS[STATE_READ].work.inventory, holds: retryWaitHolds } }),
      ...backlogWith({
        verdict: '1 day needs a hand, 1 more day is still catching up.',
        pending_days: 1,
        stuck_rows: [{ day: '20260104', reason: actionableReason, reason_code: 'provider_key_invalid' }],
      }),
    }),
  });
  assert.deepStrictEqual([...headline(stuckPage), noteOf(stuckPage)], ['HEALTH_GLANCE_WORK_RETRY', true, null]);
  const stuckRow = stuckPage.doc
    .querySelectorAll('.held-work-row')
    .find(item => item.querySelector('p').textContent.includes(actionableReason));
  assert.ok(stuckRow, 'owner-actionable stuck day is rendered with its recovery reason');
});
