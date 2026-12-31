// SPDX-License-Identifier: AGPL-3.0-only
// Copyright (c) 2026 sol pbc

// The experiences page under plain Node with a stand-in DOM: what stays on the
// page while something else is read, what it says without an answer, and how it
// follows an experience the journal is still writing up. Its reads and changes
// go through the shell's own api.js, store.js, views.js and writes.js, on a
// simulated clock.

const assert = require('assert');
const fs = require('fs');
const path = require('path');
const vm = require('vm');
const { loadWindowCatalog } = require('../../solstone-core-convey-shell/tests/journal_catalog_dom.js');
const { addMoves } = require('../../solstone-core-convey-shell/tests/view_moves.js');
const { firstReads } = require('../../solstone-core-convey-shell/tests/view_needs.js');
const { Document, Element, parseHtml } = require('./page_dom.js');

const crateDir = process.argv[2];
assert.ok(crateDir, 'crate directory argument is required');
const pageHtml = fs.readFileSync(path.join(crateDir, 'assets/experiences/workspace.html'), 'utf8');
const markup = pageHtml.slice(pageHtml.indexOf('</style>') + '</style>'.length, pageHtml.indexOf('<script>'));
const pageScript = pageHtml.slice(pageHtml.indexOf('<script>') + '<script>'.length, pageHtml.lastIndexOf('</script>'));
const sharingSource = fs.readFileSync(path.join(crateDir, 'assets/experiences/sharing.js'), 'utf8');
const shellSources = ['api.js', 'store.js', 'views.js', 'writes.js', 'glance.js']
  .map((name) => fs.readFileSync(path.join(crateDir, '../solstone-core-convey-shell/assets/static', name), 'utf8'));
const dateFormatSource = fs.readFileSync(path.join(crateDir, '../solstone-core-convey-shell/assets/static/date_format.js'), 'utf8');
Element.prototype.getAttributeNames ||= function getAttributeNames() { return Object.keys(this.attributes); };

const DAY = '20261029';
const NEXT_DAY = '20261030';

function experience(id, overrides = {}) {
  return {
    id, primary_facet: 'work', anchor_day: DAY, title: `the ${id}`, summary: '',
    started_at: '2026-10-29T10:00:00', ended_at: '2026-10-29T11:00:00', composed_at: 'one', updated_at: 'one',
    moments: [], activity_refs: [], activities: [], owner_holds: {}, hidden: false, ...overrides,
  };
}

function listOf(experiences, overrides = {}) {
  return {
    experiences, facets: [{ name: 'work', title: 'Work', count: 1 }, { name: 'home', title: 'Home', count: 1 }],
    hidden_count: 1, has_more: false, next_before: null, ...overrides,
  };
}

const respond = (status, body) => new Response(JSON.stringify(body), { status, headers: { 'Content-Type': 'application/json' } });
const answered = (status, error, reasonCode) => respond(status, { error, reason_code: reasonCode });

function makeClock() {
  let now = Date.now();
  let last = 0;
  const timers = new Map();
  const flush = async () => { for (let i = 0; i < 25; i += 1) await new Promise((resolve) => setImmediate(resolve)); };
  return {
    now: () => now,
    setTimeout(fn, ms, ...args) {
      last += 1;
      timers.set(last, { at: now + (Number(ms) || 0), fn: () => fn(...args) });
      return last;
    },
    clearTimeout: (id) => timers.delete(id),
    async advance(ms) {
      const end = now + ms;
      for (;;) {
        await flush();
        const due = [...timers].filter(([, timer]) => timer.at <= end).sort(([, a], [, b]) => a.at - b.at)[0];
        if (!due) break;
        now = Math.max(now, due[1].at);
        timers.delete(due[0]);
        due[1].fn();
      }
      now = end;
    },
  };
}

// `answers` holds what the journal says, by address, or by method and address:
// a body, a response, or a function that gives either or throws for no answer.
async function createPage({ url = '/app/experiences/', list = listOf([experience('standup')]), wide = false, sharing = null, place = null } = {}) {
  const doc = new Document();
  parseHtml(markup, doc).forEach((el) => doc.body.appendChild(el));
  const clock = makeClock();
  const polls = new Set();
  const returns = new Set();
  const listeners = new Map();
  const ready = [];
  let locks = 0;
  const env = { doc, ready, clock, reads: [], posts: [], questions: [], notices: [], list, answers: { ...sharing }, offline: false, polls };
  const timers = { setTimeout: clock.setTimeout, clearTimeout: clock.clearTimeout, setInterval() {}, clearInterval() {} };
  const fetch = async (target, { method = 'GET', body } = {}) => {
    const at = String(target);
    if (at === '/api/shell') return respond(200, {});
    let answer = env.answers[`${method} ${at}`] || env.answers[at];
    if (method === 'GET') {
      env.reads.push(at);
      if (env.offline) throw new TypeError('offline');
      const one = at.match(/\/api\/day\/\d+\/experience\/([^?/]+)\?/);
      if (!answer && at.startsWith('/app/activities/api/experiences?')) answer = env.list;
      else if (!answer && one) answer = { experience: env.list.experiences.find((exp) => exp.id === one[1]) };
      else if (!answer) answer = respond(404, {});
    } else {
      env.posts.push({ url: at, method, body: body && JSON.parse(body) });
    }
    const said = await (typeof answer === 'function' ? answer() : answer) || {};
    return said instanceof Response ? said : respond(200, said);
  };
  const win = {
    crypto,
    ...timers,
    fetch,
    location: new URL(url, 'https://journal.example'),
    addEventListener(type, fn) { listeners.set(type, [...(listeners.get(type) || []), fn]); },
    removeEventListener() {},
    matchMedia: (query) => ({ matches: query.includes('min-width') === wide }),
    JournalClock: { today: () => '20261031' },
    SurfaceState: {
      loading: () => '<div class="is-loading"></div>',
      error: () => '<div class="is-error"><button type="button" class="surface-state-retry"></button></div>',
    },
    appEvents: { linkLost: () => false, onLink: () => () => {} },
    solContinuity: {
      resting: () => false,
      visit() { const at = locks; return () => at === locks; },
      onReturn(fn) { returns.add(fn); return () => returns.delete(fn); },
    },
    AppServices: {
      visibleInterval(fn) { polls.add(fn); return () => polls.delete(fn); },
      notifications: { show: (notice) => env.notices.push(notice) },
    },
    SolQuestion: { ask: async (question) => { env.questions.push(question); return Boolean(env.yes); } },
    // What the shell kept of the view as the owner left it, through JSON as there.
    solPlaces: { arriving: () => (place ? JSON.parse(JSON.stringify(place.state)) : null), drew() {} },
  };
  win.window = win;
  win.document = doc;
  const go = (_state, _title, next) => { win.location = new URL(next, win.location.href); };
  win.history = { pushState: go, replaceState: go };
  class PageDate extends Date {
    constructor(...args) { super(...(args.length ? args : [clock.now()])); }
    static now() { return clock.now(); }
  }
  const context = vm.createContext({
    ...timers, window: win, document: doc, fetch, Date: PageDate,
    URL, URLSearchParams, Headers, Response, ReadableStream, TextDecoder, AbortController, AbortSignal, DOMException,
    console: { ...console, log() {}, warn() {}, error() {} },
    Intl, Element, CSS: { escape: (value) => value },
  });
  loadWindowCatalog(context);
  vm.runInContext(dateFormatSource, context);
  win.JournalFormat = { clockSpan: win.JournalFormat.clockSpan, entityType: win.JournalFormat.entityType };
  shellSources.forEach((source) => vm.runInContext(source, context));
  let handle = null;
  let definition = null;
  const { register } = win.SolViews;
  win.SolViews = {
    ...win.SolViews,
    register(name, view) {
      definition = view;
      register(name, { ...view, mount(ctx) { env.ctx = addMoves(ctx); env.ctx.confirmLoss = () => win.SolQuestion.ask({ loss: true }); handle = view.mount(ctx); return handle; } });
    },
  };
  if (sharing) vm.runInContext(sharingSource, context);
  vm.runInContext(pageScript, context);
  await win.SolViews.mount('experiences', { reportReady: (state) => ready.push(state) });
  // Without an answer, a read is asked for twice more before it is given up.
  const settle = () => clock.advance(env.offline ? 20000 : 0);
  await settle();
  const the = (found) => {
    const el = typeof found === 'string' ? doc.querySelector(found) : found;
    assert.ok(el, `${found} is there`);
    return el;
  };
  const fire = async (found, type) => {
    const el = the(found);
    // As in a browser, a control that is off can't be pressed.
    if (type === 'click' && el.disabled) return;
    el.dispatchEvent({ type, bubbles: true, button: 0, preventDefault() {} });
    await settle();
  };
  return Object.assign(env, {
    win,
    settle,
    fire,
    needs: definition.needs,
    place: () => env.ctx.kept.save(),
    blocks: () => env.ctx.kept.blocks(),
    escape: async () => {
      doc.dispatchEvent({ type: 'keydown', key: 'Escape', bubbles: true, preventDefault() {} });
      await settle();
    },
    q: (selector) => doc.querySelector(selector),
    click: (found) => fire(found, 'click'),
    async typeInto(selector, value) {
      the(selector).focus();
      the(selector).value = value;
      await fire(selector, 'input');
    },
    // What is asked for at `sent` is answered only once told what to say.
    hold(sent) {
      let say;
      const answer = new Promise((resolve) => { say = resolve; });
      env.answers[sent] = () => answer;
      return async (said) => { say(said); await settle(); };
    },
    // Until the page has told the owner it can't say.
    giveUp: () => clock.advance(61000),
    async lockAndUnlock(meanwhile = () => {}) {
      locks += 1;
      win.SolWrites.lock();
      await meanwhile();
      (listeners.get('sol-dashboard-unlocked') || []).forEach((fn) => fn({ type: 'sol-dashboard-unlocked' }));
      await settle();
    },
    cards: () => doc.querySelectorAll('[data-exp-card-id]').map((card) => card.getAttribute('data-exp-card-id')),
    step: (day) => env.ctx.move(day ? `/app/experiences/${day}` : '/app/experiences/', { mode: 'push' }, (move) => handle.update({ day }, move)),
    async poll() { const asked = [...polls].map((fn) => fn()); await settle(); await Promise.all(asked); await settle(); },
    async returned() { const asked = [...returns].map((fn) => fn()); await settle(); await Promise.all(asked); await settle(); },
  });
}

const tests = [];
const test = (name, fn) => tests.push({ name, fn });

test('the list and a form in progress stay until another day, facet, hidden records or more are read', async () => {
  const env = await createPage({ list: listOf([experience('standup')], { has_more: true, next_before: 'x' }) });
  await env.click('[data-exp-new]');
  await env.typeInto('[data-create-title]', 'typed');
  const stays = () => {
    assert.deepStrictEqual(env.cards(), ['standup']);
    assert.strictEqual(env.q('[data-create-title]').value, 'typed');
    assert.strictEqual(env.win.location.pathname + env.win.location.search, '/app/experiences/');
    assert.strictEqual(env.q('[data-exp-load-more]').hasAttribute('disabled'), false);
  };
  const facet = '.exp-scope-option[data-facet="home"]';
  for (const press of [() => env.step(NEXT_DAY), () => env.click(facet), () => env.click('[data-exp-toggle-hidden]'), () => env.click('[data-exp-load-more]')]) {
    env.offline = true;
    await press();
    env.offline = false;
    await env.settle();
    stays();
  }
  env.list = listOf([experience('older')]);
  await env.click('[data-exp-load-more]');
  assert.deepStrictEqual(env.cards(), ['standup', 'older']);
  env.list = listOf([experience('chores', { primary_facet: 'home' })]);
  await env.click(facet);
  assert.deepStrictEqual(env.cards(), ['chores']);
  assert.strictEqual(env.win.location.search, '?facet=home');
  await env.click('[data-exp-toggle-hidden]');
  assert.ok(env.reads.some((url) => url.includes('facet=home') && url.includes('include_hidden=1')));
  env.list = listOf([experience('fresh', { anchor_day: NEXT_DAY })]);
  assert.strictEqual(await env.step(NEXT_DAY), 'committed');
  await env.settle();
  assert.deepStrictEqual(env.cards(), ['fresh']);
  assert.strictEqual(env.q('[data-exp-create-form]'), null);
});

test('a text box reached with Tab comes into view whole, and one that is typed in stays put', async () => {
  const { env } = await editing();
  const box = env.q('#exp-edit-summary');
  let moved = 0;
  box.scrollIntoView = () => { moved += 1; };
  for (const key of ['a', 'Tab']) box.dispatchEvent({ type: 'keyup', key, bubbles: true });
  assert.strictEqual(moved, 1);
});

// The shell's move, as moves.js has it: `giveUp` ends what a press was opening, of `from`
// only when that is named, and never a back. What is ended and what is no longer said are
// told in order.
function moving(env, mode = 'push', from = 'experience') {
  const told = { ended: [], forgot: [] };
  env.win.solMoves = {
    current: () => (told.ended.length ? null : { asked: true, committed: false, mode, end: (how) => told.ended.push(how) }),
    giveUp(asked = null) {
      if (mode === 'pop' || told.ended.length || (asked && asked !== from)) return false;
      told.ended.push('cancelled');
      return true;
    },
    forgetFailed(from) { told.forgot.push(from); },
  };
  return told;
}

test('going back to the list gives up what a link in it was opening, and lets a back of the owner go on', async () => {
  for (const [mode, given] of [['push', ['cancelled']], ['pop', []]]) {
    const env = await createPage({ list: listOf([experience('standup'), experience('chores')]) });
    if (!env.q('[data-exp-back]')) await env.click('[data-exp-card-id]');
    const { ended, forgot } = moving(env, mode);
    await env.click('[data-exp-back]');
    assert.deepStrictEqual(ended, given, mode);
    assert.deepStrictEqual(forgot, ['experience'], 'what is said of one that failed goes too');
  }
});

test('opening another experience gives up what a link in the first was opening, and what is said if it failed', async () => {
  // Earlier ones they asked for were asked for on the page itself.
  for (const [mode, from, given] of [['push', 'experience', ['cancelled']], ['push', null, []], ['pop', 'experience', []]]) {
    const env = await createPage({ list: listOf([experience('standup'), experience('chores')]) });
    await env.click('[data-exp-card-id="standup"]');
    assert.strictEqual(env.q('[data-exp-detail]').getAttribute('data-asked-from'), 'experience');
    const { ended, forgot } = moving(env, mode, from);
    await env.click('[data-exp-card-id="chores"]');
    assert.deepStrictEqual([ended, forgot], [given, ['experience']], mode);
    assert.ok(env.q('[data-exp-detail]').textContent.includes('chores'));
  }
});

test('a page still opening is given up before unsaved words are asked about, and by another experience in any case', async () => {
  for (const [words, leave, given] of [['still mine', true, [1]], ['still mine', false, [1]], [null, true, []]]) {
    const asked = [];
    const { env } = await editing();
    const box = () => env.q('#exp-edit-summary');
    if (words) await env.typeInto('#exp-edit-summary', words);
    const { ended } = moving(env);
    env.win.SolQuestion.ask = async () => { asked.push(ended.length); return leave; };
    await env.click('[data-exp-card-id="chores"]');
    assert.deepStrictEqual(asked, given);
    assert.strictEqual(ended.length, 1);
    if (words && !leave) assert.strictEqual(box().value, words, 'what was typed is still there');
    else assert.ok(!box(), 'the form is gone');
  }
});

test('starting a form gives up what a link beside it was opening, and lets a back of the owner go on', async () => {
  for (const press of ['[data-exp-edit]', '[data-exp-new]', '[data-exp-open-activities]']) {
    for (const [mode, given] of [['push', ['cancelled']], ['pop', []]]) {
      const env = await createPage({ list: listOf([experience('standup'), experience('chores')]) });
      if (!env.q('[data-exp-edit]')) await env.click('[data-exp-card-id]');
      const { ended } = moving(env, mode);
      await env.click(press);
      assert.deepStrictEqual(ended, given, `${press} ${mode}`);
    }
  }
});

test('what it needs to open is the list it then asks for', async () => {
  for (const url of ['/app/experiences/', `/app/experiences/${DAY}?facet=home work#work/standup`]) {
    const env = await createPage({ url });
    assert.deepStrictEqual(await firstReads(env.needs, url), env.reads.slice(0, 1));
  }
});

test('a day without experiences is only called empty once its activities have been read', async () => {
  const env = await createPage({ url: `/app/experiences/${DAY}`, list: listOf([]) });
  assert.strictEqual(env.q('[data-quiet-day]'), null, 'nothing is known of its activities yet');
  assert.ok(env.q('[data-exp-stream] .surface-state-retry'));
  env.answers[`/app/activities/api/day/${DAY}/view`] = { items: [{ id: 'a', facet: 'work' }] };
  await env.returned();
  assert.strictEqual(env.q('[data-quiet-day]').getAttribute('data-quiet-day'), 'with-activities');
  const reads = env.reads.length;
  await env.returned();
  assert.strictEqual(env.reads.length, reads, 'nothing is left to ask again');
});

// On a narrow page an open experience takes the list's place, so whatever was
// pressed can go out of sight. The stand-in page has no layout of its own.
test('on a narrow page the focus follows what is in sight, and comes back to where it left', async () => {
  const seen = (el) => {
    const open = el.ownerDocument.querySelector('[data-experiences-root]').classList.contains('exp-shell--detail-open');
    const within = (selector) => Boolean(el.closest(selector));
    if (!el.isConnected) return false;
    if (within('.exp-header') || within('.exp-stream-pane')) return !open;
    return !within('[data-exp-back]') || open;
  };
  Element.prototype.getClientRects = function getClientRects() { return seen(this) ? [{}] : []; };
  try {
    const env = await createPage({ list: listOf([experience('standup'), experience('lunch')]) });
    const held = () => env.doc.activeElement;
    const press = async (selector) => { env.q(selector).focus(); await env.click(selector); };
    await press('.exp-header [data-exp-new]');
    assert.ok(held().hasAttribute('data-exp-back'), 'a new one starts at the way back');
    await press('[data-exp-back]');
    assert.ok(held().hasAttribute('data-exp-new'), 'and leaving it returns to the button');
    await press('.exp-header [data-exp-new]');
    await press('[data-exp-create-cancel]');
    assert.ok(held().hasAttribute('data-exp-new'), 'as cancel does');
    await press('[data-exp-card-id="lunch"]');
    assert.ok(held().hasAttribute('data-exp-back'), 'an experience opens at the way back');
    await press('[data-exp-back]');
    assert.strictEqual(held().getAttribute('data-exp-card-id'), 'lunch', 'and leaving it returns to its card');
  } finally {
    delete Element.prototype.getClientRects;
  }
});

test('a new experience keeps what was typed while its activities are read again', async () => {
  const env = await createPage({ url: `/app/experiences/${DAY}` });
  await env.click('[data-exp-new]');
  await env.typeInto('[data-create-title]', 'typed');
  assert.ok(env.q('[data-exp-create-form] .surface-state-retry'), 'it does not say the day has none');
  env.answers[`/app/activities/api/day/${DAY}/view`] = { items: [{ id: 'a', facet: 'work', title: 'a walk' }] };
  await env.returned();
  assert.ok(env.q('[data-create-act-idx]'));
  assert.strictEqual(env.q('[data-create-title]').getAttribute('value'), 'typed');
});

test('a change whose list got no answer keeps the page, and is read, not sent, on the return', async () => {
  const env = await createPage();
  await env.click('[data-exp-card-id="standup"]');
  const drawn = env.ready.length;
  env.offline = true;
  await env.click('[data-exp-hide]');
  env.offline = false;
  assert.strictEqual(env.posts.length, 1);
  assert.deepStrictEqual(env.cards(), ['standup']);
  assert.ok(!env.ready.slice(drawn).includes('error'), 'a page with something on it is not a failed page');
  env.list = listOf([experience('left')]);
  await env.returned();
  assert.deepStrictEqual(env.cards(), ['left']);
  assert.strictEqual(env.posts.length, 1);
});

const plain = (text) => text.replaceAll('&#39;', "'").replaceAll('&#039;', "'");
const said = (env) => plain(env.doc.body.textContent);
const unsure = (env) => said(env).includes(env.win.SolWrites.unsettledText('unconfirmed'));
const noted = (env) => plain(env.notices.map((notice) => notice.title).join('\n'));
const submit = (env, form) => env.fire(form, 'submit');
// No answer at all, and one that says only that something went wrong.
// The last is what the journal says to a request that reaches it a second time
// under one name: the first may have done its work (change_once.rs).
const LOST = [
  () => { throw new TypeError('offline'); },
  () => answered(500, 'that did not work'),
  () => new Response('{"reason_code":"change_already_taken"}', { status: 500, headers: { 'Content-Type': 'application/json; solstone-change=taken' } }),
];

// The changes an owner makes to an experience. `press` makes one, from where the
// last left off if need be. `made` is what the journal then has, and `done` and
// `kept` what the page shows once it is made, or while it may not be.
const recordUrl = (id, action) => `/app/activities/api/day/${DAY}/experience/${id}/${action}?facet=work`;
const DETAIL = `/app/activities/api/day/${DAY}/experience/standup?facet=work`;
const CREATE = '/app/activities/api/experiences/create';
const MOMENT = {
  id: 'm1', started_at: '2026-10-29T10:00:00', ended_at: '2026-10-29T10:10:00', summary: 'said hello',
  activity_refs: [], segment_refs: [], media_refs: [],
};
const part = (id) => ({ ref: { day: DAY, stream: 'room', id }, title: `part ${id}` });
const made = (parts, near = []) => ({ activities: parts.map((id) => part(id).ref), hydrated: { activities: parts.map(part) }, nearby_candidates: near.map(part) });
const edit = async (env) => { if (!env.q('[data-exp-edit-form]')) await env.click('[data-exp-edit]'); };
const activities = async (env) => { if (!env.q('[data-exp-activities-done]')) await env.click('[data-exp-open-activities]'); };
const titleIs = (words) => (env) => assert.strictEqual(env.q('.exp-detail-title').textContent, words);
const CHANGES = {
  'new words': {
    url: recordUrl('standup', 'update'),
    press: async (env) => {
      await edit(env);
      await env.typeInto('#exp-edit-title', 'new words');
      await submit(env, '[data-exp-edit-form]');
    },
    made: { title: 'new words', revision: 2 },
    done: titleIs('new words'),
    kept: (env) => assert.strictEqual(env.q('#exp-edit-title').value, 'new words'),
  },
  'a moment at another time': {
    url: recordUrl('standup', 'update'),
    start: { moments: [MOMENT] },
    press: async (env) => {
      await edit(env);
      await env.typeInto('[data-moment-start]', '10:05');
      await submit(env, '[data-exp-edit-form]');
    },
    made: { revision: 2, moments: [{ ...MOMENT, started_at: '2026-10-29T10:05:00' }] },
    done: titleIs('the standup'),
    kept: (env) => assert.strictEqual(env.q('[data-moment-start]').value, '10:05'),
  },
  'words given back': {
    url: recordUrl('standup', 'update'),
    start: { title: 'mine', owner_holds: { title: true } },
    press: async (env) => {
      await edit(env);
      if (!env.q('[data-exp-release-confirm]')) await env.click('[data-exp-release-hold]');
      await env.click('[data-exp-release-confirm]');
    },
    made: { revision: 2, title: 'theirs', owner_holds: {} },
    done: (env) => {
      assert.strictEqual(env.q('#exp-edit-title').value, 'theirs');
      assert.ok(!env.q('[data-exp-release-hold]'));
    },
    kept: (env) => assert.strictEqual(env.q('#exp-edit-title').value, 'mine'),
  },
  'another activity': {
    url: recordUrl('standup', 'activities'),
    start: made(['a'], ['b']),
    press: async (env) => { await activities(env); await env.click('[data-exp-add-cand]'); },
    made: made(['a', 'b']),
    done: (env) => assert.ok(env.q('[data-exp-remove-act="1"]')),
    kept: (env) => assert.ok(env.q('[data-exp-add-cand]')),
  },
  'one activity less': {
    url: recordUrl('standup', 'activities'),
    start: made(['a', 'b']),
    press: async (env) => { await activities(env); await env.click('[data-exp-remove-act="1"]'); },
    made: made(['a']),
    done: (env) => assert.ok(!env.q('[data-exp-remove-act="1"]')),
    kept: (env) => assert.ok(env.q('[data-exp-remove-act="1"]')),
  },
  hide: {
    url: recordUrl('standup', 'mute'),
    press: (env) => env.click('[data-exp-hide]'),
    made: { hidden: true },
    done: (env) => assert.ok(!env.q('[data-exp-hide]')),
    kept: (env) => assert.ok(env.q('[data-exp-hide]')),
  },
  unhide: {
    url: recordUrl('standup', 'unmute'),
    start: { hidden: true },
    press: (env) => env.click('[data-exp-unhide]'),
    made: { hidden: false },
    done: (env) => assert.ok(env.q('[data-exp-hide]')),
    kept: (env) => assert.ok(env.q('[data-exp-unhide]')),
  },
  'a new experience': {
    url: CREATE,
    // Nothing the page can read says which one it made.
    unproven: true,
    press: async (env) => {
      if (!env.q('[data-exp-create-form]')) {
        env.answers[`/app/activities/api/day/${DAY}/view`] = { items: [{ id: 'a', facet: 'work', title: 'a walk' }] };
        await env.click('[data-exp-new]');
        env.q('[data-create-day]').value = '2026-10-29';
        await env.fire('[data-create-day]', 'change');
        env.q('[data-create-act-idx]').checked = true;
        await env.fire('[data-create-act-idx]', 'change');
        await env.typeInto('[data-create-title]', 'typed');
      }
      await submit(env, '[data-exp-create-form]');
    },
    answer: { experience: experience('walk', { title: 'typed' }) },
    done: titleIs('typed'),
    kept: (env) => assert.strictEqual(env.q('[data-create-title]').value, 'typed'),
  },
};
for (const [name, change] of Object.entries(CHANGES)) {
  const before = experience('standup', { revision: 1, ...change.start });
  const after = { ...before, ...change.made };
  const answer = change.answer || { experience: after };
  const open = async (reply) => {
    const env = await createPage({ list: listOf([before, experience('chores')]) });
    if (reply) env.answers[change.url] = () => reply(env);
    await env.click('[data-exp-card-id="standup"]');
    return env;
  };
  const make = (env) => { env.list = listOf([...(change.answer ? [before, change.answer.experience] : [after]), experience('chores')]); };

  if (!change.unproven) {
    test(`${name}: made without saying so is shown as made, and sent once`, async () => {
      for (const lose of LOST) {
        const env = await open((page) => { make(page); return lose(); });
        await change.press(env);
        assert.strictEqual(env.posts.length, 1);
        assert.ok(!unsure(env));
        assert.ok(!env.q('.exp-error'));
        change.done(env);
      }
    });
  }

  test(`${name}: one that can't be told is said as one, and the same again asks the owner first`, async () => {
    for (const lose of LOST) {
      const env = await open(lose);
      await change.press(env);
      assert.ok(unsure(env));
      change.kept(env);
      await change.press(env);
      assert.strictEqual(env.posts.length, 1);
      assert.strictEqual(env.questions.length, 1);
    }
  });

  test(`${name}: a refusal is said as one, and it can be sent again`, async () => {
    const env = await open(() => answered(404, 'that is gone', 'activity_not_found'));
    await change.press(env);
    assert.ok(env.q('.exp-error'));
    assert.ok(!unsure(env));
    change.kept(env);
    env.answers[change.url] = () => { make(env); return answer; };
    await change.press(env);
    assert.strictEqual(env.posts.length, 2);
    assert.strictEqual(env.questions.length, 0);
    assert.ok(!env.q('.exp-error'));
    change.done(env);
  });

  test(`${name}: pressed twice, it is sent once`, async () => {
    const env = await open();
    const reply = env.hold(change.url);
    await change.press(env);
    await change.press(env);
    assert.strictEqual(env.posts.length, 1);
    make(env);
    await reply(answer);
    assert.strictEqual(env.posts.length, 1);
    change.done(env);
  });

  test(`${name}: an answer that comes late is taken where the change was made`, async () => {
    const env = await open();
    let reply = env.hold(change.url);
    await change.press(env);
    await env.giveUp();
    assert.ok(unsure(env));
    change.kept(env);
    make(env);
    await reply(answer);
    assert.ok(!unsure(env));
    assert.ok(!env.q('.exp-error'));
    change.done(env);

    const refused = await open();
    reply = refused.hold(change.url);
    await change.press(refused);
    await refused.giveUp();
    await reply(answered(400, 'that can not be done'));
    assert.ok(refused.q('.exp-error'));
    assert.ok(!unsure(refused));
    change.kept(refused);
  });

  test(`${name}: an answer that comes late leaves another experience's form, and what is typed in it, alone`, async () => {
    for (const outcome of ['made', 'refused']) {
      const env = await open();
      const reply = env.hold(change.url);
      await change.press(env);
      await env.giveUp();
      env.yes = true;
      await env.click('[data-exp-card-id="chores"]');
      const hash = env.win.location.hash;
      await edit(env);
      await env.typeInto('#exp-edit-title', 'typed for chores');
      const field = env.q('#exp-edit-title');
      if (outcome === 'made') make(env);
      await reply(outcome === 'made' ? answer : answered(400, 'that can not be done'));
      assert.ok(env.q('#exp-edit-title') === field, 'the form is not drawn again');
      assert.strictEqual(field.value, 'typed for chores');
      assert.ok(env.doc.activeElement === field, 'it keeps the focus');
      assert.ok(!env.q('.exp-error'));
      assert.strictEqual(env.win.location.hash, hash);
      assert.strictEqual(env.notices.length, outcome === 'made' ? 0 : 1, 'a refusal still reaches the owner');
      await submit(env, '[data-exp-edit-form]');
      assert.strictEqual(env.posts.length, 2);
      assert.strictEqual(env.posts[1].url, recordUrl('chores', 'update'));
      assert.deepStrictEqual(env.posts[1].body, { title: 'typed for chores', expected_revision: 0 });
    }
  });

  test(`${name}: an answer that comes late opens nothing in the list, or on another day`, async () => {
    for (const go of ['list', 'day']) {
      const env = await open();
      const reply = env.hold(change.url);
      await change.press(env);
      await env.giveUp();
      env.yes = true;
      if (go === 'list') await env.click('[data-exp-back]');
      else {
        env.list = listOf([experience('fresh', { anchor_day: NEXT_DAY })]);
        await env.step(NEXT_DAY);
        await env.settle();
      }
      const { href } = env.win.location;
      if (go === 'list') make(env);
      await reply(answer);
      assert.ok(!env.q('.exp-detail-title'));
      assert.ok(!env.q('.exp-card--selected'));
      assert.strictEqual(env.win.location.href, href);
      if (go === 'day') assert.deepStrictEqual(env.cards(), ['fresh']);
    }
  });

  test(`${name}: a lock and unlock while it is out leaves it usable`, async () => {
    for (const answered of [false, true]) {
      const env = await open();
      const reply = env.hold(change.url);
      await change.press(env);
      await env.lockAndUnlock(() => (answered ? reply(answer) : null));
      assert.ok(unsure(env));
      change.kept(env);
      await change.press(env);
      assert.strictEqual(env.questions.length, 1, 'the control can be pressed again');
    }
  });
}

// A form that stood open while its experience changed: a recording was deleted,
// the journal wrote it again, or it was edited somewhere else.
const UPDATE = recordUrl('standup', 'update');
const NOT_SAVED = "couldn't save your changes. nothing changed.";
const STAYED = "this experience changed while you were editing, so your changes weren't saved. what you wrote is still here. copy anything you want to keep, then cancel and edit again.";
const TALK = { ...MOMENT, id: 'm2', started_at: '2026-10-29T10:20:00', ended_at: '2026-10-29T10:30:00', summary: 'the talk', segment_refs: ['20261029/room/102000_600'] };
const FULL = { revision: 3, title: 'standup and a talk', summary: 'We met, then the talk.', moments: [MOMENT, TALK] };
// What a delete of the talk's recording leaves until the journal has written it again.
const CUT = { composed_at: null, summary: '', moments: [MOMENT] };

// The page with the form open, and the journal's side of it: `now` is what it has,
// `put` changes that, and a save is taken only over the version that it names.
async function editing(start = {}) {
  const env = await createPage({ list: listOf([experience('standup', { ...FULL, ...start }), experience('chores')]) });
  const journal = {
    get now() { return env.list.experiences[0]; },
    put(next) { env.list = listOf([{ ...journal.now, ...next, revision: journal.now.revision + 1 }, experience('chores')]); },
    save() {
      const { expected_revision: over, clear_holds: given, ...words } = env.posts.at(-1).body;
      if (over !== undefined && over !== journal.now.revision) return answered(409, NOT_SAVED, 'experience_changed');
      const holds = { ...journal.now.owner_holds, ...Object.fromEntries(Object.keys(words).map((part) => [part, true])) };
      (given || []).forEach((hold) => { holds[hold] = false; });
      journal.put({ ...words, owner_holds: holds });
      return { experience: journal.now, asked: Boolean(given) };
    },
  };
  env.answers[UPDATE] = journal.save;
  await env.click('[data-exp-card-id="standup"]');
  await edit(env);
  const type = (part, words) => env.typeInto({ title: '#exp-edit-title', summary: '#exp-edit-summary', talk: '#exp-m-text-1', hello: '#exp-m-text-0' }[part], words);
  return { env, journal, type, save: () => submit(env, '[data-exp-edit-form]') };
}
const letGo = async (env, token) => {
  await env.click(`[data-exp-release-hold="${token}"]`);
  await env.click('[data-exp-release-confirm]');
};
const stayed = (env) => Boolean(env.q('[data-exp-edit-changed]'));
const saves = (env) => env.posts.filter(({ body }) => !body.clear_holds);

test('words a delete took are not saved again, and what was typed stays in the form', async () => {
  for (const again of ['answered', 'lost']) {
    const { env, journal, type, save } = await editing({ owner_holds: { title: true } });
    await type('talk', 'my own talk');
    journal.put(CUT);
    if (again === 'lost') {
      let reads = 0;
      env.answers[DETAIL] = () => {
        reads += 1;
        if (reads > 1) throw new TypeError('offline');
        return { experience: journal.now };
      };
    }
    await save();
    if (again === 'lost') await env.clock.advance(20000);
    assert.strictEqual(env.posts.length, 0);
    assert.strictEqual(plain(env.q('[data-exp-edit-changed]').textContent), STAYED);
    assert.ok(!unsure(env) && !said(env).includes(NOT_SAVED));
    assert.strictEqual(env.q('#exp-m-text-1').value, 'my own talk');
    delete env.answers[DETAIL];
    await type('hello', 'and more');
    await letGo(env, 'title');
    assert.ok(stayed(env), 'it is said until the form is closed');
    await save();
    assert.strictEqual(saves(env).length, 0, 'the same words are refused again');
    assert.strictEqual(env.q('#exp-m-text-1').value, 'my own talk');
    await env.click('[data-exp-edit-cancel]');
    assert.ok(!said(env).includes('the talk') && !said(env).includes('my own talk'));
    await edit(env);
    assert.ok(!stayed(env));
    assert.ok(!env.q('#exp-m-text-1'));
    await type('hello', 'hello again');
    await save();
    assert.strictEqual(journal.now.moments[0].summary, 'hello again');
    assert.strictEqual(journal.now.moments.length, 1);
  }
});

test('a form closed at once after a refusal shows what is there now', async () => {
  const { env, journal, type, save } = await editing();
  await type('talk', 'my own talk');
  journal.put(CUT);
  let reads = 0;
  env.answers[DETAIL] = () => {
    reads += 1;
    if (reads > 1) throw new TypeError('offline');
    return { experience: journal.now };
  };
  await save();
  await env.clock.advance(20000);
  delete env.answers[DETAIL];
  await env.click('[data-exp-edit-cancel]');
  assert.ok(!said(env).includes('the talk'));
});

test('letting go of one hold and then another does not make old words current', async () => {
  const { env, journal, type, save } = await editing({ owner_holds: { title: true, summary: true } });
  await type('talk', 'my own talk');
  journal.put({ moments: [MOMENT] });
  await letGo(env, 'title');
  await letGo(env, 'summary');
  await save();
  assert.ok(stayed(env));
  assert.strictEqual(saves(env).length, 0);
  assert.strictEqual(journal.now.moments.length, 1);
});

test('a newer title from somewhere else is not written over', async () => {
  const { env, journal, type, save } = await editing();
  await type('title', 'standup and a walk');
  journal.put({ title: 'a better title', owner_holds: { title: true } });
  await save();
  assert.ok(stayed(env));
  assert.strictEqual(env.posts.length, 0);
  assert.strictEqual(env.q('#exp-edit-title').value, 'standup and a walk');
  assert.strictEqual(journal.now.title, 'a better title');
});

test('a change to something else does not stop a save', async () => {
  const { env, journal, type, save } = await editing();
  await type('title', 'mine');
  journal.put({ summary: 'written again', moments: [TALK] });
  await save();
  assert.deepStrictEqual(env.posts[0].body, { title: 'mine', expected_revision: 4 });
  assert.strictEqual(journal.now.summary, 'written again');
  titleIs('mine')(env);
});

test('a title the journal wrote before a delete is not saved with a word changed', async () => {
  for (const held of [false, true]) {
    const { env, journal, type, save } = await editing({ owner_holds: { title: held } });
    await type('title', 'my standup and a talk');
    journal.put(CUT);
    await save();
    assert.strictEqual(stayed(env), !held);
    assert.strictEqual(journal.now.title, held ? 'my standup and a talk' : FULL.title);
  }
  // Letting go of it says nothing of a delete.
  const { env, journal, type, save } = await editing({ owner_holds: { title: true } });
  await letGo(env, 'title');
  await type('title', 'my standup and a talk');
  await save();
  assert.ok(!stayed(env));
  assert.strictEqual(journal.now.title, 'my standup and a talk');
});

test('links a delete took from a moment are not put back with its words', async () => {
  const { env, journal, type, save } = await editing({ owner_holds: { moment_ids: ['m2'] } });
  await type('talk', 'my own talk');
  journal.put({ composed_at: null, moments: [MOMENT, { ...TALK, segment_refs: [] }] });
  await save();
  assert.ok(stayed(env));
  assert.strictEqual(env.posts.length, 0);
});

test('a save goes on from one whose answer was lost, and from letting go of a hold', async () => {
  const lose = ({ env, journal }) => () => { journal.save(); env.offline = true; throw new TypeError('offline'); };
  for (const first of ['save', 'hold']) {
    const form = await editing({ owner_holds: { summary: true } });
    const { env, journal, type, save } = form;
    env.answers[UPDATE] = lose(form);
    if (first === 'save') {
      await type('talk', 'my own talk');
      await save();
    } else await letGo(env, 'summary');
    await env.giveUp();
    assert.ok(unsure(env), first);
    env.offline = false;
    env.answers[UPDATE] = journal.save;
    await type('talk', 'my own talk, and more');
    await save();
    assert.ok(!stayed(env), first);
    assert.strictEqual(journal.now.moments[1].summary, 'my own talk, and more');
    assert.strictEqual(env.posts.length, 2);
    assert.strictEqual(env.questions.length, 0);
  }

  // Its recording was deleted in between.
  const form = await editing();
  const { env, journal, type, save } = form;
  env.win.SolQuestion.ask = async () => true;
  env.answers[UPDATE] = lose(form);
  await type('talk', 'my own talk');
  await save();
  await env.giveUp();
  env.offline = false;
  env.answers[UPDATE] = journal.save;
  journal.put(CUT);
  await type('talk', 'my own talk, and more');
  await save();
  assert.ok(stayed(env));
  assert.strictEqual(env.posts.length, 1);
  assert.strictEqual(journal.now.moments.length, 1);
});

test('a save waits for the one before it, and goes on from that', async () => {
  const { env, journal, type, save } = await editing();
  const reply = env.hold(UPDATE);
  await type('title', 'first');
  await save();
  await env.giveUp();
  await type('title', 'second');
  await save();
  assert.strictEqual(env.posts.length, 1);
  const answer = journal.save();
  env.answers[UPDATE] = journal.save;
  await reply(answer);
  assert.strictEqual(env.posts.length, 2);
  assert.strictEqual(journal.now.title, 'second');
  assert.ok(!stayed(env));
});

test('once a save is confirmed, what it replaced is not saved over again', async () => {
  const { env, journal, type, save } = await editing();
  const reply = env.hold(UPDATE);
  await type('title', 'first');
  await save();
  await type('title', 'second');
  const answer = journal.save();
  env.answers[UPDATE] = journal.save;
  await reply(answer);
  assert.strictEqual(env.q('#exp-edit-title').value, 'second');
  journal.put({ title: FULL.title });
  await save();
  assert.ok(stayed(env));
  assert.strictEqual(journal.now.title, FULL.title);
});

test('what the journal writes again is only refused where it was typed over', async () => {
  for (const part of ['title', 'summary']) {
    const { env, journal, type, save } = await editing({ owner_holds: { title: true, summary: true } });
    await letGo(env, 'summary');
    await type(part, 'typed meanwhile');
    journal.put({ summary: 'written again', composed_at: 'later' });
    await save();
    assert.strictEqual(stayed(env), part === 'summary');
    assert.strictEqual(journal.now[part], part === 'summary' ? 'written again' : 'typed meanwhile');
  }

  const env = await createPage();
  const reply = env.hold(CREATE);
  await CHANGES['a new experience'].press(env);
  await env.typeInto('[data-create-summary]', 'and more');
  const walk = experience('walk', { title: 'typed', composed_at: null });
  env.list = listOf([walk]);
  await reply({ experience: walk });
  env.list = listOf([{ ...walk, revision: 1, composed_at: 'later', summary: 'written meanwhile' }]);
  await submit(env, '[data-exp-edit-form]');
  assert.ok(stayed(env));
  assert.deepStrictEqual(env.posts.map(({ url }) => url), [CREATE]);
});

test('a change between the look and the save is refused by the journal, and said the same way', async () => {
  const { env, journal, type, save } = await editing();
  await type('talk', 'my own talk');
  env.answers[UPDATE] = () => { journal.put(CUT); return journal.save(); };
  await save();
  assert.strictEqual(env.posts.length, 1);
  assert.strictEqual(plain(env.q('[data-exp-edit-changed]').textContent), STAYED);
  assert.ok(!unsure(env) && !said(env).includes(NOT_SAVED));
  assert.strictEqual(env.q('#exp-m-text-1').value, 'my own talk');
  env.answers[UPDATE] = journal.save;
  const look = env.hold(DETAIL);
  await save();
  assert.ok(stayed(env), 'also while it is tried again');
  await look({ experience: journal.now });
  assert.ok(stayed(env));
  assert.strictEqual(env.posts.length, 1);
  assert.strictEqual(env.questions.length, 0, 'nothing is in doubt');
  await env.click('[data-exp-edit-cancel]');
  assert.ok(!said(env).includes('the talk'));
});

test('a refusal after the form was closed only says that nothing was saved', async () => {
  const { env, journal, type, save } = await editing();
  await type('talk', 'my own talk');
  const reply = env.hold(DETAIL);
  await save();
  env.yes = true;
  await env.click('[data-exp-back]');
  assert.strictEqual(lossesAsked(env), 1);
  journal.put(CUT);
  await reply({ experience: journal.now });
  assert.deepStrictEqual(env.notices.map((notice) => plain(notice.title)), [NOT_SAVED]);
  assert.strictEqual(env.posts.length, 0);
});

test('a form opened on an old page takes what is there now where nothing was typed', async () => {
  const { env, journal } = await editing();
  await env.click('[data-exp-edit-cancel]');
  journal.put({ title: 'a better title', moments: [MOMENT] });
  const reply = env.hold(DETAIL);
  await edit(env);
  await env.typeInto('#exp-edit-summary', 'mine');
  await reply({ experience: journal.now });
  assert.strictEqual(env.q('#exp-edit-title').value, 'a better title');
  assert.ok(!env.q('#exp-m-text-1'));
  assert.strictEqual(env.q('#exp-edit-summary').value, 'mine');
  assert.ok(env.doc.activeElement === env.q('#exp-edit-summary'), 'it keeps the focus');
  delete env.answers[DETAIL];
  await submit(env, '[data-exp-edit-form]');
  assert.deepStrictEqual(env.posts[0].body, { summary: 'mine', expected_revision: 4 });

  // An answer to that look which comes after a save was pressed changes nothing.
  const late = await editing();
  await late.env.click('[data-exp-edit-cancel]');
  const old = late.env.hold(DETAIL);
  await edit(late.env);
  delete late.env.answers[DETAIL];
  const wait = late.env.hold(UPDATE);
  await late.type('title', 'mine');
  await late.save();
  await old({ experience: { ...late.journal.now, revision: 9, summary: 'from the look' } });
  assert.strictEqual(late.env.q('#exp-edit-summary').value, FULL.summary);
  await wait(late.journal.save());
  titleIs('mine')(late.env);
});

test('an experience that is gone refuses the save as before', async () => {
  const { env, type, save } = await editing();
  await type('title', 'mine');
  env.answers[DETAIL] = () => answered(404, 'that is gone', 'activity_not_found');
  await save();
  assert.strictEqual(env.posts.length, 0);
  assert.strictEqual(plain(env.q('.exp-error').textContent), NOT_SAVED);
  assert.ok(!stayed(env));
  assert.strictEqual(env.q('#exp-edit-title').value, 'mine');
});

test('a save still being looked into when the view is left is not sent, and that is said', async () => {
  const { env, type, save } = await editing();
  await type('title', 'mine');
  const reply = env.hold(DETAIL);
  await save();
  env.win.SolViews.dispose();
  await env.settle();
  await reply({ experience: experience('standup', FULL) });
  assert.strictEqual(env.posts.length, 0);
  assert.deepStrictEqual(env.notices.map((notice) => notice.title), [env.win.SolWrites.unsettledText('not_sent')]);
});

test('words typed for one experience are never saved to another', async () => {
  const env = await createPage({ list: listOf([experience('standup'), experience('chores')]) });
  const reply = env.hold(recordUrl('standup', 'update'));
  await env.click('[data-exp-card-id="standup"]');
  await edit(env);
  await env.typeInto('#exp-edit-title', 'typed for standup');
  await submit(env, '[data-exp-edit-form]');
  await env.giveUp();
  env.yes = true;
  await env.click('[data-exp-card-id="chores"]');
  await edit(env);
  await env.typeInto('#exp-edit-summary', 'typed for chores');
  const now = experience('standup', { title: 'typed for standup' });
  env.answers[DETAIL] = { experience: now };
  env.hold(env.reads[0]); // the list is slower than all else
  await reply({ experience: now });
  await submit(env, '[data-exp-edit-form]');
  assert.deepStrictEqual(env.posts.map(({ url, body }) => ({ url, body })), [
    { url: recordUrl('standup', 'update'), body: { title: 'typed for standup', expected_revision: 0 } },
    { url: recordUrl('chores', 'update'), body: { summary: 'typed for chores', expected_revision: 0 } },
  ]);
  assert.ok(env.q('[data-exp-card-id="standup"]').textContent.includes('typed for standup'));
});

test('what is typed after a save was pressed stays, and is still to be saved', async () => {
  const env = await createPage();
  const reply = env.hold(recordUrl('standup', 'update'));
  await env.click('[data-exp-card-id="standup"]');
  await edit(env);
  await env.typeInto('#exp-edit-title', 'first');
  await submit(env, '[data-exp-edit-form]');
  await env.typeInto('#exp-edit-summary', 'and more');
  await reply({ experience: experience('standup', { title: 'first', revision: 2 }) });
  assert.strictEqual(env.q('#exp-edit-summary').value, 'and more');
  assert.ok(env.doc.activeElement === env.q('#exp-edit-summary'), 'it keeps the focus');
  await submit(env, '[data-exp-edit-form]');
  assert.deepStrictEqual(env.posts[1].body, { summary: 'and more', expected_revision: 0 });
});

test('an edit counts as on its way only while all of it is', async () => {
  const env = await createPage({ list: listOf([experience('standup', { owner_holds: { title: true } })]) });
  const left = () => { const { unfinished, out } = env.place(); return [unfinished, env.win.SolWrites.standing(out)]; };
  const reply = env.hold(recordUrl('standup', 'update'));
  await env.click('[data-exp-card-id="standup"]');
  await edit(env);
  await env.typeInto('#exp-edit-summary', 'first');
  assert.deepStrictEqual(left(), [true, null], 'it is only typed');
  await submit(env, '[data-exp-edit-form]');
  assert.deepStrictEqual(left(), [true, 'going']);
  await env.typeInto('#exp-edit-summary', 'first and more');
  assert.deepStrictEqual(left(), [true, null], 'that has not gone');
  await env.typeInto('#exp-edit-summary', 'first');
  assert.deepStrictEqual(left(), [true, 'going']);
  await reply(answered(400, 'no'));
  assert.deepStrictEqual(left(), [true, null], 'the journal did not take it');
  env.hold(recordUrl('standup', 'update'));
  await env.click('[data-exp-release-hold="title"]');
  await env.click('[data-exp-release-confirm]');
  assert.strictEqual(env.posts.length, 2);
  assert.deepStrictEqual(left(), [true, null], 'a hold let go takes no words along');
});

test('words typed again after the journal has moved on are not the ones it took', async () => {
  const now = (more) => ({ experience: experience('standup', { owner_holds: { title: true }, ...more }) });
  const env = await createPage({ list: listOf([now().experience]) });
  const reply = env.hold(recordUrl('standup', 'update'));
  await env.click('[data-exp-card-id="standup"]');
  await edit(env);
  await env.typeInto('#exp-edit-summary', 'first');
  await submit(env, '[data-exp-edit-form]');
  await env.typeInto('#exp-edit-summary', 'first and more');
  await reply(now({ summary: 'first', revision: 2 }));
  env.answers[recordUrl('standup', 'update')] = now({ summary: 'written again', revision: 3, owner_holds: {} });
  await env.click('[data-exp-release-hold="title"]');
  await env.click('[data-exp-release-confirm]');
  await env.typeInto('#exp-edit-summary', 'first');
  const { unfinished, out } = env.place();
  assert.deepStrictEqual([unfinished, env.win.SolWrites.standing(out)], [true, null]);
});

test('what is typed after create was pressed goes on as an edit of what was made', async () => {
  const change = CHANGES['a new experience'];
  const env = await createPage();
  const reply = env.hold(CREATE);
  await change.press(env);
  await env.typeInto('[data-create-summary]', 'and more');
  const made = experience('walk', { title: 'typed' });
  env.list = listOf([made]);
  await reply({ experience: made });
  assert.ok(!env.q('[data-exp-create-form]'), 'it is made, so there is nothing to create');
  assert.strictEqual(env.q('#exp-edit-summary').value, 'and more');
  assert.ok(env.doc.activeElement === env.q('#exp-edit-summary'), 'it keeps the focus');
  await submit(env, '[data-exp-edit-form]');
  assert.deepStrictEqual(env.posts.map(({ url }) => url), [CREATE, recordUrl('walk', 'update')]);
  assert.deepStrictEqual(env.posts[1].body, { summary: 'and more', expected_revision: 0 });
});

test('while an experience is being made its day, facet and activities stay as they were sent', async () => {
  const env = await createPage();
  const reply = env.hold(CREATE);
  await CHANGES['a new experience'].press(env);
  const fixed = ['[data-create-day]', '[data-create-facet]', '[data-create-act-idx]'];
  fixed.forEach((part) => assert.ok(env.q(part).disabled, part));
  assert.ok(!env.q('[data-create-title]').disabled && !env.q('[data-create-summary]').disabled);
  await reply(answered(400, 'no'));
  fixed.forEach((part) => assert.ok(!env.q(part).disabled, part));
});

test('an experience saved by the owner while it is written up is still followed', async () => {
  const env = await createPage({ list: listOf([experience('one', { composed_at: '' })]) });
  env.answers[CREATE] = { experience: experience('one', { composed_at: '' }), asked: true };
  env.answers[`/app/activities/api/day/${DAY}/view`] = { items: [{ id: 'a', facet: 'work', title: 'a walk' }] };
  await env.click('[data-exp-new]');
  env.q('[data-create-day]').value = '2026-10-29';
  await env.fire('[data-create-day]', 'change');
  env.q('[data-create-act-idx]').checked = true;
  await env.fire('[data-create-act-idx]', 'change');
  await submit(env, '[data-exp-create-form]');
  assert.strictEqual(env.polls.size, 1);
  await env.click('[data-exp-edit]');
  await env.typeInto('#exp-edit-summary', 'mine');
  const own = experience('one', { composed_at: '', updated_at: 'by the owner', summary: 'mine' });
  env.answers[recordUrl('one', 'update')] = () => { env.list = listOf([own]); return { experience: own }; };
  await submit(env, '[data-exp-edit-form]');
  await env.poll();
  assert.strictEqual(env.polls.size, 1, 'that was the owner\'s save');
  env.list = listOf([experience('one', { composed_at: 'later', updated_at: 'later', summary: 'mine' })]);
  await env.poll();
  assert.strictEqual(env.polls.size, 0, 'now it is written up');
});

test('a form closed after a return looks for the change nobody could tell of', async () => {
  const env = await createPage({ list: listOf([experience('standup')]) });
  await env.click('[data-exp-card-id="standup"]');
  await env.click('[data-exp-edit]');
  await env.typeInto('#exp-edit-title', 'renamed');
  env.hold(recordUrl('standup', 'update'));
  await submit(env, '[data-exp-edit-form]');
  await env.lockAndUnlock();
  assert.ok(unsure(env));
  env.list = listOf([experience('standup', { title: 'renamed', revision: 9 })]);
  await env.returned();
  assert.strictEqual(env.q('#exp-edit-title').value, 'renamed', 'a form in progress stays');
  await env.click('[data-exp-edit-cancel]');
  assert.ok(env.q('.exp-detail-title').textContent.includes('renamed'));
  assert.ok(env.q('[data-exp-card-id="standup"]').textContent.includes('renamed'));
});

test('a change nobody can tell of is looked for on the return', async () => {
  const change = CHANGES.hide;
  const env = await createPage({ list: listOf([experience('standup')]) });
  await env.click('[data-exp-card-id="standup"]');
  env.hold(change.url);
  await change.press(env);
  await env.lockAndUnlock();
  assert.ok(unsure(env));
  env.list = listOf([experience('standup', change.made)]);
  await env.returned();
  change.done(env);
  assert.strictEqual(env.posts.length, 1);
});

test('a moment photo opens in place and closes back to the same experience with or without lock', async () => {
  const image = '/app/transcripts/api/serve_file/20261029/photos/100000_60/photo.jpg';
  const start = experience('standup', {
    moments: [{ ...MOMENT, media_refs: ['photo'] }],
    hydrated: { media: [{ media_ref: 'photo', live: true, image_url: image }] },
  });
  const env = await createPage({ list: listOf([start]) });
  await env.click('[data-exp-card-id="standup"]');
  const before = env.win.location.href;
  for (const enabled of [false, true]) {
    env.win.solDashboardLock = { enabled };
    await env.click('[data-exp-open-photo]');
    const viewer = env.q('#dashboard-lock-photo');
    assert.ok(viewer.open);
    assert.strictEqual(viewer.querySelector('img').src, image);
    await env.click(viewer.querySelector('button'));
    assert.strictEqual(env.q('#dashboard-lock-photo'), null);
    assert.strictEqual(env.win.location.href, before);
  }
});

test('moments that only look alike do not say that new ones were saved', async () => {
  const start = experience('standup', { revision: 1, moments: [MOMENT] });
  const env = await createPage({ list: listOf([start]) });
  env.answers[recordUrl('standup', 'update')] = () => {
    env.list = listOf([{ ...start, revision: 2, title: 'changed elsewhere' }]);
    return answered(500, 'that did not work');
  };
  await env.click('[data-exp-card-id="standup"]');
  await CHANGES['a moment at another time'].press(env);
  assert.ok(unsure(env));
  assert.strictEqual(env.q('[data-moment-start]').value, '10:05');
});

test('a read that was out while a change was answered is not taken for what there is now', async () => {
  const old = experience('standup');
  const env = await createPage({ list: listOf([old]) });
  await env.click('[data-exp-card-id="standup"]');
  const reply = env.hold(DETAIL);
  await env.click('[data-exp-card-id="standup"]');
  await edit(env);
  await env.typeInto('#exp-edit-title', 'new words');
  const now = experience('standup', { title: 'new words' });
  env.answers[recordUrl('standup', 'update')] = { experience: now };
  await submit(env, '[data-exp-edit-form]');
  env.list = listOf([now]);
  env.answers = {};
  await reply({ experience: old });
  titleIs('new words')(env);
});

test('reading an open experience again keeps it without an answer, and says so when the journal can not read it', async () => {
  const env = await createPage();
  await env.click('[data-exp-card-id="standup"]');
  env.offline = true;
  await env.click('[data-exp-card-id="standup"]');
  titleIs('the standup')(env);
  assert.ok(!env.q('.exp-error'));
  env.offline = false;
  env.answers[DETAIL] = () => answered(500, 'that did not work');
  await env.click('[data-exp-card-id="standup"]');
  titleIs('the standup')(env);
  assert.ok(env.q('.exp-error'));
});

test('an experience the journal does not have says so, and one that could not be read offers a reload', async () => {
  const said = [];
  for (const status of [404, 500]) {
    const env = await createPage();
    env.answers[DETAIL] = () => answered(status, 'no');
    await env.click('[data-exp-card-id="standup"]');
    said.push(plain(env.q('.exp-error').textContent));
    assert.ok(env.q('[data-exp-card-id="standup"]'), 'the list is still there');
  }
  assert.ok(said[0].includes("couldn't find this experience") && !said[0].includes('reload'), said[0]);
  assert.ok(said[1].includes('reload'), said[1]);
});

test('a facet change only replaces an excluded story after a successful read', async () => {
  const home = experience('chores', { primary_facet: 'home' });
  for (const wide of [true, false]) {
    const env = await createPage({ wide });
    await env.click('[data-exp-card-id="standup"]');
    const { hash } = env.win.location;
    env.offline = true;
    const choose = () => env.click('.exp-scope-option[data-facet="home"]');
    await choose();
    assert.strictEqual(env.win.location.hash, hash);
    titleIs('the standup')(env);
    env.offline = false;
    env.list = listOf([home]);
    await choose();
    assert.strictEqual(env.win.location.hash, '');
    if (wide) titleIs('the chores')(env);
    else assert.strictEqual(env.q('.exp-detail-title'), null);
    await env.click('[data-exp-card-id="chores"]');
    await env.click('.exp-scope-option[data-facet=""]');
    titleIs('the chores')(env);
    assert.ok(env.win.location.hash.endsWith('/chores'));
  }
});

test('an empty facet stays empty even when the previous story answers late', async () => {
  const env = await createPage({ wide: true });
  const reply = env.hold(env.reads.find((url) => url.includes('/experience/standup?')));
  await env.click('[data-exp-card-id="standup"]');
  env.list = listOf([]);
  await env.click('.exp-scope-option[data-facet="home"]');
  await reply({ experience: experience('standup') });
  assert.strictEqual(env.win.location.hash, '');
  assert.strictEqual(env.q('.exp-detail-title'), null);
  assert.strictEqual(env.q('[data-exp-edit]'), null);
});

test('staying with an edit keeps the facet too', async () => {
  const env = await createPage({ wide: true });
  await edit(env);
  await env.typeInto('#exp-edit-title', 'still writing');
  await env.click('.exp-scope-option[data-facet="home"]');
  assert.strictEqual(lossesAsked(env), 1);
  assert.strictEqual(env.q('#exp-edit-title').value, 'still writing');
  assert.strictEqual(env.win.location.search, '');
});

test('the facet picker lets the keyboard explore, dismiss or choose once', async () => {
  for (const choose of ['Enter', ' ']) {
    const env = await createPage();
    const btn = env.q('[data-exp-scope-btn]');
    const press = async (key) => {
      env.doc.activeElement.dispatchEvent({ type: 'keydown', key, bubbles: true, preventDefault() {} });
      await env.settle();
    };
    for (const dismiss of ['Escape', 'Tab', choose]) {
      await env.click(btn);
      await press('ArrowDown');
      assert.strictEqual(env.doc.activeElement.getAttribute('data-facet'), 'work');
      await press('ArrowUp');
      await press('ArrowUp');
      assert.strictEqual(env.doc.activeElement.getAttribute('data-facet'), 'home');
      assert.strictEqual(env.win.location.search, '');
      await press(dismiss);
      assert.strictEqual(btn.getAttribute('aria-expanded'), 'false');
      if (dismiss === 'Escape') assert.strictEqual(env.doc.activeElement, btn);
    }
    assert.strictEqual(env.win.location.search, '?facet=home');
    assert.strictEqual(env.reads.filter((url) => url.includes('facet=home')).length, 1);
  }
});

test('two like activities from two devices are told apart wherever they are listed', async () => {
  const part = (id) => ({ ref: { day: DAY, stream: '', id }, facet: 'work', stream: '', title: 'a walk', started_at: '2026-10-29T10:00:00', ended_at: '2026-10-29T10:10:00' });
  const activities = [part('a'), part('b')];
  const exp = experience('standup', { activities: activities.map((act) => act.ref), hydrated: { activities }, activity_sources: { 0: 'desk', 1: 'phone' } });
  const env = await createPage({
    list: listOf([exp]),
    sharing: social({ [SHARES]: { shares: [{ ...SHARED, tier: 'full' }] }, [previewAt('full')]: { preview: { title: exp.title, moments: [], activities } } }),
  });
  const sources = { desk: 'Office computer', phone: 'Phone' };
  env.win.JournalFormat.hasStreamLabel = (key) => key in sources;
  env.win.JournalFormat.stream = (key) => sources[key];
  const named = (selector) => {
    const rows = env.doc.querySelectorAll(selector).map((row) => plain(row.textContent));
    assert.deepStrictEqual(rows.map((row) => Object.values(sources).filter((name) => row.includes(name))), [['Office computer'], ['Phone']], selector);
  };
  await env.click('[data-exp-card-id="standup"]');
  named('.exp-prov-top');
  await env.click('[data-share-change]');
  named('.exp-share-act-head');
  await env.click('[data-share-cancel]');
  await env.click('[data-exp-open-activities]');
  named('.exp-act-row-says');
  assert.strictEqual(env.doc.querySelectorAll('[data-exp-remove-act]').length, 2);
});

test('a source found from recordings labels both the activity and the moment without changing the link', async () => {
  const href = '/app/transcripts/20261029#100000_600';
  const act = {
    ref: { id: 'walk', day: DAY, stream: '' }, facet: 'work', title: 'a walk',
    segment_evidence: [{ segment: '100000_600', stream: '', transcript_url: href }],
  };
  const exp = experience('standup', { activities: [act.ref], hydrated: { activities: [act] }, activity_sources: { 0: 'desk' } });
  const env = await createPage({ list: listOf([exp]) });
  env.win.JournalFormat.hasStreamLabel = (key) => key === 'desk';
  env.win.JournalFormat.stream = () => 'Office computer';
  await env.click('[data-exp-card-id="standup"]');
  assert.ok(env.q('.exp-prov-top').textContent.includes('Office computer'));
  await env.click('[data-exp-seg-toggle]');
  assert.ok(env.q('.exp-ev-row').textContent.includes('Office computer'));
  assert.strictEqual(env.q('.exp-ev-row a').getAttribute('href'), href);
});

test('canceling creation after a facet change returns to a matching story', async () => {
  const env = await createPage({ wide: true });
  await env.click('[data-exp-card-id="standup"]');
  await env.click('[data-exp-new]');
  await env.typeInto('[data-create-title]', 'new idea');
  env.list = listOf([experience('chores', { primary_facet: 'home' })]);
  await env.click('.exp-scope-option[data-facet="home"]');
  assert.strictEqual(env.q('[data-create-title]').value, 'new idea');
  assert.strictEqual(env.win.location.hash, '');
  const reply = env.hold(`/app/activities/api/day/${DAY}/experience/chores?facet=home`);
  await env.click('[data-exp-create-cancel]');
  titleIs('the chores')(env);
  assert.strictEqual(env.q('[data-exp-card-id="chores"]').getAttribute('aria-pressed'), 'true');
  await reply({ experience: env.list.experiences[0] });
});

test('all facets leaves behind a story from a muted facet', async () => {
  const list = listOf([experience('standup')]);
  list.facets[0].muted = true;
  const env = await createPage({ wide: true, url: '/app/experiences/?facet=work', list });
  await env.click('[data-exp-card-id="standup"]');
  env.list = listOf([experience('chores', { primary_facet: 'home' })], { facets: list.facets });
  await env.click('.exp-scope-option[data-facet=""]');
  titleIs('the chores')(env);
  assert.strictEqual(env.win.location.hash, '');
});

test('a newly muted facet cannot take an edit away without asking', async () => {
  const env = await createPage({ wide: true, url: '/app/experiences/?facet=work' });
  await edit(env);
  await env.typeInto('#exp-edit-title', 'still writing');
  env.list = listOf([]);
  env.list.facets[0].muted = true;
  await env.click('.exp-scope-option[data-facet=""]');
  assert.strictEqual(lossesAsked(env), 1);
  assert.strictEqual(env.q('#exp-edit-title').value, 'still writing');
  assert.strictEqual(env.win.location.search, '?facet=work');
  env.yes = true;
  await env.click('.exp-scope-option[data-facet=""]');
  assert.strictEqual(env.q('#exp-edit-title'), null);
  assert.strictEqual(env.win.location.search, '');
});

test('a creation that finishes after another facet opens returns to its own facet', async () => {
  const env = await createPage({ wide: true });
  const reply = env.hold(CREATE);
  const create = CHANGES['a new experience'];
  await create.press(env);
  env.list = listOf([experience('chores', { primary_facet: 'home' })]);
  await env.click('.exp-scope-option[data-facet="home"]');
  assert.strictEqual(env.win.location.search, '?facet=home');
  env.list = listOf([create.answer.experience]);
  await reply(create.answer);
  assert.strictEqual(env.win.location.search, '?facet=work');
  assert.ok(env.win.location.hash.endsWith('/work/walk'));
  assert.deepStrictEqual(env.cards(), ['walk']);
  create.done(env);
  create.done(await createPage({ wide: true, url: env.win.location.href, list: env.list }));
});

test('a newer choice stays with its list when a pending filter would exclude it', async () => {
  const env = await createPage({ list: listOf([experience('standup'), experience('chores')]) });
  await env.click('[data-exp-card-id="standup"]');
  const reply = env.hold(env.reads[0].replace('?', '?facet=home&'));
  await env.click('.exp-scope-option[data-facet="home"]');
  await env.click('[data-exp-card-id="chores"]');
  const { hash } = env.win.location;
  assert.ok(hash.endsWith('chores'));
  await reply(listOf([experience('dinner', { primary_facet: 'home' })]));
  titleIs('the chores')(env);
  assert.deepStrictEqual(env.cards(), ['standup', 'chores']);
  assert.strictEqual(env.win.location.search, '');
  assert.strictEqual(env.win.location.hash, hash);
});

test('an experience being written up is followed past no answer, and never takes the page from another', async () => {
  const env = await createPage({ list: listOf([experience('one'), experience('two')]) });
  env.answers['/app/activities/api/day/20261029/view'] = { items: [{ id: 'a', facet: 'work', title: 'a walk' }] };
  env.answers['/app/activities/api/experiences/create'] = { experience: experience('one'), asked: true };
  await env.click('[data-exp-new]');
  env.q('[data-create-day]').value = '2026-10-29';
  env.q('[data-create-day]').dispatchEvent({ type: 'change', bubbles: true });
  await env.settle();
  const row = env.q('[data-create-act-idx]');
  row.checked = true;
  row.dispatchEvent({ type: 'change', bubbles: true });
  env.q('[data-exp-create-form]').dispatchEvent({ type: 'submit', bubbles: true, preventDefault() {} });
  await env.settle();
  assert.strictEqual(env.posts.length, 1);
  assert.strictEqual(env.polls.size, 1);

  env.offline = true;
  for (let i = 0; i < 20; i += 1) await env.poll();
  env.offline = false;
  assert.strictEqual(env.polls.size, 1, 'reads with no answer do not use up the wait');

  await env.click('[data-exp-card-id="two"]');
  const hash = env.win.location.hash;
  await env.poll();
  assert.strictEqual(env.q('.exp-card--selected').getAttribute('data-exp-card-id'), 'two');
  assert.strictEqual(env.win.location.hash, hash);
  env.list = listOf([experience('one', { composed_at: 'later', title: 'written up' }), experience('two')]);
  await env.poll();
  assert.strictEqual(env.polls.size, 0, 'it is done');
  assert.ok(env.q('[data-exp-card-id="one"]').textContent.includes('written up'));
  assert.strictEqual(env.q('.exp-card--selected').getAttribute('data-exp-card-id'), 'two');
});

// Sharing: what a change says when the journal made it without saying so, and
// that nothing reaches someone else twice on a guess.
const SOCIAL = '/app/experiences/api/social';
const SHARES = `${SOCIAL}/experience/${DAY}/standup/shares?facet=work`;
const shareUrl = (id) => `${SOCIAL}/experience/${DAY}/standup/shares/${id}?facet=work`;
const LINKS = `${SOCIAL}/links`;
const RECEIVED = `${SOCIAL}/received?limit=30`;
const STATUS = `${SOCIAL}/status`;
const BEN = { handle: 'ben.example', name: 'Benvolio', can_share: true };
const JULIET = { handle: 'juliet.example', name: 'Juliet', can_share: true };
const FRIEND = { id: 'l1', kind: 'person', name: 'Benvolio', handle: 'ben.example', role: 'authority', members: [BEN] };
const OTHER = { ...FRIEND, id: 'l2', name: 'Juliet', handle: 'juliet.example', members: [JULIET] };
const GROUP = { id: 'g1', kind: 'group', name: 'Choir', role: 'authority', members: [BEN] };
const SHARED = { link_id: 'l1', tier: 'moments', mask: { people: [], places: [], moments: [], media: [], activities: [] }, state: 'up_to_date' };
const RECORD = { id: 'r1', link_id: 'l1', by: { name: 'Benvolio' }, title: 'a walk' };
const previewAt = (tier) => `/app/activities/api/day/${DAY}/experience/standup/share-preview?facet=work&tier=${tier}`;
const social = (overrides = {}) => ({
  [previewAt('overview')]: { preview: { title: 'the standup' } },
  [previewAt('moments')]: { preview: { title: 'the standup', moments: [] } },
  [STATUS]: { signed_in: true, handle: 'me.example' },
  [LINKS]: { links: [FRIEND] },
  [RECEIVED]: { items: [RECORD], access_lost: [] },
  [SHARES]: { shares: [] },
  ...overrides,
});
const openLink = async (env, id) => { if (!env.q('[data-share-link-end]')) await env.click(`[data-share-link="${id}"]`); };

// As above. `at` is the tab a change is made on, and `refusal` what the journal
// says before it changes anything. `doubtful` is said by one it may have made.
const SHARING = {
  share: {
    sent: `PUT ${shareUrl('l1')}`,
    at: 'yours',
    press: async (env) => {
      if (!env.q('[data-share-send]')) {
        await env.click('[data-share-open]');
        await env.fire('[data-share-pick]', 'change');
      }
      await env.click('[data-share-send]');
    },
    answer: { share: SHARED },
    made: { [SHARES]: { shares: [SHARED] } },
    done: (env) => {
      assert.ok(!env.q('[data-share-send]'), 'the sheet has closed');
      assert.ok(env.q('[data-share-unshare]'));
    },
    stays: (env) => assert.ok(env.q('[data-share-send]'), 'the sheet is still there'),
    refusal: 400,
    asks: true,
  },
  'other parts of what is shared': {
    sent: `PUT ${shareUrl('l1')}`,
    at: 'yours',
    start: { [SHARES]: { shares: [SHARED] } },
    press: async (env) => {
      if (!env.q('[data-share-send]')) {
        await env.click('[data-share-change]');
        env.q('[data-share-tier][value="overview"]').checked = true;
        await env.fire('[data-share-tier][value="overview"]', 'change');
      }
      await env.click('[data-share-send]');
    },
    answer: { share: { ...SHARED, tier: 'overview' } },
    made: { [SHARES]: { shares: [{ ...SHARED, tier: 'overview' }] } },
    done: (env) => assert.ok(!env.q('[data-share-send]')),
    stays: (env) => assert.ok(env.q('[data-share-send]')),
    refusal: 404,
    doubtful: [400, 409],
    asks: true,
  },
  unshare: {
    sent: `DELETE ${shareUrl('l1')}`,
    at: 'yours',
    start: { [SHARES]: { shares: [SHARED] } },
    press: async (env) => {
      if (!env.q('[data-share-confirm]')) await env.click('[data-share-unshare]');
      await env.click('[data-share-confirm]');
    },
    made: { [SHARES]: { shares: [] } },
    done: (env) => assert.ok(!env.q('[data-share-unshare]')),
    stays: (env) => assert.ok(env.q('[data-share-unshare]')),
    refusal: 409,
    doubtful: [400, 404],
    unusable: SHARES,
  },
  'a new link': {
    sent: `POST ${LINKS}/person`,
    at: 'people',
    start: { [LINKS]: { links: [] } },
    press: async (env) => {
      if (!env.q('[data-share-person-form]')) await env.click('[data-share-flow="person"]');
      await env.typeInto('#exp-share-handle', 'ben.example');
      await submit(env, '[data-share-person-form]');
    },
    answer: { link: FRIEND },
    made: { [LINKS]: { links: [FRIEND] } },
    done: (env) => assert.ok(env.q('[data-share-link="l1"]')),
    stays: (env) => assert.strictEqual(env.q('#exp-share-handle').value, 'ben.example'),
    refusal: 404,
    asks: true,
  },
  'a new group': {
    sent: `POST ${LINKS}/group`,
    at: 'people',
    start: { [LINKS]: { links: [] } },
    press: async (env) => {
      if (!env.q('[data-share-group-form]')) await env.click('[data-share-flow="group"]');
      await env.typeInto('#exp-share-gname', 'Choir');
      await submit(env, '[data-share-group-form]');
    },
    answer: { link: { ...GROUP, members: [] } },
    made: { [LINKS]: { links: [{ ...GROUP, members: [] }] } },
    done: (env) => assert.ok(env.q('[data-share-link="g1"]')),
    stays: (env) => assert.strictEqual(env.q('#exp-share-gname').value, 'Choir'),
    refusal: 400,
    asks: true,
  },
  'someone new in a group': {
    sent: `POST ${LINKS}/g1/members`,
    at: 'people',
    start: { [LINKS]: { links: [GROUP] } },
    press: async (env) => {
      await openLink(env, 'g1');
      await env.typeInto('#exp-share-member-add', 'juliet.example');
      await submit(env, '[data-share-member-form]');
    },
    answer: { link: { ...GROUP, members: [BEN, JULIET] } },
    made: { [LINKS]: { links: [{ ...GROUP, members: [BEN, JULIET] }] } },
    done: async (env) => {
      await openLink(env, 'g1');
      assert.ok(env.q('[data-share-member-remove="juliet.example"]'));
    },
    stays: (env) => assert.strictEqual(env.q('#exp-share-member-add').value, 'juliet.example'),
    refusal: 404,
    asks: true,
  },
  'someone taken out of a group': {
    sent: `DELETE ${LINKS}/g1/members/ben.example`,
    at: 'people',
    start: { [LINKS]: { links: [GROUP] } },
    press: async (env) => {
      await openLink(env, 'g1');
      if (!env.q('[data-share-confirm]')) await env.click('[data-share-member-remove]');
      await env.click('[data-share-confirm]');
    },
    answer: { link: { ...GROUP, members: [] } },
    made: { [LINKS]: { links: [{ ...GROUP, members: [] }] } },
    done: async (env) => {
      await openLink(env, 'g1');
      assert.ok(!env.q('[data-share-member-remove]'));
    },
    stays: (env) => assert.ok(env.q('[data-share-member-remove]')),
    refusal: 409,
    doubtful: [404],
    asks: true,
  },
  'ending a link': {
    sent: `DELETE ${LINKS}/l1`,
    at: 'people',
    press: async (env) => { await openLink(env, 'l1'); await env.click('[data-share-link-end]'); },
    made: { [LINKS]: { links: [] } },
    done: (env) => assert.ok(!env.q('[data-share-link="l1"]')),
    stays: (env) => assert.ok(env.q('[data-share-link-end]')),
    refusal: 409,
    doubtful: [404],
    unusable: LINKS,
    asks: true,
  },
  'leaving a group': {
    sent: `POST ${LINKS}/g1/leave`,
    at: 'people',
    start: { [LINKS]: { links: [{ ...GROUP, role: 'writer' }] } },
    press: async (env) => { await openLink(env, 'g1'); await env.click('[data-share-link-end]'); },
    made: { [LINKS]: { links: [] } },
    done: (env) => assert.ok(!env.q('[data-share-link="g1"]')),
    stays: (env) => assert.ok(env.q('[data-share-link-end]')),
    refusal: 409,
    doubtful: [404],
    unusable: LINKS,
    asks: true,
  },
  'joining someone': {
    sent: `POST ${LINKS}/join`,
    at: 'people',
    start: { [LINKS]: { links: [] } },
    // No read says which invite a link came from.
    unproven: true,
    press: async (env) => {
      if (!env.q('[data-share-join-go]')) {
        await env.click('[data-share-flow="join"]');
        await env.typeInto('#exp-share-join-ref', 'ben.example');
        await submit(env, '[data-share-join-form]');
      }
      await env.click('[data-share-join-go]');
    },
    answer: { link: FRIEND },
    made: { [LINKS]: { links: [FRIEND] } },
    done: (env) => assert.ok(env.q('[data-share-link="l1"]')),
    stays: (env) => assert.ok(env.q('[data-share-join-go]')),
    refusal: 404,
    asks: true,
  },
  'signing in': {
    sent: `POST ${SOCIAL}/signin/finish`,
    at: 'people',
    start: {
      [STATUS]: { signed_in: false },
      [`${SOCIAL}/signin`]: { attempt_id: 'one', authorize_url: 'https://host.example/authorize' },
      [`${SOCIAL}/signin/status/one`]: { state: 'waiting' },
    },
    press: async (env) => {
      if (!env.q('[data-share-signin-paste]')) await submit(env, '[data-share-signin-form]');
      await env.typeInto('[data-share-signin-paste-input]', 'https://journal.example/back?code=1');
      await submit(env, '[data-share-signin-paste]');
    },
    answer: { status: { signed_in: true, handle: 'me.example' } },
    made: { [STATUS]: { signed_in: true, handle: 'me.example' } },
    done: (env) => assert.ok(env.q('[data-share-signout]')),
    stays: (env) => assert.ok(env.q('[data-share-signin-paste-input]').value),
    refusal: 410,
    doubtful: [409],
    asks: true,
  },
  'signing out': {
    sent: `POST ${SOCIAL}/signout`,
    at: 'people',
    press: (env) => env.click('[data-share-signout]'),
    made: { [STATUS]: { signed_in: false } },
    done: (env) => assert.ok(!env.q('[data-share-signout]')),
    stays: (env) => assert.ok(env.q('[data-share-signout]')),
    asks: true,
  },
  'hiding what was shared': {
    sent: `POST ${SOCIAL}/received/r1/hide`,
    at: 'received',
    press: async (env) => {
      if (!env.q('[data-share-recv-hide]')) await env.click('[data-share-recv]');
      await env.click('[data-share-recv-hide]');
    },
    made: { [RECEIVED]: { items: [], access_lost: [] } },
    done: (env) => assert.ok(!env.q('[data-share-recv]')),
    stays: (env) => assert.ok(env.q('[data-share-recv-hide]')),
    refusal: 404,
    unusable: RECEIVED,
  },
};
// A photo's description is written by the journal: it is shown before it goes.
const PHOTOS = [
  { media_ref: 'p1', live: true, image_url: '/p1.jpg', caption: 'Rosaline at the gate' },
  { media_ref: 'p2', live: true, image_url: '/p2.jpg', caption: 'two cups' },
  { media_ref: 'p3', live: true, image_url: '/p3.jpg', caption: '' },
];
const PICTURED = experience('standup', {
  moments: [{ id: 'm1', summary: 'by the gate', media_refs: PHOTOS.map((m) => m.media_ref) }],
  hydrated: { people: [{ entity_id: 'rosaline', name: 'Rosaline Capulet' }], media: PHOTOS },
});
const PREVIEW = previewAt('moments');
const RECORD_FOR = `POST ${SOCIAL}/experience/${DAY}/standup/record?facet=work&link=l1`;
const pictured = async (answers = {}, media = PHOTOS) => {
  const { title, summary, moments } = PICTURED;
  const env = await createPage({
    list: listOf([PICTURED]),
    sharing: social({ [PREVIEW]: { preview: { title, summary, moments, media, people: ['Rosaline Capulet'] } }, ...answers }),
  });
  await env.click('[data-exp-card-id="standup"]');
  await env.click('[data-share-open]');
  await env.fire('[data-share-pick]', 'change');
  return env;
};
const maskBox = (env, group, value) => env.q(`[data-share-mask="${group}"][value="${value}"]`);
const setKept = async (env, group, value, kept) => {
  maskBox(env, group, value).checked = kept;
  await env.fire(maskBox(env, group, value), 'change');
};
const copyOf = (env, id, args) => plain(env.win.JournalI18n.render(`journal.window.facets.experiences.${id}`, args));

test('sharing: a person and a project with the same name have independent choices', async () => {
  const mixed = { ...PICTURED, locations: ["Friar's Coffee"], hydrated: { ...PICTURED.hydrated,
    about: [{ entity_id: 'book', type: 'Project', name: 'Rosaline Capulet' },
      { entity_id: 'obsidian', type: 'Project', name: 'obsidian' },
      { entity_id: 'tool', type: 'Tool', name: 'Cedar Press' }] } };
  const env = await createPage({
    list: listOf([mixed]),
    sharing: social({ [PREVIEW]: { preview: { title: mixed.title, moments: [], media: PHOTOS, locations: mixed.locations } },
      [`PUT ${shareUrl('l1')}`]: { share: SHARED } }),
  });
  const placeFirst = (text) => assert.ok(text.includes("Friar's Coffee") && text.indexOf("Friar's Coffee") < text.indexOf('Cedar Press'), text);
  placeFirst(plain(env.q('[data-exp-card-id="standup"]').textContent));
  await env.click('[data-exp-card-id="standup"]');
  await env.click('[data-share-open]');
  await env.fire('[data-share-pick]', 'change');
  const book = maskBox(env, 'people', 'book');
  assert.ok(book.closest('label').textContent.includes(env.win.JournalFormat.entityType('Project')));
  assert.ok(book.closest('.exp-share-group').textContent.includes(copyOf(env, 'sheet.group.about')));
  assert.ok(!maskBox(env, 'people', 'obsidian'), 'one that is never sent is no choice');
  await setKept(env, 'people', 'book', false);
  assert.ok(maskBox(env, 'people', 'rosaline').checked);
  const preview = env.q('.exp-share-rcard').textContent;
  assert.ok(preview.includes('Rosaline Capulet') && preview.includes('Cedar Press'));
  placeFirst(plain(preview));
  await env.click('[data-share-send]');
  assert.deepStrictEqual(sentShare(env).names, { rosaline: ['Person', 'Rosaline Capulet', false], tool: ['Tool', 'Cedar Press', false] });
  assert.deepStrictEqual(sentShare(env).mask.people, ['book']);
});

// The person's type is as an older journal wrote it, and one subject has only its id.
const PERSON = { entity_id: 'rosaline', type: 'person', name: 'Rosaline Capulet' };
const SUBJECTS = [{ entity_id: 'shop', type: 'Place', name: 'The Workshop' }, { entity_id: 'press', type: 'Tool', name: 'Cedar Press' }];
const NAMELESS = { entity_id: 'obsidian', type: 'Project', name: 'obsidian' };
const withSubjects = (share) => openShared({
  ...PICTURED, summary: 'Rosaline by the gate, with the new Cedar Press', locations: ["Friar's Coffee"],
  hydrated: { people: [PERSON], about: [...SUBJECTS, NAMELESS], media: [] },
}, share);

test('sharing: only a person is looked for by a first name', async () => {
  const env = await withSubjects();
  const said = (id) => plain(maskBox(env, 'people', id).closest('label').querySelector('.exp-share-warn')?.textContent || '');
  for (const id of ['rosaline', 'shop', 'press']) await setKept(env, 'people', id, false);
  assert.ok(said('rosaline').includes(copyOf(env, 'where.summary')), 'by the first name alone');
  assert.strictEqual(said('shop'), '', 'The is no name');
  assert.ok(said('press').includes('Cedar Press'), 'one that is there in full is said in full');
});

test('sharing: what waits is people, then places, then all it is about under one heading', async () => {
  const env = await withSubjects({ pending: { people: [SUBJECTS[0], PERSON, NAMELESS, SUBJECTS[1]], places: ["Friar's Coffee"] } });
  const row = plain(env.q('[data-share-review-state]').parentElement.textContent);
  assert.ok(row.includes(copyOf(env, 'scope.people', [quantity(env, 1), ['count', '1']])));
  const box = env.q('[data-share-review-group]');
  assert.deepStrictEqual(box.querySelectorAll('[data-share-mask]').map((one) => plain(one.getAttribute('value'))), ['rosaline', "Friar's Coffee", 'shop', 'press']);
  const heading = copyOf(env, 'sheet.group.about');
  const headings = box.querySelectorAll('.exp-share-inc-h').map((one) => plain(one.textContent));
  assert.strictEqual(headings.filter((one) => one === heading).length, 1);
  const words = plain(box.textContent);
  assert.ok(words.indexOf("Friar's Coffee") < words.lastIndexOf(heading) && words.lastIndexOf(heading) < words.indexOf('The Workshop'));
  env.answers[`PUT ${shareUrl('l1')}`] = { share: SHARED };
  for (const id of ['rosaline', 'shop', 'press']) await setKept(env, 'people', id, true);
  await env.click('[data-share-send]');
  assert.deepStrictEqual(Object.keys(sentShare(env).names).sort(), ['press', 'rosaline', 'shop']);
});

test('sharing: a changed share stops a linked preview or save until a new review', async () => {
  const put = `PUT ${shareUrl('l1')}`;
  const older = { ...SHARED, share_version: 'first' };
  const newer = { ...SHARED, share_version: 'second', mask: { ...SHARED.mask, media: ['p2'] } };
  for (const [preview, status] of [[true, 412], [false, 412], [true, 428], [false, 428]]) {
    const env = await pictured({ [SHARES]: { shares: [older] } });
    await env.click('[data-share-close]');
    await env.click('[data-share-change]');
    // The same choice elsewhere must not turn a refusal into success by readback.
    env.answers[SHARES] = { shares: [newer] };
    env.answers[preview ? RECORD_FOR : put] = () => answered(status, 'changed');
    await setKept(env, 'media', 'p2', false);
    if (preview) {
      env.q('[data-share-record]').open = true;
      await env.fire('[data-share-record]', 'toggle');
    } else {
      await env.click('[data-share-send]');
    }
    assert.strictEqual(env.posts.at(-1).body.share_version, 'first');
    assert.ok(env.q('[data-share-dialog] [role="alert"]'));
    assert.ok(!env.q('[data-share-send]') && !env.q('.exp-share-preview'));
    await env.click('[data-share-cancel]');
    await env.click('[data-share-change]');
    assert.ok(!maskBox(env, 'media', 'p2').checked);
    assert.strictEqual(env.posts.length, 1);
    env.answers[put] = { share: newer };
    await env.click('[data-share-send]');
    assert.strictEqual(sentShare(env).share_version, 'second');
    assert.strictEqual(env.posts.length, 2);
  }
});

test('sharing: an edit cannot create a share after removal or a failed read', async () => {
  for (const answer of [{ shares: [] }, () => answered(503, 'offline')]) {
    const env = await pictured({ [SHARES]: { shares: [SHARED] } });
    await env.click('[data-share-close]');
    env.answers[SHARES] = answer;
    await env.click('[data-share-change]');
    await env.clock.advance(20000);
    assert.ok(env.q('[data-share-dialog] [role="alert"]'));
    assert.ok(!env.q('[data-share-send]'));
    await env.click('[data-share-cancel]');
    assert.strictEqual(env.posts.length, 0);
  }
});

test('sharing: the version read on return cannot take the place of the one reviewed', async () => {
  const env = await pictured({ [SHARES]: { shares: [{ ...SHARED, share_version: 'before' }] } });
  await env.click('[data-share-close]');
  await env.click('[data-share-change]');
  env.answers[SHARES] = { shares: [{ ...SHARED, share_version: 'after' }] };
  await env.returned();
  assert.ok(env.q('[data-share-dialog] [role="alert"]'));
  assert.ok(!env.q('[data-share-send]') && !env.q('.exp-share-preview'));
  assert.strictEqual(env.posts.length, 0);
});

test('sharing: a removal in progress can be tried again and has to finish before a new Share', async () => {
  const removing = { ...SHARED, removing: true, share_version: 'removing', state: 'signin',
    mask: { ...SHARED.mask, media: ['p2'] } };
  const env = await pictured({ [SHARES]: { shares: [SHARED] } });
  await env.click('[data-share-close]');
  env.answers[SHARES] = { shares: [removing] };
  await env.click('[data-share-change]');
  assert.ok(!env.q('[data-share-send]'));
  await env.click('[data-share-cancel]');
  assert.ok(!env.q('[data-share-change]') && !env.q('[data-share-review]'));
  assert.ok(env.q('[data-share-unshare]') && env.q('[data-share-goto-signin]'));
  await env.click('[data-share-open]');
  assert.ok(env.q('[data-share-pick]').disabled);
  await env.click('[data-share-cancel]');
  assert.strictEqual(env.posts.length, 0);
  env.answers[SHARES] = { shares: [] };
  await env.returned();
  await env.click('[data-share-open]');
  await setKept(env, 'media', 'p1', false);
  await env.fire('[data-share-pick]', 'change');
  assert.ok(!maskBox(env, 'media', 'p1').checked);
  assert.strictEqual(env.posts.length, 0);
  env.answers[`PUT ${shareUrl('l1')}`] = { share: SHARED };
  await env.click('[data-share-send]');
  assert.strictEqual(sentShare(env).share_version, 'new');
  assert.deepStrictEqual(sentShare(env).mask.media, ['p1']);
});

test('sharing: who has it is read again after a change to it, and stays on the page meanwhile', async () => {
  const start = experience('standup', { revision: 1, owner_holds: { title: true } });
  const update = recordUrl('standup', 'update');
  // Each makes its change, and gives the step after which the rows are to be read again.
  const changes = {
    'an edit': async (env, make) => {
      env.answers[update] = () => ({ experience: make({ title: 'new words' }) });
      await edit(env);
      await env.typeInto('#exp-edit-title', 'new words');
      return () => submit(env, '[data-exp-edit-form]');
    },
    'hiding it': async (env, make) => {
      env.answers[recordUrl('standup', 'mute')] = () => ({ experience: make({ hidden: true }) });
      return () => env.click('[data-exp-hide]');
    },
    'the end of a new story': async (env, make) => {
      env.answers[update] = () => ({ experience: make({ owner_holds: {} }), asked: true });
      await edit(env);
      await env.click('[data-exp-release-hold="title"]');
      await env.click('[data-exp-release-confirm]');
      await env.click('[data-exp-edit-cancel]');
      make({ revision: 3, owner_holds: {}, composed_at: 'later', updated_at: 'later', title: 'written again' });
      return () => env.poll();
    },
  };
  for (const [name, change] of Object.entries(changes)) {
    const env = await createPage({ list: listOf([start]), sharing: social({ [SHARES]: { shares: [SHARED] } }) });
    await env.click('[data-exp-card-id="standup"]');
    const asked = () => env.reads.filter((url) => url === SHARES).length;
    const step = await change(env, (made) => {
      const exp = { ...start, revision: 2, updated_at: 'two', ...made };
      env.list = listOf([exp]);
      return exp;
    });
    const before = asked();
    const reply = env.hold(SHARES);
    await step();
    assert.strictEqual(asked(), before + 1, `${name}: read once more`);
    const read = env.q('[data-exp-detail]');
    assert.ok(read.querySelector('[data-share-unshare]'), `${name}: what was there stays`);
    await reply({ shares: [{ ...SHARED, state: 'signin' }] });
    assert.ok(read.querySelector('[data-share-goto-signin]'), `${name}: and then what there is now`);
  }
});

test('sharing: once a link ends, nothing from that person is still listed as shared with the owner', async () => {
  const listed = (env) => Boolean(env.q('[data-share-recv]'));
  for (const looking of [false, true]) {
    const env = await createPage({ sharing: social() });
    await env.click('[data-share-tab="received"]');
    assert.ok(listed(env));
    await env.click('[data-share-tab="people"]');
    await openLink(env, 'l1');
    const reply = env.hold(`DELETE ${LINKS}/l1`);
    await env.click('[data-share-link-end]');
    if (looking) await env.click('[data-share-tab="received"]');
    env.answers[LINKS] = { links: [] };
    env.answers[RECEIVED] = { items: [], access_lost: [] };
    await reply({});
    if (!looking) await env.click('[data-share-tab="received"]');
    assert.ok(!listed(env));
    assert.ok(!plain(env.q('#exp-share-panel').textContent).includes(copyOf(env, 'loading')), 'the page is done');
  }
});

test('sharing: signing out lets go of what was known of who has it', async () => {
  const env = await createPage({ sharing: social({ [SHARES]: { shares: [SHARED] }, [`POST ${SOCIAL}/signout`]: {} }) });
  await env.click('[data-exp-card-id="standup"]');
  assert.ok(!env.q('[data-share-goto-signin]'));
  await env.click('[data-share-tab="people"]');
  env.answers[SHARES] = { shares: [{ ...SHARED, state: 'signin' }] };
  await env.click('[data-share-signout]');
  await env.click('[data-share-tab="yours"]');
  assert.ok(env.q('[data-share-goto-signin]'));
});

test('sharing: a hidden experience can only be unshared, and still says when its copy is not taken back yet', async () => {
  const pending = { title: 'the standup' };
  for (const state of ['up_to_date', 'updating', 'waiting', 'signin']) {
    const env = await createPage({
      list: listOf([experience('standup', { hidden: true })]),
      sharing: social({ [SHARES]: { shares: [{ ...SHARED, state, pending }] } }),
    });
    await env.click('[data-exp-card-id="standup"]');
    assert.ok(env.q('[data-share-unshare]'), state);
    for (const offer of ['[data-share-change]', '[data-share-review]', '[data-share-open]']) assert.ok(!env.q(offer), `${state}: ${offer}`);
    const said = plain(env.q('.exp-share-shared').textContent);
    if (state !== 'updating' && state !== 'up_to_date') assert.ok(said.includes(copyOf(env, `shared.state.${state}.body`)), state);
    assert.strictEqual(Boolean(env.q('[data-share-goto-signin]')), state === 'signin');
  }
});

test('sharing: a late refusal of a collapsed preview belongs to the previous person', async () => {
  const env = await pictured({ [LINKS]: { links: [FRIEND, OTHER] } });
  const reply = env.hold(RECORD_FOR);
  for (const open of [true, false]) {
    env.q('[data-share-record]').open = open;
    await env.fire('[data-share-record]', 'toggle');
  }
  await env.fire('[data-share-pick][value="l2"]', 'change');
  await setKept(env, 'media', 'p1', false);
  await reply(answered(412, 'old'));
  assert.ok(env.q('[data-share-pick][value="l2"]').checked);
  assert.ok(!maskBox(env, 'media', 'p1').checked);
  assert.ok(env.q('[data-share-send]'));
  assert.strictEqual(env.posts.length, 1);
});

// An experience shared with one person, whose share still leaves out things the experience
// has lost since. The journal's own check of what is sent reads the same file.
const ANOTHER = JSON.parse(fs.readFileSync(path.join(crateDir, 'tests/fixtures/share_with_another_person.json'), 'utf8'));
const TIERS = ['overview', 'moments', 'full'];
// Its sheet, open on that share.
const openShared = async (exp, share = {}) => {
  const { title, summary, locations, moments, hydrated } = exp;
  const parts = [{ title, summary, locations }, { moments, media: hydrated.media }, { activities: hydrated.activities }];
  const env = await createPage({
    list: listOf([exp]),
    sharing: social({
      [LINKS]: { links: [FRIEND, OTHER] },
      [SHARES]: { shares: [{ ...SHARED, share_version: 'first', ...share }] },
      ...Object.fromEntries(TIERS.map((tier, n) => [previewAt(tier), { preview: Object.assign({}, ...parts.slice(0, n + 1)) }])),
      [`PUT ${shareUrl('l2')}`]: { share: { ...SHARED, link_id: 'l2' } },
    }),
  });
  await env.click('[data-exp-card-id="standup"]');
  await env.click('[data-share-change]');
  return env;
};
const goOnTo = (env, link) => env.fire(`[data-share-pick][value="${link}"]`, 'change');
const showAt = (env, tier) => env.fire(`[data-share-tier][value="${tier}"]`, 'change');
const inOrder = (mask) => Object.fromEntries(Object.entries(mask).map(([kind, out]) => [kind, out.map((one) => JSON.stringify(one)).sort()]));

test('sharing: the next person is sent the same leave-outs, without those the experience no longer has', async () => {
  const { experience: exp, posted, gone } = ANOTHER;
  const mask = Object.fromEntries(Object.keys(gone).map((kind) => [kind, [...posted[kind], ...gone[kind]]]));
  for (const tier of TIERS) {
    const env = await openShared(exp, { tier, mask });
    await goOnTo(env, 'l2');
    await env.click('[data-share-send]');
    assert.strictEqual(env.posts.at(-1).url, shareUrl('l2'));
    assert.deepStrictEqual(inOrder(sentShare(env).mask), inOrder(posted), tier);
  }
});

test('sharing: what was just left out, or waits for a look, does not go to the next person at any level of detail', async () => {
  const exp = ANOTHER.experience;
  const [walk, clinic] = exp.hydrated.activities;
  const pending = {
    activities: [clinic], moments: [exp.moments[1]], media: [{ media_ref: 'p2', alt: 'two cups' }],
    people: [exp.hydrated.people[1]], places: ['the orchard'],
  };
  for (const [chosen, sent] of TIERS.flatMap((one, n) => TIERS.slice(n).map((other) => [one, other]))) {
    const env = await openShared(exp, { tier: 'full', revision: exp.revision, pending });
    await setKept(env, 'media', 'p1', false);
    await setKept(env, 'people', 'rosaline', false);
    await setKept(env, 'activities', `${DAY}|work|room|walk`, false);
    await showAt(env, chosen);
    await goOnTo(env, 'l2');
    await showAt(env, sent);
    await env.click('[data-share-send]');
    const { mask, names, photo_text: photos, headings } = sentShare(env);
    assert.deepStrictEqual(inOrder(mask), inOrder({
      people: ['benvolio', 'rosaline'], places: ['the orchard'], moments: ['m2'], media: ['p1', 'p2'],
      activities: [walk.ref, clinic.ref], activity_text: [], segment_text: [],
    }), `${chosen}, then ${sent}`);
    assert.deepStrictEqual([names, photos, headings], [{}, {}, []]);
  }
});

test('sharing: a photo that was left out stays out for the next person when it could not be read for a while', async () => {
  const exp = ANOTHER.experience;
  for (const tier of TIERS) {
    const env = await openShared(exp, { tier, mask: ANOTHER.posted });
    // It could be read again by the time the preview was.
    TIERS.map((one) => env.answers[previewAt(one)].preview).filter((one) => one.media).forEach((one) => {
      one.media = one.media.map((m) => ({ ...m, live: true, image_url: `/${m.media_ref}.jpg` }));
    });
    await goOnTo(env, 'l2');
    await showAt(env, 'moments');
    await env.click('[data-share-send]');
    assert.deepStrictEqual([...sentShare(env).mask.media].sort(), ['p2', 'p3'], tier);
    assert.deepStrictEqual(Object.keys(sentShare(env).photo_text), ['p1'], tier);
  }
});

test('sharing: a photo stays out for the next person when the moment it is in goes after all', async () => {
  const env = await openShared(ANOTHER.experience);
  await setKept(env, 'media', 'p2', false);
  await setKept(env, 'moments', 'm1', false);
  assert.ok(!maskBox(env, 'media', 'p2'), 'it has no box meanwhile');
  await goOnTo(env, 'l2');
  await setKept(env, 'moments', 'm1', true);
  assert.ok(!maskBox(env, 'media', 'p2').checked);
  await env.click('[data-share-send]');
  assert.deepStrictEqual(sentShare(env).mask.media, ['p2']);
  assert.deepStrictEqual(Object.keys(sentShare(env).photo_text), ['p1']);
});

test('sharing: another choice during a save cannot approve a row that just went missing', async () => {
  const part = (id, title) => ({ ref: { day: DAY, stream: 'room', id }, title });
  const walk = part('a', 'the walk');
  const clinic = part('b', 'the clinic');
  const exp = { ...PICTURED, hydrated: { ...PICTURED.hydrated, activities: [walk, clinic] } };
  const share = { ...SHARED, tier: 'full', share_version: 'first' };
  const env = await createPage({
    list: listOf([exp]),
    sharing: social({
      [SHARES]: { shares: [share] },
      [previewAt('full')]: { preview: { title: exp.title, moments: exp.moments, activities: [walk, clinic] } },
    }),
  });
  await env.click('[data-exp-card-id="standup"]');
  await env.click('[data-share-change]');
  const reply = env.hold(`PUT ${shareUrl('l1')}`);
  await env.click('[data-share-send]');
  await setKept(env, 'media', 'p2', false);
  const saved = { ...share, share_version: 'second', unfound: [clinic.ref] };
  await reply({ share: saved });
  assert.ok(!env.q('[data-share-send]'));
  await env.click('[data-share-cancel]');
  env.answers[SHARES] = { shares: [saved] };
  await env.click('[data-share-change]');
  const boxes = env.doc.querySelectorAll('[data-share-mask="activities"]');
  assert.deepStrictEqual(boxes.map((b) => b.checked).sort(), [false, true]);
  assert.ok(!env.q('.exp-share-preview').textContent.includes(clinic.title));
});

test('sharing: more choices during a save follow the version the journal just returned', async () => {
  const env = await pictured();
  const put = `PUT ${shareUrl('l1')}`;
  const saved = { share: { ...SHARED, share_version: 'just-made' } };
  const late = env.hold(RECORD_FOR);
  env.q('[data-share-record]').open = true;
  await env.fire('[data-share-record]', 'toggle');
  const records = () => env.posts.filter(({ method }) => method === 'POST');
  assert.strictEqual(records().length, 1);
  const reply = env.hold(put);
  await env.click('[data-share-send]');
  assert.strictEqual(sentShare(env).share_version, 'new');
  await setKept(env, 'media', 'p2', false);
  assert.strictEqual(records().length, 1);
  env.answers[RECORD_FOR] = { record: { title: 'fresh' } };
  await reply(saved);
  assert.strictEqual(records().length, 2);
  assert.strictEqual(records()[1].body.share_version, 'just-made');
  assert.deepStrictEqual(records()[1].body.mask.media, ['p2']);
  await late(answered(412, 'old'));
  assert.ok(env.q('[data-share-record] pre'));
  env.answers[put] = saved;
  await env.click('[data-share-send]');
  assert.strictEqual(sentShare(env).share_version, 'just-made');
  assert.deepStrictEqual(sentShare(env).mask.media, ['p2']);
});

test('sharing, photos: each description is shown where the photo is chosen and where it is previewed', async () => {
  const env = await pictured();
  for (const { media_ref: ref, caption } of PHOTOS.slice(0, 2)) {
    assert.ok(maskBox(env, 'media', ref).closest('label').textContent.includes(caption));
    assert.ok(env.q('.exp-share-rcard').textContent.includes(caption));
  }
  await setKept(env, 'media', 'p2', false);
  assert.ok(maskBox(env, 'media', 'p2').closest('label').textContent.includes('two cups'), 'it can still be read, to put it back');
  assert.ok(!env.q('.exp-share-rcard').textContent.includes('two cups'));
});

test('sharing, photos: a description is sent as it was shown, and only with a photo that goes', async () => {
  // The journal has written another since the view was read.
  const env = await pictured({ [`PUT ${shareUrl('l1')}`]: { share: SHARED } }, [{ ...PHOTOS[0], caption: 'Rosaline by the wall' }, ...PHOTOS.slice(1)]);
  assert.ok(maskBox(env, 'media', 'p1').closest('label').textContent.includes('Rosaline by the wall'));
  await setKept(env, 'media', 'p2', false);
  await env.click('[data-share-send]');
  const sent = env.posts.find(({ method }) => method === 'PUT').body;
  assert.deepStrictEqual(sent.photo_text, { p1: 'Rosaline by the wall', p3: '' });
});

test('sharing, photos: someone left out but named in a description is said, until that photo is left out too', async () => {
  const env = await pictured();
  const noteFor = () => maskBox(env, 'people', 'rosaline').closest('label').querySelector('.exp-share-warn');
  const advises = (id) => plain(noteFor().textContent).includes(copyOf(env, id));
  assert.ok(!noteFor());
  await setKept(env, 'people', 'rosaline', false);
  assert.ok(advises('sheet.named.fix.photo'));
  assert.ok(!advises('sheet.named.fix.words'), 'editing the experience would not change it');
  await setKept(env, 'media', 'p1', false);
  assert.ok(!noteFor());
});

test('sharing, photos: one in a moment that waits for review can be read and left out once the moment goes', async () => {
  const waits = { ...SHARED, revision: 2, pending: { moments: PICTURED.moments } };
  const env = await pictured({ [SHARES]: { shares: [waits] }, [`PUT ${shareUrl('l1')}`]: { share: SHARED } });
  await env.click('[data-share-close]');
  await env.click('[data-share-change]');
  assert.ok(!maskBox(env, 'media', 'p1'));
  await setKept(env, 'moments', 'm1', true);
  assert.ok(maskBox(env, 'media', 'p1').closest('label').textContent.includes('Rosaline at the gate'));
  await setKept(env, 'media', 'p2', false);
  await env.click('[data-share-send]');
  const sent = env.posts.find(({ method }) => method === 'PUT').body;
  assert.deepStrictEqual(sent.photo_text, { p1: 'Rosaline at the gate', p3: '' });
});

const sentShare = (env) => env.posts.filter(({ method }) => method === 'PUT').pop().body;

test('sharing: what is sent says how much of the experience was shown', async () => {
  // Its first number is 0, which the journal leaves out of what it says.
  for (const [shown, expected] of [[undefined, 0], [3, 3]]) {
    const { revision, ...first } = PICTURED;
    const env = await createPage({
      list: listOf([shown === undefined ? first : { ...first, revision: shown }]),
      sharing: social({ [PREVIEW]: { preview: { title: PICTURED.title, moments: [] } }, [`PUT ${shareUrl('l1')}`]: { share: SHARED } }),
    });
    await env.click('[data-exp-card-id="standup"]');
    await env.click('[data-share-open]');
    await env.fire('[data-share-pick]', 'change');
    await env.click('[data-share-send]');
    assert.strictEqual(sentShare(env).reviewed_revision, expected);
  }
});

test('sharing: a change says no more was shown than both the experience and its share had', async () => {
  // The experience is read again too. Without an answer, what the page had counts.
  for (const [page, now, share, expected] of [[2, 4, 4, 4], [2, null, 4, 2], [4, 4, 2, 2]]) {
    const env = await createPage({
      list: listOf([{ ...PICTURED, revision: page }]),
      sharing: social({
        [SHARES]: { shares: [{ ...SHARED, revision: share }] },
        [PREVIEW]: { preview: { title: PICTURED.title, moments: [] } },
        [`PUT ${shareUrl('l1')}`]: { share: SHARED },
      }),
    });
    await env.click('[data-exp-card-id="standup"]');
    // The journal writes it again while it is open.
    if (now) env.answers[DETAIL] = { experience: { ...PICTURED, revision: now, moments: [{ ...PICTURED.moments[0], summary: 'by the wall' }] } };
    await env.click('[data-share-change]');
    assert.ok(maskBox(env, 'moments', 'm1').closest('label').textContent.includes(now ? 'by the wall' : 'by the gate'));
    await env.click('[data-share-send]');
    assert.strictEqual(sentShare(env).reviewed_revision, expected);
  }
});

test('sharing: a new heading is shown before it goes, and its activity stays in', async () => {
  const clinic = { ref: { day: DAY, stream: 'room', id: 'b' }, title: 'met Tybalt at the clinic', started_at: '2026-10-29T10:00:00', ended_at: '2026-10-29T10:30:00' };
  const share = { ...SHARED, revision: 1, tier: 'full', pending: { headings: [clinic] } };
  const env = await createPage({
    list: listOf([{ ...PICTURED, revision: 1, hydrated: { ...PICTURED.hydrated, activities: [clinic] } }]),
    sharing: social({
      [SHARES]: { shares: [share] },
      [previewAt('full')]: { preview: { title: PICTURED.title, moments: [], activities: [clinic] } },
      [`PUT ${shareUrl('l1')}`]: { share: SHARED },
    }),
  });
  await env.click('[data-exp-card-id="standup"]');
  assert.ok(env.q('.exp-share-shared').textContent.includes(copyOf(env, 'review.headings', [quantity(env, 1), ['count', '1']])));
  await env.click('[data-share-change]');
  const box = plain(env.q('[data-share-review-group]').textContent);
  assert.ok(box.includes('met Tybalt at the clinic'));
  assert.ok(box.includes(copyOf(env, 'sheet.review.headings', [['name', 'Benvolio']])));
  assert.ok(!box.includes(copyOf(env, 'sheet.review.help', [['name', 'Benvolio']])));
  await env.click('[data-share-send]');
  assert.deepStrictEqual(sentShare(env).mask.activities, []);
  assert.deepStrictEqual(sentShare(env).headings, [{ ref: clinic.ref, title: clinic.title }]);
});

test('sharing: an activity that waits is listed with the heading it would go with', async () => {
  const clinic = { ref: { day: DAY, stream: 'room', id: 'b' }, title: 'the clinic', started_at: '2026-10-29T10:00:00', ended_at: '2026-10-29T10:30:00' };
  const env = await createPage({
    list: listOf([{ ...PICTURED, revision: 2, hydrated: { ...PICTURED.hydrated, activities: [clinic] } }]),
    sharing: social({
      [SHARES]: { shares: [{ ...SHARED, revision: 2, tier: 'full', pending: { activities: [clinic] } }] },
      [previewAt('full')]: { preview: { title: PICTURED.title, moments: [], activities: [{ ...clinic, title: 'met Tybalt at the clinic' }] } },
    }),
  });
  await env.click('[data-exp-card-id="standup"]');
  await env.click('[data-share-change]');
  assert.ok(env.q('[data-share-review-group]').textContent.includes('met Tybalt at the clinic'));
});

test('sharing: what waits is counted, listed and left unchecked, whether it is new or back again', async () => {
  const waiting = (id, title, hour) => ({ ref: { day: DAY, stream: 'room', id }, title, started_at: `2026-10-29T${hour}:00:00`, ended_at: `2026-10-29T${hour}:30:00` });
  // One was hidden while it was shared and is back, the other is new. The journal says only that they wait.
  const [back, added] = [waiting('b', 'the clinic', '10'), waiting('c', 'a walk home', '18')];
  const box = (env, one) => env.q('[data-share-form]').querySelectorAll(`[data-share-mask="activities"][value="${DAY}|work|room|${one.ref.id}"]`);
  for (const [activities, words] of [[[back], {}], [[back, added], {}], [[back, added], { title: 'an evening out' }]]) {
    const env = await createPage({
      list: listOf([{ ...PICTURED, revision: 2, hydrated: { ...PICTURED.hydrated, activities } }]),
      sharing: social({
        [SHARES]: { shares: [{ ...SHARED, revision: 2, tier: 'full', pending: { activities, ...words } }] },
        [previewAt('full')]: { preview: { title: PICTURED.title, moments: [], activities: [] } },
        [`PUT ${shareUrl('l1')}`]: { share: SHARED },
      }),
    });
    await env.click('[data-exp-card-id="standup"]');
    const parts = [copyOf(env, 'review.activities', [quantity(env, activities.length), ['count', String(activities.length)]])];
    if (words.title) parts.push(copyOf(env, 'review.title'));
    const listed = new Intl.ListFormat(env.win.JournalI18n.formatLocale, { type: 'conjunction' }).format(parts);
    const row = plain(env.q('[data-share-review-state]').parentElement.textContent);
    assert.ok(row.includes(copyOf(env, 'shared.state.review.body', [['parts', listed], ['name', env.answers[LINKS].links[0].name]])), listed);

    await env.click('[data-share-change]');
    for (const one of activities) {
      const boxes = box(env, one);
      assert.strictEqual(boxes.length, 1, `${one.title} is offered once`);
      assert.ok(env.q('[data-share-review-group]').contains(boxes[0]) && !boxes[0].checked, `${one.title} waits unchecked`);
    }
    if (activities.includes(added)) await setKept(env, 'activities', `${DAY}|work|room|c`, true);
    await env.click('[data-share-send]');
    assert.deepStrictEqual(sentShare(env).mask.activities, [back.ref], 'what is not checked is sent as left out');
  }
});

test('sharing: an activity whose heading is only its description is previewed with its times', async () => {
  const clinic = { ref: { day: DAY, stream: 'room', id: 'b' }, title: 'met Tybalt', description: 'met Tybalt', started_at: '2026-10-29T10:00:00', ended_at: '2026-10-29T10:30:00' };
  const env = await createPage({
    list: listOf([{ ...PICTURED, revision: 1, hydrated: { ...PICTURED.hydrated, activities: [clinic] } }]),
    sharing: social({
      [SHARES]: { shares: [{ ...SHARED, revision: 1, tier: 'full' }] },
      [previewAt('full')]: { preview: { title: PICTURED.title, moments: [], activities: [clinic] } },
      [`PUT ${shareUrl('l1')}`]: { share: SHARED },
    }),
  });
  await env.click('[data-exp-card-id="standup"]');
  await env.click('[data-share-change]');
  assert.ok(!env.q('.exp-share-rcard-acts').textContent.includes('Tybalt'));
  await env.click('[data-share-act-toggle]');
  assert.ok(!env.q('.exp-share-act-goes').textContent.includes('Tybalt'));
  const heading = copyOf(env, 'sheet.act.goes.heading', [['title', '']]).split('"')[0];
  assert.ok(!env.q('.exp-share-act-goes').textContent.includes(heading), 'no empty heading is listed');
  assert.ok(env.q('.exp-share-stays').textContent.includes('met Tybalt'));
  await env.click('[data-share-send]');
  assert.deepStrictEqual(sentShare(env).headings, []);
});

test('sharing: an activity waiting in either read starts unchecked, including after a refusal', async () => {
  const part = (id, title) => ({ ref: { day: DAY, stream: 'room', id }, title });
  const walk = part('a', 'the walk');
  const clinic = part('b', 'the clinic');
  const share = { ...SHARED, tier: 'full', share_version: 'first' };
  const put = `PUT ${shareUrl('l1')}`;
  for (const first of ['detail', 'shares']) {
    for (const foundIn of ['detail', 'shares', 'neither', 'both']) {
      const listed = foundIn === 'detail' || foundIn === 'both';
      const waiting = foundIn === 'shares' || foundIn === 'both';
      const exp = { ...PICTURED, hydrated: { ...PICTURED.hydrated, activities: [walk, listed ? clinic : { ref: clinic.ref, missing: true }] } };
      const now = { ...share, ...(waiting ? { pending: { activities: [clinic] } } : { unfound: [clinic.ref] }) };
      const env = await createPage({
        list: listOf([exp]),
        sharing: social({
          [SHARES]: { shares: [share] },
          [previewAt('full')]: { preview: { title: exp.title, moments: exp.moments, activities: [walk, clinic] } },
          [put]: () => answered(412, 'changed'),
        }),
      });
      await env.click('[data-exp-card-id="standup"]');
      const open = async () => {
        const reply = { detail: env.hold(DETAIL), shares: env.hold(SHARES) };
        await env.click('[data-share-change]');
        const data = { detail: { experience: exp }, shares: { shares: [now] } };
        for (const key of [first, first === 'shares' ? 'detail' : 'shares']) await reply[key](data[key]);
        const boxes = env.doc.querySelectorAll('[data-share-mask="activities"]');
        assert.deepStrictEqual(boxes.map((b) => b.checked).sort(), listed || waiting ? [false, true] : [true]);
        assert.ok(!env.q('.exp-share-preview').textContent.includes(clinic.title));
      };
      await open();
      await env.click('[data-share-send]');
      assert.ok(!env.q('[data-share-send]'));
      await env.click('[data-share-cancel]');
      await open();
      env.answers[put] = { share: now };
      await env.click('[data-share-send]');
      const { listed: refs, mask, headings } = sentShare(env);
      assert.deepStrictEqual(refs, listed || waiting ? [walk.ref, clinic.ref] : [walk.ref]);
      assert.deepStrictEqual(mask.activities, listed || waiting ? [clinic.ref] : []);
      assert.deepStrictEqual(headings.map((a) => a.title), [walk.title]);
    }
  }
});

test('sharing: an activity that can be read again after the sheet opened is not said to go', async () => {
  const part = (id, title) => ({ ref: { day: DAY, stream: 'room', id }, title, started_at: '2026-10-29T10:00:00', ended_at: '2026-10-29T10:30:00' });
  const parts = [part('a', 'the walk'), part('b', 'the clinic'), part('c', 'the call')];
  for (const pending of [null, { activities: [parts[2]] }]) {
    const env = await createPage({
      list: listOf([{ ...PICTURED, revision: 1, hydrated: { ...PICTURED.hydrated, activities: [parts[0], { ...parts[1], missing: true }] } }]),
      sharing: social({
        [SHARES]: { shares: [{ ...SHARED, revision: 1, tier: 'full', pending }] },
        [previewAt('full')]: { preview: { title: PICTURED.title, moments: [], activities: parts } },
        [`PUT ${shareUrl('l1')}`]: { share: SHARED },
      }),
    });
    await env.click('[data-exp-card-id="standup"]');
    await env.click('[data-share-change]');
    const shown = pending ? [parts[0], parts[2]] : [parts[0]];
    const sheet = plain(env.q('[data-share-dialog]').textContent);
    assert.deepStrictEqual(parts.filter((a) => sheet.includes(a.title)), shown);
    await env.click('[data-share-send]');
    const { listed, headings, mask } = sentShare(env);
    assert.deepStrictEqual(listed, shown.map((a) => a.ref));
    // One that waits doesn't go until it is checked.
    assert.deepStrictEqual(headings, [{ ref: parts[0].ref, title: 'the walk' }]);
    assert.deepStrictEqual(mask.activities, pending ? [parts[2].ref] : []);
  }
});

test('sharing: the heading shown for each activity that goes is sent, and only when activities go', async () => {
  const part = (id, title) => ({ ref: { day: DAY, stream: 'room', id }, title, started_at: '2026-10-29T10:00:00', ended_at: '2026-10-29T10:30:00' });
  const parts = [part('a', 'the walk'), part('b', 'the clinic')];
  for (const [tier, expected] of [['full', [{ ref: parts[0].ref, title: 'the walk home' }]], ['moments', []]]) {
    const env = await createPage({
      list: listOf([{ ...PICTURED, revision: 1, hydrated: { ...PICTURED.hydrated, activities: parts } }]),
      sharing: social({
        [SHARES]: { shares: [{ ...SHARED, revision: 1, tier, mask: { ...SHARED.mask, activities: [parts[1].ref] } }] },
        [previewAt(tier)]: { preview: { title: PICTURED.title, moments: [], activities: [{ ...parts[0], title: 'the walk home' }, parts[1]] } },
        [`PUT ${shareUrl('l1')}`]: { share: SHARED },
      }),
    });
    await env.click('[data-exp-card-id="standup"]');
    await env.click('[data-share-change]');
    if (tier === 'full') assert.strictEqual(env.q('.exp-share-act-title').textContent, 'the walk home');
    await env.click('[data-share-send]');
    assert.deepStrictEqual(sentShare(env).headings, expected);
  }
});

test('sharing: a sheet closed while it was being read puts nothing in the next one', async () => {
  const open = { ...SHARED, revision: 1 };
  const partial = { ...SHARED, link_id: 'l2', revision: 1, mask: { ...SHARED.mask, moments: ['m1'] } };
  const env = await pictured({
    [LINKS]: { links: [FRIEND, OTHER] },
    [SHARES]: { shares: [open, partial] },
    [`PUT ${shareUrl('l2')}`]: { share: partial },
  });
  await env.click('[data-share-close]');
  const held = [];
  env.answers[DETAIL] = () => new Promise((answer) => held.push(() => answer({ experience: { ...PICTURED, revision: 1 } })));
  await env.click('[data-share-change="l1"]');
  await env.click('[data-share-close]');
  await env.click('[data-share-change="l2"]');
  assert.strictEqual(held.length, 2);
  for (const answer of held) {
    answer();
    await env.settle();
  }
  assert.ok(!maskBox(env, 'moments', 'm1').checked);
  await env.click('[data-share-send]');
  assert.deepStrictEqual(sentShare(env).mask.moments, ['m1']);
});

test('sharing: an activity a share leaves out stays out when the page does not have it', async () => {
  const out = { day: DAY, stream: 'room', id: 'gone' };
  const mask = { ...SHARED.mask, activities: [out] };
  const env = await pictured({ [SHARES]: { shares: [{ ...SHARED, tier: 'full', mask }] }, [previewAt('full')]: { preview: { title: PICTURED.title, moments: [] } }, [`PUT ${shareUrl('l1')}`]: { share: SHARED } });
  await env.click('[data-share-close]');
  await env.click('[data-share-change]');
  await env.click('[data-share-send]');
  assert.deepStrictEqual(sentShare(env).mask.activities, [out]);
});

test('sharing: the sheet reads its share again, so what was written since it was last read waits unchecked', async () => {
  const env = await pictured({ [SHARES]: { shares: [{ ...SHARED, revision: 1 }] }, [`PUT ${shareUrl('l1')}`]: { share: SHARED } });
  await env.click('[data-share-close]');
  env.answers[SHARES] = { shares: [{ ...SHARED, revision: 2, pending: { moments: PICTURED.moments } }] };
  await env.click('[data-share-change]');
  assert.ok(env.q('[data-share-review-group] [data-share-mask="moments"][value="m1"]'));
  assert.ok(!maskBox(env, 'moments', 'm1').checked);
  await env.click('[data-share-send]');
  assert.deepStrictEqual(sentShare(env).mask.moments, ['m1']);
});

test('sharing: new people, places and words wait to be looked at, and are said before they go', async () => {
  const pending = {
    activities: [], moments: [], media: [],
    people: [{ entity_id: 'rosaline', name: 'Rosaline Capulet' }],
    places: ['orchard'],
    title: 'an evening out',
    summary: 'over the wall and back',
  };
  const env = await createPage({
    list: listOf([{ ...PICTURED, revision: 2, locations: ['gate', 'orchard'] }]),
    sharing: social({
      [SHARES]: { shares: [{ ...SHARED, revision: 2, pending }] },
      [PREVIEW]: { preview: { title: pending.title, summary: pending.summary, moments: [] } },
      [`PUT ${shareUrl('l1')}`]: { share: SHARED },
    }),
  });
  await env.click('[data-exp-card-id="standup"]');
  const waits = env.q('[data-share-review-state]').parentElement.textContent;
  for (const id of ['review.title', 'review.summary']) assert.ok(plain(waits).includes(copyOf(env, id)), id);

  await env.click('[data-share-change]');
  const group = env.q('[data-share-review-group]');
  for (const [part, value] of [['people', 'rosaline'], ['places', 'orchard']]) {
    const boxes = env.q('[data-share-form]').querySelectorAll(`[data-share-mask="${part}"][value="${value}"]`);
    assert.strictEqual(boxes.length, 1, `${value} is offered once`);
    assert.ok(group.contains(boxes[0]) && !boxes[0].checked);
  }
  assert.ok(maskBox(env, 'places', 'gate').checked);
  const { name } = env.answers[LINKS].links[0];
  const says = (id) => plain(env.q('[data-share-review-group]').textContent).includes(copyOf(env, id, [['name', name]]));
  assert.ok(says('sheet.review.help') && says('sheet.review.words'));
  for (const words of [pending.title, pending.summary]) assert.ok(group.textContent.includes(words), words);

  await setKept(env, 'places', 'orchard', true);
  await env.click('[data-share-send]');
  const { mask, reviewed_revision: revision } = sentShare(env);
  assert.deepStrictEqual([mask.people, mask.places, revision], [['rosaline'], [], 2]);
});

test('sharing: new words alone say they go, with nothing to check, and that they may have gone already', async () => {
  const pending = { activities: [], moments: [], media: [], people: [], places: [], title: 'an evening out', summary: null };
  const open = async (more) => {
    const env = await createPage({ sharing: social({ [SHARES]: { shares: [{ ...SHARED, revision: 0, pending: { ...pending, ...more } }] } }) });
    await env.click('[data-exp-card-id="standup"]');
    return env;
  };
  for (const gone of [false, true]) {
    const env = await open({ may_have_gone: gone });
    const args = [['name', env.answers[LINKS].links[0].name]];
    const row = plain(env.q('[data-share-review-state]').parentElement.textContent);
    const [none, more] = ['', '.more'].map((end) => copyOf(env, `shared.state.review.body${end}`, [['parts', copyOf(env, 'review.title')], ...args]));
    assert.deepStrictEqual([row.includes(copyOf(env, 'shared.state.review.sent', args)), row.includes(more), row.includes(none)], [gone, gone, !gone]);
    await env.click('[data-share-change]');
    const group = plain(env.q('[data-share-review-group]').textContent);
    assert.ok(group.includes(copyOf(env, 'sheet.review.words', args)));
    assert.ok(!group.includes(copyOf(env, 'sheet.review.help', args)));
  }
});

// What waits after a delete: the title, people and places that were there before it.
const LEFT = { after_delete: true, title: PICTURED.title, people: [{ entity_id: 'rosaline', name: 'Rosaline Capulet' }], places: ['gate'] };
const LEFT_PARTS = [['scope.people', 1], ['scope.places', 1], ['review.title', 0]];
const CLINIC = { ref: { day: DAY, stream: 'room', id: 'b' }, title: 'the clinic', started_at: '2026-10-29T10:00:00', ended_at: '2026-10-29T10:30:00' };
const saysWho = (env, id, more = []) => copyOf(env, id, [...more, ['name', 'Benvolio']]);
const partsOf = (env, parts) => {
  const said = parts.map(([id, n]) => copyOf(env, id, n ? [quantity(env, n), ['count', String(n)]] : []));
  return ['parts', new Intl.ListFormat(env.win.JournalI18n.formatLocale, { type: 'conjunction' }).format(said)];
};
const groupText = (env, of) => plain(env.q(`[data-share-review-group="${of}"]`)?.textContent || '');
const footText = (env) => plain(env.q('.exp-share-sheet-foot').textContent);
// The experience, open and shared with one person. The journal takes a save, and nothing
// waits after it.
const oneShare = async (share) => {
  let stored = share;
  const { title, moments } = PICTURED;
  const env = await createPage({
    list: listOf([{ ...PICTURED, revision: 2, locations: ['gate'] }]),
    sharing: social({
      [SHARES]: () => ({ shares: [stored] }),
      [PREVIEW]: { preview: { title, moments } },
      [`PUT ${shareUrl('l1')}`]: () => {
        const { tier, mask } = env.posts.at(-1).body;
        stored = { ...SHARED, revision: 2, tier, mask };
        return { share: stored };
      },
    }),
  });
  await env.click('[data-exp-card-id="standup"]');
  return env;
};

test('sharing: what a delete made wait is told apart from what is new, in the row and in the sheet', async () => {
  const news = { activities: [CLINIC] };
  const cases = {
    'after a delete': [LEFT, [], LEFT_PARTS],
    'the title alone': [{ after_delete: true, title: PICTURED.title }, [], [['review.title', 0]]],
    'with something new': [{ ...LEFT, ...news }, [['review.activities', 1]], LEFT_PARTS],
    'with something new that may have gone': [{ ...LEFT, ...news, may_have_gone: true }, [['review.activities', 1]], LEFT_PARTS],
    'the journal says no more': [{ ...LEFT, ...news, after_delete: undefined }, [['review.activities', 1], ...LEFT_PARTS], []],
    'all three are left out already': [{ ...news, after_delete: true, title: null, people: [], places: [] }, [['review.activities', 1]], []],
  };
  for (const [name, [pending, fresh, left]] of Object.entries(cases)) {
    for (const opener of ['[data-share-review]', '[data-share-change]']) {
      const env = await oneShare({ ...SHARED, revision: 2, pending });
      const gone = Boolean(pending.may_have_gone);
      const row = plain(env.q('[data-share-review-state]').parentElement.textContent);
      const body = `shared.state.review.body${gone ? '.more' : ''}`;
      if (fresh.length) assert.ok(row.includes(saysWho(env, body, [partsOf(env, fresh)])), `${name}: ${row}`);
      const said = env.q('.exp-share-shared').querySelectorAll('.exp-share-srow-body').length;
      assert.strictEqual(said, Number(fresh.length > 0) + Number(left.length > 0) + Number(gone), name);
      if (left.length) assert.ok(row.includes(saysWho(env, 'shared.state.review.deleted', [partsOf(env, left)])), `${name}: ${row}`);
      assert.strictEqual(Boolean(env.q('[data-share-deleted]')), left.length > 0, name);

      await env.click(opener);
      const [fromNow, before] = ['new', 'deleted'].map((of) => groupText(env, of));
      const title = pending.title && fresh.length + left.length ? (left.length ? before : fromNow) : '';
      if (pending.title) assert.ok(title.includes(PICTURED.title), name);
      assert.strictEqual(fromNow.includes(CLINIC.title), fresh.length > 0, name);
      // How the title is kept from going stands with it, and that it goes, beside the save.
      const cut = left.length > 0;
      const reason = [copyOf(env, 'sheet.deleted.heading'), copyOf(env, 'sheet.deleted.why'), saysWho(env, 'sheet.deleted.title')];
      for (const one of reason) assert.strictEqual(before.includes(one), cut, `${name}: ${one}`);
      const boxes = cut && Boolean(pending.people || pending.places);
      assert.strictEqual(before.includes(saysWho(env, 'sheet.review.help')), boxes, name);
      assert.strictEqual(footText(env).includes(copyOf(env, 'sheet.scope.deleted')), cut, name);
      assert.strictEqual(fromNow.includes(saysWho(env, 'sheet.review.words')), !cut && Boolean(pending.title), name);
      const told = plain(env.q('[data-share-form]').textContent).split(saysWho(env, 'shared.state.review.sent')).length - 1;
      assert.strictEqual(told, Number(gone), name);
      for (const [part, one] of [['people', 'rosaline'], ['places', 'gate']]) {
        if (!(pending[part] || []).length) continue;
        assert.ok(!maskBox(env, part, one).checked, `${name}: ${one}`);
        assert.strictEqual(maskBox(env, part, one).closest('[data-share-review-group]').getAttribute('data-share-review-group'), cut ? 'deleted' : 'new', name);
      }
    }
  }
});

test('sharing: after a delete, a save with nothing touched sends the title and nothing else that waits', async () => {
  for (const [opener, kept] of [['[data-share-review]', false], ['[data-share-change]', false], ['[data-share-review]', true]]) {
    const env = await oneShare({ ...SHARED, revision: 2, pending: LEFT });
    await env.click(opener);
    if (kept) await setKept(env, 'places', 'gate', true);
    // It is said where the save is, also while a phone shows only what it would look like.
    await env.click('[data-share-pane="preview"]');
    assert.ok(footText(env).includes(copyOf(env, 'sheet.scope.deleted')));
    assert.ok(env.q('.exp-share-rcard').textContent.includes(PICTURED.title));
    await env.click('[data-share-send]');
    const { mask, reviewed_revision: revision } = sentShare(env);
    assert.deepStrictEqual([mask.people, mask.places, revision], [['rosaline'], kept ? [] : ['gate'], 2]);
    assert.strictEqual(env.q('[data-share-dialog]') || env.q('[data-share-deleted]'), null);
  }
  // Closed without saving, nothing is sent and it still waits.
  const env = await oneShare({ ...SHARED, revision: 2, pending: LEFT });
  await env.click('[data-share-review]');
  await env.click('[data-share-cancel]');
  assert.ok(!env.posts.some(({ method }) => method === 'PUT') && env.q('[data-share-deleted]'));
});

test('sharing: after a delete, the row says what they get only once the journal could send it', async () => {
  for (const [state, unsent] of [['up_to_date', false], ['updating', false], ['waiting', true], ['signin', true]]) {
    const env = await oneShare({ ...SHARED, revision: 2, pending: LEFT, state });
    const id = `shared.state.review.deleted${unsent ? '.unsent' : ''}`;
    assert.strictEqual(plain(env.q('[data-share-deleted]').textContent), saysWho(env, id, [partsOf(env, LEFT_PARTS)]), state);
  }
});

test('sharing: a share is not called up to date while something waits, and says every other state', async () => {
  const pending = { title: 'an evening out' };
  const mayHaveGone = { ...pending, may_have_gone: true };
  const labels = { up_to_date: 'ok', updating: 'updating', waiting: 'waiting', signin: 'signin' };
  for (const [state, label] of Object.entries(labels)) {
    for (const waits of [null, pending, mayHaveGone]) {
      const env = await createPage({ sharing: social({ [SHARES]: { shares: [{ ...SHARED, state, omitted_photos: 2, pending: waits }] } }) });
      await env.click('[data-exp-card-id="standup"]');
      const marks = [...env.q('.exp-share-shared').querySelectorAll('.exp-share-srow-state')].map((mark) => plain(mark.textContent));
      const own = copyOf(env, `shared.state.${label}`);
      const review = copyOf(env, 'shared.state.review');
      const silent = state === 'up_to_date' || (state === 'updating' && waits === mayHaveGone);
      assert.deepStrictEqual(marks, waits ? [...(silent ? [] : [own]), review] : [own], `${state}, ${JSON.stringify(waits)}`);
      const photos = copyOf(env, 'receipt.photos.omitted', [['name', env.answers[LINKS].links[0].name], ['count', env.win.JournalI18n.cardinalQuantity(2)]]);
      assert.strictEqual(plain(env.q('.exp-share-shared').textContent).includes(photos), state === 'up_to_date', state);
    }
  }
});

test('sharing: the sheet says whether some may have gone already from the share as it is when it opens', async () => {
  const clinic = { ref: { day: DAY, stream: 'room', id: 'b' }, title: 'the clinic', started_at: '2026-10-29T10:00:00', ended_at: '2026-10-29T10:30:00' };
  // The heading isn't shown for a share that sends no activities.
  for (const [tier, pending] of [['full', { title: 'an evening out' }], ['moments', { headings: [clinic] }]]) {
    for (const [before, now] of [[false, true], [true, false]]) {
      for (const opener of ['[data-share-review]', '[data-share-change]']) {
        const shared = (gone) => ({ shares: [{ ...SHARED, revision: 2, tier, pending: { ...pending, may_have_gone: gone } }] });
        const env = await createPage({ sharing: social({ [SHARES]: shared(before), [previewAt('full')]: { preview: { title: PICTURED.title, moments: [], activities: [] } } }) });
        const warning = () => copyOf(env, 'shared.state.review.sent', [['name', env.answers[LINKS].links[0].name]]);
        const times = (where) => plain(env.q(where).textContent).split(warning()).length - 1;
        await env.click('[data-exp-card-id="standup"]');
        assert.strictEqual(times('.exp-share-shared'), Number(before));
        env.answers[SHARES] = shared(now);
        await env.click(opener);
        assert.strictEqual(times('[data-share-form]'), Number(now), `${tier}, ${opener}, ${before} to ${now}`);
        // With nothing to look at there, the warning isn't under a call to review.
        assert.strictEqual(plain(env.q('[data-share-form]').textContent).includes(copyOf(env, 'sheet.review.heading')), tier === 'full');
      }
    }
  }
});

test('sharing: the preview says when it was from what goes, never from what the experience has stored', async () => {
  const part = (id, from, to) => ({ ref: { day: DAY, stream: 'room', id }, title: `the ${id}`, started_at: `2026-10-29T${from}:00`, ended_at: `2026-10-29T${to}:00` });
  const [walk, lunch] = [part('walk', '11:00', '11:30'), part('lunch', '13:00', '13:45')];
  const secret = { ...part('secret', '07:00', '19:00'), hidden: true };
  // Moments are written with a space where activities have a T, so as text this
  // one, the last of the day, would sort first.
  const moments = [{ id: 'm1', summary: 'by the gate', started_at: '2026-10-29 14:00', ended_at: '2026-10-29 14:10', media_refs: [] }];
  const exp = { ...PICTURED, revision: 2, started_at: secret.started_at, ended_at: secret.ended_at, moments, hydrated: { ...PICTURED.hydrated, activities: [walk, lunch, secret] } };
  const preview = { title: exp.title, started_at: exp.started_at, ended_at: exp.ended_at };
  const previews = {
    [previewAt('overview')]: { preview },
    [previewAt('moments')]: { preview: { ...preview, moments } },
    [previewAt('full')]: { preview: { ...preview, moments, activities: [walk, lunch] } },
  };
  const open = async (shares, opener) => {
    const env = await createPage({ list: listOf([exp]), sharing: social({ ...previews, [SHARES]: { shares } }) });
    await env.click('[data-exp-card-id="standup"]');
    await env.click(opener);
    const clock = (time) => new Date(`2026-10-29T${time}:00`).toLocaleTimeString(env.win.JournalI18n.formatLocale, { hour: 'numeric', minute: '2-digit' });
    const tell = async (tier, from, to, when) => {
      const choice = `[data-share-tier][value="${tier}"]`;
      env.q(choice).checked = true;
      await env.fire(choice, 'change');
      const told = env.q('.exp-share-rcard .exp-share-muted').textContent.split(' · ')[1];
      assert.strictEqual(told, to ? env.win.JournalFormat.clockSpan(clock(from), clock(to)) : clock(from), `${tier}, ${when}`);
    };
    const keep = (one, kept) => setKept(env, 'activities', `${DAY}|work|room|${one.ref.id}`, kept);
    return { env, tell, keep };
  };

  const { env, tell, keep } = await open([], '[data-share-open]');
  await tell('overview', '11:00', '13:45', 'all of it');
  await tell('moments', '11:00', '14:10', 'all of it');
  await tell('full', '11:00', '14:10', 'all of it');
  await setKept(env, 'moments', 'm1', false);
  await tell('moments', '11:00', '13:45', 'without the moment');
  await tell('full', '11:00', '13:45', 'without the moment');
  await keep(walk, false);
  for (const tier of ['overview', 'moments', 'full']) await tell(tier, '13:00', '13:45', 'without the walk');
  await keep(lunch, false);
  for (const tier of ['overview', 'moments', 'full']) await tell(tier, '12:00', '', 'with nothing to say when');

  // One that waits for review counts once the owner checks it.
  const share = { ...SHARED, revision: 2, tier: 'full', mask: { ...SHARED.mask, moments: ['m1'] }, pending: { activities: [lunch] } };
  const waiting = await open([share], '[data-share-change]');
  await waiting.tell('full', '11:00', '11:30', 'while lunch waits');
  await waiting.keep(lunch, true);
  await waiting.tell('full', '11:00', '13:45', 'once lunch is checked');
});

test('sharing: something shared that says only when it started shows that one time', async () => {
  const item = { id: 'r1', title: 'dinner', started_at: '2026-10-29T18:00:00Z', ended_at: null, by: { name: 'Benvolio' }, moments: [] };
  const env = await createPage({ sharing: social({ [RECEIVED]: { items: [item], access_lost: [] } }) });
  await env.click('[data-share-tab="received"]');
  const started = new Date(item.started_at).toLocaleTimeString(env.win.JournalI18n.formatLocale, { hour: 'numeric', minute: '2-digit' });
  assert.strictEqual(env.q('[data-share-recv] .exp-card-foot').textContent.split(' · ')[0], started);
  await env.click('[data-share-recv]');
  assert.strictEqual(env.q('.exp-share-recv .exp-detail-meta').textContent.split(' · ').pop(), started);
});

test('sharing: something shared without its title is shown by its day', async () => {
  const item = { id: 'r1', title: '', started_at: '2026-10-29T10:00:00', ended_at: '2026-10-29T10:30:00', by: { name: 'Benvolio' }, moments: [] };
  const env = await createPage({ sharing: social({ [RECEIVED]: { items: [item], access_lost: [] } }) });
  await env.click('[data-share-tab="received"]');
  assert.ok(env.q('[data-share-recv] .exp-card-title').textContent.trim());
  await env.click('[data-share-recv]');
  assert.ok(env.q('#exp-share-recv-h').textContent.trim());
});

test('sharing: something shared says where it happened before what it was about', async () => {
  const item = { id: 'r1', title: 'dinner', started_at: '2026-10-29T10:00:00', ended_at: '2026-10-29T10:30:00', by: { name: 'Benvolio' }, about: ['Mantua'], locations: ["Friar's Coffee"], moments: [] };
  const env = await createPage({ sharing: social({ [RECEIVED]: { items: [item], access_lost: [] } }) });
  await env.click('[data-share-tab="received"]');
  await env.click('[data-share-recv]');
  const said = plain(env.q('.exp-share-recv').textContent);
  assert.ok(said.includes("Friar's Coffee") && said.indexOf("Friar's Coffee") < said.indexOf('Mantua'), said);
});

test('sharing: nothing is sent until what goes has been shown', async () => {
  const env = await pictured({ [PREVIEW]: () => answered(500, 'no'), [`PUT ${shareUrl('l1')}`]: { share: SHARED } });
  await env.click('[data-share-send]');
  assert.strictEqual(env.posts.length, 0);
  assert.ok(env.q('.exp-share-sheet-foot .exp-error'));
  env.answers[PREVIEW] = { preview: { title: PICTURED.title, moments: [] } };
  await env.click('[data-share-send]');
  assert.strictEqual(env.posts.length, 0, 'it has only just been shown');
  assert.ok(env.q('.exp-share-rcard'));
  await env.click('[data-share-send]');
  assert.strictEqual(env.posts.length, 1);
});

test('sharing, the record itself: it is the journal\'s own, asked for when opened and again as the choice changes', async () => {
  const env = await pictured({ [RECORD_FOR]: { record: { title: 'as it goes', timezone: 'Europe/Rome' } } });
  const asked = () => env.posts.filter(({ method, url }) => `${method} ${url}` === RECORD_FOR);
  assert.strictEqual(asked().length, 0);
  env.q('[data-share-record]').open = true;
  await env.fire('[data-share-record]', 'toggle');
  assert.strictEqual(asked().length, 1);
  assert.deepStrictEqual(asked()[0].body.photo_text, { p1: 'Rosaline at the gate', p2: 'two cups', p3: '' });
  assert.ok(env.q('[data-share-record]').textContent.includes('Europe/Rome'));
  await setKept(env, 'media', 'p2', false);
  assert.strictEqual(asked().length, 2);
  assert.deepStrictEqual(asked()[1].body.mask.media, ['p2']);

  // One that can't be read says so, and is asked for again when reopened.
  env.answers[RECORD_FOR] = () => answered(500, 'no');
  await setKept(env, 'media', 'p2', true);
  assert.strictEqual(asked().length, 3);
  assert.ok(env.q('[data-share-record] .exp-error'));
  for (const open of [false, true]) {
    env.q('[data-share-record]').open = open;
    await env.fire('[data-share-record]', 'toggle');
  }
  assert.strictEqual(asked().length, 4);
});

for (const [name, change] of Object.entries(SHARING)) {
  const open = async (reply) => {
    const env = await createPage({ list: listOf([experience('standup'), experience('chores')]), sharing: social(change.start) });
    if (reply) env.answers[change.sent] = () => reply(env);
    await env.click('[data-exp-card-id="standup"]');
    if (change.at !== 'yours') await env.click(`[data-share-tab="${change.at}"]`);
    return env;
  };
  const sends = (env) => env.posts.filter(({ method, url }) => `${method} ${url}` === change.sent).length;
  const make = (env) => Object.assign(env.answers, change.made);
  const answer = change.answer || {};
  const leave = async (env) => {
    for (const way of ['[data-share-confirm-cancel]', '[data-share-join-close]', '[data-share-close]']) if (env.q(way)) await env.click(way);
  };

  if (!change.unproven) {
    test(`sharing, ${name}: made without saying so is shown as made, and sent once`, async () => {
      for (const lose of LOST) {
        const env = await open((page) => { make(page); return lose(); });
        await change.press(env);
        assert.strictEqual(sends(env), 1);
        assert.ok(!unsure(env));
        await change.done(env);
      }
    });
  }

  test(`sharing, ${name}: nothing is claimed of one that doesn't show, and only the owner sends it again`, async () => {
    for (const lose of LOST) {
      const env = await open(lose);
      await change.press(env);
      assert.ok(unsure(env));
      change.stays(env);
      await env.returned();
      assert.strictEqual(sends(env), 1, 'a return sends nothing');
      await change.press(env);
      assert.strictEqual(env.questions.length, change.asks ? 1 : 0);
      assert.strictEqual(sends(env), change.asks ? 1 : 2);
    }
  });

  test(`sharing, ${name}: the journal's own reason is what is said`, async () => {
    const env = await open(() => answered(502, 'the other side has not answered'));
    await change.press(env);
    assert.ok(said(env).includes('the other side has not answered'));
    assert.ok(!unsure(env));
  });

  if (change.refusal) {
    test(`sharing, ${name}: a refusal is said as one, and it can be sent again`, async () => {
      const env = await open(() => answered(change.refusal, 'that can not be done'));
      await change.press(env);
      assert.ok(said(env).includes('that can not be done'));
      assert.ok(!unsure(env));
      change.stays(env);
      env.answers[change.sent] = () => { make(env); return answer; };
      await change.press(env);
      assert.strictEqual(sends(env), 2);
      assert.strictEqual(env.questions.length, 0);
      await change.done(env);
    });
  }

  if (change.doubtful) {
    test(`sharing, ${name}: what may have been made is never called refused`, async () => {
      for (const status of change.doubtful) {
        const env = await open(() => answered(status, 'that can not be done'));
        await change.press(env);
        assert.ok(said(env).includes('that can not be done'));
        assert.ok(unsure(env), `${status}`);
        change.stays(env);

        const gone = await open((page) => { make(page); return answered(status, 'that can not be done'); });
        await change.press(gone);
        assert.ok(!said(gone).includes('that can not be done'), `${status}`);
        await change.done(gone);
      }
    });
  }

  if (change.unusable) {
    test(`sharing, ${name}: a read that holds no list doesn't say it was done`, async () => {
      const env = await open((page) => {
        page.answers[change.unusable] = {};
        return answered(500, 'that did not work');
      });
      await change.press(env);
      assert.ok(unsure(env));
      change.stays(env);
    });
  }

  test(`sharing, ${name}: pressed twice, it is sent once`, async () => {
    const env = await open();
    const reply = env.hold(change.sent);
    await change.press(env);
    await change.press(env);
    assert.strictEqual(sends(env), 1);
    make(env);
    await reply(answer);
    assert.strictEqual(sends(env), 1);
    await change.done(env);
  });

  test(`sharing, ${name}: an answer that comes late is taken where the change was made`, async () => {
    const env = await open();
    const reply = env.hold(change.sent);
    await change.press(env);
    await env.giveUp();
    assert.ok(unsure(env));
    change.stays(env);
    make(env);
    await reply(answer);
    await change.done(env);

    if (!change.refusal) return;
    const refused = await open();
    const refuse = refused.hold(change.sent);
    await change.press(refused);
    await refused.giveUp();
    await refuse(answered(change.refusal, 'that can not be done'));
    assert.ok(said(refused).includes('that can not be done'));
    change.stays(refused);
  });

  test(`sharing, ${name}: an answer that comes late leaves alone what the owner is typing by then`, async () => {
    for (const place of ['an experience', 'a handle']) {
      for (const outcome of change.refusal ? ['made', 'refused'] : ['made']) {
        const env = await open();
        const reply = env.hold(change.sent);
        await change.press(env);
        await env.giveUp();
        env.yes = true;
        await leave(env);
        let field = '#exp-share-join-ref';
        if (place === 'an experience') {
          await env.click('[data-share-tab="yours"]');
          field = '#exp-edit-title';
          await edit(env);
        } else {
          await env.click('[data-share-tab="people"]');
          await env.click('[data-share-flow="join"]');
        }
        await env.typeInto(field, 'half typed');
        const typing = env.q(field);
        if (outcome === 'made') make(env);
        await reply(outcome === 'made' ? answer : answered(change.refusal, 'that can not be done'));
        assert.ok(env.q(field) === typing, 'it is not drawn again');
        assert.strictEqual(typing.value, 'half typed');
        assert.ok(env.doc.activeElement === typing, 'it keeps the focus');
        if (outcome === 'refused') assert.ok(`${said(env)}${noted(env)}`.includes('that can not be done'));
        else {
          await env.click(place === 'an experience' ? '[data-exp-edit-cancel]' : '[data-share-flow-close]');
          await env.click(`[data-share-tab="${change.at}"]`);
          await change.done(env);
        }
      }
    }
  });

  test(`sharing, ${name}: a lock and unlock while it is out leaves it usable`, async () => {
    for (const answered of [false, true]) {
      const env = await open();
      const reply = env.hold(change.sent);
      await change.press(env);
      await env.lockAndUnlock(() => (answered ? reply(answer) : null));
      assert.ok(unsure(env));
      change.stays(env);
      const before = env.questions.length + env.posts.length;
      await change.press(env);
      // One that does no harm twice is sent again without a question.
      assert.ok(env.questions.length + env.posts.length > before, 'the control can be pressed again');
    }
  });
}

test('sharing: what became of a share with one person is never said of the next one picked', async () => {
  for (const outcome of ['made', 'refused']) {
    const env = await createPage({ sharing: social({ [LINKS]: { links: [FRIEND, OTHER] } }) });
    const reply = env.hold(`PUT ${shareUrl('l1')}`);
    await env.click('[data-exp-card-id="standup"]');
    await env.click('[data-share-open]');
    await env.fire('[data-share-pick][value="l1"]', 'change');
    await env.click('[data-share-send]');
    await env.fire('[data-share-pick][value="l2"]', 'change');
    if (outcome === 'made') env.answers[SHARES] = { shares: [SHARED] };
    await reply(outcome === 'made' ? { share: SHARED } : answered(400, 'that can not be done'));
    assert.ok(env.q('[data-share-pick][value="l2"]').checked, 'the sheet is still open for the next');
    assert.ok(!env.q('.exp-share-sheet').textContent.includes('that can not be done'));
    assert.strictEqual(noted(env).includes('that can not be done'), outcome === 'refused');
    env.answers[`PUT ${shareUrl('l2')}`] = { share: { ...SHARED, link_id: 'l2' } };
    await env.click('[data-share-send]');
    assert.deepStrictEqual(env.posts.map(({ url }) => url), [shareUrl('l1'), shareUrl('l2')]);
    assert.ok(!env.q('[data-share-send]'));
  }
});

test('sharing: what was done before the journal asks for a sign-in is shown', async () => {
  for (const [name, now, shown] of [
    ['unshare', { [SHARES]: { shares: [{ ...SHARED, state: 'signin' }] } }, '[data-share-goto-signin]'],
    ['someone taken out of a group', { [LINKS]: { links: [{ ...GROUP, members: [JULIET] }] } }, '[data-share-member-remove="juliet.example"]'],
  ]) {
    const change = SHARING[name];
    const env = await createPage({ sharing: social(change.start) });
    env.answers[change.sent] = () => { Object.assign(env.answers, now); return answered(401, 'sign in to finish it'); };
    await env.click('[data-exp-card-id="standup"]');
    if (change.at !== 'yours') await env.click(`[data-share-tab="${change.at}"]`);
    assert.ok(!env.q(shown));
    await change.press(env);
    assert.ok(said(env).includes('sign in to finish it'));
    assert.ok(env.q(shown));
  }
});

test('sharing: once someone is joined, what they shared is read where it is being looked at', async () => {
  const env = await createPage({ sharing: social({ [LINKS]: { links: [] }, [RECEIVED]: { items: [], access_lost: [] } }) });
  await env.click('[data-exp-card-id="standup"]');
  await env.click('[data-share-tab="people"]');
  const reply = env.hold(`POST ${LINKS}/join`);
  await SHARING['joining someone'].press(env);
  await env.click('[data-share-join-close]');
  await env.click('[data-share-tab="received"]');
  assert.ok(!env.q('[data-share-recv]'));
  env.answers[RECEIVED] = { items: [RECORD], access_lost: [] };
  await reply({ link: FRIEND });
  assert.ok(env.q('[data-share-recv]'));
});

test('sharing: a handle changed while its link was being made stays in the form', async () => {
  const env = await createPage({ sharing: social({ [LINKS]: { links: [] } }) });
  await env.click('[data-exp-card-id="standup"]');
  await env.click('[data-share-tab="people"]');
  const reply = env.hold(`POST ${LINKS}/person`);
  await SHARING['a new link'].press(env);
  await env.typeInto('#exp-share-handle', 'juliet.example');
  await reply({ link: FRIEND });
  assert.strictEqual(env.q('#exp-share-handle').value, 'juliet.example');
  assert.ok(env.doc.activeElement === env.q('#exp-share-handle'), 'it keeps the focus');
  assert.ok(env.q('[data-share-link="l1"]'));
});

test('sharing: someone named after a new group was asked for goes on in the group, which is made once', async () => {
  const env = await createPage({ sharing: social({ [LINKS]: { links: [] } }) });
  await env.click('[data-exp-card-id="standup"]');
  await env.click('[data-share-tab="people"]');
  const reply = env.hold(`POST ${LINKS}/group`);
  await SHARING['a new group'].press(env);
  assert.ok(env.q('[data-share-group-add]').disabled, 'who is in it was settled by the press');
  await env.typeInto('#exp-share-gadd', 'juliet.example');
  const made = { ...GROUP, members: [] };
  env.answers[LINKS] = { links: [made] };
  await reply({ link: made });
  assert.ok(!env.q('[data-share-group-form]'), 'there is no second one to make');
  await openLink(env, 'g1');
  assert.strictEqual(env.q('#exp-share-member-add').value, 'juliet.example');
});

test('sharing: a sign-in refused late is said once', async () => {
  const change = SHARING['signing in'];
  const env = await createPage({ sharing: social(change.start) });
  await env.click('[data-exp-card-id="standup"]');
  await env.click('[data-share-tab="people"]');
  const reply = env.hold(change.sent);
  await change.press(env);
  await env.giveUp();
  env.notices.length = 0;
  await reply(answered(410, 'that sign-in is over'));
  assert.ok(said(env).includes('that sign-in is over'));
  assert.strictEqual(env.notices.length, 0);
});

// A sign-in in the app: it gets ready, and brings back the address the sign-in
// page ended on, each when the test says so.
const BACK = 'app.solstone:/callback?code=zq7';
async function appSignin() {
  const env = await createPage({ sharing: social(SHARING['signing in'].start) });
  const stored = [];
  env.win.sessionStorage = { getItem: () => null, setItem: (key, value) => { stored.push(value); }, removeItem() {} };
  const step = () => { let done; const wait = new Promise((resolve) => { done = resolve; }); return { wait, done: async (value) => { done(value); await env.settle(); } }; };
  const ready = step();
  const back = step();
  env.win.solstoneOAuthBroker = {
    async run({ start, finish }) {
      await ready.wait;
      const started = await start({ redirectUri: 'app.solstone:/callback' });
      if (!started.available) return { ok: false, outcome: 'unavailable' };
      return { ok: true, result: await finish({ attemptId: started.attemptId, callbackUrl: await back.wait }) };
    },
    cancelActive: async () => null,
  };
  const people = async () => {
    await env.click('[data-exp-card-id="standup"]');
    await env.click('[data-share-tab="people"]');
  };
  await people();
  await env.typeInto('[data-share-signin-handle]', 'me.example');
  await submit(env, '[data-share-signin-form]');
  return {
    env,
    people,
    ready: ready.done,
    back: () => back.done(BACK),
    sent: (path) => env.posts.filter(({ url }) => url === `${SOCIAL}${path}`).map(({ body }) => body),
    // The address is nowhere but in the page's memory.
    hidden: () => !said(env).includes('zq7') && !env.win.location.href.includes('zq7') && !stored.join().includes('zq7')
      && !env.doc.querySelectorAll('input').some((input) => `${input.value} ${input.getAttribute('value')}`.includes('zq7')),
  };
}
const unsent = (env) => said(env).includes(env.win.SolWrites.unsettledText('not_sent'));
const LOCKS = {
  'a lock that stays': (env, next) => env.lockAndUnlock(next),
  'a lock that is over': async (env, next) => { await env.lockAndUnlock(); await next(); },
};
for (const [lock, during] of Object.entries(LOCKS)) {
  test(`sharing: a sign-in in the app isn't begun after ${lock}, until the owner presses again`, async () => {
    const { env, ready, sent } = await appSignin();
    await during(env, async () => {
      await ready();
      assert.strictEqual(sent('/signin').length, 0);
    });
    assert.strictEqual(sent('/signin').length, 0);
    assert.ok(unsent(env));
    assert.strictEqual(env.q('[data-share-signin-handle]').value, 'me.example');
    await submit(env, '[data-share-signin-form]');
    assert.strictEqual(sent('/signin').length, 1);
  });

  test(`sharing: the address a sign-in in the app came back with goes after ${lock} only when the owner presses, and once`, async () => {
    const { env, ready, back, sent, hidden } = await appSignin();
    await ready();
    await during(env, async () => {
      await back();
      assert.ok(hidden());
      assert.strictEqual(sent('/signin/finish').length, 0);
    });
    assert.strictEqual(sent('/signin/finish').length, 0);
    assert.ok(unsent(env) && hidden());
    await env.lockAndUnlock();
    assert.strictEqual(sent('/signin/finish').length, 0);
    env.answers[`POST ${SOCIAL}/signin/finish`] = SHARING['signing in'].answer;
    await submit(env, '[data-share-signin-paste]');
    assert.deepStrictEqual(sent('/signin/finish'), [{ attempt_id: 'one', callback_url: BACK }]);
    assert.ok(env.q('[data-share-signout]') && hidden());
  });
}

test('sharing: what is remembered of a sign-in never holds its address, and another address is another change', async () => {
  const { start, press } = SHARING['signing in'];
  const env = await createPage({ sharing: social(start) });
  const { SolWrites } = env.win;
  const kept = [];
  env.win.SolWrites = { ...SolWrites, settle: (page, change) => { kept.push(change.intent); return SolWrites.settle(page, change); } };
  await env.click('[data-exp-card-id="standup"]');
  await env.click('[data-share-tab="people"]');
  env.answers[`POST ${SOCIAL}/signin/finish`] = () => answered(410, 'that sign-in is over');
  await press(env);
  await submit(env, '[data-share-signin-paste]');
  await env.typeInto('[data-share-signin-paste-input]', 'https://journal.example/back?code=2');
  await submit(env, '[data-share-signin-paste]');
  assert.strictEqual(kept.length, 3);
  assert.ok(!kept.join().includes('code'), kept.join());
  assert.deepStrictEqual([kept[0] === kept[1], kept[1] === kept[2]], [true, false]);
});

test('sharing: an address that was held goes with its sign-in: sent, called off, or left', async () => {
  const held = async () => {
    const page = await appSignin();
    await page.ready();
    await page.env.lockAndUnlock();
    await page.back();
    assert.ok(unsent(page.env));
    return page;
  };
  const begins = async ({ env, sent }) => {
    env.win.solstoneOAuthBroker = null;
    await submit(env, '[data-share-signin-form]');
    const before = sent('/signin/finish').length;
    await submit(env, '[data-share-signin-paste]');
    assert.strictEqual(sent('/signin/finish').length, before, 'there is no address to send');
  };
  for (const answer of [() => answered(410, 'that sign-in is over'), LOST[0]]) {
    const page = await held();
    page.env.answers[`POST ${SOCIAL}/signin/finish`] = answer;
    await submit(page.env, '[data-share-signin-paste]');
    assert.strictEqual(page.sent('/signin/finish').length, 1);
    assert.ok(!unsent(page.env));
    await begins(page);
  }
  const cancelled = await held();
  await cancelled.env.click('[data-share-signin-cancel]');
  await begins(cancelled);

  const left = await held();
  left.env.win.SolViews.dispose();
  await left.env.win.SolViews.mount('experiences', { reportReady() {} });
  await left.env.settle();
  await left.people();
  await begins(left);
});

test('sharing: a read that was out while a change was answered is not taken for what there is now', async () => {
  for (const [name, read] of [['share', SHARES], ['ending a link', LINKS], ['hiding what was shared', RECEIVED]]) {
    const change = SHARING[name];
    const env = await createPage({ sharing: social() });
    const old = env.answers[read];
    await env.click('[data-exp-card-id="standup"]');
    if (change.at !== 'yours') await env.click(`[data-share-tab="${change.at}"]`);
    const reply = env.hold(read);
    const back = env.returned();
    await env.settle();
    env.answers[change.sent] = change.answer || {};
    await change.press(env);
    change.done(env);
    Object.assign(env.answers, change.made);
    await reply(old);
    await back;
    change.done(env);
  }
});

test('sharing: what the journal can no longer read is not shown as it was', async () => {
  for (const [at, read, shown] of [
    ['yours', SHARES, '[data-share-unshare]'], ['yours', LINKS, '[data-share-unshare]'],
    ['people', LINKS, '[data-share-link]'], ['received', RECEIVED, '[data-share-recv]'],
  ]) {
    const env = await createPage({ sharing: social({ [SHARES]: { shares: [SHARED] } }) });
    await env.click('[data-exp-card-id="standup"]');
    if (at !== 'yours') await env.click(`[data-share-tab="${at}"]`);
    assert.ok(env.q(shown));
    env.offline = true;
    await env.returned();
    env.offline = false;
    assert.ok(env.q(shown), 'without an answer it stays');
    env.answers[read] = () => answered(500, 'that did not work');
    await env.returned();
    assert.ok(!env.q(shown));
    assert.ok(env.q('.exp-error'));
  }
});

test('sharing: the open sheet keeps its focus and open sections when it is read again', async () => {
  const env = await createPage({ sharing: social() });
  await env.click('[data-exp-card-id="standup"]');
  await env.click('[data-share-open]');
  env.q('.exp-share-custody details').open = true;
  for (const control of ['[data-share-pick]', '[data-share-tier][value="overview"]']) {
    env.q(control).focus();
    env.answers[LINKS] = { links: [...env.answers[LINKS].links, { ...OTHER, id: `more-${env.reads.length}` }] };
    const drawn = env.q(control);
    await env.returned();
    assert.ok(env.q(control) !== drawn);
    assert.ok(env.doc.activeElement === env.q(control), 'it keeps the focus');
    assert.ok(env.q('.exp-share-custody details').open);
  }
});

test('sharing: a return reads again what is open, and leaves what is half typed', async () => {
  const env = await createPage({ sharing: social() });
  await env.click('[data-exp-card-id="standup"]');
  await env.click('[data-share-tab="people"]');
  env.answers[LINKS] = { links: [FRIEND, OTHER] };
  await env.click('[data-share-flow="person"]');
  await env.typeInto('#exp-share-handle', 'half typed');
  await env.returned();
  assert.strictEqual(env.q('#exp-share-handle').value, 'half typed');
  await env.click('[data-share-flow-close]');
  assert.ok(env.q('[data-share-link="l2"]'));
});

const quantity = (env, n) => ['quantity', env.win.JournalI18n.cardinalQuantity(n)];
const says = (env, selector, key, args) => assert.ok(
  plain(env.q(selector).textContent).includes(env.win.JournalI18n.render(`journal.window.facets.experiences.${key}`, args)),
  `${selector} says ${key}`,
);
const inside = (id, overrides = {}) => ({ ...part(id), facet: 'work', hidden: false, missing: false, ...overrides });
const holding = (...parts) => ({ activities: parts.map((act) => act.ref), hydrated: { activities: parts } });

// Opens an experience over `parts` and hides it. The journal then lists what is
// left, and still answers for the one hidden.
async function hidden(parts, lose = null) {
  const before = experience('standup', { summary: 'a story', ...holding(...parts) });
  const env = await createPage({ list: listOf([before, experience('chores')]) });
  const make = (hide) => () => {
    const now = { ...before, hidden: hide };
    env.list = listOf(hide ? [experience('chores')] : [before, experience('chores')]);
    env.answers[DETAIL] = { experience: now };
    return hide && lose ? lose() : { experience: now };
  };
  env.answers[recordUrl('standup', 'mute')] = make(true);
  env.answers[recordUrl('standup', 'unmute')] = make(false);
  await env.click('[data-exp-card-id="standup"]');
  await env.click('[data-exp-hide]');
  return env;
}

test('hiding says once what still shows, and undo brings the experience back', async () => {
  for (const lose of [null, ...LOST]) {
    const env = await hidden([inside('a'), inside('b'), inside('c', { hidden: true })], lose);
    says(env, '[data-exp-receipt]', 'hide.activities.shown', [quantity(env, 2), ['count', '2']]);
    assert.strictEqual(env.doc.querySelectorAll('[role="status"]').filter((el) => !el.hidden).length, 1, 'one message');
    assert.ok(env.q('[data-exp-unhide]'), 'the experience keeps a way back of its own');
    assert.deepStrictEqual(env.cards(), ['chores']);

    await env.click('[data-exp-receipt-undo]');
    assert.deepStrictEqual(env.posts.map((post) => post.url), [recordUrl('standup', 'mute'), recordUrl('standup', 'unmute')]);
    assert.deepStrictEqual(env.cards(), ['standup', 'chores']);
    assert.ok(env.q('[data-exp-hide]'));
    assert.ok(env.q('[data-exp-receipt]').hidden);
  }
});

test('an undo nobody can confirm keeps the message, and its undo', async () => {
  for (const lose of LOST) {
    const env = await hidden([inside('a')]);
    env.answers[recordUrl('standup', 'unmute')] = lose;
    await env.click('[data-exp-receipt-undo]');
    assert.ok(unsure(env));
    says(env, '[data-exp-receipt]', 'hide.activities.shown', [quantity(env, 1), ['count', '1']]);
    assert.ok(env.q('[data-exp-receipt-undo]'));
  }
});

test('a link to an activity says which stream it means, when that is known', async () => {
  const known = inside('b');
  known.ref = { ...known.ref, stream: 'a phone' };
  const unknown = inside('c');
  unknown.ref = { ...unknown.ref, stream: '' };
  unknown.stream = '';
  const resolved = { ...unknown, stream: '_default' };
  for (const [act, hash] of [[known, '#work/b/a%20phone'], [unknown, '#work/c'], [resolved, '#work/c/_default']]) {
    const env = await hidden([inside('a', { hidden: true }), act]);
    assert.strictEqual(env.q('a[data-exp-receipt-activities]').getAttribute('href'), `/app/activities/${DAY}?facet=work${hash}`);
  }
});

test('the message leads to the activities that still show', async () => {
  const one = await hidden([inside('a', { hidden: true }), inside('b')]);
  says(one, '[data-exp-receipt]', 'hide.activities.shown', [quantity(one, 1), ['count', '1']]);
  assert.strictEqual(one.q('a[data-exp-receipt-activities]').getAttribute('href'), `/app/activities/${DAY}?facet=work#work/b/room`);

  const several = await hidden([inside('a'), inside('b')]);
  await several.click('[data-exp-card-id="chores"]');
  await several.click('[data-exp-receipt-activities]');
  assert.ok(several.q('[data-exp-provenance]').open);
  assert.strictEqual(several.doc.querySelectorAll('[data-exp-prov-card]').length, 2);
  assert.ok(several.doc.activeElement === several.q('[data-exp-prov-card="0"]'), 'it takes the focus there');
});

test('an experience whose activities are hidden or gone does not say they show', async () => {
  const env = await hidden([inside('a', { hidden: true }), inside('b', { missing: true })]);
  says(env, '[data-exp-receipt]', 'hide.activities.none');
  assert.ok(!env.q('[data-exp-receipt-activities]'));
  assert.ok(env.q('[data-exp-receipt-undo]'));
});

test('an experience hidden earlier says so and can be unhidden', async () => {
  const env = await createPage({ list: listOf([experience('standup', { hidden: true })]) });
  await env.click('[data-exp-card-id="standup"]');
  says(env, '.exp-detail-meta', 'cue.hidden');
  assert.ok(env.q('[data-exp-receipt]').hidden);
  assert.ok(env.q('[data-exp-unhide]'));
});

test('an experience with no story says whether one is coming, over its open activities', async () => {
  const parts = holding(inside('a'));
  const env = await createPage({
    list: listOf([
      experience('coming', { ...parts, story_pending: true }),
      experience('none', { ...parts, story_pending: false }),
      // A journal that doesn't say promises nothing.
      experience('unsaid', parts),
      experience('told', { ...parts, summary: 'a story' }),
      experience('moments', { ...parts, moments: [MOMENT] }),
    ]),
  });
  for (const [id, state] of [['coming', 'waiting'], ['none', 'none'], ['unsaid', 'none'], ['told', null], ['moments', null], ['coming', 'waiting']]) {
    await env.click(`[data-exp-card-id="${id}"]`);
    assert.strictEqual(env.q('[data-exp-story]')?.getAttribute('data-exp-story') ?? null, state, id);
    if (state) says(env, '[data-exp-story]', `story.${state}`);
    assert.strictEqual(env.q('[data-exp-provenance]').open, state !== null, id);
  }
});

test('a list the owner closed stays closed when its experience is drawn again', async () => {
  const env = await createPage({ list: listOf([experience('standup', holding(inside('a')))]) });
  await env.click('[data-exp-card-id="standup"]');
  env.q('[data-exp-provenance]').open = false;
  await env.fire('[data-exp-provenance]', 'toggle');
  await env.click('[data-exp-edit]');
  await env.click('[data-exp-edit-cancel]');
  assert.strictEqual(env.q('[data-exp-provenance]').open, false);
});

const DAY_VIEW = `/app/activities/api/day/${DAY}/view`;
const lossesAsked = (env) => env.questions.filter(({ loss }) => loss).length;

test('a step that would lose typed words asks first, and one that would not goes at once', async () => {
  const steps = {
    'another card': (env) => env.click('[data-exp-card-id="chores"]'),
    'back to the list': (env) => env.click('[data-exp-back]'),
    'a new experience': (env) => env.click('[data-exp-new]'),
  };
  for (const [name, step] of Object.entries(steps)) {
    const quiet = (await editing()).env;
    await step(quiet);
    assert.strictEqual(lossesAsked(quiet), 0, `${name}: nothing was typed`);
    assert.ok(!quiet.q('[data-exp-edit-form]'), name);

    const { env, type } = await editing();
    await type('talk', 'my own talk');
    await step(env);
    assert.strictEqual(lossesAsked(env), 1, name);
    assert.strictEqual(env.q('#exp-m-text-1').value, 'my own talk', `${name}: a no stays`);
    env.yes = true;
    await step(env);
    await env.settle();
    assert.ok(!env.q('[data-exp-edit-form]'), `${name}: a yes goes`);
    assert.strictEqual(env.posts.length, 0);
  }
});

test('cancelling an edit asks nothing, and one that has no answer yet is not let go in silence', async () => {
  const { env, type, save } = await editing();
  await type('title', 'my own title');
  await env.click('[data-exp-edit-cancel]');
  assert.strictEqual(lossesAsked(env), 0);

  const other = await editing();
  const reply = other.env.hold(UPDATE);
  await other.type('title', 'my own title');
  await other.save();
  assert.strictEqual(other.env.blocks(), false, 'another view can be opened: the form is kept');
  assert.strictEqual(other.env.place().unfinished, true);
  await other.env.click('[data-exp-card-id="chores"]');
  assert.strictEqual(lossesAsked(other.env), 1);
  await reply(answered(500, NOT_SAVED));
  assert.strictEqual(other.env.q('#exp-edit-title').value, 'my own title');
});

test('an edit left for another view opens again over what the journal has now', async () => {
  const { env, journal, type } = await editing();
  await type('talk', 'my own talk');
  const place = env.place();
  assert.strictEqual(place.unfinished, true);
  const NEW = { ...MOMENT, id: 'm3', summary: 'written meanwhile' };
  journal.put({ title: 'a new title', moments: [MOMENT, TALK, NEW] });
  const url = env.win.location.pathname + env.win.location.hash;
  const back = await createPage({ url, list: env.list, place });
  assert.strictEqual(back.q('#exp-m-text-1').value, 'my own talk');
  assert.strictEqual(back.q('#exp-edit-title').value, 'a new title', 'what was not touched follows the journal');
  assert.strictEqual(back.place().unfinished, true, 'and it can be left again');
  assert.strictEqual(back.posts.length, 0, 'nothing is saved by coming back');
});

test('the caret comes back to where it was in a form that opens again', async () => {
  const { env, type } = await editing();
  await type('title', 'my own title');
  const box = env.q('#exp-edit-summary');
  box.focus();
  box.dispatchEvent({ type: 'focusin', bubbles: true });
  Object.assign(box, { selectionStart: 3, selectionEnd: 3 });
  const url = env.win.location.pathname + env.win.location.hash;
  const back = await createPage({ url, list: env.list, place: env.place() });
  assert.strictEqual(back.q('#exp-edit-title').value, 'my own title');
  assert.strictEqual(back.q('#exp-edit-summary').selectionStart, 3);
});

test('an edit on the experience a wide page chose by itself opens again on that one, on a narrow page and under a newer one', async () => {
  const env = await createPage({ wide: true });
  assert.strictEqual(env.win.location.hash, '', 'nobody pressed it');
  await edit(env);
  await env.typeInto('#exp-edit-title', 'my own title');
  const url = env.win.location.pathname + env.win.location.hash;
  const list = listOf([experience('newer'), experience('standup')]);
  for (const wide of [false, true]) {
    const back = await createPage({ url, list, wide, place: env.place() });
    assert.strictEqual(back.q('#exp-edit-title').value, 'my own title');
    assert.ok(back.q('[data-experiences-root]').classList.contains('exp-shell--detail-open'), 'the form is what a narrow page shows');
    assert.strictEqual(back.q('.exp-card--selected').getAttribute('data-exp-card-id'), 'standup');
  }
});

test('an edit opens again with its sources in it, before the journal has answered', async () => {
  const { env, type } = await editing(made(['lunch']));
  await type('talk', 'my own talk');
  assert.ok(env.q('[data-exp-edit-form] [data-exp-prov-card]'));
  const url = env.win.location.pathname + env.win.location.hash;
  let answer;
  const back = await createPage({ url, list: env.list, place: env.place(), sharing: { [DETAIL]: () => new Promise((resolve) => { answer = resolve; }) } });
  assert.strictEqual(back.q('#exp-m-text-1').value, 'my own talk');
  const source = () => back.q('[data-exp-edit-form] [data-exp-prov-card] a');
  const first = source();
  first.focus();
  answer({ experience: env.list.experiences[0] });
  await back.settle();
  assert.notStrictEqual(source(), first, 'the form was drawn again');
  assert.strictEqual(back.doc.activeElement, source(), 'the source the shell put the focus on keeps it');
});

test('an edit opens again though its experience can not be read, and still goes over nothing unseen', async () => {
  const { env, journal, type } = await editing();
  await type('talk', 'my own talk');
  const place = env.place();
  journal.put({ moments: [MOMENT, { ...TALK, summary: 'rewritten' }] });
  const url = env.win.location.pathname + env.win.location.hash;
  let down = true;
  const back = await createPage({
    url,
    list: listOf([experience('chores')]),
    place,
    sharing: social({ [DETAIL]: () => (down ? answered(500, 'that did not work') : { experience: journal.now }) }),
  });
  await back.clock.advance(20000);
  assert.strictEqual(back.q('#exp-m-text-1').value, 'my own talk');
  down = false;
  await submit(back, '[data-exp-edit-form]');
  assert.ok(stayed(back));
  assert.strictEqual(back.posts.length, 0);
});

test('words typed for an experience that has gone can still be copied', async () => {
  const { env, type } = await editing();
  await type('talk', 'my own talk');
  const place = env.place();
  const url = env.win.location.pathname + env.win.location.hash;
  const back = await createPage({
    url,
    list: listOf([experience('chores')]),
    place,
    sharing: social({ [DETAIL]: () => answered(404, 'not found', 'activity_not_found') }),
  });
  assert.ok(!back.q('[data-exp-edit-form]'));
  assert.ok(back.q('[data-exp-left-words]').textContent.includes('my own talk'));
  assert.ok(!back.q('[data-exp-left-words]').textContent.includes(MOMENT.summary), 'only what was typed');
  await back.click('[data-exp-card-id="chores"]');
  assert.strictEqual(lossesAsked(back), 1);
});

test('a new experience being put together opens again with what is still there, and is never made twice', async () => {
  const items = [{ id: 'a', facet: 'work', title: 'a walk' }, { id: 'b', facet: 'work', title: 'a talk' }];
  const env = await createPage();
  env.answers[DAY_VIEW] = { items };
  await env.click('[data-exp-new]');
  assert.strictEqual(env.place().unfinished, false, 'nothing is chosen yet');
  env.q('[data-create-day]').value = '2026-10-29';
  await env.fire('[data-create-day]', 'change');
  for (const row of env.doc.querySelectorAll('[data-create-act-idx]')) {
    row.checked = true;
    await env.fire(row, 'change');
  }
  await env.typeInto('[data-create-title]', 'my own title');
  const place = env.place();
  assert.strictEqual(place.unfinished, true);
  assert.strictEqual(env.blocks(), false);

  const back = await createPage({ place, sharing: { [DAY_VIEW]: { items: items.slice(0, 1) } } });
  assert.strictEqual(back.q('[data-create-title]').value, 'my own title');
  assert.strictEqual(back.doc.querySelectorAll('[data-create-act-idx]').length, 1);
  assert.strictEqual(back.posts.length, 0);
  back.hold(CREATE);
  await submit(back, '[data-exp-create-form]');
  assert.strictEqual(back.posts.length, 1);
  assert.strictEqual(back.posts[0].body.activities.length, 1, 'one that has gone is not asked for');
  assert.strictEqual(back.blocks(), true, 'one on its way is asked about');
  const sent = back.place();
  assert.strictEqual(sent.unfinished, false);
  const again = await createPage({ place: sent, sharing: { [DAY_VIEW]: { items } } });
  assert.ok(!again.q('[data-exp-create-form]'), 'and the form is not there to send again');
});

test('the words for a new experience are there, and guarded, while its day is still being read', async () => {
  const items = [{ id: 'a', facet: 'work', title: 'a walk' }];
  const env = await createPage({ sharing: { [DAY_VIEW]: { items } } });
  await env.click('[data-exp-new]');
  env.q('[data-create-day]').value = '2026-10-29';
  await env.fire('[data-create-day]', 'change');
  await env.typeInto('[data-create-title]', 'my own title');
  let say;
  const back = await createPage({ place: env.place(), sharing: { [DAY_VIEW]: () => new Promise((resolve) => { say = resolve; }) } });
  assert.strictEqual(back.q('[data-create-title]').value, 'my own title');
  assert.strictEqual(back.place().state.form.title, 'my own title', 'a second trip keeps them too');
  await back.click('[data-exp-card-id="standup"]');
  assert.strictEqual(lossesAsked(back), 1);
  await back.typeInto('[data-create-title]', 'typed since');
  say({ items });
  await back.settle();
  assert.strictEqual(back.q('[data-create-title]').value, 'typed since');
  assert.strictEqual(back.doc.querySelectorAll('[data-create-act-idx]').length, 1);
});

test('a new experience with something chosen is asked about before another step, and one just started from an activity is not', async () => {
  const items = [{ id: 'a', facet: 'work', title: 'a walk' }];
  const env = await createPage({ url: `/app/experiences/${DAY}?create_from=work%2Fa`, sharing: { [DAY_VIEW]: { items } } });
  assert.ok(env.q('[data-create-act-idx]').checked);
  await env.click('[data-exp-card-id="standup"]');
  assert.strictEqual(lossesAsked(env), 0);
  assert.ok(!env.q('[data-exp-create-form]'));

  await env.click('[data-exp-new]');
  await env.typeInto('[data-create-title]', 'my own title');
  for (const step of ['[data-exp-card-id="standup"]', '[data-exp-back]', '[data-exp-new]']) {
    await env.click(step);
    assert.strictEqual(env.q('[data-create-title]').value, 'my own title', step);
  }
  assert.strictEqual(lossesAsked(env), 3);
});

const picked = (env) => env.doc.querySelectorAll('[data-create-act-idx]').map((row) => row.checked);
const pick = async (env, n) => {
  const row = env.q(`[data-create-act-idx="${n}"]`);
  row.checked = true;
  await env.fire(row, 'change');
};

test('a day with nothing but body records offers no experience to start, and leads to what is there', async () => {
  const sleep = { id: 'sleep', facet: 'home', source: 'body', title: 'Sleep' };
  const walk = { id: 'a', facet: 'home', title: 'a walk' };
  for (const [items, offered] of [[[sleep], 0], [[sleep, walk], 1]]) {
    const env = await createPage({ url: `/app/experiences/${DAY}`, list: listOf([]), sharing: { [DAY_VIEW]: { items } } });
    const card = env.q('[data-quiet-day]');
    assert.ok(plain(card.textContent).includes(copyOf(env, 'empty.day.heading')));
    assert.ok(card.querySelectorAll('a').some((link) => link.getAttribute('href') === `/app/activities/${DAY}`));
    assert.strictEqual(Boolean(card.querySelector('[data-exp-create-for-day]')), offered > 0);
    if (offered) assert.ok(plain(card.textContent).includes(copyOf(env, 'empty.day.with.activities', [quantity(env, offered), ['count', String(offered)]])));
    await env.click('[data-exp-new]');
    assert.strictEqual(picked(env).length, offered);
  }
});

test('every activity picked for a new experience is sent, in whichever facets they are', async () => {
  const items = [{ id: 'p', facet: 'home', title: 'a dinner' }, { id: 'h', facet: 'work', title: 'a call' }];
  const facets = ['garden', 'home', 'work'].map((name) => ({ name, title: name, count: 1 }));
  const env = await createPage({ url: `/app/experiences/${DAY}?facet=garden`, list: listOf([], { facets }), sharing: { [DAY_VIEW]: { items } } });
  await env.click('[data-exp-new]');
  await pick(env, 0);
  await pick(env, 1);
  assert.deepStrictEqual(picked(env), [true, true]);
  await submit(env, '[data-exp-create-form]');
  const { primary_facet: facet, activities } = env.posts.at(-1).body;
  assert.strictEqual(facet, 'home');
  assert.deepStrictEqual(activities.map(({ id, facet: other }) => [id, other]), [['p', undefined], ['h', 'work']]);
});

test('a link to start an experience picks the activity of the stream it names, and no other', async () => {
  const one = (stream) => ({ id: 'a', facet: 'work', stream: stream || '_default', record_stream: stream, title: `a walk ${stream}` });
  const start = async (streams, query) => picked(await createPage({
    url: `/app/experiences/${DAY}?create_from=work%2Fa${query}`,
    sharing: { [DAY_VIEW]: { items: streams.map(one) } },
  }));
  assert.deepStrictEqual(await start(['desk', 'phone'], '&stream=phone'), [false, true]);
  assert.deepStrictEqual(await start(['desk'], '&stream=phone'), [false], 'that one has gone');
  assert.deepStrictEqual(await start(['desk', ''], ''), [false, true], 'one without a stream names none');
  assert.deepStrictEqual(await start([''], ''), [true]);
});

test('the address of an experience made on another day opens it again', async () => {
  const later = experience('new', { anchor_day: NEXT_DAY });
  const env = await createPage({
    url: `/app/experiences/${DAY}`,
    sharing: { [`/app/activities/api/day/${NEXT_DAY}/view`]: { items: [{ id: 'a', facet: 'work', title: 'a walk' }] }, [CREATE]: { experience: later } },
  });
  await env.click('[data-exp-new]');
  env.q('[data-create-day]').value = '2026-10-30';
  await env.fire('[data-create-day]', 'change');
  await pick(env, 0);
  await submit(env, '[data-exp-create-form]');
  const { pathname, hash } = env.win.location;
  const opened = `/app/activities/api/day/${NEXT_DAY}/experience/new?facet=work`;
  const back = await createPage({ url: pathname + hash, sharing: { [opened]: { experience: later } } });
  assert.ok(back.reads.includes(opened), hash);
  assert.ok(plain(back.q('[data-exp-detail]').textContent).includes('the new'));
});

test('hidden ones, how far the list was read, and what was unfolded are there again', async () => {
  const many = Array.from({ length: 31 }, (_, n) => experience(`e${n}`));
  const env = await createPage({ list: listOf(many) });
  await env.click('[data-exp-toggle-hidden]');
  await env.click('[data-exp-card-id="e30"]');
  env.q('[data-exp-provenance]').open = true;
  await env.fire('[data-exp-provenance]', 'toggle');
  const place = env.place();
  assert.strictEqual(place.unfinished, false);
  const back = await createPage({ url: env.win.location.pathname + env.win.location.hash, list: listOf(many), place });
  assert.ok(back.reads[0].includes('include_hidden=1') && back.reads[0].includes('limit=31'));
  assert.strictEqual(back.q('[data-exp-provenance]').open, true);
  assert.strictEqual(back.q('[data-exp-card-id="e30"]').getAttribute('aria-pressed'), 'true');
});

test('sharing: choices nobody was sent are asked about, and never kept or sent by leaving', async () => {
  const env = await pictured();
  assert.strictEqual(env.blocks(), true, 'someone is picked');
  await setKept(env, 'media', 'p2', false);
  await env.escape();
  assert.strictEqual(lossesAsked(env), 1);
  assert.strictEqual(maskBox(env, 'media', 'p2').checked, false);
  assert.ok(!JSON.stringify(env.place()).includes('p2'), 'a choice in a share is not kept');
  assert.strictEqual(env.place().unfinished, false, 'so nothing is said to be waiting');
  env.yes = true;
  await env.escape();
  assert.ok(!env.q('[data-share-send]'));
  assert.strictEqual(env.blocks(), false);
  assert.strictEqual(env.posts.filter(({ method }) => method !== 'GET').length, 0);

  // Opened and closed with nothing chosen, and cancelled with something.
  env.yes = false;
  await env.click('[data-share-open]');
  await env.escape();
  await env.click('[data-share-open]');
  await setKept(env, 'media', 'p1', false);
  await env.click('[data-share-cancel]');
  assert.ok(!env.q('[data-share-send]'));
  assert.strictEqual(lossesAsked(env), 2);
});

test('sharing: going to add someone keeps the choices, and what the journal wrote meanwhile stays out', async () => {
  for (const way of ['linked', 'cancelled', 'by the tab']) {
    for (const rewritten of [false, true]) {
      const { title, summary, moments } = PICTURED;
      const env = await createPage({
        list: listOf([PICTURED]),
        sharing: social({
          [LINKS]: { links: [] },
          [`POST ${LINKS}/person`]: { link: FRIEND },
          [PREVIEW]: { preview: { title, summary, moments, media: PHOTOS, people: ['Rosaline Capulet'] } },
        }),
      });
      await env.click('[data-exp-card-id="standup"]');
      await env.click('[data-share-open]');
      await setKept(env, 'people', 'rosaline', false);
      await env.click('[data-share-return]');
      assert.strictEqual(lossesAsked(env), 0, 'it is a step inside sharing');
      assert.strictEqual(env.blocks(), true, 'the choices can still be lost by leaving');
      if (rewritten) {
        env.list = listOf([{
          ...PICTURED,
          revision: 2,
          moments: [{ ...PICTURED.moments[0], summary: 'by the gate, with Rosaline' }],
          hydrated: { ...PICTURED.hydrated, people: [...PICTURED.hydrated.people, { entity_id: 'tybalt', name: 'Tybalt Capulet' }] },
        }]);
      }
      if (way === 'linked') {
        await env.typeInto('#exp-share-handle', 'ben.example');
        await submit(env, '[data-share-person-form]');
        await env.click('[data-share-return-to-sheet]');
      } else if (way === 'cancelled') {
        await env.click('[data-share-flow-close]');
      } else {
        await env.click('[data-share-tab="yours"]');
        await env.click('[data-share-open]');
      }
      const at = `${way}, ${rewritten ? 'rewritten' : 'as it was'}`;
      assert.strictEqual(maskBox(env, 'people', 'rosaline').checked, false, `${at}: left out stays out`);
      assert.strictEqual(plain(env.q('[data-share-dialog]').textContent).includes(copyOf(env, 'sheet.changed.meanwhile')), rewritten, at);
      if (rewritten) assert.strictEqual(maskBox(env, 'people', 'tybalt').checked, false, `${at}: new stays out`);
      assert.strictEqual(maskBox(env, 'moments', 'm1').checked, !rewritten, `${at}: one worded anew stays out too`);
      assert.strictEqual(env.posts.filter(({ method }) => method === 'PUT').length, 0, `${at}: nothing is shared`);
    }
  }
});

test('sharing: the tab and who was open are there again, and nothing is read twice for it', async () => {
  const env = await createPage({ sharing: social() });
  await env.click('[data-share-tab="people"]');
  await openLink(env, 'l1');
  const place = env.place();
  assert.strictEqual(place.unfinished, false);
  const back = await createPage({ sharing: social(), place });
  assert.strictEqual(back.q('[data-share-tab="people"]').getAttribute('aria-selected'), 'true');
  assert.ok(back.q('[data-share-link-end]'));
  assert.strictEqual(back.reads.filter((url) => url === LINKS).length, 1);
});

test('sharing: choices taken along are asked about while the sheet is still being read, and gone once it is cancelled', async () => {
  const { title, summary, moments } = PICTURED;
  const env = await createPage({
    list: listOf([PICTURED]),
    sharing: social({ [LINKS]: { links: [] }, [PREVIEW]: { preview: { title, summary, moments, media: PHOTOS, people: ['Rosaline Capulet'] } } }),
  });
  await env.click('[data-exp-card-id="standup"]');
  await env.click('[data-share-open]');
  await setKept(env, 'media', 'p2', false);
  await env.click('[data-share-return]');
  const reply = env.hold(DETAIL);
  await env.click('[data-share-flow-close]');
  await env.escape();
  assert.strictEqual(lossesAsked(env), 1);
  await reply({ experience: env.list.experiences[0] });
  assert.strictEqual(maskBox(env, 'media', 'p2').checked, false);
  await env.click('[data-share-cancel]');
  assert.strictEqual(env.blocks(), false);
  delete env.answers[DETAIL];
  await env.click('[data-share-open]');
  assert.strictEqual(maskBox(env, 'media', 'p2').checked, true);
});

test('sharing: leaving the same things out in another order is no change', async () => {
  const mask = { ...SHARED.mask, media: ['p1', 'p2'] };
  const env = await pictured({ [SHARES]: { shares: [{ ...SHARED, mask }] } });
  assert.strictEqual(maskBox(env, 'media', 'p1').checked, false);
  await setKept(env, 'media', 'p1', true);
  assert.strictEqual(env.blocks(), true);
  await setKept(env, 'media', 'p1', false);
  assert.strictEqual(env.blocks(), false);
});

// Goes to add someone and comes back by the tab, with the journal's experience as
// `now` by then.
async function detour(env, now) {
  await env.click('[data-share-return]');
  env.list = listOf([now]);
  await env.click('[data-share-tab="yours"]');
  await env.click('[data-share-open]');
}

test('sharing: a photo left out with its moment stays out when the journal puts it in another', async () => {
  const [first] = PICTURED.moments;
  const two = { ...PICTURED, moments: [{ ...first, media_refs: ['p1'] }, { ...first, id: 'm2', summary: 'two cups', media_refs: ['p2'] }] };
  const env = await createPage({ list: listOf([two]), sharing: social({ [LINKS]: { links: [] } }) });
  await env.click('[data-exp-card-id="standup"]');
  await env.click('[data-share-open]');
  await setKept(env, 'moments', 'm1', false);
  await detour(env, { ...two, revision: 2, moments: [{ ...two.moments[0], media_refs: [] }, { ...two.moments[1], media_refs: ['p1', 'p2'] }] });
  assert.strictEqual(maskBox(env, 'moments', 'm1').checked, false);
  assert.strictEqual(maskBox(env, 'moments', 'm2').checked, true);
  assert.strictEqual(maskBox(env, 'media', 'p1').checked, false);
  assert.strictEqual(maskBox(env, 'media', 'p2').checked, true, 'one that stayed where it was stays in');
});

test('sharing: a photo described anew is said to be new, though the experience has no new revision', async () => {
  const env = await createPage({ list: listOf([PICTURED]), sharing: social({ [LINKS]: { links: [] } }) });
  await env.click('[data-exp-card-id="standup"]');
  await env.click('[data-share-open]');
  const media = PHOTOS.map((photo) => (photo.media_ref === 'p2' ? { ...photo, caption: 'two cups, by the gate' } : photo));
  await detour(env, { ...PICTURED, hydrated: { ...PICTURED.hydrated, media } });
  assert.strictEqual(maskBox(env, 'media', 'p2').checked, false);
  assert.ok(plain(env.q('[data-share-scroll]').textContent).includes(copyOf(env, 'sheet.changed.meanwhile')), 'it scrolls with the choices it is about');
});

test('sharing: with nothing chosen before adding someone, closing the sheet asks nothing', async () => {
  const env = await createPage({
    list: listOf([PICTURED]),
    sharing: social({ [LINKS]: { links: [] }, [`POST ${LINKS}/person`]: { link: FRIEND } }),
  });
  await env.click('[data-exp-card-id="standup"]');
  await env.click('[data-share-open]');
  await env.click('[data-share-return]');
  await env.typeInto('#exp-share-handle', 'ben.example');
  await submit(env, '[data-share-person-form]');
  await env.click('[data-share-return-to-sheet]');
  assert.ok(env.q('[data-share-dialog]'));
  assert.strictEqual(env.blocks(), false);
});

test('sharing: the way back to a share never opens it for another experience', async () => {
  const other = { ...PICTURED, id: 'lunch', title: 'lunch' };
  const env = await createPage({
    list: listOf([PICTURED, other]),
    sharing: social({ [LINKS]: { links: [] }, [`POST ${LINKS}/person`]: { link: FRIEND } }),
  });
  await env.click('[data-exp-card-id="standup"]');
  await env.click('[data-share-open]');
  await env.click('[data-share-return]');
  await env.typeInto('#exp-share-handle', 'ben.example');
  await submit(env, '[data-share-person-form]');
  await env.click('[data-share-tab="yours"]');
  await env.click('[data-exp-card-id="lunch"]');
  await env.click('[data-share-tab="people"]');
  await env.click('[data-share-return-to-sheet]');
  assert.strictEqual(env.q('[data-share-dialog]'), null);
});

test('sharing: half a handle is asked about before another person is opened', async () => {
  const env = await createPage({ sharing: social({ [LINKS]: { links: [FRIEND, OTHER] }, [SHARES]: { shares: [SHARED] } }) });
  await env.click('[data-share-tab="people"]');
  await env.click('[data-share-flow="person"]');
  await env.typeInto('#exp-share-handle', 'half typed');
  assert.strictEqual(env.blocks(), true);
  await env.click('[data-share-link="l2"]');
  assert.strictEqual(lossesAsked(env), 1);
  assert.strictEqual(env.q('#exp-share-handle').value, 'half typed');
  // The names an experience is shared with lead there too.
  await env.click('[data-share-tab="yours"]');
  await env.click('[data-exp-card-id="standup"]');
  await env.click('[data-share-goto-link]');
  assert.strictEqual(lossesAsked(env), 2);
  await env.click('[data-share-tab="people"]');
  assert.strictEqual(env.q('#exp-share-handle').value, 'half typed');
});

test('an activity that was not found says so, never by its id, and has its name once it is found', async () => {
  const lost = (id) => inside(id, { missing: true, title: '' });
  const named = (env, selector) => [...env.doc.querySelectorAll(selector)].map((node) => plain(node.textContent));
  // Reads what the experience is based on, and what it says where its activities are chosen.
  const read = async (...parts) => {
    const env = await createPage({ list: listOf([experience('standup', { summary: 'a story', ...holding(...parts) })]) });
    await env.click('[data-exp-card-id="standup"]');
    const cards = [...env.doc.querySelectorAll('[data-exp-prov-card]')].map((card) => ({
      looks: card.querySelectorAll('[data-look]').length,
      links: [...card.querySelectorAll('a.exp-inline-link')].map((link) => link.getAttribute('href')),
    }));
    const names = named(env, '.exp-prov-title');
    await activities(env);
    assert.deepStrictEqual(named(env, '.exp-act-row-title'), names, 'the same where they are chosen');
    return { names, cards, words: env.win.JournalI18n.render('journal.window.facets.activities.linked.missing') };
  };
  const { names, cards, words } = await read(inside('a'), lost('b'), lost('c'));
  assert.deepStrictEqual(names, ['part a', words, words]);
  assert.deepStrictEqual(cards.map((card) => card.looks), [1, 0, 0]);
  const day = cards[1].links[0];
  assert.ok(day && cards[0].links[0].startsWith(`${day}#`), 'its day in its facet, and no activity that only shares its id');
  // Found by the time the owner comes back.
  const now = await read(inside('a'), inside('b'), lost('c'));
  assert.deepStrictEqual(now.names, ['part a', 'part b', words]);
  assert.deepStrictEqual(now.cards.map((card) => card.looks), [1, 1, 0]);
  assert.ok(now.cards[1].links[0].startsWith(`${day}#`), 'and now the activity itself');
  assert.strictEqual(now.cards[2].links[0], day);
});

test('of two activities that were not found, the owner sees by the moments written from them which one they remove', async () => {
  const lost = (id) => inside(id, { missing: true, title: '' });
  const from = (id, hour, summary, ...ids) => ({
    id, summary, started_at: `2026-10-29T${hour}:00:00`, ended_at: `2026-10-29T${hour}:15:00`, activity_refs: ids.map((one) => part(one).ref),
  });
  const parts = [inside('a'), lost('b'), lost('c')];
  const moments = [from('m1', '09', 'the boxes came', 'a'), from('m2', '10', 'the shelf was hung', 'b'), from('m3', '11', 'the paint was picked', 'c'), from('m4', '12', 'all of it was tidied', 'b', 'c')];
  const before = experience('standup', { summary: 'a story', moments, ...holding(...parts) });
  const env = await createPage({ list: listOf([before]) });
  await env.click('[data-exp-card-id="standup"]');
  await activities(env);
  const rows = () => [...env.doc.querySelectorAll('[data-exp-remove-act]')].map((button) => ({
    row: plain(env.doc.getElementById(button.getAttribute('aria-describedby')).textContent),
    own: button.closest('.exp-act-row').contains(env.doc.getElementById(button.getAttribute('aria-describedby'))),
    moments: moments.filter(({ summary }) => button.closest('.exp-act-row').textContent.includes(summary)).map(({ id }) => id),
  }));
  const [a, b, c] = rows();
  assert.deepStrictEqual([a.moments, b.moments, c.moments], [[], ['m2', 'm4'], ['m3', 'm4']], 'one that was found has its name');
  assert.ok(a.own && b.own && c.own && b.row !== c.row, 'and each button says which row it is for');
  env.answers[recordUrl('standup', 'activities')] = () => {
    const now = { ...before, revision: 2, moments: moments.filter(({ id }) => id !== 'm3'), ...holding(...parts.slice(0, 2)) };
    env.answers[DETAIL] = { experience: now };
    return { experience: now };
  };
  await env.click('[data-exp-remove-act="2"]');
  assert.deepStrictEqual(env.posts.pop().body, { add: [], remove: [part('c').ref] });
  assert.deepStrictEqual(rows().map(({ moments: left }) => left), [[], ['m2', 'm4']]);
});

test('of activities that were not found, one that reads like another has its day and no way to remove it', async () => {
  const lost = (id, over = {}) => inside(id, { missing: true, title: '', ...over });
  const from = (id, hour, summary, ...ids) => ({
    id, summary, started_at: hour && `2026-10-29T${hour}:00:00`, ended_at: hour && `2026-10-29T${hour}:15:00`, activity_refs: ids.map((one) => part(one).ref),
  });
  const cases = [
    ['readable twins', [inside('b', { title: 'same' }), inside('c', { title: 'same' })], [], [false, false]],
    ['another day and facet', [lost('b'), lost('c', { facet: 'home', ref: { ...part('c').ref, day: '20261028', facet: 'home' } })], [], [true, true]],
    ['no moments', [lost('b'), lost('c')], [], [false, false]],
    ['a moment each that says the same', [lost('b'), lost('c')], [from('m1', '10', 'a walk', 'b'), from('m2', '10', 'a walk', 'c')], [false, false]],
    ['one moment for both', [lost('b'), lost('c')], [from('m1', '10', 'a walk', 'b', 'c')], [false, false]],
    ['another time', [lost('b'), lost('c')], [from('m1', '10', 'a walk', 'b'), from('m2', '11', 'a walk', 'c')], [true, true]],
    ['no time, the same words', [lost('b'), lost('c')], [from('m1', '', 'a walk', 'b'), from('m2', '', 'a walk', 'c')], [false, false]],
    ['a time and none', [lost('b'), lost('c')], [from('m1', '10', 'a walk', 'b'), from('m2', '', 'a walk', 'c')], [true, true]],
    ['the seconds, which nobody sees', [lost('b'), lost('c')], [from('m1', '10', 'a walk', 'b'), { ...from('m2', '10', 'a walk', 'c'), started_at: '2026-10-29T10:00:30' }], [false, false]],
    ['spaces, which nobody sees', [lost('b'), lost('c')], [from('m1', '10', 'a walk', 'b'), from('m2', '10', ' a  walk ', 'c')], [false, false]],
    ['an accent stored in two ways', [lost('b'), lost('c')], [from('m1', '10', 'a caf\u00e9', 'b'), from('m2', '10', 'a cafe\u0301', 'c')], [false, false]],
    ['facets whose names read the same', [lost('b'), lost('c', { facet: 'home' })], [], [false, false], { work: 'Caf\u00e9', home: 'Cafe\u0301 ' }],
    ['an accent and none', [lost('b'), lost('c')], [from('m1', '10', 'a caf\u00e9', 'b'), from('m2', '10', 'a cafe', 'c')], [true, true]],
    ['a source each that has no name here', [lost('b'), lost('c', { ref: { day: DAY, stream: 'attic', id: 'c' } })], [], [false, false]],
    ['a third that differs', [lost('b'), lost('c'), lost('d')], [from('m1', '10', 'a gate', 'd')], [false, false, true]],
    ['one that was found', [inside('a'), lost('b')], [], [true, true]],
  ];
  for (const [label, parts, moments, removable, names = {}] of cases) {
    const list = listOf([experience('standup', { summary: 'a story', moments, ...holding(...parts) })]);
    list.facets.forEach((facet) => { facet.title = names[facet.name] || facet.title; });
    const env = await createPage({ list });
    await env.click('[data-exp-card-id="standup"]');
    await activities(env);
    const rows = [...env.doc.querySelector('.exp-act-list').querySelectorAll('.exp-act-row')];
    assert.deepStrictEqual(rows.map((row) => Boolean(row.querySelector('[data-exp-remove-act]'))), removable, label);
    assert.strictEqual(Boolean(env.q('[data-exp-acts-alike]')), removable.includes(false), label);
    rows.forEach((row, at) => {
      const day = row.querySelector('a');
      assert.strictEqual(Boolean(day), parts[at].missing || !removable[at], label);
      if (day) assert.strictEqual(day.getAttribute('href'), `/app/activities/${parts[at].ref.day}?facet=${parts[at].facet}`, label);
    });
  }
});

test('an activity and its sources open in a look, while reading and while editing, and the form stays', async () => {
  const href = '/app/transcripts/20261029?stream=desk#100000_600';
  const act = {
    ref: { id: 'walk', day: DAY, stream: '' }, facet: 'work', title: 'a walk', hidden: false, missing: false,
    segment_evidence: [{ segment: '100000_600', stream: 'desk', transcript_url: href }, { segment: '101000_600', transcript_url: '/app/transcripts/20261029#101000_600' }],
  };
  const env = await createPage({ list: listOf([experience('standup', { activities: [act.ref], hydrated: { activities: [act] } })]) });
  const opened = [];
  for (const kind of ['activity', 'moment']) env.win.SolGlance.looks[kind] = (given) => opened.push({ kind, ...given });
  await env.click('[data-exp-card-id="standup"]');
  for (const editing of [false, true]) {
    if (editing) {
      await edit(env);
      await env.typeInto('#exp-edit-title', 'my own title');
    }
    env.q('[data-exp-provenance]').open = true;
    await env.fire('[data-exp-provenance]', 'toggle');
    if (!env.q('[data-look="moment"]') || env.q('[data-exp-seg-toggle]').getAttribute('aria-expanded') === 'false') await env.click('[data-exp-seg-toggle]');
    await env.click('[data-look="activity"]');
    await env.click('[data-look="moment"]');
    assert.strictEqual(env.doc.querySelectorAll('[data-look="moment"]').length, 1, 'a source with no device has only its link');
  }
  assert.deepStrictEqual(opened.map(({ kind }) => kind), ['activity', 'moment', 'activity', 'moment']);
  assert.ok(opened[0].href.endsWith('#work/walk'));
  assert.strictEqual(opened[1].href, href);
  assert.ok(opened[2].opener() === env.q('[data-look="activity"]'), 'it goes back to the control on the page by then');
  assert.strictEqual(env.q('#exp-edit-title').value, 'my own title');
  assert.strictEqual(env.q('[data-exp-open-activities]'), null, 'editing has no way into another form');
  assert.strictEqual(lossesAsked(env), 0);
});

(async () => {
  let failed = 0;
  for (const t of tests) {
    try {
      await t.fn();
    } catch (err) {
      failed += 1;
      console.error(`FAILED: ${t.name}`);
      console.error(err);
    }
  }
  if (failed) process.exit(1);
  console.log(`DOM CASES: ${tests.length} passed`);
})();
