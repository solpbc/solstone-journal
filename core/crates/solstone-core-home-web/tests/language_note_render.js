// SPDX-License-Identifier: AGPL-3.0-only
// Copyright (c) 2026 sol pbc

const assert = require('assert');
const fs = require('fs');
const path = require('path');
const vm = require('vm');
const { withViewRuntime, EXPORT_ANCHOR } = require('./view_runtime');
const { withWrites } = require('../../solstone-core-convey-shell/tests/view_writes.js');
const { loadWindowCatalog } = require('../../solstone-core-convey-shell/tests/journal_catalog_dom.js');

const manifestDir = process.argv[2];
if (!manifestDir) throw new Error('manifest directory required');

class NodeEl {
  constructor(tag) {
    this.tagName = tag.toUpperCase();
    this.attrs = {};
    this.children = [];
    this._text = '';
    this.hidden = false;
    this.className = '';
    this.id = '';
  }
  setAttribute(k, v) {
    this.attrs[k] = String(v);
    if (k === 'id') this.id = String(v);
    if (k === 'class') this.className = String(v);
  }
  getAttribute(k) {
    if (k === 'id' && this.id) return this.id;
    if (k === 'class' && this.className) return this.className;
    return Object.prototype.hasOwnProperty.call(this.attrs, k) ? this.attrs[k] : null;
  }
  appendChild(child) {
    this.children.push(child);
    return child;
  }
  replaceChildren(...nodes) {
    this.children = [];
    this._text = '';
    for (const node of nodes) {
      if (typeof node === 'string') {
        const txt = new NodeEl('#text');
        txt._text = node;
        this.children.push(txt);
      } else if (node) {
        this.children.push(node);
      }
    }
  }
  get textContent() {
    if (this.children.length > 0) return this.children.map((c) => c.textContent).join('');
    return this._text;
  }
  set textContent(v) {
    this.children = [];
    this._text = String(v ?? '');
  }
  set innerHTML(v) {
    this.children = [];
    this._text = String(v ?? '');
  }
  querySelectorAll(fn) {
    const out = [];
    const walk = (node) => {
      for (const child of node.children) {
        if (fn(child)) out.push(child);
        walk(child);
      }
    };
    walk(this);
    return out;
  }
}

let source = fs.readFileSync(path.join(manifestDir, 'assets/home.js'), 'utf8');
source = source.replace(
  EXPORT_ANCHOR,
  `  window.__languageNote = { renderLanguageNote, dismissLanguageNote };\n${EXPORT_ANCHOR}`,
);

const host = new NodeEl('section');
host.id = 'language-note';
host.hidden = true;
const reads = [];

const document = {
  readyState: 'loading',
  documentElement: { lang: 'en-US' },
  addEventListener() {},
  createElement(tag) { return new NodeEl(tag); },
  createTextNode(text) {
    const n = new NodeEl('#text');
    n._text = String(text);
    return n;
  },
  querySelector() { return null; },
  getElementById(id) { return id === 'language-note' ? host : null; },
  querySelectorAll() { return []; },
};

const window = {
  createViewReady: () => () => {},
  location: { href: 'http://journal.test/app/home/' },
  document,
  addEventListener() {},
  apiJson(url, opts) {
    reads.push({ url, opts });
    if (url === '/app/home/api/language-note') return Promise.resolve({});
    return new Promise(() => {});
  },
  clearTimeout() {},
  setTimeout() { return 1; },
};
window.window = window;
document.defaultView = window;

const ctx = vm.createContext({ window, document, console });
loadWindowCatalog(ctx);
const wrapped = withViewRuntime(source).replace(
  'read(url, opts) { return window.apiJson(url, opts); }',
  'read(url, opts) { window.__reads.push({ url, opts }); return Promise.resolve({}); }',
).replace(source, `(${withWrites})(window);\n${source}`);
window.__reads = reads;
vm.runInContext(wrapped, ctx, { filename: 'home.js' });

const { renderLanguageNote, dismissLanguageNote } = window.__languageNote;
const t = (id, args) => window.JournalI18n.render(id, args);

// 2. Legacy old-server payload without kind defaults to unsupported with zero action links
renderLanguageNote({ language_note: { tag: 'te', name: 'తెలుగు' } });
assert.strictEqual(host.hidden, false);
assert.strictEqual(host.getAttribute('data-language-note-kind'), 'unsupported');
assert.strictEqual(host.children[0].textContent, t('journal.window.home.languages.unsupported.heading', [['language', 'తెలుగు']]));
assert.strictEqual(host.querySelectorAll((n) => n.tagName === 'A').length, 0, 'unsupported note has no Settings/Thinking link');
assert.ok(host.querySelectorAll((n) => n.tagName === 'SPAN' && n.getAttribute('lang') === 'te').length >= 1, 'autonym carries lang="te"');

// 3. A language only this journal's computer can transcribe points to Thinking
for (const { tag, name } of [
  { tag: 'te', name: 'తెలుగు' },
  { tag: 'zh-Hans', name: '中文（简体）' },
  { tag: 'my', name: 'မြန်မာ' },
]) {
  renderLanguageNote({ language_note: { tag, name, kind: 'hosted_unavailable' } });
  assert.strictEqual(host.hidden, false);
  assert.strictEqual(host.getAttribute('data-language-note-kind'), 'hosted_unavailable');
  assert.strictEqual(host.children[0].textContent, t('journal.window.home.languages.hosted.unavailable.heading', [['language', name]]));
  assert.strictEqual(host.children[1].textContent, t('journal.window.home.languages.hosted.unavailable.body', [['language', name]]));
  const links = host.querySelectorAll((n) => n.tagName === 'A');
  assert.strictEqual(links.length, 1);
  assert.strictEqual(links[0].getAttribute('href'), '/app/thinking/');
  assert.ok(host.querySelectorAll((n) => n.tagName === 'SPAN' && n.getAttribute('lang') === tag).length >= 1, `${tag} autonym carries lang="${tag}"`);
}

// 4. A language whose recordings wait says so, not that its transcripts are unreadable
renderLanguageNote({ language_note: { tag: 'ja', name: '日本語', kind: 'waits_until_offered' } });
assert.strictEqual(host.getAttribute('data-language-note-kind'), 'waits_until_offered');
assert.strictEqual(host.children[1].textContent, t('journal.window.home.languages.waits.body', [['language', '日本語']]));
assert.strictEqual(host.querySelectorAll((n) => n.tagName === 'A').length, 0, 'nothing for the owner to set up');

// 5. One-time dismissal hides the note and persists PUT /app/home/api/language-note
dismissLanguageNote();
assert.strictEqual(host.hidden, true);
assert.ok(reads.some((r) => r.url === '/app/home/api/language-note' && r.opts?.method === 'PUT'), 'dismiss persists PUT /app/home/api/language-note');
renderLanguageNote({ language_note: { tag: 'te', name: 'తెలుగు', kind: 'hosted_unavailable' } });
assert.strictEqual(host.hidden, true, 'dismissed note stays hidden on subsequent pulse renders');

console.log('language note render contracts passed');
