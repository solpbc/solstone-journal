// SPDX-License-Identifier: AGPL-3.0-only
// Copyright (c) 2026 sol pbc

// The dashboard's reads, mounts and live stream under a link that stalls,
// fails or goes silent: read bounds, retries, dropped answers, the mount's
// retry, and the stream's watchdog, all on a simulated clock.

const assert = require('assert');
const { getEventListeners } = require('node:events');
const fs = require('fs');
const path = require('path');
const vm = require('vm');
const { journalContext, runWithJournalCatalog } = require('./journal_catalog_dom.js');

const crateDir = process.argv[2];
assert.ok(crateDir, 'crate directory argument is required');
const ORIGIN = 'http://journal.test';

function staticSource(name) {
  return fs.readFileSync(path.join(crateDir, 'assets/static', name), 'utf8');
}

async function flush() {
  for (let i = 0; i < 25; i += 1) {
    await new Promise((resolve) => setImmediate(resolve));
  }
}

function makeClock() {
  let now = 0;
  let sequence = 0;
  const timers = new Map();
  const add = (fn, ms, repeat) => {
    sequence += 1;
    const delay = Math.max(0, Number(ms) || 0);
    timers.set(sequence, { at: now + delay, fn, every: repeat ? Math.max(1, delay) : 0 });
    return sequence;
  };
  return {
    now: () => now,
    count: () => timers.size,
    setTimeout: (fn, ms) => add(fn, ms, false),
    setInterval: (fn, ms) => add(fn, ms, true),
    clearTimeout: (id) => timers.delete(id),
    clearInterval: (id) => timers.delete(id),
    async advance(ms) {
      const end = now + ms;
      for (;;) {
        await flush();
        let next = null;
        for (const [id, timer] of timers) {
          if (timer.at <= end && (!next || timer.at < next[1].at)) next = [id, timer];
        }
        if (!next) break;
        const [id, timer] = next;
        now = timer.at;
        if (timer.every) timer.at += timer.every;
        else timers.delete(id);
        timer.fn();
      }
      now = end;
      await flush();
    },
  };
}

function abortError() {
  return new DOMException('The operation was aborted.', 'AbortError');
}

// A body the test feeds by hand: `push` sends bytes, `end` finishes it.
function controlledBody() {
  let controller;
  const stream = new ReadableStream({ start(c) { controller = c; } });
  const encoder = new TextEncoder();
  return {
    stream,
    push(text) { controller.enqueue(encoder.encode(text)); },
    end() { controller.close(); },
    fail(error) { try { controller.error(error); } catch (_) {} },
  };
}

// Every call is recorded and waits for the test to answer it.
function makeServer() {
  const calls = [];
  function fetch(input, init = {}) {
    const url = new URL(input instanceof Request ? input.url : String(input), ORIGIN + '/app/home/');
    return new Promise((resolve, reject) => {
      const call = {
        url: url.pathname + url.search,
        input,
        method: String(init.method || input.method || 'GET').toUpperCase(),
        init,
        aborted: false,
        settled: false,
        body: null,
        respond(status, text = '', headers = {}) {
          if (call.settled) return;
          call.settled = true;
          resolve(new Response(text, { status, headers }));
        },
        respondStreaming(status = 200, headers = {}) {
          if (call.settled) return null;
          call.settled = true;
          call.body = controlledBody();
          resolve(new Response(call.body.stream, { status, headers }));
          return call.body;
        },
        failTransport() {
          if (call.settled) return;
          call.settled = true;
          reject(new TypeError('Failed to fetch'));
        },
      };
      const signal = init.signal;
      if (signal) {
        const onAbort = () => {
          call.aborted = true;
          if (call.body) call.body.fail(abortError());
          if (!call.settled) {
            call.settled = true;
            reject(abortError());
          }
        };
        if (signal.aborted) onAbort();
        else signal.addEventListener('abort', onAbort, { once: true });
      }
      calls.push(call);
    });
  }
  return { fetch, calls, last: () => calls[calls.length - 1] };
}

class FakeEventTarget {
  constructor() { this.listeners = new Map(); }
  addEventListener(type, fn) {
    if (!this.listeners.has(type)) this.listeners.set(type, []);
    this.listeners.get(type).push(fn);
  }
  removeEventListener(type, fn) {
    const list = this.listeners.get(type) || [];
    this.listeners.set(type, list.filter((candidate) => candidate !== fn));
  }
  dispatchEvent(event) {
    (this.listeners.get(event.type) || []).slice().forEach((fn) => fn(event));
    return true;
  }
  listenerCount(type) { return (this.listeners.get(type) || []).length; }
}

// ---- a small document: enough for the mount's fragment, scripts and sheets

class FakeElement extends FakeEventTarget {
  constructor(document, tagName) {
    super();
    this.ownerDocument = document;
    this.tagName = tagName.toUpperCase();
    this.attributeMap = new Map();
    this.children = [];
    this.parent = null;
    this.text = '';
    this._html = '';
    this.style = {};
    this.hidden = false;
    this.disabled = false;
  }
  get id() { return this.getAttribute('id') || ''; }
  set id(value) { this.setAttribute('id', value); }
  get attributes() {
    return Array.from(this.attributeMap, ([name, value]) => ({ name, value }));
  }
  setAttribute(name, value) { this.attributeMap.set(name, String(value)); }
  getAttribute(name) { return this.attributeMap.has(name) ? this.attributeMap.get(name) : null; }
  hasAttribute(name) { return this.attributeMap.has(name); }
  get src() { return this.hasAttribute('src') ? new URL(this.getAttribute('src'), ORIGIN).href : ''; }
  get textContent() { return this.text; }
  set textContent(value) { this.text = String(value); }
  get className() { return this.getAttribute('class') || ''; }
  set className(value) { this.setAttribute('class', value); }
  focus() { this.ownerDocument.activeElement = this; }
  appendChild(child) {
    child.parent = this;
    this.children.push(child);
    this.ownerDocument.inserted(child);
    return child;
  }
  remove() {
    if (!this.parent) return;
    this.parent.children = this.parent.children.filter((child) => child !== this);
    this.parent = null;
  }
  replaceWith(other) {
    const parent = this.parent;
    const index = parent.children.indexOf(this);
    parent.children[index] = other;
    other.parent = parent;
    this.parent = null;
    this.ownerDocument.inserted(other);
  }
  get innerHTML() { return this._html; }
  set innerHTML(html) {
    this._html = String(html);
    this.children = [];
    const tags = /<(script|link|button)\b([^>]*)>([\s\S]*?<\/script>)?/gi;
    let match;
    while ((match = tags.exec(this._html))) {
      const element = new FakeElement(this.ownerDocument, match[1]);
      const attributes = /([\w-]+)="([^"]*)"/g;
      let attribute;
      while ((attribute = attributes.exec(match[2]))) element.setAttribute(attribute[1], attribute[2]);
      if (match[1].toLowerCase() === 'script' && match[3]) {
        element.text = match[3].replace(/<\/script>$/i, '');
      }
      element.parent = this;
      this.children.push(element);
    }
  }
  querySelectorAll(selector) {
    return this.children.filter((child) => matches(child, selector));
  }
  querySelector(selector) {
    return this.querySelectorAll(selector)[0] || null;
  }
  click() { this.dispatchEvent({ type: 'click' }); }
}

function matches(element, selector) {
  return selector.split(',').some((part) => {
    const parsed = /^([a-z]+)?(?:\.([\w-]+))?(?:\[([\w-]+)(?:="?([^"\]]*)"?)?\])?$/.exec(part.trim());
    if (!parsed) return false;
    const [, tag, cls, attribute, value] = parsed;
    if (tag && element.tagName !== tag.toUpperCase()) return false;
    if (cls && !element.className.split(/\s+/).includes(cls)) return false;
    if (attribute && !element.hasAttribute(attribute)) return false;
    if (attribute && value !== undefined && element.getAttribute(attribute) !== value) return false;
    return true;
  });
}

function makeDocument(context) {
  const document = new FakeEventTarget();
  document.readyState = 'complete';
  document.hidden = false;
  document.visibilityState = 'visible';
  document.currentScript = null;
  document.scriptBehavior = {};
  document.inserted = (element) => {
    if (element.tagName === 'SCRIPT') {
      if (element.hasAttribute('src')) {
        const behaviour = document.scriptBehavior[element.getAttribute('src')] || 'load';
        if (behaviour === 'hang') return;
        setImmediate(() => {
          if (behaviour === 'load') vm.runInContext(document.scriptEffects[element.getAttribute('src')] || '', context);
          element.dispatchEvent({ type: behaviour === 'load' ? 'load' : 'error' });
        });
      } else if (element.text) {
        vm.runInContext(element.text, context);
      }
    }
    if (element.tagName === 'LINK' && element.getAttribute('rel') === 'stylesheet') {
      setImmediate(() => element.dispatchEvent({ type: 'load' }));
    }
  };
  document.scriptEffects = {};
  document.head = new FakeElement(document, 'head');
  document.main = new FakeElement(document, 'main');
  document.createElement = (tag) => {
    const element = new FakeElement(document, tag);
    if (tag === 'template') {
      Object.defineProperty(element, 'content', { get: () => element });
    }
    return element;
  };
  document.getElementById = (id) => (id === 'main-content' ? document.main : null);
  document.querySelector = () => null;
  document.querySelectorAll = () => [];
  return document;
}

// ---- one page: the shell scripts under test, on the simulated clock

function makePage({ scripts = ['api.js'], servedBy = '' } = {}) {
  const clock = makeClock();
  const server = makeServer();
  const reloads = [];
  const assigned = [];
  const storage = new Map();
  const consolePushes = [];
  const location = {
    origin: ORIGIN,
    pathname: '/app/home/',
    reload: () => reloads.push(clock.now()),
  };
  Object.defineProperty(location, 'href', {
    get: () => ORIGIN + location.pathname,
    set: (value) => assigned.push(String(value)),
  });
  const FakeDate = class extends Date {};
  FakeDate.now = () => 1_800_000_000_000 + clock.now();
  const eventSources = [];
  class FakeEventSource extends FakeEventTarget {
    constructor(url) {
      super();
      this.url = url;
      this.readyState = 0;
      this.closed = false;
      eventSources.push(this);
    }
    close() { this.closed = true; this.readyState = 2; }
    open() { this.readyState = 1; this.onopen?.({}); }
    send(type, data) {
      const event = { type, data: JSON.stringify(data) };
      if (type === 'message') this.onmessage?.(event);
      else this.dispatchEvent(event);
    }
    error(closed) {
      this.readyState = closed ? 2 : 0;
      this.onerror?.({ type: 'error' });
    }
  }
  const window = {
    location,
    sessionStorage: {
      getItem: (key) => (storage.has(key) ? storage.get(key) : null),
      setItem: (key, value) => storage.set(key, String(value)),
    },
    convey: { diagnosticConsole: { push: (entry) => consolePushes.push(entry) } },
    performance: { mark() {} },
    matchMedia: () => ({ matches: false }),
    // The live connection, until websocket.js brings its own.
    appEvents: { linkLost: () => false, onLink: () => () => {} },
  };
  const consoleErrors = [];
  const context = {
    window,
    console: { log() {}, debug() {}, warn() {}, error: (...args) => consoleErrors.push(args.map(String).join(' ')) },
    fetch: server.fetch,
    setTimeout: clock.setTimeout,
    clearTimeout: clock.clearTimeout,
    setInterval: clock.setInterval,
    clearInterval: clock.clearInterval,
    Date: FakeDate,
    AbortController, DOMException, Request, Response, ReadableStream, TextDecoder, TextEncoder, URL, URLSearchParams,
    Promise, JSON, Map, Set, WeakMap, Error, TypeError, Math, Number, String, Object, Array,
    EventSource: FakeEventSource,
    CustomEvent: class { constructor(type, init) { this.type = type; this.detail = init?.detail; } },
    performance: window.performance,
  };
  Object.assign(window, {
    setTimeout: clock.setTimeout, clearTimeout: clock.clearTimeout,
    setInterval: clock.setInterval, clearInterval: clock.clearInterval,
    fetch: server.fetch,
  });
  journalContext(context);
  const document = makeDocument(context);
  document.documentElement = { getAttribute: (name) => (name === 'data-build' ? servedBy : null) };
  context.document = document;
  window.document = document;
  const windowEvents = new FakeEventTarget();
  window.addEventListener = windowEvents.addEventListener.bind(windowEvents);
  window.removeEventListener = windowEvents.removeEventListener.bind(windowEvents);
  window.dispatchEvent = windowEvents.dispatchEvent.bind(windowEvents);
  for (const name of scripts) {
    vm.runInContext(staticSource(name), context, { filename: name });
  }
  return { clock, server, window, document, reloads, assigned, consolePushes, eventSources, context, consoleErrors };
}

let cases = 0;
const queue = [];
function asyncCase(name, fn) {
  queue.push(async () => {
    try {
      await fn();
      cases += 1;
    } catch (error) {
      error.message = name + ': ' + error.message;
      throw error;
    }
  });
}

function settledState(promise) {
  const state = { done: false, value: undefined, error: undefined };
  promise.then(
    (value) => { state.done = true; state.value = value; },
    (error) => { state.done = true; state.error = error; },
  );
  return state;
}

// ---- read bounds

asyncCase('bounds: a read whose body stops sending ends in an error at the stall bound', async () => {
  const page = makePage();
  const read = settledState(page.window.apiJson('/app/home/api/pulse'));
  await flush();
  const body = page.server.last().respondStreaming(200, { 'Content-Type': 'application/json' });
  body.push('{"a":');
  await page.clock.advance(19000);
  assert.strictEqual(read.done, false, 'still within the stall bound');
  await page.clock.advance(1500);
  assert.strictEqual(read.done, true, 'ended at the stall bound');
  assert.strictEqual(read.error?.name, 'TimeoutError');
  assert.strictEqual(page.server.calls.length, 1, 'a read past its bound is not retried');
});

asyncCase('bounds: a slow read that keeps sending bytes is never cut off', async () => {
  const page = makePage();
  const read = settledState(page.window.apiJson('/app/home/api/pulse'));
  await flush();
  const body = page.server.last().respondStreaming(200);
  body.push('{"parts":[');
  for (let i = 0; i < 12; i += 1) {
    await page.clock.advance(15000);
    body.push('1,');
  }
  body.push('2]}');
  body.end();
  await flush();
  assert.strictEqual(read.error, undefined);
  assert.deepStrictEqual(read.value.parts.length, 13, 'three minutes of trickle arrives whole');
});

asyncCase('bounds: no first byte by the bound ends the read; a coalesced route gets twice as long', async () => {
  const page = makePage();
  const pulse = settledState(page.window.apiJson('/app/home/api/pulse'));
  const health = settledState(page.window.apiJson('/app/health/api/state'));
  await page.clock.advance(30500);
  assert.strictEqual(pulse.error?.name, 'TimeoutError');
  assert.strictEqual(health.done, false, 'the coalesced read is still within its bound');
  await page.clock.advance(30000);
  assert.strictEqual(health.error?.name, 'TimeoutError');
  assert.ok(page.server.calls.every((call) => call.aborted), 'both requests were cut short');
});

asyncCase('bounds: a write has no deadline, so it is never reported failed while it may succeed', async () => {
  const page = makePage();
  const write = settledState(page.window.apiJson('/app/home/api/approve', { method: 'POST', body: '{}' }));
  await page.clock.advance(5 * 60 * 1000);
  assert.strictEqual(write.done, false, 'the write is still waiting on its answer');
  page.server.last().respond(200, '{"ok":true}');
  await flush();
  assert.deepStrictEqual(write.value, { ok: true });
});

asyncCase('bounds: the page\'s own fetch reads are bounded too, and its writes are left alone', async () => {
  const page = makePage();
  const read = settledState(page.window.fetch('/app/stats/api/usage?day=20261101'));
  const write = settledState(page.window.fetch('/app/settings/api/x', { method: 'PUT' }));
  const outside = settledState(page.window.fetch('https://example.invalid/x'));
  const stream = settledState(page.window.fetch('/sse/events'));
  await page.clock.advance(31000);
  assert.strictEqual(read.error?.name, 'TimeoutError');
  assert.strictEqual(write.done, false);
  assert.strictEqual(outside.done, false);
  assert.strictEqual(stream.done, false);
});

asyncCase('bounds: bodyless replies release the caller, park listener and clock at headers', async () => {
  for (const [method, status] of [['HEAD', 404], ['GET', 204], ['HEAD', 200], ['GET', 200]]) {
    const page = makePage();
    const caller = new AbortController();
    const listeners = () => getEventListeners(caller.signal, 'abort').length;
    const pending = page.window.fetch('/static/0123456789abcdef/app.js', { method, signal: caller.signal });
    const call = page.server.last();
    assert.deepStrictEqual([page.clock.count(), listeners()], [1, 1]);
    const stream = status === 200 ? call.respondStreaming() : call.respond(status, null);
    const answer = await pending;
    assert.strictEqual(answer.status, status);
    if (!stream) assert.strictEqual(answer.body, null);
    if (stream && method === 'GET') {
      assert.deepStrictEqual([page.clock.count(), listeners()], [1, 1]);
      stream.end();
      assert.strictEqual(await answer.text(), '');
    }
    assert.deepStrictEqual([page.clock.count(), listeners()], [0, 0]);
    page.window.solDashboardHost = { onScreen: false };
    page.window.dispatchEvent({ type: 'sol-host-state' });
    caller.abort();
    assert.strictEqual(call.aborted, false);
  }
});

// ---- retries

for (const status of [502, 503, 504]) {
  asyncCase(`retries: a read retries a gateway ${status}, at most twice`, async () => {
    const page = makePage();
    const read = settledState(page.window.apiJson('/app/home/api/pulse'));
    await flush();
    page.server.last().respond(status, '');
    await page.clock.advance(1500);
    assert.strictEqual(page.server.calls.length, 2, 'first retry after about a second');
    page.server.last().respond(status, '');
    await page.clock.advance(4000);
    assert.strictEqual(page.server.calls.length, 3, 'second retry after about three seconds');
    page.server.last().respond(status, '');
    await page.clock.advance(10000);
    assert.strictEqual(page.server.calls.length, 3, 'no third retry');
    assert.strictEqual(read.error?.status, status);
  });
}

asyncCase('retries: a read retries a dropped connection and succeeds when it comes back', async () => {
  const page = makePage();
  const read = settledState(page.window.apiJson('/app/home/api/pulse'));
  await flush();
  page.server.last().failTransport();
  await page.clock.advance(1500);
  page.server.last().respond(200, '{"ok":1}');
  await flush();
  assert.deepStrictEqual(read.value, { ok: 1 });
  assert.strictEqual(page.server.calls.length, 2);
});

asyncCase('retries: a write and a 4xx are never retried, nor a refusal from the phone\'s proxy', async () => {
  const page = makePage();
  const write = settledState(page.window.apiJson('/app/home/api/approve', { method: 'POST' }));
  await flush();
  page.server.last().respond(503, '');
  await page.clock.advance(10000);
  assert.strictEqual(page.server.calls.length, 1, 'a write is sent once');
  assert.strictEqual(write.error?.status, 503);
  for (const status of [400, 404, 409]) {
    const before = page.server.calls.length;
    const read = settledState(page.window.apiJson('/app/home/api/pulse'));
    await flush();
    page.server.last().respond(status, '');
    await page.clock.advance(10000);
    assert.strictEqual(page.server.calls.length, before + 1, `${status} is not retried`);
    assert.strictEqual(read.error?.status, status);
  }
  const before = page.server.calls.length;
  const refused = settledState(page.window.apiJson('/app/home/api/pulse'));
  await flush();
  page.server.last().respond(403, '', { 'X-SPL-Loopback-Refused': 'x' });
  await page.clock.advance(10000);
  assert.strictEqual(page.server.calls.length, before + 1, 'the proxy\'s refusal is not retried');
  assert.strictEqual(refused.done, true);
});

// ---- what a failed read says about the journal

// One read through the page's own apiJson, ended the way `end` ends it.
async function failedRead(end, { opts, wait = 20000, page = makePage({ scripts: ['api.js', 'store.js'] }) } = {}) {
  const read = settledState(page.window.apiJson('/app/home/api/pulse', opts));
  await flush();
  for (let sent = 0; sent < page.server.calls.length; sent += 1) {
    end(page.server.calls[sent], page);
    await page.clock.advance(wait);
  }
  assert.strictEqual(read.done, true, 'the read ended');
  assert.ok(read.error, 'in an error');
  return { page, error: read.error, outcome: page.window.readOutcome?.(read.error) };
}
const quiet = { noAuthRedirect: true };
const cutBody = (status) => (call) => {
  const body = call.respondStreaming(status, JSON_TYPE);
  body.push('{"reason_code":');
  body.fail(new TypeError('network error'));
};
const answering = (response) => {
  const page = makePage({ scripts: ['api.js', 'store.js'] });
  page.context.fetch = async () => response;
  return { page };
};

asyncCase('outcomes: no usable answer is transient', async () => {
  const ends = {
    'dropped connection': [(call) => call.failTransport()],
    'no first byte': [() => {}, { wait: 31000 }],
    'body stalls': [(call) => call.respondStreaming(200, JSON_TYPE).push('{'), { wait: 21000 }],
    'body cut': [cutBody(200)],
    'the proxy is busy, three times': [(call) => call.respond(503, '')],
    'no status': [() => {}, answering(Response.error())],
  };
  for (const [name, [end, options]] of Object.entries(ends)) {
    assert.strictEqual((await failedRead(end, options)).outcome, 'transient', name);
  }
});

asyncCase('outcomes: a refusal is denied, even when its body is lost', async () => {
  const setup = new Response('<html></html>', { status: 200, headers: { 'Content-Type': 'text/html' } });
  Object.defineProperties(setup, { redirected: { value: true }, url: { value: ORIGIN + '/init/' } });
  const ends = {
    '401': [(call) => call.respond(401, '')],
    '401, no redirect': [(call) => call.respond(401, '{}', JSON_TYPE), { opts: quiet }],
    'pairing removed': [(call) => call.respond(403, '{"reason_code":"pl_revoked"}', JSON_TYPE), { opts: quiet }],
    'the phone\'s proxy': [(call) => call.respond(403, '', { 'X-SPL-Loopback-Refused': 'x' })],
    'setup not finished': [() => {}, answering(setup)],
    '403 with its body cut': [cutBody(403), { opts: quiet }],
    'the browser lost access': [(call) => call.respond(409, '{"reason_code":"local_access_closed"}', JSON_TYPE)],
  };
  for (const [name, [end, options]] of Object.entries(ends)) {
    assert.strictEqual((await failedRead(end, options)).outcome, 'denied', name);
  }
});

asyncCase('outcomes: the closed gate never refuses a change for the endpoint', async () => {
  const refusals = { 'its status': [400, 409], 'a function': () => true, 'its reason': ['local_access_closed', 'changed'] };
  for (const [name, refused] of Object.entries(refusals)) {
    for (const [reason, expected] of [['local_access_closed', 'denied'], ['changed', 'refused']]) {
      const page = makePage({ scripts: ['api.js'] });
      const write = settledState(page.window.apiJson('/app/thing', { ...quiet, method: 'PUT' }));
      await flush();
      page.server.calls[0].respond(409, JSON.stringify({ reason_code: reason }), JSON_TYPE);
      await flush();
      assert.strictEqual(page.window.writeOutcome(write.error, { refused }), expected, `${name}, ${reason}`);
    }
  }
});

asyncCase('outcomes: an answer that is no use is failed, even when its body is lost', async () => {
  const ends = {
    '500': [(call) => call.respond(500, '{"error":"no"}', JSON_TYPE)],
    '404': [(call) => call.respond(404, '')],
    'another 409': [(call) => call.respond(409, '{"reason_code":"changed"}', JSON_TYPE)],
    '200 that is not json': [(call) => call.respond(200, '<html>', JSON_TYPE)],
    '500 with its body cut': [cutBody(500)],
  };
  for (const [name, [end, options]] of Object.entries(ends)) {
    assert.strictEqual((await failedRead(end, options)).outcome, 'failed', name);
  }
});

asyncCase('outcomes: only a read\'s own failure is ever transient', async () => {
  const page = makePage({ scripts: ['api.js', 'store.js'] });
  const inView = vm.runInContext('(() => { try { null.x; } catch (error) { return error; } })()', page.context);
  const looksLikeOne = Object.assign(new page.window.ApiError({ status: 503, serverMessage: 'x' }));
  for (const error of [inView, new TypeError('Failed to fetch'), looksLikeOne, null, undefined, 'gone']) {
    assert.strictEqual(page.window.readOutcome(error), 'failed');
  }
});

// A write whose reply is lost may still have been saved. Calling that a drop
// would let a view carry on as if nothing had happened.
asyncCase('outcomes: a write is sent once and never has one', async () => {
  const ends = {
    'reply lost': (call) => call.failTransport(),
    'answered 503': (call) => call.respond(503, '{}', JSON_TYPE),
    'body cut': cutBody(200),
    'refused': (call) => call.respond(403, '{}', JSON_TYPE),
  };
  for (const through of ['apiJson', 'store']) {
    const said = {};
    for (const [name, end] of Object.entries(ends)) {
      const page = makePage({ scripts: ['api.js', 'store.js'] });
      const reads = page.window.SolStore.scope(page.window.SolStore.createAbort().signal);
      const ask = through === 'store' ? reads.read : page.window.apiJson;
      const write = settledState(ask('/app/home/api/approve', { method: 'POST', body: '{}', noAuthRedirect: true }));
      await flush();
      end(page.server.last());
      await page.clock.advance(20000);
      assert.strictEqual(page.server.calls.length, 1, `${name}: sent once through ${through}`);
      assert.ok(write.error, `${name}: rejects`);
      said[name] = page.window.readOutcome(write.error);
    }
    assert.deepStrictEqual(said, {
      'reply lost': 'failed', 'answered 503': 'failed', 'body cut': 'failed', 'refused': 'failed',
    }, through);
  }
});

// Every abort made by the store rejects with one shared object, so an outcome
// kept for it would reach reads, and writes, that have nothing to do with it.
asyncCase('outcomes: a caller\'s own abort has none, whatever had arrived', async () => {
  const page = makePage({ scripts: ['api.js', 'store.js'] });
  const errors = {};
  const cancelled = async (name, opts, begin) => {
    const controller = page.window.SolStore.createAbort();
    const request = settledState(page.window.apiJson('/app/home/api/pulse', { ...opts, noAuthRedirect: true, signal: controller.signal }));
    await flush();
    begin?.(page.server.last());
    await flush();
    controller.abort();
    await flush();
    assert.strictEqual(request.error?.name, 'AbortError', name);
    errors[name] = request.error;
  };
  await cancelled('nothing', {});
  for (const status of [200, 403, 500]) {
    await cancelled(`headers of a ${status}`, {}, (call) => call.respondStreaming(status, JSON_TYPE));
  }
  await cancelled('a write', { method: 'POST', body: '{}' });
  const said = Object.values(errors).map((error) => page.window.readOutcome(error));
  assert.deepStrictEqual(said, ['failed', 'failed', 'failed', 'failed', 'failed']);

  const controller = new AbortController();
  page.context.fetch = (_url, init) => new Promise((_resolve, reject) => {
    init.signal.addEventListener('abort', () => reject(init.signal.reason), { once: true });
  });
  const read = settledState(page.window.apiJson('/app/home/api/pulse', { signal: controller.signal }));
  await flush();
  controller.abort('no longer needed');
  await flush();
  assert.strictEqual(read.error, 'no longer needed', 'the caller gets its own reason back');
});

// A host can put its own fetch in place, and one that rejects with a bare value
// must still reach the caller as that value.
asyncCase('outcomes: a rejection that is not an object reaches the caller as it was', async () => {
  for (const reason of ['offline', null, undefined, 0]) {
    for (const through of ['apiJson', 'store']) {
      const page = makePage({ scripts: ['api.js', 'store.js'] });
      page.context.fetch = () => Promise.reject(reason);
      const reads = page.window.SolStore.scope(page.window.SolStore.createAbort().signal);
      const read = settledState((through === 'store' ? reads.read : page.window.apiJson)('/app/home/api/pulse'));
      await page.clock.advance(20000);
      assert.strictEqual(read.done, true, `${reason} through ${through}`);
      assert.strictEqual(read.error, reason, `${reason} through ${through}`);
      assert.strictEqual(page.window.readOutcome(read.error), 'failed');
    }
  }
});

asyncCase('outcomes: a plain fetch tells a lost answer too, before the body or during it', async () => {
  const page = makePage({ scripts: ['api.js', 'store.js'] });
  const mount = page.window.SolStore.createAbort();
  const reads = page.window.SolStore.scope(mount.signal);
  const before = settledState(reads.fetch('/app/home/api/pulse'));
  await flush();
  page.server.last().failTransport();
  await flush();
  assert.strictEqual(page.window.readOutcome(before.error), 'transient');
  const during = settledState(reads.fetch('/app/home/api/pulse').then((response) => response.json()));
  await flush();
  cutBody(200)(page.server.last());
  await flush();
  assert.ok(during.error, 'the body ended early');
  assert.strictEqual(page.window.readOutcome(during.error), 'transient');
  const controller = page.window.SolStore.createAbort();
  const stopped = settledState(reads.fetch('/app/home/api/pulse', { signal: controller.signal }));
  await flush();
  controller.abort();
  await flush();
  assert.strictEqual(page.window.readOutcome(stopped.error), 'failed', 'a read its caller stopped says nothing');
});

// The journal can save a change and then answer 500, or lose the reply, so
// only a refusal the caller vouches for, or an answer from in front of the
// journal, proves anything.
asyncCase('outcomes: a failed write is unknown unless something proves otherwise', async () => {
  const listed = [409, 'pin_required', 503, 500];
  const ends = {
    'reply lost': [(call) => call.failTransport(), 'unknown'],
    'body cut': [cutBody(200), 'unknown'],
    '500 after it was saved': [(call) => call.respond(500, '{}', JSON_TYPE), 'unknown'],
    '503 from a gateway': [(call) => call.respond(503, '', {}), 'unknown'],
    '200 that is not json': [(call) => call.respond(200, '<html>', JSON_TYPE), 'unknown'],
    'an unlisted 422': [(call) => call.respond(422, '{}', JSON_TYPE), 'unknown'],
    'a listed status': [(call) => call.respond(409, '{}', JSON_TYPE), 'refused'],
    'a listed reason with a 503': [(call) => call.respond(503, '{"reason_code":"pin_required"}', JSON_TYPE), 'refused'],
    'a listed reason with a 403': [(call) => call.respond(403, '{"reason_code":"pin_required"}', JSON_TYPE), 'refused'],
    '401': [(call) => call.respond(401, '{}', JSON_TYPE), 'denied'],
    'pairing removed': [(call) => call.respond(403, '{"reason_code":"pl_revoked"}', JSON_TYPE), 'denied'],
    'the phone\'s proxy': [(call) => call.respond(403, '', { 'X-SPL-Loopback-Refused': 'x' }), 'not_sent'],
  };
  for (const [name, [end, expected]] of Object.entries(ends)) {
    const page = makePage({ scripts: ['api.js', 'store.js'] });
    const write = settledState(page.window.apiJson('/app/home/api/approve', { method: 'POST', body: '{}', noAuthRedirect: true }));
    await flush();
    end(page.server.last());
    await page.clock.advance(20000);
    assert.strictEqual(page.server.calls.length, 1, `${name}: sent once`);
    assert.strictEqual(page.window.writeOutcome(write.error, { refused: listed }), expected, name);
    assert.strictEqual(page.window.writeOutcome(write.error, { refused: () => false }), expected === 'refused' ? (name.endsWith('403') ? 'denied' : 'unknown') : expected, `${name}, nothing listed`);
    assert.strictEqual(page.window.readOutcome(write.error), 'failed', name);
  }
  const page = makePage({ scripts: ['api.js'] });
  for (const error of [new TypeError('x'), null, undefined, 'gone', { status: 409, reasonCode: 'pin_required' }]) {
    assert.strictEqual(page.window.writeOutcome(error, { refused: listed }), 'unknown');
  }
});

// A browser that finds its connection cut can send a request again by itself.
// The name goes with it, so the journal tells the copy from another change.
const NAME = 'X-Solstone-Change';
const nameOf = (call) => new Headers(call.init.headers).get(NAME);

asyncCase('names: every change has its own, whichever way it is sent, and keeps what else it says', async () => {
  const page = makePage({ scripts: ['api.js'] });
  const { window } = page;
  const body = '{"a":1}';
  const sends = [
    () => window.apiJson('/app/x/api/add', { method: 'POST', body, headers: { 'Content-Type': 'application/json', 'If-Match': 'v1' } }),
    () => window.apiJson('/app/x/api/add', { method: 'put', body }),
    () => window.fetch('/app/x/api/add', { method: 'PATCH', body, headers: new Headers({ 'If-Match': 'v1' }) }),
    () => window.fetch('/app/x/api/add', { method: 'DELETE', headers: [['If-Match', 'v1']] }),
    () => window.fetch('/app/x/api/add', { method: 'POST' }),
    () => window.fetch('/app/x/api/add', { method: 'POST' }),
  ];
  for (const send of sends) send().catch(() => {});
  await flush();
  const names = page.server.calls.map(nameOf);
  assert.strictEqual(names.length, sends.length);
  names.forEach((name) => assert.match(name, /^[0-9a-f]{32}$/));
  assert.strictEqual(new Set(names).size, sends.length, 'the same change sent again by the page is another one');
  const said = (at, name) => new Headers(page.server.calls[at].init.headers).get(name);
  assert.deepStrictEqual([said(0, 'Content-Type'), said(0, 'If-Match'), said(2, 'If-Match'), said(3, 'If-Match')], ['application/json', 'v1', 'v1', 'v1']);
  assert.strictEqual(page.server.calls[0].init.body, body);
});

asyncCase('names: a read has none, and nothing sent to another site has', async () => {
  const page = makePage({ scripts: ['api.js'] });
  const { window } = page;
  window.apiJson('/app/x/api/list').catch(() => {});
  window.fetch('/app/x/api/list').catch(() => {});
  window.fetch('/app/x/api/list', { method: 'HEAD' }).catch(() => {});
  window.fetch('https://elsewhere.test/hook', { method: 'POST', body: '{}' }).catch(() => {});
  await flush();
  assert.strictEqual(page.server.calls.length, 4);
  page.server.calls.forEach((call) => assert.strictEqual(nameOf(call), null, `${call.method} ${call.url}`));
});

asyncCase('names: a step of setup has none, because its page needs the answer to the second copy', async () => {
  const page = makePage({ scripts: ['api.js'] });
  const { window } = page;
  window.apiJson('/init/api/action', { method: 'POST', body: '{"action":"finalize"}' }).catch(() => {});
  window.fetch('/init/api/restore/start', { method: 'POST', body: '{}' }).catch(() => {});
  window.fetch('/app/x/api/add?from=/init/', { method: 'POST', body: '{}' }).catch(() => {});
  window.fetch('/initial', { method: 'POST', body: '{}' }).catch(() => {});
  await flush();
  assert.deepStrictEqual(page.server.calls.map((call) => nameOf(call) === null), [true, true, false, false]);
});

asyncCase('saveControl: a control keeps what the owner chose when nobody can say whether it was saved', async () => {
  const page = makePage();
  for (const name of ['HTMLInputElement', 'HTMLSelectElement', 'HTMLTextAreaElement']) page.context[name] = class {};
  page.window.SolWrites = { unsettledText: (state) => `it is ${state}` };
  page.window.AppServices = { escapeHtml: String };
  const plain = { 'content-type': 'application/json' };
  for (const [why, answer, checked, words] of [
    ['a reply that was lost', (call) => call.failTransport(), true, 'it is unconfirmed'],
    ['a copy whose name was taken', (call) => call.respond(500, '{"reason_code":"change_already_taken"}', { 'content-type': 'application/json; solstone-change=taken' }), true, 'it is unconfirmed'],
    ['a journal that failed', (call) => call.respond(500, '{"error":"the disk is full"}', plain), true, 'the disk is full'],
    ['a refusal', (call) => call.respond(400, '{"error":"no such place"}', plain), false, 'no such place'],
    ['a refusal without a reason', (call) => call.respond(404, '{}', plain), false, 'that did not work'],
  ]) {
    const box = Object.assign(new page.context.HTMLInputElement(), { type: 'checkbox', defaultChecked: false, checked: true });
    const said = [];
    const errorHost = { querySelector: () => null, insertAdjacentHTML: (_, html) => said.push(html) };
    const before = page.server.calls.length;
    const saving = page.window.saveControl({ el: box, errorHost, failureText: 'that did not work', fetchArgs: ['/app/settings/api/x', { method: 'PUT', body: '{}' }] });
    await flush();
    const calls = page.server.calls.slice(before);
    assert.strictEqual(calls.length, 1, why);
    answer(calls[0]);
    await assert.rejects(saving);
    assert.strictEqual(box.checked, checked, why);
    assert.strictEqual(said.length, 1, why);
    assert.ok(said[0].includes(words), `${why}: ${said[0]}`);
  }
});

asyncCase('a change is told of once it is answered, refused or lost, and a read never is', async () => {
  const page = makePage({ scripts: ['api.js'] });
  const { window } = page;
  let told = 0;
  window.addEventListener('sol:change-answered', () => { told += 1; });
  const send = (url, options) => { window.fetch(url, options).catch(() => {}); };
  send('/app/x/api/list');
  send('https://elsewhere.test/hook', { method: 'POST' });
  for (let at = 0; at < 3; at += 1) send('/app/x/api/add', { method: 'POST' });
  window.apiJson('/app/x/api/add', { method: 'PUT', body: '{}' }).catch(() => {});
  await flush();
  assert.strictEqual(told, 0, 'not before the journal has answered');
  const [list, elsewhere, saved, refused, lost, put] = page.server.calls;
  list.respond(200, '{}', JSON_TYPE);
  elsewhere.respond(200, '{}', JSON_TYPE);
  await flush();
  assert.strictEqual(told, 0);
  saved.respond(200, '{}', JSON_TYPE);
  refused.respond(409, '{}', JSON_TYPE);
  lost.failTransport();
  put.respond(200, '{}', JSON_TYPE);
  await flush();
  assert.strictEqual(told, 4);
});

asyncCase('a change is told of again when its answer is all there, also one that is cut off, and a read never is', async () => {
  const page = makePage({ scripts: ['api.js'] });
  const { window } = page;
  const told = [];
  for (const type of ['sol:change-answered', 'sol:change-read']) window.addEventListener(type, () => told.push(type.slice(11)));
  const ends = [];
  window.apiJson('/app/x/api/list').then(() => ends.push('read'), () => ends.push('read'));
  window.apiJson('/app/x/api/add', { method: 'PUT', body: '{}' }).then(() => ends.push('saved'), () => ends.push('refused'));
  window.apiJson('/app/x/api/add', { method: 'POST', body: '{}' }).then(() => ends.push('saved'), () => ends.push('cut off'));
  await flush();
  const [list, slow, cut] = page.server.calls;
  list.respond(200, '{}', JSON_TYPE);
  const body = slow.respondStreaming(400, JSON_TYPE);
  body.push('{"error":');
  await flush();
  assert.deepStrictEqual([told, ends], [['answered'], ['read']], 'the head of it says nothing yet');
  body.push('"no"}');
  body.end();
  await flush();
  assert.deepStrictEqual([told, ends], [['answered', 'read'], ['read', 'refused']]);
  const lost = cut.respondStreaming(200, JSON_TYPE);
  lost.push('{');
  await flush();
  lost.fail(new TypeError('network error'));
  await flush();
  assert.deepStrictEqual([told, ends], [['answered', 'read', 'answered', 'read'], ['read', 'refused', 'cut off']]);
});

asyncCase('names: "already taken" is a lost reply, never a refusal, also where the view lists its status', async () => {
  for (const status of [500, 409]) {
    const page = makePage({ scripts: ['api.js'] });
    const { window } = page;
    let restored = 0;
    window.solDashboardHost = { onScreen: true, sending: () => 0, restoreAccess: async () => { restored += 1; return false; } };
    const taken = (call) => call.respond(status, '{"reason_code":"change_already_taken"}', { 'content-type': 'application/json; solstone-change=taken' });
    const write = settledState(window.apiJson('/app/x/api/add', { method: 'POST', body: '{}' }));
    const raw = settledState(window.fetch('/app/x/api/add', { method: 'POST', body: '{}' }));
    await flush();
    page.server.calls.forEach(taken);
    await page.clock.advance(20000);
    assert.strictEqual(window.writeOutcome(write.error, { refused: [status, 'change_already_taken'] }), 'unknown', `${status}`);
    assert.strictEqual(raw.error?.name, 'TypeError', 'a bare fetch fails as it does for a lost reply');
    assert.strictEqual(page.server.calls.length, 2, 'nothing is sent again');
    assert.strictEqual(restored, 0);
  }
});

// A phone's browser can send a change again by itself after its connection was
// replaced. The proxy refuses the second copy; the first may have arrived.
asyncCase('outcomes: a proxy\'s refusal says nothing once the change may have been cut off on its way', async () => {
  const told = (page, hidden) => {
    page.document.hidden = hidden;
    page.document.dispatchEvent({ type: 'visibilitychange' });
  };
  const cut = {
    'the page was hidden': (page) => { told(page, true); told(page, false); },
    'the link was lost': (page) => page.links.forEach((fn) => { fn(true); fn(false); })
  };
  const refused = (call) => call.respond(403, '', { 'X-SPL-Loopback-Refused': 'x' });
  for (const [how, happen] of Object.entries(cut)) {
    const page = makePage({ scripts: ['api.js'] });
    page.links = [];
    page.window.appEvents.onLink = (fn) => page.links.push(fn);
    const send = () => settledState(page.window.apiJson('/app/home/api/approve', { method: 'POST', body: '{}' }));
    const write = send();
    await flush();
    happen(page);
    refused(page.server.last());
    await flush();
    assert.strictEqual(page.window.writeOutcome(write.error), 'unknown', how);
    // One of the journal's own does, unless a restart lost the link: a second
    // copy is told its name is taken, and a restart forgets the names.
    const second = send();
    await flush();
    happen(page);
    page.server.last().respond(409, '{"reason_code":"taken"}', JSON_TYPE);
    await flush();
    assert.strictEqual(page.window.writeOutcome(second.error, { refused: ['taken'] }), how === 'the link was lost' ? 'unknown' : 'refused', how);
    // One sent after that was cut by nothing.
    const next = send();
    await flush();
    refused(page.server.last());
    await flush();
    assert.strictEqual(page.window.writeOutcome(next.error), 'not_sent', how);
    assert.strictEqual(page.server.calls.length, 3, `${how}: nothing is sent again`);
  }
});

// Setup, and a page behind the PIN, have api.js and no live stream.
asyncCase('a page with no stream reads, sends its changes, and tells what became of them', async () => {
  const ends = {
    saved: [(call) => call.respond(200, '{"ok":true}', JSON_TYPE), null],
    'reply lost': [(call) => call.failTransport(), 'unknown'],
    'refused by the phone\'s proxy': [(call) => call.respond(403, '', { 'X-SPL-Loopback-Refused': 'x' }), 'not_sent'],
    'listed as refused': [(call) => call.respond(409, '{}', JSON_TYPE), 'refused'],
  };
  for (const [how, [end, expected]] of Object.entries(ends)) {
    const page = makePage({ scripts: ['api.js'] });
    delete page.window.appEvents;
    delete page.window.solMoves;
    const read = settledState(page.window.apiJson('/init/api/state'));
    await flush();
    page.server.last().respond(200, '{"step":1}', JSON_TYPE);
    await flush();
    assert.deepStrictEqual(read.value, { step: 1 }, how);
    const write = settledState(page.window.apiJson('/init/api/name', { method: 'POST', body: '{}' }));
    await flush();
    assert.strictEqual(page.server.calls.length, 2, `${how}: it is sent`);
    end(page.server.last());
    await flush();
    if (expected) assert.strictEqual(page.window.writeOutcome(write.error, { refused: [409] }), expected, how);
    else assert.deepStrictEqual(write.value, { ok: true }, how);
  }
});

asyncCase('outcomes: a view\'s read through the store says the same', async () => {
  const page = makePage({ scripts: ['api.js', 'store.js'] });
  const reads = page.window.SolStore.scope(page.window.SolStore.createAbort().signal);
  const read = settledState(reads.read('/app/home/api/pulse', { fresh: true }));
  await flush();
  for (let sent = 0; sent < page.server.calls.length; sent += 1) {
    page.server.calls[sent].failTransport();
    await page.clock.advance(5000);
  }
  assert.strictEqual(page.window.readOutcome(read.error), 'transient');
});

// ---- generations: a view's reads end with its mount; the shell's don't

asyncCase('generations: a view read from an older mount is aborted and never answers', async () => {
  const page = makePage();
  const old = settledState(page.window.apiJson('/app/home/api/pulse'));
  const shell = settledState(page.window.apiJson('/api/shell', { scope: 'shell' }));
  await flush();
  page.window.beginViewGeneration();
  await flush();
  assert.strictEqual(page.server.calls[0].aborted, true, 'the old view\'s read was stopped');
  assert.strictEqual(page.server.calls[1].aborted, false, 'the shell\'s read is untouched');
  page.server.calls[1].respond(200, '{"apps":[]}');
  await page.clock.advance(120000);
  assert.strictEqual(old.done, false, 'and its answer, or its error, never reaches the page');
  assert.deepStrictEqual(shell.value, { apps: [] });
  const fresh = settledState(page.window.apiJson('/app/home/api/pulse'));
  await flush();
  page.server.last().respond(200, '{"fresh":true}');
  await flush();
  assert.deepStrictEqual(fresh.value, { fresh: true }, 'the new mount\'s reads answer');
});

asyncCase('generations: a caller\'s own abort still rejects, as before', async () => {
  const page = makePage();
  const controller = new AbortController();
  const read = settledState(page.window.apiJson('/app/home/api/pulse', { signal: controller.signal }));
  await flush();
  controller.abort();
  await flush();
  assert.strictEqual(read.error?.name, 'AbortError');
});

// ---- abort reasons and what an abort leaves running

asyncCase('bounds: an aborted read whose body nobody reads keeps no stall clock', async () => {
  const page = makePage();
  const before = page.clock.count();
  const caller = new AbortController();
  const got = settledState(page.window.fetch('/app/home/api/pulse', { signal: caller.signal }));
  await flush();
  // A body that has sent what it has, with nobody reading it.
  page.server.last().respondStreaming(200, JSON_TYPE).push('{"n":');
  await flush();
  assert.ok(got.value, 'the headers are in');
  assert.strictEqual(page.clock.count(), before + 1, 'the stall clock runs while the body is open');
  caller.abort();
  await flush();
  assert.strictEqual(page.clock.count(), before, 'the abort ends the stall clock with the read');
  await page.clock.advance(25000);
  assert.strictEqual(page.clock.count(), before);
});

asyncCase('aborts: a read cut off by a new mount is aborted with the one reason built at load', async () => {
  const page = makePage();
  const first = settledState(page.window.apiJson('/app/home/api/pulse'));
  await flush();
  page.window.beginViewGeneration();
  await flush();
  const second = settledState(page.window.apiJson('/app/home/api/pulse'));
  await flush();
  page.window.beginViewGeneration();
  await flush();
  const [a, b] = page.server.calls.map((call) => call.init.signal.reason);
  assert.strictEqual(a?.name, 'AbortError');
  assert.strictEqual(a, b, 'the same reason both times, so no abort builds one');
  assert.strictEqual(first.done, false);
  assert.strictEqual(second.done, false);
});

asyncCase('aborts: a caller\'s reason is passed on, through the read and its retry wait', async () => {
  const page = makePage();
  const caller = new AbortController();
  const reason = new DOMException('left', 'AbortError');
  settledState(page.window.apiJson('/app/home/api/pulse', { signal: caller.signal }));
  await flush();
  caller.abort(reason);
  await flush();
  assert.strictEqual(page.server.last().init.signal.reason, reason, 'the request ends with the caller\'s reason');
  // A read waiting to retry a dropped connection rejects with it too.
  const waiting = new AbortController();
  const retry = settledState(page.window.apiJson('/app/home/api/briefing', { signal: waiting.signal }));
  await flush();
  page.server.last().failTransport();
  await flush();
  const again = new DOMException('left again', 'AbortError');
  waiting.abort(again);
  await flush();
  assert.strictEqual(retry.error, again, 'the retry wait settles with the reason it was aborted with');
});

asyncCase('aborts: early reads are ended with the reason built at load, adopted, refetched or left', async () => {
  const page = makePage();
  const generation = settledState(page.window.apiJson('/app/home/api/pulse'));
  await flush();
  page.window.beginViewGeneration();
  await flush();
  const built = page.server.calls[0].init.signal.reason;
  assert.strictEqual(generation.done, false);
  // Adopted, then the mount ends.
  earlyTable(page);
  const adopted = earlyRead(page, '/app/home/api/briefing');
  settledState(page.window.apiJson('/app/home/api/briefing'));
  await flush();
  page.window.beginViewGeneration();
  await flush();
  assert.strictEqual(adopted.controller.signal.reason, built, 'an adopted read ends with the reason');
  // Answered with the wrong type, so asked again.
  earlyTable(page);
  const wrong = earlyAnswer(page, '/app/home/api/stats', new Response('<p>', { status: 200, headers: { 'Content-Type': 'text/html' } }));
  settledState(page.window.apiJson('/app/home/api/stats'));
  await flush();
  assert.strictEqual(wrong.signal.reason, built, 'a read asked again ends with the reason');
  // Left for nothing to take.
  earlyTable(page);
  const left = earlyRead(page, '/app/home/api/events');
  page.window.settleEarly();
  assert.strictEqual(left.controller.signal.reason, built, 'an unclaimed read ends with the reason');
});

asyncCase('aborts: a deadline aborts with its own error, never with the view\'s reason', async () => {
  const page = makePage();
  const read = settledState(page.window.apiJson('/app/home/api/pulse'));
  const plain = settledState(page.window.fetch('/app/home/api/briefing'));
  await page.clock.advance(30500);
  for (const call of page.server.calls) {
    assert.ok(call.init.signal.reason instanceof page.window.ReadDeadlineError, call.url + ' ends with its deadline');
  }
  assert.strictEqual(read.error?.name, 'TimeoutError');
  assert.strictEqual(plain.error?.name, 'TimeoutError');
});

// ---- the mount

// ---- reads started in the page's head

function earlyTable(page, view = 'x') {
  const table = { view, claimed: false, reads: Object.create(null), stats: {} };
  page.window.__solEarly = table;
  return table;
}

function earlyRead(page, path, expect = 'json') {
  const table = page.window.__solEarly;
  const controller = new AbortController();
  const response = page.server.fetch(path, { signal: controller.signal });
  response.catch(() => {});
  table.reads[ORIGIN + path] = { response, controller, startedAt: page.context.Date.now(), expect };
  return { controller, call: page.server.last() };
}

function earlyAnswer(page, path, response, expect = 'json') {
  const controller = new AbortController();
  page.window.__solEarly.reads[ORIGIN + path] = {
    response: Promise.resolve(response), controller, startedAt: page.context.Date.now(), expect,
  };
  return controller;
}

const JSON_TYPE = { 'Content-Type': 'application/json' };

asyncCase('early: a plain success is adopted and asked once', async () => {
  const page = makePage();
  earlyTable(page);
  const { call } = earlyRead(page, '/app/home/api/pulse');
  const read = settledState(page.window.apiJson('/app/home/api/pulse'));
  await flush();
  assert.strictEqual(page.server.calls.length, 1, 'no second request');
  call.respond(200, '{"a":1}', JSON_TYPE);
  await flush();
  assert.deepStrictEqual(JSON.parse(JSON.stringify(read.value)), { a: 1 });
  assert.strictEqual(page.window.__solEarly.stats.adopted, 1);
});

asyncCase('early: a plain fetch adopts by its exact address too', async () => {
  const page = makePage();
  earlyTable(page);
  const { call } = earlyRead(page, '/app/stats/api/stats');
  const read = settledState(page.window.fetch('/app/stats/api/stats', { credentials: 'same-origin' }));
  await flush();
  call.respond(200, '{"b":2}', JSON_TYPE);
  await flush();
  assert.strictEqual(page.server.calls.length, 1);
  assert.strictEqual(read.value.status, 200);
});

asyncCase('early: a Request keeps its headers and cancellation separate from the early read', async () => {
  const page = makePage();
  earlyTable(page);
  const path = '/app/home/api/pulse';
  const early = earlyRead(page, path);
  const caller = new AbortController();
  const request = new Request(ORIGIN + path, { headers: { 'X-Test': 'raw' }, signal: caller.signal });
  const read = page.window.fetch(request);
  const call = page.server.last();
  assert.strictEqual(call.url, path);
  assert.strictEqual(new Headers(call.init.headers || call.input.headers).get('X-Test'), 'raw');
  caller.abort();
  await assert.rejects(read, { name: 'AbortError' });
  assert.ok(call.aborted && !early.call.aborted);
  early.call.respond(200, '{"ok":true}', JSON_TYPE);
  assert.deepStrictEqual(await (await page.window.fetch(path)).json(), { ok: true });
  assert.strictEqual(page.server.calls.length, 2);
});

for (const by of ['apiJson', 'fetch']) {
  asyncCase(`early: ${by} discards the old deadline while confirming a resend`, async () => {
    for (const outcome of ['same', 'other', 'cancel']) {
      const page = makePage();
      const path = '/app/home/api/pulse';
      earlyTable(page);
      const { call } = earlyRead(page, path);
      await page.clock.advance(29999);
      let confirm;
      page.window.solDashboardLock = { sameForReads: () => new Promise(resolve => { confirm = resolve; }) };
      const caller = new AbortController();
      const read = settledState(page.window[by](path, { signal: caller.signal, retry: false }));
      await flush();
      call.respond(200, '<html>');
      await page.clock.advance(2);
      assert.strictEqual(page.server.calls.length, 1);
      if (outcome === 'cancel') caller.abort();
      confirm(outcome === 'other' ? 'other' : 'same');
      await page.clock.advance(29999);
      if (outcome === 'same') {
        assert.strictEqual(page.server.calls.length, 2);
        assert.ok(!read.done && !page.server.last().aborted);
        page.server.last().respond(200, '{"ok":true}', JSON_TYPE);
        await flush();
        assert.deepStrictEqual(by === 'fetch' ? await read.value.json() : read.value, { ok: true });
      } else {
        assert.strictEqual(page.server.calls.length, 1);
        assert.strictEqual(read.error?.name, outcome === 'cancel' ? 'AbortError' : 'TypeError');
      }
      assert.strictEqual(page.clock.count(), 0);
    }
  });
}

const UNUSABLE = [
  ['a redirect', () => ({ ok: true, status: 200, redirected: true, headers: new Headers(JSON_TYPE), body: null })],
  ['a 401', () => new Response('{}', { status: 401, headers: JSON_TYPE })],
  ['a 403', () => new Response('{}', { status: 403, headers: JSON_TYPE })],
  ['a page where JSON was expected', () => new Response('<html>', { status: 200, headers: { 'Content-Type': 'text/html' } })],
];
for (const [label, response] of UNUSABLE) {
  asyncCase(`early: ${label} is thrown away and the view asks through apiJson`, async () => {
    const page = makePage();
    earlyTable(page);
    earlyAnswer(page, '/app/home/api/pulse', response());
    const read = settledState(page.window.apiJson('/app/home/api/pulse'));
    await flush();
    assert.strictEqual(page.server.calls.length, 1, 'the real request went out');
    page.server.last().respond(200, '{"c":3}', JSON_TYPE);
    await flush();
    assert.strictEqual(read.value.c, 3);
    assert.strictEqual(page.window.__solEarly.stats.refetched, 1);
  });
}

asyncCase('early: a 401 on the real request still signs in, exactly as today', async () => {
  const page = makePage();
  let dropped = 0;
  page.window.SolWrites = { dropAll() { assert.deepStrictEqual(page.assigned, []); dropped += 1; } };
  earlyTable(page);
  earlyAnswer(page, '/app/home/api/pulse', new Response('{}', { status: 401, headers: JSON_TYPE }));
  const read = settledState(page.window.apiJson('/app/home/api/pulse'));
  await flush();
  page.server.last().respond(401, '{}', JSON_TYPE);
  await flush();
  assert.deepStrictEqual(page.assigned, ['/']);
  assert.strictEqual(dropped, 1, 'nothing of an unanswered change waits for whoever signs in next');
  assert.ok(read.error);
});

asyncCase('early: a gateway failure spends one of the two ordinary retries, never an extra one', async () => {
  const page = makePage();
  earlyTable(page);
  earlyAnswer(page, '/app/home/api/pulse', new Response('', { status: 503 }));
  const read = settledState(page.window.apiJson('/app/home/api/pulse'));
  await page.clock.advance(2000);
  assert.strictEqual(page.server.calls.length, 1, 'first retry');
  page.server.last().respond(503);
  await page.clock.advance(5000);
  assert.strictEqual(page.server.calls.length, 2, 'second and last retry');
  page.server.last().respond(503);
  await page.clock.advance(10000);
  assert.strictEqual(page.server.calls.length, 2, 'no third request');
  assert.ok(read.error);
});

asyncCase('early: in flight past the bound is kept, and expires with no second request', async () => {
  const page = makePage();
  earlyTable(page);
  earlyRead(page, '/app/stats/api/stats');
  await page.clock.advance(25000);
  const read = settledState(page.window.apiJson('/app/stats/api/stats'));
  await page.clock.advance(4000);
  assert.strictEqual(read.done, false, 'adopted, with what is left of its bound');
  await page.clock.advance(2000);
  assert.strictEqual(read.error?.name, 'TimeoutError');
  assert.strictEqual(read.error?.deadline, 'first-byte');
  assert.strictEqual(page.server.calls.length, 1, 'a read past its bound is not asked again');
});

asyncCase('early: a single-flight route keeps its own longer bound', async () => {
  const page = makePage();
  earlyTable(page);
  earlyRead(page, '/app/health/api/state');
  await page.clock.advance(40000);
  const read = settledState(page.window.apiJson('/app/health/api/state'));
  await page.clock.advance(15000);
  assert.strictEqual(read.done, false, 'inside the 60 s bound');
  await page.clock.advance(6000);
  assert.strictEqual(read.error?.name, 'TimeoutError');
  assert.strictEqual(page.server.calls.length, 1);
});

asyncCase('early: a near-miss address is never adopted', async () => {
  const page = makePage();
  earlyTable(page);
  earlyRead(page, '/app/entities/api/journal/summary?offset=0&limit=50');
  const read = settledState(page.window.apiJson('/app/entities/api/journal/summary?offset=0&limit=25'));
  await flush();
  assert.strictEqual(page.server.calls.length, 2, 'it asked for its own');
  page.server.last().respond(200, '{"own":true}', JSON_TYPE);
  await flush();
  assert.strictEqual(read.value.own, true);
});

asyncCase('early: taken once, so a later read of the same address asks the journal', async () => {
  const page = makePage();
  earlyTable(page);
  const { call } = earlyRead(page, '/app/home/api/pulse');
  const first = settledState(page.window.apiJson('/app/home/api/pulse'));
  await flush();
  call.respond(200, '{"n":1}', JSON_TYPE);
  await flush();
  assert.strictEqual(first.value.n, 1);
  const again = settledState(page.window.apiJson('/app/home/api/pulse'));
  await flush();
  assert.strictEqual(page.server.calls.length, 2);
  page.server.last().respond(200, '{"n":2}', JSON_TYPE);
  await flush();
  assert.strictEqual(again.value.n, 2);
});

asyncCase('early: settle aborts what nothing took, and nothing is adopted after it', async () => {
  const page = makePage();
  earlyTable(page);
  const { controller } = earlyRead(page, '/app/home/api/briefing');
  page.window.settleEarly();
  assert.strictEqual(controller.signal.aborted, true);
  assert.strictEqual(page.window.__solEarly.stats.unclaimed, 1);
  const read = settledState(page.window.apiJson('/app/home/api/briefing'));
  await flush();
  assert.strictEqual(page.server.calls.length, 2, 'asked for itself');
  page.server.last().respond(200, '{"d":1}', JSON_TYPE);
  await flush();
  assert.strictEqual(read.value.d, 1);
});

asyncCase('early: a view the owner left aborts the read and it is never drawn', async () => {
  const page = makePage();
  earlyTable(page, 'home');
  const { controller, call } = earlyRead(page, '/app/home/api/pulse');
  assert.strictEqual(page.window.claimEarlyView('settings'), false);
  assert.strictEqual(controller.signal.aborted, true);
  assert.strictEqual(call.aborted, true);
  assert.strictEqual(page.window.__solEarly.reads, null);
});

asyncCase('early: the mount adopts the fragment, and a second mount adopts nothing', async () => {
  const page = mountPage();
  earlyTable(page, 'x');
  const { call } = earlyRead(page, '/app/x/workspace', 'html');
  const first = settledState(page.window.mountWorkspaceFragment('/app/x/workspace', { appName: 'x' }));
  await flush();
  assert.strictEqual(page.server.calls.length, 1);
  call.respond(200, '<div id="v"></div>', { 'Content-Type': 'text/html; charset=utf-8' });
  await page.clock.advance(100);
  assert.ok(first.done && !first.error, 'mounted');
  assert.strictEqual(page.window.__solEarly.stats.adopted, 1);
  earlyRead(page, '/app/x/api/state');
  const second = settledState(page.window.mountWorkspaceFragment('/app/x/workspace', { appName: 'x' }));
  await flush();
  assert.strictEqual(page.server.calls.length, 3, 'the second mount asked for its own fragment');
  page.server.last().respond(200, '<div></div>', { 'Content-Type': 'text/html' });
  await page.clock.advance(100);
  assert.ok(second.done);
  assert.strictEqual(page.window.__solEarly.reads, null, 'the first mount\'s leftovers are gone');
});

asyncCase('early: an adopted read belongs to the mount that used it', async () => {
  const page = mountPage();
  earlyTable(page, 'x');
  const { controller } = earlyRead(page, '/app/x/api/state');
  page.window.beginViewGeneration();
  page.window.claimEarlyView('x');
  const read = settledState(page.window.apiJson('/app/x/api/state'));
  await flush();
  page.window.beginViewGeneration();
  await flush();
  assert.strictEqual(controller.signal.aborted, true);
  assert.strictEqual(read.done, false, 'never delivered to the view that left');
});

// The page's own head script, against a table like the one the build writes.
function runHead({ pathname, search = '', hash = '', table, covered = false }) {
  const page = fs.readFileSync(path.join(crateDir, 'assets/static/shell.html'), 'utf8');
  const script = page.match(/<script>\s*\/\/ The journal's front door[\s\S]*?<\/script>/)[0]
    .replace(/^<script>/, '').replace(/<\/script>$/, '')
    .replace('{/*entry-table*/}', JSON.stringify(table));
  const asked = [];
  const links = [];
  const location = { pathname, search, hash };
  Object.defineProperty(location, 'href', { get: () => ORIGIN + location.pathname + location.search + location.hash });
  const window = { location, addEventListener() {} };
  window.history = {
    state: null,
    replaceState(_state, _title, url) {
      const next = new URL(url, ORIGIN);
      location.pathname = next.pathname;
      location.hash = next.hash;
    },
  };
  const context = {
    window,
    document: {
      documentElement: { lang: 'en', hasAttribute: (name) => covered && name === 'data-dashboard-covered' },
      createElement: () => ({}),
      head: { appendChild: (link) => links.push(link) },
    },
    fetch: (url) => { asked.push(new URL(url).pathname); return Promise.resolve(); },
    AbortController,
    URL,
    URLSearchParams,
    Date,
    Object,
  };
  runWithJournalCatalog(script, context);
  return { asked, links, window };
}

const HEAD_TABLE = {
  views: {
    home: {
      fragment: '/app/home/workspace',
      scripts: [{ src: '/h/home.js' }, { src: '/h/week.js', routePrefix: '/app/home/week/' }],
      styles: ['/h/home.css'],
      reads: [{ route: '/app/home/', urls: ['/app/home/api/pulse', '/app/home/api/briefing'] }],
    },
    transcripts: {
      fragment: '/app/transcripts/workspace',
      scripts: [],
      styles: [],
      reads: [{ route: '/app/transcripts/{day}', urls: ['/app/transcripts/api/day/{day}'] }],
      openDay: { route: '/app/transcripts/', url: '/app/transcripts/api/open-day' },
    },
  },
};
const SHELL_READS = ['/api/shell', '/api/streams/labels'];

asyncCase('head: a cold / starts home, read from the path after it becomes /app/home/', async () => {
  const { asked, links } = runHead({ pathname: '/', table: HEAD_TABLE });
  assert.deepStrictEqual(asked, [...SHELL_READS, '/app/home/workspace', '/app/home/api/pulse', '/app/home/api/briefing']);
  assert.deepStrictEqual(links.map((link) => [link.href, link.as]), [['/h/home.js', 'script'], ['/h/home.css', 'style']]);
});

asyncCase('head: a dated route reads its own day; an undated one reads what picks the day', async () => {
  assert.ok(runHead({ pathname: '/app/transcripts/20260731', table: HEAD_TABLE }).asked.includes('/app/transcripts/api/day/20260731'));
  const range = { views: { experiences: { fragment: '/f', scripts: [], styles: [], reads: [{ route: '/app/experiences/{day}', urls: ['/r/{day}/to/{day}'] }] } } };
  assert.ok(runHead({ pathname: '/app/experiences/20260731', table: range }).asked.includes('/r/20260731/to/20260731'), 'everywhere it is named');
  const undated = runHead({ pathname: '/app/transcripts/', table: HEAD_TABLE }).asked;
  assert.ok(undated.includes('/app/transcripts/api/open-day'));
  assert.ok(!undated.some((url) => url.startsWith('/app/transcripts/api/day/')), 'the page never works out a date');
});

asyncCase('head: a query or a hash leaves the reads to the view; the code still starts', async () => {
  for (const extra of [{ search: '?facet=work' }, { hash: '#runs' }]) {
    const { asked } = runHead({ pathname: '/app/home/', table: HEAD_TABLE, ...extra });
    assert.deepStrictEqual(asked, [...SHELL_READS, '/app/home/workspace']);
  }
});

asyncCase('head: a route without a declaration, or an unknown view, starts no reads', async () => {
  assert.deepStrictEqual(runHead({ pathname: '/app/home/week/2026-W31/', table: HEAD_TABLE }).asked, [...SHELL_READS, '/app/home/workspace']);
  assert.deepStrictEqual(runHead({ pathname: '/app/constructor/', table: HEAD_TABLE }).asked, SHELL_READS);
});

asyncCase('head: a page under the dashboard lock asks for nothing until it is unlocked', async () => {
  const { asked, links, window } = runHead({ pathname: '/', table: HEAD_TABLE, covered: true });
  assert.deepStrictEqual(asked, []);
  assert.deepStrictEqual(links, []);
  window.solDeferredDashboardEntry();
  assert.deepStrictEqual(asked, [...SHELL_READS, '/app/home/workspace', '/app/home/api/pulse', '/app/home/api/briefing']);
  assert.deepStrictEqual(links.map((link) => [link.href, link.as]), [['/h/home.js', 'script'], ['/h/home.css', 'style']]);
});

asyncCase('head: an uncovered page leaves no entry waiting for the lock', async () => {
  const { asked, window } = runHead({ pathname: '/', table: HEAD_TABLE });
  assert.strictEqual(window.solDeferredDashboardEntry, undefined);
  assert.deepStrictEqual(asked, [...SHELL_READS, '/app/home/workspace', '/app/home/api/pulse', '/app/home/api/briefing']);
});

function mountPage() {
  const page = makePage({ scripts: ['api.js', 'mount-workspace.js'] });
  page.window.SurfaceState = {
    error: () => '<button class="surface-state-retry">x</button>',
  };
  page.window.createViewReady = () => () => {};
  page.window.appEvents = { buildChanged: () => false };
  return page;
}

asyncCase('mount: a chain that fails after a script ran retries as a full load, never stacking listeners', async () => {
  const page = mountPage();
  page.document.scriptEffects['/a.js'] = "document.addEventListener('click', function () {});";
  page.document.scriptBehavior['/b.js'] = 'error';
  const mount = settledState(page.window.mountWorkspaceFragment('/app/x/workspace', { appName: 'x' }));
  await flush();
  page.server.calls[0].respond(200, '<script src="/a.js"></script><script src="/b.js"></script>');
  await page.clock.advance(100);
  assert.ok(mount.error, 'the mount failed');
  assert.strictEqual(page.document.listenerCount('click'), 1, 'the first script ran');
  page.document.main.querySelector('.surface-state-retry').click();
  await page.clock.advance(100);
  assert.strictEqual(page.reloads.length, 1, 'try again loads the whole page');
  assert.strictEqual(page.server.calls.filter((call) => call.url === '/app/x/workspace').length, 1,
    'the fragment was not mounted again on top');
  assert.strictEqual(page.document.listenerCount('click'), 1);
});

asyncCase('mount: a failure before any script ran retries in place', async () => {
  const page = mountPage();
  const first = settledState(page.window.mountWorkspaceFragment('/app/x/workspace', { appName: 'x' }));
  await flush();
  page.server.calls[0].respond(404, '');
  await flush();
  assert.ok(first.error);
  page.document.main.querySelector('.surface-state-retry').click();
  await flush();
  assert.strictEqual(page.reloads.length, 0);
  assert.strictEqual(page.server.calls.length, 2, 'the fragment is asked for again');
});

asyncCase('mount: a script that never loads ends the mount at its bound', async () => {
  const page = mountPage();
  page.document.scriptBehavior['/slow.js'] = 'hang';
  const mount = settledState(page.window.mountWorkspaceFragment('/app/x/workspace', { appName: 'x' }));
  await flush();
  page.server.calls[0].respond(200, '<script src="/slow.js"></script>');
  await page.clock.advance(59000);
  assert.strictEqual(mount.done, false);
  await page.clock.advance(2000);
  assert.ok(mount.error, 'the mount ends in its error state');
});

asyncCase('mount: a fragment that stops sending ends in the error state', async () => {
  const page = mountPage();
  const mount = settledState(page.window.mountWorkspaceFragment('/app/x/workspace', { appName: 'x' }));
  await flush();
  page.server.calls[0].respondStreaming(200).push('<div>');
  await page.clock.advance(21000);
  assert.ok(mount.error);
  assert.ok(page.document.main.querySelector('.surface-state-retry'));
});

asyncCase('mount: an in-page remount leaves the shell\'s reads running', async () => {
  const page = mountPage();
  const shellRead = settledState(page.window.apiJson('/api/shell', { scope: 'shell' }));
  const viewRead = settledState(page.window.apiJson('/app/x/api/state'));
  await flush();
  page.window.mountWorkspaceFragment('/app/y/workspace', { appName: 'y' }).catch(() => {});
  await flush();
  assert.strictEqual(page.server.calls[0].aborted, false, 'the shell read keeps going');
  assert.strictEqual(page.server.calls[1].aborted, true, 'the old view read stops');
  page.server.calls[0].respond(200, '{"ok":true}');
  await flush();
  assert.deepStrictEqual(shellRead.value, { ok: true });
  assert.strictEqual(viewRead.done, false);
});

asyncCase('mount: after the journal was upgraded, the next mount loads the whole page once', async () => {
  const page = mountPage();
  page.window.appEvents = { buildChanged: () => true };
  await page.window.mountWorkspaceFragment('/app/x/workspace', { appName: 'x' });
  assert.strictEqual(page.reloads.length, 1);
  assert.strictEqual(page.server.calls.length, 0, 'no fragment from the new build is mixed in');
});

// ---- the stream

function streamPage() {
  const page = makePage({ scripts: ['api.js', 'websocket.js'] });
  return page;
}

function openStream(source, build = 'aaaa') {
  source.open();
  source.send('hello', { server_build: build });
  source.send('continuity', { state: 'connected', generation: 1, epoch: 1 });
}

function beat(source) {
  source.send('heartbeat', { at: 1 });
}

function aboutCalls(page) {
  return page.server.calls.filter((call) => call.url === '/api/system/about');
}

// A probe asks the same question on several connections at once.
const FANOUT = 6;

function probeRounds(page) {
  return aboutCalls(page).length / FANOUT;
}

asyncCase('stream: steady heartbeats never start a probe', async () => {
  const page = streamPage();
  openStream(page.eventSources[0]);
  for (let i = 0; i < 60; i += 1) {
    await page.clock.advance(5000);
    beat(page.eventSources[0]);
  }
  assert.strictEqual(aboutCalls(page).length, 0);
  assert.strictEqual(page.window.appEvents.getMetrics().state, 'connected');
  assert.strictEqual(page.eventSources.length, 1);
});

asyncCase('stream: silence starts a probe, and an answer opens a new stream with no click', async () => {
  const page = streamPage();
  openStream(page.eventSources[0]);
  await page.clock.advance(14000);
  assert.strictEqual(aboutCalls(page).length, 0, 'not before the silence bound');
  await page.clock.advance(4000);
  assert.strictEqual(probeRounds(page), 1, 'the watchdog, not the browser, asks');
  aboutCalls(page)[0].respond(200, '{}');
  await flush();
  assert.strictEqual(page.eventSources.length, 2, 'a new stream');
  assert.strictEqual(page.eventSources[0].closed, true, 'the silent one is closed');
  openStream(page.eventSources[1]);
  assert.strictEqual(page.window.appEvents.getMetrics().state, 'connected');
});

asyncCase('stream: a silently dead link is back within ten seconds of a ten second drop', async () => {
  const page = streamPage();
  openStream(page.eventSources[0]);
  await page.clock.advance(4900);
  beat(page.eventSources[0]);
  // the drop: no bytes, no error, for ten seconds; the probe can't get through
  const dropStart = page.clock.now();
  page.server.failing = true;
  const answerDuringDrop = () => {
    for (const call of aboutCalls(page)) {
      if (!call.settled && page.clock.now() < dropStart + 10000) call.failTransport();
    }
  };
  while (page.clock.now() < dropStart + 10000) {
    await page.clock.advance(250);
    answerDuringDrop();
  }
  let back = null;
  while (page.clock.now() < dropStart + 40000 && back === null) {
    await page.clock.advance(250);
    for (const call of aboutCalls(page)) if (!call.settled) call.respond(200, '{}');
    const latest = page.eventSources[page.eventSources.length - 1];
    if (page.eventSources.length > 1 && latest.readyState === 0) {
      openStream(latest);
      back = page.clock.now();
    }
  }
  assert.ok(back !== null, 'the stream came back');
  assert.ok(back - (dropStart + 10000) <= 10000, `back ${back - dropStart - 10000} ms after the link returned`);
});

asyncCase('stream: "connected" is never shown after forty seconds of silence', async () => {
  const page = streamPage();
  openStream(page.eventSources[0]);
  let connectedWhileSilent = 0;
  for (let t = 0; t < 120000; t += 500) {
    await page.clock.advance(500);
    for (const call of aboutCalls(page)) if (!call.settled) call.failTransport();
    if (page.window.appEvents.getMetrics().state === 'connected') connectedWhileSilent = t + 500;
  }
  assert.ok(connectedWhileSilent < 40000, `connected shown at ${connectedWhileSilent} ms of silence`);
});

asyncCase('stream: one copy of the probe on a connection that never answers doesn\'t hold it up', async () => {
  const page = streamPage();
  openStream(page.eventSources[0]);
  await page.clock.advance(18000);
  const round = aboutCalls(page);
  assert.strictEqual(round.length, FANOUT);
  round[2].respond(200, '{}');
  await flush();
  assert.strictEqual(page.eventSources.length, 2, 'the first answer reopens the stream at once');
  assert.ok(round.filter((call) => call !== round[2]).every((call) => call.aborted), 'the rest are stopped');
});

asyncCase('stream: a lost sign-in goes to the sign-in path, with no reconnect loop', async () => {
  const page = streamPage();
  openStream(page.eventSources[0]);
  page.eventSources[0].error(true);
  await page.clock.advance(3000);
  assert.strictEqual(probeRounds(page), 1);
  aboutCalls(page)[0].respond(401, '');
  await page.clock.advance(60000);
  assert.deepStrictEqual(page.assigned, ['/']);
  assert.strictEqual(page.eventSources.length, 1, 'no new stream is opened');
  assert.strictEqual(probeRounds(page), 1, 'and no more probes');
  assert.ok(aboutCalls(page).every((call) => call.settled), 'the other copies were stopped');
});

asyncCase('stream: a stream that keeps closing after the journal answers backs off', async () => {
  const page = streamPage();
  openStream(page.eventSources[0]);
  for (let t = 0; t < 120000; t += 500) {
    const latest = page.eventSources[page.eventSources.length - 1];
    if (latest.readyState !== 2) latest.error(true);
    for (const call of aboutCalls(page)) if (!call.settled) call.respond(200, '{}');
    await page.clock.advance(500);
  }
  const opened = page.eventSources.length;
  assert.ok(opened <= 15, `${opened} streams in two minutes`);
});

async function lostWithBackoff(page) {
  openStream(page.eventSources[0]);
  page.eventSources[0].error(true);
  // the link is down: the first rounds find nothing, and the backoff grows
  for (let round = 0; round < 4; round += 1) {
    await page.clock.advance(500);
    for (const call of aboutCalls(page)) if (!call.settled) call.failTransport();
    await page.clock.advance(4000);
    for (const call of aboutCalls(page)) if (!call.settled) call.failTransport();
  }
  await flush();
  return aboutCalls(page).length;
}

asyncCase('stream: the network coming back asks at once, not after the backoff', async () => {
  const page = streamPage();
  const asked = await lostWithBackoff(page);
  page.window.dispatchEvent({ type: 'online' });
  await flush();
  assert.strictEqual(aboutCalls(page).length, asked + FANOUT, 'one round at once');
  aboutCalls(page)[aboutCalls(page).length - 1].respond(200, '{}');
  await flush();
  assert.strictEqual(page.eventSources.length, 2, 'a new stream with no wait');
});

asyncCase('stream: coming back into view after a loss asks at once', async () => {
  const page = streamPage();
  await lostWithBackoff(page);
  page.document.hidden = true;
  page.document.dispatchEvent({ type: 'visibilitychange' });
  await page.clock.advance(60000);
  for (const call of aboutCalls(page)) if (!call.settled) call.failTransport();
  await flush();
  const asked = aboutCalls(page).length;
  page.document.hidden = false;
  page.document.dispatchEvent({ type: 'visibilitychange' });
  await flush();
  assert.strictEqual(aboutCalls(page).length, asked + FANOUT);
});

asyncCase('stream: the network coming back mid-question asks again as soon as it ends', async () => {
  const page = streamPage();
  openStream(page.eventSources[0]);
  page.eventSources[0].error(true);
  await page.clock.advance(3000);
  const first = aboutCalls(page).length;
  assert.strictEqual(first, FANOUT, 'a round is out');
  page.window.dispatchEvent({ type: 'online' });
  await flush();
  assert.strictEqual(aboutCalls(page).length, first, 'no second round while one is out');
  for (const call of aboutCalls(page)) if (!call.settled) call.failTransport();
  await flush();
  assert.strictEqual(aboutCalls(page).length, first + FANOUT, 'the next round goes at once');
});

asyncCase('stream: a healthy page coming into view, or online again, asks nothing', async () => {
  const page = streamPage();
  openStream(page.eventSources[0]);
  page.window.dispatchEvent({ type: 'online' });
  page.document.dispatchEvent({ type: 'visibilitychange' });
  await page.clock.advance(5000);
  beat(page.eventSources[0]);
  await flush();
  assert.strictEqual(aboutCalls(page).length, 0);
});

asyncCase('stream: a handled loss is not logged as an error', async () => {
  const page = streamPage();
  openStream(page.eventSources[0]);
  page.eventSources[0].error(false);
  page.eventSources[0].error(true);
  await flush();
  assert.deepStrictEqual(page.consoleErrors, []);
});

asyncCase('stream: a page served by one build that first hears another knows it', async () => {
  // A page prepared out of sight opens its stream long after it was loaded.
  for (const [first, changed] of [['build-a', false], ['build-b', true]]) {
    const page = makePage({ scripts: ['api.js', 'websocket.js'], servedBy: 'build-a' });
    assert.strictEqual(page.window.appEvents.buildChanged(), false);
    openStream(page.eventSources[0], first);
    assert.strictEqual(page.window.appEvents.buildChanged(), changed);
    assert.strictEqual(page.reloads.length, 0);
  }
});

asyncCase('stream: a new build on reconnect marks the page stale', async () => {
  const page = streamPage();
  openStream(page.eventSources[0], 'build-a');
  assert.strictEqual(page.window.appEvents.buildChanged(), false);
  await page.clock.advance(18000);
  aboutCalls(page)[0].respond(200, '{}');
  await flush();
  openStream(page.eventSources[1], 'build-b');
  assert.strictEqual(page.window.appEvents.buildChanged(), true);
  assert.strictEqual(page.reloads.length, 0, 'a page being read is not reloaded');
});

asyncCase('stream: a page back from the background waits for its buffered events before probing', async () => {
  const page = streamPage();
  openStream(page.eventSources[0]);
  page.document.hidden = true;
  await page.clock.advance(60000);
  assert.strictEqual(aboutCalls(page).length, 0, 'a hidden page does not probe');
  page.document.hidden = false;
  page.document.dispatchEvent({ type: 'visibilitychange' });
  await page.clock.advance(500);
  beat(page.eventSources[0]);
  await page.clock.advance(5000);
  assert.strictEqual(aboutCalls(page).length, 0, 'the stream was fine');
  assert.strictEqual(page.window.appEvents.getMetrics().state, 'connected');
});

function walkElements(node, predicate) {
  if (!node) return null;
  if (predicate(node)) return node;
  for (const child of node.children || []) {
    const hit = walkElements(child, predicate);
    if (hit) return hit;
  }
  return null;
}

function reconnectModalPage({ online = true } = {}) {
  const page = makePage({ scripts: ['api.js'] });
  const body = page.document.createElement('body');
  const liveRegion = page.document.createElement('span');
  liveRegion.id = 'status-live-region';
  body.appendChild(liveRegion);
  page.document.body = body;
  page.document.activeElement = null;
  const baseGetById = page.document.getElementById;
  page.document.getElementById = (id) => (
    walkElements(body, (el) => el.id === id) || baseGetById(id)
  );
  const navigatorState = { onLine: online };
  page.context.navigator = navigatorState;
  page.window.navigator = navigatorState;
  const reconciles = [];
  page.window.ConveyModalLayer = { reconcile: (opts) => reconciles.push(opts || null) };
  const notificationsShown = [];
  page.window.AppServices = {
    notifications: {
      show: (msg) => { notificationsShown.push(msg); return notificationsShown.length; },
      dismiss: () => {},
      update: () => {},
    },
  };
  vm.runInContext(staticSource('websocket.js'), page.context, { filename: 'websocket.js' });
  const givenUp = [];
  return {
    ...page,
    body,
    givenUp,
    // The owner presses something that needs the link, and waits.
    async press() {
      const end = page.window.appEvents.want(() => givenUp.push(page.clock.now()));
      await page.clock.advance(400);
      return end;
    },
    // The stream drops, the first round of questions gets no answer, and the
    // owner presses something. The next round is out, unanswered, afterwards.
    async pressIntoLoss() {
      page.eventSources.at(-1).error(true);
      await flush();
      aboutCalls(page).filter((call) => !call.settled).forEach((call) => call.failTransport());
      await flush();
      await this.press();
      assert.ok(this.modal(), 'the dialog is open');
      await page.clock.advance(1600);
      assert.ok(aboutCalls(page).some((call) => !call.settled), 'the next round is out');
      return this.modal();
    },
    liveRegion,
    navigatorState,
    reconciles,
    notificationsShown,
    modal: () => walkElements(body, (el) => el.id === 'reconnect-modal'),
    byClass: (cls) => walkElements(body, (el) => el.className.split(/\s+/).includes(cls)),
    t: (key, args) => page.window.JournalI18n.render(key, args),
  };
}

asyncCase('reconnect modal: brief drop recovering within 5s heals silently without opening modal or toast', async () => {
  const page = reconnectModalPage();
  openStream(page.eventSources[0]);
  page.eventSources[0].error(false);
  assert.strictEqual(page.eventSources[0].closed, true, 'non-closed errored stream is closed immediately');
  assert.strictEqual(probeRounds(page), 1, 'probe starts right away without waiting 15s');
  await page.clock.advance(2000);
  aboutCalls(page)[0].respond(200, '{}');
  await flush();
  openStream(page.eventSources[1]);
  await page.clock.advance(10000);
  assert.strictEqual(page.modal(), null, 'modal never opened during grace window');
  assert.strictEqual(page.notificationsShown.length, 0, 'no corner toast shown');
  assert.strictEqual(page.liveRegion.textContent, '', 'no recovery announcement when modal never opened');
});

asyncCase('reconnect modal: nothing opens it but a press, which it then speaks for: phases, try now, cancel, and a clean end', async () => {
  const page = reconnectModalPage();
  openStream(page.eventSources[0]);
  page.eventSources[0].error(true);
  await flush();
  assert.strictEqual(probeRounds(page), 1, 'attempt 1 starts immediately');
  for (const call of aboutCalls(page)) if (!call.settled) call.failTransport();
  await flush();
  // Advance past 5s grace window while waiting/probing continuously.
  await page.clock.advance(2000); // fires attempt 2 at t=2s
  for (const call of aboutCalls(page)) if (!call.settled) call.failTransport();
  await flush(); // schedules 4s wait until t=6s
  await page.clock.advance(3000); // now at t=5s, waiting
  assert.strictEqual(page.modal(), null, 'a loss nobody has pressed into opens nothing');
  await page.press();

  const modal = page.modal();
  assert.ok(modal, 'reconnect modal mounted in body 400 ms after the press');
  assert.strictEqual(modal.getAttribute('role'), 'dialog');
  assert.strictEqual(modal.getAttribute('aria-modal'), 'true');
  assert.strictEqual(modal.getAttribute('aria-labelledby'), 'reconnect-modal-title');
  assert.strictEqual(modal.getAttribute('data-phase'), 'waiting');
  assert.strictEqual(page.notificationsShown.length, 0, 'never opens legacy corner notification');
  assert.ok(page.reconciles.length >= 1, 'reconciles ConveyModalLayer on open');
  assert.strictEqual(page.byClass('reconnect-modal-title').textContent, page.t('journal.window.shared.websocket.modal.title'));
  assert.strictEqual(
    page.byClass('reconnect-modal-status-text').textContent,
    page.t('journal.window.shared.websocket.modal.status.waiting', [['quantity', 2], ['seconds', '1'], ['attempts', '2']])
  );
  await page.clock.advance(60); // flush deferred polite live-region announcement
  assert.strictEqual(page.document.getElementById('reconnect-modal-live').textContent, page.t('journal.window.shared.websocket.modal.sr.lost'));

  const tryBtn = page.byClass('reconnect-modal-try-now');
  assert.strictEqual(tryBtn.disabled, false);
  assert.strictEqual(tryBtn.textContent, page.t('journal.window.shared.websocket.modal.action.try.now'));

  // Clicking try now interrupts countdown immediately and switches button to disabled trying state.
  const beforeCalls = aboutCalls(page).length;
  tryBtn.click();
  assert.strictEqual(aboutCalls(page).length, beforeCalls + FANOUT, 'try now fires a probe immediately');
  assert.strictEqual(modal.getAttribute('data-phase'), 'trying');
  assert.strictEqual(tryBtn.disabled, true);
  assert.strictEqual(tryBtn.textContent, page.t('journal.window.shared.websocket.modal.action.trying'));
  assert.strictEqual(
    page.byClass('reconnect-modal-status-text').textContent,
    page.t('journal.window.shared.websocket.modal.status.trying', [['attempt', '3']])
  );

  // Clicking while disabled / probing does not start a second concurrent round.
  tryBtn.click();
  assert.strictEqual(aboutCalls(page).length, beforeCalls + FANOUT);

  // The journal answers: what was pressed can go, so the dialog does, whatever the new stream still has to do.
  aboutCalls(page)[aboutCalls(page).length - 1].respond(200, '{}');
  await flush();
  assert.strictEqual(page.modal(), null, 'modal removed on the first answer');
  const latest = page.eventSources[page.eventSources.length - 1];
  latest.open();
  latest.send('hello', { server_build: 'aaaa' });
  latest.send('continuity', { state: 'connecting' });
  latest.send('continuity', { state: 'connected', generation: 2, epoch: 1 });
  assert.strictEqual(page.modal(), null);
  assert.strictEqual(page.notificationsShown.length, 0, 'no post-recovery toast');
  await page.clock.advance(60); // flush deferred post-inert live-region recovery announcement
  assert.strictEqual(
    page.document.getElementById('reconnect-recovery-live').textContent,
    page.t('journal.window.shared.websocket.modal.sr.reconnected')
  );
  assert.strictEqual(page.liveRegion.textContent, '', 'keeps status-live-region free for status_pane updates');
});

asyncCase('reconnect modal: a browser tab the app turns away says how to get back, through every try, until it is let in', async () => {
  const page = reconnectModalPage();
  page.window.solDashboardHost = { inTab: true, restoresAccess: false, onScreen: true, sending: () => 0, restoreAccess: async () => false, wake() {} };
  const words = () => ['title', 'helper'].map((part) => page.byClass(`reconnect-modal-${part}`).textContent);
  const way = ['title', 'detail'].map((part) => page.t(`journal.window.shared.websocket.modal.refused.${part}`));
  const refuse = async () => {
    // The page asks a refused question again before it takes the answer.
    for (let n = 0; n < 6; n += 1) {
      aboutCalls(page).filter((call) => !call.settled).forEach((call) => call.respond(403, 'forbidden', { 'X-SPL-Loopback-Refused': '1' }));
      await page.clock.advance(1000);
    }
  };
  openStream(page.eventSources[0]);
  page.eventSources[0].error(true);
  await flush();
  await refuse();
  assert.strictEqual(page.window.appEvents.linkLost(), true);
  assert.strictEqual(page.modal(), null, 'nothing opens it but a press');
  await page.press();
  assert.strictEqual(page.modal().getAttribute('data-phase'), 'refused');
  assert.deepStrictEqual(words(), way);
  await page.clock.advance(60);
  assert.strictEqual(page.document.getElementById('reconnect-modal-live').textContent, way[1]);

  const tryBtn = page.byClass('reconnect-modal-try-now');
  await refuse();
  for (let n = 0; n < 20 && tryBtn.disabled; n += 1) await refuse();
  tryBtn.click();
  assert.deepStrictEqual([tryBtn.disabled, tryBtn.textContent], [true, page.t('journal.window.shared.websocket.modal.action.trying')]);
  assert.deepStrictEqual(words(), way, 'the words stay while it asks');
  for (let n = 0; n < 20 && tryBtn.disabled; n += 1) await refuse();
  assert.deepStrictEqual([tryBtn.disabled, words()], [false, way]);
  const unsaved = page.byClass('reconnect-modal-unsaved');
  assert.strictEqual(unsaved.hidden, true);
  page.window.appEvents.want(null, { stopped: true, onReturn() {} });
  assert.deepStrictEqual([unsaved.hidden, unsaved.textContent], [false, page.t('journal.window.shared.websocket.modal.refused.unsaved')]);

  // Let in again, by a journal that answers badly: opening it once more won't help.
  tryBtn.click();
  aboutCalls(page).filter((call) => !call.settled).forEach((call) => call.respond(500, '{}'));
  await flush();
  assert.notStrictEqual(page.modal().getAttribute('data-phase'), 'refused');
  tryBtn.click();
  for (let n = 0; n < 20 && page.modal().getAttribute('data-phase') !== 'refused'; n += 1) await refuse();
  assert.deepStrictEqual(words(), way);
  for (let n = 0; n < 20 && tryBtn.disabled; n += 1) await refuse();

  // No answer at all is the ordinary loss.
  tryBtn.click();
  aboutCalls(page).filter((call) => !call.settled).forEach((call) => call.failTransport());
  await flush();
  assert.notStrictEqual(page.modal().getAttribute('data-phase'), 'refused');
  assert.deepStrictEqual([words()[0], unsaved.textContent], ['websocket.modal.title', 'change.not.saved'].map((key) => page.t(`journal.window.shared.${key}`)));

  tryBtn.click();
  aboutCalls(page).filter((call) => !call.settled).forEach((call) => call.respond(200, '{}'));
  await flush();
  assert.strictEqual(page.modal(), null, 'let in again, it goes by itself');
  assert.deepStrictEqual([page.reloads, page.assigned], [[], []]);
});

asyncCase('reconnect modal: cancel and Escape give up what was pressed, and a press that ends by itself takes it away', async () => {
  const page = reconnectModalPage();
  openStream(page.eventSources[0]);
  await page.pressIntoLoss();
  let prevented = false;
  let stopped = false;
  page.document.dispatchEvent({
    type: 'keydown',
    key: 'Escape',
    preventDefault() { prevented = true; },
    stopImmediatePropagation() { stopped = true; },
  });
  assert.deepStrictEqual([prevented, stopped], [true, true], 'Escape reaches nothing underneath');
  assert.strictEqual(page.modal(), null);
  assert.strictEqual(page.givenUp.length, 1);

  await page.press();
  const cancel = page.byClass('reconnect-modal-cancel');
  assert.strictEqual(cancel.textContent, page.t('journal.window.shared.question.visible.text.cancel'));
  cancel.click();
  assert.strictEqual(page.modal(), null);
  assert.strictEqual(page.givenUp.length, 2);

  // Two things held at once are one dialog, given up together.
  await page.press();
  const end = await page.press();
  end();
  assert.ok(page.modal(), 'the other one still waits');
  page.byClass('reconnect-modal-cancel').click();
  assert.strictEqual(page.givenUp.length, 3);

  (await page.press())();
  assert.strictEqual(page.modal(), null);
  assert.strictEqual(page.givenUp.length, 3, 'nothing was given up');
  assert.strictEqual(page.window.appEvents.linkLost(), true, 'and the link is as it was');
});

asyncCase('reconnect modal: a press with the link up, or one the link returns to in time, shows nothing', async () => {
  const page = reconnectModalPage();
  openStream(page.eventSources[0]);
  await page.press();
  await page.clock.advance(4000);
  assert.strictEqual(page.modal(), null);

  const quick = reconnectModalPage();
  openStream(quick.eventSources[0]);
  quick.eventSources[0].error(true);
  await flush();
  aboutCalls(quick).forEach((call) => call.failTransport());
  await flush();
  quick.window.appEvents.want(() => {});
  await quick.clock.advance(200);
  quick.window.dispatchEvent({ type: 'online' });
  await flush();
  aboutCalls(quick).filter((call) => !call.settled)[0].respond(200, '{}');
  await flush();
  openStream(quick.eventSources.at(-1));
  await quick.clock.advance(5000);
  assert.strictEqual(quick.modal(), null);
});

asyncCase('reconnect modal: a change that was turned away says it wasn\'t saved, and is told again once the link is back', async () => {
  const page = reconnectModalPage();
  openStream(page.eventSources[0]);
  await page.pressIntoLoss();
  const line = page.byClass('reconnect-modal-unsaved');
  assert.strictEqual(line.hidden, true, 'a held move says nothing of changes');
  let told = 0;
  page.window.appEvents.want(null, { stopped: true, onReturn: () => { told += 1; } });
  page.window.appEvents.want(null, { stopped: true, onReturn: () => { told += 1; } });
  assert.strictEqual(line.hidden, false);
  assert.strictEqual(line.getAttribute('role'), 'alert');
  assert.strictEqual(line.textContent, page.t('journal.window.shared.change.not.saved'));
  assert.strictEqual(told, 0);
  aboutCalls(page).filter((call) => !call.settled)[0].respond(200, '{}');
  await flush();
  openStream(page.eventSources.at(-1));
  await page.clock.advance(50);
  assert.strictEqual(page.modal(), null);
  assert.strictEqual(told, 1, 'once, however many were turned away');
  assert.strictEqual(page.givenUp.length, 0);
});

asyncCase('reconnect modal: after 30s adds calm helper while continuing bounded 15s retries forever', async () => {
  const page = reconnectModalPage();
  openStream(page.eventSources[0]);
  page.eventSources[0].error(true);
  page.window.appEvents.want(() => {});
  for (let elapsed = 0; elapsed < 35000; elapsed += 500) {
    for (const call of aboutCalls(page)) if (!call.settled) call.failTransport();
    await page.clock.advance(500);
  }
  for (const call of aboutCalls(page)) if (!call.settled) call.failTransport();
  await flush();

  const modal = page.modal();
  assert.ok(modal, 'modal stays open past 30s');
  const helper = page.byClass('reconnect-modal-helper');
  assert.strictEqual(helper.hidden, false, 'long-outage helper line shown after 30s');
  assert.strictEqual(helper.textContent, page.t('journal.window.shared.websocket.modal.helper.long'));
  await page.clock.advance(60); // flush deferred polite live-region announcement
  assert.strictEqual(
    page.document.getElementById('reconnect-modal-live').textContent,
    page.t('journal.window.shared.websocket.modal.sr.still.trying')
  );

  // Continues auto-reconnecting on capped 15s backoff well past 30s.
  const roundsAt35 = probeRounds(page);
  await page.clock.advance(16000);
  assert.ok(probeRounds(page) > roundsAt35, 'never stops auto-reconnecting');
});

asyncCase('reconnect modal: offline device state pauses backoff cleanly and wakes immediately on online', async () => {
  const page = reconnectModalPage({ online: false });
  openStream(page.eventSources[0]);
  page.eventSources[0].error(true);
  await page.clock.advance(5000);
  assert.strictEqual(aboutCalls(page).length, 1, 'asks quietly, one question at a time, while the device reports offline');
  aboutCalls(page)[0].failTransport();
  await flush();
  await page.press();

  const modal = page.modal();
  assert.ok(modal, 'the dialog opens on a press while offline');
  assert.strictEqual(modal.getAttribute('data-phase'), 'offline');
  assert.strictEqual(page.byClass('reconnect-modal-status-text').textContent, page.t('journal.window.shared.websocket.modal.offline.status'));
  assert.strictEqual(page.byClass('reconnect-modal-helper').hidden, false);
  assert.strictEqual(page.byClass('reconnect-modal-helper').textContent, page.t('journal.window.shared.websocket.modal.offline.helper'));
  assert.strictEqual(page.byClass('reconnect-modal-try-now').disabled, false, 'try now stays clickable for LAN/localhost overrides');
  const asked = aboutCalls(page).length;

  page.navigatorState.onLine = true;
  page.window.dispatchEvent({ type: 'online' });
  await flush();
  assert.strictEqual(aboutCalls(page).length, asked + FANOUT, 'online event wakes probe immediately');
  assert.strictEqual(modal.getAttribute('data-phase'), 'trying');
});

asyncCase('reconnect modal: 401 auth exit closes modal and stops retry loop', async () => {
  const page = reconnectModalPage();
  openStream(page.eventSources[0]);
  await page.pressIntoLoss();
  const rounds = probeRounds(page);
  aboutCalls(page).find((call) => !call.settled).respond(401, '');
  await page.clock.advance(30000);
  assert.deepStrictEqual(page.assigned, ['/']);
  assert.strictEqual(page.modal(), null, 'modal closed on auth redirect');
  assert.strictEqual(probeRounds(page), rounds, 'no further probes after 401');
});

asyncCase('reconnect modal: background disconnect does not open while hidden and heals silently inside return grace', async () => {
  const page = reconnectModalPage();
  openStream(page.eventSources[0]);
  page.document.hidden = true;
  page.document.visibilityState = 'hidden';
  page.eventSources[0].error(false);
  assert.strictEqual(page.eventSources[0].closed, true, 'non-closed errored stream closes immediately while hidden');
  await page.clock.advance(45000);
  assert.strictEqual(page.modal(), null, 'modal never mounts while page is hidden');
  assert.strictEqual(page.notificationsShown.length, 0, 'no legacy corner toast shown while hidden');
  assert.strictEqual(aboutCalls(page).length, 0, 'no probes while hidden');

  page.document.hidden = false;
  page.document.visibilityState = 'visible';
  page.document.dispatchEvent({ type: 'visibilitychange' });
  await flush();
  assert.strictEqual(page.modal(), null, 'return grace prevents immediate flash on return');
  assert.strictEqual(probeRounds(page), 1, 'wake probes immediately on return');

  await page.clock.advance(500);
  aboutCalls(page)[0].respond(200, '{}');
  await flush();
  openStream(page.eventSources[1]);
  await page.clock.advance(10000);
  assert.strictEqual(page.modal(), null, 'silent recovery within return grace never shows modal');
  assert.strictEqual(page.notificationsShown.length, 0, 'no post-recovery toast');
});

asyncCase('reconnect modal: a press right after coming back waits for what the journal says, then for the dialog, with a fresh long-outage timer', async () => {
  const page = reconnectModalPage();
  openStream(page.eventSources[0]);
  page.document.hidden = true;
  page.document.visibilityState = 'hidden';
  page.eventSources[0].error(true);
  await page.clock.advance(45000);
  assert.strictEqual(page.modal(), null, 'no modal while hidden');

  page.document.hidden = false;
  page.document.visibilityState = 'visible';
  page.document.dispatchEvent({ type: 'visibilitychange' });
  await page.press();
  await page.clock.advance(1000);
  assert.strictEqual(page.modal(), null, 'the first question since is still out');
  aboutCalls(page).forEach((call) => call.failTransport());
  await flush();
  assert.strictEqual(page.modal(), null);
  await page.clock.advance(400);
  assert.ok(page.modal());
  assert.strictEqual(page.byClass('reconnect-modal-helper').hidden, true, 'long-outage helper waits for foreground outage time');
});

asyncCase('reconnect modal: offline during connecting wakes cleanly on online, and manual try now while offline stays trying', async () => {
  const page = reconnectModalPage();
  const failOut = async () => {
    aboutCalls(page).filter((call) => !call.settled).forEach((call) => call.failTransport());
    await flush();
  };
  openStream(page.eventSources[0]);
  await page.pressIntoLoss();
  // Probe succeeds -> opens new stream (connecting state), then browser drops offline before SSE finishes.
  aboutCalls(page).find((call) => !call.settled).respond(200, '{}');
  await flush();
  assert.strictEqual(page.modal(), null);
  assert.strictEqual(page.eventSources.length, 2);
  page.navigatorState.onLine = false;
  page.window.dispatchEvent({ type: 'offline' });
  assert.strictEqual(page.eventSources[1].closed, true, 'stalled connecting stream closed on offline');
  // What was pressed still waits, so a new loss brings the dialog back for it.
  await page.clock.advance(5000);
  await failOut();
  await page.clock.advance(400);
  const modal = page.modal();
  assert.strictEqual(modal.getAttribute('data-phase'), 'offline');

  // Online event immediately probes rather than wedging on offline for 15s.
  const callsBeforeOnline = aboutCalls(page).length;
  page.navigatorState.onLine = true;
  page.window.dispatchEvent({ type: 'online' });
  await flush();
  assert.strictEqual(aboutCalls(page).length, callsBeforeOnline + FANOUT);
  assert.strictEqual(modal.getAttribute('data-phase'), 'trying');
  await failOut();

  // Manual try now LAN override while navigator.onLine is false keeps trying through connect().
  page.navigatorState.onLine = false;
  page.window.dispatchEvent({ type: 'offline' });
  assert.strictEqual(modal.getAttribute('data-phase'), 'offline');
  page.byClass('reconnect-modal-try-now').click();
  assert.strictEqual(modal.getAttribute('data-phase'), 'trying');
  const streams = page.eventSources.length;
  aboutCalls(page)[aboutCalls(page).length - 1].respond(200, '{}');
  await flush();
  assert.strictEqual(page.eventSources.length, streams + 1, 'the manual try opens a stream');

  // If that manually triggered stream then stalls silently while still offline,
  // it is closed, and a loss is back to offline with try now enabled (no deadlock).
  await page.clock.advance(18000);
  assert.strictEqual(page.eventSources.at(-1).closed, true);
  await failOut();
  await page.clock.advance(400);
  assert.strictEqual(page.modal().getAttribute('data-phase'), 'offline', 'stalled offline connect returns to offline phase');
  assert.strictEqual(page.byClass('reconnect-modal-try-now').disabled, false, 'try now re-enables cleanly');
});

asyncCase('reconnect modal: online stalled connecting stream after probe 200 transitions to waiting with try now enabled', async () => {
  const page = reconnectModalPage();
  openStream(page.eventSources[0]);
  await page.pressIntoLoss();
  aboutCalls(page).find((call) => !call.settled).respond(200, '{}');
  await flush();
  assert.strictEqual(page.eventSources.length, 2);

  // New stream stalls silently without firing onerror -> watchStream enters waiting backoff.
  for (let t = 0; t < 22000 && !page.modal(); t += 250) {
    aboutCalls(page).filter((call) => !call.settled).forEach((call) => call.failTransport());
    await page.clock.advance(250);
  }
  assert.strictEqual(page.eventSources[1].closed, true, 'stalled stream closed');
  assert.strictEqual(page.modal().getAttribute('data-phase'), 'waiting', 'enters waiting backoff instead of false trying');
  assert.strictEqual(page.byClass('reconnect-modal-try-now').disabled, false, 'try now enabled during backoff');
});

asyncCase('reconnect modal: offline arriving during initial connecting says so to a press', async () => {
  const page = reconnectModalPage();
  // Stream is still in initial connecting state (never opened) when device goes offline.
  page.navigatorState.onLine = false;
  page.window.dispatchEvent({ type: 'offline' });
  assert.strictEqual(page.eventSources[0].closed, true, 'connecting stream closed on offline');
  await page.clock.advance(5000);
  aboutCalls(page).filter((call) => !call.settled).forEach((call) => call.failTransport());
  await flush();
  await page.press();
  const modal = page.modal();
  assert.strictEqual(modal.getAttribute('data-phase'), 'offline');
  assert.strictEqual(page.byClass('reconnect-modal-try-now').disabled, false);

  // If connection later recovers directly from offline, healthy stream stays unaffected by visibilitychange.
  page.navigatorState.onLine = true;
  page.window.dispatchEvent({ type: 'online' });
  await flush();
  aboutCalls(page).find((call) => !call.settled).respond(200, '{}');
  await flush();
  openStream(page.eventSources[page.eventSources.length - 1]);
  assert.strictEqual(page.modal(), null, 'modal closed on recovery');
  const callsAfterRecovery = aboutCalls(page).length;
  page.document.dispatchEvent({ type: 'visibilitychange' });
  await flush();
  assert.strictEqual(aboutCalls(page).length, callsAfterRecovery, 'stale offline phase does not trigger probes on healthy stream');
});

asyncCase('reconnect modal: streams that emit hello then drop while /api/system/about answers 200 stay on bounded backoff, and hold nothing up', async () => {
  const page = reconnectModalPage();
  openStream(page.eventSources[0]);
  page.eventSources[0].error(false);
  await flush();
  page.window.appEvents.want(() => {});
  // Answer 200 to every probe, but each new /sse/events emits hello + continuity:stopped then drops.
  for (let t = 0; t < 30000; t += 250) {
    for (const call of aboutCalls(page)) if (!call.settled) call.respond(200, '{}');
    await flush();
    const latest = page.eventSources[page.eventSources.length - 1];
    if (latest.readyState === 0 && !latest.closed) {
      latest.open();
      latest.send('hello', { server_build: 'aaaa' });
      latest.send('continuity', { state: 'stopped' });
      latest.error(false);
    }
    await page.clock.advance(250);
  }
  assert.ok(page.eventSources.length <= 8, `expected bounded backoff, opened ${page.eventSources.length} streams in 30s`);
  assert.strictEqual(page.window.appEvents.linkLost(), false, 'the journal answers, so what is pressed can go');
  assert.strictEqual(page.modal(), null);
});

asyncCase('reconnect modal: probe 200 opening a live continuity-unavailable stream clears modal cleanly without wedging', async () => {
  const page = reconnectModalPage();
  openStream(page.eventSources[0]);
  await page.pressIntoLoss();

  aboutCalls(page).find((call) => !call.settled).respond(200, '{}');
  await flush();
  const next = page.eventSources[page.eventSources.length - 1];
  next.open();
  next.send('hello', { server_build: 'aaaa' });
  next.send('continuity', { state: 'unavailable' });
  await page.clock.advance(5000);
  beat(next);

  assert.strictEqual(page.modal(), null, 'live HTTP stream clears transport-lost modal instead of wedging on trying');
});

asyncCase('reconnect modal: live continuity-unavailable stream ignores visibilitychange return and does not wedge modal', async () => {
  const page = reconnectModalPage();
  const src = page.eventSources[0];
  src.open();
  src.send('hello', { server_build: 'aaaa' });
  src.send('continuity', { state: 'unavailable' });
  assert.strictEqual(page.window.appEvents.getMetrics().state, 'disconnected');

  page.document.hidden = true;
  page.document.visibilityState = 'hidden';
  await page.clock.advance(5000);
  page.document.hidden = false;
  page.document.visibilityState = 'visible';
  page.document.dispatchEvent({ type: 'visibilitychange' });
  await page.clock.advance(4000);
  beat(src);

  assert.strictEqual(aboutCalls(page).length, 0, 'does not probe a live heartbeating stream on tab return');
  assert.strictEqual(page.modal(), null, 'does not mount transport-lost modal on continuity-unavailable tab return');

  // Turning off Wi-Fi while on a live heartbeating continuity-unavailable stream does not hijack with an offline modal.
  page.navigatorState.onLine = false;
  page.window.dispatchEvent({ type: 'offline' });
  await page.clock.advance(6000);
  beat(src);
  assert.strictEqual(src.closed, false, 'live stream stays open');
  assert.strictEqual(page.modal(), null, 'does not mount offline modal over live continuity-unavailable stream');
});

asyncCase('reconnect modal: streams that emit hello and continuity:connecting then drop stay on bounded backoff, and hold nothing up', async () => {
  const page = reconnectModalPage();
  openStream(page.eventSources[0]);
  page.eventSources[0].error(false);
  await flush();
  page.window.appEvents.want(() => {});
  for (let t = 0; t < 30000; t += 250) {
    for (const call of aboutCalls(page)) if (!call.settled) call.respond(200, '{}');
    await flush();
    const latest = page.eventSources[page.eventSources.length - 1];
    if (latest.readyState === 0 && !latest.closed) {
      latest.open();
      latest.send('hello', { server_build: 'aaaa' });
      latest.send('continuity', { state: 'connecting' });
      latest.error(false);
    }
    await page.clock.advance(250);
  }
  assert.ok(page.eventSources.length <= 8, `expected bounded backoff after continuity:connecting drops, opened ${page.eventSources.length} streams`);
  assert.strictEqual(page.modal(), null);
});

asyncCase('reconnect modal: online/visibilitychange during active connect does not start a racing probe, and late probes cannot disrupt recovery', async () => {
  const page = reconnectModalPage();
  openStream(page.eventSources[0]);
  await page.pressIntoLoss();

  // Probe answers 200 and connect() starts a new EventSource handshake.
  aboutCalls(page).find((call) => !call.settled).respond(200, '{}');
  await flush();
  assert.strictEqual(page.eventSources.length, 2);
  const callsWhileConnecting = aboutCalls(page).length;

  // online and visibilitychange while the new EventSource is connecting must not spawn a competing probe.
  page.window.dispatchEvent({ type: 'online' });
  page.document.dispatchEvent({ type: 'visibilitychange' });
  await flush();
  assert.strictEqual(aboutCalls(page).length, callsWhileConnecting, 'no racing probe during active connect handshake');

  // Separate race: if an in-flight probe settles AFTER a stream already recovered, it must not tear down or mark disconnected.
  openStream(page.eventSources[1]);
  assert.strictEqual(page.modal(), null);
  page.eventSources[1].error(false);
  await flush();
  assert.strictEqual(aboutCalls(page).length, callsWhileConnecting + FANOUT, 'probe is in flight');
  // Simulate a live stream delivering connected before the in-flight probe settles.
  const probeCalls = aboutCalls(page).slice(callsWhileConnecting);
  page.eventSources[1].readyState = 1;
  page.eventSources[1].closed = false;
  page.eventSources[1].send('continuity', { state: 'connected', generation: 3, epoch: 1 });
  assert.strictEqual(page.window.appEvents.getMetrics().state, 'connected');
  for (const call of probeCalls) call.failTransport();
  await page.clock.advance(6000);
  assert.strictEqual(page.window.appEvents.getMetrics().state, 'connected', 'stale failed probe does not flip recovered stream back to disconnected');
  assert.strictEqual(page.modal(), null, 'stale failed probe does not mount modal');
});

asyncCase('link: a question asked after a read without an answer finds the loss, or that there is none, and is asked once', async () => {
  const page = reconnectModalPage();
  openStream(page.eventSources[0]);
  const { checkLink, linkLost } = page.window.appEvents;
  const first = checkLink();
  assert.strictEqual(checkLink(), first, 'two that wonder at once share the question');
  await flush();
  aboutCalls(page).forEach((call) => call.respond(200, '{}'));
  assert.strictEqual(await first, true);
  assert.strictEqual(linkLost(), false);
  // The stream may still look fine: only an answer to this says so.
  beat(page.eventSources[0]);
  const second = checkLink();
  await flush();
  assert.strictEqual(linkLost(), false, 'nothing is known until it is answered');
  aboutCalls(page).filter((call) => !call.settled).forEach((call) => call.failTransport());
  assert.strictEqual(await second, false);
  assert.strictEqual(linkLost(), true);
  const asked = aboutCalls(page).length;
  assert.strictEqual(await checkLink(), false, 'a known loss is not asked about again');
  assert.strictEqual(aboutCalls(page).length, asked);

  // Something the journal sent while the question was out is an answer too.
  const heard = reconnectModalPage();
  openStream(heard.eventSources[0]);
  const third = heard.window.appEvents.checkLink();
  await flush();
  beat(heard.eventSources[0]);
  aboutCalls(heard).forEach((call) => call.failTransport());
  assert.strictEqual(await third, true);

  // Hidden meanwhile, it knows nothing.
  const hidden = reconnectModalPage();
  openStream(hidden.eventSources[0]);
  const fourth = hidden.window.appEvents.checkLink();
  await flush();
  hidden.document.hidden = true;
  hidden.document.visibilityState = 'hidden';
  hidden.document.dispatchEvent({ type: 'visibilitychange' });
  assert.strictEqual(await fourth, null);
  assert.strictEqual(hidden.window.appEvents.linkLost(), false);
});

// The stream still looks open. The page asks after a press, nothing answers,
// and the press is held.
async function lostByQuestion({ press = true } = {}) {
  const page = reconnectModalPage();
  openStream(page.eventSources[0]);
  const answer = page.window.appEvents.checkLink();
  await flush();
  aboutCalls(page).forEach((call) => call.failTransport());
  assert.strictEqual(await answer, false);
  if (press) {
    await page.press();
    assert.ok(page.modal(), 'the press is held, and the dialog says so');
  }
  return page;
}

// The round that is out is answered, and a new stream opens: all is as before.
async function backFrom(page, name) {
  assert.ok(aboutCalls(page).some((call) => !call.settled), `${name}: a question is out`);
  aboutCalls(page).filter((call) => !call.settled)[0].respond(200, '{}');
  await flush();
  assert.strictEqual(page.window.appEvents.linkLost(), false, name);
  assert.strictEqual(page.modal(), null, name);
  assert.strictEqual(page.eventSources.length, 2, `${name}: one new stream`);
  openStream(page.eventSources[1]);
  assert.strictEqual(page.window.appEvents.getMetrics().state, 'connected', name);
  const asked = aboutCalls(page).length;
  await page.clock.advance(5000);
  beat(page.eventSources[1]);
  await page.clock.advance(5000);
  assert.strictEqual(aboutCalls(page).length, asked, `${name}: nothing more is asked`);
  assert.strictEqual(page.eventSources.length, 2, name);
}

for (const [name, again] of Object.entries({
  'try now': (page) => page.byClass('reconnect-modal-try-now').click(),
  'the browser is online again': (page) => page.window.dispatchEvent({ type: 'online' }),
})) {
  asyncCase(`link: one the page's own question found lost is asked for again at once: ${name}`, async () => {
    const page = await lostByQuestion();
    const asked = aboutCalls(page).length;
    again(page);
    await flush();
    assert.strictEqual(aboutCalls(page).length, asked + FANOUT, name);
    await backFrom(page, name);
  });
}

asyncCase('link: one the page\'s own question found lost is asked for again when the dialog says, and later each time', async () => {
  const page = await lostByQuestion();
  const waiting = (seconds, attempts) => page.t('journal.window.shared.websocket.modal.status.waiting',
    [['quantity', attempts], ['seconds', String(seconds)], ['attempts', String(attempts)]]);
  const said = () => page.byClass('reconnect-modal-status-text').textContent;
  assert.strictEqual(page.window.appEvents.getMetrics().state, 'disconnected', 'the status says so too');
  assert.strictEqual(page.eventSources[0].closed, true, 'its connection is free for the next question');
  assert.strictEqual(said(), waiting(2, 1));
  const asked = aboutCalls(page).length;
  await page.clock.advance(1550);
  assert.strictEqual(aboutCalls(page).length, asked);
  await page.clock.advance(100);
  assert.strictEqual(aboutCalls(page).length, asked + FANOUT, 'two seconds after the first');
  aboutCalls(page).filter((call) => !call.settled).forEach((call) => call.failTransport());
  await flush();
  assert.strictEqual(said(), waiting(4, 2));
  await page.clock.advance(3900);
  assert.strictEqual(aboutCalls(page).length, asked + FANOUT);
  await page.clock.advance(200);
  assert.strictEqual(aboutCalls(page).length, asked + 2 * FANOUT, 'and four after that');
  await backFrom(page, 'the timer');

  // Nobody has to be waiting for it.
  const quiet = await lostByQuestion({ press: false });
  await quiet.clock.advance(2000);
  await backFrom(quiet, 'nothing pressed');
});

asyncCase('link: a question that finds it lost joins the tries that are already out, and starts none for a page out of sight', async () => {
  const page = reconnectModalPage();
  openStream(page.eventSources[0]);
  const answer = page.window.appEvents.checkLink();
  page.eventSources[0].error(false);
  await flush();
  assert.strictEqual(probeRounds(page), 2, 'its own, and the stream\'s');
  aboutCalls(page).forEach((call) => call.failTransport());
  assert.strictEqual(await answer, false);
  await flush();
  await page.clock.advance(2000);
  assert.strictEqual(probeRounds(page), 3, 'one next round');

  // A try that is due already isn't put off.
  const due = reconnectModalPage();
  openStream(due.eventSources[0]);
  due.eventSources[0].error(false);
  await flush();
  aboutCalls(due).forEach((call) => call.respond(500, '{}'));
  await flush();
  await due.clock.advance(1500);
  const late = due.window.appEvents.checkLink();
  await flush();
  aboutCalls(due).filter((call) => !call.settled).forEach((call) => call.failTransport());
  assert.strictEqual(await late, false);
  assert.strictEqual(probeRounds(due), 2);
  await due.clock.advance(500);
  assert.strictEqual(probeRounds(due), 3, 'two seconds after the answer that scheduled it');

  // An older app's proxy refused the page, which loads again. There is nothing
  // to bring back.
  const leaving = reconnectModalPage();
  openStream(leaving.eventSources[0]);
  const own = leaving.window.appEvents.checkLink();
  await flush();
  leaving.eventSources[0].error(false);
  await flush();
  aboutCalls(leaving).at(-1).respond(403, '', { 'X-SPL-Loopback-Refused': 'capability' });
  await flush();
  aboutCalls(leaving).slice(0, FANOUT).forEach((call) => call.failTransport());
  assert.strictEqual(await own, false);
  await leaving.clock.advance(60000);
  assert.deepStrictEqual([probeRounds(leaving), leaving.eventSources.length], [2, 1]);

  const hidden = reconnectModalPage();
  openStream(hidden.eventSources[0]);
  const see = (away) => {
    hidden.document.hidden = away;
    hidden.document.visibilityState = away ? 'hidden' : 'visible';
    hidden.document.dispatchEvent({ type: 'visibilitychange' });
  };
  see(true);
  const away = hidden.window.appEvents.checkLink();
  await flush();
  aboutCalls(hidden).forEach((call) => call.failTransport());
  assert.strictEqual(await away, false);
  await hidden.clock.advance(60000);
  assert.strictEqual(probeRounds(hidden), 1);
  see(false);
  await flush();
  assert.strictEqual(probeRounds(hidden), 2, 'it asks as soon as it is seen');
  await backFrom(hidden, 'seen again');
});

asyncCase('link: the app is asked for its connection once for as long as the dialog is up, and again for the next press', async () => {
  const page = await lostByQuestion({ press: false });
  const wakes = [];
  page.window.solDashboardHost = { onScreen: true, retired: false, sending: () => 1, wake: (reason) => wakes.push(reason) };
  await page.press();
  assert.ok(page.modal());
  for (let round = 0; round < 6; round += 1) {
    await page.clock.advance(10000);
    aboutCalls(page).filter((call) => !call.settled).forEach((call) => call.failTransport());
    await flush();
  }
  await page.press();
  assert.deepStrictEqual(wakes, ['blocked'], 'a minute of tries, and a second press under the dialog');
  page.byClass('reconnect-modal-cancel').click();
  await page.press();
  assert.deepStrictEqual(wakes, ['blocked', 'blocked']);
});

asyncCase('link: a stream is late once its heartbeat is, or while it isn\'t open', async () => {
  const page = reconnectModalPage();
  const { heartbeatLate } = page.window.appEvents;
  assert.strictEqual(heartbeatLate(), true, 'not open yet');
  openStream(page.eventSources[0]);
  assert.strictEqual(heartbeatLate(), false);
  await page.clock.advance(6500);
  assert.strictEqual(heartbeatLate(), false);
  await page.clock.advance(1);
  assert.strictEqual(heartbeatLate(), true);
  beat(page.eventSources[0]);
  assert.strictEqual(heartbeatLate(), false);
});

// ---- hidden pages

// A page whose stream is up, with the services that poll.
function appPage() {
  const page = makePage({ scripts: ['api.js', 'websocket.js', 'continuity.js'] });
  openStream(page.eventSources[0]);
  page.window.ConveyIcons = { svg: () => '' };
  page.window.CONVEY_COPY = {};
  page.document.body = page.document.createElement('body');
  vm.runInContext(staticSource('app.js'), page.context, { filename: 'app.js' });
  return page;
}

function hide(page, hidden) {
  page.document.hidden = hidden;
  page.document.visibilityState = hidden ? 'hidden' : 'visible';
  page.document.dispatchEvent({ type: 'visibilitychange' });
}

asyncCase('read deadlines explain the wait in details without showing browser messages or addresses', async () => {
  const page = appPage();
  const { SurfaceState, JournalI18n } = page.window;
  const render = detail => SurfaceState.error({ detail, serverMessage: SurfaceState.serverMessageFrom(detail) });
  const first = settledState(page.window.apiJson('/app/home/api/private-first'));
  const part = settledState(page.window.apiJson('/app/home/api/private-part'));
  await flush();
  page.server.last().respondStreaming(200, { 'Content-Type': 'application/json' }).push('{"a":');
  await page.clock.advance(31000);
  for (const [read, phase, seconds] of [[first, 'waiting', '30'], [part, 'stalled', '20']]) {
    const html = render(read.error);
    assert.ok(html.includes('<details'));
    assert.ok(html.includes(JournalI18n.renderHtml('journal.window.shared.app.timeout.' + phase, [['seconds', seconds]])));
    assert.ok(!html.includes('private-'));
  }
  const ordinary = render({ name: 'TimeoutError', message: 'private-text', url: '/private-url' });
  assert.ok(!ordinary.includes('private-') && !ordinary.includes('<details'));
});

// Time passes with the stream alive.
async function alive(page, ms) {
  for (let t = 0; t < ms; t += 5000) {
    await page.clock.advance(5000);
    beat(page.eventSources[page.eventSources.length - 1]);
  }
  await flush();
}

// The link goes, known at once, and comes back on a new stream.
async function drop(page) {
  page.eventSources[page.eventSources.length - 1].error(true);
  await flush();
  for (const call of aboutCalls(page)) if (!call.settled) call.failTransport();
  await flush();
}
async function restore(page) {
  page.window.dispatchEvent({ type: 'online' });
  await flush();
  for (const call of aboutCalls(page)) if (!call.settled) call.respond(200, '{}');
  await flush();
  openStream(page.eventSources[page.eventSources.length - 1]);
  await flush();
}

// The journal answers the question a return asks.
async function answerReturn(page) {
  await flush();
  for (const call of aboutCalls(page)) if (!call.settled) call.respond(200, '{}');
  await flush();
}

function lock(page) {
  let covered = false;
  page.window.solDashboardLock = { refresh() {}, heartbeat() {}, get covered() { return covered; } };
  return {
    cover(type) { covered = true; if (type) page.window.dispatchEvent({ type }); },
    uncover() { covered = false; page.window.dispatchEvent({ type: 'sol-dashboard-unlocked' }); },
  };
}

function counted(page, options) {
  const heard = { runs: 0 };
  heard.stop = page.window.solContinuity.onReturn(() => { heard.runs += 1; }, options);
  return heard;
}

asyncCase('visit: it ends for good when the PIN is needed, and with nothing else', async () => {
  const page = appPage();
  const pin = lock(page);
  const first = page.window.solContinuity.visit();
  hide(page, true);
  hide(page, false);
  pin.cover();
  pin.uncover();
  assert.strictEqual(first(), true, 'a cover that was no lock, or a hidden page');
  pin.cover('sol-dashboard-pin-needed');
  assert.strictEqual(first(), false);
  pin.uncover();
  assert.strictEqual(first(), false, 'also once it is over');
  assert.strictEqual(page.window.solContinuity.visit()(), true, 'a new one starts afresh');
});

asyncCase('hidden: a poll stops while hidden and reads once when the journal answers again', async () => {
  const page = appPage();
  let runs = 0;
  page.window.AppServices.visibleInterval(() => { runs += 1; }, 15000);
  await alive(page, 30000);
  assert.strictEqual(runs, 2);
  hide(page, true);
  await alive(page, 5 * 60 * 1000);
  assert.strictEqual(runs, 2, 'nothing runs while hidden');
  hide(page, false);
  await flush();
  assert.strictEqual(runs, 2, 'not before the journal has answered');
  assert.strictEqual(aboutCalls(page).length, 1, 'one small question');
  aboutCalls(page)[0].respond(200, '{}');
  await flush();
  assert.strictEqual(runs, 3, 'one read on return');
  await alive(page, 15000);
  assert.strictEqual(runs, 4, 'then the cadence carries on');
});

asyncCase('return: a frame on the stream is an answer too, and the two are one return', async () => {
  const page = appPage();
  const heard = counted(page);
  hide(page, true);
  hide(page, false);
  await flush();
  assert.strictEqual(heard.runs, 0);
  beat(page.eventSources[0]);
  await flush();
  assert.strictEqual(heard.runs, 0, 'a frame from before the page was seen is delivered first');
  await page.clock.advance(3000);
  beat(page.eventSources[0]);
  await flush();
  assert.strictEqual(heard.runs, 1);
  assert.strictEqual(aboutCalls(page)[0].aborted, true, 'the question is over');
});

asyncCase('return: two quick returns are two questions, and an old answer tells neither', async () => {
  const page = appPage();
  const heard = counted(page);
  const fetched = page.server.fetch;
  // A browser that delivers an answer to a question already given up.
  const late = [];
  page.context.fetch = (url, init = {}) => {
    if (!String(url).startsWith('/api/system/about')) return fetched(url, init);
    return new Promise((resolve) => late.push((status) => resolve(new Response('{}', { status }))));
  };
  hide(page, true);
  hide(page, false);
  hide(page, true);
  hide(page, false);
  await flush();
  assert.strictEqual(late.length, 2);
  for (const status of [200, 401]) {
    late[0](status);
    await flush();
    assert.strictEqual(heard.runs, 0, `an old ${status} is no return`);
  }
  assert.deepStrictEqual(page.assigned, []);
  late[1](200);
  await flush();
  assert.strictEqual(heard.runs, 1);
});

asyncCase('return: an old refusal doesn\'t move a page that asks again', async () => {
  const page = appPage();
  counted(page);
  const late = [];
  page.context.fetch = () => new Promise((resolve) => late.push((status) => resolve(new Response('', { status }))));
  hide(page, true);
  hide(page, false);
  hide(page, true);
  await flush();
  late[0](401);
  await flush();
  assert.deepStrictEqual(page.assigned, [], 'nor one that is hidden');
  hide(page, false);
  await flush();
  late[1](401);
  await flush();
  assert.deepStrictEqual(page.assigned, ['/'], 'the current one does');
});

asyncCase('return: the stream\'s own question is of one visit too', async () => {
  const page = appPage();
  page.eventSources[0].error(true);
  await flush();
  assert.strictEqual(aboutCalls(page).length, FANOUT);
  hide(page, true);
  await flush();
  assert.ok(aboutCalls(page).every((call) => call.aborted), 'hiding ends it');
  assert.strictEqual(page.window.appEvents.linkLost(), false, 'and it found nothing');
  hide(page, false);
  await flush();
  assert.strictEqual(aboutCalls(page).length, FANOUT * 2, 'a new one goes at once');
  assert.deepStrictEqual(page.assigned, []);
});

asyncCase('return: a question the journal can\'t answer well is asked again, until one is', async () => {
  const page = appPage();
  const heard = counted(page);
  hide(page, true);
  hide(page, false);
  await flush();
  aboutCalls(page)[0].respond(500, '');
  await page.clock.advance(1900);
  assert.strictEqual(aboutCalls(page).length, 1);
  await page.clock.advance(200);
  assert.strictEqual(aboutCalls(page).length, 2);
  aboutCalls(page)[1].failTransport();
  await page.clock.advance(4100);
  assert.strictEqual(aboutCalls(page).length, 3);
  assert.strictEqual(heard.runs, 0);
  aboutCalls(page)[2].respond(200, '{}');
  await flush();
  assert.strictEqual(heard.runs, 1);
  await page.clock.advance(9000);
  assert.strictEqual(aboutCalls(page).length, 3, 'and then no more');
});

asyncCase('return: a silent stream and no answers become a lost link, and its return is told', async () => {
  const page = appPage();
  const heard = counted(page);
  hide(page, true);
  hide(page, false);
  for (let t = 0; t < 40000; t += 1000) {
    for (const call of aboutCalls(page)) if (!call.settled) call.failTransport();
    await page.clock.advance(1000);
  }
  assert.strictEqual(page.window.appEvents.linkLost(), true);
  assert.strictEqual(heard.runs, 0);
  await restore(page);
  assert.strictEqual(heard.runs, 1);
});

asyncCase('return: with the event bus down, one answer from the journal is enough', async () => {
  const page = appPage();
  const heard = counted(page);
  page.eventSources[0].send('continuity', { state: 'unavailable' });
  hide(page, true);
  hide(page, false);
  await flush();
  aboutCalls(page)[0].respond(200, '{}');
  await flush();
  assert.strictEqual(heard.runs, 1);
});

asyncCase('return: a page hidden again before its reads start keeps the return for later', async () => {
  const page = appPage();
  const heard = counted(page);
  page.window.solContinuity.onReturn(() => {});
  await drop(page);
  // The link is back and gone from sight in the same breath.
  page.window.dispatchEvent({ type: 'online' });
  await flush();
  const stop = page.window.appEvents.onLink(() => hide(page, true));
  aboutCalls(page).filter((call) => !call.settled).forEach((call) => call.respond(200, '{}'));
  await flush();
  stop();
  assert.strictEqual(heard.runs, 0, 'nothing is read out of sight');
  hide(page, false);
  await flush();
  aboutCalls(page).filter((call) => !call.settled).forEach((call) => call.respond(200, '{}'));
  await flush();
  assert.strictEqual(heard.runs, 1, 'and it isn\'t lost');
});

asyncCase('link: only a question with no answer loses it', async () => {
  const page = appPage();
  const { appEvents } = page.window;
  // Waits for the next question and answers it.
  const answerNext = async (status, body = '') => {
    for (let i = 0; i < 20 && aboutCalls(page).every((call) => call.settled); i += 1) await page.clock.advance(1000);
    const asked = aboutCalls(page).filter((call) => !call.settled);
    assert.ok(asked.length > 0, 'asked again');
    asked.forEach((call) => call.respond(status, body));
    await flush();
  };
  page.eventSources[0].error(true);
  await flush();
  assert.strictEqual(appEvents.linkLost(), false, 'a dropped stream alone is not a lost link');
  await answerNext(500);
  assert.strictEqual(appEvents.linkLost(), false, 'nor is a journal that answers badly');
  // A gateway's failure is asked about again before the question ends.
  for (let i = 0; i < 4 && !appEvents.linkLost(); i += 1) await answerNext(502);
  assert.strictEqual(appEvents.linkLost(), true, 'a gateway that can\'t reach it is');
  await answerNext(500);
  assert.strictEqual(appEvents.linkLost(), true, 'a bad answer doesn\'t bring it back');
  await answerNext(200, '{}');
  assert.strictEqual(appEvents.linkLost(), false, 'a good one does');
});

asyncCase('link: a question the phone\'s own proxy refused doesn\'t lose it', async () => {
  const page = appPage();
  page.eventSources[0].error(true);
  await flush();
  aboutCalls(page).forEach((call) => call.respond(403, '', { 'X-SPL-Loopback-Refused': '1' }));
  await flush();
  assert.strictEqual(page.window.appEvents.linkLost(), false);
  assert.strictEqual(page.reloads.length, 1);
  assert.deepStrictEqual(page.assigned, []);
});

asyncCase('link: nothing but its own question or the stream brings a lost one back', async () => {
  const page = appPage();
  const heard = counted(page);
  const { appEvents } = page.window;
  // Asked in an earlier visit, and still arriving.
  const old = settledState(page.window.apiJson('/app/x/api/big'));
  await flush();
  const body = page.server.last().respondStreaming(200, JSON_TYPE);
  hide(page, true);
  hide(page, false);
  await answerReturn(page);
  assert.strictEqual(heard.runs, 1);
  await drop(page);
  const still = (why) => {
    assert.strictEqual(appEvents.linkLost(), true, why);
    assert.strictEqual(heard.runs, 1, why);
  };
  still('lost');
  body.push('{"a":');
  await flush();
  still('a late part of an old answer');
  body.push('1}');
  body.end();
  await flush();
  assert.deepStrictEqual(old.value, { a: 1 });
  still('an old answer complete');
  const ends = {
    'a file the browser kept': ['/static/0123456789abcdef/app.js', 200],
    'an answer to another read': ['/app/x/api/state', 200],
    'an error': ['/app/x/api/state', 500],
    'a denial': ['/app/x/api/state', 401],
    'a refusal by the phone\'s proxy': ['/app/x/api/state', 403],
  };
  for (const [name, [url, status]] of Object.entries(ends)) {
    for (const read of [() => page.window.fetch(url), () => page.window.apiJson(url, { noAuthRedirect: true })]) {
      settledState(read());
      await flush();
      page.server.last().respond(status, '{}', status === 403 ? { 'X-SPL-Loopback-Refused': '1' } : JSON_TYPE);
      await flush();
      still(name);
    }
  }
  await restore(page);
  assert.strictEqual(appEvents.linkLost(), false);
  assert.strictEqual(heard.runs, 2, 'one return');
});

asyncCase('link: only this visit\'s own reads keep a link from being called lost', async () => {
  const reads = {
    'an old read': [(page) => page.window.apiJson('/app/x/api/big'), true, true],
    'a file': [(page) => page.window.fetch('/static/0123456789abcdef/app.js'), false, true],
    'a read of this visit': [(page) => page.window.apiJson('/app/x/api/big'), false, false],
  };
  for (const [name, [read, older, lost]] of Object.entries(reads)) {
    const page = appPage();
    settledState(read(page));
    await flush();
    const call = page.server.last();
    if (older) {
      hide(page, true);
      hide(page, false);
      await answerReturn(page);
    }
    page.eventSources[0].error(true);
    await flush();
    const body = call.respondStreaming(200, JSON_TYPE);
    await flush();
    body.push('{');
    await flush();
    aboutCalls(page).forEach((asked) => asked.failTransport());
    await flush();
    assert.strictEqual(page.window.appEvents.linkLost(), lost, name);
  }
});

asyncCase('link: a question that fails while an answer is still arriving finds nothing', async () => {
  for (const read of [(page) => page.window.apiJson('/app/x/api/big'), (page) => page.window.fetch('/app/x/api/big').then((response) => response.text())]) {
    const page = appPage();
    const got = settledState(read(page));
    await flush();
    const body = page.server.last().respondStreaming(200, JSON_TYPE);
    await flush();
    page.eventSources[0].error(true);
    await flush();
    body.push('{}');
    await flush();
    aboutCalls(page).forEach((call) => call.failTransport());
    await flush();
    assert.strictEqual(page.window.appEvents.linkLost(), false);
    body.end();
    await flush();
    assert.strictEqual(got.done, true);
  }
});

asyncCase('link: a question that waits out its time while others are answered finds nothing', async () => {
  const page = appPage();
  page.eventSources[0].error(true);
  await flush();
  page.window.apiJson('/app/x/api/state');
  await flush();
  page.server.last().respond(200, '{}', JSON_TYPE);
  await flush();
  aboutCalls(page).forEach((call) => call.failTransport());
  await flush();
  assert.strictEqual(page.window.appEvents.linkLost(), false);
});

asyncCase('link: a browser with no network still finds a journal on its own computer', async () => {
  const page = makePage({ scripts: ['api.js', 'websocket.js', 'continuity.js'] });
  page.context.navigator = { onLine: false };
  openStream(page.eventSources[0]);
  page.eventSources[0].error(true);
  await flush();
  assert.strictEqual(aboutCalls(page).length, 1, 'one quiet question');
  assert.strictEqual(page.window.appEvents.linkLost(), false);
  aboutCalls(page)[0].failTransport();
  await flush();
  assert.strictEqual(page.window.appEvents.linkLost(), true);
  await page.clock.advance(2100);
  assert.strictEqual(aboutCalls(page).length, 2, 'asked again');
  aboutCalls(page)[1].respond(200, '{}');
  await flush();
  assert.strictEqual(page.window.appEvents.linkLost(), false);
  assert.strictEqual(page.eventSources.length, 2, 'and the stream is opened again');
});

asyncCase('return: a poll and a listener rest while the link is lost, and hear one return', async () => {
  const page = appPage();
  let polls = 0;
  let rests = 0;
  page.window.AppServices.visibleInterval(() => { polls += 1; }, 1000);
  const heard = counted(page, { onRest: () => { rests += 1; } });
  await drop(page);
  assert.strictEqual(page.window.appEvents.linkLost(), true);
  assert.strictEqual(rests, 1);
  await page.clock.advance(1500);
  assert.strictEqual(polls, 0, 'no poll on a lost link');
  // Hidden and shown again while it is lost, then back: still one return.
  hide(page, true);
  hide(page, false);
  await restore(page);
  assert.strictEqual(page.window.appEvents.linkLost(), false);
  assert.strictEqual(heard.runs, 1);
  assert.strictEqual(polls, 1);
  assert.strictEqual(rests, 1);
});

asyncCase('return: a link that comes back while the page is hidden is told when it is seen', async () => {
  const page = appPage();
  const heard = counted(page);
  await drop(page);
  hide(page, true);
  await restore(page);
  await alive(page, 10000);
  assert.strictEqual(heard.runs, 0);
  hide(page, false);
  await answerReturn(page);
  assert.strictEqual(heard.runs, 1);
});

asyncCase('return: a link that turns out to be lost tells nobody until it is back', async () => {
  const page = appPage();
  const heard = counted(page);
  hide(page, true);
  hide(page, false);
  await flush();
  await drop(page);
  assert.strictEqual(heard.runs, 0);
  await restore(page);
  assert.strictEqual(heard.runs, 1);
});

asyncCase('return: the event bus being down is not a lost link', async () => {
  const page = appPage();
  let polls = 0;
  const heard = counted(page);
  page.window.AppServices.visibleInterval(() => { polls += 1; }, 5000);
  page.eventSources[0].send('continuity', { state: 'unavailable' });
  assert.strictEqual(page.window.appEvents.getMetrics().connected, false);
  assert.strictEqual(page.window.appEvents.linkLost(), false);
  await alive(page, 10000);
  assert.strictEqual(polls, 2, 'polls carry on');
  assert.strictEqual(heard.runs, 0, 'and nothing has returned');
});

asyncCase('return: a page that was only locked, never hidden, returns once after the unlock', async () => {
  const page = appPage();
  const dashboard = lock(page);
  const heard = counted(page);
  dashboard.cover('sol-dashboard-pin-needed');
  await answerReturn(page);
  assert.strictEqual(heard.runs, 0);
  dashboard.uncover();
  await answerReturn(page);
  assert.strictEqual(heard.runs, 1);
});

asyncCase('return: a real lock rests the page, and the moment\'s cover of a move does not', async () => {
  const page = appPage();
  const dashboard = lock(page);
  const heard = counted(page);
  dashboard.cover('sol-dashboard-locked');
  dashboard.uncover();
  await answerReturn(page);
  assert.strictEqual(heard.runs, 0, 'a move is no return');
  assert.strictEqual(aboutCalls(page).length, 0, 'and asks nothing');
  dashboard.cover('sol-dashboard-pin-needed');
  hide(page, true);
  hide(page, false);
  await answerReturn(page);
  assert.strictEqual(heard.runs, 0, 'nothing returns behind the lock');
  assert.strictEqual(aboutCalls(page).length, 0, 'and a locked page asks nothing');
  dashboard.uncover();
  await answerReturn(page);
  assert.strictEqual(heard.runs, 1);
  // The lock comes down between the question and its answer.
  hide(page, true);
  hide(page, false);
  await flush();
  dashboard.cover('sol-dashboard-pin-needed');
  await answerReturn(page);
  assert.strictEqual(heard.runs, 1);
  dashboard.uncover();
  await answerReturn(page);
  assert.strictEqual(heard.runs, 2);
  // A move covers the page between the two.
  hide(page, true);
  hide(page, false);
  await flush();
  dashboard.cover('sol-dashboard-locked');
  await answerReturn(page);
  assert.strictEqual(heard.runs, 2, 'nothing returns behind a move\'s cover');
  dashboard.uncover();
  await answerReturn(page);
  assert.strictEqual(heard.runs, 3);
});

asyncCase('return: a poll that starts while the page rests waits for the return', async () => {
  const page = appPage();
  let polls = 0;
  hide(page, true);
  page.window.AppServices.visibleInterval(() => { polls += 1; }, 5000);
  await alive(page, 20000);
  assert.strictEqual(polls, 0);
  hide(page, false);
  await answerReturn(page);
  assert.strictEqual(polls, 1);
});

asyncCase('return: one that lands during a read runs it once more, never on top', async () => {
  const page = appPage();
  const reads = [];
  page.window.solContinuity.onReturn(() => new Promise((resolve) => reads.push(resolve)));
  const comeBack = async () => {
    hide(page, true);
    hide(page, false);
    await answerReturn(page);
  };
  await comeBack();
  assert.strictEqual(reads.length, 1);
  await comeBack();
  await comeBack();
  assert.strictEqual(reads.length, 1, 'not stacked');
  reads[0]();
  await flush();
  assert.strictEqual(reads.length, 2, 'once more for both');
  reads[1]();
  await flush();
  assert.strictEqual(reads.length, 2);
  // One that fails doesn't end the listening.
  page.window.solContinuity.onReturn(() => Promise.reject(new Error('no')));
  await comeBack();
  reads[2]();
  await comeBack();
  assert.strictEqual(reads.length, 4);
});

asyncCase('return: what starts after the page is back has read already and is owed nothing', async () => {
  const page = appPage();
  hide(page, true);
  const early = counted(page);
  hide(page, false);
  const late = counted(page);
  let polls = 0;
  page.window.AppServices.visibleInterval(() => { polls += 1; }, 5000);
  early.stop();
  const kept = counted(page);
  await flush();
  await answerReturn(page);
  assert.deepStrictEqual([early.runs, late.runs, kept.runs, polls], [0, 0, 0, 0]);
  await alive(page, 5000);
  assert.strictEqual(polls, 1, 'its cadence started with it');
  hide(page, true);
  hide(page, false);
  await answerReturn(page);
  assert.deepStrictEqual([late.runs, kept.runs, polls], [1, 1, 2]);
});

asyncCase('return: something drawn from what the page has keeps time while the link is lost', async () => {
  const page = appPage();
  let draws = 0;
  page.window.AppServices.visibleInterval(() => { draws += 1; }, 1000, { local: true });
  await drop(page);
  await page.clock.advance(1500);
  assert.strictEqual(draws, 1);
  hide(page, true);
  await page.clock.advance(3000);
  assert.strictEqual(draws, 1);
});

asyncCase('return: an answer that refuses the page is not a return', async () => {
  const page = appPage();
  const heard = counted(page);
  hide(page, true);
  hide(page, false);
  await flush();
  aboutCalls(page)[0].respond(401, '');
  await flush();
  assert.strictEqual(heard.runs, 0);
  assert.deepStrictEqual(page.assigned, ['/']);
});

asyncCase('hidden: a wait for the page to be seen runs once, when it is', async () => {
  const page = appPage();
  let runs = 0;
  hide(page, true);
  page.window.AppServices.whenVisible(() => { runs += 1; });
  await page.clock.advance(60000);
  assert.strictEqual(runs, 0);
  hide(page, false);
  hide(page, true);
  hide(page, false);
  assert.strictEqual(runs, 1);
});

asyncCase('still working: every loading state carries the line, held back for ten seconds', async () => {
  const page = appPage();
  const html = page.window.SurfaceState.loading({ text: 'loading' });
  assert.ok(html.includes('data-role="still-working"'), html);
  const css = staticSource('app.css');
  const rule = /\.surface-state-still\s*\{([^}]*)\}/.exec(css);
  assert.ok(rule && /visibility:\s*hidden/.test(rule[1]), 'hidden from sight and from assistive technology');
  assert.ok(/animation:[^;]*\b10s\b/.test(rule[1]), 'shown at ten seconds');
  const handWritten = [];
  const roots = [path.join(crateDir, 'assets'), ...['home-web', 'transcripts-web', 'import-web']
    .map((crate) => path.join(crateDir, '..', `solstone-core-${crate}`, 'assets'))];
  const walk = (dir) => {
    for (const entry of fs.readdirSync(dir, { withFileTypes: true })) {
      const full = path.join(dir, entry.name);
      if (entry.isDirectory()) { if (entry.name !== 'tests' && entry.name !== 'vendor') walk(full); continue; }
      if (!/\.(html|js)$/.test(entry.name)) continue;
      const text = fs.readFileSync(full, 'utf8');
      const states = text.split('surface-state--loading').length - 1;
      const lines = text.split('data-role="still-working"').length - 1;
      if (states && full.endsWith('app.js')) continue;
      if (states !== lines) handWritten.push(`${path.relative(crateDir, full)}: ${states} states, ${lines} lines`);
    }
  };
  roots.forEach(walk);
  assert.deepStrictEqual(handWritten, []);
});

(async () => {
  for (const run of queue) await run();
  console.log('DOM CASES: ' + cases + ' passed');
})().catch((error) => {
  console.error(error.stack || error);
  process.exitCode = 1;
});
