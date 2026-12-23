// SPDX-License-Identifier: AGPL-3.0-only
// Copyright (c) 2026 sol pbc

// First-class Granola source detail view (`/app/sources/granola`) built on
// the shared selective-sync frame (`SolSelectiveSync`).
//
// Backed by the existing `/app/settings/api/granola*` endpoints.

(function (global) {
  'use strict';

  const GRANOLA_API = '/app/settings/api/granola';
  const SYNC_API = '/app/settings/api/granola/sync';
  const POLL_SYNCING_MS = 2000;
  const POLL_SETUP_MS = 30000;
  // How long the look right before a change may hold it up.
  const BEFORE_BOUNDS = { firstByteMs: 10000, stallMs: 10000 };
  // The reply of a change that wasn't sent after all.
  const UNSENT = {};
  // What a key is refused with before anything is changed.
  const KEY_REFUSALS = ['invalid_key', 'key', 'access', 'busy'];

  const ATTENTION_KEYS = {
    invalid_key: 'journal.window.settings.granola.response.invalidkey',
    key: 'journal.window.settings.granola.response.key',
    access: 'journal.window.settings.granola.response.access',
    limited: 'journal.window.settings.granola.response.limited',
    unavailable: 'journal.window.settings.granola.response.unavailable',
    response: 'journal.window.settings.granola.response.response',
    transcript: 'journal.window.settings.granola.response.transcript',
    storage: 'journal.window.settings.granola.response.storage',
    busy: 'journal.window.settings.granola.response.busy',
    stopped: 'journal.window.settings.granola.response.stopped',
  };

  function t(key, args) {
    return global.JournalI18n.render(key, args || []);
  }

  function cardinal(n) {
    return typeof global.JournalI18n.cardinalQuantity === 'function'
      ? global.JournalI18n.cardinalQuantity(n)
      : Number(n);
  }

  function modeFor(data) {
    if (!data.connected) return Number(data.meetings || 0) > 0 ? 'off' : 'ready_to_set_up';
    if (data.attention || data.attention_code) return 'needs_attention';
    if (!data.last_sync) return 'setting_up';
    return 'on';
  }

  function attentionText(data) {
    const code = typeof data.attention_code === 'string' ? data.attention_code.trim() : '';
    if (code && Object.prototype.hasOwnProperty.call(ATTENTION_KEYS, code)) {
      return t(ATTENTION_KEYS[code]);
    }
    return typeof data.attention === 'string' ? data.attention.trim() : '';
  }

  function snapshotKey(data) {
    if (!data) return '';
    return JSON.stringify([
      Boolean(data.connected),
      Boolean(data.syncing),
      Number(data.meetings || 0),
      data.last_sync || null,
      data.last_added || null,
      data.attention || null,
      data.attention_code || null,
    ]);
  }

  function renderGuideStep(doc, key, inlineMap) {
    const li = doc.createElement('li');
    if (global.JournalI18n && typeof global.JournalI18n.renderMarkup === 'function') {
      const nodes = global.JournalI18n.renderMarkup(key, [], { fixed: inlineMap });
      nodes.forEach((n) => li.appendChild(typeof n === 'string' ? doc.createTextNode(n) : n));
    } else {
      li.textContent = t(key);
    }
    return li;
  }

  function mount(ctx, root, frame) {
    const doc = global.document;
    const ended = () => !!ctx.disposed;
    const nowFn = typeof ctx.now === 'function' ? ctx.now : () => Date.now();
    const timeZone = ctx.timeZone || Intl.DateTimeFormat().resolvedOptions().timeZone;

    const state = {
      data: null,
      lastKey: '',
      loadFailed: false,
      reported: '',
      replacing: false,
      guideOpen: null,
      busy: false,
      keyDraft: '',
      keyError: '',
      actionError: '',
      pollMs: 0,
      stopPoll: null,
      statusSeq: 0,
      activeModal: null,
    };
    // Changes nothing has confirmed yet, by subject. A later read can.
    const unconfirmed = new Map();
    // Changes on their way, and whether a return came meanwhile. It is read for
    // when they have ended, unless the page has read again by itself since.
    let changing = 0;
    let owed = false;

    function reportReady(kind) {
      // Content after a first load that failed: the view hasn't failed any more.
      if (state.reported === 'content' || state.reported === kind || typeof ctx.ready !== 'function') return;
      state.reported = kind;
      ctx.ready(kind);
    }

    function clearPoll() {
      if (state.stopPoll) state.stopPoll();
      state.stopPoll = null;
      state.pollMs = 0;
    }

    function closeModal() {
      if (state.activeModal) {
        state.activeModal.close(false);
        state.activeModal = null;
      }
    }

    function schedulePollIfNeeded() {
      if (ended() || !state.data) return;
      let ms = 0;
      if (state.data.syncing) ms = POLL_SYNCING_MS;
      else if (modeFor(state.data) === 'setting_up') ms = POLL_SETUP_MS;
      if (ms === state.pollMs) return;
      clearPoll();
      state.pollMs = ms;
      if (ms) state.stopPoll = ctx.visibleInterval(() => readAgain(), ms);
    }

    // Reads the status and keeps it, unless a newer read has been asked for.
    async function readStatus(fresh, from = ctx, options = {}) {
      owed = false;
      state.statusSeq += 1;
      const asked = state.statusSeq;
      const read = await from.read(GRANOLA_API, { fresh, ...options });
      if (!read || typeof read.connected !== 'boolean') throw new TypeError('unreadable status');
      if (asked !== state.statusSeq || ended()) return read;
      const wasSyncing = Boolean(state.data && state.data.syncing);
      state.data = read;
      state.loadFailed = false;
      if (wasSyncing && !read.syncing) frame.notifyBadgesRefresh();
      unconfirmed.forEach((change, subject) => {
        if (!change.shown || !change.shown(read)) return;
        unconfirmed.delete(subject);
        global.SolWrites.settled(ctx, subject);
        change.saved();
      });
      return read;
    }

    // What is so right before a change goes, which can be newer than what is
    // drawn. It answers also when the page has gone, so the change can end.
    const readBefore = () => readStatus(true, global.SolWrites.page(),
      { scope: 'shell', bounds: BEFORE_BOUNDS, retry: false }).catch(() => null);

    // Sends one change. The journal can make it and then lose the reply or
    // answer with an error, so where the status can tell, it does. `shown` gets
    // what was so before the change if it is `compared` with that, or null when
    // no read said so, and with `anew` each press is a change of its own.
    async function make(change) {
      const { subject } = change;
      let shown = null;
      async function take(result, focusIds) {
        if (ended() || result.state === 'dropped') return;
        let saved = result.state === 'saved';
        if (result.state === 'refused' && change.already && change.already(result.error)) {
          saved = await readStatus(true).then(shown, () => false);
        }
        if (result.state === 'unconfirmed') unconfirmed.set(subject, { ...change, shown });
        else if (result.state !== 'not_sent') unconfirmed.delete(subject);
        if (saved) {
          change.saved();
          if (!shown || !shown(state.data)) {
            state.statusSeq += 1;
            state.data = { ...state.data, ...change.becomes };
            // It is made, whatever becomes of this read.
            await readStatus(true).catch(() => {});
          }
        } else {
          const reason = result.error && result.error.payload && result.error.payload.error;
          change.say(global.SolWrites.unsettledText(result.state) || reason || change.failure);
        }
        repaint(focusIds && focusIds[saved ? 'saved' : 'failed']);
        schedulePollIfNeeded();
      }
      const where = global.location.pathname;
      const settle = () => {
        let before = null;
        shown = change.shown && ((data) => change.shown(data, before));
        return global.SolWrites.settle(ctx, {
          subject,
          intent: change.intent,
          kind: change.kind,
          refused: typeof change.refused === 'function' ? (error) => change.refused(error, before) : change.refused,
          send: async () => {
            // A doubt about an earlier one must not settle this one.
            unconfirmed.delete(subject);
            if (change.compared) before = await readBefore();
            if (change.compared && ended()) {
              global.AppServices?.notifications?.show({
                icon: 'triangle-alert', title: global.SolWrites.unsettledText('not_sent'), action: where,
              });
              return UNSENT;
            }
            return ctx.read(change.url, { ...change.request, noAuthRedirect: true });
          },
          ...(shown ? { check: () => readStatus(true), shown } : {}),
          late: (answer) => take(answer),
        });
      };
      let result = await settle();
      // The one before was made after all, and this press asks for one of its own.
      if (change.anew && result.earlier && !ended() && !state.data.syncing) result = await settle();
      if (result.value === UNSENT) result = { state: 'not_sent' };
      if (ended()) return;
      state.busy = false;
      closeModal();
      await take(result, change.focus || {});
    }

    async function send(change) {
      changing += 1;
      try { await make(change); } finally { changing -= 1; }
      if (owed && !changing) await readAgain();
    }

    function captureFocus() {
      const active = doc.activeElement;
      if (!active || !root.contains(active)) return null;
      const focusId = active.getAttribute && active.getAttribute('data-focus-id');
      if (!focusId) return null;
      const info = { focusId };
      if (active.tagName === 'INPUT' && typeof active.selectionStart === 'number') {
        info.selectionStart = active.selectionStart;
        info.selectionEnd = active.selectionEnd;
      }
      return info;
    }

    function restoreFocus(info, fallbackIds) {
      const ids = [];
      if (info && info.focusId) ids.push(info.focusId);
      if (Array.isArray(fallbackIds)) fallbackIds.forEach((id) => ids.push(id));
      for (let i = 0; i < ids.length; i += 1) {
        const target = root.querySelector('[data-focus-id="' + ids[i] + '"]');
        if (target && typeof target.focus === 'function') {
          target.focus();
          if (info && info.focusId === ids[i] && typeof info.selectionStart === 'number' && typeof target.setSelectionRange === 'function') {
            try { target.setSelectionRange(info.selectionStart, info.selectionEnd); } catch (_) {}
          }
          return;
        }
      }
    }

    async function readAgain(fresh = false) {
      if (changing) owed = true;
      else if (!ended()) await fetchStatus(true, fresh || owed);
    }

    async function fetchStatus(fromPoll, fresh = !fromPoll) {
      try {
        await readStatus(fresh);
      } catch (_) {
        if ((fromPoll && state.data) || ended()) return;
        state.loadFailed = true;
        paint();
        reportReady('error');
        return;
      }
      // A newer read is still out.
      if (!state.data) return;
      if (snapshotKey(state.data) !== state.lastKey) repaint();
      schedulePollIfNeeded();
      reportReady('content');
    }

    async function connectKey() {
      if (state.busy) return;
      const value = state.keyDraft.trim();
      if (!value) {
        state.keyError = t('journal.window.settings.settings.feedback.paste.your.personal.api.key.from');
        paint(['granola-key']);
        return;
      }
      const wasReplacing = state.replacing;
      state.busy = 'connect';
      state.keyError = '';
      state.actionError = '';
      paint();
      await send({
        subject: 'granola',
        intent: `connect ${value}`,
        kind: 'granola-connect',
        url: GRANOLA_API,
        request: {
          method: 'POST',
          headers: { 'Content-Type': 'application/json' },
          body: JSON.stringify({ api_key: value }),
        },
        // It is busy with a check, which can be the one that began once a first
        // copy of this change was saved. The status never says which key it holds,
        // so it can only tell a first one.
        refused: (error, before) => {
          const code = error.payload && error.payload.code;
          return KEY_REFUSALS.includes(code) && (code !== 'busy' || Boolean(before && (!before.connected || before.syncing)));
        },
        already: (error) => error.payload.code === 'busy',
        compared: true,
        shown: (read, before) => Boolean(before) && read.connected && !before.connected,
        becomes: { connected: true, attention: null, attention_code: null },
        saved() {
          // Another key typed meanwhile stays.
          state.replacing = state.keyDraft.trim() !== value;
          if (!state.replacing) state.keyDraft = '';
          state.keyError = '';
          frame.notifyBadgesRefresh();
        },
        failure: t('journal.window.settings.settings.feedback.couldn.t.save.the.key.try'),
        say(text) {
          state.keyError = text;
          // One from somewhere else doesn't close the form this one is typed in.
          state.replacing = state.replacing || state.data.connected;
        },
        focus: {
          saved: wasReplacing ? ['granola-replace', 'granola-check'] : ['granola-check', 'granola-replace'],
          failed: ['granola-key'],
        },
      });
    }

    async function checkNow() {
      if (state.busy || (state.data && state.data.syncing)) return;
      state.busy = 'check';
      state.actionError = '';
      paint();
      await send({
        subject: 'granola check',
        intent: 'check',
        kind: 'granola-check',
        url: SYNC_API,
        request: { method: 'POST' },
        // Every error it answers with comes before the check starts.
        refused: (error) => Boolean(error.payload && error.payload.code),
        already: (error) => error.payload.code === 'busy',
        compared: true,
        anew: true,
        shown: (read, before) => Boolean(read.syncing) || Boolean(before && read.last_sync !== before.last_sync),
        becomes: { syncing: true },
        saved() { state.actionError = ''; },
        failure: t('journal.window.settings.granola.response.unavailable'),
        say(text) { state.actionError = text; },
      });
    }

    function askDisconnect() {
      if (state.busy) return;
      closeModal();
      state.activeModal = frame.openConfirmModal(doc, ctx, root, {
        id: 'disconnect-granola',
        title: t('journal.window.sources.granola.disconnect.modal.title'),
        body: t('journal.window.sources.granola.disconnect.modal.body'),
        cancelLabel: t('journal.window.settings.button.label.cancel'),
        confirmLabel: t('journal.window.settings.button.label.disconnect'),
        danger: true,
        onCancel: () => {
          state.activeModal = null;
          if (state.paintDeferred) {
            state.paintDeferred = false;
            paint();
          }
        },
        onConfirm: () => {
          state.busy = 'disconnect';
          state.actionError = '';
          return send({
            subject: 'granola',
            intent: 'disconnect',
            kind: 'granola-disconnect',
            url: GRANOLA_API,
            request: { method: 'DELETE' },
            // The key goes first, so an error can still follow it.
            refused: [],
            shown: (read) => !read.connected,
            becomes: { connected: false, syncing: false, attention: null, attention_code: null },
            saved() {
              state.replacing = false;
              state.actionError = '';
              frame.notifyBadgesRefresh();
            },
            failure: t('journal.window.settings.visible.text.couldn.t.disconnect.granola.try.again'),
            say(text) { state.actionError = text; },
          });
        },
      });
    }

    // A dialog on the page isn't drawn over; closing it draws what it held back.
    function repaint(focusIds) {
      if (state.activeModal) state.paintDeferred = true;
      else paint(focusIds);
    }

    function paint(explicitFocusIds) {
      if (ended()) return;
      const held = explicitFocusIds ? null : captureFocus();
      closeModal();
      state.paintDeferred = false;
      state.lastKey = snapshotKey(state.data);
      root.textContent = '';

      const title = t('journal.window.sources.syncs.provider.granola');
      if (state.loadFailed) {
        const shell = frame.renderDetailShell(doc, {
          title,
          state: 'unavailable',
        });
        shell.body.appendChild(frame.renderNotice(doc, {
          tone: 'err',
          text: t('journal.window.sources.granola.load.failed'),
        }));
        const actions = frame.el(doc, 'div', 'ss-act-row');
        const retryBtn = frame.text(doc, 'button', 'ss-btn', t('journal.window.sources.selective.action.try.again'), {
          type: 'button',
          'data-granola-action': 'retry-load',
          'data-focus-id': 'granola-retry',
        });
        retryBtn.addEventListener('click', () => {
          fetchStatus(false);
        });
        actions.appendChild(retryBtn);
        shell.body.appendChild(actions);
        root.appendChild(shell.card);
        restoreFocus(held, explicitFocusIds);
        return;
      }

      if (!state.data) return;
      const data = state.data;
      const mode = modeFor(data);
      const meetings = Number(data.meetings || 0);
      const keyFault = mode === 'needs_attention' && data.attention_code === 'key';
      const showKeyForm = !data.connected || state.replacing || keyFault;
      const replacingKey = data.connected && showKeyForm;

      const shell = frame.renderDetailShell(doc, {
        title,
        state: mode,
        lede: t('journal.window.settings.visible.text.your.granola.meetings.come.into.your'),
      });
      const body = shell.body;

      // Setup progress line
      if (mode === 'setting_up') {
        const progressText = data.syncing
          ? (meetings > 0
            ? t('journal.window.settings.granola.progress.intro') + ' ' + t('journal.window.settings.granola.progress.meeting.count', [
              ['quantity', cardinal(meetings)],
              ['meetings', String(meetings)],
            ])
            : t('journal.window.settings.settings.feedback.bringing.in.your.meetings.from.granola'))
          : t('journal.window.settings.settings.feedback.your.journal.will.bring.in.your');
        body.appendChild(frame.renderNotice(doc, { text: progressText }));
      }

      // Attention notice
      if (mode === 'needs_attention') {
        const reason = attentionText(data);
        const kept = meetings > 0
          ? t('journal.window.settings.granola.attention.meeting.count', [
            ['quantity', cardinal(meetings)],
            ['meetings', String(meetings)],
          ])
          : t('journal.window.settings.settings.feedback.nothing.in.your.journal.was.changed');
        const kids = [];
        if (reason) kids.push(frame.text(doc, 'p', 'ss-notice-line', reason));
        kids.push(frame.text(doc, 'p', 'ss-notice-line', kept));
        body.appendChild(frame.renderNotice(doc, { tone: 'warn', children: kids }));
      }

      // Disconnected kept note
      if (mode === 'off') {
        const offText = [
          t('journal.window.settings.granola.disconnected.status'),
          t('journal.window.settings.granola.disconnected.meeting.count', [
            ['quantity', cardinal(meetings)],
            ['meetings', String(meetings)],
          ]),
          t('journal.window.settings.granola.disconnected.reconnect'),
        ].join(' ');
        body.appendChild(frame.renderNotice(doc, { text: offText }));
      }

      // Facts list
      if (mode === 'on' || mode === 'needs_attention') {
        const rows = [];
        const countStr = meetings > 0
          ? t('journal.window.settings.granola.meetings.in.journal', [['count', frame.formatCount(meetings)]])
          : t('journal.window.settings.granola.meetings.none');
        rows.push({ label: t('journal.window.settings.granola.meetings'), value: countStr });
        if (data.last_added) {
          rows.push({
            label: t('journal.window.settings.granola.last.added'),
            value: frame.relativeTime(data.last_added, nowFn(), timeZone),
          });
        }
        if (data.last_sync) {
          rows.push({
            label: t('journal.window.settings.granola.last.checked'),
            value: data.syncing
              ? t('journal.window.settings.granola.checking.now')
              : frame.relativeTime(data.last_sync, nowFn(), timeZone),
          });
        }
        body.appendChild(frame.renderFactsList(doc, rows));
      }

      // API Key form (connect or replace)
      if (showKeyForm) {
        const formBox = frame.el(doc, 'div', 'ss-form-panel', { 'data-granola-key-form': 'true' });

        const guide = frame.el(doc, 'details', 'ss-fold');
        const guideShouldOpen = state.guideOpen === null ? mode === 'ready_to_set_up' : state.guideOpen;
        if (guideShouldOpen) guide.setAttribute('open', '');
        guide.open = guideShouldOpen;
        guide.appendChild(frame.text(doc, 'summary', null, t('journal.window.settings.disclosure.label.how.to.get.your.key'), {
          'data-focus-id': 'granola-guide',
        }));
        guide.addEventListener('toggle', () => {
          state.guideOpen = Boolean(guide.open);
        });
        const guideBody = frame.el(doc, 'div', 'ss-fold-body ss-guide-body');
        guideBody.appendChild(frame.text(doc, 'p', null, t('journal.window.settings.visible.text.api.access.comes.with.granola.business')));
        const ol = frame.el(doc, 'ol', 'ss-guide-steps');
        ol.appendChild(frame.text(doc, 'li', null, t('journal.window.settings.visible.text.open.the.granola.app.on.your')));
        ol.appendChild(renderGuideStep(doc, 'journal.window.settings.granola.guide.settings', {
          settings: frame.text(doc, 'strong', null, 'Settings'),
        }));
        ol.appendChild(renderGuideStep(doc, 'journal.window.settings.granola.guide.connectors', {
          connectors: frame.text(doc, 'strong', null, 'Connectors'),
          personal_keys: frame.text(doc, 'strong', null, 'Personal API keys'),
        }));
        ol.appendChild(renderGuideStep(doc, 'journal.window.settings.granola.guide.create.key', {
          create_key: frame.text(doc, 'strong', null, 'Create new key'),
          personal_notes: frame.text(doc, 'strong', null, 'Personal notes'),
          generate_key: frame.text(doc, 'strong', null, 'Generate API Key'),
        }));
        ol.appendChild(renderGuideStep(doc, 'journal.window.settings.granola.guide.paste.key', {
          key_prefix: frame.text(doc, 'code', null, 'grn_'),
        }));
        guideBody.appendChild(ol);
        guideBody.appendChild(frame.text(doc, 'p', null, t('journal.window.settings.visible.text.personal.notes.covers.the.notes.you')));
        guide.appendChild(guideBody);
        formBox.appendChild(guide);

        const field = frame.el(doc, 'div', 'ss-field');
        const label = frame.text(
          doc,
          'label',
          null,
          replacingKey
            ? t('journal.window.settings.settings.feedback.new.personal.api.key')
            : t('journal.window.settings.settings.feedback.personal.api.key'),
          { for: 'granolaKeyInput' },
        );
        field.appendChild(label);
        const input = frame.el(doc, 'input', 'ss-input', {
          id: 'granolaKeyInput',
          type: 'password',
          autocomplete: 'off',
          spellcheck: 'false',
          placeholder: 'grn_\u2026',
          'aria-describedby': 'granolaKeyNote granolaKeyError',
          'data-1p-ignore': '',
          'data-lpignore': 'true',
          'data-bwignore': 'true',
          'data-focus-id': 'granola-key',
        });
        input.value = state.keyDraft;
        input.addEventListener('input', () => {
          state.keyDraft = input.value;
          if (state.keyError) {
            state.keyError = '';
            const errEl = root.querySelector('#granolaKeyError');
            if (errEl) {
              errEl.textContent = '';
              errEl.hidden = true;
            }
          }
        });
        input.addEventListener('keydown', (event) => {
          if (event.key === 'Enter') {
            event.preventDefault();
            connectKey();
          }
        });
        field.appendChild(input);
        field.appendChild(frame.text(doc, 'p', 'ss-field-help', t('journal.window.settings.visible.text.your.journal.keeps.the.key.and'), { id: 'granolaKeyNote' }));
        const keyErr = frame.text(doc, 'p', 'ss-field-err', state.keyError || '', { id: 'granolaKeyError', role: 'alert' });
        if (!state.keyError) keyErr.hidden = true;
        field.appendChild(keyErr);
        formBox.appendChild(field);

        const actRow = frame.el(doc, 'div', 'ss-act-row');
        const connectLabel = state.busy === 'connect'
          ? t('journal.window.settings.settings.feedback.checking.the.key')
          : (replacingKey
            ? t('journal.window.settings.settings.feedback.use.this.key')
            : t('journal.window.settings.settings.feedback.connect'));
        const connectBtn = frame.text(doc, 'button', 'ss-btn pri', connectLabel, {
          type: 'button',
          'data-granola-action': 'connect',
          'data-focus-id': 'granola-connect',
        });
        if (state.busy === 'connect') {
          connectBtn.setAttribute('aria-busy', 'true');
          connectBtn.setAttribute('aria-disabled', 'true');
        } else if (state.busy) {
          connectBtn.setAttribute('aria-disabled', 'true');
        }
        connectBtn.addEventListener('click', connectKey);
        actRow.appendChild(connectBtn);

        if (state.replacing && !keyFault) {
          const cancelBtn = frame.text(doc, 'button', 'ss-btn', t('journal.window.settings.button.label.cancel'), {
            type: 'button',
            'data-granola-action': 'cancel-replace',
            'data-focus-id': 'granola-cancel-key',
          });
          if (state.busy) cancelBtn.setAttribute('aria-disabled', 'true');
          cancelBtn.addEventListener('click', () => {
            if (state.busy) return;
            state.replacing = false;
            state.keyDraft = '';
            state.keyError = '';
            paint(['granola-replace']);
          });
          actRow.appendChild(cancelBtn);
        }
        formBox.appendChild(actRow);

        if (replacingKey) {
          formBox.appendChild(frame.text(doc, 'p', 'ss-note', t('journal.window.settings.visible.text.your.meetings.stay.in.your.journal')));
        }
        body.appendChild(formBox);
      }

      // Connected controls
      if (data.connected && !state.replacing) {
        const actions = frame.el(doc, 'div', 'ss-act-row');
        if (!keyFault) {
          const checkBtn = frame.text(
            doc,
            'button',
            'ss-btn',
            data.syncing
              ? t('journal.window.settings.settings.feedback.checking')
              : t('journal.window.settings.button.label.check.now'),
            {
              type: 'button',
              'data-granola-action': 'check',
              'data-focus-id': 'granola-check',
            },
          );
          if (state.busy === 'check' || data.syncing) {
            checkBtn.setAttribute('aria-busy', 'true');
            checkBtn.setAttribute('aria-disabled', 'true');
          } else if (state.busy) {
            checkBtn.setAttribute('aria-disabled', 'true');
          }
          checkBtn.addEventListener('click', checkNow);
          actions.appendChild(checkBtn);
        }

        if (!replacingKey) {
          const replaceBtn = frame.text(doc, 'button', 'ss-btn', t('journal.window.settings.button.label.use.a.new.key'), {
            type: 'button',
            'data-granola-action': 'replace',
            'data-focus-id': 'granola-replace',
          });
          if (state.busy) replaceBtn.setAttribute('aria-disabled', 'true');
          replaceBtn.addEventListener('click', () => {
            if (state.busy) return;
            state.replacing = true;
            state.keyError = '';
            paint(['granola-key']);
          });
          actions.appendChild(replaceBtn);
        }

        const discBtn = frame.text(doc, 'button', 'ss-btn', t('journal.window.settings.button.label.disconnect'), {
          type: 'button',
          'data-granola-action': 'disconnect',
          'data-focus-id': 'granola-disconnect',
        });
        if (state.busy === 'disconnect') {
          discBtn.setAttribute('aria-busy', 'true');
          discBtn.setAttribute('aria-disabled', 'true');
        } else if (state.busy) {
          discBtn.setAttribute('aria-disabled', 'true');
        }
        discBtn.addEventListener('click', askDisconnect);
        actions.appendChild(discBtn);
        body.appendChild(actions);

        body.appendChild(frame.text(doc, 'p', 'ss-note', t('journal.window.settings.visible.text.disconnecting.stops.new.meetings.from.coming')));
      }

      if (state.actionError) {
        body.appendChild(frame.renderNotice(doc, { tone: 'err', text: state.actionError }));
      }

      root.appendChild(shell.card);
      restoreFocus(held, explicitFocusIds);
    }

    // While it polls, the poll reads on return.
    ctx.onReturn(() => (state.pollMs ? undefined : readAgain(true)));

    fetchStatus(false).catch((error) => {
      if (!ended()) global.logError?.(error, { context: 'sources-granola' });
    });

    return {
      dispose() {
        clearPoll();
        closeModal();
      },
    };
  }

  if (global.SolSelectiveSync && typeof global.SolSelectiveSync.registerDetail === 'function') {
    global.SolSelectiveSync.registerDetail('granola', { mount });
  }
  if (typeof module !== 'undefined' && module.exports) {
    module.exports = { mount };
  }
})(typeof window !== 'undefined' ? window : globalThis);
