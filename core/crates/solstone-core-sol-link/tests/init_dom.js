// SPDX-License-Identifier: AGPL-3.0-only
// Copyright (c) 2026 sol pbc

require('../../../../tests/node/solstone-node-test-guard.js');
const nodeAssert = require('assert');
const fs = require('fs');
const path = require('path');
const vm = require('vm');

let glyphs;
let executedCases = 0;
let passedCases = 0;
function recordCase(assertion) {
  executedCases += 1;
  const result = assertion();
  passedCases += 1;
  return result;
}
const assert = new Proxy(nodeAssert, {
  apply(target, thisArg, args) {
    return recordCase(() => Reflect.apply(target, thisArg, args));
  },
  get(target, property) {
    const value = Reflect.get(target, property);
    if (typeof value !== 'function') return value;
    return (...args) => recordCase(() => Reflect.apply(value, target, args));
  },
});

class Element {
  constructor(id = '', dataset = {}, tag = '', doc = null) {
    this.tag = String(tag || '').toLowerCase();
    this.id = id;
    this.dataset = { ...dataset };
    this.hidden = false;
    this.disabled = false;
    this.checked = false;
    this.value = '';
    this.type = '';
    this.name = '';
    this.href = '';
    this.tabIndex = 0;
    this._textContent = '';
    this.classList = {
      values: new Set(),
      setFromString(v) { this.values = new Set(String(v || '').split(/\s+/).filter(Boolean)); },
      add(...names) { names.forEach(n => this.values.add(n)); },
      remove(...names) { names.forEach(n => this.values.delete(n)); },
      contains(n) { return this.values.has(n); },
      toString() { return Array.from(this.values).join(' '); }
    };
    this.children = [];
    this.listeners = {};
    this.attributes = {};
    this.style = {};
    this.parent = null;
    this.document = doc;
  }
  get className() { return this.classList.toString(); }
  set className(v) { this.classList.setFromString(v); }
  get textContent() {
    if (this.children.length === 0) return this._textContent;
    return this.children.map(c => c.textContent).join('');
  }
  set textContent(v) {
    this.children = [];
    this._textContent = String(v ?? '');
  }
  get innerHTML() { return ''; }
  set innerHTML(v) {
    this.children = [];
    this._textContent = '';
    if (v) {
      const parsed = parseHTML(v, this.document);
      for (const c of parsed.children) this.appendChild(c);
    }
  }
  appendChild(child) {
    child.parent = this;
    child.document = this.document;
    this.children.push(child);
    return child;
  }
  append(...children) {
    children.forEach(c => this.appendChild(c));
  }
  replaceChildren(...children) {
    this.children = [];
    this._textContent = '';
    children.forEach(c => this.appendChild(c));
  }
  addEventListener(name, fn) {
    (this.listeners[name] ||= []).push(fn);
  }
  click() {
    if (this.type === 'radio' && this.name) {
      if (this.document) {
        const all = this.document.querySelectorAll(`input[name="${this.name}"]`);
        for (const r of all) { r.checked = false; }
      }
      this.checked = true;
    }
    for (const fn of this.listeners['click'] || []) {
      fn({ target: this, preventDefault() {}, stopPropagation() {} });
    }
    if (this.type === 'radio') {
      for (const fn of this.listeners['change'] || []) {
        fn({ target: this, preventDefault() {}, stopPropagation() {} });
      }
    }
    if (this.type === 'submit') {
      let p = this.parent;
      while (p && p.tag !== 'form') {
        p = p.parent;
      }
      if (p) {
        for (const fn of p.listeners['submit'] || []) {
          fn({ target: p, preventDefault() {}, stopPropagation() {} });
        }
      }
    }
  }
  keydown(key) {
    const event = { key, target: this, preventDefault() {}, stopPropagation() {} };
    for (const fn of this.listeners['keydown'] || []) {
      fn(event);
    }
  }
  focus() {
    if (this.document) this.document.activeElement = this;
  }
  setAttribute(n, v) {
    this.attributes[n] = String(v);
    if (n === 'class') this.classList.setFromString(v);
  }
  getAttribute(n) { return this.attributes[n] ?? null; }
  querySelector(sel) {
    return this.querySelectorAll(sel)[0] || null;
  }
  querySelectorAll(sel) {
    const parts = (sel || '').trim().split(/\s+/).filter(Boolean);
    if (parts.length > 1) {
      let current = [this];
      for (const part of parts) {
        const next = [];
        for (const el of current) {
          next.push(...el.querySelectorAll(part));
        }
        current = next;
      }
      return current;
    }
    const single = parts[0] || '';
    const res = [];
    // Walked in a loop, not a closure: while the engine compiles a closure in
    // the background it keeps the closure's matches, and through `parentNode`
    // the tree they came from.
    const pending = [this];
    while (pending.length) {
      const c = pending.pop();
      if (c !== this) {
        let match = false;
        if (single.startsWith('#') && c.id === single.slice(1)) match = true;
        else if (single === 'span:not(.mark-sep)' && c.tag === 'span' && !c.classList.contains('mark-sep')) match = true;
        else if (single.includes('.')) {
          const [t, cls] = single.split('.');
          if ((!t || c.tag === t) && c.classList.contains(cls)) match = true;
        }
        else if (single === c.tag) match = true;
        else if (single === 'input[name="thinking-choice"]' && c.tag === 'input' && c.name === 'thinking-choice') match = true;
        else if (single === 'input[name="thinking-choice"]:checked' && c.tag === 'input' && c.name === 'thinking-choice' && c.checked) match = true;
        else if (single.startsWith('input[name="') && single.endsWith('"]:checked') && c.tag === 'input' && c.name === single.slice(12, -10) && c.checked) match = true;
        else if (single.startsWith('input[name="') && single.endsWith('"]') && c.tag === 'input' && c.name === single.slice(12, -2)) match = true;
        else if (single.startsWith('input[value="') && c.tag === 'input' && c.value === single.slice(13, -2)) match = true;
        if (match) res.push(c);
      }
      const kids = c.children;
      for (let i = kids.length - 1; i >= 0; i -= 1) pending.push(kids[i]);
    }
    return res;
  }
}

function parseAttributes(attrString) {
  const attrs = {};
  const regex = /([a-zA-Z0-9-]+)(?:=(?:"([^"]*)"|'([^']*)'|([^\s>]+)))?/g;
  let m;
  while ((m = regex.exec(attrString)) !== null) {
    const key = m[1].toLowerCase();
    const val = m[2] !== undefined ? m[2] : (m[3] !== undefined ? m[3] : (m[4] !== undefined ? m[4] : ''));
    attrs[key] = val;
  }
  return attrs;
}

function parseHTML(htmlString, doc) {
  const root = new Element('', {}, '#root', doc);
  let current = root;
  const voidTags = new Set(['area', 'base', 'br', 'col', 'embed', 'hr', 'img', 'input', 'link', 'meta', 'param', 'source', 'track', 'wbr']);

  let idx = 0;
  while (idx < htmlString.length) {
    const nextLt = htmlString.indexOf('<', idx);
    if (nextLt === -1) {
      const text = htmlString.slice(idx);
      if (text.trim()) {
        const textNode = new Element('', {}, '#text', doc);
        textNode.textContent = text;
        current.appendChild(textNode);
      }
      break;
    }
    if (nextLt > idx) {
      const text = htmlString.slice(idx, nextLt);
      if (text.trim()) {
        const textNode = new Element('', {}, '#text', doc);
        textNode.textContent = text;
        current.appendChild(textNode);
      }
    }
    const nextGt = htmlString.indexOf('>', nextLt);
    if (nextGt === -1) break;

    const tagContent = htmlString.slice(nextLt + 1, nextGt);
    idx = nextGt + 1;

    if (tagContent.startsWith('!--')) {
      const commentEnd = htmlString.indexOf('-->', nextLt);
      if (commentEnd !== -1) {
        idx = commentEnd + 3;
      }
      continue;
    }

    if (tagContent.startsWith('/')) {
      const tagName = tagContent.slice(1).trim().toLowerCase();
      let p = current;
      while (p && p !== root && p.tag !== tagName) {
        p = p.parent;
      }
      if (p && p !== root) {
        current = p.parent || root;
      }
      continue;
    }

    const selfClosing = tagContent.endsWith('/');
    const contentTrimmed = selfClosing ? tagContent.slice(0, -1).trim() : tagContent.trim();
    const spaceIdx = contentTrimmed.search(/\s/);
    const tagName = (spaceIdx === -1 ? contentTrimmed : contentTrimmed.slice(0, spaceIdx)).toLowerCase();
    const attrString = spaceIdx === -1 ? '' : contentTrimmed.slice(spaceIdx);

    const el = new Element('', {}, tagName, doc);
    const attrs = parseAttributes(attrString);
    for (const [key, val] of Object.entries(attrs)) {
      el.setAttribute(key, val);
      if (key === 'id') el.id = val;
      if (key === 'class') el.classList.setFromString(val);
      if (key === 'hidden') el.hidden = true;
      if (key === 'disabled') el.disabled = true;
      if (key === 'checked') el.checked = true;
      if (key === 'value') el.value = val;
      if (key === 'type') el.type = val;
      if (key === 'name') el.name = val;
      if (key === 'href') el.href = val;
      if (key === 'tabindex') el.tabIndex = parseInt(val, 10);
    }

    current.appendChild(el);
    if (!selfClosing && !voidTags.has(tagName)) {
      current = el;
    }
  }
  return root;
}

const stubCopy = {
  schema: "solstone.setup-copy.v1",
  heading: "stub-heading",
  welcome: {
    title: "stub-welcome-title",
    body: "stub-welcome-body",
    how_it_fits: ["stub-beat-1", "stub-beat-2", "stub-beat-3"]
  },
  fits: {
    title: "stub-fits-title",
    journal_term: "stub-journal-term",
    journal: "stub-journal-desc",
    app_term: "stub-app-term",
    app: "stub-app-desc",
    thinking_term: "stub-thinking-term",
    thinking: "stub-thinking-desc"
  },
  login: { label: "stub-login", help: "stub-login-help" },
  folder: { title: "stub-folder", help: "stub-folder-help", change: "stub-folder-change", continue: "stub-folder-continue" },
  mark: {
    title: "stub-mark-title",
    error: "stub-mark-error",
    help: "stub-mark-help",
    permanence: "stub-permanence",
    try_another: "stub-try-another",
    continue: "stub-mark-continue",
    unavailable_name: "stub-mark-unavailable-name",
    unavailable_mark: "stub-unavailable-mark",
    unavailable: "stub-unavailable"
  },
  name: {
    label: "stub-name-label",
    placeholder: "stub-name-placeholder",
    help: "stub-name-help",
    error_required: "stub-name-required",
    error_path: "stub-name-path",
    error_invalid: "stub-name-invalid",
    error_placeholder: "stub-name-placeholder-error"
  },
  thinking: {
    title: "stub-thinking-title",
    choices: [
      { id: "local", label: "stub-local-label", sub: "stub-local-sub", description: "stub-local-desc" },
      { id: "spp", label: "stub-spp-label", sub: "stub-spp-sub", description: "stub-spp-desc" },
      { id: "byo", label: "stub-byo-label", sub: "stub-byo-sub", description: "stub-byo-desc" }
    ],
    default_line: "stub-default-line {size}",
    size_unknown: "stub-size-unknown",
    choose_later: "stub-choose-later",
    change: "stub-thinking-change",
    later: "stub-later-choice",
    continue: "stub-thinking-continue",
    checking: "stub-checking",
    check_unknown: "stub-check-unknown",
    spare_computer_summary: "stub-spare-summary",
    spare_computer_body: "stub-spare-body"
  },
  downloads: {
    speech: "stub-speech-name",
    thinking: "stub-thinking-name",
    progress: "stub-downloading-progress",
    cancel: "stub-cancel-btn",
    retry: "stub-retry-btn",
    error: "stub-download-error",
    idle: "stub-idle",
    complete: "stub-download-complete",
    cancelled: "stub-download-cancelled"
  },
  footer: "stub-footer-line",
  help: { text: "stub-help-text", link: "stub-help-link", href: "https://help.invalid" }
};

function defaultState() {
  return {
    schema: "solstone.setup-state.v1",
    done: false,
    redirect: "/app/home",
    identity_name: "Ada",
    identity_preferred: "Ada",
    identity: { name: "Ada", suggested_name: null, confirmed: true, has_valid_name: true },
    mark: { render: null, state: "unavailable", proposal_id: null },
    thinking: { choice: null, saved: false, capability: "ok", download_bytes: null },
    downloads: { speech: { state: "idle" }, thinking: { state: "idle" } },
    remaining_required_steps: ["mark", "thinking"],
    copy: JSON.parse(JSON.stringify(stubCopy))
  };
}

function makeMark(words = ['alpha', 'beta'], hex1 = '#ff5500', hex2 = '#00aa55', rot = 0) {
  return {
    icon1: { name: 'icon1', svg: glyphs.anchor, color: { name: 'c1', hex: hex1 }, rot: rot },
    icon2: { name: 'icon2', svg: glyphs.bike, color: { name: 'c2', hex: hex2 }, rot: rot },
    words
  };
}

function settle() {
  return new Promise(resolve => setImmediate(resolve));
}

// The server writes the copy into the page, so it is there before the script runs.
function createPageEnvironment(markup, scriptCode, { bootstrap = null, hash = '' } = {}) {
  let currentTime = 0;
  let timerId = 1;
  let timers = [];

  function fakeSetTimeout(fn, delay) {
    const id = timerId++;
    timers.push({ id, fn, time: currentTime + Math.max(0, delay || 0), isInterval: false });
    return id;
  }
  function fakeClearTimeout(id) {
    timers = timers.filter(t => t.id !== id);
  }
  function fakeSetInterval(fn, interval) {
    const id = timerId++;
    timers.push({ id, fn, time: currentTime + Math.max(0, interval || 0), interval: Math.max(1, interval || 1), isInterval: true });
    return id;
  }
  function fakeClearInterval(id) {
    timers = timers.filter(t => t.id !== id);
  }

  function advanceTime(ms) {
    const target = currentTime + ms;
    while (true) {
      timers.sort((a, b) => a.time - b.time || a.id - b.id);
      const nextTimer = timers.find(t => t.time <= target);
      if (!nextTimer) {
        currentTime = target;
        break;
      }
      currentTime = nextTimer.time;
      if (nextTimer.isInterval) {
        nextTimer.time += nextTimer.interval;
      } else {
        fakeClearTimeout(nextTimer.id);
      }
      nextTimer.fn();
    }
  }

  const domListeners = {};
  const doc = {
    title: '',
    querySelectorAll(sel) { return root.querySelectorAll(sel); },
    querySelector(sel) { return root.querySelector(sel); },
    getElementById(id) { return root.querySelector('#' + id); },
    createElement(tag) { return new Element('', {}, tag, doc); },
    addEventListener(name, fn) { (domListeners[name] ||= []).push(fn); }
  };
  const root = parseHTML(markup, doc);
  if (bootstrap) doc.getElementById('setup-copy-bootstrap').textContent = JSON.stringify(bootstrap);

  const pendingRequests = [];
  const allRequests = [];

  const windowObj = {
    location: { href: '/init', hash },
    apiJson(url, opts = {}) {
      return new Promise((resolve, reject) => {
        const req = {
          url,
          opts,
          resolve: (val) => {
            req.isPending = false;
            resolve(val);
          },
          reject: (err) => {
            req.isPending = false;
            reject(err);
          },
          isPending: true
        };
        if (opts.signal) {
          if (opts.signal.aborted) {
            req.reject(new Error('AbortError: The operation was aborted'));
            return;
          }
          opts.signal.addEventListener('abort', () => {
            if (req.isPending) {
              req.reject(new Error('AbortError: The operation was aborted'));
            }
          });
        }
        pendingRequests.push(req);
        allRequests.push(req);
      });
    }
  };

  const context = vm.createContext({
    window: windowObj,
    document: doc,
    setTimeout: fakeSetTimeout,
    clearTimeout: fakeClearTimeout,
    setInterval: fakeSetInterval,
    clearInterval: fakeClearInterval,
    AbortController: globalThis.AbortController,
    console
  });

  vm.runInContext(scriptCode, context);

  function boot() {
    for (const fn of domListeners['DOMContentLoaded'] || []) {
      fn();
    }
  }

  function nextPending(predicate) {
    if (typeof predicate === 'function') {
      return pendingRequests.find(r => r.isPending && predicate(r)) || null;
    }
    if (typeof predicate === 'string') {
      return pendingRequests.find(r => r.isPending && r.url === predicate) || null;
    }
    return pendingRequests.find(r => r.isPending) || null;
  }

  return {
    doc,
    window: windowObj,
    pendingRequests,
    allRequests,
    nextPending,
    advanceTime,
    boot
  };
}

function stubGroup(prefix, group) {
  return Object.fromEntries(Object.entries(group).map(([key, value]) => [
    key, typeof value === 'string' ? `${prefix}-${key}` : stubGroup(`${prefix}-${key}`, value),
  ]));
}

async function runTests(manifestDir, setupCopy) {
  assert.ok(setupCopy.thinking.checking);
  stubCopy.restore = stubGroup('stub-restore', setupCopy.restore);
  stubCopy.recovery = stubGroup('stub-recovery', setupCopy.recovery);
  stubCopy.thinking.requirements = 'stub-requirements';
  glyphs = JSON.parse(fs.readFileSync(path.join(manifestDir, 'assets/mark_assets/glyphs.json'), 'utf8'));
  const html = fs.readFileSync(path.join(manifestDir, 'assets/init.html'), 'utf8');
  const lastScriptOpen = html.lastIndexOf('<script>');
  const lastScriptClose = html.lastIndexOf('</script>');
  const scriptCode = html.slice(lastScriptOpen + '<script>'.length, lastScriptClose);
  const markup = html.slice(0, lastScriptOpen);

  // CASE 0A: Initial state read reject, bootstrap copy check, and retry
  {
    const env = createPageEnvironment(markup, scriptCode);
    const bootstrapEl = env.doc.getElementById('setup-copy-bootstrap');
    bootstrapEl.textContent = JSON.stringify(stubCopy);
    env.boot();
    await settle();

    assert.strictEqual(env.doc.getElementById('setup-heading').textContent, stubCopy.heading);
    const retryBtn = env.doc.getElementById('setup-retry');
    assert.strictEqual(retryBtn.textContent, stubCopy.downloads.retry);
    assert.strictEqual(retryBtn.hidden, true);

    const req1 = env.nextPending('/init/api/state');
    assert.ok(req1);
    req1.reject(new Error('initial-state-failure'));
    await settle();

    assert.strictEqual(env.doc.getElementById('mark-error').textContent, stubCopy.recovery.request_failed);
    assert.ok(env.doc.getElementById('mark-way-out').textContent.includes('initial-state-failure'));
    assert.strictEqual(env.allRequests.some(r => r.opts && r.opts.body && JSON.parse(r.opts.body).action === 'regenerate_mark'), false);

    retryBtn.click();
    await settle();

    const req2 = env.nextPending('/init/api/state');
    assert.ok(req2);
    req2.resolve({
      ...defaultState(),
      mark: { state: 'unavailable' }
    });
    await settle();

    const regenCalls = env.allRequests.filter(r => r.opts && r.opts.body && JSON.parse(r.opts.body).action === 'regenerate_mark');
    assert.strictEqual(regenCalls.length, 1);
  }

  // CASE 0B: Initial state read deadline abort (8000ms), activeElement, role alert, retry without regenerate
  {
    const env = createPageEnvironment(markup, scriptCode, { bootstrap: stubCopy });
    env.boot();
    await settle();

    const req1 = env.nextPending('/init/api/state');
    assert.ok(req1);

    env.advanceTime(8000);
    await settle();

    const markErr = env.doc.getElementById('mark-error');
    assert.ok(markErr.textContent.length > 0);
    assert.strictEqual(env.doc.activeElement, markErr);
    assert.strictEqual(markErr.getAttribute('role'), 'alert');

    const reqCountBefore = env.allRequests.filter(r => r.url === '/init/api/state').length;
    env.advanceTime(8000);
    await settle();
    const reqCountAfter = env.allRequests.filter(r => r.url === '/init/api/state').length;
    assert.strictEqual(reqCountBefore, reqCountAfter);

    const retryBtn = env.doc.getElementById('setup-retry');
    retryBtn.click();
    await settle();

    const req2 = env.nextPending('/init/api/state');
    assert.ok(req2);
    req2.resolve({
      ...defaultState(),
      mark: { state: 'proposed', proposal_id: 'P_retry', render: makeMark(['prop1', 'prop2']) }
    });
    await settle();

    assert.strictEqual(retryBtn.hidden, true);
    assert.ok(env.doc.getElementById('journal-mark-display').textContent.includes('prop1'));
    const anyRegen = env.allRequests.some(r => r.opts && r.opts.body && JSON.parse(r.opts.body).action === 'regenerate_mark');
    assert.strictEqual(anyRegen, false);
  }

  // CASE 0C: Mark snapshot validation and omitted mark
  {
    // Boot proposed with proposal_id and no render
    const env1 = createPageEnvironment(markup, scriptCode);
    env1.boot();
    await settle();
    env1.nextPending().resolve({
      ...defaultState(),
      mark: { state: 'proposed', proposal_id: 'P_no_render', render: null }
    });
    await settle();

    const contBtn1 = env1.doc.getElementById('mark-continue');
    assert.strictEqual(contBtn1.disabled, true);
    assert.strictEqual(env1.doc.getElementById('journal-mark-display').textContent, '');
    assert.strictEqual(env1.allRequests.some(r => r.opts && r.opts.body && JSON.parse(r.opts.body).action === 'regenerate_mark'), false);

    // Boot with mark omitted
    const env2 = createPageEnvironment(markup, scriptCode);
    env2.boot();
    await settle();
    env2.nextPending().resolve({
      ...defaultState(),
      mark: null
    });
    await settle();

    assert.ok(env2.doc.getElementById('mark-error').textContent.length > 0);
    assert.strictEqual(env2.allRequests.some(r => r.opts && r.opts.body && JSON.parse(r.opts.body).action === 'regenerate_mark'), false);
  }

  // CASE 1: Fresh unavailable state, try another, continue, locked state advance
  {
    const env = createPageEnvironment(markup, scriptCode);
    env.boot();
    await settle();

    const req1 = env.nextPending();
    assert.ok(req1 && req1.url === '/init/api/state');
    req1.resolve(defaultState());
    await settle();

    const req2 = env.nextPending();
    assert.ok(req2 && req2.url === '/init/api/action');
    const p1 = JSON.parse(req2.opts.body);
    assert.strictEqual(p1.action, 'regenerate_mark');

    req2.resolve({
      ...defaultState(),
      mark: { state: 'proposed', proposal_id: 'P1', render: makeMark(['alpha', 'beta']) }
    });
    await settle();

    const display = env.doc.getElementById('journal-mark-display');
    assert.ok(display.textContent.includes('alpha') && display.textContent.includes('beta'));
    const card = display.querySelector('.mark-card');
    assert.strictEqual(card.getAttribute('role'), 'group');
    assert.strictEqual(card.querySelector('small').textContent, 'c1 icon1 0° · c2 icon2 0° · alpha · beta');
    assert.strictEqual(card.querySelector('.mark-words').getAttribute('aria-hidden'), 'true');

    const tryAnother = env.doc.getElementById('mark-try-another');
    tryAnother.click();
    await settle();

    const req3 = env.nextPending();
    assert.ok(req3 && req3.url === '/init/api/action');
    const p2 = JSON.parse(req3.opts.body);
    assert.strictEqual(p2.action, 'regenerate_mark');

    req3.resolve({
      ...defaultState(),
      mark: { state: 'proposed', proposal_id: 'P2', render: makeMark(['gamma', 'delta']) }
    });
    await settle();

    const contBtn = env.doc.getElementById('mark-continue');
    contBtn.click();
    await settle();

    const req4 = env.nextPending();
    assert.ok(req4 && req4.url === '/init/api/action');
    const p3 = JSON.parse(req4.opts.body);
    assert.strictEqual(p3.action, 'commit_mark');
    assert.strictEqual(p3.proposal_id, 'P2');

    // Twin page for proposed commit resolve
    {
      const twin = createPageEnvironment(markup, scriptCode);
      twin.boot();
      await settle();
      twin.nextPending().resolve(defaultState());
      await settle();
      twin.nextPending().resolve({ ...defaultState(), mark: { state: 'proposed', proposal_id: 'P2', render: makeMark(['gamma', 'delta']) } });
      await settle();
      twin.doc.getElementById('mark-continue').click();
      await settle();
      twin.nextPending().resolve({ ...defaultState(), mark: { state: 'proposed', proposal_id: 'P2', render: makeMark(['gamma', 'delta']) } });
      await settle();
      assert.strictEqual(twin.doc.getElementById('setup-thinking').hidden, true);
    }

    // Main page resolves locked
    req4.resolve({
      ...defaultState(),
      mark: { state: 'locked', proposal_id: 'P2', render: makeMark(['gamma', 'delta']) }
    });
    await settle();

    assert.strictEqual(env.doc.getElementById('setup-thinking').hidden, false);
    assert.strictEqual(env.doc.getElementById('setup-mark').hidden, true);

    // Twin page for commit throw
    {
      const twinThrow = createPageEnvironment(markup, scriptCode);
      twinThrow.boot();
      await settle();
      twinThrow.nextPending().resolve(defaultState());
      await settle();
      twinThrow.nextPending().resolve({ ...defaultState(), mark: { state: 'proposed', proposal_id: 'P2', render: makeMark() } });
      await settle();
      twinThrow.doc.getElementById('mark-continue').click();
      await settle();
      twinThrow.nextPending().reject({ status: 500, reasonCode: 'link_identity_error', rawDetail: '/private/test: denied token=hidden', serverMessage: 'err-server', message: 'err' });
      await settle();
      assert.strictEqual(twinThrow.doc.getElementById('setup-mark').hidden, false);
      assert.strictEqual(twinThrow.doc.getElementById('mark-error').textContent, 'err-server');
      const fold = twinThrow.doc.getElementById('mark-way-out');
      assert.ok(fold.textContent.includes('denied'));
      assert.ok(!fold.textContent.includes('hidden'));
      assert.ok(!fold.querySelector('details').open);
    }

    // Twin page for already locked boot
    {
      const twinLocked = createPageEnvironment(markup, scriptCode);
      twinLocked.boot();
      await settle();
      twinLocked.nextPending().resolve({
        ...defaultState(),
        mark: { state: 'locked', proposal_id: 'P_locked', render: makeMark() }
      });
      await settle();
      const anyRegen = twinLocked.allRequests.some(r => r.opts && r.opts.body && JSON.parse(r.opts.body).action === 'regenerate_mark');
      assert.strictEqual(anyRegen, false);
    }
  }

  // CASE 2: Boot proposed X, poll in flight held, try another held, click continue twice -> no commit, poll resolve Z ignored, Y adopted, commit Y locked, stale pre-lock poll ignored
  {
    const env = createPageEnvironment(markup, scriptCode);
    env.boot();
    await settle();

    const bootState = {
      ...defaultState(),
      mark: { state: 'proposed', proposal_id: 'X', render: makeMark(['wordX1', 'wordX2']) },
      downloads: { thinking: { state: 'downloading', attempt_id: 't-0', bytes_done: 1, bytes_total: 9 }, speech: { state: 'idle' } }
    };
    env.nextPending().resolve(bootState);
    await settle();

    env.advanceTime(1000);
    const heldPoll = env.nextPending();
    assert.ok(heldPoll && heldPoll.url === '/init/api/state');

    env.doc.getElementById('mark-try-another').click();
    await settle();
    const heldRegen = env.nextPending('/init/api/action');
    assert.ok(heldRegen && heldRegen.url === '/init/api/action');

    env.doc.getElementById('mark-continue').click();
    env.doc.getElementById('mark-continue').click();
    await settle();

    const commitPosted = env.allRequests.some(r => r.opts && r.opts.body && JSON.parse(r.opts.body).action === 'commit_mark');
    assert.strictEqual(commitPosted, false);

    heldPoll.resolve({
      ...defaultState(),
      downloads: bootState.downloads,
      mark: { state: 'proposed', proposal_id: 'Z', render: makeMark(['wordZ1', 'wordZ2']) }
    });
    await settle();

    const display = env.doc.getElementById('journal-mark-display');
    assert.ok(display.textContent.includes('wordX1') && display.textContent.includes('wordX2'));
    assert.strictEqual(env.allRequests.some(r => r.opts && r.opts.body && JSON.parse(r.opts.body).proposal_id === 'Z'), false);

    heldRegen.resolve({
      ...defaultState(),
      downloads: bootState.downloads,
      mark: { state: 'proposed', proposal_id: 'Y', render: makeMark(['wordY1', 'wordY2']) }
    });
    await settle();

    assert.ok(display.textContent.includes('wordY1') && display.textContent.includes('wordY2'));

    env.doc.getElementById('mark-continue').click();
    await settle();

    const commitReq = env.nextPending('/init/api/action');
    assert.ok(commitReq && commitReq.url === '/init/api/action');
    const commitBody = JSON.parse(commitReq.opts.body);
    assert.strictEqual(commitBody.action, 'commit_mark');
    assert.strictEqual(commitBody.proposal_id, 'Y');

    commitReq.resolve({
      ...defaultState(),
      downloads: bootState.downloads,
      mark: { state: 'locked', proposal_id: 'Y', render: makeMark(['wordY1', 'wordY2']) }
    });
    await settle();

    env.advanceTime(1000);
    const postLockPoll = env.nextPending('/init/api/state');
    assert.ok(postLockPoll && postLockPoll.url === '/init/api/state');

    postLockPoll.resolve({
      ...defaultState(),
      mark: { state: 'proposed', proposal_id: 'X', render: makeMark(['wordX1', 'wordX2']) }
    });
    await settle();

    assert.ok(display.textContent.includes('wordY1') && display.textContent.includes('wordY2'));
    assert.ok(env.doc.getElementById('mark-try-another').hidden || env.doc.getElementById('setup-mark').hidden);
    const commitCalls = env.allRequests.filter(r => r.opts && r.opts.body && JSON.parse(r.opts.body).action === 'commit_mark');
    for (const c of commitCalls) {
      assert.strictEqual(JSON.parse(c.opts.body).proposal_id, 'Y');
    }
  }

  // CASE 3: Proposal conflict 409, clicks during held refresh, resolution of Y, 8000ms abort on second conflict, delayed resolution of X ignored
  {
    const env = createPageEnvironment(markup, scriptCode);
    env.boot();
    await settle();

    env.nextPending().resolve({
      ...defaultState(),
      mark: { state: 'proposed', proposal_id: 'X', render: makeMark(['wordX1', 'wordX2']) }
    });
    await settle();

    const display = env.doc.getElementById('journal-mark-display');
    assert.ok(display.textContent.includes('wordX1'));

    // Commit returns 409 proposal_conflict
    env.doc.getElementById('mark-continue').click();
    await settle();

    const commitReq = env.nextPending();
    commitReq.reject({
      status: 409,
      reasonCode: 'proposal_conflict',
      rawDetail: 'detail-conflict'
    });
    await settle();

    assert.strictEqual(env.doc.getElementById('mark-error').textContent, 'detail-conflict');

    const stateReq1 = env.nextPending('/init/api/state');
    assert.ok(stateReq1);

    // While the refresh GET is held, click continue and try another. No further action is posted.
    const actionCountBefore = env.allRequests.filter(r => r.url === '/init/api/action').length;
    env.doc.getElementById('mark-continue').click();
    env.doc.getElementById('mark-try-another').click();
    await settle();
    const actionCountAfter = env.allRequests.filter(r => r.url === '/init/api/action').length;
    assert.strictEqual(actionCountBefore, actionCountAfter);

    // Resolve the refresh as valid Y. Y's words show. Y is not posted until a later continue click.
    stateReq1.resolve({
      ...defaultState(),
      mark: { state: 'proposed', proposal_id: 'Y', render: makeMark(['wordY1', 'wordY2']) }
    });
    await settle();

    assert.ok(display.textContent.includes('wordY1') && display.textContent.includes('wordY2'));
    assert.strictEqual(env.allRequests.some(r => r.opts && r.opts.body && JSON.parse(r.opts.body).proposal_id === 'Y'), false);

    // After Y is shown, continue again, 409, hold that second refresh. Advance 8000 so it aborts. Words stay Y.
    env.doc.getElementById('mark-continue').click();
    await settle();
    const commitReq2 = env.nextPending('/init/api/action');
    assert.strictEqual(JSON.parse(commitReq2.opts.body).proposal_id, 'Y');
    commitReq2.reject({
      status: 409,
      reasonCode: 'proposal_conflict',
      rawDetail: 'detail-conflict-2'
    });
    await settle();

    const stateReq2 = env.nextPending('/init/api/state');
    assert.ok(stateReq2);

    env.advanceTime(8000);
    await settle();

    assert.ok(display.textContent.includes('wordY1') && display.textContent.includes('wordY2'));

    // Then resolve that aborted request with valid X. Words stay Y. No regenerate_mark.
    stateReq2.resolve({
      ...defaultState(),
      mark: { state: 'proposed', proposal_id: 'X', render: makeMark(['wordX1', 'wordX2']) }
    });
    await settle();

    assert.ok(display.textContent.includes('wordY1') && display.textContent.includes('wordY2'));
    assert.strictEqual(env.allRequests.some(r => r.opts && r.opts.body && JSON.parse(r.opts.body).action === 'regenerate_mark'), false);
  }

  // CASE 4: Capability & Size variations
  {
    // Twin A (1000 bytes)
    const envA = createPageEnvironment(markup, scriptCode);
    envA.boot();
    await settle();
    envA.nextPending().resolve({
      ...defaultState(),
      mark: { state: 'locked', proposal_id: 'L', render: makeMark() },
      thinking: { choice: null, saved: false, capability: 'ok', download_bytes: 1000 }
    });
    await settle();
    const capReqA = envA.nextPending();
    if (capReqA && capReqA.url === '/init/api/local-capability') {
      capReqA.resolve({ overall: 'ok', checks: [] });
      await settle();
    }
    const summaryA = envA.doc.getElementById('thinking-summary').textContent;
    assert.strictEqual(summaryA, stubCopy.thinking.default_line.replace('{size}', '1 KB'));

    // Twin B (2000000 bytes)
    const envB = createPageEnvironment(markup, scriptCode);
    envB.boot();
    await settle();
    envB.nextPending().resolve({
      ...defaultState(),
      mark: { state: 'locked', proposal_id: 'L', render: makeMark() },
      thinking: { choice: null, saved: false, capability: 'ok', download_bytes: 2000000 }
    });
    await settle();
    const capReqB = envB.nextPending();
    if (capReqB && capReqB.url === '/init/api/local-capability') {
      capReqB.resolve({ overall: 'ok', checks: [] });
      await settle();
    }
    const summaryB = envB.doc.getElementById('thinking-summary').textContent;
    assert.strictEqual(summaryB, stubCopy.thinking.default_line.replace('{size}', '2 MB'));
    assert.notStrictEqual(summaryA, summaryB);

    // Twin C (null bytes)
    const envC = createPageEnvironment(markup, scriptCode);
    envC.boot();
    await settle();
    envC.nextPending().resolve({
      ...defaultState(),
      mark: { state: 'locked', proposal_id: 'L', render: makeMark() },
      thinking: { choice: null, saved: false, capability: 'ok', download_bytes: null }
    });
    await settle();
    const capReqC = envC.nextPending();
    if (capReqC && capReqC.url === '/init/api/local-capability') {
      capReqC.resolve({ overall: 'ok', checks: [] });
      await settle();
    }
    const summaryC = envC.doc.getElementById('thinking-summary').textContent;
    assert.strictEqual(summaryC, stubCopy.thinking.default_line.replace('{size}', stubCopy.thinking.size_unknown));
    assert.strictEqual(summaryC.includes('1 KB') || summaryC.includes('2 MB') || summaryC.includes('1000') || summaryC.includes('2000000'), false);

    // Twin D (blocked capability)
    const envD = createPageEnvironment(markup, scriptCode);
    envD.boot();
    await settle();
    envD.nextPending().resolve({
      ...defaultState(),
      mark: { state: 'locked', proposal_id: 'L', render: makeMark() },
      thinking: { choice: null, saved: false, capability: 'blocked', download_bytes: null }
    });
    await settle();
    const capReqD = envD.nextPending();
    assert.ok(capReqD && capReqD.url === '/init/api/local-capability');
    capReqD.resolve({
      overall: 'blocked',
      checks: [{ name: 'local', severity: 'blocked', detail: 'detail-blocked' }]
    });
    await settle();

    const localInputD = envD.doc.querySelector('input[value="local"]');
    assert.strictEqual(localInputD.disabled, true);
    assert.strictEqual(envD.doc.querySelector('input[value="byo"]').disabled, false);
    assert.strictEqual(envD.doc.querySelector('input[value="spp"]').disabled, false);
    assert.strictEqual(envD.doc.querySelector('input[value="later"]').disabled, false);
    assert.strictEqual(localInputD.parent.classList.contains('is-unavailable'), true);
    // A computer that can't run local gets no greyed choice: the row is gone and its reason stays.
    assert.strictEqual(localInputD.parent.hidden, true);

    const reasonSpanD = envD.doc.getElementById('thinking-local-reason');
    assert.ok(reasonSpanD && reasonSpanD.textContent.includes('detail-blocked'));
    assert.strictEqual(reasonSpanD.classList.contains('error-message'), false);
    const errMsgsD = envD.doc.querySelectorAll('.error-message');
    assert.ok(errMsgsD.every(el => !el.textContent.includes('detail-blocked')));

    assert.strictEqual(envD.doc.getElementById('thinking-summary').hidden, false);
    assert.strictEqual(envD.doc.getElementById('thinking-summary').textContent, stubCopy.thinking.choose_later);
    assert.strictEqual(envD.doc.getElementById('thinking-choose-later').hidden, true);
    const checkedD = envD.doc.querySelectorAll('input[name="thinking-choice"]:checked');
    assert.strictEqual(checkedD.length, 0);

    envD.doc.getElementById('thinking-continue').click();
    await settle();
    const saveReqD = envD.nextPending();
    assert.ok(saveReqD && saveReqD.url === '/init/api/action');
    assert.strictEqual(JSON.parse(saveReqD.opts.body).action, 'save_thinking');
    assert.strictEqual(JSON.parse(saveReqD.opts.body).choice, 'later');

    // Twin E (unknown capability)
    const envE = createPageEnvironment(markup, scriptCode);
    envE.boot();
    await settle();
    envE.nextPending().resolve({
      ...defaultState(),
      mark: { state: 'locked', proposal_id: 'L', render: makeMark() },
      thinking: { choice: null, saved: false, capability: 'unknown', download_bytes: null }
    });
    await settle();
    const capReqE = envE.nextPending();
    if (capReqE) {
      capReqE.resolve({ overall: 'unknown', checks: [] });
      await settle();
    }
    const localInputE = envE.doc.querySelector('input[value="local"]');
    assert.strictEqual(localInputE.disabled, true);
    assert.strictEqual(localInputE.parent.classList.contains('is-unavailable'), true);
    const reasonSpanE = envE.doc.getElementById('thinking-local-reason');
    assert.ok(reasonSpanE && reasonSpanE.textContent.length > 0);
    assert.strictEqual(reasonSpanE.hidden, false);
    assert.strictEqual(envE.doc.getElementById('thinking-summary').hidden, false);
    assert.strictEqual(envE.doc.getElementById('thinking-summary').textContent, stubCopy.thinking.choose_later);
    assert.strictEqual(envE.doc.getElementById('thinking-choose-later').hidden, true);
    assert.strictEqual(envE.doc.querySelectorAll('input[name="thinking-choice"]:checked').length, 0);

    envE.doc.getElementById('thinking-continue').click();
    await settle();
    const saveReqE = envE.nextPending();
    assert.ok(saveReqE && saveReqE.url === '/init/api/action');
    assert.strictEqual(JSON.parse(saveReqE.opts.body).action, 'save_thinking');
    assert.notStrictEqual(JSON.parse(saveReqE.opts.body).choice, 'local');

    // Twin E2 (unknown capability with one check detail)
    const envE2 = createPageEnvironment(markup, scriptCode);
    envE2.boot();
    await settle();
    envE2.nextPending().resolve({
      ...defaultState(),
      mark: { state: 'locked', proposal_id: 'L', render: makeMark() },
      thinking: { choice: null, saved: false, capability: 'unknown', download_bytes: null }
    });
    await settle();
    const capReqE2 = envE2.nextPending();
    if (capReqE2) {
      capReqE2.resolve({
        overall: 'unknown',
        checks: [{ name: 'local', severity: 'unknown', detail: 'detail-unknown' }]
      });
      await settle();
    }
    const localInputE2 = envE2.doc.querySelector('input[value="local"]');
    assert.strictEqual(localInputE2.disabled, true);
    assert.strictEqual(localInputE2.parent.classList.contains('is-unavailable'), true);
    const reasonSpanE2 = envE2.doc.getElementById('thinking-local-reason');
    assert.ok(reasonSpanE2 && reasonSpanE2.textContent.includes('detail-unknown'));
    assert.strictEqual(reasonSpanE2.hidden, false);
    assert.strictEqual(envE2.doc.querySelectorAll('input[name="thinking-choice"]:checked').length, 0);

    // Twin E3 (unknown capability + local_admitted: false)
    const envE3 = createPageEnvironment(markup, scriptCode);
    envE3.boot();
    await settle();
    envE3.nextPending().resolve({
      ...defaultState(),
      mark: { state: 'locked', proposal_id: 'L', render: makeMark() },
      thinking: { choice: null, saved: false, capability: 'unknown', download_bytes: null }
    });
    await settle();
    const capReqE3 = envE3.nextPending();
    if (capReqE3) {
      capReqE3.resolve({ overall: 'unknown', local_admitted: false, checks: [] });
      await settle();
    }
    const localInputE3 = envE3.doc.querySelector('input[value="local"]');
    assert.strictEqual(localInputE3.disabled, true);
    assert.strictEqual(localInputE3.parent.classList.contains('is-unavailable'), true);
    const reasonSpanE3 = envE3.doc.getElementById('thinking-local-reason');
    assert.ok(reasonSpanE3 && reasonSpanE3.textContent.length > 0);
    assert.strictEqual(reasonSpanE3.hidden, false);
    assert.strictEqual(envE3.doc.querySelectorAll('input[name="thinking-choice"]:checked').length, 0);

    envE3.doc.getElementById('thinking-continue').click();
    await settle();
    const saveReqE3 = envE3.nextPending();
    assert.ok(saveReqE3 && saveReqE3.url === '/init/api/action');
    assert.strictEqual(JSON.parse(saveReqE3.opts.body).action, 'save_thinking');
    assert.notStrictEqual(JSON.parse(saveReqE3.opts.body).choice, 'local');

    // Twin E4 (unknown capability + local_admitted: true)
    const envE4 = createPageEnvironment(markup, scriptCode);
    envE4.boot();
    await settle();
    envE4.nextPending().resolve({
      ...defaultState(),
      mark: { state: 'locked', proposal_id: 'L', render: makeMark() },
      thinking: { choice: null, saved: false, capability: 'unknown', download_bytes: null }
    });
    await settle();
    const capReqE4 = envE4.nextPending();
    if (capReqE4) {
      capReqE4.resolve({ overall: 'unknown', local_admitted: true, checks: [] });
      await settle();
    }
    const localInputE4 = envE4.doc.querySelector('input[value="local"]');
    assert.strictEqual(localInputE4.disabled, false);
    assert.strictEqual(localInputE4.parent.classList.contains('is-unavailable'), false);
    const reasonSpanE4 = envE4.doc.getElementById('thinking-local-reason');
    assert.ok(reasonSpanE4 && reasonSpanE4.textContent.length > 0);
    assert.strictEqual(reasonSpanE4.hidden, false);
    assert.strictEqual(reasonSpanE4.classList.contains('error-message'), false);
    assert.strictEqual(envE4.doc.querySelectorAll('input[name="thinking-choice"]:checked').length, 0);

    localInputE4.click();
    await settle();
    assert.strictEqual(envE4.doc.querySelectorAll('input[name="thinking-choice"]:checked').length, 1);
    assert.strictEqual(localInputE4.checked, true);

    envE4.doc.getElementById('thinking-continue').click();
    await settle();
    const saveReqE4 = envE4.nextPending();
    assert.ok(saveReqE4 && saveReqE4.url === '/init/api/action');
    assert.strictEqual(JSON.parse(saveReqE4.opts.body).action, 'save_thinking');
    assert.strictEqual(JSON.parse(saveReqE4.opts.body).choice, 'local');

    // Twin F (capability failure)
    const envF = createPageEnvironment(markup, scriptCode);
    envF.boot();
    await settle();
    envF.nextPending().resolve({
      ...defaultState(),
      mark: { state: 'locked', proposal_id: 'L', render: makeMark() },
      thinking: { choice: null, saved: false, capability: 'ok', download_bytes: null }
    });
    await settle();
    const capReqF = envF.nextPending();
    if (capReqF) {
      capReqF.reject(new Error('probe failed'));
      await settle();
    }
    const localInputF = envF.doc.querySelector('input[value="local"]');
    assert.strictEqual(localInputF.disabled, false);
    const reasonSpanF = envF.doc.getElementById('thinking-local-reason');
    assert.strictEqual(reasonSpanF ? reasonSpanF.textContent : '', '');

    // Twin G (state capability ok, local-capability warning)
    const envG = createPageEnvironment(markup, scriptCode);
    envG.boot();
    await settle();
    envG.nextPending().resolve({
      ...defaultState(),
      mark: { state: 'locked', proposal_id: 'L', render: makeMark() },
      thinking: { choice: null, saved: false, capability: 'ok', download_bytes: 4000 }
    });
    await settle();
    const capReqG = envG.nextPending();
    assert.ok(capReqG && capReqG.url === '/init/api/local-capability');
    capReqG.resolve({
      overall: 'warning',
      checks: [{ name: 'gpu', severity: 'warning', detail: 'gpu slow' }]
    });
    await settle();
    const localInputG = envG.doc.querySelector('input[value="local"]');
    assert.strictEqual(localInputG.disabled, true);
    assert.strictEqual(localInputG.parent.classList.contains('is-unavailable'), true);
    assert.strictEqual(envG.doc.querySelectorAll('input[name="thinking-choice"]:checked').length, 0);
    const summaryG = envG.doc.getElementById('thinking-summary').textContent;
    assert.strictEqual(summaryG.includes('4 KB'), false);
    assert.strictEqual(summaryG, stubCopy.thinking.choose_later);

    envG.doc.getElementById('thinking-continue').click();
    await settle();
    const saveReqG = envG.nextPending();
    assert.ok(saveReqG && saveReqG.url === '/init/api/action');
    assert.strictEqual(JSON.parse(saveReqG.opts.body).action, 'save_thinking');
    assert.notStrictEqual(JSON.parse(saveReqG.opts.body).choice, 'local');

    // Before the capability request resolves, setup state capability unknown: local enabled, not is-unavailable
    const envBefore = createPageEnvironment(markup, scriptCode);
    envBefore.boot();
    await settle();
    envBefore.nextPending().resolve({
      ...defaultState(),
      mark: { state: 'locked', proposal_id: 'L', render: makeMark() },
      thinking: { choice: null, saved: false, capability: 'unknown', download_bytes: null }
    });
    await settle();
    const localInputBefore = envBefore.doc.querySelector('input[value="local"]');
    assert.strictEqual(localInputBefore.disabled, false);
    assert.strictEqual(localInputBefore.parent.classList.contains('is-unavailable'), false);

    // Show a non-empty #thinking-error, then fire choice change listener -> #thinking-error is hidden and empty
    const errorEl = envBefore.doc.getElementById('thinking-error');
    errorEl.textContent = 'some error';
    errorEl.hidden = false;
    const laterInput = envBefore.doc.querySelector('input[value="later"]');
    laterInput.click();
    await settle();
    assert.strictEqual(errorEl.hidden, true);
    assert.strictEqual(errorEl.textContent, '');
  }

  // CASE: Continue sends the choice the page shows, whichever way and whenever the computer check answers.
  {
    const CHECK = '/init/api/local-capability';
    const ACTION = '/init/api/action';
    const ADMITTED = { overall: 'unknown', local_admitted: true, checks: [] };
    const REFUSED = { overall: 'unknown', local_admitted: false, checks: [] };
    const thinkingState = (thinking) => ({
      ...defaultState(),
      mark: { state: 'locked', proposal_id: 'L', render: makeMark() },
      thinking: { choice: null, saved: false, capability: 'unknown', download_bytes: null, ...thinking },
    });
    const open = async (thinking = {}) => {
      const env = createPageEnvironment(markup, scriptCode);
      env.boot();
      await settle();
      env.nextPending('/init/api/state').resolve(thinkingState(thinking));
      await settle();
      assert.ok(env.nextPending(CHECK));
      return env;
    };
    const assertWaiting = (env, waiting) => {
      const status = env.doc.getElementById('thinking-check');
      assert.strictEqual(status?.textContent || '', waiting ? stubCopy.thinking.checking : '');
      if (waiting) {
        for (let el = status; el; el = el.parent) assert.ok(!el.hidden);
      }
    };
    const button = (env) => env.doc.getElementById('thinking-continue');
    const click = async (element) => { element.click(); await settle(); };
    const pick = (env, choice) => click(
      env.doc.querySelectorAll('input[name="thinking-choice"]').find(radio => radio.value === choice)
    );
    const checked = (env) => env.doc.querySelectorAll('input[name="thinking-choice"]:checked').map(radio => radio.value);
    const check = async (env, answer) => { env.nextPending(CHECK).resolve(answer); await settle(); };
    const actions = (env) => env.allRequests.filter(req => req.url === ACTION)
      .map(req => JSON.parse(req.opts.body))
      .map(({ action, choice }) => (choice ? `${action} ${choice}` : action));
    const saveAs = async (env, choice, capability = 'unknown') => {
      env.nextPending(ACTION).resolve(thinkingState({ choice, saved: true, capability }));
      await settle();
    };
    const assertStopped = (env, sent) => {
      assert.deepStrictEqual(actions(env), sent);
      assert.strictEqual(button(env).disabled, false);
      assert.strictEqual(checked(env).includes('local'), false);
      assert.strictEqual(env.doc.getElementById('thinking-options').hidden, false);
      assert.strictEqual(env.doc.getElementById('thinking-local-reason').hidden, false);
      assert.ok(env.doc.getElementById('thinking-local-reason').textContent.length > 0);
    };

    // Continue before the check answers, and after it: Local is sent once the check admits it.
    const early = await open();
    await pick(early, 'local');
    assertWaiting(early, false);
    await click(button(early));
    assertWaiting(early, true);
    assert.deepStrictEqual(actions(early), []);
    assert.strictEqual(button(early).disabled, true);
    assert.deepStrictEqual(checked(early), ['local']);
    await check(early, ADMITTED);
    assertWaiting(early, false);
    assert.deepStrictEqual(actions(early), ['save_thinking local']);
    await saveAs(early, 'local');
    assert.deepStrictEqual(actions(early), ['save_thinking local', 'finalize']);

    const late = await open();
    await pick(late, 'local');
    await check(late, ADMITTED);
    await click(button(late));
    await saveAs(late, 'local');
    assert.deepStrictEqual(actions(late), ['save_thinking local', 'finalize']);

    // The check refuses, or can't run: nothing is sent until the owner continues with what is shown then.
    for (const settleCheck of [
      (env) => check(env, REFUSED),
      async (env) => { env.nextPending(CHECK).reject(new Error('probe failed')); await settle(); },
    ]) {
      const refused = await open();
      await pick(refused, 'local');
      await click(button(refused));
      await settleCheck(refused);
      assertStopped(refused, []);
      await pick(refused, 'spp');
      await click(button(refused));
      assert.deepStrictEqual(actions(refused), ['save_thinking spp']);
    }

    // Local saved earlier: it needs no second save, and it isn't finished with once the check refuses it.
    const savedLocal = await open({ choice: 'local', saved: true });
    await click(button(savedLocal));
    assert.deepStrictEqual(actions(savedLocal), []);
    await check(savedLocal, ADMITTED);
    assert.deepStrictEqual(actions(savedLocal), ['finalize']);

    // Its options were folded away, so the reason comes into view with them.
    const savedLocalRefused = await open({ choice: 'local', saved: true });
    assert.strictEqual(savedLocalRefused.doc.getElementById('thinking-options').hidden, true);
    await click(button(savedLocalRefused));
    assertWaiting(savedLocalRefused, true);
    await check(savedLocalRefused, REFUSED);
    assertWaiting(savedLocalRefused, false);
    assertStopped(savedLocalRefused, []);

    // Another pick ends the wait, and the late answer sends nothing.
    const changed = await open();
    await pick(changed, 'local');
    await click(button(changed));
    await pick(changed, 'byo');
    assertWaiting(changed, false);
    assert.strictEqual(button(changed).disabled, false);
    await check(changed, ADMITTED);
    assert.deepStrictEqual(actions(changed), []);
    assert.deepStrictEqual(checked(changed), ['byo']);
    await click(button(changed));
    assert.deepStrictEqual(actions(changed), ['save_thinking byo']);

    // Away from Local and back while waiting: one save, not two.
    const backToLocal = await open();
    await pick(backToLocal, 'local');
    await click(button(backToLocal));
    await pick(backToLocal, 'later');
    await pick(backToLocal, 'local');
    await click(button(backToLocal));
    await check(backToLocal, ADMITTED);
    assert.deepStrictEqual(actions(backToLocal), ['save_thinking local']);

    // The check refuses a pick while its save is on the way: setup doesn't finish with it.
    const refusedDuringSave = await open({ capability: 'ok' });
    await pick(refusedDuringSave, 'local');
    await click(button(refusedDuringSave));
    assertWaiting(refusedDuringSave, false);
    assert.deepStrictEqual(actions(refusedDuringSave), ['save_thinking local']);
    await check(refusedDuringSave, REFUSED);
    await saveAs(refusedDuringSave, 'local', 'ok');
    assert.deepStrictEqual(actions(refusedDuringSave), ['save_thinking local']);
    assert.strictEqual(button(refusedDuringSave).disabled, false);
    assert.strictEqual(checked(refusedDuringSave).includes('local'), false);
    await click(button(refusedDuringSave));
    assert.deepStrictEqual(actions(refusedDuringSave), ['save_thinking local', 'save_thinking later']);

    // Too late to matter: setup is already finishing, and the page still moves on.
    const refusedDuringFinish = await open({ choice: 'local', saved: true, capability: 'ok' });
    await click(button(refusedDuringFinish));
    assert.deepStrictEqual(actions(refusedDuringFinish), ['finalize']);
    await check(refusedDuringFinish, REFUSED);
    refusedDuringFinish.nextPending(ACTION).resolve({ done: true, redirect: '/app/home' });
    await settle();
    assert.strictEqual(refusedDuringFinish.window.location.href, '/app/home');

    // Back to the saved choice while another one is being saved: the journal holds the other by then,
    // or may hold it when the answer is lost, so the first is saved again before setup finishes.
    for (const answerSave of [
      (env) => saveAs(env, 'spp', 'ok'),
      async (env) => { env.nextPending(ACTION).reject(new Error('answer lost')); await settle(); },
    ]) {
      const returned = await open({ choice: 'byo', saved: true, capability: 'ok' });
      await check(returned, { overall: 'ok', checks: [] });
      await pick(returned, 'spp');
      await click(button(returned));
      await pick(returned, 'byo');
      await answerSave(returned);
      assert.deepStrictEqual(checked(returned), ['byo']);
      await click(button(returned));
      await saveAs(returned, 'byo', 'ok');
      assert.deepStrictEqual(actions(returned), ['save_thinking spp', 'save_thinking byo', 'finalize']);
    }
  }

  // CASE 5: Options revealed, poll does not clear user pick, continue paths, done:false leaves /init
  {
    const choices = ['byo', 'local', 'spp', 'later'];
    for (const targetChoice of choices) {
      const env = createPageEnvironment(markup, scriptCode);
      env.boot();
      await settle();

      env.nextPending().resolve({
        ...defaultState(),
        mark: { state: 'locked', proposal_id: 'L', render: makeMark() },
        thinking: { choice: null, saved: false, capability: 'ok', download_bytes: null },
        downloads: { speech: { state: 'downloading', bytes_done: 1, bytes_total: 10 }, thinking: { state: 'idle' } }
      });
      await settle();

      const cap = env.nextPending();
      if (cap && cap.url === '/init/api/local-capability') {
        cap.resolve({ overall: 'ok', checks: [] });
        await settle();
      }

      env.doc.getElementById('thinking-change').click();
      assert.strictEqual(env.doc.getElementById('thinking-options').hidden, false);

      const allLabels = env.doc.querySelectorAll('label.radio-option');
      const localL = allLabels.find(l => l.querySelector('input[value="local"]'));
      const sppL = allLabels.find(l => l.querySelector('input[value="spp"]'));
      const byoL = allLabels.find(l => l.querySelector('input[value="byo"]'));
      const laterL = allLabels.find(l => l.querySelector('input[value="later"]'));
      assert.ok(localL.textContent.includes(stubCopy.thinking.choices[0].label));
      assert.ok(localL.textContent.includes(stubCopy.thinking.choices[0].sub));
      assert.ok(localL.textContent.includes(stubCopy.thinking.choices[0].description));
      assert.ok(sppL.textContent.includes(stubCopy.thinking.choices[1].label));
      assert.ok(sppL.textContent.includes(stubCopy.thinking.choices[1].sub));
      assert.ok(sppL.textContent.includes(stubCopy.thinking.choices[1].description));
      assert.ok(byoL.textContent.includes(stubCopy.thinking.choices[2].label));
      assert.ok(byoL.textContent.includes(stubCopy.thinking.choices[2].sub));
      assert.ok(byoL.textContent.includes(stubCopy.thinking.choices[2].description));
      assert.strictEqual(laterL.textContent, stubCopy.thinking.later);
      assert.strictEqual(laterL.textContent.includes(stubCopy.thinking.choices[0].description), false);

      if (targetChoice !== 'local') {
        const radio = env.doc.querySelectorAll('input[name="thinking-choice"]').find(r => r.value === targetChoice);
        assert.ok(radio);
        radio.click();
        await settle();
      }

      env.advanceTime(1000);
      const pollReq = env.nextPending();
      if (pollReq && pollReq.url === '/init/api/state') {
        pollReq.resolve({
          ...defaultState(),
          thinking: { choice: null, saved: false, capability: 'ok' },
          done: false,
          redirect: '/app/home',
          downloads: { speech: { state: 'downloading', bytes_done: 2, bytes_total: 10 }, thinking: { state: 'idle' } }
        });
        await settle();
      }

      assert.strictEqual(env.window.location.href, '/init');

      if (targetChoice !== 'local') {
        const radioAfter = env.doc.querySelectorAll('input[name="thinking-choice"]').find(r => r.value === targetChoice);
        assert.strictEqual(radioAfter.checked, true);
      }

      env.doc.getElementById('thinking-continue').click();
      await settle();

      const saveReq = env.nextPending();
      assert.ok(saveReq && saveReq.url === '/init/api/action');
      assert.strictEqual(JSON.parse(saveReq.opts.body).action, 'save_thinking');
      assert.strictEqual(JSON.parse(saveReq.opts.body).choice, targetChoice);

      saveReq.resolve({
        ...defaultState(),
        thinking: { choice: targetChoice, saved: true, capability: 'ok' }
      });
      await settle();

      const finReq = env.nextPending();
      assert.ok(finReq && finReq.url === '/init/api/action');
      assert.strictEqual(JSON.parse(finReq.opts.body).action, 'finalize');

      const expectedRedirect = `/app/redirect-${targetChoice}`;
      finReq.resolve({
        ...defaultState(),
        done: true,
        redirect: expectedRedirect
      });
      await settle();

      assert.strictEqual(env.window.location.href, expectedRedirect);
    }

    // Done: false leaves /init
    {
      const envDoneFalse = createPageEnvironment(markup, scriptCode);
      envDoneFalse.boot();
      await settle();
      envDoneFalse.nextPending().resolve({
        ...defaultState(),
        mark: { state: 'locked', proposal_id: 'L', render: makeMark() },
        thinking: { choice: 'later', saved: true }
      });
      await settle();
      const cap = envDoneFalse.nextPending();
      if (cap) { cap.resolve({ overall: 'ok', checks: [] }); await settle(); }

      envDoneFalse.doc.getElementById('thinking-continue').click();
      await settle();
      const finReq = envDoneFalse.nextPending();
      finReq.resolve({ ...defaultState(), done: false, redirect: '/app/should-not-nav' });
      await settle();
      assert.strictEqual(envDoneFalse.window.location.href, '/init');
    }
  }

  // CASE 6: Stub copy text checks and request payload hygiene
  {
    const env = createPageEnvironment(markup, scriptCode);
    env.boot();
    await settle();

    env.nextPending().resolve({
      ...defaultState(),
      mark: { state: 'locked', proposal_id: 'L', render: makeMark() },
      thinking: { choice: null, saved: false, capability: 'ok' },
      downloads: { thinking: { state: 'downloading', attempt_id: 't-1', bytes_done: 5, bytes_total: 10 }, speech: { state: 'idle' } }
    });
    await settle();
    const cap = env.nextPending();
    if (cap) { cap.resolve({ overall: 'ok', checks: [] }); await settle(); }

    env.doc.getElementById('thinking-change').click();

    // Check heading
    assert.strictEqual(env.doc.getElementById('setup-heading').textContent, stubCopy.heading);
    assert.strictEqual(env.doc.title, stubCopy.heading);

    // Permanence on proposed page
    {
      const envP = createPageEnvironment(markup, scriptCode);
      envP.boot();
      await settle();
      envP.nextPending().resolve({
        ...defaultState(),
        mark: { state: 'proposed', proposal_id: 'X', render: makeMark() }
      });
      await settle();
      assert.strictEqual(envP.doc.getElementById('mark-permanence').textContent, stubCopy.mark.permanence);
      assert.strictEqual(envP.doc.getElementById('mark-try-another').textContent, stubCopy.mark.try_another);
      assert.strictEqual(envP.doc.getElementById('mark-continue').textContent, stubCopy.mark.continue);
    }

    assert.strictEqual(env.doc.getElementById('thinking-title').textContent, stubCopy.thinking.title);
    assert.strictEqual(env.doc.getElementById('thinking-change').textContent, stubCopy.thinking.change);
    assert.strictEqual(env.doc.getElementById('thinking-continue').textContent, stubCopy.thinking.continue);
    assert.strictEqual(env.doc.getElementById('setup-footer').textContent, stubCopy.footer);
    assert.strictEqual(env.doc.getElementById('setup-help').hidden, false);
    assert.strictEqual(env.doc.getElementById('setup-help-link').href, stubCopy.help.href);

    assert.strictEqual(env.doc.getElementById('fits-journal-term').textContent, stubCopy.fits.journal_term);
    assert.strictEqual(env.doc.getElementById('fits-journal').textContent, stubCopy.fits.journal);
    assert.strictEqual(env.doc.getElementById('fits-app-term').textContent, stubCopy.fits.app_term);
    assert.strictEqual(env.doc.getElementById('fits-app').textContent, stubCopy.fits.app);
    assert.strictEqual(env.doc.getElementById('fits-thinking-term').textContent, stubCopy.fits.thinking_term);
    assert.strictEqual(env.doc.getElementById('fits-thinking').textContent, stubCopy.fits.thinking);
    assert.notStrictEqual(env.doc.getElementById('section-machine-card').textContent, stubCopy.welcome.how_it_fits[0]);

    const labels = env.doc.querySelectorAll('label.radio-option span').map(s => s.textContent);
    assert.ok(labels.includes(stubCopy.thinking.choices[0].label));
    assert.ok(labels.includes(stubCopy.thinking.choices[1].label));
    assert.ok(labels.includes(stubCopy.thinking.choices[2].label));
    assert.ok(labels.includes(stubCopy.thinking.later));

    const tRow = env.doc.getElementById('download-thinking');
    assert.ok(tRow.querySelector('.download-status').textContent.includes(stubCopy.downloads.progress));
    assert.strictEqual(env.doc.getElementById('download-thinking-cancel').textContent, stubCopy.downloads.cancel);
    assert.strictEqual(env.doc.getElementById('download-thinking-retry').textContent, stubCopy.downloads.retry);
    assert.strictEqual(env.doc.getElementById('download-speech-retry').textContent, stubCopy.downloads.retry);

    // Verify hygiene
    for (const req of env.allRequests) {
      assert.strictEqual(req.url.includes('/init/finalize'), false);
      assert.strictEqual(req.url.includes('/init/mark'), false);
      if (req.opts && req.opts.body) {
        const parsed = JSON.parse(req.opts.body);
        assert.strictEqual(parsed.name, undefined);
        assert.strictEqual(parsed.preferred, undefined);
        assert.strictEqual(parsed.retention_mode, undefined);
        assert.strictEqual(parsed.retention_days, undefined);
        assert.strictEqual(parsed.timezone, undefined);
      }
    }
  }

  // CASE 7: Downloads rendering, attempt rules, deadline abort
  {
    const env = createPageEnvironment(markup, scriptCode);
    env.boot();
    await settle();

    env.nextPending().resolve({
      ...defaultState(),
      mark: { state: 'locked', proposal_id: 'L', render: makeMark() },
      thinking: { choice: 'spp', saved: true },
      downloads: {
        thinking: { state: 'downloading', attempt_id: 'att-1', bytes_done: 10, bytes_total: 20 },
        speech: { state: 'downloading', attempt_id: 's-1', bytes_done: 5, bytes_total: null }
      }
    });
    await settle();
    const cap = env.nextPending();
    if (cap) { cap.resolve({ overall: 'ok', checks: [] }); await settle(); }

    const tStatus = env.doc.getElementById('download-thinking').querySelector('.download-status').textContent;
    assert.ok(tStatus.includes('10') && tStatus.includes('20'));

    const sStatus = env.doc.getElementById('download-speech').querySelector('.download-status').textContent;
    assert.ok(sStatus.includes('5'));
    assert.strictEqual(sStatus.includes(stubCopy.downloads.complete), false);

    // Boot with thinking saved: true and spp does not post save_thinking or start_thinking_download
    assert.strictEqual(env.allRequests.some(r => r.opts && r.opts.body && JSON.parse(r.opts.body).action === 'save_thinking'), false);
    assert.strictEqual(env.allRequests.some(r => r.opts && r.opts.body && JSON.parse(r.opts.body).action === 'start_thinking_download'), false);

    // Cancel posts displayed attempt_id
    env.doc.getElementById('download-thinking-cancel').click();
    await settle();
    const cancelReq = env.nextPending();
    assert.ok(cancelReq);
    assert.strictEqual(JSON.parse(cancelReq.opts.body).action, 'cancel_thinking_download');
    assert.strictEqual(JSON.parse(cancelReq.opts.body).attempt_id, 'att-1');
    cancelReq.resolve({
      ...defaultState(),
      downloads: { thinking: { state: 'cancelled', attempt_id: 'att-1' }, speech: { state: 'downloading', attempt_id: 's-1', bytes_done: 5, bytes_total: null } }
    });
    await settle();

    assert.ok(env.doc.getElementById('download-thinking').querySelector('.download-status').textContent.includes(stubCopy.downloads.cancelled));

    // Later downloading snapshot for att-1 does not unhide cancel
    env.advanceTime(1000);
    const pollSnap = env.nextPending();
    assert.ok(pollSnap);
    pollSnap.resolve({
      ...defaultState(),
      downloads: { thinking: { state: 'downloading', attempt_id: 'att-1', bytes_done: 15, bytes_total: 20 }, speech: { state: 'downloading', attempt_id: 's-1', bytes_done: 5, bytes_total: null } }
    });
    await settle();
    assert.strictEqual(env.doc.getElementById('download-thinking-cancel').hidden, true);

    // Speech error with speech_package_unavailable
    env.advanceTime(1000);
    const pollErr = env.nextPending();
    assert.ok(pollErr);
    pollErr.resolve({
      ...defaultState(),
      downloads: {
        thinking: { state: 'error', attempt_id: 'att-1' },
        speech: { state: 'error', error: { code: 'speech_package_unavailable', detail: 'stub-speech-detail' } }
      }
    });
    await settle();
    const sRow = env.doc.getElementById('download-speech');
    assert.strictEqual(sRow.querySelector('.download-status').textContent, 'stub-speech-detail');
    assert.strictEqual(env.doc.getElementById('download-speech-retry').hidden, true);
    assert.strictEqual(sRow.textContent.includes(stubCopy.downloads.error), false);
    assert.strictEqual(sRow.textContent.includes(stubCopy.downloads.speech), false);
    assert.strictEqual(env.doc.getElementById('download-thinking-retry').hidden, false);

    env.doc.getElementById('download-thinking-retry').click();
    await settle();
    const retryReq = env.nextPending();
    assert.ok(retryReq);
    assert.strictEqual(JSON.parse(retryReq.opts.body).action, 'start_thinking_download');
    retryReq.resolve({
      ...defaultState(),
      downloads: { thinking: { state: 'downloading', attempt_id: 'att-2', bytes_done: 0, bytes_total: 10 }, speech: { state: 'idle' } }
    });
    await settle();

    // Normal speech retry with package_unavailable
    env.advanceTime(1000);
    const pollSpeechErr = env.nextPending();
    assert.ok(pollSpeechErr);
    pollSpeechErr.resolve({
      ...defaultState(),
      downloads: {
        thinking: { state: 'idle' },
        speech: { state: 'error', error: { code: 'package_unavailable' } }
      }
    });
    await settle();
    assert.strictEqual(env.doc.getElementById('download-speech-retry').hidden, false);
    env.doc.getElementById('download-speech-retry').click();
    await settle();
    const speechRetryReq = env.nextPending();
    assert.ok(speechRetryReq);
    assert.strictEqual(JSON.parse(speechRetryReq.opts.body).action, 'retry_speech_download');
    speechRetryReq.resolve({
      ...defaultState(),
      downloads: { thinking: { state: 'idle' }, speech: { state: 'downloading' } }
    });
    await settle();

    // Equal bytes while downloading does not show complete
    env.advanceTime(1000);
    const pollEqual = env.nextPending();
    assert.ok(pollEqual);
    pollEqual.resolve({
      ...defaultState(),
      downloads: { thinking: { state: 'downloading', bytes_done: 10, bytes_total: 10 }, speech: { state: 'idle' } }
    });
    await settle();
    const statusText = env.doc.getElementById('download-thinking').querySelector('.download-status').textContent;
    assert.strictEqual(statusText.includes(stubCopy.downloads.complete), false);

    // Deadline abort: 8000ms advances while GET /init/api/state is hung in flight
    env.advanceTime(1000);
    const hungPoll = env.nextPending();
    assert.ok(hungPoll && hungPoll.url === '/init/api/state');
    env.advanceTime(8000);
    await settle();

    assert.ok(env.doc.getElementById('thinking-error').textContent.length > 0);

    // Advancing 1000ms issues another poll (timer did not die)
    env.advanceTime(1000);
    const nextPoll = env.nextPending();
    assert.ok(nextPoll && nextPoll.url === '/init/api/state');

    // While unresolved, advancing 1000ms does NOT issue a second concurrent poll
    env.advanceTime(1000);
    const pendingCount = env.pendingRequests.filter(r => r.isPending && r.url === '/init/api/state').length;
    assert.strictEqual(pendingCount, 1);

    // Complete state renders complete
    nextPoll.resolve({
      ...defaultState(),
      downloads: { thinking: { state: 'complete', bytes_done: 10, bytes_total: 10 }, speech: { state: 'idle' } }
    });
    await settle();
    const statusTextComplete = env.doc.getElementById('download-thinking').querySelector('.download-status').textContent;
    assert.ok(statusTextComplete.includes(stubCopy.downloads.complete));

    // With save_thinking unresolved and thinking downloading, cancel posts displayed attempt
    const envSaveCancel = createPageEnvironment(markup, scriptCode);
    envSaveCancel.boot();
    await settle();
    envSaveCancel.nextPending().resolve({
      ...defaultState(),
      mark: { state: 'locked', proposal_id: 'L', render: makeMark() },
      thinking: { choice: null, saved: false, capability: 'ok' },
      downloads: { thinking: { state: 'downloading', attempt_id: 'att-save-cancel', bytes_done: 1, bytes_total: 10 }, speech: { state: 'idle' } }
    });
    await settle();
    const capSC = envSaveCancel.nextPending();
    if (capSC) { capSC.resolve({ overall: 'ok', checks: [] }); await settle(); }

    envSaveCancel.doc.getElementById('thinking-continue').click();
    await settle();
    const saveReqInFlight = envSaveCancel.nextPending();
    assert.ok(saveReqInFlight && JSON.parse(saveReqInFlight.opts.body).action === 'save_thinking');

    const cancelControl = envSaveCancel.doc.getElementById('download-thinking-cancel');
    assert.strictEqual(cancelControl.disabled, false);
    cancelControl.click();
    await settle();

    const cancelReqWhileSave = envSaveCancel.pendingRequests.find(r => r.isPending && JSON.parse(r.opts.body).action === 'cancel_thinking_download');
    assert.ok(cancelReqWhileSave);
    assert.strictEqual(JSON.parse(cancelReqWhileSave.opts.body).attempt_id, 'att-save-cancel');

    // Stale poll attempt in flight before B does not adopt and cancel posts displayed attempt
    {
      const envForeign = createPageEnvironment(markup, scriptCode);
      envForeign.boot();
      await settle();

      envForeign.nextPending().resolve({
        ...defaultState(),
        mark: { state: 'locked', proposal_id: 'L', render: makeMark() },
        downloads: {
          thinking: { state: 'downloading', attempt_id: 'attempt-a', bytes_done: 1, bytes_total: 9 },
          speech: { state: 'idle' }
        }
      });
      await settle();

      const capF = envForeign.nextPending();
      if (capF) { capF.resolve({ overall: 'ok', checks: [] }); await settle(); }

      envForeign.advanceTime(1000);
      const pollStale = envForeign.nextPending('/init/api/state');
      assert.ok(pollStale);

      envForeign.doc.getElementById('download-thinking-cancel').click();
      await settle();
      const cancelReq = envForeign.nextPending('/init/api/action');
      cancelReq.resolve({
        ...defaultState(),
        downloads: {
          thinking: { state: 'cancelled', attempt_id: 'attempt-a' },
          speech: { state: 'idle' }
        }
      });
      await settle();

      envForeign.doc.getElementById('download-thinking-retry').click();
      await settle();
      const retryReq = envForeign.nextPending('/init/api/action');
      retryReq.resolve({
        ...defaultState(),
        downloads: {
          thinking: { state: 'downloading', attempt_id: 'attempt-b', bytes_done: 3, bytes_total: 8 },
          speech: { state: 'idle' }
        }
      });
      await settle();

      const tStatusF = envForeign.doc.getElementById('download-thinking').querySelector('.download-status').textContent;
      assert.ok(tStatusF.includes('3') && tStatusF.includes('8'));

      pollStale.resolve({
        ...defaultState(),
        downloads: {
          thinking: { state: 'downloading', attempt_id: 'attempt-a', bytes_done: 1, bytes_total: 9 },
          speech: { state: 'idle' }
        }
      });
      await settle();

      const tStatusF2 = envForeign.doc.getElementById('download-thinking').querySelector('.download-status').textContent;
      assert.ok(tStatusF2.includes('3') && tStatusF2.includes('8'));
      assert.strictEqual(tStatusF2.includes('9'), false);

      envForeign.doc.getElementById('download-thinking-cancel').click();
      await settle();

      const cancelReqF = envForeign.nextPending();
      assert.ok(cancelReqF && cancelReqF.url === '/init/api/action');
      const cancelPayload = JSON.parse(cancelReqF.opts.body);
      assert.strictEqual(cancelPayload.action, 'cancel_thinking_download');
      assert.strictEqual(cancelPayload.attempt_id, 'attempt-b');
    }
  }

  // CASE 8: Double-click thinking continue, finalize in flight, boot with saved local error/cancelled, save_thinking rejection
  {
    const env = createPageEnvironment(markup, scriptCode);
    env.boot();
    await settle();
    env.nextPending().resolve({
      ...defaultState(),
      mark: { state: 'locked', proposal_id: 'L', render: makeMark() },
      thinking: { choice: 'local', saved: true }
    });
    await settle();
    const cap = env.nextPending();
    if (cap) { cap.resolve({ overall: 'ok', checks: [] }); await settle(); }

    const tContinue = env.doc.getElementById('thinking-continue');
    tContinue.click();
    tContinue.click();
    await settle();

    const finReqs = env.allRequests.filter(r => r.opts && r.opts.body && JSON.parse(r.opts.body).action === 'finalize');
    assert.strictEqual(finReqs.length, 1);

    // Boot with saved local, error/cancelled: load posts neither save_thinking nor start_thinking_download
    const envErr = createPageEnvironment(markup, scriptCode);
    envErr.boot();
    await settle();
    envErr.nextPending().resolve({
      ...defaultState(),
      mark: { state: 'locked', proposal_id: 'L', render: makeMark() },
      thinking: { choice: 'local', saved: true },
      downloads: { thinking: { state: 'error', attempt_id: 'att-err' }, speech: { state: 'idle' } }
    });
    await settle();
    const capErr = envErr.nextPending();
    if (capErr) { capErr.resolve({ overall: 'ok', checks: [] }); await settle(); }

    assert.strictEqual(envErr.allRequests.some(r => r.opts && r.opts.body && JSON.parse(r.opts.body).action === 'save_thinking'), false);
    assert.strictEqual(envErr.allRequests.some(r => r.opts && r.opts.body && JSON.parse(r.opts.body).action === 'start_thinking_download'), false);

    envErr.doc.getElementById('thinking-continue').click();
    await settle();
    const finErr = envErr.nextPending();
    assert.ok(finErr && JSON.parse(finErr.opts.body).action === 'finalize');
    finErr.resolve({ ...defaultState(), done: true, redirect: '/app/home-done' });
    await settle();
    assert.strictEqual(envErr.window.location.href, '/app/home-done');

    // Save_thinking rejection stays on thinking
    const envRej = createPageEnvironment(markup, scriptCode);
    envRej.boot();
    await settle();
    envRej.nextPending().resolve({
      ...defaultState(),
      mark: { state: 'locked', proposal_id: 'L', render: makeMark() },
      thinking: { choice: null, saved: false, capability: 'ok' }
    });
    await settle();
    const capRej = envRej.nextPending();
    if (capRej) { capRej.resolve({ overall: 'ok', checks: [] }); await settle(); }

    envRej.doc.getElementById('thinking-continue').click();
    await settle();
    const saveRej = envRej.nextPending();
    saveRej.reject({ rawDetail: 'err-save-raw' });
    await settle();

    assert.strictEqual(envRej.doc.getElementById('setup-thinking').hidden, false);
    assert.strictEqual(envRej.allRequests.some(r => r.opts && r.opts.body && JSON.parse(r.opts.body).action === 'finalize'), false);
  }

  // CASE 9: Thrown commit error focus and alert role, Enter on radio plus click in-flight guard
  {
    // Thrown commit: document.activeElement is #mark-error, role alert
    const envCommit = createPageEnvironment(markup, scriptCode);
    envCommit.boot();
    await settle();
    envCommit.nextPending().resolve({
      ...defaultState(),
      mark: { state: 'proposed', proposal_id: 'P_err', render: makeMark() }
    });
    await settle();

    envCommit.doc.getElementById('mark-continue').click();
    await settle();
    const commitReq = envCommit.nextPending('/init/api/action');
    commitReq.reject({ rawDetail: 'err-commit-fail' });
    await settle();

    const markErr = envCommit.doc.getElementById('mark-error');
    assert.strictEqual(envCommit.doc.activeElement, markErr);
    assert.strictEqual(markErr.getAttribute('role'), 'alert');

    // On thinking, select byo, keydown Enter on that radio, and click continue before save resolves. Exactly one save_thinking with byo.
    const envThink = createPageEnvironment(markup, scriptCode);
    envThink.boot();
    await settle();
    envThink.nextPending().resolve({
      ...defaultState(),
      mark: { state: 'locked', proposal_id: 'L', render: makeMark() },
      thinking: { choice: null, saved: false, capability: 'ok' }
    });
    await settle();
    const cap = envThink.nextPending();
    if (cap) { cap.resolve({ overall: 'ok', checks: [] }); await settle(); }

    envThink.doc.getElementById('thinking-change').click();
    await settle();

    const byoRadio = envThink.doc.querySelectorAll('input[name="thinking-choice"]').find(r => r.value === 'byo');
    assert.ok(byoRadio);
    byoRadio.click();
    await settle();

    // keydown Enter on that radio
    byoRadio.keydown('Enter');
    // also click continue before save resolves
    envThink.doc.getElementById('thinking-continue').click();
    await settle();

    const saveByoCalls = envThink.allRequests.filter(r => r.opts && r.opts.body && JSON.parse(r.opts.body).action === 'save_thinking');
    assert.strictEqual(saveByoCalls.length, 1);
    assert.strictEqual(JSON.parse(saveByoCalls[0].opts.body).choice, 'byo');
  }

  // CASE 10: Admitted job discovery with idle and complete boot (Finding 2)
  {
    // Locked mark, capability ok, thinking download idle. Click thinking continue, hold save_thinking.
    const envIdle = createPageEnvironment(markup, scriptCode);
    envIdle.boot();
    await settle();
    envIdle.nextPending().resolve({
      ...defaultState(),
      mark: { state: 'locked', proposal_id: 'L', render: makeMark() },
      thinking: { choice: null, saved: false, capability: 'ok' },
      downloads: { thinking: { state: 'idle' }, speech: { state: 'idle' } }
    });
    await settle();
    const cap1 = envIdle.nextPending('/init/api/local-capability');
    if (cap1) { cap1.resolve({ overall: 'ok', checks: [] }); await settle(); }

    envIdle.doc.getElementById('thinking-continue').click();
    await settle();
    const saveReq = envIdle.nextPending('/init/api/action');
    assert.ok(saveReq && JSON.parse(saveReq.opts.body).action === 'save_thinking');

    // Advance 1000ms. Resolve that poll as downloading attempt-a bytes 4/40. Status includes 4 and 40.
    envIdle.advanceTime(1000);
    const poll1 = envIdle.nextPending('/init/api/state');
    assert.ok(poll1);
    poll1.resolve({
      ...defaultState(),
      downloads: {
        thinking: { state: 'downloading', attempt_id: 'attempt-a', bytes_done: 4, bytes_total: 40 },
        speech: { state: 'idle' }
      }
    });
    await settle();

    const tStatus1 = envIdle.doc.getElementById('download-thinking').querySelector('.download-status').textContent;
    assert.ok(tStatus1.includes('4') && tStatus1.includes('40'));

    // Cancel is visible and posts attempt-a
    const cancelBtn1 = envIdle.doc.getElementById('download-thinking-cancel');
    assert.strictEqual(cancelBtn1.hidden, false);
    cancelBtn1.click();
    await settle();

    const cancelReq1 = envIdle.pendingRequests.find(r => r.isPending && r.opts && r.opts.body && JSON.parse(r.opts.body).action === 'cancel_thinking_download');
    assert.ok(cancelReq1 && JSON.parse(cancelReq1.opts.body).action === 'cancel_thinking_download');
    assert.strictEqual(JSON.parse(cancelReq1.opts.body).attempt_id, 'attempt-a');

    // Leave save unresolved and assert no finalize yet
    assert.strictEqual(envIdle.allRequests.some(r => r.opts && r.opts.body && JSON.parse(r.opts.body).action === 'finalize'), false);

    saveReq.resolve({
      ...defaultState(),
      thinking: { choice: 'local', saved: true },
      downloads: { thinking: { state: 'idle' }, speech: { state: 'idle' } }
    });
    await settle();

    const tStatus1AfterSave = envIdle.doc.getElementById('download-thinking').querySelector('.download-status').textContent;
    assert.ok(tStatus1AfterSave.includes('4') && tStatus1AfterSave.includes('40'));

    // Repeat the discovery once with the boot download complete instead of idle
    const envComp = createPageEnvironment(markup, scriptCode);
    envComp.boot();
    await settle();
    envComp.nextPending().resolve({
      ...defaultState(),
      mark: { state: 'locked', proposal_id: 'L', render: makeMark() },
      thinking: { choice: null, saved: false, capability: 'ok' },
      downloads: { thinking: { state: 'complete', bytes_done: 10, bytes_total: 10 }, speech: { state: 'idle' } }
    });
    await settle();
    const cap2 = envComp.nextPending('/init/api/local-capability');
    if (cap2) { cap2.resolve({ overall: 'ok', checks: [] }); await settle(); }

    envComp.doc.getElementById('thinking-continue').click();
    await settle();
    const saveReq2 = envComp.nextPending('/init/api/action');
    assert.ok(saveReq2 && JSON.parse(saveReq2.opts.body).action === 'save_thinking');

    envComp.advanceTime(1000);
    const poll2 = envComp.nextPending('/init/api/state');
    assert.ok(poll2);
    poll2.resolve({
      ...defaultState(),
      downloads: {
        thinking: { state: 'downloading', attempt_id: 'attempt-a', bytes_done: 4, bytes_total: 40 },
        speech: { state: 'idle' }
      }
    });
    await settle();

    const tStatus2 = envComp.doc.getElementById('download-thinking').querySelector('.download-status').textContent;
    assert.ok(tStatus2.includes('4') && tStatus2.includes('40'));
    const cancelBtn2 = envComp.doc.getElementById('download-thinking-cancel');
    assert.strictEqual(cancelBtn2.hidden, false);
    cancelBtn2.click();
    await settle();

    const cancelReq2 = envComp.pendingRequests.find(r => r.isPending && r.opts && r.opts.body && JSON.parse(r.opts.body).action === 'cancel_thinking_download');
    assert.ok(cancelReq2 && JSON.parse(cancelReq2.opts.body).action === 'cancel_thinking_download');
    assert.strictEqual(JSON.parse(cancelReq2.opts.body).attempt_id, 'attempt-a');
    assert.strictEqual(envComp.allRequests.some(r => r.opts && r.opts.body && JSON.parse(r.opts.body).action === 'finalize'), false);

    saveReq2.resolve({
      ...defaultState(),
      thinking: { choice: 'local', saved: true },
      downloads: { thinking: { state: 'idle' }, speech: { state: 'idle' } }
    });
    await settle();

    const tStatus2AfterSave = envComp.doc.getElementById('download-thinking').querySelector('.download-status').textContent;
    assert.ok(tStatus2AfterSave.includes('4') && tStatus2AfterSave.includes('40'));
  }

  // CASE 11: Cancelled retry, pre-retry poll isolation, attempt-b and attempt-c (Finding 6 & 10)
  {
    // Page showing attempt-a downloading.
    const env = createPageEnvironment(markup, scriptCode);
    env.boot();
    await settle();
    env.nextPending().resolve({
      ...defaultState(),
      mark: { state: 'locked', proposal_id: 'L', render: makeMark() },
      thinking: { choice: 'local', saved: true },
      downloads: {
        thinking: { state: 'downloading', attempt_id: 'attempt-a', bytes_done: 1, bytes_total: 10 },
        speech: { state: 'idle' }
      }
    });
    await settle();
    const cap = env.nextPending('/init/api/local-capability');
    if (cap) { cap.resolve({ overall: 'ok', checks: [] }); await settle(); }

    // Advance 1000ms so a state poll is issued while attempt-a is downloading (before retry)
    env.advanceTime(1000);
    const preRetryPoll = env.nextPending('/init/api/state');
    assert.ok(preRetryPoll);

    // Cancel, resolve cancelled
    env.doc.getElementById('download-thinking-cancel').click();
    await settle();
    const cancelReq = env.pendingRequests.find(r => r.isPending && r.opts && r.opts.body && JSON.parse(r.opts.body).action === 'cancel_thinking_download');
    assert.ok(cancelReq && JSON.parse(cancelReq.opts.body).action === 'cancel_thinking_download');
    assert.strictEqual(JSON.parse(cancelReq.opts.body).attempt_id, 'attempt-a');
    cancelReq.resolve({
      ...defaultState(),
      downloads: {
        thinking: { state: 'cancelled', attempt_id: 'attempt-a' },
        speech: { state: 'idle' }
      }
    });
    await settle();

    // Retry is visible and was not requested on load
    const retryBtn = env.doc.getElementById('download-thinking-retry');
    assert.strictEqual(retryBtn.hidden, false);
    assert.strictEqual(env.allRequests.some(r => r.opts && r.opts.body && JSON.parse(r.opts.body).action === 'start_thinking_download'), false);

    // Click retry, hold start_thinking_download
    retryBtn.click();
    await settle();
    const retryReq = env.pendingRequests.find(r => r.isPending && r.opts && r.opts.body && JSON.parse(r.opts.body).action === 'start_thinking_download');
    assert.ok(retryReq && JSON.parse(retryReq.opts.body).action === 'start_thinking_download');

    // Resolve the poll issued before that retry as A downloading again: row stays cancelled, cancel stays hidden
    preRetryPoll.resolve({
      ...defaultState(),
      downloads: {
        thinking: { state: 'downloading', attempt_id: 'attempt-a', bytes_done: 5, bytes_total: 10 },
        speech: { state: 'idle' }
      }
    });
    await settle();

    assert.ok(env.doc.getElementById('download-thinking').querySelector('.download-status').textContent.includes(stubCopy.downloads.cancelled));
    assert.strictEqual(env.doc.getElementById('download-thinking-cancel').hidden, true);

    // Resolve the retry as attempt-b 2/7. Status includes 2 and 7.
    retryReq.resolve({
      ...defaultState(),
      downloads: {
        thinking: { state: 'downloading', attempt_id: 'attempt-b', bytes_done: 2, bytes_total: 7 },
        speech: { state: 'idle' }
      }
    });
    await settle();

    const statusB = env.doc.getElementById('download-thinking').querySelector('.download-status').textContent;
    assert.ok(statusB.includes('2') && statusB.includes('7'));

    // A later body for A does not remove 2 or 7
    env.advanceTime(1000);
    const delayedPollA = env.nextPending('/init/api/state');
    assert.ok(delayedPollA);
    delayedPollA.resolve({
      ...defaultState(),
      downloads: {
        thinking: { state: 'downloading', attempt_id: 'attempt-a', bytes_done: 9, bytes_total: 10 },
        speech: { state: 'idle' }
      }
    });
    await settle();
    const statusBAfter = env.doc.getElementById('download-thinking').querySelector('.download-status').textContent;
    assert.ok(statusBAfter.includes('2') && statusBAfter.includes('7'));

    // A newer poll attempt-c 6/11 shows 6 and 11
    env.advanceTime(1000);
    const pollC = env.nextPending('/init/api/state');
    assert.ok(pollC);
    pollC.resolve({
      ...defaultState(),
      downloads: {
        thinking: { state: 'downloading', attempt_id: 'attempt-c', bytes_done: 6, bytes_total: 11 },
        speech: { state: 'idle' }
      }
    });
    await settle();

    const statusC = env.doc.getElementById('download-thinking').querySelector('.download-status').textContent;
    assert.ok(statusC.includes('6') && statusC.includes('11'));

    // A later stale A body does not restore A's bytes
    env.advanceTime(1000);
    const pollStaleA = env.nextPending('/init/api/state');
    assert.ok(pollStaleA);
    pollStaleA.resolve({
      ...defaultState(),
      downloads: {
        thinking: { state: 'downloading', attempt_id: 'attempt-a', bytes_done: 10, bytes_total: 10 },
        speech: { state: 'idle' }
      }
    });
    await settle();
    const statusCAfter = env.doc.getElementById('download-thinking').querySelector('.download-status').textContent;
    assert.ok(statusCAfter.includes('6') && statusCAfter.includes('11'));

    // Cancel posts attempt-c
    env.doc.getElementById('download-thinking-cancel').click();
    await settle();
    const cancelReqC = env.nextPending('/init/api/action');
    assert.ok(cancelReqC && JSON.parse(cancelReqC.opts.body).action === 'cancel_thinking_download');
    assert.strictEqual(JSON.parse(cancelReqC.opts.body).attempt_id, 'attempt-c');
  }

  // Malformed locked snapshots must leave the mark decision recoverable.
  for (const corrupt of [r => r.words = [null, 'beta'], r => r.words = [' ', 'beta'],
      r => r.icon1.svg = {}, r => r.icon1.svg = '<garbage/>', r => r.icon1.color.hex = 'invalid']) {
    const env = createPageEnvironment(markup, scriptCode);
    env.boot();
    const render = makeMark();
    corrupt(render);
    env.nextPending('/init/api/state').resolve({...defaultState(), mark: {state: 'locked', proposal_id: 'bad', render}});
    await settle();
    assert.strictEqual(env.doc.getElementById('setup-thinking').hidden, true);
    assert.strictEqual(env.doc.getElementById('mark-continue').disabled, true);
    assert.strictEqual(env.doc.getElementById('setup-retry').hidden, false);
    assert.strictEqual(env.doc.getElementById('mark-error').textContent, stubCopy.mark.error);
    assert.strictEqual(env.doc.getElementById('mark-try-another').hidden, true);
    const unavailableCard = env.doc.getElementById('journal-mark-display').querySelector('.mark-card');
    assert.ok(unavailableCard, 'a locked mark that cannot be drawn still fills the mark slot');
    assert.ok(unavailableCard.getAttribute('aria-label'));
  }

  // Rejecting cancel keeps the real active attempt visible and cancellable.
  {
    const env = createPageEnvironment(markup, scriptCode);
    env.boot();
    const state = {...defaultState(), mark: {state:'locked',proposal_id:'mark',render:makeMark()},
      downloads:{thinking:{state:'downloading',attempt_id:'cancel-rejected',bytes_done:2,bytes_total:11},speech:{state:'idle'}}};
    env.nextPending('/init/api/state').resolve(state);
    await settle();
    const cancel = env.doc.getElementById('download-thinking-cancel');
    cancel.click();
    await settle();
    env.nextPending('/init/api/action').reject(new Error('cancel refused'));
    await settle();
    env.advanceTime(1000);
    env.nextPending('/init/api/state').resolve({...state,downloads:{...state.downloads,
      thinking:{...state.downloads.thinking,bytes_done:8}}});
    await settle();
    assert.strictEqual(cancel.hidden,false);
    assert.strictEqual(cancel.disabled,false);
    assert.ok(env.doc.getElementById('download-thinking').querySelector('.download-status').textContent.includes('8 B / 11 B'));
    const bar = env.doc.getElementById('download-thinking').querySelector('.download-bar');
    assert.strictEqual(bar.hidden, false);
    assert.strictEqual(bar.value, 8);
    assert.strictEqual(bar.max, 11);
  }

  // A read returning idle during admission cannot obsolete its eventual action response.
  {
    const env = createPageEnvironment(markup, scriptCode);
    env.boot();
    const initial = {...defaultState(), mark:{state:'locked',proposal_id:'mark',render:makeMark()}};
    env.nextPending('/init/api/state').resolve(initial);
    await settle();
    env.doc.getElementById('thinking-continue').click();
    await settle();
    const save = env.nextPending('/init/api/action');
    assert.strictEqual(JSON.parse(save.opts.body).action,'save_thinking');
    env.advanceTime(1000);
    env.nextPending('/init/api/state').resolve(initial);
    await settle();
    save.resolve({...initial,thinking:{...initial.thinking,saved:true,choice:'local'},
      downloads:{thinking:{state:'downloading',attempt_id:'eventual-admission',bytes_done:3,bytes_total:11},speech:{state:'idle'}}});
    await settle();
    env.nextPending('/init/api/action').reject(new Error('finalize refused'));
    await settle();
    env.advanceTime(1000);
    const reconciliation = env.nextPending('/init/api/state');
    assert.ok(reconciliation);
    reconciliation.resolve({...initial,downloads:{thinking:{state:'downloading',attempt_id:'eventual-admission',bytes_done:3,bytes_total:11},speech:{state:'idle'}}});
    await settle();
    assert.strictEqual(env.doc.getElementById('download-thinking').hidden,false);
    assert.ok(env.doc.getElementById('download-thinking').querySelector('.download-status').textContent.includes('3 B / 11 B'));
    assert.strictEqual(env.doc.getElementById('download-thinking-cancel').hidden,false);
  }

  // Completed setup resumes at the authoritative landing route.
  {
    const env = createPageEnvironment(markup, scriptCode);
    env.boot();
    env.nextPending('/init/api/state').resolve({...defaultState(),done:true,redirect:'/app/home'});
    await settle();
    assert.strictEqual(env.window.location.href,'/app/home');
    assert.strictEqual(env.allRequests.filter(r => r.url === '/init/api/action').length,0);
  }
  {
    const env = createPageEnvironment(markup, scriptCode);
    env.boot();
    env.nextPending('/init/api/state').resolve({...defaultState(),mark:{state:'proposed',proposal_id:'mark',render:makeMark()}});
    await settle();
    assert.strictEqual(env.doc.getElementById('welcome-beats').children.length,stubCopy.welcome.how_it_fits.length);
    stubCopy.welcome.how_it_fits.forEach((beat,i) => assert.strictEqual(env.doc.getElementById('welcome-beats').children[i].textContent,beat));
  }
  // A delayed retry B cannot retire another client's C, even if B was never displayed.
  for (const task of ['thinking', 'speech']) {
    const env = createPageEnvironment(markup, scriptCode);
    env.boot();
    const initial = {...defaultState(),mark:{state:'locked',proposal_id:'mark',render:makeMark()},
      thinking:{saved:true,choice:'local',capability:'ok'},
      downloads:{thinking:{state:'downloading',attempt_id:'other-t',bytes_done:1,bytes_total:20},
        speech:{state:'downloading',attempt_id:'other-s',bytes_done:1,bytes_total:20}}};
    initial.downloads[task] = {state:'error',attempt_id:'a',error:{code:'failed'}};
    env.nextPending('/init/api/state').resolve(initial);
    await settle();
    env.doc.getElementById(`download-${task}-retry`).click();
    await settle();
    const retry = env.nextPending('/init/api/action');
    env.advanceTime(1000);
    const current = {...initial,downloads:{...initial.downloads,
      [task]:{state:'downloading',attempt_id:'c',bytes_done:8,bytes_total:20}}};
    env.nextPending('/init/api/state').resolve(current);
    await settle();
    retry.resolve({...initial,downloads:{...initial.downloads,
      [task]:{state:'downloading',attempt_id:'b',bytes_done:2,bytes_total:20}}});
    await settle();
    assert.ok(env.doc.getElementById(`download-${task}`).querySelector('.download-status').textContent.includes('8 B / 20 B'));
    env.advanceTime(1000);
    const fresh = env.nextPending('/init/api/state');
    assert.ok(fresh);
    fresh.resolve({...current,downloads:{...current.downloads,
      [task]:{...current.downloads[task],bytes_done:12}}});
    await settle();
    assert.ok(env.doc.getElementById(`download-${task}`).querySelector('.download-status').textContent.includes('12 B / 20 B'));
    if (task === 'thinking') {
      env.doc.getElementById('download-thinking-cancel').click();
      await settle();
      assert.strictEqual(JSON.parse(env.nextPending('/init/api/action').opts.body).attempt_id,'c');
    }
  }
  // An edited owner draft survives admission, while its side-effect download stays visible.
  {
    const env = createPageEnvironment(markup, scriptCode);
    env.boot();
    const initial = {...defaultState(),mark:{state:'locked',proposal_id:'mark',render:makeMark()}};
    env.nextPending('/init/api/state').resolve(initial);
    await settle();
    env.doc.getElementById('thinking-continue').click();
    await settle();
    const save = env.nextPending('/init/api/action');
    env.doc.getElementById('thinking-change').click();
    env.doc.querySelectorAll('input[name="thinking-choice"]').find(r => r.value === 'byo').click();
    save.resolve({...initial,thinking:{saved:true,choice:'local',capability:'ok'},
      downloads:{thinking:{state:'downloading',attempt_id:'admitted-before-edit',bytes_done:4,bytes_total:11},speech:{state:'idle'}}});
    await settle();
    assert.strictEqual(env.doc.querySelectorAll('input[name="thinking-choice"]').find(r => r.checked).value,'byo');
    assert.strictEqual(env.doc.getElementById('download-thinking').hidden,false);
    assert.ok(env.doc.getElementById('download-thinking').querySelector('.download-status').textContent.includes('4 B / 11 B'));
    assert.strictEqual(env.allRequests.filter(r => r.opts.body && JSON.parse(r.opts.body).action === 'finalize').length,0);
    env.doc.getElementById('download-thinking-cancel').click();
    await settle();
    assert.strictEqual(JSON.parse(env.nextPending('/init/api/action').opts.body).attempt_id,'admitted-before-edit');
  }
  // Speech admission timeout is uncertain; refresh can discover the still-running journal job.
  {
    const env = createPageEnvironment(markup, scriptCode);
    env.boot();
    const initial = {...defaultState(),mark:{state:'locked',proposal_id:'mark',render:makeMark()},
      downloads:{thinking:{state:'idle'},speech:{state:'error',attempt_id:'old',error:{code:'failed'}}}};
    env.nextPending('/init/api/state').resolve(initial);
    await settle();
    env.doc.getElementById('download-speech-retry').click();
    await settle();
    env.nextPending('/init/api/action').reject({reasonCode:'speech_admission_pending',rawDetail:'pending'});
    await settle();
    env.advanceTime(1000);
    const fresh = env.nextPending('/init/api/state');
    assert.ok(fresh);
    fresh.resolve({...initial,downloads:{thinking:{state:'idle'},speech:{state:'downloading',attempt_id:'eventual-speech',bytes_done:6,bytes_total:11}}});
    await settle();
    assert.ok(env.doc.getElementById('download-speech').querySelector('.download-status').textContent.includes('6 B / 11 B'));
    assert.strictEqual(env.doc.getElementById('download-speech-retry').hidden,true);
  }
  // Proposal mutation exclusion must not hold the independent download read guard.
  {
    const env = createPageEnvironment(markup, scriptCode);
    env.boot();
    env.nextPending('/init/api/state').resolve({...defaultState(),
      downloads:{thinking:{state:'idle'},speech:{state:'downloading',attempt_id:'speech',bytes_done:1,bytes_total:11}}});
    await settle();
    const proposal = env.nextPending('/init/api/action');
    assert.strictEqual(JSON.parse(proposal.opts.body).action,'regenerate_mark');
    env.advanceTime(1000);
    const progress = env.nextPending('/init/api/state');
    assert.ok(progress);
    progress.resolve({...defaultState(),downloads:{thinking:{state:'idle'},speech:{state:'downloading',attempt_id:'speech',bytes_done:7,bytes_total:11}}});
    await settle();
    assert.ok(env.doc.getElementById('download-speech').querySelector('.download-status').textContent.includes('7 B / 11 B'));
    assert.strictEqual(proposal.isPending,true);
  }
  // Every glyph the journal can propose must remain usable with strict render validation.
  for (const svg of Object.values(glyphs)) {
    const env = createPageEnvironment(markup, scriptCode);
    env.boot();
    const render = makeMark();
    render.icon1.svg = svg;
    env.nextPending('/init/api/state').resolve({...defaultState(),mark:{state:'proposed',proposal_id:'catalogue',render}});
    await settle();
    assert.strictEqual(env.doc.getElementById('mark-continue').disabled,false);
  }
  // The first journal-owned speech job can be admitted after the initial idle read.
  {
    const env = createPageEnvironment(markup, scriptCode);
    env.boot();
    const initial = {...defaultState(),mark:{state:'proposed',proposal_id:'mark',render:makeMark()}};
    env.nextPending('/init/api/state').resolve(initial);
    await settle();
    env.advanceTime(1000);
    const admitted = env.nextPending('/init/api/state');
    assert.ok(admitted);
    admitted.resolve({...initial,downloads:{thinking:{state:'idle'},speech:{state:'downloading',attempt_id:'automatic-speech',bytes_done:8,bytes_total:11}}});
    await settle();
    assert.strictEqual(env.doc.getElementById('download-speech').hidden,false);
    assert.ok(env.doc.getElementById('download-speech').querySelector('.download-status').textContent.includes('8 B / 11 B'));
    assert.strictEqual(env.doc.getElementById('setup-mark').hidden,false);
  }
  // Mark mutations preserve newer job observations rather than replacing downloads wholesale.
  for (const action of ['regenerate_mark','commit_mark']) {
    const env = createPageEnvironment(markup, scriptCode);
    env.boot();
    const initial = {...defaultState(),mark:{state:'proposed',proposal_id:'x',render:makeMark()},
      downloads:{thinking:{state:'downloading',attempt_id:'a',bytes_done:1,bytes_total:20},speech:{state:'complete'}}};
    env.nextPending('/init/api/state').resolve(initial);
    await settle();
    env.doc.getElementById(action === 'regenerate_mark' ? 'mark-try-another' : 'mark-continue').click();
    await settle();
    const mutation = env.nextPending('/init/api/action');
    assert.strictEqual(JSON.parse(mutation.opts.body).action,action);
    env.advanceTime(1000);
    const current = {...initial,downloads:{...initial.downloads,thinking:{state:'downloading',attempt_id:'c',bytes_done:8,bytes_total:20}}};
    env.nextPending('/init/api/state').resolve(current);
    await settle();
    mutation.resolve({...initial,mark:{state:action === 'commit_mark' ? 'locked' : 'proposed',proposal_id:action === 'commit_mark' ? 'x' : 'y',render:makeMark()},
      downloads:{...initial.downloads,thinking:{state:'downloading',attempt_id:'b',bytes_done:2,bytes_total:20}}});
    await settle();
    assert.ok(env.doc.getElementById('download-thinking').querySelector('.download-status').textContent.includes('8 B / 20 B'));
    env.advanceTime(1000);
    env.nextPending('/init/api/state').resolve({...current,downloads:{...current.downloads,thinking:{...current.downloads.thinking,bytes_done:12}}});
    await settle();
    assert.ok(env.doc.getElementById('download-thinking').querySelector('.download-status').textContent.includes('12 B / 20 B'));
    env.doc.getElementById('download-thinking-cancel').click();
    await settle();
    assert.strictEqual(JSON.parse(env.nextPending('/init/api/action').opts.body).attempt_id,'c');
  }
  // The conflict explanation stays visible after a refreshed proposal is offered for explicit Continue.
  {
    const env = createPageEnvironment(markup, scriptCode);
    env.boot();
    env.nextPending('/init/api/state').resolve({...defaultState(),mark:{state:'proposed',proposal_id:'x',render:makeMark()}});
    await settle();
    env.doc.getElementById('mark-continue').click();
    await settle();
    env.nextPending('/init/api/action').reject({reasonCode:'proposal_conflict',rawDetail:'review the changed mark'});
    await settle();
    env.nextPending('/init/api/state').resolve({...defaultState(),mark:{state:'proposed',proposal_id:'y',render:makeMark(['gamma','delta'])}});
    await settle();
    assert.strictEqual(env.doc.getElementById('mark-error').hidden,false);
    assert.strictEqual(env.doc.getElementById('mark-error').textContent,'review the changed mark');
    assert.strictEqual(env.doc.getElementById('mark-continue').disabled,false);
    assert.strictEqual(env.doc.getElementById('setup-thinking').hidden,true);
    assert.strictEqual(env.allRequests.filter(r => r.opts.body && JSON.parse(r.opts.body).action === 'commit_mark').length,1);
  }
  // Initial offer preparation owns the same exclusion boundary as later mark mutations.
  {
    const env = createPageEnvironment(markup, scriptCode);
    env.boot();
    assert.strictEqual(env.doc.getElementById('mark-try-another').disabled,true);
    env.doc.getElementById('mark-try-another').click();
    await settle();
    assert.strictEqual(env.allRequests.filter(r => r.url === '/init/api/action').length,0);
    env.nextPending('/init/api/state').resolve(defaultState());
    await settle();
    assert.strictEqual(env.allRequests.filter(r => r.url === '/init/api/action').length,1);
    env.doc.getElementById('mark-try-another').click();
    await settle();
    assert.strictEqual(env.allRequests.filter(r => r.url === '/init/api/action').length,1);
    env.nextPending('/init/api/action').reject(new Error('proposal unavailable'));
    await settle();
    assert.strictEqual(env.doc.getElementById('setup-retry').hidden,false);
    assert.strictEqual(env.doc.getElementById('setup-retry').disabled,false);
    assert.strictEqual(env.doc.getElementById('mark-try-another').disabled,true);
    env.doc.getElementById('setup-retry').click();
    await settle();
    assert.ok(env.nextPending('/init/api/state'));
  }
  // An incomplete restore never invokes setup mutations, even with a completed config.
  {
    const env = createPageEnvironment(markup, scriptCode);
    env.boot(); await settle();
    const pending = {recovery: 'pending', done: false, journal_ready: false, in_progress: false,
      source: {kind: 'byo', backend: 's3', repository: 's3:synthetic/retained'}, snapshot_id: 'a'.repeat(64), subtree: '/journal'};
    env.nextPending('/init/api/state').resolve(pending); await settle();
    assert.strictEqual(env.doc.getElementById('setup-mark').hidden, true);
    assert.strictEqual(env.doc.getElementById('setup-thinking').hidden, true);
    assert.strictEqual(env.doc.getElementById('setup-recovery').hidden, false);
    assert.strictEqual(env.doc.getElementById('recovery-form').hidden, false);
    assert.strictEqual(env.allRequests.some(r => r.url === '/init/api/action'), false);
    env.doc.getElementById('recovery-key').value = 'synthetic recovery key';
    env.doc.getElementById('recovery-access').value = 'synthetic access';
    env.doc.getElementById('recovery-secret').value = 'synthetic secret';
    env.doc.getElementById('recovery-continue').click(); await settle();
    const retry = env.nextPending('/init/api/recovery/retry');
    assert.ok(retry);
    const body = JSON.parse(retry.opts.body);
    assert.strictEqual(body.snapshot_id, pending.snapshot_id);
    assert.strictEqual(body.subtree, pending.subtree);
    assert.strictEqual(body.repository, pending.source.repository);
    assert.strictEqual(body.credentials.secret_access_key, 'synthetic secret');
    assert.strictEqual(env.doc.getElementById('recovery-key').value, '');
    assert.strictEqual(env.doc.getElementById('recovery-secret').value, '');
    env.doc.getElementById('recovery-continue').click(); await settle();
    assert.strictEqual(env.allRequests.filter(r => r.url === '/init/api/recovery/retry').length, 1);
    env.advanceTime(1000); await settle();
    env.nextPending('/init/api/state').resolve({...pending, in_progress: true}); await settle();
    assert.strictEqual(env.doc.getElementById('recovery-form').hidden, true);
    assert.strictEqual(env.doc.getElementById('recovery-stop').hidden, false);
    assert.strictEqual(env.window.location.href, '/init');
    env.doc.getElementById('recovery-stop').click(); await settle();
    const stop = env.nextPending('/init/api/recovery/stop'); assert.ok(stop);
    stop.resolve({stopped: true}); await settle();
    env.nextPending('/init/api/state').resolve({...pending, in_progress: true}); await settle();
    assert.strictEqual(env.doc.getElementById('recovery-form').hidden, true, 'a Stop response does not invent readiness');
    retry.reject({serverMessage: 'the restore did not complete'}); await settle();
    const refresh = env.nextPending('/init/api/state');
    assert.ok(refresh); refresh.resolve(pending); await settle();
    assert.strictEqual(env.doc.getElementById('recovery-form').hidden, false);
    assert.strictEqual(env.window.location.href, '/init');
    env.advanceTime(1000); await settle();
    env.nextPending('/init/api/state').resolve({...defaultState(), done: true, redirect: '/app/home'}); await settle();
    assert.strictEqual(env.window.location.href, '/app/home');
  }
  // Restore and recovery text comes from the page's own copy. No catalog script has loaded here,
  // and the text is in place before DOMContentLoaded and before the first state read.
  {
    const blank = new Set(['restore-status', 'recovery-source', 'recovery-selection']);
    const env = createPageEnvironment(markup, scriptCode, { bootstrap: setupCopy });
    assert.strictEqual(env.window.JournalI18n, undefined);
    let checked = 0;
    for (const section of ['setup-restore', 'setup-recovery']) {
      for (const tag of ['h2', 'h3', 'p', 'label', 'summary', 'button']) {
        for (const el of env.doc.getElementById(section).querySelectorAll(tag)) {
          if (blank.has(el.getAttribute('id'))) continue;
          assert.ok(el.textContent.trim(), `${section} ${tag}#${el.getAttribute('id')} has text`);
          checked += 1;
        }
      }
    }
    assert.ok(checked > 30, `checked ${checked} elements`);
    assert.strictEqual(env.doc.getElementById('restore-door').textContent, setupCopy.restore.door);

    // Every key the script reads is in the payload.
    const read = (name, group) => {
      const calls = [...scriptCode.matchAll(new RegExp(`${name}\\(([^()]*)\\)`, 'g'))]
        .flatMap(call => [...call[1].matchAll(/'([a-z_]+)'/g)].map(key => key[1]));
      assert.ok(calls.length > 0, `${name} is read`);
      for (const key of calls) assert.ok(group[key], `${name}('${key}') has copy`);
    };
    read('restoreCopy', setupCopy.restore);
    read('recoveryCopy', setupCopy.recovery);
    read('restoreReasonCopy', setupCopy.restore.reasons);

    // Journal.app opens this view by its hash, which focuses the heading straight away.
    const linked = createPageEnvironment(markup, scriptCode, { bootstrap: stubCopy, hash: '#restore' });
    assert.strictEqual(linked.doc.getElementById('setup-restore').hidden, false);
    assert.strictEqual(linked.doc.activeElement, linked.doc.getElementById('restore-heading'));
    assert.strictEqual(linked.doc.activeElement.textContent, stubCopy.restore.heading);
  }
  // Each fixed label shows its own message.
  {
    const env = createPageEnvironment(markup, scriptCode, { bootstrap: stubCopy });
    for (const [group, labels] of Object.entries({
      restore: {
        'restore-door': 'door',
        'restore-heading': 'heading',
        'restore-lane-question': 'lane_question',
        'restore-lane-own': 'own',
        'restore-lane-own-detail': 'own_detail',
        'restore-lane-operated': 'operated',
        'restore-lane-operated-detail': 'operated_detail',
        'restore-explanation': 'explanation',
        'restore-repository-label': 'repository',
        'restore-backend-label': 'backend',
        'restore-access-label': 'access_key_id',
        'restore-secret-label': 'secret_access_key',
        'restore-key-label': 'recovery_key',
        'restore-hosted-key-label': 'recovery_key',
        'restore-find-button': 'find',
        'restore-key-privacy': 'key_privacy',
        'restore-sign-in': 'sign_in',
        'restore-choose-heading': 'choose',
        'restore-older': 'older',
        'restore-start': 'start',
        'restore-back': 'back',
      },
      recovery: {
        'recovery-heading': 'heading',
        'recovery-message': 'checking',
        'recovery-expectation': 'expectation',
        'recovery-key-label': 'key',
        'recovery-show-key': 'key_show',
        'recovery-credentials-summary': 'credentials_update',
        'recovery-access-label': 'access_key_id',
        'recovery-secret-label': 'secret_access_key',
        'recovery-show-secret': 'secret_show',
        'recovery-region-label': 'region',
        'recovery-sign-in': 'sign_in',
        'recovery-continue': 'continue',
        'recovery-stop': 'stop',
        'recovery-check': 'check',
        'recovery-back': 'back',
        'recovery-details-summary': 'details',
      },
    })) {
      for (const [id, key] of Object.entries(labels)) {
        assert.strictEqual(env.doc.getElementById(id).textContent, stubCopy[group][key], id);
      }
    }
  }
  // A later state read refreshes the copy without undoing the storage type the owner picked.
  {
    const env = createPageEnvironment(markup, scriptCode, { bootstrap: stubCopy });
    env.boot(); await settle();
    const access = env.doc.getElementById('restore-access-label');
    assert.strictEqual(access.textContent, stubCopy.restore.access_key_id);
    const backend = env.doc.getElementById('restore-backend');
    backend.value = 'b2';
    env.nextPending('/init/api/state').resolve(defaultState()); await settle();
    assert.strictEqual(access.textContent, stubCopy.restore.application_key_id);
    assert.strictEqual(env.doc.getElementById('restore-secret-label').textContent, stubCopy.restore.application_key);
    assert.strictEqual(env.doc.getElementById('requirements-link').textContent, stubCopy.thinking.requirements);
  }
  // Recovery shows the copy for its state, and its show and hide buttons keep their pressed state.
  {
    const env = createPageEnvironment(markup, scriptCode, { bootstrap: stubCopy });
    env.boot(); await settle();
    const message = env.doc.getElementById('recovery-message');
    assert.strictEqual(message.textContent, stubCopy.recovery.checking);
    const pending = {recovery: 'pending', done: false, in_progress: false, snapshot_id: 'a', subtree: '/journal',
      source: {kind: 'byo', backend: 'b2', repository: 'b2:synthetic'}};
    env.nextPending('/init/api/state').resolve(pending); await settle();
    assert.strictEqual(message.textContent, stubCopy.recovery.unfinished);
    assert.strictEqual(env.doc.getElementById('recovery-access-label').textContent, stubCopy.recovery.application_key_id);
    assert.strictEqual(env.doc.getElementById('recovery-secret-label').textContent, stubCopy.recovery.application_key);
    const show = env.doc.getElementById('recovery-show-key');
    assert.strictEqual(show.textContent, stubCopy.recovery.key_show);
    show.click();
    assert.strictEqual(show.textContent, stubCopy.recovery.key_hide);
    assert.strictEqual(show.getAttribute('aria-pressed'), 'true');
    show.click();
    assert.strictEqual(show.textContent, stubCopy.recovery.key_show);
    show.click();
    const showSecret = env.doc.getElementById('recovery-show-secret');
    showSecret.click();
    assert.strictEqual(showSecret.textContent, stubCopy.recovery.secret_hide);
    showSecret.click();
    assert.strictEqual(showSecret.textContent, stubCopy.recovery.secret_show);
    env.doc.getElementById('recovery-continue').click(); await settle();
    assert.strictEqual(env.doc.getElementById('recovery-error').textContent, stubCopy.recovery.key_required);
    env.advanceTime(1000); await settle();
    env.nextPending('/init/api/state').resolve({...pending, in_progress: true}); await settle();
    assert.strictEqual(message.textContent, stubCopy.recovery.restoring);
    assert.strictEqual(show.textContent, stubCopy.recovery.key_hide);
    env.advanceTime(1000); await settle();
    env.nextPending('/init/api/state').resolve({...pending, recovery: 'unavailable', source: null, in_progress: null}); await settle();
    assert.strictEqual(message.textContent, stubCopy.recovery.unavailable);
  }
  // Continuing a restore: half the credentials, the wait, then an answer that can't be read.
  {
    const env = createPageEnvironment(markup, scriptCode, { bootstrap: stubCopy });
    env.boot(); await settle();
    const text = id => env.doc.getElementById(id).textContent;
    const pending = {recovery: 'pending', done: false, in_progress: false, snapshot_id: 'a', subtree: '/journal',
      source: {kind: 'byo', backend: 's3', repository: 's3:synthetic'}};
    env.nextPending('/init/api/state').resolve(pending); await settle();
    env.doc.getElementById('recovery-key').value = 'synthetic';
    env.doc.getElementById('recovery-access').value = 'synthetic';
    env.doc.getElementById('recovery-secret').value = '';
    env.doc.getElementById('recovery-continue').click(); await settle();
    assert.strictEqual(text('recovery-error'), stubCopy.recovery.credentials_incomplete);
    env.doc.getElementById('recovery-secret').value = 'synthetic';
    env.doc.getElementById('recovery-continue').click(); await settle();
    assert.strictEqual(text('recovery-message'), stubCopy.recovery.starting);
    env.nextPending('/init/api/recovery/retry').reject({}); await settle();
    assert.strictEqual(text('recovery-error'), stubCopy.recovery.result_unread);
    env.nextPending('/init/api/state').resolve({...pending, in_progress: true}); await settle();
    env.doc.getElementById('recovery-stop').click(); await settle();
    env.nextPending('/init/api/recovery/stop').reject({}); await settle();
    assert.strictEqual(text('recovery-error'), stubCopy.recovery.stop_unread);
  }
  // The journal doesn't have the storage a restore copies from: the page asks for it up front.
  {
    const env = createPageEnvironment(markup, scriptCode, { bootstrap: stubCopy });
    env.boot(); await settle();
    const el = id => env.doc.getElementById(id);
    const pending = {recovery: 'pending', done: false, in_progress: false, snapshot_id: 'a', subtree: '/journal',
      storage_saved: false, source: {kind: 'byo', backend: 's3', repository: 's3:synthetic'}};
    env.nextPending('/init/api/state').resolve(pending); await settle();
    assert.strictEqual(el('recovery-message').textContent, stubCopy.recovery.unfinished_storage);
    assert.strictEqual(el('recovery-credentials').open, true);
    el('recovery-key').value = 'synthetic';
    el('recovery-continue').click(); await settle();
    assert.strictEqual(el('recovery-error').textContent, stubCopy.recovery.credentials_incomplete);
    assert.strictEqual(env.allRequests.some(r => r.url === '/init/api/recovery/retry'), false);
    assert.strictEqual(el('recovery-key').value, 'synthetic', 'what was typed stays');
    el('recovery-credentials').open = false;
    env.advanceTime(1000); await settle();
    env.nextPending('/init/api/state').resolve(pending); await settle();
    assert.strictEqual(el('recovery-credentials').open, false, 'opened once, then left alone');
    env.advanceTime(1000); await settle();
    env.nextPending('/init/api/state').resolve({...pending, storage_saved: true}); await settle();
    assert.strictEqual(el('recovery-message').textContent, stubCopy.recovery.unfinished);
    el('recovery-continue').click(); await settle();
    // What this try found is said, and the keys it used can be replaced.
    const found = 'integrity_unverified';
    assert.ok(stubCopy.restore.reasons[found]);
    env.nextPending('/init/api/recovery/retry').reject({reasonCode: 'restore_failed', serverMessage: 'it stopped', rawDetail: found}); await settle();
    assert.strictEqual(el('recovery-error').textContent, stubCopy.restore.reasons[found]);
    assert.strictEqual(el('recovery-credentials').open, true);
  }
  // Unknown records and unknown operation state offer a read, never a speculative restore.
  for (const recovery of ['unavailable', 'waiting', 'pending']) {
    const env = createPageEnvironment(markup, scriptCode);
    env.boot(); await settle();
    env.nextPending('/init/api/state').resolve({recovery, done: false, journal_ready: false, in_progress: null}); await settle();
    assert.strictEqual(env.doc.getElementById('recovery-form').hidden, true);
    assert.strictEqual(env.doc.getElementById('recovery-stop').hidden, true);
    assert.strictEqual(env.doc.getElementById('recovery-check').hidden, false);
    assert.strictEqual(env.allRequests.some(r => r.url === '/init/api/action'), false);
    env.doc.getElementById('recovery-check').click(); await settle();
    assert.ok(env.nextPending('/init/api/state'));
    assert.strictEqual(env.allRequests.some(r => r.url === '/init/api/recovery/retry'), false);
  }
  // Loading init.html's real head scripts must include the window catalog before api.js and
  // error-handler.js so an API error on decide-later finalize surfaces the server error rather
  // than throwing TypeError on undefined window.JournalI18n.
  {
    const scriptSources = [];
    const scriptTagPattern = /<script\s+[^>]*src="([^"]+)"[^>]*>\s*<\/script>/g;
    let tagMatch;
    while ((tagMatch = scriptTagPattern.exec(markup)) !== null) {
      scriptSources.push(tagMatch[1]);
    }
    assert.ok(scriptSources.includes('/static/api.js'));
    assert.ok(scriptSources.includes('/static/error-handler.js'));

    const domListeners = {};
    const windowListeners = {};
    const doc = {
      title: '',
      readyState: 'loading',
      activeElement: null,
      documentElement: { lang: 'en' },
      body: new Element('', {}, 'body', null),
      querySelectorAll(sel) { return root.querySelectorAll(sel); },
      querySelector(sel) { return root.querySelector(sel); },
      getElementById(id) { return root.querySelector('#' + id); },
      createElement(tag) { return new Element('', {}, tag, doc); },
      addEventListener(name, fn) { (domListeners[name] ||= []).push(fn); }
    };
    const root = parseHTML(markup, doc);
    doc.body = root.querySelector('body') || doc.body;

    let finalizeCalls = 0;
    const makeResponse = (status, body, headers = {}) => {
      const bodyText = typeof body === 'string' ? body : JSON.stringify(body);
      return {
        ok: status >= 200 && status < 300,
        status,
        statusText: status === 200 ? 'OK' : 'Internal Server Error',
        url: 'http://127.0.0.1:42791/init/api/action',
        redirected: false,
        headers: new globalThis.Headers(headers),
        body: null,
        async text() { return bodyText; },
        async json() { return JSON.parse(bodyText); }
      };
    };

    const loggedErrors = [];
    const sandbox = {
      document: doc,
      location: {
        href: 'http://127.0.0.1:42791/init',
        origin: 'http://127.0.0.1:42791',
        pathname: '/init',
        hash: '',
        assign(u) { this.href = u; },
        reload() {}
      },
      navigator: { userAgent: '' },
      addEventListener(name, fn) { (windowListeners[name] ||= []).push(fn); },
      removeEventListener() {},
      Headers: globalThis.Headers,
      URL: globalThis.URL,
      AbortController: globalThis.AbortController,
      DOMException: globalThis.DOMException,
      setTimeout() { return 1; },
      clearTimeout() {},
      setInterval() { return 1; },
      clearInterval() {},
      console: {
        log() {},
        info() {},
        warn() {},
        debug() {},
        error(...args) { loggedErrors.push(args); }
      },
      async fetch(url, opts = {}) {
        if (url === '/init/api/state') {
          return makeResponse(200, {
            ...defaultState(),
            mark: { state: 'locked', proposal_id: 'mark-1', render: makeMark() },
            thinking: { choice: null, saved: false, capability: 'ok', download_bytes: null },
            downloads: { speech: { state: 'complete' }, thinking: { state: 'idle' } },
            remaining_required_steps: ['thinking']
          });
        }
        if (url === '/init/api/local-capability') {
          return makeResponse(200, { overall: 'ok', checks: [] });
        }
        if (url === '/init/api/action') {
          const body = JSON.parse(opts.body);
          if (body.action === 'save_thinking') {
            assert.strictEqual(body.choice, 'later');
            return makeResponse(200, {
              ...defaultState(),
              mark: { state: 'locked', proposal_id: 'mark-1', render: makeMark() },
              thinking: { choice: 'later', saved: true, capability: 'ok', download_bytes: null },
              downloads: { speech: { state: 'complete' }, thinking: { state: 'idle' } },
              remaining_required_steps: []
            });
          }
          if (body.action === 'finalize') {
            finalizeCalls += 1;
            if (finalizeCalls === 1) {
              return makeResponse(500, {
                reason_code: 'convey_operation_failed',
                error: 'Setup was saved, but secure network access did not start.',
                detail: 'the paired-device door did not start'
              });
            }
            if (finalizeCalls === 3) return makeResponse(200, '{');
            if (finalizeCalls === 4 || finalizeCalls === 5) {
              return makeResponse(500, {
                reason_code: 'corrupt_config',
                error: finalizeCalls === 4 ? 'Internal Server Error' : 'settings unavailable',
                detail: finalizeCalls === 4 ? 'settings unavailable' : 'read failed'
              });
            }
            return makeResponse(500, '');
          }
        }
        throw new Error(`unexpected fetch ${url}`);
      }
    };
    sandbox.window = sandbox;
    sandbox.self = sandbox;
    sandbox.top = sandbox;
    const context = vm.createContext(sandbox);

    const splitApiCache = new Map();
    const readInitStaticScript = (src) => {
      assert.ok(src.startsWith('/static/'), `unexpected init.html script src: ${src}`);
      if (src === '/static/journal-catalog.js' || src.startsWith('/static/journal-catalog/')) {
        if (!splitApiCache.size) {
          const apiSource = fs.readFileSync(
            path.resolve(manifestDir, '../../../i18n/generated/window/classic/journal-window/api.js'),
            'utf8'
          );
          const openMarker = '\nconst CATALOGS = {\n';
          const closeMarker = '\n};\n';
          const openAt = apiSource.indexOf(openMarker);
          const bodyStart = openAt + openMarker.length;
          const closeAt = apiSource.indexOf(closeMarker, bodyStart);
          assert.ok(openAt >= 0 && closeAt > bodyStart, 'api.js has CATALOGS block');
          splitApiCache.set(
            '/static/journal-catalog.js',
            apiSource.slice(0, openAt)
              + '\nconst CATALOGS = ((globalThis.__SOLSTONE_I18N_CATALOGS ??= Object.create(null))["journal-window"] ??= Object.create(null));\n'
              + apiSource.slice(closeAt + closeMarker.length)
          );
          for (const line of apiSource.slice(bodyStart, closeAt).split('\n')) {
            const entry = line.trim().replace(/,$/, '');
            const colon = entry.indexOf(':');
            const locale = JSON.parse(entry.slice(0, colon).trim());
            const literal = entry.slice(colon + 1).trim();
            splitApiCache.set(
              `/static/journal-catalog/${locale}.js`,
              `((globalThis.__SOLSTONE_I18N_CATALOGS ??= Object.create(null))["journal-window"] ??= Object.create(null))[${JSON.stringify(locale)}] = ${literal};\n`
            );
          }
        }
        assert.ok(splitApiCache.has(src), `unknown split catalog asset: ${src}`);
        return splitApiCache.get(src);
      }
      return fs.readFileSync(
        path.resolve(manifestDir, '../solstone-core-convey-shell/assets/static', src.slice('/static/'.length)),
        'utf8'
      );
    };

    assert.ok(scriptSources.includes('/static/journal-catalog/en-US.js'));
    assert.ok(scriptSources.includes('/static/journal-catalog.js'));
    assert.ok(
      scriptSources.indexOf('/static/journal-catalog/en-US.js') < scriptSources.indexOf('/static/journal-catalog.js'),
      'en-US catalog precedes catalog runtime'
    );

    for (const src of scriptSources) {
      vm.runInContext(readInitStaticScript(src), context, { filename: src });
    }
    vm.runInContext(scriptCode, context, { filename: '/init' });

    const flush = async () => {
      for (let i = 0; i < 10; i += 1) await settle();
    };

    doc.readyState = 'interactive';
    for (const fn of domListeners['DOMContentLoaded'] || []) fn();
    await flush();

    doc.getElementById('thinking-change').click();
    doc.querySelector('input[value="later"]').click();
    doc.getElementById('thinking-continue').click();
    await flush();

    const thinkingError = doc.getElementById('thinking-error');
    assert.strictEqual(thinkingError.hidden, false);
    assert.strictEqual(thinkingError.textContent, 'Setup was saved, but secure network access did not start.');
    assert.ok(doc.getElementById('thinking-way-out').textContent.includes('the paired-device door did not start'));

    // Empty-body HTTP 500 exercises JournalI18n fallback formatting inside api.js.
    doc.getElementById('thinking-continue').click();
    await flush();
    assert.strictEqual(finalizeCalls, 2);
    assert.strictEqual(thinkingError.hidden, false);
    assert.strictEqual(thinkingError.textContent, sandbox.JournalI18n.render('journal.window.shared.api.request.failed'));
    assert.ok(thinkingError.textContent.trim());
    assert.strictEqual(thinkingError.textContent.includes('render'), false);

    // A malformed success response is a technical detail too.
    doc.getElementById('thinking-continue').click();
    await flush();
    assert.strictEqual(finalizeCalls, 3);
    const malformed = sandbox.JournalI18n.render('journal.window.shared.api.malformed.response');
    assert.ok(!thinkingError.textContent.includes(malformed));
    assert.ok(thinkingError.textContent.trim());
    assert.ok(doc.getElementById('thinking-way-out').textContent.includes(malformed));

    // The settings refusal can arrive in either field.
    for (const attempt of [4, 5]) {
      doc.getElementById('thinking-continue').click();
      await flush();
      assert.strictEqual(finalizeCalls, attempt);
      assert.strictEqual(thinkingError.textContent, sandbox.JournalI18n.render('journal.window.shell.settings.read.failed'));
    }

    // error-handler.js on /init also uses the window catalog when capturing JS errors.
    sandbox.logError(new Error('setup boom'), { kind: 'test' });
    assert.ok(Array.isArray(sandbox.convey?.pendingDiagnostics) && sandbox.convey.pendingDiagnostics.length >= 1);
    const lastDiagnostic = sandbox.convey.pendingDiagnostics.at(-1);
    assert.strictEqual(typeof lastDiagnostic.summary, 'string');
    assert.ok(lastDiagnostic.summary.length > 0);
  }

  // CASE: Tight & blocked hardware fit bands expand options immediately, preselect byo,
  // render fit_summary + spare-computer disclosure, and untouched Continue submits choice: "byo".
  for (const band of ['tight', 'blocked']) {
    executedCases += 1;
    const env = createPageEnvironment(markup, scriptCode);
    env.doc.getElementById('setup-copy-bootstrap').textContent = JSON.stringify(stubCopy);
    env.boot();
    await settle();

    const stReq = env.nextPending('/init/api/state');
    assert.ok(stReq);
    stReq.resolve({
      ...defaultState(),
      mark: { state: 'locked', proposal_id: 'P_fit', render: makeMark(['a', 'b']) },
      thinking: {
        choice: null,
        saved: false,
        capability: band === 'tight' ? 'ok' : 'blocked',
        download_bytes: band === 'tight' ? 3200000000 : null,
        fit_band: band,
        recommended_choice: 'byo',
        fit_summary: band === 'tight' ? 'this mac has 16 GB of memory.' : 'this mac has 8 GB of memory.',
      },
    });
    await settle();

    const capReq = env.nextPending('/init/api/local-capability');
    if (capReq) {
      capReq.resolve({
        overall: band === 'tight' ? 'ok' : 'blocked',
        local_admitted: band === 'tight',
        fit_band: band,
        recommended_choice: 'byo',
        fit_summary: band === 'tight' ? 'this mac has 16 GB of memory.' : 'this mac has 8 GB of memory.',
        checks: [],
      });
      await settle();
    }

    assert.strictEqual(env.doc.getElementById('thinking-summary-row').hidden, true, `${band}: collapsed row hidden`);
    assert.strictEqual(env.doc.getElementById('thinking-options').hidden, false, `${band}: options expanded immediately`);
    assert.strictEqual(env.doc.getElementById('thinking-fit-note').hidden, false, `${band}: fit note shown`);
    assert.ok(env.doc.getElementById('thinking-fit-note').textContent.includes('GB'), `${band}: fit note has GB`);
    assert.strictEqual(env.doc.getElementById('thinking-spare-disclosure').hidden, false, `${band}: spare disclosure shown`);

    const byoRadio = env.doc.querySelector('input[value="byo"]');
    assert.ok(byoRadio && byoRadio.checked, `${band}: byo radio preselected`);
    const localRadio = env.doc.querySelector('input[value="local"]');
    assert.ok(localRadio, `${band}: local radio exists`);
    if (band === 'tight') {
      assert.strictEqual(localRadio.disabled, false, 'tight: local option remains selectable');
    } else {
      assert.strictEqual(localRadio.disabled, true, 'blocked: local option disabled');
    }

    // Untouched Continue submits save_thinking with choice: "byo"
    env.doc.getElementById('thinking-continue').click();
    await settle();
    const saveReq = env.nextPending('/init/api/action');
    assert.ok(saveReq, `${band}: submit fires /init/api/action`);
    const body = JSON.parse(saveReq.opts.body);
    assert.strictEqual(body.action, 'save_thinking');
    assert.strictEqual(body.choice, 'byo');
    passedCases += 1;
  }

  // CASE: Unknown hardware fit with local_admitted: true (mac/linux) defaults to "later"
  // while matching the collapsed summary and keeping local selectable under Change.
  {
    executedCases += 1;
    const env = createPageEnvironment(markup, scriptCode);
    env.doc.getElementById('setup-copy-bootstrap').textContent = JSON.stringify(stubCopy);
    env.boot();
    await settle();

    const stReq = env.nextPending('/init/api/state');
    assert.ok(stReq);
    stReq.resolve({
      ...defaultState(),
      mark: { state: 'locked', proposal_id: 'P_unk_ok', render: makeMark(['a', 'b']) },
      thinking: {
        choice: null,
        saved: false,
        capability: 'unknown',
        download_bytes: null,
        fit_band: 'unknown',
        recommended_choice: 'later',
        fit_summary: '',
      },
    });
    await settle();

    const capReq = env.nextPending('/init/api/local-capability');
    if (capReq) {
      capReq.resolve({
        overall: 'unknown',
        local_admitted: true,
        fit_band: 'unknown',
        recommended_choice: 'later',
        fit_summary: '',
        checks: [],
      });
      await settle();
    }

    assert.strictEqual(env.doc.getElementById('thinking-summary-row').hidden, false);
    assert.strictEqual(env.doc.getElementById('thinking-summary').hidden, false);
    assert.strictEqual(
      env.doc.getElementById('thinking-summary').textContent,
      stubCopy.thinking.choose_later
    );
    const laterRadio = env.doc.querySelector('input[value="later"]');
    assert.ok(laterRadio && laterRadio.checked, 'unknown+admitted: later radio preselected');
    const localRadio = env.doc.querySelector('input[value="local"]');
    assert.ok(localRadio);
    assert.strictEqual(localRadio.disabled, false, 'unknown+admitted: local stays enabled');
    assert.strictEqual(localRadio.parent.hidden, false, 'unknown+admitted: local stays visible');

    env.doc.getElementById('thinking-continue').click();
    await settle();
    const saveReq = env.nextPending('/init/api/action');
    assert.ok(saveReq);
    assert.deepStrictEqual(JSON.parse(saveReq.opts.body), { action: 'save_thinking', choice: 'later' });
    passedCases += 1;
  }

  // CASE: Unknown hardware fit with local_admitted: true still lets an owner choose local explicitly.
  {
    executedCases += 1;
    const env = createPageEnvironment(markup, scriptCode);
    env.doc.getElementById('setup-copy-bootstrap').textContent = JSON.stringify(stubCopy);
    env.boot();
    await settle();

    env.nextPending('/init/api/state').resolve({
      ...defaultState(),
      mark: { state: 'locked', proposal_id: 'P_unk_pick', render: makeMark(['a', 'b']) },
      thinking: {
        choice: null,
        saved: false,
        capability: 'unknown',
        download_bytes: null,
        fit_band: 'unknown',
        recommended_choice: 'later',
        fit_summary: '',
      },
    });
    await settle();
    const capReq = env.nextPending('/init/api/local-capability');
    if (capReq) {
      capReq.resolve({
        overall: 'unknown',
        local_admitted: true,
        fit_band: 'unknown',
        recommended_choice: 'later',
        fit_summary: '',
        checks: [],
      });
      await settle();
    }

    const localRadio = env.doc.querySelector('input[value="local"]');
    localRadio.click();
    await settle();
    assert.strictEqual(localRadio.checked, true);

    env.doc.getElementById('thinking-continue').click();
    await settle();
    const saveReq = env.nextPending('/init/api/action');
    assert.ok(saveReq);
    assert.deepStrictEqual(JSON.parse(saveReq.opts.body), { action: 'save_thinking', choice: 'local' });
    passedCases += 1;
  }

  // CASE: Unknown hardware fit with local_admitted: false (windows / failed probe) displays the
  // byo lane label in the collapsed summary (not choose_later), hides local, and submits "byo".
  {
    executedCases += 1;
    const env = createPageEnvironment(markup, scriptCode);
    env.doc.getElementById('setup-copy-bootstrap').textContent = JSON.stringify(stubCopy);
    env.boot();
    await settle();

    env.nextPending('/init/api/state').resolve({
      ...defaultState(),
      mark: { state: 'locked', proposal_id: 'P_unk_win', render: makeMark(['a', 'b']) },
      thinking: {
        choice: null,
        saved: false,
        capability: 'unknown',
        download_bytes: null,
        fit_band: 'unknown',
        recommended_choice: 'byo',
        fit_summary: '',
      },
    });
    await settle();
    const capReq = env.nextPending('/init/api/local-capability');
    if (capReq) {
      capReq.resolve({
        overall: 'unknown',
        local_admitted: false,
        fit_band: 'unknown',
        recommended_choice: 'byo',
        fit_summary: '',
        checks: [],
      });
      await settle();
    }

    const byoCopy = stubCopy.thinking.choices.find(c => c.id === 'byo');
    assert.strictEqual(env.doc.getElementById('thinking-summary-row').hidden, false);
    assert.strictEqual(env.doc.getElementById('thinking-summary').hidden, false);
    assert.strictEqual(
      env.doc.getElementById('thinking-summary').textContent,
      byoCopy.label,
      'unknown+unadmitted: collapsed summary must display byo label, not choose_later'
    );
    const byoRadio = env.doc.querySelector('input[value="byo"]');
    assert.ok(byoRadio && byoRadio.checked, 'unknown+unadmitted: byo radio preselected');
    const localRadio = env.doc.querySelector('input[value="local"]');
    assert.ok(localRadio);
    assert.strictEqual(localRadio.disabled, true, 'unknown+unadmitted: local disabled');
    assert.strictEqual(localRadio.parent.hidden, true, 'unknown+unadmitted: local hidden');

    env.doc.getElementById('thinking-continue').click();
    await settle();
    const saveReq = env.nextPending('/init/api/action');
    assert.ok(saveReq);
    assert.deepStrictEqual(JSON.parse(saveReq.opts.body), { action: 'save_thinking', choice: 'byo' });
    passedCases += 1;
  }

  // CASE: Real head scripts (window catalog + convey_copy) drive hosted/choose pre-start 409
  // repick preservation, non-repickable pre-start refusal copy, BYO negative twins, and recovery
  // mode suppression of picker-only copy + dual-panel hiding.
  {
    const scriptSources = [];
    const scriptTagPattern = /<script\s+[^>]*src="([^"]+)"[^>]*>\s*<\/script>/g;
    let tagMatch;
    while ((tagMatch = scriptTagPattern.exec(markup)) !== null) {
      scriptSources.push(tagMatch[1]);
    }
    assert.ok(scriptSources.includes('/static/journal-catalog/en-US.js'));
    assert.ok(scriptSources.includes('/static/journal-catalog.js'));
    assert.ok(
      scriptSources.indexOf('/static/journal-catalog/en-US.js') < scriptSources.indexOf('/static/journal-catalog.js'),
      'en-US catalog precedes catalog runtime'
    );
    assert.ok(scriptSources.includes('/static/convey_copy.js'));

    const splitApiCache = new Map();
    const readInitStaticScript = (src) => {
      assert.ok(src.startsWith('/static/'), `unexpected init.html script src: ${src}`);
      if (src === '/static/journal-catalog.js' || src.startsWith('/static/journal-catalog/')) {
        if (!splitApiCache.size) {
          const apiSource = fs.readFileSync(
            path.resolve(manifestDir, '../../../i18n/generated/window/classic/journal-window/api.js'),
            'utf8'
          );
          const openMarker = '\nconst CATALOGS = {\n';
          const closeMarker = '\n};\n';
          const openAt = apiSource.indexOf(openMarker);
          const bodyStart = openAt + openMarker.length;
          const closeAt = apiSource.indexOf(closeMarker, bodyStart);
          assert.ok(openAt >= 0 && closeAt > bodyStart, 'api.js has CATALOGS block');
          splitApiCache.set(
            '/static/journal-catalog.js',
            apiSource.slice(0, openAt)
              + '\nconst CATALOGS = ((globalThis.__SOLSTONE_I18N_CATALOGS ??= Object.create(null))["journal-window"] ??= Object.create(null));\n'
              + apiSource.slice(closeAt + closeMarker.length)
          );
          for (const line of apiSource.slice(bodyStart, closeAt).split('\n')) {
            const entry = line.trim().replace(/,$/, '');
            const colon = entry.indexOf(':');
            const locale = JSON.parse(entry.slice(0, colon).trim());
            const literal = entry.slice(colon + 1).trim();
            splitApiCache.set(
              `/static/journal-catalog/${locale}.js`,
              `((globalThis.__SOLSTONE_I18N_CATALOGS ??= Object.create(null))["journal-window"] ??= Object.create(null))[${JSON.stringify(locale)}] = ${literal};\n`
            );
          }
        }
        assert.ok(splitApiCache.has(src), `unknown split catalog asset: ${src}`);
        return splitApiCache.get(src);
      }
      return fs.readFileSync(
        path.resolve(manifestDir, '../solstone-core-convey-shell/assets/static', src.slice('/static/'.length)),
        'utf8'
      );
    };
    const loadedScripts = scriptSources.map(src => ({
      src,
      code: readInitStaticScript(src),
    }));

    const makeResponse = (status, body, url = 'http://127.0.0.1:42791/init/api/restore') => {
      const bodyText = typeof body === 'string' ? body : JSON.stringify(body);
      return {
        ok: status >= 200 && status < 300,
        status,
        statusText: status >= 200 && status < 300 ? 'OK' : 'Conflict',
        url,
        redirected: false,
        headers: new globalThis.Headers({ 'Content-Type': 'application/json' }),
        body: null,
        async text() { return bodyText; },
        async json() { return JSON.parse(bodyText); },
      };
    };

    const readyState = () => ({
      ...defaultState(),
      mark: { state: 'locked', proposal_id: 'mark-r', render: makeMark() },
      downloads: { speech: { state: 'complete' }, thinking: { state: 'idle' } },
      remaining_required_steps: ['thinking'],
    });

    const pendingHostedRecoveryState = () => ({
      ...readyState(),
      recovery: 'pending',
      in_progress: false,
      init_restore: true,
      snapshot_id: 'snap-1',
      subtree: '/journal',
      source: { kind: 'hosted' },
    });

    const sampleBackups = () => ([
      { id: 'snap-1', time: '2026-12-05T10:00:00Z', subtree: '/journal' },
      { id: 'snap-2', time: '2026-12-04T10:00:00Z', subtree: '/journal' },
    ]);

    const createRealHeadRestoreEnv = (fetchHandler, { url = 'http://127.0.0.1:42791/init', history: withHistory = true, throwOnReplaceState = false } = {}) => {
      const domListeners = {};
      const timers = new Map();
      let now = 0;
      let nextTimerId = 1;
      let reloadCount = 0;
      const reloadedUrls = [];
      const replacedUrls = [];
      const replaceStateCalls = [];
      const focusEvents = [];
      const doc = {
        title: '',
        readyState: 'loading',
        activeElement: null,
        documentElement: { lang: 'en' },
        body: new Element('', {}, 'body', null),
        querySelectorAll(sel) { return root.querySelectorAll(sel); },
        querySelector(sel) { return root.querySelector(sel); },
        getElementById(id) { return root.querySelector('#' + id); },
        createElement(tag) { return new Element('', {}, tag, doc); },
        addEventListener(name, fn) { (domListeners[name] ||= []).push(fn); },
      };
      const root = parseHTML(markup, doc);
      doc.body = root.querySelector('body') || doc.body;
      doc.getElementById('setup-copy-bootstrap').textContent = JSON.stringify(stubCopy);

      const restoreErrorEl = doc.getElementById('restore-error');
      const origFocus = restoreErrorEl.focus.bind(restoreErrorEl);
      restoreErrorEl.focus = () => {
        focusEvents.push({ hidden: restoreErrorEl.hidden });
        origFocus();
      };

      const initialParsed = new globalThis.URL(url);
      const locationObj = {
        href: initialParsed.href,
        origin: initialParsed.origin,
        pathname: initialParsed.pathname,
        search: initialParsed.search,
        hash: initialParsed.hash,
        assign(u) {
          const resolved = new globalThis.URL(String(u), this.href);
          this.href = resolved.href;
          this.origin = resolved.origin;
          this.pathname = resolved.pathname;
          this.search = resolved.search;
          this.hash = resolved.hash;
        },
        replace(u) {
          const resolved = new globalThis.URL(String(u), this.href);
          this.href = resolved.href;
          this.origin = resolved.origin;
          this.pathname = resolved.pathname;
          this.search = resolved.search;
          this.hash = resolved.hash;
          replacedUrls.push(this.href);
        },
        reload() {
          reloadCount += 1;
          reloadedUrls.push(this.href);
        },
      };

      const historyObj = withHistory ? {
        state: { initial: true },
        replaceState(state, _title, nextUrl) {
          if (throwOnReplaceState) throw new Error('SecurityError: replaceState blocked');
          this.state = state;
          // Real browsers treat omitted, null, undefined, or empty URL as a no-op on location.
          if (nextUrl === null || nextUrl === undefined || nextUrl === '') {
            replaceStateCalls.push(nextUrl);
            return;
          }
          const resolved = new globalThis.URL(String(nextUrl), locationObj.href);
          if (resolved.origin !== locationObj.origin) {
            throw new Error(`SecurityError: cross-origin replaceState ${resolved.href}`);
          }
          locationObj.href = resolved.href;
          locationObj.origin = resolved.origin;
          locationObj.pathname = resolved.pathname;
          locationObj.search = resolved.search;
          locationObj.hash = resolved.hash;
          replaceStateCalls.push(resolved.href);
        },
      } : undefined;

      const sandbox = {
        document: doc,
        location: locationObj,
        history: historyObj,
        navigator: { userAgent: '' },
        solstoneOutside: {
          reserveBlank() { return { kind: 'window' }; },
          navigateReserved() { return true; },
        },
        addEventListener() {},
        removeEventListener() {},
        Headers: globalThis.Headers,
        URL: globalThis.URL,
        AbortController: globalThis.AbortController,
        DOMException: globalThis.DOMException,
        setTimeout(fn, ms = 0) {
          const id = nextTimerId++;
          timers.set(id, { id, fn, at: now + Math.max(0, Number(ms) || 0), interval: null });
          return id;
        },
        clearTimeout(id) { timers.delete(id); },
        setInterval(fn, ms = 0) {
          const id = nextTimerId++;
          const period = Math.max(1, Number(ms) || 1);
          timers.set(id, { id, fn, at: now + period, interval: period });
          return id;
        },
        clearInterval(id) { timers.delete(id); },
        console: { log() {}, info() {}, warn() {}, debug() {}, error() {} },
        async fetch(url, opts = {}) {
          return await fetchHandler(url, opts, makeResponse);
        },
      };
      sandbox.window = sandbox;
      sandbox.self = sandbox;
      sandbox.top = sandbox;
      const context = vm.createContext(sandbox);
      for (const s of loadedScripts) {
        vm.runInContext(s.code, context, { filename: s.src });
      }
      sandbox.solstoneOutside = {
        reserveBlank() { return { kind: 'window' }; },
        navigateReserved() { return true; },
      };
      vm.runInContext(scriptCode, context, { filename: '/init' });

      const flush = async () => {
        for (let i = 0; i < 32; i += 1) await settle();
      };
      const advance = async (ms) => {
        const target = now + ms;
        for (let guard = 0; guard < 100; guard += 1) {
          let next = null;
          for (const entry of timers.values()) {
            if (entry.at <= target && (!next || entry.at < next.at || (entry.at === next.at && entry.id < next.id))) {
              next = entry;
            }
          }
          if (!next) break;
          now = next.at;
          if (next.interval === null) {
            timers.delete(next.id);
          } else {
            next.at = now + next.interval;
          }
          next.fn();
          await flush();
        }
        now = target;
      };
      const boot = async () => {
        doc.readyState = 'interactive';
        for (const fn of domListeners['DOMContentLoaded'] || []) fn();
        await flush();
      };
      return {
        doc,
        sandbox,
        flush,
        advance,
        boot,
        focusEvents,
        reloadedUrls,
        replacedUrls,
        replaceStateCalls,
        getReloadCount() { return reloadCount; },
      };
    };

    const bootHostedPicker = async (env, listed = 2) => {
      await env.boot();
      env.doc.getElementById('restore-door').click();
      env.doc.querySelector('input[value="operated"]').click();
      env.doc.getElementById('restore-hosted-key').value = 'TEST-RECOVERY-KEY';
      env.doc.getElementById('restore-sign-in').click();
      await env.flush();
      await env.advance(1000);
      assert.strictEqual(
        env.doc.getElementById('restore-choose').hidden,
        false,
        `expected restore-choose visible (error=${JSON.stringify(env.doc.getElementById('restore-error').textContent)}, status=${JSON.stringify(env.doc.getElementById('restore-status').textContent)})`
      );
      assert.strictEqual(env.doc.querySelectorAll('input[name="restore-backup"]').length, listed);
    };

    const bootByoPicker = async (env, listed = 2) => {
      await env.boot();
      env.doc.getElementById('restore-door').click();
      env.doc.getElementById('restore-repository').value = 's3:example-bucket/journal';
      env.doc.getElementById('restore-backend').value = 's3';
      env.doc.getElementById('restore-access').value = 'access-id';
      env.doc.getElementById('restore-secret').value = 'secret-key';
      env.doc.getElementById('restore-key').value = 'TEST-RECOVERY-KEY';
      env.doc.getElementById('restore-find-button').click();
      await env.flush();
      assert.strictEqual(
        env.doc.getElementById('restore-choose').hidden,
        false,
        `expected restore-choose visible (error=${JSON.stringify(env.doc.getElementById('restore-error').textContent)}, status=${JSON.stringify(env.doc.getElementById('restore-status').textContent)})`
      );
      assert.strictEqual(env.doc.querySelectorAll('input[name="restore-backup"]').length, listed);
    };

    const pickerKeys = {
      snapshot_catalog_invalid: 'journal.window.backup.copy.operation.reason.labels.snapshot.catalog.invalid',
      snapshot_selection_ambiguous: 'journal.window.backup.copy.operation.reason.labels.snapshot.selection.ambiguous',
    };
    const brokerErrorKey = 'journal.window.backup.copy.operation.reason.labels.broker.error';

    // Capture rendered fallback strings from real execution (no hardcoded copy duplication).
    // Looking for backups: missing fields, the wait, none found, and a code the page doesn't know.
    for (const [status, body, expected] of [
      [200, { backups: [] }, stubCopy.restore.none],
      [409, { reason_code: 'synthetic_unknown' }, stubCopy.restore.generic],
    ]) {
      const env = createRealHeadRestoreEnv(async (url, _opts, resp) => (
        url === '/init/api/restore/find' ? resp(status, body, url) : resp(200, readyState(), url)
      ));
      await env.boot();
      const text = id => env.doc.getElementById(id).textContent;
      env.doc.getElementById('restore-door').click();
      env.doc.getElementById('restore-backend').value = 's3';
      for (const id of ['restore-repository', 'restore-access', 'restore-secret', 'restore-key']) {
        env.doc.getElementById(id).value = '';
      }
      env.doc.getElementById('restore-find-button').click();
      assert.strictEqual(text('restore-error'), stubCopy.restore.reasons.missing_required_field);
      for (const id of ['restore-repository', 'restore-access', 'restore-secret', 'restore-key']) {
        env.doc.getElementById(id).value = 'synthetic';
      }
      env.doc.getElementById('restore-find-button').click();
      assert.strictEqual(text('restore-status'), stubCopy.restore.finding);
      await env.flush();
      assert.strictEqual(text('restore-error'), expected);
    }

    // Signing in, from the restore view and from recovery: no key, a blocked window, then the wait.
    for (const recovering of [false, true]) {
      const never = new Promise(() => {});
      const env = createRealHeadRestoreEnv(async (url, _opts, resp) => {
        if (url === '/init/api/restore/hosted/prepare') return never;
        return resp(200, recovering ? pendingHostedRecoveryState() : readyState(), url);
      });
      await env.boot();
      const text = id => env.doc.getElementById(id).textContent;
      const [key, button, error, message, waiting] = recovering
        ? ['recovery-key', 'recovery-sign-in', 'recovery-error', 'recovery-message', stubCopy.recovery.waiting_approval]
        : ['restore-hosted-key', 'restore-sign-in', 'restore-error', 'restore-status', stubCopy.restore.waiting_approval];
      if (!recovering) {
        env.doc.getElementById('restore-door').click();
        env.doc.querySelector('input[value="operated"]').click();
      }
      env.doc.getElementById(key).value = '';
      env.doc.getElementById(button).click();
      assert.strictEqual(text(error), stubCopy.restore.reasons.missing_required_field);
      env.doc.getElementById(key).value = 'synthetic';
      const open = env.sandbox.solstoneOutside.reserveBlank;
      env.sandbox.solstoneOutside.reserveBlank = () => ({ kind: 'blocked' });
      env.doc.getElementById(button).click();
      assert.strictEqual(text(error), stubCopy.restore.reasons.popup_preflight_failed);
      env.sandbox.solstoneOutside.reserveBlank = open;
      env.doc.getElementById(button).click();
      await env.flush();
      assert.strictEqual(text(message), waiting);
    }

    // A portal address that isn't https is never opened, and the sign-in goes no further.
    for (const portal of ['javascript:alert(1)', 'http://services.solstone.app/enable/backup?n=1']) {
      const asked = [];
      const env = createRealHeadRestoreEnv(async (url, _opts, resp) => {
        asked.push(url);
        if (url === '/init/api/restore/hosted/prepare') return resp(200, { capability: 'cap-1' }, url);
        if (url === '/init/api/restore/hosted/key') return resp(200, { portal_url: portal }, url);
        return resp(200, readyState(), url);
      });
      await env.boot();
      const opened = [];
      const navigate = env.sandbox.solstoneOutside.navigateReserved;
      env.sandbox.solstoneOutside.navigateReserved = (...args) => { opened.push(args[1]); return navigate(...args); };
      env.doc.getElementById('restore-door').click();
      env.doc.querySelector('input[value="operated"]').click();
      env.doc.getElementById('restore-hosted-key').value = 'synthetic';
      env.doc.getElementById('restore-sign-in').click();
      await env.flush();
      assert.deepStrictEqual(opened, [], portal);
      assert.ok(asked.includes('/init/api/restore/hosted/key'), portal);
      assert.ok(!asked.includes('/init/api/restore/hosted/arm'), portal);
      assert.strictEqual(env.doc.getElementById('restore-error').textContent, stubCopy.restore.generic, portal);
    }

    // Once a restore has started, a code the page doesn't know reads as stopped partway.
    {
      const env = createRealHeadRestoreEnv(async (url, _opts, resp) => {
        if (url === '/init/api/restore/find') return resp(200, { backups: sampleBackups() }, url);
        if (url === '/init/api/restore/start') return resp(500, { reason_code: 'synthetic_unknown' }, url);
        return resp(200, readyState(), url);
      });
      await bootByoPicker(env);
      assert.ok(env.doc.getElementById('restore-list').textContent.includes(stubCopy.restore.latest));
      env.doc.getElementById('restore-start').click();
      assert.strictEqual(env.doc.getElementById('restore-status').textContent, stubCopy.restore.starting);
      await env.flush();
      assert.strictEqual(
        env.doc.getElementById('restore-error').textContent, stubCopy.restore.reasons.restore_failed);
    }

    // The page shows the message filed under the reason code it was given. Which catalog
    // message each code gets is checked where the payload is built.
    for (const [code, expected] of Object.entries(stubCopy.restore.reasons)) {
      const env = createRealHeadRestoreEnv(async (url, _opts, resp) => {
        if (url === '/init/api/restore/find') return resp(409, { reason_code: code }, url);
        return resp(200, readyState(), url);
      });
      await env.boot();
      env.doc.getElementById('restore-door').click();
      for (const id of ['restore-repository', 'restore-access', 'restore-secret', 'restore-key']) {
        env.doc.getElementById(id).value = 'synthetic';
      }
      env.doc.getElementById('restore-backend').value = 's3';
      env.doc.getElementById('restore-find-button').click();
      await env.flush();
      assert.strictEqual(env.doc.getElementById('restore-error').textContent, expected, code);
      assert.strictEqual(env.doc.getElementById('restore-error').hidden, false, code);
    }

    // What the owner can open under a sentence: a link to get help, then the code and what was
    // said. Null when nothing is shown.
    const opened = (env, id) => {
      const box = env.doc.getElementById(id);
      if (box.hidden) return null;
      const [link, details] = box.children;
      const [summary, ...lines] = details.children;
      assert.strictEqual(link.textContent, stubCopy.restore.get_help);
      assert.strictEqual(link.href, stubCopy.help.href);
      assert.strictEqual(summary.textContent, stubCopy.restore.technical_details);
      return lines.map(line => line.textContent);
    };
    const findWith = async answer => {
      const env = createRealHeadRestoreEnv(async (url, _opts, resp) => (
        url === '/init/api/restore/find' ? answer(resp, url) : resp(200, readyState(), url)
      ));
      await env.boot();
      env.doc.getElementById('restore-door').click();
      env.doc.getElementById('restore-backend').value = 's3';
      for (const id of ['restore-repository', 'restore-access', 'restore-secret', 'restore-key']) {
        env.doc.getElementById(id).value = 'synthetic';
      }
      env.doc.getElementById('restore-find-button').click();
      await env.flush();
      return env;
    };

    // A refusal shows what was said, or that nothing was. A sentence that is the whole story has
    // nothing under it, and a step the tool gave stands instead of the page's sentence.
    for (const [body, sentence, lines] of [
      [{ reason_code: 'auth_failed', error_text: 'synthetic: refused' }, stubCopy.restore.reasons.auth_failed, ['auth_failed', 'synthetic: refused']],
      [{ reason_code: 'auth_failed' }, stubCopy.restore.reasons.auth_failed, ['auth_failed', stubCopy.restore.no_message]],
      [{ reason_code: 'invalid_key' }, stubCopy.restore.reasons.invalid_key, null],
      [{ reason_code: 'restic_unavailable', guidance: 'synthetic step', error_text: 'synthetic detail' }, 'synthetic step', ['restic_unavailable', 'synthetic detail']],
    ]) {
      const env = await findWith((resp, url) => resp(409, body, url));
      assert.strictEqual(env.doc.getElementById('restore-error').textContent, sentence);
      assert.deepStrictEqual(opened(env, 'restore-way-out'), lines, JSON.stringify(body));
    }
    // An answer the page can't use says where it asked and the status, never the answer.
    {
      const env = await findWith((resp, url) => resp(502, 'synthetic <html>', url));
      assert.deepStrictEqual(opened(env, 'restore-way-out'), ['/init/api/restore/find: HTTP 502']);
      const lost = await findWith(() => { throw new Error('synthetic loss'); });
      assert.deepStrictEqual(opened(lost, 'restore-way-out'), ['/init/api/restore/find: ' + stubCopy.recovery.no_answer]);
    }

    const pendingOwnRecoveryState = () => ({
      ...pendingHostedRecoveryState(),
      source: { kind: 'byo', backend: 's3', repository: 's3:synthetic/journal' },
    });
    // Continuing a restore: the page shows the code the restore stopped with, keeps an open fold
    // through reads that work and reads that don't, and clears it all on the next try.
    {
      let state = () => [200, pendingOwnRecoveryState()];
      let retry = resp => resp(409, {
        error: 'synthetic', reason_code: 'restore_failed', detail: 'snapshot_list_failed', error_text: 'synthetic: no route',
      });
      const env = createRealHeadRestoreEnv(async (url, _opts, resp) => {
        if (url === '/init/api/state') return resp(...state(), url);
        if (url === '/init/api/recovery/retry') return retry(resp);
        if (url === '/init/api/restore/status') return resp(200, { operation: null }, url);
        throw new Error(`unexpected fetch ${url}`);
      });
      await env.boot();
      const tryAgain = async () => {
        env.doc.getElementById('recovery-key').value = 'synthetic';
        env.doc.getElementById('recovery-continue').click();
        await env.flush();
      };
      await tryAgain();
      const said = ['snapshot_list_failed', 'synthetic: no route'];
      assert.deepStrictEqual(opened(env, 'recovery-way-out'), said);
      const fold = env.doc.getElementById('recovery-way-out').children[1];
      const sentence = env.doc.getElementById('recovery-error').textContent;
      for (const read of [[200, pendingOwnRecoveryState()], [500, { error: 'synthetic' }], [200, pendingOwnRecoveryState()]]) {
        state = () => read;
        await env.advance(1000);
        assert.deepStrictEqual(opened(env, 'recovery-way-out'), said);
        assert.strictEqual(env.doc.getElementById('recovery-way-out').children[1], fold, 'drawn once');
        assert.strictEqual(env.doc.getElementById('recovery-error').textContent, sentence);
      }
      retry = () => new Promise(() => {});
      await tryAgain();
      assert.strictEqual(opened(env, 'recovery-way-out'), null);
      assert.strictEqual(env.doc.getElementById('recovery-error').hidden, true);
    }
    // With no failure to keep, a state that can't be read says so, and the next read that works
    // takes it back.
    {
      let state = [200, pendingOwnRecoveryState()];
      const env = createRealHeadRestoreEnv(async (url, _opts, resp) => (
        url === '/init/api/state' ? resp(...state, url) : resp(200, { operation: null }, url)
      ));
      await env.boot();
      assert.strictEqual(opened(env, 'recovery-way-out'), null);
      state = [500, { error: 'synthetic' }];
      await env.advance(1000);
      assert.deepStrictEqual(opened(env, 'recovery-way-out'), ['/init/api/state: HTTP 500']);
      state = [200, pendingOwnRecoveryState()];
      await env.advance(1000);
      assert.strictEqual(opened(env, 'recovery-way-out'), null);
    }
    // A page loaded after the restore stopped reads why from the last operation, once.
    for (const [operation, lines] of [
      [{ kind: 'restore_recovery', phase: 'error', reason_code: 'integrity_unverified', error_text: 'synthetic: check' }, ['integrity_unverified', 'synthetic: check']],
      [{ kind: 'restore_recovery', phase: 'done' }, null],
      [{ kind: 'run', phase: 'error', reason_code: 'failed' }, null],
    ]) {
      let asked = 0;
      const env = createRealHeadRestoreEnv(async (url, _opts, resp) => {
        if (url === '/init/api/restore/status') { asked += 1; return resp(200, { operation }, url); }
        return resp(200, pendingOwnRecoveryState(), url);
      });
      await env.boot();
      await env.advance(3000);
      assert.deepStrictEqual(opened(env, 'recovery-way-out'), lines);
      assert.strictEqual(asked, 1);
    }
    // Signing in again from the recovery view: how the sign-in ended, and a choice whose answer
    // was lost, which says nothing about the restore, so the page reads setup's state.
    {
      const signIn = async (operation, choose) => {
        const env = createRealHeadRestoreEnv(async (url, _opts, resp) => {
          if (url === '/init/api/restore/hosted/prepare') return resp(200, { capability: 'cap-1' }, url);
          if (url === '/init/api/restore/hosted/key') return resp(200, { portal_url: 'https://services.solstone.app/enable/backup?n=1' }, url);
          if (url === '/init/api/restore/hosted/arm' || url === '/init/api/restore/hosted/activate') return resp(200, { ok: true }, url);
          if (url === '/init/api/restore/status') return resp(200, { operation: env.signedIn ? operation : null }, url);
          if (url === '/init/api/restore/hosted/backups') return resp(200, { backups: sampleBackups() }, url);
          if (url === '/init/api/restore/hosted/choose') return choose(resp, url);
          return resp(200, pendingHostedRecoveryState(), url);
        });
        await env.boot();
        env.signedIn = true;
        env.doc.getElementById('recovery-key').value = 'TEST-RECOVERY-KEY';
        env.doc.getElementById('recovery-sign-in').click();
        await env.flush();
        await env.advance(1000);
        return env;
      };
      const failed = await signIn({ kind: 'restore_hosted', phase: 'error', reason_code: 'portal_error', error_text: 'synthetic: HTTP 502' });
      assert.deepStrictEqual(opened(failed, 'recovery-way-out'), ['portal_error', 'synthetic: HTTP 502']);
      assert.strictEqual(failed.getReloadCount(), 0);
      const ended = await signIn({ kind: 'restore_hosted', phase: 'error', reason_code: 'configuration_unconfirmed' });
      assert.strictEqual(ended.doc.getElementById('recovery-open').hidden, false);
      const choosing = { kind: 'restore_hosted', phase: 'choose_backup' };
      const lost = await signIn(choosing, () => { throw new Error('synthetic loss'); });
      assert.strictEqual(lost.getReloadCount(), 1);
      assert.strictEqual(lost.doc.getElementById('recovery-error').hidden, true);
      const refused = await signIn(choosing, (resp, url) => resp(409, { reason_code: 'broker_error', error_text: 'synthetic: HTTP 500' }, url));
      assert.strictEqual(refused.getReloadCount(), 0);
      assert.deepStrictEqual(opened(refused, 'recovery-way-out'), ['broker_error', 'synthetic: HTTP 500']);
    }
    // A record that can't be used: its own sentence, the reason under it, and support. Starting a
    // new journal can't work there, so it isn't offered, and neither is another step.
    {
      const env = createRealHeadRestoreEnv(async (url, _opts, resp) => resp(200, {
        ...pendingOwnRecoveryState(), recovery: 'unavailable', source: null, snapshot_id: null, subtree: null, error_text: 'synthetic: malformed',
      }, url));
      await env.boot();
      assert.strictEqual(env.doc.getElementById('recovery-message').textContent, stubCopy.recovery.unavailable);
      assert.deepStrictEqual(opened(env, 'recovery-state-way-out'), ['synthetic: malformed']);
      assert.strictEqual(opened(env, 'recovery-way-out'), null);
      assert.strictEqual(env.doc.getElementById('recovery-back').hidden, true);
      assert.strictEqual(env.doc.getElementById('recovery-form').hidden, true);
      assert.strictEqual(env.doc.getElementById('setup-help').hidden, false);
      assert.strictEqual(env.doc.getElementById('setup-help-link').href, stubCopy.help.href);
    }

    // Starting a restore: what the start answers and what setup's state says then.
    const startWith = async (start, stateAfter) => {
      let state = readyState();
      const env = createRealHeadRestoreEnv(async (url, _opts, resp) => {
        if (url === '/init/api/restore/find') return resp(200, { backups: sampleBackups() }, url);
        if (url === '/init/api/restore/start') { state = stateAfter; return start(resp, url); }
        if (url === '/init/api/restore/status') return resp(200, { operation: null }, url);
        return resp(200, state, url);
      });
      await bootByoPicker(env);
      env.doc.getElementById('restore-start').click();
      await env.flush();
      return env;
    };
    // A failure that arrives before the page has switched to recovery moves there with it.
    {
      const env = await startWith((resp, url) => resp(409, { reason_code: 'integrity_failed', error_text: 'synthetic: damaged' }, url), pendingOwnRecoveryState());
      assert.strictEqual(env.doc.getElementById('setup-recovery').hidden, false);
      assert.strictEqual(env.doc.getElementById('recovery-error').textContent, stubCopy.restore.reasons.integrity_failed);
      assert.deepStrictEqual(opened(env, 'recovery-way-out'), ['integrity_failed', 'synthetic: damaged']);
    }
    // No answer isn't a stopped restore. The page goes by setup's state.
    {
      const lost = () => { throw new Error('synthetic loss'); };
      const running = await startWith(lost, { ...pendingOwnRecoveryState(), in_progress: true });
      assert.strictEqual(running.doc.getElementById('setup-recovery').hidden, false);
      assert.strictEqual(running.doc.getElementById('recovery-error').hidden, true);
      const idle = await startWith(lost, readyState());
      assert.strictEqual(idle.doc.getElementById('restore-error').textContent, stubCopy.restore.generic);
      assert.deepStrictEqual(opened(idle, 'restore-way-out'), ['/init/api/restore/start: ' + stubCopy.recovery.no_answer]);
    }
    // The journal is back and only its last setting couldn't be confirmed: the page stays to say
    // so, and the only way on is into the journal.
    {
      const finished = { ...readyState(), done: true, redirect: '/app/home' };
      const unconfirmed = (resp, url) => resp(409, { reason_code: 'configuration_unconfirmed' }, url);
      const started = await startWith(unconfirmed, finished);
      const continued = createRealHeadRestoreEnv(async (url, _opts, resp) => {
        if (url === '/init/api/recovery/retry') return resp(409, { error: 'synthetic', reason_code: 'restore_failed', detail: 'configuration_unconfirmed' }, url);
        if (url === '/init/api/restore/status') return resp(200, { operation: null }, url);
        return resp(200, continued.finished ? finished : pendingOwnRecoveryState(), url);
      });
      await continued.boot();
      continued.finished = true;
      continued.doc.getElementById('recovery-key').value = 'synthetic';
      continued.doc.getElementById('recovery-continue').click();
      await continued.flush();
      for (const env of [started, continued]) {
        await env.advance(3000);
        const hidden = id => env.doc.getElementById(id).hidden;
        assert.strictEqual(env.sandbox.location.href, 'http://127.0.0.1:42791/init');
        assert.strictEqual(env.getReloadCount(), 0);
        assert.strictEqual(hidden('setup-recovery'), false);
        assert.strictEqual(env.doc.getElementById('recovery-error').textContent, stubCopy.restore.reasons.configuration_unconfirmed);
        assert.deepStrictEqual(opened(env, 'recovery-way-out'), ['configuration_unconfirmed', stubCopy.restore.no_message]);
        assert.strictEqual(env.doc.getElementById('recovery-open').textContent, stubCopy.restore.open_journal);
        assert.strictEqual(hidden('recovery-open'), false);
        for (const id of ['recovery-form', 'recovery-stop', 'recovery-check', 'recovery-back', 'recovery-message']) {
          assert.strictEqual(hidden(id), true, id);
        }
      }
    }

    let restoreFailedText = '';
    let genericFallbackText = '';

    // 1. Hosted choose returning 409 snapshot_catalog_invalid / snapshot_selection_ambiguous keeps
    //    the backup picker open, focuses visible #restore-error, skips /init/api/state, stops the
    //    watcher timer, and allows picking and submitting the second backup.
    for (const [code, keyId] of Object.entries(pickerKeys)) {
      let stateCalls = 0;
      const chooseBodies = [];
      const env = createRealHeadRestoreEnv(async (url, opts, resp) => {
        if (url === '/init/api/state') { stateCalls += 1; return resp(200, readyState(), url); }
        if (url === '/init/api/local-capability') return resp(200, { overall: 'ok', checks: [] }, url);
        if (url === '/init/api/restore/hosted/prepare') return resp(200, { capability: 'cap-1' }, url);
        if (url === '/init/api/restore/hosted/key') return resp(200, { portal_url: 'https://services.solstone.app/enable/backup?n=1' }, url);
        if (url === '/init/api/restore/hosted/arm') return resp(200, { ok: true }, url);
        if (url === '/init/api/restore/hosted/activate') return resp(200, { ok: true }, url);
        if (url === '/init/api/restore/status') return resp(200, { operation: { kind: 'restore_hosted', phase: 'choose_backup' } }, url);
        if (url === '/init/api/restore/hosted/backups') return resp(200, { backups: sampleBackups() }, url);
        if (url === '/init/api/restore/hosted/choose') {
          const parsed = JSON.parse(opts.body);
          chooseBodies.push(parsed);
          if (chooseBodies.length === 1) {
            return resp(409, { reason_code: code, error: "the restore didn't complete", detail: '' }, url);
          }
          return resp(200, { accepted: true }, url);
        }
        throw new Error(`unexpected fetch ${url}`);
      });
      await bootHostedPicker(env);
      const expectedCopy = env.sandbox.JournalI18n.render(keyId);
      assert.strictEqual(typeof expectedCopy, 'string');
      assert.ok(expectedCopy.length > 0 && expectedCopy !== keyId, `catalog copy missing for ${keyId}`);

      const stateBefore = stateCalls;
      env.doc.getElementById('restore-start').click();
      await env.flush();

      assert.strictEqual(env.doc.getElementById('setup-restore').hidden, false, `${code}: setup-restore stays visible`);
      assert.strictEqual(env.doc.getElementById('restore-choose').hidden, false, `${code}: restore-choose stays visible`);
      assert.strictEqual(env.doc.getElementById('restore-back').hidden, false, `${code}: restore-back visible`);
      assert.strictEqual(env.doc.getElementById('restore-find').hidden, true, `${code}: restore-find stays hidden`);
      assert.strictEqual(env.doc.getElementById('restore-status').textContent, '', `${code}: status cleared`);
      const errEl = env.doc.getElementById('restore-error');
      assert.strictEqual(errEl.hidden, false, `${code}: error visible`);
      assert.strictEqual(env.doc.activeElement, errEl, `${code}: error focused`);
      assert.ok(env.focusEvents.length >= 1 && env.focusEvents.at(-1).hidden === false, `${code}: error unhidden before focus`);
      assert.strictEqual(errEl.textContent, expectedCopy, `${code}: rendered real catalog copy`);
      assert.strictEqual(stateCalls - stateBefore, 0, `${code}: skipped runInitialStateRead`);

      await env.advance(1000);
      assert.strictEqual(stateCalls - stateBefore, 0, `${code}: watcher cleared after rejection`);

      const radios = env.doc.querySelectorAll('input[name="restore-backup"]');
      assert.strictEqual(radios[0].value, 'snap-1');
      assert.strictEqual(radios[1].value, 'snap-2');
      radios[1].click();
      env.doc.getElementById('restore-start').click();
      await env.flush();
      assert.deepStrictEqual(chooseBodies, [{ snapshot_id: 'snap-1' }, { snapshot_id: 'snap-2' }]);
      assert.strictEqual(env.getReloadCount(), 1, `${code}: second choice reloads on success`);
    }

    // The backup the owner picked is the one restored, however many more they list first. A new
    // search starts again on its own latest backup, even when it lists the earlier pick.
    for (const lane of ['operated', 'byo']) {
      const backups = Array.from({ length: 45 }, (_, index) => ({
        id: `snap-${index + 1}`,
        time: new Date(Date.UTC(2026, 10, 30) - index * 86400000).toISOString(),
        subtree: `/journal-${index + 1}`,
      }));
      let found = backups;
      const sent = [];
      const env = createRealHeadRestoreEnv(async (url, opts, resp) => {
        if (url === '/init/api/state') return resp(200, readyState(), url);
        if (url === '/init/api/local-capability') return resp(200, { overall: 'ok', checks: [] }, url);
        if (url === '/init/api/restore/hosted/prepare') return resp(200, { capability: 'cap-1' }, url);
        if (url === '/init/api/restore/hosted/key') return resp(200, { portal_url: 'https://services.solstone.app/enable/backup?n=1' }, url);
        if (url === '/init/api/restore/hosted/arm') return resp(200, { ok: true }, url);
        if (url === '/init/api/restore/hosted/activate') return resp(200, { ok: true }, url);
        if (url === '/init/api/restore/status') return resp(200, { operation: { kind: 'restore_hosted', phase: 'choose_backup' } }, url);
        if (url === '/init/api/restore/hosted/backups' || url === '/init/api/restore/find') return resp(200, { backups: found }, url);
        if (url === '/init/api/restore/hosted/choose' || url === '/init/api/restore/start') {
          const { snapshot_id, subtree } = JSON.parse(opts.body);
          sent.push(lane === 'operated' ? { snapshot_id } : { snapshot_id, subtree });
          return resp(500, { reason_code: 'restore_failed' }, url);
        }
        throw new Error(`unexpected fetch ${url}`);
      });
      const wanted = number => (lane === 'operated'
        ? { snapshot_id: `snap-${number}` }
        : { snapshot_id: `snap-${number}`, subtree: `/journal-${number}` });
      const boot = lane === 'operated' ? bootHostedPicker : bootByoPicker;
      const again = lane === 'operated' ? 'restore-sign-in' : 'restore-find-button';
      const radios = () => env.doc.querySelectorAll('input[name="restore-backup"]');
      const checked = () => radios().filter(radio => radio.checked).map(radio => radio.value);
      const older = env.doc.getElementById('restore-older');
      const start = async () => {
        env.doc.getElementById('restore-start').click();
        await env.flush();
      };
      const searchAgain = async () => {
        env.doc.getElementById(again).click();
        await env.flush();
        await env.advance(1000);
        assert.strictEqual(env.doc.getElementById('restore-choose').hidden, false, lane);
      };

      await boot(env, 20);
      assert.deepStrictEqual(checked(), ['snap-1'], lane);
      radios()[1].click();
      older.click();
      assert.strictEqual(radios().length, 40, lane);
      assert.strictEqual(older.hidden, false, lane);
      older.click();
      assert.strictEqual(older.hidden, true, lane);
      assert.deepStrictEqual(radios().map(radio => radio.value), backups.map(backup => backup.id), lane);
      assert.deepStrictEqual(checked(), ['snap-2'], lane);
      const latest = radios().filter(radio => radio.parent.textContent.includes(stubCopy.restore.latest));
      assert.deepStrictEqual(latest.map(radio => radio.value), ['snap-1'], lane);
      await start();
      assert.deepStrictEqual(sent, [wanted(2)], lane);

      // The same list found again, with the earlier pick still in it.
      await searchAgain();
      assert.strictEqual(radios().length, 20, lane);
      assert.deepStrictEqual(checked(), ['snap-1'], lane);
      older.click();
      radios()[24].click();
      older.click();
      assert.deepStrictEqual(checked(), ['snap-25'], lane);
      await start();
      assert.deepStrictEqual(sent, [wanted(2), wanted(25)], lane);

      // A search that finds fewer than a page.
      found = backups.slice(20, 26);
      await searchAgain();
      assert.deepStrictEqual(radios().map(radio => radio.value), found.map(backup => backup.id), lane);
      assert.deepStrictEqual(checked(), ['snap-21'], lane);
      assert.strictEqual(older.hidden, true, lane);
    }

    // 2. Negative twin: hosted choose and BYO start returning restore_failed both collapse the
    //    picker, trigger /init/api/state (+1), and show restore_failed copy.
    for (const lane of ['operated', 'byo']) {
      let stateCalls = 0;
      const env = createRealHeadRestoreEnv(async (url, _opts, resp) => {
        if (url === '/init/api/state') { stateCalls += 1; return resp(200, readyState(), url); }
        if (url === '/init/api/local-capability') return resp(200, { overall: 'ok', checks: [] }, url);
        if (url === '/init/api/restore/hosted/prepare') return resp(200, { capability: 'cap-1' }, url);
        if (url === '/init/api/restore/hosted/key') return resp(200, { portal_url: 'https://services.solstone.app/enable/backup?n=1' }, url);
        if (url === '/init/api/restore/hosted/arm') return resp(200, { ok: true }, url);
        if (url === '/init/api/restore/hosted/activate') return resp(200, { ok: true }, url);
        if (url === '/init/api/restore/status') return resp(200, { operation: { kind: 'restore_hosted', phase: 'choose_backup' } }, url);
        if (url === '/init/api/restore/hosted/backups') return resp(200, { backups: sampleBackups() }, url);
        if (url === '/init/api/restore/find') return resp(200, { backups: sampleBackups() }, url);
        if (url === '/init/api/restore/hosted/choose' || url === '/init/api/restore/start') {
          return resp(500, { reason_code: 'restore_failed' }, url);
        }
        throw new Error(`unexpected fetch ${url}`);
      });
      if (lane === 'operated') await bootHostedPicker(env);
      else await bootByoPicker(env);
      const stateBefore = stateCalls;
      env.doc.getElementById('restore-start').click();
      await env.flush();
      assert.strictEqual(env.doc.getElementById('restore-choose').hidden, true);
      assert.strictEqual(env.doc.getElementById('restore-find').hidden, false);
      assert.strictEqual(stateCalls - stateBefore, 1);
      const text = env.doc.getElementById('restore-error').textContent;
      assert.ok(text.length > 0);
      if (!restoreFailedText) restoreFailedText = text;
      else assert.strictEqual(text, restoreFailedText);
    }

    // Storage that isn't the owner's has no credentials or bucket of theirs to check.
    for (const code of ['credentials_refused', 'access', 'bucket_not_found']) {
      const texts = [];
      for (const lane of ['byo', 'operated']) {
        const env = createRealHeadRestoreEnv(async (url, _opts, resp) => {
          if (url === '/init/api/restore/hosted/prepare') return resp(200, { capability: 'cap-1' }, url);
          if (url === '/init/api/restore/hosted/key') return resp(200, { portal_url: 'https://services.solstone.app/enable/backup?n=1' }, url);
          if (url.startsWith('/init/api/restore/hosted/a')) return resp(200, { ok: true }, url);
          if (url === '/init/api/restore/status') return resp(200, { operation: { kind: 'restore_hosted', phase: 'choose_backup' } }, url);
          if (url === '/init/api/restore/hosted/backups') return resp(200, { backups: sampleBackups() }, url);
          if (url === '/init/api/restore/find') return resp(200, { backups: sampleBackups() }, url);
          if (url === '/init/api/restore/hosted/choose' || url === '/init/api/restore/start') return resp(500, { reason_code: code }, url);
          return resp(200, readyState(), url);
        });
        const words = `stub-own-storage-${code}`;
        const kept = stubCopy.restore.reasons[code];
        stubCopy.restore.reasons[code] = words;
        if (lane === 'operated') await bootHostedPicker(env);
        else await bootByoPicker(env);
        env.doc.getElementById('restore-start').click();
        await env.flush();
        texts.push(env.doc.getElementById('restore-error').textContent === words);
        if (kept === undefined) delete stubCopy.restore.reasons[code];
        else stubCopy.restore.reasons[code] = kept;
      }
      assert.deepStrictEqual(texts, [true, false], code);
    }

    // 3. Hosted pre-start non-repickable refusals hide #restore-choose, show #restore-find,
    //    increment /init/api/state by +1, and never display restore_failed copy.
    for (const code of [
      'restore_source_mismatch',
      'invalid_operation_for_state',
      'missing_required_field',
      'broker_error',
      'binding_invalid',
      'binding_superseded',
    ]) {
      let stateCalls = 0;
      const env = createRealHeadRestoreEnv(async (url, _opts, resp) => {
        if (url === '/init/api/state') { stateCalls += 1; return resp(200, readyState(), url); }
        if (url === '/init/api/local-capability') return resp(200, { overall: 'ok', checks: [] }, url);
        if (url === '/init/api/restore/hosted/prepare') return resp(200, { capability: 'cap-1' }, url);
        if (url === '/init/api/restore/hosted/key') return resp(200, { portal_url: 'https://services.solstone.app/enable/backup?n=1' }, url);
        if (url === '/init/api/restore/hosted/arm') return resp(200, { ok: true }, url);
        if (url === '/init/api/restore/hosted/activate') return resp(200, { ok: true }, url);
        if (url === '/init/api/restore/status') return resp(200, { operation: { kind: 'restore_hosted', phase: 'choose_backup' } }, url);
        if (url === '/init/api/restore/hosted/backups') return resp(200, { backups: sampleBackups() }, url);
        if (url === '/init/api/restore/hosted/choose') {
          return resp(409, { reason_code: code }, url);
        }
        throw new Error(`unexpected fetch ${url}`);
      });
      await bootHostedPicker(env);
      const stateBefore = stateCalls;
      env.doc.getElementById('restore-start').click();
      await env.flush();

      assert.strictEqual(env.doc.getElementById('restore-choose').hidden, true, `${code}: hides picker`);
      assert.strictEqual(env.doc.getElementById('restore-find').hidden, false, `${code}: shows restore-find`);
      assert.strictEqual(stateCalls - stateBefore, 1, `${code}: refreshes state once`);
      const text = env.doc.getElementById('restore-error').textContent;
      assert.ok(text.length > 0, `${code}: non-empty error`);
      assert.notStrictEqual(text, restoreFailedText, `${code}: must not show restore_failed`);
      if (code === 'broker_error') {
        const expectedBroker = env.sandbox.JournalI18n.render(brokerErrorKey);
        assert.ok(expectedBroker.length > 0 && expectedBroker !== brokerErrorKey);
        assert.strictEqual(text, expectedBroker);
      } else if (code === 'missing_required_field') {
        assert.notStrictEqual(text, genericFallbackText);
      } else {
        if (!genericFallbackText) genericFallbackText = text;
        else assert.strictEqual(text, genericFallbackText, `${code}: uses generic pre-start fallback`);
      }
    }
    assert.ok(genericFallbackText.length > 0 && genericFallbackText !== restoreFailedText);

    // 4. Negative twin: BYO start returning 409 snapshot_catalog_invalid /
    //    snapshot_selection_ambiguous collapses the picker, refreshes state (+1), and still
    //    renders the real catalog text.
    for (const [code, keyId] of Object.entries(pickerKeys)) {
      let stateCalls = 0;
      const env = createRealHeadRestoreEnv(async (url, _opts, resp) => {
        if (url === '/init/api/state') { stateCalls += 1; return resp(200, readyState(), url); }
        if (url === '/init/api/local-capability') return resp(200, { overall: 'ok', checks: [] }, url);
        if (url === '/init/api/restore/find') return resp(200, { backups: sampleBackups() }, url);
        if (url === '/init/api/restore/start') return resp(409, { reason_code: code }, url);
        throw new Error(`unexpected fetch ${url}`);
      });
      await bootByoPicker(env);
      const expectedCopy = env.sandbox.JournalI18n.render(keyId);
      const stateBefore = stateCalls;
      env.doc.getElementById('restore-start').click();
      await env.flush();

      assert.strictEqual(env.doc.getElementById('restore-choose').hidden, true, `byo ${code}: hides picker`);
      assert.strictEqual(env.doc.getElementById('restore-find').hidden, false, `byo ${code}: shows restore-find`);
      assert.strictEqual(stateCalls - stateBefore, 1, `byo ${code}: refreshes state once`);
      assert.strictEqual(env.doc.getElementById('restore-error').textContent, expectedCopy, `byo ${code}: catalog copy`);
    }

    // 5. Recovery mode via watcher before hosted/choose rejects suppresses picker-only copy and
    //    keeps #setup-restore and #restore-choose hidden.
    for (const [code, keyId] of Object.entries(pickerKeys)) {
      let resolveChoose;
      let serveRecovery = false;
      const env = createRealHeadRestoreEnv(async (url, _opts, resp) => {
        if (url === '/init/api/state') {
          return resp(200, serveRecovery ? pendingHostedRecoveryState() : readyState(), url);
        }
        if (url === '/init/api/local-capability') return resp(200, { overall: 'ok', checks: [] }, url);
        if (url === '/init/api/restore/hosted/prepare') return resp(200, { capability: 'cap-1' }, url);
        if (url === '/init/api/restore/hosted/key') return resp(200, { portal_url: 'https://services.solstone.app/enable/backup?n=1' }, url);
        if (url === '/init/api/restore/hosted/arm') return resp(200, { ok: true }, url);
        if (url === '/init/api/restore/hosted/activate') return resp(200, { ok: true }, url);
        if (url === '/init/api/restore/status') return resp(200, { operation: { kind: 'restore_hosted', phase: 'choose_backup' } }, url);
        if (url === '/init/api/restore/hosted/backups') return resp(200, { backups: sampleBackups() }, url);
        if (url === '/init/api/restore/hosted/choose') {
          return await new Promise(resolve => {
            resolveChoose = () => resolve(resp(409, { reason_code: code }, url));
          });
        }
        throw new Error(`unexpected fetch ${url}`);
      });
      await bootHostedPicker(env);
      const pickerCopy = env.sandbox.JournalI18n.render(keyId);
      serveRecovery = true;
      env.doc.getElementById('restore-start').click();
      await env.flush();
      await env.advance(1000);
      assert.strictEqual(env.doc.getElementById('setup-recovery').hidden, false);
      assert.strictEqual(env.doc.getElementById('setup-restore').hidden, true);
      resolveChoose();
      await env.flush();

      assert.strictEqual(env.doc.getElementById('setup-recovery').hidden, false);
      assert.strictEqual(env.doc.getElementById('setup-restore').hidden, true);
      assert.strictEqual(env.doc.getElementById('restore-choose').hidden, true);
      const recErr = env.doc.getElementById('recovery-error');
      assert.strictEqual(recErr.hidden, false);
      assert.strictEqual(recErr.textContent, genericFallbackText);
      assert.notStrictEqual(recErr.textContent, pickerCopy);
    }

    // 6. Recovery mode via pollHostedRestore() also suppresses picker-only copy.
    for (const [code, keyId] of Object.entries(pickerKeys)) {
      const env = createRealHeadRestoreEnv(async (url, _opts, resp) => {
        if (url === '/init/api/state') return resp(200, pendingHostedRecoveryState(), url);
        if (url === '/init/api/local-capability') return resp(200, { overall: 'ok', checks: [] }, url);
        if (url === '/init/api/restore/hosted/prepare') return resp(200, { capability: 'cap-1' }, url);
        if (url === '/init/api/restore/hosted/key') return resp(200, { portal_url: 'https://services.solstone.app/enable/backup?n=1' }, url);
        if (url === '/init/api/restore/hosted/arm') return resp(200, { ok: true }, url);
        if (url === '/init/api/restore/hosted/activate') return resp(200, { ok: true }, url);
        if (url === '/init/api/restore/status') return resp(200, { operation: { kind: 'restore_hosted', phase: 'choose_backup' } }, url);
        if (url === '/init/api/restore/hosted/backups') return resp(200, { backups: sampleBackups() }, url);
        if (url === '/init/api/restore/hosted/choose') return resp(409, { reason_code: code }, url);
        throw new Error(`unexpected fetch ${url}`);
      });
      await env.boot();
      const pickerCopy = env.sandbox.JournalI18n.render(keyId);
      env.doc.getElementById('recovery-key').value = 'TEST-RECOVERY-KEY';
      env.doc.getElementById('recovery-sign-in').click();
      await env.flush();
      await env.advance(1000);

      assert.strictEqual(env.doc.getElementById('setup-recovery').hidden, false);
      assert.strictEqual(env.doc.getElementById('setup-restore').hidden, true);
      const recErr = env.doc.getElementById('recovery-error');
      assert.strictEqual(recErr.hidden, false);
      assert.strictEqual(recErr.textContent, genericFallbackText);
      assert.notStrictEqual(recErr.textContent, pickerCopy);
    }

    // 7. showRecovery(state) hides #setup-restore if an async runInitialStateRead() resolves with
    //    freshState.recovery after restoreFailed() leaves #setup-restore visible.
    {
      let deferNextState = false;
      let resolveDeferredState;
      const env = createRealHeadRestoreEnv(async (url, _opts, resp) => {
        if (url === '/init/api/state') {
          if (deferNextState) {
            deferNextState = false;
            return await new Promise(resolve => {
              resolveDeferredState = () => resolve(resp(200, pendingHostedRecoveryState(), url));
            });
          }
          return resp(200, readyState(), url);
        }
        if (url === '/init/api/local-capability') return resp(200, { overall: 'ok', checks: [] }, url);
        if (url === '/init/api/restore/hosted/prepare') return resp(200, { capability: 'cap-1' }, url);
        if (url === '/init/api/restore/hosted/key') return resp(200, { portal_url: 'https://services.solstone.app/enable/backup?n=1' }, url);
        if (url === '/init/api/restore/hosted/arm') return resp(200, { ok: true }, url);
        if (url === '/init/api/restore/hosted/activate') return resp(200, { ok: true }, url);
        if (url === '/init/api/restore/status') return resp(200, { operation: { kind: 'restore_hosted', phase: 'choose_backup' } }, url);
        if (url === '/init/api/restore/hosted/backups') return resp(200, { backups: sampleBackups() }, url);
        if (url === '/init/api/restore/hosted/choose') {
          deferNextState = true;
          return resp(409, { reason_code: 'restore_source_mismatch' }, url);
        }
        throw new Error(`unexpected fetch ${url}`);
      });
      await bootHostedPicker(env);
      env.doc.getElementById('restore-start').click();
      await env.flush();
      assert.strictEqual(env.doc.getElementById('setup-restore').hidden, false);
      assert.strictEqual(env.doc.getElementById('setup-recovery').hidden, true);
      assert.strictEqual(typeof resolveDeferredState, 'function');
      resolveDeferredState();
      await env.flush();
      assert.strictEqual(env.doc.getElementById('setup-recovery').hidden, false);
      assert.strictEqual(env.doc.getElementById('setup-restore').hidden, true);
    }

    // 8. Back leaving #restore clears only that fragment on successful exit (untouched Back,
    //    touched Back after abandonRestore, and interrupted recovery #recovery-back), preserves
    //    unrelated query/hash parts, keeps failed abandon on screen without clearing #restore,
    //    and re-booting at the reload URL lands in ordinary setup instead of reopening restore.
    {
      const assertReloadEntersOrdinarySetup = async (nextUrl, label) => {
        const reloaded = createRealHeadRestoreEnv(async (url, _opts, resp) => {
          if (url === '/init/api/state') return resp(200, readyState(), url);
          if (url === '/init/api/local-capability') return resp(200, { overall: 'ok', checks: [] }, url);
          throw new Error(`unexpected fetch on reload ${url}`);
        }, { url: nextUrl });
        await reloaded.boot();
        assert.strictEqual(reloaded.doc.getElementById('setup-restore').hidden, true, `${label}: restore stays closed after reload`);
        assert.strictEqual(reloaded.doc.getElementById('setup-thinking').hidden, false, `${label}: ordinary setup opens after reload`);
      };

      // 8a. Untouched Back from /init?keep=1#restore clears #restore before reload and never calls abandon.
      {
        const calls = [];
        const env = createRealHeadRestoreEnv(async (url, _opts, resp) => {
          calls.push(url);
          if (url === '/init/api/state') return resp(200, readyState(), url);
          if (url === '/init/api/local-capability') return resp(200, { overall: 'ok', checks: [] }, url);
          throw new Error(`unexpected fetch ${url}`);
        }, { url: 'http://127.0.0.1:42791/init?keep=1#restore' });
        assert.strictEqual(env.doc.getElementById('setup-restore').hidden, false);
        assert.strictEqual(env.doc.activeElement, env.doc.getElementById('restore-heading'));
        await env.boot();
        env.doc.getElementById('restore-back').click();
        await env.flush();
        assert.strictEqual(calls.some(u => u.startsWith('/init/api/restore/')), false);
        assert.deepStrictEqual(env.replaceStateCalls, ['http://127.0.0.1:42791/init?keep=1']);
        assert.deepStrictEqual(env.reloadedUrls, ['http://127.0.0.1:42791/init?keep=1']);
        assert.strictEqual(env.sandbox.location.hash, '');
        assert.strictEqual(env.sandbox.location.search, '?keep=1');
        await assertReloadEntersOrdinarySetup(env.reloadedUrls[0], 'untouched #restore');
      }

      // 8b. Touched Back from /init?keep=1#restore: best-effort hosted/cancel failure is swallowed,
      //     successful abandon clears #restore before reload; failed abandon keeps #restore and stays put.
      {
        const touchHosted = async (env) => {
          await env.boot();
          env.doc.querySelector('input[value="operated"]').click();
          env.doc.getElementById('restore-hosted-key').value = 'TEST-RECOVERY-KEY';
          env.doc.getElementById('restore-sign-in').click();
          await env.flush();
          await env.advance(1000);
          assert.strictEqual(env.doc.getElementById('restore-choose').hidden, false);
        };

        const posted = [];
        const okEnv = createRealHeadRestoreEnv(async (url, opts, resp) => {
          if (url.startsWith('/init/api/restore/')) posted.push([url, opts.body ? JSON.parse(opts.body) : null]);
          if (url === '/init/api/state') return resp(200, readyState(), url);
          if (url === '/init/api/local-capability') return resp(200, { overall: 'ok', checks: [] }, url);
          if (url === '/init/api/restore/hosted/prepare') return resp(200, { capability: 'cap-back' }, url);
          if (url === '/init/api/restore/hosted/key') return resp(200, { portal_url: 'https://services.solstone.app/enable/backup?n=1' }, url);
          if (url === '/init/api/restore/hosted/arm' || url === '/init/api/restore/hosted/activate') return resp(200, { ok: true }, url);
          if (url === '/init/api/restore/status') return resp(200, { operation: { kind: 'restore_hosted', phase: 'choose_backup' } }, url);
          if (url === '/init/api/restore/hosted/backups') return resp(200, { backups: sampleBackups() }, url);
          if (url === '/init/api/restore/hosted/cancel') return resp(500, { reason_code: 'broker_error' }, url);
          if (url === '/init/api/restore/abandon') return resp(200, { ok: true }, url);
          throw new Error(`unexpected fetch ${url}`);
        }, { url: 'http://127.0.0.1:42791/init?keep=1#restore' });
        await touchHosted(okEnv);
        okEnv.doc.getElementById('restore-back').click();
        await okEnv.flush();
        assert.ok(posted.some(([u, b]) => u === '/init/api/restore/hosted/cancel' && b.capability === 'cap-back'));
        assert.ok(posted.some(([u]) => u === '/init/api/restore/abandon'));
        assert.deepStrictEqual(okEnv.replaceStateCalls, ['http://127.0.0.1:42791/init?keep=1']);
        assert.deepStrictEqual(okEnv.reloadedUrls, ['http://127.0.0.1:42791/init?keep=1']);
        await assertReloadEntersOrdinarySetup(okEnv.reloadedUrls[0], 'touched #restore abandon ok');

        // Failed abandon: error rendered, no reload, no replaceState, #restore preserved.
        const failEnv = createRealHeadRestoreEnv(async (url, _opts, resp) => {
          if (url === '/init/api/state') return resp(200, readyState(), url);
          if (url === '/init/api/local-capability') return resp(200, { overall: 'ok', checks: [] }, url);
          if (url === '/init/api/restore/hosted/prepare') return resp(200, { capability: 'cap-fail' }, url);
          if (url === '/init/api/restore/hosted/key') return resp(200, { portal_url: 'https://services.solstone.app/enable/backup?n=1' }, url);
          if (url === '/init/api/restore/hosted/arm' || url === '/init/api/restore/hosted/activate') return resp(200, { ok: true }, url);
          if (url === '/init/api/restore/status') return resp(200, { operation: { kind: 'restore_hosted', phase: 'choose_backup' } }, url);
          if (url === '/init/api/restore/hosted/backups') return resp(200, { backups: sampleBackups() }, url);
          if (url === '/init/api/restore/hosted/cancel') return resp(200, { ok: true }, url);
          if (url === '/init/api/restore/abandon') return resp(409, { reason_code: 'restore_failed', error_text: 'synthetic: abandon refused' }, url);
          throw new Error(`unexpected fetch ${url}`);
        }, { url: 'http://127.0.0.1:42791/init?keep=1#restore' });
        await touchHosted(failEnv);
        failEnv.doc.getElementById('restore-back').click();
        await failEnv.flush();
        assert.strictEqual(failEnv.getReloadCount(), 0);
        assert.deepStrictEqual(failEnv.replaceStateCalls, []);
        assert.deepStrictEqual(failEnv.replacedUrls, []);
        assert.strictEqual(failEnv.sandbox.location.href, 'http://127.0.0.1:42791/init?keep=1#restore');
        assert.strictEqual(failEnv.sandbox.location.hash, '#restore');
        assert.strictEqual(failEnv.doc.getElementById('setup-restore').hidden, false);
        assert.strictEqual(failEnv.doc.getElementById('restore-error').hidden, false);
        assert.ok(failEnv.doc.getElementById('restore-error').textContent.length > 0);

        // If replaceState throws after abandon succeeds, leaveRestore falls back to location.replace
        // cleanly without surfacing a false restore error.
        const fallbackEnv = createRealHeadRestoreEnv(async (url, _opts, resp) => {
          if (url === '/init/api/state') return resp(200, readyState(), url);
          if (url === '/init/api/local-capability') return resp(200, { overall: 'ok', checks: [] }, url);
          if (url === '/init/api/restore/hosted/prepare') return resp(200, { capability: 'cap-fb' }, url);
          if (url === '/init/api/restore/hosted/key') return resp(200, { portal_url: 'https://services.solstone.app/enable/backup?n=1' }, url);
          if (url === '/init/api/restore/hosted/arm' || url === '/init/api/restore/hosted/activate') return resp(200, { ok: true }, url);
          if (url === '/init/api/restore/status') return resp(200, { operation: { kind: 'restore_hosted', phase: 'choose_backup' } }, url);
          if (url === '/init/api/restore/hosted/backups') return resp(200, { backups: sampleBackups() }, url);
          if (url === '/init/api/restore/hosted/cancel') return resp(200, { ok: true }, url);
          if (url === '/init/api/restore/abandon') return resp(200, { ok: true }, url);
          throw new Error(`unexpected fetch ${url}`);
        }, { url: 'http://127.0.0.1:42791/init?keep=1#restore', throwOnReplaceState: true });
        await touchHosted(fallbackEnv);
        fallbackEnv.doc.getElementById('restore-back').click();
        await fallbackEnv.flush();
        assert.strictEqual(fallbackEnv.getReloadCount(), 0);
        assert.deepStrictEqual(fallbackEnv.replacedUrls, ['http://127.0.0.1:42791/init?keep=1']);
        assert.strictEqual(fallbackEnv.doc.getElementById('restore-error').hidden, true);
        await assertReloadEntersOrdinarySetup(fallbackEnv.replacedUrls[0], 'replaceState throw fallback');
      }

      // 8c. Interrupted recovery (#recovery-back) opened via /init?keep=1#restore:
      //     successful abandon clears #restore before reload; failed abandon stays in recovery with #restore intact.
      {
        const okRec = createRealHeadRestoreEnv(async (url, _opts, resp) => {
          if (url === '/init/api/state') return resp(200, pendingHostedRecoveryState(), url);
          if (url === '/init/api/restore/status') return resp(200, { operation: null }, url);
          if (url === '/init/api/restore/abandon') return resp(200, { ok: true }, url);
          throw new Error(`unexpected fetch ${url}`);
        }, { url: 'http://127.0.0.1:42791/init?keep=1#restore' });
        await okRec.boot();
        assert.strictEqual(okRec.doc.getElementById('setup-recovery').hidden, false);
        assert.strictEqual(okRec.doc.getElementById('recovery-back').hidden, false);
        okRec.doc.getElementById('recovery-back').click();
        await okRec.flush();
        assert.deepStrictEqual(okRec.replaceStateCalls, ['http://127.0.0.1:42791/init?keep=1']);
        assert.deepStrictEqual(okRec.reloadedUrls, ['http://127.0.0.1:42791/init?keep=1']);
        await assertReloadEntersOrdinarySetup(okRec.reloadedUrls[0], 'recovery-back abandon ok');

        const failRec = createRealHeadRestoreEnv(async (url, _opts, resp) => {
          if (url === '/init/api/state') return resp(200, pendingHostedRecoveryState(), url);
          if (url === '/init/api/restore/status') return resp(200, { operation: null }, url);
          if (url === '/init/api/restore/abandon') return resp(409, { reason_code: 'restore_failed', error_text: 'synthetic: busy' }, url);
          throw new Error(`unexpected fetch ${url}`);
        }, { url: 'http://127.0.0.1:42791/init?keep=1#restore' });
        await failRec.boot();
        failRec.doc.getElementById('recovery-back').click();
        await failRec.flush();
        assert.strictEqual(failRec.getReloadCount(), 0);
        assert.deepStrictEqual(failRec.replaceStateCalls, []);
        assert.strictEqual(failRec.sandbox.location.href, 'http://127.0.0.1:42791/init?keep=1#restore');
        assert.strictEqual(failRec.doc.getElementById('setup-recovery').hidden, false);
        assert.strictEqual(failRec.doc.getElementById('recovery-error').hidden, false);
      }

      // 8d. Without #restore (no fragment or unrelated #other): Back leaves URL/hash untouched and reloads directly.
      for (const startUrl of [
        'http://127.0.0.1:42791/init?keep=1',
        'http://127.0.0.1:42791/init?keep=1#other',
      ]) {
        // Untouched Back
        const untouched = createRealHeadRestoreEnv(async (url, _opts, resp) => {
          if (url === '/init/api/state') return resp(200, readyState(), url);
          if (url === '/init/api/local-capability') return resp(200, { overall: 'ok', checks: [] }, url);
          throw new Error(`unexpected fetch ${url}`);
        }, { url: startUrl });
        await untouched.boot();
        assert.strictEqual(untouched.doc.getElementById('setup-restore').hidden, true, `${startUrl}: starts in ordinary setup`);
        untouched.doc.getElementById('restore-door').click();
        assert.strictEqual(untouched.doc.getElementById('setup-restore').hidden, false);
        untouched.doc.getElementById('restore-back').click();
        await untouched.flush();
        assert.deepStrictEqual(untouched.replaceStateCalls, [], `${startUrl}: untouched never calls replaceState`);
        assert.deepStrictEqual(untouched.reloadedUrls, [startUrl], `${startUrl}: untouched reloads exact URL`);

        // Touched Back
        const touched = createRealHeadRestoreEnv(async (url, _opts, resp) => {
          if (url === '/init/api/state') return resp(200, readyState(), url);
          if (url === '/init/api/local-capability') return resp(200, { overall: 'ok', checks: [] }, url);
          if (url === '/init/api/restore/hosted/prepare') return resp(200, { capability: 'cap-u' }, url);
          if (url === '/init/api/restore/hosted/key') return resp(200, { portal_url: 'https://services.solstone.app/enable/backup?n=1' }, url);
          if (url === '/init/api/restore/hosted/arm' || url === '/init/api/restore/hosted/activate') return resp(200, { ok: true }, url);
          if (url === '/init/api/restore/status') return resp(200, { operation: { kind: 'restore_hosted', phase: 'choose_backup' } }, url);
          if (url === '/init/api/restore/hosted/backups') return resp(200, { backups: sampleBackups() }, url);
          if (url === '/init/api/restore/hosted/cancel') return resp(200, { ok: true }, url);
          if (url === '/init/api/restore/abandon') return resp(200, { ok: true }, url);
          throw new Error(`unexpected fetch ${url}`);
        }, { url: startUrl });
        await bootHostedPicker(touched);
        touched.doc.getElementById('restore-back').click();
        await touched.flush();
        assert.deepStrictEqual(touched.replaceStateCalls, [], `${startUrl}: touched never calls replaceState`);
        assert.deepStrictEqual(touched.reloadedUrls, [startUrl], `${startUrl}: touched reloads exact URL`);
      }
    }
  }

  // OWNER NAME ON STEP 3 (PRE-FILL, VALIDATION, SAVE ORDER, CONFLICT, RESTORE, LOCKED-MARK RESUME)
  {
    const unconfirmedState = (overrides = {}) => ({
      ...defaultState(),
      identity_name: 'Jane Doe',
      identity_preferred: 'jdoe',
      identity: { name: 'Jane Doe', suggested_name: 'Jane Doe', confirmed: false, has_valid_name: true },
      mark: { state: 'proposed', proposal_id: 'P1', render: makeMark(['alpha', 'beta']) },
      ...overrides,
    });

    // 1. Pre-fills OS-guessed name, preserves edited draft across polls, clears error on input,
    //    rejects empty locally & server 400 owner_name_* without calling commit_mark,
    //    then calls save_name BEFORE commit_mark and preserves name on proposal_conflict.
    {
      const env = createPageEnvironment(markup, scriptCode);
      env.boot();
      await settle();
      env.nextPending('/init/api/state').resolve(unconfirmedState({
        downloads: { thinking: { state: 'idle' }, speech: { state: 'downloading', attempt_id: 's1', bytes_done: 1, bytes_total: 10 } }
      }));
      await settle();

      const input = env.doc.getElementById('setup-name');
      const errEl = env.doc.getElementById('name-error');
      const contBtn = env.doc.getElementById('mark-continue');
      assert.strictEqual(input.value, 'Jane Doe');
      assert.strictEqual(contBtn.disabled, false);

      // Edit draft and verify poll does not overwrite it.
      input.value = '   ';
      for (const fn of input.listeners.input || []) fn({ target: input });
      env.advanceTime(1000);
      env.nextPending('/init/api/state').resolve(unconfirmedState());
      await settle();
      assert.strictEqual(input.value, '   ');
      assert.strictEqual(contBtn.disabled, false);

      // Empty submit shows inline error client-side, focuses input, never sends save_name/commit_mark.
      contBtn.click();
      await settle();
      assert.strictEqual(errEl.hidden, false);
      assert.strictEqual(errEl.textContent, stubCopy.name.error_required);
      assert.strictEqual(input.getAttribute('aria-invalid'), 'true');
      assert.strictEqual(input.getAttribute('aria-describedby'), 'name-error name-help');
      assert.strictEqual(env.doc.activeElement, input);
      assert.strictEqual(env.allRequests.filter(r => r.url === '/init/api/action').length, 0);

      // Typing clears error and ARIA state.
      input.value = '~/bad';
      for (const fn of input.listeners.input || []) fn({ target: input });
      assert.strictEqual(errEl.hidden, true);
      assert.strictEqual(input.getAttribute('aria-invalid'), 'false');
      assert.strictEqual(input.getAttribute('aria-describedby'), 'name-help');

      // Non-empty invalid name goes to save_name; server 400 displays in #name-error and skips commit_mark.
      contBtn.click();
      await settle();
      const badSave = env.nextPending('/init/api/action');
      assert.deepStrictEqual(JSON.parse(badSave.opts.body), { action: 'save_name', name: '~/bad' });
      badSave.reject({ reasonCode: 'owner_name_path', rawDetail: stubCopy.name.error_path });
      await settle();
      assert.strictEqual(errEl.hidden, false);
      assert.strictEqual(errEl.textContent, stubCopy.name.error_path);
      assert.strictEqual(input.getAttribute('aria-invalid'), 'true');
      assert.strictEqual(env.doc.activeElement, input);
      assert.strictEqual(
        env.allRequests.filter(r => r.opts && r.opts.body && JSON.parse(r.opts.body).action === 'commit_mark').length,
        0
      );

      // Valid name sends save_name BEFORE commit_mark; proposal_conflict preserves edited name across refresh.
      input.value = 'Jane';
      for (const fn of input.listeners.input || []) fn({ target: input });
      contBtn.click();
      await settle();
      const goodSave = env.nextPending('/init/api/action');
      assert.deepStrictEqual(JSON.parse(goodSave.opts.body), { action: 'save_name', name: 'Jane' });
      goodSave.resolve({
        ...unconfirmedState(),
        identity_name: 'Jane',
        identity_preferred: 'Jane',
        identity: { name: 'Jane', suggested_name: null, confirmed: true, has_valid_name: true },
      });
      await settle();
      const commitReq = env.nextPending('/init/api/action');
      assert.deepStrictEqual(JSON.parse(commitReq.opts.body), { action: 'commit_mark', proposal_id: 'P1' });
      commitReq.reject({ reasonCode: 'proposal_conflict', rawDetail: 'mark rotated' });
      await settle();
      env.nextPending('/init/api/state').resolve({
        ...defaultState(),
        identity_name: 'Jane',
        identity_preferred: 'Jane',
        identity: { name: 'Jane', suggested_name: null, confirmed: true, has_valid_name: true },
        mark: { state: 'proposed', proposal_id: 'P2', render: makeMark(['gamma', 'delta']) },
      });
      await settle();
      assert.strictEqual(input.value, 'Jane');
      assert.strictEqual(env.doc.getElementById('setup-thinking').hidden, true);
    }

    // 2. Restore door works with empty name without triggering name validation.
    {
      const env = createPageEnvironment(markup, scriptCode);
      env.boot();
      await settle();
      env.nextPending('/init/api/state').resolve(unconfirmedState({
        identity_name: '',
        identity_preferred: '',
        identity: { name: '', suggested_name: null, confirmed: false, has_valid_name: false },
        remaining_required_steps: ['mark', 'name', 'thinking'],
      }));
      await settle();
      assert.strictEqual(env.doc.getElementById('setup-name').value, '');
      env.doc.getElementById('restore-door').click();
      await settle();
      assert.strictEqual(env.doc.getElementById('setup-restore').hidden, false);
      assert.strictEqual(env.doc.getElementById('name-error').hidden, true);
    }

    // 3. Locked mark + unconfirmed name (including unavailable mark.render) keeps #setup-mark open
    //    with #mark-continue enabled, hides try-another/permanence/restore, and advances on save_name alone.
    {
      const env = createPageEnvironment(markup, scriptCode);
      env.boot();
      await settle();
      env.nextPending('/init/api/state').resolve({
        ...defaultState(),
        identity_name: '',
        identity_preferred: '',
        identity: { name: '', suggested_name: null, confirmed: false, has_valid_name: false },
        mark: { state: 'locked', proposal_id: 'P_locked', render: null },
        remaining_required_steps: ['name', 'thinking'],
      });
      await settle();
      assert.strictEqual(env.doc.getElementById('setup-mark').hidden, false);
      assert.strictEqual(env.doc.getElementById('setup-thinking').hidden, true);
      assert.strictEqual(env.doc.getElementById('mark-try-another').hidden, true);
      assert.strictEqual(env.doc.getElementById('mark-permanence').hidden, true);
      assert.strictEqual(env.doc.getElementById('restore-door').hidden, true);
      assert.strictEqual(env.doc.getElementById('mark-continue').disabled, false);

      // During locked-mark resume #name-help is hidden and #mark-help holds the name help copy;
      // aria-describedby must reference mark-help rather than the hidden name-help.
      const input = env.doc.getElementById('setup-name');
      assert.strictEqual(env.doc.getElementById('name-help').hidden, true);
      assert.strictEqual(input.getAttribute('aria-describedby'), 'mark-help');
      env.doc.getElementById('mark-continue').click();
      await settle();
      assert.strictEqual(input.getAttribute('aria-invalid'), 'true');
      assert.strictEqual(input.getAttribute('aria-describedby'), 'name-error mark-help');

      input.value = 'Grace';
      for (const fn of input.listeners.input || []) fn({ target: input });
      assert.strictEqual(input.getAttribute('aria-describedby'), 'mark-help');
      env.doc.getElementById('mark-continue').click();
      await settle();
      const saveReq = env.nextPending('/init/api/action');
      assert.deepStrictEqual(JSON.parse(saveReq.opts.body), { action: 'save_name', name: 'Grace' });
      saveReq.resolve({
        ...defaultState(),
        identity_name: 'Grace',
        identity_preferred: 'Grace',
        identity: { name: 'Grace', suggested_name: null, confirmed: true, has_valid_name: true },
        mark: { state: 'locked', proposal_id: 'P_locked', render: null },
        remaining_required_steps: ['thinking'],
      });
      await settle();
      assert.strictEqual(env.doc.getElementById('setup-thinking').hidden, false);
      assert.strictEqual(env.doc.getElementById('setup-mark').hidden, true);
      const unavailable = env.doc.getElementById('journal-mark-display');
      assert.strictEqual(unavailable.querySelector('.mark-card').getAttribute('aria-label'), stubCopy.mark.unavailable_name);
      assert.ok(unavailable.textContent.includes(stubCopy.mark.unavailable_mark) && unavailable.textContent.includes(stubCopy.mark.unavailable));
      assert.strictEqual(
        env.allRequests.filter(r => r.opts && r.opts.body && JSON.parse(r.opts.body).action === 'commit_mark').length,
        0
      );
    }
  }

  console.log(`DOM ASSERTIONS: ${passedCases}/${executedCases} passed`);
}

main().catch(err => {
  console.error(err);
  process.exit(1);
});

async function main() {
  const manifestDir = process.argv[2];
  const setupCopyPath = process.argv[3];
  if (!manifestDir || !setupCopyPath) {
    console.error('Usage: node init_dom.js <crate-manifest-dir> <setup-copy.json>');
    process.exit(1);
  }
  await runTests(manifestDir, JSON.parse(fs.readFileSync(setupCopyPath, 'utf8')));
}
