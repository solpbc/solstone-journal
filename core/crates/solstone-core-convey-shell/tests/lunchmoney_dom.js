// SPDX-License-Identifier: AGPL-3.0-only
// Copyright (c) 2026 sol pbc

'use strict';

const assert = require('assert');
const harness = require('./source_detail_harness.js');

module.exports = async function lunchMoneyCases(dir) {
  const calls = [];
  const budgets = [];
  const preview = { id: 123, name: 'Budget', accounts: { cash: '', 'manual.7': 'First', 'synced.7': 'Second' } };
  const h = harness(dir, (url, method, body) => {
    assert.strictEqual(url, '/app/settings/api/lunchmoney');
    if (method === 'GET') return { body: { budgets } };
    calls.push(body);
    if (body.action === 'preview') return { body: preview };
    if (body.action === 'estimate') return { body: { segments: 1, thoughts: 2, paused: true } };
    if (body.action === 'connect') {
      budgets.push({ ...preview, connected: true, accounts: { 'manual.7': 'First' } });
      return {};
    }
    return { status: 409, body: { reason_code: 'busy' } };
  }, 'lunchmoney', 'lunchmoney.js');
  const next = async () => {
    h.root.querySelector('.pri').click();
    await h.settle();
    assert.ok(!h.root.textContent.includes('synthetic-secret'));
  };
  await h.settle();
  const devLink = h.root.querySelector('a[href="https://my.lunchmoney.app/developers"]');
  assert.ok(devLink, 'developers page link is rendered');
  const form = h.root.querySelector('form');
  assert.ok(form, 'token setup is wrapped in a form');
  const tokenInput = h.root.querySelector('input[type="password"]');
  const toggleBtn = h.root.querySelector('[data-pw-toggle]');
  assert.ok(toggleBtn, 'token input has a show/hide toggle');
  toggleBtn.click();
  assert.strictEqual(tokenInput.getAttribute('type'), 'text');
  assert.strictEqual(toggleBtn.getAttribute('aria-pressed'), 'true');
  toggleBtn.click();
  assert.strictEqual(tokenInput.getAttribute('type'), 'password');
  assert.strictEqual(toggleBtn.getAttribute('aria-pressed'), 'false');

  tokenInput.value = 'synthetic-secret';
  form.dispatchEvent({ type: 'submit', preventDefault() {} });
  await h.settle();
  assert.ok(!h.root.textContent.includes('synthetic-secret'));
  assert.strictEqual(h.root.querySelectorAll('input[type="checkbox"]').length, 3);
  await next();
  assert.strictEqual(h.root.querySelectorAll('[role="alert"]').length, 1);
  // Repeating a validation failure replaces the prior error instead of stacking alerts.
  await next();
  assert.strictEqual(h.root.querySelectorAll('[role="alert"]').length, 1);
  assert.strictEqual(calls.length, 1);
  h.root.querySelector('input[value="manual.7"]').checked = true;
  await next();
  assert.deepStrictEqual(calls.at(-1), { action: 'estimate', selected: ['manual.7'], id: 123, token: 'synthetic-secret' });
  assert.ok(h.root.querySelector('.ss-est-band'));
  assert.ok(h.root.textContent.includes(h.t('journal.window.import.bulk.paused')));
  assert.ok(!h.root.textContent.includes('Second'));
  await next();
  assert.deepStrictEqual(calls.at(-1), { ...calls[1], action: 'connect' });
  await next();
  assert.deepStrictEqual(calls.at(-1), { action: 'sync', id: 123 });
  assert.ok(h.root.querySelector('[role="alert"]'));
  h.dispose();
  return 1;
};
