// SPDX-License-Identifier: AGPL-3.0-only
// Copyright (c) 2026 sol pbc

const assert = require('assert');
const fs = require('fs');
const path = require('path');
const vm = require('vm');
const { firstReads } = require('../../solstone-core-convey-shell/tests/view_needs.js');
const { loadWindowCatalog } = require('../../solstone-core-convey-shell/tests/journal_catalog_dom.js');
const { runtime: viewRuntime } = require('./view_runtime');

const crateDir = process.argv[2] || path.resolve(__dirname, '..');
const weekJsPath = path.join(crateDir, 'assets/week.js');
const weekJsCode = fs.readFileSync(weekJsPath, 'utf8');

const conveyShellDir = path.resolve(crateDir, '../solstone-core-convey-shell');
const markedPath = path.join(conveyShellDir, 'assets/static/vendor/marked/marked.min.js');
const marked = require(markedPath);
const appJsPath = path.join(conveyShellDir, 'assets/static/app.js');
const appJsCode = fs.readFileSync(appJsPath, 'utf8');
const dateFormatCode = fs.readFileSync(path.join(conveyShellDir, 'assets/static/date_format.js'), 'utf8');
const continuityPath = path.join(conveyShellDir, 'assets/static/continuity.js');
const continuityCode = fs.readFileSync(continuityPath, 'utf8');
const sourceLinkBackPath = path.join(conveyShellDir, 'assets/static/source_link_back.js');
const sourceLinkBackCode = fs.readFileSync(sourceLinkBackPath, 'utf8');

const modelsPath = process.argv[3];
if (!modelsPath || !fs.existsSync(modelsPath)) {
  throw new Error('models.json path argument is required and must exist');
}
const realModels = JSON.parse(fs.readFileSync(modelsPath, 'utf8'));

if (!realModels.primary || !realModels.left_out || !realModels.all_states || !realModels.said) {
  throw new Error('models.json missing required models: primary, left_out, all_states, said');
}

const primaryModel = realModels.primary;
const leftOutModel = realModels.left_out;
const allStatesModel = realModels.all_states;
const saidModel = realModels.said;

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

function decodeHtmlEntities(str) {
  return String(str ?? '')
    .replace(/&#39;/g, "'")
    .replace(/&quot;/g, '"')
    .replace(/&lt;/g, '<')
    .replace(/&gt;/g, '>')
    .replace(/&amp;/g, '&');
}

function parseAttributes(source, element) {
  const attributePattern = /([^\s=]+)(?:\s*=\s*(?:"([^"]*)"|'([^']*)'|([^\s"'>]+)))?/g;
  let match;
  while ((match = attributePattern.exec(source))) {
    const name = match[1];
    const value = match[2] ?? match[3] ?? match[4] ?? '';
    element.setAttribute(name, decodeHtmlEntities(value));
  }
}

function parseHtml(html, root) {
  root.children.slice().forEach((child) => root.removeChild(child));
  const stack = [root];
  const tagPattern = /<\/?[^>]+>|[^<]+/g;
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
    if (token.startsWith('<')) {
      const selfClosing = token.endsWith('/>');
      const parts = /^<\s*([^\s/>]+)([\s\S]*?)\/?>$/.exec(token);
      if (!parts) continue;
      const child = root.ownerDocument.createElement(parts[1]);
      parseAttributes(parts[2], child);
      stack[stack.length - 1].appendChild(child);
      if (!selfClosing && !['BR', 'IMG', 'INPUT', 'META', 'LINK', 'HR'].includes(child.tagName)) {
        stack.push(child);
      }
    } else {
      const text = token;
      if (text) {
        const top = stack[stack.length - 1];
        top.appendChild(root.ownerDocument.createTextNode(decodeHtmlEntities(text)));
      }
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
  if (selector.includes(',')) {
    const parts = selector.split(',').map((part) => part.trim());
    return queryAll(root, '*').filter((el) => parts.some((part) => queryAll(root, part).includes(el)));
  }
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
    this.disabled = false;
    this.isContentEditable = false;
    this._textContent = '';
  }

  get id() {
    return this.getAttribute('id') || '';
  }

  set id(value) {
    this.setAttribute('id', value);
  }

  get hidden() {
    return this.hasAttribute('hidden');
  }

  set hidden(value) {
    if (value) this.setAttribute('hidden', '');
    else this.removeAttribute('hidden');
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
    this.setAttribute('href', value);
  }

  get type() {
    return this.getAttribute('type') || '';
  }

  set type(value) {
    this.setAttribute('type', value);
  }

  get src() {
    return this.getAttribute('src') || '';
  }

  set src(value) {
    this.setAttribute('src', value);
  }

  get open() {
    return this.hasAttribute('open');
  }

  set open(value) {
    if (value) this.setAttribute('open', '');
    else this.removeAttribute('open');
  }

  replaceChildren(...nodes) {
    this.children.slice().forEach((c) => this.removeChild(c));
    this.append(...nodes);
  }

  get childNodes() {
    return this.children;
  }

  get nodeName() {
    return this.tagName;
  }

  get nodeType() {
    return this.tagName === 'FRAGMENT' ? 11 : (this.tagName === '#TEXT' ? 3 : 1);
  }

  get isConnected() {
    let current = this;
    while (current.parentElement) current = current.parentElement;
    return current === this.ownerDocument.body || current === this.ownerDocument.documentElement;
  }

  get innerHTML() {
    return this.children
      .map((c) => {
        if (c.nodeType === 3) return c.textContent;
        if (c.nodeType === 1) {
          const tag = c.tagName.toLowerCase();
          const attrs = Object.entries(c.attributes)
            .map(([k, v]) => ` ${k}="${v}"`)
            .join('');
          if (['img', 'br', 'hr', 'input'].includes(tag)) {
            return `<${tag}${attrs}>`;
          }
          return `<${tag}${attrs}>${c.innerHTML}</${tag}>`;
        }
        return '';
      })
      .join('');
  }

  set innerHTML(value) {
    parseHtml(String(value), this);
  }

  get textContent() {
    if (this.tagName === '#TEXT') {
      return this._textContent || '';
    }
    return this.children.map((c) => c.textContent).join('');
  }

  set textContent(value) {
    this.children.slice().forEach((c) => this.removeChild(c));
    if (this.tagName === '#TEXT') {
      this._textContent = String(value);
    } else if (value !== '') {
      this.appendChild(this.ownerDocument.createTextNode(String(value)));
    }
  }

  setAttribute(name, value) {
    const lower = name.toLowerCase();
    this.attributes[lower] = String(value);
    if (lower === 'class') this.classList.setFromString(value);
    if (lower.startsWith('data-')) this.dataset[dataKey(lower)] = String(value);
  }

  getAttribute(name) {
    const lower = name.toLowerCase();
    return Object.prototype.hasOwnProperty.call(this.attributes, lower) ? this.attributes[lower] : null;
  }

  hasAttribute(name) {
    return Object.prototype.hasOwnProperty.call(this.attributes, name.toLowerCase());
  }

  removeAttribute(name) {
    const lower = name.toLowerCase();
    delete this.attributes[lower];
    if (lower === 'class') this.classList.setFromString('');
    if (lower.startsWith('data-')) delete this.dataset[dataKey(lower)];
  }

  appendChild(child) {
    if (child.nodeType === 11) {
      const grandChildren = child.children.slice();
      grandChildren.forEach((gc) => this.appendChild(gc));
      return child;
    }
    if (child.parentElement) child.parentElement.removeChild(child);
    child.parentElement = this;
    this.children.push(child);
    return child;
  }

  append(...children) {
    children.forEach((child) => {
      if (typeof child === 'string') {
        this.appendChild(this.ownerDocument.createTextNode(child));
      } else {
        this.appendChild(child);
      }
    });
  }

  prepend(child) {
    this.appendChild(child);
    this.children.unshift(this.children.pop());
  }

  removeChild(child) {
    this.children = this.children.filter((item) => item !== child);
    child.parentElement = null;
  }

  remove() {
    if (this.parentElement) {
      this.parentElement.removeChild(this);
    }
  }

  replaceWith(...nodes) {
    if (!this.parentElement) return;
    const parent = this.parentElement;
    const idx = parent.children.indexOf(this);
    if (idx === -1) return;
    const toInsert = [];
    nodes.forEach((n) => {
      if (typeof n === 'string') {
        n = this.ownerDocument.createTextNode(n);
      }
      if (n.nodeType === 11) {
        toInsert.push(...n.children);
        n.children.forEach((c) => {
          c.parentElement = parent;
        });
        n.children = [];
      } else {
        if (n.parentElement) n.parentElement.removeChild(n);
        n.parentElement = parent;
        toInsert.push(n);
      }
    });
    parent.children.splice(idx, 1, ...toInsert);
    this.parentElement = null;
  }

  contains(candidate) {
    if (candidate === this) return true;
    return this.children.some((child) => child.contains(candidate));
  }

  matches(selector) {
    return matchesSelector(this, selector);
  }

  // Only a page that is laid out has places (laidOut).
  getBoundingClientRect() {
    return this.ownerDocument.place?.(this) ?? { top: 0, bottom: 0 };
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

  dispatchEvent(event) {
    event.target ||= this;
    event.currentTarget = this;
    for (const listener of this.listeners[event.type] || []) listener.call(this, event);
    if (event.bubbles && !event.cancelBubble && this.parentElement) this.parentElement.dispatchEvent(event);
    else if (event.bubbles && !event.cancelBubble && this === this.ownerDocument.documentElement) {
      this.ownerDocument.dispatchEvent(event);
    }
    return !event.defaultPrevented;
  }

  click() {
    const event = {
      type: 'click',
      bubbles: true,
      cancelBubble: false,
      defaultPrevented: false,
      target: this,
      preventDefault() { this.defaultPrevented = true; },
      stopPropagation() { this.cancelBubble = true; }
    };
    this.dispatchEvent(event);
  }

  focus() {
    this.ownerDocument.activeElement = this;
  }
}

class Document {
  constructor() {
    this.documentElement = new Element('html', this);
    this.body = new Element('body', this);
    this.documentElement.appendChild(this.body);
    this.activeElement = null;
    this.listeners = {};
    this.readyState = 'complete';
  }

  createElement(tagName) {
    return new Element(tagName, this);
  }

  createDocumentFragment() {
    return new Element('fragment', this);
  }

  createTextNode(text) {
    const el = new Element('#text', this);
    el.textContent = text;
    return el;
  }

  getElementById(id) {
    return this.querySelector('#' + id);
  }

  querySelector(selector) {
    return queryAll(this.documentElement, selector)[0] || null;
  }

  querySelectorAll(selector) {
    return queryAll(this.documentElement, selector);
  }

  addEventListener(type, listener) {
    (this.listeners[type] ||= []).push(listener);
  }

  dispatchEvent(event) {
    event.target ||= this;
    event.currentTarget = this;
    for (const listener of this.listeners[event.type] || []) listener.call(this, event);
    return !event.defaultPrevented;
  }

  createTreeWalker(root, _whatToShow) {
    // Collected in a loop, not a closure, as `queryAll` walks.
    const textNodes = [];
    const pending = [root];
    while (pending.length) {
      const n = pending.pop();
      if (n.nodeType === 3) {
        textNodes.push(n);
      } else if (n.children) {
        for (let i = n.children.length - 1; i >= 0; i -= 1) pending.push(n.children[i]);
      }
    }
    let idx = -1;
    return {
      currentNode: null,
      nextNode() {
        idx++;
        if (idx < textNodes.length) {
          this.currentNode = textNodes[idx];
          return true;
        }
        this.currentNode = null;
        return false;
      }
    };
  }
}

function createDOMPurify() {
  return {
    hooks: {},
    addHook(name, fn) {
      this.hooks[name] = this.hooks[name] || [];
      this.hooks[name].push(fn);
    },
    sanitize(html, _options) {
      const doc = new Document();
      const frag = doc.createElement('div');
      frag.innerHTML = html;
      const uponSanitizeAttributeHooks = this.hooks['uponSanitizeAttribute'] || [];
      function checkNode(n) {
        if (n.nodeType === 1) {
          const attrNames = Object.keys(n.attributes);
          for (const attr of attrNames) {
            const data = { attrName: attr, attrValue: n.attributes[attr], keepAttr: true };
            uponSanitizeAttributeHooks.forEach((h) => h(n, data));
            if (!data.keepAttr) {
              n.removeAttribute(attr);
            } else {
              n.setAttribute(attr, data.attrValue);
            }
          }
        }
        if (n.children) {
          n.children.slice().forEach(checkNode);
        }
      }
      checkNode(frag);
      return frag.innerHTML;
    }
  };
}

class CustomEvent {
  constructor(type, eventInitDict = {}) {
    this.type = type;
    this.detail = eventInitDict.detail || null;
    this.bubbles = !!eventInitDict.bubbles;
    this.cancelable = !!eventInitDict.cancelable;
    this.defaultPrevented = false;
    this.cancelBubble = false;
    this.target = null;
  }
  preventDefault() { this.defaultPrevented = true; }
  stopPropagation() { this.cancelBubble = true; }
}

function createEnvironment(pathname = '/app/home/week/20260308', evalWeek = true) {
  const doc = new Document();
  const DOMPurify = createDOMPurify();
  const win = { createViewReady: () => () => {},
    document: doc,
    location: {
      pathname: pathname,
      href: 'http://localhost:8080' + pathname,
      origin: 'http://localhost:8080',
      protocol: 'http:',
      search: ''
    },
    DOMPurify: DOMPurify,
    marked: marked,
    ConveyIcons: {
      svg: (name) => `<svg data-icon="${name}"></svg>`
    },
    CONVEY_COPY: {
      RELOAD_HINT: 'reload to try again.'
    },
    solContinuity: { resting: () => false, onReturn: () => () => {} },
    addEventListener: (type, listener) => doc.addEventListener(type, listener),
    removeEventListener: () => {},
    // Home's mount sets its once-a-minute pulse read; nothing here runs it.
    setTimeout: setTimeout,
    clearTimeout: clearTimeout,
    setInterval: () => 0,
    clearInterval: () => {},
    // A link that stays up.
    appEvents: { linkLost: () => false, onLink: () => () => {}, verify: () => Promise.resolve(true) },
    CustomEvent: CustomEvent,
    Element: Element,
    HTMLElement: Element,
    Node: Element,
    Document: Document
  };
  const sandbox = {
    window: win,
    document: doc,
    location: win.location,
    DOMPurify: DOMPurify,
    marked: marked,
    URL: URL,
    NodeFilter: { SHOW_TEXT: 4 },
    localStorage: { getItem() { return null; }, setItem() {} },
    navigator: {},
    console: console,
    CustomEvent: CustomEvent,
    Event: CustomEvent,
    Element: Element,
    HTMLElement: Element,
    Node: Element,
    Document: Document,
    encodeURIComponent: encodeURIComponent,
    JSON: JSON,
    fetch: null,
    AbortController: AbortController,
    setTimeout: setTimeout,
    clearTimeout: clearTimeout,
    Promise: Promise
  };
  vm.createContext(sandbox);
  loadWindowCatalog(sandbox);
  vm.runInContext(dateFormatCode, sandbox, { filename: 'date_format.js' });
  vm.runInContext(continuityCode, sandbox, { filename: 'continuity.js' });
  vm.runInContext(appJsCode, sandbox, { filename: 'app.js' });
  vm.runInContext(sourceLinkBackCode, sandbox, { filename: 'source_link_back.js' });
  if (evalWeek) {
    vm.runInContext(weekJsCode, sandbox, { filename: 'week.js' });
  }
  return { doc, win, sandbox };
}

const writesJsCode = fs.readFileSync(path.join(conveyShellDir, 'assets/static/writes.js'), 'utf8');
const settleMicrotasks = () => new Promise((resolve) => setImmediate(resolve));

// A week open on the page. `journal` holds what is saved; `answer` may change
// what the page is told about a request, after the journal has acted on it.
// `embedded` is a week another surface has read and draws in its own page.
async function openWeek({ writes, route = 'week', saved = primaryModel, hidden = leftOutModel, embedded = false, answer = null, place = null } = {}) {
  const shown = saved === leftOutModel ? primaryModel : saved;
  const { doc, win, sandbox } = createEnvironment();
  let now = 0;
  // The helper's own clock is this page's.
  sandbox.Date = class extends Date { static now() { return 1_800_000_000_000 + now; } };
  win.appEvents = { linkLost: () => false, onLink: () => () => {} };
  win.solContinuity = { resting: () => false, onReturn: () => () => {} };
  win.SolStore = { createAbort: () => new AbortController() };
  win.writeOutcome = (error, { refused = [] } = {}) => (refused.includes(error.status) ? 'refused' : 'unknown');
  if (writes) win.SolWrites = writes;
  else vm.runInContext(writesJsCode, sandbox, { filename: 'writes.js' });
  win.readOutcome = (error) => error.outcome || 'failed';
  const surface = doc.createElement('div');
  surface.setAttribute('data-pulse-surface', '');
  doc.body.appendChild(surface);
  const page = { doc, win, surface, saved, answer, posts: [], reads: 0, states: [] };
  let nextId = 1;
  const timers = new Map();
  const returns = [];
  const disposers = [];
  const link = [];
  async function request(url, options = {}) {
    const post = options.method === 'POST';
    const act = () => {
      if (!post) return page.saved;
      page.saved = JSON.parse(options.body).undo ? shown : hidden;
      return page.saved;
    };
    if (post) page.posts.push(JSON.parse(options.body)); else page.reads += 1;
    return page.answer ? page.answer({ url, post, act, body: options.body && JSON.parse(options.body) }) : act();
  }
  const asFetch = (url, options) => request(url, options).then(
    (body) => ({ ok: true, status: 200, json: async () => body }),
    (error) => {
      if (!error.status) throw error;
      return { ok: false, status: error.status, json: async () => ({ error: error.serverMessage }) };
    }
  );
  sandbox.fetch = asFetch;
  const ctx = {
    view: 'home',
    disposed: false,
    place,
    keep(hooks) { page.kept = hooks; },
    on() {}, title() {},
    read: request, write: request, fetch: asFetch,
    ready: (state) => page.states.push(state),
    onDispose: (fn) => disposers.push(fn),
    onReturn: (fn) => returns.push(fn),
    onConnectionState(fn) { link.push(fn); fn({ connected: true, state: 'connected' }); },
    setTimeout(fn, ms) { const id = nextId++; timers.set(id, { fn, due: now + ms }); return id; },
    clearTimeout: (id) => timers.delete(id)
  };
  Object.assign(page, {
    async pass(ms) {
      const end = now + ms;
      for (;;) {
        const next = [...timers].filter(([, t]) => t.due <= end).sort((a, b) => a[1].due - b[1].due)[0];
        if (!next) break;
        timers.delete(next[0]);
        now = next[1].due;
        next[1].fn();
        await settleMicrotasks();
      }
      now = end;
    },
    async back() { returns.forEach((fn) => fn()); await settleMicrotasks(); },
    leave() { ctx.disposed = true; disposers.forEach((fn) => fn()); },
    async press(selector) { surface.querySelector(selector).focus(); surface.querySelector(selector).click(); await settleMicrotasks(); },
    row: () => surface.querySelector(`[data-memory-key="${KEY}"]`),
    isOut: () => page.row().classList.contains('week-row--left-out'),
    says: () => page.row().querySelector('.week-row-error')?.textContent || '',
    refusal: (id) => win.JournalI18n.render(id)
  });
  if (embedded) {
    win.HomeWeek.bindDocument(doc, ctx);
    win.renderWeekPage(surface, saved, { embedded: true });
  } else win.HomeWeek.mount(ctx, '20260308', route);
  await settleMicrotasks();
  return page;
}
const KEY = leftOutModel.rows.find((row) => row.left_out).key;
const LEAVE = `.week-leave-out-btn[data-key="${KEY}"]`;
const failed = (status, more) => Object.assign(new Error(`HTTP ${status}`), { status, outcome: 'failed' }, more);
const silent = () => Object.assign(new Error('no answer'), { outcome: 'transient' });
const NOTHING_CHANGED = 'journal.window.home.week.leave.out.apply.failed';

// A week long enough to scroll, on a page where a character is a pixel high and
// a menu lies over it. It opens on its third day, whose top is at the reading line.
const READ = '[data-week-day-entry="20260310"]';
async function laidOut() {
  const words = (name, times) => `${name} `.repeat(times);
  const saved = Object.assign(JSON.parse(JSON.stringify(primaryModel)), {
    rows: [0, 1, 2].map((n) => ({ key: `row-${n}`, day_label: `day ${n}`, text: words(`memory ${n}`, 30), menu_href: `/app/${n}`, left_out: false })),
    week_days: [0, 1, 2, 3].map((n) => ({
      day: String(20260308 + n), day_label: `day ${n}`, activities_href: `/app/activities/${n}`,
      experiences: [0, 1].map((k) => ({ href: `/app/experiences/${n}-${k}`, title: `experience ${n}-${k}`, summary: words(`about ${n}-${k}`, 25) })),
      activities: [0, 1].map((k) => ({ href: `/app/activities/${n}-${k}`, title: words(`activity ${n}-${k}`, 4) }))
    })),
    end_line: words('the end', 200)
  });
  const page = await openWeek({ saved });
  const { win, doc, surface } = page;
  const lay = (el) => {
    let y = 0;
    let box = { top: 0, bottom: 0 };
    const walk = (node, shut) => {
      const top = y;
      if (node.nodeType === 3) y += node.textContent.length;
      else if (!node.classList.contains('week-menu-dropdown') && !(shut && node.tagName !== 'SUMMARY')) node.children.forEach((child) => walk(child, node.tagName === 'DETAILS' && !node.open));
      if (node === el && y > top) box = { top: top - win.scrollY, bottom: y - win.scrollY };
    };
    walk(doc.body, false);
    return box;
  };
  Object.assign(win, { innerHeight: 800, scrollY: 0, scrollBy({ top }) { page.moves += 1; win.scrollY += top; } });
  let drawn = surface.children[0];
  let stood = null;
  doc.place = (el) => {
    if (page.holdsByItself && surface.children[0] !== drawn) {
      drawn = surface.children[0];
      win.scrollY += lay(surface.querySelector(READ)).top - stood;
    }
    const box = lay(el);
    if (el === surface.querySelector(`${READ} .week-day-head`)) stood = box.top;
    return box;
  };
  Object.assign(page, {
    moves: 0,
    top: (selector) => surface.querySelector(selector).getBoundingClientRect().top,
    changed(change) { const next = JSON.parse(JSON.stringify(page.saved)); change(next); return next; }
  });
  win.scrollY = page.top(READ) - 240;
  return page;
}

const weekCases = {
  async 'a line is left out, and brought back, and focus goes with it'() {
    const page = await openWeek();
    assert.strictEqual(page.states.join(), 'content');
    await page.press(LEAVE);
    assert.ok(page.isOut());
    assert.strictEqual(page.doc.activeElement, page.row().querySelector('.week-undo-btn'));
    await page.press('.week-undo-btn');
    assert.ok(!page.isOut());
    assert.strictEqual(page.doc.activeElement, page.row().querySelector('.week-menu-btn'));
  },
  async 'saved, then an error or no reply: the page shows it saved, and sends it once'() {
    for (const lost of [() => failed(500), silent, () => new SyntaxError('half a reply')]) {
      const page = await openWeek();
      page.answer = ({ post, act }) => { const body = act(); if (post) throw lost(); return body; };
      await page.press(LEAVE);
      assert.ok(page.isOut());
      assert.strictEqual(page.says(), '');
      assert.strictEqual(page.posts.length, 1);
    }
  },
  async 'an error, and a read that does not show it: the page says it cannot tell'() {
    const page = await openWeek();
    let late = null;
    page.answer = ({ post, act }) => { if (post) { late = act; throw failed(500); } return page.saved; };
    await page.press(LEAVE);
    assert.ok(!page.isOut());
    assert.strictEqual(page.says(), page.win.SolWrites.unsettledText('unconfirmed'));
    assert.notStrictEqual(page.says(), page.refusal(NOTHING_CHANGED));
    assert.ok(page.row().contains(page.doc.activeElement), 'focus stays on the line');
    // It lands late, and the next read on a return shows it.
    late();
    await page.back();
    assert.ok(page.isOut());
    assert.strictEqual(page.says(), '');
    assert.strictEqual(page.posts.length, 1);
  },
  async 'a refusal is the only thing that says nothing changed'() {
    const page = await openWeek();
    page.answer = ({ post }) => { if (post) throw failed(400); return page.saved; };
    await page.press(LEAVE);
    assert.strictEqual(page.says(), page.refusal(NOTHING_CHANGED));
    assert.strictEqual(page.reads, 1, 'and it needs no read to say so');
    // Trying again takes the old message away.
    page.answer = null;
    await page.press(LEAVE);
    assert.ok(page.isOut());
    assert.strictEqual(page.says(), '');
  },
  async 'a refused undo says so in its own words'() {
    const page = await openWeek({ saved: leftOutModel });
    page.answer = ({ post }) => { if (post) throw failed(400); return page.saved; };
    await page.press('.week-undo-btn');
    assert.ok(page.isOut());
    assert.strictEqual(page.says(), page.refusal('journal.window.home.week.leave.out.undo.failed'));
  },
  async 'a lock while a line is being left out leaves the line usable'() {
    const page = await openWeek();
    page.answer = ({ post }) => (post ? new Promise(() => {}) : page.saved);
    await page.press(LEAVE);
    page.win.SolWrites.lock();
    page.doc.dispatchEvent(new page.win.CustomEvent('sol-dashboard-unlocked'));
    await settleMicrotasks();
    assert.ok(!page.row().hasAttribute('aria-busy'));
    assert.strictEqual(page.says(), page.win.SolWrites.unsettledText('unconfirmed'));
  },
  async 'an answer that comes after the page said it cannot tell is drawn'() {
    const page = await openWeek();
    let reply;
    page.answer = ({ post, act }) => (post ? new Promise((resolve) => { reply = () => resolve(act()); }) : page.saved);
    await page.press(LEAVE);
    await page.pass(120000);
    assert.strictEqual(page.says(), page.win.SolWrites.unsettledText('unconfirmed'));
    reply();
    await settleMicrotasks();
    assert.ok(page.isOut());
    assert.strictEqual(page.says(), '');
    assert.strictEqual(page.posts.length, 1);
  },
  async 'a second press while the first is out sends nothing'() {
    const page = await openWeek();
    let reply;
    page.answer = ({ post, act }) => (post ? new Promise((resolve) => { reply = () => resolve(act()); }) : page.saved);
    await page.press(LEAVE);
    await page.press(LEAVE);
    assert.strictEqual(page.posts.length, 1);
    assert.strictEqual(page.row().getAttribute('aria-busy'), 'true');
    reply();
    await settleMicrotasks();
    assert.ok(page.isOut());
    assert.ok(!page.row().hasAttribute('aria-busy'));
  },
  async 'no answer to anything keeps the week on the page, and the wait ends'() {
    const page = await openWeek();
    page.answer = () => { throw silent(); };
    await page.press(LEAVE);
    assert.ok(page.surface.querySelector('.week-title'), 'the week stays');
    await page.pass(120000);
    assert.ok(page.surface.querySelector('.week-title'), 'and is still there');
    assert.strictEqual(page.says(), page.win.SolWrites.unsettledText('unconfirmed'));
    assert.strictEqual(page.posts.length, 1);
    const reads = page.reads;
    await page.pass(120000);
    assert.strictEqual(page.reads, reads, 'nothing goes on asking');
  },
  async 'an answer that comes after the owner has left draws nothing'() {
    const page = await openWeek();
    let reply;
    page.answer = ({ post, act }) => (post ? new Promise((resolve) => { reply = () => resolve(act()); }) : page.saved);
    await page.press(LEAVE);
    const before = page.surface.innerHTML;
    page.leave();
    reply();
    await settleMicrotasks();
    assert.strictEqual(page.surface.innerHTML, before);
  },
  async 'two lines at once: the older answer does not bring the other line back'() {
    const two = JSON.parse(JSON.stringify(primaryModel));
    const other = two.rows.find((row) => row.key && row.key !== KEY).key;
    const page = await openWeek({ saved: two });
    const held = [];
    page.answer = ({ post, body }) => {
      if (!post) return JSON.parse(JSON.stringify(page.saved));
      const row = page.saved.rows.find((one) => one.key === body.key);
      const before = JSON.parse(JSON.stringify(page.saved));
      row.left_out = true;
      before.rows.find((one) => one.key === body.key).left_out = true;
      return new Promise((resolve) => held.push(() => resolve(before)));
    };
    await page.press(LEAVE);
    await page.press(`.week-leave-out-btn[data-key="${other}"]`);
    held[1](); await settleMicrotasks();
    held[0](); await settleMicrotasks();
    for (const key of [KEY, other]) assert.ok(page.surface.querySelector(`[data-memory-key="${key}"]`).classList.contains('week-row--left-out'), key);
  },
  async 'two lines at once: a read from before the newer change does not undo it on the page'() {
    const two = JSON.parse(JSON.stringify(primaryModel));
    const other = two.rows.find((row) => row.key && row.key !== KEY).key;
    const page = await openWeek({ saved: two });
    const copy = () => JSON.parse(JSON.stringify(page.saved));
    const replies = [];
    let read = null;
    page.answer = ({ post, body }) => {
      if (!post) { const then = copy(); return new Promise((resolve) => { read = () => resolve(then); }); }
      return new Promise((resolve) => replies.push(() => {
        page.saved.rows.find((row) => row.key === body.key).left_out = true;
        resolve(copy());
      }));
    };
    await page.press(LEAVE);
    await page.press(`.week-leave-out-btn[data-key="${other}"]`);
    replies[0](); await settleMicrotasks();
    assert.ok(read, 'the week is read again for the first line');
    replies[1](); await settleMicrotasks();
    read(); await settleMicrotasks();
    for (const key of [KEY, other]) assert.ok(page.surface.querySelector(`[data-memory-key="${key}"]`).classList.contains('week-row--left-out'), key);
  },
  async 'a failure said over the week, and taken away again, does not move what is being read'() {
    const page = await laidOut();
    page.answer = () => { throw failed(500); };
    await page.back();
    assert.strictEqual(page.surface.querySelectorAll('.surface-state-refresh-error').length, 1, 'control: it is said');
    assert.deepStrictEqual([page.top(READ), page.moves], [240, 1]);
    page.answer = null;
    await page.back();
    assert.ok(!page.surface.querySelector('.surface-state-refresh-error'), 'control: and gone');
    assert.deepStrictEqual([page.top(READ), page.moves], [240, 2]);
  },
  async 'what is being read stays where it is when the week is drawn again on a return'() {
    const longer = (week) => { week.week_days[0].experiences[0].summary = 'more words above '.repeat(20); };
    const another = (week) => { week.week_days[0].experiences.unshift({ href: '/app/experiences/new', title: 'one more', summary: 'and what it was '.repeat(9) }); };
    const day = (week) => week.week_days[2];
    const changes = {
      'added above': [(week) => { longer(week); another(week); }],
      'removed above': [(week) => { week.rows[0].text = 'short'; week.rows.splice(1, 1); week.week_days[0].experiences.pop(); }],
      'the day itself changed': [(week) => { longer(week); day(week).experiences[0].summary = 'other words '.repeat(30); day(week).day_label = 'a day'; }],
      'the day itself gone': [(week) => { longer(week); week.week_days.splice(2, 1); }, '.week-day-exp[href="/app/experiences/1-1"]'],
      'only something below changed': [(week) => { week.week_days[3].experiences.pop(); }, READ, 0],
    };
    for (const [name, [change, held = READ, moves = 1]] of Object.entries(changes)) {
      const page = await laidOut();
      const top = page.top(held);
      const old = page.surface.querySelector(held);
      page.saved = page.changed(change);
      await page.back();
      assert.notStrictEqual(page.surface.querySelector(held), old, `control: ${name}, drawn again`);
      assert.deepStrictEqual([page.top(held), page.moves], [top, moves], name);
    }

    let page = await laidOut();
    page.win.scrollY = 0;
    page.saved = page.changed((week) => { week.prev_href = '/app/home/week/20260301'; week.prev_label = 'the week before '.repeat(9); });
    await page.back();
    assert.deepStrictEqual([page.win.scrollY, page.moves], [0, 0], 'nothing moves at the very top');

    // Scrolled while the week was being read again: where they are now counts.
    page = await laidOut();
    let reply;
    page.answer = () => new Promise((resolve) => { reply = () => resolve(page.saved); });
    page.saved = page.changed(longer);
    await page.back();
    page.win.scrollY += 700;
    const last = '[data-week-day-entry="20260311"]';
    const now = page.top(last);
    reply();
    await settleMicrotasks();
    assert.deepStrictEqual([page.top(last), page.moves], [now, 1], 'the reader scrolled meanwhile');

    page = await laidOut();
    page.holdsByItself = true;
    page.saved = page.changed(longer);
    await page.back();
    assert.deepStrictEqual([page.top(READ), page.moves], [240, 0], 'a browser that has put it back by itself');

    // Inside a day whose activities are open, with focus on one of them.
    page = await laidOut();
    page.surface.querySelectorAll('details').forEach((days) => days.setAttribute('open', ''));
    const link = '.week-day-activity-link[href="/app/activities/2-1"]';
    page.surface.querySelector(link).focus();
    page.win.scrollY += page.top(link) - 240;
    page.saved = page.changed((week) => {
      longer(week);
      day(week).activities.unshift({ href: '/app/activities/before', title: 'one more '.repeat(9) });
      day(week).activities.push({ href: '/app/activities/after', title: 'and another '.repeat(9) });
    });
    await page.back();
    assert.deepStrictEqual([page.top(link), page.moves], [240, 1], 'open activities');
    assert.strictEqual(page.surface.querySelectorAll('details[open]').length, 4, 'and they stay open');
    assert.strictEqual(page.doc.activeElement, page.surface.querySelector(link), 'and focus stays');
  },
  async 'a line left out, or brought back, stays where it was pressed, and an open menu stays open'() {
    const row = '[data-memory-key="row-1"]';
    const answering = (page) => {
      page.answer = ({ post, body }) => {
        if (post) page.saved = page.changed((week) => { week.rows[0].text += 'more words above '.repeat(5); week.rows[1].left_out = !body.undo; });
        return page.saved;
      };
    };
    let page = await laidOut();
    answering(page);
    page.win.scrollY += page.top(row) - 60;
    for (const [press, out] of [[`${row} .week-leave-out-btn`, true], [`${row} .week-undo-btn`, false]]) {
      await page.press(press);
      assert.strictEqual(page.surface.querySelector(row).classList.contains('week-row--left-out'), out, 'control: it is made');
      assert.strictEqual(page.top(row), 60);
      assert.ok(page.surface.querySelector(row).contains(page.doc.activeElement));
    }
    // Pressed, and scrolled away from before the answer.
    page = await laidOut();
    page.win.scrollY += page.top(row) - 60;
    let reply;
    page.answer = ({ post }) => {
      if (post) page.saved = page.changed((week) => { week.rows[1].left_out = true; });
      return post ? new Promise((resolve) => { reply = () => resolve(page.saved); }) : page.saved;
    };
    await page.press(`${row} .week-leave-out-btn`);
    page.win.scrollY += page.top(READ) - 240;
    await page.press('[data-memory-key="row-2"] .week-menu-btn');
    reply();
    await settleMicrotasks();
    assert.ok(page.surface.querySelector(row).classList.contains('week-row--left-out'), 'control: it is made');
    assert.strictEqual(page.top(READ), 240, 'what is being read by then');
    assert.strictEqual(page.surface.querySelector('[data-memory-key="row-2"] .week-menu-btn').getAttribute('aria-expanded'), 'true');
  },
  async 'a week that did not open can be tried again, by hand or on a return'() {
    for (const how of ['press', 'back']) {
      const page = await openWeek({ answer: () => { throw silent(); } });
      assert.strictEqual(page.states.join(), 'error');
      page.answer = null;
      if (how === 'press') await page.press('.surface-state-retry'); else await page.back();
      assert.ok(page.surface.querySelector('.week-title'), how);
      assert.strictEqual(page.states.join(), 'error,content', how);
    }
  },
  async 'a return draws only what changed, and a read that got no answer takes nothing away'() {
    const page = await openWeek();
    const title = page.surface.querySelector('.week-title');
    await page.back();
    assert.strictEqual(page.reads, 2);
    assert.strictEqual(page.surface.querySelector('.week-title'), title, 'the same answer');
    page.answer = () => { throw silent(); };
    await page.back();
    assert.strictEqual(page.surface.querySelector('.week-title'), title, 'no answer');
    assert.ok(!page.surface.querySelector('.surface-state--error'));
    page.answer = () => { throw failed(500); };
    await page.back(); await page.back();
    assert.strictEqual(page.surface.querySelectorAll('.surface-state--error').length, 1, 'a real failure is said, once');
    assert.strictEqual(page.surface.querySelector('.week-title'), title, 'over the week');
    page.answer = null;
    await page.press('.surface-state-retry');
    assert.ok(!page.surface.querySelector('.surface-state--error'));
    page.saved = leftOutModel;
    await page.back();
    assert.ok(page.isOut(), 'a change made elsewhere');
  },
  async 'coming back to a week finds the same days open'() {
    const page = await openWeek({ saved: realModels.factual });
    page.surface.querySelector('details').setAttribute('open', '');
    const place = JSON.parse(JSON.stringify(page.kept.save().state));
    const again = await openWeek({ saved: realModels.factual, place });
    assert.ok(again.surface.querySelector('details').hasAttribute('open'));
    assert.strictEqual(again.surface.querySelectorAll('details[open]').length, 1);
    // What is shut since stays shut when the week is read again.
    again.surface.querySelector('details').removeAttribute('open');
    again.saved = Object.assign({}, realModels.factual, { title: 'a title read again' });
    await again.back();
    assert.strictEqual(again.surface.querySelectorAll('details[open]').length, 0);
  },
  async 'a return waits for an open menu, and keeps open days and focus'() {
    const page = await openWeek({ saved: realModels.factual });
    const days = page.surface.querySelector('details');
    days.setAttribute('open', '');
    const link = page.surface.querySelector('.week-day-open');
    link.focus();
    page.saved = Object.assign({}, realModels.factual, { title: 'a title read again' });
    await page.back();
    assert.strictEqual(page.surface.querySelector('.week-title').textContent, 'a title read again');
    assert.ok(page.surface.querySelector('details').hasAttribute('open'));
    assert.notStrictEqual(page.doc.activeElement, link, 'control: it was drawn again');
    assert.strictEqual(page.doc.activeElement.getAttribute('href'), link.getAttribute('href'));

    const menus = await openWeek();
    await menus.press('.week-menu-btn');
    menus.saved = leftOutModel;
    await menus.back();
    assert.strictEqual(menus.surface.querySelector('.week-menu-btn').getAttribute('aria-expanded'), 'true');
    assert.ok(!menus.isOut());
  }
};

let caseCount = 0;

async function runTests() {
  {
    const page = await openWeek({ route: 'weeks', saved: { ...primaryModel, rows: [], left_out_notice: 'Hidden' } });
    assert.ok(!page.row());
    page.saved = primaryModel;
    await page.press('.week-left-out-notice button');
    assert.ok(page.row());
    assert.ok(!page.surface.querySelector('.week-left-out-notice'));
    assert.strictEqual(page.posts.length, 0);
  }
  {
    let finish;
    let leftOut = false;
    const saved = await openWeek({ answer: ({ post, act }) => post
      ? new Promise(resolve => { finish = () => { leftOut = true; resolve(act()); }; })
      : act() });
    await saved.press(LEAVE);
    saved.leave();
    const calendar = await openWeek({ route: 'weeks', writes: saved.win.SolWrites,
      answer: () => ({ ...(leftOut ? leftOutModel : primaryModel), title: 'Calendar dates' }) });
    await calendar.press(LEAVE);
    assert.strictEqual(calendar.posts.length, 0);
    finish();
    await settleMicrotasks();
    assert.ok(calendar.isOut());
    assert.strictEqual(calendar.surface.querySelector('.week-title').textContent, 'Calendar dates');
  }
  {
    const urls = [];
    let pending = true;
    const page = await openWeek({ route: 'weeks', answer: ({ url, post, act }) => {
      urls.push(url);
      return post ? { ...act(), search_queued: !pending } : act();
    } });
    await page.press(LEAVE);
    assert.ok(page.isOut());
    assert.ok(page.says());
    pending = false;
    await page.press('.week-row-error button');
    assert.ok(page.isOut());
    assert.strictEqual(page.says(), '');
    await page.back();
    assert.ok(page.posts.length === 2 && page.posts.every(body => !body.undo));
    assert.ok(urls.includes('/app/home/api/weeks/20260308/leave-out'));
    assert.ok(urls.every(url => url.startsWith('/app/home/api/weeks/20260308')));
  }

  // 1. Test real primary page model assertions & markdown rendering
  {
    caseCount++;
    const { doc, sandbox } = createEnvironment();
    const surface = doc.createElement('div');
    surface.setAttribute('data-pulse-surface', '');
    doc.body.appendChild(surface);

    sandbox.window.renderWeekPage(surface, primaryModel);

    // Exact titles, intros, from-lines
    const title = surface.querySelector('.week-title');
    assert.strictEqual(title.textContent, primaryModel.title, 'exact title');
    const intro = surface.querySelector('.week-intro');
    assert.strictEqual(intro.textContent, primaryModel.intro, 'exact intro');
    const missingLine = surface.querySelector('.week-missing-line');
    assert.strictEqual(missingLine.textContent, primaryModel.missing_line, 'exact missing_line');

    // 7 named cells: a button where the day has a block, an image where not
    const cells = surface.querySelectorAll('.week-cell');
    assert.strictEqual(cells.length, 7, '7 cells in grid');
    cells.forEach((cell, idx) => {
      if (cell.getAttribute('data-week-go')) assert.strictEqual(cell.tagName, 'BUTTON', `cell ${idx} goes to its day`);
      else assert.strictEqual(cell.getAttribute('role'), 'img', `cell ${idx} role="img"`);
      assert.strictEqual(cell.getAttribute('aria-label'), primaryModel.cells[idx].accessible_name, `cell ${idx} aria-label`);
    });

    // Menu button names and order
    const menuBtn = surface.querySelector('.week-menu-btn');
    assert.strictEqual(menuBtn.getAttribute('aria-label'), 'more for sun 8', 'menu btn aria-label');

    const menuDropdown = surface.querySelector('.week-menu-dropdown');
    assert.strictEqual(menuDropdown.children.length, 2, '2 menu items in dropdown');
    // First item: leave out button
    assert.strictEqual(menuDropdown.children[0].tagName, 'BUTTON');
    assert.strictEqual(menuDropdown.children[0].getAttribute('data-action'), 'leave-out');
    // Second item: this isn't right link
    assert.strictEqual(menuDropdown.children[1].tagName, 'A');
    assert.strictEqual(menuDropdown.children[1].getAttribute('href'), primaryModel.rows[0].menu_href);

    // Single provenance anchor
    const peekAnchor = surface.querySelector('.week-row-peek a');
    assert.ok(peekAnchor, 'peek anchor exists');
    assert.strictEqual(peekAnchor.getAttribute('href'), primaryModel.rows[0].peek_href);

    // Nav positioning: week-nav has both prev and next, is above week-header
    assert.ok(primaryModel.prev_href, 'primary model has prev_href');
    assert.ok(primaryModel.next_href, 'primary model has next_href');
    const dashChildren = surface.querySelector('.week-dashboard').children;
    const navIdx = dashChildren.findIndex((c) => c.classList.contains('week-nav'));
    const headerIdx = dashChildren.findIndex((c) => c.classList.contains('week-header'));
    assert.ok(navIdx !== -1 && headerIdx !== -1 && navIdx < headerIdx, 'nav precedes header');

    // Trailing prev link: week-prev-repeat is below week-end-line and contains no next_href
    const endLineIdx = dashChildren.findIndex((c) => c.classList.contains('week-end-line'));
    const prevRepeatIdx = dashChildren.findIndex((c) => c.classList.contains('week-prev-repeat'));
    assert.ok(endLineIdx !== -1 && prevRepeatIdx !== -1 && endLineIdx < prevRepeatIdx, 'prev-repeat follows end-line');
    const repeatAnchors = surface.querySelectorAll('.week-prev-repeat a');
    assert.strictEqual(repeatAnchors.length, 1);
    assert.strictEqual(repeatAnchors[0].getAttribute('href'), primaryModel.prev_href);

    // Markdown rendered memory text: any sol:// links rendered as anchor text moment, newsletter, or source (not raw sol://)
    const rowTexts = surface.querySelectorAll('.week-row-text');
    rowTexts.forEach((rt) => {
      const anchors = rt.querySelectorAll('a');
      anchors.forEach((a) => {
        const text = a.textContent.trim();
        assert.ok(
          !text.startsWith('sol://') &&
            (text.startsWith('moment') ||
              text.startsWith('newsletter') ||
              text.startsWith('source') ||
              !a.getAttribute('href')?.startsWith('/source?ref=')),
          `anchor text is classified label: ${text}`
        );
      });
    });
  }

  // 2. Test left-out row rendering and undo button
  {
    caseCount++;
    const { doc, sandbox } = createEnvironment();
    const surface = doc.createElement('div');
    surface.setAttribute('data-pulse-surface', '');
    doc.body.appendChild(surface);

    sandbox.window.renderWeekPage(surface, leftOutModel);
    const leftOutRow = surface.querySelector('.week-row--left-out');
    assert.ok(leftOutRow, 'left out row rendered');
    const undoBtn = leftOutRow.querySelector('.week-undo-btn');
    assert.ok(undoBtn, 'undo btn exists');
    assert.strictEqual(undoBtn.getAttribute('data-action'), 'undo');
    assert.strictEqual(undoBtn.getAttribute('data-key'), 'b359922341f75193');
  }

  // 3. Test all states model grid cells
  {
    caseCount++;
    const { doc, sandbox } = createEnvironment();
    const surface = doc.createElement('div');
    surface.setAttribute('data-pulse-surface', '');
    doc.body.appendChild(surface);

    sandbox.window.renderWeekPage(surface, allStatesModel);
    const cells = surface.querySelectorAll('.week-cell');
    assert.strictEqual(cells.length, 7, '7 cells in all_states model');
    cells.forEach((cell, idx) => {
      if (cell.getAttribute('data-week-go')) assert.strictEqual(cell.tagName, 'BUTTON', `cell ${idx} goes to its day`);
      else assert.strictEqual(cell.getAttribute('role'), 'img', `cell ${idx} role="img"`);
      assert.strictEqual(cell.getAttribute('aria-label'), allStatesModel.cells[idx].accessible_name, `cell ${idx} aria-label`);
    });
  }

  // 4. Changes and reads, on a mounted week whose journal this file answers for.
  for (const [name, run] of Object.entries(weekCases)) {
    caseCount++;
    try {
      await run();
    } catch (error) {
      error.message = `${name}: ${error.message}`;
      throw error;
    }
  }

  // 6. Test search hit rendering with week_url
  {
    caseCount++;
    const searchHtmlPath = path.resolve(crateDir, '../solstone-core-records-web/assets/search.html');
    if (!fs.existsSync(searchHtmlPath)) {
      throw new Error('search.html not found');
    }
    const searchHtml = fs.readFileSync(searchHtmlPath, 'utf8');
    const searchDoc = new Document();
    searchDoc.body.innerHTML = searchHtml;

    const scriptMatch = searchHtml.match(/<script>([\s\S]*?)<\/script>/i);
    assert.ok(scriptMatch, 'inline script tag in search.html');
    let searchScript = scriptMatch[1];
    searchScript = searchScript.replace(
      'function renderHit(hit,dayHref){',
      'window.renderHit = renderHit; function renderHit(hit,dayHref){'
    );

    class DOMParser {
      parseFromString(html, _mime) {
        const d = new Document();
        d.body.innerHTML = html;
        return d;
      }
    }

    // Search's script only registers on the view contract; this case calls
    // its renderHit directly.
    const searchWin = {
      SolViews: { register() {} },
      addEventListener() {},
      document: searchDoc,
      location: { search: '' },
      URLSearchParams: URLSearchParams,
      DOMParser: DOMParser,
      JournalFormat: {
        time: () => '12:00',
        stream: (s) => s || '',
        day: (d) => d
      },
      apiJson: () => Promise.resolve({})
    };
    const searchSandbox = {
      window: searchWin,
      document: searchDoc,
      location: searchWin.location,
      URLSearchParams: URLSearchParams,
      DOMParser: DOMParser,
      console: console
    };
    vm.createContext(searchSandbox);
    loadWindowCatalog(searchSandbox);
    vm.runInContext(searchScript, searchSandbox);

    if (typeof searchWin.renderHit !== 'function') {
      throw new Error('renderHit is not a function in search.html');
    }

    const hit = {
      week_url: '/app/home/week/20260809',
      path: 'reflections/weekly/20260809.md',
      text: 'Weekly reflection text'
    };
    const renderedCard = searchWin.renderHit(hit, null);
    const searchLink = renderedCard.querySelector('.search-link');
    assert.ok(searchLink, 'search-link anchor exists');
    assert.strictEqual(searchLink.textContent, 'open that week →');
    assert.strictEqual(searchLink.getAttribute('href'), '/app/home/week/20260809');
  }

  // 8. Test runMountRaceTest: home.js, week.js, removals.js workspace:mounted behavior
  {
    // 8a: Mount on /app/home/week/20260308
    caseCount++;
    const { doc, win, sandbox } = createEnvironment('/app/home/week/20260308', false);
    doc.readyState = 'complete';

    const homeRoot = doc.createElement('div');
    homeRoot.setAttribute('data-home-root', '');
    const pulseSurface = doc.createElement('div');
    pulseSurface.setAttribute('data-pulse-surface', '');
    homeRoot.appendChild(pulseSurface);
    doc.body.appendChild(homeRoot);

    const apiCalls = [];
    let weekFetchCount = 0;
    win.apiJson = (url) => {
      if (url === '/app/home/api/week/20260308') {
        weekFetchCount++;
        return Promise.resolve(primaryModel);
      }
      apiCalls.push(url);
      return Promise.resolve({});
    };


    const homeJsPath = path.join(crateDir, 'assets/home.js');
    const homeJsCode = fs.readFileSync(homeJsPath, 'utf8');
    const removalsJsPath = path.join(crateDir, 'assets/removals.js');
    const removalsJsCode = fs.readFileSync(removalsJsPath, 'utf8');

    // 1. home.js
    vm.runInContext(viewRuntime, sandbox, { filename: 'view-runtime.js' });
    const { register } = win.SolViews;
    let needs = null;
    win.SolViews.register = (name, view) => { needs = view.needs; register(name, view); };
    vm.runInContext(homeJsCode, sandbox, { filename: 'home.js' });
    // 2. week.js
    vm.runInContext(weekJsCode, sandbox, { filename: 'week.js' });
    // 3. removals.js
    vm.runInContext(removalsJsCode, sandbox, { filename: 'removals.js' });

    // 4. workspace:mounted
    vm.runInContext("window.SolViews.mount('home');", sandbox);

    await new Promise((r) => setTimeout(r, 10));

    assert.strictEqual(weekFetchCount, 1, 'GET /app/home/api/week/20260308 called exactly 1 time');
    assert.deepStrictEqual(await firstReads(needs, '/app/home/week/20260308'), ['/app/home/api/week/20260308'], 'and the week page needs just that');
    assert.strictEqual(apiCalls.filter((u) => u.includes('pulse')).length, 0, 'pulse API not called on week page');
    assert.strictEqual(apiCalls.filter((u) => u.includes('removals')).length, 0, 'removals API not called on week page');
    assert.strictEqual(doc.querySelector('[data-removals-card]'), null, 'no removals card mounted on week page');
    const title = doc.querySelector('.week-title');
    assert.ok(title, 'week view rendered');
    assert.strictEqual(title.textContent, primaryModel.title);

    const calendar = primaryModel.links[0].href;
    assert.ok(doc.querySelectorAll('.week-nav a').some(a => a.getAttribute('href') === calendar));
    const calendarApi = calendar.replace('/app/home/', '/app/home/api/');
    assert.deepStrictEqual(await firstReads(needs, calendar), [calendarApi]);
    const cold = createEnvironment(calendar, false);
    const root = cold.doc.createElement('div');
    root.setAttribute('data-home-root', '');
    const surface = cold.doc.createElement('div');
    surface.setAttribute('data-pulse-surface', '');
    root.appendChild(surface);
    cold.doc.body.appendChild(root);
    const reads = [];
    cold.win.apiJson = async url => { reads.push(url); return primaryModel; };
    vm.runInContext(viewRuntime, cold.sandbox);
    vm.runInContext(homeJsCode, cold.sandbox);
    vm.runInContext(weekJsCode, cold.sandbox);
    vm.runInContext("window.SolViews.mount('home');", cold.sandbox);
    await settleMicrotasks();
    assert.deepStrictEqual(reads, [calendarApi]);
    assert.ok(surface.querySelector('.week-title'));

    // 8b: Twin test on /app/home/
    caseCount++;
    const envHome = createEnvironment('/app/home/', false);
    envHome.doc.readyState = 'complete';
    const homeRoot2 = envHome.doc.createElement('div');
    homeRoot2.setAttribute('data-home-root', '');
    const pulseSurface2 = envHome.doc.createElement('div');
    pulseSurface2.setAttribute('data-pulse-surface', '');
    homeRoot2.appendChild(pulseSurface2);
    envHome.doc.body.appendChild(homeRoot2);

    const apiCalls2 = [];
    envHome.win.apiJson = (url) => {
      apiCalls2.push(url);
      if (url.includes('pulse')) {
        return Promise.resolve({ vitals: {} });
      }
      if (url.includes('removals')) {
        return Promise.resolve({ items: [] });
      }
      return Promise.resolve({});
    };

    // 1. home.js
    vm.runInContext(viewRuntime, envHome.sandbox, { filename: 'view-runtime.js' });
    vm.runInContext(homeJsCode, envHome.sandbox, { filename: 'home.js' });
    // 2. week.js
    vm.runInContext(weekJsCode, envHome.sandbox, { filename: 'week.js' });
    // 3. removals.js
    vm.runInContext(removalsJsCode, envHome.sandbox, { filename: 'removals.js' });

    // 4. workspace:mounted
    vm.runInContext("window.SolViews.mount('home');", envHome.sandbox);

    await new Promise((r) => setTimeout(r, 10));

    const [pulse, ...rest] = await firstReads(needs, '/app/home/');
    assert.deepStrictEqual(rest, []);
    assert.ok(apiCalls2.includes(pulse), 'pulse requested on /app/home');
    assert.deepStrictEqual(await firstReads(needs, '/app/home/#today=2026-03-09T10:00'), [pulse + '?today=2026-03-09T10:00']);
    // The first page's waiting row takes the originals total from pulse; the
    // list itself lives on its own page and isn't read here.
    assert.ok(!apiCalls2.some((u) => u.includes('/app/home/api/removals')), 'no originals list read on /app/home');
    assert.strictEqual(envHome.doc.querySelector('[data-removals-card]'), null, 'no originals card on /app/home');

    // 8c: the originals page mounts the list and reads nothing else home reads.
    caseCount++;
    const envOriginals = createEnvironment('/app/home/originals/', false);
    envOriginals.doc.readyState = 'complete';
    const originalsRoot = envOriginals.doc.createElement('div');
    originalsRoot.setAttribute('data-home-root', '');
    const originalsSurface = envOriginals.doc.createElement('div');
    originalsSurface.setAttribute('data-pulse-surface', '');
    originalsRoot.appendChild(originalsSurface);
    envOriginals.doc.body.appendChild(originalsRoot);
    const apiCalls3 = [];
    envOriginals.win.apiJson = (url) => {
      apiCalls3.push(url);
      return Promise.resolve({ items: [] });
    };
    vm.runInContext(viewRuntime, envOriginals.sandbox, { filename: 'view-runtime.js' });
    vm.runInContext(homeJsCode, envOriginals.sandbox, { filename: 'home.js' });
    vm.runInContext(weekJsCode, envOriginals.sandbox, { filename: 'week.js' });
    vm.runInContext(removalsJsCode, envOriginals.sandbox, { filename: 'removals.js' });
    vm.runInContext("window.SolViews.mount('home');", envOriginals.sandbox);
    envOriginals.doc.dispatchEvent(new CustomEvent('visibilitychange', {}));
    await new Promise((r) => setTimeout(r, 10));
    assert.ok(envOriginals.doc.querySelector('[data-removals-card]'), 'originals card mounted on its page');
    const [list, ...others] = await firstReads(needs, '/app/home/originals/', { answer: () => ({ offset: 0 }) });
    assert.deepStrictEqual(others, []);
    assert.ok(apiCalls3.includes(list), list);
    // The journal says it can't read the list with a 200.
    await assert.rejects(firstReads(needs, '/app/home/originals/'));
    for (const other of ['/app/home/api/pulse', '/app/home/api/briefing', '/app/home/api/first-minutes', '/app/agents/api/state']) {
      assert.strictEqual(apiCalls3.filter((u) => u.includes(other)).length, 0, other + ' not read on the originals page');
    }
  }

  function render(model) {
    const { doc, sandbox } = createEnvironment();
    const surface = doc.createElement('div');
    surface.setAttribute('data-pulse-surface', '');
    doc.body.appendChild(surface);
    sandbox.window.renderWeekPage(surface, model);
    return { doc, sandbox, surface };
  }

  function quoteTwin(intro) {
    const markup = '<b>x</b> [y](z)';
    return {
      day: '20260308',
      title: 'week of march 8',
      intro: intro,
      cells: [],
      missing_line: null,
      rows: [{
        key: 'mem',
        text: markup,
        day_label: 'sun 8',
        source_href: '/source?ref=mem',
        peek_href: '/source?ref=mem',
        peek_label: 'open it',
        peek_caption: 'from the morning',
        menu_href: '/source?ref=mem',
        left_out: false
      }],
      said: {
        heading: 'heading',
        leave_out_hint: 'hint',
        days: [{
          day_label: 'mon 9',
          rows: [{
            key: 'quote-key',
            quote: markup,
            href: '/source?ref=quote',
            link_label: 'open the quote',
            left_out: false
          }]
        }]
      },
      end_line: "that's the week."
    };
  }

  // Said section from a real page model sits after memory rows and before the end line.
  {
    caseCount++;
    const { surface } = render(saidModel);
    const dash = surface.querySelector('.week-dashboard').children;
    const rowsIdx = dash.findIndex((child) => child.classList.contains('week-rows'));
    const saidIdx = dash.findIndex((child) => child.classList.contains('week-said'));
    const endIdx = dash.findIndex((child) => child.classList.contains('week-end-line'));
    assert.ok(rowsIdx !== -1 && saidIdx !== -1 && endIdx !== -1 && rowsIdx < saidIdx && saidIdx < endIdx);
    // This memory's link opens its day's briefing: the words don't repeat the
    // day the card shows, and the link's own name says it.
    const briefing = surface.querySelector('.week-row-peek a');
    assert.strictEqual(briefing.textContent, saidModel.rows[0].peek_label);
    assert.ok(saidModel.rows[0].peek_name.includes(saidModel.rows[0].day_label));
    assert.strictEqual(briefing.getAttribute('aria-label'), saidModel.rows[0].peek_name);
    const heading = surface.querySelector('.week-said-heading');
    assert.strictEqual(heading.tagName, 'H2');
    assert.strictEqual(heading.textContent, saidModel.said.heading);
    const shown = surface.querySelector('[data-memory-key="said-mon"]');
    const quote = shown.querySelector('.week-said-quote');
    assert.strictEqual(quote.querySelector('a'), null);
    assert.strictEqual(quote.querySelector('b'), null);
    assert.ok(quote.textContent.includes(saidModel.said.days[0].rows[0].quote));
    const link = shown.querySelector('.week-said-link');
    assert.strictEqual(link.getAttribute('href'), saidModel.said.days[0].rows[0].href);
    assert.strictEqual(link.textContent, saidModel.said.days[0].rows[0].link_label);
    assert.strictEqual(quote.querySelector('.week-said-link'), null);
    const menu = shown.querySelector('.week-menu-btn');
    assert.strictEqual(menu.getAttribute('aria-label'), 'more for ' + saidModel.said.days[0].day_label);
    const hint = shown.querySelector('.week-leave-out-btn .week-menu-hint');
    assert.strictEqual(hint.textContent, saidModel.said.leave_out_hint);
    const hidden = surface.querySelector('[data-memory-key="said-tue"]');
    assert.ok(hidden.classList.contains('week-row--left-out'));
    assert.ok(hidden.querySelector('[data-action="undo"]'));
  }

  // No said section when the model has none, and one intro when intro is a string.
  {
    caseCount++;
    const { surface } = render(primaryModel);
    assert.strictEqual(surface.querySelector('.week-said'), null);
    assert.strictEqual(surface.querySelector('.week-said-unreadable'), null);
    assert.strictEqual(surface.querySelectorAll('.week-intro').length, 1);
  }

  // Quote text stays literal. The same text in a memory row is markdown. Null intro emits no paragraph.
  {
    caseCount++;
    const markup = '<b>x</b> [y](z)';
    const { surface } = render(quoteTwin(null));
    assert.strictEqual(surface.querySelectorAll('.week-intro').length, 0);
    const quote = surface.querySelector('.week-said-quote');
    assert.strictEqual(quote.querySelector('a'), null);
    assert.strictEqual(quote.querySelector('b'), null);
    assert.ok(quote.textContent.includes(markup));
    assert.ok(quote.children.every((child) => child.nodeType === 3));
    const memory = surface.querySelector('.week-row-text');
    assert.ok(memory.querySelector('a'), 'memory row renders the link');
    const { surface: withIntro } = render(quoteTwin('intro line'));
    assert.strictEqual(withIntro.querySelectorAll('.week-intro').length, 1);
  }

  // A memory citing an activity: "this isn't right" opens that activity's
  // corrections, while the provenance link still opens where it came from.
  {
    caseCount++;
    const model = quoteTwin(null);
    model.rows[0].menu_href = '/app/activities/20260309?facet=work&correct=1#work/act1';
    const { surface } = render(model);
    const items = surface.querySelector('.week-row .week-menu-dropdown').children;
    assert.strictEqual(items[1].getAttribute('href'), model.rows[0].menu_href);
    const peek = surface.querySelector('.week-row-peek a');
    assert.strictEqual(peek.getAttribute('href'), model.rows[0].peek_href);
    assert.ok(peek.textContent.includes(model.rows[0].peek_caption), 'a caption that is there is shown');
    assert.strictEqual(peek.getAttribute('aria-label'), null, 'and names the link by itself');
  }

  // A quote row is left out and brought back the same way a memory row is, on
  // the week's own page and in one that another surface draws.
  for (const embedded of [false, true]) {
    caseCount++;
    const hidden = JSON.parse(JSON.stringify(saidModel));
    hidden.said.days[0].rows[0] = { left_out: true, key: 'said-mon' };
    const page = await openWeek({ saved: saidModel, hidden, embedded });
    const quote = (control) => page.surface.querySelector(`[data-memory-key="said-mon"] ${control}`);
    const title = page.surface.querySelector('.week-title').tagName;
    assert.strictEqual(title, embedded ? 'H2' : 'H1');
    await page.press('[data-memory-key="said-mon"] .week-leave-out-btn');
    assert.ok(quote('.week-undo-btn'));
    assert.ok(page.doc.activeElement === quote('.week-undo-btn'));
    assert.strictEqual(page.surface.querySelector('.week-title').tagName, title);
    await page.press('[data-memory-key="said-mon"] .week-undo-btn');
    assert.ok(quote('.week-menu-btn'));
    assert.ok(page.doc.activeElement === quote('.week-menu-btn'));
    assert.deepStrictEqual(page.posts, [{ key: 'said-mon', undo: false }, { key: 'said-mon', undo: true }]);
  }

  // A quote whose change is saved but answered with nothing shows as left out;
  // one that is refused says so on its row, and focus stays on it.
  {
    caseCount++;
    const shown = quoteTwin('kept');
    const hidden = quoteTwin('kept');
    hidden.said.days[0].rows[0] = { left_out: true, key: 'quote-key' };
    const leave = '[data-memory-key="quote-key"] .week-leave-out-btn';
    const lost = await openWeek({ saved: shown, hidden, embedded: true });
    lost.answer = ({ post, act }) => { const body = act(); if (post) throw silent(); return body; };
    await lost.press(leave);
    const undo = lost.surface.querySelector('[data-action="undo"][data-key="quote-key"]');
    assert.ok(undo);
    assert.ok(lost.doc.activeElement === undo);
    assert.strictEqual(lost.posts.length, 1);

    const refused = await openWeek({ saved: shown, hidden, embedded: true });
    refused.answer = ({ post, act }) => { if (post) throw failed(400); return act(); };
    await refused.press(leave);
    const row = refused.surface.querySelector('[data-memory-key="quote-key"]');
    assert.strictEqual(row.querySelector('.week-row-error').textContent, refused.refusal(NOTHING_CHANGED));
    assert.ok(row.contains(refused.doc.activeElement));
  }

  // Factual fallback week (no weekly reflection JSON) renders activity rows cleanly without empty day grid or leave-out buttons.
  if (realModels.factual) {
    caseCount++;
    const { surface } = render(realModels.factual);
    assert.strictEqual(surface.querySelector('.week-grid'), null);
    assert.strictEqual(surface.querySelector('.week-leave-out-btn'), null);
    const rows = surface.querySelectorAll('.week-row');
    assert.strictEqual(rows.length, 1);
    assert.ok(surface.innerHTML.includes('Reviewed bridge drawings'));
  }

  // Chronological week_days renders per-day experiences and expandable activities disclosure.
  {
    caseCount++;
    const model = Object.assign({}, quoteTwin(null), {
      week_days: [
        {
          day: '20260308',
          day_label: 'sun 8',
          activities_href: '/app/activities/20260308',
          experiences: [{
            id: 'exp-sun',
            primary_facet: 'household',
            facet_title: 'Household',
            facet_color: '#e8913a',
            anchor_day: '20260308',
            title: 'Sunday dinner',
            summary: 'Friends stopped by.',
            started_at: '2026-03-08T18:00:00',
            ended_at: '2026-03-08T20:30:00',
            href: '/app/experiences/20260308#household/exp-sun'
          }, {
            id: 'exp-untitled',
            primary_facet: 'household',
            facet_title: 'Household',
            anchor_day: '20260308',
            title: '',
            summary: '',
            started_at: '2026-03-08T21:00:00',
            ended_at: '2026-03-08T21:30:00',
            href: '/app/experiences/20260308#household/exp-untitled'
          }, {
            id: 'exp-unnamed',
            primary_facet: 'errands',
            facet_title: '',
            anchor_day: '20260308',
            title: '',
            href: '/app/experiences/20260308#errands/exp-unnamed'
          }],
          activities: [{
            id: 'act-1',
            facet: 'household',
            facet_title: 'Household',
            facet_color: '#e8913a',
            title: 'Grocery run',
            time: '16:15',
            href: '/app/activities/20260308?facet=household#household/act-1'
          }]
        }
      ]
    });
    model.cells = ['20260308', '20260309'].map((day, index) => ({
      day, state: 'memory', day_number: String(8 + index), weekday: ['sun', 'mon'][index], accessible_name: `${day}, memory`
    }));
    const { surface } = render(model);
    const expLink = surface.querySelector('.week-day-exp');
    assert.ok(expLink, 'week day experience card rendered');
    assert.strictEqual(expLink.getAttribute('href'), '/app/experiences/20260308#household/exp-sun');
    // One with no title goes by its facet.
    assert.deepStrictEqual(
      surface.querySelectorAll('.week-day-exp-title').map((el) => el.textContent),
      ['Sunday dinner', 'Household', 'errands']
    );
    const actDetails = surface.querySelector('.week-day-activities');
    assert.ok(actDetails, 'week day activities disclosure rendered');
    assert.strictEqual(actDetails.querySelector('.week-day-activity-link').getAttribute('href'), '/app/activities/20260308?facet=household#household/act-1');

    // Only the day with a block goes anywhere, and it goes to that block.
    const cells = surface.querySelectorAll('.week-cell');
    const going = cells.filter((cell) => cell.getAttribute('data-week-go'));
    assert.deepStrictEqual(going.map((cell) => cell.getAttribute('data-week-go')), ['20260308']);
    assert.strictEqual(going[0].tagName, 'BUTTON');
    assert.strictEqual(going[0].getAttribute('aria-label'), model.cells.find((cell) => cell.day === '20260308').accessible_name);
    assert.ok(cells.filter((cell) => cell !== going[0]).every((cell) => cell.getAttribute('role') === 'img'));
    const block = surface.querySelector('[data-week-day-entry="20260308"]');
    const moved = [];
    block.scrollIntoView = () => moved.push('scrolled');
    block.querySelector('.week-day-label').focus = () => moved.push('focused');
    going[0].click();
    assert.deepStrictEqual(moved, ['scrolled', 'focused']);
  }

  // Experiences-only week omits empty .week-rows and renders experiences first.
  {
    caseCount++;
    const model = Object.assign({}, quoteTwin('your week, a memory from each of 1 days.'), {
      rows: [],
      said: null,
      week_days: [{
        day: '20260308',
        day_label: 'sun 8',
        activities_href: '/app/activities/20260308',
        experiences: [{
          id: 'exp-only',
          primary_facet: 'personal',
          facet_title: 'Personal',
          anchor_day: '20260308',
          title: 'Trail hike',
          summary: 'Morning loop with Maya.',
          started_at: '2026-03-08T09:00:00',
          ended_at: '2026-03-08T11:00:00',
          href: '/app/experiences/20260308#personal/exp-only'
        }],
        activities: []
      }]
    });
    const { surface } = render(model);
    assert.strictEqual(surface.querySelector('.week-rows'), null, 'empty .week-rows omitted');
    assert.strictEqual(surface.querySelectorAll('.week-day-exp').length, 1);
  }

  // Mixed week renders experience-less day summary inline inside its day block and omits .week-rows.
  {
    caseCount++;
    const mixed = Object.assign({}, quoteTwin('your week, a memory from each of 2 days.'), {
      cells: [
        { day: '20260308', state: 'memory', day_number: '8', weekday: 'sun', accessible_name: 'sunday 8, a memory from this day' },
        { day: '20260309', state: 'memory', day_number: '9', weekday: 'mon', accessible_name: 'monday 9, a memory from this day' }
      ],
      rows: [{
        day: '20260309',
        key: 'row-mon',
        day_label: 'mon 9',
        text: 'Reviewed sprint budget.',
        peek_href: '/source?ref=briefing',
        peek_label: 'open the daily summary →',
        peek_caption: null,
        peek_name: 'open the daily summary for mon 9',
        menu_href: '/app/activities/20260309',
        left_out: false
      }],
      said: null,
      week_days: [
        {
          day: '20260308',
          day_label: 'sun 8',
          activities_href: '/app/activities/20260308',
          experiences: [{
            id: 'exp-sun',
            primary_facet: 'personal',
            facet_title: 'Personal',
            anchor_day: '20260308',
            title: 'Family dinner',
            summary: 'Dinner together.',
            started_at: '2026-03-08T18:00:00',
            ended_at: '2026-03-08T20:00:00',
            href: '/app/experiences/20260308#personal/exp-sun'
          }],
          activities: []
        },
        {
          day: '20260309',
          day_label: 'mon 9',
          activities_href: '/app/activities/20260309',
          experiences: [],
          activities: [{
            id: 'act-mon',
            facet: 'work',
            facet_title: 'Work',
            title: 'Budget review',
            time: '10:00',
            href: '/app/activities/20260309?facet=work#work/act-mon'
          }]
        }
      ]
    });
    const hiddenMixed = JSON.parse(JSON.stringify(mixed));
    hiddenMixed.rows[0] = { day: '20260309', key: 'row-mon', left_out: true };
    const page = await openWeek({ saved: mixed, hidden: hiddenMixed });
    assert.strictEqual(page.surface.querySelector('.week-rows'), null, 'no standalone .week-rows when all rows are inline');
    const monBlock = page.surface.querySelector('[data-week-day-entry="20260309"]');
    assert.ok(monBlock, 'Monday day block rendered');
    assert.ok(monBlock.querySelector('[data-memory-key="row-mon"]'), 'summary row sits inline inside Monday block');
    assert.strictEqual(monBlock.querySelector('.week-row-day'), null, 'inline summary row omits duplicate day heading');
    assert.ok(monBlock.querySelector('.week-menu-btn').getAttribute('aria-label').includes('mon 9'), 'inline menu retains day label for accessibility');
    const going = page.surface.querySelectorAll('[data-week-go]').map((el) => el.getAttribute('data-week-go'));
    assert.deepStrictEqual(going, ['20260308', '20260309']);
    await page.press('[data-memory-key="row-mon"] .week-leave-out-btn');
    assert.ok(page.surface.querySelector('[data-week-day-entry="20260309"] [data-action="undo"][data-key="row-mon"]'));
    await page.press('[data-action="undo"][data-key="row-mon"]');
    assert.ok(page.surface.querySelector('[data-week-day-entry="20260309"] [data-memory-key="row-mon"] .week-row-text'));
  }

  // Mixed week merges a summary-only day (absent from week_days) chronologically ahead of later experience days.
  {
    caseCount++;
    const mergedMixed = Object.assign({}, quoteTwin('your week, a memory from each of 2 days.'), {
      cells: [
        { day: '20260308', state: 'memory', day_number: '8', weekday: 'sun', accessible_name: 'sunday 8, a memory from this day' },
        { day: '20260309', state: 'memory', day_number: '9', weekday: 'mon', accessible_name: 'monday 9, a memory from this day' }
      ],
      rows: [{
        day: '20260308',
        key: 'row-sun',
        day_label: 'sun 8',
        text: 'Quiet Sunday reading at home.',
        peek_href: '/source?ref=briefing',
        peek_label: 'open the daily summary →',
        peek_caption: null,
        peek_name: 'open the daily summary for sun 8',
        menu_href: '/app/activities/20260308',
        left_out: false
      }],
      said: null,
      week_days: [{
        day: '20260309',
        day_label: 'mon 9',
        activities_href: '/app/activities/20260309',
        experiences: [{
          id: 'exp-mon',
          primary_facet: 'work',
          facet_title: 'Work',
          anchor_day: '20260309',
          title: 'Design review',
          summary: 'Walked through the week layout.',
          started_at: '2026-03-09T10:00:00',
          ended_at: '2026-03-09T11:00:00',
          href: '/app/experiences/20260309#work/exp-mon'
        }],
        activities: []
      }]
    });
    const { surface } = render(mergedMixed);
    assert.strictEqual(surface.querySelector('.week-rows'), null, 'no standalone .week-rows when summary-only day merges chronologically');
    const entries = surface.querySelectorAll('[data-week-day-entry]').map((el) => el.getAttribute('data-week-day-entry'));
    assert.deepStrictEqual(entries, ['20260308', '20260309'], 'summary-only Sunday precedes Monday experience chronologically');
    assert.ok(surface.querySelector('[data-week-day-entry="20260308"] [data-memory-key="row-sun"]'));
    const going = surface.querySelectorAll('[data-week-go]').map((el) => el.getAttribute('data-week-go'));
    assert.deepStrictEqual(going, ['20260308', '20260309']);
  }

  console.log(`DOM CASES: ${caseCount} passed`);
}

runTests().catch((err) => {
  console.error(err);
  process.exit(1);
});
