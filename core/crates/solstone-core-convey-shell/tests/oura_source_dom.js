// SPDX-License-Identifier: AGPL-3.0-only
// Copyright (c) 2026 sol pbc

'use strict';

const assert = require('assert');
const harness = require('./source_detail_harness.js');

let cases = 0;
async function test(name, fn) {
  try {
    await fn();
    cases += 1;
  } catch (err) {
    err.message = `oura_source_dom: ${name}: ${err.message}`;
    throw err;
  }
}

function makeHarness(dir, handler) {
  return harness(dir, handler, 'oura', 'oura_source.js');
}

const OURA = '/app/settings/api/oura';
const NOTHING = { has_app: false, connected: false, attention_code: null };
const CONNECTED = { has_app: true, connected: true, attention_code: null };
const PENDING = { attemptId: 'att-0', authorizeUrl: 'https://cloud.ouraring.com/oauth/authorize?state=st', expectedState: 'st', redirectUri: 'http://localhost:8765/callback' };
const CALLBACK = 'http://localhost:8765/callback?code=ok&state=st';
const AUTH = {
  version: 2, capability: 'solstoneJournalHost',
  prepare: 'auth.prepare', prepared: 'auth.prepared', authorize: 'auth.authorize',
  result: 'auth.result', cancel: 'auth.cancel', unsupported: 'auth.unsupported',
};

// A journal that keeps the connection and one sign-in attempt, with the
// shell's own sign-in broker.
async function ouraPage(dir, status, { pending = null, journalHost = null } = {}) {
  const h = harness(dir, (url, method, body) => {
    if (url === OURA) {
      if (method === 'DELETE') {
        h.pending = null;
        h.status = { ...h.status, connected: false, attention_code: null };
      }
      return { body: { ...h.status, ...(h.pending ? { pending_setup: h.pending } : {}) } };
    }
    if (url === OURA + '/sign-in') {
      h.pending = { ...PENDING, attemptId: `att-${h.sent.length}`, redirectUri: body.redirect_uri };
      return { body: h.pending };
    }
    if (!h.pending || !url.endsWith('/' + h.pending.attemptId)) return { status: 404, body: { error: 'attempt_gone' } };
    if (method === 'POST') {
      if (!body.callback_url.includes('state=st')) return { status: 400, body: { error: 'invalid_callback' } };
      h.status = { ...CONNECTED };
    }
    h.pending = null;
    return { body: method === 'POST' ? { connected: true } : {} };
  }, 'oura', 'oura_source.js', {
    origin: 'https://remote.journal.example',
    scripts: ['external-navigation.js', 'oauth-broker.js'],
    window: { solstoneAuthContract: AUTH, ...(journalHost ? { solstoneJournalHost: journalHost } : {}) },
  });
  h.status = status;
  h.pending = pending;
  await h.settle();
  return h;
}

module.exports = async function ouraSourceCases(manifestDir) {
  cases = 0;

  await test('connected Oura with auth attention renders needs_attention, auth notice, and primary sign-in CTA', async () => {
    const h = makeHarness(manifestDir, () => ({
      status: 200,
      body: { has_app: true, connected: true, attention_code: 'auth' },
    }));
    await h.settle();
    assert.strictEqual(h.root.querySelector('.ss-pill').getAttribute('data-state'), 'needs_attention');
    const notice = h.root.querySelector('.ss-notice.err');
    assert.notStrictEqual(notice, null);
    assert.ok(notice.textContent.includes(h.t('journal.window.sources.oura.attention.auth')));
    const pri = h.root.querySelector('.ss-btn.pri');
    assert.notStrictEqual(pri, null, 'auth attention promotes sign in again to primary');
    assert.strictEqual(pri.textContent, h.t('journal.window.settings.plaud.action.sign.in.again'));
    h.dispose();
  });

  await test('connected Oura with membership attention renders membership notice without primary sign-in button', async () => {
    const h = makeHarness(manifestDir, () => ({
      status: 200,
      body: { has_app: true, connected: true, attention_code: 'membership' },
    }));
    await h.settle();
    assert.strictEqual(h.root.querySelector('.ss-pill').getAttribute('data-state'), 'needs_attention');
    const notice = h.root.querySelector('.ss-notice.err');
    assert.notStrictEqual(notice, null);
    assert.ok(notice.textContent.includes(h.t('journal.window.sources.oura.attention.membership')));
    assert.ok(!h.root.querySelector('.ss-btn.pri'), 'membership lapse does not misdirect to re-sign-in as primary');
    h.dispose();
  });

  await test('connected Oura with null attention_code stays calm on and disconnect refreshes badges', async () => {
    let connected = true;
    const h = makeHarness(manifestDir, (url, method) => {
      if (url === '/app/settings/api/oura' && method === 'DELETE') {
        connected = false;
        return { status: 200, body: { disconnected: true } };
      }
      return { status: 200, body: { has_app: true, connected, attention_code: null } };
    });
    await h.settle();
    assert.strictEqual(h.root.querySelector('.ss-pill').getAttribute('data-state'), 'on');
    assert.ok(!h.root.querySelector('.ss-notice.err'));
    assert.ok(h.root.querySelector('.ss-act-row'), 'connected Oura actions sit inside .ss-act-row');

    const discBtn = h.root.querySelectorAll('button').find(
      (b) => b.textContent === h.t('journal.window.sources.selective.action.disconnect'),
    );
    discBtn.click();
    await h.settle();
    assert.ok(h.root.querySelector('.ss-act-row'), 'disconnect confirmation actions sit inside .ss-act-row');
    const confirmBtn = h.root.querySelectorAll('button').find(
      (b) => b.textContent === h.t('journal.window.sources.selective.action.disconnect'),
    );
    confirmBtn.click();
    await h.settle();
    assert.strictEqual(h.root.querySelector('.ss-pill').getAttribute('data-state'), 'ready_to_set_up');
    assert.ok(h.badgeRefreshes() >= 1, 'disconnect notifies shell badges');
    h.dispose();
  });

  await test('resumes paste-waiting setup from pending_setup, handles cancel error without wiping, and refreshes badges on finish', async () => {
    let pending = {
      attemptId: 'oura-att-1',
      authorizeUrl: 'https://cloud.ouraring.com/oauth/authorize?state=st1',
      expectedState: 'st1',
      redirectUri: 'http://localhost:8765/callback',
    };
    let connected = false;
    let failCancel = true;
    const calls = [];
    const h = makeHarness(manifestDir, (url, method, body) => {
      calls.push({ url, method, body });
      if (url === '/app/settings/api/oura' && method === 'GET') {
        return {
          status: 200,
          body: { has_app: true, connected, attention_code: null, ...(pending ? { pending_setup: pending } : {}) },
        };
      }
      if (url === '/app/settings/api/oura/sign-in/oura-att-1' && method === 'DELETE') {
        if (failCancel) return { status: 503, body: { error: 'storage' } };
        pending = null;
        return { status: 200, body: {} };
      }
      if (url === '/app/settings/api/oura/sign-in/oura-att-1' && method === 'POST') {
        if (body.callback_url === 'bad') return { status: 400, body: { error: 'invalid_callback' } };
        pending = null;
        connected = true;
        return { status: 200, body: { connected: true } };
      }
      return { status: 200, body: {} };
    });
    await h.settle();
    assert.strictEqual(h.root.querySelector('.ss-pill').getAttribute('data-state'), 'setting_up');
    assert.ok(h.root.querySelector('#oura-return'), 'resumes paste input');

    // Failed cancel surfaces alert without wiping paste input.
    const cancelBtn = h.root.querySelectorAll('button').find(
      (b) => b.textContent === h.t('journal.window.sources.selective.action.cancel'),
    );
    cancelBtn.click();
    await h.settle();
    assert.ok(h.root.querySelector('#oura-return'), 'failed cancel keeps paste screen open');
    assert.ok(h.root.querySelector('[role="alert"]').textContent.includes(h.t('journal.window.sources.oura.load')));

    // Invalid callback keeps paste screen with inline invalid feedback; valid callback connects and refreshes badges.
    const input = h.root.querySelector('#oura-return');
    const finishBtn = h.root.querySelectorAll('button').find(
      (b) => b.textContent === h.t('journal.window.settings.plaud.action.finish'),
    );
    input.value = 'bad';
    finishBtn.click();
    await h.settle();
    assert.ok(h.root.querySelector('[role="alert"]').textContent.includes(h.t('journal.window.sources.oura.invalid')));

    input.value = 'http://localhost:8765/callback?code=ok&state=st1';
    finishBtn.click();
    await h.settle();
    assert.strictEqual(h.root.querySelector('.ss-pill').getAttribute('data-state'), 'on');
    assert.ok(h.badgeRefreshes() >= 1, 'resumed finish refreshes shell badges');
    h.dispose();
  });

  await test('navigating away during active paste-fallback signIn preserves server attempt while explicit cancel deletes it', async () => {
    const deleteCalls = [];
    const h = makeHarness(manifestDir, (url, method) => {
      if (url === '/app/settings/api/oura' && method === 'GET') {
        return { status: 200, body: { has_app: true, connected: false, attention_code: null } };
      }
      if (url === '/app/settings/api/oura/sign-in' && method === 'POST') {
        return {
          status: 200,
          body: {
            attemptId: 'oura-live-1',
            authorizeUrl: 'https://cloud.ouraring.com/oauth/authorize?state=st2',
            expectedState: 'st2',
            redirectUri: 'http://localhost:8765/callback',
          },
        };
      }
      if (method === 'DELETE' && url.startsWith('/app/settings/api/oura/sign-in/')) {
        deleteCalls.push(url);
        return { status: 200, body: {} };
      }
      return { status: 200, body: {} };
    });
    h.win.solstoneOAuthBroker = {
      supportsNativeBroker: () => false,
      run: async ({ start, onPasteFallback }) => {
        const started = await start({ redirectUri: 'http://localhost:8765/callback' });
        const fallback = await onPasteFallback({
          submitCallbackUrl: async () => {},
          openUrl: () => {},
          authorizeUrl: started.authorizeUrl,
        });
        return fallback && fallback.cancelled ? { ok: false, outcome: 'cancelled' } : { ok: true };
      },
    };
    await h.settle();

    const connectBtn = h.root.querySelectorAll('button').find(
      (b) => b.textContent === h.t('journal.window.sources.oura.connect'),
    );
    connectBtn.click();
    await h.settle();
    assert.ok(h.root.querySelector('#oura-return'), 'paste fallback mounted');

    // Dispose in real views.js order (handle.dispose() before ctx.disposed = true) preserves pending setup.
    h.dispose();
    await h.settle();
    assert.deepStrictEqual(deleteCalls, [], 'navigating away during paste fallback does not DELETE server attempt');

    // Contrast: clicking explicit Cancel during paste fallback DOES DELETE server attempt.
    const cancelDeletes = [];
    const h2 = makeHarness(manifestDir, (url, method) => {
      if (url === '/app/settings/api/oura' && method === 'GET') {
        return { status: 200, body: { has_app: true, connected: false, attention_code: null } };
      }
      if (url === '/app/settings/api/oura/sign-in' && method === 'POST') {
        return {
          status: 200,
          body: {
            attemptId: 'oura-live-2',
            authorizeUrl: 'https://cloud.ouraring.com/oauth/authorize?state=st3',
            expectedState: 'st3',
            redirectUri: 'http://localhost:8765/callback',
          },
        };
      }
      if (method === 'DELETE' && url.startsWith('/app/settings/api/oura/sign-in/')) {
        cancelDeletes.push(url);
        return { status: 200, body: {} };
      }
      return { status: 200, body: {} };
    });
    h2.win.solstoneOAuthBroker = h.win.solstoneOAuthBroker;
    await h2.settle();
    h2.root.querySelectorAll('button').find(
      (b) => b.textContent === h2.t('journal.window.sources.oura.connect'),
    ).click();
    await h2.settle();
    h2.root.querySelectorAll('button').find(
      (b) => b.textContent === h2.t('journal.window.sources.selective.action.cancel'),
    ).click();
    await h2.settle();
    assert.deepStrictEqual(cancelDeletes, ['/app/settings/api/oura/sign-in/oura-live-2'], 'explicit cancel deletes pending attempt');
    h2.dispose();
  });

  const say = (h, key) => h.t('journal.window.sources.oura.' + key);
  const button = (h, key) => h.root.querySelectorAll('button').find((one) => one.textContent === h.t(key));
  const CONNECT = 'journal.window.sources.oura.connect';
  const AGAIN = 'journal.window.settings.plaud.action.sign.in.again';
  const FINISH = 'journal.window.settings.plaud.action.finish';
  const CANCEL = 'journal.window.sources.selective.action.cancel';
  const DISCONNECT = 'journal.window.sources.selective.action.disconnect';
  const shownState = (h) => h.root.querySelector('.ss-pill').getAttribute('data-state');
  const value = (h, id) => h.root.querySelector(id).value;
  const waiting = (h) => Boolean(h.root.querySelector('#oura-return'));
  const page = (status, opts) => () => ouraPage(manifestDir, { ...status }, opts);
  const routes = (h) => h.sent.map((call) => `${call.method} ${call.url.slice(OURA.length)}`);
  const typeApp = (h) => {
    h.type('#oura-client', 'client-1');
    h.type('#oura-secret', 'secret-1');
  };
  const paste = (h, url = CALLBACK) => {
    if (!waiting(h)) return;
    h.type('#oura-return', url);
    button(h, FINISH).click();
  };

  const CHANGES = {
    'start a sign-in': {
      open: page(NOTHING),
      press(h) {
        if (!button(h, CONNECT)) return;
        typeApp(h);
        button(h, CONNECT).click();
      },
      done: (h) => waiting(h) && shownState(h) === 'setting_up',
      kept(h) {
        assert.strictEqual(value(h, '#oura-client'), 'client-1');
        assert.strictEqual(value(h, '#oura-secret'), 'secret-1');
      },
      elsewhere: (h) => { h.pending = { ...PENDING, attemptId: 'att-other' }; },
      back: (h) => { h.pending = null; },
      after: [{ status: 503, body: { error: 'storage' } }],
      refusal: { status: 409, body: { error: 'busy' }, says: (h) => say(h, 'busy') },
    },
    'finish a sign-in': {
      open: page({ ...NOTHING, has_app: true }, { pending: PENDING }),
      press: (h) => paste(h),
      done: (h) => shownState(h) === 'on',
      kept: (h) => assert.strictEqual(value(h, '#oura-return'), CALLBACK),
      denied: (h) => assert.strictEqual(value(h, '#oura-return'), ''),
      elsewhere(h) {
        h.status = { ...CONNECTED };
        h.pending = null;
      },
      refusal: { status: 400, body: { error: 'invalid_callback' }, says: (h) => say(h, 'invalid') },
      // Used up on its first receipt, and saved before a last step that fails.
      after: [{ status: 404, body: { error: 'attempt_gone' } }, { status: 502, body: { error: 'journal_config' } }],
    },
    'sign in again': {
      open: page({ ...CONNECTED, attention_code: 'auth' }, { pending: PENDING }),
      press: (h) => paste(h),
      done: (h) => shownState(h) === 'on',
      kept: (h) => assert.strictEqual(value(h, '#oura-return'), CALLBACK),
      denied: (h) => assert.strictEqual(value(h, '#oura-return'), ''),
    },
    'cancel a sign-in': {
      open: page({ ...NOTHING, has_app: true }, { pending: PENDING }),
      press: (h) => button(h, CANCEL)?.click(),
      done: (h) => !waiting(h) && shownState(h) === 'ready_to_set_up',
      repeatable: true,
      refusal: { status: 503, body: { error: 'storage' }, says: (h) => say(h, 'load') },
    },
    disconnect: {
      open: page(CONNECTED),
      press(h) {
        button(h, DISCONNECT)?.click();
        if (button(h, CANCEL)) button(h, DISCONNECT).click();
      },
      done: (h) => shownState(h) === 'ready_to_set_up',
      undone: (h) => { h.status = { ...CONNECTED }; },
      // The tokens are gone by then.
      after: [{ status: 503, body: { error: 'storage' } }],
      refusal: { status: 403, body: { error: 'owner_required' }, says: (h) => say(h, 'failed') },
    },
  };
  await harness.lostReplies(test, CHANGES);
  const faulty = { elsewhere: (h) => { h.status = { ...h.status, attention_code: 'auth' }; }, current: (h) => shownState(h) === 'needs_attention' };
  await harness.throughLock(test, {
    'a connected account': { open: page(CONNECTED), ...faulty },
    'nothing connected yet': { open: page(NOTHING), elsewhere: (h) => { h.status = { ...CONNECTED }; }, current: (h) => shownState(h) === 'on' },
    'an app half typed': {
      open: page(NOTHING),
      leave: typeApp,
      there: (h) => value(h, '#oura-client') === 'client-1' && value(h, '#oura-secret') === 'secret-1',
    },
    'the address a sign-in came back to, half typed': {
      open: page({ ...NOTHING, has_app: true }, { pending: PENDING }),
      leave: (h) => h.type('#oura-return', CALLBACK),
      there: (h) => value(h, '#oura-return') === CALLBACK,
    },
    'the question before a disconnect': {
      open: page(CONNECTED),
      leave: (h) => button(h, DISCONNECT).click(),
      there: (h) => Boolean(button(h, CANCEL)),
      close: (h) => button(h, CANCEL)?.click(),
      ...faulty,
    },
  });

  await test('a lock while the page still reads what was there before a change: nothing is sent, what was typed stays, and it goes when pressed again', async () => {
    const change = CHANGES['start a sign-in'];
    for (const over of [false, true]) {
      const h = await change.open();
      h.readTakes = 5000;
      change.press(h);
      await h.advance(1000);
      h.lock();
      if (over) h.unlock();
      await h.advance(20000);
      assert.strictEqual(h.sent.length, 0);
      h.readTakes = 0;
      if (!over) h.unlock();
      await h.settle();
      assert.strictEqual(h.sent.length, 0);
      assert.ok(h.root.textContent.includes(h.unsettled('not_sent')), h.root.textContent);
      assert.deepStrictEqual(h.notices, []);
      change.kept(h);
      change.press(h);
      await h.settle();
      assert.strictEqual(h.questions.length, 0);
      assert.strictEqual(h.sent.length, 1);
      assert.ok(change.done(h), h.root.textContent);
      h.dispose();
    }
  });

  await test('a start the journal refuses keeps the app\'s id and secret, in the form they were typed in', async () => {
    for (const status of [NOTHING, CONNECTED]) {
      const h = await ouraPage(manifestDir, status);
      if (status === CONNECTED) button(h, 'journal.window.settings.button.label.change').click();
      await h.settle();
      h.mode = { refuse: true, status: 409, body: { error: 'busy' } };
      typeApp(h);
      button(h, CONNECT).click();
      await h.settle();
      assert.ok(h.root.textContent.includes(say(h, 'busy')));
      CHANGES['start a sign-in'].kept(h);
      h.mode = 'ok';
      button(h, CONNECT).click();
      await h.settle();
      assert.strictEqual(h.questions.length, 0);
      assert.ok(waiting(h));
      h.dispose();
    }
  });

  await test('an address of another sign-in says so, stays typed, and the attempt goes on', async () => {
    const h = await CHANGES['finish a sign-in'].open();
    paste(h, 'http://localhost:8765/callback?code=x&state=other');
    await h.settle();
    assert.strictEqual(h.alerts(), say(h, 'invalid'));
    assert.ok(value(h, '#oura-return').includes('state=other'));
    paste(h);
    await h.settle();
    assert.strictEqual(h.questions.length, 0);
    assert.strictEqual(shownState(h), 'on');
    h.dispose();
  });

  await test('a sign-in that ended without connecting is told with its reason, and nothing is asked next time', async () => {
    for (const [status, error, key] of [[400, 'authorization_declined', 'declined'], [502, 'token_exchange', 'failed']]) {
      const h = await CHANGES['finish a sign-in'].open();
      h.mode = { refuse: true, status, body: { error } };
      const { pending } = h;
      h.pending = null;
      paste(h);
      h.pending = null;
      await h.settle();
      assert.ok(pending && !waiting(h));
      assert.ok(h.root.textContent.includes(say(h, key)));
      h.mode = 'ok';
      button(h, CONNECT).click();
      await h.settle();
      assert.strictEqual(h.questions.length, 0);
      assert.ok(waiting(h));
      h.dispose();
    }
  });

  await test('signing in again that Oura refuses, or can\'t be reached for, says so also while it is connected, and nothing is asked next time', async () => {
    for (const attention of [null, 'auth']) {
      for (const error of ['sync_lock', 'http_post', 'http_read', 'http_utf8', 'http_response_too_large', 'authorization_exchange', 'authorization_response']) {
        const h = await ouraPage(manifestDir, { ...CONNECTED, attention_code: attention }, { pending: PENDING });
        h.mode = { refuse: true, status: 502, body: { error } };
        h.pending = null;
        paste(h);
        await h.settle();
        assert.ok(h.root.textContent.includes(say(h, 'failed')), error);
        assert.ok(!h.root.textContent.includes(h.unsettled('unconfirmed')), error);
        h.mode = 'ok';
        button(h, AGAIN).click();
        await h.settle();
        assert.strictEqual(h.questions.length, 0);
        assert.ok(waiting(h));
        h.dispose();
      }
    }
    // What fails while it saves can have saved.
    const h = await ouraPage(manifestDir, CONNECTED, { pending: PENDING });
    h.mode = { refuse: true, status: 502, body: { error: 'token_store' } };
    h.pending = null;
    paste(h);
    await h.settle();
    assert.ok(h.root.textContent.includes(h.unsettled('unconfirmed')));
    h.dispose();
  });

  await test('signing in again while still connected can\'t be read back: unconfirmed, and its attempt is left alone', async () => {
    const h = await ouraPage(manifestDir, CONNECTED, { pending: PENDING });
    h.mode = 'commit-no-answer';
    paste(h);
    await h.advance(8000);
    assert.ok(h.root.textContent.includes(h.unsettled('unconfirmed')));
    assert.deepStrictEqual(routes(h), ['POST /sign-in/att-0']);
    h.dispose();
  });

  const host = {
    version: 2,
    types: ['auth.prepare', 'auth.authorize', 'auth.cancel'],
    async send(msg) {
      if (msg.type === 'auth.prepare') return { type: 'auth.prepared', id: msg.id, outcome: 'ready', session_id: 's', mode: 'loopback', redirect_uri: 'http://localhost:8765/callback' };
      if (msg.type === 'auth.authorize') return { type: 'auth.result', id: msg.id, outcome: 'callback', callback_url: CALLBACK };
      return { type: 'auth.cancelled', id: msg.id };
    },
  };
  for (const mode of ['ok', 'commit-500', 'commit-lost-body', 'commit-no-answer']) {
    await test(`a sign-in in the app, both replies ${mode}: connected, each sent once, and the attempt isn't deleted`, async () => {
      const h = await ouraPage(manifestDir, { ...NOTHING, has_app: true }, { journalHost: host });
      h.mode = mode;
      button(h, CONNECT).click();
      await h.advance(8000);
      assert.strictEqual(shownState(h), 'on');
      assert.strictEqual(h.root.querySelectorAll('.err').length, 0);
      assert.deepStrictEqual(routes(h), ['POST /sign-in', `POST /sign-in/att-1`]);
      h.dispose();
    });
  }

  await test('an account connected somewhere else isn\'t taken for this sign-in', async () => {
    for (const name of ['finish a sign-in', 'sign in again']) {
      const h = await CHANGES[name].open();
      h.status = { ...CONNECTED };
      h.pending = null;
      h.mode = 'never';
      CHANGES[name].press(h);
      await h.advance(8000);
      assert.ok(h.root.textContent.includes(h.unsettled('unconfirmed')), h.root.textContent);
      h.dispose();
    }
  });

  await test('a sign-in that ended while its answer was late is told with the reason', async () => {
    const h = await CHANGES['finish a sign-in'].open();
    h.mode = { refuse: true, hold: true, status: 400, body: { error: 'authorization_declined' } };
    paste(h);
    await h.advance(100000);
    assert.ok(h.root.textContent.includes(h.unsettled('unconfirmed')));
    h.pending = null;
    h.held.shift()();
    await h.settle();
    assert.ok(!waiting(h) && !h.root.textContent.includes(h.unsettled('unconfirmed')));
    assert.ok(h.root.textContent.includes(say(h, 'declined')));
    h.dispose();
  });

  await test('the address a sign-in in the app came back to stays with it while it is open, and can be sent from there', async () => {
    for (const [state, mode] of [['unconfirmed', 'never'], ['not_sent', 'unsent']]) {
      let h = null;
      h = await ouraPage(manifestDir, { ...NOTHING, has_app: true }, {
        journalHost: { ...host, send(msg) { if (msg.type === 'auth.authorize') h.mode = mode; return host.send(msg); } },
      });
      const kept = [];
      const { setItem } = h.win.sessionStorage;
      h.win.sessionStorage.setItem = (key, text) => { kept.push(text); setItem(key, text); };
      button(h, CONNECT).click();
      await h.advance(8000);
      assert.ok(h.root.textContent.includes(h.unsettled(state)), h.root.textContent);
      assert.strictEqual(value(h, '#oura-return'), CALLBACK);
      assert.ok(!JSON.stringify([kept, h.notices, h.win.location.href]).includes('code=ok'));
      h.mode = 'ok';
      h.answers.push(true);
      button(h, FINISH).click();
      await h.settle();
      assert.strictEqual(shownState(h), 'on');
      assert.strictEqual(h.questions.length, state === 'not_sent' ? 0 : 1);
      h.dispose();
    }
  });

  await harness.addressAfterLock(test, {
    async inApp(mode) {
      let h = null;
      h = await ouraPage(manifestDir, { ...NOTHING, has_app: true }, {
        journalHost: { ...host, send(msg) { if (msg.type === 'auth.authorize') h.mode = mode; return host.send(msg); } },
      });
      button(h, CONNECT).click();
      await h.advance(8000);
      return h;
    },
    finish: CHANGES['finish a sign-in'],
    secret: 'code=ok',
  });

  // The app gets ready, and brings the address back, each when the case says so.
  const inSteps = async () => {
    const step = () => {
      let go = null;
      const wait = new Promise((resolve) => { go = resolve; });
      return { wait, go };
    };
    const steps = { 'auth.prepare': step(), 'auth.authorize': step() };
    const h = await ouraPage(manifestDir, { ...NOTHING, has_app: true }, {
      journalHost: { ...host, async send(msg) { if (steps[msg.type]) await steps[msg.type].wait; return host.send(msg); } },
    });
    const kept = [];
    const { setItem } = h.win.sessionStorage;
    h.win.sessionStorage.setItem = (key, text) => { kept.push(text); setItem(key, text); };
    h.getReady = async () => { steps['auth.prepare'].go(); await h.settle(); };
    h.comeBack = async () => { steps['auth.authorize'].go(); await h.settle(); };
    h.starts = () => h.sent.filter((call) => call.url === OURA + '/sign-in').length;
    h.finishes = () => h.sent.filter((call) => call.method === 'POST' && call.body.callback_url !== undefined).map((call) => call.body.callback_url);
    h.nowhere = () => assert.ok(!JSON.stringify([kept, h.notices, h.win.location.href, h.root.textContent,
      h.root.querySelectorAll('input').map((input) => input.value)]).includes('code=ok'));
    button(h, CONNECT).click();
    await h.settle();
    return h;
  };
  const relock = async (h) => {
    h.lock();
    await h.settle();
    h.unlock();
    await h.settle();
  };
  const LOCKS = {
    'a lock that stays': async (h, next) => { h.lock(); await h.settle(); await next(); h.unlock(); await h.settle(); },
    'a lock that is over': async (h, next) => { await relock(h); await next(); },
  };
  for (const [lock, during] of Object.entries(LOCKS)) {
    await test(`a sign-in in the app isn't started after ${lock}, until the owner presses again`, async () => {
      const h = await inSteps();
      await during(h, async () => {
        await h.getReady();
        assert.strictEqual(h.sent.length, 0);
      });
      assert.strictEqual(h.sent.length, 0);
      assert.ok(h.root.textContent.includes(h.unsettled('not_sent')), h.root.textContent);
      button(h, CONNECT).click();
      await h.settle();
      assert.strictEqual(h.starts(), 1);
      assert.strictEqual(h.sent.length, 1);
      h.dispose();
    });

    await test(`the address a sign-in in the app came back to goes after ${lock} only when the owner presses, and once`, async () => {
      const h = await inSteps();
      await h.getReady();
      await during(h, async () => {
        await h.comeBack();
        assert.strictEqual(h.sent.length, 1);
        h.nowhere();
      });
      await relock(h);
      assert.strictEqual(h.sent.length, 1);
      assert.ok(h.root.textContent.includes(h.unsettled('not_sent')), h.root.textContent);
      h.nowhere();
      button(h, FINISH).click();
      await h.settle();
      assert.deepStrictEqual(h.finishes(), [CALLBACK]);
      assert.strictEqual(shownState(h), 'on');
      h.nowhere();
      h.dispose();
    });
  }

  await test('a sign-in the app couldn\'t do isn\'t freed after a lock: it is there to go on with, or to cancel', async () => {
    let fail = null;
    const h = await ouraPage(manifestDir, { ...NOTHING, has_app: true }, {
      journalHost: {
        ...host,
        send: (msg) => (msg.type === 'auth.authorize'
          ? new Promise((resolve) => { fail = () => resolve({ type: 'auth.result', id: msg.id, outcome: 'failed' }); }) : host.send(msg)),
      },
    });
    button(h, CONNECT).click();
    await h.settle();
    await relock(h);
    fail();
    await h.settle();
    assert.strictEqual(h.sent.length, 1);
    assert.ok(button(h, FINISH) && button(h, CANCEL));
    h.dispose();
  });

  await test('at a lock an address that couldn\'t be sent is held for the next press, and one that was sent is dropped', async () => {
    for (const [mode, next] of [['unsent', CALLBACK], ['never', '']]) {
      const h = await inSteps();
      await h.getReady();
      h.mode = mode;
      await h.comeBack();
      await h.advance(8000);
      assert.strictEqual(value(h, '#oura-return'), CALLBACK);
      h.mode = 'ok';
      await relock(h);
      assert.strictEqual(value(h, '#oura-return'), '');
      h.answers.push(true);
      button(h, FINISH).click();
      await h.settle();
      assert.deepStrictEqual(h.finishes(), [CALLBACK, next]);
      h.dispose();
    }
  });

  await test('an address that is held goes with its sign-in: sent, replaced, cancelled or left', async () => {
    const held = async () => {
      const h = await inSteps();
      await h.getReady();
      await relock(h);
      await h.comeBack();
      assert.ok(button(h, FINISH));
      return h;
    };
    // Whatever the next press sends, it isn't that address.
    const none = async (h) => {
      const before = h.finishes().length;
      h.mode = 'ok';
      h.answers.push(true);
      button(h, FINISH).click();
      await h.settle();
      assert.ok(!h.finishes().slice(before).includes(CALLBACK));
      h.dispose();
    };
    const sent = await held();
    sent.mode = 'never';
    button(sent, FINISH).click();
    await sent.advance(8000);
    assert.deepStrictEqual(sent.finishes(), [CALLBACK]);
    sent.nowhere();
    await none(sent);

    const locked = await held();
    locked.mode = 'slow';
    button(locked, FINISH).click();
    await locked.settle();
    await relock(locked);
    assert.deepStrictEqual(locked.finishes(), [CALLBACK]);
    await none(locked);

    const other = CALLBACK.replace('code=ok', 'code=other');
    const replaced = await held();
    paste(replaced, other);
    await replaced.settle();
    assert.deepStrictEqual(replaced.finishes(), [other]);
    replaced.dispose();

    const cancelled = await held();
    button(cancelled, CANCEL).click();
    await cancelled.settle();
    cancelled.win.solstoneJournalHost = null;
    button(cancelled, CONNECT).click();
    await cancelled.settle();
    await none(cancelled);

    const left = await held();
    left.dispose();
    left.mount();
    await left.settle();
    left.nowhere();
    await none(left);
  });

  await test('that address is gone with its sign-in', async () => {
    const h = await CHANGES['finish a sign-in'].open();
    h.mode = 'never';
    paste(h);
    await h.advance(8000);
    h.mode = 'ok';
    button(h, CANCEL).click();
    await h.settle();
    button(h, CONNECT).click();
    await h.settle();
    assert.strictEqual(value(h, '#oura-return'), '');
    h.dispose();
  });

  const CHANGE = 'journal.window.settings.button.label.change';
  const told = (h) => h.notices.map((one) => [one.title, one.message]);
  await test('a disconnect that ends after the owner went on leaves what is open, and a notice tells it', async () => {
    const STORAGE = { refuse: true, hold: true, status: 503, body: { error: 'storage' } };
    const REFUSED = { refuse: true, hold: true, status: 403, body: { error: 'owner_required' } };
    const words = (h, mode) => (mode === 'slow' ? h.t('journal.window.sources.catalog.sync.status.disconnected')
      : mode === REFUSED ? say(h, 'failed') : h.unsettled('unconfirmed'));
    for (const mode of ['slow', STORAGE, REFUSED]) {
      const on = async (then) => {
        const h = await ouraPage(manifestDir, CONNECTED);
        h.mode = mode;
        CHANGES.disconnect.press(h);
        await h.settle();
        button(h, CANCEL).click();
        await h.settle();
        assert.ok(button(h, CHANGE));
        then(h);
        await h.settle();
        const form = h.root.querySelector('#oura-client');
        h.held.shift()();
        await h.settle();
        return { h, form };
      };
      const typed = await on((h) => { button(h, CHANGE).click(); });
      assert.ok(typed.form && typed.h.root.querySelector('#oura-client') === typed.form, 'the same form, also with nothing typed');
      assert.deepStrictEqual(told(typed.h), [[words(typed.h, mode), 'Oura']]);
      typed.h.dispose();
      const asking = await on((h) => { button(h, DISCONNECT).click(); });
      assert.ok(button(asking.h, CANCEL));
      assert.deepStrictEqual(told(asking.h), [[words(asking.h, mode), 'Oura']]);
      asking.h.dispose();
      const { h } = await on(() => {});
      assert.strictEqual(shownState(h), mode === 'slow' ? 'ready_to_set_up' : 'on');
      assert.deepStrictEqual(told(h), mode === 'slow' ? [] : [[words(h, mode), 'Oura']]);
      h.dispose();
    }
  });

  await test('a sign-in or a cancel that ends after the owner went on leaves the form that is open', async () => {
    const gone = { refuse: true, hold: true, status: 404, body: { error: 'attempt_gone' } };
    const refused = { refuse: true, hold: true, status: 403, body: { error: 'owner_required' } };
    for (const [first, mode, words] of [[FINISH, gone, 'expired'], [FINISH, 'hold'], [CANCEL, gone], [CANCEL, refused, 'failed']]) {
      const h = await ouraPage(manifestDir, CONNECTED, { pending: PENDING });
      h.mode = mode;
      if (first === FINISH) h.type('#oura-return', CALLBACK);
      button(h, first).click();
      await h.settle();
      h.mode = 'ok';
      if (first === CANCEL) paste(h); else button(h, CANCEL).click();
      await h.settle();
      button(h, CHANGE).click();
      await h.settle();
      typeApp(h);
      h.held.shift()();
      await h.settle();
      CHANGES['start a sign-in'].kept(h);
      assert.deepStrictEqual(told(h), words ? [[say(h, words), 'Oura']] : []);
      h.dispose();
    }
    // The first form there is stays the same one, with the place in it.
    const h = await ouraPage(manifestDir, NOTHING, { pending: PENDING });
    h.mode = gone;
    h.type('#oura-return', CALLBACK);
    button(h, FINISH).click();
    await h.settle();
    h.mode = 'ok';
    button(h, CANCEL).click();
    await h.settle();
    typeApp(h);
    const form = h.root.querySelector('#oura-client');
    h.held.shift()();
    await h.settle();
    assert.ok(form && h.root.querySelector('#oura-client') === form);
    assert.deepStrictEqual(told(h), [[say(h, 'expired'), 'Oura']]);
    h.dispose();
  });

  await test('a change refused after the page was left is told in the page\'s own words, with its source', async () => {
    for (const [name, status, code, key] of [['finish a sign-in', 502, 'http_post', 'failed'], ['finish a sign-in', 502, 'sync_lock', 'failed'],
      ['finish a sign-in', 404, 'attempt_gone', 'expired'], ['start a sign-in', 409, 'busy', 'busy'], ['disconnect', 403, 'owner_required', 'failed']]) {
      const h = await CHANGES[name].open();
      h.mode = { refuse: true, hold: true, status, body: { error: code } };
      CHANGES[name].press(h);
      await h.settle();
      h.dispose();
      h.held.shift()();
      await h.settle();
      assert.deepStrictEqual(h.notices.map((one) => one.title), [`${say(h, key)} · Oura`], `${name}, ${code}`);
    }
  });

  await test('a change that ended because its page was given up draws and tells nothing', async () => {
    const h = await ouraPage(manifestDir, CONNECTED);
    h.win.SolWrites.settle = async () => ({ state: 'dropped' });
    CHANGES.disconnect.press(h);
    await h.settle();
    assert.strictEqual(shownState(h), 'on');
    assert.strictEqual(h.alerts(), '');
    assert.deepStrictEqual(told(h), []);
    h.dispose();
  });

  await test('a failure whose own read was overtaken by a cancel is told all the same', async () => {
    const h = await ouraPage(manifestDir, CONNECTED);
    h.mode = { refuse: true, status: 403, body: { error: 'owner_required' } };
    h.readTakes = 3000;
    CHANGES.disconnect.press(h);
    await h.settle();
    button(h, CANCEL).click();
    await h.advance(8000);
    assert.strictEqual(shownState(h), 'on');
    assert.deepStrictEqual(told(h), [[say(h, 'failed'), 'Oura']]);
    h.dispose();
  });

  await test('a late answer leaves another screen alone, and tells a refusal there in a notice', async () => {
    for (const [mode, notices] of [['slow', ['journal.window.sources.catalog.sync.status.disconnected']], [{ refuse: true, hold: true, status: 403, body: { error: 'owner_required' } }, ['failed']]]) {
      const h = await ouraPage(manifestDir, CONNECTED);
      h.mode = mode;
      CHANGES.disconnect.press(h);
      await h.advance(100000);
      button(h, 'journal.window.settings.button.label.change').click();
      await h.settle();
      typeApp(h);
      h.held.shift()();
      await h.settle();
      CHANGES['start a sign-in'].kept(h);
      assert.deepStrictEqual(told(h), notices.map((key) => [key === 'failed' ? say(h, key) : h.t(key), 'Oura']));
      h.dispose();
    }
  });

  await test('a change that was made after all is shown on a page that no longer tells the doubt', async () => {
    const h = await ouraPage(manifestDir, CONNECTED);
    h.mode = 'slow';
    CHANGES.disconnect.press(h);
    await h.advance(100000);
    h.status = { ...h.status, attention_code: 'oura_reauth' };
    h.setHidden(true);
    h.setHidden(false);
    await h.settle();
    assert.ok(!h.root.textContent.includes(h.unsettled('unconfirmed')));
    h.held.shift()();
    await h.settle();
    assert.strictEqual(shownState(h), 'ready_to_set_up');
    h.dispose();
  });

  await test('an app being typed stays when an earlier change turns out to be made', async () => {
    const h = await ouraPage(manifestDir, CONNECTED);
    h.mode = 'late';
    CHANGES.disconnect.press(h);
    await h.advance(8000);
    button(h, 'journal.window.settings.button.label.change').click();
    await h.settle();
    typeApp(h);
    await h.late.shift()();
    h.setHidden(true);
    h.setHidden(false);
    await h.settle();
    CHANGES['start a sign-in'].kept(h);
    h.dispose();
  });

  await test('an address typed while another is out stays when its sign-in is drawn again, and isn\'t shown for the next', async () => {
    const h = await CHANGES['finish a sign-in'].open();
    h.mode = 'never';
    paste(h);
    h.type('#oura-return', CALLBACK + '&again');
    await h.advance(8000);
    assert.ok(h.root.textContent.includes(h.unsettled('unconfirmed')));
    assert.strictEqual(value(h, '#oura-return'), CALLBACK + '&again');
    h.pending = { ...PENDING, attemptId: 'att-other' };
    h.setHidden(true);
    h.setHidden(false);
    await h.settle();
    assert.strictEqual(value(h, '#oura-return'), '');
    h.dispose();
  });

  await test('a sign-in the owner ends in the app frees its attempt', async () => {
    const h = await ouraPage(manifestDir, { ...NOTHING, has_app: true }, {
      journalHost: { ...host, send: (msg) => (msg.type === 'auth.authorize' ? Promise.resolve({ type: 'auth.result', id: msg.id, outcome: 'cancelled' }) : host.send(msg)) },
    });
    button(h, CONNECT).click();
    await h.settle();
    assert.deepStrictEqual(routes(h), ['POST /sign-in', 'DELETE /sign-in/att-1']);
    assert.strictEqual(shownState(h), 'ready_to_set_up');
    h.dispose();
  });

  await test('a sign-in goes on for as long as the journal has it, through reads that miss, and is told as expired when it is gone', async () => {
    const h = await ouraPage(manifestDir, { ...NOTHING, has_app: true });
    button(h, CONNECT).click();
    await h.settle();
    h.readFails = true;
    await h.advance(400000);
    assert.ok(waiting(h));
    assert.ok(!h.root.textContent.includes(say(h, 'expired')));
    h.readFails = false;
    h.type('#oura-return', 'http://localhost:8765/cal');
    await h.advance(60000);
    assert.strictEqual(value(h, '#oura-return'), 'http://localhost:8765/cal');
    assert.deepStrictEqual(routes(h), ['POST /sign-in']);
    h.setHidden(true);
    const before = h.reads().length;
    await h.advance(60000);
    assert.strictEqual(h.reads().length, before);
    h.pending = null;
    h.setHidden(false);
    await h.settle();
    assert.ok(!waiting(h));
    assert.ok(h.root.textContent.includes(say(h, 'expired')));
    assert.deepStrictEqual(routes(h), ['POST /sign-in']);
    h.dispose();
  });

  await test('a read without an answer leaves the page, and one on return shows what changed', async () => {
    const h = await ouraPage(manifestDir, CONNECTED);
    h.readFails = true;
    h.setHidden(true);
    h.setHidden(false);
    await h.advance(30000);
    assert.strictEqual(shownState(h), 'on');
    h.readFails = false;
    h.status = { ...CONNECTED, attention_code: 'auth' };
    const before = h.reads().length;
    h.setHidden(true);
    h.setHidden(false);
    await h.settle();
    assert.strictEqual(h.reads().length, before + 1);
    assert.strictEqual(shownState(h), 'needs_attention');
    h.dispose();
  });

  await test('a read from before a disconnect isn\'t kept either: with no answer later it is still off', async () => {
    const h = await ouraPage(manifestDir, CONNECTED);
    h.readTakes = 9000;
    h.setHidden(true);
    h.setHidden(false);
    await h.settle();
    h.readTakes = 0;
    CHANGES.disconnect.press(h);
    await h.advance(10000);
    h.readFails = true;
    button(h, 'journal.window.settings.button.label.change').click();
    await h.advance(30000);
    button(h, CANCEL).click();
    await h.advance(30000);
    assert.strictEqual(shownState(h), 'ready_to_set_up');
    h.dispose();
  });

  await test('an app half typed stays through a return', async () => {
    const h = await ouraPage(manifestDir, NOTHING);
    typeApp(h);
    h.status = { ...NOTHING, has_app: true };
    h.setHidden(true);
    h.setHidden(false);
    await h.settle();
    CHANGES['start a sign-in'].kept(h);
    h.dispose();
  });

  await test('a first load that failed and was tried again counts as loaded', async () => {
    const h = makeHarness(manifestDir, () => ({ body: CONNECTED }));
    h.readFails = 500;
    await h.settle();
    assert.strictEqual(h.win.SolViews.current().state, 'error');
    h.readFails = false;
    button(h, 'journal.window.sources.selective.action.try.again').click();
    await h.settle();
    assert.strictEqual(h.win.SolViews.current().state, 'content');
    h.dispose();
  });

  return cases;
};
