// SPDX-License-Identifier: AGPL-3.0-only
// Copyright (c) 2026 sol pbc

// Support on the view contract, under plain Node: the real fragment and
// script, mounted through the dashboard's real view contract and read store,
// in a stand-in page. The report flow is the shell's; a case stands it in and
// counts what the button asks of it.
//
// Every compare of two elements is `assert.ok(a === b, …)`: a failing case
// reports a line, never a diff of the page.

require('../../../../tests/node/solstone-node-test-guard.js');
const assert = require('assert');
const fs = require('fs');
const path = require('path');
const vm = require('vm');
const { loadMoves } = require('../../solstone-core-convey-shell/tests/moves_dom.js');
const { loadWindowCatalog, portalEnglishNoticeLocales } = require('../../solstone-core-convey-shell/tests/journal_catalog_dom.js');

const crateDir = path.join(__dirname, '..');
const shellDir = path.join(crateDir, '../solstone-core-convey-shell/assets/static');
const VOID_TAGS = new Set(['br', 'hr', 'img', 'input', 'link', 'meta']);

let cases = 0;
async function test(name, fn) {
  try {
    await fn();
    cases += 1;
  } catch (error) {
    error.message = `${name}: ${error.message}`;
    throw error;
  }
}

class Target {
  constructor() { this.listeners = new Map(); }
  addEventListener(type, fn) {
    const list = this.listeners.get(type) || [];
    if (!list.includes(fn)) list.push(fn);
    this.listeners.set(type, list);
  }
  removeEventListener(type, fn) {
    this.listeners.set(type, (this.listeners.get(type) || []).filter((f) => f !== fn));
  }
  listenerCount() {
    let n = 0;
    this.listeners.forEach((list) => { n += list.length; });
    return n;
  }
  fire(event) {
    for (const fn of [...(this.listeners.get(event.type) || [])]) fn.call(this, event);
  }
}

class Element extends Target {
  constructor(doc, tag) {
    super();
    this.ownerDocument = doc;
    this.nodeType = 1;
    this.tagName = tag.toUpperCase();
    this.attrs = new Map();
    this.childNodes = [];
    this.parentNode = null;
    this.style = {};
  }
  get children() { return this.childNodes.filter((n) => n.nodeType === 1); }
  get parentElement() { return this.parentNode && this.parentNode.nodeType === 1 ? this.parentNode : null; }
  setAttribute(k, v) { this.attrs.set(k, String(v)); }
  getAttribute(k) { return this.attrs.has(k) ? this.attrs.get(k) : null; }
  hasAttribute(k) { return this.attrs.has(k); }
  removeAttribute(k) { this.attrs.delete(k); }
  get textContent() { return this.childNodes.map((n) => (n.nodeType === 3 ? n.data : n.textContent)).join(''); }
  set textContent(v) { this.replaceChildren(); if (String(v ?? '')) this.appendChild({ nodeType: 3, data: String(v) }); }
  appendChild(node) { node.parentNode = this; this.childNodes.push(node); return node; }
  replaceChildren() { this.childNodes.forEach((n) => { n.parentNode = null; }); this.childNodes = []; }
  // Walked in a loop, not a closure: while the engine compiles a closure in
  // the background it keeps the closure's matches, and through `parentNode`
  // the tree they came from.
  querySelectorAll(selector) {
    const attr = /^\[([^\]]+)\]$/.exec(selector)?.[1];
    const out = [];
    const pending = [this];
    while (pending.length) {
      const el = pending.pop();
      if (el !== this && (attr ? el.hasAttribute(attr) : el.tagName === selector.toUpperCase())) out.push(el);
      const kids = el.children;
      for (let i = kids.length - 1; i >= 0; i -= 1) pending.push(kids[i]);
    }
    return out;
  }
  querySelector(selector) { return this.querySelectorAll(selector)[0] || null; }
  find(id) {
    for (const child of this.children) {
      if (child.getAttribute('id') === id) return child;
      const deeper = child.find(id);
      if (deeper) return deeper;
    }
    return null;
  }
  click() {
    const event = { type: 'click', target: this, button: 0 };
    for (let at = this; at; at = at.parentNode) at.fire(event);
  }
}

// Enough of a parser for the fragment's own markup.
function parseInto(doc, parent, html) {
  const stack = [parent];
  const re = /<!--[\s\S]*?-->|<(style|script)\b[^>]*>[\s\S]*?<\/\1>|<\/([a-zA-Z0-9]+)\s*>|<([a-zA-Z][a-zA-Z0-9-]*)((?:\s+[^\s=>]+(?:=(?:"[^"]*"|'[^']*'|[^\s>]+))?)*)\s*\/?>|([^<]+)/g;
  let m;
  while ((m = re.exec(html))) {
    const top = stack[stack.length - 1];
    if (m[0].startsWith('<!--') || m[1]) continue;
    if (m[2]) {
      while (stack.length > 1 && stack.pop().tagName !== m[2].toUpperCase()) {}
      continue;
    }
    if (m[3]) {
      const el = new Element(doc, m[3]);
      const attrRe = /([^\s=>]+)(?:=("[^"]*"|'[^']*'|[^\s>]+))?/g;
      let a;
      while ((a = attrRe.exec(m[4] || ''))) {
        let v = a[2] === undefined ? '' : a[2];
        if (/^["']/.test(v)) v = v.slice(1, -1);
        el.setAttribute(a[1], v);
      }
      top.appendChild(el);
      if (!VOID_TAGS.has(m[3].toLowerCase())) stack.push(el);
      continue;
    }
    if (m[5] && m[5].trim()) top.appendChild({ nodeType: 3, data: m[5] });
  }
}

function makePage(env, { lang = null } = {}) {
  const doc = new Target();
  doc.documentElement = new Element(doc, 'html');
  if (lang) doc.documentElement.lang = lang;
  doc.body = new Element(doc, 'body');
  doc.documentElement.appendChild(doc.body);
  doc.title = 'support - journal';
  doc.createElement = (tag) => new Element(doc, tag);
  doc.getElementById = (id) => doc.documentElement.find(id);
  const window = new Target();
  const errors = [];
  window.document = doc;
  window.location = { href: 'http://journal.test/app/support/', pathname: '/app/support/', search: '', hash: '' };
  window.logError = (error, context) => { errors.push({ error, context }); };
  const main = new Element(doc, 'main');
  main.setAttribute('id', 'main-content');
  doc.body.appendChild(main);
  const context = vm.createContext({
    window, document: doc, location: window.location,
    URL, AbortController, AbortSignal, DOMException, Map, Set, Promise, WeakMap,
    console, Math, Number, String, Object, Array, Boolean, Date, JSON, Error, TypeError, RegExp, Symbol,
    setTimeout: env.setTimeout || setTimeout, clearTimeout,
  });
  if (lang) loadWindowCatalog(context);
  vm.runInContext(fs.readFileSync(path.join(shellDir, 'store.js'), 'utf8'), context);
  loadMoves(context);
  vm.runInContext(fs.readFileSync(path.join(shellDir, 'views.js'), 'utf8'), context);
  const page = {
    window, doc, main, errors,
    reports: [],
    windowKeys: () => Object.keys(window).sort(),
    // The shell's report flow, once its part of the shell has loaded.
    loadReportFlow() {
      window.convey = window.convey || {};
      window.convey.reportError = (context) => { page.reports.push(context); };
    },
    loadScript() { vm.runInContext(env.script, context, { filename: 'support.js' }); },
    // The router's place(): the fragment's markup, scripts and styles out.
    place() {
      main.replaceChildren();
      parseInto(doc, main, env.workspace);
    },
    async mount(name = 'support') {
      page.ready = [];
      page.view = await window.SolViews.mount(name, { reportReady: (s) => page.ready.push(s) });
      return page.view;
    },
    button: () => doc.getElementById('make-report'),
  };
  return page;
}

(async () => {
  const workspace = fs.readFileSync(path.join(crateDir, 'assets/workspace.html'), 'utf8');
  const script = fs.readFileSync(path.join(crateDir, 'assets/static/support.js'), 'utf8');
  const env = { workspace, script };

  await test('the fragment declares the contract and starts no read', async () => {
    assert.ok(workspace.includes('<!-- view-contract -->'), 'the view-contract marker');
    assert.ok(!workspace.includes('first-read:'), 'no first read');
  });

  await test('the script only registers: nothing listens, reports or is added to the page at load', async () => {
    const p = makePage(env);
    p.loadReportFlow();
    p.place();
    const keys = p.windowKeys();
    const listeners = p.window.listenerCount() + p.doc.listenerCount();
    p.loadScript();
    assert.deepStrictEqual(p.windowKeys(), keys, 'no global at load');
    assert.strictEqual(p.button().listenerCount(), 0, 'no listener on the button at load');
    assert.strictEqual(p.window.listenerCount() + p.doc.listenerCount(), listeners, 'no page listener at load');
    assert.strictEqual(p.window.SolViews.registered('support'), true, 'it registers');
    p.button().click();
    assert.strictEqual(p.reports.length, 0, 'the button does nothing before a mount');
  });

  await test('after an in-page mount the button opens the report flow, once a press', async () => {
    const p = makePage(env);
    p.loadReportFlow();
    p.loadScript();
    // Another contract view was on the page first.
    p.window.SolViews.register('home', { mount() {} });
    await p.mount('home');
    p.place();
    await p.mount();
    assert.deepStrictEqual(p.ready, ['content'], 'ready as content at mount');
    p.button().click();
    assert.strictEqual(p.reports.length, 1, 'one report flow');
    assert.strictEqual(p.reports[0].source, 'support-page', 'as the support page');
    assert.deepStrictEqual(Object.keys(p.reports[0]), ['source'], 'and nothing else');
    assert.strictEqual(p.errors.length, 0, 'no error');
    assert.ok(p.view.ctx.kept, 'its place is kept');
    assert.strictEqual(p.button().getAttribute('data-place-part'), 'report', 'and the button takes focus back');
  });

  await test('dispose takes the listener back, and a second mount in the same document listens once', async () => {
    const p = makePage(env);
    p.loadReportFlow();
    p.loadScript();
    p.place();
    const keys = p.windowKeys();
    await p.mount();
    const first = p.button();
    const view = p.view;
    p.window.SolViews.dispose();
    assert.deepStrictEqual(JSON.parse(JSON.stringify(view.ctx.held())), { listeners: 0, timeouts: 0, intervals: 0, observers: 0, undo: 0, bodyClasses: 0, reads: 0 });
    assert.strictEqual(first.listenerCount(), 0, 'the button keeps no listener');
    assert.deepStrictEqual(p.windowKeys(), keys, 'no global stays');
    p.place();
    await p.mount();
    assert.ok(p.button() !== first, 'the new mount has its own markup');
    p.button().click();
    assert.strictEqual(p.reports.length, 1, 'one press, one report flow');
  });

  // The shell's second file, held back: `come()` lets it in, `fail()` ends it.
  const holdRest = (p) => {
    const held = { asked: 0 };
    p.window.loadShellRest = () => {
      held.asked += 1;
      return new Promise((resolve) => {
        held.come = () => { p.loadReportFlow(); resolve(true); return settle(); };
        held.fail = () => { resolve(false); return settle(); };
      });
    };
    return held;
  };
  const settle = () => new Promise((resolve) => setImmediate(resolve));

  await test('a press before the report flow is here waits for it, and presses meanwhile count once', async () => {
    const p = makePage(env);
    const rest = holdRest(p);
    p.loadScript();
    p.place();
    await p.mount();
    p.button().click();
    p.button().click();
    await settle();
    assert.strictEqual(p.reports.length, 0, 'nothing opens yet');
    assert.strictEqual(rest.asked, 1, 'the file is asked for once');
    assert.strictEqual(p.button().getAttribute('aria-busy'), 'true', 'the button says it is at it');
    await rest.come();
    assert.strictEqual(p.reports.length, 1, 'one report flow');
    assert.strictEqual(p.button().hasAttribute('aria-busy'), false, 'and is itself again');
    p.button().click();
    assert.strictEqual(p.reports.length, 2, 'the next press opens it at once');
    assert.strictEqual(rest.asked, 1, 'without asking for the file');
    assert.strictEqual(p.errors.length, 0, 'no error');
  });

  await test('a report flow that does not come leaves a button that can be pressed again', async () => {
    const p = makePage(env);
    const rest = holdRest(p);
    p.loadScript();
    p.place();
    await p.mount();
    p.button().click();
    await rest.fail();
    const failure = p.doc.getElementById('report-load-error');
    assert.strictEqual(failure.hidden, false, 'show the retry guidance');
    assert.strictEqual(p.reports.length, 0, 'nothing opens');
    assert.strictEqual(p.button().hasAttribute('aria-busy'), false, 'it can be pressed');
    p.button().click();
    assert.strictEqual(failure.hidden, true, 'retry clears the failure');
    assert.strictEqual(rest.asked, 2, 'which asks again');
    await rest.come();
    assert.strictEqual(p.reports.length, 1, 'and opens');
    assert.strictEqual(p.errors.length, 0, 'no error');
  });

  await test('a stalled download expires the press without opening a report later', async () => {
    let expire;
    const p = makePage({ ...env, setTimeout(fn, ms, ...args) { expire = () => fn(...args); } });
    const rest = holdRest(p);
    p.loadScript();
    p.place();
    await p.mount();
    p.button().click();
    expire();
    await settle();
    assert.strictEqual(p.button().hasAttribute('aria-busy'), false);
    assert.strictEqual(p.doc.getElementById('report-load-error').hidden, false);
    await rest.come();
    assert.strictEqual(p.reports.length, 0);
    p.button().click();
    assert.strictEqual(p.reports.length, 1);
  });

  await test('access ends with the report pending, before the next page arrives', async () => {
    const p = makePage(env);
    const rest = holdRest(p);
    p.loadScript();
    p.place();
    await p.mount();
    p.button().click();
    p.window.solDashboardLock = { left: true };
    await rest.come();
    assert.strictEqual(p.reports.length, 0);
    assert.strictEqual(p.errors.length, 0);
  });

  await test('a press whose view was left while it waited opens nothing', async () => {
    const p = makePage(env);
    const rest = holdRest(p);
    p.loadScript();
    p.place();
    await p.mount();
    p.button().click();
    p.window.SolViews.dispose();
    await rest.come();
    assert.strictEqual(p.reports.length, 0, 'the owner is elsewhere');
    assert.strictEqual(p.errors.length, 0, 'no error');
  });

  await test('a mount with no button throws, takes back what it added, and a second try mounts clean', async () => {
    const p = makePage(env);
    p.loadReportFlow();
    p.loadScript();
    let threw = false;
    try { await p.mount(); } catch (_) { threw = true; }
    assert.ok(threw, 'the mount throws');
    assert.strictEqual(p.window.SolViews.current(), null, 'nothing is mounted');
    p.place();
    await p.mount();
    p.button().click();
    assert.strictEqual(p.reports.length, 1, 'the second try works');
  });

  await test('the services-portal English notice renders only in locales whose catalog carries it', async () => {
    const { shown, omitted } = portalEnglishNoticeLocales();
    for (const [lang, expected] of [[shown[0], true], [omitted[0], false], ['en', false]]) {
      const p = makePage(env, { lang });
      p.loadReportFlow();
      p.loadScript();
      p.place();
      await p.mount();
      const notices = p.main.querySelectorAll('[data-portal-english-notice]');
      if (expected) {
        assert.ok(notices.length > 0, `${lang} renders the portal notice`);
        assert.strictEqual(notices[0].textContent, p.window.JournalI18n.portalEnglishNotice(), `${lang} notice matches JournalI18n`);
      } else {
        assert.strictEqual(notices.length, 0, `${lang} omits the portal notice`);
      }
    }
  });

  console.log('DOM CASES: ' + cases + ' passed');
})().catch((error) => {
  console.error(error);
  process.exit(1);
});
