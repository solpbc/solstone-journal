// SPDX-License-Identifier: AGPL-3.0-only
// Copyright (c) 2026 sol pbc

(function (global) {
  'use strict';

  const endpoint = '/app/settings/api/home-assistant';
  const t = key => global.JournalI18n.render('journal.window.sources.ha.' + key, []);
  // A check runs to its end before it is answered, and so does the first one.
  const LONG_MS = 300000;
  const CHECK_POLL_MS = 5000;
  // How long the look right before a change may hold it up.
  const BEFORE_BOUNDS = { firstByteMs: 10000, stallMs: 10000 };
  const errors = new Set(['date', 'address', 'login', 'trust', 'changed', 'unsupported', 'history',
    'gap', 'selection', 'tracker', 'cancelled', 'busy', 'sign_in_store_unavailable', 'storage', 'response', 'large']);
  const known = code => code === 'offline' || errors.has(code);

  function mount(ctx, root, frame) {
    const doc = global.document;
    const make = (tag, cls, content, attrs) => frame.text(doc, tag, cls, content, attrs);
    let disposed = false;
    let attempt, nativeAttempt = null, reported = '';
    let starting = null; // the last sign-in that was pressed, for the owner to cancel
    let signedIn = null; // the address the attempt signs in to, while it is known
    let seen = null; // the last status that was read
    let reads = 0, loads = 0, screens = 0, listed = false;
    let about = null; // the attempt that is drawn
    let stopPoll = null;
    // Homes disconnected here whose sign-in may still be good at the home: the
    // journal hasn't said that it took it back.
    const unrevoked = new Set();
    // Changes on their way, and whether a return came meanwhile. It is read for
    // when they have ended, unless the page has read again by itself since.
    let changing = 0, owed = false;
    let pressed = 0; // the screen of the last press
    let look = null; // what a poll reads
    // What was typed and picked, for a screen that is drawn again.
    let draft = null, picks = null;
    // The address a sign-in came back to, and the field it is drawn in. It
    // works once, so it is kept nowhere but here, and only with its attempt.
    // One the app `handed` over, which the owner never typed, goes with a lock. If
    // it is `unsent` it is `held` instead: not drawn, and sent at the next press.
    let returned = null, returnField = null;
    // Changes nothing has confirmed yet, by subject. A later status can.
    const unconfirmed = new Map();
    // Where the owner was told so, by subject.
    const told = new Map();
    const ended = () => disposed || ctx.disposed;
    const format = value => value
      ? frame.formatDateTime(value, ctx.timeZone) : t('never');

    const post = (action, values) => ({
      method: 'POST', headers: { 'Content-Type': 'application/json' }, body: JSON.stringify({ action, ...values }),
    });
    // Some 403s are ordinary answers here: the attempt is gone.
    const request = (action, values = {}, options = {}) => ctx.read(endpoint, { ...post(action, values), noAuthRedirect: true, ...options });
    // It reads, so one that hangs is a miss like any other.
    const askProgress = id => request('progress', { attempt: id }, { bounds: global.READ_BOUNDS.read });
    // Frees a sign-in nobody can come back to.
    const free = id => {
      ctx.fetch(endpoint, { ...post('cancel', { attempt: id }), credentials: 'same-origin' }).catch(() => {});
    };
    const words = code => code === 'sign_in_store_unavailable'
      ? global.JournalI18n.render('journal.window.signin.store.unavailable', [])
      : t(errors.has(code) ? 'error.' + code : 'unavailable');

    async function readStatus(fresh = true, from = ctx, options = {}) {
      owed = false;
      const asked = ++reads;
      const data = await from.read(endpoint, { fresh, ...options });
      if (asked !== reads || ended()) return data;
      seen = data;
      unconfirmed.forEach((shown, subject) => {
        if (!shown(data)) return;
        unconfirmed.delete(subject);
        global.SolWrites.settled(ctx, subject);
      });
      return data;
    }

    // What is so right before a change goes, which can be newer than what is
    // drawn. It answers also when the page has gone, so the change can end.
    const readBefore = () => readStatus(true, global.SolWrites.page(),
      { scope: 'shell', bounds: BEFORE_BOUNDS, retry: false }).catch(() => null);

    // Sends one change and answers with its reply, if it came. Throws what to
    // tell the owner when nothing shows that it was made. `already` lists the
    // refusals that can also mean it was made before, and with `final` a reason
    // the journal gives is how the change ended, whatever it is. `shown` gets
    // what was so before the change if it is `compared` with that, and `made`
    // takes over what the change is known to have made. With `anew` each press
    // is a change of its own, also after an unconfirmed one that was made. `of`
    // is the address it is about, and `done` says that it was made, both for an
    // owner who has gone on to another screen. `still` is false once the PIN was
    // needed after the owner's press: then nothing goes.
    async function change(action, values, {
      subject, kind, of, done, repeatable, limitMs, shown, compared = false, anew = false, read = readStatus,
      refused = [], already = [], final = false, made = () => {}, still, send = () => request(action, values),
    }) {
      let proves = null;
      const settle = () => {
        let before = null;
        proves = shown && (data => (!compared || before !== null) && shown(data, before));
        return global.SolWrites.settle(ctx, {
          subject, kind, repeatable, limitMs,
          intent: JSON.stringify([action, values]),
          // The journal's store can fail after the change was made.
          refused: error => refused.includes(error.reasonCode) || already.includes(error.reasonCode)
            || (final && error.reasonCode !== 'storage' && known(error.reasonCode)),
          ...(compared || still ? { first: async end => {
            // A doubt about an earlier one must not settle this one.
            unconfirmed.delete(subject);
            if (still && !still()) end({ state: 'not_sent' });
            else if (compared) before = await readBefore();
            if (ended()) end({ state: 'not_sent' });
          } } : {}),
          send: () => {
            unconfirmed.delete(subject);
            return send().catch(error => {
              // The journal gives only a code. The helper tells this when nobody
              // waits for the refusal any more.
              if (error?.payload) error.serverMessage = [words(error.reasonCode), of].filter(Boolean).join(' · ');
              throw error;
            });
          },
          ...(shown ? { check: () => read(), shown: proves } : {}),
          late: result => takeLate(subject, result, { made, of, done }),
        });
      };
      let result = await settle();
      if (anew && result.earlier && !ended()) result = await settle();
      const code = result.error?.reasonCode;
      let saved = result.state === 'saved';
      if (result.state === 'refused' && already.includes(code)) saved = await read().then(proves, () => false);
      if (saved) {
        unconfirmed.delete(subject);
        made(result.value || {});
        return result.value || {};
      }
      const error = new Error(result.state);
      const over = final && known(code);
      if (result.state === 'unconfirmed') {
        if (over) global.SolWrites.settled(ctx, subject);
        else if (shown && read === readStatus) unconfirmed.set(subject, proves);
      }
      // Of one that a newer press replaced there is nothing to say.
      error.words = result.state === 'dropped' ? ''
        : (!over && global.SolWrites.unsettledText(result.state)) || reason(result);
      error.subject = subject;
      error.of = of;
      throw error;
    }
    const reason = result => (result.state === 'denied' && result.error?.payload?.error) || words(result.error?.reasonCode);
    function notify(title, of) {
      global.AppServices?.notifications?.show({ icon: 'triangle-alert', title, message: of, action: global.location.pathname });
    }
    // A change was made, and the owner has gone on since: only the list shows it.
    function passed(done, of) {
      if (listed) draw();
      else if (done) notify(done(), of);
    }

    // The answer to a change the owner was told couldn't be confirmed.
    async function takeLate(subject, result, { made, of, done }) {
      unconfirmed.delete(subject);
      const at = told.get(subject);
      const here = () => Boolean(at) && root.contains(at);
      if (result.state !== 'saved') {
        if (result.state === 'denied') forgetReturn();
        if (here()) at.textContent = reason(result);
        else notify(reason(result), of);
        return;
      }
      made(result.value || {});
      await readStatus().catch(() => {});
      if (ended()) return;
      if (here()) draw();
      else passed(done, of);
    }

    function screen(state) {
      screens += 1;
      listed = false;
      about = null;
      stopPoll?.();
      stopPoll = look = null;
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
    function problem(parent, text, subject) {
      const host = (parent && typeof parent.closest === 'function' && parent.closest('.ha-panel'))
        || (parent && parent.className && String(parent.className).includes('ss-act-row') && parent.parentNode)
        || parent;
      host.querySelector('[role="alert"]')?.remove();
      if (!text) return;
      const line = host.appendChild(make('p', 'ss-field-err', text, { role: 'alert' }));
      if (subject) told.set(subject, line);
    }
    function button(parent, key, action, primary = false) {
      const btn = make('button', primary ? 'ss-btn pri' : 'ss-btn', t(key), { type: 'button' });
      btn.addEventListener('click', async () => {
        if (btn.disabled || ended()) return;
        btn.disabled = true;
        changing += 1;
        const at = pressed = screens;
        try { await action(); }
        catch (err) {
          const text = err.words ?? words();
          if (ended() || !text) return;
          if (at === screens) problem(parent, text, err.subject);
          else notify(text, err.of);
        } finally {
          btn.disabled = false;
          changing -= 1;
          if (owed) readAgain();
        }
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
      try { await askProgress(id); }
      catch (err) {
        if (err.reasonCode === 'cancelled') return { gone: true };
        throw err;
      }
      return { gone: false };
    }
    const drop = id => change('cancel', { attempt: id }, {
      subject: 'home-assistant cancel ' + id, repeatable: true, already: ['cancelled'], of: addressOf(id),
      read: () => readGone(id), shown: read => read.gone,
      made: () => {
        if (!attempt || attempt === id) over();
      },
    });
    const addressOf = id => (signedIn?.attempt === id ? signedIn.address : undefined);
    // Nothing is left of the attempt that was open here.
    function over() {
      attempt = null;
      nativeAttempt = null;
      picks = null;
      returned = null;
      seen = { ...seen, pending_setup: null };
    }
    function cancel(parent) {
      button(parent, 'cancel', async () => {
        const at = screens, id = attempt;
        starting?.abort();
        if (attempt) await drop(attempt);
        over();
        draft = null;
        if (!ended() && (at === screens || (id && about === id))) await load();
      });
    }
    const accountIn = (data, id) => data.accounts.find(a => a.id === id) || {};
    async function check(id) {
      const line = note(panel(screen('on')), 'working');
      line.setAttribute('role', 'status');
      let failure;
      try {
        await change('sync', { id }, {
          subject: 'home-assistant check ' + id, kind: 'home-assistant-check', limitMs: LONG_MS,
          final: true, compared: true, anew: true, of: accountIn(seen, id).address,
          shown: (data, before) => checkedSince(accountIn(data, id), accountIn(before, id)),
        });
      } catch (err) {
        failure = err;
        failure.id = id;
      }
      if (!ended()) await load(failure);
    }
    // While a check runs, the fault from before it is gone already, and what it
    // finds about the person is told already.
    const checkedSince = (a, before) => (a.checked ?? null) !== (before.checked ?? null)
      || Boolean(a.error && a.error !== before.error && !['selection', 'tracker'].includes(a.error));
    // The journal saves a home before its first check, which can take minutes.
    // The page says it is working until that has a result.
    function followCheck(id, before) {
      const at = screens;
      poll(async () => {
        await readStatus().catch(() => {});
        const now = accountIn(seen, id);
        if (!ended() && at === screens && (!now.connected || now.paused || checkedSince(now, before))) draw();
      }, CHECK_POLL_MS);
    }
    function poll(read, ms) {
      let out = false;
      look = async () => {
        if (out) return;
        out = true;
        await read();
        out = false;
      };
      stopPoll = ctx.visibleInterval(() => readAgain(), ms);
    }
    function readAgain() {
      // A wait goes on while a change from another screen is out.
      if (changing && (!stopPoll || pressed === screens)) {
        owed = true;
        return undefined;
      }
      if (ended()) return undefined;
      return stopPoll ? look() : refresh();
    }
    function choose(data, existing, failure) {
      if (data.attempt) attempt = data.attempt;
      global.SolWrites.settled(ctx, 'home-assistant return ' + attempt);
      seen = { ...seen, pending_setup: { ...data, attempt, existing_id: existing?.id } };
      if (picks?.attempt !== attempt) picks = { attempt, person: data.suggested || '', since: '' };
      const picked = picks;
      returned = null;
      const p = panel(screen('setting_up'));
      about = attempt;
      if (failure) problem(p, failure.words, failure.subject);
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
        const address = signedIn?.attempt === attempt ? signedIn.address : existing?.address;
        // A home there wasn't, or one that is now as only this can make it.
        const isMade = (a, was) => {
          if (!a.connected || (existing && a.id !== existing.id)) return false;
          return !was.connected || a.address !== was.address || (a.person === person && was.person !== person)
            || (['login', 'changed'].includes(was.error) && a.error !== was.error);
        };
        note(panel(screen('setting_up')), 'working').setAttribute('role', 'status');
        let failure, id = null, before = null;
        try {
          const reply = await change('confirm', values, {
            subject: 'home-assistant confirm ' + attempt, kind: 'home-assistant-confirm', limitMs: LONG_MS,
            refused: ['date', 'selection', 'changed'], already: ['busy', 'cancelled'], compared: true, of: address,
            shown: (status, was) => {
              id = status.accounts.find(a => isMade(a, accountIn(was, a.id)))?.id;
              // It begins without the fault it had.
              before = { ...accountIn(was, id), error: null };
              return Boolean(id);
            },
            made: reply => {
              over();
              if (reply.id) connected(reply.id, { ...(address && { address }), person, error: reply.error || null });
            },
          });
          if (reply.error) failure = { words: words(reply.error), id: reply.id };
          // Seen in the status, not answered yet.
          if (!reply.id && !ended() && !checkedSince(accountIn(seen, id), before)) {
            followCheck(id, before);
            return;
          }
        } catch (err) { failure = err; }
        if (!ended()) await load(failure);
      }, true);
      cancel(row);
      who.focus();
    }
    function wait(data, existing, failure) {
      attempt = data.attempt;
      signedIn = { attempt, address: new URL(data.url).origin };
      seen = { ...seen, pending_setup: { ...data, state: 'waiting', existing_id: existing?.id } };
      const p = panel(screen('setting_up'));
      about = attempt;
      const at = screens;
      if (failure) problem(p, failure.words, failure.subject);
      note(p, 'waiting').setAttribute('role', 'status');
      const open = p.appendChild(frame.link(doc, 'ss-btn pri', t('open'), data.url,
        { target: '_blank', rel: 'noopener noreferrer' }));
      open.addEventListener('click', ev => {
        if (global.solstoneOutside?.openDelayed?.(data.url)) ev.preventDefault();
      });
      p.appendChild(make('code', null, data.redirect));
      const address = field(p, 'paste', 'url');
      if (returned?.attempt !== attempt) returned = { attempt, value: '' };
      address.value = returned.held ? '' : returned.value;
      address.addEventListener('input', () => { returned = { attempt: data.attempt, value: address.value }; });
      returnField = address;
      const row = p.appendChild(make('div', 'ss-act-row'));
      button(row, 'finish', async () => {
        await giveBack(data.attempt, returned?.held ? returned.value : address.value.trim());
        await progress();
      });
      cancel(row);
      open.focus();
      async function progress() {
        const here = () => !ended() && at === screens;
        if (!here()) return;
        owed = false;
        try {
          const result = await askProgress(data.attempt);
          if (here() && result.state === 'choose') choose(result, existing);
        } catch (err) {
          // Without an answer the sign-in goes on, and so does this. A reason that
          // isn't one of its own is the journal's door, which can be busy.
          if (!here() || !known(err.reasonCode)) return;
          stopPoll?.();
          stopPoll = null;
          problem(p, words(err.reasonCode));
        }
      }
      poll(progress, 1800);
      look();
    }
    function forgetReturn() {
      returned = null;
      if (returnField) returnField.value = '';
    }
    // Hands over the address a sign-in came back to.
    async function giveBack(id, callback, still) {
      const address = returned || {};
      try {
        await change('return', { attempt: id, callback }, {
          still,
          send: () => {
            address.unsent = false;
            return request('return', { attempt: id, callback });
          },
          subject: 'home-assistant return ' + id, kind: 'home-assistant-return',
          already: ['busy'], final: true, of: addressOf(id),
          read: () => askProgress(id), shown: read => read.state === 'choose', made: forgetReturn,
        });
      } catch (err) {
        address.unsent = err.message === 'not_sent';
        if (err.message === 'denied' || (returned === address && address.held && !address.unsent)) forgetReturn();
        throw err;
      }
    }
    // Of one that was cancelled: the same pressed again is the same one.
    const unwanted = asks => starting?.asks !== asks || starting.signal.aborted;
    // Starts a sign-in. The status lists it, unless it comes back in the app.
    async function start(values, press, still) {
      const asks = press.asks = JSON.stringify(values);
      let waited = true;
      try {
        const reply = await change('start', values, {
          subject: 'home-assistant start', kind: 'home-assistant-start', of: values.address, still,
          final: true, compared: !values.redirect,
          shown: values.redirect ? null
            : (data, before) => Boolean(data.pending_setup) && data.pending_setup.attempt !== before.pending_setup?.attempt,
          send: async () => {
            const data = await request('start', values);
            if (ended() || (!waited && (values.redirect || (press.signal.aborted && unwanted(asks))))) free(data.attempt);
            return data;
          },
        });
        return reply.attempt ? reply : seen.pending_setup;
      } catch (err) {
        waited = false;
        throw err;
      }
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
        const controller = new AbortController();
        const still = global.solContinuity.visit();
        starting = controller;
        returned = null;
        try {
          if (/^https:\/\//i.test(origin) && broker?.supportsNativeBroker?.()) {
            let started = null, failure = null;
            try {
              const result = await broker.run({
                preferences: [{ mode: 'loopback', host: '127.0.0.1', path: '/callback', port: 0 },
                  { mode: 'custom_scheme', uri: 'solstone://oauth/callback' }],
                signal: controller.signal, allowJournalLoopback: false,
                start: async ({ redirectUri }) => {
                  started = await start({ ...params, redirect: redirectUri }, controller, still);
                  if (controller.signal.aborted) {
                    if (unwanted(controller.asks)) await drop(started.attempt);
                    throw new Error('cancelled');
                  }
                  attempt = started.attempt;
                  nativeAttempt = started.attempt;
                  return { authorizeUrl: started.url, expectedState: started.expectedState, attemptId: attempt };
                },
                finish: async ({ attemptId, callbackUrl }) => {
                  if (ended() || controller.signal.aborted) return {};
                  returned = { attempt: attemptId, value: callbackUrl, handed: true, unsent: true, held: !still() };
                  try { await giveBack(attemptId, callbackUrl, still); }
                  catch (err) {
                    if (err.message !== 'unconfirmed' && err.message !== 'not_sent') throw err;
                    failure = err;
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
                if (still()) await drop(attempt).catch(() => {});
                attempt = null;
                returned = null;
              }
              if (result.outcome === 'cancelled' || controller.signal.aborted) return;
            } finally { nativeAttempt = null; }
          }
          const data = await start(params, controller, still);
          if (ended()) return;
          if (!controller.signal.aborted) wait(data, existing);
          else if (unwanted(controller.asks)) await drop(data.attempt).catch(() => {});
        } finally { if (starting === controller) starting = null; }
      }, true);
      if (canCancel) { cancel(row); address.focus(); }
    }
    function account(body, a) {
      const p = panel(body);
      p.appendChild(make('h2', null, a.address || t('name')));
      if (a.person) p.appendChild(make('p', null, a.person));
      if (!a.connected) {
        note(p, 'off');
        if (unrevoked.has(a.id)) note(p, 'revoke');
      } else if (a.paused) note(p, 'paused');
      else if (a.error) problem(p, words(a.error));
      else if (!a.devices && a.checked) note(p, 'no.devices');
      // A home no status has listed yet has only what its sign-in said.
      if (a.recent) {
        p.appendChild(frame.renderFactsList(doc, [['checked', a.checked], ['latest', a.recent[0]?.at],
          ['since', a.since], ['through', a.through], ['earliest', a.earliest]]
          .map(([key, value]) => ({ label: t(key), value: format(value) }))));
      }
      const row = p.appendChild(make('div', 'ss-act-row'));
      if (a.connected) {
        if (!a.paused && !['login', 'changed'].includes(a.error)) button(row, 'check', () => check(a.id), true);
        const paused = a.paused ? null : () => t('paused');
        button(row, a.paused ? 'resume' : 'pause', async () => {
          const at = screens;
          await change(a.paused ? 'resume' : 'pause', { id: a.id }, {
            subject: 'home-assistant pause ' + a.id, repeatable: true, refused: ['selection', 'cancelled'],
            shown: data => accountIn(data, a.id).paused === !a.paused,
            made: () => patch(a.id, { paused: !a.paused }), of: a.address, done: paused,
          });
          if (ended()) return;
          if (at !== screens) passed(paused, a.address);
          else await (a.paused ? check(a.id) : load());
        });
      }
      button(row, a.connected ? 'edit' : 'connect', () => setup(screen('ready_to_set_up'), a, true));
      if (a.connected) {
        button(row, 'disconnect', () => {
          const confirm = panel(screen('on'));
          note(confirm, 'remove');
          button(confirm, 'disconnect', async () => {
            const at = screens;
            const done = () => t(unrevoked.has(a.id) ? 'revoke' : 'off');
            unrevoked.add(a.id);
            try {
              await change('disconnect', { id: a.id }, {
                subject: 'home-assistant account ' + a.id, kind: 'home-assistant-disconnect',
                refused: ['selection', 'cancelled'], shown: data => !accountIn(data, a.id).connected,
                made: reply => {
                  if (reply.revoked) unrevoked.delete(a.id);
                  patch(a.id, { connected: false, paused: false, error: null });
                }, of: a.address, done,
              });
            } catch (err) {
              if (err.message !== 'unconfirmed') unrevoked.delete(a.id);
              throw err;
            }
            if (ended()) return;
            if (at === screens) await load();
            else passed(done, a.address);
          });
          cancel(confirm);
        });
      }
      if (a.recent && !a.recent.length) note(p, 'empty');
      else if (a.recent) {
        p.appendChild(make('h3', null, t('recent')));
        for (const item of a.recent) {
          const href = '/app/memories/' + encodeURIComponent(item.day) + '?stream='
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
    function connected(id, values) {
      if (!accountIn(seen, id).id) seen = { ...seen, accounts: [...seen.accounts, { id }] };
      patch(id, { ...values, connected: true, paused: false });
    }
    // The last one that was asked for draws.
    async function load(failure, fresh = Boolean(reported)) {
      const at = screens;
      const asked = ++loads;
      let code;
      try {
        // An unconfirmed change has just been looked for.
        if (failure?.message !== 'unconfirmed') await readStatus(fresh);
      } catch (err) { code = err.reasonCode; }
      if (ended() || asked !== loads) return;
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
      draw(failure);
    }
    // Reads once, and draws only what that changes.
    async function refresh() {
      if (!seen) return load(null, true);
      const at = screens;
      const before = JSON.stringify(seen);
      const doubts = Array.from(unconfirmed.keys()).filter(subject => told.has(subject) && root.contains(told.get(subject)));
      const { attempt: pending, state } = seen.pending_setup || {};
      try { await readStatus(); }
      catch { return undefined; }
      if (ended() || at !== screens) return undefined;
      const gone = pending && seen.pending_setup?.attempt !== pending;
      if (gone) global.SolWrites.settled(ctx, 'home-assistant cancel ' + pending);
      const further = pending && seen.pending_setup?.state !== state;
      // One that isn't drawn here goes on in another window, and closes nothing.
      if ((about === pending && (gone || further)) || doubts.some(subject => !unconfirmed.has(subject)) || (listed && JSON.stringify(seen) !== before)) draw();
      return undefined;
    }
    function draw(failure) {
      const data = seen;
      // One the owner cancelled before it was there is freed when it is.
      if (data.pending_setup && typeof data.pending_setup === 'object' && !starting?.signal.aborted) {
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
      if (failure && !connected.some(a => a.id === failure.id && a.error && words(a.error) === failure.words)) problem(body, failure.words, failure.subject);
      if (!data.accounts.length) setup(body);
      else {
        data.accounts.forEach(a => account(body, a));
        button(body, 'add', () => setup(screen('ready_to_set_up'), null, true));
      }
      frame.notifyBadgesRefresh?.();
    }
    // A poll reads on return by itself.
    ctx.onReturn(() => (stopPoll ? undefined : readAgain()));
    ctx.on(global, 'sol-dashboard-pin-needed', () => {
      if (!returned?.handed) return;
      if (!returned.unsent) forgetReturn();
      else {
        returned.held = true;
        if (returnField) returnField.value = '';
      }
    });
    load();
    return { dispose() {
      disposed = true;
      returned = null;
      const pendingNative = nativeAttempt;
      nativeAttempt = null;
      starting?.abort();
      if (pendingNative) free(pendingNative);
    } };
  }
  global.SolSelectiveSync.registerDetail('home-assistant', { mount });
})(typeof window !== 'undefined' ? window : globalThis);
