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
  `  window.__languageNote = { renderLanguageNote, dismissLanguageNote, formatSpeechBytes };\n${EXPORT_ANCHOR}`,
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

const { renderLanguageNote, dismissLanguageNote, formatSpeechBytes } = window.__languageNote;
const t = (id, args) => window.JournalI18n.render(id, args);

// 1. Shared decimal byte formatting parity
assert.strictEqual(formatSpeechBytes(660678093), '661 MB');
assert.strictEqual(formatSpeechBytes(148000000), '148 MB');
assert.strictEqual(formatSpeechBytes(512000), '512 KB');
assert.strictEqual(formatSpeechBytes(0), '0 MB');

// 2. Legacy old-server payload without kind defaults to unsupported with zero action links
renderLanguageNote({ language_note: { tag: 'te', name: 'తెలుగు' } });
assert.strictEqual(host.hidden, false);
assert.strictEqual(host.getAttribute('data-language-note-kind'), 'unsupported');
assert.strictEqual(host.children[0].textContent, t('journal.window.home.languages.unsupported.heading', [['language', 'తెలుగు']]));
assert.strictEqual(host.querySelectorAll((n) => n.tagName === 'A').length, 0, 'unsupported note has no Settings/Thinking link');
assert.ok(host.querySelectorAll((n) => n.tagName === 'SPAN' && n.getAttribute('lang') === 'te').length >= 1, 'autonym carries lang="te"');

// 3. Live transition to local_pilot (model-only size) — non-relative settings_href falls back safely
renderLanguageNote({
  language_note: {
    tag: 'te',
    name: 'తెలుగు',
    kind: 'local_pilot',
    model_bytes: 660678093,
    incremental_bytes: null,
    total_bytes_complete: false,
    settings_href: 'javascript:alert(1)',
  },
});
assert.strictEqual(host.hidden, false);
assert.strictEqual(host.getAttribute('data-language-note-kind'), 'local_pilot');
assert.strictEqual(host.children[0].textContent, t('journal.window.home.languages.pilot.local.heading', [['language', 'తెలుగు']]));
assert.strictEqual(
  host.children[1].textContent,
  t('journal.window.home.languages.pilot.local.body.model.only', [['language', 'తెలుగు'], ['model_size', '661 MB']]),
);
const settingsLinks = host.querySelectorAll((n) => n.tagName === 'A');
assert.strictEqual(settingsLinks.length, 1);
assert.strictEqual(settingsLinks[0].getAttribute('href'), '/app/settings/#transcription');

// 4. Live transition to local_pilot (complete measured total)
renderLanguageNote({
  language_note: {
    tag: 'te',
    name: 'తెలుగు',
    kind: 'local_pilot',
    model_bytes: 660678093,
    incremental_bytes: 739000000,
    total_bytes_complete: true,
    settings_href: '/app/settings/#transcription',
  },
});
assert.strictEqual(
  host.children[1].textContent,
  t('journal.window.home.languages.pilot.local.body.total', [['language', 'తెలుగు'], ['total_size', '739 MB']]),
);

// 5. Live transition to hosted_unavailable_local_pilot points to Thinking
renderLanguageNote({
  language_note: {
    tag: 'te',
    name: 'తెలుగు',
    kind: 'hosted_unavailable_local_pilot',
    model_bytes: 660678093,
  },
});
assert.strictEqual(host.getAttribute('data-language-note-kind'), 'hosted_unavailable_local_pilot');
assert.strictEqual(host.children[0].textContent, t('journal.window.home.languages.pilot.hosted.unavailable.heading', [['language', 'తెలుగు']]));
const thinkingLinks = host.querySelectorAll((n) => n.tagName === 'A');
assert.strictEqual(thinkingLinks.length, 1);
assert.strictEqual(thinkingLinks[0].getAttribute('href'), '/app/thinking/');

// 5b. Hindi local pilot (cold model-only, warm zero-byte reuse, unknown/omitted estimate) and hosted-unavailable transitions
renderLanguageNote({
  language_note: {
    tag: 'hi',
    name: 'हिन्दी',
    kind: 'local_pilot',
    model_bytes: 660678093,
    incremental_bytes: null,
    total_bytes_complete: false,
    settings_href: '/app/settings/#transcription',
  },
});
assert.strictEqual(host.hidden, false);
assert.strictEqual(host.getAttribute('data-language-note-kind'), 'local_pilot');
assert.strictEqual(host.children[0].textContent, t('journal.window.home.languages.pilot.local.heading', [['language', 'हिन्दी']]));
assert.strictEqual(
  host.children[1].textContent,
  t('journal.window.home.languages.pilot.local.body.model.only', [['language', 'हिन्दी'], ['model_size', '661 MB']]),
);
assert.ok(host.querySelectorAll((n) => n.tagName === 'SPAN' && n.getAttribute('lang') === 'hi').length >= 1, 'Hindi autonym carries lang="hi"');

// Warm zero-byte Hindi reuse after Telugu installed shared Indic model + helper (must re-render past dedupe!)
renderLanguageNote({
  language_note: {
    tag: 'hi',
    name: 'हिन्दी',
    kind: 'local_pilot',
    model_bytes: 660678093,
    incremental_bytes: 0,
    total_bytes_complete: true,
    settings_href: '/app/settings/#transcription',
  },
});
assert.strictEqual(
  host.children[1].textContent,
  t('journal.window.home.languages.pilot.local.body.zero.extra', [['language', 'हिन्दी']]),
);

// Unknown / omitted download estimate (model_bytes null, total_bytes_complete false -> omits size estimate cleanly)
renderLanguageNote({
  language_note: {
    tag: 'hi',
    name: 'हिन्दी',
    kind: 'local_pilot',
    model_bytes: null,
    incremental_bytes: null,
    total_bytes_complete: false,
    settings_href: '/app/settings/#transcription',
  },
});
assert.strictEqual(
  host.children[1].textContent,
  t('journal.window.home.languages.pilot.local.body.no.estimate', [['language', 'हिन्दी']]),
);

renderLanguageNote({
  language_note: {
    tag: 'hi',
    name: 'हिन्दी',
    kind: 'hosted_unavailable_local_pilot',
    model_bytes: 660678093,
  },
});
assert.strictEqual(host.getAttribute('data-language-note-kind'), 'hosted_unavailable_local_pilot');
assert.strictEqual(host.children[0].textContent, t('journal.window.home.languages.pilot.hosted.unavailable.heading', [['language', 'हिन्दी']]));
assert.strictEqual(host.querySelectorAll((n) => n.tagName === 'A')[0].getAttribute('href'), '/app/thinking/');

// 5c. Mandarin (zh-Hans), Thai (th), and Burmese (my) local pilots + hosted_unavailable transitions
for (const pilot of [
  { tag: 'zh-Hans', name: '中文（简体）', modelBytes: 175024009, expectedSize: '175 MB' },
  { tag: 'th', name: 'ไทย', modelBytes: 693581411, expectedSize: '694 MB' },
  { tag: 'my', name: 'မြန်မာ', modelBytes: 366021725, expectedSize: '366 MB' },
]) {
  renderLanguageNote({
    language_note: {
      tag: pilot.tag,
      name: pilot.name,
      kind: 'local_pilot',
      model_bytes: pilot.modelBytes,
      incremental_bytes: null,
      total_bytes_complete: false,
      settings_href: '/app/settings/#transcription',
    },
  });
  assert.strictEqual(host.hidden, false);
  assert.strictEqual(host.getAttribute('data-language-note-kind'), 'local_pilot');
  assert.strictEqual(host.children[0].textContent, t('journal.window.home.languages.pilot.local.heading', [['language', pilot.name]]));
  assert.strictEqual(
    host.children[1].textContent,
    t('journal.window.home.languages.pilot.local.body.model.only', [['language', pilot.name], ['model_size', pilot.expectedSize]]),
  );
  assert.ok(
    host.querySelectorAll((n) => n.tagName === 'SPAN' && n.getAttribute('lang') === pilot.tag).length >= 1,
    `${pilot.tag} autonym carries lang="${pilot.tag}"`,
  );

  renderLanguageNote({
    language_note: {
      tag: pilot.tag,
      name: pilot.name,
      kind: 'hosted_unavailable_local_pilot',
      model_bytes: pilot.modelBytes,
    },
  });
  assert.strictEqual(host.getAttribute('data-language-note-kind'), 'hosted_unavailable_local_pilot');
  assert.strictEqual(host.children[0].textContent, t('journal.window.home.languages.pilot.hosted.unavailable.heading', [['language', pilot.name]]));
  assert.strictEqual(host.children[1].textContent, t('journal.window.home.languages.pilot.hosted.unavailable.body', [['language', pilot.name]]));
  assert.strictEqual(host.querySelectorAll((n) => n.tagName === 'A')[0].getAttribute('href'), '/app/thinking/');
}

// 5d. A language whose recordings wait says so, not that its transcripts are unreadable
renderLanguageNote({ language_note: { tag: 'ko', name: '한국어', kind: 'waits_until_offered' } });
assert.strictEqual(host.getAttribute('data-language-note-kind'), 'waits_until_offered');
assert.strictEqual(host.children[1].textContent, t('journal.window.home.languages.waits.body', [['language', '한국어']]));
assert.strictEqual(host.querySelectorAll((n) => n.tagName === 'A').length, 0, 'nothing for the owner to set up');

// 6. One-time dismissal hides the note and persists PUT /app/home/api/language-note
dismissLanguageNote();
assert.strictEqual(host.hidden, true);
assert.ok(reads.some((r) => r.url === '/app/home/api/language-note' && r.opts?.method === 'PUT'), 'dismiss persists PUT /app/home/api/language-note');
renderLanguageNote({ language_note: { tag: 'te', name: 'తెలుగు', kind: 'local_pilot', model_bytes: 660678093 } });
assert.strictEqual(host.hidden, true, 'dismissed note stays hidden on subsequent pulse renders');

console.log('language note render contracts passed');
