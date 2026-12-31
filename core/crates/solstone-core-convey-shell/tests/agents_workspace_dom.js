// SPDX-License-Identifier: AGPL-3.0-only
// Copyright (c) 2026 sol pbc

// Drives the agents app's embedded script against a stubbed journal in each state the journal can
// report: no local door, a local door that is not listening (every reason), a listening door, and
// solstone.me off, turning on, on and turned off, and the network door beside the local one. The
// two ways in are chosen and switched separately. The connect dialog follows the code it made, on
// every door, until an agent connects with it or it stops working.

const assert = require('assert');
const fs = require('fs');
const path = require('path');
const vm = require('vm');
const { journalContext, runWithJournalCatalog, markupNode, portalEnglishNoticeLocales } = require('./journal_catalog_dom.js');
const {permissionKinds} = require('./agents_contract_dom.js');

const root = process.argv[2] || path.join(__dirname, '..');
const html = fs.readFileSync(path.join(root, 'assets/agents/workspace.html'), 'utf8');
const scriptAt = html.indexOf('<script>') + '<script>'.length;
const script = html.slice(scriptAt, html.indexOf('</script>', scriptAt));
let cases = 0;

// A copy table the page declares as a plain object literal, read from its source
// so a test names a copy key and never the words behind it.
function sourceTable(source, name) {
  const start = source.indexOf(`const ${name} = {`);
  assert(start >= 0, `${name} is declared`);
  const open = source.indexOf('{', start);
  let depth = 0;
  let end = open;
  for (; end < source.length; end++) {
    if (source[end] === '{') depth++;
    else if (source[end] === '}' && --depth === 0) break;
  }
  return runWithJournalCatalog(`(${source.slice(open, end + 1)})`);
}
const TRASH_COPY = sourceTable(script, 'TRASH_COPY');
const escText = value => value.replace(/&/g, '&amp;').replace(/</g, '&lt;').replace(/>/g, '&gt;').replace(/"/g, '&quot;');

// The shell's real JournalClock, seeded with a zone, for dates on the journal's clock.
function seededJournalClock(tz) {
  const context = {window: {}, Intl, Date, Math, Number, String, Object, Array, Set, Map, Promise, JSON, console};
  journalContext(context);
  vm.runInContext(fs.readFileSync(path.join(root, 'assets/static/journal_clock.js'), 'utf8'), context);
  context.window.JournalClock.seed({tz, label: ''});
  return context.window.JournalClock;
}

const ADDRESS = 'http://127.0.0.1:7659/mcp';
const ME_ON = {enabled: true, status: 'on', owner_state: {address: 'k7q2m9xa.solstone.me', status: 'on'}};
const FALSE_WITH_A_DOOR = ['nothing is reachable until you turn it on', 'this is off until you turn it on', 'stay connected on paper'];

function baseState(overrides = {}) {
  return {enabled: false, status: 'off', local_agent_helpers: true, owner_state: null, certificate: {current: false}, connections: [], facets: [], permission_kinds: permissionKinds, pairing: null, ...overrides};
}
function door(extra) { return {local_door: {enabled: true, address: ADDRESS, ...extra}}; }
const LAN_A = 'https://192.168.4.47:7660/mcp';
const LAN_B = 'https://[fd7a:115c:a1e0::5]:7660/mcp';
const FP = 'AB:CD:EF:01';
const BYO_URI = 'https://acme-v02.api.letsencrypt.org/acme/acct/12345';
function byo(extra = {}) {
  return {byo: {hostname: 'journal.example.com', enabled: false, account_uri: BYO_URI, caa_record: `0 issue "letsencrypt.org; accounturi=${BYO_URI}; validationmethods=tls-alpn-01"`, dns_verdict: 'unchecked', socket_listening: false, certificate_active: false, socket_path: '/home/owner/journal/mcp-endpoint/byo/ingress.sock', next_action: 'publish_caa', ...extra}};
}
function lan(extra, addresses = [{url: LAN_A, listening: true}, {url: LAN_B, listening: true}]) {
  return {lan_door: {enabled: true, listening: true, port: 7660, fingerprint: FP, addresses, ...extra}};
}
function connection(kind, id, name, doorName) {
  return {kind, id, key: `${kind}:${id}`, name, door: doorName, created_at: '2026-09-24T12:00:00Z', permission: null, requests_this_week: 2, last_request_at: null, activity_complete: true};
}

// `journal` is what the watch endpoint answers: the open code and the agents paired in the browser.
// A test changes it between ticks to play out what happens at the journal while the dialog is open.
async function boot(state, {apps = [], enable = null, pairingResponse, pairingPostError = null, journal = null, activity = null, capable = false, capability = false, memories = null, deleteAnswer = null, recoverAnswer = null, lanDoorAnswer = null, journalClock = undefined, hash = '', lang = null, noticeOverride = undefined} = {}) {
  const calls = [];
  const opened = [];
  const popups = [];
  const notifications = [];
  const timers = new Map();
  const trashed = new Set();
  let timerId = 0;
  const watched = journal || {now: '2026-09-24T12:00:00Z', today: '20260924', pairing: null, connections: []};
  // Stand-ins for the fields the page reads and writes by id; the page also listens on its agent filter.
  const fields = Object.fromEntries(['outcome', 'tool', 'agent', 'from', 'to', 'byo-hostname', 'byo-relay-address', 'byo-relay-port'].map(key => [key.startsWith('byo-') ? key : `a-${key}`, {id: key, value: '', defaultValue: '', closest: () => null, addEventListener() {}}]));
  const view = {
    _html: '',
    // Stand-ins for the view's top-level nodes: a new one for each write, so the page's check
    // that the view still holds what it drew sees every write, as a browser's nodes would show.
    _nodes: [],
    get firstChild() { return this._nodes[0] || null; },
    contains(node) { return this._nodes.includes(node) || Boolean(node?.id) && this._html.includes(`id="${node.id}"`); },
    get lastChild() { return this._nodes[this._nodes.length - 1] || null; },
    get childNodes() { return this._nodes; },
    focused: null,
    get innerHTML() { return this._html; },
    set innerHTML(value) {
      this._html = value;
      this._nodes = [{}];
      for (const [key, field] of Object.entries(fields)) {
        if (key.startsWith('a-')) field.value = '';
        else {
          const match = value.match(new RegExp(`id="${key}"[^>]*value="([^"]*)"`));
          if (match) field.value = field.defaultValue = match[1];
        }
      }
    },
    listeners: {},
    addEventListener(name, listener) { (this.listeners[name] ||= []).push(listener); },
    querySelector(selector) {
      if (selector === '.modal' && this._html.includes('<div class="modal"')) return {remove: () => { this._html = this._html.slice(0, this._html.indexOf('<div class="modal"')); this._nodes = [this._nodes[0] || {}, {}]; }};
      if (selector === '.modal-card:last-of-type' && this._html.includes('modal-card')) {
        const view = this;
        return {insertAdjacentHTML(_position, text) { view._html += text; view._nodes = [...view._nodes, {}]; }};
      }
      const idMatch = selector.match(/^#([a-zA-Z0-9_-]+)$/);
      if (idMatch && fields[idMatch[1]]) return fields[idMatch[1]];
      const attribute = selector.match(/^\[(data-[a-z-]+)\]$/);
      if (attribute && this._html.includes(`${attribute[1]}=`)) {
        const view = this;
        return {focus() { view.focused = selector; }};
      }
      return null;
    },
    querySelectorAll(selector) {
      if (selector === '.ag-row') {
        const count = (this._html.match(/class="ag-row"/g) || []).length;
        return Array(count).fill({});
      }
      return [];
    },
    insertAdjacentHTML(_, text) { this._html += text; this._nodes = [...this._nodes, {}]; },
  };
  const location = {
    origin: 'http://127.0.0.1:8080',
    hash,
    pathname: '/app/agents/',
    search: '',
    assigned: null,
    set href(v) { this.assigned = v; },
    assign(v) { this.assigned = v; },
  };
  const copied = [];
  const navigator = {
    userAgent: 'Mozilla/5.0 (X11; Linux x86_64)',
    clipboard: { writeText: async text => { copied.push(text); } },
  };
  const window = { SOL_SHELL_REGISTRY: { apps }, createViewReady: () => () => {},
    location,
    top: null,
    AppServices: {
      escapeHtml: escText,
      notifications: {
        show: opts => { notifications.push(opts); },
      },
    },
    JournalFormat: {day: key => `DAY-${key}`, eraseArgs: key => [['when', 'date'], ['erase_day', `day-${key}`]]},
    JournalClock: journalClock,
    apiJson: async (url, options = {}) => {
      const method = options.method || 'GET';
      calls.push({url, method, body: options.body ? JSON.parse(options.body) : undefined});
      if (url === '/app/agents/api/state') return JSON.parse(JSON.stringify(state));
      if (url === '/app/agents/api/pairing' && method === 'GET') return JSON.parse(JSON.stringify(watched));
      if (url === '/app/agents/api/pairing') {
        if (pairingPostError) throw pairingPostError;
        const made = pairingResponse !== undefined ? pairingResponse : {code: 'K7Q2M9XA', expires_at: '2026-09-24T12:10:00Z', now: '2026-09-24T12:00:00Z', generation: 1, door: options.body ? JSON.parse(options.body).door : 'local'};
        // Like the journal, the new code is the open one from now on, in the state and in the watch.
        state.pairing = {expires_at: made.expires_at, generation: made.generation, locked: false, door: made.door ?? null};
        watched.pairing = {...state.pairing};
        return JSON.parse(JSON.stringify(made));
      }
      if (url === '/app/agents/api/lan-door') return lanDoorAnswer ? lanDoorAnswer(JSON.parse(options.body)) : {changed: true};
      if (url === '/app/agents/api/local-door' || url === '/app/agents/api/capability' || url === '/app/agents/api/byo') return {changed: true};
      if (url === '/app/agents/api/byo/account' || url === '/app/agents/api/byo/account/replace') return {changed: true};
      if (url === '/app/agents/api/byo/relay') return {changed: true};
      if (url === '/app/agents/api/byo/relay/check') return {code: 'relay_ok'};
      if (url === '/app/agents/api/byo/relay/trust-again') return {ok: true};
      if (url === '/app/agents/api/byo/relay/commands') return {setup: 'useradd solstone-relay', remove: 'userdel solstone-relay'};
      if (url === '/app/agents/api/byo/dns-check') return {verdict: 'admitted', addresses: ['203.0.113.10'], diagnostics: []};
      if (url === '/app/agents/api/byo/outside-check') return {code: 'outside_ok'};
      if (url === '/app/agents/api/solstone-me/account/replace' || url === '/app/agents/api/solstone-me/account/notice/dismiss') return {changed: true};
      if (url === '/app/agents/api/memories') return memories ? {agents: memories.agents, complete: true} : {agents: [], complete: true};
      if (url.startsWith('/app/agents/api/memories/')) {
        if (memories?.failPage) throw new Error('unavailable');
        const source = url.slice('/app/agents/api/memories/'.length).split('?')[0];
        const pages = memories?.pages?.[source] || [{memories: [], next: null, complete: true}];
        const before = new URL(url, 'http://journal').searchParams.get('before_segment');
        const page = !before ? pages[0] : pages.find(item => item.after === before)
          // Any other place answers from there on, which is how one memory is looked up.
          || {memories: pages.flatMap(item => item.memories).filter(memory => memory.segment < before), next: null, complete: true};
        return JSON.parse(JSON.stringify({...page, memories: page.memories.filter(memory => !trashed.has(memory.segment))}));
      }
      // A delete moves the memory to the trash unless a test answers otherwise; a function may throw
      // a refusal (an error with a status) or no answer (a TypeError).
      if (url.startsWith('/app/transcripts/api/segment/') && method === 'DELETE') {
        const answered = deleteAnswer ? deleteAnswer(url) : {success: true, deleted: url.split('/').pop(), trash: {id: 'trash-1', erase_at: '2026-11-10T12:00:00Z'}};
        trashed.add(url.split('/').pop());
        return answered;
      }
      if (url === '/app/settings/api/trash/recover' && method === 'POST') {
        const ids = JSON.parse(options.body).ids;
        const answered = recoverAnswer ? recoverAnswer(ids) : {done: ids, failed: []};
        if (answered.done.length) trashed.clear();
        return answered;
      }
      if (url.startsWith('/app/agents/api/activity')) return activity ? JSON.parse(JSON.stringify(activity)) : {entries: [], counts: {}, examination_complete: true};
      if (url === '/app/agents/api/enable') return {operation: method === 'POST' ? (enable || {phase: 'waiting', portal_url: 'https://services.example/consent'}) : (enable || null)};
      throw new Error(`unexpected request ${method} ${url}`);
    },
    setInterval() {},
    open(url) {
      const popup = {
        closed: false,
        opener: {},
        location: {
          replaced: null,
          replace(v) { this.replaced = v; opened.push(v); },
          set href(v) { this.replaced = v; opened.push(v); },
        },
        close() { this.closed = true; },
      };
      if (url) opened.push(url);
      popups.push(popup);
      return popup;
    },
  };
  window.window = window;
  window.top = window;
  // What the journal answers above goes out as replies, to the shell's own requests: an error with a
  // status as a refusal in the journal's words, one that can't be read as such, any other as a lost reply.
  const answer = window.apiJson;
  window.fetch = async (url, options = {}) => {
    try {
      return new Response(JSON.stringify(await answer(url, options)));
    } catch (error) {
      if (error.cause === 'parse') return new Response('<not json>', {status: error.status});
      if (!error.status) throw error;
      return new Response(JSON.stringify({error: error.serverMessage || error.message, detail: error.rawDetail, reason_code: error.reasonCode}), {status: error.status});
    }
  };
  window.solRouter = {navigate: url => { location.assigned = url; return true; }};
  window.addEventListener = window.removeEventListener = () => {};
  window.appEvents = {buildChanged: () => false, linkLost: () => false, onLink: () => () => {}, onConnectionState: () => () => {}, verify: async () => true, listen: () => () => {}};
  const document = {
    hidden: false,
    documentElement: lang ? { lang } : undefined,
    createElement: markupNode,
    createTextNode(text) { const node = markupNode(); node.textContent = text; return node; },
    getElementById: id => (id === 'agents-view' ? view : fields[id] || null),
    querySelectorAll: () => [],
    addEventListener(name, listener) { (view.listeners[name] ||= []).push(listener); },
  };
  const context = journalContext({window, document, navigator, location, URL, setTimeout: callback => { timerId += 1; timers.set(timerId, callback); return timerId; }, clearTimeout(id) { timers.delete(id); }, confirm: () => { throw new Error('browser confirm is forbidden'); }, prompt: () => { throw new Error('browser prompt is forbidden'); }, URLSearchParams, console, fetch: window.fetch, Response, Headers, AbortController, AbortSignal, DOMException, ReadableStream, TextDecoder});
  if (noticeOverride !== undefined) window.JournalI18n = {...window.JournalI18n, portalEnglishNotice: () => noticeOverride};
  for (const name of ['setTimeout', 'clearTimeout']) window[name] = context[name];
  for (const name of ['api.js', 'store.js', 'continuity.js', 'writes.js']) {
    vm.runInContext(fs.readFileSync(path.join(root, 'assets/static', name), 'utf8'), context, {filename: name});
  }
  const hostJs = fs.readFileSync(path.join(root, 'assets/static/journal-web-host.js'), 'utf8');
  const navJs = fs.readFileSync(path.join(root, 'assets/static/external-navigation.js'), 'utf8');
  vm.runInContext(hostJs, context, {filename: 'journal-web-host.js'});
  if (capable) {
    navigator.userAgent = `${navigator.userAgent} ${window.solstoneJournalWebHost.userAgentProduct}`;
  }
  if (capability) {
    window[window.solstoneJournalWebHost.javascriptCapability] = 1;
  }
  vm.runInContext(navJs, context, {filename: 'external-navigation.js'});
  // The fragment loads the shared focus helpers before its own script.
  vm.runInContext(fs.readFileSync(path.join(root, 'assets/static/focus.js'), 'utf8'), context, {filename: 'focus.js'});
  // The script only registers the view; the harness mounts it, as the page's view contract does,
  // with a context over this file's own clock and requests.
  let definition = null;
  window.SolViews = {register(name, def) { if (name === 'agents') definition = def; }};
  vm.runInContext(script, context, {filename: 'agents-workspace.js'});
  assert(definition && typeof definition.mount === 'function', 'agents registers a mount');
  assert.strictEqual(calls.length, 0, 'nothing is asked when the script loads');
  const disposers = [];
  const ctx = {
    view: 'agents',
    route: {pathname: location.pathname, search: '', hash: location.hash},
    disposed: false,
    read(url, options) {
      const rest = options ? {...options} : undefined;
      if (rest) delete rest.fresh;
      return window.apiJson(url, rest);
    },
    setTimeout: (fn, ms) => context.setTimeout(fn, ms),
    clearTimeout: id => context.clearTimeout(id),
    setInterval: () => 0,
    clearInterval() {},
    visibleInterval: () => () => {},
    on() { return () => {}; },
    onReturn: () => () => {},
    ready() {},
    keep() {},
    whenSent() {},
    place: null,
    onDispose(fn) { disposers.push(fn); },
    history: {push() {}, replace(url) { location.hash = ''; location.replaced = url; }},
  };
  definition.mount(ctx);
  await settle();
  const click = async dataset => {
    const target = {
      dataset,
      textContent: '',
      tagName: 'BUTTON',
      getAttribute(name) { return this.dataset ? this.dataset[name.replace(/^data-/, '')] : null; },
      closest(selector) {
        if (selector === '.modal-card') return {};
        if (selector.includes('a[data-solstone-outside]')) return null;
        return this;
      },
    };
    for (const listener of view.listeners.click || []) await listener({target, preventDefault() {}});
    await settle();
    return target;
  };
  // Run the timers that are due now, as the page's own clock would, then let their requests settle.
  const tick = async () => {
    const due = [...timers.values()];
    timers.clear();
    for (const callback of due) await callback();
    await settle();
  };
  const keydown = async key => {
    const event = {key, defaultPrevented: false, preventDefault() { this.defaultPrevented = true; }};
    for (const listener of view.listeners.keydown || []) await listener(event);
    await settle();
    return event;
  };
  return {view, calls, click, opened, popups, location, tick, fields, keydown, journal: watched, notifications, copied, i18n: window.JournalI18n};
}
async function settle() { for (let i = 0; i < 6; i += 1) await new Promise(resolve => setImmediate(resolve)); }

// ---- a pick from a select, on a phone that blurs it late

// The contract cases' page (a document with focus and events, a clock the cases move, the view
// contract, its read store and the shell's focus helpers), loaded apart from them.
function contractPage() {
  const file = path.join(__dirname, 'agents_contract_dom.js');
  const body = `${fs.readFileSync(file, 'utf8')}\nreturn { makePage, settle, journal, agentsState };`;
  return new Function('require', 'module', 'exports', '__dirname', '__filename', body)(require, {exports: {}}, {}, __dirname, file);
}
// iOS, after a pick: the change with the select still focused...
function pick(p, select, value) {
  select.focus();
  assert.ok(p.doc.activeElement === select, 'the select has focus before the pick');
  select.value = value;
  p.doc.dispatch(select, {type: 'change'});
}
// ...then, as its menu closes, a blur with nothing pressed in the page.
function lateBlur(p, select, {moveFocus = true} = {}) {
  if (moveFocus) p.doc.activeElement = p.doc.body;
  select.fire({type: 'blur', target: select, bubbles: false, preventDefault() {}, stopPropagation() {}});
  p.doc.dispatch(select, {type: 'focusout'});
}
// The document's capture listeners of the kinds a wait listens for. The model's dispatch reaches
// the document's listeners, capture ones included, after the target's.
function captureListeners(p) {
  let n = 0;
  for (const type of ['pointerdown', 'touchstart', 'mousedown', 'keydown', 'focusout']) n += (p.doc.listeners.get(type) || []).filter(l => l.capture).length;
  return n;
}

async function selectLandingCases() {
  const kit = contractPage();
  const scriptStart = html.indexOf("<script>\n(() => {\n  'use strict';");
  assert.ok(scriptStart > 0, 'the fragment has its one inline script');
  const env = {manifestDir: root, script: html.slice(scriptStart + '<script>'.length, html.indexOf('</script>', scriptStart)), markup: html.slice(0, scriptStart).replace(/<style>[\s\S]*?<\/style>/g, '')};
  async function bootPage(answers) {
    const p = kit.makePage(env, '/app/agents/', answers ? {answers} : undefined);
    p.loadScript();
    p.place();
    await p.mount();
    await kit.settle();
    return p;
  }
  // The activity page, with its agent filter.
  async function activityPage(answers) {
    const p = await bootPage(answers);
    p.press(p.q('[data-route="activity"]'));
    await kit.settle();
    const select = p.byId('a-agent');
    assert.ok(select && select.checkVisibility(), 'the agent filter is shown');
    return {p, select, value: 'oauth:g1'};
  }

  for (const [label, open] of [['the activity agent filter', activityPage]]) {
    await test(`${label}: a pick on a phone keeps focus through the menu's late blur`, async () => {
      const {p, select, value} = await open();
      pick(p, select, value);
      p.clock.advance(865);
      lateBlur(p, select);
      p.clock.advance(0);
      assert.ok(p.doc.activeElement === select, 'focus is back on the same select');
    });

    await test(`${label}: a pick where the select keeps focus leaves nothing behind`, async () => {
      const {p, select, value} = await open();
      const held = JSON.stringify(p.view.ctx.held());
      const capture = captureListeners(p);
      pick(p, select, value);
      p.clock.advance(2000);
      await kit.settle();
      assert.ok(p.doc.activeElement === select, 'focus is untouched');
      assert.ok(JSON.stringify(p.view.ctx.held()) === held, 'the view holds what it held before the pick');
      assert.ok(captureListeners(p) === capture, 'no capture listener is left on the document');
    });
  }

  await test('leaving while a pick waits lands nothing and leaves nothing of the wait', async () => {
    const {p, select, value} = await activityPage();
    const view = p.view;
    pick(p, select, value);
    p.leave();
    await kit.settle();
    lateBlur(p, select, {moveFocus: false});
    p.clock.advance(2000);
    await kit.settle();
    assert.ok(p.doc.activeElement !== select, 'focus is not put back on the gone select');
    assert.ok(Object.values(view.ctx.held()).every(n => n === 0), 'the view holds nothing');
    assert.ok(captureListeners(p) === 0, 'no capture listener is left on the document');
  });

  // A solstone.me sign-up the enable poll follows; once it's done the page reads its state again,
  // with a new facet, and draws the page again: a new agent filter select.
  function redrawJournal() {
    const box = {st: kit.agentsState(), op: {phase: 'waiting', portal_url: 'https://services.example/consent'}};
    const answers = kit.journal({'GET /app/agents/api/state': () => box.st, 'GET /app/agents/api/enable': () => ({operation: box.op})});
    return {box, answers};
  }
  async function heldPoll(p, box) {
    p.holds.push(call => call.url.startsWith('/app/agents/api/enable'));
    p.clock.advance(1500);
    await kit.settle();
    const out = p.calls.find(call => call.url.startsWith('/app/agents/api/enable') && !call.settled);
    assert.ok(out, 'the enable poll is out');
    return () => {
      box.op = {phase: 'enabled'};
      box.st = {
        ...box.st,
        connections: [
          ...box.st.connections,
          {kind: 'oauth', id: 'g2', name: 'Second Agent', paused: false},
        ],
      };
      p.holds.length = 0;
      out.answer({operation: box.op});
    };
  }

  await test('the activity agent filter: drawn again before the late blur, focus is on the new select', async () => {
    const {box, answers} = redrawJournal();
    const {p, select, value} = await activityPage(answers);
    const finish = await heldPoll(p, box);
    pick(p, select, value);
    finish();
    await kit.settle();
    const drawn = p.byId('a-agent');
    assert.ok(!select.isConnected && drawn && drawn !== select, 'the page drew a new select');
    assert.ok(p.doc.activeElement === drawn, 'the redraw keeps focus on the new select');
    p.clock.advance(865);
    lateBlur(p, select, {moveFocus: false});
    p.clock.advance(0);
    assert.ok(p.doc.activeElement === drawn, 'a late blur of the old select changes nothing');
    p.clock.advance(2000);
    assert.ok(captureListeners(p) === 0, 'no capture listener of the wait is left');
  });

  await test('the activity agent filter: drawn again inside the window, the late blur of the new select lands back on it', async () => {
    const {box, answers} = redrawJournal();
    const {p, select, value} = await activityPage(answers);
    const capture = captureListeners(p);
    const finish = await heldPoll(p, box);
    pick(p, select, value);
    finish();
    await kit.settle();
    const drawn = p.byId('a-agent');
    assert.ok(!select.isConnected && drawn && drawn !== select, 'the page drew a new select');
    assert.ok(p.doc.activeElement === drawn, 'the redraw puts focus on the new select');
    p.clock.advance(865);
    lateBlur(p, drawn);
    p.clock.advance(0);
    assert.ok(p.doc.activeElement === drawn, 'focus is back on the new select');
    p.clock.advance(2000);
    await kit.settle();
    assert.ok(p.doc.activeElement === drawn, 'and stays there');
    assert.ok(captureListeners(p) === capture, 'no capture listener of the wait is left');
  });

  await test('the activity agent filter: drawn again after the landing, focus is on the new select', async () => {
    const {box, answers} = redrawJournal();
    const {p, select, value} = await activityPage(answers);
    const finish = await heldPoll(p, box);
    pick(p, select, value);
    p.clock.advance(865);
    lateBlur(p, select);
    p.clock.advance(0);
    assert.ok(p.doc.activeElement === select, 'focus is back on the select');
    finish();
    await kit.settle();
    const drawn = p.byId('a-agent');
    assert.ok(!select.isConnected && drawn && drawn !== select, 'the page drew a new select');
    assert.ok(p.doc.activeElement === drawn, 'the redraw keeps focus on the new select');
  });
}
function has(view, text, why) { assert(view.innerHTML.replaceAll('&#39;', "'").includes(text), why || `missing: ${text}`); }
function lacks(view, text, why) { assert(!view.innerHTML.includes(text), why || `unexpected: ${text}`); }
async function test(name, body) {
  try { await body(); } catch (error) { error.message = `${name}: ${error.message}`; throw error; }
  cases += 1;
}

(async () => {
  await test('applied activity filters survive rendering and preserve the request scope', async () => {
    const agent = connection('oauth', 'g1', 'Claude', null);
    const {click, fields, calls, notifications} = await boot(baseState({...ME_ON, connections: [agent]}));
    await click({activityConnection: agent.key});
    assert.strictEqual(notifications.length, 0, 'the activity page draws without an error');
    assert.strictEqual(fields['a-agent'].value, agent.key);
    const filters = {outcome: 'refused', tool: 'search', agent: agent.key, from: '2026-09-01', to: '2026-09-24'};
    for (const [key, value] of Object.entries(filters)) fields[`a-${key}`].value = value;
    await click({action: 'filter-activity'});
    const query = new URL(calls.at(-1).url, 'http://journal.test').searchParams;
    assert.deepStrictEqual(Object.fromEntries(query), {outcome: 'refused', tool: 'search', connection: agent.key, from: '20260901', to: '20260924'});
    for (const [key, value] of Object.entries(filters)) assert.strictEqual(fields[`a-${key}`].value, value);
    // Applying again must query the displayed scope, not silently return to all requests.
    await click({action: 'filter-activity'});
    assert.strictEqual(calls.at(-1).url, calls.at(-2).url);
  });

  await test('Escape dismisses connect and request details without a write', async () => {
    const activity = {entries: [{agent_identity: 'test-agent', timestamp: '2026-09-24T12:01:30Z', tool: 'search', outcome: 'served', request: {arguments: {}}}], counts: {served: 1}, examination_complete: true};
    const {view, click, calls, keydown} = await boot(baseState(ME_ON), {activity});
    await click({action: 'connect'});
    assert(view.querySelector('.modal'));
    assert.strictEqual((await keydown('Escape')).defaultPrevented, true);
    assert.strictEqual(view.querySelector('.modal'), null);
    await click({route: 'activity'});
    await click({activityIndex: '0'});
    assert(view.querySelector('.modal'));
    await keydown('Escape');
    assert.strictEqual(view.querySelector('.modal'), null);
    assert.strictEqual((await keydown('Escape')).defaultPrevented, false);
    assert(calls.every(call => call.method === 'GET'), 'dismissal must not create or revoke a pairing code');
  });

  await test('no local door: your own is coming later, solstone.me is the live way in', async () => {
    const {view, click} = await boot(baseState());
    has(view, 'coming later');
    has(view, 'set up solstone.me →');
    for (const copy of FALSE_WITH_A_DOOR) lacks(view, copy);
    await click({lane: 'own'});
    has(view, "this isn't available in this version of your journal yet.");
    lacks(view, 'set up solstone.me', 'your own must not teach solstone.me');
  });

  await test('replay notice names the connection and door without an attack claim', async () => {
    const {view} = await boot(baseState({replay_notices: [{id: 'grant-1', name: 'Claude Desktop', door: 'solstone.me', dismissed: false}]}));
    has(view, 'Claude Desktop');
    has(view, 'solstone.me');
    has(view, 'used twice');
    assert(!/intercept|attack|stolen/i.test(view.innerHTML), 'notice avoids unsupported claims');
  });

  await test('a replay notice words each stored way in, and leaves out one it does not know', async () => {
    const notice = (route) => journalContext({}).JournalI18n.render('journal.window.agents.connection.replay.disconnected.route',
      [['agent_name', 'Claude'], ['route', route]]);
    for (const [door, route] of [['this computer', 'local'], ['your network', 'lan'], ['solstone.me', 'relay'], ['your own domain', 'byo'], ['a new door', 'other'], ['constructor', 'other']]) {
      const {view} = await boot(baseState({replay_notices: [{id: 'grant-1', name: 'Claude', door, dismissed: false}]}));
      has(view, notice(route));
    }
  });

  await test('no local door, solstone.me on: connect opens agent-first, auto-mints code before address, no mark', async () => {
    const {view, click, calls} = await boot(baseState({...ME_ON, connections: [connection('oauth', 'g1', 'Claude', null)]}));
    has(view, 'agents can reach your journal through solstone.me.');
    has(view, 'Claude<span class="chip">solstone.me</span>');
    await click({action: 'connect'});
    await click({agent: 'chatgpt'});
    has(view, 'https://k7q2m9xa.solstone.me/mcp');
    has(view, 'data-copy="k7q2m9xa"');
    lacks(view, ADDRESS);
    const modal = view.innerHTML.slice(view.innerHTML.indexOf('<div class="modal"'));
    const first = modal.indexOf('make a pairing code first.');
    assert(first !== -1 && first < modal.indexOf('https://k7q2m9xa.solstone.me/mcp'), 'the code comes before the address');
    has(view, '<span class="n">4</span>', 'the page step follows the address');
    has(view, '<code>https://k7q2m9xa.solstone.me/</code>', 'the address is the check on solstone.me');
    lacks(view, '</code>. ', 'no punctuation glued onto code pill');
    assert(!/mark/i.test(view.innerHTML), 'connect never shows or mentions a mark');
    assert(calls.some(call => call.url === '/app/agents/api/pairing' && call.method === 'POST'), 'auto-mints on picking agent');
    has(view, 'K7Q2 M9XA');
    has(view, 'data-copy="K7Q2M9XA"');
    has(view, 'data-copy-chip="K7Q2M9XA"');
    has(view, 'data-expiry-countdown');
    lacks(view, 'data-expiry-time');
  });

  await test('a mobile host keeps generic local MCP and offers desktop clients through its network door', async () => {
    const {view, click, calls} = await boot(baseState({...door({listening: true}), ...lan({}), local_agent_helpers: false}));
    await click({action: 'connect'});
    await click({agent: 'other'});
    await click({way: 'local'});
    has(view, `<code>${ADDRESS}</code>`);
    has(view, 'data-agent="claude-code"');
    has(view, 'data-agent="codex"');
    for (const agent of ['tiles', 'gemini-cli', 'grok-build']) lacks(view, `data-agent="${agent}"`);
    await click({agent: 'claude-code'});
    has(view, `data-copy="${LAN_A}"`);
    await click({action: 'new-code'});
    assert(calls.some(call => call.url === '/app/agents/api/pairing' && call.method === 'POST' && call.body.door === 'lan'));
  });

  await test('a Windows journal says solstone.me and a hostname are not there yet, and connect offers only this computer', async () => {
    const {view, click, calls} = await boot(baseState({...door({listening: true}), relay_available: false}));
    has(view, 'class="sdot g"');
    await click({lane: 'me'});
    has(view, "this isn't available on windows yet.");
    lacks(view, 'set up solstone.me', 'an unavailable relay must not offer to be set up');
    await click({lane: 'byo'});
    has(view, "this isn't available on windows yet.");
    lacks(view, 'save hostname');
    has(view, '<span class="tag ">not available</span>');
    await click({action: 'connect'});
    lacks(view, 'data-agent="chatgpt"');
    lacks(view, 'anywhere through solstone.me');
    await click({agent: 'claude-code'});
    has(view, ADDRESS);
    assert(!calls.some(call => call.url === '/app/agents/api/enable'), 'nothing started a solstone.me consent');
  });

  await test('your own domain shows the account CAA pin, protected socket and separate local readiness', async () => {
    const {view, click, calls} = await boot(baseState({...door({listening: true}), ...byo({relay: {address: '203.0.113.10', port: 22, state: 'none'}})}));
    await click({lane: 'byo'});
    has(view, 'journal.example.com');
    has(view, `accounturi=${BYO_URI}; validationmethods=tls-alpn-01`);
    has(view, '/home/owner/journal/mcp-endpoint/byo/ingress.sock');
    has(view, 'data-action="byo-on"');
    await click({action: 'byo-on'});
    assert(calls.some(call => call.url === '/app/agents/api/byo' && call.method === 'PUT' && call.body.enabled === true));
  });

  await test('an owner who forwards port 443 themselves still sees the CAA record and can turn the route on and off', async () => {
    const {view, click, calls} = await boot(baseState({...door({listening: true}), ...byo()}));
    await click({lane: 'byo'});
    has(view, `accounturi=${BYO_URI}; validationmethods=tls-alpn-01`);
    has(view, 'data-action="byo-on"');
    await click({action: 'byo-on'});
    assert(calls.some(call => call.url === '/app/agents/api/byo' && call.method === 'PUT' && call.body.enabled === true));
    const {view: vOn, click: cOn} = await boot(baseState({...door({listening: true}), ...byo({enabled: true, dns_verdict: 'admitted', socket_listening: true, certificate_active: true, next_action: 'none'})}));
    await cOn({lane: 'byo'});
    has(vOn, 'data-action="byo-off"');
    lacks(vOn, 'connected to your server');
  });

  await test('a Windows hostname route names its loopback address and an OpenSSH command, not a socket', async () => {
    const {view, click} = await boot(baseState({...door({listening: true}), ...byo({ingress: 'loopback', socket_path: '127.0.0.1:7661'})}));
    await click({lane: 'byo'});
    has(view, '<code>127.0.0.1:7661</code>');
    has(view, '<code>ssh -N -R 443:127.0.0.1:7661 you@your-server</code>');
    has(view, 'set GatewayPorts to yes');
    has(view, '<dt>local address</dt><dd>closed here</dd>');
    lacks(view, 'same login as your journal', 'a loopback address is not limited to one login');
    lacks(view, "isn't available on windows");
  });

  await test('a Windows hostname route blocked by another program says so', async () => {
    const {view, click} = await boot(baseState({...door({listening: true}), ...byo({ingress: 'loopback', socket_path: '127.0.0.1:7661', enabled: true, dns_verdict: 'admitted', socket_blocker: 'port_in_use', next_action: 'socket_blocked'})}));
    await click({lane: 'byo'});
    has(view, 'class="notice error"');
  });

  await test('a ready owner hostname gets its own pairing code and never borrows another door code', async () => {
    const {view, click, calls} = await boot(baseState({...door({listening: true}), ...byo({enabled:true, dns_verdict:'admitted', socket_listening:true, certificate_active:true, next_action:'none'}), connections:[connection('oauth', 'b1', 'cloud agent', 'byo')]}));
    has(view, 'cloud agent<span class="chip">your domain</span>');
    await click({action:'connect'});
    await click({agent: 'claude'});
    has(view, 'https://journal.example.com/mcp');
    has(view, 'custom connector');
    lacks(view, 'connector directory', 'the directory listing never matches an owner hostname');
    const post = calls.find(call => call.url === '/app/agents/api/pairing' && call.method === 'POST');
    assert(post && post.body.door === 'byo');
    has(view, 'data-code-door="byo"');
    // Negative twin: ChatGPT on BYO retains custom MCP server instructions (never official solstone.me plugin steps).
    await click({agent: 'chatgpt'});
    has(view, 'Add custom MCP server');
    lacks(view, 'in a dot');
  });

  const reasons = {
    disabled: {enabled: false, tag: 'off', action: 'own-on'},
    config_invalid: {enabled: false, tag: 'needs attention', text: 'turning this on replaces that value.', action: 'own-on'},
    config_unreadable: {enabled: true, tag: 'needs attention', text: "your journal can&#39;t read its settings", alt: "your journal can't read its settings", action: 'refresh'},
    not_running: {enabled: true, tag: 'not running', text: "the part of your journal that serves agents isn't running", action: 'refresh'},
    port_in_use: {enabled: true, tag: 'needs attention', text: 'something else is using this address.', action: 'refresh'},
  };
  for (const [reason, expected] of Object.entries(reasons)) {
    await test(`your own not listening (${reason})`, async () => {
      const {view} = await boot(baseState(door({enabled: expected.enabled, listening: false, reason})));
      has(view, `<span class="tag ${reason === 'port_in_use' ? 'bad' : expected.tag === 'off' ? '' : 'warn'}">${expected.tag}</span>`);
      if (expected.text) {
        has(view, expected.alt || expected.text, `missing panel text for ${reason}`);
      }
      has(view, `data-action="${expected.action}"`);
      lacks(view, 'set up solstone.me', 'your own must not teach solstone.me');
      for (const copy of FALSE_WITH_A_DOOR) lacks(view, copy);
    });
  }

  await test('address taken: red status, and no code goes into a page at that address', async () => {
    const {view, click, calls} = await boot(baseState(door({listening: false, reason: 'port_in_use'})));
    has(view, 'class="sdot r"');
    has(view, 'a program pretending to be your journal');
    has(view, "until this clears, don't enter a pairing code on a page opened through this address, and close any that is open.");
    assert(!/mark/i.test(view.innerHTML), 'the notice never asks for a mark check');
    await click({action: 'connect'});
    lacks(view, `<code>${ADDRESS}</code><button class="btn sm" data-copy="${ADDRESS}">copy</button></div></div>`, 'connect must not offer a taken address');
    lacks(view, 'data-action="new-code"');
    lacks(view, 'data-way="local"');
    await click({action: 'new-code'});
    assert(!calls.some(call => call.url === '/app/agents/api/pairing'), 'no way offered posts nothing');
  });

  await test('your own on: address, agents by lane, turn off through a confirm', async () => {
    const state = baseState({...door({listening: true}), connections: [connection('oauth', 'g1', 'tiles', 'local'), connection('oauth', 'g2', 'Claude', 'relay'), connection('bearer', 't1', 'my script', null)]});
    const {view, click, calls} = await boot(state);
    assert.strictEqual(view.querySelectorAll('.ag-row').length, state.connections.length);
    has(view, 'class="sdot g"');
    has(view, `data-copy="${ADDRESS}"`);
    has(view, 'data-connection="oauth:g1"');
    has(view, 'Claude<span class="chip">solstone.me</span>');
    has(view, '<strong>my script</strong><small>a key you created · ');
    await click({action: 'own-off'});
    has(view, 'data-action="door-off"');
    await click({action: 'door-off'});
    const put = calls.find(call => call.url === '/app/agents/api/local-door');
    assert(put && put.method === 'PUT' && put.body.enabled === false);
    await click({connection: 'oauth:g1'});
    has(view, 'data-revoke="oauth:g1"');
  });

  await test('your own off turns back on through its own switch', async () => {
    const {click, calls} = await boot(baseState(door({enabled: false, listening: false, reason: 'disabled'})));
    await click({action: 'own-on'});
    const put = calls.find(call => call.url === '/app/agents/api/local-door');
    assert(put && put.body.enabled === true);
  });

  await test('solstone.me set up: the consent hand-off, then approve', async () => {
    const {view, click, calls, opened} = await boot(baseState(door({listening: true})));
    await click({lane: 'me'});
    has(view, 'set up solstone.me →');
    has(view, 'data-disclosure="relay"', 'solstone.me must say what the relay can see before it is set up');
    has(view, 'data-disclosure="relay-detail"', 'the detail behind it must be one tap away');
    lacks(view, ADDRESS, 'solstone.me must not teach your own');
    await click({action: 'turn-on'});
    assert(calls.some(call => call.url === '/app/agents/api/enable' && call.method === 'POST'));
    assert.deepStrictEqual(opened, ['https://services.example/consent']);
    has(view, 'waiting for you to approve solstone.me in the services portal.');
    has(view, '<span class="tag warn">setting up</span>');
  });

  await test('solstone.me turning on shows its three legs', async () => {
    const {view, click} = await boot(baseState({enabled: true, status: 'turning_on', owner_state: {status: 'turning_on', address_leg: 'done', certificate_leg: 'in_progress', relay_leg: 'waiting'}, ...door({listening: true})}));
    await click({lane: 'me'});
    has(view, 'getting your journal its address');
    has(view, journalContext({}).JournalI18n.renderEnglish('journal.window.agents.window.explanation.getting.a.certificate.for.it.its'));
    has(view, 'connecting to the relay');
    has(view, '<span class="tag warn">turning on</span>');
  });

  await test('both on: status names both, turning solstone.me off keeps local agents', async () => {
    const {view, click, calls} = await boot(baseState({...ME_ON, ...door({listening: true})}));
    has(view, 'class="sdot g"');
    await click({lane: 'me'});
    has(view, 'https://k7q2m9xa.solstone.me/mcp');
    has(view, 'data-disclosure="relay"', 'solstone.me must say what the relay can see while it is on');
    has(view, 'data-disclosure="relay-detail"', 'the detail behind it must be one tap away');
    await click({action: 'me-off'});
    has(view, 'turning this off here changes nothing in the services portal');
    await click({action: 'turn-off'});
    const put = calls.find(call => call.url === '/app/agents/api/capability');
    assert(put && put.body.enabled === false);
    await click({action: 'connect'});
    has(view, 'data-agent="tiles"', 'Tiles is offered on this computer');
    has(view, 'data-agent="claude"', 'Claude is offered in agent-first picker');
    await click({agent: 'tiles'});
    has(view, `<code>${ADDRESS}</code>`);
    await click({agent: 'claude'});
    has(view, 'data-agent-hint="claude"');
    has(view, 'connector directory', 'a solstone.me address is what the directory listing matches');
    // Switch to ChatGPT on same relay door: reuses the live waiting pairing code with no second POST.
    const postsBeforeSwitch = calls.filter(call => call.url === '/app/agents/api/pairing' && call.method === 'POST').length;
    await click({agent: 'chatgpt'});
    assert.strictEqual(calls.filter(call => call.url === '/app/agents/api/pairing' && call.method === 'POST').length, postsBeforeSwitch, 'same-door switch reuses waiting code');
    has(view, 'data-agent-hint="chatgpt"');
    has(view, 'data-copy="k7q2m9xa"');
    lacks(view, 'Add custom MCP server', 'ChatGPT on solstone.me guides to the official solstone plugin');
  });

  await test('solstone.me turned off turns back on without a new consent', async () => {
    const {view, click, calls} = await boot(baseState({enabled: false, status: 'off', owner_state: {address: 'k7q2m9xa.solstone.me', status: 'off'}, ...door({listening: true})}));
    await click({lane: 'me'});
    has(view, "agents connected through solstone.me can't reach your journal while it's off.");
    for (const copy of FALSE_WITH_A_DOOR) lacks(view, copy);
    await click({action: 'turn-on'});
    const put = calls.find(call => call.url === '/app/agents/api/capability');
    assert(put && put.body.enabled === true);
    assert(!calls.some(call => call.url === '/app/agents/api/enable' && call.method === 'POST'));
  });

  await test('network door off: a preview of its addresses and its own switch', async () => {
    const {view, click, calls} = await boot(baseState({...door({listening: true}), ...lan({enabled: false, listening: false, reason: 'disabled', fingerprint: undefined}, [{url: LAN_A, listening: false}])}));
    has(view, 'agents on your wifi or VPN can too, once you turn that on.');
    has(view, '<span class="tag on">on</span>', 'the local door keeps the lane on');
    has(view, 'agents on your network');
    has(view, `<code>${LAN_A}</code>`);
    lacks(view, `data-copy="${LAN_A}"`, 'an address that is not open is never copyable');
    lacks(view, 'certificate fingerprint');
    await click({action: 'lan-on'});
    assert(!calls.some(call => call.url === '/app/agents/api/lan-door'), 'lan-on asks before opening local network');
    has(view, 'data-action="lan-door-on"');
    await click({action: 'lan-door-on'});
    const put = calls.find(call => call.url === '/app/agents/api/lan-door');
    assert(put && put.method === 'PUT' && put.body.enabled === true);
  });

  await test('network door on: addresses, the fingerprint as detail, its agents, and a confirmed turn-off', async () => {
    const state = baseState({...door({listening: true}), ...lan({ca_fingerprint: '12:34:56:78'}), connections: [connection('oauth', 'n1', 'tiles on the laptop', 'lan')]});
    const {view, click, calls} = await boot(state);
    has(view, 'class="sdot g"');
    has(view, `data-copy="${LAN_A}"`);
    has(view, `data-copy="${LAN_B}"`);
    has(view, '<details><summary>certificate fingerprint</summary>');
    has(view, 'AB CD EF 01');
    has(view, '/app/agents/api/lan-door/ca.pem');
    has(view, '12 34 56 78');
    has(view, 'NODE_EXTRA_CA_CERTS');
    has(view, 'CODEX_CA_CERTIFICATE');
    has(view, "a key you created doesn't work at these addresses");
    has(view, 'tiles on the laptop<span class="chip">your network</span>');
    await click({action: 'lan-off'});
    has(view, 'turn off agents on your network?');
    await click({action: 'lan-door-off'});
    const put = calls.find(call => call.url === '/app/agents/api/lan-door');
    assert(put && put.body.enabled === false);
  });

  await test('network door off/invalid with can_enable false: read-only paired note, no switch, blocks enable clicks', async () => {
    const renderKey = key => journalContext({}).JournalI18n.renderEnglish(key);
    const offNote = renderKey('journal.window.agents.lan.off.paired.closed');
    const keptNote = renderKey('journal.window.agents.connection.the.ones.you.connected.this.way');
    const turnOnNote = renderKey('journal.window.agents.visible.text.turn.this.on.for.agents.on');
    const invalidNote = renderKey('journal.window.agents.lan.invalid.paired.closed');
    const invalidLocalNote = renderKey('journal.window.agents.visible.text.your.journal.s.settings.file.has');

    const offPaired = await boot(baseState({
      ...door({listening: true}),
      ...lan({enabled: false, listening: false, reason: 'disabled', can_enable: false, fingerprint: undefined}, [{url: LAN_A, listening: false}]),
      connections: [connection('oauth', 'n1', 'tiles on the laptop', 'lan')],
    }));
    lacks(offPaired.view, 'data-action="lan-on"', 'no switch offered when can_enable is false');
    has(offPaired.view, escText(offNote));
    has(offPaired.view, escText(keptNote));
    lacks(offPaired.view, escText(turnOnNote));
    has(offPaired.view, `<code>${LAN_A}</code>`);
    lacks(offPaired.view, `data-copy="${LAN_A}"`);
    await offPaired.click({action: 'lan-on'});
    lacks(offPaired.view, 'data-action="lan-door-on"', 'synthetic lan-on opens no modal');
    await offPaired.click({action: 'lan-door-on'});
    assert(!offPaired.calls.some(c => c.url === '/app/agents/api/lan-door'), 'synthetic lan-door-on sends no PUT');

    const invalidPaired = await boot(baseState({
      ...door({listening: true}),
      ...lan({enabled: false, listening: false, reason: 'config_invalid', can_enable: false, fingerprint: undefined}, []),
    }));
    lacks(invalidPaired.view, 'data-action="lan-on"', 'config_invalid paired hides switch');
    has(invalidPaired.view, escText(invalidNote));
    lacks(invalidPaired.view, escText(invalidLocalNote));
    await invalidPaired.click({action: 'lan-on'});
    assert(!invalidPaired.calls.some(c => c.url === '/app/agents/api/lan-door'));
  });

  await test('network door enabled (listening and non-listening) with can_enable false: still turns off', async () => {
    for (const extra of [
      {enabled: true, listening: true, can_enable: false},
      {enabled: true, listening: false, reason: 'not_running', can_enable: false},
      {enabled: true, listening: false, reason: 'retrying', can_enable: false},
    ]) {
      const {view, click, calls} = await boot(baseState({...door({listening: true}), ...lan(extra)}));
      has(view, 'data-action="lan-off"', `lan-off switch stays present for ${extra.reason || 'on'}`);
      await click({action: 'lan-off'});
      has(view, 'data-action="lan-door-off"');
      await click({action: 'lan-door-off'});
      const put = calls.find(c => c.url === '/app/agents/api/lan-door');
      assert(put && put.method === 'PUT' && put.body.enabled === false);
    }
  });

  await test('raced 409 local_network_closed closes modal, notifies rawDetail, and reloads; unrelated 409 does not', async () => {
    const closedDetail = journalContext({}).JournalI18n.renderEnglish('journal.window.agents.error.local.network.closed');
    const racedState = baseState({
      ...door({listening: true}),
      ...lan({enabled: false, listening: false, reason: 'disabled', can_enable: true, fingerprint: undefined}, []),
    });
    const raced = await boot(racedState, {
      lanDoorAnswer: () => {
        racedState.lan_door.can_enable = false;
        const err = new Error('local_network_closed');
        err.status = 409;
        err.reasonCode = 'local_network_closed';
        err.rawDetail = closedDetail;
        err.payload = {code: 'local_network_closed', error: 'local_network_closed', reason_code: 'local_network_closed', detail: closedDetail};
        throw err;
      },
    });
    await raced.click({action: 'lan-on'});
    has(raced.view, 'data-action="lan-door-on"');
    await raced.click({action: 'lan-door-on'});
    lacks(raced.view, 'data-action="lan-door-on"', 'modal closes on raced 409 local_network_closed');
    lacks(raced.view, 'data-action="lan-on"', 'reload hides switch after local network closed');
    assert.strictEqual(raced.notifications.length, 1);
    assert.strictEqual(raced.notifications[0].message, closedDetail, 'notifies localized rawDetail, never raw code');
    assert.notStrictEqual(raced.notifications[0].message, 'local_network_closed');

    // Negative twin: 409 with a different reason_code keeps existing error handling (modal stays open, no local_network_closed fallback).
    const otherState = baseState({
      ...door({listening: true}),
      ...lan({enabled: false, listening: false, reason: 'disabled', can_enable: true, fingerprint: undefined}, []),
    });
    const other = await boot(otherState, {
      lanDoorAnswer: () => {
        const err = new Error('agents_config_invalid');
        err.status = 409;
        err.reasonCode = 'agents_config_invalid';
        err.rawDetail = 'config invalid detail';
        err.payload = {code: 'agents_config_invalid', error: 'agents_config_invalid', reason_code: 'agents_config_invalid', detail: 'config invalid detail'};
        throw err;
      },
    });
    await other.click({action: 'lan-on'});
    await other.click({action: 'lan-door-on'});
    has(other.view, 'data-action="lan-door-on"', 'unrelated 409 must not close modal as local_network_closed');
    assert.strictEqual(other.notifications.length, 1);
    assert.notStrictEqual(other.notifications[0].message, closedDetail);
  });

  await test('connect with both doors open: pick agent, switch routes, code is scoped to that door only', async () => {
    const {view, click, calls} = await boot(baseState({...door({listening: true}), ...lan({})}));
    await click({action: 'connect'});
    const before = calls.filter(call => call.url === '/app/agents/api/pairing' && call.method === 'POST').length;
    await click({action: 'new-code'});
    assert(calls.filter(call => call.url === '/app/agents/api/pairing' && call.method === 'POST').length === before, 'no agent/way chosen posts nothing');
    await click({agent: 'claude-code'});
    has(view, 'data-way="local"');
    has(view, 'data-way="lan"');
    has(view, 'data-code-door="local"');
    const modal = () => view.innerHTML.slice(view.innerHTML.indexOf('<div class="modal"'));
    assert(modal().includes(`<code>${ADDRESS}</code>`));
    assert(!modal().includes(`<code>${LAN_A}</code>`), 'the local way offers no network address');
    await click({way: 'lan'});
    lacks(view, 'class="copy-code"');
    has(view, 'data-open-pairing="other"');
    has(view, 'the open code is for the device running your journal. make a new one for this agent.');
    assert(modal().includes(`<code>${LAN_A}</code>`));
    assert(!modal().includes(`<code>${ADDRESS}</code>`), 'the network way offers only network addresses');
    has(view, "it may warn about the certificate unless you have trusted your journal's LAN CA there.");
    assert(!/mark/i.test(view.innerHTML), 'the network way shows no mark either');
    has(view, 'AB CD EF 01');
    await click({action: 'new-code'});
    const posts = calls.filter(call => call.url === '/app/agents/api/pairing' && call.method === 'POST');
    assert(posts[0] && posts[0].body.door === 'local', 'initial auto-mint is local');
    assert(posts[1] && posts[1].body.door === 'lan', 'manual replacement is lan');
    has(view, 'data-code-door="lan"');
  });

  await test('network door alone: picking a compatible agent goes straight to the network way', async () => {
    const {view, click} = await boot(baseState({...door({enabled: false, listening: false, reason: 'disabled'}), ...lan({})}));
    has(view, 'agents on your network can reach your journal.');
    await click({action: 'connect'});
    await click({agent: 'claude-code'});
    assert(view.innerHTML.slice(view.innerHTML.indexOf('<div class="modal"')).includes(`<code>${LAN_A}</code>`));
    has(view, 'data-code-door="lan"');
  });

  await test('one network address taken while another serves: red status, named address, no copy for it', async () => {
    const {view} = await boot(baseState({...door({listening: true}), ...lan({}, [{url: LAN_A, listening: true}, {url: LAN_B, listening: false, reason: 'port_in_use'}])}));
    has(view, 'class="sdot r"');
    has(view, '<span class="tag bad">needs attention</span>');
    has(view, LAN_B);
    has(view, '<span class="tag bad">something else is using it</span>');
    lacks(view, `data-copy="${LAN_B}"`);
    has(view, `data-copy="${LAN_A}"`);
  });

  const lanReasons = ['no_address', 'enumeration_failed', 'tls_unavailable', 'bind_failed', 'retrying', 'not_running', 'config_invalid'];
  for (const reason of lanReasons) {
    await test(`network door not listening (${reason})`, async () => {
      const {view} = await boot(baseState({...door({listening: true}), ...lan({listening: false, reason, fingerprint: undefined, enabled: reason !== 'config_invalid'}, [])}));
      lacks(view, `data-copy="${LAN_A}"`, 'a non-listening door exposes no usable address');
      lacks(view, 'certificate fingerprint');
      if (reason !== 'config_invalid' && reason !== 'no_address') has(view, "your journal's addresses on your network aren't open right now.");
    });
  }

  await test('the enable notice can be dismissed and the activity filter asks for activity', async () => {
    const activity = {entries: [
      {agent_identity: 'test-agent', timestamp: '2026-09-24T12:01:30Z', tool: 'get_transcript', outcome: 'served', request: {arguments: {}}, result: {targets: ['20260308/room/120000_1']}},
      {agent_identity: 'test-agent', timestamp: '2026-09-24T12:02:30Z', tool: 'get_week', outcome: 'served', request: {arguments: {}}, result: {targets: ['week:20260308', 'calendar_week:20260309']}},
    ], counts: {served: 2}, examination_complete: true};
    const {view, click, calls, fields} = await boot(baseState({enabled: false, ...door({listening: true})}), {enable: {phase: 'error'}, activity});
    await click({lane: 'me'});
    has(view, 'data-action="dismiss-enable"');
    await click({action: 'dismiss-enable'});
    lacks(view, 'data-action="dismiss-enable"');
    fields['a-tool'].value = 'get_week';
    await click({action: 'filter-activity'});
    assert(calls.some(call => call.url.startsWith('/app/agents/api/activity?tool=get_week') && call.method === 'GET'), 'filter asks for get_week');
    has(view, 'value="get_week"');
    lacks(view, '>get_week<');
    lacks(view, '>get_transcript<');
    lacks(view, 'used get_transcript');
    await click({activityIndex: '0'});
    has(view, 'href="/app/memories/20260308?stream=room#120000_1"');
    await click({activityIndex: '1'});
    has(view, 'href="/app/home/week/20260308"');
    has(view, 'href="/app/home/weeks/20260309"');
  });

  await test('activity says what was asked, lists released items once, and keeps the raw record under technical details', async () => {
    const targets = ['chronicle/20260309/desk/091500_60/screen.jsonl#4', '20260308/room/120000_1/audio.jsonl', '20260308/room/120000_1/audio.jsonl#2'];
    const activity = {entries: [
      {agent_identity: 'test-agent', timestamp: '2026-09-24T12:01:30Z', tool: 'search', outcome: 'served', request: {arguments: {query: 'garden <plans>', day_from: '20260301'}}, result: {count: 4, targets: [...targets, '20260307/talents/flow.md']}},
      {agent_identity: 'test-agent', timestamp: '2026-09-24T12:02:30Z', tool: 'get_entity', outcome: 'served', request: {arguments: {person: '0123456789abcdef'}}, result: {targets: []}},
    ], counts: {served: 2, refused: 0}, examination_complete: true};
    const {view, click} = await boot(baseState({...door({listening: true})}), {activity});
    await click({route: 'activity'});
    has(view, 'garden &lt;plans&gt;');
    lacks(view, '0123456789abcdef', 'a fingerprint names nothing');
    await click({activityIndex: '0'});
    const page = view.innerHTML;
    const render = (id, args) => journalContext({}).JournalI18n.renderEnglish(id, args);
    has(view, render('journal.window.agents.activity.released.count', [['count', '4'], ['quantity', 4]]), 'the count is the recorded one, though two parts of one recording share a line');
    has(view, render('journal.window.agents.activity.item.summary'));
    const first = page.indexOf('href="/app/memories/20260308?stream=room#120000_1"');
    const second = page.indexOf('href="/app/memories/20260309?stream=desk#091500_60"');
    assert(first > 0 && second > first, 'released items read in time order');
    assert.strictEqual(page.split('stream=room#120000_1"').length, 2, 'one recording is one line');
    assert(page.indexOf('chronicle/20260309') > page.lastIndexOf('<details'), 'coordinates stay under technical details');
    const released = view.innerHTML.match(/<h3>/g).length;
    activity.entries = [{agent_identity: 'test-agent', timestamp: '2026-09-24T12:03:30Z', tool: 'save_memory', outcome: 'stored', request: {arguments: {}},
      result: {count: 1, targets: ['20260924/agent-memory-' + 'a'.repeat(64) + '/120330_1/note.txt']}}];
    const saved = await boot(baseState({...door({listening: true})}), {activity});
    await saved.click({route: 'activity'});
    await saved.click({activityIndex: '0'});
    has(saved.view, 'href="/app/agents/#memories/');
    assert.strictEqual(saved.view.innerHTML.match(/<h3>/g).length, released - 1, 'a saved memory is not listed as released');
  });

  await test('partial activity shows plain counts with a single summary note instead of at-least prefixes', async () => {
    const partial = {
      entries: [
        {agent_identity: 'test-agent', timestamp: '2026-09-24T12:01:30Z', tool: 'save_memory', outcome: 'stored', request: {arguments: {}}, result: {}},
      ],
      counts: {stored: 1, served: 0, refused: 0},
      examination_complete: false,
    };
    const {view, click} = await boot(baseState({...door({listening: true})}), {activity: partial});
    await click({route: 'activity'});
    has(view, 'class="summary-note"');
    lacks(view, 'at least 0');
    lacks(view, '>save_memory<');
    lacks(view, 'used save_memory');
  });

  await test('activity counts only what happened, and says so in one line when nothing did', async () => {
    const entries = [{agent_identity: 'test-agent', timestamp: '2026-09-24T12:01:30Z', tool: 'search', outcome: 'served', request: {arguments: {}}, result: {}}];
    const tallies = (view) => [...view.innerHTML.matchAll(/data-tally="([a-z]+)"/g)].map((m) => m[1]);
    const zeros = {stored: 0, replayed: 0, deleted: 0, served: 0, empty: 0, refused: 0, error: 0, uncertain: 0};
    const some = await boot(baseState({...door({listening: true})}), {activity: {entries, counts: {...zeros, served: 5, empty: 2}, examination_complete: true}});
    await some.click({route: 'activity'});
    assert.deepStrictEqual(tallies(some.view), ['served', 'empty']);
    has(some.view, '<strong>5</strong> served');
    const one = await boot(baseState({...door({listening: true})}), {activity: {entries, counts: {...zeros, deleted: 1}, examination_complete: true}});
    await one.click({route: 'activity'});
    const two = await boot(baseState({...door({listening: true})}), {activity: {entries, counts: {...zeros, deleted: 2}, examination_complete: true}});
    await two.click({route: 'activity'});
    const tallyWords = (view) => /data-tally="deleted"><strong>\d<\/strong>([^<]*)</.exec(view.innerHTML)[1];
    assert.notStrictEqual(tallyWords(one.view), tallyWords(two.view), 'one and two take their own words');
    const refused = await boot(baseState({...door({listening: true})}), {activity: {entries, counts: {...zeros, served: 5, refused: 1, error: 1}, examination_complete: true}});
    await refused.click({route: 'activity'});
    assert.deepStrictEqual(tallies(refused.view), ['served', 'refused', 'error'], 'a refusal and a failure show when there is one');
    const none = await boot(baseState({...door({listening: true})}), {activity: {entries: [], counts: zeros, examination_complete: true}});
    await none.click({route: 'activity'});
    assert.deepStrictEqual(tallies(none.view), []);
    has(none.view, journalContext({}).JournalI18n.renderEnglish('journal.window.agents.activity.counts.none'));
  });

  await test('connect dialog open pairing states and code door attribute', async () => {
    // 1. None -> auto-mints on picking agent, showing data-code-door="local"
    const s1 = baseState({...door({listening: true}), ...lan({})});
    const {view: v1, click: c1} = await boot(s1);
    await c1({action: 'connect'});
    has(v1, 'data-open-pairing="none"');
    await c1({agent: 'claude-code'});
    has(v1, 'data-code-door="local"');

    // 2. Same door open on server -> does NOT silently replace; shows data-open-pairing="same"
    const liveLocal = {generation: 1, expires_at: '2026-09-24T12:10:00Z', locked: false, door: 'local'};
    const s2 = baseState({
      ...door({listening: true}),
      ...lan({}),
      pairing: liveLocal,
    });
    const {view: v2, click: c2, calls: calls2} = await boot(s2, {journal: {now: '2026-09-24T12:00:00Z', today: '20260924', pairing: liveLocal, connections: []}});
    await c2({action: 'connect'});
    await c2({agent: 'claude-code'});
    has(v2, 'data-open-pairing="same"');
    lacks(v2, 'class="copy-code"');
    assert(!calls2.some(call => call.url === '/app/agents/api/pairing' && call.method === 'POST'), 'never auto-replaces an active unlocked server code');

    // 3. Other door open on server -> data-open-pairing="other"
    await c2({way: 'lan'});
    has(v2, 'data-open-pairing="other"');

    // 4. Stale cached state.pairing where server reports pairing: null -> DOES auto-mint!
    const {view: vStale, click: cStale, calls: callsStale} = await boot(
      baseState({...door({listening: true}), pairing: liveLocal}),
      {journal: {now: '2026-09-24T12:11:00Z', today: '20260924', pairing: null, connections: []}},
    );
    await cStale({action: 'connect'});
    await cStale({agent: 'claude-code'});
    assert(callsStale.some(call => call.url === '/app/agents/api/pairing' && call.method === 'POST'), 'stale cached state.pairing does not block auto-mint once server reports null');
    has(vStale, 'class="copy-code"');

    // 5. Locked pairing on same door -> auto-mints a clean replacement; if POST fails, shows data-open-pairing="locked" and manual fallback
    const lockedLocal = {generation: 1, expires_at: '2026-09-24T12:10:00Z', locked: true, door: 'local'};
    const {view: v3, click: c3, notifications: n3} = await boot(
      baseState({...door({listening: true}), pairing: lockedLocal}),
      {journal: {now: '2026-09-24T12:00:00Z', today: '20260924', pairing: lockedLocal, connections: []}, pairingPostError: Object.assign(new Error('mint failed'), {status: 400, reasonCode: 'pairing_create_failed'})},
    );
    await c3({action: 'connect'});
    await c3({agent: 'claude-code'});
    has(v3, 'data-open-pairing="locked"');
    has(v3, 'data-action="new-code"');
    assert(n3.some(n => /mint failed/.test(n.message || '')), 'auto-mint failure notifies owner');

    // 6. Doorless pairing in state -> auto-mints on agent pick; when POST fails, shows data-open-pairing="doorless"
    const doorless = {generation: 1, expires_at: '2026-09-24T12:10:00Z', locked: true, door: null};
    const {view: v4, click: c4} = await boot(
      baseState({...door({listening: true}), pairing: doorless}),
      {journal: {now: '2026-09-24T12:00:00Z', today: '20260924', pairing: doorless, connections: []}, pairingPostError: new Error('mint failed')},
    );
    await c4({action: 'connect'});
    await c4({agent: 'claude-code'});
    has(v4, 'data-open-pairing="doorless"');

    // 7. Lapsed solstone.me does not offer relay
    const s5 = baseState({
      enabled: true,
      status: 'needs_subscription',
      owner_state: {address: 'k7q2m9xa.solstone.me', status: 'needs_subscription'},
      ...door({listening: true}),
    });
    const {view: v5, click: c5} = await boot(s5);
    await c5({action: 'connect'});
    await c5({agent: 'claude-code'});
    lacks(v5, 'data-way="relay"');
    has(v5, 'data-code-door="local"');

    // 8. Other solstone.me states do not offer relay. on and renewal do.
    const meOffered = new Set(['on', 'renewal_overdue']);
    const meStates = ['offline', 'failed', 'needs_subscription', 'not_accepted', 'update_required', 'account_changed', 'address_not_ready', 'address_refused', 'starting', 'renewal_overdue', 'on'];
    for (const status of meStates) {
      const offered = baseState({
        enabled: true,
        status,
        owner_state: {address: 'k7q2m9xa.solstone.me', status},
        ...door({listening: true}),
      });
      const {view, click} = await boot(offered);
      await click({action: 'connect'});
      await click({agent: 'claude-code'});
      if (meOffered.has(status)) has(view, 'data-way="relay"');
      else lacks(view, 'data-way="relay"');
      has(view, 'data-code-door="local"');
    }
    // 8b. A certificate-account hold shows the journal's own words, never "turning on".
    for (const status of ['update_required', 'account_changed', 'address_not_ready', 'address_refused']) {
      const words = `held words for ${status}`;
      const {view, click} = await boot(baseState({
        enabled: true,
        status,
        owner_state: {address: 'k7q2m9xa.solstone.me', status, detail: words},
        ...door({listening: true}),
      }));
      await click({lane: 'me'});
      has(view, words, status);
      lacks(view, 'turning on', status);
    }
    // 8b'. Only a changed certificate account offers the owner's way back, and only until it is asked.
    for (const status of ['update_required', 'address_not_ready', 'address_refused', 'needs_subscription', 'not_accepted', 'offline', 'on']) {
      const {view, click} = await boot(baseState({
        enabled: true,
        status,
        owner_state: {address: 'k7q2m9xa.solstone.me', status, detail: 'words'},
        ...door({listening: true}),
      }));
      await click({lane: 'me'});
      lacks(view, 'data-action="sme-account-replace"', status);
    }
    {
      const changed = baseState({
        enabled: true,
        status: 'account_changed',
        owner_state: {status: 'account_changed', detail: 'account changed words', next_attempt_at: '2026-09-24T12:05:00Z'},
        sme_account: {replace_pending: false, replaced: null},
        ...door({listening: true}),
      });
      const {view, click, calls} = await boot(changed);
      await click({lane: 'me'});
      has(view, 'account changed words');
      has(view, 'data-action="sme-account-replace"');
      has(view, 'bring my address back');
      lacks(view, 'next check', 'retrying on its own cannot bring the address back');
      changed.sme_account.replace_pending = true;
      await click({action: 'sme-account-replace'});
      assert(calls.some(call => call.url === '/app/agents/api/solstone-me/account/replace' && call.method === 'POST'), 'the click asks the journal');
      has(view, 'data-sme-replace-pending');
      lacks(view, 'data-action="sme-account-replace"', 'no second ask while one is waiting');
    }
    // 8b''. The journal's notice that the address came back, until the owner dismisses it.
    {
      const back = baseState({
        ...ME_ON,
        sme_account: {replace_pending: false, replaced: {address: 'k7q2m9xa.solstone.me', replaced_at: '2026-09-24T12:00:00Z'}},
      });
      const {view, click, calls} = await boot(back);
      has(view, 'data-sme-replaced');
      has(view, 'your solstone.me address k7q2m9xa.solstone.me came back to this journal on ');
      has(view, "if that wasn't you, tell support in the services portal.");
      back.sme_account.replaced = null;
      await click({action: 'dismiss-sme-replaced'});
      assert(calls.some(call => call.url === '/app/agents/api/solstone-me/account/notice/dismiss' && call.method === 'POST'), 'dismiss reaches the journal');
      lacks(view, 'data-sme-replaced');
    }
    // 8c. A failed solstone.me shows the journal's own words, never the transient "keeps trying" copy.
    {
      const words = 'failed words from the journal';
      const {view, click} = await boot(baseState({
        enabled: true,
        status: 'failed',
        owner_state: {status: 'failed', detail: words},
        ...door({listening: true}),
      }));
      await click({lane: 'me'});
      has(view, words);
      lacks(view, 'not reaching it right now');
    }
    for (const [label, localDoor] of [
      ['soon', null],
      ['port', door({listening: false, reason: 'port_in_use'})],
      ['off', door({enabled: false, listening: false, reason: 'disabled'})],
      ['down', door({listening: false, reason: 'not_running'})],
      ['invalid', door({enabled: false, listening: false, reason: 'config_invalid'})],
      ['unreadable', door({listening: false, reason: 'config_unreadable'})],
    ]) {
      const state = localDoor
        ? baseState({...ME_ON, ...localDoor})
        : baseState(ME_ON);
      const {view, click} = await boot(state);
      await click({action: 'connect'});
      await click({agent: 'claude-code'});
      lacks(view, 'data-way="local"', label);
      has(view, 'data-code-door="relay"', label);
    }
    for (const phase of ['waiting', 'needs_subscription', 'error']) {
      const {view, click} = await boot(baseState({enabled: false, ...door({listening: true})}), {enable: {phase}});
      await click({action: 'connect'});
      await click({agent: 'claude-code'});
      lacks(view, 'data-way="relay"', phase);
      has(view, 'data-code-door="local"', phase);
    }
    {
      const {view, click} = await boot(baseState({enabled: false, owner_state: {address: 'k7q2m9xa.solstone.me', status: 'on'}, ...door({listening: true})}));
      await click({action: 'connect'});
      await click({agent: 'claude-code'});
      lacks(view, 'data-way="relay"');
      has(view, 'data-code-door="local"');
    }

    // 9. Response door wins over the requested way. A response with no door has no attribute.
    const mismatch = {code: 'K7Q2M9XA', expires_at: '2026-09-24T12:10:00Z', now: '2026-09-24T12:00:00Z', generation: 1, door: 'local'};
    const {view: vm, click: cm} = await boot(baseState({...door({listening: true}), ...ME_ON}), {pairingResponse: mismatch});
    await cm({action: 'connect'});
    await cm({agent: 'chatgpt'});
    assert(vm.innerHTML.split('class="copy-code"').length === 2, 'plaintext once');
    has(vm, 'data-code-door="local"');
    lacks(vm, 'data-code-door="relay"');
    await cm({agent: 'claude-code'});
    await cm({way: 'local'});
    lacks(vm, 'class="copy-code"');
    has(vm, 'data-open-pairing="same"');

    const omitted = {code: 'K7Q2M9XA', expires_at: '2026-09-24T12:10:00Z', now: '2026-09-24T12:00:00Z', generation: 1};
    const {view: vo, click: co} = await boot(baseState(door({listening: true})), {pairingResponse: omitted});
    await co({action: 'connect'});
    await co({agent: 'claude-code'});
    assert(vo.innerHTML.split('class="copy-code"').length === 2, 'plaintext once without a door');
    lacks(vo, 'data-code-door');

    await co({closeModal: ''});
    lacks(vo, 'class="copy-code"');
    const {view: vc, click: cc} = await boot(baseState(door({listening: true})));
    await cc({action: 'connect'});
    await cc({agent: 'claude-code'});
    has(vc, 'class="copy-code"');
    await cc({closeModal: ''});
    lacks(vc, 'class="copy-code"');
    await cc({action: 'connect'});
    await cc({agent: 'claude-code'});
    lacks(vc, 'class="copy-code"');
    has(vc, 'data-open-pairing="same"');
  });

  const EVERY_DOOR = baseState({...door({listening: true}), ...lan({}), ...ME_ON, ...byo({enabled: true, socket_listening: true, certificate_active: true, dns_verdict: 'admitted', next_action: 'none'})});
  const DOOR_ADDRESS = {local: ADDRESS, lan: LAN_A, relay: 'https://k7q2m9xa.solstone.me/mcp', byo: 'https://journal.example.com/mcp'};
  const WHOLE = {read: {categories: ['transcripts', 'entities'], scope: {kind: 'whole_journal'}}};
  function grant(id, doorName, extra = {}) { return {kind: 'oauth', id, key: `oauth:${id}`, name: 'Tiles', created_at: '2026-09-24T12:01:00Z', permission: WHOLE, door: doorName, ...extra}; }
  function watching(doorName, extra = {}) {
    return {now: '2026-09-24T12:00:05Z', today: '20260924', pairing: {expires_at: '2026-09-24T12:10:00Z', generation: 1, locked: false, door: doorName}, connections: [grant('old', doorName)], ...extra};
  }

  for (const way of ['local', 'lan', 'relay', 'byo']) {
    await test(`the open dialog follows its code to the connection and its first requests (${way})`, async () => {
      const journal = watching(way);
      const activity = {entries: [{timestamp: '2026-09-24T12:01:30Z', tool: 'search', outcome: 'served', request: {arguments: {query: 'standup'}}}], counts: {served: 1}, examination_complete: true};
      const {view, click, calls, tick} = await boot(EVERY_DOOR, {journal, activity});
      await click({action: 'connect'});
      await click({agent: 'claude-code'});
      if (way !== 'local') await click({way});
      await click({action: 'new-code'});
      has(view, 'data-connect-phase="waiting"');
      assert(calls.some(call => call.url === '/app/agents/api/pairing' && call.method === 'GET'), 'the dialog watches right after making the code');
      // A grant that was there before the code, or one at another door, is not this code's.
      journal.pairing = null;
      journal.connections.push(grant('elsewhere', way === 'local' ? 'relay' : 'local'));
      await tick();
      has(view, 'data-connect-phase="entered"');
      lacks(view, 'data-connect-phase="connected"');
      journal.connections.push(grant('new', way));
      await tick();
      has(view, 'data-connect-phase="connected"');
      has(view, `data-connection-door="${way}"`);
      has(view, 'Tiles is connected.');
      lacks(view, 'class="copy-code"', 'the spent code is not shown again');
      const asked = calls.filter(call => call.url.startsWith('/app/agents/api/activity'));
      assert(asked.length && asked.at(-1).url.includes('connection=oauth%3Anew') && asked.at(-1).url.includes('from=20260923'), 'it asks for this connection\'s own requests');
      has(view, 'data-first-request');
      const made = calls.findIndex(call => call.url === '/app/agents/api/pairing' && call.method === 'POST');
      assert(!calls.slice(made).some(call => call.url === '/app/agents/api/state'), 'watching never re-reads the full state');
      // It keeps following while open: what the agent may see is re-read from the stored grant.
      journal.connections = journal.connections.map(item => item.key === 'oauth:new' ? {...item, permission: {read: {categories: ['entities'], scope: {kind: 'facets', ids: ['f1']}}}} : item);
      await tick();
      has(view, 'entities, profile pics in 1 chosen facet');
      const reads = () => calls.filter(call => call.url === '/app/agents/api/state').length;
      const readsBefore = reads();
      await click({closeModal: ''});
      lacks(view, 'data-connect-phase');
      assert(reads() > readsBefore, 'closing refreshes the list of agents');
      const before = calls.length;
      await tick();
      assert(!calls.slice(before).some(call => call.url === '/app/agents/api/pairing' || call.url.startsWith('/app/agents/api/activity')), 'closing stops watching');
    });
  }

  await test('a code that expires, is replaced or gets locked says so in the open dialog, with a new code one click away', async () => {
    for (const [phase, change] of [
      ['expired', journal => { journal.pairing = null; journal.now = '2026-09-24T12:10:01Z'; }],
      ['replaced', journal => { journal.pairing = {...journal.pairing, generation: 2}; }],
      ['locked', journal => { journal.pairing = {...journal.pairing, locked: true}; }],
    ]) {
      const journal = watching('local');
      const made = {code: 'K7Q2M9XA', expires_at: '2026-09-24T12:10:00Z', now: '2026-09-24T12:00:00Z', generation: 1, door: 'local'};
      const {view, click, calls, tick} = await boot(baseState(door({listening: true})), {journal, pairingResponse: made});
      await click({action: 'connect'});
      await click({agent: 'claude-code'});
      await click({action: 'new-code'});
      has(view, 'data-connect-phase="waiting"');
      change(journal);
      await tick();
      has(view, `data-connect-phase="${phase}"`, phase);
      lacks(view, 'class="copy-code"', `${phase}: a code that no longer works is not shown`);
      has(view, 'data-action="new-code"', `${phase}: the way forward is in the dialog`);
      const before = calls.length;
      await tick();
      const watchedAfter = calls.slice(before).some(call => call.url === '/app/agents/api/pairing');
      if (phase === 'expired') {
        // A code used just before it expired can still finish: the dialog keeps following it for a while.
        assert(watchedAfter, 'expired: its agent can still finish, so it is still followed');
        journal.connections.push(grant('late', 'local'));
        await tick();
        has(view, 'data-connect-phase="connected"', 'expired: a late sign-in still shows as connected');
        await click({closeModal: ''});
        await click({action: 'connect'});
        await click({agent: 'claude-code'});
      } else {
        assert(!watchedAfter, `${phase}: a code that opens nothing more is not watched`);
        made.generation = journal.pairing.generation + 1;
        await click({action: 'new-code'});
      }
      has(view, 'class="copy-code"', `${phase}: a new code starts over`);
    }
  });

  await test('an expired code is followed for ten minutes past its expiry, then no longer', async () => {
    const journal = watching('local');
    const {view, click, calls, tick} = await boot(baseState(door({listening: true})), {journal});
    await click({action: 'connect'});
    await click({agent: 'claude-code'});
    await click({action: 'new-code'});
    journal.pairing = null;
    journal.now = '2026-09-24T12:10:01Z';
    await tick();
    has(view, 'data-connect-phase="expired"');
    journal.now = '2026-09-24T12:20:01Z';
    await tick();
    const before = calls.length;
    await tick();
    assert(!calls.slice(before).some(call => call.url === '/app/agents/api/pairing'), 'following ends');
  });

  await test('a code replaced by one made elsewhere says replaced, even when an agent connects with the newer code', async () => {
    const journal = watching('local');
    const {view, click, tick} = await boot(baseState(door({listening: true})), {journal});
    await click({action: 'connect'});
    await click({agent: 'claude-code'});
    await click({action: 'new-code'});
    journal.pairing = {...journal.pairing, generation: 2};
    journal.connections.push(grant('other', 'local', {name: 'Someone else'}));
    await tick();
    has(view, 'data-connect-phase="replaced"');
    lacks(view, 'Someone else is connected.');
  });

  await test('the agents paired before the code are read before it is made', async () => {
    const journal = watching('local');
    const {view, click, calls, tick} = await boot(baseState(door({listening: true})), {journal});
    await click({action: 'connect'});
    await click({agent: 'claude-code'});
    await click({action: 'new-code'});
    const get = calls.findIndex(call => call.url === '/app/agents/api/pairing' && call.method === 'GET');
    const post = calls.findIndex(call => call.url === '/app/agents/api/pairing' && call.method === 'POST');
    assert(get !== -1 && get < post, 'the snapshot comes first');
    has(view, 'class="copy-code"', 'the code shows without waiting for the watch');
    journal.pairing = null;
    await tick();
    lacks(view, 'data-connect-phase="connected"', 'an agent paired before the code is not this one');
  });

  await test('the dialog names the next step for the agent being connected', async () => {
    const {view, click} = await boot(EVERY_DOOR);
    await click({action: 'connect'});
    await click({agent: 'tiles'});
    has(view, 'data-copy="/mcp-auth solstone__journal"');
    await click({agent: 'codex'});
    has(view, `data-copy="codex mcp add journal --url &quot;${ADDRESS}&quot;"`);
    await click({agent: 'gemini-cli'});
    has(view, `data-copy="gemini mcp add --transport http journal &quot;${ADDRESS}&quot;"`);
    has(view, '/mcp auth journal');
    await click({agent: 'grok-build'});
    has(view, `data-copy="grok mcp add --scope project --transport http journal &quot;${ADDRESS}&quot;"`);
    has(view, 'type <code>/mcps</code>');
    await click({agent: 'codex'});
    await click({way: 'lan'});
    has(view, `data-copy="codex mcp add journal --url &quot;${LAN_A}&quot;"`, 'switching route updates the command address');
    await click({agent: 'claude-code'});
    has(view, `data-copy="claude mcp add --transport http journal &quot;${LAN_A}&quot;"`);
    for (const way of ['relay', 'byo']) {
      await click({way});
      has(view, `data-copy="claude mcp add --transport http journal &quot;${DOOR_ADDRESS[way]}&quot;"`);
    }
    await click({agent: 'chatgpt'});
    has(view, 'data-way="relay"');
    has(view, 'data-way="byo"');
    has(view, 'Add custom MCP server');
    await click({way: 'relay'});
    has(view, 'data-copy="k7q2m9xa"');
  });

  await test('capable host turnOn navigates top location and does not call window.open', async () => {
    const {view, click, calls, popups, location} = await boot(baseState(door({listening: true})), {capable: true});
    await click({lane: 'me'});
    await click({action: 'turn-on'});
    assert(calls.some(call => call.url === '/app/agents/api/enable' && call.method === 'POST'));
    assert.strictEqual(popups.length, 0, 'capable host does not open popups');
    assert.strictEqual(location.assigned, 'https://services.example/consent');
    has(view, 'waiting for you to approve solstone.me in the services portal.');
    has(view, 'data-solstone-outside', 'approve link has data-solstone-outside attribute');
  });

  await test('clicking rendered approve anchor assigns portal url on capable host and does not open window', async () => {
    const approveAnchor = {
      tagName: 'A',
      dataset: { solstoneOutside: '' },
      getAttribute(name) {
        if (name === 'href') return 'https://services.example/consent';
        if (name === 'data-solstone-outside') return '';
        return null;
      },
      closest(selector) {
        if (selector === 'a[data-solstone-outside]') return this;
        if (selector === '.modal-card') return null;
        return this;
      },
    };

    // 1. Browser mode
    const browserSession = await boot(baseState(door({listening: true})), {capable: false});
    let defaultPrevented = false;
    for (const listener of browserSession.view.listeners.click || []) {
      await listener({ target: approveAnchor, preventDefault() { defaultPrevented = true; } });
    }
    assert.strictEqual(browserSession.location.assigned, null, 'browser mode does not assign location');
    assert.strictEqual(browserSession.popups.length, 0, 'browser mode does not open window');
    assert.strictEqual(defaultPrevented, false, 'browser mode does not prevent default');

    // 2. Capable mode
    const capableSession = await boot(baseState(door({listening: true})), {capable: true});
    defaultPrevented = false;
    for (const listener of capableSession.view.listeners.click || []) {
      await listener({ target: approveAnchor, preventDefault() { defaultPrevented = true; } });
    }
    assert.strictEqual(capableSession.location.assigned, 'https://services.example/consent', 'capable mode assigns portal url');
    assert.strictEqual(capableSession.popups.length, 0, 'capable mode does not open window');
    assert.strictEqual(defaultPrevented, true, 'capable mode prevents default');
  });

  await test('byo relay, dns check, outside check, move notice, and trouble state assertions', async () => {
    // 1. unset lane has a set-it-up action
    const {view, click, calls, fields, notifications} = await boot(baseState({...door({listening: true}), ...byo({hostname: null, caa_record: null})}));
    await click({lane: 'byo'});
    has(view, 'data-action="byo-setup"');

    // 2. saving the address issues PUT /byo then the account POST
    await click({action: 'byo-setup'});
    has(view, 'id="byo-hostname"');
    fields['byo-hostname'].value = 'journal.example.com';
    await click({action: 'byo-save'});
    const putByo = calls.find(c => c.url === '/app/agents/api/byo' && c.method === 'PUT');
    const postAccount = calls.find(c => c.url === '/app/agents/api/byo/account' && c.method === 'POST');
    assert(putByo && putByo.body && putByo.body.hostname === 'journal.example.com');
    assert(postAccount);
    assert(calls.indexOf(putByo) < calls.indexOf(postAccount));

    // 3. the server step issues PUT /byo/relay and POST /byo/relay/check
    fields['byo-relay-address'].value = '203.0.113.10';
    fields['byo-relay-port'].value = '22';
    await click({action: 'byo-relay-save'});
    await click({action: 'byo-relay-check'});
    const putRelay = calls.find(c => c.url === '/app/agents/api/byo/relay' && c.method === 'PUT');
    const checkRelay = calls.find(c => c.url === '/app/agents/api/byo/relay/check' && c.method === 'POST');
    assert(putRelay && putRelay.body && putRelay.body.address === '203.0.113.10' && putRelay.body.port === 22);
    assert(checkRelay);
    assert(calls.indexOf(putRelay) < calls.indexOf(checkRelay));

    // 4. the CAA value read is state.byo.caa_record
    const caaRecord = '0 issue "letsencrypt.org; accounturi=' + BYO_URI + '; validationmethods=tls-alpn-01"';
    const {view: vCaa, click: cCaa, calls: cCaaCalls} = await boot(baseState({...door({listening: true}), ...byo({hostname: 'journal.example.com', account_uri: BYO_URI, caa_record: caaRecord, relay: {address: '203.0.113.10', port: 22, state: 'none'}})}));
    await cCaa({lane: 'byo'});
    has(vCaa, caaRecord.replace(/"/g, '&quot;'));

    // 5. the DNS step calls POST /byo/dns-check
    await cCaa({action: 'byo-dns-check'});
    assert(cCaaCalls.some(c => c.url === '/app/agents/api/byo/dns-check' && c.method === 'POST'));

    // 6. byoReady() triggers one POST /byo/outside-check
    const readyState = baseState({...door({listening: true}), ...byo({hostname: 'journal.example.com', enabled: true, socket_listening: true, certificate_active: true, relay: {address: '203.0.113.10', port: 22, state: 'connected', observed_at: '2026-09-24T12:00:00Z'}})});
    const {calls: cReadyCalls} = await boot(readyState);
    const outsideChecks = cReadyCalls.filter(c => c.url === '/app/agents/api/byo/outside-check' && c.method === 'POST');
    assert.strictEqual(outsideChecks.length, 1);

    // 7. with relay-door connections and relay connected, the move notice lists them and its buttons open the byo connect dialog
    const moveState = baseState({...door({listening: true}), ...ME_ON, ...byo({hostname: 'journal.example.com', enabled: true, socket_listening: true, certificate_active: true, relay: {address: '203.0.113.10', port: 22, state: 'connected', observed_at: '2026-09-24T12:00:00Z'}}), connections: [connection('oauth', 'ag1', 'Agent One', 'relay')]});
    const {view: vMove, click: cMove} = await boot(moveState);
    has(vMove, 'connect Agent One at your domain');
    await cMove({moveByo: 'ag1'});
    has(vMove, 'aria-label="connect an agent"');

    // 8. any other relay state makes byoReady() false, shows no move notice, and host_key_changed shows the trust-again action
    const hkcState = baseState({...door({listening: true}), ...ME_ON, ...byo({hostname: 'journal.example.com', enabled: true, socket_listening: true, certificate_active: true, relay: {address: '203.0.113.10', port: 22, state: 'host_key_changed', observed_at: '2026-09-24T12:00:00Z'}}), connections: [connection('oauth', 'ag1', 'Agent One', 'relay')]});
    const {view: vHkc, click: cHkc, calls: cHkcCalls} = await boot(hkcState);
    lacks(vHkc, 'connect Agent One at your domain');
    await cHkc({lane: 'byo'});
    has(vHkc, 'trust it again');
    await cHkc({action: 'byo-relay-trust-again'});
    assert(cHkcCalls.some(c => c.url === '/app/agents/api/byo/relay/trust-again' && c.method === 'POST'));

    // 9. notify calls pass message
    fields['byo-hostname'].value = '';
    await click({action: 'byo-save'});
    assert(notifications.some(n => n.title === 'agents' && typeof n.message === 'string' && n.message.length > 0 && n.body === undefined));
  });

  await test('an agent\'s memories: reach one, read it, move it to the trash', async () => {
    const source = 'a3f2'.padEnd(64, '0');
    const earlierSource = '7c1e'.padEnd(64, '0');
    const stream = `agent-memory-${source}`;
    const memory = (segment, content, extra = {}) => ({day: '20261103', stream, segment, created_at: '2026-11-03T16:42:00Z', content, ...extra});
    const claude = {...connection('oauth', 'g1', 'Claude', 'local'), memory_source: source};
    const twin = {...connection('oauth', 'g2', 'Claude', 'relay'), memory_source: 'b'.repeat(64)};
    const rows = [memory('094200_1', 'short answers please'), memory('081500_1', '<b>not markup</b>'), memory('071500_1', 'third'), memory('061500_1', 'fourth')];
    const memories = () => ({
      agents: [{source, count: 4, latest_at: '2026-11-03T16:42:00Z', label: 'Claude'}, {source: earlierSource, count: 2, latest_at: '2026-10-02T16:42:00Z', label: 'Older Claude'}],
      pages: {[source]: [{memories: rows, next: null, complete: true}], [earlierSource]: [{memories: [memory('101500_1', 'kept from before', {stream: `agent-memory-${earlierSource}`})], next: null, complete: true}]},
    });
    const state = () => baseState({...door({listening: true}), connections: [claude, twin]});

    // Two agents with one name read differently, and a past agent keeps a row.
    const {view: list, click: clickList} = await boot(state(), {memories: memories()});
    has(list, ' · a3f2');
    has(list, ' · bbbb');
    has(list, 'class="mems"');
    has(list, 'data-memories="' + earlierSource + '"');
    await clickList({memories: earlierSource});
    has(list, 'kept from before');
    has(list, 'data-memory-delete');
    lacks(list, 'data-save-permission');

    // The agent's page shows the latest three and the way to the rest; the text is never markup.
    const {view, click, calls, notifications} = await boot(state(), {memories: memories()});
    await click({connection: 'oauth:g1'});
    has(view, 'short answers please');
    has(view, '&lt;b&gt;not markup&lt;/b&gt;');
    lacks(view, '<b>not markup</b>');
    lacks(view, 'fourth');
    has(view, 'data-memories="' + source + '"');
    await click({memories: source});
    has(view, 'fourth');

    // Delete opens one dialog with three buttons; move to trash goes through the one segment
    // delete, and the row leaves the list at once.
    const place = `20261103/${stream}/094200_1`;
    await click({memoryDelete: place});
    has(view, `aria-label="${escText(TRASH_COPY.move.title)}"`);
    has(view, 'data-memory-step="move"');
    has(view, 'data-memory-erase-step="1"');
    has(view, 'data-memory-confirm="1"');
    has(view, '<button class="btn" data-close-modal>');
    assert.strictEqual(view.focused, '[data-memory-confirm]', 'the reversible act takes the focus');
    assert(!calls.some(call => call.method === 'DELETE'), 'nothing is deleted before the owner confirms');
    await click({memoryConfirm: '1'});
    const deleted = calls.find(call => call.method === 'DELETE');
    assert.strictEqual(deleted.url, `/app/transcripts/api/segment/20261103/${stream}/094200_1`, 'the delete names the memory\'s segment');
    assert.strictEqual(deleted.body, undefined, 'move to trash asks for no erase');
    lacks(view, 'short answers please');
    lacks(view, 'class="modal"');
    has(view, '&lt;b&gt;not markup&lt;/b&gt;');
    assert.strictEqual(notifications.at(-1).title, TRASH_COPY.receipt.moved.title);
  });

  await test('an agent\'s memory: erase now has its own step, back returns, and Escape closes', async () => {
    const source = 'a3f2'.padEnd(64, '0');
    const stream = `agent-memory-${source}`;
    const claude = {...connection('oauth', 'g1', 'Claude', 'local'), memory_source: source};
    const agents = [{source, count: 1, latest_at: '2026-11-03T16:42:00Z', label: 'Claude'}];
    const page = {memories: [{day: '20261103', stream, segment: '094200_1', created_at: '2026-11-03T16:42:00Z', content: 'erase me'}], next: null, complete: true};
    const place = `20261103/${stream}/094200_1`;
    const {view, click, calls, keydown, notifications} = await boot(baseState({...door({listening: true}), connections: [claude]}), {
      memories: {agents, pages: {[source]: [page]}},
      deleteAnswer: () => ({success: true, deleted: '094200_1', erased: true}),
    });
    await click({memories: source});
    await click({memoryDelete: place});
    await click({memoryEraseStep: '1'});
    has(view, `aria-label="${escText(TRASH_COPY.erase.title)}"`);
    has(view, 'modal-card trash-erase');
    has(view, 'data-memory-step="erase"');
    has(view, escText(TRASH_COPY.erase.reach));
    has(view, escText(TRASH_COPY.erase.agentRead));
    has(view, 'data-memory-back="1"');
    has(view, 'data-memory-erase="1"');
    lacks(view, 'data-memory-confirm');
    assert.strictEqual(view.focused, '[data-memory-back]');
    await click({memoryBack: '1'});
    has(view, 'data-memory-step="move"');
    assert.strictEqual(view.focused, '[data-memory-erase-step]');
    await click({memoryEraseStep: '1'});
    await keydown('Escape');
    lacks(view, 'class="modal"');
    assert(!calls.some(call => call.method === 'DELETE'), 'stepping and closing delete nothing');
    has(view, 'erase me');

    await click({memoryDelete: place});
    has(view, 'data-memory-step="move"', 'a new delete starts on the first step');
    await click({memoryEraseStep: '1'});
    await click({memoryErase: '1'});
    assert.deepStrictEqual(calls.find(call => call.method === 'DELETE').body, {erase: true, backups: false});
    lacks(view, 'erase me');
    assert.strictEqual(notifications.at(-1).title, TRASH_COPY.receipt.erased.title);
  });

  await test('an agent\'s memory: every answer has its own receipt, and recover reads the page again', async () => {
    const source = 'a3f2'.padEnd(64, '0');
    const stream = `agent-memory-${source}`;
    const claude = {...connection('oauth', 'g1', 'Claude', 'local'), memory_source: source};
    const agents = [{source, count: 1, latest_at: '2026-11-03T16:42:00Z', label: 'Claude'}];
    const page = {memories: [{day: '20261103', stream, segment: '094200_1', created_at: '2026-11-03T16:42:00Z', content: 'kept or not'}], next: null, complete: true};
    const place = `20261103/${stream}/094200_1`;
    // Refused before anything moved, in the journal's words.
    const refused = () => { throw Object.assign(new Error('held, and nothing was deleted'), {status: 409, reasonCode: 'segment_delete_held'}); };
    const broken = () => { throw Object.assign(new Error('later work failed'), {status: 500}); };
    const silent = () => { throw new TypeError('Failed to fetch'); };
    const unreadable = () => { throw Object.assign(new Error('Malformed server response'), {status: 200, cause: 'parse'}); };
    const run = async ({deleteAnswer, recoverAnswer, erase = false, journalClock}) => {
      const booted = await boot(baseState({...door({listening: true}), connections: [claude]}), {memories: {agents, pages: {[source]: [page]}}, deleteAnswer, recoverAnswer, journalClock});
      await booted.click({memories: source});
      await booted.click({memoryDelete: place});
      if (erase) { await booted.click({memoryEraseStep: '1'}); await booted.click({memoryErase: '1'}); }
      else await booted.click({memoryConfirm: '1'});
      return booted;
    };
    const check = (notice, kind, {settled = false, buttons = [], date = '', message} = {}) => {
      const copy = TRASH_COPY.receipt[kind];
      assert.strictEqual(notice.app, 'agents', kind);
      assert.strictEqual(notice.title, copy.title, kind);
      assert.strictEqual(notice.message, kind === 'moved' && date ? `erases ${date} unless you recover it.` : message ?? copy.message, kind);
      assert.strictEqual(notice.autoDismiss, settled ? 10000 : undefined, `${kind}: only a settled receipt dismisses itself`);
      assert.deepStrictEqual([...notice.buttons].map(button => button.label), buttons, kind);
    };

    // Moved: dated on the journal's clock (noon UTC on the 10th is the 11th in Auckland), with recover and open trash.
    const moved = await run({journalClock: seededJournalClock('Pacific/Auckland')});
    check(moved.notifications.at(-1), 'moved', {settled: true, date: 'day-20261111', buttons: [TRASH_COPY.buttons.recover, TRASH_COPY.buttons.openTrash]});
    lacks(moved.view, 'kept or not');
    moved.notifications.at(-1).buttons[1].onClick();
    assert.strictEqual(moved.location.assigned, '/app/settings#trash');
    const reads = moved.calls.filter(call => call.url === `/app/agents/api/memories/${source}`).length;
    await moved.notifications.at(-1).buttons[0].onClick();
    await settle();
    assert.deepStrictEqual(moved.calls.find(call => call.url === '/app/settings/api/trash/recover').body, {ids: ['trash-1'], page: 'agents'});
    assert(moved.calls.filter(call => call.url === `/app/agents/api/memories/${source}`).length > reads, 'recover reads the memory\'s page again');
    has(moved.view, 'kept or not');
    check(moved.notifications.at(-1), 'recovered', {settled: true});

    // Recover that didn't work, or got no answer.
    const openTrash = [TRASH_COPY.buttons.openTrash];
    const unsettled = journalContext({}).JournalI18n.renderEnglish('journal.window.shared.write.unconfirmed');
    for (const [recoverAnswer, kind, message] of [
      [ids => ({done: [], failed: [{id: ids[0], reason: 'synthetic reason'}]}), 'recoverFailed', 'synthetic reason'],
      [ids => ({done: [], failed: [{id: ids[0], reason: 'a_code', detail: {code: 'a_code'}}]}), 'recoverFailed'],
      [broken, 'noAnswerRecover', unsettled],
      [silent, 'noAnswerRecover', unsettled],
    ]) {
      const booted = await run({recoverAnswer});
      await booted.notifications.at(-1).buttons[0].onClick();
      await settle();
      check(booted.notifications.at(-1), kind, {buttons: openTrash, message});
      lacks(booted.view, 'kept or not');
    }

    // Each answer to the delete itself; the row leaves only when the journal changed.
    for (const [deleteAnswer, erase, kind, gone, buttons, message] of [
      [() => ({success: true, deleted: '094200_1', erased: false, erase_failed: true, trash: {id: 'trash-1', erase_at: '2026-11-10T12:00:00Z'}}), true, 'eraseFailed', true, [TRASH_COPY.buttons.openTrash]],
      [refused, false, 'moveRefused', false, [], 'held, and nothing was deleted'],
      [refused, true, 'eraseRefused', false, [], 'held, and nothing was deleted'],
      [silent, false, 'noAnswerMove', false, openTrash, unsettled],
      [silent, true, 'noAnswerErase', false, openTrash, unsettled],
      [unreadable, false, 'noAnswerMove', false, openTrash, unsettled],
      [broken, false, 'noAnswerMove', false, openTrash, unsettled],
    ]) {
      const booted = await run({deleteAnswer, erase});
      check(booted.notifications.at(-1), kind, {buttons, message});
      (gone ? lacks : has)(booted.view, 'kept or not', `${kind}: the row leaves only when the journal changed`);
    }
  });

  await test('an agent\'s memories: cancel in the dialog keeps it, trouble says so, a link finds it', async () => {
    const source = 'a3f2'.padEnd(64, '0');
    const stream = `agent-memory-${source}`;
    const memory = (segment, content, extra = {}) => ({day: '20261103', stream, segment, created_at: '2026-11-03T16:42:00Z', content, ...extra});
    const claude = {...connection('oauth', 'g1', 'Claude', 'local'), memory_source: source};
    const state = () => baseState({...door({listening: true}), connections: [claude]});
    const agents = [{source, count: 3, latest_at: '2026-11-03T16:42:00Z', label: 'Claude'}];
    const page = {memories: [memory('094200_1', 'keep me'), {day: '20261103', stream, segment: '081500_1', unreadable: true}], next: {day: '20261103', segment: '081500_1'}, complete: true};
    const older = {after: '081500_1', memories: [memory('071500_1', 'found further back')], next: null, complete: true};
    const place = `20261103/${stream}/094200_1`;

    // Cancel in the dialog keeps the memory and asks nothing of the journal.
    const {view, click, calls} = await boot(state(), {memories: {agents, pages: {[source]: [page, older]}}});
    await click({memories: source});
    has(view, 'data-memories-partial');
    has(view, 'mem bad');
    has(view, `data-memory-delete="20261103/${stream}/081500_1"`);
    has(view, 'data-memories-older');
    await click({memoryDelete: place});
    await click({closeModal: ''});
    assert(!calls.some(call => call.method === 'DELETE'), 'cancel deletes nothing');
    lacks(view, 'class="modal"');
    has(view, 'keep me');

    // A page that can't be read says so and offers another try.
    const {view: failed, click: clickFailed} = await boot(state(), {memories: {agents, failPage: true}});
    await clickFailed({connection: 'oauth:g1'});
    has(failed, 'data-memories-failed');
    has(failed, `data-memories-retry="${source}"`);

    // A link reads on until it reaches its memory, and a stale link says the memory is gone.
    const {view: linked} = await boot(state(), {memories: {agents, pages: {[source]: [page, older]}}, hash: `#memories/${source}/20261103/071500_1`});
    await settle();
    has(linked, 'found further back');
    has(linked, 'mem here');
    const {view: stale} = await boot(state(), {memories: {agents, pages: {[source]: [page, older]}}, hash: `#memories/${source}/20261103/000000_1`});
    await settle();
    has(stale, 'data-memory-gone');

    // A link into a read that failed never claims the memory is gone.
    const {view: unread} = await boot(state(), {memories: {agents, failPage: true}, hash: `#memories/${source}/20261103/071500_1`});
    await settle();
    has(unread, 'data-memories-failed');
    lacks(unread, 'data-memory-gone');
    lacks(unread, 'data-memories-none');

    // A read that came back incomplete and empty doesn't say the agent saved nothing.
    const partial = {[source]: [{memories: [], next: null, complete: false}]};
    const {view: thin, click: clickThin} = await boot(state(), {memories: {agents, pages: partial}});
    await clickThin({memories: source});
    has(thin, 'data-memories-partial');
    lacks(thin, 'data-memories-none');

    // An activity entry that released a memory links to that memory, not to a day that doesn't list it.
    const recalled = {entries: [{day: '20261103', segment: 's', timestamp: '2026-11-03T16:42:00Z', connection: claude.key, agent_identity: 'Claude', tool: 'recall_memory', request: {arguments: {}}, outcome: 'served', result: {targets: [`20261103/${stream}/094200_1/note.txt`]}}], counts: {served: 1}, examination_complete: true};
    const entry = await boot(state(), {memories: {agents}, activity: recalled});
    await entry.click({route: 'activity'});
    await entry.click({activityIndex: '0'});
    has(entry.view, `/app/agents/#memories/${source}/20261103/094200_1`);

    // Only a paired agent can be connected again from its page.
    const key = {...connection('bearer', 'k1', 'Script', null), memory_source: 'c'.repeat(64)};
    const paired = await boot(baseState({...door({listening: true}), connections: [claude, key]}), {memories: {agents: []}});
    await paired.click({connection: 'oauth:g1'});
    has(paired.view, 'data-again="oauth:g1"');
    await paired.click({connection: 'bearer:k1'});
    lacks(paired.view, 'data-again=');
  });

  await test('places precision shows honest legacy tier, defaults new places to exact locations, and hides options when places is off', async () => {
    const legacy = {...connection('oauth', 'g-legacy', 'Legacy', 'local'), permission: {read: {categories: ['transcripts', 'places'], scope: {kind: 'whole_journal'}}}};
    const approx = {...connection('oauth', 'g-approx', 'Approx', 'local'), permission: {read: {categories: ['transcripts', 'places', 'places_approx'], scope: {kind: 'whole_journal'}}}};
    const full = {...connection('oauth', 'g-full', 'Full', 'local'), permission: {read: {categories: ['transcripts', 'places', 'places_full'], scope: {kind: 'whole_journal'}}}};
    const none = {...connection('oauth', 'g-none', 'NoPlaces', 'local'), permission: {read: {categories: ['transcripts'], scope: {kind: 'whole_journal'}}}};
    const {view, click} = await boot(baseState({...door({listening: true}), connections: [legacy, approx, full, none]}));
    has(view, 'places (names only)');
    has(view, 'places (~1 km areas)');
    has(view, 'places (exact locations)');
    lacks(view, 'places_approx');
    lacks(view, 'places_full');

    // Legacy bare places pre-selects names only and shows the precision group.
    await click({connection: 'oauth:g-legacy'});
    has(view, 'name="places_precision" value="names" checked');
    lacks(view, 'id="places-precision-field" role="radiogroup" aria-label="location detail when places is on" style="padding-left:26px" class="hidden"');

    // Explicit approx pre-selects approx.
    await click({route: 'home'});
    await click({connection: 'oauth:g-approx'});
    has(view, 'name="places_precision" value="approx" checked');

    // Connection without places hides the radio group and pre-selects full for when the owner ticks places.
    await click({route: 'home'});
    await click({connection: 'oauth:g-none'});
    has(view, 'id="places-precision-field"');
    has(view, 'class="hidden"');
    has(view, 'name="places_precision" value="full" checked');
  });

  await test('grounded example questions filter by journal_kinds, scope, categories, places precision, and zero-request state', async () => {
    const ideaIds = targetView => [...targetView.innerHTML.matchAll(/data-agent-idea="([^"]+)"/g)].map(m => m[1]);
    const allKinds = {
      has_transcripts: true,
      transcript_days_7_plus: true,
      has_summaries: true,
      has_entities: true,
      has_places: true,
      has_photos: true,
    };
    const emptyKinds = {
      has_transcripts: false,
      transcript_days_7_plus: false,
      has_summaries: false,
      has_entities: false,
      has_places: false,
      has_photos: false,
    };

    const richWhole = {
      ...connection('oauth', 'g-rich', 'Claude', 'local'),
      requests_this_week: 0,
      permission: {read: {categories: ['transcripts', 'facets', 'entities', 'places', 'places_full', 'photos'], scope: {kind: 'whole_journal'}}},
    };
    const activeWeek = {
      ...richWhole,
      id: 'g-busy',
      key: 'oauth:g-busy',
      name: 'BusyAgent',
      requests_this_week: 3,
    };
    const pausedZero = {
      ...richWhole,
      id: 'g-paused',
      key: 'oauth:g-paused',
      name: 'PausedAgent',
      paused: {by: 'owner', since: '2026-11-01T00:00:00Z'},
    };

    // Rich whole-journal connection caps at 3 and suppresses entities-only when people-circles qualifies.
    const rich = await boot(baseState({...door({listening: true}), journal_kinds: allKinds, connections: [richWhole, activeWeek, pausedZero]}));
    await rich.click({connection: 'oauth:g-rich'});
    has(rich.view, 'data-agent-ideas="page"');
    assert.deepStrictEqual(ideaIds(rich.view), ['chapter', 'people-circles', 'places-map']);

    // Copy button writes exact catalog prompt text to clipboard and updates button state.
    const chapterPrompt = runWithJournalCatalog("window.JournalI18n.render('journal.window.agents.ideas.prompt.chapter')");
    const copiedLabel = runWithJournalCatalog("window.JournalI18n.render('journal.window.agents.visible.text.copied')");
    has(rich.view, `data-copy="${escText(chapterPrompt)}"`);
    const copyBtn = await rich.click({copy: chapterPrompt});
    assert.deepStrictEqual(rich.copied, [chapterPrompt]);
    assert.strictEqual(copyBtn.textContent, copiedLabel);

    // Non-zero requests_this_week omits the ideas section on the connection page.
    await rich.click({route: 'home'});
    await rich.click({connection: 'oauth:g-busy'});
    lacks(rich.view, 'data-agent-ideas=');

    // Paused connection omits the ideas section.
    await rich.click({route: 'home'});
    await rich.click({connection: 'oauth:g-paused'});
    lacks(rich.view, 'data-agent-ideas=');

    // Without summaries, chapter & people-circles drop out so entities, places, and photos surface.
    const noSummaries = await boot(baseState({
      ...door({listening: true}),
      journal_kinds: {...allKinds, has_summaries: false},
      connections: [
        {...richWhole, id: 'g-approx', key: 'oauth:g-approx', permission: {read: {categories: ['transcripts', 'facets', 'entities', 'places', 'places_approx', 'photos'], scope: {kind: 'whole_journal'}}}},
        {...richWhole, id: 'g-names', key: 'oauth:g-names', permission: {read: {categories: ['entities', 'places', 'places_names'], scope: {kind: 'whole_journal'}}}},
        {...richWhole, id: 'g-bare-places', key: 'oauth:g-bare-places', permission: {read: {categories: ['places'], scope: {kind: 'whole_journal'}}}},
      ],
    }));
    await noSummaries.click({connection: 'oauth:g-approx'});
    assert.deepStrictEqual(ideaIds(noSummaries.view), ['entities', 'places-map', 'photos']);
    await noSummaries.click({route: 'home'});
    await noSummaries.click({connection: 'oauth:g-names'});
    assert.deepStrictEqual(ideaIds(noSummaries.view), ['entities', 'places-list']);
    await noSummaries.click({route: 'home'});
    await noSummaries.click({connection: 'oauth:g-bare-places'});
    assert.deepStrictEqual(ideaIds(noSummaries.view), ['places-list']);

    // Facets scope allows only entities when scope.ids is non-empty, and omits everything when scope.ids is empty.
    const facetScoped = await boot(baseState({
      ...door({listening: true}),
      journal_kinds: allKinds,
      facets: [{id: 'f1', name: 'work', title: 'Work', color: '#e07a3a'}],
      connections: [
        {...richWhole, id: 'g-facet', key: 'oauth:g-facet', permission: {read: {categories: ['transcripts', 'facets', 'entities', 'places', 'photos'], scope: {kind: 'facets', ids: ['f1']}}}},
        {...richWhole, id: 'g-empty-facet', key: 'oauth:g-empty-facet', permission: {read: {categories: ['entities', 'transcripts'], scope: {kind: 'facets', ids: []}}}},
      ],
    }));
    await facetScoped.click({connection: 'oauth:g-facet'});
    assert.deepStrictEqual(ideaIds(facetScoped.view), ['entities']);
    await facetScoped.click({route: 'home'});
    await facetScoped.click({connection: 'oauth:g-empty-facet'});
    lacks(facetScoped.view, 'data-agent-ideas=');

    // Fresh journal fallback triggers only when 1-5 yield 0, has_transcripts is true, and whole_journal + transcripts are granted.
    const fresh = await boot(baseState({
      ...door({listening: true}),
      journal_kinds: {...emptyKinds, has_transcripts: true},
      connections: [
        {...richWhole, id: 'g-fresh-tx', key: 'oauth:g-fresh-tx', permission: {read: {categories: ['transcripts'], scope: {kind: 'whole_journal'}}}},
        {...richWhole, id: 'g-fresh-no-tx', key: 'oauth:g-fresh-no-tx', permission: {read: {categories: ['photos'], scope: {kind: 'whole_journal'}}}},
      ],
    }));
    await fresh.click({connection: 'oauth:g-fresh-tx'});
    assert.deepStrictEqual(ideaIds(fresh.view), ['today']);
    await fresh.click({route: 'home'});
    await fresh.click({connection: 'oauth:g-fresh-no-tx'});
    lacks(fresh.view, 'data-agent-ideas=');

    // Completely empty journal (has_transcripts: false) omits the ideas section even when transcripts are granted.
    const emptyJournal = await boot(baseState({
      ...door({listening: true}),
      journal_kinds: emptyKinds,
      connections: [
        {...richWhole, id: 'g-empty-tx', key: 'oauth:g-empty-tx', permission: {read: {categories: ['transcripts'], scope: {kind: 'whole_journal'}}}},
      ],
    }));
    await emptyJournal.click({connection: 'oauth:g-empty-tx'});
    lacks(emptyJournal.view, 'data-agent-ideas=');

    // Post-pairing connectedDialog shows ideas while requests is empty and hides them once a request arrives.
    let dynamicEntries = [];
    const watched = {now: '2026-09-24T12:00:00Z', today: '20260924', pairing: null, connections: []};
    const dialogBoot = await boot(
      baseState({...door({listening: true}), journal_kinds: {...emptyKinds, has_photos: true}}),
      {journal: watched, activity: {entries: [], counts: {}, examination_complete: true}},
    );
    await dialogBoot.click({action: 'connect'});
    await dialogBoot.click({agent: 'codex'});
    watched.pairing = null;
    watched.connections = [{
      kind: 'oauth',
      id: 'g-paired',
      key: 'oauth:g-paired',
      name: 'Codex',
      door: 'local',
      created_at: '2026-09-24T12:01:00Z',
      paired_at: '2026-09-24T12:01:00Z',
      permission: {read: {categories: ['photos', 'transcripts'], scope: {kind: 'whole_journal'}}},
    }];
    await dialogBoot.tick();
    has(dialogBoot.view, 'data-agent-ideas="dialog"');
    assert.deepStrictEqual(ideaIds(dialogBoot.view), ['photos']);
    dynamicEntries = [{day: '20260924', segment: 's', timestamp: '2026-09-24T12:02:00Z', connection: 'oauth:g-paired', agent_identity: 'Codex', tool: 'search', request: {arguments: {query: 'trip'}}, outcome: 'served'}];
    // Update the stubbed activity response via a second boot check with a recorded first request.
    const dialogWithReq = await boot(
      baseState({...door({listening: true}), journal_kinds: {...emptyKinds, has_photos: true}}),
      {journal: {now: '2026-09-24T12:00:00Z', today: '20260924', pairing: null, connections: []}, activity: {entries: dynamicEntries, counts: {served: 1}, examination_complete: true}},
    );
    await dialogWithReq.click({action: 'connect'});
    await dialogWithReq.click({agent: 'codex'});
    dialogWithReq.journal.pairing = null;
    dialogWithReq.journal.connections = watched.connections;
    await dialogWithReq.tick();
    has(dialogWithReq.view, 'data-first-request');
    lacks(dialogWithReq.view, 'data-agent-ideas=');
  });

  await test('tiles-dev gates the Tiles (tiles.run) relabel and single tiles permission control without breaking reconnect lookup', async () => {
    const conn = {
      kind: 'oauth',
      id: 'g-tiles-1',
      key: 'oauth:g-tiles-1',
      name: 'Tiles',
      door: 'local',
      created_at: '2026-09-24T12:01:00Z',
      suggestions_enabled: true,
      pending_suggestions: 0,
      permission: {read: {categories: ['transcripts'], scope: {kind: 'whole_journal'}}},
    };
    const offBoot = await boot(baseState({...door({listening: true}), connections: [conn]}));
    await offBoot.click({action: 'connect'});
    has(offBoot.view, 'data-agent="tiles">Tiles<');
    lacks(offBoot.view, 'Tiles (tiles.run)');
    await offBoot.click({closeModal: ''});
    await offBoot.click({connection: 'oauth:g-tiles-1'});
    lacks(offBoot.view, 'data-tile-suggestions-card');
    lacks(offBoot.view, 'data-tiles-permission-group');

    for (const flag of [{}, {tiles_enabled: false}]) {
      const viewer = await boot(baseState({...door({listening: true}), ...flag,
        connections: [{...conn, pending_tile_suggestions: 2, tiles: true}]}), {apps: [{name: 'tiles'}]});
      lacks(viewer.view, 'data-tile-suggestions-link');
      await viewer.click({action: 'connect'});
      has(viewer.view, 'data-agent="tiles">Tiles (tiles.run)<');
      await viewer.click({closeModal: ''});
      await viewer.click({connection: 'oauth:g-tiles-1'});
      lacks(viewer.view, 'data-tile-suggestions-card');
      lacks(viewer.view, 'data-tile-suggestions-switch');
      lacks(viewer.view, 'data-tiles-permission-group');
      assert(!viewer.calls.some(c => c.url.endsWith('/tile-suggestions')));
    }
    const onBoot = await boot(baseState({
      ...door({listening: true}),
      tiles_enabled: true,
      connections: [{...conn, tiles: true, pending_tile_suggestions: 2}],
    }));
    has(onBoot.view, 'data-tile-suggestions-link="oauth:g-tiles-1"');
    await onBoot.click({action: 'connect'});
    has(onBoot.view, 'data-agent="tiles">Tiles (tiles.run)<');
    await onBoot.click({agent: 'tiles'});
    has(onBoot.view, 'tiles.run');
    await onBoot.click({closeModal: ''});
    await onBoot.click({connection: 'oauth:g-tiles-1'});
    // Single tiles permission checkbox replaces the old per-connection switch;
    // the suggestions card appears only to link to pending suggestions.
    has(onBoot.view, 'data-tiles-permission-group');
    has(onBoot.view, 'data-tile-suggestions-card');
    lacks(onBoot.view, 'data-tile-suggestions-switch');
    // Existing OAuth connection named "Tiles" still matches the "tiles" radio on reconnect.
    await onBoot.click({again: 'oauth:g-tiles-1'});
    has(onBoot.view, 'aria-checked="true" data-agent="tiles"');
    await onBoot.click({closeModal: ''});
    assert(!onBoot.calls.some(c => c.url.endsWith('/tile-suggestions')));

    // Connect dialog treats a tiles-only connection as ready, uses "access" framing,
    // and updates when tiles flips in the watch poll.
    const renderKey = key => journalContext({}).JournalI18n.renderEnglish(key);
    const tilesConn = {
      kind: 'oauth',
      id: 'g-tiles-only',
      key: 'oauth:g-tiles-only',
      name: 'Tile Helper',
      door: 'local',
      created_at: '2026-09-24T12:02:00Z',
      permission: null,
      tiles: true,
      pending_tile_suggestions: 0,
    };
    const watchDlg = await boot(baseState({
      ...door({listening: true}),
      tiles_enabled: true,
      connections: [],
    }), {journal: {now: '2026-09-24T12:01:00Z', today: '20260924', pairing: null, connections: []}});
    await watchDlg.click({action: 'connect'});
    await watchDlg.click({agent: 'codex'});
    watchDlg.journal.pairing = null;
    watchDlg.journal.connections = [tilesConn];
    await watchDlg.tick();
    has(watchDlg.view, 'data-connect-phase="connected"');
    has(watchDlg.view, renderKey('journal.window.agents.tiles.permission.summary'));
    has(watchDlg.view, renderKey('journal.window.agents.visible.text.access'));
    lacks(watchDlg.view, renderKey('journal.window.agents.window.explanation.nothing.until.you.choose'));
    // Flipping tiles to false in watch triggers a rerender (watchKey tracks tiles).
    watchDlg.journal.connections = [{...tilesConn, tiles: false}];
    await watchDlg.tick();
    lacks(watchDlg.view, renderKey('journal.window.agents.tiles.permission.summary'));
    has(watchDlg.view, renderKey('journal.window.agents.status.text.checking'));
    // Adding a read permission with tiles: true shows both; dropping tiles drops only the tiles fragment.
    watchDlg.journal.connections = [{...tilesConn, permission: {read: {categories: ['transcripts'], scope: {kind: 'whole_journal'}}}, tiles: true}];
    await watchDlg.tick();
    has(watchDlg.view, renderKey('journal.window.agents.tiles.permission.summary'));
    watchDlg.journal.connections = [{...tilesConn, permission: {read: {categories: ['transcripts'], scope: {kind: 'whole_journal'}}}, tiles: false}];
    await watchDlg.tick();
    lacks(watchDlg.view, renderKey('journal.window.agents.tiles.permission.summary'));
  });

  await test('agents-on-top hierarchy, solstone.me short address + pairing cue, remote-viewer locality, and inline setup prompts', async () => {
    const renderKey = key => journalContext({}).JournalI18n.renderEnglish(key);
    // 1. Same computer: your agents comes before .lanes, .seg3 renders with no [data-own-minimized].
    const localBoot = await boot(baseState({viewer_on_journal_computer: true, ...door({listening: true}), ...ME_ON, connections: [connection('oauth', 'l1', 'Local CLI', 'local')]}));
    const h = localBoot.view.innerHTML;
    assert(h.indexOf('data-agents-heading') < h.indexOf('class="lanes"'), 'your agents renders before transport lanes');
    has(localBoot.view, 'class="seg3"');
    lacks(localBoot.view, 'data-own-minimized');
    has(localBoot.view, `Local CLI<span class="chip">${renderKey('journal.window.agents.connection.this.device')}</span>`);
    await localBoot.click({lane: 'me'});
    has(localBoot.view, 'data-copy="k7q2m9xa"');
    has(localBoot.view, 'data-copy="https://k7q2m9xa.solstone.me/mcp"');
    has(localBoot.view, 'data-me-pairing-cue');

    // 2. Remote viewer: defaults to solstone.me, minimizes your own, uses remote status + remote chip, no "this device" chip.
    const remoteBoot = await boot(baseState({
      viewer_on_journal_computer: false,
      ...door({listening: true}),
      ...lan({}),
      ...ME_ON,
      connections: [connection('oauth', 'l1', 'Local CLI', 'local')],
    }));
    has(remoteBoot.view, 'class="seg2"');
    has(remoteBoot.view, 'data-own-minimized');
    lacks(remoteBoot.view, 'data-own-minimized open', 'minimized closed by default without port conflict');
    has(remoteBoot.view, renderKey('journal.window.agents.own.minimized.note'));
    has(remoteBoot.view, renderKey('journal.window.agents.status.remote.local.and.me'));
    has(remoteBoot.view, `Local CLI<span class="chip">${renderKey('journal.window.agents.connection.journals.computer')}</span>`);
    has(remoteBoot.view, 'data-copy="k7q2m9xa"', 'defaults active lane to solstone.me');
    has(remoteBoot.view, 'agents on your network', 'ownBody/lanBlock remains accessible inside disclosure');

    // 3. Remote viewer with BYO ready and solstone.me off defaults to byo.
    const remoteByo = await boot(baseState({
      viewer_on_journal_computer: false,
      ...door({listening: true}),
      ...byo({enabled: true, dns_verdict: 'admitted', socket_listening: true, certificate_active: true, next_action: 'none'}),
    }));
    has(remoteByo.view, 'aria-selected="true" data-lane="byo"');

    // 4. Remote viewer with local/LAN port conflict auto-opens [data-own-minimized] and uses remote port status.
    const remotePort = await boot(baseState({
      viewer_on_journal_computer: false,
      ...door({listening: false, reason: 'port_in_use'}),
      ...ME_ON,
    }));
    has(remotePort.view, 'data-own-minimized open');
    has(remotePort.view, renderKey('journal.window.agents.status.remote.local.port'));

    const remoteLanPort = await boot(baseState({
      viewer_on_journal_computer: false,
      ...door({listening: true}),
      ...lan({listening: false, reason: 'port_in_use'}, [{url: LAN_A, listening: false, reason: 'port_in_use'}]),
      ...ME_ON,
    }));
    has(remoteLanPort.view, 'data-own-minimized open');
    has(remoteLanPort.view, renderKey('journal.window.agents.status.remote.lan.port'));

    // 5. Picking ChatGPT when solstone.me is off offers inline modal-turn-on-me; picking Tiles on port_in_use does not say "turn on".
    const offMe = await boot(baseState({...door({listening: true})}));
    await offMe.click({action: 'connect'});
    await offMe.click({agent: 'chatgpt'});
    has(offMe.view, 'data-action="modal-turn-on-me"');

    const portTiles = await boot(baseState({...door({listening: false, reason: 'port_in_use'}), ...ME_ON}));
    await portTiles.click({action: 'connect'});
    await portTiles.click({agent: 'tiles'});
    lacks(portTiles.view, renderKey('journal.window.agents.pair.needs.local'));

    // 6. Picking ChatGPT when solstone.me is lapsed/unavailable shows pair.needs.relay without modal-turn-on-me.
    const lapsedMe = await boot(baseState({
      ...door({listening: true}),
      enabled: true,
      status: 'needs_subscription',
    }));
    await lapsedMe.click({action: 'connect'});
    await lapsedMe.click({agent: 'chatgpt'});
    has(lapsedMe.view, 'connects from the web, so turn on solstone.me');
    lacks(lapsedMe.view, 'data-action="modal-turn-on-me"');

    // 7. Switching agents does not reuse a client-expired pairing code before the next poll arrives.
    const expResp = {code: 'EXP00001', expires_at: '2026-09-24T11:59:00Z', now: '2026-09-24T12:00:00Z', generation: 1, door: 'relay'};
    const expAuto = await boot(
      baseState({...door({listening: true}), ...ME_ON}),
      {
        journal: {now: '2026-09-24T12:00:00Z', today: '20260924', pairing: null, connections: []},
        pairingResponse: expResp,
      },
    );
    await expAuto.click({action: 'connect'});
    await expAuto.click({agent: 'chatgpt'});
    assert.strictEqual(expAuto.calls.filter(c => c.method === 'POST' && c.url === '/app/agents/api/pairing').length, 1);
    expAuto.journal.pairing = null;
    expResp.code = 'FRESH002';
    expResp.expires_at = '2026-09-24T12:10:00Z';
    expResp.generation = 2;
    await expAuto.click({agent: 'claude'});
    assert.strictEqual(expAuto.calls.filter(c => c.method === 'POST' && c.url === '/app/agents/api/pairing').length, 2, 'expired code is not reused across same-door agent switch');
    has(expAuto.view, 'FRES H002');
  });

  await test('the services-portal English notice renders only in locales whose catalog carries it and escapes HTML', async () => {
    const {shown, omitted} = portalEnglishNoticeLocales();
    for (const [lang, expected] of [[shown[0], true], [omitted[0], false], ['en', false]]) {
      const page = await boot(baseState({...door({listening: true})}), {lang});
      await page.click({lane: 'me'});
      if (expected) {
        has(page.view, `<p class="note" data-portal-english-notice>${escText(page.i18n.portalEnglishNotice())}</p>`);
      } else {
        lacks(page.view, 'data-portal-english-notice');
      }
    }
    const escaped = await boot(baseState({...door({listening: true})}), {lang: shown[0], noticeOverride: '<img onerror=1> & "x"'});
    await escaped.click({lane: 'me'});
    has(escaped.view, '<p class="note" data-portal-english-notice>&lt;img onerror=1&gt; &amp; &quot;x&quot;</p>');
    lacks(escaped.view, '<img onerror=1>');
  });

  await selectLandingCases();
  cases += await require('./agents_contract_dom.js')(root);
  console.log(`DOM CASES: ${cases} passed`);
})().catch(error => { console.error(error); process.exit(1); });
