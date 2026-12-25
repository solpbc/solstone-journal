// SPDX-License-Identifier: AGPL-3.0-only
// Copyright (c) 2026 sol pbc

// A link that drops for a moment changes nothing the page has confirmed, and
// one that stays down, or an answer that is really bad, is still said. Runs the
// page's own reads (api.js, continuity.js, store.js, views.js) with a clock and a network this
// file moves by hand, so every order here is exact.

const assert = require('assert');
const fs = require('fs');
const path = require('path');
const v8 = require('v8');
const vm = require('vm');
const { withViewRuntime, EXPORT_ANCHOR } = require('./view_runtime');

const manifestDir = process.argv[2];
if (!manifestDir) throw new Error('manifest directory required');
const api = fs.readFileSync(path.join(manifestDir, '../solstone-core-convey-shell/assets/static/api.js'), 'utf8');
const continuity = fs.readFileSync(path.join(manifestDir, '../solstone-core-convey-shell/assets/static/continuity.js'), 'utf8');
const interval = /\n {2}visibleInterval\(fn, ms,[\s\S]*?\n {2}\},\n/.exec(
  fs.readFileSync(path.join(manifestDir, '../solstone-core-convey-shell/assets/static/app.js'), 'utf8'))[0];
const source = fs.readFileSync(path.join(manifestDir, 'assets/home.js'), 'utf8').replace(EXPORT_ANCHOR, `
  window.__home = { wireRealtime, refreshVitals, refreshBriefing, readFirstMinutes, readAgents, refreshNoticeUnread, keepPlace, holdPlace: (root) => keepPlace(ctx, root),
    glance: () => { const { glance, notes } = homeHealthGlance(lastPulse); return { verdict: glance.verdict, notes: notes.length }; },
    status: () => homeHealthGlance(lastPulse).glance,
    issues: () => homeHealthGlance(lastPulse).glance.issues.map((issue) => issue.text),
    setSurface: (value) => { surface = value; }, onFirstPage: () => { isFirstPage = true; },
    state: () => ({ briefing: briefingData?.sections?.yesterday ?? null, pulse: lastPulse, firstMinutes: firstMinutesPayload,
      agents: agentsPayload, notices: noticeUnread, noticesStale: noticeUnreadStale }) };
${EXPORT_ANCHOR}`);

const ORIGIN = 'http://127.0.0.1:5015';
const PULSE = '/app/home/api/pulse';
const BRIEFING = '/app/home/api/briefing';
const flush = async () => { for (let i = 0; i < 12; i += 1) await new Promise((resolve) => setImmediate(resolve)); };

const pulse = (extra = {}) => ({ health_glance: { verdict: 'ok', severity: 'green', issues: [] }, narrative_content: 'a day', needs_you_items: [],
  segment_count: 1, today: '20261222', home_state: 'content', ...extra });
const briefing = (text) => ({ exists: true, phase: 'ready', sections: { yesterday: text }, meta: {}, analysis_day: '20261221' });
const status = (extra = {}) => ({ event: 'status', services: [], crashed: [], tasks: [], recent_tasks: [], held: [], queues: {}, ...extra });

// `polls`: what the page reads by the clock runs too, not only on a return.
function makeHome({ outcomes = true, deaf = false, polls = false, offScreen = false } = {}) {
  let now = 1_800_000_000_000;
  let timerId = 0;
  const timers = new Map();
  const calls = [];
  const connection = [];
  const tracts = {};
  const docListeners = {};
  const winListeners = new Set();
  const winTypes = new Map();
  const linkListeners = [];
  let linkLost = false;
  const warnings = [];
  let tryAgain = null;
  class Clock extends Date {
    constructor(...args) { super(...(args.length ? args : [now])); }
    static now() { return now; }
  }
  // Just enough page for yesterday's side and the warning drawn after it.
  let drawn = '';
  const panel = {
    get innerHTML() { return drawn; },
    set innerHTML(html) { drawn = html; warnings.length = 0; },
    contains: () => false, querySelector: () => null, querySelectorAll: () => [],
  };
  const story = { innerHTML: '' };
  const tab = { focus(how) { document.activeElement = tab; tab.how = how; } };
  const details = {}; // the notice's other control
  const elsewhere = {};
  let button = null;
  const account = {
    insertAdjacentHTML(_, html) {
      warnings.push(html);
      button = html.includes('[try again]') ? { addEventListener(_, fn) { tryAgain = fn; }, focus() { document.activeElement = button; } } : null;
    },
    get nextElementSibling() {
      if (!warnings.length) return null;
      return { classList: { contains: () => true }, querySelector: () => button, contains: (el) => !!el && (el === button || el === details),
        remove() { warnings.pop(); tryAgain = null; if (document.activeElement === button || document.activeElement === details) document.activeElement = null; } };
    },
  };
  // The status card, for a test that asks for it, and the notice it can have.
  let statusCard = null;
  let statusNotice = false;
  const status = {
    contains: () => false, querySelector: () => null,
    insertAdjacentHTML() { statusNotice = true; },
    get nextElementSibling() {
      return statusNotice ? { classList: { contains: () => true }, querySelector: () => null, contains: (el) => !!el && el === details,
        remove() { statusNotice = false; if (document.activeElement === details) document.activeElement = null; } } : null;
    },
  };
  const document = {
    readyState: 'complete', hidden: false, title: '',
    addEventListener(type, fn) { (docListeners[type] = docListeners[type] || []).push(fn); },
    removeEventListener() {},
    querySelector: () => null, querySelectorAll: () => [],
    getElementById: (id) => (id === 'pulse-briefing' && drawn.includes('id="pulse-briefing"') ? account : id === 'pulse-vitals' ? statusCard : id.startsWith('pulse-account-tab-') ? tab : null),
  };
  const window = {
    document, console: { ...console, warn() {}, error() {}, debug() {} }, Date: Clock,
    location: { href: `${ORIGIN}/app/home/`, origin: ORIGIN, pathname: '/app/home/', search: '', hash: '' },
    addEventListener(type, fn) { winListeners.add(fn); winTypes.set(fn, [...(winTypes.get(fn) || []), type]); }, removeEventListener(type, fn) { winListeners.delete(fn); },
    createViewReady: () => () => {},
    setTimeout(fn, ms = 0) { timerId += 1; timers.set(timerId, { fn, due: now + ms }); return timerId; },
    clearTimeout(id) { timers.delete(id); },
    setInterval(fn, ms) {
      if (!polls) return 0;
      const id = timerId += 1;
      const arm = () => timers.set(id, { due: now + ms, fn() { arm(); fn(); } });
      arm();
      return id;
    },
    clearInterval(id) { timers.delete(id); },
    JournalFormat: { timestamp: (at) => `time ${at}`, dayFull: (day) => day, day: (day) => day, time: (at) => at },
    SurfaceState: { error: ({ heading, retry }) => `[error ${heading}]${retry ? '[try again]' : ''}`, serverMessageFrom: () => '' },
    appEvents: {
      listen(tract, fn) { (tracts[tract] = tracts[tract] || []).push(fn); return () => {}; },
      onConnectionState(fn) { connection.push(fn); return () => {}; },
      linkLost: () => linkLost, onLink(fn) { linkListeners.push(fn); return () => {}; }, verify: async () => !linkLost,
    },
    fetch(url, init) {
      const call = { url: new URL(url, ORIGIN).pathname, open: true };
      const answer = new Promise((resolve, reject) => {
        const settle = (fn) => (value) => { call.open = false; fn(value); };
        const json = { 'content-type': 'application/json' };
        call.ok = settle((body) => resolve(new Response(JSON.stringify(body), { status: 200, headers: json })));
        call.text = settle((body) => resolve(new Response(body, { status: 200, headers: json })));
        call.status = (code, body = {}) => { call.open = false; resolve(new Response(JSON.stringify(body), { status: code, headers: json })); };
        call.drop = settle(() => reject(new window.Failure('Failed to fetch')));
        init?.signal?.addEventListener('abort', () => {
          call.aborted = true;
          if (!deaf) { call.open = false; reject(init.signal.reason); }
        }, { once: true });
      });
      calls.push(call);
      return answer;
    },
  };
  Object.assign(window, { window, Response, Headers, URL, AbortController, AbortSignal, DOMException, ReadableStream, TextDecoder });
  if (offScreen) window.solDashboardHost = { onScreen: false, preparing: true, sending: () => 0 };
  document.defaultView = window;
  vm.createContext(window);
  // Retries wait exactly 1 s and 3 s, and a lost request fails with the page's own TypeError.
  vm.runInContext('Math.random = () => 0.5; window.Failure = TypeError;', window);
  vm.runInContext(api, window, { filename: 'api.js' });
  if (!outcomes) vm.runInContext('delete window.readOutcome;', window);
  assert.strictEqual(vm.runInContext('typeof window.readOutcome', window), outcomes ? 'function' : 'undefined');
  vm.runInContext(continuity, window, { filename: 'continuity.js' });
  vm.runInContext(`window.AppServices = {${interval}};`, window, { filename: 'app.js' });
  vm.runInContext(withViewRuntime(source), window, { filename: 'home.js' });
  window.__home.setSurface({ querySelector: (selector) => ({ '#pulse-account-panel-yesterday': panel, '[data-account-part="narrative"]': story })[selector] ?? null, querySelectorAll: () => [],
    get innerHTML() { return drawn; }, set innerHTML(html) { drawn = html; warnings.length = 0; } }); // the page painted afresh
  window.__home.wireRealtime();

  const page = {
    window, home: window.__home, calls, warnings, panel, story, timers, winListeners,
    tryAgain: () => tryAgain(),
    focusOn: (what) => { document.activeElement = { 'try again': button, details, elsewhere }[what]; },
    focused: () => (document.activeElement === tab ? 'tab' : document.activeElement === elsewhere ? 'elsewhere' : document.activeElement ? 'in the notice' : null),
    focusedHow: () => tab.how,
    showStatusCard() { statusCard = status; },
    statusNotice: () => statusNotice,
    problem: () => (warnings.length ? 'notice' : drawn.includes('data-phase="error"') ? 'error' : null),
    of: (url) => calls.filter((call) => call.url === url),
    last: (url) => page.of(url).at(-1),
    glance: () => window.__home.glance(),
    state: () => window.__home.state(),
    async send(tract, message) { (tracts[tract] || []).forEach((fn) => fn({ tract, ...message })); await flush(); },
    async stream(up) { connection.forEach((fn) => fn({ connected: up, state: up ? 'connected' : 'disconnected' })); await flush(); },
    async link(up) { linkLost = !up; linkListeners.forEach((fn) => fn(linkLost)); await flush(); },
    async tell(type) { [...winListeners].filter((fn) => winTypes.get(fn).includes(type)).forEach((fn) => fn({ type, persisted: true })); await flush(); },
    async lock() { window.solDashboardLock = { covered: true }; await page.tell('sol-dashboard-pin-needed'); },
    async unlock() { window.solDashboardLock = { covered: false }; await page.tell('sol-dashboard-unlocked'); },
    async show(visible) { document.hidden = !visible; (docListeners.visibilitychange || []).forEach((fn) => fn()); await flush(); },
    // Runs every timer that falls due, in order, letting replies settle between.
    async pass(ms) {
      const end = now + ms;
      for (;;) {
        const next = [...timers].filter(([, t]) => t.due <= end).sort((a, b) => a[1].due - b[1].due)[0];
        if (!next) break;
        timers.delete(next[0]);
        now = Math.max(now, next[1].due);
        next[1].fn();
        await flush();
      }
      now = end;
      await flush();
    },
    // Answers whatever is asked at `url` the same way until time is up.
    // A read that finds nothing is sent three times before the page hears of it.
    async lose(url, answer = (call) => call.status(503)) {
      const before = page.of(url).length;
      await page.passAnswering(5000, url, answer);
      assert.strictEqual(page.of(url).length, before + 2, `control: ${url} was lost`);
    },
    async passAnswering(ms, url, answer) {
      for (let spent = 0; spent < ms; spent += 250) {
        page.of(url).filter((call) => call.open).forEach(answer);
        await page.pass(250);
      }
    },
  };
  return page;
}

// A page that has confirmed everything it shows.
async function settled(options) {
  const page = makeHome(options);
  await page.stream(true);
  await page.send('supervisor', status());
  page.last(PULSE).ok(pulse());
  await flush();
  page.last(BRIEFING).ok(briefing('confirmed'));
  await flush();
  assert.deepStrictEqual({ ...page.glance() }, { verdict: 'ok', notes: 0 }, 'control: the page starts confirmed');
  assert.strictEqual(page.state().briefing, 'confirmed');
  return page;
}
const quiet = (page, why) => {
  assert.deepStrictEqual({ ...page.glance() }, { verdict: 'ok', notes: 0 }, why);
  assert.deepStrictEqual(page.warnings, [], why);
  assert.strictEqual(page.state().briefing, 'confirmed', why);
};
// Until the new answers are in, what was drawn stays.
const quietly = (page, why) => {
  assert.strictEqual(page.state().briefing, 'confirmed', why);
  assert.ok(page.problem() === null, why);
};
const answerPulse = async (page) => {
  page.of(PULSE).filter((call) => call.open).forEach((call) => call.ok(pulse()));
  await flush();
};
const checking = (page, why) => {
  assert.deepStrictEqual({ ...page.glance() }, { verdict: 'checking', notes: 0 }, why);
  const { severity, headline } = page.home.status();
  assert.deepStrictEqual([severity, headline], ['neutral', 'checking…'], why);
};
const said = (page, notes, why) => assert.deepStrictEqual({ ...page.glance() }, { verdict: 'unavailable', notes }, why);

const cases = {
  async 'a short drop changes nothing, even while the next status report is still to come'() {
    const page = await settled();
    await page.stream(false);
    quiet(page, 'at the loss');
    await page.pass(3000);
    await page.stream(true);
    quiet(page, 'at the return');
    page.last(PULSE).ok(pulse());
    page.last(BRIEFING).ok(briefing('confirmed'));
    await flush();
    quiet(page, 'pulse has answered and the supervisor has not reported');
    await page.pass(5000);
    quiet(page, 'still waiting for the report');
    await page.send('supervisor', status());
    await page.pass(20000);
    quiet(page, 'confirmed again');
  },
  async 'the supervisor report keeps its own 30 seconds through a drop'() {
    const page = await settled();
    await page.pass(20000);
    await page.stream(false);
    await page.pass(2000);
    await page.stream(true);
    page.last(PULSE).ok(pulse());
    await page.pass(7000);
    quiet(page, 'its report is 29 s old');
    await page.pass(2000);
    said(page, 1, 'its report is 31 s old, whatever else has answered');
    await page.send('supervisor', status());
    page.last(PULSE).open && page.last(PULSE).ok(pulse());
    await flush();
    quiet(page, 'the next report settles it');
  },
  async 'health runs out during a long drop, and only a confirmed answer takes that back'() {
    const page = await settled();
    await page.stream(false);
    await page.pass(29000);
    quiet(page, 'inside its time');
    await page.pass(2000);
    said(page, 2, 'service and queued work status');
    await page.stream(true);
    said(page, 2, 'coming back confirms nothing yet');
    await page.lose(PULSE);
    said(page, 2, 'a later dropped read does not hide it');
    await page.stream(false);
    said(page, 2, 'nor does another drop');
    await page.stream(true);
    page.last(PULSE).ok(pulse());
    await flush();
    said(page, 1, 'pulse is confirmed, queued work is not');
    await page.send('supervisor', status());
    page.last(PULSE).open && page.last(PULSE).ok(pulse());
    await flush();
    quiet(page, 'both are');
  },
  async 'a long drop never asks the reader to do anything about what they are reading'() {
    const page = await settled();
    page.home.refreshBriefing();
    await flush();
    await page.lose(BRIEFING, (call) => call.drop());
    await page.stream(false);
    await page.pass(20 * 60 * 1000);
    assert.deepStrictEqual(page.warnings, [], 'the account says nothing of the link');
    assert.strictEqual(page.state().briefing, 'confirmed');
    await page.stream(true);
    await page.passAnswering(20000, BRIEFING, (call) => call.status(503));
    assert.deepStrictEqual(page.warnings, [], 'the drop itself used none of its time');
    await page.passAnswering(12000, BRIEFING, (call) => call.status(503));
    assert.strictEqual(page.warnings.length, 1, 'a journal that is there and still has no answer is said');
    assert.strictEqual(page.state().briefing, 'confirmed');
    page.home.refreshBriefing();
    await flush();
    page.last(BRIEFING).ok(briefing('confirmed'));
    await flush();
    assert.deepStrictEqual(page.warnings, []);
  },
  async 'a link that keeps coming and going does not renew health'() {
    const page = await settled();
    for (let spent = 0; spent < 32000; spent += 8000) {
      await page.stream(false); await page.pass(4000);
      await page.stream(true); await page.pass(4000);
    }
    said(page, 2, 'no answer in 32 s');
  },
  async 'time the page is hidden ages health and nothing else'() {
    const page = await settled();
    page.home.refreshBriefing();
    await flush();
    await page.lose(BRIEFING);
    await page.show(false);
    await page.pass(3 * 3600 * 1000);
    await page.show(true);
    checking(page, 'a three hour old report is not current');
    assert.deepStrictEqual(page.warnings, [], 'the account waited');
    await page.passAnswering(4000, BRIEFING, (call) => call.ok(briefing('confirmed')));
    await page.pass(60000);
    assert.deepStrictEqual(page.warnings, []);

    const brief = await settled();
    await brief.stream(false);
    await brief.show(false);
    await brief.pass(10000);
    await brief.show(true);
    quiet(brief, 'a short absence says nothing');
  },
  async 'coming back checks before anything is said of the journal'() {
    const ways = {
      'the page was hidden': [(page) => page.show(false), (page) => page.show(true)],
      'the PIN was needed': [(page) => page.lock(), (page) => page.unlock()],
      'its app went off screen': [
        (page) => { page.window.solDashboardHost = { onScreen: false, sending: () => 0 }; return page.tell('sol-host-state'); },
        (page) => { page.window.solDashboardHost = { onScreen: true, sending: () => 0 }; return page.tell('sol-host-state'); }],
    };
    for (const [way, [leave, back]] of Object.entries(ways)) {
      const page = await settled();
      const badges = [];
      page.window.solShellChrome = { setHomeBadgeDelta: (badge) => badges.push(badge) };
      await leave(page);
      await page.pass(40000);
      await back(page);
      checking(page, `${way}: nothing has answered`);
      await page.send('supervisor', status());
      checking(page, `${way}: pulse is still the one from before`);
      assert.deepStrictEqual(badges.filter((badge) => badge.uncertain), [], `${way}: nothing on the dock either`);
      await answerPulse(page);
      quiet(page, `${way}: both have answered`);
      await page.pass(12000);
      quiet(page, `${way}: and it is over`);
    }
  },
  async 'a page an app had ready is checked when it is first shown'() {
    // Its reads go out, and the stream waits until it is shown.
    const page = makeHome({ offScreen: true });
    page.home.refreshVitals();
    await flush();
    page.last(PULSE).ok(pulse());
    await flush();
    page.home.refreshBriefing();
    await flush();
    page.last(BRIEFING).ok(briefing('confirmed'));
    await page.send('supervisor', status());
    quiet(page, 'control: it has its first answers');
    await page.pass(5 * 60 * 1000);
    page.window.solDashboardHost = { onScreen: true, sending: () => 0 };
    await page.tell('sol-host-state');
    checking(page, 'five minutes old');
    await page.stream(true);
    await page.send('supervisor', status());
    await answerPulse(page);
    quiet(page, 'answered');
  },
  async 'checking ends after ten seconds of looking, and the warning then stays until it is answered'() {
    const page = await settled();
    await page.show(false);
    await page.pass(40000);
    await page.show(true);
    await page.pass(9500);
    checking(page, 'inside its time');
    await page.pass(1000);
    said(page, 2, 'ten seconds without an answer');
    await page.show(false);
    await page.pass(60000);
    await page.show(true);
    said(page, 2, 'looking in again does not take it back');
    await answerPulse(page);
    said(page, 1, 'pulse has answered, queued work has not');
    await page.send('supervisor', status());
    await answerPulse(page);
    quiet(page, 'both have');

    const looks = await settled();
    await looks.show(false);
    await looks.pass(40000);
    for (const seconds of [4, 8]) {
      await looks.show(true);
      await looks.pass(4000);
      checking(looks, `${seconds} s in all`);
      await looks.show(false);
      await looks.pass(5000);
    }
    await looks.show(true);
    await looks.pass(2500);
    said(looks, 2, 'short looks add up');
  },
  async 'a warning that was showing stays until everything has answered'() {
    const page = await settled();
    await page.passAnswering(31000, PULSE, (call) => call.ok(pulse()));
    said(page, 1, 'queued work');
    await page.show(false);
    await page.pass(60000);
    await page.show(true);
    said(page, 2, 'pulse is from before too');
    await page.send('supervisor', status());
    said(page, 1, 'so queued work alone does not make it ready');
    await answerPulse(page);
    quiet(page, 'both have answered');
  },
  async 'a problem that was showing stays while it is checked'() {
    const page = await settled();
    const badges = [];
    page.window.solShellChrome = { setHomeBadgeDelta: (badge) => badges.push(badge) };
    await page.send('supervisor', status({ crashed: [{ name: 'convey', phase: 'stopped' }] }));
    assert.strictEqual(page.glance().verdict, 'attention', 'control');
    const { headline } = page.home.status();
    const issues = Array.from(page.home.issues());
    const before = { ...badges.at(-1) };
    await page.show(false);
    await page.pass(40000);
    await page.show(true);
    assert.strictEqual(page.glance().verdict, 'attention');
    assert.strictEqual(page.home.status().headline, headline);
    assert.deepStrictEqual(Array.from(page.home.issues()), issues, 'in the same words');
    assert.deepStrictEqual({ ...badges.at(-1) }, before, 'and on the dock');
    await page.send('supervisor', status());
    await answerPulse(page);
    quiet(page, 'it is over');
  },
  async 'a problem that was only the last known stays that when the link comes back'() {
    const page = await settled();
    await page.send('supervisor', status({ crashed: [{ name: 'convey', phase: 'stopped' }] }));
    const [current] = page.home.issues();
    await page.stream(false);
    await page.link(false);
    await page.pass(2 * 60 * 60 * 1000);
    const [known] = page.home.issues();
    assert.notStrictEqual(known, current, 'control: it is said as the last known');
    const badges = [];
    page.window.solShellChrome = { setHomeBadgeDelta: (badge) => badges.push(badge) };
    await page.link(true);
    await page.stream(true);
    checking(page, 'nothing has answered');
    assert.deepStrictEqual(Array.from(page.home.issues()), [known]);
    assert.deepStrictEqual(badges.filter((badge) => badge.count || badge.issues || badge.uncertain), [], 'nor on the dock');
    await page.send('supervisor', status({ crashed: [{ name: 'convey', phase: 'stopped' }] }));
    await answerPulse(page);
    assert.strictEqual(page.glance().verdict, 'attention', 'until it is reported again');
  },
  async 'a link that comes back just in time is checked too'() {
    const page = await settled();
    await page.stream(false);
    await page.link(false);
    await page.pass(26000);
    await page.link(true);
    await page.stream(true);
    await answerPulse(page);
    await page.pass(5000);
    checking(page, 'the last report ran out a moment later');
    await page.send('supervisor', status());
    await answerPulse(page);
    quiet(page, 'answered');
  },
  async 'a report that stops while someone is looking is said at once'() {
    const page = await settled();
    await page.show(false);
    await page.show(true);
    await page.send('supervisor', status());
    await answerPulse(page);
    await page.passAnswering(29000, PULSE, (call) => call.ok(pulse()));
    quiet(page, 'inside its time');
    await page.passAnswering(2000, PULSE, (call) => call.ok(pulse()));
    said(page, 1, 'queued work');
  },
  async 'a lost link is one line, and what it hid is only said once the journal answers'() {
    const lost = async () => {
      const page = await settled();
      const heard = page.window.Date.now();
      await page.stream(false);
      await page.link(false);
      await page.pass(29000);
      quiet(page, 'inside its time');
      const badges = [];
      page.window.solShellChrome = { setHomeBadgeDelta: (badge) => badges.push(badge) };
      await page.pass(2000);
      unreachable(page, heard, 'one line');
      assert.strictEqual(badges.at(-1).uncertain, true, 'the dock says so too');
      return { page, heard };
    };
    const unreachable = (page, heard, why) => {
      assert.deepStrictEqual({ ...page.glance() }, { verdict: 'unreachable', notes: 0 }, why);
      const { headline, last_reached: at } = page.home.status();
      assert.deepStrictEqual([headline, at], ["can't reach your journal right now.", `time ${heard}`], why);
    };
    const { page, heard } = await lost();
    await page.show(false);
    await page.pass(60000);
    await page.show(true);
    unreachable(page, heard, 'nothing answered meanwhile');
    await page.link(true);
    await page.stream(true);
    checking(page, 'the journal is there and has said nothing yet');
    await answerPulse(page);
    checking(page, 'queued work is still to come');
    await page.send('supervisor', status());
    await answerPulse(page);
    quiet(page, 'both have answered');

    const { page: silent } = await lost();
    await silent.link(true);
    await silent.stream(true);
    await answerPulse(silent);
    await silent.pass(10500);
    said(silent, 1, 'the journal answers, and queued work is really unknown');
  },
  async 'an answer that never comes is said after 30 s in all, however the time is broken up'() {
    const good = {
      [BRIEFING]: briefing('confirmed'),
      '/app/home/api/first-minutes': { window_open: true, setup: {} },
      '/app/agents/api/state': { connections: [] },
      '/api/notifications': { protocol_version: 1, unread_total: 4 },
    };
    const breaks = {
      'the page is put away': async (page) => { await page.show(false); await page.pass(20000); await page.show(true); },
      'the page is put away for a moment': async (page) => { await page.show(false); await page.show(true); },
      'the stream drops': async (page) => { await page.stream(false); await page.pass(20000); await page.stream(true); },
      'the stream drops for a moment': async (page) => { await page.stream(false); await page.stream(true); },
    };
    const wrong = [];
    for (const [how, away] of Object.entries(breaks)) {
      const page = await settled();
      const open = () => page.calls.filter((call) => call.open && good[call.url]);
      const ask = async () => {
        page.home.refreshBriefing(); page.home.readFirstMinutes(); page.home.readAgents(); page.home.refreshNoticeUnread();
        await flush();
      };
      const answer = async () => { for (let i = 0; i < 3; i += 1) { open().forEach((call) => call.ok(good[call.url])); await flush(); } };
      const unanswered = async (ms) => {
        for (let spent = 0; spent < ms; spent += 250) { open().forEach((call) => call.status(503)); await page.pass(250); }
      };
      const now = () => ({ briefing: page.warnings.length, firstMinutes: JSON.stringify(page.state().firstMinutes),
        agents: JSON.stringify(page.state().agents), notices: page.state().noticesStale });
      await answer(); await ask(); await answer();
      const confirmed = now();
      const changed = () => Object.keys(confirmed).filter((name) => now()[name] !== confirmed[name]);
      await ask();
      await unanswered(5000);
      for (const seconds of [15, 25]) {
        await away(page);
        await unanswered(10000);
        if (changed().length) wrong.push(`${how}: ${changed()} said by ${seconds} s`);
      }
      await away(page);
      await unanswered(10000);
      if (changed().length !== 4) wrong.push(`${how}: only ${changed()} said by 35 s`);
    }
    assert.deepStrictEqual(wrong, []);
  },
  async 'a read asked before the page was put away is not late for the time away'() {
    const page = await settled();
    page.home.refreshBriefing();
    await flush();
    await page.show(false);
    await page.pass(28000);
    await page.show(true);
    await page.passAnswering(5000, BRIEFING, (call) => call.drop());
    assert.deepStrictEqual(page.warnings, [], 'the page had 5 s to get it, not 33');
    await page.passAnswering(20000, BRIEFING, (call) => call.status(503));
    assert.deepStrictEqual(page.warnings, [], 'nor 53');
    await page.passAnswering(10000, BRIEFING, (call) => call.status(503));
    assert.strictEqual(page.warnings.length, 1, 'its own 30 s are up');
  },
  async 'a return reads once what the stream could not tell meanwhile, and nothing is read before it'() {
    const NOTICES = '/api/notifications';
    const good = { [PULSE]: pulse(), [BRIEFING]: briefing('confirmed'), [NOTICES]: { protocol_version: 1, unread_total: 4 },
      '/app/home/api/first-minutes': { window_open: true, setup: {} }, '/api/system/status': { security: { state: 'ok', flags: [] } } };
    const answer = async (page) => {
      for (let i = 0; i < 4; i += 1) { page.calls.filter((call) => call.open && good[call.url]).forEach((call) => call.ok(good[call.url])); await flush(); }
    };
    const missed = async (page) => {
      await page.send('cortex', { event: 'finish', name: 'morning_briefing' });
      await page.send('cortex', { event: 'finish', name: 'pulse' });
      await page.send('notifications', { event: 'changed' });
    };
    // What takes the page out of use, and what ends that. The last says how
    // often pulse is read: with the stream down it is read at the return and,
    // for what came between, at the connect.
    const ways = {
      'an ordinary return': [(page) => page.show(false), (page) => page.show(true), 1],
      'a lock': [(page) => page.lock(), (page) => page.unlock(), 1],
      'a lock the stream dropped behind': [
        async (page) => { await page.lock(); await page.stream(false); await page.stream(true); }, (page) => page.unlock(), 1],
      'a lock over before the stream is back': [
        async (page) => { await page.lock(); await page.stream(false); }, async (page) => { await page.unlock(); await page.stream(true); }, 2],
      'a lost link': [
        async (page) => { await page.stream(false); await page.link(false); }, async (page) => { await page.link(true); await page.stream(true); }, 2],
      'a stream that opens before the return is told': [
        async (page) => { await page.show(false); await page.stream(false); },
        async (page) => {
          let told;
          page.window.appEvents.verify = () => new Promise((resolve) => { told = resolve; });
          await page.show(true); await page.stream(true); await answer(page); told(true); await flush();
        }, 1],
      'a page restored by the browser': [
        (page) => { page.home.onFirstPage(); return page.show(false); }, async (page) => { const shown = page.show(true); await page.tell('pageshow'); await shown; }, 1],
      'put away before the stream first opened': [
        (page) => page.show(false), async (page) => { await page.show(true); await page.stream(true); }, 2, true],
    };
    for (const [way, [away, back, pulses, unopened]] of Object.entries(ways)) {
      const page = unopened ? makeHome() : await settled();
      if (unopened) { page.home.refreshVitals(); page.home.refreshBriefing(); page.home.refreshNoticeUnread(); await flush(); }
      await answer(page);
      assert.strictEqual(page.state().briefing, 'confirmed', `control: ${way}`);
      let from = page.calls.length;
      const reads = () => [BRIEFING, NOTICES, PULSE].map((url) => page.calls.slice(from).filter((call) => call.url === url).length);
      await away(page);
      await missed(page);
      await page.pass(5000);
      assert.deepStrictEqual(reads(), [0, 0, 0], `${way}: nothing before the return`);
      from = page.calls.length;
      await back(page);
      quietly(page, way);
      good[PULSE] = pulse({ narrative_content: `written during ${way}` });
      await answer(page);
      await page.pass(5000);
      assert.ok(page.story.innerHTML.includes(`written during ${way}`), `${way}: and the story is drawn again`);
      assert.deepStrictEqual(reads(), [1, 1, pulses], `${way}: once each`);
      // In use again, the stream is heard as before.
      from = page.calls.length;
      await missed(page);
      assert.deepStrictEqual(reads(), [1, 1, 1], `${way}: and then each event`);
    }

    // A read that was lost just before a lock is not asked again behind it.
    const page = await settled();
    await answer(page);
    page.home.refreshNoticeUnread(); await flush();
    await page.lose(NOTICES);
    await page.lock();
    const before = page.of(NOTICES).length;
    await page.pass(10000);
    assert.strictEqual(page.of(NOTICES).length, before, 'behind the lock');
    await page.unlock();
    assert.strictEqual(page.of(NOTICES).length, before + 1, 'after it');
  },
  async 'the first downloads are followed every 15 s, only while the page is in use'() {
    const MINUTES = '/app/home/api/first-minutes';
    const loading = { window_open: true, setup: { downloads: { thinking: { state: 'downloading', bytes_done: 1, bytes_total: 10 } } } };
    const following = async () => {
      const page = makeHome({ polls: true });
      await page.stream(true);
      page.home.readFirstMinutes();
      await page.passAnswering(1000, MINUTES, (call) => call.ok(loading));
      return page;
    };
    const during = async (page, ms, said = loading) => {
      const before = page.of(MINUTES).length;
      await page.passAnswering(ms, MINUTES, (call) => call.ok(said));
      return page.of(MINUTES).length - before;
    };
    const ways = {
      hidden: [(page) => page.show(false), (page) => page.show(true)],
      locked: [(page) => page.lock(), (page) => page.unlock()],
      offline: [(page) => page.link(false), (page) => page.link(true)],
    };
    for (const [way, [away, back]] of Object.entries(ways)) {
      const page = await following();
      assert.strictEqual(await during(page, 30000), 2, `control: ${way}`);
      await away(page);
      assert.strictEqual(await during(page, 90000), 0, way);
      const before = page.of(MINUTES).length;
      await back(page);
      await during(page, 1000);
      assert.strictEqual(page.of(MINUTES).length, before + 1, `${way}: once at the return`);
      assert.strictEqual(await during(page, 30000), 2, `${way}: and then as before`);
    }
    let page = await following();
    page.window.SolViews.dispose();
    assert.strictEqual(await during(page, 90000), 0, 'after the view has gone');
    page = await following();
    assert.strictEqual(await during(page, 15000, { window_open: true, setup: {} }), 1);
    assert.strictEqual(await during(page, 30000), 0, 'with nothing left to follow');
  },
  async 'one lost pulse read is asked again without a word'() {
    for (const lose of [(call) => call.status(503), (call) => call.drop()]) {
      const page = await settled();
      page.home.refreshVitals();
      await flush();
      await page.lose(PULSE, lose);
      quiet(page, 'lost');
      const before = page.of(PULSE).length;
      await page.passAnswering(3000, PULSE, (call) => call.ok(pulse()));
      quiet(page, 'answered');
      assert.strictEqual(page.of(PULSE).length, before + 1, 'control: it was asked again');
      await page.send('supervisor', status());
      await page.pass(20000);
      quiet(page, 'and nothing was left to run out');
    }
  },
  async 'a pulse that keeps failing on a live stream is said, after a few asks'() {
    const page = await settled();
    page.home.refreshVitals();
    const before = page.of(PULSE).length;
    const live = async (ms) => {
      for (let i = 0; i < ms; i += 5000) { await page.send('supervisor', status()); await page.passAnswering(5000, PULSE, (call) => call.status(503)); }
    };
    await live(25000);
    quiet(page, 'inside its time');
    await live(10000);
    said(page, 1, 'service status is not confirmed');
    const asked = page.of(PULSE).length - before;
    assert.ok(asked <= 18, `asked ${asked} times, retries included`);
    await live(60000);
    said(page, 1, 'and stays said');
    assert.ok(page.of(PULSE).length - before <= asked + 3, 'nothing keeps asking once it is said');
  },
  async 'a pulse left without an answer is said when its bound passes'() {
    const page = await settled();
    page.home.refreshVitals();
    for (let i = 0; i < 7; i += 1) { await page.send('supervisor', status()); await page.pass(5000); }
    said(page, 1, 'its time ran from when it was asked');
  },
  async 'a bad answer is said at once'() {
    const bad = {
      'a 500': (call) => call.status(500),
      'a 200 that is not JSON': (call) => call.text('{not json'),
      'a 200 without what pulse must carry': (call) => call.ok({ health_glance: {} }),
      'a refusal': (call) => call.status(403),
      'lost browser access': (call) => call.status(409, { reason_code: 'local_access_closed' }),
    };
    for (const [name, answer] of Object.entries(bad)) {
      const page = await settled();
      page.home.refreshVitals();
      await flush();
      answer(page.last(PULSE));
      await flush();
      said(page, 1, name);
    }
  },
  async 'a mistake in the page itself never passes for a lost link'() {
    const page = await settled();
    let broken = true;
    page.window.solShellChrome = { setHomeBadgeDelta() { if (broken) { broken = false; throw new TypeError('not a function'); } } };
    page.home.refreshVitals();
    await flush();
    page.last(PULSE).ok(pulse());
    await flush();
    assert.strictEqual(broken, false, 'control: it threw');
    said(page, 1, 'a TypeError from drawing');
  },
  async 'a real fault shows while other answers are late'() {
    const page = await settled();
    page.home.refreshVitals();
    await flush();
    await page.lose(PULSE);
    await page.send('supervisor', status({ crashed: [{ name: 'convey', phase: 'stopped' }] }));
    assert.strictEqual(page.glance().verdict, 'attention');
    assert.strictEqual(page.home.issues().length, 1);
    await page.send('supervisor', { event: 'status-error' });
    assert.strictEqual(page.glance().notes, 1, 'nor is an unreadable supervisor kept');
  },
  async 'pulse and the briefing are lost and kept apart'() {
    const page = await settled();
    page.home.refreshBriefing();
    await flush();
    await page.lose(BRIEFING);
    quiet(page, 'the account stays');
    page.home.refreshVitals();
    await flush();
    page.last(PULSE).ok(pulse());
    await flush();
    await page.passAnswering(4000, BRIEFING, (call) => call.ok(briefing('confirmed')));
    await page.pass(20000);
    assert.deepStrictEqual(page.warnings, [], 'its own answer settled it');
  },
  async 'an account that cannot be read again is kept, and says so'() {
    for (const answer of [(call) => call.status(500), (call) => call.text('{not json')]) {
      const page = await settled();
      page.home.refreshBriefing();
      await flush();
      answer(page.last(BRIEFING));
      await flush();
      assert.strictEqual(page.warnings.length, 1);
      assert.ok(page.panel.innerHTML.includes('confirmed'));
      page.home.refreshBriefing();
      await flush();
      page.last(BRIEFING).ok(briefing('confirmed'));
      await flush();
      assert.deepStrictEqual(page.warnings, [], 'the same account again takes the warning away');
    }
  },
  async 'with no account to keep, the error and its retry are shown'() {
    const page = makeHome();
    await page.stream(true);
    page.home.refreshBriefing();
    await flush();
    page.last(BRIEFING).status(500);
    await flush();
    assert.ok(page.panel.innerHTML.includes('data-phase="error"'));
  },
  async 'replies out of order leave the newest'() {
    const ask = async (page) => { page.home.refreshBriefing(); page.home.refreshBriefing(); await flush(); return page.of(BRIEFING).slice(-2); };
    let page = await settled();
    let [older, newer] = await ask(page);
    newer.ok(briefing('newer')); await flush();
    older.ok(briefing('older')); await flush();
    assert.strictEqual(page.state().briefing, 'newer', 'a late older answer');

    page = await settled();
    [older, newer] = await ask(page);
    newer.ok(briefing('newer')); await flush();
    older.status(500); await flush();
    assert.strictEqual(page.state().briefing, 'newer');
    assert.deepStrictEqual(page.warnings, [], 'a late older failure');

    // The newer read found nothing, so an older answer is still the best there is.
    page = await settled();
    [older] = await ask(page);
    for (const wait of [1000, 3000, 0]) { page.last(BRIEFING).status(503); await page.pass(wait); }
    assert.strictEqual(page.problem(), null);
    older.ok(briefing('older but good')); await flush();
    assert.strictEqual(page.state().briefing, 'older but good');
  },
  async 'a failure said after a kept account is asked again from there'() {
    const page = await settled();
    page.home.refreshBriefing(); await flush();
    page.last(BRIEFING).status(500); await flush();
    for (const again of ['the first press', 'a second press after another failure']) {
      assert.strictEqual(page.problem(), 'notice', again);
      assert.strictEqual(page.warnings.length, 1, again);
      assert.strictEqual(page.state().briefing, 'confirmed', again);
      const asked = page.of(BRIEFING).length;
      page.tryAgain(); await flush();
      assert.strictEqual(page.of(BRIEFING).length, asked + 1, again);
      if (again === 'the first press') { page.last(BRIEFING).status(500); await flush(); }
    }
    page.last(BRIEFING).ok(briefing('newer')); await flush();
    assert.strictEqual(page.problem(), null);
    assert.strictEqual(page.state().briefing, 'newer');
  },
  async 'try again pressed from the keyboard leaves focus on the day'() {
    const page = await settled();
    page.home.refreshBriefing(); await flush();
    page.last(BRIEFING).status(500); await flush();
    assert.strictEqual(page.focused(), null, 'control: a failure takes no focus');
    page.focusOn('try again');
    page.tryAgain(); await flush();
    page.last(BRIEFING).status(500); await flush();
    assert.strictEqual(page.focused(), 'tab', 'when it fails again');
    assert.strictEqual(page.focusedHow()?.preventScroll, true, 'and the page is not moved to it');
    page.focusOn('try again');
    page.tryAgain(); await flush();
    page.last(BRIEFING).ok(briefing('confirmed')); await flush();
    assert.strictEqual(page.problem(), null);
    assert.strictEqual(page.focused(), 'tab', 'and when it is gone');
  },
  async 'focus anywhere in the notice for yesterday goes to the day, and no other focus moves'() {
    for (const [on, after] of [['details', 'tab'], ['elsewhere', 'elsewhere']]) {
      for (const again of ['fails', 'answers']) {
        const page = await settled();
        page.home.refreshBriefing(); await flush();
        page.last(BRIEFING).status(500); await flush();
        page.focusOn(on);
        page.home.refreshBriefing(); await flush();
        if (again === 'fails') page.last(BRIEFING).status(500); else page.last(BRIEFING).ok(briefing('confirmed'));
        await flush();
        assert.strictEqual(page.problem(), again === 'fails' ? 'notice' : null);
        assert.strictEqual(page.focused(), after, `${on}, ${again}`);
      }
    }
  },
  async 'focus in the status notice does not go to a day'() {
    const page = await settled();
    page.showStatusCard();
    page.home.refreshVitals(); await flush();
    page.last(PULSE).status(500); await flush();
    assert.strictEqual(page.statusNotice(), true, 'control: it is said');
    page.focusOn('details');
    page.home.refreshVitals(); await flush();
    page.last(PULSE).ok(pulse()); await flush();
    assert.strictEqual(page.statusNotice(), false, 'control: and gone');
    assert.strictEqual(page.focused(), null);
  },
  async 'a failure from before the page was painted does not hide one that lasts'() {
    const page = makeHome();
    await page.stream(true);
    await page.send('supervisor', status());
    page.home.refreshBriefing(); await flush();
    page.last(BRIEFING).status(500); await flush();
    page.last(PULSE).ok(pulse({ briefing_exists: true, briefing_phase: 'ready', briefing_meta: {}, briefing_analysis_day: '20261221',
      briefing_sections: { yesterday: 'as pulse has it' } })); await flush();
    assert.strictEqual(page.state().briefing, 'as pulse has it', 'control: the page is painted');
    assert.strictEqual(page.problem(), null, 'control: and says nothing yet');
    let spent = 0;
    for (; spent < 40000 && !page.problem(); spent += 5000) { await page.send('supervisor', status()); await page.passAnswering(5000, BRIEFING, (call) => call.status(503)); }
    assert.strictEqual(page.problem(), 'notice', 'it lasted');
    assert(spent >= 25000, `said after ${spent} ms`);
  },
  async 'two presses in a row still leave a failure that lasts to be said'() {
    for (const first of ['the older answers', 'the newer is lost']) {
      const page = await settled();
      page.home.refreshBriefing(); await flush();
      page.last(BRIEFING).status(500); await flush();
      page.tryAgain(); page.tryAgain(); await flush();
      const [older, newer] = page.of(BRIEFING).slice(-2);
      // A 503 is asked twice more before the page hears of it.
      const lost = (ms) => page.passAnswering(ms, BRIEFING, (call) => { if (call !== older) call.status(503); });
      if (first === 'the newer is lost') { await lost(5000); assert.strictEqual(newer.open, false); }
      older.ok(briefing('confirmed')); await flush();
      assert.strictEqual(page.problem(), null, `${first} first: the good answer clears it`);
      const alive = async (ms) => { for (let t = 0; t < ms; t += 5000) { await page.send('supervisor', status()); await lost(5000); } };
      await alive(25000);
      assert.strictEqual(page.problem(), null, `${first} first: not yet 30 s`);
      await alive(15000);
      assert.strictEqual(page.problem(), 'notice', `${first} first: it lasted`);
      assert.strictEqual(page.warnings.length, 1);
      page.tryAgain(); await flush();
      page.last(BRIEFING).ok(briefing('newer')); await flush();
      assert.strictEqual(page.problem(), null, `${first} first: and it clears`);
    }
  },
  async 'a late older answer takes back no failure that is showing'() {
    const empty = { exists: false, phase: 'ready', sections: {}, meta: {}, analysis_day: '20261221' };
    for (const [side, had] of [['an account', briefing('confirmed')], ['a confirmed empty side', empty]]) {
      for (const code of [500, 409]) {
        const why = `${side}, ${code}`;
        const page = await settled();
        page.home.refreshBriefing(); await flush();
        page.last(BRIEFING).ok(had); await flush();
        assert.strictEqual(page.problem(), null, `control: ${why}`);
        page.home.refreshBriefing(); page.home.refreshBriefing(); await flush();
        const [older, newer] = page.of(BRIEFING).slice(-2);
        newer.status(code, code === 409 ? { reason_code: 'local_access_closed' } : {}); await flush();
        const shown = page.problem();
        assert.strictEqual(shown, had.exists ? 'notice' : 'error', why);
        older.ok(had); await flush();
        assert.strictEqual(page.problem(), shown, `${why}: the same answer, late`);
        page.home.refreshBriefing(); await flush();
        page.last(BRIEFING).ok(had); await flush();
        assert.strictEqual(page.problem(), null, `${why}: a newer answer settles it`);
      }
      // The same once an unanswered read has run out of time.
      const page = await settled();
      page.home.refreshBriefing(); await flush();
      page.last(BRIEFING).ok(had); await flush();
      page.home.refreshBriefing(); await flush();
      const stuck = page.last(BRIEFING);
      page.home.refreshBriefing(); await flush();
      for (let spent = 0; spent < 36000; spent += 250) {
        page.of(BRIEFING).filter((call) => call.open && call !== stuck).forEach((call) => call.status(503));
        if (spent % 5000 === 0) await page.send('supervisor', status());
        await page.pass(250);
      }
      const shown = page.problem();
      assert.ok(shown, `${side}: it is said`);
      stuck.ok(had); await flush();
      assert.strictEqual(page.problem(), shown, `${side}: and a read from before it does not take it back`);
    }
  },
  async 'a pulse asked before a drop has no say after it'() {
    for (const deaf of [false, true]) {
      const why = deaf ? 'a network that ignores the abort' : 'an aborted read';
      const page = await settled({ deaf });
      page.home.refreshVitals();
      await page.send('cortex', { event: 'finish', name: 'pulse' }); // waits behind that read
      const stuck = page.last(PULSE);
      await page.stream(false);
      await page.stream(true);
      assert.strictEqual(stuck.aborted, true, why);
      assert.notStrictEqual(page.last(PULSE), stuck, `${why}: asked again at once`);
      quiet(page, `${why}: the read it let go is not a failure`);
      page.last(PULSE).ok(pulse({ narrative_content: 'after the drop' }));
      await flush();
      if (deaf) stuck.ok(pulse({ narrative_content: 'before the drop' }));
      await flush();
      page.of(PULSE).filter((call) => call.open && call !== stuck).forEach((call) => call.ok(pulse({ narrative_content: 'after the drop' })));
      await flush();
      assert.strictEqual(page.state().pulse.narrative_content, 'after the drop', why);
      const before = page.of(PULSE).length;
      await page.send('cortex', { event: 'finish', name: 'pulse' });
      assert.strictEqual(page.of(PULSE).length, before + 1, `${why}: the next change is still read`);
    }
  },
  async 'a page that opened into trouble reads again for whichever answer it did not use'() {
    // Pulse failed, then was asked again, and that answer landed in a drop.
    let page = makeHome();
    page.home.refreshVitals(); await flush();
    page.last(PULSE).ok(pulse()); await flush();
    page.last(BRIEFING).ok(briefing('confirmed')); await flush();
    page.home.refreshVitals(); await flush();
    page.last(PULSE).status(500); await flush();
    page.home.refreshVitals(); await flush();
    const late = page.last(PULSE);
    await page.stream(false);
    late.ok(pulse({ narrative_content: 'late' })); await flush();
    assert.strictEqual(page.state().pulse.narrative_content, 'a day', 'control: it was not used');
    let before = page.of(PULSE).length;
    await page.stream(true);
    assert.strictEqual(page.of(PULSE).length, before + 1, 'pulse');

    // The briefing failed and pulse did not.
    page = makeHome();
    page.home.refreshVitals(); await flush();
    page.last(PULSE).ok(pulse()); await flush();
    page.last(BRIEFING).status(500); await flush();
    page.home.refreshVitals(); await flush();
    page.last(PULSE).ok(pulse()); await flush();
    before = page.of(BRIEFING).length;
    await page.stream(true);
    assert.strictEqual(page.of(BRIEFING).length, before + 1, 'briefing');

    // Control: with both used, the first connect reads neither again.
    page = makeHome();
    page.home.refreshVitals(); await flush();
    page.last(PULSE).ok(pulse()); await flush();
    page.last(BRIEFING).ok(briefing('confirmed')); await flush();
    before = page.calls.length;
    await page.stream(true);
    assert.strictEqual(page.calls.slice(before).filter((call) => [PULSE, BRIEFING].includes(call.url)).length, 0);
  },
  async 'the first connect lets a first pulse read finish, and only a real loss drops one'() {
    for (const reported of [false, true]) {
      const page = makeHome();
      if (reported) await page.stream(false); // not connected yet is not a loss
      page.home.refreshVitals(); page.home.refreshBriefing(); await flush();
      const first = page.last(PULSE);
      page.last(BRIEFING).status(500); await flush();
      await page.pass(4000);
      const briefings = page.of(BRIEFING).length;
      await page.stream(true);
      assert.strictEqual(page.of(BRIEFING).length, briefings + 1, 'control: the connect read again for the briefing');
      assert.ok(!first.aborted, 'the first pulse read goes on');
      first.ok(pulse({ narrative_content: 'the first answer' })); await flush();
      assert.strictEqual(page.state().pulse?.narrative_content, 'the first answer', 'and is what the page shows');

      page.of(PULSE).filter((call) => call.open).forEach((call) => call.ok(pulse())); await flush();
      page.home.refreshVitals(); await flush();
      const hung = page.last(PULSE);
      assert.ok(hung.open, 'control: a read is out');
      await page.stream(false);
      await page.stream(true);
      assert.ok(hung.aborted, 'a read from before a real loss is let go');
    }
  },
  async 'getting started, agents and the notice count keep their last answer'() {
    const page = await settled();
    const urls = { firstMinutes: '/app/home/api/first-minutes', agents: '/app/agents/api/state', notices: '/api/notifications' };
    const good = { firstMinutes: { window_open: true, setup: {} }, agents: { connections: [] }, notices: { protocol_version: 1, unread_total: 4 } };
    const read = { firstMinutes: () => page.home.readFirstMinutes(), agents: () => page.home.readAgents(), notices: () => page.home.refreshNoticeUnread() };
    for (const name of Object.keys(urls)) {
      page.of(urls[name]).filter((call) => call.open).forEach((call) => call.ok(good[name]));
      await flush();
      read[name]();
      await flush();
      if (page.last(urls[name]).open) page.last(urls[name]).ok(good[name]);
      await flush();
      const before = JSON.stringify([page.state()[name], page.state().noticesStale]);
      read[name]();
      await flush();
      await page.lose(urls[name]);
      assert.strictEqual(JSON.stringify([page.state()[name], page.state().noticesStale]), before, `${name} is kept`);
      await page.passAnswering(30000, urls[name], (call) => call.status(503));
      assert.notStrictEqual(JSON.stringify([page.state()[name], page.state().noticesStale]), before, `${name} is not kept for ever`);
    }
  },
  async 'a shell with no answer about failures shows every one'() {
    const page = await settled({ outcomes: false });
    page.home.refreshVitals();
    await flush();
    await page.lose(PULSE, (call) => call.drop());
    said(page, 1, 'a dropped read');
    page.home.refreshBriefing();
    await flush();
    await page.lose(BRIEFING, (call) => call.drop());
    assert.strictEqual(page.warnings.length, 1);
  },
  async 'an answer after the view has gone changes nothing'() {
    const page = await settled();
    page.home.refreshBriefing();
    page.home.refreshVitals();
    await flush();
    const before = JSON.stringify(page.state());
    const [late, latePulse] = [page.last(BRIEFING), page.last(PULSE)];
    let watching = 0;
    page.window.ResizeObserver = class { observe() { watching += 1; } unobserve() { watching -= 1; } disconnect() { watching = 0; } };
    const shells = new Set(page.winListeners); // the page's own, which outlive any view
    const place = page.home.holdPlace({ querySelectorAll: () => [] });
    place.check();
    await page.stream(false); // leaves the kept time and the reading place with timers running
    assert.ok(watching === 1 && page.timers.size > 0 && page.winListeners.size > shells.size, 'control: there is something to stop');
    page.window.SolViews.dispose();
    assert.strictEqual(watching, 0, 'the observer');
    assert.deepStrictEqual([...page.winListeners].filter((fn) => !shells.has(fn)), [], 'the listeners');
    late.ok(briefing('late'));
    latePulse.ok(pulse({ narrative_content: 'late' }));
    await page.pass(60000);
    assert.strictEqual(JSON.stringify(page.state()), before);
    assert.deepStrictEqual(page.warnings, []);
    assert.strictEqual(page.timers.size, 0, 'the timers');
  },
};

// The reader's place, with a page whose positions this file sets.
function placed({ y = 500, arrival = null, observes = true } = {}) {
  const { window, home } = makeHome();
  const on = {};
  const timers = [];
  let resized = null;
  let elements = [];
  // A browser reports a scroll after the script that made it, not during.
  let scrolled = false;
  let tall = 5000;
  const page = { get scrollHeight() { return tall; } };
  const act = (run) => { run(); if (scrolled) { scrolled = false; (on.scroll || []).forEach((fn) => fn()); } };
  const make = (text, top, { height = 20, tagName = 'P' } = {}) => ({
    tagName, textContent: text, isConnected: true, height, at: top + window.scrollY, list: null,
    closest() { return this.list; },
    getBoundingClientRect() { const t = this.at - window.scrollY; return { top: t, bottom: t + this.height, height: this.height }; },
    getClientRects() { return this.height ? [1] : []; },
  });
  Object.assign(window, { scrollX: 0, scrollY: y, innerHeight: 800, solRouter: { arrival: () => arrival },
    scrollTo({ top }) { window.scrollY = Math.min(Math.round(top), tall - window.innerHeight); scrolled = true; },
    ResizeObserver: class { constructor(fn) { resized = fn; } observe() {} unobserve() {} disconnect() {} } });
  window.document.scrollingElement = page;
  const ctx = {
    on(_, type, fn) { (on[type] = on[type] || []).push(fn); },
    setTimeout(fn, ms) { timers.push({ fn, ms }); return timers.length; },
    clearTimeout(id) { if (id) timers[id - 1] = null; },
    ...(observes ? { observe: (observer) => observer } : {}),
  };
  // The row two cards make, side by side or one under the other.
  let row = null;
  const box = (at, height) => ({ top: at - window.scrollY, bottom: at - window.scrollY + height, height });
  const makeRow = (top, stacked, lines) => ({
    isConnected: true, stacked, at: top + window.scrollY, contains: (el) => lines.includes(el),
    get children() { return [0, this.stacked ? 416 : 0].map((down) => ({ getBoundingClientRect: () => box(this.at + down, 400) })); },
    getBoundingClientRect() { return box(this.at, this.stacked ? 816 : 400); }, getClientRects: () => [1],
  });
  // A list that shows only its first few, one row each. Drawing it again makes
  // a new list and new rows, as a live refresh does.
  let lists = [];
  const ROW_TALL = 92;
  const drawList = (key, top, names, shows = names.length) => {
    lists.filter((one) => one.key === key).forEach((one) => { one.isConnected = false; one.rows.forEach((name) => { name.isConnected = false; }); });
    const list = { key, isConnected: true, at: top + window.scrollY, getAttribute: () => key, getClientRects: () => [1],
      getBoundingClientRect() { return box(this.at, this.rows.length * ROW_TALL); } };
    list.rows = names.slice(0, shows).map((name, n) => Object.assign(make(name, top + n * ROW_TALL, { height: ROW_TALL, tagName: 'A' }), { list }));
    lists = [...lists.filter((one) => one.key !== key), list];
    return list;
  };
  const root = {
    querySelectorAll: (selector) => (selector.startsWith('[data-') ? lists : [...elements, ...lists.flatMap((list) => list.rows)]),
    querySelector: () => row,
  };
  const place = home.keepPlace(ctx, root);
  return {
    window, make,
    // The page gets this much shorter, and the browser clamps where it was.
    shorten(by) { tall -= by; const end = tall - window.innerHeight; if (window.scrollY > end) { window.scrollY = end; scrolled = true; } },
    set(...next) { elements = next; },
    list: drawList,
    // Takes a list off the page.
    unlist(key) { lists.filter((one) => one.key === key).forEach((one) => { one.isConnected = false; one.rows.forEach((name) => { name.isConnected = false; }); }); lists = lists.filter((one) => one.key !== key); },
    // Draws the row again, as a live refresh does.
    row(top, stacked, ...lines) { if (row) row.isConnected = false; row = top === null ? null : makeRow(top, stacked, lines); return row; },
    fire: (type) => (on[type] || []).forEach((fn) => fn()),
    rest: (ms = 150) => timers.splice(0).forEach((timer) => { if (timer && timer.ms <= ms) timer.fn(); }),
    resize: () => act(resized),
    // The page was drawn again by the view itself, and is now laid out.
    redrawn: () => act(() => { place.check(); resized(); }),
    top: (el) => el.getBoundingClientRect().top,
  };
}

const places = {
  'text that arrives above moves the page with it'() {
    const p = placed();
    const line = p.make('the line being read', 240);
    p.set(line); p.fire('scroll'); p.window.scrollY = 501; p.fire('scroll'); p.rest();
    const before = p.top(line);
    line.at += 120;
    p.resize();
    assert.strictEqual(p.top(line), before);
    line.at += 33;
    p.resize();
    assert.strictEqual(p.top(line), before, 'and again for what settles later');
  },
  'a page moved without a touch is remembered too, before or after it first grows'() {
    for (const first of ['scroll', 'resize']) { // a jump to a passage, or a page already part way down
      const p = placed();
      const line = p.make('the line being read', 240);
      p.set(line);
      if (first === 'scroll') p.fire('scroll'); else p.resize();
      p.rest();
      line.at += 120;
      p.resize();
      assert.strictEqual(p.top(line), 240, first);
    }
  },
  'a page too short for the place it was at is not the reader moving'() {
    for (const first of ['resize', 'scroll']) { // whichever the browser reports first
      const p = placed({ y: 4000 });
      const line = p.make('the line being read', 240);
      p.set(line); p.fire('wheel'); p.rest();
      line.at -= 470;
      p.shorten(470);
      assert.strictEqual(p.window.scrollY, 3730, 'control: the browser clamped it');
      assert.notStrictEqual(p.top(line), 240, 'control: and the line moved');
      if (first === 'scroll') p.fire('scroll'); else p.resize();
      assert.strictEqual(p.top(line), 240, first);
    }
  },
  'a passage drawn again is found by its words, and one below does not stand in'() {
    const p = placed();
    const line = p.make('the line being read', 240);
    const next = p.make('the line after it', 300);
    p.set(line, next); p.fire('wheel'); p.rest();
    line.isConnected = false; next.isConnected = false;
    const again = p.make('the line being read', 340);
    const after = p.make('the line after it', 400);
    p.set(p.make('new words', 200), again, after);
    p.resize();
    assert.strictEqual(p.top(again), 240);
    again.isConnected = false; after.isConnected = false;
    const y = p.window.scrollY;
    p.set(p.make('the line after it', 420));
    p.resize();
    assert.strictEqual(p.window.scrollY, y);
  },
  'while it changes, the nearest one above stands in for it'() {
    for (const redrawn of [false, true]) {
      const p = placed();
      const line = p.make('the line being read', 240);
      let far = p.make('a line further up', 100);
      let near = p.make('the line before it', 200);
      p.set(far, near, line); p.fire('wheel'); p.rest();
      line.isConnected = false;
      if (redrawn) { far.isConnected = false; near.isConnected = false; far = p.make('a line further up', 100); near = p.make('the line before it', 200); }
      far.at += 50; near.at += 120;
      const reworded = p.make('the line, reworded', 360);
      p.set(far, near, reworded);
      p.resize();
      assert.strictEqual(p.top(near), 200, `redrawn: ${redrawn}`);
      assert.strictEqual(p.top(reworded), 240, `redrawn: ${redrawn}`);
    }
  },
  'one level with it, or just under it, does not stand in'() {
    for (const beside of [240, 243]) {
      const p = placed();
      const line = p.make('the line being read', 240);
      const other = p.make('the line beside it', beside);
      p.set(line, other); p.fire('wheel'); p.rest();
      line.isConnected = false;
      other.at += 120;
      p.set(p.make('the line, reworded', 240), other);
      p.resize();
      assert.strictEqual(p.window.scrollY, 500, `at ${beside}`);
    }
  },
  'side by side, a change in either card moves neither, and one above moves both'() {
    for (const changed of [0, 1]) {
      const p = placed();
      const lines = [p.make('a name', 240), p.make('the week', 240)];
      p.set(...lines); p.row(100, false, ...lines); p.fire('wheel'); p.rest();
      for (const by of [62, -20]) { // a name comes, or goes, over the line in that card
        lines[changed].at += by;
        p.row(100, false, ...lines);
        p.resize();
        assert.strictEqual(p.window.scrollY, 500, `card ${changed}, by ${by}`);
      }
      lines.forEach((line) => { line.at += 90; });
      lines[1].isConnected = false; // and the week is reworded in the same step
      const reworded = p.make('the week, reworded', p.top(lines[1]));
      p.set(lines[0], reworded);
      p.row(190, false, lines[0], reworded);
      p.resize();
      assert.strictEqual(p.window.scrollY, 590, 'text that arrives above');
    }
  },
  'one card under the other, each line is held by itself'() {
    const p = placed();
    const name = p.make('a name', -100);
    const week = p.make('the week', 240);
    p.set(name, week); p.row(-200, true, name, week); p.fire('wheel'); p.rest();
    week.at += 62; // a name comes in the card above it
    p.row(-200, true, name, week);
    p.resize();
    assert.strictEqual(p.top(week), 240);
  },
  'when the width puts the cards apart or together, the page is held through it and after it'() {
    for (const stacked of [false, true]) { // how they stood before
      const p = placed();
      const name = p.make('a name', 240);
      const week = p.make('the week', stacked ? 656 : 240);
      p.set(name, week);
      const row = p.row(100, stacked, name, week); p.fire('wheel'); p.rest();
      row.stacked = !stacked;
      row.at += 120; name.at += 120; // the text above takes more lines
      week.at = name.at + (stacked ? 0 : 416);
      p.resize();
      assert.strictEqual(p.window.scrollY, 620);
      name.at += 62;
      p.resize();
      assert.strictEqual(p.window.scrollY, stacked ? 620 : 682, 'then as the cards stand now');
    }
  },
  'a row that goes leaves the page where it is'() {
    const p = placed();
    const lines = [p.make('a name', 240), p.make('the week', 240)];
    p.set(...lines); p.row(100, false, ...lines); p.fire('wheel'); p.rest();
    lines[1].isConnected = false;
    lines[0].at += 62; // one card is left, with a new name in it
    p.set(lines[0]); p.row(null);
    p.resize();
    assert.strictEqual(p.window.scrollY, 500);
    lines[0].at += 30;
    p.resize();
    assert.strictEqual(p.window.scrollY, 530, 'and then its lines are held');
  },
  'with the cards side by side, whichever is read is held, the row or a line above it'() {
    for (const reading of ['line', 'row']) {
      const p = placed();
      const line = p.make('a line of the story', reading === 'line' ? 230 : 40);
      const names = p.make('a name', reading === 'line' ? 420 : 240);
      p.set(line, names); p.row(reading === 'line' ? 400 : 100, false, names); p.fire('wheel'); p.rest();
      names.at += 90; // text arrives between the two
      p.row(p.top(names) - (reading === 'line' ? 20 : 140), false, names);
      p.resize();
      assert.strictEqual(p.window.scrollY, reading === 'line' ? 500 : 590, reading);
    }
  },
  'a row that goes leaves an unchanged line above it to stand in'() {
    const p = placed();
    const line = p.make('a line of the story', 40);
    const names = p.make('a name', 240);
    p.set(line, names); p.row(100, false, names); p.fire('wheel'); p.rest();
    line.at += 120; // text arrives above as the row goes
    p.set(line); p.row(null);
    p.resize();
    assert.strictEqual(p.window.scrollY, 620);
  },
  'words that grow or shrink leave the page where it is, with only others below'() {
    for (const by of [180, -30]) {
      const p = placed();
      const line = p.make('the line being read', 240, { height: 40 });
      const next = p.make('the line after it', 300);
      const last = p.make('the line after that', 360);
      p.set(line, next, last); p.fire('wheel'); p.rest();
      line.isConnected = false;
      const reworded = p.make('the line, reworded', 240, { height: 40 + by });
      next.at += by; last.at += by;
      p.set(reworded, next, last);
      p.resize();
      assert.strictEqual(p.window.scrollY, 500, `by ${by}`);
      reworded.at += 60; next.at += 60; last.at += 60; // and the next change above is made up for
      p.resize();
      assert.strictEqual(p.top(reworded), 240, `by ${by}`);
    }
  },
  'a change between two passages is not undone when the first is reworded'() {
    for (const redrawn of [false, true]) { // the second one in place, or drawn again
      const p = placed();
      const line = p.make('the line being read', 240);
      let next = p.make('the line after it', 300);
      p.set(line, next); p.fire('wheel'); p.rest();
      if (redrawn) { next.isConnected = false; next = p.make('the line after it', 300); p.set(line, next); }
      next.at += 300;
      p.resize();
      assert.strictEqual(p.window.scrollY, 500, 'control: nothing above it changed');
      line.isConnected = false;
      const reworded = p.make('the line, reworded', 240);
      p.set(reworded, next);
      p.resize();
      assert.strictEqual(p.window.scrollY, 500, `redrawn: ${redrawn}`);
      reworded.at += 40; next.at += 40;
      p.resize();
      assert.strictEqual(p.top(next), 600, 'and it is held from where it stood');
    }
  },
  'a page rewritten whole is held from what it says now'() {
    const p = placed();
    const line = p.make('the line being read', 240);
    p.set(line); p.fire('wheel'); p.rest();
    line.isConnected = false;
    const rewritten = p.make('a new story', 250);
    p.set(rewritten);
    p.resize();
    assert.strictEqual(p.window.scrollY, 500, 'control: nothing to hold by');
    rewritten.at += 120;
    p.resize();
    assert.strictEqual(p.top(rewritten), 250);
  },
  'a passage reworded is held by its new words, whatever arrives beside it'() {
    for (const [side, beside] of [['above', 200], ['below', 262]]) {
      const p = placed();
      const line = p.make('the line being read', 240);
      const neighbour = p.make('the line beside it', beside);
      p.set(line, neighbour); p.fire('wheel'); p.rest();
      line.isConnected = false;
      const reworded = p.make('the line, reworded', 240);
      p.set(reworded, neighbour);
      p.resize();
      // A paragraph arrives between the two.
      if (side === 'above') reworded.at += 120; else neighbour.at += 120;
      p.resize();
      assert.strictEqual(p.top(reworded), 240, side);
      // The old words come back in its place, and are not put where they once were.
      const back = p.make('the line being read', 340);
      reworded.isConnected = false;
      const y = p.window.scrollY;
      p.set(back, neighbour);
      p.resize();
      assert.strictEqual(p.window.scrollY, y, side);
    }
  },
  'a page too short while a passage changes goes back to it only by one above'() {
    for (const [stands, beside] of [['above', 200], ['below', 300]]) {
      const p = placed({ y: 4000 });
      const before = p.make('a line off the screen', -60);
      const line = p.make('the line being read', 240);
      const neighbour = p.make('the line beside it', beside);
      p.set(before, line, neighbour); p.fire('wheel'); p.rest();
      line.isConnected = false;
      const reworded = p.make('the line, reworded', 240);
      p.set(before, reworded, neighbour);
      p.shorten(500);
      p.resize();
      assert.strictEqual(p.top(before), 240, 'control: the page cannot reach, and another line shows there');
      p.shorten(-500);
      reworded.at += 100; neighbour.at += 100;
      p.resize();
      if (stands === 'above') assert.strictEqual(p.top(reworded), 240);
      else assert.strictEqual(p.window.scrollY, 3700, 'with none above, it stays where the browser left it');
    }
  },
  'a page too short keeps each passage beside the one it is held by'() {
    for (const [stands, beside] of [['above', 200], ['below', 300]]) {
      const p = placed({ y: 4000 });
      const line = p.make('the line being read', 240);
      const neighbour = p.make('the line beside it', beside);
      p.set(line, neighbour); p.fire('wheel'); p.rest();
      if (stands === 'above') line.at += 50; else neighbour.at += 50;
      p.shorten(500);
      p.resize();
      assert.strictEqual(p.window.scrollY, 3700, 'control: the page cannot reach');
      line.isConnected = false;
      const reworded = p.make('the line, reworded', p.top(line));
      p.set(reworded, neighbour);
      p.shorten(-500);
      p.resize();
      if (stands === 'above') assert.strictEqual(p.top(reworded), 240);
      else assert.strictEqual(p.window.scrollY, 3700, 'with none above, it stays where the browser left it');
    }
  },
  'a page held all the way to its top still finds its way back'() {
    const p = placed({ y: 60 });
    const line = p.make('the line being read', 240);
    p.set(line); p.fire('wheel'); p.rest();
    line.at -= 60; // a note above goes
    p.resize();
    assert.strictEqual(p.window.scrollY, 0, 'control: held at the very top');
    assert.strictEqual(p.top(line), 240);
    line.at += 60; // and comes back
    p.resize();
    assert.strictEqual(p.top(line), 240);
  },
  'the last name shown is pushed off by a new one, and the page stays, then and when it goes again'() {
    const six = ['one', 'two', 'three', 'four', 'five', 'six'];
    const p = placed();
    p.list('names', -240, six, 6); // the reading line, at 240, falls on the last
    p.fire('wheel'); p.rest();
    for (let turn = 0; turn < 3; turn += 1) {
      p.list('names', -240, ['new', ...six], 6);
      p.resize();
      assert.strictEqual(p.window.scrollY, 500, `the name came, turn ${turn}`);
      p.list('names', -240, six, 6);
      p.resize();
      assert.strictEqual(p.window.scrollY, 500, `and went, turn ${turn}`);
    }
  },
  'a name that is still there is followed, and so is its way back'() {
    const six = ['one', 'two', 'three', 'four', 'five', 'six'];
    const p = placed();
    p.list('names', -56, six, 6); // the fourth is being read
    p.fire('wheel'); p.rest();
    p.list('names', -56, ['new', ...six], 6);
    p.resize();
    assert.strictEqual(p.window.scrollY, 592);
    p.list('names', -148, six, 6);
    p.resize();
    assert.strictEqual(p.window.scrollY, 500);
  },
  'text that arrives over the list moves the page with it, even as the name being read is pushed off'() {
    const six = ['one', 'two', 'three', 'four', 'five', 'six'];
    const p = placed();
    p.list('names', -240, six, 6);
    p.fire('wheel'); p.rest();
    p.list('names', -240 + 120, ['new', ...six], 6);
    p.resize();
    assert.strictEqual(p.window.scrollY, 620, 'both at once');
    p.list('names', -240 + 60, ['newer', 'new', ...six], 6);
    p.resize();
    assert.strictEqual(p.window.scrollY, 680, 'and again, held by the list');
    p.list('names', -240 - 180, six, 6);
    p.resize();
    assert.strictEqual(p.window.scrollY, 500, 'and all of it back');
  },
  'after a name is pushed off, the reader moving on is what counts'() {
    const six = ['one', 'two', 'three', 'four', 'five', 'six'];
    const p = placed();
    p.list('names', -240, six, 6);
    p.fire('wheel'); p.rest();
    p.list('names', -240, ['new', ...six], 6);
    p.resize();
    p.window.scrollY -= 184; p.fire('wheel'); p.fire('scroll'); p.rest(); // two names back up, to the third
    const top = -240 + 184;
    p.list('names', top, six, 6);
    p.resize();
    assert.strictEqual(p.window.scrollY, 316 - 92, 'the name being read now is followed');
  },
  'a changed line under the list is held by the end of the list, not by a name in it'() {
    for (const shows of [6, 7]) { // the last name pushed off, or room for one more
      const six = ['one', 'two', 'three', 'four', 'five', 'six'];
      const p = placed();
      p.list('names', -352, six, shows);
      const line = p.make('the week', 240);
      p.set(line); p.fire('wheel'); p.rest();
      line.isConnected = false;
      const more = (shows - 6) * 92;
      p.list('names', -352, ['new', ...six], shows);
      const reworded = p.make('the week, reworded', 240 + more);
      p.set(reworded);
      p.resize();
      assert.strictEqual(p.top(reworded), 240, `${shows} shown`);
    }
  },
  'a list that goes leaves an unchanged line above it to stand in'() {
    const p = placed();
    const line = p.make('a line of the story', 40);
    p.set(line);
    p.list('names', 100, ['one', 'two'], 6);
    p.fire('wheel'); p.rest();
    p.unlist('names');
    line.at += 120;
    p.resize();
    assert.strictEqual(p.window.scrollY, 620);
  },
  'two lists that push off the same way are told apart'() {
    const six = ['one', 'two', 'three', 'four', 'five', 'six'];
    const p = placed();
    p.list('names', -240, six, 6);
    p.list('calendar', 400, ['someone'], 6);
    p.fire('wheel'); p.rest();
    p.list('names', -240 + 92, ['new', ...six], 6);
    p.list('calendar', 400 + 92, ['someone'], 6);
    p.resize();
    assert.strictEqual(p.window.scrollY, 592, 'held by its own list, not by the one drawn after it');
  },
  'a list held on a page too short for it finds its way back'() {
    const six = ['one', 'two', 'three', 'four', 'five', 'six'];
    const p = placed({ y: 4000 });
    p.list('names', -240, six, 6);
    p.fire('wheel'); p.rest();
    p.list('names', -240, ['new', ...six], 6);
    p.shorten(500);
    p.resize();
    assert.strictEqual(p.window.scrollY, 3700, 'control: the page cannot reach');
    p.shorten(-500);
    p.resize();
    assert.strictEqual(p.window.scrollY, 4000);
  },
  'in a redraw of the page\'s own, a browser that followed something else is put right'() {
    const six = ['one', 'two', 'three', 'four', 'five', 'six'];
    const p = placed();
    p.list('names', -56, six, 6); // the fourth is being read, at 220
    p.fire('wheel'); p.rest();
    p.list('names', -56 + 120, ['new', ...six], 6);
    p.window.scrollY = 620; // the browser kept to the list, not to the name
    p.redrawn();
    assert.strictEqual(p.window.scrollY, 712);

    p.window.scrollY = 650; // a move with no redraw is someone's, and stands
    p.resize(); p.rest();
    assert.strictEqual(p.window.scrollY, 650);

    p.fire('touchstart');
    p.window.scrollY = 400; // so does the reader's during one
    p.redrawn();
    assert.strictEqual(p.window.scrollY, 400);
  },
  'two cards side by side stay when one gets shorter, though the browser kept to what is below them'() {
    const p = placed();
    const name = p.make('a name in the list', 230);
    const below = p.make('the story below', 520);
    p.row(130, false, name); p.set(name, below); p.fire('wheel'); p.rest();
    const again = p.make('a name in the list', 230);
    name.isConnected = false;
    const row = p.row(130, false, again); p.set(again, below);
    below.at -= 147;
    p.window.scrollY -= 147;
    p.redrawn();
    assert.deepStrictEqual([p.top(row), p.top(below)], [130, 373]);
  },
  'a card that grows under the line being read leaves the story below it where the browser kept it'() {
    for (const again of ['the night did not finish', 'last known: the night did not finish']) { // the same words, or changed ones
      for (const anchors of [true, false]) {
        const p = placed();
        const heading = p.make('the state of things', 60);
        const line = p.make('the night did not finish', 232);
        const story = p.make('the light went before four', 462, { height: 300 });
        p.set(heading, line, story); p.fire('wheel'); p.rest();
        heading.isConnected = false; line.isConnected = false;
        const drawn = [p.make('the state of things', 60), p.make(again, 232), p.make('it is not known how things are', 300)];
        p.set(...drawn, story);
        story.at += 152;
        if (anchors) p.window.scrollY += 152; // what the browser does by itself
        p.redrawn();
        assert.deepStrictEqual([p.top(story), p.top(drawn[1])], anchors ? [462, 80] : [614, 232], `${again}, ${anchors}`);
        p.rest(); p.resize();
        assert.strictEqual(p.top(story), anchors ? 462 : 614, 'and it stays there');
      }
    }
  },
  'words that arrive are held by too'() {
    const p = placed();
    const line = p.make('the line being read', 240);
    const foot = p.make('the foot of the page', 700);
    p.set(line, foot); p.fire('wheel'); p.rest();
    const arrived = p.make('the line after it', 300);
    foot.at += 400;
    p.set(line, arrived, foot);
    p.resize();
    line.isConnected = false; // reworded, with more arriving below the screen
    const reworded = p.make('the line, reworded', 240);
    foot.at += 120;
    p.set(reworded, arrived, foot);
    p.resize();
    assert.strictEqual(p.window.scrollY, 500);
    assert.strictEqual(p.top(reworded), 240);
  },
  'words that arrive above can stand in too'() {
    const p = placed();
    const head = p.make('the head of the page', 60);
    const line = p.make('the line being read', 240);
    p.set(head, line); p.fire('wheel'); p.rest();
    const arrived = p.make('the line before it', 240);
    line.at += 40;
    p.set(head, arrived, line);
    p.resize();
    assert.strictEqual(p.top(line), 240, 'control');
    line.isConnected = false; // reworded, with more arriving above the one that just came
    const reworded = p.make('the line, reworded', 320);
    arrived.at += 80;
    p.set(head, arrived, reworded);
    p.resize();
    assert.strictEqual(p.top(reworded), 240);
  },
  'a passage being read stays the one held by when another arrives nearer'() {
    const p = placed();
    const line = p.make('the line being read', 300); // the reading line falls in the gap before it
    p.set(line); p.fire('wheel'); p.rest();
    const arrived = p.make('a new line', 235);
    p.set(arrived, line);
    p.resize();
    line.at += 90;
    p.resize();
    assert.strictEqual(p.top(line), 300);
  },
  'a move from the very end of the page is not taken back'() {
    const p = placed({ y: 4200.4 }); // the page ends at 4200 by its whole height
    const line = p.make('the last line', 240);
    p.set(line); p.fire('wheel'); p.rest();
    p.window.scrollY = 3000; p.fire('scroll');
    assert.strictEqual(p.window.scrollY, 3000);
    p.resize();
    assert.strictEqual(p.window.scrollY, 3000);
  },
  'less than a pixel at each rewording does not add up while one above stands in'() {
    for (const [stands, beside] of [['above', 200], ['below', 300]]) {
      const p = placed();
      let line = p.make('the line being read', 240);
      const neighbour = p.make('the line beside it', beside);
      p.set(line, neighbour); p.fire('wheel'); p.rest();
      for (let n = 1; n <= 10; n += 1) {
        const at = line.at + 0.4;
        line.isConnected = false;
        line = p.make(`the line, reworded ${n}`, 0);
        line.at = at; neighbour.at += 0.4;
        p.set(line, neighbour);
        p.resize();
      }
      if (stands === 'above') assert(Math.abs(p.top(line) - 240) < 1, `moved ${p.top(line) - 240}`);
      else assert.strictEqual(p.window.scrollY, 500, 'with none above, the page stays where it is');
    }
  },
  'words that appear twice, or have no box, name nothing'() {
    const p = placed();
    const line = p.make('open', 240);
    p.set(line); p.fire('wheel'); p.rest();
    line.isConnected = false;
    p.set(p.make('open', 700), p.make('open', 900));
    p.resize();
    assert.strictEqual(p.window.scrollY, 500);
    const hidden = p.make('open', 0, { height: 0 });
    p.set(hidden);
    p.resize();
    assert.strictEqual(p.window.scrollY, 500);
  },
  'the reader, a press, and the top of the page are left alone'() {
    for (const start of ['touchstart', 'click', 'keydown', 'wheel']) {
      const p = placed();
      const line = p.make('the line being read', 240);
      p.set(line); p.fire('wheel'); p.rest();
      p.fire(start);
      line.at += 120;
      p.resize();
      assert.strictEqual(p.window.scrollY, 500, start);
    }
    const top = placed({ y: 0 });
    const line = top.make('first line', 100);
    top.set(line); top.fire('wheel'); top.rest();
    line.at += 120;
    top.resize();
    assert.strictEqual(top.window.scrollY, 0);
  },
  'a move something else made is kept'() {
    const p = placed();
    const line = p.make('the line being read', 240);
    p.set(line); p.fire('wheel'); p.rest();
    p.window.scrollY = 620;
    line.at += 120;
    p.resize();
    assert.strictEqual(p.window.scrollY, 620, 'the browser had already put it back');
  },
  'a shell that does not look after observers still holds the place'() {
    const p = placed({ observes: false });
    const line = p.make('the line being read', 240);
    p.set(line); p.fire('wheel'); p.rest();
    line.at += 120;
    p.resize();
    assert.strictEqual(p.top(line), 240);
  },
  'after a back the router has the page until the reader moves'() {
    const p = placed({ arrival: 'pop' });
    const line = p.make('the line being read', 240);
    p.set(line); p.fire('scroll'); p.window.scrollY = 502; p.fire('scroll'); p.rest();
    line.at += 120;
    p.resize();
    assert.strictEqual(p.window.scrollY, 502);
    p.fire('touchstart'); p.fire('touchend'); p.rest();
    const before = p.top(line);
    line.at += 40;
    p.resize();
    assert.strictEqual(p.top(line), before);
  },
};

// Every case builds whole pages, and some versions of node let finished ones
// pile up past the memory the test guard allows. Clear them between cases.
v8.setFlagsFromString('--expose-gc');
const clearPages = vm.runInNewContext('gc');

// A case that waits for something that never comes would end the run quietly.
let ended = false;
process.on('exit', (code) => {
  if (ended || code) return;
  console.error('stopped before the last case ended');
  process.exitCode = 1;
});

(async () => {
  const only = process.argv[3];
  let ran = 0;
  let failures = 0;
  for (const [name, run] of [...Object.entries(cases), ...Object.entries(places)]) {
    if (only && !name.includes(only)) continue;
    ran += 1;
    clearPages();
    try { await run(); } catch (error) { failures += 1; console.error(`FAILS ${name}\n  ${error.stack.split('\n').slice(0, 6).join('\n  ')}`); }
  }
  if (!ran) throw new Error('no case ran');
  if (failures) { console.error(`${failures} of ${ran} failed`); process.exit(1); }
  ended = true;
  console.log(`${ran} link loss and reading place cases passed`);
})().catch((error) => { console.error(error); process.exit(1); });
