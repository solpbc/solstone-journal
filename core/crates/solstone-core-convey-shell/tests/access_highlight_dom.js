// SPDX-License-Identifier: AGPL-3.0-only
// Copyright (c) 2026 sol pbc

'use strict';

const assert = require('node:assert/strict');
const fs = require('node:fs');
const path = require('node:path');
const vm = require('node:vm');

const rootDir = process.argv[2] || path.resolve(__dirname, '..');
const noticeContextSrc = fs.readFileSync(
  path.join(rootDir, 'assets', 'static', 'notice_context.js'),
  'utf8',
);

const OCC_A = '0123456789abcdef0123456789abcdef';
const OCC_B = 'fedcba9876543210fedcba9876543210';

const CATALOG = {
  'journal.window.access.notice.removed.body': 'this no longer has access.',
  'journal.window.access.notice.still.body': 'this still has access.',
};

function makeClassList(node) {
  const set = new Set();
  return {
    add(...names) {
      names.forEach((n) => { if (n) set.add(n); });
      node._syncClassName();
    },
    remove(...names) {
      names.forEach((n) => set.delete(n));
      node._syncClassName();
    },
    contains(name) { return set.has(name); },
    _set: set,
  };
}

function createFakeDom() {
  let focused = null;
  const scrolls = [];
  const doc = {
    readyState: 'complete',
    activeElement: null,
    documentElement: null,
    _elementsById: new Map(),
    createElement(tag) { return makeEl(tag, doc); },
    getElementById(id) { return doc._elementsById.get(id) || null; },
    querySelector(sel) { return doc.documentElement ? doc.documentElement.querySelector(sel) : null; },
    querySelectorAll(sel) { return doc.documentElement ? doc.documentElement.querySelectorAll(sel) : []; },
    addEventListener() {},
    _setFocused(el) { focused = el; doc.activeElement = el; },
    _getFocused() { return focused; },
    _scrolls: scrolls,
  };

  function makeEl(tag, ownerDocument, attrs = {}) {
    const el = {
      tagName: String(tag).toUpperCase(),
      nodeType: 1,
      ownerDocument,
      parentElement: null,
      children: [],
      attributes: new Map(),
      hidden: false,
      isConnected: true,
      textContent: '',
      _style: { display: 'block', visibility: 'visible' },
      _checkVisibility: null,
      _focusCount: 0,
      _scrollCount: 0,
      className: '',
      _syncClassName() { el.className = Array.from(el.classList._set).join(' '); },
      get firstChild() { return el.children[0] || null; },
      get childNodes() { return el.children; },
      setAttribute(name, value) {
        el.attributes.set(name, String(value));
        if (name === 'id') ownerDocument._elementsById.set(String(value), el);
        if (name === 'hidden') el.hidden = true;
        if (name === 'open' && el.tagName === 'DETAILS') el.open = true;
        if (name === 'class') {
          el.classList._set.clear();
          String(value).split(/\s+/).filter(Boolean).forEach((c) => el.classList._set.add(c));
          el._syncClassName();
        }
      },
      getAttribute(name) {
        return el.attributes.has(name) ? el.attributes.get(name) : null;
      },
      hasAttribute(name) {
        if (name === 'hidden' && el.hidden) return true;
        return el.attributes.has(name);
      },
      removeAttribute(name) {
        el.attributes.delete(name);
        if (name === 'hidden') el.hidden = false;
        if (name === 'open' && el.tagName === 'DETAILS') el.open = false;
      },
      appendChild(child) {
        if (child.parentElement) child.parentElement.removeChild(child);
        child.parentElement = el;
        el.children.push(child);
        return child;
      },
      prepend(child) {
        if (child.parentElement) child.parentElement.removeChild(child);
        child.parentElement = el;
        el.children.unshift(child);
      },
      removeChild(child) {
        const idx = el.children.indexOf(child);
        if (idx >= 0) el.children.splice(idx, 1);
        child.parentElement = null;
      },
      remove() {
        if (el.parentElement) el.parentElement.removeChild(el);
      },
      focus() {
        el._focusCount += 1;
        ownerDocument._setFocused(el);
      },
      scrollIntoView(arg) {
        el._scrollCount += 1;
        ownerDocument._scrolls.push({ el, arg });
      },
      getClientRects() {
        return el._style.display === 'none' || el.hidden ? [] : [{ width: 100, height: 24 }];
      },
      checkVisibility() {
        if (typeof el._checkVisibility === 'function') return el._checkVisibility();
        let cur = el;
        while (cur) {
          if (cur.hidden || cur.hasAttribute('hidden')) return false;
          if (cur._style.display === 'none' || cur._style.visibility === 'hidden' || cur._style.visibility === 'collapse') return false;
          if (cur !== el && cur.tagName === 'DETAILS' && !cur.open) return false;
          cur = cur.parentElement;
        }
        return true;
      },
      matches(selector) {
        return selector.split(',').some((part) => matchesSimple(el, part.trim()));
      },
      querySelectorAll(selector) {
        const out = [];
        const walk = (node) => {
          for (const child of node.children) {
            if (matchesChain(child, selector)) out.push(child);
            walk(child);
          }
        };
        walk(el);
        return out;
      },
      querySelector(selector) {
        return el.querySelectorAll(selector)[0] || null;
      },
    };
    el.classList = makeClassList(el);
    Object.defineProperty(el, 'className', {
      get() { return Array.from(el.classList._set).join(' '); },
      set(val) {
        el.classList._set.clear();
        String(val || '').split(/\s+/).filter(Boolean).forEach((c) => el.classList._set.add(c));
      },
    });
    if (el.tagName === 'DETAILS') {
      el.open = false;
    }
    for (const [k, v] of Object.entries(attrs)) {
      el.setAttribute(k, v);
    }
    return el;
  }

  function matchesSimple(el, part) {
    if (!part) return false;
    let rest = part;
    const tagMatch = rest.match(/^([a-zA-Z0-9_-]+)/);
    if (tagMatch) {
      if (el.tagName !== tagMatch[1].toUpperCase()) return false;
      rest = rest.slice(tagMatch[0].length);
    }
    while (rest.length > 0) {
      if (rest[0] === '.') {
        const m = rest.match(/^\.([a-zA-Z0-9_-]+)/);
        if (!m || !el.classList.contains(m[1])) return false;
        rest = rest.slice(m[0].length);
      } else if (rest[0] === '#') {
        const m = rest.match(/^#([a-zA-Z0-9_-]+)/);
        if (!m || el.getAttribute('id') !== m[1]) return false;
        rest = rest.slice(m[0].length);
      } else if (rest[0] === '[') {
        const m = rest.match(/^\[([a-zA-Z0-9_-]+)(?:="([^"]*)")?\]/);
        if (!m) return false;
        if (m[2] !== undefined) {
          if (el.getAttribute(m[1]) !== m[2]) return false;
        } else if (!el.hasAttribute(m[1])) {
          return false;
        }
        rest = rest.slice(m[0].length);
      } else {
        return false;
      }
    }
    return true;
  }

  function matchesChain(el, selector) {
    return selector.split(',').some((branch) => {
      const parts = branch.trim().split(/\s+/).filter(Boolean);
      if (!parts.length) return false;
      if (!matchesSimple(el, parts[parts.length - 1])) return false;
      let cursor = el.parentElement;
      for (let i = parts.length - 2; i >= 0; i -= 1) {
        let matched = false;
        while (cursor) {
          if (matchesSimple(cursor, parts[i])) {
            matched = true;
            cursor = cursor.parentElement;
            break;
          }
          cursor = cursor.parentElement;
        }
        if (!matched) return false;
      }
      return true;
    });
  }

  doc.documentElement = makeEl('html', doc);
  return { doc, makeEl };
}

function loadNoticeContext(overrides = {}) {
  const { doc } = createFakeDom();
  const storageMap = new Map();
  const events = [];
  const listeners = new Map();
  const observers = [];
  class FakeMutationObserver {
    constructor(cb) {
      this.cb = cb;
      this.observed = [];
      observers.push(this);
    }
    observe(target, opts) {
      this.observed.push({ target, opts });
    }
    trigger() {
      this.cb([]);
    }
  }
  class FakeEvent {
    constructor(type) { this.type = type; }
  }
  const sandbox = {
    URLSearchParams,
    console,
    setTimeout,
    clearTimeout,
    document: overrides.document || doc,
    location: overrides.location || { pathname: '/app/network', search: '', hash: '' },
    fetch: overrides.fetch || (async () => ({ status: 200, json: async () => ({}) })),
    sessionStorage: {
      getItem(k) { return storageMap.has(k) ? storageMap.get(k) : null; },
      setItem(k, v) { storageMap.set(k, String(v)); },
      removeItem(k) { storageMap.delete(k); },
    },
    JournalI18n: overrides.JournalI18n !== undefined
      ? overrides.JournalI18n
      : { render(id) { return CATALOG[id] || id; } },
    getComputedStyle(node) { return node._style || { display: 'block', visibility: 'visible' }; },
    MutationObserver: FakeMutationObserver,
    Event: FakeEvent,
    addEventListener(type, fn) {
      if (!listeners.has(type)) listeners.set(type, []);
      listeners.get(type).push(fn);
    },
    dispatchEvent(evt) {
      events.push(evt.type);
      for (const fn of listeners.get(evt.type) || []) fn(evt);
    },
  };
  sandbox.window = sandbox;
  sandbox.globalThis = sandbox;
  vm.runInNewContext(noticeContextSrc, sandbox, { filename: 'notice_context.js' });
  return {
    SolNotice: sandbox.SolNotice,
    sandbox,
    events,
    observers,
    storageMap,
  };
}

let passed = 0;
function test(name, fn) {
  const result = fn();
  if (result && typeof result.then === 'function') {
    return result.then(() => { passed += 1; });
  }
  passed += 1;
  return Promise.resolve();
}

async function run() {
  await test('highlightOccurrence accepts exact 32 lowercase hex and rejects extra params or bad hex', () => {
    const { SolNotice } = loadNoticeContext();
    assert.equal(SolNotice.highlightOccurrence({ search: `?highlight=${OCC_A}` }), OCC_A);
    assert.equal(SolNotice.highlightOccurrence({ search: '' }), '');
    assert.equal(SolNotice.highlightOccurrence({ search: `?highlight=${OCC_A}&extra=1` }), '');
    assert.equal(SolNotice.highlightOccurrence({ search: `?highlight=${OCC_A.toUpperCase()}` }), '');
    assert.equal(SolNotice.highlightOccurrence({ search: '?highlight=1234' }), '');
    assert.equal(SolNotice.highlightOccurrence({ search: '?other=1' }), '');
  });

  await test('equal labels highlight only the exact card and publish matching data-notice-highlight', () => {
    const { doc, makeEl } = createFakeDom();
    const { SolNotice } = loadNoticeContext({ document: doc });
    const content = makeEl('div', doc, { id: 'link-dashboard-content' });
    const list = makeEl('div', doc, { id: 'clientsList' });
    const cardA = makeEl('div', doc, { class: 'client-card', 'data-cid': 'sha256:aaa', tabindex: '-1' });
    cardA.textContent = "Maya's iPad";
    const cardB = makeEl('div', doc, { class: 'client-card', 'data-cid': 'sha256:bbb', tabindex: '-1' });
    cardB.textContent = "Maya's iPad";
    list.appendChild(cardA);
    list.appendChild(cardB);
    content.appendChild(list);
    doc.documentElement.appendChild(content);

    const res = SolNotice.applyAccessHighlight(list, { card: 'sha256:aaa', label: "Maya's iPad" }, {
      cardSelector: '.client-card',
      attr: 'data-cid',
      occurrence: OCC_A,
      revealDetails: true,
      ready: true,
    });
    assert.equal(res.kind, 'card');
    assert.equal(res.node, cardA);
    assert.equal(res.acknowledged, true);
    assert.equal(res.revealed, true);
    assert.equal(cardA.classList.contains('access-notice'), true);
    assert.equal(cardB.classList.contains('access-notice'), false);
    assert.equal(cardA.getAttribute('data-notice-highlight'), OCC_A);
    assert.equal(cardB.getAttribute('data-notice-highlight'), null);
    assert.equal(SolNotice.ready(doc, { kind: 'network', highlight: OCC_A }), true);
    assert.equal(SolNotice.ready(doc, { kind: 'network', highlight: OCC_B }), false);

    assert.equal(SolNotice.focusAccessHighlight(res.node), true);
    assert.equal(doc._getFocused(), cardA);
    assert.equal(cardA._scrollCount, 1);
  });

  await test('collapsed never-delivered device group opens on arrival and becomes ready + focused', () => {
    const { doc, makeEl } = createFakeDom();
    const { SolNotice } = loadNoticeContext({ document: doc });
    const content = makeEl('div', doc, { id: 'link-dashboard-content' });
    const list = makeEl('div', doc, { id: 'clientsList' });
    const details = makeEl('details', doc, { class: 'client-group-collapsed', 'data-client-details': 'group-never' });
    details.open = false;
    const cardA = makeEl('div', doc, { class: 'client-card', 'data-cid': 'sha256:never-a', tabindex: '-1' });
    cardA.textContent = "Maya's iPad";
    const cardB = makeEl('div', doc, { class: 'client-card', 'data-cid': 'sha256:active-b', tabindex: '-1' });
    cardB.textContent = "Maya's iPad";
    details.appendChild(cardA);
    list.appendChild(details);
    list.appendChild(cardB);
    content.appendChild(list);
    doc.documentElement.appendChild(content);

    // Without revealDetails (e.g. user later collapsed the group), stays hidden & unacknowledged.
    const hiddenRes = SolNotice.applyAccessHighlight(list, { card: 'sha256:never-a' }, {
      cardSelector: '.client-card',
      attr: 'data-cid',
      occurrence: OCC_A,
      revealDetails: false,
      ready: true,
    });
    assert.equal(details.open, false);
    assert.equal(hiddenRes.acknowledged, false);
    assert.equal(hiddenRes.revealed, false);
    assert.equal(cardA.getAttribute('data-notice-highlight'), null);
    assert.equal(SolNotice.ready(doc, { kind: 'network', highlight: OCC_A }), false);

    // With revealDetails: true on arrival, opens <details>, highlights, publishes attribute, focuses.
    const res = SolNotice.applyAccessHighlight(list, { card: 'sha256:never-a' }, {
      cardSelector: '.client-card',
      attr: 'data-cid',
      occurrence: OCC_A,
      revealDetails: true,
      ready: true,
    });
    assert.equal(details.open, true);
    assert.equal(res.acknowledged, true);
    assert.equal(res.revealed, true);
    assert.equal(cardA.getAttribute('data-notice-highlight'), OCC_A);
    assert.equal(SolNotice.ready(doc, { kind: 'network', highlight: OCC_A }), true);
    assert.equal(SolNotice.focusAccessHighlight(res.node), true);
    assert.equal(doc._getFocused(), cardA);
    assert.equal(cardB._focusCount, 0);
  });

  await test('boot dispatches solstone:notice-ready and MutationObserver posts /view only after details opens', async () => {
    const { doc, makeEl } = createFakeDom();
    const content = makeEl('div', doc, { id: 'link-dashboard-content' });
    const details = makeEl('details', doc, { class: 'client-group-collapsed' });
    details.open = false;
    const card = makeEl('div', doc, { class: 'client-card', 'data-cid': 'sha256:one', tabindex: '-1' });
    details.appendChild(card);
    content.appendChild(details);
    doc.documentElement.appendChild(content);

    const views = [];
    const loaded = loadNoticeContext({
      document: doc,
      location: { pathname: '/app/network', search: `?highlight=${OCC_A}`, hash: '' },
      fetch: async (url, init) => {
        views.push({ url, init });
        return { status: 200, json: async () => ({ read: true }) };
      },
    });

    assert.equal(loaded.events.includes('solstone:notice-ready'), true);
    const rootObserver = loaded.observers.find((obs) => obs.observed.some((entry) => entry.target === doc.documentElement));
    assert.ok(rootObserver, 'documentElement observer installed');
    const attrFilter = rootObserver.observed[0].opts.attributeFilter;
    assert.equal(attrFilter.includes('data-notice-highlight'), true);
    assert.equal(attrFilter.includes('open'), true);

    loaded.storageMap.set(loaded.SolNotice.INTENT_KEY, JSON.stringify({
      id: 'aaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaa',
      intent: '11111111111111111111111111111111',
      target: `/app/network?highlight=${OCC_A}`,
      generation: '22222222222222222222222222222222',
      revision: 3,
      attention_revision: 1,
    }));

    // Attribute added while <details> is still closed -> 0 views posted.
    card.setAttribute('data-notice-highlight', OCC_A);
    rootObserver.trigger();
    await new Promise((r) => setImmediate(r));
    assert.equal(views.length, 0);
    assert.ok(loaded.storageMap.get(loaded.SolNotice.INTENT_KEY));

    // Opening <details> triggers observer -> 1 /view posted and intent cleared.
    details.open = true;
    details.setAttribute('open', '');
    rootObserver.trigger();
    await new Promise((r) => setImmediate(r));
    assert.equal(views.length, 1);
    assert.equal(views[0].url, '/api/notifications/aaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaa/view');
    assert.equal(loaded.storageMap.get(loaded.SolNotice.INTENT_KEY), undefined);
  });

  await test('tabindex preservation: keeps pre-existing tabindex="-1" on card, removes added tabindex on banner', () => {
    const { doc, makeEl } = createFakeDom();
    const { SolNotice } = loadNoticeContext({ document: doc });
    const list = makeEl('div', doc, { id: 'clientsList' });
    const bannerSlot = makeEl('div', doc, { id: 'network-access-notice', hidden: '' });
    const card = makeEl('div', doc, { class: 'client-card', 'data-cid': 'sha256:one', tabindex: '-1' });
    list.appendChild(card);
    doc.documentElement.appendChild(bannerSlot);
    doc.documentElement.appendChild(list);

    const cardRes = SolNotice.applyAccessHighlight(list, { card: 'sha256:one' }, {
      cardSelector: '.client-card',
      attr: 'data-cid',
      bannerContainer: bannerSlot,
      occurrence: OCC_A,
      revealDetails: true,
    });
    assert.equal(SolNotice.focusAccessHighlight(cardRes.node), true);
    assert.equal(card.getAttribute('tabindex'), '-1');
    assert.equal(card.getAttribute('data-notice-tabindex'), null);

    // Clearing the card leaves its pre-existing tabindex="-1" intact.
    SolNotice.applyAccessHighlight(list, null, { bannerContainer: bannerSlot, ready: false });
    assert.equal(card.getAttribute('tabindex'), '-1');
    assert.equal(card.getAttribute('data-notice-highlight'), null);

    // Focusing a banner adds tabindex="-1" + marker, and clearing removes the banner cleanly.
    const bannerRes = SolNotice.applyAccessHighlight(list, { banner: 'removed', label: 'old phone' }, {
      cardSelector: '.client-card',
      attr: 'data-cid',
      bannerContainer: bannerSlot,
      occurrence: OCC_A,
    });
    assert.equal(bannerRes.kind, 'banner');
    assert.equal(bannerRes.node.getAttribute('tabindex'), null);
    assert.equal(SolNotice.focusAccessHighlight(bannerRes.node), true);
    assert.equal(bannerRes.node.getAttribute('tabindex'), '-1');
    assert.equal(bannerRes.node.getAttribute('data-notice-tabindex'), '1');
    assert.equal(doc._getFocused(), bannerRes.node);

    // Also test clearing a non-banner node that lacked tabindex before focusAccessHighlight.
    const plainCard = makeEl('div', doc, { class: 'client-card', 'data-cid': 'sha256:plain' });
    list.appendChild(plainCard);
    const plainRes = SolNotice.applyAccessHighlight(list, { card: 'sha256:plain' }, {
      cardSelector: '.client-card',
      attr: 'data-cid',
      bannerContainer: bannerSlot,
      occurrence: OCC_A,
    });
    assert.equal(SolNotice.focusAccessHighlight(plainRes.node), true);
    assert.equal(plainCard.getAttribute('tabindex'), '-1');
    assert.equal(plainCard.getAttribute('data-notice-tabindex'), '1');
    SolNotice.applyAccessHighlight(list, null, { bannerContainer: bannerSlot, ready: false });
    assert.equal(plainCard.getAttribute('tabindex'), null);
    assert.equal(plainCard.getAttribute('data-notice-tabindex'), null);
  });

  await test('ordinary refresh preserves manual focus and does not reopen a user-closed details group', () => {
    const { doc, makeEl } = createFakeDom();
    const { SolNotice } = loadNoticeContext({ document: doc });
    const list = makeEl('div', doc, { id: 'clientsList' });
    const details = makeEl('details', doc, { class: 'client-group-collapsed' });
    details.open = true;
    const cardA = makeEl('div', doc, { class: 'client-card', 'data-cid': 'sha256:a', tabindex: '-1' });
    const input = makeEl('input', doc, { id: 'rename-input' });
    cardA.appendChild(input);
    details.appendChild(cardA);
    list.appendChild(details);
    doc.documentElement.appendChild(list);

    // Owner focuses rename input after arrival.
    input.focus();
    const scrollsBefore = doc._scrolls.length;

    // Refresh calls applyAccessHighlight without focusAccessHighlight and with revealDetails: false.
    const refreshRes = SolNotice.applyAccessHighlight(list, { card: 'sha256:a' }, {
      cardSelector: '.client-card',
      attr: 'data-cid',
      occurrence: OCC_A,
      revealDetails: false,
    });
    assert.equal(refreshRes.acknowledged, true);
    assert.equal(doc._getFocused(), input);
    assert.equal(cardA._focusCount, 0);
    assert.equal(doc._scrolls.length, scrollsBefore);

    // Owner manually collapses details; next refresh must not reopen it or acknowledge.
    details.open = false;
    details.removeAttribute('open');
    const collapsedRes = SolNotice.applyAccessHighlight(list, { card: 'sha256:a' }, {
      cardSelector: '.client-card',
      attr: 'data-cid',
      occurrence: OCC_A,
      revealDetails: false,
    });
    assert.equal(details.open, false);
    assert.equal(collapsedRes.acknowledged, false);
    assert.equal(cardA.getAttribute('data-notice-highlight'), null);
    assert.equal(doc._getFocused(), input);
  });

  await test('removed and still banners use dedicated slot, escape HTML, acknowledge, and never highlight replacements', () => {
    const { doc, makeEl } = createFakeDom();
    const { SolNotice } = loadNoticeContext({ document: doc });
    const root = makeEl('div', doc, { id: 'agents-view' });
    const bannerSlot = makeEl('div', doc, { id: 'agents-access-notice', hidden: '' });
    const replacement = makeEl('button', doc, { class: 'ag-row', 'data-connection': 'oauth:grant-2' });
    replacement.textContent = '<img src=x onerror=alert(1)>';
    root.appendChild(replacement);
    doc.documentElement.appendChild(bannerSlot);
    doc.documentElement.appendChild(root);

    const hostile = '<img src=x onerror=alert(1)>';
    const removedRes = SolNotice.applyAccessHighlight(root, { banner: 'removed', label: hostile }, {
      cardSelector: 'button.ag-row',
      attr: 'data-connection',
      bannerContainer: bannerSlot,
      occurrence: OCC_A,
    });
    assert.equal(removedRes.kind, 'banner');
    assert.equal(removedRes.acknowledged, true);
    assert.equal(bannerSlot.hidden, false);
    assert.equal(root.children.length, 1);
    assert.equal(replacement.classList.contains('access-notice'), false);
    assert.equal(replacement.getAttribute('data-notice-highlight'), null);
    assert.equal(removedRes.node.textContent, `${hostile}: this no longer has access.`);
    assert.equal(removedRes.node.children.length, 0);
    assert.equal(removedRes.node.getAttribute('data-notice-highlight'), OCC_A);
    assert.equal(SolNotice.ready(doc, { kind: 'agents', highlight: OCC_A }), true);

    const stillRes = SolNotice.applyAccessHighlight(root, { banner: 'still', label: 'Claude' }, {
      cardSelector: 'button.ag-row',
      attr: 'data-connection',
      bannerContainer: bannerSlot,
      occurrence: OCC_B,
    });
    assert.equal(stillRes.kind, 'banner');
    assert.equal(stillRes.acknowledged, true);
    assert.equal(stillRes.node.textContent, 'Claude: this still has access.');
    assert.equal(stillRes.node.getAttribute('data-notice-highlight'), OCC_B);
    assert.equal(SolNotice.ready(doc, { kind: 'agents', highlight: OCC_B }), true);
    assert.equal(SolNotice.ready(doc, { kind: 'agents', highlight: OCC_A }), false);
  });

  await test('unavailable, quiet, missing card, missing catalog, hidden ancestor, and error states stay unacknowledged', () => {
    const { doc, makeEl } = createFakeDom();
    const { SolNotice } = loadNoticeContext({ document: doc });
    const wrapper = makeEl('div', doc, { id: 'link-dashboard-content' });
    const bannerSlot = makeEl('div', doc, { id: 'network-access-notice', hidden: '' });
    const list = makeEl('div', doc, { id: 'clientsList' });
    const sibling = makeEl('div', doc, { class: 'client-card', 'data-cid': 'sha256:other', tabindex: '-1' });
    sibling.textContent = "Maya's iPad";
    list.appendChild(sibling);
    wrapper.appendChild(bannerSlot);
    wrapper.appendChild(list);
    doc.documentElement.appendChild(wrapper);

    // Seed a valid highlight first so we prove every unavailable case clears stale markers.
    SolNotice.applyAccessHighlight(list, { card: 'sha256:other' }, {
      cardSelector: '.client-card',
      attr: 'data-cid',
      bannerContainer: bannerSlot,
      occurrence: OCC_A,
    });
    assert.equal(sibling.getAttribute('data-notice-highlight'), OCC_A);

    // banner: "quiet" clears stale marker, renders label without sentence, and does NOT acknowledge.
    const quietRes = SolNotice.applyAccessHighlight(list, { banner: 'quiet', label: "Maya's iPad" }, {
      cardSelector: '.client-card',
      attr: 'data-cid',
      bannerContainer: bannerSlot,
      occurrence: OCC_A,
    });
    assert.equal(quietRes.kind, 'quiet');
    assert.equal(quietRes.acknowledged, false);
    assert.equal(sibling.getAttribute('data-notice-highlight'), null);
    assert.equal(quietRes.node.textContent, "Maya's iPad");
    assert.equal(quietRes.node.getAttribute('data-notice-highlight'), null);
    assert.equal(SolNotice.ready(doc, { kind: 'network', highlight: OCC_A }), false);

    // {} (unreadable facts), null (404), and missing card (same label, wrong cid) stay unacknowledged.
    for (const payload of [{}, null, { card: 'sha256:missing', label: "Maya's iPad" }, { banner: 'unknown', label: 'x' }]) {
      const r = SolNotice.applyAccessHighlight(list, payload, {
        cardSelector: '.client-card',
        attr: 'data-cid',
        bannerContainer: bannerSlot,
        occurrence: OCC_A,
      });
      assert.equal(r.acknowledged, false);
      assert.equal(bannerSlot.hidden, true);
      assert.equal(SolNotice.ready(doc, { kind: 'network', highlight: OCC_A }), false);
    }

    // Hidden ancestor (#link-dashboard-content[hidden]) blocks card & banner acknowledgement.
    wrapper.hidden = true;
    const hiddenCard = SolNotice.applyAccessHighlight(list, { card: 'sha256:other' }, {
      cardSelector: '.client-card',
      attr: 'data-cid',
      bannerContainer: bannerSlot,
      occurrence: OCC_A,
    });
    assert.equal(hiddenCard.acknowledged, false);
    assert.equal(sibling.getAttribute('data-notice-highlight'), null);
    const hiddenBanner = SolNotice.applyAccessHighlight(list, { banner: 'removed', label: 'x' }, {
      cardSelector: '.client-card',
      attr: 'data-cid',
      bannerContainer: bannerSlot,
      occurrence: OCC_A,
    });
    assert.equal(hiddenBanner.acknowledged, false);
    assert.equal(SolNotice.ready(doc, { kind: 'network', highlight: OCC_A }), false);

    // Restore visibility, test .surface-state--error rejection in SolNotice.ready.
    wrapper.hidden = false;
    SolNotice.applyAccessHighlight(list, { card: 'sha256:other' }, {
      cardSelector: '.client-card',
      attr: 'data-cid',
      bannerContainer: bannerSlot,
      occurrence: OCC_A,
    });
    assert.equal(SolNotice.ready(doc, { kind: 'network', highlight: OCC_A }), true);
    const errEl = makeEl('div', doc, { class: 'surface-state surface-state--error' });
    wrapper.appendChild(errEl);
    assert.equal(SolNotice.ready(doc, { kind: 'network', highlight: OCC_A }), false);

    // Missing catalog sentence must not acknowledge confirmed banner.
    const noI18n = loadNoticeContext({ document: doc, JournalI18n: null });
    errEl.remove();
    const missingSentence = noI18n.SolNotice.applyAccessHighlight(list, { banner: 'removed', label: 'old' }, {
      cardSelector: '.client-card',
      attr: 'data-cid',
      bannerContainer: bannerSlot,
      occurrence: OCC_A,
    });
    assert.equal(missingSentence.acknowledged, false);
    assert.equal(bannerSlot.hidden, true);
  });

  await test('SolNotice.ready rejects Agents errorPage and agent_state_unreadable even with a visible highlight node', () => {
    const { doc, makeEl } = createFakeDom();
    const { SolNotice } = loadNoticeContext({ document: doc });
    const main = makeEl('main', doc, { id: 'agents-root' });
    const bannerSlot = makeEl('div', doc, { id: 'agents-access-notice' });
    const banner = makeEl('p', doc, { class: 'access-notice-banner', 'data-notice-highlight': OCC_A });
    bannerSlot.appendChild(banner);
    const view = makeEl('div', doc, { id: 'agents-view' });
    main.appendChild(bannerSlot);
    main.appendChild(view);
    doc.documentElement.appendChild(main);

    assert.equal(SolNotice.ready(doc, { kind: 'agents', highlight: OCC_A }), true);

    // Agents errorPage renders <span class="error notice"> without normal home markup.
    const errSpan = makeEl('span', doc, { class: 'error notice' });
    view.appendChild(errSpan);
    assert.equal(SolNotice.ready(doc, { kind: 'agents', highlight: OCC_A }), false);
    errSpan.remove();
    assert.equal(SolNotice.ready(doc, { kind: 'agents', highlight: OCC_A }), true);

    // Unreadable OAuth state renders [data-agent-state-unreadable].
    const unreadable = makeEl('section', doc, { class: 'notice error', 'data-agent-state-unreadable': '' });
    view.appendChild(unreadable);
    assert.equal(SolNotice.ready(doc, { kind: 'agents', highlight: OCC_A }), false);
  });

  console.log(`HIGHLIGHT CASES: ${passed} passed`);
}

run().catch((err) => {
  console.error(err);
  process.exit(1);
});
