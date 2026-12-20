// SPDX-License-Identifier: AGPL-3.0-only
// Copyright (c) 2026 sol pbc

(function (global) {
  'use strict';
  const endpoint = '/app/settings/api/lunchmoney';
  const developersUrl = 'https://my.lunchmoney.app/developers';
  const msg = (key, args = []) => global.JournalI18n.render('journal.window.' + key, args);
  const t = key => msg('sources.lunchmoney.' + key);
  const action = key => msg('sources.selective.action.' + key);
  const state = key => msg('sources.catalog.sync.status.' + key);

  function mount(ctx, root, frame) {
    const doc = global.document;
    const make = (tag, cls, content, attrs) => frame.text(doc, tag, cls, content, attrs);
    let disposed = false;
    let ready = false;
    let secret = '';
    let busy = false;
    const ended = () => disposed || ctx.disposed;
    async function request(command, params = {}) {
      const response = await ctx.fetch(endpoint, command ? {
        method: 'POST', credentials: 'same-origin', headers: { 'Content-Type': 'application/json' },
        body: JSON.stringify({ action: command, ...params }),
      } : { credentials: 'same-origin', cache: 'no-store' });
      const data = await response.json();
      if (!response.ok) throw new Error(data.reason_code);
      return data;
    }
    function panel(status) {
      const shell = frame.renderDetailShell(doc, { title: t('name'), lede: t('description'), state: status });
      root.replaceChildren(shell.card);
      return shell.body;
    }
    function note(parent, value) {
      parent.appendChild(make('p', 'ss-helper-note', value));
    }
    function clearErrors(parent) {
      if (!parent || typeof parent.querySelectorAll !== 'function') return;
      parent.querySelectorAll('[data-lm-error]').forEach(el => el.remove());
    }
    function fail(parent, code) {
      clearErrors(parent);
      const key = ['token', 'selection', 'changed', 'limited'].includes(code) ? code : 'failed';
      const notice = frame.renderNotice(doc, { text: t('error.' + key), tone: 'err' });
      notice.setAttribute('data-lm-error', 'true');
      parent.appendChild(notice);
    }
    function runWithBusy(parent, btn, run) {
      return async () => {
        if (busy || ended()) return;
        clearErrors(parent);
        busy = true;
        btn.disabled = true;
        const working = parent.appendChild(make('span', 'ss-helper-note', msg('health.status.working'), { role: 'status' }));
        try { await run(); }
        catch (error) { if (!ended()) fail(parent, error.message); }
        finally { busy = false; btn.disabled = false; working.remove(); }
      };
    }
    function button(parent, title, run, primary = false, type = 'button') {
      const btn = parent.appendChild(make('button', primary ? 'ss-btn pri' : 'ss-btn', title, { type }));
      const invoke = runWithBusy(parent, btn, run);
      btn.addEventListener('click', (e) => {
        if (type === 'submit' && e && typeof e.preventDefault === 'function') e.preventDefault();
        invoke();
      });
      return { btn, invoke };
    }
    const actions = parent => parent.appendChild(make('div', 'ss-act-row'));
    const cancel = row => button(row, action('cancel'), () => load()).btn;

    function setup(body, back, expectedBudget) {
      note(body, t('trust'));
      const devNote = body.appendChild(make('p', 'ss-helper-note', null));
      const devLink = frame.link(doc, 'ss-inline-link', t('developers.link'), developersUrl);
      devLink.setAttribute('target', '_blank');
      devLink.setAttribute('rel', 'noopener noreferrer');
      devNote.appendChild(devLink);

      const form = body.appendChild(make('form', 'ss-field-grp', null));
      const field = form.appendChild(make('div', 'ss-field', null));
      field.appendChild(make('label', 'ss-field-lbl', t('token'), { for: 'lunchmoney-token' }));
      const pwWrap = field.appendChild(make('div', 'ss-pw-wrap', null));
      const input = pwWrap.appendChild(make('input', 'ss-input', null, {
        id: 'lunchmoney-token', type: 'password', autocomplete: 'off', spellcheck: 'false', autocapitalize: 'none',
      }));
      let showToken = false;
      const pwToggle = pwWrap.appendChild(make('button', 'ss-pw-toggle', msg('sources.selective.action.show'), {
        type: 'button', 'aria-pressed': 'false', 'data-pw-toggle': 'lunchmoney-token',
      }));
      pwToggle.addEventListener('click', () => {
        showToken = !showToken;
        input.setAttribute('type', showToken ? 'text' : 'password');
        input.type = showToken ? 'text' : 'password';
        pwToggle.setAttribute('aria-pressed', showToken ? 'true' : 'false');
        pwToggle.textContent = msg(showToken ? 'sources.selective.action.hide' : 'sources.selective.action.show');
      });

      const row = actions(form);
      const { invoke } = button(row, t('choose'), async () => {
        secret = input.value.trim();
        const preview = await request('preview', { token: secret });
        input.value = '';
        if (expectedBudget && expectedBudget !== preview.id) {
          secret = '';
          throw new Error('changed');
        }
        if (!ended()) choose(preview);
      }, true, 'submit');
      form.addEventListener('submit', (e) => {
        if (e && typeof e.preventDefault === 'function') e.preventDefault();
        invoke();
      });
      if (back) cancel(row);
    }

    function choose(preview) {
      const body = panel('ready_to_set_up');
      body.appendChild(make('h2', null, preview.name));
      note(body, t('history'));
      const list = body.appendChild(make('div', 'ss-choice-list'));
      const checks = Object.entries(preview.accounts).map(([key, name]) => {
        const label = list.appendChild(make('label', 'ss-choice-row'));
        const input = label.appendChild(make('input', null, null, { type: 'checkbox', value: key }));
        label.appendChild(make('span', 'ss-choice-row-l', key === 'cash' ? t('cash') : name));
        if (key !== 'cash') label.appendChild(make('span', 'ss-helper-note', t(key.split('.')[0])));
        return { key, input };
      });
      const row = actions(body);
      button(row, t('estimate'), async () => {
        const selected = checks.filter(c => c.input.checked).map(c => c.key);
        if (!selected.length) throw new Error('selection');
        const params = { token: secret, id: preview.id, selected };
        const summary = await request('estimate', params);
        if (ended()) return;
        const review = panel('ready_to_set_up');
        review.appendChild(make('h2', null, preview.name));
        for (const key of selected) note(review, key === 'cash' ? t('cash') : preview.accounts[key]);
        const estimate = key => msg('sources.selective.estimate.' + key, [
          ['quantity', summary[key]], ['count', frame.formatCount(summary[key])],
        ]);
        review.appendChild(frame.renderEstimateBand(doc, { units: [estimate('segments'), estimate('thoughts')] }));
        if (summary.paused) note(review, msg('import.bulk.paused'));
        review.appendChild(frame.link(doc, 'ss-inline-link', msg('shell.status'), '/app/health/'));
        note(review, t('trust'));
        const controls = actions(review);
        button(controls, t('start'), () => manage('connect', params), true);
        cancel(controls);
      }, true);
      cancel(row);
    }

    async function manage(command, params) {
      try { await request(command, params); }
      catch (error) { if (!ended()) await load(error.message); return; }
      if (!ended()) await load();
    }

    function budget(parent, b) {
      const body = parent.appendChild(make('section', 'ha-panel'));
      body.appendChild(make('h2', null, b.name));
      if (!b.connected) { note(body, state('disconnected')); return; }
      for (const [key, name] of Object.entries(b.accounts)) note(body, key === 'cash' ? t('cash') : name);
      if (b.checked) body.appendChild(frame.renderFactsList(doc, [{
        label: msg('sources.email.steady.fact.last.checked'),
        value: new Date(b.checked * 1000).toLocaleString(undefined, { timeZone: ctx.timeZone }),
      }]));
      if (b.paused) note(body, state('paused'));
      else if (b.error) fail(body, b.error);
      const row = actions(body);
      const params = { id: b.id };
      if (!b.paused) button(row, msg('sources.email.steady.action.check'), () => manage('sync', params), true);
      const toggle = b.paused ? 'resume' : 'pause';
      button(row, msg('sources.photos.action.' + toggle), () => manage(toggle, params));
      button(row, msg('sources.syncs.action.reconnect'), () => setup(panel('ready_to_set_up'), true, b.id));
      button(row, action('disconnect'), () => {
        const confirmation = panel('on');
        confirmation.appendChild(make('h2', null, b.name));
        note(confirmation, t('remove'));
        const controls = actions(confirmation);
        button(controls, action('disconnect'), () => manage('disconnect', params), true);
        cancel(controls);
      });
    }

    async function load(error) {
      secret = '';
      let data;
      try { data = await request(); }
      catch (problem) {
        if (ended()) return;
        const body = panel('unavailable');
        fail(body, problem.message);
        button(body, action('try.again'), () => load());
      }
      if (ended()) return;
      if (!ready && ctx.ready) { ctx.ready(data ? 'content' : 'error'); ready = true; }
      if (!data) return;
      const active = data.budgets.filter(b => b.connected);
      const body = panel(!active.length ? 'ready_to_set_up' : active.every(b => b.paused) ? 'paused'
        : active.some(b => b.error && !b.paused) ? 'needs_attention' : 'on');
      if (error && !active.some(b => b.error === error)) fail(body, error);
      data.budgets.forEach(b => budget(body, b));
      if (!active.length) setup(body, false);
      else button(body, t('add'), () => setup(panel('ready_to_set_up'), true));
      frame.notifyBadgesRefresh?.();
    }
    load();
    return { dispose() { disposed = true; secret = ''; } };
  }
  global.SolSelectiveSync.registerDetail('lunchmoney', { mount });
})(typeof window !== 'undefined' ? window : globalThis);
