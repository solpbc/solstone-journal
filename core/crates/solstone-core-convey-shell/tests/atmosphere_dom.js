// SPDX-License-Identifier: AGPL-3.0-only
// Copyright (c) 2026 sol pbc

// Atmosphere under plain Node: the real fragment and script on the stand-in
// page thinking_contract_dom.js builds, over a small journal that keeps a
// server's state and does what it is told. thinking_runs_dom.js runs these
// last. Every compare is of plain values: never an element.

const assert = require('assert');
const { domainToASCII } = require('node:url');
const fs = require('fs');
const path = require('path');
const vm = require('vm');
const { stage } = require('./thinking_contract_dom.js');

const { Element, boot, run, settle } = stage;
const STATE = '/app/atmosphere/api/state';
const ENABLE = '/app/atmosphere/api/enable';
const ACTION = '/app/atmosphere/api/action';
const HOST = 'lab.solstone.me';
const DID = 'did:plc:lab';
const PORTAL = 'https://services.example/consent';

const clone = (value) => JSON.parse(JSON.stringify(value));

let cases = 0;
async function test(name, fn) {
  try {
    await fn();
    cases += 1;
  } catch (error) {
    error.message = `atmosphere, ${name}: ${error.message}`;
    throw error;
  }
}

// As far as the view uses a form's own checks.
Element.prototype.setCustomValidity = function (message) { this.customValidity = message; };
Element.prototype.reportValidity = function () {
  return !this.customValidity && (!this.required || (this.type === 'checkbox' ? this.checked : this.value !== ''));
};

const none = () => ({ host: null, retired: false, viewer_host: true, confirmed: true });
const live = (more = {}) => ({
  host: HOST, retired: false, viewer_host: true, managed: true, confirmed: true,
  identity: { did: DID, handle: HOST, state: 'active' }, needs_handle: false,
  running: true, paused: false, checked: 1763020800, verified: null, pending: false, cleanup: false,
  plan: { host: HOST, ingress: '', purpose: 'create', kind: 'default', handle: HOST },
  ...more,
});
const stopped = () => live({ running: false, paused: true });

// The journal: what it holds, and what each request does to it.
function journalOf(state) {
  const j = { state, rows: [], operation: null, address: { host: HOST }, tickets: {}, files: 0, tokens: 0, token: null };
  j.actions = {
    address: () => j.address,
    tunnel: ({ host }) => ({ host }),
    lookup: ({ label }) => ({ handle: `${label}.solstone.me`, ...(label.startsWith('odd') ? { state: 'review', ticket: null, ...j.tickets[label] } : { state: 'eligible' }) }),
    review: ({ label }) => { j.tickets[label] = { ticket: 'T-1', expires: 1763020800000 }; return { state: 'review', ...j.tickets[label] }; },
    preview: (draft) => {
      // A name is saved the way addresses are written, whatever letters it was typed in.
      const handle = draft.kind === 'default' ? draft.host : domainToASCII(draft.kind === 'chosen' ? `${draft.label}.solstone.me` : draft.label);
      const row = j.rows.find((one) => `${one.label}.solstone.me` === handle);
      j.token = `token-${j.tokens += 1}`;
      return { token: j.token, plan: { host: draft.host, ingress: draft.ingress, purpose: draft.purpose, kind: draft.kind, handle, attempt: row?.attempt ?? null, identity: j.state.identity ?? null, email: draft.purpose === 'create' ? draft.email : '' } };
    },
    confirm: ({ token, plan }) => {
      if (token !== j.token) return { reason_code: 'stale' };
      j.token = null;
      const { email, ...kept } = plan;
      if (plan.purpose === 'create') j.state = live({ host: plan.host, plan: kept, identity: { did: DID, handle: plan.handle, state: 'active' } });
      if (plan.purpose === 'move') { j.state = live({ host: plan.host, plan: kept, identity: null }); return { invite: 'invite-1' }; }
      if (plan.purpose === 'change') Object.assign(j.state, { plan: kept, pending: false, identity: { ...j.state.identity, handle: plan.handle } });
      if (plan.purpose === 'detach') { j.state.retired = true; return { retired: true }; }
      if (plan.purpose === 'withdraw') { j.rows = j.rows.filter((row) => row.attempt !== plan.attempt); return { state: 'withdrawn' }; }
      return { done: true };
    },
    pause: () => { Object.assign(j.state, { paused: true, running: false }); return { paused: true }; },
    resume: () => { Object.assign(j.state, { paused: false, running: true }); return { done: true }; },
    // It notes that it was reached, and only then checks the account.
    reach: () => { j.state.checked += 60; return { done: true }; },
    verify: () => { j.actions.reach(); if (j.state.identity) j.state.verified = { at: j.state.checked + 1, did: DID, handle: j.state.identity.handle }; return { done: true }; },
    names: () => ({ hostname: HOST, handles: j.rows }),
    restore: ({ host }) => { j.state = live({ host }); return { restored: true }; },
    snapshot: () => ({ file: `server-${j.files += 1}.snapshot` }),
  };
  j.enable = () => { j.operation = { phase: 'waiting', portal_url: PORTAL }; return { success: true, operation: j.operation }; };
  return j;
}

module.exports = async function atmosphereCases(crateDir) {
  const workspace = fs.readFileSync(path.join(crateDir, 'assets/atmosphere/workspace.html'), 'utf8');
  const shellDir = path.join(crateDir, 'assets/static');
  const app = fs.readFileSync(path.join(shellDir, 'app.js'), 'utf8');
  const from = app.indexOf('visibleInterval(fn, ms');
  const interval = `(function ${app.slice(from, app.indexOf('\n  },', from))}\n})`;
  const env = {
    name: 'atmosphere',
    markup: workspace.replace(/<style>[\s\S]*?<\/style>/, '').replace(/<script>[\s\S]*?<\/script>/, '').replace(/\{\{[^}]+\}\}/g, ''),
    script: /<script>([\s\S]*?)<\/script>/.exec(workspace)[1],
    shellDir,
    answers: () => new Map(),
  };

  // A page on that journal. `changes` names the request whose reply `mode`
  // decides; every other one is answered.
  async function open(state, { change = null, mode = 'ok', refusal = null, before = null, place = null, ...more } = {}) {
    const j = journalOf(state);
    Object.assign(j, more);
    const t = { mode, sent: 0, commits: 0, asked: 0, yes: null, bodies: [] };
    let p = null;
    const answered = (call) => {
      const url = call.url.split('?')[0];
      const body = call.body ? JSON.parse(call.body) : {};
      const name = url === ENABLE ? 'enable' : body.action;
      const act = () => (name === 'enable' ? j.enable() : j.actions[name](body));
      const reply = (value) => (value?.reason_code ? call.answer({ success: false, ...value }, value.status || 409) : call.answer(clone(value)));
      if (name !== change) { Promise.resolve().then(() => reply(act())); return true; }
      t.sent += 1;
      t.bodies.push(body);
      const now = t.mode;
      const made = () => { t.commits += 1; return name === 'verify' && (t.partly || now === 'commit, then an error') ? j.actions.reach() : act(); };
      if (now === 'held') { t.made = () => { t.value = made(); }; t.reply = () => reply(t.value); t.answer = () => reply(made()); t.refuse = () => reply({ reason_code: 'host_required' }); t.fail = () => call.fail(new TypeError('Failed to fetch')); return true; }
      Promise.resolve().then(() => {
        const value = now === 'ok' || now.startsWith('commit') ? made() : null;
        if (now === 'late') t.land = made;
        if (now === 'ok') reply(value);
        else if (now === 'commit, then a 500') call.answer({ error: 'boom', reason_code: 'action_failed' }, 500);
        else if (now === 'commit, then an error') call.answer({ success: false, reason_code: t.code || 'action_failed' }, 409);
        else if (now === 'commit, then half a reply') call.cut();
        else if (now === 'refused') {
          t.partway?.();
          call.answer({ success: false, reason_code: name === 'enable' ? 'service_busy' : 'busy', ...refusal }, name === 'enable' ? 503 : 409);
        }
        else if (now === 'revoked') call.answer({ error: 'this device was removed.', reason_code: 'pl_revoked' }, 403);
        else call.fail(new TypeError('Failed to fetch'));
      });
      return true;
    };
    const overrides = { [`GET ${STATE}`]: () => clone(j.state), [`GET ${ENABLE}`]: () => ({ service: 'solstone-me', operation: clone(j.operation) }) };
    p = await boot({ ...env, prepare(page) {
      page.window.AppServices.visibleInterval = vm.runInContext(interval, page.context);
      page.window.SolQuestion = { ask: async () => { t.asked += 1; t.meanwhile?.(); return t.yes; } };
      page.holds.push((call) => call.method !== 'GET' && call.url.startsWith('/app/atmosphere/') && answered(call));
      before?.(page);
    } }, '/app/atmosphere/', { overrides, place });
    const say = (key, args = {}) => p.window.JournalI18n.render(`journal.window.atmosphere.${key.replaceAll('_', '.')}`, Object.entries(args));
    const view = () => p.byId('atmosphere-view');
    const find = (key, args) => view().querySelectorAll('button').find((node) => node.textContent === say(key, args)) || null;
    const field = (name) => view().querySelectorAll('input').find((node) => node.name === name) || null;
    return Object.assign(t, {
      p, j, say, view, field,
      has: (key, args) => find(key, args) !== null,
      shows: (key, args) => view().textContent.includes(say(key, args)),
      titled: (key, args) => view().querySelector('h1').textContent === say(key, args),
      alert: () => view().querySelector('[role=alert]')?.textContent || '',
      note: () => view().querySelector('[role=status]')?.textContent || '',
      free: () => view().querySelectorAll('button').every((node) => !node.disabled),
      unsure: () => p.window.SolWrites.unsettledText('unconfirmed'),
      unsent: () => p.window.SolWrites.unsettledText('not_sent'),
      type(name, value) { const node = field(name); assert.ok(node, `the ${name} field is there`); node.value = value; p.doc.dispatch(node, { type: 'input' }); },
      tick() { view().querySelectorAll('input').filter((node) => node.type === 'checkbox').forEach((node) => { node.checked = true; }); },
      async press(key, args, ms = 0) {
        const node = find(key, args);
        assert.ok(node, `${key} is there to press`);
        node.focus();
        p.press(node);
        await settle();
        if (ms) await run(p, ms);
      },
    });
  }

  // The way to the page each change is made on.
  const toConfirm = async (t, { email = 'lab@example.com' } = {}) => {
    await t.press('entry.new.cta');
    await t.press('reach.sme.cta');
    await t.press('existing.move.cta');
    t.type('email', email);
    await t.press('existing.move.cta');
    t.tick();
    t.type('password', 'a long password');
  };
  const toMove = async (t) => {
    await t.press('entry.existing.cta');
    await t.press('existing.move.cta');
    await t.press('reach.sme.cta');
    await t.press('existing.move.cta');
    t.tick();
  };
  const toChange = async (t) => {
    await t.press('handle.title');
    t.type('domain', 'lab.example.com');
    await t.view().querySelectorAll('section').slice(-1)[0].querySelector('button').click();
    await settle();
    t.tick();
    t.type('password', 'a long password');
  };
  const NAME = 'lab-name.solstone.me';
  const named = { rows: [{ label: 'lab-name', did: DID, state: 'parked', attempt: 'attempt-1' }] };
  const toWithdraw = async (t) => {
    await t.press('names');
    await t.press('withdraw_name.button', { handle: NAME });
    t.type('verify', NAME);
  };
  const toDetach = async (t) => {
    await t.press('detach.button');
    t.type('verify', HOST);
  };
  const toReview = async (t) => {
    await t.press('entry.new.cta');
    await t.press('reach.sme.cta');
    t.type('name', 'odd-name');
    await t.press('handle.check.cta');
    t.type('reason', 'it is mine');
  };
  const toRestore = async (t) => {
    await t.press('backup.restore.cta');
    await t.press('reach.sme.cta');
    t.type('file', 'server-1.snapshot');
  };
  const overviewWith = (key) => (t) => t.titled('page.title') && t.has(key);

  // `to` goes to the control, `press` is the change, `done` is the page once it
  // is made, and `kept` is what an unconfirmed one leaves the owner with. One
  // that `tells` can be made and still have something wrong, which the journal
  // then gives a reason for.
  const changes = {
    'start the server': {
      state: stopped, change: 'resume', press: ['start.button'], tells: true, done: (t) => t.shows('running') && t.has('stop.button'), kept: overviewWith('start.button'),
    },
    'stop the server': {
      state: live, change: 'pause', to: (t) => t.press('stop.button'), press: ['stop.confirm.commit'],
      done: (t) => t.has('start.button') && t.note() === t.say('stop.receipt'), kept: overviewWith('stop.button'),
    },
    'check the server': {
      state: live, change: 'verify', press: ['verify'], tells: true,
      done: (t) => t.shows('checked', { time: new Date(1763020860000).toLocaleString(t.p.window.JournalI18n.formatLocale) }), kept: overviewWith('verify'),
    },
    'ask for an approval': {
      state: none, more: { address: { reason_code: 'invalid_token' } }, change: 'enable', to: (t) => t.press('entry.new.cta'), press: ['reach.sme.cta'],
      done: (t) => t.titled('reach.sme.waiting.title') && t.view().querySelector('a')?.href.startsWith(PORTAL), kept: (t) => t.titled('reach.title'), asks: true, stays: true,
    },
    'ask for a review': {
      state: none, change: 'review', to: toReview, press: ['handle.review.cta'],
      done: (t) => t.view().textContent.includes('T-1'), kept: (t) => t.field('reason')?.value === 'it is mine', asks: true, stays: true,
    },
    'create an account': {
      state: none, change: 'confirm', to: toConfirm, press: ['confirm.cta.create_default'], tells: true,
      done: (t) => t.titled('page.title') && t.view().textContent.includes(DID), kept: (t) => t.titled('account') && t.field('email').value === 'lab@example.com',
    },
    'move an account in': {
      state: none, change: 'confirm', to: toMove, press: ['confirm.cta.migrate'], tells: true,
      done: (t) => t.titled('existing.move.title') || t.has('migration.open'), kept: (t) => t.titled('handle.title'),
    },
    'change the handle': {
      state: live, change: 'confirm', to: toChange, press: ['change_handle.cta.apply', { new_handle: 'lab.example.com' }], tells: true,
      done: (t) => t.view().textContent.includes('@lab.example.com') && t.titled('page.title'), kept: (t) => t.field('domain')?.value === 'lab.example.com',
    },
    'give up a name': {
      state: live, more: named, change: 'confirm', to: toWithdraw, press: ['withdraw_name.confirm.commit', { handle: NAME }],
      done: (t) => t.note() === t.say('withdraw_name.receipt', { handle: NAME }), kept: overviewWith('names'),
    },
    'retire the server': {
      state: stopped, change: 'confirm', to: toDetach, press: ['detach.confirm.commit'],
      done: (t) => t.shows('detach.receipt') && !t.has('refresh'), kept: overviewWith('detach.button'),
    },
    'restore a backup': {
      state: none, change: 'restore', to: toRestore, press: ['backup.restore.cta'], tells: true,
      done: (t) => t.titled('page.title') && t.has('stop.button'), kept: (t) => t.field('file')?.value === 'server-1.snapshot', asks: true, stays: true,
    },
  };

  for (const [name, one] of Object.entries(changes)) {
    const start = async (mode, more = {}) => {
      const t = await open(one.state(), { change: one.change, mode, ...clone(one.more || {}), ...more });
      await one.to?.(t);
      return t;
    };

    for (const mode of ['ok', 'commit, then an error', 'commit, then a 500', 'commit, then half a reply', 'commit, then no answer']) {
      await test(`${name}: ${mode} ends as done, sent once`, async () => {
        const t = await start(mode);
        await t.press(...one.press);
        assert.ok(t.sent === 1 && t.commits === 1, `sent once (${t.sent}), made once (${t.commits})`);
        assert.ok(one.done(t), `it shows as done (${t.view().textContent.slice(0, 300)})`);
        const wrong = one.tells && ['commit, then an error', 'commit, then a 500'].includes(mode) ? t.say('failed') : '';
        assert.ok(wrong ? t.alert().startsWith(wrong) : t.alert() === '', `what the journal found wrong is told, and nothing else is (${t.alert()})`);
        assert.ok(t.asked === 0 && t.free(), 'and every control can be used');
        assert.ok(!t.p.storageMap.has('solstone.openWrites'), 'and no question stays open');
      });
    }

    await test(`${name}: no answer and nothing made is said to be unconfirmed, and keeps what was there`, async () => {
      const t = await start('never');
      await t.press(...one.press);
      assert.ok(t.alert().startsWith(t.unsure()), `the shared sentence, not "${t.alert()}"`);
      assert.ok(t.sent === 1 && !one.done(t), 'sent once, and not shown as done');
      assert.ok(one.kept(t), `what was there stays (${t.view().textContent.slice(0, 300)})`);
      assert.ok(t.free(), 'every control can be used');
      t.mode = 'ok';
      if (one.asks) {
        await t.press(...one.press);
        assert.ok(t.asked === 1 && t.sent === 1, `nothing goes again without a yes (asked ${t.asked}, sent ${t.sent})`);
        t.yes = true;
        await t.press(...one.press);
        assert.ok(t.sent === 2 && one.done(t), 'and goes with one');
      }
    });

    await test(`${name}: a busy journal says so and leaves the page as it was`, async () => {
      const t = await start('refused');
      const typed = () => t.view().querySelectorAll('input').map((node) => [node.name, node.value, node.checked]);
      const before = JSON.stringify(typed());
      await t.press(...one.press);
      assert.ok(t.alert().startsWith(t.say('wait')) && !t.alert().includes(t.unsure()), `only the journal's reason, not "${t.alert()}"`);
      assert.strictEqual(JSON.stringify(typed()), before);
      assert.ok(t.free(), 'every control can be used');
      t.mode = 'ok';
      await t.press(...one.press);
      assert.ok(t.sent === 2 && t.asked === 0 && one.done(t), `the same press works, and asks nothing (sent ${t.sent}, asked ${t.asked}, ${t.alert()})`);
    });

    await test(`${name}: a refusal gives the journal's reason, leaves the page as it was, and asks nothing the next time`, async () => {
      const t = await start('refused', { refusal: { reason_code: 'host_required' } });
      const typed = () => JSON.stringify([t.view().querySelector('h1').textContent, ...t.view().querySelectorAll('input').map((node) => [node.name, node.value, node.checked])]);
      const before = typed();
      await t.press(...one.press);
      assert.ok(t.alert().startsWith(t.say('entry.remote.notice')), `the reason, not "${t.alert()}"`);
      assert.strictEqual(typed(), before);
      t.mode = 'ok';
      await t.press(...one.press);
      assert.ok(t.sent === 2 && t.asked === 0 && one.done(t), `the same press goes (sent ${t.sent}, asked ${t.asked}, ${t.alert()})`);
    });

    await test(`${name}: one that never left says so, and leaves the page as it was`, async () => {
      const t = await start('ok');
      const { settle: settled } = t.p.window.SolWrites;
      t.p.window.SolWrites.settle = async () => ({ state: 'not_sent' });
      await t.press(...one.press);
      assert.ok(t.sent === 0 && t.alert().startsWith(t.p.window.SolWrites.unsettledText('not_sent')), `the shared sentence, not "${t.alert()}"`);
      assert.ok(t.free() && one.kept(t) && !one.done(t), 'nothing shows as done, and what was there can be used');
      t.p.window.SolWrites.settle = settled;
      const overview = t.view().querySelector('[data-overview]');
      if (!overview && !one.stays) return;
      if (overview) await one.to?.(t);
      await t.press(...one.press);
      assert.ok(t.sent === 1 && one.done(t), `the next press goes (${t.alert()})`);
    });

    await test(`${name}: a reply that access was taken away asks the journal whether it was, and claims nothing`, async () => {
      const t = await start('revoked');
      await t.press(...one.press);
      assert.ok(t.p.reads('/api/shell').length === 1 && t.p.loads.length === 0, 'asked once, and the page isn\'t taken away by the reply');
      assert.ok(t.sent === 1 && !one.done(t) && !t.alert().includes(t.unsure()), `not done, and not unconfirmed (${t.alert()})`);
    });
  }

  for (const name of ['start the server', 'ask for a review', 'restore a backup', 'ask for an approval']) {
    const one = changes[name];
    await test(`${name}: one that lands after it was called unconfirmed is found by the next press, which sends nothing`, async () => {
      const t = await open(one.state(), { change: one.change, mode: 'late', ...clone(one.more || {}) });
      await one.to?.(t);
      await t.press(...one.press);
      assert.ok(t.alert().startsWith(t.unsure()), 'unconfirmed first');
      t.land();
      t.mode = 'ok';
      await t.press(...one.press);
      assert.ok(t.sent === 1 && t.asked === 0 && one.done(t), `found (sent ${t.sent}, asked ${t.asked}, ${t.view().textContent.slice(0, 200)})`);
    });
  }

  for (const name of ['start the server', 'stop the server', 'create an account', 'change the handle', 'give up a name', 'retire the server', 'restore a backup']) {
    const one = changes[name];
    await test(`${name}: made, and then the state can't be read, isn't told as a failure`, async () => {
      const cut = { on: false };
      const t = await open(one.state(), { change: one.change, ...clone(one.more || {}), before: (p) => p.holds.unshift((call) => {
        // Every read once the change has gone.
        if (cut.on && call.method === 'POST') cut.sent = true;
        if (!cut.sent || call.method !== 'GET') return false;
        Promise.resolve().then(() => call.fail(new TypeError('Failed to fetch')));
        return true;
      }) });
      await one.to?.(t);
      cut.on = true;
      await t.press(...one.press);
      await run(t.p, 12000);
      assert.ok(t.commits === 1 && t.alert() === '' && t.free(), `no failure (${t.alert()})`);
      assert.ok(one.done(t) || !one.kept(t), 'the page has moved on');
      const says = () => t.view().textContent;
      assert.ok(!t.shows('failed'), `nor does the page call it one (${says().slice(0, 300)})`);
      if (!['create an account', 'move an account in', 'restore a backup'].includes(name)) return;
      if (name === 'move an account in') await t.press('refresh');
      else assert.ok(t.shows('wait') && !t.shows('running') && !t.shows('stopped'), `whether it runs isn't known yet (${says().slice(0, 300)})`);
      cut.sent = false;
      cut.on = false;
      t.p.doc.activeElement.blur();
      if (t.has('refresh')) await t.press('refresh');
      assert.ok(t.shows('running') && !t.shows('wait'), `and then it is (${says().slice(0, 300)})`);
    });
  }

  // The page's clock, so that a case can wait out a change's own limit.
  async function timed(t, fn) {
    const real = Date.now;
    const base = real() - t.p.clock.now();
    Date.now = () => base + t.p.clock.now();
    try { await fn(); } finally { Date.now = real; }
  }

  for (const [name, one] of Object.entries(changes)) {
    await test(`${name}: made, an error for a reply, and no read of the state, is unconfirmed and never told as failed`, async () => {
      let gone = false;
      const t = await open(one.state(), { change: one.change, mode: 'commit, then a 500', ...clone(one.more || {}), before: (p) => p.holds.unshift((call) => {
        const action = call.body ? JSON.parse(call.body).action : '';
        const sent = call.method !== 'GET' && (action === one.change || call.url === ENABLE);
        if (gone && !sent) Promise.resolve().then(() => call.fail(new TypeError('Failed to fetch')));
        const cut = gone && !sent;
        gone ||= sent;
        return cut;
      }) });
      await one.to?.(t);
      await timed(t, async () => {
        await t.press(...one.press);
        await run(t.p, 310000, 5000);
      });
      assert.ok(t.commits === 1 && t.sent === 1 && t.free(), 'made once, and free');
      assert.ok(t.alert().startsWith(t.unsure()) && !t.shows('failed'), `nobody knows (${t.alert()})`);
    });
  }

  await test('a journal that can\'t tell whether the server runs isn\'t told as a failure, nor as offline', async () => {
    const t = await open(live({ running: null }));
    assert.ok(t.shows('wait') && !t.shows('failed') && !t.shows('stopped') && !t.shows('running'), t.view().textContent.slice(0, 300));
    assert.ok(t.has('stop.button') && !t.has('start.button'), 'it can still be stopped');
  });

  // ---- the backup, which no read lists

  const backUp = ['backup.snapshot.cta'];
  const savedLine = (t, n) => t.shows('saved', { file: `server-${n}.snapshot` });

  await test('a backup says which file it saved, and still says it after the page is drawn again', async () => {
    const t = await open(live(), { change: 'snapshot' });
    await t.press(...backUp);
    assert.ok(savedLine(t, 1), 'the file is named');
    await t.press('refresh');
    assert.ok(savedLine(t, 1), 'and still is');
    await t.press('verify');
    assert.ok(savedLine(t, 1), 'after a change too');
    await t.press(...backUp);
    assert.ok(savedLine(t, 2) && !savedLine(t, 1), 'a newer one takes its place');
  });

  for (const mode of ['commit, then a 500', 'commit, then half a reply', 'commit, then no answer', 'never']) {
    await test(`a backup: ${mode} is unconfirmed, and never made twice without a yes`, async () => {
      const t = await open(live(), { change: 'snapshot', mode });
      await t.press(...backUp);
      assert.ok(t.alert().startsWith(t.unsure()) && !t.alert().includes(t.say('failed')), `it says so (${t.alert()})`);
      assert.ok(t.sent === 1 && t.free() && t.has(...backUp), 'sent once, and free');
      t.mode = 'ok';
      await t.press(...backUp);
      assert.ok(t.asked === 1 && t.sent === 1, `it asks first (asked ${t.asked}, sent ${t.sent})`);
      t.yes = true;
      await t.press(...backUp);
      assert.ok(t.sent === 2 && t.alert() === '', 'and goes with a yes');
    });
  }

  await test('a backup pressed twice is made once', async () => {
    const t = await open(live(), { change: 'snapshot', mode: 'held' });
    await t.press(...backUp);
    await t.press(...backUp);
    t.answer();
    await settle();
    assert.ok(t.sent === 1 && savedLine(t, 1), 'one request, one file');
  });

  await test('a backup may take minutes, and one that answers after it was given up on still names its file', async () => {
    const t = await open(live(), { change: 'snapshot', mode: 'held' });
    await timed(t, async () => {
      await t.press(...backUp);
      await run(t.p, 240000, 10000);
      assert.ok(t.alert() === '' && !t.free(), 'four minutes on it is still under way');
      await run(t.p, 70000, 10000);
      assert.ok(t.alert().startsWith(t.unsure()) && t.free(), `then it can't be confirmed (${t.alert()})`);
      t.answer();
      await settle();
      assert.ok(savedLine(t, 1) && t.alert() === '', `the file is named and the doubt goes (${t.alert()})`);
    });
  });

  for (const [how, answer, seen] of [
    ['answers', (t) => t.answer(), (t) => t.has('stop.button') && t.alert() === ''],
    ['is refused', (t) => t.refuse(), (t) => t.has('start.button') && t.alert().startsWith(t.say('entry.remote.notice'))],
  ]) {
    await test(`a start that ${how} after it was given up on is shown, and focus stays where it was`, async () => {
      const t = await open(stopped(), { change: 'resume', mode: 'held' });
      await timed(t, async () => {
        await t.press('start.button');
        await run(t.p, 70000, 5000);
        assert.ok(t.alert().startsWith(t.unsure()), `it can't be confirmed (${t.alert()})`);
        t.p.doc.activeElement.blur();
        answer(t);
        await settle();
        assert.ok(seen(t), `what came of it (${t.alert()})`);
        assert.strictEqual(t.p.doc.activeElement.tagName, 'BODY');
      });
    });
  }

  for (const [how, answer, says] of [['answers', (t) => t.answer(), () => ''], ['is refused', (t) => t.refuse(), (t) => t.say('entry.remote.notice')]]) {
    await test(`a start that ${how} after the owner went on to another step leaves that step and focus as they are`, async () => {
      const t = await open(stopped(), { change: 'resume', mode: 'held' });
      await timed(t, async () => {
        await t.press('start.button');
        await run(t.p, 70000, 5000);
        await t.press('detach.button');
        t.type('verify', 'pds.');
        t.p.doc.activeElement.blur();
        answer(t);
        await run(t.p, 1000);
        assert.ok(t.titled('detach.confirm.title') && t.field('verify').value === 'pds.', 'the step stays, with what was typed');
        assert.ok(t.free() && t.alert().startsWith(says(t)), `and only a refusal is told (${t.alert()})`);
        assert.strictEqual(t.p.doc.activeElement.tagName, 'BODY');
      });
    });
  }

  await test('a late answer waits for what the owner is doing by then', async () => {
    const t = await open(stopped(), { change: 'resume', mode: 'held' });
    await timed(t, async () => {
      await t.press('start.button');
      await run(t.p, 70000, 5000);
      let held = null;
      t.p.holds.unshift((call) => { if (held || call.url !== STATE) return false; held = call; return true; });
      await t.press('refresh');
      t.answer();
      await settle();
      assert.ok(!t.free(), 'the owner\'s own read is still out');
      held.answer(clone(t.j.state));
      await settle();
      assert.ok(t.has('stop.button') && t.free(), 'and shows it');
    });
  });

  await test('a backup asked of a server that isn\'t this one any more shows the server there is', async () => {
    const t = await open(live(), { change: 'snapshot', mode: 'refused', refusal: { reason_code: 'stale' } });
    t.j.state.running = false;
    t.j.state.paused = true;
    await t.press(...backUp);
    assert.ok(t.alert().startsWith(t.say('expired')) && t.has('start.button'), `the reason, over the state as it is (${t.alert()})`);
    t.mode = 'ok';
    await t.press(...backUp);
    assert.ok(t.asked === 0 && savedLine(t, 1), 'nothing was made, so nothing is asked');
  });

  // ---- done, and something is wrong all the same

  await test('a server that starts and can\'t be reached shows as running, with the reason', async () => {
    const t = await open(stopped(), { change: 'resume', mode: 'commit, then an error' });
    t.code = 'outside_unreachable';
    await t.press('start.button');
    assert.ok(t.has('stop.button'), 'it runs');
    assert.ok(t.alert().startsWith(t.say('reach.tunnel.unreachable', { tunnel_host: HOST })), `and the reason stands (${t.alert()})`);
  });

  for (const [name, code] of [
    ['check the server', 'identity_pending'], ['check the server', 'address_mismatch'], ['check the server', 'action_failed'], ['create an account', 'identity_pending'],
    ['change the handle', 'dns_unavailable'], ['start the server', 'action_failed'], ['restore a backup', 'start_failed'],
  ]) {
    await test(`${name}: what the journal found wrong afterwards is told, whatever its code (${code})`, async () => {
      const one = changes[name];
      const t = await open(one.state(), { change: one.change, mode: 'commit, then an error' });
      t.code = code;
      await one.to?.(t);
      await t.press(...one.press);
      assert.ok(t.commits === 1 && one.done(t), 'what was made shows');
      assert.ok(t.alert().startsWith(t.say('failed')) && t.has('refresh') && t.free(), `and so does what is wrong (${t.alert()})`);
    });
  }

  for (const mode of ['commit, then no answer', 'commit, then half a reply']) {
    await test(`a check that got as far as the server, and no answer about the account, isn't told as passed (${mode})`, async () => {
      const t = await open(live(), { change: 'verify', mode });
      t.partly = true;
      await t.press('verify');
      assert.ok(changes['check the server'].done(t), 'it was reached, and that shows');
      assert.ok(t.alert().startsWith(t.unsure()) && t.free(), `the rest can't be confirmed (${t.alert()})`);
      t.j.state.verified = { at: t.j.state.checked, did: DID, handle: HOST };
      t.p.doc.activeElement.blur();
      await run(t.p, 31000, 1000);
      assert.ok(t.alert() === '' && t.sent === 1, `until the journal says so (${t.alert()})`);
    });
  }

  await test('a check of a server without an account passes once it is reached', async () => {
    const t = await open(live({ identity: null }), { change: 'verify', mode: 'commit, then no answer' });
    await t.press('verify');
    assert.ok(changes['check the server'].done(t) && t.alert() === '', t.alert());
  });

  await test('a check that finds the server unreachable gives the journal\'s reason', async () => {
    const t = await open(live(), { change: 'verify', mode: 'refused', refusal: { reason_code: 'outside_unreachable' } });
    await t.press('verify');
    assert.ok(t.alert().startsWith(t.say('reach.tunnel.unreachable', { tunnel_host: HOST })), t.alert());
    t.mode = 'ok';
    await t.press('verify');
    assert.ok(t.sent === 2 && t.asked === 0, 'checking again asks nothing');
  });

  await test('a server that was retired elsewhere shows that, and no name is called taken', async () => {
    const t = await open(live(), { change: 'verify', mode: 'refused', refusal: { reason_code: 'unavailable' } });
    t.j.state.retired = true;
    await t.press('verify');
    assert.ok(t.shows('detach.receipt') && t.alert() === '', `only the retired page (${t.alert()})`);
  });

  // A reason that came before anything was made is a refusal. It is the only
  // thing told, and it leaves no question for the next press.
  for (const [name, code, key = 'failed'] of [
    ['create an account', 'stale', 'expired'], ['create an account', 'action_failed'], ['move an account in', 'stale', 'expired'],
    ['change the handle', 'stale', 'expired'], ['change the handle', 'services_unreachable'], ['restore a backup', 'action_failed'],
    ['restore a backup', 'confirm_journal_recovery_key', 'verify.key'], ['ask for a review', 'rate_limited', 'wait'],
    ['check the server', 'action_failed'], ['give up a name', 'stale', 'expired'], ['retire the server', 'stop_pds_first'],
    ['start the server', 'stale', 'expired'], ['stop the server', 'stale', 'expired'],
  ]) {
    const one = changes[name];
    const refused = async () => {
      const t = await open(one.state(), { change: one.change, mode: 'refused', refusal: { reason_code: code }, ...clone(one.more || {}) });
      await one.to?.(t);
      return t;
    };
    await test(`${name}: a reason given before anything was made (${code}) is told, and nothing else`, async () => {
      const t = await refused();
      // The journal can fail to say whether the server runs. That isn't a change.
      if (one.state !== none) t.partway = () => { t.j.state.running = null; };
      await t.press(...one.press);
      assert.ok(t.alert().startsWith(t.say(key)) && !t.alert().includes(t.unsure()), `only the reason (${t.alert()})`);
      assert.ok(t.sent === 1 && t.commits === 0 && t.free() && !t.p.storageMap.has('solstone.openWrites'), 'sent once, free, and nothing stays open');
      assert.ok(t.p.window.document.querySelectorAll('[role=alert]').length === 1, 'told once');
    });
  }
  for (const [name, code, gone] of [
    ['start the server', 'stale', (t) => { t.j.state.running = true; t.j.state.paused = false; }],
    ['give up a name', 'stale', (t) => { t.j.rows = []; }],
    ['ask for an approval', 'service_busy', (t) => { t.j.operation = { phase: 'waiting', portal_url: PORTAL }; }],
  ]) {
    await test(`${name}: a refusal (${code}) of what is there all the same shows it as done`, async () => {
      const one = changes[name];
      const t = await open(one.state(), { change: one.change, mode: 'refused', refusal: { reason_code: code }, ...clone(one.more || {}) });
      await one.to?.(t);
      t.partway = () => gone(t);
      await t.press(...one.press);
      assert.ok(one.done(t) && !t.alert().includes(t.unsure()), `it is there (${t.alert()}, ${t.view().textContent.slice(0, 200)})`);
    });
  }
  await test('a reason the journal gave once it had saved a part doesn\'t say that nothing was done', async () => {
    const t = await open(live(), { change: 'confirm', mode: 'refused', refusal: { reason_code: 'stale' } });
    await toChange(t);
    t.partway = () => { Object.assign(t.j.state, { pending: true, plan: { ...t.j.state.plan, kind: 'domain', handle: 'lab.example.com' } }); };
    await t.press('change_handle.cta.apply', { new_handle: 'lab.example.com' });
    assert.ok(t.alert().startsWith(t.unsure()) && t.alert().includes(t.say('expired')), t.alert());
  });

  await test('an account that was made in part shows the server, and what is left', async () => {
    const t = await open(none(), { change: 'confirm', mode: 'refused', refusal: { reason_code: 'start_pending' } });
    await toConfirm(t);
    t.partway = () => { t.j.state = live({ identity: null, running: false }); };
    await t.press('confirm.cta.create_default');
    assert.ok(t.has('start.button') && t.alert().startsWith(t.unsure()) && t.alert().includes(t.say('wait')), `the server's page (${t.alert()})`);
  });

  await test('a password that was wrong, once the server is there, doesn\'t cost the email address', async () => {
    const t = await open(none(), { change: 'confirm', mode: 'refused', refusal: { reason_code: 'action_failed' } });
    await toConfirm(t);
    t.partway = () => { t.j.state = live({ identity: null }); };
    await t.press('confirm.cta.create_default');
    assert.ok(t.alert().startsWith(t.unsure()), t.alert());
    await t.press('entry.new.cta');
    await t.press('existing.move.cta');
    assert.strictEqual(t.field('email')?.value, 'lab@example.com');
  });

  await test('an approval that ran out keeps what was typed and can be asked for again', async () => {
    const t = await open(none(), { change: 'confirm', mode: 'refused', refusal: { reason_code: 'stale' } });
    await toConfirm(t);
    await t.press('confirm.cta.create_default');
    assert.ok(t.alert().startsWith(t.say('expired')) && !t.alert().includes(t.unsure()), t.alert());
    assert.strictEqual(t.field('email')?.value, 'lab@example.com');
    t.mode = 'ok';
    await t.press('existing.move.cta');
    t.tick();
    t.type('password', 'a long password');
    await t.press('confirm.cta.create_default');
    assert.ok(t.sent === 2 && t.asked === 0 && t.commits === 1, 'a new approval is a new act');
    assert.ok(t.bodies[0].token !== t.bodies[1].token, 'with its own token');
  });

  await test('no password is kept for a change that is still open', async () => {
    const t = await open(none(), { change: 'confirm', mode: 'held' });
    const { settle: real } = t.p.window.SolWrites;
    const kept = [];
    t.p.window.SolWrites.settle = (ctx, options) => { kept.push(options.intent, options.subject, options.kind); return real(ctx, options); };
    await toConfirm(t);
    await t.press('confirm.cta.create_default');
    assert.ok(t.bodies[0].password === 'a long password', 'the journal gets it');
    assert.ok(kept.length === 3 && !kept.join(' ').includes('a long password'), 'and nothing else does');
  });

  // ---- the page that waits for an approval

  const waiting = async (more = {}) => {
    const t = await open(none(), { change: 'enable', address: { reason_code: 'invalid_token' }, ...more });
    await t.press('entry.new.cta');
    await t.press('reach.sme.cta');
    return t;
  };

  await test('an approval that is open already is shown, with its link', async () => {
    const t = await waiting({ mode: 'refused', refusal: { reason_code: 'service_busy' }, operation: { phase: 'waiting', portal_url: PORTAL } });
    assert.ok(t.titled('reach.sme.waiting.title'), `the page that waits (${t.alert()})`);
    assert.ok(t.view().querySelector('a')?.href.startsWith(PORTAL), 'and its link');
  });

  await test('an approval that is only starting gets its link when there is one', async () => {
    const t = await waiting({ mode: 'refused', refusal: { reason_code: 'service_busy' }, operation: { phase: 'starting' } });
    assert.ok(!t.view().querySelector('a'), 'none yet');
    t.j.operation = { phase: 'waiting', portal_url: PORTAL };
    await run(t.p, 6000);
    assert.strictEqual(t.view().querySelectorAll('a').length, 1);
  });

  await test('waiting goes on after a read got no answer, and moves on once it is approved', async () => {
    const t = await waiting();
    const cut = { on: true };
    t.p.holds.unshift((call) => {
      if (!cut.on || call.method !== 'GET') return false;
      Promise.resolve().then(() => call.fail(new TypeError('Failed to fetch')));
      return true;
    });
    await run(t.p, 10000);
    assert.ok(t.titled('reach.sme.waiting.title') && t.alert() === '', `it still waits (${t.alert()})`);
    cut.on = false;
    t.j.operation = { phase: 'enabled' };
    t.j.address = { host: HOST };
    await run(t.p, 5000);
    assert.ok(t.titled('handle.title'), 'then the next step');
  });

  await test('waiting ends in words when the approval wasn\'t given, and asks nothing after', async () => {
    const t = await waiting();
    t.j.operation = { phase: 'denied' };
    await run(t.p, 5000);
    assert.ok(t.titled('reach.title') && t.note() === t.say('reach.sme.notyet'), t.note());
    const asked = t.p.reads(ENABLE).length;
    await run(t.p, 10000);
    assert.strictEqual(t.p.reads(ENABLE).length, asked);
  });

  await test('an approval that comes in just after the owner went back leaves the page alone', async () => {
    const t = await waiting();
    let held = null;
    t.p.holds.unshift((call) => { if (held || call.method !== 'GET' || call.url !== ENABLE) return false; held = call; return true; });
    await run(t.p, 3000);
    await t.press('entry.back');
    t.j.address = { host: HOST };
    held.answer({ operation: { phase: 'enabled' } });
    await settle();
    assert.ok(t.titled('page.title') && t.has('entry.new.cta'), 'the first page stays');
  });

  await test('waiting never turns a control off, rests while the page is hidden, and stops when the owner goes back', async () => {
    const t = await waiting();
    t.p.holds.unshift((call) => call.method === 'GET' && call.url === ENABLE);
    await run(t.p, 3000);
    assert.ok(t.free(), 'a read that is out turns nothing off');
    const u = await waiting();
    u.p.hide(true);
    const asked = u.p.reads(ENABLE).length;
    await run(u.p, 10000);
    assert.strictEqual(u.p.reads(ENABLE).length, asked);
    u.p.hide(false);
    await run(u.p, 3000);
    assert.ok(u.p.reads(ENABLE).length > asked, 'and asks again after');
    await u.press('entry.back');
    const after = u.p.reads(ENABLE).length;
    u.j.operation = { phase: 'enabled' };
    await run(u.p, 10000);
    assert.ok(u.p.reads(ENABLE).length === after && u.titled('page.title'), 'the page the owner went to stays');
  });

  // ---- "check again", and answers out of order

  await test('"check again" beside an error keeps the step the owner is on', async () => {
    const t = await open(none(), { change: 'tunnel', mode: 'refused', refusal: { reason_code: 'outside_unreachable' } });
    await t.press('entry.new.cta');
    t.type('host', 'server.example.com');
    t.type('ingress', '9000');
    await t.press('reach.tunnel.check.cta');
    assert.ok(t.alert().startsWith(t.say('reach.tunnel.unreachable', { tunnel_host: 'server.example.com' })), t.alert());
    await t.press('refresh');
    assert.ok(t.titled('reach.title') && t.alert() === '', 'the same step, without the error');
    assert.deepStrictEqual([t.field('host').value, t.field('ingress').value], ['server.example.com', '9000']);
    assert.strictEqual(t.p.doc.activeElement.tagName, 'H1');
  });

  await test('"check again" shows a server that is there now', async () => {
    const t = await open(none(), { change: 'tunnel', mode: 'refused', refusal: { reason_code: 'outside_unreachable' } });
    await t.press('entry.new.cta');
    t.type('host', 'server.example.com');
    await t.press('reach.tunnel.check.cta');
    t.j.state = live();
    await t.press('refresh');
    assert.ok(t.has('stop.button'), 'its page');
  });

  await test('a first read that fails says so, and "check again" opens the page', async () => {
    const t = await open({ reason_code: 'x' }, { before: (p) => { p.statuses.push([(call) => call.url === STATE && p.reads(STATE).length < 2, 409]); } });
    assert.ok(t.alert().startsWith(t.say('failed')), t.alert());
    assert.deepStrictEqual(t.p.ready, ['error']);
    t.j.state = live();
    await t.press('refresh');
    assert.ok(t.has('stop.button') && t.alert() === '', 'the page opens');
  });

  await test('a first read the journal answers with a reason gives the reason', async () => {
    const t = await open({ success: false, reason_code: 'unavailable' }, { before: (p) => { p.statuses.push([(call) => call.url === STATE, 409]); } });
    assert.ok(t.alert() !== '' && t.has('refresh'), 'an error with a way on');
  });

  await test('an older answer about the server never replaces a newer one', async () => {
    const t = await open(live());
    let held = null;
    t.p.holds.unshift((call) => { if (held || call.url !== STATE) return false; held = call; return true; });
    await run(t.p, 30000, 5000);
    assert.ok(held, 'the timed read is out');
    const old = clone(t.j.state);
    await t.press('stop.button');
    await t.press('stop.confirm.commit');
    assert.ok(t.has('start.button'), 'stopped');
    held.answer(old);
    await settle();
    await t.press('detach.button');
    await t.press('detach.confirm.keep');
    assert.ok(t.has('start.button') && !t.has('stop.button'), 'and it stays stopped');
  });

  // ---- the timed redraw

  await test('a timed read redraws only what changed, and leaves focus alone', async () => {
    const t = await open(live());
    t.p.doc.activeElement.blur();
    const before = t.p.mutations();
    await run(t.p, 61000, 1000);
    assert.ok(t.p.reads(STATE).length >= 3 && t.p.mutations() === before, 'nothing changed, so nothing is drawn');
    Object.assign(t.j.state, { running: false, paused: true });
    await run(t.p, 31000, 1000);
    assert.ok(t.has('start.button'), 'a change is');
    assert.strictEqual(t.p.doc.activeElement.tagName, 'BODY');
  });

  await test('a timed read leaves a control in use, an open section and an error as they are', async () => {
    const t = await open(live(), { change: 'verify', mode: 'refused' });
    t.view().querySelector('details').open = true;
    Object.assign(t.j.state, { running: false, paused: true });
    await run(t.p, 31000, 1000);
    assert.ok(t.has('stop.button') && t.view().querySelector('details').open, 'an open section stays');
    const u = await open(live(), { change: 'verify', mode: 'refused' });
    u.view().querySelector('button').focus();
    Object.assign(u.j.state, { running: false, paused: true });
    await run(u.p, 31000, 1000);
    assert.ok(u.has('stop.button'), 'a control in use stays');
    const v = await open(live(), { change: 'verify', mode: 'refused', refusal: { reason_code: 'outside_unreachable' } });
    await v.press('verify');
    const said = v.alert();
    v.p.doc.activeElement.blur();
    v.j.state.cleanup = true;
    await run(v.p, 31000, 1000);
    assert.ok(said !== '' && v.alert() === said && !v.shows('cleanup'), 'an error stays, over the page it is about');
  });

  await test('a control the owner took hold of while the timed read was out stays', async () => {
    const t = await open(live());
    let held = null;
    t.p.holds.unshift((call) => { if (held || call.url !== STATE) return false; held = call; return true; });
    await run(t.p, 30000, 5000);
    t.view().querySelector('details').open = true;
    held.answer({ ...clone(t.j.state), running: false, paused: true });
    await settle();
    assert.ok(t.has('stop.button') && t.view().querySelector('details').open, 'the section stays open');
    t.view().querySelector('details').open = false;
    t.j.state = stopped();
    await run(t.p, 31000, 1000);
    assert.ok(t.has('start.button'), 'and the next read draws it');
  });

  // ---- what a read shows was there before, or was somebody else's

  const mark = (t) => t.p.storageMap.get('solstone.openWrites') || '';
  const lines = (t) => t.p.window.SolWrites.unsettledText('not_sent');

  await test('a check made elsewhere since the page was drawn isn\'t proof of this one', async () => {
    const t = await open(live(), { change: 'verify', mode: 'never' });
    t.j.state.checked += 600;
    await t.press('verify');
    assert.ok(t.sent === 1 && t.alert().startsWith(t.unsure()), `unconfirmed (${t.alert()})`);
  });

  for (const [name, elsewhere] of [
    ['create an account', () => live()],
    ['move an account in', () => live({ identity: null })],
    ['change the handle', () => live({ identity: { did: DID, handle: 'lab.example.com', state: 'active' } })],
  ]) {
    await test(`${name}: a server set up elsewhere since isn't told as this one's`, async () => {
      const one = changes[name];
      const t = await open(one.state(), { change: one.change, mode: 'never' });
      await one.to(t);
      t.j.state = elsewhere();
      await t.press(...one.press);
      assert.ok(t.sent === 1 && t.alert().startsWith(t.unsure()), `unconfirmed (${t.alert()})`);
      assert.ok(t.titled('page.title') && t.has('stop.button'), 'over the server there is');
    });
  }

  await test('a backup isn\'t restored over a server that is there by now, which shows instead', async () => {
    const t = await open(none(), { change: 'restore' });
    await toRestore(t);
    t.j.state = live();
    await t.press('backup.restore.cta');
    assert.ok(t.sent === 0 && t.alert().startsWith(lines(t)) && t.has('stop.button'), `nothing sent (${t.sent}, ${t.alert()})`);
  });

  await test('a restore ends what was typed for another way in, unless it was refused', async () => {
    for (const [mode, left] of [['ok', false], ['refused', true]]) {
      const t = await open(none(), { change: 'restore', mode, refusal: { reason_code: 'invalid_backup' } });
      await t.press('backup.restore.cta');
      t.type('host', 'pds.example.com');
      await t.press('reach.sme.cta');
      t.type('file', 'server-1.snapshot');
      assert.strictEqual(t.p.kept().unfinished, true);
      await t.press('backup.restore.cta');
      assert.deepStrictEqual([t.sent, t.p.kept().unfinished], [1, left], mode);
      assert.strictEqual(t.view().textContent.includes('pds.example.com'), false, mode);
    }
  });

  await test('what was typed says it is on its way with the change that has it, and not once that was refused', async () => {
    for (const [mode, out] of [['held', 'going'], ['never', null], ['refused', null]]) {
      const t = await open(none(), { change: 'restore', mode, refusal: { reason_code: 'invalid_backup' } });
      await t.press('backup.restore.cta');
      t.type('host', 'pds.example.com');
      await t.press('reach.sme.cta');
      t.type('file', 'server-1.snapshot');
      const at = () => [t.p.kept().unfinished, t.p.window.SolWrites.standing(t.p.kept().out)];
      assert.deepStrictEqual(at(), [true, null], 'only typed');
      await t.press('backup.restore.cta');
      assert.deepStrictEqual([t.sent, ...at()], [1, true, out], mode);
    }
  });

  await test('a reason typed for a review says it is on its way with it, and not once that was refused', async () => {
    for (const [mode, out] of [['held', 'going'], ['refused', null]]) {
      const t = await open(none(), { change: 'review', mode });
      await toReview(t);
      const at = () => [t.p.kept().unfinished, t.p.window.SolWrites.standing(t.p.kept().out)];
      assert.deepStrictEqual(at(), [true, null], 'only typed');
      await t.press('handle.review.cta');
      assert.deepStrictEqual([t.sent, ...at()], [1, true, out], mode);
      if (out) t.type('reason', 'it is mine, and more');
      assert.deepStrictEqual(at(), [true, null], `${mode}: more was typed`);
    }
  });

  await test('what went as the owner left is still known to be on its way when they leave again, and until it has ended', async () => {
    for (const what of ['restore', 'review']) {
      const t = await open(none(), { change: what, mode: 'held' });
      if (what === 'review') {
        await toReview(t);
        await t.press('handle.review.cta');
      } else {
        await t.press('backup.restore.cta');
        t.type('host', 'pds.example.com');
        await t.press('reach.sme.cta');
        t.type('file', 'server-1.snapshot');
        await t.press('backup.restore.cta');
      }
      const at = () => [t.p.kept().unfinished, t.p.window.SolWrites.standing(t.p.kept().out)];
      assert.deepStrictEqual(at(), [true, 'going'], what);
      for (let trip = 1; trip <= 2; trip += 1) {
        const { state, out } = t.p.kept();
        t.p.leave();
        t.p.window.solPlaces = new Proxy({ arriving: () => JSON.parse(JSON.stringify(state)), arrivingOut: () => out }, { get: (places, name) => places[name] || (() => null) });
        await t.p.arrive('/app/atmosphere/');
        assert.deepStrictEqual([t.sent, ...at()], [1, true, 'going'], `${what}, trip ${trip}`);
      }
      // A review has its field only once the name has been looked up again.
      t.type(what === 'review' ? 'name' : 'file', 'something-else');
      assert.deepStrictEqual(at(), [true, null], `${what}: other words went with nothing`);
      t.p.leave();
    }
  });

  await test('a reason that went as the owner left isn\'t called unsaved once the review shows', async () => {
    const t = await open(none(), { change: 'review', mode: 'held' });
    await toReview(t);
    await t.press('handle.review.cta');
    const { state, out } = t.p.kept();
    const reason = () => t.p.kept().state.step?.typed?.reason;
    t.p.leave();
    // The shell hands back what the view gave it, and has nothing to say to the router.
    t.p.window.solPlaces = new Proxy({ arriving: () => state, arrivingOut: () => out }, { get: (places, name) => places[name] || (() => null) });
    await t.p.arrive('/app/atmosphere/');
    assert.strictEqual(reason(), 'it is mine');
    t.answer();
    await settle();
    await t.press('handle.check.cta');
    assert.ok(t.view().textContent.includes('T-1'), 'the review shows');
    assert.deepStrictEqual([reason(), t.sent], [undefined, 1]);
  });

  await test('what is typed for another way to a handle doesn\'t go with a review', async () => {
    const t = await open(none(), { change: 'review', mode: 'held' });
    await toReview(t);
    t.type('domain', 'romeo.example.test');
    await t.press('handle.review.cta');
    const at = () => [t.p.kept().unfinished, t.p.window.SolWrites.standing(t.p.kept().out)];
    assert.deepStrictEqual([t.sent, ...at()], [1, true, null], 'the domain was never sent');
    t.type('domain', '');
    assert.deepStrictEqual(at(), [true, 'going'], 'all that is left went');
  });

  await test('a server that appears while the owner is asked about an earlier restore keeps the next one from going', async () => {
    const t = await open(none(), { change: 'restore', mode: 'never' });
    await toRestore(t);
    await t.press('backup.restore.cta');
    Object.assign(t, { mode: 'ok', yes: true, meanwhile: () => { t.j.state = live({ host: 'other.solstone.me' }); } });
    await t.press('backup.restore.cta');
    assert.ok(t.asked === 1 && t.sent === 1 && t.alert().startsWith(lines(t)), `asked ${t.asked}, sent ${t.sent}, ${t.alert()}`);
    assert.ok(t.view().textContent.includes('other.solstone.me'), 'that server shows');
  });

  await test('a review that is open by now is shown, and the new reason isn\'t called sent', async () => {
    const t = await open(none(), { change: 'review' });
    await toReview(t);
    t.j.tickets['odd-name'] = { ticket: 'T-0', expires: 1763020800000 };
    await t.press('handle.review.cta');
    assert.ok(t.sent === 0 && t.view().textContent.includes('T-0') && t.alert().startsWith(lines(t)), `sent ${t.sent}, ${t.alert()}`);
  });

  for (const [what, row] of [
    ['is on its way to being used', { state: 'publishing', attempt: 'attempt-1' }],
    ['was taken again', { state: 'parked', attempt: 'attempt-2' }],
  ]) {
    await test(`a name that ${what} isn't told as given up`, async () => {
      const t = await open(live(), { ...clone(named), change: 'confirm', mode: 'never' });
      await toWithdraw(t);
      Object.assign(t.j.rows[0], row);
      await t.press('withdraw_name.confirm.commit', { handle: NAME });
      assert.ok(t.sent === 1 && t.alert().startsWith(t.unsure()), `unconfirmed (${t.alert()}, ${t.note()})`);
    });
  }

  await test('a name that is being taken down is told as that', async () => {
    const t = await open(live(), { ...clone(named), change: 'confirm', mode: 'never' });
    await toWithdraw(t);
    t.j.rows[0].state = 'retiring';
    await t.press('withdraw_name.confirm.commit', { handle: NAME });
    assert.ok(t.note() === t.say('cleanup') && t.alert() === '', `${t.note()} ${t.alert()}`);
  });

  // ---- a press that sent nothing, because the one before it was done

  await test('a backup that was saved after the owner left is named by the next press, which says that it made none', async () => {
    const t = await open(live(), { change: 'snapshot', mode: 'held' });
    await timed(t, async () => {
      await t.press(...backUp);
      await run(t.p, 310000, 10000);
      assert.ok(t.alert().startsWith(t.unsure()), 'unconfirmed first');
      t.p.leave();
      await settle();
      t.answer();
      await settle();
      await t.p.arrive('/app/atmosphere/');
      t.mode = 'ok';
      await t.press(...backUp);
      assert.ok(t.sent === 1 && savedLine(t, 1) && t.alert().startsWith(lines(t)), `sent ${t.sent}, ${t.alert()}`);
      await t.press(...backUp);
      assert.ok(t.sent === 2 && savedLine(t, 2) && t.alert() === '', 'and the one after makes one');
    });
  });

  await test('a check asked for after a lost one that was made after all is made too', async () => {
    const t = await open(live(), { change: 'verify', mode: 'late' });
    await t.press('verify');
    t.land();
    t.mode = 'ok';
    await t.press('verify');
    assert.ok(t.sent === 2 && t.commits === 2 && t.asked === 0 && t.alert() === '', `sent ${t.sent}, asked ${t.asked}, ${t.alert()}`);
  });

  for (const [name, press] of [['start the server', ['start.button']], ['restore a backup', ['backup.restore.cta']], ['ask for an approval', ['reach.sme.cta']], ['give up a name', ['withdraw_name.confirm.commit', { handle: NAME }]]]) {
    await test(`${name}: one that lands after it was called unconfirmed is shown without a press, and leaves nothing open`, async () => {
      const one = changes[name];
      const t = await open(one.state(), { change: one.change, mode: 'late', ...clone(one.more || {}) });
      await one.to?.(t);
      await t.press(...press);
      assert.ok(t.alert().startsWith(t.unsure()) && mark(t) !== '', 'unconfirmed first');
      t.p.doc.activeElement.blur();
      t.land();
      await run(t.p, 32000, 1000);
      assert.ok(one.done(t) && t.alert() === '', `it shows (${t.alert()})`);
      assert.ok(mark(t) === '' && t.sent === 1, `nothing is open (${mark(t)})`);
    });
  }

  // The journal can be busy with the very change nobody could confirm.
  for (const locked of [false, true]) {
    for (const how of ['the journal is busy', 'what is there can\'t be read']) {
      await test(`a restore still at work while ${how} on the next press${locked ? ', after a lock' : ''}, shows once it is done`, async () => {
        const t = await open(none(), { change: 'restore', mode: locked ? 'held' : 'late' });
        await toRestore(t);
        await timed(t, async () => {
          await t.press('backup.restore.cta');
          const land = locked ? t.answer : t.land;
          if (locked) {
            t.p.lock();
            await run(t.p, 3000);
            t.p.unlock();
            await run(t.p, 3000);
          }
          assert.ok(t.alert().startsWith(t.unsure()), `unconfirmed first (${t.alert()})`);
          Object.assign(t, { mode: 'refused', yes: true });
          const cut = (call) => {
            if (call.url !== STATE) return false;
            Promise.resolve().then(() => call.fail(new TypeError('Failed to fetch')));
            return true;
          };
          if (how !== 'the journal is busy') t.p.holds.unshift(cut);
          await t.press('backup.restore.cta', {}, locked ? 32000 : 12000);
          assert.ok(t.alert() !== '' && t.free(), 'the press has ended');
          if (locked) assert.ok(t.sent === 1 && t.alert().startsWith(t.unsent()), `not sent past the one at work (${t.sent}, ${t.alert()})`);
          else if (how === 'the journal is busy') assert.ok(t.sent === 2 && t.alert().startsWith(t.say('wait')), `busy (${t.sent}, ${t.alert()})`);
          if (how !== 'the journal is busy') t.p.holds.splice(t.p.holds.indexOf(cut), 1);
          t.p.doc.activeElement.blur();
          land();
          await run(t.p, 35000, 1000);
          assert.ok(t.commits === 1 && changes['restore a backup'].done(t) && t.alert() === '', `the server, and nothing over it (${t.alert()})`);
        });
      });
    }
  }

  for (const name of ['start the server', 'move an account in']) {
    const one = changes[name];
    await test(`${name}: "this takes a little longer" isn't said any more once the server runs`, async () => {
      const t = await open(one.state(), { change: one.change, mode: 'refused', refusal: { reason_code: 'start_pending' } });
      await one.to?.(t);
      t.partway = () => {
        if (name === 'start the server') t.j.state.paused = false;
        else t.j.state = live({ identity: null, running: false, plan: { host: HOST, ingress: '', purpose: 'move', kind: 'default', handle: HOST } });
      };
      await t.press(...one.press);
      assert.ok(t.alert().includes(t.say('wait')), `it is said first (${t.alert()})`);
      t.j.state.running = true;
      t.p.doc.activeElement.blur();
      await run(t.p, 32000, 1000);
      assert.ok(t.commits === 0 && t.sent === 1 && one.done(t) && t.alert() === '', `it runs, and that is all (${t.alert()})`);
    });
  }

  await test('an account that is there, on a server that takes longer to start, says so', async () => {
    const one = changes['create an account'];
    const t = await open(one.state(), { change: one.change, mode: 'refused', refusal: { reason_code: 'start_pending' } });
    await one.to(t);
    t.partway = () => { t.j.state = live({ running: false }); };
    await t.press(...one.press);
    assert.ok(one.done(t) && t.alert().startsWith(t.say('wait')), t.alert());
  });

  // ---- the reply that comes after all

  await test('a refusal that comes while the owner is doing something else is told afterwards', async () => {
    const t = await open(stopped(), { change: 'resume', mode: 'held' });
    await timed(t, async () => {
      await t.press('start.button');
      await run(t.p, 70000, 5000);
      let held = null;
      t.p.holds.unshift((call) => { if (held || call.url !== STATE) return false; held = call; return true; });
      await t.press('refresh');
      t.refuse();
      await settle();
      held.answer(clone(t.j.state));
      await settle();
      assert.ok(t.alert().startsWith(t.say('entry.remote.notice')) && t.free(), `the reason (${t.alert()})`);
    });
  });

  await test('a reason from before anything was made that comes after it was given up on takes the place of "couldn\'t confirm"', async () => {
    const t = await open(none(), { change: 'restore', mode: 'held' });
    await toRestore(t);
    await timed(t, async () => {
      await t.press('backup.restore.cta');
      await run(t.p, 310000, 5000);
      assert.ok(t.alert().startsWith(t.unsure()), 'unconfirmed first');
      t.p.calls.filter((call) => (call.body || '').includes('"restore"')).forEach((call) => call.answer({ success: false, reason_code: 'confirm_journal_recovery_key' }, 409));
      await run(t.p, 1000);
      assert.ok(t.alert().startsWith(t.say('verify.key')) && t.free(), t.alert());
      assert.strictEqual(t.field('file').value, 'server-1.snapshot');
      t.mode = 'ok';
      await t.press('backup.restore.cta');
      assert.ok(t.sent === 2 && t.asked === 0 && t.has('stop.button'), `and nothing is asked (${t.asked})`);
    });
  });

  await test('an owner who leaves while the journal is asked what an error left is told that nobody knows', async () => {
    const t = await open(live(), { change: 'pause', mode: 'held' });
    await t.press('stop.button');
    await t.press('stop.confirm.commit');
    t.p.holds.unshift((call) => call.url.startsWith(STATE));
    t.p.calls.filter((call) => (call.body || '').includes('"pause"')).forEach((call) => call.answer({ success: false, reason_code: 'stale' }, 409));
    await run(t.p, 500);
    t.p.leave();
    await run(t.p, 500);
    assert.deepStrictEqual(t.p.notices.map((notice) => notice.title), [t.unsure()]);
  });

  for (const [name, seen] of [
    ['ask for an approval', changes['ask for an approval'].done],
    ['ask for a review', changes['ask for a review'].done],
    ['give up a name', changes['give up a name'].done],
    ['move an account in', (t) => t.titled('existing.move.title') && t.view().textContent.includes('invite-1')],
  ]) {
    await test(`${name}: a reply that comes after it was given up on is drawn like any other`, async () => {
      const one = changes[name];
      const t = await open(one.state(), { change: one.change, mode: 'held', ...clone(one.more || {}) });
      await timed(t, async () => {
        await one.to(t);
        await t.press(...one.press);
        await run(t.p, 130000, 5000);
        assert.ok(t.alert().startsWith(t.unsure()), `unconfirmed first (${t.alert()})`);
        t.answer();
        await settle();
        assert.ok(seen(t) && t.alert() === '', `it shows (${t.alert()}, ${t.view().textContent.slice(0, 200)})`);
      });
    });
  }

  await test('a reply that comes after all leaves an owner who is writing where they are', async () => {
    const t = await open(none(), { change: 'enable', mode: 'held', address: { reason_code: 'invalid_token' } });
    await timed(t, async () => {
      await t.press('entry.new.cta');
      await t.press('reach.sme.cta');
      await run(t.p, 70000, 5000);
      t.type('host', 'server.example.com');
      t.field('host').focus();
      t.answer();
      await settle();
      assert.ok(t.titled('reach.title') && t.field('host').value === 'server.example.com' && t.alert() === '', `${t.alert()}`);
    });
  });

  // How a change ended takes the place of "couldn't confirm" above what the
  // owner is typing, and leads to the page it would have been drawn on.
  for (const [name, field, outcome] of [
    ['create an account', 'email', (t) => t.say('running')], ['move an account in', 'domain', (t) => t.say('running')],
    ['restore a backup', 'file', (t) => t.say('running')], ['change the handle', 'domain', () => '@lab.example.com'],
    ['ask for an approval', 'host', (t) => t.say('reach.sme.waiting.title')], ['ask for a review', 'reason', () => 'T-1'],
  ]) {
    for (const how of ['a read shows it', 'it is seen after a lock', 'its reply comes']) {
      await test(`${name}: made after all while the owner is typing there (${how}) is told above that`, async () => {
        const one = changes[name];
        const t = await open(one.state(), { change: one.change, mode: how === 'its reply comes' ? 'held' : 'late', ...clone(one.more || {}) });
        await one.to(t);
        await timed(t, async () => {
          await t.press(...one.press);
          if (how === 'its reply comes') await run(t.p, 310000, 5000);
          assert.ok(t.alert().startsWith(t.unsure()), `unconfirmed first (${t.alert()})`);
          t.type(field, 'typed');
          t.field(field).focus();
          const title = t.view().querySelector('h1').textContent;
          if (how === 'its reply comes') t.answer();
          else t.land();
          if (how === 'it is seen after a lock') { t.p.lock(); await run(t.p, 1000); t.p.unlock(); }
          await run(t.p, 45000, 1000);
          assert.ok(t.view().querySelector('h1').textContent === title && t.field(field).value === 'typed', 'the step stays, with what was typed');
          assert.ok(t.alert() === '' && t.note().includes(outcome(t)), `the outcome is told (${t.alert()}, ${t.note()})`);
          assert.ok(t.free() && t.sent === 1, 'sent once, and free');
          await t.press('refresh');
          assert.ok(one.done(t), `and leads to it (${t.view().textContent.slice(0, 200)})`);
        });
      });
    }
  }

  for (const [name, one] of Object.entries(changes).filter(([, each]) => each.asks)) {
    await test(`${name}: one that lands while the owner is asked about it isn't sent again, and shows as done`, async () => {
      const t = await open(one.state(), { change: one.change, mode: 'late', ...clone(one.more || {}) });
      await one.to(t);
      await t.press(...one.press);
      assert.ok(t.alert().startsWith(t.unsure()), 'unconfirmed first');
      Object.assign(t, { mode: 'ok', yes: true, meanwhile: () => t.land() });
      await t.press(...one.press);
      assert.ok(t.asked === 1 && t.sent === 1 && t.commits === 1, `asked ${t.asked}, sent ${t.sent}`);
      assert.ok(one.done(t) && t.alert() === '' && t.free(), `it shows (${t.alert()})`);
    });
  }

  // ---- a press that never went

  await test('a check that can\'t read what was there before isn\'t sent, and says so', async () => {
    const t = await open(live(), { change: 'verify' });
    let cut = true;
    t.p.holds.unshift((call) => {
      if (!cut || call.url !== STATE) return false;
      Promise.resolve().then(() => call.fail(new TypeError('Failed to fetch')));
      return true;
    });
    await t.press('verify', {}, 12000);
    assert.ok(t.sent === 0 && t.alert().startsWith(lines(t)) && t.free(), `sent ${t.sent}, ${t.alert()}`);
    cut = false;
    await t.press('verify');
    assert.ok(t.sent === 1 && t.asked === 0 && t.alert() === '', 'and the next press goes');
  });

  for (const [name, test_] of [['check the server', (call) => call.url === STATE], ['restore a backup', (call) => call.url === STATE], ['ask for an approval', (call) => call.method === 'POST' && JSON.parse(call.body).action === 'address']]) {
    await test(`${name}: an owner who leaves before it goes is told that it didn't`, async () => {
      const one = changes[name];
      const t = await open(one.state(), { change: one.change, ...clone(one.more || {}) });
      await one.to?.(t);
      let held = null;
      t.p.holds.unshift((call) => { if (held || !test_(call)) return false; held = call; return true; });
      await t.press(...one.press);
      assert.ok(held, 'the read before it is out');
      t.p.leave();
      await settle();
      held.answer(name === 'ask for an approval' ? { success: false, reason_code: 'invalid_token' } : clone(t.j.state), name === 'ask for an approval' ? 409 : 200);
      await settle();
      assert.ok(t.sent === 0, `nothing went (${t.sent})`);
      assert.strictEqual(t.p.notices.filter((notice) => notice.title === lines(t)).length, 1);
    });
  }

  await test('a first read with no answer is made again when the link is back', async () => {
    let cut = true;
    const t = await open(live(), { before: (p) => p.holds.unshift((call) => {
      if (!cut || call.url !== STATE) return false;
      Promise.resolve().then(() => call.fail(new TypeError('Failed to fetch')));
      return true;
    }) });
    await run(t.p, 12000);
    assert.deepStrictEqual(t.p.ready, ['error']);
    t.p.lose();
    cut = false;
    t.p.link();
    await run(t.p, 2000);
    assert.ok(t.has('stop.button') && t.alert() === '', `the page opens (${t.alert()})`);
  });

  await test('a change that a newer one took over from draws nothing', async () => {
    const t = await open(live());
    const asked = t.p.reads(STATE).length;
    t.p.window.SolWrites.settle = async () => ({ state: 'dropped' });
    await t.press('verify');
    assert.ok(t.alert() === '' && t.free() && t.p.reads(STATE).length === asked, `no words, no read (${t.alert()})`);
  });

  // ---- away, and back

  for (const [how, end, says] of [['refused', (t) => t.refuse(), (t) => t.say('entry.remote.notice')], ['made', (t) => t.answer(), () => '']]) {
    await test(`a return while a change is out reads once that has ended (${how})`, async () => {
      const t = await open(live(), { change: 'snapshot', mode: 'held' });
      await t.press(...backUp);
      const asked = t.p.reads(STATE).length;
      t.p.lose();
      t.p.link();
      await settle();
      assert.ok(t.p.reads(STATE).length === asked, 'not while it is out');
      Object.assign(t.j.state, { paused: true, running: false });
      end(t);
      await run(t.p, 1000);
      assert.ok(t.p.reads(STATE).length === asked + 1 && t.has('start.button'), `one read, and it shows (${t.p.reads(STATE).length - asked})`);
      assert.ok(t.free() && (says(t) ? t.alert().includes(says(t)) : t.alert() === ''), `beside what became of the change (${t.alert()})`);
    });
  }

  await test('a return shows what has changed also when a button there has focus', async () => {
    const t = await open(live());
    t.view().querySelectorAll('button')[0].focus();
    Object.assign(t.j.state, { paused: true, running: false });
    t.p.lose();
    t.p.link();
    await run(t.p, 1000);
    assert.ok(t.has('start.button'), 'it shows');
    assert.strictEqual(t.p.doc.activeElement.tagName, 'H1');
  });

  // ---- a lock

  // What was read of the journal since then, by the name the view has for it.
  const readSince = (t, since) => t.p.calls.slice(since).filter((call) => call.url.startsWith('/app/atmosphere/')).map((call) => {
    if (call.method === 'GET') return call.url.split('?')[0].slice('/app/atmosphere/api/'.length);
    const { action } = JSON.parse(call.body || '{}');
    return ['lookup', 'names'].includes(action) ? action : '';
  }).filter(Boolean).sort().join();
  const typedIn = (t) => JSON.stringify([t.view().querySelector('h1').textContent, ...t.view().querySelectorAll('input').map((node) => [node.name, node.value, node.checked])]);
  const lockFor = async (t, ms) => { t.p.lock(); await run(t.p, ms, 1000); };
  const unlock = async (t) => { const since = t.p.calls.length; t.p.unlock(); await run(t.p, 900, 50); return since; };
  const shownBy = { 'ask for an approval': 'enable', 'ask for a review': 'lookup', 'give up a name': 'names' };
  const lost = ['create an account', 'move an account in', 'give up a name', 'retire the server', 'restore a backup'];

  for (const [name, one] of Object.entries(changes)) {
    const start = async (mode) => {
      const t = await open(one.state(), { change: one.change, mode, ...clone(one.more || {}) });
      await one.to?.(t);
      return t;
    };

    await test(`${name}: a lock before the press leaves what is there, reads once, and the press works`, async () => {
      const t = await start('ok');
      const before = typedIn(t);
      const locked = t.p.calls.length;
      await lockFor(t, 60000);
      assert.strictEqual(readSince(t, locked), '');
      const since = await unlock(t);
      assert.strictEqual(readSince(t, since), 'state');
      assert.strictEqual(typedIn(t), before);
      assert.ok(t.sent === 0 && t.free(), 'nothing goes by itself');
      await t.press(...one.press);
      assert.ok(t.sent === 1 && t.asked === 0 && one.done(t), `then the press works (${t.alert()})`);
    });

    await test(`${name}: made before a lock, with no answer yet, is shown after it from one read`, async () => {
      const t = await start('held');
      await t.press(...one.press, ...(one.press.length < 2 ? [{}] : []), 500);
      assert.strictEqual(t.sent, 1);
      t.made();
      const before = typedIn(t);
      await lockFor(t, 60000);
      assert.ok(typedIn(t) === before && t.alert() === '', 'nothing is told behind it');
      const since = await unlock(t);
      assert.strictEqual(readSince(t, since), [shownBy[name], 'state'].filter(Boolean).sort().join());
      assert.ok(one.done(t) && t.alert() === '', `it shows as done (${t.alert()})`);
      assert.ok(t.sent === 1 && t.free() && t.p.notices.length === 0, 'sent once, and free');
    });

    await test(`${name}: answered behind a lock, is told by nothing there, and sent once`, async () => {
      const t = await start('held');
      await t.press(...one.press, ...(one.press.length < 2 ? [{}] : []), 500);
      t.p.lock();
      const before = typedIn(t);
      t.answer();
      await run(t.p, 60000, 1000);
      assert.ok(typedIn(t) === before && t.alert() === '', 'nothing is told behind it');
      const since = await unlock(t);
      assert.strictEqual(readSince(t, since), [shownBy[name], 'state'].filter(Boolean).sort().join());
      assert.ok(one.done(t) && t.alert() === '', `it shows as done (${t.alert()})`);
      assert.ok(t.sent === 1 && t.free() && t.p.notices.length === 0, `sent once, and free (${t.sent})`);
    });

    await test(`${name}: made only after the unlock, is unconfirmed until the next return`, async () => {
      const t = await start('held');
      await t.press(...one.press, ...(one.press.length < 2 ? [{}] : []), 500);
      await lockFor(t, 1000);
      await unlock(t);
      assert.ok(t.alert().startsWith(t.unsure()) && t.free() && !one.done(t), `unconfirmed, and free (${t.alert()})`);
      assert.ok(one.kept(t), 'what was there stays');
      t.made();
      t.reply();
      await settle();
      assert.ok(t.alert().startsWith(t.unsure()) && !one.done(t), 'its late answer tells nothing');
      t.p.doc.activeElement.blur();
      await lockFor(t, 1000);
      await unlock(t);
      assert.ok(one.done(t) && t.alert() === '', `then it shows (${t.alert()})`);
      assert.ok(t.sent === 1 && t.p.notices.length === 0, 'sent once');
    });

  }

  for (const name of lost) {
    const one = changes[name];
    await test(`${name}: with a lock over it, is never sent or offered again by itself`, async () => {
      const t = await open(one.state(), { change: one.change, mode: 'held', ...clone(one.more || {}) });
      await one.to?.(t);
      await t.press(...one.press, ...(one.press.length < 2 ? [{}] : []), 500);
      for (let round = 0; round < 3; round += 1) {
        await lockFor(t, 1000);
        await unlock(t);
        await run(t.p, 35000, 1000);
      }
      assert.ok(t.sent === 1 && t.asked === 0, `sent once (${t.sent}), and nobody is asked (${t.asked})`);
      assert.ok(one.kept(t) && t.alert().startsWith(t.unsure()), `what was there before it (${t.alert()})`);
    });
  }

  for (const name of ['check the server', 'create an account', 'move an account in', 'change the handle', 'restore a backup', 'ask for a review']) {
    for (const when of ['behind the lock', 'after the unlock']) {
      await test(`${name}: what is read before it goes comes ${when}, and then it doesn't go`, async () => {
        const one = changes[name];
        const t = await open(one.state(), { change: one.change, ...clone(one.more || {}) });
        await one.to?.(t);
        const held = [];
        t.p.holds.unshift((call) => {
          const first = held.length === 0 && (name === 'ask for a review' ? (call.body || '').includes('"lookup"') : call.url.startsWith(STATE));
          if (first) held.push(call);
          return first;
        });
        await t.press(...one.press);
        assert.ok(held.length === 1 && t.sent === 0, 'it is asked for');
        const answer = () => held[0].answer(clone(name === 'ask for a review' ? t.j.actions.lookup({ label: 'odd-name' }) : t.j.state));
        t.p.lock();
        if (when === 'behind the lock') answer();
        await run(t.p, 1000, 50);
        await unlock(t);
        if (when === 'after the unlock') answer();
        await run(t.p, 3000, 500);
        assert.ok(t.sent === 0 && t.free(), `nothing goes (${t.sent})`);
        assert.ok(t.alert().startsWith(t.p.window.SolWrites.unsettledText('not_sent')) && t.p.notices.length === 0, `and it says so, once (${t.alert()}, ${t.p.notices.length})`);
      });
    }
  }

  // Steps that lead to another request by themselves. `out` is the one that is
  // out when the page is locked, and `next` counts what its answer would lead to.
  const step = (action) => (call) => (call.body || '').includes(`"action":"${action}"`);
  const steps = {
    'an address nobody may have yet, then the approval': {
      state: none, more: { change: 'enable', address: { reason_code: 'invalid_token' } }, to: (t) => t.press('entry.new.cta'), press: ['reach.sme.cta'],
      out: step('address'), answer: (call) => call.answer({ reason_code: 'invalid_token' }, 409), next: (call) => call.url === ENABLE && call.method === 'POST',
      kept: (t) => t.titled('reach.title'), says: true, again: (t) => t.press('reach.sme.cta'),
    },
    'an approval that is given, then the address': {
      state: none, more: { change: 'enable', address: { reason_code: 'invalid_token' } }, to: (t) => t.press('entry.new.cta'), press: ['reach.sme.cta'],
      then: async (t) => { t.j.operation = { phase: 'enabled' }; t.j.address = { host: HOST }; await run(t.p, 3000); },
      out: (call) => call.url.startsWith(ENABLE) && call.method === 'GET', answer: (call) => call.answer({ operation: { phase: 'enabled' } }), next: step('address'),
      kept: (t) => t.titled('reach.title'), again: async (t) => { await t.press(t.has('reach.sme.cta') ? 'reach.sme.cta' : 'reach.sme_ready.cta'); assert.ok(t.titled('handle.title'), 'the next step'); },
    },
    'a look at the recovery key, then the plan': {
      state: () => Object.assign(none(), { confirmed: false }), more: {}, press: ['refresh'],
      to: async (t) => { await t.press('entry.existing.cta'); await t.press('existing.move.cta'); await t.press('reach.sme.cta'); await t.press('existing.move.cta'); assert.ok(t.titled('reckey.step.title'), 'the key comes first'); t.j.state.confirmed = true; },
      out: (call) => call.url.startsWith(STATE), answer: (call, t) => call.answer(clone(t.j.state)), next: step('preview'),
      kept: (t) => t.titled('reckey.step.title'), says: true,
      // The one beside the reason only reads the state.
      again: async (t) => { await t.press('refresh'); assert.strictEqual(t.alert(), ''); await t.press('refresh'); },
    },
  };
  for (const [name, one] of Object.entries(steps)) {
    for (const when of ['no lock', 'behind the lock', 'after the unlock']) {
      await test(`${name}: ${when === 'no lock' ? 'both go with one press' : `with the first answered ${when}, the second takes another press`}`, async () => {
        const t = await open(one.state(), clone(one.more));
        await one.to(t);
        const went = () => t.p.calls.filter(one.next).length;
        if (one.then) await t.press(...one.press);
        const before = went();
        const held = [];
        t.p.holds.unshift((call) => {
          const first = held.length === 0 && one.out(call);
          if (first) held.push(call);
          return first;
        });
        await (one.then ? one.then(t) : t.press(...one.press));
        assert.ok(held.length === 1 && went() === before, `the first is out (${held.length}, ${went()})`);
        if (when !== 'no lock') t.p.lock();
        if (when !== 'after the unlock') one.answer(held[0], t);
        await run(t.p, 1000, 50);
        if (when !== 'no lock') await unlock(t);
        if (when === 'after the unlock') one.answer(held[0], t);
        await run(t.p, 6000, 500);
        if (when === 'no lock') { assert.strictEqual(went(), before + 1); return; }
        assert.ok(went() === before && t.free() && one.kept(t), `nothing more goes (${went()}, ${t.view().textContent.slice(0, 200)})`);
        assert.ok(one.says ? t.alert().startsWith(t.p.window.SolWrites.unsettledText('not_sent')) : t.alert() === '', t.alert());
        await one.again(t);
        assert.strictEqual(went(), before + 1);
      });
    }
  }

  await test('a backup under way at a lock is unconfirmed after it, and never made twice without a yes', async () => {
    const t = await open(live(), { change: 'snapshot', mode: 'held' });
    await t.press(...backUp);
    await lockFor(t, 1000);
    const since = await unlock(t);
    assert.strictEqual(readSince(t, since), 'state');
    assert.ok(t.alert().startsWith(t.unsure()) && t.free() && t.sent === 1, `unconfirmed, and free (${t.alert()})`);
    t.answer();
    await settle();
    assert.ok(!savedLine(t, 1), 'its late answer tells nothing');
    t.mode = 'ok';
    await t.press(...backUp);
    assert.ok(t.asked === 1 && t.sent === 1, 'it asks first');
  });

  await test('a lock while the owner is asked about an earlier change sends nothing', async () => {
    const t = await open(none(), { change: 'restore', mode: 'never' });
    await toRestore(t);
    await t.press('backup.restore.cta');
    t.mode = 'ok';
    let answer = null;
    t.p.window.SolQuestion.ask = () => new Promise((resolve) => { t.asked += 1; answer = resolve; });
    await t.press('backup.restore.cta');
    assert.ok(t.asked === 1 && answer !== null, 'it is asked');
    t.p.lock();
    await run(t.p, 1000, 50);
    await unlock(t);
    answer(true);
    await run(t.p, 3000, 500);
    assert.ok(t.sent === 1 && t.free() && t.field('file').value === 'server-1.snapshot', `nothing goes (${t.sent}), and the file stays`);
  });

  await test('after a lock the page shows what was changed elsewhere, also over a reason that stands', async () => {
    const t = await open(live(), { change: 'verify', mode: 'refused', refusal: { reason_code: 'outside_unreachable' } });
    await t.press('verify');
    const said = t.alert();
    await lockFor(t, 1000);
    Object.assign(t.j.state, { paused: true, running: false });
    const since = await unlock(t);
    assert.strictEqual(readSince(t, since), 'state');
    assert.ok(t.has('start.button') && t.alert() === said, `it shows, and the reason stays (${t.alert()})`);
  });

  await test('after a lock a step for a server that is gone by now gives way to what is there', async () => {
    const t = await open(live());
    await t.press('stop.button');
    await lockFor(t, 1000);
    t.j.state.retired = true;
    await unlock(t);
    assert.ok(t.shows('detach.receipt') && !t.has('stop.confirm.commit'), 'nothing is left to stop');
  });

  // ---- leaving, and opening

  await test('a change still out when the owner leaves draws nothing on the next page', async () => {
    const t = await open(live(), { change: 'snapshot', mode: 'held' });
    await t.press(...backUp);
    t.p.leave();
    await settle();
    const before = t.p.mutations();
    t.fail();
    await settle();
    assert.ok(t.p.mutations() === before, 'the next page is left alone');
    assert.ok(t.p.notices.some((notice) => notice.title === t.unsure()), 'and the owner is told');
  });

  await test('opening asks for what the view says it needs, and for nothing else first', async () => {
    const t = await open(live());
    const asked = [];
    let registered = null;
    const { register } = t.p.window.SolViews;
    t.p.window.SolViews.register = (_name, view) => { registered = view; };
    vm.runInContext(env.script, t.p.context);
    t.p.window.SolViews.register = register;
    await registered.needs({ pathname: '/app/atmosphere/', search: '', hash: '', day: null }, async (url) => { asked.push(url); });
    assert.deepStrictEqual(asked, [t.p.calls.find((call) => call.url.startsWith('/app/atmosphere/')).asked]);
  });

  // ---- coming back

  const sentTo = (t) => t.p.calls.filter((call) => call.method !== 'GET').length;
  // Another view takes the page, `meanwhile` happens in the journal, and the owner returns.
  const comeBack = async (t, meanwhile = null, more = {}) => {
    const { state: place } = t.p.kept();
    t.p.leave();
    await settle();
    meanwhile?.(t.j);
    const { rows, operation, address, tickets } = t.j;
    return open(clone(t.j.state), { place, rows, operation, address, tickets, ...more });
  };
  const SECRETS = ['a long password', 'password', 'invite-1', 'token-', 'verify', 'secret-code', PORTAL];
  const keepsNoSecret = (t, where) => SECRETS.forEach((secret) => assert.ok(!JSON.stringify(t.p.kept()).includes(secret), `${where}: ${secret} isn't kept`));

  const toReach = async (t) => {
    await t.press('entry.new.cta');
    t.type('host', 'my.example.com');
    t.type('ingress', '9000');
  };
  const toChoose = async (t) => {
    await t.press('entry.new.cta');
    await t.press('reach.sme.cta');
    t.type('name', 'lab-name');
    t.type('domain', 'lab.example.com');
  };
  const toAccount = async (t) => {
    await toChoose(t);
    await t.press('handle.check.cta');
    await t.view().querySelectorAll('section').find((one) => one.contains(t.field('name'))).querySelectorAll('button').slice(-1)[0].click();
    await settle();
    t.type('email', 'lab@example.com');
  };
  const values = (t) => Object.fromEntries(t.view().querySelectorAll('input').map((node) => [node.name, node.value]));
  const leaving = {
    'where it is reached': { to: toReach, title: 'reach.title', fields: { host: 'my.example.com', ingress: '9000' } },
    'the choice of a name': { to: toChoose, title: 'handle.title', fields: { name: 'lab-name', domain: 'lab.example.com' } },
    'the account': { to: toAccount, title: 'account', fields: { email: 'lab@example.com' } },
    'a backup to restore': { to: toRestore, title: 'backup.restore.title', fields: { file: 'server-1.snapshot' } },
    'a move': { to: async (t) => { await toMove(t); }, title: 'handle.title', fields: { name: '', domain: '' }, stepBefore: true, typed: false },
    'the last confirmation': { to: toConfirm, title: 'account', fields: { email: 'lab@example.com' }, stepBefore: true },
    'a change of handle': { state: live, to: async (t) => { await t.press('handle.title'); t.type('domain', 'lab.example.com'); }, title: 'change_handle.title', fields: { name: '', domain: 'lab.example.com' } },
    'the confirmation of a change': { state: live, to: toChange, title: 'change_handle.title', fields: { name: '', domain: 'lab.example.com' }, stepBefore: true },
  };
  for (const [name, one] of Object.entries(leaving)) {
    await test(`${name}: the owner comes back to it with what they typed, twice, and nothing is sent`, async () => {
      const t = await open((one.state || none)());
      await one.to(t);
      keepsNoSecret(t, name);
      assert.strictEqual(t.p.kept().unfinished, one.typed !== false);
      assert.deepStrictEqual([Object.keys(t.p.kept().state).sort(), Object.keys(t.p.kept().state.step).sort()], [['over', 'snapshot', 'step'], ['draft', 'sent', 'server', 'step', 'tries', 'typed']]);
      let back = await comeBack(t);
      for (let trip = 1; trip <= 2; trip += 1) {
        assert.ok(back.titled(one.title), `trip ${trip}: ${back.view().querySelector('h1').textContent}`);
        assert.deepStrictEqual(values(back), one.fields);
        assert.ok(back.alert() === '' && back.free() && sentTo(back) === 0, 'and nothing went');
        assert.strictEqual(back.p.kept().unfinished, one.typed !== false);
        back = await comeBack(back);
      }
    });
  }

  await test('a field set back to what it began with is not kept', async () => {
    const t = await open(none());
    await toReach(t);
    const back = await comeBack(t);
    back.type('host', '');
    back.type('ingress', '8766');
    assert.deepStrictEqual([back.p.kept().unfinished, back.p.kept().state.step.typed], [false, {}]);
    const again = await comeBack(back);
    assert.deepStrictEqual(values(again), { host: '', ingress: '8766' });
    again.type('host', 'my.example.com');
    assert.strictEqual(again.p.kept().unfinished, true);
  });

  await test('a return that could not be read opens the step once a try does', async () => {
    const t = await open(none());
    await toChoose(t);
    const { state: place } = t.p.kept();
    t.p.leave();
    await settle();
    let down = true;
    const back = await open(none(), { place, before: (p) => { p.statuses.push([(call) => down && call.url === STATE, 500]); } });
    assert.ok(back.p.ready.at(-1) === 'error' && back.p.kept().unfinished, back.p.ready.join());
    down = false;
    await back.press('refresh');
    assert.deepStrictEqual([values(back), back.p.ready], [leaving['the choice of a name'].fields, ['error', 'content']]);
  });

  await test('what is typed in a step that opened meanwhile stays when an older read is answered', async () => {
    const t = await open(none());
    await toChoose(t);
    const { state: place } = t.p.kept();
    t.p.leave();
    await settle();
    // The page is shown again while its first read is out, so it reads once more
    // when that one is refused.
    const out = [];
    const back = await open(none(), { place, before: (p) => p.holds.unshift((call) => {
      if (call.url !== STATE || out.length === 2) return false;
      out.push(call);
      return true;
    }) });
    assert.strictEqual(out.length, 1);
    back.p.hide(true);
    back.p.hide(false);
    await run(back.p, 2000);
    out[0].answer({ error: 'boom' }, 500);
    await run(back.p, 2000);
    assert.deepStrictEqual([out.length, out[1]?.settled, back.p.ready], [2, false, ['error']]);
    await back.press('refresh', undefined, 2000);
    assert.deepStrictEqual(values(back), leaving['the choice of a name'].fields);
    back.type('name', 'another-name');
    out[1].answer(none());
    await run(back.p, 2000);
    assert.deepStrictEqual([values(back).name, back.p.ready.at(-1)], ['another-name', 'content']);
  });

  await test('a step that can\'t be opened on a return leaves the page itself there', async () => {
    const start = async () => { const t = await open(none(), { address: { reason_code: 'invalid_token' } }); await t.press('entry.new.cta'); await t.press('reach.sme.cta'); return t; };
    const t = await start();
    const { state: place } = t.p.kept();
    const { operation } = t.j;
    t.p.leave();
    await settle();
    let down = true;
    const back = await open(none(), { place, operation, before: (p) => { p.statuses.push([(call) => (down ? call.url === STATE : call.url === ENABLE), 500]); } });
    assert.strictEqual(back.p.ready.at(-1), 'error');
    down = false;
    await back.press('refresh');
    assert.deepStrictEqual([back.p.ready.at(-1), back.alert() !== ''], ['content', true]);
  });

  await test('an approval found by a later look at the return leaves the page alone until it is known', async () => {
    const t = await open(none(), { address: { reason_code: 'invalid_token' } });
    await t.press('entry.new.cta');
    await t.press('reach.sme.cta');
    const { state: place } = t.p.kept();
    const { operation } = t.j;
    t.p.leave();
    await settle();
    let down = true;
    const asked = [];
    const back = await open(none(), { place, operation, before: (p) => {
      p.statuses.push([(call) => down && call.url === STATE, 500]);
      p.holds.unshift((call) => { if (down || call.url !== ENABLE) return false; asked.push(call); return true; });
    } });
    assert.strictEqual(back.p.ready.at(-1), 'error');
    down = false;
    back.p.hide(true);
    back.p.hide(false);
    await run(back.p, 2000);
    assert.strictEqual(asked.length, 1, 'the approval is read');
    const buttons = Array.from(back.view().querySelectorAll('button'));
    assert.ok(buttons.length > 0 && buttons.every((one) => one.disabled), 'nothing can be pressed under it');
    asked[0].answer({ error: 'boom' }, 500);
    await settle();
    assert.deepStrictEqual([back.p.ready.at(-1), back.alert() !== '', buttons.every((one) => !one.disabled), sentTo(back)], ['content', true, true, 0]);
  });

  await test('the name chosen before the account is still the one that is asked for', async () => {
    const t = await open(none());
    await toAccount(t);
    const back = await comeBack(t, null, { change: 'preview' });
    await back.press('existing.move.cta');
    assert.deepStrictEqual([back.bodies.length, back.bodies[0].label, back.bodies[0].kind, back.bodies[0].email, back.bodies[0].host], [1, 'lab-name', 'chosen', 'lab@example.com', HOST]);
  });

  await test('a step back and forth keeps what was typed on each', async () => {
    const t = await open(none());
    await toChoose(t);
    await t.press('confirm.cta.back');
    await t.press('reach.sme.cta');
    assert.deepStrictEqual(values(t), { name: 'lab-name', domain: 'lab.example.com' });
  });

  await test('a trip to confirm the recovery key goes on with the name that was chosen', async () => {
    for (const [to, title, fields] of [[toAccount, 'account', { email: '' }], [toRestore, 'backup.restore.title', { file: '' }]]) {
      const t = await open({ ...none(), confirmed: false });
      if (to === toAccount) {
        await toChoose(t);
        await t.press('handle.check.cta');
        await t.view().querySelectorAll('section').find((one) => one.contains(t.field('name'))).querySelectorAll('button').slice(-1)[0].click();
        await settle();
      } else {
        await t.press('backup.restore.cta');
        await t.press('reach.sme.cta');
      }
      assert.ok(t.titled('reckey.step.title'), 'the key comes first');
      const still = await comeBack(t);
      assert.ok(still.titled('reckey.step.title'), 'and still does, unconfirmed');
      const back = await comeBack(still, (j) => { j.state.confirmed = true; });
      assert.ok(back.titled(title), back.view().querySelector('h1').textContent);
      assert.deepStrictEqual(values(back), fields);
      assert.ok(sentTo(back) === 0);
    }
  });

  await test('an approval that is waiting is shown again, one that ended is not, and none is asked for', async () => {
    const start = async () => { const t = await open(none(), { address: { reason_code: 'invalid_token' } }); await t.press('entry.new.cta'); await t.press('reach.sme.cta'); return t; };
    const t = await start();
    keepsNoSecret(t, 'the approval');
    const back = await comeBack(t);
    assert.ok(back.titled('reach.sme.waiting.title') && back.view().querySelector('a').href.startsWith(PORTAL));
    const ended = await comeBack(await start(), (j) => { j.operation = { phase: 'expired' }; });
    assert.ok(ended.titled('reach.title') && sentTo(back) + sentTo(ended) === 0);
  });

  await test('a question whether to stop, retire or give up a name is not asked again by a return', async () => {
    for (const [state, to, more] of [[live, (t) => t.press('stop.button')], [stopped, toDetach], [live, toWithdraw, named]]) {
      const t = await open(state(), clone(more || {}));
      await to(t);
      keepsNoSecret(t, 'the question');
      assert.ok(!JSON.stringify(t.p.kept()).includes(HOST) && !t.p.kept().unfinished, 'nothing of it is kept');
      const back = await comeBack(t);
      assert.ok(back.titled('page.title') && back.view().querySelector('[data-overview]') !== null && sentTo(back) === 0);
    }
  });

  const beside = (t) => t.view().querySelectorAll('[data-words-over]');

  await test('a step that has gone by the return shows where things stand, with what was typed there until it is discarded', async () => {
    for (const [name, state, to, meanwhile, words] of [
      ['another server', none, toChoose, (j) => { j.state = live(); }, ['lab-name', 'lab.example.com']],
      ['retired', live, leaving['a change of handle'].to, (j) => { j.state.retired = true; }, ['lab.example.com']],
      ['no server any more', live, leaving['a change of handle'].to, (j) => { j.state = none(); }, ['lab.example.com']],
      ['stopped', live, leaving['a change of handle'].to, (j) => { Object.assign(j.state, { running: false, paused: true }); }, ['lab.example.com']],
      ['nobody can say if it runs', live, leaving['a change of handle'].to, (j) => { j.state.running = null; }, ['lab.example.com']],
    ]) {
      const t = await open(state());
      await to(t);
      let back = await comeBack(t, meanwhile);
      for (let trip = 1; trip <= 2; trip += 1) {
        const why = `${name}, trip ${trip}`;
        assert.ok(back.titled('page.title') && back.field('name') === null, why);
        assert.deepStrictEqual(beside(back).map((box, i) => box.textContent.includes(words[i])), words.map(() => true), why);
        assert.deepStrictEqual([back.p.kept().unfinished, sentTo(back)], [true, 0], why);
        back = await comeBack(back);
      }
      for (let left = words.length; left > 0; left -= 1) {
        const drop = beside(back)[0].querySelector('button');
        drop.focus();
        drop.click();
        assert.strictEqual(beside(back).length, left - 1, name);
        assert.strictEqual(back.p.doc.activeElement, beside(back)[0]?.querySelector('button') || back.view().querySelector('h1'), `${name}: focus goes on`);
      }
      assert.strictEqual(back.p.kept().unfinished, false, name);
      const again = await comeBack(back);
      assert.strictEqual(beside(again).length, 0, name);
    }
  });

  await test('a handle that was changed after the owner left is not called unsaved', async () => {
    const t = await open(live());
    await leaving['a change of handle'].to(t);
    const back = await comeBack(t, (j) => { j.state.identity.handle = 'lab.example.com'; });
    assert.ok(back.titled('page.title') && back.view().querySelector('[data-overview]') !== null);
    assert.deepStrictEqual([beside(back).length, back.p.kept().unfinished, sentTo(back)], [0, false, 0]);
  });

  // Pressed, and out when the owner leaves.
  const sentAndLeft = async (t, meanwhile) => {
    t.p.holds.unshift((call) => call.method === 'POST' && call.url.endsWith('/action') && JSON.parse(call.body).action === 'confirm');
    await t.view().querySelectorAll('button.primary').slice(-1)[0].click();
    await settle();
    assert.ok(JSON.parse(t.p.calls.at(-1).body)?.action === 'confirm' && t.p.kept().state.step, 'the change is on its way');
    return comeBack(t, meanwhile);
  };
  const madeAs = (kind, handle, more = {}) => (j) => { j.state = live({ plan: { host: HOST, ingress: '', purpose: 'create', kind, handle }, identity: { did: DID, handle: kind === 'domain' ? HOST : handle, state: 'active' }, pending: kind === 'domain', ...more }); };
  const confirmWith = async (t, choice, domain = null) => {
    await toChoose(t);
    if (domain) t.type('domain', domain);
    if (choice === 'default') await t.view().querySelectorAll('section')[0].querySelector('button').click();
    else if (choice === 'domain') await t.view().querySelectorAll('section').slice(-1)[0].querySelector('button').click();
    await settle();
    t.type('email', 'lab@example.com');
    await t.press('existing.move.cta');
    t.tick();
    t.type('password', 'a long password');
  };

  await test('an account that was made as the owner left it calls nothing unsaved, whichever handle they chose and whatever they typed for another', async () => {
    for (const [choice, handle] of [['domain', 'lab.example.com'], ['default', HOST]]) {
      const t = await open(none());
      await confirmWith(t, choice);
      const back = await sentAndLeft(t, madeAs(choice, handle));
      assert.ok(back.titled('page.title') && back.view().querySelector('[data-overview]') !== null, choice);
      assert.deepStrictEqual([[...beside(back)].map((box) => box.textContent), back.p.kept().unfinished, sentTo(back)], [[], false, 0], choice);
    }
  });

  await test('a server that was made without its account keeps the email address the owner typed', async () => {
    const t = await open(none());
    await confirmWith(t, 'domain');
    const back = await sentAndLeft(t, madeAs('domain', 'lab.example.com', { identity: null }));
    assert.deepStrictEqual(beside(back).map((box) => ['lab-name', 'lab.example.com', 'lab@example.com'].filter((words) => box.textContent.includes(words))), [['lab-name'], ['lab@example.com']]);
    assert.strictEqual(back.p.kept().unfinished, true);
  });

  const named3 = (t) => beside(t).map((box) => ['lab-name', 'lab.example.com', 'lab@example.com'].find((words) => box.textContent.includes(words)));

  await test('an account made elsewhere takes no words the owner had typed for theirs, their email address too', async () => {
    const t = await open(none());
    await toAccount(t);
    t.type('email', 'lab@example.com');
    const back = await comeBack(t, madeAs('default', HOST));
    assert.deepStrictEqual([named3(back), back.p.kept().unfinished], [['lab-name', 'lab.example.com', 'lab@example.com'], true]);
  });

  await test('a domain typed in letters of its own is known in the way the journal writes it', async () => {
    const t = await open(none());
    await confirmWith(t, 'domain', 'M\u00fcnchen.Example');
    const back = await sentAndLeft(t, madeAs('domain', 'xn--mnchen-3ya.example'));
    assert.deepStrictEqual([beside(back).length, back.p.kept().unfinished], [0, false]);
    const other = await open(live());
    await other.press('handle.title');
    other.type('domain', 'M\u00fcnchen.Example');
    const there = await comeBack(other, (j) => { j.state.identity.handle = 'xn--mnchen-3ya.example'; });
    assert.ok(there.view().querySelector('[data-overview]') !== null);
    assert.strictEqual(beside(there).length, 0);
  });

  await test("the account's own name isn't called unsaved while another handle waits", async () => {
    const t = await open(live());
    await t.press('handle.title');
    t.type('name', 'Lab-Name');
    const back = await comeBack(t, (j) => { Object.assign(j.state, { pending: true, plan: { ...j.state.plan, purpose: 'change', kind: 'domain', handle: 'lab.example.com' }, identity: { ...j.state.identity, handle: 'lab-name.solstone.me' } }); });
    assert.deepStrictEqual([beside(back).length, back.p.kept().unfinished], [0, false]);
  });

  await test('the outcome of a change ends what was typed for it, also when it is known only later', async () => {
    // Its reply came, and the read after it is out as the owner leaves.
    let t = await open(none());
    await confirmWith(t, 'default');
    t.p.holds.unshift((call) => call.method === 'GET' && call.url === STATE && t.p.calls.some((one) => one.body && JSON.parse(one.body).action === 'confirm'));
    await t.view().querySelectorAll('button.primary').slice(-1)[0].click();
    await settle();
    assert.ok(t.p.kept().state.step, 'the step is still on the page');
    let back = await comeBack(t);
    assert.deepStrictEqual([named3(back), back.p.kept().unfinished], [[], false], 'the read');

    // Nobody could say, and then it went through.
    t = await open(none(), { change: 'confirm', mode: 'lost' });
    await confirmWith(t, 'default');
    await t.view().querySelectorAll('button.primary').slice(-1)[0].click();
    await run(t.p, 130000);
    assert.ok(t.alert() !== '' && t.p.kept().state.step, 'the page says so, on the step before');
    back = await comeBack(t, madeAs('default', HOST));
    assert.deepStrictEqual([named3(back), back.p.kept().unfinished], [[], false], 'no reply');

    // The server is there, and the account is still being made. The page looks again by itself.
    t = await open(none());
    await confirmWith(t, 'default');
    back = await sentAndLeft(t, madeAs('default', HOST, { identity: null, pending: false }));
    assert.deepStrictEqual(named3(back), ['lab-name', 'lab.example.com', 'lab@example.com'], 'not yet');
    madeAs('default', HOST)(back.j);
    back.p.hide(true);
    back.p.hide(false);
    await run(back.p, 2000);
    assert.deepStrictEqual([named3(back), back.p.kept().unfinished], [[], false], 'made since');
  });

  await test('a change that fails partway leaves what was typed for it beside the page, until it has gone through', async () => {
    const t = await open(none(), { change: 'confirm', mode: 'refused', refusal: { reason_code: 'outside_unreachable' } });
    t.partway = () => madeAs('default', HOST, { identity: null, pending: false })(t.j);
    await confirmWith(t, 'default');
    await t.view().querySelectorAll('button.primary').slice(-1)[0].click();
    await settle();
    assert.ok(t.alert() !== '' && t.view().querySelector('[data-overview]') !== null, 'the server is there, and the page says what went wrong');
    assert.deepStrictEqual([named3(t), t.p.kept().unfinished], [['lab-name', 'lab.example.com', 'lab@example.com'], true]);
    assert.deepStrictEqual(t.p.kept().state.over.map((one) => one.name).sort(), ['domain', 'email', 'name'], 'and nothing secret');
    // Coming back to it later says the same.
    const back = await comeBack(t);
    assert.deepStrictEqual(named3(back), ['lab-name', 'lab.example.com', 'lab@example.com']);
    const made = await comeBack(back, madeAs('default', HOST));
    assert.deepStrictEqual([named3(made), made.p.kept().unfinished], [[], false], 'the account is there');
  });

  await test('a later try that goes through settles what an earlier one asked for, and one that never went settles nothing', async () => {
    const partway = async () => {
      const t = await open(none(), { change: 'confirm', mode: 'refused', refusal: { reason_code: 'outside_unreachable' } });
      t.partway = () => madeAs('default', HOST, { identity: null, pending: false })(t.j);
      await confirmWith(t, 'default');
      await t.view().querySelectorAll('button.primary').slice(-1)[0].click();
      await settle();
      t.partway = null;
      return t;
    };
    const confirm = async (t) => { t.tick(); t.type('password', 'a long password'); await t.view().querySelectorAll('button.primary').slice(-1)[0].click(); await settle(); };
    const all = ['lab-name', 'lab.example.com', 'lab@example.com'];
    // Another handle, with the email address the page fills in by itself.
    let t = await partway();
    await t.press('entry.new.cta');
    t.type('name', 'other-name');
    await t.press('handle.check.cta');
    await t.view().querySelectorAll('section').find((one) => one.contains(t.field('name'))).querySelectorAll('button').slice(-1)[0].click();
    await settle();
    assert.strictEqual(t.field('email').value, 'lab@example.com');
    await t.press('existing.move.cta');
    t.p.holds.unshift((call) => {
      if (!(call.method === 'POST' && call.url.endsWith('/action') && JSON.parse(call.body).action === 'confirm')) return false;
      madeAs('chosen', 'other-name.solstone.me')(t.j);
      Promise.resolve().then(() => call.answer({}));
      return true;
    });
    await confirm(t);
    assert.deepStrictEqual([t.j.state.identity?.handle, named3(t), t.p.kept().unfinished], ['other-name.solstone.me', [], false]);
    assert.deepStrictEqual(named3(await comeBack(t)), []);
    // Typed again for a change the journal had no time for.
    t = await comeBack(await partway(), null, { change: 'confirm', mode: 'refused', refusal: { reason_code: 'busy' } });
    assert.deepStrictEqual(named3(t), all);
    await t.press('entry.new.cta');
    await t.view().querySelectorAll('section')[0].querySelector('button').click();
    await settle();
    t.type('email', 'lab@example.com');
    await t.press('existing.move.cta');
    await confirm(t);
    assert.notStrictEqual(t.alert(), '');
    await t.press('confirm.cta.back');
    await t.press('confirm.cta.back');
    assert.deepStrictEqual([named3(t), t.p.kept().unfinished], [all, true], 'nothing was done with them');
    // The later one is on its way as the page is left, and has gone through on the return.
    t = await partway();
    await t.press('entry.new.cta');
    await t.view().querySelectorAll('section')[0].querySelector('button').click();
    await settle();
    await t.press('existing.move.cta');
    t.tick();
    t.type('password', 'a long password');
    assert.deepStrictEqual(named3(await comeBack(await sentAndLeft(t), madeAs('default', HOST))), []);
  });

  await test('what was typed in a step stays beside the page when the server turns up meanwhile, and goes when the owner steps back', async () => {
    const t = await open(none(), { change: 'lookup', mode: 'refused', refusal: { reason_code: 'outside_unreachable' } });
    await toChoose(t);
    await t.press('handle.check.cta');
    assert.notStrictEqual(t.alert(), '');
    madeAs('default', HOST, { identity: null, pending: false })(t.j);
    await t.press('refresh');
    assert.ok(t.view().querySelector('[data-overview]') !== null);
    assert.deepStrictEqual([named3(t), t.p.kept().unfinished], [['lab-name', 'lab.example.com'], true]);
    const other = await open(live());
    await other.press('handle.title');
    other.type('domain', 'lab.example.com');
    await other.press('confirm.cta.back');
    assert.deepStrictEqual([named3(other), other.p.kept().unfinished], [[], false], 'their own step back');
  });

  await test('a refused change settles nothing that was typed before it, also when it asked for the handle the account has', async () => {
    const account = (more = {}) => live({ identity: { did: DID, handle: 'lab-name.solstone.me', state: 'active' }, plan: { host: HOST, ingress: '', purpose: 'create', kind: 'chosen', handle: 'lab-name.solstone.me' }, ...more });
    const refusing = { change: 'confirm', mode: 'refused', refusal: { reason_code: 'busy' } };
    let t = await open(account(), refusing);
    const refused = async (submit) => {
      await submit();
      await settle();
      t.tick();
      t.type('password', 'a long password');
      await t.view().querySelectorAll('button.primary').slice(-1)[0].click();
      await settle();
      assert.ok(t.sent === 1 && t.alert() !== '');
    };
    // The domain is asked for and refused, and then the handle that is there already.
    await t.press('handle.title');
    t.type('domain', 'lab.example.com');
    await refused(() => t.view().querySelectorAll('section').slice(-1)[0].querySelector('button').click());
    t = await comeBack(t, (j) => { j.state = account({ running: false, paused: true }); });
    assert.deepStrictEqual(named3(t), ['lab.example.com']);
    t = await comeBack(t, (j) => { j.state = account(); }, refusing);
    await t.press('handle.title');
    t.type('name', 'lab-name');
    await refused(async () => {
      await t.press('handle.check.cta');
      return t.view().querySelectorAll('section').find((one) => one.contains(t.field('name'))).querySelectorAll('button').slice(-1)[0].click();
    });
    await t.press('confirm.cta.back');
    await t.press('confirm.cta.back');
    assert.deepStrictEqual([named3(t), t.p.kept().unfinished], [['lab.example.com'], true]);
  });

  await test('a change that has not gone through ends nothing, and neither does it end what was typed after it', async () => {
    const waiting = () => live({ pending: true, plan: { host: HOST, ingress: '', purpose: 'change', kind: 'domain', handle: 'lab.example.com' } });
    const t = await open(waiting());
    await t.press('handle.title');
    t.type('name', 'lab-name');
    await t.view().querySelectorAll('section').slice(-1)[0].querySelector('button').click();
    await settle();
    t.tick();
    t.type('password', 'a long password');
    const back = await sentAndLeft(t);
    assert.deepStrictEqual([back.field('name')?.value, back.p.kept().unfinished], ['lab-name', true], 'the pending one was there before the press');
    back.type('name', 'other-name');
    const done = await comeBack(back, (j) => { j.state.pending = false; j.state.identity.handle = 'lab.example.com'; });
    assert.deepStrictEqual(beside(done).map((box) => box.textContent.includes('other-name')), [true]);
  });

  await test('words beside the page are there once, and go when the journal has them', async () => {
    const paused = (j) => { Object.assign(j.state, { running: false, paused: true }); };
    const t = await open(live());
    await leaving['a change of handle'].to(t);
    let back = await comeBack(t, paused);
    assert.strictEqual(beside(back).length, 1);
    back = await comeBack(back, (j) => { Object.assign(j.state, { running: true, paused: false }); });
    await leaving['a change of handle'].to(back);
    back = await comeBack(back, paused);
    assert.strictEqual(beside(back).length, 1, 'the same words again');
    back = await comeBack(back, (j) => { Object.assign(j.state, { running: true, paused: false }); });
    await toChange(back);
    await back.press('change_handle.cta.apply', { new_handle: 'lab.example.com' });
    assert.ok(back.view().textContent.includes('@lab.example.com'));
    assert.deepStrictEqual([beside(back).length, back.p.kept().unfinished], [0, false]);
  });

  await test('on a device that can only look, the notice shows, and the step waits', async () => {
    const t = await open(none());
    await toChoose(t);
    const back = await comeBack(t, (j) => { j.state.viewer_host = false; });
    assert.ok(back.shows('entry.remote.notice') && back.field('name') === null);
    const again = await comeBack(back, (j) => { j.state.viewer_host = true; });
    assert.deepStrictEqual(values(again), leaving['the choice of a name'].fields);
  });

  await test('the name of the last backup is there on a return, and an invite is not', async () => {
    const t = await open(live());
    await t.press(...backUp);
    const back = await comeBack(t);
    assert.ok(back.shows('saved', { file: 'server-1.snapshot' }) && sentTo(back) === 0);
    const move = await open(none());
    await toMove(move);
    await move.press('confirm.cta.migrate');
    assert.ok(move.view().textContent.includes('invite-1'));
    keepsNoSecret(move, 'the invite');
  });

  return cases;
};
