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

  return cases;
};
