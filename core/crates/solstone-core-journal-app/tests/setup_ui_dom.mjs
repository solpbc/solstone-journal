// SPDX-License-Identifier: AGPL-3.0-only
// Copyright (c) 2026 sol pbc

import '../../../../tests/node/solstone-node-test-guard.js';
import { existsSync, readFileSync } from 'node:fs';
import { dirname, join } from 'node:path';
import { fileURLToPath } from 'node:url';

// A click that posts flow does not await the reply. The browser keeps the
// page up when that reply is a refusal; Node would stop the process.
process.on('unhandledRejection', () => {});

const preflight = process.argv.includes('--preflight');
const plain = preflight || process.argv.includes('--plain') || process.argv.includes('--deferred');
const deferred = process.argv.includes('--deferred');
const darkResume = process.argv.includes('--dark-resume');
const otherAccount = process.argv.includes('--other-account');
const dark = plain || process.argv.includes('--dark') || darkResume || otherAccount;
let darkProbe = plain || otherAccount ? 'complete' : 'incomplete';
let darkStatus = darkResume ? { ...statusBody('running', true), set_up: true, service: { ...statusBody('running', true).service, starts_at_sign_in: false } } : null;
if (plain) darkStatus = { ...statusBody('stopped', true), set_up: true };
if (otherAccount) darkStatus = { ...statusBody('other-account', true), set_up: true };

const here = dirname(fileURLToPath(import.meta.url));
const html = readFileSync(join(here, '../ui/index.html'), 'utf8');

class DomNode {
  constructor() {
    this.parentNode = null;
    this.childNodes = [];
    this.nodeType = 1;
  }

  append(...children) {
    for (let child of children) {
      if (child == null || child === false) continue;
      if (typeof child === 'string' || typeof child === 'number') {
        child = document.createTextNode(String(child));
      }
      if (child.parentNode) {
        child.parentNode.childNodes = child.parentNode.childNodes.filter(node => node !== child);
      }
      child.parentNode = this;
      this.childNodes.push(child);
    }
  }

  appendChild(child) {
    this.append(child);
    return child;
  }

  replaceChildren(...children) {
    for (const child of this.childNodes) child.parentNode = null;
    this.childNodes = [];
    this.append(...children);
    if (document.activeElement && !document.body?.contains(document.activeElement)) {
      document.activeElement = document.body;
    }
  }

  remove() {
    if (!this.parentNode) return;
    this.parentNode.childNodes = this.parentNode.childNodes.filter(node => node !== this);
    this.parentNode = null;
    if (document.activeElement && !document.body?.contains(document.activeElement)) {
      document.activeElement = document.body;
    }
  }

  contains(node) {
    let current = node;
    while (current) {
      if (current === this) return true;
      current = current.parentNode;
    }
    return false;
  }
}

class DomText extends DomNode {
  constructor(data) {
    super();
    this.nodeType = 3;
    this.data = String(data);
    this.tagName = '#text';
    this.localName = '#text';
  }

  get textContent() {
    return this.data;
  }

  set textContent(value) {
    this.data = String(value);
  }
}

class DomElement extends DomNode {
  constructor(tag) {
    super();
    this.tagName = String(tag).toUpperCase();
    this.localName = String(tag).toLowerCase();
    this.attributes = {};
    this.listeners = {};
    this.style = {};
    this.hidden = false;
    this._className = '';
    this._value = '';
    this._disabled = false;
    this.checked = false;
    this.id = '';
    const self = this;
    this.classList = {
      add(...names) {
        const set = new Set(self.className.split(/\s+/).filter(Boolean));
        for (const name of names) set.add(name);
        self.className = [...set].join(' ');
      },
      remove(...names) {
        const drop = new Set(names);
        self.className = self.className.split(/\s+/).filter(name => name && !drop.has(name)).join(' ');
      },
      toggle(name, force) {
        const has = this.contains(name);
        const on = force === undefined ? !has : Boolean(force);
        if (on) this.add(name);
        else this.remove(name);
        return on;
      },
      contains(name) {
        return self.className.split(/\s+/).includes(name);
      },
    };
  }

  get className() {
    return this._className;
  }

  set className(value) {
    this._className = value == null ? '' : String(value);
  }

  get value() {
    return this._value;
  }

  set value(value) {
    this._value = String(value);
  }

  get disabled() {
    return this._disabled;
  }

  set disabled(value) {
    this._disabled = Boolean(value);
  }

  set tabIndex(value) {
    this._tabIndex = value;
    this.attributes.tabindex = String(value);
  }

  get textContent() {
    return this.childNodes.map(child => child.textContent).join('');
  }

  set textContent(value) {
    this.childNodes = [];
    const text = new DomText(value ?? '');
    text.parentNode = this;
    this.childNodes = [text];
  }

  get children() {
    return this.childNodes.filter(child => child.nodeType === 1);
  }

  setAttribute(name, value) {
    this.attributes[name] = String(value);
    if (name === 'id') this.id = String(value);
    if (name === 'class') this.className = String(value);
    if (name === 'value') this._value = String(value);
    if (name === 'disabled') this._disabled = true;
    if (name === 'checked') this.checked = true;
  }

  removeAttribute(name) {
    delete this.attributes[name];
    if (name === 'id') this.id = '';
    if (name === 'class') this.className = '';
    if (name === 'value') this._value = '';
    if (name === 'disabled') this._disabled = false;
    if (name === 'checked') this.checked = false;
  }

  getAttribute(name) {
    return Object.prototype.hasOwnProperty.call(this.attributes, name) ? this.attributes[name] : null;
  }

  hasAttribute(name) {
    return Object.prototype.hasOwnProperty.call(this.attributes, name);
  }

  addEventListener(type, handler) {
    (this.listeners[type] ||= []).push(handler);
  }

  focus() {
    document.activeElement = this;
  }

  select() {}

  click() {
    const event = { type: 'click', currentTarget: this, target: this };
    for (const handler of this.listeners.click || []) handler(event);
  }

  dispatchEvent(event) {
    const type = typeof event === 'string' ? event : event?.type;
    const payload = typeof event === 'string'
      ? { type, currentTarget: this, target: this, preventDefault() {} }
      : { preventDefault() {}, ...event, currentTarget: this, target: this };
    for (const handler of this.listeners[type] || []) handler(payload);
    return true;
  }

  querySelector(selector) {
    return query(this, selector);
  }

  querySelectorAll(selector) {
    const results = [];
    for (const element of descendants(this)) if (matches(element, selector)) results.push(element);
    return results;
  }
}

// Every node under `node`, in document order, from a loop: a callback that
// closes over its matches keeps them, and through `parentNode` the tree they
// came from, while the engine compiles it.
function descendants(node) {
  const out = [];
  const pending = [node];
  while (pending.length) {
    const at = pending.pop();
    if (at !== node) out.push(at);
    const kids = at.childNodes;
    if (kids) for (let i = kids.length - 1; i >= 0; i -= 1) pending.push(kids[i]);
  }
  return out;
}

function matches(element, selector) {
  if (!(element instanceof DomElement)) return false;
  let s = selector.trim();
  if (!s) return false;
  const tagMatch = s.match(/^([a-zA-Z0-9_-]+)/);
  if (tagMatch) {
    if (element.localName !== tagMatch[1].toLowerCase()) return false;
    s = s.slice(tagMatch[1].length);
  }
  while (s.length > 0) {
    if (s.startsWith('.')) {
      const m = s.match(/^\.([a-zA-Z0-9_-]+)/);
      if (!m) return false;
      if (!element.classList.contains(m[1])) return false;
      s = s.slice(m[0].length);
    } else if (s.startsWith('#')) {
      const m = s.match(/^#([a-zA-Z0-9_-]+)/);
      if (!m) return false;
      if (element.id !== m[1]) return false;
      s = s.slice(m[0].length);
    } else if (s.startsWith('[')) {
      const m = s.match(/^\[([a-zA-Z0-9_-]+)(?:=([^\]]+))?\]/);
      if (!m) return false;
      const attrName = m[1];
      let expectedVal = m[2];
      if (expectedVal !== undefined) {
        expectedVal = expectedVal.replace(/^["']|["']$/g, '');
        if (element.getAttribute(attrName) !== expectedVal) return false;
      } else {
        if (!element.hasAttribute(attrName)) return false;
      }
      s = s.slice(m[0].length);
    } else {
      return false;
    }
  }
  return true;
}

function query(root, selector) {
  let current = [root];
  for (const part of selector.trim().split(/\s+/)) {
    const next = [];
    for (const node of current) {
      for (const element of descendants(node)) if (matches(element, part)) next.push(element);
    }
    current = next;
  }
    return current[0] || null;
}

const document = {
  activeElement: null,
  body: null,
  fonts: {
    load: () => Promise.resolve([]),
  },
  createElement(tag) {
    if (tag.toLowerCase() === 'canvas') {
      const el = new DomElement('canvas');
      const ctx = {
        fillStyle: '',
        font: '',
        textAlign: '',
        textBaseline: '',
        globalAlpha: 1,
        strokeStyle: '',
        lineWidth: 1,
        lineCap: '',
        lineJoin: '',
        save() {},
        restore() {},
        setTransform() {},
        fill() {},
        stroke() {},
        translate() {},
        rotate() {},
        scale() {},
        beginPath() {},
        roundRect() {},
        setLineDash() {},
        fillText() {},
        measureText() { return { width: 1 }; },
      };
      el.getContext = () => ctx;
      el.toBlob = (callback) => {
        callback({
          arrayBuffer: async () => new Uint8Array([1]).buffer,
        });
      };
      return el;
    }
    return new DomElement(tag);
  },
  createElementNS(_namespace, tag) {
    return new DomElement(tag);
  },
  createTextNode(text) {
    return new DomText(text);
  },
  getElementById(id) {
    let found = null;
    for (const element of descendants(document.body)) if (element.id === id) found = element;
    return found;
  },
  execCommand() {
    return false;
  },
  hasFocus() {
    return windowFocused;
  },
  querySelector(selector) {
    return query(document.body, selector);
  },
  querySelectorAll(selector) {
    return document.body.querySelectorAll(selector);
  },
};
document.body = new DomElement('body');
document.activeElement = document.body;

globalThis.Node = DomNode;
globalThis.Path2D = class {
  constructor(_arg) {}
  addPath() {}
  arc() {}
  ellipse() {}
  roundRect() {}
  moveTo() {}
  lineTo() {}
  closePath() {}
};

globalThis.DOMParser = class {
  parseFromString(xmlString) {
    const doc = new DomElement('doc');
    const root = new DomElement('svg');
    doc.documentElement = root;
    doc.querySelector = () => null;
    root.querySelector = () => null;

    let inner = String(xmlString).trim();
    const openMatch = inner.match(/^<svg[^>]*>/i);
    if (openMatch) {
      inner = inner.slice(openMatch[0].length);
    }
    const closeMatch = inner.match(/<\/svg>$/i);
    if (closeMatch) {
      inner = inner.slice(0, inner.length - closeMatch[0].length);
    }
    inner = inner.trim();

    const tagRegex = /<([a-zA-Z0-9]+)\s*([^>]*?)(?:\/>|>[\s\S]*?<\/\1>|>)/g;
    let match;
    while ((match = tagRegex.exec(inner)) !== null) {
      const tagName = match[1].toLowerCase();
      const rawAttrs = match[2];
      const el = new DomElement(tagName);
      el.localName = tagName;
      const attrRegex = /([a-zA-Z0-9_-]+)=["']([^"']*)["']/g;
      let attrMatch;
      while ((attrMatch = attrRegex.exec(rawAttrs)) !== null) {
        el.setAttribute(attrMatch[1], attrMatch[2]);
      }
      root.append(el);
    }
    return doc;
  }
};
globalThis.document = document;
globalThis.window = globalThis;
let windowFocused = true;
const windowListeners = [];
globalThis.addEventListener = (event, handler) => windowListeners.push({ event, handler });

// The sun arc engine (sunarc.js) as the window loads it: a global the page mounts on its ground.
const sunArc = { mounts: 0, teardowns: 0, live: 0, overlap: false, root: null };
globalThis.SunArc = {
  mount(element) {
    if (sunArc.live > 0) sunArc.overlap = true;
    sunArc.mounts += 1;
    sunArc.live += 1;
    sunArc.root = element;
    return { teardown() { sunArc.teardowns += 1; sunArc.live -= 1; } };
  },
};

let pollStatus;
const intervals = new Map();
const realSetInterval = globalThis.setInterval.bind(globalThis);
globalThis.setInterval = (fn, ms, ...args) => {
  if (ms === 3000) pollStatus = fn;
  const timer = realSetInterval(fn, ms, ...args);
  timer.unref?.();
  intervals.set(timer, fn);
  return timer;
};

const ids = ['loading', 'setup-ground', 'firstrun', 'main', 'panes', 'pane', 'admin-terminal', 'quit', 'overlay', 'overlay-text', 'announcer'];
for (const id of ids) {
  if (!html.includes(`id="${id}"`)) throw new Error(`index.html is missing #${id}`);
  const tag = id === 'pane' ? 'main' : id === 'panes' ? 'ul' : id === 'firstrun' ? 'section' : 'div';
  const element = document.createElement(tag);
  element.id = id;
  if (new RegExp(`id="${id}"[^>]*\\shidden`).test(html) || html.includes(`id="${id}" hidden`)) element.hidden = true;
  document.body.append(element);
}

const calls = [];
const inbox = [];
let pairingStatusAnswer = { used: false };
const statusPlan = [];
const stopPlan = [];
const startPlan = [];
const syncPlan = [];
const identityPlan = [];
const localNetworkGetPlan = [];
const localNetworkPostPlan = [];
const pairStartPlan = [];
const flowPlan = [];
const startNewPlan = [];
const switchPlan = [];
const diskUsageManual = [];
let deferDiskUsage = false;
const setIconCalls = [];

function send(id, ok, extra) {
  window.journalApp.receive({ type: 'reply', id, ok, ...extra });
}

function cachedSeedMark() {
  return {
    words: ['cached', 'seed'],
    icon1: {
      svg: '<path d="M 2 2 L 20 20" />',
      color: { name: 'orange', hex: '#E8913A' },
      rot: 0,
    },
    icon2: {
      svg: '<circle cx="12" cy="12" r="10" />',
      color: { name: 'gold', hex: '#D4A017' },
      rot: 45,
    },
  };
}

function statusBody(display, installed = false) {
  return {
    service: {
      installed,
      port: 5016,
      starts_at_sign_in: true,
      journal: 'C:\\journal',
      running: display === 'running',
    },
    set_up: false,
    answering: display === 'running',
    display,
    about: 'about',
    base: 'http://127.0.0.1:5016',
  };
}

function view(extra) {
  return {
    busy: false,
    error: null,
    name_error: null,
    identity: { name: 'Ada', suggested_name: 'Ada', confirmed: false, has_valid_name: true },
    resting: false,
    sign_in: true,
    step: 1,
    watch_downloads: false,
    local_offered: false,
    thinking_saved: false,
    thinking_choice: null,
    thinking_cancel: false,
    thinking_retry: false,
    speech_retry: false,
    can_finalize: false,
    setup_running: false,
    setup_failed: false,
    mark: { proposal_id: null, render: null, state: 'unavailable' },
    downloads: {},
    models: { showing: false, detail: null, pending: false },
    copy: {
      heading: 'Head',
      welcome: { title: 'Welcome', body: 'Body' },
      fits: {
        title: 'Fits',
        journal_term: 'Journal',
        journal: 'keeps',
        app_term: 'App',
        app: 'takes',
        thinking_term: 'Think',
        thinking: 'helps',
      },
      login: { label: 'Sign in', help: 'Help' },
      folder: { title: 'Folder', help: 'Where' },
      mark: { title: 'Mark', help: 'Mh', error: 'mark-err', permanence: 'perm', try_another: 'Try', continue: 'Keep' },
      name: {
        label: 'your name',
        placeholder: 'first name, or what you go by',
        help: 'used in your stories',
        error_required: 'enter the name you want your journal to use.',
        error_path: 'enter a name, not a file path.',
        error_invalid: 'enter your name as plain text.',
        error_placeholder: 'enter a name you go by.',
      },
      thinking: {
        title: 'Thinking',
        change: 'Change',
        later: 'Later',
        choose_later: 'Choose later',
        continue: 'Continue',
        choices: [
          { id: 'local', label: 'Local lane', sub: 'on this pc', description: 'local description' },
          { id: 'spp', label: 'Spp lane', sub: 'spp', description: 'spp description' },
          { id: 'byo', label: 'Byo lane', sub: 'byo', description: 'byo description' },
        ],
      },
      downloads: {
        speech: 'Speech',
        thinking: 'ThinkDl',
        retry: 'Retry',
        cancel: 'Cancel',
        cancelled: 'Cancelled',
      },
    },
    ...extra,
  };
}

window.qrcode = () => ({
  addData() {},
  make() {},
  getModuleCount: () => 2,
  isDark: () => false,
});

let homeHasLanded = false;

window.chrome = {
  webview: {
    postMessage(raw) {
      const message = JSON.parse(raw);
      const { id, cmd, args } = message;
      calls.push({ cmd, args });
      if (cmd === 'init') {
        send(id, true, {
          value: {
            launch: plain ? 'plain' : 'sign-in',
            interrupted_update: deferred,
            update: preflight ? { phase: 'failed', failure: 'install', detail: 'cache busy' } : deferred ? { phase: 'failed', failure: 'stop', detail: 'stop timed out' } : null,
            app_version: '0',
            about: 'about',
            default_location: 'C:\\journal',
            mark: cachedSeedMark(),
            setup_sequence_enabled: !dark,
            flow: null,
          },
        });
        return;
      }
      if (dark && cmd === 'setup') {
        const status = darkStatus = { ...statusBody('running', true), set_up: true };
        send(id, true, { value: { status, models_missing: null } });
        return;
      }
      if (dark && cmd === 'initProbe') { send(id, true, { value: darkProbe }); return; }
      if (dark && cmd === 'modelsReady') { send(id, true, { value: true }); return; }
      if (dark && cmd === 'open') { send(id, true, { value: null }); return; }
      if (cmd === 'status') {
        const planned = statusPlan.shift();
        if (typeof planned === 'function') return planned(id);
        if (planned && planned.fail) {
          send(id, false, { error: planned.fail });
        } else if (planned) {
          send(id, true, { value: planned });
        } else {
          send(id, true, { value: darkStatus || statusBody('not-running', false) });
        }
        return;
      }
      if (cmd === 'start') {
        const planned = startPlan.shift();
        if (planned && planned.fail) {
          send(id, false, { error: planned.fail });
        } else if (planned) {
          send(id, true, { value: planned });
        } else {
          send(id, true, { value: statusBody('running', true) });
        }
        return;
      }
      if (cmd === 'syncSignInLaunch') {
        const planned = syncPlan.shift();
        if (planned && planned.fail) {
          send(id, false, { error: planned.fail });
        } else {
          send(id, true, { value: null });
        }
        return;
      }
      if (cmd === 'setIcon') {
        setIconCalls.push(args);
        send(id, true, { value: null });
        return;
      }
      if (cmd === 'diskUsage' && deferDiskUsage) {
        diskUsageManual.push({ id, args });
        return;
      }
      if (cmd === 'startNewJournal') {
        const planned = startNewPlan.shift();
        if (planned && planned.fail) {
          send(id, false, { error: planned.fail });
        } else if (planned) {
          send(id, true, { value: planned });
        } else {
          send(id, true, { value: {} });
        }
        return;
      }
      if (cmd === 'switchJournal') {
        const planned = switchPlan.shift();
        if (planned && planned.fail) {
          send(id, false, { error: planned.fail });
        } else if (planned) {
          send(id, true, { value: planned });
        } else {
          send(id, true, { value: {} });
        }
        return;
      }
      if ((cmd === 'quit' || cmd === 'stop') && stopPlan.length) {
        send(id, false, { error: stopPlan.shift() });
        return;
      }
      if (cmd === 'ping' || cmd === 'holdsJournal' || cmd === 'quit' || cmd === 'adminTerminal') {
        send(id, true, { value: cmd === 'ping' ? { answering: false } : cmd === 'holdsJournal' ? false : null });
        return;
      }
      if (cmd === 'convey') {
        const path = args?.path || '';
        if (path === '/app/link/api/identity') {
          const planned = identityPlan.shift();
          if (planned && planned.fail) {
            send(id, false, { error: planned.fail });
          } else if (planned) {
            send(id, true, { value: planned });
          } else {
            send(id, true, { value: { committed: false, instance_id: null, mark: null } });
          }
          return;
        }
        let value = {};
        if (path === '/app/network/api/devices') value = { devices: [] };
        else if (path === '/app/network/pair-start') {
          const planned = pairStartPlan.shift();
          if (planned && planned.fail) {
            send(id, false, { error: planned.fail, code: planned.code ?? null, status: planned.status ?? null });
            return;
          }
          value = planned || { pair_link: 'https://pair.example/link', nonce: 'nonce-1', expires_in: 60 };
        } else if (path === '/app/network/api/local-network') {
          const planned = localNetworkGetPlan.shift();
          if (planned && planned.fail) {
            send(id, false, { error: planned.fail, status: planned.status ?? null });
            return;
          }
          value = planned || { open: true };
        } else if (path === '/app/network/local-network/open' || path === '/app/network/local-network/close') {
          const planned = localNetworkPostPlan.shift();
          if (planned && planned.fail) {
            send(id, false, { error: planned.fail, code: planned.code ?? null, status: planned.status ?? 500 });
            return;
          }
          value = planned || { ok: true };
        } else value = { ok: true };
        send(id, true, { value });
        return;
      }
      if (cmd === 'pairingStatus') {
        send(id, true, { value: pairingStatusAnswer });
        return;
      }
      if (cmd === 'flow') {
        if (args?.intent === 'boot') {
          send(id, true, { value: view({ phase: 'welcome', step: 1 }) });
          return;
        }
        if (flowPlan.length > 0) {
          const planned = flowPlan.shift();
          if (planned.manual) {
            inbox.push(message);
            return;
          }
          if (planned.error) {
            send(id, false, { error: planned.error });
            return;
          }
          if (planned.value) {
            if (planned.value?.phase === 'home') homeHasLanded = true;
            send(id, true, { value: planned.value });
            return;
          }
        }
        if (args?.intent === 'retry-state' && homeHasLanded) {
          send(id, true, { value: view({ phase: 'home', step: 5 }) });
          return;
        }
        inbox.push(message);
        return;
      }
      inbox.push(message);
    },
  },
};

function flush() {
  return new Promise(resolve => setImmediate(resolve));
}

function $(id) {
  return document.getElementById(id);
}

function visible(element) {
  let current = element;
  while (current) {
    if (current.hidden) return false;
    current = current.parentNode;
  }
  return true;
}

function buttons() {
  const found = [];
  for (const element of descendants(document.body)) {
    if (element.tagName === 'BUTTON' && visible(element)) found.push(element);
  }
  return found;
}

function accessibleName(button) {
  const aria = button.getAttribute('aria-label');
  if (typeof aria === 'string' && aria.trim().length > 0) return aria.trim();
  return button.textContent.trim();
}

function click(label) {
  const button = buttons().find(b => accessibleName(b) === label);
  if (!button) throw new Error(`no visible button ${label}; saw ${buttons().map(b => accessibleName(b)).join(' | ')}`);
  button.click();
}

function pressEnter() {
  if (document.activeElement?.tagName === 'BUTTON' && !document.activeElement.disabled) {
    document.activeElement.click();
  }
}

function answer(value) {
  const message = inbox.shift();
  if (!message) throw new Error('no pending call');
  send(message.id, true, { value });
}

function fail(error) {
  const message = inbox.shift();
  if (!message) throw new Error('no pending call');
  send(message.id, false, { error });
}

function paint(value) {
  if (value?.phase === 'home') homeHasLanded = true;
  window.journalApp.receive({ type: 'flow', view: value });
}

let passed = 0;
function pass(name) {
  passed += 1;
  if (process.env.DOM_CASE_LOG) console.error('ok', name);
}

const root = () => $('firstrun');

statusPlan.push({ fail: "couldn't read journal status" });

document.documentElement = { lang: 'en-US' };
await import('../../../../i18n/generated/windows-app/classic/journal-windows-app/api.js');
await import('../ui/app.js');
await flush();

if (!visible($('loading'))) throw new Error('#loading is not visible on initial status failure');
if (visible(root())) throw new Error('welcome is painted on initial status failure');
click('try again');
await flush();
if (calls.some(c => c.cmd === 'flow' && c.args?.intent === 'start-setup') || calls.some(c => c.cmd === 'open')) {
  throw new Error('initial status failure called start-setup or open');
}
pass('initial status failure then retry');

if (plain) {
  await flush(); await flush();
  const starts = calls.filter(c => c.cmd === 'start').length;
  if (starts !== (deferred ? 0 : 1) || calls.some(c => c.args?.action === 'install')) {
    throw new Error('plain launch lost the distinction between opening and update recovery');
  }
  if (deferred && !$('pane').querySelector('[data-notice="update"]')?.textContent.includes('stop timed out')) {
    throw new Error('interrupted update was hidden on opening');
  }
  pass('plain opening respects an interrupted update');
  console.log(`DOM CASES: ${passed} passed`);
  process.exit(0);
}

if (otherAccount) {
  await flush(); await flush();
  const shown = $('pane').textContent;
  if (!shown.includes("another account's journal is running on this computer")) throw new Error('second account did not get the plain screen');
  if (!shown.includes('stops its journal or logs off')) throw new Error('second account was not told when theirs can start');
  if (shown.includes('this is your journal')) throw new Error('second account was shown another journal as its own');
  if (calls.some(c => c.cmd === 'flow')) throw new Error('second account admitted new flow');
  statusPlan.push({ fail: 'scheduler stalled' });
  window.journalApp.receive({ type: 'shown' });
  await flush();
  if (!$('pane').querySelector('[data-notice="status"]') ||
      $('pane').querySelector('[data-intent="open-journal"]') || !$('pane').textContent.includes(shown.slice(0, 18))) {
    throw new Error('failed refresh dropped the account restriction');
  }
  statusPlan.push(darkStatus);
  $('pane').querySelector('[data-notice="status"]').querySelector('button').click();
  await flush();
  if ($('pane').textContent !== shown) throw new Error('account screen did not recover');
  pass('a second account sees the plain screen, never another journal');
  console.log(`DOM CASES: ${passed} passed`);
  process.exit(0);
}

if (darkResume) {
  await flush(); await flush();
  if (!root().textContent.includes('finish setting up in your browser')) throw new Error('incomplete sign-in resume skipped browser setup');
  if (calls.some(c => c.cmd === 'open')) throw new Error('sign-in launch opened a browser before owner activation');
  window.journalApp.receive({ type: 'shown' });
  await flush(); await flush();
  if (!calls.some(c => c.cmd === 'open' && c.args?.target === 'init')) throw new Error('owner activation did not open pending browser setup');
  syncPlan.push({ fail: 'Run removal failed' });
  darkProbe = 'complete';
  for (const callback of intervals.values()) await callback();
  await flush(); await flush();
  if (!$('pane').textContent.includes('Run removal failed')) throw new Error('OFF registration failure was hidden');
  if (!calls.some(c => c.cmd === 'syncSignInLaunch' && c.args?.on === false) || calls.some(c => c.cmd === 'syncSignInLaunch' && c.args?.on === true)) throw new Error('resume changed saved OFF intent');
  click('try again');
  await flush(); await flush();
  if ($('pane').textContent.includes('Run removal failed')) throw new Error('registration retry did not clear recovered error');
  if (calls.some(c => c.cmd === 'flow')) throw new Error('dark resume admitted new flow');
  pass('dark sign-in waits for owner shown');
  stopPlan.push('lost stop reply', 'task busy');
  statusPlan.push({ fail: 'readback refused' });
  $('quit').click();
  await flush();
  if (visible($('overlay')) || !visible($('main')) ||
      !$('pane').querySelector('[data-notice="stop"]')?.querySelector('details')?.textContent.includes('lost stop reply') ||
      !$('pane').querySelector('[data-notice="status"]')) throw new Error('quit failure hid the window or diagnostics');
  statusPlan.push(darkStatus);
  click('stop');
  await flush();
  if (!$('pane').querySelector('[data-notice="stop"]')?.textContent.includes('task busy') ||
      $('pane').querySelector('[data-notice="status"]')) throw new Error('stop did not refresh the task state');
  pass('failed quit restores controls and stop checks the service again');
  pass('dark OFF registration error and retry');
  if (query(document.body, '.setup-band') || query(document.body, '.setup-progress')) {
    throw new Error('dark resume left setup band or progress');
  }
  console.log(`DOM CASES: ${passed} passed`);
  process.exit(0);
}

if (dark) {
  if (!root().textContent.includes("let's create your journal on this PC")) throw new Error('dark startup lost folder selection');
  if (calls.some(c => c.cmd === 'flow')) throw new Error('dark startup admitted new flow');
  click('continue');
  await flush(); await flush();
  if (!root().textContent.includes('finish setting up in your browser')) throw new Error('dark setup did not retain browser step');
  click('open the setup page');
  await flush();
  if (!calls.some(c => c.cmd === 'open' && c.args?.target === 'init')) throw new Error('browser step did not request init');
  darkProbe = 'complete';
  statusPlan.push({ fail: 'completion status unavailable' });
  for (const callback of intervals.values()) await callback();
  await flush();
  if (!visible(root()) || visible($('main'))) throw new Error('completion status failure left a false Home');
  pass('dark completion status failure retains retry');
  for (const callback of intervals.values()) await callback();
  await flush(); await flush();
  if (!visible($('main'))) throw new Error('completed browser setup did not reach Home');
  if (buttons().some(b => b.getAttribute('data-intent') === 'continue-solstone')) throw new Error('dark Home offered continuation');
  click('open your journal');
  await flush();
  if (!calls.some(c => c.cmd === 'open' && c.args?.target === 'journal')) throw new Error('dark Home lost ordinary journal open');
  if (calls.some(c => c.cmd === 'flow')) throw new Error('dark path admitted new flow');
  pass('dark browser setup recovers and retains ordinary Home open');
  if (query(document.body, '.setup-band') || query(document.body, '.setup-progress')) {
    throw new Error('dark setup left setup band or progress');
  }
  console.log(`DOM CASES: ${passed} passed`);
  process.exit(0);
}

const elAttr1 = document.createElement('button');
elAttr1.setAttribute('data-choice-id', 'local');
const elAttr2 = document.createElement('button');
elAttr2.setAttribute('data-choice-id', 'spp');
if (!matches(elAttr1, '[data-choice-id="local"]') || matches(elAttr2, '[data-choice-id="local"]')) {
  throw new Error('attribute matcher failed');
}
pass('compound matcher matches exact attribute');

const btnPrimary = document.createElement('button');
btnPrimary.className = 'primary';
const divPrimary = document.createElement('div');
divPrimary.className = 'primary';
const plainBtn = document.createElement('button');
if (!matches(btnPrimary, 'button.primary') || matches(divPrimary, 'button.primary') || matches(plainBtn, 'button.primary')) {
  throw new Error('tag class matcher failed');
}
pass('compound matcher matches tag and class');

const noticeThinking = document.createElement('div');
noticeThinking.className = 'notice';
noticeThinking.setAttribute('data-download', 'thinking');
const plainNotice = document.createElement('div');
plainNotice.className = 'notice';
if (!matches(noticeThinking, '.notice[data-download=thinking]') || matches(plainNotice, '.notice[data-download=thinking]')) {
  throw new Error('class attribute matcher failed');
}
pass('compound matcher matches class and attribute');

if (root().getAttribute('data-phase') !== 'welcome') {
  throw new Error(`boot did not paint welcome (${root().getAttribute('data-phase')}) ${root().textContent}`);
}

click('start setup');
if (inbox[0]?.cmd !== 'flow' || inbox[0]?.args?.intent !== 'acknowledge') {
  throw new Error(`expected acknowledge, got: ${JSON.stringify(inbox[0])}`);
}
answer(view({ phase: 'sign-in', step: 1 }));
await flush();
if (inbox[0]?.cmd !== 'flow' || inbox[0]?.args?.intent !== 'choose-sign-in' || inbox[0]?.args?.on !== true) {
  throw new Error(`expected choose-sign-in with on: true, got: ${JSON.stringify(inbox[0])}`);
}
answer(view({ phase: 'sign-in', step: 1 }));
await flush();
if (inbox[0]?.cmd !== 'flow' || inbox[0]?.args?.intent !== 'continue-sign-in') {
  throw new Error(`expected continue-sign-in, got: ${JSON.stringify(inbox[0])}`);
}
if (!$('sign-in-check')) throw new Error('sign-in paint missing #sign-in-check');
const primaryBtn = query(root(), 'button.primary');
if (!primaryBtn || primaryBtn.textContent.trim() !== 'start setup') throw new Error('sign-in paint missing start setup button');
answer(view({ phase: 'folder', step: 2 }));
if (root().getAttribute('data-phase') !== 'folder') throw new Error('sign-in continue did not paint folder');
pass('welcome and sign-in continue');

const folderInput = buttons().length >= 0 && [...root().childNodes].length
  ? query(root(), 'input')
  : null;
if (!folderInput || folderInput.tagName !== 'INPUT') throw new Error('folder input is missing');
folderInput.focus();
folderInput.value = 'typed-path';
paint(view({ phase: 'folder', step: 2 }));
if (document.activeElement !== folderInput) throw new Error('folder refresh moved focus');
if (folderInput.value !== 'typed-path') throw new Error('folder refresh cleared the typed value');
pass('heading focus and folder typing');

// Toggle cases:
// 1. Paint welcome, turn switch off, start setup posts acknowledge, choose-sign-in with on: false, continue-sign-in
paint(view({ phase: 'welcome', step: 1 }));
const switchBtn1 = $('sign-in-check');
if (!switchBtn1 || switchBtn1.getAttribute('aria-checked') !== 'true') throw new Error('switch should be on by default');
switchBtn1.click();
if ($('sign-in-check').getAttribute('aria-checked') !== 'false') throw new Error('switch did not toggle off');
click('start setup');
if (inbox[0]?.args?.intent !== 'acknowledge') throw new Error(`expected acknowledge, got ${JSON.stringify(inbox[0])}`);
answer(view({ phase: 'sign-in', step: 1 }));
await flush();
if (inbox[0]?.args?.intent !== 'choose-sign-in' || inbox[0]?.args?.on !== false) throw new Error(`expected choose-sign-in on: false, got ${JSON.stringify(inbox[0])}`);
answer(view({ phase: 'sign-in', step: 1 }));
await flush();
if (inbox[0]?.args?.intent !== 'continue-sign-in') throw new Error(`expected continue-sign-in, got ${JSON.stringify(inbox[0])}`);
answer(view({ phase: 'folder', step: 2 }));
await flush();
pass('sign-in toggle off posts on false');

// 2. Turn switch off, fail acknowledge reply, re-render leaves aria-checked false, next press posts on: false
paint(view({ phase: 'welcome', step: 1 }));
$('sign-in-check').click();
if ($('sign-in-check').getAttribute('aria-checked') !== 'false') throw new Error('switch did not toggle off');
click('start setup');
if (inbox[0]?.args?.intent !== 'acknowledge') throw new Error(`expected acknowledge, got ${JSON.stringify(inbox[0])}`);
fail('ack-fail');
await flush();
if ($('sign-in-check').getAttribute('aria-checked') !== 'false') throw new Error('switch lost false aria-checked after failed acknowledge');
click('start setup');
if (inbox[0]?.args?.intent !== 'acknowledge') throw new Error(`expected acknowledge on retry, got ${JSON.stringify(inbox[0])}`);
answer(view({ phase: 'sign-in', step: 1 }));
await flush();
if (inbox[0]?.args?.intent !== 'choose-sign-in' || inbox[0]?.args?.on !== false) throw new Error(`expected choose-sign-in on: false after retry, got ${JSON.stringify(inbox[0])}`);
answer(view({ phase: 'sign-in', step: 1 }));
await flush();
if (inbox[0]?.args?.intent !== 'continue-sign-in') throw new Error(`expected continue-sign-in, got ${JSON.stringify(inbox[0])}`);
answer(view({ phase: 'folder', step: 2 }));
await flush();
pass('sign-in failure retry retains toggle');

// 3. Turn switch off, same-phase paint with no error, next press still posts on: false
paint(view({ phase: 'welcome', step: 1 }));
$('sign-in-check').click();
paint(view({ phase: 'welcome', step: 1 }));
if ($('sign-in-check').getAttribute('aria-checked') !== 'false') throw new Error('same-phase repaint lost toggle state');
click('start setup');
if (inbox[0]?.args?.intent !== 'acknowledge') throw new Error(`expected acknowledge on repaint, got ${JSON.stringify(inbox[0])}`);
answer(view({ phase: 'sign-in', step: 1 }));
await flush();
if (inbox[0]?.args?.intent !== 'choose-sign-in' || inbox[0]?.args?.on !== false) throw new Error(`expected choose-sign-in on: false after repaint, got ${JSON.stringify(inbox[0])}`);
answer(view({ phase: 'sign-in', step: 1 }));
await flush();
if (inbox[0]?.args?.intent !== 'continue-sign-in') throw new Error(`expected continue-sign-in, got ${JSON.stringify(inbox[0])}`);
answer(view({ phase: 'folder', step: 2 }));
await flush();
pass('same-phase repaint retains sign-in toggle');

// 4. paint({ phase: 'sign-in' }) shows welcome screen: #sign-in-check button, welcome title h1, primary text start setup
paint(view({ phase: 'sign-in', step: 1 }));
if (!$('sign-in-check') || $('sign-in-check').tagName !== 'BUTTON') throw new Error('sign-in-check button missing on sign-in phase');
const welcomeH1 = query(root(), 'h1');
if (!welcomeH1 || welcomeH1.textContent !== 'Welcome') throw new Error(`expected welcome title in h1, got ${welcomeH1?.textContent}`);
const setupPrimary = query(root(), 'button.primary');
if (!setupPrimary || setupPrimary.textContent.trim() !== 'start setup') throw new Error('primary button text is not start setup');
pass('painted phase sign-in renders welcome screen');

// Return to folder for the subsequent continue click
paint(view({ phase: 'folder', step: 2 }));

click('continue');
answer(view({ phase: 'setup', busy: true, error: 'busy-err' }));
if (!root().textContent.includes('busy-err')) throw new Error('busy reply hid the error');
if (!buttons().some(button => button.disabled)) throw new Error('busy reply left every button enabled');
pass('busy reply shows the error');

click('try again');
fail('visible-err');
if (!root().textContent.includes('visible-err')) throw new Error('rejected reply hid the error');
pass('rejected reply is visible');

click('try again');
const phases = [];
answer(view({ phase: 'mark', step: 3, busy: true, error: 'mark-busy' }));
phases.push(root().getAttribute('data-phase'));
paint(view({ phase: 'thinking', step: 4 }));
phases.push(root().getAttribute('data-phase'));
if (phases[0] !== 'mark' || phases[1] !== 'thinking') {
  throw new Error(`reply did not paint before the later flow (${phases.join(' -> ')})`);
}
pass('reply paints before a later flow');

paint(view({
  phase: 'thinking',
  step: 4,
  thinking_saved: true,
  thinking_choice: 'local',
  local_offered: true,
}));
if (!buttons().some(button => accessibleName(button) === 'Later')) throw new Error('saved choice missing Later');
click('Later');
const later = inbox.shift();
if (later?.args?.choice !== 'later') throw new Error(`Later posted ${JSON.stringify(later?.args)}`);
pass('saved choice can change to later');

const downloading = view({
  phase: 'thinking',
  step: 4,
  thinking_cancel: true,
  downloads: {
    thinking: { state: 'downloading', attempt_id: 'painted-a', bytes_done: 12, bytes_total: 40 },
  },
});
paint(downloading);
if (!root().textContent.includes('ThinkDl') || !root().textContent.includes('12 bytes of 40 bytes')) {
  throw new Error(`download card hid its label or formatted bytes (${root().textContent})`);
}
downloading.downloads.thinking.attempt_id = 'newer-b';
click('Cancel');
const cancel = inbox.shift();
if (cancel?.args?.attempt_id !== 'painted-a') throw new Error(`cancel posted ${cancel?.args?.attempt_id}`);
pass('cancel posts the painted attempt');

paint(view({ phase: 'home', step: 5, error: 'home-err' }));
if ($('main').hidden) throw new Error('home left the main window hidden');
if (!$('pane').textContent.includes('home-err')) throw new Error('home hid the error');
pass('home shows its error');

click('start');
await flush();
click('devices');
await flush();
click('pair a device');
await flush();
const pairing = $('pane').querySelector('.pairing');
if (!pairing) throw new Error('pairing dialog did not open');
const devices = buttons().find(button => button.textContent.trim() === 'devices');
if (devices?.getAttribute('aria-selected') !== 'true') throw new Error('devices pane was not selected');
paint(view({ phase: 'home', step: 5 }));
if ($('pane').querySelector('.pairing') !== pairing) throw new Error('a later home update replaced the pairing dialog');
if (devices.getAttribute('aria-selected') !== 'true') throw new Error('a later home update left the devices page');
pass('later home leaves the open page alone');

click('close');
await flush();
click('home');
await flush();

click('location');
await flush();
const diskRequest = inbox.shift();
if (diskRequest?.cmd !== 'diskUsage') throw new Error('location did not load');
send(diskRequest.id, true, { value: 64 });
await flush();
click('clear dashboard PIN');
click('cancel');
if (calls.some(call => call.cmd === 'resetDashboardPin')) throw new Error('cancel cleared the PIN');
click('clear dashboard PIN');
click('clear PIN');
const pinReset = inbox.shift();
if (pinReset?.cmd !== 'resetDashboardPin' || pinReset.args.expectedRoot !== 'C:\\journal') {
  throw new Error('confirmation did not bind the reset to the displayed local journal');
}
send(pinReset.id, true, { value: null });
await flush();
if (!$('pane').textContent.includes('dashboard PIN is off.')) throw new Error('missing PIN reset result');
click('home');
await flush();
pass('dashboard PIN recovery confirms the local journal');

// 1. unsaved capable thinking shows the local line and continue saves local
paint(view({
  phase: 'thinking',
  step: 4,
  thinking_capability: 'ok',
  thinking_download_bytes: 1500000,
  default_line: 'measured-line',
  thinking_saved: false,
  thinking_choice: null,
}));
const localBtn = buttons().find(b => accessibleName(b) === 'on this PC');
if (!localBtn) throw new Error('local button not found with accessible name "on this PC"');
if (!localBtn.textContent.includes('1.5 MB')) throw new Error('local button missing 1.5 MB');
if (root().textContent.includes('measured-line')) throw new Error('measured-line visible');
if (root().textContent.includes('Local lane')) throw new Error('Local lane visible');
if (!buttons().some(b => accessibleName(b) === 'Later')) throw new Error('Later not visible');
if (buttons().some(b => accessibleName(b) === 'Change')) throw new Error('Change button visible');
if (!buttons().some(b => accessibleName(b) === 'Continue')) throw new Error('Continue button not visible');
if (inbox.length !== 0) throw new Error(`inbox not empty: ${JSON.stringify(inbox)}`);
click('Continue');
const chosen = inbox.shift();
if (chosen?.cmd !== 'flow' || chosen?.args?.intent !== 'continue-thinking' || chosen?.args?.choice !== 'local') {
  throw new Error(`expected continue-thinking local, got: ${JSON.stringify(chosen)}`);
}
pass('unsaved capable thinking shows the local line and continue saves local');

// 2. unsaved capable thinking lists every choice
paint(view({
  phase: 'thinking',
  step: 4,
  thinking_capability: 'ok',
  thinking_download_bytes: 1500000,
  thinking_saved: false,
  thinking_choice: null,
}));
const choiceBtns = root().querySelectorAll('button.setup-choice');
const choiceIds = choiceBtns.map(b => b.getAttribute('data-choice-id'));
if (!choiceIds.includes('local') || !choiceIds.includes('spp') || !choiceIds.includes('byo')) {
  throw new Error(`expected local, spp, byo choices, got ${choiceIds.join(', ')}`);
}
if (!root().textContent.includes('model requests stay on this PC.')) throw new Error('the local row does not carry its this-PC description');
if (root().textContent.includes('local description')) throw new Error('the local row shows the shared description');
if (!root().textContent.includes('spp description')) throw new Error('spp description hidden before it is chosen');
if (!root().textContent.includes('byo description')) throw new Error('byo description hidden before it is chosen');
if (buttons().some(b => accessibleName(b) === 'Change')) throw new Error('Change button visible');
pass('unsaved capable thinking lists every choice');

// 3. unsaved blocked shows choose later
paint(view({
  phase: 'thinking',
  step: 4,
  thinking_capability: 'blocked',
  default_line: 'measured-line',
  thinking_saved: false,
  thinking_choice: null,
}));
if (!root().textContent.includes('Choose later')) throw new Error('choose_later text not visible');
if (root().textContent.includes('measured-line')) throw new Error('default_line visible');
if (buttons().some(b => accessibleName(b) === 'Continue')) throw new Error('Continue button visible');
if (buttons().some(b => accessibleName(b) === 'on this PC') || root().textContent.includes('Local lane')) throw new Error('local row visible');
if (!buttons().some(b => accessibleName(b) === 'Spp lane')) throw new Error('Spp lane not visible');
if (!buttons().some(b => accessibleName(b) === 'Byo lane')) throw new Error('Byo lane not visible');
if (!buttons().some(b => accessibleName(b) === 'Later')) throw new Error('Later not visible');
click('Later');
const laterMsg = inbox.shift();
if (laterMsg?.cmd !== 'flow' || laterMsg?.args?.intent !== 'continue-thinking' || laterMsg?.args?.choice !== 'later') {
  throw new Error(`expected continue-thinking later, got: ${JSON.stringify(laterMsg)}`);
}
pass('unsaved blocked shows choose later');

// 4. unsaved unknown shows choose later
paint(view({
  phase: 'thinking',
  step: 4,
  thinking_capability: 'unknown',
  default_line: 'measured-line',
  thinking_saved: false,
  thinking_choice: null,
}));
if (!root().textContent.includes('Choose later')) throw new Error('choose_later text not visible');
if (root().textContent.includes('measured-line')) throw new Error('default_line visible');
if (buttons().some(b => accessibleName(b) === 'Continue')) throw new Error('Continue button visible');
if (buttons().some(b => accessibleName(b) === 'on this PC') || root().textContent.includes('Local lane')) throw new Error('local row visible');
if (!buttons().some(b => accessibleName(b) === 'Spp lane')) throw new Error('Spp lane not visible');
if (!buttons().some(b => accessibleName(b) === 'Byo lane')) throw new Error('Byo lane not visible');
if (!buttons().some(b => accessibleName(b) === 'Later')) throw new Error('Later not visible');
paint(view({
  phase: 'thinking',
  step: 4,
  default_line: 'measured-line',
  thinking_saved: false,
  thinking_choice: null,
}));
if (buttons().some(b => accessibleName(b) === 'on this PC') || root().textContent.includes('Local lane')) {
  throw new Error('missing thinking_capability admitted local row');
}
pass('unsaved unknown shows choose later');

// 5. saved local spp byo and later name themselves
const savedCases = [
  { id: 'local', label: 'on this PC' },
  { id: 'spp', label: 'Spp lane' },
  { id: 'byo', label: 'Byo lane' },
  { id: 'later', label: 'Later' },
];
for (const sc of savedCases) {
  paint(view({
    phase: 'thinking',
    step: 4,
    thinking_saved: true,
    thinking_choice: sc.id,
  }));
  if (sc.id === 'local') {
    if (!buttons().some(b => accessibleName(b) === 'on this PC')) throw new Error('local visible name is not on this PC');
    if (root().textContent.includes('Local lane')) throw new Error('Local lane is visible');
  } else if (sc.id === 'spp' || sc.id === 'byo') {
    if (!buttons().some(b => accessibleName(b) === sc.label)) throw new Error(`${sc.id} label not visible`);
  }
  if (!buttons().some(b => accessibleName(b) === 'Later')) {
    throw new Error(`${sc.id} missing Later button without Change click`);
  }
}
paint(view({
  phase: 'thinking',
  step: 4,
  thinking_saved: true,
  thinking_choice: 'local',
  thinking_capability: 'blocked',
}));
const localSavedBlocked = buttons().find(b => b.getAttribute('data-choice-id') === 'local');
if (!localSavedBlocked || localSavedBlocked.getAttribute('aria-checked') !== 'true') {
  throw new Error('saved local with blocked capability did not retain aria-checked=true');
}
pass('saved local spp byo and later name themselves');

// 6. proposed null does not commit
paint(view({
  phase: 'mark',
  step: 3,
  mark: { proposal_id: 'prop-1', render: null, state: 'proposed' },
}));
click('Keep');
if (inbox.some(m => m.args?.intent === 'continue-mark' || m.args?.intent === 'commit-mark')) throw new Error('null render committed');
pass('proposed null does not commit');

// 7. empty mark does not commit
paint(view({
  phase: 'mark',
  step: 3,
  mark: { proposal_id: 'prop-1', render: {}, state: 'proposed' },
}));
click('Keep');
if (inbox.some(m => m.args?.intent === 'continue-mark' || m.args?.intent === 'commit-mark')) throw new Error('empty mark committed');
pass('empty mark does not commit');

// 8. malformed mark does not commit
const badMarks = [
  { words: ['only-one'], icon1: { svg: '<path d="M1 1L5 5"/>', color: { name: 'c', hex: '#112233' }, rot: 0 }, icon2: { svg: '<circle cx="1" cy="1" r="1"/>', color: { name: 'c', hex: '#445566' }, rot: 0 } },
  { words: ['bad', 'hex'], icon1: { svg: '<path d="M1 1L5 5"/>', color: { name: 'c', hex: 'not-hex' }, rot: 0 }, icon2: { svg: '<circle cx="1" cy="1" r="1"/>', color: { name: 'c', hex: '#445566' }, rot: 0 } },
  { words: ['empty', 'color'], icon1: { svg: '<path d="M1 1L5 5"/>', color: { name: '', hex: '#112233' }, rot: 0 }, icon2: { svg: '<circle cx="1" cy="1" r="1"/>', color: { name: 'c', hex: '#445566' }, rot: 0 } },
];
for (const bm of badMarks) {
  paint(view({
    phase: 'mark',
    step: 3,
    mark: { proposal_id: 'prop-1', render: bm, state: 'proposed' },
  }));
  click('Keep');
  if (inbox.some(m => m.args?.intent === 'continue-mark' || m.args?.intent === 'commit-mark')) throw new Error('bad mark committed');
}
pass('malformed mark does not commit');

// 9. literal mark shows both glyphs and both words and commits the painted id
const validRender = {
  words: ['oak', 'river'],
  icon1: { svg: '<path d="M1 1L5 5"/>', color: { name: 'c1', hex: '#112233' }, rot: 0 },
  icon2: { svg: '<circle cx="1" cy="1" r="1"/>', color: { name: 'c2', hex: '#445566' }, rot: 45 },
};
paint(view({
  phase: 'mark',
  step: 3,
  mark: { proposal_id: 'prop-painted-id', render: validRender, state: 'proposed' },
}));
if (!root().textContent.includes('oak') || !root().textContent.includes('river')) {
  throw new Error('words oak and river not visible');
}
if (!query(root(), 'path') || !query(root(), 'circle')) {
  throw new Error('path and circle not in card');
}
click('Keep');
const commitMsg = inbox.shift();
if (commitMsg?.cmd !== 'flow' || commitMsg?.args?.intent !== 'continue-mark' || commitMsg?.args?.proposal_id !== 'prop-painted-id' || commitMsg?.args?.name !== 'Ada') {
  throw new Error(`continue-mark did not post painted id and name: ${JSON.stringify(commitMsg)}`);
}
pass('literal mark shows both glyphs and both words and commits the painted id');

// 10. mark whose glyphs strip does not commit
const stripRender = {
  words: ['oak', 'river'],
  icon1: { svg: '<g></g>', color: { name: 'c1', hex: '#112233' }, rot: 0 },
  icon2: { svg: '<script></script>', color: { name: 'c2', hex: '#445566' }, rot: 45 },
};
paint(view({
  phase: 'mark',
  step: 3,
  mark: { proposal_id: 'prop-strip', render: stripRender, state: 'proposed' },
}));
click('Keep');
if (inbox.some(m => m.args?.intent === 'continue-mark' || m.args?.intent === 'commit-mark')) throw new Error('stripped mark committed');
pass('mark whose glyphs strip does not commit');
for (const svg of ['<path/>', '<path d=""/>', '<path d="M0 0"/>', '<circle r="0"/>']) {
  paint(view({ phase: 'mark', step: 3,
    mark: { proposal_id: 'empty-glyph', state: 'proposed', render: {
      ...validRender, icon1: { ...validRender.icon1, svg },
    } },
  }));
  click('Keep');
  if (inbox.some(m => m.args?.intent === 'continue-mark' || m.args?.intent === 'commit-mark')) throw new Error(`empty geometry committed: ${svg}`);
}
pass('empty geometry never enables commit');
const catalog = JSON.parse(readFileSync(join(here, '../../solstone-core-sol-link/assets/mark_assets/glyphs.json'), 'utf8'));
const markModule = await import('../ui/mark.js');
if (!catalog.drum) throw new Error('catalog control missing drum');
// A browser measures a path in an unrendered parsed document, and throws for
// every other shape.
DomElement.prototype.getTotalLength = function getTotalLength() {
  if (this.localName !== 'path') throw new Error('InvalidStateError');
  return this.getAttribute('d') ? 1 : 0;
};
for (const [name, svg] of Object.entries(catalog)) {
  const render = { ...validRender,
    icon1: { ...validRender.icon1, svg }, icon2: { ...validRender.icon2, svg },
  };
  if (!markModule.displayableMark(render)) throw new Error(`catalog glyph rejected: ${name}`);
  const card = document.createElement('div');
  markModule.renderMarkCard(card, render);
  const expected = new DOMParser().parseFromString(`<svg>${svg}</svg>`, 'image/svg+xml').documentElement.children;
  for (const tag of ['path', 'circle', 'rect', 'line', 'polyline', 'polygon', 'ellipse']) {
    const originals = [...expected].filter(shape => shape.localName === tag);
    const copies = [...card.querySelectorAll(tag)];
    if (copies.length !== originals.length * 2) throw new Error(`catalog shapes changed: ${name}/${tag}`);
    if (tag === 'path' && copies.some((shape, index) => shape.getAttribute('d') !== originals[index % originals.length].getAttribute('d'))) {
      throw new Error(`catalog path changed: ${name}`);
    }
  }
}
delete DomElement.prototype.getTotalLength;
pass('unchanged canonical catalog keeps every drawing shape and path');

paint(view({ phase: 'mark', step: 3, busy: true,
  mark: { proposal_id: null, state: 'unavailable', render: null },
}));
if (!query(root(), 'progress')) throw new Error('first mark creation has no loading indicator');
if (root().textContent.includes('mark-err')) throw new Error('first mark creation shows the expected absence as an error');
pass('first mark creation stays loading');


// 11. committed identity sets the icon
const identityMark = {
  words: ['mountain', 'sky'],
  icon1: { svg: '<path d="M 1 1 L 8 8"/>', color: { name: 'blue', hex: '#112233' }, rot: 0 },
  icon2: { svg: '<circle cx="1" cy="1" r="1"/>', color: { name: 'teal', hex: '#445566' }, rot: 45 },
};
identityPlan.push({
  committed: true,
  instance_id: 'inst-1',
  mark: identityMark,
});
statusPlan.push(statusBody('running', true));
paint(view({ phase: 'home', step: 5 }));
window.journalApp.receive({ type: 'shown' });
await flush();
if (!setIconCalls.some(c => JSON.stringify(c.mark) === JSON.stringify(identityMark))) {
  throw new Error('setIcon not called with identityMark');
}
if (!$('pane').textContent.includes('mountain') || !$('pane').textContent.includes('sky')) {
  throw new Error('identity words not in card');
}
if (!query($('pane'), '.mark-confirmed')) {
  throw new Error('.mark-confirmed node missing');
}
pass('committed identity sets the icon');

// 12. neutral identity does not confirm the cached mark
const setIconCountBefore = setIconCalls.length;
identityPlan.push({ committed: false, instance_id: null, mark: null });
statusPlan.push(statusBody('running', true));
window.journalApp.receive({ type: 'shown' });
await flush();
if (setIconCalls.length !== setIconCountBefore) throw new Error('new setIcon called on neutral identity');
if ($('pane').textContent.includes('cached') || $('pane').textContent.includes('seed')) {
  throw new Error('cached words shown on neutral identity');
}
if (query($('pane'), '.mark-confirmed')) throw new Error('.mark-confirmed shown on neutral identity');
pass('neutral identity does not confirm the cached mark');

// 13. a committed mark that can't be drawn, with none saved, shows unavailable
identityPlan.push({ committed: true, instance_id: 'inst-2', mark: null });
statusPlan.push(statusBody('running', true));
window.journalApp.receive({ type: 'shown' });
await flush();
if (setIconCalls.length !== setIconCountBefore) throw new Error('new setIcon called on malformed identity');
if ($('pane').textContent.includes('cached') || $('pane').textContent.includes('seed')) {
  throw new Error('cached words shown on malformed identity');
}
if (query($('pane'), '.mark-confirmed')) throw new Error('.mark-confirmed shown on malformed identity');
if (!query($('pane'), '.mark-chip.unavailable')) throw new Error('malformed identity with no saved mark did not show unavailable');
pass('malformed identity with no saved mark shows unavailable');

// 14. a failed read, with no mark saved, shows unavailable
identityPlan.push({ fail: 'convey failed' });
statusPlan.push(statusBody('running', true));
window.journalApp.receive({ type: 'shown' });
await flush();
if (setIconCalls.length !== setIconCountBefore) throw new Error('new setIcon called on failed identity');
if ($('pane').textContent.includes('cached') || $('pane').textContent.includes('seed')) {
  throw new Error('cached words shown on failed identity');
}
if (query($('pane'), '.mark-confirmed')) throw new Error('.mark-confirmed shown on failed identity');
if (!query($('pane'), '.mark-chip.unavailable')) throw new Error('failed identity with no saved mark did not show unavailable');
if (query($('pane'), '.mark-chip.generic')) throw new Error('failed identity painted the no-identity-yet mark');
pass('failed identity with no saved mark shows unavailable');

// 14a. a failed or undrawable read keeps a saved mark
identityPlan.push({ committed: true, instance_id: 'inst-1', mark: identityMark });
statusPlan.push(statusBody('running', true));
window.journalApp.receive({ type: 'shown' });
await flush();
for (const [name, read] of [
  ['failed', { fail: 'convey failed' }],
  ['undrawable', { committed: true, instance_id: 'inst-1', mark: null }],
]) {
  identityPlan.push(read);
  statusPlan.push(statusBody('running', true));
  window.journalApp.receive({ type: 'shown' });
  await flush();
  if (!$('pane').textContent.includes('mountain')) throw new Error(`${name} read dropped the saved mark`);
  if (query($('pane'), '.mark-chip.unavailable')) throw new Error(`${name} read marked a saved mark unavailable`);
}
pass('failed or undrawable read keeps a saved mark');

// 14b. no identity at all still shows the no-identity-yet mark
identityPlan.push({ committed: false, instance_id: null, mark: null });
statusPlan.push(statusBody('running', true));
window.journalApp.receive({ type: 'shown' });
await flush();
if (!query($('pane'), '.mark-chip.generic')) throw new Error('no identity did not show the generic mark');
pass('no identity still shows the generic mark');

// 15. thinking focus survives a progress repaint
paint(view({
  phase: 'thinking',
  step: 4,
  thinking_capability: 'ok',
  thinking_download_bytes: 1000000,
  thinking_saved: false,
  thinking_choice: null,
}));
const sppBtn = buttons().find(b => b.getAttribute('data-choice-id') === 'spp');
if (!sppBtn) throw new Error('spp button not found');
sppBtn.focus();
pressEnter();
const chooseSpp = inbox.shift();
if (chooseSpp?.args?.intent !== 'choose-thinking' || chooseSpp?.args?.choice !== 'spp') {
  throw new Error(`expected choose-thinking spp, got ${JSON.stringify(chooseSpp)}`);
}
paint(view({
  phase: 'thinking',
  step: 4,
  thinking_capability: 'ok',
  thinking_download_bytes: 1000000,
  thinking_saved: true,
  thinking_choice: 'spp',
}));
const sppAfter = buttons().find(b => b.getAttribute('data-choice-id') === 'spp');
if (document.activeElement !== sppAfter || sppAfter.getAttribute('aria-checked') !== 'true') {
  throw new Error(`expected focus on spp row with aria-checked true, active is ${document.activeElement?.getAttribute?.('data-focus-key')}`);
}
paint(view({
  phase: 'thinking',
  step: 4,
  thinking_capability: 'ok',
  thinking_download_bytes: 2000000,
  thinking_saved: true,
  thinking_choice: 'spp',
}));
const sppAfterDlChange = buttons().find(b => b.getAttribute('data-choice-id') === 'spp');
if (document.activeElement !== sppAfterDlChange) {
  throw new Error(`focus lost on spp row after thinking_download_bytes change`);
}
pass('thinking focus survives a progress repaint');

// 16. home focus survives a background repaint
paint(view({ phase: 'home', step: 5 }));
statusPlan.push(statusBody('not-running', false));
window.journalApp.receive({ type: 'shown' });
await flush();
const startBtn = buttons().find(b => b.textContent.trim() === 'start');
if (!startBtn) throw new Error('start button not found');
startBtn.focus();
paint(view({ phase: 'home', step: 5 }));
if (document.activeElement?.textContent.trim() !== 'start') {
  throw new Error(`focus lost on home repaint: active is ${document.activeElement?.tagName}`);
}
pass('home focus survives a background repaint');

// 17. a step change focuses the new heading
paint(view({ phase: 'mark', step: 3 }));
if (document.activeElement?.tagName !== 'H1') {
  throw new Error(`phase change did not focus H1, focused: ${document.activeElement?.tagName}`);
}
pass('a step change focuses the new heading');

// 18. a removed thinking control is not focused
paint(view({
  phase: 'thinking',
  step: 4,
  thinking_cancel: true,
  downloads: { thinking: { state: 'downloading', attempt_id: 'att-1', bytes_done: 5, bytes_total: 50 } },
}));
const cancelBtn = buttons().find(b => b.textContent.trim() === 'Cancel');
if (!cancelBtn) throw new Error('Cancel button not found');
cancelBtn.focus();
paint(view({
  phase: 'thinking',
  step: 4,
  thinking_cancel: false,
  downloads: {},
}));
if (document.activeElement === cancelBtn || document.activeElement?.tagName === 'H1') {
  throw new Error(`removed control focused or stole heading: ${document.activeElement?.tagName}`);
}
pass('a removed thinking control is not focused');

// 19. mark thinking and home show retry when authority is clear
flowPlan.push({ manual: true });
paint(view({
  phase: 'mark',
  step: 3,
  authoritative: false,
  mark: { proposal_id: 'prop-auth', render: validRender, state: 'proposed' },
}));
if (!buttons().some(b => b.textContent.trim() === 'try again')) throw new Error('mark missing try again on unauthoritative');
click('Keep');
if (inbox.some(m => m.args?.intent === 'continue-mark' || m.args?.intent === 'commit-mark')) throw new Error('unauthoritative mark committed');
click('try again');
const retryMarkMsg = inbox.shift();
if (retryMarkMsg?.cmd !== 'flow' || retryMarkMsg?.args?.intent !== 'retry-state') {
  throw new Error(`try again did not post retry-state: ${JSON.stringify(retryMarkMsg)}`);
}

flowPlan.push({ manual: true });
paint(view({
  phase: 'thinking',
  step: 4,
  authoritative: false,
  thinking_saved: false,
  thinking_capability: 'ok',
  local_offered: true,
  default_line: 'line',
}));
if (!buttons().some(b => b.textContent.trim() === 'try again')) throw new Error('thinking missing try again on unauthoritative');
click('Continue');
if (inbox.some(m => ['choose-thinking', 'continue-thinking'].includes(m.args?.intent))) throw new Error('unauthoritative thinking action posted');
click('try again');
const retryThinkMsg = inbox.shift();
if (retryThinkMsg?.cmd !== 'flow' || retryThinkMsg?.args?.intent !== 'retry-state') {
  throw new Error(`try again did not post retry-state: ${JSON.stringify(retryThinkMsg)}`);
}

flowPlan.push({ manual: true });
paint(view({
  phase: 'home',
  step: 5,
  authoritative: false,
}));
if (!buttons().some(b => b.textContent.trim() === 'try again')) throw new Error('home missing try again on unauthoritative');
click('try again');
const retryHomeMsg = inbox.shift();
if (retryHomeMsg?.cmd !== 'flow' || retryHomeMsg?.args?.intent !== 'retry-state') {
  throw new Error(`try again did not post retry-state: ${JSON.stringify(retryHomeMsg)}`);
}
pass('mark thinking and home show retry when authority is clear');

await flush(); // let the preceding Home refresh settle before a new showing

// 20. stopped registration can start
const callsCountBefore20 = calls.length;
statusPlan.push(statusBody('stopped', true));
window.journalApp.receive({ type: 'shown' });
await flush();
paint(view({ phase: 'opening' }));
if ($('main').hidden) throw new Error('main is hidden');
if (!buttons().some(b => b.textContent.trim() === 'start')) throw new Error('start button not visible');
if (root().getAttribute('data-phase') === 'home') throw new Error('phase is home');
const newCalls20 = calls.slice(callsCountBefore20);
if (newCalls20.some(c => c.cmd === 'open' || (c.cmd === 'flow' && c.args?.intent === 'start-setup'))) {
  throw new Error('called open or start-setup');
}
pass('stopped registration can start');

// 21. failed start is visible
startPlan.push({ fail: 'start daemon failed' });
click('start');
await flush();
if (!$('pane').textContent.includes('start daemon failed')) throw new Error('start error not visible in pane');
if (inbox.some(m => m.args?.intent === 'retry-state')) throw new Error('failed start posted retry-state');
pass('failed start is visible');

// A successful Start with a failed readback can recover without another Start.
{
  const start = calls.length;
  startPlan.push({ status_error: 'scheduler readback' });
  flowPlan.push({ value: view({ phase: 'opening', resting: true }) });
  click('start');
  await flush();
  const notice = $('pane').querySelector('[data-notice="status"]');
  if (!notice?.querySelector('details')?.textContent.includes('scheduler readback')) {
    throw new Error('service readback became a raw action error');
  }
  statusPlan.push(statusBody('stopped', true));
  notice.querySelector('button').click();
  await flush();
  if (calls.slice(start).filter(c => c.cmd === 'start').length !== 1 ||
      $('pane').querySelector('[data-notice="status"]')) throw new Error('retry repeated Start');
}

// 22. started registration reconciles to the incomplete step
flowPlan.push({ manual: true });
startPlan.push(statusBody('running', true));
click('start');
await flush();
const startMsg = inbox.shift();
if (startMsg?.cmd !== 'flow' || startMsg?.args?.intent !== 'retry-state') {
  throw new Error(`expected retry-state after start, got: ${JSON.stringify(startMsg)}`);
}
send(startMsg.id, true, { value: view({ phase: 'mark', step: 3 }) });
await flush();
if (!visible($('firstrun')) || root().getAttribute('data-phase') !== 'mark') {
  throw new Error('firstrun did not show mark');
}
if (calls.some(c => c.cmd === 'open')) throw new Error('open called');
pass('started registration reconciles to the incomplete step');

// 23. started registration reconciles to home
const callsCountBefore23 = calls.length;
statusPlan.push(statusBody('stopped', true));
$('main').hidden = false;
window.journalApp.receive({ type: 'shown' });
await flush();
paint(view({ phase: 'opening' }));
flowPlan.push({ manual: true });
startPlan.push(statusBody('running', true));
click('start');
await flush();
const startHomeMsg = inbox.shift();
if (startHomeMsg?.cmd !== 'flow' || startHomeMsg?.args?.intent !== 'retry-state') {
  throw new Error(`expected retry-state after start, got: ${JSON.stringify(startHomeMsg)}`);
}
send(startHomeMsg.id, true, { value: view({ phase: 'home', step: 5 }) });
await flush();
if ($('main').hidden) throw new Error('main not shown after reconciling to home');
const newCalls23 = calls.slice(callsCountBefore23);
if (newCalls23.some(c => c.cmd === 'open' || (c.cmd === 'flow' && c.args?.intent === 'start-setup'))) {
  throw new Error('called open or start-setup');
}
pass('started registration reconciles to home');

// 24. fresh setup refreshes status before the home action
paint(view({ phase: 'setup', setup_running: true }));
statusPlan.push({
  service: { installed: true, port: 5016, starts_at_sign_in: false, journal: 'C:\\journal', running: true },
  set_up: true,
  answering: true,
  display: 'running',
  about: 'about',
  base: 'http://127.0.0.1:5016',
});
paint(view({ phase: 'home', step: 5 }));
await flush();
const journalAction = buttons().find(b => b.getAttribute('data-intent') === 'open-journal');
if (!journalAction) {
  throw new Error('fresh status did not expose the existing journal-open action');
}
pass('fresh setup refreshes status before the home action');

// 24b. a page no browser ever asked for: home says so, and offers it again
{
  const notice = () => $('pane').querySelector('[data-notice="page-unopened"]');
  const spoken = () => $('announcer').textContent;
  const ordinary = () => $('pane').querySelector('[data-intent="open-journal"]');
  const opens = () => calls.filter(c => c.cmd === 'flow' && c.args?.intent === 'open-journal').length;
  if (notice() || spoken()) throw new Error('home says a page never opened before anyone asked for it');

  statusPlan.push({ fail: 'scheduler stalled' });
  window.journalApp.receive({ type: 'shown' });
  await flush();
  const failure = $('pane').querySelector('[data-notice="status"]');
  const detail = failure?.querySelector('details');
  if (!detail?.textContent.includes('scheduler stalled') || detail.open || !ordinary()) {
    throw new Error('scheduler failure lost the diagnosis or blocked Open');
  }
  statusPlan.push(statusBody('running', true));
  failure.querySelector('button').click();
  await flush();
  if ($('pane').querySelector('[data-notice="status"]') || !ordinary()) {
    throw new Error('status failure stuck after retry');
  }

  // Hold the state reply while a separate scheduler check recovers.
  const waiting = view({ phase: 'home', step: 5, retry_read: true });
  paint(waiting);
  statusPlan.push({ fail: 'still waiting' });
  window.journalApp.receive({ type: 'shown' });
  await flush();
  const start = calls.length;
  flowPlan.push({ manual: true });
  statusPlan.push({ fail: 'again' }, statusBody('running', true));
  await pollStatus();
  await pollStatus();
  const attempts = calls.slice(start);
  const reads = attempts.filter(c => c.cmd === 'flow');
  if (reads.length !== 1 || reads[0].args.intent !== 'retry-state' ||
      attempts.filter(c => c.cmd === 'status').length !== 2 || $('pane').querySelector('[data-notice="status"]')) {
    throw new Error('state and scheduler checks blocked or duplicated each other');
  }
  const held = inbox.pop();
  send(held.id, true, { value: view({ phase: 'home', step: 5 }) });
  await flush();

  // The browser covers this window when the word arrives: shown now, spoken when the owner comes back.
  const before = opens();
  windowFocused = false;
  paint(view({ phase: 'home', step: 5, page_never_opened: true }));
  if (!notice() || !ordinary()) throw new Error('home did not add the notice beside the ordinary action');
  if (spoken()) throw new Error('the notice was spoken to a window nobody is at');
  windowFocused = true;
  for (const { event, handler } of windowListeners) if (event === 'focus') handler();
  if (!spoken()) throw new Error('the notice was not spoken when the owner came back');
  if (opens() !== before) throw new Error('the page was opened without a press');

  const again = notice().querySelector('[data-intent="open-page-again"]');
  again.focus();
  again.click();
  if (opens() !== before + 1) throw new Error('the notice did not ask for the page again');
  paint(view({ phase: 'home', step: 5, page_pending: true }));
  if (!$('pane').querySelector('[data-notice="page-pending"]')) throw new Error('silent page retry');
  paint(view({ phase: 'home', step: 5, page_error: 'dispatch failed' }));
  const failed = $('pane').querySelector('[data-notice="page-error"]');
  if (!failed?.querySelector('details')?.textContent.includes('dispatch failed') ||
      !failed.querySelector('[data-intent="open-page-again"]') || opens() !== before + 1) {
    throw new Error('page failure lost its retry or opened on its own');
  }
  paint(view({ phase: 'home', step: 5, page_never_opened: false }));
  if (notice() || spoken()) throw new Error('the notice outlived a new press');
  if (document.activeElement !== ordinary()) throw new Error('focus was lost with the notice');
}
pass('home offers a page that never opened, and opens nothing by itself');

// 25. registered sign-in readback is not the first status
const lastSyncCall = [...calls].reverse().find(c => c.cmd === 'syncSignInLaunch');
if (!lastSyncCall || lastSyncCall.args?.on !== false) {
  throw new Error(`expected syncSignInLaunch with on: false, got: ${JSON.stringify(lastSyncCall)}`);
}
pass('registered sign-in readback is not the first status');

// 26. run entry failure is visible and retry only updates the app run entry
syncPlan.push({ fail: 'sync run entry failed' });
paint(view({ phase: 'setup', setup_running: true }));
statusPlan.push({
  service: { installed: true, port: 5016, starts_at_sign_in: true, journal: 'C:\\journal', running: true },
  set_up: true,
  answering: true,
  display: 'running',
  about: 'about',
  base: 'http://127.0.0.1:5016',
});
paint(view({ phase: 'home', step: 5 }));
await flush();
if (!$('pane').textContent.includes('sync run entry failed')) {
  throw new Error('sync failure not visible in pane');
}
const callsBeforeRetry = calls.length;
statusPlan.push(statusBody('running', true));
click('try again');
await flush();
const retryCalls = calls.slice(callsBeforeRetry);
if (retryCalls.length < 2 || retryCalls[0].cmd !== 'status' || retryCalls[1].cmd !== 'syncSignInLaunch') {
  throw new Error(`retry calls expected status then syncSignInLaunch, got: ${JSON.stringify(retryCalls)}`);
}
if (retryCalls.some(c => ['signIn', 'start-setup', 'open'].includes(c.cmd))) {
  throw new Error('prohibited command in retry calls');
}
pass('run entry failure is visible and retry only updates the app run entry');

// 27. Finishing setup only retries the read, even if Home keeps repainting.
{
  const realTimeout = globalThis.setTimeout;
  const beforeWatch = globalThis.setInterval;
  const beforeClear = globalThis.clearInterval;
  const watches = new Set();
  globalThis.setInterval = fn => { watches.add(fn); return fn; };
  globalThis.clearInterval = timer => {
    if (!watches.delete(timer)) beforeClear(timer);
  };
  const pauses = [];
  const realClearTimeout = globalThis.clearTimeout;
  globalThis.setTimeout = fn => { pauses.push(fn); return fn; };
  globalThis.clearTimeout = timer => {
    const index = pauses.indexOf(timer);
    if (index >= 0) pauses.splice(index, 1);
    else realClearTimeout(timer);
  };
  const advance = async () => {
    await flush();
    if (pauses.length !== 1 || watches.size || visible($('main'))) throw new Error('expected one pending retry before Home');
    pauses.shift()();
    await flush();
  };
  const begin = () => paint(view({ phase: 'setup', setup_running: true }));
  const home = () => paint(view({ phase: 'home', watch_downloads: true }));
  const failure = { fail: 'task control exchange timed out' };
  const stopped = statusBody('stopped', true);
  stopped.service.starts_at_sign_in = false;
  const count = cmd => calls.slice(start).filter(c => c.cmd === cmd).length;
  let start = calls.length;
  begin();
  statusPlan.push(failure, failure, stopped);
  home();
  await advance();
  home();
  await advance();
  if (!visible($('main')) || $('pane').querySelector('[data-intent="open-journal"]') ||
      count('status') !== 3 || count('syncSignInLaunch') !== 1 ||
      calls.slice(start).find(c => c.cmd === 'syncSignInLaunch').args.on !== false ||
      $('pane').textContent.includes(failure.fail)) throw new Error('did not land from fresh stopped status');
  if (calls.slice(start).some(c => !['status', 'syncSignInLaunch'].includes(c.cmd))) {
    throw new Error('replayed an action while recovering');
  }
  if (watches.size !== 1) throw new Error('download watch did not restart');
  paint(view({ phase: 'home' }));
  pass('two failed reads then fresh stopped status and a single sign-in sync');

  begin();
  start = calls.length;
  statusPlan.push(failure, statusBody('running', true));
  home();
  await advance();
  if (!visible($('main')) || !$('pane').querySelector('[data-intent="open-journal"]') ||
      count('status') !== 2 || count('syncSignInLaunch') !== 1) throw new Error('transient failure stranded setup');
  pass('one failed read then automatic Home');

  begin();
  start = calls.length;
  window.journalApp.receive({ type: 'status', status: {
    ...statusBody('running', true),
    folders: { return_journal: { path: 'prior', confirm_body: 'switch' } },
  } });
  statusPlan.push(failure, failure, { fail: 'last failure' });
  home();
  await advance();
  await advance();
  home();
  await flush();
  if (!visible(root()) || visible($('main')) || !root().querySelector('details')?.textContent.includes('last failure') ||
      pauses.length !== 1 || count('status') !== 3 || calls.length !== start + 3) {
    throw new Error('persistent failure lost its retry, detail or setup context');
  }
  root().querySelector('[data-setup-action="return-journal"]').click();
  const confirm = () => root().querySelector('[data-confirm="return-journal"]');
  await advance();
  if (!confirm() || pauses.length !== 1) throw new Error('confirmation consumed the retry');
  confirm().querySelector('button').click();
  if (confirm() || watches.size || count('status') !== 3) throw new Error('return confirmation restarted status');
  let pending;
  statusPlan.push(id => { pending = id; });
  const retry = root().querySelector('button.primary');
  retry.click();
  retry.click();
  home();
  await flush();
  if (count('status') !== 4 || !pending) throw new Error('manual retry was not single flight');
  send(pending, true, { value: statusBody('running', true) });
  await flush();
  if ($('main').hidden || count('syncSignInLaunch') !== 1 || count('flow') || count('open') ||
      count('start') || count('setup')) throw new Error('manual retry replayed setup or failed to land');
  if (pauses.length) throw new Error('manual retry left a timer');
  pass('persistent failure, repaints and manual retry');

  begin();
  start = calls.length;
  statusPlan.push(failure, failure, failure, failure, stopped);
  home();
  for (let i = 0; i < 4; i++) await advance();
  if (!visible($('main')) || pauses.length || count('status') !== 5 ||
      count('syncSignInLaunch') !== 1 || calls.length !== start + 6) {
    throw new Error('automatic recovery gave up or replayed setup');
  }
  paint(view({ phase: 'home' }));

  for (const ok of [true, false]) {
    begin();
    start = calls.length;
    statusPlan.push(id => { pending = id; });
    home();
    paint(view({ phase: 'folder', step: 2 }));
    send(pending, ok, ok ? { value: stopped } : { error: 'obsolete' });
    await flush();
    if (root().getAttribute('data-phase') !== 'folder' || visible($('main')) ||
        pauses.length || count('syncSignInLaunch')) throw new Error('obsolete status affected a new phase');
  }
  globalThis.setInterval = beforeWatch;
  globalThis.clearInterval = beforeClear;
  globalThis.setTimeout = realTimeout;
  globalThis.clearTimeout = realClearTimeout;
  begin();
  statusPlan.push(statusBody('running', true));
  paint(view({ phase: 'home' }));
  await flush();
  pass('superseded Home ignores late results');
}

// 28. continue in solstone app and download offer
paint(view({ phase: 'home', step: 5, authoritative: true }));
await flush();
if (calls.some(c => c.cmd === 'flow' && c.args?.intent === 'continue-solstone')) {
  throw new Error('found prior continue-solstone call');
}
const homeButtons = document.querySelectorAll('button');
const continueBtn = homeButtons.find(b => b.getAttribute('data-intent') === 'continue-solstone');
if (!continueBtn) throw new Error('continue-solstone button not found');
const callsBeforeContinue = calls.length;
continueBtn.click();
await flush();
const continueCalls = calls.slice(callsBeforeContinue);
const continueCall = continueCalls.find(c => c.cmd === 'flow' && c.args?.intent === 'continue-solstone');
if (!continueCall) {
  throw new Error(`expected continue-solstone call, got: ${JSON.stringify(continueCalls)}`);
}

for (const admission of [{authoritative:false}, {authoritative:true, busy:true}]) {
  paint(view({phase:'home', step:5, ...admission}));
  await flush();
  const unavailable = document.querySelectorAll('button').find(b => b.getAttribute('data-intent') === 'continue-solstone');
  if (!unavailable?.disabled) throw new Error('continuation available without current idle authority');
}

const callsBeforePaint = calls.length;
paint(view({ phase: 'home', step: 5 }));
await flush();
const paintCalls = calls.slice(callsBeforePaint);
if (paintCalls.some(c => c.cmd === 'open')) {
  throw new Error(`paint triggered open call: ${JSON.stringify(paintCalls)}`);
}

paint(view({ phase: 'home', step: 5, solstone_download: true }));
await flush();
const dlButtons = document.querySelectorAll('button');
const downloadBtn = dlButtons.find(b => b.getAttribute('data-intent') === 'download-solstone');
if (!downloadBtn) throw new Error('download-solstone button not found');
const callsBeforeDl = calls.length;
downloadBtn.click();
await flush();
const dlCalls = calls.slice(callsBeforeDl);
const dlCall = dlCalls.find(c => c.cmd === 'flow' && c.args?.intent === 'download-solstone');
if (!dlCall) {
  throw new Error(`expected download-solstone call, got: ${JSON.stringify(dlCalls)}`);
}
if (dlCall.args?.url != null || dlCall.args?.path != null || dlCall.args?.exe != null) {
  throw new Error(`download call contained prohibited args: ${JSON.stringify(dlCall.args)}`);
}

click('devices');
await flush();
const deviceButtons = document.querySelectorAll('button');
const thisPcBtn = deviceButtons.find(b => b.getAttribute('data-pairing') === 'this-pc');
if (!thisPcBtn) throw new Error('this-pc button not found');
const callsBeforeThisPc = calls.length;
thisPcBtn.click();
await flush();
const thisPcCalls = calls.slice(callsBeforeThisPc);
const pairStartCall = thisPcCalls.find(c => c.cmd === 'convey' && c.args?.path === '/app/network/pair-start');
if (!pairStartCall || pairStartCall.args?.body?.same_machine !== true) {
  throw new Error(`expected convey pair-start with same_machine: true, got: ${JSON.stringify(thisPcCalls)}`);
}
if (thisPcCalls.some(c => c.cmd === 'flow' && c.args?.intent === 'continue-solstone')) {
  throw new Error('this-pc click added continue-solstone call');
}
pass('continue in solstone app and download offer');

// A used link keeps the journal's mark up while the device asks, and offers to unpair it.
pairingStatusAnswer = { present: true, used: true, device: { cid: 'sha256:new-device', display_label: 'studio' } };
const pairingTick = [...intervals.values()].at(-1);
await pairingTick();
await pairingTick();
await flush();
const pairedPane = $('pane').querySelector('.pairing');
if (!pairedPane) throw new Error('the pairing view closed when a device arrived');
if (!pairedPane.querySelector('.mark-card') && !pairedPane.querySelector('[class*="mark"]')) {
  throw new Error('the mark left the pairing view when a device arrived');
}
if (!pairedPane.querySelector('[data-pairing="paired-note"]')) throw new Error('no note about answering on the device');
const unpairBtn = pairedPane.querySelector('[data-pairing="unpair"]');
if (!unpairBtn) throw new Error('no way to unpair the device that just arrived');
const callsBeforeUnpair = calls.length;
unpairBtn.click();
await flush();
await flush();
const unpairCall = calls.slice(callsBeforeUnpair).find(c => c.cmd === 'convey' && c.args?.path === '/app/network/unpair');
if (unpairCall?.args?.body?.fingerprint !== 'sha256:new-device') {
  throw new Error(`expected unpair of the new device, got: ${JSON.stringify(unpairCall)}`);
}
const unpairedPane = $('pane').querySelector('.pairing');
if (!unpairedPane?.querySelector('[data-pairing="unpaired"]')) throw new Error('unpairing did not say so');
if (unpairedPane.querySelector('[data-pairing="paired-note"]')) throw new Error('the note outlived the pairing');
if (unpairedPane.querySelector('[data-pairing="unpair"]')) throw new Error('unpair stayed offered after it worked');
click('done');
await flush();
if ($('pane').querySelector('.pairing')) throw new Error('done left the pairing view open');
pairingStatusAnswer = { used: false };
pass('a used link keeps the mark up and offers to unpair');

inbox.length = 0;

// 29. download progress formats bytes in megabytes
paint(view({
  phase: 'thinking',
  step: 4,
  downloads: {
    thinking: { state: 'downloading', attempt_id: 'att-bytes', bytes_done: 1500000, bytes_total: 40000000 },
  },
}));
if (!root().textContent.includes('1.5 MB of 40 MB')) {
  throw new Error(`downloading bytes formatted incorrectly: ${root().textContent}`);
}
if (root().textContent.includes('1500000')) {
  throw new Error('raw byte number 1500000 should not be visible');
}
pass('download progress formats bytes in megabytes');

// 30. cancel focus survives progress repaints
paint(view({
  phase: 'thinking',
  step: 4,
  thinking_cancel: true,
  downloads: {
    thinking: { state: 'downloading', attempt_id: 'att-cancel', bytes_done: 10, bytes_total: 100 },
  },
}));
const cancelBtnF = root().querySelector('button[data-focus-key="thinking:cancel"]');
if (!cancelBtnF) throw new Error('cancel button not found');
cancelBtnF.focus();
paint(view({
  phase: 'thinking',
  step: 4,
  thinking_cancel: true,
  downloads: {
    thinking: { state: 'downloading', attempt_id: 'att-cancel', bytes_done: 20, bytes_total: 100 },
  },
}));
if (document.activeElement?.getAttribute?.('data-focus-key') !== 'thinking:cancel') {
  throw new Error('focus lost on first cancel repaint');
}
paint(view({
  phase: 'thinking',
  step: 4,
  thinking_cancel: true,
  downloads: {
    thinking: { state: 'downloading', attempt_id: 'att-cancel', bytes_done: 30, bytes_total: 100 },
  },
}));
if (document.activeElement?.getAttribute?.('data-focus-key') !== 'thinking:cancel') {
  throw new Error('focus lost on second cancel repaint');
}
pass('cancel focus survives progress repaints');

// 31. retry focus distinguishes thinking from speech
paint(view({
  phase: 'thinking',
  step: 4,
  thinking_retry: true,
  speech_retry: true,
  downloads: {
    speech: { state: 'error' },
    thinking: { state: 'error' },
  },
}));
const retryButtons = root().querySelectorAll('button').filter(b => b.textContent.trim() === 'Retry');
if (retryButtons.length < 2) throw new Error(`expected at least 2 retry buttons, found ${retryButtons.length}`);
const thinkRetry = root().querySelector('button[data-focus-key="thinking:retry"]');
if (!thinkRetry) throw new Error('thinking:retry button not found');
thinkRetry.focus();
paint(view({
  phase: 'thinking',
  step: 4,
  thinking_retry: true,
  speech_retry: true,
  downloads: {
    speech: { state: 'error' },
    thinking: { state: 'error' },
  },
}));
if (document.activeElement?.getAttribute?.('data-focus-key') !== 'thinking:retry') {
  throw new Error(`expected thinking:retry focused, active is ${document.activeElement?.getAttribute?.('data-focus-key')}`);
}
pass('retry focus distinguishes thinking from speech');

// 32. indeterminate download shows progress and cancel
paint(view({
  phase: 'thinking',
  step: 4,
  thinking_cancel: true,
  downloads: {
    thinking: { state: 'downloading', attempt_id: 'att-indet', bytes_done: 10 },
  },
}));
const dlRow = root().querySelector('.setup-download[data-download="thinking"]');
if (!dlRow) throw new Error('thinking download row missing');
const bar = dlRow.querySelector('.setup-download-bar');
if (!bar) throw new Error('download bar missing');
const rowCancel = dlRow.querySelector('button[data-focus-key="thinking:cancel"]');
if (!rowCancel) throw new Error('cancel button missing on indeterminate download');
pass('indeterminate download shows progress and cancel');

// 33. idle thinking with retry flag offers download retry
paint(view({
  phase: 'thinking',
  step: 4,
  thinking_saved: true,
  thinking_choice: 'local',
  thinking_retry: true,
  downloads: {
    thinking: { state: 'idle' },
  },
}));
const idleRetry = root().querySelector('button[data-focus-key="thinking:retry"]');
if (!idleRetry) throw new Error('thinking retry missing on idle retryable download');
idleRetry.click();
const startDlMsg = inbox.shift();
if (startDlMsg?.cmd !== 'flow' || startDlMsg?.args?.intent !== 'start-thinking-download') {
  throw new Error(`expected start-thinking-download, got ${JSON.stringify(startDlMsg)}`);
}
pass('idle thinking with retry flag offers download retry');

// 34. complete and unretryable idle hide thinking download row
paint(view({
  phase: 'thinking',
  step: 4,
  thinking_retry: false,
  downloads: {
    thinking: { state: 'complete' },
  },
}));
if (root().querySelector('[data-download="thinking"]')) {
  throw new Error('completed download should not have thinking download row');
}
paint(view({
  phase: 'thinking',
  step: 4,
  thinking_retry: false,
  downloads: {
    thinking: { state: 'idle' },
  },
}));
if (root().querySelector('[data-download="thinking"]')) {
  throw new Error('idle download without retry should not have thinking download row');
}
pass('complete and unretryable idle hide thinking download row');

// 35. unretryable speech error displays detail without retry button
paint(view({
  phase: 'thinking',
  step: 4,
  speech_retry: false,
  downloads: {
    speech: { state: 'error', error: { detail: 'speech-fail-detail' }, detail: 'speech-fail-detail' },
  },
}));
if (!root().textContent.includes('speech-fail-detail')) {
  throw new Error('speech error detail not visible');
}
if (root().querySelector('button[data-focus-key="speech:retry"]')) {
  throw new Error('unretryable speech error showed retry button');
}
pass('unretryable speech error displays detail without retry button');

// 36. setup progress tracks phases accurately
const progressChecks = [
  { view: view({ phase: 'welcome' }), expected: 'step 1 of 8' },
  { view: view({ phase: 'sign-in' }), expected: 'step 1 of 8' },
  { view: view({ phase: 'folder' }), expected: 'step 2 of 8' },
  { view: view({ phase: 'setup', setup_running: true, setup_failed: false }), expected: 'step 2 of 8' },
  { view: view({ phase: 'setup', setup_running: false, setup_failed: true }), expected: 'step 2 of 8' },
  { view: view({ phase: 'mark' }), expected: 'step 3 of 8' },
  { view: view({ phase: 'thinking' }), expected: 'step 4 of 8' },
];
for (const pc of progressChecks) {
  paint(pc.view);
  const prog = root().querySelector('.setup-progress');
  if (!prog || prog.getAttribute('aria-label') !== pc.expected) {
    throw new Error(`expected progress ${pc.expected} for ${pc.view.phase}, got ${prog?.getAttribute('aria-label')}`);
  }
}
const noProgressChecks = [
  view({ phase: 'home' }),
  view({ phase: 'opening' }),
  view({ phase: 'setup', setup_running: false, setup_failed: false }),
];
for (const np of noProgressChecks) {
  paint(np);
  await flush();
  if (query(document.body, '.setup-progress')) {
    throw new Error(`expected no progress for ${np.phase}`);
  }
}
pass('setup progress tracks phases accurately');

// 37. home notice renders download and clears setup frame
click('home');
await flush();
paint(view({
  phase: 'home',
  step: 5,
  thinking_cancel: true,
  downloads: {
    thinking: { state: 'downloading', attempt_id: 'home-att-1', bytes_done: 1500000, bytes_total: 40000000 },
  },
}));
const homeNotice = $('pane').querySelector('.notice[data-download="thinking"]');
if (!homeNotice) throw new Error('home notice for thinking download missing');
if (!homeNotice.textContent.includes('ThinkDl') || !homeNotice.textContent.includes('1.5 MB of 40 MB')) {
  throw new Error(`home notice text missing ThinkDl or human-unit bytes: ${homeNotice.textContent}`);
}
if (homeNotice.textContent.includes('1500000') || homeNotice.textContent.includes('40000000')) {
  throw new Error(`home notice shows a raw byte count: ${homeNotice.textContent}`);
}
if (!homeNotice.querySelector('button') || !homeNotice.querySelector('button').textContent.includes('Cancel')) {
  throw new Error('home notice missing Cancel button');
}
if (root().querySelector('.setup-band') || root().querySelector('.setup-progress')) {
  throw new Error('firstrun retained setup band or progress on home');
}

// A page rebuilt while a button is held would lose the press. It waits for the release.
{
  const fire = event => windowListeners.filter(l => l.event === event).forEach(l => l.handler({ type: event }));
  const button = () => $('pane').querySelector('[data-intent="open-journal"]') ?? $('pane').querySelector('button');
  const progress = bytes => paint(view({
    phase: 'home', step: 5, downloads: { thinking: { state: 'downloading', attempt_id: 'held', bytes_done: bytes, bytes_total: 40000000 } },
  }));
  progress(2000000);
  const pressed = button();
  fire('pointerdown');
  progress(3000000);
  progress(4000000);
  if (button() !== pressed) throw new Error('the page was rebuilt under a press');
  fire('pointerup');
  if (button() !== pressed) throw new Error('the page was rebuilt before the click');
  await new Promise(resolve => setTimeout(resolve, 5));
  if (!$('pane').textContent.includes('4.0 MB of 40 MB')) throw new Error('held progress was lost');
  progress(5000000);
  if (!$('pane').textContent.includes('5.0 MB of 40 MB')) throw new Error('the page stayed held after the release');
  pass('a press is never lost to progress');
}

// Local thinking nobody chose isn't waiting to start, so home says nothing about it.
const idleHome = offered => paint(view({
  phase: 'home', step: 5, thinking_retry: offered, downloads: { thinking: { state: 'idle' } },
}));
idleHome(false);
if ($('pane').querySelector('[data-download="thinking"]')) throw new Error('home lists thinking nobody chose');
idleHome(true);
if (!$('pane').querySelector('[data-download="thinking"] button')) throw new Error('home hides thinking that can start');
await flush();
statusPlan.push(statusBody('stopped', true));
window.journalApp.receive({ type: 'shown' });
await flush();
paint(view({ phase: 'opening' }));
if (root().querySelector('.setup-band') || root().querySelector('.setup-progress')) {
  throw new Error('firstrun retained setup band or progress on opening jump');
}
pass('home notice renders download and clears setup frame');

// 38. pressEnter on try another triggers regenerate-mark
paint(view({
  phase: 'mark',
  step: 3,
  mark: { proposal_id: 'prop-try', render: validRender, state: 'proposed' },
}));
const tryAnotherBtn = buttons().find(b => b.textContent.trim() === 'Try');
if (!tryAnotherBtn) throw new Error('try another button not found');
tryAnotherBtn.focus();
pressEnter();
const tryAnotherMsg = inbox.shift();
if (tryAnotherMsg?.cmd !== 'flow' || tryAnotherMsg?.args?.intent !== 'regenerate-mark') {
  throw new Error(`expected regenerate-mark, got ${JSON.stringify(tryAnotherMsg)}`);
}
if (inbox.some(m => m.args?.intent === 'continue-mark' || m.args?.intent === 'commit-mark')) {
  throw new Error('pressEnter committed mark instead of regenerating');
}
pass('pressEnter on try another triggers regenerate-mark');

// 39. qualification hooks align with styling and accessibility contracts
paint(view({ phase: 'welcome', step: 1 }));
const welcomePrimaries = root().querySelectorAll('button.primary');
if (welcomePrimaries.length !== 1 || welcomePrimaries[0].textContent.trim() !== 'start setup') {
  throw new Error(`welcome expected 1 primary button (start setup), found ${welcomePrimaries.length}`);
}
paint(view({
  phase: 'thinking',
  step: 4,
  thinking_capability: 'ok',
  thinking_saved: false,
  thinking_choice: null,
}));
const thinkingPrimaries = root().querySelectorAll('button.primary');
if (thinkingPrimaries.length !== 1 || thinkingPrimaries[0].textContent.trim() !== 'Continue') {
  throw new Error(`thinking expected 1 primary button (Continue), found ${thinkingPrimaries.length}`);
}
const rowsLocal = root().querySelector('button[data-choice-id="local"]');
const rowsSpp = root().querySelector('button[data-choice-id="spp"]');
const rowsByo = root().querySelector('button[data-choice-id="byo"]');
if (!rowsLocal || !rowsSpp || !rowsByo) {
  throw new Error('missing data-choice-id for local, spp, or byo');
}
paint(view({ phase: 'welcome', step: 1 }));
const signInCheckBtn = $('sign-in-check');
if (!signInCheckBtn || signInCheckBtn.tagName !== 'BUTTON' || !signInCheckBtn.hasAttribute('aria-checked')) {
  throw new Error('#sign-in-check is not a BUTTON with aria-checked');
}
paint(view({
  phase: 'thinking',
  step: 4,
  thinking_capability: 'ok',
  thinking_saved: false,
  thinking_choice: null,
}));
const laterBtn = root().querySelector('button[data-focus-key="later"]');
if (!laterBtn || laterBtn.textContent.trim() !== 'Later') {
  throw new Error(`expected later button text 'Later', got '${laterBtn?.textContent}'`);
}
pass('qualification hooks align with styling and accessibility contracts');

// 40. horizontal lockup asset exists and is served with svg mime type
const appRsText = readFileSync(join(here, '../src/app.rs'), 'utf8');
const appJsText = readFileSync(join(here, '../ui/app.js'), 'utf8');
if (!appJsText.includes("'/lockup-solstone-horizontal.svg'") && !appJsText.includes('"/lockup-solstone-horizontal.svg"')) {
  throw new Error('app.js does not reference /lockup-solstone-horizontal.svg');
}
if (!appRsText.includes('"/lockup-solstone-horizontal.svg"')) {
  throw new Error('app.rs does not match /lockup-solstone-horizontal.svg in asset()');
}
if (!appRsText.includes('"image/svg+xml"')) {
  throw new Error('app.rs does not serve image/svg+xml for lockup');
}
if (!appRsText.includes('include_bytes!("../ui/lockup-solstone-horizontal.svg")')) {
  throw new Error('app.rs does not include_bytes! lockup SVG');
}
const svgPath = join(here, '../ui/lockup-solstone-horizontal.svg');
if (!existsSync(svgPath)) {
  throw new Error(`lockup SVG file does not exist at ${svgPath}`);
}
pass('horizontal lockup asset exists and is served with svg mime type');

// Craft pass: no stray "null" text, the welcome card carries the fits rows and the sign-in switch,
// and the footer shows its step in words.
for (const phase of ['welcome', 'folder', 'mark', 'thinking']) {
  paint(view({ phase, step: { welcome: 1, folder: 2, mark: 3, thinking: 4 }[phase], thinking_capability: 'ok' }));
  if (/\bnull\b/.test(root().textContent)) throw new Error(`${phase} renders the word null`);
  const footer = root().querySelector('.setup-footer');
  if (!footer || !footer.textContent.includes(`step ${{ welcome: 1, folder: 2, mark: 3, thinking: 4 }[phase]} of 8`)) {
    throw new Error(`${phase} footer does not show its step in words`);
  }
}
paint(view({ phase: 'welcome', step: 1 }));
{
  const card = root().querySelector('.setup-card');
  if (!card || !card.textContent.includes('what this sets up')) throw new Error('the welcome card does not carry what this sets up');
  if (!card.textContent.includes('lives on this PC and keeps everything that goes into it.')) throw new Error('the welcome card lacks the journal row');
  const sw = root().querySelector('#sign-in-check');
  if (!sw || sw.getAttribute('role') !== 'switch' || !card.contains(sw)) throw new Error('the sign-in switch is not in the welcome card');
  if (!sw.textContent.includes('start automatically after you sign in to this PC.')) throw new Error('the switch lacks its help line');
}
pass('craft pass: no null text, welcome card rows and switch, footer step words');

// Behaviour holds under the shared layout.
// A fresh install's flow is not yet authoritative; start setup must still be pressable.
paint(view({ phase: 'welcome', step: 1, authoritative: false }));
{
  const primary = root().querySelector('button.primary');
  if (!primary || primary.disabled) throw new Error('start setup is disabled while the flow is not yet authoritative');
}
pass('welcome start setup works before the flow is authoritative');

// Between setup finishing and the state loading, nothing reads as stopped.
paint(view({ phase: 'setup', step: null, setup_running: false, setup_failed: false, error: null, busy: true }));
if (root().textContent.includes("setup stopped before it finished.")) throw new Error('a finished setup reads as stopped');
pass('the post-setup interstitial does not say setup stopped');

// Every choice's description is readable before it is chosen.
paint(view({ phase: 'thinking', step: 4, thinking_capability: 'blocked', thinking_saved: false, thinking_choice: null }));
if (!root().textContent.includes('spp description') || !root().textContent.includes('byo description')) {
  throw new Error('unselected choices hide their descriptions');
}
pass('every thinking choice shows its description');

// A choice keeps focus through its busy round-trip.
paint(view({ phase: 'thinking', step: 4, thinking_capability: 'blocked', thinking_saved: false, thinking_choice: null }));
{
  const spp = root().querySelector('[data-choice-id="spp"]');
  spp.focus();
  paint(view({ phase: 'thinking', step: 4, thinking_capability: 'blocked', thinking_saved: false, thinking_choice: null, busy: true }));
  paint(view({ phase: 'thinking', step: 4, thinking_capability: 'blocked', thinking_saved: true, thinking_choice: 'spp', can_finalize: true }));
  const after = root().querySelector('[data-choice-id="spp"]');
  if (document.activeElement !== after) throw new Error('focus left the chosen row after its busy round-trip');
}
pass('a chosen row keeps focus through a busy repaint');

// Cancel needs the attempt it would cancel.
paint(view({ phase: 'thinking', step: 4, thinking_capability: 'ok', thinking_saved: true, thinking_choice: 'local', can_finalize: true,
  thinking_cancel: true, downloads: { thinking: { state: 'downloading', bytes_done: 1, bytes_total: 2, attempt_id: '  ' } } }));
if (root().querySelector('[data-focus-key="thinking:cancel"]')) throw new Error('cancel shows without an attempt id');
pass('cancel needs a painted attempt id');

// The sun arc ground: mounted once while the setup frame shows, outside the node every refresh
// rebuilds, and torn down when the frame goes.
{
  const ground = $('setup-ground');
  if (!ground || root().contains(ground)) throw new Error('the sun arc ground is missing or inside the rebuilt setup frame');
  if (ground.hidden || sunArc.live !== 1 || sunArc.root !== ground) throw new Error(`setup does not show one live sun arc on its ground (live ${sunArc.live})`);
  const mounts = sunArc.mounts;
  for (let done = 1; done <= 3; done += 1) {
    paint(view({ phase: 'thinking', step: 4, thinking_capability: 'ok', local_offered: true, can_finalize: true, watch_downloads: true,
      downloads: { speech: { state: 'downloading', bytes_done: done * 1000000, bytes_total: 4000000, attempt_id: 'a1' } } }));
  }
  if (sunArc.mounts !== mounts || $('setup-ground') !== ground || ground.hidden) throw new Error('a download repaint remounted or hid the sun arc');
  paint(view({ phase: 'thinking', step: 4, resting: true }));
  if (!visible($('main')) || !ground.hidden || sunArc.live !== 0) throw new Error(`leaving setup did not tear the sun arc down (live ${sunArc.live})`);
  paint(view({ phase: 'welcome', step: 1 }));
  if (ground.hidden || sunArc.live !== 1 || sunArc.mounts !== mounts + 1) throw new Error('returning to setup did not mount the sun arc again');
  if (sunArc.overlap) throw new Error('two sun arcs were live at once');
}
pass('the sun arc lives outside the setup frame, survives repaints and is torn down on leaving');

// The window serves the engine and the mark at the path the engine asks for, and loads the engine first.
{
  const engine = readFileSync(join(here, '../../solstone-core-convey-shell/assets/static/sunarc.js'), 'utf8');
  // Served at /sunarc.js, not under a hashed dashboard path, the engine takes
  // its marks from its stable base, so it asks for /static/sol-status/mark.svg.
  if (!engine.includes("return '/static/sol-status/';") || !engine.includes("STATUS_MARKS + 'mark.svg'")) {
    throw new Error('sunarc.js no longer asks for /static/sol-status/mark.svg outside a hashed path; move the asset() row with it');
  }
  if (!appRsText.includes('"/static/sol-status/mark.svg"') || !appRsText.includes('assets/static/sol-status/mark.svg")')) {
    throw new Error('app.rs does not serve the sun mark at /static/sol-status/mark.svg');
  }
  if (!appRsText.includes('"/sunarc.js"') || !appRsText.includes('assets/static/sunarc.js")')) throw new Error('app.rs does not serve /sunarc.js');
  const engineTag = html.indexOf('<script src="sunarc.js"></script>');
  if (engineTag < 0 || engineTag > html.indexOf('src="app.js"')) throw new Error('index.html does not load sunarc.js before app.js');
  if (html.indexOf('id="setup-ground"') > html.indexOf('id="firstrun"')) throw new Error('#setup-ground must precede #firstrun for the ground rule');
}
pass('the sun arc engine and mark are served and loaded before the app');

// Tight & blocked hardware fit bands preselect byo, show measured fit summary + spare-computer disclosure,
// and keep primary Continue enabled.
for (const band of ['tight', 'blocked']) {
  paint(view({
    phase: 'thinking',
    step: 4,
    thinking_capability: band === 'tight' ? 'ok' : 'blocked',
    local_offered: band === 'tight',
    thinking_saved: false,
    thinking_choice: null,
    thinking_fit_band: band,
    thinking_recommended_choice: 'byo',
    thinking_fit_summary: `measured ${band} fit note`,
  }));
  const byoRow = root().querySelector('[data-choice-id="byo"]');
  if (!byoRow || byoRow.getAttribute('aria-checked') !== 'true') {
    throw new Error(`${band}: expected byo row preselected`);
  }
  if (!root().textContent.includes(`measured ${band} fit note`)) {
    throw new Error(`${band}: expected fit summary text on thinking card`);
  }
  const primary = root().querySelector('button.primary');
  if (!primary || primary.disabled) {
    throw new Error(`${band}: primary Continue should be enabled when byo is preselected`);
  }
}
pass('tight and blocked hardware fit bands preselect byo with fit summary on Windows setup');

// Mark step offers restore from a backup while unlocked, hides when locked, disables when busy/non-authoritative.
{
  const markRender = cachedSeedMark();
  paint(view({
    phase: 'mark',
    step: 3,
    authoritative: true,
    busy: false,
    waiting_for_restore: false,
    mark: { state: 'proposed', proposal_id: 'p-restore', render: markRender },
  }));
  const restoreBtn = root().querySelector('[data-setup-action="open-restore"]');
  if (!restoreBtn || restoreBtn.disabled) throw new Error('restore button missing or disabled on unlocked mark step');
  const beforeCalls = calls.length;
  restoreBtn.click();
  const restoreCall = calls.slice(beforeCalls).find(c => c.cmd === 'flow' && c.args?.intent === 'open-restore');
  if (!restoreCall) throw new Error('clicking restore button did not send open-restore intent');

  paint(view({
    phase: 'mark',
    step: 3,
    authoritative: true,
    busy: false,
    waiting_for_restore: true,
    mark: { state: 'proposed', proposal_id: 'p-restore', render: markRender },
  }));
  if (!root().querySelector('.setup-restore-waiting')) throw new Error('waiting_for_restore did not show waiting hint');

  paint(view({
    phase: 'mark',
    step: 3,
    authoritative: false,
    busy: false,
    mark: { state: 'proposed', proposal_id: 'p-restore', render: markRender },
  }));
  if (!root().querySelector('[data-setup-action="open-restore"]')?.disabled) {
    throw new Error('restore button stayed enabled while non-authoritative');
  }

  paint(view({
    phase: 'mark',
    step: 3,
    authoritative: true,
    busy: false,
    mark: { state: 'locked', proposal_id: null, render: markRender },
  }));
  if (root().querySelector('[data-setup-action="open-restore"]')) {
    throw new Error('restore button remained visible after mark was locked');
  }
}
pass('mark step restore-from-backup visibility, lock gating, and waiting state');

// Step 3 owner name field: pre-fill, in-place error/ARIA patch on focused input,
// unfocused footer Continue moves focus to #setup-name, input clears error, Enter submits,
// restore bypasses empty name, and locked-mark resume keeps Continue enabled.
{
  // Reset via home transition so ownerNameTouched starts false.
  paint(view({ phase: 'home', step: null }));
  const markRender = cachedSeedMark();
  paint(view({
    phase: 'mark',
    step: 3,
    authoritative: true,
    busy: false,
    identity: { name: 'Ada', suggested_name: 'Ada', confirmed: false, has_valid_name: true },
    mark: { state: 'proposed', proposal_id: 'prop-name-1', render: markRender },
  }));
  const input = $('setup-name');
  if (!input || input.value !== 'Ada') {
    throw new Error(`expected #setup-name pre-filled with Ada, got ${input?.value}`);
  }
  if (input.getAttribute('aria-invalid') !== 'false' || input.getAttribute('aria-describedby') !== 'setup-name-help') {
    throw new Error(`unexpected initial ARIA on #setup-name: ${input.getAttribute('aria-invalid')} / ${input.getAttribute('aria-describedby')}`);
  }

  // Focused input: typing bad value, pressing Enter sends continue-mark; error patches in place without replacing input or losing draft/focus.
  input.focus();
  input.value = 'a/b';
  input.dispatchEvent({ type: 'input' });
  inbox.length = 0;
  flowPlan.push({ manual: true });
  input.dispatchEvent({ type: 'keydown', key: 'Enter' });
  const enterMsg = inbox.shift();
  if (enterMsg?.cmd !== 'flow' || enterMsg?.args?.intent !== 'continue-mark' || enterMsg?.args?.name !== 'a/b' || enterMsg?.args?.proposal_id !== 'prop-name-1') {
    throw new Error(`Enter on #setup-name did not post continue-mark: ${JSON.stringify(enterMsg)}`);
  }
  paint(view({
    phase: 'mark',
    step: 3,
    authoritative: true,
    busy: false,
    name_error: 'enter a name, not a file path.',
    identity: { name: 'Ada', suggested_name: 'Ada', confirmed: false, has_valid_name: true },
    mark: { state: 'proposed', proposal_id: 'prop-name-1', render: markRender },
  }));
  if ($('setup-name') !== input) {
    throw new Error('focused #setup-name node was replaced on name_error repaint');
  }
  if (document.activeElement !== input || input.value !== 'a/b') {
    throw new Error(`focused #setup-name lost focus or draft: active=${document.activeElement?.id} val=${input.value}`);
  }
  const errEl = $('setup-name-error');
  if (!errEl || errEl.hidden || errEl.textContent !== 'enter a name, not a file path.') {
    throw new Error(`#setup-name-error not patched in place: hidden=${errEl?.hidden} text=${errEl?.textContent}`);
  }
  if (input.getAttribute('aria-invalid') !== 'true' || input.getAttribute('aria-describedby') !== 'setup-name-error setup-name-help') {
    throw new Error(`ARIA not updated in place: ${input.getAttribute('aria-invalid')} / ${input.getAttribute('aria-describedby')}`);
  }

  // Input event clears error, restores ARIA, and tells Rust to dismiss session.name_error
  // so a background download-watch repaint cannot resurrect the cleared error.
  inbox.length = 0;
  flowPlan.push({ manual: true });
  input.value = '';
  input.dispatchEvent({ type: 'input' });
  if (!$('setup-name-error')?.hidden || input.getAttribute('aria-invalid') !== 'false' || input.getAttribute('aria-describedby') !== 'setup-name-help') {
    throw new Error('input event did not clear error and restore ARIA');
  }
  const dismissMsg = inbox.shift();
  if (dismissMsg?.cmd !== 'flow' || dismissMsg?.args?.intent !== 'dismiss-name-error') {
    throw new Error(`input after name_error did not send dismiss-name-error: ${JSON.stringify(dismissMsg)}`);
  }
  // Subsequent typing with no active name_error must not spam dismiss-name-error.
  input.dispatchEvent({ type: 'input' });
  if (inbox.length !== 0) {
    throw new Error(`input without active name_error unexpectedly sent flow intent: ${JSON.stringify(inbox)}`);
  }

  // Clicking unfocused footer Continue with empty name keeps Continue enabled and moves focus to #setup-name on error (not primary button).
  const continueBtn = root().querySelector('[data-focus-key="primary"]');
  if (!continueBtn || continueBtn.disabled) {
    throw new Error('footer Continue button should stay enabled when #setup-name is empty');
  }
  continueBtn.focus();
  flowPlan.push({ manual: true });
  continueBtn.click();
  const emptyClickMsg = inbox.shift();
  if (emptyClickMsg?.args?.intent !== 'continue-mark' || emptyClickMsg?.args?.name !== '') {
    throw new Error(`clicking Continue with empty name did not send continue-mark: ${JSON.stringify(emptyClickMsg)}`);
  }
  paint(view({
    phase: 'mark',
    step: 3,
    authoritative: true,
    busy: false,
    name_error: 'enter the name you want your journal to use.',
    identity: { name: 'Ada', suggested_name: 'Ada', confirmed: false, has_valid_name: true },
    mark: { state: 'proposed', proposal_id: 'prop-name-1', render: markRender },
  }));
  if (document.activeElement?.id !== 'setup-name') {
    throw new Error(`expected focus on #setup-name after unfocused Continue name_error, got ${document.activeElement?.id || document.activeElement?.getAttribute?.('data-focus-key')}`);
  }
  if ($('setup-name')?.value !== '') {
    throw new Error(`cleared draft was overwritten by server suggestion: ${$('setup-name')?.value}`);
  }

  // Restore link works with empty #setup-name without blocking on name validation.
  const beforeRestoreCalls = calls.length;
  const restoreLink = root().querySelector('[data-setup-action="open-restore"]');
  if (!restoreLink || restoreLink.disabled) throw new Error('restore link disabled when name is empty');
  restoreLink.click();
  if (!calls.slice(beforeRestoreCalls).some(c => c.cmd === 'flow' && c.args?.intent === 'open-restore')) {
    throw new Error('restore link did not emit open-restore when name is empty');
  }

  // Locked-mark resume (even with render === null): switches heading to name label, hides try another/restore/help, keeps Continue enabled.
  paint(view({
    phase: 'mark',
    step: 3,
    authoritative: true,
    busy: false,
    name_error: null,
    identity: { name: 'Ada', suggested_name: 'Ada', confirmed: false, has_valid_name: true },
    mark: { state: 'locked', proposal_id: null, render: null },
  }));
  if (root().querySelector('h1')?.textContent.trim() !== 'your name') {
    throw new Error(`locked-mark resume did not switch heading to your name: ${root().querySelector('h1')?.textContent}`);
  }
  if (root().querySelector('[data-focus-key="mark:try"]') || root().querySelector('[data-setup-action="open-restore"]')) {
    throw new Error('locked-mark resume should hide try another and restore');
  }
  if (!$('setup-name-help')?.hidden) {
    throw new Error('locked-mark resume should hide duplicate #setup-name-help');
  }
  if (root().querySelector('.setup-mark-band .error')) {
    throw new Error('locked-mark resume with render === null should not render mark load error');
  }
  const resumeBtn = root().querySelector('[data-focus-key="primary"]');
  if (!resumeBtn || resumeBtn.disabled) {
    throw new Error('locked-mark resume disabled footer Continue when render is null');
  }
  $('setup-name').value = 'Grace';
  $('setup-name').dispatchEvent({ type: 'input' });
  inbox.length = 0;
  flowPlan.push({ manual: true });
  resumeBtn.click();
  const resumeMsg = inbox.shift();
  if (resumeMsg?.args?.intent !== 'continue-mark' || resumeMsg?.args?.name !== 'Grace') {
    throw new Error(`locked-mark resume did not post continue-mark with Grace: ${JSON.stringify(resumeMsg)}`);
  }
}
pass('Step 3 owner name field pre-fill, in-place error patch, focus move, input clear, Enter, restore bypass, and locked resume');

// Location pane: start-new confirmation, stop error, second-run folder reset, switch confirmation,
// gating, setup footer return link (incl. setup_failed), stale diskUsage discard, and homeLanded reload.
{
  const makeFolders = (overrides = {}) => ({
    can_change_journal: true,
    new_journal_confirm: {
      title: 'start a new journal?',
      body: 'your journal in C:\\journal stops.\n\nhosted line.',
      hosted: true,
    },
    other_journals: [
      {
        path: 'C:\\journal-old',
        confirm_title: 'switch to the journal in C:\\journal-old?',
        confirm_body: 'your journal in C:\\journal stops.\n\nshared hosted.\n\nsame mark.',
        hosted_share_other: 'C:\\journal',
        same_mark: true,
      },
    ],
    return_journal: {
      path: 'C:\\journal',
      label: 'go back to the journal in C:\\journal',
      confirm_title: 'switch to the journal in C:\\journal?',
      confirm_body: 'setup stops.',
      hosted_share_other: null,
      same_mark: false,
    },
    ...overrides,
  });

  const baseStatus = { ...statusBody('running', true), set_up: true, folders: makeFolders() };
  window.journalApp.receive({ type: 'status', status: baseStatus });
  paint(view({ phase: 'home', step: null, authoritative: true }));
  await Promise.resolve();
  await Promise.resolve();

  // Open location pane with deferred diskUsage to test stale reply discard on switch.
  deferDiskUsage = true;
  const locationTab = [...$('panes').querySelectorAll('button')][1];
  locationTab.click();
  await Promise.resolve();
  const staleDiskReq = diskUsageManual.pop();
  if (!staleDiskReq) throw new Error('opening location pane did not request diskUsage');
  deferDiskUsage = false;

  const startBtn = $('pane').querySelector('#start-new-journal');
  if (!startBtn || startBtn.disabled) throw new Error('start a new journal button missing or disabled');
  startBtn.click();
  const confirmBox = $('pane').querySelector('[data-confirm="start-new"]');
  if (!confirmBox || confirmBox.getAttribute('role') !== 'alertdialog') {
    throw new Error('start a new journal did not open inline alertdialog confirmation');
  }
  if (!confirmBox.textContent.includes('hosted line.')) {
    throw new Error('start-new confirmation dropped hosted paragraph');
  }

  // Failed stop keeps the user on panes.journal with a truthful inline alert.
  startNewPlan.push({ fail: 'stop failed reason' });
  confirmBox.querySelector('[data-confirm-action="start-new"]').click();
  await new Promise(r => setTimeout(r, 0));
  if ($('main').hidden || !$('pane').textContent.includes('stop failed reason')) {
    throw new Error('failed startNewJournal did not stay on location pane with error');
  }

  // Gating when can_change_journal is false disables start-new and switch buttons.
  window.journalApp.receive({
    type: 'status',
    status: { ...baseStatus, folders: makeFolders({ can_change_journal: false }) },
  });
  if (!$('pane').querySelector('#start-new-journal')?.disabled) {
    throw new Error('start-new stayed enabled when can_change_journal is false');
  }
  if (!$('pane').querySelector('[data-switch-journal="C:\\journal-old"]')?.disabled) {
    throw new Error('switch-to-journal stayed enabled when can_change_journal is false');
  }

  // Re-enable and start a new journal -> seeds firstRun.location from view.journal_path.
  window.journalApp.receive({ type: 'status', status: baseStatus });
  $('pane').querySelector('#start-new-journal').click();
  startNewPlan.push({
    status: { ...statusBody('stopped', true), folders: makeFolders({ other_journals: [] }) },
    folders: makeFolders({ other_journals: [] }),
    flow: view({ phase: 'folder', step: 2, creating_new_journal: true, journal_path: 'C:\\journal-2' }),
  });
  $('pane').querySelector('[data-confirm-action="start-new"]').click();
  await new Promise(r => setTimeout(r, 0));
  if ($('firstrun').hidden) throw new Error('startNewJournal did not open setup frame');
  const folderInput = root().querySelector('input[type="text"]');
  if (!folderInput || folderInput.value !== 'C:\\journal-2') {
    throw new Error(`expected C:\\journal-2 default folder, got ${folderInput?.value}`);
  }

  // Setup error state keeps the return link visible and confirmable.
  paint(view({ phase: 'setup', step: 2, creating_new_journal: true, setup_failed: true, error: 'boom' }));
  const returnBtn = root().querySelector('[data-setup-action="return-journal"]');
  if (!returnBtn || returnBtn.disabled) throw new Error('setup return link missing on setup_failed');
  returnBtn.click();
  const returnConfirm = root().querySelector('[data-confirm="return-journal"]');
  if (!returnConfirm || returnConfirm.getAttribute('role') !== 'alertdialog') {
    throw new Error('setup return link did not open alertdialog confirmation');
  }

  // Switching back triggers switchJournal, discards stale diskUsage, and reloads identity on home landing.
  const switchedStatus = {
    ...statusBody('running', true),
    set_up: true,
    service: { ...statusBody('running', true).service, journal: 'C:\\journal-old' },
    folders: makeFolders({ return_journal: null }),
  };
  switchPlan.push({
    status: switchedStatus,
    folders: switchedStatus.folders,
    flow: view({ phase: 'opening', step: null, busy: true }),
  });
  returnConfirm.querySelector('[data-confirm-action="switch"]').click();
  await new Promise(r => setTimeout(r, 0));
  if ($('firstrun').hidden) throw new Error('Phase::Opening bounced prematurely during switch');

  // Resolve the old diskUsage reply after epoch bump: it must be ignored.
  send(staleDiskReq.id, true, { value: 987654321 });
  const idBefore = calls.filter(c => c.cmd === 'convey' && c.args?.path === '/app/link/api/identity').length;
  statusPlan.push({ fail: 'first check after switch' }, switchedStatus);
  identityPlan.push({ committed: true, instance_id: 'inst-old', mark: cachedSeedMark() });
  paint(view({ phase: 'home', step: null, authoritative: true }));
  await flush();
  $('pane').querySelector('[data-notice="status"]').querySelector('button').click();
  await flush();
  const idAfter = calls.filter(c => c.cmd === 'convey' && c.args?.path === '/app/link/api/identity').length;
  if (idAfter <= idBefore) throw new Error('landing home after switch did not reload journal identity');
  if ($('main').hidden) throw new Error('landing home after switch did not show #main');
  if ($('pane').textContent.includes('988 MB')) throw new Error('stale diskUsage leaked across switch');

  // Second startNewJournal replaces previous firstRun.location with journal-3.
  [...$('panes').querySelectorAll('button')][1].click();
  await Promise.resolve();
  $('pane').querySelector('#start-new-journal').click();
  startNewPlan.push({
    status: { ...statusBody('stopped', true), folders: makeFolders() },
    folders: makeFolders(),
    flow: view({ phase: 'folder', step: 2, creating_new_journal: true, journal_path: 'C:\\journal-3' }),
  });
  $('pane').querySelector('[data-confirm-action="start-new"]').click();
  await new Promise(r => setTimeout(r, 0));
  const secondInput = root().querySelector('input[type="text"]');
  if (!secondInput || secondInput.value !== 'C:\\journal-3') {
    throw new Error(`second startNewJournal kept stale location: ${secondInput?.value}`);
  }
}
pass('location pane start-new, switch, gating, setup return, stale disk discard, and home reload');

// Flow-driven can_change_journal sync (switch to unfinished journal, focused-input fast path,
// confirm button, cmd:flow reply, journal-pane refresh, and stale-status epoch guard).
{
  const makeFolders = (overrides = {}) => ({
    can_change_journal: true,
    new_journal_confirm: { title: 'start a new journal?', body: 'stops current.', hosted: false },
    other_journals: [{ path: 'C:\\journal-unfinished' }],
    return_journal: {
      path: 'C:\\journal-old',
      label: 'go back to the journal in C:\\journal-old',
      confirm_title: 'switch back?',
      confirm_body: 'setup stops.',
      hosted_share_other: null,
      same_mark: false,
    },
    ...overrides,
  });
  const baseStatus = {
    ...statusBody('running', true),
    set_up: true,
    service: { ...statusBody('running', true).service, journal: 'C:\\journal-old' },
    folders: makeFolders(),
  };
  statusPlan.push(baseStatus);
  identityPlan.push({ committed: true, instance_id: 'inst-old', mark: cachedSeedMark() });
  paint(view({ phase: 'home', step: null, authoritative: true }));
  await flush();
  window.journalApp.receive({ type: 'status', status: baseStatus });
  click('startup');
  $('pane').querySelector('input').dispatchEvent({ type: 'change' });
  const signIn = inbox.pop();
  if (signIn?.cmd !== 'signIn') throw new Error('missing delayed sign-in reply');
  click('location');
  await flush();
  while (inbox.length > 0) inbox.shift();

  // A newer push invalidates a pending read even in the same journal.
  let staleStatusErrId;
  statusPlan.push(id => { staleStatusErrId = id; });
  window.journalApp.receive({ type: 'shown' });
  await flush();
  window.journalApp.receive({ type: 'status', status: baseStatus });
  send(staleStatusErrId, false, { error: 'obsolete failure' });
  await flush();
  if ($('pane').textContent.includes('obsolete failure')) throw new Error('stale error survived a push');

  let staleStatusOkId;
  const start = calls.length;
  statusPlan.push(id => { staleStatusOkId = id; });
  window.journalApp.receive({ type: 'shown' });
  window.journalApp.receive({ type: 'shown' });
  await flush();
  if (!staleStatusOkId || calls.slice(start).filter(c => c.cmd === 'status').length !== 1) {
    throw new Error('shown refreshes should share one read');
  }

  // Switch to unfinished journal where SwitchFinished returns can_change_journal: false while fetching state.
  $('pane').querySelector('[data-switch-journal="C:\\journal-unfinished"]').click();
  switchPlan.push({
    status: {
      ...statusBody('running', true),
      set_up: false,
      service: { ...statusBody('running', true).service, journal: 'C:\\journal-unfinished' },
      folders: makeFolders({ can_change_journal: false, other_journals: [{ path: 'C:\\journal-old' }] }),
    },
    folders: makeFolders({ can_change_journal: false, other_journals: [{ path: 'C:\\journal-old' }] }),
    flow: view({ phase: 'opening', step: null, busy: true }),
  });
  $('pane').querySelector('[data-confirm="switch-journal"]').querySelector('[data-confirm-action="switch"]').click();
  await flush();

  // Negative twin: StateLoaded with can_change_journal: false keeps return-journal disabled even when busy is false.
  const markView = view({
    phase: 'mark',
    step: 3,
    busy: false,
    authoritative: true,
    mark: { state: 'ready', proposal_id: 'p1', seed: cachedSeedMark() },
  });
  window.journalApp.receive({ type: 'flow', view: markView, can_change_journal: false });
  if (!root().querySelector('[data-setup-action="return-journal"]')?.disabled) {
    throw new Error('return-journal enabled while flow can_change_journal was false');
  }

  // Positive: StateLoaded with can_change_journal: true unlocks return-journal without a status poll.
  window.journalApp.receive({ type: 'flow', view: markView, can_change_journal: true });
  const unlockedBtn = root().querySelector('[data-setup-action="return-journal"]');
  if (!unlockedBtn || unlockedBtn.disabled) {
    throw new Error('return-journal stayed disabled after flow can_change_journal flipped true');
  }

  // Sign-in readback belongs to the journal that requested it.
  send(signIn.id, true, { value: { ...baseStatus, folders: makeFolders({ can_change_journal: false }) } });
  await flush();
  window.journalApp.receive({ type: 'flow', view: markView });
  if (root().querySelector('[data-setup-action="return-journal"]')?.disabled) {
    throw new Error('stale sign-in reply overwrote the current journal');
  }

  // A pre-switch refresh must not overwrite folders or set an error.
  send(staleStatusOkId, true, { value: { ...baseStatus, folders: makeFolders({ can_change_journal: false }) } });
  await flush();
  window.journalApp.receive({ type: 'flow', view: markView });
  if (root().querySelector('[data-setup-action="return-journal"]')?.disabled) {
    throw new Error('stale status resolve overwrote can_change_journal back to false');
  }

  // Focused #setup-name fast path with open return-journal confirm dialog updates both buttons without moving focus.
  unlockedBtn.click();
  const nameInput = $('setup-name');
  if (!nameInput) throw new Error('expected #setup-name input on mark step');
  nameInput.focus();
  window.journalApp.receive({ type: 'flow', view: markView, can_change_journal: false });
  if (document.activeElement !== nameInput) throw new Error('flow update moved focus off #setup-name');
  if (!root().querySelector('[data-setup-action="return-journal"]')?.disabled) {
    throw new Error('return-journal stayed enabled on #setup-name fast path');
  }
  if (!root().querySelector('[data-confirm="return-journal"]')?.querySelector('[data-confirm-action="switch"]')?.disabled) {
    throw new Error('return-journal confirm stayed enabled on #setup-name fast path');
  }
  window.journalApp.receive({ type: 'flow', view: markView, can_change_journal: true });
  if (document.activeElement !== nameInput) throw new Error('unlock flow update moved focus off #setup-name');
  if (root().querySelector('[data-setup-action="return-journal"]')?.disabled) {
    throw new Error('return-journal stayed disabled after unlock on #setup-name fast path');
  }
  if (root().querySelector('[data-confirm="return-journal"]')?.querySelector('[data-confirm-action="switch"]')?.disabled) {
    throw new Error('return-journal confirm stayed disabled after unlock on #setup-name fast path');
  }

  // Focused unnamed folder input fast path also updates return-journal and its confirm button.
  const folderView = view({ phase: 'folder', step: 2, creating_new_journal: true, journal_path: 'C:\\journal-new' });
  window.journalApp.receive({ type: 'flow', view: folderView, can_change_journal: true });
  if (!root().querySelector('[data-confirm="return-journal"]')) {
    root().querySelector('[data-setup-action="return-journal"]').click();
  }
  const folderConfirmBtn = () => root().querySelector('[data-confirm="return-journal"]')?.querySelector('[data-confirm-action="switch"]');
  if (!folderConfirmBtn()) throw new Error('expected open return-journal confirm on folder step');
  const folderInput = root().querySelector('input[type="text"]');
  if (!folderInput) throw new Error('expected unnamed folder input');
  folderInput.focus();
  window.journalApp.receive({ type: 'flow', view: folderView, can_change_journal: false });
  if (document.activeElement !== folderInput) throw new Error('flow update moved focus off folder input');
  if (!root().querySelector('[data-setup-action="return-journal"]')?.disabled) {
    throw new Error('return-journal stayed enabled on folder input fast path');
  }
  if (!folderConfirmBtn()?.disabled) {
    throw new Error('return-journal confirm stayed enabled on folder input fast path');
  }
  window.journalApp.receive({ type: 'flow', view: folderView, can_change_journal: true });
  if (root().querySelector('[data-setup-action="return-journal"]')?.disabled) {
    throw new Error('return-journal stayed disabled after unlock on folder input fast path');
  }
  if (folderConfirmBtn()?.disabled) {
    throw new Error('return-journal confirm stayed disabled after unlock on folder input fast path');
  }
  root().querySelector('[data-setup-action="return-journal"]').click();

  // Queue a manual cmd:flow request, land on home -> location pane locked, verify both flow push and cmd:flow reply unlock it.
  while (inbox.length > 0) inbox.shift();
  window.journalApp.receive({ type: 'flow', view: markView, can_change_journal: true });
  flowPlan.push({ manual: true });
  root().querySelector('[data-focus-key="mark:try"]').click();
  await flush();
  const pendingFlow = inbox.shift();
  if (!pendingFlow || pendingFlow.cmd !== 'flow') {
    throw new Error(`expected pending manual flow call, got ${JSON.stringify(pendingFlow)}`);
  }

  const lockedHomeStatus = { ...baseStatus, folders: makeFolders({ can_change_journal: false }) };
  statusPlan.push(lockedHomeStatus);
  identityPlan.push({ committed: true, instance_id: 'inst-old', mark: cachedSeedMark() });
  paint(view({ phase: 'home', step: null, authoritative: true, continuation_pending: false }));
  await flush();
  if ($('pane').textContent.includes('stale status boom')) {
    throw new Error('stale status reject leaked error message across journal switch');
  }
  window.journalApp.receive({ type: 'status', status: lockedHomeStatus });
  click('location');
  await flush();
  if (!$('pane').querySelector('#start-new-journal')?.disabled) {
    throw new Error('expected #start-new-journal disabled while locked on location pane');
  }
  window.journalApp.receive({
    type: 'flow',
    view: view({ phase: 'home', step: null, authoritative: true, continuation_pending: false }),
    can_change_journal: true,
  });
  if ($('pane').querySelector('#start-new-journal')?.disabled) {
    throw new Error('flow push did not re-enable #start-new-journal on location pane');
  }
  window.journalApp.receive({
    type: 'flow',
    view: view({ phase: 'home', step: null, authoritative: true, continuation_pending: false }),
    can_change_journal: false,
  });
  if (!$('pane').querySelector('#start-new-journal')?.disabled) {
    throw new Error('flow push did not re-disable #start-new-journal on location pane');
  }
  send(pendingFlow.id, true, {
    value: view({ phase: 'home', step: null, authoritative: true, continuation_pending: false }),
    can_change_journal: true,
  });
  await flush();
  if ($('pane').querySelector('#start-new-journal')?.disabled) {
    throw new Error('cmd:flow reply did not re-enable #start-new-journal on location pane');
  }
}
pass('flow can_change_journal sync across switch, stale-status epoch guard, focused-input fast paths, confirm dialog, push, and cmd:flow reply');

// ---------------------------------------------------------------------------
// Location pane: continuation lock explanation, aria-describedby, transitions,
// duplicate suppression, stale-error clear, and negative twins
// ---------------------------------------------------------------------------
{
  const flush = async () => {
    await Promise.resolve();
    await Promise.resolve();
    await new Promise(r => setTimeout(r, 0));
  };
  const expectedLockText = globalThis.SolstoneI18nBundles['journal-windows-app'].render(
    'en-US',
    'journal.windows.error.setup.continuation',
    [],
    { useIsolating: false },
  );
  const otherPath = 'C:\\journal-other';
  const makeStatus = (folderOverrides = {}, journalPath = 'C:\\journal-main') => ({
    ...statusBody('running', true),
    set_up: true,
    service: { ...statusBody('running', true).service, journal: journalPath },
    folders: {
      can_change_journal: true,
      can_change_journal_reason: null,
      new_journal_confirm: { title: 't', body: 'b', hosted: false },
      other_journals: [{ path: otherPath, confirm_title: 't', confirm_body: 'b', hosted_share_other: null, same_mark: false }],
      return_journal: null,
      ...folderOverrides,
    },
  });
  const homeView = (extra = {}) => view({ phase: 'home', step: null, authoritative: true, continuation_pending: false, ...extra });
  const pushFlow = (extra = {}) => window.journalApp.receive({ type: 'flow', view: homeView(), ...extra });
  const pushStatus = (folderOverrides = {}, journalPath = 'C:\\journal-main') =>
    window.journalApp.receive({ type: 'status', status: makeStatus(folderOverrides, journalPath) });

  const startBtn = () => $('pane').querySelector('#start-new-journal');
  const switchBtn = () => $('pane').querySelector('[data-switch-journal]');
  const startConfirmBtn = () => $('pane').querySelector('[data-confirm-action="start-new"]');
  const switchConfirmBtn = () => $('pane').querySelector('[data-confirm-action="switch"]');
  const lockNotes = () => $('pane').querySelectorAll('#folder-change-lock-note');
  const assertNoNote = (label) => {
    if (lockNotes().length !== 0) throw new Error(`${label}: unexpected #folder-change-lock-note`);
    for (const btn of [startBtn(), switchBtn(), startConfirmBtn(), switchConfirmBtn()]) {
      if (btn && btn.hasAttribute('aria-describedby')) {
        throw new Error(`${label}: unexpected aria-describedby on ${btn.id || btn.getAttribute('data-confirm-action') || 'switch'}`);
      }
    }
  };
  const assertSingleNoteIn = (sectionSelector, label) => {
    const notes = lockNotes();
    if (notes.length !== 1) throw new Error(`${label}: expected 1 #folder-change-lock-note, got ${notes.length}`);
    const note = notes[0];
    if (note.getAttribute('data-folder-lock') !== 'continuation') {
      throw new Error(`${label}: wrong data-folder-lock attribute`);
    }
    if (note.textContent !== expectedLockText) {
      throw new Error(`${label}: lock note text did not match catalog key`);
    }
    const section = $('pane').querySelector(sectionSelector);
    if (!section || !section.children.includes(note)) {
      throw new Error(`${label}: lock note not placed directly inside ${sectionSelector}`);
    }
    return { note, section };
  };

  // Start unlocked on location pane with both start-new and other_journals visible.
  pushStatus();
  pushFlow({ can_change_journal: true, can_change_journal_reason: null });
  click('location');
  await flush();
  assertNoNote('unlocked');

  // Open start-new confirm, then lock with continuation: single note above #start-new-journal, aria-describedby on buttons + open confirm.
  startBtn().click();
  pushStatus({ can_change_journal: false, can_change_journal_reason: 'continuation' });
  {
    const { note, section } = assertSingleNoteIn('section.another-journal', 'continuation-locked');
    const btnIdx = section.children.indexOf(startBtn());
    const noteIdx = section.children.indexOf(note);
    if (noteIdx === -1 || btnIdx === -1 || noteIdx > btnIdx) {
      throw new Error('continuation-locked: note must appear before #start-new-journal');
    }
    for (const btn of [startBtn(), switchBtn(), startConfirmBtn()]) {
      if (!btn?.disabled) throw new Error('continuation-locked: button stayed enabled');
      if (btn.getAttribute('aria-describedby') !== 'folder-change-lock-note') {
        throw new Error('continuation-locked: missing aria-describedby');
      }
    }
  }

  // Reverse transition continuation -> busy (same can_change_journal: false): note removed, open confirm has no aria-describedby, buttons stay disabled.
  pushFlow({ can_change_journal: false, can_change_journal_reason: 'busy' });
  assertNoNote('continuation-to-busy');
  if (!startBtn()?.disabled || !switchBtn()?.disabled || !startConfirmBtn()?.disabled) {
    throw new Error('continuation-to-busy: buttons did not stay disabled');
  }

  // Check open switch confirm under continuation and busy negative twin.
  pushFlow({ can_change_journal: true, can_change_journal_reason: null });
  switchBtn().click();
  pushFlow({ can_change_journal: false, can_change_journal_reason: 'continuation' });
  if (switchConfirmBtn()?.getAttribute('aria-describedby') !== 'folder-change-lock-note' || !switchConfirmBtn()?.disabled) {
    throw new Error('continuation-locked: open switch confirm missing disabled/aria-describedby');
  }
  // Omitted reason with can_change_journal: false clears stale continuation reason (no fallback shim).
  pushFlow({ can_change_journal: false });
  assertNoNote('omitted-reason-from-continuation');
  if (!startBtn()?.disabled || !switchBtn()?.disabled || !switchConfirmBtn()?.disabled) {
    throw new Error('omitted-reason-from-continuation: buttons did not stay disabled');
  }

  // Unreadable continuation marker fails closed (buttons disabled) and shows a truthful unreadable note, not the setup-continuation note.
  pushFlow({ can_change_journal: false, can_change_journal_reason: 'continuation_unreadable' });
  const unreadableNote = $('pane').querySelector('[data-folder-lock="continuation_unreadable"]');
  if (!unreadableNote || unreadableNote.id !== 'folder-change-lock-note') {
    throw new Error('continuation-unreadable: missing truthful unreadable note');
  }
  const unreadableText = globalThis.SolstoneI18nBundles['journal-windows-app'].render(
    'en-US',
    'journal.windows.error.setup.continuation.unreadable',
    [],
    { useIsolating: false },
  );
  if (unreadableNote.textContent !== unreadableText) {
    throw new Error(`continuation-unreadable: unexpected note text ${unreadableNote.textContent}`);
  }
  if (!startBtn()?.disabled || !switchBtn()?.disabled || !switchConfirmBtn()?.disabled) {
    throw new Error('continuation-unreadable: buttons did not stay disabled');
  }

  // Forward transition continuation_unreadable -> continuation reveals note.
  pushFlow({ can_change_journal: false, can_change_journal_reason: 'continuation' });
  assertSingleNoteIn('section.another-journal', 'unreadable-to-continuation');

  // Forward transition busy -> continuation (same can_change_journal: false) reveals note.
  pushFlow({ can_change_journal: false, can_change_journal_reason: 'busy' });
  assertNoNote('busy-before-continuation');
  pushFlow({ can_change_journal: false, can_change_journal_reason: 'continuation' });
  assertSingleNoteIn('section.another-journal', 'busy-to-continuation');

  // Unlock via flow push removes note and aria-describedby.
  pushFlow({ can_change_journal: true, can_change_journal_reason: null });
  assertNoNote('unlock-via-flow-push');
  if (startBtn()?.disabled || switchBtn()?.disabled) {
    throw new Error('unlock-via-flow-push: buttons stayed disabled');
  }

  // Omitted reason when transitioning from unlocked stays without note.
  pushFlow({ can_change_journal: false });
  assertNoNote('omitted-reason-from-unlocked');

  // Unlock via status (applyStatus).
  pushFlow({ can_change_journal: false, can_change_journal_reason: 'continuation' });
  assertSingleNoteIn('section.another-journal', 'before-status-unlock');
  pushStatus({ can_change_journal: true, can_change_journal_reason: null });
  assertNoNote('unlock-via-status');

  // state.flow.continuation_pending flipping true/false with can_change_journal omitted shows and clears note.
  window.journalApp.receive({ type: 'flow', view: homeView({ continuation_pending: true }) });
  assertSingleNoteIn('section.another-journal', 'flow-view-continuation-true');
  window.journalApp.receive({ type: 'flow', view: homeView({ continuation_pending: false }) });
  assertNoNote('flow-view-continuation-false');

  // Queue manual cmd:flow from home, switch to location locked, verify cmd:flow reply unlocks.
  while (inbox.length > 0) inbox.shift();
  click('home');
  await flush();
  flowPlan.push({ manual: true });
  $('pane').querySelector('[data-intent="continue-solstone"]').click();
  await flush();
  const manualFlow = inbox.find(m => m.cmd === 'flow');
  if (!manualFlow) throw new Error('expected pending manual cmd:flow from home');
  click('location');
  await flush();
  pushStatus({ can_change_journal: false, can_change_journal_reason: 'continuation' });
  assertSingleNoteIn('section.another-journal', 'before-flow-reply-unlock');
  send(manualFlow.id, true, { value: homeView(), can_change_journal: true, can_change_journal_reason: null });
  await flush();
  assertNoNote('unlock-via-flow-reply');

  // Duplicate suppression + stale-error clear on applyStatus and applyFlowUpdate, plus negative twins.
  const triggerStartError = async (msg) => {
    startNewPlan.push({ fail: msg });
    startBtn().click();
    startConfirmBtn().click();
    await flush();
  };
  await triggerStartError(expectedLockText);
  if ($('pane').querySelectorAll('p.error').length !== 1) {
    throw new Error('unlocked race refusal: expected p.error equal to continuation text to render when not locked');
  }
  pushStatus({ can_change_journal: false, can_change_journal_reason: 'continuation' });
  assertSingleNoteIn('section.another-journal', 'suppressed-duplicate-error');
  if ($('pane').querySelectorAll('p.error').length !== 0) {
    throw new Error('suppressed-duplicate-error: duplicate p.error rendered alongside lock note');
  }
  // Unlock via applyStatus clears stale continuation error.
  pushStatus({ can_change_journal: true, can_change_journal_reason: null });
  assertNoNote('stale-clear-via-status');
  if ($('pane').querySelectorAll('p.error').length !== 0) {
    throw new Error('stale-clear-via-status: stale continuation p.error survived status unlock');
  }

  // Unlock via applyFlowUpdate also clears stale continuation error.
  await triggerStartError(expectedLockText);
  pushFlow({ can_change_journal: false, can_change_journal_reason: 'continuation' });
  if ($('pane').querySelectorAll('p.error').length !== 0) {
    throw new Error('flow-path duplicate p.error rendered alongside lock note');
  }
  pushFlow({ can_change_journal: true, can_change_journal_reason: null });
  assertNoNote('stale-clear-via-flow');
  if ($('pane').querySelectorAll('p.error').length !== 0) {
    throw new Error('stale-clear-via-flow: stale continuation p.error survived flow unlock');
  }

  // Unrelated folderError is preserved across continuation lock and unlock.
  const unrelatedErr = 'unrelated switch failure';
  await triggerStartError(unrelatedErr);
  pushStatus({ can_change_journal: false, can_change_journal_reason: 'continuation' });
  if ($('pane').querySelector('p.error')?.textContent !== unrelatedErr) {
    throw new Error('unrelated error was suppressed while continuation-locked');
  }
  pushStatus({ can_change_journal: true, can_change_journal_reason: null });
  if ($('pane').querySelector('p.error')?.textContent !== unrelatedErr) {
    throw new Error('unrelated error was cleared on continuation unlock');
  }

  // Unlock via applyFlowUpdate while #firstrun is visible clears stale continuation error before renderFlow paints.
  pushStatus({
    can_change_journal: true,
    can_change_journal_reason: null,
    return_journal: {
      path: otherPath,
      label: `go back to the journal in ${otherPath}`,
      confirm_title: 't',
      confirm_body: 'b',
      hosted_share_other: null,
      same_mark: false,
    },
  });
  const folderStep = view({ phase: 'folder', step: 2, creating_new_journal: true, journal_path: 'C:\\journal-new' });
  window.journalApp.receive({ type: 'flow', view: folderStep, can_change_journal: true, can_change_journal_reason: null });
  if (!$('main').hidden) throw new Error('expected #firstrun visible on folder step');
  switchPlan.push({ fail: expectedLockText });
  root().querySelector('[data-setup-action="return-journal"]').click();
  root().querySelector('[data-confirm="return-journal"]').querySelector('[data-confirm-action="switch"]').click();
  await flush();
  if (!root().querySelector('.setup-folder-error')) {
    throw new Error('expected setup-folder-error on #firstrun after continuation refusal');
  }
  window.journalApp.receive({ type: 'flow', view: folderStep, can_change_journal: false, can_change_journal_reason: 'continuation' });
  window.journalApp.receive({ type: 'flow', view: folderStep, can_change_journal: true, can_change_journal_reason: null });
  if (!$('main').hidden) throw new Error('expected #firstrun still visible after folder-step unlock');
  if (root().querySelector('.setup-folder-error')) {
    throw new Error('stale setup-folder-error remained visible in #firstrun after flow unlock');
  }

  // Return to main -> location and also verify resting-flow unlock clears stale error before render().
  window.journalApp.receive({ type: 'flow', view: homeView({ resting: true }), can_change_journal: true, can_change_journal_reason: null });
  click('location');
  await flush();
  await triggerStartError(expectedLockText);
  pushFlow({ can_change_journal: false, can_change_journal_reason: 'continuation' });
  window.journalApp.receive({ type: 'flow', view: homeView({ resting: true }), can_change_journal: true, can_change_journal_reason: null });
  assertNoNote('stale-clear-via-resting-flow');
  if ($('pane').querySelectorAll('p.error').length !== 0) {
    throw new Error('stale continuation p.error survived resting-flow unlock');
  }

  // Empty journalPath with other_journals renders lock note inside section.other-journals-section.
  pushStatus({ can_change_journal: false, can_change_journal_reason: 'continuation' }, '');
  {
    const { note, section } = assertSingleNoteIn('section.other-journals-section', 'empty-journal-with-others');
    if (section.children[0]?.tagName !== 'H2' || section.children[1] !== note) {
      throw new Error('empty-journal-with-others: note must sit directly under h2');
    }
    if (switchBtn()?.getAttribute('aria-describedby') !== 'folder-change-lock-note' || !switchBtn()?.disabled) {
      throw new Error('empty-journal-with-others: switch button missing disabled/aria-describedby');
    }
  }

  // Empty journalPath with no other_journals renders no orphan note.
  pushStatus({ can_change_journal: false, can_change_journal_reason: 'continuation', other_journals: [] }, '');
  assertNoNote('empty-journal-no-others');

  // Offer dismissal only for the selection native verified. Replacing that
  // selection must invalidate the old button and any reply already in flight.
  pushStatus();
  const skip = () => $('pane').querySelector('#dismiss-handoff');
  const lockFor = (id, extra = {}) => pushFlow({
    can_change_journal: false,
    can_change_journal_reason: 'continuation',
    view: homeView({ continuation_pending: true, dismiss_handoff_id: id, ...extra }),
  });
  const unlock = { can_change_journal: true, can_change_journal_reason: null, value: homeView() };
  lockFor(null);
  if (skip()) throw new Error('pending flag alone offered dismissal');
  lockFor('a');
  const oldButton = skip();
  if (!oldButton || oldButton.disabled || oldButton.getAttribute('aria-describedby') !== lockNotes()[0]?.id) {
    throw new Error('missing dismissal or accessible explanation');
  }
  lockFor('a', { busy: true });
  if (!skip()?.disabled) throw new Error('busy setup allowed dismissal');
  lockFor('b');
  inbox.length = 0;
  oldButton.click();
  if (inbox.length) throw new Error('retired button sent a dismissal');
  skip().click();
  if (!skip()?.disabled || !startBtn()?.disabled || !switchBtn()?.disabled) {
    throw new Error('folder controls enabled while dismissing');
  }
  const pending = inbox.shift();
  if (pending?.cmd !== 'dismissHandoff' || pending.args.handoff_id !== 'b'
      || pending.args.journal_root !== 'C:\\journal-main') {
    throw new Error('dismissal lost the selection that was shown');
  }
  lockFor('c');
  send(pending.id, true, unlock);
  await flush();
  if (!skip() || !startBtn()?.disabled || !switchBtn()?.disabled) {
    throw new Error('late success unlocked another setup');
  }
  skip().click();
  lockFor(undefined); // activation while the native command holds the busy gate
  send(inbox.shift().id, false, { error: 'in progress', code: 'handoff_claimed' });
  await flush();
  if (skip() || !startBtn()?.disabled || !switchBtn()?.disabled || lockNotes()[0]?.getAttribute('role') !== 'alert') {
    throw new Error('claimed handoff still offered dismissal');
  }
  lockFor('d');
  skip().click();
  fail('unverified');
  await flush();
  if ($('pane').querySelector('p.error')?.getAttribute('role') !== 'alert'
    || !startBtn()?.disabled || !switchBtn()?.disabled || !skip() || skip().disabled) {
    throw new Error('failed dismissal must explain the refusal and keep the lock');
  }
  skip().focus();
  pressEnter();
  let delayedBusy = null;
  statusPlan.push(id => { delayedBusy = id; });
  window.journalApp.receive({ type: 'shown' });
  await flush();
  if (delayedBusy == null) throw new Error('expected a refresh during dismissal');
  lockFor(undefined);
  send(inbox.shift().id, true, unlock);
  await flush();
  if (skip() || $('pane').querySelector('p.error') || startBtn()?.disabled || switchBtn()?.disabled || inbox.length) {
    throw new Error('dismissal did not restore folder actions in place');
  }
  if (document.activeElement !== startBtn()) throw new Error('dismissal lost keyboard focus');
  send(delayedBusy, true, { value: makeStatus({ can_change_journal: false, can_change_journal_reason: 'busy' }) });
  await flush();
  if (startBtn()?.disabled || switchBtn()?.disabled) throw new Error('delayed busy status relocked folders');
  assertNoNote('handoff dismissed');
  pass('explicit handoff dismissal guards, stale selections, refusal and refresh');

  // Leave shared state clean and unlocked for subsequent tests.
  pushStatus({ can_change_journal: true, can_change_journal_reason: null });
  pushFlow({ can_change_journal: true, can_change_journal_reason: null });
  startBtn().click();
  startBtn().click();
  await flush();
  assertNoNote('teardown-clean');
}
pass('location pane continuation lock explanation, aria-describedby, transitions, duplicate suppression, and stale-error clear');

// ---------------------------------------------------------------------------
// Local-network bind_failed recovery and negative twins on Windows devices pane
// ---------------------------------------------------------------------------
{
  const runningStatus = {
    ...statusBody('running', true),
    set_up: true,
    service: { ...statusBody('running', true).service, journal: 'C:\\journal-net' },
  };
  const openDevicesPane = async (networkPayload) => {
    localNetworkGetPlan.push(networkPayload);
    statusPlan.push(runningStatus);
    identityPlan.push({ committed: true, instance_id: 'inst-net', mark: cachedSeedMark() });
    paint(view({ phase: 'home', step: null, authoritative: true }));
    await new Promise(r => setTimeout(r, 0));
    click('devices');
    await new Promise(r => setTimeout(r, 0));
  };

  // Negative twin: healthy open=true, bind_failed=false shows close CTA and requires confirmation;
  // agents_on_network=true hides the button when not bind_failed.
  await openDevicesPane({ open: true, windows_asks: true, listening_on: 'local_network', bind_failed: false });
  let section = $('pane').querySelector('section.network');
  if (!section) throw new Error('expected network section when windows_asks is true');
  const closeCta = section.querySelector('button')?.textContent?.trim();
  if (!closeCta) throw new Error('expected close button on healthy open Windows journal');
  section.querySelector('button').click();
  section = $('pane').querySelector('section.network');
  if (!section.querySelector('.confirm[role="alertdialog"]')) {
    throw new Error('healthy open journal did not require close confirmation');
  }

  // Transition to bind_failed=true while confirmClose was open clears confirmClose and shows open CTA.
  localNetworkGetPlan.push({
    open: true,
    windows_asks: true,
    listening_on: 'not_listening',
    bind_failed: true,
    agents_on_network: true,
  });
  click('devices');
  await new Promise(r => setTimeout(r, 0));
  section = $('pane').querySelector('section.network');
  if (section.querySelector('.confirm[role="alertdialog"]')) {
    throw new Error('bind_failed did not clear open confirmClose dialog');
  }
  const openCta = section.querySelector('button')?.textContent?.trim();
  if (!openCta || openCta === closeCta) {
    throw new Error(`expected open CTA under bind_failed + agents_on_network, got ${openCta}`);
  }

  // Clicking open CTA under bind_failed calls POST /open directly (no close confirm);
  // HTTP 500 shows inline error and keeps open CTA retryable; second try recovers.
  const postsBefore = calls.filter(c => c.cmd === 'convey' && c.args?.path === '/app/network/local-network/open').length;
  localNetworkPostPlan.push({ fail: 'bind failed', status: 500 });
  localNetworkGetPlan.push({ open: false, windows_asks: true, listening_on: 'not_listening', bind_failed: true });
  section.querySelector('button').click();
  await new Promise(r => setTimeout(r, 0));
  const postsAfterFail = calls.filter(c => c.cmd === 'convey' && c.args?.path === '/app/network/local-network/open').length;
  if (postsAfterFail !== postsBefore + 1) throw new Error('bind_failed click did not send POST /open immediately');
  section = $('pane').querySelector('section.network');
  if (!section.querySelector('p.error[role="alert"]')) {
    throw new Error('HTTP 500 did not render inline error alert');
  }
  if (section.querySelector('button')?.textContent?.trim() !== openCta) {
    throw new Error('open CTA disappeared after HTTP 500');
  }

  // Out-of-band recovery via loadDevices clears stale state.networkError.
  localNetworkGetPlan.push({
    open: true,
    windows_asks: true,
    listening_on: 'local_network',
    bind_failed: false,
    agents_on_network: true,
  });
  click('devices');
  await new Promise(r => setTimeout(r, 0));
  section = $('pane').querySelector('section.network');
  if (section.querySelector('p.error[role="alert"]')) {
    throw new Error('stale networkError did not clear after out-of-band recovery');
  }
  if (section.querySelector('button')) {
    throw new Error('agents_on_network=true with bind_failed=false should hide toggle button');
  }

  // Pairing modal under network-closed + bind_failed hides pairThisPc and keeps open CTA retryable.
  localNetworkGetPlan.push({ open: false, windows_asks: true, listening_on: 'this_pc', bind_failed: false });
  click('devices');
  await new Promise(r => setTimeout(r, 0));
  pairStartPlan.push({ fail: 'closed', code: 'local_network_closed', status: 409 });
  $('pane').querySelector('button.primary').click();
  await new Promise(r => setTimeout(r, 0));
  const modalBefore = $('pane').querySelector('section.pairing');
  const actionsBefore = modalBefore?.querySelector('.actions.tight')?.querySelectorAll('button') || [];
  if (!modalBefore || actionsBefore.length !== 3) {
    throw new Error(`expected 3 recovery buttons while loopback listens, got ${actionsBefore.length}`);
  }
  localNetworkPostPlan.push({ fail: 'bind failed', status: 500 });
  localNetworkGetPlan.push({ open: false, windows_asks: true, listening_on: 'not_listening', bind_failed: true });
  modalBefore.querySelector('button.primary').click();
  await new Promise(r => setTimeout(r, 0));
  const modalAfterFail = $('pane').querySelector('section.pairing');
  const actionsAfterFail = modalAfterFail?.querySelector('.actions.tight')?.querySelectorAll('button') || [];
  if (!modalAfterFail || actionsAfterFail.length !== 2) {
    throw new Error(`expected pairThisPc hidden when bind_failed leaves loopback unbound, got ${actionsAfterFail.length}`);
  }
  if (!modalAfterFail.querySelector('p.error[role="alert"]')) {
    throw new Error('expected inline error in pairing modal after bind_failed 500');
  }
  localNetworkPostPlan.push({ open: true, listening_on: 'local_network', bind_failed: false });
  localNetworkGetPlan.push({ open: true, windows_asks: true, listening_on: 'local_network', bind_failed: false });
  pairStartPlan.push({ pair_link: 'https://pair.example/recovered', nonce: 'nonce-ok', expires_in: 60 });
  modalAfterFail.querySelector('button.primary').click();
  await new Promise(r => setTimeout(r, 0));
  if (!$('pane').textContent.includes('https://pair.example/recovered')) {
    throw new Error('retry from pairing modal did not recover and mint pairing link');
  }
}
pass('Windows local-network bind_failed recovery, stale error clear, pairing modal, and negative twins');

{
  document.documentElement.lang = 'mr';
  const { formatLocale } = await import('../ui/i18n.js?mr');
  const shown = [
    new Intl.RelativeTimeFormat(formatLocale, { numeric: 'auto' }).format(-3, 'day'),
    new Date(Date.UTC(2026, 11, 28)).toLocaleDateString(formatLocale, { month: 'short', day: 'numeric', year: 'numeric', timeZone: 'UTC' }),
  ];
  if (shown.join('|') !== '3 दिवसांपूर्वी|28 डिसें, 2026') throw new Error(`Marathi digits: ${shown.join('|')}`);
  document.documentElement.lang = 'en-US';
}
pass('the Marathi formatting tag writes dates and "days ago" in 0-9');

{
  document.documentElement.lang = 'my';
  const { formatLocale } = await import('../ui/i18n.js?my');
  if (formatLocale !== 'my-u-nu-latn') throw new Error(`Burmese formatLocale: ${formatLocale}`);
  const shown = [
    new Intl.RelativeTimeFormat(formatLocale, { numeric: 'auto' }).format(-3, 'day'),
    new Date(Date.UTC(2026, 11, 28)).toLocaleDateString(formatLocale, { month: 'short', day: 'numeric', year: 'numeric', timeZone: 'UTC' }),
  ].join('|');
  if (!shown.includes('3') || !shown.includes('28') || !shown.includes('2026') || /[\u1040-\u1049]/.test(shown)) {
    throw new Error(`Burmese digits: ${shown}`);
  }
  document.documentElement.lang = 'en-US';
}
pass('the Burmese formatting tag writes dates and "days ago" in 0-9');

console.log(`DOM CASES: ${passed} passed`);
