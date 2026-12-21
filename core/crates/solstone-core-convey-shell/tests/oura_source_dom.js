// SPDX-License-Identifier: AGPL-3.0-only
// Copyright (c) 2026 sol pbc

'use strict';

const assert = require('assert');

let cases = 0;
async function test(name, fn) {
  try {
    await fn();
    cases += 1;
  } catch (err) {
    console.error('FAIL [oura_source]:', name);
    throw err;
  }
}

function makeHarness(dir, handler) {
  return require('./source_detail_harness.js')(dir, handler, 'oura', 'oura_source.js');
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
    assert.strictEqual(h.root.querySelector('.ss-btn.pri'), null, 'membership lapse does not misdirect to re-sign-in as primary');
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
    assert.strictEqual(h.root.querySelector('.ss-notice.err'), null);
    assert.notStrictEqual(h.root.querySelector('.ss-act-row'), null, 'connected Oura actions sit inside .ss-act-row');

    const discBtn = h.root.querySelectorAll('button').find(
      (b) => b.textContent === h.t('journal.window.sources.selective.action.disconnect'),
    );
    discBtn.click();
    await h.settle();
    assert.notStrictEqual(h.root.querySelector('.ss-act-row'), null, 'disconnect confirmation actions sit inside .ss-act-row');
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
    assert.notStrictEqual(h.root.querySelector('#oura-return'), null, 'resumes paste input');

    // Failed cancel surfaces alert without wiping paste input.
    const cancelBtn = h.root.querySelectorAll('button').find(
      (b) => b.textContent === h.t('journal.window.sources.selective.action.cancel'),
    );
    cancelBtn.click();
    await h.settle();
    assert.notStrictEqual(h.root.querySelector('#oura-return'), null, 'failed cancel keeps paste screen open');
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
    assert.notStrictEqual(h.root.querySelector('#oura-return'), null, 'paste fallback mounted');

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

  return cases;
};
