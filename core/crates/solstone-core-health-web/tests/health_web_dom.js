// SPDX-License-Identifier: AGPL-3.0-only
// Copyright (c) 2026 sol pbc

const assert = require('assert');
const fs = require('fs');
const path = require('path');
const vm = require('vm');
const { loadWindowCatalog } = require('../../solstone-core-convey-shell/tests/journal_catalog_dom.js');

const crateDir = process.argv[2];
assert.ok(crateDir, 'crate directory argument is required');
const dateFormatSource = fs.readFileSync(path.resolve(crateDir, '../solstone-core-convey-shell/assets/static/date_format.js'), 'utf8');
const focusSource = fs.readFileSync(path.resolve(crateDir, '../solstone-core-convey-shell/assets/static/focus.js'), 'utf8');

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

function loadHealthCatalog(context) {
  loadWindowCatalog(context);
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
  const quiet = draw({ last_finished_check_at_ms: Date.now() - 60000 });
  assert.ok(quiet.includes(render('journal.window.health.search.checked.recent')), quiet);
  assert.ok(!quiet.includes(counted('checked.updated', 0)) && !quiet.includes(counted('checked.removed', 0)), quiet);
  const busy = draw({ last_finished_check_at_ms: Date.now() - 2.5 * 3600000, check_indexed: 1, check_removed: 4 });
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
  context.brainSnapshot = attention.brain || { state: 'ready' };
  context.deviceVerdict = attention.device || null;
  context.clients = attention.clients || [];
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
      connected: true, heldWorkCurrent: true, heldWorkSnapshot: null, agentErrorsLoaded: true, registeredClients: [],
      backupView: { tone: 'neutral' },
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
  assert.strictEqual(quietClient.key, 'HEALTH_GLANCE_CLIENT_SILENT');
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
  context.getJson = async (url, options) => {
    posts += 1;
    assert.strictEqual(url, '/app/health/api/storage-privacy/consent');
    assert.strictEqual(options.method, 'POST');
    assert.deepStrictEqual(JSON.parse(options.body), { filesystem_type: 'fat' });
    return { ...privacy, consented: true, message: 'chosen' };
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
  context.getJson = async () => { throw { error: 'save failed' }; };
  await button.onclick();
  assert.strictEqual(result.hidden, false);
  assert.strictEqual(button.hidden, false);
  assert.strictEqual(context.state.storagePrivacy.consented, false);
});

test('loaded search status reaches the headline and survives a later state-read error', async () => {
  const { context } = createEnvironment();
  const source = loadHealthSource();
  const loaderStart = source.indexOf('let healthStateRequest = null;');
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
  context.getJson = async (route) => {
    assert.strictEqual(route, '/app/health/api/state');
    return { backlog: {}, search_index: search, agent_errors: {} };
  };
  vm.runInContext(source.slice(errorsStart, errorsEnd) + source.slice(loaderStart, loaderEnd), context);
  await vm.runInContext('loadHealthState()', context);
  assert.strictEqual(context.state.searchIndex, search);
  assert.notStrictEqual(context.selection.key, 'HEALTH_GLANCE_OK');
  assert.strictEqual(context.selection.vars.headline, search.text);
  const readError = new Error('state unavailable');
  context.getJson = async () => { throw readError; };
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
  vm.runInContext(`
    let timeoutFired = false;
    function sweepUnresolvedSkeletons() { if (timeoutFired) return; timeoutFired = true; sweeps += 1; }
    function invalidateRealtime() {}
    function wireBacklogReprocessActions() {}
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
    registeredClients: null, registeredClientsFailed: false, registeredClientsObservedAt: null,
    clients: new Map(), localHost: 'local', hostCapabilities: {desktop_capture: true}, agents: new Map(), imports: new Map(),
    services: new Map([['observe', {}]]), crashed: new Map(), health: {}, connected: true,
    heldWorkCurrent: true, heldWorkSnapshot: null, agentErrorsLoaded: true,
    backupView: { tone: 'neutral' },
  };
  const context = vm.createContext({
    reportHealthReady() {},
    document: doc, elements, state, Date: ControlledDate, clock, console: { warn() {} },
    window: { createViewReady: () => () => {}, location: { hash: '' } },
    requestAnimationFrame: fn => fn(), CustomEvent: class { constructor(type) { this.type = type; } },
    STALE_MS: 30000, brainSnapshot: { state: 'ready' }, connectError: false, updateClients() {},
    serviceName: value => value, relativeTime: value => String(value), ageAgo: value => String(value),
    fetch: async () => ({ ok: true, json: async () => ({ clients: [] }) }),
  });
  loadHealthCatalog(context);
  vm.runInContext(dateFormatSource, context);
  context.updateStatusSummary = () => {
    context.selection = vm.runInContext('selectGlanceSentence(state, Date.now())', context);
  };
  vm.runInContext([
    sourceBlock(source, 'const HEALTH_GLANCE_COPY =', 'let brainSnapshot ='),
    sourceBlock(source, 'function registeredClientName(', 'function formatGlanceSentence('),
    sourceBlock(source, 'const sinceDay =', 'async function requestBacklogReprocess('),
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
  env.context.fetch = async () => ({ ok: false, status: 503 });
  await vm.runInContext('loadRegisteredClients()', env.context);
  assert.strictEqual(env.state.registeredClients, clients);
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
  env.clock.now += 60000;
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
    env.state.registeredClientsFailed = unavailable === 'failed-read';
    env.state.crashed.set('observe', {});
    assert.strictEqual(env.verdict().key, 'HEALTH_GLANCE_SERVICE_ATTENTION');
    env.state.crashed.clear();
    env.context.brainSnapshot = { state: 'blocked', headline: 'brain diagnosis' };
    assert.strictEqual(env.verdict().vars.headline, 'brain diagnosis');
    env.context.brainSnapshot = { state: 'ready' };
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
  env.state.registeredClientsFailed = true;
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
  state.registeredClients = [];
  state.heldWorkCurrent = false;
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
    return { ok: false, json: async () => ({ message: '<script>held</script>' }) };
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
    return { ok: true, json: async () => ({ message: 'saved' }) };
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
  env.context.brainSnapshot = { state: 'blocked', headline: 'known brain fault' };
  assert.strictEqual(env.verdict().vars.headline, 'known brain fault');
  env.context.brainSnapshot = null;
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
  vm.runInContext(sourceBlock(loadHealthSource(), 'function renderWorkProgress(', 'let healthStateRequest = null;'), context);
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
    assert.strictEqual(route, '/app/settings/api/config');
    submitted = JSON.parse(options.body);
    return { ok: false };
  };
  await button.onclick();
  assert.strictEqual(submitted, null, 'clicking allow older work opens inline confirm without submitting');
  assert.strictEqual(confirmBox.hidden, false, 'inline confirm box is shown');
  await confirmBtn.onclick();
  assert.strictEqual(submitted.data.history_confirmed, true);
  assert.strictEqual(refreshed, 0);
  assert.strictEqual(context.work.history_confirmed, false);
  assert.strictEqual(section.querySelector('[data-work-confirm]').hidden, false);
  context.fetch = async () => ({ ok: true });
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
  vm.runInContext(sourceBlock(loadHealthSource(), 'function renderWorkProgress(', 'let healthStateRequest = null;'), context);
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
    assert.strictEqual(route, '/app/health/api/work/pause-backfill');
    assert.strictEqual(options.method, 'POST');
    posted = JSON.parse(options.body);
    return { ok: false };
  };
  await toggle.onclick();
  assert.deepStrictEqual(posted, { paused: true });
  assert.strictEqual(refreshed, 0);
  assert.strictEqual(block.querySelector('[data-work-backfill-result]').hidden, false);
  assert.strictEqual(toggle.disabled, false);
  context.fetch = async (route, options) => { posted = JSON.parse(options.body); return { ok: true }; };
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

function createBackupEnvironment(env = createDeviceEnvironment()) {
  const { doc, context, state } = env;
  state.registeredClients = [];
  const section = doc.createElement('section');
  section.id = 'backup';
  const summary = doc.createElement('p');
  summary.setAttribute('data-backup-summary', '');
  const facts = doc.createElement('div');
  facts.setAttribute('data-backup-facts', '');
  section.append(summary, facts);
  doc.body.appendChild(section);
  Object.assign(context, { AbortController, setTimeout, clearTimeout, logHealthError() {} });
  loadHealthCatalog(context);
  vm.runInContext(fs.readFileSync(path.resolve(crateDir, '..', 'solstone-core-backup-web', 'assets', 'backup-status.js'), 'utf8'), context);
  vm.runInContext(sourceBlock(loadHealthSource(), 'const backupSection =', 'function clearHealthStateError('), context);
  const read = async payload => {
    context.getJson = async path => {
      assert.strictEqual(path, '/app/backup/status');
      if (payload instanceof Error) throw payload;
      return payload;
    };
    await vm.runInContext('loadBackupStatus()', context);
  };
  return { ...env, section, summary, facts, read };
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
  assert.strictEqual(env.facts.querySelector('details').hasAttribute('open'), false);
  env.facts.querySelector('details').open = true;
  env.facts.querySelector('summary').focus();
  await env.read(backupSnapshot(failed));
  assert.strictEqual(env.facts.querySelector('details').open, true);
  assert.strictEqual(env.doc.activeElement, env.facts.querySelector('summary'));
  await env.read(new Error('failed read'));
  assert.strictEqual(env.state.backupView.tone, 'unavailable');
  assert.strictEqual(env.facts.children.length, 0);
  assert.strictEqual(env.doc.activeElement, env.summary);
  assert.strictEqual(env.verdict().key, 'HEALTH_GLANCE_BACKUP');
  await env.read(backupSnapshot(successfulBackup));
  assert.strictEqual(env.state.backupView.tone, 'neutral');
  assert.strictEqual(env.verdict().key, 'HEALTH_GLANCE_OK');
  await env.read(backupSnapshot(failed));
  env.facts.querySelector('summary').focus();
  await env.read(backupSnapshot(successfulBackup));
  assert.strictEqual(env.facts.querySelector('details'), null);
  assert.strictEqual(env.doc.activeElement, env.summary,
    'removing resolved technical details keeps keyboard focus at the backup status');
});

// Every read the top line rests on, through the page's own loaders and from the
// state the page opens with. Each read waits until the test settles it.
function createVerdictEnvironment() {
  const env = createBackupEnvironment(createHeldWorkEnvironment());
  const { context, elements, doc } = env;
  const source = loadHealthSource();
  const routes = { info: '/app/health/api/info', devices: '/app/network/api/clients',
    state: '/app/health/api/state', backup: '/app/backup/status' };
  const reads = {};
  const ask = route => new Promise((resolve, reject) => { reads[route] = { resolve, reject }; });
  elements.healthGlance = doc.createElement('div');
  elements.healthGlanceSentence = doc.createElement('p');
  elements.healthGlanceNote = doc.createElement('p');
  elements.healthGlanceNote.hidden = true;
  elements.healthGlanceNote.appendChild(doc.createElement('span'));
  elements.glanceErrorsValue = doc.createElement('span');
  elements.glanceErrorsLabel = doc.createElement('span');
  Object.assign(context, {
    todayKey: () => '20260101', dayKeyFromTimestamp: () => '',
    brainSnapshot: null, setTimeout: () => 0, clearTimeout() {}, getJson: ask,
    fetch: route => ask(route).then(payload => ({ ok: true, json: async () => payload })),
    renderBrainHealth() {}, renderStoragePrivacy() {}, renderIntegrityCard() {}, renderBacklogState() {},
    seedAgentErrors() {}, loadMediaBacklog() {},
    // The page's device card redraws the line when its list arrives or fails.
    updateObserve: () => context.updateStatusSummary(),
    renderWorkProgress: work => { env.state.work = work; },
  });
  vm.runInContext(
    sourceBlock(source, 'function formatGlanceSentence(', 'function renderBrainHealth(')
    + '{ const draw = renderGlanceVerdict; renderGlanceVerdict = next => { selection = next; draw(next); }; }'
    + sourceBlock(source, 'function clearHealthStateError(', 'function renderBacklogVerdict(')
    + sourceBlock(source, 'function renderAgentErrorsState(', 'function renderMediaBacklog(')
    + sourceBlock(source, 'let healthStateRequest = null;', 'function renderStoragePrivacy(')
    + 'Object.assign(state, (() => { ' + sourceBlock(source, 'const state = {', 'const escapeHtml =') + ' return state; })());'
    + sourceBlock(source, 'const healthInfoReady =', "fetch('/app/stats/api/usage"),
    context,
  );
  const settled = async () => { for (let i = 0; i < 6; i += 1) await new Promise(resolve => setImmediate(resolve)); };
  const start = () => vm.runInContext('loadRegisteredClients(); loadHealthState(); loadBackupStatus(); updateStatusSummary()', context);
  const payloads = {
    info: { hostname: 'studio', brain: { state: 'ready' } },
    devices: { clients: [] },
    // No integrity receipt yet: a new journal's answer, and still an answer.
    state: { work: {}, search_index: { state: 'ok' }, integrity: null, agent_errors: { ok: true, items: [] } },
    backup: backupSnapshot(successfulBackup),
  };
  const answer = async (name, payload = payloads[name]) => {
    if (name === 'live') env.receive({});
    else reads[routes[name]].resolve(payload);
    await settled();
  };
  const fail = async name => {
    reads[routes[name]].reject(new Error('read failed'));
    await settled();
  };
  const drawn = () => ({ key: context.selection.key, warns: elements.healthGlance.classList.contains('glance-attention') });
  start();
  return { ...env, start, answer, fail, drawn, payloads };
}

const VERDICT_READS = ['live', 'info', 'devices', 'state', 'backup'];

test('the top line says it is checking until every read is in, whichever is last', async () => {
  for (const last of VERDICT_READS) {
    const others = VERDICT_READS.filter(name => name !== last);
    for (const order of [others, [...others].reverse()]) {
      const env = createVerdictEnvironment();
      assert.deepStrictEqual(env.drawn(), { key: 'HEALTH_GLANCE_CHECKING', warns: false });
      for (const name of order) {
        await env.answer(name);
        assert.deepStrictEqual(env.drawn(), { key: 'HEALTH_GLANCE_CHECKING', warns: false }, `${name} in, ${last} out`);
      }
      await env.answer(last);
      assert.deepStrictEqual(env.drawn(), { key: 'HEALTH_GLANCE_OK', warns: false }, `${last} last`);
    }
  }
});

test('a real problem shows while other reads are still out', async () => {
  const failing = { state: 'failing', text: 'search needs attention' };
  const env = createVerdictEnvironment();
  await env.answer('state', { ...env.payloads.state, search_index: failing });
  assert.strictEqual(env.context.selection.vars.headline, failing.text);
  assert.strictEqual(env.drawn().warns, true);
});

test('devices still out never hide what the other reads already say', async () => {
  const known = [
    ['a day that keeps failing', 'HEALTH_GLANCE_WORK_RETRY', env => { env.state.legacyHolds = [{ day: '20260104', reason: 'a processing step keeps failing. try again' }]; }],
    ['an unfinished integrity check', 'HEALTH_GLANCE_INTEGRITY_INCOMPLETE', env => { env.state.integrity = { incomplete: true, findings: [] }; }],
    ['an unavailable backup', 'HEALTH_GLANCE_BACKUP', env => env.fail('backup')],
    ['a failed info read', 'HEALTH_GLANCE_BRAIN_ATTENTION', env => env.fail('info')],
    ['a failed state read', 'HEALTH_GLANCE_WORK_UNAVAILABLE', env => env.fail('state')],
  ];
  for (const [label, key, happen] of known) {
    const env = createVerdictEnvironment();
    const failed = { 'an unavailable backup': 'backup', 'a failed info read': 'info', 'a failed state read': 'state' }[label];
    for (const name of VERDICT_READS) if (name !== 'devices' && name !== failed) await env.answer(name);
    assert.deepStrictEqual(env.drawn(), { key: 'HEALTH_GLANCE_CHECKING', warns: false });
    await happen(env);
    env.context.updateStatusSummary();
    assert.deepStrictEqual(env.drawn(), { key, warns: true }, `${label}, devices out`);
    await env.answer('devices');
    assert.deepStrictEqual(env.drawn(), { key, warns: true }, `${label}, devices in`);
  }
});

test('a read that fails or never answers reads as unavailable until its answer lands', async () => {
  const unavailable = { info: 'HEALTH_GLANCE_BRAIN_ATTENTION', devices: 'HEALTH_GLANCE_DEVICES_UNAVAILABLE',
    state: 'HEALTH_GLANCE_WORK_UNAVAILABLE', backup: 'HEALTH_GLANCE_BACKUP' };
  for (const [name, key] of Object.entries(unavailable)) {
    const env = createVerdictEnvironment();
    for (const other of VERDICT_READS) if (other !== name) await env.answer(other);
    await env.fail(name);
    assert.deepStrictEqual(env.drawn(), { key, warns: true }, `${name} failed`);
  }
  // The shell ends a device read itself, so only the other three can stay out.
  for (const name of ['info', 'state', 'backup']) {
    const env = createVerdictEnvironment();
    for (const other of VERDICT_READS) if (other !== name) await env.answer(other);
    assert.strictEqual(env.drawn().key, 'HEALTH_GLANCE_CHECKING');
    env.clock.now += 30000;
    env.context.updateStatusSummary();
    assert.deepStrictEqual(env.drawn(), { key: unavailable[name], warns: true }, `${name} never answered`);
    await env.answer(name);
    assert.deepStrictEqual(env.drawn(), { key: 'HEALTH_GLANCE_OK', warns: false }, `${name} answered late`);
  }
});

test('a settled top line holds through a refresh, and a failed refresh is not all well', async () => {
  const env = createVerdictEnvironment();
  for (const name of VERDICT_READS) await env.answer(name);
  env.start();
  assert.strictEqual(env.drawn().key, 'HEALTH_GLANCE_OK');
  await env.fail('state');
  assert.strictEqual(env.drawn().key, 'HEALTH_GLANCE_WORK_UNAVAILABLE');
  env.start();
  assert.strictEqual(env.drawn().key, 'HEALTH_GLANCE_WORK_UNAVAILABLE');
  await env.answer('state');
  assert.strictEqual(env.drawn().key, 'HEALTH_GLANCE_OK');
});

test('an answer that says it does not know never ends in the good line', async () => {
  const answered = async (changed = {}, brain = 'ready') => {
    const env = createVerdictEnvironment();
    for (const name of VERDICT_READS) {
      await env.answer(name, name === 'info' ? { ...env.payloads.info, brain: { state: brain } }
        : name === 'state' ? { ...env.payloads.state, ...changed } : undefined);
    }
    return env;
  };
  const backlog = (state, not_yet = null) => ({ verdict: 'no recent answer about the backlog', not_yet, freshness: { state } });
  const good = { key: 'HEALTH_GLANCE_OK', warns: false };
  const unchecked = { inventory: null };

  for (const state of ['stale', 'unknown']) {
    const env = await answered({ backlog: backlog(state) });
    assert.strictEqual(env.elements.healthGlanceSentence.textContent, backlog(state).verdict, state);
    assert.strictEqual(env.drawn().warns, true, state);
  }
  assert.deepStrictEqual((await answered({ backlog: backlog('fresh') })).drawn(), good);
  assert.deepStrictEqual((await answered({ backlog: backlog('fresh'), work: unchecked })).drawn(),
    { key: 'HEALTH_GLANCE_WORK_UNAVAILABLE', warns: true });
  // Before the first night there is nothing to know yet.
  assert.deepStrictEqual((await answered({ backlog: backlog('unknown', 'first_night'), work: unchecked })).drawn(), good);

  // What is known to be wrong still leads.
  const failing = { state: 'failing', text: 'search needs attention' };
  const known = await answered({ backlog: backlog('stale'), work: unchecked, search_index: failing }, 'checking');
  assert.strictEqual(known.elements.healthGlanceSentence.textContent, failing.text);

  // A check under way reads as one, for as long as a read may stay out.
  const env = await answered({}, 'checking');
  assert.deepStrictEqual(env.drawn(), { key: 'HEALTH_GLANCE_CHECKING', warns: false });
  env.clock.now += 29999;
  env.context.updateStatusSummary();
  assert.deepStrictEqual(env.drawn(), { key: 'HEALTH_GLANCE_CHECKING', warns: false });
  env.clock.now += 1;
  env.context.updateStatusSummary();
  assert.deepStrictEqual(env.drawn(), { key: 'HEALTH_GLANCE_BRAIN_ATTENTION', warns: true });
  // A new check starts the time again, however long the page has been open.
  vm.runInContext("brainSnapshot = { state: 'checking' }", env.context);
  env.context.updateStatusSummary();
  assert.deepStrictEqual(env.drawn(), { key: 'HEALTH_GLANCE_CHECKING', warns: false });
  vm.runInContext("brainSnapshot = { state: 'ready' }", env.context);
  env.context.updateStatusSummary();
  assert.deepStrictEqual(env.drawn(), good);
});

test('items that can be tried again are a note under the good line, never a warning', async () => {
  const env = createVerdictEnvironment();
  const { render, cardinalQuantity } = env.context.window.JournalI18n;
  const note = env.elements.healthGlanceNote;
  const work = { inventory: { as_of_ms: env.clock.now, holds: [
    { retry_unit: 'u1', day: '20260102', reason: 'analysis_failed' }, { retry_unit: 'u2', day: '20260103', reason: 'analysis_failed' },
  ] } };
  for (const name of VERDICT_READS) await env.answer(name, name === 'state' ? { ...env.payloads.state, work } : undefined);
  const calm = { key: 'HEALTH_GLANCE_OK', warns: false };
  assert.deepStrictEqual(env.drawn(), calm);
  assert.strictEqual(env.elements.healthGlanceSentence.textContent, render('journal.window.home.health.ready'), 'the line today shows');
  assert.strictEqual(note.hidden, false);
  assert.strictEqual(note.querySelector('span').textContent,
    render('journal.window.health.glance.work.retry', [['count', '2'], ['quantity', cardinalQuantity(2)]]));

  // Everything that is wrong now still leads, in its own order.
  const held = { held: [{ partition: 'daily', reasons: ['root_live'] }], queues: { daily: 1 } };
  const problems = [
    [() => { env.state.backupView = { tone: 'attention', text: 'copy failed' }; }, 'HEALTH_GLANCE_BACKUP'],
    [() => { env.state.integrity = { findings: [{ tier: 1, kind: 'missing_original' }] }; }, 'HEALTH_GLANCE_INTEGRITY_ATTENTION'],
    [() => { env.receive(held); }, 'HEALTH_GLANCE_WORK_HELD'],
    [() => { env.state.registeredClients = [device('phone', { audio: rejection() })]; }, 'HEALTH_GLANCE_DEVICE_FAILING'],
  ];
  for (const [happen, key] of problems) {
    happen();
    env.context.updateStatusSummary();
    assert.deepStrictEqual(env.drawn(), { key, warns: true });
  }
  Object.assign(env.state, { backupView: { tone: 'neutral' }, integrity: null, registeredClients: [] });
  env.receive({});
  assert.deepStrictEqual(env.drawn(), calm);
  assert.strictEqual(note.hidden, false);

  // Today warns about a day that keeps failing, so this page does too.
  env.state.legacyHolds = [{ day: '20260104', reason: 'a processing step keeps failing. try again' }];
  env.context.updateStatusSummary();
  assert.deepStrictEqual(env.drawn(), { key: 'HEALTH_GLANCE_WORK_RETRY', warns: true });
  assert.strictEqual(note.hidden, true, 'one place says it');
  env.state.legacyHolds = [];
  env.state.work.inventory.holds = [{ day: '20260105', reason: 'corrupt_input', count: 1500 }];
  env.context.updateStatusSummary();
  assert.deepStrictEqual(env.drawn(), calm);
  assert.strictEqual(note.hidden, true, 'nothing here can be tried again');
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
  assert.strictEqual(env.facts.querySelectorAll('img').length, 0);
  assert.ok(env.facts.querySelector('details').textContent.includes(incomplete.detail));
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
  const read = async (attemptMatches, copyMatches, schedule) => {
    await env.read({
      ...backupSnapshot({ ...successfulBackup, last_success: successfulBackup }),
      last_backup_current_setup: attemptMatches,
      last_success_current_setup: copyMatches,
      schedule,
    });
    return {
      copy: env.facts.querySelectorAll('dd').at(-2).textContent,
      schedule: env.facts.querySelector('p').textContent,
    };
  };
  const earlier = await read(true, false, { enabled: false });
  const current = await read(true, true, { enabled: true });
  const unknown = await read(true, null, null);
  assert.notStrictEqual(earlier.copy, current.copy);
  assert.notStrictEqual(unknown.copy, current.copy);
  assert.notStrictEqual(earlier.copy, unknown.copy);
  assert.strictEqual(new Set([earlier.schedule, current.schedule, unknown.schedule]).size, 3);
  assert.strictEqual(env.state.backupView.tone, 'neutral');

  await env.read({
    ...backupSnapshot({ status: 'error', time: successfulBackup.time, last_success: successfulBackup }),
    last_backup_current_setup: false,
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
  finish(backupSnapshot(successfulBackup));
  await pending;
  assert.strictEqual(env.state.backupView, before);
  const replacement = env.doc.createElement('section');
  replacement.id = 'backup';
  env.doc.body.appendChild(replacement);
  let reads = 0;
  env.context.getJson = async () => { reads++; return backupSnapshot(successfulBackup); };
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

test('refreshStatusReads records fetch of /app/health/api/speech-setup and does not fetch /app/health/api/state', async () => {
  const env = createSpeechEnvironment();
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
  assert.strictEqual(env.speechSetup.getAttribute('data-state'), 'downloading');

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
  env.context.getJson = url => {
    calls.push(url);
    return new Promise(resolve => { finishPrimary = resolve; });
  };
  env.context.window.apiJson = url => {
    calls.push(url);
    return new Promise(resolve => { finishMedia = resolve; });
  };
  Object.assign(env.context, {
    clearHealthStateError() {}, renderWorkProgress() {}, renderBacklogState() {},
    renderAgentErrorsState() {}, renderHealthStateError() {},
  });
  vm.runInContext(sourceBlock(env.source, 'function renderMediaBacklog(', 'function renderWorkProgress('), env.context);
  vm.runInContext(sourceBlock(env.source, 'async function readHealthState()', 'let timeoutFired ='), env.context);
  const primary = vm.runInContext('readHealthState()', env.context);
  assert.deepStrictEqual(calls, ['/app/health/api/state']);
  finishPrimary({ work: {}, search_index: {}, backlog: {}, agent_errors: {} });
  await primary;
  assert.deepStrictEqual(calls, ['/app/health/api/state', '/app/health/api/media-backlog']);
  assert.strictEqual(env.doc.getElementById('mediaBacklogLine'), null);
  finishMedia({ segment_backlog: { not_sensed: 7 } });
  await Promise.resolve();
  await Promise.resolve();
  assert.ok(env.doc.getElementById('mediaBacklogLine').textContent.includes('7'));
  env.context.window.apiJson = async url => {
    calls.push(url);
    return { segment_backlog: { not_sensed: 0 } };
  };
  await vm.runInContext('loadMediaBacklog()', env.context);
  assert.strictEqual(env.doc.getElementById('mediaBacklogLine'), null);
  let reportedError = false;
  const mediaCallsBeforeFailure = calls.filter(url => url === '/app/health/api/media-backlog').length;
  env.context.getJson = async () => { throw new Error('primary failed'); };
  env.context.renderHealthStateError = () => { reportedError = true; };
  await vm.runInContext('readHealthState()', env.context);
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

  const initHealthCode = sourceBlock(env.source, 'function initHealth()', "document.addEventListener('workspace:mounted'");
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
  const [before, fold] = markup.split('<details class="technical-details" id="technicalDetails">');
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
  vm.runInContext(sourceBlock(env.source, 'function initHealth()', "document.addEventListener('workspace:mounted'"), env.context);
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
  vm.runInContext(focusSource, context, { filename: 'focus.js' });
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

  // 8. a long list of unlisted facets shares one card, folds past five, and stays open across refreshes
  const manyMaintenance = Array.from({ length: 7 }, (_, i) => ({
    tier: 2,
    kind: 'undeclared_facet',
    facet: `folder${i + 1}`,
    path: `facets/folder${i + 1}`,
  }));
  render({ state: 'maintenance', checked_at_ms: 1778760000000, days_checked: 5, days_total: 5, days_unreadable: 0, incomplete: false, findings: manyMaintenance, older_missing_originals: [] });
  const more = env.findings.querySelector('.integrity-maintenance-more');
  assert.ok(more, 'extra maintenance findings collapse into details');
  assert.strictEqual(more.open, false);
  assert.strictEqual(more.querySelectorAll('.integrity-facet-row').length, 2);
  assert.strictEqual(env.findings.querySelectorAll('.integrity-facet-row').length, 7);
  assert.strictEqual(env.findings.querySelectorAll('.integrity-finding').length, 1);
  more.open = true;
  render({ state: 'maintenance', checked_at_ms: 1778760000000, days_checked: 5, days_total: 5, days_unreadable: 0, incomplete: false, findings: manyMaintenance, older_missing_originals: [] });
  assert.strictEqual(env.findings.querySelector('.integrity-maintenance-more')?.open, true);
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
    brainSnapshot: { state: 'ready' },
    connectError: false,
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
  vm.runInContext(sourceBlock(source, 'function selectIntegrityGlance(', 'function formatGlanceSentence('), context);

  const base = () => ({
    agents: new Map(),
    imports: new Map(),
    crashed: new Map(),
    clients: new Map(),
    services: new Map([['convey', {}]]),
    connected: true,
    heldWorkCurrent: true,
    agentErrorsLoaded: true,
    registeredClients: [],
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
  env.context.r = snapshot(garden, facet('attic'));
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

  env.setNextResponse({ status: 200, ok: true, body: { status: 'ok', integrity: snapshot(facet('attic')) } });
  await press('garden', 'facet-add');
  assert.strictEqual(result('garden').dataset.tone, 'info', 'the row stays to say what happened');
  assert.strictEqual(row('garden').querySelector('button'), null);
  assert.ok(row('attic').querySelector('button'), 'the others still offer both actions');
  assert.ok(!top.textContent);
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

test('media backlog error renders honest message instead of silent 0', async () => {
  const doc = new Document();
  const brain = doc.createElement('section');
  brain.id = 'brain';
  doc.body.appendChild(brain);
  const context = vm.createContext({
    document: doc,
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
  assert.ok(corruptRow.querySelector('[data-hold-guidance] a[href="/app/transcripts/20261120?stream=default#100000_60"]'), 'links to the item itself');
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

  // One pending day follows the same rule.
  env.context.data = { verdict: '1 day is still catching up.', oldest_pending_day: '20261129', pending_days: 1 };
  vm.runInContext('renderBacklogVerdict(verdictLine, data, 0)', env.context);
  const single = env.verdictLine.querySelector('a');
  assert.strictEqual(single.getAttribute('href'), '#processingHolds');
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
  env.setRespond(async (route, body) => ({ ok: true, json: async () => (body.unit === 'u1' ? { status: 'saved' } : { status: 'held', message: 'still held' }) }));
  await rows[0].querySelector('button').onclick();
  assert.deepStrictEqual(env.fetches.map(call => call.body.unit), ['u1', 'u2']);
  assert.deepStrictEqual(env.reloads, [2], 'one reload, after both');
  const feedback = rows[0].querySelector('[data-retry-feedback]').textContent;
  assert.ok(feedback.includes('1') && feedback.includes('2') && feedback.endsWith('still held'), feedback);
  // A dropped request is that unit's answer; the others are still sent.
  env.fetches.length = 0;
  env.setRespond(async (route, body) => {
    if (body.unit === 'u1') throw new Error('offline');
    return { ok: true, json: async () => ({ status: 'saved' }) };
  });
  await rows[0].querySelector('button').onclick();
  assert.deepStrictEqual(env.fetches.map(call => call.body.unit), ['u1', 'u2']);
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
  assert.strictEqual(link.getAttribute('href'), `/app/transcripts/${holds[32].day}?stream=desk#101500_60`);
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

runAsyncCases().catch((error) => {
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
    if (n === 1) { await first; return { ok: true, json: async () => ({ status: 'saved' }) }; }
    if (n === 2) return { ok: true, json: async () => ({ status: 'changed', message: 'that work has changed' }) };
    if (n === 3) return { ok: false, status: 409, json: async () => ({ status: 'held', message: 'still held' }) };
    throw new Error('offline');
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
  assert.strictEqual(env.retry.go.disabled, true);
  assert.strictEqual(env.retry.cancel.disabled, true);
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
  env.setRespond(async () => ({ ok: true, json: async () => ({ status: 'saved' }) }));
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
  assert.ok(links1.includes('/app/transcripts/'), 'links to transcripts when waiting_count > 0');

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
  assert.ok(!host.querySelectorAll('a').some((a) => a.getAttribute('href') === '/app/thinking/'), 'no thinking link when local pilot ineligible');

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
      wireBacklogReprocessActions() {},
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

  // Single pending day with no hold for that day and no queued hold -> jumps to #workProgress.
  env.context.state.heldWorkSnapshot = null;
  env.context.state.work.inventory.holds = [
    { day: '20261110', reason: 'thinking_unavailable', count: 2 },
  ];
  env.render();
  env.context.data = { verdict: '1 day is still catching up.', oldest_pending_day: '20261219', pending_days: 1 };
  vm.runInContext('renderBacklogVerdict(verdictLine, data, 0)', env.context);
  env.progress.scrolledIntoView = false;
  env.list.open = false;
  env.click(env.verdictLine.querySelector('a'));
  assert.strictEqual(env.progress.scrolledIntoView, true, 'single non-held pending day scrolls to workProgress');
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
