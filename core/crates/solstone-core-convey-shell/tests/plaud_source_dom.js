// SPDX-License-Identifier: AGPL-3.0-only
// Copyright (c) 2026 sol pbc

// End-to-end DOM tests for `/app/sources/plaud` running on `SolSelectiveSync`
// with the real `SolExternalNavigation` and `SolOAuthBroker`.

const assert = require('assert');
const harness = require('./source_detail_harness.js');

const PLAUD = '/app/settings/api/plaud';
const PLAUD_SYNC = '/app/settings/api/plaud/sync';
const PLAUD_SIGNIN = '/app/settings/api/plaud/sign-in';
const SYNC_PREFS = '/app/settings/api/sync';
const KEEP_ORIGINALS = '/app/import/api/keep-originals';

// A check the journal made by itself since.
const LATER = '2026-12-01T11:55:00Z';

let cases = 0;
async function test(name, fn) {
  try {
    await fn();
    cases += 1;
  } catch (error) {
    error.message = `plaud_source_dom: ${name}: ${error.message}`;
    throw error;
  }
}

const AUTH = {
  version: 2, capability: 'solstoneJournalHost',
  prepare: 'auth.prepare', prepared: 'auth.prepared', authorize: 'auth.authorize',
  result: 'auth.result', cancel: 'auth.cancel', unsupported: 'auth.unsupported',
};
const makeHarness = (dir, handler, { origin = 'http://127.0.0.1:5015', journalHost } = {}) => harness(dir, handler, 'plaud', 'plaud_source.js', {
  origin,
  scripts: ['external-navigation.js', 'oauth-broker.js'],
  window: { solstoneAuthContract: AUTH, ...(journalHost ? { solstoneJournalHost: journalHost } : {}) },
});

const REMOTE = { origin: 'https://remote.journal.example' };
const CALLBACK = 'http://127.0.0.1:43210/auth/callback?code=pasted&state=st-1';
const NOTHING = { connected: false, account_label: null, enabled: false, syncing: false, recordings: 0, last_sync: null, last_added: null, attention: null, attention_code: null };
const CONNECTED = { ...NOTHING, connected: true, account_label: 'Alex Rivera', enabled: true, recordings: 4, last_sync: '2026-11-25T21:00:00Z' };

// A journal that keeps the connection, both settings and one sign-in attempt.
async function plaudPage(dir, status, opts) {
  const h = makeHarness(dir, (url, method, body) => {
    const attempt = h.attempt;
    if (url === SYNC_PREFS) {
      if (method === 'PUT') h.status = { ...h.status, enabled: body.plaud.enabled };
      return { body: { plaud: { available: h.status.connected, enabled: h.status.enabled } } };
    }
    if (url === KEEP_ORIGINALS) {
      if (method === 'PUT') h.keep = body.keep;
      return { body: { keep_originals: { plaud: h.keep } } };
    }
    if (url === PLAUD_SYNC) h.status = { ...h.status, syncing: true };
    else if (url === PLAUD_SIGNIN && method === 'POST') {
      h.attempt = {
        id: `att-${h.sent.length}`, state: 'pending', mode: body.redirect_uri ? 'paste' : (opts === REMOTE ? 'paste' : 'loopback'),
        redirect_uri: body.redirect_uri || 'http://127.0.0.1:43210/auth/callback',
      };
      return { body: { attempt_id: h.attempt.id, authorize_url: `https://auth.plaud.test/go?state=st-1`, expected_state: 'st-1', redirect_uri: h.attempt.redirect_uri } };
    } else if (url === PLAUD_SIGNIN) attempt.state = 'cancelled';
    else if (url.endsWith('/finish')) {
      if (!body.callback_url.includes('state=st-1')) return { status: 400, body: { error: 'not this sign-in', code: 'callback_invalid' } };
      attempt.state = 'signed_in';
      h.status = { ...h.status, connected: true, enabled: true, account_label: 'Alex Rivera', attention: null, attention_code: null };
      return { body: { success: true, account_label: 'Alex Rivera' } };
    } else if (url.startsWith(PLAUD_SIGNIN)) return { body: { state: attempt.state, reason: attempt.reason, account_label: null, error: attempt.error || null } };
    else if (method === 'DELETE') h.status = { ...h.status, connected: false, enabled: false, syncing: false, account_label: null };
    else {
      const pending = attempt && attempt.state === 'pending'
        ? { pending_setup: { attempt_id: attempt.id, authorize_url: 'https://auth.plaud.test/go?state=st-1', redirect_uri: attempt.redirect_uri, mode: attempt.mode } } : {};
      return { body: { ...h.status, ...pending } };
    }
    return { body: { success: true } };
  }, opts);
  h.status = status;
  h.keep = false;
  h.attempt = opts && opts.attempt;
  await h.settle();
  return h;
}

const act = (h, name) => h.root.querySelector(`[data-plaud-action="${name}"]`);
const shownState = (h) => h.root.querySelector('.ss-pill').getAttribute('data-state');
const waiting = (h) => Boolean(h.root.querySelector('[data-plaud-pending]'));
const attemptReads = (h) => h.reads().filter((call) => call.url.startsWith(PLAUD_SIGNIN + '/')).length;
function flip(h, id, to) {
  const input = h.root.querySelector(id);
  if (input.disabled) return;
  input.checked = to;
  input.fire({ type: 'change' });
}

module.exports = async function plaudSourceCases(manifestDir) {
  await test('native_broker sign-in runs first when solstoneJournalHost is present and shows nickname', async () => {
    let status = { connected: false, account_label: null, enabled: false, syncing: false, recordings: 0, last_sync: null, last_added: null, attention: null, attention_code: null };
    const brokerMessages = [];
    const journalHost = {
      version: 2,
      types: ['auth.prepare', 'auth.authorize', 'auth.cancel'],
      async send(msg) {
        brokerMessages.push(msg);
        if (msg.type === 'auth.prepare') {
          return { type: 'auth.prepared', id: msg.id, outcome: 'ready', session_id: 'sess-1', mode: 'loopback', redirect_uri: 'http://127.0.0.1:49999/auth/callback' };
        }
        if (msg.type === 'auth.authorize') {
          return { type: 'auth.result', id: msg.id, outcome: 'callback', callback_url: 'http://127.0.0.1:49999/auth/callback?code=c1&state=st-1' };
        }
        return { type: 'auth.cancelled', id: msg.id };
      },
    };
    const h = makeHarness(manifestDir, (url, method, body) => {
      if (url === PLAUD && method === 'GET') return { status: 200, body: status };
      if (url === SYNC_PREFS) return { status: 200, body: { plaud: { available: true, enabled: true } } };
      if (url === KEEP_ORIGINALS) return { status: 200, body: { keep_originals: { plaud: false } } };
      if (url === PLAUD_SIGNIN && method === 'POST') {
        assert.strictEqual(body.redirect_uri, 'http://127.0.0.1:49999/auth/callback');
        return { status: 200, body: { attempt_id: 'att-1', authorize_url: 'https://auth.plaud.test/go', expected_state: 'st-1', redirect_uri: body.redirect_uri } };
      }
      if (url === `${PLAUD_SIGNIN}/att-1/finish` && method === 'POST') {
        assert.strictEqual(body.callback_url, 'http://127.0.0.1:49999/auth/callback?code=c1&state=st-1');
        status = { ...status, connected: true, enabled: true, account_label: 'Alex Rivera' };
        return { status: 200, body: { connected: true, account_label: 'Alex Rivera' } };
      }
      return { status: 200, body: {} };
    }, { journalHost });
    await h.settle();
    h.root.querySelector('[data-plaud-action="sign-in"]').click();
    await h.settle();
    assert.strictEqual(brokerMessages.map((m) => m.type).join(','), 'auth.prepare,auth.authorize');
    assert.strictEqual(h.root.querySelector('.ss-pill').getAttribute('data-state'), 'on');
    assert.ok(h.root.textContent.includes('Alex Rivera'));
    assert.ok(h.badgeRefreshes() >= 1);
    h.dispose();
  });

  await test('cancel sends DELETE on active sign-in, while dispose during pending does not cancel server attempt', async () => {
    let status = { connected: false, account_label: null, enabled: false, syncing: false, recordings: 0 };
    let attempt = { state: 'pending' };
    const h = makeHarness(manifestDir, (url, method) => {
      if (url === PLAUD) return { status: 200, body: status };
      if (url === SYNC_PREFS) return { status: 200, body: { plaud: { available: true, enabled: false } } };
      if (url === KEEP_ORIGINALS) return { status: 200, body: { keep_originals: { plaud: false } } };
      if (url === PLAUD_SIGNIN && method === 'POST') {
        return { status: 200, body: { attempt_id: 'att-loop', authorize_url: 'https://auth.plaud.test/loop', expected_state: 'st-loop', redirect_uri: 'http://127.0.0.1:5015/cb' } };
      }
      if (url === PLAUD_SIGNIN && method === 'DELETE') return { status: 200, body: { success: true } };
      if (url === `${PLAUD_SIGNIN}/att-loop` && method === 'GET') return { status: 200, body: attempt };
      return { status: 200, body: {} };
    }, { origin: 'http://127.0.0.1:5015' });
    await h.settle();
    h.root.querySelector('[data-plaud-action="sign-in"]').click();
    await h.settle();
    assert.deepStrictEqual(h.opened, ['https://auth.plaud.test/loop']);
    assert.ok(h.root.querySelector('[data-plaud-pending]'));

    // Explicit Cancel sends DELETE /app/settings/api/plaud/sign-in.
    h.root.querySelector('[data-plaud-action="cancel-sign-in"]').click();
    await h.settle();
    assert.strictEqual(h.calls.filter((c) => c.url === PLAUD_SIGNIN && c.method === 'DELETE').length, 1);

    // Loopback poll completion works cleanly on next start, and dispose during pending does NOT send DELETE.
    h.root.querySelector('[data-plaud-action="sign-in"]').click();
    await h.settle();
    h.dispose();
    await h.settle();
    assert.strictEqual(h.calls.filter((c) => c.url === PLAUD_SIGNIN && c.method === 'DELETE').length, 1);

    // Separate harness verifying loopback poll -> signed_in transitions cleanly.
    const h2 = makeHarness(manifestDir, (url, method) => {
      if (url === PLAUD) return { status: 200, body: status };
      if (url === SYNC_PREFS) return { status: 200, body: { plaud: { available: true, enabled: true } } };
      if (url === KEEP_ORIGINALS) return { status: 200, body: { keep_originals: { plaud: false } } };
      if (url === PLAUD_SIGNIN && method === 'POST') {
        return { status: 200, body: { attempt_id: 'att-loop2', authorize_url: 'https://auth.plaud.test/loop2', expected_state: 'st-2', redirect_uri: 'http://127.0.0.1:5015/cb' } };
      }
      if (url === `${PLAUD_SIGNIN}/att-loop2` && method === 'GET') return { status: 200, body: attempt };
      return { status: 200, body: {} };
    }, { origin: 'http://127.0.0.1:5015' });
    await h2.settle();
    h2.root.querySelector('[data-plaud-action="sign-in"]').click();
    await h2.settle();
    status = { connected: true, enabled: true, syncing: false, recordings: 0, account_label: 'Loopback User' };
    attempt = { state: 'signed_in', account_label: 'Loopback User' };
    await h2.advance(1500);
    assert.strictEqual(h2.root.querySelector('.ss-pill').getAttribute('data-state'), 'on');
    assert.ok(h2.root.textContent.includes('Loopback User'));
    h2.dispose();
  });

  await test('remote browser uses paste_url fallback and submits pasted callback URL', async () => {
    let status = { connected: false, syncing: false, recordings: 0, account_label: null };
    const h = makeHarness(manifestDir, (url, method, body) => {
      if (url === PLAUD) return { status: 200, body: status };
      if (url === SYNC_PREFS) return { status: 200, body: { plaud: { available: true, enabled: true } } };
      if (url === KEEP_ORIGINALS) return { status: 200, body: { keep_originals: { plaud: false } } };
      if (url === PLAUD_SIGNIN && method === 'POST') {
        return { status: 200, body: { attempt_id: 'att-paste', authorize_url: 'https://auth.plaud.test/paste', expected_state: 'st-1', redirect_uri: 'http://127.0.0.1:43210/auth/callback' } };
      }
      if (url === `${PLAUD_SIGNIN}/att-paste/finish` && method === 'POST') {
        assert.strictEqual(body.callback_url, 'http://127.0.0.1:43210/auth/callback?code=pasted&state=st-1');
        status = { connected: true, enabled: true, syncing: false, recordings: 0, account_label: 'Remote' };
        return { status: 200, body: { connected: true, account_label: 'Remote' } };
      }
      return { status: 200, body: { state: 'pending' } };
    }, { origin: 'https://remote.journal.example' });
    await h.settle();
    h.root.querySelector('[data-plaud-action="sign-in"]').click();
    await h.settle();
    const input = h.root.querySelector('#plaudPasteUrlInput');
    assert.ok(input, 'paste URL field shown for remote browser');
    input.value = 'http://127.0.0.1:43210/auth/callback?code=pasted&state=st-1';
    input.fire({ type: 'input' });
    h.root.querySelector('[data-plaud-action="paste-submit"]').click();
    await h.settle();
    assert.strictEqual(h.root.querySelector('.ss-pill').getAttribute('data-state'), 'on');
    assert.ok(h.badgeRefreshes() >= 1);
    h.dispose();
  });

  await test('hourly sync and keep originals toggles save via PUT and lock safely when partial prefs load fails', async () => {
    let syncEnabled = true;
    let keepOriginals = false;
    let failKeepLoad = true;
    const h = makeHarness(manifestDir, (url, method, body) => {
      if (url === PLAUD) {
        return { status: 200, body: { connected: true, enabled: syncEnabled, syncing: false, recordings: 5, account_label: 'Owner' } };
      }
      if (url === SYNC_PREFS && method === 'GET') {
        return { status: 200, body: { plaud: { available: true, enabled: syncEnabled } } };
      }
      if (url === SYNC_PREFS && method === 'PUT') {
        syncEnabled = Boolean(body.plaud && body.plaud.enabled);
        return { status: 200, body: { plaud: { available: true, enabled: syncEnabled } } };
      }
      if (url === KEEP_ORIGINALS && method === 'GET') {
        if (failKeepLoad) return { status: 503, body: { error: 'busy' } };
        return { status: 200, body: { keep_originals: { plaud: keepOriginals } } };
      }
      if (url === KEEP_ORIGINALS && method === 'PUT') {
        assert.strictEqual(body.source, 'plaud');
        keepOriginals = Boolean(body.keep);
        return { status: 200, body: { keep: keepOriginals } };
      }
      return { status: 200, body: {} };
    });
    await h.advance(10000);

    // Partial load failure: keep-originals toggle MUST be disabled (never interactive unchecked false).
    const keepToggleDisabled = h.root.querySelector('#plaudKeepOriginalsInput');
    const syncToggleHealthy = h.root.querySelector('#plaudSyncEnabledInput');
    assert.strictEqual(keepToggleDisabled.disabled, true, 'failed keep-originals load locks toggle disabled');
    assert.strictEqual(syncToggleHealthy.disabled, false, 'healthy hourly-sync toggle stays interactive');
    assert.ok(h.root.querySelector('[data-plaud-action="retry-prefs"]'), 'inline retry offered');

    // Retry prefs recovers keep-originals and unlocks it.
    failKeepLoad = false;
    h.root.querySelector('[data-plaud-action="retry-prefs"]').click();
    await h.settle();
    const keepToggle = h.root.querySelector('#plaudKeepOriginalsInput');
    assert.strictEqual(keepToggle.disabled, false);
    assert.strictEqual(keepToggle.checked, false);

    // Flip keep-originals ON -> sends PUT /app/import/api/keep-originals { source: 'plaud', keep: true }.
    keepToggle.checked = true;
    keepToggle.fire({ type: 'change' });
    await h.settle();
    assert.strictEqual(h.calls.filter((c) => c.url === KEEP_ORIGINALS && c.method === 'PUT').length, 1);
    assert.strictEqual(keepOriginals, true);

    // Flip hourly sync OFF -> sends PUT /app/settings/api/sync { plaud: { enabled: false } }.
    const syncToggle = h.root.querySelector('#plaudSyncEnabledInput');
    syncToggle.checked = false;
    syncToggle.fire({ type: 'change' });
    await h.settle();
    assert.strictEqual(h.calls.filter((c) => c.url === SYNC_PREFS && c.method === 'PUT').length, 1);
    assert.strictEqual(syncEnabled, false);
    h.dispose();
  });

  await test('action errors persist across status refresh, disconnect preserves recordings, and disconnected storage fault stays needs_attention', async () => {
    let status = { connected: true, enabled: true, syncing: false, recordings: 4, account_label: 'Owner', attention: null, attention_code: null };
    const h = makeHarness(manifestDir, (url, method) => {
      if (url === PLAUD && method === 'DELETE') {
        status = { connected: false, enabled: false, syncing: false, recordings: 4, account_label: null, attention: null, attention_code: null };
        return { status: 200, body: { ok: true } };
      }
      if (url === PLAUD_SYNC && method === 'POST') {
        return { status: 400, body: { error: 'already checking plaud', code: 'busy' } };
      }
      if (url === PLAUD) return { status: 200, body: status };
      if (url === SYNC_PREFS) return { status: 200, body: { plaud: { available: true, enabled: true } } };
      if (url === KEEP_ORIGINALS) return { status: 200, body: { keep_originals: { plaud: true } } };
      return { status: 200, body: {} };
    });
    await h.settle();
    assert.strictEqual(h.root.querySelector('#plaudKeepOriginalsInput').checked, true, 'keep_originals.plaud=true checks toggle');
    h.root.querySelector('[data-plaud-action="check"]').click();
    await h.settle();
    assert.ok(h.root.textContent.includes('already checking plaud'), 'action error stays visible after status refresh');

    // Disconnect via modal keeps 4 recordings in off state.
    h.root.querySelector('[data-plaud-action="disconnect"]').click();
    await h.settle();
    const modal = h.root.querySelector('[data-modal="disconnect-plaud"]');
    assert.ok(modal);
    modal.querySelector('[data-modal-confirm]').click();
    await h.settle();
    assert.strictEqual(h.root.querySelector('.ss-pill').getAttribute('data-state'), 'off');
    assert.ok(h.badgeRefreshes() >= 1);
    h.dispose();

    // Disconnected Plaud with attention_code 'storage' renders needs_attention (matching /api/shell/badges).
    const h2 = makeHarness(manifestDir, (url) => {
      if (url === PLAUD) {
        return { status: 200, body: { connected: false, enabled: false, syncing: false, recordings: 2, attention: 'disk full', attention_code: 'storage' } };
      }
      if (url === SYNC_PREFS) return { status: 200, body: { plaud: { available: true, enabled: false } } };
      if (url === KEEP_ORIGINALS) return { status: 200, body: { keep_originals: { plaud: false } } };
      return { status: 200, body: {} };
    });
    await h2.settle();
    assert.strictEqual(h2.root.querySelector('.ss-pill').getAttribute('data-state'), 'needs_attention');
    h2.dispose();

    // Disconnected Plaud with attention_code 'credentials_unreadable' falls back to dedicated credentials.unreadable key.
    const h3 = makeHarness(manifestDir, (url) => {
      if (url === PLAUD) {
        return { status: 200, body: { connected: false, enabled: false, syncing: false, recordings: 1, attention: null, attention_code: 'credentials_unreadable' } };
      }
      if (url === SYNC_PREFS) return { status: 200, body: { plaud: { available: true, enabled: false } } };
      if (url === KEEP_ORIGINALS) return { status: 200, body: { keep_originals: { plaud: false } } };
      return { status: 200, body: {} };
    });
    await h3.settle();
    assert.strictEqual(h3.root.querySelector('.ss-pill').getAttribute('data-state'), 'needs_attention');
    assert.ok(h3.root.textContent.includes(h3.win.JournalI18n.render('journal.window.settings.plaud.response.credentials.unreadable', [])));
    h3.dispose();
  });

  await test('open disconnect modal survives changed sync poll', async () => {
    let status = { connected: true, enabled: true, syncing: true, recordings: 4, account_label: 'Owner', attention: null, attention_code: null };
    const h = makeHarness(manifestDir, (url) => {
      if (url === PLAUD) return { status: 200, body: status };
      if (url === SYNC_PREFS) return { status: 200, body: { plaud: { available: true, enabled: true } } };
      if (url === KEEP_ORIGINALS) return { status: 200, body: { keep_originals: { plaud: false } } };
      return { status: 200, body: {} };
    });
    await h.settle();
    h.root.querySelector('[data-plaud-action="disconnect"]').click();
    await h.settle();
    assert.ok(h.root.querySelector('[data-modal="disconnect-plaud"]'));

    status = { ...status, syncing: false, recordings: 11 };
    await h.advance(2000);
    assert.ok(h.root.querySelector('[data-modal="disconnect-plaud"]'), 'changed sync poll does not clobber open plaud modal');

    h.root.querySelector('[data-modal="disconnect-plaud"]').querySelector('[data-modal-cancel]').click();
    await h.settle();
    assert.ok(!h.root.querySelector('[data-modal="disconnect-plaud"]'));
    assert.ok(h.root.textContent.includes('11'), 'deferred repaint flushed on modal cancel');
    h.dispose();
  });

  await test('resumes pending_setup on loadInitial (including reconnect while connected) and explicit cancel works without startSignIn controller', async () => {
    let pending = {
      attempt_id: 'att-resumed',
      authorize_url: 'https://auth.plaud.test/resumed',
      redirect_uri: 'http://127.0.0.1:41234/auth/callback',
      mode: 'loopback',
    };
    let failDelete = true;
    const h = makeHarness(manifestDir, (url, method) => {
      if (url === PLAUD && method === 'GET') {
        return {
          status: 200,
          body: {
            connected: true,
            enabled: true,
            syncing: false,
            recordings: 3,
            account_label: 'Alex',
            attention_code: 'auth',
            attention: 'sign in again',
            ...(pending ? { pending_setup: pending } : {}),
          },
        };
      }
      if (url === SYNC_PREFS) return { status: 200, body: { plaud: { available: true, enabled: true } } };
      if (url === KEEP_ORIGINALS) return { status: 200, body: { keep_originals: { plaud: false } } };
      if (url === `${PLAUD_SIGNIN}/att-resumed` && method === 'GET') {
        return { status: 200, body: { state: 'pending' } };
      }
      if (url === PLAUD_SIGNIN && method === 'DELETE') {
        if (failDelete) return { status: 503, body: { error: 'cancel unavailable' } };
        pending = null;
        return { status: 200, body: { success: true } };
      }
      return { status: 200, body: {} };
    });
    await h.settle();
    assert.strictEqual(h.root.querySelector('.ss-pill').getAttribute('data-state'), 'setting_up', 'resumed reconnect shows setting_up');
    assert.ok(h.root.querySelector('[data-plaud-pending]'), 'resumed pending panel rendered');
    await h.advance(3000);
    assert.strictEqual(attemptReads(h), 2, 'resumed loopback follows its attempt');

    // Failed explicit cancel keeps pending panel open and renders error.
    h.root.querySelector('[data-plaud-action="cancel-sign-in"]').click();
    await h.settle();
    assert.ok(h.root.querySelector('[data-plaud-pending]'), 'failed cancel keeps pending panel');
    assert.ok(h.root.textContent.includes(h.unsettled('unconfirmed')), 'a cancel nothing confirms says so');

    h.answers.push(true);
    // Successful explicit cancel clears pending panel and returns to reconnect view.
    failDelete = false;
    h.root.querySelector('[data-plaud-action="cancel-sign-in"]').click();
    await h.settle();
    assert.ok(!h.root.querySelector('[data-plaud-pending]'), 'successful cancel clears resumed pending panel');
    assert.strictEqual(h.root.querySelector('.ss-pill').getAttribute('data-state'), 'needs_attention');
    h.dispose();
  });

  const page = (status, opts) => () => plaudPage(manifestDir, status, opts);
  const PENDING = { state: 'pending', id: 'att-0', mode: 'loopback', redirect_uri: 'http://127.0.0.1:41234/auth/callback' };
  async function pasting() {
    const h = await plaudPage(manifestDir, NOTHING, REMOTE);
    act(h, 'sign-in').click();
    await h.settle();
    h.sent.length = 0;
    h.made.length = 0;
    return h;
  }
  const paste = (h, value = CALLBACK) => {
    if (!h.root.querySelector('#plaudPasteUrlInput')) return;
    h.type('#plaudPasteUrlInput', value);
    act(h, 'paste-submit').click();
  };
  const signedIn = (h) => Boolean(act(h, 'disconnect')) && !waiting(h) && h.root.textContent.includes('Alex Rivera');
  const CHANGES = {
    'start a sign-in': {
      open: page(NOTHING),
      press: (h) => act(h, 'sign-in') && act(h, 'sign-in').click(),
      done: (h) => waiting(h) && shownState(h) === 'setting_up',
      elsewhere: (h) => { h.attempt = { ...PENDING, id: 'att-other' }; },
      refusal: { status: 409, body: { error: 'because of that', code: 'busy' }, says: () => 'because of that' },
    },
    'finish a sign-in': {
      open: pasting,
      press: (h) => paste(h),
      done: signedIn,
      kept: (h) => assert.strictEqual(h.root.querySelector('#plaudPasteUrlInput').value, CALLBACK),
      denied: (h) => assert.strictEqual(h.root.querySelector('#plaudPasteUrlInput').value, ''),
      // How it answers for an attempt that is already signed in.
      after: [{ status: 400, body: { error: 'sign-in failed', code: 'signed_in' } }],
      refusal: { status: 400, body: { error: 'because of that', code: 'callback_invalid' }, says: () => 'because of that' },
    },
    'cancel a sign-in': {
      open: () => plaudPage(manifestDir, NOTHING, { attempt: { ...PENDING } }),
      press: (h) => act(h, 'cancel-sign-in') && act(h, 'cancel-sign-in').click(),
      done: (h) => !waiting(h) && shownState(h) === 'ready_to_set_up',
      refusal: { status: 409, body: { error: 'because of that', code: 'attempt_owner_mismatch' }, says: () => 'because of that' },
    },
    'cancel a sign-in that waits for an address': {
      open: () => plaudPage(manifestDir, NOTHING, { attempt: { ...PENDING, mode: 'paste' } }),
      press: (h) => act(h, 'cancel-sign-in') && act(h, 'cancel-sign-in').click(),
      done: (h) => !waiting(h) && shownState(h) === 'ready_to_set_up',
    },
    'check now': {
      open: page(CONNECTED),
      press: (h) => act(h, 'check').click(),
      done: (h) => act(h, 'check').getAttribute('aria-busy') === 'true' && h.root.textContent.includes(h.t('journal.window.settings.plaud.check.started')),
      elsewhere: (h) => { h.status = { ...h.status, last_sync: LATER }; },
      anew: true,
      joins: true,
      refusal: { status: 503, body: { error: 'because of that', code: 'unavailable' }, says: () => 'because of that' },
    },
    disconnect: {
      open: page(CONNECTED),
      press(h) {
        if (!act(h, 'disconnect')) return;
        act(h, 'disconnect').click();
        const ok = h.root.querySelector('[data-modal-confirm]');
        if (ok) ok.click();
      },
      done: (h) => shownState(h) === 'off',
      undone: (h) => { h.status = { ...CONNECTED }; },
      // The sign-in is gone by then.
      after: [{ status: 500, body: { error: 'storage', code: 'storage' } }],
    },
    'hourly sync': {
      open: page(CONNECTED),
      press: (h) => flip(h, '#plaudSyncEnabledInput', false),
      done: (h) => !h.root.querySelector('#plaudSyncEnabledInput').checked && shownState(h) === 'paused',
      repeatable: true,
    },
    'keep originals': {
      open: page(CONNECTED),
      press: (h) => flip(h, '#plaudKeepOriginalsInput', true),
      done: (h) => h.root.querySelector('#plaudKeepOriginalsInput').checked,
      repeatable: true,
    },
  };
  await harness.lostReplies(test, CHANGES);
  const nine = { elsewhere: (h) => { h.status = { ...h.status, recordings: 9 }; }, current: (h) => h.root.textContent.includes('9') };
  await harness.throughLock(test, {
    'a connected account': { open: page(CONNECTED), ...nine },
    'nothing connected yet': { open: page(NOTHING), elsewhere: (h) => { h.status = { ...CONNECTED }; }, current: (h) => Boolean(act(h, 'disconnect')) },
    'an address half typed': {
      open: pasting,
      leave: (h) => h.type('#plaudPasteUrlInput', CALLBACK),
      there: (h) => h.root.querySelector('#plaudPasteUrlInput')?.value === CALLBACK,
    },
    'a sign-in that ends meanwhile': {
      open: pasting,
      elsewhere: (h) => { h.attempt.state = 'cancelled'; },
      current: (h) => !waiting(h) && Boolean(act(h, 'sign-in')),
    },
    'the question before a disconnect': {
      open: page(CONNECTED),
      leave: (h) => act(h, 'disconnect').click(),
      there: (h) => Boolean(h.root.querySelector('[data-modal-confirm]')),
      close: (h) => h.root.querySelector('[data-modal-cancel]').click(),
      ...nine,
    },
  });

  await test('a lock while the page still reads what was there before a change: nothing is sent, and it goes when pressed again', async () => {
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
      change.press(h);
      await h.settle();
      assert.strictEqual(h.questions.length, 0);
      assert.strictEqual(h.sent.length, 1);
      assert.ok(change.done(h), h.root.textContent);
      h.dispose();
    }
  });

  for (const [name, id] of [['hourly sync', '#plaudSyncEnabledInput'], ['keep originals', '#plaudKeepOriginalsInput']]) {
    await test(`${name}, refused: the journal's reason, and the switch where it was`, async () => {
      const h = await plaudPage(manifestDir, CONNECTED);
      const was = h.root.querySelector(id).checked;
      h.mode = { refuse: true, status: 400, body: { error: 'not that' } };
      CHANGES[name].press(h);
      await h.settle();
      assert.strictEqual(h.alerts(), 'not that');
      assert.strictEqual(h.root.querySelector(id).checked, was);
      assert.strictEqual(h.root.querySelector(id).disabled, false);
      h.dispose();
    });
  }

  await test('a status read answered with the old setting while it is being saved doesn\'t turn the switch back', async () => {
    const h = await plaudPage(manifestDir, { ...CONNECTED, syncing: true });
    h.mode = 'hold';
    CHANGES['hourly sync'].press(h);
    await h.settle();
    h.status = { ...h.status, enabled: true };
    await h.advance(2000);
    assert.strictEqual(h.root.querySelector('#plaudSyncEnabledInput').checked, false);
    h.status = { ...h.status, enabled: false };
    h.held.shift()();
    await h.settle();
    assert.ok(CHANGES['hourly sync'].done(h));
    h.dispose();
  });

  await test('settings on screen stay as they were when a later read of them gets no answer', async () => {
    const h = await plaudPage(manifestDir, CONNECTED);
    h.readFails = true;
    h.setHidden(true);
    h.setHidden(false);
    await h.advance(120000);
    const input = h.root.querySelector('#plaudSyncEnabledInput');
    assert.ok(input && input.checked && !input.disabled);
    assert.ok(!act(h, 'retry-prefs'));
    assert.strictEqual(h.alerts(), '');
    h.dispose();
  });

  for (const code of ['not_connected', 'unavailable']) {
    await test(`a check refused with ${code} never started: the journal's reason, and nothing is asked next time`, async () => {
      const h = await plaudPage(manifestDir, CONNECTED);
      h.mode = { refuse: true, status: code === 'unavailable' ? 503 : 400, body: { error: `because ${code}`, code } };
      CHANGES['check now'].press(h);
      await h.settle();
      assert.ok(h.root.textContent.includes(`because ${code}`));
      h.mode = 'ok';
      CHANGES['check now'].press(h);
      await h.settle();
      assert.strictEqual(h.questions.length, 0);
      assert.ok(CHANGES['check now'].done(h));
      h.dispose();
    });
  }

  await test('a check refused because one is running shows that one, not an error', async () => {
    const h = await plaudPage(manifestDir, CONNECTED);
    h.status = { ...CONNECTED, syncing: true };
    h.mode = { refuse: true, status: 400, body: { error: 'one is running', code: 'busy' } };
    CHANGES['check now'].press(h);
    await h.settle();
    assert.ok(!h.root.textContent.includes('one is running'));
    assert.ok(CHANGES['check now'].done(h));
    h.dispose();
  });

  await test('a pasted address of another sign-in gives the journal\'s reason, and the attempt goes on', async () => {
    const h = await pasting();
    paste(h, 'http://127.0.0.1:43210/auth/callback?code=x&state=other');
    await h.settle();
    assert.strictEqual(h.alerts(), 'not this sign-in');
    assert.ok(waiting(h));
    paste(h);
    await h.settle();
    assert.strictEqual(h.questions.length, 0);
    assert.ok(signedIn(h));
    h.dispose();
  });

  await test('an attempt that ends some other way leaves no open question for later', async () => {
    const h = await pasting();
    h.mode = 'never';
    paste(h);
    await h.advance(3000);
    assert.notStrictEqual(h.win.sessionStorage.getItem('solstone.openWrites'), null);
    h.attempt.state = 'signed_in';
    h.status = { ...CONNECTED };
    await h.advance(5000);
    assert.ok(!waiting(h));
    assert.strictEqual(h.win.sessionStorage.getItem('solstone.openWrites'), null);
    h.dispose();
  });

  await test('an attempt the pasted address ended is told with its own reason', async () => {
    const h = await pasting();
    h.mode = { refuse: true, status: 400, body: { error: 'address reason', code: 'denied' } };
    h.attempt.state = 'failed';
    h.attempt.error = 'Plaud said no';
    paste(h);
    await h.settle();
    assert.ok(!waiting(h));
    assert.ok(h.root.textContent.includes('Plaud said no'));
    assert.strictEqual(act(h, 'sign-in').getAttribute('aria-disabled'), null);
    h.dispose();
  });

  const nativeHost = {
    version: 2,
    types: ['auth.prepare', 'auth.authorize', 'auth.cancel'],
    async send(msg) {
      if (msg.type === 'auth.prepare') return { type: 'auth.prepared', id: msg.id, outcome: 'ready', session_id: 's', mode: 'loopback', redirect_uri: 'http://127.0.0.1:49999/auth/callback' };
      if (msg.type === 'auth.authorize') return { type: 'auth.result', id: msg.id, outcome: 'callback', callback_url: `http://127.0.0.1:49999/auth/callback?code=c&state=${msg.expected_state}` };
      return { type: 'auth.cancelled', id: msg.id };
    },
  };
  for (const mode of ['commit-500', 'commit-lost-body', 'commit-no-answer']) {
    await test(`a sign-in in the app, both replies ${mode}: signed in, and each sent once`, async () => {
      const h = await plaudPage(manifestDir, NOTHING, { journalHost: nativeHost });
      h.mode = mode;
      act(h, 'sign-in').click();
      await h.advance(8000);
      assert.strictEqual(h.sent.length, 2);
      assert.ok(signedIn(h), h.root.textContent);
      assert.ok(!h.root.textContent.includes(h.t('journal.window.settings.plaud.signin.failed')));
      h.dispose();
    });
  }

  await test('a sign-in in the app that nothing confirmed: said so, and the next read that shows it takes it back', async () => {
    let h = null;
    h = await plaudPage(manifestDir, NOTHING, {
      journalHost: {
        ...nativeHost,
        send(msg) {
          if (msg.type === 'auth.authorize') h.mode = 'late';
          return nativeHost.send(msg);
        },
      },
    });
    act(h, 'sign-in').click();
    await h.advance(8000);
    assert.ok(h.root.textContent.includes(h.unsettled('unconfirmed')));
    // Its attempt is still open.
    assert.ok(waiting(h));
    await h.late.shift()();
    h.setHidden(true);
    h.setHidden(false);
    await h.settle();
    assert.ok(signedIn(h));
    assert.ok(!h.root.textContent.includes(h.unsettled('unconfirmed')));
    h.dispose();
  });

  await test('the address a sign-in in the app came back to stays with it while it is open, and can be sent from there', async () => {
    for (const [state, mode] of [['unconfirmed', 'never'], ['not_sent', 'unsent']]) {
      let h = null;
      h = await plaudPage(manifestDir, NOTHING, {
        journalHost: {
          ...nativeHost,
          send(msg) {
            if (msg.type === 'auth.authorize') h.mode = mode;
            return nativeHost.send(msg);
          },
        },
      });
      const kept = [];
      const { setItem } = h.win.sessionStorage;
      h.win.sessionStorage.setItem = (key, value) => { kept.push(value); setItem(key, value); };
      act(h, 'sign-in').click();
      await h.advance(8000);
      assert.ok(waiting(h));
      assert.ok(h.root.textContent.includes(h.unsettled(state)), h.root.textContent);
      assert.ok(h.root.querySelector('#plaudPasteUrlInput').value.includes('code=c'));
      assert.ok(!JSON.stringify([kept, h.notices, h.win.location.href]).includes('code=c'));
      h.mode = 'ok';
      h.answers.push(true);
      act(h, 'paste-submit').click();
      await h.settle();
      assert.ok(signedIn(h), h.root.textContent);
      assert.strictEqual(h.sent.length, 3);
      assert.strictEqual(h.questions.length, state === 'not_sent' ? 0 : 1);
      h.dispose();
    }
  });

  await test('an address in the app that belongs to another device\'s sign-in is kept nowhere', async () => {
    let h = null;
    h = await plaudPage(manifestDir, NOTHING, {
      journalHost: {
        ...nativeHost,
        send(msg) {
          if (msg.type === 'auth.authorize') h.mode = { refuse: true, status: 403, body: { error: 'because of that', code: 'attempt_owner_mismatch' } };
          return nativeHost.send(msg);
        },
      },
    });
    act(h, 'sign-in').click();
    await h.settle();
    assert.ok(h.root.textContent.includes('because of that'));
    assert.strictEqual(h.root.querySelector('#plaudPasteUrlInput'), null);
    h.dispose();
  });

  await test('a cancel that was made after all is seen without a return, also where an address is waited for', async () => {
    const h = await CHANGES['cancel a sign-in that waits for an address'].open();
    h.mode = 'late';
    act(h, 'cancel-sign-in').click();
    await h.advance(8000);
    assert.ok(h.root.textContent.includes(h.unsettled('unconfirmed')));
    await h.late.shift()();
    await h.advance(10000);
    assert.ok(!waiting(h));
    assert.ok(!h.root.textContent.includes(h.unsettled('unconfirmed')));
    h.dispose();
  });

  await test('an open sign-in is waited for, also when a lock came over the page\'s first read', async () => {
    const h = await plaudPage(manifestDir, NOTHING, { attempt: { ...PENDING } });
    h.dispose();
    h.readTakes = 3000;
    h.mount();
    await h.settle();
    h.lock();
    h.unlock();
    await h.advance(10000);
    assert.ok(waiting(h), h.root.textContent);
    assert.deepStrictEqual(h.errors, []);
    h.dispose();
  });

  await harness.addressAfterLock(test, {
    async inApp(mode) {
      let h = null;
      h = await plaudPage(manifestDir, NOTHING, {
        journalHost: {
          ...nativeHost,
          send(msg) {
            if (msg.type === 'auth.authorize') h.mode = mode;
            return nativeHost.send(msg);
          },
        },
      });
      act(h, 'sign-in').click();
      await h.advance(8000);
      return h;
    },
    finish: CHANGES['finish a sign-in'],
    secret: 'code=c',
  });

  // The app gets ready, and brings the address back, each when the case says so.
  const inSteps = async () => {
    const step = () => {
      let go = null;
      const wait = new Promise((resolve) => { go = resolve; });
      return { wait, go };
    };
    const steps = { 'auth.prepare': step(), 'auth.authorize': step() };
    const h = await plaudPage(manifestDir, NOTHING, {
      journalHost: { ...nativeHost, async send(msg) { if (steps[msg.type]) await steps[msg.type].wait; return nativeHost.send(msg); } },
    });
    const kept = [];
    const { setItem } = h.win.sessionStorage;
    h.win.sessionStorage.setItem = (key, value) => { kept.push(value); setItem(key, value); };
    h.getReady = async () => { steps['auth.prepare'].go(); await h.settle(); };
    h.comeBack = async () => { steps['auth.authorize'].go(); await h.settle(); };
    h.finishes = () => h.sent.filter((call) => call.url.endsWith('/finish')).map((call) => call.body.callback_url);
    h.nowhere = () => assert.ok(!JSON.stringify([kept, h.notices, h.win.location.href, h.root.textContent,
      h.root.querySelectorAll('input').map((input) => input.value)]).includes('code=c'));
    act(h, 'sign-in').click();
    await h.settle();
    return h;
  };
  for (const phase of ['authorizing', 'callback', 'finishing']) {
    await test(`an unconfirmed cancel while ${phase} follows the same sign-in without a return`, async () => {
      const h = await inSteps();
      await h.getReady();
      if (phase === 'finishing') {
        h.mode = { refuse: true, hold: true, status: 400, body: { code: 'callback_invalid' } };
        await h.comeBack();
        assert.strictEqual(h.held.length, 1);
      }
      h.mode = 'never';
      act(h, 'cancel-sign-in').click();
      await h.settle();
      assert.ok(waiting(h));
      assert.ok(h.root.textContent.includes(h.unsettled('unconfirmed')));
      assert.ok(!h.root.textContent.includes(h.t('journal.window.settings.plaud.signin.waiting')));
      if (phase === 'callback') await h.comeBack();
      assert.ok(waiting(h));
      const before = h.calls.length;
      const cancelled = h.t('journal.window.settings.plaud.signin.cancelled');
      if (phase === 'authorizing') {
        h.attempt.state = 'signed_in';
        h.status = CONNECTED;
      } else Object.assign(h.attempt, { state: 'failed', reason: 'cancelled', error: cancelled });
      await h.advance(1500);
      assert.deepStrictEqual(h.calls.slice(before).filter(c => c.url.startsWith(PLAUD_SIGNIN))
        .map(c => [c.method, c.url]), [['GET', PLAUD_SIGNIN + '/att-1']]);
      assert.ok(!waiting(h));
      assert.ok(!h.root.textContent.includes(h.unsettled('unconfirmed')));
      assert.strictEqual(Boolean(signedIn(h)), phase === 'authorizing');
      if (phase !== 'authorizing') assert.ok(h.root.textContent.includes(cancelled));
      assert.deepStrictEqual(h.sent.map(c => c.method), phase === 'finishing'
        ? ['POST', 'POST', 'DELETE'] : ['POST', 'DELETE']);
      const reads = attemptReads(h);
      if (phase === 'authorizing') await h.comeBack();
      // Even the delayed read and final timeout of a held finish can't revive it.
      await h.advance(121000);
      assert.strictEqual(attemptReads(h), reads);
      assert.strictEqual(h.finishes().length, phase === 'finishing' ? 1 : 0);
      h.nowhere();
      if (phase === 'finishing') {
        h.mode = 'ok';
        h.win.solstoneJournalHost = undefined;
        act(h, 'sign-in').click();
        await h.settle();
        assert.ok(waiting(h));
        h.held.shift()();
        await h.settle();
        assert.ok(waiting(h));
        h.nowhere();
      }
      h.dispose();
    });
  }

  const APP_CALLBACK = 'http://127.0.0.1:49999/auth/callback?code=c&state=st-1';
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
      act(h, 'sign-in').click();
      await h.settle();
      assert.deepStrictEqual(h.sent.map((call) => call.url), [PLAUD_SIGNIN]);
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
      act(h, 'paste-submit').click();
      await h.settle();
      assert.deepStrictEqual(h.finishes(), [APP_CALLBACK]);
      assert.ok(signedIn(h), h.root.textContent);
      h.nowhere();
      h.dispose();
    });
  }

  // There is no address to send.
  const none = async (h) => {
    const before = h.finishes().length;
    h.mode = 'ok';
    h.answers.push(true);
    act(h, 'paste-submit').click();
    await h.settle();
    assert.strictEqual(h.finishes().length, before);
    assert.ok(h.root.textContent.includes(h.t('journal.window.settings.plaud.signin.paste.empty')), h.root.textContent);
    h.dispose();
  };
  await test('at a lock an address that couldn\'t be sent is held for the next press, and one that was sent is dropped', async () => {
    for (const mode of ['unsent', 'never']) {
      const h = await inSteps();
      await h.getReady();
      h.mode = mode;
      await h.comeBack();
      await h.advance(8000);
      const field = () => h.root.querySelector('#plaudPasteUrlInput').value;
      assert.strictEqual(field(), APP_CALLBACK);
      await relock(h);
      assert.strictEqual(field(), '');
      if (mode === 'never') {
        await none(h);
        continue;
      }
      h.mode = 'ok';
      act(h, 'paste-submit').click();
      await h.settle();
      assert.deepStrictEqual(h.finishes(), [APP_CALLBACK, APP_CALLBACK]);
      assert.ok(signedIn(h), h.root.textContent);
      h.dispose();
    }
  });

  await test('an address that is held goes with its sign-in: sent, replaced, cancelled or left', async () => {
    const held = async () => {
      const h = await inSteps();
      await h.getReady();
      await relock(h);
      await h.comeBack();
      assert.ok(act(h, 'paste-submit'));
      return h;
    };
    const sent = await held();
    sent.mode = 'never';
    act(sent, 'paste-submit').click();
    await sent.advance(8000);
    assert.deepStrictEqual(sent.finishes(), [APP_CALLBACK]);
    sent.nowhere();
    await none(sent);

    const locked = await held();
    locked.mode = 'slow';
    act(locked, 'paste-submit').click();
    await locked.settle();
    await relock(locked);
    assert.deepStrictEqual(locked.finishes(), [APP_CALLBACK]);
    await none(locked);

    const other = APP_CALLBACK.replace('code=c', 'code=other');
    const replaced = await held();
    paste(replaced, other);
    await replaced.settle();
    assert.deepStrictEqual(replaced.finishes(), [other]);
    replaced.dispose();

    const cancelled = await held();
    act(cancelled, 'cancel-sign-in').click();
    await cancelled.settle();
    assert.ok(!waiting(cancelled));
    cancelled.win.solstoneOAuthBroker = {
      ...cancelled.win.solstoneOAuthBroker,
      async run({ start, onPasteFallback, signal }) {
        const { attemptId, authorizeUrl } = await start({ strategy: 'paste_url' });
        return onPasteFallback({ attemptId, authorizeUrl, signal });
      },
    };
    act(cancelled, 'sign-in').click();
    await cancelled.settle();
    assert.ok(waiting(cancelled));
    await none(cancelled);

    const left = await held();
    left.dispose();
    left.mount();
    await left.settle();
    left.nowhere();
    assert.ok(waiting(left));
    await none(left);
  });

  await test('that address is gone with its sign-in', async () => {
    const h = await pasting();
    h.mode = 'never';
    paste(h);
    await h.advance(8000);
    h.mode = 'ok';
    act(h, 'cancel-sign-in').click();
    await h.settle();
    act(h, 'sign-in').click();
    await h.settle();
    assert.strictEqual(h.root.querySelector('#plaudPasteUrlInput').value, '');
    h.dispose();
  });

  await test('a sign-in that waits for an address is read once on return', async () => {
    const h = await pasting();
    h.type('#plaudPasteUrlInput', 'http://127');
    const before = attemptReads(h);
    h.setHidden(true);
    h.setHidden(false);
    await h.settle();
    assert.strictEqual(attemptReads(h), before + 1);
    assert.strictEqual(h.root.querySelector('#plaudPasteUrlInput').value, 'http://127');
    h.attempt.state = 'signed_in';
    h.status = { ...CONNECTED };
    h.setHidden(true);
    h.setHidden(false);
    await h.settle();
    assert.ok(signedIn(h));
    h.dispose();
  });

  await test('a sign-in goes on through reads that miss, rests while hidden, reads once on return, and ends when the journal says so', async () => {
    const h = await plaudPage(manifestDir, NOTHING);
    act(h, 'sign-in').click();
    await h.settle();
    h.readFails = 503;
    await h.advance(120000);
    assert.ok(waiting(h));
    assert.strictEqual(h.root.querySelectorAll('.err').length, 0);
    h.readFails = false;
    await h.advance(10000);
    h.setHidden(true);
    const before = h.reads().length;
    await h.advance(20000);
    assert.strictEqual(h.reads().length, before);
    h.setHidden(false);
    await h.settle();
    assert.strictEqual(h.reads().length, before + 1);
    h.attempt.state = 'expired';
    h.attempt.error = 'it ran out';
    await h.advance(1500);
    assert.ok(!waiting(h));
    assert.ok(h.root.textContent.includes('it ran out'));
    h.dispose();
  });

  await test('a read without an answer leaves the page, and the poll goes on after it', async () => {
    const h = await plaudPage(manifestDir, { ...CONNECTED, syncing: true });
    h.readFails = true;
    await h.advance(60000);
    assert.strictEqual(shownState(h), 'on');
    h.readFails = false;
    await h.advance(30000);
    const statusReads = () => h.reads().filter((call) => call.url === PLAUD).length;
    const before = statusReads();
    await h.advance(4000);
    assert.strictEqual(statusReads(), before + 2);
    h.setLink(false);
    await h.advance(20000);
    assert.strictEqual(statusReads(), before + 2, 'nothing is read without a link');
    h.setLink(true);
    await h.settle();
    assert.strictEqual(statusReads(), before + 3, 'one read on return');
    h.dispose();
  });

  await test('reads slower than the poll are drawn, and never pile up', async () => {
    for (const attempt of [null, { ...PENDING }]) {
      const h = await plaudPage(manifestDir, attempt ? NOTHING : { ...CONNECTED, syncing: true }, { attempt });
      h.readTakes = 5000;
      await h.advance(8000);
      if (attempt) attempt.state = 'signed_in';
      h.status = { ...CONNECTED, syncing: false };
      await h.advance(24000);
      assert.strictEqual(shownState(h), 'on');
      assert.ok(!waiting(h));
      // The status and a setting are read side by side after a sign-in.
      assert.ok(h.atOnce <= (attempt ? 3 : 1), String(h.atOnce));
      h.dispose();
    }
  });

  await test('a first load that failed and was tried again counts as loaded', async () => {
    const h = makeHarness(manifestDir, () => ({ body: CONNECTED }));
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
