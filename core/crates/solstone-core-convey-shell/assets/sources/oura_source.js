// SPDX-License-Identifier: AGPL-3.0-only
// Copyright (c) 2026 sol pbc

(function (global) {
  'use strict';
  const api = '/app/settings/api/oura';
  const redirect = 'http://localhost:8765/callback';
  const mobileRedirect = 'solstone://oauth/callback';
  const t = (key) => global.JournalI18n.render(key, []);
  const copy = (key) => t('journal.window.sources.oura.' + key);

  function mount(ctx, root, frame) {
    const doc = global.document;
    let attempt, status, active, timer, reported = false;

    function keepReturnVisible() {
      const address = doc.getElementById('oura-return');
      if (address && doc.activeElement === address) {
        global.requestAnimationFrame(() => {
          if (doc.activeElement === address) address.parentNode.scrollIntoView({ block: 'center' });
        });
      }
    }
    if (ctx.on) {
      ctx.on(global, 'resize', keepReturnVisible);
      if (global.visualViewport) ctx.on(global.visualViewport, 'resize', keepReturnVisible);
    }

    async function request(path, method = 'GET', value) {
      const init = { method, cache: 'no-store', credentials: 'same-origin' };
      if (value !== undefined) {
        init.headers = { 'Content-Type': 'application/json' };
        init.body = JSON.stringify(value);
      }
      const res = await ctx.fetch(api + path, init);
      const body = await res.json();
      if (!res.ok) throw new Error(body.error || 'failed');
      return body;
    }
    function field(parent, label, type, id) {
      const group = frame.el(doc, 'div', 'ss-field');
      parent.appendChild(group);
      group.appendChild(frame.text(doc, 'label', 'ss-toggle-title', label, { for: id }));
      const input = frame.el(doc, 'input', 'ss-input', { type, id, autocomplete: 'off', spellcheck: 'false' });
      group.appendChild(input);
      return input;
    }
    function button(parent, label, action, primary = false) {
      const btn = frame.text(doc, 'button', primary ? 'ss-btn pri' : 'ss-btn', label, { type: 'button' });
      btn.addEventListener('click', action);
      parent.appendChild(btn);
      return btn;
    }
    function screen(state) {
      const shell = frame.renderDetailShell(doc, { title: copy('name'), state, lede: copy('description') });
      root.replaceChildren(shell.card);
      return shell.body;
    }
    function message(body, key) {
      body.appendChild(frame.renderNotice(doc, { tone: 'err', text: copy(key) }));
    }
    function errorKey(code) {
      return ({ invalid_callback: 'invalid', attempt_gone: 'expired', authorization_declined: 'declined',
        port_unavailable: 'port', busy: 'busy', storage: 'load' })[code] || 'failed';
    }
    async function release(id) {
      if (id) await request('/sign-in/' + encodeURIComponent(id), 'DELETE').catch(() => {});
    }
    function signInButtons(body, label, start, primary = false) {
      button(body, label, () => start(false), primary);
      const nav = global.navigator;
      const phoneOrTablet = /Android|iPad|iPhone|iPod/i.test(nav.userAgent) ||
        (nav.platform === 'MacIntel' && nav.maxTouchPoints > 1);
      if (phoneOrTablet && global.solstoneOAuthBroker?.supportsNativeBroker()) {
        button(body, copy('manual'), () => start(true));
      }
    }
    function attentionCopyKey(code) {
      if (code === 'auth') return 'attention.auth';
      if (code === 'membership') return 'attention.membership';
      if (code === 'storage') return 'load';
      return '';
    }
    async function load(notice, editApp = false) {
      try { status = await request(''); } catch (_) { status = null; }
      if (ctx.disposed) return;
      const attentionCode = status && status.connected && typeof status.attention_code === 'string'
        ? status.attention_code.trim()
        : '';
      const screenState = !status
        ? 'unavailable'
        : !status.connected
          ? 'ready_to_set_up'
          : attentionCode
            ? 'needs_attention'
            : 'on';
      const body = screen(screenState);
      if (!reported && ctx.ready) { reported = true; ctx.ready(status ? 'content' : 'error'); }
      if (notice) message(body, notice);
      if (!status) {
        if (notice !== 'load') message(body, 'load');
        button(body, t('journal.window.sources.selective.action.try.again'), () => load());
        return;
      }
      if (attentionCode && !editApp) {
        const key = attentionCopyKey(attentionCode);
        if (key) message(body, key);
      }
      if (status.has_app && !editApp) {
        button(body, t('journal.window.settings.button.label.change'), () => load(null, true));
      }
      if (status.connected && !editApp) {
        signInButtons(
          body,
          t('journal.window.settings.plaud.action.sign.in.again'),
          (manual) => signIn(null, manual),
          attentionCode === 'auth',
        );
        button(body, t('journal.window.sources.selective.action.disconnect'), () => {
          body.replaceChildren(frame.text(doc, 'p', 'ss-note', copy('disconnect')));
          button(body, t('journal.window.sources.selective.action.cancel'), () => load());
          const confirm = button(body, t('journal.window.sources.selective.action.disconnect'), async () => {
            confirm.disabled = true;
            try {
              await request('', 'DELETE');
              if (frame && typeof frame.notifyBadgesRefresh === 'function') frame.notifyBadgesRefresh();
              await load();
            }
            catch (_) { await load('load'); }
          });
        });
        return;
      }
      if (editApp) button(body, t('journal.window.sources.selective.action.cancel'), () => load());
      let client, secret;
      if (editApp || !status.has_app) {
        body.appendChild(frame.text(doc, 'p', 'ss-note', copy('register')));
        const registration = frame.el(doc, 'div', 'ss-field');
        body.appendChild(registration);
        registration.appendChild(frame.text(doc, 'code', 'ss-note', redirect));
        registration.appendChild(frame.text(doc, 'code', 'ss-note', mobileRedirect));
        const portal = frame.text(doc, 'a', 'ss-btn', copy('portal'), {
          href: 'https://developer.ouraring.com/', target: '_blank', rel: 'noopener noreferrer',
        });
        registration.appendChild(portal);
        client = field(body, copy('client'), 'text', 'oura-client');
        secret = field(body, copy('secret'), 'password', 'oura-secret');
      }
      signInButtons(body, copy('connect'), (manual) => {
        if (client && !client.value.trim()) { client.focus(); return; }
        if (secret && !secret.value.trim()) { secret.focus(); return; }
        const app = client ? { client_id: client.value.trim(), client_secret: secret.value.trim() } : null;
        if (secret) secret.value = '';
        void signIn(app, manual);
      });
    }
    async function signIn(app, manual) {
      if (active) return;
      const broker = global.solstoneOAuthBroker;
      if (!broker) { await load('failed'); return; }
      const controller = new AbortController();
      active = controller;
      const panel = screen('setting_up');
      panel.appendChild(frame.text(doc, 'p', 'ss-note', copy('waiting')));
      const actions = frame.el(doc, 'div', 'ss-act-row');
      panel.appendChild(actions);
      let expired = false;
      button(actions, t('journal.window.sources.selective.action.cancel'), () => controller.abort());
      timer = global.setTimeout(() => { expired = true; controller.abort(); }, 300000);
      let notice;
      try {
        const preferences = [{ mode: 'loopback', host: 'localhost', path: '/callback', port: 8765 }];
        if (!manual) preferences.push({ mode: 'custom_scheme', uri: mobileRedirect });
        const result = await broker.run({
          preferences,
          stopOnPortConflict: true, allowJournalLoopback: false, signal: controller.signal,
          start: async ({ redirectUri }) => {
            if (redirectUri && redirectUri !== redirect && redirectUri !== mobileRedirect) throw new Error('invalid_redirect');
            const value = await request('/sign-in', 'POST', { redirect_uri: redirectUri || redirect, app });
            app = null;
            attempt = value.attemptId;
            if (controller.signal.aborted) throw new Error('cancelled');
            return value;
          },
          finish: ({ attemptId, callbackUrl }) =>
            request('/sign-in/' + encodeURIComponent(attemptId), 'POST', { callback_url: callbackUrl }),
          onPasteFallback: ({ submitCallbackUrl, openUrl, authorizeUrl }) => new Promise((resolve, reject) => {
            if (controller.signal.aborted) { resolve({ cancelled: true }); return; }
            controller.signal.addEventListener('abort', () => resolve({ cancelled: true }), { once: true });
            button(actions, copy('open'), () => openUrl(authorizeUrl));
            const address = field(panel, copy('paste'), 'url', 'oura-return');
            const feedback = frame.el(doc, 'p', 'ss-field-err', { role: 'alert' });
            const returnRow = frame.el(doc, 'div', 'oura-return-row');
            address.parentNode.appendChild(returnRow);
            returnRow.appendChild(address);
            address.addEventListener('focus', keepReturnVisible);
            const finish = button(returnRow, t('journal.window.settings.plaud.action.finish'), async () => {
              if (finish.disabled) return;
              finish.disabled = true;
              try { await submitCallbackUrl(address.value.trim()); address.value = ''; resolve({}); }
              catch (err) {
                if (err.message !== 'invalid_callback') { reject(err); return; }
                feedback.textContent = copy('invalid');
                address.focus();
                keepReturnVisible();
                finish.disabled = false;
              }
            });
            panel.appendChild(feedback);
            address.addEventListener('keydown', (e) => {
              if (e.key === 'Enter') { e.preventDefault(); finish.click(); }
            });
          }),
        });
        if (result.ok && frame && typeof frame.notifyBadgesRefresh === 'function') {
          frame.notifyBadgesRefresh();
        }
        if (!result.ok && !controller.signal.aborted && result.outcome !== 'cancelled') {
          notice = errorKey(result.reason || result.outcome);
        }
      } catch (err) {
        if (!controller.signal.aborted) notice = errorKey(err.message);
      } finally {
        global.clearTimeout(timer);
        await release(attempt);
        attempt = null;
        active = null;
      }
      if (!ctx.disposed) await load(expired ? 'expired' : notice);
    }
    void load();
    return { dispose() { if (active) active.abort(); } };
  }
  global.SolSelectiveSync.registerDetail('oura', { mount });
})(typeof window !== 'undefined' ? window : globalThis);
