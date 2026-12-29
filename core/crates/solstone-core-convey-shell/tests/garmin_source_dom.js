// SPDX-License-Identifier: AGPL-3.0-only
// Copyright (c) 2026 sol pbc

// End-to-end DOM tests for `/app/sources/garmin` running on `SolSelectiveSync`.

const assert = require('assert');
const harness = require('./source_detail_harness.js');

const GARMIN = '/app/settings/api/garmin';
const GARMIN_SYNC = '/app/settings/api/garmin/sync';
const GARMIN_FACET = '/app/settings/api/garmin/body-facet';
const GARMIN_RUNS = '/app/settings/api/garmin/runs';
const TRASH_RECOVER = '/app/settings/api/trash/recover';

// A check the journal made by itself since.
const LATER = '2026-12-01T11:55:00Z';

let cases = 0;
async function test(name, fn) {
  try {
    await fn();
    cases += 1;
  } catch (error) {
    error.message = `garmin_source_dom: ${name}: ${error.message}`;
    throw error;
  }
}

const makeHarness = (dir, handler) => harness(dir, handler, 'garmin', 'garmin_source.js');

const GARMIN_BASE = {
  available: true,
  connected: false,
  syncing: false,
  key_expires_on: null,
  key_expiring_soon: false,
  last_sync: null,
  last_added: null,
  attention: null,
  attention_code: null,
  days_covered: 0,
  workouts: 0,
  backfill: { complete: true, reached_day: null },
  runs: [],
};

const RUN = { id: 'run-42', imported_at: '2026-11-25T18:00:00Z', days: ['20261120', '20261125'], days_count: 6, rows: 14, workouts: 2 };
const CONNECTED = { ...GARMIN_BASE, connected: true, last_sync: '2026-11-25T21:00:00Z', days_covered: 6, workouts: 2, runs: [RUN] };

// A journal that keeps the connection, the facet answer and its runs.
async function garminPage(dir, status, facet = { state: 'declined', facet: null }) {
  const h = makeHarness(dir, (url, method, body) => {
    const offer = () => ({ offer: h.facet, facets: [{ name: 'body', title: 'Body' }], copy: { heading: 'Body facet' } });
    if (url === GARMIN_FACET) {
      if (method === 'POST') h.facet = body.answer === 'yes' ? { state: 'chosen', facet: 'body' } : { state: 'declined', facet: null };
      return { body: offer() };
    }
    if (method === 'GET') {
      if (url.endsWith('/delete')) return { body: { summary: {}, shared_days: 0 } };
      return { body: h.status };
    }
    if (url === GARMIN_SYNC) h.status = { ...h.status, syncing: true };
    else if (url === TRASH_RECOVER) {
      h.status = { ...h.status, runs: [RUN] };
      return { body: { done: body.ids, failed: [] } };
    } else if (url.startsWith(GARMIN_RUNS)) {
      h.status = { ...h.status, runs: [] };
      return { body: { success: true, trash: { id: 'trash-99', erase_at: '2026-12-02T18:00:00Z' } } };
    } else if (method === 'DELETE') h.status = { ...h.status, connected: false, syncing: false, key_expires_on: null };
    else {
      h.keys = [...(h.keys || []), body.api_key];
      h.status = { ...h.status, connected: true, key_expires_on: body.key_expires_on || null, attention: null, attention_code: null };
    }
    return { body: { success: true } };
  });
  h.status = status;
  h.facet = facet;
  await h.settle();
  return h;
}

const act = (h, name) => h.root.querySelector(`[data-garmin-action="${name}"]`);
const shownState = (h) => h.root.querySelector('.ss-pill').getAttribute('data-state');
const receipt = (h) => (h.root.querySelector('[data-garmin-receipt]') || { textContent: '' }).textContent;
const confirmModal = (h) => { const ok = h.root.querySelector('[data-modal-confirm]'); if (ok) ok.click(); };

module.exports = async function garminSourceCases(manifestDir) {
  await test('available: false hides controls cleanly without reading body-facet', async () => {
    const h = makeHarness(manifestDir, (url) => {
      if (url === GARMIN) return { status: 200, body: { ...GARMIN_BASE, available: false } };
      return { status: 200, body: {} };
    });
    await h.settle();
    assert.strictEqual(h.calls.filter((c) => c.url === GARMIN_FACET).length, 0, 'zero body-facet reads when unavailable');
    assert.ok(!h.root.querySelector('[data-garmin-key-form]'));
    h.dispose();
  });

  await test('connect sends key + optional key_expires_on, refreshes badges, and lands focus on check now', async () => {
    let status = { ...GARMIN_BASE };
    const h = makeHarness(manifestDir, (url, method, body) => {
      if (url === GARMIN && method === 'POST') {
        assert.strictEqual(body.api_key, 'garmin_key_123');
        assert.strictEqual(body.key_expires_on, '2027-06-01');
        status = { ...GARMIN_BASE, connected: true, last_sync: '2026-11-25T21:00:00Z', key_expires_on: '2027-06-01', days_covered: 10, workouts: 2 };
        return { status: 200, body: { ok: true } };
      }
      if (url === GARMIN_FACET) return { status: 200, body: { offer: { state: 'declined', facet: null } } };
      return { status: 200, body: status };
    });
    await h.settle();
    const keyInput = h.root.querySelector('#garminKeyInput');
    const expInput = h.root.querySelector('#garminExpiresInput');
    keyInput.value = 'garmin_key_123';
    keyInput.fire({ type: 'input' });
    expInput.value = '2027-06-01';
    expInput.fire({ type: 'input' });
    h.root.querySelector('[data-garmin-action="connect"]').click();
    await h.settle();
    assert.strictEqual(h.root.querySelector('.ss-pill').getAttribute('data-state'), 'on');
    assert.ok(h.badgeRefreshes() >= 1);
    assert.strictEqual(h.doc.activeElement.getAttribute('data-focus-id'), 'garmin-check');
    h.dispose();
  });

  await test('attention states: key fault hides check now; key_expiring keeps check now with calm notice', async () => {
    const hKey = makeHarness(manifestDir, (url) => {
      if (url === GARMIN_FACET) return { status: 200, body: { offer: { state: 'declined', facet: null } } };
      return { status: 200, body: { ...GARMIN_BASE, connected: true, attention: 'expired', attention_code: 'key' } };
    });
    await hKey.settle();
    assert.strictEqual(hKey.root.querySelector('.ss-pill').getAttribute('data-state'), 'needs_attention');
    assert.ok(hKey.root.querySelector('[data-garmin-key-form]'), 'key fault auto-opens form');
    assert.ok(!hKey.root.querySelector('[data-garmin-action="check"]'), 'key fault hides check now');
    hKey.dispose();

    const hExp = makeHarness(manifestDir, (url) => {
      if (url === GARMIN_FACET) return { status: 200, body: { offer: { state: 'declined', facet: null } } };
      return { status: 200, body: { ...GARMIN_BASE, connected: true, key_expiring_soon: true, key_expires_on: '2026-12-10' } };
    });
    await hExp.settle();
    assert.strictEqual(hExp.root.querySelector('.ss-pill').getAttribute('data-state'), 'needs_attention');
    assert.ok(hExp.root.querySelector('[data-garmin-action="check"]'), 'key_expiring keeps check now');
    const replaceBtn = hExp.root.querySelector('[data-garmin-action="replace"]');
    assert.notStrictEqual(replaceBtn, null);
    assert.ok(replaceBtn.className.includes('pri'), 'key_expiring promotes replace-key CTA to primary');
    hExp.dispose();
  });

  await test('a key that expires tomorrow is given its date', async () => {
    const h = harness(manifestDir, (url) => {
      if (url === GARMIN_FACET) return { status: 200, body: { offer: { state: 'declined', facet: null } } };
      return { status: 200, body: { ...GARMIN_BASE, connected: true, key_expiring_soon: true, key_expires_on: '2026-12-02' } };
    }, 'garmin', 'garmin_source.js', { scripts: ['journal_clock.js', 'date_format.js'] });
    await h.settle();
    const { JournalFormat, JournalI18n } = h.win;
    const tomorrow = JournalI18n.dateInSentence(JournalFormat.day('20261202'));
    assert.strictEqual(tomorrow, h.t('journal.window.date.tomorrow').toLowerCase());
    const notice = h.root.querySelectorAll('.ss-notice-line').map((el) => el.textContent).find((text) => text.includes('Garmin Connect'));
    assert.ok(notice.includes(JournalI18n.dateInSentence(JournalFormat.dayFull('20261202'))), notice);
    assert.ok(!notice.includes(tomorrow), notice);
    h.dispose();
  });

  await test('first-connect body_facet offer handles 409 refresh and submits clean choice', async () => {
    let offer = { state: 'ask_use_body', facet: 'body' };
    let firstPost = true;
    const h = makeHarness(manifestDir, (url, method, body) => {
      if (url === GARMIN) return { status: 200, body: { ...GARMIN_BASE, connected: true, last_sync: '2026-11-25T21:00:00Z', days_covered: 3 } };
      if (url === GARMIN_FACET && method === 'GET') {
        return { status: 200, body: { offer, facets: [{ name: 'body', title: 'Body' }], copy: { heading: 'Body facet', question_use_body: 'Put Garmin body data in Body?' } } };
      }
      if (url === GARMIN_FACET && method === 'POST') {
        if (firstPost) {
          firstPost = false;
          offer = { state: 'ask_make_body', facet: null };
          return { status: 409, body: { error: 'offer changed', reason_code: 'body_facet_offer_changed' } };
        }
        assert.strictEqual(body.answer, 'yes');
        assert.strictEqual(body.offer.state, 'ask_make_body');
        offer = { state: 'decided', facet: 'body' };
        return { status: 200, body: { offer, facets: [{ name: 'body', title: 'Body' }], copy: {} } };
      }
      return { status: 200, body: {} };
    });
    await h.settle();
    assert.ok(h.root.querySelector('[data-garmin-facet-offer]'));

    // First click hits 409 -> refreshes offer and surfaces server error.
    h.root.querySelector('[data-garmin-action="facet-yes"]').click();
    await h.settle();
    assert.ok(h.root.textContent.includes('offer changed'));
    assert.ok(h.root.querySelector('[data-garmin-facet-offer]'), 'offer stays open after 409 refresh');

    // Second click succeeds with refreshed offer -> hides offer card.
    h.root.querySelector('[data-garmin-action="facet-yes"]').click();
    await h.settle();
    assert.ok(!h.root.querySelector('[data-garmin-facet-offer]'));
    h.dispose();
  });

  await test('per-run Trash fetches preview first, surfaces preview failure, trashes chosen run, and recovers inline with /app/settings/#trash link', async () => {
    let runs = [{ id: 'run-42', imported_at: '2026-11-25T18:00:00Z', days: ['20261120', '20261125'], days_count: 6, rows: 14, workouts: 2 }];
    let failPreview = true;
    const h = makeHarness(manifestDir, (url, method, body) => {
      if (url === GARMIN && method === 'GET') return { status: 200, body: { ...GARMIN_BASE, connected: true, last_sync: '2026-11-25T18:00:00Z', days_covered: 6, workouts: 2, runs } };
      if (url === GARMIN_FACET) return { status: 200, body: { offer: { state: 'declined', facet: null } } };
      if (url === `${GARMIN_RUNS}/run-42/delete` && method === 'GET') {
        if (failPreview) return { status: 500, body: { error: 'preview unavailable' } };
        return { status: 200, body: { summary: { days: ['20261120', '20261125'], days_count: 6, rows: 14, workouts: 2 }, erase_after_days: 7 } };
      }
      if (url === `${GARMIN_RUNS}/run-42` && method === 'DELETE') {
        runs = [];
        return { status: 200, body: { trash: { id: 'trash-99', erase_at: '2026-12-02T18:00:00Z' } } };
      }
      if (url === TRASH_RECOVER && method === 'POST') {
        assert.deepStrictEqual(body.ids, ['trash-99']);
        runs = [{ id: 'run-42', imported_at: '2026-11-25T18:00:00Z', days: ['20261120', '20261125'], days_count: 6, rows: 14, workouts: 2 }];
        return { status: 200, body: { done: ['trash-99'] } };
      }
      return { status: 200, body: {} };
    });
    await h.settle();

    // Preview error stays inline and does NOT open a broken modal.
    h.root.querySelector('[data-garmin-trash-run="run-42"]').click();
    await h.settle();
    assert.ok(!h.root.querySelector('[data-modal="trash-garmin-run"]'), 'no modal opened on preview error');
    assert.ok(h.root.textContent.includes('preview unavailable'));

    // Preview succeeds -> opens modal -> confirm trashes run and renders receipt + /app/settings/#trash link.
    failPreview = false;
    h.root.querySelector('[data-garmin-trash-run="run-42"]').click();
    await h.settle();
    const modal = h.root.querySelector('[data-modal="trash-garmin-run"]');
    assert.ok(modal, 'modal opens after preview succeeds');
    modal.querySelector('[data-modal-confirm]').click();
    await h.settle();
    assert.strictEqual(h.calls.filter((c) => c.url === `${GARMIN_RUNS}/run-42` && c.method === 'DELETE').length, 1);
    const receipt = h.root.querySelector('[data-garmin-receipt]');
    assert.notStrictEqual(receipt, null);
    assert.strictEqual(receipt.querySelector('a').getAttribute('href'), '/app/settings/#trash');

    // Inline recover posts /app/settings/api/trash/recover.
    receipt.querySelector('[data-garmin-action="recover-run"]').click();
    await h.settle();
    assert.strictEqual(h.calls.filter((c) => c.url === TRASH_RECOVER && c.method === 'POST').length, 1);
    h.dispose();
  });

  await test('disconnect keeps days in off state and unchanged poll skips DOM rebuild', async () => {
    let status = { ...GARMIN_BASE, connected: true, syncing: true, days_covered: 12, workouts: 4 };
    const h = makeHarness(manifestDir, (url, method) => {
      if (url === GARMIN && method === 'DELETE') {
        status = { ...GARMIN_BASE, connected: false, syncing: false, days_covered: 12, workouts: 4 };
        return { status: 200, body: { ok: true } };
      }
      if (url === GARMIN_FACET) return { status: 200, body: { offer: { state: 'declined', facet: null } } };
      return { status: 200, body: status };
    });
    await h.settle();
    const checkBtn = h.root.querySelector('[data-garmin-action="check"]');
    checkBtn.focus();
    await h.advance(2000);
    assert.ok(h.root.querySelector('[data-garmin-action="check"]') === checkBtn, 'unchanged poll skips DOM rebuild');
    assert.ok(h.doc.activeElement === checkBtn, 'focus preserved on unchanged poll');

    status = { ...status, syncing: false };
    await h.advance(2000);
    h.root.querySelector('[data-garmin-action="disconnect"]').click();
    await h.settle();
    const modal = h.root.querySelector('[data-modal="disconnect-garmin"]');
    assert.ok(modal);
    modal.querySelector('[data-modal-confirm]').click();
    await h.settle();
    assert.strictEqual(h.root.querySelector('.ss-pill').getAttribute('data-state'), 'off');
    assert.ok(h.badgeRefreshes() >= 1);
    h.dispose();
  });

  await test('check now refusal surfaces inline error instead of failing silently', async () => {
    const h = makeHarness(manifestDir, (url, method) => {
      if (url === GARMIN_SYNC && method === 'POST') {
        return { status: 400, body: { error: 'garmin check busy', code: 'busy' } };
      }
      if (url === GARMIN_FACET) return { status: 200, body: { offer: { state: 'declined', facet: null } } };
      return { status: 200, body: { ...GARMIN_BASE, connected: true, last_sync: '2026-11-25T21:00:00Z' } };
    });
    await h.settle();
    h.root.querySelector('[data-garmin-action="check"]').click();
    await h.settle();
    assert.ok(h.root.textContent.includes('garmin check busy'));
    h.dispose();
  });

  await test('open disconnect modal survives changed sync poll and unchanged facet offer load, flushing deferred repaint on cancel', async () => {
    let status = { ...GARMIN_BASE, connected: true, syncing: true, last_sync: '2026-11-25T21:00:00Z', days_covered: 4, workouts: 1 };
    const h = makeHarness(manifestDir, (url) => {
      if (url === GARMIN_FACET) return { status: 200, body: { offer: { state: 'declined', facet: null } } };
      return { status: 200, body: status };
    });
    await h.settle();

    h.root.querySelector('[data-garmin-action="disconnect"]').click();
    await h.settle();
    assert.ok(h.root.querySelector('[data-modal="disconnect-garmin"]'));

    status = { ...status, syncing: false, days_covered: 11, workouts: 3 };
    await h.advance(2000);
    assert.ok(h.root.querySelector('[data-modal="disconnect-garmin"]'), 'changed poll does not clobber open garmin modal');

    h.root.querySelector('[data-modal="disconnect-garmin"]').querySelector('[data-modal-cancel]').click();
    await h.settle();
    assert.ok(!h.root.querySelector('[data-modal="disconnect-garmin"]'));
    assert.ok(h.root.textContent.includes('11'), 'deferred repaint flushed on modal cancel');
    h.dispose();
  });

  await test('declined facet offer skips DOM rebuild, and async ask_* facet offer defers while disconnect modal is open', async () => {
    let releaseDeclined;
    const declinedGate = new Promise((resolve) => { releaseDeclined = resolve; });
    const hDeclined = makeHarness(manifestDir, async (url) => {
      if (url === GARMIN_FACET) {
        await declinedGate;
        return { status: 200, body: { offer: { state: 'declined', facet: null } } };
      }
      return { status: 200, body: { ...GARMIN_BASE, connected: true, last_sync: '2026-11-25T21:00:00Z', days_covered: 4 } };
    });
    await hDeclined.settle();
    const checkBtn = hDeclined.root.querySelector('[data-garmin-action="check"]');
    assert.notStrictEqual(checkBtn, null);
    releaseDeclined();
    await hDeclined.settle();
    assert.strictEqual(
      hDeclined.root.querySelector('[data-garmin-action="check"]'),
      checkBtn,
      'declined facet offer does not rebuild DOM unnecessarily',
    );
    hDeclined.dispose();

    let releaseAsk;
    const askGate = new Promise((resolve) => { releaseAsk = resolve; });
    const hAsk = makeHarness(manifestDir, async (url) => {
      if (url === GARMIN_FACET) {
        await askGate;
        return { status: 200, body: { offer: { state: 'ask_use_body', facet: 'body' }, facets: [{ name: 'body', title: 'Body' }], copy: { heading: 'Body facet', ask_use_body: 'Use Body?' } } };
      }
      return { status: 200, body: { ...GARMIN_BASE, connected: true, last_sync: '2026-11-25T21:00:00Z', days_covered: 4 } };
    });
    await hAsk.settle();
    hAsk.root.querySelector('[data-garmin-action="disconnect"]').click();
    await hAsk.settle();
    assert.ok(hAsk.root.querySelector('[data-modal="disconnect-garmin"]'));
    releaseAsk();
    await hAsk.settle();
    assert.ok(hAsk.root.querySelector('[data-modal="disconnect-garmin"]'), 'ask_* facet offer resolving while modal is open does not clobber modal');
    hAsk.root.querySelector('[data-modal="disconnect-garmin"]').querySelector('[data-modal-cancel]').click();
    await hAsk.settle();
    assert.ok(hAsk.root.querySelector('[data-garmin-facet-offer]'), 'deferred ask_* facet offer renders after modal cancel');
    hAsk.dispose();
  });

  const ASK = { state: 'ask_use_body', facet: 'body' };
  const from = (status, facet) => () => garminPage(manifestDir, status, facet);
  const trashRun = async (h) => {
    const button = h.root.querySelector('[data-garmin-trash-run="run-42"]');
    if (button) button.click();
    await h.settle();
  };
  const CHANGES = {
    connect: {
      open: from(GARMIN_BASE),
      press(h) {
        if (!act(h, 'connect')) return;
        h.type('#garminKeyInput', 'key_one');
        act(h, 'connect').click();
      },
      done: (h) => h.root.querySelector('#garminKeyInput') === null && shownState(h) === 'setting_up',
      kept: (h) => assert.strictEqual(h.root.querySelector('#garminKeyInput').value, 'key_one'),
      // A second copy of it meets the check the first one began.
      after: [{ status: 400, body: { error: 'busy', code: 'busy' } }],
      elsewhere: (h) => { h.status = { ...h.status, connected: true }; },
      refusal: { status: 400, body: { error: 'because of that', code: 'key' }, says: () => 'because of that' },
    },
    'a replaced key with a new date': {
      async open() {
        const h = await garminPage(manifestDir, { ...CONNECTED, key_expires_on: '2026-12-10' });
        act(h, 'replace').click();
        return h;
      },
      reopen: (h) => act(h, 'replace').click(),
      press(h) {
        if (!act(h, 'connect')) return;
        h.type('#garminKeyInput', 'key_two');
        h.type('#garminExpiresInput', '2027-06-01');
        act(h, 'connect').click();
      },
      done: (h) => h.root.querySelector('#garminKeyInput') === null && shownState(h) === 'on',
      kept(h) {
        assert.strictEqual(h.root.querySelector('#garminKeyInput').value, 'key_two');
        assert.strictEqual(h.root.querySelector('#garminExpiresInput').value, '2027-06-01');
      },
      elsewhere: (h) => { h.status = { ...h.status, key_expires_on: '2027-06-01' }; },
    },
    'check now': {
      open: from(CONNECTED),
      press: (h) => act(h, 'check').click(),
      done: (h) => act(h, 'check').getAttribute('aria-busy') === 'true' && h.root.querySelector('[data-garmin-trash-run]').getAttribute('aria-disabled') === 'true' && !h.root.querySelector('[data-garmin-action="disconnect"]').hasAttribute('aria-disabled'),
      elsewhere: (h) => { h.status = { ...h.status, last_sync: LATER }; },
      anew: true,
      joins: true,
      refusal: { status: 503, body: { error: 'because of that', code: 'unavailable' }, says: () => 'because of that' },
    },
    disconnect: {
      open: from(CONNECTED),
      press(h) {
        if (!act(h, 'disconnect')) return;
        act(h, 'disconnect').click();
        confirmModal(h);
      },
      done: (h) => shownState(h) === 'off',
      undone: (h) => { h.status = { ...CONNECTED }; },
      // The key is gone by then.
      after: ['busy', 'storage'].map((code) => ({ status: 400, body: { error: code, code } })),
    },
    'use a facet': {
      open: from(CONNECTED, ASK),
      press: (h) => act(h, 'facet-yes') && act(h, 'facet-yes').click(),
      done: (h) => h.root.querySelector('[data-garmin-facet-offer]') === null,
      after: [{ status: 409, body: { error: 'not kept', reason_code: 'body_facet_failed' } }],
    },
    'use no facet': {
      open: from(CONNECTED, ASK),
      press: (h) => act(h, 'facet-no') && act(h, 'facet-no').click(),
      done: (h) => h.root.querySelector('[data-garmin-facet-offer]') === null,
      after: [{ status: 409, body: { error: 'not kept', reason_code: 'body_facet_failed' } }],
    },
    'trash a run': {
      async open() {
        const h = await garminPage(manifestDir, CONNECTED);
        await trashRun(h);
        return h;
      },
      press(h) {
        if (h.root.querySelector('[data-modal-confirm]')) confirmModal(h);
        else trashRun(h).then(() => confirmModal(h));
      },
      done: (h) => h.root.querySelector('[data-garmin-trash-run]') === null
        && Boolean(h.root.querySelector('[data-garmin-receipt]')?.querySelector('a')),
      after: [
        { status: 409, body: { error: 'part-way', code: 'busy', key: 'busy' } },
        { status: 500, body: { error: 'part-way', code: 'storage' } },
      ],
    },
    'recover a run': {
      async open() {
        const h = await garminPage(manifestDir, CONNECTED);
        await trashRun(h);
        confirmModal(h);
        await h.settle();
        h.sent.length = 0;
        h.made.length = 0;
        return h;
      },
      press: (h) => act(h, 'recover-run') && act(h, 'recover-run').click(),
      done: (h) => h.root.querySelector('[data-garmin-trash-run]') !== null && receipt(h) === h.t('journal.window.settings.garmin.runs.receipt.recovered'),
    },
  };
  await harness.lostReplies(test, CHANGES);
  await harness.lateBeforeDisconnect(test, CHANGES);
  await harness.lateBeforeDisconnect(test, CHANGES, 'use a facet');

  await test('a failed facet answer leaves a disconnect free to clear its own notice', async () => {
    const facet = CHANGES['use a facet'];
    const h = await facet.open();
    h.mode = 'slow';
    CHANGES.disconnect.press(h);
    await h.advance(61000);
    h.mode = { refuse: true, status: 400, body: { error: 'no facet' } };
    facet.press(h);
    await h.settle();
    assert.ok(h.alerts().includes('no facet'));
    assert.ok(h.alerts().includes(h.unsettled('unconfirmed')));
    h.held.shift()();
    await h.settle();
    assert.ok(CHANGES.disconnect.done(h));
    assert.strictEqual(h.alerts(), '');
    h.dispose();
  });

  await test('a newer key and expiry stay typed when the previous key is saved', async () => {
    const h = await CHANGES.connect.open();
    h.mode = 'hold';
    CHANGES.connect.press(h);
    await h.settle();
    h.type('#garminKeyInput', 'key_two');
    h.type('#garminExpiresInput', '2027-06-01');
    h.held.shift()();
    await h.settle();
    assert.deepStrictEqual(h.keys, ['key_one']);
    assert.strictEqual(h.root.querySelector('#garminKeyInput').value, 'key_two');
    assert.strictEqual(h.root.querySelector('#garminExpiresInput').value, '2027-06-01');
    h.dispose();
  });
  const eleven = { elsewhere: (h) => { h.status = { ...h.status, days_covered: 11 }; }, current: (h) => h.root.textContent.includes('11') };
  await harness.throughLock(test, {
    'a connected account': { open: from(CONNECTED), ...eleven },
    'nothing connected yet': { open: from(GARMIN_BASE), elsewhere: (h) => { h.status = { ...CONNECTED }; }, current: (h) => Boolean(act(h, 'disconnect')) },
    'a key half typed': {
      open: from(CONNECTED),
      leave: (h) => { act(h, 'replace').click(); h.type('#garminKeyInput', 'key-half'); },
      there: (h) => h.root.querySelector('#garminKeyInput')?.value === 'key-half',
    },
    'the question before a disconnect': {
      open: from(CONNECTED),
      leave: (h) => act(h, 'disconnect').click(),
      there: (h) => Boolean(h.root.querySelector('[data-modal-confirm]')),
      close: (h) => h.root.querySelector('[data-modal-cancel]').click(),
      ...eleven,
    },
  });

  for (const code of ['unavailable_on_mobile', 'invalid_key', 'invalid_expiry', 'key', 'access', 'busy']) {
    await test(`a key refused with ${code} gives the journal's reason, reads ${code === 'busy' ? 'once' : 'nothing'} after it and keeps what was typed`, async () => {
      const h = await garminPage(manifestDir, GARMIN_BASE);
      // One read is right before the key goes.
      const before = h.reads().length + (code === 'busy' ? 2 : 1);
      h.mode = { refuse: true, status: 400, body: { error: `because ${code}`, code } };
      CHANGES.connect.press(h);
      await h.settle();
      assert.strictEqual(h.alerts(), `because ${code}`);
      assert.strictEqual(h.sent.length, 1);
      assert.strictEqual(h.reads().length, before);
      CHANGES.connect.kept(h);
      h.dispose();
    });
  }

  for (const body of [{ code: 'unavailable', status: 503 }, { code: 'not_connected', status: 400 }]) {
    await test(`a check refused with ${body.code} never started: the journal's reason, and nothing is asked next time`, async () => {
      const h = await garminPage(manifestDir, CONNECTED);
      h.mode = { refuse: true, status: body.status, body: { error: `because ${body.code}`, code: body.code } };
      CHANGES['check now'].press(h);
      await h.settle();
      assert.strictEqual(h.alerts(), `because ${body.code}`);
      h.mode = 'ok';
      CHANGES['check now'].press(h);
      await h.settle();
      assert.strictEqual(h.questions.length, 0);
      assert.ok(CHANGES['check now'].done(h));
      h.dispose();
    });
  }

  await test('a facet chosen somewhere else isn\'t taken for the one chosen here', async () => {
    const h = await CHANGES['use a facet'].open();
    h.mode = 'never';
    CHANGES['use a facet'].press(h);
    h.facet = { state: 'chosen', facet: 'health' };
    await h.advance(8000);
    assert.ok(h.root.textContent.includes(h.unsettled('unconfirmed')));
    h.dispose();
  });

  await test('a lock while the page still reads what was there before a change: nothing is sent, what was typed stays, and it goes when pressed again', async () => {
    const change = CHANGES.connect;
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

  await test('a facet question that couldn\'t be read is asked for again on return', async () => {
    const h = await garminPage(manifestDir, CONNECTED, { state: 'declined', facet: null });
    h.dispose();
    const late = makeHarness(manifestDir, (url) => (url === GARMIN_FACET
      ? { body: { offer: ASK, facets: [{ name: 'body', title: 'Body' }], copy: { heading: 'Body facet' } } } : { body: CONNECTED }));
    late.readFails = (call) => (call.url === GARMIN_FACET ? 500 : false);
    await late.settle();
    assert.ok(!late.root.querySelector('[data-garmin-facet-offer]'));
    late.readFails = false;
    late.setHidden(true);
    late.setHidden(false);
    await late.settle();
    assert.ok(late.root.querySelector('[data-garmin-facet-offer]'));
    late.dispose();
  });

  await test('a check refused because one is running shows that one, not an error', async () => {
    const h = await garminPage(manifestDir, CONNECTED);
    h.status = { ...CONNECTED, syncing: true };
    h.mode = { refuse: true, status: 400, body: { error: 'busy', code: 'busy' } };
    CHANGES['check now'].press(h);
    await h.settle();
    assert.strictEqual(h.alerts(), '');
    assert.ok(CHANGES['check now'].done(h));
    h.dispose();
  });

  await test('a replaced key without a new date can\'t be read back, so a lost reply is unconfirmed and the key stays typed', async () => {
    const h = await garminPage(manifestDir, { ...CONNECTED, key_expires_on: '2027-06-01' });
    act(h, 'replace').click();
    h.mode = 'commit-no-answer';
    h.type('#garminKeyInput', 'key_two');
    h.type('#garminExpiresInput', '2027-06-01');
    act(h, 'connect').click();
    await h.settle();
    assert.strictEqual(h.made.length, 1);
    assert.strictEqual(h.alerts(), h.unsettled('unconfirmed'));
    assert.strictEqual(h.root.querySelector('#garminKeyInput').value, 'key_two');
    h.dispose();
  });

  await test('a replaced key that is answered as busy may be saved, unless a check was running before it went or its date would show it', async () => {
    for (const [syncing, date, sure] of [[false, '2027-06-01', false], [true, '2027-06-01', true], [false, '2027-09-01', true]]) {
      const h = await garminPage(manifestDir, { ...CONNECTED, key_expires_on: '2027-06-01' });
      act(h, 'replace').click();
      h.status = { ...h.status, syncing };
      h.mode = { refuse: true, status: 400, body: { error: 'because busy', code: 'busy' } };
      h.type('#garminKeyInput', 'key_two');
      h.type('#garminExpiresInput', date);
      act(h, 'connect').click();
      await h.settle();
      assert.strictEqual(h.alerts(), sure ? 'because busy' : h.unsettled('unconfirmed'), date);
      assert.strictEqual(h.root.querySelector('#garminKeyInput').value, 'key_two');
      h.dispose();
    }
  });

  await test('a facet answer that another window already gave is told as given', async () => {
    const h = await garminPage(manifestDir, CONNECTED, ASK);
    h.facet = { state: 'chosen', facet: 'body' };
    h.mode = { refuse: true, status: 409, body: { error: 'offer changed', reason_code: 'body_facet_offer_changed' } };
    act(h, 'facet-yes').click();
    await h.settle();
    assert.ok(!h.root.querySelector('[data-garmin-facet-offer]'));
    assert.strictEqual(h.alerts(), '');
    h.dispose();
  });

  await test('a run that was already gone is told in the journal\'s words, and not as moved: it can be erased', async () => {
    const h = await garminPage(manifestDir, CONNECTED);
    await trashRun(h);
    h.status = { ...CONNECTED, runs: [] };
    h.mode = { refuse: true, status: 404, body: { error: 'it isn\'t in your journal', code: 'not_found' } };
    confirmModal(h);
    await h.settle();
    assert.ok(!h.root.querySelector('[data-garmin-trash-run]'));
    assert.ok(receipt(h).includes('it isn\'t in your journal'));
    assert.ok(!h.root.querySelector('[data-garmin-receipt]').querySelector('a'));
    h.dispose();
  });

  await test('a run held by an import that is running gives the journal\'s reason', async () => {
    const h = await garminPage(manifestDir, CONNECTED);
    await trashRun(h);
    h.mode = { refuse: true, status: 409, body: { error: 'an import has it', code: 'importing', key: 'importing' } };
    confirmModal(h);
    await h.settle();
    assert.ok(receipt(h).includes('an import has it'));
    assert.ok(h.root.querySelector('[data-garmin-trash-run]'));
    // It can say so after it has moved the run too.
    h.mode = { status: 409, body: { error: 'an import has it', code: 'importing', key: 'importing' } };
    await trashRun(h);
    confirmModal(h);
    await h.settle();
    assert.ok(!receipt(h).includes('an import has it'));
    assert.ok(!h.root.querySelector('[data-garmin-trash-run]'));
    h.dispose();
  });

  await test('a trash that failed part-way is unconfirmed, not refused', async () => {
    const h = await garminPage(manifestDir, CONNECTED);
    await trashRun(h);
    h.mode = { refuse: true, status: 409, body: { error: 'stopped half way', code: 'other', key: 'other' } };
    confirmModal(h);
    await h.settle();
    assert.ok(receipt(h).includes(h.unsettled('unconfirmed')));
    h.dispose();
  });

  await test('a recovery the journal answers as failed is told as failed, unless the run is back', async () => {
    for (const back of [false, true]) {
      const h = await CHANGES['recover a run'].open();
      h.mode = { refuse: true, status: 200, body: { done: [], failed: [{ id: 'trash-99' }] } };
      if (back) h.status = CONNECTED;
      act(h, 'recover-run').click();
      await h.settle();
      const key = back ? 'journal.window.settings.garmin.runs.receipt.recovered' : 'journal.window.settings.garmin.runs.receipt.recover.failed';
      assert.ok(receipt(h).startsWith(h.t(key)));
      h.dispose();
    }
  });

  await test('an offer whose first read got no answer is asked again, and one on screen stays', async () => {
    const h = await garminPage(manifestDir, { ...CONNECTED, syncing: true, last_sync: null }, ASK);
    assert.ok(h.root.querySelector('[data-garmin-facet-offer]'));
    h.dispose();
    const missed = makeHarness(manifestDir, (url) => ({ body: url === GARMIN_FACET
      ? { offer: ASK, facets: [{ name: 'body', title: 'Body' }], copy: { heading: 'Body facet' } }
      : { ...CONNECTED, syncing: true } }));
    missed.readFails = (call) => call.url === GARMIN_FACET;
    await missed.advance(6000);
    assert.ok(!missed.root.querySelector('[data-garmin-facet-offer]'));
    missed.readFails = false;
    await missed.advance(8000);
    assert.ok(missed.root.querySelector('[data-garmin-facet-offer]'));
    missed.dispose();
  });

  await test('a read without an answer leaves what is drawn and typed, and the poll goes on after it', async () => {
    const h = await garminPage(manifestDir, { ...CONNECTED, syncing: true });
    act(h, 'replace').click();
    const input = h.type('#garminKeyInput', 'key_half');
    h.readFails = true;
    await h.advance(30000);
    h.setHidden(true);
    h.setHidden(false);
    await h.advance(8000);
    assert.ok(h.root.querySelector('#garminKeyInput') === input);
    assert.strictEqual(input.value, 'key_half');
    h.readFails = false;
    await h.advance(8000);
    const before = h.reads().length;
    await h.advance(4000);
    assert.strictEqual(h.reads().length, before + 2);
    h.setLink(false);
    await h.advance(20000);
    assert.strictEqual(h.reads().length, before + 2, 'nothing is read without a link');
    h.setLink(true);
    await h.settle();
    assert.strictEqual(h.reads().length, before + 3, 'one read on return');
    h.dispose();
  });

  await test('reads slower than the poll are drawn, and never pile up', async () => {
    const h = await garminPage(manifestDir, { ...CONNECTED, syncing: true });
    h.readTakes = 5000;
    await h.advance(8000);
    h.status = { ...h.status, connected: false, syncing: false };
    await h.advance(12000);
    assert.ok(h.root.querySelector('#garminKeyInput'));
    assert.strictEqual(h.atOnce, 1);
    h.dispose();
  });

  await test('a first load that failed and was tried again counts as loaded', async () => {
    const h = makeHarness(manifestDir, (url) => ({ body: url === GARMIN_FACET ? { offer: { state: 'declined', facet: null } } : CONNECTED }));
    h.readFails = 500;
    await h.settle();
    assert.strictEqual(h.win.SolViews.current().state, 'error');
    h.readFails = false;
    act(h, 'retry-load').click();
    await h.settle();
    assert.strictEqual(h.win.SolViews.current().state, 'content');
    h.dispose();
  });

  return cases;
};
