// SPDX-License-Identifier: AGPL-3.0-only
// Copyright (c) 2026 sol pbc

// The page's half of contracts/journal-web-host/continuity.json, over the
// shell's own files, a stand-in app and a journal the test answers for. The
// cases both sides share are in the contract's conformance directory.

const assert = require('assert');
const fs = require('fs');
const path = require('path');
const vm = require('vm');
const { journalContext } = require('./journal_catalog_dom.js');

const crateDir = process.argv[2];
assert.ok(crateDir, 'crate directory argument is required');
const contracts = path.join(__dirname, '../../../../contracts/journal-web-host');
const contract = JSON.parse(fs.readFileSync(path.join(contracts, 'continuity-host-contract.json'), 'utf8'));
const hostMarks = JSON.parse(fs.readFileSync(path.join(contracts, 'v1.json'), 'utf8'));
const shared = JSON.parse(fs.readFileSync(path.join(contracts, 'conformance/continuity-cases.json'), 'utf8'));
const source = (name) => fs.readFileSync(path.join(crateDir, 'assets/static', name), 'utf8');
const ORIGIN = 'http://journal.test';
const REFUSED = { 'X-SPL-Loopback-Refused': 'capability' };
const JSON_TYPE = { 'content-type': 'application/json' };
const SESSION = shared.session;

async function flush() {
  for (let i = 0; i < 30; i += 1) await new Promise((resolve) => setImmediate(resolve));
}

function makeClock() {
  let now = 0;
  let serial = 0;
  const timers = new Map();
  const waits = [];
  const add = (fn, ms, every, args) => {
    waits.push(ms);
    timers.set(serial += 1, { at: now + Math.max(0, Number(ms) || 0), fn: () => fn(...args), every });
    return serial;
  };
  return {
    waits,
    now: () => now,
    setTimeout: (fn, ms, ...args) => add(fn, ms, 0, args),
    setInterval: (fn, ms, ...args) => add(fn, ms, Math.max(1, Number(ms) || 0), args),
    clear: (id) => timers.delete(id),
    async advance(ms) {
      const end = now + ms;
      for (;;) {
        await flush();
        let next = null;
        for (const [id, timer] of timers) if (timer.at <= end && (!next || timer.at < next[1].at)) next = [id, timer];
        if (!next) break;
        now = next[1].at;
        if (next[1].every) next[1].at += next[1].every;
        else timers.delete(next[0]);
        next[1].fn();
      }
      now = end;
      await flush();
    },
  };
}

function events(target) {
  const listeners = new Map();
  target.addEventListener = (type, fn) => {
    if (!listeners.has(type)) listeners.set(type, []);
    listeners.get(type).push(fn);
  };
  target.removeEventListener = (type, fn) => {
    const list = listeners.get(type) || [];
    if (list.includes(fn)) list.splice(list.indexOf(fn), 1);
  };
  target.dispatchEvent = (event) => {
    for (const fn of (listeners.get(event.type) || []).slice()) fn(event);
    return true;
  };
  return target;
}

function element(document, id) {
  const attributes = new Map();
  return events({
    id, hidden: false, disabled: false, value: '', textContent: '', dataset: {}, style: { setProperty(name, value) { this[name] = value; } }, elements: [], open: false,
    childNodes: [], isConnected: true,
    setAttribute: (name, value) => attributes.set(name, String(value)),
    getAttribute: (name) => attributes.get(name) ?? null,
    hasAttribute: (name) => attributes.has(name),
    removeAttribute: (name) => attributes.delete(name),
    toggleAttribute: (name, on) => (on ? attributes.set(name, '') : attributes.delete(name)),
    contains(node) { return node === this; },
    replaceChildren() {}, appendChild(node) { return node; }, append() {}, remove() {}, close() { this.open = false; },
    showModal() { this.open = true; },
    querySelector: () => null, querySelectorAll: () => [],
    focus() { document.activeElement = this; document.focused.push(id); },
  });
}

const FULL = ['journal-web-host.js', 'dashboard-lock.js', 'websocket.js', 'continuity.js', 'api.js'];
const BEFORE_PIN = FULL.slice(0, 2);

function makePage({ agent = '', marks = {}, policyAnswers = true, start = null, scripts = FULL, pin = false, timeout = 300, grant = false, types, frame = false, reply = () => null, journal, tab = new Map(), entry } = {}) {
  const clock = makeClock();
  const calls = [];
  const sent = [];
  const sources = [];
  const reloads = [];
  const assigned = [];
  const stored = new Map();
  const policy = pin
    ? { enabled: true, journal_id: 'one', revision: 'r1', timeout_seconds: timeout }
    : { enabled: false, journal_id: 'one', revision: 'off', timeout_seconds: timeout };
  if (journal) policy.journal_id = journal;
  const fetch = (input, init = {}) => new Promise((resolve, reject) => {
    // Given up before it is sent, it never is.
    if (init.signal?.aborted) { reject(init.signal.reason); return; }
    const url = new URL(String(input), ORIGIN);
    const call = {
      url: url.pathname + url.search, method: String(init.method || 'GET').toUpperCase(), aborted: false, settled: false,
      respond(status, body = '{}', headers = JSON_TYPE) {
        if (call.settled) return;
        call.settled = true;
        resolve(new Response(body, { status, headers }));
      },
      stream(status = 200) {
        let controller;
        call.settled = true;
        call.cut = (reason) => { try { controller.error(reason); } catch (_) {} };
        resolve(new Response(new ReadableStream({ start(c) { controller = c; } }), { status, headers: JSON_TYPE }));
        return { push: (text) => controller.enqueue(new TextEncoder().encode(text)), end: () => controller.close() };
      },
      fail(error = new TypeError('Failed to fetch')) { if (!call.settled) { call.settled = true; reject(error); } },
    };
    init.signal?.addEventListener('abort', () => {
      call.aborted = true;
      if (call.settled) call.cut?.(init.signal.reason);
      else { call.settled = true; reject(init.signal.reason); }
    }, { once: true });
    calls.push(call);
    if (call.url === '/api/dashboard-lock' && page.policyAnswers) call.respond(200, JSON.stringify(policy));
  });
  class FakeDate extends Date { static now() { return 1_800_000_000_000 + page.turned + clock.now(); } }
  const location = { origin: ORIGIN, host: 'journal.test', pathname: '/app/home/', search: '', hash: '', reload: () => reloads.push(clock.now()), replace: (value) => assigned.push(String(value)) };
  Object.defineProperty(location, 'href', { get: () => ORIGIN + location.pathname, set: (value) => assigned.push(String(value)) });
  const document = events({ hidden: false, title: '', readyState: 'complete', focused: [], activeElement: null, body: null });
  const nodes = new Map();
  document.documentElement = element(document, 'root');
  document.getElementById = (id) => {
    if (!id.startsWith('dashboard-lock-')) return null;
    if (!nodes.has(id)) nodes.set(id, Object.assign(element(document, id), ({
      'dashboard-lock-prompt': { textContent: 'your PIN', dataset: { switched: 'its PIN' } },
      'dashboard-lock-switched': { textContent: 'another one', dataset: { check: 'check which one' } }
    })[id]));
    return nodes.get(id);
  };
  document.querySelectorAll = () => [];
  document.querySelector = (selector) => (selector === 'title' ? element(document, 'title')
    : selector === 'script[data-dashboard-boot]' ? { dataset: { dashboardBoot: '/static/shell.js' } } : null);
  document.createElement = () => element(document, 'made');
  document.head = { appendChild() {} };
  const storage = (kept) => ({ getItem: (key) => kept.get(key) ?? null, setItem: (key, value) => kept.set(key, String(value)), removeItem: (key) => kept.delete(key), clear: () => kept.clear() });
  const window = events({
    location, document, fetch, localStorage: storage(stored), sessionStorage: storage(tab), performance: { mark() {} },
    setTimeout: clock.setTimeout, clearTimeout: clock.clear, setInterval: clock.setInterval, clearInterval: clock.clear,
    matchMedia: () => ({ matches: false }), convey: { diagnosticConsole: { push() {} } },
  });
  window.navigator = { userAgent: agent };
  Object.assign(window, marks);
  window.top = frame ? {} : window;
  if (entry) window.solEntry = entry;
  if (start !== null || types) {
    window.solstoneJournalHost = {
      version: 2,
      types: types || [contract.ready, contract.settled, contract.wake],
      ...(start === null ? {} : { [contract.property]: Object.freeze(start) }),
      send(message) {
        sent.push(message);
        return Promise.resolve(reply(message));
      },
    };
  }
  if (pin) document.documentElement.setAttribute('data-dashboard-covered', '');
  if (grant) stored.set(`solstone:dashboard-grant:${journal || 'one'}`, JSON.stringify({ revision: 'r1', activity: 1_800_000_000_000 }));
  let booted = 0;
  if (pin) {
    window.solDeferredDashboardEntry = () => { booted += 1; };
    window.solWatchCode = () => {};
  }
  const page = { turned: 0, clock, calls, sent, sources, reloads, assigned, document, window, policy, policyAnswers };
  const context = journalContext({
    window, document, location, fetch, localStorage: window.localStorage, sessionStorage: window.sessionStorage,
    console: { log() {}, debug() {}, warn() {}, error() {} }, Date: FakeDate,
    setTimeout: clock.setTimeout, clearTimeout: clock.clear, setInterval: clock.setInterval, clearInterval: clock.clear,
    AbortController, AbortSignal, DOMException, Response, ReadableStream, TextDecoder, TextEncoder, URL, URLSearchParams,
    Event: class { constructor(type) { this.type = type; } },
    CustomEvent: class { constructor(type, init) { this.type = type; this.detail = init?.detail; } },
    MutationObserver: class { observe() {} },
    EventSource: class {
      constructor(url) { Object.assign(this, events({}), { url, readyState: 0, closed: false }); sources.push(this); }
      close() { this.closed = true; this.readyState = 2; }
      open() {
        this.readyState = 1;
        this.onopen?.({});
        for (const [type, data] of [['hello', { server_build: 'aaaa' }], ['continuity', { state: 'connected' }]]) {
          this.dispatchEvent({ type, data: JSON.stringify(data) });
        }
      }
    },
  });
  Object.defineProperty(context, 'fetch', { get: () => window.fetch, set: (value) => { window.fetch = value; } });
  for (const name of scripts) vm.runInContext(source(name), context, { filename: name });
  if (scripts !== BEFORE_PIN) window.solDashboardHost.describeView(() => Promise.resolve(page.view || 'content'));
  return Object.assign(page, {
    says: (detail) => window.dispatchEvent({ type: contract.event, detail }),
    settled: () => sent.filter((message) => message.type === contract.settled),
    wakes: () => sent.filter((message) => message.type === contract.wake),
    of: (url, method = 'GET') => calls.filter((call) => call.url === url && call.method === method),
    booted: () => booted,
    // As the browser's own, which the page knows by its class.
    noAnswer: () => vm.runInContext('new TypeError("Failed to fetch")', context),
    covered: () => document.documentElement.hasAttribute('data-dashboard-covered'),
  });
}

const state = (sequence, visibility, availability = 'available') => ({ version: 1, session: SESSION, sequence, visibility, availability });
const settledState = (promise) => {
  const result = { done: false };
  promise.then((value) => Object.assign(result, { done: true, value }), (error) => Object.assign(result, { done: true, error }));
  return result;
};

// Values made inside the page belong to its own realm.
const same = (actual, expected, message) => assert.deepStrictEqual(
  actual === undefined ? undefined : JSON.parse(JSON.stringify(actual)), expected, message);

const cases = [];
const test = (name, fn) => cases.push([name, fn]);

for (const item of shared.host_to_page) {
  test(`shared: ${item.name}`, async () => {
    const page = makePage({ start: item.start });
    await page.clock.advance(0);
    for (const detail of item.events) {
      page.says(detail);
      await page.clock.advance(0);
    }
    assert.strictEqual(page.window.solDashboardHost.onScreen, item.on_screen);
    assert.deepStrictEqual(page.settled().map((message) => message.answers), item.settled);
    assert.deepStrictEqual(page.reloads, []);
  });
}

test('messages: ready comes first, each has its own id and number, and none carries content', async () => {
  const page = makePage({ start: state(4, 'visible') });
  await page.clock.advance(0);
  page.says(state(5, 'hidden'));
  page.says(state(6, 'visible'));
  await page.clock.advance(0);
  assert.deepStrictEqual(page.sent.map((message) => message.type), [contract.ready, contract.settled, contract.settled]);
  assert.deepStrictEqual(page.sent.map((message) => message.sequence), [1, 2, 3]);
  assert.strictEqual(new Set(page.sent.map((message) => message.id)).size, 3);
  for (const message of page.sent) {
    assert.ok(JSON.stringify(message).length < 1024);
    assert.strictEqual(message.session, SESSION);
    assert.deepStrictEqual(Object.keys(message).filter((key) => !['type', 'id', 'version', 'session', 'sequence', 'answers', 'state'].includes(key)), []);
  }
  assert.strictEqual(page.of('/api/dashboard-lock').length, 2, 'one policy read for each showing');
});

test('messages: the state can come with the answer to ready', async () => {
  const page = makePage({ types: [contract.ready, contract.settled, contract.wake], reply: (message) => (message.type === contract.ready ? state(1, 'visible') : null) });
  await page.clock.advance(0);
  assert.deepStrictEqual(page.settled().map((message) => message.answers), [1]);
});

test('messages: a child frame, an app without the words and a plain browser hear nothing', async () => {
  for (const options of [{ start: state(1, 'visible'), frame: true }, { types: ['import.pick', contract.ready] }, {}]) {
    const page = makePage(options);
    page.says(state(2, 'hidden'));
    await page.clock.advance(1000);
    assert.strictEqual(page.sources[0].closed, false);
    await page.clock.advance(20000);
    assert.deepStrictEqual(page.sent, []);
    assert.strictEqual(page.window.solDashboardHost.onScreen, true);
  }
});

test('settled: says how the view stands, and waits for it', async () => {
  for (const view of contract.settledStates.slice(0, 3)) {
    const page = makePage({ start: state(1, 'visible') });
    page.view = view;
    await page.clock.advance(0);
    assert.strictEqual(page.settled()[0].state, view);
  }
});

test('settled: before the PIN every showing is answered as locked, by the lock\'s file alone', async () => {
  const page = makePage({ start: state(1, 'visible'), pin: true, scripts: BEFORE_PIN });
  await page.clock.advance(0);
  page.says(state(2, 'hidden'));
  page.says(state(3, 'visible'));
  await page.clock.advance(0);
  assert.deepStrictEqual(page.sent.map((message) => message.type).slice(0, 1), [contract.ready]);
  assert.deepStrictEqual(page.settled().map((message) => [message.answers, message.state]), [[1, 'locked'], [3, 'locked']]);
  assert.strictEqual(page.booted(), 0);
});

test('settled: a PIN page that is prepared takes no focus and never opens itself', async () => {
  const page = makePage({ start: state(1, 'preparing'), pin: true, grant: true, scripts: BEFORE_PIN });
  await page.clock.advance(6000);
  assert.deepStrictEqual(page.document.focused, []);
  assert.strictEqual(page.booted(), 0);
  assert.strictEqual(page.covered(), true);
  page.says(state(2, 'visible'));
  await page.clock.advance(0);
  assert.strictEqual(page.booted(), 1, 'an open grant lets it in once it is shown');
});

test('settled: a PIN set while the page was hidden is found before anything is said', async () => {
  const page = makePage({ start: state(1, 'visible') });
  await page.clock.advance(0);
  page.says(state(2, 'hidden'));
  Object.assign(page.policy, { enabled: true, journal_id: 'one', revision: 'r2', timeout_seconds: 300 });
  page.says(state(3, 'visible'));
  await page.clock.advance(0);
  assert.deepStrictEqual(page.settled().map((message) => message.state), ['content', 'locked']);
});

test('lock: an answer from another journal lets go of every unanswered change, and one from the same journal of none', async () => {
  const page = makePage({ pin: true, grant: true });
  let told = 0;
  page.window.SolWrites = { otherJournal() { told += 1; }, lock() {} };
  await page.clock.advance(0);
  Object.assign(page.policy, { revision: 'r2' });
  await page.window.solDashboardLock.refresh();
  assert.strictEqual(told, 0);
  Object.assign(page.policy, { journal_id: 'two', revision: 'r3' });
  await page.window.solDashboardLock.refresh();
  assert.strictEqual(told, 1);
});

// A read of what the owner searched for.
const WORDS = '/app/search/api/search?q=words';
// A page with its stream open, of a journal by this name.
async function pageOf(name, options = {}) {
  const page = makePage({ ...(name && { journal: name }), ...options });
  if (name) page.policy.journal_id = name;
  page.left = [];
  page.window.addEventListener('sol-dashboard-journal-left', () => page.left.push(page.assigned.length));
  await page.clock.advance(0);
  if (options.stream !== false) page.sources[0].open();
  await page.clock.advance(0);
  page.document.title = 'jane';
  page.window.sessionStorage.setItem('a notice', 'jane');
  return page;
}
const dark = (page) => page.document.documentElement.style.display === 'none' && page.covered() && page.document.title === 'solstone';

test('journal: once another one answers the page goes dark, sends nothing more and is replaced, PIN or none', async () => {
  for (const pin of [false, true]) {
    const page = await pageOf(pin ? null : 'one', pin ? { pin, grant: true } : {});
    const lock = page.window.solDashboardLock;
    const still = page.window.solContinuity.visit();
    let needed = 0;
    let disposed = 0;
    page.window.SolViews = { dispose() { disposed += 1; } };
    page.window.addEventListener('sol-dashboard-pin-needed', () => { needed += 1; });
    let blurred = 0;
    page.document.activeElement = { blur() { blurred += 1; } };
    for (const name of pin ? ['one'] : ['one', 'unmarked', 'one']) {
      page.policy.journal_id = name;
      await lock.refresh();
      assert.deepStrictEqual([still(), page.left, dark(page), lock.left], [true, [], false, false], name);
    }
    Object.assign(page.policy, { journal_id: 'two', revision: pin ? 'r2' : 'off' });
    await lock.refresh();
    assert.deepStrictEqual([still(), page.left, dark(page), page.assigned], [false, [0], true, ['/']], 'work ends before the page goes');
    assert.deepStrictEqual([needed, disposed], [0, 1], 'no PIN is asked for here, and the view is gone');
    assert.strictEqual(blurred, 1, 'the field that had the keyboard lets go of it');
    assert.strictEqual(page.window.sessionStorage.getItem('a notice'), null);

    // What was still out comes back to a page that is on its way.
    page.window.sessionStorage.setItem('a notice', 'jane');
    assert.strictEqual(await outcomeOf(page), 'not_sent');
    const part = settledState(page.window.apiJson(SAVE, { method: 'POST', body: '{}', resumes: true }));
    await flush();
    assert.deepStrictEqual([page.of(SAVE, 'POST').length, page.window.writeOutcome(part.error)], [0, 'not_sent'], 'a part of an upload neither');
    await lock.refresh();
    lock.heartbeat('off');
    hide(page, true);
    hide(page, false);
    await page.clock.advance(1000);
    assert.deepStrictEqual([dark(page), page.left, page.window.solContinuity.visit()()], [true, [0], false], 'nothing opens it again');
    page.window.dispatchEvent({ type: 'pagehide', persisted: true });
    assert.strictEqual(page.window.sessionStorage.getItem('a notice'), null);
    page.window.dispatchEvent({ type: 'pageshow', persisted: true });
    assert.deepStrictEqual([dark(page), page.assigned.at(-1)], [true, '/'], 'nor does the browser bringing it back');
  }
});

test('journal: an address or a page from before another journal isn\'t opened in it', async () => {
  const script = source('shell.html').match(/<script>(\s*\/\/ Back can open an address[\s\S]*?)<\/script>/)[1];
  for (const [entry, left, tab, behind] of [
    [{ solRoute: { stay: 'a' } }, 'b a', 'c', true], [{ solRoute: { stay: 'c' } }, 'b a', 'c', false],
    // One that has dropped off the end of what was left, and one before the new page names its own.
    [{ solRoute: { stay: 'z' } }, 'b a', 'c', true], [{ solRoute: { stay: 'z' } }, 'b a', null, true],
    [{ solRoute: { stay: 'a' } }, null, 'c', true],
    [{ solRoute: {} }, 'b a', 'c', false], [null, 'b a', 'c', false], [{ solRoute: { stay: 'a' } }, null, null, false],
  ]) {
    const did = [];
    vm.runInNewContext(script, {
      window: { history: { state: entry }, stop: () => did.push('stop'), location: { replace: (to) => did.push(to) } },
      document: { documentElement: { style: { setProperty: (name, value) => did.push(value) } } },
      sessionStorage: { getItem: (key) => (key === 'solstone:left' ? left : tab) },
    });
    assert.deepStrictEqual(did, behind ? ['none', 'stop', '/'] : [], JSON.stringify([entry, left, tab]));
  }

  const page = await pageOf('one');
  const { stay } = page.window.solDashboardLock;
  page.window.solLeftBehind = (entry) => (page.window.sessionStorage.getItem('solstone:left') || '').includes(entry.solRoute.stay);
  page.window.dispatchEvent({ type: 'pageshow', persisted: true });
  assert.strictEqual(dark(page), false, 'the same journal\'s page comes back as it was');
  // The other journal's page has been here since, with a stay and state of its own.
  const tab = page.window.sessionStorage;
  tab.clear();
  Object.entries({ 'solstone:left': stay, 'solstone:stay': 'theirs', 'a notice': 'bob' }).forEach(([key, value]) => tab.setItem(key, value));
  page.window.dispatchEvent({ type: 'pageshow', persisted: true });
  assert.deepStrictEqual([dark(page), page.assigned], [true, ['/']]);
  page.window.dispatchEvent({ type: 'pagehide', persisted: false });
  assert.deepStrictEqual(['solstone:left', 'solstone:stay', 'a notice'].map((key) => tab.getItem(key)), [stay, 'theirs', 'bob'],
    'a page brought back takes nothing from the journal that is there now');
});

// A tab that was in the journal `one-id`, and the next page in it. `fromBefore`: its address
// is from before it (shell.html). `answered`: its journal has said its name by the time the
// first view asks whether it may open.
async function nextPage(options = {}, { fromBefore = true, heard = true, answered = false } = {}) {
  const tab = new Map();
  await makePage({ journal: heard ? 'one-id' : 'unmarked', tab }).clock.advance(0);
  const before = tab.get('solstone:stay');
  tab.set('a notice', 'jane');
  const again = [];
  const page = makePage({ journal: 'one-id', tab, entry: { fromBefore, loadAgain: () => again.push('again') }, ...options });
  if (answered) await page.clock.advance(0);
  return Object.assign(page, { tab, before, again, may: settledState(page.window.solDashboardLock.mayOpen()) });
}

// Without the word for the next page that another journal has taken over.
const kept = (page) => [...page.tab].filter(([key]) => key !== 'solstone:switched');

test('journal: a page whose address is from before it opens nothing until the same journal has said so', async () => {
  const page = await nextPage({ policyAnswers: false });
  await page.clock.advance(3000);
  assert.deepStrictEqual([page.may.done, page.assigned], [false, []], 'it waits');
  page.of('/api/dashboard-lock').at(-1).respond(200, JSON.stringify(page.policy));
  await page.clock.advance(0);
  assert.deepStrictEqual([page.may.value, page.assigned, page.of('/api/dashboard-lock').length], [true, [], 1], 'one question does');
  assert.deepStrictEqual([page.tab.get('solstone:stay'), page.tab.get('a notice'), page.again], [page.before, 'jane', []]);
  assert.ok(page.tab.get('solstone:heard'));
  assert.ok(!/one-id/.test(JSON.stringify([...page.tab])), 'the journal\'s name isn\'t in the tab');
  assert.notStrictEqual((await nextPage()).tab.get('solstone:heard'), page.tab.get('solstone:heard'), 'nor anything another tab has for it');
});

test('journal: when another one answers for that address, nothing opens and the next page begins at the start', async () => {
  for (const pin of [false, true]) {
    const page = await nextPage({ journal: 'two-id', pin });
    await page.clock.advance(0);
    assert.deepStrictEqual([page.may.value, page.assigned, dark(page), page.booted()], [false, ['/'], true, 0], String(pin));
    assert.deepStrictEqual(kept(page), [['solstone:left', page.before]], 'only that it was left');
  }
  // Also when the first question got no answer and the stream has broken since, so the
  // one that says its name now can be another than the one that gave the page.
  const page = await nextPage({ journal: 'two-id', policyAnswers: false });
  page.sources[0].open();
  page.sources[0].readyState = 2;
  page.sources[0].onerror({});
  assert.notStrictEqual(page.window.appEvents.unbroken(), true);
  page.of('/api/dashboard-lock').forEach((call) => call.fail(page.noAnswer()));
  await page.clock.advance(0);
  assert.strictEqual(page.may.done, false);
  page.of('/api/dashboard-lock').at(-1).respond(200, JSON.stringify(page.policy));
  await page.clock.advance(0);
  assert.deepStrictEqual([page.may.value, page.assigned], [false, ['/']]);
});

test('journal: an address opened here just now is for whoever answers, and another one gets it in a new page', async () => {
  for (const name of ['two-id', 'unmarked']) {
    const page = await nextPage({ journal: name, policyAnswers: false }, { fromBefore: false });
    await page.clock.advance(3000);
    assert.deepStrictEqual([page.may.done, page.again], [false, []], 'it waits too: the page has read what the tab kept');
    page.of('/api/dashboard-lock').at(-1).respond(200, JSON.stringify(page.policy));
    await page.clock.advance(0);
    assert.deepStrictEqual([page.may.value, page.assigned, page.again, dark(page)], [false, [], ['again'], true], name);
    // A notice of the old one's that the page still writes goes with it.
    page.tab.set('a notice', 'jane');
    page.window.dispatchEvent({ type: 'pagehide', persisted: false });
    assert.deepStrictEqual([kept(page), page.tab.get('solstone:switched') === 'left'], [[['solstone:left', page.before]], name === 'unmarked'], name);
    // The new page's entry was emptied and loaded again. It opens at once, and is of the one that is there.
    const next = makePage({ journal: name, tab: page.tab, entry: { fromBefore: true } });
    const may = settledState(next.window.solDashboardLock.mayOpen());
    await next.clock.advance(0);
    assert.deepStrictEqual([may.value, next.assigned, page.tab.has('solstone:heard')], [true, [], name === 'two-id'], name);
  }
  const same = await nextPage({}, { fromBefore: false });
  await same.clock.advance(0);
  assert.deepStrictEqual([same.may.value, same.assigned, same.again, same.tab.get('a notice')], [true, [], [], 'jane']);
  // On a page that is open for longer it makes no difference how it was opened.
  same.policy.journal_id = 'two-id';
  await same.window.solDashboardLock.refresh();
  assert.deepStrictEqual([same.assigned, same.again], [['/'], []]);
});

test('journal: it can have said its name before the first view asks', async () => {
  for (const [name, fromBefore, opens, to, again] of [
    ['one-id', true, true, [], 0], ['one-id', false, true, [], 0],
    ['two-id', true, false, ['/'], 0], ['two-id', false, false, [], 1],
    ['unmarked', true, false, ['/'], 0], ['unmarked', false, false, [], 1],
  ]) {
    const page = await nextPage({ journal: name }, { fromBefore, answered: true });
    await page.clock.advance(0);
    assert.deepStrictEqual([page.may.value, page.assigned, page.again.length, page.of('/api/dashboard-lock').length],
      [opens, to, again, 1], `${name} ${fromBefore}`);
  }
});

// What the owner and a screen reader get at the PIN field.
const atField = (page) => {
  const node = (id) => page.document.getElementById(`dashboard-lock-${id}`);
  return { field: !node('form').hidden, line: !node('switched').hidden && node('switched').textContent, asks: node('prompt').textContent, tied: node('pin').getAttribute('aria-describedby') };
};
const ORDINARY = { field: true, line: false, asks: 'your PIN', tied: 'dashboard-lock-words' };
const SWITCHED = { field: true, line: 'another one', asks: 'its PIN', tied: 'dashboard-lock-switched dashboard-lock-words' };
const CHECK = { ...SWITCHED, line: 'check which one' };
const lockOf = async (journal, tab, options = {}) => {
  const page = makePage({ journal, tab, pin: true, ...options });
  await page.clock.advance(0);
  return page;
};
const unlock = async (page) => {
  page.document.getElementById('dashboard-lock-pin').value = '1234';
  page.document.getElementById('dashboard-lock-form').dispatchEvent({ type: 'submit', preventDefault() {} });
  await flush();
  page.of('/api/dashboard-lock/verify', 'POST').at(-1).respond(200, JSON.stringify(page.policy));
  await flush();
};
const takeOver = async (page, journal) => {
  page.policy.journal_id = journal;
  page.policy.revision = `${journal}'s own`;
  await page.window.solDashboardLock.refresh();
};
// The ways a tab gets from one journal with a name to another one with a name.
const SWITCHES = {
  'an open page': async () => {
    const tab = new Map();
    const page = await pageOf('one-id', { tab });
    page.policy.journal_id = 'two-id';
    await page.window.solDashboardLock.refresh();
    return { tab, page, to: ['/', 0] };
  },
  'a locked page': async () => {
    const tab = new Map();
    const page = await lockOf('one-id', tab);
    page.policy.journal_id = 'two-id';
    page.policy.revision = 'another';
    await page.window.solDashboardLock.refresh();
    return { tab, page, to: ['/', 0] };
  },
  'a reload': async () => {
    const page = await nextPage({ journal: 'two-id', pin: true }, { answered: true });
    return { tab: page.tab, page, to: ['/', 0] };
  },
  'an address that was typed': async () => {
    const page = await nextPage({ journal: 'two-id', pin: true }, { fromBefore: false, answered: true });
    return { tab: page.tab, page, to: [undefined, 1] };
  },
};

test('switched: the new lock says it before a PIN can be entered, and at the field', async () => {
  for (const [how, go] of Object.entries(SWITCHES)) {
    const { tab, page, to } = await go();
    assert.deepStrictEqual([page.assigned[0], page.again?.length ?? 0], to, `${how}: where the page goes stays as it was`);
    page.window.dispatchEvent({ type: 'pagehide', persisted: false });
    const next = makePage({ journal: 'two-id', tab, pin: true, policyAnswers: false });
    // As the page comes (shell.html), and what stands there as soon as the field can be seen.
    const form = next.document.getElementById('dashboard-lock-form');
    const atOnce = [];
    let away = true;
    Object.defineProperty(form, 'hidden', { get: () => away, set: (value) => { if (away && !value) queueMicrotask(() => atOnce.push(atField(next).line)); away = value; } });
    await next.clock.advance(100);
    assert.deepStrictEqual([atField(next).field, atField(next).line], [false, false], `${how}: nothing before the journal has answered`);
    next.of('/api/dashboard-lock').forEach((call) => call.respond(200, JSON.stringify(next.policy)));
    await next.clock.advance(0);
    assert.deepStrictEqual([atField(next), atOnce], [SWITCHED, [SWITCHED.line]], how);
    assert.deepStrictEqual(atField(await lockOf('two-id', tab)), SWITCHED, `${how}: reloaded while it is locked`);
  }
});

test('switched: nothing of either journal is in the tab', async () => {
  for (const [how, go] of Object.entries(SWITCHES)) {
    const { tab, page } = await go();
    page.tab = tab;
    assert.ok(tab.has('solstone:switched'), how);
    assert.deepStrictEqual(kept(page).map(([key]) => key), ['solstone:left'], how);
    assert.ok(!/one-id|two-id|jane/.test(JSON.stringify([...tab])), how);
  }
  const [a, b] = [await SWITCHES['an open page'](), await SWITCHES['an open page']()];
  assert.notStrictEqual(a.tab.get('solstone:switched'), b.tab.get('solstone:switched'), 'two tabs have nothing in common');
});

test('switched: of any other journal that answers instead it only asks to check which one it is', async () => {
  for (const [who, journal] of [['the first one again', 'one-id'], ['a third one', 'three-id'], ['one without a name', 'unmarked']]) {
    const { tab } = await SWITCHES['an open page']();
    let page = await lockOf(journal, tab);
    assert.deepStrictEqual(atField(page), journal === 'unmarked' ? ORDINARY : CHECK, who);
    if (journal === 'unmarked') {
      // It can be the second one, whose name can't be read just then.
      assert.deepStrictEqual(atField(await lockOf('two-id', tab)), SWITCHED, 'it can say its name again');
      continue;
    }
    // The second one's lock was never drawn. It is one that was left all the same, from this answer on.
    assert.strictEqual(tab.get('solstone:switched'), 'changed', `${who}: nothing of the second`);
    page = await lockOf(journal, tab);
    assert.deepStrictEqual([atField(page), tab.get('solstone:switched')], [CHECK, 'changed'], `${who}, reloaded`);
    // The second one takes over again: known again, and said again.
    await takeOver(page, 'two-id');
    assert.deepStrictEqual([page.assigned, atField(await lockOf('two-id', tab))], [['/'], CHECK], `${who}, then the second`);
  }
});

// Nothing was opened since the first one was, so what is on the screen says nothing of what the owner had open.
test('switched: the first journal back at its own address is never called another one', async () => {
  const tab = (await SWITCHES['an open page']()).tab;
  let page = await lockOf('two-id', tab);
  assert.deepStrictEqual(atField(page), SWITCHED);
  // One after the other takes over, each with its lock on the screen, and none is opened.
  for (const journal of ['one-id', 'two-id', 'three-id', 'one-id', 'three-id', 'two-id', 'one-id']) {
    await takeOver(page, journal);
    assert.deepStrictEqual(page.assigned, ['/'], journal);
    assert.strictEqual(tab.get('solstone:switched'), 'changed', `${journal}: nothing of the one that was left`);
    page = await lockOf(journal, tab);
    assert.deepStrictEqual(atField(page), CHECK, journal);
  }
  // Opened, it is the one the owner has open, and the next one isn't.
  await unlock(page);
  await takeOver(page, 'three-id');
  assert.deepStrictEqual(atField(await lockOf('three-id', tab)), SWITCHED, 'a third one, after the first was opened');
});

// The page that left the first one didn't know who had come: nothing is said of the second one, and nothing false of the first.
test('switched: a page that leaves without knowing who comes keeps the first journal from being called another one', async () => {
  const gone = {
    'start fresh, held by one without a name': async (tab) => {
      const page = await lockOf('one-id', tab);
      await unlock(page);
      await takeOver(page, 'unmarked');
      assert.ok(page.window.solDashboardLock.held);
      page.document.getElementById('dashboard-lock-leave-yes').dispatchEvent({ type: 'click' });
      return page;
    },
    'its access ended': async (tab) => {
      const page = await lockOf('one-id', tab);
      await unlock(page);
      page.window.solDashboardLock.leave();
      return page;
    },
    'its own name was never read, and the stream broke': async (tab) => {
      const page = await pageOf('unmarked', { tab });
      await linkAgain(page);
      await page.clock.advance(0);
      page.policy.journal_id = 'two-id';
      await page.window.solDashboardLock.refresh();
      await page.clock.advance(0);
      return page;
    },
  };
  for (const [how, go] of Object.entries(gone)) {
    const tab = new Map();
    const page = await go(tab);
    assert.ok(page.window.solDashboardLock.left, how);
    page.window.dispatchEvent({ type: 'pagehide', persisted: false });
    assert.strictEqual(tab.get('solstone:switched'), 'left', how);
    const second = await lockOf('two-id', tab);
    assert.deepStrictEqual(atField(second), ORDINARY, `${how}: the second`);
    await takeOver(second, 'one-id');
    const first = await lockOf('one-id', tab);
    assert.deepStrictEqual(atField(first), CHECK, `${how}: the first is back`);
    await unlock(first);
    assert.deepStrictEqual([first.covered(), tab.has('solstone:switched')], [false, false], how);
  }
  // The access ends twice, and nobody else was ever there.
  const tab = new Map();
  for (const turn of [1, 2]) {
    const page = await lockOf('one-id', tab);
    assert.deepStrictEqual(atField(page), ORDINARY, `turn ${turn}`);
    page.window.solDashboardLock.leave();
  }
  assert.deepStrictEqual(atField(await lockOf('one-id', tab)), ORDINARY);
});

// The first one couldn't say its name while it was open, and no page noticed the change.
test('switched: a first journal whose name was never read is not called another one later', async () => {
  const firsts = {
    'open without a PIN': async (tab) => { await pageOf('unmarked', { tab }); },
    'opened with its PIN': async (tab) => { await unlock(await lockOf('unmarked', tab)); },
    'locked, never opened': async (tab) => { await lockOf('unmarked', tab); },
    'named, then back without its name and opened': async (tab) => {
      const page = await lockOf('one-id', tab);
      await unlock(page);
      await takeOver(page, 'two-id');
      await unlock(await lockOf('unmarked', tab));
    },
  };
  for (const [how, go] of Object.entries(firsts)) {
    const tab = new Map();
    await go(tab);
    assert.strictEqual(tab.get('solstone:switched'), 'left', how);
    const second = await lockOf('two-id', tab);
    assert.deepStrictEqual([second.assigned, atField(second)], [[], ORDINARY], `${how}: the second`);
    await takeOver(second, 'one-id');
    const first = await lockOf('one-id', tab);
    assert.deepStrictEqual(atField(first), CHECK, `${how}: the first, with its name`);
    await unlock(first);
    assert.deepStrictEqual([first.covered(), tab.has('solstone:switched')], [false, false], `${how}: opened with its name`);
  }
});

// What is typed keeps a page that can't tell whose it still is. What the owner sees on it is
// the first journal's, whoever answers now.
test('switched: a page that is kept through a switch doesn\'t count the next journal as seen', async () => {
  const tab = new Map();
  const page = await pageOf('unmarked', { tab });
  let stays = 0;
  page.window.solRouter = { startOver() { stays += 1; } };
  assert.strictEqual(tab.get('solstone:switched'), 'left');
  page.policy.journal_id = 'two-id';
  await linkAgain(page);
  await page.clock.advance(0);
  assert.deepStrictEqual([stays > 0, page.assigned, page.covered(), tab.get('solstone:switched')], [true, [], false, 'left'], 'kept, open, and of nobody known');
  // The first one is back, and can say its name and has a PIN by now.
  Object.assign(page.policy, { journal_id: 'one-id', enabled: true, revision: 'r1' });
  await page.window.solDashboardLock.refresh();
  assert.notStrictEqual(atField(await lockOf('one-id', tab)).line, SWITCHED.line, 'it is not called another one');
});

// A journal without a PIN is open at once, but only for somebody who sees it.
const hidden = (page, on) => { page.document.hidden = on; page.document.dispatchEvent({ type: 'visibilitychange' }); };
const unseen = async (tab, options = {}) => {
  const page = makePage({ journal: 'two-id', tab, ...options });
  page.document.hidden = true;
  await page.clock.advance(0);
  assert.strictEqual(page.covered(), false);
  return page;
};
test('switched: a journal without a PIN that nobody has seen open changes nothing', async () => {
  // The first one is back before the owner is.
  let { tab } = await SWITCHES['an open page']();
  let page = await unseen(tab);
  await takeOver(page, 'one-id');
  assert.deepStrictEqual(atField(await lockOf('one-id', tab)), CHECK, 'the first is back');
  // The second one gets its PIN before the owner is back, or just as they are.
  for (const seen of [false, true]) {
    ({ tab } = await SWITCHES['an open page']());
    page = await unseen(tab);
    page.sources[0].open();
    await page.clock.advance(0);
    Object.assign(page.policy, { enabled: true, revision: 'r5' });
    if (seen) hidden(page, false);
    await beatOn(page, 'r5');
    if (!seen) hidden(page, false);
    await page.clock.advance(0);
    assert.deepStrictEqual([page.covered(), atField(page)], [true, SWITCHED], `a PIN, ${seen ? 'heard once it is seen' : 'heard unseen'}`);
  }
  // The page is on its way out, or the phone shows something else.
  ({ tab } = await SWITCHES['an open page']());
  page = await unseen(tab);
  page.window.dispatchEvent({ type: 'pagehide', persisted: true });
  page.document.hidden = false;
  await page.window.solDashboardLock.refresh();
  assert.deepStrictEqual([page.covered(), tab.has('solstone:switched')], [false, true], 'put away');
  // Its PIN is turned off and on again behind another tab.
  ({ tab } = await SWITCHES['an open page']());
  page = await lockOf('two-id', tab);
  hidden(page, true);
  Object.assign(page.policy, { enabled: false, revision: 'off' });
  await page.window.solDashboardLock.refresh();
  Object.assign(page.policy, { enabled: true, revision: 'r9' });
  await page.window.solDashboardLock.refresh();
  hidden(page, false);
  await page.clock.advance(0);
  assert.deepStrictEqual([page.covered(), atField(page)], [true, SWITCHED], 'a PIN off and on');
  // The phone's own lock is in front of it.
  ({ tab } = await SWITCHES['an open page']());
  page = makePage({ journal: 'two-id', tab, types: ['dashboardLock.policy', 'dashboardLock.openSettings', 'dashboardLock.lock'] });
  page.window.solDashboardLock.deviceState({ version: 1, supported: true, enabled: true, unlocked: false });
  await page.clock.advance(0);
  assert.deepStrictEqual([page.covered(), tab.has('solstone:switched')], [true, true], 'the phone\'s lock');
  // The question asked as it is seen fails. The next heartbeat says all the same that it is open.
  ({ tab } = await SWITCHES['an open page']());
  page = await unseen(tab);
  page.sources[0].open();
  await page.clock.advance(0);
  page.policyAnswers = false;
  hidden(page, false);
  await flush();
  asksOut(page).forEach((call) => call.fail());
  await flush();
  assert.deepStrictEqual([page.covered(), tab.has('solstone:switched')], [false, true], 'the question failed');
  await beatOn(page, 'off');
  assert.deepStrictEqual([page.covered(), tab.has('solstone:switched')], [false, false], 'a heartbeat');
  // Seen, it is open, and a PIN it gets later is an ordinary one.
  ({ tab } = await SWITCHES['an open page']());
  page = await unseen(tab);
  page.sources[0].open();
  await page.clock.advance(0);
  hidden(page, false);
  await page.clock.advance(0);
  assert.deepStrictEqual([page.covered(), tab.has('solstone:switched')], [false, false], 'seen');
  Object.assign(page.policy, { enabled: true, revision: 'r5' });
  await beatOn(page, 'r5');
  await page.clock.advance(0);
  assert.deepStrictEqual([page.covered(), atField(page)], [true, ORDINARY], 'a PIN after that');
});

test('switched: a page that has left takes nothing of the next one\'s', async () => {
  const tab = new Map();
  const old = await pageOf('one-id', { tab });
  old.window.solLeftBehind = ({ solRoute }) => solRoute.stay !== tab.get('solstone:stay');
  old.window.dispatchEvent({ type: 'pagehide', persisted: true });
  await makePage({ journal: 'two-id', tab, pin: true, entry: { fromBefore: false, loadAgain() {} } }).clock.advance(0);
  const next = await lockOf('two-id', tab);
  assert.deepStrictEqual(atField(next), SWITCHED);
  // The browser brings the old page back whole. Its own question fails while it goes.
  old.policyAnswers = false;
  old.window.dispatchEvent({ type: 'pageshow', persisted: true });
  assert.deepStrictEqual(old.assigned, ['/']);
  await flush();
  asksOut(old).forEach((call) => call.fail());
  await flush();
  old.window.dispatchEvent({ type: 'pagehide', persisted: false });
  assert.deepStrictEqual(atField(await lockOf('two-id', tab)), SWITCHED);
});

test('switched: after the dashboard has opened no lock still says it, asked anew or not', async () => {
  // Locked at once, with no answer to anything yet.
  let { tab } = await SWITCHES['an open page']();
  let page = await lockOf('two-id', tab, { timeout: 0 });
  assert.deepStrictEqual(atField(page), SWITCHED);
  await unlock(page);
  assert.deepStrictEqual([page.covered(), atField(page)], [false, ORDINARY], 'already as it opens');
  page.policyAnswers = false;
  hidden(page, true);
  await page.clock.advance(3000);
  hidden(page, false);
  await page.clock.advance(100);
  assert.deepStrictEqual([page.covered(), atField(page)], [true, ORDINARY], 'locked at once');
  // A locked page with the line is brought back whole, after another page of the tab was opened.
  ({ tab } = await SWITCHES['an open page']());
  page = await lockOf('two-id', tab);
  hidden(page, true);
  page.window.dispatchEvent({ type: 'pagehide', persisted: true });
  await unlock(await lockOf('two-id', tab));
  page.window.solLeftBehind = () => false;
  page.policyAnswers = false;
  hidden(page, false);
  page.window.dispatchEvent({ type: 'pageshow', persisted: true });
  await flush();
  assert.deepStrictEqual([page.covered(), atField(page)], [true, ORDINARY], 'brought back');
});

// A screen reader can be on the line, the label or the mark's words while the owner types.
test('switched: typing and the regular checks write nothing that stays the same', async () => {
  const icon = { svg: '<path/>', color: { hex: '#112233' } };
  for (const mark of [null, { words: ['amber', 'river'], icon1: icon, icon2: icon }]) {
    const { tab } = await SWITCHES['an open page']();
    const page = await lockOf('two-id', tab);
    const written = [];
    for (const id of ['switched', 'prompt', 'words', 'pin']) {
      const node = page.document.getElementById(`dashboard-lock-${id}`);
      for (const what of ['textContent', 'hidden']) {
        let now = node[what];
        Object.defineProperty(node, what, { get: () => now, set: (value) => { written.push(`${id} ${what}`); now = value; } });
      }
      const set = node.setAttribute;
      node.setAttribute = (name, value) => { written.push(`${id} ${name}`); set(name, value); };
      node.replaceChildren = (...all) => { node.textContent = all.map((one) => one.textContent ?? one).join(''); };
    }
    page.policy.mark = mark;
    await page.window.solDashboardLock.refresh();
    assert.deepStrictEqual([written.splice(0), page.document.getElementById('dashboard-lock-words').textContent === 'amber · river'], [mark ? ['words textContent'] : [], !!mark], 'a mark that comes is drawn');
    const target = page.document.getElementById('dashboard-lock-screen');
    const press = (type) => page.window.dispatchEvent({ type, target, stopImmediatePropagation() {}, preventDefault() {} });
    for (let n = 0; n < 4; n += 1) for (const type of ['keydown', 'pointerdown', 'click']) press(type);
    const before = page.of('/api/dashboard-lock').length;
    await page.clock.advance(11000);
    assert.ok(page.of('/api/dashboard-lock').length > before + 1, 'the lock was looked at meanwhile');
    assert.deepStrictEqual([written, atField(page)], [[], SWITCHED]);
    // What does change is still written, and only that.
    tab.set('solstone:switched', 'changed');
    press('keydown');
    assert.deepStrictEqual([written, atField(page)], [['switched textContent'], CHECK]);
  }
});

test('switched: once the dashboard has opened a lock is like any other', async () => {
  const { tab } = await SWITCHES['an open page']();
  const page = await lockOf('two-id', tab);
  assert.deepStrictEqual(atField(page), SWITCHED);
  await unlock(page);
  assert.deepStrictEqual([page.covered(), tab.has('solstone:switched')], [false, false], 'opened with its PIN');
  page.window.solDashboardLock.lock();
  await flush();
  assert.deepStrictEqual([page.covered(), atField(page)], [true, ORDINARY], 'locked again');
  assert.deepStrictEqual(atField(await lockOf('two-id', tab)), ORDINARY, 'and reloaded');
  // The second one had no PIN, and gets one later.
  const open = await SWITCHES['an open page']();
  const without = await lockOf('two-id', open.tab, { pin: false });
  assert.deepStrictEqual([without.covered(), open.tab.has('solstone:switched')], [false, false], 'opened without one');
  assert.deepStrictEqual(atField(await lockOf('two-id', open.tab)), ORDINARY);
});

test('switched: a page that knows of no switch says nothing', async () => {
  assert.deepStrictEqual(atField(await lockOf('two-id', new Map())), ORDINARY, 'a new tab');
  // It can't tell: no name before, or none now. And the owner's access ending.
  const unnamed = new Map();
  await makePage({ journal: 'unmarked', tab: unnamed }).clock.advance(0);
  assert.deepStrictEqual(atField(await lockOf('two-id', unnamed)), ORDINARY, 'the tab was in one without a name');
  const doubtful = await nextPage({ journal: 'unmarked' }, { answered: true });
  await doubtful.clock.advance(0);
  assert.deepStrictEqual([doubtful.assigned, doubtful.tab.get('solstone:switched')], [['/'], 'left'], 'one without a name answers');
  assert.deepStrictEqual(atField(await lockOf('two-id', doubtful.tab)), ORDINARY, 'and a lock after it');
  const tab = new Map();
  const same = await lockOf('one-id', tab);
  same.policy.revision = 'another';
  await same.window.solDashboardLock.refresh();
  assert.deepStrictEqual([same.assigned, tab.has('solstone:switched'), atField(same)], [[], false, ORDINARY], 'the same one with a new PIN');
  const fresh = await pageOf('one-id', { tab: new Map() });
  fresh.window.solDashboardLock.startOver('/');
  assert.deepStrictEqual([fresh.assigned, fresh.window.sessionStorage.getItem('solstone:switched')], [['/'], 'left'], 'start fresh');
});

test('switched: a tab that keeps nothing, or something else there, gives an ordinary lock', async () => {
  for (const value of ['', 'word', 'word ', ' ', 'a b c', 'a  b', 'A b', 'a b\n', '{"a":1} b', 'null']) {
    const tab = new Map([['solstone:switched', value]]);
    const page = await lockOf('two-id', tab);
    assert.deepStrictEqual(atField(page), ORDINARY, JSON.stringify(value));
    // Nor does it stand in the way of a real one.
    await takeOver(page, 'three-id');
    assert.deepStrictEqual(atField(await lockOf('three-id', tab)), SWITCHED, `${JSON.stringify(value)}, then a switch`);
  }
  // A browser that refuses the tab's storage still gets the lock, and opens it. If it gives the
  // note back and won't have it changed, the first journal still isn't called another one.
  const refuses = () => { throw new Error('refused'); };
  const kept = async () => Object.assign((await SWITCHES['an open page']()).tab, { set: refuses });
  for (const [journal, tab, shows] of [
    ['two-id', Object.assign(new Map(), { get: refuses, set: refuses, delete: refuses, clear: refuses }), ORDINARY],
    ['two-id', await kept(), SWITCHED],
    ['one-id', await kept(), CHECK],
    ['three-id', await kept(), CHECK],
  ]) {
    const page = await lockOf(journal, tab);
    assert.deepStrictEqual(atField(page), shows, `refused, ${journal}`);
    await unlock(page);
    assert.strictEqual(page.covered(), false);
  }
});

// The head's own answer to whether an address was left behind (shell.html).
function leftBehind(window) {
  const [script] = source('shell.html').match(/window\.solLeftBehind = function[\s\S]*?\n    \};/);
  const page = { sessionStorage: window.sessionStorage, performance: { getEntriesByType: () => [{ type: 'navigate' }] }, window: {} };
  vm.runInNewContext(script, page);
  return page.window.solLeftBehind;
}

test('journal: a page the browser kept comes back only in the journal the tab is still in', async () => {
  for (const [left, stay, opens] of [[null, 'mine', true], ['x', 'mine', true], ['mine', 'theirs', false], [null, 'theirs', false], ['mine', null, false]]) {
    const page = await nextPage();
    await page.clock.advance(0);
    page.window.solLeftBehind = leftBehind(page.window);
    for (const [key, value] of [['solstone:left', left], ['solstone:stay', stay]]) {
      if (value) page.tab.set(key, value === 'mine' ? page.before : value); else page.tab.delete(key);
    }
    page.window.dispatchEvent({ type: 'pageshow', persisted: true });
    assert.deepStrictEqual([page.assigned, dark(page)], opens ? [[], false] : [['/'], true], `${left} ${stay}`);
  }
});

test('journal: nobody says whose it is, so the page offers to try again, and does', async () => {
  const page = await nextPage({ policyAnswers: false });
  for (let n = 0; n < 2; n += 1) {
    page.of('/api/dashboard-lock').at(-1).fail(page.noAnswer());
    await page.clock.advance(0);
  }
  assert.ok(page.may.error?.name === 'JournalUnknown' && !page.may.value);
  page.policyAnswers = true;
  const again = settledState(page.window.solDashboardLock.mayOpen());
  await page.clock.advance(0);
  assert.deepStrictEqual([again.value, page.assigned], [true, []]);
  // One that takes the first one's place is waited for as well, however late that was.
  const newer = await nextPage({ policyAnswers: false });
  await newer.clock.advance(3000);
  newer.sources[0].open();
  await newer.clock.advance(1500);
  assert.strictEqual(newer.of('/api/dashboard-lock').length, 2);
  newer.of('/api/dashboard-lock')[0].fail(newer.noAnswer());
  await newer.clock.advance(1000);
  assert.strictEqual(newer.may.done, false);
  newer.of('/api/dashboard-lock')[1].respond(200, JSON.stringify(newer.policy));
  await newer.clock.advance(0);
  assert.deepStrictEqual([newer.may.value, newer.assigned], [true, []]);
  // A question that is given up as the page is hidden is asked again there, however long it was out.
  const away = await nextPage({ policyAnswers: false });
  await away.clock.advance(5000);
  away.document.hidden = true;
  away.document.dispatchEvent({ type: 'visibilitychange' });
  away.of('/api/dashboard-lock')[0].fail(away.noAnswer());
  await away.clock.advance(0);
  assert.strictEqual(away.may.done, false);
  away.of('/api/dashboard-lock').at(-1).respond(200, JSON.stringify(away.policy));
  await away.clock.advance(0);
  assert.deepStrictEqual([away.may.value, away.of('/api/dashboard-lock').length], [true, 2]);
  // One question that hangs is all the owner waits for.
  const slow = await nextPage({ policyAnswers: false });
  await slow.clock.advance(7900);
  assert.strictEqual(slow.may.done, false);
  await slow.clock.advance(200);
  assert.deepStrictEqual([!!slow.may.error, slow.of('/api/dashboard-lock').length, slow.assigned], [true, 1, []]);
});

test('journal: one that answers and can\'t say its name could be another, so the page begins at the start, once', async () => {
  const page = await nextPage({ journal: 'unmarked' });
  await page.clock.advance(0);
  assert.deepStrictEqual([page.may.value, page.assigned, kept(page)], [false, ['/'], [['solstone:left', page.before]]]);
  assert.strictEqual(page.of('/api/dashboard-lock').length, 1);
  // From there on a reload opens as ever, and so it does once the name can be read.
  for (const name of ['unmarked', 'one-id']) {
    const next = makePage({ journal: name, tab: page.tab, entry: { fromBefore: true } });
    const may = settledState(next.window.solDashboardLock.mayOpen());
    await next.clock.advance(0);
    assert.deepStrictEqual([may.value, next.assigned], [true, []], name);
  }
});

test('journal: with nothing to compare, the page goes on, and a journal that gets its name later is the same one', async () => {
  const page = await nextPage({ journal: 'unmarked' }, { heard: false });
  await page.clock.advance(0);
  assert.deepStrictEqual([page.may.value, page.tab.has('solstone:heard')], [true, false]);
  page.sources[0].open();
  await page.clock.advance(0);
  page.policy.journal_id = 'one-id';
  await page.window.solDashboardLock.refresh();
  assert.deepStrictEqual([page.assigned, page.tab.has('solstone:heard'), page.tab.get('solstone:stay')], [[], true, page.before]);
});

test('journal: the end of access darkens the page as well, and a PIN only locks it', async () => {
  const page = await pageOf('one');
  const still = page.window.solContinuity.visit();
  page.window.accessEnded('/init');
  assert.deepStrictEqual([still(), page.left, dark(page), page.assigned], [false, [0], true, ['/init']]);

  const pin = await pageOf(null, { pin: true, grant: true });
  pin.window.solDashboardLock.lock();
  await pin.clock.advance(0);
  assert.deepStrictEqual([pin.covered(), dark(pin), pin.left, pin.assigned, pin.window.sessionStorage.getItem('a notice')],
    [true, false, [], [], 'jane']);
});

test('journal: what sends more without a press asks whose journal answers now', async () => {
  for (const [before, now, cut, answer] of [
    ['one', 'one', false, 'same'], ['one', 'one', true, 'same'],
    ['one', 'two', false, 'other'], ['one', 'two', true, 'other'],
    ['one', 'unmarked', false, 'unproved'], ['one', 'unmarked', true, 'unproved'],
    ['unmarked', 'unmarked', false, 'same'], ['unmarked', 'unmarked', true, 'unproved'],
    ['unmarked', 'one', false, 'unproved'], ['unmarked', 'one', true, 'unproved'],
  ]) {
    const name = `${before}, then ${now}${cut ? ', cut' : ''}`;
    const page = await pageOf(before);
    const whose = page.window.solContinuity.thisJournal();
    assert.strictEqual(await whose(), 'same', name);
    if (cut) page.sources[0].onerror({});
    page.policy.journal_id = now;
    assert.strictEqual(await whose(), answer, name);
    // A name behind a new stream can be another journal's, so this page is over too.
    const over = answer === 'other' || (cut && before === 'unmarked' && now === 'one');
    assert.strictEqual(page.left.length, over ? 1 : 0, name);
    if (over) continue;
    // Once it has had a name, only that name proves it.
    const next = before === 'one' && now === 'unmarked' ? 'unproved' : 'same';
    assert.strictEqual(await page.window.solContinuity.thisJournal()(), next, `${name}: the owner's next press`);
  }
});

test('journal: a name to send is the one in the answer that said same, and there is none before it', async () => {
  for (const name of ['one', 'unmarked']) {
    const page = await pageOf(name);
    const whose = page.window.solContinuity.thisJournal();
    assert.strictEqual(whose.journal, undefined, name);
    page.policy.journal_id = name === 'one' ? 'unmarked' : 'one';
    assert.deepStrictEqual([await whose(), whose.journal], ['unproved', undefined], name);
    page.policy.journal_id = name;
    assert.deepStrictEqual([await whose(), whose.journal], ['same', name]);
    page.policy.journal_id = name === 'one' ? 'unmarked' : 'one';
    assert.deepStrictEqual([await whose(), whose.journal], ['unproved', name], 'another answer leaves it');
  }
});

test('journal: with no stream open yet a name still proves it, and with no name only the press itself goes', async () => {
  const named = await pageOf('one', { stream: false });
  const known = named.window.solContinuity.thisJournal();
  assert.deepStrictEqual([await known(), await known()], ['same', 'same']);
  const page = await pageOf('unmarked', { stream: false });
  const whose = page.window.solContinuity.thisJournal();
  assert.deepStrictEqual([await whose(), await whose()], ['same', 'unproved']);
  page.sources[0].open();
  await page.clock.advance(0);
  const next = page.window.solContinuity.thisJournal();
  assert.deepStrictEqual([await whose(), await next(), await next()], ['unproved', 'same', 'same'], 'the next press goes on');
  // One that opens after the press, before the first question or its answer, doesn't stand in for the one that wasn't there.
  for (const asked of [false, true]) {
    const early = await pageOf('unmarked', { stream: false });
    const press = early.window.solContinuity.thisJournal();
    const first = asked ? press() : null;
    early.sources[0].open();
    assert.ok(early.window.appEvents.openStream(), 'it is open now');
    assert.deepStrictEqual([await (first || press()), await press(), await press()], ['same', 'unproved', 'unproved'], `asked before it opened: ${asked}`);
  }
});

test('journal: a stream that opens before the press has its answer doesn\'t let the next journal pass for it', async () => {
  for (const [press, next, answer] of [['unmarked', 'two', 'unproved'], ['one', 'unmarked', 'unproved'], ['one', 'two', 'other'], ['one', 'one', 'same'], ['unmarked', 'unmarked', 'same']]) {
    const page = await pageOf(press, { stream: false, policyAnswers: false });
    page.of('/api/dashboard-lock').forEach((call) => call.respond(500));
    await flush();
    const whose = page.window.solContinuity.thisJournal();
    const atPress = page.of('/api/dashboard-lock').at(-1);
    page.sources[0].open();
    atPress.respond(200, JSON.stringify({ ...page.policy, journal_id: press }));
    await flush();
    page.policy.journal_id = next;
    page.policyAnswers = true;
    assert.deepStrictEqual([await whose(), whose.journal], [answer, answer === 'same' ? press : undefined], `${press}, then ${next}`);
  }

  // The press's own read fails, and a stream opens under the first question. What that
  // answer said still holds, though it is asked again.
  for (const [press, next, answer] of [['unmarked', 'two', 'unproved'], ['one', 'unmarked', 'unproved'], ['one', 'two', 'other'], ['one', 'one', 'same'], ['unmarked', 'unmarked', 'same']]) {
    const page = await pageOf(press, { stream: false, policyAnswers: false });
    page.of('/api/dashboard-lock').forEach((call) => call.respond(500));
    await flush();
    const whose = page.window.solContinuity.thisJournal();
    page.of('/api/dashboard-lock').at(-1).respond(500);
    await flush();
    const said = settledState(whose());
    const first = page.of('/api/dashboard-lock').at(-1);
    page.sources[0].open();
    page.policy.journal_id = next;
    page.policyAnswers = true;
    first.respond(200, JSON.stringify({ ...page.policy, journal_id: press }));
    await flush();
    assert.deepStrictEqual([said.value, whose.journal], [answer, answer === 'same' ? press : undefined], `the first answer: ${press}, then ${next}`);
  }

  // Two without a name: once a stream has broken under the first question, nothing ties them together.
  const page = await pageOf('unmarked', { stream: false });
  const whose = page.window.solContinuity.thisJournal();
  page.sources[0].open();
  page.policyAnswers = false;
  const said = settledState(whose());
  const first = page.of('/api/dashboard-lock').at(-1);
  await linkAgain(page);
  page.policyAnswers = true;
  first.respond(200, JSON.stringify(page.policy));
  await flush();
  page.of('/api/dashboard-lock').forEach((call) => call.respond(200, JSON.stringify(page.policy)));
  await flush();
  assert.deepStrictEqual([said.value, whose.journal], ['unproved', undefined]);
});

// The link breaks, and the page opens another stream, to whoever answers there now.
async function linkAgain(page) {
  page.sources.at(-1).onerror({});
  while (page.sources.at(-1).closed) {
    page.of('/api/system/about').forEach((call) => call.respond(200));
    await page.clock.advance(100);
  }
  page.sources.at(-1).open();
}

test('journal: an answer from before the link changed is not taken for who answers now', async () => {
  for (const [before, now, answer] of [['one', 'two', 'other'], ['one', 'one', 'same'], ['one', 'unmarked', 'unproved'], ['unmarked', 'unmarked', 'unproved']]) {
    const page = await pageOf(before);
    const whose = page.window.solContinuity.thisJournal();
    page.policyAnswers = false;
    const said = settledState(whose());
    const first = page.of('/api/dashboard-lock').at(-1);
    await linkAgain(page);
    // The page asks on its own account as well when it is back.
    const others = page.of('/api/dashboard-lock').length;
    first.respond(200, JSON.stringify({ ...page.policy, journal_id: before }));
    await flush();
    assert.deepStrictEqual([said.done, whose.journal, page.of('/api/dashboard-lock').length], [false, undefined, others + 1], `${before}, then ${now}: it asks again`);
    page.of('/api/dashboard-lock').at(-1).respond(200, JSON.stringify({ ...page.policy, journal_id: now }));
    await flush();
    assert.deepStrictEqual([said.value, whose.journal], [answer, answer === 'same' ? before : undefined], `${before}, then ${now}`);
  }

  // Lost under the question, with nothing open since: it is asked again, and a name says it.
  for (const [name, then, said] of [['one', 200, 'same'], ['one', 0, 'unread'], ['unmarked', 200, 'unproved']]) {
    const lost = await pageOf(name);
    lost.policyAnswers = false;
    const cut = settledState(lost.window.solContinuity.thisJournal()());
    const out = lost.of('/api/dashboard-lock').at(-1);
    lost.sources[0].onerror({});
    out.respond(200, JSON.stringify(lost.policy));
    await flush();
    assert.strictEqual(cut.done, false, name);
    const again = lost.of('/api/dashboard-lock').at(-1);
    assert.notStrictEqual(again, out, name);
    if (then) again.respond(then, JSON.stringify(lost.policy));
    else again.respond(503, '');
    await flush();
    assert.strictEqual(cut.value, said, `${name}, ${then}`);
  }

  // A link that changes under every answer ends it as well.
  const restless = await pageOf('one');
  restless.policyAnswers = false;
  const never = settledState(restless.window.solContinuity.thisJournal()());
  for (let turn = 0; turn < 3; turn += 1) {
    const asked = restless.of('/api/dashboard-lock').at(-1);
    assert.strictEqual(never.done, false, `answer ${turn + 1}`);
    await linkAgain(restless);
    asked.respond(200, JSON.stringify(restless.policy));
    await flush();
  }
  assert.strictEqual(never.value, 'unread');
});

test('journal: a name read at the press counts only while the link of the press is there', async () => {
  const page = await pageOf('one', { policyAnswers: false });
  const whose = page.window.solContinuity.thisJournal();
  const atPress = page.of('/api/dashboard-lock').at(-1);
  await linkAgain(page);
  page.policy.journal_id = 'two';
  atPress.respond(200, JSON.stringify(page.policy));
  page.policyAnswers = true;
  assert.deepStrictEqual([await whose(), whose.journal], ['unproved', undefined]);
});

test('journal: a name that wasn\'t known yet is read at the press', async () => {
  const page = await pageOf('one', { policyAnswers: false });
  const [early, cut] = [0, 1].map(() => {
    const asks = page.window.solContinuity.thisJournal();
    page.of('/api/dashboard-lock').at(-1).respond(500);
    return asks;
  });
  page.policyAnswers = true;
  const out = policyReads(page);
  const whose = page.window.solContinuity.thisJournal();
  assert.strictEqual(policyReads(page), out + 1, 'not the answer to a read that was already out');
  assert.deepStrictEqual([await whose(), await early()], ['same', 'same'], 'or at the first send, when nothing came between');
  page.sources[0].onerror({});
  assert.deepStrictEqual([await whose(), await cut()], ['same', 'unproved']);
  page.policy.journal_id = 'two';
  assert.strictEqual(await whose(), 'other');
});

test('journal: what comes out of the page\'s memory goes on only in the journal that said its name', async () => {
  const page = await pageOf('one');
  const { sameJournal } = page.window.solDashboardLock;
  page.policyAnswers = false;
  page.window.solDashboardLock.refresh();
  const out = policyReads(page);
  const asked = sameJournal();
  assert.strictEqual(policyReads(page), out + 1, 'not the answer to a read that was already out');
  page.of('/api/dashboard-lock').filter((call) => !call.settled).forEach((call) => call.respond(503));
  assert.strictEqual(await asked, 'unread');
  page.policyAnswers = true;
  // A journal that can't read its name for a moment answers without it.
  for (const [name, cut, answer] of [
    ['one', false, 'same'], ['unmarked', false, 'unread'], ['one', false, 'same'],
    ['unmarked', true, 'unread'], ['one', false, 'same'], ['unmarked', false, 'unread'], ['two', false, 'other'],
  ]) {
    if (cut) page.sources.at(-1).onerror({});
    page.policy.journal_id = name;
    assert.deepStrictEqual([await sameJournal(), page.left.length], [answer, answer === 'other' ? 1 : 0], `${name}${cut ? ', cut' : ''}`);
  }
  assert.deepStrictEqual(page.assigned, ['/']);
});

test('journal: a first stream that fails parts the page from the journal it had an answer from, and from no other', async () => {
  // Whether anything had come before the break, and who is there after it.
  for (const [had, who, answer] of [
    ['nothing', 'one', 'same'], ['nothing', 'two', 'same'],
    ['a read', 'one', 'other'], ['a read', 'two', 'other'],
    ['its name', 'one', 'same'], ['its name', 'two', 'other'],
  ]) {
    const why = `${had}, then ${who}`;
    const page = await pageOf('one', { stream: false, policyAnswers: false });
    const names = () => page.of('/api/dashboard-lock').filter((call) => !call.settled);
    assert.strictEqual(names().length, 1, `${why}: it asks as the page begins`);
    const read = settledState(page.window.apiJson('/api/shell'));
    await flush();
    assert.strictEqual(page.of('/api/shell').length, 1, `${why}: and holds nothing for it`);
    if (had === 'a read') page.of('/api/shell')[0].respond(200, '{"n":1}');
    if (had === 'its name') names()[0].respond(200, JSON.stringify(page.policy));
    await flush();
    names().forEach((call) => call.fail(page.noAnswer()));
    if (had !== 'a read') page.of('/api/shell')[0].fail(page.noAnswer());
    page.sources[0].onerror({});
    await flush();
    page.policy.journal_id = who;
    page.policyAnswers = true;
    const sent = page.of('/api/shell').length;
    await reopen(page);
    assert.strictEqual(page.sources.length, 2, why);
    if (answer === 'other') assert.strictEqual(page.of('/api/shell').length, sent, `${why}: nothing went to it`);
    if (answer !== 'other') assert.strictEqual(await page.window.solDashboardLock.sameJournal(), answer, why);
    assert.strictEqual(page.left.length, answer === 'other' ? 1 : 0, why);
    for (let n = 0; n < 10 && !read.done; n += 1) {
      page.of('/api/shell').forEach((call) => call.respond(200, '{"n":2}'));
      await flush();
      await page.clock.advance(500);
    }
    // A restart on the way costs the page nothing.
    if (answer === 'same') same(read.value, { n: 2 }, why);
  }

  // Asked directly, with no stream there: an answer without a name is no answer then.
  const page = await pageOf(null, { policyAnswers: false });
  page.sources[0].onerror({});
  page.policyAnswers = true;
  page.policy.journal_id = 'unmarked';
  assert.strictEqual(await page.window.solDashboardLock.sameJournal(), 'nameless');
  assert.strictEqual(page.window.solDashboardLock.proven, false);
});

// A view's own first read, once the stream has broken since the page began.
test('sent at first: no read goes while the page isn\'t sure whose journal answers, and none waits for ever', async () => {
  const ends = {
    one: { value: 1, left: 0 }, two: { value: null, left: 1 }, unread: { value: null, left: 0 }, unmarked: { value: null, left: 0 }
  };
  for (const plain of [false, true]) {
    for (const shown of [false, true]) {
      for (const [who, end] of Object.entries(ends)) {
        const why = `${plain ? 'fetch' : 'apiJson'}, ${shown ? 'shown again' : 'the stream is back'}, ${who}`;
        const page = await pageOf('one', shown ? { start: state(1, 'visible') } : {});
        page.policyAnswers = false;
        if (shown) page.says(state(2, 'hidden'));
        else page.sources[0].onerror({});
        await page.clock.advance(1000);
        page.policy.journal_id = who === 'unread' ? 'one' : who;
        if (shown) page.says(state(3, 'visible'));
        await reopen(page);
        const names = () => page.of('/api/dashboard-lock').filter((call) => !call.settled).length;
        const own = names();
        const read = settledState(plain ? page.window.fetch(WORDS).then((response) => response.json()) : page.window.apiJson(WORDS));
        const second = settledState(page.window.apiJson('/app/items/api/list'));
        await flush();
        await page.clock.advance(1500);
        assert.deepStrictEqual([page.of(WORDS).length, page.of('/app/items/api/list').length], [0, 0], `${why}: not before it has said`);
        assert.deepStrictEqual([own > 0, names()], [true, own], `${why}: the page's own question does for all of them`);
        for (let n = 0; n < 60 && !(read.done && second.done); n += 1) {
          page.of('/api/dashboard-lock').filter((call) => !call.settled)
            .forEach((call) => (who === 'unread' ? call.respond(503) : call.respond(200, JSON.stringify(page.policy))));
          page.of('/api/system/about').filter((call) => !call.settled).forEach((call) => call.respond(200));
          [WORDS, '/app/items/api/list'].flatMap((url) => page.of(url)).forEach((call) => call.respond(200, '{"n":1}'));
          await flush();
          await page.clock.advance(500);
        }
        assert.strictEqual(page.left.length, end.left, why);
        assert.strictEqual(page.of(WORDS).length, end.value ? 1 : 0, why);
        // On a page that is on its way out nothing has to end.
        if (end.left) continue;
        assert.ok(read.done && second.done, `${why}: it ended`);
        if (end.value) same(read.value, { n: 1 }, why);
        else assert.strictEqual(page.window.readOutcome(read.error), 'transient', why);
      }
    }
  }
});

test('sent at first: a page opened cold holds nothing, and one whose journal never had a name still reads', async () => {
  const cold = await pageOf('one', { stream: false, policyAnswers: false });
  settledState(cold.window.apiJson(WORDS));
  settledState(cold.window.fetch('/app/items/api/list'));
  assert.deepStrictEqual([cold.of(WORDS).length, cold.of('/app/items/api/list').length], [1, 1], 'in the same turn');
  // The first stream fails with nothing answered yet, and the page is asking whether the link works.
  cold.sources[0].onerror({});
  await cold.clock.advance(100);
  assert.ok(cold.of('/api/system/about').some((call) => !call.settled));
  settledState(cold.window.apiJson('/app/items/api/one'));
  assert.strictEqual(cold.of('/app/items/api/one').length, 1, 'nor then');

  const page = await pageOf('unmarked', { start: state(1, 'visible') });
  const parked = settledState(page.window.apiJson(WORDS));
  await flush();
  page.says(state(2, 'hidden'));
  await page.clock.advance(1000);
  page.says(state(3, 'visible'));
  await reopen(page);
  await page.clock.advance(5000);
  assert.strictEqual(page.of(WORDS).length, 1, 'what was out before could be of another');
  assert.strictEqual(page.window.readOutcome(parked.error), 'transient');
  const read = settledState(page.window.apiJson(WORDS));
  await flush();
  assert.strictEqual(page.of(WORDS).length, 2, 'what the view asks now goes');
  page.of(WORDS)[1].respond(200, '{"n":1}');
  await flush();
  same(read.value, { n: 1 });
});

// The PIN and whose lock it is for. A made-up PIN; only whether one went out is looked at.
const pins = (page) => page.of('/api/dashboard-lock/verify', 'POST').length;
const enterPin = async (page) => {
  page.document.getElementById('dashboard-lock-pin').value = '1234';
  page.document.getElementById('dashboard-lock-form').dispatchEvent({ type: 'submit', preventDefault() {} });
  await flush();
};
const asksOut = (page) => page.of('/api/dashboard-lock').filter((call) => !call.settled);
const typedPin = (page) => page.document.getElementById('dashboard-lock-pin').value;
const lockedPage = async (name = 'one', options = {}) => {
  const page = await pageOf(name, { pin: true, grant: true, journal: name, ...options });
  assert.strictEqual(page.window.solDashboardLock.journalName, name);
  page.window.solDashboardLock.lock();
  await flush();
  assert.ok(page.covered());
  page.policyAnswers = false;
  return page;
};
const says = (page, policy = {}) => asksOut(page).forEach((call) => call.respond(200, JSON.stringify({ ...page.policy, ...policy })));

// Another lock where the page's own was. What was open in the page stays covered, and it keeps the
// lock it has, until the one that answers is shown to be the same journal's.
const strange = {
  'another PIN': { revision: 'another' },
  'no PIN': { enabled: false, revision: 'off' },
  'a mark and another PIN': { journal_id: 'two', revision: 'another' },
  'a mark and no PIN': { journal_id: 'two', enabled: false, revision: 'off' }
};
const panel = (page) => {
  const hidden = (id) => page.document.getElementById(`dashboard-lock-${id}`).hidden;
  return { tryAgain: !hidden('offline'), startFresh: !hidden('today'), asks: !hidden('form') };
};
const HELD = { tryAgain: true, startFresh: true, asks: false };
const beatOn = async (page, revision) => { page.sources.at(-1).dispatchEvent({ type: 'heartbeat', data: JSON.stringify({ dashboard_lock_revision: revision }) }); await flush(); };
const askAgain = async (page) => { page.document.getElementById('dashboard-lock-retry').dispatchEvent({ type: 'click', preventDefault() {} }); await flush(); };

test('the PIN: it goes once the journal has said that it is the one whose lock is on the screen, named or not', async () => {
  for (const name of ['one', 'unmarked']) {
    const page = await lockedPage(name);
    await enterPin(page);
    assert.deepStrictEqual([pins(page), asksOut(page).length], [0, 1], name);
    says(page);
    await flush();
    assert.strictEqual(pins(page), 1, name);
    page.of('/api/dashboard-lock/verify', 'POST')[0].respond(200, JSON.stringify(page.policy));
    await flush();
    assert.strictEqual(page.covered(), false, name);
  }
});

test('the PIN: a page that starts locked, with no stream there yet, asks first as well', async () => {
  for (const name of ['one', 'unmarked']) {
    for (const other of [null, 'two', 'unmarked']) {
      const why = `${name}${other ? `, ${other} answers` : ''}`;
      const page = makePage({ start: state(1, 'visible'), pin: true, scripts: BEFORE_PIN, journal: name });
      await page.clock.advance(0);
      assert.ok(page.covered(), why);
      page.policyAnswers = false;
      await enterPin(page);
      assert.deepStrictEqual([pins(page), asksOut(page).length], [0, 1], `${why}: asked, not sent`);
      says(page, other ? { journal_id: other, revision: 'another' } : {});
      await flush();
      assert.deepStrictEqual([pins(page), typedPin(page)], [other ? 0 : 1, ''], why);
      if (other) continue;
      page.of('/api/dashboard-lock/verify', 'POST')[0].respond(200, JSON.stringify(page.policy));
      await flush();
      assert.strictEqual(page.booted(), 1, why);
    }
  }
});

test('the PIN: another journal never gets it, on a link that broke or one that went dead without a word', async () => {
  for (const broken of [true, false]) {
    // A journal without a name is told by its lock.
    for (const [name, other] of [['one', 'two'], ['one', 'unmarked'], ['unmarked', 'two'], ['unmarked', 'unmarked']]) {
      const why = `${name} to ${other}, ${broken ? 'broken' : 'dead'}`;
      const page = await lockedPage(name);
      if (broken) page.sources[0].onerror({});
      await enterPin(page);
      for (let k = 0; k < 3; k += 1) { says(page, { journal_id: other, revision: 'another' }); await flush(); }
      assert.deepStrictEqual([pins(page), typedPin(page), page.covered()], [0, '', true], why);
      if (name === 'one' && other === 'two') assert.strictEqual(page.left.length, 1, `${why}: the page is left`);
      else {
        // It keeps its lock and asks for no PIN, however often it is tried again.
        for (let again = 0; again < 2; again += 1) {
          assert.deepStrictEqual(panel(page), HELD, why);
          await askAgain(page);
          for (let k = 0; k < 3; k += 1) { says(page, { journal_id: other, revision: 'another' }); await flush(); }
        }
        assert.deepStrictEqual([pins(page), page.left.length], [0, 0], why);
        page.policyAnswers = true;
        await askAgain(page);
        await enterPin(page);
        assert.strictEqual(pins(page), 1, `${why}: its own journal is back`);
      }
    }
  }
});

test('the PIN: a question that hangs ends in a lock that can be tried again, and nothing goes later by itself', async () => {
  const page = await lockedPage();
  await enterPin(page);
  await page.clock.advance(9000);
  assert.deepStrictEqual([pins(page), typedPin(page), page.covered(), page.document.getElementById('dashboard-lock-offline').hidden], [0, '', true, false]);
  says(page);
  page.policyAnswers = true;
  await page.clock.advance(60000);
  assert.strictEqual(pins(page), 0, 'not by itself');
  page.document.getElementById('dashboard-lock-retry').dispatchEvent({ type: 'click', preventDefault() {} });
  await flush();
  await enterPin(page);
  assert.strictEqual(pins(page), 1, 'entered again');
});

test('the PIN: a tab hidden while it waits drops it, and coming back sends nothing', async () => {
  const page = await lockedPage();
  await enterPin(page);
  page.document.hidden = true;
  page.document.dispatchEvent({ type: 'visibilitychange' });
  says(page);
  await flush();
  assert.deepStrictEqual([pins(page), typedPin(page)], [0, '']);
  page.document.hidden = false;
  page.document.dispatchEvent({ type: 'visibilitychange' });
  page.policyAnswers = true;
  says(page);
  await page.clock.advance(60000);
  assert.deepStrictEqual([pins(page), page.covered()], [0, true]);
  await enterPin(page);
  assert.strictEqual(pins(page), 1, 'entered again');
});

test('the PIN: another stream while it waits makes the answer too old, and it is asked once more', async () => {
  const page = await lockedPage();
  await enterPin(page);
  const first = asksOut(page)[0];
  page.sources[0].onerror({});
  await page.clock.advance(3000);
  page.sources.at(-1).open();
  first.respond(200, JSON.stringify(page.policy));
  await flush();
  assert.strictEqual(pins(page), 0, 'that answer can be from before');
  assert.ok(asksOut(page).length >= 1);
  says(page);
  await flush();
  assert.strictEqual(pins(page), 1);
});

test('the PIN: a lock that has changed meanwhile is read again, and the PIN stays here', async () => {
  for (const now of [{ revision: 'changed' }, { revision: 'changed', timeout_seconds: 60 }]) {
    const why = JSON.stringify(now);
    const page = await lockedPage('one');
    await enterPin(page);
    Object.assign(page.policy, now);
    says(page);
    await flush();
    assert.strictEqual(asksOut(page).length, 1, `${why}: read again`);
    says(page);
    await flush();
    assert.deepStrictEqual([pins(page), typedPin(page), page.covered()], [0, '', true], why);
    await enterPin(page);
    says(page);
    await flush();
    assert.strictEqual(pins(page), 1, `${why}: entered again, for the lock as it is now`);
  }
});

test('the PIN: a journal that has got a name since is known by its lock', async () => {
  const page = await lockedPage('unmarked');
  await enterPin(page);
  assert.strictEqual(page.window.solDashboardLock.journalName, 'unmarked');
  page.policy.journal_id = 'named';
  says(page);
  await flush();
  assert.deepStrictEqual([pins(page), page.window.solDashboardLock.journalName, page.left.length], [1, 'named', 0]);
  page.of('/api/dashboard-lock/verify', 'POST').at(-1).respond(200, JSON.stringify(page.policy));
  await flush();
  assert.strictEqual(page.covered(), false, 'and it opens');
});

test('the PIN: a stream that breaks while it waits, with no other yet, makes the answer too old as well', async () => {
  const page = await lockedPage();
  await enterPin(page);
  const first = asksOut(page)[0];
  page.sources[0].onerror({});
  first.respond(200, JSON.stringify(page.policy));
  await flush();
  assert.strictEqual(pins(page), 0, 'that answer can be from before');
  says(page);
  await flush();
  assert.strictEqual(pins(page), 1);
});

test('the PIN: after a refusal it goes again only to the same journal, for the same press', async () => {
  const refused = async (then) => {
    let restore;
    const page = makePage({ start: state(1, 'visible'), pin: true, scripts: BEFORE_PIN, reply: (message) => (message.type === 'wake' || /wake/.test(JSON.stringify(message)) ? new Promise((resolve) => { restore = () => resolve({ restored: true }); }) : null) });
    page.left = [];
    page.window.addEventListener('sol-dashboard-journal-left', () => page.left.push(1));
    await page.clock.advance(0);
    await enterPin(page);
    assert.strictEqual(pins(page), 1);
    page.policyAnswers = false;
    page.of('/api/dashboard-lock/verify', 'POST')[0].respond(403, '', REFUSED);
    await flush();
    assert.ok(restore, 'access is asked for');
    assert.strictEqual(pins(page), 1, 'nothing goes while access is out');
    await then(page, async () => { restore(); await flush(); });
    await flush();
    return page;
  };
  const same = await refused(async (page, back) => { await back(); assert.strictEqual(pins(page), 1, 'it asks first'); says(page); });
  assert.strictEqual(pins(same), 2);
  const other = await refused(async (page, back) => { await back(); says(page, { journal_id: 'two', revision: 'another' }); });
  assert.deepStrictEqual([pins(other), typedPin(other), other.covered()], [1, '', true], 'another journal behind it');
  const hidden = await refused(async (page, back) => {
    page.document.hidden = true;
    page.document.dispatchEvent({ type: 'visibilitychange' });
    await back();
    page.document.hidden = false;
    page.document.dispatchEvent({ type: 'visibilitychange' });
    says(page);
  });
  await hidden.clock.advance(60000);
  assert.strictEqual(pins(hidden), 1, 'hidden meanwhile');
});

test('the PIN: whatever comes between the answer and the send stops it, however close, the second try as well', async () => {
  const hide = (page) => { page.document.hidden = true; page.document.dispatchEvent({ type: 'visibilitychange' }); };
  const show = (page) => { page.document.hidden = false; page.document.dispatchEvent({ type: 'visibilitychange' }); };
  const breakLink = (page) => page.sources.at(-1).onerror({});
  const secondTry = async (page) => {
    page.of('/api/dashboard-lock/verify', 'POST')[0].respond(403, '', REFUSED);
    await flush();
  };
  for (const [what, act] of [['the tab is hidden', hide], ['the tab is hidden and shown again', (page) => { hide(page); show(page); }], ['the stream breaks', breakLink]]) {
    for (const second of [false, true]) {
      const before = new Set();
      for (let turns = 0; turns < 24; turns += 1) {
        const why = `${what}, ${turns} turns after the answer${second ? ', second try' : ''}`;
        const page = await lockedPage('one', { start: state(1, 'visible'), reply: restoring(true) });
        await enterPin(page);
        if (second) { says(page); await flush(); await secondTry(page); }
        const had = pins(page);
        assert.strictEqual(had, second ? 1 : 0, why);
        let sent = null;
        page.window.addEventListener('sol-dashboard-journal-heard', () => {
          if (sent !== null) return;
          sent = -1;
          let left = turns;
          const turn = () => { if (left > 0) { left -= 1; queueMicrotask(turn); } else { sent = pins(page) - had; act(page); } };
          turn();
        });
        says(page);
        await flush();
        assert.ok(sent === 0 || sent === 1, `${why}: it happened`);
        assert.strictEqual(pins(page) - had, sent, `${why}: nothing goes after it`);
        before.add(sent);
      }
      assert.strictEqual(before.size, 2, `${what}: both sides of the send were met`);
    }
  }
});

test('the PIN: an answer to a press that is over leaves what is typed since alone', async () => {
  const page = await lockedPage();
  await enterPin(page);
  const first = asksOut(page)[0];
  page.document.hidden = true;
  page.document.dispatchEvent({ type: 'visibilitychange' });
  page.document.hidden = false;
  page.document.dispatchEvent({ type: 'visibilitychange' });
  asksOut(page).filter((call) => call !== first).forEach((call) => call.respond(200, JSON.stringify(page.policy)));
  await flush();
  page.document.getElementById('dashboard-lock-pin').value = '56';
  first.respond(200, JSON.stringify({ ...page.policy, revision: 'another' }));
  await flush();
  assert.deepStrictEqual([pins(page), typedPin(page), page.covered()], [0, '56', true]);
});

test('the PIN: one entered while the app has the page off screen is dropped, whenever the page is shown', async () => {
  const shown = (page) => page.says(state(3, 'visible'));
  const answer = async (page) => { says(page); await flush(); };
  const enter = (page, why) => {
    const entered = enterPin(page);
    assert.deepStrictEqual([pins(page), typedPin(page), asksOut(page).length], [0, '', 0], `${why}: at once, before it is shown`);
    return entered;
  };
  const orders = {
    'answered, then shown': async (page, why) => { await enter(page, why); await answer(page); shown(page); },
    'shown, then answered': async (page, why) => { await enter(page, why); shown(page); await flush(); await answer(page); },
    'shown in the same turn': async (page, why) => { const sent = enter(page, why); shown(page); await sent; await answer(page); },
    'typed, never entered': async (page) => { page.document.getElementById('dashboard-lock-pin').value = '12'; await flush(); shown(page); }
  };
  for (const [order, go] of Object.entries(orders)) {
    for (const stream of [true, false]) {
      const why = `${order}, ${stream ? 'a stream' : 'no stream'}`;
      const page = await lockedPage('one', { start: state(1, 'visible'), stream });
      page.says(state(2, 'preparing'));
      await flush();
      await answer(page);
      await go(page, why);
      for (let i = 0; i < 4; i += 1) { await answer(page); await page.clock.advance(500); }
      page.policyAnswers = true;
      await page.clock.advance(60000);
      assert.deepStrictEqual([pins(page), typedPin(page), page.covered()], [0, '', true], why);
      await enterPin(page);
      assert.strictEqual(pins(page), 1, `${why}: entered again`);
      page.of('/api/dashboard-lock/verify', 'POST')[0].respond(200, JSON.stringify(page.policy));
      await flush();
      assert.strictEqual(page.covered(), false, `${why}: and it opens`);
    }
  }
});

test('another lock: a page without a name takes none that it can\'t tell from another journal\'s, whatever asks', async () => {
  const ways = {
    'a submitted PIN': async (page) => { await enterPin(page); },
    'a heartbeat': async (page) => { page.sources[0].onerror({}); await reopen(page); await beatOn(page, 'another'); },
    'coming back to the tab': async (page) => {
      for (const hidden of [true, false]) { page.document.hidden = hidden; page.document.dispatchEvent({ type: 'visibilitychange' }); }
      await flush();
    },
    'back online': async (page) => { page.window.dispatchEvent({ type: 'online' }); await flush(); }
  };
  for (const [what, lock] of Object.entries(strange)) {
    for (const [way, go] of Object.entries(ways)) {
      for (const open of [false, true]) {
        const why = `${what}, ${way}, ${open ? 'open' : 'locked'} before`;
        if (open && way === 'a submitted PIN') continue;
        const page = open ? await pageOf('unmarked', { pin: true, journal: 'unmarked' }) : await lockedPage('unmarked');
        if (open) {
          await enterPin(page);
          page.of('/api/dashboard-lock/verify', 'POST').at(-1).respond(200, JSON.stringify(page.policy));
          await flush();
          assert.strictEqual(page.covered(), false, why);
          page.policyAnswers = false;
        }
        // Its stream has said its number, and can go on looking open while others answer.
        await beatOn(page, 'r1');
        const had = pins(page);
        await go(page);
        for (let i = 0; i < 6; i += 1) { says(page, { ...lock }); await flush(); await page.clock.advance(1000); }
        assert.deepStrictEqual([page.covered(), pins(page) - had, typedPin(page), panel(page)], [true, 0, '', HELD], why);
        assert.deepStrictEqual([page.left.length, page.assigned], [0, []], `${why}: nothing is given up by itself`);
        // Its own journal is back: what was open is there again, behind its own PIN.
        await askAgain(page);
        for (let i = 0; i < 3; i += 1) { says(page); await flush(); }
        assert.deepStrictEqual(panel(page), { tryAgain: false, startFresh: false, asks: true }, `${why}: its own is back`);
        // One that was open is still let in by it, without the PIN.
        assert.strictEqual(page.covered(), !open, `${why}: its own is back`);
        if (!open) {
          page.policyAnswers = true;
          await enterPin(page);
          page.of('/api/dashboard-lock/verify', 'POST').at(-1).respond(200, JSON.stringify(page.policy));
          await flush();
        }
        assert.deepStrictEqual([page.covered(), pins(page) - had, page.left.length], [false, open ? 0 : 1, 0], `${why}: and opens`);
      }
    }
  }
});

test('another lock: a page that knows its journal\'s name takes none without one, a PIN turned off included', async () => {
  for (const lock of [{ journal_id: 'unmarked', revision: 'another' }, { journal_id: 'unmarked', enabled: false, revision: 'off' }]) {
    const why = JSON.stringify(lock);
    const page = await lockedPage('one');
    await askAgain(page);
    says(page, lock);
    await flush();
    assert.deepStrictEqual([page.covered(), panel(page)], [true, HELD], why);
    await askAgain(page);
    says(page);
    await flush();
    assert.deepStrictEqual(panel(page), { tryAgain: false, startFresh: false, asks: true }, `${why}: its own is back`);
  }
});

test('another lock: with nobody pressing, what was open is never shown, not for a moment', async () => {
  for (const name of ['one', 'unmarked']) {
    for (const lock of [{ journal_id: 'unmarked', enabled: false, revision: 'off' }, { journal_id: 'unmarked', revision: 'another' }]) {
      const why = `${name}, ${JSON.stringify(lock)}`;
      const page = await lockedPage(name);
      let shown = 0;
      page.window.addEventListener('sol-dashboard-unlocked', () => { shown += 1; });
      page.sources[0].onerror({});
      await reopen(page);
      for (let i = 0; i < 20; i += 1) {
        await beatOn(page, lock.revision);
        says(page, lock);
        await flush();
        await page.clock.advance(5000);
        assert.strictEqual(page.covered(), true, `${why}: beat ${i}`);
      }
      assert.deepStrictEqual([shown, page.left.length, panel(page)], [0, 0, HELD], why);
    }
  }
});

test('another lock: the same journal\'s new PIN, or none, is taken by its name or from the stream that said the old one', async () => {
  for (const now of [{ revision: 'changed' }, { revision: 'changed', timeout_seconds: 60 }, { enabled: false, revision: 'off' }]) {
    for (const name of ['one', 'unmarked']) {
      for (const hidden of [false, true]) {
        const why = `${name}, ${JSON.stringify(now)}${hidden ? ', said while the tab was hidden' : ''}`;
        const page = await lockedPage(name);
        const show = (yes) => { page.document.hidden = !yes; page.document.dispatchEvent({ type: 'visibilitychange' }); };
        await beatOn(page, 'r1');
        says(page);
        await flush();
        Object.assign(page.policy, now);
        if (hidden) show(false);
        await beatOn(page, now.revision);
        if (hidden) show(true);
        for (let i = 0; i < 3; i += 1) { says(page); await flush(); }
        assert.strictEqual(page.covered(), now.enabled !== false, why);
        assert.deepStrictEqual(panel(page), { tryAgain: false, startFresh: false, asks: now.enabled !== false }, why);
        if (now.enabled === false) continue;
        await enterPin(page);
        says(page);
        await flush();
        assert.strictEqual(pins(page), 1, `${why}: the new one goes`);
      }
    }
  }
});

test('another lock: a new number counts only from the stream that said the old one', async () => {
  const page = await lockedPage('unmarked');
  await beatOn(page, 'r1');
  says(page);
  await flush();
  page.sources[0].onerror({});
  await reopen(page);
  await beatOn(page, 'another');
  for (let i = 0; i < 3; i += 1) { says(page, { revision: 'another' }); await flush(); }
  assert.deepStrictEqual([page.covered(), panel(page)], [true, HELD]);
  // The stream there says the page's own number: that is its own journal again.
  await beatOn(page, 'r1');
  for (let i = 0; i < 3; i += 1) { says(page); await flush(); }
  assert.deepStrictEqual(panel(page), { tryAgain: false, startFresh: false, asks: true });
  await beatOn(page, 'changed');
  for (let i = 0; i < 3; i += 1) { says(page, { revision: 'changed' }); await flush(); }
  assert.deepStrictEqual(panel(page), { tryAgain: false, startFresh: false, asks: true }, 'and can change it');
});

test('another lock: a break before the answer, or an older answer that comes last, doesn\'t undo the rule', async () => {
  for (const now of [{ revision: 'changed' }, { revision: 'changed', timeout_seconds: 60 }, { enabled: false, revision: 'off' }]) {
    // Said on the stream that said the old one, but it breaks before the answer: nobody can tell any more.
    const why = JSON.stringify(now);
    const cut = await lockedPage('unmarked');
    await beatOn(cut, 'r1');
    says(cut);
    await flush();
    await beatOn(cut, now.revision);
    cut.sources[0].onerror({});
    for (let i = 0; i < 3; i += 1) { says(cut, now); await flush(); await cut.clock.advance(1000); }
    await reopen(cut);
    await beatOn(cut, now.revision);
    for (let i = 0; i < 3; i += 1) { says(cut, now); await flush(); }
    assert.deepStrictEqual([cut.covered(), panel(cut)], [true, HELD], `${why}, a break`);
    // The page's question from before the change is answered after the one from behind it.
    const late = await lockedPage('unmarked');
    await beatOn(late, 'r1');
    says(late);
    await flush();
    late.window.dispatchEvent({ type: 'online' });
    await flush();
    const older = asksOut(late);
    assert.strictEqual(older.length, 1, why);
    await beatOn(late, now.revision);
    const newer = asksOut(late).filter((call) => !older.includes(call));
    assert.ok(newer.length >= 1, `${why}: asked again`);
    newer.forEach((call) => call.respond(200, JSON.stringify({ ...late.policy, ...now })));
    await flush();
    older.forEach((call) => call.respond(200, JSON.stringify(late.policy)));
    await flush();
    assert.deepStrictEqual([late.covered(), panel(late)], [now.enabled !== false, { tryAgain: false, startFresh: false, asks: now.enabled !== false }], `${why}, the older last`);
  }
});

test('another lock: an answer that is turned down teaches the page nothing, so the next is turned down too', async () => {
  for (const enabled of [true, false]) {
    const page = await lockedPage('unmarked');
    const lock = { journal_id: 'two', enabled, revision: enabled ? 'another' : 'off' };
    // A question of the shell's own, one that is overtaken by another, and the page's.
    page.window.solDashboardLock.whoAnswers();
    page.window.dispatchEvent({ type: 'online' });
    await flush();
    await beatOn(page, lock.revision);
    for (let i = 0; i < 5; i += 1) {
      says(page, lock);
      await flush();
      assert.strictEqual(page.window.solDashboardLock.journalName, 'unmarked', `${enabled}: after answer ${i + 1}`);
      await askAgain(page);
      page.window.solDashboardLock.whoAnswers();
      await flush();
    }
    says(page, lock);
    await flush();
    assert.deepStrictEqual([page.covered(), panel(page), page.left.length], [true, HELD, 0]);
    // Nor its first page: its own journal is still taken for its own.
    await askAgain(page);
    for (let i = 0; i < 3; i += 1) { says(page); await flush(); }
    assert.deepStrictEqual(panel(page), { tryAgain: false, startFresh: false, asks: true });
  }
});

test('another lock: this tab\'s own change opens it only with a receipt for the lock that is here', async () => {
  const openPage = async (name) => {
    const page = await pageOf(name, { pin: true, grant: true, journal: name });
    await beatOn(page, 'r1');
    assert.strictEqual(page.covered(), false);
    page.policyAnswers = false;
    page.told = () => JSON.parse(page.window.localStorage.getItem('solstone:dashboard-policy') || 'null');
    return page;
  };
  const receipt = (page, fields) => ({ ...page.policy, revision: 'mine', timeout_seconds: 60, ...fields });
  const settle = async (page, fields) => { for (let i = 0; i < 4; i += 1) { says(page, fields); await flush(); } };
  for (const name of ['one', 'unmarked']) {
    for (const beat of ['before', 'after']) {
      const why = `${name}, the heartbeat ${beat} the receipt`;
      const page = await openPage(name);
      const write = page.window.solDashboardLock.beginSettingsWrite();
      if (beat === 'before') await beatOn(page, 'mine');
      write.finish();
      page.window.solDashboardLock.changed(receipt(page), write);
      assert.strictEqual(page.covered(), false, `${why}: this tab stays open`);
      assert.deepStrictEqual([page.told()?.action, page.told()?.revision], ['changed', 'mine'], why);
      if (beat === 'after') await beatOn(page, 'mine');
      await settle(page, { revision: 'mine', timeout_seconds: 60 });
      assert.strictEqual(page.covered(), false, `${why}: and after it`);
    }
    // Late: the lock has changed again since, so this receipt opens nothing and tells nobody.
    const late = await openPage(name);
    const over = late.window.solDashboardLock.beginSettingsWrite();
    over.finish();
    await beatOn(late, 'newer');
    await settle(late, { revision: 'newer' });
    late.window.solDashboardLock.changed(receipt(late), over);
    await settle(late, { revision: 'newer' });
    assert.deepStrictEqual([late.covered(), late.told()], [true, null], `${name}, late`);
    assert.deepStrictEqual(panel(late), { tryAgain: false, startFresh: false, asks: true }, `${name}, late: it asks for the newer PIN`);
  }
  // The first change was given up after its time, and a second is out under the lock that is here now.
  // The first one's receipt comes only then, and doesn't count by the second one's number.
  for (const name of ['one', 'unmarked']) {
    const page = await openPage(name);
    const lock = page.window.solDashboardLock;
    const first = lock.beginSettingsWrite();
    await page.clock.advance(8000);
    assert.strictEqual(first.signal.aborted, true);
    await beatOn(page, 'newer');
    await settle(page, { revision: 'newer' });
    page.policy.revision = 'newer';
    page.policyAnswers = true;
    await enterPin(page);
    page.of('/api/dashboard-lock/verify', 'POST').at(-1).respond(200, JSON.stringify(page.policy));
    await flush();
    assert.strictEqual(page.covered(), false, name);
    page.policyAnswers = false;
    page.window.localStorage.removeItem('solstone:dashboard-policy');
    const second = lock.beginSettingsWrite();
    lock.changed(receipt(page, { revision: 'the first' }), first);
    assert.strictEqual(page.told(), null, `${name}: nobody is told`);
    second.finish();
    await settle(page);
    assert.strictEqual(page.covered(), false, `${name}: the lock that is here still is`);
    lock.changed(receipt(page, { revision: 'the second' }), second);
    assert.deepStrictEqual([page.covered(), page.told()?.revision], [false, 'the second'], name);
  }
  // Of another journal, or of one that doesn't say.
  for (const other of ['two', 'unmarked']) {
    const page = await openPage('one');
    const write = page.window.solDashboardLock.beginSettingsWrite();
    write.finish();
    page.window.solDashboardLock.changed(receipt(page, { journal_id: other }), write);
    await settle(page, { journal_id: other, revision: 'mine' });
    assert.deepStrictEqual([page.covered(), page.told()], [true, null], other);
  }
  // And one with something missing is no receipt.
  for (const fields of [{ journal_id: undefined }, { revision: undefined }, { enabled: undefined }]) {
    const page = await openPage('unmarked');
    const write = page.window.solDashboardLock.beginSettingsWrite();
    write.finish();
    assert.strictEqual(page.window.solDashboardLock.changed(receipt(page, fields), write), false, JSON.stringify(Object.keys(fields)));
    await settle(page);
    assert.deepStrictEqual([page.covered(), page.told()], [false, null], 'the lock as it was still stands');
  }
});

test('another lock: a page without a PIN whose journal has a name takes no lock without one', async () => {
  const page = await pageOf('one');
  page.policyAnswers = false;
  assert.strictEqual(page.covered(), false);
  page.window.dispatchEvent({ type: 'online' });
  await flush();
  says(page, { journal_id: 'unmarked', enabled: true, revision: 'another', timeout_seconds: 300 });
  await flush();
  assert.deepStrictEqual([page.covered(), panel(page)], [true, HELD]);
  await askAgain(page);
  says(page);
  await flush();
  assert.strictEqual(page.covered(), false, 'its own is back');
});

test('another lock: an answer to the PIN itself opens the page only when it is its own journal\'s', async () => {
  for (const name of ['unmarked', 'two']) {
    const page = await lockedPage('one');
    await enterPin(page);
    says(page);
    await flush();
    page.of('/api/dashboard-lock/verify', 'POST').at(-1).respond(200, JSON.stringify({ ...page.policy, journal_id: name }));
    await flush();
    assert.deepStrictEqual([page.covered(), page.left.length], [true, name === 'two' ? 1 : 0], name);
    if (name === 'two') continue;
    assert.deepStrictEqual(panel(page), HELD);
    await askAgain(page);
    says(page);
    await flush();
    assert.deepStrictEqual([page.covered(), panel(page)], [true, { tryAgain: false, startFresh: false, asks: true }], 'and lets nobody in later');
  }
});

test('another lock: a stream that only said there was no PIN says nothing of whose the next lock is', async () => {
  const page = await pageOf('unmarked');
  await beatOn(page, 'off');
  page.policyAnswers = false;
  const own = { enabled: true, revision: 'r1', timeout_seconds: 300 };
  page.window.dispatchEvent({ type: 'online' });
  await flush();
  says(page, own);
  await flush();
  assert.deepStrictEqual([page.covered(), panel(page).asks], [true, true]);
  await beatOn(page, 'another');
  for (let i = 0; i < 3; i += 1) { says(page, { ...own, revision: 'another' }); await flush(); }
  assert.deepStrictEqual([page.covered(), panel(page)], [true, HELD]);
});

test('another lock: an answer from before this stream teaches nothing, though the same is said on it', async () => {
  const page = await lockedPage('unmarked');
  page.window.dispatchEvent({ type: 'online' });
  await flush();
  const older = asksOut(page);
  assert.strictEqual(older.length, 1);
  page.sources[0].onerror({});
  await reopen(page);
  await beatOn(page, 'r1');
  await beatOn(page, 'off');
  older[0].respond(200, JSON.stringify({ ...page.policy, journal_id: 'two', enabled: false, revision: 'off' }));
  await flush();
  assert.deepStrictEqual([page.window.solDashboardLock.journalName, page.left.length, page.covered()], ['unmarked', 0, true]);
});

test('another lock: what is asked about the journal meanwhile is not taken for its own word', async () => {
  for (const [name, lock] of [['unmarked', { revision: 'another' }], ['one', { journal_id: 'unmarked' }]]) {
    const page = await pageOf(name, { pin: true, grant: true, journal: name });
    page.policyAnswers = false;
    const whose = page.window.solContinuity.thisJournal();
    const said = settledState(whose());
    for (let i = 0; i < 4; i += 1) { says(page, lock); await flush(); }
    assert.deepStrictEqual([said.value, page.window.solDashboardLock.journalName], ['unread', name]);
  }
});

test('another lock: an answer with something missing is none, whoever gave it', async () => {
  const whole = { enabled: false, revision: 'off', timeout_seconds: 300, journal_id: 'one' };
  const broken = [['no name', { journal_id: undefined }], ['null for a name', { journal_id: null }], ['an empty name', { journal_id: '' }], ['a number for a name', { journal_id: 7 }], ['no number', { revision: undefined }], ['nothing about a PIN', { enabled: undefined }]];
  for (const name of ['one', 'unmarked']) {
    for (const [what, fields] of broken) {
      for (const way of ['read', 'press', 'overtaken']) {
        const why = `${name}, ${what}, ${way}`;
        const page = await lockedPage(name);
        await beatOn(page, 'r1');
        let shown = 0;
        page.window.addEventListener('sol-dashboard-unlocked', () => { shown += 1; });
        if (way === 'press') await enterPin(page);
        else { page.window.dispatchEvent({ type: 'online' }); await flush(); }
        const out = asksOut(page);
        assert.ok(out.length, why);
        if (way === 'overtaken') { await beatOn(page, 'changed'); page.window.solDashboardLock.whoAnswers(); }
        // Its own stream says that there is no PIN now, and still an answer has to be whole.
        await beatOn(page, 'off');
        for (let k = 0; k < 4; k += 1) { asksOut(page).forEach((call) => call.respond(200, JSON.stringify({ ...whole, ...fields }))); await flush(); }
        assert.deepStrictEqual([page.covered(), shown, pins(page), typedPin(page), page.left.length, page.window.solDashboardLock.journalName], [true, 0, 0, '', 0, name], why);
        await beatOn(page, 'r1');
        for (let k = 0; k < 3; k += 1) { await askAgain(page); says(page); await flush(); }
        assert.deepStrictEqual(panel(page), { tryAgain: false, startFresh: false, asks: true }, `${why}: its own is back`);
        page.policyAnswers = true;
        await enterPin(page);
        page.of('/api/dashboard-lock/verify', 'POST').at(-1).respond(200, JSON.stringify(page.policy));
        await flush();
        assert.strictEqual(page.covered(), false, `${why}: and opens`);
      }
    }
  }
});

test('another lock: a page that is held sends no change to the one that answers, and sends again once its own does', async () => {
  const posts = (page) => page.of('/api/thing', 'POST').length;
  const change = async (page, options) => { const said = settledState(page.window.apiJson('/api/thing', { method: 'POST', body: '{}', ...options })); await flush(); return said; };
  const locks = { ...strange, 'no mark, the same PIN': { journal_id: 'unmarked' }, 'no mark, another PIN': { journal_id: 'unmarked', revision: 'another' }, 'no mark and no PIN': { journal_id: 'unmarked', enabled: false, revision: 'off' } };
  for (const name of ['unmarked', 'one']) {
    for (const [what, lock] of Object.entries(locks)) {
      // The first four are for a page without a name, whose own lock the fifth is.
      if (name === 'one' ? !lock.journal_id || lock.journal_id === 'two' : what.startsWith('no mark, the same')) continue;
      for (const way of ['the page asks', 'something else asks']) {
        const why = `${name}, ${what}, ${way}`;
        const page = await pageOf(name, { pin: true, grant: true });
        let asksForPin = 0;
        page.window.solMoves = { changeStopped() {} };
        page.window.addEventListener('sol-dashboard-pin-needed', () => { asksForPin += 1; });
        await beatOn(page, 'r1');
        const still = page.window.solContinuity.visit();
        page.policyAnswers = false;
        await change(page);
        assert.deepStrictEqual([page.covered(), posts(page)], [false, 1], `${why}: one goes before it`);
        if (way === 'the page asks') page.window.dispatchEvent({ type: 'online' });
        else page.window.solDashboardLock.whoAnswers();
        await flush();
        says(page, lock);
        await flush();
        // From the first such answer, while the page's own question is still out.
        assert.strictEqual(asksOut(page).length, way === 'the page asks' ? 0 : 1, why);
        assert.deepStrictEqual([page.covered(), panel(page), still()], [true, HELD, false], `${why}: work in several steps waits too`);
        for (const options of [undefined, { resumes: true }]) {
          const early = await change(page, options);
          assert.deepStrictEqual([posts(page), early.done && page.window.writeOutcome(early.error)], [1, 'not_sent'], `${why}: at once, ${JSON.stringify(options)}`);
        }
        asksOut(page).forEach((call) => call.respond(503, ''));
        await flush();
        let said = await change(page);
        assert.deepStrictEqual([posts(page), said.done && page.window.writeOutcome(said.error)], [1, 'not_sent'], `${why}: none goes while it is held`);
        // Nor when the next question gets no usable answer.
        await askAgain(page);
        asksOut(page).forEach((call) => call.respond(503, ''));
        await flush();
        said = await change(page);
        assert.deepStrictEqual([posts(page), page.window.writeOutcome(said.error), panel(page), asksForPin], [1, 'not_sent', HELD, 0], `${why}: after a failed answer`);
        await askAgain(page);
        says(page);
        await flush();
        assert.strictEqual(page.covered(), false, `${why}: its own is back`);
        assert.strictEqual(still(), true, why);
        await change(page);
        assert.strictEqual(posts(page), 2, `${why}: and it goes again`);
      }
    }
  }
});

test('another lock: what a page saves as it is hidden goes, unless it has just learned that the lock may not be its own', async () => {
  for (const [lock, sent] of [[{}, 1], [{ journal_id: 'unmarked', revision: 'another' }, 0]]) {
    for (const name of ['unmarked', 'one']) {
      const page = await pageOf(name, { pin: true, grant: true });
      page.window.solMoves = { changeStopped() {} };
      await beatOn(page, 'r1');
      page.policyAnswers = false;
      page.window.solDashboardLock.whoAnswers();
      await flush();
      hide(page, true);
      says(page, lock);
      await flush();
      const said = settledState(page.window.apiJson('/api/thing', { method: 'POST', body: '{}' }));
      await flush();
      assert.strictEqual(page.of('/api/thing', 'POST').length, sent, `${name}, ${JSON.stringify(lock)}`);
      if (!sent) assert.strictEqual(page.window.writeOutcome(said.error), 'not_sent');
      // Back on screen, and its own journal answers: nothing is lost.
      hide(page, false);
      await flush();
      says(page);
      await flush();
      assert.strictEqual(page.covered(), false, `${name}: open again`);
    }
  }
});

test('another lock: an answer from before the lock changed holds the page only until it has asked itself', async () => {
  const page = await pageOf('unmarked', { pin: true, grant: true });
  const lock = page.window.solDashboardLock;
  await beatOn(page, 'r1');
  page.policyAnswers = false;
  lock.whoAnswers();
  await flush();
  const [old] = asksOut(page);
  const write = lock.beginSettingsWrite();
  page.policy.revision = 'its own new one';
  assert.strictEqual(lock.changed({ ...page.policy }, write), true);
  write.finish();
  await flush();
  await beatOn(page, 'its own new one');
  assert.strictEqual(page.covered(), false);
  old.respond(200, JSON.stringify({ ...page.policy, revision: 'r1' }));
  await flush();
  assert.strictEqual(page.covered(), true, 'as far as the page knows it can be another journal\'s');
  says(page);
  await flush();
  assert.deepStrictEqual([page.covered(), panel(page).startFresh], [false, false]);
});

test('another lock: a change that has waited stays here too when the page learns of the lock just before the send, however close', async () => {
  // The other journal has no name, and the page is held. Or it has another one, and the page goes.
  const cases = [['apiJson', {}], ['fetch', {}], ['apiJson', { resumes: true }], ['fetch', { resumes: true }]];
  const others = [
    [true, { journal_id: 'unmarked', revision: 'another' }, 'sol-dashboard-locked'],
    [true, { journal_id: 'two', revision: 'another' }, 'sol-dashboard-journal-left'],
    [false, { journal_id: 'two' }, 'sol-dashboard-journal-left']
  ];
  for (const [by, options, pin, then, marker] of cases.flatMap((one) => others.map((what) => [...one, ...what]))) {
    const met = new Set();
    // The other lock's answer comes this many turns after its own journal's, or before it.
    for (let turns = -16; turns < 16; turns += 1) {
      const why = `${by}, ${JSON.stringify(options)}, ${marker}, ${pin ? 'a PIN' : 'no PIN'}, ${turns} turns`;
      const page = await pageOf('one', pin ? { pin: true, grant: true } : {});
      page.window.solMoves = { changeStopped() {} };
      await beatOn(page, page.policy.revision);
      page.policyAnswers = false;
      page.sources.at(-1).readyState = 0;
      page.sources.at(-1).onerror({});
      await flush();
      const change = sendTyped(page, options, by);
      await flush();
      const own = asksOut(page);
      assert.deepStrictEqual([typed(page), own.length > 0], [0, true], `${why}: it waits, and asks`);
      page.window.solDashboardLock.whoAnswers();
      await flush();
      const other = asksOut(page).filter((call) => !own.includes(call));
      assert.strictEqual(other.length, 1, why);
      let sent = null;
      page.window.addEventListener(marker, () => { sent ??= typed(page); });
      const answers = [
        () => own.forEach((call) => call.respond(200, JSON.stringify(page.policy))),
        () => other[0].respond(200, JSON.stringify({ ...page.policy, ...then }))
      ];
      const [first, second] = turns < 0 ? answers.reverse() : answers;
      let left = Math.abs(turns);
      const turn = () => { if (left > 0) { left -= 1; queueMicrotask(turn); } else second(); };
      first();
      turn();
      await flush();
      assert.ok(sent === 0 || sent === 1, `${why}: it happened`);
      assert.strictEqual(typed(page), sent, `${why}: nothing goes after it`);
      if (!sent) assert.strictEqual(change.done && page.window.writeOutcome(change.error), 'not_sent', why);
      met.add(sent);
    }
    assert.strictEqual(met.size, 2, `${by}, ${JSON.stringify(options)}, ${marker}, ${pin ? 'a PIN' : 'no PIN'}: both sides of the send were met`);
  }
});

const other = { journal_id: 'unmarked', revision: 'another' };
const saysTo = (page, call, policy = {}) => call.respond(200, JSON.stringify({ ...page.policy, ...policy }));

test('another lock: a change the owner pressed that ends in it is told, once, and one that goes on by itself isn\'t', async () => {
  for (const [options, told] of [[{}, 1], [{ resumes: true }, 0]]) {
    for (const by of ['apiJson', 'fetch']) {
      const page = await pageOf('one', { pin: true, grant: true });
      await beatOn(page, 'r1');
      const notices = [];
      page.window.solMoves = { changeStopped: (what) => notices.push(what) };
      page.policyAnswers = false;
      page.sources.at(-1).readyState = 0;
      page.sources.at(-1).onerror({});
      await flush();
      const change = sendTyped(page, options, by);
      await flush();
      says(page, other);
      await flush();
      const why = `${by}, ${JSON.stringify(options)}`;
      assert.deepStrictEqual([typed(page), page.covered(), page.window.writeOutcome(change.error), notices.length], [0, true, 'not_sent', told], why);
      // A page that the owner leaves for a fresh start says nothing more.
      for (const id of ['today', 'leave-yes']) page.document.getElementById(`dashboard-lock-${id}`).dispatchEvent({ type: 'click', preventDefault() {} });
      await flush();
      const last = sendTyped(page, options, by);
      await flush();
      assert.deepStrictEqual([page.assigned, page.window.writeOutcome(last.error), notices.length], [['/'], 'not_sent', told], `${why}, left`);
    }
  }
});

test('another lock: a question asked before the last answer says nothing against it, and an older one opens nothing', async () => {
  // The page's own question is out, a later one meets the other lock, and then the older is answered.
  const page = await pageOf('one', { pin: true, grant: true });
  await beatOn(page, 'r1');
  page.policyAnswers = false;
  page.window.dispatchEvent({ type: 'online' });
  await flush();
  const [older] = asksOut(page);
  page.window.solDashboardLock.whoAnswers();
  await flush();
  saysTo(page, asksOut(page).at(-1), other);
  await flush();
  assert.strictEqual(page.covered(), true);
  saysTo(page, older);
  await flush();
  assert.strictEqual(page.covered(), true, 'the older answer opens nothing');
  assert.strictEqual(asksOut(page).length, 1, 'it has asked anew');
  says(page);
  await flush();
  assert.strictEqual(page.covered(), false, 'and that one does');

  // The older one of two meets the other lock. That may be over: the page stays open and asks.
  page.window.solDashboardLock.whoAnswers();
  page.window.solDashboardLock.whoAnswers();
  await flush();
  const two = asksOut(page);
  assert.strictEqual(two.length, 2);
  saysTo(page, two[1]);
  await flush();
  saysTo(page, two[0], other);
  await flush();
  assert.deepStrictEqual([page.covered(), page.window.solDashboardLock.held, asksOut(page).length], [false, true, 1]);
  says(page);
  await flush();
  assert.strictEqual(page.window.solDashboardLock.held, false);

  // The other way round: a question from before the PIN changed is answered while the new PIN is on its way.
  const late = await pageOf('unmarked', { pin: true, grant: true });
  await beatOn(late, 'r1');
  late.policyAnswers = false;
  late.window.solDashboardLock.whoAnswers();
  late.window.solDashboardLock.whoAnswers();
  await flush();
  const [old, another] = asksOut(late);
  late.policy.revision = 'its new one';
  await beatOn(late, 'its new one');
  asksOut(late).filter((call) => ![old, another].includes(call)).forEach((call) => saysTo(late, call));
  await flush();
  assert.deepStrictEqual(panel(late), { tryAgain: false, startFresh: false, asks: true }, 'it asks for the new PIN');
  saysTo(late, another, { revision: 'r1' });
  await flush();
  assert.deepStrictEqual(panel(late), { tryAgain: false, startFresh: false, asks: true }, 'and goes on asking for it');
  asksOut(late).filter((call) => call !== old).forEach((call) => saysTo(late, call));
  await flush();
  await enterPin(late);
  asksOut(late).filter((call) => call !== old).forEach((call) => saysTo(late, call));
  await flush();
  assert.strictEqual(pins(late), 1);
  assert.strictEqual(late.window.solDashboardLock.held, false);
  saysTo(late, old, { revision: 'r1' });
  await flush();
  assert.strictEqual(late.window.solDashboardLock.held, true, 'it can be another journal\'s now, so nothing goes till that is told');
  saysTo(late, late.of('/api/dashboard-lock/verify', 'POST')[0]);
  await flush();
  assert.strictEqual(late.covered(), false, 'the PIN opens it');
});

test('another lock: while this tab saves its own change it stays as it is, and sends no other until that is settled', async () => {
  for (const ends of ['the receipt', 'no receipt']) {
    const page = await pageOf('unmarked', { pin: true, grant: true });
    await beatOn(page, 'r1');
    page.window.solMoves = { changeStopped() {} };
    page.policyAnswers = false;
    const lock = page.window.solDashboardLock;
    const write = lock.beginSettingsWrite('r1');
    lock.whoAnswers();
    await flush();
    // Its own new number, before the receipt and before the stream says it: it could be anyone's.
    says(page, { revision: 'mine' });
    await flush();
    assert.deepStrictEqual([page.covered(), asksOut(page).length], [false, 0], ends);
    const change = sendTyped(page);
    await flush();
    assert.deepStrictEqual([typed(page), page.window.writeOutcome(change.error)], [0, 'not_sent'], ends);
    page.policy.revision = 'mine';
    write.finish();
    if (ends === 'the receipt') {
      assert.strictEqual(lock.changed({ ...page.policy }, write), true);
      await flush();
      assert.strictEqual(page.covered(), false, ends);
      sendTyped(page);
      await flush();
      assert.strictEqual(typed(page), 1, `${ends}: and what is changed then goes`);
    } else {
      await flush();
      says(page);
      await flush();
      assert.deepStrictEqual([page.covered(), panel(page)], [true, HELD], ends);
    }
  }
});

test('another lock: a page that only sends nothing for now asks again when its question was dropped', async () => {
  for (const pin of [true, false]) {
    const why = pin ? 'a PIN' : 'no PIN';
    const page = await pageOf('one', pin ? { pin: true, grant: true } : {});
    page.window.solMoves = { changeStopped() {} };
    await beatOn(page, page.policy.revision);
    page.policyAnswers = false;
    const lock = page.window.solDashboardLock;
    lock.whoAnswers();
    lock.whoAnswers();
    await flush();
    const [older, newer] = asksOut(page);
    saysTo(page, newer);
    await flush();
    saysTo(page, older, { journal_id: 'unmarked', enabled: true, revision: 'another' });
    await flush();
    // Settings begins a save, which drops the question that is out, and the save is refused.
    const write = lock.beginSettingsWrite();
    says(page);
    await flush();
    write.finish();
    await flush();
    assert.deepStrictEqual([page.covered(), lock.held], [false, true], why);
    const refused = sendTyped(page);
    await flush();
    assert.deepStrictEqual([typed(page), page.window.writeOutcome(refused.error)], [0, 'not_sent'], `${why}: meanwhile none goes`);
    await beatOn(page, page.policy.revision);
    says(page);
    await flush();
    assert.deepStrictEqual([page.covered(), lock.held], [false, false], `${why}: the next heartbeat has it ask`);
    for (let n = 0; n < 4; n += 1) { await page.clock.advance(5000); await beatOn(page, page.policy.revision); }
    assert.strictEqual(typed(page), 0, `${why}: the refused one doesn't go by itself later`);
    sendTyped(page);
    await flush();
    assert.strictEqual(typed(page), 1, `${why}: and a new press goes, once`);
  }
});

test('another lock: the page\'s own question from before the last answer covers nothing either', async () => {
  const page = await pageOf('one', { pin: true, grant: true });
  await beatOn(page, 'r1');
  page.policyAnswers = false;
  const lock = page.window.solDashboardLock;
  page.window.dispatchEvent({ type: 'online' });
  await flush();
  const [own] = asksOut(page);
  const waits = settledState(lock.refresh());
  lock.whoAnswers();
  await flush();
  saysTo(page, asksOut(page).at(-1));
  await flush();
  saysTo(page, own, other);
  await flush();
  assert.deepStrictEqual([page.covered(), lock.held, asksOut(page).length], [false, true, 1], 'it asks anew');
  assert.strictEqual(waits.done, false, 'whoever waited for the first waits for this one');
  says(page, other);
  await flush();
  assert.deepStrictEqual([page.covered(), panel(page), waits.done], [true, HELD, true], 'and that answer counts');
});

test('another lock: a page that only sends nothing for now is held once its own question ends without an answer', async () => {
  for (const pin of [true, false]) {
    for (const ends of ['503', 'nothing', 'no connection']) {
      const why = `${pin ? 'a PIN' : 'no PIN'}, ${ends}`;
      const page = await pageOf('one', pin ? { pin: true, grant: true } : {});
      page.window.solMoves = { changeStopped() {} };
      await beatOn(page, page.policy.revision);
      page.policyAnswers = false;
      const lock = page.window.solDashboardLock;
      lock.whoAnswers();
      lock.whoAnswers();
      await flush();
      const [older, newer] = asksOut(page);
      saysTo(page, newer);
      await flush();
      saysTo(page, older, { journal_id: 'unmarked', enabled: true, revision: 'another' });
      await flush();
      assert.deepStrictEqual([page.covered(), lock.held], [false, true], why);
      if (ends === '503') asksOut(page).forEach((call) => call.respond(503, ''));
      else if (ends === 'nothing') await page.clock.advance(15_000);
      else asksOut(page).forEach((call) => call.fail());
      await flush();
      assert.deepStrictEqual([page.covered(), panel(page)], [true, HELD], `${why}: the owner sees why`);
      await askAgain(page);
      says(page);
      await flush();
      assert.deepStrictEqual([page.covered(), lock.held], [false, false], `${why}: and is back`);
    }
  }
});

const FOUND = '/api/found?q=words';
const reads = (page) => page.of(FOUND).length;
const search = (page, by) => settledState(by === 'fetch' ? page.window.fetch(FOUND) : page.window.apiJson(FOUND));

test('another lock: a held page sends no read, first or again, when its own question ends without an answer', async () => {
  for (const by of ['apiJson', 'fetch']) {
    for (const again of [false, true]) {
      for (const ends of ['503', 'nothing', 'its own name, but only to the read']) {
        const why = `${by}, ${again ? 'sent again' : 'first'}, ${ends}`;
        const page = await pageOf('one', { pin: true, grant: true, start: state(1, 'visible'), reply: restoring(true) });
        await beatOn(page, 'r1');
        page.policyAnswers = false;
        let read = again ? search(page, by) : null;
        await flush();
        assert.strictEqual(reads(page), again ? 1 : 0, why);
        page.window.solDashboardLock.whoAnswers();
        await flush();
        saysTo(page, asksOut(page).at(-1), other);
        await flush();
        assert.strictEqual(page.window.solDashboardLock.held, true, why);
        if (again) page.of(FOUND)[0].respond(403, '', REFUSED);
        else read = search(page, by);
        await flush();
        const had = again ? 1 : 0;
        assert.strictEqual(reads(page), had, `${why}: nothing went at once`);
        const questions = () => page.of('/api/dashboard-lock').length;
        const before = questions();
        for (let n = 0; n < 12; n += 1) {
          if (ends !== 'nothing') asksOut(page).forEach((call) => (n && ends !== '503' ? saysTo(page, call) : call.respond(503, '')));
          await flush();
          await page.clock.advance(3000);
        }
        assert.strictEqual(reads(page), had, `${why}: what was searched for stays here`);
        assert.ok(read.done && read.error, `${why}: and it doesn't wait for ever`);
        assert.ok(questions() - before < 8, `${why}: nor ask all the time, ${questions() - before}`);
      }
    }
  }
});

test('another lock: a read that has waited stays here too when the page learns of the lock just before the send, however close', async () => {
  // 'early': the read the page's head had made didn't do, so the ordinary one goes out after it.
  // The other journal has no name, and the page is held. Or it has another one, and the page goes.
  const others = [
    [true, other, 'sol-dashboard-locked'],
    [true, { journal_id: 'two', revision: 'another' }, 'sol-dashboard-journal-left'],
    [false, { journal_id: 'two' }, 'sol-dashboard-journal-left']
  ];
  // Without a name or a PIN the page can't tell, and stays while something in it is unfinished.
  // The last to answer counts there, so only the order with the other journal last is asked.
  // The read after an early one doesn't go there at all.
  const unsure = ['apiJson', 'fetch'].map((by) => [by, false, { journal_id: 'two' }, 'the router starts over']);
  for (const [by, pin, then, marker] of [...['apiJson', 'fetch', 'early'].flatMap((by) => others.map((what) => [by, ...what])), ...unsure]) {
    const met = new Set();
    for (let turns = marker.startsWith('sol-') ? -20 : 0; turns < 20; turns += 1) {
      const why = `${by}, ${marker}, ${pin ? 'a PIN' : 'no PIN'}, ${turns} turns`;
      const page = await pageOf(marker.startsWith('sol-') ? 'one' : 'unmarked', pin ? { pin: true, grant: true } : {});
      await beatOn(page, page.policy.revision);
      page.policyAnswers = false;
      let refuse = null;
      let read = null;
      if (by === 'early') {
        const response = new Promise((resolve) => { refuse = () => resolve({ ok: false, status: 401, redirected: false, headers: new Headers(), body: null }); });
        page.window.__solEarly = { view: 'x', claimed: false, stats: {}, reads: { [new URL(FOUND, page.window.location.href).href]: { response, startedAt: page.window.Date?.now?.() ?? 0, expect: 'json' } } };
        read = search(page, 'apiJson');
        await flush();
      }
      page.sources.at(-1).readyState = 0;
      page.sources.at(-1).onerror({});
      await flush();
      if (refuse) refuse();
      else read = search(page, by);
      await flush();
      const own = asksOut(page);
      assert.deepStrictEqual([reads(page), own.length > 0], [0, true], `${why}: it waits, and asks`);
      page.window.solDashboardLock.whoAnswers();
      await flush();
      const later = asksOut(page).filter((call) => !own.includes(call));
      assert.strictEqual(later.length, 1, why);
      let sent = null;
      page.window.addEventListener(marker, () => { sent ??= reads(page); });
      if (!marker.startsWith('sol-')) page.window.solRouter = { startOver() { sent ??= reads(page); } };
      const answers = [() => own.forEach((call) => saysTo(page, call)), () => saysTo(page, later[0], then)];
      const [first, second] = turns < 0 ? answers.reverse() : answers;
      let left = Math.abs(turns);
      const turn = () => { if (left > 0) { left -= 1; queueMicrotask(turn); } else second(); };
      first();
      turn();
      await flush();
      assert.ok(sent === 0 || sent === 1, `${why}: it happened`);
      assert.strictEqual(reads(page), sent, `${why}: nothing goes after it`);
      if (marker.endsWith('left') && !sent) {
        // The early one's error is tried again once, after a pause.
        await page.clock.advance(2000);
        await flush();
        assert.ok(read.done && read.error, `${why}: and it ends`);
        assert.strictEqual(reads(page), 0, `${why}: with nothing sent`);
      }
      met.add(sent);
    }
    assert.strictEqual(met.size, 2, `${by}, ${marker}, ${pin ? 'a PIN' : 'no PIN'}: both sides of the send were met`);
  }
});

test('another lock: what any journal may be asked still goes from a held page that comes back on screen', async () => {
  for (const by of ['apiJson', 'fetch']) {
    for (const path of ['/api/system/about', '/static/words.json']) {
      const page = await pageOf('one', { pin: true, grant: true, start: state(1, 'visible') });
      await beatOn(page, 'r1');
      page.policyAnswers = false;
      page.says(state(2, 'hidden'));
      await flush();
      const read = settledState(page.window[by](path));
      page.window.solDashboardLock.whoAnswers();
      await flush();
      saysTo(page, asksOut(page).at(-1), other);
      await flush();
      assert.deepStrictEqual([page.window.solDashboardLock.held, page.of(path).length], [true, 0], `${by}, ${path}`);
      page.says(state(3, 'visible'));
      await flush();
      assert.strictEqual(page.of(path).length, 1, `${by}, ${path}: it goes, once`);
      page.of(path)[0].respond(200, '{}', JSON_TYPE);
      await flush();
      assert.ok(read.done && !read.error, `${by}, ${path}`);
    }
  }
});

test('another lock: a receipt for a number the page never had counts for nothing', async () => {
  const page = await pageOf('unmarked', { pin: true, grant: true });
  await beatOn(page, 'r1');
  const lock = page.window.solDashboardLock;
  // Settings had read the lock of another journal, and changed that one.
  const write = lock.beginSettingsWrite('another');
  write.finish();
  assert.strictEqual(lock.changed({ ...page.policy, revision: 'their new one' }, write), false);
  assert.strictEqual(JSON.parse(page.window.localStorage.getItem('solstone:dashboard-policy') || 'null'), null, 'nobody is told');
});

test('another lock: a page that is held reads nothing either, and reads again once its own journal answers', async () => {
  for (const by of ['apiJson', 'fetch']) {
    const page = await pageOf('one', { pin: true, grant: true });
    await beatOn(page, 'r1');
    page.policyAnswers = false;
    page.window.solDashboardLock.whoAnswers();
    await flush();
    says(page, other);
    await flush();
    assert.strictEqual(page.covered(), true);
    const read = settledState(by === 'fetch' ? page.window.fetch('/api/found?q=words') : page.window.apiJson('/api/found?q=words'));
    await flush();
    assert.strictEqual(page.of('/api/found?q=words').length, 0, `${by}: what was searched for stays here`);
    for (let n = 0; n < 6 && !page.of('/api/found?q=words').length; n += 1) { says(page); await flush(); await page.clock.advance(1000); }
    assert.deepStrictEqual([page.covered(), page.of('/api/found?q=words').length], [false, 1], `${by}: and then it goes`);
    page.of('/api/found?q=words')[0].respond(200, '{}');
    await flush();
    assert.ok(read.done && !read.error, by);
  }
});

test('another lock: starting fresh asks first, then gives everything up and loads the dashboard anew', async () => {
  const page = await lockedPage('unmarked');
  const press = async (id) => { page.document.getElementById(`dashboard-lock-${id}`).dispatchEvent({ type: 'click', preventDefault() {} }); await flush(); };
  const asked = () => !page.document.getElementById('dashboard-lock-leave').hidden;
  const headings = () => ['unavailable', 'why', 'unsure', 'other'].filter((id) => !page.document.getElementById(`dashboard-lock-${id}`).hidden);
  await askAgain(page);
  asksOut(page).forEach((call) => call.fail());
  await flush();
  assert.deepStrictEqual([panel(page), headings()], [{ tryAgain: true, startFresh: false, asks: false }, ['unavailable', 'why']], 'nobody answers');
  await askAgain(page);
  says(page, { revision: 'another' });
  await flush();
  assert.deepStrictEqual([panel(page), asked(), headings()], [HELD, false, ['unsure', 'other']]);
  await press('today');
  assert.deepStrictEqual([asked(), page.assigned], [true, []], 'nothing yet');
  // The journal is asked again meanwhile, and the question stays.
  await beatOn(page, 'another');
  for (let i = 0; i < 2; i += 1) { says(page, { revision: 'another' }); await flush(); }
  assert.deepStrictEqual([panel(page), asked()], [HELD, true]);
  await press('leave-no');
  assert.deepStrictEqual([asked(), page.assigned, page.left.length], [false, [], 0]);
  assert.strictEqual(page.window.sessionStorage.getItem('a notice'), 'jane');
  await press('today');
  await press('leave-yes');
  assert.deepStrictEqual([page.assigned, page.left.length, page.covered(), page.window.sessionStorage.getItem('a notice')], [['/'], 1, true, null]);
  // The page before it is known as left, so Back to one of its entries opens no view of it.
  assert.ok(page.window.sessionStorage.getItem('solstone:left').includes(page.window.solDashboardLock.stay));
  // Its own journal answering now brings nothing back, and a PIN goes nowhere.
  page.policyAnswers = true;
  says(page);
  await enterPin(page);
  await page.clock.advance(60000);
  assert.deepStrictEqual([page.covered(), pins(page)], [true, 0]);
});

test('another lock: a page that never got past its lock starts fresh without a question', async () => {
  const page = await pageOf('unmarked', { pin: true, journal: 'unmarked' });
  page.policyAnswers = false;
  assert.deepStrictEqual([page.covered(), page.booted()], [true, 0]);
  await enterPin(page);
  for (let i = 0; i < 3; i += 1) { says(page, { revision: 'another' }); await flush(); }
  assert.deepStrictEqual([pins(page), panel(page)], [0, HELD]);
  page.document.getElementById('dashboard-lock-today').dispatchEvent({ type: 'click', preventDefault() {} });
  assert.deepStrictEqual([page.assigned, page.booted()], [['/'], 0]);
});

test('sent at first: a read and the question whether the link works never wait for the PIN, and the PIN waits only for the name', async () => {
  // What is answered, in which order, after the stream has gone behind the lock.
  for (const order of [['pin', 'name', 'link'], ['link', 'pin', 'name'], ['name', 'pin', 'link'], ['pin', 'name'], ['pin', 'link'], ['pin']]) {
    const why = order.join(', ');
    const page = await pageOf('one', { pin: true, grant: true });
    page.window.solDashboardLock.lock();
    await flush();
    assert.ok(page.covered(), why);
    page.policyAnswers = false;
    page.sources[0].onerror({});
    const read = settledState(page.window.apiJson(WORDS));
    await page.clock.advance(100);
    const out = { name: () => page.of('/api/dashboard-lock'), link: () => page.of('/api/system/about') };
    assert.deepStrictEqual([page.of(WORDS).length, out.name().some((call) => !call.settled), out.link().some((call) => !call.settled)], [0, true, true], why);
    const answered = new Set();
    for (let n = 0; n < 70; n += 1) {
      const next = order[answered.size];
      if (next) answered.add(next);
      if (next === 'pin') {
        page.document.getElementById('dashboard-lock-pin').value = '1234';
        page.document.getElementById('dashboard-lock-form').dispatchEvent({ type: 'submit', preventDefault() {} });
        await flush();
        assert.strictEqual(pins(page), 0, `${why}: nobody has said yet who answers`);
      }
      for (const [what, calls] of Object.entries(out)) {
        if (answered.has(what)) calls().filter((call) => !call.settled).forEach((call) => call.respond(200, JSON.stringify(page.policy)));
      }
      if (answered.has('link') && !page.sources.at(-1).closed && page.sources.at(-1).readyState === 0) page.sources.at(-1).open();
      page.of(WORDS).forEach((call) => call.respond(200, '{"n":1}'));
      await flush();
      page.of('/api/dashboard-lock/verify', 'POST').filter((call) => !call.settled).forEach((call) => call.respond(200, JSON.stringify(page.policy)));
      await flush();
      await page.clock.advance(500);
    }
    assert.deepStrictEqual([pins(page), page.covered()], answered.has('name') ? [1, false] : [0, true], `${why}: the PIN`);
    assert.ok(read.done, `${why}: it ended`);
    if (answered.has('name')) same(read.value, { n: 1 }, why);
    else assert.deepStrictEqual([page.of(WORDS).length, page.window.readOutcome(read.error)], [0, 'transient'], why);
    assert.strictEqual(page.left.length, 0, why);
  }
});

test('refusals: in an app that can\'t restore access, a page with unfinished work goes on asking when it is refused, and loads again once nothing is held', async () => {
  const page = await pageOf('one', { types: ['link.pair'] });
  let held = true;
  page.window.solPlaces = { risk: () => (held ? { key: 'whole' } : null) };
  page.sources[0].onerror({});
  const refused = async (ms) => {
    for (let at = 0; at < ms; at += 500) {
      await page.clock.advance(500);
      page.of('/api/system/about').filter((call) => !call.settled).forEach((call) => call.respond(403, '', REFUSED));
      await flush();
    }
  };
  await refused(30_000);
  const asked = page.of('/api/system/about').length;
  assert.deepStrictEqual([asked > 2, page.reloads], [true, []], `asked ${asked} times`);
  held = false;
  await refused(60_000);
  assert.strictEqual(page.reloads.length, 1);
});

// Every way api.js has of sending a read again.
const again = {
  'a retry': { cut: (page, call) => { call.fail(page.noAnswer()); page.sources[0].onerror({}); } },
  'a gateway failure': { cut: (page, call) => { call.respond(502, ''); page.sources[0].onerror({}); } },
  'after being off screen': { host: true, cut: (page) => page.says(state(2, 'hidden')), back: (page) => page.says(state(3, 'visible')) },
  'a body cut after its headers': {
    host: true,
    cut: async (page, call) => { call.stream().push('{"n":'); await flush(); page.says(state(2, 'hidden')); },
    back: (page) => page.says(state(3, 'visible'))
  },
  'a plain read, after being off screen': { host: true, plain: true, cut: (page) => page.says(state(2, 'hidden')), back: (page) => page.says(state(3, 'visible')) }
};
// The link comes back, on a stream of its own.
async function reopen(page) {
  for (let n = 0; n < 6 && page.sources.at(-1).closed; n += 1) {
    await page.clock.advance(500);
    page.of('/api/system/about').filter((call) => !call.settled).forEach((call) => call.respond(200));
    await flush();
  }
  if (!page.sources.at(-1).closed && page.sources.at(-1).readyState === 0) page.sources.at(-1).open();
  await flush();
}

test('sent again: a read goes out once more only to the journal it was for', async () => {
  for (const [way, { host, plain, cut, back }] of Object.entries(again)) {
    for (const who of ['one', 'two', 'nobody, then one', 'nobody']) {
      const why = `${way}, then ${who}`;
      const page = await pageOf('one', host ? { start: state(1, 'visible') } : {});
      const read = settledState(plain ? page.window.fetch(WORDS).then((response) => response.json()) : page.window.apiJson(WORDS));
      await flush();
      assert.strictEqual(page.of(WORDS).length, 1, why);
      page.policyAnswers = false;
      await cut(page, page.of(WORDS)[0]);
      await flush();
      if (who === 'two') page.policy.journal_id = 'two';
      back?.(page);
      const answer = () => page.of('/api/dashboard-lock').filter((call) => !call.settled)
        .forEach((call) => (who.startsWith('nobody') ? call.respond(503) : call.respond(200, JSON.stringify(page.policy))));
      await reopen(page);
      for (let n = 0; n < 4; n += 1) { answer(); await flush(); await page.clock.advance(300); }
      if (who === 'nobody, then one') {
        assert.strictEqual(page.of(WORDS).length, 1, `${why}: not before it has said`);
        page.policyAnswers = true;
        page.of('/api/dashboard-lock').filter((call) => !call.settled).forEach((call) => call.respond(200, JSON.stringify(page.policy)));
      }
      for (let n = 0; n < 40 && !read.done; n += 1) {
        answer();
        page.of(WORDS).slice(1).forEach((call) => call.respond(200, '{"n":2}'));
        await flush();
        await page.clock.advance(500);
      }
      const goes = who.endsWith('one');
      assert.strictEqual(page.of(WORDS).length, goes ? 2 : 1, why);
      if (goes) {
        same(read.value, { n: 2 }, why);
      } else if (who === 'nobody') {
        assert.strictEqual(page.window.readOutcome(read.error), 'transient', `${why}: it ends as a read without an answer`);
      }
      assert.strictEqual(page.left.length, who === 'two' ? 1 : 0, why);
    }
  }
});

test('sent late: a read made while the page is off screen goes out only to the journal it was for', async () => {
  for (const plain of [false, true]) {
    for (const who of ['one', 'two']) {
      const why = `${plain ? 'fetch' : 'apiJson'}, then ${who}`;
      const page = await pageOf('one', { start: state(1, 'visible') });
      page.says(state(2, 'hidden'));
      await flush();
      const read = settledState(plain ? page.window.fetch(WORDS).then((response) => response.json()) : page.window.apiJson(WORDS));
      await page.clock.advance(5000);
      page.policy.journal_id = who;
      page.policyAnswers = false;
      page.says(state(3, 'visible'));
      await reopen(page);
      assert.strictEqual(page.of(WORDS).length, 0, `${why}: not before it has said`);
      page.policyAnswers = true;
      page.of('/api/dashboard-lock').filter((call) => !call.settled).forEach((call) => call.respond(200, JSON.stringify(page.policy)));
      for (let n = 0; n < 20 && !read.done; n += 1) {
        page.of(WORDS).forEach((call) => call.respond(200, '{"n":1}'));
        await flush();
        await page.clock.advance(500);
      }
      assert.deepStrictEqual([page.of(WORDS).length, page.left.length], who === 'one' ? [1, 0] : [0, 1], why);
      if (who === 'one') same(read.value, { n: 1 }, why);
    }
  }
});

test('sent late: a page the app prepared asks on being shown, hidden before that or not, for what it reads from then on too', async () => {
  for (const [plain, hid] of [[false, true], [true, true], [false, false], [true, false]]) {
    for (const who of ['one', 'two', 'nobody']) {
      const why = `${plain ? 'fetch' : 'apiJson'}, ${hid ? 'hidden first' : 'shown at once'}, then ${who}`;
      const page = await pageOf('one', { start: state(1, 'preparing'), stream: false });
      await page.window.solDashboardLock.refresh();
      const read = settledState(plain ? page.window.fetch(WORDS).then((response) => response.json()) : page.window.apiJson(WORDS));
      await flush();
      assert.deepStrictEqual([page.of(WORDS).length, page.sources.length], [1, 0], `${why}: a prepared page reads, and has no stream`);
      const reads = [read];
      const make = () => reads.push(settledState(plain ? page.window.fetch(WORDS) : page.window.apiJson(WORDS)));
      if (hid) {
        page.says(state(2, 'hidden'));
        make();
      }
      await page.clock.advance(5000);
      page.policy.journal_id = who;
      page.policyAnswers = false;
      page.says(state(3, 'visible'));
      // Before its first stream opens, and in the same turn as it is shown.
      const asked = policyReads(page);
      for (let n = 0; n < 3; n += 1) make();
      await flush();
      await page.clock.advance(200);
      assert.strictEqual(page.sources.at(-1).readyState, 0, why);
      assert.strictEqual(page.of(WORDS).length, 1, `${why}: not before it has said`);
      assert.ok(policyReads(page) - asked <= 1, `${why}: one question does for all of them, beside the page's own`);
      if (who !== 'nobody') {
        page.policyAnswers = true;
        page.of('/api/dashboard-lock').filter((call) => !call.settled).forEach((call) => call.respond(200, JSON.stringify(page.policy)));
      }
      for (let n = 0; n < 60 && !reads.every((one) => one.done); n += 1) {
        if (who === 'nobody') page.of('/api/dashboard-lock').filter((call) => !call.settled).forEach((call) => call.fail());
        page.of(WORDS).slice(who === 'one' ? 0 : 1).forEach((call) => call.respond(200, '{"n":1}'));
        await flush();
        await page.clock.advance(500);
      }
      // The first goes again when the page was hidden under it.
      const sent = { one: hid ? 6 : 4, two: 1, nobody: 1 }[who];
      assert.deepStrictEqual([page.of(WORDS).length, page.left.length], [sent, who === 'two' ? 1 : 0], why);
      if (who !== 'two') assert.ok(reads.slice(1).every((one) => one.done), `${why}: each ends`);
    }
  }
});

// The page has had an answer, so there is a journal its content is of, but not its name.
test('journal: a name is the page\'s own only when it was asked for before anything came between', async () => {
  // How it was asked as the page began, what the first stream did, and who names itself.
  for (const [how, who, left, sent] of [
    ['prepared, no answer', 'two', 1, 0], ['prepared, no answer', 'one', 1, 0],
    ['prepared, answered after it was shown', 'one', 0, 1],
    ['failed, then a read answered, then its name', 'one', 0, 1],
    ['failed, then a read answered, then its name', 'two', 1, 0],
    ['failed, then a read answered, and no name', 'one', 1, 0],
    ['failed, then a read answered, and no name', 'two', 1, 0],
  ]) {
    const why = `${how}: ${who}`;
    const prepared = how.startsWith('prepared');
    const page = await pageOf('one', { stream: false, policyAnswers: false, ...(prepared && { start: state(1, 'preparing') }) });
    const names = () => page.of('/api/dashboard-lock').filter((call) => !call.settled);
    const say = (call, name) => call.respond(200, JSON.stringify({ ...page.policy, journal_id: name }));
    assert.strictEqual(names().length, 1, `${why}: asked as the page began`);
    settledState(page.window.apiJson('/api/shell'));
    await flush();
    if (prepared) {
      page.of('/api/shell')[0].respond(200, '{"n":1}');
      await flush();
      const [first] = names();
      if (how.endsWith('no answer')) first.respond(503);
      await page.clock.advance(1000);
      page.says(state(2, 'visible'));
      await flush();
      if (!how.endsWith('no answer')) say(first, 'one');
      await flush();
    } else {
      page.sources[0].onerror({});
      names().forEach((call) => call.fail(page.noAnswer()));
      await flush();
      assert.strictEqual(names().length, 0, why);
      page.of('/api/shell')[0].respond(200, '{"n":1}');
      await flush();
      assert.strictEqual(names().length, 1, `${why}: and at once with the first answer`);
      if (how.endsWith('its name')) say(names()[0], 'one'); else names()[0].respond(503);
      await flush();
    }
    const read = settledState(page.window.apiJson(WORDS));
    await flush();
    assert.strictEqual(page.of(WORDS).length, 0, `${why}: nothing says who is there`);
    page.policy.journal_id = who;
    page.policyAnswers = true;
    names().forEach((call) => say(call, who));
    await reopen(page);
    for (let n = 0; n < 20 && !read.done && !page.left.length; n += 1) {
      names().forEach((call) => say(call, who));
      page.of(WORDS).forEach((call) => call.respond(200, '{"n":2}'));
      await flush();
      await page.clock.advance(500);
    }
    assert.deepStrictEqual([page.left.length, page.of(WORDS).length], [left, sent], why);
    assert.deepStrictEqual(page.assigned.length, left, why);
  }
});

test('journal: a page that can\'t tell whose it is stays while something in it is unfinished, and sends nothing', async () => {
  const page = await pageOf('one', { stream: false, policyAnswers: false });
  let held = true;
  const asked = [];
  page.window.solRouter = { startOver() { asked.push(1); if (!held) page.window.solDashboardLock.startOver('/app/items/'); } };
  settledState(page.window.apiJson('/api/shell'));
  await flush();
  page.of('/api/shell')[0].respond(200, '{"n":1}');
  await flush();
  page.of('/api/dashboard-lock')[0].fail(page.noAnswer());
  page.sources[0].onerror({});
  page.policyAnswers = true;
  await reopen(page);
  assert.deepStrictEqual([asked.length > 0, page.left], [true, []]);
  const read = settledState(page.window.apiJson(WORDS));
  await page.clock.advance(20_000);
  assert.deepStrictEqual([page.of(WORDS).length, page.window.readOutcome(read.error)], [0, 'transient']);
  held = false;
  await page.window.solDashboardLock.refresh(true);
  assert.deepStrictEqual(page.assigned, ['/app/items/']);
});

// A change is what the owner typed, so it goes to the journal it was typed in or to none.
const TYPED = '/app/x/api/save';
const typed = (page) => page.of(TYPED, 'POST').length;
const sendTyped = (page, options = {}, by = 'apiJson') => settledState(page.window[by](TYPED, { method: 'POST', body: '{"words":"1"}', ...options }));

test('changes: words typed in a page that can\'t tell whose it is go to no journal with a name', async () => {
  // What the page has came from a journal that never said its name. Then the stream
  // breaks, and the first to say one is another. The words are unfinished, so it stays.
  for (const who of ['two', 'one', 'unmarked']) {
    const page = await pageOf('one', { stream: false, policyAnswers: false });
    const told = [];
    page.window.solMoves = { changeStopped: (how) => told.push(how?.over) };
    page.window.solRouter = { startOver() {} };
    settledState(page.window.apiJson('/api/shell'));
    await flush();
    page.of('/api/shell')[0].respond(200, '{"n":1}');
    await flush();
    const running = page.window.solContinuity.thisJournal();
    page.of('/api/dashboard-lock').forEach((call) => call.fail(page.noAnswer()));
    page.sources[0].onerror({});
    await flush();
    page.of('/api/dashboard-lock').filter((call) => !call.settled).forEach((call) => call.fail(page.noAnswer()));
    page.policy.journal_id = who;
    page.policyAnswers = true;
    await reopen(page);
    await page.clock.advance(1000);
    assert.deepStrictEqual(page.left, [], `${who}: the page stays for what is unfinished`);
    const unnamed = who === 'unmarked';
    const tried = [sendTyped(page), sendTyped(page, {}, 'fetch'), sendTyped(page, { keepalive: true }), sendTyped(page, { resumes: true })];
    await page.clock.advance(20_000);
    assert.strictEqual(typed(page), unnamed ? 4 : 0, who);
    if (unnamed) continue;
    assert.deepStrictEqual(tried.map((change) => page.window.writeOutcome(change.error)), Array(4).fill('not_sent'), who);
    // Not of the one that goes on by itself: it would say so at every try.
    same(told, Array(3).fill(true), `${who}: the owner is told of each, once, and that this page is over`);
    // What goes on by itself, from before and from now, is told to stop too.
    const later = page.window.solContinuity.thisJournal();
    assert.deepStrictEqual([await running(), await later()], ['unproved', 'unproved'], who);
    assert.strictEqual(typed(page), 0, `${who}: and nothing goes later`);
  }
});

test('changes: after a break one waits for the journal\'s name, and goes once or not at all', async () => {
  for (const [what, sent, told] of [
    ['one', 1, 0], ['two', 0, 0], ['none', 0, 1], ['late', 0, 1], ['refused', 0, 1], ['cancelled', 0, 0], ['cut again', 1, 0],
  ]) {
    for (const by of ['apiJson', 'fetch']) {
      const why = `${what}, ${by}`;
      const page = await pageOf('one');
      const notices = [];
      page.window.solMoves = { changeStopped: () => notices.push(1) };
      const first = sendTyped(page, {}, by);
      assert.strictEqual(typed(page), 1, `${why}: with nothing broken it goes in the same turn`);
      page.of(TYPED, 'POST')[0].respond(200, '{}');
      await flush();
      assert.ok(first.done && !first.error, why);
      page.policyAnswers = false;
      page.sources[0].readyState = 0;
      page.sources[0].onerror({});
      await flush();
      const controller = new AbortController();
      const change = sendTyped(page, { signal: controller.signal }, by);
      await flush();
      const names = () => page.of('/api/dashboard-lock').filter((call) => !call.settled);
      const say = (name) => names().forEach((call) => call.respond(200, JSON.stringify({ ...page.policy, journal_id: name })));
      assert.deepStrictEqual([typed(page), names().length > 0], [1, true], `${why}: it waits, and asks`);
      if (what === 'cancelled') {
        controller.abort();
        await flush();
        assert.ok(change.done, `${why}: at once, with its question still out`);
      }
      if (what === 'cut again') page.sources.at(-1).onerror({});
      if (what === 'refused') names().forEach((call) => call.respond(404));
      else if (what === 'none' || what === 'late') await page.clock.advance(15_000);
      else say(what === 'two' ? 'two' : 'one');
      await flush();
      assert.strictEqual(typed(page) - 1, sent, why);
      if (what === 'late') { page.policyAnswers = true; await reopen(page); }
      await page.clock.advance(60_000);
      assert.strictEqual(typed(page) - 1, sent, `${why}: and never later`);
      if (!sent) assert.ok(change.done && change.error, why);
      if (!sent && what !== 'cancelled') assert.strictEqual(page.window.writeOutcome(change.error), 'not_sent', why);
      assert.strictEqual(notices.length, told, `${why}: told`);
      assert.strictEqual(page.left.length, what === 'two' ? 1 : 0, why);
    }
  }
});

test('changes: words edited while an earlier press waits land last, and a cancelled press never lands', async () => {
  for (const [what, bodies] of [
    ['cancelled, then edited and pressed again', ['new']],
    ['pressed twice', ['old', 'new']],
    ['pressed twice, and once more as the name is heard', ['old', 'new', 'newest']],
    ['pressed twice, another answers', []],
  ]) {
    for (const [first, second] of [['apiJson', 'fetch'], ['fetch', 'apiJson'], ['apiJson', 'apiJson'], ['fetch', 'fetch']]) {
      const why = `${what}: ${first}, ${second}`;
      const page = await pageOf('one');
      page.window.solMoves = { changeStopped() {} };
      page.policyAnswers = false;
      page.sources[0].readyState = 0;
      page.sources[0].onerror({});
      await flush();
      const controller = new AbortController();
      const names = () => page.of('/api/dashboard-lock').filter((call) => !call.settled);
      const say = async (name) => { names().forEach((call) => call.respond(200, JSON.stringify({ ...page.policy, journal_id: name }))); await flush(); };
      const press = (by, body, options = {}) => settledState(page.window[by](`${TYPED}?${body}`, { method: 'POST', body, ...options }));
      const sent = () => page.calls.filter((call) => call.method === 'POST').map((call) => call.url.split('?')[1]);
      press(first, 'old', { signal: controller.signal });
      await flush();
      if (what.startsWith('cancelled')) { controller.abort(); await flush(); }
      press(second, 'new');
      await flush();
      assert.deepStrictEqual(sent(), [], why);
      const who = what.endsWith('another answers') ? 'two' : 'one';
      await say(who);
      if (what.endsWith('heard')) press(second, 'newest');
      for (let n = 0; n < 4; n += 1) await say(who);
      await flush();
      await page.clock.advance(60_000);
      assert.deepStrictEqual(sent(), bodies, why);
    }
  }
});

test('changes: a part of an upload that can\'t go yet says nothing to the owner, and can go once the journal answers', async () => {
  const page = await pageOf('one');
  let told = 0;
  page.window.solMoves = { changeStopped() { told += 1; } };
  page.policyAnswers = false;
  page.sources[0].onerror({});
  await flush();
  const part = () => sendTyped(page, { resumes: true });
  const first = part();
  await page.clock.advance(12_000);
  assert.deepStrictEqual([typed(page), told, page.window.writeOutcome(first.error)], [0, 0, 'not_sent']);
  page.policy.journal_id = 'one';
  page.policyAnswers = true;
  page.of('/api/dashboard-lock').filter((call) => !call.settled).forEach((call) => call.respond(503));
  part();
  await flush();
  assert.deepStrictEqual([typed(page), told], [1, 0]);
});

test('changes: a name said before a new stream sends nothing, nor does one asked before the press', async () => {
  for (const by of ['apiJson', 'fetch']) {
    for (const [what, who, bodies] of [
      ['the first', 'two', []], ['the first', 'one', ['1', '2']],
      ['the second', 'two', ['1']], ['the second', 'one', ['1', '2']],
    ]) {
      const why = `${what}, ${who}, ${by}`;
      const page = await pageOf('one');
      page.window.solMoves = { changeStopped() {} };
      const names = () => page.of('/api/dashboard-lock').filter((call) => !call.settled);
      const say = (call, name) => call.respond(200, JSON.stringify({ ...page.policy, journal_id: name }));
      const sent = () => page.calls.filter((call) => call.method === 'POST').map((call) => call.url.split('?')[1]);
      page.policyAnswers = false;
      // A second stream is open, and no name was said on it yet. Or none is.
      page.sources[0].readyState = 0;
      page.sources[0].onerror({});
      await flush();
      if (what === 'the first') await reopen(page);
      const before = new Set(names());
      for (const body of ['1', '2']) settledState(page.window[by](`${TYPED}?${body}`, { method: 'POST', body }));
      await flush();
      const [asked] = names().filter((call) => !before.has(call));
      assert.ok(asked, why);
      if (what === 'the second') {
        // The question went out with the first press, so it answers for that one only.
        say(asked, 'one');
        await flush();
        assert.deepStrictEqual(sent(), ['1'], `${why}: the second asks for itself`);
      }
      const old = names();
      if (what === 'the first') page.sources.at(-1).onerror({});
      await reopen(page);
      if (what === 'the first') say(asked, 'one');
      else old.forEach((call) => say(call, 'one'));
      await flush();
      assert.deepStrictEqual(sent(), what === 'the first' ? [] : ['1'], `${why}: A said it before the new stream`);
      for (let n = 0; n < 6; n += 1) { names().forEach((call) => say(call, who)); await flush(); }
      await page.clock.advance(60_000);
      assert.deepStrictEqual(sent(), bodies, why);
      assert.strictEqual(page.left.length, who === 'two' ? 1 : 0, why);
    }
  }
});

test('changes: what a page saves as it is hidden goes in the same turn, but waits after a break, and holds the page meanwhile', async () => {
  const options = { method: 'PUT', body: '{"a":1}', keepalive: true };
  for (const by of ['apiJson', 'fetch']) {
    for (const [what, who, sent] of [['whole', 'one', 1], ['broken', 'one', 1], ['broken', 'two', 0], ['broken', 'none', 0]]) {
      const why = `${what}, ${who}, ${by}`;
      const page = await pageOf('one');
      page.window.solMoves = { changeStopped() {} };
      const holds = new Set();
      page.window.solPlaces = { holdPage: (fn) => { holds.add(fn); return () => holds.delete(fn); } };
      const out = () => page.of('/app/settings/api/config', 'PUT').length;
      const put = () => settledState(page.window[by]('/app/settings/api/config', options));
      page.policyAnswers = false;
      if (what === 'broken') { page.sources[0].onerror({}); await flush(); }
      hide(page, true);
      put();
      if (what === 'whole') {
        assert.deepStrictEqual([out(), holds.size], [1, 0], `${why}: a page on its way out can't wait`);
        continue;
      }
      await flush();
      assert.deepStrictEqual([out(), holds.size], [0, 1], `${why}: closing it asks first`);
      const names = () => page.of('/api/dashboard-lock').filter((call) => !call.settled);
      if (who === 'none') await page.clock.advance(12_000);
      else for (let n = 0; n < 4; n += 1) { names().forEach((call) => call.respond(200, JSON.stringify({ ...page.policy, journal_id: who }))); await flush(); }
      assert.deepStrictEqual([out(), holds.size], [sent, 0], why);
      hide(page, false);
      page.policy.journal_id = 'one';
      page.policyAnswers = true;
      await reopen(page);
      await page.clock.advance(60_000);
      assert.strictEqual(out(), sent, `${why}: and never later`);
    }
  }
});

test('changes: what a page saves as its app takes it away goes before the page ends its own stream', async () => {
  for (const by of ['apiJson', 'fetch']) {
    for (const visibility of ['hidden', 'retired']) {
      const why = `${visibility}, ${by}`;
      const page = await pageOf('one', { start: state(1, 'visible') });
      let told = 0;
      page.window.solMoves = { changeStopped() { told += 1; } };
      page.policyAnswers = false;
      const out = () => page.of('/app/settings/api/config', 'PUT').length;
      let going = 0;
      page.window.addEventListener('sol-page-resting', () => {
        going += 1;
        settledState(page.window[by]('/app/settings/api/config', { method: 'PUT', body: '{"a":1}', keepalive: true }));
        assert.strictEqual(out(), 1, `${why}: in the same turn`);
      });
      page.says(state(2, visibility));
      assert.deepStrictEqual([going, out(), page.sources[0].readyState], [1, 1, 2], why);
      if (visibility === 'hidden') page.says(state(3, 'hidden', 'unavailable'));
      await page.clock.advance(20_000);
      assert.deepStrictEqual([going, out(), told], [1, 1, 0], `${why}: once`);
    }
  }
});

test('sent: a name said before a stream that came and went meanwhile sends nothing', async () => {
  for (const [who, bodies] of [['two', []], ['one', ['typed']]]) {
    for (const by of ['apiJson', 'fetch']) {
      const why = `${who}, ${by}`;
      const page = await pageOf('one');
      page.window.solMoves = { changeStopped() {} };
      const names = () => page.of('/api/dashboard-lock').filter((call) => !call.settled);
      const say = (call, name) => call.respond(200, JSON.stringify({ ...page.policy, journal_id: name }));
      const sent = () => page.calls.filter((call) => call.method === 'POST').map((call) => call.url.split('?')[1]);
      page.policyAnswers = false;
      page.sources[0].readyState = 0;
      page.sources[0].onerror({});
      await flush();
      settledState(page.window[by](`${TYPED}?typed`, { method: 'POST', body: '1' }));
      settledState(page.window[by](WORDS));
      await flush();
      const old = names();
      assert.ok(old.length > 0, why);
      // The next stream opens, and is gone before anything was said on it.
      await reopen(page);
      page.sources.at(-1).readyState = 0;
      page.sources.at(-1).onerror({});
      await flush();
      old.filter((call) => !call.settled).forEach((call) => say(call, 'one'));
      await flush();
      assert.deepStrictEqual([sent(), page.of(WORDS).length], [[], 0], `${why}: A said it before that stream`);
      for (let n = 0; n < 8; n += 1) { names().forEach((call) => say(call, who)); await page.clock.advance(100); }
      assert.deepStrictEqual([sent(), page.of(WORDS).length, page.left.length], [bodies, bodies.length, who === 'two' ? 1 : 0], why);
    }
  }
});

test('sent: nothing goes from a journal without a name to one that has a name, however often the stream broke', async () => {
  for (const [who, bodies, reads] of [['two', [], 0], ['unmarked', ['typed', 'again'], 1]]) {
    for (const by of ['apiJson', 'fetch']) {
      const why = `${who}, ${by}`;
      const page = await pageOf('unmarked');
      const lock = page.window.solDashboardLock;
      page.window.solMoves = { changeStopped() {} };
      // What is typed keeps the page.
      page.window.solPlaces = { holdPage: () => () => {} };
      const names = () => page.of('/api/dashboard-lock').filter((call) => !call.settled);
      const sent = () => page.calls.filter((call) => call.method === 'POST').map((call) => call.url.split('?')[1]);
      const cut = async () => { page.sources.at(-1).readyState = 0; page.sources.at(-1).onerror({}); await flush(); };
      await cut();
      await reopen(page);
      await flush();
      assert.deepStrictEqual([lock.proven, lock.nameless], [false, true], `${why}: it came back without a name`);
      await cut();
      assert.strictEqual(lock.nameless, false, `${why}: nothing says who answers now`);
      page.policyAnswers = false;
      page.policy.journal_id = who;
      const answerAll = async () => {
        for (let n = 0; n < 8; n += 1) { names().forEach((call) => call.respond(200, JSON.stringify(page.policy))); await page.clock.advance(100); }
      };
      settledState(page.window[by](`${TYPED}?typed`, { method: 'POST', body: '1' }));
      settledState(page.window[by](WORDS));
      await flush();
      assert.deepStrictEqual([sent(), page.of(WORDS).length], [[], 0], `${why}: it asks first`);
      await answerAll();
      assert.deepStrictEqual([sent(), page.of(WORDS).length], [bodies.slice(0, 1), reads], why);
      await reopen(page);
      settledState(page.window[by](`${TYPED}?again`, { method: 'POST', body: '1' }));
      await answerAll();
      assert.deepStrictEqual(sent(), bodies, `${why}: on a new stream too`);
    }
  }
});

test('journal: what sends more on its own asks again when the answer is from before a new stream', async () => {
  for (const [who, said] of [['one', 'same'], ['two', 'other']]) {
    const page = await pageOf('one');
    const whose = page.window.solContinuity.thisJournal();
    page.policyAnswers = false;
    const names = () => page.of('/api/dashboard-lock').filter((call) => !call.settled);
    page.sources[0].readyState = 0;
    page.sources[0].onerror({});
    await flush();
    const answer = settledState(whose());
    await flush();
    const old = names();
    await reopen(page);
    old.forEach((call) => call.respond(200, JSON.stringify({ ...page.policy, journal_id: 'one' })));
    await flush();
    assert.strictEqual(answer.done, false, `${who}: that one was said before`);
    for (let n = 0; n < 4; n += 1) { names().forEach((call) => call.respond(200, JSON.stringify({ ...page.policy, journal_id: who }))); await flush(); }
    assert.deepStrictEqual([answer.done, answer.value], [true, said]);
  }
});

test('changes: a question that hangs holds none back in a journal without a name either', async () => {
  const page = await pageOf('unmarked');
  let told = 0;
  page.window.solMoves = { changeStopped() { told += 1; } };
  const names = () => page.of('/api/dashboard-lock').filter((call) => !call.settled);
  page.policyAnswers = false;
  page.sources[0].readyState = 0;
  page.sources[0].onerror({});
  await flush();
  const before = new Set(names());
  sendTyped(page);
  await flush();
  const hangs = names().filter((call) => !before.has(call));
  assert.deepStrictEqual([hangs.length, typed(page)], [1, 0]);
  await reopen(page);
  names().filter((call) => !hangs.includes(call)).forEach((call) => call.respond(200, JSON.stringify(page.policy)));
  await flush();
  assert.deepStrictEqual([hangs[0].settled ?? false, typed(page)], [false, 1]);
  await page.clock.advance(20_000);
  assert.deepStrictEqual([typed(page), told], [1, 0]);
});

test('changes: a question that hangs holds none back once the journal has said its name another way', async () => {
  for (const [who, sent] of [['one', ['1', '2', '3']], ['two', []]]) {
    const page = await pageOf('one');
    page.window.solMoves = { changeStopped() {} };
    const names = () => page.of('/api/dashboard-lock').filter((call) => !call.settled);
    const press = (body) => settledState(page.window.apiJson(`${TYPED}?${body}`, { method: 'POST', body }));
    const out = () => page.calls.filter((call) => call.method === 'POST').map((call) => call.url.split('?')[1]);
    page.policyAnswers = false;
    page.sources[0].readyState = 0;
    page.sources[0].onerror({});
    await flush();
    const before = new Set(names());
    press('1');
    await flush();
    const hangs = names().filter((call) => !before.has(call));
    assert.strictEqual(hangs.length, 1, who);
    press('2');
    await page.clock.advance(1000);
    await reopen(page);
    names().filter((call) => !hangs.includes(call)).forEach((call) => call.respond(200, JSON.stringify({ ...page.policy, journal_id: who })));
    await flush();
    // A page that is on its way out gives it up.
    assert.deepStrictEqual([hangs[0].settled, hangs[0].aborted], who === 'two' ? [true, true] : [false, false], `${who}: its own question`);
    assert.deepStrictEqual(out(), sent.slice(0, 2), who);
    press('3');
    assert.deepStrictEqual(out(), sent, `${who}: and the next goes in the same turn`);
    await page.clock.advance(60_000);
    assert.deepStrictEqual(out(), sent, who);
  }
});

test('changes: many that nobody answers for end together, not one after another', async () => {
  const page = await pageOf('one');
  let told = 0;
  page.window.solMoves = { changeStopped() { told += 1; } };
  page.policyAnswers = false;
  page.sources[0].readyState = 0;
  page.sources[0].onerror({});
  await flush();
  const presses = [];
  for (let n = 0; n < 10; n += 1) {
    presses.push(sendTyped(page));
    await page.clock.advance(250);
  }
  // Each has the rest of a question that was out already, and one of its own.
  await page.clock.advance(14_000);
  assert.deepStrictEqual(presses.map((press) => press.done && page.window.writeOutcome(press.error)), Array(10).fill('not_sent'));
  assert.strictEqual(told, 10);
  page.policyAnswers = true;
  await reopen(page);
  await page.clock.advance(60_000);
  assert.strictEqual(typed(page), 0, 'and none goes later');
});

test('changes: the PIN needed while one waits for the name stops it, and the PIN itself never waits', async () => {
  const page = await pageOf(null, { pin: true, grant: true, timeout: 60 });
  page.window.solMoves = { changeStopped() {} };
  page.policyAnswers = false;
  page.sources[0].readyState = 0;
  page.sources[0].onerror({});
  await flush();
  const change = sendTyped(page);
  await page.clock.advance(5000);
  page.turned += 120_000;
  page.of('/api/dashboard-lock').filter((call) => !call.settled).forEach((call) => call.respond(200, JSON.stringify(page.policy)));
  await flush();
  assert.deepStrictEqual([typed(page), page.window.writeOutcome(change.error)], [0, 'not_sent']);
  settledState(page.window.fetch('/api/dashboard-lock/verify', { method: 'POST', body: '{}' }));
  assert.strictEqual(page.of('/api/dashboard-lock/verify', 'POST').length, 1);
});

test('sent at first: another tab for a while costs nothing while the first stream is on its way', async () => {
  const page = await pageOf('one', { stream: false });
  settledState(page.window.apiJson('/api/shell'));
  await flush();
  page.of('/api/shell')[0].respond(200, '{"n":1}');
  await flush();
  hide(page, true);
  await page.clock.advance(3000);
  hide(page, false);
  settledState(page.window.apiJson(WORDS));
  assert.strictEqual(page.of(WORDS).length, 1, 'in the same turn');
});

test('sent at first: a stream that has been silent while the page was hidden proves nothing until it is heard again', async () => {
  for (const who of ['one', 'two']) {
    const page = await pageOf('one');
    const lock = page.window.solDashboardLock;
    hide(page, true);
    await page.clock.advance(3000);
    hide(page, false);
    assert.ok(lock.proven, 'a short while is nothing');
    hide(page, true);
    await page.clock.advance(3_600_000);
    page.policyAnswers = false;
    hide(page, false);
    const read = settledState(page.window.apiJson(WORDS));
    await flush();
    assert.deepStrictEqual([lock.proven, page.of(WORDS).length], [false, 0], who);
    page.policy.journal_id = who;
    page.policyAnswers = true;
    page.of('/api/dashboard-lock').filter((call) => !call.settled).forEach((call) => call.respond(200, JSON.stringify(page.policy)));
    await flush();
    assert.deepStrictEqual([page.of(WORDS).length, page.left.length], who === 'one' ? [1, 0] : [0, 1], who);
    if (who === 'two') continue;
    page.of(WORDS)[0].respond(200, '{"n":1}');
    await flush();
    same(read.value, { n: 1 });
    // What it hears at once can have been under way since before. Later is news.
    const beat = () => page.sources[0].dispatchEvent({ type: 'heartbeat', data: '{}' });
    beat();
    assert.strictEqual(lock.proven, false);
    await page.clock.advance(3000);
    beat();
    assert.strictEqual(lock.proven, !page.sources[0].closed);
  }
});

// A laptop that sleeps runs nothing, and only the time of day has moved.
const sleep = async (page, ms) => { hide(page, true); await flush(); page.turned += ms; hide(page, false); };

test('sent at first: a first stream still on its way when a laptop was closed proves nothing after an hour', async () => {
  for (const [ms, who, left] of [[3000, 'one', 0], [3_600_000, 'one', 0], [3_600_000, 'two', 1]]) {
    for (const named of [true, false]) {
      const why = `${ms} ms, ${who}, name ${named ? 'heard' : 'not heard'}`;
      const page = await pageOf('one', { stream: false, policyAnswers: false });
      settledState(page.window.apiJson('/api/shell'));
      await flush();
      page.of('/api/shell')[0].respond(200, '{"n":1}');
      if (named) page.of('/api/dashboard-lock').forEach((call) => call.respond(200, JSON.stringify(page.policy)));
      await flush();
      await sleep(page, ms);
      // What was on its way before is cut off by then.
      if (ms !== 3000) page.of('/api/dashboard-lock').slice(0, 1).forEach((call) => call.fail(page.noAnswer()));
      settledState(page.window.apiJson(WORDS));
      await flush();
      assert.strictEqual(page.of(WORDS).length, ms === 3000 ? 1 : 0, why);
      if (ms === 3000) continue;
      page.policy.journal_id = who;
      page.policyAnswers = true;
      page.of('/api/dashboard-lock').filter((call) => !call.settled).forEach((call) => call.respond(200, JSON.stringify(page.policy)));
      await flush();
      // One whose name wasn't heard before can't be told apart now, so a new page opens.
      const goes = left || !named ? 1 : 0;
      assert.deepStrictEqual([page.left.length, page.of(WORDS).length], [goes, 1 - goes], why);
    }
  }
});

test('sent at first: a journal without a name goes on after a laptop wakes, and is the same one once its stream is heard', async () => {
  const page = await pageOf('unmarked');
  const lock = page.window.solDashboardLock;
  const beat = () => page.sources[0].dispatchEvent({ type: 'heartbeat', data: '{}' });
  await flush();
  assert.strictEqual(lock.proven, true);
  await sleep(page, 3_600_000);
  const read = settledState(page.window.apiJson('/app/items/api/list'));
  await page.clock.advance(500);
  assert.strictEqual(page.of('/app/items/api/list').length, 1, 'one question, and it goes');
  page.of('/app/items/api/list')[0].respond(200, '{"n":1}');
  await page.clock.advance(3000);
  assert.ok(read.done && !read.error);
  beat();
  await flush();
  assert.deepStrictEqual([page.sources.length, lock.proven, await lock.sameJournal()], [1, true, 'same'], 'so what was kept is still its own');
});

test('sent at first: a read made while the question is out waits for one that is asked after it', async () => {
  const page = await pageOf('one');
  page.policyAnswers = false;
  page.sources[0].onerror({});
  const names = () => page.of('/api/dashboard-lock').filter((call) => !call.settled);
  const first = settledState(page.window.apiJson('/app/items/api/list'));
  await flush();
  assert.strictEqual(names().length, 1);
  const [asked] = names();
  const later = ['a', 'b', 'c'].map((q) => settledState(page.window.apiJson(`${WORDS}${q}`)));
  await flush();
  assert.strictEqual(names().length, 1, 'one at a time');
  asked.respond(200, JSON.stringify(page.policy));
  await flush();
  assert.strictEqual(page.of('/app/items/api/list').length, 1);
  assert.deepStrictEqual([page.of(`${WORDS}a`).length, names().length], [0, 1], 'and one more for all of those');
  names()[0].respond(200, JSON.stringify({ ...page.policy, journal_id: 'two' }));
  await flush();
  assert.deepStrictEqual([page.of(`${WORDS}a`).length, page.left.length, first.done, later.some((one) => one.value)], [0, 1, false, false]);
});

test('sent again: with no stream to vouch for the journal, a retry asks first', async () => {
  // A plain fetch goes again only after a refusal, on the screen.
  for (const [start, plain] of [['preparing', false], ['visible', false], ['visible', true]]) {
    for (const who of ['one', 'two', 'nobody']) {
      const why = `${start}, ${plain ? 'fetch' : 'apiJson'}, then ${who}`;
      const page = await pageOf('one', { start: state(1, start), stream: false, reply: restoring(true) });
      await page.window.solDashboardLock.refresh();
      const read = settledState(plain ? page.window.fetch(WORDS).then((response) => response.json()) : page.window.apiJson(WORDS));
      await flush();
      assert.strictEqual(page.of(WORDS).length, 1, why);
      page.policy.journal_id = who;
      page.policyAnswers = false;
      if (plain) page.of(WORDS)[0].respond(403, '', REFUSED); else page.of(WORDS)[0].respond(502, '');
      await page.clock.advance(3000);
      assert.strictEqual(page.of(WORDS).length, 1, `${why}: not before it has said`);
      page.policyAnswers = who !== 'nobody';
      for (let n = 0; n < 60 && !read.done && !page.left.length; n += 1) {
        page.of('/api/dashboard-lock').filter((call) => !call.settled).forEach((call) => (who === 'nobody' ? call.fail() : call.respond(200, JSON.stringify(page.policy))));
        page.of(WORDS).slice(1).forEach((call) => call.respond(200, '{"n":2}'));
        await flush();
        await page.clock.advance(500);
      }
      assert.deepStrictEqual([page.of(WORDS).length, page.left.length], [who === 'one' ? 2 : 1, who === 'two' ? 1 : 0], why);
      if (who !== 'two') assert.ok(read.done, `${why}: it ends`);
    }
  }
});

test('sent again: one refused while the page goes off screen asks after it is shown, not before', async () => {
  for (const plain of [false, true]) {
    for (const who of ['one', 'two']) {
      const why = `${plain ? 'fetch' : 'apiJson'}, then ${who}`;
      let restored;
      const page = await pageOf('one', { start: state(1, 'visible'), reply: (message) => (message.type === contract.wake ? new Promise((resolve) => { restored = resolve; }) : null) });
      const read = settledState(plain ? page.window.fetch(WORDS).then((response) => response.json()) : page.window.apiJson(WORDS));
      await flush();
      page.of(WORDS)[0].respond(403, '', REFUSED);
      await flush();
      page.says(state(2, 'hidden'));
      restored({ accepted: true, restored: true });
      await page.clock.advance(5000);
      assert.strictEqual(page.of(WORDS).length, 1, `${why}: not off screen`);
      page.policy.journal_id = who;
      page.says(state(3, 'visible'));
      await reopen(page);
      for (let n = 0; n < 20 && !read.done; n += 1) {
        page.of(WORDS).slice(1).forEach((call) => call.respond(200, '{"n":1}'));
        await flush();
        await page.clock.advance(500);
      }
      assert.deepStrictEqual([page.of(WORDS).length, page.left.length], who === 'one' ? [2, 0] : [1, 1], why);
    }
  }
});

test('sent again: a retry on the stream it first went out on asks nothing', async () => {
  const page = await pageOf('one');
  const asked = policyReads(page);
  const read = settledState(page.window.apiJson(WORDS));
  await flush();
  page.of(WORDS)[0].respond(502, '');
  await flush();
  await page.clock.advance(2000);
  assert.deepStrictEqual([page.of(WORDS).length, policyReads(page)], [2, asked]);
  page.of(WORDS)[1].respond(200, '{"n":2}');
  await flush();
  same(read.value, { n: 2 });
});

test('sent again: nothing goes out while the link is lost, and a cancel ends the wait', async () => {
  const page = await pageOf('one');
  const stop = new AbortController();
  const read = settledState(page.window.apiJson(WORDS, { signal: stop.signal }));
  await flush();
  page.policyAnswers = false;
  page.of(WORDS)[0].fail(page.noAnswer());
  page.sources[0].onerror({});
  for (let n = 0; n < 4; n += 1) {
    await flush();
    page.of('/api/system/about').filter((call) => !call.settled).forEach((call) => call.fail());
  }
  assert.strictEqual(page.window.appEvents.linkLost(), true);
  const asked = policyReads(page);
  await page.clock.advance(2000);
  stop.abort();
  await flush();
  assert.strictEqual(read.done, true);
  await page.clock.advance(20_000);
  assert.deepStrictEqual([page.of(WORDS).length, policyReads(page)], [1, asked]);
});

test('refused: a page that holds something unfinished doesn\'t load itself again', async () => {
  for (const risk of [null, { key: 'whole' }]) {
    const page = await pageOf('one', { types: ['link.pair'] });
    page.window.solPlaces = { risk: () => risk };
    const read = settledState(page.window.apiJson('/app/x/api/state'));
    await flush();
    page.of('/app/x/api/state')[0].respond(403, '{}', REFUSED);
    await flush();
    await page.clock.advance(100);
    assert.deepStrictEqual([read.done, page.reloads.length], [true, risk ? 0 : 1]);
  }
});

test('journal: behind a new stream the page asks until the journal has said its name', async () => {
  for (const [how, answers] of [
    ['no answer', (call) => call.respond(503)],
    ['an answer without its name', (call, page) => call.respond(200, JSON.stringify({ ...page.policy, journal_id: 'unmarked' }))]
  ]) {
    const page = await pageOf('one');
    const quiet = policyReads(page);
    await page.clock.advance(10_000);
    assert.strictEqual(policyReads(page), quiet, `${how}: nothing is asked on a stream it was heard on`);
    page.policyAnswers = false;
    page.sources[0].onerror({});
    await page.clock.advance(1000);
    page.calls.filter((call) => !call.settled).forEach((call) => call.respond(200));
    await page.clock.advance(1000);
    assert.strictEqual(page.sources.length, 2, how);
    page.sources[1].open();
    const open = () => page.of('/api/dashboard-lock').filter((call) => !call.settled);
    for (const wait of [0, 2000, 4000]) {
      await page.clock.advance(wait);
      assert.strictEqual(open().length, 1, `${how}, after ${wait}`);
      open().forEach((call) => answers(call, page));
      await flush();
      assert.deepStrictEqual(page.left, [], how);
    }
    page.policyAnswers = true;
    page.policy.journal_id = 'two';
    await page.clock.advance(8000);
    assert.deepStrictEqual([page.left, page.assigned], [[0], ['/']], how);
    const over = policyReads(page);
    await page.clock.advance(120_000);
    assert.strictEqual(policyReads(page), over, `${how}: and then no more`);
  }
});

test('journal: an answer to what was asked before the stream broke says nothing of who answers behind the next', async () => {
  const reads = (page) => page.of('/api/dashboard-lock').filter((call) => !call.settled);
  const says = (page, call, name) => call.respond(200, JSON.stringify({ ...page.policy, journal_id: name }));
  for (const name of ['one', 'two']) {
    for (const way of ['the page\'s own read', 'a read for what comes from memory']) {
      const why = `${way}, then ${name}`;
      const page = await pageOf('one');
      page.policyAnswers = false;
      const late = way === 'the page\'s own read' ? page.window.solDashboardLock.refresh() : page.window.solDashboardLock.sameJournal();
      const [old] = reads(page);
      page.sources[0].onerror({});
      await page.clock.advance(1000);
      page.calls.filter((call) => !call.settled && !call.url.includes('dashboard-lock')).forEach((call) => call.respond(200));
      await page.clock.advance(1000);
      assert.strictEqual(page.sources.length, 2, why);
      page.sources[1].open();
      await flush();
      const fresh = reads(page).filter((call) => call !== old);
      assert.strictEqual(fresh.length, 1, `${why}: the new stream has a read of its own`);
      fresh[0].respond(503);
      await flush();
      says(page, old, 'one');
      await (way === 'the page\'s own read' ? flush() : late);
      // Nobody presses anything from here on.
      await page.clock.advance(2000);
      assert.strictEqual(reads(page).length, 1, `${why}: it goes on asking`);
      says(page, reads(page)[0], name);
      await flush();
      assert.deepStrictEqual([page.left.length, page.assigned], name === 'one' ? [0, []] : [1, ['/']], why);
      const over = policyReads(page);
      await page.clock.advance(10_000);
      assert.strictEqual(policyReads(page), over, `${why}: and then no more`);
    }
  }
});

test('journal: one that never had a name is known by the page\'s first stream alone', async () => {
  // Each step is a new stream ('open'), its end ('cut'), a name it answers with, or a
  // question ('ask') that is answered later ('late …'). The last is what is said of
  // it, now and from then on.
  for (const [steps, answer] of [
    [['open', 'unmarked', 'unmarked'], 'same'],
    [['unmarked', 'open', 'unmarked'], 'same'],
    [['open', 'unmarked', 'one'], 'same'],
    [['open', 'unmarked', 'cut', 'unmarked'], 'nameless'],
    [['open', 'unmarked', 'cut', 'open', 'unmarked'], 'unproved'],
    [['open', 'unmarked', 'cut', 'open', 'one'], 'unproved'],
    [['open', 'unmarked', 'cut', 'one', 'open', 'one'], 'unproved'],
    [['open', 'unmarked', 'cut', 'one'], 'unproved'],
    [['unmarked', 'open', 'one'], 'unproved'],
    [['unmarked', 'one'], 'unproved'],
    [['unmarked', 'open', 'cut', 'open', 'unmarked'], 'unproved'],
    [['unmarked', 'open', 'cut', 'open', 'one'], 'unproved'],
    [['none', 'open', 'one'], 'same'],
    [['none', 'open', 'unmarked'], 'same'],
    [['none', 'open', 'cut', 'one'], 'unproved'],
    [['none', 'open', 'cut', 'open', 'one'], 'unproved'],
    [['none', 'open', 'cut', 'open', 'unmarked'], 'unproved'],
    [['none', 'ask', 'open', 'late one', 'one'], 'same'],
    [['none', 'ask', 'open', 'late unmarked', 'unmarked'], 'same'],
    [['open', 'unmarked', 'ask', 'cut', 'open', 'late unmarked', 'one'], 'unproved'],
    [['open', 'unmarked', 'cut', 'ask', 'open', 'late one', 'one'], 'unproved'],
    [['open', 'unmarked', 'cut', 'ask', 'open', 'late one'], 'unproved'],
    [['open', 'one', 'cut', 'ask', 'open', 'late one', 'one'], 'same'],
    [['open', 'one', 'cut', 'ask', 'open', 'late unmarked', 'one'], 'same'],
  ]) {
    const first = steps.find((step) => !['open', 'cut', 'ask'].includes(step));
    const page = await pageOf(first === 'none' ? 'one' : first, { stream: false, ...(first === 'none' && { policyAnswers: false }) });
    if (first === 'none') {
      page.of('/api/dashboard-lock').forEach((call) => call.respond(503));
      await flush();
      page.policy.journal_id = steps.at(-1);
      page.policyAnswers = true;
    }
    let late = null;
    const lock = page.window.solDashboardLock;
    for (const step of steps) {
      if (step === 'open') {
        // After a cut the page asks for its heartbeat, and then opens another one.
        if (page.sources.at(-1).readyState === 2) {
          await page.clock.advance(1000);
          page.calls.filter((call) => !call.settled && call !== late?.call).forEach((call) => call.respond(200));
          await page.clock.advance(1000);
        }
        assert.strictEqual(page.sources.at(-1).readyState, 0, steps.join(', '));
        page.policyAnswers = false;
        page.sources.at(-1).open();
        page.of('/api/dashboard-lock').filter((call) => !call.settled && call !== late?.call).forEach((call) => call.respond(503));
        await flush();
        page.policyAnswers = true;
      } else if (step === 'cut') {
        page.sources.at(-1).onerror({});
      } else if (step === 'ask') {
        page.policyAnswers = false;
        const done = lock.sameJournal();
        late = { done, call: page.of('/api/dashboard-lock').at(-1) };
        page.policyAnswers = true;
      } else if (step.startsWith('late ')) {
        late.call.respond(200, JSON.stringify({ ...page.policy, journal_id: step.slice(5) }));
        assert.notStrictEqual(await late.done, 'same', `${steps.join(', ')}: it is of another stream`);
        late = null;
      } else if (step !== 'none') {
        page.policy.journal_id = step;
        await lock.refresh(true);
      }
      if (page.left.length) break;
    }
    // Once one with a name answers, the page that can't tell is over.
    const gone = answer === 'unproved' && steps.at(-1).endsWith('one');
    assert.deepStrictEqual([await lock.sameJournal(), await lock.sameJournal(), page.left], gone ? ['other', 'other', [0]] : [answer, answer, []], steps.join(', '));
  }
  const page = await pageOf('unmarked');
  page.window.solDashboardLock.startOver('/app/search/');
  assert.deepStrictEqual([page.left, dark(page), page.assigned, page.window.sessionStorage.getItem('a notice')], [[0], true, ['/app/search/'], null]);
});

test('journal: the page is as far down after the cover as it was before it', async () => {
  const page = makePage({ pin: true, grant: true });
  await page.clock.advance(0);
  assert.strictEqual(page.covered(), false);
  page.window.scrollTo = (_x, y) => { page.window.scrollY = y; };
  page.window.scrollY = 700;
  const said = page.window.solDashboardLock.beforeNavigation();
  assert.strictEqual(page.covered(), true);
  // Nothing under the cover has a height.
  page.window.scrollY = 0;
  assert.strictEqual(await said, 'open');
  assert.deepStrictEqual([page.covered(), page.window.scrollY], [false, 700]);
});

test('journal: no usable answer is said as that, in the time of one read, and a PIN on the same journal changes nothing', async () => {
  const page = await pageOf('one');
  const whose = page.window.solContinuity.thisJournal();
  page.policyAnswers = false;
  const last = () => page.of('/api/dashboard-lock').at(-1);
  for (const end of [(call) => call.respond(500), (call) => call.respond(200, '{}'), (call) => call.respond(200, 'no'), (call) => call.fail()]) {
    const asked = whose();
    end(last());
    assert.strictEqual(await asked, 'unread');
  }
  const asked = settledState(whose());
  await page.clock.advance(8000);
  assert.deepStrictEqual([asked.done, asked.value], [true, 'unread']);
  page.policyAnswers = true;
  assert.strictEqual(await whose(), 'same', 'and it can be asked again');

  for (const [status, body, headers, answer, assigned] of [
    [401, 'no', undefined, 'refused', ['/']], [403, '{}', undefined, 'refused', ['/']], [404, '{}', undefined, 'refused', []],
    [403, 'no', REFUSED, 'unread', []],
  ]) {
    const asked = await pageOf('one');
    const which = asked.window.solContinuity.thisJournal();
    asked.policyAnswers = false;
    const said = which();
    asked.of('/api/dashboard-lock').at(-1).respond(status, body, headers);
    assert.deepStrictEqual([await said, asked.assigned, dark(asked)], [answer, assigned, assigned.length > 0], `${status} ${body}`);
  }

  const away = await pageOf('one', { stream: false, start: state(1, 'hidden') });
  assert.strictEqual(await away.window.solContinuity.thisJournal()(), 'same', 'off the app\'s screen it asks as well');
  for (const [name, answer] of [['one', 'same'], ['unmarked', 'unproved']]) {
    const going = await pageOf(name, { start: state(1, 'visible') });
    const during = going.window.solContinuity.thisJournal();
    going.policyAnswers = false;
    const out = during();
    const call = going.of('/api/dashboard-lock').at(-1);
    going.says(state(2, 'hidden'));
    assert.strictEqual(going.window.appEvents.openStream(), null, 'the app ends the stream');
    going.policyAnswers = true;
    call.respond(200, JSON.stringify(going.policy));
    assert.strictEqual(await out, answer, `${name}, and when the page goes off it while it is asked`);
  }

  const pin = await pageOf(null, { pin: true, grant: true });
  const locked = pin.window.solContinuity.thisJournal();
  const still = pin.window.solContinuity.visit();
  pin.window.solDashboardLock.lock();
  await pin.clock.advance(0);
  assert.deepStrictEqual([await locked(), still()], ['same', false]);
});

const policyReads = (page) => page.of('/api/dashboard-lock').length;

test('away: while the app says the journal can\'t be reached no policy is read, PIN or none, and one is as it returns', async () => {
  for (const options of [{}, { pin: true, grant: true }]) {
    const page = makePage({ start: state(1, 'visible'), ...options });
    await page.clock.advance(0);
    assert.strictEqual(page.covered(), false);
    const before = policyReads(page);
    page.says(state(2, 'visible', 'unavailable'));
    await page.clock.advance(60000);
    assert.strictEqual(policyReads(page), before, 'nothing is asked of a journal that is known to be away');
    assert.strictEqual(page.covered(), !!options.pin, 'a page with a PIN closes as it does when a read fails');
    assert.deepStrictEqual(page.settled().slice(1).map((message) => [message.answers, message.state]), [[2, 'unverified']], 'said once');
    page.says(state(3, 'visible'));
    await page.clock.advance(0);
    assert.strictEqual(policyReads(page), before + 1);
    assert.strictEqual(page.covered(), false);
    assert.deepStrictEqual(page.settled().slice(2).map((message) => [message.answers, message.state]), [[3, 'content']]);
  }
});

test('away: a page shown while the journal is away stays closed, and before the PIN too', async () => {
  const shown = makePage({ start: state(1, 'visible'), pin: true, grant: true });
  await shown.clock.advance(0);
  shown.says(state(2, 'hidden'));
  const before = policyReads(shown);
  shown.says(state(3, 'visible', 'unavailable'));
  await shown.clock.advance(60000);
  assert.strictEqual(shown.covered(), true);
  assert.strictEqual(policyReads(shown), before);
  // PIN on another device meanwhile: nothing is shown on the old word.
  Object.assign(shown.policy, { revision: 'r2' });
  shown.says(state(4, 'visible'));
  await shown.clock.advance(0);
  assert.strictEqual(policyReads(shown), before + 1);
  assert.strictEqual(shown.covered(), true);
  assert.strictEqual(shown.settled().at(-1).state, 'locked');

  const cold = makePage({ start: state(1, 'visible', 'unavailable'), pin: true, grant: true, scripts: BEFORE_PIN });
  await cold.clock.advance(60000);
  assert.strictEqual(policyReads(cold), 0);
  assert.strictEqual(cold.booted(), 0);
  cold.says(state(2, 'visible'));
  await cold.clock.advance(0);
  assert.strictEqual(cold.booted(), 1);
});

test('away: "try again" on the lock screen asks, whatever the app says', async () => {
  const page = makePage({ start: state(1, 'visible', 'unavailable'), pin: true, scripts: BEFORE_PIN });
  await page.clock.advance(10000);
  assert.strictEqual(policyReads(page), 0);
  page.document.getElementById('dashboard-lock-retry').dispatchEvent({ type: 'click' });
  await page.clock.advance(0);
  assert.strictEqual(policyReads(page), 1);
  // The journal has answered, so the app's older word no longer counts.
  assert.strictEqual(page.document.getElementById('dashboard-lock-form').hidden, false);
  page.document.getElementById('dashboard-lock-pin').value = '12';
  await page.clock.advance(12000);
  assert.strictEqual(page.document.getElementById('dashboard-lock-form').hidden, false);
  assert.strictEqual(page.document.getElementById('dashboard-lock-pin').value, '12');
  const before = policyReads(page);
  assert.ok(before > 1, 'the policy is watched again');
  // Until a read gets no answer, or the app says it once more.
  page.policyAnswers = false;
  await page.clock.advance(5000);
  page.of('/api/dashboard-lock').filter((call) => !call.settled).forEach((call) => call.fail());
  await page.clock.advance(60000);
  assert.strictEqual(policyReads(page), before + 1);
  page.says(state(2, 'visible', 'unavailable'));
  await page.clock.advance(60000);
  assert.strictEqual(policyReads(page), before + 1);
});

// A read of the policy that is still out when the app says the journal is away.
const heldRead = async (options) => {
  const page = makePage({ start: state(1, 'visible'), pin: true, grant: true, policyAnswers: !options.scripts, ...options });
  await page.clock.advance(0);
  if (!options.scripts) {
    page.policyAnswers = false;
    page.window.solDashboardLock.refresh(true);
    await flush();
  }
  page.held = page.of('/api/dashboard-lock').filter((call) => !call.settled);
  assert.strictEqual(page.held.length, 1);
  page.says(state(2, 'visible', 'unavailable'));
  await flush();
  return page;
};
const OFF = JSON.stringify({ enabled: false, revision: 'off', timeout_seconds: 300, journal_id: null });

test('away: an answer to what was asked before the app said so opens nothing, and starts no reads', async () => {
  for (const options of [{}, { scripts: BEFORE_PIN }]) {
    for (const [why, end] of Object.entries({
      'the PIN was off then': (call) => call.respond(200, OFF),
      'the policy then': (call, page) => call.respond(200, JSON.stringify(page.policy)),
      'the proxy answers for the journal': (call) => call.respond(502, '{"error":"unreachable"}'),
      'half an answer': (call) => call.respond(200, OFF.slice(0, 20)),
      'its time runs out': () => {},
    })) {
      const page = await heldRead(options);
      const before = policyReads(page);
      end(page.held[0], page);
      page.policyAnswers = true;
      await page.clock.advance(60000);
      assert.strictEqual(page.covered(), true, why);
      if (options.scripts) assert.strictEqual(page.booted(), 0, why);
      assert.strictEqual(policyReads(page), before, why);
      page.says(state(3, 'visible'));
      await page.clock.advance(0);
      assert.strictEqual(policyReads(page), before + 1, why);
    }
  }
});

test('away: "try again" that gets no answer of the journal\'s own leaves the app\'s word standing', async () => {
  for (const [why, end] of Object.entries({
    'the proxy answers for the journal': (call) => call.respond(502, '{"error":"unreachable"}'),
    'half an answer': (call) => call.respond(200, OFF.slice(0, 20)),
    'the connection ends': (call) => call.fail(),
    'its time runs out': () => {},
  })) {
    const page = makePage({ start: state(1, 'visible', 'unavailable'), pin: true, scripts: BEFORE_PIN });
    await page.clock.advance(0);
    page.policyAnswers = false;
    page.document.getElementById('dashboard-lock-retry').dispatchEvent({ type: 'click' });
    await flush();
    end(page.of('/api/dashboard-lock').at(-1));
    page.policyAnswers = true;
    await page.clock.advance(60000);
    assert.strictEqual(policyReads(page), 1, why);
    assert.strictEqual(page.covered(), true, why);
  }
});

test('away: "try again" keeps its own read, however slowly it is answered', async () => {
  const page = makePage({ start: state(1, 'visible', 'unavailable'), pin: true, scripts: BEFORE_PIN, policyAnswers: false });
  await page.clock.advance(0);
  page.document.getElementById('dashboard-lock-retry').dispatchEvent({ type: 'click' });
  await page.clock.advance(7000);
  assert.strictEqual(policyReads(page), 1);
  page.of('/api/dashboard-lock')[0].respond(200, JSON.stringify(page.policy));
  await page.clock.advance(0);
  assert.strictEqual(page.document.getElementById('dashboard-lock-form').hidden, false);
});

test('away: a slow answer to an older question takes nothing back from a newer one', async () => {
  for (const [why, end] of Object.entries({
    'it was the policy': (call, page) => call.respond(200, JSON.stringify(page.policy)),
    'the proxy answered': (call) => call.respond(502, '{"error":"unreachable"}'),
    'the connection ended': (call) => call.fail(),
  })) {
    const page = await heldRead({ scripts: BEFORE_PIN, grant: false });
    page.document.getElementById('dashboard-lock-retry').dispatchEvent({ type: 'click' });
    await flush();
    const asked = page.of('/api/dashboard-lock').at(-1);
    assert.notStrictEqual(asked, page.held[0], why);
    asked.respond(200, JSON.stringify(page.policy));
    page.policyAnswers = true;
    await page.clock.advance(0);
    assert.deepStrictEqual([page.covered(), page.document.getElementById('dashboard-lock-form').hidden], [true, false], why);
    end(page.held[0], page);
    const before = policyReads(page);
    await page.clock.advance(11000);
    assert.strictEqual(page.document.getElementById('dashboard-lock-form').hidden, false, `${why}: the PIN can still be entered`);
    assert.ok(policyReads(page) > before, `${why}: and the policy is still read`);
  }
});

test('away: a policy that is being read is no journal that is away', async () => {
  const page = makePage({ start: state(1, 'visible'), pin: true, grant: true });
  await page.clock.advance(0);
  page.says(state(2, 'visible', 'unavailable'));
  page.window.solDashboardLock.heartbeat('r1');
  await page.clock.advance(0);
  assert.strictEqual(page.covered(), false);
  page.policyAnswers = false;
  const moves = [page.window.solDashboardLock.beforeNavigation(), page.window.solDashboardLock.beforeNavigation()];
  await flush();
  page.of('/api/dashboard-lock').filter((call) => !call.settled).forEach((call) => call.respond(200, JSON.stringify(page.policy)));
  assert.deepStrictEqual(await Promise.all(moves), ['open', 'open']);
});

test('away: once the journal has been heard, a move may read the policy, until a read gets no answer', async () => {
  const page = makePage({ start: state(1, 'visible'), pin: true, grant: true });
  await page.clock.advance(0);
  page.says(state(2, 'visible', 'unavailable'));
  page.window.solDashboardLock.heartbeat('r1');
  await page.clock.advance(0);
  assert.strictEqual(page.covered(), false);
  assert.strictEqual(await page.window.solDashboardLock.beforeNavigation(), 'open');
  page.window.dispatchEvent({ type: 'sol-dashboard-unlocked' });
  page.policyAnswers = false;
  const asked = page.window.solDashboardLock.refresh();
  await flush();
  page.of('/api/dashboard-lock').filter((call) => !call.settled).forEach((call) => call.fail());
  await asked;
  const before = policyReads(page);
  await page.clock.advance(60000);
  assert.strictEqual(policyReads(page), before);
});

test('away: the browser saying it is online asks nothing, and the stream opening does', async () => {
  const page = makePage({ start: state(1, 'visible', 'unavailable'), pin: true, grant: true });
  await page.clock.advance(0);
  const before = policyReads(page);
  page.window.dispatchEvent({ type: 'online' });
  await page.clock.advance(0);
  assert.strictEqual(policyReads(page), before);
  page.window.solDashboardLock.refresh(true);
  await page.clock.advance(0);
  assert.strictEqual(policyReads(page), before + 1);
  assert.strictEqual(page.covered(), false);
});

test('away: a heartbeat outranks the app\'s word, which can be old', async () => {
  const page = makePage({ start: state(1, 'visible'), pin: true, grant: true });
  await page.clock.advance(0);
  page.says(state(2, 'visible', 'unavailable'));
  await page.clock.advance(0);
  assert.strictEqual(page.covered(), true);
  const before = policyReads(page);
  page.window.solDashboardLock.heartbeat('r1');
  await page.clock.advance(0);
  assert.strictEqual(policyReads(page), before + 1);
  assert.strictEqual(page.covered(), false);
});

test('lock: a lock said late, once the page is open again, stops nothing', async () => {
  const page = makePage({ pin: true, grant: true });
  const heard = [];
  page.window.SolWrites = { otherJournal() {}, lock() { heard.push('lock'); } };
  page.window.addEventListener('sol-dashboard-pin-needed', () => heard.push('needed'));
  await page.clock.advance(0);
  assert.strictEqual(page.covered(), false);
  const granted = page.window.localStorage.getItem('solstone:dashboard-grant:one');
  page.window.localStorage.setItem('solstone:dashboard-policy', JSON.stringify({ journal: 'one', revision: 'r1', action: 'lock', event: 1 }));
  page.window.dispatchEvent({ type: 'storage', key: 'solstone:dashboard-policy' });
  assert.ok(granted);
  assert.strictEqual(page.covered(), false, 'the grant is good again');
  assert.ok(!heard.includes('needed'), 'nothing waits for an unlock that isn\'t coming');
});

test('lock: a journal that has no name yet is no other journal', async () => {
  const page = makePage({ pin: true, grant: true });
  let told = 0;
  page.window.SolWrites = { otherJournal() { told += 1; }, lock() {} };
  await page.clock.advance(0);
  for (const [journal, count] of [['unmarked', 0], ['one', 0], ['unmarked', 0], ['two', 1]]) {
    Object.assign(page.policy, { journal_id: journal, revision: `${journal}${count}` });
    await page.window.solDashboardLock.refresh();
    assert.strictEqual(told, count, journal);
  }
});

test('settled: a policy that can\'t be read is said once, then answered when a later read proves it', async () => {
  for (const [name, end, wait] of [['failed', (call) => call.fail(), 0], ['refused', (call) => call.respond(500), 0], ['no answer', () => {}, 5000]]) {
    const page = makePage({ start: state(1, 'visible') });
    await page.clock.advance(0);
    page.says(state(2, 'hidden'));
    page.policyAnswers = false;
    page.says(state(3, 'visible'));
    await flush();
    page.of('/api/dashboard-lock').forEach(end);
    await page.clock.advance(wait);
    const said = () => page.settled().slice(1).map((message) => [message.answers, message.state]);
    assert.deepStrictEqual(said(), [[3, 'unverified']], name);
    await page.clock.advance(4000 - (wait ? 4000 : 0));
    assert.deepStrictEqual(said(), [[3, 'unverified']], name);
    page.policyAnswers = true;
    await page.clock.advance(6000);
    assert.deepStrictEqual(said(), [[3, 'unverified'], [3, 'content']], `${name}: it goes on asking by itself`);
    const asked = page.of('/api/dashboard-lock').length;
    await page.clock.advance(20000);
    assert.strictEqual(page.of('/api/dashboard-lock').length, asked, `${name}: and stops once it knows`);
  }
});

// A PIN was set while the page was out of sight. Whatever still says there is
// none, the page isn't answered for as open until its own read has said so.
const withPin = { enabled: true, journal_id: 'one', revision: 'r2', timeout_seconds: 300 };
const opened = (page) => page.settled().filter((message) => message.answers === 9 && message.state !== 'unverified');

for (const before of ['hidden', 'preparing']) {
  for (const [clockCase, turned] of [['the same moment', 0], ['a clock turned back', -3_600_000], ['a clock turned on', 3_600_000]]) {
    test(`proof: a PIN set while ${before}, ${clockCase}: nothing older than the showing opens the page`, async () => {
      // api.js holds back a read begun while the page is hidden. Without it the
      // read is really out, and the lock has to tell the two apart by itself.
      const page = before === 'hidden'
        ? makePage({ start: state(1, 'visible'), scripts: FULL.slice(0, 4) })
        : makePage({ start: state(1, 'preparing') });
      await page.clock.advance(0);
      if (before === 'hidden') page.says(state(2, 'hidden'));
      const off = JSON.stringify(page.policy);
      const lock = page.window.solDashboardLock;
      // A read begun before the showing, still out, with an answer from before the PIN.
      page.policyAnswers = false;
      lock.refresh();
      await flush();
      const held = page.of('/api/dashboard-lock').filter((call) => !call.settled);
      assert.strictEqual(held.length, 1);
      Object.assign(page.policy, withPin);
      page.turned = turned;
      page.says(state(9, 'visible'));
      await flush();
      lock.heartbeat('off');
      lock.refresh();
      await flush();
      const own = page.of('/api/dashboard-lock').filter((call) => !call.settled && !held.includes(call));
      assert.strictEqual(own.length, 1, 'the showing has its own read');
      held.forEach((call) => call.respond(200, off));
      await flush();
      lock.heartbeat('off');
      await flush();
      assert.deepStrictEqual(opened(page), [], 'neither the held read nor a heartbeat opens it');
      own[0].fail();
      await flush();
      lock.heartbeat('off');
      await page.clock.advance(4900);
      assert.deepStrictEqual(opened(page), [], 'nor does a failed read');
      assert.deepStrictEqual(page.settled().filter((message) => message.answers === 9).map((message) => message.state), ['unverified']);
      page.policyAnswers = true;
      await page.clock.advance(5000);
      assert.deepStrictEqual(opened(page).map((message) => message.state), ['locked']);
      assert.strictEqual(page.covered(), true);
    });
  }
}

test('proof: a read replaced by a lock proves nothing, and the next one does', async () => {
  const page = makePage({ start: state(1, 'visible') });
  await page.clock.advance(0);
  page.says(state(2, 'hidden'));
  page.policyAnswers = false;
  page.says(state(9, 'visible'));
  await flush();
  const own = page.of('/api/dashboard-lock').filter((call) => !call.settled);
  page.window.solDashboardLock.changed({ ...page.policy });
  own.forEach((call) => call.respond(200, JSON.stringify(page.policy)));
  await flush();
  assert.deepStrictEqual(opened(page), []);
  page.policyAnswers = true;
  await page.clock.advance(5000);
  assert.deepStrictEqual(opened(page).map((message) => message.state), ['content']);
});

test('proof: while a PIN is being checked, its answer is no proof and the read follows it', async () => {
  const page = makePage({ start: state(1, 'visible'), pin: true, scripts: BEFORE_PIN });
  await page.clock.advance(0);
  page.document.getElementById('dashboard-lock-pin').value = '1234';
  page.document.getElementById('dashboard-lock-form').dispatchEvent({ type: 'submit', preventDefault() {} });
  await flush();
  page.says(state(9, 'visible', 'unavailable'));
  await flush();
  const before = page.of('/api/dashboard-lock').length;
  const said = () => page.settled().filter((message) => message.answers >= 9).map((message) => [message.answers, message.state]);
  page.of('/api/dashboard-lock/verify', 'POST')[0].respond(401, '{}');
  await flush();
  // It was asked before the app said that the journal is away.
  await page.clock.advance(60000);
  assert.strictEqual(page.of('/api/dashboard-lock').length, before);
  assert.deepStrictEqual(said(), [[9, 'unverified']]);
  page.says(state(10, 'visible'));
  await flush();
  assert.strictEqual(page.of('/api/dashboard-lock').length, before + 1);
  assert.deepStrictEqual(said(), [[9, 'unverified'], [10, 'locked']]);
});

test('proof: a departing page cannot uncover the app while its replacement loads', async () => {
  for (const duringView of [false, true]) {
    const page = makePage({ start: state(1, 'visible'), journal: 'one' });
    await page.clock.advance(0);
    page.says(state(2, 'hidden'));
    let finish;
    page.view = new Promise(resolve => { finish = resolve; });
    if (!duringView) page.policy.journal_id = 'two';
    page.says(state(3, 'visible'));
    await flush();
    if (duringView) {
      page.policy.journal_id = 'two';
      await page.window.solDashboardLock.refresh();
    }
    finish('content');
    await page.clock.advance(20000);
    assert.ok(page.window.solDashboardLock.left);
    assert.deepStrictEqual(page.settled().filter(m => m.answers === 3).map(m => m.state), ['unverified']);
  }
});

test('proof: a lock that engages while the view is still loading is what the app hears', async () => {
  const page = makePage({ start: state(1, 'preparing') });
  let tell;
  page.view = new Promise((resolve) => { tell = resolve; });
  await page.clock.advance(0);
  page.says(state(9, 'visible'));
  await flush();
  Object.assign(page.policy, withPin);
  page.window.solDashboardLock.heartbeat('r2');
  await flush();
  assert.strictEqual(page.covered(), true);
  tell('content');
  await flush();
  assert.deepStrictEqual(opened(page).map((message) => message.state), ['locked']);
});

test('prepared: one answer once the first view has its data, and none that shows it', async () => {
  for (const view of contract.settledStates.slice(0, 3)) {
    const page = makePage({ start: state(1, 'preparing') });
    let tell;
    page.view = new Promise((resolve) => { tell = resolve; });
    await page.clock.advance(20000);
    assert.deepStrictEqual(page.settled(), [], 'not before it has its data');
    tell(view);
    await page.clock.advance(20000);
    assert.deepStrictEqual(page.settled().map((message) => [message.answers, message.state]), [[1, view]]);
    page.policyAnswers = false;
    page.says(state(9, 'visible'));
    await flush();
    assert.deepStrictEqual(opened(page), [], 'being ready is no proof for the showing');
  }
  const locked = makePage({ start: state(1, 'preparing'), pin: true, grant: true, scripts: BEFORE_PIN });
  await locked.clock.advance(20000);
  assert.deepStrictEqual(locked.settled().map((message) => [message.answers, message.state]), [[1, 'locked']]);
});

test('prepared: a view that is ready only after the page was shown answers the showing alone', async () => {
  const page = makePage({ start: state(1, 'preparing') });
  let tell;
  page.view = new Promise((resolve) => { tell = resolve; });
  await page.clock.advance(0);
  page.says(state(2, 'visible'));
  await page.clock.advance(0);
  tell('content');
  await flush();
  assert.deepStrictEqual(page.settled().map((message) => message.answers), [2]);
});

test('settled: an answer that is ready after the page was hidden again is not given', async () => {
  const page = makePage({ start: state(1, 'visible') });
  await page.clock.advance(0);
  page.says(state(2, 'hidden'));
  page.policyAnswers = false;
  page.says(state(3, 'visible'));
  await flush();
  page.says(state(4, 'hidden'));
  page.of('/api/dashboard-lock').forEach((call) => call.respond(200, JSON.stringify(page.policy)));
  await page.clock.advance(20000);
  assert.deepStrictEqual(page.settled().map((message) => message.answers), [1]);
});

test('hidden: the stream, polls and open reads have stopped when the app\'s word returns', async () => {
  const page = makePage({ start: state(1, 'visible') });
  page.policy.journal_id = 'one';
  await page.clock.advance(0);
  page.sources[0].open();
  let polls = 0;
  let rests = 0;
  page.window.solContinuity.onReturn(() => { polls += 1; }, { onRest: () => { rests += 1; } });
  const read = settledState(page.window.apiJson('/app/x/api/state'));
  const plain = settledState(page.window.fetch('/app/x/api/other').then((response) => response.json()));
  const change = settledState(page.window.apiJson('/app/x/api/state', { method: 'POST', body: '{}' }));
  await flush();
  page.says(state(2, 'hidden'));
  assert.strictEqual(page.sources[0].closed, true);
  assert.strictEqual(rests, 1);
  assert.strictEqual(page.of('/app/x/api/state')[0].aborted, true);
  assert.strictEqual(page.of('/app/x/api/other')[0].aborted, true);
  assert.strictEqual(page.of('/app/x/api/state', 'POST')[0].aborted, false, 'a change already sent is left to finish');
  await page.clock.advance(60000);
  assert.deepStrictEqual([read.done, plain.done], [false, false], 'being hidden is not an error');
  assert.strictEqual(page.sources.length, 1, 'no stream while hidden');
  assert.deepStrictEqual([page.of('/app/x/api/state').length, page.of('/api/system/about').length], [1, 0]);
  page.of('/app/x/api/state', 'POST')[0].respond(200, '{"ok":1}');
  await flush();
  same(change.value, { ok: 1 });
  page.says(state(3, 'visible'));
  await flush();
  assert.strictEqual(page.sources.length, 2);
  page.sources[1].open();
  page.of('/app/x/api/state')[1].respond(200, '{"n":2}');
  page.of('/app/x/api/other')[1].respond(200, '{"n":3}');
  page.of('/api/system/about').forEach((call) => call.respond(200));
  await flush();
  same([read.value, plain.value], [{ n: 2 }, { n: 3 }]);
  assert.strictEqual(page.of('/app/x/api/state', 'POST').length, 1);
  assert.strictEqual(polls, 1, 'one return');
});

test('hidden: a page that has lost its link stops asking, and asks at once when it is shown', async () => {
  const page = makePage({ start: state(1, 'visible') });
  const asked = () => page.of('/api/system/about');
  const fail = async (ms) => {
    for (let at = 0; at < ms; at += 500) {
      await page.clock.advance(500);
      asked().filter((call) => !call.settled).forEach((call) => call.fail());
    }
  };
  await page.clock.advance(0);
  page.sources[0].open();
  page.sources[0].readyState = 2;
  page.sources[0].onerror({});
  await fail(8000);
  assert.strictEqual(page.window.appEvents.linkLost(), true);
  assert.ok(asked().length > 1);
  // Hidden while a question is out.
  while (asked().every((call) => call.settled)) await page.clock.advance(100);
  const before = asked().length;
  page.says(state(2, 'hidden'));
  await flush();
  page.window.dispatchEvent({ type: 'online' });
  await fail(60000);
  assert.strictEqual(asked().length, before);
  assert.strictEqual(page.window.appEvents.linkLost(), true, 'hiding is no proof that it is back');
  page.says(state(3, 'visible'));
  await flush();
  assert.ok(asked().length > before || page.sources.length > 1, 'it asks at once');
  assert.deepStrictEqual(page.reloads, []);
});

// The stream still looks open. The page asks, and nothing answers.
async function lostByQuestion(options) {
  const page = makePage({ start: state(1, 'visible'), ...options });
  await page.clock.advance(0);
  page.sources[0].open();
  await page.clock.advance(0);
  const answer = page.window.appEvents.checkLink();
  await flush();
  page.of('/api/system/about').forEach((call) => call.fail());
  assert.strictEqual(await answer, false);
  return page;
}

test('link: one the page\'s own question found lost is asked for again at once when the app says it is available', async () => {
  const page = await lostByQuestion();
  const asked = page.of('/api/system/about').length;
  page.says(state(2, 'visible', 'available'));
  await flush();
  assert.strictEqual(page.of('/api/system/about').length, asked * 2, 'one more round, now');
  page.of('/api/system/about').filter((call) => !call.settled)[0].respond(200);
  await flush();
  assert.strictEqual(page.window.appEvents.linkLost(), false);
  assert.strictEqual(page.sources.length, 2, 'and one new stream');
  assert.deepStrictEqual(page.reloads, []);
});

test('link: a press a lost link holds up asks the app for its connection once, and nothing else does', async () => {
  const reasons = (page) => page.wakes().map((message) => message.reason);
  const page = await lostByQuestion();
  await page.clock.advance(1000);
  assert.deepStrictEqual(reasons(page), [], 'nobody is waiting');
  const end = page.window.appEvents.want(() => {});
  await flush();
  assert.deepStrictEqual(reasons(page), ['blocked']);
  page.window.appEvents.want(() => {});
  await page.clock.advance(300);
  assert.deepStrictEqual(reasons(page), ['blocked'], 'two that wait at once are one');
  end();
  assert.deepStrictEqual(page.of('/app/x/api/save', 'POST'), [], 'it sends nothing again');

  // The press was there first, and the link is found lost while it waits.
  const pressed = makePage({ start: state(1, 'visible') });
  await pressed.clock.advance(0);
  pressed.sources[0].open();
  await pressed.clock.advance(0);
  pressed.window.appEvents.want(() => {});
  const answer = pressed.window.appEvents.checkLink();
  await flush();
  assert.deepStrictEqual(reasons(pressed), [], 'not before the link is known to be lost');
  pressed.of('/api/system/about').forEach((call) => call.fail());
  assert.strictEqual(await answer, false);
  await flush();
  assert.deepStrictEqual(reasons(pressed), ['blocked']);

  // Off its screen, the page has nobody to ask for. An app without the words isn't asked.
  const away = await lostByQuestion();
  away.says(state(2, 'hidden'));
  away.window.appEvents.want(() => {});
  await away.clock.advance(1000);
  assert.deepStrictEqual(reasons(away), []);
  for (const start of [{ start: null }, { types: ['link.pair'] }]) {
    const alone = await lostByQuestion(start);
    alone.window.appEvents.want(() => {});
    await alone.clock.advance(300);
    assert.deepStrictEqual(alone.sent.filter((message) => message.type === contract.wake), []);
    assert.strictEqual(alone.window.appEvents.linkLost(), true);
  }
});

test('hidden: a read cut off in its body is read again, unless the journal now answers otherwise', async () => {
  for (const [status, expected] of [[200, { n: 5 }], [404, undefined]]) {
    const page = await pageOf('one', { start: state(1, 'visible') });
    const read = settledState(page.window.apiJson('/app/x/api/big'));
    await flush();
    page.of('/app/x/api/big')[0].stream().push('{"n":');
    await flush();
    page.says(state(2, 'hidden'));
    page.says(state(3, 'visible'));
    await flush();
    page.of('/app/x/api/big')[1].respond(status, '{"n":5}');
    await flush();
    same(read.value, expected);
    if (status !== 200) assert.strictEqual(page.window.readOutcome(read.error), 'transient');
  }
});

test('hidden: a read whose view has gone is not asked again', async () => {
  const page = makePage({ start: state(1, 'visible') });
  await page.clock.advance(0);
  const controller = new AbortController();
  const read = settledState(page.window.apiJson('/app/x/api/state', { signal: controller.signal }));
  await flush();
  page.says(state(2, 'hidden'));
  await flush();
  controller.abort();
  page.says(state(3, 'visible'));
  await flush();
  assert.strictEqual(page.of('/app/x/api/state').length, 1);
  assert.ok(read.error);
});

test('preparing: reads go, and nothing else does until the page is shown', async () => {
  const device = ['dashboardLock.policy', 'dashboardLock.openSettings', 'dashboardLock.lock'];
  const page = makePage({ start: state(1, 'preparing'), types: [contract.ready, contract.settled, contract.wake, ...device], policyAnswers: false });
  page.policy.journal_id = 'one';
  page.of('/api/dashboard-lock').forEach((call) => call.respond(200, JSON.stringify(page.policy)));
  page.policyAnswers = true;
  await page.clock.advance(30000);
  assert.strictEqual(page.sources.length, 0, 'no stream');
  const read = settledState(page.window.apiJson('/app/x/api/state'));
  const changes = [
    settledState(page.window.apiJson('/app/x/api/seen', { method: 'POST', body: '{}' })),
    settledState(page.window.fetch('/app/x/api/seen', { method: 'POST' })),
  ];
  await flush();
  page.of('/app/x/api/state')[0].respond(200, '{"n":1}');
  await flush();
  same(read.value, { n: 1 });
  assert.deepStrictEqual(changes.map((change) => change.done), [false, false], 'waiting is not an error');
  assert.strictEqual(page.of('/app/x/api/seen', 'POST').length, 0, 'the journal heard of no change');
  assert.deepStrictEqual(page.sent.map((message) => message.type), [contract.ready, contract.settled], 'and the app of nothing but that it is ready');
  page.says(state(2, 'visible'));
  await flush();
  assert.strictEqual(page.sources.length, 1);
  assert.ok(page.sent.some((message) => message.type === 'dashboardLock.policy'));
  assert.strictEqual(page.of('/app/x/api/seen', 'POST').length, 2, 'each goes once it is');
});

test('preparing: a page hidden again before it was ever shown still sends nothing', async () => {
  const page = makePage({ start: state(1, 'preparing') });
  const controller = new AbortController();
  settledState(page.window.apiJson('/app/x/api/seen', { method: 'POST', body: '{}' }));
  const gone = settledState(page.window.fetch('/app/x/api/seen', { method: 'POST', signal: controller.signal }));
  await flush();
  page.says(state(2, 'hidden'));
  await page.clock.advance(20000);
  controller.abort();
  await flush();
  assert.ok(gone.error, 'one whose view has gone is over');
  assert.strictEqual(page.of('/app/x/api/seen', 'POST').length, 0);
  page.says(state(3, 'visible'));
  await flush();
  assert.strictEqual(page.of('/app/x/api/seen', 'POST').length, 1);
});

test('hidden: a read started while hidden waits, and a change saved on the way out goes', async () => {
  const page = await pageOf('one', { start: state(1, 'visible') });
  page.says(state(2, 'hidden'));
  const reads = [page.window.apiJson('/app/x/api/a'), page.window.fetch('/app/x/api/b')].map(settledState);
  settledState(page.window.apiJson('/app/x/api/save', { method: 'POST', body: '{}' }));
  await page.clock.advance(20000);
  assert.deepStrictEqual(reads.map((read) => read.done), [false, false]);
  assert.deepStrictEqual(['/app/x/api/a', '/app/x/api/b'].map((url) => page.of(url).length), [0, 0]);
  assert.strictEqual(page.of('/app/x/api/save', 'POST').length, 1);
  page.says(state(3, 'visible'));
  await flush();
  assert.deepStrictEqual(['/app/x/api/a', '/app/x/api/b'].map((url) => page.of(url).length), [1, 1]);
});

test('preparing: a notice on the page isn\'t marked as viewed until it is shown', async () => {
  const page = makePage({ start: state(1, 'preparing'), scripts: [...FULL, 'notice_context.js'] });
  const { viewAllowed } = page.window.SolNotice;
  await page.clock.advance(0);
  assert.strictEqual(viewAllowed(page.document, { visible: true }, page.window), false);
  page.says(state(2, 'visible'));
  await flush();
  assert.strictEqual(viewAllowed(page.document, { visible: true }, page.window), true);
  page.says(state(3, 'hidden'));
  assert.strictEqual(viewAllowed(page.document, { visible: true }, page.window), false);
});

test('a notice is marked as viewed only on screen, whoever asks, and the mark waits', async () => {
  const page = makePage({ start: state(1, 'visible'), scripts: [...FULL, 'notice_context.js'] });
  await page.clock.advance(0);
  const sent = [];
  const fetch = async (url) => { sent.push(url); return { status: 200, json: async () => ({}) }; };
  const row = { id: 'a'.repeat(32), op: 'view', operation_id: 'b'.repeat(32), generation: 'c'.repeat(32), revision: 1, attention_revision: 1 };
  const kept = new Map();
  const storage = { getItem: (key) => kept.get(key) ?? null, setItem: (key, value) => kept.set(key, value), removeItem: (key) => kept.delete(key) };
  const store = page.window.SolNotice.create({ storage, fetch, document: page.document, global: page.window });
  const one = () => page.window.SolNotice.postNoticeWrite({ ...row, operationId: row.operation_id, fetch });
  let step = 2;
  for (const out of ['hidden', 'preparing', 'covered']) {
    if (out === 'covered') page.document.documentElement.setAttribute('data-dashboard-covered', '');
    else page.says(state(step++, out));
    assert.strictEqual((await store.postView(row)).kept, true, out);
    assert.strictEqual((await one()).uncertain, true, out);
    assert.deepStrictEqual([sent, store.pending().id], [[], row.id], out);
    if (out === 'covered') page.document.documentElement.removeAttribute('data-dashboard-covered');
    else { page.says(state(step++, 'visible')); await flush(); }
  }
  assert.strictEqual((await store.postView(row)).kept, false);
  assert.deepStrictEqual([sent.length, store.pending()], [1, null]);
});

test('retired: everything stops for good', async () => {
  const page = makePage({ start: state(1, 'visible') });
  await page.clock.advance(0);
  page.sources[0].open();
  page.says(state(2, 'retired'));
  page.says(state(3, 'visible'));
  await page.clock.advance(60000);
  assert.strictEqual(page.sources.length, 1);
  assert.strictEqual(page.sources[0].closed, true);
  assert.deepStrictEqual(page.calls.filter((call) => call.url === '/api/system/about'), []);
});

const restoring = (restored) => (message) => (message.type === contract.wake ? { accepted: true, restored } : null);

test('refusals: together they ask the app once, and then every read is asked again', async () => {
  const page = await pageOf('one', { start: state(1, 'visible'), reply: restoring(true) });
  const reads = [page.window.apiJson('/app/x/api/a'), page.window.apiJson('/app/x/api/b'), page.window.fetch('/app/x/api/c').then((response) => response.json())].map(settledState);
  const change = settledState(page.window.apiJson('/app/x/api/a', { method: 'POST', body: '{}' }));
  page.policyAnswers = false;
  page.window.solDashboardLock.refresh();
  page.sources[0].readyState = 2;
  page.sources[0].onerror({});
  await flush();
  const refused = page.calls.filter((call) => !call.settled);
  assert.ok(refused.length >= 6, 'the reads, the change, the policy and the stream\'s question');
  refused.forEach((call) => call.respond(403, '', REFUSED));
  page.policyAnswers = true;
  await flush();
  page.calls.filter((call) => !call.settled).forEach((call) => call.respond(200, '{"ok":1}'));
  await flush();
  assert.deepStrictEqual(page.wakes().map((message) => message.reason), ['refused']);
  assert.deepStrictEqual(page.reloads, []);
  assert.deepStrictEqual(page.assigned, []);
  reads.forEach((read) => same(read.value, { ok: 1 }));
  assert.strictEqual(page.window.writeOutcome(change.error), 'not_sent');
  assert.strictEqual(page.of('/app/x/api/a', 'POST').length, 1, 'the change isn\'t sent again');
  assert.strictEqual(page.sources.length, 2, 'the stream is open again');
  assert.strictEqual(page.window.appEvents.linkLost(), false);
});

test('refusals: one sent before the last restore is asked again with no new question', async () => {
  const page = makePage({ start: state(1, 'visible'), reply: restoring(true) });
  await page.clock.advance(0);
  page.sources[0].open();
  await flush();
  const late = settledState(page.window.apiJson('/app/x/api/late'));
  const first = settledState(page.window.apiJson('/app/x/api/first'));
  await flush();
  page.of('/app/x/api/first')[0].respond(403, '', REFUSED);
  await flush();
  page.of('/app/x/api/first')[1].respond(200);
  page.of('/app/x/api/late')[0].respond(403, '', REFUSED);
  await flush();
  page.of('/app/x/api/late')[1].respond(200);
  await flush();
  same([first.value, late.value], [{}, {}]);
  assert.strictEqual(page.wakes().length, 1);
  // One sent after it needs a new one.
  settledState(page.window.apiJson('/app/x/api/next'));
  await flush();
  page.of('/app/x/api/next')[0].respond(403, '', REFUSED);
  await flush();
  assert.strictEqual(page.wakes().length, 2);
  assert.deepStrictEqual(page.reloads, []);
});

test('refusals: what an app couldn\'t restore is a lost link, and never reloads the page', async () => {
  const ends = {
    'not restored': () => restoring(false),
    'no answer': () => (message) => (message.type === contract.wake ? new Promise(() => {}) : null),
    'refused again': () => restoring(true),
  };
  for (const [name, reply] of Object.entries(ends)) {
    let answer = reply();
    const page = makePage({ start: state(1, 'visible'), reply: (message) => answer(message) });
    await page.clock.advance(0);
    page.sources[0].open();
    let returns = 0;
    page.window.solContinuity.onReturn(() => { returns += 1; });
    const read = settledState(page.window.apiJson('/app/x/api/a'));
    page.sources[0].readyState = 2;
    page.sources[0].onerror({});
    const refuseAll = async () => {
      await flush();
      page.calls.filter((call) => !call.settled).forEach((call) => call.respond(403, '', REFUSED));
      await flush();
    };
    for (let second = 0; second < 40; second += 1) { await refuseAll(); await page.clock.advance(1000); }
    assert.deepStrictEqual([page.reloads, page.assigned], [[], []], name);
    assert.strictEqual(page.window.readOutcome(read.error), 'transient', name);
    assert.strictEqual(page.window.appEvents.linkLost(), true, name);
    assert.strictEqual(returns, 0, name);

    // The app has its link again: the same page goes on.
    answer = restoring(true);
    for (let second = 0; second < 40 && !returns; second += 1) {
      await flush();
      page.calls.filter((call) => !call.settled).forEach((call) => call.respond(200, '{"ok":1}'));
      page.sources.at(-1).readyState === 0 && page.sources.at(-1).open();
      await page.clock.advance(1000);
    }
    assert.deepStrictEqual([page.window.appEvents.linkLost(), returns, page.reloads, page.assigned], [false, 1, [], []], name);
  }
});

test('refusals: an app that can\'t restore access gets one reload, as before', async () => {
  for (const [name, start] of [['an app that only marks its window', { marks: { [hostMarks.javascript_capability]: 1 } }], ['an app that only marks its name', { agent: `Browser/1 ${hostMarks.user_agent_product}` }], ['an app from before this', { start: state(1, 'visible'), types: ['link.pair'] }]]) {
    const page = makePage(start);
    await page.clock.advance(0);
    const read = settledState(page.window.apiJson('/app/x/api/a'));
    await flush();
    page.of('/app/x/api/a')[0].respond(403, '', REFUSED);
    await flush();
    assert.strictEqual(page.reloads.length, 1, name);
    assert.strictEqual(page.window.readOutcome(read.error), 'denied', name);
    assert.strictEqual(page.of('/app/x/api/a').length, 1, name);
  }
});

// The solstone app serves the journal to a browser on its computer too. Each run of the app has a new
// key, and only the owner, in the app, can give it to the tab: a load would be refused as well.
test('refusals: a browser\'s own tab keeps its page and goes on asking, until the owner lets it in again', async () => {
  const page = makePage({ agent: 'Browser/1 (Linux)' });
  await page.clock.advance(0);
  page.sources[0].open();
  const read = settledState(page.window.apiJson('/app/x/api/a'));
  const change = settledState(page.window.apiJson('/app/x/api/a', { method: 'POST', body: '{}' }));
  page.sources[0].readyState = 2;
  page.sources[0].onerror({});
  page.policyAnswers = false;
  for (let second = 0; second < 40; second += 1) {
    await flush();
    page.calls.filter((call) => !call.settled).forEach((call) => call.respond(403, 'forbidden', REFUSED));
    await page.clock.advance(1000);
  }
  assert.deepStrictEqual([page.reloads, page.assigned], [[], []]);
  assert.strictEqual(page.window.readOutcome(read.error), 'transient');
  assert.strictEqual(page.window.writeOutcome(change.error), 'not_sent');
  assert.strictEqual(page.of('/app/x/api/a', 'POST').length, 1, 'the change isn\'t sent again');
  assert.strictEqual(page.window.appEvents.linkLost(), true);

  page.policyAnswers = true;
  for (let second = 0; second < 40 && page.window.appEvents.linkLost(); second += 1) {
    await flush();
    page.calls.filter((call) => !call.settled).forEach((call) => call.respond(200, '{"ok":1}'));
    page.sources.at(-1).readyState === 0 && page.sources.at(-1).open();
    await page.clock.advance(1000);
  }
  assert.strictEqual(page.window.appEvents.linkLost(), false, 'the same page goes on');
  assert.deepStrictEqual([page.reloads, page.assigned], [[], []]);
});

test('refusals: behind the PIN, a browser\'s own tab says how to get back, and gets its PIN field by itself', async () => {
  const page = makePage({ journal: 'one', pin: true, scripts: BEFORE_PIN, agent: 'Browser/1 (Linux)' });
  const hidden = (id) => page.document.getElementById(`dashboard-lock-${id}`).hidden;
  await page.clock.advance(0);
  page.policyAnswers = false;
  page.window.solDashboardLock.refresh();
  await flush();
  page.calls.filter((call) => !call.settled).forEach((call) => call.respond(403, 'forbidden', REFUSED));
  await flush();
  assert.deepStrictEqual([hidden('offline'), hidden('refused'), hidden('why'), page.covered()], [false, false, true, true]);
  // A question that gets no answer at all is the ordinary loss again.
  page.window.solDashboardLock.refresh();
  await flush();
  page.calls.filter((call) => !call.settled).forEach((call) => call.fail());
  await flush();
  assert.deepStrictEqual([hidden('offline'), hidden('refused'), hidden('why')], [false, true, false]);
  page.policyAnswers = true;
  await page.clock.advance(10000);
  assert.deepStrictEqual([hidden('offline'), page.reloads, page.assigned], [true, [], []]);
});

test('refusals: the journal\'s own refusal ends the page at once, whatever the app says of its link', async () => {
  for (const status of [401, 403]) {
    for (const by of ['a read', 'the stream']) {
      for (const start of [{ start: state(1, 'visible'), reply: restoring(true) }, { start: state(1, 'visible'), reply: restoring(false) }, {}]) {
        const page = makePage(start);
        await page.clock.advance(0);
        page.sources[0].open();
        if (by === 'a read') settledState(page.window.apiJson('/app/x/api/a'));
        else {
          page.sources[0].readyState = 2;
          page.sources[0].onerror({});
          await page.clock.advance(1000);
        }
        await flush();
        page.calls.filter((call) => !call.settled).forEach((call) => call.respond(status, '{"error":"access ended","reason_code":"pl_revoked"}'));
        await flush();
        const said = `${status}, ${by}, ${JSON.stringify(start.start)}`;
        assert.ok(page.assigned.length >= 1, said);
        assert.deepStrictEqual(page.wakes(), [], said);
        assert.strictEqual(page.window.appEvents.linkLost(), false, said);
      }
    }
  }
});

// A lock nobody has told the page of yet. The PIN's time can run out while the
// page is hidden, and be known only once it is back and has read the policy.
const DEVICE_LOCK = ['dashboardLock.policy', 'dashboardLock.openSettings', 'dashboardLock.lock'];
const SAVE = '/app/x/api/save';
async function outcomeOf(page) {
  const before = page.of(SAVE, 'POST').length;
  const change = settledState(page.window.apiJson(SAVE, { method: 'POST', body: '{}' }));
  await flush();
  const went = page.of(SAVE, 'POST').length - before;
  page.of(SAVE, 'POST').filter((call) => !call.settled).forEach((call) => call.respond(200));
  return went ? 'sent' : page.window.writeOutcome(change.error);
}
// A tab in the background still gets its stream's frames.
const heard = (page) => {
  const stream = page.sources.at(-1);
  if (stream.readyState === 0) stream.open();
  stream.dispatchEvent({ type: 'heartbeat', data: '{}' });
};
const hide = (page, hidden) => {
  page.document.hidden = hidden;
  page.document.dispatchEvent({ type: 'visibilitychange' });
};

test('locks: once the PIN\'s time has run out no change goes, hidden or back, before the policy is read', async () => {
  for (const timeout of [60, 0]) {
    for (const app of [false, true]) {
      const name = `${timeout} s, ${app ? 'app' : 'browser'}`;
      const page = makePage({ pin: true, timeout, grant: true, ...(app ? { start: state(1, 'visible') } : {}) });
      await page.clock.advance(0);
      const away = (hidden, step) => (app ? page.says(state(step, hidden ? 'hidden' : 'visible')) : hide(page, hidden));
      const still = page.window.solContinuity.visit();
      assert.strictEqual(await outcomeOf(page), 'sent', name);
      away(true, 2);
      if (!app) assert.strictEqual(await outcomeOf(page), 'sent', `${name}: what a view saves as it is hidden`);
      assert.strictEqual(still(), true, name);
      await page.clock.advance(600000);
      page.policyAnswers = false;
      assert.strictEqual(still(), false, `${name}: work that goes on asks for itself`);
      if (!app) assert.strictEqual(await outcomeOf(page), 'not_sent', `${name}, hidden`);
      away(false, 3);
      await flush();
      assert.strictEqual(await outcomeOf(page), 'not_sent', `${name}, back`);
      assert.deepStrictEqual([still(), page.window.solDashboardLock.covered], [false, true], name);
      page.of('/api/dashboard-lock').filter((call) => !call.settled).forEach((call) => call.respond(200, JSON.stringify(page.policy)));
      await flush();
      assert.deepStrictEqual([await outcomeOf(page), still()], ['not_sent', false], name);
    }
  }
});

test('locks: a page that is back in time sends as before', async () => {
  const page = makePage({ pin: true, grant: true });
  await page.clock.advance(0);
  const still = page.window.solContinuity.visit();
  hide(page, true);
  await page.clock.advance(60000);
  heard(page);
  await flush();
  assert.strictEqual(await outcomeOf(page), 'sent', 'the PIN still has four minutes');
  page.policyAnswers = false;
  hide(page, false);
  await flush();
  assert.deepStrictEqual([await outcomeOf(page), still()], ['sent', true]);
});

test('locks: a screen lock counts while the page is hidden, a device\'s own lock once its time has run out', async () => {
  const pin = makePage({ pin: true, grant: true, types: DEVICE_LOCK });
  await pin.clock.advance(0);
  const lock = pin.window.solDashboardLock;
  lock.deviceState({ version: 1, supported: true, enabled: false, unlocked: false });
  const visit = pin.window.solContinuity.visit();
  hide(pin, true);
  lock.deviceScreenLocked();
  assert.deepStrictEqual([await outcomeOf(pin), visit()], ['not_sent', false], 'the PIN is asked for after a screen lock');

  const page = makePage({ types: DEVICE_LOCK });
  page.policy.journal_id = 'one';
  await page.clock.advance(0);
  const say = (unlocked) => page.window.solDashboardLock.deviceState({ version: 1, supported: true, enabled: true, unlocked });
  say(true);
  heard(page);
  await flush();
  const still = page.window.solContinuity.visit();
  assert.strictEqual(await outcomeOf(page), 'sent');
  // Back in time, the app keeps it open, and says so only then.
  hide(page, true);
  await page.clock.advance(5000);
  heard(page);
  await flush();
  assert.strictEqual(await outcomeOf(page), 'sent', 'away for five seconds');
  hide(page, false);
  await flush();
  assert.deepStrictEqual([await outcomeOf(page), still()], ['sent', true], 'the app hasn\'t said yet');
  // And away again before it has.
  hide(page, true);
  await page.clock.advance(5000);
  heard(page);
  await flush();
  assert.deepStrictEqual([await outcomeOf(page), still()], ['sent', true], 'twice in a row');
  hide(page, false);
  say(true);
  await flush();
  assert.deepStrictEqual([page.window.solDashboardLock.covered, still()], [false, true]);
  hide(page, true);
  await page.clock.advance(300000);
  assert.strictEqual(await outcomeOf(page), 'not_sent', 'the time has run out');
  hide(page, false);
  await flush();
  heard(page);
  assert.strictEqual(await outcomeOf(page), 'not_sent', 'the app hasn\'t said');
  const behind = page.window.solContinuity.visit();
  say(true);
  await flush();
  assert.deepStrictEqual([await outcomeOf(page), still(), behind(), page.window.solContinuity.visit()()], ['sent', false, false, true],
    'work from before the lock, or begun behind it, doesn\'t go on after it');
});

test('locks: the app\'s own word locks at once, and so does being away when no time is allowed', async () => {
  for (const [name, timeout, away] of [
    ['the app says locked', 300, (page) => page.window.solDashboardLock.deviceState({ version: 1, supported: true, enabled: true, unlocked: false })],
    ['the screen was locked', 300, (page) => page.window.solDashboardLock.deviceScreenLocked()],
    ['no time allowed', 0, () => {}],
  ]) {
    const page = makePage({ timeout, types: DEVICE_LOCK });
    page.policy.timeout_seconds = timeout;
    await page.clock.advance(0);
    page.window.solDashboardLock.deviceState({ version: 1, supported: true, enabled: true, unlocked: true });
    await flush();
    page.window.solDashboardLock.refresh();
    await flush();
    assert.strictEqual(await outcomeOf(page), 'sent', name);
    hide(page, true);
    away(page);
    await page.clock.advance(1000);
    assert.strictEqual(await outcomeOf(page), 'not_sent', name);
  }
});

test('locks: a move isn\'t told locked while a changed policy is being read', async () => {
  const page = makePage({ pin: true, grant: true });
  await page.clock.advance(0);
  page.policyAnswers = false;
  const said = page.window.solDashboardLock.beforeNavigation();
  await flush();
  const older = page.of('/api/dashboard-lock').filter((call) => !call.settled);
  page.window.solDashboardLock.heartbeat('off');
  older.forEach((call) => call.respond(200, JSON.stringify(page.policy)));
  await flush();
  assert.strictEqual(await said, 'unread');
  Object.assign(page.policy, { enabled: false, revision: 'off' });
  page.of('/api/dashboard-lock').filter((call) => !call.settled).forEach((call) => call.respond(200, JSON.stringify(page.policy)));
  await flush();
  assert.strictEqual(await page.window.solDashboardLock.beforeNavigation(), 'open');
});

test('locks: once the policy is known to have changed, no change goes until the new one is read', async () => {
  for (const pin of [false, true]) {
    for (const answer of [200, 500]) {
      const name = `${pin ? 'another PIN' : 'a first PIN'}, ${answer}`;
      const page = makePage({ pin, grant: pin });
      await page.clock.advance(0);
      const still = page.window.solContinuity.visit();
      assert.strictEqual(await outcomeOf(page), 'sent', name);
      page.policyAnswers = false;
      page.window.solDashboardLock.heartbeat('r2');
      await flush();
      assert.deepStrictEqual([await outcomeOf(page), still()], ['not_sent', false], name);
      Object.assign(page.policy, { enabled: true, journal_id: 'one', revision: 'r2', timeout_seconds: 300 });
      page.of('/api/dashboard-lock').filter((call) => !call.settled).forEach((call) => call.respond(answer, answer === 200 ? JSON.stringify(page.policy) : '{}'));
      await flush();
      assert.strictEqual(await outcomeOf(page), 'not_sent', `${name}: read`);
    }
  }
  // The time is still what counts once the answer is there.
  const same = makePage({ pin: true, grant: true });
  await same.clock.advance(0);
  same.window.solDashboardLock.heartbeat('r2');
  await flush();
  assert.strictEqual(same.window.solDashboardLock.covered, false);
  hide(same, true);
  await same.clock.advance(60000);
  assert.strictEqual(await outcomeOf(same), 'sent');
  // Turned off elsewhere: open again with the answer, and no lock is told of.
  const page = makePage({ pin: true, grant: true });
  await page.clock.advance(0);
  const visit = page.window.solContinuity.visit();
  page.policyAnswers = false;
  // A read that was out before the change may still bring the old one.
  page.window.solDashboardLock.refresh();
  await flush();
  Object.assign(page.policy, { enabled: false, revision: 'off' });
  const older = page.of('/api/dashboard-lock').filter((call) => !call.settled);
  assert.strictEqual(older.length, 1);
  page.window.solDashboardLock.heartbeat('off');
  page.window.solDashboardLock.heartbeat('off');
  await flush();
  older[0].respond(200, JSON.stringify({ enabled: true, journal_id: 'one', revision: 'r1', timeout_seconds: 300 }));
  await flush();
  assert.strictEqual(await outcomeOf(page), 'not_sent', 'the old answer opens nothing');
  const newer = page.of('/api/dashboard-lock').filter((call) => !call.settled);
  assert.strictEqual(newer.length, 1, 'a heartbeat more asks nothing more');
  newer[0].respond(200, JSON.stringify(page.policy));
  await flush();
  assert.deepStrictEqual([await outcomeOf(page), visit()], ['sent', true]);
});

test('refusals: a change alone asks the app, and never reloads what was typed', async () => {
  for (const restored of [true, false]) {
    const page = makePage({ start: state(1, 'visible'), reply: restoring(restored) });
    await page.clock.advance(0);
    const change = settledState(page.window.apiJson('/app/x/api/a', { method: 'POST', body: '{}' }));
    await flush();
    page.of('/app/x/api/a', 'POST')[0].respond(403, '', REFUSED);
    await page.clock.advance(6000);
    assert.strictEqual(page.window.writeOutcome(change.error), 'not_sent');
    assert.strictEqual(page.wakes().length, 1);
    assert.deepStrictEqual(page.reloads, []);
    assert.strictEqual(page.of('/app/x/api/a', 'POST').length, 1);
  }
});

test('refusals: a change sent with plain fetch asks the app too, and is not sent again', async () => {
  const page = makePage({ start: state(1, 'visible'), reply: restoring(true) });
  await page.clock.advance(0);
  const change = page.window.fetch('/app/x/api/a', { method: 'POST', body: '{}' });
  await flush();
  page.of('/app/x/api/a', 'POST')[0].respond(403, '', REFUSED);
  await page.clock.advance(6000);
  assert.strictEqual((await change).status, 403, 'the caller has its answer');
  assert.strictEqual(page.wakes().length, 1);
  assert.strictEqual(page.of('/app/x/api/a', 'POST').length, 1);
  assert.deepStrictEqual(page.reloads, []);
});

test('refusals: before the PIN the lock\'s own read follows the same rules', async () => {
  const page = makePage({ start: state(1, 'visible'), pin: true, scripts: BEFORE_PIN, reply: restoring(true) });
  await page.clock.advance(0);
  page.policyAnswers = false;
  const before = page.calls.length;
  page.window.solDashboardLock.refresh();
  await flush();
  assert.strictEqual(page.calls.length, before + 1);
  page.calls[before].respond(403, '', REFUSED);
  await flush();
  assert.strictEqual(page.wakes().length, 1);
  assert.strictEqual(page.calls.length, before + 2);
  assert.deepStrictEqual(page.reloads, []);
  page.calls[before + 1].respond(403, '', REFUSED);
  await flush();
  // Refused for good: the page stays, and stays covered.
  for (let i = 0; i < 4; i += 1) {
    page.window.solDashboardLock.refresh();
    await flush();
    page.calls.filter((call) => !call.settled).forEach((call) => call.respond(403, '', REFUSED));
    await flush();
  }
  assert.deepStrictEqual(page.reloads, []);
  assert.strictEqual(page.window.solDashboardLock.covered, true);
});

test('refusals: on the full page the lock\'s read costs one question and two requests, like any other', async () => {
  const page = makePage({ start: state(1, 'visible'), reply: restoring(true) });
  await page.clock.advance(0);
  page.policyAnswers = false;
  const before = page.calls.length;
  page.window.solDashboardLock.refresh();
  for (let i = 0; i < 6; i += 1) {
    await flush();
    page.of('/api/dashboard-lock').filter((call) => !call.settled).forEach((call) => call.respond(403, '', REFUSED));
  }
  assert.strictEqual(page.of('/api/dashboard-lock').length - before, 2);
  assert.strictEqual(page.wakes().length, 1);
  assert.deepStrictEqual(page.reloads, []);
});

test('refusals: a PIN the proxy refused is checked once access is back, with no second try by hand', async () => {
  const page = makePage({ start: state(1, 'visible'), pin: true, scripts: BEFORE_PIN, reply: restoring(true) });
  await page.clock.advance(0);
  const pin = page.document.getElementById('dashboard-lock-pin');
  pin.value = '1234';
  page.document.getElementById('dashboard-lock-form').dispatchEvent({ type: 'submit', preventDefault() {} });
  await flush();
  page.of('/api/dashboard-lock/verify', 'POST')[0].respond(403, '', REFUSED);
  await flush();
  assert.strictEqual(page.of('/api/dashboard-lock/verify', 'POST').length, 2);
  page.of('/api/dashboard-lock/verify', 'POST')[1].respond(200, JSON.stringify(page.policy));
  await flush();
  assert.strictEqual(page.booted(), 1);
  assert.strictEqual(page.wakes().length, 1);
  assert.deepStrictEqual(page.reloads, []);
});

test('the lock: its own keys and taps reach nothing of the page, and the press that locks counts as taken', async () => {
  const page = makePage({ start: state(1, 'visible'), pin: true });
  await page.clock.advance(0);
  const screen = page.document.getElementById('dashboard-lock-screen');
  for (const type of ['keydown', 'pointerdown', 'click']) {
    const event = { type, stopped: 0, prevented: 0, stopPropagation() { this.stopped += 1; }, preventDefault() { this.prevented += 1; } };
    screen.dispatchEvent(event);
    assert.deepStrictEqual([event.stopped, event.prevented], [1, 0], type);
  }
  // A view can listen on the way down too, so a press ends at the window. A click has to get to its button.
  for (const [type, ends] of [['keydown', 1], ['pointerdown', 1], ['touchstart', 1], ['wheel', 1], ['click', 0]]) {
    const event = { type, target: screen, stopped: 0, prevented: 0, stopImmediatePropagation() { this.stopped += 1; }, preventDefault() { this.prevented += 1; } };
    page.window.dispatchEvent(event);
    assert.deepStrictEqual([event.stopped, event.prevented], [ends, 0], `${type} at the window`);
  }
  for (const own of [true, false]) {
    const event = { type: 'click', prevented: 0, preventDefault() { this.prevented += 1; }, target: { closest: (at) => (own && at.includes('data-sol-lock-now') ? {} : null) } };
    page.document.dispatchEvent(event);
    assert.strictEqual(event.prevented, own ? 1 : 0, own ? 'the lock button' : 'another');
  }
});

test('the lock: the sun is drawn again as the page is uncovered, not before', async () => {
  const page = makePage({ start: state(1, 'visible'), pin: true, grant: true });
  const drawn = [];
  page.window.SunArc = { recompute: () => drawn.push(page.covered()) };
  await page.clock.advance(0);
  assert.strictEqual(page.covered(), false);
  const before = drawn.length;
  page.document.dispatchEvent({ type: 'click', preventDefault() {}, target: { closest: () => ({}) } });
  assert.deepStrictEqual([page.covered(), drawn.length], [true, before]);
  page.document.getElementById('dashboard-lock-pin').value = '1234';
  page.document.getElementById('dashboard-lock-form').dispatchEvent({ type: 'submit', preventDefault() {} });
  await flush();
  page.of('/api/dashboard-lock/verify', 'POST')[0].respond(200, JSON.stringify(page.policy));
  await flush();
  assert.strictEqual(page.covered(), false);
  assert.deepStrictEqual(drawn.slice(before), [false]);
});

test('the app\'s word is a hint: it never uncovers a locked page', async () => {
  const page = makePage({ start: state(1, 'visible'), pin: true, scripts: BEFORE_PIN });
  await page.clock.advance(0);
  for (let i = 2; i < 6; i += 1) page.says(state(i, 'visible', i % 2 ? 'available' : 'unavailable'));
  await page.clock.advance(20000);
  assert.strictEqual(page.covered(), true);
  assert.strictEqual(page.booted(), 0);
});

// What a page that has left still asks about the lock: while the browser holds on to it because
// the next one hasn't come, and as it goes. What was out as it left counts apart. The answers
// stop after a while, since each can lead to the next question at once.
const ENOUGH = 200;
const asked = (page) => page.of('/api/dashboard-lock').length;
const counted = (page) => {
  let answers = true;
  page.window.addEventListener('sol-dashboard-journal-left', () => { page.gone = { asked: asked(page), out: asksOut(page).length, waits: page.clock.waits.length, from: asked(page) }; });
  Object.defineProperty(page, 'policyAnswers', { get: () => answers && !(page.gone && asked(page) - page.gone.from > ENOUGH), set: (on) => { answers = on; } });
  return page;
};
async function askedAfterLeaving() {
  const other = (page) => Object.assign(page.policy, { journal_id: 'two', revision: 'r2' });
  const opened = async (options = {}) => counted(await pageOf('one', { pin: true, grant: true, ...options }));
  const found = async (page) => { other(page); page.window.solDashboardLock.refresh(); await flush(); };
  const access = () => {
    const held = { restored: [] };
    held.options = { start: state(1, 'visible'), reply: (message) => (message.type === contract.wake ? new Promise((resolve) => held.restored.push(() => resolve({ accepted: true, restored: true }))) : null) };
    return held;
  };
  // Each returns the page as it has just left, and what happens to it then.
  const ways = {
    'found after 20 s asleep': async () => { const page = await opened(); page.turned += 20000; await found(page); return [page]; },
    'found by a locked page itself': async () => { const page = counted(makePage({ journal: 'one', pin: true })); await page.clock.advance(0); other(page); await page.clock.advance(5000); return [page]; },
    'its access ended': async () => { const page = await opened(); page.window.solDashboardLock.leave(); return [page]; },
    'back online': async () => { const page = await opened(); await found(page); return [page, () => page.window.dispatchEvent({ type: 'online' })]; },
    'hidden and shown': async () => { const page = await opened(); await found(page); return [page, () => { for (const on of [true, false]) { page.document.hidden = on; page.document.dispatchEvent({ type: 'visibilitychange' }); } }]; },
    'the stream goes on': async () => { const page = await opened(); await found(page); return [page, () => { const [source] = page.sources; source.dispatchEvent({ type: 'heartbeat', data: '{"dashboard_lock_revision":"r3"}' }); source.onerror?.({}); source.open?.(); }]; },
    'asked outright who answers': async () => { const page = await opened(); await found(page); return [page, () => { page.window.solDashboardLock.whoAnswers(); page.window.solDashboardLock.sameForReads(); }]; },
    'told to ask': async () => { const page = await opened(); await found(page); return [page, () => { page.window.solDashboardLock.refresh(true); }]; },
    'a late answer of its own journal': async () => { const page = await opened(); page.policyAnswers = false; page.window.solDashboardLock.refresh(); page.turned += 20000; page.window.solDashboardLock.startOver('/'); return [page, () => { page.policyAnswers = true; says(page); }]; },
    'a late answer of the other': async () => { const page = await opened(); page.policyAnswers = false; page.window.solDashboardLock.refresh(); page.turned += 20000; page.window.solDashboardLock.startOver('/'); return [page, () => { page.policyAnswers = true; other(page); says(page); }]; },
    'a late failure': async () => { const page = await opened(); page.policyAnswers = false; page.window.solDashboardLock.refresh(); page.window.solDashboardLock.startOver('/'); return [page, () => { page.policyAnswers = true; asksOut(page).forEach((call) => call.fail()); }]; },
  };
  for (const [name, ask] of [['the page asks', (lock) => { lock.refresh(); }], ['a read asks', (lock) => { lock.whoAnswers(); }]]) {
    ways[`refused, and the access is back, ${name}`] = async () => {
      const held = access();
      const page = await opened(held.options);
      page.policyAnswers = false;
      ask(page.window.solDashboardLock);
      asksOut(page).forEach((call) => call.respond(403, '', REFUSED));
      await flush();
      assert.strictEqual(held.restored.length, 1, 'access is asked for');
      page.window.solDashboardLock.startOver('/');
      return [page, () => { page.policyAnswers = true; held.restored.forEach((back) => back()); }];
    };
  }
  // Cut as the app took the page off screen, and asked again once it is shown.
  ways['cut off screen, and shown again'] = async () => {
    const page = await opened({ start: state(1, 'visible') });
    page.policyAnswers = false;
    page.window.solDashboardLock.refresh();
    await flush();
    page.says(state(2, 'hidden'));
    await flush();
    page.window.solDashboardLock.startOver('/');
    return [page, () => { page.policyAnswers = true; page.says(state(3 + page.sent.length, 'visible')); }];
  };
  // Before the PIN this file is alone: it has a check of its own every five seconds, and asks a
  // refused question once more itself.
  const alone = (options = {}) => {
    const page = counted(makePage({ journal: 'one', pin: true, scripts: BEFORE_PIN, ...options }));
    page.window.solEntry = { loadAgain() { page.assigned.push('again'); } };
    return page;
  };
  ways['alone, found by a locked page itself'] = async () => { const page = alone(); await page.clock.advance(0); other(page); await page.clock.advance(5000); return [page]; };
  ways['alone, refused, and the access is back'] = async () => {
    const held = access();
    const page = alone(held.options);
    await page.clock.advance(0);
    page.policyAnswers = false;
    page.window.solDashboardLock.refresh();
    asksOut(page).forEach((call) => call.respond(403, '', REFUSED));
    await flush();
    assert.strictEqual(held.restored.length, 1, 'access is asked for');
    page.window.solDashboardLock.startOver('/');
    return [page, () => { page.policyAnswers = true; held.restored.forEach((back) => back()); }];
  };
  const table = {};
  for (const [way, go] of Object.entries(ways)) {
    const [page, then = () => {}] = await go();
    assert.ok(page.gone, way);
    const since = () => asked(page) - page.gone.asked;
    then();
    await flush();
    await page.clock.advance(60000);
    then();
    await page.clock.advance(1000);
    const held = since();
    page.gone.from = asked(page);
    page.window.dispatchEvent({ type: 'pagehide', persisted: false });
    await page.clock.advance(20000);
    table[way] = { out: page.gone.out, held, going: since() - held };
  }
  return table;
}

test('left: a page that has left asks nothing more about the lock, however long the next one takes', async () => {
  const table = await askedAfterLeaving();
  assert.deepStrictEqual(Object.entries(table).filter(([, { held, going }]) => held || going), []);
  assert.deepStrictEqual(Object.entries(table).filter(([, { out }]) => out).map(([way]) => way.split(' ', 2).join(' ')), ['a late', 'a late', 'a late']);
});

// Before the PIN this file is alone, and in an app that can't restore access a refused question loads the page again.
// The refusal is there, and the page leaves at each step between that and the load.
async function loadedAfterLeaving() {
  const table = [];
  for (let step = 0; step < 24; step += 1) {
    const page = counted(makePage({ journal: 'one', pin: true, scripts: BEFORE_PIN, types: ['link.pair'] }));
    page.window.solEntry = { loadAgain() { page.assigned.push('again'); } };
    await page.clock.advance(0);
    page.policyAnswers = false;
    page.window.solDashboardLock.refresh();
    asksOut(page)[0].respond(403, '', REFUSED);
    for (let n = 0; n < step; n += 1) await Promise.resolve();
    const before = page.reloads.length;
    page.window.solDashboardLock.startOver('/');
    page.policyAnswers = true;
    await flush();
    await page.clock.advance(20000);
    table.push({ step, before, after: page.reloads.length - before, assigned: page.assigned.length, asked: asked(page) - page.gone.asked });
  }
  return table;
}
test('left: a late access refusal cannot replace the chosen destination', async () => {
  for (const status of [401, 403]) {
    for (const leave of [false, true]) {
      const page = await pageOf('one');
      page.policyAnswers = false;
      const lock = page.window.solDashboardLock;
      const answer = lock.whoAnswers();
      await flush();
      const body = asksOut(page)[0].stream(status);
      await flush();
      if (leave) lock.startOver('/app/support/');
      else body.end();
      await answer;
      assert.deepStrictEqual(page.assigned, [leave ? '/app/support/' : '/']);
      assert.strictEqual(page.reloads.length, 0);
      assert.ok(lock.left);
    }
  }
});

test('left: a refusal that arrives as the page leaves doesn\'t load the old address again', async () => {
  const table = await loadedAfterLeaving();
  assert.deepStrictEqual(table.filter(({ after, asked: more, assigned }) => after || more || assigned !== 1), []);
  assert.ok(table[0].before === 0 && table.at(-1).before === 1, 'a page that stays is loaded again, once');
});

test('left: its questions are given up, and a PIN that is on its way is not', async () => {
  const page = makePage({ journal: 'one', pin: true });
  await page.clock.advance(0);
  await enterPin(page);
  page.policyAnswers = false;
  page.window.solDashboardLock.whoAnswers();
  await flush();
  const [pin] = page.of('/api/dashboard-lock/verify', 'POST');
  const [question] = asksOut(page);
  page.window.solDashboardLock.leave();
  assert.deepStrictEqual([pin.settled, pin.aborted, question.aborted], [false, false, true]);
});

test('left: the next lock asks as ever, and a page that is brought back goes again', async () => {
  const tab = new Map();
  const page = counted(makePage({ journal: 'one', tab, pin: true }));
  await page.clock.advance(0);
  await page.clock.advance(5000);
  Object.assign(page.policy, { journal_id: 'two', revision: 'r2' });
  await page.clock.advance(5000);
  assert.deepStrictEqual(page.assigned, ['/']);
  await page.clock.advance(20000);
  assert.deepStrictEqual(page.clock.waits.slice(page.gone.waits).filter((ms) => ms === 5000), [], 'its own check is over');
  const next = makePage({ journal: 'two', tab, pin: true });
  await next.clock.advance(0);
  const first = next.of('/api/dashboard-lock').length;
  await next.clock.advance(60000);
  assert.deepStrictEqual([next.covered(), next.of('/api/dashboard-lock').length - first], [true, 12], 'every five seconds');
  // The next page never came, and the browser shows the old one as it was put away.
  const asked = page.of('/api/dashboard-lock').length;
  page.window.dispatchEvent({ type: 'pagehide', persisted: true });
  page.window.dispatchEvent({ type: 'pageshow', persisted: true });
  await page.clock.advance(20000);
  assert.deepStrictEqual([page.assigned, page.covered()], [['/', '/'], true]);
  assert.strictEqual(page.of('/api/dashboard-lock').length, asked);
});

(async () => {
  let failed = 0;
  for (const [name, fn] of cases) {
    try {
      await fn();
    } catch (error) {
      failed += 1;
      console.error(`FAIL ${name}\n${String(error.stack || error).split('\n').slice(0, 9).join('\n')}\n`);
      if (!process.env.ALL) break;
    }
  }
  if (failed) process.exit(1);
  console.log(`DOM CASES: ${cases.length} passed`);
})();
