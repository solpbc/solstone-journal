// SPDX-License-Identifier: AGPL-3.0-only
// Copyright (c) 2026 sol pbc

const assert = require('assert');
const fs = require('fs');
const path = require('path');
const vm = require('vm');
const { loadWindowCatalog, journalContext } = require('../../solstone-core-convey-shell/tests/journal_catalog_dom.js');

const crateDir = process.argv[2];
assert.ok(crateDir, 'crate directory argument is required');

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
  add(...names) { names.forEach((name) => this.values.add(name)); this.sync(); }
  remove(...names) { names.forEach((name) => this.values.delete(name)); this.sync(); }
  toggle(name, force) {
    const present = force === undefined ? !this.values.has(name) : force;
    if (present) this.values.add(name); else this.values.delete(name);
    this.sync();
    return present;
  }
  contains(name) { return this.values.has(name); }
}

function dataKey(attribute) {
  return attribute.slice(5).replace(/-([a-z])/g, (_, character) => character.toUpperCase());
}

function decodeMarkup(value) {
  const entities = { amp: '&', lt: '<', gt: '>', quot: '"', '#39': "'", apos: "'" };
  return value.replace(/&(amp|lt|gt|quot|#39|apos);/g, (_, entity) => entities[entity]);
}

function parseAttributes(source, element) {
  const pattern = /([^\s=]+)(?:\s*=\s*(?:"([^"]*)"|'([^']*)'|([^\s"'>]+)))?/g;
  let match;
  while ((match = pattern.exec(source))) {
    element.setAttribute(match[1], decodeMarkup(match[2] ?? match[3] ?? match[4] ?? ''));
  }
}

function appendText(element, text) {
  const value = decodeMarkup(text).replace(/\s+/g, ' ').trim();
  if (!value) return;
  element._ownText = (element._ownText ? element._ownText + ' ' : '') + value;
}

function parseHtml(html, root) {
  root.replaceChildren();
  root._ownText = '';
  const stack = [root];
  const tags = /<\/?[^>]+>/g;
  const voidTags = new Set(['AREA', 'BASE', 'BR', 'COL', 'EMBED', 'HR', 'IMG', 'INPUT', 'LINK', 'META', 'OPTION', 'SOURCE']);
  let previous = 0;
  let match;
  while ((match = tags.exec(html))) {
    appendText(stack[stack.length - 1], html.slice(previous, match.index));
    previous = tags.lastIndex;
    const token = match[0];
    if (token.startsWith('<!--') || token.startsWith('<!')) continue;
    if (token.startsWith('</')) {
      const index = stack.map((element) => element.tagName).lastIndexOf(token.slice(2, -1).trim().toUpperCase());
      if (index > 0) stack.length = index;
      continue;
    }
    const parts = /^<\s*([^\s/>]+)([\s\S]*?)\/?>$/.exec(token);
    if (!parts) continue;
    const child = root.ownerDocument.createElement(parts[1]);
    parseAttributes(parts[2], child);
    stack[stack.length - 1].appendChild(child);
    if (!token.endsWith('/>') && !voidTags.has(child.tagName)) stack.push(child);
  }
  appendText(stack[stack.length - 1], html.slice(previous));
}

function selectorMatches(element, selector) {
  selector = selector.trim();
  let notMatch;
  while ((notMatch = selector.match(/:not\(([^)]+)\)/))) {
    if (selectorMatches(element, notMatch[1])) return false;
    selector = selector.slice(0, notMatch.index) + selector.slice(notMatch.index + notMatch[0].length);
  }
  const attributes = [...selector.matchAll(/\[([^\]=]+)(?:=["']?([^\]"']+)["']?)?\]/g)];
  selector = selector.replace(/\[[^\]]+\]/g, '');
  const idMatch = selector.match(/#([\w-]+)/);
  const classMatches = [...selector.matchAll(/\.([\w-]+)/g)];
  const tagMatch = selector.match(/^[a-zA-Z][\w-]*/);
  if (tagMatch && element.tagName !== tagMatch[0].toUpperCase()) return false;
  if (idMatch && element.id !== idMatch[1]) return false;
  if (classMatches.some((match) => !element.classList.contains(match[1]))) return false;
  return attributes.every((match) => element.hasAttribute(match[1])
    && (match[2] === undefined || element.getAttribute(match[1]) === match[2]));
}

function matchesSelector(element, selector) {
  return selector.split(',').some((part) => selectorMatches(element, part));
}

function queryAll(root, selector) {
  if (selector.includes(',')) {
    return selector.split(',').flatMap((part) => queryAll(root, part));
  }
  let candidates = [root];
  for (const piece of selector.trim().split(/\s+/)) {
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

class Element {
  constructor(tagName, ownerDocument) {
    this.tagName = tagName.toUpperCase();
    this.ownerDocument = ownerDocument;
    this.attributes = {};
    this.children = [];
    this.parentElement = null;
    this.listeners = {};
    this.style = {};
    this.dataset = {};
    this.classList = new ClassList(this);
    this.value = '';
    this.checked = false;
    this.disabled = false;
    this._ownText = '';
    this._innerHTML = '';
  }
  get id() { return this.getAttribute('id') || ''; }
  set id(value) { this.setAttribute('id', value); }
  get className() { return this.getAttribute('class') || ''; }
  set className(value) { this.setAttribute('class', value); }
  get href() { return this.getAttribute('href') || ''; }
  set href(value) { this.setAttribute('href', value); }
  get hidden() { return this.hasAttribute('hidden'); }
  set hidden(value) { if (value) this.setAttribute('hidden', ''); else this.removeAttribute('hidden'); }
  get parentNode() { return this.parentElement; }
  get firstChild() { return this.children[0] || null; }
  get nextSibling() {
    if (!this.parentElement) return null;
    return this.parentElement.children[this.parentElement.children.indexOf(this) + 1] || null;
  }
  get innerHTML() { return this._innerHTML; }
  set innerHTML(value) { this._innerHTML = String(value); parseHtml(this._innerHTML, this); }
  get textContent() {
    return [this._ownText, ...this.children.map((child) => child.textContent)].filter(Boolean).join(' ');
  }
  set textContent(value) { this._ownText = String(value); this.children = []; this._innerHTML = ''; }
  setAttribute(name, value) {
    this.attributes[name] = String(value);
    if (name === 'class') this.classList.setFromString(value);
    if (name.startsWith('data-')) this.dataset[dataKey(name)] = String(value);
  }
  getAttribute(name) { return Object.prototype.hasOwnProperty.call(this.attributes, name) ? this.attributes[name] : null; }
  hasAttribute(name) { return Object.prototype.hasOwnProperty.call(this.attributes, name); }
  removeAttribute(name) {
    delete this.attributes[name];
    if (name === 'class') this.classList.setFromString('');
    if (name.startsWith('data-')) delete this.dataset[dataKey(name)];
  }
  appendChild(child) { child.parentElement = this; this.children.push(child); return child; }
  append(...items) {
    items.forEach((item) => item instanceof Element ? this.appendChild(item) : appendText(this, String(item)));
  }
  replaceChildren(...items) {
    this.children.forEach((child) => { child.parentElement = null; });
    this.children = [];
    this._ownText = '';
    this._innerHTML = '';
    this.append(...items);
  }
  removeChild(child) {
    this.children = this.children.filter((item) => item !== child);
    child.parentElement = null;
  }
  remove() { if (this.parentElement) this.parentElement.removeChild(this); }
  insertBefore(child, reference) {
    child.parentElement = this;
    const index = this.children.indexOf(reference);
    if (index < 0) this.children.push(child); else this.children.splice(index, 0, child);
    return child;
  }
  matches(selector) { return matchesSelector(this, selector); }
  closest(selector) {
    let current = this;
    while (current) {
      if (current.matches(selector)) return current;
      current = current.parentElement;
    }
    return null;
  }
  querySelector(selector) { return queryAll(this, selector)[0] || null; }
  querySelectorAll(selector) { return queryAll(this, selector); }
  addEventListener(type, listener) { (this.listeners[type] ||= []).push(listener); }
  dispatchEvent(event) {
    event.target ||= this;
    event.currentTarget = this;
    const propertyHandler = this['on' + event.type];
    if (typeof propertyHandler === 'function') propertyHandler.call(this, event);
    for (const listener of this.listeners[event.type] || []) listener.call(this, event);
    if (event.bubbles && !event.cancelBubble && this.parentElement) this.parentElement.dispatchEvent(event);
    return !event.defaultPrevented;
  }
  focus() { this.ownerDocument.activeElement = this; }
  contains(node) { for (let at = node; at; at = at.parentNode) if (at === this) return true; return false; }
  select() {}
  insertAdjacentHTML(position, text) {
    const temp = new Element('template', this.ownerDocument);
    parseHtml(text, temp);
    const nodes = [...temp.children];
    if (position === 'beforeend') {
      for (const node of nodes) this.appendChild(node);
    } else if (position === 'afterbegin') {
      for (let i = nodes.length - 1; i >= 0; i--) this.insertBefore(nodes[i], this.children[0]);
    } else if (position === 'beforebegin') {
      if (this.parentElement) {
        for (const node of nodes) this.parentElement.insertBefore(node, this);
      }
    } else if (position === 'afterend') {
      if (this.parentElement) {
        const next = this.nextElementSibling;
        for (const node of nodes) this.parentElement.insertBefore(node, next);
      }
    }
  }
  get nextElementSibling() {
    if (!this.parentElement) return null;
    const idx = this.parentElement.children.indexOf(this);
    return this.parentElement.children[idx + 1] || null;
  }
}

class HTMLInputElement extends Element {}
class HTMLSelectElement extends Element {}
class HTMLButtonElement extends Element {}
class HTMLParagraphElement extends Element {}
class HTMLSpanElement extends Element {}
class HTMLAnchorElement extends Element {}
class HTMLTextAreaElement extends Element {}

class Headers {
  constructor(init = {}) {
    this.map = new Map();
    if (init instanceof Headers) {
      for (const [k, v] of init.map.entries()) this.map.set(k.toLowerCase(), v);
    } else if (Array.isArray(init)) {
      for (const [k, v] of init) this.map.set(String(k).toLowerCase(), String(v));
    } else if (typeof init === 'object' && init !== null) {
      for (const [k, v] of Object.entries(init)) this.map.set(k.toLowerCase(), String(v));
    }
  }
  get(name) { return this.map.get(name.toLowerCase()) || null; }
  set(name, value) { this.map.set(name.toLowerCase(), String(value)); }
  has(name) { return this.map.has(name.toLowerCase()); }
}

class Document {
  constructor() {
    this.listeners = {};
    this.documentElement = new Element('html', this);
    this.body = new Element('body', this);
    this.documentElement.appendChild(this.body);
    this.activeElement = this.body;
    this.readyState = 'loading';
    this.cookieWrites = [];
  }
  get cookie() { return ''; }
  set cookie(value) { this.cookieWrites.push(String(value)); }
  createElement(tagName) {
    const tag = tagName.toUpperCase();
    if (tag === 'INPUT') return new HTMLInputElement(tagName, this);
    if (tag === 'SELECT') return new HTMLSelectElement(tagName, this);
    if (tag === 'BUTTON') return new HTMLButtonElement(tagName, this);
    if (tag === 'P') return new HTMLParagraphElement(tagName, this);
    if (tag === 'SPAN') return new HTMLSpanElement(tagName, this);
    if (tag === 'A') return new HTMLAnchorElement(tagName, this);
    if (tag === 'TEXTAREA') return new HTMLTextAreaElement(tagName, this);
    return new Element(tagName, this);
  }
  createTextNode(value) {
    const child = new Element('#text', this);
    child.textContent = value;
    return child;
  }
  getElementById(id) { return this.querySelector('#' + id); }
  querySelector(selector) {
    if (selector === 'body') return this.body;
    if (selector === 'html') return this.documentElement;
    return this.documentElement.querySelector(selector);
  }
  querySelectorAll(selector) { return this.documentElement.querySelectorAll(selector); }
  addEventListener(type, listener) { (this.listeners[type] ||= []).push(listener); }
}

function event(type, options = {}) {
  return {
    type,
    bubbles: Boolean(options.bubbles),
    key: options.key,
    target: options.target,
    defaultPrevented: false,
    cancelBubble: false,
    preventDefault() { this.defaultPrevented = true; },
    stopPropagation() { this.cancelBubble = true; },
  };
}

function response(body, status = 200) {
  const textBody = typeof body === 'string' ? body : JSON.stringify(body);
  return {
    ok: status >= 200 && status < 300,
    status,
    statusText: status === 200 ? 'OK' : 'Error',
    headers: new Headers({ 'content-type': 'application/json' }),
    async json() { return typeof body === 'string' ? JSON.parse(body) : body; },
    async text() { return textBody; },
  };
}

function slugify(title) {
  return title.toLowerCase().trim().replace(/[^a-z0-9]+/g, '-').replace(/(^-|-$)/g, '');
}

function initialFacets() {
  return new Map([
    ['work-life', { title: 'Work Life', description: 'work notes', color: '#334455', emoji: '💼', icon: '', muted: false, path: 'facets/work-life' }],
    ['zeta-project', { title: 'Zeta Project', description: 'zeta notes', color: '#334455', emoji: '🧭', icon: '', muted: false, path: 'facets/zeta-project' }],
    ['muted-thing', { title: 'Muted Thing', description: 'muted notes', color: '#334455', emoji: '🔕', icon: '', muted: true, path: 'facets/muted-thing' }],
  ]);
}

function publicFacet(name, config) {
  return { name, title: config.title, description: config.description || '', color: config.color, emoji: config.emoji, icon: config.icon, icon_svg: '', muted: Boolean(config.muted) };
}

function createHarness() {
  const document = new Document();
  const workspace = fs.readFileSync(path.join(crateDir, 'assets', 'workspace.html'), 'utf8');
  const scriptMatch = workspace.match(/<script>([\s\S]*)<\/script>\s*$/);
  assert.ok(scriptMatch, 'workspace contains one executable inline script');
  const markup = journalContext({}).JournalI18n.renderWorkspace(workspace.slice(0, scriptMatch.index));
  parseHtml(markup, document.body);

  const requests = [];
  const facets = initialFacets();
  const windowListeners = {};
  const historyEntries = [''];
  let historyIndex = 0;
  let registered = null;
  const window = {
    crypto: require('crypto').webcrypto,
    SolViews: { register(name, definition) { registered = { name, definition }; } },
    appEvents: { linkLost: () => false, onLink: () => () => {}, verify: async () => true },
    SolQuestion: { ask: async () => null },
    // The shell's focus helpers, as the page has them.
    SolFocus: require(path.join(crateDir, '..', 'solstone-core-convey-shell', 'assets', 'static', 'focus.js')),
    document,
    Element,
    HTMLInputElement,
    HTMLSelectElement,
    HTMLButtonElement,
    HTMLParagraphElement,
    HTMLSpanElement,
    HTMLAnchorElement,
    HTMLTextAreaElement,
    Headers,
    AppServices: { escapeHtml(value) { return String(value); } },
    SurfaceState: { loading() { return ''; }, error() { return ''; } },
    CONVEY_COPY: { RELOAD_HINT: 'please reload' },
    logError() {},
    location: { href: '/app/settings/', pathname: '/app/settings/', hash: '',
      assign(url) { this.assigned = url; },
      replace(url) { this.replaced = url; },
    },
    history: {
      pushState(_state, _title, next) {
        historyEntries.splice(historyIndex + 1);
        historyEntries.push(new URL(String(next), 'http://journal' + window.location.pathname).hash);
        historyIndex = historyEntries.length - 1;
        window.location.hash = historyEntries[historyIndex];
      },
      replaceState(_state, _title, next) {
        historyEntries[historyIndex] = new URL(String(next), 'http://journal' + window.location.pathname).hash;
        window.location.hash = historyEntries[historyIndex];
      },
      back() {
        if (historyIndex === 0) return;
        historyIndex -= 1;
        window.location.hash = historyEntries[historyIndex];
        for (const listener of windowListeners.hashchange || []) listener(event('hashchange'));
      },
    },
    setTimeout,
    clearTimeout,
    requestAnimationFrame(callback) { callback(); },
    addEventListener(type, listener) { (windowListeners[type] ||= []).push(listener); },
    fetch: null,
    apiJson: null,
  };

  async function fetchMock(url, options = {}) {
    const requestUrl = String(url);
    const method = String(options.method || 'GET').toUpperCase();
    const body = options.body ? JSON.parse(options.body) : null;
    requests.push({ url: requestUrl, method, body });
    if (method === 'GET' && requestUrl === '/app/settings/api/state') return response({ settings_copy: {}, install_copy: {} });
    if (method === 'GET' && requestUrl === '/app/settings/api/facets?all=true') {
      return response({ facets: [...facets.entries()].map(([name, config]) => publicFacet(name, config)) });
    }
    if (method === 'POST' && requestUrl === '/app/settings/api/facet') {
      const facet = slugify(body.title);
      if (!facet || facets.has(facet)) return response({ error: 'facet already exists' }, 400);
      const config = {
        title: body.title,
        description: body.description || '',
        color: body.color,
        emoji: body.emoji ?? '📦',
        icon: body.icon || '',
        muted: false,
        path: 'facets/' + facet,
      };
      facets.set(facet, config);
      return response({ success: true, facet, config }, 201);
    }
    if (method === 'GET' && requestUrl.startsWith('/app/settings/api/icons')) {
      return response({
        icons: [
          { name: 'briefcase', svg: '<svg viewBox="0 0 24 24"><rect width="20" height="14" x="2" y="6" rx="2"/></svg>' },
          { name: 'house', svg: '<svg viewBox="0 0 24 24"><path d="M3 10l9-7 9 7"/></svg>' },
        ],
      });
    }
    if (method === 'GET' && requestUrl.startsWith('/app/settings/api/emojis')) {
      return response({
        emojis: [
          { emoji: '🎩', label: 'top hat' },
          { emoji: '🧑‍💻', label: 'technologist' },
        ],
      });
    }
    const activities = requestUrl.match(/^\/app\/settings\/api\/facet\/([^/]+)\/activities(?:\/[^/]+)?$/);
    if (method === 'GET' && activities) return response({ attached: [], defaults: [] });
    const logs = requestUrl.match(/^\/app\/settings\/api\/facet\/([^/]+)\/logs(?:\?.*)?$/);
    if (method === 'GET' && logs) return response({ day: '', entries: [], next_cursor: null });
    const match = requestUrl.match(/^\/app\/settings\/api\/facet\/([^/?]+)$/);
    if (match) {
      const facet = decodeURIComponent(match[1]);
      const config = facets.get(facet);
      if (!config) return response({ error: 'facet not found' }, 404);
      if (method === 'GET') return response({ facet, title_gives_name: config.title_gives_name !== false, config: { ...config } });
      if (method === 'PUT') {
        const { expected_id, ...fields } = body;
        if (expected_id && expected_id !== config.id) return response({ error: 'facet not found' }, 404);
        Object.assign(config, fields);
        if ('description' in fields) {
          config.description_automatic = !fields.description;
          config.description = fields.description || config.description_suggestion || '';
        }
        return response({ success: true, facet, config: { ...config } });
      }
    }
    if (method === 'GET' && (requestUrl === 'api/storage/config' || requestUrl.endsWith('/api/storage/config'))) {
      return response({
        retention: {
          raw_media: 'keep',
          raw_media_days: null,
          keep_empty_audio: false,
          per_stream: {},
          journal_logs: { enabled: true, days: 30 },
        },
        streams: [],
      });
    }
    if (method === 'GET' && (requestUrl === 'api/storage' || requestUrl.endsWith('/api/storage'))) {
      return response({
        summary: {
          raw_media_human: '0 B',
          derived_human: '0 B',
          total_segments: 0,
          segments_with_raw: 0,
          segments_purged: 0,
        },
        warnings: [],
      });
    }
    if (method === 'PUT' && (requestUrl === 'api/storage' || requestUrl.endsWith('/api/storage'))) {
      return response({ success: true });
    }
    return response({ error: 'unexpected request ' + method + ' ' + requestUrl }, 404);
  }

  window.fetch = fetchMock;
  window.window = window;
  const context = vm.createContext({
    window,
    document,
    Element,
    HTMLInputElement,
    HTMLSelectElement,
    HTMLButtonElement,
    HTMLParagraphElement,
    HTMLSpanElement,
    HTMLAnchorElement,
    HTMLTextAreaElement,
    Headers,
    AbortController,
    AbortSignal,
    console,
    URLSearchParams,
    URL,
    fetch: fetchMock,
    setTimeout,
    clearTimeout,
    history: window.history,
    requestAnimationFrame: window.requestAnimationFrame,
  });
  // The mount sends its own fetches through `window.fetch`, and its changes
  // through `apiJson`; a case that swaps the page's fetch swaps it for both.
  Object.defineProperty(window, 'fetch', { get: () => context.fetch, set: (value) => { context.fetch = value; }, configurable: true });
  let fromApi = false;
  context.fetch = (...args) => {
    const swapped = fromApi;
    fromApi = false;
    return swapped ? context.fetch(...args) : fetchMock(...args);
  };
  loadWindowCatalog(context);
  const shellScript = (name) => vm.runInContext(fs.readFileSync(path.join(crateDir, '..', 'solstone-core-convey-shell', 'assets', 'static', name), 'utf8'), context, { filename: name });
  shellScript('api.js');
  const shellFetch = context.fetch;
  const apiJson = window.apiJson;
  window.apiJson = (...args) => {
    fromApi = context.fetch !== shellFetch;
    return apiJson(...args);
  };
  ['store.js', 'continuity.js', 'writes.js'].forEach(shellScript);
  vm.runInContext(fs.readFileSync(path.join(crateDir, 'assets', 'settings.js'), 'utf8'), context, { filename: 'settings.js' });
  vm.runInContext(fs.readFileSync(path.join(crateDir, '..', 'solstone-core-convey-shell', 'assets', 'static', 'date_format.js'), 'utf8'), context, { filename: 'date_format.js' });
  // Settings registers its view; the harness mounts it with a small ctx at
  // the page's address, and runs each case's expression inside the mount.
  // Each case starts the workspace itself, so the mount's own start is left
  // out here (settings_contract_dom.js covers it).
  const mountAnchor = '\ninitSettingsWorkspace();\nreturn disposeSettings;';
  assert.ok(scriptMatch[1].includes(mountAnchor), 'the mount starts the workspace and returns its dispose');
  vm.runInContext(scriptMatch[1].replace(mountAnchor, '\nctx.__eval = (code) => eval(code);\nreturn disposeSettings;'), context, { filename: 'workspace.html' });
  assert.ok(registered && registered.name === 'settings', 'settings registers its view');
  const ctx = {
    view: 'settings',
    get route() { return { view: 'settings', pathname: window.location.pathname, search: '', hash: window.location.hash }; },
    disposed: false,
    on(target, type, fn, options) { target.addEventListener(type, fn, options); return () => {}; },
    setTimeout: (fn, ms) => setTimeout(fn, ms),
    clearTimeout: (id) => clearTimeout(id),
    read: (url, options) => window.apiJson(url, options),
    fetch: (url, options) => window.fetch(url, options),
    history: {
      push: (url) => window.history.pushState(null, '', url),
      replace: (url) => window.history.replaceState(null, '', url),
    },
    ready() {},
    onDispose() {},
    onReturn: () => () => {},
    visibleInterval: () => () => {},
    place: null,
    keep() {},
    sameJournal: async () => true,
  };
  registered.definition.mount(ctx);
  return { context, ctx, document, facets, requests, window, windowListeners };
}

async function run(harness, expression) {
  return await harness.ctx.__eval(expression);
}

async function settle() {
  await new Promise((resolve) => setImmediate(resolve));
  await new Promise((resolve) => setImmediate(resolve));
}

async function click(element) {
  element.dispatchEvent(event('click', { bubbles: true }));
  await settle();
}

let cases = 0;
async function testCase(name, fn) {
  try {
    await fn();
    cases += 1;
  } catch (error) {
    error.message = name + ': ' + error.message;
    throw error;
  }
}

(async () => {
  await testCase('speech processing preserves untouched journal defaults and stays hidden on desktop', async () => {
    const h = createHarness();
    await run(h, `populateFields({identity: {timezone: 'UTC'}, transcribe: {}})`);
    const field = h.document.getElementById('transcribeProcessingField');
    const select = h.document.getElementById('field-transcribe-processing');
    assert.strictEqual(field.hidden, true);
    assert.strictEqual(select.disabled, true);
    assert.strictEqual(select.value, 'default');
    await run(h, `saveTranscribeProcessing('local')`);
    await run(h, 'parakeetEmbedded = true; renderTranscribeProcessing()');
    assert.strictEqual(field.hidden, false);
    assert.strictEqual(select.disabled, false);
    assert.strictEqual(select.value, 'default');
    assert.strictEqual(h.document.getElementById('transcribeBackendField').hidden, true);
    assert.strictEqual(h.requests.filter((request) => request.method === 'PUT').length, 0);
  });

  await testCase('country follows the journal computer until a choice is saved, including across navigation', async () => {
    const h = createHarness();
    const byId = id => h.document.getElementById(id);
    h.window.JournalI18n = { ...h.window.JournalI18n, formatLocale: 'es-ES' };
    const select = byId('field-region');
    const button = byId('saveRegionBtn');
    const note = byId('regionWeekStart');
    const writes = [];
    let reloads = 0;
    h.window.location.reload = () => reloads++;
    h.window.logError = err => { throw err; };
    let answer;
    const region = { device: 'EG', selected: null, automatic: 6, days: { EG: 6, US: 0, ES: 1, MV: 5 } };
    h.context.fetch = async (url, options = {}) => {
      if (String(url).endsWith('/journal-language')) return response({ options: [], region });
      writes.push(JSON.parse(options.body));
      return new Promise(resolve => { answer = resolve; });
    };
    await run(h, 'loadJournalLanguage()');
    assert.strictEqual(byId('journalLanguageField').hidden, true);
    assert.strictEqual(byId('regionField').hidden, false);
    assert.strictEqual(select.value, '');
    assert.ok(button.disabled);
    const weekday = n => new Intl.DateTimeFormat(h.window.JournalI18n.formatLocale, {weekday: 'long', timeZone: 'UTC'}).format(Date.UTC(2024, 8, 1 + n));
    assert.ok(note.textContent.includes(weekday(6)));
    assert.ok(select.children.some(option => option.value === 'EG'));
    for (const code of ['EG', 'US', 'ES', 'MV']) {
      select.value = code;
      select.dispatchEvent(event('change'));
      assert.ok(!button.disabled);
      assert.ok(note.textContent.includes(weekday(region.days[code])));
    }
    assert.deepStrictEqual(writes, []);
    await click(button);
    assert.deepStrictEqual(writes, [{ section: 'identity', data: { region: 'MV' } }]);
    assert.strictEqual(reloads, 0);
    h.ctx.disposed = true;
    answer(response({ success: true, config: { identity: { region: 'MV' } } }));
    await settle();
    assert.strictEqual(reloads, 1);
  });

  await testCase('country reset reloads only after confirmation and keeps other drafts safe', async () => {
    for (const mode of ['refused', 'draft', 'lost']) {
      const h = createHarness();
      const select = h.document.getElementById('field-region');
      const button = h.document.getElementById('saveRegionBtn');
      let reloads = 0;
      let reads = 0;
      h.window.location.reload = () => reloads++;
      h.window.solPlaces = { risk: ({ whole }) => whole && mode === 'draft', holdPage: () => () => {} };
      const writes = [];
      h.context.fetch = async (url, options = {}) => {
        if (!options.body) {
          reads++;
          return response({ identity: {} });
        }
        writes.push(JSON.parse(options.body));
        if (mode === 'refused') return response({error: 'invalid', reason_code: 'invalid_config_value'}, 400);
        if (mode === 'lost') return response({error: 'interrupted'}, 500);
        return response({ success: true, config: { identity: {} } });
      };
      await run(h, 'populateRegion(null)');
      assert.ok(select.hidden);
      assert.ok(h.document.getElementById('regionWeekStart').textContent);
      await run(h, "populateRegion({ device: null, automatic: 1, selected: 'US', days: { US: 0 } })");
      assert.ok(!select.hidden);
      assert.strictEqual(select.value, 'US');
      select.value = '';
      select.dispatchEvent(event('change'));
      await click(button);
      assert.deepStrictEqual(writes, [{ section: 'identity', data: { region: null } }]);
      assert.strictEqual(reloads, mode === 'lost' ? 1 : 0, mode);
      if (mode === 'lost') assert.strictEqual(reads, 1);
      assert.strictEqual(select.__lastKnownValue, mode === 'refused' ? 'US' : '', mode);
      if (mode === 'refused') assert.ok(!button.disabled);
    }
  });

  await testCase('journal language picker stays hidden with one language and saves only an explicit pick', async () => {
    const h = createHarness();
    const writes = [];
    h.context.fetch = async (url, options = {}) => {
      if (String(options.method || 'GET').toUpperCase() !== 'GET') writes.push({ url: String(url), body: JSON.parse(options.body) });
      return response({ success: true, config: { identity: { language: 'th' } } });
    };
    const field = h.document.getElementById('journalLanguageField');
    const select = h.document.getElementById('field-journal-language');
    // The harness skips workspace start, where setupAutoSave attaches this.
    await run(h, 'setupJournalLanguageSave()');
    await run(h, `populateJournalLanguage({options: [{tag: 'en-US', name: 'English'}], selected: 'en-US'})`);
    assert.strictEqual(field.hidden, true);
    await run(h, `populateJournalLanguage({options: [{tag: 'en-US', name: 'English'}, {tag: 'th', name: 'ไทย'}], selected: 'en-US'})`);
    assert.strictEqual(field.hidden, false);
    assert.strictEqual(select.value, 'en-US');
    assert.deepStrictEqual(select.children.map((option) => [option.value, option.lang]), [['en-US', 'en-US'], ['th', 'th']]);
    assert.strictEqual(writes.length, 0);
    select.value = 'th';
    select.dispatchEvent(event('change', { bubbles: true }));
    // saveField debounces 500 ms.
    await new Promise((resolve) => setTimeout(resolve, 600));
    await settle();
    assert.deepStrictEqual(writes, [{ url: '/app/settings/api/config', body: { section: 'identity', data: { language: 'th' } } }]);
    const receipt = h.document.getElementById('journalLanguageSavedReceipt');
    assert.strictEqual(receipt.style.display, 'block');
    assert.strictEqual(receipt.textContent, 'saved. what your journal writes next will be in this language.');
  });

  await testCase('the language picker says when recordings in that language would wait', async () => {
    const h = createHarness();
    const select = h.document.getElementById('field-journal-language');
    const line = h.document.getElementById('journalLanguageSpeechWaits');
    await run(h, 'setupJournalLanguageSave()');
    await run(h, `populateJournalLanguage({options: [{tag: 'en-US', name: 'English'}, {tag: 'ko', name: '한국어', speech_waits: true}], selected: 'en-US'})`);
    assert.strictEqual(line.hidden, true);
    select.value = 'ko';
    select.dispatchEvent(event('change', { bubbles: true }));
    assert.strictEqual(line.hidden, false);
    assert.strictEqual(line.textContent, h.window.JournalI18n.render(
      'journal.window.settings.journal.language.speech.waits', [['language', '한국어']]));
    select.value = 'en-US';
    select.dispatchEvent(event('change', { bubbles: true }));
    assert.strictEqual(line.hidden, true);
    assert.strictEqual(line.textContent, '');
  });

  await testCase('saving journal language updates portal language on success and keeps it on failure', async () => {
    const h = createHarness();
    const portalCalls = [];
    h.context.window.solstoneOutside = {
      setPortalLanguage(lang) {
        portalCalls.push(lang);
      },
    };
    let shouldFail = false;
    h.context.fetch = async () => {
      if (shouldFail) {
        return response({ success: false, error: 'disk full' }, 500);
      }
      return response({ success: true, config: { identity: { language: 'my' } } });
    };
    const select = h.document.getElementById('field-journal-language');
    await run(h, 'setupJournalLanguageSave()');
    await run(h, `populateJournalLanguage({options: [{tag: 'en-US', name: 'English'}, {tag: 'my', name: 'မြန်မာ', portal_language: 'my'}, {tag: 'de', name: 'Deutsch', portal_language: 'de'}], selected: 'en-US'})`);
    select.value = 'my';
    select.dispatchEvent(event('change', { bubbles: true }));
    await new Promise((resolve) => setTimeout(resolve, 600));
    await settle();
    assert.deepStrictEqual(portalCalls, ['my']);
    const help = h.document.getElementById('journalLanguageHelp');
    const receipt = h.document.getElementById('journalLanguageSavedReceipt');
    const t = (key) => h.window.JournalI18n.render('journal.window.settings.journal.language.' + key);
    assert.strictEqual(receipt.textContent, t('burmese.saved'));
    assert.strictEqual(receipt.style.display, 'block');
    assert.strictEqual(help.textContent, t('burmese.help'));

    shouldFail = true;
    select.value = 'de';
    select.dispatchEvent(event('change', { bubbles: true }));
    assert.strictEqual(receipt.style.display, 'none');
    assert.strictEqual(help.textContent, t('help'));
    await new Promise((resolve) => setTimeout(resolve, 600));
    await settle();
    assert.deepStrictEqual(portalCalls, ['my']);
    assert.strictEqual(select.value, 'my');
    assert.strictEqual(help.textContent, t('burmese.help'));
    assert.strictEqual(receipt.style.display, 'none');
  });

  await testCase('speech choice UI saves an explicit local route and renders the stored result', async () => {
    const h = createHarness();
    const writes = [];
    h.context.fetch = async (url, options) => {
      writes.push({ url: String(url), body: JSON.parse(options.body) });
      return response({ success: true, config: { transcribe: { backend: 'parakeet-cpp', confidential_audio: false } } });
    };
    await run(h, `parakeetEmbedded = true; populateFields({identity: {timezone: 'UTC'}, transcribe: {backend: 'parakeet-cpp'}})`);
    const select = h.document.getElementById('field-transcribe-processing');
    select.value = 'local';
    select.dispatchEvent(event('change', { bubbles: true }));
    await settle();
    assert.deepStrictEqual(writes, [{ url: '/app/settings/api/config', body: { section: 'transcribe', data: { backend: 'parakeet-cpp', confidential_audio: false } } }]);
    assert.strictEqual(select.value, 'local');
    assert.strictEqual(select.disabled, false);
    assert.strictEqual(await run(h, 'configData.transcribe.backend'), 'parakeet-cpp');
    assert.strictEqual(h.document.getElementById('transcribeProcessingHelp').classList.contains('status-saved'), true);
    await run(h, `saveTranscribeProcessing('unexpected')`);
    assert.strictEqual(writes.length, 1);
  });

  await testCase('speech choice serializes writes without claiming a stored route while saving', async () => {
    const h = createHarness();
    let finish;
    let writes = 0;
    h.context.fetch = (url, options) => {
      writes += 1;
      assert.deepStrictEqual(JSON.parse(options.body), { section: 'transcribe', data: { backend: 'confidential', confidential_audio: true } });
      return new Promise((resolve) => { finish = resolve; });
    };
    await run(h, `parakeetEmbedded = true; populateFields({identity: {timezone: 'UTC'}, transcribe: {confidential_audio: false}}); void saveTranscribeProcessing('confidential')`);
    const select = h.document.getElementById('field-transcribe-processing');
    // Busy while its save is out, never disabled, so it keeps focus.
    assert.strictEqual(select.disabled, false);
    assert.strictEqual(select.value, '');
    assert.strictEqual(select.getAttribute('aria-busy'), 'true');
    assert.strictEqual(select.getAttribute('aria-disabled'), 'true');
    await run(h, `saveTranscribeProcessing('local')`);
    assert.strictEqual(writes, 1);
    finish(response({ success: true, config: { transcribe: { backend: 'confidential', confidential_audio: true } } }));
    await settle();
    assert.strictEqual(select.disabled, false);
    assert.strictEqual(select.value, 'confidential');
  });

  await testCase('an interrupted speech save that landed is told from what the journal holds', async () => {
    const h = createHarness();
    h.context.fetch = async () => { throw new Error('connection interrupted'); };
    h.window.apiJson = async (url, opts) => {
      if (opts?.method === 'PUT') throw new Error('connection interrupted');
      if (url.includes('transcribe')) return { backends: [], parakeet_embedded: true };
      return { transcribe: { backend: 'parakeet', confidential_audio: false } };
    };
    await run(h, `parakeetEmbedded = true; populateFields({identity: {timezone: 'UTC'}, transcribe: {}}); saveTranscribeProcessing('local')`);
    const select = h.document.getElementById('field-transcribe-processing');
    assert.strictEqual(select.value, 'local');
    assert.strictEqual(select.disabled, false);
    assert.strictEqual(h.document.getElementById('transcribeProcessingHelp').classList.contains('status-saved'), true);
    assert.strictEqual(await run(h, 'transcribeProcessing.known'), true);
  });

  await testCase('a speech save nothing vouches for keeps the choice from before, says so, and can be made again', async () => {
    const h = createHarness();
    h.context.fetch = async () => response({ success: true, config: { transcribe: { confidential_audio: false } } }, 500);
    h.window.apiJson = async () => { throw new Error('read unavailable'); };
    await run(h, `parakeetEmbedded = true; populateFields({identity: {timezone: 'UTC'}, transcribe: {}}); saveTranscribeProcessing('local')`);
    const select = h.document.getElementById('field-transcribe-processing');
    assert.strictEqual(select.value, 'default');
    assert.strictEqual(select.disabled, false);
    assert.ok(h.document.getElementById('transcribeProcessingHelp').textContent.includes(h.window.SolWrites.unsettledText('unconfirmed')));
  });

  await testCase('speech save refuses a successful envelope that did not store the requested choice', async () => {
    const h = createHarness();
    h.context.fetch = async () => response({ success: true, config: { transcribe: {} } });
    h.window.apiJson = async () => ({ transcribe: {} });
    await run(h, `parakeetEmbedded = true; populateFields({identity: {timezone: 'UTC'}, transcribe: {}}); saveTranscribeProcessing('local')`);
    assert.strictEqual(h.document.getElementById('field-transcribe-processing').value, 'default');
    assert.ok(h.document.getElementById('transcribeProcessingHelp').querySelector('[data-control-save-error]'));
  });

  await testCase('speech choice honors explicit local precedence and strict audio flag semantics', async () => {
    const h = createHarness();
    await run(h, 'parakeetEmbedded = true');
    const select = h.document.getElementById('field-transcribe-processing');
    for (const [transcribe, expected] of [
      [{ backend: 'parakeet', confidential_audio: true }, 'local'],
      [{ backend: 'parakeet-cpp', confidential_audio: true }, 'local'],
      [{ backend: 'confidential', confidential_audio: true }, 'confidential'],
      [{ backend: 'confidential', confidential_audio: false }, 'local'],
      [{ confidential_audio: 'true' }, 'local'],
      [{ backend: 'not-a-backend' }, ''],
      [{}, 'default'],
    ]) {
      await run(h, `readTranscribeProcessing(${JSON.stringify({ transcribe })}); renderTranscribeProcessing()`);
      assert.strictEqual(select.value, expected, JSON.stringify(transcribe));
    }
  });

  await testCase('on a computer with confidential processing, speech has the one choice thinking has', async () => {
    const h = createHarness();
    const select = h.document.getElementById('field-transcribe-processing');
    const hidden = (id) => Boolean(h.document.getElementById(id).hidden);
    const shown = () => [hidden('transcribeProcessingField'), select.value, hidden('transcribeBackendField'), hidden('transcribeEngineSettings') && hidden('transcribeResourceInfo')];
    const read = (transcribe) => run(h, `populateFields({identity: {timezone: 'UTC'}, transcribe: ${JSON.stringify(transcribe)}})`);

    // Without the service there is nothing to choose but the engine.
    await read({ backend: 'parakeet', confidential_audio: true });
    assert.deepStrictEqual([hidden('transcribeProcessingField'), hidden('transcribeBackendField')], [true, false]);

    await run(h, 'confidentialSpeech = true');
    await read({ backend: 'parakeet', confidential_audio: true });
    assert.deepStrictEqual(shown(), [false, 'confidential', true, true], 'an engine here has no say in speech that leaves');
    await read({ backend: 'parakeet-cpp', confidential_audio: false });
    assert.deepStrictEqual(shown(), [false, 'local', false, false]);
    // With nothing chosen it goes to the service, as the transcriber has it.
    await read({ backend: 'parakeet' });
    assert.deepStrictEqual(shown(), [false, 'confidential', true, true]);

    assert.strictEqual(hidden('transcribeProcessingSetup'), true, 'it is set up already');

    const writes = [];
    let reads = 0;
    h.context.fetch = async (_url, options) => {
      if (!options?.body) {
        reads += 1;
        return response({ backends: [], confidential_speech: true });
      }
      const { data } = JSON.parse(options.body);
      writes.push(data);
      return response({ success: true, config: { transcribe: { backend: 'parakeet', ...data } } });
    };
    for (const choice of ['confidential', 'local']) {
      select.value = choice;
      select.dispatchEvent(event('change', { bubbles: true }));
      await settle();
      assert.strictEqual(select.value, choice);
    }
    assert.deepStrictEqual(writes, [{ confidential_audio: true }, { confidential_audio: false }]);
    assert.strictEqual(reads, 2, 'what else the section says about speech is read again');
  });

  await testCase('facet log dates keep local days after UTC midnight', async () => {
    const previousZone = process.env.TZ;
    process.env.TZ = 'America/Denver';
    try {
      const h = createHarness();
      await run(h, `const NativeDate = Date; Date = class extends NativeDate {
        constructor(...args) { super(...(args.length ? args : ['2026-09-08T03:00:00Z'])); }
      };`);
      assert.strictEqual(await run(h, "formatLogDay('20260907')"), 'today');
      assert.strictEqual(await run(h, "formatLogDay('20260906')"), 'yesterday');
      assert.strictEqual(await run(h, "formatLogDay('20260115')"), 'thu jan 15');
    } finally {
      if (previousZone === undefined) delete process.env.TZ;
      else process.env.TZ = previousZone;
    }
  });

  await testCase('facet history renders stored metadata as text with exact details', async () => {
    const h = createHarness();
    const malicious = '<img src=x onerror=alert(1)>';
    await run(h, 'renderLogDay(' + JSON.stringify({day:malicious,entries:[
      {action:'entity_attach',actor:malicious,params:{entity:malicious}},
      {action:malicious,actor:'agent'},
      {action:'constructor',actor:'agent'}
    ]}) + ', true)');
    const log = h.document.getElementById('logEntries');
    assert.strictEqual(log.querySelectorAll('img').length, 0);
    assert.strictEqual(log.querySelectorAll('.log-row').length, 3);
    assert.ok(log.textContent.includes(malicious));
    assert.ok(log.textContent.includes('entity_attach'));
    assert.strictEqual(log.querySelectorAll('summary')[2].textContent, 'constructor');
    assert.strictEqual(log.querySelector('.log-day-label').textContent, malicious);
    const firstDetail = log.querySelector('details');
    await run(h, 'renderLogDay({day:"20260906",entries:[{action:"entity_attach",actor:"agent"}]},false)');
    assert.strictEqual(log.querySelector('details'), firstDetail, 'pagination preserves existing disclosures');
  });

  await testCase('AC1 unified list and empty state', async () => {
    const harness = createHarness();
    await run(harness, 'loadFacetsList()');
    const rows = harness.document.querySelectorAll('#facetsList .facet-list-row');
    assert.strictEqual(rows.length, 3);
    for (const [slug, config] of harness.facets) {
      const row = rows.find((candidate) => candidate.getAttribute('href') === '/app/settings/facets/' + slug);
      assert.ok(row, 'row exists for ' + slug);
      assert.strictEqual(row.querySelector('.facet-list-swatch').style.backgroundColor, config.color);
      assert.strictEqual(Boolean(row.querySelector('.facet-list-muted')), config.muted);
      assert.ok(row.querySelector('.facet-list-chevron'));
    }
    const list = harness.document.getElementById('facetsList');
    const muted = rows.map((row) => Boolean(row.querySelector('.facet-list-muted')));
    assert.deepStrictEqual(muted, muted.slice().sort((a, b) => a - b), 'the muted ones come last');
    assert.ok(muted.includes(true) && muted.includes(false));
    assert.strictEqual(list.children[0].classList.contains('facets-list-action'), true, 'adding one comes first');
    harness.facets.clear();
    await run(harness, 'loadFacetsList()');
    const empty = harness.document.querySelector('#facetsList .facets-list-empty');
    assert.ok(empty);
    assert.ok(empty.textContent.includes('without needing two journals'));
    assert.strictEqual(harness.document.querySelectorAll('#facetsList .facets-list-empty button').length, 1);
  });

  await testCase('mobile support opens the support app and retired fragments replace their history entry', async () => {
    const harness = createHarness();
    const select = harness.document.getElementById('navSelect');
    select.value = 'support';
    select.dispatchEvent(event('change', {target: select}));
    await settle();
    assert.strictEqual(harness.window.location.assigned, '/app/support/');
    assert.strictEqual(harness.window.location.hash, '', 'selection does not create a dead settings fragment');
    assert.strictEqual(harness.window.location.replaced, undefined, 'selection preserves the settings page in history');
    harness.window.location.hash = '#support';
    await run(harness, 'initFromHash()');
    assert.strictEqual(harness.window.location.replaced, '/app/support/', 'opening an old fragment replaces it, so Back can leave');
    harness.window.location.replaced = undefined;
    harness.window.location.hash = '#support';
    for (const listener of harness.windowListeners.hashchange || []) listener(event('hashchange'));
    await settle();
    assert.strictEqual(harness.window.location.replaced, '/app/support/', 'history navigation handles the old fragment too');
  });

  await testCase('settings tabs preserve browser history', async () => {
    const harness = createHarness();
    const guide = harness.document.querySelector('.settings-nav-item[data-section="guide"]');
    const facets = harness.document.querySelector('.settings-nav-item[data-section="facets"]');
    await click(facets);
    assert.strictEqual(harness.window.location.hash, '#facets');
    assert.strictEqual(facets.getAttribute('aria-selected'), 'true');
    await click(facets);
    harness.window.history.back();
    await settle();
    assert.strictEqual(harness.window.location.hash, '');
    assert.strictEqual(guide.getAttribute('aria-selected'), 'true');
    await click(facets);
    await click(guide);
    assert.strictEqual(harness.window.location.hash, '#guide');
    harness.window.history.back();
    await settle();
    assert.strictEqual(harness.window.location.hash, '#facets');
    assert.strictEqual(facets.getAttribute('aria-selected'), 'true');
    harness.window.history.back();
    await settle();
    assert.strictEqual(harness.window.location.hash, '');
    assert.strictEqual(guide.getAttribute('aria-selected'), 'true');
  });

  await testCase('AC2 rendered row drives detail bootstrap and lazy tabs', async () => {
    const harness = createHarness();
    await run(harness, 'loadFacetsList()');
    const route = harness.document.querySelector('#facetsList .facet-list-row').getAttribute('href');
    const slug = route.split('/').filter(Boolean).pop();
    harness.window.location.pathname = route;
    harness.window.location.href = route;
    await run(harness, 'initSettingsWorkspace()');
    assert.ok(harness.document.getElementById('facetDetailTabAppearance'));
    assert.ok(harness.document.getElementById('facetDetailTabActivities'));
    assert.ok(harness.document.getElementById('facetDetailTabActivity'));
    assert.ok(harness.document.querySelector('label[for="facetTitleInput"]').textContent);
    assert.ok(harness.document.querySelector('label[for="facetDescInput"]').textContent);
    harness.document.getElementById('facetDetailTabAppearance').dispatchEvent(event('keydown', { key: 'ArrowRight' }));
    await settle();
    assert.strictEqual(harness.document.getElementById('facetDetailTabActivities').getAttribute('aria-selected'), 'true');
    assert.strictEqual(harness.document.activeElement.id, 'facetDetailTabActivities');
    await click(harness.document.getElementById('facetDetailTabActivity'));
    assert.ok(harness.requests.some((request) => request.url === '/app/settings/api/facet/' + slug + '/activities'));
    assert.ok(harness.requests.some((request) => request.url === '/app/settings/api/facet/' + slug + '/logs'));
  });

  await testCase('AC3 sidebar persists while retired facet-gated markup stays absent', async () => {
    const harness = createHarness();
    assert.strictEqual(harness.document.querySelectorAll('#facetNavGroup').length, 0);
    assert.strictEqual(harness.document.querySelectorAll('#navSelectFacetGroup').length, 0);
    assert.strictEqual(harness.document.querySelectorAll('[data-requires-facet]').length, 0);
    await run(harness, 'loadFacetsList()');
    assert.strictEqual(harness.document.querySelectorAll('#facetNavGroup, #navSelectFacetGroup, [data-requires-facet]').length, 0);
    const mobileBack = harness.document.querySelector('#section-facets .facet-mobile-back');
    assert.ok(mobileBack);
    assert.strictEqual(mobileBack.getAttribute('href'), '/app/settings/#guide');
    harness.window.location.pathname = '/app/settings/facets/work-life';
    await run(harness, 'initSettingsWorkspace()');
    const settings = harness.document.getElementById('settings-index-view');
    assert.strictEqual(settings.hidden, false);
    assert.strictEqual(harness.document.getElementById('settings-index-content').hidden, true);
    assert.strictEqual(harness.document.getElementById('settings-facet-detail-view').hidden, false);
    assert.ok(settings.querySelector('#settingsNav'));
    assert.ok(settings.querySelector('#settings-facet-detail-view'));
  });

  await testCase('AC4 add flow preserves typed title and selected color', async () => {
    const harness = createHarness();
    await run(harness, 'loadFacetsList()');
    await click(harness.document.querySelector('#facetsList .facets-list-action'));
    assert.strictEqual(harness.document.activeElement.id, 'facetCreateName');
    assert.ok(harness.document.getElementById('facetCreateForm'));
    assert.ok(harness.document.getElementById('facetCreateCancel'));
    await click(harness.document.getElementById('facetCreateCancel'));
    assert.strictEqual(harness.document.getElementById('facetCreateModal').style.display, 'none');
    await run(harness, 'openFacetCreateModal()');
    const title = 'Reading Retreat';
    const name = harness.document.getElementById('facetCreateName');
    const swatch = harness.document.querySelectorAll('#facetCreateColors .color-swatch')[4];
    name.value = title;
    await click(swatch);
    const color = swatch.dataset.color;
    harness.document.getElementById('facetCreateForm').dispatchEvent(event('submit', { bubbles: true }));
    await settle();
    const request = harness.requests.find((candidate) => candidate.method === 'POST' && candidate.url === '/app/settings/api/facet');
    assert.deepStrictEqual(request.body, { title, color, emoji: '' });
    assert.strictEqual(harness.facets.get('reading-retreat').title, title);
    assert.strictEqual(harness.facets.get('reading-retreat').color, color);
  });

  await testCase('add facet dialog passes optional description and chosen icon from the unified picker', async () => {
    const harness = createHarness();
    await run(harness, 'loadFacetsList()');
    await run(harness, 'openFacetCreateModal()');
    harness.document.getElementById('facetCreateName').value = 'Consulting';
    harness.document.getElementById('facetCreateDesc').value = 'Client work and invoices';
    await click(harness.document.getElementById('facetCreateIconTrigger'));
    await settle();
    assert.strictEqual(harness.document.getElementById('iconPickerModal').style.display, 'block');
    const briefcaseBtn = harness.document.querySelector('#iconResultsGrid .icon-result-btn');
    assert.ok(briefcaseBtn);
    await click(briefcaseBtn);
    await click(harness.document.getElementById('applyIconBtn'));
    await settle();
    assert.strictEqual(harness.document.getElementById('iconPickerModal').style.display, 'none');
    harness.document.getElementById('facetCreateForm').dispatchEvent(event('submit', { bubbles: true }));
    await settle();
    const request = harness.requests.find((candidate) => candidate.method === 'POST' && candidate.url === '/app/settings/api/facet');
    assert.strictEqual(request.body.title, 'Consulting');
    assert.strictEqual(request.body.description, 'Client work and invoices');
    assert.strictEqual(request.body.icon, 'briefcase');
    assert.strictEqual(request.body.emoji, '');
  });

  await testCase('missing description cues appear only when a journal has multiple enabled facets', async () => {
    const harness = createHarness();
    harness.facets.get('work-life').description = '';
    harness.facets.get('zeta-project').description = 'Zeta projects';
    await run(harness, 'loadFacetsList()');
    const missingRows = harness.document.querySelectorAll('#facetsList .facet-list-desc--missing');
    assert.strictEqual(missingRows.length, 1);

    harness.window.location.pathname = '/app/settings/facets/work-life';
    await run(harness, 'initSettingsWorkspace()');
    await settle();
    assert.strictEqual(harness.document.getElementById('facetDescMissingNote').hidden, false);

    // With only one enabled facet, neither list nor detail shows the missing-description cue.
    harness.facets.delete('zeta-project');
    await run(harness, 'loadFacetsList()');
    assert.strictEqual(harness.document.querySelectorAll('#facetsList .facet-list-desc--missing').length, 0);
    await run(harness, 'initSettingsWorkspace()');
    await settle();
    assert.strictEqual(harness.document.getElementById('facetDescMissingNote').hidden, true);
  });

  await testCase('keeping an automatic description is explicit and later suggestions stay separate', async () => {
    const h = createHarness();
    const desc = part => h.document.getElementById('facetDesc' + part);
    const writes = () => h.requests.filter(r => r.method === 'PUT');
    const config = h.facets.get('work-life');
    const first = 'meetings & invoices';
    const later = 'planning <books> & reviewing invoices';
    Object.assign(config, { id: 'work-1', description: first, description_automatic: true, description_suggestion: first });
    h.window.location.pathname = '/app/settings/facets/work-life';
    await run(h, 'initSettingsWorkspace()');
    assert.strictEqual(desc('Keep').hidden, false);
    assert.strictEqual(desc('Suggestion').hidden, true);
    desc('Display').dispatchEvent(event('keydown', { key: 'Enter' }));
    assert.strictEqual(h.document.activeElement, desc('Input'));
    desc('Input').dispatchEvent(event('blur'));
    assert.strictEqual(writes().length, 0);
    await run(h, "saveFacetField('color', '#001122', null)");
    assert.deepStrictEqual(writes()[0].body, { color: '#001122' });
    assert.strictEqual(desc('Keep').hidden, false);
    config.description_suggestion = later;
    await click(desc('Keep'));
    assert.deepStrictEqual(writes()[1].body, { description: first, expected_id: 'work-1' });
    assert.strictEqual(desc('Display').textContent, first);
    assert.strictEqual(desc('Keep').hidden, true);
    assert.strictEqual(desc('Suggestion').hidden, false);
    assert.strictEqual(desc('Suggestion').open, false);
    desc('Suggestion').open = true;
    desc('Suggestion').dispatchEvent(event('toggle'));
    assert.strictEqual(writes().length, 2);
    assert.strictEqual(desc('SuggestionText').textContent, later);
    await click(desc('Use'));
    assert.deepStrictEqual(writes()[2].body, { description: later, expected_id: 'work-1' });
    assert.strictEqual(desc('Suggestion').hidden, true);
    assert.strictEqual(desc('Undo').hidden, false);
    await click(desc('Undo'));
    assert.strictEqual(desc('Display').textContent, first);
    await click(desc('Display'));
    desc('Input').value = '';
    desc('Input').dispatchEvent(event('input'));
    assert.strictEqual(desc('Suggestion').hidden, true);
    desc('Input').dispatchEvent(event('blur'));
    await settle();
    assert.deepStrictEqual(writes().at(-1).body, { description: '', expected_id: 'work-1' });
    await run(h, 'initSettingsWorkspace()');
    assert.strictEqual(desc('Display').textContent, later);
    assert.strictEqual(desc('Keep').hidden, false);
    assert.strictEqual(desc('Undo').hidden, true);
  });

  await testCase('failed description edits keep the draft for another save and do not mark it saved', async () => {
    const h = createHarness();
    h.window.location.pathname = '/app/settings/facets/work-life';
    await run(h, 'initSettingsWorkspace()');
    const desc = part => h.document.getElementById('facetDesc' + part);
    const original = desc('Display').textContent;
    const fetch = h.window.fetch;
    h.window.fetch = async () => response({ error: 'not that', reason_code: 'invalid_request_value' }, 400);
    await click(desc('Display'));
    desc('Input').value = 'new wording';
    desc('Input').dispatchEvent(event('input'));
    desc('Input').dispatchEvent(event('blur'));
    await settle();
    assert.strictEqual(desc('Display').textContent, original);
    assert.strictEqual(desc('Input').value, 'new wording');
    assert.strictEqual(desc('Input').readOnly, false);
    assert.ok(desc('Field-hint').classList.contains('status-error'));
    h.window.fetch = fetch;
    desc('Input').focus();
    desc('Input').dispatchEvent(event('blur'));
    await settle();
    assert.deepStrictEqual(h.requests.find(r => r.method === 'PUT').body, { description: 'new wording' });
    assert.strictEqual(desc('Display').textContent, 'new wording');
    assert.strictEqual(desc('Field-hint').classList.contains('status-error'), false);
  });

  await testCase('a refused choice does not replace owner wording or close the suggestion', async () => {
    const h = createHarness();
    const config = h.facets.get('work-life');
    Object.assign(config, { id: 'original', description_suggestion: 'a suggestion' });
    h.window.location.pathname = '/app/settings/facets/work-life';
    await run(h, 'initSettingsWorkspace()');
    const desc = part => h.document.getElementById('facetDesc' + part);
    config.id = 'replacement';
    desc('Suggestion').open = true;
    await click(desc('Use'));
    assert.strictEqual(desc('Suggestion').open, true);
    assert.strictEqual(desc('Display').textContent, 'work notes');
    assert.strictEqual(h.window.SolFocus.isBusy(desc('Use')), false);
    assert.strictEqual(desc('Undo').hidden, true);
    assert.ok(desc('Field-hint').classList.contains('status-error'));
  });

  await testCase('a late save belongs only to the facet visit that sent it, even for a reused slug', async () => {
    for (const next of ['work-life', 'zeta-project']) {
      const h = createHarness();
      const desc = part => h.document.getElementById('facetDesc' + part);
      const config = { description: 'same', description_automatic: true, description_suggestion: 'same' };
      Object.assign(h.facets.get('work-life'), config, { id: 'first' });
      h.window.location.pathname = '/app/settings/facets/work-life';
      await run(h, 'initSettingsWorkspace()');
      const fetch = h.window.fetch;
      let finish;
      h.window.fetch = async (url, opts) => opts?.method === 'PUT'
        ? new Promise(resolve => { finish = resolve; }) : fetch(url, opts);
      await click(desc('Keep'));
      h.window.fetch = fetch;
      Object.assign(h.facets.get(next), config, { id: 'second' });
      h.window.location.pathname = '/app/settings/facets/' + next;
      await run(h, 'initSettingsWorkspace()');
      assert.strictEqual(h.window.SolFocus.isBusy(desc('Keep')), false);
      await click(desc('Keep'));
      assert.deepStrictEqual(h.requests.find(r => r.method === 'PUT').body, { description: 'same', expected_id: 'second' });
      finish(response({ success: true, config: { id: 'first', description: 'late' } }));
      await settle();
      assert.strictEqual(desc('Display').textContent, 'same');
      assert.strictEqual(desc('Keep').hidden, true);
    }
  });

  await testCase('facet color dialog saves swatches and custom hex values', async () => {
    const harness = createHarness();
    const route = '/app/settings/facets/work-life';
    const api = '/app/settings/api/facet/work-life';
    harness.window.location.pathname = route;
    harness.window.location.href = route;
    await run(harness, 'initSettingsWorkspace()');

    const { document } = harness;
    const trigger = document.getElementById('colorTrigger');
    const modal = document.getElementById('colorPickerModal');
    const apply = document.getElementById('saveColorBtn');
    const custom = document.getElementById('customColorInput');
    custom.reportValidity = () => new RegExp('^' + custom.getAttribute('pattern') + '$').test(custom.value);

    // The browser resolves the CSS variables and mixes, then supplies sRGB
    // bytes to the native color input. The browser proof checks those colors.
    harness.window.getComputedStyle = () => ({ borderTopColor: 'rgb(200, 120, 40)' });
    const createElement = document.createElement.bind(document);
    document.createElement = (tag) => {
      const el = createElement(tag);
      if (tag === 'canvas') {
        el.getContext = () => ({
          fillRect() {},
          getImageData() { return { data: [200, 120, 40, 255] }; },
        });
      }
      return el;
    };

    const colors = document.querySelectorAll('#colorSwatches .color-swatch');
    for (const prefix of ['var(', '#']) {
      await click(trigger);
      const swatch = colors.find((el) => el.dataset.color.startsWith(prefix));
      swatch.dispatchEvent(event('keydown', { key: 'Enter', bubbles: true }));
      await click(apply);
      const write = harness.requests.filter((req) => req.method === 'PUT' && req.url === api).at(-1);
      assert.deepStrictEqual(write?.body, { color: swatch.dataset.color });
      assert.strictEqual(harness.facets.get('work-life').color, swatch.dataset.color);
      assert.strictEqual(modal.style.display, 'none');
      assert.strictEqual(document.activeElement, trigger);

      await click(trigger);
      assert.ok(swatch.classList.contains('selected'));
      assert.strictEqual(custom.value, prefix === '#' ? swatch.dataset.color : '#c87828');
      modal.dispatchEvent(event('keydown', { key: 'Escape', bubbles: true }));
    }

    await click(trigger);
    custom.value = '#12';
    custom.dispatchEvent(event('input', { bubbles: true }));
    const writesBefore = harness.requests.filter((req) => req.method === 'PUT').length;
    await click(apply);
    assert.strictEqual(harness.requests.filter((req) => req.method === 'PUT').length, writesBefore);
    assert.strictEqual(modal.style.display, 'block');

    custom.value = '#123456';
    custom.dispatchEvent(event('input', { bubbles: true }));
    await click(apply);
    assert.strictEqual(harness.facets.get('work-life').color, '#123456');
    assert.strictEqual(modal.style.display, 'none');
  });

  await testCase('AC5 no selected-facet cookie write on exercised paths', async () => {
    const harness = createHarness();
    await run(harness, 'loadFacetsList()');
    const route = harness.document.querySelector('#facetsList .facet-list-row').getAttribute('href');
    harness.window.location.pathname = route;
    await run(harness, 'initSettingsWorkspace()');
    await run(harness, 'openFacetCreateModal()');
    harness.document.getElementById('facetCreateName').value = 'Cookie Check';
    await click(harness.document.querySelector('#facetCreateColors .color-swatch'));
    harness.document.getElementById('facetCreateForm').dispatchEvent(event('submit', { bubbles: true }));
    await settle();
    await click(harness.document.getElementById('facetMuteAction'));
    assert.ok(!harness.document.cookieWrites.some((value) => value.includes('selectedFacet=')));
  });

  await testCase('AC6 no shell facet event or globals are required', async () => {
    const harness = createHarness();
    assert.strictEqual(harness.window.selectedFacet, undefined);
    assert.strictEqual(harness.window.facetsData, undefined);
    assert.strictEqual((harness.windowListeners['facet.switch'] || []).length, 0);
    assert.strictEqual((harness.document.listeners['facet.switch'] || []).length, 0);
    await run(harness, 'loadFacetsList()');
    const route = harness.document.querySelector('#facetsList .facet-list-row').getAttribute('href');
    harness.window.location.pathname = route;
    await run(harness, 'initSettingsWorkspace()');
    assert.strictEqual(harness.window.selectedFacet, undefined);
    assert.strictEqual(harness.window.facetsData, undefined);
  });

  await testCase('AC7 retired setup is absent for populated and empty lists', async () => {
    const harness = createHarness();
    await run(harness, 'loadFacetsList()');
    assert.strictEqual(Boolean(harness.document.getElementById('setupSection')), false);
    assert.strictEqual(Boolean(harness.document.getElementById('createPersonalBtn')), false);
    harness.facets.clear();
    await run(harness, 'loadFacetsList()');
    assert.strictEqual(Boolean(harness.document.getElementById('setupSection')), false);
    assert.strictEqual(Boolean(harness.document.getElementById('createPersonalBtn')), false);
  });

  await testCase('AC8 mute round trip refreshes detail and list state', async () => {
    const harness = createHarness();
    await run(harness, 'loadFacetsList()');
    const route = harness.document.querySelector('#facetsList .facet-list-row').getAttribute('href');
    harness.window.location.pathname = route;
    await run(harness, 'initSettingsWorkspace()');
    const action = harness.document.getElementById('facetMuteAction');
    assert.strictEqual(action.textContent, 'mute');
    await click(action);
    assert.strictEqual(action.textContent, 'unmute');
    assert.strictEqual(harness.facets.get('work-life').muted, true);
    await click(action);
    assert.strictEqual(action.textContent, 'mute');
    assert.strictEqual(harness.facets.get('work-life').muted, false);
    await run(harness, 'loadFacetsList()');
    const workRow = harness.document.querySelector(
      '#facetsList .facet-list-row[href="/app/settings/facets/work-life"]'
    );
    assert.ok(workRow, 'work-life row remains present after unmuting');
    assert.strictEqual(Boolean(workRow.querySelector('.facet-list-muted')), false);
  });

  await testCase('facet delete: the foot of the page offers it, except for the last facet that is not muted', async () => {
    const harness = createHarness();
    harness.window.location.pathname = '/app/settings/facets/work-life';
    await run(harness, 'initSettingsWorkspace()');
    await settle();
    const C = await run(harness, 'FACET_DELETE_COPY');
    const button = harness.document.getElementById('facetDeleteBtn');
    const note = harness.document.getElementById('facetDeleteNote');
    assert.strictEqual(harness.document.getElementById('facetDeleteFoot').hidden, false);
    assert.strictEqual(button.hidden, false);
    assert.strictEqual(button.textContent, C.button);
    assert.strictEqual(note.hidden, true);
    const foot = harness.document.getElementById('facetDeleteFoot');
    assert.strictEqual(foot.parentElement.id, 'settings-facet-detail-view', 'it belongs to the facet, not to a tab');

    const last = createHarness();
    last.facets.get('zeta-project').muted = true;
    last.window.location.pathname = '/app/settings/facets/work-life';
    await run(last, 'initSettingsWorkspace()');
    await settle();
    assert.strictEqual(last.document.getElementById('facetDeleteBtn').hidden, true, 'the last facet that is not muted has no button');
    assert.strictEqual(last.document.getElementById('facetDeleteNote').hidden, false);
    assert.strictEqual(last.document.getElementById('facetDeleteNote').textContent, C.last, 'in its place, why and what to do');
    await click(last.document.getElementById('facetMuteAction'));
    await settle();
    assert.strictEqual(last.document.getElementById('facetDeleteBtn').hidden, false, 'once muted it can be deleted');
    assert.strictEqual(last.document.getElementById('facetDeleteNote').hidden, true);

    const unread = createHarness();
    const original = unread.context.fetch;
    unread.context.fetch = async (url, options) => (String(url).endsWith('facets?all=true') ? Promise.reject(new TypeError('Failed to fetch')) : original(url, options));
    unread.window.location.pathname = '/app/settings/facets/work-life';
    await run(unread, 'initSettingsWorkspace()');
    await settle();
    assert.strictEqual(unread.document.getElementById('facetDeleteBtn').hidden, false, 'a failed read leaves the button: the journal still refuses the last one');
  });

  await testCase('facet delete: the dialog, its erase step, and where the page goes after', async () => {
    const harness = createHarness();
    const stored = new Map();
    harness.window.sessionStorage = {
      getItem: (key) => (stored.has(key) ? stored.get(key) : null),
      setItem: (key, value) => stored.set(key, String(value)),
      removeItem: (key) => stored.delete(key),
    };
    const shown = [];
    harness.window.AppServices.notifications = { show: (notice) => shown.push(notice) };
    const original = harness.context.fetch;
    const deletes = [];
    let answer = { status: 200, body: { success: true, trash: { id: 'T-facet', erase_at: '2099-11-17T00:00:00Z' } } };
    harness.context.fetch = async (url, options = {}) => {
      if (options.method === 'DELETE' && String(url).startsWith('/app/settings/api/facet/')) {
        deletes.push({ url: String(url), body: JSON.parse(options.body) });
        return response(answer.body, answer.status);
      }
      return original(url, options);
    };
    harness.window.location.pathname = '/app/settings/facets/work-life';
    await run(harness, 'initSettingsWorkspace()');
    await settle();
    const C = await run(harness, 'FACET_DELETE_COPY');
    const byId = (id) => harness.document.getElementById(id);
    await click(byId('facetDeleteBtn'));
    assert.strictEqual(byId('facetDeleteModal').style.display, 'flex');
    assert.strictEqual(harness.document.activeElement, byId('facetDeleteModalConfirm'), 'focus lands on the reversible act');
    assert.strictEqual(byId('facetDeleteModalTitle').textContent, C.move.title);
    const paragraphs = () => byId('facetDeleteModalBody').children;
    assert.strictEqual(paragraphs()[0].textContent, 'Work Life', 'the meta is its title');
    assert.deepStrictEqual(paragraphs().slice(1).map((node) => node.textContent),
      [C.move.reach, C.move.lead, C.list.join(' '), `${C.move.stays} ${C.move.newName}`, C.recovering], 'what moves, what stays (a new facet of this name holds its segments), and what recovering does not put back');
    assert.strictEqual(paragraphs()[3].children.length, C.list.length, 'the list is fixed words with no counts');
    await click(byId('facetDeleteModalErase'));
    assert.strictEqual(byId('facetDeleteModalTitle').textContent, C.erase.title);
    assert.ok(byId('facetDeleteModalHeader').classList.contains('danger'));
    assert.deepStrictEqual(paragraphs().slice(1).map((node) => node.textContent),
      [C.erase.reach, C.erase.lead, C.list.join(' '), `${C.erase.stays} ${C.erase.newName}`], 'the erase step says nothing about recovering');
    // A renamed facet keeps its old folder, so a new facet given the shown name
    // would hold none of its segments: the line isn't said.
    const renamed = await run(harness, "facetDeleteBody('move', 'Renamed Since').map((node) => node.textContent)");
    assert.ok(renamed.includes(C.move.stays), 'a title that is not its folder says only what stays');
    // The journal says whether the name leads back: 工作 does, and the page
    // couldn't tell from its letters. An older folder name may not.
    for (const [gives, line] of [[true, `${C.move.stays} ${C.move.newName}`], [false, C.move.stays]]) {
      const told = await run(harness, `facetDetailTitleRead = '工作'; facetDetailTitleGivesName = ${gives}; facetDeleteBody('move', '工作').map((node) => node.textContent)`);
      assert.ok(told.includes(line), `${gives}`);
    }
    assert.strictEqual(harness.document.activeElement, byId('facetDeleteModalBack'));
    await click(byId('facetDeleteModalBack'));
    await click(byId('facetDeleteModalConfirm'));
    await settle();
    assert.deepStrictEqual(deletes[0], { url: '/app/settings/api/facet/work-life', body: { consent: true } });
    assert.strictEqual(harness.window.location.href, '/app/settings/#facets', 'after a move the page goes to the facet list');
    const stash = JSON.parse(stored.get('journal-facet-delete-receipt'));
    assert.strictEqual(stash.outcome.kind, 'moved');
    assert.strictEqual(stash.outcome.trashId, 'T-facet');
    assert.strictEqual(byId('facetDeleteModal').style.display, 'none');

    // The list shows the receipt; its recover reloads the list.
    await run(harness, 'showStashedFacetReceipt()');
    const receipt = shown.at(-1);
    assert.strictEqual(receipt.title, C.receipt.moved.title);
    assert.strictEqual(JSON.stringify(receipt.buttons.map((b) => b.label)), JSON.stringify([C.buttons.recover, C.buttons.openTrash]));
    assert.strictEqual(stored.has('journal-facet-delete-receipt'), false, 'the receipt shows once');
    const recovered = [];
    harness.context.fetch = async (url, options = {}) => {
      if (String(url) === '/app/settings/api/trash/recover') {
        recovered.push(JSON.parse(options.body));
        return response({ done: ['T-facet'], failed: [] });
      }
      return original(url, options);
    };
    const before = harness.requests.filter((request) => request.url === '/app/settings/api/facets?all=true').length;
    await receipt.buttons[0].onClick();
    assert.deepStrictEqual(recovered[0].ids, ['T-facet']);
    assert.ok(harness.requests.filter((request) => request.url === '/app/settings/api/facets?all=true').length > before, 'recover reloads the list');
    assert.strictEqual(shown.at(-1).title, C.receipt.recovered.title.replace('{noun}', C.noun));

    // Erase now asks for it; a refusal stays on the page with its own words.
    harness.context.fetch = async (url, options = {}) => {
      if (options.method === 'DELETE') {
        deletes.push({ url: String(url), body: JSON.parse(options.body) });
        return response(answer.body, answer.status);
      }
      return original(url, options);
    };
    harness.window.location.href = '/app/settings/facets/work-life';
    answer = { status: 409, body: { success: false, reason: 'last_facet', error: 'SERVER WORDS' } };
    await click(byId('facetDeleteBtn'));
    await click(byId('facetDeleteModalErase'));
    await click(byId('facetDeleteModalEraseConfirm'));
    await settle();
    assert.deepStrictEqual(deletes.at(-1).body, { consent: true, erase: true, backups: false });
    assert.strictEqual(harness.window.location.href, '/app/settings/facets/work-life', 'a refusal stays on the page');
    assert.strictEqual(shown.at(-1).title, C.receipt.eraseRefused.title.replace('{noun}', C.noun));
    assert.strictEqual(shown.at(-1).message, C.refused.last_facet);
    assert.ok(!JSON.stringify(shown.at(-1)).includes('SERVER WORDS'), 'no server reason reaches the owner');
    answer = { status: 409, body: { success: false, reason: 'gone' } };
    await click(byId('facetDeleteBtn'));
    await click(byId('facetDeleteModalConfirm'));
    await settle();
    assert.strictEqual(shown.at(-1).title, C.receipt.moveRefused.title);
    assert.strictEqual(shown.at(-1).message, C.refused.gone);
    answer = { status: 400, body: { reason_code: 'invalid_request_value', error: 'SERVER WORDS' } };
    await click(byId('facetDeleteBtn'));
    await click(byId('facetDeleteModalConfirm'));
    await settle();
    assert.strictEqual(shown.at(-1).message, C.receipt.moveRefused.message, 'a refusal with no reason of its own is other');
    // An error after the start may have moved it all the same.
    answer = { status: 500, body: { reason_code: 'settings_operation_failed', error: 'SERVER WORDS' } };
    await click(byId('facetDeleteBtn'));
    await click(byId('facetDeleteModalConfirm'));
    await settle();
    assert.strictEqual(shown.at(-1).title, C.receipt.noAnswerMove.title, 'an error is no refusal');
    harness.context.fetch = async (url, options = {}) => (options.method === 'DELETE' ? Promise.reject(new TypeError('Failed to fetch')) : original(url, options));
    await click(byId('facetDeleteBtn'));
    await click(byId('facetDeleteModalConfirm'));
    await settle();
    assert.strictEqual(shown.at(-1).title, C.receipt.noAnswerMove.title, 'no answer: it may already be in the trash');
    assert.strictEqual(shown.at(-1).message, C.receipt.noAnswerMove.message);
  });

  await testCase('G3-19 notifications guide row opens health, facets moves out of help', async () => {
    const harness = createHarness();
    const notifRow = harness.document
      .querySelectorAll('.sapp')
      .find((row) => row.getAttribute('href') === '/app/health/#quiet-notifs-section');
    assert.ok(notifRow, 'quiet notifications guide row exists');
    assert.strictEqual(notifRow.tagName, 'A', 'row is a link like its sibling guide rows');
    assert.strictEqual(notifRow.getAttribute('href'), '/app/health/#quiet-notifs-section');
    assert.ok(notifRow.querySelector('.sapp-open'), 'row carries the same "open ›" affordance as its siblings');
    assert.strictEqual(
      harness.document.querySelectorAll('.sapp-muted, .sapp-tag').length,
      0,
      'the dead "built in" tag/muted row is gone'
    );

    const facetsLabel = harness.document
      .getElementById('tab-facets')
      .closest('.settings-nav-group')
      .querySelector('.settings-nav-label');
    assert.strictEqual(facetsLabel.textContent, 'data', 'desktop nav files facets under data, not help');

    const facetsOption = harness.document.querySelector('option[value="facets"]');
    assert.strictEqual(
      facetsOption.parentElement.getAttribute('label'),
      'data',
      'mobile nav select files facets under data, not help'
    );
  });

  await testCase('G3-107 notifications guide card links to the health log with a description and an action', async () => {
    const harness = createHarness();
    const guideSection = harness.document.getElementById('section-guide');
    const notifRow = guideSection
      .querySelectorAll('.sapp')
      .find((row) => row.getAttribute('href') === '/app/health/#quiet-notifs-section');
    assert.ok(notifRow, 'quiet notifications guide row still exists');
    assert.strictEqual(
      notifRow.getAttribute('href'),
      '/app/health/#quiet-notifs-section',
      'the anchor is unchanged'
    );
    assert.ok(notifRow.querySelector('.sapp-desc').textContent.trim().length > 0, 'the card carries a description');
    assert.ok(notifRow.querySelector('.sapp-open').textContent.trim().length > 0, 'the card carries an action label');
  });

  await testCase('Settings retires empty API-keys and Sync tabs (moved to /app/sources/)', async () => {
    const harness = createHarness();
    assert.strictEqual(
      harness.document.getElementById('tab-apikeys'),
      null,
      'empty API keys tab is retired'
    );
    assert.strictEqual(
      harness.document.getElementById('section-apikeys'),
      null,
      'empty API keys section is retired'
    );
    assert.strictEqual(
      harness.document.getElementById('field-env-plaud'),
      null,
      'legacy PLAUD_ACCESS_TOKEN input is retired'
    );
    assert.strictEqual(
      harness.document.getElementById('tab-sync'),
      null,
      'Sync tab is retired into /app/sources/'
    );
    assert.strictEqual(
      harness.document.getElementById('section-sync'),
      null,
      'Sync section is retired into /app/sources/'
    );
    assert.strictEqual(
      harness.document.getElementById('plaudSyncCard'),
      null,
      'Plaud card moved out of Settings into /app/sources/plaud'
    );
  });

  await testCase('G3-21 transcription/vision show an explicit loading state', async () => {
    const harness = createHarness();
    for (const id of ['transcriptionLoadState', 'visionLoadState']) {
      assert.strictEqual(
        harness.document.getElementById(id).textContent,
        'loading settings…',
        id + ' must not be a blank pane while its read is in flight'
      );
    }
    // Isolate the vision load-state wiring from the shared shell's Drawer
    // helper (not loaded by this harness) by stubbing the renderer.
    await run(harness, 'populateVision = () => {}');
    harness.context.fetch = async () => response({ max_extractions: 20 });
    await run(harness, 'loadVision()');
    assert.strictEqual(
      harness.document.getElementById('visionLoadState').textContent,
      '',
      'a resolved read clears the loading state'
    );
  });

  await testCase('G3-116 storage/facets show a loading state while their reads are in flight', async () => {
    const harness = createHarness();
    assert.ok(
      harness.document.getElementById('storageLoadState').textContent.trim().length > 0,
      'storage must not be a blank pane while its read is in flight'
    );
    assert.ok(
      harness.document.querySelector('#facetsList .text-muted').textContent.trim().length > 0,
      'facets must not be a blank list while its read is in flight'
    );
  });

  await testCase('storage measurements cannot overwrite retention edits or block the form', async () => {
    const h = createHarness();
    const config = {retention: {raw_media: 'days', raw_media_days: 14, per_stream: {}, journal_logs: {}}, streams: []};
    let resolveScan;
    let scans = 0;
    h.window.logError = () => {};
    h.window.apiJson = url => {
      if (url === '/app/settings/api/storage/config') return Promise.resolve(config);
      assert.strictEqual(url, '/app/settings/api/storage');
      scans++;
      return new Promise(resolve => { resolveScan = resolve; });
    };
    // The existing renderer owns these helpers; no stream overrides in this fixture.
    h.window.SettingsRender.buildStreamOverridesDrawerProps = () => null;
    await run(h, 'loadStorage()');
    assert.strictEqual(h.document.getElementById('storageSettingsForm').hidden, false);
    const input = h.document.getElementById('retentionDaysInput');
    assert.strictEqual(input.value, 14);
    input.value = '45';
    h.ctx.__eval('void measureStorage()');
    h.ctx.__eval('void measureStorage()');
    assert.strictEqual(scans, 1);
    resolveScan({summary: {raw_media_human: '4 GiB', derived_human: '2 MiB', total_segments: 3, segments_with_raw: 2, segments_purged: 1}, warnings: [], retention: {...config.retention, raw_media_days: 7}});
    await settle();
    assert.strictEqual(scans, 2, 'overlapping refreshes coalesce into one follow-up scan');
    resolveScan({summary: {raw_media_human: '4 GiB', derived_human: '2 MiB', total_segments: 3, segments_with_raw: 2, segments_purged: 1}, warnings: []});
    await settle();
    assert.strictEqual(input.value, '45');
    assert.strictEqual(h.document.getElementById('storageSummaryRaw').textContent, '4 GiB');
    assert.strictEqual(await run(h, 'storageData.retention.raw_media_days'), 14);
    h.window.apiJson = () => Promise.reject(new Error('measurement failed'));
    await run(h, 'measureStorage()');
    assert.strictEqual(input.value, '45');
    assert.strictEqual(input.disabled, false);
    assert.strictEqual(h.document.getElementById('storageSummaryRaw').textContent, '—');
    assert.strictEqual(h.document.getElementById('storageMeasurementState').querySelectorAll('button').length, 1);
  });

  await testCase('a measurement finishing after navigation cannot touch a replacement view', async () => {
    for (const fail of [false, true]) {
      const h = createHarness();
      let finish;
      h.window.apiJson = () => new Promise((resolve, reject) => { finish = fail ? reject : resolve; });
      const pending = run(h, 'measureStorage()');
      const original = h.document.getElementById('storageSummaryCard');
      const replacement = h.document.createElement('div');
      replacement.id = 'storageSummaryCard';
      replacement.setAttribute('id', 'storageSummaryCard');
      original.remove();
      h.document.body.appendChild(replacement);
      finish(fail ? new Error('late failure') : {});
      await pending;
      assert.strictEqual(replacement.textContent, '');
      assert.strictEqual(await run(h, 'storageMeasurement'), null);
    }
  });

  await testCase('AC8 storage retention UI renders empty audio toggle and reflects keep_empty_audio state', async () => {
    {
      const h = createHarness();
      h.window.SettingsRender.buildStreamOverridesDrawerProps = () => null;
      h.context.fetch = async (url, opts) => {
        const u = String(url);
        if (u.includes('api/storage/config')) {
          return response({
            retention: { raw_media: 'days', raw_media_days: 30, keep_empty_audio: true, per_stream: {}, journal_logs: {} },
            streams: [],
          });
        }
        if (u.includes('api/storage')) return response({ summary: {}, warnings: [] });
        return response({});
      };
      await run(h, 'loadStorage()');
      const toggle = h.document.getElementById('emptyAudioKeep');
      const status = h.document.getElementById('emptyAudioStatus');
      const retentionStatus = h.document.getElementById('retentionStatus');
      assert.strictEqual(toggle.checked, true);
      assert.strictEqual(status.textContent, 'currently: keep audio with no speech.');
      assert.strictEqual(retentionStatus.textContent, 'currently: list originals for removal after 30 days, except audio with no speech.');
    }

    {
      const h = createHarness();
      h.window.SettingsRender.buildStreamOverridesDrawerProps = () => null;
      h.context.fetch = async (url, opts) => {
        const u = String(url);
        if (u.includes('api/storage/config')) {
          return response({
            retention: { raw_media: 'keep', raw_media_days: null, keep_empty_audio: false, per_stream: {}, journal_logs: {} },
            streams: [],
          });
        }
        if (u.includes('api/storage')) return response({ summary: {}, warnings: [] });
        return response({});
      };
      await run(h, 'loadStorage()');
      const toggle = h.document.getElementById('emptyAudioKeep');
      const status = h.document.getElementById('emptyAudioStatus');
      const retentionStatus = h.document.getElementById('retentionStatus');
      assert.strictEqual(toggle.checked, false);
      assert.strictEqual(status.textContent, 'currently: list audio with no speech for removal after processing.');
      assert.strictEqual(retentionStatus.textContent, 'currently: keep everything except audio with no speech.');
    }
  });

  await testCase('AC8 storage retention UI toggling silent audio fires PUT with empty_audio payload', async () => {
    const h = createHarness();
    h.window.SettingsRender.buildStreamOverridesDrawerProps = () => null;
    const recordedRequests = [];
    const recordedPuts = [];
    h.context.fetch = async (url, opts = {}) => {
      const u = String(url);
      const m = String(opts.method || 'GET').toUpperCase();
      recordedRequests.push({ url: u, method: m });
      if (u.includes('api/storage/config')) {
        return response({
          retention: { raw_media: 'days', raw_media_days: 14, keep_empty_audio: false, per_stream: {}, journal_logs: {} },
          streams: [],
        });
      }
      if (u.includes('api/storage') && m === 'PUT') {
        const body = JSON.parse(opts.body || '{}');
        recordedPuts.push(body);
        return response({ success: true, retention: { empty_audio: body.empty_audio } });
      }
      if (u.includes('api/storage')) return response({ summary: {}, warnings: [] });
      return response({});
    };

    await run(h, 'loadStorage()');
    await run(h, 'setupStorageListeners()');
    assert.strictEqual(recordedRequests[0].method, 'GET');
    assert.strictEqual(recordedRequests[0].url, '/app/settings/api/storage/config');
    assert.strictEqual(recordedPuts.length, 0);

    const toggle = h.document.getElementById('emptyAudioKeep');
    assert.strictEqual(toggle.checked, false);

    toggle.dispatchEvent(event('change', { bubbles: true }));
    await new Promise(r => setTimeout(r, 0));
    assert.strictEqual(recordedPuts.length, 1);
    assert.deepStrictEqual(recordedPuts[0], { empty_audio: 'keep' });
    assert.strictEqual(toggle.checked, true);
    assert.strictEqual(h.document.getElementById('emptyAudioStatus').textContent, 'currently: keep audio with no speech.');
    assert.strictEqual(h.document.getElementById('retentionStatus').textContent, 'currently: list originals for removal after 14 days, except audio with no speech.');

    toggle.dispatchEvent(event('change', { bubbles: true }));
    await new Promise(r => setTimeout(r, 0));
    assert.strictEqual(recordedPuts.length, 2);
    assert.deepStrictEqual(recordedPuts[1], { empty_audio: 'processed' });
    assert.strictEqual(toggle.checked, false);
    assert.strictEqual(h.document.getElementById('emptyAudioStatus').textContent, 'currently: list audio with no speech for removal after processing.');
    assert.strictEqual(h.document.getElementById('retentionStatus').textContent, 'currently: list originals for removal after 14 days, and audio with no speech after processing.');
  });

  function ownerVoiceHarness(fetchImpl) {
    const h = createHarness();
    const calls = [];
    h.context.fetch = async (url, opts = {}) => {
      const call = { url: String(url), method: String(opts.method || 'GET').toUpperCase(), body: opts.body ? JSON.parse(opts.body) : null };
      calls.push(call);
      return fetchImpl(call);
    };
    return { h, calls, puts: () => calls.filter(c => c.method === 'PUT') };
  }

  async function ownerVoiceReady(h, state) {
    await run(h, `Object.assign(ownerVoice, ${JSON.stringify(state)}); renderOwnerVoice();`);
  }

  function browserToggle(h, checked) {
    const toggle = h.document.getElementById('ownerVoiceOnly');
    toggle.checked = checked;
    toggle.dispatchEvent(event('click', { bubbles: true }));
    toggle.dispatchEvent(event('change', { bubbles: true }));
    return toggle;
  }

  await testCase('leave out other voices asks for consent every time it is turned on', async () => {
    const { h, puts } = ownerVoiceHarness(async (call) => {
      if (call.method === 'PUT') return response({ success: true, config: { transcribe: { owner_voice_only: call.body.data.owner_voice_only } } });
      return response({});
    });
    await ownerVoiceReady(h, { known: true, stored: false, statusLoaded: true, statusFailed: false, available: true, today: { left_out_s: 0, recordings: 0 }, pending: 0 });
    const modal = h.document.getElementById('ownerVoiceConsentModal');
    const toggle = h.document.getElementById('ownerVoiceOnly');

    for (const dismiss of ['cancel', 'escape', 'backdrop']) {
      browserToggle(h, true);
      await settle();
      assert.strictEqual(modal.style.display, 'block', dismiss);
      assert.strictEqual(toggle.checked, false, dismiss);
      if (dismiss === 'cancel') h.document.getElementById('ownerVoiceConsentCancel').dispatchEvent(event('click', { bubbles: true }));
      if (dismiss === 'escape') modal.dispatchEvent(event('keydown', { key: 'Escape' }));
      if (dismiss === 'backdrop') modal.dispatchEvent(event('click'));
      await settle();
      assert.strictEqual(modal.style.display, 'none', dismiss);
      assert.strictEqual(toggle.checked, false, dismiss);
      assert.strictEqual(h.document.activeElement, toggle, dismiss);
      assert.strictEqual(puts().length, 0, dismiss);
    }

    browserToggle(h, true);
    await settle();
    h.document.getElementById('ownerVoiceConsentConfirm').dispatchEvent(event('click', { bubbles: true }));
    await settle();
    assert.strictEqual(puts().length, 1);
    assert.strictEqual(puts()[0].body.owner_voice_consent, true);
    assert.strictEqual(puts()[0].body.data.owner_voice_only, true);
    assert.strictEqual(toggle.checked, true);
    assert.strictEqual(h.document.getElementById('ownerVoiceStorageNote').style.display, '');

    // Turning off saves at once, with no dialog and no consent field.
    browserToggle(h, false);
    await settle();
    assert.strictEqual(modal.style.display, 'none');
    assert.strictEqual(puts().length, 2);
    assert.strictEqual(puts()[1].body.owner_voice_consent, undefined);
    assert.strictEqual(toggle.checked, false);

    // And turning it on again asks again.
    browserToggle(h, true);
    await settle();
    assert.strictEqual(modal.style.display, 'block');
    assert.strictEqual(puts().length, 2);
  });

  await testCase('leave out other voices shows the stored state after a failed save', async () => {
    let stored = false;
    const { h, puts } = ownerVoiceHarness(async (call) => {
      if (call.method === 'PUT') {
        stored = call.body.data.owner_voice_only; // the write landed
        return response({ error: 'log failed' }, 500);
      }
      if (call.url.includes('api/config')) return response({ transcribe: { owner_voice_only: stored } });
      return response({});
    });
    await ownerVoiceReady(h, { known: true, stored: false, statusLoaded: true, statusFailed: false, available: true, today: { left_out_s: 0, recordings: 0 }, pending: 0 });
    browserToggle(h, true);
    await settle();
    h.document.getElementById('ownerVoiceConsentConfirm').dispatchEvent(event('click', { bubbles: true }));
    await settle();
    await settle();
    assert.strictEqual(puts().length, 1);
    assert.strictEqual(h.document.getElementById('ownerVoiceOnly').checked, true, 'stored on is shown on');
    assert.strictEqual(h.document.getElementById('ownerVoiceDescription').textContent.startsWith('keeps your words'), true);
  });

  await testCase('leave out other voices keeps the choice from before, and says so, when neither the save nor a read is answered', async () => {
    const { h, puts } = ownerVoiceHarness(async (call) => {
      if (call.method === 'PUT') return response({ error: 'failed' }, 500);
      return response({ error: 'unreadable' }, 500);
    });
    await ownerVoiceReady(h, { known: true, stored: false, statusLoaded: true, statusFailed: false, available: true, today: { left_out_s: 0, recordings: 0 }, pending: 0 });
    browserToggle(h, true);
    await settle();
    h.document.getElementById('ownerVoiceConsentConfirm').dispatchEvent(event('click', { bubbles: true }));
    await settle();
    await settle();
    const toggle = h.document.getElementById('ownerVoiceOnly');
    assert.strictEqual(toggle.disabled, false);
    assert.strictEqual(toggle.checked, false);
    assert.strictEqual(puts().length, 1);
    assert.ok(toggle.closest('.settings-field').textContent.includes(h.window.SolWrites.unsettledText('unconfirmed')));
  });

  await testCase('leave out other voices cannot turn on before its status answers or without a voice', async () => {
    const { h, puts } = ownerVoiceHarness(async () => response({}));
    for (const state of [
      { known: true, stored: false, statusLoaded: false, statusFailed: false, available: false },
      { known: true, stored: false, statusLoaded: true, statusFailed: true, available: false },
      { known: true, stored: false, statusLoaded: true, statusFailed: false, available: false },
    ]) {
      await ownerVoiceReady(h, state);
      const toggle = browserToggle(h, true);
      await settle();
      assert.strictEqual(toggle.checked, false);
      assert.notStrictEqual(h.document.getElementById('ownerVoiceConsentModal').style.display, 'block');
      assert.strictEqual(puts().length, 0);
    }
    assert.strictEqual(h.document.getElementById('ownerVoiceSetup').style.display, '');
    // On, with no usable voice: the held line shows and turning off still works.
    await ownerVoiceReady(h, { known: true, stored: true, statusLoaded: true, statusFailed: false, available: false, today: { left_out_s: 0, recordings: 0 }, pending: 2 });
    assert.strictEqual(h.document.getElementById('ownerVoiceHeld').style.display, '');
    assert.strictEqual(h.document.getElementById('ownerVoicePending').style.display, '');
    assert.strictEqual(h.document.getElementById('ownerVoiceOnly').disabled, false);
  });

  await testCase('AC8 storage retention UI error rollbacks toggle and status text', async () => {
    const h = createHarness();
    h.window.SettingsRender.buildStreamOverridesDrawerProps = () => null;
    h.context.fetch = async (url, opts = {}) => {
      const u = String(url);
      const m = String(opts.method || 'GET').toUpperCase();
      if (u.includes('api/storage/config')) {
        return response({
          retention: { raw_media: 'days', raw_media_days: 7, keep_empty_audio: false, per_stream: {}, journal_logs: {} },
          streams: [],
        });
      }
      if (u.includes('api/storage') && m === 'PUT') {
        return response({ error: 'failed to persist' }, 500);
      }
      if (u.includes('api/storage')) return response({ summary: {}, warnings: [] });
      return response({});
    };

    await run(h, 'loadStorage()');
    await run(h, 'setupStorageListeners()');
    const toggle = h.document.getElementById('emptyAudioKeep');
    assert.strictEqual(toggle.checked, false);

    toggle.dispatchEvent(event('change', { bubbles: true }));
    await new Promise(r => setTimeout(r, 0));
    assert.strictEqual(toggle.checked, false);
    assert.strictEqual(toggle.disabled, false, 'the choice the journal holds, free to change');
    assert.ok(h.document.getElementById('emptyAudioField').textContent.includes(h.window.SolWrites.unsettledText('unconfirmed')));
    assert.strictEqual(h.document.getElementById('retentionStatus').textContent, 'currently: list originals for removal after 7 days, and audio with no speech after processing.');
  });

  await testCase('AC8 storage retention UI resolved-but-unconfirmed response marks unknown', async () => {
    const h = createHarness();
    h.window.SettingsRender.buildStreamOverridesDrawerProps = () => null;
    h.context.fetch = async (url, opts = {}) => {
      const u = String(url);
      const m = String(opts.method || 'GET').toUpperCase();
      if (u.includes('api/storage/config')) {
        return response({
          retention: { raw_media: 'days', raw_media_days: 7, keep_empty_audio: false, per_stream: {}, journal_logs: {} },
          streams: [],
        });
      }
      if (u.includes('api/storage') && m === 'PUT') {
        return response({ success: true }); // missing retention.empty_audio
      }
      if (u.includes('api/storage')) return response({ summary: {}, warnings: [] });
      return response({});
    };

    await run(h, 'loadStorage()');
    await run(h, 'setupStorageListeners()');
    const toggle = h.document.getElementById('emptyAudioKeep');
    assert.strictEqual(toggle.checked, false);

    toggle.dispatchEvent(event('change', { bubbles: true }));
    await new Promise(r => setTimeout(r, 0));
    assert.strictEqual(toggle.checked, false);
    assert.strictEqual(toggle.disabled, true);
    assert.strictEqual(h.document.getElementById('emptyAudioStatus').textContent, "couldn't confirm which choice is saved. reload the page to check.");
    assert.strictEqual(h.document.getElementById('retentionStatus').textContent, 'currently: list originals for removal after 7 days, and audio with no speech after processing.');
  });

  await testCase('AC8 storage retention UI serialization guard prevents concurrent PUT and resets DOM', async () => {
    const h = createHarness();
    h.window.SettingsRender.buildStreamOverridesDrawerProps = () => null;
    let puts = 0;
    h.context.fetch = async (url, opts = {}) => {
      const u = String(url);
      const m = String(opts.method || 'GET').toUpperCase();
      if (u.includes('api/storage/config')) {
        return response({
          retention: { raw_media: 'days', raw_media_days: 7, keep_empty_audio: false, per_stream: {}, journal_logs: {} },
          streams: [],
        });
      }
      if (u.includes('api/storage') && m === 'PUT') {
        puts++;
        return new Promise(() => {});
      }
      return response({});
    };

    await run(h, 'loadStorage()');
    await run(h, 'setupStorageListeners()');
    const toggle = h.document.getElementById('emptyAudioKeep');
    assert.strictEqual(toggle.checked, false);

    toggle.dispatchEvent(event('change', { bubbles: true }));
    assert.strictEqual(puts, 1);
    assert.strictEqual(toggle.checked, false);
    // Busy while its save is out, never disabled, so it keeps focus.
    assert.strictEqual(toggle.getAttribute('aria-busy'), 'true');
    assert.strictEqual(toggle.disabled, false);

    toggle.dispatchEvent(event('change', { bubbles: true }));
    assert.strictEqual(puts, 1);
    assert.strictEqual(toggle.checked, false);
  });

  await testCase('AC8 deriveRetention status string combinations', async () => {
    const h = createHarness();
    assert.strictEqual(await run(h, 'deriveRetention("", false, false).statusText'), 'currently: keep everything except audio with no speech.');
    assert.strictEqual(await run(h, 'deriveRetention("", false, true).statusText'), 'currently: keep everything.');
    assert.strictEqual(await run(h, 'deriveRetention("1", false, false).statusText'), 'currently: list originals for removal after 1 day, and audio with no speech after processing.');
    assert.strictEqual(await run(h, 'deriveRetention("1", false, true).statusText'), 'currently: list originals for removal after 1 day, except audio with no speech.');
    assert.strictEqual(await run(h, 'deriveRetention("30", false, false).statusText'), 'currently: list originals for removal after 30 days, and audio with no speech after processing.');
    assert.strictEqual(await run(h, 'deriveRetention("30", false, true).statusText'), 'currently: list originals for removal after 30 days, except audio with no speech.');
    assert.strictEqual(await run(h, 'deriveRetention("", true, false).statusText'), 'currently: list originals for removal after processing.');
    assert.strictEqual(await run(h, 'deriveRetention("", true, true).statusText'), 'currently: list originals for removal after processing, except audio with no speech.');
  });

  await testCase('api.js harness self-test of 200 onSuccess and 500 envelope reject via saveControl', async () => {
    const h = createHarness();
    h.context.fetch = async (url, opts) => {
      const u = String(url);
      const m = opts && opts.method ? opts.method : 'GET';
      if (u.includes('save_success') && m === 'PUT') return response({ success: true, value: 'persisted' }, 200);
      if (u.includes('save_error') && m === 'PUT') return response({ error: 'failed to persist', reason_code: 'server_error' }, 500);
      return response({});
    };
    const el = h.document.getElementById('emptyAudioField');
    let successFired = false;
    let successData = null;
    const res = await run(h, `
      (async () => {
        let resultData = null;
        await window.saveControl({
          el: document.getElementById('emptyAudioField'),
          readValue: () => null,
          writeValue: () => {},
          fetchArgs: ['save_success', { method: 'PUT' }],
          onSuccess: (res) => { resultData = res; }
        });
        return resultData;
      })()
    `);
    assert.strictEqual(res.success, true);
    assert.strictEqual(res.value, 'persisted');

    let rejected = false;
    try {
      await run(h, `
        window.saveControl({
          el: document.getElementById('emptyAudioField'),
          readValue: () => null,
          writeValue: () => {},
          fetchArgs: ['save_error', { method: 'PUT' }]
        })
      `);
    } catch (err) {
      rejected = true;
      assert.strictEqual(err.status, 500);
      assert.strictEqual(err.serverMessage, 'failed to persist');
      assert.strictEqual(err.reasonCode, 'server_error');
    }
    assert.strictEqual(rejected, true, '500 error envelope must reject with ApiError through saveControl');
  });

  await testCase('storage summary renders 2-bucket vs 3-bucket missing link and 0-byte note cleanly', async () => {
    const h = createHarness();
    // 1. missing === 0, zero_byte === 0 -> 2-bucket summary, no link, hidden note
    h.window.apiJson = async () => ({
      summary: {
        raw_media_human: '6 GiB',
        derived_human: '12 MiB',
        total_segments: 18,
        segments_with_raw: 6,
        segments_purged: 12,
        segments_missing_unrecorded: 0,
        segments_damaged_zero_byte: 0,
      },
      warnings: [],
    });
    await run(h, 'measureStorage()');
    const detail = h.document.getElementById('storageSummaryDetail');
    const zeroNote = h.document.getElementById('storageSummaryZeroByteNote');
    assert.strictEqual(detail.querySelector('a'), null, 'no missing link when segments_missing_unrecorded is 0');
    assert.ok(detail.textContent.includes('6') && detail.textContent.includes('12'));
    assert.strictEqual(zeroNote.hidden, true);

    // 2. missing > 0 and zero_byte > 0 -> a line for each + quiet zero-byte note linking /app/health/#integrity
    h.window.apiJson = async () => ({
      summary: {
        raw_media_human: '6 GiB',
        derived_human: '12 MiB',
        total_segments: 23,
        segments_with_raw: 6,
        segments_purged: 12,
        segments_missing_unrecorded: 4,
        segments_damaged_zero_byte: 1,
      },
      warnings: [],
    });
    await run(h, 'measureStorage()');
    const missing = detail.querySelector('[data-role="storage-missing-note"]');
    assert.ok(missing && missing.textContent.includes('4'), 'says how many have no original and no record');
    assert.strictEqual(detail.querySelector('a'), null, 'status shows nothing about them, so nothing links there');
    assert.strictEqual(zeroNote.hidden, false);
    const zeroLink = zeroNote.querySelector('a[data-role="storage-zero-byte-link"]');
    assert.ok(zeroLink && zeroLink.getAttribute('href') === '/app/health/#integrity');

    // 3. measurement error clears both detail and zero-byte note
    h.window.apiJson = async () => { throw new Error('disk read failed'); };
    await run(h, 'measureStorage()');
    assert.strictEqual(detail.textContent, '');
    assert.strictEqual(zeroNote.hidden, true);
  });

  await testCase('facet clues sub-tab, clues workbench, ripple simulation, move and keep-out', async () => {
    const h = createHarness();
    const cluesPayload = {
      cap: 20,
      active_facet_count: 2,
      facets: [
        {
          name: 'work-life',
          title: 'Work Life',
          description: 'Engineering and team projects',
          color: '#3b82f6',
          emoji: '',
          icon: '',
          icon_svg: null,
          muted: false,
          attached_count: 2,
          has_principal: true,
          listed: [
            {
              entity_id: 'alice',
              name: 'Alice',
              entity_type: 'Person',
              notes: 5,
              latest_observed_at: 2000,
              total_notes: 7,
              other_facets: [{ facet: 'zeta-project', title: 'Zeta Project', notes: 2 }],
            },
          ],
          waiting: [],
          shared: [
            {
              entity_id: 'shared-tool',
              name: 'Shared Tool',
              entity_type: 'Tool',
              notes: 1,
              latest_observed_at: 1000,
              total_notes: 2,
              other_facets: [{ facet: 'zeta-project', title: 'Zeta Project', notes: 1 }],
              winner_facet: null,
              winner_title: null,
              winner_notes: null,
              winner_in_top_20: false,
            },
          ],
        },
        {
          name: 'zeta-project',
          title: 'Zeta Project',
          description: '',
          color: '#22c55e',
          emoji: '',
          icon: '',
          icon_svg: null,
          muted: false,
          attached_count: 2,
          has_principal: false,
          listed: [],
          waiting: [],
          shared: [
            {
              entity_id: 'alice',
              name: 'Alice',
              entity_type: 'Person',
              notes: 2,
              latest_observed_at: 2000,
              total_notes: 7,
              other_facets: [{ facet: 'work-life', title: 'Work Life', notes: 5 }],
              winner_facet: 'work-life',
              winner_title: 'Work Life',
              winner_notes: 5,
              winner_in_top_20: true,
            },
            {
              entity_id: 'shared-tool',
              name: 'Shared Tool',
              entity_type: 'Tool',
              notes: 1,
              latest_observed_at: 1000,
              total_notes: 2,
              other_facets: [{ facet: 'work-life', title: 'Work Life', notes: 1 }],
              winner_facet: null,
              winner_title: null,
              winner_notes: null,
              winner_in_top_20: false,
            },
          ],
        },
      ],
      muted_facets: [],
    };
    const origFetch = h.context.fetch;
    const writes = [];
    h.context.fetch = async (url, options = {}) => {
      const target = String(url);
      const method = String(options.method || 'GET').toUpperCase();
      if (method === 'GET' && target === '/app/settings/api/facets/clues') {
        return response(cluesPayload);
      }
      if (method === 'POST' && target === '/app/entities/api/move') {
        writes.push({ method, url: target, body: JSON.parse(options.body) });
        return response({ success: true, entity_id: 'alice', left_detached: true });
      }
      if (method === 'DELETE' && target.startsWith('/app/entities/api/work-life/entity/')) {
        writes.push({ method, url: target });
        return response({ success: true });
      }
      return origFetch(url, options);
    };

    // 1. Sub-tab appears on Settings > Facets with 2+ active facets and renders overview cards.
    await run(h, 'loadFacetsList()');
    assert.strictEqual(h.document.getElementById('facetsSubtabs').hidden, false);
    await click(h.document.getElementById('facetsSubtabClues'));
    assert.strictEqual(h.document.getElementById('facetsPanelClues').hidden, false);
    assert.strictEqual(h.document.querySelectorAll('#facetsPanelClues .clues-overview-card').length, 2);

    for (const listed of [4, 5, 20]) {
      await run(h, `renderFacetsCluesOverview({cap: 20, facets: [{
        name: 'work', listed: Array.from({length: ${listed}}, (_, i) => ({name: 'Name ' + i})),
        waiting: ${listed === 20 ? '[{}, {}]' : '[]'}, shared: [{}],
      }]})`);
      const panel = h.document.getElementById('facetsPanelClues');
      assert.strictEqual(panel.querySelectorAll('.clues-chip').length, 4);
      const more = panel.querySelector('.clues-preview-more');
      if (listed === 4) assert.ok(!more);
      else assert.strictEqual(more.textContent, h.window.JournalI18n.render(
        'journal.window.settings.clues.card.more', [['count', String(listed - 4)]]));
    }
    await run(h, 'renderFacetsCluesOverview(facetCluesRoster)');

    // 2. Ripple simulation predicts Alice entering Zeta Project when kept out of Work Life.
    const sim = await run(h, `simulateCluesRosterAction(facetCluesRoster, { kind: 'keep_out', fromFacet: 'work-life', items: [{ entity_id: 'alice', name: 'Alice', notes: 5 }] })`);
    assert.deepStrictEqual(Array.from(sim.leavesSourceTop20), ['Alice']);
    assert.strictEqual(sim.neighborChanges.length, 1);
    assert.strictEqual(sim.neighborChanges[0].facet, 'zeta-project');
    assert.strictEqual(sim.neighborChanges[0].enteredTop20[0].entity_id, 'alice');

    // 3. Facet detail #clues deep-link opens the clues tab and renders listed + shared rows.
    h.window.location.pathname = '/app/settings/facets/work-life';
    h.window.location.hash = '#clues';
    h.window.location.href = '/app/settings/facets/work-life#clues';
    await run(h, 'initSettingsWorkspace()');
    await settle();
    assert.strictEqual(h.document.getElementById('facetDetailTabClues').getAttribute('aria-selected'), 'true');
    assert.strictEqual(h.document.getElementById('facetDetailClues').hidden, false);
    assert.strictEqual(h.document.querySelectorAll('#facetCluesListed .clues-row').length, 1);
    assert.strictEqual(h.document.querySelectorAll('#facetCluesShared .clues-row').length, 1);
    assert.strictEqual(h.document.getElementById('facetCluesAddPanel').hidden, true, 'the add panel waits for its button');

    // The entities view's add link opens the panel, with its field ready to type in.
    h.window.location.search = '?add=name';
    await run(h, 'initSettingsWorkspace()');
    await settle();
    assert.strictEqual(h.document.getElementById('facetCluesAddPanel').hidden, false);
    assert.strictEqual(h.document.activeElement.id, 'facetCluesAddInput');
    h.window.location.search = '';

    // 4. Move modal submits leave_detached: true and merge: true via /app/entities/api/move.
    await run(h, `openFacetCluesMoveModal('work-life', [facetCluesRoster.facets[0].listed[0]], null)`);
    assert.strictEqual(h.document.getElementById('facetCluesMoveModal').style.display, 'block');
    await click(h.document.getElementById('facetCluesMoveConfirm'));
    await settle();
    assert.strictEqual(writes.length, 1);
    assert.strictEqual(writes[0].url, '/app/entities/api/move');
    assert.strictEqual(writes[0].body.entity_id, 'alice');
    assert.strictEqual(writes[0].body.from_facet, 'work-life');
    assert.strictEqual(writes[0].body.to_facet, 'zeta-project');
    assert.strictEqual(writes[0].body.leave_detached, true);
    assert.strictEqual(writes[0].body.merge, true);

    // 5. Keep-Out modal shows move-notes rescue when notes > 0 and submits DELETE on confirm.
    await run(h, `openFacetCluesKeepOutModal('work-life', [facetCluesRoster.facets[0].listed[0]], null)`);
    assert.strictEqual(h.document.getElementById('facetCluesKeepOutRescue').hidden, false);
    await click(h.document.getElementById('facetCluesKeepOutConfirm'));
    await settle();
    assert.strictEqual(writes.length, 2);
    assert.strictEqual(writes[1].method, 'DELETE');
    assert.strictEqual(writes[1].url, '/app/entities/api/work-life/entity/alice');
  });

  // Settings on the view contract, through the real contract, store and router.
  cases += await require('./settings_contract_dom.js')(crateDir);

  process.stdout.write('DOM CASES: ' + cases + ' passed\n', () => process.exit(0));
})().catch((error) => {
  console.error(error.stack || error);
  // What a failed case left running would keep the suite from ending.
  process.exit(1);
});
