// SPDX-License-Identifier: AGPL-3.0-only
// Copyright (c) 2026 sol pbc

// End-to-end DOM tests for `/app/sources/granola` running on `SolSelectiveSync`.

const assert = require('assert');
const harness = require('./source_detail_harness.js');

const GRANOLA = '/app/settings/api/granola';
const GRANOLA_SYNC = '/app/settings/api/granola/sync';

// A check the journal made by itself since.
const LATER = '2026-12-01T11:55:00Z';

let cases = 0;
async function test(name, fn) {
  try {
    await fn();
    cases += 1;
  } catch (error) {
    error.message = `granola_source_dom: ${name}: ${error.message}`;
    throw error;
  }
}

const makeHarness = (dir, handler) => harness(dir, handler, 'granola', 'granola_source.js');

const NOTHING = { connected: false, syncing: false, meetings: 0, last_sync: null, last_added: null, attention: null, attention_code: null };
const CONNECTED = { ...NOTHING, connected: true, meetings: 5, last_sync: '2026-11-25T21:00:00Z', last_added: '2026-11-25T20:00:00Z' };

// A journal that keeps the connection and makes what it is asked.
function granolaPage(dir, status) {
  const h = makeHarness(dir, (url, method, body) => {
    if (method === 'GET') return { body: h.status };
    if (url === GRANOLA_SYNC) h.status = { ...h.status, syncing: true };
    else if (method === 'DELETE') h.status = { ...h.status, connected: false, syncing: false };
    else {
      h.key = body.api_key;
      h.status = { ...h.status, connected: true, syncing: true, attention: null, attention_code: null };
    }
    return { body: { success: true } };
  });
  h.status = status;
  return h;
}

const act = (h, name) => h.root.querySelector(`[data-granola-action="${name}"]`);
const shownState = (h) => h.root.querySelector('.ss-pill').getAttribute('data-state');
const locked = (h) => h.root.querySelectorAll('[aria-disabled="true"], [disabled]').length;

module.exports = async function granolaSourceCases(manifestDir) {
  await test('ready state validates empty key, connects, refreshes badges, and lands focus on check now', async () => {
    let status = { connected: false, syncing: false, meetings: 0, last_sync: null, last_added: null, attention: null, attention_code: null };
    const h = makeHarness(manifestDir, (url, method, body) => {
      if (url === GRANOLA && method === 'POST') {
        assert.strictEqual(body.api_key, 'grn_valid_123');
        status = { connected: true, syncing: false, meetings: 3, last_sync: '2026-11-25T21:00:00Z', last_added: '2026-11-25T20:00:00Z', attention: null, attention_code: null };
        return { status: 200, body: { ok: true } };
      }
      return { status: 200, body: status };
    });
    await h.settle();
    assert.deepStrictEqual(h.ready, ['content']);
    assert.strictEqual(h.root.querySelector('.ss-pill').getAttribute('data-state'), 'ready_to_set_up');

    // Empty submit stays inline without POST.
    h.root.querySelector('[data-granola-action="connect"]').click();
    await h.settle();
    assert.strictEqual(h.calls.filter((c) => c.method === 'POST').length, 0);
    assert.ok(h.root.querySelector('#granolaKeyError'));

    // Valid key connects and notifies shell badges.
    const input = h.root.querySelector('#granolaKeyInput');
    input.value = 'grn_valid_123';
    input.fire({ type: 'input' });
    h.root.querySelector('[data-granola-action="connect"]').click();
    await h.settle();
    assert.strictEqual(h.calls.filter((c) => c.url === GRANOLA && c.method === 'POST').length, 1);
    assert.strictEqual(h.root.querySelector('.ss-pill').getAttribute('data-state'), 'on');
    assert.ok(h.badgeRefreshes() >= 1, 'badge refresh fired after connect');
    assert.strictEqual(h.doc.activeElement.getAttribute('data-focus-id'), 'granola-check');
    h.dispose();
  });

  await test('check now polls without clobbering DOM when unchanged and notifies badges when sync finishes', async () => {
    let status = { connected: true, syncing: false, meetings: 5, last_sync: '2026-11-25T21:00:00Z', last_added: '2026-11-25T20:00:00Z', attention: null, attention_code: null };
    const h = makeHarness(manifestDir, (url, method) => {
      if (url === GRANOLA_SYNC && method === 'POST') {
        status = { ...status, syncing: true };
        return { status: 202, body: { ok: true } };
      }
      return { status: 200, body: status };
    });
    await h.settle();
    h.root.querySelector('[data-granola-action="check"]').click();
    await h.settle();

    const checkBtnBefore = h.root.querySelector('[data-granola-action="check"]');
    checkBtnBefore.focus();
    // Poll with identical snapshot must not rebuild DOM or drop node identity.
    const readsBefore = h.reads().length;
    await h.advance(2000);
    assert.strictEqual(h.reads().length, readsBefore + 1, 'polled while syncing');
    const checkBtnAfter = h.root.querySelector('[data-granola-action="check"]');
    assert.ok(checkBtnBefore === checkBtnAfter, 'unchanged poll keeps exact DOM node');
    assert.ok(h.doc.activeElement === checkBtnBefore, 'unchanged poll keeps focus');

    // Sync completes -> badges refreshed and polling stops.
    const badgesBefore = h.badgeRefreshes();
    status = { ...status, syncing: false, meetings: 6 };
    await h.advance(2000);
    const readsAtEnd = h.reads().length;
    await h.advance(60000);
    assert.strictEqual(h.reads().length, readsAtEnd, 'polling stops once syncing finishes');
    assert.ok(h.badgeRefreshes() > badgesBefore, 'badges refreshed on sync completion');
    h.dispose();
  });

  await test('key attention auto-opens key form without check now, and disconnect modal keeps meetings in off state', async () => {
    let status = { connected: true, syncing: false, meetings: 4, last_sync: null, last_added: null, attention: 'revoked', attention_code: 'key' };
    const h = makeHarness(manifestDir, (url, method) => {
      if (url === GRANOLA && method === 'DELETE') {
        status = { connected: false, syncing: false, meetings: 4, last_sync: null, last_added: null, attention: null, attention_code: null };
        return { status: 200, body: { ok: true } };
      }
      return { status: 200, body: status };
    });
    await h.settle();
    assert.strictEqual(h.root.querySelector('.ss-pill').getAttribute('data-state'), 'needs_attention');
    assert.ok(h.root.querySelector('[data-granola-key-form]'), 'key fault auto-opens key form');
    assert.ok(!h.root.querySelector('[data-granola-action="check"]'), 'key fault hides check now');

    // Disconnect via confirmation modal.
    h.root.querySelector('[data-granola-action="disconnect"]').click();
    await h.settle();
    const modal = h.root.querySelector('[data-modal="disconnect-granola"]');
    assert.ok(modal, 'disconnect confirm modal opens');
    modal.querySelector('[data-modal-confirm]').click();
    await h.settle();
    assert.strictEqual(h.calls.filter((c) => c.url === GRANOLA && c.method === 'DELETE').length, 1);
    assert.strictEqual(h.root.querySelector('.ss-pill').getAttribute('data-state'), 'off');
    assert.ok(h.badgeRefreshes() >= 1, 'badges refreshed on disconnect');
    h.dispose();
  });

  await test('initial status error renders retry control and recovers cleanly', async () => {
    let fail = true;
    const h = makeHarness(manifestDir, () => {
      if (fail) return { status: 503, body: { error: 'down' } };
      return { status: 200, body: { connected: false, syncing: false, meetings: 0 } };
    });
    await h.advance(10000);
    assert.deepStrictEqual(h.ready, ['error']);
    const retry = h.root.querySelector('[data-granola-action="retry-load"]');
    assert.notStrictEqual(retry, null);
    fail = false;
    retry.click();
    await h.settle();
    assert.strictEqual(h.root.querySelector('.ss-pill').getAttribute('data-state'), 'ready_to_set_up');
    h.dispose();
  });

  await test('check now refusal surfaces inline error instead of failing silently', async () => {
    const h = makeHarness(manifestDir, (url, method) => {
      if (url === GRANOLA_SYNC && method === 'POST') {
        return { status: 400, body: { error: 'sync busy right now', code: 'busy' } };
      }
      return {
        status: 200,
        body: { connected: true, syncing: false, meetings: 3, last_sync: '2026-11-25T21:00:00Z', last_added: null, attention: null, attention_code: null },
      };
    });
    await h.settle();
    h.root.querySelector('[data-granola-action="check"]').click();
    await h.settle();
    assert.ok(h.root.textContent.includes('sync busy right now'));
    h.dispose();
  });

  await test('open disconnect modal survives changed sync poll and flushes deferred repaint on cancel', async () => {
    let status = { connected: true, syncing: true, meetings: 5, last_sync: '2026-11-25T21:00:00Z', last_added: '2026-11-25T20:00:00Z', attention: null, attention_code: null };
    const h = makeHarness(manifestDir, () => ({ status: 200, body: status }));
    await h.settle();

    h.root.querySelector('[data-granola-action="disconnect"]').click();
    await h.settle();
    assert.ok(h.root.querySelector('[data-modal="disconnect-granola"]'));

    // Sync poll returns changed state while modal is open: modal must stay open.
    status = { ...status, syncing: false, meetings: 9 };
    await h.advance(2000);
    assert.ok(h.root.querySelector('[data-modal="disconnect-granola"]'), 'changed sync poll does not clobber open modal');

    // Closing modal flushes deferred repaint with updated count.
    h.root.querySelector('[data-modal="disconnect-granola"]').querySelector('[data-modal-cancel]').click();
    await h.settle();
    assert.ok(!h.root.querySelector('[data-modal="disconnect-granola"]'));
    assert.ok(h.root.textContent.includes('9'), 'deferred repaint flushed on modal cancel');
    h.dispose();
  });

  const from = (status) => async () => {
    const h = granolaPage(manifestDir, status);
    await h.settle();
    return h;
  };
  const CHANGES = {
    connect: {
      open: from(NOTHING),
      press(h) {
        if (!act(h, 'connect')) return;
        h.type('#granolaKeyInput', 'grn_one');
        act(h, 'connect').click();
      },
      done: (h) => h.root.querySelector('#granolaKeyInput') === null && shownState(h) === 'setting_up',
      kept: (h) => assert.strictEqual(h.root.querySelector('#granolaKeyInput').value, 'grn_one'),
      // It can fail after the key is kept, and a second copy of it meets the
      // check the first one began.
      after: ['storage', 'busy'].map((code) => ({ status: 400, body: { error: code, code } })),
      elsewhere: (h) => { h.status = { ...h.status, connected: true }; },
      refusal: { status: 400, body: { error: 'because of that', code: 'key' }, says: () => 'because of that' },
    },
    'check now': {
      open: from(CONNECTED),
      press: (h) => act(h, 'check').click(),
      done: (h) => act(h, 'check').getAttribute('aria-busy') === 'true' && h.root.textContent.includes(h.t('journal.window.settings.granola.checking.now')),
      elsewhere: (h) => { h.status = { ...h.status, last_sync: LATER }; },
      anew: true,
      joins: true,
      refusal: { status: 503, body: { error: 'because of that', code: 'unavailable' }, says: () => 'because of that' },
    },
    disconnect: {
      open: from(CONNECTED),
      press(h) {
        act(h, 'disconnect').click();
        h.root.querySelector('[data-modal-confirm]').click();
      },
      done: (h) => shownState(h) === 'off',
      undone: (h) => { h.status = { ...CONNECTED }; },
      // The key is gone by then.
      after: ['busy', 'storage'].map((code) => ({ status: 400, body: { error: code, code } })),
    },
  };
  await harness.lostReplies(test, CHANGES);
  await harness.lateBeforeDisconnect(test, CHANGES);
  const page = (status) => async () => {
    const h = granolaPage(manifestDir, { ...status });
    await h.settle();
    return h;
  };
  const nine = { elsewhere: (h) => { h.status = { ...h.status, meetings: 9 }; }, current: (h) => h.root.textContent.includes('9') };
  await harness.throughLock(test, {
    'a connected account': { open: page(CONNECTED), ...nine },
    'nothing connected yet': { open: page(NOTHING), elsewhere: (h) => { h.status = { ...CONNECTED }; }, current: (h) => Boolean(act(h, 'disconnect')) },
    'a key half typed': {
      open: page(CONNECTED),
      leave: (h) => { act(h, 'replace').click(); h.type('#granolaKeyInput', 'grn_half'); },
      there: (h) => h.root.querySelector('#granolaKeyInput')?.value === 'grn_half',
      ...nine,
    },
    'the question before a disconnect': {
      open: page(CONNECTED),
      leave: (h) => act(h, 'disconnect').click(),
      there: (h) => Boolean(h.root.querySelector('[data-modal-confirm]')),
      close: (h) => h.root.querySelector('[data-modal-cancel]').click(),
      ...nine,
    },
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

  await test('a key that landed after the check is settled: disconnecting it asks nothing', async () => {
    const h = await CHANGES.connect.open();
    h.mode = 'late';
    CHANGES.connect.press(h);
    await h.settle();
    await h.late.shift()();
    h.setHidden(true);
    h.setHidden(false);
    await h.settle();
    h.mode = 'ok';
    CHANGES.disconnect.press(h);
    await h.settle();
    assert.strictEqual(h.questions.length, 0);
    assert.strictEqual(shownState(h), 'ready_to_set_up');
    h.dispose();
  });

  for (const code of ['invalid_key', 'key', 'access', 'busy']) {
    await test(`a key refused with ${code} gives the journal's reason, reads ${code === 'busy' ? 'once' : 'nothing'} after it and keeps the key typed`, async () => {
      const h = granolaPage(manifestDir, NOTHING);
      await h.settle();
      // One read is right before the key goes.
      const before = h.reads().length + (code === 'busy' ? 2 : 1);
      h.mode = { refuse: true, status: 400, body: { error: `because ${code}`, code } };
      CHANGES.connect.press(h);
      act(h, 'connect').click();
      await h.settle();
      assert.strictEqual(h.alerts(), `because ${code}`);
      assert.strictEqual(h.sent.length, 1);
      assert.strictEqual(h.reads().length, before);
      assert.strictEqual(h.root.querySelector('#granolaKeyInput').value, 'grn_one');
      h.dispose();
    });
  }

  await test('a check refused because one is running shows that one, not an error', async () => {
    const h = granolaPage(manifestDir, CONNECTED);
    await h.settle();
    h.status = { ...CONNECTED, syncing: true };
    h.mode = { refuse: true, status: 400, body: { error: 'busy', code: 'busy' } };
    CHANGES['check now'].press(h);
    await h.settle();
    assert.strictEqual(h.alerts(), '');
    assert.ok(CHANGES['check now'].done(h));
    h.dispose();
  });

  await test('a replaced key can\'t be read back, so a lost reply is unconfirmed and the key stays typed', async () => {
    const h = granolaPage(manifestDir, CONNECTED);
    await h.settle();
    act(h, 'replace').click();
    h.mode = 'commit-no-answer';
    CHANGES.connect.press(h);
    await h.settle();
    assert.strictEqual(h.made.length, 1);
    assert.strictEqual(h.alerts(), h.unsettled('unconfirmed'));
    assert.strictEqual(h.root.querySelector('#granolaKeyInput').value, 'grn_one');
    assert.strictEqual(locked(h), 0);
    h.dispose();
  });

  await test('a replaced key that is answered as busy may be saved, unless a check was running before it went', async () => {
    for (const syncing of [false, true]) {
      const h = granolaPage(manifestDir, CONNECTED);
      await h.settle();
      act(h, 'replace').click();
      h.status = { ...CONNECTED, syncing };
      h.mode = { refuse: true, status: 400, body: { error: 'because busy', code: 'busy' } };
      CHANGES.connect.press(h);
      await h.settle();
      assert.strictEqual(h.alerts(), syncing ? 'because busy' : h.unsettled('unconfirmed'));
      assert.strictEqual(h.root.querySelector('#granolaKeyInput').value, 'grn_one');
      h.dispose();
    }
    // Nor can it tell when it couldn't look before.
    const h = granolaPage(manifestDir, CONNECTED);
    await h.settle();
    act(h, 'replace').click();
    h.readFails = 500;
    h.mode = { refuse: true, status: 400, body: { error: 'because busy', code: 'busy' } };
    CHANGES.connect.press(h);
    await h.advance(8000);
    assert.strictEqual(h.alerts(), h.unsettled('unconfirmed'));
    h.dispose();
  });

  await test('a reply that comes after the page gave up on it is taken over', async () => {
    const h = granolaPage(manifestDir, CONNECTED);
    await h.settle();
    act(h, 'replace').click();
    h.mode = 'hold';
    CHANGES.connect.press(h);
    await h.advance(61000);
    assert.strictEqual(h.alerts(), h.unsettled('unconfirmed'));
    h.held.shift()();
    await h.settle();
    assert.strictEqual(h.alerts(), '');
    assert.ok(!h.root.querySelector('#granolaKeyInput'));
    h.dispose();
  });

  await test('a read without an answer leaves what is drawn and typed', async () => {
    const h = granolaPage(manifestDir, CONNECTED);
    await h.settle();
    act(h, 'replace').click();
    const input = h.type('#granolaKeyInput', 'grn_half');
    h.readFails = true;
    h.setHidden(true);
    h.setHidden(false);
    await h.advance(20000);
    assert.ok(h.root.querySelector('#granolaKeyInput') === input);
    assert.strictEqual(input.value, 'grn_half');
    h.dispose();
  });

  await test('a key typed while another is on its way stays typed', async () => {
    const h = granolaPage(manifestDir, NOTHING);
    await h.settle();
    h.mode = 'hold';
    CHANGES.connect.press(h);
    await h.settle();
    h.type('#granolaKeyInput', 'grn_two');
    h.held.shift()();
    await h.settle();
    assert.strictEqual(h.key, 'grn_one');
    assert.strictEqual(shownState(h), 'setting_up');
    assert.strictEqual(h.root.querySelector('#granolaKeyInput').value, 'grn_two');
    h.dispose();
  });

  await test('a poll answered with what was true before a change doesn\'t undo it', async () => {
    let answerPoll = null;
    let status = { ...CONNECTED, syncing: true };
    let polling = false;
    const h = makeHarness(manifestDir, (url, method) => {
      if (method === 'DELETE') status = { ...CONNECTED, connected: false };
      if (method !== 'GET' || !polling) return { body: status };
      polling = false;
      const old = status;
      return new Promise((resolve) => { answerPoll = () => resolve({ body: old }); });
    });
    await h.settle();
    polling = true;
    await h.advance(2000);
    CHANGES.disconnect.press(h);
    await h.settle();
    assert.strictEqual(shownState(h), 'off');
    answerPoll();
    await h.settle();
    assert.strictEqual(shownState(h), 'off');
    h.dispose();
  });

  await test('a first load that failed and was tried again counts as loaded', async () => {
    const h = granolaPage(manifestDir, CONNECTED);
    h.readFails = 500;
    await h.settle();
    assert.strictEqual(h.win.SolViews.current().state, 'error');
    h.readFails = false;
    act(h, 'retry-load').click();
    await h.settle();
    assert.strictEqual(h.win.SolViews.current().state, 'content');
    h.dispose();
  });

  await test('reads slower than the poll are drawn, and never pile up', async () => {
    const h = granolaPage(manifestDir, { ...CONNECTED, syncing: true });
    await h.settle();
    h.readTakes = 5000;
    await h.advance(8000);
    h.status = { ...h.status, syncing: false };
    await h.advance(12000);
    assert.strictEqual(shownState(h), 'on');
    assert.ok(!act(h, 'check').disabled);
    assert.strictEqual(h.atOnce, 1);
    h.dispose();
  });

  await test('the poll outlives missed reads, rests while hidden, and reads once on return', async () => {
    const h = granolaPage(manifestDir, { ...CONNECTED, syncing: true });
    await h.settle();
    h.readFails = true;
    await h.advance(30000);
    h.readFails = false;
    await h.advance(10000);
    let before = h.reads().length;
    await h.advance(4000);
    assert.strictEqual(h.reads().length, before + 2);
    h.setHidden(true);
    before = h.reads().length;
    await h.advance(20000);
    assert.strictEqual(h.reads().length, before, 'nothing is read while hidden');
    h.setHidden(false);
    await h.settle();
    assert.strictEqual(h.reads().length, before + 1, 'one read on return');
    h.setLink(false);
    await h.advance(20000);
    assert.strictEqual(h.reads().length, before + 1, 'nothing is read without a link');
    h.dispose();
  });

  return cases;
};
