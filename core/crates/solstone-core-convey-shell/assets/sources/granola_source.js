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

  function parseJsonSafe(res) {
    if (!res || typeof res.json !== 'function') return Promise.resolve(null);
    return res.json().catch(() => null);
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
      reported: false,
      replacing: false,
      guideOpen: null,
      busy: false,
      keyDraft: '',
      keyError: '',
      actionError: '',
      pollTimer: 0,
      activeModal: null,
    };

    function reportReady(kind) {
      if (state.reported || typeof ctx.ready !== 'function') return;
      state.reported = true;
      ctx.ready(kind);
    }

    function clearPoll() {
      if (state.pollTimer) {
        ctx.clearTimeout(state.pollTimer);
        state.pollTimer = 0;
      }
    }

    function closeModal() {
      if (state.activeModal) {
        state.activeModal.close(false);
        state.activeModal = null;
      }
    }

    function schedulePollIfNeeded() {
      clearPoll();
      if (ended() || !state.data) return;
      const mode = modeFor(state.data);
      const following = Boolean(state.data.syncing) || mode === 'setting_up';
      if (following && doc.visibilityState !== 'hidden') {
        const delay = state.data.syncing ? POLL_SYNCING_MS : POLL_SETUP_MS;
        state.pollTimer = ctx.setTimeout(() => {
          state.pollTimer = 0;
          fetchStatus(true);
        }, delay);
      }
    }

    async function apiRequest(url, method, bodyObj) {
      const init = { method: method || 'GET', credentials: 'same-origin' };
      if (!method || method === 'GET') init.cache = 'no-store';
      if (bodyObj !== undefined) {
        init.headers = { 'Content-Type': 'application/json' };
        init.body = JSON.stringify(bodyObj);
      }
      try {
        const res = await ctx.fetch(url, init);
        if (ended()) return null;
        const body = await parseJsonSafe(res);
        if (ended()) return null;
        return { ok: !!(res && res.ok), status: res ? res.status : 0, body };
      } catch (_) {
        if (ended()) return null;
        return { ok: false, status: 0, body: null };
      }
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

    async function fetchStatus(fromPoll) {
      const prevSyncing = Boolean(state.data && state.data.syncing);
      const res = await apiRequest(GRANOLA_API, 'GET');
      if (ended() || !res) return;
      if (!res.ok || !res.body || typeof res.body !== 'object' || typeof res.body.connected !== 'boolean') {
        if (!fromPoll) {
          state.loadFailed = true;
          paint();
          reportReady('error');
        } else {
          schedulePollIfNeeded();
        }
        return;
      }
      const nextKey = snapshotKey(res.body);
      const changed = nextKey !== state.lastKey || state.loadFailed;
      state.data = res.body;
      state.lastKey = nextKey;
      state.loadFailed = false;
      if (prevSyncing && !res.body.syncing) {
        frame.notifyBadgesRefresh();
      }
      if (!fromPoll || changed) {
        if (fromPoll && state.activeModal) {
          state.paintDeferred = true;
        } else {
          paint();
        }
      }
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
      const res = await apiRequest(GRANOLA_API, 'POST', { api_key: value });
      if (ended() || !res) return;
      state.busy = false;
      if (res.ok) {
        state.keyDraft = '';
        state.replacing = false;
        state.keyError = '';
        frame.notifyBadgesRefresh();
        await fetchStatus(false);
        restoreFocus(null, wasReplacing ? ['granola-replace', 'granola-check'] : ['granola-check', 'granola-replace']);
      } else {
        state.keyError = (res.body && res.body.error)
          || t('journal.window.settings.settings.feedback.couldn.t.save.the.key.try');
        paint(['granola-key']);
      }
    }

    async function checkNow() {
      if (state.busy || (state.data && state.data.syncing)) return;
      state.busy = 'check';
      state.actionError = '';
      paint();
      const res = await apiRequest(SYNC_API, 'POST');
      if (ended()) return;
      state.busy = false;
      if (!res || !res.ok) {
        state.actionError = (res && res.body && res.body.error)
          || t('journal.window.settings.granola.response.unavailable');
        paint();
        return;
      }
      await fetchStatus(false);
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
        onConfirm: async (close) => {
          state.busy = 'disconnect';
          state.actionError = '';
          const res = await apiRequest(GRANOLA_API, 'DELETE');
          if (ended() || !res) return;
          close(false);
          state.activeModal = null;
          state.busy = false;
          if (res.ok) {
            state.replacing = false;
            frame.notifyBadgesRefresh();
            await fetchStatus(false);
          } else {
            state.actionError = (res.body && res.body.error)
              || t('journal.window.settings.visible.text.couldn.t.disconnect.granola.try.again');
            paint();
          }
        },
      });
    }

    function paint(explicitFocusIds) {
      if (ended()) return;
      const held = explicitFocusIds ? null : captureFocus();
      closeModal();
      state.paintDeferred = false;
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
          state.loadFailed = false;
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

    if (ctx && typeof ctx.on === 'function') {
      ctx.on(doc, 'visibilitychange', () => {
        if (doc.visibilityState === 'visible') {
          fetchStatus(true);
        } else {
          clearPoll();
        }
      });
    }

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
