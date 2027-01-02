// SPDX-License-Identifier: AGPL-3.0-only
// Copyright (c) 2026 sol pbc

const assert = require('assert');
const fs = require('fs');
const path = require('path');
const vm = require('vm');
const { journalContext } = require('./journal_catalog_dom.js');

const crateDir = process.argv[2];
assert.ok(crateDir, 'crate directory argument is required');
const generatedShell = JSON.parse(fs.readFileSync(process.argv[3], 'utf8'));
assert.ok(Array.isArray(generatedShell.apps) && generatedShell.apps.length > 0, 'generated apps');
assert.strictEqual(generatedShell.pinned, undefined, 'cached payload carries no pinned list');

class ClassList {
  constructor(element) {
    this.element = element;
    this.values = new Set();
  }

  setFromString(value) {
    this.values = new Set(String(value || '').split(/\s+/).filter(Boolean));
  }

  sync() {
    if (this.values.size) {
      this.element.attributes.class = Array.from(this.values).join(' ');
    } else {
      delete this.element.attributes.class;
    }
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
  return attribute.slice(5).replace(/-([a-z])/g, (_, character) => character.toUpperCase());
}

function parseAttributes(source, element) {
  const attributePattern = /([^\s=]+)(?:\s*=\s*(?:"([^"]*)"|'([^']*)'|([^\s"'>]+)))?/g;
  let match;
  while ((match = attributePattern.exec(source))) {
    const name = match[1];
    const value = match[2] ?? match[3] ?? match[4] ?? '';
    element.setAttribute(name, value);
  }
}

function parseHtml(html, root) {
  root.children.slice().forEach((child) => root.removeChild(child));
  const stack = [root];
  const tagPattern = /<\/?[^>]+>/g;
  let match;
  while ((match = tagPattern.exec(html))) {
    const token = match[0];
    if (token.startsWith('</')) {
      const tagName = token.slice(2, -1).trim().toUpperCase();
      const index = stack.map((element) => element.tagName).lastIndexOf(tagName);
      if (index > 0) stack.length = index;
      continue;
    }
    if (token.startsWith('<!')) continue;
    const selfClosing = token.endsWith('/>');
    const parts = /^<\s*([^\s/>]+)([\s\S]*?)\/?>$/.exec(token);
    if (!parts) continue;
    const child = root.ownerDocument.createElement(parts[1]);
    parseAttributes(parts[2], child);
    const words = /^[^<]+/.exec(html.slice(tagPattern.lastIndex));
    if (words) child._textContent = words[0];
    stack[stack.length - 1].appendChild(child);
    if (!selfClosing && !['BR', 'IMG', 'INPUT', 'META', 'LINK'].includes(child.tagName)) {
      stack.push(child);
    }
  }
}

function selectorMatches(element, selector) {
  selector = selector.trim();
  const notMatch = selector.match(/:not\(([^)]+)\)$/);
  if (notMatch) {
    if (selectorMatches(element, notMatch[1])) return false;
    selector = selector.slice(0, notMatch.index);
  }

  const attributes = [...selector.matchAll(/\[([^\]=]+)(?:=["']?([^\]"']+)["']?)?\]/g)];
  selector = selector.replace(/\[[^\]]+\]/g, '');
  const idMatch = selector.match(/#([\w-]+)/);
  const classMatches = [...selector.matchAll(/\.([\w-]+)/g)];
  const tagMatch = selector.match(/^[a-zA-Z][\w-]*/);
  if (tagMatch && element.tagName !== tagMatch[0].toUpperCase()) return false;
  if (idMatch && element.id !== idMatch[1]) return false;
  if (classMatches.some((match) => !element.classList.contains(match[1]))) return false;
  return attributes.every((match) => {
    if (!element.hasAttribute(match[1])) return false;
    return match[2] === undefined || element.getAttribute(match[1]) === match[2];
  });
}

function matchesSelector(element, selector) {
  return selector.split(',').some((part) => selectorMatches(element, part));
}

function queryAll(root, selector) {
  const pieces = selector.trim().split(/\s+/);
  let candidates = [root];
  for (const piece of pieces) {
    const next = [];
    for (const candidate of candidates) {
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
    candidates = next;
  }
  return candidates;
}

function notifyMutation(record) {
  for (const observer of record.target.ownerDocument.observers) {
    if (!observer.options.attributes) continue;
    if (observer.options.attributeFilter && !observer.options.attributeFilter.includes(record.attributeName)) continue;
    observer.callback([record]);
  }
}

// Plain words given to `append` or `replaceChildren`.
const isText = (node) => node.tagName === '#TEXT';
function textNode(text) {
  const node = new Element('#text', null);
  node.textContent = text;
  return node;
}

class Element {
  constructor(tagName, ownerDocument) {
    this.tagName = tagName.toUpperCase();
    this.ownerDocument = ownerDocument;
    this.attributes = {};
    // Iterable like a NamedNodeMap, without adding an enumerable key.
    Object.defineProperty(this.attributes, Symbol.iterator, {
      value: function* attributes() {
        for (const [name, value] of Object.entries(this)) yield { name, value };
      },
    });
    this.children = [];
    this.parentElement = null;
    this.listeners = {};
    this.style = {
      setProperty(name, value) { this[name] = value; },
      removeProperty(name) { delete this[name]; },
    };
    this.dataset = {};
    this.classList = new ClassList(this);
    this.value = '';
    this.disabled = false;
    this.isContentEditable = false;
    this._innerHTML = '';
  }

  get childNodes() { return this.children; }

  get id() {
    return this.getAttribute('id') || '';
  }

  set id(value) {
    this.setAttribute('id', value);
  }

  get className() {
    return this.getAttribute('class') || '';
  }

  set className(value) {
    this.setAttribute('class', value);
  }

  get href() {
    return this.getAttribute('href') || '';
  }

  set href(value) {
    if (value) this.setAttribute('href', value);
    else this.removeAttribute('href');
  }

  get hidden() {
    return this.hasAttribute('hidden');
  }

  set hidden(value) {
    if (value) this.setAttribute('hidden', '');
    else this.removeAttribute('hidden');
  }

  get inert() {
    return this.hasAttribute('inert');
  }

  set inert(value) {
    if (value) this.setAttribute('inert', '');
    else this.removeAttribute('inert');
  }

  get isConnected() {
    let current = this;
    while (current.parentElement) current = current.parentElement;
    return current === this.ownerDocument.body || current === this.ownerDocument.documentElement;
  }

  get innerHTML() {
    return this._innerHTML;
  }

  set innerHTML(value) {
    this._innerHTML = String(value);
    parseHtml(this._innerHTML, this);
  }

  get textContent() {
    return this.children.some(isText) ? this.children.map((child) => child.textContent).join('') : this._textContent || '';
  }

  set textContent(value) {
    this.children = this.children.filter((child) => !isText(child));
    this._textContent = String(value);
  }

  setAttribute(name, value) {
    this.attributes[name] = String(value);
    if (name === 'class') this.classList.setFromString(value);
    if (name.startsWith('data-')) this.dataset[dataKey(name)] = String(value);
    notifyMutation({ target: this, attributeName: name });
  }

  getAttribute(name) {
    return Object.prototype.hasOwnProperty.call(this.attributes, name) ? this.attributes[name] : null;
  }

  hasAttribute(name) {
    return Object.prototype.hasOwnProperty.call(this.attributes, name);
  }

  removeAttribute(name) {
    delete this.attributes[name];
    if (name === 'class') this.classList.setFromString('');
    if (name.startsWith('data-')) delete this.dataset[dataKey(name)];
    notifyMutation({ target: this, attributeName: name });
  }

  get firstElementChild() {
    return this.children[0] || null;
  }

  appendChild(child) {
    if (child.parentElement) child.parentElement.removeChild(child);
    child.parentElement = this;
    this.children.push(child);
    return child;
  }

  append(...children) {
    children.forEach((child) => this.appendChild(typeof child === 'string' ? textNode(child) : child));
  }

  replaceChildren(...children) {
    this.children.slice().forEach(child => this.removeChild(child));
    this.append(...children);
  }

  insertBefore(child, before) {
    if (!before) return this.appendChild(child);
    if (child.parentElement) child.parentElement.removeChild(child);
    child.parentElement = this;
    this.children.splice(this.children.indexOf(before), 0, child);
    return child;
  }

  removeChild(child) {
    this.children = this.children.filter((item) => item !== child);
    child.parentElement = null;
  }

  remove() {
    if (this.parentElement) this.parentElement.removeChild(this);
  }

  replaceWith(other) {
    const parent = this.parentElement;
    if (!parent) return;
    parent.insertBefore(other, this);
    parent.removeChild(this);
  }

  contains(candidate) {
    if (candidate === this) return true;
    return this.children.some((child) => child.contains(candidate));
  }

  matches(selector) {
    return matchesSelector(this, selector);
  }

  closest(selector) {
    let current = this;
    while (current) {
      if (current.matches(selector)) return current;
      current = current.parentElement;
    }
    return null;
  }

  querySelector(selector) {
    return queryAll(this, selector)[0] || null;
  }

  querySelectorAll(selector) {
    return queryAll(this, selector);
  }

  addEventListener(type, listener) {
    (this.listeners[type] ||= []).push(listener);
  }

  removeEventListener(type, listener) {
    const list = this.listeners[type];
    if (!list) return;
    const index = list.indexOf(listener);
    if (index !== -1) list.splice(index, 1);
  }

  dispatchEvent(event) {
    event.target ||= this;
    event.currentTarget = this;
    event.preventDefault ||= function () { this.defaultPrevented = true; };
    event.stopPropagation ||= function () { this.cancelBubble = true; };
    for (const listener of this.listeners[event.type] || []) listener.call(this, event);
    if (event.bubbles && !event.cancelBubble && this.parentElement) this.parentElement.dispatchEvent(event);
    else if (event.bubbles && !event.cancelBubble && this === this.ownerDocument.documentElement) {
      this.ownerDocument.dispatchEvent(event);
    }
    return !event.defaultPrevented;
  }

  getClientRects() {
    return this.isConnected && !this.hidden && this.style.display !== 'none' ? [{}] : [];
  }

  focus() {
    this.ownerDocument.activeElement = this;
  }
}

class Document {
  constructor() {
    this.observers = new Set();
    this.listeners = {};
    this.documentElement = new Element('html', this);
    this.head = new Element('head', this);
    this.documentElement.appendChild(this.head);
    this.body = new Element('body', this);
    this.documentElement.appendChild(this.body);
    this.activeElement = this.body;
  }

  createElementNS(_, tag) { return this.createElement(tag); }
  createElement(tagName) {
    const element = new Element(tagName, this);
    if (element.tagName === 'TEMPLATE') element.content = element;
    return element;
  }

  getElementById(id) {
    return this.querySelector('#' + id);
  }

  querySelector(selector) {
    if (selector === 'body') return this.body;
    if (selector === 'html') return this.documentElement;
    return this.documentElement.querySelector(selector);
  }

  querySelectorAll(selector) {
    return this.documentElement.querySelectorAll(selector);
  }

  addEventListener(type, listener) {
    (this.listeners[type] ||= []).push(listener);
  }

  removeEventListener(type, listener) {
    const list = this.listeners[type];
    if (!list) return;
    const index = list.indexOf(listener);
    if (index !== -1) list.splice(index, 1);
  }

  dispatchEvent(event) {
    event.target ||= this;
    event.currentTarget = this;
    event.preventDefault ||= function () { this.defaultPrevented = true; };
    event.stopPropagation ||= function () { this.cancelBubble = true; };
    for (const listener of this.listeners[event.type] || []) listener.call(this, event);
    return !event.defaultPrevented;
  }
}

class MutationObserverShim {
  constructor(callback) {
    this.callback = callback;
  }

  observe(target, options) {
    if (!target) return;
    this.options = options;
    (target.ownerDocument || target).observers.add(this);
  }
}

function event(type, options = {}) {
  return {
    type,
    bubbles: Boolean(options.bubbles),
    key: options.key,
    detail: options.detail,
    target: options.target,
    defaultPrevented: false,
    cancelBubble: false,
    preventDefault() { this.defaultPrevented = true; },
    stopPropagation() { this.cancelBubble = true; },
    stopImmediatePropagation() { this.cancelBubble = true; },
  };
}

function addStaticElement(document, tagName, attributes = {}) {
  const element = document.createElement(tagName);
  Object.entries(attributes).forEach(([name, value]) => element.setAttribute(name, value));
  document.body.appendChild(element);
  return element;
}

// `/api/shell` names the served apps beside the per-request part; the app
// definitions ship in the shell's script bundle, as SOL_SHELL_REGISTRY.
function perRequest(shell) {
  return {
    app_names: shell.apps.map((app) => app.name),
    clock: shell.clock,
    pin_offers_seen: shell.pin_offers_seen || [],
    pinned: shell.pinned,
    version: shell.version,
  };
}

function shellFixture(options = {}) {
  const shell = JSON.parse(JSON.stringify(generatedShell));
  shell.pinned = Object.prototype.hasOwnProperty.call(options, 'pinned')
    ? options.pinned.slice()
    : ['memories', 'entities', 'activities', 'curation'];
  shell.pin_offers_seen = Object.prototype.hasOwnProperty.call(options, 'pinOffersSeen')
    ? options.pinOffersSeen.slice()
    : [];
  return shell;
}

function createHarness(options = {}) {
  const fixtureOptions = {};
  if (Object.prototype.hasOwnProperty.call(options, 'pinned')) {
    fixtureOptions.pinned = options.pinned;
  }
  if (Object.prototype.hasOwnProperty.call(options, 'pinOffersSeen')) {
    fixtureOptions.pinOffersSeen = options.pinOffersSeen;
  }
  const shell = options.shell || shellFixture(fixtureOptions);
  const fetchCalls = [];
  const surfaceCalls = [];
  const logErrors = [];
  const readyCalls = [];
  const marks = [];
  const warnings = [];
  const setTimeoutFn = options.setTimeout || setTimeout;
  const clearTimeoutFn = options.clearTimeout || clearTimeout;
  const fetch = (url) => {
    const requested = String(url);
    fetchCalls.push(requested);
    const fixture = options.fetchResponses?.[requested];
    if (!fixture) {
      if (requested === '/api/streams/labels') {
        return Promise.resolve({
          ok: true,
          status: 200,
          text() { return Promise.resolve(JSON.stringify({ status: 'complete', labels: {} })); },
          json() { return Promise.resolve({ status: 'complete', labels: {} }); },
        });
      }
      return Promise.reject(new Error('unexpected fetch ' + requested));
    }
    const status = fixture.status !== undefined ? fixture.status : 200;
    const body = fixture.body || '';
    return Promise.resolve({
      ok: fixture.ok !== undefined ? fixture.ok : (status >= 200 && status < 300),
      status,
      redirected: Boolean(fixture.redirected),
      url: fixture.url || requested,
      text() { return typeof fixture.text === 'function' ? fixture.text() : Promise.resolve(body); },
      json() { return typeof fixture.json === 'function' ? fixture.json() : Promise.resolve().then(() => JSON.parse(body)); },
    });
  };
  const document = new Document();
  if (options.locale) document.documentElement.lang = options.locale;
  addStaticElement(document, 'nav', { id: 'app-rail', class: 'app-rail', 'aria-label': 'views' });
  addStaticElement(document, 'nav', { id: 'app-dock', class: 'app-dock', 'aria-label': 'views' });
  addStaticElement(document, 'span', { id: 'status-live-region', role: 'status', class: 'visually-hidden' });
  addStaticElement(document, 'div', { id: 'status-pane', class: 'status-pane' });
  addStaticElement(document, 'main', { id: 'main-content', tabindex: '-1' });

  const windowListeners = {};
  const navigator = { userAgent: options.userAgent || 'Mozilla/5.0 (X11; Linux x86_64)' };
  const location = {
    href: 'http://localhost' + (options.pathname || '/app/home/'),
    origin: 'http://localhost',
    pathname: options.pathname || '/app/home/',
    search: '',
    hash: '',
    assigned: null,
    reloads: 0,
    assign(url) { this.assigned = url; },
    reload() { this.reloads += 1; },
  };
  const window = {
    isGatewayFailure: (response) => [502, 503, 504].includes(response?.status),
    document,
    Element,
    MutationObserver: MutationObserverShim,
    setTimeout: setTimeoutFn,
    clearTimeout: clearTimeoutFn,
    clearInterval() {},
    navigator,
    location,
    top: null,
    matchMedia(query) {
      const text = String(query || '');
      const matches = text.includes('hover: none') && text.includes('pointer: coarse')
        ? Boolean(options.coarse)
        : Boolean(options.mobile);
      return { matches, addEventListener() {} };
    },
    requestAnimationFrame(callback) { callback(); },
    cancelAnimationFrame() {},
    getComputedStyle(element) {
      return {
        display: element.hidden || element.style.display === 'none' ? 'none' : 'block',
        position: element.style.position || 'static',
      };
    },
    sessionStorage: options.sessionStorage || { getItem() { return null; }, setItem() {}, removeItem() {} },
    localStorage: options.localStorage || { getItem() { return null; }, setItem() {}, removeItem() {} },
    URL,
    addEventListener(type, listener) { (windowListeners[type] ||= []).push(listener); },
    removeEventListener(type, listener) {
      windowListeners[type] = (windowListeners[type] || []).filter((item) => item !== listener);
    },
    dispatchEvent(dispatched) {
      dispatched.target ||= window;
      for (const listener of windowListeners[dispatched.type] || []) listener.call(window, dispatched);
      return !dispatched.defaultPrevented;
    },
    CustomEvent: class CustomEvent {
      constructor(type, options = {}) { this.type = type; this.detail = options.detail; }
    },
    SOL_SHELL_REGISTRY: { apps: shell.apps, settings: shell.settings },
    solContinuity: { onReturn: () => () => {}, resting: () => false },
    whenShellReady(callback) { callback(shell); },
    resolveSolShellReady(data) { readyCalls.push(data); },
    apiJson(url) {
      if (url === '/api/shell') return Promise.resolve(perRequest(shell));
      return Promise.reject(new Error('unexpected apiJson ' + url));
    },
    fetch,
  };
  if (options.boot) {
    window.SurfaceState = {
      empty(state) {
        surfaceCalls.push({ kind: 'empty', state });
        return '<div class="surface-state surface-state--empty" data-surface-state="empty"></div>';
      },
      error(state) {
        surfaceCalls.push({ kind: 'error', state });
        return '<div class="surface-state surface-state--error" data-surface-state="error"></div>';
      },
    };
    window.logError = (error, context) => { logErrors.push({ error, context }); };
  }
  window.window = window;
  window.top = window;
  const context = journalContext({
    window,
    document,
    Element,
    navigator,
    location,
    localStorage: window.localStorage,
    MutationObserver: MutationObserverShim,
    URL,
    URLSearchParams,
    setTimeout: setTimeoutFn,
    clearTimeout: clearTimeoutFn,
    requestAnimationFrame: window.requestAnimationFrame,
    getComputedStyle: window.getComputedStyle,
    CustomEvent: window.CustomEvent,
    fetch,
    AbortController,
    console: { ...console, debug() {}, warn(message) { warnings.push(message); } },
    performance: { mark(name, options) { marks.push({ name, detail: options?.detail }); } },
  });
  const read = (file) => fs.readFileSync(path.join(crateDir, 'assets/static', file), 'utf8');
  const surfaceStub = window.SurfaceState;
  if (options.api) {
    const stubApiJson = window.apiJson;
    vm.runInContext(read('api.js'), context, { filename: 'api.js' });
    window.apiJson = stubApiJson;
  }
  vm.runInContext(read('convey_icons.js'), context, { filename: 'convey_icons.js' });
  vm.runInContext(read('app.js'), context, { filename: 'app.js' });
  if (options.boot) {
    window.SurfaceState = surfaceStub;
  }
  vm.runInContext(read('journal-web-host.js'), context, { filename: 'journal-web-host.js' });
  if (options.capable) {
    navigator.userAgent = `${navigator.userAgent} ${window.solstoneJournalWebHost.userAgentProduct}`;
  }
  if (options.capability) {
    window[window.solstoneJournalWebHost.javascriptCapability] = 1;
  }
  vm.runInContext(read('external-navigation.js'), context, { filename: 'external-navigation.js' });
  vm.runInContext(read('modal_layer.js'), context, { filename: 'modal_layer.js' });
  vm.runInContext(read('presentation_mode.js'), context, { filename: 'presentation_mode.js' });
  if (options.report) {
    vm.runInContext(read('report-error.js'), context, { filename: 'report-error.js' });
  }
  vm.runInContext(read('date_format.js'), context, { filename: 'date_format.js' });
  if (options.dashboardHost) window.solDashboardHost = options.dashboardHost;
  vm.runInContext(read('mount-workspace.js'), context, { filename: 'mount-workspace.js' });
  // The bundle's read store, view contract and router, in its order: the
  // shell's boot takes an undated address's day through the router.
  // What a failed change proves is api.js's to say; here it proves nothing.
  window.writeOutcome ??= (error, { refused } = {}) => {
    if (error.outcome) return error.outcome;
    const named = typeof refused === 'function' ? refused(error) : (refused || []).includes(error.reasonCode);
    return named ? 'refused' : 'unknown';
  };
  window.readOutcome ??= () => 'failed';
  window.history ??= { state: null };
  for (const name of ['store.js', 'moves.js', 'views.js', 'places.js', 'writes.js', 'router.js']) {
    vm.runInContext(read(name), context, { filename: name });
  }
  if (options.boot) {
    vm.runInContext(read('convey_copy.js'), context, { filename: 'convey_copy.js' });
  }
  const bootSource = read('shell_boot.js').replace(
    /\s*boot\(\);\s*\}\)\(\);\s*$/,
    '\n  window.__shellChrome = window.solShellChrome;\n'
      + (options.boot ? '  window.__shellBoot = boot;\n' : '')
      + '})();\n',
  );
  vm.runInContext(bootSource, context, { filename: 'shell_boot.js' });
  vm.runInContext(
    fs.readFileSync(
      path.resolve(crateDir, '..', 'solstone-core-backup-web', 'assets', 'backup-status.js'),
      'utf8',
    ),
    context,
    { filename: 'backup-status.js' },
  );
  vm.runInContext(
    fs.readFileSync(path.join(crateDir, 'assets/more/more.js'), 'utf8'),
    context,
    { filename: 'more.js' },
  );
  return {
    document,
    window,
    context,
    chrome: window.__shellChrome,
    shell,
    boot: options.boot ? () => window.__shellBoot() : null,
    fetchCalls,
    surfaceCalls,
    logErrors,
    readyCalls,
    marks,
    warnings,
  };
}

function renderChrome(harness, currentAppName) {
  const app = harness.shell.apps.find((candidate) => candidate.name === currentAppName);
  assert.ok(app, 'fixture app ' + currentAppName + ' exists');
  harness.window.location.pathname = '/app/' + currentAppName + '/';
  harness.chrome.renderAppRail(harness.shell, currentAppName);
  harness.chrome.renderAppDock(harness.shell, currentAppName);
  harness.chrome.renderStatusInstrument();
}

function namedApps(slot) {
  return slot.querySelectorAll('[data-app-name]').map((element) => element.getAttribute('data-app-name'));
}

function moreLabel(html) {
  const match = html.match(/data-app-name="more"[^>]*>[\s\S]*?<span class="app-chrome-label">([^<]*)<\/span>/);
  return match && match[1];
}

function appNames(elements) {
  return elements.map((element) => {
    const named = element.getAttribute('data-app-name');
    if (named) return named;
    const link = element.querySelector('a');
    return link.getAttribute('href').split('/').filter(Boolean)[1];
  });
}

let cases = 0;
function testCase(name, fn) {
  try {
    fn();
    cases += 1;
  } catch (error) {
    error.message = name + ': ' + error.message;
    throw error;
  }
}

const asyncCases = [];
function asyncCase(name, fn) {
  asyncCases.push(async () => {
    try {
      await fn();
      cases += 1;
    } catch (error) {
      error.message = name + ': ' + error.message;
      throw error;
    }
  });
}

testCase('launcher markup and wiring are gone', () => {
  const html = fs.readFileSync(path.join(crateDir, 'assets/static/shell.html'), 'utf8');
  const boot = fs.readFileSync(path.join(crateDir, 'assets/static/shell_boot.js'), 'utf8');
  const css = fs.readFileSync(path.join(crateDir, 'assets/static/app.css'), 'utf8');
  assert.ok(!html.includes('app-launcher'));
  assert.ok(!html.includes('journal apps'));
  assert.ok(html.includes('aria-label="{{journal.window.shell.views}}"'));
  assert.ok(!boot.includes('renderAppLauncher'));
  assert.ok(!boot.includes('data-app-launcher'));
  assert.ok(!boot.includes('presentation-mode:change'));
  assert.ok(!boot.includes('journal apps'));
  assert.ok(!css.includes('app-launcher'));
});

testCase('the link past the menus goes to the content without an address, and is the browser\'s until the content is there', () => {
  const html = fs.readFileSync(path.join(crateDir, 'assets/static/shell.html'), 'utf8');
  // The script right after the link, so it works before any file of the page is here.
  const own = html.match(/class="skip-link">[^<]*<\/a>\s*<script>([\s\S]*?)<\/script>/)[1];
  assert.ok(html.indexOf('class="skip-link"') < html.indexOf('<main id="main-content"'));
  assert.match(html, /<main id="main-content"[^>]* tabindex="-1"/, 'the content can take the focus');
  const did = [];
  let main = null;
  let press = null;
  vm.runInNewContext(own, { document: {
    querySelector: (selector) => ({ addEventListener: (type, fn) => { assert.deepStrictEqual([selector, type], ['.skip-link', 'click']); press = fn; } }),
    getElementById: (id) => (id === 'main-content' ? main : null),
  } });
  const pressed = (keys = {}) => {
    did.length = 0;
    press({ ...keys, preventDefault: () => did.push('taken') });
    return did.slice();
  };
  assert.deepStrictEqual(pressed(), [], 'not there yet');
  main = { focus: () => did.push('focus'), scrollIntoView: () => did.push('scroll') };
  assert.deepStrictEqual(pressed(), ['taken', 'focus', 'scroll']);
  for (const key of ['metaKey', 'ctrlKey', 'shiftKey', 'altKey']) assert.deepStrictEqual(pressed({ [key]: true }), [], key);
});

testCase('app navigation uses full documents, never workspace fragments', () => {
  const harness = createHarness();
  renderChrome(harness, 'home');
  for (const slot of ['#app-rail', '#app-dock']) {
    const links = harness.document.querySelector(slot).querySelectorAll('a');
    assert(links.length > 0);
    for (const link of links) {
      const href = link.getAttribute('href');
      if (href.includes('/app/health/#') || href === '/app/settings/#about') continue;
      assert(/^\/app\/[^/]+\/$/.test(href), `${slot}: ${href} must open the full application`);
    }
  }
});

testCase('with a PIN on, lock is an item of the menu like the others', () => {
  const harness = createHarness();
  for (const enabled of [false, true]) {
    harness.window.solDashboardLock = { enabled };
    renderChrome(harness, 'home');
    for (const kind of ['rail', 'dock']) {
      const slot = harness.document.querySelector(`#app-${kind}`);
      const locks = slot.querySelectorAll('[data-sol-lock-now]');
      assert.strictEqual(locks.length, enabled ? 1 : 0, kind);
      if (!enabled) continue;
      assert.ok(locks[0].classList.contains(`app-${kind}-link`), `the ${kind}'s own shape`);
      assert.ok(locks[0].querySelector('.app-chrome-icon').querySelector('svg'), `${kind}: an icon`);
      assert.ok(slot.innerHTML.includes('<span class="app-chrome-label">lock</span>'), `${kind}: a word`);
      assert.strictEqual(locks[0].getAttribute('data-app-name'), null, 'it is no view');
    }
  }
});

testCase('the menus are drawn again only when lock comes or goes, so a press or focus on a link is kept', () => {
  const harness = createHarness();
  harness.window.solShellData = harness.shell;
  harness.window.solDashboardLock = {};
  renderChrome(harness, 'home');
  const first = () => ['#app-rail', '#app-dock'].map((slot) => harness.document.querySelector(slot).querySelector('a'));
  const answer = (enabled) => {
    harness.window.solDashboardLock = { enabled };
    harness.window.dispatchEvent(event('sol-dashboard-policy'));
    return harness.document.querySelectorAll('[data-sol-lock-now]').length;
  };
  const [rail, dock] = first();
  assert.strictEqual(answer(false), 0);
  assert.ok(first()[0] === rail && first()[1] === dock, 'no PIN: the same links');
  assert.strictEqual(answer(true), 2, 'lock is in both');
  const [, locked] = first();
  assert.strictEqual(answer(true), 2);
  assert.ok(first()[1] === locked, 'still on: the same links');
  assert.strictEqual(answer(false), 0, 'and it goes again');
});

// The bar at the bottom as an engine lays it out: `wide` across, a letter 7 px wide at
// the usual size, every text `zoom` times as large.
function layBar(harness, wide, zoom = 1) {
  const { document, window } = harness;
  const bar = document.querySelector('#app-dock');
  const page = { wide, zoom, watched: [], paint: null };
  const text = (label) => 7 * page.zoom * label.textContent.length;
  const short = () => bar.classList.contains('is-short');
  const shown = () => bar.children.filter((link) => !link.hidden);
  const isLock = (link) => link.hasAttribute('data-sol-lock-now');
  const lay = (node, sizes) => Object.entries(sizes).forEach(([name, get]) => Object.defineProperty(node, name, { get, configurable: true }));
  lay(bar, {
    offsetHeight: () => 67,
    clientWidth: () => page.wide,
    scrollWidth: () => Math.max(page.wide, shown().reduce((sum, link) => sum + (isLock(link) ? 52 : text(link.querySelector('.app-chrome-label')) + 28) + 4, 12)),
  });
  // The bar is drawn anew, with new nodes, on every move.
  const nodes = () => bar.children.forEach((link) => {
    const label = link.querySelector('.app-chrome-label');
    lay(link, { offsetHeight: () => (short() ? 48 : Math.max(50, 34 + 16 * page.zoom)) });
    lay(label, { scrollWidth: () => text(label), clientWidth: () => (short() ? text(label) : page.wide / bar.children.length - 8) });
  });
  window.ResizeObserver = class {
    constructor(fn) { page.fit = fn; }
    observe(node) { page.watched.push(node); nodes(); }
    disconnect() { page.watched.length = 0; }
  };
  page.to = (next) => { Object.assign(page, next); page.fit(); };
  page.shows = () => shown().map((link) => link.getAttribute('data-app-name') || 'lock');
  page.bar = bar;
  return page;
}

const BAR = { pinned: ['memories', 'entities', 'map'], mobile: true };

testCase('the least height of the bar is a number of its own, so it can shrink again', () => {
  const css = fs.readFileSync(path.join(crateDir, 'assets/static/app.css'), 'utf8');
  const rule = css.match(/\n  #app-dock \{[^}]*\}/)[0].replace(/\/\*[\s\S]*?\*\//g, '');
  assert.ok(!rule.includes('--app-dock-height'), 'fitDock measures that from the bar itself');
});

testCase('the bar shows whole names: with larger type more and the lock stay, and the others go from the back', () => {
  const harness = createHarness(BAR);
  harness.window.solShellData = harness.shell;
  harness.window.solDashboardLock = { enabled: true };
  const page = layBar(harness, 390);
  const heard = [];
  harness.window.addEventListener('sol-dock-fit', () => heard.push([...harness.chrome.dockAside()]));
  renderChrome(harness, 'home');
  const every = ['home', 'memories', 'entities', 'more', 'lock'];
  assert.deepStrictEqual([page.shows(), page.bar.classList.contains('is-short')], [every, false], 'the usual bar where it fits');
  assert.strictEqual(harness.document.documentElement.style['--app-dock-height'], '67px', 'it says how much room it takes');
  page.to({ zoom: 1.5 });
  assert.deepStrictEqual([page.shows(), page.bar.classList.contains('is-short')], [['home', 'memories', 'more', 'lock'], true]);
  page.to({ zoom: 3, wide: 320 });
  assert.deepStrictEqual([page.shows(), heard.at(-1)], [['more', 'lock'], ['home', 'memories', 'entities']]);
  assert.ok(page.bar.querySelector('[data-app-name="more"]').classList.contains('is-current'), 'more stands for today, which is open');
  page.to({ zoom: 1, wide: 390 });
  assert.ok(!page.bar.querySelector('[data-app-name="more"]').classList.contains('is-current'), 'today speaks for itself again');
  page.bar.querySelector('[data-app-name="entities"]').focus();
  page.to({ zoom: 3, wide: 320 });
  assert.strictEqual(harness.document.activeElement.getAttribute('data-app-name'), 'more', 'the focus goes with what left');
  // Turned, with a pin gone, and back at the usual size.
  page.to({ wide: 700 });
  assert.deepStrictEqual(page.shows(), ['home', 'memories', 'more', 'lock']);
  harness.chrome.updatePinnedViews(harness.shell, ['map']);
  assert.deepStrictEqual(page.shows(), ['home', 'map', 'more', 'lock'], 'a bar drawn anew is measured anew');
  page.to({ zoom: 1 });
  assert.deepStrictEqual([page.shows(), [...harness.chrome.dockAside()]], [['home', 'map', 'more', 'lock'], []]);
  assert.ok(!page.bar.querySelector('[data-app-name="more"]').classList.contains('is-current'), 'today is in the bar again');
  // A pin that is taken away, and then everything fits: More is told, once.
  harness.chrome.updatePinnedViews(harness.shell, ['memories', 'entities']);
  page.to({ zoom: 1.5, wide: 390 });
  assert.deepStrictEqual(heard.at(-1), ['entities'], 'control: one has no room');
  const told = heard.length;
  harness.chrome.updatePinnedViews(harness.shell, ['memories']);
  assert.deepStrictEqual([page.shows(), heard.slice(told)], [['home', 'memories', 'more', 'lock'], [[]]]);
  harness.chrome.updatePinnedViews(harness.shell, ['memories']);
  assert.strictEqual(heard.length, told + 1, 'and not again for the same');
  // More alone too wide: it gives way, the lock doesn't.
  page.to({ zoom: 9, wide: 320 });
  assert.ok(page.bar.classList.contains('is-tight') && page.shows().join() === 'more,lock');
});

testCase('a count moves nothing in the bar, and more says the counts of what is not in it', () => {
  const harness = createHarness(BAR);
  harness.window.solShellData = harness.shell;
  const page = layBar(harness, 390, 1.5);
  renderChrome(harness, 'map');
  const more = () => page.bar.querySelector('[data-app-name="more"]').querySelector('[data-chrome-badge]');
  const before = page.shows();
  assert.deepStrictEqual(before, ['home', 'memories', 'more']);
  harness.chrome.setBadge('home', { count: 120, tone: 'danger' });
  assert.strictEqual(more(), null, 'today shows its own');
  page.to({ zoom: 4, wide: 320 });
  assert.deepStrictEqual(page.shows(), ['more']);
  assert.ok(more().classList.contains('app-chrome-badge--danger'));
  assert.strictEqual(more().querySelector('.visually-hidden').textContent.trim(), 'today (120 needing attention)');
  harness.chrome.setBadge('entities', { count: 3, tone: 'review' });
  assert.strictEqual(more().querySelector('.visually-hidden').textContent.trim(), 'today (120 needing attention), entities (3 to review)');
  harness.chrome.setBadge('home', null);
  assert.ok(more().classList.contains('app-chrome-badge--review'));
  harness.chrome.setBadge('entities', null);
  assert.strictEqual(more(), null);
  assert.deepStrictEqual(page.shows(), ['more']);
});

testCase('the bar changes nothing under a finger', () => {
  const timers = [];
  const harness = createHarness({ ...BAR, setTimeout: (fn) => { timers.push(fn); return timers.length; }, clearTimeout() {} });
  const page = layBar(harness, 390);
  renderChrome(harness, 'home');
  const before = page.shows();
  page.bar.dispatchEvent(event('pointerdown'));
  page.to({ zoom: 3 });
  assert.deepStrictEqual(page.shows(), before);
  timers.length = 0;
  harness.window.dispatchEvent(event('pointerup'));
  assert.deepStrictEqual(page.shows(), before, 'the click comes after it');
  timers.forEach((run) => run());
  assert.deepStrictEqual(page.shows(), ['home', 'more']);
});

testCase('version survives chrome navigation and opens about', () => {
  const harness = createHarness();
  for (const app of ['home', 'network', 'health', 'settings']) {
    renderChrome(harness, app);
    const link = harness.document.querySelector('#app-rail .journal-about-link');
    assert.ok(link, 'rail has a version destination');
    assert.strictEqual(link.getAttribute('href'), '/app/settings/#about');
    assert.strictEqual(harness.document.querySelector('#app-dock .journal-about-link'), null);
  }
});

testCase('standalone status instrument is absent from chrome and live region stays in body', () => {
  const harness = createHarness();
  renderChrome(harness, 'home');
  assert.strictEqual(harness.document.getElementById('status-instrument'), null);
  const live = harness.document.getElementById('status-live-region');
  assert.ok(live);
  renderChrome(harness, 'search');
  assert.strictEqual(harness.document.getElementById('status-live-region'), live);
});

testCase('rail groups views by job and dock renders four slots without status box', () => {
  const defaults = createHarness();
  renderChrome(defaults, 'home');
  const defaultRail = defaults.document.querySelector('#app-rail');
  assert.deepStrictEqual(
    namedApps(defaultRail.querySelector('[data-rail-group="keeps"]')),
    ['home', 'memories', 'activities']
  );
  assert.deepStrictEqual(
    namedApps(defaultRail.querySelector('[data-rail-group="shape"]')),
    ['entities', 'curation', 'more']
  );
  assert.deepStrictEqual(
    namedApps(defaultRail.querySelector('[data-rail-group="runs"]')),
    ['sources', 'import', 'agents', 'network', 'settings']
  );
  assert.deepStrictEqual(
    namedApps(defaults.document.querySelector('#app-dock')),
    ['home', 'memories', 'entities', 'more']
  );

  const pinned = createHarness({ pinned: ['map', 'search', 'thinking'] });
  renderChrome(pinned, 'home');
  const rail = pinned.document.querySelector('#app-rail');
  assert.strictEqual(rail.getAttribute('aria-label'), 'views');
  assert.deepStrictEqual(
    namedApps(rail),
    ['home', 'map', 'search', 'more', 'thinking', 'sources', 'import', 'agents', 'network', 'settings']
  );
  assert.ok(!namedApps(rail).includes('entities'));
  assert.ok(rail.querySelector('[data-rail-group="runs"] .journal-about-link'));
  const desktopDock = pinned.document.querySelector('#app-dock');
  assert.deepStrictEqual(namedApps(desktopDock), ['home', 'map', 'search', 'more']);
  assert.strictEqual(desktopDock.children.length, 4);

  const phone = createHarness({ pinned: ['map', 'search'], mobile: true });
  renderChrome(phone, 'home');
  const dock = phone.document.querySelector('#app-dock');
  assert.strictEqual(dock.getAttribute('aria-label'), 'views');
  assert.strictEqual(dock.children.length, 4);
  assert.deepStrictEqual(namedApps(dock), ['home', 'map', 'search', 'more']);

  const empty = createHarness({ pinned: [] });
  renderChrome(empty, 'home');
  const emptyRail = empty.document.querySelector('#app-rail');
  assert.deepStrictEqual(namedApps(emptyRail), ['home', 'more', 'sources', 'import', 'agents', 'network', 'settings']);
  assert.deepStrictEqual(namedApps(empty.document.querySelector('#app-dock')), ['home', 'more']);

  const emptyPhone = createHarness({ pinned: [], mobile: true });
  renderChrome(emptyPhone, 'home');
  const emptyDock = emptyPhone.document.querySelector('#app-dock');
  assert.strictEqual(emptyDock.children.length, 2);
  assert.deepStrictEqual(namedApps(emptyDock), ['home', 'more']);
});

testCase('more keeps its label and current treatment follows each surface', () => {
  const pinned = ['map', 'search'];
  for (const name of ['home', 'activities', 'more']) {
    const harness = createHarness({ pinned });
    renderChrome(harness, name);
    assert.strictEqual(moreLabel(harness.document.querySelector('#app-rail').innerHTML), 'more');
    assert.strictEqual(moreLabel(harness.document.querySelector('#app-dock').innerHTML), 'more');
  }

  const onMore = createHarness({ pinned });
  renderChrome(onMore, 'more');
  for (const slot of ['#app-rail', '#app-dock']) {
    const link = onMore.document.querySelector(slot + ' [data-app-name="more"]');
    assert.ok(link.classList.contains('is-current'));
    assert.strictEqual(link.getAttribute('aria-current'), 'page');
  }

  const offRail = createHarness({ pinned });
  renderChrome(offRail, 'activities');
  for (const slot of ['#app-rail', '#app-dock']) {
    const link = offRail.document.querySelector(slot + ' [data-app-name="more"]');
    assert.ok(link.classList.contains('is-current'));
    assert.ok(!link.hasAttribute('aria-current'));
  }

  const third = createHarness({ pinned: ['map', 'search', 'entities'] });
  renderChrome(third, 'entities');
  const railMore = third.document.querySelector('#app-rail [data-app-name="more"]');
  const dockMore = third.document.querySelector('#app-dock [data-app-name="more"]');
  assert.ok(third.document.querySelector('#app-rail [data-app-name="entities"]').classList.contains('is-current'));
  assert.ok(!railMore.classList.contains('is-current'));
  assert.ok(!railMore.hasAttribute('aria-current'));
  assert.ok(dockMore.classList.contains('is-current'));
  assert.ok(!dockMore.hasAttribute('aria-current'));
  assert.strictEqual(moreLabel(third.document.querySelector('#app-rail').innerHTML), 'more');
  assert.strictEqual(moreLabel(third.document.querySelector('#app-dock').innerHTML), 'more');
});

function viewBlob(app) {
  return [app.label, app.name, app.description, app.source, ...(app.keywords || [])].join(' ').toLowerCase();
}

async function paintMore(harness, options) {
  const root = harness.document.getElementById('more-root')
    || addStaticElement(harness.document, 'div', { id: 'more-root' });
  harness.window.__moreStateTimeout = options && options.timeout != null ? options.timeout : 30;
  harness.window.appEvents ??= { linkLost: () => false, onLink: () => () => {}, verify: () => Promise.resolve(true) };
  await harness.window.SolViews.mount('more');
  // The cards are drawn after mount returns, so the click can paint first.
  if (harness.window.__morePainted) await harness.window.__morePainted;
  return root;
}

asyncCase('more page groups every served view except more', async () => {
  const harness = createHarness({ pinned: ['search', 'entities', 'thinking'] });
  const root = await paintMore(harness);
  const html = root.innerHTML;
  assert.match(html, /<h1\b[^>]*>more<\/h1>/);
  assert.ok(html.includes('every view your journal has: what each one shows, and where its contents come from.'));
  assert.ok(html.indexOf('what your journal keeps') < html.indexOf('what you shape'));
  assert.ok(html.indexOf('what you shape') < html.indexOf('how it runs'));
  assert.ok(html.includes('your days, as your journal holds them'));
  assert.ok(html.includes('fix and tidy what it keeps'));
  assert.ok(html.includes('set it up and keep it running'));
  assert.ok(html.includes('placeholder="type to filter views"'));
  assert.ok(html.includes('>filter views</label>'));
  const input = root.querySelector('#more-filter');
  assert.notStrictEqual(harness.document.activeElement, input);

  const groupNames = (group) => root.querySelectorAll('[data-focus="' + group + '"] .more-card')
    .map((card) => card.getAttribute('data-app-name'));
  assert.deepStrictEqual(groupNames('keeps'), ['home', 'experiences', 'activities', 'memories', 'archive', 'items', 'map', 'body', 'year', 'search']);
  assert.strictEqual(root.querySelector('[data-pin-view="memories"]').getAttribute('aria-pressed'), 'false');
  assert.deepStrictEqual(groupNames('shape'), ['entities', 'speakers', 'curation']);
  assert.deepStrictEqual(groupNames('runs'), ['thinking', 'health', 'network', 'sources', 'agents', 'backup', 'import', 'export', 'stats', 'settings', 'support', 'notifications']);
  const names = root.querySelectorAll('.more-card').map((card) => card.getAttribute('data-app-name'));
  assert.strictEqual(new Set(names).size, names.length);
  assert.ok(!names.includes('more'));
  const served = harness.shell.apps.map((app) => app.name).filter((name) => name !== 'more').sort();
  assert.deepStrictEqual(names.slice().sort(), served);

  for (const card of root.querySelectorAll('.more-card')) {
    const name = card.getAttribute('data-app-name');
    const app = harness.shell.apps.find((item) => item.name === name);
    const link = card.querySelector('a.more-card-link');
    const button = card.querySelector('button');
    assert.strictEqual(link.getAttribute('href'), '/app/' + name + '/');
    if (app.pinnable) {
      assert.ok(button, name);
      assert.strictEqual(button.parentElement, card);
      assert.strictEqual(link.querySelector('button'), null);
      const pinned = harness.shell.pinned.includes(name);
      assert.strictEqual(button.getAttribute('aria-pressed'), pinned ? 'true' : 'false');
    } else {
      assert.strictEqual(button, null, name);
      assert.strictEqual(card.querySelector('.more-pin-static').getAttribute('title'), 'always in the side rail');
    }
  }
  const curation = root.querySelector('[data-pin-view="curation"]');
  assert.strictEqual(curation.getAttribute('aria-label'), 'pin suggestions to the side rail');
  assert.strictEqual(curation.getAttribute('title'), 'pin suggestions to the side rail');
});

asyncCase('what has no room in the bar comes first in more, whatever is typed in its filter', async () => {
  const harness = createHarness(BAR);
  harness.window.solShellData = harness.shell;
  harness.window.solDashboardLock = { enabled: true };
  const page = layBar(harness, 390);
  renderChrome(harness, 'more');
  const root = await paintMore(harness);
  const box = root.querySelector('#more-first');
  const first = () => box.children.map((link) => link.getAttribute('data-app-name'));
  assert.ok(box.hidden && !root.querySelector('.more-dock-pins').hidden, 'nothing missing');
  const input = root.querySelector('#more-filter');
  // Scrolled past it: the page moves by what comes in above, so the view stays put.
  const scrolled = [];
  harness.window.scrollBy = (_x, y) => scrolled.push(y);
  input.getBoundingClientRect = () => ({ top: -500 + 60 * box.children.length });
  input.value = 'backup';
  input.dispatchEvent(event('input'));
  harness.chrome.setBadge('home', { count: 2, tone: 'danger' });
  page.to({ zoom: 3, wide: 320 });
  assert.deepStrictEqual([first(), box.hidden, input.value], [['home', 'memories', 'entities'], false, 'backup']);
  assert.ok(root.querySelector('.more-dock-pins').hidden, 'the bar no longer shows the two pinned first');
  assert.deepStrictEqual(scrolled, [180]);
  assert.strictEqual(box.children[0].getAttribute('data-arrival-focus'), 'first');
  assert.ok(box.children[0].querySelector('.visually-hidden').textContent.includes('(2 needing attention)'));
  harness.chrome.setBadge('home', { count: 3, tone: 'danger' });
  assert.ok(box.children[0].querySelector('.visually-hidden').textContent.includes('(3 needing attention)'), 'its count follows');
  // The bar's more once again: the filter goes, and the first of them has the focus.
  const at = [];
  harness.window.scrollTo = (_x, y) => at.push(y);
  harness.window.dispatchEvent(new harness.window.CustomEvent('sol-more-again'));
  assert.deepStrictEqual([input.value, at], ['', [0]]);
  assert.ok(harness.document.activeElement === box.children[0]);
  assert.ok(root.querySelectorAll('.more-card:not([hidden])').length > 5, 'every view is there again');
  page.to({ zoom: 1, wide: 390 });
  assert.ok(box.hidden && first().length === 0 && !root.querySelector('.more-dock-pins').hidden);
});

asyncCase('more page filter finds a word typed without its accents, joined letters or curly apostrophe', async () => {
  const harness = createHarness({ pinned: [] });
  const only = (name, label) => { harness.shell.apps.find((app) => app.name === name).label = label; };
  only('home', 'zz aujourd’hui');
  only('body', 'zz cœur Þórð');
  only('map', 'zz où');
  only('speakers', 'zz की');
  only('entities', 'zz が');
  const root = await paintMore(harness);
  const input = root.querySelector('#more-filter');
  const found = (typed) => {
    input.value = typed;
    input.dispatchEvent(event('input'));
    return root.querySelectorAll('.more-card:not([hidden])').map((card) => card.getAttribute('data-app-name'));
  };
  for (const [name, spellings] of [
    ['home', ["zz aujourd'hui", 'ZZ AUJOURD’HUI']],
    ['body', ['zz coeur', 'zz cœur', 'ZZ CŒUR', 'zz coeur thord']],
    ['map', ['zz ou', 'zz où', 'zz ou\u0300']],
    ['speakers', ['zz की']],
  ]) {
    for (const typed of spellings) assert.deepStrictEqual(found(typed), [name], typed);
  }
  // A vowel sign or a voicing mark is part of the word, not an accent on it.
  assert.deepStrictEqual(found('zz का'), []);
  assert.deepStrictEqual(found('zz か'), []);
});

asyncCase('More filters the keywords resolved at boot, never their message ID', async () => {
  const id = 'journal.window.view.body.keywords';
  const fallback = 'journal.window.view.map.keywords';
  const shell = shellFixture();
  // The bundled table carries an ID followed by English terms.
  const body = shell.apps.find((app) => app.name === 'body');
  body.keywords = [id, 'sample-english', 'shared-term'];
  shell.apps.find((app) => app.name === 'map').keywords = [fallback, 'sample-map'];
  const harness = createHarness({ shell, boot: true, locale: 'fr', fetchResponses: bootFetches() });
  const copy = harness.window.JournalI18n;
  harness.window.JournalI18n = {
    ...copy,
    render(key, args) {
      if (key === id) return ' sample-local ، shared-term、 ，sample-local, autre ';
      if (key === fallback) return 'sample-map';
      return copy.render(key, args);
    },
  };
  await harness.boot();
  const ready = harness.readyCalls.at(-1);
  harness.window.whenShellReady = (callback) => callback(ready);
  const root = await paintMore(harness);
  const input = root.querySelector('#more-filter');
  function found(query) {
    input.value = query;
    input.dispatchEvent(event('input'));
    return root.querySelectorAll('.more-card:not([hidden])').map((card) => card.getAttribute('data-app-name'));
  }
  assert.deepStrictEqual(found('sample-local'), ['body']);
  assert.deepStrictEqual(found('sample-english'), ['body']);
  assert.deepStrictEqual(found(id), []);
  assert.deepStrictEqual(Array.from(ready.apps.find((app) => app.name === 'body').keywords),
    ['sample-local', 'shared-term', 'autre', 'sample-english']);
  assert.deepStrictEqual(Array.from(ready.apps.find((app) => app.name === 'map').keywords), ['sample-map']);
  assert.strictEqual(body.keywords[0], id);
});

asyncCase('more page filter uses a generated keyword and escape clears it', async () => {
  const harness = createHarness({ pinned: [] });
  const root = await paintMore(harness);
  const map = harness.shell.apps.find((app) => app.name === 'map');
  const keyword = map.keywords.find((word) => {
    const query = word.toLowerCase();
    const hits = harness.shell.apps.filter((app) => app.name !== 'more' && viewBlob(app).includes(query));
    return hits.length === 1 && hits[0].name === 'map';
  });
  assert.ok(keyword, 'a generated map keyword matches only map');
  const input = root.querySelector('#more-filter');
  input.focus();
  input.value = keyword.toUpperCase();
  input.dispatchEvent(event('input'));
  assert.deepStrictEqual(
    root.querySelectorAll('.more-card:not([hidden])').map((card) => card.getAttribute('data-app-name')),
    ['map']
  );
  const visibleGroups = root.querySelectorAll('.more-group:not([hidden])');
  assert.strictEqual(visibleGroups.length, 1);
  assert.strictEqual(visibleGroups[0].getAttribute('data-focus'), 'keeps');

  input.value = 'zzzz-no-view';
  input.dispatchEvent(event('input'));
  assert.strictEqual(root.querySelectorAll('.more-card:not([hidden])').length, 0);
  assert.strictEqual(root.querySelectorAll('.more-group:not([hidden])').length, 0);
  assert.strictEqual(root.querySelector('.more-empty').hidden, false);
  assert.ok(root.innerHTML.includes('no views match that.'));

  harness.document.dispatchEvent(event('keydown', { key: 'Escape' }));
  assert.strictEqual(input.value, '');
  assert.strictEqual(root.querySelector('.more-empty').hidden, true);
  assert.strictEqual(root.querySelectorAll('.more-card[hidden]').length, 0);
});

asyncCase('more page opens with the filter it was left with, and keeps nothing else', async () => {
  const harness = createHarness({ pinned: [] });
  let root = await paintMore(harness);
  const kept = () => harness.window.SolViews.current().ctx.kept.save();
  assert.strictEqual(JSON.stringify(kept()), JSON.stringify({ state: { filter: '' } }));
  let input = root.querySelector('#more-filter');
  input.value = 'map';
  input.dispatchEvent(event('input'));
  const shown = () => root.querySelectorAll('.more-card:not([hidden])').map((card) => card.getAttribute('data-app-name'));
  const found = shown();
  assert.ok(found.length && found.length < harness.shell.apps.length - 1);
  const { state } = kept();
  harness.window.SolViews.dispose();
  harness.window.solPlaces.arriving = (view) => (view === 'more' ? state : null);
  root = await paintMore(harness);
  input = root.querySelector('#more-filter');
  assert.strictEqual(input.value, 'map');
  assert.deepStrictEqual(shown(), found);
});

asyncCase('more page names the views with unfinished work, and a filter leaves them out', async () => {
  const harness = createHarness({ pinned: [] });
  let root = await paintMore(harness);
  assert.strictEqual(root.querySelector('.more-unfinished'), null);
  harness.window.SolViews.dispose();
  harness.window.solPlaces.unfinished = () => [{ view: 'curation', position: { at: 4, of: 7 } }, { view: 'import', position: null }, { view: 'gone', position: null }];
  root = await paintMore(harness);
  const links = root.querySelectorAll('.more-resume');
  assert.deepStrictEqual(links.map((link) => link.getAttribute('data-menu-view')), ['curation', 'import']);
  const at = harness.window.JournalI18n.render('journal.window.more.unfinished.position', [['at', '4'], ['of', '7']]);
  assert.ok(at.includes('4') && at.includes('7'));
  assert.ok(links[0].querySelector('.more-state') && root.innerHTML.includes(`<span class="more-state">${at}</span>`));
  assert.strictEqual(links[1].querySelector('.more-state'), null);
  // Today in the menu opens today, so the review kept on another of its pages has a link of its own.
  harness.window.SolViews.dispose();
  harness.window.solPlaces.unfinished = () => [{ view: 'home', position: null, href: '/app/home/originals/' }, { view: 'import', position: null }];
  root = await paintMore(harness);
  const [review, other] = root.querySelectorAll('.more-resume');
  assert.deepStrictEqual([review.getAttribute('data-menu-view'), review.getAttribute('href')], [null, '/app/home/originals/']);
  assert.ok(root.innerHTML.includes(`<span class="more-card-label">${harness.window.JournalI18n.render('journal.window.home.originals.page.title')}</span>`));
  assert.deepStrictEqual([other.getAttribute('data-menu-view'), other.getAttribute('href')], ['import', '/app/import/']);
  const input = root.querySelector('#more-filter');
  input.value = 'map';
  input.dispatchEvent(event('input'));
  assert.strictEqual(root.querySelector('.more-unfinished').hidden, true);
  input.value = '';
  input.dispatchEvent(event('input'));
  assert.strictEqual(root.querySelector('.more-unfinished').hidden, false);
});

asyncCase('successful pin toggle updates rail and dock from the returned list', async () => {
  const harness = createHarness({ pinned: ['search'] });
  renderChrome(harness, 'home');
  let release;
  const pending = new Promise((resolve) => { release = resolve; });
  const calls = [];
  harness.window.apiJson = (url, options) => {
    if (url === '/api/shell/pins') {
      calls.push(options);
      return pending;
    }
    return Promise.reject(new Error('state ' + url));
  };
  const root = await paintMore(harness);
  const button = root.querySelector('[data-pin-view="map"]');
  button.focus();
  button.dispatchEvent(event('click', { bubbles: true }));
  assert.strictEqual(button.getAttribute('aria-disabled'), 'true');
  assert.strictEqual(button.disabled, false, 'the pin keeps the keyboard focus while it saves');
  assert.strictEqual(calls.length, 1);
  button.dispatchEvent(event('click', { bubbles: true }));
  assert.strictEqual(calls.length, 1, 'a second click during the request issues no second request');
  release({ pinned: ['entities'] });
  await pending;
  await settle();
  await settle();
  assert.deepStrictEqual(namedApps(harness.document.querySelector('#app-rail')), ['home', 'entities', 'more', 'sources', 'import', 'agents', 'network', 'settings']);
  assert.deepStrictEqual(namedApps(harness.document.querySelector('#app-dock')), ['home', 'entities', 'more']);
  assert.ok(!namedApps(harness.document.querySelector('#app-rail')).includes('map'));
  assert.ok(!namedApps(harness.document.querySelector('#app-rail')).includes('search'));
  assert.strictEqual(root.querySelector('[data-pin-view="map"]').getAttribute('aria-pressed'), 'false');
  assert.strictEqual(root.querySelector('[data-pin-view="entities"]').getAttribute('aria-pressed'), 'true');
  assert.ok(!root.querySelector('.more-pin-error'));
  assert.strictEqual(button.hasAttribute('aria-disabled'), false);
  assert.strictEqual(harness.document.activeElement, button);
});

asyncCase('a refused pin keeps the list and says so on the card that was pressed', async () => {
  const harness = createHarness({ pinned: ['search'] });
  renderChrome(harness, 'home');
  let shellReads = 0;
  let saves = 0;
  let retry;
  harness.window.apiJson = (url) => {
    if (url === '/api/shell') {
      shellReads += 1;
      return Promise.reject(new Error('read failed'));
    }
    if (url === '/api/shell/pins') {
      saves += 1;
      if (saves === 2) return new Promise((resolve) => { retry = resolve; });
    }
    return Promise.reject(Object.assign(new Error('save failed'), { reasonCode: 'invalid_config_value' }));
  };
  const root = await paintMore(harness);
  root.querySelector('[data-pin-view="map"]').dispatchEvent(event('click', { bubbles: true }));
  await settle();
  await settle();
  assert.strictEqual(shellReads, 0, 'the refusal says it all');
  assert.deepStrictEqual(namedApps(harness.document.querySelector('#app-rail')), ['home', 'search', 'more', 'sources', 'import', 'agents', 'network', 'settings']);
  assert.strictEqual(root.querySelectorAll('.more-pin-error').length, 1);
  const line = root.querySelector('.more-card[data-app-name="map"] .more-pin-error');
  assert.strictEqual(line.textContent, harness.window.JournalI18n.render('journal.window.more.visible.text.couldn.t.save.that.try.again'));
  assert.strictEqual(line.getAttribute('role'), 'alert');
  assert.strictEqual(root.querySelector('[data-pin-view="map"]').getAttribute('aria-pressed'), 'false');

  // Pressing it again takes the line away until that try has its own answer.
  root.querySelector('[data-pin-view="map"]').dispatchEvent(event('click', { bubbles: true }));
  assert.ok(!root.querySelector('.more-pin-error'));
  retry({ pinned: ['search', 'map'] });
  await settle();
  await settle();
  assert.ok(!root.querySelector('.more-pin-error'));
  assert.strictEqual(root.querySelector('[data-pin-view="map"]').getAttribute('aria-pressed'), 'true');
});

asyncCase('state lines skip a rejection, a hang, and an unexpected shape', async () => {
  const harness = createHarness({ pinned: [] });
  harness.window.apiJson = (url, options) => {
    if (url === '/app/activities/api/index') return Promise.reject(new Error('no'));
    if (url === '/app/transcripts/api/index') {
      return new Promise((_resolve, reject) => {
        options.signal.addEventListener('abort', () => reject(new Error('aborted')));
      });
    }
    if (url === '/app/map/api/index') return Promise.resolve({ unexpected: true });
    if (url === '/app/body/api/index') return Promise.resolve({ coverage: null });
    if (url === '/app/speakers/api/index') return Promise.resolve({ coverage: { start: '20260303', end: '20261025' } });
    if (url === '/app/entities/api/journal/summary') return Promise.resolve({ folder_counts: { all: 4 } });
    if (url === '/app/import/api/list') return Promise.resolve({ total: 1 });
    if (url === '/app/network/api/clients') return Promise.resolve({ clients: [] });
    if (url === '/app/thinking/api/state') return Promise.resolve({ providers: { active_lane: { lane: 'none' }, saved_lane: { lane: 'local' } } });
    return Promise.reject(new Error(url));
  };
  const root = await paintMore(harness, { timeout: 40 });
  const stateOf = (name) => root.querySelector('.more-card[data-app-name="' + name + '"] .more-state');
  for (const name of ['activities', 'memories', 'map']) {
    assert.strictEqual(stateOf(name).hidden, true, name);
    assert.strictEqual(stateOf(name).textContent, '', name);
  }
  assert.strictEqual(stateOf('body').textContent, 'nothing yet');
  assert.ok(!stateOf('body').classList.contains('more-state-action'));
  const since = harness.window.JournalFormat.sinceDay('20260303');
  assert.ok(since);
  assert.strictEqual(stateOf('speakers').textContent, 'since ' + since);
  assert.strictEqual(stateOf('entities').textContent, '4 kept');
  assert.strictEqual(stateOf('import').textContent, '1 import');
  assert.strictEqual(stateOf('network').textContent, 'no devices yet');
  assert.ok(stateOf('network').classList.contains('more-state-action'));
  assert.strictEqual(stateOf('thinking').textContent, 'not set up yet');
  assert.ok(stateOf('thinking').classList.contains('more-state-action'));
  assert.ok(!root.querySelector('.more-pin-error'));
  assert.ok(!root.innerHTML.includes("couldn't"));
});

asyncCase('a card keeps the room for its line before and after the read, and one that seldom has a line keeps none', async () => {
  const harness = createHarness({ pinned: [] });
  const during = [];
  const room = (root, name) => {
    const slot = root.querySelector('.more-card[data-app-name="' + name + '"] .more-state');
    return slot.hidden && slot.parentElement.classList.contains('more-line');
  };
  const keeps = ['experiences', 'activities', 'memories', 'entities', 'curation', 'agents'];
  const none = ['network', 'thinking', 'backup', 'settings'];
  harness.window.apiJson = (url) => {
    const root = harness.document.getElementById('more-root');
    if (!during.length) during.push(...keeps.concat(none).map((name) => room(root, name)));
    return Promise.reject(new Error(url));
  };
  const root = await paintMore(harness, { timeout: 40 });
  const expected = keeps.map(() => true).concat(none.map(() => false));
  assert.deepStrictEqual(during, expected);
  assert.deepStrictEqual(keeps.concat(none).map((name) => room(root, name)), expected);
});

asyncCase('the archive card says how it stands, and without a card nothing asks', async () => {
  const lineFor = async (answer) => {
    const harness = createHarness({ pinned: [] });
    harness.window.apiJson = (url) => (url === '/app/archive/api/now' ? Promise.resolve(answer) : Promise.reject(new Error(url)));
    const root = await paintMore(harness, { timeout: 40 });
    const slot = root.querySelector('.more-card[data-app-name="archive"] .more-state');
    return [slot.hidden ? '' : slot.textContent, slot.classList.contains('more-state-action')];
  };
  assert.deepStrictEqual(await lineFor({ archive: 'can_turn_on' }), ['off', false]);
  assert.deepStrictEqual(await lineFor({ archive: 'on' }), ['nothing yet', false]);
  assert.deepStrictEqual(await lineFor({ archive: 'on', bundles: 1 }), ['no stars yet', false]);
  assert.deepStrictEqual(await lineFor({ archive: 'on', bundles: 1, stars: 0 }), ['no stars', true]);
  assert.deepStrictEqual(await lineFor({ archive: 'on', bundles: 3, stars: 2 }), ['2 of 5 stars', false]);
  assert.deepStrictEqual(await lineFor({ unexpected: true }), ['', false]);

  const shell = shellFixture({ pinned: [] });
  shell.apps = shell.apps.filter((app) => app.name !== 'archive');
  const hidden = createHarness({ shell });
  const asked = [];
  hidden.window.apiJson = (url) => { asked.push(url); return Promise.reject(new Error(url)); };
  const root = await paintMore(hidden, { timeout: 40 });
  assert.ok(asked.length > 3);
  assert.deepStrictEqual(asked.filter((url) => url.includes('archive')), []);
  assert.ok(!root.innerHTML.includes('archive'));
});

asyncCase('state lines show positive and zero states for curation, agents, and backup', async () => {
  const harness = createHarness({ pinned: [] });
  harness.window.apiJson = (url) => {
    if (url === '/app/curation/api/summary') return Promise.resolve({ to_review: 3 });
    if (url === '/app/agents/api/state') return Promise.resolve({ connections: [{ id: '1' }, { id: '2' }] });
    if (url === '/app/backup/status') return Promise.resolve({ success: true, enabled: false, mode: 'byo', operation: null });
    return Promise.reject(new Error(url));
  };
  const root = await paintMore(harness, { timeout: 40 });
  const stateOf = (name) => root.querySelector('.more-card[data-app-name="' + name + '"] .more-state');

  assert.strictEqual(stateOf('curation').textContent, '3 to review');
  assert.ok(stateOf('curation').classList.contains('more-state-action'));
  assert.strictEqual(stateOf('curation').hidden, false);

  assert.strictEqual(stateOf('agents').textContent, '2 connected');
  assert.ok(!stateOf('agents').classList.contains('more-state-action'));
  assert.strictEqual(stateOf('agents').hidden, false);

  assert.strictEqual(stateOf('backup').textContent, 'not set up yet');
  assert.ok(stateOf('backup').classList.contains('more-state-action'));
  assert.strictEqual(stateOf('backup').hidden, false);

  assert.ok(!root.querySelector('.more-pin-error'));
  assert.ok(!root.innerHTML.includes("couldn't"));
});

asyncCase('state lines show zero or none states for curation and agents', async () => {
  const harness = createHarness({ pinned: [] });
  harness.window.apiJson = (url) => {
    if (url === '/app/curation/api/summary') return Promise.resolve({ to_review: 0 });
    if (url === '/app/agents/api/state') return Promise.resolve({ connections: [] });
    return Promise.reject(new Error(url));
  };
  const root = await paintMore(harness, { timeout: 40 });
  const stateOf = (name) => root.querySelector('.more-card[data-app-name="' + name + '"] .more-state');

  assert.strictEqual(stateOf('curation').textContent, 'nothing to review');
  assert.ok(!stateOf('curation').classList.contains('more-state-action'));
  assert.strictEqual(stateOf('curation').hidden, false);

  assert.strictEqual(stateOf('agents').textContent, 'none yet');
  assert.ok(!stateOf('agents').classList.contains('more-state-action'));
  assert.strictEqual(stateOf('agents').hidden, false);

  assert.ok(!root.querySelector('.more-pin-error'));
  assert.ok(!root.innerHTML.includes("couldn't"));
});

asyncCase('backup suppresses state line when enabled, failed, or beyond intro', async () => {
  const backupScenarios = [
    { success: true, enabled: true },
    { success: false, enabled: false, mode: 'byo' },
    { success: true, enabled: false, recovery_key_confirmed: true },
    { success: true, enabled: false, mode: 'operated' },
    { success: true, enabled: false, mode: 'byo', operation: { kind: 'restore_hosted', phase: 'restoring' } },
  ];
  for (const backupBody of backupScenarios) {
    const harness = createHarness({ pinned: [] });
    harness.window.apiJson = (url) => {
      if (url === '/app/backup/status') return Promise.resolve(backupBody);
      return Promise.reject(new Error(url));
    };
    const root = await paintMore(harness, { timeout: 40 });
    const state = root.querySelector('.more-card[data-app-name="backup"] .more-state');
    assert.strictEqual(state.hidden, true, JSON.stringify(backupBody));
    assert.strictEqual(state.textContent, '', JSON.stringify(backupBody));
    assert.ok(!root.querySelector('.more-pin-error'));
    assert.ok(!root.innerHTML.includes("couldn't"));
  }
});

asyncCase('curation, agents, and backup state lines skip rejection, hang, and wrong shapes', async () => {
  // 1. Rejected
  {
    const harness = createHarness({ pinned: [] });
    harness.window.apiJson = (url) => {
      if (url === '/app/curation/api/summary') return Promise.reject(new Error('fail'));
      if (url === '/app/agents/api/state') return Promise.reject(new Error('fail'));
      if (url === '/app/backup/status') return Promise.reject(new Error('fail'));
      return Promise.reject(new Error(url));
    };
    const root = await paintMore(harness, { timeout: 40 });
    const stateOf = (name) => root.querySelector('.more-card[data-app-name="' + name + '"] .more-state');
    for (const name of ['curation', 'agents', 'backup']) {
      assert.strictEqual(stateOf(name).hidden, true, name + ' rejected');
      assert.strictEqual(stateOf(name).textContent, '', name + ' rejected');
    }
    assert.ok(!root.querySelector('.more-pin-error'));
    assert.ok(!root.innerHTML.includes("couldn't"));
  }

  // 2. Aborted / timeout hang
  {
    const harness = createHarness({ pinned: [] });
    harness.window.apiJson = (url, options) => {
      if (['/app/curation/api/summary', '/app/agents/api/state', '/app/backup/status'].includes(url)) {
        return new Promise((_resolve, reject) => {
          options.signal.addEventListener('abort', () => reject(new Error('aborted')));
        });
      }
      return Promise.reject(new Error(url));
    };
    const root = await paintMore(harness, { timeout: 40 });
    const stateOf = (name) => root.querySelector('.more-card[data-app-name="' + name + '"] .more-state');
    for (const name of ['curation', 'agents', 'backup']) {
      assert.strictEqual(stateOf(name).hidden, true, name + ' aborted');
      assert.strictEqual(stateOf(name).textContent, '', name + ' aborted');
    }
    assert.ok(!root.querySelector('.more-pin-error'));
    assert.ok(!root.innerHTML.includes("couldn't"));
  }

  // 3. Wrong shape: to_review string, connections not array, success not true
  {
    const harness = createHarness({ pinned: [] });
    harness.window.apiJson = (url) => {
      if (url === '/app/curation/api/summary') return Promise.resolve({ to_review: '3' });
      if (url === '/app/agents/api/state') return Promise.resolve({ connections: 'none' });
      if (url === '/app/backup/status') return Promise.resolve({ success: 'yes' });
      return Promise.reject(new Error(url));
    };
    const root = await paintMore(harness, { timeout: 40 });
    const stateOf = (name) => root.querySelector('.more-card[data-app-name="' + name + '"] .more-state');
    for (const name of ['curation', 'agents', 'backup']) {
      assert.strictEqual(stateOf(name).hidden, true, name + ' wrong shape');
      assert.strictEqual(stateOf(name).textContent, '', name + ' wrong shape');
    }
    assert.ok(!root.querySelector('.more-pin-error'));
    assert.ok(!root.innerHTML.includes("couldn't"));
  }
});

asyncCase('more dispose removes the document keydown, and a thrown mount takes it back', async () => {
  const harness = createHarness({ pinned: [] });
  const root = await paintMore(harness);
  const input = root.querySelector('#more-filter');
  input.focus();
  input.value = 'map';
  input.dispatchEvent(event('input'));
  assert.strictEqual(root.querySelectorAll('.more-card[hidden]').length > 0, true);
  harness.window.SolViews.dispose();
  harness.document.dispatchEvent(event('keydown', { key: 'Escape' }));
  assert.strictEqual(input.value, 'map', 'escape does nothing once more is gone');
  assert.strictEqual(harness.window.BackupStatus && typeof harness.window.BackupStatus.initialPanel, 'function');

  const added = [];
  const removed = [];
  const doc = harness.document;
  const add = doc.addEventListener.bind(doc);
  const remove = doc.removeEventListener.bind(doc);
  doc.addEventListener = (type, listener) => { added.push(type); add(type, listener); };
  doc.removeEventListener = (type, listener) => { removed.push(type); remove(type, listener); };
  root.remove();
  await assert.rejects(() => harness.window.SolViews.mount('more'));
  assert.ok(added.includes('keydown'));
  assert.ok(removed.includes('keydown'));
});

asyncCase('backup card state is right on the first mount and the next', async () => {
  const harness = createHarness({ pinned: [] });
  harness.window.apiJson = (url) => {
    if (url === '/app/backup/status') return Promise.resolve({ success: true, enabled: false, mode: 'byo', operation: null });
    return Promise.reject(new Error(url));
  };
  const root = await paintMore(harness, { timeout: 40 });
  const line = () => root.querySelector('.more-card[data-app-name="backup"] .more-state');
  assert.strictEqual(line().textContent, 'not set up yet');
  assert.strictEqual(line().hidden, false);
  const helper = harness.window.BackupStatus;
  harness.window.SolViews.dispose();
  assert.strictEqual(harness.window.BackupStatus, helper, 'the backup helper stays for the page');
  await paintMore(harness, { timeout: 40 });
  assert.strictEqual(line().textContent, 'not set up yet');
  assert.strictEqual(line().hidden, false);
  assert.strictEqual(harness.window.BackupStatus, helper);
});

// A journal that keeps its pins. `answer` is what becomes of the next reply.
function pinJournal(harness, answer) {
  const journal = { pinned: ['search'], puts: 0, answer, reads: 0 };
  harness.window.apiJson = async (url, options) => {
    if (url === '/api/shell') {
      journal.reads += 1;
      return { pinned: journal.pinned.slice() };
    }
    if (url !== '/api/shell/pins') throw new Error('state ' + url);
    journal.puts += 1;
    const { view, pinned } = JSON.parse(options.body);
    if (journal.answer !== 'never') {
      journal.pinned = journal.pinned.filter((name) => name !== view).concat(pinned ? [view] : []);
    }
    if (journal.answer !== 'ok') throw new Error('no reply');
    return { pinned: journal.pinned.slice() };
  };
  return journal;
}

asyncCase('a pin whose reply was lost is shown as saved when the journal has it', async () => {
  const harness = createHarness({ pinned: ['search'] });
  renderChrome(harness, 'home');
  const journal = pinJournal(harness, 'lost');
  const root = await paintMore(harness);
  const button = root.querySelector('[data-pin-view="map"]');
  button.dispatchEvent(event('click', { bubbles: true }));
  await settle();
  await settle();
  assert.strictEqual(journal.puts, 1);
  assert.strictEqual(button.getAttribute('aria-pressed'), 'true');
  assert.ok(!root.querySelector('.more-pin-error'));
  assert.ok(namedApps(harness.document.querySelector('#app-rail')).includes('map'));
  assert.strictEqual(button.hasAttribute('aria-disabled'), false);
});

asyncCase('a pin whose reply was lost and isn\'t there says it can\'t tell, and the next press sends it', async () => {
  const harness = createHarness({ pinned: ['search'] });
  renderChrome(harness, 'home');
  const journal = pinJournal(harness, 'never');
  const root = await paintMore(harness);
  const button = root.querySelector('[data-pin-view="map"]');
  button.dispatchEvent(event('click', { bubbles: true }));
  await settle();
  await settle();
  assert.strictEqual(journal.puts, 1);
  assert.strictEqual(button.getAttribute('aria-pressed'), 'false');
  assert.strictEqual(
    root.querySelector('.more-card[data-app-name="map"] .more-pin-error').textContent,
    harness.window.SolWrites.unsettledText('unconfirmed'),
  );
  assert.strictEqual(button.hasAttribute('aria-disabled'), false);
  journal.answer = 'ok';
  button.dispatchEvent(event('click', { bubbles: true }));
  await settle();
  await settle();
  assert.strictEqual(journal.puts, 2);
  assert.strictEqual(button.getAttribute('aria-pressed'), 'true');
  assert.ok(!root.querySelector('.more-pin-error'));
});

for (const lands of ['before the lock', 'only after the unlock']) {
  asyncCase(`a lock while a pin is out, made ${lands}: nothing is told behind it, then the pins the journal holds are read and shown`, async () => {
    const harness = createHarness({ pinned: ['search'] });
    renderChrome(harness, 'home');
    const returns = new Set();
    harness.window.solContinuity.onReturn = (fn) => { returns.add(fn); return () => returns.delete(fn); };
    const back = async () => {
      harness.window.SolWrites.lock();
      await settle();
      harness.window.dispatchEvent({ type: 'sol-dashboard-unlocked' });
      await settle(); // The journal is asked before anything returns.
      returns.forEach((fn) => fn());
      await settle();
      await settle();
    };
    const journal = pinJournal(harness, 'ok');
    const { apiJson } = harness.window;
    let land;
    harness.window.apiJson = (url, options) => (url === '/api/shell/pins'
      ? new Promise((resolve) => { land = () => resolve(apiJson(url, options)); })
      : apiJson(url, options));
    const root = await paintMore(harness);
    const button = root.querySelector('[data-pin-view="map"]');
    const error = () => root.querySelector('.more-pin-error')?.textContent;
    button.dispatchEvent(event('click', { bubbles: true }));
    await settle();
    if (lands === 'before the lock') journal.pinned = ['search', 'map'];
    const { reads } = journal;
    harness.window.SolWrites.lock();
    await settle();
    assert.strictEqual(error(), undefined);
    assert.strictEqual(journal.reads, reads);
    await back();
    assert.strictEqual(journal.reads, reads + 1);
    assert.strictEqual(button.hasAttribute('aria-disabled'), false);
    if (lands === 'only after the unlock') {
      assert.strictEqual(error(), harness.window.SolWrites.unsettledText('unconfirmed'));
      land(); // It names the pins itself, so nothing is left to ask.
      await settle();
    }
    assert.strictEqual(error(), undefined);
    assert.strictEqual(button.getAttribute('aria-pressed'), 'true');
    // Settled: another return has nothing to ask, and the next press works.
    const settledReads = journal.reads;
    await back();
    assert.strictEqual(journal.reads, settledReads);
    land(); // The first answer, if it hasn't come yet.
    await settle();
    harness.window.apiJson = apiJson;
    button.dispatchEvent(event('click', { bubbles: true }));
    await settle();
    await settle();
    assert.strictEqual(button.getAttribute('aria-pressed'), 'false');
    assert.ok(!journal.pinned.includes('map'));
  });
}

// Two pins out at once. `order` says which of the held answers comes when.
const pressPin = (root, name) => root.querySelector(`[data-pin-view="${name}"]`).dispatchEvent(event('click', { bubbles: true }));
const drawnPins = (harness, root) => ['map', 'body'].filter((name) => {
  const pressed = root.querySelector(`[data-pin-view="${name}"]`).getAttribute('aria-pressed') === 'true';
  assert.strictEqual(namedApps(harness.document.querySelector('#app-rail')).includes(name), pressed, `${name} in the rail`);
  return pressed;
});

asyncCase('two pins answered in the other order: both stay shown', async () => {
  const harness = createHarness({ pinned: ['search'] });
  renderChrome(harness, 'home');
  const journal = pinJournal(harness, 'ok');
  const { apiJson } = harness.window;
  const give = [];
  harness.window.apiJson = async (url, options) => {
    const answer = await apiJson(url, options);
    if (url === '/api/shell/pins') await new Promise((resolve) => { give.push(resolve); });
    return answer;
  };
  const root = await paintMore(harness);
  for (const name of ['map', 'body']) {
    pressPin(root, name);
    await settle();
  }
  give[1]();
  await settle();
  give[0]();
  await settle();
  await settle();
  assert.deepStrictEqual(journal.pinned, ['search', 'map', 'body']);
  assert.deepStrictEqual(drawnPins(harness, root), ['map', 'body']);
  assert.ok(!root.querySelector('.more-pin-error'));
});

asyncCase('the look for one pin is answered after another was saved: both stay shown', async () => {
  const harness = createHarness({ pinned: ['search'] });
  renderChrome(harness, 'home');
  const journal = pinJournal(harness, 'lost');
  const { apiJson } = harness.window;
  let give;
  harness.window.apiJson = async (url, options) => {
    const answer = await apiJson(url, options);
    if (url === '/api/shell' && !give) await new Promise((resolve) => { give = resolve; });
    return answer;
  };
  const root = await paintMore(harness);
  pressPin(root, 'map');
  await settle();
  journal.answer = 'ok';
  pressPin(root, 'body');
  await settle();
  give();
  await settle();
  await settle();
  assert.deepStrictEqual(drawnPins(harness, root), ['map', 'body']);
  assert.ok(!root.querySelector('.more-pin-error'));
});

asyncCase('one of two pins is settled before the owner leaves: the page they return to shows the other', async () => {
  const harness = createHarness({ pinned: ['search'] });
  renderChrome(harness, 'more');
  const journal = pinJournal(harness, 'ok');
  const { apiJson } = harness.window;
  const give = {};
  harness.window.apiJson = async (url, options) => {
    if (url === '/api/shell/pins') await new Promise((resolve) => { give[JSON.parse(options.body).view] = resolve; });
    return apiJson(url, options);
  };
  const root = await paintMore(harness);
  pressPin(root, 'map');
  await settle();
  pressPin(root, 'body');
  await settle();
  give.map();
  await settle();
  await settle();
  harness.window.SolViews.dispose();
  const painted = paintMore(harness, { timeout: 30 });
  await settle();
  give.body();
  await painted;
  assert.deepStrictEqual(drawnPins(harness, root), ['map', 'body']);
  assert.strictEqual(journal.reads, 0, 'a pin that was answered is looked up');
});

asyncCase('a pin nobody could confirm, and the page they return to can\'t look it up: it is drawn all the same', async () => {
  const harness = createHarness({ pinned: ['search'] });
  renderChrome(harness, 'more');
  pinJournal(harness, 'never');
  const { apiJson } = harness.window;
  let silent = false;
  harness.window.apiJson = (url, options) => (url === '/api/shell' && silent ? new Promise(() => {}) : apiJson(url, options));
  const root = await paintMore(harness);
  silent = true;
  pressPin(root, 'map');
  await settle();
  harness.window.SolViews.dispose();
  root.innerHTML = '';
  let timer;
  await Promise.race([paintMore(harness, { timeout: 30 }), new Promise((resolve) => { timer = setTimeout(resolve, 4000); })]);
  clearTimeout(timer);
  assert.ok(root.querySelector('[data-pin-view="map"]'), 'the page still waits');
});

asyncCase('a pin nothing has answered yet doesn\'t hold the page back, and is shown once it is', async () => {
  const harness = createHarness({ pinned: ['search'] });
  renderChrome(harness, 'more');
  pinJournal(harness, 'ok');
  const { apiJson } = harness.window;
  let give;
  harness.window.apiJson = async (url, options) => {
    if (url === '/api/shell/pins') await new Promise((resolve) => { give = resolve; });
    return apiJson(url, options);
  };
  const root = await paintMore(harness);
  pressPin(root, 'map');
  await settle();
  harness.window.SolViews.dispose();
  root.innerHTML = '';
  await paintMore(harness, { timeout: 30 });
  assert.ok(root.querySelectorAll('.more-card').length > 1);
  assert.deepStrictEqual(drawnPins(harness, root), []);
  give();
  await settle();
  await settle();
  assert.deepStrictEqual(drawnPins(harness, root), ['map']);
});

asyncCase('the queue is fresh on entry and a newer read wins on return', async () => {
  const h = createHarness({ pinned: [] });
  let back, release, started;
  const second = new Promise((resolve) => { started = resolve; });
  let reads = 0;
  h.window.solContinuity.onReturn = (fn) => { back = fn; return () => {}; };
  h.window.readOutcome = () => 'transient';
  h.window.apiJson = async (url) => {
    if (url !== '/app/curation/api/summary') return {};
    reads += 1;
    if (reads === 2) return new Promise((resolve) => { release = resolve; started(); });
    if (reads === 4) throw new Error('no reply');
    return { to_review: reads === 1 ? 2 : 1 };
  };
  const root = addStaticElement(h.document, 'div', { id: 'more-root' });
  h.window.appEvents = { linkLost: () => false, onLink: () => () => {}, verify: () => Promise.resolve(true) };
  await h.window.SolViews.mount('more');
  await h.window.__morePainted;
  leave(h, root);
  await h.window.SolViews.mount('more');
  await Promise.race([second, h.window.__morePainted]);
  assert.strictEqual(reads, 2);
  back();
  await settle();
  const slot = root.querySelector('.more-card[data-app-name="curation"] .more-state');
  assert.strictEqual(slot.hidden, false);
  const fresh = slot.textContent;
  release({ to_review: 2 });
  await h.window.__morePainted;
  assert.strictEqual(slot.textContent, fresh);
  back();
  await settle();
  assert.strictEqual(slot.hidden, true);
});

asyncCase('coming back reads each card again, and a missed read keeps what it said', async () => {
  const harness = createHarness({ pinned: [] });
  let reads = 0;
  let missed = false;
  let back;
  harness.window.solContinuity.onReturn = (fn) => { back = fn; return () => {}; };
  harness.window.readOutcome = () => 'transient';
  harness.window.apiJson = async () => {
    reads += 1;
    if (missed) throw new Error('no reply');
    return {};
  };
  const root = await paintMore(harness);
  const first = reads;
  const slot = root.querySelector('.more-card[data-app-name="backup"] .more-state');
  slot.hidden = false;
  slot.textContent = 'as it was';
  missed = true;
  back();
  await settle();
  await settle();
  assert.ok(reads > first);
  assert.strictEqual(slot.hidden, false);
  assert.strictEqual(slot.textContent, 'as it was');
});

const heldPins = (harness, answer) => {
  const journal = pinJournal(harness, answer || 'ok');
  const { apiJson } = harness.window;
  const give = {};
  harness.window.apiJson = async (url, options) => {
    if (url === '/api/shell/pins') await new Promise((resolve) => { give[JSON.parse(options.body).view] = resolve; });
    return apiJson(url, options);
  };
  return { journal, give };
};
const leave = (harness, root) => { harness.window.SolViews.dispose(); root.innerHTML = ''; };

for (const order of [['map', 'body'], ['body', 'map']]) {
  asyncCase(`two pins out, the owner leaves and returns, answered ${order.join(' then ')}: the cards show both`, async () => {
    const harness = createHarness({ pinned: ['search'] });
    renderChrome(harness, 'more');
    const { give } = heldPins(harness);
    const root = await paintMore(harness);
    pressPin(root, 'map'); await settle();
    pressPin(root, 'body'); await settle();
    leave(harness, root);
    await paintMore(harness, { timeout: 30 });
    for (const name of order) { give[name](); await settle(); await settle(); }
    await settle();
    assert.deepStrictEqual(drawnPins(harness, root), ['map', 'body']);
  });
}

asyncCase('one pin out, the owner leaves and returns twice before the answer: the card shows it', async () => {
  const harness = createHarness({ pinned: ['search'] });
  renderChrome(harness, 'more');
  const { give } = heldPins(harness);
  const root = await paintMore(harness);
  pressPin(root, 'map'); await settle();
  leave(harness, root); await paintMore(harness, { timeout: 30 });
  leave(harness, root); await paintMore(harness, { timeout: 30 });
  give.map(); await settle(); await settle(); await settle();
  assert.deepStrictEqual(drawnPins(harness, root), ['map']);
});

asyncCase('the same pin pressed again on the page the owner returned to: when it is saved, its card shows it', async () => {
  const harness = createHarness({ pinned: ['search'] });
  renderChrome(harness, 'more');
  const { give } = heldPins(harness);
  const root = await paintMore(harness);
  pressPin(root, 'map'); await settle();
  pressPin(root, 'body'); await settle();
  leave(harness, root); await paintMore(harness, { timeout: 30 });
  pressPin(root, 'map'); await settle(); await settle();
  give.map(); await settle(); await settle(); await settle();
  const button = root.querySelector('[data-pin-view="map"]');
  assert.strictEqual(button.getAttribute('aria-pressed'), 'true');
});

asyncCase('a pin nobody could confirm lands, and another pin draws it: the doubt on its card goes', async () => {
  const harness = createHarness({ pinned: ['search'] });
  renderChrome(harness, 'home');
  const journal = pinJournal(harness, 'never');
  const root = await paintMore(harness);
  pressPin(root, 'map'); await settle(); await settle();
  assert.ok(root.querySelector('.more-pin-error'));
  journal.pinned = ['search', 'map'];
  journal.answer = 'ok';
  pressPin(root, 'body'); await settle(); await settle();
  assert.ok(!root.querySelector('.more-card[data-app-name="map"] .more-pin-error'));
});

asyncCase('back on a slow link: a card read cut off at its limit keeps what the card said', async () => {
  const harness = createHarness({ pinned: [] });
  const returns = [];
  harness.window.solContinuity.onReturn = (fn) => { returns.push(fn); return () => {}; };
  // api.js: an abort by the caller is noted as nothing, so its outcome is 'failed'.
  harness.window.readOutcome = (error) => error.outcome || 'failed';
  harness.window.apiJson = (url, options) => new Promise((_resolve, reject) => {
    options?.signal?.addEventListener('abort', () => reject(new DOMException('aborted', 'AbortError')));
  });
  const root = await paintMore(harness, { timeout: 20 });
  const slot = root.querySelector('.more-card[data-app-name="backup"] .more-state');
  slot.hidden = false; slot.textContent = 'as it was';
  returns.forEach((fn) => fn());
  await new Promise((resolve) => setTimeout(resolve, 400));
  assert.strictEqual(slot.hidden, false);
});

asyncCase('a pin save in flight is not marked failed once more is gone', async () => {
  const harness = createHarness({ pinned: ['search'] });
  renderChrome(harness, 'more');
  let release;
  const pending = new Promise((_resolve, reject) => { release = reject; });
  let shellReads = 0;
  let shellScope = null;
  harness.window.apiJson = (url, options) => {
    if (url === '/api/shell/pins') return pending;
    if (url === '/api/shell') {
      shellReads += 1;
      shellScope = options && options.scope;
      return Promise.resolve({ pinned: ['entities'] });
    }
    return Promise.reject(new Error(url));
  };
  const root = await paintMore(harness);
  root.querySelector('[data-pin-view="map"]').dispatchEvent(event('click', { bubbles: true }));
  await settle();
  harness.window.SolViews.dispose();
  release(new Error('save failed'));
  await settle();
  await settle();
  assert.ok(!root.querySelector('.more-pin-error'));
  assert.strictEqual(shellReads, 0, 'the failure read waits until more is mounted again');
  await paintMore(harness, { timeout: 30 });
  await settle();
  assert.strictEqual(shellReads, 1);
  assert.strictEqual(shellScope, 'shell');
  assert.strictEqual(root.querySelector('[data-pin-view="entities"]').getAttribute('aria-pressed'), 'true');
  assert.ok(!root.querySelector('.more-pin-error'));
  assert.deepStrictEqual(namedApps(harness.document.querySelector('#app-rail')), ['home', 'entities', 'more', 'sources', 'import', 'agents', 'network', 'settings']);
});

asyncCase('a pin save that lands after leaving updates the rail and not the old page', async () => {
  const harness = createHarness({ pinned: ['search'] });
  renderChrome(harness, 'home');
  let release;
  const pending = new Promise((resolve) => { release = resolve; });
  let shellReads = 0;
  harness.window.apiJson = (url) => {
    if (url === '/api/shell/pins') return pending;
    if (url === '/api/shell') {
      shellReads += 1;
      return Promise.resolve({ pinned: ['search'] });
    }
    return Promise.reject(new Error(url));
  };
  const root = await paintMore(harness);
  root.querySelector('[data-pin-view="map"]').dispatchEvent(event('click', { bubbles: true }));
  await settle();
  harness.window.SolViews.dispose();
  release({ pinned: ['entities'] });
  await settle();
  await settle();
  assert.ok(!root.querySelector('.more-pin-error'));
  assert.deepStrictEqual(namedApps(harness.document.querySelector('#app-rail')), ['home', 'entities', 'more', 'sources', 'import', 'agents', 'network', 'settings']);
  await paintMore(harness, { timeout: 30 });
  assert.strictEqual(shellReads, 0, 'an applied save does not read the shell again');
  assert.ok(!root.querySelector('.more-pin-error'));
  assert.strictEqual(root.querySelector('[data-pin-view="entities"]').getAttribute('aria-pressed'), 'true');
});

function bootFetches() {
  return {
    '/app/home/workspace': { status: 200, body: '<div data-workspace="home"></div>' },
  };
}

asyncCase('a served app this bundle has no definition for reloads the page once', async () => {
  const harness = createHarness({ boot: true, fetchResponses: bootFetches() });
  const reloads = [];
  harness.window.reloadOnce = (key) => { reloads.push(key); return true; };
  harness.window.apiJson = (url) => {
    assert.strictEqual(url, '/api/shell');
    return Promise.resolve({
      app_names: ['home', 'a-view-from-a-newer-build', 'more'],
      clock: null,
      pinned: [],
      version: '9.9.9',
    });
  };
  await harness.boot();
  assert.deepStrictEqual(reloads, ['solstone.shellBuildReloadAt']);
  const ready = harness.readyCalls[harness.readyCalls.length - 1];
  assert.deepStrictEqual(ready.apps.map((app) => app.name), ['home', 'more']);
});

asyncCase('the first view opens nothing until the lock says whose journal it is', async () => {
  const start = (answers) => {
    const harness = createHarness({
      boot: true,
      pathname: '/app/memories/',
      fetchResponses: { ...bootFetches(), '/app/memories/workspace': { status: 200, body: '<div></div>' } },
    });
    const said = [];
    harness.window.solDashboardLock = {
      mayOpen: () => new Promise((resolve, reject) => { said.push(() => { const next = answers.shift(); if (next instanceof Error) reject(next); else resolve(next); }); }),
    };
    const did = [];
    const { openDay } = harness.window.solRouter;
    harness.window.solRouter = { ...harness.window.solRouter, start: () => did.push('start'), openDay: () => { did.push('day'); return Promise.resolve(); } };
    assert.strictEqual(typeof openDay, 'function');
    harness.window.mountWorkspaceFragment = () => { did.push('mount'); return Promise.resolve(); };
    return Object.assign(harness, { said, did });
  };
  const settle = () => new Promise((resolve) => setTimeout(resolve, 5));

  const same = start([true]);
  const opening = same.boot();
  await settle();
  assert.deepStrictEqual([same.said.length, same.did], [1, []], 'it waits, with nothing asked or drawn');
  same.said[0]();
  await opening;
  assert.deepStrictEqual(same.did, ['day', 'mount', 'start']);

  const other = start([false]);
  const leaving = other.boot();
  await settle();
  other.said[0]();
  await leaving;
  assert.deepStrictEqual([other.did, other.surfaceCalls.length], [[], 0], 'the page is on its way out');

  const nobody = start([new Error('nobody said'), true]);
  const failing = nobody.boot();
  await settle();
  nobody.said[0]();
  await failing;
  assert.deepStrictEqual(nobody.did, []);
  assert.ok(nobody.surfaceCalls.length > 0, 'the page says it couldn\'t load');
  const again = nobody.boot();
  await settle();
  nobody.said[1]();
  await again;
  assert.deepStrictEqual(nobody.did, ['day', 'mount', 'start'], 'and trying again asks again');

  // The name can still come after the page has given up. Then it opens by itself, once.
  const late = start([Object.assign(new Error('nobody said'), { name: 'JournalUnknown' }), true]);
  const giving = late.boot();
  await settle();
  late.said[0]();
  await giving;
  assert.deepStrictEqual(late.did, []);
  for (let n = 0; n < 2; n += 1) late.window.dispatchEvent({ type: 'sol-dashboard-journal-heard' });
  await settle();
  assert.strictEqual(late.said.length, 2);
  late.said[1]();
  await settle();
  assert.deepStrictEqual(late.did, ['day', 'mount', 'start']);
  // The owner can press just as it comes. One of the two opens the view.
  for (const order of [['name', 'press'], ['press', 'name']]) {
    const both = start([Object.assign(new Error('nobody said'), { name: 'JournalUnknown' }), true, true]);
    const { error } = both.window.SurfaceState;
    both.window.SurfaceState.error = (state) => error(state).replace('></div>', '><button class="surface-state-retry">try again</button></div>');
    const stopped = both.boot();
    await settle();
    both.said[0]();
    await stopped;
    const button = both.document.querySelector('.surface-state-retry');
    for (const how of order) {
      if (how === 'name') both.window.dispatchEvent({ type: 'sol-dashboard-journal-heard' });
      else button.dispatchEvent(event('click'));
    }
    await settle();
    assert.strictEqual(both.said.length, 2, order.join());
    both.said[1]();
    await settle();
    assert.deepStrictEqual(both.did, ['day', 'mount', 'start'], order.join());
  }
  // Any other failure waits for the owner.
  nobody.window.dispatchEvent({ type: 'sol-dashboard-journal-heard' });
  await settle();
  assert.strictEqual(nobody.said.length, 2);

  // Back during the wait: the view of the address the page has by then.
  const moved = start([true, true]);
  const mounts = [];
  moved.window.mountWorkspaceFragment = (url, { appName }) => { mounts.push(appName); return Promise.resolve(); };
  const going = moved.boot();
  await settle();
  moved.window.location.pathname = '/app/home/';
  moved.said[0]();
  await settle();
  assert.deepStrictEqual([moved.did, mounts], [[], []], 'nothing of the first one');
  moved.said[1]();
  await going;
  assert.deepStrictEqual([moved.did, mounts], [['day', 'start'], ['home']]);
});

asyncCase('an undated route takes the address its first read names before the view mounts', async () => {
  const harness = createHarness({
    boot: true,
    pathname: '/app/memories/',
    fetchResponses: { ...bootFetches(), '/app/memories/workspace': { status: 200, body: '<div></div>' } },
  });
  const replaced = [];
  harness.window.history = {
    state: null,
    replaceState(_state, _title, url) { replaced.push(url); harness.window.location.pathname = url; },
  };
  harness.window.__SOL_ENTRY_TABLE__ = {
    views: { memories: { openDay: { route: '/app/memories/', url: '/app/transcripts/api/open-day' } } },
  };
  const mountedAt = [];
  const stub = harness.window.apiJson;
  harness.window.apiJson = (url, opts) => (
    url === '/app/transcripts/api/open-day' ? Promise.resolve({ day: '20260801' }) : stub(url, opts)
  );
  harness.window.mountWorkspaceFragment = async () => { mountedAt.push(harness.window.location.pathname); };
  await harness.boot();
  assert.deepStrictEqual(replaced, ['/app/memories/20260801']);
  assert.deepStrictEqual(mountedAt, ['/app/memories/20260801'], 'the view runs with the day in its path');
});

asyncCase('a message missing on the first view: try again asks for every view\'s messages, and keeps asking for them', async () => {
  const markup = (id) => ({ status: 200, body: `<div data-workspace="home"><p>{{${id}}}</p></div>` });
  const fetchResponses = { ...bootFetches(), '/app/home/workspace': markup('journal.window.home.not.in.any.part') };
  const harness = createHarness({ boot: true, fetchResponses });
  const { window, document } = harness;
  const asked = [];
  let answer = () => {};
  const i18n = window.JournalI18n;
  window.JournalI18n = {
    ...i18n,
    async ready(view, { all }) { asked.push([view, all]); answer(); },
    // The page here has the complete catalog. With parts, a miss has a name.
    renderWorkspace(html) {
      try { return i18n.renderWorkspace(html); } catch (error) { error.name = 'MissingMessageError'; throw error; }
    },
  };
  const error = window.SurfaceState.error;
  window.SurfaceState = {
    ...window.SurfaceState,
    error: (state) => error(state).replace('></div>', '><button class="surface-state-retry">try again</button></div>'),
  };
  const tryAgain = async () => {
    document.querySelector('.surface-state-retry').dispatchEvent(event('click'));
    for (let i = 0; i < 20; i += 1) await new Promise((resolve) => setImmediate(resolve));
  };
  await harness.boot();
  assert.deepStrictEqual(asked, [['home', false]]);
  // Out of reach this time. That doesn't make the page forget what was missing.
  answer = () => { throw Object.assign(new Error('no answer'), { name: 'MessagesError', reason: 'unreachable' }); };
  await tryAgain();
  assert.deepStrictEqual(asked.slice(1), [['home', true]]);
  answer = () => {};
  fetchResponses['/app/home/workspace'] = markup('journal.window.shared.shell.boot.button.label.try.again');
  await tryAgain();
  assert.deepStrictEqual(asked.slice(2), [['home', true]]);
  assert.ok(document.querySelector('[data-workspace="home"]'), 'the view is drawn in the same page');
});

asyncCase('a page that fails before it has a view tells the app so, whichever comes first', async () => {
  for (const askedFirst of [true, false]) {
    let describe = null;
    const harness = createHarness({
      boot: true, fetchResponses: bootFetches(), dashboardHost: { onScreen: true, describeView(fn) { describe = fn; } },
    });
    const stub = harness.window.apiJson;
    let fails = true;
    harness.window.apiJson = (url, opts) => (fails && url === '/api/shell' ? Promise.reject(new Error('no answer')) : stub(url, opts));
    const said = [];
    if (askedFirst) describe().then((state) => said.push(state));
    await harness.boot();
    if (!askedFirst) describe().then((state) => said.push(state));
    await settle();
    assert.ok(harness.document.querySelector('[data-surface-state="error"]'), 'the error state shows');
    assert.deepStrictEqual(said, ['error'], `asked first ${askedFirst}`);
  }
});

asyncCase('an open-day read that fails ends in the shell error state, not a mount', async () => {
  const harness = createHarness({
    boot: true,
    pathname: '/app/memories/',
    fetchResponses: bootFetches(),
  });
  harness.window.history = { state: null, replaceState() { throw new Error('no address change'); } };
  harness.window.__SOL_ENTRY_TABLE__ = {
    views: { memories: { openDay: { route: '/app/memories/', url: '/app/transcripts/api/open-day' } } },
  };
  let mounted = 0;
  const stub = harness.window.apiJson;
  harness.window.apiJson = (url, opts) => (
    url === '/app/transcripts/api/open-day' ? Promise.reject(new Error('no answer')) : stub(url, opts)
  );
  harness.window.mountWorkspaceFragment = async () => { mounted += 1; };
  await harness.boot();
  assert.strictEqual(mounted, 0);
  assert.ok(harness.document.querySelector('[data-surface-state="error"]'), 'the error state shows');
});

testCase('presentation mode is decided once, by the shell page, before the first paint', () => {
  const page = fs.readFileSync(path.join(crateDir, 'assets/static/shell.html'), 'utf8');
  const inline = page.match(/<script>\s*\/\/ Presentation mode is decided here[\s\S]*?<\/script>/)[0]
    .replace(/^<script>/, '').replace(/<\/script>$/, '');
  const source = fs.readFileSync(path.join(crateDir, 'assets/static/presentation_mode.js'), 'utf8');
  assert.ok(!source.includes('searchParams'), 'presentation_mode.js reads no address');
  for (const [search, stored, on, kept] of [
    ['?present=1', null, true, '1'],
    ['?present=on', null, true, '1'],
    ['?present=0', '1', false, null],
    ['?present=off', '1', false, null],
    ['', '1', true, '1'],
    ['', null, false, null],
    ['?present=maybe', '1', true, '1'],
  ]) {
    const storage = new Map(stored ? [['solstone:presentation-mode', stored]] : []);
    const classes = new Set();
    const context = journalContext({
      URLSearchParams,
      window: { location: { search } },
      sessionStorage: {
        getItem: (key) => (storage.has(key) ? storage.get(key) : null),
        setItem: (key, value) => storage.set(key, value),
        removeItem: (key) => storage.delete(key),
      },
      document: { body: { classList: { add: (name) => classes.add(name) } } },
    });
    vm.runInContext(inline, context);
    assert.strictEqual(classes.has('presentation-mode'), on, search || 'stored ' + stored);
    assert.strictEqual(storage.get('solstone:presentation-mode') ?? null, kept, search);
  }
});

asyncCase('more boots with its own title', async () => {
  const harness = createHarness({
    boot: true,
    pathname: '/app/more/',
    pinned: ['search'],
    fetchResponses: {
      '/app/more/workspace': { status: 200, body: '<div data-workspace="more"></div>' },
    },
  });
  await harness.boot();
  assert.strictEqual(harness.document.title, 'more - journal');
  assert.strictEqual(moreLabel(harness.document.querySelector('#app-rail').innerHTML), 'more');
});

testCase('badges survive markCurrent and updatePinnedViews and clear cleanly', () => {
  const harness = createHarness({ pinned: ['memories', 'curation'] });
  harness.window.solShellData = harness.shell;
  renderChrome(harness, 'home');

  harness.chrome.setBadge('home', { count: 2, tone: 'danger' });
  harness.chrome.setBadge('curation', { count: 5, tone: 'neutral' });
  harness.chrome.setBadge('import', { count: 1, tone: 'review' });

  assert.ok(harness.document.querySelector('#app-rail [data-chrome-badge="home"]'));
  assert.ok(harness.document.querySelector('#app-dock [data-chrome-badge="home"]'));
  assert.ok(harness.document.querySelector('#app-rail [data-chrome-badge="curation"]'));
  assert.ok(harness.document.querySelector('#app-rail [data-chrome-badge="import"]'));

  harness.chrome.markCurrent('memories');
  assert.strictEqual(harness.chrome.getBadge('home').count, 2);
  assert.ok(harness.document.querySelector('#app-rail [data-chrome-badge="home"]'));
  assert.ok(harness.document.querySelector('#app-rail [data-chrome-badge="curation"]'));

  harness.chrome.updatePinnedViews(harness.shell, ['memories', 'curation', 'map']);
  assert.ok(harness.document.querySelector('#app-rail [data-chrome-badge="curation"]'));
  assert.ok(harness.document.querySelector('#app-dock [data-chrome-badge="curation"]'));

  harness.chrome.setBadge('home', { count: 0, tone: 'warn', marker: '!' });
  assert.strictEqual(harness.chrome.getBadge('home').marker, '!');
  assert.ok(harness.document.querySelector('#app-rail [data-chrome-badge="home"]'));

  harness.chrome.setBadge('home', null);
  assert.strictEqual(harness.chrome.getBadge('home'), null);
  assert.strictEqual(harness.document.querySelector('#app-rail [data-chrome-badge="home"]'), null);
  assert.strictEqual(harness.document.querySelector('#app-dock [data-chrome-badge="home"]'), null);
});

const LINKED = { onLink: () => () => {}, linkLost: () => false };

asyncCase('mountPinOffer pins in place with undo and dismisses permanently', async () => {
  const harness = createHarness({ pinned: ['memories'], pinOffersSeen: [] });
  harness.window.appEvents = LINKED;
  harness.window.solShellData = harness.shell;
  renderChrome(harness, 'body');
  const calls = [];
  harness.window.apiJson = (url, options) => {
    const payload = options && options.body ? JSON.parse(options.body) : null;
    calls.push({ url, payload });
    if (url === '/api/shell/pins') {
      const next = payload.pinned ? ['memories', payload.view] : ['memories'];
      return Promise.resolve({ pinned: next });
    }
    if (url === '/api/shell/pin-offers') {
      return Promise.resolve({ pin_offers_seen: [payload.view] });
    }
    return Promise.reject(new Error('unexpected ' + url));
  };

  const host = addStaticElement(harness.document, 'div', { id: 'offer-host' });
  const msg = harness.window.JournalI18n.render('journal.window.pin.offer.body.text');
  assert.strictEqual(harness.chrome.mountPinOffer(host, { view: 'body', message: msg }), true);
  assert.strictEqual(host.hidden, false);
  const pinBtn = host.querySelector('[data-pin-offer-action="pin"]');
  assert.ok(pinBtn);

  pinBtn.dispatchEvent(event('click', { bubbles: true }));
  await settle();
  await settle();
  assert.ok(namedApps(harness.document.querySelector('#app-rail')).includes('body'));
  const undoBtn = host.querySelector('[data-pin-offer-action="undo"]');
  assert.ok(undoBtn, 'flips in place to undo');

  undoBtn.dispatchEvent(event('click', { bubbles: true }));
  await settle();
  await settle();
  assert.ok(!namedApps(harness.document.querySelector('#app-rail')).includes('body'));
  assert.strictEqual(host.hidden, true);
  assert.strictEqual(harness.chrome.shouldShowPinOffer('body'), false);

  // Dismissal flow on a second view
  const mapHost = addStaticElement(harness.document, 'div', { id: 'map-offer-host' });
  const mapMsg = harness.window.JournalI18n.render('journal.window.pin.offer.map.text');
  assert.strictEqual(harness.chrome.mountPinOffer(mapHost, { view: 'map', message: mapMsg }), true);
  const dismissBtn = mapHost.querySelector('[data-pin-offer-action="dismiss"]');
  assert.ok(dismissBtn);
  dismissBtn.dispatchEvent(event('click', { bubbles: true }));
  await settle();
  await settle();
  assert.strictEqual(mapHost.hidden, true);
  assert.strictEqual(harness.chrome.mountPinOffer(mapHost, { view: 'map', message: mapMsg }), false);

  // Pre-hydration deferral mounts once whenShellReady fires and skips detached nodes
  const deferredHarness = createHarness({ pinned: ['memories'], pinOffersSeen: [] });
  let readyCallback = null;
  deferredHarness.window.whenShellReady = (cb) => { readyCallback = cb; };
  const connectedHost = addStaticElement(deferredHarness.document, 'div', { id: 'deferred-host', hidden: '' });
  const detachedHost = deferredHarness.document.createElement('div');
  detachedHost.isConnected = false;
  const spkMsg = deferredHarness.window.JournalI18n.render('journal.window.pin.offer.speakers.text');
  assert.strictEqual(deferredHarness.chrome.mountPinOffer(connectedHost, { view: 'speakers', message: spkMsg }), false);
  let readyCallbackDetached = null;
  deferredHarness.window.whenShellReady = (cb) => { readyCallbackDetached = cb; };
  assert.strictEqual(deferredHarness.chrome.mountPinOffer(detachedHost, { view: 'speakers', message: spkMsg }), false);
  deferredHarness.window.solShellData = deferredHarness.shell;
  readyCallback();
  readyCallbackDetached();
  assert.strictEqual(connectedHost.hidden, false);
  assert.ok(connectedHost.querySelector('[data-pin-offer-action="pin"]'));
  assert.strictEqual(detachedHost.innerHTML, '');
});


// The journal saves the change and its reply is lost: what the owner sees is what
// the journal holds, and a change that isn't there is never called saved.
asyncCase('mountPinOffer reads back a pin, its undo and a dismissal whose reply was lost', async () => {
  const unconfirmed = (harness) => harness.window.SolWrites.unsettledText('unconfirmed');
  for (const lands of [true, false]) {
    const harness = createHarness({ pinned: ['memories'], pinOffersSeen: [] });
    harness.window.appEvents = LINKED;
    harness.window.solShellData = harness.shell;
    renderChrome(harness, 'body');
    const held = { pinned: ['memories'], pin_offers_seen: [] };
    const sent = [];
    harness.window.apiJson = (url, options) => {
      if (url === '/api/shell') return Promise.resolve(structuredClone(held));
      const body = JSON.parse(options.body);
      sent.push([url, body]);
      if (lands && url === '/api/shell/pins') held.pinned = body.pinned ? ['memories', body.view] : ['memories'];
      if (lands && url === '/api/shell/pin-offers') held.pin_offers_seen = [body.view];
      return Promise.reject(new TypeError('The reply was lost'));
    };
    const railed = () => namedApps(harness.document.querySelector('#app-rail')).includes('body');
    const press = async (host, action) => {
      host.querySelector(`[data-pin-offer-action="${action}"]`).dispatchEvent(event('click', { bubbles: true }));
      for (let i = 0; i < 4; i += 1) await settle();
    };
    const offer = (view) => {
      const host = addStaticElement(harness.document, 'div', { id: `${view}-host` });
      assert.strictEqual(harness.chrome.mountPinOffer(host, { view, message: 'made up' }), true);
      return host;
    };
    const host = offer('body');
    await press(host, 'pin');
    assert.deepStrictEqual(sent.map(([url]) => url), lands ? ['/api/shell/pins', '/api/shell/pin-offers'] : ['/api/shell/pins'],
      'the pin, once, and only then that the offer was seen');
    assert.strictEqual(railed(), lands);
    assert.strictEqual(Boolean(host.querySelector('[data-pin-offer-action="undo"]')), lands);
    if (lands) {
      await press(host, 'undo');
      assert.strictEqual(railed(), false);
      assert.strictEqual(host.hidden, true);
    } else {
      assert.strictEqual(host.querySelector('.pin-offer-text').textContent, unconfirmed(harness));
      assert.strictEqual(host.querySelector('[data-pin-offer-action="pin"]').disabled, false, 'it can be pressed again');
    }
    const map = offer('map');
    await press(map, 'dismiss');
    assert.strictEqual(map.hidden, lands);
    if (!lands) assert.strictEqual(map.querySelector('.pin-offer-text').textContent, unconfirmed(harness));
  }
});

asyncCase('generic workspace failures still reach the shell error state', async () => {
  const harness = createHarness({
    boot: true,
    fetchResponses: {
      '/app/home/workspace': { status: 500, body: '<h1>server error</h1>' },
    },
  });

  await harness.boot();

  assert.strictEqual(harness.surfaceCalls.filter((call) => call.kind === 'empty').length, 0);
  assert.strictEqual(harness.surfaceCalls.filter((call) => call.kind === 'error').length, 2);
  assert.deepStrictEqual(
    harness.surfaceCalls.filter((call) => call.kind === 'error').map((call) => call.state.detail.status),
    [500, 500]
  );
  assert.ok(harness.document.querySelector('[data-surface-state="error"]'));
  assert.strictEqual(harness.logErrors.length, 2);
});

asyncCase('failure-time context reaches a later report without its stack', async () => {
  const harness = createHarness({
    report: true,
    pathname: '/app/health/',
    fetchResponses: {
      '/app/support/api/context': {
        status: 200,
        body: JSON.stringify({ version: '2.0.3', os: 'ubuntu', os_version: '24.04', about: 'journal 2.0.3 · ubuntu 24.04 · x86_64' }),
      },
    },
  });

  harness.window.convey.reportError({
    app: 'network',
    route: '/app/network/',
    apiError: {
      status: 404,
      message: 'Request failed (HTTP 404)',
      stack: 'at http://localhost:46171/static/mount-workspace.js:122:15',
    },
  });
  await new Promise((resolve) => setImmediate(resolve));

  const labels = harness.document.querySelectorAll('dt');
  const values = harness.document.querySelectorAll('dd');
  assert.strictEqual(labels[labels.length - 1].textContent, 'error code');
  assert.strictEqual(values[values.length - 1].textContent, '404');
  assert.strictEqual(values[0].textContent, 'journal 2.0.3 · ubuntu 24.04 · x86_64');
  assert.strictEqual(values[1].textContent, 'network');
  assert.strictEqual(values[2].textContent, '/app/network/');
  const recent = harness.document.querySelector('#report-error-recent');
  assert.strictEqual(recent.value, 'Request failed (HTTP 404)');
  assert.strictEqual(recent.value.includes('localhost'), false);
  assert.ok(!harness.document.querySelector('a'), 'no link has the report in it');
  const opened = [];
  harness.window.open = (...given) => { opened.push(given); return null; };
  harness.document.querySelector('[data-report-send]').dispatchEvent({ type: 'click', bubbles: true });
  assert.deepStrictEqual(opened.map(([, ...rest]) => rest), [['_blank', 'noopener,noreferrer']]);
  const fragment = new URLSearchParams(new URL(opened[0][0]).hash.slice(1));
  assert.strictEqual(fragment.get('about'), 'journal 2.0.3 · ubuntu 24.04 · x86_64');
  assert.strictEqual(fragment.get('app'), 'network');
  assert.strictEqual(fragment.get('route'), '/app/network/');
  assert.strictEqual(fragment.get('error_code'), '404');
  assert.strictEqual(fragment.get('recent'), 'Request failed (HTTP 404)');
});

asyncCase('in an app\'s own window a report is handed over with the words as they are at the press', async () => {
  const harness = createHarness({
    report: true,
    capable: true,
    pathname: '/app/health/',
    fetchResponses: {
      '/app/support/api/context': {
        status: 200,
        body: JSON.stringify({ version: '2.0.3', os: 'Linux', os_version: '7.0' }),
      },
    },
  });

  harness.window.convey.reportError({
    app: 'network',
    route: '/app/network/',
    apiError: {
      status: 500,
      message: 'Internal server error',
    },
  });
  await new Promise((resolve) => setImmediate(resolve));

  const recent = harness.document.querySelector('#report-error-recent');
  recent.value = 'User updated error description';
  recent.dispatchEvent({ type: 'input', bubbles: true });

  assert.strictEqual(harness.window.location.assigned, null, 'not before the press');
  let within = 0;
  harness.window.solPlaces = { handOver(open) { assert.ok(!harness.window.location.assigned); open(); within += Boolean(harness.window.location.assigned); } };
  harness.document.querySelector('[data-report-send]').dispatchEvent({ type: 'click', bubbles: true });
  assert.ok(harness.window.location.assigned, 'the app opens it');
  assert.strictEqual(within, 1, 'the page stays, so the browser asks nothing about it');
  assert.ok(harness.window.location.assigned.includes('User+updated+error+description') || harness.window.location.assigned.includes('User%20updated%20error%20description'));
});

asyncCase('converted workspace mounts normally', async () => {
  const workspace = '<section data-workspace="home"></section>';
  const harness = createHarness({
    boot: true,
    fetchResponses: {
      '/app/home/workspace': { status: 200, body: workspace },
    },
  });
  let mounted = null;
  harness.document.addEventListener('workspace:mounted', (event) => { mounted = event.detail; });

  await harness.boot();

  assert.strictEqual(harness.document.querySelector('#main-content').getAttribute('tabindex'), '-1');
  assert.strictEqual(harness.document.querySelector('#main-content').innerHTML, workspace);
  assert.strictEqual(mounted.appName, 'home');
  assert.strictEqual(mounted.url, '/app/home/workspace');
  assert.strictEqual(harness.surfaceCalls.filter((call) => call.kind === 'empty').length, 0);
  assert.strictEqual(harness.surfaceCalls.filter((call) => call.kind === 'error').length, 0);
});


function aboutHarness() {
  const document = new Document();
  for (const id of ['Block', 'Copy', 'Retry', 'Feedback', 'Devices', 'DevicesFeedback', 'DevicesRetry']) {
    addStaticElement(document, 'div', {id: 'settingsAbout' + id});
  }
  const copies = [];
  const replies = new Map();
  const window = {
    apiJson: async url => { const response = replies.get(url); if (response instanceof Error) throw response; return response; },
    convey: {copyToClipboard: async text => copies.push(text)},
    logError() {},
  };
  // The about block reads through settings' mount (`settingsApi`).
  const context = journalContext({document, window, ctx: {placeControl: null}, came: null, settingsApi: (url, options) => window.apiJson(url, options)});
  const source = fs.readFileSync(path.join(crateDir, '../solstone-core-settings-web/assets/workspace.html'), 'utf8');
  const start = source.indexOf("let settingsAbout = '';");
  const end = source.indexOf('function switchSection', start);
  assert.ok(start > 0 && end > start, 'test exercises the production About handlers');
  vm.runInContext(source.slice(start, end), context);
  return {document, window, copies, replies, context, load: () => vm.runInContext('loadAbout()', context)};
}

asyncCase('about copies only reported facts and handles null and partial rows', async () => {
  const h = aboutHarness();
  const journal = 'journal 2.0.29 · ubuntu 24.04 · x86_64';
  h.replies.set('/api/system/about', {about: journal});
  h.replies.set('/app/network/api/clients', {clients: [
    {display_label: 'PRIVATE DEVICE', id: 'PRIVATE ID', reported: {
      app_id: 'solstone-ios', app_version: '2.0.6', platform: 'ios',
      hostname: 'PRIVATE HOST', path: '/PRIVATE/PATH', model: 'PRIVATE MODEL',
    }}, null, {reported: {platform: 'android'}},
  ]});
  await h.load();
  h.document.getElementById('settingsAboutCopy').dispatchEvent(event('click'));
  await new Promise(resolve => setImmediate(resolve));
  assert.strictEqual(h.copies[0], journal);
  const rows = h.document.getElementById('settingsAboutDevices').children;
  assert.strictEqual(rows.length, 2, 'the two that sent no version share a line');
  assert.strictEqual(rows[0].children[0].textContent, 'PRIVATE DEVICE', 'positive control: identity is present in its separate orientation label');
  rows[0].children[2].dispatchEvent(event('click'));
  await new Promise(resolve => setImmediate(resolve));
  const appLabel = vm.runInContext("REPORTED_APP_LABELS['solstone-ios']", h.context);
  assert.ok(appLabel.trim() && appLabel !== 'solstone-ios');
  const facts = `${appLabel} · 2.0.6 · ios`;
  assert.strictEqual(rows[0].children[1].textContent, facts);
  assert.strictEqual(h.copies[1], facts);
  assert.ok(h.copies.every(text => !text.includes('PRIVATE')), 'populated forbidden inputs stay out of copy');
  const unversioned = rows[1].children[1].children;
  assert.strictEqual(unversioned.length, 2);
  assert.ok(!unversioned[0].querySelector('button'), 'missing facts have no copy button');
  assert.strictEqual(unversioned[1].children[0].textContent, 'android');
});

asyncCase('about and devices fail independently, retry recovers, failed copy stays honest', async () => {
  const h = aboutHarness();
  h.replies.set('/api/system/about', new Error('unavailable'));
  h.replies.set('/app/network/api/clients', {clients: []});
  await h.load();
  assert.strictEqual(h.document.getElementById('settingsAboutRetry').hidden, false);
  assert.strictEqual(h.document.getElementById('settingsAboutDevicesFeedback').textContent, 'no paired devices.');
  h.replies.set('/api/system/about', {about: 'journal 2.0.29 · windows 11 26100 · x86_64'});
  h.replies.set('/app/network/api/clients', new Error('unavailable'));
  h.document.getElementById('settingsAboutRetry').dispatchEvent(event('click'));
  await new Promise(resolve => setImmediate(resolve));
  assert.strictEqual(h.document.getElementById('settingsAboutFeedback').textContent, '');
  assert.strictEqual(h.document.getElementById('settingsAboutRetry').hidden, true);
  assert.strictEqual(h.document.getElementById('settingsAboutDevicesRetry').hidden, false);
  h.window.convey.copyToClipboard = async () => {throw new Error('denied');};
  h.document.getElementById('settingsAboutCopy').dispatchEvent(event('click'));
  await new Promise(resolve => setImmediate(resolve));
  assert.ok(h.document.getElementById('settingsAboutFeedback').textContent.includes("couldn't copy"));
  h.replies.set('/app/network/api/clients', {clients: []});
  h.document.getElementById('settingsAboutDevicesRetry').dispatchEvent(event('click'));
  await new Promise(resolve => setImmediate(resolve));
  assert.strictEqual(h.document.getElementById('settingsAboutDevicesRetry').hidden, true);
});

asyncCase('a pending about read does not delay known device facts', async () => {
  const h = aboutHarness();
  let finish;
  h.replies.set('/api/system/about', new Promise(resolve => { finish = resolve; }));
  h.replies.set('/app/network/api/clients', {clients: [{reported: {app_id: 'solstone-ios', app_version: '2.0.6'}}]});
  const loading = h.load();
  await new Promise(resolve => setImmediate(resolve));
  assert.strictEqual(h.document.getElementById('settingsAboutDevices').children.length, 1);
  finish({about: 'journal 2.0.29 · ubuntu 24.04 · x86_64'});
  await loading;
  assert.strictEqual(h.document.getElementById('settingsAboutBlock').textContent, 'journal 2.0.29 · ubuntu 24.04 · x86_64');
});

asyncCase('boot proceeds after labels timeout and late response installs stream labels', async () => {
  let timerCb = null;
  let timerDelay = null;
  const fakeSetTimeout = (cb, delay) => {
    timerCb = cb;
    timerDelay = delay;
    return 999;
  };
  const fakeClearTimeout = () => {};

  let releaseLabels;
  const labelsPromise = new Promise((resolve) => {
    releaseLabels = resolve;
  });

  const harness = createHarness({
    boot: true,
    setTimeout: fakeSetTimeout,
    clearTimeout: fakeClearTimeout,
    fetchResponses: {
      '/api/streams/labels': {
        status: 200,
        json: () => labelsPromise,
        text: () => labelsPromise.then((body) => JSON.stringify(body)),
      },
      '/app/home/workspace': { status: 200, body: '<div id="home-workspace">home</div>' },
    },
  });

  let mountCount = 0;
  const origMount = harness.window.mountWorkspaceFragment;
  harness.window.mountWorkspaceFragment = async function (...args) {
    mountCount += 1;
    return origMount.apply(this, args);
  };

  const bootPromise = harness.boot();
  await new Promise((resolve) => setImmediate(resolve));

  assert.ok(timerCb, 'race timeout timer was registered');
  assert.ok(timerDelay > 0 && timerDelay <= 1500, 'race timer delay is up to 1500ms');

  timerCb();
  await bootPromise;

  assert.strictEqual(mountCount, 1, 'workspace mounted once after timeout');
  assert.strictEqual(
    harness.logErrors.filter((entry) => entry.context && entry.context.context === 'stream-labels').length,
    0,
    'a labels load that is only slow is not an error on the page'
  );

  releaseLabels({
    status: 'complete',
    labels: {
      ja1r: 'LABEL-ONE',
    },
  });

  await new Promise((resolve) => setImmediate(resolve));

  assert.strictEqual(mountCount, 1, 'mount count is still 1 after late labels response');
  assert.strictEqual(
    harness.window.JournalFormat.stream('ja1r'),
    'LABEL-ONE',
    'JournalFormat.stream returns seeded label'
  );
});

asyncCase('settings has no devices section and its old links land on network devices', async () => {
  const source = fs.readFileSync(path.join(crateDir, '../solstone-core-settings-web/assets/workspace.html'), 'utf8');
  for (const marker of ['id="tab-devices"', 'id="section-devices"', '<option value="devices">']) {
    assert.ok(!source.includes(marker), marker);
  }
  const start = source.indexOf('function redirectRetiredSection(raw) {');
  const end = source.indexOf("ctx.on(window, 'hashchange'", start);
  const retired = source.match(/const RETIRED_SECTIONS = new Map\(\[[\s\S]*?\]\);/);
  assert.ok(start > 0 && end > start && retired, 'test exercises the production redirect and hash entry');
  for (const [hash, expected] of [['devices', '/app/network/#devices'], ['observer', '/app/network/#devices'], ['vision', null]]) {
    const replaced = [];
    const switched = [];
    const context = journalContext({
      window: { location: { hash: '#' + hash } },
      settingsGiveWay: (url) => replaced.push(url),
      VALID_SECTIONS: ['vision'],
      switchSection: (section) => switched.push(section),
    });
    vm.runInContext(retired[0] + source.slice(start, end), context);
    vm.runInContext('initFromHash()', context);
    assert.deepStrictEqual(replaced, expected ? [expected] : [], hash);
    assert.deepStrictEqual(switched, expected ? [] : [hash], hash);
  }
});

// JournalFormat's provenance labels, against a controllable labels endpoint.
// Seeded labels are synthetic; fallback words are compared with each other,
// never with owner copy.
function labelFormat(extra = {}) {
  const reads = [];
  const logs = [];
  const warnings = [];
  const context = {
    window: { logError: (error, ctx) => logs.push({ error, ctx }) },
    Intl, Date, Math, Number, String, Object, Array, Set, Map, Promise, JSON, Error,
    console: { warn: (message) => warnings.push(message), log() {}, error() {} },
    fetch: (url, options) => new Promise((resolve, reject) => {
      reads.push({ url, resolve, reject });
      options?.signal?.addEventListener('abort', () => reject(new Error('aborted')));
    }),
    ...extra,
  };
  journalContext(context);
  vm.runInContext(fs.readFileSync(path.join(crateDir, 'assets/static/date_format.js'), 'utf8'), context, { filename: 'date_format.js' });
  const answer = (body) => reads.shift().resolve({ ok: true, status: 200, json: () => Promise.resolve(body) });
  const fail = () => reads.shift().reject(new Error('offline'));
  return { format: context.window.JournalFormat, reads, logs, warnings, answer, fail };
}

const settle = () => new Promise((resolve) => setImmediate(resolve));

asyncCase('stream labels: a Bluesky item is named without a row, and never re-reads the table', async () => {
  const { format, reads, answer } = labelFormat();
  const item = 'import.bluesky.' + 'a'.repeat(64);
  assert.strictEqual(format.hasStreamLabel(item), true, 'known before any table loads');
  assert.strictEqual(format.streamSays(item).what, null);
  const loading = format.beginStreamLabels();
  answer({ status: 'complete', labels: { s1: 'your mac' }, says: { s1: { what: 'audio', imported: false } } });
  assert.strictEqual(await loading, true);
  assert.strictEqual(format.stream(item), 'Bluesky');
  assert.strictEqual(format.knownStream(item), 'Bluesky');
  assert.strictEqual(format.hasStreamLabel(item), true, 'activities and experiences ask this before they show it');
  const says = format.streamSays(item);
  assert.strictEqual(says.what, null);
  assert.strictEqual(says.imported, false);
  assert.strictEqual(format.needsStreamLabel(item), false);
  assert.strictEqual(await format.noteLiveStream(item), 'Bluesky');
  assert.strictEqual(reads.length, 0, 'one more like is not one more read of the table');
  assert.strictEqual(format.stream('import.bluesky'), 'Bluesky', 'Memories groups the items by the name they share');
  // Any other name the table lacks still reads unknown, and is read again once.
  assert.strictEqual(format.stream('import.bluesky.'), format.stream('_default'));
  assert.strictEqual(format.needsStreamLabel('device_new'), true);
});

asyncCase('stream labels: a failed table decides only dotted names, never a device word', async () => {
  const { format, logs, fail } = labelFormat();
  const loading = format.beginStreamLabels();
  fail();
  assert.strictEqual(await loading, false);
  assert.strictEqual(logs.length, 1, 'the failure is logged');
  const unknown = format.stream('_default');
  for (const name of ['device_9e92ab54', 'macos_screen', 'pixel-7', 'fedora', 'device_omi-audio',
    'device_mac_screen', 'agent-memory-' + 'a'.repeat(64), 'device.omi.audio']) {
    assert.strictEqual(format.stream(name), unknown, name);
  }
  const terminal = format.stream('fedora.tmux');
  assert.strictEqual(format.stream('suze.tmux'), terminal);
  assert.notStrictEqual(terminal, unknown);
  const watch = format.stream('fedora.watch');
  const oura = format.stream('import.oura');
  assert.strictEqual(new Set([terminal, watch, oura, unknown]).size, 4);
  for (const name of ['fedora.tmux', 'fedora.watch', 'import.oura', 'device_9e92ab54']) {
    const label = format.stream(name);
    assert.notStrictEqual(label, name);
    assert.notStrictEqual(label, name.replace(/[._-]+/g, ' '));
  }
  assert.strictEqual(format.streamSays('import.oura').imported, true);
  assert.strictEqual(format.streamSays('import.bluesky.abc123def456').imported, false);
  assert.strictEqual(format.stream('import.bluesky.abc123def456'), format.stream('import.bluesky.999888777666'));
  assert.strictEqual(format.stream('import.bluesky.abc123def456'), 'Bluesky');
  // Each imported chat has a stream of its own and says which service it is from.
  for (const [chat, service] of [['facebook_messenger', 'Messenger'], ['linkedin_messages', 'LinkedIn']]) {
    const name = `import.${chat}.0123456789ab`;
    assert.ok(format.stream(name).includes(service), format.stream(name));
    assert.strictEqual(format.streamSays(name).imported, true);
    assert.strictEqual(format.stream(name), format.stream(`import.${chat}.ba9876543210`));
    assert.strictEqual(format.stream(`import.${chat}.sam`), unknown);
  }
  assert.strictEqual(format.streamSays('fedora.tmux').imported, false);
});

asyncCase('stream labels: a loaded table wins, and a name it lacks is unknown', async () => {
  const { format, answer } = labelFormat();
  const loading = format.beginStreamLabels();
  answer({ status: 'complete', labels: { macos_screen: 'LABEL-M' }, says: { macos_screen: { what: 'screen', imported: false } } });
  assert.strictEqual(await loading, true);
  assert.strictEqual(format.stream('macos_screen'), 'LABEL-M');
  assert.strictEqual(format.streamSays('macos_screen').what, 'screen');
  assert.strictEqual(format.stream('fedora.tmux'), format.stream('_default'));
  assert.strictEqual(format.streamSays('import.oura').imported, false);
});

asyncCase('stream labels: a failed re-read falls back for the new names only, logged once', async () => {
  const { format, logs, answer, fail } = labelFormat();
  const first = format.beginStreamLabels();
  answer({ status: 'complete', labels: { macos_screen: 'LABEL-M' } });
  await first;
  const unknown = format.stream('_default');
  const tmux = format.noteLiveStream('fedora.tmux');
  const watch = format.noteLiveStream('suze.watch');
  fail();
  await Promise.all([tmux, watch]);
  assert.strictEqual(format.stream('macos_screen'), 'LABEL-M', 'shown labels stay');
  assert.notStrictEqual(format.stream('fedora.tmux'), unknown, 'first new name falls back');
  assert.notStrictEqual(format.stream('suze.watch'), unknown, 'second new name falls back');
  assert.strictEqual(format.needsStreamLabel('fedora.tmux'), false, 'one re-read per name');
  const another = format.noteLiveStream('laptop.tmux');
  fail();
  await another;
  assert.strictEqual(logs.length, 1, 'repeated failures log once');
  // A later read that answers replaces every fallback with what it says.
  const later = format.noteLiveStream('device_new');
  answer({ status: 'complete', labels: { macos_screen: 'LABEL-M', device_new: 'LABEL-N' } });
  await later;
  assert.strictEqual(format.stream('device_new'), 'LABEL-N');
  assert.strictEqual(format.stream('fedora.tmux'), unknown);
});

asyncCase('stream labels: a partial re-read adds new names but never changes a complete table', async () => {
  const { format, logs, warnings, answer } = labelFormat();
  const first = format.beginStreamLabels();
  answer({ status: 'complete', labels: { a: 'LABEL-A' } });
  await first;
  const second = format.noteLiveStream('b');
  answer({ status: 'partial', labels: { a: 'LABEL-A-PARTIAL', b: 'LABEL-B' } });
  await second;
  assert.strictEqual(format.stream('a'), 'LABEL-A');
  assert.strictEqual(format.stream('b'), 'LABEL-B');
  const third = format.noteLiveStream('c');
  answer({ status: 'partial', labels: { a: 'LABEL-A', b: 'LABEL-B' } });
  await third;
  assert.strictEqual(format.stream('c'), format.stream('_default'), 'a name the registry lacks is unknown');
  assert.strictEqual(logs.length, 0, 'a partial table is not an error on the page');
  assert.strictEqual(warnings.length, 1, 'partial is noted once');
});

asyncCase('stream labels: a name met during an earlier read gets a read of its own', async () => {
  const { format, reads, answer } = labelFormat();
  const boot = format.beginStreamLabels();
  const late = format.noteLiveStream('device_new');
  answer({ status: 'complete', labels: { macos_screen: 'LABEL-M' } });
  await boot;
  await settle();
  assert.strictEqual(reads.length, 1, 'the miss starts a fresh read');
  answer({ status: 'complete', labels: { macos_screen: 'LABEL-M', device_new: 'LABEL-N' } });
  await late;
  assert.strictEqual(format.stream('device_new'), 'LABEL-N');
});

asyncCase('stream labels: a read that hangs gives up, and the next stream reads again', async () => {
  const timers = [];
  const { format, reads, logs, warnings, answer } = labelFormat({
    AbortController,
    setTimeout: (fn) => { timers.push(fn); return timers.length; },
    clearTimeout: () => {},
  });
  const hung = format.noteLiveStream('fedora.tmux');
  assert.strictEqual(reads.length, 1);
  timers.shift()();
  await hung;
  reads.shift();
  assert.strictEqual(logs.length, 0, 'a slow read is not an error on the page');
  assert.strictEqual(warnings.length, 1);
  assert.notStrictEqual(format.stream('fedora.tmux'), format.stream('_default'), 'the waiting name falls back');
  const next = format.noteLiveStream('device_new');
  assert.strictEqual(reads.length, 1, 'a later stream starts a new read');
  answer({ status: 'complete', labels: { device_new: 'LABEL-N' } });
  await next;
  assert.strictEqual(format.stream('device_new'), 'LABEL-N');
});

asyncCase('stream labels: a dotted name with an empty side is unknown, as on the journal', async () => {
  const { format, fail } = labelFormat();
  const loading = format.beginStreamLabels();
  fail();
  await loading;
  for (const name of ['a..tmux', 'x.tmux.', '.tmux', 'import.']) {
    assert.strictEqual(format.stream(name), format.stream('_default'), name);
  }
  assert.strictEqual(format.streamSays('import.').imported, false);
});

asyncCase('stream labels: concurrent misses share reads, and a joiner the read lacks reads once more', async () => {
  const { format, reads, answer } = labelFormat();
  const a = format.noteLiveStream('x.tmux');
  const b = format.noteLiveStream('y.tmux');
  const c = format.noteLiveStream('z.tmux');
  assert.strictEqual(reads.length, 1, 'misses share the read in flight');
  answer({ status: 'complete', labels: { 'x.tmux': 'LABEL-X' } });
  await a;
  await settle();
  assert.strictEqual(reads.length, 1, 'the joiners share one follow-up read');
  answer({ status: 'complete', labels: { 'x.tmux': 'LABEL-X', 'y.tmux': 'LABEL-Y' } });
  await Promise.all([b, c]);
  assert.strictEqual(format.stream('x.tmux'), 'LABEL-X');
  assert.strictEqual(format.stream('y.tmux'), 'LABEL-Y');
  assert.strictEqual(format.stream('z.tmux'), format.stream('_default'));
  assert.strictEqual(format.needsStreamLabel('z.tmux'), false);
});

function loopbackApi(responses, { storage = new Map(), storageThrows = false } = {}) {
  const reloads = [];
  const assigned = [];
  const sessionStorage = {
    getItem(key) {
      if (storageThrows) throw new Error('storage blocked');
      return storage.has(key) ? storage.get(key) : null;
    },
    setItem(key, value) {
      if (storageThrows) throw new Error('storage blocked');
      storage.set(key, String(value));
    },
  };
  const location = {
    href: '/app/home/',
    reload: () => reloads.push(true),
  };
  Object.defineProperty(location, 'href', {
    get: () => '/app/home/',
    set: (value) => assigned.push(value),
  });
  const headersOf = (map) => ({
    has: (name) => Object.keys(map).some((key) => key.toLowerCase() === name.toLowerCase()),
    get: (name) => {
      const key = Object.keys(map).find((k) => k.toLowerCase() === name.toLowerCase());
      return key ? map[key] : null;
    },
  });
  const context = {
    window: { location, sessionStorage, addEventListener() {} },
    Date, Number, String, Object, Array, Map, WeakMap, Promise, JSON, Error, URL,
    console: { log() {}, warn() {}, error() {} },
    fetch: () => {
      const next = responses.shift();
      return Promise.resolve({
        status: next.status,
        statusText: '',
        ok: next.status >= 200 && next.status < 300,
        redirected: false,
        url: '',
        headers: headersOf(next.headers || {}),
        text: () => Promise.resolve(next.body || ''),
      });
    },
  };
  journalContext(context);
  vm.runInContext(fs.readFileSync(path.join(crateDir, 'assets/static/api.js'), 'utf8'), context, { filename: 'api.js' });
  return { api: context.window, reloads, assigned, storage };
}

asyncCase('loopback refusal: reloads the current page once, never sends the owner to the root', async () => {
  const refused = { status: 403, headers: { 'X-SPL-Loopback-Refused': 'capability' } };
  const { api, reloads, assigned } = loopbackApi([refused, refused]);
  await assert.rejects(api.apiJson('/app/home/api/pulse'), (error) => error.cause === 'loopback_refused');
  assert.strictEqual(reloads.length, 1, 'first refusal reloads');
  await assert.rejects(api.apiJson('/app/home/api/pulse'), (error) => error.cause === 'loopback_refused');
  assert.strictEqual(reloads.length, 1, 'a second refusal inside the window does not reload again');
  assert.deepStrictEqual(assigned, [], 'never navigates to the root');
});

asyncCase('loopback refusal: an unmarked 403 still takes the sign-in path', async () => {
  const { api, reloads, assigned } = loopbackApi([{ status: 403 }]);
  await assert.rejects(api.apiJson('/app/home/api/pulse'), (error) => error.status === 403 && error.cause !== 'loopback_refused');
  assert.deepStrictEqual(assigned, ['/']);
  assert.strictEqual(reloads.length, 0);
});

asyncCase('loopback refusal: without session storage it never reloads, so it cannot loop', async () => {
  const refused = { status: 403, headers: { 'X-SPL-Loopback-Refused': 'capability' } };
  const { api, reloads } = loopbackApi([refused], { storageThrows: true });
  await assert.rejects(api.apiJson('/app/home/api/pulse'), (error) => error.cause === 'loopback_refused');
  assert.strictEqual(reloads.length, 0);
});

asyncCase('loopback refusal: a stamp older than the window allows one more reload', async () => {
  const refused = { status: 403, headers: { 'X-SPL-Loopback-Refused': 'capability' } };
  const storage = new Map([['solstone.loopbackRefusedReloadAt', String(Date.now() - 60000)]]);
  const { api, reloads } = loopbackApi([refused], { storage });
  await assert.rejects(api.apiJson('/app/home/api/pulse'));
  assert.strictEqual(reloads.length, 1);
});

asyncCase('view readiness reports once per mount, re-arms, and rejects stale reporters', async () => {
  const h = createHarness({boot: true, fetchResponses: {
    '/app/home/workspace': {status: 200, body: '<section></section>'},
  }});
  const mount = () => h.window.mountWorkspaceFragment('/app/home/workspace', {appName: 'home'});
  await mount();
  const old = h.window.createViewReady('home');
  h.window.createViewReady('entities')('content');
  old('empty');
  old('error');
  let marks = h.marks.filter(entry => entry.name === 'view:ready');
  assert.strictEqual(marks.length, 1);
  assert.strictEqual(marks[0].detail.view, 'home');
  assert.strictEqual(marks[0].detail.state, 'empty');
  assert.deepStrictEqual(Object.keys(marks[0].detail).sort(), ['state', 'view']);
  await mount();
  old('content');
  assert.strictEqual(h.marks.filter(entry => entry.name === 'view:ready').length, 1);
  const current = h.window.createViewReady('home');
  assert.doesNotThrow(() => current('loading'));
  assert.strictEqual(h.warnings.length, 1);
  assert.strictEqual(h.marks.filter(entry => entry.name === 'view:ready').length, 1);
  current('content');
  marks = h.marks.filter(entry => entry.name === 'view:ready');
  assert.strictEqual(marks.length, 2);
  assert.strictEqual(marks[1].detail.state, 'content');
});

asyncCase('a redirected fragment is followed as a page, never mounted', async () => {
  const h = createHarness({boot: true, api: true, fetchResponses: {
    '/app/home/workspace': {status: 200, redirected: true, url: 'http://localhost/init', body: '<html><body>setup</body></html>'},
  }});
  const target = h.document.getElementById('main-content');
  const before = target ? target.innerHTML : null;
  await h.window.mountWorkspaceFragment('/app/home/workspace', {appName: 'home'});
  assert.strictEqual(h.window.location.href, 'http://localhost/init');
  if (target) assert.strictEqual(target.innerHTML, before, 'the setup page is not mounted as the view');
  assert.strictEqual(h.marks.filter(entry => entry.name === 'view:ready').length, 0);
});

// A page from an older build asks for a hashed path the upgraded journal no
// longer serves; it reloads once, and a second failure stays on the error state.
const STALE = '/static/0123456789abcdef/app.js';

function staleHarness(storage, staleAnswer = { status: 404 }) {
  const h = createHarness({ boot: true, api: true, sessionStorage: storage, fetchResponses: {
    '/app/home/workspace': { status: 200, body: `<section></section><script src="${STALE}"></script>` },
    ...(staleAnswer ? { [STALE]: staleAnswer } : {}),
  }});
  const create = h.document.createElement.bind(h.document);
  h.document.createElement = (tagName) => {
    const element = create(tagName);
    if (element.tagName === 'SCRIPT') {
      Object.defineProperty(element, 'src', { get() { return this.getAttribute('src') || ''; } });
    }
    return element;
  };
  const mount = async () => {
    const mounted = h.window.mountWorkspaceFragment('/app/home/workspace', { appName: 'home' }).catch(() => {});
    await settle();
    // The journal is asked for a failed script a second time, by a new element.
    for (let ask = 0; ask < 2; ask += 1) {
      const script = h.document.getElementById('main-content').querySelector('script');
      assert.ok(script && script.src === STALE, 'the hashed view script is inserted');
      script.dispatchEvent({ type: 'error' });
    }
    await mounted;
    for (let i = 0; i < 5; i += 1) await settle();
  };
  return { h, mount };
}

asyncCase('stale build asset: one reload, then the view error state, never a loop', async () => {
  const storage = mapStorage();
  const { h, mount } = staleHarness(storage);
  await mount();
  assert.strictEqual(h.window.location.reloads, 1, 'the first failure reloads');
  assert.ok(storage.values.has('solstone.staleAssetReloadAt'));
  const errorsBefore = h.surfaceCalls.filter((call) => call.kind === 'error').length;
  await mount();
  assert.strictEqual(h.window.location.reloads, 1, 'a second failure inside the window does not reload');
  assert.strictEqual(
    h.surfaceCalls.filter((call) => call.kind === 'error').length, errorsBefore + 1,
    'the second failure shows the view error state',
  );
  const ready = h.marks.filter((entry) => entry.name === 'view:ready');
  assert.strictEqual(ready[ready.length - 1].detail.state, 'error');
});

asyncCase('stale build asset: without session storage it never reloads', async () => {
  const throwing = {
    getItem() { throw new Error('blocked'); },
    setItem() { throw new Error('blocked'); },
    removeItem() { throw new Error('blocked'); },
  };
  const { h, mount } = staleHarness(throwing);
  await mount();
  assert.strictEqual(h.window.location.reloads, 0);
  assert.strictEqual(h.surfaceCalls.filter((call) => call.kind === 'error').length, 1);
});

asyncCase('stale build asset: a journal that does not answer is waited for, not reloaded', async () => {
  for (const answer of [null, { status: 200 }, { status: 502 }]) {
    const { h, mount } = staleHarness(mapStorage(), answer);
    await mount();
    assert.strictEqual(h.window.location.reloads, 0, JSON.stringify(answer));
    assert.strictEqual(h.surfaceCalls.filter((call) => call.kind === 'error').length, 1);
  }
});

asyncCase('stale build asset: only this origin\'s hashed scripts and styles reload', async () => {
  const leaflet = 'http://localhost/static/vendor/leaflet/0123456789abcdef/leaflet.css';
  const home = 'http://localhost/app/home/static/0123456789abcdef/home.js';
  const mark = 'http://localhost/static/0123456789abcdef/sol-status/mark-offline.svg';
  const h = createHarness({ api: true, sessionStorage: mapStorage(), fetchResponses: {
    [leaflet]: { status: 404 }, [home]: { status: 404 }, [mark]: { status: 404 },
  }});
  for (const url of [
    '/static/app.js',
    '/app/home/static/home.js',
    '/static/0123456789ABCDEF/app.js',
    'https://elsewhere.example/static/0123456789abcdef/app.js',
  ]) {
    assert.strictEqual(await h.window.recoverFromStaleAsset(url), false, url);
  }
  h.window.dispatchEvent({ type: 'error', target: { tagName: 'IMG', src: mark } });
  await settle();
  assert.strictEqual(h.window.location.reloads, 0, 'a missing picture never reloads');
  assert.ok(!h.fetchCalls.includes(mark), 'nor asks about it');
  h.window.dispatchEvent({ type: 'error', target: { tagName: 'LINK', href: leaflet } });
  await settle(); await settle();
  assert.strictEqual(h.window.location.reloads, 1, 'a hashed stylesheet the journal no longer has reloads');
  h.window.dispatchEvent({ type: 'error', target: { tagName: 'SCRIPT', src: home } });
  await settle(); await settle();
  assert.strictEqual(h.window.location.reloads, 1, 'once per window');
});

function mapStorage(seed = {}) {
  const values = new Map(Object.entries(seed));
  return {
    values,
    getItem: (key) => (values.has(key) ? values.get(key) : null),
    setItem: (key, value) => values.set(key, String(value)),
    removeItem: (key) => values.delete(key),
  };
}

testCase('notification text stays out of persistent web storage', () => {
  const localStorage = mapStorage({
    'solstone:notification_history': JSON.stringify([{ title: 'old', message: 'old' }]),
    'solstone:quiet_notifs': JSON.stringify([{ id: 1, source: 'old', message: 'old' }]),
    'unrelated': 'kept',
  });
  const sessionStorage = mapStorage({
    'solstone:notification_history': JSON.stringify([{ title: 'earlier this session', message: 'm' }]),
  });
  const harness = createHarness({ localStorage, sessionStorage });
  assert.strictEqual(localStorage.values.has('solstone:notification_history'), false, 'old history removed');
  assert.strictEqual(localStorage.values.has('solstone:quiet_notifs'), false, 'old quiet notices removed');
  assert.strictEqual(localStorage.values.get('unrelated'), 'kept', 'other keys untouched');
  const notifications = harness.window.AppServices.notifications;
  assert.strictEqual(notifications.getHistory().length, 1, 'history carries over within the session');
  notifications._addToHistory({ app: 'home', title: 'new', message: 'n', timestamp: 1 });
  assert.strictEqual(JSON.parse(sessionStorage.values.get('solstone:notification_history')).length, 2);
  assert.strictEqual(localStorage.values.has('solstone:notification_history'), false, 'never written back');
  harness.window.AppServices.quietNotifs.add({ source: 'home', message: 'q' });
  assert.strictEqual(JSON.parse(sessionStorage.values.get('solstone:quiet_notifs')).length, 1);
  assert.strictEqual(localStorage.values.has('solstone:quiet_notifs'), false);
});

testCase('notification storage that throws leaves the shell starting', () => {
  const throwing = {
    getItem() { throw new Error('blocked'); },
    setItem() { throw new Error('blocked'); },
    removeItem() { throw new Error('blocked'); },
  };
  const harness = createHarness({ localStorage: throwing, sessionStorage: throwing });
  const notifications = harness.window.AppServices.notifications;
  assert.strictEqual(notifications.getHistory().length, 0);
  notifications._addToHistory({ app: 'home', title: 't', message: 'm', timestamp: 1 });
  assert.strictEqual(notifications.getHistory().length, 1, 'kept in memory');
});

function srcReadable(h) {
  const create = h.document.createElement.bind(h.document);
  h.created = [];
  h.document.createElement = (tagName) => {
    const element = create(tagName);
    if (element.tagName === 'SCRIPT') {
      Object.defineProperty(element, 'src', { get() { return this.getAttribute('src') || ''; } });
      h.created.push(element);
    }
    return element;
  };
  return h;
}

// The scripts the mount has actually inserted: only those listen for `load`.
function inserted(h) {
  return h.created.filter((script) => script.listeners.load);
}

function headLinks(h, rel) {
  return h.document.head.querySelectorAll('link').filter((link) => link.getAttribute('rel') === rel);
}

const threeScripts = '<script src="/a.js"></script><script src="/b.js"></script><script src="/c.js"></script>';

asyncCase('a view\'s scripts download together and run one at a time, in order', async () => {
  const h = srcReadable(createHarness({ boot: true, fetchResponses: {
    '/app/home/workspace': { status: 200, body: threeScripts },
  }}));
  let finished = false;
  const mounted = h.window.mountWorkspaceFragment('/app/home/workspace', { appName: 'home' })
    .then(() => { finished = true; });
  await settle();
  assert.deepStrictEqual(
    headLinks(h, 'preload').map((link) => [link.getAttribute('as'), link.getAttribute('href')]),
    [['script', '/a.js'], ['script', '/b.js'], ['script', '/c.js']],
    'all three start downloading at once',
  );
  assert.deepStrictEqual(inserted(h).map((s) => s.src), ['/a.js'], 'the second waits for the first');
  inserted(h)[0].dispatchEvent({ type: 'load' });
  await settle();
  assert.deepStrictEqual(inserted(h).map((s) => s.src), ['/a.js', '/b.js']);
  assert.strictEqual(finished, false);
  inserted(h)[1].dispatchEvent({ type: 'load' });
  await settle();
  assert.deepStrictEqual(inserted(h).map((s) => s.src), ['/a.js', '/b.js', '/c.js']);
  inserted(h)[2].dispatchEvent({ type: 'load' });
  await mounted;
  assert.strictEqual(headLinks(h, 'preload').length, 0, 'no preload outlives the mount');
});

asyncCase('one failing script rejects the mount and nothing after it runs', async () => {
  const h = srcReadable(createHarness({ boot: true, api: true, fetchResponses: {
    '/app/home/workspace': { status: 200, body: threeScripts },
  }}));
  const stale = [];
  h.window.recoverFromStaleAsset = (url) => { stale.push(url); };
  const mounted = h.window.mountWorkspaceFragment('/app/home/workspace', { appName: 'home' });
  await settle();
  inserted(h)[0].dispatchEvent({ type: 'load' });
  await settle();
  inserted(h)[1].dispatchEvent({ type: 'error' });
  assert.deepStrictEqual(stale, [], 'an earlier preload can be what failed, so the script is asked for again');
  inserted(h)[2].dispatchEvent({ type: 'error' });
  await assert.rejects(mounted, /Failed to load script \/b\.js/);
  assert.deepStrictEqual(inserted(h).map((s) => s.src), ['/a.js', '/b.js', '/b.js'], 'the third never runs');
  assert.deepStrictEqual(stale, ['/b.js'], 'the failure goes through stale-asset recovery');
  assert.strictEqual(h.surfaceCalls.filter((call) => call.kind === 'error').length, 1, 'the error state shows');
  assert.strictEqual(headLinks(h, 'preload').length, 0, 'a failed chain leaves no preloads');
  const ready = h.marks.filter((entry) => entry.name === 'view:ready');
  assert.strictEqual(ready[ready.length - 1].detail.state, 'error');
});

asyncCase('a script that is back loads in one try, though its preload had failed', async () => {
  const h = srcReadable(createHarness({ boot: true, api: true, fetchResponses: {
    '/app/home/workspace': { status: 200, body: threeScripts },
  }}));
  const stale = [];
  h.window.recoverFromStaleAsset = (url) => { stale.push(url); };
  const mounted = h.window.mountWorkspaceFragment('/app/home/workspace', { appName: 'home' });
  for (const type of ['error', 'load', 'error', 'load', 'error', 'load']) {
    await settle();
    inserted(h).at(-1).dispatchEvent({ type });
  }
  await mounted;
  assert.deepStrictEqual(inserted(h).map((s) => s.src), ['/a.js', '/a.js', '/b.js', '/b.js', '/c.js', '/c.js']);
  assert.deepStrictEqual(stale, []);
  assert.strictEqual(h.surfaceCalls.filter((call) => call.kind === 'error').length, 0);
});

asyncCase('a first view whose script gets no answer shows its error and stays, on or off the view contract', async () => {
  for (const contract of [false, true]) {
    const h = srcReadable(createHarness({ boot: true, api: true, fetchResponses: {
      '/app/home/workspace': { status: 200, body: threeScripts },
    }}));
    if (contract) h.window.__SOL_ENTRY_TABLE__ = { views: { home: { contract: true, scripts: [], styles: [], reads: [] } } };
    // The link died with the page half open, so nothing says the file is gone.
    h.window.recoverFromStaleAsset = () => {};
    const reloads = [];
    h.window.reloadOnce = (key) => { reloads.push(key); return true; };
    const mounted = h.window.mountWorkspaceFragment('/app/home/workspace', { appName: 'home' });
    const refused = assert.rejects(mounted, /Failed to load script \/a\.js/);
    await settle();
    // The first element can have an earlier preload's failure, so it is asked for twice.
    for (let tries = 0; tries < 2; tries += 1) {
      h.document.querySelectorAll('script').filter((node) => node.src === '/a.js').at(-1).dispatchEvent({ type: 'error' });
      await settle();
    }
    await refused;
    assert.deepStrictEqual(reloads, [], `contract ${contract}: a reload would find nothing there`);
    assert.strictEqual(h.surfaceCalls.filter((call) => call.kind === 'error').length, 1, `contract ${contract}: the error state shows`);
  }
});

asyncCase('a view\'s stylesheet is in place before its markup shows, once', async () => {
  const fragment = '<link rel="stylesheet" href="/x.css"><section id="view"></section>';
  const h = createHarness({ boot: true, fetchResponses: {
    '/app/home/workspace': { status: 200, body: fragment },
  }});
  const target = h.document.getElementById('main-content');
  const mount = () => h.window.mountWorkspaceFragment('/app/home/workspace', { appName: 'home' });
  const first = mount();
  await settle();
  assert.strictEqual(headLinks(h, 'stylesheet').length, 1);
  assert.strictEqual(target.querySelector('#view'), null, 'the markup waits for its stylesheet');
  headLinks(h, 'stylesheet')[0].dispatchEvent({ type: 'load' });
  await first;
  assert.ok(target.querySelector('#view'), 'then the markup shows');
  assert.strictEqual(target.querySelectorAll('link').length, 0, 'the head holds the one copy');
  await mount();
  assert.strictEqual(headLinks(h, 'stylesheet').length, 1, 'a remount reuses it');
});

asyncCase('a failed view stylesheet does not stop the view', async () => {
  const h = createHarness({ boot: true, fetchResponses: {
    '/app/home/workspace': { status: 200, body: '<link rel="stylesheet" href="/x.css"><section id="view"></section>' },
  }});
  const mounted = h.window.mountWorkspaceFragment('/app/home/workspace', { appName: 'home' });
  await settle();
  headLinks(h, 'stylesheet')[0].dispatchEvent({ type: 'error' });
  await mounted;
  assert.ok(h.document.getElementById('main-content').querySelector('#view'));
  assert.strictEqual(headLinks(h, 'stylesheet').length, 0, 'the failed sheet is gone');
  const retried = h.window.mountWorkspaceFragment('/app/home/workspace', { appName: 'home' });
  await settle();
  assert.strictEqual(headLinks(h, 'stylesheet').length, 1, 'a retry asks for it again');
  headLinks(h, 'stylesheet')[0].dispatchEvent({ type: 'load' });
  await retried;
});

asyncCase('date view code comes into the cache once, after a view is ready', async () => {
  const timers = [];
  const h = createHarness({
    boot: true,
    setTimeout: (fn) => { timers.push(fn); return timers.length; },
    fetchResponses: { '/app/home/workspace': { status: 200, body: '<section id="view"></section>' } },
  });
  h.window.__SOL_ENTRY_TABLE__ = {
    dateViewCode: ['/static/date-nav.css', '/static/date-nav.js', '/static/day-grid.css', '/static/day-grid.js'],
  };
  const dateCode = () => h.fetchCalls.filter((url) => /\/(date-nav|day-grid)\.(js|css)$/.test(url));
  const runTimers = () => timers.splice(0).forEach((fn) => fn());
  const mount = () => h.window.mountWorkspaceFragment('/app/home/workspace', { appName: 'home' });
  await mount();
  runTimers();
  assert.deepStrictEqual(dateCode(), [], 'nothing before the view is ready');
  h.window.createViewReady('home')('error');
  runTimers();
  assert.deepStrictEqual(dateCode(), [], 'a view that failed asks for nothing more');
  await mount();
  h.window.createViewReady('home')('content');
  assert.deepStrictEqual(dateCode(), [], 'readiness waits for a quiet moment');
  runTimers();
  assert.deepStrictEqual(dateCode(), [
    '/static/date-nav.css', '/static/date-nav.js', '/static/day-grid.css', '/static/day-grid.js',
  ]);
  await mount();
  h.window.createViewReady('home')('content');
  runTimers();
  assert.strictEqual(dateCode().length, 4, 'once for the page');
  await settle();
});

const homeScriptTags = (() => {
  const html = fs.readFileSync(path.resolve(crateDir, '..', 'solstone-core-home-web', 'assets', 'workspace.html'), 'utf8');
  return (html.match(/<script\b[^>]*\bsrc=[^>]*><\/script>/g) || []).join('');
})();

for (const [pathname, expected] of [
  ['/app/home/', []],
  ['/app/home/week/202611W2', ['/app/home/static/week.js']],
  ['/app/home/weeks/20261228', ['/app/home/static/week.js']],
  ['/app/home/originals/', ['/app/home/static/removals.js']],
]) {
  asyncCase('home at ' + pathname + ' loads only its own route\'s scripts', async () => {
    const h = srcReadable(createHarness({ boot: true, pathname, fetchResponses: {
      '/app/home/workspace': { status: 200, body: homeScriptTags },
    }}));
    const mounted = h.window.mountWorkspaceFragment('/app/home/workspace', { appName: 'home' });
    await settle();
    const hrefs = headLinks(h, 'preload').map((link) => link.getAttribute('href'));
    assert.deepStrictEqual(
      hrefs.filter((href) => href === '/app/home/static/week.js' || href === '/app/home/static/removals.js'),
      expected,
    );
    assert.ok(hrefs.includes('/app/home/static/home.js'), 'home.js loads on every route');
    for (let index = 0; index < 8 && inserted(h).length > index; index += 1) {
      inserted(h)[index].dispatchEvent({ type: 'load' });
      await settle();
    }
    await mounted;
    const ran = inserted(h).map((script) => script.src)
      .filter((src) => src === '/app/home/static/week.js' || src === '/app/home/static/removals.js');
    assert.deepStrictEqual(ran, expected, 'a script for another route never runs');
  });
}

asyncCase('the status pane adopts the workspace already on the page when its script arrives', async () => {
  const harness = createHarness({});
  const pane = harness.document.getElementById('status-pane');
  pane.hidden = true;
  harness.window.setInterval = () => 0;
  harness.context.setTimeout = () => 0;
  await harness.window.mountWorkspaceFragment('/app/health/workspace', {
    appName: 'health',
    fragmentText: '<section id="healthSystemDetails"></section>',
  });
  assert.strictEqual(pane.parentElement, harness.document.body);
  assert.strictEqual(pane.hidden, true);

  vm.runInContext(
    fs.readFileSync(path.join(crateDir, 'assets/static/status_pane.js'), 'utf8'),
    harness.context,
    { filename: 'status_pane.js' },
  );
  assert.strictEqual(pane.parentElement, harness.document.getElementById('healthSystemDetails'));
  assert.strictEqual(pane.hidden, false);

  pane.hidden = true;
  harness.document.body.appendChild(pane);
  await harness.window.mountWorkspaceFragment('/app/home/workspace', {
    appName: 'home',
    fragmentText: '<section id="home-root"></section>',
  });
  assert.strictEqual(pane.parentElement, harness.document.body);
  assert.strictEqual(pane.hidden, true);

  await harness.window.mountWorkspaceFragment('/app/health/workspace', {
    appName: 'health',
    fragmentText: '<section id="healthSystemDetails"></section>',
  });
  assert.strictEqual(pane.parentElement.id, 'healthSystemDetails');
  assert.strictEqual(pane.hidden, false);
});

asyncCase('leaving status gives the shell its block back, version included, and the next visit gets both again', async () => {
  const needsYou = { version: { current: '2.0.1', latest: '2.0.2', availability: 'available' } };
  const harness = createHarness({ fetchResponses: { '/api/system/status': { status: 200, body: JSON.stringify(needsYou) } } });
  const { document } = harness;
  const pane = document.getElementById('status-pane');
  const version = document.createElement('div');
  version.id = 'version-section';
  const after = document.createElement('div');
  const history = document.createElement('a');
  history.id = 'notice-history-link';
  after.appendChild(history);
  pane.appendChild(version);
  pane.appendChild(after);
  const clocks = new Set();
  harness.window.setInterval = (fn, ms) => { if (ms === 1000) clocks.add(fn); return fn; };
  harness.window.clearInterval = (fn) => clocks.delete(fn);
  harness.context.setTimeout = () => 0;
  const settle = () => new Promise((resolve) => setImmediate(resolve));
  const visit = async () => {
    await harness.window.mountWorkspaceFragment('/app/health/workspace', {
      appName: 'health',
      fragmentText: '<section id="healthVersionNotice" hidden></section><section id="healthSystemDetails"></section>',
    });
    await settle();
  };
  await visit();
  vm.runInContext(fs.readFileSync(path.join(crateDir, 'assets/static/status_pane.js'), 'utf8'), harness.context, { filename: 'status_pane.js' });
  await settle();
  for (let pass = 0; pass < 2; pass += 1) {
    if (pass) await visit();
    assert.strictEqual(pane.parentElement.id, 'healthSystemDetails');
    assert.strictEqual(pane.hidden, false);
    assert.strictEqual(version.parentElement.id, 'healthVersionNotice');
    assert.strictEqual(clocks.size, 1);
    document.dispatchEvent({ type: 'health:leaving' });
    assert.strictEqual(clocks.size, 0, 'and its clock stops');
    assert.strictEqual(pane.parentElement, document.body);
    assert.strictEqual(pane.hidden, true);
    assert.strictEqual(version.parentElement, pane);
  }
});

asyncCase('a version the owner can act on shows outside the closed technical details, and goes back when it is settled', async () => {
  const answer = {};
  const fetchResponses = { '/api/system/status': { status: 200, body: '' } };
  const harness = createHarness({ fetchResponses });
  const { document } = harness;
  const pane = document.getElementById('status-pane');
  const add = (id, parent) => {
    const element = document.createElement('div');
    element.id = id;
    parent.appendChild(element);
    return element;
  };
  const section = add('version-section', pane);
  const box = add('automatic-update-text', section);
  Object.defineProperty(box, 'childNodes', { get: () => box.children });
  const door = document.createElement('div');
  pane.appendChild(door);
  add('notice-history-link', door);
  const polls = [];
  harness.window.setInterval = (fn, ms) => { if (ms === 60000) polls.push(fn); return 0; };
  harness.context.setTimeout = () => 0;
  await harness.window.mountWorkspaceFragment('/app/health/workspace', {
    appName: 'health',
    fragmentText: '<section id="healthVersionNotice" hidden></section><section id="healthSystemDetails"></section>',
  });
  const reads = async (version, security = {}) => {
    fetchResponses['/api/system/status'].body = JSON.stringify({ ok: true, capture: { status: 'active', clients: [] }, version, security });
    if (!answer.loaded) {
      answer.loaded = true;
      vm.runInContext(fs.readFileSync(path.join(crateDir, 'assets/static/status_pane.js'), 'utf8'), harness.context, { filename: 'status_pane.js' });
    } else polls[0]();
    for (let turn = 0; turn < 6; turn += 1) await new Promise((resolve) => setImmediate(resolve));
  };
  const settled = { current: '2.0.0', availability: 'not_available' };
  const notice = document.getElementById('healthVersionNotice');
  const outside = (label) => {
    assert.strictEqual(section.parentElement, notice, label);
    assert.strictEqual(notice.hidden, false, label);
  };
  const inside = (label) => {
    assert.strictEqual(section.parentElement, pane, label);
    assert.ok(pane.children.indexOf(section) < pane.children.indexOf(door), `${label}: in its own place`);
    assert.strictEqual(notice.hidden, true, label);
  };
  await reads(settled);
  inside('up to date');
  for (const [label, version, security] of [
    ['an update', { current: '2.0.0', availability: 'available', latest: '2.1.0' }],
    ['a security flag', settled, { flags: [{ subject: 'journal' }] }],
    ['the question about automatic updates', { ...settled, automatic: { eligible: true, choice: 'unasked' } }],
  ]) {
    await reads(version, security);
    outside(label);
    await reads(settled);
    inside(`after ${label}`);
  }
  const mixed = { ...settled, automatic: { eligible: false, choice: 'on', paused: true } };
  await reads({ ...settled, automatic: { ...mixed.automatic, eligible: true } });
  outside('paused automatic updates');
  assert.strictEqual(box.querySelectorAll('button').length, 1);
  await reads(mixed);
  inside('the install can no longer update itself');
  assert.strictEqual(box.querySelectorAll('button').length, 0);
  await reads({ ...mixed, availability: 'available', latest: '2.1.0' });
  outside('manual update available');
  assert.strictEqual(box.querySelectorAll('button').length, 0);
  await reads(mixed, { state: 'unconfirmed' });
  outside('security still needs attention');
  assert.strictEqual(box.querySelectorAll('button').length, 0);
  const text = add('version-text', section);
  await reads(settled);
  const current = text.textContent;
  assert.ok(current);
  await reads({ ...settled, automatic: { eligible: true, choice: 'on' } });
  assert.notStrictEqual(text.textContent, current);
  await reads({ ...settled, automatic: { eligible: false, choice: 'on' } });
  assert.strictEqual(text.textContent, current);
  await reads({ current: '2.0.0', availability: 'unknown' });
  inside('nothing to act on');
  await reads({ current: '2.0.0', availability: 'unknown' }, { state: 'unconfirmed' });
  outside("a security check that couldn't finish");
});

asyncCase('a link to the version lands above the fold once the first status read says it is there', async () => {
  const needsYou = { ok: true, capture: { status: 'active', clients: [] }, version: { current: '2.0.0' }, security: { state: 'unconfirmed' } };
  // `early`: health had read everything before the pane's own script came.
  for (const [status, body, landing, early] of [[200, needsYou, 'healthVersionNotice'], [200, { ...needsYou, security: {} }, 'healthSystemDetails'],
    [500, {}, 'healthSystemDetails'], [200, needsYou, 'healthVersionNotice', true]]) {
    const harness = createHarness({ fetchResponses: { '/api/system/status': { status, body: JSON.stringify(body) } } });
    const { document } = harness;
    const pane = document.getElementById('status-pane');
    for (const [id, parent] of [['version-section', pane], ['door', pane], ['notice-history-link', 'door']]) {
      const element = document.createElement('div');
      element.id = id;
      (parent === 'door' ? document.getElementById('door') : parent).appendChild(element);
    }
    harness.window.setInterval = () => 0;
    harness.context.setTimeout = () => 0;
    harness.window.location.hash = '#healthSystemDetails';
    await harness.window.mountWorkspaceFragment('/app/health/workspace', {
      appName: 'health',
      fragmentText: '<section id="healthVersionNotice" hidden></section><section id="healthSystemDetails"></section>',
    });
    const landed = [];
    let placed = 0;
    for (const id of ['healthVersionNotice', 'healthSystemDetails']) {
      const element = document.getElementById(id);
      element.getBoundingClientRect = () => ({ top: 0 });
      element.scrollIntoView = () => landed.push(id);
    }
    document.addEventListener('health:version-placed', () => { placed += 1; });
    if (early) document.getElementById('healthSystemDetails').dataset.read = 'true';
    vm.runInContext(fs.readFileSync(path.join(crateDir, 'assets/static/status_pane.js'), 'utf8'), harness.context, { filename: 'status_pane.js' });
    if (!early) document.dispatchEvent({ type: 'health:initial-ready' });
    assert.deepStrictEqual([landed, placed], [[], 0], 'it waits for the read');
    for (let turn = 0; turn < 6; turn += 1) await new Promise((resolve) => setImmediate(resolve));
    assert.deepStrictEqual([landed, placed], [[landing], 1], `${status} ${landing}`);
  }
});

asyncCase('an empty notification block stays compact unless settings linked to it', async () => {
  const quiet = [];
  const harness = createHarness({ fetchResponses: {
    '/api/notifications?limit=1': { status: 200, body: JSON.stringify({ unread_total: 2 }) },
  } });
  const { document } = harness;
  const pane = document.getElementById('status-pane');
  const parts = {};
  for (const id of ['notice-history-count', 'quiet-notifs-section', 'quiet-notifs-heading', 'quiet-notifs-list', 'recent-notifs-heading', 'notification-history']) {
    parts[id] = document.createElement('div');
    parts[id].id = id;
    pane.appendChild(parts[id]);
  }
  let landings = 0;
  parts['quiet-notifs-section'].getBoundingClientRect = () => ({ top: 0, height: 0 });
  parts['quiet-notifs-section'].scrollIntoView = () => { landings += 1; };
  harness.window.setInterval = () => 0;
  harness.context.setTimeout = () => 0;
  Object.assign(harness.window.AppServices, {
    quietNotifs: { getAll: () => quiet, unviewedCount: () => 0 },
    notifications: { getHistory: () => [], _getRelativeTime: () => '', _resolveIcon: () => '' },
  });
  const mount = () => harness.window.mountWorkspaceFragment('/app/health/workspace', {
    appName: 'health', fragmentText: '<section id="healthSystemDetails"></section>',
  });
  await mount();
  vm.runInContext(fs.readFileSync(path.join(crateDir, 'assets/static/status_pane.js'), 'utf8'), harness.context, { filename: 'status_pane.js' });
  const settle = () => new Promise((resolve) => setImmediate(resolve));
  await settle();
  const count = harness.window.JournalI18n.render('journal.window.notifications.door.count', [['count', 2]]);
  assert.strictEqual(parts['notice-history-count'].textContent, count);
  assert.strictEqual(parts['quiet-notifs-heading'].hidden, true);
  assert.strictEqual(parts['recent-notifs-heading'].hidden, true);
  assert.notStrictEqual(parts['quiet-notifs-section'].style.display, 'none', 'settings still links to it');
  harness.window.location.hash = '#quiet-notifs-section';
  for (let pass = 0; pass < 2; pass += 1) {
    parts['quiet-notifs-list'].replaceChildren();
    await mount();
    await settle();
    assert.strictEqual(parts['notice-history-count'].textContent, count);
    assert.strictEqual(parts['quiet-notifs-heading'].hidden, false);
    assert.strictEqual(parts['quiet-notifs-list'].firstElementChild.textContent,
      harness.window.JournalI18n.render('journal.window.shared.status.pane.visible.text.no.notifications.held.back'));
  }
  assert.strictEqual(landings, 1, 'land once even when the pane missed the initial health event');
  harness.window.location.hash = '';
  quiet.push({ id: 1, ts: 1, source: 'importer', message: 'an invented error' });
  await mount();
  assert.strictEqual(parts['quiet-notifs-heading'].hidden, false);
});

asyncCase('a connection is announced once even while device information changes', async () => {
  const harness = createHarness({
    fetchResponses: {
      '/api/system/status': {
        status: 200,
        body: JSON.stringify({ capture: { status: 'active', clients: [] }, version: { current: '2.0.0' }, ok: true }),
      },
      '/api/shell/badges': {
        status: 200,
        body: JSON.stringify({ home: { issues: 2, severity: 'red' }, curation: 4, import: 1 }),
      },
    },
  });
  harness.window.solShellData = harness.shell;
  renderChrome(harness, 'home');
  harness.window.EventSource = class EventSource {
    constructor() {
      this.listeners = {};
      setImmediate(() => {
        if (this.onopen) this.onopen();
        for (const listener of this.listeners.continuity || []) {
          listener({ data: JSON.stringify({ state: 'connected' }) });
        }
      });
    }
    addEventListener(type, listener) {
      (this.listeners[type] ||= []).push(listener);
    }
    close() {}
  };
  harness.context.EventSource = harness.window.EventSource;
  harness.window.setInterval = () => 0;

  vm.runInContext(
    fs.readFileSync(path.join(crateDir, 'assets/static/websocket.js'), 'utf8'),
    harness.context,
    { filename: 'websocket.js' },
  );
  vm.runInContext(
    fs.readFileSync(path.join(crateDir, 'assets/static/status_pane.js'), 'utf8'),
    harness.context,
    { filename: 'status_pane.js' },
  );

  await new Promise((resolve) => setTimeout(resolve, 30));

  assert.strictEqual(harness.document.getElementById('status-instrument'), null);
  const live = harness.document.getElementById('status-live-region');
  const connected = harness.window.JournalI18n.render('journal.window.shared.websocket.message.live.updates.connected');
  assert.strictEqual(live.textContent, connected);
  let announced = 0;
  Object.defineProperty(live, 'textContent', { get: () => connected, set: () => { announced++; } });
  harness.window.refreshStatusLabel();
  harness.window.refreshStatusLabel();
  assert.strictEqual(announced, 0);

  assert.strictEqual(harness.chrome.getBadge('home')?.count, 2);
  assert.strictEqual(harness.chrome.getBadge('home')?.tone, 'danger');
  assert.strictEqual(harness.chrome.getBadge('curation')?.count, 4);
  assert.strictEqual(harness.chrome.getBadge('curation')?.tone, 'neutral');
  assert.strictEqual(harness.chrome.getBadge('import')?.count, 1);
  assert.strictEqual(harness.chrome.getBadge('import')?.tone, 'review');
  assert.strictEqual(harness.window.solShellBadges?.curation, 4);

  // Home live badge delta merges additively with server badges and clears cleanly on null.
  harness.chrome.setHomeBadgeDelta({ issues: 1, severity: 'amber', uncertain: false });
  assert.strictEqual(harness.chrome.getBadge('home')?.count, 3);
  assert.strictEqual(harness.chrome.getBadge('home')?.tone, 'danger');
  harness.chrome.setHomeBadgeDelta(null);
  assert.strictEqual(harness.chrome.getBadge('home')?.count, 2);
});

asyncCase('a press in the status pane whose reply is lost isn\'t called a failure', async () => {
  const unconfirmed = 'journal.window.shared.write.unconfirmed';
  const failed = 'journal.window.shared.status.pane.post.failed';
  const lost = (more) => Object.assign(new TypeError('The reply was lost'), more);
  for (const [answer, expected] of [
    [lost({}), unconfirmed],
    [lost({ status: 500 }), unconfirmed],
    [lost({ status: 500, explained: true, serverMessage: 'the journal said why' }), null],
    [lost({ status: 404 }), failed],
    [lost({ outcome: 'not_sent' }), failed],
  ]) {
    const harness = createHarness({
      fetchResponses: {
        '/api/system/status': {
          status: 200,
          body: JSON.stringify({ capture: { status: 'active', clients: [] }, version: { current: '2.0.0', automatic: { eligible: true, choice: 'unasked' } }, ok: true }),
        },
        '/api/shell/badges': { status: 200, body: '{}' },
      },
    });
    const box = harness.document.createElement('div');
    box.id = 'automatic-update-text';
    Object.defineProperty(box, 'childNodes', { get: () => box.children });
    harness.document.body.appendChild(box);
    const sent = [];
    harness.window.setInterval = () => 0;
    await harness.window.mountWorkspaceFragment('/app/health/workspace', {
      appName: 'health',
      fragmentText: '<section id="healthSystemDetails"></section>',
    });
    vm.runInContext(fs.readFileSync(path.join(crateDir, 'assets/static/status_pane.js'), 'utf8'), harness.context, { filename: 'status_pane.js' });
    await settle();
    const { apiJson } = harness.window;
    harness.window.apiJson = (url, options) => {
      if (!options?.method) return apiJson(url, options);
      sent.push([url, options.method, options.body]);
      return Promise.reject(answer);
    };
    box.querySelector('button').dispatchEvent({ type: 'click' });
    await settle();
    assert.deepStrictEqual(sent, [['/api/system/updates/automatic', 'POST', '{"on":true}']]);
    const line = Array.from(box.children).at(-1);
    assert.strictEqual(line.dataset.pressFailure, '');
    const said = line.textContent;
    assert.strictEqual(said, expected ? harness.window.JournalI18n.render(expected) : 'the journal said why');
  }
});

asyncCase('a press in the status pane whose reply is lost reads whether it was done', async () => {
  for (const [before, button, route, after, done] of [
    [{ choice: 'unasked' }, 0, '/api/system/updates/automatic', { choice: 'on' }, true],
    [{ choice: 'unasked' }, 1, '/api/system/updates/automatic', { choice: 'off' }, true],
    [{ choice: 'unasked' }, 1, '/api/system/updates/automatic', { choice: 'on' }, false],
    [{ choice: 'unasked' }, 0, '/api/system/updates/automatic', { choice: 'unasked' }, false],
    [{ choice: 'on', paused: true }, 0, '/api/system/updates/retry', { choice: 'on', paused: false }, true],
    [{ choice: 'on', paused: true }, 0, '/api/system/updates/retry', { choice: 'on', paused: true }, false],
  ]) {
    const status = { capture: { status: 'active', clients: [] }, version: { current: '2.0.0', automatic: { eligible: true, ...before } }, ok: true };
    const answers = { '/api/system/status': { status: 200, get body() { return JSON.stringify(status); } }, '/api/shell/badges': { status: 200, body: '{}' } };
    const harness = createHarness({ fetchResponses: answers });
    const box = harness.document.createElement('div');
    box.id = 'automatic-update-text';
    Object.defineProperty(box, 'childNodes', { get: () => box.children });
    harness.document.body.appendChild(box);
    harness.window.setInterval = () => 0;
    await harness.window.mountWorkspaceFragment('/app/health/workspace', {
      appName: 'health',
      fragmentText: '<section id="healthSystemDetails"></section>',
    });
    vm.runInContext(fs.readFileSync(path.join(crateDir, 'assets/static/status_pane.js'), 'utf8'), harness.context, { filename: 'status_pane.js' });
    await settle();
    const sent = [];
    harness.window.apiJson = (url, options) => {
      if (!options?.method) return Promise.resolve(structuredClone(status));
      sent.push(url);
      Object.assign(status.version.automatic, after);
      return Promise.reject(new TypeError('The reply was lost'));
    };
    box.querySelectorAll('button')[button].dispatchEvent({ type: 'click' });
    for (let i = 0; i < 6; i += 1) await settle();
    const what = JSON.stringify([before, button, after]);
    assert.deepStrictEqual(sent, [route], what);
    assert.strictEqual(box.children.some((line) => line.dataset.pressFailure === ''), !done, what);
  }
});

asyncCase('websocket recovery live announcement is not overwritten by status_pane updating status-live-region', async () => {
  const harness = createHarness({
    fetchResponses: {
      '/api/system/status': {
        status: 200,
        body: JSON.stringify({ capture: { status: 'active', clients: [] }, version: { current: '2.0.0' }, ok: true }),
      },
      '/api/system/about': { status: 200, body: '{}' },
      '/api/shell/badges': {
        status: 200,
        body: JSON.stringify({ home: { issues: 0, severity: null }, curation: 0, import: 0 }),
      },
    },
  });
  harness.window.solShellData = harness.shell;
  renderChrome(harness, 'home');
  const sources = [];
  harness.window.EventSource = class EventSource {
    constructor() {
      this.readyState = 0;
      this.listeners = {};
      sources.push(this);
      if (sources.length === 1) {
        setImmediate(() => {
          this.readyState = 1;
          if (this.onopen) this.onopen();
          for (const listener of this.listeners.continuity || []) {
            listener({ data: JSON.stringify({ state: 'connected' }) });
          }
        });
      }
    }
    addEventListener(type, listener) { (this.listeners[type] ||= []).push(listener); }
    close() { this.readyState = 2; }
  };
  harness.context.EventSource = harness.window.EventSource;
  let allowProbe = false;
  const baseFetch = harness.window.fetch;
  harness.window.fetch = (url, opts) => {
    if (String(url) === '/api/system/about' && !allowProbe) {
      return Promise.reject(new TypeError('offline'));
    }
    return baseFetch(url, opts);
  };
  harness.context.fetch = harness.window.fetch;
  harness.window.setInterval = () => 0;
  harness.window.clearInterval = () => {};
  const timers = [];
  const realSetTimeout = harness.window.setTimeout;
  const realClearTimeout = harness.window.clearTimeout;
  harness.window.setTimeout = (fn, ms) => {
    if (ms >= 1000) {
      const id = timers.length + 1;
      timers.push({ id, fn, ms, cleared: false });
      return id;
    }
    return realSetTimeout(fn, ms);
  };
  harness.window.clearTimeout = (id) => {
    const entry = timers.find((t) => t.id === id);
    if (entry) entry.cleared = true;
    else realClearTimeout(id);
  };
  harness.context.setTimeout = harness.window.setTimeout;
  harness.context.clearTimeout = harness.window.clearTimeout;

  vm.runInContext(fs.readFileSync(path.join(crateDir, 'assets/static/websocket.js'), 'utf8'), harness.context, { filename: 'websocket.js' });
  vm.runInContext(fs.readFileSync(path.join(crateDir, 'assets/static/status_pane.js'), 'utf8'), harness.context, { filename: 'status_pane.js' });
  await new Promise((r) => setTimeout(r, 30));

  // Lose the link, and press something that waits for it.
  sources[0].readyState = 2;
  sources[0].onerror({ type: 'error' });
  await new Promise((r) => setTimeout(r, 30));
  harness.window.appEvents.want(() => {});
  await new Promise((r) => setTimeout(r, 450));
  assert.ok(harness.document.getElementById('reconnect-modal'), 'reconnect modal opened');

  // Reconnect and allow status_pane to finish refreshing /api/system/status into #status-live-region.
  allowProbe = true;
  harness.window.dispatchEvent(new harness.window.CustomEvent('online'));
  await new Promise((r) => setTimeout(r, 30));
  const next = sources[sources.length - 1];
  next.readyState = 1;
  for (const listener of next.listeners.continuity || []) {
    listener({ data: JSON.stringify({ state: 'connected' }) });
  }
  await new Promise((r) => setTimeout(r, 90));
  harness.window.updateStatusLabel();

  const recoveryLive = harness.document.getElementById('reconnect-recovery-live');
  assert.ok(recoveryLive, 'dedicated recovery live region mounted');
  assert.strictEqual(
    recoveryLive.textContent,
    harness.window.JournalI18n.render('journal.window.shared.websocket.modal.sr.reconnected'),
    'recovery announcement is not overwritten by status_pane updating #status-live-region'
  );
  assert.notStrictEqual(
    harness.document.getElementById('status-live-region').textContent,
    recoveryLive.textContent,
    'status-live-region stays owned by status_pane'
  );
});

asyncCase('status_pane publishes sol:shell-badges and honors uncertain Home live delta when count is zero', async () => {
  const badgeEvents = [];
  const harness = createHarness({
    fetchResponses: {
      '/api/system/status': {
        status: 200,
        body: JSON.stringify({ capture: { status: 'active', clients: [] }, version: { current: '2.0.0' }, ok: true }),
      },
      '/api/shell/badges': {
        status: 200,
        body: JSON.stringify({
          home: { issues: 0, severity: null },
          curation: 0,
          import: 1,
          import_reviews: [{ id: 'imp-1', source: 'Strava', swept_after_hour: true }],
        }),
      },
    },
  });
  harness.window.solShellData = harness.shell;
  renderChrome(harness, 'home');
  harness.window.EventSource = class EventSource {
    constructor() {
      this.listeners = {};
      setImmediate(() => {
        if (this.onopen) this.onopen();
        for (const listener of this.listeners.continuity || []) {
          listener({ data: JSON.stringify({ state: 'connected' }) });
        }
      });
    }
    addEventListener(type, listener) {
      (this.listeners[type] ||= []).push(listener);
    }
    close() {}
  };
  harness.context.EventSource = harness.window.EventSource;
  harness.window.setInterval = () => 0;
  harness.window.addEventListener('sol:shell-badges', (ev) => badgeEvents.push(ev.detail));

  vm.runInContext(
    fs.readFileSync(path.join(crateDir, 'assets/static/websocket.js'), 'utf8'),
    harness.context,
    { filename: 'websocket.js' },
  );
  vm.runInContext(
    fs.readFileSync(path.join(crateDir, 'assets/static/status_pane.js'), 'utf8'),
    harness.context,
    { filename: 'status_pane.js' },
  );

  await new Promise((resolve) => setTimeout(resolve, 30));

  assert.strictEqual(badgeEvents.length, 1);
  assert.strictEqual(badgeEvents[0]?.import_reviews?.[0]?.id, 'imp-1');
  assert.strictEqual(harness.chrome.getBadge('home'), null);

  harness.chrome.setHomeBadgeDelta({ issues: 0, severity: null, uncertain: true });
  assert.strictEqual(harness.chrome.getBadge('home')?.count, 0);
  assert.strictEqual(harness.chrome.getBadge('home')?.marker, '!');
  assert.strictEqual(harness.chrome.getBadge('home')?.tone, 'warn');

  harness.chrome.setHomeBadgeDelta({ issues: 2, severity: 'amber', uncertain: false });
  assert.strictEqual(harness.chrome.getBadge('home')?.count, 2);
  assert.strictEqual(harness.chrome.getBadge('home')?.tone, 'warn');

  harness.chrome.setHomeBadgeDelta(null);
  assert.strictEqual(harness.chrome.getBadge('home'), null);

  // Explicit badge refresh event re-fetches /api/shell/badges immediately.
  const beforeCount = badgeEvents.length;
  harness.window.dispatchEvent(new harness.window.CustomEvent('sol:refresh-shell-badges'));
  await new Promise((resolve) => setTimeout(resolve, 30));
  assert.strictEqual(badgeEvents.length, beforeCount + 1, 'sol:refresh-shell-badges triggers immediate badge refresh');
});

asyncCase('status_pane keeps /api/shell/badges single-flight and coalesces SSE bursts', async () => {
  let badgeFetches = 0;
  let releaseFirst = null;
  const scheduledTimers = [];
  const harness = createHarness({
    fetchResponses: {
      '/api/system/status': {
        status: 200,
        body: JSON.stringify({ capture: { status: 'active', clients: [] }, version: { current: '2.0.0' }, ok: true }),
      },
    },
  });
  // The page's clock stands still, so a burst is one instant. Scheduling reads the
  // clock more than once, and a millisecond between two reads re-arms the timer
  // a millisecond sooner: still one live timer, but two in the list below.
  const now = Date.now();
  harness.context.Date = class extends Date { static now() { return now; } };
  const baseFetch = harness.window.fetch;
  harness.window.fetch = (url, opts) => {
    if (String(url) === '/api/shell/badges') {
      badgeFetches += 1;
      if (badgeFetches === 1) {
        return new Promise((resolve) => {
          releaseFirst = () => resolve({
            ok: true,
            status: 200,
            json: async () => ({ home: { issues: 1, severity: 'amber' }, curation: 0, import: 0 }),
          });
        });
      }
      return Promise.resolve({
        ok: true,
        status: 200,
        json: async () => ({ home: { issues: 2, severity: 'amber' }, curation: 0, import: 0 }),
      });
    }
    return baseFetch(url, opts);
  };
  harness.context.fetch = harness.window.fetch;
  harness.window.solShellData = harness.shell;
  renderChrome(harness, 'home');
  let sseInstance = null;
  harness.window.EventSource = class EventSource {
    constructor() {
      sseInstance = this;
      this.listeners = {};
      setImmediate(() => {
        if (this.onopen) this.onopen();
        for (const listener of this.listeners.continuity || []) {
          listener({ data: JSON.stringify({ state: 'connected' }) });
        }
      });
    }
    addEventListener(type, listener) {
      (this.listeners[type] ||= []).push(listener);
    }
    close() {}
  };
  harness.context.EventSource = harness.window.EventSource;
  harness.window.setInterval = () => 0;
  const realSetTimeout = harness.window.setTimeout;
  harness.window.setTimeout = (fn, ms) => {
    if (ms >= 1500 && ms <= 10000) {
      const id = scheduledTimers.length + 1;
      scheduledTimers.push({ id, fn, ms, cleared: false });
      return id;
    }
    return realSetTimeout(fn, ms);
  };
  harness.window.clearTimeout = (id) => {
    const entry = scheduledTimers.find((t) => t.id === id);
    if (entry) entry.cleared = true;
  };
  harness.context.setTimeout = harness.window.setTimeout;
  harness.context.clearTimeout = harness.window.clearTimeout;

  vm.runInContext(
    fs.readFileSync(path.join(crateDir, 'assets/static/websocket.js'), 'utf8'),
    harness.context,
    { filename: 'websocket.js' },
  );
  vm.runInContext(
    fs.readFileSync(path.join(crateDir, 'assets/static/status_pane.js'), 'utf8'),
    harness.context,
    { filename: 'status_pane.js' },
  );

  await new Promise((resolve) => setTimeout(resolve, 20));
  assert.strictEqual(badgeFetches, 1, 'initial fetch started');

  // Overlapping explicit refreshes and SSE bursts do not start a second concurrent request.
  const telling = JSON.stringify({ tract: 'importer', event: 'completed' });
  sseInstance.onmessage({ data: telling });
  sseInstance.onmessage({ data: telling });
  harness.window.dispatchEvent(new harness.window.CustomEvent('sol:refresh-shell-badges'));
  await new Promise((resolve) => setTimeout(resolve, 20));
  assert.strictEqual(badgeFetches, 1, 'overlapping calls wait for in-flight request');

  // Completing the first fetch triggers the queued immediate follow-up once.
  releaseFirst();
  await new Promise((resolve) => setTimeout(resolve, 30));
  assert.strictEqual(badgeFetches, 2, 'single trailing immediate refresh ran');

  // Immediately after completion, SSE bursts respect the 6s cooldown rather than firing at 1.5s.
  scheduledTimers.length = 0;
  sseInstance.onmessage({ data: telling });
  sseInstance.onmessage({ data: telling });
  assert.strictEqual(scheduledTimers.length, 1, 'burst schedules one timer');
  assert.ok(scheduledTimers[0].ms >= 5000, 'SSE refresh respects cooldown after completion');
});

// The status pane on a clock of its own. `asks` is what each badge request says
// of the count's age, and `answer` is how the journal answers the next ones.
async function badgePage() {
  const harness = createHarness({
    fetchResponses: {
      '/api/system/status': {
        status: 200,
        body: JSON.stringify({ capture: { status: 'active', clients: [] }, version: { current: '2.0.0' }, ok: true }),
      },
    },
  });
  const { window, context } = harness;
  const page = { ...harness, asks: [], timers: [], rests: [], now: 1_700_000_000_000 };
  page.answer = () => ({ ok: true, status: 200, age: 0 });
  page.pass = async (ms) => {
    page.now += ms;
    const due = page.timers.filter((timer) => timer.at <= page.now);
    page.timers = page.timers.filter((timer) => timer.at > page.now);
    due.forEach((timer) => timer.fn());
    await settle();
  };
  page.emit = (tract, message) => page.listeners[tract]?.({ tract, ...message });
  page.listeners = {};
  context.Date = class extends Date { static now() { return page.now; } };
  window.setTimeout = context.setTimeout = (fn, ms) => {
    const id = page.timers.length ? page.timers.at(-1).id + 1 : 1;
    page.timers.push({ id, fn, ms, at: page.now + ms });
    return id;
  };
  window.clearTimeout = context.clearTimeout = (id) => { page.timers = page.timers.filter((timer) => timer.id !== id); };
  // Only the badges' own interval: the status read keeps its minute.
  window.setInterval = (fn, ms) => { page.rests.push({ fn, ms }); return page.rests.length; };
  window.clearInterval = (id) => { page.rests[id - 1].stopped = true; };
  window.appEvents = {
    statusLabel: 'connected',
    onConnectionState() {},
    listen(tract, fn) { page.listeners[tract] = fn; },
  };
  const baseFetch = window.fetch;
  window.fetch = context.fetch = async (url, options) => {
    if (String(url) !== '/api/shell/badges') return baseFetch(url, options);
    page.asks.push(options.headers['Cache-Control']);
    const { age, ...response } = page.answer();
    const counted = { home: { issues: 0, severity: null }, curation: 0, import: 0 };
    return { ...response, headers: new Headers({ age: String(age) }), json: async () => counted };
  };
  window.solShellData = harness.shell;
  renderChrome(harness, 'home');
  vm.runInContext(fs.readFileSync(path.join(crateDir, 'assets/static/status_pane.js'), 'utf8'), context, { filename: 'status_pane.js' });
  page.resting = () => page.rests.filter((rest) => !rest.stopped).slice(1).map((rest) => rest.ms);
  await page.pass(100);
  // Past the pause that follows a count.
  await page.pass(10000);
  assert.strictEqual(page.asks.length, 1, 'counted once at first');
  return page;
}

asyncCase('only what can change a count has the page ask for it again', async () => {
  const page = await badgePage();
  const routine = [
    ['observe', { event: 'status' }],
    ['observe', { event: 'observing' }],
    ['observe', { event: 'observed' }],
    ['cortex', { event: 'status' }],
    ['cortex', { event: 'finish' }],
    ['supervisor', { event: 'status' }],
    ['supervisor', { event: 'queue' }],
    ['supervisor', { event: 'started', service: 'importer' }],
    ['supervisor', { event: 'stopped', service: 'segment' }],
    ['supervisor', { event: 'stopped' }],
    ['importer', { event: 'status' }],
    ['importer', { event: 'file_imported' }],
    ['change', { event: 'changed', kind: 'day', key: '20261101' }],
    ['change', { event: 'changed', kind: 'system', key: 'calendar' }],
  ];
  for (const [tract, message] of routine) page.emit(tract, message);
  await page.pass(10000);
  assert.strictEqual(page.asks.length, 1);

  const telling = [
    ['change', { event: 'changed', kind: 'system', key: 'search-health' }],
    ['importer', { event: 'started' }],
    ['importer', { event: 'completed' }],
    ['importer', { event: 'error' }],
    ['supervisor', { event: 'stopped', service: 'importer' }],
    ['supervisor', { event: 'stopped', service: 'brain' }],
    ['supervisor', { event: 'stopped', service: 'maintenance:backup:run' }],
    ['owner_notice', { event: 'raise', key: 'backup', title: 'an invented problem' }],
    ['owner_notice', { event: 'clear', key: 'backup' }],
  ];
  for (const [tract, message] of telling) {
    const before = page.asks.length;
    page.emit(tract, message);
    page.emit(tract, message);
    await page.pass(1500);
    assert.strictEqual(page.asks.length, before + 1, `${tract} ${JSON.stringify(message)}`);
    // A count from before the event doesn't do.
    assert.strictEqual(page.asks.at(-1), 'max-age=1');
    await page.pass(10000);
  }
});

asyncCase('a notice that is only sent again asks for no recount', async () => {
  const page = await badgePage();
  const notice = { event: 'raise', key: 'backup', title: 'an invented problem' };
  page.emit('owner_notice', notice);
  await page.pass(10000);
  page.emit('owner_notice', notice);
  await page.pass(10000);
  assert.strictEqual(page.asks.length, 2);
  page.emit('owner_notice', { ...notice, title: 'another invented problem' });
  await page.pass(10000);
  assert.strictEqual(page.asks.length, 3);
});

asyncCase('what the owner does is counted at once, and a save soon after', async () => {
  const page = await badgePage();
  const tell = (type) => page.window.dispatchEvent(new page.window.CustomEvent(type));
  tell('sol:refresh-shell-badges');
  await settle();
  assert.deepStrictEqual(page.asks, ['max-age=59', 'max-age=0']);
  await page.pass(10000);
  // An event has set a later time already.
  page.emit('importer', { event: 'completed' });
  tell('sol:change-answered');
  await page.pass(250);
  assert.strictEqual(page.asks.length, 3);
  // Many saves in a row are counted together.
  for (let at = 0; at < 10; at += 1) {
    tell('sol:change-answered');
    await page.pass(300);
  }
  assert.strictEqual(page.asks.length, 3);
  await page.pass(3000);
  assert.strictEqual(page.asks.length, 4);
});

asyncCase('a page asks again when its count is a minute old, and sooner after a failed one', async () => {
  const page = await badgePage();
  assert.deepStrictEqual(page.resting(), [60000]);
  const askAgain = async (answer) => {
    page.answer = () => answer;
    page.rests.filter((rest) => !rest.stopped).at(-1).fn();
    await settle();
  };
  // Another page had it made 20 seconds ago.
  await askAgain({ ok: true, status: 200, age: 20 });
  assert.strictEqual(page.asks.at(-1), 'max-age=59');
  assert.deepStrictEqual(page.resting(), [40000]);
  await askAgain({ ok: false, status: 500, age: 0 });
  assert.deepStrictEqual(page.resting(), [15000]);
  assert.strictEqual(page.chrome.getBadge('home')?.marker, '!');
  await askAgain({ ok: true, status: 200, age: 0 });
  assert.deepStrictEqual(page.resting(), [60000]);
  assert.strictEqual(page.chrome.getBadge('home'), null);
});

asyncCase('home rail badge ignores SSE-only disconnect and quietNotifs, while keeping real health uncertainty', async () => {
  const fetchResponses = {
    '/api/system/status': {
      status: 200,
      body: JSON.stringify({ capture: { status: 'offline', clients: [] }, version: { current: '2.0.0' }, ok: true }),
    },
    '/api/shell/badges': {
      status: 200,
      body: JSON.stringify({ home: { issues: 0, severity: null }, curation: 0, import: 0 }),
    },
  };
  const harness = createHarness({ fetchResponses });
  harness.window.solShellData = harness.shell;
  renderChrome(harness, 'home');
  harness.window.EventSource = class EventSource {
    constructor() {
      this.listeners = {};
      setImmediate(() => {
        if (this.onopen) this.onopen();
        for (const listener of this.listeners.continuity || []) {
          listener({ data: JSON.stringify({ state: 'unavailable' }) });
        }
      });
    }
    addEventListener(type, listener) {
      (this.listeners[type] ||= []).push(listener);
    }
    close() {}
  };
  harness.context.EventSource = harness.window.EventSource;
  harness.window.setInterval = () => 0;

  vm.runInContext(
    fs.readFileSync(path.join(crateDir, 'assets/static/websocket.js'), 'utf8'),
    harness.context,
    { filename: 'websocket.js' },
  );
  vm.runInContext(
    fs.readFileSync(path.join(crateDir, 'assets/static/status_pane.js'), 'utf8'),
    harness.context,
    { filename: 'status_pane.js' },
  );

  await new Promise((resolve) => setTimeout(resolve, 30));

  assert.strictEqual(harness.window.appEvents.getMetrics().state, 'disconnected');
  assert.strictEqual(harness.chrome.getBadge('home'), null, 'SSE-only disconnect leaves home badge clear');

  // Unread quiet notices belong on Status, not in Today's numeric badge count.
  harness.window.AppServices.quietNotifs.add({ source: 'health', message: 'worker log error' });
  harness.window.updateStatusLabel();
  assert.strictEqual(harness.chrome.getBadge('home'), null, 'quietNotifs do not create a phantom Today badge');

  // Even alongside real issues, quietNotifs never inflate Today's count.
  harness.chrome.setHomeBadgeDelta({ issues: 2, severity: 'amber', uncertain: false });
  assert.strictEqual(harness.chrome.getBadge('home')?.count, 2, 'Today count reflects only real issues');

  // Real unconfirmed journal health still renders the amber "!" marker.
  harness.chrome.setHomeBadgeDelta({ issues: 0, severity: null, uncertain: true });
  assert.strictEqual(harness.chrome.getBadge('home')?.marker, '!');
  assert.strictEqual(harness.chrome.getBadge('home')?.tone, 'warn');

  // Clearing live uncertainty while /api/shell/badges fails still renders "!".
  harness.chrome.setHomeBadgeDelta(null);
  assert.strictEqual(harness.chrome.getBadge('home'), null);
  fetchResponses['/api/shell/badges'] = { status: 503, body: '' };
  harness.window.dispatchEvent(new harness.window.CustomEvent('sol:refresh-shell-badges'));
  await new Promise((resolve) => setTimeout(resolve, 30));
  assert.strictEqual(harness.chrome.getBadge('home')?.marker, '!');
  assert.strictEqual(harness.chrome.getBadge('home')?.tone, 'warn');

  // Server-reported unconfirmed health (issues: 0, severity: amber) also renders "!".
  fetchResponses['/api/shell/badges'] = {
    status: 200,
    body: JSON.stringify({ home: { issues: 0, severity: 'amber' }, curation: 0, import: 0 }),
  };
  harness.window.dispatchEvent(new harness.window.CustomEvent('sol:refresh-shell-badges'));
  await new Promise((resolve) => setTimeout(resolve, 30));
  assert.strictEqual(harness.chrome.getBadge('home')?.marker, '!');
  assert.strictEqual(harness.chrome.getBadge('home')?.tone, 'warn');
});

// A page whose own script never arrived: only what is inline in it runs.
// `answers` is what each question gets, in order: the journal's status, a phone
// app's proxy refusing, 0 for no answer, or a promise of one.
function coldPage(answers, options = {}) {
  const page = fs.readFileSync(path.join(crateDir, 'assets/static/shell.html'), 'utf8');
  const script = page.match(/<script>(\s*\/\/ The page's own files[\s\S]*?)<\/script>/)[1];
  const document = new Document();
  document.readyState = options.readyState || 'complete';
  document.hidden = !!options.hidden;
  if (options.covered) document.documentElement.setAttribute('data-dashboard-covered', '');
  parseHtml(page.match(/<dialog id="dashboard-lock-screen"[\s\S]*?<\/dialog>/)[0], addStaticElement(document, 'section'));
  const main = addStaticElement(document, 'main', {
    id: 'main-content', 'data-boot-error-heading': 'no luck', 'data-boot-error-desc': 'load it again', 'data-boot-error-retry': 'try again',
  });
  main.innerHTML = '<div class="surface-state surface-state--loading"><span id="shell-first-paint-loading"></span></div>';
  if (options.styled !== undefined) {
    const style = addStaticElement(document, 'link', { rel: 'stylesheet' });
    style.sheet = options.styled ? {} : null;
  }
  const listeners = {};
  const asked = [];
  const timers = new Set();
  let reloads = 0;
  const window = {
    location: { href: 'http://journal.test/app/home/', reload() { reloads += 1; } },
    addEventListener(type, listener, capture) { if (capture) (listeners[type] ||= []).push(listener); },
  };
  const context = vm.createContext({
    window, document, AbortController,
    setTimeout(fn, ms) { const timer = { fn, ms }; timers.add(timer); return timer; },
    clearTimeout: (timer) => timers.delete(timer),
    performance: { getEntriesByType: () => [{ type: options.navigation || 'navigate' }] },
    fetch: async (url, request) => {
      asked.push([request.method, request.cache, url]);
      const next = await answers.shift();
      if (!next) throw new TypeError('no answer');
      const { status = next, proxy = false } = next;
      return { status, headers: { has: (name) => proxy && name === 'X-SPL-Loopback-Refused' } };
    },
  });
  Object.defineProperty(context, 'sessionStorage', { get() {
    if (options.storage === null) throw new Error('storage is off');
    return options.storage;
  } });
  vm.runInContext(script, context);
  const fail = async (src, fields = {}) => {
    listeners.error.forEach((listener) => listener({ target: { tagName: 'SCRIPT', defer: true, src, ...fields } }));
    await settle();
  };
  const press = async (button) => {
    const [listener] = button.listeners.click.splice(0);
    listener({ currentTarget: button });
    await settle();
  };
  // Ten seconds after the page began.
  const wait = async () => {
    const [timer] = [...timers].filter(({ ms }) => ms === 10000);
    timers.delete(timer);
    timer.fn();
    await settle();
  };
  const touch = (type) => listeners[type].forEach((listener) => listener({ type }));
  return { document, window, main, asked, fail, press, touch, wait, reloads: () => reloads, retry: () => main.querySelector('.surface-state-retry') };
}
const SHELL_SCRIPT = 'http://journal.test/static/0123456789abcdef/shell.js';
const STALE_STAMP = 'solstone.staleAssetReloadAt';

asyncCase('a page whose own script is gone loads again once, then offers to try again', async () => {
  const storage = mapStorage();
  const first = coldPage([404], { storage });
  await first.fail(SHELL_SCRIPT);
  assert.deepStrictEqual(first.asked, [['HEAD', 'no-store', SHELL_SCRIPT]]);
  assert.strictEqual(first.reloads(), 1);
  assert.strictEqual(first.retry(), null, 'the page is leaving, so nothing is said');
  assert.ok(Date.now() - Number(storage.getItem(STALE_STAMP)) < 5000, 'under the stamp the page\'s other files use');

  const second = coldPage([404, 200], { storage });
  await second.fail(SHELL_SCRIPT);
  assert.strictEqual(second.reloads(), 0);
  assert.deepStrictEqual(['heading', 'desc', 'retry'].map((part) => second.main.children[0].querySelector(`.surface-state-${part}`).textContent), ['no luck', 'load it again', 'try again']);
  assert.strictEqual(second.main.querySelector('.surface-state--loading'), null);
  await second.press(second.retry());
  assert.strictEqual(second.reloads(), 1, 'a press loads the page once the journal answers');

  // A slow page can outlast the stamp, and still doesn't go round.
  storage.setItem(STALE_STAMP, String(Date.now() - 60000));
  const later = coldPage([404], { storage, navigation: 'reload' });
  await later.fail(SHELL_SCRIPT);
  assert.strictEqual(later.reloads(), 0);
  assert.ok(later.retry());
});

asyncCase('a file that failed and is there after all loads the page again, once', async () => {
  const storage = mapStorage();
  const h = coldPage([200], { storage });
  await h.fail(SHELL_SCRIPT);
  assert.deepStrictEqual([h.reloads(), !!h.retry()], [1, false]);
  const again = coldPage([200], { storage, navigation: 'reload' });
  await again.fail(SHELL_SCRIPT);
  assert.strictEqual(again.reloads(), 0);
  assert.ok(again.retry());
});

asyncCase('a page whose code never comes, and never fails, offers to try again beside what it says', async () => {
  const h = coldPage([0, 200], { storage: mapStorage(), readyState: 'interactive', styled: true });
  const loading = h.main.children[0];
  assert.strictEqual(h.retry(), null);
  await h.wait();
  assert.deepStrictEqual([h.main.children[0] === loading, h.reloads(), h.asked], [true, 0, []], 'nothing is taken away, loaded or asked');
  assert.strictEqual(h.retry().textContent, 'try again');
  assert.strictEqual(h.retry().parentElement.parentElement, loading);
  await h.press(h.retry());
  assert.strictEqual(h.reloads(), 0, 'the journal is away');
  await h.press(h.retry());
  assert.strictEqual(h.reloads(), 1);

  const covered = coldPage([200], { storage: mapStorage(), covered: true, readyState: 'interactive', styled: true });
  await covered.wait();
  assert.ok(covered.document.documentElement.hasAttribute('data-dashboard-covered'));
  assert.deepStrictEqual([!!covered.retry(), covered.reloads()], [false, 0]);
  assert.strictEqual(covered.document.getElementById('dashboard-lock-offline').hidden, false);

  // After a PIN the lock has it watch for the files it loads itself. The PIN may
  // be needed again by then: the lock's own words stay, and the offer waits below.
  for (const again of [false, true]) {
    const unlocked = coldPage([200], { storage: mapStorage(), covered: again, styled: true });
    unlocked.window.solDashboardLock = {};
    await unlocked.wait();
    assert.strictEqual(unlocked.retry(), null);
    let came = false;
    unlocked.window.solWatchCode(() => came);
    await unlocked.wait();
    assert.strictEqual(unlocked.retry().textContent, 'try again');
    assert.strictEqual(unlocked.document.getElementById('dashboard-lock-offline').hidden, true);
    unlocked.retry().remove();
    unlocked.window.solWatchCode(() => came);
    came = true;
    await unlocked.wait();
    assert.strictEqual(unlocked.retry(), null);
  }

  // The code came, so the page is its own from then on.
  const started = coldPage([], { storage: mapStorage(), styled: true });
  started.window.solDashboardLock = {};
  await started.wait();
  assert.deepStrictEqual([!!started.retry(), started.reloads(), started.asked], [false, 0, []]);
});

asyncCase('a page whose stylesheet never comes shows nothing, so it loads again by itself, once', async () => {
  const storage = mapStorage();
  const h = coldPage([200], { storage, styled: false });
  // The browser goes no further in the page without it.
  h.main.replaceChildren();
  await h.wait();
  assert.strictEqual(h.reloads(), 1);
  for (const [name, answers, options] of [
    ['a second time', [200], { storage, navigation: 'reload' }],
    ['with no journal', [0], { storage: mapStorage() }],
  ]) {
    const page = coldPage(answers, { ...options, styled: false });
    await page.wait();
    assert.strictEqual(page.reloads(), 0, name);
    assert.ok(page.retry(), name);
  }

  // Nobody waits for a page that is out of sight. It has its ten seconds once it is seen.
  const away = coldPage([200], { storage: mapStorage(), styled: false, hidden: true });
  await away.wait();
  assert.deepStrictEqual([away.reloads(), !!away.retry(), away.asked], [0, false, []]);
  away.document.hidden = false;
  away.document.dispatchEvent(event('visibilitychange'));
  assert.strictEqual(away.reloads(), 0);
  await away.wait();
  assert.strictEqual(away.reloads(), 1);
});

asyncCase('an answer that comes after the code did never loads the page again', async () => {
  const held = () => { let give; const answer = new Promise((resolve) => { give = resolve; }); return [answer, give]; };
  const starts = (h) => { h.window.solDashboardLock = {}; h.touch('input'); };
  for (const [name, options, ask, start] of [
    ['the offered button', { styled: true }, async (h) => { await h.wait(); await h.press(h.retry()); },
      (h) => { starts(h); h.main.replaceChildren(); }],
    ['the offered button, still there', { styled: true }, async (h) => { await h.wait(); await h.press(h.retry()); }, starts],
    ['the offered button, gone without the code', { styled: true }, async (h) => { await h.wait(); await h.press(h.retry()); },
      (h) => h.main.replaceChildren()],
    ['the PIN\'s button', { styled: true, covered: true },
      async (h) => { await h.wait(); await h.press(h.document.getElementById('dashboard-lock-retry')); }, starts],
    ['a missing stylesheet', { styled: false }, (h) => h.wait(), starts],
    ['a file that failed', {}, (h) => h.fail(SHELL_SCRIPT), starts],
  ]) {
    for (const status of [200, 404, 0]) {
      const [answer, give] = held();
      const h = coldPage([answer], { storage: mapStorage(), readyState: 'interactive', ...options });
      await ask(h);
      assert.strictEqual(h.asked.length, 1, name);
      start(h);
      const drawn = h.main.children.length;
      give(status);
      await settle();
      assert.deepStrictEqual([h.reloads(), h.main.children.length], [0, drawn], `${name}, ${status}`);
      const pin = h.document.getElementById('dashboard-lock-retry');
      assert.strictEqual(pin.disabled, false, `${name}: the lock's own button works on`);
      if (name === 'the PIN\'s button') {
        // It's the lock's from now on. What was offered before does nothing more.
        for (const listener of pin.listeners.click?.splice(0) || []) listener({ currentTarget: pin });
        await settle();
        assert.deepStrictEqual([h.reloads(), h.asked.length], [0, 1], name);
      }
    }
  }
});

asyncCase('an offer left on the lock\'s own button does nothing once the code has come', async () => {
  const h = coldPage([200], { storage: mapStorage(), covered: true, readyState: 'interactive', styled: true });
  await h.wait();
  h.window.solDashboardLock = {};
  const pin = h.document.getElementById('dashboard-lock-retry');
  await h.press(pin);
  assert.deepStrictEqual([h.asked, h.reloads(), pin.disabled], [[], 0, false]);
});

asyncCase('an offer doesn\'t wait for a file that hangs', async () => {
  const h = coldPage([500], { storage: mapStorage(), readyState: 'loading' });
  await h.fail(SHELL_SCRIPT);
  assert.strictEqual(h.retry(), null, 'the page isn\'t parsed yet');
  assert.strictEqual(h.document.listeners.DOMContentLoaded, undefined);
  h.document.readyState = 'interactive';
  h.document.listeners.readystatechange.forEach((listener) => listener({ type: 'readystatechange' }));
  assert.ok(h.retry());
});

asyncCase('only a file the journal answers for reloads the page by itself', async () => {
  for (const status of [0, 401, 403, 500, 503]) {
    const h = coldPage([status], { storage: mapStorage() });
    await h.fail(SHELL_SCRIPT);
    assert.strictEqual(h.reloads(), 0, `${status}`);
    assert.ok(h.retry(), `${status} offers to try again`);
  }
  const bare = coldPage([404], { storage: null });
  await bare.fail(SHELL_SCRIPT);
  assert.strictEqual(bare.reloads(), 0, 'without storage it could go round, so it only offers');
  assert.ok(bare.retry());
});

asyncCase('while the journal is away, try again keeps the page and its offer', async () => {
  // The phone app's own proxy refuses with a 403, and its page has no way back.
  const h = coldPage([0, 0, 503, { status: 403, proxy: true }, 200], { storage: mapStorage() });
  await h.fail(SHELL_SCRIPT);
  const button = h.retry();
  for (const answer of ['none', 503, 'proxy']) {
    await h.press(button);
    assert.strictEqual(h.reloads(), 0, `${answer}`);
    assert.strictEqual(button.disabled, false);
    assert.strictEqual(button.listeners.click.length, 1);
  }
  await h.press(button);
  assert.strictEqual(h.reloads(), 1);
  assert.deepStrictEqual(h.asked.slice(1).map(([, , url]) => url), Array(4).fill('http://journal.test/app/home/'));
  // The journal's own refusals say what to do, on the page a load gets: with
  // local access closed a question like this one is a 409, and a load says how
  // to open it.
  for (const answer of [401, 403, 404, 409]) {
    const other = coldPage([0, answer], { storage: mapStorage() });
    await other.fail(SHELL_SCRIPT);
    await other.press(other.retry());
    assert.strictEqual(other.reloads(), 1);
  }
});

const SHELL_STYLE = { tagName: 'LINK', src: undefined, href: 'http://journal.test/static/0123456789abcdef/shell.css' };

asyncCase('a page whose stylesheet alone is gone loads again once, before anything is drawn or typed', async () => {
  const storage = mapStorage();
  const h = coldPage([404], { storage });
  await h.fail('', SHELL_STYLE);
  assert.deepStrictEqual(h.asked.map(([, , url]) => url), [SHELL_STYLE.href]);
  assert.strictEqual(h.reloads(), 1);

  // Its code runs, so the page is never replaced by an offer.
  const again = coldPage([404], { storage });
  await again.fail('', SHELL_STYLE);
  const away = coldPage([0], { storage: mapStorage() });
  await away.fail('', SHELL_STYLE);
  for (const page of [again, away]) {
    assert.strictEqual(page.reloads(), 0);
    assert.strictEqual(page.retry(), null);
  }

  // The page goes on working while the journal is asked, so its answer can come
  // after a view is drawn, or a PIN digit, a key or a press.
  const draws = (page) => { page.main.innerHTML = '<textarea>half a thought</textarea><div class="surface-state surface-state--loading"></div>'; };
  for (const change of [draws, ...['pointerdown', 'keydown', 'input', 'click'].map((type) => (page) => page.touch(type))]) {
    let answer;
    const late = coldPage([new Promise((resolve) => { answer = resolve; })], { storage: mapStorage() });
    await late.fail('', SHELL_STYLE);
    change(late);
    const before = late.main.children.slice();
    answer(404);
    await settle();
    assert.strictEqual(late.reloads(), 0, String(change));
    assert.deepStrictEqual(late.main.children, before, 'what is on the page stays');
  }

  // And it does go on working: a closed dialog the stylesheet would hide is
  // hidden without it, or the modal layer would hold the page for it.
  const page = fs.readFileSync(path.join(crateDir, 'assets/static/shell.html'), 'utf8');
  const own = page.slice(0, page.indexOf('rel="stylesheet"')).match(/<style>[\s\S]*?<\/style>/g).join('');
  const dialog = page.match(/<div id="errorModal" class="([^"]*)"/)[1];
  assert.match(own, new RegExp(`\\.${dialog} \\{ display:none \\}`));

  // With the code gone too, there is one reload and nothing said on the way out.
  const both = coldPage([404, 404], { storage: mapStorage() });
  await both.fail('', SHELL_STYLE);
  await both.fail(SHELL_SCRIPT);
  assert.strictEqual(both.reloads(), 1);
  assert.strictEqual(both.retry(), null);
});

asyncCase('a PIN page without its lock stays covered and says so, and a file the lock loads is the lock\'s', async () => {
  const h = coldPage([503, 200], { storage: mapStorage(), covered: true });
  await h.fail('http://journal.test/static/0123456789abcdef/dashboard-lock.js');
  assert.ok(h.document.documentElement.hasAttribute('data-dashboard-covered'));
  assert.strictEqual(h.document.getElementById('dashboard-lock-offline').hidden, false);
  assert.strictEqual(h.document.getElementById('dashboard-lock-form').hidden, true);
  assert.strictEqual(h.retry(), null, 'nothing is drawn behind the cover');
  await h.press(h.document.getElementById('dashboard-lock-retry'));
  assert.strictEqual(h.reloads(), 1);

  const admitted = coldPage([], { storage: mapStorage() });
  await admitted.fail(SHELL_SCRIPT, { defer: false });
  await admitted.fail('http://journal.test/app/home/static/0123456789abcdef/home.js');
  await admitted.fail('http://journal.test/a.png', { tagName: 'IMG' });
  assert.deepStrictEqual(admitted.asked, []);
  assert.strictEqual(admitted.reloads(), 0);
});

function dashboardLockHarness(cold = false, options = {}) {
  const timers = new Map();
  let clockId = 0;
  const h = createHarness({
    localStorage: options.storage || mapStorage(), sessionStorage: mapStorage(),
    setTimeout(fn, ms) { timers.set(++clockId, { fn, ms }); return clockId; },
    clearTimeout(id) { timers.delete(id); }
  });
  const { document, window, context } = h;
  const page = fs.readFileSync(path.join(crateDir, 'assets/static/shell.html'), 'utf8');
  const fixture = addStaticElement(document, 'section');
  parseHtml(page.match(/<dialog id="dashboard-lock-screen"[\s\S]*?<\/dialog>/)[0], fixture);
  const form = document.getElementById('dashboard-lock-form');
  const pin = document.getElementById('dashboard-lock-pin');
  form.elements = form.querySelectorAll('button').concat(pin);
  document.documentElement.toggleAttribute = (name, on) => on
    ? document.documentElement.setAttribute(name, '') : document.documentElement.removeAttribute(name);
  context.Event = window.CustomEvent;
  context.clearInterval = () => {};
  const policy = { enabled: true, journal_id: 'one', revision: 'new', timeout_seconds: 300 };
  Object.assign(policy, options.policy);
  window.solstoneJournalHost = options.host;
  window.solPageAnswers = options.pageAnswers || (async () => true);
  const watched = [];
  window.solWatchCode = (came) => watched.push(came);
  document.hidden = !!options.hidden;
  let clock = Date.now();
  context.Date = class extends Date { static now() { return clock; } };
  const verified = [];
  const requests = [];
  let reloads = 0;
  context.location.host = 'localhost:8123';
  context.location.reload = () => { reloads += 1; };
  context.fetch = async (url, fetchOptions) => {
    requests.push(url);
    if (options.fetch) return options.fetch(url, fetchOptions);
    if (url.endsWith('/verify')) verified.push(JSON.parse(fetchOptions.body).pin);
    return { status: 200, json: async () => ({ ...policy }) };
  };
  let booted = false;
  if (cold) {
    document.documentElement.setAttribute('data-dashboard-covered', '');
    window.solDeferredDashboardEntry = () => { booted = true; };
    for (const src of options.bootBefore || []) {
      addStaticElement(document, 'script', { 'data-dashboard-boot-before': src });
    }
    addStaticElement(document, 'script', { 'data-dashboard-boot': '/static/test-boot.js' });
  }
  vm.runInContext(fs.readFileSync(path.join(crateDir, 'assets/static/dashboard-lock.js'), 'utf8'), context);
  return { document, window, watched, policy, timers, pin, form, verified, requests, booted: () => booted, reloads: () => reloads, advance: ms => { clock += ms; } };
}

function deviceHarness(pinEnabled, storage, hidden = false) {
  const messages = [];
  const host = {
    version: 2, types: ['dashboardLock.policy', 'dashboardLock.openSettings', 'dashboardLock.lock'],
    send(message) { messages.push(message); }
  };
  const policy = pinEnabled ? {} : { enabled: false, revision: 'off' };
  const h = dashboardLockHarness(pinEnabled, { host, policy, storage, hidden });
  const gate = h.window.solDashboardLock;
  const state = (enabled, unlocked) => gate.deviceState({ version: 1, supported: true, enabled, unlocked });
  return { ...h, host, gate, state, messages };
}

asyncCase('the lock card draws the whole journal mark inline, never as a data: image the CSP refuses', async () => {
  const mark = {
    words: ['amber', 'river'],
    icon1: { svg: '<path d="M4 4h16v16H4z"/>', rot: 0, color: { name: 'amber', hex: '#d97706' } },
    icon2: { svg: '<circle cx="12" cy="12" r="8"/>', rot: 45, color: { name: 'teal', hex: '#0d9488' } }
  };
  const h = dashboardLockHarness(false, { policy: { mark } });
  await h.window.solDashboardLock.refresh();
  const holder = h.document.getElementById('dashboard-lock-mark');
  const [first, second] = holder.children;
  assert.strictEqual(holder.children.length, 2);
  assert.strictEqual(holder.querySelectorAll('img').length, 0);
  assert.strictEqual(first.children[0].tagName, 'SVG');
  assert.strictEqual(first.children[0].getAttribute('stroke'), '#d97706');
  assert.strictEqual(first.children[0].children[0].tagName, 'PATH');
  assert.strictEqual(first.style.transform || '', '');
  assert.strictEqual(second.style.transform, 'rotate(45deg)');
  assert.strictEqual(h.document.getElementById('dashboard-lock-words').textContent.replace(/\s/g, ''), 'amber·river');
});

asyncCase('the lock card shows the address when the journal mark is incomplete', async () => {
  const icon = { svg: '<circle cx="12" cy="12" r="8"/>', rot: 0, color: { name: 'teal', hex: '#0d9488' } };
  for (const mark of [
    { words: ['amber', 'river'], icon1: icon },
    { words: ['amber'], icon1: icon, icon2: icon },
    { words: ['amber', 'river'], icon1: icon, icon2: { ...icon, color: { name: 'teal', hex: 'teal' } } }
  ]) {
    const h = dashboardLockHarness(false, { policy: { mark } });
    await h.window.solDashboardLock.refresh();
    assert.strictEqual(h.document.getElementById('dashboard-lock-mark').children.length, 0);
    assert.strictEqual(h.document.getElementById('dashboard-lock-words').textContent, 'localhost:8123');
  }
});

asyncCase('a device\'s own lock counts as a lock, also one that is soon opened, and a page merely hidden doesn\'t', async () => {
  const h = deviceHarness(false);
  await h.gate.refresh();
  const said = [];
  for (const type of ['sol-dashboard-pin-needed', 'sol-dashboard-unlocked']) h.window.addEventListener(type, () => said.push(type.slice(14)));
  h.state(true, true);
  assert.deepStrictEqual([h.gate.covered, h.gate.pinNeeded, said], [false, false, []]);
  for (const lock of [() => h.state(true, false), () => h.gate.deviceScreenLocked()]) {
    said.length = 0;
    lock();
    lock();
    assert.deepStrictEqual([h.gate.covered, h.gate.pinNeeded, said], [true, true, ['pin-needed']]);
    h.state(true, true);
    assert.deepStrictEqual([h.gate.covered, h.gate.pinNeeded, said], [false, false, ['pin-needed', 'unlocked']]);
  }
  said.length = 0;
  h.document.hidden = true;
  h.state(true, true);
  assert.strictEqual(h.gate.pinNeeded, false);
  h.document.hidden = false;
  h.state(true, true);
  assert.deepStrictEqual([h.gate.covered, h.gate.pinNeeded, said.includes('pin-needed')], [false, false, false]);
  // Without a device lock there is nothing of its own to open.
  const none = deviceHarness(false);
  await none.gate.refresh();
  none.state(false, false);
  none.gate.deviceScreenLocked();
  assert.deepStrictEqual([none.gate.covered, none.gate.pinNeeded], [false, false]);
});

asyncCase('a native tile window\'s input keeps an open device-mode dashboard from locking at its deadline', async () => {
  const h = deviceHarness(false);
  await Promise.resolve();
  await h.gate.refresh();
  h.state(true, true);
  assert.ok(!h.gate.covered);
  const life = h.messages[0].timeoutSeconds * 1000;
  // Twice the deadline with no dashboard input, the host forwarding tile-window input.
  for (let i = 0; i < 4; i++) {
    h.advance(life / 2);
    h.gate.deviceActivity();
    h.gate.heartbeat('off');
    assert.ok(!h.gate.covered, 'still open after ' + ((i + 1) * life / 2) + ' ms');
  }
  assert.strictEqual(h.messages.filter(m => m.type === 'dashboardLock.lock').length, 0);
  // Input closer together than 500 ms doesn't move the clock: the deadline counts from the
  // last accepted input, so it locks on time even though a throttled call came later.
  h.advance(life - 300);
  h.gate.deviceActivity();
  h.advance(299);
  h.gate.deviceActivity();
  h.advance(life - 300);
  h.gate.heartbeat('off');
  assert.ok(!h.gate.covered, 'positive control: 1 ms before the deadline');
  // With the input gone, the deadline still locks, as it would for an idle dashboard.
  h.advance(1);
  h.gate.heartbeat('off');
  assert.ok(h.gate.covered, 'the throttled call did not extend the deadline');
  assert.strictEqual(h.messages.filter(m => m.type === 'dashboardLock.lock').length, 1);
});

asyncCase('forwarded tile input never reveals or unlocks a covered dashboard and is a no-op outside device mode', async () => {
  const h = deviceHarness(false);
  await Promise.resolve();
  await h.gate.refresh();
  h.gate.deviceActivity();
  h.state(true, false);
  assert.ok(h.gate.covered);
  h.gate.deviceActivity();
  h.gate.heartbeat('off');
  assert.ok(h.gate.covered, 'locked stays locked');
  h.state(true, true);
  assert.ok(!h.gate.covered);
  const button = addStaticElement(h.document, 'button', { 'data-sol-lock-now': '' });
  h.document.dispatchEvent(event('click', { target: button }));
  assert.ok(h.gate.covered);
  h.advance(1000);
  h.gate.deviceActivity();
  h.gate.heartbeat('off');
  assert.ok(h.gate.covered, 'a lock-now cover stays covered');
  const locks = h.messages.filter(m => m.type === 'dashboardLock.lock').length;
  h.state(false, false);
  h.gate.deviceActivity();
  h.advance(600000);
  h.gate.deviceActivity();
  assert.strictEqual(h.messages.filter(m => m.type === 'dashboardLock.lock').length, locks,
    'outside device mode it sends nothing');
});

asyncCase('PIN-free normal boot negotiates policy and device-only lock covers the existing view', async () => {
  const h = deviceHarness(false);
  await Promise.resolve();
  await h.gate.refresh();
  assert.strictEqual(h.messages.length, 1);
  assert.deepStrictEqual([h.messages[0].type, h.messages[0].version, h.messages[0].pinEnabled,
    h.messages[0].timeoutSeconds], ['dashboardLock.policy', 1, false, 300]);
  h.state(false, false);
  h.gate.openDeviceSettings();
  assert.strictEqual(h.messages.at(-1).type, 'dashboardLock.openSettings');
  h.state(true, false);
  assert.ok(h.gate.covered);
  h.state(true, true);
  assert.ok(!h.gate.covered && h.gate.enabled);
  const button = addStaticElement(h.document, 'button', { 'data-sol-lock-now': '' });
  h.document.dispatchEvent(event('click', { target: button }));
  assert.ok(h.gate.covered);
  assert.strictEqual(h.messages.at(-1).type, 'dashboardLock.lock');
  h.state(true, true);
  h.advance(300000);
  h.gate.heartbeat('off');
  assert.ok(h.gate.covered);
  assert.strictEqual(h.messages.filter(m => m.type === 'dashboardLock.lock').length, 2);
  h.state(false, false);
  assert.strictEqual(h.gate.covered, false);
});

asyncCase('an initially hidden WebView receives policy before it can present its native fallback', async () => {
  const h = deviceHarness(true, mapStorage(), true);
  await h.gate.refresh();
  assert.deepStrictEqual(h.messages.map(m => m.type), ['dashboardLock.policy']);
  assert.strictEqual(h.messages[0].pinEnabled, true);
  h.state(true, true);
  assert.ok(h.gate.covered && !h.booted());
  h.document.hidden = false;
  h.document.dispatchEvent(event('visibilitychange'));
  await h.gate.refresh();
  assert.strictEqual(h.messages.length, 2);
  assert.ok(h.gate.covered && !h.booted());
  h.state(false, false);
  assert.ok(h.gate.covered && !h.form.hidden, 'host can hand the visible page back to the journal PIN');
});

asyncCase('device admission boots only its document and restores only after current host state', async () => {
  const storage = mapStorage();
  const h = deviceHarness(true, storage);
  await h.gate.refresh();
  h.state(true, true);
  assert.ok(h.booted() && !h.gate.covered);
  assert.strictEqual(storage.getItem('solstone:dashboard-grant:one'), null);
  const sibling = dashboardLockHarness(true, { storage });
  await sibling.window.solDashboardLock.refresh();
  assert.ok(sibling.window.solDashboardLock.covered);
  h.window.dispatchEvent(event('pagehide'));
  h.window.dispatchEvent({ type: 'pageshow', persisted: true });
  await h.gate.refresh();
  assert.ok(h.gate.covered);
  assert.strictEqual(h.messages.filter(m => m.type === 'dashboardLock.policy').length, 2);
  h.state(true, false);
  assert.ok(h.gate.covered);
  h.state(true, true);
  assert.strictEqual(h.gate.covered, false);
  h.gate.deviceScreenLocked();
  h.gate.heartbeat(h.policy.revision);
  assert.ok(h.gate.covered);
  assert.deepStrictEqual(h.verified, []);
});

asyncCase('screen lock supersedes a PIN receipt in flight and an earlier PIN admission', async () => {
  const storage = mapStorage();
  const h = deviceHarness(true, storage);
  await h.gate.refresh();
  h.state(false, false);
  const enter = () => { h.pin.value = '06'; return h.form.listeners.submit[0](event('submit')); };
  await enter();
  assert.strictEqual(h.gate.covered, false);
  h.gate.deviceScreenLocked();
  h.gate.heartbeat(h.policy.revision);
  assert.ok(h.gate.covered);
  const reloaded = dashboardLockHarness(true, { storage });
  await reloaded.window.solDashboardLock.refresh();
  assert.ok(reloaded.window.solDashboardLock.covered);
  const pending = enter();
  h.gate.deviceScreenLocked();
  await pending;
  assert.ok(h.gate.covered);
  await enter();
  assert.strictEqual(h.gate.covered, false);
});

asyncCase('the page is told once each time its PIN is needed: a lock or a grant that ran out, never a cover', async () => {
  const enter = h => { h.pin.value = '06'; return h.form.listeners.submit[0](event('submit')); };
  const h = dashboardLockHarness(true, { storage: mapStorage() });
  const gate = h.window.solDashboardLock;
  let needed = 0;
  await gate.refresh();
  await enter(h);
  h.window.addEventListener('sol-dashboard-pin-needed', () => { needed += 1; });
  // A cover is not that.
  assert.strictEqual(await gate.beforeNavigation(), 'open');
  assert.strictEqual(needed, 0);
  for (let time = 1; time <= 2; time += 1) {
    h.advance(300000);
    gate.heartbeat(h.policy.revision);
    assert.ok(gate.covered, 'positive control: the expired grant covers');
    gate.heartbeat(h.policy.revision);
    assert.strictEqual(needed, time, 'said once');
    await enter(h);
    assert.strictEqual(gate.covered, false);
  }
  h.document.dispatchEvent(event('click', { target: addStaticElement(h.document, 'button', { 'data-sol-lock-now': '' }) }));
  assert.ok(gate.covered);
  assert.strictEqual(needed, 3);
  await enter(h);
  // A move that finds it out itself loads the page the PIN opens, so nothing
  // may end that move.
  h.advance(300000);
  assert.strictEqual(await gate.beforeNavigation(), 'locked');
  assert.strictEqual(needed, 3);
});

asyncCase('lock-engaged fires on a real lock and never on a cover, an idle expiry or a policy change', async () => {
  const count = h => {
    const seen = { locked: 0, engaged: 0 };
    h.window.addEventListener('sol-dashboard-locked', () => seen.locked++);
    h.window.addEventListener('sol-dashboard-lock-engaged', () => seen.engaged++);
    return seen;
  };
  const enter = h => { h.pin.value = '06'; return h.form.listeners.submit[0](event('submit')); };
  const lockNow = h => h.document.dispatchEvent(event('click', {
    target: addStaticElement(h.document, 'button', { 'data-sol-lock-now': '' }) }));
  const pinTab = async storage => {
    const h = dashboardLockHarness(true, { storage });
    const seen = count(h);
    await h.window.solDashboardLock.refresh();
    return { h, seen, gate: h.window.solDashboardLock };
  };

  // Covers are not locks: navigation and page hide, PIN mode.
  const a = await pinTab(mapStorage());
  await enter(a.h);
  assert.strictEqual(a.gate.covered, false);
  await a.gate.beforeNavigation();
  a.h.window.dispatchEvent(event('pagehide'));
  assert.ok(a.seen.locked >= 2, 'positive control: navigation and page hide both cover');
  assert.strictEqual(a.seen.engaged, 0, 'a cover is not a lock');

  // A PIN grant expiring is an idle cover, not a lock.
  const e = await pinTab(mapStorage());
  await enter(e.h);
  assert.strictEqual(e.gate.covered, false);
  const eBefore = e.seen.locked;
  e.h.advance(300000);
  e.gate.heartbeat(e.h.policy.revision);
  assert.ok(e.gate.covered && e.seen.locked === eBefore + 1, 'positive control: the expired grant covers');
  assert.strictEqual(e.seen.engaged, 0, 'idle expiry is not a lock');

  // Lock-now in tab B; sibling C hears the grant removal first, then the lock notice.
  const shared = mapStorage();
  const b = await pinTab(shared);
  assert.ok(b.gate.covered);
  await enter(b.h);
  assert.strictEqual(b.gate.covered, false);
  const c = await pinTab(shared);
  assert.strictEqual(c.gate.covered, false, 'the sibling shares B\'s grant');
  lockNow(b.h);
  assert.ok(b.gate.covered);
  assert.strictEqual(b.seen.engaged, 1, 'PIN lock-now engages');
  c.h.window.dispatchEvent({ type: 'storage', key: 'solstone:dashboard-grant:one' });
  assert.ok(c.gate.covered, 'the grant removal already covers the sibling');
  assert.strictEqual(c.seen.engaged, 0, 'losing the grant alone is not the lock');
  c.h.window.dispatchEvent({ type: 'storage', key: 'solstone:dashboard-policy' });
  assert.strictEqual(c.seen.engaged, 1, 'the lock notice engages a sibling that is already covered');

  // A policy change notice covers but does not engage.
  const gStorage = mapStorage();
  const g = await pinTab(gStorage);
  await enter(g.h);
  assert.strictEqual(g.gate.covered, false);
  const gBefore = g.seen.locked;
  gStorage.setItem('solstone:dashboard-policy',
    JSON.stringify({ journal: 'one', revision: 'new', action: 'changed', event: 1 }));
  g.h.window.dispatchEvent({ type: 'storage', key: 'solstone:dashboard-policy' });
  assert.ok(g.gate.covered && g.seen.locked === gBefore + 1, 'positive control: the change notice covers');
  assert.strictEqual(g.seen.engaged, 0, 'a policy change is not a lock');

  // Device mode: page hide covers without engaging.
  const dh = deviceHarness(false);
  const seenDh = count(dh);
  await Promise.resolve();
  await dh.gate.refresh();
  dh.state(true, true);
  assert.ok(!dh.gate.covered);
  const dhBefore = seenDh.locked;
  dh.window.dispatchEvent(event('pagehide'));
  assert.ok(dh.gate.covered && seenDh.locked === dhBefore + 1, 'positive control: device page hide covers');
  assert.strictEqual(seenDh.engaged, 0, 'a device-mode cover is not a lock');

  // Device mode: lock-now and the idle deadline both engage.
  const d = deviceHarness(false);
  const seenD = count(d);
  await Promise.resolve();
  await d.gate.refresh();
  d.state(true, true);
  assert.ok(!d.gate.covered);
  lockNow(d);
  assert.strictEqual(seenD.engaged, 1, 'device lock-now engages');
  d.state(true, true);
  d.advance(300000);
  d.gate.heartbeat('off');
  assert.ok(d.gate.covered);
  assert.strictEqual(seenD.engaged, 2, 'the device idle deadline engages');
});

asyncCase('an import-only v2 adapter keeps ordinary PIN admission', async () => {
  const host = { version: 2, types: ['import.pick'], send() { assert.fail('unexpected host message'); } };
  const h = dashboardLockHarness(true, { host });
  await h.window.solDashboardLock.refresh();
  assert.strictEqual(h.window.solDashboardLock.deviceSupported, false);
  assert.ok(h.window.solDashboardLock.covered);
});

asyncCase('deviceState updates deviceSupported and deviceEnabled and fires sol-dashboard-policy on pause and clamp', async () => {
  const h = deviceHarness(false);
  await h.gate.refresh();
  let events = 0;
  h.window.addEventListener('sol-dashboard-policy', () => { events++; });
  h.gate.deviceState({ version: 1, supported: true, enabled: true, unlocked: true });
  assert.strictEqual(h.gate.deviceSupported, true);
  assert.strictEqual(h.gate.deviceEnabled, true);
  assert.strictEqual(h.gate.covered, false);
  assert.strictEqual(events, 1);

  // Device lock lost while switch stays on (paused): supported stays true, enabled becomes false.
  h.gate.deviceState({ version: 1, supported: true, enabled: false, unlocked: false });
  assert.strictEqual(h.gate.deviceSupported, true);
  assert.strictEqual(h.gate.deviceEnabled, false);
  assert.strictEqual(h.gate.covered, false);
  assert.strictEqual(events, 2);

  // Clamping: supported: false forces deviceEnabled: false even if enabled: true is passed.
  h.gate.deviceState({ version: 1, supported: false, enabled: true, unlocked: true });
  assert.strictEqual(h.gate.deviceSupported, false);
  assert.strictEqual(h.gate.deviceEnabled, false);
  assert.strictEqual(events, 3);

  // No-PIN host pause sequence with deviceScreenLocked() followed by deviceState ends uncovered.
  h.gate.deviceState({ version: 1, supported: true, enabled: true, unlocked: true });
  h.gate.deviceScreenLocked();
  h.gate.deviceState({ version: 1, supported: true, enabled: false, unlocked: false });
  assert.strictEqual(h.gate.covered, false);
  assert.strictEqual(h.gate.deviceSupported, true);
  assert.strictEqual(h.gate.deviceEnabled, false);
});

asyncCase('dashboard keypad preserves leading zeroes and submits only on explicit form submission', async () => {
  const { window, policy, pin, form, verified } = dashboardLockHarness();
  window.solDashboardLock.changed(policy);
  assert.strictEqual(pin.hasAttribute('maxlength'), false);
  assert.ok(form.querySelector('button[type="submit"]'), 'hardware Enter and the keypad use native form submission');
  for (const digits of ['0', '0000000012345678901234567890']) {
    window.solDashboardLock.lock();
    const before = verified.length;
    for (const digit of digits) {
      pin.value += digit;
      pin.dispatchEvent(event('input'));
    }
    assert.strictEqual(verified.length, before, 'typing alone never submits');
    await form.listeners.submit[0](event('submit'));
    assert.strictEqual(verified.at(-1), digits);
    assert.strictEqual(window.solDashboardLock.covered, false);
  }
});

asyncCase('a cold lock screen notices a local reset without starting the workspace or disturbing PIN entry', async () => {
  const h = dashboardLockHarness(true);
  await h.window.solDashboardLock.refresh();
  h.pin.value = '001';
  const poll = () => [...h.timers.values()].find(row => row.ms === 5000).fn();
  await poll();
  assert.strictEqual(h.pin.value, '001');
  assert.strictEqual(h.window.solDashboardLock.covered, true);
  assert.strictEqual(h.booted(), false);
  h.policy.enabled = false;
  h.policy.revision = 'off';
  await poll();
  assert.strictEqual(h.booted(), true);
  assert.strictEqual(h.window.solDashboardLock.covered, false);
});

asyncCase('the saving tab keeps its admission when the journal broadcasts the new revision before its receipt arrives', async () => {
  const h = dashboardLockHarness();
  const gate = h.window.solDashboardLock;
  gate.changed({ ...h.policy, enabled: false, revision: 'off' });
  const write = gate.beginSettingsWrite();
  gate.heartbeat(h.policy.revision);
  assert.strictEqual(gate.covered, false, 'the heartbeat cannot clear the saving form');
  gate.changed(h.policy, write);
  write.finish();
  await gate.refresh();
  assert.strictEqual(gate.enabled, true);
  assert.strictEqual(gate.covered, false, 'the writing tab remains admitted');
  assert.strictEqual(h.document.getElementById('dashboard-lock-words').textContent, 'localhost:8123');
});

asyncCase('a failed Settings write rechecks a revision broadcast while its receipt was pending', async () => {
  const h = dashboardLockHarness();
  const gate = h.window.solDashboardLock;
  gate.changed({ ...h.policy, enabled: false, revision: 'off' });
  // The page asked once as it loaded.
  const asked = h.requests.length;
  const write = gate.beginSettingsWrite();
  gate.heartbeat(h.policy.revision);
  write.finish();
  assert.deepStrictEqual(h.requests.slice(asked), ['/api/dashboard-lock']);
  await gate.refresh();
  assert.strictEqual(gate.covered, true, 'a failed write grants no admission');
});

asyncCase('a Settings write deadline aborts its request and independently rechecks the journal', async () => {
  const h = dashboardLockHarness();
  const gate = h.window.solDashboardLock;
  gate.changed({ ...h.policy, enabled: false, revision: 'off' });
  // The page asked once as it loaded.
  const asked = h.requests.length;
  const write = gate.beginSettingsWrite();
  // The last one: what the page asked has a deadline too.
  [...h.timers.values()].filter(row => row.ms === 8000).at(-1).fn();
  assert.strictEqual(write.signal.aborted, true);
  assert.deepStrictEqual(h.requests.slice(asked), ['/api/dashboard-lock']);
  await gate.refresh();
  assert.strictEqual(gate.covered, true);
});

testCase('external-navigation carries configured portal language on clicks, rewrites, and switches cleanly', () => {
  const harness = createHarness({ capable: true });
  const outside = harness.window.solstoneOutside;
  assert.strictEqual(outside.portalLanguage(), null);

  const signed = 'https://services.solstone.app/enable/spp?nonce=abc&assertion=a%2Fb%3D&next=%2Fx%3Fy%3D1&next_sig=sig%2B2#top';
  assert.strictEqual(outside.portalUrl(signed), signed);

  assert.strictEqual(outside.setPortalLanguage('mr'), 'mr');
  assert.strictEqual(outside.portalUrl('https://services.solstone.app/support'), 'https://services.solstone.app/support?lang=mr');

  assert.strictEqual(outside.setPortalLanguage('my'), 'my');
  assert.strictEqual(outside.portalUrl('https://services.solstone.app/support'), 'https://services.solstone.app/support?lang=my');
  assert.strictEqual(outside.portalUrl('https://services.solstone.app'), 'https://services.solstone.app?lang=my');
  assert.strictEqual(outside.portalUrl('https://services.solstone.app:443/support'), 'https://services.solstone.app:443/support?lang=my');
  assert.strictEqual(outside.portalUrl('https://SERVICES.solstone.app/support'), 'https://SERVICES.solstone.app/support?lang=my');
  assert.strictEqual(outside.portalUrl(signed), `${signed.replace('#top', '')}&lang=my#top`);
  assert.strictEqual(outside.portalUrl('https://services.solstone.app/support?'), 'https://services.solstone.app/support?lang=my');
  assert.strictEqual(outside.portalUrl('https://services.solstone.app/support?a=1&'), 'https://services.solstone.app/support?a=1&lang=my');
  assert.strictEqual(outside.portalUrl('https://services.solstone.app/support?language=en&erlang=1'), 'https://services.solstone.app/support?language=en&erlang=1&lang=my');
  assert.strictEqual(outside.portalUrl('https://services.solstone.app/handoff-help'), 'https://services.solstone.app/handoff-help?lang=my');
  assert.strictEqual(outside.portalUrl('https://services.solstone.app/admin-guide'), 'https://services.solstone.app/admin-guide?lang=my');

  // Negative twins stay byte-identical.
  for (const unchanged of [
    'https://services.solstone.app/support?lang=fr',
    'https://services.solstone.app/support?LANG=fr',
    'https://services.solstone.app/support?lang',
    'https://services.solstone.app/support?lang=',
    'https://services.solstone.app/handoff/spp?nonce=1',
    'https://services.solstone.app/spp',
    'https://services.solstone.app/push/dispatch',
    'https://services.solstone.app/api/status',
    'https://services.solstone.app/internal/health',
    'https://services.solstone.app/admin',
    'HTTPS://services.solstone.app/support',
    'http://services.solstone.app/support',
    'https://services.solstone.app:8443/support',
    'https://user@services.solstone.app/support',
    'https://services.solstone.app.evil.example/support',
    'https://support.solstone.app/',
    'https://solstone.app/',
  ]) {
    assert.strictEqual(outside.portalUrl(unchanged), unchanged, unchanged);
  }

  // Without a portal language, links name none.
  assert.strictEqual(outside.setPortalLanguage('zh-hans'), 'zh-hans');
  assert.strictEqual(outside.portalUrl('https://services.solstone.app/support'), 'https://services.solstone.app/support?lang=zh-hans');
  assert.strictEqual(outside.setPortalLanguage(null), null);
  assert.strictEqual(outside.portalUrl('https://services.solstone.app/support'), 'https://services.solstone.app/support');
  assert.strictEqual(outside.setPortalLanguage(undefined), null);
  assert.strictEqual(outside.setPortalLanguage('my'), 'my');

  // Static workspace anchor + dynamically rendered anchor (verifies zero base-href poisoning).
  const staticAnchor = harness.document.createElement('a');
  staticAnchor.setAttribute('href', 'https://services.solstone.app/support');
  const dynamicAnchor = harness.document.createElement('a');
  outside.setPortalHref(dynamicAnchor, 'https://services.solstone.app/services/backup');
  const signedOutsideAnchor = harness.document.createElement('a');
  signedOutsideAnchor.setAttribute('data-solstone-outside', '');
  signedOutsideAnchor.setAttribute('href', signed);
  const thirdPartyAnchor = harness.document.createElement('a');
  thirdPartyAnchor.setAttribute('href', 'https://support.solstone.app/');
  harness.document.body.appendChild(staticAnchor);
  harness.document.body.appendChild(dynamicAnchor);
  harness.document.body.appendChild(signedOutsideAnchor);
  harness.document.body.appendChild(thirdPartyAnchor);

  // workspace:mounted rewrites static anchors and leaves dynamic base intact.
  harness.document.dispatchEvent(new harness.window.CustomEvent('workspace:mounted', { detail: { appName: 'support' } }));
  assert.strictEqual(staticAnchor.getAttribute('href'), 'https://services.solstone.app/support?lang=my');
  assert.strictEqual(dynamicAnchor.getAttribute('href'), 'https://services.solstone.app/services/backup?lang=my');
  assert.strictEqual(signedOutsideAnchor.getAttribute('href'), `${signed.replace('#top', '')}&lang=my#top`);
  assert.strictEqual(thirdPartyAnchor.getAttribute('href'), 'https://support.solstone.app/');

  // Switching back to English reverts BOTH static and dynamically rendered anchors cleanly.
  outside.setPortalLanguage(null);
  assert.strictEqual(staticAnchor.getAttribute('href'), 'https://services.solstone.app/support');
  assert.strictEqual(dynamicAnchor.getAttribute('href'), 'https://services.solstone.app/services/backup');
  assert.strictEqual(signedOutsideAnchor.getAttribute('href'), signed);

  // Switching to French updates all three to ?lang=fr.
  outside.setPortalLanguage('fr');
  assert.strictEqual(staticAnchor.getAttribute('href'), 'https://services.solstone.app/support?lang=fr');
  assert.strictEqual(dynamicAnchor.getAttribute('href'), 'https://services.solstone.app/services/backup?lang=fr');

  // Clicking a plain anchor (without data-solstone-outside) under capableHost rewrites href
  // in place WITHOUT preventDefault or location.assign.
  outside.setPortalLanguage('my');
  const latePlain = harness.document.createElement('a');
  latePlain.setAttribute('href', 'https://services.solstone.app/confidential-processing');
  const assigned = [];
  harness.window.location.assign = (url) => { assigned.push(url); };
  let plainPrevented = false;
  const plainEvent = {
    type: 'click',
    target: { closest: (sel) => (sel === 'a[href]' ? latePlain : null) },
    preventDefault() { plainPrevented = true; },
  };
  harness.document.dispatchEvent(plainEvent);
  assert.strictEqual(latePlain.getAttribute('href'), 'https://services.solstone.app/confidential-processing?lang=my');
  assert.strictEqual(plainPrevented, false);
  assert.deepStrictEqual(assigned, []);

  // Clicking a data-solstone-outside anchor with an existing query navigates to the decorated URL.
  let outsidePrevented = false;
  const outsideEvent = {
    type: 'click',
    target: { closest: (sel) => (sel === 'a[data-solstone-outside]' || sel === 'a[href]' ? signedOutsideAnchor : null) },
    preventDefault() { outsidePrevented = true; },
  };
  harness.document.dispatchEvent(outsideEvent);
  assert.strictEqual(outsidePrevented, true);
  assert.deepStrictEqual(assigned, [`${signed.replace('#top', '')}&lang=my#top`]);

  // navigateReserved and openDelayed decorate portal URLs too.
  outside.navigateReserved({ kind: 'native' }, 'https://services.solstone.app/enable/backup?nonce=n1&intent=restore-v2');
  outside.openDelayed('https://services.solstone.app/services/solstone-me');
  assert.deepStrictEqual(assigned.slice(1), [
    'https://services.solstone.app/enable/backup?nonce=n1&intent=restore-v2&lang=my',
    'https://services.solstone.app/services/solstone-me?lang=my',
  ]);
});

asyncCase('protected reveal preloads shell.js and waits for all data-dashboard-boot-before scripts in order', async () => {
  const beforeUrls = [
    '/static/0123456789abcdef/journal-catalog/en-US.js',
    '/static/0123456789abcdef/journal-catalog/my.js',
    '/static/0123456789abcdef/journal-catalog.js',
  ];
  let away = true;
  const h = dashboardLockHarness(true, { bootBefore: beforeUrls, pageAnswers: async () => !away });
  await h.window.solDashboardLock.refresh();
  h.pin.value = '06';
  await h.form.listeners.submit[0](event('submit'));
  assert.strictEqual(h.window.solDashboardLock.covered, false);
  assert.ok(h.booted());
  // Those files can hang too, so the page watches until the code is there.
  delete h.window.apiJson;
  assert.deepStrictEqual(h.watched.map((came) => came()), [false]);
  h.window.apiJson = () => {};
  assert.strictEqual(h.watched[0](), true);
  delete h.window.apiJson;

  // Preload link is appended BEFORE any before-script fires onload.
  const links = h.document.head.children.filter(el => el.tagName === 'LINK');
  assert.strictEqual(links.length, 1);
  assert.strictEqual(links[0].rel, 'preload');
  assert.strictEqual(links[0].as, 'script');
  assert.strictEqual(links[0].href, '/static/test-boot.js');

  const scriptsBeforeLoad = h.document.head.children.filter(el => el.tagName === 'SCRIPT');
  assert.deepStrictEqual(scriptsBeforeLoad.map(s => s.src), beforeUrls);
  assert.ok(scriptsBeforeLoad.every(s => s.async === false));

  // Out-of-order onload must not append shell.js until the last remaining script finishes.
  scriptsBeforeLoad[2].onload();
  scriptsBeforeLoad[0].onload();
  assert.strictEqual(
    h.document.head.children.filter(el => el.tagName === 'SCRIPT' && el.src === '/static/test-boot.js').length,
    0,
    'boot script must wait until all before scripts load'
  );
  scriptsBeforeLoad[1].onload();
  const bootScripts = h.document.head.children.filter(el => el.tagName === 'SCRIPT' && el.src === '/static/test-boot.js');
  assert.strictEqual(bootScripts.length, 1);
  assert.strictEqual(bootScripts[0].async, false);

  // If bootSrc itself subsequently fires onerror, bootFailed latches offline recovery.
  bootScripts[0].onerror();
  assert.strictEqual(h.window.solDashboardLock.covered, true);
  assert.strictEqual(h.document.getElementById('dashboard-lock-offline').hidden, false);
  assert.strictEqual(h.form.hidden, true);
  h.window.dispatchEvent(event('online'));
  await h.window.solDashboardLock.refresh();
  assert.strictEqual(h.window.solDashboardLock.covered, true);
  assert.strictEqual(h.document.getElementById('dashboard-lock-offline').hidden, false);
  const fetchesBeforeRetry = h.requests.length;
  const retry = h.document.getElementById('dashboard-lock-retry');
  retry.dispatchEvent(event('click'));
  await settle();
  assert.strictEqual(h.reloads(), 0, 'while the journal is away the lock keeps its page and its offer');
  assert.strictEqual(h.window.solDashboardLock.covered, true);
  away = false;
  retry.dispatchEvent(event('click'));
  await settle();
  assert.strictEqual(h.reloads(), 1);
  assert.strictEqual(h.requests.length, fetchesBeforeRetry, 'retry after boot failure reloads instead of refreshing');
});

asyncCase('protected boot-before failure aborts shell.js, moves focus off hidden pin, and latches offline across concurrent refreshes', async () => {
  const beforeUrls = [
    '/static/0123456789abcdef/journal-catalog/en-US.js',
    '/static/0123456789abcdef/journal-catalog.js',
  ];
  const pendingFetches = [];
  const host = {
    version: 2,
    types: ['dashboardLock.policy', 'dashboardLock.openSettings', 'dashboardLock.lock'],
    send() {},
  };
  let mode = 'immediate';
  const h = dashboardLockHarness(true, {
    host,
    bootBefore: beforeUrls,
    fetch: (url, opts) => {
      if (url.endsWith('/verify')) {
        return Promise.resolve({ status: 200, json: async () => ({ ...h.policy }) });
      }
      if (mode === 'hold') {
        return new Promise((resolve) => pendingFetches.push(resolve));
      }
      return Promise.resolve({ status: 200, json: async () => ({ ...h.policy }) });
    },
  });
  const gate = h.window.solDashboardLock;
  await gate.refresh();
  h.pin.focus();
  assert.strictEqual(h.document.activeElement, h.pin);
  h.pin.value = '06';
  await h.form.listeners.submit[0](event('submit'));

  // Start an in-flight refresh (via visibility resume) while before scripts are downloading.
  mode = 'hold';
  h.document.hidden = true;
  h.document.dispatchEvent(event('visibilitychange'));
  h.document.hidden = false;
  h.document.dispatchEvent(event('visibilitychange'));
  assert.strictEqual(pendingFetches.length, 1, 'refresh is in flight');
  // Put focus back on pin beforehand to verify cover() moves focus off hidden pin.
  h.pin.focus();

  const beforeScripts = h.document.head.children.filter(el => el.tagName === 'SCRIPT');
  assert.strictEqual(beforeScripts.length, 2);
  beforeScripts[0].onerror();
  beforeScripts[1].onload();

  // bootSrc must never be appended and focus must leave hidden pin.
  assert.strictEqual(
    h.document.head.children.filter(el => el.tagName === 'SCRIPT' && el.src === '/static/test-boot.js').length,
    0
  );
  assert.notStrictEqual(h.document.activeElement, h.pin);
  assert.strictEqual(gate.covered, true);
  assert.strictEqual(h.document.getElementById('dashboard-lock-offline').hidden, false);
  assert.strictEqual(h.form.hidden, true);

  // Resolving the in-flight refresh with 200 OK must not clear offline or uncover.
  pendingFetches.shift()({ status: 200, json: async () => ({ ...h.policy }) });
  await Promise.resolve();
  await Promise.resolve();
  assert.strictEqual(gate.covered, true);
  assert.strictEqual(h.document.getElementById('dashboard-lock-offline').hidden, false);
  assert.strictEqual(h.form.hidden, true);

  // changed(), deviceState(unlocked), online, visibility resume, and refresh() all stay latched.
  gate.changed({ ...h.policy, revision: 'newer' });
  gate.deviceState({ version: 1, supported: true, enabled: true, unlocked: true });
  mode = 'immediate';
  h.window.dispatchEvent(event('online'));
  h.document.hidden = true;
  h.document.dispatchEvent(event('visibilitychange'));
  h.document.hidden = false;
  h.document.dispatchEvent(event('visibilitychange'));
  await gate.refresh();
  assert.strictEqual(gate.covered, true);
  assert.strictEqual(h.document.getElementById('dashboard-lock-offline').hidden, false);
  assert.strictEqual(h.form.hidden, true);

  // Sibling check: in-flight dashboard_lock_invalid response also stays latched with offline visible.
  const pendingInvalid = [];
  let holdInvalid = false;
  const h2 = dashboardLockHarness(true, {
    bootBefore: beforeUrls,
    fetch: (url) => {
      if (url.endsWith('/verify')) {
        return Promise.resolve({ status: 200, json: async () => ({ ...h2.policy }) });
      }
      if (holdInvalid) {
        return new Promise((resolve) => pendingInvalid.push(resolve));
      }
      return Promise.resolve({ status: 200, json: async () => ({ ...h2.policy }) });
    },
  });
  await h2.window.solDashboardLock.refresh();
  h2.pin.value = '06';
  await h2.form.listeners.submit[0](event('submit'));
  holdInvalid = true;
  h2.document.hidden = true;
  h2.document.dispatchEvent(event('visibilitychange'));
  h2.document.hidden = false;
  h2.document.dispatchEvent(event('visibilitychange'));
  assert.strictEqual(pendingInvalid.length, 1);
  h2.document.head.children.filter(el => el.tagName === 'SCRIPT')[0].onerror();
  pendingInvalid.shift()({ status: 500, json: async () => ({ reason_code: 'dashboard_lock_invalid' }) });
  await Promise.resolve();
  await Promise.resolve();
  assert.strictEqual(h2.window.solDashboardLock.covered, true);
  assert.strictEqual(h2.document.getElementById('dashboard-lock-offline').hidden, false);
  assert.strictEqual(h2.form.hidden, true);

  // Clicking retry invokes location.reload() without issuing another fetch.
  const fetchesBefore = h.requests.length;
  h.document.getElementById('dashboard-lock-retry').dispatchEvent(event('click'));
  await settle();
  assert.strictEqual(h.reloads(), 1);
  assert.strictEqual(h.requests.length, fetchesBefore);
});

asyncCase('status_pane recovers /api/system/status and /api/shell/badges immediately on reconnect without boot double-fetch or stale regression', async () => {
  const statusRequests = [];
  let badgeFetches = 0;
  let statusMode = 'ok';
  let holdStatus = false;
  let releaseHeldStatus = null;
  const connHandlers = [];

  const harness = createHarness();
  harness.window.fetch = (url) => {
    const key = String(url);
    if (key === '/api/system/status') {
      const idx = statusRequests.length + 1;
      statusRequests.push(idx);
      if (holdStatus) {
        holdStatus = false;
        return new Promise((resolve) => {
          releaseHeldStatus = () => resolve({ ok: false, status: 503, json: async () => null });
        });
      }
      if (statusMode === 'fail') {
        return Promise.resolve({ ok: false, status: 503, json: async () => null });
      }
      return Promise.resolve({
        ok: true,
        status: 200,
        json: async () => ({ capture: { status: 'active', clients: [] }, version: { current: '2.0.0' }, ok: true }),
      });
    }
    if (key === '/api/shell/badges') {
      badgeFetches += 1;
      if (statusMode === 'fail') {
        return Promise.resolve({ ok: false, status: 503, json: async () => null });
      }
      return Promise.resolve({
        ok: true,
        status: 200,
        json: async () => ({ home: { issues: 0, severity: null }, curation: 0, import: 0 }),
      });
    }
    return Promise.resolve({ ok: true, status: 200, json: async () => ({}) });
  };
  harness.context.fetch = harness.window.fetch;
  harness.window.solShellData = harness.shell;
  renderChrome(harness, 'home');
  harness.window.appEvents = {
    statusLabel: 'connected',
    listen() {},
    onConnectionState(fn) {
      connHandlers.push(fn);
      return () => {};
    },
  };
  harness.context.appEvents = harness.window.appEvents;
  harness.window.setInterval = () => 0;
  const scheduledTimers = [];
  const realSetTimeout = harness.window.setTimeout;
  harness.window.setTimeout = (fn, ms) => {
    if (ms >= 1500 && ms <= 10000) {
      const id = scheduledTimers.length + 1;
      scheduledTimers.push({ id, fn, ms, cleared: false });
      return id;
    }
    return realSetTimeout(fn, ms);
  };
  harness.window.clearTimeout = (id) => {
    const entry = scheduledTimers.find((t) => t.id === id);
    if (entry) entry.cleared = true;
  };
  harness.context.setTimeout = harness.window.setTimeout;
  harness.context.clearTimeout = harness.window.clearTimeout;

  vm.runInContext(
    fs.readFileSync(path.join(crateDir, 'assets/static/status_pane.js'), 'utf8'),
    harness.context,
    { filename: 'status_pane.js' },
  );

  await new Promise((resolve) => setTimeout(resolve, 30));
  assert.strictEqual(connHandlers.length, 1);
  const emitConn = connHandlers[0];

  // Healthy initial boot connecting -> connected must NOT double-fetch status or badges or arm deferred timers.
  assert.strictEqual(statusRequests.length, 1);
  assert.strictEqual(badgeFetches, 1);
  assert.strictEqual(scheduledTimers.length, 0);
  emitConn({ connected: false, state: 'connecting' });
  emitConn({ connected: true, state: 'connected' });
  await new Promise((resolve) => setTimeout(resolve, 20));
  assert.strictEqual(statusRequests.length, 1, 'healthy first connect does not re-fetch /api/system/status');
  assert.strictEqual(badgeFetches, 1, 'healthy first connect does not re-fetch /api/shell/badges');
  assert.strictEqual(scheduledTimers.length, 0, 'healthy first connect arms no deferred badge refresh timer');
  assert.strictEqual(harness.chrome.getBadge('home'), null);

  // Disconnect must NOT fire doomed fetches or arm badge cooldown timers.
  emitConn({ connected: false, state: 'disconnected' });
  await new Promise((resolve) => setTimeout(resolve, 20));
  assert.strictEqual(statusRequests.length, 1, 'disconnect does not fetch /api/system/status');
  assert.strictEqual(badgeFetches, 1, 'disconnect does not fetch /api/shell/badges');
  assert.strictEqual(scheduledTimers.length, 0, 'disconnect arms no deferred badge refresh timer');

  // Simulate an outage poll pinning the uncertain '!' badge on home, then reconnect.
  statusMode = 'fail';
  emitConn({ connected: true, state: 'connected' });
  await new Promise((resolve) => setTimeout(resolve, 20));
  assert.strictEqual(statusRequests.length, 2);
  assert.strictEqual(badgeFetches, 2);
  assert.strictEqual(harness.chrome.getBadge('home')?.marker, '!');

  // Reconnect with healthy server immediately clears the '!' badge without waiting 60s.
  emitConn({ connected: false, state: 'disconnected' });
  statusMode = 'ok';
  emitConn({ connected: true, state: 'connected' });
  await new Promise((resolve) => setTimeout(resolve, 20));
  assert.strictEqual(statusRequests.length, 3);
  assert.strictEqual(badgeFetches, 3);
  assert.strictEqual(harness.chrome.getBadge('home'), null, 'reconnect clears uncertain home badge immediately');

  // Out-of-order stale /api/system/status failure must not overwrite a newer reconnect success.
  emitConn({ connected: false, state: 'disconnected' });
  holdStatus = true;
  emitConn({ connected: true, state: 'connected' });
  assert.strictEqual(typeof releaseHeldStatus, 'function');
  emitConn({ connected: false, state: 'disconnected' });
  emitConn({ connected: true, state: 'connected' });
  await new Promise((resolve) => setTimeout(resolve, 20));
  assert.strictEqual(harness.chrome.getBadge('home'), null);
  releaseHeldStatus();
  await new Promise((resolve) => setTimeout(resolve, 20));
  assert.strictEqual(harness.chrome.getBadge('home'), null, 'stale failure must not re-pin uncertain home badge');
});

asyncCase('status_pane recovers on first connect when initial boot status or badge fetch failed', async () => {
  let statusFetches = 0;
  let badgeFetches = 0;
  let mode = 'fail';
  const connHandlers = [];

  const harness = createHarness();
  harness.window.fetch = (url) => {
    const key = String(url);
    if (key === '/api/system/status') {
      statusFetches += 1;
      if (mode === 'fail') {
        return Promise.resolve({ ok: false, status: 503, json: async () => null });
      }
      return Promise.resolve({
        ok: true,
        status: 200,
        json: async () => ({ capture: { status: 'active', clients: [] }, version: { current: '2.0.0' }, ok: true }),
      });
    }
    if (key === '/api/shell/badges') {
      badgeFetches += 1;
      if (mode === 'fail') {
        return Promise.resolve({ ok: false, status: 503, json: async () => null });
      }
      return Promise.resolve({
        ok: true,
        status: 200,
        json: async () => ({ home: { issues: 0, severity: null }, curation: 0, import: 0 }),
      });
    }
    return Promise.resolve({ ok: true, status: 200, json: async () => ({}) });
  };
  harness.context.fetch = harness.window.fetch;
  harness.window.solShellData = harness.shell;
  renderChrome(harness, 'home');
  harness.window.appEvents = {
    statusLabel: 'connecting',
    listen() {},
    onConnectionState(fn) {
      connHandlers.push(fn);
      return () => {};
    },
  };
  harness.context.appEvents = harness.window.appEvents;
  harness.window.setInterval = () => 0;

  vm.runInContext(
    fs.readFileSync(path.join(crateDir, 'assets/static/status_pane.js'), 'utf8'),
    harness.context,
    { filename: 'status_pane.js' },
  );

  await new Promise((resolve) => setTimeout(resolve, 30));
  assert.strictEqual(connHandlers.length, 1);
  assert.strictEqual(statusFetches, 1);
  assert.strictEqual(badgeFetches, 1);
  assert.strictEqual(harness.chrome.getBadge('home')?.marker, '!', 'boot outage pins uncertain home badge');

  // First connect after boot outage must immediately recover both status and badges and clear '!'.
  mode = 'ok';
  connHandlers[0]({ connected: false, state: 'connecting' });
  connHandlers[0]({ connected: true, state: 'connected' });
  await new Promise((resolve) => setTimeout(resolve, 30));
  assert.strictEqual(statusFetches, 2, 'first connect after boot outage re-fetches /api/system/status');
  assert.strictEqual(badgeFetches, 2, 'first connect after boot outage re-fetches /api/shell/badges');
  assert.strictEqual(harness.chrome.getBadge('home'), null, 'first connect after boot outage clears uncertain home badge');
});

asyncCase('an unknown device status still marks Today and a known one clears it', async () => {
  const payload = { capture: { status: 'unknown' }, version: { current: '2.0.0' }, ok: true };
  const harness = createHarness();
  harness.window.fetch = (url) => {
    const key = String(url);
    if (key === '/api/system/status') {
      return Promise.resolve({ ok: true, status: 200, json: async () => payload });
    }
    if (key === '/api/shell/badges') {
      return Promise.resolve({ ok: true, status: 200, json: async () => ({ home: { issues: 0, severity: null }, curation: 0, import: 0 }) });
    }
    return Promise.resolve({ ok: true, status: 200, json: async () => ({}) });
  };
  harness.context.fetch = harness.window.fetch;
  harness.window.solShellData = harness.shell;
  renderChrome(harness, 'home');
  const connHandlers = [];
  harness.window.appEvents = {
    statusLabel: 'connected',
    listen() {},
    onConnectionState(fn) { connHandlers.push(fn); return () => {}; },
  };
  harness.context.appEvents = harness.window.appEvents;
  harness.window.setInterval = () => 0;
  vm.runInContext(
    fs.readFileSync(path.join(crateDir, 'assets/static/status_pane.js'), 'utf8'),
    harness.context,
    { filename: 'status_pane.js' },
  );
  await new Promise((resolve) => setTimeout(resolve, 30));
  assert.strictEqual(harness.chrome.getBadge('home')?.marker, '!');
  connHandlers[0]({ connected: true, state: 'connected' });
  harness.window.updateStatusLabel();
  for (const status of ['active', 'no_clients', 'stale', 'degraded']) {
    payload.capture.status = status;
    connHandlers[0]({ connected: false, state: 'disconnected' });
    connHandlers[0]({ connected: true, state: 'connected' });
    await new Promise((resolve) => setTimeout(resolve, 30));
    assert.ok(!harness.chrome.getBadge('home')?.marker, status);
    assert.strictEqual(harness.document.getElementById('status-live-region').textContent, 'connected');
  }
});

asyncCase('an erase confirm drawn again keeps the backups choice, and the next one starts afresh', async () => {
  for (const setting of [true, false]) {
    const { document, window } = createHarness();
    window.apiJson = async () => ({ set_up: true, available: true, paused: false, setting });
    const { BackupErase } = window;
    const body = document.createElement('div');
    document.body.append(body);
    const box = () => body.querySelector('input');

    await BackupErase.attach(body, 1);
    assert.strictEqual(BackupErase.chosenIn(body), setting, 'it starts as the setting says');
    box().checked = !setting;
    // The dialog's words are drawn again, and erase is pressed right after.
    body.replaceChildren(document.createElement('p'));
    BackupErase.attach(body, 1);
    assert.strictEqual(BackupErase.chosenIn(body), !setting, 'the choice holds at once');
    assert.strictEqual(box().checked, !setting, 'and shows');
    await new Promise((resolve) => setTimeout(resolve, 0));
    assert.strictEqual(BackupErase.chosenIn(body), !setting);
    assert.strictEqual(body.querySelectorAll('input').length, 1);

    // Leaving the step forgets it.
    BackupErase.detach(body);
    assert.ok(!box() && !BackupErase.chosenIn(body));
    await BackupErase.attach(body, 1);
    assert.strictEqual(BackupErase.chosenIn(body), setting);
  }

  // A note that backup couldn't be checked is no choice to keep.
  const { document, window } = createHarness();
  let reachable = false;
  window.apiJson = async () => {
    if (!reachable) throw new Error('offline');
    return { set_up: true, available: true, paused: false, setting: true };
  };
  const body = document.createElement('div');
  document.body.append(body);
  await window.BackupErase.attach(body, 1);
  assert.ok(body.querySelector('.backup-erase-unchecked') && !body.querySelector('input'));
  reachable = true;
  await window.BackupErase.attach(body, 1);
  assert.ok(!body.querySelector('.backup-erase-unchecked') && window.BackupErase.chosenIn(body));
});

asyncCase('a delete confirm says how long the trash keeps things, and says nothing when that cannot be read', async () => {
  for (const [answer, days] of [[{ erase_after_days: 12 }, 12], [{ set_up: true }, null], [null, null]]) {
    const { document, window } = createHarness();
    window.apiJson = async () => { if (!answer) throw new Error('offline'); return answer; };
    const line = document.createElement('p');
    line.append('it waits in the trash.');
    await window.TrashDays.sayIn(line);
    assert.strictEqual(/12/.test(line.textContent), days === 12, line.textContent);
    assert.ok(line.textContent.startsWith('it waits in the trash.'));
    if (!days) assert.strictEqual(line.textContent, 'it waits in the trash.');
  }
});

async function runAsyncCases() {
  for (const runCase of asyncCases) {
    await runCase();
  }
  console.log('DOM CASES: ' + cases + ' passed');
}

runAsyncCases().catch((error) => {
  console.error(error.stack || error);
  process.exitCode = 1;
});
