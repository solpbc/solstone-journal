// SPDX-License-Identifier: AGPL-3.0-only
// Copyright (c) 2026 sol pbc

const assert = require('assert');
const fs = require('fs');
const path = require('path');
const vm = require('vm');
const { withViewRuntime, EXPORT_ANCHOR } = require('./view_runtime');
const { withWrites, writesSource } = require('../../solstone-core-convey-shell/tests/view_writes.js');

const manifestDir = process.argv[2];
if (!manifestDir) throw new Error('manifest directory required');

function decodeHtml(str) {
  return String(str ?? '')
    .replace(/&#39;/g, "'")
    .replace(/&quot;/g, '"')
    .replace(/&lt;/g, '<')
    .replace(/&gt;/g, '>')
    .replace(/&amp;/g, '&');
}

class DOMNode {
  constructor(ownerDoc) {
    this.ownerDocument = ownerDoc;
    this.parentNode = null;
    this.children = [];
    this._listeners = {};
  }

  get isConnected() {
    let curr = this;
    while (curr.parentNode) curr = curr.parentNode;
    return curr === this.ownerDocument;
  }

  appendChild(child) {
    if (child.parentNode) child.parentNode.removeChild(child);
    child.parentNode = this;
    this.children.push(child);
    return child;
  }

  removeChild(child) {
    const idx = this.children.indexOf(child);
    if (idx !== -1) {
      this.children.splice(idx, 1);
      child.parentNode = null;
    }
    return child;
  }

  insertBefore(newChild, refChild) {
    if (newChild.parentNode) newChild.parentNode.removeChild(newChild);
    const idx = this.children.indexOf(refChild);
    if (idx === -1) {
      return this.appendChild(newChild);
    }
    newChild.parentNode = this;
    this.children.splice(idx, 0, newChild);
    return newChild;
  }

  addEventListener(type, fn) {
    if (!this._listeners[type]) this._listeners[type] = [];
    this._listeners[type].push(fn);
  }

  removeEventListener(type, fn) {
    if (!this._listeners[type]) return;
    this._listeners[type] = this._listeners[type].filter(l => l !== fn);
  }

  dispatchEvent(event) {
    event.target = this;
    let curr = this;
    while (curr) {
      event.currentTarget = curr;
      const list = curr._listeners?.[event.type] || [];
      for (const fn of list) {
        fn.call(curr, event);
        if (event._stopPropagation) break;
      }
      if (event._stopPropagation) break;
      curr = curr.parentNode;
    }
  }
}

class DOMElement extends DOMNode {
  constructor(tagName, ownerDoc) {
    super(ownerDoc);
    this.tagName = tagName.toUpperCase();
    this.attributes = Object.create(null);
    const self = this;
    this.dataset = new Proxy(this.attributes, {
      get(target, prop) {
        const attr = 'data-' + String(prop).replace(/([A-Z])/g, '-$1').toLowerCase();
        return target[attr];
      },
      set(target, prop, value) {
        const attr = 'data-' + String(prop).replace(/([A-Z])/g, '-$1').toLowerCase();
        target[attr] = String(value);
        return true;
      }
    });
    this.classList = {
      contains(cls) {
        const list = (self.attributes['class'] || '').split(/\s+/).filter(Boolean);
        return list.includes(cls);
      },
      add(...classes) {
        const set = new Set((self.attributes['class'] || '').split(/\s+/).filter(Boolean));
        classes.forEach(c => set.add(c));
        self.attributes['class'] = Array.from(set).join(' ');
      },
      remove(...classes) {
        const set = new Set((self.attributes['class'] || '').split(/\s+/).filter(Boolean));
        classes.forEach(c => set.delete(c));
        self.attributes['class'] = Array.from(set).join(' ');
      }
    };
  }

  get id() { return this.attributes['id'] || ''; }
  set id(val) { this.attributes['id'] = String(val); }

  get className() { return this.attributes['class'] || ''; }
  set className(val) { this.attributes['class'] = String(val); }

  get hidden() { return this.hasAttribute('hidden'); }
  set hidden(val) {
    if (val) this.setAttribute('hidden', '');
    else this.removeAttribute('hidden');
  }

  get disabled() {
    return this.hasAttribute('disabled') || this._disabled === true;
  }
  set disabled(val) {
    this._disabled = Boolean(val);
    if (val) {
      this.setAttribute('disabled', '');
    } else {
      this.removeAttribute('disabled');
    }
  }

  getAttribute(name) {
    return this.attributes[name] ?? null;
  }

  setAttribute(name, val) {
    this.attributes[name] = String(val);
  }

  hasAttribute(name) {
    return Object.prototype.hasOwnProperty.call(this.attributes, name);
  }

  removeAttribute(name) {
    delete this.attributes[name];
  }

  remove() {
    if (this.parentNode) {
      this.parentNode.removeChild(this);
    }
  }

  // Focus and containment, enough for the day switch's focus rules.
  focus(options) {
    this.lastFocusOptions = options || null;
    this.ownerDocument.activeElement = this;
  }

  blur() { if (this.ownerDocument.activeElement === this) this.ownerDocument.activeElement = null; }
  contains(node) {
    for (let curr = node; curr; curr = curr.parentNode) if (curr === this) return true;
    return false;
  }

  closest(selector) {
    let curr = this;
    while (curr && curr instanceof DOMElement) {
      if (matches(curr, selector)) return curr;
      curr = curr.parentNode;
    }
    return null;
  }

  click() {
    const event = {
      type: 'click',
      target: this,
      defaultPrevented: false,
      preventDefault() { this.defaultPrevented = true; },
      stopPropagation() { this._stopPropagation = true; },
    };
    this.dispatchEvent(event);
  }

  get innerHTML() {
    return this.children.map(c => c.outerHTML !== undefined ? c.outerHTML : (c.nodeValue || '')).join('');
  }

  set innerHTML(html) {
    this.children.slice().forEach(c => this.removeChild(c));
    parseHtmlFragment(html, this);
  }

  get outerHTML() {
    const tag = this.tagName.toLowerCase();
    const attrs = Object.keys(this.attributes)
      .map(k => ` ${k}="${this.attributes[k].replace(/"/g, '&quot;')}"`)
      .join('');
    if (['br', 'img', 'input', 'hr', 'progress'].includes(tag)) {
      return `<${tag}${attrs}>${this.innerHTML}</${tag}>`;
    }
    return `<${tag}${attrs}>${this.innerHTML}</${tag}>`;
  }

  set outerHTML(html) {
    if (!this.parentNode) return;
    const parent = this.parentNode;
    const temp = new DOMElement('div', this.ownerDocument);
    parseHtmlFragment(html, temp);
    const newChildren = temp.children.slice();
    newChildren.forEach(c => parent.insertBefore(c, this));
    parent.removeChild(this);
  }

  insertAdjacentHTML(position, html) {
    const temp = new DOMElement('div', this.ownerDocument);
    parseHtmlFragment(html, temp);
    const newChildren = temp.children.slice();
    if (position === 'afterend') {
      if (!this.parentNode) return;
      const nextSibling = this.parentNode.children[this.parentNode.children.indexOf(this) + 1] || null;
      if (nextSibling) {
        newChildren.forEach(c => this.parentNode.insertBefore(c, nextSibling));
      } else {
        newChildren.forEach(c => this.parentNode.appendChild(c));
      }
    } else if (position === 'beforeend') {
      newChildren.forEach(c => this.appendChild(c));
    } else if (position === 'beforebegin') {
      if (!this.parentNode) return;
      newChildren.forEach(c => this.parentNode.insertBefore(c, this));
    } else if (position === 'afterbegin') {
      const firstChild = this.children[0] || null;
      if (firstChild) {
        newChildren.forEach(c => this.insertBefore(c, firstChild));
      } else {
        newChildren.forEach(c => this.appendChild(c));
      }
    }
  }

  querySelector(selector) {
    return findFirst(this, selector);
  }

  querySelectorAll(selector) {
    const list = [];
    findAll(this, selector, list);
    return list;
  }
}

class DOMTextNode extends DOMNode {
  constructor(text, ownerDoc) {
    super(ownerDoc);
    this.nodeValue = text;
  }
  get innerHTML() { return this.nodeValue; }
}

function parseHtmlFragment(html, rootElement) {
  const doc = rootElement.ownerDocument;
  const tagRegex = /<\/?([a-zA-Z0-9_-]+)((?:\s+[^>]*?)?)\/?>|([^<]+)/g;
  let match;
  let current = rootElement;
  const voidTags = new Set(['area', 'base', 'br', 'col', 'embed', 'hr', 'img', 'input', 'link', 'meta', 'param', 'source', 'track', 'wbr']);

  while ((match = tagRegex.exec(html)) !== null) {
    const [fullToken, tagName, rawAttrs, text] = match;
    if (text !== undefined) {
      if (text.length > 0) {
        current.appendChild(new DOMTextNode(decodeHtml(text), doc));
      }
      continue;
    }
    if (fullToken.startsWith('</')) {
      if (current.parentNode && current !== rootElement) {
        current = current.parentNode;
      }
      continue;
    }
    const isSelfClosing = fullToken.endsWith('/>') || voidTags.has(tagName.toLowerCase());
    const el = new DOMElement(tagName, doc);
    if (rawAttrs) {
      const attrRegex = /([a-zA-Z0-9_-]+)(?:\s*=\s*(?:"([^"]*)"|'([^']*)'|([^\s>]+)))?/g;
      let attrMatch;
      while ((attrMatch = attrRegex.exec(rawAttrs)) !== null) {
        const name = attrMatch[1];
        const val = attrMatch[2] ?? attrMatch[3] ?? attrMatch[4] ?? '';
        el.setAttribute(name, decodeHtml(val));
      }
    }
    current.appendChild(el);
    if (!isSelfClosing) {
      current = el;
    }
  }
}

function matches(element, selector) {
  if (!(element instanceof DOMElement)) return false;
  selector = selector.trim();
  const idMatch = selector.match(/^#([a-zA-Z0-9_-]+)$/);
  if (idMatch) return element.id === idMatch[1];

  const classMatch = selector.match(/^\.([a-zA-Z0-9_-]+)$/);
  if (classMatch) return element.classList.contains(classMatch[1]);

  const tagMatch = selector.match(/^[a-zA-Z0-9_-]+$/);
  if (tagMatch) return element.tagName.toLowerCase() === selector.toLowerCase();

  // Support optional tag followed by one or more [attr="val"] or [attr] selectors
  const tagAndAttrsMatch = selector.match(/^([a-zA-Z0-9_-]+)?(\[[^\]]+\])+$/);
  if (tagAndAttrsMatch) {
    const tag = tagAndAttrsMatch[1];
    if (tag && element.tagName.toLowerCase() !== tag.toLowerCase()) return false;
    const attrRegex = /\[([a-zA-Z0-9_-]+)(?:="([^"]*)")?\]/g;
    let m;
    while ((m = attrRegex.exec(selector)) !== null) {
      const name = m[1];
      const expected = m[2];
      if (!element.hasAttribute(name)) return false;
      if (expected !== undefined && element.getAttribute(name) !== expected) return false;
    }
    return true;
  }

  return false;
}

function findFirst(root, selector) {
  for (const child of root.children) {
    if (child instanceof DOMElement) {
      if (matches(child, selector)) return child;
      const found = findFirst(child, selector);
      if (found) return found;
    }
  }
  return null;
}

function findAll(root, selector, acc) {
  for (const child of root.children) {
    if (child instanceof DOMElement) {
      if (matches(child, selector)) acc.push(child);
      findAll(child, selector, acc);
    }
  }
}

class DOMDocument extends DOMNode {
  constructor() {
    super(null);
    this.ownerDocument = this;
    this.readyState = 'complete';
  }
  createElement(tag) { return new DOMElement(tag, this); }
  createTextNode(text) { return new DOMTextNode(text, this); }
  querySelector(sel) { return findFirst(this, sel); }
  querySelectorAll(sel) { const l = []; findAll(this, sel, l); return l; }
  getElementById(id) { return findFirst(this, '#' + id); }
}

let source = fs.readFileSync(path.join(manifestDir, 'assets/home.js'), 'utf8');
source = source.replace(
  EXPORT_ANCHOR,
  `  window.__home_test = {
    renderPulse,
    renderVitals,
    renderNarrative,
    renderBriefing,
    selectAccountSide,
    handleDashboardKeydown,
    readVitals,
    getSides: () => ({ paintedSide, selectedSide }),
    readFirstMinutes,
    readAgents,
    readSources,
    handleSpeechRetry,
    renderSecurity,
    updateGettingStartedSurface,
    initHome,
    setSurface: (s) => { surface = s; },
    getSurface: () => surface,
    setRoot: (r) => { root = r; wireInteractions(); },
    getState: () => ({
      firstMinutesPayload,
      firstMinutesClosed,
      setupPayload,
      agentsPayload,
      agentsSettled,
      downloadTimer,
      speechRetryInFlight,
    }),
    setState: (st) => {
      if ('firstMinutesPayload' in st) firstMinutesPayload = st.firstMinutesPayload;
      if ('firstMinutesClosed' in st) firstMinutesClosed = st.firstMinutesClosed;
      if ('setupPayload' in st) setupPayload = st.setupPayload;
      if ('agentsPayload' in st) agentsPayload = st.agentsPayload;
      if ('agentsSettled' in st) {
        agentsSettled = st.agentsSettled;
        sourcesSettled = st.sourcesSettled ?? st.agentsSettled;
      }
      if ('sourcesPayload' in st) sourcesPayload = st.sourcesPayload;
      if ('downloadTimer' in st) downloadTimer = st.downloadTimer;
      if ('speechRetryInFlight' in st) speechRetryInFlight = st.speechRetryInFlight;
    },
  };
${EXPORT_ANCHOR}`,
);
source = `${writesSource}\n(${withWrites})(window);\n${source}`;

const doc = new DOMDocument();
const rootEl = doc.createElement('div');
rootEl.setAttribute('data-home-root', '');
const pinOfferEl = doc.createElement('div');
pinOfferEl.id = 'home-pin-offer';
pinOfferEl.setAttribute('data-home-pin-offer', '');
pinOfferEl.setAttribute('hidden', '');
rootEl.appendChild(pinOfferEl);
const surface = doc.createElement('div');
surface.setAttribute('data-pulse-surface', '');
rootEl.appendChild(surface);

const apiRequests = [];
let apiResolver = null;
const activeTimers = new Map();
let nextTimerId = 1;
const timerLog = [];

const win = { createViewReady: () => () => {},
  document: doc,
  location: { href: '/app/home/', pathname: '/app/home/' },
  addEventListener(type, fn) { doc.addEventListener(type, fn); },
  removeEventListener(type, fn) { doc.removeEventListener(type, fn); },
  dispatchEvent(event) { doc.dispatchEvent(event); },
  sessionStorage: {
    getItem() { return '{}'; },
    setItem() {},
    removeItem() {},
  },
  apiJson(url, options) {
    const record = {
      url,
      method: options?.method || 'GET',
      noAuthRedirect: options?.noAuthRedirect,
      body: options?.body ? JSON.parse(options.body) : undefined,
    };
    apiRequests.push(record);
    if (apiResolver) {
      return apiResolver(url, options, record);
    }
    return Promise.resolve({});
  },
  setTimeout(fn, delay) {
    const id = nextTimerId++;
    activeTimers.set(id, { fn, delay });
    timerLog.push({ id, delay });
    return id;
  },
  clearTimeout(id) {
    activeTimers.delete(id);
  },
  JournalFormat: {
    day: (d) => d,
    dayFull: (d) => 'day ' + d,
    time: (t) => t,
    timestamp: (ts) => ts,
    clockSpan: (a, b) => [a, b].filter(Boolean).join('-'),
  },
  SurfaceState: {
    loading: () => '<div>loading</div>',
    error: () => '<div>error</div>',
    serverMessageFrom: () => '',
  },
  AppServices: {
    renderMarkdown: (m) => m,
    visibleInterval(fn, ms) {
      const id = win.setTimeout(fn, ms);
      return () => win.clearTimeout(id);
    },
  },
  convey: {
    copyToClipboard(cmd) {
      win.__copied = cmd;
      return Promise.resolve();
    },
  },
};
win.window = win;
doc.defaultView = win;
win.appEvents = { linkLost: () => false, onLink: () => () => {} };
win.solContinuity = { resting: () => false, onReturn: () => () => {} };
win.readOutcome = () => 'transient';
win.writeOutcome = (error, { refused = [] }) => (refused.includes(error.reasonCode) ? 'refused' : 'unknown');
const questions = [];
win.SolQuestion = { ask: async (question) => { questions.push(question); return false; } };

vm.runInNewContext(withViewRuntime(source), {
  window: win,
  document: doc,
  console,
  Date,
  sessionStorage: win.sessionStorage,
  setTimeout: (fn, delay) => win.setTimeout(fn, delay),
  clearTimeout: (id) => win.clearTimeout(id),
}, { filename: 'home.js' });
// Home is mounted with no page of its own to draw on: each case hands it
// the root it draws into.
doc.appendChild(rootEl);
const {
  renderPulse,
  renderVitals,
  renderNarrative,
  renderBriefing,
  selectAccountSide,
  handleDashboardKeydown,
  readVitals,
  getSides,
  readFirstMinutes,
  readAgents,
  readSources,
  handleSpeechRetry,
  renderSecurity,
  updateGettingStartedSurface,
  initHome,
  setSurface,
  setRoot,
  getState,
  setState,
} = win.__home_test;

assert(renderPulse, 'renderPulse exported');
setSurface(surface);
setRoot(rootEl);

async function settled() {
  for (let i = 0; i < 6; i += 1) await new Promise((resolve) => setImmediate(resolve));
}

async function runTests() {
  // 1. STEP 1 BASELINE TEST:
  // A welcome-state journal shows the status line, anything waiting as rows
  // under it, and the welcome line directly after, with no cards.
  const welcomePulse = {
    home_state: 'welcome',
    health_glance: { verdict: 'calm', severity: 'neutral', headline: 'devices quiet' },
    narrative_content: null,
    needs_you_items: [{ text: 'set up your voice', kind: 'route', payload: { href: '/app/speakers/#your-voice' } }],
    today: '20261017',
    now: '2026-10-17T12:00:00Z',
    segment_count: 0,
    activities: [],
  };

  setState({ firstMinutesPayload: null, setupPayload: null, agentsPayload: null, agentsSettled: false });
  renderPulse(welcomePulse);

  const vitalsEl = surface.querySelector('[data-home-surface="vitals"]');
  const shapeEl = surface.querySelector('[data-home-surface="ready-to-shape"]');
  const welcomeEl = surface.querySelector('[data-home-surface="welcome"]');
  assert(vitalsEl, 'vitals present');
  assert(shapeEl, 'ready-to-shape card present for calm voice prompt');
  assert(welcomeEl, 'welcome line present');
  assert.strictEqual(vitalsEl.querySelector('[href="/app/speakers/#your-voice"]'), null, 'calm voice prompt is not a status fault');
  assert(shapeEl.querySelector('[href="/app/speakers/#your-voice"]'), 'the voice prompt stands in ready-to-shape');
  assert.strictEqual(surface.querySelector('[data-home-surface="account"]'), null, 'no account card in the welcome state');
  assert.strictEqual(surface.querySelector('[data-home-surface="pair"]'), null, 'no empty cards in the welcome state');
  assert.strictEqual(surface.children.indexOf(shapeEl), surface.children.indexOf(vitalsEl) + 1, 'ready-to-shape directly under status');
  assert.strictEqual(surface.children.indexOf(welcomeEl), surface.children.indexOf(shapeEl) + 1, 'welcome line directly under ready-to-shape');

  // A live refresh on the welcome page adds no connections or week row, even
  // when the pulse carries a first-week line.
  apiResolver = (url) => url === '/app/home/api/pulse'
    ? Promise.resolve({ ...welcomePulse, latest_weekly_reflection: { state: 'first', line: 'your first week comes on monday.' } })
    : new Promise(() => {});
  await readVitals();
  assert.strictEqual(surface.querySelector('[data-home-surface="pair"]'), null, 'a refresh adds no pair to the welcome page');
  apiResolver = null;

  // A live re-render of the status keeps the order.
  renderVitals(welcomePulse);
  assert.strictEqual(
    surface.children.indexOf(surface.querySelector('[data-home-surface="welcome"]')),
    surface.children.indexOf(surface.querySelector('[data-home-surface="ready-to-shape"]')) + 1,
    'welcome line stays under ready-to-shape after a live update'
  );

  // 2. DEVICE STATES & PHONE CHECK:
  for (const st of ['awaiting_first', 'receiving', 'quiet', 'other']) {
    setState({
      firstMinutesPayload: {
        window_open: true,
        devices_known: true,
        devices: [{ name: 'TestDevice', state: st, last_added_label: '2 minutes ago', last_added_age: { unit: 'minute', count: 2 } }],
        checks: { phone: false, thinking: true },
      },
      agentsPayload: { connections: [] },
      agentsSettled: true,
    });
    renderPulse(welcomePulse);
    const devEl = surface.querySelector(`[data-device-state="${st}"]`);
    assert(devEl, `device state ${st} rendered with [data-device-state="${st}"]`);
  }

  // No device element when devices is empty or devices_known is false
  setState({
    firstMinutesPayload: {
      window_open: true,
      devices_known: false,
      devices: [{ name: 'TestDevice', state: 'receiving' }],
      checks: { phone: false, thinking: true },
    },
    agentsPayload: { connections: [] },
    agentsSettled: true,
  });
  renderPulse(welcomePulse);
  assert(!surface.querySelector('[data-device-state]'), 'no device element when devices_known is false');

  setState({
    firstMinutesPayload: {
      window_open: true,
      devices_known: true,
      devices: [],
      checks: { phone: false, thinking: true },
    },
    agentsPayload: { connections: [] },
    agentsSettled: true,
  });
  renderPulse(welcomePulse);
  assert(!surface.querySelector('[data-device-state]'), 'no device element when devices is empty');

  // Phone check:
  // checks.phone === null: no phone step rendered
  setState({
    firstMinutesPayload: {
      window_open: true,
      devices_known: true,
      devices: [],
      checks: { phone: null, thinking: false },
    },
    agentsPayload: { connections: [] },
    agentsSettled: true,
  });
  renderPulse(welcomePulse);
  assert(!surface.querySelector('[data-phone-step]'), 'no phone step when checks.phone is null');

  // checks.phone === false: phone step and link rendered
  setState({
    firstMinutesPayload: {
      window_open: true,
      devices_known: true,
      devices: [],
      checks: { phone: false, thinking: true },
    },
    agentsPayload: { connections: [] },
    agentsSettled: true,
  });
  renderPulse(welcomePulse);
  const phoneStepEl = surface.querySelector('[data-phone-step]');
  assert(phoneStepEl, 'phone step rendered when checks.phone is false');
  assert(phoneStepEl.querySelector('a[href="/app/network/#devices"]'), 'phone step links to /app/network/#devices');

  // checks.phone === true: no phone step
  setState({
    firstMinutesPayload: {
      window_open: true,
      devices_known: true,
      devices: [],
      checks: { phone: true, thinking: false },
    },
    agentsPayload: { connections: [] },
    agentsSettled: true,
  });
  renderPulse(welcomePulse);
  assert(!surface.querySelector('[data-phone-step]'), 'no phone step when checks.phone is true');

  // 3. FIRST SEGMENT:
  for (const th of ['read', 'pending', 'none']) {
    setState({
      firstMinutesPayload: {
        window_open: true,
        devices_known: true,
        devices: [],
        first_segment: {
          start_at: '2026-10-10T12:00:00Z',
          href: '/app/memories/20261010?stream=phone#120000_300',
          thinking: th,
        },
        checks: { phone: false, thinking: true },
      },
      agentsPayload: { connections: [] },
      agentsSettled: true,
    });
    renderPulse(welcomePulse);
    const segEl = surface.querySelector(`[data-segment-thinking="${th}"]`);
    assert(segEl, `segment thinking ${th} rendered with [data-segment-thinking="${th}"]`);
    assert(segEl.querySelector('a[href="/app/memories/20261010?stream=phone#120000_300"]'), 'segment links to payload href');
  }

  // first_segment null: no segment element
  setState({
    firstMinutesPayload: {
      window_open: true,
      devices_known: true,
      devices: [],
      first_segment: null,
      checks: { phone: false, thinking: true },
    },
    agentsPayload: { connections: [] },
    agentsSettled: true,
  });
  renderPulse(welcomePulse);
  assert(!surface.querySelector('[data-segment-thinking]'), 'no segment element when first_segment is null');
  assert(!surface.querySelector('[data-first-import]'), 'nor an import when there is none');

  // An import is what there is to open until a device adds something.
  const firstImport = { id: '20261010_120000', href: '/app/import/20261010_120000' };
  const withImport = (first_segment) => {
    setState({
      firstMinutesPayload: {
        window_open: true, devices_known: true, devices: [], first_segment, first_import: firstImport,
        checks: { phone: false, thinking: true },
      },
      agentsPayload: { connections: [] },
      agentsSettled: true,
    });
    renderPulse(welcomePulse);
    return surface.querySelector('[data-first-import]');
  };
  assert(withImport(null).querySelector('a[href="/app/import/20261010_120000"]'), 'an import can be opened');
  assert(!withImport({ start_at: '2026-10-10T12:00:00Z', href: '/app/memories/20261010', thinking: 'done' }), 'a first moment comes before it');

  // 4. THINKING STEPS & CLIENT ADJUSTMENTS:
  const thinkingExpectedLinks = {
    choose: '/app/thinking/',
    cant_run: '/app/thinking/',
    byo: '/app/thinking/#byo-setup',
    confidential: '/app/thinking/#confidential-setup',
    local: '/app/thinking/#local-setup',
  };

  for (const [st, href] of Object.entries(thinkingExpectedLinks)) {
    setState({
      firstMinutesPayload: {
        window_open: true,
        devices_known: true,
        devices: [],
        thinking: { step: st },
        checks: { phone: true, thinking: false },
      },
      agentsPayload: { connections: [] },
      agentsSettled: true,
      setupPayload: null,
    });
    renderPulse(welcomePulse);
    const thStepEl = surface.querySelector(`[data-thinking-step="${st}"]`);
    assert(thStepEl, `thinking step ${st} rendered with [data-thinking-step="${st}"]`);
    assert(thStepEl.querySelector(`a[href="${href}"]`), `thinking step ${st} links to ${href}`);
  }

  // Adjustment 1: step === 'choose' and thinking.capability === 'blocked' -> cant_run
  setState({
    firstMinutesPayload: {
      window_open: true,
      devices_known: true,
      devices: [],
      thinking: { step: 'choose' },
      checks: { phone: true, thinking: false },
    },
    setupPayload: { thinking: { capability: 'blocked' } },
    agentsPayload: { connections: [] },
    agentsSettled: true,
  });
  renderPulse(welcomePulse);
  const cantRunEl = surface.querySelector('[data-thinking-step="cant_run"]');
  assert(cantRunEl, 'choose with capability: blocked renders cant_run');
  assert(cantRunEl.querySelector('a[href="/app/thinking/"]'), 'cant_run links to /app/thinking/');

  // Blocked capability suppresses thinking error/cancelled downloads, keeps speech
  for (const dlState of ['error', 'cancelled']) {
    setState({
      firstMinutesPayload: {
        window_open: true,
        devices_known: true,
        devices: [],
        thinking: { step: 'choose' },
        checks: { phone: true, thinking: false },
      },
      setupPayload: {
        thinking: { capability: 'blocked' },
        downloads: {
          thinking: { state: dlState },
          speech: { state: 'error' },
        },
      },
      agentsPayload: { connections: [] },
      agentsSettled: true,
    });
    renderPulse(welcomePulse);
    assert(!surface.querySelector('[data-download="thinking"]'), `blocked capability suppresses thinking download ${dlState}`);
    assert(surface.querySelector('[data-download="speech"]'), `blocked capability still renders speech download ${dlState}`);
  }

  // Unknown capability allows thinking download error
  setState({
    firstMinutesPayload: {
      window_open: true,
      devices_known: true,
      devices: [],
      thinking: { step: 'choose' },
      checks: { phone: true, thinking: false },
    },
    setupPayload: {
      thinking: { capability: 'unknown' },
      downloads: { thinking: { state: 'error' } },
    },
    agentsPayload: { connections: [] },
    agentsSettled: true,
  });
  renderPulse(welcomePulse);
  assert(surface.querySelector('[data-download="thinking"]'), 'unknown capability allows thinking download error');

  // Blocked capability keeps downloading state
  setState({
    firstMinutesPayload: {
      window_open: true,
      devices_known: true,
      devices: [],
      thinking: { step: 'choose' },
      checks: { phone: true, thinking: false },
    },
    setupPayload: {
      thinking: { capability: 'blocked' },
      downloads: { thinking: { state: 'downloading', bytes_done: 100, bytes_total: 1000 } },
    },
    agentsPayload: { connections: [] },
    agentsSettled: true,
  });
  renderPulse(welcomePulse);
  assert(surface.querySelector('[data-download="thinking"][data-download-state="downloading"]'), 'blocked capability still renders thinking downloading');

  // thinking.step === 'local' + capability blocked -> cant_run, no local
  setState({
    firstMinutesPayload: {
      window_open: true,
      devices_known: true,
      devices: [],
      thinking: { step: 'local' },
      checks: { phone: true, thinking: false },
    },
    setupPayload: { thinking: { capability: 'blocked' } },
    agentsPayload: { connections: [] },
    agentsSettled: true,
  });
  renderPulse(welcomePulse);
  assert(surface.querySelector('[data-thinking-step="cant_run"]'), 'local step with capability: blocked renders cant_run');
  assert(!surface.querySelector('[data-thinking-step="local"]'), 'local step with capability: blocked has no local step');

  // step choose + thinking.choice === 'local' + blocked -> cant_run, not local
  setState({
    firstMinutesPayload: {
      window_open: true,
      devices_known: true,
      devices: [],
      thinking: { step: 'choose' },
      checks: { phone: true, thinking: false },
    },
    setupPayload: { thinking: { choice: 'local', capability: 'blocked' } },
    agentsPayload: { connections: [] },
    agentsSettled: true,
  });
  renderPulse(welcomePulse);
  assert(surface.querySelector('[data-thinking-step="cant_run"]'), 'choose with choice: local and capability: blocked renders cant_run');
  assert(!surface.querySelector('[data-thinking-step="local"]'), 'choose with choice: local and capability: blocked has no local step');

  // step choose + choice byo + blocked -> byo, not cant_run
  setState({
    firstMinutesPayload: {
      window_open: true,
      devices_known: true,
      devices: [],
      thinking: { step: 'choose' },
      checks: { phone: true, thinking: false },
    },
    setupPayload: { thinking: { choice: 'byo', capability: 'blocked' } },
    agentsPayload: { connections: [] },
    agentsSettled: true,
  });
  renderPulse(welcomePulse);
  assert(surface.querySelector('[data-thinking-step="byo"]'), 'choose with choice: byo and capability: blocked renders byo');
  assert(!surface.querySelector('[data-thinking-step="cant_run"]'), 'choose with choice: byo and capability: blocked does not render cant_run');

  // Saved setup intention: nothing active yet, but setup saved a choice ->
  // continue that lane; an active lane (any step but choose) is left alone.
  for (const [choice, expected, href] of [
    ['byo', 'byo', '/app/thinking/#byo-setup'],
    ['spp', 'confidential', '/app/thinking/#confidential-setup'],
    ['local', 'local', '/app/thinking/#local-setup'],
  ]) {
    setState({
      firstMinutesPayload: {
        window_open: true,
        devices_known: true,
        devices: [],
        thinking: { step: 'choose' },
        checks: { phone: true, thinking: false },
      },
      setupPayload: { thinking: { choice, capability: 'ok' } },
      agentsPayload: { connections: [] },
      agentsSettled: true,
    });
    renderPulse(welcomePulse);
    const saved = surface.querySelector(`[data-thinking-step="${expected}"]`);
    assert(saved, `saved choice ${choice} continues as ${expected}`);
    assert(saved.querySelector(`a[href="${href}"]`), `saved choice ${choice} links to ${href}`);
  }
  setState({
    firstMinutesPayload: {
      window_open: true,
      devices_known: true,
      devices: [],
      thinking: { step: 'byo' },
      checks: { phone: true, thinking: false },
    },
    setupPayload: { thinking: { choice: 'spp', capability: 'ok' } },
    agentsPayload: { connections: [] },
    agentsSettled: true,
  });
  renderPulse(welcomePulse);
  assert(surface.querySelector('[data-thinking-step="byo"]'), 'an active lane wins over the saved setup choice');
  setState({
    firstMinutesPayload: {
      window_open: true,
      devices_known: true,
      devices: [],
      thinking: { step: 'choose' },
      checks: { phone: true, thinking: false },
    },
    setupPayload: { thinking: { choice: 'later', capability: 'ok' } },
    agentsPayload: { connections: [] },
    agentsSettled: true,
  });
  renderPulse(welcomePulse);
  assert(surface.querySelector('[data-thinking-step="choose"]'), 'later stays choose');

  // Adjustment 2: step === 'local' and downloads.thinking.state === 'downloading' -> no thinking step
  setState({
    firstMinutesPayload: {
      window_open: true,
      devices_known: true,
      devices: [],
      thinking: { step: 'local' },
      checks: { phone: false, thinking: false },
    },
    setupPayload: {
      downloads: { thinking: { state: 'downloading', bytes_done: 1e9, bytes_total: 2e9 } },
    },
    agentsPayload: { connections: [] },
    agentsSettled: true,
  });
  renderPulse(welcomePulse);
  assert(!surface.querySelector('[data-thinking-step]'), 'local step with thinking downloading renders no thinking step');

  // 5. AGENTS:
  // Non-200 agents read (failed): agent step hidden, check done.
  setState({
    firstMinutesPayload: {
      window_open: true,
      devices_known: true,
      devices: [],
      checks: { phone: true, thinking: true },
    },
    agentsPayload: { failed: true },
    agentsSettled: true,
  });
  renderPulse(welcomePulse);
  // All checks done -> card not visible, welcome line still there
  assert(!surface.querySelector('[data-home-surface="getting-started"]'), 'card hides when agent check done and others done');
  assert(surface.querySelector('[data-home-surface="welcome"]'), 'welcome line present');

  // Non-empty connections: hidden, check done
  setState({
    firstMinutesPayload: {
      window_open: true,
      devices_known: true,
      devices: [],
      checks: { phone: true, thinking: true },
    },
    agentsPayload: { connections: [{ id: 'agent-1' }] },
    agentsSettled: true,
  });
  renderPulse(welcomePulse);
  assert(!surface.querySelector('[data-home-surface="getting-started"]'), 'non-empty connections counts check done');

  // Empty connections []: shown, check not done
  setState({
    firstMinutesPayload: {
      window_open: true,
      devices_known: true,
      devices: [],
      checks: { phone: true, thinking: true },
    },
    agentsPayload: { connections: [] },
    agentsSettled: true,
  });
  renderPulse(welcomePulse);
  const agentStepEl = surface.querySelector('[data-agent-step]');
  assert(agentStepEl, 'empty connections renders agent step');
  assert(agentStepEl.querySelector('a[href="/app/agents/"]'), 'agent step links to /app/agents/');

  // connections not an array: hidden, check NOT done (card stays if open)
  setState({
    firstMinutesPayload: {
      window_open: true,
      devices_known: true,
      devices: [],
      checks: { phone: true, thinking: true },
    },
    agentsPayload: { connections: null },
    agentsSettled: true,
  });
  renderPulse(welcomePulse);
  assert(surface.querySelector('[data-home-surface="getting-started"]'), 'card stays when connections not an array');
  assert(!surface.querySelector('[data-agent-step]'), 'agent step hidden when connections not an array');

  // The terminal command lives on the agents page, whatever this host can run.
  setState({
    firstMinutesPayload: {
      window_open: true,
      devices_known: true,
      devices: [],
      checks: { phone: true, thinking: true },
    },
    agentsPayload: {
      connections: [],
      local_agent_helpers: true,
      local_door: { enabled: true, listening: true, address: 'http://127.0.0.1:7659/mcp' },
    },
    agentsSettled: true,
  });
  renderPulse(welcomePulse);
  const onlyAgentStep = surface.querySelector('[data-agent-step]');
  assert(onlyAgentStep, 'the agent step shows when it is all that is left');
  assert(onlyAgentStep.querySelector('a[href="/app/agents/"]'), 'the agent step links to the agents page');
  assert.strictEqual(onlyAgentStep.querySelector('code'), null, 'no terminal command on today');

  // 5b. ORDER AND SOURCES:
  const sync = (slug, status) => ({ slug, status, name: slug, description: 'about ' + slug, href: '/app/sources/' + slug });
  const stepOrder = () => {
    const steps = surface.querySelector('.pulse-getting-started-steps');
    if (!steps) return [];
    return steps.children.map((step) => {
      for (const kind of ['thinking', 'source']) {
        const value = step.getAttribute('data-' + kind + '-step');
        if (value !== null && value !== undefined) return kind + ':' + value;
      }
      return step.hasAttribute('data-phone-step') ? 'phone' : step.hasAttribute('data-agent-step') ? 'agent' : 'unknown';
    });
  };
  const card = (over) => {
    setState({
      firstMinutesPayload: {
        window_open: true,
        devices_known: true,
        devices: [],
        thinking: { step: 'choose' },
        checks: { phone: false, thinking: false },
        ...over.minutes,
      },
      setupPayload: over.setup ?? null,
      agentsPayload: { connections: over.connections ?? [] },
      agentsSettled: true,
      sourcesSettled: over.sourcesSettled ?? true,
      sourcesPayload: over.syncs ? { syncs: over.syncs } : null,
      firstMinutesClosed: false,
    });
    updateGettingStartedSurface();
  };
  const fresh = [sync('email', 'available'), sync('bluesky', 'available'), sync('photos', 'available')];

  card({ syncs: fresh });
  assert.deepStrictEqual(stepOrder(), ['thinking:choose', 'phone', 'source:photos', 'source:email'],
    'thinking leads, then the phone, then photos and email, and an empty journal offers no agent');
  assert(surface.querySelector('[data-source-step="photos"]').querySelector('a[href="/app/sources/photos"]'), 'photos opens its own page');
  assert(surface.querySelector('.pulse-step-all').querySelector('a[href="/app/sources/"]'), 'every other source is one link away');

  card({ syncs: [sync('email', 'available'), sync('photos', 'connected')] });
  assert.deepStrictEqual(stepOrder(), ['thinking:choose', 'phone', 'source:email', 'agent'],
    'a connected source leaves the list, and the agent joins once something is in');

  card({ syncs: [sync('email', 'attention'), sync('photos', 'connected')] });
  assert.deepStrictEqual(stepOrder(), ['thinking:choose', 'phone', 'agent'], 'a source that is bringing things in is not offered again');
  assert.strictEqual(surface.querySelector('.pulse-step-all'), null, 'no link to the rest without a source row above it');

  // Signed in or scanned, with nothing chosen yet, brings nothing in.
  const done = { thinking: { step: 'none' }, checks: { phone: true, thinking: true } };
  card({ syncs: [sync('email', 'setting_up'), sync('photos', 'setting_up')], minutes: done });
  assert.deepStrictEqual(stepOrder(), ['source:photos', 'source:email'], 'a half-set-up source stays, and no agent leads an empty journal');
  for (const slug of ['photos', 'email']) {
    assert.match(surface.querySelector('[data-source-step="' + slug + '"]').innerHTML, /finish/, slug + ' offers to finish');
  }
  card({ syncs: fresh, minutes: done });
  assert.match(surface.querySelector('[data-source-step="photos"]').innerHTML, /open photos/, 'photos turns on in the app, so its button opens the page');

  // An imported archive is something to read, with no device paired.
  card({ syncs: fresh, minutes: { ...done, holds_anything: true } });
  assert.deepStrictEqual(stepOrder(), ['source:photos', 'source:email', 'agent'], 'the agent joins once anything is in');
  card({ syncs: [sync('photos', 'paused')], minutes: { thinking: { step: 'choose' } } });
  assert(stepOrder().includes('agent'), 'a paused source has brought things in');

  // The first step must not change under the owner while the page loads.
  card({ syncs: null, sourcesSettled: false, minutes: { ...done, holds_anything: true } });
  assert.strictEqual(surface.querySelector('[data-home-surface="getting-started"]'), null, 'the card waits until the sources are known');

  card({
    syncs: fresh,
    minutes: {
      thinking: { step: 'none' },
      checks: { phone: true, thinking: true },
      first_segment: { start_at: '2026-10-10T12:00:00Z', href: '/x', thinking: 'read' },
      holds_anything: true,
    },
  });
  assert.deepStrictEqual(stepOrder(), ['source:photos', 'source:email', 'agent'], 'sources lead once thinking and the phone are done');

  card({ syncs: fresh, connections: [{ id: 'agent-1' }], minutes: { thinking: { step: 'none' }, checks: { phone: true, thinking: true } } });
  assert.strictEqual(surface.querySelector('[data-home-surface="getting-started"]'), null, 'unused sources alone never keep the card up');

  card({ syncs: null });
  assert.deepStrictEqual(stepOrder(), ['thinking:choose', 'phone'], 'a source list that could not be read adds nothing');

  // This computer is offered only where setup says local thinking fits it well.
  for (const [fit, offered] of [['comfortable', true], ['tight', false], ['unknown', false], ['', false], [undefined, false]]) {
    card({ setup: { thinking: { capability: 'ok', fit, choice: 'later' } } });
    const step = surface.querySelector('[data-thinking-step="choose"]');
    assert.strictEqual(Boolean(step.querySelector('a[href="/app/thinking/#local-setup"]')), offered, `local offered for fit ${fit}`);
    assert(step.querySelector('a[href="/app/thinking/"]'), `every way to think stays one press away for fit ${fit}`);
  }

  // A read that fails keeps the rows that were there.
  card({ syncs: fresh });
  apiResolver = (url) => (url === '/app/sources/api/catalog' ? Promise.reject(new Error('down')) : Promise.resolve({}));
  await readSources();
  updateGettingStartedSurface();
  assert.deepStrictEqual(stepOrder(), ['thinking:choose', 'phone', 'source:photos', 'source:email'], 'a failed read keeps the rows');
  apiResolver = (url) => (url === '/app/sources/api/catalog' ? Promise.resolve({ syncs: [] }) : Promise.resolve({}));
  await readSources();
  assert.deepStrictEqual(stepOrder(), ['thinking:choose', 'phone'], 'a later read updates the card');
  apiResolver = null;
  setState({ sourcesPayload: null, setupPayload: null });

  // 6. DOWNLOADS:
  // Absent when downloads is missing or setup is 403
  setState({
    firstMinutesPayload: {
      window_open: true,
      devices_known: true,
      devices: [],
      checks: { phone: false, thinking: true },
    },
    setupPayload: null,
    agentsPayload: { connections: [] },
    agentsSettled: true,
  });
  renderPulse(welcomePulse);
  assert(!surface.querySelector('[data-download]'), 'no download lines when setupPayload is null');

  // Present for thinking and speech with downloading, error, cancelled
  for (const kind of ['thinking', 'speech']) {
    for (const dlState of ['downloading', 'error', 'cancelled']) {
      setState({
        firstMinutesPayload: {
          window_open: true,
          devices_known: true,
          devices: [],
          checks: { phone: false, thinking: true },
        },
        setupPayload: {
          downloads: {
            [kind]: {
              state: dlState,
              bytes_done: 1.2e9,
              bytes_total: 3.4e9,
            },
          },
        },
        agentsPayload: { connections: [] },
        agentsSettled: true,
      });
      renderPulse(welcomePulse);
      const dlEl = surface.querySelector(`[data-download="${kind}"][data-download-state="${dlState}"]`);
      assert(dlEl, `${kind} download in ${dlState} state rendered`);
      if (dlState === 'downloading') {
        assert(dlEl.querySelector(`[data-download-bar="${kind}"]`), `bar rendered for ${kind} downloading`);
      }
    }
  }

  // idle and complete omit the line
  for (const st of ['idle', 'complete']) {
    setState({
      firstMinutesPayload: {
        window_open: true,
        devices_known: true,
        devices: [],
        checks: { phone: false, thinking: true },
      },
      setupPayload: {
        downloads: {
          thinking: { state: st, bytes_done: 0, bytes_total: 100 },
          speech: { state: st, bytes_done: 0, bytes_total: 100 },
        },
      },
      agentsPayload: { connections: [] },
      agentsSettled: true,
    });
    renderPulse(welcomePulse);
    assert(!surface.querySelector('[data-download]'), `download line omitted for ${st} state`);
  }

  // Bar only when bytes_total > 0 and both finite
  setState({
    firstMinutesPayload: {
      window_open: true,
      devices_known: true,
      devices: [],
      checks: { phone: false, thinking: true },
    },
    setupPayload: {
      downloads: {
        thinking: { state: 'downloading', bytes_done: NaN, bytes_total: 1e9 },
      },
    },
    agentsPayload: { connections: [] },
    agentsSettled: true,
  });
  renderPulse(welcomePulse);
  assert(!surface.querySelector('[data-download-bar="thinking"]'), 'no bar when bytes_done is NaN');

  setState({
    firstMinutesPayload: {
      window_open: true,
      devices_known: true,
      devices: [],
      checks: { phone: false, thinking: true },
    },
    setupPayload: {
      downloads: {
        thinking: { state: 'downloading', bytes_done: 10, bytes_total: 0 },
      },
    },
    agentsPayload: { connections: [] },
    agentsSettled: true,
  });
  renderPulse(welcomePulse);
  assert(!surface.querySelector('[data-download-bar="thinking"]'), 'no bar when bytes_total is 0');

  // Speech retry button re-enables after non-2xx POST:
  setState({
    firstMinutesPayload: {
      window_open: true,
      devices_known: true,
      devices: [],
      checks: { phone: false, thinking: true },
    },
    setupPayload: {
      downloads: {
        speech: { state: 'error' },
      },
      actions: true,
    },
    agentsPayload: { connections: [] },
    agentsSettled: true,
    speechRetryInFlight: false,
  });
  renderPulse(welcomePulse);
  const speechRetryBtn = surface.querySelector('[data-speech-retry]');
  assert(speechRetryBtn, 'speech retry button present');
  assert(!speechRetryBtn.disabled, 'speech retry button initially enabled');

  apiRequests.length = 0;
  apiResolver = (url, options) => {
    if (url === '/init/api/action') {
      return Promise.reject(Object.assign(new Error('no'), { status: 409, reasonCode: 'invalid_operation_for_state' }));
    }
    return Promise.resolve({});
  };

  speechRetryBtn.click();
  assert(speechRetryBtn.disabled, 'button disabled while request in flight');
  assert.strictEqual(apiRequests.length, 1);
  assert.strictEqual(apiRequests[0].url, '/init/api/action');
  assert.strictEqual(apiRequests[0].method, 'POST');
  assert.strictEqual(apiRequests[0].noAuthRedirect, true);
  assert.deepStrictEqual(apiRequests[0].body, { action: 'retry_speech_download' });

  await settled();
  assert(!speechRetryBtn.disabled, 'button re-enabled after non-2xx POST');

  // The download can have started before the error: a read tells, by its id.
  const speech = (attempt, state = 'error') => ({
    window_open: true, devices_known: true, devices: [], checks: { phone: false, thinking: true },
    setup: { downloads: { speech: { state, attempt_id: attempt } }, actions: true },
  });
  const retrySpeech = async (after, error) => {
    let made = false;
    apiRequests.length = 0;
    const now = speech('one');
    setState({ firstMinutesPayload: now, setupPayload: now.setup, speechRetryInFlight: false });
    renderPulse(welcomePulse);
    apiResolver = (url, options) => {
      if (url === '/init/api/action') { made = true; return Promise.reject(error); }
      return Promise.resolve(url === '/app/home/api/first-minutes' ? (made ? after : now) : {});
    };
    surface.querySelector('[data-speech-retry]').click();
    await settled();
    return apiRequests.filter((one) => one.url === '/init/api/action').length;
  };
  const unsure = win.SolWrites.unsettledText('unconfirmed');
  const speechText = () => surface.querySelector('[data-download="speech"]')?.innerHTML || '';
  assert.strictEqual(await retrySpeech(speech('two', 'downloading'), new TypeError('Failed to fetch')), 1);
  assert(!surface.querySelector('[data-speech-retry]'), 'it has started, so there is nothing to retry');
  assert(!speechText().includes(unsure));
  assert.strictEqual(await retrySpeech(speech('one'), Object.assign(new Error('no'), { status: 500 })), 1);
  assert(speechText().includes(unsure), speechText());
  surface.querySelector('[data-speech-retry]').click();
  await settled();
  assert.strictEqual(questions.length, 1, 'a second download is the owner\'s to ask for');
  assert.strictEqual(apiRequests.filter((one) => one.url === '/init/api/action').length, 1);

  // The page locked before the answer: after the lock the button works again,
  // and the page doesn't say that nothing began.
  apiResolver = (url) => (url === '/init/api/action' ? new Promise(() => {})
    : Promise.resolve(url === '/app/home/api/first-minutes' ? speech('one') : {}));
  setState({ firstMinutesPayload: speech('one'), setupPayload: speech('one').setup, speechRetryInFlight: false });
  renderPulse(welcomePulse);
  win.SolQuestion.ask = async () => true;
  surface.querySelector('[data-speech-retry]').click();
  await settled();
  assert(surface.querySelector('[data-speech-retry]').disabled);
  win.SolWrites.lock();
  doc.dispatchEvent({ type: 'sol-dashboard-unlocked' });
  await settled();
  assert(!surface.querySelector('[data-speech-retry]').disabled, 'usable after the lock');
  assert(speechText().includes(unsure), speechText());
  setState({ firstMinutesPayload: speech('two'), setupPayload: speech('two').setup });
  renderPulse(welcomePulse);
  assert(!speechText().includes(unsure), 'nothing is unsure about a later try that failed');

  // A restart ends the process that would answer. The page waits for the
  // journal to be back and not to ask for it any more, and sends nothing else.
  const banner = doc.createElement('section');
  banner.id = 'security-banner';
  rootEl.appendChild(banner);
  const flagged = { security: { state: 'ok', flags: [{ subject: 'journal', restart: true }] } };
  const restarted = { security: { state: 'ok', flags: [] } };
  const pressRestart = async (error, reads) => {
    apiRequests.length = 0;
    activeTimers.clear();
    renderSecurity(flagged);
    apiResolver = (url) => {
      if (url === '/api/system/restart') return Promise.reject(error);
      if (url !== '/api/system/status') return Promise.resolve({});
      const next = reads.length > 1 ? reads.shift() : reads[0];
      return next instanceof Error ? Promise.reject(next) : Promise.resolve(next);
    };
    banner.querySelector('[data-security-restart-btn]').click();
    await settled();
  };
  const pass = async (delay) => {
    const due = [...activeTimers].find(([, timer]) => timer.delay === delay);
    assert(due, `something waits ${delay} ms`);
    activeTimers.delete(due[0]);
    due[1].fn();
    await settled();
  };
  const restarts = () => apiRequests.filter((one) => one.url === '/api/system/restart').length;
  await pressRestart(new TypeError('Failed to fetch'), [flagged, new TypeError('Failed to fetch'), restarted]);
  assert(banner.querySelector('[data-security-restart-btn]').disabled, 'it is still going down');
  await pass(3000);
  await pass(5000);
  assert.strictEqual(banner.hidden, true, 'the journal is back and asks for no restart');
  assert.strictEqual(restarts(), 1);
  await pressRestart(Object.assign(new Error('no'), { status: 500, serverMessage: 'no' }), [flagged]);
  assert(banner.innerHTML.includes(unsure), banner.innerHTML);
  assert(!banner.querySelector('[data-security-restart-btn]').disabled);
  assert.strictEqual(restarts(), 1);
  banner.remove?.();
  activeTimers.clear();

  // A missing bundled speech package is a repair, not a download: no retry,
  // and the journal's own guidance is shown.
  setState({
    firstMinutesPayload: {
      window_open: true,
      devices_known: true,
      devices: [],
      checks: { phone: false, thinking: true },
    },
    setupPayload: {
      downloads: {
        speech: { state: 'error', error: { code: 'speech_package_unavailable', detail: 'repair guidance' } },
      },
    },
    agentsPayload: { connections: [] },
    agentsSettled: true,
    speechRetryInFlight: false,
  });
  renderPulse(welcomePulse);
  assert(!surface.querySelector('[data-speech-retry]'), 'no retry for a missing speech package');
  assert(surface.querySelector('[data-speech-guidance]'), 'guidance shown for a missing speech package');
  assert.strictEqual(surface.querySelector('[data-download="speech"]').querySelectorAll('p').length, 1,
    'a missing speech package shows only the guidance, no download line');

  // A linked device reads the same progress but can't take setup actions:
  // the speech line shows without its retry, and the bars still render.
  setState({
    firstMinutesPayload: {
      window_open: true,
      devices_known: true,
      devices: [],
      checks: { phone: false, thinking: true },
    },
    setupPayload: {
      downloads: {
        speech: { state: 'error', error: { code: 'install_failed', detail: '' } },
        thinking: { state: 'downloading', bytes_done: 1, bytes_total: 4 },
      },
      actions: false,
    },
    agentsPayload: { connections: [] },
    agentsSettled: true,
    speechRetryInFlight: false,
  });
  renderPulse(welcomePulse);
  assert(surface.querySelector('[data-download="speech"][data-download-state="error"]'),
    'linked device: speech error line shown');
  assert(!surface.querySelector('[data-speech-retry]'), 'linked device: no speech retry');
  assert(surface.querySelector('[data-download-bar="thinking"]'), 'linked device: thinking bar rendered');

  // Progress, capability and the saved choice arrive with first minutes, for
  // a Localhost home and a linked-device home alike; nothing reads
  // /init/api/state.
  for (const actions of [true, false]) {
    apiRequests.length = 0;
    setState({ firstMinutesClosed: false, firstMinutesPayload: null, setupPayload: null, downloadTimer: null });
    apiResolver = (url) => {
      if (url === '/app/home/api/first-minutes') {
        return Promise.resolve({
          window_open: true,
          devices_known: true,
          devices: [],
          thinking: { step: 'choose' },
          checks: { phone: true, thinking: false },
          setup: {
            downloads: {
              speech: { state: 'downloading', bytes_done: 2, bytes_total: 8 },
              thinking: { state: 'idle', bytes_done: 0, bytes_total: 9 },
            },
            thinking: { capability: 'ok', choice: 'byo' },
            actions,
          },
        });
      }
      return Promise.resolve({});
    };
    await readFirstMinutes();
    assert(surface.querySelector('[data-download-bar="speech"]'), `speech bar from first minutes (actions ${actions})`);
    const continued = surface.querySelector('[data-thinking-step="byo"]');
    assert(continued, `saved choice from first minutes continues own model (actions ${actions})`);
    assert(continued.querySelector('a[href="/app/thinking/#byo-setup"]'), 'own-model continuation links to its setup');
    assert(getState().downloadTimer !== null, 'a download from first minutes arms the refresh timer');
    assert(apiRequests.every(r => r.url !== '/init/api/state'), 'no /init/api/state read');
  }

  // Capability from first minutes: an unchosen lane on a computer that can't
  // run local thinking says so.
  setState({ firstMinutesClosed: false, firstMinutesPayload: null, setupPayload: null, downloadTimer: null });
  apiResolver = (url) => {
    if (url === '/app/home/api/first-minutes') {
      return Promise.resolve({
        window_open: true,
        devices_known: true,
        devices: [],
        thinking: { step: 'choose' },
        checks: { phone: true, thinking: false },
        setup: { downloads: null, thinking: { capability: 'blocked', choice: null }, actions: false },
      });
    }
    return Promise.resolve({});
  };
  await readFirstMinutes();
  assert(surface.querySelector('[data-thinking-step="cant_run"]'), 'capability from first minutes renders cant_run');
  assert(!surface.querySelector('[data-download]'), 'unknown progress renders no download line');
  activeTimers.clear();
  setState({ downloadTimer: null });

  // 7. DOWNLOAD TIMER (15000 ms):
  timerLog.length = 0;
  activeTimers.clear();
  setState({
    firstMinutesPayload: {
      window_open: true,
      devices_known: true,
      devices: [],
      checks: { phone: false, thinking: true },
    },
    setupPayload: {
      downloads: { thinking: { state: 'downloading', bytes_done: 1, bytes_total: 10 } },
    },
    agentsPayload: { connections: [] },
    agentsSettled: true,
    downloadTimer: null,
  });

  // Re-read first minutes should schedule a 15000ms timer
  apiResolver = (url) => {
    if (url === '/app/home/api/first-minutes') {
      return Promise.resolve({
        window_open: true,
        setup: { downloads: { thinking: { state: 'downloading', bytes_done: 2, bytes_total: 10 } } },
      });
    }
    return Promise.resolve({});
  };
  await readFirstMinutes();
  assert(timerLog.some(t => t.delay === 15000), '15000ms timer scheduled while downloading');
  assert(getState().downloadTimer !== null, 'downloadTimer is active');

  // The timer refreshes first minutes alone
  apiRequests.length = 0;
  const armed = [...activeTimers.values()].find(t => t.delay === 15000);
  armed.fn();
  assert.deepStrictEqual(apiRequests.map(r => r.url), ['/app/home/api/first-minutes'],
    'the download timer re-reads first minutes only');
  await readFirstMinutes(); // joins the timer's in-flight read

  // Later read with nothing downloading clears timer
  apiResolver = (url) => {
    if (url === '/app/home/api/first-minutes') {
      return Promise.resolve({
        window_open: true,
        setup: { downloads: { thinking: { state: 'complete' } } },
      });
    }
    return Promise.resolve({});
  };
  await readFirstMinutes();
  assert(getState().downloadTimer === null, 'downloadTimer cleared when download finished');

  // 8. WINDOW CLOSED LATCHING:
  apiResolver = (url) => {
    if (url === '/app/home/api/first-minutes') {
      return Promise.resolve({ window_open: false });
    }
    return Promise.resolve({});
  };
  setState({ firstMinutesClosed: false });
  await readFirstMinutes();
  assert.strictEqual(getState().firstMinutesClosed, true, 'firstMinutesClosed latched on window_open: false');

  apiRequests.length = 0;
  // Further calls do not request first-minutes, setup, or agents
  await readFirstMinutes();
  await readAgents();
  doc.dispatchEvent({ type: 'visibilitychange' });
  assert.strictEqual(apiRequests.length, 0, 'no requests made after window_open: false latched');

  // 9. NEXT HEADING:
  // Absent when no step remains
  setState({
    firstMinutesPayload: {
      window_open: true,
      devices_known: true,
      devices: [],
      thinking: { step: 'none' },
      checks: { phone: true, thinking: true },
    },
    setupPayload: null,
    agentsPayload: { connections: null }, // agents step hidden, but check not done
    agentsSettled: true,
    firstMinutesClosed: false,
  });
  renderPulse(welcomePulse);
  assert(surface.querySelector('[data-home-surface="getting-started"]'), 'card shown for open agent check');
  assert(!surface.querySelector('[data-getting-started-next]'), '[data-getting-started-next] absent when no step remains');

  // Present when at least one step remains
  setState({
    firstMinutesPayload: {
      window_open: true,
      devices_known: true,
      devices: [],
      thinking: { step: 'choose' },
      checks: { phone: true, thinking: false },
    },
    setupPayload: null,
    agentsPayload: { connections: [{ id: 'a' }] },
    agentsSettled: true,
    firstMinutesClosed: false,
  });
  renderPulse(welcomePulse);
  assert(surface.querySelector('[data-getting-started-next]'), '[data-getting-started-next] present when a step remains');

  // 10. GETTING STARTED BESIDE THE WELCOME LINE:
  // Getting started comes and goes; the welcome line stays, exactly once.
  assert(surface.querySelector('[data-home-surface="getting-started"]'), 'card shown before the failed read');
  assert.strictEqual(surface.querySelectorAll('[data-home-surface="welcome"]').length, 1, 'one welcome line beside getting started');
  // Card removed and welcome line kept under vitals when a later read fails
  setState({
    firstMinutesPayload: null,
    setupPayload: null,
    agentsPayload: null,
    agentsSettled: true,
    firstMinutesClosed: false,
  });
  updateGettingStartedSurface();
  assert(!surface.querySelector('[data-home-surface="getting-started"]'), 'card removed on read failure');
  assert.strictEqual(surface.querySelectorAll('[data-home-surface="welcome"]').length, 1, 'still one welcome line');
  const restoredWelcome = surface.querySelector('[data-home-surface="welcome"]');
  assert(restoredWelcome, 'welcome line kept on read failure');
  assert.strictEqual(
    surface.children.indexOf(restoredWelcome),
    surface.children.indexOf(surface.querySelector('[data-home-surface="ready-to-shape"]')) + 1,
    'the welcome line stays directly under ready-to-shape'
  );

  // Response {} does not throw and does not latch
  apiResolver = () => Promise.resolve({});
  setState({ firstMinutesClosed: false });
  await readFirstMinutes();
  assert.strictEqual(getState().firstMinutesClosed, false, '{} does not latch firstMinutesClosed');

  // 11. ACTIVE DAY CARD PLACEMENT & SECTION DEFAULTS:
  const activePulse = {
    home_state: 'active',
    health_glance: { verdict: 'calm', severity: 'neutral', headline: 'devices quiet' },
    narrative_content: 'Some summary text',
    needs_you_items: [],
    today: '20261017',
    now: '2026-10-17T12:00:00Z',
    segment_count: 5,
    activities: [{ id: 1 }],
  };

  // Card shown
  setState({
    firstMinutesPayload: {
      window_open: true,
      devices_known: true,
      devices: [],
      thinking: { step: 'choose' },
      checks: { phone: false, thinking: false },
    },
    setupPayload: null,
    agentsPayload: { connections: [] },
    agentsSettled: true,
    firstMinutesClosed: false,
  });
  renderPulse(activePulse);

  const activeVitals = surface.querySelector('[data-home-surface="vitals"]');
  const activeGS = surface.querySelector('[data-home-surface="getting-started"]');
  assert(activeVitals, 'active vitals present');
  assert(activeGS, 'active getting-started present');
  assert.strictEqual(
    surface.children.indexOf(activeVitals),
    surface.children.indexOf(activeGS) + 1,
    'status directly under the card on active day'
  );
  assert.strictEqual(surface.children.indexOf(activeGS), 0, 'card leads the page on active day');

  // Live updates keep it there
  renderNarrative(activePulse);
  assert.strictEqual(
    surface.children.indexOf(surface.querySelector('[data-home-surface="getting-started"]')),
    0,
    'card still leads after renderNarrative'
  );

  renderVitals(activePulse);
  assert.strictEqual(
    surface.children.indexOf(surface.querySelector('[data-home-surface="getting-started"]')),
    0,
    'card still leads after a status re-render'
  );

  // Something wrong goes above it, for as long as it's wrong.
  const standing = () => surface.children.map(card => card.getAttribute('data-home-surface')).slice(0, 2);
  renderVitals({ ...activePulse, health_glance: { verdict: 'attention', severity: 'amber', headline: '1 thing needs attention',
    issues: [{ text: 'the disk is almost full', severity: 'amber', href: '/app/health/' }] } });
  assert.deepStrictEqual(standing(), ['vitals', 'getting-started'], 'a problem stands above the card');
  renderVitals({ ...activePulse, health_glance: { verdict: 'unreachable', severity: 'amber', headline: 'offline', issues: [] } });
  assert.deepStrictEqual(standing(), ['vitals', 'getting-started'], 'so does a journal that does not answer');
  renderVitals(activePulse);
  assert.deepStrictEqual(standing(), ['getting-started', 'vitals'], 'the card leads again once it clears');

  // 11b. THE DAY SWITCH:
  // A day with material opens on today; the panels follow the tab.
  assert.deepStrictEqual({ ...getSides() }, { paintedSide: 'today', selectedSide: 'today' }, 'a live day opens on today');
  const tabFor = side => surface.querySelector('#pulse-account-tab-' + side);
  const panelFor = side => surface.querySelector('#pulse-account-panel-' + side);
  assert.strictEqual(tabFor('today').getAttribute('aria-selected'), 'true');
  assert.strictEqual(tabFor('today').getAttribute('aria-controls'), 'pulse-account-panel-today');
  assert.strictEqual(panelFor('today').getAttribute('role'), 'tabpanel');
  assert.strictEqual(panelFor('yesterday').hasAttribute('hidden'), true);
  assert.strictEqual(surface.querySelector('[role="tablist"]') !== null, true, 'the switch is a tab list');
  // The date beside the switch is the shown side's day.
  assert.strictEqual(surface.querySelector('[data-account-day-text]').innerHTML.includes('20261017'), true);

  // A quiet day opens on yesterday, with yesterday's analysis day beside it.
  const quietPulse = { ...activePulse, segment_count: 0, activities: [], narrative_content: null, briefing_analysis_day: '20261016',
    briefing_exists: true, briefing_phase: 'morning', briefing_sections: { yesterday: '- a steady day.' }, briefing_meta: { generated: '2026-10-17T07:12:00' } };
  apiResolver = () => new Promise(() => {});
  setState({ firstMinutesPayload: null });
  renderPulse(quietPulse);
  assert.deepStrictEqual({ ...getSides() }, { paintedSide: 'yesterday', selectedSide: 'yesterday' }, 'a quiet day opens on yesterday');
  assert.strictEqual(panelFor('today').hasAttribute('hidden'), true);
  assert.strictEqual(surface.querySelector('[data-account-day-text]').innerHTML.includes('20261016'), true);

  // Today's first material arriving by a live refresh never flips the switch.
  apiResolver = (url) => url === '/app/home/api/pulse' ? Promise.resolve({ ...activePulse }) : new Promise(() => {});
  await readVitals();
  renderNarrative(activePulse);
  assert.strictEqual(getSides().selectedSide, 'yesterday', 'a refresh does not move the switch');

  // The owner's tap holds through refreshes.
  selectAccountSide('today', false);
  assert.strictEqual(panelFor('yesterday').hasAttribute('hidden'), true);
  assert.strictEqual(panelFor('today').hasAttribute('hidden'), false);
  renderBriefing({ exists: true, phase: 'active', analysis_day: '20261016', meta: null, sections: { yesterday: '- a steady day.' } });
  renderNarrative(activePulse);
  assert.strictEqual(getSides().selectedSide, 'today', "the owner's choice survives refreshes");
  assert.strictEqual(tabFor('today').getAttribute('aria-selected'), 'true');

  // Tab list order puts today first, yesterday second; arrow keys move selection and focus.
  const tabOrder = surface.querySelectorAll('[data-account-tab]').map(t => t.getAttribute('data-account-tab'));
  assert.deepStrictEqual(tabOrder, ['today', 'yesterday'], 'today tab precedes yesterday tab');
  handleDashboardKeydown({ key: 'ArrowRight', target: tabFor('today'), preventDefault() {} });
  assert.strictEqual(getSides().selectedSide, 'yesterday', 'ArrowRight moves from today to yesterday');
  assert.strictEqual(doc.activeElement, tabFor('yesterday'), 'focus follows the selection');
  handleDashboardKeydown({ key: 'Home', target: tabFor('yesterday'), preventDefault() {} });
  assert.strictEqual(getSides().selectedSide, 'today', 'Home moves to today');
  handleDashboardKeydown({ key: 'End', target: tabFor('today'), preventDefault() {} });
  assert.strictEqual(getSides().selectedSide, 'yesterday', 'End moves to yesterday');

  // The same account again leaves the side alone; a changed one is drawn, and
  // focus inside it comes back to the same link.
  selectAccountSide('yesterday', false);
  const runLink = panelFor('yesterday').querySelector('a');
  assert(runLink, 'the yesterday side links its run');
  runLink.focus();
  renderBriefing({ exists: true, phase: 'active', analysis_day: '20261016', meta: null, sections: { yesterday: '- a steady day.' } });
  assert.strictEqual(doc.activeElement, runLink, 'the same account is not drawn again');
  renderBriefing({ exists: true, phase: 'active', analysis_day: '20261016', meta: null, sections: { yesterday: '- a steady day, then rain.' } });
  assert.strictEqual(doc.activeElement && doc.activeElement.getAttribute('href'), runLink.getAttribute('href'), 'focus returns to the same link');
  assert.notStrictEqual(doc.activeElement, runLink, 'the link was re-rendered');

  // The activities under it are left alone the same way, focus included.
  apiResolver = (url) => (url.includes('/app/activities/api/day/')
    ? Promise.resolve({ items: [{ id: 'one', facet: 'work', title: 'a walk' }, { id: 'two', facet: 'work', title: 'a call' }] })
    : new Promise(() => {}));
  const dayBefore = { exists: true, phase: 'active', analysis_day: '20261015', meta: null, sections: { yesterday: '- a walk and a call.' } };
  renderBriefing(dayBefore);
  await new Promise(resolve => setImmediate(resolve));
  const activityLink = panelFor('yesterday').querySelectorAll('.pulse-activity')[1];
  assert(activityLink, 'the activities are listed');
  activityLink.focus();
  renderBriefing(dayBefore);
  assert.strictEqual(panelFor('yesterday').contains(activityLink), true, 'the same activities are not drawn again');
  assert.strictEqual(doc.activeElement, activityLink, 'focus stays on the activity');

  // A new day whose account reads the same doesn't keep the old day's list.
  const activities = (names) => ({ items: names.map(name => ({ id: name, facet: 'work', title: name })) });
  apiResolver = (url) => (url.includes('/day/20261014/') ? Promise.resolve(activities(['old one', 'old two'])) : new Promise(() => {}));
  const unwritten = (day) => ({ exists: false, phase: 'pending', analysis_day: day, meta: null, sections: {} });
  renderBriefing(unwritten('20261014'));
  await new Promise(resolve => setImmediate(resolve));
  assert.strictEqual(panelFor('yesterday').querySelectorAll('.pulse-activity').length, 2, 'control: the old day is listed');
  renderBriefing(unwritten('20261012'));
  assert.strictEqual(panelFor('yesterday').querySelectorAll('.pulse-activity').length, 0, 'and goes with its day');

  // Nor does the old day's reply, however late, put its list under the new one.
  const replies = {};
  apiResolver = (url) => { const day = /\/day\/(\d{8})\//.exec(url); return new Promise(resolve => { if (day) replies[day[1]] = resolve; }); };
  const listed = () => panelFor('yesterday').querySelectorAll('.pulse-activity-text').map(e => e.innerHTML);
  renderBriefing(unwritten('20261011'));
  renderBriefing(unwritten('20261010'));
  replies['20261011'](activities(['late old one']));
  await new Promise(resolve => setImmediate(resolve));
  assert.deepStrictEqual([...listed()], [], 'the old reply first');
  replies['20261010'](activities(['new one']));
  await new Promise(resolve => setImmediate(resolve));
  assert.deepStrictEqual([...listed()], ['new one']);
  renderBriefing(unwritten('20261009'));
  renderBriefing(unwritten('20261008'));
  replies['20261008'](activities(['newest one']));
  await new Promise(resolve => setImmediate(resolve));
  replies['20261009'](activities(['late old one']));
  await new Promise(resolve => setImmediate(resolve));
  assert.deepStrictEqual([...listed()], ['newest one'], 'the old reply last');
  apiResolver = (url) => (url.includes('/day/20261013/') ? Promise.resolve(activities(['1', '2', '3', '4', '5', '6', '7', '8'])) : new Promise(() => {}));

  // "show all" keeps focus inside yesterday's panel on the first activity link
  // so arrow keys scroll instead of switching day tabs.
  renderBriefing(unwritten('20261013'));
  await new Promise(resolve => setImmediate(resolve));
  const showAll = panelFor('yesterday').querySelector('[data-yesterday-activities-show-all]');
  assert(showAll, 'control: some are not shown');
  showAll.focus();
  showAll.dispatchEvent({ type: 'click', detail: 0, preventDefault() {}, stopPropagation() {} });
  const yesterdayLinks = panelFor('yesterday').querySelectorAll('.pulse-activity');
  assert.strictEqual(yesterdayLinks.length, 8, 'all are shown');
  assert.strictEqual(doc.activeElement, yesterdayLinks[0], 'focus moves to first yesterday activity link');
  assert.strictEqual(doc.activeElement.lastFocusOptions?.preventScroll, true, 'focus does not force scroll');
  doc.activeElement.dispatchEvent({ type: 'keydown', key: 'ArrowDown', preventDefault() {}, stopPropagation() {} });
  doc.activeElement.dispatchEvent({ type: 'keydown', key: 'ArrowRight', preventDefault() {}, stopPropagation() {} });
  assert.strictEqual(getSides().selectedSide, 'yesterday', 'arrow keys after show all do not switch day tabs');

  // Yesterday is listed the way today is: newest first, an activity filed under
  // two facets once, hidden ones left out, and how many there were.
  const filed = (facet, id, start_min, hidden = false) => ({ id, facet, title: id, start_min, hidden });
  const byFacet = [
    filed('home', 'tea', 480), filed('home', 'dinner', 1140), filed('home', 'untimed', null), filed('home', 'both', 720),
    filed('work', 'both', 720), filed('work', 'standup', 540), filed('work', 'review', 900), filed('work', 'private', 1200, true),
    filed('work', 'email', 600), filed('work', 'wrap up', 1020), filed('work', 'call', 660),
  ];
  const newestFirst = ['dinner', 'wrap up', 'review', 'both', 'call', 'email', 'standup', 'tea', 'untimed'];
  apiResolver = (url) => (url.includes('/day/20261007/') ? Promise.resolve({ items: byFacet }) : new Promise(() => {}));
  renderBriefing(unwritten('20261007'));
  await new Promise(resolve => setImmediate(resolve));
  const counted = () => panelFor('yesterday').querySelector('[data-yesterday-activities-host]').querySelector('.pulse-yesterday-subhead').innerHTML;
  const quantity = ['quantity', win.JournalI18n.cardinalQuantity(9)];
  assert.deepStrictEqual([...listed()], newestFirst.slice(0, 6), 'the newest six, whatever their facet');
  assert.strictEqual(counted(), win.JournalI18n.renderHtml('journal.window.home.today.activity.preview.count',
    [quantity, ['preview_count', '6'], ['activity_count', '9']]), 'counted as today counts');
  assert.strictEqual(panelFor('yesterday').querySelectorAll('.pulse-activity')[3].getAttribute('href'),
    '/app/activities/20261007?facet=home#home/both', 'one filed twice opens where it was first filed');
  panelFor('yesterday').querySelector('[data-yesterday-activities-show-all]').click();
  assert.deepStrictEqual([...listed()], newestFirst, 'show all keeps the order');
  assert.strictEqual(counted(), win.JournalI18n.renderHtml('journal.window.home.today.activity.count',
    [quantity, ['activity_count', '9']]), 'and says how many');
  apiResolver = () => new Promise(() => {});

  // An account with an empty yesterday section is still an account.
  renderBriefing({ exists: true, phase: 'active', analysis_day: '20261016', meta: null, sections: {} });
  assert.strictEqual(panelFor('yesterday').querySelector('.pulse-briefing-status-link'), null, 'never "not written" for an account');
  assert(panelFor('yesterday').querySelector('.pulse-briefing-placeholder'), 'says the section is empty');

  // A missing account painted on today rides the waiting list until a
  // briefing read brings it.
  const missingNight = { ...activePulse, briefing_analysis_day: '20261016', briefing_exists: false, briefing_phase: 'missing',
    yesterday_processing: { mode: 'degraded', summary_line: "some overnight processing didn't finish.",
      gap_links: [{ text: "yesterday wasn't written up.", href: '/app/thinking/#runs/20261016/morning_briefing' }], status_reasons: ['briefing_missing'] } };
  renderPulse(missingNight);
  const accountRow = () => surface.querySelector('[data-home-surface="vitals"]').querySelector('[href="/app/thinking/#runs/20261016/morning_briefing"]');
  assert(accountRow(), 'the missing account is a waiting row when the switch opened on today');
  renderBriefing({ exists: true, phase: 'active', analysis_day: '20261016', meta: null, sections: { yesterday: '- late, but here.' } });
  assert.strictEqual(accountRow(), null, 'an account that arrives takes its row away');

  // The zone note sits beside the date when the journal's zone differs, and
  // survives a refresh that re-renders the date.
  const placed = [];
  win.JournalClock = { placeNote(anchor, options) { placed.push({ anchor, options }); } };
  renderPulse(activePulse);
  assert(placed.some(entry => entry.anchor.hasAttribute('data-account-day')), 'zone note anchored beside the date');
  placed.length = 0;
  renderBriefing({ exists: true, phase: 'active', analysis_day: '20261016', meta: null, sections: {} });
  selectAccountSide('yesterday', false);
  assert(placed.some(entry => entry.anchor.hasAttribute('data-account-day')), 'zone note placed again after the date changes');
  delete win.JournalClock;

  // 12. SAY A SENTENCE LAYER (PROOF) TESTS:
  const shownStates = ['transcribing', 'nothing_heard', 'failed', 'heard'];
  for (const st of shownStates) {
    const proofObj = {
      state: st,
      start_at: '2026-10-10T12:00:00Z',
      href: st === 'failed' ? '/app/health/' : (st === 'heard' ? '/app/memories/20261010?stream=phone#120000_300' : undefined),
      text: st === 'heard' ? 'hello test speech' : undefined,
      fresh: st === 'heard' ? true : undefined,
    };
    setState({
      firstMinutesPayload: {
        window_open: true,
        devices_known: true,
        devices: [],
        first_segment: {
          start_at: '2026-10-10T12:00:00Z',
          href: '/app/memories/20261010?stream=phone#120000_300',
          thinking: 'read',
        },
        checks: { phone: false, thinking: true, heard: false },
        proof: proofObj,
      },
      setupPayload: null,
      agentsPayload: { connections: [] },
      agentsSettled: true,
      firstMinutesClosed: false,
    });
    updateGettingStartedSurface();

    const gsCard = surface.querySelector('[data-home-surface="getting-started"]');
    assert(gsCard, 'getting-started card present for state ' + st);
    const proofEl = gsCard.querySelector('[data-proof-state="' + st + '"]');
    assert(proofEl, 'data-proof-state="' + st + '" present inside card');

    const segThinkingEl = gsCard.querySelector('[data-segment-thinking]');
    const nextEl = gsCard.querySelector('[data-getting-started-next]');
    assert(segThinkingEl, 'segment-thinking present');
    assert(nextEl, 'getting-started-next present');

    const segIdx = gsCard.children.indexOf(segThinkingEl);
    const proofIdx = gsCard.children.indexOf(proofEl);
    const nextIdx = gsCard.children.indexOf(nextEl);
    assert(segIdx < proofIdx, 'proof element sits after segment-thinking for ' + st);
    assert(proofIdx < nextIdx, 'proof element sits before getting-started-next for ' + st);

    if (st === 'failed') {
      const a = proofEl.querySelector('a');
      assert(a, 'failed state has anchor');
      assert.strictEqual(a.getAttribute('href'), '/app/health/', 'failed anchor points to /app/health/');
    } else if (st === 'heard') {
      const a = proofEl.querySelector('a');
      assert(a, 'heard state has anchor');
      assert.strictEqual(a.getAttribute('href'), proofObj.href, 'heard anchor matches payload href');
    } else {
      assert.strictEqual(proofEl.querySelector('a'), null, 'no anchor inside proof element for ' + st);
    }
  }

  // Until sound reaches the journal there is nothing to say a sentence into,
  // and that alone doesn't keep the card up.
  for (const st of ['waiting', 'no_audio']) {
    for (const phone of [false, true]) {
      setState({
        firstMinutesPayload: {
          window_open: true,
          devices_known: true,
          devices: [],
          checks: { phone, thinking: true, heard: false },
          proof: { state: st },
        },
        setupPayload: null,
        agentsPayload: { connections: [{ id: 'agent-1' }] },
        agentsSettled: true,
        firstMinutesClosed: false,
      });
      updateGettingStartedSurface();
      assert.strictEqual(surface.querySelector('[data-proof-state]'), null, 'no sentence asked for in state ' + st);
      assert.strictEqual(Boolean(surface.querySelector('[data-home-surface="getting-started"]')), !phone, 'card follows the other steps in state ' + st);
    }
  }

  // Fresh heard vs not-fresh heard and XSS escaping
  setState({
    firstMinutesPayload: {
      window_open: true,
      devices_known: true,
      devices: [],
      checks: { phone: false, thinking: true },
      proof: {
        state: 'heard',
        start_at: '2026-10-10T12:00:00Z',
        href: '/app/memories/test',
        text: '<img src=x onerror=alert(1)>',
        fresh: true,
      },
    },
    setupPayload: null,
    agentsPayload: { connections: [] },
    agentsSettled: true,
    firstMinutesClosed: false,
  });
  updateGettingStartedSurface();
  const freshGsCard = surface.querySelector('[data-home-surface="getting-started"]');
  const freshProofEl = freshGsCard.querySelector('[data-proof-state="heard"]');
  assert(freshProofEl, 'fresh heard proof element present');
  assert(freshProofEl.querySelector('q'), 'fresh heard has q element');
  assert.strictEqual(freshProofEl.querySelector('img'), null, 'XSS img not rendered in DOM');

  // Not fresh heard: has link, no q
  setState({
    firstMinutesPayload: {
      window_open: true,
      devices_known: true,
      devices: [],
      checks: { phone: false, thinking: true },
      proof: {
        state: 'heard',
        start_at: '2026-10-10T12:00:00Z',
        href: '/app/memories/test',
        text: 'stale speech',
        fresh: false,
      },
    },
    setupPayload: null,
    agentsPayload: { connections: [] },
    agentsSettled: true,
    firstMinutesClosed: false,
  });
  updateGettingStartedSurface();
  const staleGsCard = surface.querySelector('[data-home-surface="getting-started"]');
  const staleProofEl = staleGsCard.querySelector('[data-proof-state="heard"]');
  assert(staleProofEl, 'stale heard proof element present');
  assert(staleProofEl.querySelector('a'), 'stale heard has link');
  assert.strictEqual(staleProofEl.querySelector('q'), null, 'stale heard has no q element');

  // none and missing proof render no data-proof-state
  for (const pr of [{ state: 'none' }, undefined]) {
    setState({
      firstMinutesPayload: {
        window_open: true,
        devices_known: true,
        devices: [],
        checks: { phone: false, thinking: true },
        proof: pr,
      },
      setupPayload: null,
      agentsPayload: { connections: [] },
      agentsSettled: true,
      firstMinutesClosed: false,
    });
    updateGettingStartedSurface();
    const c = surface.querySelector('[data-home-surface="getting-started"]');
    assert(c, 'card present');
    assert.strictEqual(c.querySelector('[data-proof-state="none"]'), null, 'none state has no proof element');
    assert.strictEqual(c.querySelector('[data-proof-state]'), null, 'no proof element when state is none or missing');
  }

  // Visibility: phone true, thinking true, agents done
  // checks.heard: null hides card
  setState({
    firstMinutesPayload: {
      window_open: true,
      devices_known: true,
      devices: [],
      checks: { phone: true, thinking: true, heard: null },
      proof: { state: 'none' },
    },
    setupPayload: null,
    agentsPayload: { connections: [{ id: 'agent-1' }] },
    agentsSettled: true,
    firstMinutesClosed: false,
  });
  updateGettingStartedSurface();
  assert.strictEqual(
    surface.querySelector('[data-home-surface="getting-started"]'),
    null,
    'checks.heard null hides card when other checks done'
  );

  // checks.heard: false shows card
  setState({
    firstMinutesPayload: {
      window_open: true,
      devices_known: true,
      devices: [],
      checks: { phone: true, thinking: true, heard: false },
      proof: { state: 'transcribing', start_at: '2026-10-10T12:00:00Z' },
    },
    setupPayload: null,
    agentsPayload: { connections: [{ id: 'agent-1' }] },
    agentsSettled: true,
    firstMinutesClosed: false,
  });
  updateGettingStartedSurface();
  assert(
    surface.querySelector('[data-home-surface="getting-started"]'),
    'checks.heard false shows card even when other checks done'
  );

  // Timer tests at end of runTests
  timerLog.length = 0;
  activeTimers.clear();
  setState({ firstMinutesClosed: false, downloadTimer: null, firstMinutesPayload: null, setupPayload: null });

  // 1. a first-minutes read with no download and no pending proof does not arm timer
  apiResolver = (url) => {
    if (url === '/app/home/api/first-minutes') {
      return Promise.resolve({ window_open: true, setup: { downloads: { thinking: { state: 'idle' } } } });
    }
    return Promise.resolve({});
  };
  await readFirstMinutes();
  assert.strictEqual(getState().downloadTimer, null, 'no download and no pending proof does not arm timer');

  // 2. following readFirstMinutes with proof.state: "waiting" arms 15000ms timer
  timerLog.length = 0;
  apiResolver = (url) => {
    if (url === '/app/home/api/first-minutes') {
      return Promise.resolve({
        window_open: true,
        proof: { state: 'waiting' },
      });
    }
    return Promise.resolve({});
  };
  await readFirstMinutes();
  assert(timerLog.some(t => t.delay === 15000), '15000ms timer scheduled on waiting proof');
  const timerAfterWaiting = getState().downloadTimer;
  assert(timerAfterWaiting !== null, 'downloadTimer is active for waiting proof');

  // 3. a later read still waiting, with no download, leaves the timer armed
  apiResolver = (url) => {
    if (url === '/app/home/api/first-minutes') {
      return Promise.resolve({
        window_open: true,
        proof: { state: 'waiting' },
        setup: { downloads: { thinking: { state: 'idle' } } },
      });
    }
    return Promise.resolve({});
  };
  await readFirstMinutes();
  assert.strictEqual(getState().downloadTimer, timerAfterWaiting, 'later read with no download leaves timer armed');

  // 4. transcribing arms timer
  timerLog.length = 0;
  setState({ firstMinutesClosed: false, downloadTimer: null, firstMinutesPayload: null });
  apiResolver = (url) => {
    if (url === '/app/home/api/first-minutes') {
      return Promise.resolve({
        window_open: true,
        proof: { state: 'transcribing', start_at: '2026-10-10T12:00:00Z' },
      });
    }
    return Promise.resolve({});
  };
  await readFirstMinutes();
  assert(timerLog.some(t => t.delay === 15000), '15000ms timer scheduled for transcribing');
  assert(getState().downloadTimer !== null, 'downloadTimer is active for transcribing');

  // 5. heard with fresh: true arms timer
  timerLog.length = 0;
  setState({ firstMinutesClosed: false, downloadTimer: null, firstMinutesPayload: null });
  apiResolver = (url) => {
    if (url === '/app/home/api/first-minutes') {
      return Promise.resolve({
        window_open: true,
        proof: {
          state: 'heard',
          start_at: '2026-10-10T12:00:00Z',
          href: '/app/memories/test',
          text: 'fresh text',
          fresh: true,
        },
      });
    }
    return Promise.resolve({});
  };
  await readFirstMinutes();
  assert(timerLog.some(t => t.delay === 15000), '15000ms timer scheduled for fresh heard');
  assert(getState().downloadTimer !== null, 'downloadTimer is active for fresh heard');

  // 6. heard with fresh: false leaves downloadTimer null
  timerLog.length = 0;
  setState({ firstMinutesClosed: false, downloadTimer: null, firstMinutesPayload: null });
  apiResolver = (url) => {
    if (url === '/app/home/api/first-minutes') {
      return Promise.resolve({
        window_open: true,
        proof: {
          state: 'heard',
          start_at: '2026-10-10T12:00:00Z',
          href: '/app/memories/test',
          text: 'stale text',
          fresh: false,
        },
      });
    }
    return Promise.resolve({});
  };
  await readFirstMinutes();
  assert.strictEqual(getState().downloadTimer, null, 'heard with fresh false leaves downloadTimer null');

  // Connected-agent zero-request starter prompts & Home one-time pin offer bar
  const wholeGrant = (categories) => ({
    read: { scope: { kind: 'whole_journal' }, categories },
  });
  setState({
    firstMinutesPayload: {
      window_open: true,
      devices_known: true,
      devices: [],
      checks: { phone: true, thinking: true, heard: null },
      proof: { state: 'none' },
    },
    setupPayload: null,
    agentsPayload: {
      connections: [
        {
          id: 'agent-zero',
          name: 'Claude Code',
          requests_this_week: 0,
          permission: wholeGrant(['transcripts', 'facets', 'entities', 'places', 'places_names']),
        },
      ],
      journal_kinds: {
        transcript_days_7_plus: true,
        has_summaries: false,
        has_entities: true,
        has_places: true,
        has_photos: false,
        has_transcripts: true,
      },
    },
    agentsSettled: true,
    firstMinutesClosed: false,
  });
  renderPulse({ ...welcomePulse, needs_you_items: [] });
  const starterGs = surface.querySelector('[data-home-surface="getting-started"]');
  assert(starterGs, 'zero-request connected agent with qualifying kinds keeps Getting Started visible');
  assert(!starterGs.querySelector('[data-agent-step]'), 'connect-an-agent step is hidden once connected');
  const starterBlock = starterGs.querySelector('[data-home-agent-ideas]');
  assert(starterBlock, 'connected-agent starter ideas block rendered');
  // Without has_summaries, chapter and people-circles stay gated out; entities and places-list qualify.
  assert(!starterBlock.querySelector('[data-agent-idea="chapter"]'), 'chapter gated on has_summaries');
  assert(!starterBlock.querySelector('[data-agent-idea="people-circles"]'), 'people-circles gated on has_summaries');
  assert(starterBlock.querySelector('[data-agent-idea="entities"]'), 'entities starter shown');
  assert(starterBlock.querySelector('[data-agent-idea="places-list"]'), 'places_names precision selects places-list');
  const copyIdeaBtn = starterBlock.querySelector('[data-copy-agent-idea]');
  assert(copyIdeaBtn, 'copy starter idea button present');
  const beforeLabel = copyIdeaBtn.innerHTML;
  win.__copied = null;
  copyIdeaBtn.click();
  assert.strictEqual(win.__copied, copyIdeaBtn.getAttribute('data-prompt'), 'clicking copy copies starter prompt');
  assert.strictEqual(copyIdeaBtn.innerHTML, beforeLabel, 'button label does not flip synchronously before copy resolves');
  await settled();
  assert.strictEqual(
    copyIdeaBtn.innerHTML,
    win.JournalI18n.renderHtml('journal.window.agents.visible.text.copied'),
    'button label updates to copied key after copy resolves',
  );

  // Once requests_this_week > 0, starter hides and Getting Started closes when other checks are done.
  setState({
    agentsPayload: {
      connections: [
        {
          id: 'agent-zero',
          name: 'Claude Code',
          requests_this_week: 3,
          permission: wholeGrant(['transcripts', 'entities']),
        },
      ],
      journal_kinds: { has_entities: true, has_transcripts: true },
    },
  });
  updateGettingStartedSurface();
  assert.strictEqual(surface.querySelector('[data-home-surface="getting-started"]'), null, 'starter hides once agent has requests_this_week > 0');

  // When 0 prompts qualify (empty journal_kinds), starter never renders an empty card.
  setState({
    agentsPayload: {
      connections: [
        {
          id: 'agent-zero',
          name: 'Claude Code',
          requests_this_week: 0,
          permission: wholeGrant(['transcripts']),
        },
      ],
      journal_kinds: { has_transcripts: false },
    },
  });
  updateGettingStartedSurface();
  assert.strictEqual(surface.querySelector('[data-home-surface="getting-started"]'), null, 'starter hides when 0 prompts qualify');

  // Home pin offer bar mounts at most 1 candidate whose view shouldShowPinOffer approves.
  const mountedOffers = [];
  win.solShellChrome = {
    shouldShowPinOffer(view) { return view === 'map' || view === 'speakers'; },
    mountPinOffer(host, spec) {
      host.removeAttribute('hidden');
      mountedOffers.push(spec);
    },
  };
  renderPulse({
    ...welcomePulse,
    pin_candidates: [
      { view: 'body', kind: 'body' },
      { view: 'map', kind: 'location' },
      { view: 'speakers', kind: 'unnamed' },
    ],
  });
  assert.strictEqual(mountedOffers.length, 1, 'at most one pin offer mounted per render');
  assert.strictEqual(mountedOffers[0].view, 'map', 'first qualifying candidate wins');
  assert.strictEqual(
    mountedOffers[0].message,
    win.JournalI18n.render('journal.window.pin.offer.map.location.text'),
    'location kind maps to honest location offer key',
  );
  delete win.solShellChrome;

  await dayCardOverTime();
  await copyAgentIdeaFeedback();
  await showAllAndAccountFocus();
  await yesterdayActivitiesRefreshLifecycle();
  await firstPulseDuringStreamLoss(welcomePulse);
  console.log('all getting_started_render acceptance assertions passed');
}

async function copyAgentIdeaFeedback() {
  const copiedHtml = win.JournalI18n.renderHtml('journal.window.agents.visible.text.copied');
  const prevConvey = win.convey;
  const prevNavigator = win.navigator;
  const prevLogError = win.logError;
  const prevAppEvents = win.appEvents;
  const logged = [];
  win.logError = (error, meta) => { logged.push({ error, meta }); };
  const unhandled = [];
  const onUnhandled = (reason) => { unhandled.push(reason); };
  process.on('unhandledRejection', onUnhandled);
  const grant = { read: { scope: { kind: 'whole_journal' }, categories: ['transcripts', 'entities'] } };
  const firstMinutes = {
    window_open: true,
    devices_known: true,
    devices: [],
    checks: { phone: true, thinking: true, heard: null },
    proof: { state: 'none' },
  };
  const welcome = {
    home_state: 'welcome',
    health_glance: { verdict: 'ok', severity: 'green', headline: 'ready' },
    needs_you_items: [],
    narrative_content: null,
    today: '20261017',
    now: '2026-10-17T14:00:00Z',
    segment_count: 0,
    activities: [],
  };
  let agentsState = {
    connections: [{ id: 'agent-zero', name: 'Claude Code', requests_this_week: 0, permission: grant }],
    journal_kinds: { has_entities: true, has_transcripts: true },
  };
  win.appEvents = {
    linkLost: () => false,
    onLink: () => () => {},
    onConnectionState(cb) { cb({ connected: true, state: 'connected' }); return () => {}; },
    listen() { return () => {}; },
  };
  apiResolver = (url) => {
    if (url === '/app/home/api/pulse') return Promise.resolve(structuredClone(welcome));
    if (url === '/app/home/api/first-minutes') return Promise.resolve(structuredClone(firstMinutes));
    if (url === '/app/agents/api/state') return Promise.resolve(structuredClone(agentsState));
    return Promise.resolve({});
  };
  const mountStarter = async () => {
    agentsState = {
      connections: [{ id: 'agent-zero', name: 'Claude Code', requests_this_week: 0, permission: grant }],
      journal_kinds: { has_entities: true, has_transcripts: true },
    };
    rootEl._listeners = {};
    surface.innerHTML = '';
    await win.SolViews.mount('home', { reportReady() {} });
    await settled();
    const btn = surface.querySelector('[data-copy-agent-idea]');
    assert(btn, 'starter idea copy button rendered');
    return btn;
  };
  const deferred = () => {
    let resolve;
    let reject;
    const promise = new Promise((res, rej) => { resolve = res; reject = rej; });
    return { promise, resolve, reject };
  };
  try {
    // Pending shell helper promise stays unchanged until resolution.
    let d = deferred();
    win.convey = { copyToClipboard: () => d.promise };
    let btn = await mountStarter();
    const before = btn.innerHTML;
    btn.click();
    await settled();
    assert.strictEqual(btn.innerHTML, before, 'pending shell copy does not flip label');
    d.resolve();
    await settled();
    assert.strictEqual(btn.innerHTML, copiedHtml, 'resolved shell copy flips label');

    // Rejected shell helper promise logs error and leaves label unchanged.
    logged.length = 0;
    win.convey = { copyToClipboard: () => Promise.reject(new Error('denied')) };
    btn = await mountStarter();
    btn.click();
    await settled();
    assert.strictEqual(btn.innerHTML, before, 'rejected shell copy leaves label unchanged');
    assert.strictEqual(logged.length, 1, 'rejected shell copy logs error');

    // Synchronous throw from shell helper logs error and leaves label unchanged.
    logged.length = 0;
    win.convey = { copyToClipboard: () => { throw new Error('sync boom'); } };
    btn = await mountStarter();
    btn.click();
    await settled();
    assert.strictEqual(btn.innerHTML, before, 'throwing shell copy leaves label unchanged');
    assert.strictEqual(logged.length, 1, 'throwing shell copy logs error');

    // Fallback navigator.clipboard.writeText resolves asynchronously.
    d = deferred();
    win.convey = {};
    let wrote = null;
    win.navigator = { clipboard: { writeText(text) { wrote = text; return d.promise; } } };
    btn = await mountStarter();
    btn.click();
    assert.strictEqual(wrote, btn.getAttribute('data-prompt'), 'fallback writes prompt');
    assert.strictEqual(btn.innerHTML, before, 'fallback stays unchanged while pending');
    d.resolve();
    await settled();
    assert.strictEqual(btn.innerHTML, copiedHtml, 'fallback flips label after resolve');

    // Fallback rejection & sync throw leave label unchanged and log error.
    for (const writeText of [() => Promise.reject(new Error('denied')), () => { throw new Error('blocked'); }]) {
      logged.length = 0;
      win.navigator = { clipboard: { writeText } };
      btn = await mountStarter();
      btn.click();
      await settled();
      assert.strictEqual(btn.innerHTML, before, 'failed fallback leaves label unchanged');
      assert.strictEqual(logged.length, 1, 'failed fallback logs error');
    }

    // Missing both shell helper and navigator does not throw or flip label.
    delete win.navigator;
    btn = await mountStarter();
    btn.click();
    await settled();
    assert.strictEqual(btn.innerHTML, before, 'missing clipboard leaves label unchanged');

    // Detaching button via real updateGettingStartedSurface before resolve skips mutation.
    d = deferred();
    win.convey = { copyToClipboard: () => d.promise };
    btn = await mountStarter();
    assert.strictEqual(btn.isConnected, true, 'control: button is connected');
    btn.click();
    win.__home_test.setState({
      agentsPayload: {
        connections: [{ id: 'agent-zero', name: 'Claude Code', requests_this_week: 2, permission: grant }],
        journal_kinds: { has_entities: true, has_transcripts: true },
      },
    });
    win.__home_test.updateGettingStartedSurface();
    assert.strictEqual(btn.isConnected, false, 'updateGettingStartedSurface detached the button');
    d.resolve();
    await settled();
    assert.strictEqual(btn.innerHTML, before, 'detached button is not mutated on resolve');

    // Real view disposal via SolViews.dispose() before resolve skips mutation even while button stays in DOM.
    d = deferred();
    win.convey = { copyToClipboard: () => d.promise };
    btn = await mountStarter();
    btn.click();
    const prevCtx = win.SolViews.current().ctx;
    win.SolViews.dispose();
    assert.strictEqual(prevCtx.disposed, true, 'control: view context disposed');
    assert.strictEqual(btn.isConnected, true, 'control: button still connected when testing disposal guard');
    d.resolve();
    await settled();
    assert.strictEqual(btn.innerHTML, before, 'disposed view does not mutate button on resolve');

    assert.strictEqual(unhandled.length, 0, 'no unhandled rejections from copy failures');
  } finally {
    process.off('unhandledRejection', onUnhandled);
    win.convey = prevConvey;
    win.appEvents = prevAppEvents;
    if (prevNavigator === undefined) delete win.navigator;
    else win.navigator = prevNavigator;
    if (prevLogError === undefined) delete win.logError;
    else win.logError = prevLogError;
    rootEl._listeners = {};
  }
}

async function showAllAndAccountFocus() {
  const settle = async () => { for (let i = 0; i < 8; i += 1) await new Promise(resolve => setImmediate(resolve)); };
  const prevAppEvents = win.appEvents;
  const prevHeight = win.innerHeight;
  const prevComputed = win.getComputedStyle;
  const prevDocEl = doc.documentElement;
  const listeners = new Map();
  win.appEvents = {
    linkLost: () => false,
    onLink: () => () => {},
    onConnectionState(cb) { cb({ connected: true, state: 'connected' }); return () => {}; },
    listen(tract, cb) { listeners.set(tract, cb); return () => listeners.delete(tract); },
  };
  const makeActs = (n, prefix = 'a') => Array.from({ length: n }, (_, i) => ({
    id: `${prefix}${i}`, facet: 'work', description: `act ${prefix}${i}`, title: `act ${prefix}${i}`,
  }));
  const basePulse = (extra = {}) => ({
    home_state: 'content',
    health_glance: { verdict: 'ok', severity: 'green', headline: 'ready' },
    needs_you_items: [],
    today: '20261017',
    now: '2026-10-17T14:00:00Z',
    segment_count: 2,
    narrative_source: 'pulse',
    narrative_window: { segments: 2, activities: 8, input_segments: 2, input_activities: 8, day_activities: 8 },
    narrative_content: 'morning story.',
    activities: makeActs(8, 't'),
    briefing_analysis_day: '20261016',
    briefing_exists: true,
    briefing_phase: 'active',
    briefing_sections: { yesterday: '- yesterday summary.' },
    briefing_experiences: [{ title: 'Morning walk', primary_facet: 'work', href: '/app/experiences/20261016#walk' }],
    ...extra,
  });
  let pulsePayload = basePulse();
  let yView = { items: makeActs(8, 'y') };
  let briefingPayload = {
    exists: true, phase: 'active', analysis_day: '20261016', meta: null,
    sections: { yesterday: '- yesterday summary.' },
    experiences: [{ title: 'Morning walk', primary_facet: 'work', href: '/app/experiences/20261016#walk' }],
  };
  apiResolver = (url) => {
    if (url === '/app/home/api/pulse') return Promise.resolve(structuredClone(pulsePayload));
    if (url === '/app/home/api/briefing') return Promise.resolve(structuredClone(briefingPayload));
    if (url.includes('/app/activities/api/day/20261016/view')) return Promise.resolve(structuredClone(yView));
    return new Promise(() => {});
  };
  const mountFresh = async (pulseOverride) => {
    pulsePayload = basePulse(pulseOverride);
    rootEl._listeners = {};
    surface.innerHTML = '';
    await win.SolViews.mount('home', { reportReady() {} });
    await settle();
  };
  const side = () => surface.querySelectorAll('[data-account-tab]').find(t => t.getAttribute('aria-selected') === 'true').getAttribute('data-account-tab');
  const sendKey = (el, key) => el.dispatchEvent({ type: 'keydown', key, preventDefault() {}, stopPropagation() {} });
  const assertSafeFallback = (el, label) => {
    assert(el, `${label}: focus target exists`);
    assert.strictEqual(el.lastFocusOptions?.preventScroll, true, `${label}: preventScroll`);
    assert.strictEqual(el.getAttribute('tabindex'), '-1', `${label}: tabindex=-1`);
    assert.strictEqual(el.hidden, false, `${label}: visible`);
    assert.strictEqual(el.querySelector('button'), null, `${label}: does not wrap a button`);
  };

  try {
    // Today Show all: keyboard moves focus to first activity link; ArrowDown/Right stay on Today.
    await mountFresh();
    let showAll = surface.querySelector('[data-activities-show-all]');
    assert(showAll, 'Today Show all present');
    showAll.focus();
    // Same-day refresh keeps focus on Show all button (with preventScroll) and narrative summary.
    pulsePayload = basePulse({ activities: makeActs(9, 't') });
    listeners.get('cortex')({ event: 'finish', name: 'pulse' });
    await settle();
    assert(doc.activeElement?.hasAttribute?.('data-activities-show-all'), 'refresh preserves focus on Today Show all');
    assert.strictEqual(doc.activeElement.lastFocusOptions?.preventScroll, true);

    const summary = surface.querySelector('.pulse-narrative-meta')?.querySelector('summary');
    assert(summary, 'narrative coverage summary present');
    summary.focus();
    pulsePayload = basePulse({ narrative_content: 'updated morning story.', activities: makeActs(9, 't') });
    listeners.get('cortex')({ event: 'finish', name: 'pulse' });
    await settle();
    assert.strictEqual(doc.activeElement?.tagName, 'SUMMARY', 'refresh preserves focus on narrative summary');
    assert.strictEqual(doc.activeElement.lastFocusOptions?.preventScroll, true);

    // Activate Today Show all via keyboard.
    showAll = surface.querySelector('[data-activities-show-all]');
    showAll.focus();
    showAll.dispatchEvent({ type: 'click', detail: 0, preventDefault() {}, stopPropagation() {} });
    const todayLinks = surface.querySelector('[data-account-part="activities"]').querySelectorAll('.pulse-activity');
    assert.strictEqual(todayLinks.length, 9, 'all Today activities rendered');
    assert.strictEqual(doc.activeElement, todayLinks[0], 'Today Show all focuses first activity link');
    assert.strictEqual(doc.activeElement.lastFocusOptions?.preventScroll, true);
    sendKey(doc.activeElement, 'ArrowDown');
    sendKey(doc.activeElement, 'ArrowRight');
    assert.strictEqual(side(), 'today', 'ArrowDown/ArrowRight after Today Show all stay on Today');

    // Scroll nudge on Show all: pointer never scrolls; keyboard scrolls center/nearest only when clipped.
    win.innerHeight = 600;
    doc.documentElement = {};
    win.getComputedStyle = () => ({ scrollPaddingTop: '10px', scrollPaddingBottom: '72px' });
    for (const tc of [
      { name: 'pointer', detail: 1, rect: { top: 550, bottom: 590, height: 40 }, expected: [] },
      { name: 'kb-visible', detail: 0, rect: { top: 100, bottom: 140, height: 40 }, expected: [] },
      { name: 'kb-top-clipped', detail: 0, rect: { top: 12, bottom: 52, height: 40 }, expected: ['center'] },
      { name: 'kb-bottom-clipped', detail: 0, rect: { top: 490, bottom: 526, height: 36 }, expected: ['nearest'] },
    ]) {
      await mountFresh();
      const origFocus = DOMElement.prototype.focus;
      const calls = [];
      const btn = surface.querySelector('[data-activities-show-all]');
      DOMElement.prototype.focus = function (opts) {
        origFocus.call(this, opts);
        this.getBoundingClientRect = () => tc.rect;
        this.scrollIntoView = (arg) => calls.push(arg.block);
      };
      try {
        btn.dispatchEvent({ type: 'click', detail: tc.detail, preventDefault() {}, stopPropagation() {} });
      } finally {
        DOMElement.prototype.focus = origFocus;
      }
      assert.deepStrictEqual(calls, tc.expected, `scroll behavior for ${tc.name}`);
    }

    // Disappeared focused Today activity while >6 remain -> .pulse-activities-heading (not wrapping Show all).
    await mountFresh();
    const secondToday = surface.querySelector('[data-account-part="activities"]').querySelectorAll('.pulse-activity')[1];
    secondToday.focus();
    pulsePayload = basePulse({ activities: makeActs(8, 'u') });
    listeners.get('cortex')({ event: 'finish', name: 'pulse' });
    await settle();
    assert(doc.activeElement.classList.contains('pulse-activities-heading'), 'Today missing link falls back to non-wrapping heading');
    assertSafeFallback(doc.activeElement, 'Today heading fallback');

    // Disappeared all Today activities (count -> 0) -> #pulse-account-panel-today.
    const firstU = surface.querySelector('[data-account-part="activities"]').querySelector('.pulse-activity');
    firstU.focus();
    pulsePayload = basePulse({ activities: [] });
    listeners.get('cortex')({ event: 'finish', name: 'pulse' });
    await settle();
    assert.strictEqual(doc.activeElement.id, 'pulse-account-panel-today', 'empty Today activities fall back to active tabpanel');
    assertSafeFallback(doc.activeElement, 'Today panel fallback');

    // Yesterday: preserve Show all & activity link across renderBriefing HTML change, and disambiguate subhead vs Experiences.
    await mountFresh();
    surface.querySelector('#pulse-account-tab-yesterday').click();
    await settle();
    const yShowAll = surface.querySelector('[data-yesterday-activities-show-all]');
    assert(yShowAll, 'Yesterday Show all present');
    yShowAll.focus();
    briefingPayload = { ...briefingPayload, sections: { yesterday: '- revised yesterday summary.' } };
    listeners.get('cortex')({ event: 'finish', name: 'morning_briefing' });
    await settle();
    assert(doc.activeElement?.hasAttribute?.('data-yesterday-activities-show-all'), 'renderBriefing preserves focus on Yesterday Show all');
    assert.strictEqual(doc.activeElement.lastFocusOptions?.preventScroll, true);

    const ySecond = surface.querySelector('[data-yesterday-activities-host]').querySelectorAll('.pulse-activity')[1];
    ySecond.focus();
    const ySecondHref = ySecond.getAttribute('href');
    briefingPayload = { ...briefingPayload, sections: { yesterday: '- revised again.' } };
    listeners.get('cortex')({ event: 'finish', name: 'morning_briefing' });
    await settle();
    assert.strictEqual(doc.activeElement?.getAttribute?.('href'), ySecondHref, 'renderBriefing preserves focus on Yesterday activity link');
    assert.strictEqual(doc.activeElement.lastFocusOptions?.preventScroll, true);

    // Yesterday focused activity disappears while Experiences are rendered -> Activities subhead (not Experiences subhead).
    yView = { items: makeActs(4, 'z') };
    listeners.get('change')({ event: 'changed', kind: 'day', key: '20261016' });
    await settle();
    const activitiesSubhead = surface.querySelector('[data-yesterday-activities-host]').querySelector('.pulse-yesterday-subhead');
    assert.strictEqual(doc.activeElement, activitiesSubhead, 'missing Yesterday link falls back to Activities subhead, not Experiences');
    assertSafeFallback(doc.activeElement, 'Yesterday subhead fallback');

    // Yesterday all activities hidden -> host hidden, focus lands on #pulse-account-panel-yesterday.
    surface.querySelector('[data-yesterday-activities-host]').querySelector('.pulse-activity').focus();
    yView = { items: [] };
    listeners.get('change')({ event: 'changed', kind: 'day', key: '20261016' });
    await settle();
    assert.strictEqual(surface.querySelector('[data-yesterday-activities-host]').hidden, true, 'empty Yesterday host is hidden');
    assert.strictEqual(doc.activeElement.id, 'pulse-account-panel-yesterday', 'hidden Yesterday host falls back to active tabpanel');
    assertSafeFallback(doc.activeElement, 'Yesterday panel fallback');

    // Inactive-panel guard: refreshing hidden Yesterday panel does not steal focus from Today.
    yView = { items: makeActs(8, 'y') };
    await mountFresh();
    const todayLink = surface.querySelector('[data-account-part="activities"]').querySelector('.pulse-activity');
    todayLink.focus();
    briefingPayload = { ...briefingPayload, sections: { yesterday: '- updated while on today.' } };
    listeners.get('cortex')({ event: 'finish', name: 'morning_briefing' });
    await settle();
    assert.strictEqual(doc.activeElement, todayLink, 'inactive Yesterday refresh leaves Today focus untouched');
  } finally {
    win.appEvents = prevAppEvents;
    if (prevHeight === undefined) delete win.innerHeight; else win.innerHeight = prevHeight;
    if (prevComputed === undefined) delete win.getComputedStyle; else win.getComputedStyle = prevComputed;
    if (prevDocEl === undefined) delete doc.documentElement; else doc.documentElement = prevDocEl;
    rootEl._listeners = {};
  }
}

async function yesterdayActivitiesRefreshLifecycle() {
  const settle = async () => { for (let i = 0; i < 10; i += 1) await new Promise(resolve => setImmediate(resolve)); };
  const prevAppEvents = win.appEvents;
  const prevContinuity = win.solContinuity;
  const prevLogError = win.logError;
  const prevRouter = win.solRouter;
  const prevHistory = win.history;
  const listeners = new Map();
  const logged = [];
  let notifyConn = null;
  let onReturnFn = null;
  let onRestFn = null;
  let isResting = false;
  win.logError = (error, meta) => { logged.push({ error, meta }); };
  win.solContinuity = {
    resting: () => isResting,
    onReturn(fn, opts) { onReturnFn = fn; onRestFn = opts?.onRest || null; return () => { onReturnFn = null; onRestFn = null; }; },
  };
  win.appEvents = {
    linkLost: () => false,
    onLink: () => () => {},
    onConnectionState(cb) { notifyConn = cb; cb({ connected: true, state: 'connected' }); return () => { notifyConn = null; }; },
    listen(tract, cb) { listeners.set(tract, cb); return () => listeners.delete(tract); },
  };
  const makeItems = (names) => ({ items: names.map((title, i) => ({ id: 'id-' + i, facet: 'work', title })) });
  const dayPulse = (today, yDay, extra = {}) => ({
    home_state: 'content',
    health_glance: { verdict: 'ok', severity: 'green', headline: 'ready' },
    needs_you_items: [],
    today,
    now: `${today.slice(0, 4)}-${today.slice(4, 6)}-${today.slice(6, 8)}T14:00:00Z`,
    segment_count: 0,
    activities: [],
    narrative_content: null,
    briefing_analysis_day: yDay,
    briefing_exists: true,
    briefing_phase: 'active',
    briefing_sections: { yesterday: '- account.' },
    ...extra,
  });
  let pulseData = dayPulse('20261017', '20261016');
  let briefingData = { exists: true, phase: 'active', analysis_day: '20261016', meta: null, sections: { yesterday: '- account.' } };
  let dayHandler = null;
  const dayReads = () => apiRequests.filter(r => r.url.includes('/app/activities/api/day/')).length;
  const labels = () => surface.querySelector('#pulse-account-panel-yesterday').querySelectorAll('.pulse-activity-text').map(e => e.innerHTML);
  const deferred = () => {
    let resolve;
    let reject;
    const promise = new Promise((res, rej) => { resolve = res; reject = rej; });
    return { promise, resolve, reject };
  };
  apiResolver = (url) => {
    if (url === '/app/home/api/pulse') return Promise.resolve(structuredClone(pulseData));
    if (url === '/app/home/api/briefing') return Promise.resolve(structuredClone(briefingData));
    if (url === '/api/system/status') return Promise.resolve({ security: { state: 'ok', flags: [] } });
    if (url === '/api/notifications?limit=1') return Promise.resolve({ unread_total: 0 });
    if (url === '/app/home/api/first-minutes') return Promise.resolve({ window_open: false });
    if (url.includes('/app/activities/api/day/')) return dayHandler(url);
    return Promise.resolve({});
  };
  const mount = async ({ connected = true, resting = false, arrival = null, step = 's1' } = {}) => {
    isResting = resting;
    win.solRouter = { arrival: () => arrival };
    win.history = { state: { solRoute: { id: step } } };
    win.appEvents.onConnectionState = (cb) => {
      notifyConn = cb;
      cb({ connected, state: connected ? 'connected' : 'connecting' });
      return () => { notifyConn = null; };
    };
    apiRequests.length = 0;
    logged.length = 0;
    rootEl._listeners = {};
    surface.innerHTML = '';
    await win.SolViews.mount('home', { reportReady() {} });
    await settle();
  };

  try {
    // 1. Matching day change updates edited/hidden list in place & keeps expanded; unrelated events do not refetch.
    let currentItems = makeItems(['a1', 'a2', 'a3', 'a4', 'a5', 'a6', 'a7', 'a8']);
    dayHandler = () => Promise.resolve(structuredClone(currentItems));
    await mount();
    assert.strictEqual(dayReads(), 1, 'initial Yesterday load reads once');
    surface.querySelector('[data-yesterday-activities-show-all]').click();
    assert.strictEqual(labels().length, 8, 'expanded to 8');

    // Non-matching day changes and ordinary pulse/vitals/cortex-pulse refreshes do not refetch Yesterday.
    listeners.get('change')({ event: 'changed', kind: 'day', key: '20261017' });
    listeners.get('change')({ event: 'changed', kind: 'day', key: '20261015' });
    listeners.get('cortex')({ event: 'finish', name: 'pulse' });
    await settle();
    assert.strictEqual(dayReads(), 1, 'unrelated day change and pulse refresh do not refetch Yesterday');

    // Matching day change reflects second-window edit + hide and keeps list expanded.
    currentItems = { items: [
      { id: 'id-0', facet: 'work', title: 'a1 edited' },
      { id: 'id-1', facet: 'work', title: 'a2 hidden', hidden: true },
      ...['a3', 'a4', 'a5', 'a6', 'a7', 'a8'].map((title, i) => ({ id: 'id-' + (i + 2), facet: 'work', title })),
    ] };
    listeners.get('change')({ event: 'changed', kind: 'day', key: '20261016' });
    await settle();
    assert.strictEqual(dayReads(), 2, 'matching day change refetches Yesterday');
    assert.strictEqual(labels().length, 7, 'expanded list stays open with hidden item removed');
    assert.strictEqual(labels()[0], 'a1 edited', 'edited title updated in place');

    // 2. Return while away, reconnect, and bfcache pageshow on Today vs Yesterday (plus pageshow negative twins).
    surface.querySelector('#pulse-account-tab-today').click();
    currentItems = makeItems(['b1', 'b2', 'b3', 'b4', 'b5', 'b6', 'b7', 'b8']);
    onRestFn?.();
    onReturnFn();
    await settle();
    assert.strictEqual(dayReads(), 2, 'onReturn while Today is active marks stale without immediate fetch');
    surface.querySelector('#pulse-account-tab-yesterday').click();
    await settle();
    assert.strictEqual(dayReads(), 3, 'switching to Yesterday fetches fresh after stale mark');
    assert.strictEqual(labels().length, 8, 'yesterdayActivitiesExpanded preserved across return and tab switch');
    assert.strictEqual(labels()[0], 'b1');

    // pageshow negative twins (persisted: false, and persisted: true while resting) issue zero reads; persisted: true refreshes.
    doc.dispatchEvent({ type: 'pageshow', persisted: false });
    await settle();
    assert.strictEqual(dayReads(), 3, 'pageshow persisted:false does not refetch');
    onRestFn?.();
    doc.dispatchEvent({ type: 'pageshow', persisted: true });
    await settle();
    assert.strictEqual(dayReads(), 3, 'pageshow while resting does not refetch');
    currentItems = makeItems(['c1', 'c2', 'c3', 'c4', 'c5', 'c6', 'c7', 'c8']);
    onReturnFn();
    await settle();
    assert.strictEqual(dayReads(), 4, 'onReturn while Yesterday is open refreshes immediately');
    assert.strictEqual(labels()[0], 'c1');
    currentItems = makeItems(['d1', 'd2', 'd3', 'd4', 'd5', 'd6', 'd7', 'd8']);
    doc.dispatchEvent({ type: 'pageshow', persisted: true });
    await settle();
    assert.strictEqual(dayReads(), 5, 'pageshow persisted:true refreshes Yesterday');
    assert.strictEqual(labels()[0], 'd1');

    // 3. Reconnect & change during in-flight read through real SolStore bypasses dedup; late stale resolve/reject cannot overwrite.
    const pending = [];
    dayHandler = () => { const d = deferred(); pending.push(d); return d.promise; };
    listeners.get('change')({ event: 'changed', kind: 'day', key: '20261016' });
    assert.strictEqual(pending.length, 1, 'first refresh in flight');
    notifyConn({ connected: false, state: 'disconnected' });
    notifyConn({ connected: true, state: 'connected' });
    assert.strictEqual(pending.length, 2, 'reconnect bypasses SolStore dedup and issues second read');
    pending[0].resolve(makeItems(['stale-before']));
    await settle();
    assert.strictEqual(labels()[0], 'd1', 'stale reply resolving first is ignored');
    pending[1].resolve(makeItems(['fresh-1', 'fresh-2', 'fresh-3', 'fresh-4', 'fresh-5', 'fresh-6', 'fresh-7']));
    await settle();
    assert.strictEqual(labels().length, 7, 'newer reply paints and keeps expanded');
    assert.strictEqual(labels()[0], 'fresh-1');

    // Late stale reply arriving AFTER newer reply, and late stale rejection, do not overwrite or log false error.
    pending.length = 0;
    logged.length = 0;
    listeners.get('change')({ event: 'changed', kind: 'day', key: '20261016' });
    listeners.get('change')({ event: 'changed', kind: 'day', key: '20261016' });
    listeners.get('change')({ event: 'changed', kind: 'day', key: '20261016' });
    assert.strictEqual(pending.length, 3, 'three overlapping fresh reads issued');
    pending[2].resolve(makeItems(['newest']));
    await settle();
    pending[0].resolve(makeItems(['stale-after']));
    pending[1].reject(new Error('late stale fail'));
    await settle();
    assert.deepStrictEqual([...labels()], ['newest'], 'late stale reply/reject cannot overwrite newer list');
    assert.strictEqual(logged.length, 0, 'superseded stale rejection does not log error');

    // 4. Failures & malformed replies (error, null, {}, { items: null }) keep confirmed list, log error, and never wedge.
    for (const bad of [
      () => Promise.reject(new Error('offline')),
      () => Promise.resolve(null),
      () => Promise.resolve({}),
      () => Promise.resolve({ items: null }),
    ]) {
      logged.length = 0;
      dayHandler = bad;
      listeners.get('change')({ event: 'changed', kind: 'day', key: '20261016' });
      await settle();
      assert.strictEqual(logged.length, 1, 'failure/malformed payload logs error');
      assert.deepStrictEqual([...labels()], ['newest'], 'confirmed Yesterday list retained on bad reply');
    }
    dayHandler = () => Promise.resolve(makeItems(['recovered']));
    surface.querySelector('#pulse-account-tab-today').click();
    surface.querySelector('#pulse-account-tab-yesterday').click();
    await settle();
    assert.deepStrictEqual([...labels()], ['recovered'], 'subsequent tab switch recovers after bad reply');

    // 5. First-connect recovery: resting suppresses reads; non-resting recovers once without re-reading pulse/briefing/security/notices.
    dayHandler = () => Promise.reject(new Error('startup outage'));
    await mount({ connected: false, resting: true });
    assert.strictEqual(dayReads(), 1, 'startup attempt failed');
    dayHandler = () => Promise.resolve(makeItems(['after-return']));
    notifyConn({ connected: true, state: 'connected' });
    await settle();
    assert.strictEqual(dayReads(), 1, 'resting first-connect issues zero yesterday-activities reads');
    onReturnFn();
    await settle();
    assert.strictEqual(dayReads(), 2, 'onReturn after resting recovers yesterday activities');
    assert.deepStrictEqual([...labels()], ['after-return']);

    dayHandler = () => Promise.reject(new Error('isolated startup fail'));
    await mount({ connected: false, resting: false });
    apiRequests.length = 0;
    dayHandler = () => Promise.resolve(makeItems(['first-connect-ok']));
    notifyConn({ connected: true, state: 'connected' });
    await settle();
    assert.deepStrictEqual(
      apiRequests.map(r => r.url),
      ['/app/activities/api/day/20261016/view'],
      'isolated first-connect recovers only yesterday activities',
    );
    assert.deepStrictEqual([...labels()], ['first-connect-ok']);
    notifyConn({ connected: true, state: 'connected' });
    await settle();
    assert.strictEqual(apiRequests.length, 1, 'duplicate connected state does not refetch');
    notifyConn({ connected: false, state: 'disconnected' });
    apiRequests.length = 0;
    notifyConn({ connected: true, state: 'connected' });
    await settle();
    assert.strictEqual(dayReads(), 1, 'disconnect->reconnect issues exactly one fresh read (no double-fetch)');

    // 6. Rollover while Today is active (renderBriefing analysis_day change) resets expanded & drops stale resolve/reject.
    dayHandler = () => Promise.resolve(makeItems(['r1', 'r2', 'r3', 'r4', 'r5', 'r6', 'r7', 'r8']));
    await mount({ connected: true, resting: false, step: 'roll' });
    surface.querySelector('[data-yesterday-activities-show-all]').click();
    assert.strictEqual(labels().length, 8, 'expanded before rollover');
    // Save Back state while expanded for the Back-restore check right after.
    const savedBack = JSON.parse(JSON.stringify(win.SolViews.current().ctx.kept.save().state));
    // Rollover while Today is active: late previous-day rejection logs no false error and resets expanded.
    const oldReject = deferred();
    dayHandler = () => oldReject.promise;
    listeners.get('change')({ event: 'changed', kind: 'day', key: '20261016' });
    surface.querySelector('#pulse-account-tab-today').click();
    logged.length = 0;
    briefingData = { exists: true, phase: 'active', analysis_day: '20261017', meta: null, sections: { yesterday: '- new day.' } };
    listeners.get('cortex')({ event: 'finish', name: 'morning_briefing' });
    await settle();
    oldReject.reject(new Error('old day failed late'));
    await settle();
    assert.strictEqual(logged.length, 0, 'late previous-day rejection after Today rollover logs no false error');
    dayHandler = () => Promise.resolve(makeItems(['n1', 'n2', 'n3', 'n4', 'n5', 'n6', 'n7', 'n8']));
    surface.querySelector('#pulse-account-tab-yesterday').click();
    await settle();
    assert.strictEqual(labels().length, 6, 'analysis_day change while on Today reset yesterdayActivitiesExpanded to short list');

    // Rollover while Today is active: late previous-day resolution cannot overwrite the new day.
    const oldResolve = deferred();
    dayHandler = () => oldResolve.promise;
    listeners.get('change')({ event: 'changed', kind: 'day', key: '20261017' });
    surface.querySelector('#pulse-account-tab-today').click();
    briefingData = { exists: true, phase: 'active', analysis_day: '20261018', meta: null, sections: { yesterday: '- next day.' } };
    listeners.get('cortex')({ event: 'finish', name: 'morning_briefing' });
    await settle();
    oldResolve.resolve(makeItems(['stale-old-day']));
    await settle();
    dayHandler = () => Promise.resolve(makeItems(['fresh-new-day']));
    surface.querySelector('#pulse-account-tab-yesterday').click();
    await settle();
    assert.deepStrictEqual([...labels()], ['fresh-new-day'], 'late previous-day resolution after Today rollover is ignored');

    // Back restore (leftWith.yesterday === true, previous day null) keeps yesterdayActivitiesExpanded === true.
    briefingData = { exists: true, phase: 'active', analysis_day: '20261016', meta: null, sections: { yesterday: '- account.' } };
    pulseData = dayPulse('20261017', '20261016');
    win.solPlaces = { arriving: () => structuredClone(savedBack), drew() {} };
    dayHandler = () => Promise.resolve(makeItems(['p1', 'p2', 'p3', 'p4', 'p5', 'p6', 'p7', 'p8']));
    await mount({ connected: true, resting: false, step: 'back-restore' });
    assert.strictEqual(labels().length, 8, 'Back restore preserves yesterdayActivitiesExpanded on first sync');
    delete win.solPlaces;
  } finally {
    delete win.solPlaces;
    win.appEvents = prevAppEvents;
    win.solContinuity = prevContinuity;
    if (prevLogError === undefined) delete win.logError; else win.logError = prevLogError;
    if (prevRouter === undefined) delete win.solRouter; else win.solRouter = prevRouter;
    if (prevHistory === undefined) delete win.history; else win.history = prevHistory;
    rootEl._listeners = {};
  }
}

// The day card while the page stays open, through a new day, and on the way back.
async function dayCardOverTime() {
  const settle = async () => { for (let i = 0; i < 12; i += 1) await new Promise(resolve => setImmediate(resolve)); };
  const listeners = new Map();
  const kept = win.appEvents;
  win.appEvents = { linkLost: () => false, onLink: () => () => {},
    onConnectionState(callback) { callback({ connected: true, state: 'connected' }); return () => {}; },
    listen(tract, callback) { listeners.set(tract, callback); return () => listeners.delete(tract); } };
  const list = count => Array.from({ length: count }, (_, index) => ({ id: 'a' + index, facet: 'work', description: 'activity ' + index }));
  const day = extra => ({ home_state: 'content', health_glance: { verdict: 'ok', severity: 'green', headline: 'ready' }, needs_you_items: [],
    today: '20261017', now: '2026-10-17T14:00:00Z', segment_count: 0, activities: [], narrative_content: null, briefing_analysis_day: '20261016', ...extra });
  let pulse;
  apiResolver = url => url === '/app/home/api/pulse' ? Promise.resolve(structuredClone(pulse))
    : url.includes('/day/20261016/') ? Promise.resolve({ items: list(8) })
      : new Promise(() => {});
  let arrival = null;
  win.solRouter = { arrival: () => arrival };
  const open = async (id, how, data) => {
    pulse = data;
    arrival = how;
    win.history = { state: { solRoute: { id } } };
    rootEl._listeners = {};
    surface.innerHTML = '';
    await win.SolViews.mount('home', { reportReady() {} });
    await settle();
  };
  const refresh = async data => { pulse = data; listeners.get('cortex')({ event: 'finish', name: 'pulse' }); await settle(); };
  const one = selector => surface.querySelector(selector);
  const press = async el => { el.dispatchEvent({ type: 'click', preventDefault() {}, stopPropagation() {} }); await settle(); };
  const part = name => one('[data-account-part="' + name + '"]');
  const rows = el => el.querySelectorAll('.pulse-activity').length;
  const side = () => surface.querySelectorAll('[data-account-tab]').find(tab => tab.getAttribute('aria-selected') === 'true').getAttribute('data-account-tab');
  const dayShown = () => one('[data-account-day-text]').textContent ?? one('[data-account-day-text]').innerHTML;

  // The list, its count and the times under it come with the story.
  const morning = day({ narrative_content: 'the morning.', activities: list(2), facet_data: { work: { minutes: 20 } } });
  await open('first', null, morning);
  assert.strictEqual(side(), 'today');
  assert.strictEqual(rows(part('activities')), 2);
  const row = part('activities').querySelector('.pulse-activity');
  await refresh(morning);
  assert.strictEqual(part('activities').contains(row), true, 'the same list is not drawn again');
  await refresh(day({ narrative_content: 'the afternoon.', activities: list(8), facet_data: { work: { minutes: 200 } } }));
  assert(part('narrative').innerHTML.includes('the afternoon.'));
  assert.strictEqual(rows(part('activities')), 6, 'the list moved with the story');
  assert(part('activities').innerHTML.includes('6 of 8'), 'so did its count');
  assert(part('activities').innerHTML.includes('3h 20m'), 'and the time in each facet');
  await press(one('[data-activities-show-all]'));
  assert.strictEqual(rows(part('activities')), 8);
  await refresh(day({ narrative_content: 'the evening.', activities: list(9) }));
  assert.strictEqual(rows(part('activities')), 9, 'an opened list stays open');

  // Going back shows the card as it was left; any other visit opens it afresh.
  const evening = day({ narrative_content: 'the evening.', activities: list(9) });
  await open('first', 'pop', evening);
  assert.strictEqual(rows(part('activities')), 9, 'back: the opened list');
  await press(one('#pulse-account-tab-yesterday'));
  await press(one('[data-yesterday-activities-show-all]'));
  await open('first', 'pop', evening);
  assert.strictEqual(side(), 'yesterday', 'back: the chosen side');
  assert.strictEqual(rows(one('#pulse-account-panel-yesterday')), 8, 'back: its opened list');
  await open('second', null, evening);
  assert.deepStrictEqual([side(), rows(part('activities'))], ['today', 6], 'a new visit opens the usual way');
  await open('first', null, evening);
  assert.strictEqual(side(), 'today', 'so does the same step reached without going back');
  await open('first', 'pop', evening);
  assert.deepStrictEqual([side(), rows(part('activities'))], ['today', 6], 'and what was chosen before that visit is over');
  await press(one('#pulse-account-tab-yesterday'));
  await open('first', 'pop', { ...evening, today: '20261018', briefing_analysis_day: '20261017' });
  assert.deepStrictEqual([side(), rows(part('activities'))], ['today', 6], 'what was chosen on another day is over');

  // The way back from a link finds it as it was left too, and the shell can find
  // each card and link again by name.
  await open('third', null, evening);
  await press(one('#pulse-account-tab-yesterday'));
  await press(one('[data-yesterday-activities-show-all]'));
  const left = JSON.parse(JSON.stringify(win.SolViews.current().ctx.kept.save().state));
  assert(!JSON.stringify(left).includes('activity '), 'nothing the day says is kept');
  win.solPlaces = { arriving: () => structuredClone(left), drew() {} };
  await open('fourth', null, evening);
  assert.deepStrictEqual([side(), rows(one('#pulse-account-panel-yesterday'))], ['yesterday', 8]);
  const card = one('[data-home-surface]');
  assert.strictEqual(card.getAttribute('data-place'), card.getAttribute('data-home-surface'));
  await open('fifth', null, { ...evening, today: '20261018', briefing_analysis_day: '20261017' });
  assert.strictEqual(side(), 'today', 'on another day it opens the usual way');
  delete win.solPlaces;

  // The names shelf stays open too, and an unchanged card is left alone.
  const named = name => ({ ...evening, connections: { state: 'ok', neighbors: [{ name, entity_id: 'someone', count: 3, evidence_class: 'mention',
    kinds: [{ kind: 'mentioned', count: 3 }], latest_kind: 'mentioned', latest_day: '20261016', latest_label: '' }] } });
  const shelf = () => one('[data-mentions-shelf]');
  await open('names', null, named('Someone'));
  await refresh(named('Someone')); // the first read after a paint draws each card once more
  const drawn = shelf();
  assert(drawn && !drawn.open, 'it starts closed');
  drawn.open = true;
  [].concat(rootEl._listeners.toggle).forEach(fn => fn({ type: 'toggle', target: { matches: selector => selector === '[data-mentions-shelf]', open: true } }));
  await refresh(named('Someone'));
  assert.strictEqual(shelf(), drawn, 'the same names are not drawn again');
  await refresh(named('Someone Else'));
  assert.deepStrictEqual([shelf() === drawn, shelf().open], [false, true], 'new names are, and it stays open');
  await open('names', 'pop', named('Someone Else'));
  assert.strictEqual(shelf().open, true, 'back: the opened shelf');

  // Connections say their counts at once. The day each was last mentioned is
  // read apart from pulse, and the newest come first once the days are known.
  const DAYS_URL = '/app/entities/api/journal/last-mentioned?';
  const everythingElse = apiResolver;
  const asks = [];
  apiResolver = url => url.startsWith(DAYS_URL)
    ? new Promise((resolve, reject) => { asks.push({ of: url.slice(DAYS_URL.length).split('&').sort(), resolve, reject }); })
    : everythingElse(url);
  const people = (ids, count, extra) => ({ ...evening, ...extra, connections: { state: 'ok', neighbors: ids.map(id => ({ name: id, entity_id: id,
    count, last_seen: '20261015', evidence_class: 'semantic', kinds: [{ kind: 'works-with', count }] })) } });
  const said = () => surface.querySelectorAll('.pulse-connections-row').map(entry => [
    entry.querySelector('a').getAttribute('href').split('#')[1], entry.querySelector('.pulse-connections-meta').innerHTML]);
  const saying = (count, on) => win.JournalI18n.render('journal.window.home.connections.moments.count', [['quantity', win.JournalI18n.cardinalQuantity(count)], ['count', String(count)]])
    + (on ? ' · ' + win.JournalI18n.render('journal.window.entities.list.last.mentioned.short.day', [['day', on]]) : '');
  await open('people', null, people(['ada', 'ben', 'cy', 'dee'], 3));
  assert.deepStrictEqual(said(), [['ada', saying(3)], ['ben', saying(3)], ['cy', saying(3)], ['dee', saying(3)]], 'the counts, before any day');
  assert.deepStrictEqual(asks.map(ask => ask.of), [['entity=ada', 'entity=ben', 'entity=cy', 'entity=dee']], 'one read for all of them');
  const cy = one('[href="/app/entities#cy"]');
  cy.focus();
  asks[0].resolve({ days: { ada: '20261001', ben: null, cy: '20261016', dee: '20261016' } });
  await settle();
  const known = count => [['cy', saying(count, '20261016')], ['dee', saying(count, '20261016')], ['ada', saying(count, '20261001')], ['ben', saying(count)]];
  assert.deepStrictEqual(said(), known(3), 'newest first, then the one with no day');
  assert.notStrictEqual(doc.activeElement, cy, 'the card was drawn again');
  assert.strictEqual(doc.activeElement, one('[href="/app/entities#cy"]'), 'and focus is on the same link');
  assert.strictEqual(doc.activeElement.lastFocusOptions.preventScroll, true);
  // The page's own refreshes use the days it has.
  await refresh(people(['dee', 'cy', 'ben', 'ada'], 4));
  assert.deepStrictEqual(said().map(([id]) => id), ['dee', 'cy', 'ada', 'ben'], 'the same ones in another order');
  await refresh(people(['ada', 'ben', 'cy', 'dee'], 5));
  assert.deepStrictEqual(said(), known(5));
  assert.strictEqual(asks.length, 1, 'nothing is asked again for them');
  // Other connections are asked for, and what is known stands meanwhile.
  await refresh(people(['ada', 'ben', 'cy', 'eve'], 5));
  assert.strictEqual(asks.length, 2);
  const partly = [['cy', saying(5, '20261016')], ['ada', saying(5, '20261001')], ['ben', saying(5)], ['eve', saying(5)]];
  assert.deepStrictEqual(said(), partly);
  // A read that brings nothing changes nothing, and isn't repeated.
  asks[1].reject(new Error('no answer'));
  await settle();
  assert.deepStrictEqual(said(), partly);
  await refresh(people(['ada', 'ben', 'cy', 'eve'], 5));
  assert.deepStrictEqual([said(), asks.length], [partly, 2]);
  // On a new day the days are asked for again, and none is later than it.
  await refresh(people(['ada', 'ben'], 6, { today: '20261018', briefing_analysis_day: '20261017' }));
  assert.deepStrictEqual([said(), asks.length], [[['ada', saying(6)], ['ben', saying(6)]], 3]);
  asks[2].resolve({ days: { ada: '20261019', ben: '20261018' } });
  await settle();
  assert.deepStrictEqual(said(), [['ben', saying(6, '20261018')], ['ada', saying(6)]]);
  // A first read that fails leaves the counts as they were.
  await open('people again', null, people(['ada', 'ben'], 7));
  assert.strictEqual(asks.length, 4, 'a page opened anew asks anew');
  asks[3].reject(new Error('no answer'));
  await settle();
  assert.deepStrictEqual(said(), [['ada', saying(7)], ['ben', saying(7)]]);
  // An answer to a page that was left draws nothing on the next one.
  await open('people left', null, people(['ada', 'ben'], 8));
  await open('people next', null, people(['ada', 'ben'], 8));
  assert.strictEqual(asks.length, 6);
  asks[4].resolve({ days: { ada: '20261001', ben: '20261016' } });
  await settle();
  assert.deepStrictEqual(said(), [['ada', saying(8)], ['ben', saying(8)]]);
  apiResolver = everythingElse;

  // A new day starts the card over, and inside a day the side never moves.
  await open('third', null, evening);
  await press(one('[data-activities-show-all]'));
  const night = day({ today: '20261018', briefing_analysis_day: '20261017' });
  await refresh(night);
  assert.strictEqual(side(), 'yesterday', 'nothing from the new day yet');
  assert(dayShown().includes('20261017'), dayShown());
  assert.strictEqual(rows(part('activities')), 0, "last night's list is not today's");
  assert(!part('narrative').innerHTML.includes('the evening.'));
  await refresh({ ...night, narrative_content: 'a new morning.', activities: list(8) });
  assert.strictEqual(side(), 'yesterday', 'the first of the new day does not move it');
  assert.strictEqual(rows(part('activities')), 6, 'and its list starts short');
  await press(one('#pulse-account-tab-today'));
  assert(dayShown().includes('20261018'), dayShown());

  // In a journal's first week a new day can begin with the welcome page.
  await open('welcome', null, evening);
  await refresh({ ...night, home_state: 'welcome' });
  assert.strictEqual(one('#pulse-account'), null, "last night's card is gone");
  await refresh({ ...night, narrative_content: 'a new morning.' });
  assert.strictEqual(side(), 'today', 'and the day opens with its first story');

  // A story is enough to open on today, and it stands without an empty list.
  await open('fourth', null, day({ narrative_content: 'an early story.' }));
  assert.strictEqual(side(), 'today', 'a story counts, with no audio and no activity');
  assert.strictEqual(one('[data-copy-key="home-today-link"]'), null);
  // With nothing at all, one line says so.
  await open('fifth', null, day({ segment_count: 3 }));
  assert.strictEqual(surface.querySelectorAll('.pulse-narrative-empty').length, 1);
  assert(part('narrative').innerHTML.includes('nothing written up from today yet. your journal adds to this as the day goes on.'));
  assert.strictEqual(one('[data-copy-key="home-today-link"]'), null);
  // Above a list from today, only the summary is still to come.
  await refresh(day({ activities: list(2) }));
  assert(part('narrative').innerHTML.includes('today&#39;s summary isn&#39;t written yet.') || part('narrative').innerHTML.includes("today's summary isn't written yet."), part('narrative').innerHTML);

  delete win.solRouter;
  delete win.history;
  win.appEvents = kept;
  rootEl._listeners = {};
}

async function firstPulseDuringStreamLoss(welcomePulse) {
  const pulseUrl = '/app/home/api/pulse';
  const settle = () => new Promise(resolve => setImmediate(resolve));
  const pulseReads = () => apiRequests.filter(request => request.url === pulseUrl).length;
  const vitals = () => surface.querySelector('[data-home-surface="vitals"]');
  const listeners = new Map();
  const states = [];
  let notify;
  let answer;
  let fail;
  win.appEvents = {
    onConnectionState(callback) {
      notify = callback;
      callback({ connected: false, state: 'connecting' });
      return () => { notify = null; };
    },
    linkLost: () => false,
    onLink: () => () => {},
    listen(tract, callback) {
      listeners.set(tract, callback);
      return () => listeners.delete(tract);
    },
  };
  apiResolver = url => url === pulseUrl
    ? new Promise((resolve, reject) => { answer = resolve; fail = reject; })
    : Promise.resolve(url === '/app/home/api/first-minutes' ? { window_open: false } : {});
  delete win.SurfaceState; // Use Home's own retry control.
  const mount = async () => {
    states.length = 0;
    apiRequests.length = 0;
    await win.SolViews.mount('home', { reportReady: state => states.push(state) });
  };
  const disconnect = () => notify({ connected: false, state: 'disconnected' });
  const connect = () => notify({ connected: true, state: 'connected' });

  const noticeReads = () => apiRequests.filter(request => request.url === '/api/notifications?limit=1').length;
  await mount();
  assert.strictEqual(pulseReads(), 1);
  assert.strictEqual(noticeReads(), 1, 'initial home mount reads the notice count once');
  assert.deepStrictEqual(states, []);
  disconnect();
  answer(welcomePulse);
  await settle();
  assert(vitals(), 'the first HTTP pulse paints even when the stream goes unavailable');
  assert.strictEqual(vitals().querySelector('#pulse-status-headline').innerHTML, welcomePulse.health_glance.headline);
  assert(states.includes('empty'), 'the first HTTP pulse settles view readiness');
  assert.strictEqual(pulseReads(), 1, 'no second read or reconnect is needed to paint');
  assert.strictEqual(noticeReads(), 1, 'initial paint does not trigger extra notice count reads');

  connect();
  listeners.get('supervisor')({ event: 'status', queues: { segment: 1 }, held: [{ partition: 'segment' }] });
  assert.strictEqual(pulseReads(), 2);
  for (let i = 0; i < 4; i += 1) {
    listeners.get('supervisor')({ event: 'status', queues: { segment: 1 }, held: [{ partition: 'segment' }] });
  }
  assert.strictEqual(noticeReads(), 1, 'repeated supervisor heartbeats do not poll the notice count through renderVitals');
  const liveVitals = vitals().outerHTML;
  const observing = (text) => ({ ...welcomePulse, health_glance: { ...welcomePulse.health_glance,
    issues: [{ text, severity: 'amber', href: '/app/health/' }] } });
  disconnect();
  assert.strictEqual(noticeReads(), 1, 'stream loss does not trigger a notice count fetch');
  assert.strictEqual(vitals().outerHTML, liveVitals, 'stream loss leaves what was just confirmed');
  answer(observing('answered before the loss'));
  await settle();
  assert.strictEqual(vitals().outerHTML, liveVitals, 'a refresh overtaken by stream loss does not change or renew it');
  connect();
  assert.strictEqual(pulseReads(), 3, 'reconnect requests fresh pulse');
  assert.strictEqual(noticeReads(), 2, 'reconnect refreshes the notice count once');
  answer(observing('answered after the reconnect'));
  await settle();
  assert(vitals().outerHTML.includes('answered after the reconnect'), 'the reconnect reads status again');

  for (const retry of ['manual', 'first-connect']) {
    await mount();
    disconnect();
    fail(new TypeError('Failed to fetch'));
    await settle();
    assert(states.includes('error'), 'a failed initial pulse settles the view as an error');
    const button = surface.querySelector('.surface-state-retry');
    assert(button, 'the error offers a retry');
    if (retry === 'manual') {
      button.click();
      disconnect();
    } else {
      connect();
    }
    assert.strictEqual(pulseReads(), 2);
    answer(welcomePulse);
    await settle();
    assert(vitals(), `${retry} recovery paints from its pulse`);
  }
  // Non-English (ja) proof states and agent command step through both
  // setSurfaceHtml (renderPulse) and updateGettingStartedSurface (insert + update).
  function runJapaneseGettingStartedChecks() {
    const jaDoc = new DOMDocument();
    jaDoc.documentElement = { lang: 'ja' };
    const jaRoot = jaDoc.createElement('div');
    jaRoot.setAttribute('data-home-root', '');
    const jaSurface = jaDoc.createElement('div');
    jaSurface.id = 'pulse-surface';
    jaRoot.appendChild(jaSurface);
    jaDoc.appendChild(jaRoot);

    const jaWin = {
      document: jaDoc,
      location: { pathname: '/app/home/', search: '', hash: '', href: 'http://localhost/app/home/' },
      addEventListener() {},
      removeEventListener() {},
      setTimeout: () => 1,
      clearTimeout() {},
      matchMedia: () => ({ matches: false }),
      JournalClock: { today: () => '20261230', dayKey: () => '20261230', placeNote: () => '' },
      JournalFormat: { timestamp: (ts) => `FMT(${ts})`, day: (d) => String(d), duration: (s) => `${s}s` },
      AppServices: { escapeHtml: (s) => String(s ?? '').replace(/&/g, '&amp;').replace(/</g, '&lt;').replace(/>/g, '&gt;').replace(/"/g, '&quot;').replace(/'/g, '&#39;') },
      ConveyIcons: { svg: () => '' },
      CONVEY_COPY: {},
      appEvents: { listen: () => () => {}, linkLost: () => false, onLink: () => () => {} },
      apiJson: () => Promise.resolve({}),
    };
    jaWin.window = jaWin;
    jaWin.globalThis = jaWin;
    const jaCtx = vm.createContext(jaWin);
    vm.runInContext(withViewRuntime(source, 'home'), jaCtx);
    const jaHome = jaWin.__home_test;
    jaHome.setSurface(jaSurface);
    jaHome.setRoot(jaRoot);

    const textOf = (node) => {
      if (!node) return '';
      if (node.nodeValue !== undefined) return node.nodeValue;
      return (node.children || []).map(textOf).join('');
    };

    const i18n = jaWin.JournalI18n;
    assert.strictEqual(i18n.locale, 'ja', 'ja harness runs in Japanese locale');
    const ts = '2026-12-30T14:05:00Z';
    const fmt = jaWin.JournalFormat.timestamp(ts);
    const xssQuote = '<img src=x onerror=alert(1)>';

    const timedProofs = [
      { state: 'transcribing', id: 'journal.window.home.proof.transcribing', proof: { state: 'transcribing', start_at: ts } },
      { state: 'nothing_heard', id: 'journal.window.home.proof.nothing.heard', proof: { state: 'nothing_heard', start_at: ts } },
      { state: 'failed', id: 'journal.window.home.proof.failed', proof: { state: 'failed', start_at: ts, href: '/app/health/' } },
      { state: 'heard', id: 'journal.window.home.proof.heard.saved', proof: { state: 'heard', start_at: ts, href: '/app/memories/test', fresh: false } },
    ];

    // 1. Initial paint via renderPulse (setSurfaceHtml): heard fresh.
    jaHome.setState({
      firstMinutesPayload: {
        window_open: true,
        devices_known: true,
        devices: [],
        checks: { phone: false, thinking: true },
        proof: { state: 'heard', start_at: ts, href: '/app/memories/test', text: xssQuote, fresh: true },
      },
      setupPayload: null,
      agentsPayload: { connections: [] },
      agentsSettled: true,
      firstMinutesClosed: false,
    });
    jaHome.renderPulse(welcomePulse);

    const assertFresh = (phase) => {
      const freshP = jaSurface.querySelector('[data-proof-heard-fresh]');
      assert(freshP, `${phase}: fresh heard paragraph present`);
      const q = freshP.querySelector('q');
      assert(q, `${phase}: fresh heard hydrates <q>`);
      assert.strictEqual(freshP.querySelector('img'), null, `${phase}: XSS payload stays text`);
      assert.strictEqual(textOf(q), xssQuote, `${phase}: <q> holds literal quote text`);
      const expectedFresh = i18n.render('journal.window.home.proof.heard.fresh', [['time', fmt], ['quote', xssQuote]]);
      assert.strictEqual(textOf(freshP), expectedFresh, `${phase}: fresh heard renders ja catalog message`);
      assert.notStrictEqual(
        textOf(freshP),
        i18n.renderEnglish('journal.window.home.proof.heard.fresh', [['time', fmt], ['quote', xssQuote]]),
        `${phase}: fresh heard does not fall back to English`,
      );
    };
    assertFresh('setSurfaceHtml');

    // 2. updateGettingStartedSurface initial insert (after removing card) and in-place update.
    jaHome.setState({ firstMinutesPayload: { window_open: false } });
    jaHome.updateGettingStartedSurface();
    assert.strictEqual(jaSurface.querySelector('[data-home-surface="getting-started"]'), null, 'card removed when window closes');

    jaHome.setState({
      firstMinutesPayload: {
        window_open: true,
        devices_known: true,
        devices: [],
        checks: { phone: false, thinking: true },
        proof: { state: 'heard', start_at: ts, href: '/app/memories/test', text: xssQuote, fresh: true },
      },
    });
    jaHome.updateGettingStartedSurface();
    assertFresh('updateGettingStartedSurface:insert');

    jaHome.updateGettingStartedSurface();
    assertFresh('updateGettingStartedSurface:update');

    // 3. Remaining 4 timed proof states in ja.
    for (const tc of timedProofs) {
      jaHome.setState({
        firstMinutesPayload: {
          window_open: true,
          devices_known: true,
          devices: [],
          checks: { phone: false, thinking: true },
          proof: tc.proof,
        },
      });
      jaHome.updateGettingStartedSurface();
      const step = jaSurface.querySelector(`[data-proof-state="${tc.state}"]`);
      assert(step, `${tc.id}: proof step present`);
      const paragraphs = step.querySelectorAll('p').map(textOf);
      const expected = i18n.render(tc.id, [['time', fmt]]);
      assert(paragraphs.includes(expected), `${tc.id}: renders ja catalog sentence`);
      assert.notStrictEqual(expected, i18n.renderEnglish(tc.id, [['time', fmt]]), `${tc.id}: differs from English`);
    }
  }

  runJapaneseGettingStartedChecks();
}

runTests().catch((err) => {
  console.error(err);
  process.exit(1);
});
