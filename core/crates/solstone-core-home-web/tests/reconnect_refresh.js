// SPDX-License-Identifier: AGPL-3.0-only
// Copyright (c) 2026 sol pbc

const assert = require('assert');
const fs = require('fs');
const path = require('path');
const vm = require('vm');
const { withViewRuntime, EXPORT_ANCHOR } = require('./view_runtime');

const manifestDir = process.argv[2];
if (!manifestDir) throw new Error('manifest directory required');

let source = fs.readFileSync(path.join(manifestDir, 'assets/home.js'), 'utf8');
source = source.replace(
  EXPORT_ANCHOR,
  `  window.__home = { connectionRecovery, wireRealtime, readPulse, readSecurity, securityStatus: () => ({ state: securityState, failed: securityReadFailed }) };
${EXPORT_ANCHOR}`,
);

let firstMinutesResponse = null;
const requests = [];
const connectionHandlers = [];
const window = { createViewReady: () => () => {}, solContinuity: { resting: () => false, onReturn: () => () => {} },
  location: { href: '' },
  document: { readyState: 'loading', addEventListener() {}, querySelector() { return null; }, getElementById() { return null; } },
  addEventListener() {},
  apiJson(url) {
    requests.push(url);
    if (url === '/app/home/api/first-minutes' && firstMinutesResponse) {
      return Promise.resolve(firstMinutesResponse);
    }
    return Promise.resolve({});
  },
  appEvents: {
    listen() {},
    onConnectionState(handler) {
      connectionHandlers.push(handler);
      return () => {};
    },
  },
};
window.window = window;
window.document.defaultView = window;

vm.runInNewContext(withViewRuntime(source), { window, document: window.document, console }, { filename: 'home.js' });
const { connectionRecovery, wireRealtime } = window.__home;
assert(connectionRecovery, 'connectionRecovery exported');
assert(wireRealtime, 'wireRealtime exported');

function sequence(states) {
  let refreshes = 0;
  const handle = connectionRecovery(() => { refreshes += 1; });
  states.forEach((connected) => handle({ connected, state: connected ? 'connected' : 'disconnected' }));
  return refreshes;
}

// The state reported at subscription, and repeats of it, are not a reconnect.
assert.strictEqual(sequence([true]), 0);
assert.strictEqual(sequence([true, true, true]), 0);
assert.strictEqual(sequence([false]), 0);
// One recovery per disconnect, however many disconnected states arrive first.
assert.strictEqual(sequence([true, false, true]), 1);
assert.strictEqual(sequence([true, false, false, true]), 1);
assert.strictEqual(sequence([true, false, true, true]), 1);
assert.strictEqual(sequence([true, false, true, false, true]), 2);
// The stream's first connect is never a reconnect, whatever the page
// subscribed during; only a connect after a loss re-reads.
assert.strictEqual(sequence([false, true]), 0);
assert.strictEqual(sequence([false, false, true]), 0);
assert.strictEqual(sequence([false, true, false, true]), 1);
// ...unless the page's own read failed: it opened into an outage, and its
// first connect reads again once.
function failedFirstSequence(states) {
  let refreshes = 0;
  const handle = connectionRecovery(() => { refreshes += 1; }, () => true);
  states.forEach((connected) => handle({ connected, state: connected ? 'connected' : 'disconnected' }));
  return refreshes;
}
assert.strictEqual(failedFirstSequence([false, true]), 1);
assert.strictEqual(failedFirstSequence([false, true, true]), 1);
assert.strictEqual(failedFirstSequence([false, true, false, true]), 2);
// A missing state is treated as disconnected, never as a reconnect.
const tolerant = connectionRecovery(() => { throw new Error('unexpected refresh'); });
tolerant(undefined);
tolerant(null);

async function main() {
  // The wiring Home installs: a real disconnect and reconnect re-reads pulse (vitals and
  // narrative), the briefing, first-minutes, and setup state when the window is open.
  wireRealtime();
  requests.length = 0;
  assert.strictEqual(connectionHandlers.length, 1, 'Home subscribes to connection state exactly once');
  const notify = connectionHandlers[0];
  notify({ connected: false, state: 'connecting' });
  notify({ connected: true, state: 'connected' });
  assert.deepStrictEqual(requests, [], 'subscribed while connecting, the first connect requests nothing');
  notify({ connected: false, state: 'disconnected' });
  assert.deepStrictEqual(requests, [], 'a disconnect requests nothing');
  notify({ connected: true, state: 'connected' });
  assert.deepStrictEqual(
    requests.slice().sort(),
    ['/api/notifications?limit=1', '/api/system/status', '/app/home/api/briefing', '/app/home/api/first-minutes', '/app/home/api/pulse'],
    'open window reconnect re-reads briefing, pulse, the notice count, security status, and first-minutes (which carries setup)',
  );
  notify({ connected: true, state: 'connected' });
  assert.strictEqual(requests.length, 5, 'a repeated connected state does not reconcile again');

  // Let first reconnect settle
  await new Promise((resolve) => setImmediate(resolve));

  // Next reconnect resolves window_open: false for first-minutes
  firstMinutesResponse = { window_open: false };
  notify({ connected: false, state: 'disconnected' });
  requests.length = 0;
  notify({ connected: true, state: 'connected' });
  assert.deepStrictEqual(
    requests.slice().sort(),
    ['/api/notifications?limit=1', '/api/system/status', '/app/home/api/briefing', '/app/home/api/first-minutes', '/app/home/api/pulse'],
  );
  // Allow promise to resolve and latch firstMinutesClosed
  await new Promise((resolve) => setImmediate(resolve));

  // Subsequent reconnect requests only briefing, pulse, and security status
  requests.length = 0;
  notify({ connected: false, state: 'disconnected' });
  assert.deepStrictEqual(requests, [], 'a disconnect requests nothing');
  notify({ connected: true, state: 'connected' });
  assert.deepStrictEqual(
    requests.slice().sort(),
    ['/api/notifications?limit=1', '/api/system/status', '/app/home/api/briefing', '/app/home/api/pulse'],
    'after window closed, reconnect requests briefing, pulse, the notice count, and security status',
  );
  notify({ connected: true, state: 'connected' });
  assert.strictEqual(requests.length, 4, 'a repeated connected state does not reconcile again');

  // A home that opened into an outage: its first pulse read failed, so the
  // stream's first connect reads pulse and the briefing again, once.
  {
    const failing = [];
    const outageHandlers = [];
    let pulseFails = true;
    const outage = { createViewReady: () => () => {}, solContinuity: { resting: () => false, onReturn: () => () => {} },
      location: { href: '' },
      document: { readyState: 'loading', addEventListener() {}, querySelector() { return null; }, getElementById() { return null; } },
      addEventListener() {},
      apiJson(url) {
        failing.push(url);
        if (url === '/app/home/api/pulse' && pulseFails) return Promise.reject(new TypeError('Failed to fetch'));
        return Promise.resolve({});
      },
      appEvents: { listen() {}, onConnectionState(handler) { outageHandlers.push(handler); return () => {}; } },
    };
    outage.window = outage;
    outage.document.defaultView = outage;
    vm.runInNewContext(withViewRuntime(source), { window: outage, document: outage.document, console }, { filename: 'home.js' });
    outage.__home.wireRealtime();
    await outage.__home.readPulse().catch(() => {});
    pulseFails = false;
    failing.length = 0;
    outageHandlers[0]({ connected: false, state: 'connecting' });
    outageHandlers[0]({ connected: true, state: 'connected' });
    await new Promise((resolve) => setImmediate(resolve));
    assert.ok(failing.includes('/app/home/api/pulse'), 'the first connect reads pulse again after a failed first read');
    assert.ok(failing.includes('/app/home/api/briefing'), 'and the briefing');
    assert.ok(failing.includes('/api/system/status'), 'and security status');
    const reads = failing.length;
    outageHandlers[0]({ connected: true, state: 'connected' });
    await new Promise((resolve) => setImmediate(resolve));
    assert.strictEqual(failing.length, reads, 'once');
  }

  // Real store.js in-flight dedup + stale-rejection check:
  // Hold pre-reconnect readSecurity() pending across disconnect + reconnect;
  // recovery must pass { fresh: true } so store.js issues a second /api/system/status
  // immediately while the first is still in flight, and an out-of-order stale
  // settlement (unconfirmed payload OR rejection) must never overwrite the newer 'ok'.
  for (const staleOutcome of ['unconfirmed', 'reject']) {
    const statusResolvers = [];
    const statusRejecters = [];
    const handlers = [];
    const observed = [];
    const race = {
      createViewReady: () => () => {}, solContinuity: { resting: () => false, onReturn: () => () => {} },
      location: { href: 'http://127.0.0.1/' },
      document: { readyState: 'loading', addEventListener() {}, querySelector() { return null; }, getElementById() { return null; } },
      addEventListener() {},
      apiJson(url) {
        observed.push(url);
        if (url === '/api/system/status') {
          return new Promise((resolve, reject) => {
            statusResolvers.push(resolve);
            statusRejecters.push(reject);
          });
        }
        return Promise.resolve({});
      },
      appEvents: {
        listen() {},
        onConnectionState(handler) {
          handlers.push(handler);
          return () => {};
        },
      },
    };
    race.window = race;
    race.document.defaultView = race;
    vm.runInNewContext(withViewRuntime(source), { window: race, document: race.document, console }, { filename: 'home.js' });
    race.__home.wireRealtime();
    handlers[0]({ connected: true, state: 'connected' });

    // Start first readSecurity() and leave it in flight.
    const firstRead = race.__home.readSecurity();
    assert.strictEqual(statusResolvers.length, 1, 'initial /api/system/status in flight');

    // Disconnect then reconnect while firstRead is STILL pending -> { fresh: true } bypasses store.js dedup.
    handlers[0]({ connected: false, state: 'disconnected' });
    handlers[0]({ connected: true, state: 'connected' });
    assert.strictEqual(statusResolvers.length, 2, 'reconnect issues fresh /api/system/status despite in-flight request');

    // Newer reconnect read resolves 'ok' first.
    statusResolvers[1]({ security: { state: 'ok', flags: [] } });
    await new Promise((resolve) => setImmediate(resolve));
    assert.strictEqual(race.__home.securityStatus().state, 'ok');
    assert.strictEqual(race.__home.securityStatus().failed, false);

    // Stale pre-reconnect read settles later with unconfirmed/rejection -> ignored!
    if (staleOutcome === 'unconfirmed') {
      statusResolvers[0]({ security: { state: 'unconfirmed', flags: [] } });
    } else {
      statusRejecters[0](new TypeError('stale failure'));
    }
    await firstRead;
    await new Promise((resolve) => setImmediate(resolve));
    assert.strictEqual(
      race.__home.securityStatus().state,
      'ok',
      `stale ${staleOutcome} must not revert newer ok security state`,
    );
    assert.strictEqual(
      race.__home.securityStatus().failed,
      false,
      `stale ${staleOutcome} must not mark securityReadFailed`,
    );
  }

  // First read failing ONLY on /api/system/status (or malformed non-object status) triggers recovery on first connect.
  for (const initialMode of ['reject', 'null', 'unconfirmed']) {
    const seen = [];
    const handlers = [];
    let attempt = 0;
    const bootSec = {
      createViewReady: () => () => {}, solContinuity: { resting: () => false, onReturn: () => () => {} },
      location: { href: 'http://127.0.0.1/' },
      document: { readyState: 'loading', addEventListener() {}, querySelector() { return null; }, getElementById() { return null; } },
      addEventListener() {},
      apiJson(url) {
        seen.push(url);
        if (url === '/api/system/status') {
          attempt += 1;
          if (attempt === 1) {
            if (initialMode === 'reject') return Promise.reject(new TypeError('down'));
            if (initialMode === 'null') return Promise.resolve(null);
            return Promise.resolve({ security: { state: 'unconfirmed', flags: [] } });
          }
          return Promise.resolve({ security: { state: 'ok', flags: [] } });
        }
        return Promise.resolve({});
      },
      appEvents: {
        listen() {},
        onConnectionState(handler) {
          handlers.push(handler);
          return () => {};
        },
      },
    };
    bootSec.window = bootSec;
    bootSec.document.defaultView = bootSec;
    vm.runInNewContext(withViewRuntime(source), { window: bootSec, document: bootSec.document, console }, { filename: 'home.js' });
    bootSec.__home.wireRealtime();
    await bootSec.__home.readSecurity();
    seen.length = 0;
    handlers[0]({ connected: false, state: 'connecting' });
    handlers[0]({ connected: true, state: 'connected' });
    await new Promise((resolve) => setImmediate(resolve));
    assert.ok(seen.includes('/api/system/status'), `first connect recovers security after ${initialMode}`);
    assert.strictEqual(bootSec.__home.securityStatus().state, 'ok');
    assert.strictEqual(bootSec.__home.securityStatus().failed, false);
  }

  // A shell without the connection-state API keeps Home's event wiring working.
  const bareRequests = [];
  const bare = { createViewReady: () => () => {}, solContinuity: { resting: () => false, onReturn: () => () => {} },
    location: { href: '' },
    document: { readyState: 'loading', addEventListener() {}, querySelector() { return null; } },
    addEventListener() {},
    apiJson(url) { bareRequests.push(url); return Promise.resolve({}); },
    appEvents: { listen() {} },
  };
  bare.window = bare;
  bare.document.defaultView = bare;
  vm.runInNewContext(withViewRuntime(source), { window: bare, document: bare.document, console }, { filename: 'home.js' });
  assert.doesNotThrow(() => bare.__home.wireRealtime());

  console.log('home reconnect reconciliation passed');
}

main().catch((err) => {
  console.error(err);
  process.exit(1);
});
