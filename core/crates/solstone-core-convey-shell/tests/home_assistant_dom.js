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
    error.message = `home_assistant_dom: ${name}: ${error.message}`;
    throw error;
  }
}

const HOME = {
  id: 'home', address: 'http://ha.local:8123', person: 'Alex', connected: true, paused: false,
  checked: '2026-11-25T21:00:00Z', since: '2026-11-01T00:00:00Z', earliest: null, through: null, error: null, devices: 3, recent: [],
};
const PEOPLE = [{ key: 'alex', name: 'Alex', tracked: true }, { key: 'sam', name: 'Sam', tracked: true }];
const CALLBACK = 'http://127.0.0.1:8124/callback?code=c';
const BAD = 'http://bad.local:8123/page';

// A journal that keeps its accounts and one sign-in attempt.
async function homePage(dir, { accounts = [], attempt = null, broker = null } = {}) {
  const h = harness(dir, (url, method, body) => {
    const at = h.attempt;
    const gone = { status: 403, body: { error: 'cancelled', reason_code: 'cancelled' } };
    if (method === 'GET') {
      const pending = at && !at.native ? { pending_setup: { attempt: at.id, existing_id: at.existing || null, ...summary(at) } } : {};
      return { body: { accounts: h.accounts, ...pending } };
    }
    const change = (id, values) => {
      h.accounts = h.accounts.map((a) => (a.id === id ? { ...a, ...values } : a));
      return { body: {} };
    };
    if (body.action === 'start') {
      if (body.address === BAD) return { status: 400, body: { error: 'address', reason_code: 'address' } };
      h.attempt = { id: `att-${h.sent.length}`, state: 'waiting', existing: body.id, native: Boolean(body.redirect), address: body.address };
      return { body: { attempt: h.attempt.id, url: 'http://ha.local:8123/auth/authorize', redirect: 'http://127.0.0.1:8124/callback', expectedState: 'st' } };
    }
    if (body.action === 'pause' || body.action === 'resume') return change(body.id, { paused: body.action === 'pause' });
    if (body.action === 'disconnect') return { ...change(body.id, { connected: false, paused: false }), body: { revoked: h.revoked ?? true } };
    if (body.action === 'sync') return change(body.id, { checked: '2026-12-01T12:00:00Z', error: h.syncError || null });
    if (!at || at.id !== body.attempt) return gone;
    if (body.action === 'progress') return at.failed ? { status: 503, body: { reason_code: at.failed } } : { body: summary(at) };
    if (body.action === 'cancel') h.attempt = null;
    if (body.action === 'return') {
      if (at.state !== 'waiting') return { status: 409, body: { reason_code: 'busy' } };
      at.state = 'choose';
      at.native = false;
    }
    if (body.action === 'confirm') {
      const person = PEOPLE.find((one) => one.key === body.person)?.name || null;
      // It answers after the first check.
      if (body.id) change(body.id, { person, connected: true, error: null, checked: '2026-12-01T12:00:00Z' });
      else h.accounts = [...h.accounts, { ...HOME, person }];
      h.attempt = null;
      return { body: { id: 'home', error: null } };
    }
    return { body: {} };
  }, 'home-assistant', 'home_assistant.js', { polls: ['progress'], window: broker ? { solstoneOAuthBroker: broker } : {} });
  h.accounts = accounts;
  h.attempt = attempt;
  await h.settle();
  return h;
}
const summary = (at) => (at.state === 'choose'
  ? { state: 'choose', devices: 2, suggested: 'alex', people: PEOPLE }
  : { state: 'waiting', url: 'http://ha.local:8123/auth/authorize', redirect: 'http://127.0.0.1:8124/callback', expectedState: 'st' });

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
  assert.ok(h3.root.querySelector('select'), 'failed cancel keeps choose screen open');
  assert.ok(h3.root.querySelector('[role="alert"]'), 'failed cancel renders alert');
  failCancel = false;
  h3.root.querySelectorAll('button').at(-1).click();
  await h3.settle();
  assert.ok(!h3.root.querySelector('select'), 'successful cancel clears choose screen');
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

  cases += 3;

  const say = (h, key) => h.t(`journal.window.sources.ha.${key}`);
  const button = (h, key) => h.root.querySelectorAll('button').find((one) => one.textContent === say(h, key));
  const press = (key) => (h) => button(h, key)?.click();
  const shownState = (h) => h.root.querySelector('.ss-pill').getAttribute('data-state');
  const listed = (h) => h.root.querySelectorAll('h2').map((one) => one.textContent);
  const page = (journal) => () => homePage(dir, typeof journal === 'function' ? journal() : journal);
  const address = (h) => h.root.querySelector('input[type="url"]');
  const choosing = (existing) => ({ attempt: { id: 'att-0', state: 'choose', existing }, accounts: existing ? [HOME] : [] });
  const waiting = () => ({ attempt: { id: 'att-0', state: 'waiting' } });
  const pick = (h, person) => {
    const who = h.root.querySelector('select');
    who.value = person;
    who.fire({ type: 'change' });
    const since = h.root.querySelector('input[type="date"]');
    if (!since) return;
    since.value = '2026-11-02';
    since.fire({ type: 'input' });
  };
  const polls = (h) => h.calls.filter((call) => call.body?.action === 'progress').length;

  const LATER = '2026-12-01T11:55:00Z';
  const CHANGES = {
    'start a sign-in': {
      open: page({}),
      press(h) {
        if (!button(h, 'connect')) return;
        h.type('input[type="url"]', 'http://ha.local:8123');
        h.root.querySelector('input[type="checkbox"]').checked = true;
        button(h, 'connect').click();
      },
      done: (h) => Boolean(button(h, 'finish')) && shownState(h) === 'setting_up',
      kept: (h) => assert.strictEqual(address(h).value, 'http://ha.local:8123'),
    },
    'finish a sign-in': {
      open: page(waiting),
      press(h) {
        if (!button(h, 'finish')) return;
        h.type('input[type="url"]', CALLBACK);
        button(h, 'finish').click();
      },
      done: (h) => Boolean(h.root.querySelector('select')),
      unread: (h) => Boolean(button(h, 'finish')) && h.alerts() === '',
      kept: (h) => assert.strictEqual(address(h).value, CALLBACK),
      denied: (h) => assert.strictEqual(address(h).value, ''),
      // How it answers once the sign-in has gone on.
      after: [{ status: 409, body: { reason_code: 'busy' } }, { status: 503, body: { reason_code: 'storage' } }],
    },
    'confirm a new home': {
      open: page(() => choosing()),
      press(h) {
        if (!button(h, 'confirm')) return;
        pick(h, 'sam');
        button(h, 'confirm').click();
      },
      done: (h) => listed(h).join() === HOME.address && h.root.textContent.includes('Sam'),
      // The status isn't there to say its address.
      unread: (h) => listed(h).length === 1 && h.root.textContent.includes('Sam') && Boolean(button(h, 'pause'))
        && shownState(h) === 'on' && h.alerts() === '',
      kept(h) {
        assert.strictEqual(h.root.querySelector('select').value, 'sam');
        assert.strictEqual(h.root.querySelector('input[type="date"]').value, '2026-11-02');
      },
      elsewhere: (h) => { h.accounts = [HOME]; },
      // How it answers for an attempt that is confirmed.
      after: [{ status: 403, body: { reason_code: 'cancelled' } }, { status: 409, body: { reason_code: 'busy' } }],
    },
    'change the person of a home': {
      open: page(() => choosing('home')),
      press(h) {
        if (!button(h, 'confirm')) return;
        pick(h, 'sam');
        button(h, 'confirm').click();
      },
      done: (h) => listed(h).join() === HOME.address && h.root.textContent.includes('Sam'),
      kept: (h) => assert.strictEqual(h.root.querySelector('select').value, 'sam'),
    },
    'cancel a sign-in': {
      open: page(() => choosing('home')),
      press: press('cancel'),
      done: (h) => listed(h).join() === HOME.address && !h.root.querySelector('select'),
      repeatable: true,
    },
    'check now': {
      open: page({ accounts: [HOME] }),
      press: press('check'),
      done: (h) => listed(h).join() === HOME.address && h.accounts[0].checked !== HOME.checked,
      unread: (h) => listed(h).join() === HOME.address && h.alerts() === '',
      elsewhere: (h) => { h.accounts = [{ ...HOME, checked: LATER }]; },
      anew: true,
      after: [{ status: 503, body: { reason_code: 'storage' } }],
    },
    pause: {
      open: page({ accounts: [HOME] }),
      press: press('pause'),
      done: (h) => Boolean(button(h, 'resume')) && shownState(h) === 'paused',
      repeatable: true,
    },
    disconnect: {
      open: page({ accounts: [HOME] }),
      press(h) {
        press('disconnect')(h);
        if (button(h, 'cancel')) press('disconnect')(h);
      },
      done: (h) => !button(h, 'pause') && h.root.textContent.includes(say(h, 'off')),
      undone: (h) => { h.accounts = [HOME]; },
      // The home is let go before its sign-in is taken back.
      after: [{ status: 503, body: { reason_code: 'storage' } }],
    },
  };
  await harness.lostReplies(test, CHANGES);
  const sam = { elsewhere: (h) => { h.accounts = h.accounts.map((a) => ({ ...a, person: 'Sam' })); }, current: (h) => h.root.textContent.includes('Sam') };
  await harness.throughLock(test, {
    'a connected home': { open: page({ accounts: [HOME] }), ...sam },
    'nothing connected yet': { open: page({}), elsewhere: (h) => { h.accounts = [HOME]; }, current: (h) => Boolean(button(h, 'disconnect')) },
    'an address half typed': {
      open: page({}),
      leave: (h) => h.type('input[type="url"]', 'http://ha'),
      there: (h) => address(h)?.value === 'http://ha',
    },
    'the address a sign-in came back to, half typed': {
      open: page(waiting),
      leave: (h) => h.type('input[type="url"]', CALLBACK),
      there: (h) => address(h)?.value === CALLBACK,
    },
    'a person picked': {
      open: page(() => choosing()),
      leave: (h) => pick(h, 'sam'),
      there: (h) => h.root.querySelector('select')?.value === 'sam' && h.root.querySelector('input[type="date"]').value === '2026-11-02',
    },
    'the question before a disconnect': {
      open: page({ accounts: [HOME] }),
      leave: press('disconnect'),
      there: (h) => Boolean(button(h, 'cancel')) && !button(h, 'pause'),
      close: press('cancel'),
      ...sam,
    },
  });

  await test('a resume whose reply is lost goes on to its check, each sent once', async () => {
    const h = await homePage(dir, { accounts: [{ ...HOME, paused: true }] });
    h.mode = 'commit-no-answer';
    press('resume')(h);
    await h.advance(8000);
    assert.deepStrictEqual(h.sent.map((call) => call.body.action), ['resume', 'sync']);
    assert.ok(button(h, 'pause') && h.alerts() === '');
    h.dispose();
  });

  await test('a resume that may not be made starts no check', async () => {
    const h = await homePage(dir, { accounts: [{ ...HOME, paused: true }] });
    h.mode = 'never';
    press('resume')(h);
    await h.advance(8000);
    assert.deepStrictEqual(h.sent.map((call) => call.body.action), ['resume']);
    assert.strictEqual(h.alerts(), h.unsettled('unconfirmed'));
    h.dispose();
  });

  await test('a home that is added while its first check fails is shown with that check\'s reason', async () => {
    const h = await CHANGES['confirm a new home'].open();
    h.mode = { status: 200, body: { id: 'home', error: 'history' } };
    CHANGES['confirm a new home'].press(h);
    await h.settle();
    assert.ok(CHANGES['confirm a new home'].done(h));
    assert.strictEqual(h.alerts(), say(h, 'error.history'));
    h.dispose();
  });

  await test('a check that failed the same way again gives its reason, and asks nothing next time', async () => {
    for (const code of ['history', 'storage']) {
      const h = await homePage(dir, { accounts: [{ ...HOME, error: code }] });
      h.mode = { refuse: true, status: 503, body: { reason_code: code } };
      press('check')(h);
      await h.advance(8000);
      assert.strictEqual(h.alerts(), say(h, `error.${code}`));
      h.mode = 'ok';
      press('check')(h);
      await h.settle();
      assert.strictEqual(h.questions.length, 0);
      h.dispose();
    }
  });

  for (const code of ['date', 'selection', 'busy']) {
    await test(`a confirm refused with ${code} gives the reason and keeps the person and the date`, async () => {
      const h = await CHANGES['confirm a new home'].open();
      h.mode = { refuse: true, status: code === 'busy' ? 409 : 400, body: { reason_code: code } };
      CHANGES['confirm a new home'].press(h);
      await h.settle();
      assert.strictEqual(h.alerts(), say(h, `error.${code}`));
      CHANGES['confirm a new home'].kept(h);
      h.mode = 'ok';
      press('confirm')(h);
      await h.settle();
      assert.strictEqual(h.questions.length, 0);
      assert.strictEqual(h.sent.at(-1).body.person, 'sam');
      assert.ok(CHANGES['confirm a new home'].done(h));
      h.dispose();
    });
  }

  const OFFLINE = { refuse: true, status: 503, body: { error: 'offline', reason_code: 'offline' } };
  await test('a home that can\'t be reached is told so where a sign-in was started, and nothing is asked next time', async () => {
    const h = await homePage(dir);
    h.mode = OFFLINE;
    CHANGES['start a sign-in'].press(h);
    await h.advance(8000);
    assert.strictEqual(h.alerts(), say(h, 'unavailable'));
    CHANGES['start a sign-in'].kept(h);
    h.mode = 'ok';
    press('connect')(h);
    await h.settle();
    assert.strictEqual(h.questions.length, 0);
    assert.ok(CHANGES['start a sign-in'].done(h));
    h.dispose();
  });

  await test('a check of a home that still can\'t be reached is told so, and nothing is asked next time', async () => {
    const h = await homePage(dir, { accounts: [{ ...HOME, error: 'offline' }] });
    h.mode = OFFLINE;
    press('check')(h);
    await h.advance(8000);
    assert.strictEqual(h.alerts(), say(h, 'unavailable'));
    h.mode = 'ok';
    press('check')(h);
    await h.settle();
    assert.strictEqual(h.questions.length, 0);
    assert.strictEqual(h.sent.length, 2);
    h.dispose();
  });

  await test('a sign-in that ends because the home can\'t be reached is told so at once', async () => {
    const h = await homePage(dir, waiting());
    h.attempt.failed = 'offline';
    h.mode = OFFLINE;
    CHANGES['finish a sign-in'].press(h);
    await h.settle();
    assert.strictEqual(h.alerts(), say(h, 'unavailable'));
    await h.advance(8000);
    assert.strictEqual(h.alerts(), say(h, 'unavailable'));
    assert.strictEqual(button(h, 'finish').disabled, false);
    h.dispose();
  });

  await test('an address the journal refuses gives its reason and stays typed', async () => {
    const h = await homePage(dir);
    h.mode = { refuse: true, status: 400, body: { reason_code: 'address' } };
    CHANGES['start a sign-in'].press(h);
    await h.settle();
    assert.strictEqual(h.alerts(), say(h, 'error.address'));
    CHANGES['start a sign-in'].kept(h);
    h.dispose();
  });

  await test('the wait for a sign-in goes on through reads that miss, rests while hidden, reads once on return, and ends on a reason', async () => {
    const h = await homePage(dir, waiting());
    h.readFails = 503;
    await h.advance(20000);
    assert.strictEqual(h.alerts(), '');
    h.readFails = true;
    await h.advance(20000);
    assert.strictEqual(h.alerts(), '');
    h.readFails = false;
    await h.advance(2000);
    h.setHidden(true);
    const before = polls(h);
    await h.advance(20000);
    assert.strictEqual(polls(h), before);
    const reads = h.reads().length;
    h.setHidden(false);
    await h.settle();
    assert.strictEqual(polls(h), before + 1);
    assert.strictEqual(h.reads().length, reads);
    h.attempt.failed = 'login';
    await h.advance(1800);
    assert.strictEqual(h.alerts(), say(h, 'error.login'));
    const ended = polls(h);
    await h.advance(20000);
    assert.strictEqual(polls(h), ended);
    h.dispose();
  });

  await test('a busy answer from the journal\'s own door doesn\'t end the wait for a sign-in', async () => {
    const h = await homePage(dir, waiting());
    h.attempt.failed = 'service_busy';
    await h.advance(1900);
    assert.strictEqual(h.alerts(), '');
    h.attempt.failed = null;
    h.attempt.state = 'choose';
    await h.advance(1900);
    assert.ok(h.root.querySelector('select'));
    h.dispose();
  });

  await test('a wait that has ended goes on, on return, when the sign-in did', async () => {
    const h = await homePage(dir, waiting());
    h.attempt.failed = 'storage';
    await h.advance(1900);
    assert.strictEqual(h.alerts(), say(h, 'error.storage'));
    h.attempt.failed = null;
    h.setHidden(true);
    h.setHidden(false);
    await h.settle();
    assert.strictEqual(h.alerts(), say(h, 'error.storage'), 'nothing has changed');
    h.attempt.state = 'choose';
    h.setHidden(true);
    h.setHidden(false);
    await h.settle();
    assert.ok(h.root.querySelector('select'));
    h.dispose();
  });

  await test('the first look at a sign-in is as slow as the next ones, and they never pile up', async () => {
    const h = await homePage(dir, waiting());
    h.dispose();
    h.readTakes = 5000;
    h.mount();
    await h.advance(20000);
    assert.ok(button(h, 'finish'));
    assert.strictEqual(h.atOnce, 1);
    h.dispose();
  });

  await test('reads slower than the wait are drawn, and never pile up', async () => {
    const h = await homePage(dir, waiting());
    await h.settle();
    h.readTakes = 5000;
    await h.advance(8000);
    h.attempt.state = 'choose';
    await h.advance(12000);
    assert.ok(h.root.querySelector('select'));
    assert.strictEqual(h.atOnce, 1);
    h.dispose();
  });

  const app = {
    supportsNativeBroker: () => true,
    async run({ start, finish }) {
      const started = await start({ redirectUri: 'solstone://oauth/callback' });
      await finish({ attemptId: started.attemptId, callbackUrl: 'solstone://oauth/callback?code=c' });
      return { ok: true };
    },
  };
  const connectInApp = (h) => {
    h.type('input[type="url"]', 'https://ha.example');
    press('connect')(h);
  };
  for (const lost of ['commit-500', 'commit-lost-body', 'commit-no-answer', 'never']) {
    await test(`a sign-in in the app whose return is ${lost}: ${lost === 'never' ? 'still waited for, with its address field' : 'goes on to choose'}`, async () => {
      let h = null;
      h = await homePage(dir, {
        broker: { ...app, run: ({ start, finish }) => app.run({ start, finish: (args) => { h.mode = lost; return finish(args); } }) },
      });
      connectInApp(h);
      await h.advance(8000);
      assert.deepStrictEqual(h.sent.map((call) => call.body.action), ['start', 'return']);
      assert.strictEqual(Boolean(h.root.querySelector('select')), lost !== 'never');
      if (lost === 'never') {
        assert.ok(button(h, 'finish'));
        assert.strictEqual(h.alerts(), h.unsettled('unconfirmed'));
      }
      h.dispose();
    });
  }

  await test('a sign-in in the app whose start is lost can\'t be read back: unconfirmed, and the address stays', async () => {
    const h = await homePage(dir, { broker: app });
    h.mode = 'commit-no-answer';
    connectInApp(h);
    await h.advance(8000);
    assert.strictEqual(h.sent.length, 1);
    assert.strictEqual(h.alerts(), h.unsettled('unconfirmed'));
    assert.strictEqual(address(h).value, 'https://ha.example');
    h.dispose();
  });

  await test('a check that takes minutes is waited for, and says it is working', async () => {
    const h = await homePage(dir, { accounts: [HOME] });
    h.mode = 'slow';
    press('check')(h);
    await h.advance(240000);
    assert.ok(h.root.textContent.includes(say(h, 'working')));
    assert.strictEqual(h.alerts(), '');
    h.held.shift()();
    await h.settle();
    assert.ok(CHANGES['check now'].done(h));
    h.dispose();
  });

  const working = (h) => h.root.textContent.includes(say(h, 'working'));
  await test('a check is over when it has a result, not when the fault from before it goes or it says one on the way', async () => {
    for (const onTheWay of [null, 'selection', 'tracker']) {
      const h = await homePage(dir, { accounts: [{ ...HOME, error: 'offline' }] });
      h.mode = { refuse: true, hold: true, status: 503, body: { reason_code: 'history' } };
      press('check')(h);
      await h.settle();
      h.accounts = [{ ...HOME, error: onTheWay }];
      await h.advance(31000);
      assert.ok(working(h), String(onTheWay));
      h.accounts = [{ ...HOME, error: 'history' }];
      h.held.shift()();
      await h.advance(8000);
      assert.strictEqual(h.alerts(), say(h, 'error.history'), String(onTheWay));
      assert.strictEqual(shownState(h), 'needs_attention');
      h.dispose();
    }
    // Its own failure is a result, also without a reply.
    const h = await homePage(dir, { accounts: [{ ...HOME, error: 'offline' }] });
    h.mode = { refuse: true, hold: true, status: 503, body: { reason_code: 'history' } };
    press('check')(h);
    await h.settle();
    h.accounts = [{ ...HOME, error: 'history' }];
    await h.advance(31000);
    assert.ok(!working(h));
    assert.strictEqual(h.alerts(), say(h, 'error.history'));
    h.dispose();
  });

  await test('a check is told by what the journal says right before it, not by what is drawn', async () => {
    const h = await homePage(dir, { accounts: [HOME] });
    h.accounts = [{ ...HOME, checked: LATER }];
    h.mode = 'never';
    press('check')(h);
    await h.advance(8000);
    assert.strictEqual(h.made.length, 0);
    assert.strictEqual(h.alerts(), h.unsettled('unconfirmed'));
    h.dispose();
  });

  await test('a check after one that was made after all is a check of its own', async () => {
    const h = await homePage(dir, { accounts: [HOME] });
    h.mode = 'never';
    press('check')(h);
    await h.advance(8000);
    h.accounts = [{ ...HOME, checked: LATER }];
    h.mode = 'ok';
    press('check')(h);
    await h.settle();
    assert.strictEqual(h.questions.length, 0);
    assert.strictEqual(h.sent.length, 2);
    assert.strictEqual(h.alerts(), '');
    h.dispose();
  });

  await test('a check that is still running says so, also when an older one wasn\'t drawn yet', async () => {
    const h = await homePage(dir, { accounts: [HOME] });
    h.accounts = [{ ...HOME, checked: LATER }];
    h.mode = 'slow';
    press('check')(h);
    await h.advance(40000);
    assert.ok(working(h));
    h.held.shift()();
    await h.settle();
    assert.ok(!working(h) && button(h, 'check'));
    h.dispose();
  });

  await test('a lock while the page still reads what was there before a change: nothing is sent, what was typed stays, and it goes when pressed again', async () => {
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
      change.kept(h);
      change.press(h);
      await h.settle();
      assert.strictEqual(h.questions.length, 0);
      assert.strictEqual(h.sent.length, 1);
      assert.ok(change.done(h), h.root.textContent);
      h.dispose();
    }
  });

  await test('a page left before its check was sent sends nothing, and a notice says so', async () => {
    const h = await homePage(dir, { accounts: [HOME] });
    h.readTakes = 3000;
    press('check')(h);
    await h.advance(1000);
    h.dispose();
    await h.advance(8000);
    assert.strictEqual(h.sent.length, 0);
    assert.deepStrictEqual(h.notices.map((one) => one.title), [h.unsettled('not_sent')]);
  });

  await test('a sign-in or a home that came from somewhere else isn\'t taken for this one', async () => {
    const start = await homePage(dir);
    start.attempt = { id: 'att-other', state: 'waiting' };
    start.mode = 'never';
    CHANGES['start a sign-in'].press(start);
    await start.advance(8000);
    assert.strictEqual(start.alerts(), start.unsettled('unconfirmed'));
    CHANGES['start a sign-in'].kept(start);
    start.dispose();
    const confirm = await CHANGES['confirm a new home'].open();
    confirm.accounts = [{ ...HOME, person: 'Sam' }];
    confirm.mode = 'never';
    CHANGES['confirm a new home'].press(confirm);
    await confirm.advance(8000);
    assert.strictEqual(confirm.alerts(), confirm.unsettled('unconfirmed'));
    CHANGES['confirm a new home'].kept(confirm);
    confirm.dispose();
  });

  await test('one read that never answers doesn\'t end the wait for a sign-in', async () => {
    const h = await homePage(dir, waiting());
    await h.advance(2000);
    h.readTakes = 1e9;
    await h.advance(1800);
    h.readTakes = 0;
    h.attempt.state = 'choose';
    await h.advance(60000);
    assert.ok(h.root.querySelector('select'));
    h.dispose();
  });

  await test('an address whose reply is lost, with reads that never answer, is told as unconfirmed', async () => {
    const h = await homePage(dir, waiting());
    await h.settle();
    h.readTakes = 1e9;
    h.mode = 'commit-no-answer';
    CHANGES['finish a sign-in'].press(h);
    await h.advance(120000);
    assert.strictEqual(h.alerts(), h.unsettled('unconfirmed'));
    assert.strictEqual(button(h, 'finish').disabled, false);
    h.dispose();
  });

  await test('a cancel whose reply is lost, with a read that never answers, is told as unconfirmed', async () => {
    const h = await CHANGES['cancel a sign-in'].open();
    h.readTakes = 1e9;
    h.mode = 'commit-no-answer';
    press('cancel')(h);
    await h.advance(120000);
    assert.strictEqual(h.alerts(), h.unsettled('unconfirmed'));
    assert.strictEqual(button(h, 'cancel').disabled, false);
    h.dispose();
  });

  await test('a home that is saved says it is working until its first check has a result', async () => {
    const homes = {
      'confirm a new home': { ...HOME, person: 'Sam', checked: null },
      'change the person of a home': { ...HOME, person: 'Sam' },
    };
    for (const [name, saved] of Object.entries(homes)) {
      for (const result of [{ checked: LATER }, { error: 'history' }]) {
        const h = await CHANGES[name].open();
        h.mode = 'slow';
        CHANGES[name].press(h);
        await h.advance(2000);
        h.accounts = [saved];
        h.attempt = null;
        await h.advance(120000);
        assert.ok(working(h));
        assert.ok(!button(h, 'check'));
        h.readFails = true;
        await h.advance(20000);
        assert.ok(working(h));
        h.readFails = false;
        h.accounts = [{ ...saved, ...result }];
        await h.advance(20000);
        assert.ok(!working(h) && button(h, 'check'));
        assert.strictEqual(h.alerts(), result.error ? say(h, 'error.history') : '');
        const before = h.reads().length;
        await h.advance(60000);
        assert.strictEqual(h.reads().length, before);
        h.dispose();
      }
    }
  });

  await test('a home that is added and then not read is shown with the address it signed in to', async () => {
    const h = await homePage(dir);
    CHANGES['start a sign-in'].press(h);
    await h.settle();
    CHANGES['finish a sign-in'].press(h);
    await h.settle();
    h.readFails = 500;
    CHANGES['confirm a new home'].press(h);
    await h.advance(8000);
    assert.deepStrictEqual(listed(h), ['http://ha.local:8123']);
    assert.strictEqual(h.alerts(), '');
    assert.ok(!h.root.textContent.includes(say(h, 'never')) && !h.root.textContent.includes(say(h, 'empty')));
    h.readFails = false;
    h.setHidden(true);
    h.setHidden(false);
    await h.settle();
    assert.ok(CHANGES['confirm a new home'].done(h));
    assert.ok(h.root.textContent.includes(say(h, 'checked')));
    h.dispose();
  });

  await test('a home that is connected again and then not read keeps the address it had', async () => {
    const h = await homePage(dir, { accounts: [{ ...HOME, connected: false }], attempt: { id: 'att-0', state: 'choose' } });
    h.readFails = 500;
    CHANGES['confirm a new home'].press(h);
    await h.advance(8000);
    assert.deepStrictEqual(listed(h), [HOME.address]);
    assert.ok(button(h, 'pause'));
    h.dispose();
  });

  await test('an earlier check that lands while a new one goes out doesn\'t speak for the new one', async () => {
    const h = await homePage(dir, { accounts: [HOME] });
    h.mode = 'never';
    press('check')(h);
    await h.advance(8000);
    h.answers.push(true);
    let reads = 0;
    // The first read is before the question, the second after it.
    h.readFails = () => {
      reads += 1;
      if (reads === 3) h.accounts = [{ ...HOME, checked: LATER }];
      return false;
    };
    press('check')(h);
    await h.advance(8000);
    assert.strictEqual(h.sent.length, 2);
    assert.strictEqual(h.alerts(), h.unsettled('unconfirmed'));
    h.answers.push(null);
    press('check')(h);
    await h.advance(8000);
    assert.strictEqual(h.questions.length, 2);
    assert.strictEqual(h.sent.length, 2);
    h.dispose();
  });

  await test('the answer that comes after the page gave up is told in the doubt\'s place', async () => {
    for (const [name, code] of [['confirm a new home', 'date'], ['start a sign-in', 'address'], ['check now', 'history'], ['pause', 'selection']]) {
      const h = await CHANGES[name].open();
      h.mode = { refuse: true, hold: true, status: 400, body: { reason_code: code } };
      CHANGES[name].press(h);
      await h.advance(400000);
      assert.strictEqual(h.alerts(), h.unsettled('unconfirmed'), name);
      h.held.shift()();
      await h.settle();
      assert.strictEqual(h.alerts(), say(h, `error.${code}`), name);
      CHANGES[name].kept?.(h);
      h.mode = 'ok';
      CHANGES[name].press(h);
      await h.settle();
      assert.strictEqual(h.questions.length, 0, name);
      assert.ok(CHANGES[name].done(h), name);
      h.dispose();
    }
  });

  await test('a change that is saved after the page gave up is drawn, also when the read after it misses', async () => {
    for (const name of ['confirm a new home', 'pause', 'disconnect']) {
      const h = await CHANGES[name].open();
      h.mode = 'slow';
      CHANGES[name].press(h);
      await h.advance(400000);
      assert.strictEqual(h.alerts(), h.unsettled('unconfirmed'), name);
      h.readFails = 500;
      h.held.shift()();
      await h.settle();
      assert.strictEqual(h.alerts(), '', name);
      assert.ok((CHANGES[name].unread || CHANGES[name].done)(h), name);
      h.dispose();
    }
  });

  const OTHER = { ...HOME, id: 'other', address: 'http://other.local:8123' };
  const nth = (h, key, at) => h.root.querySelectorAll('button').filter((one) => one.textContent === say(h, key))[at];
  const panelOf = (h, one) => h.root.querySelectorAll('section').find((el) => el.querySelector('h2')?.textContent === one.address);
  const told = (h) => h.notices.map((one) => [one.title, one.message]);

  for (const mode of ['slow', 'hold']) {
    await test(`a sign-in the owner cancelled before it was there (${mode}) is freed, and what is open since stays`, async () => {
      const h = await homePage(dir, { accounts: [HOME, OTHER] });
      press('add')(h);
      h.mode = mode;
      h.type('input[type="url"]', 'http://new.local:8123');
      press('connect')(h);
      await h.settle();
      press('cancel')(h);
      await h.settle();
      assert.deepStrictEqual(listed(h), [HOME.address, OTHER.address]);
      nth(h, 'disconnect', 1).click();
      h.mode = 'ok';
      h.held.shift()();
      await h.settle();
      assert.ok(h.root.textContent.includes(say(h, 'remove')), 'still asking about the other home');
      assert.deepStrictEqual(h.sent.map((call) => call.body.action), ['start', 'cancel']);
      assert.strictEqual(h.attempt, null);
      press('cancel')(h);
      await h.settle();
      assert.deepStrictEqual(listed(h), [HOME.address, OTHER.address]);
      assert.strictEqual(h.notices.length, 0);
      h.dispose();
    });
  }

  await test('a sign-in the owner cancelled, there only after the page gave up on it, is freed and never shown', async () => {
    const h = await homePage(dir, { accounts: [HOME] });
    press('add')(h);
    h.mode = 'slow';
    h.type('input[type="url"]', 'http://new.local:8123');
    press('connect')(h);
    await h.settle();
    press('cancel')(h);
    await h.advance(400000);
    assert.deepStrictEqual(told(h), [[h.unsettled('unconfirmed'), 'http://new.local:8123']]);
    h.mode = 'ok';
    h.held.shift()();
    await h.settle();
    assert.deepStrictEqual(listed(h), [HOME.address]);
    assert.strictEqual(h.attempt, null);
    h.dispose();
  });

  await test('a sign-in from another window is shown, also after one was cancelled here', async () => {
    const h = await homePage(dir, { accounts: [HOME] });
    press('add')(h);
    h.type('input[type="url"]', 'http://new.local:8123');
    press('connect')(h);
    await h.settle();
    press('cancel')(h);
    await h.settle();
    assert.deepStrictEqual(listed(h), [HOME.address]);
    h.attempt = { id: 'att-other', state: 'waiting' };
    h.setHidden(true);
    h.setHidden(false);
    await h.settle();
    assert.ok(button(h, 'finish'));
    h.dispose();
  });

  await test('a cancel that ends after its sign-in went on still takes it away, but not what the owner opened since', async () => {
    let h = await homePage(dir, { ...waiting(), accounts: [HOME] });
    h.mode = 'slow';
    CHANGES['finish a sign-in'].press(h);
    press('cancel')(h);
    await h.settle();
    h.held.shift()();
    await h.settle();
    assert.ok(h.root.querySelector('select'));
    h.held.shift()();
    await h.settle();
    assert.deepStrictEqual(listed(h), [HOME.address]);
    h.dispose();

    h = await CHANGES['change the person of a home'].open();
    h.mode = 'slow';
    press('cancel')(h);
    await h.settle();
    h.mode = 'ok';
    CHANGES['change the person of a home'].press(h);
    await h.settle();
    press('edit')(h);
    h.type('input[type="url"]', 'http://moved.local');
    h.held.shift()();
    await h.settle();
    assert.strictEqual(address(h)?.value, 'http://moved.local');
    h.dispose();
  });

  await test('an address the owner corrects while the first is out: nothing is told of the first, and the second is waited for', async () => {
    const h = await homePage(dir, { accounts: [HOME] });
    h.mode = 'slow';
    for (const typed of ['http://one.local:8123', 'http://two.local:8123']) {
      if (button(h, 'cancel')) press('cancel')(h);
      await h.settle();
      press('add')(h);
      h.type('input[type="url"]', typed);
      press('connect')(h);
      await h.settle();
    }
    assert.strictEqual(h.notices.length, 0);
    h.mode = 'ok';
    h.held.shift()();
    await h.settle();
    assert.ok(button(h, 'finish'));
    assert.strictEqual(h.attempt.address, 'http://two.local:8123');
    assert.strictEqual(h.notices.length, 0);
    assert.strictEqual(h.alerts(), '');
    h.dispose();
  });

  await test('a sign-in the owner cancelled is freed when it is there, also when the one pressed since fails', async () => {
    for (const both of [false, true]) {
      const h = await homePage(dir, { accounts: [HOME] });
      h.mode = 'slow';
      for (const typed of ['http://one.local:8123', BAD]) {
        if (button(h, 'cancel')) press('cancel')(h);
        await h.settle();
        press('add')(h);
        h.type('input[type="url"]', typed);
        press('connect')(h);
        await h.settle();
      }
      if (both) press('cancel')(h);
      await h.settle();
      h.mode = 'ok';
      h.held.shift()();
      await h.settle();
      assert.deepStrictEqual(h.sent.map((call) => call.body.action), ['start', 'cancel', 'start']);
      assert.strictEqual(h.attempt, null);
      assert.strictEqual(h.alerts(), both ? '' : say(h, 'error.address'));
      assert.deepStrictEqual(told(h), both ? [[say(h, 'error.address'), BAD]] : []);
      if (!both) press('cancel')(h);
      await h.settle();
      press('check')(h);
      await h.settle();
      assert.deepStrictEqual(listed(h), [HOME.address], 'and never shown');
      h.dispose();
    }
  });

  await test('a sign-in cancelled before it was there and pressed again with the same address is the one that is waited for', async () => {
    for (const broker of [null, { ...app, run: async ({ start }) => {
      await start({ redirectUri: 'solstone://oauth/callback' });
      return new Promise(() => {});
    } }]) {
      const h = await homePage(dir, { accounts: [HOME], broker });
      h.mode = 'slow';
      for (let i = 0; i < 2; i += 1) {
        if (button(h, 'cancel')) press('cancel')(h);
        await h.settle();
        press('add')(h);
        h.type('input[type="url"]', broker ? 'https://ha.example' : 'http://new.local:8123');
        press('connect')(h);
        await h.settle();
      }
      h.mode = 'ok';
      h.held.shift()();
      await h.advance(8000);
      assert.deepStrictEqual(h.sent.map((call) => call.body.action), ['start']);
      assert.ok(h.attempt);
      assert.strictEqual(h.alerts(), '');
      if (!broker) assert.ok(button(h, 'finish'));
      h.dispose();
    }
  });

  await test('a sign-in that fails after the owner cancelled it says so in a notice, with its address', async () => {
    const h = await homePage(dir, { accounts: [HOME] });
    press('add')(h);
    h.mode = { ...OFFLINE, hold: true };
    h.type('input[type="url"]', 'http://new.local:8123');
    press('connect')(h);
    await h.settle();
    press('cancel')(h);
    await h.settle();
    h.held.shift()();
    await h.settle();
    assert.deepStrictEqual(told(h), [[say(h, 'unavailable'), 'http://new.local:8123']]);
    assert.strictEqual(h.alerts(), '');
    h.dispose();
  });

  const editor = { open: (h) => { nth(h, 'edit', 1).click(); h.type('input[type="url"]', 'http://moved.local'); }, there: (h) => address(h)?.value === 'http://moved.local' };
  const question = { open: (h) => nth(h, 'disconnect', 1).click(), there: (h) => h.root.textContent.includes(say(h, 'remove')) };
  await test('a sign-in going on in another window closes nothing that is open here', async () => {
    for (const { open, there } of [editor, question]) {
      for (const next of [{ id: 'att-other', state: 'choose' }, null]) {
        const h = await homePage(dir, { accounts: [HOME, OTHER] });
        open(h);
        for (const attempt of [{ id: 'att-other', state: 'waiting' }, next]) {
          h.attempt = attempt;
          h.setHidden(true);
          h.setHidden(false);
          await h.settle();
          assert.ok(there(h), JSON.stringify(attempt));
        }
        press('cancel')(h);
        await h.settle();
        assert.strictEqual(h.sent.length, 0, 'the other one goes on');
        assert.strictEqual(Boolean(h.root.querySelector('select')), Boolean(next));
        h.dispose();
      }
    }
  });

  await test('a disconnect that ends after the owner went on leaves what is open, and a notice tells it with its home', async () => {
    const GONE = { refuse: true, hold: true, status: 403, body: { reason_code: 'cancelled' } };
    for (const [mode, revoked, notice] of [['slow', true, 'off'], ['slow', false, 'revoke'], [GONE, true, 'error.cancelled']]) {
      for (const { open, there } of [editor, question]) {
        const h = await homePage(dir, { accounts: [HOME, OTHER] });
        h.revoked = revoked;
        h.mode = mode;
        CHANGES.disconnect.press(h);
        await h.settle();
        press('cancel')(h);
        await h.settle();
        open(h);
        h.held.shift()();
        await h.settle();
        assert.ok(there(h), notice);
        assert.deepStrictEqual(told(h), [[say(h, notice), HOME.address]]);
        press('cancel')(h);
        await h.settle();
        assert.strictEqual(Boolean(button(h, 'pause')) && panelOf(h, HOME).textContent.includes(say(h, 'off')), mode === 'slow');
        h.dispose();
      }
      // Back on the list, the list itself shows it.
      const h = await homePage(dir, { accounts: [HOME, OTHER] });
      h.revoked = revoked;
      h.mode = mode;
      CHANGES.disconnect.press(h);
      await h.settle();
      press('cancel')(h);
      await h.settle();
      h.held.shift()();
      await h.settle();
      assert.strictEqual(panelOf(h, HOME).textContent.includes(say(h, 'off')), mode === 'slow');
      assert.deepStrictEqual(told(h), mode === 'slow' ? [] : [[say(h, notice), HOME.address]]);
      h.dispose();
    }
  });

  await test('two pauses on their way are both shown on the list', async () => {
    const h = await homePage(dir, { accounts: [HOME, OTHER] });
    h.mode = 'slow';
    nth(h, 'pause', 0).click();
    nth(h, 'pause', 1).click();
    await h.settle();
    h.held.shift()();
    await h.settle();
    h.held.shift()();
    await h.settle();
    assert.strictEqual(h.root.querySelectorAll('button').filter((one) => one.textContent === say(h, 'resume')).length, 2);
    assert.strictEqual(h.notices.length, 0);
    h.dispose();
  });

  await test('a change refused after the page was left is told in the page\'s own words, with its address', async () => {
    for (const [name, status, code, key] of [['check now', 503, 'offline', 'unavailable'], ['check now', 503, 'history', 'error.history'],
      ['start a sign-in', 400, 'trust', 'error.trust'], ['pause', 400, 'selection', 'error.selection']]) {
      const h = await CHANGES[name].open();
      h.mode = { refuse: true, hold: true, status, body: { error: code, reason_code: code } };
      CHANGES[name].press(h);
      await h.settle();
      h.dispose();
      h.held.shift()();
      await h.settle();
      assert.deepStrictEqual(h.notices.map((one) => one.title), [`${say(h, key)} · ${HOME.address}`], `${name}, ${code}`);
    }
  });

  await test('the wait for a sign-in goes on while a change to another home is out', async () => {
    const h = await homePage(dir, { accounts: [HOME] });
    h.mode = 'slow';
    press('pause')(h);
    await h.settle();
    h.mode = 'ok';
    press('add')(h);
    h.type('input[type="url"]', 'http://new.local:8123');
    press('connect')(h);
    await h.settle();
    assert.ok(button(h, 'finish'));
    h.attempt.state = 'choose';
    await h.advance(2000);
    assert.ok(h.root.querySelector('select'));
    h.held.shift()();
    await h.settle();
    assert.ok(h.root.querySelector('select'));
    h.dispose();
  });

  await test('a sign-in in the app that failed, cancelled while it is freed, isn\'t started again in the browser', async () => {
    const h = await homePage(dir, {
      accounts: [HOME],
      broker: { ...app, async run({ start }) {
        await start({ redirectUri: 'solstone://oauth/callback' });
        h.mode = 'slow';
        return { ok: false, outcome: 'failed' };
      } },
    });
    press('add')(h);
    connectInApp(h);
    await h.settle();
    press('cancel')(h);
    h.mode = 'ok';
    h.held.shift()();
    await h.settle();
    assert.deepStrictEqual(h.sent.map((call) => call.body.action), ['start', 'cancel']);
    assert.deepStrictEqual(listed(h), [HOME.address]);
    assert.strictEqual(h.notices.length, 0);
    h.dispose();
  });

  await test('a disconnect that nothing says was taken back at the home tells where to do it, in that home\'s place', async () => {
    const advised = (h) => panelOf(h, HOME).textContent.includes(say(h, 'revoke'));
    for (const [mode, revoked, wait] of [['ok', false], ['commit-no-answer', true], ['commit-500', true], ['hold', false, 31000]]) {
      const h = await homePage(dir, { accounts: [HOME, OTHER] });
      h.revoked = revoked;
      h.mode = mode;
      CHANGES.disconnect.press(h);
      await h.advance(wait || 8000);
      assert.ok(advised(h), mode);
      assert.ok(!panelOf(h, OTHER).textContent.includes(say(h, 'revoke')));
      h.dispose();
    }
    const said = await homePage(dir, { accounts: [HOME] });
    CHANGES.disconnect.press(said);
    await said.settle();
    assert.ok(!advised(said), 'not when the journal says it was');
    said.dispose();
    // One in doubt, shown by a later read, or answered late.
    for (const revoked of [true, false, null]) {
      const h = await homePage(dir, { accounts: [HOME] });
      h.revoked = Boolean(revoked);
      h.mode = 'slow';
      CHANGES.disconnect.press(h);
      await h.advance(400000);
      assert.strictEqual(h.alerts(), h.unsettled('unconfirmed'));
      if (revoked === null) {
        h.accounts = [{ ...HOME, connected: false }];
        h.setHidden(true);
        h.setHidden(false);
      } else h.held.shift()();
      await h.settle();
      assert.strictEqual(advised(h), !revoked);
      h.dispose();
    }
    // One that wasn't made, and later made in another window.
    const refused = await homePage(dir, { accounts: [HOME] });
    refused.mode = { refuse: true, status: 403, body: { reason_code: 'cancelled' } };
    CHANGES.disconnect.press(refused);
    await refused.settle();
    press('cancel')(refused);
    await refused.settle();
    refused.accounts = [{ ...HOME, connected: false }];
    refused.setHidden(true);
    refused.setHidden(false);
    await refused.settle();
    assert.ok(!advised(refused));
    refused.dispose();
  });

  await test('a change that ended because its page was given up draws and tells nothing', async () => {
    const h = await CHANGES['check now'].open();
    h.win.SolWrites.settle = async () => ({ state: 'dropped' });
    CHANGES['check now'].press(h);
    await h.settle();
    assert.strictEqual(h.root.querySelectorAll('[role="alert"]').length, 0);
    assert.strictEqual(h.notices.length, 0);
    h.dispose();
  });

  await test('a check that fails is told also when another home shows the same words', async () => {
    const h = await homePage(dir, { accounts: [HOME, { ...OTHER, error: 'offline' }] });
    h.mode = OFFLINE;
    press('check')(h);
    await h.advance(8000);
    assert.strictEqual(h.alerts(), [say(h, 'unavailable'), say(h, 'unavailable')].join('\n'));
    h.dispose();
  });

  await test('a late answer leaves another screen alone, and tells it there in a notice, with its home', async () => {
    for (const [mode, notices] of [['slow', ['paused']], [{ refuse: true, hold: true, status: 400, body: { reason_code: 'selection' } }, ['error.selection']]]) {
      const h = await homePage(dir, { accounts: [HOME] });
      h.mode = mode;
      press('pause')(h);
      await h.advance(70000);
      press('add')(h);
      h.type('input[type="url"]', 'http://other.local');
      h.held.shift()();
      await h.settle();
      assert.strictEqual(address(h)?.value, 'http://other.local');
      assert.deepStrictEqual(told(h), notices.map((key) => [say(h, key), HOME.address]));
      h.dispose();
    }
  });

  const inApp = (cut) => async () => {
    let h = null;
    h = await homePage(dir, {
      broker: { ...app, run: ({ start, finish }) => app.run({ start, finish: (args) => { cut(h); return finish(args); } }) },
    });
    h.kept = [];
    const { setItem } = h.win.sessionStorage;
    h.win.sessionStorage.setItem = (key, value) => { h.kept.push(value); setItem(key, value); };
    connectInApp(h);
    await h.advance(8000);
    return h;
  };
  const APP_CALLBACK = 'solstone://oauth/callback?code=c';
  await test('the address a sign-in in the app came back to stays with it while it is open, and can be sent from there', async () => {
    for (const [state, cut] of [['unconfirmed', (h) => { h.mode = 'never'; }], ['not_sent', (h) => { h.mode = 'unsent'; }]]) {
      const h = await inApp(cut)();
      assert.strictEqual(h.alerts(), h.unsettled(state));
      assert.strictEqual(address(h).value, APP_CALLBACK);
      assert.ok(!JSON.stringify([h.kept, h.notices, h.win.location.href]).includes('code=c'));
      assert.strictEqual(h.errors.length, 0);
      h.mode = 'ok';
      h.answers.push(true);
      press('finish')(h);
      await h.settle();
      assert.ok(h.root.querySelector('select'), state);
      assert.deepStrictEqual(h.sent.map((call) => call.body.action), ['start', 'return', 'return']);
      assert.strictEqual(h.questions.length, state === 'not_sent' ? 0 : 1);
      h.dispose();
    }
  });

  await harness.addressAfterLock(test, {
    inApp: (mode) => inApp((page) => { page.mode = mode; })(), finish: CHANGES['finish a sign-in'], secret: 'code=c',
  });

  await test('that address is gone with its sign-in', async () => {
    const h = await inApp((page) => { page.mode = 'never'; })();
    h.mode = 'ok';
    press('cancel')(h);
    await h.settle();
    CHANGES['start a sign-in'].press(h);
    await h.settle();
    assert.strictEqual(address(h).value, '');
    h.dispose();
  });

  // The app gets ready, and brings the address back, each when the case says so.
  const inSteps = async (run = app.run) => {
    const step = () => {
      let go = null;
      const wait = new Promise((resolve) => { go = resolve; });
      return { wait, go };
    };
    const [ready, back] = [step(), step()];
    const h = await homePage(dir, {
      broker: {
        ...app,
        run: ({ start, finish }) => run({
          start: async (args) => { await ready.wait; return start(args); },
          finish: async (args) => { await back.wait; return finish(args); },
          back: back.wait,
        }),
      },
    });
    const kept = [];
    const { setItem } = h.win.sessionStorage;
    h.win.sessionStorage.setItem = (key, value) => { kept.push(value); setItem(key, value); };
    h.getReady = async () => { ready.go(); await h.settle(); };
    h.comeBack = async () => { back.go(); await h.settle(); };
    h.went = () => h.sent.map((call) => call.body.action);
    h.returns = () => h.sent.filter((call) => call.body.action === 'return').map((call) => call.body.callback);
    h.nowhere = () => assert.ok(!JSON.stringify([kept, h.notices, h.win.location.href, h.root.textContent,
      h.root.querySelectorAll('input').map((input) => input.value)]).includes('code=c'));
    connectInApp(h);
    await h.settle();
    return h;
  };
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
        assert.deepStrictEqual(h.went(), []);
      });
      assert.deepStrictEqual(h.went(), []);
      assert.strictEqual(h.alerts(), h.unsettled('not_sent'));
      assert.strictEqual(address(h).value, 'https://ha.example');
      press('connect')(h);
      await h.settle();
      assert.deepStrictEqual(h.went(), ['start']);
      h.dispose();
    });

    await test(`the address a sign-in in the app came back to goes after ${lock} only when the owner presses, and once`, async () => {
      const h = await inSteps();
      await h.getReady();
      await during(h, async () => {
        await h.comeBack();
        assert.deepStrictEqual(h.went(), ['start']);
        h.nowhere();
      });
      await relock(h);
      assert.deepStrictEqual(h.went(), ['start']);
      assert.strictEqual(h.alerts(), h.unsettled('not_sent'));
      h.nowhere();
      press('finish')(h);
      await h.settle();
      assert.deepStrictEqual(h.returns(), [APP_CALLBACK]);
      assert.ok(h.root.querySelector('select'));
      h.nowhere();
      h.dispose();
    });

    await test(`a sign-in the app couldn't do isn't taken to the browser after ${lock}`, async () => {
      const h = await inSteps(async ({ start, back }) => {
        await start({ redirectUri: 'solstone://oauth/callback' });
        await back;
        return { ok: false, outcome: 'failed' };
      });
      await h.getReady();
      await during(h, () => h.comeBack());
      assert.deepStrictEqual(h.went(), ['start']);
      assert.strictEqual(h.alerts(), h.unsettled('not_sent'));
      h.dispose();
    });
  }

  await test('at a lock an address that couldn\'t be sent is held for the next press, and one that was sent is dropped', async () => {
    for (const [mode, next] of [['unsent', APP_CALLBACK], ['never', '']]) {
      const h = await inApp((page) => { page.mode = mode; })();
      assert.strictEqual(address(h).value, APP_CALLBACK);
      h.mode = 'ok';
      await relock(h);
      assert.strictEqual(address(h).value, '');
      h.answers.push(true);
      press('finish')(h);
      await h.settle();
      assert.deepStrictEqual(h.sent.map((call) => call.body.callback), [undefined, APP_CALLBACK, next]);
      h.dispose();
    }
  });

  await test('an address that is held goes with its sign-in: sent, replaced, cancelled or left', async () => {
    const held = async () => {
      const h = await inSteps();
      await h.getReady();
      await relock(h);
      await h.comeBack();
      assert.ok(button(h, 'finish'));
      return h;
    };
    // Whatever the next press sends, it isn't that address.
    const none = async (h) => {
      const before = h.returns().length;
      h.mode = 'ok';
      h.answers.push(true);
      press('finish')(h);
      await h.settle();
      assert.ok(!h.returns().slice(before).includes(APP_CALLBACK));
      h.dispose();
    };
    const again = async (h) => {
      h.win.solstoneOAuthBroker = null;
      CHANGES['start a sign-in'].press(h);
      await h.settle();
      assert.ok(button(h, 'finish'));
      await none(h);
    };
    const sent = await held();
    sent.mode = 'never';
    press('finish')(sent);
    await sent.advance(8000);
    assert.deepStrictEqual(sent.returns(), [APP_CALLBACK]);
    sent.nowhere();
    await none(sent);

    const locked = await held();
    locked.mode = 'slow';
    press('finish')(locked);
    await locked.settle();
    await relock(locked);
    assert.deepStrictEqual(locked.returns(), [APP_CALLBACK]);
    await none(locked);

    const replaced = await held();
    replaced.type('input[type="url"]', CALLBACK);
    press('finish')(replaced);
    await replaced.settle();
    assert.deepStrictEqual(replaced.returns(), [CALLBACK]);
    replaced.dispose();

    const cancelled = await held();
    press('cancel')(cancelled);
    await cancelled.settle();
    await again(cancelled);

    const left = await held();
    left.dispose();
    left.mount();
    await left.settle();
    left.nowhere();
    await again(left);
  });

  await test('an address typed for one sign-in isn\'t shown for the next', async () => {
    const h = await homePage(dir, waiting());
    h.type('input[type="url"]', CALLBACK);
    h.attempt = { id: 'att-other', state: 'waiting' };
    for (let i = 0; i < 2; i += 1) {
      h.setHidden(true);
      h.setHidden(false);
      await h.settle();
    }
    assert.ok(button(h, 'finish'));
    assert.strictEqual(address(h).value, '');
    h.dispose();
  });

  await test('a sign-in in the app that is opened after the page gave up on it is freed', async () => {
    const h = await homePage(dir, { broker: app });
    h.mode = 'slow';
    connectInApp(h);
    await h.advance(400000);
    assert.strictEqual(h.alerts(), h.unsettled('unconfirmed'));
    h.mode = 'ok';
    h.held.shift()();
    await h.settle();
    assert.deepStrictEqual(h.sent.map((call) => call.body.action), ['start', 'cancel']);
    assert.strictEqual(h.attempt, null);
    h.dispose();
  });

  await test('a change that was made after all is shown in a list that no longer tells the doubt', async () => {
    const h = await homePage(dir, { accounts: [HOME] });
    h.mode = 'slow';
    press('pause')(h);
    await h.advance(100000);
    h.accounts = [{ ...HOME, person: 'Sam' }];
    h.setHidden(true);
    h.setHidden(false);
    await h.settle();
    assert.strictEqual(h.alerts(), '');
    h.held.shift()();
    await h.settle();
    assert.ok(button(h, 'resume'));
    h.dispose();
  });

  await test('the read after a pause, answered on another screen, leaves what is typed there', async () => {
    const h = await homePage(dir, { accounts: [HOME] });
    h.readTakes = 3000;
    press('pause')(h);
    await h.advance(1000);
    press('add')(h);
    h.type('input[type="url"]', 'http://other.local');
    await h.advance(8000);
    assert.strictEqual(address(h)?.value, 'http://other.local');
    h.dispose();
  });

  await test('a read from before a pause isn\'t kept either: with no answer later the home is still paused', async () => {
    const h = await homePage(dir, { accounts: [HOME] });
    h.readTakes = 9000;
    h.setHidden(true);
    h.setHidden(false);
    await h.settle();
    h.readTakes = 0;
    press('pause')(h);
    await h.advance(10000);
    h.readFails = true;
    press('add')(h);
    press('cancel')(h);
    await h.advance(30000);
    assert.strictEqual(shownState(h), 'paused');
    h.dispose();
  });

  await test('a pause answered after another screen was opened leaves what is typed there', async () => {
    for (const mode of ['hold', 'never']) {
      const h = await homePage(dir, { accounts: [HOME] });
      h.mode = mode;
      press('pause')(h);
      press('add')(h);
      h.type('input[type="url"]', 'http://other.local');
      await h.settle();
      h.held.splice(0).forEach((answer) => answer());
      await h.advance(8000);
      assert.strictEqual(address(h).value, 'http://other.local');
      assert.strictEqual(h.alerts(), '');
      assert.deepStrictEqual(told(h), [[mode === 'never' ? h.unsettled('unconfirmed') : say(h, 'paused'), HOME.address]]);
      h.dispose();
    }
  });

  await test('a read without an answer leaves the page, one on return shows what changed, and an older one doesn\'t undo it', async () => {
    const h = await homePage(dir, { accounts: [HOME] });
    h.readFails = true;
    h.setHidden(true);
    h.setHidden(false);
    await h.advance(30000);
    assert.deepStrictEqual(listed(h), [HOME.address]);
    h.readFails = false;
    h.accounts = [{ ...HOME, paused: true }];
    const before = h.reads().length;
    h.setHidden(true);
    h.setHidden(false);
    await h.settle();
    assert.strictEqual(h.reads().length, before + 1);
    assert.strictEqual(shownState(h), 'paused');
    h.dispose();
  });

  await test('an address half typed stays through a return', async () => {
    const h = await homePage(dir);
    h.type('input[type="url"]', 'http://ha');
    h.accounts = [{ ...HOME, connected: false }];
    h.setHidden(true);
    h.setHidden(false);
    await h.settle();
    press('add')(h);
    assert.strictEqual(address(h).value, 'http://ha');
    h.dispose();
  });

  await test('a first load that failed and was tried again counts as loaded', async () => {
    const h = harness(dir, () => ({ body: { accounts: [HOME] } }), 'home-assistant', 'home_assistant.js');
    h.readFails = 500;
    await h.settle();
    assert.strictEqual(h.win.SolViews.current().state, 'error');
    h.readFails = false;
    press('retry')(h);
    await h.settle();
    assert.strictEqual(h.win.SolViews.current().state, 'content');
    h.dispose();
  });

  return cases;
};
