// SPDX-License-Identifier: AGPL-3.0-only
// Copyright (c) 2026 sol pbc

(function (global) {
  'use strict';
  const api = '/app/settings/api/oura';
  const redirect = 'http://localhost:8765/callback';
  const mobileRedirect = 'solstone://oauth/callback';
  const t = (key) => global.JournalI18n.render(key, []);
  const copy = (key) => t('journal.window.sources.oura.' + key);
  // An attempt lives five minutes from when the journal began it.
  const FOLLOW_MS = 30000;
  // How long the look right before a change may hold it up.
  const BEFORE_BOUNDS = { firstByteMs: 10000, stallMs: 10000 };
  const codeOf = (error) => (error && error.payload && error.payload.error) || '';

  function mount(ctx, root, frame) {
    const doc = global.document;
    let disposed = false;
    const ended = () => disposed || ctx.disposed;
    let status = null, active, reported = '';
    let statusReads = 0, loads = 0, screens = 0, editing = false, asking = false;
    let stopFollowing = null;
    // Changes on their way, and whether a return came meanwhile. It is read for
    // when they have ended, unless the page has read again by itself since.
    let changing = 0, owed = false;
    let look = null; // what the wait for a sign-in reads
    // What is typed, for a form that is drawn again. The address of a sign-in
    // works once: it is kept nowhere but here, and only while its attempt is open.
    // One the app `handed` over, which the owner never typed, goes with a lock. If
    // it is `unsent` it is `held` instead: not drawn, and sent at the next press.
    let draft = {}, returned = {};
    // Changes nothing has confirmed yet, by subject. A later status can.
    const unconfirmed = new Map();
    // Where the owner was told so, by subject.
    const told = new Map();
    const drawn = (subject) => told.has(subject) && root.contains(told.get(subject));
    const copyTimers = new Map();
    const clearCopyTimers = () => {
      copyTimers.forEach((id) => unschedule(id));
      copyTimers.clear();
    };
    const schedule = (fn, ms) => (typeof ctx.setTimeout === 'function' ? ctx.setTimeout(fn, ms) : global.setTimeout(fn, ms));
    const unschedule = (id) => {
      if (!id) return;
      if (typeof ctx.clearTimeout === 'function') ctx.clearTimeout(id);
      else global.clearTimeout(id);
    };

    function keepReturnVisible() {
      const address = doc.getElementById('oura-return');
      if (address && doc.activeElement === address) {
        global.requestAnimationFrame(() => {
          if (doc.activeElement === address) address.parentNode?.scrollIntoView?.({ block: 'center' });
        });
      }
    }
    if (ctx.on) {
      ctx.on(global, 'resize', keepReturnVisible);
      if (global.visualViewport) ctx.on(global.visualViewport, 'resize', keepReturnVisible);
    }

    async function readStatus(fresh = true, from = ctx, options = {}) {
      owed = false;
      const asked = ++statusReads;
      const read = await from.read(api, { fresh, ...options });
      if (asked !== statusReads || ended()) return read;
      status = read;
      unconfirmed.forEach((shown, subject) => {
        if (!shown(read)) return;
        unconfirmed.delete(subject);
        global.SolWrites.settled(ctx, subject);
      });
      return read;
    }
    // What a change is known to have made, in case the next read gets no answer.
    function patch(values) {
      statusReads += 1;
      status = { ...status, ...values };
    }
    // What is so right before a change goes, which can be newer than what is
    // drawn. It answers also when the page has gone, so the change can end.
    const readBefore = () => readStatus(true, global.SolWrites.page(),
      { scope: 'shell', bounds: BEFORE_BOUNDS, retry: false }).catch(() => null);
    function notify(title) {
      global.AppServices?.notifications?.show({ icon: 'triangle-alert', title, message: copy('name'), action: global.location.pathname });
    }
    // A change has ended, and the owner has gone on since: what is open stays.
    // `text` tells it, unless the account is there to show it.
    function passed(text, failed) {
      const plain = !active && !asking && !editing && !stopFollowing && !draft.client && !draft.secret;
      if (plain) draw();
      if (text && (failed || !plain)) notify(text);
    }
    const reason = (result) => (result.state === 'denied' && codeOf(result.error)) || copy(errorKey(codeOf(result.error)));
    // Sends one change and answers with its reply, if it came. Throws what to
    // tell the owner when nothing shows that it was made. `shown` gets what was
    // so before the change if it is `compared` with that, or null when no read
    // said so, and `made` takes over what the change is known to have made.
    // `over` is asked whether a reason given by the journal is how it ended, and
    // `done` is what tells an owner who has gone on that it was made. `still` is
    // false once the PIN was needed after the owner's press: then nothing goes.
    async function make(path, method, value, {
      subject, kind, repeatable, shown, compared = false, refused, made = () => {}, over = () => false, done, still, sending = () => {},
    }) {
      const request = { method, noAuthRedirect: true };
      if (value !== undefined) {
        request.headers = { 'Content-Type': 'application/json' };
        request.body = JSON.stringify(value);
      }
      let before = null;
      const proves = (read) => shown(read, before);
      const result = await global.SolWrites.settle(ctx, {
        subject, kind, repeatable,
        intent: JSON.stringify([method, value]),
        refused: (error) => refused.includes(codeOf(error)) || refused.includes(error.status),
        ...(compared || still ? { first: async (end) => {
          // A doubt about an earlier one must not settle this one.
          unconfirmed.delete(subject);
          if (still && !still()) end({ state: 'not_sent' });
          else if (compared) before = await readBefore();
          if (ended()) end({ state: 'not_sent' });
        } } : {}),
        send: () => {
          unconfirmed.delete(subject);
          sending();
          return ctx.read(api + path, request).catch((error) => {
            // The journal gives only a code. The helper tells this when nobody
            // waits for the refusal any more.
            if (error?.payload) error.serverMessage = `${copy(errorKey(codeOf(error)))} · ${copy('name')}`;
            throw error;
          });
        },
        check: () => readStatus(),
        shown: proves,
        late: (answer) => takeLate(subject, answer, made, done),
      });
      const code = codeOf(result.error);
      let saved = result.state === 'saved';
      // An attempt that is gone may have been used by the same change before.
      if (code === 'attempt_gone' && result.state === 'refused') saved = await readStatus().then(proves, () => false);
      if (saved) {
        unconfirmed.delete(subject);
        made(result.value || {});
        return result.value || {};
      }
      const error = new Error(result.state);
      const isOver = result.state === 'unconfirmed' && code && over();
      if (isOver) global.SolWrites.settled(ctx, subject);
      else if (result.state === 'unconfirmed') unconfirmed.set(subject, proves);
      error.stays = code === 'invalid_callback';
      // Of one that a newer press replaced there is nothing to say.
      error.words = result.state === 'dropped' ? ''
        : (!isOver && global.SolWrites.unsettledText(result.state)) || reason(result);
      error.subject = subject;
      throw error;
    }
    async function change(...what) {
      changing += 1;
      try { return await make(...what); } finally {
        // What follows is drawn first, and often reads by itself.
        ctx.setTimeout(() => {
          changing -= 1;
          if (owed) readAgain();
        }, 0);
      }
    }
    // The answer to a change the owner was told couldn't be confirmed.
    async function takeLate(subject, result, made, done) {
      unconfirmed.delete(subject);
      if (result.state === 'saved') {
        made(result.value || {});
        await readStatus().catch(() => {});
        if (ended()) return;
        if (drawn(subject)) draw();
        else passed(done);
        return;
      }
      if (result.state === 'denied') forgetReturn();
      const text = reason(result);
      if (!drawn(subject)) {
        notify(text);
        return;
      }
      told.get(subject).textContent = text;
      // It can have used the attempt up.
      const id = status.pending_setup?.attemptId;
      if (!id) return;
      await readStatus().catch(() => {});
      if (!ended() && drawn(subject) && status.pending_setup?.attemptId !== id) draw(text);
    }
    async function start(value, still) {
      await change('/sign-in', 'POST', value, {
        subject: 'oura sign-in',
        kind: 'oura-sign-in',
        still,
        // Each comes before the attempt there was is replaced.
        refused: ['owner_required', 400, 409],
        compared: true,
        shown: (read, before) => Boolean(before && read.pending_setup)
          && read.pending_setup.attemptId !== before.pending_setup?.attemptId
          && read.pending_setup.redirectUri === value.redirect_uri,
        made: (started) => patch({ pending_setup: started.attemptId ? started : status.pending_setup }),
      });
      return status.pending_setup;
    }
    function forgetReturn() {
      returned = {};
      const address = root.querySelector('#oura-return');
      if (address) address.value = '';
    }
    async function finishAttempt(id, callbackUrl, still) {
      const address = returned;
      try {
        await change('/sign-in/' + encodeURIComponent(id), 'POST', { callback_url: callbackUrl }, {
          subject: 'oura attempt ' + id,
          kind: 'oura-finish',
          still,
          sending() { address.unsent = false; },
          // After the first three, each uses the attempt up without connecting
          // anything: it comes before the journal saves what Oura gave it.
          refused: ['owner_required', 'attempt_gone', 'invalid_callback', 'authorization_declined', 'authorization_callback',
            'sync_lock', 'http_post', 'http_read', 'http_utf8', 'http_response_too_large', 'authorization_exchange',
            'authorization_response'],
          compared: true,
          // Already connected, only the fault it takes away can tell.
          shown: (read, before) => Boolean(before) && read.connected && !read.pending_setup
            && (!before.connected || Boolean(before.attention_code && !read.attention_code)),
          over: () => Boolean(status) && !status.connected && !status.pending_setup,
          made() {
            patch({ has_app: true, connected: true, attention_code: null, pending_setup: null });
            frame.notifyBadgesRefresh?.();
          },
        });
      } catch (err) {
        address.unsent = err.message === 'not_sent';
        if (err.message === 'denied' || (returned === address && address.held && !address.unsent)) forgetReturn();
        throw err;
      }
    }
    async function cancelAttempt(id) {
      await change('/sign-in/' + encodeURIComponent(id), 'DELETE', undefined, {
        subject: 'oura cancel ' + id,
        repeatable: true,
        refused: ['owner_required', 'attempt_gone', 'storage'],
        shown: (read) => read.pending_setup?.attemptId !== id,
        made() {
          patch({ pending_setup: null });
          frame.notifyBadgesRefresh?.();
        },
      });
    }
    // Frees an attempt of the app's own sign-in once this page is gone.
    function free(id) {
      ctx.fetch(api + '/sign-in/' + encodeURIComponent(id), { method: 'DELETE', credentials: 'same-origin' }).catch(() => {});
    }
    // Asks the journal, now and then, whether it still has the attempt, and
    // when it hasn't, answers with what to tell the owner.
    function follow(id, gone) {
      const at = screens;
      const wasConnected = status.connected;
      look = async () => {
        const doubts = unconfirmed.size;
        try { await readStatus(); } catch (_) { return; }
        if (ended() || at !== screens || status.pending_setup?.attemptId === id) return;
        if (unconfirmed.has('oura attempt ' + id)) gone(global.SolWrites.unsettledText('unconfirmed'));
        else gone(unconfirmed.size < doubts || (status.connected && !wasConnected) ? null : copy('expired'));
      };
      stopFollowing = ctx.visibleInterval(() => readAgain(), FOLLOW_MS);
    }
    function readAgain() {
      if (changing) {
        owed = true;
        return undefined;
      }
      if (ended()) return undefined;
      return stopFollowing ? look() : refresh();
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
      screens += 1;
      asking = false;
      stopFollowing?.();
      stopFollowing = look = null;
      clearCopyTimers();
      const shell = frame.renderDetailShell(doc, { title: copy('name'), state, lede: copy('description') });
      root.replaceChildren(shell.card);
      return shell.body;
    }
    // `notice` is a text, or what `change` threw.
    function message(body, notice) {
      const line = frame.text(doc, 'span', null, notice.words || notice);
      body.appendChild(frame.renderNotice(doc, { tone: 'err', children: [line] }));
      if (notice.subject) told.set(notice.subject, line);
    }
    function errorKey(code) {
      return ({ invalid_callback: 'invalid', attempt_gone: 'expired', authorization_declined: 'declined',
        port_unavailable: 'port', busy: 'busy', storage: 'load' })[code] || 'failed';
    }
    function openAuthorizeUrl(url) {
      if (global.solstoneOutside && typeof global.solstoneOutside.openDelayed === 'function') {
        if (global.solstoneOutside.openDelayed(url)) return;
      }
      if (typeof global.open === 'function') {
        global.open(url, '_blank', 'noopener,noreferrer');
      }
    }
    function resumePending(pending, notice) {
      const id = pending.attemptId;
      const panel = screen('setting_up');
      const at = screens;
      if (notice) message(panel, notice);
      panel.appendChild(frame.text(doc, 'p', 'ss-note', copy('waiting')));
      const actions = frame.el(doc, 'div', 'ss-act-row');
      panel.appendChild(actions);
      const feedback = frame.el(doc, 'p', 'ss-field-err', { role: 'alert' });
      const cancelBtn = button(actions, t('journal.window.sources.selective.action.cancel'), async () => {
        if (cancelBtn.disabled) return;
        cancelBtn.disabled = true;
        try {
          await cancelAttempt(id);
          if (ended()) return;
          if (at === screens) await load();
          else passed();
        } catch (err) {
          if (ended()) return;
          if (at !== screens) {
            passed(err.words, true);
            return;
          }
          feedback.textContent = err.words;
          told.set(err.subject, feedback);
          cancelBtn.disabled = false;
        }
      });
      if (pending.authorizeUrl) {
        button(actions, copy('open'), () => openAuthorizeUrl(pending.authorizeUrl));
      }
      const address = field(panel, copy('paste'), 'url', 'oura-return');
      const returnRow = frame.el(doc, 'div', 'oura-return-row');
      address.parentNode.appendChild(returnRow);
      returnRow.appendChild(address);
      address.value = returned.held ? '' : returned.value || '';
      address.addEventListener('input', () => { returned = { id, value: address.value }; });
      address.addEventListener('focus', keepReturnVisible);
      let finishing = false;
      const finish = button(returnRow, t('journal.window.settings.plaud.action.finish'), async () => {
        if (finish.disabled) return;
        finish.disabled = true;
        finishing = true;
        try {
          await finishAttempt(id, returned.held ? returned.value : address.value.trim());
          if (ended()) return;
          if (at === screens) await load();
          else passed();
        } catch (err) {
          if (ended()) return;
          if (at !== screens) {
            passed(err.words, true);
            return;
          }
          finishing = false;
          if (!err.stays) {
            await load(err);
            return;
          }
          feedback.textContent = err.words;
          address.focus();
          keepReturnVisible();
          finish.disabled = false;
        }
      });
      panel.appendChild(feedback);
      address.addEventListener('keydown', (e) => {
        if (e.key === 'Enter') { e.preventDefault(); finish.click(); }
      });
      follow(id, (text) => {
        if (!finishing) draw(text);
      });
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
    // The last one that was asked for draws.
    async function load(notice, editApp = false, fresh = Boolean(status)) {
      if (notice?.words === '') notice = null;
      const at = screens;
      const asked = ++loads;
      // Without an answer, what was read before still stands. An unconfirmed
      // change has just been looked for.
      try {
        if (notice?.message !== 'unconfirmed') await readStatus(fresh);
      } catch (_) { /* Drawn below. */ }
      if (ended()) return;
      if (at !== screens || asked !== loads) {
        if (notice) notify(notice.words || notice);
        return;
      }
      draw(notice, editApp);
    }
    // Reads once, and draws only what that changes.
    async function refresh() {
      if (!status) {
        await load(null, false, true);
        return;
      }
      const at = screens;
      const before = JSON.stringify(status);
      const doubts = Array.from(unconfirmed.keys()).filter(drawn);
      try { await readStatus(); } catch (_) { return; }
      if (ended() || at !== screens) return;
      if (doubts.some((subject) => !unconfirmed.has(subject))) draw();
      else drawChanged(before);
    }
    function drawChanged(before) {
      // An app being typed stays, and so does a question.
      if (!active && !asking && !draft.client && !draft.secret && JSON.stringify(status) !== before) draw(null, editing);
    }
    function draw(notice, editApp = false) {
      editing = editApp;
      if (status?.pending_setup?.attemptId !== returned.id) returned = {};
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
      const kind = status ? 'content' : 'error';
      if (reported !== 'content' && reported !== kind && ctx.ready) { reported = kind; ctx.ready(kind); }
      if (notice) message(body, notice);
      if (!status) {
        message(body, copy('load'));
        button(body, t('journal.window.sources.selective.action.try.again'), () => load());
        return;
      }
      if (status.pending_setup && status.pending_setup.attemptId && !editApp) {
        resumePending(status.pending_setup, notice);
        return;
      }
      if (attentionCode && !editApp) {
        const key = attentionCopyKey(attentionCode);
        if (key) message(body, copy(key));
      }
      if (status.connected && !editApp) {
        const actions = frame.el(doc, 'div', 'ss-act-row');
        body.appendChild(actions);
        if (status.has_app) {
          button(actions, t('journal.window.settings.button.label.change'), () => load(null, true));
        }
        signInButtons(
          actions,
          t('journal.window.settings.plaud.action.sign.in.again'),
          (manual) => signIn(null, manual),
          attentionCode === 'auth',
        );
        button(actions, t('journal.window.sources.selective.action.disconnect'), () => {
          asking = true;
          body.replaceChildren(frame.text(doc, 'p', 'ss-note', copy('disconnect')));
          const confirmActions = frame.el(doc, 'div', 'ss-act-row');
          body.appendChild(confirmActions);
          button(confirmActions, t('journal.window.sources.selective.action.cancel'), () => load());
          const confirm = button(confirmActions, t('journal.window.sources.selective.action.disconnect'), async () => {
            if (confirm.disabled) return;
            confirm.disabled = true;
            const at = screens;
            const done = t('journal.window.sources.catalog.sync.status.disconnected');
            let problem = null;
            try {
              await change('', 'DELETE', undefined, {
                subject: 'oura',
                kind: 'oura-disconnect',
                // Its storage error can follow part of it.
                refused: ['owner_required'],
                shown: (read) => !read.connected,
                made() {
                  patch({ connected: false, attention_code: null, pending_setup: null });
                  frame.notifyBadgesRefresh?.();
                },
                done,
              });
            } catch (err) { problem = err; }
            if (ended()) return;
            if (at === screens) await load(problem);
            else passed(problem ? problem.words : done, Boolean(problem));
          });
        });
        return;
      }
      if (status.has_app && !editApp) {
        const editRow = frame.el(doc, 'div', 'ss-act-row');
        body.appendChild(editRow);
        button(editRow, t('journal.window.settings.button.label.change'), () => load(null, true));
      }
      const panel = frame.el(doc, 'div', 'ss-form-panel');
      body.appendChild(panel);
      if (editApp) {
        button(panel, t('journal.window.sources.selective.action.cancel'), () => {
          draft = {};
          load();
        });
      }
      let client, secret;
      if (editApp || !status.has_app) {
        panel.appendChild(frame.text(doc, 'p', 'ss-note', copy('register')));
        const registration = frame.el(doc, 'div', 'ss-field');
        panel.appendChild(registration);
        const copyLabel = t('journal.window.settings.button.label.copy');
        const copiedLabel = t('journal.window.settings.visible.text.copied');
        const copyFailedLabel = t('journal.window.settings.visible.text.couldn.t.copy.select.the.text');
        const copyFeedback = frame.el(doc, 'p', 'ss-note', { role: 'status', 'aria-live': 'polite' });
        copyFeedback.hidden = true;
        const addCopyableUri = (uri) => {
          const row = frame.el(doc, 'div', 'ss-uri-row');
          row.appendChild(frame.text(doc, 'code', 'ss-note ss-uri-code', uri));
          const copyBtn = frame.text(doc, 'button', 'ss-btn ss-uri-copy', copyLabel, {
            type: 'button',
            'aria-label': `${copyLabel} ${uri}`,
          });
          copyBtn.addEventListener('click', async () => {
            try {
              const write = global.convey && typeof global.convey.copyToClipboard === 'function'
                ? global.convey.copyToClipboard(uri)
                : global.navigator?.clipboard?.writeText
                  ? global.navigator.clipboard.writeText(uri)
                  : Promise.reject(new Error('clipboard unavailable'));
              await write;
              copyFeedback.hidden = true;
              copyFeedback.textContent = '';
              copyBtn.textContent = copiedLabel;
              unschedule(copyTimers.get(copyBtn));
              copyTimers.set(copyBtn, schedule(() => {
                copyTimers.delete(copyBtn);
                copyBtn.textContent = copyLabel;
              }, 2000));
            } catch (error) {
              copyFeedback.textContent = copyFailedLabel;
              copyFeedback.hidden = false;
              if (global.logError) global.logError(error, { context: 'oura redirect uri copy failed' });
            }
          });
          row.appendChild(copyBtn);
          registration.appendChild(row);
        };
        addCopyableUri(redirect);
        addCopyableUri(mobileRedirect);
        registration.appendChild(copyFeedback);
        const portal = frame.text(doc, 'a', 'ss-btn', copy('portal'), {
          href: 'https://developer.ouraring.com/', target: '_blank', rel: 'noopener noreferrer',
        });
        registration.appendChild(portal);
        client = field(panel, copy('client'), 'text', 'oura-client');
        secret = field(panel, copy('secret'), 'password', 'oura-secret');
        client.value = draft.client || '';
        secret.value = draft.secret || '';
        client.addEventListener('input', () => { draft.client = client.value; });
        secret.addEventListener('input', () => { draft.secret = secret.value; });
      }
      signInButtons(panel, copy('connect'), (manual) => {
        if (client && !client.value.trim()) { client.focus(); return; }
        if (secret && !secret.value.trim()) { secret.focus(); return; }
        const app = client ? { client_id: client.value.trim(), client_secret: secret.value.trim() } : null;
        void signIn(app, manual, editApp);
      }, true);
    }
    async function signIn(app, manual, editApp = false) {
      if (active) return;
      const broker = global.solstoneOAuthBroker;
      if (!broker) { await load(copy('failed'), editApp); return; }
      const controller = new AbortController();
      const still = global.solContinuity.visit();
      active = controller;
      returned = {};
      const panel = screen('setting_up');
      panel.appendChild(frame.text(doc, 'p', 'ss-note', copy('waiting')));
      const actions = frame.el(doc, 'div', 'ss-act-row');
      panel.appendChild(actions);
      // The attempt, while it is this page's to free.
      let attempt = null;
      let explicitCancel = false;
      // Whether another screen of this page has taken the attempt over.
      let handed = false;
      button(actions, t('journal.window.sources.selective.action.cancel'), () => {
        explicitCancel = true;
        controller.abort();
      });
      let notice;
      try {
        const preferences = [{ mode: 'loopback', host: 'localhost', path: '/callback', port: 8765 }];
        if (!manual) preferences.push({ mode: 'custom_scheme', uri: mobileRedirect });
        const result = await broker.run({
          preferences,
          stopOnPortConflict: true, allowJournalLoopback: false, signal: controller.signal,
          start: async ({ redirectUri }) => {
            if (redirectUri && redirectUri !== redirect && redirectUri !== mobileRedirect) throw new Error('invalid_redirect');
            const value = await start({ redirect_uri: redirectUri || redirect, app }, still);
            app = null;
            draft = {};
            attempt = value.attemptId;
            if (controller.signal.aborted) throw new Error('cancelled');
            follow(attempt, (text) => {
              if (!attempt) return;
              attempt = null;
              notice = text;
              controller.abort();
            });
            return value;
          },
          finish: async ({ attemptId, callbackUrl }) => {
            if (ended() || controller.signal.aborted) throw new Error('cancelled');
            // From here on the journal decides what becomes of it.
            attempt = null;
            returned = { id: attemptId, value: callbackUrl, handed: true, unsent: true, held: !still() };
            try { await finishAttempt(attemptId, callbackUrl, still); } catch (err) {
              if (err.stays) attempt = attemptId;
              throw err;
            }
            return {};
          },
          onPasteFallback: async () => {
            attempt = null;
            handed = true;
            if (!ended()) resumePending(status.pending_setup);
            return {};
          },
        });
        if (!handed && !result.ok && !controller.signal.aborted && result.outcome !== 'cancelled') {
          notice = copy(errorKey(result.reason || result.outcome));
        }
      } catch (err) {
        if (!controller.signal.aborted) notice = err.words ? err : copy(errorKey(err.message));
      }
      active = null;
      if (ended()) {
        if (attempt) free(attempt);
        return;
      }
      if (handed) return;
      if (attempt && (explicitCancel || still())) {
        try { await cancelAttempt(attempt); } catch (err) { if (explicitCancel) notice = err; }
      }
      if (!ended()) await load(notice, editApp && Boolean(draft.client));
    }
    ctx.on(global, 'sol-dashboard-pin-needed', () => {
      if (!returned.handed) return;
      if (!returned.unsent) forgetReturn();
      else {
        returned.held = true;
        const address = root.querySelector('#oura-return');
        if (address) address.value = '';
      }
    });
    // A sign-in that is followed reads by itself, unless it is only followed
    // since the page came back.
    ctx.onReturn(() => {
      owed = true;
      ctx.setTimeout(() => { if (owed) readAgain(); }, 0);
    });
    void load();
    return {
      dispose() {
        disposed = true;
        returned = {};
        clearCopyTimers();
        if (active) active.abort();
      },
    };
  }
  global.SolSelectiveSync.registerDetail('oura', { mount });
})(typeof window !== 'undefined' ? window : globalThis);
