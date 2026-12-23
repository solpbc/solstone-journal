// SPDX-License-Identifier: AGPL-3.0-only
// Copyright (c) 2026 sol pbc

(function (global) {
  'use strict';

  const endpoint = '/app/settings/api/home-assistant';
  const t = key => global.JournalI18n.render('journal.window.sources.ha.' + key, []);
  // A check runs to its end before it is answered, and so does the first one.
  const LONG_MS = 300000;
  const errors = new Set(['date', 'address', 'login', 'trust', 'changed', 'unsupported', 'history',
    'gap', 'selection', 'tracker', 'cancelled', 'busy', 'storage', 'response', 'large']);

  function mount(ctx, root, frame) {
    const doc = global.document;
    const make = (tag, cls, content, attrs) => frame.text(doc, tag, cls, content, attrs);
    let disposed = false;
    let attempt, native, nativeAttempt = null, reported = '';
    let seen = null; // the last status that was read
    let reads = 0, screens = 0, listed = false;
    let stopPoll = null;
    // What was typed and picked, for a screen that is drawn again.
    let draft = null, picks = null;
    // Changes nothing has confirmed yet, by subject. A later status can.
    const unconfirmed = new Map();
    const ended = () => disposed || ctx.disposed;
    const format = value => value
      ? frame.formatDateTime(value, ctx.timeZone) : t('never');

    const post = (action, values) => ({
      method: 'POST', headers: { 'Content-Type': 'application/json' }, body: JSON.stringify({ action, ...values }),
    });
    // Some 403s are ordinary answers here: the attempt is gone.
    const request = (action, values = {}) => ctx.read(endpoint, { ...post(action, values), noAuthRedirect: true });
    // Frees a sign-in nobody can come back to.
    const free = id => {
      ctx.fetch(endpoint, { ...post('cancel', { attempt: id }), credentials: 'same-origin' }).catch(() => {});
    };
    const words = code => t(errors.has(code) ? 'error.' + code : 'unavailable');

    async function readStatus(fresh = true) {
      const asked = ++reads;
      const data = await ctx.read(endpoint, { fresh });
      if (asked !== reads) return data;
      seen = data;
      unconfirmed.forEach((shown, subject) => {
        if (!shown(data)) return;
        unconfirmed.delete(subject);
        global.SolWrites.settled(ctx, subject);
      });
      return data;
    }

    // Sends one change and answers with its reply, if it came. Throws what to
    // tell the owner when nothing shows that it was made. `already` lists the
    // refusals that can also mean it was made before, and with `told` a reason
    // the journal gives is how the change ended, whatever it is.
    async function change(action, values, {
      subject, kind, repeatable, limitMs, shown, read = readStatus, refused = [], already = [], told = false,
      send = () => request(action, values),
    }) {
      const result = await global.SolWrites.settle(ctx, {
        subject, kind, repeatable, limitMs, send,
        intent: JSON.stringify([action, values]),
        refused: [...refused, ...already],
        ...(shown ? { check: () => read(), shown } : {}),
        late: () => refresh(),
      });
      const code = result.error?.reasonCode;
      let saved = result.state === 'saved';
      if (result.state === 'refused' && already.includes(code)) saved = await read().then(shown, () => false);
      if (saved) {
        unconfirmed.delete(subject);
        return result.value || {};
      }
      const error = new Error(result.state);
      const over = told && errors.has(code);
      if (result.state === 'unconfirmed') {
        if (over) global.SolWrites.settled(ctx, subject);
        else if (shown && read === readStatus) unconfirmed.set(subject, shown);
      }
      error.words = (!over && global.SolWrites.unsettledText(result.state))
        || (result.state === 'denied' && result.error?.payload?.error) || words(code);
      throw error;
    }

    function screen(state) {
      screens += 1;
      listed = false;
      stopPoll?.();
      stopPoll = null;
      const shell = frame.renderDetailShell(doc, { title: t('name'), lede: t('description'), state });
      root.replaceChildren(shell.card);
      return shell.body;
    }
    function panel(parent) {
      return parent.appendChild(make('section', 'ha-panel'));
    }
    function note(parent, key) {
      return parent.appendChild(make('p', 'ss-helper-note', t(key)));
    }
    function problem(parent, text) {
      const host = (parent && typeof parent.closest === 'function' && parent.closest('.ha-panel'))
        || (parent && parent.className && String(parent.className).includes('ss-act-row') && parent.parentNode)
        || parent;
      host.querySelector('[role="alert"]')?.remove();
      host.appendChild(make('p', 'ss-field-err', text, { role: 'alert' }));
    }
    function button(parent, key, action, primary = false) {
      const btn = make('button', primary ? 'ss-btn pri' : 'ss-btn', t(key), { type: 'button' });
      btn.addEventListener('click', async () => {
        if (btn.disabled || ended()) return;
        btn.disabled = true;
        const at = screens;
        try { await action(); }
        catch (err) {
          const text = err.words || words();
          if (ended()) return;
          if (at === screens) problem(parent, text);
          else global.AppServices?.notifications?.show({ icon: 'triangle-alert', title: text, action: global.location.pathname });
        } finally { btn.disabled = false; }
      });
      parent.appendChild(btn);
      return btn;
    }
    function field(parent, key, type) {
      const label = parent.appendChild(make('label', 'ss-toggle-title', t(key)));
      return label.appendChild(make('input', 'ss-input', null, { type, autocomplete: 'off', spellcheck: 'false' }));
    }
    // Whether the attempt is gone. The status doesn't list every one.
    async function readGone(id) {
      try { await request('progress', { attempt: id }); }
      catch (err) {
        if (err.reasonCode === 'cancelled') return { gone: true };
        throw err;
      }
      return { gone: false };
    }
    const drop = id => change('cancel', { attempt: id }, {
      subject: 'home-assistant cancel ' + id, repeatable: true, already: ['cancelled'],
      read: () => readGone(id), shown: read => read.gone,
    });
    function cancel(parent) {
      button(parent, 'cancel', async () => {
        native?.abort();
        if (attempt) await drop(attempt);
        attempt = null;
        nativeAttempt = null;
        draft = null;
        picks = null;
        seen = { ...seen, pending_setup: null };
        if (!ended()) await load();
      });
    }
    const accountIn = (data, id) => data.accounts.find(a => a.id === id) || {};
    async function check(id) {
      const { checked, error } = accountIn(seen, id);
      const line = note(panel(screen('on')), 'working');
      line.setAttribute('role', 'status');
      let failure;
      try {
        await change('sync', { id }, {
          subject: 'home-assistant check ' + id, kind: 'home-assistant-check', limitMs: LONG_MS,
          refused: ['busy', 'selection', 'cancelled'], told: true,
          shown: data => accountIn(data, id).checked !== checked || accountIn(data, id).error !== error,
        });
      } catch (err) { failure = err.words; }
      if (!ended()) await load(null, failure);
    }
    function choose(data, existing, failure) {
      if (data.attempt) attempt = data.attempt;
      global.SolWrites.settled(ctx, 'home-assistant return ' + attempt);
      seen = { ...seen, pending_setup: { ...data, attempt, existing_id: existing?.id } };
      if (picks?.attempt !== attempt) picks = { attempt, person: data.suggested || '', since: '' };
      const picked = picks;
      const p = panel(screen('setting_up'));
      if (failure) problem(p, failure);
      const label = p.appendChild(make('label', 'ss-toggle-title', t('who')));
      const who = label.appendChild(make('select', 'ss-input'));
      who.appendChild(make('option', null, t('alone'), { value: '' }));
      for (const person of data.people) {
        const duplicate = data.people.some(other => other.key !== person.key && other.name === person.name);
        const name = [person.name, duplicate && person.id, !person.tracked && t('untracked')].filter(Boolean).join(' · ');
        who.appendChild(make('option', null, name, { value: person.key }));
      }
      who.value = picked.person;
      const presence = note(p, 'person');
      presence.hidden = !who.value;
      who.addEventListener('change', () => {
        picked.person = who.value;
        presence.hidden = !who.value;
      });
      if (!data.devices) note(p, 'no.devices');
      note(p, existing ? 'change' : 'range');
      const since = existing ? null : field(p, 'date', 'date');
      if (since) {
        since.max = new Date().toLocaleDateString('sv-SE');
        since.value = picked.since;
        since.addEventListener('input', () => { picked.since = since.value; });
      }
      const row = p.appendChild(make('div', 'ss-act-row'));
      button(row, 'confirm', async () => {
        if (since && !since.reportValidity()) return;
        const values = { attempt, id: existing?.id, person: who.value || null,
          since: since?.value ? new Date(since.value + 'T00:00:00').getTime() * 1000 : null };
        const person = data.people.find(one => one.key === who.value)?.name || null;
        const before = seen.accounts;
        // A home there wasn't, or one that is now as only this can make it.
        const made = a => {
          const was = before.find(one => one.id === a.id);
          if (!a.connected || (existing && a.id !== existing.id)) return false;
          return !was?.connected || a.address !== was.address || (a.person === person && was.person !== person)
            || (['login', 'changed'].includes(was.error) && a.error !== was.error);
        };
        note(panel(screen('setting_up')), 'working').setAttribute('role', 'status');
        let failure;
        try {
          const reply = await change('confirm', values, {
            subject: 'home-assistant confirm ' + attempt, kind: 'home-assistant-confirm', limitMs: LONG_MS,
            refused: ['date', 'selection', 'changed'], already: ['busy', 'cancelled'],
            shown: status => status.accounts.some(made),
          });
          attempt = null;
          picks = null;
          seen = null;
          failure = reply.error && words(reply.error);
        } catch (err) { failure = err.words; }
        if (!ended()) await load(null, failure);
      }, true);
      cancel(row);
      who.focus();
    }
    function wait(data, existing, failure) {
      attempt = data.attempt;
      seen = { ...seen, pending_setup: { ...data, state: 'waiting', existing_id: existing?.id } };
      const p = panel(screen('setting_up'));
      const at = screens;
      if (failure) problem(p, failure);
      note(p, 'waiting').setAttribute('role', 'status');
      const open = p.appendChild(frame.link(doc, 'ss-btn pri', t('open'), data.url,
        { target: '_blank', rel: 'noopener noreferrer' }));
      open.addEventListener('click', ev => {
        if (global.solstoneOutside?.openDelayed?.(data.url)) ev.preventDefault();
      });
      p.appendChild(make('code', null, data.redirect));
      const address = field(p, 'paste', 'url');
      const row = p.appendChild(make('div', 'ss-act-row'));
      button(row, 'finish', async () => {
        await giveBack(data.attempt, address.value.trim());
        address.value = '';
        await progress();
      });
      cancel(row);
      open.focus();
      async function progress() {
        const here = () => !ended() && at === screens;
        if (!here()) return;
        try {
          const result = await request('progress', { attempt: data.attempt });
          if (here() && result.state === 'choose') choose(result, existing);
        } catch (err) {
          // Without an answer the sign-in goes on, and so does this.
          if (!here() || !err.reasonCode) return;
          stopPoll?.();
          stopPoll = null;
          problem(p, words(err.reasonCode));
        }
      }
      let out = false;
      stopPoll = ctx.visibleInterval(async () => {
        if (out) return;
        out = true;
        await progress();
        out = false;
      }, 1800);
      progress();
    }
    // Hands over the address a sign-in came back to.
    const giveBack = (id, callback) => change('return', { attempt: id, callback }, {
      subject: 'home-assistant return ' + id, kind: 'home-assistant-return',
      refused: ['cancelled', 'selection'], already: ['busy'], told: true,
      read: () => request('progress', { attempt: id }), shown: read => read.state === 'choose',
    });
    // Starts a sign-in. The status lists it, unless it comes back in the app.
    async function start(values) {
      const before = seen?.pending_setup?.attempt;
      const reply = await change('start', values, {
        subject: 'home-assistant start', kind: 'home-assistant-start',
        refused: ['address', 'trust', 'busy', 'cancelled'], told: true,
        shown: values.redirect ? null : data => Boolean(data.pending_setup) && data.pending_setup.attempt !== before,
        send: async () => {
          const data = await request('start', values);
          if (ended()) free(data.attempt);
          return data;
        },
      });
      return reply.attempt ? reply : seen.pending_setup;
    }
    function setup(parent, existing, canCancel) {
      const p = panel(parent);
      const address = field(p, 'address', 'url');
      address.placeholder = 'http://homeassistant.local:8123';
      const id = existing?.id || '';
      if (draft?.id !== id) draft = { id, address: existing?.address || '', trusted: false };
      const typed = draft;
      address.value = typed.address;
      note(p, 'example');
      note(p, 'grant');
      const label = p.appendChild(make('label', 'ss-helper-note'));
      const trust = label.appendChild(make('input', null, null, { type: 'checkbox' }));
      label.appendChild(make('span', null, ' ' + t('trust')));
      const update = () => { label.hidden = !/^http:\/\//i.test(address.value.trim()); };
      address.addEventListener('input', () => {
        typed.address = address.value;
        typed.trusted = trust.checked = false;
        update();
      });
      trust.checked = typed.trusted;
      trust.addEventListener('change', () => { typed.trusted = trust.checked; });
      update();
      const row = p.appendChild(make('div', 'ss-act-row'));
      button(row, 'connect', async () => {
        const origin = address.value.trim();
        const params = { address: origin, trusted: trust.checked, ...(existing ? { id: existing.id } : {}) };
        const broker = global.solstoneOAuthBroker;
        if (/^https:\/\//i.test(origin) && broker?.supportsNativeBroker?.()) {
          const controller = new AbortController();
          native = controller;
          let started = null, failure = null;
          try {
            const result = await broker.run({
              preferences: [{ mode: 'loopback', host: '127.0.0.1', path: '/callback', port: 0 },
                { mode: 'custom_scheme', uri: 'solstone://oauth/callback' }],
              signal: controller.signal, allowJournalLoopback: false,
              start: async ({ redirectUri }) => {
                started = await start({ ...params, redirect: redirectUri });
                if (controller.signal.aborted) {
                  await drop(started.attempt);
                  throw new Error('cancelled');
                }
                attempt = started.attempt;
                nativeAttempt = started.attempt;
                return { authorizeUrl: started.url, expectedState: started.expectedState, attemptId: attempt };
              },
              finish: async ({ attemptId, callbackUrl }) => {
                try { await giveBack(attemptId, callbackUrl); }
                catch (err) {
                  if (err.message !== 'unconfirmed') throw err;
                  failure = err.words;
                }
                nativeAttempt = null;
                return {};
              },
            });
            if (ended() || controller.signal.aborted) return;
            if (result.ok) {
              // It says itself when it can go on.
              wait(started, existing, failure);
              return;
            }
            if (attempt) {
              nativeAttempt = null;
              await drop(attempt).catch(() => {});
              attempt = null;
            }
            if (result.outcome === 'cancelled') return;
          } finally { native = null; nativeAttempt = null; }
        }
        const data = await start(params);
        if (!ended()) wait(data, existing);
      }, true);
      if (canCancel) { cancel(row); address.focus(); }
    }
    function account(body, a) {
      const p = panel(body);
      p.appendChild(make('h2', null, a.address));
      if (a.person) p.appendChild(make('p', null, a.person));
      if (!a.connected) note(p, 'off');
      else if (a.paused) note(p, 'paused');
      else if (a.error) problem(p, words(a.error));
      else if (!a.devices && a.checked) note(p, 'no.devices');
      p.appendChild(frame.renderFactsList(doc, [['checked', a.checked], ['latest', a.recent[0]?.at],
        ['since', a.since], ['through', a.through], ['earliest', a.earliest]]
        .map(([key, value]) => ({ label: t(key), value: format(value) }))));
      const row = p.appendChild(make('div', 'ss-act-row'));
      if (a.connected) {
        if (!a.paused && !['login', 'changed'].includes(a.error)) button(row, 'check', () => check(a.id), true);
        button(row, a.paused ? 'resume' : 'pause', async () => {
          const at = screens;
          await change(a.paused ? 'resume' : 'pause', { id: a.id }, {
            subject: 'home-assistant pause ' + a.id, repeatable: true, refused: ['selection', 'cancelled'],
            shown: data => accountIn(data, a.id).paused === !a.paused,
          });
          patch(a.id, { paused: !a.paused });
          if (ended() || at !== screens) return;
          await (a.paused ? check(a.id) : load());
        });
      }
      button(row, a.connected ? 'edit' : 'connect', () => setup(screen('ready_to_set_up'), a, true));
      if (a.connected) {
        button(row, 'disconnect', () => {
          const confirm = panel(screen('on'));
          note(confirm, 'remove');
          button(confirm, 'disconnect', async () => {
            const reply = await change('disconnect', { id: a.id }, {
              subject: 'home-assistant account ' + a.id, kind: 'home-assistant-disconnect',
              refused: ['selection', 'cancelled'], shown: data => !accountIn(data, a.id).connected,
            });
            patch(a.id, { connected: false, paused: false, error: null });
            await load(reply.revoked === false ? 'revoke' : null);
          });
          cancel(confirm);
        });
      }
      if (!a.recent.length) note(p, 'empty');
      else {
        p.appendChild(make('h3', null, t('recent')));
        for (const item of a.recent) {
          const href = '/app/transcripts/' + encodeURIComponent(item.day) + '?stream='
            + encodeURIComponent(item.stream) + '#' + encodeURIComponent(item.segment);
          p.appendChild(frame.link(doc, 'ss-inline-link', format(item.at) + ' · ' + item.text, href));
        }
      }
    }
    // What a change is known to have made, in case the next read gets no answer.
    function patch(id, values) {
      reads += 1;
      seen = { ...seen, accounts: seen.accounts.map(a => (a.id === id ? { ...a, ...values } : a)) };
    }
    async function load(notice, failure) {
      const at = screens;
      let code;
      try { await readStatus(Boolean(reported)); }
      catch (err) { code = err.reasonCode; }
      if (ended()) return;
      const kind = seen ? 'content' : 'error';
      if (reported !== 'content' && reported !== kind && ctx.ready) { ctx.ready(kind); reported = kind; }
      // The owner has gone on to another screen.
      if (at !== screens) return;
      if (!seen) {
        const p = panel(screen('unavailable'));
        problem(p, words(code));
        button(p, 'retry', () => load());
        return;
      }
      draw(notice, failure);
    }
    // Reads once, and draws only what that changes.
    async function refresh() {
      if (!seen) return load();
      const at = screens;
      const before = JSON.stringify(seen);
      const doubts = unconfirmed.size;
      const pending = seen.pending_setup?.attempt;
      try { await readStatus(); }
      catch { return undefined; }
      if (ended() || at !== screens) return undefined;
      const over = pending && seen.pending_setup?.attempt !== pending;
      if (over) global.SolWrites.settled(ctx, 'home-assistant cancel ' + pending);
      if (over || unconfirmed.size < doubts || (listed && JSON.stringify(seen) !== before)) draw();
      return undefined;
    }
    function draw(notice, failure) {
      const data = seen;
      if (data.pending_setup && typeof data.pending_setup === 'object') {
        const pending = data.pending_setup;
        const existingObj = pending.existing_id
          ? (data.accounts.find(a => a.id === pending.existing_id) || { id: pending.existing_id })
          : null;
        if (pending.state === 'choose') {
          choose(pending, existingObj, failure);
          frame.notifyBadgesRefresh?.();
          return;
        }
        if (pending.state === 'waiting') {
          wait(pending, existingObj, failure);
          frame.notifyBadgesRefresh?.();
          return;
        }
      }
      const connected = data.accounts.filter(a => a.connected);
      const body = screen(!connected.length ? 'ready_to_set_up'
        : connected.every(a => a.paused) ? 'paused'
          : connected.some(a => !a.paused && a.error) ? 'needs_attention' : 'on');
      listed = true;
      if (notice) note(body, notice);
      if (failure && !connected.some(a => a.error && words(a.error) === failure)) problem(body, failure);
      if (!data.accounts.length) setup(body);
      else {
        data.accounts.forEach(a => account(body, a));
        button(body, 'add', () => setup(screen('ready_to_set_up'), null, true));
      }
      frame.notifyBadgesRefresh?.();
    }
    // The wait for a sign-in reads on return by itself.
    ctx.onReturn(() => (stopPoll ? undefined : refresh()));
    load();
    return { dispose() {
      disposed = true;
      const pendingNative = nativeAttempt;
      nativeAttempt = null;
      native?.abort();
      if (pendingNative) free(pendingNative);
    } };
  }
  global.SolSelectiveSync.registerDetail('home-assistant', { mount });
})(typeof window !== 'undefined' ? window : globalThis);
