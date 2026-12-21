// SPDX-License-Identifier: AGPL-3.0-only
// Copyright (c) 2026 sol pbc

'use strict';

const assert = require('assert');
const harness = require('./source_detail_harness.js');

module.exports = async function homeAssistantCases(dir) {
  const calls = [];
  const accounts = [];
  const h = harness(dir, (url, method, body) => {
    assert.strictEqual(url, '/app/settings/api/home-assistant');
    if (method === 'GET') return { body: { accounts } };
    calls.push(body);
    if (body.action === 'sync') return { status: 409, body: { reason_code: 'busy' } };
    if (body.action === 'start') return { body: {
      url: 'http://localhost:8123/auth/authorize', attempt: 'one', redirect: 'http://127.0.0.1:8124/callback',
    } };
    if (body.action === 'progress') return { body: {
      state: 'choose', devices: 1, suggested: 'first',
      people: [{ key: 'first', name: 'A', tracked: true }],
    } };
    if (body.action === 'confirm') {
      accounts.push({ address: 'http://localhost:8123', connected: true, recent: [], id: 'home' });
      return { body: { id: 'home' } };
    }
    return {};
  }, 'home-assistant', 'home_assistant.js');
  const click = async (selector) => {
    h.root.querySelector(selector).click();
    await h.settle();
  };
  const begin = async () => {
    const input = h.root.querySelector('input[type="url"]');
    input.value = 'http://localhost:8123';
    input.dispatchEvent({ type: 'input' });
    h.root.querySelector('input[type="checkbox"]').checked = true;
    await click('.pri');
    assert.strictEqual(h.root.querySelector('select').value, 'first');
    assert.strictEqual(calls.find(c => c.action === 'start').trusted, true);
  };
  await h.settle();
  await begin();
  h.root.querySelectorAll('button').at(-1).click();
  await h.settle();
  assert.strictEqual(calls.at(-1).action, 'cancel');
  await begin();
  h.root.querySelector('select').value = '';
  await click('.pri');
  assert.strictEqual(calls.at(-1).action, 'confirm');
  assert.strictEqual(calls.at(-1).person, null);
  await click('.pri');
  assert.strictEqual(calls.at(-1).action, 'sync');
  assert.strictEqual(calls.at(-1).id, 'home');
  assert.ok(h.root.querySelector('[role="alert"]'));
  h.dispose();

  // 2. Partial setup survives dispose() (no cancel sent), resumes choose/wait from pending_setup with setting_up pill,
  // and failed explicit cancel keeps the choose panel open with an error alert.
  const calls2 = [];
  let failCancel = true;
  let pendingSetup = {
    attempt: 'att-resume',
    state: 'choose',
    devices: 2,
    suggested: 'first',
    existing_id: 'home-1',
    people: [{ key: 'first', name: 'Alex', tracked: true }],
  };
  const h2 = harness(dir, (url, method, body) => {
    assert.strictEqual(url, '/app/settings/api/home-assistant');
    if (method === 'GET') {
      return {
        body: {
          accounts: [{ id: 'home-1', address: 'http://ha.local:8123', connected: true, recent: [] }],
          ...(pendingSetup ? { pending_setup: pendingSetup } : {}),
        },
      };
    }
    calls2.push(body);
    if (body.action === 'cancel') {
      if (failCancel) return { status: 503, body: { reason_code: 'storage' } };
      pendingSetup = null;
      return { body: {} };
    }
    return { body: {} };
  }, 'home-assistant', 'home_assistant.js');
  await h2.settle();
  assert.strictEqual(h2.root.querySelector('.ss-pill').getAttribute('data-state'), 'setting_up', 'resumed choose shows setting_up pill');
  assert.strictEqual(h2.root.querySelector('select').value, 'first');

  // Dispose must NOT send cancel.
  h2.dispose();
  assert.strictEqual(calls2.filter(c => c.action === 'cancel').length, 0, 'dispose does not cancel pending HA setup');

  // Remount resumes again; failed explicit cancel keeps panel and renders alert; retry cancel succeeds cleanly.
  const h3 = harness(dir, (url, method, body) => {
    if (method === 'GET') {
      return {
        body: {
          accounts: [{ id: 'home-1', address: 'http://ha.local:8123', connected: true, recent: [] }],
          ...(pendingSetup ? { pending_setup: pendingSetup } : {}),
        },
      };
    }
    calls2.push(body);
    if (body.action === 'cancel') {
      if (failCancel) return { status: 503, body: { reason_code: 'storage' } };
      pendingSetup = null;
      return { body: {} };
    }
    return { body: {} };
  }, 'home-assistant', 'home_assistant.js');
  await h3.settle();
  const cancelBtn3 = h3.root.querySelectorAll('button').at(-1);
  cancelBtn3.click();
  await h3.settle();
  assert.notStrictEqual(h3.root.querySelector('select'), null, 'failed cancel keeps choose screen open');
  assert.notStrictEqual(h3.root.querySelector('[role="alert"]'), null, 'failed cancel renders alert');
  failCancel = false;
  h3.root.querySelectorAll('button').at(-1).click();
  await h3.settle();
  assert.strictEqual(h3.root.querySelector('select'), null, 'successful cancel clears choose screen');
  h3.dispose();

  // 3. Navigating away (dispose) during a non-resumable native-broker HTTPS wait sends cancel so the server slot is freed.
  const calls4 = [];
  const h4 = harness(dir, (url, method, body) => {
    assert.strictEqual(url, '/app/settings/api/home-assistant');
    if (method === 'GET') return { body: { accounts: [] } };
    calls4.push(body);
    if (body.action === 'start') {
      return {
        body: {
          url: 'https://ha.example/auth/authorize',
          attempt: 'att-native-1',
          expectedState: 'st-native',
          redirect: body.redirect,
        },
      };
    }
    return { body: {} };
  }, 'home-assistant', 'home_assistant.js');
  h4.win.solstoneOAuthBroker = {
    supportsNativeBroker: () => true,
    run: async ({ start, signal }) => {
      await start({ redirectUri: 'solstone://oauth/callback' });
      return new Promise((resolve) => {
        if (signal.aborted) { resolve({ ok: false, outcome: 'cancelled' }); return; }
        signal.addEventListener('abort', () => resolve({ ok: false, outcome: 'cancelled' }), { once: true });
      });
    },
  };
  await h4.settle();
  const httpsInput = h4.root.querySelector('input[type="url"]');
  httpsInput.value = 'https://ha.example';
  httpsInput.dispatchEvent({ type: 'input' });
  h4.root.querySelector('.pri').click();
  await h4.settle();
  assert.strictEqual(calls4.filter(c => c.action === 'start').length, 1);
  assert.strictEqual(calls4.filter(c => c.action === 'cancel').length, 0);
  h4.dispose();
  await h4.settle();
  assert.deepStrictEqual(
    calls4.filter(c => c.action === 'cancel'),
    [{ action: 'cancel', attempt: 'att-native-1' }],
    'dispose cancels non-resumable native-broker HTTPS wait',
  );

  return 3;
};
