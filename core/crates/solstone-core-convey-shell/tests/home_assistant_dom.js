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
  return 1;
};
