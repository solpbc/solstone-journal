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
  } catch (error) {
    error.message = `lunchmoney_dom: ${name}: ${error.message}`;
    throw error;
  }
}

// What the page asks by itself in the next `ms`.
async function asked(h, ms) {
  const before = h.calls.length;
  await h.advance(ms);
  return h.calls.length - before;
}
const ESTIMATE_MS = 400;
const SYNC_MS = 1500;

const ITEMS = [
  { key: 'manual.7', name: 'First', kind: 'manual', active: true },
  { key: 'synced.7', name: 'Cedar', kind: 'synced', active: true },
];
const NAMES = Object.fromEntries(ITEMS.map((item) => [item.key, item.name]));
const ESTIMATE = { segments: 4, days: 3, thoughts: 5, transactions: 12, oldest_date: '2025-01-01', newest_date: '2026-12-20', approximate: false, unknown: false, paused: false };
const BUDGET = {
  id: 123, name: 'Budget', accounts: { 'manual.7': 'First' }, connected: true, paused: false, checked: 1700000000,
  error: null, backfill_incomplete: false, syncing: false, progress: null,
};
const SETUP = { attempt: 'att-0', id: 123, name: 'Budget', account_items: ITEMS, expected_id: null, selected: [], state: 'idle', job_id: 0 };

// A journal that keeps its budgets and one setup.
async function budgetPage(dir, { budgets = [], setup = null } = {}) {
  const h = harness(dir, (url, method, body) => {
    const status = () => ({ body: { budgets: h.budgets, ...(h.setup ? { pending_setup: h.setup } : {}) } });
    if (method === 'GET') return status();
    const change = (values) => {
      h.budgets = h.budgets.map((one) => (one.id === body.id ? { ...one, ...values } : one));
      return status();
    };
    if (body.action === 'preview') {
      if (body.token === 'bad') return { status: 400, body: { reason_code: 'token' } };
      h.setup = { ...SETUP, attempt: `att-${h.sent.length}`, expected_id: body.expected_id || null };
      return { body: { attempt: h.setup.attempt, id: 123, name: 'Budget', account_items: ITEMS } };
    }
    if (body.action === 'pause' || body.action === 'resume') return change({ paused: body.action === 'pause', syncing: false });
    if (body.action === 'disconnect') return change({ connected: false, accounts: {}, syncing: false });
    if (body.action === 'sync') return change({ syncing: true });
    if (!h.setup || h.setup.attempt !== body.attempt) {
      return body.action === 'estimate_status' ? { body: { state: 'expired' } } : { status: 410, body: { reason_code: 'expired' } };
    }
    if (body.action === 'estimate_status') return h.estimateSays || { body: h.setup };
    if (body.action === 'estimate_start') {
      h.jobs = (h.jobs || 0) + 1;
      h.setup = { ...h.setup, state: 'running', job_id: h.jobs, selected: body.selected };
      return { body: { state: 'running', attempt: h.setup.attempt, job_id: h.setup.job_id } };
    }
    if (body.action === 'estimate_cancel') h.setup = { ...h.setup, state: 'cancelled', job_id: h.setup.job_id + 1 };
    if (body.action === 'setup_cancel') h.setup = null;
    if (body.action === 'connect') {
      const connected = { ...BUDGET, accounts: Object.fromEntries(body.selected.map((key) => [key, NAMES[key]])), checked: null, syncing: true, ...h.first };
      h.budgets = [...h.budgets.filter((one) => one.id !== 123), connected];
      h.setup = null;
      return status();
    }
    return { body: { state: 'cancelled' } };
  }, 'lunchmoney', 'lunchmoney.js', { polls: ['estimate_status'] });
  h.budgets = budgets;
  h.setup = setup;
  await h.settle();
  return h;
}

module.exports = async function lunchMoneyCases(dir) {
  const calls = [];
  let budgets = [];
  let estimateJobSeq = 0;
  let estimateStep = 0;
  let estimateMode = 'exact'; // 'exact' | 'zero' | 'approx' | 'unknown' | 'failed' | 'expired'
  const preview = {
    attempt: 'attempt-tok-1',
    id: 123,
    name: 'Budget',
    accounts: { cash: '', 'manual.7': 'First', 'synced.7': 'Cedar Checking', 'synced.8': 'Cedar Savings' },
    account_items: [
      { key: 'synced.7', name: 'Cedar Checking', kind: 'synced', active: true },
      { key: 'manual.7', name: 'First', kind: 'manual', active: true },
      { key: 'cash', name: '', kind: 'cash', active: true },
      { key: 'synced.8', name: 'Cedar Savings', kind: 'synced', active: false },
    ],
  };

  const h = harness(dir, (url, method, body) => {
    assert.strictEqual(url, '/app/settings/api/lunchmoney');
    if (method === 'GET') return { body: { budgets: budgets.map(b => ({ ...b })) } };
    calls.push(body);
    if (body.action === 'preview') return { body: preview };
    if (body.action === 'estimate_start') {
      estimateStep = 0;
      estimateJobSeq += 1;
      return { body: { state: 'running', attempt: body.attempt, job_id: estimateJobSeq } };
    }
    if (body.action === 'estimate_cancel') {
      return { body: { state: 'cancelled', attempt: body.attempt } };
    }
    if (body.action === 'setup_cancel') {
      return { body: { state: 'cancelled' } };
    }
    if (body.action === 'estimate_status') {
      estimateStep += 1;
      if (estimateStep === 1) {
        return { body: { state: 'running', attempt: body.attempt, progress: { windows_done: 1, windows_total: 4, current_year: 2025, transactions: 1200 } } };
      }
      if (estimateMode === 'failed') return { body: { state: 'failed', attempt: body.attempt, reason_code: 'timeout' } };
      if (estimateMode === 'expired') return { body: { state: 'expired' } };
      if (estimateMode === 'zero') {
        return { body: { state: 'ready', attempt: body.attempt, estimate: { segments: 0, days: 0, thoughts: 0, transactions: 0, oldest_date: null, newest_date: null, approximate: false, unknown: false, paused: false } } };
      }
      if (estimateMode === 'approx') {
        return { body: { state: 'ready', attempt: body.attempt, estimate: { segments: 500, days: 200, thoughts: 550, transactions: 2500, oldest_date: '2021-01-15', newest_date: '2026-12-20', approximate: true, unknown: false, paused: false } } };
      }
      if (estimateMode === 'unknown') {
        return { body: { state: 'ready', attempt: body.attempt, estimate: { segments: null, days: null, thoughts: null, transactions: null, oldest_date: null, newest_date: null, approximate: true, unknown: true, paused: false } } };
      }
      return { body: { state: 'ready', attempt: body.attempt, estimate: { segments: 3, days: 2, thoughts: 4, transactions: 12, oldest_date: '2024-02-10', newest_date: '2026-12-20', approximate: false, unknown: false, paused: true } } };
    }
    if (body.action === 'connect') {
      budgets = [{
        id: 123,
        name: 'Budget',
        accounts: { 'manual.7': 'First' },
        connected: true,
        paused: false,
        checked: null,
        error: null,
        backfill_incomplete: true,
        syncing: true,
        progress: { phase: 'landing', transactions: 12, current_year: 2026, oldest_year: 2024 },
      }];
      return { body: { budgets: budgets.map(b => ({ ...b })) } };
    }
    if (body.action === 'sync') {
      return { status: 400, body: { reason_code: 'selection' } };
    }
    return { status: 409, body: { reason_code: 'busy' } };
  }, 'lunchmoney', 'lunchmoney.js');

  await h.settle();

  // 1. Setup form: developers link, show/hide toggle, submit token once on preview only.
  const devLink = h.root.querySelector('a[href="https://my.lunchmoney.app/developers"]');
  assert.ok(devLink, 'developers page link is rendered');
  const form = h.root.querySelector('form');
  assert.ok(form, 'token setup is wrapped in a form');
  const tokenInput = h.root.querySelector('input[type="password"]');
  const toggleBtn = h.root.querySelector('[data-pw-toggle]');
  assert.ok(toggleBtn, 'token input has a show/hide toggle');
  toggleBtn.click();
  assert.strictEqual(tokenInput.getAttribute('type'), 'text');
  toggleBtn.click();
  assert.strictEqual(tokenInput.getAttribute('type'), 'password');

  tokenInput.value = 'synthetic-secret';
  form.dispatchEvent({ type: 'submit', preventDefault() {} });
  await h.settle();
  assert.ok(!h.root.textContent.includes('synthetic-secret'), 'token never leaks into DOM');
  assert.strictEqual(h.root.querySelectorAll('input[type="checkbox"]').length, 4);
  const inactiveBadges = h.root.querySelectorAll('[data-account-inactive="true"]');
  assert.strictEqual(inactiveBadges.length, 1, 'inactive account renders badge while staying checkable');
  assert.ok(h.root.querySelector('input[value="synced.8"]'), 'inactive account stays selectable');

  // Validation failure replaces prior alert instead of stacking.
  h.root.querySelector('.pri').click();
  await h.settle();
  assert.strictEqual(h.root.querySelectorAll('[role="alert"]').length, 1);
  h.root.querySelector('.pri').click();
  await h.settle();
  assert.strictEqual(h.root.querySelectorAll('[role="alert"]').length, 1);

  // 2. Async estimate with progress + working cancel restoring checkboxes (and no token sent!).
  h.root.querySelector('input[value="manual.7"]').checked = true;
  h.root.querySelector('.pri').click();
  await h.settle();
  assert.deepStrictEqual(calls.at(-1), { action: 'estimate_start', attempt: 'attempt-tok-1', selected: ['manual.7'] });
  assert.ok(!JSON.stringify(calls.at(-1)).includes('synthetic-secret'));
  assert.strictEqual(await asked(h, ESTIMATE_MS), 1, 'estimate poll scheduled');
  assert.ok(h.root.querySelector('[data-lm-progress="true"]').textContent.includes('2025'));

  // Cancel mid-flight stays enabled, calls estimate_cancel, stops polling, and restores checkboxes!
  const cancelEstBtn = h.root.querySelector('[data-lm-cancel-estimate="true"]');
  assert.ok(cancelEstBtn && !cancelEstBtn.disabled, 'cancel button remains clickable during estimate');
  cancelEstBtn.click();
  await h.settle();
  assert.deepStrictEqual(calls.at(-1), { action: 'estimate_cancel', attempt: 'attempt-tok-1', job_id: 1 });
  assert.strictEqual(await asked(h, 5000), 0, 'estimate poll cleared on cancel');
  assert.strictEqual(h.root.querySelector('input[value="manual.7"]').checked, true, 'checkbox selection preserved');

  // 3. Complete 3-unit estimate band, date span, approximate, unknown, zero, and Back button.
  for (const mode of ['zero', 'approx', 'unknown', 'failed', 'exact']) {
    estimateMode = mode;
    h.root.querySelector('.pri').click();
    await h.settle();
    await h.advance(ESTIMATE_MS); // running progress
    await h.advance(ESTIMATE_MS); // terminal state
    if (mode === 'zero') {
      assert.ok(h.root.querySelector('.ss-est-zero'), 'zero-work line rendered');
      assert.ok(!h.root.querySelector('a[href="/app/health/"]'), 'zero review has no trap status link');
      assert.strictEqual(
        h.root.textContent.includes(h.t('journal.window.sources.lunchmoney.estimate.gloss.plain')),
        false,
        'zero review omits older-history pause gloss',
      );
      h.root.querySelector('[data-lm-back="true"]').click();
      await h.settle();
      assert.strictEqual(h.root.querySelector('input[value="manual.7"]').checked, true);
    } else if (mode === 'approx') {
      assert.strictEqual(h.root.querySelectorAll('.ss-est-unit').length, 3, '3-unit estimate band');
      assert.ok(!h.root.querySelector('a[href="/app/health/"]'), 'approx review has no trap status link');
      assert.ok(h.root.textContent.includes(h.t('journal.window.sources.lunchmoney.estimate.gloss.plain')), 'approx review renders plain-text pause gloss');
      assert.ok(h.root.querySelector('[data-lm-approx="true"]'), 'approximate qualifier rendered');
      assert.ok(h.root.querySelector('[data-lm-span="true"]'), 'date span rendered');
      h.root.querySelector('[data-lm-back="true"]').click();
      await h.settle();
    } else if (mode === 'unknown') {
      assert.ok(h.root.querySelector('.ss-est-zero'), 'unknown sample notice rendered');
      assert.ok(!h.root.querySelector('a[href="/app/health/"]'), 'unknown review has no trap status link');
      assert.ok(h.root.textContent.includes(h.t('journal.window.sources.lunchmoney.estimate.gloss.plain')), 'unknown review renders plain-text pause gloss');
      assert.ok(!h.root.querySelector('[data-lm-approx="true"]'), 'approx qualifier hidden when unknown');
      h.root.querySelector('[data-lm-back="true"]').click();
      await h.settle();
    } else if (mode === 'failed') {
      assert.ok(h.root.querySelector('[role="alert"]').textContent.includes(h.t('journal.window.sources.lunchmoney.error.timeout')));
    } else if (mode === 'exact') {
      assert.strictEqual(h.root.querySelectorAll('.ss-est-unit').length, 3, 'exact 3-unit estimate band');
      assert.ok(!h.root.querySelector('a[href="/app/health/"]'), 'exact review has no trap status link');
      assert.ok(h.root.textContent.includes(h.t('journal.window.sources.lunchmoney.estimate.gloss.plain')), 'exact review renders plain-text pause gloss');
      assert.ok(h.root.textContent.includes(h.t('journal.window.import.bulk.paused')));
      assert.ok(!h.root.textContent.includes('Cedar Savings'));
    }
  }

  // 4. Connect sends opaque attempt (never token!), enters syncing state, disables duplicate check, polls cleanly.
  h.root.querySelector('.pri').click();
  await h.settle();
  assert.deepStrictEqual(calls.at(-1), { action: 'connect', attempt: 'attempt-tok-1', selected: ['manual.7'] });
  assert.ok(h.root.querySelector('[data-lm-syncing="true"]'), 'syncing status rendered');
  assert.strictEqual(h.root.querySelector('[data-lm-check="123"]').disabled, true, 'check button disabled while syncing');
  assert.strictEqual(await asked(h, SYNC_MS), 1, 'sync poll scheduled');

  // Opening add/reconnect sub-view pauses sync polling so open forms are never wiped.
  h.root.querySelector('[data-lm-reconnect="123"]').click();
  await h.settle();
  assert.strictEqual(await asked(h, 5000), 0, 'sync poll paused on reconnect sub-view');
  assert.ok(h.root.querySelector('#lunchmoney-token'), 'reconnect form open');
  h.root.querySelector('#lunchmoney-token').value = 'synthetic-secret';
  h.root.querySelector('form').dispatchEvent({ type: 'submit', preventDefault() {} });
  await h.settle();
  assert.strictEqual(calls.at(-1).expected_id, 123, 'reconnect preview sends expected_id');

  // Return to list when syncing stopped with incomplete backfill: shows honest incomplete notice, not silent green.
  budgets[0].syncing = false;
  budgets[0].progress = null;
  budgets[0].backfill_incomplete = true;
  h.root.querySelectorAll('button').find(b => b.textContent === h.t('journal.window.sources.selective.action.cancel')).click();
  await h.settle();
  assert.ok(h.root.querySelector('[data-lm-incomplete="true"]'), 'incomplete backfill notice shown');
  assert.strictEqual(h.root.querySelector('[data-state="setting_up"]') !== null, true, 'setting_up state pill shown while backfill incomplete');

  // A manual check that is refused renders the reason.
  h.root.querySelector('[data-lm-check="123"]').click();
  await h.settle();
  assert.ok(h.root.querySelector('[role="alert"]').textContent.includes(h.t('journal.window.sources.lunchmoney.error.selection')));

  // 5. Disposing while estimating clears local poll timers WITHOUT sending setup_cancel so setup survives navigation.
  h.root.querySelector('[data-lm-add="true"]').click();
  await h.settle();
  h.root.querySelector('#lunchmoney-token').value = 'synthetic-secret';
  h.root.querySelector('form').dispatchEvent({ type: 'submit', preventDefault() {} });
  await h.settle();
  h.root.querySelector('input[value="manual.7"]').checked = true;
  h.root.querySelector('.pri').click();
  await h.settle();
  assert.strictEqual(await asked(h, ESTIMATE_MS), 1);
  const callsBeforeDispose = calls.length;
  h.dispose();
  assert.strictEqual(await asked(h, 5000), 0, 'dispose clears active pollers');
  assert.strictEqual(calls.length, callsBeforeDispose, 'dispose leaves pending setup intact on the server');

  // 6. Expired estimate_status surfaces expired error, returns to token setup, and retrying does not stack alerts.
  estimateMode = 'expired';
  let h2PreviewReject = false;
  const h2 = harness(dir, (url, method, body) => {
    if (method === 'GET') return { body: { budgets: [] } };
    if (body.action === 'preview') {
      if (h2PreviewReject) return { status: 400, body: { reason_code: 'token' } };
      return { body: preview };
    }
    if (body.action === 'estimate_start') return { body: { state: 'running', attempt: body.attempt } };
    if (body.action === 'estimate_status') return { body: { state: 'expired' } };
    return { body: {} };
  }, 'lunchmoney', 'lunchmoney.js');
  await h2.settle();
  h2.root.querySelector('#lunchmoney-token').value = 'synthetic-secret';
  h2.root.querySelector('form').dispatchEvent({ type: 'submit', preventDefault() {} });
  await h2.settle();
  h2.root.querySelector('input[value="manual.7"]').checked = true;
  h2.root.querySelector('.pri').click();
  await h2.settle();
  await h2.advance(ESTIMATE_MS);
  assert.ok(h2.root.querySelector('[role="alert"]').textContent.includes(h2.t('journal.window.sources.lunchmoney.error.expired')));
  assert.ok(h2.root.querySelector('#lunchmoney-token'), 'expired estimate returns to token form');
  // Retrying with a bad token replaces the expired alert rather than stacking two alerts.
  h2PreviewReject = true;
  h2.root.querySelector('#lunchmoney-token').value = 'bad';
  h2.root.querySelector('form').dispatchEvent({ type: 'submit', preventDefault() {} });
  await h2.settle();
  assert.strictEqual(h2.root.querySelectorAll('[role="alert"]').length, 1, 'retry clears expired alert cleanly');
  assert.ok(h2.root.querySelector('[role="alert"]').textContent.includes(h2.t('journal.window.sources.lunchmoney.error.token')));
  h2.dispose();

  // 7. Cancelling while preview is in flight prevents stale hijack AND keeps buttons on destination interactive.
  let resolveSlowPreview;
  let h3SyncCalled = false;
  const h3 = harness(dir, (url, method, body) => {
    if (method === 'GET') {
      return {
        body: {
          budgets: [{ id: 123, name: 'Budget', accounts: { cash: '' }, connected: true, paused: false, checked: 1700000000, error: null, backfill_incomplete: false, syncing: false }],
        },
      };
    }
    if (body.action === 'preview') {
      return new Promise(resolve => { resolveSlowPreview = () => resolve({ body: preview }); });
    }
    if (body.action === 'sync') {
      h3SyncCalled = true;
      return {
        body: {
          budgets: [{ id: 123, name: 'Budget', accounts: { cash: '' }, connected: true, paused: false, checked: 1700000000, error: null, backfill_incomplete: false, syncing: true }],
        },
      };
    }
    return { body: {} };
  }, 'lunchmoney', 'lunchmoney.js');
  await h3.settle();
  h3.root.querySelector('[data-lm-add="true"]').click();
  await h3.settle();
  h3.root.querySelector('#lunchmoney-token').value = 'synthetic-secret';
  h3.root.querySelector('form').dispatchEvent({ type: 'submit', preventDefault() {} });
  await h3.settle();
  // Cancel back to list while preview is still unresolved.
  h3.root.querySelectorAll('button').find(b => b.textContent === h3.t('journal.window.sources.selective.action.cancel')).click();
  await h3.settle();
  assert.ok(h3.root.querySelector('[data-lm-add="true"]'), 'returned to list view');
  // Controls on the destination view must work immediately even while the abandoned preview is still pending!
  h3.root.querySelector('[data-lm-check="123"]').click();
  await h3.settle();
  assert.strictEqual(h3SyncCalled, true, 'destination controls not stranded by cancelled preview');
  resolveSlowPreview();
  await h3.settle();
  assert.ok(h3.root.querySelector('[data-lm-add="true"]'), 'stale preview does not hijack back into account picker');
  assert.strictEqual(h3.root.querySelectorAll('input[type="checkbox"]').length, 0);
  h3.dispose();
  assert.strictEqual(await asked(h3, 5000), 0);

  // 8. Rapid cancel-and-restart estimate: stale in-flight estimate_status from Job #1 cannot abort or overwrite Job #2.
  let resolveStaleJob1Status;
  let h4Job = 0;
  const h4Calls = [];
  const h4 = harness(dir, (url, method, body) => {
    if (method === 'GET') return { body: { budgets: [] } };
    h4Calls.push(body);
    if (body.action === 'preview') return { body: preview };
    if (body.action === 'estimate_start') {
      h4Job += 1;
      return { body: { state: 'running', attempt: body.attempt, job_id: h4Job } };
    }
    if (body.action === 'estimate_cancel') return { body: { state: 'cancelled', attempt: body.attempt } };
    if (body.action === 'estimate_status') {
      if (h4Job === 1) {
        return new Promise(resolve => {
          resolveStaleJob1Status = () => resolve({
            body: { state: 'ready', attempt: body.attempt, job_id: 1, estimate: { segments: 999, days: 999, thoughts: 999, transactions: 999, oldest_date: null, newest_date: null, approximate: false, unknown: false, paused: false } },
          });
        });
      }
      return { body: { state: 'ready', attempt: body.attempt, job_id: 2, estimate: { segments: 5, days: 3, thoughts: 6, transactions: 10, oldest_date: '2025-01-01', newest_date: '2026-12-20', approximate: false, unknown: false, paused: false } } };
    }
    return { body: {} };
  }, 'lunchmoney', 'lunchmoney.js');
  await h4.settle();
  h4.root.querySelector('#lunchmoney-token').value = 'synthetic-secret';
  h4.root.querySelector('form').dispatchEvent({ type: 'submit', preventDefault() {} });
  await h4.settle();
  h4.root.querySelector('input[value="manual.7"]').checked = true;
  // Start Job #1 and kick off its poll (remains pending).
  h4.root.querySelector('.pri').click();
  await h4.settle();
  await h4.advance(ESTIMATE_MS);
  // Cancel Job #1 while its status poll is still in flight, then immediately start Job #2.
  h4.root.querySelector('[data-lm-cancel-estimate="true"]').click();
  await h4.settle();
  h4.root.querySelector('.pri').click();
  await h4.settle();
  // Resolve Job #1's stale status poll — must NOT render segments=999 or stop Job #2!
  resolveStaleJob1Status();
  await h4.settle();
  assert.ok(h4.root.querySelector('[data-lm-progress="true"]'), 'still estimating Job #2');
  assert.ok(!h4.root.textContent.includes('999'), 'stale Job #1 estimate ignored');
  // Now flush Job #2's poll and confirm Job #2's real estimate (5 segments) renders.
  await h4.advance(ESTIMATE_MS);
  assert.strictEqual(h4.root.querySelectorAll('.ss-est-unit').length, 3);
  assert.ok(h4.root.textContent.includes('5'));
  assert.ok(!h4.root.textContent.includes('999'));
  h4.dispose();

  // 9. In-flight sync poll GET resolving during manage('pause') cannot overwrite or drop the user mutation.
  let resolvePendingPollGet;
  let pollGetCount = 0;
  let pausedState = false;
  const h5 = harness(dir, (url, method, body) => {
    if (method === 'GET') {
      pollGetCount += 1;
      if (pollGetCount === 1) {
        return {
          body: {
            budgets: [{ id: 123, name: 'Budget', accounts: { cash: '' }, connected: true, paused: false, checked: null, error: null, backfill_incomplete: true, syncing: true }],
          },
        };
      }
      return new Promise(resolve => {
        resolvePendingPollGet = () => resolve({
          body: {
            budgets: [{ id: 123, name: 'Budget', accounts: { cash: '' }, connected: true, paused: false, checked: 1700000000, error: null, backfill_incomplete: false, syncing: false }],
          },
        });
      });
    }
    if (body.action === 'pause') {
      pausedState = true;
      return {
        body: {
          budgets: [{ id: 123, name: 'Budget', accounts: { cash: '' }, connected: true, paused: true, checked: null, error: null, backfill_incomplete: true, syncing: false }],
        },
      };
    }
    return { body: {} };
  }, 'lunchmoney', 'lunchmoney.js');
  await h5.settle();
  // Fire sync poll timer so its GET is in flight.
  await h5.advance(SYNC_MS);
  // Click Pause while poll GET is pending, then resolve stale GET first.
  const pauseBtn = h5.root.querySelectorAll('button').find(b => b.textContent === h5.t('journal.window.sources.photos.action.pause'));
  pauseBtn.click();
  resolvePendingPollGet();
  await h5.settle();
  assert.strictEqual(pausedState, true);
  assert.strictEqual(h5.root.querySelector('[data-state="paused"]') !== null, true, 'pause mutation wins over stale sync poll GET');
  h5.dispose();

  // 10. Resuming pending_setup across estimating -> review, plus explicit Cancel error handling.
  const resumeItems = [
    { key: 'manual.7', name: 'Checking', kind: 'manual', active: true },
    { key: 'cash', name: '', kind: 'cash', active: true },
  ];
  let resumePending = {
    attempt: 'att-lm-res',
    id: 123,
    name: 'Household',
    account_items: resumeItems,
    expected_id: null,
    selected: ['manual.7'],
    state: 'running',
    job_id: 2,
    progress: { current_year: 2025, transactions: 40 },
  };
  let failSetupCancel = true;
  const h6 = harness(dir, (url, method, body) => {
    if (method === 'GET') {
      return { body: { budgets: [], ...(resumePending ? { pending_setup: resumePending } : {}) } };
    }
    if (body.action === 'estimate_status') {
      resumePending = {
        ...resumePending,
        state: 'ready',
        estimate: { segments: 4, days: 3, thoughts: 5, transactions: 12, oldest_date: '2025-01-01', newest_date: '2026-12-20', approximate: false, unknown: false, paused: false },
      };
      return { body: { state: 'ready', attempt: body.attempt, job_id: 2, estimate: resumePending.estimate } };
    }
    if (body.action === 'setup_cancel') {
      if (failSetupCancel) return { status: 503, body: { reason_code: 'storage' } };
      resumePending = null;
      return { body: { state: 'cancelled' } };
    }
    return { body: {} };
  }, 'lunchmoney', 'lunchmoney.js');
  await h6.settle();
  assert.strictEqual(h6.root.querySelector('.ss-pill').getAttribute('data-state'), 'setting_up', 'resumed estimating shows setting_up');
  assert.ok(h6.root.querySelector('[data-lm-progress="true"]'), 'resumed estimating shows progress line');
  assert.strictEqual(await asked(h6, ESTIMATE_MS), 1, 'resumed estimating schedules poll');
  assert.strictEqual(h6.root.querySelector('.ss-pill').getAttribute('data-state'), 'setting_up', 'review shows setting_up pill');
  assert.strictEqual(h6.root.querySelectorAll('.ss-est-unit').length, 3, 'resumed estimate transitions to 3-unit review');

  // Explicit cancel failing with 503 keeps review screen open and shows alert; retry succeeds and returns to list.
  h6.root.querySelectorAll('button').find(b => b.textContent === h6.t('journal.window.sources.selective.action.cancel')).click();
  await h6.settle();
  assert.strictEqual(h6.root.querySelectorAll('.ss-est-unit').length, 3, 'failed setup_cancel preserves review screen');
  assert.ok(h6.root.querySelector('[role="alert"]'), 'failed setup_cancel renders error alert');
  failSetupCancel = false;
  h6.root.querySelectorAll('button').find(b => b.textContent === h6.t('journal.window.sources.selective.action.cancel')).click();
  await h6.settle();
  assert.ok(h6.root.querySelector('#lunchmoney-token'), 'successful setup_cancel clears pending setup and returns to token setup');
  h6.dispose();

  cases += 3;

  const button = (h, key) => h.root.querySelectorAll('button').find((one) => one.textContent === h.t(key));
  const press = (key) => (h) => button(h, key)?.click();
  const primary = (h) => h.root.querySelector('.pri')?.click();
  const say = (h, key) => h.t('journal.window.sources.lunchmoney.' + key);
  const CANCEL = 'journal.window.sources.selective.action.cancel';
  const DISCONNECT = 'journal.window.sources.selective.action.disconnect';
  const PAUSE = 'journal.window.sources.photos.action.pause';
  const RESUME = 'journal.window.sources.photos.action.resume';
  const shownState = (h) => h.root.querySelector('.ss-pill').getAttribute('data-state');
  const token = (h) => h.root.querySelector('#lunchmoney-token');
  const box = (h, key) => h.root.querySelector(`input[value="${key}"]`);
  const estimating = (h) => Boolean(h.root.querySelector('[data-lm-progress="true"]'));
  const reviewing = (h) => h.root.querySelectorAll('.ss-est-unit').length === 3;
  const actions = (h) => h.sent.map((call) => call.body.action);
  const page = (journal) => () => budgetPage(dir, journal);
  const ready = { ...SETUP, state: 'ready', job_id: 1, estimate: ESTIMATE, selected: ['synced.7'] };
  const tick = (h, key) => {
    if (!box(h, key)) return;
    box(h, key).checked = true;
    box(h, key).fire({ type: 'change' });
  };
  // A reply without the journal's own body is no reply.
  const EMPTY = { status: 200, body: {} };

  const CHANGES = {
    'look up a budget': {
      open: page({}),
      press(h) {
        if (!token(h)) return;
        h.type('#lunchmoney-token', 'tok-1');
        primary(h);
      },
      done: (h) => Boolean(box(h, 'synced.7')),
      kept: (h) => assert.strictEqual(token(h).value, 'tok-1'),
      elsewhere: (h) => { h.setup = { ...SETUP, attempt: 'att-other' }; },
      refusal: { status: 400, body: { reason_code: 'token' }, says: (h) => say(h, 'error.token') },
      after: [EMPTY],
    },
    estimate: {
      open: page({ setup: SETUP }),
      press(h) {
        if (!box(h, 'synced.7')) return;
        tick(h, 'synced.7');
        primary(h);
      },
      done: (h) => estimating(h),
      kept: (h) => assert.strictEqual(box(h, 'synced.7').checked, true),
      refusal: { status: 400, body: { reason_code: 'selection' }, says: (h) => say(h, 'error.selection') },
      after: [EMPTY],
    },
    connect: {
      open: page({ setup: ready }),
      press: (h) => reviewing(h) && primary(h),
      done: (h) => Boolean(h.root.querySelector('[data-lm-syncing="true"]')) && h.root.textContent.includes('Cedar'),
      kept: (h) => assert.ok(reviewing(h)),
      elsewhere: (h) => { h.budgets = [{ ...BUDGET, accounts: { 'synced.7': 'Cedar' } }]; },
      refusal: { status: 400, body: { reason_code: 'token' }, says: (h) => say(h, 'error.token') },
      // The setup is over once it is connected, and the check begins after that.
      after: [EMPTY, { status: 410, body: { reason_code: 'expired' } }, { status: 503, body: { reason_code: 'storage' } }],
    },
    'connect again with other accounts': {
      open: page({ budgets: [BUDGET], setup: { ...ready, expected_id: 123 } }),
      press: (h) => reviewing(h) && primary(h),
      done: (h) => Boolean(h.root.querySelector('[data-lm-syncing="true"]')) && h.root.textContent.includes('Cedar'),
      kept: (h) => assert.ok(reviewing(h)),
      elsewhere: (h) => { h.budgets = [{ ...BUDGET, accounts: { 'synced.7': 'Cedar' } }]; },
    },
    'connect again with the same accounts': {
      open: page({ budgets: [{ ...BUDGET, accounts: { 'synced.7': 'Cedar' } }], setup: { ...ready, expected_id: 123 } }),
      press: (h) => reviewing(h) && primary(h),
      done: (h) => Boolean(h.root.querySelector('[data-lm-syncing="true"]')) && h.budgets[0].checked === null,
      kept: (h) => assert.ok(reviewing(h)),
      elsewhere: (h) => { h.budgets = [{ ...h.budgets[0], checked: null }]; },
    },
    'connect again over a token that failed, checked by the time it is read': {
      async open() {
        const h = await budgetPage(dir, { budgets: [{ ...BUDGET, accounts: { 'synced.7': 'Cedar' }, error: 'token' }], setup: { ...ready, expected_id: 123 } });
        h.first = { checked: BUDGET.checked + 60, syncing: false };
        return h;
      },
      press: (h) => reviewing(h) && primary(h),
      done: (h) => shownState(h) === 'on',
      kept: (h) => assert.ok(reviewing(h)),
      elsewhere: (h) => { h.budgets = [{ ...h.budgets[0], error: null }]; },
    },
    'cancel a setup': {
      open: page({ setup: SETUP }),
      press: press(CANCEL),
      done: (h) => Boolean(token(h)),
      repeatable: true,
      after: [{ status: 410, body: { reason_code: 'expired' } }],
      refusal: { status: 503, body: { reason_code: 'storage' }, says: (h) => say(h, 'error.failed') },
    },
    'check now': {
      open: page({ budgets: [BUDGET] }),
      press: (h) => h.root.querySelector('[data-lm-check="123"]').click(),
      done: (h) => Boolean(h.root.querySelector('[data-lm-syncing="true"]')) && h.root.querySelector('[data-lm-check="123"]').disabled,
      after: [EMPTY, { status: 409, body: { reason_code: 'busy' } }, { status: 503, body: { reason_code: 'storage' } }],
      elsewhere: (h) => { h.budgets = [{ ...h.budgets[0], checked: BUDGET.checked + 3600 }]; },
      anew: true,
      joins: true,
      refusal: { status: 400, body: { reason_code: 'selection' }, says: (h) => say(h, 'error.selection') },
    },
    pause: {
      open: page({ budgets: [BUDGET] }),
      press: press(PAUSE),
      done: (h) => Boolean(button(h, RESUME)) && shownState(h) === 'paused',
      repeatable: true,
      refusal: { status: 400, body: { reason_code: 'selection' }, says: (h) => say(h, 'error.selection') },
      after: [EMPTY, { status: 503, body: { reason_code: 'storage' } }],
    },
    resume: {
      open: page({ budgets: [{ ...BUDGET, paused: true }] }),
      press: press(RESUME),
      done: (h) => Boolean(button(h, PAUSE)) && shownState(h) === 'on',
      repeatable: true,
    },
    disconnect: {
      open: page({ budgets: [BUDGET] }),
      press(h) {
        h.root.querySelector('[data-lm-disconnect="123"]')?.click();
        press(DISCONNECT)(h);
      },
      done: (h) => shownState(h) === 'ready_to_set_up' && !h.root.querySelector('[data-lm-check="123"]'),
      undone: (h) => { h.budgets = [BUDGET]; },
      refusal: { status: 400, body: { reason_code: 'selection' }, says: (h) => say(h, 'error.selection') },
      after: [EMPTY, { status: 503, body: { reason_code: 'storage' } }],
    },
  };
  await harness.lostReplies(test, CHANGES);
  const renamed = { elsewhere: (h) => { h.budgets = [{ ...BUDGET, name: 'Renamed' }]; }, current: (h) => h.root.textContent.includes('Renamed') };
  await harness.throughLock(test, {
    'a connected budget': { open: page({ budgets: [BUDGET] }), ...renamed },
    'nothing connected yet': { open: page({}), elsewhere: (h) => { h.budgets = [BUDGET]; }, current: (h) => shownState(h) === 'on' },
    'a token half typed': {
      open: page({}),
      leave: (h) => h.type('#lunchmoney-token', 'tok-half'),
      there: (h) => token(h)?.value === 'tok-half',
    },
    'accounts picked': {
      open: page({ setup: SETUP }),
      leave: (h) => tick(h, 'synced.7'),
      there: (h) => box(h, 'synced.7')?.checked === true,
    },
    'the question before a disconnect': {
      open: page({ budgets: [BUDGET] }),
      leave: press(DISCONNECT),
      there: (h) => Boolean(button(h, CANCEL)) && !button(h, PAUSE),
      close: press(CANCEL),
      ...renamed,
    },
  });

  await test('a lock while the page still reads what was there before a change: nothing is sent, what was typed stays, and it goes when pressed again', async () => {
    const change = CHANGES['look up a budget'];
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

  await test('a connect the journal calls expired goes back to the token, also when the budget was connected already', async () => {
    for (const budgets of [[], [{ ...BUDGET, accounts: { 'synced.7': 'Cedar' }, error: 'token' }]]) {
      const h = await budgetPage(dir, { budgets, setup: { ...ready, expected_id: budgets.length ? 123 : null } });
      h.mode = { refuse: true, status: 410, body: { reason_code: 'expired' } };
      primary(h);
      h.setup = null;
      await h.settle();
      assert.ok(token(h));
      assert.strictEqual(h.alerts(), say(h, 'error.expired'));
      h.mode = 'ok';
      CHANGES['look up a budget'].press(h);
      await h.settle();
      assert.strictEqual(h.questions.length, 0);
      assert.strictEqual(h.sent.at(-1).body.expected_id, budgets.length ? 123 : undefined);
      h.dispose();
    }
  });

  await test('a connect or a token that is refused gives the reason where it was pressed, and asks nothing next time', async () => {
    for (const [name, code] of [['connect', 'token'], ['look up a budget', 'token'], ['look up a budget', 'timeout']]) {
      const h = await CHANGES[name].open();
      h.mode = { refuse: true, status: code === 'timeout' ? 504 : 400, body: { reason_code: code } };
      CHANGES[name].press(h);
      await h.settle();
      assert.strictEqual(h.alerts(), say(h, 'error.' + code));
      CHANGES[name].kept(h);
      h.mode = 'ok';
      CHANGES[name].press(h);
      await h.settle();
      assert.strictEqual(h.questions.length, 0);
      assert.ok(CHANGES[name].done(h));
      h.dispose();
    }
  });

  await test('an estimate goes on through reads that miss, rests while hidden, asks once on return, and ends on a reason', async () => {
    const h = await budgetPage(dir, { setup: { ...SETUP, state: 'running', job_id: 1, selected: ['synced.7'] } });
    for (const fails of [true, 503, 500]) {
      h.readFails = fails;
      await h.advance(20000);
      assert.ok(estimating(h));
      assert.strictEqual(h.alerts(), '');
    }
    h.readFails = false;
    await h.advance(1000);
    h.setHidden(true);
    assert.strictEqual(await asked(h, 20000), 0);
    const before = h.calls.length;
    h.setHidden(false);
    await h.settle();
    assert.strictEqual(h.calls.length, before + 1);
    h.setup = { ...h.setup, state: 'failed', reason_code: 'limited' };
    await h.advance(ESTIMATE_MS);
    assert.strictEqual(h.alerts(), say(h, 'error.limited'));
    assert.strictEqual(box(h, 'synced.7').checked, true);
    assert.strictEqual(await asked(h, 5000), 0);
    h.dispose();
  });

  await test('a busy answer from the journal\'s own door doesn\'t end an estimate, and a reason of its own does', async () => {
    for (const [status, code, ends] of [[503, 'service_busy', null], [503, 'storage', 'failed'], [410, 'expired', 'expired']]) {
      const h = await budgetPage(dir, { setup: { ...SETUP, state: 'running', job_id: 1, selected: ['synced.7'] } });
      h.estimateSays = { status, body: { reason_code: code } };
      await h.advance(ESTIMATE_MS);
      assert.strictEqual(estimating(h), !ends);
      assert.strictEqual(h.alerts(), ends ? say(h, 'error.' + ends) : '');
      h.estimateSays = null;
      h.setup = { ...h.setup, state: 'ready', estimate: ESTIMATE };
      await h.advance(ESTIMATE_MS);
      assert.strictEqual(reviewing(h), !ends);
      h.dispose();
    }
  });

  const OTHER = { ...BUDGET, id: 456, name: 'Other' };
  const told = (h) => h.notices.map((one) => [one.title, one.message]);
  const STATUS = (h, key) => h.t('journal.window.sources.catalog.sync.status.' + key);
  await test('a late reply doesn\'t bring back what has changed since, unless it is the last there is', async () => {
    for (const misses of [false, true]) {
      const h = await budgetPage(dir, { budgets: [BUDGET, OTHER] });
      h.mode = 'hold';
      h.readFails = true;
      press(PAUSE)(h);
      await h.advance(70000);
      assert.strictEqual(h.alerts(), h.unsettled('unconfirmed'));
      h.readFails = misses;
      if (!misses) {
        // Resumed, and the other one changed, in another window.
        h.budgets = [BUDGET, { ...OTHER, name: 'Renamed' }];
        h.setHidden(true);
        h.setHidden(false);
        await h.settle();
        assert.ok(h.root.textContent.includes('Renamed'));
      }
      h.held.shift()();
      await h.settle();
      assert.strictEqual(h.root.textContent.includes('Renamed'), !misses);
      assert.strictEqual(Boolean(button(h, RESUME)), misses);
      h.dispose();
    }
  });

  await test('a check that is refused is told also when another budget shows the same words, and once when it is its own', async () => {
    const h = await budgetPage(dir, { budgets: [BUDGET, { ...OTHER, error: 'unavailable' }] });
    h.mode = { refuse: true, status: 409, body: { reason_code: 'busy' } };
    CHANGES['check now'].press(h);
    await h.settle();
    assert.strictEqual(h.alerts(), [say(h, 'error.failed'), say(h, 'error.failed')].join('\n'));
    h.budgets = [BUDGET, { ...OTHER, error: 'unavailable', name: 'Renamed' }];
    h.setHidden(true);
    h.setHidden(false);
    await h.settle();
    assert.ok(h.root.textContent.includes('Renamed'));
    assert.strictEqual(h.alerts(), [say(h, 'error.failed'), say(h, 'error.failed')].join('\n'));
    h.root.querySelector('[data-lm-check="456"]').click();
    await h.settle();
    assert.strictEqual(h.alerts(), say(h, 'error.failed'));
    h.budgets = [{ ...BUDGET, name: 'New' }, h.budgets[1]];
    h.setHidden(true);
    h.setHidden(false);
    await h.settle();
    assert.ok(h.root.textContent.includes('New'));
    assert.strictEqual(h.alerts(), say(h, 'error.failed'), 'nor twice when the list is drawn again');
    h.dispose();
  });

  await test('a disconnect that ends after the owner went on leaves what is open, and a notice tells it with its budget', async () => {
    const REFUSED = { refuse: true, hold: true, status: 400, body: { reason_code: 'selection' } };
    for (const mode of ['slow', REFUSED]) {
      const words = (h) => (mode === 'slow' ? STATUS(h, 'disconnected') : say(h, 'error.selection'));
      const on = async (then) => {
        const h = await budgetPage(dir, { budgets: [BUDGET, OTHER] });
        h.mode = mode;
        CHANGES.disconnect.press(h);
        await h.settle();
        press(CANCEL)(h);
        await h.settle();
        then(h);
        h.held.shift()();
        await h.settle();
        return h;
      };
      let h = await on((page) => page.root.querySelector('[data-lm-disconnect="456"]').click());
      assert.ok(h.root.textContent.includes(say(h, 'remove')));
      assert.deepStrictEqual(told(h), [[words(h), 'Budget']]);
      h.dispose();
      h = await on((page) => {
        page.root.querySelector('[data-lm-add="true"]').click();
        page.type('#lunchmoney-token', 'tok-half');
      });
      assert.strictEqual(token(h).value, 'tok-half');
      assert.deepStrictEqual(told(h), [[words(h), 'Budget']]);
      h.dispose();
      h = await on(() => {});
      assert.strictEqual(Boolean(h.root.querySelector('[data-lm-check="123"]')), mode !== 'slow');
      assert.deepStrictEqual(told(h), mode === 'slow' ? [] : [[words(h), 'Budget']]);
      assert.strictEqual(h.alerts(), '');
      h.dispose();
    }
  });

  await test('a setup the owner cancelled before it was there is freed and never shown, unless the same token was pressed again', async () => {
    for (const mode of ['slow', 'hold']) {
      for (const again of [false, true]) {
        const h = await budgetPage(dir, { budgets: [OTHER] });
        h.mode = mode;
        for (let i = 0; i < (again ? 2 : 1); i += 1) {
          h.root.querySelector('[data-lm-add="true"]').click();
          h.type('#lunchmoney-token', 'tok-1');
          primary(h);
          await h.settle();
          if (i || !again) continue;
          press(CANCEL)(h);
          await h.settle();
          assert.ok(h.root.querySelector('[data-lm-check="456"]'), 'back on the list');
        }
        if (!again) {
          press(CANCEL)(h);
          await h.settle();
          assert.ok(h.root.querySelector('[data-lm-check="456"]'), 'back on the list');
          h.root.querySelector('[data-lm-disconnect="456"]').click();
        }
        h.mode = 'ok';
        h.held.shift()();
        await h.settle();
        assert.deepStrictEqual(actions(h), again ? ['preview'] : ['preview', 'setup_cancel']);
        assert.strictEqual(Boolean(h.setup), again);
        assert.ok(again ? box(h, 'synced.7') : h.root.textContent.includes(say(h, 'remove')));
        if (!again) {
          h.setup = { ...SETUP, attempt: 'att-other' };
          press(CANCEL)(h);
          await h.settle();
          assert.ok(box(h, 'synced.7'), 'one from another window is shown');
        }
        h.dispose();
      }
    }
  });

  await test('a setup the owner cancelled is freed when it is there, also when the token pressed since is refused', async () => {
    for (const both of [false, true]) {
      const h = await budgetPage(dir, { budgets: [OTHER] });
      h.mode = 'slow';
      for (const typed of ['tok-1', 'bad']) {
        if (typed === 'bad') press(CANCEL)(h);
        await h.settle();
        h.root.querySelector('[data-lm-add="true"]').click();
        h.type('#lunchmoney-token', typed);
        primary(h);
        await h.settle();
      }
      if (both) press(CANCEL)(h);
      await h.settle();
      h.mode = 'ok';
      h.held.shift()();
      await h.settle();
      assert.deepStrictEqual(actions(h), ['preview', 'setup_cancel', 'preview']);
      assert.strictEqual(h.setup, null);
      assert.strictEqual(h.alerts(), both ? '' : say(h, 'error.token'));
      if (!both) press(CANCEL)(h);
      await h.settle();
      assert.ok(h.root.querySelector('[data-lm-check="456"]'), 'the list, and not the cancelled one');
      h.dispose();
    }
  });

  await test('one estimate read that never answers doesn\'t end the wait for it', async () => {
    const h = await budgetPage(dir, { setup: { ...SETUP, state: 'running', job_id: 1, selected: ['synced.7'] } });
    await h.advance(1000);
    h.readTakes = 1e9;
    await h.advance(500);
    h.readTakes = 0;
    h.setup = { ...h.setup, state: 'ready', estimate: ESTIMATE };
    await h.advance(60000);
    assert.ok(reviewing(h));
    h.dispose();
  });

  await test('a return while a change is on its way is made good when the change ends', async () => {
    const h = await budgetPage(dir, { budgets: [BUDGET, { ...BUDGET, id: 456, name: 'Other' }] });
    h.mode = { refuse: true, hold: true, ...harness.UNSENT };
    press(PAUSE)(h);
    await h.settle();
    h.budgets = [BUDGET, { ...BUDGET, id: 456, name: 'Renamed' }];
    h.setHidden(true);
    h.setHidden(false);
    await h.settle();
    h.held.shift()();
    await h.settle();
    assert.ok(h.root.textContent.includes('Renamed'));
    // How it ended is still said.
    assert.notStrictEqual(h.alerts(), '');
    h.dispose();
  });

  await test('a late answer leaves a form alone, and tells it there in a notice, with its budget', async () => {
    for (const [mode, notices] of [['slow', ['paused']], [{ refuse: true, hold: true, status: 400, body: { reason_code: 'selection' } }, ['error.selection']]]) {
      const h = await budgetPage(dir, { budgets: [BUDGET] });
      h.mode = mode;
      press(PAUSE)(h);
      await h.advance(100000);
      h.root.querySelector('[data-lm-add="true"]').click();
      h.type('#lunchmoney-token', 'tok-half');
      h.held.shift()();
      await h.settle();
      assert.strictEqual(token(h).value, 'tok-half');
      assert.deepStrictEqual(told(h), notices.map((key) => [key === 'paused' ? STATUS(h, key) : say(h, key), 'Budget']));
      h.dispose();
    }
  });

  await test('a change that was made after all is shown in a list that no longer tells the doubt', async () => {
    const h = await budgetPage(dir, { budgets: [BUDGET, { ...BUDGET, id: 456, name: 'Other' }] });
    h.mode = 'slow';
    press(PAUSE)(h);
    await h.advance(100000);
    h.mode = 'ok';
    h.root.querySelector('[data-lm-check="456"]').click();
    await h.settle();
    assert.strictEqual(h.alerts(), '');
    assert.ok(!button(h, RESUME));
    h.held.shift()();
    await h.settle();
    assert.ok(button(h, RESUME));
    h.dispose();
  });

  await test('a late reason stays said while the list goes on, and leaves the doubt about another change', async () => {
    const h = await budgetPage(dir, { budgets: [BUDGET] });
    h.mode = { refuse: true, hold: true, status: 400, body: { reason_code: 'selection' } };
    press(PAUSE)(h);
    await h.advance(100000);
    h.held.shift()();
    await h.settle();
    assert.strictEqual(h.alerts(), say(h, 'error.selection'));
    h.budgets = [{ ...BUDGET, name: 'Renamed' }];
    h.setHidden(true);
    h.setHidden(false);
    await h.settle();
    assert.ok(h.root.textContent.includes('Renamed'));
    assert.strictEqual(h.alerts(), say(h, 'error.selection'));
    press(PAUSE)(h);
    await h.advance(100000);
    h.mode = 'never';
    h.root.querySelector('[data-lm-check="123"]').click();
    await h.advance(8000);
    h.held.shift()();
    await h.settle();
    assert.strictEqual(h.alerts(), h.unsettled('unconfirmed'));
    assert.deepStrictEqual(h.notices.map((one) => one.title), [say(h, 'error.selection')]);
    h.dispose();
  });

  await test('a setup that was over before its cancel is gone, also when the read after it misses', async () => {
    const h = await budgetPage(dir, { setup: SETUP });
    h.mode = { refuse: true, status: 410, body: { reason_code: 'expired' } };
    h.readFails = 500;
    press(CANCEL)(h);
    await h.settle();
    assert.ok(token(h));
    h.dispose();
  });

  await test('an estimate cancelled before its start was answered is stopped, and one asked for again is the same one', async () => {
    for (const again of [false, true]) {
      const h = await CHANGES.estimate.open();
      h.mode = 'hold';
      CHANGES.estimate.press(h);
      await h.settle();
      h.root.querySelector('[data-lm-cancel-estimate="true"]').click();
      h.mode = 'ok';
      if (again) CHANGES.estimate.press(h);
      h.held.shift()();
      await h.settle();
      assert.deepStrictEqual(actions(h), again ? ['estimate_start'] : ['estimate_start', 'estimate_cancel']);
      if (!again) assert.strictEqual(h.sent[1].body.job_id, 1);
      assert.strictEqual(h.questions.length, 0);
      h.setup = { ...h.setup, state: 'ready', estimate: ESTIMATE };
      await h.advance(ESTIMATE_MS);
      assert.strictEqual(reviewing(h), again);
      h.dispose();
    }
  });

  await test('an estimate after a cancelled one is found when its reply is lost, also on a page opened since', async () => {
    const h = await budgetPage(dir, { setup: { ...SETUP, state: 'cancelled', job_id: 2 } });
    h.jobs = 1;
    h.mode = 'commit-no-answer';
    CHANGES.estimate.press(h);
    await h.advance(3000);
    assert.ok(estimating(h));
    h.mode = 'never';
    h.root.querySelector('[data-lm-cancel-estimate="true"]').click();
    await h.advance(8000);
    assert.strictEqual(h.alerts(), '');
    h.mode = 'ok';
    CHANGES.estimate.press(h);
    await h.settle();
    assert.deepStrictEqual(actions(h), ['estimate_start', 'estimate_cancel', 'estimate_start']);
    assert.strictEqual(h.questions.length, 0);
    h.dispose();
  });

  await test('reads slower than the poll are drawn, and never pile up', async () => {
    for (const journal of [{ setup: { ...SETUP, state: 'running', job_id: 1, selected: ['synced.7'] } }, { budgets: [{ ...BUDGET, syncing: true }] }]) {
      const h = await budgetPage(dir, journal);
      h.readTakes = 4000;
      await h.advance(6000);
      if (h.setup) h.setup = { ...h.setup, state: 'ready', estimate: ESTIMATE };
      h.budgets = h.budgets.map((one) => ({ ...one, paused: true, syncing: false }));
      await h.advance(12000);
      assert.ok(h.setup ? reviewing(h) : shownState(h) === 'paused');
      assert.strictEqual(h.atOnce, 1);
      h.dispose();
    }
  });

  await test('a pause answered after a form was opened leaves the token typed there, and tells its end in a notice', async () => {
    for (const mode of ['hold', 'never']) {
      const h = await budgetPage(dir, { budgets: [BUDGET] });
      h.mode = mode;
      press(PAUSE)(h);
      h.root.querySelector('[data-lm-add="true"]').click();
      h.type('#lunchmoney-token', 'tok-half');
      await h.settle();
      h.held.splice(0).forEach((answer) => answer());
      await h.advance(8000);
      assert.strictEqual(token(h).value, 'tok-half');
      assert.strictEqual(h.alerts(), '');
      assert.deepStrictEqual(told(h), [[mode === 'never' ? h.unsettled('unconfirmed') : STATUS(h, 'paused'), 'Budget']]);
      h.dispose();
    }
  });

  await test('a check refused because one is running shows that one, and gives the reason when none is', async () => {
    for (const syncing of [true, false]) {
      const h = await budgetPage(dir, { budgets: [BUDGET] });
      h.budgets = [{ ...BUDGET, syncing }];
      h.mode = { refuse: true, status: 409, body: { reason_code: 'busy' } };
      CHANGES['check now'].press(h);
      await h.settle();
      assert.strictEqual(CHANGES['check now'].done(h), syncing);
      assert.strictEqual(h.alerts(), syncing ? '' : say(h, 'error.failed'));
      h.dispose();
    }
  });

  await test('what became of a change stays said while the list goes on', async () => {
    const h = await budgetPage(dir, { budgets: [{ ...BUDGET, syncing: true }] });
    h.mode = 'never';
    press(PAUSE)(h);
    await h.settle();
    h.budgets = [{ ...BUDGET, syncing: true, progress: { phase: 'landing', transactions: 12, current_year: 2026 } }];
    await h.advance(3000);
    assert.ok(h.root.textContent.includes('2026'));
    assert.strictEqual(h.alerts(), h.unsettled('unconfirmed'));
    h.budgets = [{ ...BUDGET, paused: true }];
    await h.advance(3000);
    assert.strictEqual(h.alerts(), '');
    h.dispose();
  });

  await test('a read from before a pause isn\'t kept either: with no answer later the budget is still paused', async () => {
    const h = await budgetPage(dir, { budgets: [BUDGET] });
    h.readTakes = 9000;
    h.setHidden(true);
    h.setHidden(false);
    await h.settle();
    h.readTakes = 0;
    press(PAUSE)(h);
    await h.advance(10000);
    h.readFails = true;
    h.root.querySelector('[data-lm-add="true"]').click();
    press(CANCEL)(h);
    await h.advance(30000);
    assert.strictEqual(shownState(h), 'paused');
    h.dispose();
  });

  await test('an idle list asks nothing by itself, once on return, and a read without an answer leaves it', async () => {
    const h = await budgetPage(dir, { budgets: [BUDGET] });
    assert.strictEqual(await asked(h, 60000), 0);
    h.setHidden(true);
    h.budgets = [{ ...BUDGET, paused: true }];
    h.setHidden(false);
    await h.settle();
    assert.strictEqual(h.reads().length, 2);
    assert.strictEqual(shownState(h), 'paused');
    h.readFails = true;
    h.setHidden(true);
    h.setHidden(false);
    await h.advance(30000);
    assert.strictEqual(shownState(h), 'paused');
    assert.strictEqual(h.alerts(), '');
    h.dispose();
  });

  await test('a token half typed stays through a return', async () => {
    const h = await budgetPage(dir);
    h.type('#lunchmoney-token', 'tok-half');
    h.budgets = [{ ...BUDGET, connected: false }];
    h.setHidden(true);
    h.setHidden(false);
    await h.settle();
    assert.strictEqual(token(h).value, 'tok-half');
    h.dispose();
  });

  await test('a list that is syncing polls through misses, rests while hidden, and asks once on return', async () => {
    const h = await budgetPage(dir, { budgets: [{ ...BUDGET, syncing: true }] });
    h.readFails = true;
    await h.advance(60000);
    assert.ok(h.root.querySelector('[data-lm-syncing="true"]'));
    h.readFails = false;
    await h.advance(10000);
    assert.strictEqual(await asked(h, 3000), 2);
    h.setHidden(true);
    assert.strictEqual(await asked(h, 20000), 0);
    const before = h.calls.length;
    h.setHidden(false);
    await h.settle();
    assert.strictEqual(h.calls.length, before + 1);
    h.budgets = [BUDGET];
    await h.advance(SYNC_MS);
    assert.ok(!h.root.querySelector('[data-lm-syncing="true"]'));
    assert.strictEqual(await asked(h, 20000), 0);
    h.dispose();
  });

  await test('a first load that failed asks nothing by itself, and once it was tried again counts as loaded', async () => {
    const h = harness(dir, () => ({ body: { budgets: [BUDGET] } }), 'lunchmoney', 'lunchmoney.js');
    h.readFails = 500;
    await h.settle();
    assert.strictEqual(h.win.SolViews.current().state, 'error');
    assert.strictEqual(await asked(h, 60000), 0);
    h.readFails = false;
    press('journal.window.sources.selective.action.try.again')(h);
    await h.settle();
    assert.strictEqual(h.win.SolViews.current().state, 'content');
    h.dispose();
  });

  return cases;
};
