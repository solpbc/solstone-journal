// SPDX-License-Identifier: AGPL-3.0-only
// Copyright (c) 2026 sol pbc

// The archive's whole view in a small page that has real elements, a history and
// a height, with made-up answers in the shape the journal gives them. The page
// tests open it on an address.
const assert = require('assert');
const fs = require('fs');
const path = require('path');
const vm = require('vm');
const { journalContext } = require('../../solstone-core-convey-shell/tests/journal_catalog_dom.js');
const { writesSource } = require('../../solstone-core-convey-shell/tests/view_writes.js');

const SHELL = path.join(__dirname, '../../solstone-core-convey-shell/assets/static');
const OWN = path.join(__dirname, '../assets/static');
const GB = 1e9;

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

// ── a page ──
const VOID = new Set(['input', 'img', 'br']);
const entities = { amp: '&', lt: '<', gt: '>', quot: '"', '#39': "'" };
const decode = (value) => value.replace(/&(amp|lt|gt|quot|#39);/g, (_, name) => entities[name]);

class El {
  constructor(tag, doc) { Object.assign(this, { tag, doc, attrs: new Map(), nodes: [], parentNode: null, html: '', disabled: false }); }
  get name() { return this.getAttribute('name') || ''; }
  get tagName() { return this.tag.toUpperCase(); }
  get ownerDocument() { return this.doc; }
  get children() { return this.nodes.filter((node) => node instanceof El); }
  get textContent() { return this.nodes.map((node) => (node instanceof El ? node.textContent : node)).join(''); }
  set textContent(words) { this.nodes = [String(words)]; }
  get className() { return this.attrs.get('class') || ''; }
  set className(value) { this.attrs.set('class', value); }
  get classList() {
    const all = () => new Set(this.className.split(/\s+/).filter(Boolean));
    return { contains: (name) => all().has(name), toggle: (name, on) => { const now = all(); if (on) now.add(name); else now.delete(name); this.className = [...now].join(' '); } };
  }
  getAttribute(name) { return this.attrs.has(name) ? this.attrs.get(name) : null; }
  hasAttribute(name) { return this.attrs.has(name); }
  setAttribute(name, value) { this.attrs.set(name, String(value)); }
  removeAttribute(name) { this.attrs.delete(name); }
  get innerHTML() { return this.html; }
  set innerHTML(html) {
    if (this.doc.activeElement && this.doc.activeElement !== this && this.contains(this.doc.activeElement)) this.doc.activeElement = this.doc.body;
    this.nodes.forEach((node) => { if (node instanceof El) node.parentNode = null; });
    this.nodes = [];
    this.html = html;
    this.doc.draws += 1;
    parse(html, this);
  }
  insertAdjacentHTML(where, html) { assert.strictEqual(where, 'beforeend'); this.html += html; parse(html, this); }
  contains(other) { for (let at = other; at; at = at.parentNode) if (at === this) return true; return false; }
  closest(selector) { for (let at = this; at; at = at.parentNode) if (matches(at, selector)) return at; return null; }
  querySelectorAll(selector) { return this.children.flatMap((child) => [...(matches(child, selector) ? [child] : []), ...child.querySelectorAll(selector)]); }
  querySelector(selector) { return this.querySelectorAll(selector)[0] || null; }
  focus() { if (['a', 'button', 'input', 'select', 'textarea'].includes(this.tag) || this.attrs.has('tabindex')) this.doc.activeElement = this; }
  remove() { const from = this.parentNode; from.nodes = from.nodes.filter((node) => node !== this); this.parentNode = null; }
  getBoundingClientRect() { return { height: 90 }; }
  get value() { return this.typed ?? (this.tag === 'select' ? (this.querySelector('option[selected]') || this.querySelector('option')).getAttribute('value') : this.attrs.get('value') || ''); }
  set value(value) { this.typed = String(value); }
}

// Strict: a tag that isn't closed, or closed twice, is a mistake in the page.
function parse(html, into) {
  let at = into;
  const token = /<(\/?)([a-z][\w-]*)((?:\s+[\w-]+(?:="[^"]*")?)*)\s*(\/?)>|([^<]+)/gy;
  let done = 0;
  for (let one = token.exec(html); one; one = token.exec(html)) {
    done = token.lastIndex;
    const [, closes, tag, attrs, self, words] = one;
    if (words !== undefined) at.nodes.push(decode(words));
    else if (closes) { assert.strictEqual(at.tag, tag, `</${tag}> closes <${at.tag}> in ${html.slice(0, 200)}`); assert.notStrictEqual(at, into); at = at.parentNode; } else {
      const child = new El(tag, into.doc);
      for (const [, name, value] of attrs.matchAll(/([\w-]+)(?:="([^"]*)")?/g)) child.attrs.set(name, decode(value || ''));
      child.disabled = child.attrs.has('disabled');
      child.parentNode = at;
      at.nodes.push(child);
      if (!self && !VOID.has(tag)) at = child;
    }
  }
  assert.strictEqual(done, html.length, `not read: ${html.slice(done, done + 80)}`);
  assert.strictEqual(at, into, `<${at.tag}> isn't closed`);
}

const unescape = (value) => value.replace(/\\([0-9a-f]{1,6}) |\\(.)/gi, (_, hex, one) => (hex ? String.fromCodePoint(parseInt(hex, 16)) : one));
function matches(el, selector) {
  const all = selector.match(/(?:[^,"]|"(?:\\.|[^"\\])*")+/g).map((one) => one.trim());
  return all.some((one) => {
    const parts = one.match(/(?:[^\s"]|"(?:\\.|[^"\\])*")+/g);
    const fits = (at, part) => {
      const own = part.match(/^[a-z][\w-]*|\.[\w-]+|#[\w-]+|\[[\w-]+(?:="(?:\\.|[^"\\])*")?\]/gi);
      assert.strictEqual(own.join(''), part, `a selector this page can't read: ${part}`);
      return own.every((bit) => {
        if (bit[0] === '.') return at.classList.contains(bit.slice(1));
        if (bit[0] === '#') return at.getAttribute('id') === bit.slice(1);
        if (bit[0] !== '[') return at.tag === bit.toLowerCase();
        const [, name, value] = bit.match(/^\[([\w-]+)(?:="(.*)")?\]$/s);
        return at.hasAttribute(name) && (value === undefined || at.getAttribute(name) === unescape(value));
      });
    };
    if (!fits(el, parts.at(-1))) return false;
    let at = el.parentNode;
    for (const part of parts.slice(0, -1).reverse()) {
      while (at && !fits(at, part)) at = at.parentNode;
      if (!at) return false;
      at = at.parentNode;
    }
    return true;
  });
}

const refuse = (code, status = 409, more = {}) => Object.assign(new Error(code), { status, payload: { reason_code: code, ...more } });
const NOW = { archive: 'on', bundles: 3, stars: 2, reason: { code: 'only_copy', place: 'p1' }, next: { do: 'keep_originals' }, bar: { of: GB, parts: [{ place: 'p1', name: 'blue drive', there: true, checked: '2026-12-31', fresh: GB }] }, key: { state: 'tested' } };

// The whole view on one address. `journal` has an answer for each address, a
// function that makes one, or an error.
function open(search, journal) {
  const clock = { now: Date.UTC(2026, 11, 31, 12) };
  const doc = { draws: 0, hidden: false };
  doc.body = new El('body', doc);
  doc.activeElement = doc.body;
  doc.documentElement = { style: { setProperty() {}, removeProperty() {} } };
  const root = new El('div', doc);
  root.attrs.set('id', 'archive-root');
  root.attrs.set('tabindex', '-1');
  root.parentNode = doc.body;
  doc.body.nodes.push(root);
  doc.addEventListener = () => {};
  doc.getElementById = (id) => (id === 'archive-root' ? root : null);
  // The shell gives an entry that was opened by its address its id afterwards.
  const entries = [{ id: '', url: `/app/archive/${search}` }];
  let on = 0;
  let made = 1;
  const location = { origin: 'http://journal.test', get pathname() { return new URL(entries[on].url, this.origin).pathname; }, get search() { return new URL(entries[on].url, this.origin).search; }, get href() { return this.origin + entries[on].url; } };
  // As high as what's in it, so nobody can be taken to rows that aren't there.
  const high = () => 400 + root.querySelectorAll('li').length * 60;
  const view = { scrollY: 0 };
  const sandbox = {
    URL, URLSearchParams, AbortController, document: doc, location,
    scrollTo(_, y) { view.scrollY = Math.max(0, Math.min(y, high() - 400)); },
    Date: class extends Date {
      constructor(...args) { super(...(args.length ? args : [clock.now])); }
      static now() { return clock.now; }
    },
  };
  const context = journalContext(sandbox);
  for (const file of ['journal_clock.js', 'date_format.js', 'convey_icons.js']) vm.runInContext(fs.readFileSync(path.join(SHELL, file), 'utf8'), context, { filename: file });
  const { window } = context;
  Object.defineProperty(window, 'scrollY', { get: () => view.scrollY });
  Object.assign(window, {
    history: { get state() { return entries[on].id ? { solRoute: { id: entries[on].id } } : null; } },
    AppServices: { escapeHtml: (value) => String(value).replaceAll('&', '&amp;').replaceAll('<', '&lt;').replaceAll('>', '&gt;').replaceAll('"', '&quot;') },
    SurfaceState: { loading: ({ text }) => `<div class="loading">${text}</div>`, error: ({ heading }) => `<div class="error">${heading}<button class="surface-state-retry"></button></div>` },
    CSS: { escape: (value) => value.replace(/[^\w-]/g, '\\$&').replace(/^\d/, (digit) => `\\3${digit} `) },
    READ_BOUNDS: { read: {} },
    SolViews: { register: (_, view_) => { window.view = view_; } },
    // What the shell's own helper for a change stands on. The helper is the real one.
    sessionStorage: { getItem: () => null, setItem() {}, removeItem() {} },
    addEventListener() {},
    SolStore: { createAbort: () => new AbortController() },
    appEvents: { linkLost: () => false, onLink: () => () => {} },
    solContinuity: { resting: () => false },
    SolQuestion: { ask: async () => false },
    writeOutcome: (error, { refused }) => (refused(error) ? 'refused' : 'unknown'),
    readOutcome: () => 'failed',
  });
  vm.runInContext(writesSource, context, { filename: 'writes.js' });
  for (const file of ['stars.js', 'look.js', 'key.js', 'oldkey.js', 'join.js', 'setup.js', 'bring.js', 'lock.js', 'bundle.js', 'parts.js', 'drive.js', 'take.js', 'out.js', 'lost.js', 'off.js', 'kept.js', 'list.js', 'inside.js', 'archive.js']) vm.runInContext(fs.readFileSync(path.join(OWN, file), 'utf8'), context, { filename: file });

  const handlers = [];
  const timers = new Map();
  const asked = [];
  const sent = [];
  const left = [];
  const undo = [];
  let tick = null;
  let timed = 0;
  const settle = async () => { for (let turn = 0; turn < 8; turn += 1) await new Promise((resolve) => setImmediate(resolve)); };
  const ctx = {
    on(target, type, fn) { handlers.push({ target, type, fn }); },
    view: 'archive', onReturn() {},
    bodyClass() {}, ready() {}, onDispose(fn) { undo.push(fn); },
    title(text) { ctx.titled = text; },
    visibleInterval(fn, ms) { tick = fn; ctx.every = ms; },
    setTimeout(fn, ms) { timed += 1; timers.set(timed, { at: clock.now + ms, fn }); return timed; },
    clearTimeout(id) { timers.delete(id); },
    history: {
      push(url) { made += 1; entries.splice(on + 1); entries.push({ id: `e${made}`, url }); on += 1; },
      replace(url) { entries[on].url = url; },
    },
    async write(url, init) {
      const name = `POST ${url.replace('/app/archive/api/', '')}`;
      if (!(name in journal)) throw new Error(`this page doesn't send ${name}`);
      assert.strictEqual(init.method, 'POST');
      const given = JSON.parse(init.body);
      sent.push([name, given]);
      const got = await (typeof journal[name] === 'function' ? journal[name](given) : journal[name]);
      if (got instanceof Error) throw got;
      return structuredClone(got);
    },
    async read(url) {
      const { pathname, searchParams } = new URL(url, location.origin);
      const name = pathname.replace('/app/archive/api/', '');
      const given = Object.fromEntries(searchParams);
      asked.push([name, given]);
      const answer = name === 'now' && !('now' in journal) ? NOW : journal[name];
      const got = await (typeof answer === 'function' ? answer(given) : answer);
      if (got instanceof Error) throw got;
      if (got === undefined) throw refuse('no_such_bundle', 404);
      return structuredClone(got);
    },
  };
  const fire = (type, target, more = {}) => {
    const event = { type, target, button: 0, defaultPrevented: false, preventDefault() { this.defaultPrevented = true; }, ...more };
    for (let at = target; at; at = at.parentNode) handlers.filter((one) => one.target === at && one.type === type).forEach((one) => one.fn(event));
    return event;
  };
  const to = async (index) => { on = index; handlers.filter((one) => one.type === 'popstate').forEach((one) => one.fn({})); await settle(); };
  const at = {
    root, doc, window, ctx, asked, sent, left, journal, entries, clock, settle, view,
    get url() { return entries[on].url; },
    async mount() { window.view.mount(ctx); entries[0].id = 'e1'; await settle(); return at; },
    all: (selector) => root.querySelectorAll(selector),
    one(selector) { const found = root.querySelectorAll(selector); assert.strictEqual(found.length, 1, `${found.length} of ${selector} in ${root.textContent.replace(/\s+/g, ' ')}`); return found[0]; },
    // A sentence of the page as it's read, and whether it's there.
    words: (id, args) => window.JournalI18n.render(`journal.window.archive.${id}`, args),
    says: (id, args) => at.text().includes(at.words(id, args).replace(/\s+/g, ' ').trim()),
    text: (selector) => (selector ? root.querySelectorAll(selector) : [root]).map((el) => el.textContent.replace(/\s+/g, ' ').trim()).join(' | '),
    async press(selector) {
      const el = typeof selector === 'string' ? at.one(selector) : selector;
      assert.ok(root.contains(el) && !el.disabled, 'what is pressed is on the page');
      el.focus();
      const event = fire('click', el);
      if (!event.defaultPrevented && el.closest('a')) left.push(el.closest('a').getAttribute('href'));
      await settle();
    },
    link: (name) => at.press(root.querySelectorAll('a').find((el) => el.textContent.trim() === name) || assert.fail(`no link ${name} in ${at.text()}`)),
    async pick(selector, value) { const el = at.one(selector); el.focus(); el.value = value; fire('change', el); await settle(); },
    type(value) { const el = at.one('#archive-q'); el.focus(); el.value = value; fire('input', el); },
    async enter() { fire('keydown', at.one('#archive-q'), { key: 'Enter' }); await settle(); },
    fire,
    // What the window itself tells the page.
    fireWindow(type) { const own = vm.runInContext('window', context); handlers.filter((one) => one.target === own && one.type === type).forEach((one) => one.fn({ type })); },
    async pass(ms) {
      for (let gone = 0; gone < ms; gone += 100) {
        clock.now += 100;
        for (const [id, timer] of [...timers]) if (timer.at <= clock.now) { timers.delete(id); timer.fn(); }
        if (clock.now % ctx.every < 100) tick();
        if (gone % 500 === 0) await settle();
      }
      await settle();
    },
    back: () => to(on - 1),
    // The browser is back already, and the view is told later.
    held() { on -= 1; return () => to(on); },
    forward: () => to(on + 1),
    reads: (name) => asked.filter(([one]) => one === name).map(([, given]) => given),
    leave() { undo.forEach((fn) => fn()); },
  };
  return at;
}

// ── a journal ──
const row = (n, over = {}) => ({ id: `b${n}`, name: `old drive ${n}`, from: 'drive', added: '2026-12-31T09:00:00Z', state: 'in_archive', stars: 2, bytes: 51 * GB, files: 30112, groups: [{ kind: 'photo', files: 21050 }], problems: 0, not_saved: 0, ...over });
const counts = (rows) => {
  const by = (name) => rows.reduce((all, one) => (one[name] ? { ...all, [one[name]]: (all[one[name]] || 0) + 1 } : all), {});
  return { all: rows.length, from: by('from'), service: by('service'), services: Object.fromEntries(Object.keys(by('service')).map((id) => [id, { google_takeout: 'Google Takeout', chatgpt: 'ChatGPT' }[id] || id])), state: by('state'), needs_you: rows.filter((one) => one.needs_you).length, under_five: rows.length };
};
// What the journal's own list does with a question.
const listed = (rows, more = {}) => (given) => {
  const all = rows().filter((one) => (!given.state || given.state.split(',').includes(one.state)) && (!given.from || one.from === given.from)
    && (!given.service || one.service === given.service) && (!given.needs_you || one.needs_you) && (!given.q || given.q.toLowerCase().split(/\s+/).every((word) => one.name.toLowerCase().includes(word))));
  const [after, limit] = [Number(given.after || 0), Number(given.limit)];
  return { bundles: all.slice(after, after + limit), found: all.length, counts: counts(rows()), no_record: [], ...(after + limit < all.length ? { next: after + limit } : {}), ...more };
};
const later = () => { let done; const promise = new Promise((resolve) => { done = resolve; }); return { promise, done }; };
const B3 = { id: 'b3', name: 'google, march 2024', from: 'files', state: 'in_archive', stars: 2, groups: [{ kind: 'photo', files: 21050 }, { kind: 'mail', files: 2 }], places: [{ place: 'p1', name: 'blue drive', there: true, state: 'saved', since: '2026-12-31T10:12:00Z' }], original: { is: 'keep', why: 'only_place' } };

const passed = () => console.log(`DOM CASES: ${cases} passed`);

module.exports = { test, passed, refuse, open, row, listed, later, B3, NOW, GB };
