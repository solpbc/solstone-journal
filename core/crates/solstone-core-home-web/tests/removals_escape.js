// SPDX-License-Identifier: AGPL-3.0-only
// Copyright (c) 2026 sol pbc

const assert = require('assert');
const fs = require('fs');
const path = require('path');
const vm = require('vm');
const { loadWindowCatalog } = require('../../solstone-core-convey-shell/tests/journal_catalog_dom.js');
const { runtime: viewRuntime } = require('./view_runtime');
const { addMoves } = require('../../solstone-core-convey-shell/tests/view_moves.js');

// The originals page is part of home, which is on the view contract: home's
// mount hands the list its context. The harness stands in for home's mount.
const HOME_STANDIN = "window.SolViews.register('home', { mount(ctx) { window.HomeOriginals.mount(window.asRouted(ctx)); } });";
// What the shell gives a view besides its reads.
function asRouted(window) {
  const returns = new Set();
  const env = { resting: false, visits: 0, returned: async () => { for (const fn of returns) await fn(); await settle(); } };
  window.solContinuity = {
    resting: () => env.resting,
    onReturn(fn) { returns.add(fn); return () => returns.delete(fn); },
    visit() { const now = env.visits; return () => now === env.visits; }
  };
  window.asRouted = (ctx) => {
    ctx.write = (url, options) => window.apiJson(url, options);
    ctx.place = env.place || null;
    ctx.keep = (hooks) => { env.kept = hooks; };
    env.ctx = addMoves(ctx);
    return ctx;
  };
  return env;
}
function mountView(window, document, appName) {
  vm.runInNewContext(appName === 'home' ? "window.SolViews.mount('home');" : 'window.SolViews.dispose();', { window, document });
}

// What the page's own document would know: the control the owner is on.
const page = { activeElement: null, visibility: 'visible' };

const SELECTION = '/app/home/api/removals/selection';

class Focusable {
  focus() { page.activeElement = this; }
  matches() { return true; }
  getAttribute() { return null; }
}

class Control extends Focusable {
  constructor(action, markId) {
    super();
    this.dataset = { removalAction: action, markId: markId || '' };
    this.listeners = {};
  }

  addEventListener(name, listener) {
    this.listeners[name] = listener;
  }

  click() {
    this.listeners.click();
  }
}

class Select extends Focusable {
  constructor(markId) {
    super();
    this.dataset = { removalSelect: '', markId: markId || '' };
    this.listeners = {};
  }

  addEventListener(name, listener) {
    this.listeners[name] = listener;
  }

  click() {
    this.listeners.click();
  }
}

class Element {
  constructor(tag) {
    this.tag = tag;
    this.attributes = new Map();
    this.children = [];
    this.controls = [];
    this.selects = [];
    this._innerHTML = '';
  }

  appendChild(child) {
    this.children.push(child);
    return child;
  }

  append(...children) {
    this.children.push(...children);
  }

  get outerHTML() {
    const type = this.type ? ' type="' + escaped(this.type) + '"' : '';
    const attrs = Array.from(this.attributes, ([name, value]) => ' ' + name + '="' + escaped(value) + '"').join('');
    const open = '<' + this.tag + type + attrs + '>';
    if (this.tag === 'input') return open;
    return open + this.children.map(child => typeof child === 'string' ? escaped(child) : child.outerHTML).join('') + '</' + this.tag + '>';
  }

  get innerHTML() {
    if (this.tag === 'span') {
      return this.children.map(child => typeof child === 'string' ? escaped(child) : child.outerHTML).join('');
    }
    return this._innerHTML;
  }

  set innerHTML(value) {
    this._innerHTML = String(value);
    this.controls = Array.from(this._innerHTML.matchAll(
      /<button[^>]*data-removal-action="([^"]+)"(?:[^>]*data-mark-id="([^"]*)")?[^>]*>/g
    )).map((match) => new Control(match[1], match[2]));
    this.selects = Array.from(this._innerHTML.matchAll(
      /<input[^>]*data-removal-select[^>]*>/g
    )).map((match) => new Select((match[0].match(/data-mark-id="([^"]*)"/) || [])[1]));
  }

  querySelectorAll(selector) {
    if (selector === '[data-removal-action]') return this.controls;
    if (selector === '[data-removal-select]') return this.selects;
    if (selector.includes('[data-removal-action]')) return [...this.controls, ...this.selects];
    return [];
  }

  contains(node) { return node === this || this.controls.includes(node) || this.selects.includes(node); }

  focus() { page.activeElement = this; }

  matches() { return false; }

  querySelector() { return null; }

  setAttribute(name, value) { this.attributes.set(name, value); }
}

function flush() {
  return new Promise((resolve) => setImmediate(resolve));
}

async function settle() {
  await flush();
  await flush();
}

// Expected English from the pre-rebuild Originals view.
const ORIGINALS_ENGLISH = Object.freeze(Object.fromEntries(Object.entries({
  "card.empty": "nothing is waiting on you.",
  "card.unavailable": "the list couldn't be loaded.",
  "card.too_large": "this item's deletion details are too large to review here.",
  "operation.stopping": "stop requested. waiting for the work to finish.",
  "operation.stop": "stop deleting",
  "operation.held": "deleting hasn't fully finished.",
  "operation.completed": "deletion finished.",
  "operation.refused": "deletion didn't start.",
  "operation.unknown": "it's unclear what was deleted and what wasn't.",
  "row.origin_policy_one": "1 original marked by your retention settings. this part of the list rebuilds every day.",
  "row.origin_policy_many": "{n} originals marked by your retention settings. this part of the list rebuilds every day.",
  "row.origin_offload_one": "1 original copied off your device by your backup. there's no way to check it's still there.",
  "row.origin_offload_many": "{n} originals copied off your device by your backup. there's no way to check they're still there.",
  "row.what_many": "{n} originals · {size}",
  "row.kept_one": "nothing else goes with it.",
  "row.kept_many": "nothing else goes with them.",
  "bulk.selected_one": "1 selected",
  "bulk.selected_many": "{n} selected",
  "bulk.selected_over_cap": "{n} selected. one action covers up to {max}.",
  "confirm.heading_one": "delete this original?",
  "confirm.heading_many": "delete these originals?",
  "confirm.days_one": "1 day",
  "confirm.days_many": "{n} days",
  "confirm.body_policy_one": "this moves 1 original from {date} · {stream} to the trash. nothing else goes with it. the trash erases it after {days}, and its space comes back then. you can recover it until then.",
  "confirm.body_policy_many": "this moves {n} originals from {date} · {stream} to the trash. nothing else goes with them. the trash erases them after {days}, and their space comes back then. you can recover them until then.",
  "confirm.body_policy_one_nodays": "this moves 1 original from {date} · {stream} to the trash. nothing else goes with it. it waits in the trash, then the trash erases it and its space comes back. you can recover it until then.",
  "confirm.body_policy_many_nodays": "this moves {n} originals from {date} · {stream} to the trash. nothing else goes with them. they wait in the trash, then the trash erases them and their space comes back. you can recover them until then.",
  "confirm.body_offload_one": "this deletes 1 original from {date} · {stream}. your backup has a copy that can't be checked from here. nothing else goes with it. it can't be undone.",
  "confirm.body_offload_many": "this deletes {n} originals from {date} · {stream}. your backup has a copy that can't be checked from here. nothing else goes with them. it can't be undone.",
  "confirm.body_policy_selected": "this moves {n} originals to the trash. nothing else goes with them. the trash erases them after {days}, and their space comes back then. you can recover them until then.",
  "confirm.body_policy_selected_nodays": "this moves {n} originals to the trash. nothing else goes with them. they wait in the trash, then the trash erases them and their space comes back. you can recover them until then.",
  "confirm.body_offload_selected": "this deletes {n} originals. your backup has a copy that can't be checked from here. nothing else goes with them. it can't be undone.",
  "confirm.mixed_lead": "this deletes {o} of these originals and moves {p} to the trash. nothing else goes with them.",
  "confirm.mixed_offload_one": "the one it deletes was copied off your device by your backup. your backup has a copy that can't be checked from here. deleting it can't be undone.",
  "confirm.mixed_policy_many": "the ones it moves to the trash are erased after {days}, and their space comes back then. you can recover them until then.",
  "confirm.mixed_policy_many_nodays": "the ones it moves to the trash wait there, then the trash erases them and their space comes back. you can recover them until then.",
  "confirm.go_trash": "move to trash",
  "confirm.go_one": "delete it",
  "confirm.go_many": "delete them",
  "confirm.recover.heading": "finish the deletions that stopped?",
  "confirm.recover.body": "this finishes every deletion that stopped partway. any original it hadn't deleted yet goes back in its segment. the rest stay deleted, and those your retention settings marked are in the trash.",
  "done.clause_deleted_one": "deleted 1 original.",
  "done.clause_deleted_many": "deleted {n} originals.",
  "done.clause_trashed_one": "moved 1 original to the trash.",
  "done.clause_trashed_many": "moved {n} originals to the trash.",
  "done.space_one": "it's erased {erase}, and its space comes back then. you can erase it sooner from the trash.",
  "done.space_many": "they're erased {erase}, and their space comes back then. you can erase them sooner from the trash.",
  "done.space_one_nodate": "its space comes back when it's erased from the trash.",
  "done.space_many_nodate": "their space comes back when they're erased from the trash.",
  "done.open_trash": "open trash",
  "done.clause_not_removed_one": "1 more couldn't be deleted.",
  "done.clause_not_removed_many": "{m} more couldn't be deleted.",
  "done.clause_halted": "it stopped there.",
  "done.refused_none_one": "it couldn't be deleted. nothing was deleted.",
  "done.refused_none_many": "they couldn't be deleted. nothing was deleted.",
  "done.refused_item": "{name}: {reason}",
  "done.refused_item_unnamed": "{reason}",
  "done.unknown": "deleting stopped before what happened could be confirmed. it's unclear what was deleted and what wasn't.",
  "done.kept_policy": "kept for now. it'll be back the next time this part of the list rebuilds.",
  "done.too_many": "choose up to {n} items at a time. nothing was deleted.",
  "done.declined_failed": "it couldn't be taken off the list, so it stays. nothing was deleted.",
  "done.declined_gone": "the one you chose isn't on the list anymore. it may already have been deleted or kept.",
  "done.declined_gone_some": "some of the ones you chose aren't on the list anymore, so nothing was changed. choose again from what's left.",
  "done.clause_kept_many": "kept {n} for now.",
  "done.clause_not_kept_one": "1 more couldn't be taken off the list, so it stays.",
  "done.clause_nothing_deleted": "nothing was deleted.",
  "done.declined_unknown": "nothing was deleted. it's unclear whether it's still on the list.",
  "done.recovered": "the deletions that had stopped are now finished.",
  "done.recovered_none": "there was nothing left to finish.",
  "done.recovered_leftover": "some finished. at least one deletion that stopped is still waiting.",
  "done.recover_failed": "they couldn't be finished. what's left is still there.",
  "done.recover_unknown": "finishing stopped before what happened could be confirmed. it's unclear what was completed.",
  "failed.body": "a deletion you started stopped partway. finishing it puts back any original it hadn't deleted yet, and the rest stay deleted."
}).map(([key, value]) => [key, escaped(value)])));

// The stream label comes from the one shared formatter, not a second copy of
// its rule here: this restated the old strip-the-punctuation transform and went
// stale the moment the formatter learned to parse the key (G1-203 / S-1).
const FORMAT = (() => {
  const host = { createViewReady: () => () => {} };
  const context = vm.createContext({ window: host });
  loadWindowCatalog(context);
  vm.runInContext(fs.readFileSync(path.join(__dirname, '../../solstone-core-convey-shell/assets/static/date_format.js'), 'utf8'), context);
  return host.JournalFormat;
})();

function rendered(copy, key, values) {
  values = { ...values, ...(values.date ? { date: 'Thu Jan 1' } : {}), ...(values.stream ? { stream: FORMAT.stream(values.stream) } : {}) };
  return copy[key].replace(/\{([^}]+)\}/g, (_, name) => String(values[name] ?? ''));
}

function defaultStreamRendered(copy, key, values) {
  values = { ...values, ...(values.date ? { date: 'Thu Jan 1' } : {}) };
  return copy[key].replace(' · {stream}', '').replace(/\{([^}]+)\}/g, (_, name) => String(values[name] ?? ''));
}

function escaped(value) {
  return String(value).replace(/[&<>"']/g, (char) => ({
    '&': '&amp;',
    '<': '&lt;',
    '>': '&gt;',
    '"': '&quot;',
    "'": '&#39;'
  })[char]);
}

// The journal's answer about ticked rows, by the rule the removal uses: a file
// is one file however many of them name it, and one that a backup row among
// them names isn't kept in the trash. It takes the page's whole context and the
// ids of those rows, and nothing else.
function countSelection(list, options) {
  const body = JSON.parse(options.body);
  assert.strictEqual(options.method, 'POST');
  assert.deepStrictEqual(Object.keys(body).sort(), ['mark_ids', 'review_context']);
  assert.strictEqual(body.review_context, list.review_context);
  const ticked = body.mark_ids.map(id => list.removals.find(row => row.id === id));
  const named = from => new Set(ticked.filter(row => row.origin === from)
    .flatMap(row => row.files || Array.from({ length: row.count }, (_, index) => `${row.id}/${index}`)));
  const permanent = named('offload');
  return { state: 'selection.ready', to_trash: [...named('policy')].filter(file => !permanent.has(file)).length, permanent: permanent.size };
}

async function boot(source, lists, responses, labels = null, options = {}) {
  let root = new Element();
  const timers = new Map();
  let nextTimer = 0;
  const listResponses = Array.isArray(lists) ? lists : [lists];
  let listIndex = 0;
  let listed = null;
  const calls = [];
  const window = { createViewReady: () => () => {},
    setTimeout(callback) { const id = ++nextTimer; timers.set(id, callback); return id; },
    clearTimeout(id) { timers.delete(id); },
    writeOutcome: (error, { refused = [] } = {}) => error.outcome || (refused.includes(error.status) ? 'refused' : 'unknown'),
    SolWrites: { unsettledText: (state) => (state === 'not_sent' ? 'it was not sent' : '') },
    apiJson(url, options) {
      calls.push({ url, options: options || null });
      if (url === SELECTION) return Promise.resolve((responses.selection || countSelection)(listed, options));
      if (url.startsWith('/app/home/api/removals/')) return Promise.resolve(responses.group(url, options));
      if (url.startsWith('/app/home/api/removals?')) {
        let response = listResponses[Math.min(listIndex, listResponses.length - 1)];
        if (typeof response === 'function') response = response(url);
        listIndex += 1;
        return Promise.resolve(response).then(response => {
          if (response && !Object.prototype.hasOwnProperty.call(response, 'review_context')
              && (response.state === 'list.ready' || response.state === 'list.empty')) {
            response = { ...response, review_context: JSON.stringify({ root_observation: 'fixture', marks: response.removals }) };
          }
          listed = response && { offset: 0, next_offset: null, total_rows: response.removals?.length || 0, ...response };
          return listed;
        });
      }
      if (url === '/app/home/api/approve') return Promise.resolve(typeof responses.approve === 'function' ? responses.approve(options) : responses.approve);
      if (url.startsWith('/app/home/api/approve/')) return Promise.resolve(responses.receive(url, options));
      if (url === '/app/home/api/decline') return Promise.resolve(typeof responses.decline === 'function' ? responses.decline(options) : responses.decline);
      if (url === '/app/home/api/recover') return Promise.resolve(typeof responses.recover === 'function' ? responses.recover(options) : responses.recover);
      throw new Error(`unexpected URL: ${url}`);
    }
  };
  const routed = asRouted(window);
  const listeners = {};
  const document = {
    readyState: 'complete',
    addEventListener(type, listener) { (listeners[type] = listeners[type] || []).push(listener); },
    removeEventListener(type, listener) { listeners[type] = (listeners[type] || []).filter(item => item !== listener); },
    createElement(tag) { return new Element(tag); },
    createTextNode(text) { return String(text); },
    querySelector(selector) { return selector === '[data-home-root]' ? root : null; },
    get activeElement() { return page.activeElement; },
    get visibilityState() { return page.visibility; }
  };
  page.activeElement = null;
  page.visibility = 'visible';
  window.window = window;
  // The originals list mounts on its own page only.
  window.location = { pathname: '/app/home/originals/' };
  class FixtureDate extends Date { constructor(...args) { super(...(args.length ? args : [2026, 8, 5])); } }
  const context = vm.createContext({ window, document, Date: FixtureDate });
  loadWindowCatalog(context);
  vm.runInContext(fs.readFileSync(path.join(__dirname, '../../solstone-core-convey-shell/assets/static/date_format.js'), 'utf8'), context);
  if (labels) window.JournalFormat.installStreamLabels({ status: 'complete', labels });
  if (options.clock) window.JournalClock = options.clock;
  const load = () => vm.runInNewContext(source, { document, Promise, setImmediate, window, Set }, { filename: 'removals.js' });
  load();
  vm.runInNewContext(`${viewRuntime}\n${HOME_STANDIN}`, { window, document, Set, Map, Promise }, { filename: 'view-runtime.js' });
  mountView(window, document, 'home');
  await settle();
  const card = root.children[0];
  assert(card, 'card mounted');
  card.calls = calls;
  card.window = window;
  card.routed = routed;
  card.timerCount = () => timers.size;
  card.tick = async function () {
    const entry = timers.entries().next().value;
    assert(entry, 'one observation timer exists');
    timers.delete(entry[0]); entry[1](); await settle();
  };
  // Leaves the list as the shell does, and comes back to the place it kept.
  card.comeBack = async function (between) {
    routed.place = JSON.parse(JSON.stringify(routed.kept.save().state));
    await card.replace('other');
    between?.();
    const next = await card.replace('home');
    routed.place = null;
    return next;
  };
  card.replace = async function (appName, replay) {
    root = appName === 'home' ? new Element() : null;
    window.location.pathname = appName === 'home' ? '/app/home/originals/' : '/app/' + appName;
    if (replay) load();
    mountView(window, document, appName);
    await settle();
    const next = root?.children[0];
    if (next) { next.calls = calls; next.timerCount = card.timerCount; next.tick = card.tick; }
    return next;
  };
  card.view = async function (visibility) {
    page.visibility = visibility;
    for (const listener of listeners.visibilitychange || []) listener();
    await settle();
  };
  // `pin` is false for a device's own lock, which covers the page without asking for the PIN.
  card.lock = function (pin = true) {
    window.solDashboardLock = { covered: true };
    routed.resting = true;
    if (pin) routed.visits += 1;
  };
  card.unlock = async function () {
    window.solDashboardLock.covered = routed.resting = false;
    await routed.returned();
  };
  card.refresh = async function () {
    window.HomeOriginals.refresh();
    await settle();
  };
  return card;
}

function click(card, action, markId) {
  const control = card.controls.find((item) => (
    item.dataset.removalAction === action && (markId === undefined || item.dataset.markId === markId)
  ));
  assert(control, `${action} control present`);
  control.click();
}

function clickSelect(card, markId) {
  const control = card.selects.find((item) => item.dataset.markId === markId);
  assert(control, `select ${markId} present`);
  control.click();
}

function posts(card, url) {
  return card.calls.filter((item) => item.url === url && item.options && item.options.method === 'POST');
}

async function approve(card, markId) {
  click(card, 'approve', markId);
  await settle();
  click(card, 'confirm');
  await settle();
}

async function confirmation(card, markId) {
  click(card, 'approve', markId);
  await settle();
}

function marked(id, origin, count, stream) {
  return {
    id,
    state: 'marked',
    origin,
    day: '20260101',
    stream,
    count,
    bytes: count,
    size: `${count} B`,
    marked_at: '2026-01-02T10:00:00Z'
  };
}

function confirmSection(card) {
  return card.innerHTML.match(/<section class="removals-card-confirm[^"]*"[\s\S]*?<\/section>/)?.[0] || '';
}

function copyFor(copy, prefix, count) {
  return copy[`${prefix}_${Number(count) === 1 ? 'one' : 'many'}`];
}

function outcome(card) {
  return card.innerHTML.match(/<section class="removals-card-outcome">([\s\S]*?)<\/section>/)?.[1] || '';
}

function assertDeclineOutcomeHasNoDeletingCopy(card, copy) {
  const deleting = [
    'done.unknown',
    'done.refused_none_one',
    'done.refused_none_many',
    'done.clause_deleted_one',
    'done.clause_deleted_many',
    'done.clause_not_removed_one',
    'done.clause_not_removed_many',
    'done.clause_halted'
  ].map((key) => copy[key]);
  const rendered = outcome(card);
  for (const value of deleting) {
    assert(!rendered.includes(value), `decline rendered deleting copy: ${value}`);
  }
}

async function reviewTransportCases(source) {
  const row = marked('same-id', 'policy', 1, 'camera');
  const first = '{"root_observation":"root-a","marks":[{"id":"same-id","bytes":9007199254740993,"text":"quote\\\" and \\\\ and é"}]}';
  const changed = first.replace('9007199254740993', '9007199254740994');
  const rootChanged = first.replace('root-a', 'root-b');
  const list = context => ({ state: 'list.ready', removals: [row], review_context: context });
  for (const next of [changed, rootChanged, null]) {
    const card = await boot(source, [list(first), list(next)], {});
    clickSelect(card, row.id);
    click(card, 'delete-selected');
    const oldConfirm = card.controls.find(item => item.dataset.removalAction === 'confirm');
    const oldDecline = card.controls.find(item => item.dataset.removalAction === 'decline');
    const oldSelect = card.selects[0];
    assert(oldConfirm && oldDecline && oldSelect);
    await card.refresh();
    assert(!card.innerHTML.includes('removals-card-confirm'), 'changed context clears confirmation');
    assert(!card.innerHTML.includes(' checked'), 'changed context clears selection');
    oldConfirm.click(); oldDecline.click(); oldSelect.click();
    await settle();
    assert.strictEqual(posts(card, '/app/home/api/approve').length, 0);
    assert.strictEqual(posts(card, '/app/home/api/decline').length, 0);
    assert(!card.innerHTML.includes(' checked'), 'detached checkbox cannot revive selection');
  }
  const unchanged = await boot(source, [list(first), list(first)], { approve: { state: 'approve.refused_before_start' } });
  clickSelect(unchanged, row.id);
  click(unchanged, 'delete-selected');
  await unchanged.refresh();
  assert(unchanged.innerHTML.includes(' checked'), 'unchanged context retains selection');
  assert(unchanged.innerHTML.includes('removals-card-confirm'), 'unchanged context retains confirmation');
  click(unchanged, 'confirm'); await settle();
  const approved = JSON.parse(posts(unchanged, '/app/home/api/approve')[0].options.body);
  assert.strictEqual(approved.review_context, first, 'opaque values survive outer JSON round trip');
  assert.deepStrictEqual(approved.mark_ids, [row.id]);
  const decline = await boot(source, list(changed), { decline: { state: 'declined.refused' } });
  click(decline, 'decline', row.id); await settle();
  assert.strictEqual(JSON.parse(posts(decline, '/app/home/api/decline')[0].options.body).review_context, changed);
  let resolveOld;
  const late = new Promise(resolve => { resolveOld = resolve; });
  const overlap = await boot(source, [list(first), () => late, list(changed)], {});
  clickSelect(overlap, row.id);
  const olderRefresh = overlap.refresh();
  await overlap.refresh();
  resolveOld(list(first)); await olderRefresh; await settle();
  assert(!overlap.innerHTML.includes(' checked'), 'older refresh cannot restore selection');
  const oldMissing = await boot(source, { state: 'list.ready', removals: [row], review_context: null }, {});
  assert(!oldMissing.controls.some(item => item.dataset.removalAction === 'approve'), 'missing context has no action fallback');
}

// The first page and the week page carry no originals list: it mounts only on
// its own page, and nowhere else reads it through this script.
async function assertStaysOff(source, pathname) {
  const root = new Element();
  const calls = [];
  const listeners = {};
  const window = { createViewReady: () => () => {},
    location: { pathname },
    apiJson(url) { calls.push(url); return new Promise(() => {}); },
    setTimeout() { return 1; },
    clearTimeout() {},
  };
  window.window = window;
  asRouted(window);
  const document = {
    readyState: 'complete',
    addEventListener(type, listener) { (listeners[type] = listeners[type] || []).push(listener); },
    removeEventListener() {},
    createElement(tag) { return new Element(tag); },
    createTextNode(text) { return String(text); },
    querySelector(selector) { return selector === '[data-home-root]' ? root : null; }
  };
  const context = vm.createContext({ document, Promise, setImmediate, window, Set });
  loadWindowCatalog(context);
  vm.runInContext(source, context, { filename: 'removals.js' });
  vm.runInNewContext(`${viewRuntime}\n${HOME_STANDIN}`, { window, document, Set, Map, Promise }, { filename: 'view-runtime.js' });
  mountView(window, document, 'home');
  await settle();
  assert.strictEqual(root.children.length, 0, `nothing mounts on ${pathname}`);
  assert.deepStrictEqual(calls, [], `nothing is read on ${pathname}`);
}

async function main() {
  const manifestDir = process.argv[2];
  if (!manifestDir) throw new Error('manifest directory required');
  const source = fs.readFileSync(path.join(manifestDir, 'assets/removals.js'), 'utf8');
  const copy = ORIGINALS_ENGLISH;
  await reviewTransportCases(source);
  await assertStaysOff(source, '/app/home/');
  await assertStaysOff(source, '/app/home/week/20261019');

  const stream = '<img src=x onerror=stream>';
  const staged = 'chronicle/<img src=x onerror=staged>';
  const name = '<img src=x onerror=name>';
  const reason = '<img src=x onerror=reason>';
  const markedRow = marked('marked', 'policy', 1, stream);
  const failed = { id: 'failed', state: 'failed', day: '20260101', stream, staged };
  const escapedCard = await boot(
    source,
    { state: 'list.ready', removals: [markedRow, failed] },
    {
      approve: {
        state: 'approve.refused_after_start',
        removed_count: 0,
        not_removed_count: 1,
        refusals: [{ state: 'refusal.item_named', name, reason }]
      }
    }
  );
  await approve(escapedCard, 'marked');
  for (const value of [stream, name, reason]) {
    assert(!escapedCard.innerHTML.includes(value), `raw journal value rendered: ${value}`);
    assert(escapedCard.innerHTML.includes(escaped(value)), `escaped journal value missing: ${value}`);
  }
  assert(!escapedCard.innerHTML.includes(staged), 'raw staged path must not render');
  assert(escapedCard.innerHTML.includes(copy['failed.body']), 'failed.body bytes missing');
  assert(!escapedCard.innerHTML.includes('<img'), 'journal markup must not become live DOM');

  // Originals your retention settings marked move to the trash: their dialog
  // takes the trash's day count when the list carries it, and the form without
  // a number when it doesn't. Originals your backup copied keep theirs.
  const confirmationRows = [
    ['policy-one', 'policy', 1, 'kitchen-mic', 'confirm.body_policy_one_nodays', undefined],
    ['policy-many', 'policy', 2, 'kitchen-mic', 'confirm.body_policy_many_nodays', undefined],
    ['policy-one-days', 'policy', 1, 'kitchen-mic', 'confirm.body_policy_one', 1],
    ['policy-many-days', 'policy', 2, 'kitchen-mic', 'confirm.body_policy_many', 7],
    ['policy-bad-days', 'policy', 2, 'kitchen-mic', 'confirm.body_policy_many_nodays', 31],
    ['offload-one', 'offload', 1, 'kitchen-mic', 'confirm.body_offload_one', 7],
    ['offload-many', 'offload', 2, 'kitchen-mic', 'confirm.body_offload_many', undefined]
  ];
  for (const [id, origin, count, streamName, key, trashDays] of confirmationRows) {
    const row = marked(id, origin, count, streamName);
    const card = await boot(
      source,
      { state: 'list.ready', removals: [row], ...(trashDays === undefined ? {} : { trash_days: trashDays }) },
      { approve: { state: 'approve.refused_before_start', refusals: [] } }
    );
    await confirmation(card, id);
    const days = trashDays === 1 ? copy['confirm.days_one'] : rendered(copy, 'confirm.days_many', { n: trashDays });
    assert(card.innerHTML.includes(rendered(copy, key, { n: count, date: row.day, stream: streamName, days })), `${id} renders ${key}`);
    const section = confirmSection(card);
    const toTrash = origin === 'policy';
    assert.strictEqual(section.includes('removals-card-confirm--trash'), toTrash, `${id}: the neutral box only for a move to the trash`);
    assert.strictEqual(section.includes('class="removals-go-trash"'), toTrash, `${id}: the primary button only for a move to the trash`);
    assert(section.includes(toTrash ? copy['confirm.go_trash'] : copyFor(copy, 'confirm.go', count)), `${id} names its act`);
  }

  // The page opens by linking to the retention settings only when the journal
  // says they marked the whole list, whatever this page's own rows are.
  const settingsLink = 'href="/app/settings/#storage"';
  for (const [all, linked] of [[true, true], [false, false], [undefined, false]]) {
    const rows = ['why-0', 'why-1'].map(id => marked(id, 'policy', 1, 'kitchen-mic'));
    const card = await boot(source, { state: 'list.ready', removals: rows, all_from_retention: all }, {});
    assert.strictEqual(card.innerHTML.includes(settingsLink), linked, `${all}: ${linked ? 'links' : 'does not link'} to the retention settings`);
  }

  // A seeded provenance label names the row; the stream key stays in its title.
  const labelledRow = marked('labelled', 'policy', 2, 'device_9e92ab54');
  const labelledCard = await boot(
    source,
    { state: 'list.ready', removals: [labelledRow] },
    { approve: { state: 'approve.refused_before_start', refusals: [] } },
    { device_9e92ab54: 'LABEL-ONE' }
  );
  const identityMatch = labelledCard.innerHTML.match(/<p class="removals-card-identity" data-removal-identity title="([^"]*)">([^<]*)<\/p>/);
  assert(identityMatch, 'labelled row states its identity');
  assert.strictEqual(identityMatch[1], 'device_9e92ab54');
  assert(identityMatch[2].includes('LABEL-ONE') && !identityMatch[2].includes('device_9e92ab54'), identityMatch[2]);

  const defaultRow = marked('default', 'policy', 2, '_default');
  const defaultCard = await boot(
    source,
    { state: 'list.ready', removals: [defaultRow] },
    { approve: { state: 'approve.refused_before_start', refusals: [] } }
  );
  assert(defaultCard.innerHTML.includes('data-removal-identity>Thu Jan 1</p>'));
  assert(!defaultCard.innerHTML.includes('20260101 ·'));
  assert(!defaultCard.innerHTML.replace(/ href="[^"]*"/g, '').includes('_default'), 'the key is only ever part of a link');
  await confirmation(defaultCard, 'default');
  assert(defaultCard.innerHTML.includes(defaultStreamRendered(copy, 'confirm.body_policy_many_nodays', {
    n: 2,
    date: '20260101',
    stream: '_default'
  })));
  assert(!defaultCard.innerHTML.includes('20260101 ·'));

  const outcomeRow = marked('outcome', 'policy', 5, 'kitchen-mic');
  const outcomeCard = await boot(
    source,
    { state: 'list.ready', removals: [outcomeRow] },
    {
      approve: {
        state: 'approve.halted',
        removed_count: 2,
        not_removed_count: 3,
        halted: true,
        refusals: [
          { state: 'refusal.item_named', name: 'left.flac', reason: 'kept' },
          { state: 'refusal.item_unnamed', reason: 'unnamed reason' }
        ]
      }
    }
  );
  await approve(outcomeCard, 'outcome');
  const clauses = [
    rendered(copy, 'done.clause_deleted_many', { n: 2 }),
    rendered(copy, 'done.clause_not_removed_many', { m: 3 }),
    copy['done.clause_halted']
  ].join(' ');
  assert(outcomeCard.innerHTML.includes(clauses));
  assert(outcomeCard.innerHTML.includes(rendered(copy, 'done.refused_item', { name: 'left.flac', reason: 'kept' })));
  assert(outcomeCard.innerHTML.includes(rendered(copy, 'done.refused_item_unnamed', { reason: 'unnamed reason' })));
  assert(outcomeCard.innerHTML.indexOf(clauses) < outcomeCard.innerHTML.indexOf('<ul>'));

  const declineStates = [
    ['declined.done', copy['done.kept_policy']],
    ['declined.partial', [
      rendered(copy, 'done.clause_kept_many', { n: 2 }),
      copy['done.clause_not_kept_one'],
      copy['done.clause_nothing_deleted'],
    ].join(' ')],
    ['declined.refused', copy['done.declined_failed']],
    ['declined.unknown', copy['done.declined_unknown']],
    ['tool.unavailable', copy['done.declined_failed']],
    ['request.too_large', rendered(copy, 'done.too_many', { n: 32 })],
    ['outcome.unknown', copy['done.declined_unknown']],
    ['request.invalid', '']
  ];
  for (const [state, expected] of declineStates) {
    const row = marked(`decline-${state}`, 'policy', 1, 'kitchen-mic');
    const card = await boot(
      source,
      { state: 'list.ready', removals: [row] },
      { decline: state === 'declined.partial' ? { state, declined_count: 2, refused_count: 1 } : { state } }
    );
    click(card, 'decline', row.id);
    await settle();
    assert(expected === '' || outcome(card).includes(expected), `decline renders ${state}`);
    assert(expected !== '' || outcome(card) === '', `decline renders nothing for ${state}`);
    assertDeclineOutcomeHasNoDeletingCopy(card, copy);
  }

  // Another window deleted or kept it first: it doesn't stay on the list, and
  // whether it was deleted isn't known here.
  {
    const gone = { state: 'declined.refused', mutation: { error: { reason: 'missing' } } };
    const marks = ['one', 'two', 'three'].map((id) => marked(id, 'policy', 1, 'kitchen-mic'));
    const booted = () => boot(source, [
      { state: 'list.ready', removals: marks },
      { state: 'list.ready', removals: marks.slice(1) }
    ], { decline: gone });
    const alone = await booted();
    click(alone, 'decline', 'one'); await settle();
    assert(outcome(alone).includes(copy['done.declined_gone']), 'the one that was chosen');
    const several = await booted();
    clickSelect(several, 'one'); clickSelect(several, 'two');
    click(several, 'keep-selected'); await settle();
    assert(outcome(several).includes(copy['done.declined_gone_some']), 'some of those that were chosen');
    for (const card of [alone, several]) {
      assert(!outcome(card).includes(copy['done.declined_failed']) && !outcome(card).includes(copy['done.clause_nothing_deleted']));
      assert(card.controls.some((item) => item.dataset.markId === 'two') && !card.controls.some((item) => item.dataset.markId === 'one'), 'the list is read again');
    }
  }

  const row = marked('decline-refresh', 'policy', 1, 'kitchen-mic');
  const declineRefreshCard = await boot(
    source,
    [
      { state: 'list.ready', removals: [row] },
      { state: 'outcome.unknown', removals: [] }
    ],
    { decline: { state: 'declined.done' } }
  );
  click(declineRefreshCard, 'decline', row.id);
  await settle();
  assert(declineRefreshCard.innerHTML.includes(copy['card.unavailable']));
  assert(outcome(declineRefreshCard).includes(copy['done.kept_policy']));
  assertDeclineOutcomeHasNoDeletingCopy(declineRefreshCard, copy);

  assert(escapedCard.innerHTML.includes('data-removal-select'), 'marked row is selectable');
  assert(
    !escapedCard.innerHTML.split('data-removal-row')[2]?.includes('data-removal-select'),
    'failed row is not selectable'
  );
  assert.strictEqual(
    (escapedCard.innerHTML.match(/data-removal-action="finish"/g) || []).length,
    1,
    'finish control is card-level'
  );

  const two = [
    marked('bulk-a', 'policy', 2, 'kitchen-mic'),
    marked('bulk-b', 'policy', 5, 'kitchen-mic')
  ];
  const bulkCard = await boot(
    source,
    { state: 'list.ready', removals: two },
    { approve: { state: 'approve.refused_before_start', refusals: [] } }
  );
  clickSelect(bulkCard, 'bulk-a');
  await settle();
  clickSelect(bulkCard, 'bulk-b');
  await settle();
  click(bulkCard, 'delete-selected');
  await settle();
  const selectedConfirm = confirmSection(bulkCard);
  assert(selectedConfirm.includes(copy['confirm.heading_many']));
  assert(selectedConfirm.includes(copy['confirm.go_trash']), 'a selection all marked by your retention settings moves to the trash');
  assert(selectedConfirm.includes('removals-card-confirm--trash'));
  assert(selectedConfirm.includes(rendered(copy, 'confirm.body_policy_selected_nodays', { n: 7 })));
  assert(!selectedConfirm.includes(copy['confirm.heading_one']));
  assert(!selectedConfirm.includes('20260101'));
  assert(!selectedConfirm.includes('kitchen-mic'));
  click(bulkCard, 'confirm');
  await settle();
  assert.strictEqual(posts(bulkCard, '/app/home/api/approve').length, 1);
  assert.strictEqual(posts(bulkCard, '/app/home/api/decline').length, 0);
  assert.deepStrictEqual(
    JSON.parse(posts(bulkCard, '/app/home/api/approve')[0].options.body).mark_ids,
    ['bulk-a', 'bulk-b']
  );

  // A selection holding both kinds: a lead with both counts, then what happens
  // to each kind, and the warning look, because part of it can't be undone.
  for (const trashDays of [undefined, 7]) {
    const mixRows = [
      marked('mix-p1', 'policy', 2, 'kitchen-mic'),
      marked('mix-o1', 'offload', 1, 'kitchen-mic'),
      marked('mix-p2', 'policy', 1, 'kitchen-mic')
    ];
    const card = await boot(
      source,
      { state: 'list.ready', removals: mixRows, ...(trashDays ? { trash_days: trashDays } : {}) },
      { approve: { state: 'approve.refused_before_start', refusals: [] } }
    );
    click(card, 'select-all');
    await settle();
    click(card, 'delete-selected');
    await settle();
    const section = confirmSection(card);
    const paragraphs = Array.from(section.matchAll(/<p>([\s\S]*?)<\/p>/g)).map((match) => match[1]);
    const days = rendered(copy, 'confirm.days_many', { n: trashDays });
    assert.deepStrictEqual(paragraphs, [
      rendered(copy, 'confirm.mixed_lead', { o: 1, p: 3 }),
      copy['confirm.mixed_offload_one'],
      rendered(copy, trashDays ? 'confirm.mixed_policy_many' : 'confirm.mixed_policy_many_nodays', { days })
    ], 'the lead, then the deleted kind, then the moved kind');
    assert(section.includes(copy['confirm.go_many']), 'a mixed selection keeps its delete button');
    assert(!section.includes('removals-card-confirm--trash') && !section.includes('removals-go-trash'), 'and the warning look');
  }
  {
    const offRows = [marked('off-a', 'offload', 1, 'kitchen-mic'), marked('off-b', 'offload', 2, 'kitchen-mic')];
    const card = await boot(source, { state: 'list.ready', removals: offRows, trash_days: 7 }, {});
    click(card, 'select-all');
    await settle();
    click(card, 'delete-selected');
    await settle();
    const section = confirmSection(card);
    assert(section.includes(rendered(copy, 'confirm.body_offload_selected', { n: 3 })));
    assert(section.includes(copy['confirm.go_many']));
    assert(!section.includes('removals-card-confirm--trash') && !section.includes('removals-go-trash'), 'originals your backup copied keep the warning look');
  }

  const over = Array.from({ length: 33 }, (_, index) => marked(`cap-${index}`, 'policy', 1, 'kitchen-mic'));
  const overCard = await boot(
    source,
    { state: 'list.ready', removals: over },
    { approve: { state: 'approve.deleted' } }
  );
  click(overCard, 'select-all');
  await settle();
  // The cap is stated on the live count the moment the selection passes it,
  // not as a standing number beside a 20-row page. G1-204.
  assert(overCard.innerHTML.includes(rendered(copy, 'bulk.selected_over_cap', { n: 33, max: 32 })),
    'over-cap selection states the cap');
  assert(!/choose up to \d+ items per action/.test(overCard.innerHTML),
    'the standing scope sentence no longer names a cap');
  click(overCard, 'delete-selected');
  await settle();
  assert(outcome(overCard).includes(rendered(copy, 'done.too_many', { n: 32 })));
  assert.strictEqual(confirmSection(overCard), '');
  assert.strictEqual(posts(overCard, '/app/home/api/approve').length, 0);

  const pagedRows = Array.from({ length: 25 }, (_, index) => marked(`page-${index}`, 'policy', 1, 'mic'));
  const pagedCard = await boot(source, [{ state: 'list.ready', removals: pagedRows.slice(0, 20), offset: 0, next_offset: 20, total_rows: 25 }, { state: 'list.ready', removals: pagedRows.slice(20), offset: 20, next_offset: null, total_rows: 25 }], { approve: { state: 'approve.refused_before_start', refusals: [] } });
  assert.strictEqual(pagedCard.selects.length, 20);
  clickSelect(pagedCard, 'page-0');
  click(pagedCard, 'delete-selected');
  const previousPageConfirm = pagedCard.controls.find(control => control.dataset.removalAction === 'confirm');
  click(pagedCard, 'next');
  previousPageConfirm.click();
  assert.strictEqual(posts(pagedCard, '/app/home/api/approve').length, 0, 'old page confirmation cannot submit during navigation');
  await settle();
  assert.strictEqual(pagedCard.selects.length, 5);
  assert(pagedCard.calls.some(call => call.url.endsWith('?offset=20')));
  assert(!pagedCard.innerHTML.includes('1 selected'), 'page navigation clears selection');
  clickSelect(pagedCard, 'page-24');
  click(pagedCard, 'delete-selected');
  assert.strictEqual(posts(pagedCard, '/app/home/api/approve').length, 0);
  click(pagedCard, 'confirm');
  await settle();
  assert.deepStrictEqual(JSON.parse(posts(pagedCard, '/app/home/api/approve')[0].options.body).mark_ids, ['page-24'], 'approval includes only the explicitly selected current-page item');

  const oversizedCard = await boot(source, [
    { state: 'list.review_too_large', removals: [pagedRows[0]], review_context: null, offset: 0, next_offset: 1, total_rows: 2 },
    { state: 'list.ready', removals: [pagedRows[1]], offset: 1, next_offset: null, total_rows: 2 },
  ], {});
  assert(oversizedCard.innerHTML.includes(copy['card.too_large']));
  assert(oversizedCard.innerHTML.includes('/app/support/'));
  assert(!oversizedCard.controls.some(control => ['approve', 'decline', 'select-all'].includes(control.dataset.removalAction)), 'oversized evidence never grants an action');
  click(oversizedCard, 'next');
  await settle();
  assert.strictEqual(oversizedCard.selects.length, 1, 'an unavailable item does not block reviewing the next item');

  const failedOnly = { id: 'failed-only', state: 'failed', day: '20260101', stream: 'kitchen-mic' };
  const recoverCard = await boot(
    source,
    [
      { state: 'list.ready', removals: [failedOnly] },
      { state: 'list.empty', removals: [] }
    ],
    { recover: { state: 'recover.done', finished_count: 1 } }
  );
  click(recoverCard, 'finish');
  await settle();
  assert(confirmSection(recoverCard).includes(copy['confirm.recover.heading']));
  assert(confirmSection(recoverCard).includes(copy['confirm.recover.body']));
  click(recoverCard, 'confirm-finish');
  await settle();
  assert.strictEqual(posts(recoverCard, '/app/home/api/recover').length, 1);
  assert.strictEqual(posts(recoverCard, '/app/home/api/recover')[0].options.body, '{}');
  assert.strictEqual(posts(recoverCard, '/app/home/api/approve').length, 0);
  assert(outcome(recoverCard).includes(copy['done.recovered']));

  const leftoverCard = await boot(
    source,
    [
      { state: 'list.ready', removals: [failedOnly] },
      { state: 'list.ready', removals: [] }
    ],
    { recover: { state: 'recover.failed', finished_count: 1, not_finished_count: 1 } }
  );
  click(leftoverCard, 'finish');
  await settle();
  click(leftoverCard, 'confirm-finish');
  await settle();
  assert(outcome(leftoverCard).includes(copy['done.recovered_leftover']));

  const unknownRefresh = await boot(
    source,
    [
      { state: 'list.ready', removals: [failedOnly] },
      { state: 'outcome.unknown', removals: [] }
    ],
    { recover: { state: 'recover.done', finished_count: 1 } }
  );
  click(unknownRefresh, 'finish');
  await settle();
  click(unknownRefresh, 'confirm-finish');
  await settle();
  assert(outcome(unknownRefresh).includes(copy['done.recover_unknown']));
  assert(!outcome(unknownRefresh).includes(copy['done.recovered']));

  const noneCard = await boot(
    source,
    [
      { state: 'list.ready', removals: [failedOnly] },
      { state: 'list.empty', removals: [] }
    ],
    { recover: { state: 'recover.none', finished_count: 0 } }
  );
  click(noneCard, 'finish');
  await settle();
  click(noneCard, 'confirm-finish');
  await settle();
  assert(outcome(noneCard).includes(copy['done.recovered_none']));

  const unavailableCard = await boot(
    source,
    [
      { state: 'list.ready', removals: [failedOnly] },
      { state: 'list.ready', removals: [failedOnly] }
    ],
    { recover: { state: 'tool.unavailable' } }
  );
  click(unavailableCard, 'finish');
  await settle();
  click(unavailableCard, 'confirm-finish');
  await settle();
  assert(outcome(unavailableCard).includes(copy['done.recover_failed']));

  const keepRows = [
    marked('keep-a', 'policy', 1, 'kitchen-mic'),
    marked('keep-b', 'policy', 1, 'kitchen-mic')
  ];
  const keepCard = await boot(
    source,
    { state: 'list.ready', removals: keepRows },
    { decline: { state: 'declined.done' } }
  );
  clickSelect(keepCard, 'keep-a');
  await settle();
  clickSelect(keepCard, 'keep-b');
  await settle();
  click(keepCard, 'keep-selected');
  await settle();
  assert.strictEqual(posts(keepCard, '/app/home/api/decline').length, 1);
  assert.strictEqual(posts(keepCard, '/app/home/api/approve').length, 0);
  assert.deepStrictEqual(
    JSON.parse(posts(keepCard, '/app/home/api/decline')[0].options.body).mark_ids,
    ['keep-a', 'keep-b']
  );

  const perRow = marked('per-row', 'policy', 1, 'kitchen-mic');
  const perRowApprove = await boot(
    source,
    { state: 'list.ready', removals: [perRow] },
    { approve: { state: 'approve.refused_before_start', refusals: [] } }
  );
  await approve(perRowApprove, 'per-row');
  assert.strictEqual(posts(perRowApprove, '/app/home/api/approve').length, 1);
  assert.deepStrictEqual(
    JSON.parse(posts(perRowApprove, '/app/home/api/approve')[0].options.body).mark_ids,
    ['per-row']
  );
  const perRowDecline = await boot(
    source,
    { state: 'list.ready', removals: [perRow] },
    { decline: { state: 'declined.done' } }
  );
  click(perRowDecline, 'decline', 'per-row');
  await settle();
  assert.strictEqual(posts(perRowDecline, '/app/home/api/decline').length, 1);
  assert.deepStrictEqual(
    JSON.parse(posts(perRowDecline, '/app/home/api/decline')[0].options.body).mark_ids,
    ['per-row']
  );

  const leftoverZero = await boot(
    source,
    [
      { state: 'list.ready', removals: [failedOnly] },
      { state: 'list.ready', removals: [failedOnly] }
    ],
    { recover: { state: 'recover.done', finished_count: 0 } }
  );
  click(leftoverZero, 'finish');
  await settle();
  click(leftoverZero, 'confirm-finish');
  await settle();
  assert(outcome(leftoverZero).includes(copy['done.recover_failed']));
  assert(!outcome(leftoverZero).includes(copy['done.recovered']));
  assert(!outcome(leftoverZero).includes(copy['done.recovered_none']));

  const oneOfTwo = [
    marked('one-select', 'policy', 1, 'kitchen-mic'),
    marked('other-select', 'policy', 5, 'kitchen-mic')
  ];
  const oneSelectCard = await boot(
    source,
    { state: 'list.ready', removals: oneOfTwo },
    { approve: { state: 'approve.refused_before_start', refusals: [] } }
  );
  clickSelect(oneSelectCard, 'one-select');
  await settle();
  click(oneSelectCard, 'delete-selected');
  await settle();
  const oneSelectConfirm = confirmSection(oneSelectCard);
  assert(oneSelectConfirm.includes(rendered(copy, 'confirm.body_policy_one_nodays', {
    n: 1,
    date: '20260101',
    stream: 'kitchen-mic'
  })));
  assert(!oneSelectConfirm.includes(rendered(copy, 'confirm.body_policy_selected_nodays', { n: 1 })));

  const selectMix = [
    marked('sel-a', 'policy', 1, 'kitchen-mic'),
    marked('sel-b', 'policy', 1, 'kitchen-mic'),
    { id: 'sel-failed', state: 'failed', day: '20260101', stream: 'kitchen-mic' }
  ];
  const selectCard = await boot(
    source,
    { state: 'list.ready', removals: selectMix },
    { approve: { state: 'approve.deleted' }, decline: { state: 'declined.done' } }
  );
  click(selectCard, 'select-all');
  await settle();
  assert(selectCard.innerHTML.includes(rendered(copy, 'bulk.selected_many', { n: 2 })));
  const failedArticle = selectCard.innerHTML.match(
    /<article[^>]*data-mark-id="sel-failed"[^>]*>[\s\S]*?<\/article>/
  )?.[0] || '';
  assert(failedArticle, 'failed row present after select-all');
  assert(!failedArticle.includes(' checked'), 'failed row is not checked');
  click(selectCard, 'clear-selection');
  await settle();
  assert(!selectCard.innerHTML.includes(rendered(copy, 'bulk.selected_many', { n: 2 })));
  assert(!selectCard.innerHTML.includes(copy['bulk.selected_one']));
  assert(
    !selectCard.controls.some(control => ['delete-selected', 'keep-selected', 'clear-selection'].includes(control.dataset.removalAction)),
    'the choices for a selection appear only with one'
  );
  assert.strictEqual(posts(selectCard, '/app/home/api/approve').length, 0);
  assert.strictEqual(posts(selectCard, '/app/home/api/decline').length, 0);
  assert.strictEqual(confirmSection(selectCard), '');

  // G1-30. Four identical rows used to repeat the same two shared sentences
  // four times. They are stated once above the list now; the row keeps only
  // what differs between rows -- its date and stream, its count and size, and
  // its own actions -- and none of the selection behaviour moves.
  const occurrences = (haystack, needle) => haystack.split(needle).length - 1;
  const sharedNote = (card) => (
    card.innerHTML.match(/<p class="removals-card-origin" data-removals-note>([\s\S]*?)<\/p>/)?.[1] || ''
  );
  const identical = Array.from(
    { length: 4 },
    (_, index) => marked(`same-${index}`, 'policy', 2, 'kitchen-mic')
  );
  const noteCard = await boot(
    source,
    { state: 'list.ready', removals: identical },
    { approve: { state: 'approve.deleted' }, decline: { state: 'declined.done' } }
  );

  // The origin sentences carry their own count now, so the expectation is the
  // rendered sentence (4 rows x 2 originals = 8), not the raw template.
  for (const key of ['row.origin_policy_many', 'row.kept_many']) {
    const expected = rendered(copy, key, { n: 8 });
    assert.strictEqual(
      occurrences(noteCard.innerHTML, expected),
      1,
      `${key} is stated once for the list, not once per row`
    );
    assert(sharedNote(noteCard).includes(expected), `the shared note carries ${key}`);
  }
  assert(
    noteCard.innerHTML.indexOf('data-removals-note') < noteCard.innerHTML.indexOf('data-removal-row'),
    'the shared note sits above the first row'
  );

  const articles = Array.from(noteCard.innerHTML.matchAll(
    /<article[^>]*data-removal-row[^>]*>[\s\S]*?<\/article>/g
  )).map((match) => match[0]);
  assert.strictEqual(articles.length, identical.length, 'every marked record still renders its own row');
  articles.forEach((article, index) => {
    const id = `same-${index}`;
    assert(article.includes(`data-mark-id="${id}"`), `row ${id} keeps its mark id`);
    for (const key of ['row.origin_policy_one', 'row.origin_policy_many', 'row.kept_one', 'row.kept_many']) {
      assert(!article.includes(copy[key]), `row ${id} must not repeat ${key}`);
    }
    assert(article.includes('data-removal-identity'), `row ${id} still states its date and stream`);
    // G1-203: the label names the source the way the owner says it, so the
    // exact stream key rides in the title where the decision can be checked.
    assert(article.includes('title="kitchen-mic"'), `row ${id} carries its exact stream key`);
    assert(
      article.includes(rendered(copy, 'row.what_many', { n: 2, size: '2 B' })),
      `row ${id} still states its count and size`
    );
    assert(article.includes('data-removal-select'), `row ${id} is still individually selectable`);
    for (const action of ['approve', 'decline']) {
      assert(
        noteCard.controls.some((control) => (
          control.dataset.removalAction === action && control.dataset.markId === id
        )),
        `row ${id} still exposes its ${action} action`
      );
    }
  });

  // Selection still spans the whole list and a bulk action still means "every
  // selected record", counted in originals rather than rows.
  click(noteCard, 'select-all');
  await settle();
  assert(noteCard.innerHTML.includes(rendered(copy, 'bulk.selected_many', { n: 4 })));
  click(noteCard, 'delete-selected');
  await settle();
  assert(
    confirmSection(noteCard).includes(rendered(copy, 'confirm.body_policy_selected_nodays', { n: 8 })),
    'the bulk confirmation still counts originals across the selection'
  );
  click(noteCard, 'confirm');
  await settle();
  assert.deepStrictEqual(
    JSON.parse(posts(noteCard, '/app/home/api/approve')[0].options.body).mark_ids,
    ['same-0', 'same-1', 'same-2', 'same-3']
  );

  // A mixed list keeps both origins distinguishable, still once each.
  const mixedCard = await boot(
    source,
    {
      state: 'list.ready',
      removals: [
        marked('mix-policy', 'policy', 1, 'kitchen-mic'),
        marked('mix-offload', 'offload', 3, 'kitchen-mic')
      ]
    },
    { approve: { state: 'approve.refused_before_start', refusals: [] } }
  );
  // 1 policy original and 3 offload originals, so 4 kept. Each clause names its
  // own count, which is what tells the reader which rows it covers.
  const mixedCounts = { 'row.origin_policy_one': 1, 'row.origin_offload_many': 3, 'row.kept_many': 4 };
  for (const [key, n] of Object.entries(mixedCounts)) {
    const expected = rendered(copy, key, { n });
    assert(sharedNote(mixedCard).includes(expected), `the mixed note carries ${key}`);
    assert.strictEqual(occurrences(mixedCard.innerHTML, expected), 1, `${key} is stated once`);
  }
  // Rendered with the counts this list actually has, so the negative still has
  // teeth: an unrendered `{n}` would be trivially absent.
  const mixedAbsent = { 'row.origin_policy_many': 1, 'row.origin_offload_one': 3, 'row.kept_one': 4 };
  for (const [key, n] of Object.entries(mixedAbsent)) {
    assert(
      !sharedNote(mixedCard).includes(rendered(copy, key, { n })),
      `the mixed note must not carry ${key}`
    );
  }

  // Nothing marked means no shared note, and the unfinished row still explains
  // itself: "nothing is waiting on you" and "a deletion stopped" stay distinct.
  const failedOnlyCard = await boot(
    source,
    { state: 'list.ready', removals: [failedOnly] },
    { recover: { state: 'recover.done', finished_count: 1 } }
  );
  assert(!failedOnlyCard.innerHTML.includes('data-removals-note'), 'no shared note when nothing is marked');
  assert(failedOnlyCard.innerHTML.includes(copy['failed.body']), 'the unfinished row still explains itself');
  assert(!failedOnlyCard.innerHTML.includes(copy['card.empty']), 'unfinished is not the empty state');
  await rowLines(source);
  await focusStays(source);
  await heldAndReadAgain(source);
  await movesOnlyToAList(source);
  await neverSent(source);
  await lostReplies(source);
  await readAgainAfterADeletion(source);
  await asyncReceiving(source);
  await groupRuns(source);
  await runningElsewhere(source);
  await heldElsewhere(source);
  await saysWhatItCameTo(source);
  await selectionsSayWhereEachFileGoes(source);
  await comesBackAsLeft(source);
  await uncountedSelections(source);
  await lateSelectionAnswers(source);
  await questionsFollowTheTicks(source);
}

// Each row says what its original holds. Silence, an original nothing has read,
// one that couldn't be read and one kept private must never read the same.
async function rowLines(source) {
  const line = (says, text) => ({ says, ...(text === undefined ? {} : { text }) });
  const says = [
    line('heard', 'we land at <b>noon</b>'), line('shown', 'gate 12'), line('described', 'a harbor map'),
    line('nothing_heard'), line('nothing_shown'), line('not_read'), line('unreadable'), line('private')
  ];
  const removals = says.map((item, index) => ({ ...marked(`line-${index}`, 'policy', 1, 'kitchen mic'), dir: '100000_300', line: item }));
  removals.push({ ...marked('line-none', 'policy', 1, 'kitchen mic'), dir: '100000_300' });
  removals.push({ ...marked('line-new', 'policy', 1, 'kitchen mic'), dir: '100000_300', line: line('toString') });
  const card = await boot(source, { state: 'list.ready', removals }, {});
  const lines = Array.from(card.innerHTML.matchAll(/<p class="removals-card-line[^>]*data-removal-line="([^"]*)">([\s\S]*?)<\/p>/g));
  assert.deepStrictEqual(lines.map(match => match[1]), says.map(item => item.says), 'a row without a line it knows leaves it out');
  assert.strictEqual(new Set(lines.map(match => match[2])).size, says.length, 'no two of them read the same');
  assert(lines[0][2].includes('we land at &lt;b&gt;noon&lt;/b&gt;'), 'the words are text, never markup');
  assert.strictEqual(card.innerHTML.split('href="/app/memories/20260101?stream=kitchen%20mic#100000_300"').length - 1, removals.length, 'every row opens its own moment');
}

// Every answer draws the list again. The owner going through it by keyboard
// must not be sent back to the top of the page each time.
// What is on the page stays until something else has been read, and what got no
// answer is asked again when the page returns.
async function heldAndReadAgain(source) {
  const rows = [0, 1, 2].map((index) => marked(`row-${index}`, 'policy', 1, 'mic'));
  const page = (offset) => ({
    state: 'list.ready', review_context: `ctx-${offset}`, removals: [rows[offset]],
    offset, next_offset: offset < 2 ? offset + 1 : null, total_rows: 3,
  });
  const offline = () => Promise.reject(new Error('offline'));
  const running = { generation: '1', state: 'running', worker_settled: false, cancellation_requested: false, report: null };
  let answer = page;
  const card = await boot(source, (url) => answer(Number(/offset=(\d+)/.exec(url)[1])), {
    approve: { state: 'approve.started', generation: '1' }, receive: () => running,
  });
  const shown = () => card.selects.map((item) => item.dataset.markId).join();
  clickSelect(card, 'row-0');
  const before = card.innerHTML;
  answer = offline;
  click(card, 'next'); await settle();
  assert.strictEqual(card.innerHTML, before, 'the page and what is selected on it stay');
  const slow = deferred();
  answer = () => slow.promise;
  click(card, 'next'); await settle();
  card.routed.ctx.cancelMove();
  slow.resolve(page(1)); await settle();
  assert.strictEqual(card.innerHTML, before, 'a page that was given up is not drawn');
  answer = page;
  click(card, 'next'); await settle();
  click(card, 'next'); await settle();
  assert.strictEqual(shown(), 'row-2');
  click(card, 'previous'); await settle();
  assert.strictEqual(shown(), 'row-1');

  answer = offline;
  await card.refresh();
  assert.strictEqual(shown(), '');
  answer = page;
  await card.routed.returned();
  assert.strictEqual(shown(), 'row-1', 'the same page of the list');

  click(card, 'approve', 'row-1'); await settle();
  card.routed.resting = true;
  click(card, 'confirm'); await settle();
  const asked = () => card.calls.filter((call) => call.url === '/app/home/api/approve/1').length;
  assert.strictEqual(card.timerCount(), 0, 'nothing is asked while the page is away');
  const reads = asked();
  card.routed.resting = false;
  await card.routed.returned();
  assert.strictEqual(asked(), reads + 1);
  assert.strictEqual(card.timerCount(), 1, 'and it is followed again');
  assert.strictEqual(posts(card, '/app/home/api/approve').length, 1, 'the deletion itself is sent once');

  click(card, 'next'); await settle();
  assert.strictEqual(shown(), 'row-2', 'the list can be gone through while a deletion is at work');
  assert(card.innerHTML.includes('data-removal-operation'), 'which stays in view');
  click(card, 'previous'); await settle();
  assert.strictEqual(shown(), 'row-1');
}

// A list the journal couldn't read is no page to move to, and one the owner has
// begun something on is not taken away.
async function movesOnlyToAList(source) {
  const rows = [0, 1].map((index) => marked(`row-${index}`, 'policy', 1, 'mic'));
  const page = (offset) => ({
    state: 'list.ready', review_context: `ctx-${offset}`, removals: [rows[offset]],
    offset, next_offset: offset < 1 ? offset + 1 : null, total_rows: 2,
  });
  let answer = page;
  const waiting = deferred();
  const card = await boot(source, (url) => answer(Number(/offset=(\d+)/.exec(url)[1])), { approve: () => waiting.promise });
  const before = card.innerHTML;
  answer = () => ({ state: 'list.register_unavailable', removals: [], offset: undefined });
  click(card, 'next'); await settle();
  assert.strictEqual(card.innerHTML, before, 'the page on it stays');
  const slow = deferred();
  answer = () => slow.promise;
  click(card, 'next'); await settle();
  await approve(card, 'row-0');
  slow.resolve(page(1)); await settle();
  assert.strictEqual(posts(card, '/app/home/api/approve').length, 1);
  assert.deepStrictEqual(card.selects.map((item) => item.dataset.markId), ['row-0'], 'the deletion begun meanwhile keeps its page');
}

// A page asked for before a deletion ended still lists what that took, whichever
// of the two is answered first.
async function readAgainAfterADeletion(source) {
  for (const pageFirst of [false, true]) {
    let rows = [0, 1, 2].map((index) => marked(`row-${index}`, 'policy', 1, 'mic'));
    const page = (offset, of) => ({
      state: 'list.ready', review_context: `ctx-${of.length}-${offset}`, removals: offset ? of.slice(2) : of.slice(0, 2),
      offset, next_offset: offset ? null : 2, total_rows: of.length,
    });
    const running = { generation: '1', state: 'running', worker_settled: false, cancellation_requested: false, report: null };
    let status = running;
    let answer = (offset) => page(offset, rows);
    const card = await boot(source, (url) => answer(Number(/offset=(\d+)/.exec(url)[1])), {
      approve: { state: 'approve.started', generation: '1' }, receive: () => status,
    });
    const shown = () => card.selects.map((item) => item.dataset.markId).join();
    await approve(card, 'row-0');
    click(card, 'next'); await settle();
    assert.strictEqual(shown(), 'row-2');
    const held = [];
    answer = (offset) => { const wait = deferred(); held.push({ wait, from: page(offset, rows) }); return wait.promise; };
    click(card, 'previous'); await settle();
    rows = rows.slice(1);
    status = { ...running, state: 'completed', worker_settled: true };
    await card.tick(); await settle();
    assert.strictEqual(held.length, 2, 'the list is read when the deletion ends');
    for (const { wait, from } of pageFirst ? held.splice(0) : held.splice(0).reverse()) { wait.resolve(from); await settle(); }
    while (held.length) { const { wait, from } = held.shift(); wait.resolve(from); await settle(); }
    assert.strictEqual(shown(), 'row-1,row-2', pageFirst ? 'the page first' : 'the list first');
  }
}

// What never left the page is said so. The list and what was chosen stand, and
// it can be pressed again.
async function neverSent(source) {
  const removals = ['one', 'two'].map((id) => marked(id, 'policy', 1, 'mic'));
  removals.push({ ...marked('three', 'policy', 1, 'mic'), state: 'failed' });
  const held = () => Promise.reject(Object.assign(new Error('held back'), { outcome: 'not_sent' }));
  const card = await boot(source, { state: 'list.ready', removals }, { approve: held, decline: held, recover: { then: (_yes, no) => held().catch(no) } });
  const reads = () => card.calls.filter((call) => call.url.startsWith('/app/home/api/removals?')).length;
  const before = reads();
  const chosen = () => (card.innerHTML.match(/<input[^>]*data-removal-select[^>]* checked/g) || []).length;
  const press = {
    approve: () => approve(card, 'one'),
    decline: async () => { click(card, 'decline', 'one'); await settle(); },
    recover: async () => {
      click(card, 'finish'); await settle();
      click(card, 'confirm-finish');
      assert(!card.innerHTML.includes('confirm-finish'), 'it can\'t be pressed twice');
      await settle();
    },
  };
  clickSelect(card, 'two');
  assert.strictEqual(chosen(), 1);
  for (const [act, go] of Object.entries(press)) {
    await go();
    assert(card.innerHTML.includes('it was not sent'), act);
    assert(!card.innerHTML.includes('data-removal-operation'), `${act}: nothing is said to be at work`);
    assert.strictEqual(chosen(), 1, `${act}: what was chosen`);
    assert.strictEqual(reads(), before, `${act}: the list isn't read for it`);
  }
  await press.approve();
  assert.strictEqual(posts(card, '/app/home/api/approve').length, 2, 'it can be pressed again');
}

// The reply to a change was lost, and the owner presses again. Whether the first
// one arrived, never did, or arrives only now, it is done once: the second is
// asked with the list as it is then, and nothing goes out without a press.
async function lostReplies(source) {
  const lost = () => Promise.reject(new TypeError('Failed to fetch'));
  const offered = (card, action, id) => card.controls.some((item) => item.dataset.removalAction === action && (!id || item.dataset.markId === id));
  for (const first of ['arrived', 'never arrived', 'arrives only now']) {
    // One original kept.
    {
      let waiting = ['one', 'two'].map((id) => marked(id, 'policy', 1, 'mic'));
      const kept = [];
      const keep = (options) => {
        const body = JSON.parse(options.body);
        const asked = JSON.parse(body.review_context).marks.filter((mark) => body.mark_ids.includes(mark.id));
        if (!asked.length || asked.some((mark) => !waiting.some((row) => row.id === mark.id))) return { state: 'declined.refused' };
        kept.push(...body.mark_ids);
        waiting = waiting.filter((row) => !body.mark_ids.includes(row.id));
        return { state: 'declined.done' };
      };
      let late = null;
      const card = await boot(source, () => ({ state: waiting.length ? 'list.ready' : 'list.empty', removals: waiting }), {
        decline(options) {
          if (posts(card, '/app/home/api/decline').length > 1) return keep(options);
          if (first === 'arrived') keep(options);
          if (first === 'arrives only now') late = () => keep(options);
          return lost();
        }
      });
      click(card, 'decline', 'one'); await settle();
      assert(outcome(card).includes(ORIGINALS_ENGLISH['done.declined_unknown']), `keep, ${first}: it is unclear`);
      assert.strictEqual(posts(card, '/app/home/api/decline').length, 1, `keep, ${first}: not sent again by itself`);
      assert.strictEqual(offered(card, 'decline', 'one'), first !== 'arrived', `keep, ${first}: offered as long as it is listed`);
      late?.();
      if (first !== 'arrived') { click(card, 'decline', 'one'); await settle(); }
      assert.deepStrictEqual(kept, ['one'], `keep, ${first}: once`);
      assert(!offered(card, 'decline', 'one') && offered(card, 'decline', 'two'), `keep, ${first}: the other still waits`);
    }
    // Deletions that stopped, finished.
    {
      let stopped = true, finished = 0, late = null, calls = 0;
      const finish = () => {
        if (!stopped) return { state: 'recover.none', finished_count: 0 };
        stopped = false; finished += 1;
        return { state: 'recover.done', finished_count: 1 };
      };
      const card = await boot(source, () => ({
        state: stopped ? 'list.ready' : 'list.empty', removals: stopped ? [{ ...marked('one', 'policy', 1, 'mic'), state: 'failed' }] : []
      }), {
        recover() {
          calls += 1;
          if (calls > 1) return finish();
          if (first === 'arrived') finish();
          if (first === 'arrives only now') late = finish;
          return lost();
        }
      });
      const press = async () => { click(card, 'finish'); await settle(); click(card, 'confirm-finish'); await settle(); };
      await press();
      assert(outcome(card).includes(ORIGINALS_ENGLISH['done.recover_unknown']), `finish, ${first}: it is unclear`);
      assert.strictEqual(calls, 1, `finish, ${first}: not sent again by itself`);
      assert.strictEqual(offered(card, 'finish'), first !== 'arrived', `finish, ${first}: offered as long as one is listed`);
      late?.();
      if (first !== 'arrived') await press();
      assert.strictEqual(finished, 1, `finish, ${first}: once`);
      assert(outcome(card).includes(ORIGINALS_ENGLISH[{ arrived: 'done.recover_unknown', 'never arrived': 'done.recovered', 'arrives only now': 'done.recovered_none' }[first]]));
      assert(!offered(card, 'finish'), `finish, ${first}: nothing is left to finish`);
    }
    // A group: the second part's reply is lost, and the group is answered again.
    for (const act of ['group-delete', 'group-keep']) {
      const name = `${act}, ${first}`;
      let late = null, attempts = 0;
      const j = standInJournal({ each(_, ids, journal) {
        attempts += 1;
        if (attempts !== 2) return {};
        const land = () => {
          journal[act === 'group-delete' ? 'sent' : 'kept'].push(ids);
          ids.forEach((id) => journal.waiting.delete(id));
        };
        if (first === 'arrived') land();
        if (first === 'arrives only now') late = land;
        return { start: lost() };
      } });
      const done = () => (act === 'group-delete' ? j.sent : j.kept).flat();
      const card = await answerGroup(source, j, act);
      assert(!going(card) && runSection(card).includes('it&#39;s unclear'), `${name}: it is over, and unclear`);
      assert.strictEqual(attempts, 2, `${name}: nothing more goes out by itself`);
      const again = async () => {
        click(card, act); await settle();
        late?.(); late = null;
        click(card, 'confirm');
        for (let turn = 0; turn < 12; turn += 1) await settle();
      };
      const overtaken = first === 'arrives only now';
      await again();
      if (overtaken) {
        assert.strictEqual(attempts, 2, `${name}: what was asked about has changed, so nothing goes out`);
        await again();
      }
      assert.deepStrictEqual(done().sort(), Array.from({ length: 6 }, (_, index) => String(100000 + index)), `${name}: each once`);
      assert.strictEqual(j.waiting.size, 0, `${name}: nothing is left`);
    }
  }
  // Deleting one: whatever became of it, there is no second press while this
  // page doesn't know, also after the list is read again.
  const card = await boot(source, { state: 'list.ready', removals: ['one', 'two'].map((id) => marked(id, 'policy', 1, 'mic')) }, { approve: lost });
  await approve(card, 'one');
  await card.refresh();
  assert(card.innerHTML.includes(ORIGINALS_ENGLISH['operation.unknown']));
  for (const control of card.controls.filter((item) => ['approve', 'decline'].includes(item.dataset.removalAction))) control.click();
  await settle();
  assert(!confirmSection(card), 'no dialog opens');
  assert.deepStrictEqual([posts(card, '/app/home/api/approve').length, posts(card, '/app/home/api/decline').length], [1, 0]);
}

async function focusStays(source) {
  const removals = ['one', 'two', 'three'].map(id => marked(id, 'policy', 1, 'mic'));
  const card = await boot(source, [
    { state: 'list.ready', removals }, { state: 'list.ready', removals: [removals[0], removals[2]] }
  ], { decline: { state: 'declined.done' } });
  const on = (action, id) => {
    const control = card.controls.find(item => item.dataset.removalAction === action && (id === undefined || item.dataset.markId === id));
    control.focus(); control.click();
  };
  card.selects[1].focus(); card.selects[1].click();
  assert.strictEqual(page.activeElement, card.selects[1], 'ticking a row leaves the owner on it');
  on('clear-selection');
  assert.strictEqual(page.activeElement?.dataset?.removalAction, 'select-all', 'the choices went, and focus with them');
  on('approve', 'two'); on('cancel');
  assert.deepStrictEqual({ ...page.activeElement.dataset }, { removalAction: 'approve', markId: 'two' }, 'cancel goes back to the button that asked');
  on('decline', 'two'); await settle();
  assert.deepStrictEqual({ ...page.activeElement.dataset }, { removalAction: 'decline', markId: 'three' }, 'keeping a row goes on to the next one');
}

function deferred() {
  let resolve, reject;
  const promise = new Promise((yes, no) => { resolve = yes; reject = no; });
  return { promise, resolve, reject };
}

// A stand-in for the journal's side of a group answer: what waits, one file to
// a mark, and what each answer did to it. `each` changes one batch's result.
function standInJournal({ marks = 6, each = () => ({}), device = 'field.watch', days = 30, backup = [] } = {}) {
  const waiting = new Map();
  const add = (id, more) => waiting.set(id, {
    ...marked(id, backup.includes(id) ? 'offload' : 'policy', 1, device), day: '20261203', dir: `${id}_60`, revision: `${id}-r1`, ...more
  });
  for (let index = 0; index < marks; index += 1) add(String(100000 + index));
  const file = row => `chronicle/${row.day}/${row.stream}/${row.dir}/audio.flac`;
  const j = { waiting, add, days, sent: [], kept: [], reviews: 0, cancels: 0, running: null, statuses: new Map(), url: null };
  const rows = () => Array.from(waiting.values());
  j.list = url => {
    j.url = url;
    return {
      state: waiting.size ? 'list.ready' : 'list.empty', removals: rows(), trash_days: j.days, running: j.running,
      groups: waiting.size ? [{ month: '202612', device, originals: waiting.size, bytes: waiting.size, failed: 0 }] : []
    };
  };
  const put = ids => ({
    to_trash: ids.filter(id => !backup.includes(id)).map(id => file(waiting.get(id))),
    permanent: ids.filter(id => backup.includes(id)).map(id => file(waiting.get(id)))
  });
  j.responses = {
    group(url, options) {
      if (url.includes('/group?')) {
        const all = put([...waiting.keys()]);
        const pinned = rows().map(({ id, revision, day, dir }) => ({ id, revision, day, dir }));
        const batches = [];
        while (pinned.length) batches.push(pinned.splice(0, 2));
        const part = files => ({ count: files.length, bytes: files.length });
        return {
          state: 'group.ready', trash_days: j.days, to_trash: part(all.to_trash), permanent: part(all.permanent),
          policy: all.to_trash.length > 0, backup: all.permanent.length > 0, batches, left_out: [], failed: 0
        };
      }
      j.reviews += 1;
      const asked = JSON.parse(options.body).marks;
      const changed = asked.filter(mark => waiting.get(mark.id)?.revision !== mark.revision).map(mark => mark.id);
      if (changed.length) return { state: 'review.changed', changed, trash_days: j.days };
      const ids = asked.map(mark => mark.id);
      return { state: 'review.ready', review_context: JSON.stringify(ids), trash_days: j.days, ...put(ids) };
    },
    approve(options) {
      const body = JSON.parse(options.body);
      assert.deepStrictEqual(JSON.parse(body.review_context), body.mark_ids, 'a batch is sent with its own review');
      const change = each(j.sent.length, body.mark_ids, j) || {};
      if (change.start) return change.start;
      j.sent.push(body.mark_ids);
      const generation = String(j.sent.length);
      const places = put(body.mark_ids);
      const targets = body.mark_ids.map(id => {
        const { day, stream, dir } = waiting.get(id);
        const mine = path => path.includes(`/${dir}/`);
        return { target: { day, stream, dir }, removed: places.permanent.filter(mine), trashed: places.to_trash.filter(mine), not_removed: [] };
      });
      const status = {
        generation, state: 'completed', worker_settled: true, cancellation_requested: false, actor_phase: 'done', reason_code: null,
        report: { outcome: { targets, halted: null }, trash: { count: 1, erase_at: null } }
      };
      change.status?.(status);
      j.statuses.set(generation, change.receive || (() => status));
      if (!change.keeps) body.mark_ids.forEach(id => waiting.delete(id));
      change.after?.(j);
      return { state: 'approve.started', generation };
    },
    receive(url) {
      const generation = url.split('/')[5];
      if (url.endsWith('/cancel')) { j.cancels += 1; return { generation, cancellation_requested: true }; }
      return j.statuses.get(generation)();
    },
    decline(options) {
      const ids = JSON.parse(options.body).mark_ids;
      const change = each(j.kept.length, ids, j) || {};
      if (change.start) return change.start;
      j.kept.push(ids);
      ids.forEach(id => waiting.delete(id));
      return { state: 'declined.done', requested_count: ids.length, declined_count: ids.length };
    }
  };
  return j;
}

// The settings and a backup can each put the same file on the list, as a row of
// its own. What a dialog says is what deleting exactly the ticked rows does.
function sharedRows() {
  const row = (id, from, stream, day, dir, names) => ({
    ...marked(id, from, names.length, stream), day, dir, files: names.map(name => `chronicle/${day}/${stream}/${dir}/${name}`)
  });
  return [
    row('part-kept', 'policy', 'watch', '20261203', '100000_60', ['a.flac', 'b.flac']),
    row('part-copied', 'offload', 'watch', '20261203', '100000_60', ['a.flac']),
    row('more-kept', 'policy', 'watch', '20261203', '100000_60', ['b.flac', 'c.flac']),
    row('all-kept', 'policy', 'watch', '20261203', '110000_60', ['a.flac', 'b.flac']),
    row('all-copied', 'offload', 'watch', '20261203', '110000_60', ['a.flac', 'b.flac']),
    row('one-kept', 'policy', 'watch', '20261203', '120000_60', ['a.flac']),
    row('one-copied', 'offload', 'watch', '20261203', '120000_60', ['a.flac']),
    // Another group: the same file name, but not the same file.
    row('apart', 'policy', 'phone', '20261104', '100000_60', ['a.flac'])
  ];
}

async function selectionsSayWhereEachFileGoes(source) {
  const expected = {
    'part-kept': { like: 'part-kept' },
    'part-copied': { like: 'part-copied' },
    'part-kept part-copied': { deletes: 1, moves: 1 },
    'part-kept more-kept': { deletes: 0, moves: 3 },
    'all-kept all-copied': { deletes: 2, moves: 0 },
    'one-kept one-copied': { like: 'one-copied' },
    'part-kept part-copied apart': { deletes: 1, moves: 2 },
    'all-copied apart': { deletes: 2, moves: 1 }
  };
  for (const removals of [sharedRows(), sharedRows().reverse()]) {
    const open = async (ticked, action, id) => {
      const card = await boot(source, { state: 'list.ready', removals, trash_days: 7 }, { approve: { state: 'approve.refused_before_start' } });
      for (const row of ticked) clickSelect(card, row);
      click(card, action, id);
      await settle();
      return card;
    };
    const said = {}, right = {};
    for (const [ids, { like, deletes, moves }] of Object.entries(expected)) {
      const card = await open(ids.split(' '), 'delete-selected');
      const section = confirmSection(card);
      if (like) {
        // Word for word the dialog of the row that says where the file goes.
        said[ids] = section;
        right[ids] = confirmSection(await open([], 'approve', like));
      } else {
        const say = (key, ...values) => card.window.JournalI18n.renderHtml('journal.window.home.originals.' + key, values);
        const lead = section.match(/<p>([\s\S]*?)<\/p>/)?.[1] || '';
        const counts = deletes && moves ? say('confirm.mixed.summary', ['deleted_count', String(deletes)], ['trashed_count', String(moves)])
          : deletes ? say('confirm.bulk.delete.first', ['original_count', String(deletes)])
          : say('confirm.bulk.trash.until.erase.first', ['original_count', String(moves)]);
        said[ids] = [lead.startsWith(counts) ? counts : lead, section.match(/data-removal-action="confirm"[^>]*>([^<]*)</)?.[1],
          !section.includes('removals-card-confirm--trash') && !section.includes('removals-go-trash')];
        right[ids] = [counts, deletes ? say('confirm.delete.action', ['quantity', card.window.JournalI18n.cardinalQuantity(2)])
          : say('copy.confirm.go.trash'), deletes > 0];
      }
      // However it is worded, a yes is to every ticked row, as listed.
      click(card, 'confirm');
      await settle();
      const sent = JSON.parse(posts(card, '/app/home/api/approve')[0].options.body);
      assert.deepStrictEqual(new Set(sent.mark_ids), new Set(ids.split(' ')));
      assert.deepStrictEqual(JSON.parse(sent.review_context).marks, removals);
    }
    // No message of its own, so a failure lists each selection worded wrongly.
    assert.deepStrictEqual(said, right);
  }
}

const besideTheButton = card => (card.innerHTML.match(/<div class="removals-card-toolbar[^"]*">([\s\S]*?)<\/div>/)?.[1] || '').match(/<p [^>]*role="alert"[^>]*>([^<]*)<\/p>/)?.[1];

// A selection that can't be counted opens nothing and deletes nothing. It says
// so beside the button, the same way whatever went wrong.
// Coming back to the list finds the same page with the same rows ticked, and no
// question open. A row that holds something else by then isn't ticked any more.
async function comesBackAsLeft(source) {
  const j = standInJournal({ marks: 24 });
  const paged = url => {
    const offset = Number(new URL(url, 'http://journal').searchParams.get('offset'));
    const all = j.list(url);
    const next = offset + 20;
    return { ...all, offset, total_rows: all.removals.length, next_offset: next < all.removals.length ? next : null, removals: all.removals.slice(offset, next) };
  };
  const card = await boot(source, paged, j.responses);
  assert.strictEqual(card.routed.kept.save().unfinished, false);
  click(card, 'next');
  await settle();
  ['100020', '100021', '100022', '100023'].forEach(id => clickSelect(card, id));
  click(card, 'delete-selected');
  await settle();
  assert(confirmSection(card), 'control: the question is open');
  const left = card.routed.kept.save();
  assert.strictEqual(left.unfinished, true);
  const sent = card.calls.filter(call => call.options?.method === 'POST').length;
  const back = await card.comeBack(() => {
    j.waiting.delete('100021');
    // The owner kept this one somewhere else, and the next list offers it again.
    j.add('100022', { marked_at: '2026-01-03T10:00:00Z' });
    j.add('100023', { bytes: 9 });
  });
  assert.strictEqual(new URL(j.url, 'http://journal').searchParams.get('offset'), '20');
  assert(!confirmSection(back), 'the question is not asked again by itself');
  assert.strictEqual(back.calls.filter(call => call.options?.method === 'POST').length, sent, 'and nothing is sent');
  const ticked = (back.innerHTML.match(/<input[^>]*data-removal-select[^>]*>/g) || []).filter(input => / checked/.test(input));
  assert.deepStrictEqual(ticked.map(input => input.match(/data-mark-id="([^"]*)"/)[1]), ['100020']);
}

async function uncountedSelections(source) {
  const removals = sharedRows();
  const list = { state: 'list.ready', removals };
  const ready = { state: 'selection.ready', to_trash: 1, permanent: 1 };
  const failures = {
    'refused': () => Promise.reject(Object.assign(new Error('400'), { status: 400, payload: { state: 'request.invalid' } })),
    'never sent': () => Promise.reject(Object.assign(new Error('offline'), { outcome: 'not_sent' })),
    'no answer in time': null,
    'nothing': () => null,
    'another state': () => ({ ...ready, state: 'request.invalid' }),
    'no count': () => ({ state: 'selection.ready', permanent: 1 }),
    'no other count': () => ({ state: 'selection.ready', to_trash: 1 }),
    'a count in words': () => ({ ...ready, to_trash: '1' }),
    'less than none': () => ({ ...ready, to_trash: -1, permanent: 2 }),
    'part of one': () => ({ ...ready, permanent: 0.5 }),
    'too large to be exact': () => ({ ...ready, permanent: 2 ** 53 }),
    'none at all': () => ({ ...ready, to_trash: 0, permanent: 0 })
  };
  for (const [name, answer] of Object.entries(failures)) {
    let fails = true, reply = null;
    const never = () => { reply = deferred(); return reply.promise; };
    const card = await boot(source, list, { selection: (...asked) => (fails ? (answer || never)() : countSelection(...asked)) });
    clickSelect(card, 'part-kept'); clickSelect(card, 'part-copied');
    const press = async () => { click(card, 'delete-selected'); await settle(); if (!answer && fails) await card.tick(); };
    await press();
    const said = besideTheButton(card);
    assert.strictEqual(said, card.window.JournalI18n.renderHtml('journal.window.home.originals.group.unread'), `${name}: said beside the button`);
    assert.strictEqual(card.innerHTML.split('role="alert"').length, 2, `${name}: said once`);
    const stands = () => {
      assert.strictEqual(confirmSection(card), '', `${name}: no dialog`);
      assert.strictEqual(outcome(card), '', `${name}: and nothing else is said`);
      assert.strictEqual((card.innerHTML.match(/ checked=/g) || []).length, 2, `${name}: the ticks stay`);
      assert.strictEqual(posts(card, '/app/home/api/approve').length, 0);
    };
    stands();
    reply?.resolve(ready); await settle();
    stands();
    assert.strictEqual(besideTheButton(card), said, `${name}: a reply after that changes nothing`);
    // It goes with the next tick, and with the next press.
    clickSelect(card, 'apart');
    assert.strictEqual(besideTheButton(card), undefined, `${name}: gone with a tick`);
    clickSelect(card, 'apart');
    await press();
    assert(besideTheButton(card));
    fails = false;
    click(card, 'delete-selected');
    assert.strictEqual(besideTheButton(card), undefined, `${name}: gone with a press`);
    await settle();
    assert(confirmSection(card), `${name}: and asking again can be answered`);
  }
}

// An answer opens a dialog only for the rows still ticked on the list it was
// asked about, and only while nothing else has been pressed.
async function lateSelectionAnswers(source) {
  const removals = sharedRows();
  const failed = { id: 'failed', state: 'failed', day: '20261203', stream: 'watch' };
  const page = { state: 'list.ready', removals: [...removals, failed], total_rows: 30, next_offset: 20 };
  const changed = { ...page, review_context: 'changed' };
  const tick = card => { clickSelect(card, 'part-kept'); clickSelect(card, 'part-copied'); };
  const asked = async (lists, responses = {}) => {
    const reply = deferred();
    const card = await boot(source, lists, { selection: () => reply.promise, ...responses });
    tick(card);
    click(card, 'delete-selected');
    await settle();
    assert.strictEqual(confirmSection(card), '', 'nothing opens before the answer');
    return { card, answer: async () => { reply.resolve({ state: 'selection.ready', to_trash: 1, permanent: 1 }); await settle(); } };
  };
  const moved = {
    'another row ticked': [[page], card => clickSelect(card, 'apart')],
    'a row unticked': [[page], card => clickSelect(card, 'part-copied')],
    'the list changed, and ticked the same': [[page, changed], async card => { await card.refresh(); tick(card); }],
    'a deletion found at work': [[page, { ...page, running: '7' }], card => card.refresh(), {
      receive: () => ({ generation: '7', state: 'running', worker_settled: false, cancellation_requested: false, report: null })
    }],
    'another dialog opened and closed': [[page], card => { click(card, 'approve', 'apart'); click(card, 'cancel'); }],
    'kept instead, but not sent': [[page], async card => { click(card, 'keep-selected'); await settle(); }, {
      decline: () => Promise.reject(Object.assign(new Error('offline'), { outcome: 'not_sent' }))
    }],
    'left and come back to': [[page], async card => { const next = await card.replace('home'); tick(next); return next; }]
  };
  for (const [name, [lists, move, responses]] of Object.entries(moved)) {
    const { card, answer } = await asked(lists, responses);
    const now = (await move(card)) || card;
    await answer();
    assert.strictEqual(confirmSection(now), '', `${name}: no dialog`);
    assert.strictEqual(besideTheButton(now), undefined, `${name}: and no word of it`);
  }
  // The dialog that was opened meanwhile is the one that stays.
  {
    const { card, answer } = await asked([page]);
    click(card, 'approve', 'apart');
    const open = confirmSection(card);
    await answer();
    assert(open);
    assert.strictEqual(confirmSection(card), open);
  }
  // On the way to another page of the list, which then comes.
  {
    const next = deferred();
    const { card, answer } = await asked([page, () => next.promise]);
    click(card, 'next'); await settle();
    await answer();
    assert.strictEqual(confirmSection(card), '', 'a page that is turning asks nothing');
    next.resolve({ state: 'list.ready', removals: [removals[7]], offset: 20, total_rows: 30 }); await settle(); await settle();
    assert.strictEqual(card.selects.length, 1, 'and it turns');
  }
  // Pressed after that, the owner has begun something here, and here it stays.
  {
    const next = deferred(), reply = deferred();
    const card = await boot(source, [page, () => next.promise], { selection: () => reply.promise });
    tick(card);
    click(card, 'next'); await settle();
    click(card, 'delete-selected'); await settle();
    next.resolve({ state: 'list.ready', removals: [removals[7]], offset: 20, total_rows: 30 }); await settle(); await settle();
    assert.strictEqual(card.selects.length, removals.length, 'the page it was pressed on stays');
    reply.resolve({ state: 'selection.ready', to_trash: 1, permanent: 1 }); await settle();
    assert(confirmSection(card));
  }
  // Reading the same list again meanwhile is no reason to lose the press.
  {
    const { card, answer } = await asked([page]);
    await card.refresh();
    await answer();
    assert(confirmSection(card), 'an unchanged list read again still opens the dialog');
  }
}

// "delete selected" asks about the ticked rows. When they change the question
// is over, however many it was about, and a yes to it deletes nothing. A
// question about something else isn't ended by a tick.
async function questionsFollowTheTicks(source) {
  const removals = sharedRows();
  const every = removals.map(row => row.id);
  const list = {
    state: 'list.ready', trash_days: 7, removals: [...removals, { id: 'failed', state: 'failed', day: '20261203', stream: 'watch' }],
    groups: [{ month: '202611', device: 'phone', originals: 1, bytes: 1, failed: 0 }]
  };
  const group = {
    state: 'group.ready', trash_days: 7, to_trash: { count: 1, bytes: 1 }, permanent: { count: 0, bytes: 0 },
    policy: true, backup: false, batches: [[{ id: 'apart', revision: 'r1' }]], left_out: [], failed: 0
  };
  const shown = async (ticked, responses = {}) => {
    const card = await boot(source, list, { group: () => group, approve: { state: 'approve.refused_before_start' }, ...responses });
    for (const id of ticked) clickSelect(card, id);
    return card;
  };
  const press = async (card, action, id) => { click(card, action, id); await settle(); };
  const confirmButton = card => card.controls.find(item => item.dataset.removalAction === 'confirm');
  const sent = card => posts(card, '/app/home/api/approve').map(call => JSON.parse(call.options.body).mark_ids);
  const flip = id => card => clickSelect(card, id);
  const all = card => click(card, 'select-all');
  const none = card => click(card, 'clear-selection');
  const changes = [
    [['part-kept', 'part-copied'], 'one unticked', flip('part-copied'), ['part-kept']],
    [['part-kept', 'part-copied'], 'another ticked', flip('apart'), ['part-kept', 'part-copied', 'apart']],
    [['part-kept', 'part-copied'], 'all ticked', all, every],
    [['part-kept', 'part-copied'], 'cleared', none, []],
    [['part-copied'], 'its one row unticked', flip('part-copied'), []],
    [['part-copied'], 'another ticked beside its one row', flip('part-kept'), ['part-kept', 'part-copied']],
    [['part-copied'], 'all ticked after one row', all, every],
    [['part-copied'], 'its one row cleared', none, []]
  ];
  // What a yes deletes once the ticks have changed: from the button that was
  // there before, and from any that still is.
  const deleted = {};
  for (const [ticked, name, change] of changes) {
    const card = await shown(ticked);
    await press(card, 'delete-selected');
    const before = confirmButton(card);
    assert(before, `${name}: asked`);
    change(card);
    before.click();
    confirmButton(card)?.click();
    await settle();
    if (sent(card).length) deleted[name] = sent(card);
  }
  assert.deepStrictEqual(deleted, {});
  // Asked again, it is about the rows ticked now: their dialog, and their ids.
  for (const [ticked, name, change, left] of changes) {
    const card = await shown(ticked);
    await press(card, 'delete-selected');
    change(card);
    assert.strictEqual(confirmSection(card), '', `${name}: the question is gone`);
    const now = left.length ? left : ['more-kept', 'apart'];
    if (!left.length) for (const id of now) clickSelect(card, id);
    await press(card, 'delete-selected');
    const afresh = await shown(now);
    await press(afresh, 'delete-selected');
    assert(confirmSection(card), `${name}: asked again`);
    assert.strictEqual(confirmSection(card), confirmSection(afresh), `${name}: with the counts of the rows ticked now`);
    await press(card, 'confirm');
    assert.deepStrictEqual(sent(card).map(ids => ids.sort()), [[...now].sort()], `${name}: and those are the rows sent`);
  }
  // Pressed twice, and the second press answered first. The first answer comes
  // after that question has ended, with the same rows ticked again.
  {
    const first = deferred();
    let asked = 0;
    const card = await shown(['part-kept', 'part-copied'], { selection: (...count) => (asked++ === 0 ? first.promise : countSelection(...count)) });
    await press(card, 'delete-selected');
    await press(card, 'delete-selected');
    assert(confirmSection(card));
    clickSelect(card, 'part-copied'); clickSelect(card, 'part-copied');
    assert.strictEqual(confirmSection(card), '');
    first.resolve({ state: 'selection.ready', to_trash: 1, permanent: 1 }); await settle();
    assert.strictEqual(confirmSection(card), '', 'a late answer brings no ended question back');
  }
  // Ticks put back because something else wasn't sent are a change too.
  {
    const reply = deferred();
    const card = await shown(['part-kept'], { recover: () => reply.promise });
    await press(card, 'finish'); await press(card, 'confirm-finish');
    clickSelect(card, 'part-copied');
    await press(card, 'delete-selected');
    assert(confirmSection(card));
    reply.reject(Object.assign(new Error('offline'), { outcome: 'not_sent' })); await settle();
    assert.strictEqual(confirmSection(card), '', 'the question was about other rows');
  }
  // Pressing "select all" with every row ticked changes nothing.
  {
    const card = await shown(every);
    await press(card, 'delete-selected');
    const open = confirmSection(card);
    all(card);
    assert(open);
    assert.strictEqual(confirmSection(card), open, 'the same rows, so the question stays');
  }
  const others = {
    'a row\'s own button': ['approve', 'part-copied'], 'a group, to delete': ['group-delete'],
    'a group, to keep': ['group-keep'], 'what was left unfinished': ['finish']
  };
  for (const [name, [action, id]] of Object.entries(others)) {
    for (const change of [flip('part-copied'), flip('apart'), all, none]) {
      const card = await shown(['part-copied']);
      await press(card, action, id);
      const open = confirmSection(card);
      assert(open, `${name}: asked`);
      change(card);
      assert.strictEqual(confirmSection(card), open, `${name}: isn't about the ticks`);
      if (id) {
        await press(card, 'confirm');
        assert.deepStrictEqual(sent(card), [[id]], `${name}: and a yes is to that row`);
      }
    }
  }
}

const STALE = () => Promise.reject(Object.assign(new Error('409'), { status: 409, payload: { state: 'approve.stale' } }));
const runSection = card => card.innerHTML.match(/<section class="[^"]*" data-removal-run>[\s\S]*?<\/section>/)?.[0] || '';
const choices = card => card.controls.filter(item => ['approve', 'decline', 'group-delete', 'group-keep'].includes(item.dataset.removalAction));
const going = card => runSection(card).includes('data-removal-action="stop-run"');

async function answerGroup(source, j, act = 'group-delete') {
  const card = await boot(source, j.list, j.responses);
  click(card, act);
  await settle();
  click(card, 'confirm');
  for (let turn = 0; turn < 12; turn += 1) await settle();
  return card;
}

async function groupRuns(source) {
  const all = Array.from({ length: 6 }, (_, index) => String(100000 + index));
  // Every mark agreed to goes once. One that turns up meanwhile is not sent.
  {
    const j = standInJournal({ backup: ['100003'], each: sent => ({ after(journal) { if (sent === 0) journal.add('999999'); } }) });
    const card = await answerGroup(source, j);
    assert.deepStrictEqual(j.sent, [all.slice(0, 2), all.slice(2, 4), all.slice(4)]);
    assert.deepStrictEqual([...j.waiting.keys()], ['999999']);
    const text = runSection(card);
    assert(!going(card), 'it is over');
    assert(text.includes('moved 5 originals to the trash.') && text.includes('deleted 1 original.'), 'each by where it went');
    assert(text.includes('1 original is left.'), 'what is left comes from the list, not from a subtraction');
  }
  // The same for keeping.
  {
    const j = standInJournal();
    await answerGroup(source, j, 'group-keep');
    assert.deepStrictEqual(j.kept, [all.slice(0, 2), all.slice(2, 4), all.slice(4)]);
    assert.deepStrictEqual(j.sent, []);
  }
  for (const refused of [
    () => ({ state: 'declined.refused', requested_count: 2, declined_count: 0 }),
    () => ({ state: 'declined.done', requested_count: 2, declined_count: 1 }),
    () => Promise.reject(Object.assign(new Error('409'), { status: 409 }))
  ]) {
    const j = standInJournal({ each: sent => (sent === 1 ? { start: refused() } : {}) });
    const card = await answerGroup(source, j, 'group-keep');
    assert.strictEqual(posts(card, '/app/home/api/decline').length, 2, 'no more is asked for');
    assert(runSection(card).includes('kept 2 for now.') && runSection(card).includes('4 originals are left.'));
  }
  // A group that can't be read says so beside the button, and asks nothing.
  {
    const j = standInJournal();
    const card = await boot(source, j.list, { ...j.responses, group: () => ({ state: 'list.register_unavailable' }) });
    click(card, 'group-delete'); await settle();
    assert(!confirmSection(card));
    assert(/data-removal-group>[\s\S]*role="alert"[\s\S]*?<\/article>/.test(card.innerHTML));
  }
  // Nothing goes until the owner says so in the dialog.
  {
    const j = standInJournal();
    const card = await boot(source, j.list, j.responses);
    click(card, 'group-delete'); await settle();
    assert(confirmSection(card), 'it asks first');
    click(card, 'cancel'); await settle();
    assert.deepStrictEqual([j.reviews, j.sent.length], [0, 0]);
  }
  // Anything short of a batch wholly accounted for ends it, with nothing sent
  // again. The first batch is clean, so each case is also its own twin.
  const second = change => sent => (sent === 1 ? change : {});
  const target = status => status.report.outcome.targets[1];
  const stops = {
    degraded: { status(status) { status.actor_phase = 'degraded'; } },
    'a problem after it': { status(status) { target(status).post_commit_failure = { reason: 'stopped' }; } },
    'fewer files than sent': { status(status) { target(status).trashed = []; } },
    'gone for good, not in the trash': { status(status) { target(status).removed = target(status).trashed; target(status).trashed = []; } },
    'a backup original not accounted for': { backup: ['100003'], status(status) { target(status).removed = []; } },
    'an original it kept': { status(status) { target(status).not_removed = [{ entry: 'audio.flac', reason: 'busy' }]; } },
    halted: { status(status) { status.report.outcome.halted = { reason: 'stopped' }; } },
    'another recording': { status(status) { target(status).target.dir = '235959_60'; } },
    'another page\'s deletion': { keeps: true, status(status) {
      status.report.outcome.targets = [{ target: { day: '20260101', stream: 'other', dir: '000000_60' }, removed: ['chronicle/20260101/other/000000_60/audio.flac'], trashed: [], not_removed: [] }];
    } },
    'a trash that couldn\'t be read': { status(status) {
      for (const row of status.report.outcome.targets) { row.unplaced = row.trashed; row.trashed = []; }
      status.report.trash = null;
    } },
    'a recording left out': { status(status) {
      const [first, second] = status.report.outcome.targets;
      first.trashed.push(...second.trashed);
      status.report.outcome.targets = [first];
    } },
    'no report': { status(status) { status.report = null; } },
    'stopped before the first': { keeps: true, status(status) { status.actor_phase = 'error'; status.report.outcome = { targets: [], halted: { reason: 'could <not> confirm' } }; } },
    refused: { keeps: true, status(status) { status.state = 'refused'; status.report = null; } },
    held: { status(status) { status.state = 'held'; }, after(journal) { journal.running = '2'; } },
    unknown: { status(status) { status.state = 'unknown'; }, after(journal) { journal.running = '2'; } },
    'held, and let go': { status(status) { status.state = 'held'; status.let_go = true; } },
    'unknown, and let go': { status(status) { status.state = 'unknown'; status.let_go = true; } },
    'a start refused': { start: { state: 'approve.refused_before_start' } },
    stale: { receive: STALE }
  };
  for (const [name, change] of Object.entries(stops)) {
    const j = standInJournal({ each: second(change), backup: change.backup });
    const card = await answerGroup(source, j);
    assert.strictEqual(j.reviews, 2, `${name}: no third batch`);
    assert.strictEqual(posts(card, '/app/home/api/approve').length, 2, `${name}: nothing sent again`);
    assert(!going(card), `${name}: it is over`);
    const text = runSection(card);
    const reasons = ['refused', 'a start refused'].includes(name) ? ['refused'] : ['partial', 'unknown'];
    assert(reasons.some(reason => text.includes(card.window.JournalI18n.renderHtml(
      'journal.window.home.originals.group.stopped.' + reason))), `${name}: says why`);
    assert(text.includes(`${j.waiting.size} originals are left.`), `${name}: what is left comes from the list`);
    // One that ended held or unknown still keeps the journal from another.
    const offered = !['held', 'unknown'].includes(name);
    assert(choices(card).length > 4 && choices(card).every(item => !item.disabled === offered), `${name}: ${offered ? 'can be answered again' : 'nothing is offered'}`);
    if (['a problem after it', 'an original it kept'].includes(name)) assert(text.includes('#100003_60"'), `${name}: the recording is linked`);
    if (name === 'an original it kept') assert(text.includes('audio.flac: busy'), 'with the reason given');
    if (name === 'another recording') assert(text.includes('moved 3 originals to the trash.'), 'only this batch\'s own files are counted');
    if (name === 'another page\'s deletion') assert(text.includes('moved 2 originals to the trash.') && !text.includes('deleted '), 'only the first batch is counted');
    if (name === 'a trash that couldn\'t be read') assert(!text.includes('deleted 2') && /2 originals were deleted or moved to the trash/.test(text), 'never called deleted on a guess');
    if (['no report', 'stopped before the first', 'stale', 'another page\'s deletion'].includes(name)) assert(!text.includes('href="/app/memories/'), `${name}: no recording is blamed`);
    if (name === 'stopped before the first') assert(text.includes('could &lt;not&gt; confirm'), 'with the reason given');
  }
  // Marked again since the owner answered: same id, not the same question.
  {
    const j = standInJournal({ each: sent => (sent === 0 ? { after(journal) { journal.add('100003', { revision: '100003-r2' }); } } : {}) });
    const card = await answerGroup(source, j);
    assert.deepStrictEqual(j.sent, [all.slice(0, 2)]);
    assert(runSection(card).includes('#100003_60"'), 'the changed recording is linked');
    assert(j.url.includes('month=202612&device=field.watch'), 'and the list is that group');
  }
  // The dialog said how long the trash keeps them.
  {
    const j = standInJournal({ each: sent => (sent === 0 ? { after(journal) { journal.days = 7; } } : {}) });
    await answerGroup(source, j);
    assert.deepStrictEqual(j.sent, [all.slice(0, 2)]);
  }
  // Stop: the part under way is asked to stop, and no other part starts.
  {
    let running = true;
    const j = standInJournal({ each: () => ({ status(status) {
      Object.defineProperty(status, 'state', { get: () => (running ? 'running' : 'completed') });
      Object.defineProperty(status, 'worker_settled', { get: () => !running });
    } }) });
    const card = await answerGroup(source, j);
    assert(going(card));
    click(card, 'stop-run'); await settle();
    assert.strictEqual(j.cancels, 1);
    running = false;
    await card.tick(); await settle(); await settle();
    assert.deepStrictEqual([j.sent.length, j.reviews], [1, 1]);
    assert(runSection(card).includes('moved 2 originals to the trash.'), 'what the stopped part did is still counted');
  }
  // Stopped by the owner, but the part under way ended badly: that is what is
  // said, not that the owner stopped it.
  for (const [name, end] of Object.entries({
    held: status => { status.state = 'held'; status.actor_phase = 'degraded'; status.report.outcome.targets[1].trashed = []; },
    unknown: status => { status.state = 'unknown'; status.actor_phase = 'error'; status.report.outcome.targets[1].trashed = []; },
    'a problem after it': status => { status.report.outcome.targets[1].post_commit_failure = { reason: 'stopped' }; },
    'no report': status => { status.report = null; },
    refused: status => { status.state = 'refused'; status.report = null; }
  })) {
    let over = null;
    const j = standInJournal({ each: () => ({ receive: () => over || { generation: '1', state: 'running', worker_settled: false, cancellation_requested: false, report: null }, status(status) { j.end = status; } }) });
    const card = await answerGroup(source, j);
    click(card, 'stop-run'); await settle();
    end(j.end); over = j.end;
    const keeps = ['held', 'unknown'].includes(name);
    if (keeps) j.running = '1';
    await card.tick(); await settle(); await settle(); await settle();
    const text = runSection(card);
    // Refused before anything was touched: only then did the stop end it.
    assert(!going(card) && text.includes('you stopped it.') === (name === 'refused'), `${name}: who ended it`);
    assert.strictEqual(text.includes('#100001_60"'), !['no report', 'refused'].includes(name), `${name}: the recording is linked when one is to blame`);
    assert(choices(card).every(item => !!item.disabled === keeps), `${name}: offered only when the journal can take it`);
    assert.deepStrictEqual([j.sent.length, j.reviews], [1, 1]);
  }
  // Out of view and back while the approval is still being asked for: there is
  // no answer to look for yet, and its own answer is still waited for.
  for (const accountable of [true, false]) {
    const j = standInJournal();
    const approveNow = j.responses.approve;
    const reply = deferred();
    j.responses.approve = options => { const answer = approveNow(options); return reply.promise.then(() => answer); };
    const card = await boot(source, j.list, j.responses);
    click(card, 'group-delete'); await settle(); click(card, 'confirm'); await settle();
    await card.view('hidden'); await card.view('visible');
    assert(!card.calls.some(item => /\/approve\/(null|undefined)/.test(item.url)), 'nothing is asked about no deletion');
    if (!accountable) j.statuses.set('1', STALE);
    reply.resolve(); await settle(); await settle(); await settle();
    assert(!going(card), 'it comes to an end');
    assert.strictEqual(runSection(card).includes('moved 2 originals to the trash.'), accountable);
    assert.deepStrictEqual([j.sent.length, j.reviews], [1, 1]);
  }
  // Back after being out of view, the owner can still stop the part under way.
  {
    const j = standInJournal({ each: () => ({ receive: () => ({ generation: '1', state: 'running', worker_settled: false, cancellation_requested: false, report: null }) }) });
    const card = await answerGroup(source, j);
    await card.view('hidden'); await card.view('visible');
    assert(!/data-removal-action="stop-run" disabled/.test(card.innerHTML), 'stop is still offered');
    click(card, 'stop-run'); await settle();
    assert(/data-removal-action="stop-run" disabled/.test(card.innerHTML), 'once');
    assert.strictEqual(j.cancels, 1);
  }
  // A reply that never comes ends the run. The read is just unread; the write
  // may have been done, so it is unclear, is never sent again, and what the
  // journal says is running is waited for.
  for (const lost of ['review', 'approve', 'decline']) {
    const j = standInJournal();
    const never = new Promise(() => {});
    const group = j.responses.group;
    if (lost === 'review') j.responses.group = (url, options) => (url.includes('/review') ? never : group(url, options));
    else j.responses[lost] = () => { if (lost === 'approve') j.running = '9'; return never; };
    j.statuses.set('9', () => ({ generation: '9', state: 'running', worker_settled: false, cancellation_requested: false, report: null }));
    const card = await answerGroup(source, j, lost === 'decline' ? 'group-keep' : 'group-delete');
    assert(going(card));
    await card.tick(); await settle(); await settle();
    assert(!going(card), `${lost}: it comes to an end`);
    assert.strictEqual(card.calls.filter(item => item.url.endsWith(`/api/${lost}`) || item.url.endsWith(`/removals/${lost}`)).length, 1, `${lost}: asked once`);
    assert(runSection(card).includes(lost === 'review' ? 'couldn&#39;t be read' : 'it&#39;s unclear'), `${lost}: says why`);
    assert.strictEqual(!!card.controls.find(item => item.dataset.removalAction === 'group-delete').disabled, lost === 'approve');
  }
  // The reply was lost but the deletion went on: what is left is what the list
  // beside it says, then and once the deletion is over.
  {
    const j = standInJournal();
    let running = true;
    j.responses.approve = () => { j.running = '9'; return new Promise(() => {}); };
    j.statuses.set('9', () => ({ generation: '9', state: running ? 'running' : 'completed', worker_settled: !running, cancellation_requested: false, actor_phase: 'done', report: null }));
    const card = await answerGroup(source, j);
    await card.tick(); await settle(); await settle();
    assert(runSection(card).includes('6 originals are left.'));
    ['100000', '100001'].forEach(id => j.waiting.delete(id));
    running = false; j.running = null;
    await card.tick(); await settle(); await settle();
    assert(runSection(card).includes('4 originals are left.'), 'the number follows the list');
  }
  // The reply comes after the page stopped waiting: the list is read again, a
  // stop the owner had asked for reaches the deletion, and nothing is resent.
  for (const stopped of [true, false]) {
    const j = standInJournal();
    const reply = deferred();
    const cancelled = [];
    j.responses.approve = () => reply.promise;
    j.responses.receive = url => {
      if (url.endsWith('/cancel')) cancelled.push(url);
      return { generation: '9', state: 'running', worker_settled: false, cancellation_requested: cancelled.length > 0, report: null };
    };
    const card = await answerGroup(source, j);
    if (stopped) { click(card, 'stop-run'); await settle(); }
    await card.tick(); await settle(); await settle();
    assert(!going(card) && choices(card).every(item => !item.disabled), 'nothing is known to be running');
    j.running = '9';
    reply.resolve({ state: 'approve.started', generation: '9' }); await settle(); await settle(); await settle();
    assert(choices(card).every(item => item.disabled), 'now it is, and the page says so');
    assert.deepStrictEqual(cancelled, stopped ? ['/app/home/api/approve/9/cancel'] : []);
    assert.strictEqual(posts(card, '/app/home/api/approve').length, 1, 'never sent again');
  }
  // The dialog is for the group asked about last, and never takes the place of
  // one opened since.
  for (const then of ['another group', 'the same group kept', 'one recording']) {
    const j = standInJournal();
    const other = { month: '202611', device: 'field.watch', originals: 3, bytes: 3, failed: 0 };
    const list = url => { const page = j.list(url); return { ...page, groups: [...page.groups, other] }; };
    const slow = deferred(), set = j.responses.group('/group?', null);
    let asked = 0;
    const card = await boot(source, list, { ...j.responses, group: () => (asked++ === 0 ? slow.promise : set) });
    click(card, 'group-delete', '202612/field.watch'); await settle();
    if (then === 'another group') click(card, 'group-delete', '202611/field.watch');
    if (then === 'the same group kept') click(card, 'group-keep', '202612/field.watch');
    if (then === 'one recording') click(card, 'approve', '100002');
    await settle();
    const open = confirmSection(card);
    assert(open, then);
    slow.resolve(set); await settle();
    assert.strictEqual(confirmSection(card), open, `${then}: the dialog the owner is reading stays`);
  }
  // Out of view: no request at all until the owner is back, and none to go on.
  {
    let running = true;
    const j = standInJournal({ each: () => ({ status(status) {
      Object.defineProperty(status, 'state', { get: () => (running ? 'running' : 'completed') });
      Object.defineProperty(status, 'worker_settled', { get: () => !running });
    } }) });
    const card = await answerGroup(source, j);
    await card.view('hidden');
    const before = card.calls.length;
    if (card.timerCount()) await card.tick();
    running = false;
    assert.strictEqual(card.calls.length, before, 'nothing asked for while out of view');
    assert.strictEqual(card.timerCount(), 0);
    await card.view('visible'); await settle(); await settle();
    assert.deepStrictEqual([j.sent.length, j.reviews], [1, 1]);
    assert(!going(card));
    assert(runSection(card).includes('4 originals are left.'));
  }
  // Out of view with a part just finished: the next one doesn't start.
  {
    const j = standInJournal({ each: () => ({ after() { page.visibility = 'hidden'; } }) });
    const card = await boot(source, j.list, j.responses);
    click(card, 'group-delete'); await settle(); click(card, 'confirm');
    await settle(); await card.view('hidden');
    await card.view('visible'); await settle(); await settle();
    assert.deepStrictEqual([j.sent.length, j.reviews], [1, 1]);
  }
  // Locked while a request is out: what it asked for is counted, nothing goes
  // out behind the lock or by itself after it, and the page says it stopped.
  for (const act of ['group-delete', 'group-keep']) {
    for (const out of ['the review', 'the change']) {
      for (const lock of ['stays', 'is over first', 'is the device\'s own']) {
        const name = `${act}, ${out} is out, the lock ${lock}`;
        const j = standInJournal();
        const reply = deferred();
        const change = act === 'group-delete' ? 'approve' : 'decline';
        const { group, [change]: make } = j.responses;
        const later = answer => reply.promise.then(() => answer);
        if (out === 'the change') j.responses[change] = options => later(make(options));
        else j.responses.group = (url, options) => { const answer = group(url, options); return j.reviews === 2 ? later(answer) : answer; };
        const card = await answerGroup(source, j, act);
        const made = () => [act === 'group-delete' ? j.sent.length : j.kept.length, j.reviews];
        const before = made();
        card.lock(lock !== 'is the device\'s own');
        if (lock === 'is over first') await card.unlock();
        reply.resolve();
        for (let turn = 0; turn < 6; turn += 1) await settle();
        if (lock !== 'is over first') await card.unlock();
        for (let turn = 0; turn < 6; turn += 1) await settle();
        assert.deepStrictEqual(before, out === 'the change' ? [1, 1] : [1, 2], name);
        assert.deepStrictEqual(made(), before, `${name}: nothing more goes out`);
        assert(!going(card), `${name}: it is over`);
        const text = runSection(card);
        assert(text.includes('it stopped because this page was out of view.') && text.includes('4 originals are left.'), `${name}: and says so`);
        assert(choices(card).every(item => !item.disabled), `${name}: the rest can be answered again`);
      }
    }
  }
  // Gone to another page: nothing more is sent, and coming back says so.
  for (const replay of [false, true]) {
    let running = true;
    const j = standInJournal({ each: () => ({ after(journal) { journal.running = '1'; }, status(status) {
      Object.defineProperty(status, 'state', { get: () => (running ? 'running' : 'completed') });
      Object.defineProperty(status, 'worker_settled', { get: () => !running });
    } }) });
    const card = await answerGroup(source, j);
    await card.replace('entities');
    const back = await card.replace('home', replay);
    assert(runSection(back).includes('it stopped when you left this page.'));
    assert(back.controls.find(item => item.dataset.removalAction === 'group-delete').disabled, 'the part under way is waited for');
    running = false; j.running = null;
    await back.tick(); await settle();
    assert(!back.controls.find(item => item.dataset.removalAction === 'group-delete').disabled);
    assert.deepStrictEqual([j.sent.length, j.reviews], [1, 1]);
  }
  // Two devices with one label, one month in two years, no device: a group is deleted
  // by its name, so no two may read the same.
  {
    const j = standInJournal();
    const list = url => ({ ...j.list(url), groups: [['202612', 'one.watch'], ['202612', 'two.watch'], ['202512', 'one.watch'], ['202612', '_default']]
      .map(([month, device]) => ({ month, device, originals: 1, bytes: 1, failed: 0 })) });
    const card = await boot(source, list, j.responses, { 'one.watch': 'my watch', 'two.watch': 'my watch' });
    const names = Array.from(card.innerHTML.matchAll(/id="removals-group-\d+"[^>]*>([^<]*)</g), match => match[1]);
    assert.strictEqual(new Set(names).size, 4, names.join(', '));
    assert(!names.includes(card.window.JournalFormat.month('202612')), 'one device of a month never reads as all of it');
  }
}

// A deletion this page didn't start: nothing can be deleted or kept until it
// settles, whether it was at work when the page opened or was found when the
// answer about another one was lost.
async function runningElsewhere(source) {
  const offers = card => card.controls.filter(item => ['approve', 'decline', 'select-all', 'group-delete', 'group-keep'].includes(item.dataset.removalAction));
  const status = (generation, running) => ({
    generation, state: running ? 'running' : 'completed', worker_settled: !running, cancellation_requested: false, actor_phase: running ? 'running' : 'done', reason_code: null, report: null
  });
  for (const from of ['page load', 'stale']) {
    const j = standInJournal();
    const other = { running: true };
    j.running = from === 'page load' ? '7' : null;
    j.responses.approve = () => ({ state: 'approve.started', generation: '6' });
    j.responses.receive = url => {
      if (url.endsWith('/6')) { j.running = '7'; return STALE(); }
      return status('7', other.running);
    };
    const card = await boot(source, j.list, j.responses);
    if (from === 'stale') { await approve(card, '100000'); await settle(); }
    const posted = card.calls.filter(item => item.options?.method === 'POST').length;
    assert(offers(card).length > 4, `${from}: the list is still shown`);
    assert(offers(card).every(item => item.disabled), `${from}: nothing is offered`);
    offers(card).forEach(item => item.click()); await settle();
    assert.strictEqual(card.calls.filter(item => item.options?.method === 'POST').length, posted, `${from}: nothing is sent`);
    other.running = false; j.running = null;
    await card.tick(); await settle();
    assert(offers(card).every(item => !item.disabled), `${from}: offered again once it settles`);
  }
}

// A deletion that ended without finishing may still keep the journal from
// taking another. Then nothing is offered and the page says so. One that let go
// of the journal says how it ended, and the next can be asked for.
async function heldElsewhere(source) {
  for (const state of ['held', 'unknown']) for (const letGo of [false, true]) {
    const j = standInJournal();
    j.running = '7';
    j.responses.receive = () => {
      if (letGo) j.running = null;
      return { generation: '7', state, worker_settled: true, cancellation_requested: false, let_go: letGo, actor_phase: 'degraded', reason_code: 'failed', report: null };
    };
    const card = await boot(source, j.list, j.responses);
    await settle(); await settle();
    assert.strictEqual(card.timerCount(), 0);
    assert(choices(card).length > 4 && choices(card).every(item => !item.disabled === letGo), `${state}, let go: ${letGo}`);
    assert.strictEqual(card.innerHTML.includes('removals-card-running'), !letGo, 'it says why');
    assert(card.innerHTML.includes(ORIGINALS_ENGLISH[`operation.${state}`]), 'and how it ended');
    assert.strictEqual(card.calls.filter(item => item.url.includes('/approve/7')).length, 1, 'asked once, not in a loop');
  }
}

// The first sentence about a deletion that ended says what became of what was
// chosen. It's the same whether the backup was asked first (what goes is
// deleted) or not (it goes to the trash).
async function saysWhatItCameTo(source) {
  const copy = ORIGINALS_ENGLISH;
  const first = ['operation.completed', 'operation.held', 'operation.refused', 'operation.unknown', 'done.refused_none_one', 'done.refused_none_many'];
  const rows = {
    'all of it went': { went: 2, says: 'operation.completed' },
    'one had gone already': { went: 1, gone: 1, says: 'operation.completed' },
    'all had gone already': { gone: 2, says: 'operation.completed' },
    'some went, some stayed': { went: 1, kept: 1, says: 'operation.held', more: 1 },
    'some went, one stayed, one had gone': { went: 1, kept: 1, gone: 1, says: 'operation.held', more: 2 },
    'one stayed': { kept: 1, says: 'done.refused_none_one' },
    'all stayed': { kept: 2, says: 'done.refused_none_many' },
    'one stayed, the other had gone': { kept: 1, gone: 1, says: 'done.refused_none_many' },
    'it refused before it chose any': { says: 'operation.refused' },
    'something is uncertain': { state: 'held', went: 1, kept: 1, says: 'operation.held', more: 1 },
    'something is uncertain, and all went': { state: 'held', went: 2, says: 'operation.held' },
    'nobody knows': { state: 'unknown', went: 1, says: 'operation.unknown' }
  };
  for (const origin of ['offload', 'policy']) for (const [name, row] of Object.entries(rows)) {
    const names = (what, count = 0) => Array.from({ length: count }, (_, index) => `chronicle/${what}-${index}.flac`);
    const went = names('went', row.went), gone = names('gone', row.gone), kept = names('kept', row.kept);
    const targets = went.length + gone.length + kept.length === 0 ? [] : [{
      removed: origin === 'offload' ? went : [], trashed: origin === 'policy' ? went : [],
      not_removed: [...kept.map(entry => ({ entry, reason: 'kept for a reason' })), ...gone.map(entry => ({ entry, reason: 'no longer there' }))]
    }];
    const report = { outcome: { targets, halted: null }, trash: { count: 1, erase_at: null }, ...(gone.length ? { already_gone: gone } : {}) };
    const state = row.state || 'completed';
    const card = await boot(source, { state: 'list.ready', removals: [marked('mine', origin, 2, 'mic'), marked('next', origin, 1, 'mic')] }, {
      approve: { state: 'approve.started', generation: '1' },
      receive: () => ({ generation: '1', state, worker_settled: true, cancellation_requested: false, let_go: state !== 'completed', actor_phase: 'degraded', reason_code: 'failed', report })
    });
    await approve(card, 'mine'); await settle();
    const said = card.innerHTML.match(/<section class="[^"]*" data-removal-operation>[\s\S]*?<\/section>/)?.[0] || '';
    const why = `${origin}, ${name}: ${said}`;
    assert(said.includes(`data-removal-operation><p>${copy[row.says]}</p>`), why);
    assert.deepStrictEqual(first.filter(key => said.includes(copy[key])), [row.says], why);
    assert.deepStrictEqual(said.match(/\d+ more couldn/g), row.more ? [`${row.more} more couldn`] : null, why);
    for (const entry of kept) assert(said.includes(rendered(copy, 'done.refused_item', { name: entry, reason: 'kept for a reason' })), why);
    for (const entry of gone) assert(said.includes(rendered(copy, 'done.refused_item', { name: entry, reason: 'no longer there' })), why);
    assert.strictEqual(/deleted \d|moved \d/.test(said), went.length > 0, why);
    assert(card.controls.filter(item => item.dataset.removalAction === 'approve').every(item => !item.disabled), `${why}: the next can be asked for`);
  }
}

async function asyncReceiving(source) {
  const copy = ORIGINALS_ENGLISH;
  const gen = '9007199254740993';
  const base = { state: 'list.ready', review_context: 'opaque-original', removals: [marked('typed', 'offload', 1, '_default'), marked('policy', 'policy', 1, '_default')] };
  const effect = { outcome: { targets: [{ removed: ['chronicle/<raw>.flac'], not_removed: [{ entry: 'policy.flac', reason: '<unproven>' }] }], halted: null } };
  const status = (state, settled, cancelled = false, report = null) => ({ generation: gen, state, worker_settled: settled, cancellation_requested: cancelled, actor_phase: 'done', report });
  const submit = async card => { click(card, 'approve', 'typed'); click(card, 'confirm'); await settle(); };
  const urls = card => card.calls.filter(call => call.url.startsWith('/app/home/api/approve/'));

  // The first unresolved POST is already protected, including retained controls.
  {
    const start = deferred();
    const card = await boot(source, base, { approve: () => start.promise });
    click(card, 'approve', 'typed');
    const retained = card.controls.find(control => control.dataset.removalAction === 'confirm');
    retained.click(); retained.click(); await settle();
    await card.refresh();
    click(card, 'approve', 'typed');
    assert.strictEqual(posts(card, '/app/home/api/approve').length, 1);
    start.resolve({ state: 'approve.refused_before_start' }); await settle();
    assert.strictEqual(posts(card, '/app/home/api/approve').length, 1);
  }
  // Initial resolve AND reject after replacement cannot touch the successor.
  for (const reject of [false, true]) {
    const start = deferred();
    const card = await boot(source, base, { approve: () => start.promise });
    await submit(card);
    await card.replace('health', false);
    const next = await card.replace('home', true);
    const before = next.innerHTML;
    const calls = card.calls.length;
    if (reject) start.reject(Error('detached')); else start.resolve({ state: 'approve.started', generation: gen });
    await settle();
    assert.strictEqual(next.innerHTML, before);
    assert.strictEqual(card.calls.length, calls);
    assert.strictEqual(card.timerCount(), 0);
  }
  // A status sent before stop can arrive after the actual true acknowledgment.
  {
    const oldStatus = deferred(), stop = deferred();
    let reads = 0;
    const tail = { state: 'list.ready', review_context: 'same-ID-reoffer', removals: [base.removals[1], { id: 'failed', state: 'failed', day: '20260101', stream: '_default', count: 1 }] };
    const card = await boot(source, [base, tail], {
      approve: { state: 'approve.started', generation: gen },
      receive(url) {
        if (url.endsWith('/cancel')) return stop.promise;
        reads += 1;
        return reads === 1 ? status('running', false) : reads === 2 ? oldStatus.promise : status('held', true, true, effect);
      }
    });
    await submit(card);
    assert.strictEqual(card.timerCount(), 1);
    await card.tick();
    assert.strictEqual(card.timerCount(), 0, 'no second poll while status is in flight');
    click(card, 'stop'); click(card, 'stop'); await settle();
    assert.strictEqual(urls(card).filter(call => call.url.endsWith('/cancel')).length, 1);
    stop.resolve(status('running', false, true)); await settle();
    oldStatus.resolve(status('running', false, false)); await settle();
    assert(card.innerHTML.includes(copy['operation.stopping']), 'old false cannot undo observed true');
    assert.strictEqual(card.timerCount(), 1);
    await card.tick();
    assert(card.innerHTML.includes(copy['operation.held']));
    assert(card.innerHTML.includes('chronicle/&lt;raw&gt;.flac'));
    assert(card.innerHTML.includes('&lt;unproven&gt;'));
    assert(!card.innerHTML.includes('chronicle/<raw>.flac'));
    assert(card.innerHTML.includes('data-mark-id="policy"') && card.innerHTML.includes('data-mark-id="failed"'));
    assert.strictEqual(card.timerCount(), 0);
    click(card, 'approve', 'policy'); await settle();
    assert.strictEqual(posts(card, '/app/home/api/approve').length, 1, 'Held stays blocked after context refresh');
    for (const call of urls(card)) assert.strictEqual(call.options.cache, 'no-store');
    assert(urls(card).every(call => call.url.includes(gen)), 'opaque generation never rounds');
  }
  // Older same-generation cancel snapshots AND errors cannot regress settlement.
  for (const reject of [false, true]) {
    const stop = deferred(); let reads = 0;
    const card = await boot(source, base, {
      approve: { state: 'approve.started', generation: gen },
      receive(url) { if (url.endsWith('/cancel')) return stop.promise; return ++reads === 1 ? status('running', false) : status('completed', true, true, effect); }
    });
    await submit(card); click(card, 'stop'); await settle();
    await card.tick();
    const before = card.innerHTML;
    if (reject) stop.reject(Error('late cancel')); else stop.resolve(status('running', false, false));
    await settle();
    assert.strictEqual(card.innerHTML, before, 'late cancel cannot downgrade settled report');
    assert(card.innerHTML.includes(copy['operation.held']), 'one of its two files is still there');
    assert.strictEqual(card.timerCount(), 0);
  }
  // Held/Unknown before closure settlement continues observation. Malformed
  // transport and a failed terminal list refresh keep earlier actual facts.
  {
    let reads = 0;
    const statuses = [status('held', false, false, effect), { state: 'held' }, status('unknown', true, false, null)];
    const card = await boot(source, [base, { state: 'list.register_unavailable' }], {
      approve: { state: 'approve.started', generation: gen }, receive() { return statuses[reads++]; }
    });
    await submit(card); assert.strictEqual(card.timerCount(), 1);
    await card.tick(); assert(card.innerHTML.includes('chronicle/&lt;raw&gt;.flac'));
    assert.strictEqual(card.timerCount(), 1);
    await card.tick();
    assert.strictEqual(card.timerCount(), 0);
    assert(card.innerHTML.includes('data-removals-list-unavailable'));
    assert(card.innerHTML.includes('chronicle/&lt;raw&gt;.flac'));
    assert(card.innerHTML.includes(copy['operation.unknown']));
  }
  // The journal restarted, so it no longer knows this deletion. The page used to
  // go on asking for good. It stops, says it doesn't know, keeps what it had
  // already been told, and shows the list as it is now.
  for (const told of [null, effect]) {
    let reads = 0;
    const after = { state: 'list.ready', review_context: 'after-restart', removals: [base.removals[1]] };
    const card = await boot(source, [base, after], {
      approve: { state: 'approve.started', generation: gen },
      receive() {
        reads += 1;
        if (told && reads === 1) return status('running', false, false, told);
        return Promise.reject(Object.assign(new Error('409'), { status: 409, payload: { state: 'approve.stale' } }));
      }
    });
    await submit(card);
    if (told) await card.tick();
    assert.strictEqual(card.timerCount(), 0, 'nothing is asked again');
    assert(card.innerHTML.includes(copy['operation.unknown']));
    assert(!card.innerHTML.includes(copy['operation.completed']));
    assert.strictEqual(card.innerHTML.includes('chronicle/&lt;raw&gt;.flac'), !!told);
    assert(!card.innerHTML.includes('data-mark-id="typed"') && card.innerHTML.includes('data-mark-id="policy"'), 'the list is read again');
    assert.strictEqual(posts(card, '/app/home/api/approve').length, 1, 'nothing is sent again');
  }
  // Any other failed check is only a failed check.
  {
    const card = await boot(source, base, {
      approve: { state: 'approve.started', generation: gen },
      receive() { return Promise.reject(Object.assign(new Error('503'), { status: 503, payload: { state: 'approve.unavailable' } })); }
    });
    await submit(card);
    assert.strictEqual(card.timerCount(), 1, 'the page keeps asking');
    assert(!card.innerHTML.includes(copy['operation.unknown']));
  }
  // Unknown initial transport never creates a generation or retries execution.
  for (const response of [null, { state: 'approve.started', generation: '01' }, { state: 'unrecognized' }]) {
    const card = await boot(source, base, { approve: response });
    await submit(card); await card.refresh(); click(card, 'approve', 'typed'); await settle();
    assert.strictEqual(posts(card, '/app/home/api/approve').length, 1);
    assert.strictEqual(urls(card).length, 0);
    assert(card.innerHTML.includes(copy['operation.unknown']));
  }
  // Delayed status/list/stop callbacks from a retired script cannot render or
  // request anything on the successor. The real shell replay is checked in Chrome.
  {
    const pending = deferred(), stop = deferred(); let reads = 0;
    const card = await boot(source, base, {
      approve: { state: 'approve.started', generation: gen },
      receive(url) { if (url.endsWith('/cancel')) return stop.promise; return ++reads === 1 ? status('running', false) : pending.promise; }
    });
    await submit(card); click(card, 'stop'); await settle(); await card.tick();
    const retiredKeep = card.controls.find(control => control.dataset.removalAction === 'decline');
    const beforeDetach = card.calls.length;
    await card.replace('health', false);
    retiredKeep.click(); await settle();
    assert.strictEqual(card.calls.length, beforeDetach, 'retired controls cannot act between workspaces');
    const next = await card.replace('home', true);
    const before = next.innerHTML, calls = card.calls.length;
    pending.resolve(status('completed', true, true, effect)); stop.resolve(status('running', false, true)); await settle();
    assert.strictEqual(next.innerHTML, before); assert.strictEqual(card.calls.length, calls);
    assert.strictEqual(card.timerCount(), 0);
  }
  // What moved to the trash reads as moved, after what was deleted, with when
  // its space comes back and the way to the trash. A report without `trashed`
  // still reads, with neither.
  {
    const policyList = { state: 'list.ready', review_context: 'ctx-trash', trash_days: 7, removals: [marked('pol', 'policy', 2, '_default')] };
    const report = (removed, trashed, eraseAt) => ({
      outcome: { targets: [{ removed, trashed, not_removed: [] }], halted: null },
      trash: { count: (trashed || []).length, erase_at: eraseAt }
    });
    const clock = { today: () => '20260905', dayKey: () => '20260906', parts: () => ({ year: 2026 }), now: () => new Date() };
    const cases = [
      { removed: [], trashed: ['chronicle/<a>.flac', 'chronicle/b.webm'], eraseAt: '2026-09-06T12:00:00Z', clock, neutral: true },
      { removed: ['chronicle/c.flac'], trashed: ['chronicle/<a>.flac'], eraseAt: '2026-09-06T12:00:00Z', clock, neutral: false },
      { removed: [], trashed: ['chronicle/<a>.flac'], eraseAt: null, clock: null, neutral: true },
      { removed: [], trashed: ['chronicle/<a>.flac'], eraseAt: '2026-09-06T12:00:00Z', clock: null, neutral: true },
      { removed: ['chronicle/c.flac'], trashed: undefined, eraseAt: null, clock, neutral: false }
    ];
    for (const item of cases) {
      const card = await boot(source, policyList, {
        approve: { state: 'approve.started', generation: gen },
        receive() { return status('completed', true, false, report(item.removed, item.trashed, item.eraseAt)); }
      }, null, { clock: item.clock });
      click(card, 'approve', 'pol'); click(card, 'confirm'); await settle(); await settle();
      const op = card.innerHTML.match(/<section class="removals-card-outcome[^"]*" data-removal-operation>[\s\S]*?<\/section>/)?.[0] || '';
      assert(op.includes(copy['operation.completed']), 'the settled result renders');
      const trashed = item.trashed || [];
      const n = trashed.length;
      const deletedAt = item.removed.length ? op.indexOf(rendered(copy, item.removed.length === 1 ? 'done.clause_deleted_one' : 'done.clause_deleted_many', { n: item.removed.length })) : -1;
      assert(!item.removed.length || deletedAt >= 0, 'what was deleted is said');
      assert.strictEqual(op.includes('data-removal-space'), n > 0, 'the space line only with something in the trash');
      assert.strictEqual(op.includes('href="/app/settings#trash"'), n > 0, 'the way to the trash only with something in it');
      assert.strictEqual(op.startsWith('<section class="removals-card-outcome removals-card-outcome--trash"'), item.neutral && n > 0, 'the neutral box only when everything moved to the trash');
      if (!n) {
        assert(!op.includes(copy['done.clause_trashed_one']) && !op.includes(copy['done.open_trash']));
        continue;
      }
      const trashedAt = op.indexOf(rendered(copy, n === 1 ? 'done.clause_trashed_one' : 'done.clause_trashed_many', { n }));
      assert(trashedAt >= 0, 'what moved to the trash is said');
      assert(deletedAt < trashedAt, 'deleted first');
      assert(op.includes('chronicle/&lt;a&gt;.flac') && !op.includes('chronicle/<a>.flac'), 'the names it moved are escaped');
      const which = n === 1 ? 'one' : 'many';
      const space = item.eraseAt && item.clock
        ? rendered(copy, `done.space_${which}`, { erase: card.window.JournalFormat.dayFull(item.clock.dayKey()).toLowerCase() })
        : copy[`done.space_${which}_nodate`];
      const spaceAt = op.indexOf(space);
      assert(spaceAt > trashedAt, 'the space line follows what moved');
      assert(op.indexOf(copy['done.open_trash']) > spaceAt, 'then the way to the trash');
    }
  }
  // When the trash couldn't be read, the files it can't place are named and
  // never called deleted.
  {
    const list = { state: 'list.ready', review_context: 'ctx-unplaced', trash_days: 7, removals: [marked('pol', 'policy', 1, '_default')] };
    const card = await boot(source, list, {
      approve: { state: 'approve.started', generation: gen },
      receive() {
        return status('completed', true, false, { outcome: { targets: [{ removed: [], trashed: [], unplaced: ['chronicle/<a>.flac'], not_removed: [] }], halted: null }, trash: null });
      }
    });
    click(card, 'approve', 'pol'); click(card, 'confirm'); await settle(); await settle();
    const op = card.innerHTML.match(/<section class="removals-card-outcome[^"]*" data-removal-operation>[\s\S]*?<\/section>/)?.[0] || '';
    assert(op.includes('chronicle/&lt;a&gt;.flac'), 'the file is named');
    assert(!op.includes(rendered(copy, 'done.clause_deleted_one', { n: 1 })) && !op.includes('data-removal-space'), 'and not put anywhere');
  }
  // Immutable predecessor statuses are data only. The added Boolean below is
  // an explicitly synthetic supplement, qualified by separate owning controls.
  if (process.env.HOME_APPROVAL_STATUS_RECEIPT) {
    const bytes = fs.readFileSync(process.env.HOME_APPROVAL_STATUS_RECEIPT);
    const receipt = JSON.parse(bytes);
    for (const mode of ['complete', 'cancel_before_finish']) {
      const literal = receipt.cases.find(item => item.mode === mode).result.status;
      const supplemented = { ...literal, cancellation_requested: false };
      const card = await boot(source, base, {
        approve: { state: 'approve.started', generation: literal.generation }, receive() { return supplemented; }
      });
      await submit(card);
      assert(card.innerHTML.includes(copy[literal.state === 'completed' ? 'operation.completed' : 'operation.held']));
      assert.strictEqual(card.timerCount(), 0);
      assert.strictEqual(literal.actor_phase, 'done');
    }
    console.log(JSON.stringify({ predecessor_receipt_sha256: require('crypto').createHash('sha256').update(bytes).digest('hex'), supplement: 'synthetic cancellation_requested=false; original receipt untouched', modes: ['complete', 'cancel_before_finish'] }));
  }
  console.log('async approval receiving controls passed');
}

main().catch((error) => {
  process.stderr.write(`${error && error.stack ? error.stack : error}\n`);
  process.exitCode = 1;
});
