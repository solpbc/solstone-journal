// SPDX-License-Identifier: AGPL-3.0-only
// Copyright (c) 2026 sol pbc

'use strict';

const assert = require('assert');
const harness = require('./source_detail_harness.js');

function installFakeTimers(win) {
  let nextId = 1;
  const tasks = new Map();
  win.setTimeout = (fn) => {
    const id = nextId++;
    tasks.set(id, fn);
    return id;
  };
  win.clearTimeout = (id) => {
    tasks.delete(id);
  };
  return {
    pending: () => tasks.size,
    async flushNext(settle) {
      const first = tasks.entries().next();
      if (first.done) return false;
      const [id, fn] = first.value;
      tasks.delete(id);
      fn();
      await settle();
      return true;
    },
  };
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
      return { status: 504, body: { reason_code: 'timeout' } };
    }
    return { status: 409, body: { reason_code: 'busy' } };
  }, 'lunchmoney', 'lunchmoney.js');

  const timers = installFakeTimers(h.win);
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
  assert.strictEqual(timers.pending(), 1, 'estimate poll scheduled');
  await timers.flushNext(h.settle);
  assert.ok(h.root.querySelector('[data-lm-progress="true"]').textContent.includes('2025'));

  // Cancel mid-flight stays enabled, calls estimate_cancel, stops polling, and restores checkboxes!
  const cancelEstBtn = h.root.querySelector('[data-lm-cancel-estimate="true"]');
  assert.ok(cancelEstBtn && !cancelEstBtn.disabled, 'cancel button remains clickable during estimate');
  cancelEstBtn.click();
  await h.settle();
  assert.deepStrictEqual(calls.at(-1), { action: 'estimate_cancel', attempt: 'attempt-tok-1', job_id: 1 });
  assert.strictEqual(timers.pending(), 0, 'estimate poll cleared on cancel');
  assert.strictEqual(h.root.querySelector('input[value="manual.7"]').checked, true, 'checkbox selection preserved');

  // 3. Complete 3-unit estimate band, date span, approximate, unknown, zero, and Back button.
  for (const mode of ['zero', 'approx', 'unknown', 'failed', 'exact']) {
    estimateMode = mode;
    h.root.querySelector('.pri').click();
    await h.settle();
    await timers.flushNext(h.settle); // running progress
    await timers.flushNext(h.settle); // terminal state
    if (mode === 'zero') {
      assert.ok(h.root.querySelector('.ss-est-zero'), 'zero-work line rendered');
      assert.strictEqual(h.root.querySelector('a[href="/app/health/"]'), null, 'zero review has no trap status link');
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
      assert.strictEqual(h.root.querySelector('a[href="/app/health/"]'), null, 'approx review has no trap status link');
      assert.ok(h.root.textContent.includes(h.t('journal.window.sources.lunchmoney.estimate.gloss.plain')), 'approx review renders plain-text pause gloss');
      assert.ok(h.root.querySelector('[data-lm-approx="true"]'), 'approximate qualifier rendered');
      assert.ok(h.root.querySelector('[data-lm-span="true"]'), 'date span rendered');
      h.root.querySelector('[data-lm-back="true"]').click();
      await h.settle();
    } else if (mode === 'unknown') {
      assert.ok(h.root.querySelector('.ss-est-zero'), 'unknown sample notice rendered');
      assert.strictEqual(h.root.querySelector('a[href="/app/health/"]'), null, 'unknown review has no trap status link');
      assert.ok(h.root.textContent.includes(h.t('journal.window.sources.lunchmoney.estimate.gloss.plain')), 'unknown review renders plain-text pause gloss');
      assert.strictEqual(h.root.querySelector('[data-lm-approx="true"]'), null, 'approx qualifier hidden when unknown');
      h.root.querySelector('[data-lm-back="true"]').click();
      await h.settle();
    } else if (mode === 'failed') {
      assert.ok(h.root.querySelector('[role="alert"]').textContent.includes(h.t('journal.window.sources.lunchmoney.error.timeout')));
    } else if (mode === 'exact') {
      assert.strictEqual(h.root.querySelectorAll('.ss-est-unit').length, 3, 'exact 3-unit estimate band');
      assert.strictEqual(h.root.querySelector('a[href="/app/health/"]'), null, 'exact review has no trap status link');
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
  assert.strictEqual(timers.pending(), 1, 'sync poll scheduled');

  // Opening add/reconnect sub-view pauses sync polling so open forms are never wiped.
  h.root.querySelector('[data-lm-reconnect="123"]').click();
  await h.settle();
  assert.strictEqual(timers.pending(), 0, 'sync poll paused on reconnect sub-view');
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

  // Manual sync timeout error renders timeout message.
  h.root.querySelector('[data-lm-check="123"]').click();
  await h.settle();
  assert.ok(h.root.querySelector('[role="alert"]').textContent.includes(h.t('journal.window.sources.lunchmoney.error.timeout')));

  // 5. Disposing while estimating clears local poll timers WITHOUT sending setup_cancel so setup survives navigation.
  h.root.querySelector('[data-lm-add="true"]').click();
  await h.settle();
  h.root.querySelector('#lunchmoney-token').value = 'synthetic-secret';
  h.root.querySelector('form').dispatchEvent({ type: 'submit', preventDefault() {} });
  await h.settle();
  h.root.querySelector('input[value="manual.7"]').checked = true;
  h.root.querySelector('.pri').click();
  await h.settle();
  assert.strictEqual(timers.pending(), 1);
  const callsBeforeDispose = calls.length;
  h.dispose();
  assert.strictEqual(timers.pending(), 0, 'dispose clears active pollers');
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
  const t2 = installFakeTimers(h2.win);
  await h2.settle();
  h2.root.querySelector('#lunchmoney-token').value = 'synthetic-secret';
  h2.root.querySelector('form').dispatchEvent({ type: 'submit', preventDefault() {} });
  await h2.settle();
  h2.root.querySelector('input[value="manual.7"]').checked = true;
  h2.root.querySelector('.pri').click();
  await h2.settle();
  await t2.flushNext(h2.settle);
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
  const t3 = installFakeTimers(h3.win);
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
  assert.strictEqual(t3.pending(), 0);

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
  const t4 = installFakeTimers(h4.win);
  await h4.settle();
  h4.root.querySelector('#lunchmoney-token').value = 'synthetic-secret';
  h4.root.querySelector('form').dispatchEvent({ type: 'submit', preventDefault() {} });
  await h4.settle();
  h4.root.querySelector('input[value="manual.7"]').checked = true;
  // Start Job #1 and kick off its poll (remains pending).
  h4.root.querySelector('.pri').click();
  await h4.settle();
  await t4.flushNext(h4.settle);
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
  await t4.flushNext(h4.settle);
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
  const t5 = installFakeTimers(h5.win);
  await h5.settle();
  // Fire sync poll timer so its GET is in flight.
  await t5.flushNext(h5.settle);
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
      if (failSetupCancel) return { status: 503, body: { reason_code: 'unavailable' } };
      resumePending = null;
      return { body: { state: 'cancelled' } };
    }
    return { body: {} };
  }, 'lunchmoney', 'lunchmoney.js');
  const t6 = installFakeTimers(h6.win);
  await h6.settle();
  assert.strictEqual(h6.root.querySelector('.ss-pill').getAttribute('data-state'), 'setting_up', 'resumed estimating shows setting_up');
  assert.ok(h6.root.querySelector('[data-lm-progress="true"]'), 'resumed estimating shows progress line');
  assert.strictEqual(t6.pending(), 1, 'resumed estimating schedules poll');
  await t6.flushNext(h6.settle);
  assert.strictEqual(h6.root.querySelector('.ss-pill').getAttribute('data-state'), 'setting_up', 'review shows setting_up pill');
  assert.strictEqual(h6.root.querySelectorAll('.ss-est-unit').length, 3, 'resumed estimate transitions to 3-unit review');

  // Explicit cancel failing with 503 keeps review screen open and shows alert; retry succeeds and returns to list.
  h6.root.querySelectorAll('button').find(b => b.textContent === h6.t('journal.window.sources.selective.action.cancel')).click();
  await h6.settle();
  assert.strictEqual(h6.root.querySelectorAll('.ss-est-unit').length, 3, 'failed setup_cancel preserves review screen');
  assert.notStrictEqual(h6.root.querySelector('[role="alert"]'), null, 'failed setup_cancel renders error alert');
  failSetupCancel = false;
  h6.root.querySelectorAll('button').find(b => b.textContent === h6.t('journal.window.sources.selective.action.cancel')).click();
  await h6.settle();
  assert.ok(h6.root.querySelector('#lunchmoney-token'), 'successful setup_cancel clears pending setup and returns to token setup');
  h6.dispose();

  // 11. visibilitychange never starts polling on an idle list or load error, and pauses/resumes only when syncing.
  let idleGetCount = 0;
  const h7 = harness(dir, (_url, method) => {
    if (method === 'GET') {
      idleGetCount += 1;
      return {
        body: {
          budgets: [{ id: 123, name: 'Budget', accounts: { cash: '' }, connected: true, paused: false, checked: '2026-12-20T00:00:00Z', error: null, backfill_incomplete: false, syncing: false }],
        },
      };
    }
    return { body: {} };
  }, 'lunchmoney', 'lunchmoney.js');
  const t7 = installFakeTimers(h7.win);
  await h7.settle();
  assert.strictEqual(t7.pending(), 0, 'idle connected list schedules zero sync timers');
  const getsBeforeVis = idleGetCount;
  h7.doc.visibilityState = 'hidden';
  h7.doc.dispatchEvent({ type: 'visibilitychange' });
  h7.doc.visibilityState = 'visible';
  h7.doc.dispatchEvent({ type: 'visibilitychange' });
  await h7.settle();
  assert.strictEqual(t7.pending(), 0, 'returning to idle connected list schedules zero sync timers');
  assert.strictEqual(idleGetCount, getsBeforeVis, 'returning to idle connected list triggers no extra GET');
  h7.dispose();

  const h8 = harness(dir, () => ({ status: 503, body: { reason_code: 'timeout' } }), 'lunchmoney', 'lunchmoney.js');
  const t8 = installFakeTimers(h8.win);
  await h8.settle();
  assert.strictEqual(t8.pending(), 0, 'load error screen schedules zero sync timers');
  h8.doc.visibilityState = 'hidden';
  h8.doc.dispatchEvent({ type: 'visibilitychange' });
  h8.doc.visibilityState = 'visible';
  h8.doc.dispatchEvent({ type: 'visibilitychange' });
  await h8.settle();
  assert.strictEqual(t8.pending(), 0, 'returning to load error screen schedules zero sync timers');
  h8.dispose();

  const h9 = harness(dir, (_url, method) => {
    if (method === 'GET') {
      return {
        body: {
          budgets: [{ id: 123, name: 'Budget', accounts: { cash: '' }, connected: true, paused: false, checked: null, error: null, backfill_incomplete: true, syncing: true }],
        },
      };
    }
    return { body: {} };
  }, 'lunchmoney', 'lunchmoney.js');
  const t9 = installFakeTimers(h9.win);
  await h9.settle();
  assert.strictEqual(t9.pending(), 1, 'syncing list schedules one poll timer');
  h9.doc.visibilityState = 'hidden';
  h9.doc.dispatchEvent({ type: 'visibilitychange' });
  assert.strictEqual(t9.pending(), 0, 'hiding syncing list cancels poll timer');
  h9.doc.visibilityState = 'visible';
  h9.doc.dispatchEvent({ type: 'visibilitychange' });
  assert.strictEqual(t9.pending(), 1, 'showing syncing list resumes poll timer');
  h9.dispose();

  return 3;
};
