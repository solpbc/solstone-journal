// SPDX-License-Identifier: AGPL-3.0-only
// Copyright (c) 2026 sol pbc

// The map workspace under plain Node with a stand-in DOM and a stand-in
// Leaflet that records what is drawn. The month grid is the same h3 build
// the page loads.

const assert = require('assert');
const fs = require('fs');
const path = require('path');
const vm = require('vm');
const { loadWindowCatalog } = require('../../solstone-core-convey-shell/tests/journal_catalog_dom.js');

const crateDir = process.argv[2];
assert.ok(crateDir, 'crate directory argument is required');
const h3 = require(path.join(crateDir, '../solstone-core-convey-shell/assets/static/vendor/h3/h3-js.umd.js'));
const html = fs.readFileSync(path.join(crateDir, 'assets', 'workspace.html'), 'utf8');
const scripts = [...html.matchAll(/<script>([\s\S]*?)<\/script>/g)].map((match) => match[1]);
assert.strictEqual(scripts.length, 1, 'one inline workspace script');
const source = scripts[0];
// The shell's focus helper, as its boot part gives it to every view.
const SOL_FOCUS = require(path.join(crateDir, '../solstone-core-convey-shell/assets/static/focus.js'));
const { addMoves } = require('../../solstone-core-convey-shell/tests/view_moves.js');
const { firstReads } = require('../../solstone-core-convey-shell/tests/view_needs.js');
const { writesSource } = require('../../solstone-core-convey-shell/tests/view_writes.js');
const clockScript = new vm.Script(fs.readFileSync(path.join(crateDir, '../solstone-core-convey-shell/assets/static/journal_clock.js'), 'utf8'));
const dateNav = new vm.Script(fs.readFileSync(path.join(crateDir, '../solstone-core-convey-shell/assets/static/date-nav.js'), 'utf8'));
const dateFormat = new vm.Script(fs.readFileSync(path.join(crateDir, '../solstone-core-convey-shell/assets/static/date_format.js'), 'utf8'));

let focusDocument = null;
const VOID_TAGS = new Set(['area', 'base', 'br', 'col', 'embed', 'hr', 'img', 'input', 'link', 'meta', 'param', 'source', 'track', 'wbr']);
const BOOLEAN_ATTRS = new Set(['hidden', 'checked', 'selected', 'disabled', 'readonly', 'required', 'autofocus', 'multiple']);

class DOMNode {
  constructor(tagName = 'DIV', id = '') {
    this.tagName = tagName.toUpperCase();
    this.id = id;
    this.attributes = {};
    if (id) this.attributes.id = id;
    this.children = [];
    this.parentNode = null;
    this._innerHTML = '';
    this.listeners = {};
    this.hidden = false;
    this.isConnected = true;
    this.clientWidth = 640;
    this.classList = {
      add: (cls) => {
        const classes = (this.attributes['class'] || '').split(/\s+/).filter(Boolean);
        if (!classes.includes(cls)) classes.push(cls);
        this.attributes['class'] = classes.join(' ');
      },
      remove: (cls) => {
        const classes = (this.attributes['class'] || '').split(/\s+/).filter(Boolean);
        this.attributes['class'] = classes.filter((c) => c !== cls).join(' ');
      },
      contains: (cls) => {
        const classes = (this.attributes['class'] || '').split(/\s+/).filter(Boolean);
        return classes.includes(cls);
      },
    };
  }

  get dataset() {
    const ds = {};
    for (const [k, v] of Object.entries(this.attributes)) {
      if (k.startsWith('data-')) {
        const camel = k.slice(5).replace(/-([a-z])/g, (_, c) => c.toUpperCase());
        ds[camel] = v;
      }
    }
    return ds;
  }

  get textContent() {
    let text = '';
    for (const child of this.children) {
      if (child.nodeType === 3) text += child.text;
      else text += child.textContent;
    }
    return text;
  }

  set textContent(val) {
    this._innerHTML = escapeHtml(val);
    this.children = [{ nodeType: 3, text: String(val ?? ''), parentNode: this }];
  }

  get firstElementChild() {
    for (const c of this.children) {
      if (c.nodeType !== 3) return c;
    }
    return null;
  }

  getBoundingClientRect() {
    return { width: 640, height: 400, top: 0, left: 0, bottom: 400, right: 640 };
  }

  getAttribute(name) {
    return this.attributes[name] ?? null;
  }

  setAttribute(name, value) {
    this.attributes[name] = String(value);
    if (name === 'id') this.id = String(value);
    if (name === 'hidden') this.hidden = true;
  }

  removeAttribute(name) {
    delete this.attributes[name];
    if (name === 'id') this.id = '';
    if (name === 'hidden') this.hidden = false;
  }

  hasAttribute(name) {
    return name in this.attributes;
  }

  appendChild(child) {
    child.parentNode = this;
    this.children.push(child);
    return child;
  }

  get className() {
    return this.getAttribute('class') || '';
  }

  set className(val) {
    this.setAttribute('class', val);
  }

  // Walked in a loop, not a closure: while the engine compiles a closure in
  // the background it keeps the closure's map, and through `parentNode` the
  // tree its controls came from.
  get elements() {
    const elMap = {};
    const pending = [this];
    while (pending.length) {
      const node = pending.pop();
      const kids = node.children || [];
      for (let i = kids.length - 1; i >= 0; i -= 1) {
        const child = kids[i];
        if (child && child.nodeType !== 3) pending.push(child);
      }
      if (node === this) continue;
      const name = node.getAttribute && node.getAttribute('name');
      if (name && !(name in elMap)) elMap[name] = node;
    }
    return elMap;
  }

  get value() {
    return this.attributes['value'] ?? '';
  }

  set value(val) {
    this.attributes['value'] = String(val);
  }

  get checked() {
    return 'checked' in this.attributes;
  }

  set checked(val) {
    if (val) this.attributes['checked'] = '';
    else delete this.attributes['checked'];
  }

  get tabIndex() {
    return parseInt(this.attributes['tabindex'] ?? '-1', 10);
  }

  set tabIndex(val) {
    this.attributes['tabindex'] = String(val);
  }

  focus() {
    if (focusDocument) focusDocument.activeElement = this;
  }

  get ownerDocument() {
    return focusDocument;
  }

  getClientRects() {
    return this.hidden ? [] : [{ width: 1, height: 1 }];
  }

  addEventListener(type, handler) {
    if (!this.listeners[type]) this.listeners[type] = [];
    this.listeners[type].push(handler);
  }

  removeEventListener(type, handler) {
    const list = this.listeners[type];
    if (!list) return;
    const at = list.indexOf(handler);
    if (at >= 0) list.splice(at, 1);
  }

  click() {
    const event = {
      type: 'click',
      target: this,
      clientX: 0,
      clientY: 0,
      defaultPrevented: false,
      preventDefault() { this.defaultPrevented = true; },
      stopPropagation() { this._stopped = true; },
    };
    let cur = this;
    while (cur) {
      if (cur.listeners && cur.listeners['click']) {
        for (const fn of [...cur.listeners['click']]) {
          fn.call(cur, event);
          if (event._stopped) return;
        }
      }
      cur = cur.parentNode;
    }
  }

  matches(selector) {
    return matchSelector(this, selector);
  }

  closest(selector) {
    let cur = this;
    while (cur) {
      if (cur.matches && cur.matches(selector)) return cur;
      cur = cur.parentNode;
    }
    return null;
  }

  querySelector(selector) {
    const alts = String(selector).split(',').map((part) => part.trim()).filter(Boolean);
    if (alts.length > 1 && alts.every((part) => !/\s/.test(part))) {
      const walk = (node) => {
        for (const child of node.children || []) {
          if (!child || child.nodeType === 3) continue;
          if (alts.some((part) => matchSelector(child, part))) return child;
          const found = walk(child);
          if (found) return found;
        }
        return null;
      };
      return walk(this);
    }
    return this.querySelectorAll(selector)[0] || null;
  }

  querySelectorAll(selector) {
    const parts = selector.trim().split(/\s+/);
    let current = [this];
    for (const part of parts) {
      const next = [];
      for (const node of current) {
        collectDescendants(node, part, next);
      }
      current = next;
    }
    return current;
  }

  scrollIntoView() { this.scrolled = true; }
  remove() {
    const at = this.parentNode ? this.parentNode.children.indexOf(this) : -1;
    if (at >= 0) this.parentNode.children.splice(at, 1);
    this.parentNode = null;
  }
  insertAdjacentHTML(position, markup) {
    if (position === 'beforeend') {
      this.children.push(...parseHTML(markup, this));
    } else if (position === 'afterend') {
      const siblings = this.parentNode.children;
      siblings.splice(siblings.indexOf(this) + 1, 0, ...parseHTML(markup, this.parentNode));
    } else throw new Error(`insertAdjacentHTML ${position}`);
  }

  get innerHTML() {
    if (!this.children || this.children.length === 0) {
      return this._innerHTML;
    }
    let html = '';
    for (const child of this.children) {
      if (child.nodeType === 3) {
        html += child.text;
      } else {
        const tag = child.tagName.toLowerCase();
        let attrs = '';
        for (const [k, v] of Object.entries(child.attributes)) {
          if (BOOLEAN_ATTRS.has(k)) attrs += ` ${k}`;
          else attrs += ` ${k}="${escapeHtml(v)}"`;
        }
        if (VOID_TAGS.has(tag)) {
          html += `<${tag}${attrs}>`;
        } else {
          html += `<${tag}${attrs}>${child.innerHTML}</${tag}>`;
        }
      }
    }
    return html;
  }

  set innerHTML(val) {
    this._innerHTML = String(val ?? '');
    try {
      this.children = parseHTML(this._innerHTML, this);
    } catch (e) {
      this.children = [];
    }
  }
}

function matchSelector(node, sel) {
  if (!node || node.nodeType === 3) return false;
  const regex = /([a-zA-Z0-9\-]+)|\.([a-zA-Z0-9\-_]+)|#([a-zA-Z0-9\-_]+)|\[([a-zA-Z0-9\-_]+)(?:=(?:"([^"]*)"|'([^']*)'|([^\]]+)))?\]/g;
  let match;
  let count = 0;
  while ((match = regex.exec(sel)) !== null) {
    count++;
    const [_, tag, cls, id, attr, dq, sq, raw] = match;
    if (tag) {
      if (node.tagName.toLowerCase() !== tag.toLowerCase()) return false;
    } else if (cls) {
      if (!node.classList.contains(cls)) return false;
    } else if (id) {
      if (node.id !== id && node.attributes['id'] !== id) return false;
    } else if (attr) {
      const val = dq ?? sq ?? raw;
      if (val === undefined) {
        if (!(attr in node.attributes)) return false;
      } else {
        if (node.attributes[attr] !== val) return false;
      }
    }
  }
  return count > 0;
}

function collectDescendants(parent, selectorPart, results) {
  for (const child of parent.children) {
    if (child.nodeType !== 3) {
      if (matchSelector(child, selectorPart)) {
        results.push(child);
      }
      collectDescendants(child, selectorPart, results);
    }
  }
}

function parseHTML(str, parent) {
  const rootNodes = [];
  const stack = [parent];
  const tagOrText = /<!--[\s\S]*?-->|<(?:\/([a-zA-Z0-9\-]+)|([a-zA-Z0-9\-]+)([^>]*?)(\/?)>)|([^<]+)/g;
  let match;
  while ((match = tagOrText.exec(str)) !== null) {
    if (match[0].startsWith('<!--')) continue;
    const [full, closeTag, openTag, attrStr, selfClose, text] = match;
    const currentParent = stack[stack.length - 1];
    if (text) {
      const textNode = { nodeType: 3, text, parentNode: currentParent };
      if (currentParent === parent) rootNodes.push(textNode);
      else if (currentParent) currentParent.children.push(textNode);
    } else if (closeTag) {
      const tagLower = closeTag.toLowerCase();
      for (let i = stack.length - 1; i >= 1; i--) {
        if (stack[i].tagName.toLowerCase() === tagLower) {
          stack.length = i;
          break;
        }
      }
    } else if (openTag) {
      const node = new DOMNode(openTag);
      node.parentNode = currentParent;
      if (attrStr) {
        const attrRegex = /([a-zA-Z0-9\-_]+)(?:=(?:"([^"]*)"|'([^']*)'|([^\s>]+)))?/g;
        let attrMatch;
        while ((attrMatch = attrRegex.exec(attrStr)) !== null) {
          const attrName = attrMatch[1];
          const attrVal = attrMatch[2] ?? attrMatch[3] ?? attrMatch[4] ?? '';
          node.setAttribute(attrName, attrVal);
        }
      }
      if (currentParent === parent) rootNodes.push(node);
      else if (currentParent) currentParent.children.push(node);

      const isVoid = VOID_TAGS.has(openTag.toLowerCase()) || selfClose === '/';
      if (!isVoid) {
        stack.push(node);
      }
    }
  }
  return rootNodes;
}

function element(id) {
  return new DOMNode('div', id);
}

class ResizeObserver {
  constructor(callback) {
    ResizeObserver.made = (ResizeObserver.made || 0) + 1;
    this.callback = callback;
  }
  observe(target) {
    if (this.callback) this.callback([{ target }]);
  }
  unobserve() {}
  disconnect() {
    ResizeObserver.dropped = (ResizeObserver.dropped || 0) + 1;
  }
}

function escapeHtml(value) {
  return String(value ?? '')
    .replace(/&/g, '&amp;')
    .replace(/</g, '&lt;')
    .replace(/>/g, '&gt;')
    .replace(/"/g, '&quot;')
    .replace(/'/g, '&#39;');
}

// What the map view draws, on a flat map a case can move: `scale` is the
// pixels in a degree. A name is 7 px for each letter, 18 px tall.
function leafletRecorder() {
  const calls = { polyline: [], polygon: [], circleMarker: [], circle: [], fitBounds: 0, removed: 0 };
  const size = { x: 380, y: 300 };
  const at = { lat: 0, lon: 0, scale: 1 };
  const settled = [];
  const dots = [];
  const place = ([lat, lon]) => ({ x: size.x / 2 + (lon - at.lon) * at.scale, y: size.y / 2 - (lat - at.lat) * at.scale });
  const roomFor = (text) => text.length * 7 + 2;
  calls.size = size;
  calls.move = (to) => {
    Object.assign(at, to);
    settled.forEach((fn) => fn());
  };
  // Each town on the map: where its dot is, and its name's box if it has one.
  calls.towns = () => dots.filter((dot) => dot.named).map((dot) => {
    const { x, y } = place(dot.args[0]);
    if (!dot.tooltip) return { x, y, name: null };
    const { node, options } = dot.tooltip;
    const from = options.direction === 'left' ? x - 10 - roomFor(node.textContent) : x + 10;
    return { x, y, name: node.textContent, side: options.direction, box: [from, y - 9, from + roomFor(node.textContent), y + 9] };
  });
  calls.names = () => calls.towns().map((town) => town.name).filter(Boolean);
  const layer = (kind, args) => {
    const object = {
      kind,
      args,
      addTo() { return object; },
      bindTooltip(node, options) {
        object.named = true;
        object.tooltip = { node, options };
        return object;
      },
      unbindTooltip() { object.tooltip = null; return object; },
      getTooltip() {
        return { getElement: () => ({ offsetWidth: roomFor(object.tooltip.node.textContent), offsetHeight: 18 }) };
      },
      on() { return object; },
      getBounds() { return {}; },
    };
    if (kind === 'circleMarker') dots.push(object);
    return object;
  };
  const L = {
    map(element, options) {
      calls.options = options;
      return {
        fitBounds(bounds, { paddingTopLeft: [left, top], paddingBottomRight: [right, bottom] }) {
          calls.fitBounds += 1;
          if (!Array.isArray(bounds)) return;
          const [[south, west], [north, east]] = bounds;
          const scale = Math.min((size.x - left - right) / (east - west), (size.y - top - bottom) / (north - south), 20000);
          Object.assign(at, { scale, lat: (south + north) / 2 + (top - bottom) / 2 / scale, lon: (west + east) / 2 + (right - left) / 2 / scale });
          settled.forEach((fn) => fn());
        },
        getSize: () => size,
        getCenter: () => ({ lat: at.lat, lng: at.lon }),
        getZoom: () => at.scale,
        setView([lat, lon], scale) { calls.move({ lat, lon, scale }); },
        latLngToContainerPoint: place,
        on(type, fn) { if (type === 'moveend') settled.push(fn); },
        remove() { calls.removed += 1; },
      };
    },
    control: { scale() { return { addTo() {} }; }, zoom() { return { addTo() {} }; } },
    polyline(points, style) { calls.polyline.push(points); return layer('polyline', [points, style]); },
    circleMarker(point, style) { calls.circleMarker.push(point); return layer('circleMarker', [point, style]); },
    circle(point, style) { calls.circle.push(point); return layer('circle', [point, style]); },
    polygon(rings, style) { calls.polygon.push(rings); return layer('polygon', [rings, style]); },
    featureGroup() { return layer('group', []); },
  };
  return { L, calls };
}

function createAbort() {
  const listeners = new Set();
  const signal = {
    aborted: false,
    addEventListener(type, fn) { if (type === 'abort') listeners.add(fn); },
    removeEventListener(type, fn) { if (type === 'abort') listeners.delete(fn); },
  };
  return {
    signal,
    abort() {
      if (signal.aborted) return;
      signal.aborted = true;
      [...listeners].forEach((fn) => fn());
    },
  };
}

function eitherSignal(first, second) {
  const controller = createAbort();
  const follow = (signal) => {
    if (!signal) return;
    if (signal.aborted) controller.abort();
    else signal.addEventListener('abort', () => controller.abort());
  };
  follow(first);
  follow(second);
  return controller.signal;
}

function routeOf(loc) {
  const parts = String((loc && loc.pathname) || '').split('/');
  const view = parts[1] === 'app' && parts[2] ? decodeURIComponent(parts[2]) : null;
  const segment = view && parts[3] ? decodeURIComponent(parts[3]) : null;
  return {
    view,
    pathname: (loc && loc.pathname) || '',
    search: (loc && loc.search) || '',
    hash: (loc && loc.hash) || '',
    day: segment && /^\d{8}$/.test(segment) ? segment : null,
  };
}

function listenBag() {
  const bag = {};
  return {
    bag,
    add(type, handler) {
      if (!bag[type]) bag[type] = [];
      bag[type].push(handler);
    },
    remove(type, handler) {
      const list = bag[type];
      if (!list) return;
      const at = list.indexOf(handler);
      if (at >= 0) list.splice(at, 1);
    },
  };
}

// A clock a case moves by hand, for the view's own timers.
function makeClock() {
  let now = 0;
  let serial = 0;
  const timers = new Map();
  return {
    setTimeout(fn, ms = 0) { serial += 1; timers.set(serial, { at: now + ms, fn }); return serial; },
    clearTimeout(id) { timers.delete(id); },
    advance(ms) {
      const end = now + ms;
      for (;;) {
        const due = [...timers.entries()].filter(([, t]) => t.at <= end).sort((a, b) => a[1].at - b[1].at)[0];
        if (!due) break;
        timers.delete(due[0]);
        now = due[1].at;
        due[1].fn();
      }
      now = end;
    },
    live: () => timers.size,
  };
}

async function run({ pathname, place = null, hash = '', arrival = 'push', responses, withLeaflet = false, withGrid = true, lessMotion = false, clock = null, browserDate = Date, journalClock = null, journalFormat = null, lang, browser = undefined, intl = Intl }) {
  const timers = clock || { setTimeout, clearTimeout };
  const elements = {
    'map-pin-offer': element('map-pin-offer'),
    'map-shell': element('map-shell'),
    'map-view-root': element('map-view-root'),
    'map-state-gate': element('map-state-gate'),
    'map-canvas': element('map-canvas'),
    'main-content': element('main-content'),
  };
  const replaced = [];
  const hard = [];
  const fetched = [];
  const notices = [];
  const questions = [];
  const leaflet = withLeaflet ? leafletRecorder() : null;
  const windowListeners = listenBag();
  const documentListeners = listenBag();
  const window = { createViewReady: () => () => {},
    matchMedia: (query) => ({ matches: lessMotion && query.includes('reduced-motion: reduce') }),
    ...(journalClock ? { JournalClock: journalClock } : {}),
    AppServices: { escapeHtml, notifications: { show: (notice) => notices.push(notice) } },
    appEvents: { linkLost: () => false, onLink: () => () => {} },
    solContinuity: { resting: () => false },
    SolQuestion: { ask: async (question) => { questions.push(question); return false; } },
    readOutcome: () => 'transient',
    writeOutcome: (error, { refused = [] }) => (refused.includes(error.reasonCode) ? 'refused' : 'unknown'),
    solShellChrome: { mountPinOffer(host, options) { host.options = options; host.hidden = false; } },
    SurfaceState: {
      errorDetail: () => '',
      loading: ({ text }) => `<loading>${escapeHtml(text)}</loading>`,
      empty: ({ heading, desc }) => `<empty><h>${escapeHtml(heading)}</h><p>${escapeHtml(desc)}</p></empty>`,
      error: ({ heading }) => `<error>${escapeHtml(heading)}<button class="surface-state-retry"></button></error>`,
    },
    ConveyIcons: { svg: () => '' },
    CONVEY_COPY: {},
    SolFocus: SOL_FOCUS,
    solPathContext: () => ({ day: /^\/app\/map\/(\d{8})$/.exec(pathname)?.[1] || null }),
    apiJson: async (url, opts) => {
      const method = opts && opts.method ? String(opts.method).toUpperCase() : 'GET';
      const key = method === 'GET' ? url : `${method} ${url}`;
      fetched.push(key);
      if (!(key in responses)) throw new Error(`unexpected fetch ${key}`);
      return typeof responses[key] === 'function' ? responses[key]() : responses[key];
    },
    solRouter: { arrival: () => arrival },
    history: { state: { solRoute: { id: 'entry-1' } } },
    navigator: { language: browser },
    location: {
      pathname,
      search: '',
      hash,
      origin: 'https://journal.example',
      replace: (url) => hard.push(url),
    },
    getComputedStyle: () => ({ getPropertyValue: () => '' }),
    L: leaflet ? leaflet.L : undefined,
    h3: withGrid ? h3 : undefined,
    SolStore: { createAbort, eitherSignal },
    SolViews: {
      register(name, definition) { this.registered = { name, needs: definition.needs, mount: definition.mount }; },
      routeOf,
    },
    addEventListener: (type, handler) => windowListeners.add(type, handler),
    removeEventListener: (type, handler) => windowListeners.remove(type, handler),
    _listeners: windowListeners.bag,
  };
  const document = {
    getElementById: (id) => elements[id] || null,
    body: new DOMNode('body'),
    activeElement: null,
    documentElement: { lang },
    createElement: (tag = 'div') => new DOMNode(tag),
    createTextNode: (value) => ({ nodeType: 3, text: String(value) }),
    addEventListener: (type, handler) => documentListeners.add(type, handler),
    removeEventListener: (type, handler) => documentListeners.remove(type, handler),
    _listeners: documentListeners.bag,
    querySelector: (sel) => document.querySelectorAll(sel)[0] || null,
    querySelectorAll: (sel) => {
      const results = [];
      for (const el of Object.values(elements)) {
        if (el.matches(sel)) results.push(el);
        results.push(...el.querySelectorAll(sel));
      }
      return results;
    },
  };
  document.activeElement = document.body;
  focusDocument = document;
  const context = vm.createContext({
    window,
    document,
    console,
    URL,
    URLSearchParams,
    encodeURIComponent,
    decodeURIComponent,
    Number,
    String,
    Array,
    Date: browserDate,
    Intl: intl,
    Promise,
    ResizeObserver,
    setTimeout,
    clearTimeout,
  });
  loadWindowCatalog(context);
  dateFormat.runInContext(context);
  const dates = { window: { JournalI18n: window.JournalI18n, JournalClock: journalClock || {} }, document: { addEventListener() {} } };
  dates.window.JournalClock.firstWeekday ??= () => 0;
  dateNav.runInNewContext(dates);
  window.DateNav = dates.window.DateNav;
  const { clockSpan, duration } = window.JournalFormat;
  window.JournalFormat = { clockSpan, duration, month: (key) => `month ${key}`, ...journalFormat };
  vm.runInContext(writesSource, context);
  vm.runInContext(source, context);
  const registered = window.SolViews.registered;
  assert.ok(registered && registered.name === 'map' && typeof registered.mount === 'function', 'map registers a mount');
  const timeouts = new Set();
  const undo = [];
  const abort = createAbort();
  let disposed = false;
  const ctx = {
    view: 'map',
    place,
    keep(hooks) { ctx.kept = hooks; },
    write: (url, options) => window.apiJson(url, options),
    onReturn() {},
    route: routeOf(window.location),
    signal: abort.signal,
    get disposed() { return disposed; },
    on(target, type, fn) {
      target.addEventListener(type, fn);
      const off = () => target.removeEventListener?.(type, fn);
      return off;
    },
    setTimeout(fn, ms, ...args) {
      const id = timers.setTimeout(() => {
        timeouts.delete(id);
        fn(...args);
      }, ms);
      timeouts.add(id);
      return id;
    },
    clearTimeout(id) {
      timeouts.delete(id);
      timers.clearTimeout(id);
    },
    polls: new Set(),
    visibleInterval(fn) {
      ctx.polls.add(fn);
      return () => ctx.polls.delete(fn);
    },
    observe(observer) { return observer; },
    ready(state) { ctx.state = state; },
    global(name, value) {
      const had = Object.prototype.hasOwnProperty.call(window, name);
      const before = window[name];
      window[name] = value;
      undo.push(() => {
        if (window[name] !== value) return;
        if (had) window[name] = before;
        else delete window[name];
      });
    },
    history: {
      replace(url) {
        replaced.push(url);
        window.location.pathname = String(url).split('?')[0].split('#')[0];
      },
    },
    read(url) { return window.apiJson(url); },
    onDispose(fn) { undo.push(fn); },
    teardown() {
      if (disposed) return;
      disposed = true;
      abort.abort();
      while (undo.length) {
        try { undo.pop()(); } catch (_) {}
      }
      timeouts.forEach((id) => timers.clearTimeout(id));
      timeouts.clear();
    },
  };
  addMoves(ctx);
  ctx.history.push = (url) => { window.location.pathname = url; };
  const handle = await registered.mount(ctx);
  // The router's day step: the view reads the day and commits.
  const step = (day) => ctx.move(`/app/map/${day}`, { mode: 'push' }, (move) => handle.update({ day }, move));
  await new Promise((resolve) => setTimeout(resolve, 0));
  await new Promise((resolve) => setTimeout(resolve, 0));
  return {
    elements, document, replaced, hard, fetched, notices, questions, calls: leaflet?.calls, ctx,
    listeners: { window: windowListeners.bag, document: documentListeners.bag },
    workspace: window.__mapWorkspace,
    page: window,
    needs: registered.needs,
    step,
  };
}

const time = (clock, day = '20261002') => ({ utc: `${day.slice(0, 4)}-${day.slice(4, 6)}-${day.slice(6)}T${clock}:00Z`, clock, day });
const day = {
  day: '20261002',
  devices: [{ phrase: 'your iphone', word: 'iphone', platform: 'ios', tier: 'light', readings: 2, visits: 2,
    first: time('09:00'), last: time('09:05'), interrupted_segments: 0, precision_reduced: false }],
  entries: [
    { kind: 'visit', device: 0, area: { label: 'near Denver, Colorado' }, arrival: time('18:14', '20261001'),
      departure: time('07:44'), point: [39.75, -105.0, 40],
      segments: [{ url: '/app/memories/20261002?stream=s#074500_300', segment: '074500_300' }] },
    { kind: 'readings', device: 0, area: { label: 'near <b>Golden</b>, Colorado' }, precision: 'precise',
      first: time('09:00'), last: time('09:05'), count: 2, points: [[39.75, -105.22, 10], [39.76, -105.22, 10]],
      segments: [
        { url: '/app/memories/20261002?stream=s#090000_300', segment: '090000_300' },
        { url: '/app/memories/20261002?stream=s#090500_300', segment: '090500_300' },
      ] },
    { kind: 'visit', device: 0, area: { label: 'near Denver, Colorado' }, arrival: null, departure: null,
      point: [39.74, -104.99, 40],
      segments: [{ url: '/app/memories/20261002?stream=s#180000_300', segment: '180000_300' }] },
    { kind: 'unreadable', device: 0, at: time('11:00'), lines: 1, whole_file: false,
      segments: [{ url: '/app/memories/20261002?stream=s#110000_300', segment: '110000_300' }] },
  ],
  map: {
    bounds: [-105.3, 39.7, -104.9, 39.8],
    towns: [{ name: 'Denver', lat: 39.74, lon: -104.98, population: 1 }],
    regions: [{ name: 'Colorado', lines: [[[41, -105], [41, -104]]] }],
    countries: [],
  },
  journal_has_location: true,
  nearby: { previous: '20261001', next: '20261003' },
};

const tests = [];
const test = (name, body) => tests.push({ name, body });

test('what each page needs to open is what it then asks for', async () => {
  const responses = { '/app/map/api/index': { coverage: { end: '20261002' } }, '/app/map/api/day/20261002': day };
  const answer = (url) => responses[url] || {};
  for (const [pathname, reads] of [
    ['/app/map/', 2], ['/app/map/20261002', 1], ['/app/map/places', 1], ['/app/map/place/a%20b%2Fc', 1],
    ['/app/map/week/20261002', 1], ['/app/map/month/202610', 1],
  ]) {
    const { needs, fetched } = await run({ pathname, responses });
    assert.strictEqual(fetched.length >= reads, true, pathname);
    assert.deepStrictEqual(await firstReads(needs, pathname, { answer }), fetched.slice(0, reads), pathname);
  }
  const { needs } = await run({ pathname: '/app/map/', responses: { '/app/map/api/index': {} } });
  assert.deepStrictEqual(await firstReads(needs, '/app/map/'), ['/app/map/api/index'], 'an empty journal opens too');
});

test('every supporting segment is linked from its record', async () => {
  const { elements } = await run({ pathname: '/app/map/20261002', responses: { '/app/map/api/day/20261002': day } });
  elements['map-view-root'].querySelector('.map-fold-line').click();
  const markup = elements['map-view-root'].innerHTML;
  for (const entry of day.entries) {
    for (const segment of entry.segments) {
      assert.ok(markup.includes(escapeHtml(segment.url)), `missing link ${segment.url}`);
    }
  }
  assert.strictEqual((markup.match(/data-map-entry=/g) || []).length, day.entries.length);
});

// What a row says before anything in it is opened.
function shownText(node) {
  if (node.nodeType === 3) return node.text;
  const closed = node.tagName === 'DETAILS' && !node.hasAttribute('open');
  return node.children.filter((child) => !closed || child.tagName === 'SUMMARY').map(shownText).join('');
}

// A run of readings, `count` of them, all on the day shown.
function readingsAt(clock, count = 1, last = clock) {
  const at = (hhmm) => ({ utc: `2026-10-02T${hhmm}:00Z`, clock: hhmm, day: '20261002' });
  const segment = `${clock.replace(':', '')}00_300`;
  return { kind: 'readings', device: 0, area: { label: 'near Denver, Colorado' }, precision: 'precise',
    first: at(clock), last: at(last), count, points: [[39.75, -105.0, 10]],
    segments: [{ url: `/app/memories/20261002?stream=s#${segment}`, segment }] };
}

function clockAt(minutes) {
  return `${String(Math.floor(minutes / 60)).padStart(2, '0')}:${String(minutes % 60).padStart(2, '0')}`;
}

test('readings between two stops are one line that opens in place, below the map', async () => {
  const entries = [readingsAt('07:41', 5, '08:10'), readingsAt('08:30', 7, '09:05'), stayDay.entries[0], readingsAt('19:00')];
  const { elements, workspace, page } = await run({ pathname: '/app/map/20261002', responses: {
    '/app/map/api/day/20261002': { ...stayDay, entries },
  } });
  const view = elements['map-view-root'];
  const markup = view.innerHTML;
  const [map, list, devices] = ['map-figure-card', 'map-day-list', 'map-device-head'].map((name) => markup.indexOf(name));
  assert.ok(map > 0 && map < list && list < devices, 'the map, then the day, then its devices');
  assert.deepStrictEqual(view.querySelectorAll('[data-map-entry]').map((row) => row.getAttribute('data-map-entry')), ['2']);
  const lines = view.querySelectorAll('.map-fold-line');
  const span = page.JournalFormat.clockSpan(workspace.moment(entries[0].first, day.day), workspace.moment(entries[1].last, day.day)).replace('–', '–\u200b');
  assert.deepStrictEqual(lines.map((line) => line.textContent), [`12 readings · ${span}`, `1 reading · ${workspace.moment(entries[3].first, day.day)}`]);

  lines[0].click();
  assert.strictEqual(lines[0].getAttribute('aria-expanded'), 'true');
  assert.deepStrictEqual(view.querySelectorAll('[data-map-entry]').map((row) => row.getAttribute('data-map-entry')), ['0', '1', '2']);
  const opened = view.querySelector('[data-map-entry="0"]').innerHTML;
  assert.ok(opened.includes('data-map-show="0"') && opened.includes(escapeHtml(entries[0].segments[0].url)), 'an opened line keeps its controls');
  lines[0].click();
  assert.strictEqual(lines[0].getAttribute('aria-expanded'), 'false');
  assert.ok(view.querySelector('.map-fold-rows').hidden);
});

test('a run with a rough reading never says that every one is inside its area', async () => {
  const good = [39.75, -105.0, 10];
  const rough = [39.6, -105.2, 2519];
  const reasons = async (points) => {
    const entry = { ...readingsAt('07:41', points.length, '08:10'), points,
      area: { label: 'in Denver, Colorado', town: 'Denver', town_km: 2, within: { locality: 'Denver' } } };
    const data = { ...stayDay, entries: [entry] };
    const { workspace } = await run({ pathname: '/app/map/20261002', responses: { '/app/map/api/day/20261002': data } });
    return [...workspace.entryWhy(entry, data)];
  };
  const inside = 'every reading here, with its margin of error, is inside Denver.';
  assert.deepStrictEqual(await reasons([good, good]), [inside]);
  assert.deepStrictEqual(await reasons([good, rough, good]), []);
  assert.deepStrictEqual(await reasons([rough, rough]), []);
});

// What a page keeps as the owner leaves, as the shell holds it.
const leaves = (view) => JSON.parse(JSON.stringify(view.ctx.kept.save()));

test('coming back to a day finds its open lines, the record chosen and the map as they were', async () => {
  const entries = [readingsAt('07:41', 5, '08:10'), readingsAt('08:30', 7, '09:05'), stayDay.entries[0], readingsAt('19:00')];
  const at = (place, list, hash = '') => run({ pathname: '/app/map/20261002', hash, place, withLeaflet: true, responses: {
    '/app/map/api/day/20261002': { ...stayDay, map: day.map, entries: list, search_rows: { reading: list.indexOf(entries[0]) } },
  } });
  const first = await at(null, entries);
  assert.strictEqual(leaves(first).state.view, null, 'a map nobody moved is drawn to fit');
  const root = first.elements['map-view-root'];
  const folds = (view) => view.querySelectorAll('.map-fold-line').map((line) => line.getAttribute('aria-expanded'));
  const parts = (view) => view.querySelectorAll('[data-place]').flatMap((row) => row.querySelectorAll('details'));
  root.querySelectorAll('.map-fold-line')[0].click();
  assert.deepStrictEqual([folds(root), parts(root).some((part) => part.open)], [['true', 'false'], false]);
  parts(root).at(-1).open = true;
  const open = parts(root).filter((part) => part.open).map((part) => part.textContent);
  // Not one of the lines that opened, which showing it would open by itself.
  root.querySelector('[data-map-show="2"]').click();
  first.calls.move({ lat: 39.7, lon: -105.1, scale: 900 });
  const { state } = leaves(first);
  // A record from before the others came in meanwhile, so each has another number.
  const again = await at(state, [readingsAt('06:00'), stayDay.entries[1] || stayDay.entries[0], ...entries]);
  const back = again.elements['map-view-root'];
  const chosen = back.querySelectorAll('[data-map-entry]').filter((row) => row.hasAttribute('data-active'));
  assert.strictEqual(chosen.length, 1);
  assert.strictEqual(chosen[0].getAttribute('data-place'), state.chosen);
  assert.ok(chosen[0].innerHTML.includes(escapeHtml(entries[2].segments[0].url)), 'the same record');
  assert.deepStrictEqual(folds(back), ['false', 'true', 'false'], 'the line that was open, wherever it is now');
  assert.deepStrictEqual(parts(back).filter((part) => part.open).map((part) => part.textContent), open);
  assert.deepStrictEqual(leaves(again).state.view, [[39.7, -105.1], 900]);

  const linked = await at(null, entries, '#location=reading');
  const list = linked.elements['map-view-root'];
  assert.strictEqual(list.querySelector('[data-active]').getAttribute('data-map-entry'), '0');
  list.querySelector('[data-map-show="2"]').click();
  const restored = await at(leaves(linked).state, entries, '#location=reading');
  assert.strictEqual(restored.elements['map-view-root'].querySelector('[data-active]').getAttribute('data-map-entry'), '2');
});

test('coming back to a month finds the area or the day that was open', async () => {
  const stop = (key, lat) => ({ kind: 'visit', device: 0, area: { label: `area ${lat}` }, arrival: time('10:00', key), departure: time('11:00', key), point: [lat, -105.0, 40] });
  const at = (place) => run({ pathname: '/app/map/month/202610', place, responses: {
    '/app/map/api/month/202610': makeMonth({ '20261001': { items: [stop('20261001', 39.75)] }, '20261003': { items: [stop('20261003', 39.85)] } }),
  } });
  const heading = (view) => view.elements['map-view-root'].querySelector('#map-month-detail-h')?.textContent;
  const first = await at(null);
  const none = heading(first);
  first.elements['map-view-root'].querySelector('[data-map-month-areas] [data-cell]').click();
  const area = heading(first);
  assert.ok(area && area !== none, 'control: an area opened');
  assert.strictEqual(heading(await at(leaves(first).state)), area);
  const month = await at(null);
  month.elements['map-view-root'].querySelector('[data-map-month-cal] button[data-day="20261003"]').click();
  const opened = heading(month);
  const again = await at(leaves(month).state);
  assert.strictEqual(heading(again), opened);
  assert.strictEqual(again.elements['map-view-root'].querySelector('[data-map-month-cal] button[data-day="20261003"]').getAttribute('tabindex'), '0');
});

test('coming back to a place finds the name being typed, not saved, and says so before it would be lost', async () => {
  const at = (place) => run({ pathname: '/app/map/place/0123456789ab', place, responses: { [PLACE_URL]: PLACE } });
  const first = await at(null);
  assert.strictEqual(leaves(first).unfinished, false);
  const form = (view) => view.elements['map-view-root'].querySelector('[data-place-form]');
  form(first).elements.name.value = 'the long table';
  const left = leaves(first);
  assert.strictEqual(left.unfinished, true);
  const again = await at(left.state);
  assert.strictEqual(form(again).elements.name.value, 'the long table');
  assert.ok(!again.fetched.some((one) => one.startsWith('POST')));
  assert.strictEqual(leaves(again).unfinished, true, 'and it is still not saved');
});

test('a day of only readings lists them, a page at a time', async () => {
  const entries = Array.from({ length: 95 }, (_, index) => readingsAt(clockAt(index * 10)));
  const { elements, document } = await run({ pathname: '/app/map/20261002', responses: {
    '/app/map/api/day/20261002': { ...day, entries },
  } });
  const view = elements['map-view-root'];
  const rows = () => view.querySelectorAll('[data-map-entry]').length;
  assert.strictEqual(view.querySelector('.map-fold-line'), null);
  assert.strictEqual(rows(), 40);
  view.querySelector('[data-map-fold-more]').click();
  assert.strictEqual(rows(), 80);
  assert.strictEqual(document.activeElement.getAttribute('data-map-entry'), '40', 'focus goes to the first new row');
  view.querySelector('[data-map-fold-more]').click();
  assert.strictEqual(rows(), 95);
  assert.strictEqual(view.querySelector('[data-map-fold-more]'), null);
});

test('a search link opens the exact reading past the first fold page or stays on the day', async () => {
  const entries = [stayDay.entries[0], ...Array.from({ length: 95 }, (_, i) => readingsAt(clockAt(i * 10)))];
  const opened = async (key) => {
    const { elements } = await run({ pathname: '/app/map/20261002', hash: '#location=' + key, responses: {
      '/app/map/api/day/20261002': { ...day, entries, search_rows: { visit: 0, reading: 82 } },
    } });
    return elements['map-view-root'];
  };
  for (const [key, index] of [['visit', '0'], ['reading', '82']]) {
    const root = await opened(key);
    const row = root.querySelector('[data-active]');
    assert.ok(row.scrolled && !row.closest('[hidden]'));
    assert.strictEqual(row.getAttribute('data-map-entry'), index);
    assert.strictEqual(root.querySelector('[data-search-unmatched]'), null);
  }
  const changed = await opened('changed');
  assert.strictEqual(changed.querySelector('[data-active]'), null);
  assert.ok(changed.querySelector('[data-search-unmatched]'));
});

test('a link from transcripts opens the fold its record is in, as far as the record', async () => {
  const stop = { ...stayDay.entries[0], segments: [readingsAt('00:00').segments[0], stayDay.entries[0].segments[0]] };
  const entries = [stop, ...Array.from({ length: 95 }, (_, index) => readingsAt(clockAt(index * 10)))];
  const opened = async (segment) => {
    const { elements } = await run({ pathname: '/app/map/20261002', hash: `#stream=s&segment=${segment}`, responses: {
      '/app/map/api/day/20261002': { ...day, entries },
    } });
    const view = elements['map-view-root'];
    const row = view.querySelector('[data-active]');
    assert.ok(row.scrolled && !row.closest('[hidden]'), 'the row is on the page and in view');
    return [row.getAttribute('data-map-entry'), view.querySelectorAll('[data-map-entry]').length];
  };
  assert.deepStrictEqual(await opened('080000_300'), ['49', 81]);
  assert.deepStrictEqual(await opened('000000_300'), ['0', 1], 'a stop leads the loose readings that share its segment');
});

test('a stop two devices reported is one row that names both, and holds what each reported until it is opened', async () => {
  const devices = [day.devices[0], { ...day.devices[0], phrase: 'your ipad', word: 'ipad' }, { ...day.devices[0], phrase: 'your watch', word: 'watch' }];
  const [arrival, departure] = [time('08:30'), time('09:10')];
  const reports = [
    { kind: 'visit', device: 0, arrival, departure: null },
    { kind: 'stay', device: 1, first: time('08:35'), last: departure, count: 14 },
  ];
  const stop = { ...day.entries[0], arrival, departure, reports, readings: 3 };
  const open = async (entry) => {
    const { elements, workspace, page } = await run({ pathname: '/app/map/20261002', responses: {
      '/app/map/api/day/20261002': { ...day, devices, entries: [entry] },
    } });
    const rows = elements['map-view-root'].querySelectorAll('[data-map-entry]');
    assert.strictEqual(rows.length, 1);
    const more = rows[0].querySelectorAll('details').filter((node) => !node.parentNode.closest('details'));
    assert.strictEqual(more.length, 1, 'one part to open');
    return { shown: shownText(rows[0]), held: more[0].querySelectorAll('.map-muted').map((line) => line.textContent), workspace, page };
  };
  const { shown, held, workspace, page } = await open(stop);
  const words = (id, args) => page.JournalI18n.render(`journal.window.map.${id}`, args);
  assert.ok(shown.includes('iphone and ipad') && !shown.includes('watch'), shown);
  assert.ok(held.every((line) => !shown.includes(line)), 'what each reported waits');
  const at = (moment) => workspace.moment(moment, day.day);
  const [phone, tablet, readings] = held;
  assert.ok(phone.includes('iphone') && phone.includes(words('entry.time.missing.departure')), phone);
  assert.ok(!phone.includes(at(arrival)), 'an end it shares with the stop is on the row already');
  assert.ok(tablet.includes('ipad') && tablet.includes('8:35'), 'an end of its own is said');
  assert.ok(tablet.includes('14') && readings.includes('3'));

  // Two devices that agree with the stop add no times to it.
  const same = await open({ ...stop, reports: [{ kind: 'visit', device: 0, arrival, departure }, { kind: 'stay', device: 1, first: arrival, last: departure, count: 14 }] });
  assert.ok(!same.held.slice(0, 2).some((line) => line.includes(at(arrival)) || line.includes(at(departure))), String(same.held));
  // One device alone is named when the day has others.
  assert.ok((await open({ ...stop, device: 1, reports: undefined })).shown.includes('ipad'));

  const week = { start: '20260927', previous: '20260920', next: '20261004', days: [
    { day: '20261002', readings: 3, devices: ['iphone', 'ipad', 'watch'], items: [stop] },
  ] };
  const weekPage = await run({ pathname: '/app/map/week/20261002', responses: { '/app/map/api/week/20261002': week } });
  assert.ok(weekPage.elements['map-view-root'].innerHTML.includes('>iphone and ipad<'));
});

test('a stop says how long it went on, whatever its clocks did in between', async () => {
  // The journal keeps UTC-7.
  const journalClock = { zone: () => 'Etc/GMT+7', parts: (instant) => {
    const [hour, minute] = new Date(new Date(instant).getTime() - 7 * 3600 * 1000).toISOString().slice(11, 16).split(':');
    return { hour, minute };
  } };
  const at = (utc, offset = -7) => {
    const local = new Date(Date.parse(utc) + offset * 3600 * 1000).toISOString();
    return { utc, clock: local.slice(11, 16), day: local.slice(0, 10).replaceAll('-', '') };
  };
  const visit = (arrival, departure, extra) => ({ kind: 'visit', device: 0, area: { label: 'near Denver, Colorado' },
    arrival, departure, point: [39.75, -105.0, 40], segments: day.entries[0].segments, ...extra });
  const devices = [day.devices[0], { phrase: 'a photo', word: 'photo', word_key: 'photo', platform: 'photo', readings: 0, visits: 1 }];
  const cases = [
    ['by the minutes shown, not the seconds', visit(at('2026-10-02T18:01:50Z'), at('2026-10-02T18:47:10Z')), 46],
    ['a worked-out stay', { ...visit(), kind: 'stay', first: at('2026-10-02T15:30:00Z'), last: at('2026-10-02T16:01:00Z'), count: 18 }, 31],
    ['past midnight', visit(at('2026-10-02T01:14:00Z'), at('2026-10-02T14:44:00Z')), 13 * 60 + 30],
    ['into another zone', visit(at('2026-10-02T16:00:00Z'), at('2026-10-02T17:15:00Z', -5)), 75],
    ['one end', visit(at('2026-10-02T18:00:00Z'), null), null],
    ['the other end', visit(null, at('2026-10-02T18:00:00Z')), null],
    ['no end', visit(null, null), null],
    ['a photo', visit(at('2026-10-02T18:00:00Z'), at('2026-10-02T18:00:00Z'), { device: 1 }), null],
    ['readings', { ...readingsAt('12:00', 4, '12:40') }, null],
  ];
  for (const [name, entry, minutes] of cases) {
    const { elements, page } = await run({ pathname: '/app/map/20261002', journalClock, responses: {
      '/app/map/api/day/20261002': { ...day, devices, entries: [entry] },
    } });
    const said = elements['map-view-root'].querySelector('.map-row-lasted');
    assert.strictEqual(said && said.textContent, minutes && page.JournalFormat.duration(minutes * 60), name);
  }
});

test('a stop off the map says so, a photo says it is one, and a record to look into keeps its link in sight', async () => {
  const devices = [day.devices[0], { phrase: 'a photo', word: 'photo', word_key: 'photo', platform: 'photo', readings: 0, visits: 1 }];
  const taken = time('12:00');
  const entries = [stayDay.entries[1], { ...stayDay.entries[1], device: 1, on_map: true, place_ref: null, arrival: taken, departure: taken }, day.entries[3]];
  const { elements, page } = await run({ pathname: '/app/map/20261002', responses: { '/app/map/api/day/20261002': { ...day, devices, entries } } });
  const words = (id) => page.JournalI18n.render(`journal.window.map.window.explanation.${id}`);
  const [hidden, photo, unreadable] = elements['map-view-root'].querySelectorAll('[data-map-entry]');
  assert.ok(shownText(hidden).includes(words('hidden.from.the.map')) && !hidden.querySelector('[data-map-show]'));
  assert.ok(shownText(photo).includes(words('from.a.photo')) && photo.querySelector('[data-map-show]'));
  assert.ok(!shownText(photo).includes(words('hidden.from.the.map')));
  assert.ok(unreadable.querySelector('.map-link') && !unreadable.querySelector('.map-link').closest('details'));
});

test("photos from two libraries share one card, and a day's other devices keep theirs", async () => {
  const photo = (visits) => ({ phrase: 'a photo', word: 'photo', word_key: 'photo', platform: 'photo', readings: 0, visits });
  const { elements, page } = await run({ pathname: '/app/map/20261002', responses: {
    '/app/map/api/day/20261002': { ...day, devices: [photo(1), day.devices[0], photo(4)] },
  } });
  const heads = [...elements['map-view-root'].querySelectorAll('.map-device-head')].map(shownText);
  assert.strictEqual(heads.length, 2);
  const count = (n) => page.JournalI18n.render('journal.window.map.device.from.photo', [['quantity', page.JournalI18n.cardinalQuantity(n)]]);
  assert.ok(heads[0].includes(count(5)) && heads[0].includes('5'), heads[0]);
  assert.ok(!heads[1].includes(count(5)) && !heads[1].includes(count(1)), heads[1]);
});

test('with reduced motion the map changes size at once, so a quick second press counts', async () => {
  const zooms = async (lessMotion) => (await run({ pathname: '/app/map/20261002', withLeaflet: true, lessMotion, responses: {
    '/app/map/api/day/20261002': stayDay,
  } })).calls.options.zoomAnimation;
  assert.deepStrictEqual([await zooms(true), await zooms(false)], [false, true]);
});

test('a stop that rests on many entries keeps their links behind one more line', async () => {
  const segments = (count) => Array.from({ length: count }, (_, index) => readingsAt(clockAt(index * 5)).segments[0]);
  const links = async (count) => {
    const { elements } = await run({ pathname: '/app/map/20261002', responses: {
      '/app/map/api/day/20261002': { ...day, entries: [{ ...stayDay.entries[0], segments: segments(count) }] },
    } });
    const list = elements['map-view-root'].querySelector('.map-pieces');
    assert.strictEqual(list.querySelectorAll('a').length, count);
    return list.hasAttribute('open');
  };
  assert.deepStrictEqual([await links(3), await links(150)], [true, false]);
});

test('a town is named where there is room, the ones nearest the day first, wherever the map is moved', async () => {
  // Most people first, as the journal sends them.
  const towns = [['Alderbrook', 39.95, -105.4], ['Birchfield', 39.76, -105.02], ['Cedar Hollow', 39.77, -105.06], ['Dunmore', 39.6, -104.7],
    ['Elmstead', 39.74, -105.1], ['Fernley Cross', 39.7, -105.0], ['Gorsewood', 39.72, -104.93], ['Hartwell', 39.752, -105.004]]
    .map(([name, lat, lon]) => ({ name, lat, lon, population: 1 }));
  const entries = [{ ...stayDay.entries[0], point: [39.75, -105.0, 30] }];
  const { calls } = await run({ pathname: '/app/map/20261002', withLeaflet: true, responses: {
    '/app/map/api/day/20261002': { ...day, entries, map: { ...day.map, bounds: [-105.4, 39.6, -104.7, 39.95], towns } },
  } });
  const { x: width, y: height } = calls.size;
  const taken = [[0, 0, 72, 112], [width - 160, height - 54, width, height]];
  const meet = (a, b) => a[0] < b[2] && a[2] > b[0] && a[1] < b[3] && a[3] > b[1];
  const check = (where) => {
    const boxes = calls.towns().filter((town) => town.name).map((town) => town.box);
    boxes.forEach((box, index) => {
      assert.ok(box[0] >= 0 && box[1] >= 0 && box[2] <= width && box[3] <= height, `${where}: a name past the edge`);
      assert.ok([...taken, ...boxes.slice(index + 1)].every((other) => !meet(box, other)), `${where}: a name on another or on a control`);
    });
    assert.strictEqual(calls.towns().length, towns.length, `${where}: every town keeps its dot`);
    return calls.names();
  };
  const first = check('as drawn');
  assert.ok(first.includes('Hartwell') && !first.includes('Birchfield'), `the nearest is named: ${first}`);
  calls.move({ lat: 39.755, lon: -105.01, scale: 6000 });
  const near = check('closer');
  assert.ok(near.includes('Hartwell') && near.includes('Birchfield'), `with room, both: ${near}`);
  // The nearest town under the zoom buttons, then against the right edge.
  calls.move({ lat: 39.752 - 0.09, lon: -105.004 + 0.15, scale: 1000 });
  assert.ok(!check('under the buttons').includes('Hartwell'));
  calls.move({ lat: 39.752, lon: -105.004 - 0.17, scale: 1000 });
  check('at the edge');
  assert.strictEqual(calls.towns().find((town) => town.name === 'Hartwell').side, 'left');
  for (let step = 0; step < 60; step += 1) {
    calls.move({ lat: 39.6 + (step % 7) * 0.05, lon: -105.4 + (step % 11) * 0.07, scale: 150 * 2 ** (step % 8) });
    check(`step ${step}`);
  }
});

test('the one town near a day with nothing else to go by is named, whichever way it lies', async () => {
  for (const [north, east] of [[1, 1], [1, -1], [-1, 1], [-1, -1], [0, 1], [0, -1], [1, 0], [-1, 0]]) {
    const { calls } = await run({ pathname: '/app/map/20261002', withLeaflet: true, responses: {
      '/app/map/api/day/20261002': { ...day, entries: [{ ...stayDay.entries[0], point: [39.75, -105.0, 30] }],
        map: { ...day.map, countries: [], regions: [], bounds: [-105.001, 39.749, -104.999, 39.751],
          towns: [{ name: 'Cedar Hollow', lat: 39.75 + north * 0.04, lon: -105.0 + east * 0.06, population: 1 }] } },
    } });
    assert.deepStrictEqual(calls.names(), ['Cedar Hollow'], `${north}, ${east}`);
  }
});

test('a link from transcripts brings only a unique matching record into view', async () => {
  async function opened(hash, entries = day.entries) {
    const { elements } = await run({ pathname: '/app/map/20261002', hash, responses: {
      '/app/map/api/day/20261002': { ...day, entries },
    } });
    const rows = elements['map-view-root'].querySelectorAll('[data-map-entry]');
    return rows.filter(row => row.hasAttribute('data-active') && row.scrolled).map(row => row.getAttribute('data-map-entry'));
  }
  const target = '#stream=s&segment=090500_300';
  assert.deepStrictEqual(await opened(target), ['1']);
  assert.deepStrictEqual(await opened('#stream=s&segment=074500_300'), ['0']);
  assert.deepStrictEqual(await opened('#stream=other&segment=090500_300'), []);
  assert.deepStrictEqual(await opened(target, [...day.entries, day.entries[1]]), []);
  assert.deepStrictEqual(await opened(''), []);
  const { elements } = await run({ pathname: '/app/map/20261002', hash: target, arrival: 'pop',
    responses: { '/app/map/api/day/20261002': day } });
  const restored = elements['map-view-root'].querySelector('[data-active]');
  assert.strictEqual(restored.getAttribute('data-map-entry'), '1');
  assert.ok(!restored.scrolled, 'Back keeps the saved scroll position');

  // Same-view day updates leave the initial arrival mode at push.
  const view = await run({ pathname: '/app/map/20261002', hash: target, responses: {
    '/app/map/api/day/20261002': day, '/app/map/api/day/20261003': { ...day, day: '20261003' },
  } });
  view.page.location.hash = '';
  await view.step('20261003');
  view.page.location.hash = target;
  await view.step(day.day);
  await flush();
  const returned = view.elements['map-view-root'].querySelector('[data-active]');
  assert.strictEqual(returned.getAttribute('data-map-entry'), '1');
  assert.ok(!returned.scrolled, 'a day step back keeps the saved position too');
});

test('overnight records, visit details and device summaries date both endpoints', async () => {
  const arrival = { ...day.entries[0].arrival, utc: '2026-10-01T18:14:00Z' };
  const departure = { ...day.entries[0].departure, utc: '2026-10-02T07:44:00Z' };
  const visit = { ...day.entries[0], arrival, departure };
  const data = { ...day, devices: [{ ...day.devices[0], first: arrival, last: departure }], entries: [visit] };
  const { workspace, elements } = await run({ pathname: '/app/map/20261002', responses: { '/app/map/api/day/20261002': data } });
  const device = elements['map-view-root'].querySelector('.map-device-count').innerHTML;
  for (const text of [workspace.entryTime(visit, day.day), workspace.entryMeta(visit, data, { kind: 'visit' }), device]) {
    assert.ok(text.includes(workspace.moment(arrival, null)), text);
    assert.ok(text.includes(workspace.moment(departure, null)), text);
  }
  assert.ok(!workspace.entryTime({ ...visit, arrival: null }, day.day).includes(workspace.moment(departure, null)));

  // With one end known, a time and a date are worded apart in any language.
  for (const lang of ['en', 'de']) {
    const page = await run({ pathname: '/app/map/20261002', lang, responses: { '/app/map/api/day/20261002': data } });
    const { entryTime, moment } = page.workspace;
    const text = (id, slot, time, on = day.day) => page.page.JournalI18n.render(`journal.window.map.time.${id}`, [[slot, moment(time, on)]]);
    assert.strictEqual(entryTime({ ...visit, departure: null }, day.day), text('since.day', 'start', arrival), lang);
    assert.strictEqual(entryTime({ ...visit, arrival: null }, day.day), text('until', 'end', departure), lang);
    assert.strictEqual(entryTime({ ...visit, departure: null }, arrival.day), text('since', 'start', arrival, arrival.day), lang);
  }
});

test('a visit with no known ends shows neither end', async () => {
  const { workspace, elements } = await run({ pathname: '/app/map/20261002', responses: { '/app/map/api/day/20261002': day } });
  const markup = elements['map-view-root'].innerHTML;
  assert.ok(markup.includes('<span class="map-row-time"></span>'), 'both ends unknown leave time empty');
  assert.ok(!markup.includes('…–'), 'no ellipsis placeholder');
  assert.ok(markup.includes(workspace.moment(day.entries[0].arrival, day.day)), 'an arrival on the day before carries its day');
  assert.ok(workspace.moment(day.entries[0].arrival, day.day).startsWith('Oct 1 '), 'arrival includes prior day');
});

test('a time read on another clock carries its offset, once per range', async () => {
  // The journal keeps UTC-5; one device still reads UTC-7.
  const journalClock = {
    zone: () => 'Etc/GMT+5',
    parts: (instant) => {
      const shifted = new Date(new Date(instant).getTime() - 5 * 3600 * 1000);
      return { hour: String(shifted.getUTCHours()).padStart(2, '0'), minute: String(shifted.getUTCMinutes()).padStart(2, '0') };
    },
  };
  const at = (utc, clock) => ({ utc, clock, day: '20261002' });
  const zoned = {
    ...day,
    entries: [
      { kind: 'readings', device: 0, area: { label: 'near Denver, Colorado' }, precision: 'precise',
        first: at('2026-10-02T15:01:00Z', '10:01'), last: at('2026-10-02T15:17:00Z', '10:17'), count: 2,
        points: [[39.75, -105.22, 10], [39.76, -105.22, 10]], segments: [] },
      { kind: 'readings', device: 0, area: { label: 'near Denver, Colorado' }, precision: 'precise',
        first: at('2026-10-02T15:13:00Z', '08:13'), last: at('2026-10-02T15:20:00Z', '08:20'), count: 2,
        points: [[39.75, -105.22, 10], [39.76, -105.22, 10]], segments: [] },
    ],
  };
  const { workspace, elements } = await run({ pathname: '/app/map/20261002', responses: { '/app/map/api/day/20261002': zoned }, journalClock });
  const markup = elements['map-view-root'].innerHTML;
  const localRange = workspace.entryTime(zoned.entries[0], '20261002');
  const otherRange = workspace.entryTime(zoned.entries[1], '20261002');
  assert.ok(localRange.length > 0 && localRange.includes('–\u200b'), localRange);
  assert.ok(markup.includes(localRange) && !localRange.includes('UTC'), 'the journal\'s own clock carries no offset');
  assert.strictEqual((otherRange.match(/UTC\u22127/g) || []).length, 1, 'another clock names its offset once, at the end');
  assert.ok(otherRange.endsWith('UTC\u22127'), otherRange);
  assert.ok(markup.replaceAll('\u00a0', ' ').includes(otherRange.replaceAll('\u00a0', ' ')), 'other-clock range renders in markup');
  assert.ok(!markup.includes('UTC\u22125'), 'the journal clock is never named');
});

test('the week distinguishes a photo one day ahead from the same clock time in the journal', async () => {
  const journalClock = { zone: () => 'Pacific/Pago_Pago', today: () => '20261001',
    parts: () => ({ year: 2026, month: '10', day: '01', hour: '01', minute: '30' }) };
  const taken = { utc: '2026-10-01T12:30:45Z', day: '20261002', clock: '01:30' };
  const photo = { kind: 'visit', device: 0, arrival: taken, departure: taken, photos: [taken], segments: [] };
  const week = { start: '20260927', days: [{ day: '20261001', devices: ['photo'], items: [photo] }] };
  const { elements } = await run({ pathname: '/app/map/week/20261001', journalClock,
    responses: { '/app/map/api/week/20261001': week } });
  const text = elements['map-view-root'].querySelector('li').textContent;
  assert.ok(text.includes('UTC+13'), text);
  const bar = elements['map-view-root'].querySelector('.map-strip span');
  assert.ok(bar.getAttribute('style').includes('left:6.25%'), 'the photo is 90 minutes into the journal day');
});

test('names are escaped, never markup', async () => {
  const { elements } = await run({ pathname: '/app/map/20261002', responses: { '/app/map/api/day/20261002': day } });
  elements['map-view-root'].querySelector('.map-fold-line').click();
  const markup = elements['map-view-root'].innerHTML;
  assert.ok(!markup.includes('<b>Golden</b>'));
  assert.ok(markup.includes('&lt;b&gt;Golden&lt;/b&gt;'));
});

test('the map draws every record, a precise run as one dot, and never a line between readings', async () => {
  const { calls } = await run({ pathname: '/app/map/20261002', responses: { '/app/map/api/day/20261002': day }, withLeaflet: true });
  const boundaryLines = day.map.regions.reduce((sum, region) => sum + region.lines.length, 0);
  assert.strictEqual(calls.polyline.length, boundaryLines, 'only borders are lines');
  const recordPoints = day.entries.reduce((sum, entry) => sum + (entry.kind === 'readings'
    ? (entry.precision === 'precise' ? 1 : entry.points.length)
    : entry.kind === 'visit' ? 1 : 0), 0);
  const townPoints = day.map.towns.length;
  assert.strictEqual(calls.circleMarker.length, recordPoints + townPoints);
  assert.strictEqual(calls.fitBounds, 1);
  assert.deepStrictEqual(calls.names(), ['Denver'], 'town labels are set as text');
});

test('a day without location offers the nearest days that have it', async () => {
  const empty = { day: '20261002', devices: [], entries: [], map: null, journal_has_location: true, nearby: { previous: '20261001', next: null } };
  const { elements } = await run({ pathname: '/app/map/20261002', responses: { '/app/map/api/day/20261002': empty } });
  assert.ok(elements['map-state-gate'].innerHTML.includes('<empty>'));
  assert.strictEqual(elements['map-view-root'].hidden, true);
});

test('a jump from an empty day identifies its year across years and outside the current year', async () => {
  for (const [day, next, withYear] of [
    ['20221002', '20261003', true], ['20221002', '20221003', true], ['20261002', '20261003', false],
  ]) {
    const empty = { day, devices: [], entries: [], map: null, journal_has_location: true, nearby: { next } };
    const { elements } = await run({ pathname: '/app/map/' + day, journalClock: { today: () => '20261201' },
      responses: { ['/app/map/api/day/' + day]: empty } });
    const link = elements['map-state-gate'].querySelector('a');
    assert.strictEqual(link.getAttribute('href'), '/app/map/' + next);
    assert.strictEqual(link.textContent.includes(next.slice(0, 4)), withYear);
  }
});

test('a day, week and month that could not be read say so and never say there is no location', async () => {
  const sentence = "your journal couldn't read part of this day's location.";
  const text = (page) => page.elements['map-view-root'].innerHTML.replaceAll('&#39;', "'").replaceAll('\u2019', "'");
  const bare = { day: '20261002', devices: [], entries: [], map: null, journal_has_location: true, nearby: { previous: null, next: null } };
  const open = (data) => run({ pathname: '/app/map/20261002', responses: { '/app/map/api/day/20261002': data } });
  const nothingRead = await open({ ...bare, unread: true });
  assert.ok(text(nothingRead).includes(sentence), text(nothingRead));
  assert.ok(!nothingRead.elements['map-state-gate'].innerHTML.includes('<empty>'));
  const partRead = await open({ ...day, unread: true });
  const whole = await open(day);
  assert.ok(!text(whole).includes(sentence), 'a day read whole says nothing');
  assert.ok(text(partRead).includes(sentence));
  const rows = (page) => page.elements['map-view-root'].querySelectorAll('li').length;
  assert.ok(rows(whole) > 0 && rows(partRead) === rows(whole), 'what was read is still listed');

  const week = (days) => run({ pathname: '/app/map/week/20260929', responses: { '/app/map/api/week/20260929': {
    start: '20260927', previous: '20260920', next: '20261004', days } } });
  const none = { readings: 0, devices: [], items: [] };
  const unreadWeek = text(await week([{ ...none, day: '20260928', unread: true }]));
  assert.ok(unreadWeek.includes(sentence) && !unreadWeek.includes('no location kept'), unreadWeek);
  const mixed = text(await week([{ ...none, day: '20260928', unread: true }, { ...none, day: '20260929' }]));
  assert.strictEqual(mixed.split(sentence).length, 2, 'only the unread day says so');
  assert.ok(mixed.includes('no location kept'));

  const month = async (days) => (await run({ pathname: '/app/map/month/202610', responses: { '/app/map/api/month/202610': makeMonth(days) } }));
  const unreadMonth = await month({ '20261002': { has_location: false, items: [], devices: [], unread: true } });
  assert.ok(!text(unreadMonth).includes('data-map-month-empty'), text(unreadMonth));
  const monthRoot = unreadMonth.elements['map-view-root'];
  monthRoot.querySelector('[data-map-month-cal] [data-day="20261002"]').click();
  const detail = monthRoot.querySelector('[data-map-month-detail]').innerHTML.replaceAll('&#39;', "'");
  assert.ok(detail.includes(sentence) && !detail.includes('location kept for this day'), detail);
  const model = unreadMonth.workspace.monthModel(makeMonth({ '20261002': { has_location: false, items: [], devices: [], unread: true } }));
  const states = model.days.filter((d) => ['20261001', '20261002'].includes(d.day)).map((d) => [d.state, !!d.unreadable]);
  assert.strictEqual(states[0][0], 'no-location');
  assert.ok(states[1][0] !== 'no-location' && states[1][1], JSON.stringify(states));
});

test('the bare app opens the latest day with location, or says there is none', async () => {
  const opened = { ...day, day: '20261005' };
  const withDays = await run({
    pathname: '/app/map/',
    responses: {
      '/app/map/api/index': { coverage: { start: '20260702', end: '20261005' }, months: {} },
      '/app/map/api/day/20261005': opened,
    },
  });
  assert.deepStrictEqual(withDays.replaced, ['/app/map/20261005']);
  assert.deepStrictEqual(withDays.hard, []);
  assert.ok(withDays.elements['map-view-root'].innerHTML.includes('the day, in order'));
  const none = await run({ pathname: '/app/map/', responses: { '/app/map/api/index': { coverage: null, months: {} } } });
  assert.deepStrictEqual(none.replaced, []);
  assert.deepStrictEqual(none.hard, []);
  assert.ok(none.elements['map-state-gate'].innerHTML.includes('<empty>'));
  assert.ok('data-map-empty' in none.elements['map-shell'].attributes);
});

const named = {
  ...day,
  entries: [
    { kind: 'visit', device: 0,
      area: { label: 'in Lower Downtown, Denver', town: 'Denver', town_km: 2, within: { neighbourhood: 'Lower Downtown', locality: 'Denver' } },
      place: { margin_m: 40,
        at: { name: 'Union Station', layer: 'building', class: 'train_station', inside: 'Wynkoop Plaza', outline: [[[39.75, -105.0], [39.76, -105.0], [39.76, -104.99]]] },
        near: [{ name: 'Pigtrain <Coffee>', category: 'coffee shop', distance_m: 31 }] },
      arrival: time('08:58'), departure: time('12:06'), point: [39.7527, -105.0003, 40],
      segments: [{ url: '/app/memories/20261002?stream=s#085500_300', segment: '085500_300' }] },
    { kind: 'visit', device: 0, area: { label: 'near Denver, Colorado', town: 'Denver', town_km: 2.1 },
      place: { margin_m: 25, at: null, near: [{ name: 'Blue Bottle', category: 'coffee shop', distance_m: 12 }, { name: 'Tattered Cover', category: '', distance_m: 20 }] },
      arrival: time('13:00'), departure: null, point: [39.75, -104.99, 10],
      segments: [{ url: '/app/memories/20261002?stream=s#130000_300', segment: '130000_300' }] },
  ],
  accuracy: { offered: { version: 'v1', size_bytes: 1.4e9, files: ['venues.slpk', 'containment.slpk'] },
    installed: { version: 'v1', size_bytes: 1.4e9, venues: true, containment: true }, current: true,
    attributions: ['Places from Overture Maps Foundation'], job: { state: 'idle' } },
};

test('a stop named by the download says at and near, and why', async () => {
  const { elements, calls } = await run({ pathname: '/app/map/20261002', responses: { '/app/map/api/day/20261002': named }, withLeaflet: true });
  const markup = elements['map-view-root'].innerHTML;
  assert.ok(markup.includes('<p class="map-row-title">at Union Station</p>'));
  assert.ok(markup.includes('in Wynkoop Plaza · in Lower Downtown, Denver'));
  assert.ok(markup.includes('near Pigtrain &lt;Coffee&gt;'), 'venue names are escaped');
  assert.ok(markup.includes('your device placed you within 40 m, and all of that is inside Union Station.'));
  assert.ok(markup.includes('Pigtrain &lt;Coffee&gt; (coffee shop) is 31 m away; your device placed you within 40 m.'));
  assert.ok(markup.includes('<p class="map-row-title">near Blue Bottle and Tattered Cover</p>'));
  assert.ok(markup.includes('Tattered Cover is 20 m away'), 'no empty category');
  assert.strictEqual(calls.polygon.length, 1, 'the outline it was inside is drawn');
  assert.ok(markup.includes('Overture Maps'), 'the download is credited');
});

test('distances are in miles and feet where the browser is set to a place that uses them', async () => {
  const words = async (browser) => {
    const { elements } = await run({ pathname: '/app/map/20261002', browser, responses: { '/app/map/api/day/20261002': named }, withLeaflet: true });
    return elements['map-view-root'].innerHTML;
  };
  for (const browser of ['en-US', 'en-GB']) {
    const markup = await words(browser);
    assert.ok(markup.includes('Tattered Cover is 66 ft away; your device placed you within 82 ft.'), browser);
    assert.ok(!/\d (?:m|km)\b/.test(markup), browser);
  }
  assert.ok((await words('en-CA')).includes('Tattered Cover is 20 m away; your device placed you within 25 m.'));
});

test('a stop near places with long names has a short heading, and every name in its details', async () => {
  const names = ['The Long Hall of the Old Reading Rooms (second floor, east side)', 'The Assembly Rooms and Winter Garden', 'Blue Bottle'];
  const entry = { ...named.entries[1], place: { margin_m: 25, at: null, near: names.map((name) => ({ name, category: '', distance_m: 12 })) } };
  const { elements } = await run({ pathname: '/app/map/20261002', responses: { '/app/map/api/day/20261002': { ...named, entries: [entry] } }, withLeaflet: true });
  const view = elements['map-view-root'];
  const title = view.querySelector('.map-row-title').textContent;
  assert.ok(title.includes('The Long Hall of the Old Reading Rooms') && !title.includes('second floor') && !title.includes('Winter Garden'), title);
  names.forEach((name) => assert.ok(view.innerHTML.includes(name), name));
});

test('a visit placed by a stay another device made is worded as readings', async () => {
  const entries = named.entries.map((entry) => (entry.kind === 'visit' ? { ...entry, placed_by: 'stay' } : entry));
  const { elements } = await run({ pathname: '/app/map/20261002', responses: { '/app/map/api/day/20261002': { ...named, entries } }, withLeaflet: true });
  const markup = elements['map-view-root'].innerHTML;
  assert.ok(markup.includes('inside Union Station.'));
  assert.ok(!markup.includes('your device placed you'));
});

test('a report says its device left on a later day', async () => {
  const [visit] = named.entries;
  const report = { kind: 'visit', device: 0, arrival: visit.arrival, departure: null };
  const left = { ...visit.departure, day: '20261004', clock: '07:00' };
  const show = async (first) => {
    const entry = { ...visit, departure: left, reports: [first, { kind: 'stay', device: 0, first: visit.arrival, last: visit.departure, count: 9 }] };
    const { elements } = await run({ pathname: '/app/map/20261002', responses: { '/app/map/api/day/20261002': { ...named, entries: [entry] } }, withLeaflet: true });
    return elements['map-view-root'].innerHTML;
  };
  assert.ok((await show(report)).includes('no departure reported'));
  assert.ok(!(await show({ ...report, left })).includes('no departure reported'));
});

test('the accuracy card offers, follows and removes the download', async () => {
  const card = (accuracy) => {
    const context = { ...day, accuracy };
    return run({ pathname: '/app/map/20261002', responses: { '/app/map/api/day/20261002': context } })
      .then(({ elements }) => elements['map-view-root'].innerHTML);
  };
  const offered = { version: 'v1', size_bytes: 1.4e9, files: ['venues.slpk'] };
  const fresh = await card({ offered, installed: null, current: false, attributions: [], job: { state: 'idle' } });
  assert.ok(fresh.includes('data-accuracy="download">download 1.4 GB</button>'));
  assert.ok(!fresh.includes('building, park or campus'), 'no outlines promised without the outline file');
  const running = await card({ offered, installed: null, current: false, attributions: [], job: { state: 'downloading', received: 4.12e8, total: 1.4e9 } });
  assert.ok(running.includes('downloading location accuracy: 412 MB of 1.4 GB'));
  const refreshing = await card({ offered, installed: { version: 'old', size_bytes: 1.4e9, venues: true }, current: false, attributions: [], job: { state: 'downloading', source: 'automatic', received: 0, total: 1.4e9 } });
  assert.ok(refreshing.includes('data-accuracy="remove">remove location accuracy</button>'));
  const done = await card({ offered, installed: { version: 'v1', size_bytes: 1.4e9, venues: true, containment: false }, current: true, attributions: [], job: { state: 'idle' } });
  assert.ok(done.includes('data-accuracy="remove">remove location accuracy</button>'));
  const full = await card({ offered: null, installed: null, current: false, attributions: [], job: { state: 'idle' } });
  assert.ok(!full.includes('aria-label="location accuracy"'), 'nothing to offer shows no card');
  const failed = await card({ offered, installed: null, current: false, attributions: [], job: { state: 'failed', reason_code: 'not_enough_space' } });
  assert.ok(failed.includes("there isn&#39;t enough free space"));
});

test('a day stays on the page until the next is read, and when the step is given up or fails', async () => {
  let release;
  const responses = { '/app/map/api/day/20261002': day };
  const { elements, step, ctx, page } = await run({ pathname: '/app/map/20261002', responses });
  const drawn = () => elements['map-view-root'].innerHTML;
  const shown = drawn();
  assert.ok(shown.includes('near Denver, Colorado'));
  const stays = () => {
    assert.strictEqual(drawn(), shown);
    assert.strictEqual(elements['map-view-root'].hidden, false);
    assert.strictEqual(page.location.pathname, '/app/map/20261002');
  };
  assert.strictEqual(await step('20261003'), 'failed');
  stays();

  const hold = () => { responses['/app/map/api/day/20261003'] = new Promise((resolve) => { release = resolve; }); };
  hold();
  const given = step('20261003');
  await flush();
  stays();
  ctx.cancelMove();
  release({ ...day, day: '20261003', entries: [] });
  assert.strictEqual(await given, 'cancelled');
  await flush();
  stays();

  hold();
  const taken = step('20261003');
  release({ ...day, day: '20261003', entries: [day.entries[1]] });
  assert.strictEqual(await taken, 'committed');
  await flush();
  assert.notStrictEqual(drawn(), shown);
  assert.strictEqual(page.location.pathname, '/app/map/20261003');
});

test('a download is followed past a read with no answer, and its names replace the day in one go', async () => {
  const offered = { version: 'v1', size_bytes: 1.4e9, files: ['venues.slpk'] };
  const at = (job, installed = null) => ({ offered, installed, current: Boolean(installed), attributions: [], job });
  const responses = { '/app/map/api/day/20261002': { ...day, accuracy: at({ state: 'downloading', received: 1e8, total: 1.4e9 }) } };
  const { elements, ctx } = await run({ pathname: '/app/map/20261002', responses });
  const drawn = () => elements['map-view-root'].innerHTML;
  const poll = async () => {
    await Promise.all([...ctx.polls].map((fn) => fn()));
    await flush();
  };
  assert.strictEqual(ctx.polls.size, 1);
  await poll();
  assert.strictEqual(ctx.polls.size, 1, 'a read with no answer does not end it');

  responses['/app/map/api/accuracy'] = at({ state: 'idle' }, { version: 'v1', size_bytes: 1.4e9, venues: true, containment: false });
  let release;
  responses['/app/map/api/day/20261002'] = new Promise((resolve) => { release = resolve; });
  await poll();
  assert.strictEqual(ctx.polls.size, 0);
  assert.ok(drawn().includes('near Denver, Colorado'), 'the day stays while it is read again');
  release({ ...day, entries: [{ ...day.entries[1], area: { label: 'near Boulder, Colorado' } }] });
  await flush();
  await flush();
  assert.ok(drawn().includes('near Boulder, Colorado'));
});

const stayDay = {
  ...day,
  entries: [
    { kind: 'stay', device: 0, count: 18, first: time('08:30'), last: time('09:01'), point: [39.75, -105.0, 30],
      area: { label: 'near Denver, Colorado', town: 'Denver', town_km: 2 },
      place: { margin_m: 30, at: null, near: [{ name: 'Pigtrain Coffee', category: 'coffee shop', distance_m: 12 }] },
      place_ref: { id: '0123456789ab', owner_name: 'the reading room', hidden: false },
      segments: [{ url: '/app/memories/20261002?stream=s#083000_300', segment: '083000_300' }] },
    { kind: 'visit', device: 0, area: { label: 'near Denver, Colorado' }, arrival: time('18:00'), departure: null,
      point: [39.74, -104.99, 20], place_ref: { id: 'abcdef012345', owner_name: null, hidden: true }, on_map: false,
      segments: [{ url: '/app/memories/20261002?stream=s#180000_300', segment: '180000_300' }] },
    { kind: 'readings', device: 0, area: { label: 'near Denver, Colorado' }, precision: 'approximate',
      first: time('19:00'), last: time('19:30'), count: 3,
      points: [[39.74, -104.99, 900], [39.741, -104.99, 900], [39.80, -104.95, 900]],
      map_points: [[39.80, -104.95, 900]],
      segments: [{ url: '/app/memories/20261002?stream=s#190000_300', segment: '190000_300' }] },
  ],
};

test('a worked-out stay says so, and a hidden place stays off the map', async () => {
  const { elements, calls } = await run({ pathname: '/app/map/20261002', responses: { '/app/map/api/day/20261002': stayDay }, withLeaflet: true });
  const markup = elements['map-view-root'].innerHTML;
  assert.ok(markup.includes('<p class="map-row-title">at the reading room</p>'), 'the owner name leads');
  assert.ok(markup.includes('a stay your journal worked out from readings from your iphone · 18 readings'));
  assert.ok(markup.includes('href="/app/map/place/0123456789ab"'));
  assert.ok(markup.includes(' · hidden<'), 'the hidden place is marked where its link shows');
  assert.ok(markup.includes('href="/app/map/week/20261002"'), 'the day links to its week');
  const townPoints = day.map.towns.length;
  assert.strictEqual(calls.circleMarker.length, 1 + 1 + townPoints, 'nothing near the hidden place is drawn');
  assert.ok(markup.includes('3 readings'), 'the list still counts every reading');
});

test('the week, places and a place page render from their own data', async () => {
  const week = { start: '20260927', previous: '20260920', next: '20261004', days: [
    { day: '20260928', readings: 0, devices: [], items: [] },
    { day: '20260929', readings: 3, devices: ['iphone'], items: [stayDay.entries[0]] },
  ] };
  const weekPage = await run({ pathname: '/app/map/week/20260929', journalClock: { today: () => '20261031' }, responses: { '/app/map/api/week/20260929': week } });
  const weekMarkup = weekPage.elements['map-view-root'].innerHTML;
  assert.ok(weekMarkup.includes('the week of Sunday, September 27'));
  assert.ok(weekMarkup.includes('no location kept'));
  assert.ok(weekMarkup.includes('data-kind="stay"'));
  assert.ok('data-map-page' in weekPage.elements['map-shell'].attributes, 'the day navigator is hidden');
  const place = { id: '0123456789ab', label: 'the reading room', owner_name: 'the reading room', name: 'the reading room',
    alias: 'home', hidden: false, area: { label: 'near Denver, Colorado' }, words: null, dates: 9, first: '20260929',
    last: '20261009', night_dates: 9, stays: [
      { day: '20261005', start: { day: '20261004', clock: '18:00' }, end: { day: '20261004', clock: '19:00' }, lasted: 3600, kind: 'reported' },
      { day: '20261007', start: { day: '20261007', clock: '21:00' }, end: { day: '20261008', clock: '07:00' }, lasted: 36000, kind: 'reported' },
      { day: '20261009', start: { day: '20261009', clock: '12:00' }, end: { day: '20261009', clock: '13:00' }, lasted: 3600, kind: 'worked' },
    ] };
  const places = await run({ pathname: '/app/map/places', responses: { '/app/map/api/places': { places: [place] } } });
  const placesMarkup = places.elements['map-view-root'].innerHTML;
  assert.ok(placesMarkup.includes('9 days · 9 nights · month 202609 to month 202610'), placesMarkup);
  const empty = await run({ pathname: '/app/map/places', responses: { '/app/map/api/places': { places: [] } } });
  assert.ok(empty.elements['map-view-root'].innerHTML.includes('no places yet.'));
  const page = await run({ pathname: '/app/map/place/0123456789ab', responses: { '/app/map/api/place/0123456789ab': place } });
  const pageMarkup = page.elements['map-view-root'].innerHTML;
  assert.ok(pageMarkup.includes('<option value="home" selected>home</option>'));
  assert.ok(pageMarkup.includes('<input type="checkbox" name="hidden">'), 'a place shown has its hide unchecked');
  const at = (dayKey, clock, shown) => page.workspace.moment({ day: dayKey, clock }, shown);
  const { duration } = page.page.JournalFormat;
  const rows = page.elements['map-view-root'].querySelectorAll('[data-place-stays-list] li')
    .map((row) => [row.querySelector('a').getAttribute('href'), spaced(row.querySelectorAll('span')[1].textContent)]);
  assert.deepStrictEqual(rows, [
    ['/app/map/20261009', spaced(`${at('20261009', '12:00', '20261009')} · ${duration(3600)} · a stay your journal worked out`)],
    ['/app/map/20261007', spaced(`${at('20261007', '21:00', '20261007')} · ${duration(36000)}`)],
    ['/app/map/20261005', spaced(`${at('20261004', '18:00', '20261005')} · ${duration(3600)}`)],
  ], 'each says when it began and how long it went on, under the first day that lists it, and a device needs no naming');
  assert.notStrictEqual(at('20261004', '18:00', '20261005'), at('20261005', '18:00', '20261005'), 'another day is named');
});

// Text with its no-break spaces as plain ones.
const spaced = (text) => text.replaceAll('\u00a0', ' ');

test('photos are counted in the stop they were taken in, and the rest at one spot share a row', async () => {
  const at = (clock) => ({ utc: `2026-10-02T${clock}:00Z`, clock, day: '20261002' });
  const visit = (device, from, to, photos) => ({ kind: 'visit', device, area: { label: 'near Denver, Colorado' },
    arrival: at(from), departure: at(to), point: [39.75, -105.0, 40], segments: [], ...(photos ? { photos: photos.map(at) } : {}) });
  const entries = [
    visit(0, '09:00', '11:00', ['09:10', '10:20']),
    visit(1, '12:00', '12:00', ['12:00', '12:40', '13:30']),
    visit(1, '15:00', '15:00', ['15:00']),
    visit(0, '16:00', '17:00'),
  ];
  const devices = [{ phrase: 'your iphone', word: 'iphone', platform: 'ios', readings: 0, visits: 2 },
    { phrase: 'a photo', word: 'photo', word_key: 'photo', platform: 'photo', readings: 0, visits: 6 }];
  const week = { start: '20260927', previous: '20260920', next: '20261004',
    days: [{ day: '20261002', readings: 0, devices: ['iphone', 'photo'], items: entries }] };
  const pages = {
    day: ['/app/map/20261002', '/app/map/api/day/20261002', { day: '20261002', journal_has_location: true, devices, entries, map: null }, '[data-map-entry]'],
    week: ['/app/map/week/20261002', '/app/map/api/week/20261002', week, '.map-week-items li'],
  };
  for (const [name, [pathname, url, answer, row]] of Object.entries(pages)) {
    const { elements, page, workspace } = await run({ pathname, responses: { [url]: answer } });
    const i18n = page.JournalI18n;
    const said = (count) => i18n.render('journal.window.map.count.photo', [['quantity', i18n.cardinalQuantity(count)], ['count', String(count)]]);
    const over = i18n.render('journal.window.map.count.photo.over', [['quantity', i18n.cardinalQuantity(3)], ['count', '3'], ['duration', page.JournalFormat.duration(90 * 60)]]);
    const one = i18n.render('journal.window.map.window.explanation.from.a.photo');
    const root = elements['map-view-root'];
    const rows = root.querySelectorAll(row).map((one) => spaced(shownText(one)));
    assert.strictEqual(rows.length, 4, name);
    assert.ok(rows[0].includes(said(2)), `${name}: ${rows[0]}`);
    assert.ok(rows[1].includes(over) && !rows[1].includes(one), `${name}: ${rows[1]}`);
    assert.ok(rows[1].includes(spaced(workspace.moment(at('12:00'), '20261002'))), `${name}: at the first one's time`);
    assert.ok(rows[2].includes(one), `${name}: ${rows[2]}`);
    assert.ok(![said(1), said(2), said(3), one].some((words) => rows[3].includes(words)), `${name}: ${rows[3]}`);
    if (name === 'week') assert.strictEqual(root.querySelectorAll('.map-strip [data-kind]').length, 6, 'the bar marks each photo');
  }
});

test('a place counts the photos taken there and never says how long they were a visit', async () => {
  const at = (day, clock) => ({ day, clock });
  const stay = (day, from, to, more) => ({ day, start: at(day, from), end: at(day, to), ...more });
  const place = { id: '0123456789ab', label: 'the reading room', hidden: false, area: null, words: null, dates: 3, night_dates: 0,
    first: '20251003', last: '20261003', stays: [
      stay('20261001', '09:00', '09:00', { kind: 'photo', lasted: 0, photos: 1 }),
      stay('20261002', '09:00', '10:30', { kind: 'photo', lasted: 5400, photos: 4 }),
      stay('20261003', '09:00', '11:00', { kind: 'reported', lasted: 7200, photos: 2 }),
    ] };
  const { elements, page, workspace } = await run({ pathname: '/app/map/place/0123456789ab', responses: { '/app/map/api/place/0123456789ab': place } });
  const i18n = page.JournalI18n;
  const { duration } = page.JournalFormat;
  const counted = (id, count, more = []) => i18n.render(id, [['quantity', i18n.cardinalQuantity(count)], ['count', String(count)], ...more]);
  const nine = spaced(workspace.moment(at('20261001', '09:00'), '20261001'));
  const rows = elements['map-view-root'].querySelectorAll('[data-place-stays-list] li').map((row) => spaced(row.querySelectorAll('span')[1].textContent));
  assert.deepStrictEqual(rows, [
    `${nine} · ${duration(7200)} · ${counted('journal.window.map.count.photo', 2)}`,
    `${nine} · ${counted('journal.window.map.count.photo.over', 4, [['duration', duration(5400)]])}`,
    `${nine} · ${i18n.render('journal.window.map.window.explanation.from.a.photo')}`,
  ]);
});

test('spots that share a name are one row, which opens to each and is open again on the way back', async () => {
  const spot = (id, label, near, extra) => ({ id, label, hidden: false, area: { label: 'near Denver, Colorado' }, dates: 2,
    words: near && { at: null, near: near.map((name) => ({ name })) }, first: '20260929', last: '20261001', night_dates: 0, ...extra });
  const places = [spot('0123456789aa', 'near the bakery', ['the bakery', 'the florist']), spot('0123456789ab', 'the reading room', null),
    spot('0123456789ac', 'near the bakery', ['the bakery'], { hidden: true })];
  const open = (place) => run({ pathname: '/app/map/places', place, responses: { '/app/map/api/places': { places } } });
  const page = await open(null);
  const view = page.elements['map-view-root'];
  const spots = view.querySelector('.map-spots');
  assert.strictEqual(view.querySelectorAll('.map-spots').length, 1, 'one spot is a row of its own');
  assert.ok(spots.querySelector('summary').textContent.includes('2 spots'));
  assert.deepStrictEqual(spots.querySelectorAll('a').map((link) => link.getAttribute('href')), ['/app/map/place/0123456789aa', '/app/map/place/0123456789ac']);
  assert.ok(spots.innerHTML.includes('near the bakery and the florist'));
  spots.open = true;
  const back = await open(leaves(page).state);
  assert.strictEqual(back.elements['map-view-root'].querySelector('.map-spots').open, true);
});

test('places and stays use the journal week, month and year across New Year', async () => {
  const place = { id: '0123456789ab', label: 'room', hidden: false, area: null, words: null, dates: 0, night_dates: 0, stays: [] };
  const open = async (route, answer) => (await run({
    pathname: '/app/map/' + route, responses: { ['/app/map/api/' + route]: answer },
    browserDate: class extends Date {
      constructor(...args) { super(...(args.length ? args : [2027, 0, 1])); }
    },
    journalClock: { today: () => '20261231' },
  })).elements['map-view-root'];
  for (const view of [await open('places', { places: [place] }), await open('place/' + place.id, place)]) {
    assert.ok(view.innerHTML.includes('/app/map/week/20261231'));
    assert.ok(view.innerHTML.includes('/app/map/month/202612'));
  }
  const stays = ['20251231', '20261231'].map(day => ({
    day, kind: 'reported', start: { day, clock: '14:00' }, end: { day, clock: '15:00' }, lasted: 3600,
  }));
  const view = await open('place/' + place.id, { ...place, dates: 2, first: '20251231', last: '20261231', stays });
  const days = view.querySelectorAll('[data-place-part="day"]');
  assert.strictEqual(days.length, 2);
  assert.ok(days[0].textContent.includes('31') && !days[0].textContent.includes('2026'), days[0].textContent);
  assert.ok(days[1].textContent.includes('2025'), days[1].textContent);
});

test('a place known in two years says the year at both ends', async () => {
  const place = { id: '0123456789ab', label: 'the reading room', hidden: false, area: null, words: null, dates: 3, night_dates: 0, stays: [] };
  const said = async (first, last) => (await run({
    pathname: '/app/map/places', responses: { '/app/map/api/places': { places: [{ ...place, first, last }] } },
    journalFormat: { month: (key, { withYear = false } = {}) => `${key}${withYear ? ' with its year' : ''}` },
  })).elements['map-view-root'].innerHTML;
  assert.ok((await said('20251230', '20260102')).includes('202512 with its year to 202601 with its year'));
  assert.ok((await said('20260130', '20260302')).includes('202601 to 202603'));
});

test('a place says its days, nights and months in one line, and how nights are counted once a page', async () => {
  const place = (id, extra) => ({ id, label: 'the reading room', hidden: false, area: null, words: null, dates: 3,
    first: '20260929', last: '20261009', night_dates: 2, stays: [], ...extra });
  const open = async (places, page = 'places') => {
    const url = page === 'places' ? 'places' : `place/${places[0].id}`;
    const { elements } = await run({
      pathname: `/app/map/${url}`,
      responses: { [`/app/map/api/${url}`]: page === 'places' ? { places } : places[0] },
      journalClock: { today: () => '20261009' },
      journalFormat: { segmentTimeOfDay: (segment) => `clock ${segment.slice(0, 4)}` },
    });
    return elements['map-view-root'].innerHTML;
  };
  const count = (markup, text) => markup.split(text).length - 1;
  const both = [place('0123456789ab', {}), place('0123456789ac', { last: '20261008' }),
    place('0123456789ad', { first: '20261001', last: '20261008', night_dates: 0 })];
  const list = await open(both);
  assert.ok(list.includes('3 days · 2 nights · month 202609 to today'));
  assert.ok(list.includes('3 days · 2 nights · month 202609 to month 202610'));
  assert.ok(list.includes('3 days · month 202610<'), 'one month is said once');
  assert.strictEqual(count(list, 'clock 2200'), 1, 'by the clock the owner keeps, once');
  assert.strictEqual(count(await open(both.slice(2)), 'clock 2200'), 0, 'no nights, nothing to explain');
  const one = await open(both, 'place');
  assert.ok(one.includes('3 days · 2 nights · month 202609 to today'));
  assert.strictEqual(count(one, 'clock 2200'), 1);

  const month = await run({
    pathname: '/app/map/month/202610',
    responses: { '/app/map/api/month/202610': makeMonth({ '20261001': { items: [] } }) },
    journalFormat: { segmentTimeOfDay: (segment) => `clock ${segment.slice(0, 4)}` },
  });
  assert.strictEqual(count(month.elements['map-view-root'].innerHTML, 'clock 2200'), 1);
});

test('a page has its heading and tabs before its content, and keeps them', async () => {
  const pages = [
    ['/app/map/month/202609', '/app/map/api/month/202609', 'September 2026', '/app/map/month/202608', '/app/map/month/202610',
      { ...makeMonth({ '20261001': { items: [] } }), month: '202609', previous: '202608', next: '202610' }],
    ['/app/map/week/20261002', '/app/map/api/week/20261002', 'the week of Sunday, September 27', '/app/map/week/20260920', '/app/map/week/20261004',
      { start: '20260927', previous: '20260920', next: '20261004', now: { day: '20261031', clock: '12:00' }, days: [] }],
    ['/app/map/places', '/app/map/api/places', 'places', null, null, { places: [] }],
  ];
  for (const [pathname, url, title, before, after, answer] of pages) {
    for (const fails of [false, true]) {
      let settle;
      const pending = new Promise((resolve, reject) => { settle = () => (fails ? reject(new Error('offline')) : resolve(answer)); });
      const { elements, document } = await run({ pathname, responses: { [url]: pending }, journalClock: { today: () => '20261031' } });
      const root = elements['map-view-root'];
      assert.strictEqual(root.hidden, false, pathname);
      assert.strictEqual(root.querySelector('h1').textContent, title);
      assert.ok(root.innerHTML.includes('<loading>'), pathname);
      const steps = root.querySelectorAll('.map-page-step a').map((link) => link.getAttribute('href'));
      assert.deepStrictEqual(steps, [before, after].filter(Boolean));
      const tab = root.querySelector('.map-page-nav a');
      const checkMonth = () => {
        if (pathname.includes('/week/')) {
          assert.ok(root.innerHTML.includes('href="/app/map/month/202610"'), 'month follows the requested day across Sunday');
        }
      };
      checkMonth();
      tab.focus();
      settle();
      await flush();
      await flush();
      assert.ok(!root.innerHTML.includes('<loading>'), pathname);
      assert.strictEqual(root.innerHTML.includes('<error>'), fails, pathname);
      assert.strictEqual(root.querySelector('.map-page-nav a'), tab, 'the tab pressed while it loads is the one still there');
      assert.strictEqual(document.activeElement, tab);
      checkMonth();
      assert.strictEqual(root.hidden, false);
    }
  }
});

test('a week and a month of days start on sunday', async () => {
  for (const [on, start, before, after] of [
    ['20261004', '20261004', '20260927', '20261011'], ['20261010', '20261004', '20260927', '20261011'],
    ['20270101', '20261227', '20261220', '20270103'],
  ]) {
    const { elements } = await run({ pathname: `/app/map/week/${on}`, journalClock: { today: () => '20270301' },
      responses: { [`/app/map/api/week/${on}`]: new Promise(() => {}) } });
    const title = elements['map-view-root'].querySelector('h1').textContent;
    assert.ok(title.includes(start.slice(0, 4)), title);
    assert.ok(title.includes(on.slice(0, 4)), title);
    const links = elements['map-view-root'].querySelectorAll('.map-page-head a').map((link) => link.getAttribute('href'));
    assert.deepStrictEqual(links.filter((href) => href.includes('/week/')), [before, after].map((day) => `/app/map/week/${day}`), on);
    assert.ok(links.includes(`/app/map/month/${on.slice(0, 6)}`), on);
  }
  const month = await run({ pathname: '/app/map/month/202610', responses: { '/app/map/api/month/202610': makeMonth({ '20261001': { items: [] } }) } });
  const cells = month.elements['map-view-root'].querySelector('[data-map-month-cal]').children.filter((node) => node.nodeType !== 3);
  const heads = cells.filter((cell) => cell.className === 'wd').map((cell) => cell.textContent);
  assert.strictEqual(heads[0], month.page.JournalI18n.render('journal.window.date.weekdays.short.sun'));
  const column = (key) => cells.findIndex((cell) => cell.getAttribute('data-day') === key) % 7;
  assert.deepStrictEqual(['20261001', '20261003', '20261004'].map(column), [4, 6, 0], 'thursday, saturday, sunday');
});

test('month headers rotate with their days and the loaded week owns its links', async () => {
  for (const [first, name, thursday] of [[1, 'mon', 3], [6, 'sat', 5], [5, 'fri', 6]]) {
    const journalClock = clockIn('UTC');
    journalClock.seed({ week_start: first, today: '20261015' });
    const month = await run({ pathname: '/app/map/month/202610', journalClock,
      responses: { '/app/map/api/month/202610': makeMonth({ '20261001': { items: [] } }) } });
    const cells = month.elements['map-view-root'].querySelector('[data-map-month-cal]').children.filter((node) => node.nodeType !== 3);
    assert.strictEqual(cells[0].textContent, month.page.JournalI18n.render('journal.window.date.weekdays.short.' + name));
    assert.strictEqual(cells.findIndex((cell) => cell.getAttribute('data-day') === '20261001') % 7, thursday);
  }
  // A second window changed the country between shell and week requests.
  const { elements } = await run({ pathname: '/app/map/week/20270102', journalClock: { today: () => '20270103' },
    responses: { '/app/map/api/week/20270102': {
      start: '20261228', now: { day: '20270103' }, days: [{ day: '20270102', readings: 0, items: [] }],
    } } });
  const root = elements['map-view-root'];
  const links = root.querySelectorAll('.map-page-head a').map((link) => link.getAttribute('href'));
  assert.deepStrictEqual(links.filter((href) => href.includes('/week/')), ['/app/map/week/20261221']);
  assert.ok(links.includes('/app/map/month/202701'));
  assert.ok(root.querySelector('h1').textContent.includes('28'));
});

test('focus inside a page moves to its heading when its content is replaced', async () => {
  let settle;
  const pending = new Promise((resolve) => { settle = () => resolve({ places: [] }); });
  const { elements, document } = await run({ pathname: '/app/map/places', responses: { '/app/map/api/places': pending } });
  const root = elements['map-view-root'];
  document.activeElement = root.querySelector('[data-map-page-body]');
  settle();
  await flush();
  await flush();
  assert.strictEqual(document.activeElement, root.querySelector('h1'));
});

test('leaving a page that is still loading is not undone by its late answer', async () => {
  let release;
  const month = new Promise((resolve) => { release = resolve; });
  const { elements, step } = await run({
    pathname: '/app/map/month/202610',
    responses: { '/app/map/api/month/202610': month, '/app/map/api/day/20261002': day },
    withLeaflet: true,
  });
  await step('20261002');
  await flush();
  await flush();
  release(makeMonth({ '20261001': { items: [] } }));
  await flush();
  await flush();
  assert.ok(!('data-map-page' in elements['map-shell'].attributes));
  assert.ok(elements['map-view-root'].innerHTML.includes('near Denver, Colorado'));
  assert.strictEqual(elements['map-view-root'].querySelector('[data-map-page-body]'), null);
});

test('a week stops at the present', async () => {
  const visit = (dayKey, clock) => ({ ...day.entries[0], arrival: time(clock, dayKey), departure: null });
  const week = { start: '20260927', previous: '20260920', next: '20261004', now: { day: '20260930', clock: '18:00' }, days: [
    { day: '20260928', readings: 0, devices: [], items: [] },
    { day: '20260929', readings: 0, devices: ['iphone'], items: [visit('20260929', '12:00')] },
    { day: '20260930', readings: 0, devices: ['iphone'], items: [visit('20260930', '12:00')] },
    { day: '20261001', readings: 0, devices: [], items: [] },
    { day: '20261002', readings: 0, devices: [], items: [] },
  ] };
  const open = async (data) => {
    const { elements } = await run({ pathname: '/app/map/week/20260930', responses: { '/app/map/api/week/20260930': data } });
    return elements['map-view-root'];
  };
  const view = await open(week);
  assert.strictEqual(view.querySelectorAll('.map-week-day').length, 3, 'days that have come, empty or not');
  const bars = view.querySelectorAll('.map-strip span').map((bar) => bar.getAttribute('style'));
  assert.deepStrictEqual(bars, ['left:50.00%;width:50.00%', 'left:50.00%;width:25.00%'], 'only today ends now');
  assert.ok(!view.innerHTML.includes('/app/map/week/20261004'), 'no week that has not started');
  const later = await open({ ...week, now: { day: '20261004', clock: '00:00' } });
  assert.ok(later.innerHTML.includes('/app/map/week/20261004'));
  assert.strictEqual(later.querySelectorAll('.map-week-day').length, 5);
});

function makeMonth(itemsByDay = {}, opts = {}) {
  const month = opts.month || '202610';
  const [year, number] = [Number(month.slice(0, 4)), Number(month.slice(4))];
  const count = new Date(year, number, 0).getDate();
  const beside = (step) => {
    const at = new Date(year, number - 1 + step, 1);
    return `${at.getFullYear()}${String(at.getMonth() + 1).padStart(2, '0')}`;
  };
  const days = [];
  for (let d = 1; d <= count; d++) {
    const dStr = `${month}${String(d).padStart(2, '0')}`;
    const dayData = itemsByDay[dStr];
    if (dayData) {
      days.push({
        day: dStr,
        has_location: dayData.has_location !== undefined ? dayData.has_location : true,
        items: dayData.items || [],
        devices: dayData.devices || [{ key: 'iphone', word: 'iphone', phrase: 'your iphone', platform: 'ios', readings: 1 }],
        ...(dayData.unread ? { unread: true } : {}),
      });
    } else {
      days.push({
        day: dStr,
        has_location: false,
        items: [],
        devices: [],
      });
    }
  }
  return {
    month,
    previous: beside(-1),
    next: beside(1),
    journal_has_location: opts.journal_has_location !== undefined ? opts.journal_has_location : true,
    today: opts.today || `${month}${count}`,
    before: opts.before || null,
    after: opts.after || null,
    places: opts.places || {},
    towns: opts.towns || [],
    days,
  };
}

// The journal's own clock script, set to a zone.
function clockIn(zone) {
  const window = {};
  clockScript.runInContext(vm.createContext({ window, Intl, Date, Map }));
  window.JournalClock.seed({ tz: zone });
  return window.JournalClock;
}

// An instant as the server sends it: UTC, with the day and clock of the zone
// the device was keeping.
function stamped(utc, zone) {
  const p = clockIn(zone).parts(utc);
  return { utc, clock: `${p.hour}:${p.minute}`, day: `${p.year}${p.month}${p.day}` };
}

function visitIn(zone, from, to, device = 0) {
  return { kind: 'visit', device, arrival: stamped(from, zone), departure: stamped(to, zone), point: [39.75, -105.0, 40] };
}

const TWO_DEVICES = [
  { key: 'iphone', word: 'iphone', phrase: 'your iphone', platform: 'ios', readings: 1 },
  { key: 'watch', word: 'watch', phrase: 'your watch', platform: 'watchos', readings: 1 },
];

// A month opened on one day of its only area: the model, the area's row for
// that day, the day's bars and its rows, and the area's facts and notes.
async function openedMonth(zone, month, day, items, opts = {}) {
  const data = makeMonth({ [day]: { items, devices: TWO_DEVICES } }, { month, ...opts });
  const { workspace, elements } = await run({
    pathname: `/app/map/month/${month}`,
    responses: { [`/app/map/api/month/${month}`]: data },
    journalClock: clockIn(zone),
  });
  const model = workspace.monthModel(data);
  const view = elements['map-view-root'];
  const text = (node) => spaced(node.textContent).replaceAll('\u200b', '');
  const seen = { model, stops: model.stops, area: model.choices[0]?.areas[0], bars: [], rows: [], areaRow: null, notes: '' };
  const hex = view.querySelector('[data-map-month-svg] [data-cell]');
  if (hex) {
    hex.click();
    const detail = view.querySelector('[data-map-month-detail]');
    const row = detail.querySelector(`.map-month-row[data-day="${day}"] .what`);
    seen.areaRow = row && text(row);
    seen.notes = text(detail.querySelector('.map-month-notes'));
    view.querySelector('[data-map-month-clear]').click();
  }
  view.querySelector(`[data-map-month-cal] [data-day="${day}"]`).click();
  const detail = view.querySelector('[data-map-month-detail]');
  seen.bars = detail.querySelectorAll('.map-month-strip span').map((bar) => bar.getAttribute('style'));
  seen.rows = detail.querySelectorAll('.map-month-row .when').map(text);
  return seen;
}

const OVERLAP_NOTE = 'where two reports cover the same time';

test('a stop that ends on an earlier clock, after the clocks went back, keeps its day and its minutes', async () => {
  const seen = await openedMonth('America/Denver', '202611', '20261101', [
    visitIn('America/Denver', '2026-11-01T07:50:00Z', '2026-11-01T08:10:00Z'),
  ]);
  assert.deepStrictEqual(Array.from(seen.stops, (s) => Array.from(s.days)), [['20261101']]);
  assert.strictEqual(seen.area.knownMinutes, 20);
  assert.strictEqual(seen.area.overlap, false);
  assert.strictEqual(seen.areaRow, '1:50–1:10 AM');
  assert.deepStrictEqual(seen.rows, ['1:50–1:10 AM']);
  assert.deepStrictEqual(seen.bars, ['left:7.64%;width:1.39%'], 'from 1:50, 20 minutes long');
});

test('a stop across the hour that repeats counts that hour', async () => {
  const across = await openedMonth('America/Denver', '202611', '20261101', [
    visitIn('America/Denver', '2026-11-01T07:10:00Z', '2026-11-01T08:50:00Z'),
  ]);
  assert.strictEqual(across.area.knownMinutes, 100);
  assert.strictEqual(across.areaRow, '1:10–1:50 AM');
  assert.deepStrictEqual(across.bars, ['left:4.86%;width:2.78%']);
  // In at 1:30 and out at the next 1:30.
  const hour = await openedMonth('America/Denver', '202611', '20261101', [
    visitIn('America/Denver', '2026-11-01T07:30:00Z', '2026-11-01T08:30:00Z'),
  ]);
  assert.strictEqual(hour.area.knownMinutes, 60);
  assert.strictEqual(hour.areaRow, '1:30 AM');
  assert.deepStrictEqual(hour.bars, ['left:6.25%;width:4.17%']);
});

test('a stop across the hour that is skipped does not count it', async () => {
  const seen = await openedMonth('America/Denver', '202603', '20260308', [
    visitIn('America/Denver', '2026-03-08T08:30:00Z', '2026-03-08T09:30:00Z'),
  ]);
  assert.strictEqual(seen.area.knownMinutes, 60);
  assert.strictEqual(seen.areaRow, '1:30–3:30 AM');
  assert.deepStrictEqual(seen.bars, ['left:6.25%;width:8.33%']);
});

test('two devices across a clock change count the time they share once', async () => {
  // 12:50 to the second 1:50, and 1:55 before the change to 2:30 after it.
  const shared = await openedMonth('America/Denver', '202611', '20261101', [
    visitIn('America/Denver', '2026-11-01T06:50:00Z', '2026-11-01T08:50:00Z'),
    visitIn('America/Denver', '2026-11-01T07:55:00Z', '2026-11-01T09:30:00Z', 1),
  ]);
  assert.strictEqual(shared.area.knownMinutes, 160);
  assert.strictEqual(shared.areaRow, '12:50–2:30 AM');
  assert.ok(shared.notes.toLowerCase().includes(OVERLAP_NOTE), shared.notes);
  // 1:05 to 1:25, and the next 1:10 to 1:40: never at the same time.
  const apart = await openedMonth('America/Denver', '202611', '20261101', [
    visitIn('America/Denver', '2026-11-01T07:05:00Z', '2026-11-01T07:25:00Z'),
    visitIn('America/Denver', '2026-11-01T08:10:00Z', '2026-11-01T08:40:00Z', 1),
  ]);
  assert.strictEqual(apart.area.knownMinutes, 50);
  assert.strictEqual(apart.areaRow, '1:05–1:25 AM · 1:10–1:40 AM');
  assert.ok(!apart.notes.toLowerCase().includes(OVERLAP_NOTE), apart.notes);
});

test('stops that follow on across a clock change read as one', async () => {
  // Only the first was there on both clocks: 11 PM to 6:00, then one inside it, then the second 1:10 to 7:00.
  const seen = await openedMonth('America/Denver', '202611', '20261101', [
    visitIn('America/Denver', '2026-11-01T05:00:00Z', '2026-11-01T13:00:00Z'),
    visitIn('America/Denver', '2026-11-01T07:20:00Z', '2026-11-01T07:40:00Z', 1),
    visitIn('America/Denver', '2026-11-01T08:10:00Z', '2026-11-01T14:00:00Z', 1),
  ]);
  assert.strictEqual(seen.areaRow, 'until 7:00 AM');
  assert.strictEqual(seen.area.knownMinutes, 480, 'from the start of the month');
});

test('devices on different clocks keep their own times in a row, and shared time counts once', async () => {
  // 10:00 to 11:00 in Denver, and 10:30 to 11:30 there on a watch still on New York time.
  const seen = await openedMonth('America/Denver', '202610', '20261014', [
    visitIn('America/Denver', '2026-10-14T16:00:00Z', '2026-10-14T17:00:00Z'),
    visitIn('America/New_York', '2026-10-14T16:30:00Z', '2026-10-14T17:30:00Z', 1),
  ]);
  assert.strictEqual(seen.area.knownMinutes, 90);
  assert.strictEqual(seen.areaRow, '10:00–11:00 AM · 12:30–1:30 PM');
  assert.ok(seen.notes.toLowerCase().includes(OVERLAP_NOTE), seen.notes);
  // A whole day is one on any clock, and so is anything within it.
  const whole = await openedMonth('America/Denver', '202610', '20261014', [
    visitIn('America/Denver', '2026-10-13T20:00:00Z', '2026-10-15T20:00:00Z'),
    visitIn('America/New_York', '2026-10-13T21:00:00Z', '2026-10-15T21:00:00Z', 1),
    visitIn('America/Los_Angeles', '2026-10-14T16:00:00Z', '2026-10-14T17:00:00Z', 1),
  ]);
  assert.strictEqual(whole.areaRow, 'all day');
});

test('a stop over a month edge near a clock change is split where the month turns', async () => {
  const minutes = async (zone, month, item) => {
    const { workspace } = await run({ pathname: `/app/map/month/${month}`, responses: {}, journalClock: clockIn(zone) });
    const [area] = workspace.monthModel(makeMonth({}, { month, before: { items: [item], devices: TWO_DEVICES } })).choices[0].areas;
    return [area.knownMinutes, area.clipped];
  };
  // Clocks go back two hours into November.
  const denver = visitIn('America/Denver', '2026-11-01T04:00:00Z', '2026-11-01T14:00:00Z');
  assert.deepStrictEqual(await minutes('America/Denver', '202610', denver), [120, true]);
  assert.deepStrictEqual(await minutes('America/Denver', '202611', denver), [480, true]);
  // Clocks go back on October's last day.
  const berlin = visitIn('Europe/Berlin', '2027-10-30T20:00:00Z', '2027-11-01T08:00:00Z');
  assert.deepStrictEqual(await minutes('Europe/Berlin', '202710', berlin), [27 * 60, true]);
  assert.deepStrictEqual(await minutes('Europe/Berlin', '202711', berlin), [9 * 60, true]);
  // One that ends before the month does isn't split, whatever clock the journal keeps.
  const inside = visitIn('Europe/Berlin', '2027-10-30T23:30:00Z', '2027-10-31T22:59:00Z');
  assert.deepStrictEqual(await minutes('America/Denver', '202710', inside), [1409, false]);
});

test('an ordinary night keeps its days, hours, night and labels', async () => {
  const night = visitIn('America/Denver', '2026-10-15T04:00:00Z', '2026-10-15T13:00:00Z');
  const seen = await openedMonth('America/Denver', '202610', '20261014', [night]);
  assert.deepStrictEqual(Array.from(seen.stops[0].days), ['20261014', '20261015']);
  assert.strictEqual(seen.area.knownMinutes, 540);
  assert.deepStrictEqual(Array.from(seen.area.nightDays), ['20261014']);
  assert.strictEqual(seen.areaRow, 'from 10:00 PM');
  assert.deepStrictEqual(seen.bars, ['left:91.67%;width:8.33%']);
});

test('a visit that ends before it begins is still left out', async () => {
  const seen = await openedMonth('America/Denver', '202610', '20261014', [
    visitIn('America/Denver', '2026-10-14T17:00:00Z', '2026-10-14T16:00:00Z'),
  ]);
  assert.strictEqual(seen.stops.length, 0);
  // On the night the clocks go back, its two clocks can look the right way round.
  const looksRight = await openedMonth('America/Denver', '202611', '20261101', [
    visitIn('America/Denver', '2026-11-01T08:10:00Z', '2026-11-01T07:50:00Z'),
  ]);
  assert.strictEqual(looksRight.stops.length, 0);
});

test('arrival-only plus completed visit merge', async () => {
  const { workspace } = await run({ pathname: '/app/map/month/202610', responses: {} });
  // 1. Within 3 min, about 200m -> 1 stop
  const p1 = makeMonth({
    '20261001': {
      items: [
        { kind: 'visit', device: 0, arrival: { utc: '2026-10-01T10:00:00Z', clock: '10:00', day: '20261001' }, departure: null, point: [39.75, -105.0, 40] },
        { kind: 'visit', device: 0, arrival: { utc: '2026-10-01T10:03:00Z', clock: '10:03', day: '20261001' }, departure: { utc: '2026-10-01T12:00:00Z', clock: '12:00', day: '20261001' }, point: [39.7518, -105.0, 40] },
      ],
    },
  });
  const m1 = workspace.monthModel(p1);
  assert.strictEqual(m1.stops.length, 1);
  assert.strictEqual(m1.stops[0].openEnded, false);

  // 2. 4 minutes apart -> 2 stops, arrival-only is openEnded
  const p2 = makeMonth({
    '20261001': {
      items: [
        { kind: 'visit', device: 0, arrival: { utc: '2026-10-01T10:00:00Z', clock: '10:00', day: '20261001' }, departure: null, point: [39.75, -105.0, 40] },
        { kind: 'visit', device: 0, arrival: { utc: '2026-10-01T10:04:00Z', clock: '10:04', day: '20261001' }, departure: { utc: '2026-10-01T12:00:00Z', clock: '12:00', day: '20261001' }, point: [39.75, -105.0, 40] },
      ],
    },
  });
  const m2 = workspace.monthModel(p2);
  assert.strictEqual(m2.stops.length, 2);
  assert.strictEqual(m2.stops[0].openEnded, true);

  // 3. 400m apart within 3 minutes -> 2 stops, arrival-only is openEnded
  const p3 = makeMonth({
    '20261001': {
      items: [
        { kind: 'visit', device: 0, arrival: { utc: '2026-10-01T10:00:00Z', clock: '10:00', day: '20261001' }, departure: null, point: [39.75, -105.0, 40] },
        { kind: 'visit', device: 0, arrival: { utc: '2026-10-01T10:02:00Z', clock: '10:02', day: '20261001' }, departure: { utc: '2026-10-01T12:00:00Z', clock: '12:00', day: '20261001' }, point: [39.754, -105.0, 40] },
      ],
    },
  });
  const m3 = workspace.monthModel(p3);
  assert.strictEqual(m3.stops.length, 2);
  assert.strictEqual(m3.stops[0].openEnded, true);
});

test('a stay on each of the days it covers is one stop of all of them', async () => {
  const { workspace } = await run({ pathname: '/app/map/month/202610', responses: {} });
  const stay = { kind: 'visit', device: 0, point: [39.75, -105.0, 25],
    arrival: { utc: '2026-10-02T18:01:00Z', clock: '18:01', day: '20261002' },
    departure: { utc: '2026-10-05T08:00:00Z', clock: '08:00', day: '20261005' } };
  const out = { kind: 'visit', device: 0, point: [39.85, -105.0, 25],
    arrival: { utc: '2026-10-03T12:00:00Z', clock: '12:00', day: '20261003' },
    departure: { utc: '2026-10-03T13:00:00Z', clock: '13:00', day: '20261003' } };
  const m = workspace.monthModel(makeMonth({
    '20261002': { items: [stay] },
    '20261003': { items: [stay, out] },
    '20261004': { items: [stay] },
    '20261005': { items: [stay] },
  }));
  assert.strictEqual(JSON.stringify(m.stops.map((stop) => stop.days)), JSON.stringify([
    ['20261002', '20261003', '20261004', '20261005'], ['20261003'],
  ]));
  assert.strictEqual(m.stops[0].openEnded, false);
  assert.strictEqual(m.choices[0].areas[0].nights, 3);
});

test('a photo and a check-in are stops of their day, at midnight and at the month edges', async () => {
  const { workspace } = await run({ pathname: '/app/map/month/202610', responses: {} });
  const moment = (day, clock, device) => {
    const at = { utc: `${day.slice(0, 4)}-${day.slice(4, 6)}-${day.slice(6)}T${clock}:00Z`, clock, day };
    return { kind: 'visit', device, arrival: at, departure: at, point: [39.75, -105.0, 100] };
  };
  const devices = [
    { key: 'photos', word: 'photo', word_key: 'photo', phrase: 'your photo', platform: 'photo', readings: 0 },
    { key: 'posts', word: 'check-in', word_key: 'check-in', phrase: 'your check-in', platform: 'check_in', readings: 0 },
  ];
  const m = workspace.monthModel(makeMonth({
    '20261001': { devices, items: [moment('20261001', '00:00', 0)] },
    '20261015': { devices, items: [moment('20261015', '08:30', 1)] },
    '20261031': { devices, items: [moment('20261031', '23:59', 0)] },
  }, {
    before: { devices, items: [moment('20260930', '23:59', 0)] },
    after: { devices, items: [moment('20261101', '00:00', 1)] },
  }));
  assert.deepStrictEqual(Array.from(m.stops, (s) => Array.from(s.days)), [['20261001'], ['20261015'], ['20261031']]);
});

test('watch arrival-only and iPhone completed, 1 minute apart -> two stops', async () => {
  const { workspace } = await run({ pathname: '/app/map/month/202610', responses: {} });
  const p = makeMonth({
    '20261001': {
      devices: [
        { key: 'watch', word: 'watch', phrase: 'your watch', platform: 'watchos', readings: 1 },
        { key: 'iphone', word: 'iphone', phrase: 'your iphone', platform: 'ios', readings: 1 },
      ],
      items: [
        { kind: 'visit', device: 0, arrival: { utc: '2026-10-01T10:00:00Z', clock: '10:00', day: '20261001' }, departure: null, point: [39.75, -105.0, 40] },
        { kind: 'visit', device: 1, arrival: { utc: '2026-10-01T10:01:00Z', clock: '10:01', day: '20261001' }, departure: { utc: '2026-10-01T11:00:00Z', clock: '11:00', day: '20261001' }, point: [39.75, -105.0, 40] },
      ],
    },
  });
  const m = workspace.monthModel(p);
  assert.strictEqual(m.stops.length, 2);
});

test('day N devices [watch, iphone], day N+1 devices [iphone, watch] overnight iPhone visit is one stop', async () => {
  const { workspace } = await run({ pathname: '/app/map/month/202610', responses: {} });
  const p = makeMonth({
    '20261001': {
      devices: [{ key: 'watch' }, { key: 'iphone' }],
      items: [
        { kind: 'visit', device: 1, arrival: { utc: '2026-10-01T22:00:00Z', clock: '22:00', day: '20261001' }, departure: null, point: [39.75, -105.0, 40] },
      ],
    },
    '20261002': {
      devices: [{ key: 'iphone' }, { key: 'watch' }],
      items: [
        { kind: 'visit', device: 0, arrival: { utc: '2026-10-01T22:00:00Z', clock: '22:00', day: '20261001' }, departure: { utc: '2026-10-02T07:00:00Z', clock: '07:00', day: '20261002' }, point: [39.75, -105.0, 40] },
      ],
    },
  });
  const m = workspace.monthModel(p);
  assert.strictEqual(m.stops.length, 1);
  assert.strictEqual(m.stops[0].device, 'iphone');
});

test('an overnight stop two devices reported, listed on both its days, is one stop that names both', async () => {
  const start = { utc: '2026-10-01T22:00:00Z', clock: '22:00', day: '20261001' };
  const end = { utc: '2026-10-02T07:00:00Z', clock: '07:00', day: '20261002' };
  const phone = { kind: 'visit', arrival: start, departure: end };
  const devices = [{ key: 'iphone', word: 'iphone', word_key: 'iphone', phrase: 'your iphone', platform: 'ios' },
    { key: 'ipad', word: 'ipad', word_key: 'ipad', phrase: 'your ipad', platform: 'ios' }];
  const point = [39.75, -105.0, 40];
  // The tablet's part of the night is worked out from each day's own readings.
  const part = (first, last) => ({ kind: 'stay', device: 1, first, last, count: 9 });
  const midnight = { utc: '2026-10-01T23:59:00Z', clock: '23:59', day: '20261001' };
  const data = makeMonth({
    '20261001': { devices, items: [{ ...phone, device: 0, point, reports: [{ ...phone, device: 0 }, part(start, midnight)] }] },
    '20261002': { devices: [...devices].reverse(), items: [{ ...phone, device: 1, point,
      reports: [{ ...phone, device: 1 }, { ...part({ ...midnight, utc: '2026-10-02T00:01:00Z' }, end), device: 0 }] }] },
  });
  const { workspace, elements } = await run({ pathname: '/app/map/month/202610', responses: { '/app/map/api/month/202610': data } });
  assert.strictEqual(workspace.monthModel(data).stops.length, 1);
  // Only the tablet had left by the first day's end; the phone's whole report came the next day.
  const early = { ...phone, departure: midnight };
  const late = makeMonth({
    '20261001': { devices, items: [{ ...early, device: 1, point, reports: [{ ...phone, departure: null, device: 0 }, { ...early, device: 1 }] }] },
    '20261002': { devices, items: [{ ...phone, device: 0, point }] },
  });
  assert.strictEqual(workspace.monthModel(late).stops.length, 1);
  const view = elements['map-view-root'];
  view.querySelector('[data-map-month-cal] [data-day="20261001"]').click();
  const meta = view.querySelector('[data-map-month-detail] .meta').textContent;
  assert.ok(meta.includes('a visit your iphone reported') && meta.includes('9'), meta);
});

test('two identical visits -> one stop', async () => {
  const { workspace } = await run({ pathname: '/app/map/month/202610', responses: {} });
  const p = makeMonth({
    '20261001': {
      items: [
        { kind: 'visit', device: 0, arrival: { utc: '2026-10-01T10:00:00Z', clock: '10:00', day: '20261001' }, departure: { utc: '2026-10-01T11:00:00Z', clock: '11:00', day: '20261001' }, point: [39.75, -105.0, 40] },
        { kind: 'visit', device: 0, arrival: { utc: '2026-10-01T10:00:00Z', clock: '10:00', day: '20261001' }, departure: { utc: '2026-10-01T11:00:00Z', clock: '11:00', day: '20261001' }, point: [39.75, -105.0, 40] },
      ],
    },
  });
  const m = workspace.monthModel(p);
  assert.strictEqual(m.stops.length, 1);
});

test('arrival-only 19:00 on 20261031 plus after departing 07:00 on 20261101 -> one stop', async () => {
  const { workspace } = await run({ pathname: '/app/map/month/202610', responses: {} });
  const p = makeMonth(
    {
      '20261031': {
        items: [
          { kind: 'visit', device: 0, arrival: { utc: '2026-10-31T19:00:00Z', clock: '19:00', day: '20261031' }, departure: null, point: [39.75, -105.0, 40] },
        ],
      },
    },
    {
      after: {
        devices: [{ key: 'iphone' }],
        items: [
          { kind: 'visit', device: 0, arrival: { utc: '2026-10-31T19:00:00Z', clock: '19:00', day: '20261031' }, departure: { utc: '2026-11-01T07:00:00Z', clock: '07:00', day: '20261101' }, point: [39.75, -105.0, 40] },
        ],
      },
    }
  );
  const m = workspace.monthModel(p);
  assert.strictEqual(m.stops.length, 1);
  assert.deepEqual(m.stops[0].days, ['20261031']);
  assert.strictEqual(m.stops[0].openEnded, false);
  assert.strictEqual(m.stops[0].clipped, true);
  assert.ok(m.choices[0].areas[0].nightDays.includes('20261031'));
});

test('completed after report arriving 20261031 22:00 departing 20261101 without arrival-only partner -> one stop on 20261031', async () => {
  const { workspace } = await run({ pathname: '/app/map/month/202610', responses: {} });
  const p = makeMonth(
    {},
    {
      after: {
        devices: [{ key: 'iphone' }],
        items: [
          { kind: 'visit', device: 0, arrival: { utc: '2026-10-31T22:00:00Z', clock: '22:00', day: '20261031' }, departure: { utc: '2026-11-01T04:00:00Z', clock: '04:00', day: '20261101' }, point: [39.75, -105.0, 40] },
        ],
      },
    }
  );
  const m = workspace.monthModel(p);
  assert.strictEqual(m.stops.length, 1);
  assert.deepEqual(m.stops[0].days, ['20261031']);
});

test('after item wholly on 20261101 is absent from stops', async () => {
  const { workspace } = await run({ pathname: '/app/map/month/202610', responses: {} });
  const p = makeMonth(
    {},
    {
      after: {
        devices: [{ key: 'iphone' }],
        items: [
          { kind: 'visit', device: 0, arrival: { utc: '2026-11-01T09:00:00Z', clock: '09:00', day: '20261101' }, departure: { utc: '2026-11-01T11:00:00Z', clock: '11:00', day: '20261101' }, point: [39.75, -105.0, 40] },
        ],
      },
    }
  );
  const m = workspace.monthModel(p);
  assert.strictEqual(m.stops.length, 0);
});

test('run of far drawable days is one trip; hidden far stop makes no trip', async () => {
  const { workspace } = await run({ pathname: '/app/map/month/202610', responses: {} });
  const p1 = makeMonth({
    '20261001': { items: [{ kind: 'visit', device: 0, arrival: { utc: '2026-10-01T10:00:00Z', clock: '10:00', day: '20261001' }, departure: { utc: '2026-10-01T11:00:00Z', clock: '11:00', day: '20261001' }, point: [39.75, -105.0, 40] }] },
    '20261002': { items: [{ kind: 'visit', device: 0, arrival: { utc: '2026-10-02T10:00:00Z', clock: '10:00', day: '20261002' }, departure: { utc: '2026-10-02T11:00:00Z', clock: '11:00', day: '20261002' }, point: [40.5, -105.0, 40] }] },
    '20261003': { items: [{ kind: 'visit', device: 0, arrival: { utc: '2026-10-03T10:00:00Z', clock: '10:00', day: '20261003' }, departure: { utc: '2026-10-03T11:00:00Z', clock: '11:00', day: '20261003' }, point: [40.5, -105.0, 40] }] },
    '20261004': { items: [{ kind: 'visit', device: 0, arrival: { utc: '2026-10-04T10:00:00Z', clock: '10:00', day: '20261004' }, departure: { utc: '2026-10-04T11:00:00Z', clock: '11:00', day: '20261004' }, point: [39.75, -105.0, 40] }] },
    '20261005': { items: [{ kind: 'visit', device: 0, arrival: { utc: '2026-10-05T10:00:00Z', clock: '10:00', day: '20261005' }, departure: { utc: '2026-10-05T11:00:00Z', clock: '11:00', day: '20261005' }, point: [39.75, -105.0, 40] }] },
  });
  const m1 = workspace.monthModel(p1);
  assert.strictEqual(m1.choices.length, 2);
  assert.strictEqual(m1.choices[1].trip, true);
  assert.deepEqual(m1.choices[1].days, ['20261002', '20261003']);
  assert.strictEqual(m1.choices[1].dateLabel, 'Oct 2–3');
  const german = await run({ pathname: '/app/map/month/202610', responses: {}, lang: 'de' });
  assert.strictEqual(german.workspace.monthModel(p1).choices[1].dateLabel, new Intl.DateTimeFormat('de', { month: 'short', day: 'numeric' })
    .formatRange(new Date(2026, 9, 2), new Date(2026, 9, 3)));
  // A browser without the language's dates gives the two dates apart.
  const undated = await run({ pathname: '/app/map/month/202610', responses: {}, lang: 'de', intl: Object.create(Intl, {
    DateTimeFormat: { value: class extends Intl.DateTimeFormat { static supportedLocalesOf() { return []; } } },
  }) });
  const [first, last] = undated.workspace.monthModel(p1).choices[1].dateLabel.split('–');
  assert.ok(/\b2\b/.test(first) && /\b3\b/.test(last), `${first}–${last}`);

  const p2 = makeMonth({
    '20261001': { items: [{ kind: 'visit', device: 0, arrival: { utc: '2026-10-01T10:00:00Z', clock: '10:00', day: '20261001' }, departure: { utc: '2026-10-01T11:00:00Z', clock: '11:00', day: '20261001' }, point: [39.75, -105.0, 40] }] },
    '20261002': { items: [{ kind: 'visit', device: 0, on_map: false, arrival: { utc: '2026-10-02T10:00:00Z', clock: '10:00', day: '20261002' }, departure: { utc: '2026-10-02T11:00:00Z', clock: '11:00', day: '20261002' }, point: [40.5, -105.0, 40] }] },
    '20261004': { items: [{ kind: 'visit', device: 0, arrival: { utc: '2026-10-04T10:00:00Z', clock: '10:00', day: '20261004' }, departure: { utc: '2026-10-04T11:00:00Z', clock: '11:00', day: '20261004' }, point: [39.75, -105.0, 40] }] },
    '20261005': { items: [{ kind: 'visit', device: 0, arrival: { utc: '2026-10-05T10:00:00Z', clock: '10:00', day: '20261005' }, departure: { utc: '2026-10-05T11:00:00Z', clock: '11:00', day: '20261005' }, point: [39.75, -105.0, 40] }] },
  });
  const m2 = workspace.monthModel(p2);
  assert.strictEqual(m2.choices.length, 1);
  assert.strictEqual(m2.choices[0].trip, false);
});

test('far day whose only stop has margin 2000 gives no trip, stop is in wideStops', async () => {
  const { workspace } = await run({ pathname: '/app/map/month/202610', responses: {} });
  const p = makeMonth({
    '20261001': { items: [{ kind: 'visit', device: 0, arrival: { utc: '2026-10-01T10:00:00Z', clock: '10:00', day: '20261001' }, departure: { utc: '2026-10-01T11:00:00Z', clock: '11:00', day: '20261001' }, point: [39.75, -105.0, 40] }] },
    '20261002': { items: [{ kind: 'visit', device: 0, arrival: { utc: '2026-10-02T10:00:00Z', clock: '10:00', day: '20261002' }, departure: { utc: '2026-10-02T11:00:00Z', clock: '11:00', day: '20261002' }, point: [40.5, -105.0, 2000] }] },
  });
  const m = workspace.monthModel(p);
  assert.strictEqual(m.choices.length, 1);
  assert.strictEqual(m.choices[0].trip, false);
  assert.deepEqual(m.choices[0].notDrawn.wideStops, [1]);
  assert.ok(m.choices[0].days.includes('20261002'));
  assert.ok(m.days.find((d) => d.day === '20261002').inChoices.includes('home'));
});

test('every stop margin 2000 or null gives anchorId null, choices empty, notDrawn.wide === stops.length', async () => {
  const { workspace } = await run({ pathname: '/app/map/month/202610', responses: {} });
  const p1 = makeMonth({
    '20261001': { items: [{ kind: 'visit', device: 0, arrival: { utc: '2026-10-01T10:00:00Z', clock: '10:00', day: '20261001' }, departure: { utc: '2026-10-01T11:00:00Z', clock: '11:00', day: '20261001' }, point: [39.75, -105.0, 2000] }] },
  });
  const m1 = workspace.monthModel(p1);
  assert.strictEqual(m1.anchorId, null);
  assert.deepEqual(m1.choices, []);
  assert.strictEqual(m1.notDrawn.wide, m1.stops.length);

  const p2 = makeMonth({
    '20261001': { items: [{ kind: 'visit', device: 0, arrival: { utc: '2026-10-01T10:00:00Z', clock: '10:00', day: '20261001' }, departure: { utc: '2026-10-01T11:00:00Z', clock: '11:00', day: '20261001' }, point: [39.75, -105.0, null] }] },
  });
  const m2 = workspace.monthModel(p2);
  assert.strictEqual(m2.anchorId, null);
  assert.deepEqual(m2.choices, []);
  assert.strictEqual(m2.notDrawn.wide, m2.stops.length);
});

test('two visits at one place on different days -> one area, dayCount 2 with places as object or array', async () => {
  const { workspace } = await run({ pathname: '/app/map/month/202610', responses: {} });
  const items = {
    '20261001': { items: [{ kind: 'visit', device: 0, place_ref: { id: 'p1' }, arrival: { utc: '2026-10-01T10:00:00Z', clock: '10:00', day: '20261001' }, departure: { utc: '2026-10-01T11:00:00Z', clock: '11:00', day: '20261001' }, point: [39.7501, -105.0001, 30] }] },
    '20261002': { items: [{ kind: 'visit', device: 0, place_ref: { id: 'p1' }, arrival: { utc: '2026-10-02T10:00:00Z', clock: '10:00', day: '20261002' }, departure: { utc: '2026-10-02T11:00:00Z', clock: '11:00', day: '20261002' }, point: [39.7502, -105.0002, 30] }] },
  };
  const pObj = makeMonth(items, { places: { p1: { id: 'p1', lat: 39.75, lon: -105.0 } } });
  const mObj = workspace.monthModel(pObj);
  assert.strictEqual(mObj.choices[0].areas.length, 1);
  assert.strictEqual(mObj.choices[0].areas[0].dayCount, 2);

  const pArr = makeMonth(items, { places: [{ id: 'p1', lat: 39.75, lon: -105.0 }] });
  const mArr = workspace.monthModel(pArr);
  assert.strictEqual(mArr.choices[0].areas.length, 1);
  assert.strictEqual(mArr.choices[0].areas[0].dayCount, 2);
  assert.strictEqual(mArr.choices[0].areas[0].id, mObj.choices[0].areas[0].id);
});

test('three on_map: false visits within 30 m, margin 80, no place_ref -> hiddenPlaces 1', async () => {
  const { workspace } = await run({ pathname: '/app/map/month/202610', responses: {} });
  const p = makeMonth({
    '20261001': {
      items: [
        { kind: 'visit', device: 0, on_map: false, arrival: { utc: '2026-10-01T10:00:00Z', clock: '10:00', day: '20261001' }, departure: { utc: '2026-10-01T11:00:00Z', clock: '11:00', day: '20261001' }, point: [39.75, -105.0, 80] },
        { kind: 'visit', device: 0, on_map: false, arrival: { utc: '2026-10-01T12:00:00Z', clock: '12:00', day: '20261001' }, departure: { utc: '2026-10-01T13:00:00Z', clock: '13:00', day: '20261001' }, point: [39.7501, -105.0, 80] },
        { kind: 'visit', device: 0, on_map: false, arrival: { utc: '2026-10-01T14:00:00Z', clock: '14:00', day: '20261001' }, departure: { utc: '2026-10-01T15:00:00Z', clock: '15:00', day: '20261001' }, point: [39.7502, -105.0, 80] },
      ],
    },
  });
  const m = workspace.monthModel(p);
  assert.strictEqual(m.notDrawn.hiddenPlaces, 1);
});

test('places contains p1, and the only stop is on_map: false, no place_ref, about 20 m from p1 -> hiddenPlaces is 1', async () => {
  const { workspace } = await run({ pathname: '/app/map/month/202610', responses: {} });
  const p = makeMonth(
    {
      '20261001': {
        items: [
          { kind: 'visit', device: 0, on_map: false, arrival: { utc: '2026-10-01T10:00:00Z', clock: '10:00', day: '20261001' }, departure: { utc: '2026-10-01T11:00:00Z', clock: '11:00', day: '20261001' }, point: [39.75018, -105.0, 40] },
        ],
      },
    },
    { places: [{ id: 'p1', lat: 39.75, lon: -105.0 }] }
  );
  const m = workspace.monthModel(p);
  assert.strictEqual(m.notDrawn.hiddenPlaces, 1);
});

test('one visit 23:00-07:00 -> nights 1; two separate one-hour visits -> nights 0', async () => {
  const { workspace } = await run({ pathname: '/app/map/month/202610', responses: {} });
  const p1 = makeMonth({
    '20261001': {
      items: [
        { kind: 'visit', device: 0, arrival: { utc: '2026-10-01T23:00:00Z', clock: '23:00', day: '20261001' }, departure: { utc: '2026-10-02T07:00:00Z', clock: '07:00', day: '20261002' }, point: [39.75, -105.0, 40] },
      ],
    },
  });
  const m1 = workspace.monthModel(p1);
  assert.strictEqual(m1.choices[0].areas[0].nights, 1);

  const p2 = makeMonth({
    '20261001': {
      items: [
        { kind: 'visit', device: 0, arrival: { utc: '2026-10-01T23:00:00Z', clock: '23:00', day: '20261001' }, departure: { utc: '2026-10-02T00:00:00Z', clock: '00:00', day: '20261002' }, point: [39.75, -105.0, 40] },
        { kind: 'visit', device: 0, arrival: { utc: '2026-10-02T00:00:00Z', clock: '00:00', day: '20261002' }, departure: { utc: '2026-10-02T01:00:00Z', clock: '01:00', day: '20261002' }, point: [39.75, -105.0, 40] },
      ],
    },
  });
  const m2 = workspace.monthModel(p2);
  assert.strictEqual(m2.choices[0].areas[0].nights, 0);
});

test('stop on 20261031 is in stops', async () => {
  const { workspace } = await run({ pathname: '/app/map/month/202610', responses: {} });
  const p = makeMonth({
    '20261031': {
      items: [
        { kind: 'visit', device: 0, arrival: { utc: '2026-10-31T10:00:00Z', clock: '10:00', day: '20261031' }, departure: { utc: '2026-10-31T11:00:00Z', clock: '11:00', day: '20261031' }, point: [39.75, -105.0, 40] },
      ],
    },
  });
  const m = workspace.monthModel(p);
  assert.strictEqual(m.stops.length, 1);
  assert.deepEqual(m.stops[0].days, ['20261031']);
});

test('today 20261015: days 16-31 are future, m is 15, noLocation does not include them', async () => {
  const { workspace } = await run({ pathname: '/app/map/month/202610', responses: {} });
  const p = makeMonth(
    {
      '20261001': { items: [] },
      '20261020': { has_location: true, items: [], devices: [] },
    },
    { today: '20261015' }
  );
  const m = workspace.monthModel(p);
  assert.strictEqual(m.days.find((d) => d.day === '20261020').state, 'kept');
  assert.strictEqual(m.days.find((d) => d.day === '20261016').state, 'future');
  assert.strictEqual(m.days.find((d) => d.day === '20261031').state, 'future');
  assert.strictEqual(m.m, 16);

  const p2 = makeMonth({}, { today: '20261015' });
  const m2 = workspace.monthModel(p2);
  for (let d = 16; d <= 31; d++) {
    const dStr = `202610${d}`;
    assert.strictEqual(m2.days.find((x) => x.day === dStr).state, 'future');
  }
  assert.strictEqual(m2.m, 15);
  assert.strictEqual(m2.noLocation, 15);
});

test('unreadable-only has state unreadable, not no-stops', async () => {
  const { workspace } = await run({ pathname: '/app/map/month/202610', responses: {} });
  const p = makeMonth({
    '20261001': {
      devices: [{ key: 'iphone', readings: 0, unreadable_lines: 5 }],
      items: [],
    },
  });
  const m = workspace.monthModel(p);
  assert.strictEqual(m.days.find((d) => d.day === '20261001').state, 'unreadable');
});

test('readings on every day, no items, today 20261031: anchorId null, choices empty, every day no-stops', async () => {
  const { workspace } = await run({ pathname: '/app/map/month/202610', responses: {} });
  const itemsByDay = {};
  for (let d = 1; d <= 31; d++) {
    const dStr = `202610${String(d).padStart(2, '0')}`;
    itemsByDay[dStr] = {
      devices: [{ key: 'iphone', readings: 3 }],
      items: [],
    };
  }
  const p = makeMonth(itemsByDay, { today: '20261031' });
  const m = workspace.monthModel(p);
  assert.strictEqual(m.anchorId, null);
  assert.deepEqual(m.choices, []);
  assert.ok(m.days.every((d) => d.state === 'no-stops'));
});

test('one drawable stop, area.town null, area.label Wyoming -> home name around Wyoming, trip Wyoming', async () => {
  const { workspace } = await run({ pathname: '/app/map/month/202610', responses: {} });
  const p = makeMonth({
    '20261001': {
      items: [
        { kind: 'visit', device: 0, area: { town: null, label: 'Wyoming' }, arrival: { utc: '2026-10-01T10:00:00Z', clock: '10:00', day: '20261001' }, departure: { utc: '2026-10-01T11:00:00Z', clock: '11:00', day: '20261001' }, point: [39.75, -105.0, 40] },
      ],
    },
    '20261002': {
      items: [
        { kind: 'visit', device: 0, area: { town: null, label: 'Wyoming' }, arrival: { utc: '2026-10-02T10:00:00Z', clock: '10:00', day: '20261002' }, departure: { utc: '2026-10-02T11:00:00Z', clock: '11:00', day: '20261002' }, point: [40.5, -105.0, 40] },
      ],
    },
  });
  const m = workspace.monthModel(p);
  assert.strictEqual(m.choices[0].name, 'around Wyoming');
  assert.strictEqual(m.choices[1].name, 'Wyoming');
});

test('owner name cabin, area.label with no ", " -> words cabin, listLabel cabin, sharedRegion null', async () => {
  const { workspace } = await run({ pathname: '/app/map/month/202610', responses: {} });
  const p = makeMonth({
    '20261001': {
      items: [
        { kind: 'visit', device: 0, place_ref: { id: 'p1', owner_name: 'cabin' }, area: { label: 'Woods' }, arrival: { utc: '2026-10-01T10:00:00Z', clock: '10:00', day: '20261001' }, departure: { utc: '2026-10-01T11:00:00Z', clock: '11:00', day: '20261001' }, point: [39.75, -105.0, 40] },
      ],
    },
  });
  const m = workspace.monthModel(p);
  assert.strictEqual(m.stops[0].words, 'cabin');
  assert.strictEqual(m.choices[0].areas[0].listLabel, 'cabin');
  assert.strictEqual(m.choices[0].sharedRegion, null);
});

test('sharedRegion with comma labels', async () => {
  const { workspace } = await run({ pathname: '/app/map/month/202610', responses: {} });
  const p = makeMonth({
    '20261001': {
      items: [
        { kind: 'visit', device: 0, area: { label: 'Library, Colorado', qualifier: 'Colorado' }, arrival: { utc: '2026-10-01T10:00:00Z', clock: '10:00', day: '20261001' }, departure: { utc: '2026-10-01T11:00:00Z', clock: '11:00', day: '20261001' }, point: [39.75, -105.0, 40] },
        { kind: 'visit', device: 0, area: { label: 'Park, Colorado', qualifier: 'Colorado' }, arrival: { utc: '2026-10-01T12:00:00Z', clock: '12:00', day: '20261001' }, departure: { utc: '2026-10-01T13:00:00Z', clock: '13:00', day: '20261001' }, point: [39.77, -105.0, 40] },
        { kind: 'visit', device: 0, area: { label: 'Wyoming' }, arrival: { utc: '2026-10-01T14:00:00Z', clock: '14:00', day: '20261001' }, departure: { utc: '2026-10-01T15:00:00Z', clock: '15:00', day: '20261001' }, point: [39.79, -105.0, 40] },
      ],
    },
  });
  const m = workspace.monthModel(p);
  assert.strictEqual(m.choices[0].sharedRegion, 'Colorado');
  const lib = m.choices[0].areas.find((a) => a.words === 'Library, Colorado');
  const park = m.choices[0].areas.find((a) => a.words === 'Park, Colorado');
  const wy = m.choices[0].areas.find((a) => a.words === 'Wyoming');
  assert.strictEqual(lib.listLabel, 'Library');
  assert.strictEqual(park.listLabel, 'Park');
  assert.strictEqual(wy.listLabel, 'Wyoming');
});

test('a shared region is named on its own where a language puts "near" after the place', async () => {
  const { workspace } = await run({ pathname: '/app/map/month/202610', responses: {} });
  const visit = (label, hour, lat) => ({ kind: 'visit', device: 0, area: { label, qualifier: 'Colorado' }, arrival: { utc: `2026-10-01T${hour}:00:00Z`, clock: `${hour}:00`, day: '20261001' }, departure: { utc: `2026-10-01T${hour}:30:00Z`, clock: `${hour}:30`, day: '20261001' }, point: [lat, -105.0, 40] });
  const m = workspace.monthModel(makeMonth({ '20261001': { items: [visit('Denver, Colorado जवळ', '10', 39.75), visit('Golden, Colorado जवळ', '12', 39.77)] } }));
  assert.strictEqual(m.choices[0].sharedRegion, 'Colorado');
  assert.deepEqual(m.choices[0].areas.map((a) => a.listLabel).sort(), ['Denver जवळ', 'Golden जवळ']);
});

test('no-anchor month: every stop on_map: false shows the nothing-to-draw state and a hidden reason', async () => {
  const p = makeMonth({
    '20261001': {
      items: [
        { kind: 'visit', device: 0, on_map: false, arrival: { utc: '2026-10-01T10:00:00Z', clock: '10:00', day: '20261001' }, departure: { utc: '2026-10-01T11:00:00Z', clock: '11:00', day: '20261001' }, point: [39.75, -105.0, 40] },
      ],
    },
  });
  const { elements } = await run({ pathname: '/app/map/month/202610', responses: { '/app/map/api/month/202610': p } });
  assert.strictEqual(elements['map-view-root'].hidden, false);
  assert.ok(!elements['map-state-gate'].innerHTML.includes('<error>'));
  assert.ok(elements['map-view-root'].innerHTML.includes('data-map-month-nothing'));
  assert.ok(elements['map-view-root'].innerHTML.includes('data-reason="hidden"'));
  assert.strictEqual(elements['map-view-root'].querySelector('[data-map-month-notdrawn]').innerHTML, '');
});

test('no-anchor month: every margin 2000 shows the nothing-to-draw state and a wide reason', async () => {
  const p = makeMonth({
    '20261001': {
      items: [
        { kind: 'visit', device: 0, arrival: { utc: '2026-10-01T10:00:00Z', clock: '10:00', day: '20261001' }, departure: { utc: '2026-10-01T11:00:00Z', clock: '11:00', day: '20261001' }, point: [39.75, -105.0, 2000] },
      ],
    },
  });
  const { elements } = await run({ pathname: '/app/map/month/202610', responses: { '/app/map/api/month/202610': p } });
  assert.strictEqual(elements['map-view-root'].hidden, false);
  assert.ok(!elements['map-state-gate'].innerHTML.includes('<error>'));
  assert.ok(elements['map-view-root'].innerHTML.includes('data-map-month-nothing'));
  assert.ok(elements['map-view-root'].innerHTML.includes('data-reason="wide"'));
  assert.strictEqual(elements['map-view-root'].querySelector('[data-map-month-notdrawn]').innerHTML, '');
});

test('no-anchor month: every margin null shows the nothing-to-draw state and a wide reason', async () => {
  const p = makeMonth({
    '20261001': {
      items: [
        { kind: 'visit', device: 0, arrival: { utc: '2026-10-01T10:00:00Z', clock: '10:00', day: '20261001' }, departure: { utc: '2026-10-01T11:00:00Z', clock: '11:00', day: '20261001' }, point: [39.75, -105.0, null] },
      ],
    },
  });
  const { elements } = await run({ pathname: '/app/map/month/202610', responses: { '/app/map/api/month/202610': p } });
  assert.strictEqual(elements['map-view-root'].hidden, false);
  assert.ok(!elements['map-state-gate'].innerHTML.includes('<error>'));
  assert.ok(elements['map-view-root'].innerHTML.includes('data-map-month-nothing'));
  assert.ok(elements['map-view-root'].innerHTML.includes('data-reason="wide"'));
  assert.strictEqual(elements['map-view-root'].querySelector('[data-map-month-notdrawn]').innerHTML, '');
});

test('more than eight areas: click [data-map-month-areas-more], then svg data-cell equals areas list data-cell', async () => {
  const items = [];
  for (let i = 0; i < 10; i++) {
    const h = String(10 + i).padStart(2, '0');
    items.push({
      kind: 'visit',
      device: 0,
      area: { label: `Area ${i}` },
      arrival: { utc: `2026-10-01T${h}:00:00Z`, clock: `${h}:00`, day: '20261001' },
      departure: { utc: `2026-10-01T${h}:30:00Z`, clock: `${h}:30`, day: '20261001' },
      point: [39.75 + i * 0.02, -105.0, 40],
    });
  }
  const p = makeMonth({ '20261001': { items } });
  const { elements } = await run({ pathname: '/app/map/month/202610', responses: { '/app/map/api/month/202610': p } });
  const moreBtn = elements['map-view-root'].querySelector('[data-map-month-areas-more]');
  assert.ok(moreBtn);
  moreBtn.click();

  const svgCells = elements['map-view-root'].querySelectorAll('[data-map-month-svg] [data-cell]').map((el) => el.getAttribute('data-cell')).sort();
  const listCells = elements['map-view-root'].querySelectorAll('[data-map-month-areas] [data-cell]').map((el) => el.getAttribute('data-cell')).sort();
  assert.strictEqual(svgCells.length, 10);
  assert.strictEqual(listCells.length, 10);
  assert.deepEqual(svgCells, listCells);
});

test('empty month with journal_has_location: true and apiJson throwing: empty state, no nearest-month link', async () => {
  const p = makeMonth({}, { journal_has_location: true });
  const { elements } = await run({ pathname: '/app/map/month/202610', responses: { '/app/map/api/month/202610': p } });
  assert.ok(!elements['map-state-gate'].innerHTML.includes('<error>'));
  assert.ok(elements['map-view-root'].innerHTML.includes('data-map-month-empty'));
  assert.ok(!elements['map-view-root'].innerHTML.includes('data-map-month-nearest'));
});

test('day page contains this month link, week page contains this month link, month page contains nav links', async () => {
  const dayRes = await run({ pathname: '/app/map/20261002', responses: { '/app/map/api/day/20261002': day } });
  assert.ok(dayRes.elements['map-view-root'].innerHTML.includes('href="/app/map/month/202610"'));
  assert.ok(dayRes.elements['map-view-root'].innerHTML.includes('href="/app/map/week/20261002"'));

  const week = { start: '20260927', previous: '20260920', next: '20261004', days: [
    { day: '20260928', readings: 0, devices: [], items: [] },
  ] };
  const weekRes = await run({ pathname: '/app/map/week/20260928', responses: { '/app/map/api/week/20260928': week } });
  assert.ok(weekRes.elements['map-view-root'].innerHTML.includes('href="/app/map/month/202609"'));

  const p = makeMonth({
    '20261001': {
      items: [
        { kind: 'visit', device: 0, arrival: { utc: '2026-10-01T10:00:00Z', clock: '10:00', day: '20261001' }, departure: { utc: '2026-10-01T11:00:00Z', clock: '11:00', day: '20261001' }, point: [39.75, -105.0, 40] },
      ],
    },
  });
  const monthOn = (today) => run({ pathname: '/app/map/month/202610', journalClock: { today: () => today }, responses: { '/app/map/api/month/202610': p } });
  const monthRes = await monthOn('20261015');
  const markup = monthRes.elements['map-view-root'].innerHTML;
  assert.ok(markup.includes('href="/app/map/"'), 'with today in it, the day is the latest one');
  assert.ok((await monthOn('20261205')).elements['map-view-root'].innerHTML.includes('href="/app/map/20261001"'), 'and of a past month, a day of that month');
  assert.ok(markup.includes('href="/app/map/places"'));
  assert.ok(markup.includes('href="/app/map/month/202609"'));
  // a month still ahead of today gets no "next" link; a past one does
  const ahead = { ...p, today: '20261015' };
  const aheadRes = await run({ pathname: '/app/map/month/202610', responses: { '/app/map/api/month/202610': ahead } });
  assert.ok(!aheadRes.elements['map-view-root'].innerHTML.includes('href="/app/map/month/202611"'));
  const past = { ...p, today: '20261205' };
  const pastRes = await run({ pathname: '/app/map/month/202610', responses: { '/app/map/api/month/202610': past } });
  assert.ok(pastRes.elements['map-view-root'].innerHTML.includes('href="/app/map/month/202611"'));
  assert.ok(pastRes.elements['map-view-root'].innerHTML.includes('href="/app/map/week/20261001"'), 'month header shares consistent 4-tab nav including this week');
});

test('photo visits, open visit times, multi-device week rows, and place stay pagination render cleanly', async () => {
  const photoDay = {
    day: '20261002',
    journal_has_location: true,
    devices: [{ phrase: 'photo', word: 'photo', word_key: 'photo', visible_name: null, platform: 'photo', visits: 1, readings: 0 }],
    entries: [{
      kind: 'visit',
      device: 0,
      area: { label: 'near Denver, Colorado', within: { locality: 'Denver' } },
      place: { margin_m: 12, at: { name: 'Union Station', outline: [] }, near: [] },
      arrival: { utc: '2026-10-02T14:20:00Z', clock: '08:20', day: '20261002' },
      departure: { utc: '2026-10-02T14:20:00Z', clock: '08:20', day: '20261002' },
      point: [39.75, -105.0, 12],
      segments: [],
    }, {
      kind: 'visit',
      device: 0,
      area: { label: 'near Denver, Colorado' },
      arrival: { utc: '2026-10-02T16:00:00Z', clock: '10:00', day: '20261002' },
      departure: null,
      point: [39.75, -105.0, 12],
      segments: [],
    }],
    map: null,
  };
  const photoRes = await run({ pathname: '/app/map/20261002', responses: { '/app/map/api/day/20261002': photoDay } });
  const photoMarkup = photoRes.elements['map-view-root'].innerHTML;
  const photoTime = photoRes.workspace.moment(photoDay.entries[0].arrival, '20261002');
  const openTime = photoRes.workspace.moment(photoDay.entries[1].arrival, '20261002');
  const says = (page, id) => shownText(page.elements['map-view-root'].querySelector('[data-map-entry="0"]')).includes(page.page.JournalI18n.render(`journal.window.map.window.explanation.${id}`));
  const timed = (markup) => markup.includes(`<span class="map-row-time">${photoTime}</span>`);
  assert.ok(timed(photoMarkup) && says(photoRes, 'from.a.photo'), 'photo visit renders single timestamp attribution');
  assert.ok(photoMarkup.includes('the photo&#39;s location is within 12 m'), 'photo explanation uses photo wording');
  const checkInDay = {
    ...photoDay,
    devices: [{ ...photoDay.devices[0], phrase: 'your check-in', word: 'check-in', word_key: 'check-in', platform: 'check_in' }],
    entries: [photoDay.entries[0]],
  };
  const checkInRes = await run({ pathname: '/app/map/20261002', responses: { '/app/map/api/day/20261002': checkInDay } });
  const checkInMarkup = checkInRes.elements['map-view-root'].innerHTML;
  assert.ok(checkInMarkup.includes('from your check-in<'), 'a check-in heads its own card');
  assert.ok(timed(checkInMarkup) && says(checkInRes, 'from.a.checkin'), 'a check-in is one moment, not a visit with an end');
  assert.ok(checkInMarkup.includes('the check-in&#39;s location is within 12 m'), 'a check-in explains its own margin');
  assert.ok(!/photo|your device\b|reported|1 visit/.test(checkInMarkup), 'a check-in is never a photo, a visit or a device report');
  const townDay = {
    ...checkInDay,
    accuracy: { installed: true },
    entries: [{ ...photoDay.entries[0], place: null, point: [39.75, -105.0, 5000], area: { label: 'near Denver, Colorado' } }],
  };
  const townRes = await run({ pathname: '/app/map/20261002', responses: { '/app/map/api/day/20261002': townDay } });
  const townMarkup = townRes.elements['map-view-root'].innerHTML;
  assert.ok(townMarkup.includes('may be a whole town or area') && !townMarkup.includes('5000'), 'a town is not given a made-up margin');
  assert.ok(photoMarkup.includes(`from ${openTime}`), 'open-ended visit uses plain wording instead of trailing ellipsis');
  assert.ok(!photoMarkup.includes(`${openTime}–…`), 'no trailing ellipsis on open-ended visit');

  const multiWeek = {
    start: '20260927',
    previous: '20260920',
    next: '20261004',
    days: [{
      day: '20260929',
      readings: 2,
      devices: ['iphone', 'ipad'],
      items: [
        { ...stayDay.entries[0], device: 0 },
        { ...stayDay.entries[0], device: 1 },
      ],
    }],
  };
  const weekRes = await run({ pathname: '/app/map/week/20260929', responses: { '/app/map/api/week/20260929': multiWeek } });
  const weekMarkup = weekRes.elements['map-view-root'].innerHTML;
  assert.ok(weekMarkup.includes('>iphone<') && weekMarkup.includes('>ipad<'), 'multi-device week rows distinguish reporting devices');

  const manyStays = Array.from({ length: 55 }, (_, i) => ({
    day: `202610${String((i % 28) + 1).padStart(2, '0')}`,
    start: { day: `202610${String((i % 28) + 1).padStart(2, '0')}`, clock: '09:00' },
    end: i === 54 ? { day: '20261027', clock: '09:00' } : null,
    kind: i === 54 ? 'photo' : i === 53 ? 'check_in' : 'reported',
  }));
  const busyPlace = {
    id: '0123456789ab',
    label: 'the reading room',
    owner_name: 'the reading room',
    name: 'the reading room',
    alias: 'home',
    hidden: false,
    area: { label: 'near Denver, Colorado' },
    words: null,
    dates: 28,
    first: '20261001',
    last: '20261028',
    night_dates: 0,
    stays: manyStays,
  };
  const placeRes = await run({ pathname: '/app/map/place/0123456789ab', responses: { '/app/map/api/place/0123456789ab': busyPlace } });
  const placeMarkup = placeRes.elements['map-view-root'].innerHTML;
  const nineClock = placeRes.workspace.moment({ day: '20261001', clock: '09:00' }, '20261001');
  assert.ok(spaced(placeMarkup).includes(`${spaced(nineClock)} · from a photo`), 'photo stay on place page shows single time and photo label');
  assert.ok(placeMarkup.includes('from a check-in'), 'check-in on place page has its own label');
  assert.ok(placeMarkup.includes(`<span>from ${nineClock}</span>`), 'open stay uses plain wording');
  const more = placeRes.elements['map-view-root'].querySelector('[data-place-stays-more]');
  assert.strictEqual(more.textContent, 'show more (15 left)', 'place page paginates stays at 40');
  more.click();
  const stayRows = placeRes.elements['map-view-root'].querySelectorAll('[data-place-stays-list] li');
  assert.strictEqual(stayRows.length, 55);
  assert.strictEqual(placeRes.document.activeElement, stayRows[40], 'focus moves on from the button that went');
});

test('calendar keydown End on month with today 20261015 and no later location lands on 20261015', async () => {
  const p = makeMonth(
    {
      '20261001': { items: [{ kind: 'visit', device: 0, arrival: { utc: '2026-10-01T10:00:00Z', clock: '10:00', day: '20261001' }, departure: { utc: '2026-10-01T11:00:00Z', clock: '11:00', day: '20261001' }, point: [39.75, -105.0, 40] }] },
    },
    { today: '20261015' }
  );
  const { elements } = await run({ pathname: '/app/map/month/202610', responses: { '/app/map/api/month/202610': p } });
  const calEl = elements['map-view-root'].querySelector('[data-map-month-cal]');
  assert.ok(calEl.listeners['keydown']?.length > 0);
  calEl.listeners['keydown'][0]({ key: 'End', preventDefault() {} });
  const zeroButtons = elements['map-view-root'].querySelectorAll('[data-map-month-cal] button[tabindex="0"]');
  assert.strictEqual(zeroButtons.length, 1);
  assert.strictEqual(zeroButtons[0].getAttribute('data-day'), '20261015');
});

test('month area is the resolution 8 cell of the stop, and a hex draws six corners', async () => {
  const p = makeMonth({
    '20261001': {
      items: [
        { kind: 'visit', device: 0, arrival: { utc: '2026-10-01T10:00:00Z', clock: '10:00', day: '20261001' }, departure: { utc: '2026-10-01T11:00:00Z', clock: '11:00', day: '20261001' }, point: [39.75, -105.0, 40] },
      ],
    },
  });
  const { elements } = await run({ pathname: '/app/map/month/202610', responses: { '/app/map/api/month/202610': p } });
  const cell = h3.latLngToCell(39.75, -105, 8);
  const poly = elements['map-view-root'].querySelector('[data-map-month-svg] [data-cell]');
  assert.strictEqual(poly.getAttribute('data-cell'), cell);
  assert.strictEqual(poly.getAttribute('points').trim().split(/\s+/).length, 6);
});

test('a stop far from the others leaves the near stop in the same area', async () => {
  const near = { kind: 'visit', device: 0, arrival: { utc: '2026-10-01T10:00:00Z', clock: '10:00', day: '20261001' }, departure: { utc: '2026-10-01T11:00:00Z', clock: '11:00', day: '20261001' }, point: [39.75, -105.0, 40] };
  const far = { kind: 'visit', device: 0, area: { label: 'Far, Elsewhere' }, arrival: { utc: '2026-10-08T10:00:00Z', clock: '10:00', day: '20261008' }, departure: { utc: '2026-10-08T11:00:00Z', clock: '11:00', day: '20261008' }, point: [51.5, -0.12, 40] };
  const alone = makeMonth({ '20261001': { items: [near] } });
  const both = makeMonth({ '20261001': { items: [near] }, '20261008': { items: [far] } });
  const a = await run({ pathname: '/app/map/month/202610', responses: { '/app/map/api/month/202610': alone } });
  const b = await run({ pathname: '/app/map/month/202610', responses: { '/app/map/api/month/202610': both } });
  const cell = h3.latLngToCell(39.75, -105, 8);
  const cells = (res) => [...res.elements['map-view-root'].querySelectorAll('[data-map-month-svg] [data-cell]')].map((el) => el.getAttribute('data-cell'));
  assert.deepEqual(cells(a), [cell]);
  assert.ok(cells(b).includes(cell));
});

test('a pentagon draws five corners', async () => {
  const pent = h3.getPentagons(8)[0];
  const [lat, lon] = h3.cellToLatLng(pent);
  const p = makeMonth({
    '20261001': {
      items: [
        { kind: 'visit', device: 0, arrival: { utc: '2026-10-01T10:00:00Z', clock: '10:00', day: '20261001' }, departure: { utc: '2026-10-01T11:00:00Z', clock: '11:00', day: '20261001' }, point: [lat, lon, 40] },
      ],
    },
  });
  const { elements } = await run({ pathname: '/app/map/month/202610', responses: { '/app/map/api/month/202610': p } });
  const poly = elements['map-view-root'].querySelector('[data-map-month-svg] [data-cell]');
  assert.strictEqual(poly.getAttribute('data-cell'), pent);
  assert.strictEqual(poly.getAttribute('points').trim().split(/\s+/).length, 5);
});

// A month whose areas span about 90 km north to south: a busy area A, two
// areas beside it in the same resolution 7 parent, and one area 44 km north
// and one 44 km south. The fitted view holds the areas near A; show all holds
// the whole month, where a 1 km area is too small to see.
function wideMonth() {
  const visit = (day, [lat, lon], hh = '10') => ({
    kind: 'visit', device: 0, area: { label: `Area ${lat.toFixed(3)}` },
    arrival: { utc: `2026-10-${day.slice(6)}T${hh}:00:00Z`, clock: `${hh}:00`, day },
    departure: { utc: `2026-10-${day.slice(6)}T${hh}:30:00Z`, clock: `${hh}:30`, day },
    point: [lat, lon, 40],
  });
  const a = h3.latLngToCell(39.75, -105, 8);
  const p7 = h3.cellToParent(a, 7);
  const [b, c] = h3.cellToChildren(p7, 8).filter((x) => x !== a);
  const north = h3.latLngToCell(40.15, -105, 8);
  const south = h3.latLngToCell(39.35, -105, 8);
  const at = (cell) => h3.cellToLatLng(cell);
  const month = makeMonth({
    '20261001': { items: [visit('20261001', at(a)), visit('20261001', at(b), '12')] },
    '20261002': { items: [visit('20261002', at(a)), visit('20261002', at(c), '12')] },
    '20261005': { items: [visit('20261005', at(north))] },
    '20261006': { items: [visit('20261006', at(south))] },
  });
  return { month, a, b, c, p7, north, south };
}

function monthPolys(elements) {
  return elements['map-view-root'].querySelectorAll('[data-map-month-svg] polygon').map((el) => ({
    el,
    cell: el.getAttribute('data-cell'),
    parent: el.getAttribute('data-parent'),
    res: el.getAttribute('data-res'),
    cls: el.getAttribute('class'),
    pts: el.getAttribute('points').trim().split(/\s+/).map((p) => p.split(',').map(Number)),
  }));
}

function monthLabel(elements) {
  return elements['map-view-root'].querySelector('[data-map-month-svg] svg').getAttribute('aria-label');
}

function areasList(elements) {
  const root = elements['map-view-root'];
  return root.querySelector('[data-map-month-areas-sum]').textContent + root.querySelector('[data-map-month-areas]').innerHTML;
}

test('a 1 km area too small to see draws its fixed parent cell, on its own boundary, and the list stays at 1 km', async () => {
  const { month, a, b, c, p7, north, south } = wideMonth();
  const { elements } = await run({ pathname: '/app/map/month/202610', responses: { '/app/map/api/month/202610': month } });
  const listFitted = areasList(elements);

  // The fitted view draws the 1 km areas themselves, as before.
  const fitted = monthPolys(elements);
  assert.ok(fitted.length > 0);
  assert.ok(fitted.every((p) => p.cell && !p.parent));
  assert.ok(monthLabel(elements).includes('each about 1 km across. the same areas are listed'));

  // Show all: every area becomes its parent, drawn once.
  elements['map-view-root'].querySelector('[data-map-month-outside]').click();
  const drawn = monthPolys(elements);
  const res = Number(drawn[0].res);
  assert.ok(res < 8, 'a wide view draws parent cells');
  assert.ok(drawn.every((p) => Number(p.res) === res), 'one resolution at a time');
  const want = [...new Set([a, b, c, north, south].map((x) => h3.cellToParent(x, res)))].sort();
  assert.deepEqual(drawn.map((p) => p.parent).sort(), want, 'each parent drawn once, so none overlaps another');
  assert.ok(drawn.some((p) => p.parent === h3.cellToParent(p7, res) && !p.cell), 'the parent of three areas stands for all three');
  assert.ok(monthLabel(elements).includes(`${drawn.length} shaded areas`));
  assert.ok(monthLabel(elements).includes('holding the 5 areas listed under areas this month'));
  assert.ok(!monthLabel(elements).includes('drawn larger'));

  // Every corner is the parent's own boundary under one projection for the
  // whole map (x from longitude, y from latitude), so nothing is scaled
  // around its centre, and every ring reaches 8 px.
  const corners = drawn.flatMap((p) => h3.cellToBoundary(p.parent).map(([lat, lon], i) => ({ lat, lon, x: p.pts[i][0], y: p.pts[i][1] })));
  const fitAxis = (us, vs) => {
    const mu = us.reduce((s, u) => s + u, 0) / us.length, mv = vs.reduce((s, v) => s + v, 0) / vs.length;
    const slope = us.reduce((s, u, i) => s + (u - mu) * (vs[i] - mv), 0) / us.reduce((s, u) => s + (u - mu) ** 2, 0);
    return (u) => mv + slope * (u - mu);
  };
  const xOf = fitAxis(corners.map((q) => q.lon), corners.map((q) => q.x));
  const yOf = fitAxis(corners.map((q) => q.lat), corners.map((q) => q.y));
  for (const q of corners) {
    assert.ok(Math.abs(xOf(q.lon) - q.x) < 0.2 && Math.abs(yOf(q.lat) - q.y) < 0.2, `corner off its boundary by ${Math.abs(xOf(q.lon) - q.x)}, ${Math.abs(yOf(q.lat) - q.y)} px`);
  }
  for (const p of drawn) {
    const xs = p.pts.map((q) => q[0]), ys = p.pts.map((q) => q[1]);
    assert.ok(Math.max(Math.max(...xs) - Math.min(...xs), Math.max(...ys) - Math.min(...ys)) >= 8);
  }
  assert.strictEqual(areasList(elements), listFitted, 'the areas list and its counts do not move with the drawing');

  // A list choice and a day both show on the parent that holds them.
  elements['map-view-root'].querySelector(`[data-map-month-areas] [data-cell="${b}"]`).click();
  const chosen = monthPolys(elements).filter((p) => p.cls.split(' ').includes('sel'));
  assert.deepEqual(chosen.map((p) => p.parent), [h3.cellToParent(b, res)]);
  assert.ok(elements['map-view-root'].querySelector('[data-map-month-detail]').innerHTML.includes('an area about 1 km across'));
  elements['map-view-root'].querySelector('[data-map-month-cal] button[data-day="20261006"]').click();
  const ringed = monthPolys(elements).filter((p) => p.cls.split(' ').includes('ring'));
  assert.deepEqual(ringed.map((p) => p.parent), [h3.cellToParent(south, res)]);
  assert.ok(monthPolys(elements).filter((p) => p.parent !== ringed[0].parent).every((p) => p.cls.split(' ').includes('dim')));
  assert.strictEqual(areasList(elements).replace(/aria-pressed="(true|false)"/g, ''), listFitted.replace(/aria-pressed="(true|false)"/g, ''));
});

test('a parent of one area chooses it, and a parent of several zooms to them', async () => {
  const { month, a, b, c, p7, north } = wideMonth();
  const { elements } = await run({ pathname: '/app/map/month/202610', responses: { '/app/map/api/month/202610': month } });
  const listFitted = areasList(elements);
  elements['map-view-root'].querySelector('[data-map-month-outside]').click();
  const res = Number(monthPolys(elements)[0].res);

  monthPolys(elements).find((p) => p.parent === h3.cellToParent(north, res)).el.click();
  assert.ok(elements['map-view-root'].querySelector('[data-map-month-detail]').innerHTML.includes('an area about 1 km across'));
  assert.strictEqual(elements['map-view-root'].querySelector(`[data-map-month-areas] [data-cell="${north}"]`).getAttribute('aria-pressed'), 'true');

  monthPolys(elements).find((p) => p.parent === h3.cellToParent(p7, res)).el.click();
  const zoomed = monthPolys(elements);
  assert.ok(zoomed.every((p) => p.cell && !p.parent), 'zoomed in, the 1 km areas are drawn again');
  for (const x of [a, b, c]) assert.ok(zoomed.some((p) => p.cell === x));
  assert.ok(monthLabel(elements).includes('each about 1 km across'));
  assert.strictEqual(areasList(elements).replace(/aria-pressed="(true|false)"/g, ''), listFitted.replace(/aria-pressed="(true|false)"/g, ''));
});

test('month with a stop and no location grid shows the month error', async () => {
  const p = makeMonth({
    '20261001': {
      items: [
        { kind: 'visit', device: 0, arrival: { utc: '2026-10-01T10:00:00Z', clock: '10:00', day: '20261001' }, departure: { utc: '2026-10-01T11:00:00Z', clock: '11:00', day: '20261001' }, point: [39.75, -105.0, 40] },
      ],
    },
  });
  const { elements } = await run({ pathname: '/app/map/month/202610', responses: { '/app/map/api/month/202610': p }, withGrid: false });
  const root = elements['map-view-root'];
  assert.ok(root.querySelector('[data-map-page-body]').textContent.replaceAll('&#39;', "'").includes("couldn't open this month's location."));
  assert.strictEqual(root.querySelector('h1').textContent, 'October 2026');
});

function flush() {
  return new Promise((resolve) => setTimeout(resolve, 0));
}

test('the script only registers, and a dispose removes the map', async () => {
  assert.ok(source.includes('SolViews.register("map"'));
  assert.ok(!source.includes('createViewReady'));
  assert.ok(!source.includes('location.replace'));
  const viewed = await run({
    pathname: '/app/map/20261002',
    responses: { '/app/map/api/day/20261002': day },
    withLeaflet: true,
  });
  assert.strictEqual(viewed.calls.removed, 0);
  assert.strictEqual(viewed.calls.fitBounds, 1);
  assert.ok(viewed.workspace && typeof viewed.workspace.monthModel === 'function');
  viewed.ctx.teardown();
  assert.strictEqual(viewed.calls.removed, 1);
  assert.strictEqual(viewed.page.__mapWorkspace, undefined);
  assert.strictEqual((viewed.listeners.window.pointermove || []).length, 0);
  assert.strictEqual((viewed.listeners.document.keydown || []).length, 0);
});

test('a month redraw does not add window listeners, and dispose drops them', async () => {
  const p = makeMonth({
    '20261001': {
      items: [
        { kind: 'visit', device: 0, arrival: { utc: '2026-10-01T10:00:00Z', clock: '10:00', day: '20261001' }, departure: { utc: '2026-10-01T11:00:00Z', clock: '11:00', day: '20261001' }, point: [39.75, -105.0, 40] },
      ],
    },
  });
  const made = ResizeObserver.made || 0;
  const month = await run({ pathname: '/app/map/month/202610', responses: { '/app/map/api/month/202610': p } });
  assert.strictEqual(month.listeners.window.pointermove.length, 1);
  assert.strictEqual(month.listeners.window.pointerup.length, 1);
  assert.strictEqual(month.listeners.document.keydown.length, 1);
  assert.strictEqual(ResizeObserver.made - made, 1);
  const zoom = month.elements['map-view-root'].querySelector('[data-map-month-zoom="in"]');
  assert.ok(zoom, 'the month has a zoom control');
  zoom.click();
  assert.strictEqual(month.listeners.window.pointermove.length, 1);
  assert.strictEqual(month.listeners.document.keydown.length, 1);
  assert.strictEqual(ResizeObserver.made - made, 1);
  await month.workspace.renderMonth(p);
  assert.strictEqual(month.listeners.window.pointermove.length, 1);
  assert.strictEqual(month.listeners.window.pointerup.length, 1);
  assert.strictEqual(month.listeners.document.keydown.length, 1);
  assert.strictEqual(ResizeObserver.made - made, 2);
  month.ctx.teardown();
  assert.strictEqual(month.listeners.window.pointermove.length, 0);
  assert.strictEqual(month.listeners.window.pointerup.length, 0);
  assert.strictEqual(month.listeners.document.keydown.length, 0);
});

test('a day step drops the previous day, including a late answer', async () => {
  let releaseOld;
  const oldDay = new Promise((resolve) => { releaseOld = resolve; });
  const next = {
    ...day,
    day: '20261003',
    entries: [{ ...day.entries[1], area: { label: 'near Boulder, Colorado' } }],
  };
  const viewed = await run({
    pathname: '/app/map/20261002',
    responses: {
      '/app/map/api/day/20261002': oldDay,
      '/app/map/api/day/20261003': next,
    },
    withLeaflet: true,
  });
  assert.ok(!viewed.elements['map-view-root'].innerHTML.includes('the day, in order'));
  const pending = viewed.step('20261003');
  await flush();
  await flush();
  assert.ok(viewed.elements['map-view-root'].innerHTML.includes('near Boulder, Colorado'));
  assert.ok(!('data-map-page' in viewed.elements['map-shell'].attributes));
  releaseOld(day);
  await oldDay;
  await flush();
  assert.ok(viewed.elements['map-view-root'].innerHTML.includes('near Boulder, Colorado'));
  assert.ok(!viewed.elements['map-view-root'].innerHTML.includes('Golden'));
  await pending;
});

test('leaving a week for a day removes the page shell and draws that day', async () => {
  const week = { start: '20260927', previous: null, next: null, days: [
    { day: '20261002', readings: 1, devices: ['iphone'], items: [] },
  ] };
  const viewed = await run({
    pathname: '/app/map/week/20261002',
    responses: {
      '/app/map/api/week/20261002': week,
      '/app/map/api/day/20261002': day,
    },
    withLeaflet: true,
  });
  assert.ok('data-map-page' in viewed.elements['map-shell'].attributes);
  assert.strictEqual(viewed.calls.fitBounds, 0);
  await viewed.step('20261002');
  await flush();
  await flush();
  assert.ok(!('data-map-page' in viewed.elements['map-shell'].attributes));
  assert.ok(viewed.elements['map-view-root'].innerHTML.includes('the day, in order'));
  assert.strictEqual(viewed.calls.fitBounds, 1);
});

// Opening a day from another page of the map removes the link that had
// focus. Focus goes to the workspace at once, then to the day's heading.
async function arrivalFocus(pathname, responses, linkOf) {
  const viewed = await run({
    pathname,
    responses: { ...responses, '/app/map/api/day/20261002': day },
  });
  const link = linkOf(viewed);
  assert.ok(link && link.tagName === 'A', 'the page has the link opening the day removes');
  link.focus();
  const main = viewed.elements['main-content'];
  const drawn = [];
  const { focus } = main;
  main.focus = function (...args) { drawn.push(link.isConnected); return focus.apply(this, args); };
  viewed.step('20261002');
  assert.strictEqual(viewed.document.activeElement, link, 'nothing moves until the day has been read');
  await flush();
  await flush();
  assert.deepStrictEqual(drawn, [true], 'focus leaves the link before it is removed');
  const heading = viewed.elements['map-view-root'].querySelector('h2');
  assert.strictEqual(heading && heading.textContent, 'the day, in order');
  assert.strictEqual(viewed.document.activeElement, heading, 'the day heading takes focus');
  assert.notStrictEqual(viewed.document.activeElement, viewed.document.body);
}

test('leaving a week for a day focuses the day heading, never the document', async () => {
  const week = { start: '20260927', previous: null, next: null, days: [
    { day: '20261002', readings: 1, devices: ['iphone'], items: [] },
  ] };
  await arrivalFocus('/app/map/week/20261002', { '/app/map/api/week/20261002': week },
    (viewed) => viewed.elements['map-view-root'].querySelector('a[href="/app/map/20261002"]'));
});

test('leaving a month for a day focuses the day heading, never the document', async () => {
  const month = makeMonth({
    '20261002': {
      items: [
        { kind: 'visit', device: 0, area: { label: 'near Denver, Colorado' },
          arrival: { utc: '2026-10-02T16:00:00Z', clock: '10:00', day: '20261002' },
          departure: { utc: '2026-10-02T17:00:00Z', clock: '11:00', day: '20261002' },
          point: [39.75, -105.0, 40] },
      ],
    },
  });
  await arrivalFocus('/app/map/month/202610', { '/app/map/api/month/202610': month }, (viewed) => {
    const button = viewed.elements['map-view-root'].querySelector('[data-map-month-cal] button[data-day="20261002"]');
    assert.ok(button, 'the month has the day');
    button.click();
    return viewed.elements['map-view-root'].querySelector('a[href="/app/map/20261002"]');
  });
});

test('leaving places for a day focuses the day heading, never the document', async () => {
  const place = {
    id: '0123456789ab', label: 'the reading room', owner_name: 'the reading room', name: 'the reading room',
    alias: '', hidden: false, area: { label: 'near Denver, Colorado' }, words: null, dates: 1, first: '20261002',
    last: '20261002', night_dates: 0, stays: [],
  };
  await arrivalFocus('/app/map/places', { '/app/map/api/places': { places: [place] } },
    (viewed) => viewed.elements['map-view-root'].querySelector('a[href="/app/map/place/0123456789ab"]'));
});

test('leaving a place for a day focuses the day heading, never the document', async () => {
  const place = {
    id: '0123456789ab', label: 'the reading room', owner_name: 'the reading room', name: 'the reading room',
    alias: '', hidden: false, area: { label: 'near Denver, Colorado' }, words: null, dates: 1, first: '20261002',
    last: '20261002', night_dates: 0, stays: [{ day: '20261002', start: '21:00', end: '07:00', kind: 'reported' }],
  };
  await arrivalFocus('/app/map/place/0123456789ab', { '/app/map/api/place/0123456789ab': place },
    (viewed) => viewed.elements['map-view-root'].querySelector('a[href="/app/map/20261002"]'));
});

test('a date step does not move focus', async () => {
  const viewed = await run({
    pathname: '/app/map/20261002',
    responses: {
      '/app/map/api/day/20261002': day,
      '/app/map/api/day/20261003': { ...day, day: '20261003' },
    },
  });
  const pin = new DOMNode('button');
  pin.focus();
  await viewed.step('20261003');
  await flush();
  await flush();
  assert.strictEqual(viewed.document.activeElement, pin, 'a day step leaves focus alone');
  assert.ok(viewed.elements['map-view-root'].innerHTML.includes('the day, in order'));
});

test('a date step from the focused day heading focuses the new day heading, never the document', async () => {
  const viewed = await run({
    pathname: '/app/map/20261002',
    responses: {
      '/app/map/api/day/20261002': day,
      '/app/map/api/day/20261003': { ...day, day: '20261003' },
    },
  });
  // An arrival left focus on the heading. A tap on date-nav's arrow that
  // doesn't focus the arrow (mobile WebKit, Safari) leaves it there.
  const before = viewed.elements['map-view-root'].querySelector('h2');
  assert.ok(before, 'the day has its heading');
  before.focus();
  viewed.step('20261003');
  assert.strictEqual(viewed.document.activeElement, before, 'nothing moves until the day has been read');
  await flush();
  await flush();
  const heading = viewed.elements['map-view-root'].querySelector('h2');
  assert.strictEqual(heading && heading.textContent, 'the day, in order');
  assert.notStrictEqual(heading, before, 'the step drew a new heading');
  assert.strictEqual(viewed.document.activeElement, heading, 'the new day heading takes focus');
  assert.notStrictEqual(viewed.document.activeElement, viewed.document.body);
});

test('a day that fails to open leaves the week, and focus, where they were', async () => {
  const week = { start: '20260927', previous: null, next: null, days: [
    { day: '20261002', readings: 1, devices: ['iphone'], items: [] },
  ] };
  const viewed = await run({
    pathname: '/app/map/week/20261002',
    responses: { '/app/map/api/week/20261002': week },
  });
  const link = viewed.elements['map-view-root'].querySelector('a[href="/app/map/20261002"]');
  link.focus();
  assert.strictEqual(await viewed.step('20261002'), 'failed');
  await flush();
  assert.ok(viewed.document.activeElement === link);
  assert.ok(viewed.elements['map-view-root'].querySelector('a[href="/app/map/20261002"]') === link);
  assert.ok(!viewed.elements['map-state-gate'].innerHTML.includes('<error>'));
});

test('an accuracy poll stops when the day changes and when the view is disposed', async () => {
  const downloading = {
    ...day,
    accuracy: { job: { state: 'downloading', received: 1, total: 2 }, installed: null, offered: null, current: false, attributions: [] },
  };
  const stepped = await run({
    pathname: '/app/map/20261002',
    responses: {
      '/app/map/api/day/20261002': downloading,
      '/app/map/api/day/20261003': { ...day, day: '20261003', accuracy: { job: { state: 'idle' } } },
      '/app/map/api/accuracy': { job: { state: 'idle' }, installed: null },
    },
  });
  const left = await run({
    pathname: '/app/map/20261002',
    responses: {
      '/app/map/api/day/20261002': downloading,
      '/app/map/api/accuracy': { job: { state: 'idle' }, installed: null },
    },
  });
  assert.deepStrictEqual([stepped.ctx.polls.size, left.ctx.polls.size], [1, 1]);
  await stepped.step('20261003');
  await flush();
  left.ctx.teardown();
  assert.deepStrictEqual([stepped.ctx.polls.size, left.ctx.polls.size], [0, 0]);
});

test('a download whose reply is lost is sent once, and the card shows what the journal has', async () => {
  const idle = { job: { state: 'idle' }, installed: null, offered: { version: 'v1', size_bytes: 1.4e9, files: ['venues.slpk'] }, current: false, attributions: [] };
  let now = idle;
  const view = await run({
    pathname: '/app/map/20261002',
    responses: {
      '/app/map/api/day/20261002': { ...day, accuracy: idle },
      '/app/map/api/accuracy': () => now,
      'POST /app/map/api/accuracy/download': () => {
        now = { ...idle, job: { state: 'downloading', received: 1e8, total: 1.4e9 } };
        throw new Error('offline');
      },
    },
  });
  const button = (action) => view.elements['map-view-root'].querySelector(`[data-accuracy="${action}"]`);
  const pressed = button('download');
  pressed.click();
  pressed.click();
  await flush();
  await flush();
  assert.strictEqual(view.fetched.filter((one) => one.startsWith('POST')).length, 1);
  assert.strictEqual(view.ctx.polls.size, 1, 'and the download is followed');
});

const PLACE = {
  id: '0123456789ab', label: 'the reading room', owner_name: 'the reading room', name: 'the reading room',
  alias: null, hidden: false, area: { label: 'near Denver, Colorado' }, words: null, dates: 1, first: '20261002',
  last: '20261002', night_dates: 0, stays: [],
};
const PLACE_URL = '/app/map/api/place/0123456789ab';
const refuse = (reasonCode) => () => { throw Object.assign(new Error(reasonCode), { reasonCode }); };

async function savePlace(responses, clock = null) {
  const view = await run({ pathname: '/app/map/place/0123456789ab', clock, responses: { [PLACE_URL]: PLACE, ...responses } });
  view.save = async (name) => {
    const form = view.elements['map-view-root'].querySelector('[data-place-form]');
    form.elements.name.value = name;
    const sent = form.listeners.submit[0]({ preventDefault() {} });
    await flush();
    return sent;
  };
  view.status = () => view.elements['map-view-root'].querySelector('[data-place-status]').textContent;
  view.sent = () => view.fetched.filter((one) => one.startsWith('POST')).length;
  return view;
}

test('month counts each literal place name and keeps the first label for its most frequent name', async () => {
  for (const name of ['constructor', 'toString', '__proto__']) {
    const visit = (date, hour, label) => ({
      ...day.entries[0], arrival: time(hour + ':00', date), departure: time(hour + ':20', date),
      place_ref: { owner_name: name }, area: { label },
    });
    const data = makeMonth({
      '20261001': { items: [visit('20261001', '11', 'one'), visit('20261001', '12', 'two')] },
      '20261002': { items: [visit('20261002', '11', 'three')] },
    });
    const view = await run({ pathname: '/app/map/month/202610', responses: { '/app/map/api/month/202610': data } });
    const [area] = view.workspace.monthModel(data).choices[0].areas;
    assert.strictEqual(area.names[0].words, name);
    assert.strictEqual(area.names[0].days, 2);
    assert.strictEqual(area.label, 'one');
    assert.ok(view.elements['map-view-root'].innerHTML.includes(name));
  }
});

test('the map pin offer follows stops in the displayed month, including those not drawn', async () => {
  const stop = day.entries[0];
  const crossing = end => makeMonth({}, { before: { items: [{
    ...stop, arrival: time('23:00', '20260930'), departure: time(end, '20261001'),
  }] } });
  for (const [data, mode] of [
    [makeMonth(), null],
    [makeMonth({}, { journal_has_location: false }), null],
    [makeMonth({ '20261002': { items: [] } }), 'location'],
    [makeMonth({ '20261002': { items: [stop] } }), 'places'],
    [makeMonth({ '20261002': { items: [{ ...stop, on_map: false }] } }), 'places'],
    [makeMonth({ '20261002': { items: [{ ...stop, point: [39.75, -105, 2000] }] } }), 'places'],
    [crossing('00:01'), 'places'],
    [crossing('00:00'), null],
  ]) {
    const view = await run({ pathname: '/app/map/month/202610', responses: {
      '/app/map/api/month/202610': data, '/app/map/api/index': {},
    } });
    const offer = view.elements['map-pin-offer'];
    assert.strictEqual(view.ctx.state, mode ? 'content' : 'empty');
    if (!mode) {
      assert.ok(offer.hidden && !offer.options);
      continue;
    }
    const key = mode === 'places' ? 'journal.window.pin.offer.map.text' : 'journal.window.pin.offer.map.location.text';
    assert.strictEqual(offer.options.view, 'map');
    assert.strictEqual(offer.options.message, view.page.JournalI18n.render(key));
    assert.ok(!view.elements['map-view-root'].querySelector('[data-map-month-empty]'));
  }
});

test('a staged day and a names refresh both pause on an unreadable place list and retry the day', async () => {
  for (const step of [true, false]) {
    const first = '/app/map/api/day/20261002';
    const target = step ? '/app/map/api/day/20261003' : first;
    const responses = {
      [first]: { ...day, accuracy: { installed: null, job: { state: 'downloading' }, attributions: [] } },
      '/app/map/api/accuracy': { job: { state: 'idle' }, installed: { venues: true }, attributions: [] },
    };
    const view = await run({ pathname: '/app/map/20261002', responses });
    responses[target] = refuse('places_unavailable');
    if (step) assert.strictEqual(await view.step('20261003'), 'committed');
    else await Promise.all([...view.ctx.polls].map(fn => fn()));
    await flush();
    assert.ok(view.elements['map-view-root'].hidden);
    assert.ok(view.elements['map-pin-offer'].hidden);
    responses[target] = { ...day, day: target.slice(-8) };
    view.elements['map-state-gate'].querySelector('.surface-state-retry').click();
    await flush();
    assert.strictEqual(view.fetched.at(-1), target);
    assert.ok(!view.elements['map-view-root'].hidden);
  }
});

test('a saved edit without a refreshed place offers a read without a second write', async () => {
  let resolve;
  let read = () => PLACE;
  const view = await savePlace({
    [PLACE_URL]: () => read(),
    [`POST ${PLACE_URL}`]: () => new Promise(done => { resolve = done; }),
  });
  const sent = view.save('home desk');
  await flush();
  resolve({ saved: true, reason_code: 'places_unavailable', detail: 'invalid data' });
  await sent;
  assert.ok(!leaves(view).unfinished);
  const root = view.elements['map-view-root'];
  const offer = view.elements['map-pin-offer'];
  const receipt = view.page.JournalI18n.render('journal.window.map.place.saved.unavailable');
  assert.ok(!root.querySelector('[data-place-refresh]').hidden);
  assert.strictEqual(view.status(), receipt);
  assert.ok(offer.hidden);
  const button = root.querySelector('[data-place-reload]');
  read = () => { throw Object.assign(new Error(), { reasonCode: 'places_unavailable', serverMessage: 'list error' }); };
  button.click();
  await flush();
  assert.strictEqual(view.status(), receipt);
  assert.strictEqual(root.querySelector('[data-place-read-error]').textContent, 'list error');
  assert.ok(offer.hidden);
  read = () => ({ ...PLACE, name: 'home desk', label: 'home desk' });
  button.click();
  await flush();
  assert.strictEqual(view.sent(), 1);
  assert.deepStrictEqual(view.fetched.slice(-2), [PLACE_URL, PLACE_URL]);
  assert.ok(!offer.hidden);
  assert.strictEqual(root.querySelector('[data-place-form]').elements.name.value, 'home desk');
});

test('a late saved acknowledgement leaves a newer draft unfinished even when it matches the original name', async () => {
  let resolve;
  const view = await savePlace({ [`POST ${PLACE_URL}`]: () => new Promise(done => { resolve = done; }) });
  const sent = view.save('home desk');
  await flush();
  const form = view.elements['map-view-root'].querySelector('[data-place-form]');
  form.elements.name.value = PLACE.name;
  resolve({ saved: true, reason_code: 'unknown_place' });
  await sent;
  assert.strictEqual(leaves(view).state.typed.name, PLACE.name);
  assert.ok(leaves(view).unfinished);
  assert.strictEqual(view.status(), '');
});

test('a place saved without saying so is shown as saved, and sent once', async () => {
  let now = PLACE;
  const view = await savePlace({
    [PLACE_URL]: () => now,
    [`POST ${PLACE_URL}`]: () => { now = { ...PLACE, name: 'home desk', label: 'home desk' }; refuse('area_names_unavailable')(); },
  });
  await view.save('home desk');
  assert.strictEqual(view.status(), view.page.JournalI18n.render('journal.window.map.visible.text.saved'));
  assert.strictEqual(view.sent(), 1);
});

test('a place edit says it failed only when it was refused', async () => {
  const view = await savePlace({ [`POST ${PLACE_URL}`]: refuse('place_edit_failed') });
  await view.save('home desk');
  assert.strictEqual(view.status(), view.page.SolWrites.unsettledText('unconfirmed'));
  // A value set twice is set once, so the owner isn't asked.
  await view.save('home desk');
  assert.strictEqual(view.sent(), 2);
  assert.strictEqual(view.questions.length, 0);

  const refused = await savePlace({ [`POST ${PLACE_URL}`]: refuse('invalid_place_edit') });
  const reads = refused.fetched.length;
  await refused.save('home desk');
  assert.strictEqual(refused.status(), refused.page.JournalI18n.render('journal.window.map.visible.text.that.change.couldn.t.be.saved'));
  assert.strictEqual(refused.fetched.length, reads + 1);
});

test('a name typed while an earlier one is being saved stays, whatever becomes of that one', async () => {
  for (const answer of ['saved', 'refused']) {
    let reply;
    const view = await savePlace({
      [`POST ${PLACE_URL}`]: () => new Promise((resolve, reject) => {
        reply = () => (answer === 'saved' ? resolve({ ...PLACE, name: 'home desk', label: 'home desk' })
          : reject(Object.assign(new Error('no'), { reasonCode: 'invalid_place_edit' })));
      }),
    });
    const form = view.elements['map-view-root'].querySelector('[data-place-form]');
    const sent = view.save('home desk');
    await flush();
    form.elements.name.value = 'the long table';
    reply();
    await sent;
    await flush();
    assert.ok(form === view.elements['map-view-root'].querySelector('[data-place-form]'), answer);
    assert.strictEqual(form.elements.name.value, 'the long table', answer);
    assert.strictEqual(view.status() === '', answer === 'saved', 'the newer name is not said to be saved');
  }
});

for (const ends of ['saved', 'refused', 'out for good']) {
  test(`a place saved twice before its answer is sent once, and after a lock another name waits for it: ${ends}`, async () => {
    const replies = [];
    const clock = makeClock();
    const view = await savePlace({
      [`POST ${PLACE_URL}`]: () => new Promise((resolve, reject) => { replies.push({ resolve, reject }); }),
    }, clock);
    const { SolWrites, JournalI18n } = view.page;
    view.save('home desk');
    await flush();
    view.save('home desk');
    await flush();
    assert.strictEqual(view.sent(), 1);
    SolWrites.lock();
    [...(view.page._listeners['sol-dashboard-unlocked'] || [])].forEach((fn) => fn());
    await flush();
    assert.strictEqual(view.status(), SolWrites.unsettledText('unconfirmed'));
    // What was being saved isn't known any more, so the next press asks first.
    view.page.SolQuestion.ask = async () => true;
    view.save('the long table');
    await flush();
    await flush();
    assert.strictEqual(view.sent(), 1, 'nothing passes the one that is out');
    if (ends === 'out for good') {
      clock.advance(31000);
      await flush();
      assert.strictEqual(view.status(), SolWrites.unsettledText('not_sent'));
    }
    if (ends === 'saved') replies[0].resolve({ ...PLACE, name: 'home desk', label: 'home desk' });
    else replies[0].reject(Object.assign(new Error('no'), { reasonCode: 'invalid_place_edit' }));
    await flush();
    await flush();
    if (ends === 'out for good') {
      assert.strictEqual(view.sent(), 1, 'nothing goes by itself');
      view.save('the long table');
      await flush();
      await flush();
    }
    assert.strictEqual(view.sent(), 2);
    replies[1].resolve({ ...PLACE, name: 'the long table', label: 'the long table' });
    await flush();
    assert.strictEqual(view.status(), JournalI18n.render('journal.window.map.visible.text.saved'));
  });
}

test('a place save that ends unconfirmed after a day step is said over the day', async () => {
  let fail;
  const view = await savePlace({
    [`POST ${PLACE_URL}`]: () => new Promise((_, reject) => { fail = () => reject(new Error('offline')); }),
    '/app/map/api/day/20261002': day,
  });
  const sent = view.save('home desk');
  await flush();
  await view.step('20261002');
  fail();
  await sent;
  await flush();
  assert.strictEqual(view.notices[0].title, view.page.SolWrites.unsettledText('unconfirmed'));
  assert.strictEqual(view.notices[0].action, '/app/map/place/0123456789ab');
});

test('a place save in flight is not drawn after a day step or after leaving', async () => {
  const place = {
    id: '0123456789ab', label: 'the reading room', owner_name: 'the reading room', name: 'the reading room',
    alias: '', hidden: false, area: { label: 'near Denver, Colorado' }, words: null, dates: 1, first: '20261002',
    last: '20261002', night_dates: 0, stays: [],
  };
  let releaseStep;
  let releaseLeave;
  const stepSave = new Promise((resolve) => { releaseStep = resolve; });
  const leaveSave = new Promise((resolve) => { releaseLeave = resolve; });
  const stepped = await run({
    pathname: '/app/map/place/0123456789ab',
    responses: {
      '/app/map/api/place/0123456789ab': place,
      'POST /app/map/api/place/0123456789ab': stepSave,
      '/app/map/api/day/20261002': day,
    },
  });
  const left = await run({
    pathname: '/app/map/place/0123456789ab',
    responses: {
      '/app/map/api/place/0123456789ab': place,
      'POST /app/map/api/place/0123456789ab': leaveSave,
    },
  });
  const submit = (view, marker) => {
    const form = view.elements['map-view-root'].querySelector('[data-place-form]');
    const input = form.querySelector('input[name="name"]');
    input.setAttribute('value', marker);
    return form.listeners.submit[0]({ preventDefault() {} });
  };
  const stepPending = submit(stepped, 'step-marker-name');
  const leavePending = submit(left, 'leave-marker-name');
  await stepped.step('20261002');
  await flush();
  await flush();
  left.ctx.teardown();
  releaseStep({ ...place, label: 'step-drawn-label' });
  releaseLeave({ ...place, label: 'leave-drawn-label' });
  await stepPending;
  await leavePending;
  await flush();
  assert.ok(stepped.elements['map-view-root'].innerHTML.includes('the day, in order'));
  assert.ok(!stepped.elements['map-view-root'].innerHTML.includes('step-drawn-label'));
  assert.ok(!left.elements['map-view-root'].innerHTML.includes('leave-drawn-label'));
});

// A pick from a place's "call it" select, and a phone's late blur as its menu
// closes: change with the select still focused, then some 865 ms later focus
// goes to the page (blur and focusout) with no input between.
const PHONE_BLUR_MS = 865;
async function aliasPage() {
  const place = {
    id: '0123456789ab', label: 'the reading room', owner_name: 'the reading room', name: 'the reading room',
    alias: '', hidden: false, area: { label: 'near Denver, Colorado' }, words: null, dates: 1, first: '20261002',
    last: '20261002', night_dates: 0, stays: [],
  };
  const clock = makeClock();
  const view = await run({ pathname: '/app/map/place/0123456789ab', responses: { '/app/map/api/place/0123456789ab': place }, clock });
  const select = view.elements['map-view-root'].querySelector('[data-place-form]').elements.alias;
  assert.ok(select && select.tagName === 'SELECT', 'the alias select is drawn');
  // The event goes up from the node, then to the document.
  const fire = (node, type) => {
    const event = { type, target: node, preventDefault() {}, stopPropagation() {} };
    for (let at = node; at; at = at.parentNode) [...(at.listeners?.[type] || [])].forEach((fn) => fn.call(at, event));
    [...(view.listeners.document[type] || [])].forEach((fn) => fn(event));
  };
  const pick = (value) => {
    select.focus();
    select.value = value;
    fire(select, 'change');
  };
  const phoneBlur = () => {
    view.document.activeElement = view.document.body;
    fire(select, 'blur');
    fire(select, 'focusout');
  };
  const added = () => [Object.values(view.listeners.document).reduce((n, list) => n + list.length, 0), (select.listeners.focusout || []).length, clock.live()];
  return { view, clock, select, pick, phoneBlur, fire, added };
}

test("a place's alias: a phone's late blur after a pick lands back on the same select a task later", async () => {
  const { view, clock, select, pick, phoneBlur } = await aliasPage();
  pick('home');
  clock.advance(PHONE_BLUR_MS);
  assert.ok(view.document.activeElement === select, 'still on the select before the blur');
  phoneBlur();
  assert.ok(view.document.activeElement === view.document.body, 'the blur takes focus to the page');
  clock.advance(0);
  assert.ok(view.document.activeElement === select, 'focus is back on the same select');
  view.ctx.teardown();
});

test("a place's alias: a pick with no late blur leaves focus alone, and the wait leaves nothing behind", async () => {
  const { view, clock, select, pick, phoneBlur, added } = await aliasPage();
  select.focus();
  const before = added();
  pick('work');
  clock.advance(2000);
  assert.ok(view.document.activeElement === select, 'focus stays on the select');
  assert.deepStrictEqual(added(), before, 'no listener or timer of the wait is left');
  phoneBlur();
  clock.advance(0);
  assert.ok(view.document.activeElement === view.document.body, 'a later blur is left alone');
  view.ctx.teardown();
});

test('clock formatting delegates to JournalFormat.segmentTimeOfDay across day, place, and month views', async () => {
  const journalFormat = {
    segmentTimeOfDay(segment) {
      const hh = Number(String(segment).slice(0, 2));
      const mm = String(segment).slice(2, 4);
      const suffix = hh >= 12 ? 'PM' : 'AM';
      const hour12 = ((hh + 11) % 12) + 1;
      return `${hour12}:${mm} ${suffix}`;
    },
  };
  const dayRes = await run({
    pathname: '/app/map/20261002',
    responses: { '/app/map/api/day/20261002': day },
    journalFormat,
  });
  const dayMarkup = dayRes.elements['map-view-root'].innerHTML;
  assert.ok(dayMarkup.includes('Oct 1 6:14\u00a0PM'), dayMarkup);
  assert.ok(dayMarkup.includes('7:44\u00a0AM'), dayMarkup);
  // Two clocks of one day share their AM or PM. An end with a date keeps its own.
  const { entryTime } = dayRes.workspace;
  assert.strictEqual(entryTime({ kind: 'visit', arrival: time('07:06'), departure: time('07:11') }, day.day), '7:06–\u200b7:11\u00a0AM');
  assert.strictEqual(entryTime({ kind: 'visit', arrival: time('11:58'), departure: time('12:03') }, day.day), '11:58\u00a0AM–\u200b12:03\u00a0PM');
  assert.strictEqual(entryTime({ kind: 'visit', arrival: time('06:14', '20261001'), departure: time('07:44') }, day.day), 'Oct 1 6:14\u00a0AM–\u200bOct 2 7:44\u00a0AM');
  assert.ok(!dayMarkup.includes('18:14'), '24-hour clock does not leak when JournalFormat formats 12-hour time');

  const place = {
    id: '0123456789ab', label: 'the reading room', owner_name: 'the reading room', name: 'the reading room',
    alias: 'home', hidden: false, area: { label: 'near Denver, Colorado' }, words: null, dates: 1, first: '20261009',
    last: '20261009', night_dates: 1,
    stays: [{ day: '20261009', start: { day: '20261009', clock: '14:00' }, end: { day: '20261009', clock: '21:00' }, lasted: 25200, kind: 'reported' }],
  };
  const placeRes = await run({
    pathname: '/app/map/place/0123456789ab',
    responses: { '/app/map/api/place/0123456789ab': place },
    journalFormat,
  });
  const placeMarkup = placeRes.elements['map-view-root'].innerHTML;
  assert.ok(spaced(placeMarkup).includes(`2:00 PM · ${placeRes.page.JournalFormat.duration(25200)}`), placeMarkup);

  const monthData = makeMonth({
    '20261002': {
      items: [{
        kind: 'visit',
        device: 0,
        arrival: { utc: '2026-10-02T14:30:00Z', clock: '14:30', day: '20261002' },
        departure: { utc: '2026-10-02T16:15:00Z', clock: '16:15', day: '20261002' },
        point: [39.75, -105.0, 40],
      }],
    },
  });
  const monthRes = await run({
    pathname: '/app/map/month/202610',
    responses: { '/app/map/api/month/202610': monthData },
    journalFormat,
  });
  const areaBtn = monthRes.elements['map-view-root'].querySelector('[data-map-month-svg] [data-cell]');
  assert.ok(areaBtn, 'month view renders an area hex');
  areaBtn.click();
  const monthMarkup = monthRes.elements['map-view-root'].innerHTML;
  assert.ok(monthMarkup.includes('2:30–4:15\u00a0PM'), monthMarkup);
});

test('withinName and month calendar elsewhere choices use JournalI18n.list in non-English locales', async () => {
  const jaNamed = {
    ...named,
    entries: named.entries.map((entry, idx) => (idx === 0
      ? { ...entry, area: { ...entry.area, label: 'Denver area', within: { neighbourhood: 'Lower Downtown', locality: 'Denver' } } }
      : entry)),
  };
  const jaDay = await run({
    pathname: '/app/map/20261002',
    lang: 'ja',
    responses: { '/app/map/api/day/20261002': jaNamed },
  });
  const expectedWithin = jaDay.page.JournalI18n.list(['Lower Downtown', 'Denver']);
  assert.ok(expectedWithin.includes('、') && !expectedWithin.includes(', '), expectedWithin);
  const dayMarkup = jaDay.elements['map-view-root'].innerHTML;
  assert.ok(dayMarkup.includes(expectedWithin), 'ja day view joins neighbourhood and locality with JournalI18n.list');
  assert.ok(!dayMarkup.includes('Lower Downtown, Denver'), 'ja day view withinName does not use English comma');

  // Days 1 & 3 are in Denver (home); day 2 has stops in both Denver and Tokyo
  // (belonging to both home and Tokyo trip choices); day 10 is a separate London trip.
  // Selecting the London trip makes day 2 "elsewhere" across 2 choices (Denver + Tokyo).
  const monthWithChoices = makeMonth({
    '20261001': {
      items: [{
        kind: 'visit', device: 0,
        arrival: { utc: '2026-10-01T14:00:00Z', clock: '14:00', day: '20261001' },
        departure: { utc: '2026-10-01T15:00:00Z', clock: '15:00', day: '20261001' },
        point: [39.75, -105.0, 40],
        area: { label: 'Denver' },
      }],
    },
    '20261003': {
      items: [{
        kind: 'visit', device: 0,
        arrival: { utc: '2026-10-03T14:00:00Z', clock: '14:00', day: '20261003' },
        departure: { utc: '2026-10-03T15:00:00Z', clock: '15:00', day: '20261003' },
        point: [39.75, -105.0, 40],
        area: { label: 'Denver' },
      }],
    },
    '20261002': {
      items: [
        {
          kind: 'visit', device: 0,
          arrival: { utc: '2026-10-02T02:00:00Z', clock: '02:00', day: '20261002' },
          departure: { utc: '2026-10-02T03:00:00Z', clock: '03:00', day: '20261002' },
          point: [39.75, -105.0, 40],
          area: { label: 'Denver' },
        },
        {
          kind: 'visit', device: 0,
          arrival: { utc: '2026-10-02T14:00:00Z', clock: '14:00', day: '20261002' },
          departure: { utc: '2026-10-02T15:00:00Z', clock: '15:00', day: '20261002' },
          point: [35.68, 139.69, 40],
          area: { label: 'Tokyo' },
        },
      ],
    },
    '20261010': {
      items: [{
        kind: 'visit', device: 0,
        arrival: { utc: '2026-10-10T14:00:00Z', clock: '14:00', day: '20261010' },
        departure: { utc: '2026-10-10T15:00:00Z', clock: '15:00', day: '20261010' },
        point: [51.51, -0.13, 40],
        area: { label: 'London' },
      }],
    },
  });
  const jaMonth = await run({
    pathname: '/app/map/month/202610',
    lang: 'ja',
    responses: { '/app/map/api/month/202610': monthWithChoices },
  });
  const whereEl = jaMonth.elements['map-view-root'].querySelector('[data-map-month-where]');
  const londonInput = jaMonth.elements['map-view-root'].querySelector('input[value="trip-20261010"]');
  assert.ok(whereEl && londonInput, 'month view renders the London trip choice');
  londonInput.value = 'trip-20261010';
  for (const fn of (whereEl.listeners.change || [])) fn({ target: londonInput });
  const elsewhereBtn = jaMonth.elements['map-view-root'].querySelector('.map-month-day[data-day="20261002"]');
  assert.ok(elsewhereBtn, 'month calendar renders day 20261002');
  assert.strictEqual(elsewhereBtn.getAttribute('data-state'), 'elsewhere', 'day 20261002 is elsewhere');
  const label = elsewhereBtn.getAttribute('aria-label') || '';
  const homeChoiceName = jaMonth.page.JournalI18n.render('journal.window.map.month.area.around', [['name', 'Denver']]);
  const joinedChoices = jaMonth.page.JournalI18n.list([homeChoiceName, 'Tokyo']);
  assert.ok(label.includes(joinedChoices), `expected localized choice list (${joinedChoices}) in: ${label}`);
  assert.ok(!label.includes(`${homeChoiceName}, Tokyo`), `unexpected English comma in: ${label}`);
});

(async () => {
  for (const { name, body } of tests) {
    try {
      await body();
    } catch (error) {
      console.error(`FAILED: ${name}\n${error.stack}`);
      process.exit(1);
    }
  }
  console.log(`DOM CASES: ${tests.length} passed`);
})();
