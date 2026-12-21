// SPDX-License-Identifier: AGPL-3.0-only
// Copyright (c) 2026 sol pbc

(function (global) {
  'use strict';

  const endpoint = '/app/settings/api/home-assistant';
  const t = key => global.JournalI18n.render('journal.window.sources.ha.' + key, []);
  const errors = new Set(['date', 'address', 'login', 'trust', 'changed', 'unsupported', 'history',
    'gap', 'selection', 'tracker', 'cancelled', 'busy', 'storage', 'response', 'large']);

  function mount(ctx, root, frame) {
    const doc = global.document;
    const make = (tag, cls, content, attrs) => frame.text(doc, tag, cls, content, attrs);
    let disposed = false;
    let timer, attempt, native, nativeAttempt = null, reported = false;
    const ended = () => disposed || ctx.disposed;
    const schedule = (fn, ms) => (typeof ctx.setTimeout === 'function' ? ctx.setTimeout(fn, ms) : global.setTimeout(fn, ms));
    const unschedule = id => {
      if (!id) return;
      if (typeof ctx.clearTimeout === 'function') ctx.clearTimeout(id);
      else global.clearTimeout(id);
    };
    const format = value => value
      ? new Date(value).toLocaleString(undefined, { timeZone: ctx.timeZone }) : t('never');

    async function request(action, values = {}) {
      const response = await ctx.fetch(endpoint, action ? {
        method: 'POST', credentials: 'same-origin', headers: { 'Content-Type': 'application/json' },
        body: JSON.stringify({ action, ...values }),
      } : { cache: 'no-store', credentials: 'same-origin' });
      const body = await response.json();
      if (!response.ok) throw new Error(body.reason_code);
      return body;
    }

    function screen(state) {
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
    function problem(parent, code) {
      const host = (parent && typeof parent.closest === 'function' && parent.closest('.ha-panel'))
        || (parent && parent.className && String(parent.className).includes('ss-act-row') && parent.parentNode)
        || parent;
      host.querySelector('[role="alert"]')?.remove();
      const text = t(errors.has(code) ? 'error.' + code : 'unavailable');
      host.appendChild(make('p', 'ss-field-err', text, { role: 'alert' }));
    }
    function button(parent, key, action, primary = false) {
      const btn = make('button', primary ? 'ss-btn pri' : 'ss-btn', t(key), { type: 'button' });
      btn.addEventListener('click', async () => {
        if (btn.disabled || ended()) return;
        btn.disabled = true;
        try { await action(); }
        catch (err) { if (!ended()) problem(parent, err.message); }
        finally { btn.disabled = false; }
      });
      parent.appendChild(btn);
      return btn;
    }
    function field(parent, key, type) {
      const label = parent.appendChild(make('label', 'ss-toggle-title', t(key)));
      return label.appendChild(make('input', 'ss-input', null, { type, autocomplete: 'off', spellcheck: 'false' }));
    }
    function cancel(parent) {
      button(parent, 'cancel', async () => {
        native?.abort();
        const pending = attempt;
        if (pending) {
          try {
            await request('cancel', { attempt: pending });
          } catch (err) {
            if (err && err.message !== 'cancelled') {
              throw err;
            }
          }
        }
        attempt = null;
        nativeAttempt = null;
        unschedule(timer);
        timer = 0;
        if (!ended()) await load();
      });
    }
    async function check(id) {
      const body = screen('on');
      const line = note(panel(body), 'working');
      line.setAttribute('role', 'status');
      try { await request('sync', { id }); }
      catch (err) { if (!ended()) await load(null, err.message); return; }
      if (!ended()) await load();
    }
    function choose(data, existing, failure) {
      if (data.attempt) attempt = data.attempt;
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
      who.value = data.suggested || '';
      const presence = note(p, 'person');
      presence.hidden = !who.value;
      who.addEventListener('change', () => { presence.hidden = !who.value; });
      if (!data.devices) note(p, 'no.devices');
      note(p, existing ? 'change' : 'range');
      const since = existing ? null : field(p, 'date', 'date');
      if (since) since.max = new Date().toLocaleDateString('sv-SE');
      const row = p.appendChild(make('div', 'ss-act-row'));
      button(row, 'confirm', async () => {
        if (since && !since.reportValidity()) return;
        note(panel(screen('setting_up')), 'working').setAttribute('role', 'status');
        try {
          const result = await request('confirm', { attempt, id: existing?.id, person: who.value || null,
            since: since?.value ? new Date(since.value + 'T00:00:00').getTime() * 1000 : null });
          attempt = null;
          if (!ended()) await load(null, result.error);
        } catch (err) {
          if (!ended()) await load(null, err.message);
        }
      }, true);
      cancel(row);
      who.focus();
    }
    function wait(data, existing, failure) {
      attempt = data.attempt;
      const p = panel(screen('setting_up'));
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
        await request('return', { attempt, callback: address.value.trim() });
        address.value = '';
      });
      cancel(row);
      open.focus();
      async function progress() {
        if (ended() || attempt !== data.attempt) return;
        try {
          const result = await request('progress', { attempt });
          if (ended() || attempt !== data.attempt) return;
          if (result.state === 'choose') { choose(result, existing); return; }
          timer = schedule(progress, 1800);
        } catch (e) {
          if (!ended() && attempt === data.attempt) problem(p, e.message);
        }
      }
      progress();
    }
    function setup(parent, existing, canCancel) {
      const p = panel(parent);
      const address = field(p, 'address', 'url');
      address.placeholder = 'http://homeassistant.local:8123';
      address.value = existing?.address || '';
      note(p, 'example');
      note(p, 'grant');
      const label = p.appendChild(make('label', 'ss-helper-note'));
      const trust = label.appendChild(make('input', null, null, { type: 'checkbox' }));
      label.appendChild(make('span', null, ' ' + t('trust')));
      const update = () => {
        label.hidden = !/^http:\/\//i.test(address.value.trim());
        trust.checked = false;
      };
      address.addEventListener('input', update);
      update();
      const row = p.appendChild(make('div', 'ss-act-row'));
      button(row, 'connect', async () => {
        const origin = address.value.trim();
        const params = { address: origin, trusted: trust.checked, ...(existing ? { id: existing.id } : {}) };
        const broker = global.solstoneOAuthBroker;
        if (/^https:\/\//i.test(origin) && broker?.supportsNativeBroker?.()) {
          const controller = new AbortController();
          native = controller;
          try {
            const result = await broker.run({
              preferences: [{ mode: 'loopback', host: '127.0.0.1', path: '/callback', port: 0 },
                { mode: 'custom_scheme', uri: 'solstone://oauth/callback' }],
              signal: controller.signal, allowJournalLoopback: false,
              start: async ({ redirectUri }) => {
                const data = await request('start', { ...params, redirect: redirectUri });
                if (ended() || controller.signal.aborted) {
                  await request('cancel', { attempt: data.attempt });
                  throw new Error('cancelled');
                }
                attempt = data.attempt;
                nativeAttempt = data.attempt;
                return { authorizeUrl: data.url, expectedState: data.expectedState, attemptId: attempt };
              },
              finish: async ({ attemptId, callbackUrl }) => {
                const res = await request('return', { attempt: attemptId, callback: callbackUrl });
                nativeAttempt = null;
                return res;
              },
            });
            if (ended() || controller.signal.aborted) return;
            if (result.ok) {
              nativeAttempt = null;
              const state = await request('progress', { attempt });
              if (!ended() && state.state === 'choose') choose(state, existing);
              return;
            }
            if (attempt) {
              nativeAttempt = null;
              await request('cancel', { attempt });
              attempt = null;
            }
            if (result.outcome === 'cancelled') return;
          } finally { native = null; nativeAttempt = null; }
        }
        const data = await request('start', params);
        if (!ended()) wait(data, existing);
        else await request('cancel', { attempt: data.attempt });
      }, true);
      if (canCancel) { cancel(row); address.focus(); }
    }
    function account(body, a) {
      const p = panel(body);
      p.appendChild(make('h2', null, a.address));
      if (a.person) p.appendChild(make('p', null, a.person));
      if (!a.connected) note(p, 'off');
      else if (a.paused) note(p, 'paused');
      else if (a.error) problem(p, a.error);
      else if (!a.devices && a.checked) note(p, 'no.devices');
      p.appendChild(frame.renderFactsList(doc, [['checked', a.checked], ['latest', a.recent[0]?.at],
        ['since', a.since], ['through', a.through], ['earliest', a.earliest]]
        .map(([key, value]) => ({ label: t(key), value: format(value) }))));
      const row = p.appendChild(make('div', 'ss-act-row'));
      if (a.connected) {
        if (!a.paused && !['login', 'changed'].includes(a.error)) button(row, 'check', () => check(a.id), true);
        button(row, a.paused ? 'resume' : 'pause', async () => {
          await request(a.paused ? 'resume' : 'pause', { id: a.id });
          if (!ended()) await (a.paused ? check(a.id) : load());
        });
      }
      button(row, a.connected ? 'edit' : 'connect', () => setup(screen('ready_to_set_up'), a, true));
      if (a.connected) {
        button(row, 'disconnect', () => {
          const confirm = panel(screen('on'));
          note(confirm, 'remove');
          button(confirm, 'disconnect', async () => {
            const result = await request('disconnect', { id: a.id });
            await load(result.revoked ? null : 'revoke');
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
    async function load(notice, failure) {
      let data;
      try { data = await request(); }
      catch (err) {
        if (ended()) return;
        const p = panel(screen('unavailable'));
        problem(p, err.message);
        button(p, 'retry', () => load());
      }
      if (ended()) return;
      if (!reported && ctx.ready) { ctx.ready(data ? 'content' : 'error'); reported = true; }
      if (!data) return;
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
      if (notice) note(body, notice);
      if (failure && !connected.some(a => a.error === failure)) problem(body, failure);
      if (!data.accounts.length) setup(body);
      else {
        data.accounts.forEach(a => account(body, a));
        button(body, 'add', () => setup(screen('ready_to_set_up'), null, true));
      }
      frame.notifyBadgesRefresh?.();
    }
    load();
    return { dispose() {
      disposed = true;
      const pendingNative = nativeAttempt;
      nativeAttempt = null;
      native?.abort();
      unschedule(timer);
      timer = 0;
      if (pendingNative) {
        request('cancel', { attempt: pendingNative }).catch(() => {});
      }
    } };
  }
  global.SolSelectiveSync.registerDetail('home-assistant', { mount });
})(typeof window !== 'undefined' ? window : globalThis);
