// SPDX-License-Identifier: AGPL-3.0-only
// Copyright (c) 2026 sol pbc

// Zero-browser Node DOM pseudo-locale sweep for the Windows journal app.
// Loads ui/app.js + ui/mark.js against a throwaway en-XA classic api.js bundle
// and synthetic en-XA setup-copy JSON, drives every setup/home/location/run/
// devices/pairing/network/backup/startup/updates/error/refusal state, and
// emits all rendered DOM text nodes, aria/title/placeholder/alt attrs, and
// document metadata as JSON for strict unbracketed-text checking.

import '../../../../tests/node/solstone-node-test-guard.js';
import { readFileSync, writeFileSync } from 'node:fs';
import { dirname, join, resolve } from 'node:path';
import { fileURLToPath, pathToFileURL } from 'node:url';

const unhandledRejections = [];
process.on('unhandledRejection', (reason) => {
  unhandledRejections.push(String(reason?.stack || reason));
});

function argValue(flag) {
  const idx = process.argv.indexOf(flag);
  if (idx === -1 || idx + 1 >= process.argv.length) return null;
  return process.argv[idx + 1];
}

const bundlePath = argValue('--bundle');
const setupCopyPath = argValue('--setup-copy');
const reportPath = argValue('--report');
if (!bundlePath || !setupCopyPath || !reportPath) {
  console.error('usage: pseudo_locale_dom.mjs --bundle <api.js> --setup-copy <setup-copy.json> --report <out.json>');
  process.exit(2);
}

const here = dirname(fileURLToPath(import.meta.url));
const html = readFileSync(join(here, '../ui/index.html'), 'utf8');
const setupCopy = JSON.parse(readFileSync(resolve(setupCopyPath), 'utf8'));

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
        child.parentNode.childNodes = child.parentNode.childNodes.filter(n => n !== child);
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
    this.parentNode.childNodes = this.parentNode.childNodes.filter(n => n !== this);
    this.parentNode = null;
  }
  contains(node) {
    let cur = node;
    while (cur) {
      if (cur === this) return true;
      cur = cur.parentNode;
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
  get textContent() { return this.data; }
  set textContent(v) { this.data = String(v); }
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
        for (const n of names) set.add(n);
        self.className = [...set].join(' ');
      },
      remove(...names) {
        const drop = new Set(names);
        self.className = self.className.split(/\s+/).filter(n => n && !drop.has(n)).join(' ');
      },
      toggle(name, force) {
        const on = force === undefined ? !this.contains(name) : Boolean(force);
        if (on) this.add(name); else this.remove(name);
        return on;
      },
      contains(name) {
        return self.className.split(/\s+/).includes(name);
      },
    };
  }
  get className() { return this._className; }
  set className(v) { this._className = v == null ? '' : String(v); }
  get value() { return this._value; }
  set value(v) { this._value = String(v); }
  get disabled() { return this._disabled; }
  set disabled(v) { this._disabled = Boolean(v); }
  set tabIndex(v) { this._tabIndex = v; this.attributes.tabindex = String(v); }
  get textContent() { return this.childNodes.map(c => c.textContent).join(''); }
  set textContent(v) {
    this.childNodes = [];
    const t = new DomText(v ?? '');
    t.parentNode = this;
    this.childNodes = [t];
  }
  get children() { return this.childNodes.filter(c => c.nodeType === 1); }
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
  focus() { document.activeElement = this; }
  select() {}
  click() {
    const event = { type: 'click', currentTarget: this, target: this };
    for (const h of this.listeners.click || []) h(event);
  }
  dispatchEvent(event) {
    const type = typeof event === 'string' ? event : event?.type;
    const payload = typeof event === 'string'
      ? { type, currentTarget: this, target: this, preventDefault() {} }
      : { preventDefault() {}, ...event, currentTarget: this, target: this };
    for (const h of this.listeners[type] || []) h(payload);
    return true;
  }
  querySelector(selector) { return query(this, selector); }
  querySelectorAll(selector) {
    const out = [];
    for (const el of descendants(this)) if (matches(el, selector)) out.push(el);
    return out;
  }
}

function descendants(node) {
  const out = [];
  const stack = [node];
  while (stack.length) {
    const cur = stack.pop();
    if (cur !== node) out.push(cur);
    if (cur.childNodes) {
      for (let i = cur.childNodes.length - 1; i >= 0; i -= 1) stack.push(cur.childNodes[i]);
    }
  }
  return out;
}

function matches(el, selector) {
  if (!(el instanceof DomElement)) return false;
  let s = selector.trim();
  if (!s) return false;
  const tag = s.match(/^([a-zA-Z0-9_-]+)/);
  if (tag) {
    if (el.localName !== tag[1].toLowerCase()) return false;
    s = s.slice(tag[1].length);
  }
  while (s.length) {
    if (s.startsWith('.')) {
      const m = s.match(/^\.([a-zA-Z0-9_-]+)/);
      if (!m || !el.classList.contains(m[1])) return false;
      s = s.slice(m[0].length);
    } else if (s.startsWith('#')) {
      const m = s.match(/^#([a-zA-Z0-9_-]+)/);
      if (!m || el.id !== m[1]) return false;
      s = s.slice(m[0].length);
    } else if (s.startsWith('[')) {
      const m = s.match(/^\[([a-zA-Z0-9_-]+)(?:=([^\]]+))?\]/);
      if (!m) return false;
      const val = m[2] !== undefined ? m[2].replace(/^["']|["']$/g, '') : undefined;
      if (val !== undefined ? el.getAttribute(m[1]) !== val : !el.hasAttribute(m[1])) return false;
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
      for (const el of descendants(node)) if (matches(el, part)) next.push(el);
    }
    current = next;
  }
  return current[0] || null;
}

const byId = new Map();
function makeShellElement(tag, id) {
  const el = new DomElement(tag);
  if (id) {
    el.id = id;
    el.attributes.id = id;
    byId.set(id, el);
  }
  return el;
}

const bodyEl = new DomElement('body');
const loadingEl = makeShellElement('div', 'loading');
const loadingP = new DomElement('p');
loadingP.className = 'muted';
loadingEl.append(loadingP);
const setupGround = makeShellElement('div', 'setup-ground');
setupGround.hidden = true;
const firstrun = makeShellElement('section', 'firstrun');
firstrun.hidden = true;
const mainEl = makeShellElement('div', 'main');
mainEl.hidden = true;
const sidebar = makeShellElement('nav', 'sidebar');
const panesList = makeShellElement('ul', 'panes');
const adminBtn = makeShellElement('button', 'admin-terminal');
const quitBtn = makeShellElement('button', 'quit');
sidebar.append(panesList, adminBtn, quitBtn);
const paneEl = makeShellElement('main', 'pane');
mainEl.append(sidebar, paneEl);
const overlayEl = makeShellElement('div', 'overlay');
overlayEl.hidden = true;
const overlayText = makeShellElement('p', 'overlay-text');
overlayEl.append(overlayText);
const announcerEl = makeShellElement('p', 'announcer');
announcerEl.setAttribute('role', 'status');
bodyEl.append(loadingEl, setupGround, firstrun, mainEl, announcerEl, overlayEl);

const document = {
  activeElement: bodyEl,
  body: bodyEl,
  documentElement: { lang: 'en-US' },
  fonts: { load: () => Promise.resolve([]) },
  getElementById(id) {
    if (byId.has(id)) return byId.get(id);
    for (const el of descendants(bodyEl)) if (el.id === id) return el;
    return null;
  },
  hasFocus() { return true; },
  querySelector(sel) { return query(bodyEl, sel); },
  querySelectorAll(sel) { return bodyEl.querySelectorAll(sel); },
  createElement(tag) {
    if (tag.toLowerCase() === 'canvas') {
      const el = new DomElement('canvas');
      el.getContext = () => ({
        save() {}, restore() {}, setTransform() {}, fill() {}, stroke() {},
        translate() {}, rotate() {}, scale() {}, beginPath() {}, roundRect() {},
        setLineDash() {}, fillText() {}, measureText() { return { width: 1 }; },
      });
      el.toBlob = cb => cb({ arrayBuffer: async () => new Uint8Array([1]).buffer });
      return el;
    }
    return new DomElement(tag);
  },
  createElementNS(_ns, tag) { return new DomElement(tag); },
  createTextNode(data) { return new DomText(data); },
  addEventListener() {},
  execCommand() { return false; },
};

// Dynamic mocks controlled per scenario.
let nextStatus = null;
let statusFail = null;
let nextUpdate = null;
let conveyHandler = async () => ({});
let nextFolders = null;
let openHandler = async () => ({});
let updateActionHandler = async () => nextUpdate;
let dismissHandoffHandler = async () => ({});

const pendingTimers = new Set();
const origSetInterval = globalThis.setInterval;
const origClearInterval = globalThis.clearInterval;
globalThis.setInterval = (fn, ms) => {
  const handle = origSetInterval(fn, Math.max(ms, 60000));
  pendingTimers.add(handle);
  return handle;
};
globalThis.clearInterval = (handle) => {
  pendingTimers.delete(handle);
  origClearInterval(handle);
};

globalThis.window = globalThis;
globalThis.addEventListener = () => {};
globalThis.document = document;
globalThis.Node = DomNode;
globalThis.Element = DomElement;
globalThis.Text = DomText;
globalThis.DomElement = DomElement;
globalThis.DOMParser = class {
  parseFromString(xmlString) {
    const doc = new DomElement('doc');
    const root = new DomElement('svg');
    doc.documentElement = root;
    doc.querySelector = () => null;
    root.querySelector = () => null;
    let inner = String(xmlString).trim();
    inner = inner.replace(/^<svg[^>]*>/i, '').replace(/<\/svg>$/i, '').trim();
    const tagRegex = /<([a-zA-Z0-9]+)\s*([^>]*?)(?:\/>|>[\s\S]*?<\/\1>|>)/g;
    let match;
    while ((match = tagRegex.exec(inner)) !== null) {
      const tagName = match[1].toLowerCase();
      const el = new DomElement(tagName);
      el.localName = tagName;
      const attrRegex = /([a-zA-Z0-9_-]+)=["']([^"']*)["']/g;
      let attrMatch;
      while ((attrMatch = attrRegex.exec(match[2])) !== null) {
        el.setAttribute(attrMatch[1], attrMatch[2]);
      }
      root.append(el);
    }
    return doc;
  }
};
globalThis.localStorage = {
  _map: new Map(),
  getItem(k) { return this._map.has(k) ? this._map.get(k) : null; },
  setItem(k, v) { this._map.set(k, String(v)); },
  removeItem(k) { this._map.delete(k); },
};
Object.defineProperty(globalThis, 'navigator', {
  configurable: true,
  value: { clipboard: { writeText: async () => true } },
});
globalThis.matchMedia = () => ({ matches: false, addEventListener() {} });
globalThis.qrcode = () => ({
  addData() {},
  make() {},
  getModuleCount() { return 5; },
  isDark(r, c) { return (r + c) % 2 === 0; },
});
globalThis.chrome = {
  webview: {
    postMessage(raw) {
      const msg = typeof raw === 'string' ? JSON.parse(raw) : raw;
      const { id, cmd, args } = msg;
      const reply = (ok, value, error) => {
        queueMicrotask(() => {
          window.journalApp.receive(ok ? { type: 'reply', id, ok: true, value } : { type: 'reply', id, ok: false, error });
        });
      };
      (async () => {
        if (cmd === 'init') {
          reply(true, {
            launch: 'sign-in',
            app_version: '2.0.116',
            about: 'journal 2.0.116 · windows 11 · x86_64',
            default_location: 'C:\\Users\\FxOwner\\journal',
            mark: null,
            setup_sequence_enabled: true,
            flow: baseFlow('welcome'),
            folders: nextFolders ?? baseFolders(),
          });
        } else if (cmd === 'status') {
          if (statusFail) {
            const err = statusFail;
            statusFail = null;
            reply(false, null, err);
          } else {
            reply(true, nextStatus ?? statusBody('running', true));
          }
        } else if (cmd === 'flow') {
          reply(true, baseFlow('welcome'));
        } else if (cmd === 'folders') {
          reply(true, nextFolders ?? baseFolders());
        } else if (cmd === 'diskUsage') {
          reply(true, 1024 * 1024 * 12);
        } else if (cmd === 'convey') {
          try {
            reply(true, await conveyHandler(args));
          } catch (e) {
            window.journalApp.receive({ type: 'reply', id, ok: false, error: e.message, code: e.code ?? null });
          }
        } else if (cmd === 'pairingStatus') {
          reply(true, { used: false });
        } else if (cmd === 'update') {
          try {
            reply(true, await updateActionHandler(args));
          } catch (e) {
            reply(false, null, e.message);
          }
        } else if (cmd === 'open') {
          try {
            reply(true, await openHandler(args));
          } catch (e) {
            reply(false, null, e.message);
          }
        } else if (cmd === 'signIn') {
          reply(true, { ...(nextStatus ?? statusBody('running', true)), service: { ...(nextStatus ?? statusBody('running', true)).service, starts_at_sign_in: Boolean(args?.on) } });
        } else if (cmd === 'dismissHandoff') {
          try {
            reply(true, await dismissHandoffHandler(args));
          } catch (e) {
            window.journalApp.receive({ type: 'reply', id, ok: false, error: e.message, code: e.code ?? null });
          }
        } else if (cmd === 'modelsReady') {
          reply(true, true);
        } else {
          reply(true, {});
        }
      })();
    },
  },
};

function baseMark(withNames = false) {
  const icon1 = { svg: '<path d="M0 0h10v10H0z"/>', rot: 0, color: { name: 'FxColorAlpha', hex: '#2255aa' } };
  const icon2 = { svg: '<circle cx="5" cy="5" r="5"/>', rot: 45, color: { name: 'FxColorBeta', hex: '#aa5522' } };
  if (withNames) {
    icon1.name = 'FxIconAlpha';
    icon2.name = 'FxIconBeta';
  }
  return { icon1, icon2, words: ['FxMarkWordAlpha', 'FxMarkWordBeta'] };
}

function idleDownload() {
  return { state: 'idle', attempt_id: null, bytes_done: 0, bytes_total: null, error: null };
}

function baseFlow(phase, extra = {}) {
  return {
    phase,
    step: phase === 'welcome' || phase === 'sign-in' ? 1 : phase === 'folder' ? 2 : phase === 'mark' ? 3 : phase === 'thinking' ? 4 : null,
    busy: false,
    resting: false,
    error: null,
    name_error: null,
    identity: { name: '', suggested_name: null, confirmed: false, has_valid_name: false },
    sign_in: true,
    copy: setupCopy,
    mark: { state: 'proposed', proposal_id: 'fx-prop-1', render: baseMark(false) },
    local_offered: true,
    default_line: setupCopy.thinking.default_line.replace('{size}', '2 GB'),
    thinking_download_bytes: 2_000_000_000,
    downloads: { speech: idleDownload(), thinking: idleDownload() },
    speech_retry: false,
    thinking_retry: false,
    thinking_cancel: false,
    thinking_saved: false,
    thinking_choice: null,
    setup_running: false,
    setup_failed: false,
    models: { showing: false, detail: null, pending: false },
    can_finalize: false,
    watch_downloads: false,
    destination_rejected: false,
    authoritative: true,
    thinking_capability: 'ok',
    thinking_fit_band: 'comfortable',
    thinking_recommended_choice: 'local',
    thinking_fit_summary: null,
    continuation_pending: false,
    solstone_download: false,
    creating_new_journal: false,
    waiting_for_restore: false,
    journal_path: 'C:\\Users\\FxOwner\\journal',
    ...extra,
  };
}

function baseFolders(extra = {}) {
  return {
    can_change_journal: true,
    can_change_journal_reason: null,
    other_journals: [
      { path: 'C:\\Users\\FxOwner\\alt\\journal', mark: baseMark(false) },
    ],
    new_journal_confirm: null,
    ...extra,
  };
}

function statusBody(display, installed = true) {
  return {
    display,
    set_up: true,
    answering: display === 'running',
    runtime_version: '2.0.116',
    about: 'journal 2.0.116 · windows 11 · x86_64',
    base: 'http://127.0.0.1:5015',
    service: {
      installed,
      running: display === 'running',
      journal: 'C:\\Users\\FxOwner\\journal',
      port: 5015,
      starts_at_sign_in: true,
    },
    can_change_journal: true,
    can_change_journal_reason: null,
  };
}

async function flush(turns = 6) {
  for (let i = 0; i < turns; i += 1) {
    await new Promise(resolve => setImmediate(resolve));
  }
}

const entries = [];
const scenarios = new Set();

function record(scenario, root, scope = 'ui') {
  scenarios.add(scenario);
  if (!root) return;
  const attrs = ['aria-label', 'title', 'placeholder', 'alt'];
  const stack = [root];
  while (stack.length) {
    const node = stack.pop();
    if (node.hidden) continue;
    if (node.nodeType === 3) {
      const t = node.data.trim();
      if (t) entries.push({ id: `${scenario}:text`, scope, text: t });
      continue;
    }
    if (node.nodeType === 1) {
      for (const a of attrs) {
        const v = node.getAttribute?.(a);
        if (v && v.trim()) entries.push({ id: `${scenario}:${a}`, scope, text: v.trim() });
      }
      if (node.classList?.contains('mark-words')) {
        const joined = node.textContent?.trim();
        if (joined) entries.push({ id: `${scenario}:mark_words`, scope, text: joined });
        continue;
      }
      if (node.localName === 'noscript' && node.textContent?.trim()) {
        entries.push({ id: `${scenario}:noscript`, scope, text: node.textContent.trim() });
      }
      if (node.childNodes) {
        for (let i = node.childNodes.length - 1; i >= 0; i -= 1) stack.push(node.childNodes[i]);
      }
    }
  }
}

function clickButton(root, label) {
  const btn = root.querySelectorAll('button').find(b => b.textContent.includes(label) && !b.disabled);
  if (!btn) return false;
  btn.click();
  return true;
}

function clickPane(paneKey) {
  const btn = panesList.querySelectorAll('button').find(b => b.getAttribute('data-pane') === paneKey);
  if (btn) btn.click();
  else {
    const tabs = panesList.querySelectorAll('button');
    const order = ['home', 'journal', 'run', 'devices', 'backup', 'startup', 'updates'];
    const idx = order.indexOf(paneKey);
    if (tabs[idx]) tabs[idx].click();
  }
}

// Import the pseudo-localized catalog bundle before app.js.
await import(pathToFileURL(resolve(bundlePath)).href);
const bundle = globalThis.SolstoneI18nBundles['journal-windows-app'];
const t = (k, args = {}) => bundle.render('en-US', 'journal.windows.' + k, Object.entries(args), { useIsolating: false });

// Load static index.html title + loading copy + aria-label canary directly from template.
const titleRendered = t('title');
const htmlRendered = html.replace(/\{\{title\}\}/g, titleRendered).replace(/\{\{locale\}\}/g, 'en-US');
const titleMatch = htmlRendered.match(/<title[^>]*>([\s\S]*?)<\/title>/i);
if (!titleMatch) throw new Error('index.html missing <title>');
entries.push({ id: 'init.loading.title:document_title', scope: 'ui', text: titleMatch[1].trim() });
const sidebarAriaMatch = htmlRendered.match(/<nav[^>]*id="sidebar"[^>]*aria-label="([^"]*)"/i);
if (sidebarAriaMatch) {
  entries.push({ id: 'init.loading.title:sidebar_aria', scope: 'ui', text: sidebarAriaMatch[1] });
}
loadingP.textContent = titleRendered;
sidebar.setAttribute('aria-label', titleRendered);
const hasNoscript = /<noscript[\s>]/i.test(htmlRendered);
if (hasNoscript) {
  entries.push({ id: 'init.loading.noscript', scope: 'ui', text: htmlRendered.match(/<noscript[^>]*>([\s\S]*?)<\/noscript>/i)?.[1] ?? '' });
}

// Canary checks.
const canaries = {
  windows_bundle: titleRendered.includes('⟦') && titleRendered.includes('⟧'),
  setup_copy: String(setupCopy.welcome?.title ?? '').includes('⟦'),
};

// Trigger initial status failure to verify #loading error UI.
statusFail = t('status.failed');
await import('../ui/app.js');
await flush();
record('init.loading.title', loadingEl);
record('init.loading.status_failed', loadingEl);

// Retry startup so app.js boots cleanly into the setup flow.
nextStatus = { ...statusBody('stopped', false), set_up: false };
if (!clickButton(loadingEl, t('try.again'))) {
  throw new Error(`missing retry button in #loading: ${loadingEl.textContent}`);
}
await flush();
const pushFlow = (phase, extra = {}) => {
  window.journalApp.receive({ type: 'flow', view: baseFlow(phase, extra), can_change_journal: true, can_change_journal_reason: null });
};

pushFlow('welcome');
await flush();
record('setup.welcome', firstrun);

pushFlow('sign-in');
await flush();
record('setup.signin', firstrun);

pushFlow('folder');
await flush();
record('setup.folder', firstrun);

pushFlow('folder', { error: t('error.folder.required') });
await flush();
record('setup.folder.error_empty', firstrun);

pushFlow('folder', { error: t('setup.folder.overlaps') });
await flush();
record('setup.folder.error_overlap', firstrun);

pushFlow('setup', { setup_running: true, busy: true });
await flush();
record('setup.running', firstrun);

pushFlow('setup', { setup_failed: true, error: t('error.setup.unfinished') });
await flush();
record('setup.failed', firstrun);

pushFlow('mark');
await flush();
record('setup.mark.proposed', firstrun);

// Explicitly exercise mark.js branch where icon1.name & icon2.name are present.
pushFlow('mark', { mark: { state: 'proposed', proposal_id: 'fx-prop-1', render: baseMark(true) } });
await flush();
record('setup.mark.with_icon_names', firstrun);

pushFlow('mark', { mark: { state: 'unavailable', proposal_id: null, render: null } });
await flush();
record('setup.mark.unavailable', firstrun);

pushFlow('mark', { mark: { state: 'locked', proposal_id: 'fx-prop-1', render: baseMark(false) } });
await flush();
record('setup.mark.locked_name', firstrun);

pushFlow('mark', {
  mark: { state: 'locked', proposal_id: 'fx-prop-1', render: baseMark(false) },
  name_error: setupCopy.name.error_required,
});
await flush();
record('setup.mark.name_error', firstrun);

pushFlow('thinking');
await flush();
record('setup.thinking.choices', firstrun);

pushFlow('thinking', {
  watch_downloads: true,
  downloads: {
    speech: { state: 'downloading', attempt_id: 'fx-att-1', bytes_done: 500, bytes_total: 1000, error: null },
    thinking: { state: 'downloading', attempt_id: 'fx-att-1', bytes_done: 2048, bytes_total: 4096, error: null },
  },
});
await flush();
record('setup.thinking.downloads_progress', firstrun);

pushFlow('thinking', {
  watch_downloads: true,
  speech_retry: true,
  thinking_retry: true,
  downloads: {
    speech: { state: 'error', attempt_id: 'fx-att-1', bytes_done: 0, bytes_total: 1000, error: { code: 'fx-err-01', detail: t('error.journal.offline') } },
    thinking: { state: 'error', attempt_id: 'fx-att-1', bytes_done: 0, bytes_total: 4096, error: { code: 'fx-err-01', detail: t('error.journal.unexpected') } },
  },
});
await flush();
record('setup.thinking.downloads_error', firstrun);

// Transition to Home & main window panes.
nextStatus = statusBody('running', true);
window.journalApp.receive({ type: 'status', status: nextStatus });
pushFlow('home');
await flush();
if (mainEl.hidden) {
  throw new Error('main element remained hidden after transitioning flow to home');
}
record('home.running', mainEl);

// The notice for a page no browser asked for, and the words spoken with it.
pushFlow('home', { page_never_opened: true });
await flush();
record('home.page_unopened', paneEl);
record('home.page_unopened.spoken', announcerEl);
pushFlow('home');
await flush();

nextStatus = statusBody('stopped', true);
window.journalApp.receive({ type: 'status', status: nextStatus });
await flush();
record('home.stopped', paneEl);

nextStatus = statusBody('running', true);
window.journalApp.receive({ type: 'status', status: nextStatus });
pushFlow('home', { models: { showing: true, detail: t('models.missing'), pending: false } });
await flush();
record('home.models_missing', paneEl);

pushFlow('home', { authoritative: false, error: t('error.setup.state') });
await flush();
record('home.authoritative_false', paneEl);

pushFlow('home', { continuation_pending: true, solstone_download: true });
await flush();
record('home.handoff_continue', paneEl);

nextStatus = statusBody('other-account', true);
window.journalApp.receive({ type: 'status', status: nextStatus });
await flush();
record('home.other_account', paneEl);

// Restore running status for remaining panes.
nextStatus = statusBody('running', true);
window.journalApp.receive({ type: 'status', status: nextStatus });
pushFlow('home');
await flush();

// Location / Journal pane.
clickPane('journal');
await flush();
record('location.normal', paneEl, 'dom_location_path');

if (clickButton(paneEl, t('location.start.new.journal'))) {
  await flush();
  record('location.confirm_new_journal', paneEl, 'dom_location_path');
  clickButton(paneEl, t('cancel'));
  await flush();
}

const switchBtn = paneEl.querySelectorAll('button').find(b => b.textContent.includes(t('location.switch.to.journal')));
if (switchBtn) {
  switchBtn.click();
  await flush();
  record('location.confirm_switch', paneEl, 'dom_location_path');
  clickButton(paneEl, t('cancel'));
  await flush();
}

window.journalApp.receive({ type: 'flow', view: baseFlow('home', { continuation_pending: true }), can_change_journal: false, can_change_journal_reason: 'continuation' });
await flush();
record('location.continuation_locked', paneEl, 'dom_location_path');

window.journalApp.receive({ type: 'flow', view: baseFlow('home'), can_change_journal: false, can_change_journal_reason: 'continuation_unreadable' });
await flush();
record('location.continuation_unreadable', paneEl, 'dom_location_path');

window.journalApp.receive({ type: 'flow', view: baseFlow('home'), can_change_journal: false, can_change_journal_reason: 'busy' });
await flush();
record('location.busy', paneEl, 'dom_location_path');

// Handoff dismiss error state: trigger real #dismiss-handoff click with active dismiss_handoff_id.
dismissHandoffHandler = async () => {
  const err = new Error(t('error.handoff.dismiss'));
  err.code = 'fx-err-01';
  throw err;
};
window.journalApp.receive({
  type: 'flow',
  view: baseFlow('home', { continuation_pending: true, dismiss_handoff_id: 'fx-handoff-1' }),
  can_change_journal: false,
  can_change_journal_reason: 'continuation',
});
await flush();
const dismissBtn = paneEl.querySelector('#dismiss-handoff');
if (!dismissBtn) {
  throw new Error(`missing #dismiss-handoff button in location.handoff_error: ${paneEl.textContent}`);
}
dismissBtn.click();
await flush(10);
record('location.handoff_error', paneEl, 'dom_location_path');

// Folder open failure in Explorer (openHandler rejection -> state.folderError).
window.journalApp.receive({ type: 'flow', view: baseFlow('home'), can_change_journal: true, can_change_journal_reason: null });
await flush();
openHandler = async () => {
  throw new Error('');
};
if (!clickButton(paneEl, t('show.in.explorer'))) {
  throw new Error(`missing show.in.explorer button on location pane: ${paneEl.textContent}`);
}
await flush(10);
record('location.folder_open_error', paneEl, 'dom_location_path');
openHandler = async () => ({});

// PIN reset section.
clickButton(paneEl, t('lock.action'));
await flush();
record('location.pin_reset', paneEl, 'dom_location_path');
clickButton(paneEl, t('cancel'));
await flush();

// Run pane.
clickPane('run');
await flush();
record('run.running', paneEl, 'dom_about');

nextStatus = statusBody('stopped', true);
window.journalApp.receive({ type: 'status', status: nextStatus });
await flush();
record('run.stopped', paneEl, 'dom_about');

nextStatus = statusBody('starting', true);
window.journalApp.receive({ type: 'status', status: nextStatus });
await flush();
record('run.starting', paneEl, 'dom_about');

// Devices & network panes.
nextStatus = statusBody('stopped', true);
window.journalApp.receive({ type: 'status', status: nextStatus });
clickPane('devices');
await flush();
record('devices.not_running', paneEl);

let resolveDevices;
conveyHandler = async (args) => {
  if (args.path === '/app/network/api/devices') {
    return new Promise(r => { resolveDevices = r; });
  }
  return { open: false, listening_on: 'this_pc', windows_asks: true, bind_failed: false };
};
nextStatus = statusBody('running', true);
window.journalApp.receive({ type: 'status', status: nextStatus });
await flush(2);
record('devices.loading', paneEl);
if (resolveDevices) resolveDevices({ devices: [] });
await flush();

// Devices load error.
conveyHandler = async (args) => {
  if (args.path === '/app/network/api/devices') throw new Error('wire_unknown_net');
  return { open: false, listening_on: 'this_pc', windows_asks: true };
};
clickPane('devices');
await flush(20);
record('devices.load_error', paneEl);

// Devices empty + network variants.
const setDevicesAndNetwork = async (devs, net, scenario, scope = 'ui') => {
  conveyHandler = async (args) => {
    if (args.path === '/app/network/api/devices') return { devices: devs };
    if (args.path === '/app/network/api/local-network') {
      if (net === 'FAIL') throw new Error('wire_unknown_net');
      return net;
    }
    return {};
  };
  clickPane('devices');
  await flush(20);
  record(scenario, paneEl, scope);
};

await setDevicesAndNetwork([], { open: false, listening_on: 'this_pc', windows_asks: true }, 'devices.empty');
await setDevicesAndNetwork(
  [
    { fingerprint: 'fx-phone-1', role: 'client', display_label: 'FxPhone', last_seen_at: Math.floor(Date.now() / 1000) - 10, paired_at: 1700000000 },
    { fingerprint: 'fx-peer-1', role: 'peer', display_label: 'FxPeer', last_seen_at: null, paired_at: 1700000000 },
  ],
  { open: false, listening_on: 'this_pc', windows_asks: true },
  'devices.list_with_peer',
  'dom_device_detail'
);
await setDevicesAndNetwork(
  [
    { fingerprint: 'fx-phone-2', role: 'client', display_label: '', device_label: '', observer_handle: 'wire_observer_1', last_seen_at: null },
  ],
  { open: false, listening_on: 'this_pc', windows_asks: true },
  'devices.observer_handle_only',
  'dom_device_detail'
);
await setDevicesAndNetwork([], { open: false, listening_on: 'this_pc', windows_asks: false }, 'devices.network_closed');
await setDevicesAndNetwork([], { open: true, listening_on: 'local_network', windows_asks: true, agents_on_network: false }, 'devices.network_open_direct');
await setDevicesAndNetwork([], { open: true, listening_on: 'local_network', windows_asks: true, agents_on_network: true, source: 'owner' }, 'devices.network_open_agents');
await setDevicesAndNetwork([], { open: true, listening_on: 'local_network', windows_asks: true, agents_on_network: true, source: 'agents_on_network' }, 'devices.network_open_until');
await setDevicesAndNetwork([], { open: true, listening_on: 'this_pc', windows_asks: true, bind_failed: true }, 'devices.network_bind_failed');
await setDevicesAndNetwork([], 'FAIL', 'devices.network_load_failed');

// Remove confirm dialog.
await setDevicesAndNetwork(
  [{ fingerprint: 'fx-phone-1', role: 'client', display_label: 'FxPhone', last_seen_at: null }],
  { open: false, listening_on: 'this_pc', windows_asks: false },
  'devices.remove_confirm_prep'
);
const removeBtn = paneEl.querySelectorAll('button').find(b => b.textContent.trim() === t('remove') && !b.disabled);
if (!removeBtn) {
  throw new Error(`missing remove button on devices pane: ${paneEl.textContent}`);
}
removeBtn.click();
await flush();
record('devices.remove_confirm', paneEl);
if (!clickButton(paneEl, t('cancel'))) {
  throw new Error(`missing cancel button in remove confirm: ${paneEl.textContent}`);
}
await flush();

// Pairing scenarios.
let resolvePair;
conveyHandler = async (args) => {
  if (args.path === '/app/network/pair-start') return new Promise(r => { resolvePair = r; });
  if (args.path === '/app/network/api/devices') return { devices: [] };
  if (args.path === '/app/network/api/local-network') return { open: true, listening_on: 'local_network', windows_asks: true };
  return {};
};
if (!clickButton(paneEl, t('add.device'))) {
  throw new Error(`missing add.device button on devices pane: ${paneEl.textContent}`);
}
await flush(4);
record('pairing.opening', paneEl);
if (typeof resolvePair !== 'function') {
  throw new Error(`pair-start handler was never invoked: ${paneEl.textContent}`);
}
resolvePair({ pair_link: 'https://solstone.me/pair#fx-pair-link', nonce: 'fx-nonce-1', expires_in: 300, relay: false });
await flush();
record('pairing.open_device', paneEl, 'dom_pairing_link');
clickButton(paneEl, t('close'));
await flush();

conveyHandler = async (args) => {
  if (args.path === '/app/network/pair-start') {
    return { pair_link: 'https://solstone.me/pair#fx-pair-link', nonce: 'fx-nonce-1', expires_in: 300, relay: false };
  }
  if (args.path === '/app/network/api/devices') return { devices: [] };
  if (args.path === '/app/network/api/local-network') return { open: true, listening_on: 'local_network' };
  return {};
};
clickButton(paneEl, t('pair.this.pc'));
await flush();
record('pairing.open_this_pc', paneEl, 'dom_pairing_link');
clickButton(paneEl, t('close'));
await flush();

conveyHandler = async (args) => {
  if (args.path === '/app/network/pair-start') {
    return { pair_link: 'https://solstone.me/pair#fx-pair-link', nonce: 'fx-nonce-1', expires_in: 0.01, relay: false };
  }
  if (args.path === '/app/network/api/devices') return { devices: [] };
  if (args.path === '/app/network/api/local-network') return { open: true, listening_on: 'local_network' };
  return {};
};
// Trigger pairing network-closed & failed states explicitly.
conveyHandler = async (args) => {
  if (args.path === '/app/network/pair-start') {
    const err = new Error('wire_unknown_net');
    err.code = 'local_network_closed';
    throw err;
  }
  if (args.path === '/app/network/api/devices') return { devices: [] };
  if (args.path === '/app/network/api/local-network') return { open: false, listening_on: 'this_pc' };
  return {};
};
clickButton(paneEl, t('add.device'));
await flush();
record('pairing.network_closed', paneEl);
clickButton(paneEl, t('close'));
await flush();

conveyHandler = async (args) => {
  if (args.path === '/app/network/pair-start') {
    const err = new Error(t('error.journal.unexpected'));
    err.code = 'fx-err-01';
    throw err;
  }
  if (args.path === '/app/network/api/devices') return { devices: [] };
  if (args.path === '/app/network/api/local-network') return { open: true, listening_on: 'local_network' };
  return {};
};
clickButton(paneEl, t('add.device'));
await flush();
record('pairing.failed_with_reason', paneEl);
clickButton(paneEl, t('close'));
await flush();

// Expired & paired states are driven via real setInterval callback if captured,
// so capture the interval callback for deterministic ticking.
const realSetInterval = origSetInterval;
let lastIntervalFn = null;
globalThis.setInterval = (fn) => {
  lastIntervalFn = fn;
  return 99999;
};
globalThis.clearInterval = () => {};

const origNow = Date.now;
let mockNow = origNow();
Date.now = () => mockNow;
conveyHandler = async (args) => {
  if (args.path === '/app/network/pair-start') {
    return { pair_link: 'https://solstone.me/pair#fx-pair-link', nonce: 'fx-nonce-1', expires_in: 5, relay: false };
  }
  if (args.path === '/app/network/api/devices') return { devices: [] };
  if (args.path === '/app/network/api/local-network') return { open: true, listening_on: 'local_network' };
  return {};
};
clickButton(paneEl, t('add.device'));
await flush();
mockNow += 6000;
if (lastIntervalFn) await lastIntervalFn();
await flush();
record('pairing.expired', paneEl);
clickButton(paneEl, t('close'));
await flush();

// Paired named/unnamed/removed/remove-failed via pairingStatus override.
const postOrig = window.chrome.webview.postMessage;
let pairStatusAnswer = { used: true, device: { cid: 'fx-cid-1', display_label: 'FxPhone' } };
let unpairFail = false;
window.chrome.webview.postMessage = (raw) => {
  const msg = typeof raw === 'string' ? JSON.parse(raw) : raw;
  if (msg.cmd === 'pairingStatus') {
    queueMicrotask(() => window.journalApp.receive({ type: 'reply', id: msg.id, ok: true, value: pairStatusAnswer }));
    return;
  }
  if (msg.cmd === 'convey' && msg.args?.path === '/app/network/unpair' && unpairFail) {
    queueMicrotask(() => window.journalApp.receive({ type: 'reply', id: msg.id, ok: false, error: 'wire_unknown_net', code: 'fx-err-01' }));
    return;
  }
  postOrig(raw);
};
conveyHandler = async (args) => {
  if (args.path === '/app/network/pair-start') {
    return { pair_link: 'https://solstone.me/pair#fx-pair-link', nonce: 'fx-nonce-1', expires_in: 300, relay: false };
  }
  if (args.path === '/app/network/api/devices') return { devices: [] };
  if (args.path === '/app/network/api/local-network') return { open: true, listening_on: 'local_network' };
  return {};
};
clickButton(paneEl, t('add.device'));
await flush();
if (lastIntervalFn) { await lastIntervalFn(); await lastIntervalFn(); }
await flush();
record('pairing.paired_named', paneEl);
unpairFail = true;
if (clickButton(paneEl, t('paired.unpair'))) {
  await flush();
  record('pairing.paired_remove_failed', paneEl);
}
unpairFail = false;
if (clickButton(paneEl, t('paired.unpair'))) {
  await flush();
  record('pairing.paired_removed', paneEl);
}
clickButton(paneEl, t('paired.done'));
await flush();

pairStatusAnswer = { used: true, device: { cid: 'fx-cid-1', display_label: '' } };
clickButton(paneEl, t('add.device'));
await flush();
if (lastIntervalFn) { await lastIntervalFn(); await lastIntervalFn(); }
await flush();
record('pairing.paired_unnamed', paneEl);
clickButton(paneEl, t('paired.done'));
await flush();

Date.now = origNow;
window.chrome.webview.postMessage = postOrig;
globalThis.setInterval = realSetInterval;

// Backup & Startup panes.
clickPane('backup');
await flush();
record('backup.pane', paneEl);

clickPane('startup');
await flush();
record('startup.pane', paneEl);

// Updates pane across every phase.
clickPane('updates');
const updateStates = [
  ['updates.unavailable', { phase: 'unavailable', current: '2.0.116', last_checked_at: null, auto_check: true, auto_download: false, interval: 'week' }],
  ['updates.idle', { phase: 'idle', current: '2.0.116', last_checked_at: null, auto_check: true, auto_download: false, interval: 'week' }],
  ['updates.up_to_date', { phase: 'idle', current: '2.0.116', up_to_date: true, last_checked_at: Math.floor(Date.now() / 1000) - 5, auto_check: true, auto_download: true, interval: 'day' }],
  ['updates.checking', { phase: 'checking', current: '2.0.116', last_checked_at: null, auto_check: true, auto_download: true, interval: 'month' }],
  ['updates.available', { phase: 'available', current: '2.0.116', target_version: '2.0.117', auto_check: true, auto_download: true, interval: 'week' }],
  ['updates.deferral_metered', { phase: 'available', current: '2.0.116', target_version: '2.0.117', deferral: 'metered', auto_check: true, auto_download: true, interval: 'week' }],
  ['updates.downloading', { phase: 'downloading', current: '2.0.116', target_version: '2.0.117', percent: 45, auto_check: true, auto_download: true, interval: 'week' }],
  ['updates.ready', { phase: 'ready', current: '2.0.116', downloaded_version: '2.0.117', next_start: true, auto_check: true, auto_download: true, interval: 'week' }],
  ['updates.installing', { phase: 'installing', current: '2.0.116', downloaded_version: '2.0.117', auto_check: true, auto_download: true, interval: 'week' }],
  ['updates.failed_check', { phase: 'failed', failure: 'check', current: '2.0.116', auto_check: true, auto_download: true, interval: 'week' }],
  ['updates.failed_download', { phase: 'failed', failure: 'download', current: '2.0.116', auto_check: true, auto_download: true, interval: 'week' }],
  ['updates.failed_install', { phase: 'failed', failure: 'install', current: '2.0.116', downloaded_version: '2.0.117', next_start: true, auto_check: true, auto_download: true, interval: 'week' }],
  ['updates.failed_stop', { phase: 'failed', failure: 'stop', current: '2.0.116', downloaded_version: '2.0.117', next_start: true, auto_check: true, auto_download: true, interval: 'week' }],
];
for (const [scenario, view] of updateStates) {
  window.journalApp.receive({ type: 'update', view });
  await flush();
  record(scenario, paneEl);
}

// Trigger real update action failure and prefs save failure.
window.journalApp.receive({
  type: 'update',
  view: { phase: 'idle', current: '2.0.116', last_checked_at: null, auto_check: true, auto_download: false, interval: 'week' },
});
await flush();
updateActionHandler = async () => {
  throw new Error('');
};
if (!clickButton(paneEl, t('updates.check.now'))) {
  throw new Error(`missing updates.check.now button on updates pane: ${paneEl.textContent}`);
}
await flush(10);
record('updates.action_error', paneEl);

updateActionHandler = async () => {
  throw new Error(t('updates.prefs.save.failed'));
};
const autoCheckInput = paneEl.querySelector('input');
if (!autoCheckInput) {
  throw new Error(`missing auto-check input on updates pane: ${paneEl.textContent}`);
}
autoCheckInput.checked = !autoCheckInput.checked;
autoCheckInput.dispatchEvent('change');
await flush(10);
record('updates.prefs_error', paneEl);
updateActionHandler = async () => nextUpdate;

// Assert behavioral regression invariants alongside pseudo-locale extraction.
const modelsMissingTexts = entries.filter(e => e.id === 'home.models_missing:text').map(e => e.text);
if (!modelsMissingTexts.includes(t('models.missing'))) {
  throw new Error(`home.models_missing did not render modelsBlock: ${JSON.stringify(modelsMissingTexts)}`);
}
const pageUnopenedTexts = entries.filter(e => e.id === 'home.page_unopened:text').map(e => e.text);
if (!pageUnopenedTexts.includes(t('page.unopened')) || !pageUnopenedTexts.includes(t('open.page.again'))) {
  throw new Error(`home.page_unopened did not render the notice and its button: ${JSON.stringify(pageUnopenedTexts)}`);
}
const pageSpokenTexts = entries.filter(e => e.id === 'home.page_unopened.spoken:text').map(e => e.text);
if (pageSpokenTexts.join() !== t('page.unopened')) {
  throw new Error(`home.page_unopened was not announced: ${JSON.stringify(pageSpokenTexts)}`);
}
const handoffErrTexts = entries.filter(e => e.id === 'location.handoff_error:text').map(e => e.text);
if (!handoffErrTexts.includes(t('error.handoff.dismiss'))) {
  throw new Error(`location.handoff_error did not render dismissal error: ${JSON.stringify(handoffErrTexts)}`);
}
const folderErrTexts = entries.filter(e => e.id === 'location.folder_open_error:text').map(e => e.text);
if (!folderErrTexts.includes(t('error.shell.open.failed'))) {
  throw new Error(`location.folder_open_error did not render shellOpenFailed: ${JSON.stringify(folderErrTexts)}`);
}
const updateActErrTexts = entries.filter(e => e.id === 'updates.action_error:text').map(e => e.text);
if (!updateActErrTexts.includes(t('updates.action.failed'))) {
  throw new Error(`updates.action_error did not render updates.action.failed: ${JSON.stringify(updateActErrTexts)}`);
}
const updatePrefsErrTexts = entries.filter(e => e.id === 'updates.prefs_error:text').map(e => e.text);
if (!updatePrefsErrTexts.includes(t('updates.prefs.save.failed'))) {
  throw new Error(`updates.prefs_error did not render updates.prefs.save.failed: ${JSON.stringify(updatePrefsErrTexts)}`);
}
const runStartingText = (() => {
  const idx = entries.findIndex(e => e.id === 'run.starting:text');
  return entries.filter(e => e.id === 'run.starting:text').map(e => e.text);
})();
if (runStartingText.includes(t('unknown'))) {
  throw new Error(`run.starting still showed unknown status: ${JSON.stringify(runStartingText)}`);
}
const obsTexts = entries.filter(e => e.id === 'devices.observer_handle_only:text').map(e => e.text);
if (obsTexts.some(x => x.includes('wire_observer_1'))) {
  throw new Error(`devices.observer_handle_only leaked observer_handle: ${JSON.stringify(obsTexts)}`);
}
const netFailTexts = entries.filter(e => e.id === 'devices.network_load_failed:text').map(e => e.text);
if (!netFailTexts.includes(t('network.load.failed'))) {
  throw new Error(`devices.network_load_failed did not render error notice: ${JSON.stringify(netFailTexts)}`);
}
const unreadableTexts = entries.filter(e => e.id === 'location.continuation_unreadable:text').map(e => e.text);
if (!unreadableTexts.includes(t('error.setup.continuation.unreadable'))) {
  throw new Error(`location.continuation_unreadable did not render truthful note: ${JSON.stringify(unreadableTexts)}`);
}
const otherAccountTexts = entries.filter(e => e.id === 'home.other_account:text').map(e => e.text);
if (!otherAccountTexts.includes(t('try.again'))) {
  throw new Error(`home.other_account did not render retry button: ${JSON.stringify(otherAccountTexts)}`);
}
const pairFailedTexts = entries.filter(e => e.id === 'pairing.failed_with_reason:text').map(e => e.text);
if (!pairFailedTexts.includes(t('what.happened'))) {
  throw new Error(`pairing.failed_with_reason did not render detail summary: ${JSON.stringify(pairFailedTexts)}`);
}
const iconNameTexts = entries.filter(e => e.id.startsWith('setup.mark.with_icon_names:')).map(e => e.text);
if (iconNameTexts.some(x => x.includes('FxIconAlpha') || x.includes('FxIconBeta'))) {
  throw new Error(`setup.mark.with_icon_names leaked unlocalized icon name: ${JSON.stringify(iconNameTexts)}`);
}

for (const handle of pendingTimers) origClearInterval(handle);
if (unhandledRejections.length > 0) {
  throw new Error(`unhandled promise rejections during DOM sweep:\n${unhandledRejections.join('\n')}`);
}
writeFileSync(
  resolve(reportPath),
  JSON.stringify({ canaries, scenarios: [...scenarios].sort(), entries }, null, 2) + '\n',
  'utf8',
);
process.exit(0);
