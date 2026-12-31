// SPDX-License-Identifier: AGPL-3.0-only
// Copyright (c) 2026 sol pbc

// The activities page under plain Node with a stand-in DOM: the panel's
// "that's not right" corrections, their posted bodies, and history remove.
// Cases assert copy keys and request bodies, never copy text.

const assert = require('assert');
const fs = require('fs');
const path = require('path');
const vm = require('vm');
const { loadWindowCatalog } = require('../../solstone-core-convey-shell/tests/journal_catalog_dom.js');
const { addMoves } = require('../../solstone-core-convey-shell/tests/view_moves.js');
const { firstReads } = require('../../solstone-core-convey-shell/tests/view_needs.js');
const { withWrites, writesSource } = require('../../solstone-core-convey-shell/tests/view_writes.js');

const crateDir = process.argv[2];
assert.ok(crateDir, 'crate directory argument is required');

const pageHtml = fs.readFileSync(path.join(crateDir, 'assets/activities/workspace.html'), 'utf8');
const markup = pageHtml.slice(pageHtml.indexOf('</style>') + '</style>'.length, pageHtml.indexOf('<script>'));
const pageScript = pageHtml.slice(pageHtml.indexOf('<script>') + '<script>'.length, pageHtml.lastIndexOf('</script>'));
const staticDir = path.join(crateDir, '../solstone-core-convey-shell/assets/static');
const apiSource = fs.readFileSync(path.join(staticDir, 'api.js'), 'utf8');
const copySource = fs.readFileSync(path.join(staticDir, 'convey_copy.js'), 'utf8');
const dateFormatSource = fs.readFileSync(path.join(staticDir, 'date_format.js'), 'utf8');
const drawerSource = fs.readFileSync(path.join(staticDir, 'drawer.js'), 'utf8');
const storeSource = fs.readFileSync(path.join(staticDir, 'store.js'), 'utf8');
const viewsSource = fs.readFileSync(path.join(staticDir, 'views.js'), 'utf8');
const glanceSource = fs.readFileSync(path.join(staticDir, 'glance.js'), 'utf8');
const returnSource = fs.readFileSync(path.join(staticDir, 'return.js'), 'utf8');

const { Document, parseHtml } = require('./page_dom.js');

const DAY = '20261029';
const AT = '2026-10-30T09:00:00Z';

function activity(overrides = {}) {
  return {
    id: 'standup',
    facet: 'work',
    title: 'Standup',
    description: 'Daily standup',
    details: '',
    playback: false,
    corrected: false,
    updating: false,
    kind: 'detected',
    activity_label: 'meeting',
    start_min: 600,
    end_min: 615,
    start: '10:00',
    end: '10:15',
    segments: [{ key: '100000_300', start: '10:00', start_min: 600, seconds: 300, stream: 'room' }],
    stream: 'room',
    mixed: false,
    concurrent: false,
    hidden: false,
    cancelled: false,
    found_at: AT,
    edited_by_owner: false,
    summary: 'They agreed to cancel the contract.',
    people: ['Benvolio'],
    calendar: [],
    place: null,
    edits: [],
    ...overrides,
  };
}

function view(items) {
  return { items, facets: [{ name: 'work', title: 'Work', color: '', count: items.length, muted: false }], hidden_count: 0 };
}

function audioLine(sentence, words, extra = {}) {
  return {
    type: 'audio',
    time: `00:00:0${sentence}`,
    timestamp: Date.UTC(2026, 9, 29, 10, 0, sentence),
    markdown: words,
    sentence_id: sentence,
    speaker_source: 'audio',
    audio_url: '/app/transcripts/api/serve_file/20261029/room/100000_300/audio.flac',
    audio_origin: Date.UTC(2026, 9, 29, 10, 0, 0),
    ...extra,
  };
}

const SPOKEN = {
  speaker_labels: { present: true, loaded: true, source: 'audio', ambiguous: false, who_spoke_present: true },
  warning_details: [],
  chunks: [
    audioLine(1, 'we should cancel the vendor contract today', { speaker_label: { name: 'you', entity_id: 'owner', is_owner: true, confidence_state: 'high' } }),
    audioLine(2, 'let me get a second quote first', { speaker_label: { name: 'Benvolio', entity_id: 'benvolio', is_owner: false, confidence_state: 'high' } }),
    { type: 'screen', time: '00:00:03', timestamp: 0, markdown: 'a slide' },
  ],
};

const SCREEN_ONLY = { speaker_labels: { present: false, loaded: false, source: null, ambiguous: false }, chunks: [{ type: 'screen', markdown: 'code' }] };

const PEOPLE = {
  entities: [
    { id: 'romeo', entity_id: 'romeo', name: 'Romeo', type: 'Person', aka: [], is_principal: false, blocked: false },
    { id: 'me', entity_id: 'me', name: 'Me', type: 'Person', aka: [], is_principal: true, blocked: false },
    { id: 'tybalt', entity_id: 'tybalt', name: 'Tybalt', type: 'Person', aka: [], is_principal: false, blocked: true },
    { id: 'verona', entity_id: 'verona', name: 'Verona', type: 'Place', aka: [], is_principal: false, blocked: false },
  ],
};

function respond(status, body) {
  return new Response(JSON.stringify(body), { status, headers: { 'Content-Type': 'application/json' } });
}

async function settle() {
  for (let i = 0; i < 6; i += 1) await new Promise((r) => setTimeout(r, 0));
}

async function createPage({ items, url = `https://journal.example/app/activities/${DAY}#work/standup`, transcripts = {}, post = () => respond(200, { record: {}, markdown: '', asked: true }), narrow = false, width = null, detour = null, views = {}, language = '', undatedLanguage = '', whole = null, readsAnswered = Infinity, place = null, sources = {}, records = {} }) {
  const doc = new Document();
  if (language) doc.documentElement.lang = language;
  parseHtml(markup, doc).forEach((el) => doc.body.appendChild(el));
  const requests = [];
  const timers = [];
  let timerSeq = 100000;
  let holdingReads = false;
  // How many more reads of a day get an answer.
  let readsLeft = readsAnswered;
  // How far the page's clock is ahead of this one.
  let ahead = 0;
  const clock = () => Date.now() + ahead;
  class PageDate extends Date { static now() { return clock(); } }
  const polls = new Set();
  const returns = new Set();
  const heldReads = [];
  const env = { view: view(items), views, whole, requests, doc, questions: [], notices: [] };
  const winListeners = {};
  const turns = [];
  // A long timer is the updating poll or a read deadline. Record it so a case
  // can fire one, and so dispose can clear it. A short one runs as before.
  const armTimer = (fn, ms, immediate) => {
    if (ms && ms >= 1000) {
      const id = timerSeq;
      timerSeq += 1;
      timers.push({ id, fn, due: clock() + ms });
      return id;
    }
    return setTimeout(fn, immediate ? 0 : ms);
  };
  const clearTimer = (id) => {
    const index = timers.findIndex((timer) => timer.id === id);
    if (index >= 0) timers.splice(index, 1);
    else clearTimeout(id);
  };
  const win = { createViewReady: () => () => {}, crypto,
    appEvents: { linkLost: () => false, onLink: () => () => {} },
    addEventListener(type, fn) { (winListeners[type] ||= []).push(fn); },
    removeEventListener(type, fn) { winListeners[type] = (winListeners[type] || []).filter((l) => l !== fn); },
    dispatchEvent(event) { (winListeners[event.type] || []).forEach((fn) => fn(event)); },
    matchMedia: (query) => ({
      matches: width === null
        ? narrow && query.includes('max-width')
        : (query.includes('max-width') ? width <= parseFloat(query.split(':')[1]) : width >= parseFloat(query.split(':')[1])),
      addEventListener: (_, fn) => turns.push(fn),
      removeEventListener() {},
    }),
    JournalClock: {
      today: () => '20261031',
      parts: (d = new Date()) => ({
        year: String(d.getUTCFullYear()), month: String(d.getUTCMonth() + 1).padStart(2, '0'), day: String(d.getUTCDate()).padStart(2, '0'),
        hour: String(d.getUTCHours()).padStart(2, '0'), minute: String(d.getUTCMinutes()).padStart(2, '0'), second: String(d.getUTCSeconds()).padStart(2, '0'),
      }),
    },
    JournalFormat: {
      hasStreamLabel: (stream) => stream in sources, stream: (s) => s, knownStream: (stream) => sources[stream],
    },
    ConveyIcons: { svg: (name) => `<svg data-icon="${name}"></svg>` },
    SurfaceState: {
      loading: () => '<div></div>',
      error: () => '<div data-read-error><button type="button" class="surface-state-retry"></button></div>',
      replaceLoading: (id, html) => doc.getElementById(id).insertAdjacentHTML('afterend', `<div class="surface-state-refresh-error">${html}</div>`),
    },
    CONVEY_COPY: {},
    AppServices: {
      visibleInterval(fn) { polls.add(fn); return () => polls.delete(fn); },
      notifications: { show: (notice) => env.notices.push(notice) },
    },
    appEvents: { linkLost: () => false, onLink: () => () => {} },
    SolQuestion: { ask: async (question) => { env.questions.push(question); return Boolean(env.agrees); } },
    solContinuity: { resting: () => false, onReturn(fn) { returns.add(fn); return () => returns.delete(fn); } },
  };
  let href = url;
  win.location = new URL(href);
  const historyWrites = { push: 0, replace: 0 };
  const entries = [win.location.href];
  let at = 0;
  const goTo = (step, quiet = false) => setTimeout(() => {
    if (!entries[at + step]) return;
    at += step;
    win.location = new URL(entries[at]);
    if (!quiet) win.dispatchEvent({ type: 'popstate' });
  }, 0);
  win.history = {
    pushState(_s, _t, next) {
      historyWrites.push += 1;
      win.location = new URL(next, win.location.href);
      at += 1;
      entries.splice(at, Infinity, win.location.href);
    },
    replaceState(_s, _t, next) {
      historyWrites.replace += 1;
      win.location = new URL(next, win.location.href);
      entries[at] = win.location.href;
    },
    back: () => goTo(-1),
    forward: (quiet) => goTo(1, quiet),
  };
  const viewBody = (url) => {
    const match = String(url).match(/\/app\/activities\/api\/day\/(\d{8})\/view/);
    if (!match) return undefined;
    if (Object.prototype.hasOwnProperty.call(env.views, match[1])) return env.views[match[1]];
    if (match[1] === DAY) {
      const params = new URL(url, 'https://journal.example').searchParams;
      return (params.get('include_hidden') && env.whole?.[params.get('facet')]) || env.view;
    }
    return undefined;
  };
  const fetchMock = async (target, opts = {}) => {
    const u = String(target);
    const method = opts.method || 'GET';
    const headers = opts.headers;
    const record = {
      url: u,
      method,
      actor: headers && typeof headers.get === 'function' ? headers.get('x-solstone-actor') : null,
      body: opts.body ? JSON.parse(opts.body) : null,
    };
    requests.push(record);
    if (method === 'POST') return post(record);
    const body = viewBody(u);
    if (body && readsLeft <= 0) throw new TypeError('offline');
    if (body) readsLeft -= 1;
    if (body && env.readStatus) return respond(env.readStatus, { error: 'no', reason_code: 'internal_error' });
    if (body) {
      // Stringify now, so a later day step cannot change what this read returns.
      const response = respond(200, body);
      if (holdingReads && method === 'GET') {
        return new Promise((resolve, reject) => {
          let settled = false;
          const fail = () => {
            if (settled) return;
            settled = true;
            const error = new Error('aborted');
            error.name = 'AbortError';
            reject(error);
          };
          const succeed = () => {
            if (settled) return;
            settled = true;
            resolve(response);
          };
          if (opts.signal && opts.signal.aborted) {
            fail();
            return;
          }
          if (opts.signal && typeof opts.signal.addEventListener === 'function') {
            opts.signal.addEventListener('abort', fail, { once: true });
          }
          heldReads.push(succeed);
        });
      }
      return response;
    }
    if (u.startsWith('/app/transcripts/api/segment/')) {
      const key = decodeURIComponent(u.split('/').pop());
      return respond(200, await transcripts[key] || SCREEN_ONLY);
    }
    if (u === '/app/entities/api/journal') return respond(200, PEOPLE);
    if (method === 'GET' && u in records) return respond(200, await records[u]);
    return respond(404, { error: 'not found' });
  };
  const sandbox = {
    window: win, document: doc, fetch: fetchMock, Headers, Response, URL, URLSearchParams, console,
    setTimeout: (fn, ms) => armTimer(fn, ms, false),
    clearTimeout: clearTimer,
    Promise, JSON, Math, Date: PageDate, Number, String, Array, Object, Set, Map, Error, encodeURIComponent, decodeURIComponent, isNaN,
    HTMLInputElement: class {}, HTMLSelectElement: class {}, HTMLTextAreaElement: class {},
  };
  win.window = win;
  win.document = doc;
  win.setTimeout = (fn, ms) => armTimer(fn, ms, true);
  win.clearTimeout = clearTimer;
  vm.createContext(sandbox);
  // A browser with no dates of its own for a language, as Chrome is for Burmese.
  if (undatedLanguage) {
    vm.runInContext(`{
      const known = Intl.DateTimeFormat.supportedLocalesOf.bind(Intl.DateTimeFormat);
      Intl.DateTimeFormat.supportedLocalesOf = (names) => known(names).filter((name) => name !== '${undatedLanguage}');
    }`, sandbox);
  }
  // Korean is still a draft with no words in the bundle, so its page has its own clock and English words.
  const draft = language === 'ko';
  if (draft) doc.documentElement.lang = '';
  loadWindowCatalog(sandbox);
  if (draft) {
    const words = sandbox.SolstoneI18nBundles['journal-window'];
    sandbox.SolstoneI18nBundles['journal-window'] = { ...words, render: (_locale, ...rest) => words.render('en-US', ...rest) };
    doc.documentElement.lang = language;
    vm.runInContext(copySource, sandbox);
  }
  const format = win.JournalFormat;
  vm.runInContext(dateFormatSource, sandbox);
  win.JournalFormat = { ...format, clockSpan: win.JournalFormat.clockSpan };
  vm.runInContext(apiSource, sandbox);
  vm.runInContext(drawerSource, sandbox);
  vm.runInContext(storeSource, sandbox);
  vm.runInContext(viewsSource, sandbox);
  vm.runInContext(writesSource, sandbox);
  vm.runInContext(glanceSource, sandbox);
  vm.runInContext(returnSource, sandbox);
  withWrites(win);
  const register = win.SolViews.register;
  win.SolViews.register = (name, definition) => register(name, {
    ...definition,
    mount(ctx) {
      env.ctx = addMoves(ctx);
      // The shell's question about unsaved work. For a back it is asked once the
      // address is what is on the page again, and a yes goes back again.
      let agreed = false;
      env.ctx.confirmLoss = async ({ back = false } = {}) => {
        if (back && agreed) return !(agreed = false);
        if (back) {
          win.history.forward(true);
          await settle();
        }
        const yes = await win.SolQuestion.ask({ loss: true });
        if (!back || !yes) return yes;
        agreed = true;
        win.history.back();
        return false;
      };
      env.needs = definition.needs;
      return definition.mount(ctx);
    },
  });
  vm.runInContext(pageScript, sandbox);
  // What the shell kept of the view as the owner left it, through JSON as there.
  win.solPlaces = {
    arriving: () => (place ? JSON.parse(JSON.stringify(place.state)) : null),
    drew() {},
    showReturn: () => doc.querySelectorAll('[data-view-return]').forEach((slot) => win.SolReturn.render(slot, detour)),
  };
  await win.SolViews.mount('activities');
  await settle();
  env.place = () => env.ctx.kept.save();
  env.win = win;
  env.pushes = () => historyWrites.push;
  env.entries = () => entries.slice(0, at + 1).map((entry) => new URL(entry).hash);
  env.panel = () => doc.querySelector('[data-panel-area]');
  env.click = async (el) => { assert.ok(el, 'clickable element exists'); el.dispatchEvent({ type: 'click', bubbles: true, button: 0 }); await settle(); };
  env.posts = () => requests.filter((r) => r.method === 'POST');
  env.viewReads = () => requests.filter((r) => r.method === 'GET' && r.url.includes('/view')).length;
  env.viewUrls = () => requests.filter((r) => r.method === 'GET' && r.url.includes('/view')).map((r) => r.url);
  env.listeners = winListeners;
  env.pendingTimers = () => timers.length;
  env.fireTimer = () => {
    const next = timers.shift();
    if (!next) return false;
    next.fn();
    return true;
  };
  env.polls = () => polls.size;
  env.poll = async () => { await Promise.all([...polls].map((fn) => fn())); await settle(); };
  env.turned = () => turns.forEach((fn) => fn());
  env.resize = (to) => { width = to; env.turned(); };
  env.returned = async () => { await Promise.all([...returns].map((fn) => fn())); await settle(); };
  env.failReads = (on) => { readsLeft = on ? 0 : Infinity; };
  env.failReadsAfter = (count) => { readsLeft = count; };
  // Lets time go by on the page, with the timers that come due in it.
  env.pass = async (ms) => {
    const until = clock() + ms;
    for (;;) {
      const next = timers.filter((timer) => timer.due <= until).sort((a, b) => a.due - b.due)[0];
      if (!next) break;
      timers.splice(timers.indexOf(next), 1);
      ahead += Math.max(0, next.due - clock());
      next.fn();
      await settle();
    }
    ahead += Math.max(0, until - clock());
  };
  env.holdReads = () => { holdingReads = true; };
  // The ones held stay held; the next are answered.
  env.passReads = () => { holdingReads = false; };
  env.releaseReads = async () => {
    holdingReads = false;
    heldReads.splice(0).forEach((succeed) => succeed());
    await settle();
  };
  return env;
}

function blockIds(env) {
  return env.doc.querySelectorAll('button.act-block').map((el) => el.getAttribute('data-id'));
}

function listenerCount(map, type) {
  return (map[type] || []).length;
}

const keyed = (root, key) => root.querySelector(`[data-copy-key="${key}"]`);

async function openLines(env) {
  await env.click(env.panel().querySelector('[data-action-correct]'));
  await env.click(env.panel().querySelector('[data-correct-answer="who"]'));
  return env.panel().querySelector('[data-correct-step="who"]');
}

function tick(env, sentence, on = true) {
  const box = env.panel().querySelector(`[data-line-key="room|100000_300|audio|${sentence}"]`);
  assert.ok(box, `line ${sentence} offered`);
  box.checked = on;
  box.dispatchEvent({ type: 'change' });
}

const LINE_BODY = (speaker) => ({
  lines: [
    { stream: 'room', segment: '100000_300', source: 'audio', sentence_id: 1 },
    { stream: 'room', segment: '100000_300', source: 'audio', sentence_id: 2 },
  ],
  speaker,
});

const tests = [];
const test = (name, fn) => tests.push({ name, fn });

test('the chooser offers its three answers when the activity has spoken lines', async () => {
  const env = await createPage({ items: [activity()], transcripts: { '100000_300': SPOKEN } });
  await env.click(env.panel().querySelector('[data-action-correct]'));
  const chooser = env.panel().querySelector('[data-correct-step="choose"]');
  assert.ok(keyed(chooser, 'correct-title'));
  for (const answer of ['who', 'what', 'playback']) {
    assert.ok(chooser.querySelector(`[data-correct-answer="${answer}"]`), answer);
  }
  assert.ok(keyed(chooser, 'correct-who') && keyed(chooser, 'correct-what') && keyed(chooser, 'correct-playback'));
});

test('the chooser leaves out "who said it" when the activity has no spoken lines', async () => {
  const env = await createPage({ items: [activity()], transcripts: { '100000_300': SCREEN_ONLY } });
  await env.click(env.panel().querySelector('[data-action-correct]'));
  const chooser = env.panel().querySelector('[data-correct-step="choose"]');
  assert.strictEqual(chooser.querySelector('[data-correct-answer="who"]'), null);
  assert.ok(chooser.querySelector('[data-correct-answer="what"]'));
  assert.ok(chooser.querySelector('[data-correct-answer="playback"]'));
});

test('lines no answer can be given for leave "who said it" out too', async () => {
  const disagree = JSON.parse(JSON.stringify(SPOKEN));
  disagree.speaker_labels.ambiguous = true;
  const env = await createPage({ items: [activity()], transcripts: { '100000_300': disagree } });
  await env.click(env.panel().querySelector('[data-action-correct]'));
  assert.strictEqual(env.panel().querySelector('[data-correct-answer="who"]'), null);
  assert.ok(env.panel().querySelector('[data-correct-answer="what"]'));
});

test('the owner\'s lines come first and the rest are folded away, each with a player', async () => {
  const env = await createPage({ items: [activity()], transcripts: { '100000_300': SPOKEN } });
  const step = await openLines(env);
  assert.ok(keyed(step, 'lines-yours'));
  const others = keyed(step, 'lines-others');
  assert.ok(others.querySelector('details.drawer'));
  assert.strictEqual(others.querySelector('details.drawer').hasAttribute('open'), false);
  assert.ok(others.querySelector('[data-line-key="room|100000_300|audio|2"]'));
  assert.strictEqual(step.querySelectorAll('[data-line-play]').length, 2);
  const players = step.querySelectorAll('[data-line-play]');
  assert.ok(players.every((p) => p.getAttribute('data-copy-key') === 'line-play-at'));
  assert.notStrictEqual(players[0].getAttribute('aria-label'), players[1].getAttribute('aria-label'), 'each player names its own line');
  const player = step.querySelector('[data-line-play="room|100000_300|audio|2"]');
  await env.click(player);
  const audio = env.panel().querySelector('[data-lines-audio]');
  assert.strictEqual(audio.getAttribute('src'), SPOKEN.chunks[1].audio_url);
  assert.strictEqual(audio.currentTime, 2);
  assert.ok(audio.playing);
  assert.strictEqual(player.getAttribute('aria-pressed'), 'true');
  assert.strictEqual(players[0].getAttribute('aria-pressed'), 'false');
  await env.click(player);
  assert.strictEqual(audio.playing, false, 'the playing line\'s button pauses it');
  assert.strictEqual(player.getAttribute('aria-pressed'), 'false');
});

test('a line\'s first words leave out a leading source note', async () => {
  const transcripts = { '100000_300': { ...SPOKEN, chunks: [audioLine(1, '(mic) we should cancel the vendor contract today'), SPOKEN.chunks[2]] } };
  const env = await createPage({ items: [activity()], transcripts });
  const step = await openLines(env);
  const words = step.querySelector('.act-line-words').textContent;
  assert.ok(words.startsWith('we should'), words);
});

test('"who said it" asks about the ticked lines by count and refuses an answer with none ticked', async () => {
  const env = await createPage({ items: [activity()], transcripts: { '100000_300': SPOKEN } });
  const step = await openLines(env);
  assert.ok(step.querySelector('[data-lines-question][data-copy-key="lines-question"]'));
  const lineOnly = keyed(step, 'lines-only');
  assert.ok(lineOnly && lineOnly.querySelector('details.drawer'), 'the line-only note shows, folded');
  assert.ok(keyed(lineOnly, 'lines-only-body'));
  assert.strictEqual(lineOnly.querySelector('a[data-copy-key="lines-only-link"]').getAttribute('href'), '/app/speakers/');
  const me = step.querySelector('[data-speaker="owner"]');
  assert.strictEqual(me.disabled, false, 'speakers stay enabled');
  await env.click(me);
  assert.strictEqual(env.posts().length, 0);
  assert.ok(keyed(env.panel(), 'refusal-line-empty'));
  tick(env, 1);
  assert.ok(env.panel().querySelector('[data-lines-question][data-copy-key="lines-question-one"]'));
  assert.strictEqual(keyed(env.panel(), 'refusal-line-empty'), null, 'ticking a line clears the refusal');
  tick(env, 2);
  assert.ok(env.panel().querySelector('[data-lines-question][data-copy-key="lines-question-n"]'));
});

test('back from the account step keeps what was typed', async () => {
  const env = await createPage({ items: [activity({ details: 'first account' })] });
  await env.click(env.panel().querySelector('[data-action-correct]'));
  await env.click(env.panel().querySelector('[data-correct-answer="what"]'));
  env.panel().querySelector('textarea[name="details"]').value = 'a better account';
  await env.click(env.panel().querySelector('[data-correct-back]'));
  await env.click(env.panel().querySelector('[data-correct-answer="what"]'));
  assert.strictEqual(env.panel().querySelector('textarea[name="details"]').value, 'a better account');
});

for (const [choice, speaker] of [['owner', { kind: 'owner' }], ['unknown', { kind: 'unknown' }]]) {
  test(`ticking lines and choosing ${choice} posts those lines with that speaker`, async () => {
    const env = await createPage({ items: [activity()], transcripts: { '100000_300': SPOKEN } });
    await openLines(env);
    tick(env, 1);
    tick(env, 2);
    const reads = env.viewReads();
    await env.click(env.panel().querySelector(`[data-speaker="${choice}"]`));
    const [post] = env.posts();
    assert.strictEqual(post.url, `/app/activities/api/day/${DAY}/record/standup/lines?facet=work`);
    assert.strictEqual(post.actor, 'owner');
    assert.deepStrictEqual(post.body, LINE_BODY(speaker));
    assert.strictEqual(env.viewReads(), reads + 1, 'the day view is read again after the save');
    assert.strictEqual(env.panel().querySelector('[data-correct-step]'), null);
  });
}

test('choosing a person searches the journal\'s people and posts that person', async () => {
  const env = await createPage({ items: [activity()], transcripts: { '100000_300': SPOKEN } });
  await openLines(env);
  tick(env, 1);
  tick(env, 2);
  await env.click(env.panel().querySelector('[data-speaker="person"]'));
  const offered = env.panel().querySelectorAll('[data-person-id]').map((b) => b.getAttribute('data-person-id'));
  assert.deepStrictEqual(offered, ['romeo'], 'only admitted people who are not the owner');
  const search = env.panel().querySelector('[data-person-search]');
  search.value = 'zzz';
  search.dispatchEvent({ type: 'input' });
  assert.ok(keyed(env.panel(), 'person-none'));
  search.value = 'rom';
  search.dispatchEvent({ type: 'input' });
  await env.click(env.panel().querySelector('[data-person-id="romeo"]'));
  assert.deepStrictEqual(env.posts()[0].body, LINE_BODY({ kind: 'person', id: 'romeo' }));
});

test('a refusal shows its copy, and a source refusal offers the owner\'s account instead', async () => {
  const env = await createPage({
    items: [activity()],
    transcripts: { '100000_300': SPOKEN },
    post: () => respond(409, { error: 'refused', reason_code: 'owner_line_source_unsupported' }),
  });
  await openLines(env);
  tick(env, 1);
  await env.click(env.panel().querySelector('[data-speaker="owner"]'));
  const step = env.panel().querySelector('[data-correct-step="who"]');
  assert.ok(keyed(step, 'refusal-line-source'));
  assert.ok(step.querySelector('[data-correct-answer="what"]'));
  await env.click(step.querySelector('[data-correct-answer="what"]'));
  assert.ok(env.panel().querySelector('[data-correct-step="what"]'));
});

test('any other refusal shows its own copy key', async () => {
  const env = await createPage({
    items: [activity()],
    transcripts: { '100000_300': SPOKEN },
    post: () => respond(409, { error: 'refused', reason_code: 'owner_line_not_found' }),
  });
  await openLines(env);
  tick(env, 2);
  await env.click(env.panel().querySelector('[data-speaker="unknown"]'));
  assert.ok(keyed(env.panel(), 'refusal-line-changed'));
  assert.strictEqual(env.panel().querySelector('[data-correct-answer="what"]'), null);
});

test('"what actually happened" starts from the current account and saves it as details', async () => {
  const env = await createPage({ items: [activity({ details: 'nothing was decided' })], transcripts: { '100000_300': SPOKEN } });
  await env.click(env.panel().querySelector('[data-action-correct]'));
  await env.click(env.panel().querySelector('[data-correct-answer="what"]'));
  const form = env.panel().querySelector('[data-account-form]');
  assert.ok(keyed(form, 'label-details'));
  assert.ok(keyed(form, 'account-hint'));
  const box = form.querySelector('textarea[name="details"]');
  assert.strictEqual(box.value, 'nothing was decided');
  box.value = 'we talked about cancelling; nothing was decided';
  form.dispatchEvent({ type: 'submit' });
  await settle();
  const [post] = env.posts();
  assert.strictEqual(post.url, `/app/activities/api/day/${DAY}/record/standup/update?facet=work`);
  assert.strictEqual(post.actor, 'owner');
  assert.deepStrictEqual(post.body, { patch: { details: 'we talked about cancelling; nothing was decided' } });
});

test('the edit form labels details as the owner\'s account', async () => {
  const env = await createPage({ items: [activity()] });
  await env.click(env.panel().querySelector('[data-action-edit]'));
  const form = env.panel().querySelector('[data-edit-form]');
  assert.ok(keyed(form, 'label-details'));
});

test('"this was a recording or video playing" confirms, then patches playback', async () => {
  const env = await createPage({ items: [activity()] });
  await env.click(env.panel().querySelector('[data-action-correct]'));
  await env.click(env.panel().querySelector('[data-correct-answer="playback"]'));
  assert.ok(keyed(env.panel(), 'playback-confirm-body'));
  assert.strictEqual(env.posts().length, 0, 'nothing is saved before the confirm');
  await env.click(env.panel().querySelector('[data-playback-confirm]'));
  assert.deepStrictEqual(env.posts()[0].body, { patch: { playback: true } });
});

function bodyActivity(accounts, overrides = {}) {
  return activity({
    source: 'body', kind: 'workout', segments: [], summary: '', people: [],
    accounts: accounts.map((acct, i) => ({ id: `body_${i}`, day: DAY, label: 'Running', by: `Recorder ${i}`, state: 'live', ...acct })),
    ...overrides,
  });
}

test('an experience can be started from an activity, and not from a body record', async () => {
  for (const [item, offered] of [[activity(), true], [bodyActivity([{}]), false]]) {
    const env = await createPage({ items: [item] });
    assert.strictEqual(Boolean(env.panel().querySelector('.act-panel-exp-start-link')), offered);
  }
});

test('a body account says its state, and a live one says none', async () => {
  for (const state of ['removed_by_you', 'removed', 'part_removed', 'unreadable', 'not_found']) {
    const env = await createPage({ items: [bodyActivity([{ state }])] });
    const said = env.panel().querySelector('[data-account-state]');
    assert.ok(said, `${state} is shown`);
    assert.strictEqual(said.getAttribute('data-account-state'), state);
    assert.ok(keyed(env.panel(), `state-${state}`), `${state} has its own copy`);
  }
  const live = await createPage({ items: [bodyActivity([{ state: 'live' }])] });
  assert.ok(keyed(live.panel(), 'heading-accounts'));
  assert.strictEqual(live.panel().querySelector('[data-account-state]'), null);
});

test('an activity that is not a body record shows no accounts', async () => {
  const env = await createPage({ items: [activity()] });
  assert.strictEqual(keyed(env.panel(), 'heading-accounts'), null);
});

test('an experience with no title goes by its own facet, not the activity\'s', async () => {
  const experience = { id: 'story', primary_facet: 'home', anchor_day: DAY, title: '' };
  const env = await createPage({
    items: [activity()],
    views: {
      [DAY]: {
        ...view([activity({
          experiences: [
            { ...experience, title: 'Moving day' },
            { ...experience, id: 'untitled' },
            { ...experience, id: 'unlisted', primary_facet: 'gone' },
          ],
        })]),
        facets: ['work', 'home'].map((name) => ({ name, title: `The ${name} facet`, color: '', count: 1, muted: false })),
      },
    },
  });
  const said = env.panel().querySelectorAll('[data-copy-key="experience-part-of"]').map((el) => el.textContent);
  const expected = ['Moving day', 'The home facet', 'gone'].map((title) =>
    env.win.JournalI18n.render('journal.window.facets.activities.experiences.part.of', [['experience_title', title]]));
  assert.deepStrictEqual(said, expected);
});

test('one account offers nothing to separate', async () => {
  const env = await createPage({ items: [bodyActivity([{}])] });
  assert.strictEqual(env.panel().querySelector('[data-separate]'), null);
});

test('separating an account asks first, then posts that account on its own day', async () => {
  const items = [bodyActivity([{}, { day: '20261030' }])];
  const env = await createPage({ items, post: () => respond(200, { id: 'body_1', separated: true }) });
  await env.click(env.panel().querySelector('[data-separate="1"]'));
  assert.ok(keyed(env.panel(), 'separate-confirm'));
  assert.strictEqual(env.posts().length, 0, 'nothing is saved before the confirm');
  await env.click(env.panel().querySelector('[data-separate-cancel]'));
  assert.strictEqual(keyed(env.panel(), 'separate-confirm'), null);
  assert.strictEqual(env.posts().length, 0, 'cancel saves nothing');
  await env.click(env.panel().querySelector('[data-separate="1"]'));
  const reads = env.viewReads();
  await env.click(env.panel().querySelector('[data-separate-yes="1"]'));
  assert.strictEqual(env.posts().length, 1);
  assert.strictEqual(env.posts()[0].url, '/app/activities/api/day/20261030/record/body_1/separate?facet=work');
  assert.ok(env.viewReads() > reads, 'the day is read again');
});

function reasonKeys(env) {
  return env.panel().querySelectorAll('.act-panel-hidden-reason').map((el) => el.getAttribute('data-copy-key'));
}

test('a body record hidden by its day says so and offers the day\'s unhide on the body page instead of its own', async () => {
  const item = bodyActivity([{}], { hidden: true, hidden_day: true, hidden_self: false, day: '20261028' });
  const env = await createPage({ items: [item] });
  assert.deepStrictEqual(reasonKeys(env), ['reason-day']);
  assert.strictEqual(env.panel().querySelector('[data-action-unhide]'), null, 'no unhide of the record alone');
  const link = env.panel().querySelector('a[data-unhide-day]');
  assert.ok(link && keyed(env.panel(), 'action-unhide-day'));
  assert.strictEqual(link.getAttribute('href'), '/app/body/20261028', 'the hidden day, not the day it is listed under');
  assert.strictEqual(env.panel().querySelector('[data-action-hide]'), null);
  assert.strictEqual(env.panel().querySelector('[data-action-edit]'), null);
});

test('a body record hidden both ways gives its own hide first, then the day\'s, and only the day\'s link', async () => {
  const item = bodyActivity([{}], { hidden: true, hidden_day: true, hidden_self: true, day: DAY });
  const env = await createPage({ items: [item] });
  assert.deepStrictEqual(reasonKeys(env), ['reason-owner', 'reason-day']);
  assert.strictEqual(env.panel().querySelector('[data-action-unhide]'), null);
  assert.strictEqual(env.panel().querySelector('a[data-unhide-day]').getAttribute('href'), `/app/body/${DAY}`);
});

test('a body record the owner hid on a day still shown keeps its own unhide', async () => {
  const item = bodyActivity([{}], { hidden: true, hidden_day: false, hidden_self: true, day: DAY });
  const env = await createPage({ items: [item], post: () => respond(200, { ok: true }) });
  assert.deepStrictEqual(reasonKeys(env), ['reason-owner']);
  assert.strictEqual(env.panel().querySelector('a[data-unhide-day]'), null);
  await env.click(env.panel().querySelector('[data-action-unhide]'));
  assert.strictEqual(env.posts().length, 1);
  assert.ok(env.posts()[0].url.endsWith('/record/standup/unmute?facet=work'), env.posts()[0].url);
});

test('an activity already marked as playing does not offer it again', async () => {
  const env = await createPage({ items: [activity({ playback: true, corrected: true })] });
  await env.click(env.panel().querySelector('[data-action-correct]'));
  assert.strictEqual(env.panel().querySelector('[data-correct-answer="playback"]'), null);
});

test('an exact repeat of the activity title appears once, even during a correction', async () => {
  const title = 'Meeting by the river';
  for (const updating of [false, true]) {
    const env = await createPage({ items: [activity({ title, summary: title, updating })] });
    assert.strictEqual(env.panel().textContent.split(title).length, 2);
    assert.strictEqual(Boolean(keyed(env.panel(), 'updating')), updating);
  }
  const env = await createPage({ items: [activity({ title, summary: title + ' at noon' })] });
  assert.ok(env.panel().textContent.includes(title + ' at noon'));
});

test('"updating…" shows in the summary while the view says the activity is updating', async () => {
  const env = await createPage({ items: [activity({ updating: true, corrected: true })] });
  assert.ok(keyed(env.panel(), 'updating'));
  assert.ok(env.panel().querySelector('[data-previous-summary]'), 'the summary it had stays under it');
  assert.strictEqual(keyed(env.panel(), 'corrected-by-you'), null);
  env.view = view([activity({ updating: false, corrected: true, summary: 'Nothing was decided.' })]);
  await env.click(env.panel().querySelector('[data-action-correct]'));
  await env.click(env.panel().querySelector('[data-correct-answer="playback"]'));
  await env.click(env.panel().querySelector('[data-playback-confirm]'));
  assert.strictEqual(keyed(env.panel(), 'updating'), null);
  assert.ok(keyed(env.panel(), 'corrected-by-you'));
});

test('"corrected by you" shows on a corrected activity and not on one never corrected', async () => {
  const corrected = await createPage({ items: [activity({ corrected: true })] });
  assert.ok(keyed(corrected.panel(), 'corrected-by-you'));
  const plain = await createPage({ items: [activity()] });
  assert.strictEqual(keyed(plain.panel(), 'corrected-by-you'), null);
  const lines = await createPage({ items: [activity({ edits: [{ kind: 'owner_lines', lines: 2, speaker: { kind: 'owner' }, timestamp: AT, actor: 'owner:lines', fields: [], position: 0, removable: true, removed: false }] })] });
  assert.ok(keyed(lines.panel(), 'corrected-by-you'));
});

test('history names each correction and remove posts that entry\'s position, timestamp and actor', async () => {
  const edits = [
    { kind: 'owner_update', fields: ['description'], timestamp: '2026-10-30T08:00:00Z', actor: 'owner:update', note: null, position: 0, removable: true, removed: false },
    { kind: 'owner_update', fields: ['details'], timestamp: '2026-10-30T09:00:00Z', actor: 'owner:update', note: null, position: 1, removable: true, removed: false },
    { kind: 'owner_update', fields: ['playback'], timestamp: '2026-10-30T10:00:00Z', actor: 'owner:update', note: null, position: 2, removable: false, removed: true },
    { kind: 'owner_lines', lines: 2, speaker: { kind: 'person', id: 'romeo' }, fields: [], timestamp: '2026-10-30T11:00:00Z', actor: 'owner:lines', note: null, position: 3, removable: true, removed: false },
    { kind: 'owner_lines', lines: 1, speaker: { kind: 'owner' }, fields: [], timestamp: '2026-10-30T12:00:00Z', actor: 'owner:lines', note: null, position: 4, removable: true, removed: false },
  ];
  const env = await createPage({ items: [activity({ edits })] });
  const history = env.panel();
  for (const key of ['history-you-changed', 'history-you-told', 'history-you-playback', 'history-you-lines-many', 'history-you-lines-one', 'history-removed']) {
    assert.ok(keyed(history, key), key);
  }
  assert.strictEqual(history.querySelectorAll('[data-history-remove]').length, 4, 'only removable entries offer remove');
  const labels = history.querySelectorAll('[data-history-remove]').map((b) => b.getAttribute('aria-label'));
  assert.ok(labels.every(Boolean) && new Set(labels).size === labels.length, 'each remove names its own entry');
  await env.click(history.querySelector('[data-history-remove="3"]'));
  const [post] = env.posts();
  assert.strictEqual(post.url, `/app/activities/api/day/${DAY}/record/standup/edits/remove?facet=work`);
  assert.strictEqual(post.actor, 'owner');
  assert.deepStrictEqual(post.body, { position: 3, timestamp: '2026-10-30T11:00:00Z', actor: 'owner:lines' });
});

test('a remove refused because the history moved on reads the day again and says so', async () => {
  const edits = [{ kind: 'owner_update', fields: ['title'], timestamp: AT, actor: 'owner:update', note: null, position: 0, removable: true, removed: false }];
  const env = await createPage({ items: [activity({ edits })], post: () => respond(409, { error: 'refused', reason_code: 'activity_edit_mismatch' }) });
  const reads = env.viewReads();
  await env.click(env.panel().querySelector('[data-history-remove="0"]'));
  assert.strictEqual(env.viewReads(), reads + 1);
  assert.ok(keyed(env.panel(), 'remove-stale'));
});

test('a link asking for corrections opens the activity with its chooser open', async () => {
  const env = await createPage({
    items: [activity()],
    url: `https://journal.example/app/activities/${DAY}?facet=work&correct=1#work/standup`,
    transcripts: { '100000_300': SPOKEN },
  });
  assert.ok(env.panel().querySelector('[data-correct-step="choose"]'));
  assert.ok(env.panel().querySelector('[data-correct-answer="who"]'));
  assert.strictEqual(env.win.location.searchParams.get('correct'), null, 'the ask is used once');
  assert.strictEqual(env.win.location.hash, '#work/standup');
});

test('an activity opened without that ask shows its panel as before', async () => {
  const env = await createPage({ items: [activity()] });
  assert.strictEqual(env.panel().querySelector('[data-correct-step]'), null);
  assert.ok(env.panel().querySelector('[data-action-correct]'));
  assert.ok(env.panel().querySelector('[data-action-edit]'));
});

test('on a narrow screen, taps that redraw the sheet keep it open', async () => {
  const env = await createPage({ items: [activity()], transcripts: { '100000_300': SPOKEN }, narrow: true });
  await env.click(env.panel().querySelector('[data-action-correct]'));
  assert.ok(env.panel().querySelector('[data-correct-step="choose"]'), 'the chooser opens');
  await env.click(env.panel().querySelector('[data-correct-answer="who"]'));
  assert.ok(env.panel().querySelector('[data-correct-step="who"]'), 'an answer opens its step');
  await env.click(env.panel().querySelector('[data-correct-back]'));
  assert.ok(env.panel().querySelector('[data-correct-step="choose"]'), 'back returns to the chooser');
  await env.click(env.panel().querySelector('[data-correct-cancel]'));
  await env.click(env.panel().querySelector('[data-action-edit]'));
  assert.ok(env.panel().querySelector('[data-edit-form]'), 'edit opens its form');
  assert.strictEqual(env.win.location.hash, '#work/standup', 'the activity stays selected');
});

test('what says that an open is slow or failed never leaves the sheet as it is drawn again', async () => {
  const env = await createPage({ items: [activity()], width: 390 });
  const taken = [];
  const [resting, failed] = ['resting', 'failed'].map((name) => {
    const notice = env.doc.createElement('div');
    notice.setAttribute('data-notice', '');
    notice.className = name;
    env.panel().insertBefore(notice, env.panel().querySelector('.act-panel-scroll'));
    const holder = notice.parentElement;
    Object.defineProperty(notice, 'parentElement', { get: () => holder, set: () => taken.push(name) });
    return notice;
  });
  const again = env.doc.createElement('button');
  failed.appendChild(again);
  again.focus();
  const parts = () => env.panel().children.map((part) => part.className);
  const before = parts();
  assert.deepStrictEqual(before.slice(0, 3), ['act-panel-top', 'resting', 'failed'], 'right after the head, which has close');
  env.panel().querySelector('.act-panel-top').setAttribute('data-before', '');
  env.turned();
  assert.strictEqual(env.panel().querySelector('[data-before]'), null, 'the sheet was drawn again');
  assert.deepStrictEqual(taken, [], 'or a screen reader could miss the words');
  assert.deepStrictEqual(parts(), before, 'all of it is there, once and in order');
  assert.ok(env.panel().children[1] === resting && env.panel().children[2] === failed);
  assert.ok(env.doc.activeElement === again, 'not on the way to close the sheet');
});

test('a text box reached with Tab comes into view whole, and one that is typed in stays put', async () => {
  const env = await createPage({ items: [activity()] });
  await env.click(env.panel().querySelector('[data-action-edit]'));
  const box = env.panel().querySelector('textarea');
  let moved = 0;
  box.scrollIntoView = () => { moved += 1; };
  for (const key of ['a', 'Tab']) box.dispatchEvent({ type: 'keyup', key, bubbles: true });
  assert.strictEqual(moved, 1);
});

// The shell's move, as moves.js has it: `giveUp` ends what a press was opening, of `from`
// only when that is named, and never a back. What is ended and what is no longer said are
// told in order.
function moving(env, mode = 'push', from = 'activity') {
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

test('closing the sheet gives up what a link in it was opening, and lets a back of the owner go on', async () => {
  for (const [mode, given] of [['push', ['cancelled']], ['pop', []]]) {
    const env = await createPage({ items: [activity()], narrow: true });
    const { ended, forgot } = moving(env, mode);
    await env.click(env.panel().querySelector('[data-close-sheet]'));
    assert.deepStrictEqual(ended, given, mode);
    assert.deepStrictEqual(forgot, ['activity'], 'what is said of one that failed goes too');
  }
});

test('opening another activity gives up what a link in the first was opening, and what is said if it failed', async () => {
  const items = [activity(), activity({ id: 'another_100000_300', title: 'another' })];
  for (const narrow of [false, true]) {
    // A facet they chose was asked for on the page itself.
    for (const [mode, from, given] of [['push', 'activity', ['cancelled']], ['push', null, []], ['pop', 'activity', []]]) {
      const env = await createPage({ items, narrow });
      assert.strictEqual(env.panel().getAttribute('data-asked-from'), 'activity');
      const { ended, forgot } = moving(env, mode, from);
      await env.click(env.doc.querySelector('.act-block[data-id="another_100000_300"]'));
      assert.deepStrictEqual([ended, forgot], [given, ['activity']], mode);
      assert.ok(env.panel().textContent.includes('another'));
    }
  }
});

test('a page still opening is given up before unsaved words are asked about, and by another activity in any case', async () => {
  const items = [activity(), activity({ id: 'another_100000_300', title: 'another' })];
  const day = { ...view(items), facets: ['work', 'home'].map((name) => ({ name, title: name, color: '', count: 1, muted: false })) };
  for (const to of ['.act-block[data-id="another_100000_300"]', '.act-scope-option[data-facet="home"]']) {
    for (const [words, leave, given] of [['still mine', true, [1]], ['still mine', false, [1]], [null, true, []]]) {
      const asked = [];
      const env = await createPage({ items, views: { [DAY]: day } });
      await env.click(env.panel().querySelector('[data-action-edit]'));
      const box = env.panel().querySelector('[data-edit-form] textarea[name="description"]');
      if (words) { box.value = words; box.dispatchEvent({ type: 'input', bubbles: true }); }
      const { ended } = moving(env);
      env.win.SolQuestion.ask = async () => { asked.push(ended.length); return leave; };
      await env.click(env.doc.querySelector(to));
      assert.deepStrictEqual(asked, given, to);
      assert.strictEqual(ended.length, words || to.startsWith('.act-block') ? 1 : 0, to);
      if (words && !leave) assert.strictEqual(env.panel().querySelector('[data-edit-form] textarea[name="description"]').value, words, to);
    }
  }
});

test('starting a form gives up what a link beside it was opening, and lets a back of the owner go on', async () => {
  for (const [press, opened] of [['[data-action-edit]', '[data-edit-form]'], ['[data-action-correct]', '[data-correct-step]']]) {
    for (const [mode, given] of [['push', ['cancelled']], ['pop', []]]) {
      const env = await createPage({ items: [activity()] });
      const { ended } = moving(env, mode);
      await env.click(env.panel().querySelector(press));
      assert.deepStrictEqual(ended, given, `${press} ${mode}`);
      assert.ok(env.panel().querySelector(opened), `${press} ${mode}`);
    }
  }
});

test('on a narrow screen, a tap outside the sheet still closes it', async () => {
  const env = await createPage({ items: [activity()], narrow: true });
  assert.ok(env.panel().querySelector('[data-action-correct]'));
  await env.click(env.doc.body);
  assert.strictEqual(env.panel().querySelector('[data-action-correct]'), null);
  assert.strictEqual(env.win.location.hash, '');
});

test('at tablet width the opened activity is a sheet with its own way to close, and nothing is left when it closes', async () => {
  const env = await createPage({ items: [activity()], width: 834 });
  const backdrop = env.doc.querySelector('[data-panel-backdrop]');
  assert.strictEqual(backdrop.hidden, false, 'the list behind is dimmed');
  assert.strictEqual(env.panel().getAttribute('aria-modal'), 'true');
  await env.click(env.panel().querySelector('[data-close-sheet]'));
  assert.strictEqual(env.win.location.hash, '', 'the activity is closed');
  assert.strictEqual(backdrop.hidden, true);
  assert.strictEqual(env.panel().hidden, true, 'no empty panel stays over the list');
});

test('a sheet opened by a link has the way back in its head, through every redraw', async () => {
  let gone = 0;
  const detour = { view: 'experiences', label: 'experiences', position: null, onReturn: () => { gone += 1; } };
  const env = await createPage({ items: [activity()], width: 960, detour });
  const back = () => env.panel().querySelector('.act-panel-top [data-view-return] button');
  back().focus();
  env.panel().querySelector('.act-panel-top').setAttribute('data-before', '');
  env.turned();
  assert.strictEqual(env.panel().querySelector('[data-before]'), null, 'the sheet was drawn again');
  assert.strictEqual(env.doc.activeElement, back(), 'focus is still on it');
  await env.click(env.panel().querySelector('[data-action-edit]'));
  assert.ok(back(), 'it is there above an open form');
  back().onclick();
  await env.click(back());
  assert.strictEqual(gone, 1);
  assert.ok(env.panel().querySelector('[data-edit-form]'), 'the press is the shell\'s, and the sheet stays as it is');
});

test('the room for the way back comes and goes with the sheet, whether or not there is one', async () => {
  const env = await createPage({ items: [activity()], width: 834 });
  const room = () => env.panel().querySelectorAll('[data-view-return]');
  assert.strictEqual(room().length, 1);
  assert.strictEqual(room()[0].querySelector('button'), null);
  env.resize(1280);
  assert.strictEqual(room().length, 0, 'beside the list the page\'s own is in reach');
  await env.click(env.panel().querySelector('[data-action-edit]'));
  const title = env.panel().querySelector('[data-edit-form]');
  env.resize(834);
  env.turned();
  assert.strictEqual(room().length, 1, 'an open form gets the sheet\'s head');
  env.resize(1280);
  assert.strictEqual(room().length, 0);
  assert.strictEqual(env.panel().querySelector('[data-edit-form]'), title, 'and is left as it was');
});

test('on a desktop the panel stays beside the list, with nothing dimmed', async () => {
  const env = await createPage({ items: [activity()], width: 1280 });
  assert.strictEqual(env.doc.querySelector('[data-panel-backdrop]').hidden, true);
  assert.strictEqual(env.panel().querySelector('[data-close-sheet]'), null);
  await env.click(env.doc.body);
  assert.strictEqual(env.win.location.hash, '#work/standup', 'a click elsewhere leaves it open');
});

test('on a narrow screen, a tap the page is already leaving on leaves the sheet', async () => {
  const env = await createPage({ items: [activity()], narrow: true });
  assert.ok(env.panel().querySelector('[data-action-correct]'));
  const href = env.win.location.href;
  const focus = env.doc.activeElement;
  const pushes = env.pushes();
  const link = env.doc.createElement('a');
  link.setAttribute('href', '/app/more/');
  env.doc.body.appendChild(link);
  // The router takes a dock link first and marks the click handled.
  link.addEventListener('click', (event) => event.preventDefault());
  await env.click(link);
  assert.ok(env.panel().querySelector('[data-action-correct]'), 'the sheet stays open');
  assert.strictEqual(env.win.location.hash, '#work/standup', 'the selection stays');
  assert.strictEqual(env.win.location.href, href, 'the address is not written');
  assert.strictEqual(env.pushes(), pushes, 'nothing is pushed');
  assert.strictEqual(env.doc.activeElement, focus, 'focus stays where it was');
});

const NEXT_DAY = '20261030';

// The router's day step: the view reads the day and commits, and the address
// is written then.
function stepTo(env, day, search = '') {
  const { handle } = env.win.SolViews.current();
  return env.ctx.move(`/app/activities/${day}${search}`, { mode: 'push' }, (move) => handle.update({ day }, move));
}

test('an undated activities address becomes today before the day is read', async () => {
  const today = '20261031';
  const env = await createPage({
    items: [activity()],
    url: 'https://journal.example/app/activities/',
    views: { [today]: view([activity({ id: 'today' })]) },
  });
  assert.strictEqual(env.win.location.pathname, `/app/activities/${today}`);
  assert.deepStrictEqual(env.viewUrls(), [`/app/activities/api/day/${today}/view`]);
  assert.deepStrictEqual(blockIds(env), ['today']);
});

test('what it needs to open is what it then asks for, the whole day too when it lacks the facet', async () => {
  const today = '20261031';
  for (const [at, reads] of [['/app/activities/', 1], [`/app/activities/${DAY}?facet=work`, 1], [`/app/activities/${DAY}?facet=gone`, 2]]) {
    const url = `https://journal.example${at}`;
    const day = { ...view([activity()]), facets: [{ name: 'work', count: 1 }] };
    const env = await createPage({ items: [activity()], url, views: { [today]: day, [DAY]: day } });
    const asked = await firstReads(env.needs, url, { answer: () => day });
    assert.strictEqual(asked.length, reads, at);
    assert.deepStrictEqual(asked, env.viewUrls(), at);
  }
});

test('dispose drops the page listeners and the updating poll, and a later timer reads nothing', async () => {
  const env = await createPage({ items: [activity({ updating: true })] });
  assert.strictEqual(env.polls(), 1, 'the updating poll is armed');
  assert.ok(listenerCount(env.listeners, 'scroll') > 0);
  assert.ok(listenerCount(env.listeners, 'resize') > 0);
  assert.ok(listenerCount(env.listeners, 'popstate') > 0);
  assert.ok(listenerCount(env.doc.listeners, 'click') > 0);
  assert.ok(listenerCount(env.doc.listeners, 'keydown') > 0);
  await env.click(env.panel().querySelector('[data-action-edit]'));
  assert.ok(env.panel().querySelector('[data-edit-form]'));
  const reads = env.viewReads();
  env.win.SolViews.dispose();
  assert.strictEqual(env.win.SolViews.current(), null);
  assert.strictEqual(listenerCount(env.listeners, 'scroll'), 0);
  assert.strictEqual(listenerCount(env.listeners, 'resize'), 0);
  assert.strictEqual(listenerCount(env.listeners, 'popstate'), 0);
  assert.strictEqual(listenerCount(env.doc.listeners, 'click'), 0);
  assert.strictEqual(listenerCount(env.doc.listeners, 'keydown'), 0);
  assert.strictEqual(env.polls(), 0, 'dispose stops the poll');
  assert.strictEqual(env.pendingTimers(), 0);
  assert.strictEqual(env.fireTimer(), false);
  await settle();
  assert.strictEqual(env.viewReads(), reads);
  assert.strictEqual(env.posts().length, 0, 'a form in progress is closed without saving');
  assert.strictEqual(env.panel().querySelector('[data-edit-form]'), null);
});

test('a day step updates in place, keeps the facet, and closes an unsaved form', async () => {
  const env = await createPage({
    items: [activity()],
    url: `https://journal.example/app/activities/${DAY}?facet=work#work/standup`,
  });
  const mounted = env.win.SolViews.current();
  await env.click(env.panel().querySelector('[data-action-edit]'));
  assert.ok(env.panel().querySelector('[data-edit-form]'));
  const reads = env.viewReads();
  env.views[NEXT_DAY] = view([activity({ id: 'fresh' })]);
  assert.strictEqual(await stepTo(env, NEXT_DAY, '?facet=work'), 'committed');
  await settle();
  assert.strictEqual(env.win.SolViews.current(), mounted, 'the same mount takes the new day');
  assert.strictEqual(env.viewReads(), reads + 1);
  assert.ok(env.viewUrls().at(-1).includes(`/day/${NEXT_DAY}/view?facet=work`));
  assert.deepStrictEqual(blockIds(env), ['fresh']);
  assert.strictEqual(env.panel().querySelector('[data-edit-form]'), null);
  assert.strictEqual(env.panel().querySelector('[data-action-edit]'), null, 'the open panel closes');
  assert.strictEqual(env.posts().length, 0, 'the form is not saved');
});

async function escape(env) {
  env.doc.dispatchEvent({ type: 'keydown', key: 'Escape', preventDefault() {} });
  await settle();
}

// Each form with something in it that a save hasn't taken yet.
const UNSAVED = {
  'an edit': async (env) => {
    await env.click(env.panel().querySelector('[data-action-edit]'));
    type(env, '[data-edit-form]', 'description');
  },
  'an account': async (env) => {
    await CHANGES['an account of it'].open(env);
    type(env, '[data-account-form]', 'details');
  },
};

function type(env, form, name) {
  const box = env.panel().querySelector(form).querySelector(`[name="${name}"]`);
  box.value = 'typed since';
  box.focus();
  box.dispatchEvent({ type: 'focusin', bubbles: true });
}

const TWO = () => [activity(), activity({ id: 'review', title: 'Review' })];
const LIST = `https://journal.example/app/activities/${DAY}`;
const press = (env, id) => env.click(env.doc.querySelector(`button.act-block[data-id="${id}"]`));

for (const [name, start] of Object.entries(UNSAVED)) {
  test(`${name}: leaving it unsaved asks once, a no keeps it and the focus, a yes goes on and saves nothing`, async () => {
    const steps = {
      Escape: [escape, null],
      'another activity': [(env) => press(env, 'review'), '#work/review'],
      Back: [async (env) => { env.win.history.back(); await settle(); await settle(); }, ''],
    };
    for (const [step, [go, hash]] of Object.entries(steps)) {
      const env = await createPage({ items: TWO(), url: LIST });
      await press(env, 'standup');
      await start(env);
      assert.strictEqual(env.place().unfinished, true, 'the router asks before another day or view');
      const words = () => env.panel().querySelector('form textarea[name="description"], form textarea[name="details"]')
        && [...env.panel().querySelectorAll('form textarea')].some((box) => box.value === 'typed since');
      const { href } = env.win.location;
      const reads = env.viewReads();
      const box = env.doc.activeElement;
      await go(env);
      assert.strictEqual(env.questions.length, 1, step);
      assert.ok(words(), `${step}: the words stay`);
      assert.strictEqual(env.win.location.href, href, `${step}: so does the address`);
      assert.strictEqual(env.viewReads(), reads, `${step}: nothing was read for it`);
      same(env.doc.activeElement, box, `${step}: focus is back in the field`);
      env.agrees = true;
      await go(env);
      assert.strictEqual(env.questions.length, 2, step);
      assert.ok(!words(), step);
      if (hash !== null) assert.strictEqual(env.win.location.hash, hash, step);
      assert.strictEqual(env.posts().length, 0);
    }
  });
}

test('a form with nothing new in it closes without a question', async () => {
  const env = await createPage({ items: TWO(), url: LIST });
  await press(env, 'standup');
  await env.click(env.panel().querySelector('[data-action-edit]'));
  const box = env.panel().querySelector('[data-edit-form] textarea[name="description"]');
  const opened = box.value;
  box.value = 'typed since';
  box.value = opened;
  await press(env, 'review');
  assert.strictEqual(env.questions.length, 0);
  assert.strictEqual(env.win.location.hash, '#work/review');
});

test('a day step the router stops as it commits leaves the form and what was typed meanwhile', async () => {
  const env = await createPage({ items: TWO(), url: LIST, views: { [NEXT_DAY]: view([activity({ id: 'fresh' })]) } });
  await press(env, 'standup');
  await UNSAVED['an edit'](env);
  const { href } = env.win.location;
  const { move } = env.ctx;
  env.ctx.move = (url, options, handler) => move(url, options, (step) => handler(Object.create(step, { commit: { value: () => false } })));
  await stepTo(env, NEXT_DAY);
  await settle();
  assert.strictEqual(env.win.location.href, href);
  assert.ok(env.panel().querySelector('[data-edit-form]'));
  assert.strictEqual(env.place().unfinished, true);
  assert.strictEqual(env.questions.length, 0, 'and the view asks nothing of its own');
});

test('closing an activity goes back to the list it was opened from, however many were opened', async () => {
  const env = await createPage({ items: TWO(), url: LIST });
  await press(env, 'standup');
  await press(env, 'review');
  await press(env, 'standup');
  assert.deepStrictEqual(env.entries(), ['', '#work/standup'], 'one step, whichever is open');
  await escape(env);
  assert.deepStrictEqual(env.entries(), ['']);
  env.win.history.forward();
  await settle();
  assert.ok(env.panel().querySelector('[data-action-edit]'), 'forward opens it again');
  await escape(env);
  assert.deepStrictEqual(env.entries(), [''], 'and closing goes back again');
});

test('closing an activity that a link opened leaves no step back to it', async () => {
  const env = await createPage({ items: TWO() });
  const pushes = env.pushes();
  await escape(env);
  assert.deepStrictEqual(env.entries(), ['']);
  assert.strictEqual(env.pushes(), pushes);
});

// A day whose list leaves an activity out, and all that its facet has.
const HOME = { name: 'home', title: 'Home', color: '', count: 1 };
function leftOut({ item, muted = false, at }) {
  const facets = [{ name: 'work', title: 'Work', color: '', count: 1, muted: false }, { ...HOME, muted }];
  return {
    items: [activity()], url: `${LIST}${at}`,
    whole: { home: { ...view([activity({ id: 'chores', facet: 'home', title: 'Chores', ...item })]), facets } },
  };
}

test('a link to an activity that the list leaves out opens it and says why', async () => {
  const cases = [
    ['reason-owner', { item: { hidden: true, hidden_reason: 'owner' }, at: '#home/chores' }],
    ['reason-muted', { muted: true, at: '#home/chores' }],
    ['reason-facet', { at: '?facet=work#home/chores' }],
  ];
  for (const [reason, { at, ...left }] of cases) {
    const { whole, ...page } = leftOut({ ...left, at });
    const env = await createPage({ ...page, whole });
    assert.ok(read(env.panel()).includes('Chores'), reason);
    assert.deepStrictEqual(env.panel().querySelectorAll('.act-panel-hidden-reason').map((el) => el.getAttribute('data-copy-key')), [reason]);
    assert.strictEqual(env.win.location.hash, '#home/chores');
    assert.deepStrictEqual(blockIds(env), ['standup'], 'the list is as it was');
    assert.strictEqual(env.posts().length, 0);
  }
});

test('one that the list leaves out can be edited, and is read again after', async () => {
  const { whole, ...page } = leftOut({ muted: true, at: '#home/chores' });
  const env = await createPage({ ...page, whole });
  await env.click(env.panel().querySelector('[data-action-edit]'));
  whole.home.items[0].title = 'Dishes';
  whole.home.items[0].edits = [ownerEdit({ fields: ['title'] })];
  await submit(env, '[data-edit-form]', 'title', 'Dishes');
  assert.strictEqual(env.posts().length, 1);
  assert.ok(env.posts()[0].url.endsWith('facet=home'));
  assert.ok(read(env.panel()).includes('Dishes'));
  assert.ok(env.viewUrls().at(-1).includes('facet=home&include_hidden=1'));
});

test('one that the list leaves out is followed while it updates, and stays when a read of it fails', async () => {
  const { whole, ...page } = leftOut({ muted: true, item: { updating: true, summary: 'as it was' }, at: '#home/chores' });
  const env = await createPage({ ...page, whole });
  assert.strictEqual(env.polls(), 1);
  // The list is read, and then the read that looks for it fails.
  env.failReadsAfter(1);
  await env.poll();
  env.failReads(false);
  assert.ok(read(env.panel()).includes('Chores'), 'what was found stays');
  Object.assign(whole.home.items[0], { updating: false, summary: 'All done.' });
  await env.poll();
  assert.ok(read(env.panel()).includes('All done.'));
  assert.strictEqual(env.polls(), 0);
});

test('a link to an activity the day does not have says so, and leads to the day', async () => {
  const env = await createPage({ items: [activity()], url: `${LIST}#work/gone` });
  assert.ok(env.panel().querySelector('[data-copy-key="linked-missing"]'));
  await env.click(env.panel().querySelector('[data-linked-day]'));
  assert.strictEqual(env.win.location.hash, '');
  assert.deepStrictEqual(env.entries(), ['']);
  assert.ok(!env.panel().querySelector('[data-linked-state]'));
});

// Which stream a row is in is the journal's to tell: a row that names none is of the
// default one, or of none the journal can tell.
test('a link that names a stream opens only the activity in that one, and leads to the day for another', async () => {
  for (const [stream, meant, opens] of [['room', '/room', true], ['room', '', true], ['_default', '/_default', true], ['_default', '', true], ['', '/_default', false], ['', '', true], ['room', '/desk', false], ['_default', '/desk', false], ['', '/desk', false], ['room', '/_default', false]]) {
    const label = `${stream || 'none'} for ${meant || 'any'}`;
    const env = await createPage({ items: [activity({ title: 'Edited since', record_stream: stream === '_default' ? '' : stream, effective_stream: stream })], url: `${LIST}#work/standup${meant}` });
    assert.strictEqual(read(env.panel()).includes('Edited since'), opens, label);
    assert.strictEqual(Boolean(env.panel().querySelector('[data-copy-key="linked-missing"]')), !opens, label);
    assert.strictEqual(env.doc.querySelectorAll('.act-block--selected').length, opens ? 1 : 0, label);
    if (opens) continue;
    await env.click(env.panel().querySelector('[data-linked-day]'));
    assert.strictEqual(env.win.location.hash, '', label);
    // The one that is there can be opened from the list.
    await env.click(env.doc.querySelector('button.act-block[data-id="standup"]'));
    assert.ok(read(env.panel()).includes('Edited since'), label);
    assert.strictEqual(env.win.location.hash, '#work/standup', label);
  }
});

test('the stream a link named goes with that link, and not to the next activity opened from the list', async () => {
  const items = [activity({ effective_stream: 'room' }), activity({ id: 'walk', title: 'A walk', effective_stream: 'desk', start_min: 700, end_min: 715 })];
  const env = await createPage({ items, url: `${LIST}#work/standup/room` });
  assert.ok(read(env.panel()).includes('Standup'));
  await env.click(env.doc.querySelector('button.act-block[data-id="walk"]'));
  assert.ok(read(env.panel()).includes('A walk'));
  assert.ok(!env.panel().querySelector('[data-copy-key="linked-missing"]'));
  assert.strictEqual(env.doc.querySelector('.act-block--selected').getAttribute('data-id'), 'walk');
  assert.strictEqual(env.win.location.hash, '#work/walk');
});

test('one just hidden is not shown for a link that means another stream', async () => {
  const env = await createPage({ items: [activity({ effective_stream: 'desk' })], url: `${LIST}#work/standup` });
  env.view = view([]);
  await env.click(env.panel().querySelector('[data-action-hide]'));
  assert.ok(read(env.panel()).includes('Standup'), 'it stays, to be shown again');
  for (const [stream, shown] of [['room', false], ['desk', true]]) {
    env.win.location.hash = `#work/standup/${stream}`;
    env.win.dispatchEvent({ type: 'popstate' });
    await settle();
    assert.strictEqual(read(env.panel()).includes('Standup'), shown, stream);
    assert.strictEqual(Boolean(env.panel().querySelector('[data-copy-key="linked-missing"]')), !shown, stream);
  }
});

test('an activity a link opened is not found once another stream has its id', async () => {
  const items = [activity({ effective_stream: 'room', updating: true })];
  const env = await createPage({ items, url: `${LIST}#work/standup/room` });
  assert.ok(read(env.panel()).includes('Standup'));
  env.view = view([activity({ effective_stream: 'desk', title: 'A walk' })]);
  await env.poll();
  assert.ok(env.panel().querySelector('[data-copy-key="linked-missing"]'));
  assert.ok(!read(env.panel()).includes('A walk'));
});

test('an activity that is never found by a failed read is not said to be gone, and can be looked for again', async () => {
  const { whole, ...page } = leftOut({ muted: true, at: '#home/chores' });
  const env = await createPage({ ...page, whole, readsAnswered: 1 });
  assert.strictEqual(env.panel().querySelector('[data-linked-state]').getAttribute('data-linked-state'), 'failed');
  env.failReads(false);
  await env.click(env.panel().querySelector('.surface-state-retry'));
  assert.ok(read(env.panel()).includes('Chores'));
});

test('on a narrow screen, a press in a dialog above the sheet leaves the sheet', async () => {
  const env = await createPage({ items: [activity()], narrow: true });
  const dialog = env.doc.createElement('div');
  dialog.setAttribute('aria-modal', 'true');
  const yes = env.doc.createElement('button');
  dialog.appendChild(yes);
  env.doc.body.appendChild(dialog);
  await env.click(yes);
  assert.strictEqual(env.win.location.hash, '#work/standup');
  await env.click(env.doc.body);
  assert.strictEqual(env.win.location.hash, '', 'one outside it closes');
});

test('a late answer from the day that was left is not drawn', async () => {
  const env = await createPage({ items: [activity({ id: 'old', updating: true })] });
  const mounted = env.win.SolViews.current();
  assert.deepStrictEqual(blockIds(env), ['old']);
  env.holdReads();
  env.view = view([activity({ id: 'stale', updating: true })]);
  env.poll();
  env.passReads();
  env.views[NEXT_DAY] = view([activity({ id: 'fresh' })]);
  assert.strictEqual(await stepTo(env, NEXT_DAY), 'committed');
  await env.releaseReads();
  assert.strictEqual(env.win.SolViews.current(), mounted);
  assert.deepStrictEqual(blockIds(env), ['fresh']);
  assert.ok(!blockIds(env).includes('stale') && !blockIds(env).includes('old'));
  assert.strictEqual(env.panel().querySelector('[data-action-hide]'), null);
});

test('what is on the page, a form included, stays until the next day, facet or hidden records are read', async () => {
  const two = (items) => ({ ...view(items), facets: [{ name: 'work', count: 1 }, { name: 'home', count: 1 }] });
  const env = await createPage({ items: [activity()] });
  env.view = two([activity()]);
  env.views[NEXT_DAY] = two([activity({ id: 'fresh' })]);
  await env.click(env.panel().querySelector('[data-action-edit]'));
  const form = env.panel().querySelector('[data-edit-form]');
  assert.ok(form);
  const href = env.win.location.href;
  const stays = (at = href) => {
    assert.strictEqual(env.panel().querySelector('[data-edit-form]'), form);
    assert.deepStrictEqual(blockIds(env), ['standup']);
    assert.strictEqual(env.win.location.href, at);
  };
  const toggle = env.doc.querySelector('[data-toggle-hidden]');
  const facetTo = (facet) => () => {
    env.win.location = new URL(`/app/activities/${DAY}${facet}#work/standup`, href);
    env.win.dispatchEvent({ type: 'popstate' });
  };
  // A press that is given up, then one that fails.
  for (const press of [() => stepTo(env, NEXT_DAY), () => toggle.dispatchEvent({ type: 'click', bubbles: true })]) {
    env.holdReads();
    press();
    await settle();
    stays();
    env.ctx.cancelMove();
    await env.releaseReads();
    stays();
    env.failReads(true);
    press();
    await settle();
    env.failReads(false);
    stays();
  }
  // Back to another facet of this day, with no answer.
  env.failReads(true);
  facetTo('?facet=home')();
  await settle();
  env.failReads(false);
  stays(env.win.location.href);
  env.win.location = new URL(href);

  env.view = two([activity({ id: 'chores', facet: 'home' })]);
  facetTo('?facet=home')();
  await settle();
  assert.deepStrictEqual(blockIds(env), ['chores']);
  assert.ok(env.viewUrls().some((read) => read.endsWith('/view?facet=home')));
  env.view = two([activity(), activity({ id: 'put-away', hidden: true })]);
  await env.click(toggle);
  assert.ok(env.viewUrls().at(-1).includes('include_hidden=1'));
});

test('a facet the next day does not have shows the whole day, and leaves the address', async () => {
  const env = await createPage({ items: [activity()], url: `https://journal.example/app/activities/${DAY}?facet=work` });
  env.views[NEXT_DAY] = { ...view([activity({ id: 'fresh', facet: 'home' })]), facets: [{ name: 'home', count: 1 }] };
  assert.strictEqual(await stepTo(env, NEXT_DAY, '?facet=work'), 'committed');
  await settle();
  assert.strictEqual(env.win.location.search, '');
  assert.deepStrictEqual(blockIds(env), ['fresh']);
});

test('the updating poll goes on past no answer, says nothing, and never redraws a form', async () => {
  const env = await createPage({ items: [activity({ updating: true })] });
  const block = env.doc.querySelector('button.act-block');
  env.failReads(true);
  await env.poll();
  env.failReads(false);
  assert.strictEqual(env.polls(), 1);
  await env.poll();
  assert.strictEqual(env.doc.querySelector('button.act-block'), block, 'a day that has not changed is not redrawn');

  env.view = view([activity({ id: 'done' })]);
  await env.click(env.panel().querySelector('[data-action-edit]'));
  const reads = env.viewReads();
  await env.poll();
  assert.strictEqual(env.viewReads(), reads);
  assert.ok(env.panel().querySelector('[data-edit-form]'));
  await env.click(env.panel().querySelector('[data-form-cancel]'));
  await env.poll();
  assert.deepStrictEqual(blockIds(env), ['done']);
  assert.strictEqual(env.polls(), 0, 'nothing left to follow');
});

test('a change whose read got no answer is read on the return, and a day that is over is not', async () => {
  const env = await createPage({ items: [activity()] });
  let reads = env.viewReads();
  await env.returned();
  assert.strictEqual(env.viewReads(), reads);
  env.failReads(true);
  await env.click(env.panel().querySelector('[data-action-hide]'));
  env.failReads(false);
  assert.strictEqual(env.posts().length, 1);
  env.view = view([activity({ id: 'after' })]);
  await env.returned();
  assert.deepStrictEqual(blockIds(env), ['after']);
  assert.strictEqual(env.posts().length, 1, 'the change is not sent again');
  reads = env.viewReads();
  await env.returned();
  assert.strictEqual(env.viewReads(), reads);
});

test('the view restores its own entry and ignores a popstate for another day', async () => {
  const env = await createPage({ items: [activity()] });
  assert.ok(env.panel().querySelector('[data-action-hide]'));
  env.doc.dispatchEvent({ type: 'keydown', key: 'Escape', preventDefault() {} });
  await settle();
  assert.strictEqual(env.win.location.hash, '');
  assert.strictEqual(env.panel().querySelector('[data-action-hide]'), null);
  env.win.location.hash = '#work/standup';
  env.win.dispatchEvent({ type: 'popstate' });
  await settle();
  assert.ok(env.panel().querySelector('[data-action-hide]'), 'back to this view\'s entry reopens it');

  env.win.history.pushState(null, '', `https://journal.example/app/activities/${NEXT_DAY}#work/standup`);
  env.win.dispatchEvent({ type: 'popstate' });
  await settle();
  assert.ok(env.panel().querySelector('[data-action-hide]'), 'another day is the router\'s, so the selection stays');
  assert.deepStrictEqual(blockIds(env), ['standup']);
});

// Each change this page can make, on the first of two activities: what is there
// before (`start`), what the owner opens and presses, and how the activity reads
// once it was made. `other` is what the second one then has.
const PICTURE = { key: { day: DAY, stream: 'photos', segment: '090000_60', artifact_selector: 'one' }, relation: 'material_reviewed' };
const TWO_ACCOUNTS = () => bodyActivity([{ id: 'standup' }, { id: 'other' }]);
const pressOn = (selector) => (env) => env.click(env.panel().querySelector(selector));
const submit = async (env, selector, name, value) => {
  const form = env.panel().querySelector(selector);
  if (value !== undefined) form.querySelector(`[name="${name}"]`).value = value;
  form.dispatchEvent({ type: 'submit', bubbles: true });
  await settle();
};
const correcting = (answer) => async (env) => {
  await pressOn('[data-action-correct]')(env);
  await pressOn(`[data-correct-answer="${answer}"]`)(env);
};
const ownerEdit = (extra) => ({ kind: 'owner_update', fields: ['title'], position: 0, timestamp: AT, actor: 'owner:update', removable: true, removed: false, ...extra });
const GONE = () => respond(404, { reason_code: 'activity_not_found' });
const CHANGES = {
  hide: {
    press: pressOn('[data-action-hide]'),
    made: { hidden: true, hidden_reason: 'owner' },
    again: true,
  },
  unhide: {
    start: { hidden: true, hidden_reason: 'owner' },
    press: pressOn('[data-action-unhide]'),
    made: { hidden: false, hidden_reason: null },
    again: true,
  },
  'hiding a workout two services recorded': {
    start: TWO_ACCOUNTS(),
    open: pressOn('[data-action-hide]'),
    press: pressOn('[data-hide-group-confirm-btn]'),
    // One hidden account is enough for it to read as hidden.
    made: { hidden: true, hidden_self: true },
    again: true,
    unreadable: true,
  },
  'an edit': {
    form: '[data-edit-form]',
    open: pressOn('[data-action-edit]'),
    press: (env, title = 'a new title') => submit(env, '[data-edit-form]', 'title', title),
    made: { title: 'a new title', edits: [ownerEdit()] },
    kept: (env) => assert.strictEqual(env.panel().querySelector('input[name="title"]').value, 'a new title'),
  },
  'an account of it': {
    form: '[data-account-form]',
    open: correcting('what'),
    press: (env, details = 'what really happened') => submit(env, '[data-account-form]', 'details', details),
    made: { details: 'what really happened', edits: [ownerEdit({ fields: ['details'] })] },
    kept: (env) => assert.strictEqual(env.panel().querySelector('textarea[name="details"]').value, 'what really happened'),
  },
  'saying it was playing': {
    form: '[data-correct-step="playback"]',
    open: correcting('playback'),
    press: pressOn('[data-playback-confirm]'),
    made: { playback: true, edits: [ownerEdit({ fields: ['playback'] })] },
  },
  'who said a line': {
    form: '[data-correct-step="who"]',
    open: async (env) => { await openLines(env); tick(env, 1); },
    press: pressOn('[data-speaker="owner"]'),
    made: { edits: [{ kind: 'owner_lines', lines: 1, position: 0, timestamp: AT }] },
  },
  'taking an edit back': {
    start: { edits: [ownerEdit()] },
    press: pressOn('[data-history-remove="0"]'),
    made: { edits: [ownerEdit({ removable: false, removed: true })] },
  },
  'separating the account a group goes by': {
    start: TWO_ACCOUNTS(),
    open: pressOn('[data-separate="0"]'),
    press: pressOn('[data-separate-yes]'),
    made: bodyActivity([{ id: 'standup' }]),
  },
  'taking a picture off': {
    start: { media: [PICTURE], removed_media: [] },
    press: pressOn('[data-media-remove="0"]'),
    made: { media: [], removed_media: [PICTURE] },
    again: true,
  },
  'putting a picture back': {
    start: { media: [], removed_media: [PICTURE] },
    press: pressOn('[data-media-restore="0"]'),
    made: { media: [PICTURE], removed_media: [] },
    again: true,
  },
  'moving a picture': {
    start: { media: [PICTURE], removed_media: [] },
    open: pressOn('[data-media-move="0"]'),
    press: pressOn('[data-media-move-id="review"]'),
    made: { media: [], removed_media: [PICTURE] },
    other: { media: [PICTURE] },
    refuse: () => respond(400, { error: 'invalid_target' }),
  },
  'undoing a move': {
    start: { media: [PICTURE], removed_media: [] },
    open: async (env) => {
      await pressOn('[data-media-move="0"]')(env);
      env.view = view([activity({ media: [], removed_media: [PICTURE] }), activity({ ...REVIEW, media: [PICTURE] })]);
      await pressOn('[data-media-move-id="review"]')(env);
    },
    press: pressOn('[data-media-undo]'),
    made: { media: [PICTURE], removed_media: [] },
    refuse: () => respond(400, { error: 'invalid_target' }),
  },
};
const REVIEW = { id: 'review', title: 'Review', start_min: 700, end_min: 715, start: '11:40', end: '11:55' };

// The last is what the journal says to a request that reaches it a second time
// under one name: the first may have done its work (change_once.rs).
const LOST = [
  () => respond(500, { reason_code: 'internal_error' }),
  () => { throw new TypeError('offline'); },
  () => new Response('{"reason_code":"change_already_taken"}', { status: 500, headers: { 'Content-Type': 'application/json; solstone-change=taken' } }),
];

// What the owner can read: no hidden element. An escaped apostrophe stays as it
// was written here.
const read = (el) => (el.hidden ? '' : el._text + el.children.map(read).join('')).replaceAll('&#39;', "'");
const says = (env, state) => read(env.doc.body).includes(env.win.SolWrites.unsettledText(state));
const alerts = (env) => env.panel().querySelectorAll('[role="alert"]').map(read).filter(Boolean);
// Said without the two elements: printing one prints the whole page.
const same = (one, other, what) => assert.ok(one === other, what || 'the same element');
const warnings = (env) => env.notices.filter((notice) => notice.icon === 'triangle-alert');

// The page with everything ready for the press. `env.answer` answers it, and
// `env.make()` makes the change in the journal.
async function readyTo(change, answer) {
  const env = await createPage({
    items: [activity({ ...change.start }), activity(REVIEW)],
    transcripts: { '100000_300': SPOKEN },
    post: (record) => env.answer(record),
  });
  env.answer = () => respond(200, {});
  env.make = () => { env.view = view([activity({ ...change.start, ...change.made }), activity({ ...REVIEW, ...change.other })]); };
  await change.open?.(env);
  const before = env.posts().length;
  env.sent = () => env.posts().slice(before);
  env.notices.length = 0;
  if (answer) env.answer = answer;
  else env.answer = () => new Promise((resolve) => { env.reply = async (response) => { resolve(response); await settle(); }; });
  return env;
}

// Opens the edit form of an activity, over whatever is open, and types in it.
async function typeOn(env, id) {
  const cancel = env.panel().querySelector('[data-form-cancel]');
  if (cancel) await env.click(cancel);
  if (id !== 'standup') await env.click(env.doc.querySelector(`button.act-block[data-id="${id}"]`));
  if (env.panel().querySelector('[data-correct-step]')) env.doc.dispatchEvent({ type: 'keydown', key: 'Escape', preventDefault() {} });
  await settle();
  await pressOn('[data-action-edit]')(env);
  const form = env.panel().querySelector('[data-edit-form]');
  const box = form.querySelector('textarea[name="description"]');
  box.value = 'typed since';
  form.dispatchEvent({ type: 'input' });
  box.focus();
  return () => {
    same(env.panel().querySelector('[data-edit-form]'), form, 'the form is the one being typed in');
    assert.strictEqual(form.querySelector('textarea[name="description"]').value, 'typed since');
    same(env.doc.activeElement, box, 'and the focus');
    assert.deepStrictEqual(alerts(env), []);
  };
}

for (const [name, change] of Object.entries(CHANGES)) {
  const refuse = change.refuse || GONE;

  test(`${name}: saved, then an error or no reply, is shown as saved and sent once`, async () => {
    for (const lost of LOST) {
      const env = await readyTo(change, () => { env.make(); return lost(); });
      await change.press(env);
      await settle();
      assert.strictEqual(env.sent().length, 1);
      // What a read can't tell for sure isn't claimed.
      assert.strictEqual(says(env, 'unconfirmed'), Boolean(change.unreadable));
      assert.strictEqual(warnings(env).length, 0);
      if (change.form) assert.ok(!env.panel().querySelector(change.form));
    }
  });

  test(`${name}: an error the journal can't speak for is said as one, and pressing again asks first`, async () => {
    const env = await readyTo(change, LOST[0]);
    await change.press(env);
    await settle();
    assert.ok(says(env, 'unconfirmed'));
    change.kept?.(env);
    await change.press(env);
    await settle();
    // A value set twice is set once; anything else goes again only on a yes.
    assert.strictEqual(env.sent().length, change.again ? 2 : 1);
    assert.strictEqual(env.questions.length, change.again ? 0 : 1);
  });

  test(`${name}: a refusal says nothing changed, and one press sends one`, async () => {
    const env = await readyTo(change);
    await change.press(env);
    await change.press(env);
    assert.strictEqual(env.sent().length, 1);
    const reads = env.viewReads();
    await env.reply(refuse());
    assert.ok(!says(env, 'unconfirmed'));
    assert.ok(alerts(env).length);
    assert.strictEqual(env.viewReads(), reads, 'and it needs no read to say so');
    change.kept?.(env);
    await change.press(env);
    assert.strictEqual(env.sent().length, 2, 'the control can be used again');
  });

  // A hidden activity has no form to open.
  for (const id of change.start?.hidden ? ['review'] : ['review', 'standup']) {
    test(`${name}: an answer that comes while ${id === 'review' ? 'another' : 'the same'} activity is being edited leaves that form alone`, async () => {
      for (const [answer, said] of [[() => respond(200, {}), 0], [LOST[0], 1], [refuse, 1]]) {
        const env = await readyTo(change);
        await change.press(env);
        env.agrees = true; // to leave words that have no answer yet
        const untouched = await typeOn(env, id);
        if (!said) env.make();
        const reads = env.viewReads();
        await env.reply(answer());
        untouched();
        assert.strictEqual(env.sent().length, 1);
        assert.strictEqual(warnings(env).length, said);
        warnings(env).forEach((notice) => assert.strictEqual(notice.action, `/app/activities/${DAY}#work/standup`));
        if (said) continue;
        assert.strictEqual(env.viewReads(), reads, 'the read waits for the form');
        await pressOn('[data-form-cancel]')(env);
        assert.strictEqual(env.viewReads(), reads + 1);
        assert.deepStrictEqual(alerts(env), []);
      }
    });
  }

  test(`${name}: an answer that comes after the page said it couldn't tell is told`, async () => {
    for (const answer of [() => respond(200, {}), refuse]) {
      const env = await readyTo(change);
      await change.press(env);
      await env.pass(61000);
      assert.ok(says(env, 'unconfirmed'));
      if (answer !== refuse) env.make();
      const reads = env.viewReads();
      await env.reply(answer());
      assert.ok(!says(env, 'unconfirmed'));
      assert.strictEqual(alerts(env).length > 0, answer === refuse);
      assert.strictEqual(env.viewReads() > reads, answer !== refuse);
      if (change.form) assert.strictEqual(env.panel().querySelector(change.form) === null, answer !== refuse);
    }
  });

  test(`${name}: a lock while it's on its way leaves its control usable, whatever was answered behind it`, async () => {
    for (const answered of [true, false]) {
      const env = await readyTo(change);
      await change.press(env);
      env.win.SolWrites.lock();
      if (answered) {
        env.make();
        await env.reply(respond(200, {}));
      }
      env.win.dispatchEvent({ type: 'sol-dashboard-unlocked' });
      await settle();
      assert.strictEqual(env.sent().length, 1);
      assert.ok(says(env, 'unconfirmed'));
      const stuck = env.panel().querySelectorAll('button').filter((el) => el.disabled && !el.hasAttribute('aria-current'));
      assert.strictEqual(stuck.length, 0);
      if (change.form) assert.ok(env.panel().querySelector(change.form));
    }
  });
}

for (const [name, field, from] of [['an edit', 'title', 'Standup'], ['an account of it', 'details', '']]) {
  const change = CHANGES[name];

  test(`${name}: what is typed after the press outlives the answer, and is sent next`, async () => {
    // Even the first words again: the journal has the others by now.
    for (const newer of ['newer words', from]) {
      const env = await readyTo(change);
      await change.press(env);
      const form = env.panel().querySelector(change.form);
      const box = form.querySelector(`[name="${field}"]`);
      box.value = newer;
      form.dispatchEvent({ type: 'input' });
      box.focus();
      env.make();
      const reads = env.viewReads();
      await env.reply(respond(200, {}));
      same(env.panel().querySelector(change.form), form);
      assert.strictEqual(box.value, newer);
      same(env.doc.activeElement, box);
      assert.deepStrictEqual(alerts(env), []);
      assert.strictEqual(env.viewReads(), reads);
      await change.press(env, newer);
      assert.strictEqual(env.questions.length, 0);
      assert.deepStrictEqual(env.sent().at(-1).body, { patch: { [field]: newer } });
      assert.strictEqual(env.sent().length, 2);
    }
  });

  test(`${name}: trying again takes back what was said about the last try`, async () => {
    const env = await readyTo(change, LOST[0]);
    env.win.SolQuestion.ask = async () => true;
    await change.press(env);
    assert.ok(says(env, 'unconfirmed'));
    env.answer = () => new Promise(() => {});
    await change.press(env);
    assert.strictEqual(env.sent().length, 2);
    assert.deepStrictEqual(alerts(env), []);
  });
}

test('lines ticked after the press stay ticked when the answer comes', async () => {
  const change = CHANGES['who said a line'];
  const env = await readyTo(change);
  await change.press(env);
  tick(env, 2);
  const step = env.panel().querySelector(change.form);
  await env.reply(respond(200, {}));
  same(env.panel().querySelector(change.form), step);
  const line = (n) => env.panel().querySelector(`[data-line-key="room|100000_300|audio|${n}"]`);
  assert.ok(line(2).checked);
  assert.ok(!line(1).checked, 'the one that was saved is done with');
  assert.strictEqual(env.panel().querySelector('[data-speaker="owner"]').disabled, false);
});

test('a second correction of lines that never landed is not taken for the first', async () => {
  const change = CHANGES['who said a line'];
  const env = await readyTo(change);
  await change.press(env);
  tick(env, 2);
  env.make();
  await env.reply(respond(200, {}));
  env.answer = LOST[0];
  await change.press(env);
  assert.strictEqual(env.sent().length, 2);
  assert.ok(says(env, 'unconfirmed'));
  assert.ok(env.panel().querySelector('[data-line-key="room|100000_300|audio|2"]').checked, 'what was ticked stays');
});

test('a line put right again before the first answer is not taken for the first', async () => {
  const change = CHANGES['who said a line'];
  const env = await readyTo(change);
  await change.press(env);
  const first = env.reply;
  env.answer = LOST[0];
  await pressOn('[data-speaker="unknown"]')(env);
  assert.strictEqual(env.place().state.form.ticked.length, 1, 'the second waits, and would go with the view');
  env.make();
  await first(respond(200, {}));
  await settle();
  assert.strictEqual(env.sent().length, 2);
  assert.ok(says(env, 'unconfirmed'), 'the day only shows the first');
  assert.ok(env.panel().querySelector('[data-line-key="room|100000_300|audio|1"]').checked);
});

test('a correction of lines that was refused doesn\'t put the next one in doubt', async () => {
  const change = CHANGES['who said a line'];
  const env = await readyTo(change);
  await change.press(env);
  await env.reply(respond(409, { reason_code: 'owner_line_not_found' }));
  assert.ok(!says(env, 'unconfirmed'));
  env.answer = () => { env.make(); return LOST[0](); };
  await change.press(env);
  assert.strictEqual(env.sent().length, 2);
  assert.ok(!says(env, 'unconfirmed'));
  assert.ok(!env.panel().querySelector(change.form), 'it was saved, so the form is done');
});

test('a day read from before a picture was taken off doesn\'t bring it back', async () => {
  const change = CHANGES['taking a picture off'];
  const env = await readyTo(change);
  env.holdReads();
  const back = env.click(env.doc.querySelector('.act-scope-option[data-facet="work"]'));
  env.passReads();
  env.make();
  env.answer = () => respond(200, change.made);
  await change.press(env);
  await env.releaseReads();
  await back;
  assert.ok(!env.panel().querySelector('[data-media-remove="0"]'));
  assert.deepStrictEqual(alerts(env), []);
});

test('two pictures taken off at once are each told about', async () => {
  const other = { ...PICTURE, key: { ...PICTURE.key, segment: '093000_60' } };
  const change = { ...CHANGES['taking a picture off'], start: { media: [PICTURE, other], removed_media: [] } };
  const env = await readyTo(change);
  const replies = [];
  env.answer = () => new Promise((resolve) => { replies.push(resolve); });
  await pressOn('[data-media-remove="0"]')(env);
  await pressOn('[data-media-remove="1"]')(env);
  assert.strictEqual(env.sent().length, 2);
  replies[0](GONE());
  await settle();
  assert.strictEqual(alerts(env).length, 1, 'the first was refused');
});

test('a change nobody can tell of is looked for on the return, on a day that is over too', async () => {
  const env = await readyTo(CHANGES.hide);
  await CHANGES.hide.press(env);
  env.win.SolWrites.lock();
  env.make();
  env.win.dispatchEvent({ type: 'sol-dashboard-unlocked' });
  await settle();
  assert.ok(says(env, 'unconfirmed'));
  const reads = env.viewReads();
  await env.returned();
  assert.strictEqual(env.viewReads(), reads + 1);
});

test('a move that only a read shows doesn\'t give the source the pictures of the target', async () => {
  const change = CHANGES['moving a picture'];
  const theirs = { ...PICTURE, key: { ...PICTURE.key, artifact_selector: 'theirs' } };
  const env = await readyTo({ ...change, other: { media: [PICTURE, theirs] } }, () => { env.make(); return LOST[0](); });
  // The read that shows it is answered, and the one of the day isn't.
  env.failReadsAfter(1);
  await change.press(env);
  await settle();
  assert.ok(!says(env, 'unconfirmed'));
  await env.click(env.doc.querySelector('button.act-block[data-id="review"]'));
  await env.click(env.doc.querySelector('button.act-block[data-id="standup"]'));
  assert.strictEqual(env.panel().querySelectorAll('[data-media-key]').length, 1);
});

test('a picture undone from its notice goes back on its own day', async () => {
  const env = await readyTo(CHANGES['taking a picture off'], () => respond(200, { media: [], removed_media: [PICTURE] }));
  await CHANGES['taking a picture off'].press(env);
  const undo = env.notices.at(-1).buttons[0].onClick;
  env.views[NEXT_DAY] = view([activity({ title: 'the next day' })]);
  await stepTo(env, NEXT_DAY);
  undo();
  await settle();
  assert.ok(env.sent().at(-1).url.startsWith(`/app/activities/api/day/${DAY}/record/standup/media/restore`));
});

test('a change that ends unconfirmed on a day the owner has left is said over the day they are on', async () => {
  let answer;
  const env = await createPage({
    items: [activity()],
    post: () => new Promise((resolve) => { answer = () => resolve(respond(500, { reason_code: 'internal_error' })); }),
  });
  await env.click(env.panel().querySelector('[data-action-hide]'));
  env.views[NEXT_DAY] = view([activity({ id: 'fresh' })]);
  await stepTo(env, NEXT_DAY);
  answer();
  await settle();
  const [notice] = env.notices;
  assert.strictEqual(notice.title, env.win.SolWrites.unsettledText('unconfirmed'));
  assert.strictEqual(notice.action, `/app/activities/${DAY}#work/standup`);
  assert.deepStrictEqual(blockIds(env), ['fresh']);
});

test('an open form outlives another way of seeing the day, a turned screen and a return', async () => {
  const today = '20261031';
  const env = await createPage({ items: [], views: { [today]: view([activity(), activity(REVIEW)]) }, url: `https://journal.example/app/activities/${today}#work/standup` });
  for (const open of [CHANGES['an edit'], CHANGES['an account of it']]) {
    await open.open(env);
    const form = env.panel().querySelector(open.form);
    const box = form.querySelector('[name="details"]');
    box.value = 'typed';
    box.focus();
    const stays = () => {
      same(env.panel().querySelector(open.form), form);
      assert.strictEqual(box.value, 'typed');
      same(env.doc.activeElement, box);
    };
    await env.click(env.doc.querySelector('[data-toggle-hidden]'));
    stays();
    await env.click(env.doc.querySelector('.act-scope-option[data-facet="work"]'));
    stays();
    env.turned();
    stays();
    env.views[today] = view([activity({ title: open.form }), activity(REVIEW)]);
    const reads = env.viewReads();
    await env.returned();
    stays();
    assert.strictEqual(env.viewReads(), reads);
    const cancel = env.panel().querySelector('[data-form-cancel]');
    env.agrees = true;
    if (cancel) await env.click(cancel);
    else await escape(env);
    assert.strictEqual(env.viewReads(), reads + 1, 'the read that waited is made');
    assert.ok(read(env.panel()).includes(open.form));
  }
});

test('a quiet read leaves a panel it has nothing new for, and keeps the owner\'s place in one it has', async () => {
  const start = { media: [PICTURE], removed_media: [{ ...PICTURE, key: { ...PICTURE.key, artifact_selector: 'two' } }] };
  const items = (extra, review) => [activity({ ...start, ...extra }), activity({ ...REVIEW, updating: true, ...review }),
    ...Array.from({ length: 9 }, (_, i) => activity({ id: `more-${i}` }))];
  const env = await createPage({ items: items() });
  const box = env.panel().querySelector('.act-panel-scroll');
  env.view = view(items({}, { title: 'a new name' }));
  await env.poll();
  assert.ok(env.doc.querySelector('button.act-block[data-id="review"]').textContent.includes('a new name'));
  same(env.panel().querySelector('.act-panel-scroll'), box);

  await pressOn('[data-media-move="0"]')(env);
  const before = env.panel().querySelector('.act-panel-scroll');
  before.scrollTop = 120;
  const removed = before.querySelector('[data-media-removed]');
  removed.open = true;
  removed.dispatchEvent({ type: 'toggle' });
  const filter = before.querySelector('#act-media-move-filter');
  filter.focus();
  filter.value = 'garden plan';
  filter.setSelectionRange(7, 11, 'backward');
  filter.dispatchEvent({ type: 'input', bubbles: true });
  const populated = env.panel().querySelector('#act-media-move-filter');
  populated.focus();
  populated.setSelectionRange(7, 11, 'backward');
  env.view = view(items({ title: 'thought again' }));
  await env.poll();
  const after = env.panel().querySelector('.act-panel-scroll');
  assert.ok(after !== before);
  assert.strictEqual(after.scrollTop, 120);
  assert.ok(after.querySelector('[data-media-removed]').open);
  same(env.doc.activeElement, after.querySelector('#act-media-move-filter'));
  const active = env.doc.activeElement;
  assert.deepStrictEqual([active.value, active.selectionStart, active.selectionEnd, active.selectionDirection],
    ['garden plan', 7, 11, 'backward']);
});

test('back to another activity closes a correction of the last one', async () => {
  const env = await createPage({ items: [activity(), activity(REVIEW)] });
  await CHANGES['an account of it'].open(env);
  env.win.location.hash = '#work/review';
  env.win.dispatchEvent({ type: 'popstate' });
  await settle();
  assert.ok(!env.panel().querySelector('[data-correct-step]'));
  assert.ok(env.panel().querySelector('.act-panel-title').textContent.includes('Review'));
});

test('an activity opened from the keyboard takes focus, and Escape gives it back', async () => {
  const env = await createPage({ items: [activity(), activity(REVIEW)] });
  const review = () => env.doc.querySelector('button.act-block[data-id="review"]');
  const press = async (detail) => {
    review().focus();
    review().dispatchEvent({ type: 'click', bubbles: true, detail });
    await settle();
    assert.ok(env.panel().querySelector('.act-panel-title').textContent.includes('Review'));
  };
  await press(0);
  same(env.doc.activeElement, env.panel());
  env.doc.dispatchEvent({ type: 'keydown', key: 'Escape', preventDefault() {} });
  await settle();
  same(env.doc.activeElement, review());
  await press(1);
  same(env.doc.activeElement, review(), 'the mouse leaves it on what was pressed');
});

test('Escape goes back to the activity in the facet it was opened from', async () => {
  const env = await createPage({ items: [activity(), activity({ facet: 'home' })] });
  const inHome = () => env.doc.querySelector('button.act-block[data-id="standup"][data-facet="home"]');
  assert.ok(inHome());
  inHome().focus();
  inHome().dispatchEvent({ type: 'click', bubbles: true, detail: 0 });
  await settle();
  same(env.doc.activeElement, env.panel());
  env.doc.dispatchEvent({ type: 'keydown', key: 'Escape', preventDefault() {} });
  await settle();
  same(env.doc.activeElement, inHome());
});

test('closing a link whose activity is gone puts focus on the heading, and never on another one with its id', async () => {
  const closers = {
    escape: async (env) => { env.doc.dispatchEvent({ type: 'keydown', key: 'Escape', preventDefault() {} }); await settle(); },
    close: (env) => env.click(env.panel().querySelector('[data-close-sheet]')),
    day: (env) => env.click(env.panel().querySelector('[data-linked-day]')),
  };
  const url = `${LIST}#work/standup/room`;
  for (const narrow of [false, true]) {
    for (const [how, close] of Object.entries(closers)) {
      if (how === 'close' && !narrow) continue;
      for (const [what, items] of [['another', [activity({ effective_stream: 'desk' })]], ['none', [activity(REVIEW)]], ['its own', [activity({ effective_stream: 'room' })]]]) {
        if (what === 'its own' && how === 'day') continue;
        const label = `${what}, ${how}${narrow ? ', on a phone' : ''}`;
        const env = await createPage({ items, url, narrow });
        env.panel().focus();
        await close(env);
        const at = env.doc.activeElement;
        if (what === 'its own') same(at, env.doc.querySelector('button.act-block[data-id="standup"]'), label);
        else same(at, env.doc.querySelector('.page-title'), label);
        assert.strictEqual(env.win.location.hash, '', label);
      }
    }
  }
  // One the list left out is still on show when its own look fails. By then the list has
  // another one with its id.
  const { whole, ...page } = leftOut({ muted: true, item: { updating: true, effective_stream: 'room' }, at: '#home/chores/room' });
  const late = await createPage({ ...page, whole });
  late.view = view([activity(), activity({ id: 'chores', facet: 'home', effective_stream: 'desk', title: 'A walk' })]);
  late.failReadsAfter(1);
  await late.poll();
  assert.ok(late.doc.querySelector('button.act-block[data-id="chores"]'));
  assert.ok(read(late.panel()).includes('Chores'));
  late.panel().focus();
  await closers.escape(late);
  same(late.doc.activeElement, late.doc.querySelector('.page-title'), 'one the list left out');
  // It isn't taken from where the owner has put it.
  const env = await createPage({ items: [activity({ effective_stream: 'desk' })], url });
  const scope = env.doc.querySelector('[data-scope-btn]');
  scope.focus();
  await closers.escape(env);
  same(env.doc.activeElement, scope);
});

test('on a phone, Escape gives focus back once the page behind the sheet can take it', async () => {
  const env = await createPage({ items: [activity(), activity(REVIEW)], narrow: true });
  const review = () => env.doc.querySelector('button.act-block[data-id="review"]');
  let behindIsOff = false;
  env.win.ConveyModalLayer = { reconcile() { behindIsOff = false; } };
  const elements = Object.getPrototypeOf(env.panel());
  const { focus } = elements;
  elements.focus = function focusUnlessOff(...args) {
    if (!behindIsOff || env.panel().contains(this)) focus.apply(this, args);
  };
  try {
    review().focus();
    review().dispatchEvent({ type: 'click', bubbles: true, detail: 0 });
    await settle();
    same(env.doc.activeElement, env.panel());
    behindIsOff = true;
    env.doc.dispatchEvent({ type: 'keydown', key: 'Escape', preventDefault() {} });
    await settle();
    same(env.doc.activeElement, review());
  } finally {
    elements.focus = focus;
  }
});

test('an answer doesn\'t take focus from where the owner has gone since', async () => {
  const env = await readyTo(CHANGES.hide);
  await CHANGES.hide.press(env);
  const scope = env.doc.querySelector('[data-scope-btn]');
  scope.focus();
  env.make();
  await env.reply(respond(200, {}));
  same(env.doc.activeElement, scope);
});

test('a quiet read the journal answers with an error says so once, over what was there', async () => {
  const env = await createPage({ items: [activity({ updating: true })] });
  const errors = () => env.doc.querySelectorAll('[data-read-error]');
  env.readStatus = 500;
  await env.poll();
  const [said] = errors();
  assert.ok(said);
  assert.deepStrictEqual(blockIds(env), ['standup']);
  await env.poll();
  same(errors()[0], said);
  env.readStatus = 0;
  await env.poll();
  assert.strictEqual(errors().length, 0);
});

test('another activity opened while a facet is being read stays the open one', async () => {
  const env = await createPage({ items: [activity(), activity(REVIEW)] });
  env.holdReads();
  await env.click(env.doc.querySelector('.act-scope-option[data-facet="work"]'));
  await env.click(env.doc.querySelector('button.act-block[data-id="review"]'));
  await env.releaseReads();
  assert.strictEqual(env.win.location.search, '?facet=work');
  assert.strictEqual(env.win.location.hash, '#work/review');
  assert.strictEqual(env.doc.querySelector('.act-block--selected').getAttribute('data-id'), 'review');
});

test('a facet read from before a change doesn\'t undo it on the page', async () => {
  const env = await createPage({ items: [activity(), activity(REVIEW)] });
  env.holdReads();
  await env.click(env.doc.querySelector('.act-scope-option[data-facet="work"]'));
  env.passReads();
  env.view = view([activity(REVIEW)]);
  await pressOn('[data-action-hide]')(env);
  await env.releaseReads();
  assert.deepStrictEqual(blockIds(env), ['review']);
});

function holdPost() {
  let release;
  const pending = new Promise((resolve) => { release = resolve; });
  return {
    post: () => pending.then(() => respond(200, { ok: true })),
    release,
  };
}

test('a write in flight is not drawn on a day the owner stepped away from', async () => {
  const held = holdPost();
  const env = await createPage({ items: [activity()], post: held.post });
  const reads = env.viewReads();
  await env.click(env.panel().querySelector('[data-action-hide]'));
  assert.strictEqual(env.posts().length, 1);
  assert.ok(env.posts()[0].url.includes(`/day/${DAY}/`));
  env.views[NEXT_DAY] = view([activity({ id: 'fresh' })]);
  await stepTo(env, NEXT_DAY);
  held.release();
  await settle();
  assert.strictEqual(keyed(env.doc, 'hidden-outline'), null);
  assert.deepStrictEqual(blockIds(env), ['fresh']);
  assert.strictEqual(env.viewReads(), reads + 1, 'the write does not read the day it left');
});

test('a write in flight is not drawn after the view is gone', async () => {
  const held = holdPost();
  const env = await createPage({ items: [activity()], post: held.post });
  const reads = env.viewReads();
  await env.click(env.panel().querySelector('[data-action-hide]'));
  assert.strictEqual(env.posts().length, 1);
  env.win.SolViews.dispose();
  held.release();
  await settle();
  assert.strictEqual(env.viewReads(), reads);
  assert.strictEqual(keyed(env.doc, 'hidden-outline'), null);
});

test('an activity made from one photo shows it, opens it, and says its time once', async () => {
  const segments = [{ key: '101500_1', start: '10:15', start_min: 615, seconds: 1, stream: 'photos' }];
  const photo = activity({ id: 'photo', title: 'Photographed a bowl of oranges', start: '10:15', end: '10:15', end_min: null, stream: 'photos', record_stream: 'photos', segments });
  const own_media = {
    key: { day: DAY, stream: 'photos', segment: '101500_1', artifact_selector: 'original.jpg' },
    day: DAY, stream: 'photos', segment: '101500_1', kind: 'photo', relation: 'artifact_shown', origin: 'auto_rule',
    serve_url: '/photo.jpg', transcript_href: '/app/memories/x', clock_trusted: true, captured_at_iso: `2026-10-29T10:15:00-06:00`,
    alt: 'oranges', caption: 'oranges in a blue bowl',
  };
  let answer;
  const record = `/app/activities/api/day/${DAY}/record/photo?facet=work`;
  const env = await createPage({
    items: [photo, activity()], narrow: true, url: `https://journal.example/app/activities/${DAY}#work/photo`,
    records: { [record]: new Promise((resolve) => { answer = resolve; }) },
  });
  assert.ok(env.panel().querySelector('.act-own-picture'), 'its place is held');
  assert.strictEqual(env.panel().querySelector('[data-own-picture]'), null);
  answer({ own_media });
  await settle();
  const button = env.panel().querySelector('[data-own-picture]');
  assert.strictEqual(button.querySelector('img').getAttribute('src'), '/photo.jpg');
  const times = env.panel().textContent.match(/10:15/g);
  assert.strictEqual(times.length, 1, env.panel().textContent);
  await env.click(button);
  const viewer = env.doc.getElementById('dashboard-lock-photo');
  assert.ok(viewer.textContent.includes('oranges in a blue bowl'));
  assert.strictEqual(viewer.querySelector('[data-media-viewer-remove]'), null, 'it is the activity itself');
  assert.strictEqual(env.requests.filter(({ url }) => url === record).length, 1);
});

test('a photo is asked for again with each read of its day, and after the day was left', async () => {
  const segments = [{ key: '101500_1', start: '10:15', start_min: 615, seconds: 1, stream: 'photos' }];
  const photo = activity({ id: 'photo', stream: 'photos', record_stream: 'photos', segments, updating: true });
  const own_media = { day: DAY, kind: 'photo', serve_url: '/photo.jpg', alt: 'oranges' };
  const record = `/app/activities/api/day/${DAY}/record/photo?facet=work`;
  const records = { [record]: { own_media } };
  const env = await createPage({ items: [photo], url: `https://journal.example/app/activities/${DAY}#work/photo`, records, views: { [DAY]: view([photo]), [NEXT_DAY]: view([activity({ id: 'fresh' })]) } });
  await settle();
  const shown = () => env.panel().querySelector('.act-own-picture');
  assert.ok(shown().matches('[data-own-picture]'));
  // Made private since.
  records[record] = {};
  await env.poll();
  assert.strictEqual(shown(), null);
  // Seeing the day another way asks too.
  records[record] = { own_media };
  await env.poll();
  assert.ok(shown());
  records[record] = {};
  await env.click(env.doc.querySelector('[data-toggle-hidden]'));
  assert.strictEqual(shown(), null);
  // Shared again while another day was open.
  assert.strictEqual(await stepTo(env, NEXT_DAY), 'committed');
  records[record] = { own_media };
  assert.strictEqual(await stepTo(env, DAY, '#work/photo'), 'committed');
  await settle();
  assert.ok(shown().matches('[data-own-picture]'));
  // Under a form the way to look at it stays.
  await env.click(env.panel().querySelector('[data-action-edit]'));
  assert.ok(env.panel().querySelector('[data-evidence] [data-look="moment"]'));
});

test('an activity whose photo is gone holds no place for it', async () => {
  const segments = [{ key: '101500_1', start: '10:15', start_min: 615, seconds: 1, stream: 'photos' }];
  const env = await createPage({
    items: [activity({ id: 'photo', stream: 'photos', record_stream: 'photos', segments })],
    url: `https://journal.example/app/activities/${DAY}#work/photo`,
    records: { [`/app/activities/api/day/${DAY}/record/photo?facet=work`]: {} },
  });
  await settle();
  assert.strictEqual(env.panel().querySelector('.act-own-picture'), null);
  assert.ok(env.panel().querySelector('[data-evidence] a').getAttribute('href').includes('stream=photos#101500_1'));
});

test('activity media strip renders, removes with owner header and undo, moves, respects hidden read-only and dashboard lock', async () => {
  const stillKey = { day: DAY, stream: 'photos', segment: '101500_1', artifact_selector: 'original.jpg' };
  const sampleMedia = {
    key: stillKey,
    day: DAY,
    stream: 'photos',
    segment: '101500_1',
    kind: 'photo',
    artifact_selector: 'original.jpg',
    relation: 'material_reviewed',
    origin: 'auto_talent',
    rank: 1,
    serve_url: `/app/transcripts/api/serve_file/${DAY}/photos/101500_1/original.jpg`,
    transcript_href: `/app/memories/${DAY}?stream=photos#101500_1`,
    captured_at_utc: null,
    captured_at_iso: null,
    clock_trusted: false,
    alt: 'whiteboard sketch',
    caption: 'whiteboard sketch'
  };
  const primary = activity({
    id: 'act-1',
    title: 'morning review',
    span_start_utc: 1700000000,
    span_end_utc: 1700003600,
    media: [sampleMedia],
    removed_media: []
  });
  const rival = activity({
    id: 'act-2',
    title: 'afternoon sync',
    start: '13:00',
    end: '14:00',
    span_start_utc: 1700010000,
    span_end_utc: 1700013600
  });
  let failNext = false;
  // What it answers is what the day then holds.
  const made = ({ target_title, ...pictures }) => {
    Object.assign(primary, pictures);
    return respond(200, { ...pictures, target_title });
  };
  const env = await createPage({
    items: [primary, rival], narrow: true,
    url: `https://journal.example/app/activities/${DAY}#work/act-1`,
    post: async (req) => {
      if (failNext) {
        failNext = false;
        return respond(500, { error: 'server rejected' });
      }
      if (req.url.includes('/media/remove')) {
        return made({ media: [], removed_media: [{ ...sampleMedia, timestamp: '2026-11-15T12:00:00Z' }] });
      }
      if (req.url.includes('/media/restore')) {
        return made({ media: [{ ...sampleMedia, origin: 'owner' }], removed_media: [] });
      }
      if (req.url.includes('/media/move')) {
        return made({ media: [], removed_media: [{ ...sampleMedia, moved_to: { facet: 'work', day: DAY, id: 'act-2', title: 'afternoon sync' }, timestamp: '2026-11-15T12:05:00Z' }], target_title: 'afternoon sync' });
      }
      return respond(200, {});
    }
  });

  // Undated material_reviewed must NOT render "from earlier" cue.
  const section = env.panel().querySelector('[data-activity-media]');
  assert.ok(section, 'media section rendered');
  assert.strictEqual(section.querySelector('[data-media-cue]'), null, 'undated material_reviewed omits earlier cue');

  // The original stays inside the dialog, and a lock restores the fitted view.
  env.win.solDashboardLock = { enabled: false };
  await env.click(section.querySelector('[data-media-open="0"]'));
  const dlg = env.doc.querySelector('#dashboard-lock-photo');
  assert.ok(dlg, 'in-page viewer dialog opened');
  const frame = dlg.querySelector('.act-media-frame');
  const size = dlg.querySelector('[data-media-size]');
  await env.click(size);
  assert.ok(frame.classList.contains('is-full'));
  assert.ok(env.panel().querySelector('[data-activity-media]'), 'the sheet stays open behind the viewer');
  await env.click(size);
  assert.ok(!frame.classList.contains('is-full'));
  await env.click(size);
  size.focus();
  env.win.solDashboardLock = { enabled: true };
  env.win.dispatchEvent({ type: 'sol-dashboard-policy' });
  assert.ok(env.doc.activeElement === dlg.querySelector('[data-media-viewer-close]'));
  assert.strictEqual(dlg.querySelector('[data-media-size]'), null);
  assert.ok(!frame.classList.contains('is-full'));
  await env.click(dlg.querySelector('[data-media-viewer-close]'));

  // Error on remove surfaces role="alert" without dropping the card.
  failNext = true;
  await env.click(env.panel().querySelector('[data-media-remove="0"]'));
  await settle();
  assert.ok(env.panel().querySelector('[data-media-error][role="alert"]'), 'error alert displayed');
  assert.ok(env.panel().querySelector('[data-media-open="0"]'), 'card preserved on failed remove');

  // Successful remove sends x-solstone-actor: owner and facet query, shows role="status" undo.
  await env.click(env.panel().querySelector('[data-media-remove="0"]'));
  await settle();
  const remPost = env.posts().find(p => p.url.includes('/media/remove') && p.url.includes('facet='));
  assert.ok(remPost, 'remove POST dispatched with facet');
  assert.strictEqual(remPost.actor, 'owner');
  assert.strictEqual(env.panel().querySelector('[data-media-error]'), null, 'no error after successful remove');
  assert.ok(env.panel().querySelector('[data-media-notice][role="status"]'), 'inline status receipt displayed');
  assert.ok(env.panel().querySelector('[data-media-undo]'), 'undo control rendered');

  // Undo restores via /media/restore.
  await env.click(env.panel().querySelector('[data-media-undo]'));
  await settle();
  assert.ok(env.posts().some(p => p.url.includes('/media/restore')), 'restore POST dispatched');
  assert.ok(env.panel().querySelector('[data-media-cue]'), 'restored owner-pinned link shows cue');

  // Move picker dispatches /media/move with target coordinate.
  await env.click(env.panel().querySelector('[data-media-move="0"]'));
  const moveOpt = env.panel().querySelector('[data-media-move-id="act-2"]');
  assert.ok(moveOpt, 'rival activity listed in move picker');
  await env.click(moveOpt);
  await settle();
  assert.ok(env.posts().some(p => p.url.includes('/media/move')), 'move POST dispatched');

  // Hidden activity renders media strictly read-only (no remove/move buttons).
  const hiddenEnv = await createPage({
    items: [activity({ id: 'act-h', hidden: true, media: [sampleMedia] })],
    url: `https://journal.example/app/activities/${DAY}#work/act-h`
  });
  const hSection = hiddenEnv.panel().querySelector('[data-activity-media]');
  assert.ok(hSection, 'hidden item still renders media viewer');
  assert.strictEqual(hSection.querySelector('[data-media-remove="0"]'), null, 'no remove on hidden');
  assert.strictEqual(hSection.querySelector('[data-media-move="0"]'), null, 'no move on hidden');
});

const AFTERNOON = {
  start_min: 840, end_min: 900, start: '14:00', end: '15:00',
  segments: [{ key: '140000_300', start: '14:00', start_min: 840, seconds: 300, stream: 'room' }],
  edits: [{ kind: 'owner_update', fields: ['description'], timestamp: '2026-10-30T16:05:00Z', actor: 'owner:update', note: null, position: 0, removable: true, removed: false }],
};
const clocks = (env) => [
  env.panel().querySelector('.act-panel-time').textContent,
  env.doc.querySelectorAll('.act-time-label').map((el) => el.textContent),
  env.panel().textContent,
];

// The owner leaves by the menu, and comes back by it.
async function typeIn(env, name, value) {
  const field = env.panel().querySelector(`[name="${name}"]`);
  assert.ok(field, name);
  field.value = value;
  field.dispatchEvent({ type: 'input', bubbles: true });
  await settle();
}
const typedNow = (env, name) => env.panel().querySelector(`[name="${name}"]`)?.value;

test('returning to an edit keeps the selection only over the same words', async () => {
  const env = await createPage({ items: [activity()] });
  await env.click(env.panel().querySelector('[data-action-edit]'));
  const field = page => page.panel().querySelector('[name="description"]');
  const box = field(env);
  box.focus();
  box.dispatchEvent({ type: 'focusin', bubbles: true });
  for (const range of [[1, 1, 'none'], [1, 5, 'backward']]) {
    box.setSelectionRange(...range);
    const restored = field(await createPage({ items: [activity()], place: env.place() }));
    assert.deepStrictEqual([restored.selectionStart, restored.selectionEnd, restored.selectionDirection], range);
  }
  const fresh = field(await createPage({ items: [activity({ description: 'other words' })], place: env.place() }));
  assert.strictEqual(fresh.value, 'other words');
  assert.strictEqual(fresh.selectionStart, fresh.selectionEnd);
});

test('an edit left open comes back with what was typed, over what the journal has now', async () => {
  const env = await createPage({ items: [activity()] });
  assert.ok(!env.place().unfinished);
  await env.click(env.panel().querySelector('[data-action-edit]'));
  assert.ok(!env.place().unfinished, 'nothing is typed yet');
  await typeIn(env, 'title', 'the vendor call');
  const place = env.place();
  assert.strictEqual(place.unfinished, true);
  assert.strictEqual(place.href, undefined, 'an open activity is left at its own address');
  const back = await createPage({ items: [activity({ description: 'found again' })], place });
  assert.deepStrictEqual([typedNow(back, 'title'), typedNow(back, 'description')], ['the vendor call', 'found again']);
  assert.ok(!keyed(back.panel(), 'journal-now'));
  assert.notStrictEqual(back.doc.activeElement?.getAttribute?.('name'), 'title', 'focus is for the shell to put back');
  assert.deepStrictEqual(back.posts(), []);
  assert.strictEqual(back.place().unfinished, true, 'and it can be left again');
  await submit(back, '[data-edit-form]', 'title', 'the vendor call');
  assert.deepStrictEqual(back.posts().map(({ body }) => body.patch), [{ title: 'the vendor call' }]);
});

test('a form that comes back shows the words the journal changed meanwhile, and keeps the owner\'s', async () => {
  const env = await createPage({ items: [activity()] });
  await env.click(env.panel().querySelector('[data-action-edit]'));
  await typeIn(env, 'title', 'the vendor call');
  const back = await createPage({ items: [activity({ title: 'Contract call' })], place: env.place() });
  assert.strictEqual(typedNow(back, 'title'), 'the vendor call');
  assert.ok(keyed(back.panel(), 'journal-now').textContent.includes('Contract call'));
});

test('a form that was sent and saved doesn\'t come back, and one the journal never got does', async () => {
  const env = await createPage({ items: [activity()], post: () => new Promise(() => {}) });
  await env.click(env.panel().querySelector('[data-action-edit]'));
  await submit(env, '[data-edit-form]', 'title', 'the vendor call');
  const place = env.place();
  assert.strictEqual(place.unfinished, true, 'it can still be refused');
  const saved = await createPage({ items: [activity({ title: 'the vendor call' })], place });
  assert.ok(!saved.panel().querySelector('[data-edit-form]'));
  const lost = await createPage({ items: [activity()], place });
  assert.strictEqual(typedNow(lost, 'title'), 'the vendor call');
  assert.deepStrictEqual([...saved.posts(), ...lost.posts()], [], 'and nothing is sent again');
});

test('a save whose answer was lost is done with once the journal has it, after a way back too', async () => {
  const env = await createPage({ items: [activity()], post: LOST[0] });
  await env.click(env.panel().querySelector('[data-action-edit]'));
  await submit(env, '[data-edit-form]', 'title', 'the vendor call');
  assert.ok(says(env, 'unconfirmed'));
  assert.strictEqual(typedNow(env, 'title'), 'the vendor call', 'it stays on the page');
  const back = await createPage({ items: [activity({ title: 'the vendor call' })], place: env.place() });
  assert.ok(!back.panel().querySelector('[data-edit-form]'));
  const lost = await createPage({ items: [activity()], place: env.place() });
  assert.strictEqual(typedNow(lost, 'title'), 'the vendor call');
});

test('lines whose answer was lost stay ticked, and are no loss to leave once they are unticked', async () => {
  const change = CHANGES['who said a line'];
  const env = await readyTo(change, LOST[0]);
  await change.press(env);
  assert.ok(says(env, 'unconfirmed'));
  assert.strictEqual(env.place().state.form.ticked.length, 1);
  assert.strictEqual(env.place().out?.length, 1, 'what they went with is still known');
  tick(env, 2);
  assert.strictEqual(env.place().out, null, 'another line has not gone');
  tick(env, 2, false);
  tick(env, 1, false);
  assert.strictEqual(env.place().unfinished, false);
});

test('an edit counts as on its way only while all of it is', async () => {
  let answer;
  const env = await createPage({ items: [activity()], post: () => new Promise((resolve) => { answer = resolve; }) });
  const left = () => { const { unfinished, out } = env.place(); return [unfinished, env.win.SolWrites.standing(out)]; };
  await env.click(env.panel().querySelector('[data-action-edit]'));
  await typeIn(env, 'title', 'the vendor call');
  assert.deepStrictEqual(left(), [true, null], 'it is only typed');
  await submit(env, '[data-edit-form]', 'title', 'the vendor call');
  assert.deepStrictEqual(left(), [true, 'going']);
  await typeIn(env, 'description', 'and more');
  assert.deepStrictEqual(left(), [true, null], 'that has not gone');
  await typeIn(env, 'description', activity().description || '');
  assert.deepStrictEqual(left(), [true, 'going']);
  await typeIn(env, 'title', 'the other call');
  assert.deepStrictEqual(left(), [true, null], 'nor has the title as it is now');
  await typeIn(env, 'title', 'the vendor call');
  answer(respond(400, {}));
  await settle();
  assert.deepStrictEqual(left(), [true, null], 'the journal did not take it');
});

test('a correction is on its way when its words and its lines both are', async () => {
  const env = await readyTo({});
  await env.click(env.panel().querySelector('[data-action-correct]'));
  await env.click(env.panel().querySelector('[data-correct-answer="what"]'));
  await submit(env, '[data-account-form]', 'details', 'in my own words');
  await env.click(env.panel().querySelector('[data-correct-back]'));
  await env.click(env.panel().querySelector('[data-correct-answer="who"]'));
  tick(env, 1);
  assert.strictEqual(env.place().out, null, 'the line is only ticked');
  await pressOn('[data-speaker="owner"]')(env);
  assert.strictEqual(env.sent().length, 2);
  assert.strictEqual(env.place().out.length, 2);
  assert.strictEqual(env.win.SolWrites.standing(env.place().out), 'going');
  tick(env, 2);
  assert.deepStrictEqual([env.place().unfinished, env.place().out], [true, null], 'the other line has not gone');
});

test('another activity asks first while an edit has no answer yet', async () => {
  const env = await createPage({ items: [activity(), activity(REVIEW)], post: () => new Promise(() => {}) });
  await env.click(env.panel().querySelector('[data-action-edit]'));
  await submit(env, '[data-edit-form]', 'title', 'the vendor call');
  const asked = env.questions?.length ?? 0;
  await env.click(env.doc.querySelector(`button.act-block[data-id="${REVIEW.id}"]`));
  assert.ok(env.panel().querySelector('[data-edit-form]'));
  assert.strictEqual((env.questions?.length ?? 0) - asked, 1);
});

test('what the journal says instead is still under the field after a second trip', async () => {
  const env = await createPage({ items: [activity()] });
  await env.click(env.panel().querySelector('[data-action-edit]'));
  await typeIn(env, 'title', 'the vendor call');
  const items = [activity({ title: 'a new name' })];
  const once = await createPage({ items, place: env.place() });
  const twice = await createPage({ items, place: once.place() });
  for (const page of [once, twice]) assert.ok(read(page.panel()).includes('a new name'));
});

test('ticked lines are kept when the owner leaves before the lines are read again', async () => {
  const env = await createPage({ items: [activity()], transcripts: { '100000_300': SPOKEN } });
  await openLines(env);
  tick(env, 1);
  const place = env.place();
  const back = await createPage({ items: [activity()], transcripts: { '100000_300': new Promise(() => {}) }, place });
  assert.deepStrictEqual(JSON.parse(JSON.stringify(back.place().state.form.ticked)), JSON.parse(JSON.stringify(place.state.form.ticked)));
  assert.strictEqual(back.place().unfinished, true);
});

test('ticked lines are found again after another answer was looked at while they were read', async () => {
  const env = await createPage({ items: [activity()], transcripts: { '100000_300': SPOKEN } });
  await openLines(env);
  tick(env, 1);
  let arrive;
  const spoken = new Promise((resolve) => { arrive = resolve; });
  const back = await createPage({ items: [activity()], transcripts: { '100000_300': spoken }, place: env.place() });
  await back.click(back.panel().querySelector('[data-correct-answer="what"]'));
  assert.strictEqual(back.place().unfinished, true, 'they can still be lost');
  arrive(SPOKEN);
  await settle();
  assert.ok(back.panel().querySelector('[data-correct-step="what"]'), 'the owner stays where they went');
  assert.strictEqual(back.place().unfinished, true);
  // Left and opened again from there, too.
  for (const page of [back, await createPage({ items: [activity()], transcripts: { '100000_300': SPOKEN }, place: back.place() })]) {
    await page.click(page.panel().querySelector('[data-correct-back]'));
    await page.click(page.panel().querySelector('[data-correct-answer="who"]'));
    assert.strictEqual(page.panel().querySelectorAll('[data-line-key]').filter((box) => box.checked).length, 1);
  }
});

test('a correction of lines on its way is asked about before another activity is opened', async () => {
  const change = CHANGES['who said a line'];
  const env = await readyTo(change);
  await change.press(env);
  assert.strictEqual(env.place().unfinished, true);
  await env.reply(respond(200, {}));
  assert.strictEqual(env.place().unfinished, false, 'nothing is left of it once it is saved');
});

test('words typed for an activity that has gone can still be read', async () => {
  const env = await createPage({ items: [activity(), activity(REVIEW)] });
  await env.click(env.panel().querySelector('[data-action-edit]'));
  await typeIn(env, 'title', 'the vendor call');
  const back = await createPage({ items: [activity(REVIEW)], place: env.place() });
  assert.ok(back.panel().querySelector('[data-left-words]').textContent.includes('the vendor call'));
  assert.strictEqual(back.place().unfinished, true);
});

test('a correction comes back at its lines, with those that are still there ticked', async () => {
  const env = await createPage({ items: [activity()], transcripts: { '100000_300': SPOKEN } });
  await openLines(env);
  tick(env, 1);
  tick(env, 2);
  const place = env.place();
  assert.strictEqual(place.unfinished, true);
  const fewer = JSON.parse(JSON.stringify(SPOKEN));
  const lines = Object.values(fewer).find((value) => Array.isArray(value) && value.length > 1);
  lines.splice(lines.findIndex((line) => JSON.stringify(line).includes('second quote')), 1);
  for (const [transcript, ticked] of [[SPOKEN, 2], [fewer, 1]]) {
    const back = await createPage({ items: [activity()], transcripts: { '100000_300': transcript }, place });
    const step = back.panel().querySelector('[data-correct-step="who"]');
    assert.ok(step, 'the lines are open');
    assert.strictEqual(step.querySelectorAll('[data-line-key]').filter((box) => box.checked).length, ticked);
    assert.deepStrictEqual(back.posts(), []);
  }
});

test('the hidden ones and the sources that were open come back', async () => {
  const segments = Array.from({ length: 6 }, (_, i) => ({ key: `10${i}000_300`, start: `10:${i}0`, start_min: 600 + i * 10, seconds: 300, stream: 'room' }));
  const env = await createPage({ items: [activity({ segments })] });
  const sources = (page) => page.panel().querySelectorAll('.act-panel-evidence-item').length;
  assert.strictEqual(sources(env), 4);
  await env.click(env.panel().querySelector('[data-action-edit]'));
  await typeIn(env, 'title', 'the vendor call');
  await env.click(env.panel().querySelector('[data-expand-evidence]'));
  assert.deepStrictEqual([sources(env), typedNow(env, 'title')], [6, 'the vendor call'], 'more sources leave the form as it is');
  const back = await createPage({ items: [activity({ segments })], place: env.place() });
  assert.deepStrictEqual([sources(back), typedNow(back, 'title')], [6, 'the vendor call']);
  const route = { params: { day: DAY }, day: DAY, search: '', place: { includeHidden: true } };
  const read = [];
  await env.needs(route, async (url) => { read.push(url); return view([]); });
  assert.ok(read.some((url) => url.includes('include_hidden=1')), read.join());
});

test('a source the journal has no name for is said once, in the words for that', async () => {
  const seen = async (name) => {
    const env = await createPage({ items: [activity()], sources: { [activity().stream]: name } });
    return [env.panel().querySelector('.act-panel-source')?.textContent, env.panel().querySelector('[data-copy-key="evidence-count"]').textContent];
  };
  const [top, count] = await seen('your phone');
  assert.strictEqual(top, 'your phone');
  assert.ok(count.includes('your phone'), count);
  // The journal's table of names can hold a source it knows nothing about.
  const [none, unknown] = await seen('');
  assert.strictEqual(none, undefined);
  assert.ok(unknown.includes('an unknown source'), unknown);
});

test('the time of a source opens a look at it, and the way back from the look is that time', async () => {
  const env = await createPage({ items: [activity({ segments: [...activity().segments, { key: '101000_300', start: '10:10', start_min: 610, seconds: 300, stream: null }] })] });
  const looked = [];
  env.win.SolGlance.looks.moment = (look) => looked.push(look);
  await env.click(env.panel().querySelector('[data-action-edit]'));
  await typeIn(env, 'title', 'the vendor call');
  const times = env.panel().querySelectorAll('[data-look="moment"]');
  assert.strictEqual(times.length, 1, 'one without a stream goes there instead');
  assert.deepStrictEqual(env.panel().querySelectorAll('.act-panel-evidence-item').map((item) => item.querySelectorAll('a').length), [1, 1], 'each source is one link');
  await env.click(times[0]);
  assert.strictEqual(looked[0].href, `/app/memories/${DAY}?stream=room#100000_300`);
  await env.poll();
  same(looked[0].opener(), env.panel().querySelector('[data-look="moment"]'));
  assert.strictEqual(typedNow(env, 'title'), 'the vendor call');
});

test('an experience named in the panel opens in a look, and its link still goes there', async () => {
  const experiences = [{ id: 'offsite', primary_facet: 'home', anchor_day: DAY, title: 'The offsite' }];
  const env = await createPage({ items: [activity({ experiences })] });
  const looked = [];
  env.win.SolGlance.looks.experience = (look) => looked.push(look);
  const name = env.panel().querySelector('[data-look="experience"]');
  await env.click(name);
  assert.strictEqual(looked[0].href, `/app/experiences/${DAY}#home/offsite`);
  assert.strictEqual(looked[0].href, env.panel().querySelector('.act-panel-exp-link').getAttribute('href'));
  same(looked[0].opener(), name);
  await env.click(env.panel().querySelector('.act-panel-exp-link'));
  assert.strictEqual(looked.length, 1);
});

test('a German page runs to 24 hours and puts the day before the month', async () => {
  // The page takes the journal's own hour, wherever the browser is.
  const zone = process.env.TZ;
  process.env.TZ = 'Pacific/Kiritimati';
  try {
    const env = await createPage({ items: [activity(AFTERNOON)], language: 'de' });
    const [range, axis, panel] = clocks(env);
    assert.strictEqual(range, '14:00–15:00');
    assert.ok(axis.includes('14:00') && axis.every((label) => /^\d{1,2}:\d\d$/.test(label)), axis.join(' '));
    assert.match(panel, /30\. Okt\.?,? 16:05/);
    assert.doesNotMatch(panel, /\b[AP]M\b/);
  } finally {
    if (zone === undefined) delete process.env.TZ; else process.env.TZ = zone;
  }
});

test('a language the browser has no dates for still gets its own clock', async () => {
  const env = await createPage({ items: [activity(AFTERNOON)], language: 'my', undatedLanguage: 'my' });
  const [range, axis, panel] = clocks(env);
  assert.strictEqual(range, '14:00–15:00');
  assert.ok(axis.includes('14:00'), axis.join(' '));
  assert.match(panel, /16:05/);
  assert.doesNotMatch(panel, /\b[AP]M\b/);
  // Pages that hand the browser a language give it a day-first, 24-hour one to fall back to.
  assert.strictEqual(env.win.JournalI18n.formatLocale.join(), 'my-u-nu-latn,en-GB');
});

test('Marathi and Burmese pages name the digits their messages use, and no other language does', () => {
  const formatLocale = (lang) => {
    const context = vm.createContext({
      document: { documentElement: { lang } },
      SolstoneI18nBundles: { 'journal-window': { messageIds: [], render: (_, id) => id } },
    });
    context.window = context;
    vm.runInContext(copySource, context);
    return context.JournalI18n.formatLocale;
  };
  const marathi = formatLocale('mr');
  assert.strictEqual((1234567.5).toLocaleString(marathi), '12,34,567.5');
  assert.strictEqual((0).toLocaleString(marathi), '0');
  assert.strictEqual(new Date(Date.UTC(2026, 11, 28)).toLocaleDateString(marathi, { dateStyle: 'long', timeZone: 'UTC' }), '28 डिसेंबर, 2026');
  const burmese = formatLocale('my');
  assert.strictEqual(burmese, 'my-u-nu-latn');
  assert.strictEqual((1234567.5).toLocaleString(burmese), '1,234,567.5');
  assert.strictEqual((0).toLocaleString(burmese), '0');
  const burmeseDate = new Date(Date.UTC(2026, 11, 28)).toLocaleDateString(burmese, { dateStyle: 'long', timeZone: 'UTC' });
  assert.match(burmeseDate, /2026/);
  assert.match(burmeseDate, /28/);
  assert.doesNotMatch(burmeseDate, /[\u1040-\u1049]/);
  assert.strictEqual(formatLocale('hi'), 'hi');
  assert.strictEqual(formatLocale('en'), undefined);
});

test('a Korean page says the half of the day once when both times share it', async () => {
  for (const [start, end, expected] of [['14:00', '15:00', '오후 2:00~3:00'], ['11:30', '12:15', '오전 11:30~오후 12:15']]) {
    const env = await createPage({ items: [activity({ ...AFTERNOON, start, end })], language: 'ko' });
    assert.strictEqual(clocks(env)[0].replace(/\s/g, ' '), expected);
  }
});

test('an English page keeps its own clock', async () => {
  const env = await createPage({ items: [activity(AFTERNOON)] });
  const [range, axis, panel] = clocks(env);
  assert.strictEqual(range, '2:00–3:00 PM');
  assert.ok(axis.includes('2 PM'), axis.join(' '));
  assert.match(panel, /Oct 30, 4:05 PM/);
  for (const [start, end, expected] of [['11:30', '12:15', '11:30 AM–12:15 PM'], ['14:00', '14:00', '2:00 PM'], ['14:00', 'later', '14:00–later']]) {
    const other = await createPage({ items: [activity({ ...AFTERNOON, start, end })] });
    assert.strictEqual(clocks(other)[0], expected);
  }
});

(async () => {
  for (const t of tests) {
    try {
      await t.fn();
    } catch (err) {
      console.error(`FAILED: ${t.name}`);
      console.error(err);
      process.exit(1);
    }
  }
  console.log(`DOM CASES: ${tests.length} passed`);
})();
