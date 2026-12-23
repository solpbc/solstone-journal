// SPDX-License-Identifier: AGPL-3.0-only
// Copyright (c) 2026 sol pbc

const assert = require('assert');
const fs = require('fs');
const path = require('path');
const vm = require('vm');
const { journalContext } = require('./journal_catalog_dom.js');

const crateDir = process.argv[2];
assert.ok(crateDir, 'crate directory argument is required');

function staticSource(name) {
  return fs.readFileSync(path.join(crateDir, 'assets/static', name), 'utf8');
}

function functionSource(source, name) {
  const start = source.indexOf(`function ${name}(`);
  assert.ok(start >= 0, `${name} is defined in the shipped source`);
  const open = source.indexOf('{', start);
  let depth = 0;
  for (let index = open; index < source.length; index += 1) {
    if (source[index] === '{') depth += 1;
    if (source[index] === '}' && --depth === 0) return source.slice(start, index + 1);
  }
  throw new Error(`unterminated ${name}`);
}

function cookieDocument() {
  const listeners = {};
  const document = {
    readyState: 'loading',
    cookieWrites: [],
    addEventListener(type, listener) { (listeners[type] ||= []).push(listener); },
    dispatch(type) { (listeners[type] || []).forEach((listener) => listener()); },
    querySelector() { return null; },
    getElementById() { return null; },
  };
  Object.defineProperty(document, 'cookie', {
    get() { return ''; },
    set(value) { document.cookieWrites.push(String(value)); },
  });
  return document;
}

function websocketHarness(options = {}) {
  const document = cookieDocument();
  document.querySelector = () => options.statusIcon || null;
  let eventSource = null;
  class FakeEventSource {
    constructor(url) {
      this.url = url;
      eventSource = this;
    }
    addEventListener(type, handler) { this[type] = handler; }
    close() {}
  }
  const window = {
    document,
    location: { href: '/app/entities/', origin: 'http://localhost' },
    setTimeout: options.setTimeout || setTimeout,
    clearTimeout: options.clearTimeout || clearTimeout,
    addEventListener() {},
    // An address the router leaves to the browser.
    solRouter: { navigate: () => false },
    AppServices: { sameOriginPath: appHarness().AppServices.sameOriginPath, notifications: { show() {} } },
  };
  window.window = window;
  const context = journalContext({
    window,
    document,
    EventSource: FakeEventSource,
    setTimeout,
    clearTimeout,
    console: { debug() {}, log() {}, warn() {}, error() {} },
    Date: options.Date || Date,
  });
  vm.runInContext(staticSource('websocket.js'), context, { filename: 'websocket.js' });
  document.dispatch('DOMContentLoaded');
  assert.ok(eventSource, 'websocket source connects after DOM ready');
  eventSource.onopen();
  return { document, eventSource, window };
}

function testNavigateMessages() {
  const pathAndFacet = websocketHarness();
  pathAndFacet.eventSource.onmessage({ data: JSON.stringify({
    tract: 'navigate', path: '/app/settings/?facet=project', facet: 'project',
  }) });
  assert.strictEqual(pathAndFacet.window.location.href, '/app/settings/?facet=project');
  assert.deepStrictEqual(pathAndFacet.document.cookieWrites, []);

  const facetOnly = websocketHarness();
  facetOnly.eventSource.onmessage({ data: JSON.stringify({ tract: 'navigate', facet: 'project' }) });
  assert.strictEqual(facetOnly.window.location.href, '/app/entities/');
  assert.deepStrictEqual(facetOnly.document.cookieWrites, []);
}

function appHarness() {
  const document = cookieDocument();
  class Element {}
  const window = {
    document,
    location: { href: '/app/home/', origin: 'http://localhost' },
    ConveyIcons: { svg() { return ''; } },
    convey: {},
    CONVEY_COPY: {},
    solRouter: { navigate: () => false },
    selectFacet() { throw new Error('notification card must not select a global facet'); },
  };
  window.window = window;
  const context = journalContext({
    window,
    document,
    URL,
    Element,
    localStorage: { getItem() { return null; }, setItem() {} },
    navigator: {},
    console,
    Map,
    Set,
    Date,
    JSON,
    Promise,
    setTimeout,
    clearTimeout,
    setInterval,
    clearInterval,
  });
  vm.runInContext(staticSource('app.js'), context, { filename: 'app.js' });
  return window;
}

function testNotificationCardAction() {
  const window = appHarness();
  const document = window.document;
  let defaultPrevented = false;
  const card = {
    tagName: 'A',
    dataset: {},
    querySelector() { return null; },
  };
  window.AppServices.notifications._attachClickHandler(card, { action: '/app/import/?setting=from-card' });
  card.onclick({
    target: { closest() { return null; } },
    preventDefault() { defaultPrevented = true; },
  });
  assert.ok(defaultPrevented, 'notification anchors retain their navigation click behavior');
  assert.strictEqual(window.location.href, '/app/import/?setting=from-card');
  assert.deepStrictEqual(card.dataset, {});
  assert.deepStrictEqual(document.cookieWrites, []);
}

function testStatusHistoryAction() {
  const document = cookieDocument();
  const history = { innerHTML: '' };
  document.getElementById = (id) => id === 'notification-history' ? history : null;
  const window = {
    document,
    selectFacet() { throw new Error('status history must not select a global facet'); },
    AppServices: {
      sameOriginPath: appHarness().AppServices.sameOriginPath,
      escapeHtml(value) { return String(value); },
      notifications: {
        getHistory() {
          return [{
            action: '/app/entities/?setting=history', icon: 'mailbox', title: 'Updated', timestamp: Date.now(),
          }];
        },
        _resolveIcon() { return ''; },
        _getRelativeTime() { return 'just now'; },
      },
    },
  };
  window.window = window;
  const context = journalContext({ window, document, Date, console });
  vm.runInContext('let statusPaneOpen = true; let _lastHistoryLen = -1;', context);
  vm.runInContext(functionSource(staticSource('status_pane.js'), 'updateNotificationHistory'), context);
  vm.runInContext('updateNotificationHistory()', context);
  assert.ok(history.innerHTML.includes('<a href="/app/entities/?setting=history"'));
  assert.ok(!history.innerHTML.includes('data-facet'));
  assert.deepStrictEqual(document.cookieWrites, []);
}

function testContinuity() {
  const {eventSource, window} = websocketHarness();
  assert.strictEqual(window.appEvents.getMetrics().state, 'connecting', 'HTTP open is not bus evidence');
  let dataCount = 0;
  window.appEvents.listen('*', () => dataCount++);
  eventSource.continuity({data: JSON.stringify({state: 'connected'})});
  assert.strictEqual(window.appEvents.getMetrics().connected, true);
  assert.strictEqual(window.appEvents.getMetrics().lastMessageAt, null);
  eventSource.onmessage({data: JSON.stringify({tract: 'supervisor', event: 'status'})});
  assert.strictEqual(dataCount, 1);
  eventSource.continuity({data: JSON.stringify({state: 'gapped'})});
  assert.strictEqual(window.appEvents.getMetrics().connected, false);
  assert.strictEqual(window.appEvents.getMetrics().lastMessageAt, null);
  assert.strictEqual(dataCount, 1, 'control traffic must not become activity');
  eventSource.continuity({data: JSON.stringify({state: 'connected'})});
  assert.strictEqual(dataCount, 1, 'transport recovery does not replay missed data');
}

function testNamedNotificationChanged() {
  const { eventSource, window } = websocketHarness();
  let notices = 0;
  let stars = 0;
  let alerts = 0;
  window.AppServices.notifications.show = () => { alerts += 1; };
  window.appEvents.listen('notifications', () => { notices += 1; });
  window.appEvents.listen('*', () => { stars += 1; });
  window.appEvents.listen('notification', () => { alerts += 1; });
  const metrics = () => window.appEvents.getMetrics();
  assert.strictEqual(metrics().connected, false);
  assert.strictEqual(metrics().lastMessageAt, null);
  assert.strictEqual(metrics().state, 'connecting');

  eventSource.changed({ data: JSON.stringify({
    tract: 'notifications', event: 'changed', generation: 'g', revision: 2,
  }) });
  assert.strictEqual(notices, 1, 'a named notifications change reaches its listeners');
  assert.strictEqual(stars, 0, 'named invalidation is not bus activity');
  assert.strictEqual(alerts, 0, 'named invalidation does not raise an alert');
  assert.strictEqual(metrics().connected, false, 'named invalidation does not mark the bus connected');
  assert.strictEqual(metrics().lastMessageAt, null);
  assert.strictEqual(metrics().state, 'connecting');

  eventSource.changed({ data: 'not-json' });
  eventSource.changed({ data: JSON.stringify({ tract: 'change', event: 'changed' }) });
  eventSource.changed({ data: JSON.stringify({ tract: 'notifications', event: 'hello' }) });
  eventSource.changed({ data: JSON.stringify(null) });
  assert.strictEqual(notices, 1);
  assert.strictEqual(stars, 0);
  assert.strictEqual(alerts, 0);
  assert.strictEqual(metrics().connected, false);
  assert.strictEqual(metrics().lastMessageAt, null);
}

function testCallosumNotificationChanged() {
  const { eventSource, window } = websocketHarness();
  const seen = [];
  let alerts = 0;
  window.AppServices.notifications.show = () => { alerts += 1; };
  window.appEvents.listen('notifications', (msg) => { seen.push(msg); });
  window.appEvents.listen('notification', () => { alerts += 1; });

  eventSource.onmessage({ data: JSON.stringify({
    tract: 'notifications', event: 'changed', ts: 1797226583078,
  }) });
  assert.strictEqual(seen.length, 1, 'Callosum notifications/changed dispatches to notifications listeners');
  assert.strictEqual(seen[0].tract, 'notifications');
  assert.strictEqual(seen[0].event, 'changed');
  assert.strictEqual(alerts, 0, 'Callosum notifications/changed never raises an alert');
}

function testNotificationBoundaries() {
  const window = appHarness();
  const services = window.AppServices;
  const notifications = services.notifications;
  notifications._render = () => {};
  notifications._startDismissTimer = () => {};
  for (const action of ['javascript:alert(1)', '//evil.example/', '/\\evil.example/', 'https://evil.example/', '/.//evil.example/', 3]) {
    assert.strictEqual(services.sameOriginPath(action), null);
    const id = notifications.show({action, autoDismiss: '"><img src=x onerror=alert(1)>'});
    const item = notifications._stack.find(n => n.id === id);
    assert.strictEqual(item.action, null);
    assert.strictEqual(item.autoDismiss, null);
  }
  const valid = '/app/health/?q="hello"#detail';
  assert.strictEqual(services.sameOriginPath(valid), '/app/health/?q=%22hello%22#detail');
  const id = notifications.show({key: 'test', action: valid, autoDismiss: 3000});
  assert.strictEqual(notifications._stack.find(n => n.id === id).autoDismiss, 3000);
  notifications.show({key: 'test', action: 'javascript:alert(1)'});
  assert.strictEqual(notifications._stack.find(n => n.id === id).action, null);
  const h = websocketHarness();
  for (const path of ['javascript:alert(1)', '//evil.example/', '/\\evil.example/']) {
    h.eventSource.onmessage({data: JSON.stringify({tract:'navigate', path})});
    assert.strictEqual(h.window.location.href, '/app/entities/');
  }
}

// The pane reads the rejection the home route sends: `first`/`latest` are
// ISO strings, not the `first_ts`/`latest_ts` numbers of an older shape.
function testDegradedDeviceDetail() {
  const first = '2026-09-06T10:00:00Z';
  const latest = '2026-09-07T10:00:00Z';
  class FixedDate extends Date {
    static now() { return Date.parse(latest) + 5 * 60 * 1000; }
  }
  const element = () => ({ style: {}, textContent: '', children: [], appendChild(child) { this.children.push(child); return child; } });
  const section = element();
  const text = element();
  const document = {
    getElementById: (id) => ({ 'capture-status-section': section, 'capture-status-text': text })[id] || null,
    createElement: () => element(),
  };
  const window = { JournalFormat: { sinceDay: (ms) => `day:${ms}` } };
  const context = journalContext({ window, document, Date: FixedDate, console });
  vm.runInContext(staticSource('relative-time.js'), context, { filename: 'relative-time.js' });
  vm.runInContext([
    'const sinceDay = ms => window.JournalFormat.sinceDay(ms);',
    'const DEVICE_QUIET_GRACE_MS = 2 * 60 * 60 * 1000;',
    functionSource(staticSource('status_pane.js'), 'captureAgeMs'),
    functionSource(staticSource('status_pane.js'), 'isBrieflyQuietClient'),
    functionSource(staticSource('status_pane.js'), 'effectiveCaptureStatus'),
    functionSource(staticSource('status_pane.js'), 'captureClientNameCounts'),
    functionSource(staticSource('status_pane.js'), 'captureClientDisplayName'),
    functionSource(staticSource('status_pane.js'), 'silentDeviceSentence'),
    functionSource(staticSource('status_pane.js'), 'uploadsTurnedAway'),
    functionSource(staticSource('status_pane.js'), 'renderCaptureSection'),
  ].join('\n'), context);
  context.renderCaptureSection({
    status: 'degraded',
    clients: [{
      name: 'laptop',
      status: 'degraded',
      ingest_rejection: { reason_code: 'bad_segment', first, latest, active_count: 3 },
    }],
  });
  const lines = text.children.map((child) => child.textContent).join('\n');
  assert.ok(lines.includes(`since day:${Date.parse(first)}`), 'the pane says since when the device has been turned away');
  assert.ok(lines.includes('3 uploads turned away'), 'and how many uploads were turned away');
  assert.ok(lines.includes('last rejected 5 minutes ago'), 'and when the latest one was');
  assert.ok(!lines.includes('reason: bad_segment'), 'does not leak raw wire reason_code');

  // Duplicate paired device names get a short ID suffix in both degraded and quiet copy.
  text.children = [];
  const dupClients = [
    { cid: 'sha256:a1b2c3d4e5f6', name: 'iPhone', status: 'degraded', ingest_rejection: { reason_code: 'bad_segment', first, latest, active_count: 1 } },
    { cid: 'sha256:f9e8d7c6b5a4', name: 'iPhone', status: 'offline', last_accepted_ingest_at: first },
  ];
  context.renderCaptureSection({ status: 'degraded', clients: dupClients });
  const dupLines = text.children.map((child) => child.textContent).join('\n');
  assert.ok(dupLines.includes('iPhone (a1b2c3)'), `degraded duplicate device shows short id: ${dupLines}`);
  const quietLine = context.silentDeviceSentence({ status: 'offline', clients: dupClients });
  assert.ok(quietLine.includes('iPhone (f9e8d7)'), `quiet duplicate device shows short id: ${quietLine}`);

  // Degraded device with cid links directly to Device Detail; on /app/health without cid omits /app/health/ self-link.
  const deviceLinks = text.children.filter((c) => c.href && c.href.startsWith('/app/network/devices/'));
  assert.strictEqual(deviceLinks.length, 1, 'degraded device with cid links directly to Device Detail');
  assert.strictEqual(deviceLinks[0].href, '/app/network/devices/a1b2c3d4e5f6');

  text.children = [];
  context.window.location = { pathname: '/app/health/' };
  context.renderCaptureSection({
    status: 'degraded',
    clients: [{
      name: 'laptop',
      status: 'degraded',
      ingest_rejection: { reason_code: 'bad_segment', first, latest, active_count: 1 },
    }],
  });
  const selfHealthLinks = text.children.filter((c) => c.href && c.href.startsWith('/app/health'));
  assert.strictEqual(selfHealthLinks.length, 0, 'on /app/health without cid omits /app/health/ self-link');

  // Security section links device name XSS-safely and appends what it fixes link.
  const secEl = element();
  const secDoc = {
    getElementById: (id) => (id === 'security-text' ? secEl : null),
    createElement: (tag) => ({ tagName: String(tag || '').toUpperCase(), style: {}, textContent: '', children: [], appendChild(c) { this.children.push(c); return c; } }),
    createTextNode: (t) => ({ nodeType: 3, textContent: String(t) }),
  };
  const secCtx = journalContext({ window: {}, document: secDoc, console });
  vm.runInContext(functionSource(staticSource('status_pane.js'), 'renderSecuritySection'), secCtx);
  secCtx.renderSecuritySection({
    state: 'confirmed',
    flags: [{
      subject: 'device',
      cid: 'sha256:aaaa111122223333444455556666777788889999aaaabbbbccccddddeeeeffff',
      device: '<img src=x onerror=alert(1)>',
      fixed_in: '2.0.75',
      notes: 'https://solstone.app/security/linux',
    }],
  });
  const line = secEl.children[0];
  const anchors = line.children.filter((c) => c.tagName === 'A');
  assert.strictEqual(anchors.length, 2, 'renders device link + what it fixes link');
  assert.strictEqual(anchors[0].href, '/app/network/devices/aaaa111122223333');
  assert.strictEqual(anchors[0].textContent, '<img src=x onerror=alert(1)>');
  assert.strictEqual(anchors[1].href, 'https://solstone.app/security/linux');
}

function statusMarkHarness() {
  const sources = [];
  const img = {
    dataset: {},
    style: {},
    classList: { toggle() {} },
    set src(value) { sources.push(String(value)); },
    get src() { return sources[sources.length - 1] || ''; },
  };
  const statusIcon = { querySelector: (selector) => (selector.startsWith('img') ? img : null) };
  let clock = 1000;
  const timers = new Map();
  let nextTimer = 1;
  class FakeDate extends Date { static now() { return clock; } }
  const h = websocketHarness({
    statusIcon,
    Date: FakeDate,
    setTimeout: (fn) => { const id = nextTimer; nextTimer += 1; timers.set(id, fn); return id; },
    clearTimeout: (id) => { timers.delete(id); },
  });
  return {
    h,
    sources,
    advance(ms) {
      clock += ms;
      for (const [id, fn] of Array.from(timers)) { timers.delete(id); fn(); }
    },
  };
}

function testConnectingMarkWaits() {
  const animated = (sources) => sources.filter((src) => src.includes('animated'));
  const slow = statusMarkHarness();
  slow.h.window.renderStatusMark();
  assert.deepStrictEqual(animated(slow.sources), [], 'no animated mark at the start of a wait');
  slow.advance(1500);
  assert.strictEqual(animated(slow.sources).length, 1, 'a wait long enough to notice animates');

  const fast = statusMarkHarness();
  fast.h.window.renderStatusMark();
  fast.h.eventSource.onmessage({ data: JSON.stringify({ tract: 'heartbeat' }) });
  fast.h.window.appEvents.setCaptureStatus('active');
  fast.advance(1500);
  assert.deepStrictEqual(animated(fast.sources), [], 'a stream that settles first never asks for the file');
}

testContinuity();
testNamedNotificationChanged();
testCallosumNotificationChanged();
testConnectingMarkWaits();
testDegradedDeviceDetail();
testNotificationBoundaries();
testNavigateMessages();
testNotificationCardAction();
testStatusHistoryAction();
console.log('DOM CASES: 9 passed');
