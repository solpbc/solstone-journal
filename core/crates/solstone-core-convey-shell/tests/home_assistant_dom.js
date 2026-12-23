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
      h.attempt = { id: `att-${h.sent.length}`, state: 'waiting', existing: body.id, native: Boolean(body.redirect), address: body.address };
      return { body: { attempt: h.attempt.id, url: 'http://ha.local:8123/auth/authorize', redirect: 'http://127.0.0.1:8124/callback', expectedState: 'st' } };
    }
    if (body.action === 'pause' || body.action === 'resume') return change(body.id, { paused: body.action === 'pause' });
    if (body.action === 'disconnect') return { ...change(body.id, { connected: false, paused: false }), body: { revoked: true } };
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
      if (body.id) change(body.id, { person, connected: true, error: null });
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
      // How it answers once the sign-in has gone on.
      after: [{ status: 409, body: { reason_code: 'busy' } }],
    },
    'confirm a new home': {
      open: page(() => choosing()),
      press(h) {
        if (!button(h, 'confirm')) return;
        pick(h, 'sam');
        button(h, 'confirm').click();
      },
      done: (h) => listed(h).join() === HOME.address && h.root.textContent.includes('Sam'),
      unread: (h) => Boolean(button(h, 'retry')),
      kept(h) {
        assert.strictEqual(h.root.querySelector('select').value, 'sam');
        assert.strictEqual(h.root.querySelector('input[type="date"]').value, '2026-11-02');
      },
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
      unread: (h) => Boolean(button(h, 'retry')),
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
      // The home is let go before its sign-in is taken back.
      after: [{ status: 503, body: { reason_code: 'storage' } }],
    },
  };
  await harness.lostReplies(test, CHANGES);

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
    const h = await homePage(dir, { accounts: [{ ...HOME, error: 'history' }] });
    h.syncError = 'history';
    h.accounts = [{ ...h.accounts[0], checked: HOME.checked }];
    h.mode = { refuse: true, status: 503, body: { reason_code: 'history' } };
    press('check')(h);
    await h.advance(8000);
    assert.strictEqual(h.alerts(), say(h, 'error.history'));
    h.mode = 'ok';
    press('check')(h);
    await h.settle();
    assert.strictEqual(h.questions.length, 0);
    h.dispose();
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
      assert.deepStrictEqual(h.notices.map((one) => one.title), mode === 'never' ? [h.unsettled('unconfirmed')] : []);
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
