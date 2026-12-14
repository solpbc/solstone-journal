// SPDX-License-Identifier: AGPL-3.0-only
// Copyright (c) 2026 sol pbc

'use strict';

const fs = require('node:fs');
const path = require('node:path');
const util = require('node:util');
const vm = require('node:vm');
const { loadWindowCatalog } = require('./journal_catalog_dom');

const VOID_TAGS = new Set([
  'AREA', 'BASE', 'BR', 'COL', 'EMBED', 'HR', 'IMG',
  'INPUT', 'LINK', 'META', 'PARAM', 'SOURCE', 'TRACK', 'WBR',
]);

async function flush(turns = 64) {
  for (let i = 0; i < turns; i += 1) {
    await Promise.resolve();
  }
}

function deferred() {
  let resolve;
  let reject;
  const promise = new Promise((res, rej) => {
    resolve = res;
    reject = rej;
  });
  return { promise, resolve, reject };
}

function unescapeHtml(str) {
  return String(str)
    .replace(/&quot;/g, '"')
    .replace(/&#39;/g, "'")
    .replace(/&lt;/g, '<')
    .replace(/&gt;/g, '>')
    .replace(/&amp;/g, '&');
}

function unescapeCssValue(raw) {
  return raw.replace(/\\(.)/g, '$1');
}

function makeStorage({ throws = false } = {}) {
  const map = new Map();
  const fail = () => {
    const err = new Error('Storage blocked');
    err.name = 'SecurityError';
    throw err;
  };
  return {
    getItem(key) {
      if (throws) fail();
      return map.has(key) ? map.get(key) : null;
    },
    setItem(key, value) {
      if (throws) fail();
      map.set(String(key), String(value));
    },
    removeItem(key) {
      if (throws) fail();
      map.delete(String(key));
    },
    clear() {
      if (throws) fail();
      map.clear();
    },
    _map: map,
  };
}

function makeLocks({ mode = 'normal' } = {}) {
  const queues = new Map();
  const holders = new Map();

  function drain(name) {
    if (holders.has(name)) return;
    const queue = queues.get(name);
    while (queue && queue.length) {
      const next = queue.shift();
      if (next.aborted) continue;
      if (next.cleanup) next.cleanup();
      holders.set(name, next);
      Promise.resolve()
        .then(() => next.cb({ name, mode: 'exclusive' }))
        .then(
          (val) => {
            if (holders.get(name) === next) holders.delete(name);
            next.resolve(val);
            drain(name);
          },
          (err) => {
            if (holders.get(name) === next) holders.delete(name);
            next.reject(err);
            drain(name);
          },
        );
      return;
    }
  }

  return {
    request(name, optionsOrCb, maybeCb) {
      const opts = typeof optionsOrCb === 'function' ? {} : (optionsOrCb || {});
      const cb = typeof optionsOrCb === 'function' ? optionsOrCb : maybeCb;
      if (mode === 'reject') {
        const err = new Error('Locks unavailable');
        err.name = 'SecurityError';
        return Promise.reject(err);
      }
      const signal = opts.signal || null;
      if (signal && signal.aborted) {
        const err = new Error('The lock request was aborted.');
        err.name = 'AbortError';
        return Promise.reject(err);
      }
      return new Promise((resolve, reject) => {
        const entry = { cb, resolve, reject, aborted: false, cleanup: null };
        if (signal && typeof signal.addEventListener === 'function') {
          const onAbort = () => {
            entry.aborted = true;
            const err = new Error('The lock request was aborted.');
            err.name = 'AbortError';
            reject(err);
          };
          signal.addEventListener('abort', onAbort, { once: true });
          entry.cleanup = () => {
            if (typeof signal.removeEventListener === 'function') {
              signal.removeEventListener('abort', onAbort);
            }
          };
        }
        if (!queues.has(name)) queues.set(name, []);
        queues.get(name).push(entry);
        drain(name);
      });
    },
    isHeld(name) {
      return holders.has(name);
    },
  };
}

function makeAppEvents({ initialConnected = true } = {}) {
  const tractListeners = new Map();
  const connListeners = new Set();
  let connected = initialConnected;

  return {
    statusLabel: connected ? 'connected' : 'disconnected',
    statusLabelMessage: '',
    getMetrics() { return { events: 0, reconnects: 0 }; },
    setCaptureStatus() {},
    listen(tract, fn) {
      if (!tractListeners.has(tract)) tractListeners.set(tract, new Set());
      tractListeners.get(tract).add(fn);
      return () => { tractListeners.get(tract)?.delete(fn); };
    },
    onConnectionState(fn) {
      connListeners.add(fn);
      fn({ connected, state: connected ? 'connected' : 'disconnected' });
      return () => { connListeners.delete(fn); };
    },
    emit(tract, payload) {
      const set = tractListeners.get(tract);
      if (!set) return;
      for (const fn of Array.from(set)) fn(payload);
    },
    setConnected(next) {
      connected = Boolean(next);
      for (const fn of Array.from(connListeners)) {
        fn({ connected, state: connected ? 'connected' : 'disconnected' });
      }
    },
    connectionListenerCount() {
      return connListeners.size;
    },
    listenerCount(tract) {
      return tractListeners.get(tract)?.size || 0;
    },
  };
}

function jsonResponse(status, body) {
  return {
    status,
    ok: status >= 200 && status < 300,
    async json() { return body; },
    async text() { return JSON.stringify(body); },
  };
}

function rawResponse(status, textBody) {
  return {
    status,
    ok: status >= 200 && status < 300,
    async json() { throw new SyntaxError('Unexpected token'); },
    async text() { return textBody; },
  };
}

function splitTopLevel(str, delim) {
  const out = [];
  let cur = '';
  let quote = '';
  let depth = 0;
  for (let i = 0; i < str.length; i += 1) {
    const ch = str[i];
    if (quote) {
      cur += ch;
      if (ch === '\\' && i + 1 < str.length) { cur += str[++i]; continue; }
      if (ch === quote) quote = '';
      continue;
    }
    if (ch === '"' || ch === "'") { quote = ch; cur += ch; continue; }
    if (ch === '(' || ch === '[') { depth += 1; cur += ch; continue; }
    if (ch === ')' || ch === ']') { depth = Math.max(0, depth - 1); cur += ch; continue; }
    if (ch === delim && depth === 0) { out.push(cur); cur = ''; continue; }
    cur += ch;
  }
  if (cur) out.push(cur);
  return out;
}

function parseSimpleSelector(part) {
  let rest = part.trim();
  const checks = [];
  const tagMatch = rest.match(/^([a-zA-Z][a-zA-Z0-9-]*|\*)/);
  if (tagMatch) {
    const tag = tagMatch[1].toUpperCase();
    if (tag !== '*') checks.push((el) => el.tagName === tag);
    rest = rest.slice(tagMatch[0].length);
  }
  while (rest.length) {
    if (rest.startsWith(':not(')) {
      let depth = 0;
      let end = -1;
      for (let i = 4; i < rest.length; i += 1) {
        if (rest[i] === '(') depth += 1;
        else if (rest[i] === ')') { depth -= 1; if (depth === 0) { end = i; break; } }
      }
      if (end === -1) break;
      const inner = rest.slice(5, end);
      checks.push((el) => !matchesSelector(el, inner));
      rest = rest.slice(end + 1);
      continue;
    }
    if (rest[0] === '#') {
      const m = rest.match(/^#([a-zA-Z0-9_-]+)/);
      if (!m) break;
      const id = m[1];
      checks.push((el) => el.id === id);
      rest = rest.slice(m[0].length);
      continue;
    }
    if (rest[0] === '.') {
      const m = rest.match(/^\.([a-zA-Z0-9_-]+)/);
      if (!m) break;
      const cls = m[1];
      checks.push((el) => el.classList.contains(cls));
      rest = rest.slice(m[0].length);
      continue;
    }
    if (rest[0] === '[') {
      let end = -1;
      let quote = '';
      for (let i = 1; i < rest.length; i += 1) {
        const ch = rest[i];
        if (quote) {
          if (ch === '\\') { i += 1; continue; }
          if (ch === quote) quote = '';
          continue;
        }
        if (ch === '"' || ch === "'") { quote = ch; continue; }
        if (ch === ']') { end = i; break; }
      }
      if (end === -1) break;
      const expr = rest.slice(1, end).trim();
      const eq = expr.indexOf('=');
      if (eq === -1) {
        checks.push((el) => el.hasAttribute(expr));
      } else {
        const name = expr.slice(0, eq).trim();
        let val = expr.slice(eq + 1).trim();
        if ((val.startsWith('"') && val.endsWith('"')) || (val.startsWith("'") && val.endsWith("'"))) {
          val = unescapeCssValue(val.slice(1, -1));
        }
        checks.push((el) => el.getAttribute(name) === val);
      }
      rest = rest.slice(end + 1);
      continue;
    }
    break;
  }
  return (el) => el && el.nodeType === 1 && checks.every((fn) => fn(el));
}

function tokenizeCombinators(selector) {
  const tokens = [];
  let cur = '';
  let quote = '';
  let depth = 0;
  const s = selector.trim();
  for (let i = 0; i < s.length; i += 1) {
    const ch = s[i];
    if (quote) {
      cur += ch;
      if (ch === '\\' && i + 1 < s.length) { cur += s[++i]; continue; }
      if (ch === quote) quote = '';
      continue;
    }
    if (ch === '"' || ch === "'") { quote = ch; cur += ch; continue; }
    if (ch === '(' || ch === '[') { depth += 1; cur += ch; continue; }
    if (ch === ')' || ch === ']') { depth = Math.max(0, depth - 1); cur += ch; continue; }
    if (depth === 0 && ch === '>') {
      if (cur.trim()) tokens.push({ type: 'sel', value: cur.trim() });
      tokens.push({ type: 'comb', value: '>' });
      cur = '';
      continue;
    }
    if (depth === 0 && /\s/.test(ch)) {
      if (cur.trim()) {
        tokens.push({ type: 'sel', value: cur.trim() });
        tokens.push({ type: 'comb', value: ' ' });
        cur = '';
      }
      continue;
    }
    cur += ch;
  }
  if (cur.trim()) tokens.push({ type: 'sel', value: cur.trim() });
  // Collapse ' ' adjacent to '>'.
  const cleaned = [];
  for (const tok of tokens) {
    if (tok.type === 'comb' && tok.value === ' ') {
      const prev = cleaned[cleaned.length - 1];
      if (!prev || prev.type === 'comb') continue;
    }
    if (tok.type === 'comb' && tok.value === '>' && cleaned.length && cleaned[cleaned.length - 1].type === 'comb') {
      cleaned.pop();
    }
    cleaned.push(tok);
  }
  if (cleaned.length && cleaned[cleaned.length - 1].type === 'comb') cleaned.pop();
  return cleaned;
}

function matchesSingleSelector(el, selector) {
  const tokens = tokenizeCombinators(selector);
  if (!tokens.length) return false;
  function matchAt(node, idx) {
    const matcher = parseSimpleSelector(tokens[idx].value);
    if (!matcher(node)) return false;
    if (idx === 0) return true;
    const comb = tokens[idx - 1].value;
    if (comb === '>') return Boolean(node.parentElement && matchAt(node.parentElement, idx - 2));
    let up = node.parentElement;
    while (up) {
      if (matchAt(up, idx - 2)) return true;
      up = up.parentElement;
    }
    return false;
  }
  return matchAt(el, tokens.length - 1);
}

function matchesSelector(el, selector) {
  return splitTopLevel(String(selector || ''), ',').some((part) => matchesSingleSelector(el, part));
}

function createDocument() {
  const activeObservers = new Set();
  let totalObserversCreated = 0;

  function notifyObservers(target, kind, attrName) {
    for (const obs of Array.from(activeObservers)) {
      for (const reg of obs._regs) {
        const watched = reg.target;
        const inScope = watched === target || (reg.opts.subtree && watched.contains(target));
        if (!inScope) continue;
        if (kind === 'attributes') {
          if (!reg.opts.attributes) continue;
          if (reg.opts.attributeFilter && !reg.opts.attributeFilter.includes(attrName)) continue;
        } else if (kind === 'childList') {
          if (!reg.opts.childList) continue;
        }
        obs._cb([{ type: kind, target, attributeName: attrName || null }], obs);
        break;
      }
    }
  }

  class FakeMutationObserver {
    constructor(cb) {
      totalObserversCreated += 1;
      this._cb = cb;
      this._regs = [];
    }
    observe(target, opts = {}) {
      this._regs.push({ target, opts });
      activeObservers.add(this);
    }
    disconnect() {
      this._regs = [];
      activeObservers.delete(this);
    }
  }

  class FakeText {
    constructor(data, ownerDocument) {
      this.nodeType = 3;
      this.data = String(data);
      this.ownerDocument = ownerDocument;
      this.parentElement = null;
    }
    get textContent() { return this.data; }
    set textContent(v) { this.data = String(v); }
    get isConnected() { return Boolean(this.parentElement && this.parentElement.isConnected); }
    remove() { if (this.parentElement) this.parentElement.removeChild(this); }
    [util.inspect.custom]() { return `#text(${JSON.stringify(this.data.slice(0, 40))})`; }
  }

  class FakeElement {
    constructor(tagName, ownerDocument) {
      this.nodeType = 1;
      this.tagName = String(tagName).toUpperCase();
      this.ownerDocument = ownerDocument;
      this.parentElement = null;
      this.childNodes = [];
      this.attrs = new Map();
      this.listeners = new Map();
      this.style = {};
      this.clientWidth = 1024;
      this.scrollCalls = [];
      this.dataset = new Proxy({}, {
        get: (_, prop) => this.getAttribute('data-' + String(prop).replace(/[A-Z]/g, (m) => '-' + m.toLowerCase())),
        set: (_, prop, val) => {
          this.setAttribute('data-' + String(prop).replace(/[A-Z]/g, (m) => '-' + m.toLowerCase()), String(val));
          return true;
        },
      });
      this.classList = {
        add: (...names) => {
          const cur = new Set(this.className.split(/\s+/).filter(Boolean));
          names.forEach((n) => cur.add(n));
          this.className = Array.from(cur).join(' ');
        },
        remove: (...names) => {
          const cur = new Set(this.className.split(/\s+/).filter(Boolean));
          names.forEach((n) => cur.delete(n));
          this.className = Array.from(cur).join(' ');
        },
        toggle: (name, force) => {
          const has = this.classList.contains(name);
          const next = force === undefined ? !has : Boolean(force);
          if (next) this.classList.add(name); else this.classList.remove(name);
          return next;
        },
        contains: (name) => this.className.split(/\s+/).filter(Boolean).includes(name),
      };
    }

    get children() { return this.childNodes.filter((n) => n.nodeType === 1); }
    get firstChild() { return this.childNodes[0] || null; }
    get lastChild() { return this.childNodes[this.childNodes.length - 1] || null; }
    get isConnected() {
      let cur = this;
      while (cur) {
        if (cur === this.ownerDocument.documentElement) return true;
        cur = cur.parentElement;
      }
      return false;
    }

    get id() { return this.attrs.get('id') || ''; }
    set id(v) { this.setAttribute('id', v); }
    get className() { return this.attrs.get('class') || ''; }
    set className(v) { this.setAttribute('class', v); }
    get hidden() { return this.attrs.has('hidden'); }
    set hidden(v) { if (v) this.setAttribute('hidden', ''); else this.removeAttribute('hidden'); }
    get disabled() { return this.attrs.has('disabled'); }
    set disabled(v) { if (v) this.setAttribute('disabled', ''); else this.removeAttribute('disabled'); }
    get open() { return this.attrs.has('open'); }
    set open(v) { if (v) this.setAttribute('open', ''); else this.removeAttribute('open'); }
    get tabIndex() { return this.attrs.has('tabindex') ? Number(this.attrs.get('tabindex')) : -1; }
    set tabIndex(v) { this.setAttribute('tabindex', String(v)); }

    getAttribute(name) {
      const k = String(name).toLowerCase();
      return this.attrs.has(k) ? this.attrs.get(k) : null;
    }
    hasAttribute(name) {
      return this.attrs.has(String(name).toLowerCase());
    }
    setAttribute(name, value) {
      const k = String(name).toLowerCase();
      this.attrs.set(k, String(value));
      notifyObservers(this, 'attributes', k);
    }
    removeAttribute(name) {
      const k = String(name).toLowerCase();
      if (!this.attrs.has(k)) return;
      this.attrs.delete(k);
      notifyObservers(this, 'attributes', k);
    }

    appendChild(child) {
      if (child.parentElement) child.parentElement.removeChild(child);
      child.parentElement = this;
      this.childNodes.push(child);
      notifyObservers(this, 'childList');
      return child;
    }
    append(...nodes) {
      for (const n of nodes) {
        this.appendChild(typeof n === 'string' ? new FakeText(n, this.ownerDocument) : n);
      }
    }
    prepend(...nodes) {
      const ref = this.firstChild;
      for (let i = nodes.length - 1; i >= 0; i -= 1) {
        const n = typeof nodes[i] === 'string' ? new FakeText(nodes[i], this.ownerDocument) : nodes[i];
        this.insertBefore(n, ref);
      }
    }
    insertBefore(child, ref) {
      if (!ref) return this.appendChild(child);
      if (child.parentElement) child.parentElement.removeChild(child);
      const idx = this.childNodes.indexOf(ref);
      child.parentElement = this;
      if (idx === -1) this.childNodes.push(child);
      else this.childNodes.splice(idx, 0, child);
      notifyObservers(this, 'childList');
      return child;
    }
    removeChild(child) {
      const idx = this.childNodes.indexOf(child);
      if (idx !== -1) {
        this.childNodes.splice(idx, 1);
        child.parentElement = null;
        notifyObservers(this, 'childList');
      }
      return child;
    }
    remove() {
      if (this.parentElement) this.parentElement.removeChild(this);
    }
    replaceWith(node) {
      if (!this.parentElement) return;
      const parent = this.parentElement;
      parent.insertBefore(node, this);
      parent.removeChild(this);
    }
    replaceChildren(...nodes) {
      this.childNodes.forEach((c) => { c.parentElement = null; });
      this.childNodes = [];
      this.append(...nodes);
    }
    contains(other) {
      let cur = other;
      while (cur) {
        if (cur === this) return true;
        cur = cur.parentElement;
      }
      return false;
    }

    get textContent() {
      return this.childNodes.map((n) => n.textContent).join('');
    }
    set textContent(v) {
      this.childNodes.forEach((c) => { c.parentElement = null; });
      this.childNodes = [];
      const text = String(v ?? '');
      if (text) {
        const node = new FakeText(text, this.ownerDocument);
        node.parentElement = this;
        this.childNodes.push(node);
      }
      notifyObservers(this, 'childList');
    }

    get innerHTML() {
      return this.childNodes.map((n) => (n.nodeType === 3 ? n.data : n.outerHTML)).join('');
    }
    set innerHTML(html) {
      this.childNodes.forEach((c) => { c.parentElement = null; });
      this.childNodes = [];
      parseHtmlInto(this, String(html || ''), this.ownerDocument);
      notifyObservers(this, 'childList');
    }
    get outerHTML() {
      const tag = this.tagName.toLowerCase();
      const attrs = Array.from(this.attrs.entries())
        .map(([k, v]) => (v === '' ? ` ${k}` : ` ${k}="${String(v).replace(/"/g, '&quot;')}"`))
        .join('');
      if (VOID_TAGS.has(this.tagName)) return `<${tag}${attrs}>`;
      return `<${tag}${attrs}>${this.innerHTML}</${tag}>`;
    }

    matches(selector) { return matchesSelector(this, selector); }
    closest(selector) {
      let cur = this;
      while (cur) {
        if (cur.matches(selector)) return cur;
        cur = cur.parentElement;
      }
      return null;
    }
    querySelectorAll(selector) {
      const out = [];
      const walk = (node) => {
        for (const child of node.childNodes) {
          if (child.nodeType !== 1) continue;
          if (matchesSelector(child, selector)) out.push(child);
          walk(child);
        }
      };
      walk(this);
      return out;
    }
    querySelector(selector) {
      return this.querySelectorAll(selector)[0] || null;
    }

    addEventListener(type, fn, opts) {
      const capture = Boolean(typeof opts === 'boolean' ? opts : opts && opts.capture);
      if (!this.listeners.has(type)) this.listeners.set(type, []);
      this.listeners.get(type).push({ fn, capture });
    }
    removeEventListener(type, fn, opts) {
      const capture = Boolean(typeof opts === 'boolean' ? opts : opts && opts.capture);
      const list = this.listeners.get(type);
      if (!list) return;
      const idx = list.findIndex((item) => item.fn === fn && item.capture === capture);
      if (idx !== -1) list.splice(idx, 1);
    }
    dispatchEvent(event) {
      const ev = typeof event === 'string' ? { type: event } : { ...event };
      ev.target = ev.target || this;
      ev.defaultPrevented = false;
      ev.preventDefault = () => { ev.defaultPrevented = true; };
      let stopped = false;
      ev.stopPropagation = () => { stopped = true; };
      const pathNodes = [];
      let cur = this;
      while (cur) { pathNodes.push(cur); cur = cur.parentElement; }
      for (let i = pathNodes.length - 1; i >= 0 && !stopped; i -= 1) {
        const list = pathNodes[i].listeners.get(ev.type);
        if (!list) continue;
        for (const entry of list.slice()) {
          if (entry.capture) { ev.currentTarget = pathNodes[i]; entry.fn(ev); }
        }
      }
      for (let i = 0; i < pathNodes.length && !stopped; i += 1) {
        const list = pathNodes[i].listeners.get(ev.type);
        if (!list) continue;
        for (const entry of list.slice()) {
          if (!entry.capture) { ev.currentTarget = pathNodes[i]; entry.fn(ev); }
        }
        if (ev.bubbles === false) break;
      }
      return !ev.defaultPrevented;
    }
    click() {
      return this.dispatchEvent({ type: 'click', bubbles: true });
    }
    focus() {
      this.ownerDocument.activeElement = this;
      this.dispatchEvent({ type: 'focusin', bubbles: true });
    }
    scrollIntoView(opts) {
      this.scrollCalls.push(opts || true);
    }
    [util.inspect.custom]() {
      const id = this.id ? `#${this.id}` : '';
      const cls = this.className ? `.${this.className.split(/\s+/).join('.')}` : '';
      return `<${this.tagName.toLowerCase()}${id}${cls}>`;
    }
  }

  function parseHtmlInto(root, html, ownerDocument) {
    const stack = [root];
    const len = html.length;
    let i = 0;
    while (i < len) {
      const parent = stack[stack.length - 1];
      if (html[i] !== '<') {
        const next = html.indexOf('<', i);
        const end = next === -1 ? len : next;
        const text = new FakeText(unescapeHtml(html.slice(i, end)), ownerDocument);
        text.parentElement = parent;
        parent.childNodes.push(text);
        i = end;
        continue;
      }
      if (html.startsWith('<!--', i)) {
        const end = html.indexOf('-->', i + 4);
        i = end === -1 ? len : end + 3;
        continue;
      }
      if (html[i + 1] === '/') {
        const end = html.indexOf('>', i + 2);
        const closeTag = (end === -1 ? html.slice(i + 2) : html.slice(i + 2, end)).trim().toUpperCase();
        for (let s = stack.length - 1; s >= 1; s -= 1) {
          if (stack[s].tagName === closeTag) { stack.length = s; break; }
        }
        i = end === -1 ? len : end + 1;
        continue;
      }
      let j = i + 1;
      while (j < len && /[a-zA-Z0-9-]/.test(html[j])) j += 1;
      if (j === i + 1) {
        const text = new FakeText('<', ownerDocument);
        text.parentElement = parent;
        parent.childNodes.push(text);
        i += 1;
        continue;
      }
      const el = new FakeElement(html.slice(i + 1, j), ownerDocument);
      let selfClose = false;
      while (j < len) {
        while (j < len && /\s/.test(html[j])) j += 1;
        if (j >= len) break;
        if (html[j] === '>') { j += 1; break; }
        if (html[j] === '/' && html[j + 1] === '>') { selfClose = true; j += 2; break; }
        const nameStart = j;
        while (j < len && !/[\s=/>]/.test(html[j])) j += 1;
        if (j === nameStart) { j += 1; continue; }
        const name = html.slice(nameStart, j).toLowerCase();
        while (j < len && /\s/.test(html[j])) j += 1;
        let val = '';
        if (html[j] === '=') {
          j += 1;
          while (j < len && /\s/.test(html[j])) j += 1;
          if (html[j] === '"' || html[j] === "'") {
            const q = html[j++];
            const vStart = j;
            while (j < len && html[j] !== q) j += 1;
            val = unescapeHtml(html.slice(vStart, j));
            if (j < len) j += 1;
          } else {
            const vStart = j;
            while (j < len && !/[\s>]/.test(html[j])) j += 1;
            val = unescapeHtml(html.slice(vStart, j));
          }
        }
        if (name) el.attrs.set(name, val);
      }
      el.parentElement = parent;
      parent.childNodes.push(el);
      if (!selfClose && !VOID_TAGS.has(el.tagName)) stack.push(el);
      i = j;
    }
  }

  const docListeners = new Map();
  const doc = {
    nodeType: 9,
    readyState: 'complete',
    hidden: false,
    activeElement: null,
    defaultView: null,
    documentElement: null,
    body: null,
    createElement(tag) { return new FakeElement(tag, doc); },
    createTextNode(text) { return new FakeText(text, doc); },
    getElementById(id) {
      const walk = (node) => {
        for (const child of node.childNodes) {
          if (child.nodeType !== 1) continue;
          if (child.id === id) return child;
          const found = walk(child);
          if (found) return found;
        }
        return null;
      };
      return doc.documentElement ? walk(doc.documentElement) : null;
    },
    querySelector(sel) { return doc.documentElement ? doc.documentElement.querySelector(sel) : null; },
    querySelectorAll(sel) { return doc.documentElement ? doc.documentElement.querySelectorAll(sel) : []; },
    addEventListener(type, fn) {
      if (!docListeners.has(type)) docListeners.set(type, new Set());
      docListeners.get(type).add(fn);
    },
    removeEventListener(type, fn) {
      docListeners.get(type)?.delete(fn);
    },
    dispatchEvent(ev) {
      const event = typeof ev === 'string' ? { type: ev } : ev;
      const set = docListeners.get(event.type);
      if (set) for (const fn of Array.from(set)) fn(event);
      return true;
    },
    activeObservers() { return activeObservers.size; },
    totalObserversCreated() { return totalObserversCreated; },
    MutationObserver: FakeMutationObserver,
  };
  doc.documentElement = new FakeElement('html', doc);
  doc.body = new FakeElement('body', doc);
  doc.documentElement.appendChild(doc.body);
  return doc;
}

function createWindow(opts = {}) {
  const doc = opts.document || createDocument();
  const winListeners = new Map();
  const location = opts.location || {
    pathname: opts.pathname || '/app/home/',
    search: opts.search || '',
    hash: opts.hash || '',
    origin: 'http://127.0.0.1:7658',
    assigned: [],
    assign(url) { this.assigned.push(url); },
  };
  const sessionStorage = opts.sessionStorage || makeStorage({ throws: Boolean(opts.blockStorage) });
  const localStorage = opts.localStorage || makeStorage({ throws: Boolean(opts.blockStorage) });

  const sandbox = {
    document: doc,
    location,
    sessionStorage,
    localStorage,
    MutationObserver: doc.MutationObserver,
    AbortController: globalThis.AbortController,
    URL: globalThis.URL,
    URLSearchParams: globalThis.URLSearchParams,
    Intl: globalThis.Intl,
    Date: globalThis.Date,
    Math: globalThis.Math,
    JSON: globalThis.JSON,
    Map: globalThis.Map,
    Set: globalThis.Set,
    WeakMap: globalThis.WeakMap,
    Promise: globalThis.Promise,
    Uint8Array: globalThis.Uint8Array,
    queueMicrotask: globalThis.queueMicrotask,
    console,
    CSS: {
      escape(value) {
        return String(value).replace(/([^\w-])/g, '\\$1');
      },
    },
    Event: class FakeEvent {
      constructor(type, init = {}) { this.type = type; Object.assign(this, init); }
    },
    CustomEvent: class FakeCustomEvent {
      constructor(type, init = {}) { this.type = type; this.detail = init.detail; }
    },
    getComputedStyle(el) {
      return (el && el.style) || {};
    },
    addEventListener(type, fn) {
      if (!winListeners.has(type)) winListeners.set(type, new Set());
      winListeners.get(type).add(fn);
    },
    removeEventListener(type, fn) {
      winListeners.get(type)?.delete(fn);
    },
    dispatchEvent(ev) {
      const event = typeof ev === 'string' ? { type: ev } : ev;
      const set = winListeners.get(event.type);
      if (set) for (const fn of Array.from(set)) fn(event);
      return true;
    },
    listenerCount(type) {
      if (type) return winListeners.get(type)?.size || 0;
      let total = 0;
      for (const set of winListeners.values()) total += set.size;
      return total;
    },
    focusCalls: 0,
    focus() { sandbox.focusCalls += 1; },
    fetch: opts.fetch || (async () => jsonResponse(404, {})),
    navigator: { locks: 'locks' in opts ? opts.locks : makeLocks() },
    ...(opts.extra || {}),
  };
  sandbox.window = sandbox;
  sandbox.globalThis = sandbox;
  sandbox.self = sandbox;
  doc.defaultView = sandbox;

  const ctx = vm.createContext(sandbox);
  loadWindowCatalog(ctx);
  return {
    ctx,
    window: sandbox,
    document: doc,
    runFile(absPath) {
      const source = fs.readFileSync(absPath, 'utf8');
      vm.runInContext(source, ctx, { filename: path.basename(absPath) });
    },
  };
}

function createRunner(label) {
  let passed = 0;
  const failures = [];
  return {
    async test(name, fn) {
      try {
        await fn();
        passed += 1;
      } catch (err) {
        failures.push({ name, err });
      }
    },
    finish() {
      if (failures.length) {
        for (const f of failures) {
          console.error(`FAIL: ${f.name}\n${f.err && f.err.stack ? f.err.stack : f.err}`);
        }
        process.exit(1);
      }
      console.log(`${label}: ${passed} passed`);
    },
  };
}

module.exports = {
  flush,
  deferred,
  makeStorage,
  makeLocks,
  makeAppEvents,
  jsonResponse,
  rawResponse,
  createDocument,
  createWindow,
  createRunner,
};
