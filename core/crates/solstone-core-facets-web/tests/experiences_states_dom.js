// SPDX-License-Identifier: AGPL-3.0-only
// Copyright (c) 2026 sol pbc

// The experiences page under plain Node with a stand-in DOM: what it says after
// an experience is hidden, and what it shows for one with no story. Cases
// compare message keys and state, never copy text.

const assert = require('assert');
const fs = require('fs');
const path = require('path');
const vm = require('vm');
const { loadWindowCatalog } = require('../../solstone-core-convey-shell/tests/journal_catalog_dom.js');
const { Document, Element, parseHtml } = require('./page_dom.js');

const crateDir = process.argv[2];
assert.ok(crateDir, 'crate directory argument is required');
const pageHtml = fs.readFileSync(path.join(crateDir, 'assets/experiences/workspace.html'), 'utf8');
const markup = pageHtml.slice(pageHtml.indexOf('</style>') + '</style>'.length, pageHtml.indexOf('<script>'));
const pageScript = pageHtml.slice(pageHtml.indexOf('<script>') + '<script>'.length, pageHtml.lastIndexOf('</script>'));
const shellSources = ['api.js', 'store.js', 'views.js']
  .map((name) => fs.readFileSync(path.join(crateDir, '../solstone-core-convey-shell/assets/static', name), 'utf8'));

const DAY = '20261029';

function experience(id, overrides = {}) {
  return {
    id, primary_facet: 'work', anchor_day: DAY, title: `the ${id}`, summary: '',
    started_at: '2026-10-29T10:00:00', ended_at: '2026-10-29T11:00:00', composed_at: 'one', updated_at: 'one',
    moments: [], activity_refs: [], activities: [], owner_holds: {}, hidden: false, ...overrides,
  };
}

function listOf(experiences, overrides = {}) {
  return {
    experiences, facets: [{ name: 'work', title: 'Work', count: 1 }],
    hidden_count: 0, has_more: false, next_before: null, ...overrides,
  };
}

const activity = (id, overrides = {}) => ({
  ref: { day: DAY, stream: 'room', id }, facet: 'work', title: `part ${id}`, hidden: false, missing: false, ...overrides,
});
const holding = (...activities) => ({ activities: activities.map((act) => act.ref), hydrated: { activities } });
const recordUrl = (id, action) => `/app/activities/api/day/${DAY}/experience/${id}/${action}?facet=work`;
const respond = (status, body) => new Response(JSON.stringify(body), { status, headers: { 'Content-Type': 'application/json' } });

// `answers` holds what the journal says, by address: a body, or a function that gives one.
async function createPage({ list = listOf([experience('standup')]) } = {}) {
  const doc = new Document();
  parseHtml(markup, doc).forEach((el) => doc.body.appendChild(el));
  const env = { doc, list, answers: {}, posts: [] };
  const timers = { setTimeout: () => 0, clearTimeout() {}, setInterval: () => 0, clearInterval() {} };
  const fetch = async (target, { method = 'GET' } = {}) => {
    const at = String(target);
    if (at === '/api/shell') return respond(200, {});
    if (method !== 'GET') env.posts.push(at);
    let answer = env.answers[at];
    const one = at.match(/\/api\/day\/\d+\/experience\/([^?/]+)\?/);
    if (!answer && at.startsWith('/app/activities/api/experiences?')) answer = env.list;
    else if (!answer && one) answer = { experience: env.list.experiences.find((exp) => exp.id === one[1]) };
    if (typeof answer === 'function') answer = answer();
    return answer ? respond(200, answer) : respond(404, {});
  };
  const win = {
    ...timers,
    fetch,
    location: new URL('https://journal.example/app/experiences/'),
    addEventListener() {},
    removeEventListener() {},
    matchMedia: () => ({ matches: false }),
    JournalClock: { today: () => '20261031' },
    SurfaceState: { loading: () => '', error: () => '<div class="is-error"></div>' },
    AppServices: {},
  };
  win.window = win;
  win.document = doc;
  const go = (_state, _title, next) => { win.location = new URL(next, win.location.href); };
  win.history = { state: null, pushState: go, replaceState: go };
  const context = vm.createContext({
    ...timers, window: win, document: doc, fetch,
    URL, URLSearchParams, Headers, Response, ReadableStream, TextDecoder, AbortController, AbortSignal, DOMException,
    console: { ...console, log() {}, warn() {}, error() {} }, Intl, Element,
  });
  loadWindowCatalog(context);
  shellSources.forEach((source) => vm.runInContext(source, context));
  vm.runInContext(pageScript, context);
  const settle = async () => { for (let i = 0; i < 25; i += 1) await new Promise((resolve) => setImmediate(resolve)); };
  await win.SolViews.mount('experiences', { reportReady() {} });
  await settle();
  return Object.assign(env, {
    win,
    settle,
    q: (selector) => doc.querySelector(selector),
    async click(selector) {
      const el = doc.querySelector(selector);
      assert.ok(el, `${selector} is there`);
      el.dispatchEvent({ type: 'click', bubbles: true, preventDefault() {} });
      await settle();
    },
  });
}

const plain = (text) => text.replaceAll('&#39;', "'").replaceAll('&#039;', "'").replaceAll('&quot;', '"');
const quantity = (env, n) => ['quantity', env.win.JournalI18n.cardinalQuantity(n)];
const says = (env, selector, key, args) => assert.ok(
  plain(env.q(selector).textContent).includes(env.win.JournalI18n.render(`journal.window.facets.experiences.${key}`, args)),
  `${selector} says ${key}`,
);

const tests = [];
const test = (name, fn) => tests.push({ name, fn });

// Opens an experience over `activities` and hides it. The journal then lists
// what is left, and still answers for the one hidden.
async function hide(...activities) {
  const before = experience('standup', { summary: 'a story', ...holding(...activities) });
  const env = await createPage({ list: listOf([before, experience('chores')]) });
  await env.click('[data-exp-card-id="standup"]');
  const now = { ...before, hidden: true };
  env.answers[recordUrl('standup', 'mute')] = () => {
    env.list = listOf([experience('chores')], { hidden_count: 1 });
    env.answers[recordUrl('standup', '').replace('/?', '?')] = { experience: now };
    return { experience: now };
  };
  env.answers[recordUrl('standup', 'unmute')] = () => {
    env.list = listOf([before, experience('chores')]);
    env.answers[recordUrl('standup', '').replace('/?', '?')] = { experience: before };
    return { experience: before };
  };
  await env.click('[data-exp-hide]');
  return env;
}

test('hiding says once what still shows, and undo brings the experience back', async () => {
  const env = await hide(activity('a'), activity('b'), activity('c', { hidden: true }));
  says(env, '[data-exp-receipt]', 'hide.activities.shown', [quantity(env, 2), ['count', '2']]);
  assert.strictEqual(env.doc.querySelectorAll('[role="status"]').filter((el) => !el.hidden).length, 1, 'one message');
  assert.ok(env.q('[data-exp-unhide]'), 'the experience keeps a way back of its own');
  assert.ok(!env.q('[data-exp-card-id="standup"]'));
  assert.strictEqual(env.q('[data-exp-header-hidden-toggle]').hidden, false, 'hidden ones can be listed');

  await env.click('[data-exp-receipt-undo]');
  assert.deepStrictEqual(env.posts, [recordUrl('standup', 'mute'), recordUrl('standup', 'unmute')]);
  assert.ok(env.q('[data-exp-card-id="standup"]'));
  assert.ok(env.q('[data-exp-hide]'));
  assert.ok(env.q('[data-exp-receipt]').hidden);
});

test('the message leads to the activities that still show', async () => {
  const one = await hide(activity('a', { hidden: true }), activity('b'));
  says(one, '[data-exp-receipt]', 'hide.activities.shown', [quantity(one, 1), ['count', '1']]);
  assert.strictEqual(one.q('a[data-exp-receipt-activities]').getAttribute('href'), `/app/activities/${DAY}?facet=work#work/b`);

  const several = await hide(activity('a'), activity('b'));
  await several.click('[data-exp-card-id="chores"]');
  await several.click('[data-exp-receipt-activities]');
  assert.ok(several.q('[data-exp-provenance]').open);
  assert.strictEqual(several.doc.querySelectorAll('[data-exp-prov-card]').length, 2);
  assert.ok(several.doc.activeElement === several.q('[data-exp-prov-card="0"]'), 'it takes the focus there');
});

test('an experience whose activities are hidden or gone does not say they show', async () => {
  const env = await hide(activity('a', { hidden: true }), activity('b', { missing: true }));
  says(env, '[data-exp-receipt]', 'hide.activities.none');
  assert.ok(!env.q('[data-exp-receipt-activities]'));
  assert.ok(env.q('[data-exp-receipt-undo]'));
});

test('an experience hidden earlier says so and can be unhidden', async () => {
  const env = await createPage({ list: listOf([experience('standup', { hidden: true })], { hidden_count: 1 }) });
  await env.click('[data-exp-card-id="standup"]');
  says(env, '.exp-detail-meta', 'cue.hidden');
  assert.ok(env.q('[data-exp-receipt]').hidden);
  assert.ok(env.q('[data-exp-unhide]'));
});

const story = (env) => env.q('[data-exp-story]')?.getAttribute('data-exp-story') ?? null;
const opened = (env) => env.q('[data-exp-provenance]').open;

test('an experience with no story says whether one is coming, over its open activities', async () => {
  const parts = holding(activity('a'));
  const env = await createPage({
    list: listOf([
      experience('coming', { ...parts, story_pending: true }),
      experience('none', { ...parts, story_pending: false }),
      experience('told', { ...parts, summary: 'a story' }),
      experience('moments', { ...parts, moments: [{ id: 'm', summary: 'said hello' }] }),
    ]),
  });
  for (const [id, state] of [['coming', 'waiting'], ['none', 'none'], ['told', null], ['moments', null], ['coming', 'waiting']]) {
    await env.click(`[data-exp-card-id="${id}"]`);
    assert.strictEqual(story(env), state, id);
    if (state) says(env, '[data-exp-story]', `story.${state}`);
    assert.strictEqual(opened(env), state !== null, id);
  }
});

test('a list the owner closed stays closed when its experience is drawn again', async () => {
  const env = await createPage({ list: listOf([experience('standup', holding(activity('a')))]) });
  await env.click('[data-exp-card-id="standup"]');
  const fold = env.q('[data-exp-provenance]');
  fold.open = false;
  fold.dispatchEvent({ type: 'toggle', bubbles: true });
  await env.click('[data-exp-edit]');
  await env.click('[data-exp-edit-cancel]');
  assert.strictEqual(opened(env), false);
});

(async () => {
  let failed = 0;
  for (const { name, fn } of tests) {
    try { await fn(); } catch (error) { failed += 1; console.error(`FAIL ${name}\n${error.stack}`); }
  }
  if (failed) process.exit(1);
  console.log(`DOM CASES: ${tests.length} passed`);
})();
