// SPDX-License-Identifier: AGPL-3.0-only
// Copyright (c) 2026 sol pbc

// First-class Garmin Connect source detail view (`/app/sources/garmin`) built
// on the shared selective-sync frame (`SolSelectiveSync`).
//
// Backed by the existing `/app/settings/api/garmin*` endpoints and
// `/app/settings/api/trash/recover`.

(function (global) {
  'use strict';

  const GARMIN_API = '/app/settings/api/garmin';
  const SYNC_API = '/app/settings/api/garmin/sync';
  const BODY_FACET_API = '/app/settings/api/garmin/body-facet';
  const RUNS_API = '/app/settings/api/garmin/runs';
  const TRASH_RECOVER_API = '/app/settings/api/trash/recover';
  const TRASH_HREF = '/app/settings/#trash';
  const GARMIN_TOKEN_URL = 'https://connect.garmin.com/app/settings/personalApiToken';
  const POLL_SYNCING_MS = 2000;
  const POLL_SETUP_MS = 30000;
  // How long the look right before a change may hold it up.
  const BEFORE_BOUNDS = { firstByteMs: 10000, stallMs: 10000 };
  // The reply of a change that wasn't sent after all.
  const UNSENT = {};
  // What a key is refused with before anything is changed.
  const KEY_REFUSALS = ['unavailable_on_mobile', 'invalid_key', 'invalid_expiry', 'key', 'access', 'busy'];
  const JSON_TYPE = { 'Content-Type': 'application/json' };

  function t(key, args) {
    return global.JournalI18n.render(key, args || []);
  }

  function cardinal(n) {
    return typeof global.JournalI18n.cardinalQuantity === 'function'
      ? global.JournalI18n.cardinalQuantity(n)
      : Number(n);
  }

  function modeFor(data) {
    if (!data.connected) {
      const hasKept = (Number(data.days_covered) || 0) > 0
        || (Number(data.workouts) || 0) > 0
        || (Array.isArray(data.runs) && data.runs.length > 0);
      return hasKept ? 'off' : 'ready_to_set_up';
    }
    if (data.attention || data.attention_code || data.key_expiring_soon === true) return 'needs_attention';
    if (!data.last_sync) return 'setting_up';
    return 'on';
  }

  function snapshotKey(data, facetOffer) {
    if (!data) return '';
    return JSON.stringify([
      data.available !== false,
      Boolean(data.connected),
      Boolean(data.syncing),
      data.key_expires_on || null,
      Boolean(data.key_expiring_soon),
      data.last_sync || null,
      data.last_added || null,
      data.attention || null,
      data.attention_code || null,
      Number(data.days_covered || 0),
      Number(data.workouts || 0),
      data.backfill || null,
      Array.isArray(data.runs) ? data.runs : [],
      facetOffer ? facetOffer.offer : null,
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
      runsOpen: false,
      busy: false,
      trashingRun: null,
      keyDraft: '',
      expiresDraft: '',
      keyError: '',
      actionError: '',
      facetOffer: null,
      facetLoadedForConnect: false,
      facetError: '',
      receipt: null, // { message, trashId, run, showTrashLink }
      pollMs: 0,
      stopPoll: null,
      statusSeq: 0,
      facetSeq: 0,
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

    function dayText(raw) {
      return frame.formatDayKey(raw, timeZone);
    }

    function instantDayText(iso) {
      if (typeof iso !== 'string' || !iso.trim()) return '';
      const instant = new Date(iso);
      if (!Number.isNaN(instant.getTime()) && global.JournalClock && typeof global.JournalClock.dayKey === 'function') {
        return frame.formatDayKey(global.JournalClock.dayKey(instant), timeZone);
      }
      return dayText(iso);
    }

    function runSpanText(run) {
      const days = Array.isArray(run && run.days) ? run.days : [];
      const first = days[0];
      const last = days[1];
      if (first) {
        const firstDay = dayText(first);
        if (!last || first === last) return firstDay;
        const lastDay = dayText(last);
        if (firstDay && lastDay) {
          return t('journal.window.settings.trash.body.span', [
            ['first_day', firstDay],
            ['last_day', lastDay],
          ]);
        }
      }
      return instantDayText(run && run.imported_at) || String((run && run.id) || '');
    }

    function dataSummary(data) {
      const days = Number(data.days_covered) || 0;
      const workouts = Number(data.workouts) || 0;
      if (days <= 0 && workouts <= 0) {
        return t('journal.window.settings.garmin.facts.data.none');
      }
      const daysText = days > 0
        ? t('journal.window.settings.garmin.facts.days', [['quantity', cardinal(days)], ['days', String(days)]])
        : '';
      const workoutsText = workouts > 0
        ? t('journal.window.settings.garmin.facts.workouts', [['quantity', cardinal(workouts)], ['workouts', String(workouts)]])
        : '';
      if (daysText && workoutsText) {
        return t('journal.window.settings.garmin.facts.days.and.workouts', [
          ['days_text', daysText],
          ['workouts_text', workoutsText],
        ]);
      }
      return daysText || workoutsText;
    }

    function facetTitle(name) {
      const facets = (state.facetOffer && Array.isArray(state.facetOffer.facets)) ? state.facetOffer.facets : [];
      const found = facets.find((f) => f && f.name === name);
      return found ? found.title : name;
    }

    function facetQuestionText(offerData) {
      const offerState = offerData && offerData.offer && offerData.offer.state;
      const copy = (offerData && offerData.copy) || {};
      const raw = String(copy[offerState] || '');
      if (offerState === 'ask_existing') {
        const title = facetTitle(offerData && offerData.offer && offerData.offer.facet);
        if (raw.includes('{facet}')) return raw.replaceAll('{facet}', title);
        return t('journal.window.import.body.facet.apple.ask.named', [['facet_name', String(title || '')]]);
      }
      return raw;
    }

    function schedulePollIfNeeded() {
      if (ended() || !state.data) return;
      let ms = 0;
      if (state.data.available !== false) {
        if (state.data.syncing) ms = POLL_SYNCING_MS;
        else if (modeFor(state.data) === 'setting_up') ms = POLL_SETUP_MS;
      }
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
      const read = await from.read(GARMIN_API, { fresh, ...options });
      if (!read || typeof read.connected !== 'boolean') throw new TypeError('unreadable status');
      if (asked !== state.statusSeq || ended()) return read;
      const wasSyncing = Boolean(state.data && state.data.syncing);
      state.data = read;
      state.loadFailed = false;
      if (!read.connected || read.available === false) {
        state.facetLoadedForConnect = false;
        state.facetOffer = null;
      }
      if (wasSyncing && !read.syncing) frame.notifyBadgesRefresh();
      confirmFrom(readStatus, read);
      return read;
    }

    async function readFacet() {
      state.facetSeq += 1;
      const asked = state.facetSeq;
      const read = await ctx.read(BODY_FACET_API, { fresh: true });
      if (asked !== state.facetSeq) return read;
      state.facetOffer = read && read.offer ? read : null;
      confirmFrom(readFacet, read);
      return read;
    }

    function confirmFrom(source, read) {
      unconfirmed.forEach((change, subject) => {
        if (change.read !== source || !change.shown || !change.shown(read)) return;
        unconfirmed.delete(subject);
        global.SolWrites.settled(ctx, subject);
        change.saved();
      });
    }

    // What is so right before a change goes, which can be newer than what is
    // drawn. It answers also when the page has gone, so the change can end.
    const readBefore = () => readStatus(true, global.SolWrites.page(),
      { scope: 'shell', bounds: BEFORE_BOUNDS, retry: false }).catch(() => null);

    // Sends one change. The journal can make it and then lose the reply or
    // answer with an error, so where a read can tell, it does. `shown` gets
    // what was so before the change if it is `compared` with that, or null when
    // no read said so, and with `anew` each press is a change of its own.
    async function make(change) {
      const { subject, read } = change;
      let shown = null;
      async function take(result, focusIds) {
        if (ended() || result.state === 'dropped') return;
        let saved = result.state === 'saved';
        // An answer that it is already so, or that only part was done.
        const doubt = saved ? change.partly && result.value && change.partly(result.value)
          : result.state === 'refused' && change.already && change.already(result.error);
        if (doubt) saved = await read(true).then(shown, () => false);
        if (result.state === 'unconfirmed') unconfirmed.set(subject, { ...change, shown });
        else if (result.state !== 'not_sent') unconfirmed.delete(subject);
        if (saved) {
          change.saved(result.value, result.error);
          if (read === readStatus && (!shown || !shown(state.data))) {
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
        // It has just been looked for.
        if (result.state === 'unconfirmed') schedulePollIfNeeded();
        else followUp();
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
          ...(shown ? { check: () => read(true), shown } : {}),
          late: (answer) => take(answer),
        });
      };
      let result = await settle();
      // The one before was made after all, and this press asks for one of its own.
      if (change.anew && result.earlier && !ended() && !state.data.syncing) result = await settle();
      if (result.value === UNSENT) result = { state: 'not_sent' };
      if (ended()) return;
      state.busy = false;
      state.trashingRun = null;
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

    function renderedFacetOffer(body) {
      const offer = body && body.offer;
      if (offer && typeof offer.state === 'string' && offer.state.startsWith('ask_')) {
        return offer;
      }
      return null;
    }

    async function loadFacetOffer() {
      const prevSig = JSON.stringify(renderedFacetOffer(state.facetOffer));
      try {
        await readFacet();
      } catch (error) {
        // Without an answer the next status read asks again.
        if (global.readOutcome(error) === 'transient') state.facetLoadedForConnect = false;
        return;
      }
      const nextSig = JSON.stringify(renderedFacetOffer(state.facetOffer));
      state.lastKey = snapshotKey(state.data, state.facetOffer);
      if (prevSig !== nextSig) repaint();
    }

    async function answerFacet(answer) {
      if (state.busy || !(state.facetOffer && state.facetOffer.offer)) return;
      const { offer, copy } = state.facetOffer;
      const answered = answer === 'yes' ? 'chosen' : 'declined';
      state.busy = answer === 'yes' ? 'facet-yes' : 'facet-no';
      state.facetError = '';
      paint();
      await send({
        subject: 'garmin facet',
        intent: JSON.stringify({ answer, offer }),
        kind: 'garmin-facet',
        url: BODY_FACET_API,
        request: { method: 'POST', headers: JSON_TYPE, body: JSON.stringify({ answer, offer }) },
        // Its other 409 can follow a change that was already made.
        refused: [400, 'body_facet_offer_changed'],
        already: (error) => error.reasonCode === 'body_facet_offer_changed',
        read: readFacet,
        shown: (read) => Boolean(read && read.offer && read.offer.state === answered)
          && (answer !== 'yes' || read.offer.facet === offer.facet),
        saved(value) {
          if (value) {
            state.facetSeq += 1;
            state.facetOffer = value.offer ? value : null;
          }
          state.facetError = '';
          state.actionError = '';
        },
        failure: (copy && copy.answer_failed) || t('journal.window.import.body.facet.shared.answer.failed'),
        say(text) {
          // Answered somewhere else, the question isn't there to say it at.
          if (renderedFacetOffer(state.facetOffer)) state.facetError = text;
          else state.actionError = text;
        },
        focus: { saved: ['garmin-check', 'garmin-replace'] },
      });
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
      if (snapshotKey(state.data, state.facetOffer) !== state.lastKey) repaint();
      followUp();
      reportReady('content');
    }

    // What a status calls for next.
    function followUp() {
      if (state.data.available !== false && state.data.connected
          && (!state.facetLoadedForConnect || unconfirmed.has('garmin facet'))) {
        state.facetLoadedForConnect = true;
        loadFacetOffer();
      }
      schedulePollIfNeeded();
    }

    async function connectKey() {
      if (state.busy) return;
      const value = state.keyDraft.trim();
      if (!value) {
        state.keyError = t('journal.window.settings.garmin.key.empty');
        paint(['garmin-key']);
        return;
      }
      const expiresOn = state.expiresDraft.trim();
      const payload = expiresOn ? { api_key: value, key_expires_on: expiresOn } : { api_key: value };
      const wasReplacing = state.replacing;
      // The status never says which key it holds: only that there is one now, or
      // the date that was given with it.
      const tells = (before) => !before.connected || Boolean(expiresOn && expiresOn !== before.key_expires_on);
      state.busy = 'connect';
      state.keyError = '';
      state.actionError = '';
      paint();
      await send({
        subject: 'garmin',
        intent: `connect ${JSON.stringify(payload)}`,
        kind: 'garmin-connect',
        url: GARMIN_API,
        request: { method: 'POST', headers: JSON_TYPE, body: JSON.stringify(payload) },
        // It is busy with a check, which can be the one that began once a first
        // copy of this change was saved.
        refused: (error, before) => {
          const code = error.payload && error.payload.code;
          return KEY_REFUSALS.includes(code) && (code !== 'busy' || Boolean(before && (tells(before) || before.syncing)));
        },
        already: (error) => error.payload.code === 'busy',
        read: readStatus,
        compared: true,
        shown: (read, before) => Boolean(before) && read.connected
          && (!before.connected || (tells(before) && read.key_expires_on === expiresOn)),
        becomes: {
          connected: true, key_expires_on: expiresOn || null, key_expiring_soon: false, attention: null, attention_code: null,
        },
        saved() {
          // Another key typed meanwhile stays.
          state.replacing = state.keyDraft.trim() !== value;
          if (!state.replacing) {
            state.keyDraft = '';
            state.expiresDraft = '';
          }
          state.facetLoadedForConnect = false;
          state.keyError = '';
          frame.notifyBadgesRefresh();
        },
        failure: t('journal.window.settings.garmin.key.save.failed'),
        say(text) {
          state.keyError = text;
          // One from somewhere else doesn't close the form this one is typed in.
          state.replacing = state.replacing || state.data.connected;
        },
        focus: {
          saved: wasReplacing ? ['garmin-replace', 'garmin-check'] : ['garmin-check', 'garmin-replace'],
          failed: ['garmin-key'],
        },
      });
    }

    async function checkNow() {
      if (state.busy || (state.data && state.data.syncing)) return;
      state.busy = 'check';
      state.actionError = '';
      paint();
      await send({
        subject: 'garmin check',
        intent: 'check',
        kind: 'garmin-check',
        url: SYNC_API,
        request: { method: 'POST' },
        // Every error it answers with comes before the check starts.
        refused: (error) => Boolean(error.payload && error.payload.code),
        already: (error) => error.payload.code === 'busy',
        read: readStatus,
        compared: true,
        anew: true,
        shown: (read, before) => Boolean(read.syncing) || Boolean(before && read.last_sync !== before.last_sync),
        becomes: { syncing: true },
        saved() { state.actionError = ''; },
        failure: t('journal.window.settings.garmin.response.unavailable'),
        say(text) { state.actionError = text; },
      });
    }

    // A dialog on the page isn't drawn over; closing it draws what it held back.
    function repaint(focusIds) {
      if (state.activeModal) state.paintDeferred = true;
      else paint(focusIds);
    }

    function askDisconnect() {
      if (state.busy) return;
      closeModal();
      state.activeModal = frame.openConfirmModal(doc, ctx, root, {
        id: 'disconnect-garmin',
        title: t('journal.window.sources.garmin.disconnect.modal.title'),
        body: t('journal.window.sources.garmin.disconnect.modal.body'),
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
            subject: 'garmin',
            intent: 'disconnect',
            kind: 'garmin-disconnect',
            url: GARMIN_API,
            request: { method: 'DELETE' },
            // The key goes first, so an error can still follow it.
            refused: [],
            read: readStatus,
            shown: (read) => !read.connected,
            becomes: { connected: false, syncing: false, attention: null, attention_code: null },
            saved() {
              state.replacing = false;
              state.facetOffer = null;
              state.facetLoadedForConnect = false;
              state.actionError = '';
              frame.notifyBadgesRefresh();
            },
            failure: t('journal.window.settings.garmin.disconnect.failed'),
            say(text) { state.actionError = text; },
          });
        },
      });
    }

    function buildRunTrashBodyNodes(run, preview) {
      const nodes = [];
      const metaParts = [t('journal.window.sources.syncs.provider.garmin'), runSpanText(run)];
      const syncedDay = instantDayText(run.imported_at);
      if (syncedDay) {
        metaParts.push(t('journal.window.settings.garmin.runs.synced.on', [['day', syncedDay]]));
      }
      const metaP = frame.el(doc, 'p', null);
      metaP.appendChild(frame.text(doc, 'strong', null, metaParts.filter(Boolean).join(' \u00b7 ')));
      nodes.push(metaP);

      nodes.push(frame.text(doc, 'p', null, t('journal.window.settings.garmin.runs.modal.scope')));

      const shared = Number(preview && preview.shared_days) || 0;
      if (shared > 0) {
        nodes.push(frame.text(doc, 'p', null, t('journal.window.settings.garmin.runs.modal.shared', [
          ['quantity', cardinal(shared)],
          ['count', String(shared)],
        ])));
      }
      nodes.push(frame.text(doc, 'p', null, t('journal.window.settings.garmin.runs.modal.recovery')));
      return nodes;
    }

    async function askTrashRun(run) {
      if (state.busy || (state.data && state.data.syncing) || !run || !run.id) return;
      state.busy = 'preview-run';
      state.trashingRun = run.id;
      state.actionError = '';
      paint();
      let preview = null;
      let reason = '';
      try {
        preview = await ctx.read(RUNS_API + '/' + encodeURIComponent(run.id) + '/delete', { fresh: true });
      } catch (error) {
        reason = error.payload && error.payload.error;
      }
      if (ended()) return;
      state.busy = false;
      state.trashingRun = null;
      if (!preview) {
        state.receipt = {
          message: reason || t('journal.window.sources.garmin.runs.preview.failed'),
          trashId: null,
          showTrashLink: false,
        };
        paint();
        return;
      }
      paint();
      closeModal();
      state.activeModal = frame.openConfirmModal(doc, ctx, root, {
        id: 'trash-garmin-run',
        title: t('journal.window.settings.garmin.runs.modal.title'),
        bodyNodes: buildRunTrashBodyNodes(run, preview),
        cancelLabel: t('journal.window.settings.button.label.cancel'),
        confirmLabel: t('journal.window.settings.garmin.runs.move.to.trash'),
        danger: true,
        onCancel: () => {
          state.activeModal = null;
          if (state.paintDeferred) {
            state.paintDeferred = false;
            paint();
          }
        },
        onConfirm: () => {
          state.busy = 'trash-run';
          state.trashingRun = run.id;
          return send({
            subject: `garmin run ${run.id}`,
            intent: 'trash',
            kind: 'garmin-trash',
            url: RUNS_API + '/' + encodeURIComponent(run.id),
            request: { method: 'DELETE', headers: JSON_TYPE, body: JSON.stringify({ erase: false, backups: false }) },
            // Its other 409s can follow part of the move.
            refused: (error) => [400, 404].includes(error.status) || Boolean(error.payload && error.payload.code === 'importing'),
            already: (error) => error.status !== 400,
            read: readStatus,
            shown: (read) => Array.isArray(read.runs) && !read.runs.some((one) => one.id === run.id),
            becomes: { runs: (state.data.runs || []).filter((one) => one.id !== run.id) },
            saved(value, error) {
              // It was gone before this, to the trash or for good.
              if (error && error.status === 404 && error.payload.error) {
                this.say(error.payload.error);
                return;
              }
              const trash = (value && value.trash) || {};
              const eraseAt = new Date(trash.erase_at || NaN);
              state.receipt = {
                message: !Number.isNaN(eraseAt.getTime()) && global.JournalClock
                  ? t('journal.window.settings.garmin.runs.receipt.moved.erases.when', global.JournalFormat.eraseArgs(global.JournalClock.dayKey(eraseAt)))
                  : t('journal.window.settings.garmin.runs.receipt.moved'),
                trashId: trash.id || null,
                run,
                showTrashLink: true,
              };
            },
            failure: t('journal.window.settings.garmin.runs.receipt.failed'),
            say(message) { state.receipt = { message, trashId: null, showTrashLink: false }; },
          });
        },
      });
    }

    async function recoverRun(trashId) {
      if (state.busy || !trashId) return;
      const { run } = state.receipt;
      state.busy = 'recover-run';
      paint();
      await send({
        subject: `garmin run ${run.id}`,
        intent: `recover ${trashId}`,
        kind: 'garmin-recover',
        url: TRASH_RECOVER_API,
        request: { method: 'POST', headers: JSON_TYPE, body: JSON.stringify({ ids: [trashId] }) },
        refused: [400],
        // It answers with what came back and what didn't.
        partly: (value) => !(Array.isArray(value.done) && value.done.includes(trashId)),
        read: readStatus,
        shown: (read) => Array.isArray(read.runs) && read.runs.some((one) => one.id === run.id),
        becomes: { runs: [run, ...(state.data.runs || [])] },
        saved() {
          state.receipt = {
            message: t('journal.window.settings.garmin.runs.receipt.recovered'),
            trashId: null,
            showTrashLink: false,
          };
        },
        failure: t('journal.window.settings.garmin.runs.receipt.recover.failed'),
        say(message) { state.receipt = { message, trashId, run, showTrashLink: true }; },
      });
    }

    function paint(explicitFocusIds) {
      if (ended()) return;
      const held = explicitFocusIds ? null : captureFocus();
      closeModal();
      state.paintDeferred = false;
      state.lastKey = snapshotKey(state.data, state.facetOffer);
      root.textContent = '';

      const title = t('journal.window.sources.syncs.provider.garmin');
      if (state.loadFailed) {
        const shell = frame.renderDetailShell(doc, {
          title,
          state: 'unavailable',
        });
        shell.body.appendChild(frame.renderNotice(doc, {
          tone: 'err',
          text: t('journal.window.sources.garmin.load.failed'),
        }));
        const actions = frame.el(doc, 'div', 'ss-act-row');
        const retryBtn = frame.text(doc, 'button', 'ss-btn', t('journal.window.sources.selective.action.try.again'), {
          type: 'button',
          'data-garmin-action': 'retry-load',
          'data-focus-id': 'garmin-retry',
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

      if (data.available === false) {
        const shell = frame.renderDetailShell(doc, {
          title,
          state: 'unavailable',
        });
        shell.body.appendChild(frame.renderNotice(doc, {
          text: t('journal.window.settings.garmin.response.mobileunavailable'),
        }));
        root.appendChild(shell.card);
        restoreFocus(held, explicitFocusIds);
        return;
      }

      const mode = modeFor(data);
      const daysCovered = Number(data.days_covered) || 0;
      const keyFault = mode === 'needs_attention' && data.attention_code === 'key';
      const expiringAttention = mode === 'needs_attention' && data.attention_code === 'key_expiring';
      const showAttentionBox = mode === 'needs_attention' && !expiringAttention && Boolean(data.attention || data.attention_code);
      const showExpiring = expiringAttention || (data.connected && !showAttentionBox && data.key_expiring_soon === true);
      const showKeyForm = !data.connected || state.replacing || keyFault;
      const replacingKey = data.connected && showKeyForm;

      const shell = frame.renderDetailShell(doc, {
        title,
        state: mode,
        lede: t('journal.window.settings.garmin.description'),
      });
      const body = shell.body;

      // Setup or backfill progress
      const backfillingOn = mode === 'on' && data.backfill && data.backfill.complete === false;
      if (mode === 'setting_up') {
        const progressText = data.syncing
          ? (daysCovered > 0
            ? t('journal.window.settings.garmin.progress.days', [['quantity', cardinal(daysCovered)], ['days', String(daysCovered)]])
            : t('journal.window.settings.garmin.progress.starting'))
          : t('journal.window.settings.garmin.progress.queued');
        body.appendChild(frame.renderNotice(doc, { text: progressText }));
      } else if (backfillingOn) {
        const reached = dayText(data.backfill.reached_day);
        const progressText = reached
          ? t('journal.window.settings.garmin.progress.reached', [['day', reached]])
          : t('journal.window.settings.garmin.progress.earlier');
        body.appendChild(frame.renderNotice(doc, { text: progressText }));
      }

      // Fault attention box (non-expiring faults)
      if (showAttentionBox) {
        const kids = [];
        if (data.attention) kids.push(frame.text(doc, 'p', 'ss-notice-line', data.attention));
        if (keyFault) {
          kids.push(frame.text(doc, 'p', 'ss-notice-line', t('journal.window.settings.garmin.attention.key.hint')));
        }
        kids.push(frame.text(
          doc,
          'p',
          'ss-notice-line',
          daysCovered > 0
            ? t('journal.window.settings.garmin.attention.kept.days', [['quantity', cardinal(daysCovered)], ['days', String(daysCovered)]])
            : t('journal.window.settings.garmin.attention.kept.none'),
        ));
        body.appendChild(frame.renderNotice(doc, { tone: 'warn', children: kids }));
      }

      // Calm pre-expiry warning banner
      if (showExpiring) {
        const expDate = dayText(data.key_expires_on);
        const extLink = frame.text(doc, 'a', 'ss-inline-link', 'Garmin Connect', {
          href: GARMIN_TOKEN_URL,
          target: '_blank',
          rel: 'noopener noreferrer',
        });
        const expP = frame.el(doc, 'p', 'ss-notice-line');
        if (global.JournalI18n && typeof global.JournalI18n.renderMarkup === 'function') {
          const nodes = expDate
            ? global.JournalI18n.renderMarkup('journal.window.settings.garmin.expiring.on', [['date', expDate]], { fixed: { link: extLink } })
            : global.JournalI18n.renderMarkup('journal.window.settings.garmin.expiring.soon', [], { fixed: { link: extLink } });
          nodes.forEach((n) => expP.appendChild(typeof n === 'string' ? doc.createTextNode(n) : n));
        } else {
          expP.textContent = expDate
            ? t('journal.window.settings.garmin.expiring.on', [['date', expDate]])
            : t('journal.window.settings.garmin.expiring.soon');
        }
        body.appendChild(frame.renderNotice(doc, { tone: 'warn', children: [expP] }));
      }

      // Disconnected kept note
      if (mode === 'off') {
        const offText = daysCovered > 0
          ? t('journal.window.settings.garmin.disconnected.days', [['quantity', cardinal(daysCovered)], ['days', String(daysCovered)]])
          : t('journal.window.settings.garmin.disconnect.note');
        body.appendChild(frame.renderNotice(doc, { text: offText }));
      }

      // Facts list
      if (mode === 'on' || mode === 'needs_attention') {
        const rows = [];
        rows.push({ label: t('journal.window.settings.garmin.facts.data.label'), value: dataSummary(data) });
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
        const expiresLabel = dayText(data.key_expires_on);
        if (expiresLabel) {
          rows.push({ label: t('journal.window.settings.garmin.facts.expires.label'), value: expiresLabel });
        }
        body.appendChild(frame.renderFactsList(doc, rows));
      }

      // First-connect body facet offer
      const facetOffer = data.connected
        && state.facetOffer
        && String((state.facetOffer.offer && state.facetOffer.offer.state) || '').startsWith('ask_')
        ? state.facetOffer
        : null;
      if (facetOffer) {
        const facetBox = frame.el(doc, 'div', 'ss-disc-card', { 'data-garmin-facet-offer': 'true' });
        if (facetOffer.copy && facetOffer.copy.heading) {
          facetBox.appendChild(frame.text(doc, 'h2', null, String(facetOffer.copy.heading)));
        }
        facetBox.appendChild(frame.text(doc, 'p', null, facetQuestionText(facetOffer)));
        facetBox.appendChild(frame.text(doc, 'p', 'ss-note', t('journal.window.settings.garmin.facet.one.time.note')));
        const facetName = facetTitle(facetOffer.offer && facetOffer.offer.facet)
          || ((facetOffer.offer && facetOffer.offer.state) === 'ask_make_body' ? 'body' : '');
        const yesLabel = facetName
          ? t('journal.window.settings.garmin.facet.use.named', [['facet', facetName]])
          : String((facetOffer.copy && facetOffer.copy.yes) || '');
        const facetActions = frame.el(doc, 'div', 'ss-act-row');
        const yesBtn = frame.text(doc, 'button', 'ss-btn pri', yesLabel, {
          type: 'button',
          'data-garmin-action': 'facet-yes',
          'data-focus-id': 'garmin-facet-yes',
        });
        if (state.busy === 'facet-yes') {
          yesBtn.setAttribute('aria-busy', 'true');
          yesBtn.setAttribute('aria-disabled', 'true');
        } else if (state.busy) {
          yesBtn.setAttribute('aria-disabled', 'true');
        }
        yesBtn.addEventListener('click', () => answerFacet('yes'));
        facetActions.appendChild(yesBtn);

        const noBtn = frame.text(doc, 'button', 'ss-btn', t('journal.window.settings.garmin.facet.use.none'), {
          type: 'button',
          'data-garmin-action': 'facet-no',
          'data-focus-id': 'garmin-facet-no',
        });
        if (state.busy === 'facet-no') {
          noBtn.setAttribute('aria-busy', 'true');
          noBtn.setAttribute('aria-disabled', 'true');
        } else if (state.busy) {
          noBtn.setAttribute('aria-disabled', 'true');
        }
        noBtn.addEventListener('click', () => answerFacet('no'));
        facetActions.appendChild(noBtn);
        facetBox.appendChild(facetActions);
        if (state.facetError) {
          facetBox.appendChild(frame.text(doc, 'p', 'ss-field-err', state.facetError, { role: 'alert' }));
        }
        body.appendChild(facetBox);
      }

      // API Key + optional expiry date form
      if (showKeyForm) {
        const formBox = frame.el(doc, 'div', 'ss-form-panel', { 'data-garmin-key-form': 'true' });

        const guide = frame.el(doc, 'details', 'ss-fold');
        const guideShouldOpen = state.guideOpen === null ? mode === 'ready_to_set_up' : state.guideOpen;
        if (guideShouldOpen) guide.setAttribute('open', '');
        guide.open = guideShouldOpen;
        guide.appendChild(frame.text(doc, 'summary', null, t('journal.window.settings.disclosure.label.how.to.get.your.key')));
        guide.addEventListener('toggle', () => {
          state.guideOpen = Boolean(guide.open);
        });
        const guideBody = frame.el(doc, 'div', 'ss-fold-body ss-guide-body');
        guideBody.appendChild(frame.text(doc, 'p', null, t('journal.window.settings.garmin.guide.intro')));
        const ol = frame.el(doc, 'ol', 'ss-guide-steps');
        const guideLink = frame.text(doc, 'a', 'ss-inline-link', t('journal.window.settings.garmin.guide.link.label'), {
          href: GARMIN_TOKEN_URL,
          target: '_blank',
          rel: 'noopener noreferrer',
        });
        ol.appendChild(renderGuideStep(doc, 'journal.window.settings.garmin.guide.step.open', { link: guideLink }));
        ol.appendChild(frame.text(doc, 'li', null, t('journal.window.settings.garmin.guide.step.create')));
        ol.appendChild(renderGuideStep(doc, 'journal.window.settings.garmin.guide.step.paste', {
          key_prefix: frame.text(doc, 'code', null, 'GCDC_'),
        }));
        guideBody.appendChild(ol);
        guideBody.appendChild(frame.text(doc, 'p', null, t('journal.window.settings.garmin.guide.scope.note')));
        guide.appendChild(guideBody);
        formBox.appendChild(guide);

        const keyField = frame.el(doc, 'div', 'ss-field');
        keyField.appendChild(frame.text(
          doc,
          'label',
          null,
          replacingKey
            ? t('journal.window.settings.settings.feedback.new.personal.api.key')
            : t('journal.window.settings.settings.feedback.personal.api.key'),
          { for: 'garminKeyInput' },
        ));
        const keyInput = frame.el(doc, 'input', 'ss-input', {
          id: 'garminKeyInput',
          type: 'password',
          autocomplete: 'off',
          spellcheck: 'false',
          placeholder: 'GCDC_\u2026',
          'aria-describedby': 'garminKeyNote garminKeyError',
          'data-1p-ignore': '',
          'data-lpignore': 'true',
          'data-bwignore': 'true',
          'data-focus-id': 'garmin-key',
        });
        keyInput.value = state.keyDraft;
        keyInput.addEventListener('input', () => {
          state.keyDraft = keyInput.value;
          if (state.keyError) {
            state.keyError = '';
            const e = root.querySelector('#garminKeyError');
            if (e) { e.textContent = ''; e.hidden = true; }
          }
        });
        keyInput.addEventListener('keydown', (event) => {
          if (event.key === 'Enter') {
            event.preventDefault();
            connectKey();
          }
        });
        keyField.appendChild(keyInput);
        keyField.appendChild(frame.text(doc, 'p', 'ss-field-help', t('journal.window.settings.garmin.key.note'), { id: 'garminKeyNote' }));
        const keyErr = frame.text(doc, 'p', 'ss-field-err', state.keyError || '', { id: 'garminKeyError', role: 'alert' });
        if (!state.keyError) keyErr.hidden = true;
        keyField.appendChild(keyErr);
        formBox.appendChild(keyField);

        const expField = frame.el(doc, 'div', 'ss-field');
        const expLabel = frame.el(doc, 'label', null, { for: 'garminExpiresInput' });
        expLabel.appendChild(frame.text(doc, 'span', null, t('journal.window.settings.garmin.expires.label') + ' '));
        expLabel.appendChild(frame.text(doc, 'span', 'ss-optional', t('journal.window.settings.visible.text.optional')));
        expField.appendChild(expLabel);
        const expInput = frame.el(doc, 'input', 'ss-input ss-input-date', {
          id: 'garminExpiresInput',
          type: 'date',
          'aria-describedby': 'garminExpiresNote',
          'data-focus-id': 'garmin-expires',
        });
        expInput.value = state.expiresDraft;
        expInput.addEventListener('input', () => { state.expiresDraft = expInput.value; });
        expInput.addEventListener('keydown', (event) => {
          if (event.key === 'Enter') {
            event.preventDefault();
            connectKey();
          }
        });
        expField.appendChild(expInput);
        expField.appendChild(frame.text(doc, 'p', 'ss-field-help', t('journal.window.sources.garmin.expires.note'), { id: 'garminExpiresNote' }));
        formBox.appendChild(expField);

        const actRow = frame.el(doc, 'div', 'ss-act-row');
        const connectLabel = state.busy === 'connect'
          ? t('journal.window.settings.settings.feedback.checking.the.key')
          : (replacingKey
            ? t('journal.window.settings.settings.feedback.use.this.key')
            : t('journal.window.settings.settings.feedback.connect'));
        const connectBtn = frame.text(doc, 'button', 'ss-btn pri', connectLabel, {
          type: 'button',
          'data-garmin-action': 'connect',
          'data-focus-id': 'garmin-connect',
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
            'data-garmin-action': 'cancel-replace',
            'data-focus-id': 'garmin-cancel-key',
          });
          if (state.busy) cancelBtn.setAttribute('aria-disabled', 'true');
          cancelBtn.addEventListener('click', () => {
            if (state.busy) return;
            state.replacing = false;
            state.keyDraft = '';
            state.expiresDraft = '';
            state.keyError = '';
            paint(['garmin-replace']);
          });
          actRow.appendChild(cancelBtn);
        }
        formBox.appendChild(actRow);

        if (replacingKey) {
          formBox.appendChild(frame.text(doc, 'p', 'ss-note', t('journal.window.settings.garmin.replace.note')));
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
              'data-garmin-action': 'check',
              'data-focus-id': 'garmin-check',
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
          const replaceBtn = frame.text(
            doc,
            'button',
            showExpiring ? 'ss-btn pri' : 'ss-btn',
            t('journal.window.settings.button.label.use.a.new.key'),
            {
              type: 'button',
              'data-garmin-action': 'replace',
              'data-focus-id': 'garmin-replace',
            },
          );
          if (state.busy) replaceBtn.setAttribute('aria-disabled', 'true');
          replaceBtn.addEventListener('click', () => {
            if (state.busy) return;
            state.replacing = true;
            state.keyError = '';
            paint(['garmin-key']);
          });
          actions.appendChild(replaceBtn);
        }

        const discBtn = frame.text(doc, 'button', 'ss-btn', t('journal.window.settings.button.label.disconnect'), {
          type: 'button',
          'data-garmin-action': 'disconnect',
          'data-focus-id': 'garmin-disconnect',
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

        body.appendChild(frame.text(doc, 'p', 'ss-note', t('journal.window.settings.garmin.disconnect.note')));
      }

      // Recent sync runs with per-run recoverable Trash
      const runs = Array.isArray(data.runs) ? data.runs : [];
      if (runs.length > 0) {
        const runsFold = frame.el(doc, 'details', 'ss-fold ss-runs-fold', { 'data-garmin-runs': 'true' });
        if (state.runsOpen) runsFold.setAttribute('open', '');
        runsFold.open = state.runsOpen;
        runsFold.appendChild(frame.text(doc, 'summary', null, t('journal.window.settings.garmin.runs.summary', [
          ['quantity', cardinal(runs.length)],
          ['count', String(runs.length)],
        ])));
        runsFold.addEventListener('toggle', () => {
          state.runsOpen = Boolean(runsFold.open);
        });
        const runsBody = frame.el(doc, 'div', 'ss-fold-body');
        runsBody.appendChild(frame.text(doc, 'p', 'ss-fold-note', t('journal.window.settings.garmin.runs.note')));
        const runList = frame.el(doc, 'ul', 'ss-run-list');
        const moveLabel = t('journal.window.settings.garmin.runs.move.to.trash');
        runs.forEach((run) => {
          const li = frame.el(doc, 'li', 'ss-run-row', { 'data-garmin-run': String(run.id) });
          const info = frame.el(doc, 'div', 'ss-run-info');
          info.appendChild(frame.text(doc, 'span', 'ss-run-span', runSpanText(run)));
          const metaParts = [];
          const syncedDay = instantDayText(run.imported_at);
          if (syncedDay) metaParts.push(t('journal.window.settings.garmin.runs.synced.on', [['day', syncedDay]]));
          const rowsCount = Number(run.rows) || 0;
          if (rowsCount > 0) {
            metaParts.push(t('journal.window.settings.garmin.runs.rows', [
              ['quantity', cardinal(rowsCount)],
              ['count', String(rowsCount)],
            ]));
          }
          if (metaParts.length > 0) {
            info.appendChild(frame.text(doc, 'span', 'ss-run-meta', metaParts.join(' \u00b7 ')));
          }
          li.appendChild(info);
          const trashBtn = frame.text(doc, 'button', 'ss-btn', moveLabel, {
            type: 'button',
            'data-garmin-trash-run': String(run.id),
            'data-focus-id': 'garmin-trash-' + String(run.id),
          });
          if ((state.busy === 'trash-run' || state.busy === 'preview-run') && state.trashingRun === run.id) {
            trashBtn.setAttribute('aria-busy', 'true');
            trashBtn.setAttribute('aria-disabled', 'true');
          } else if (state.busy || data.syncing) {
            trashBtn.setAttribute('aria-disabled', 'true');
          }
          trashBtn.addEventListener('click', () => askTrashRun(run));
          li.appendChild(trashBtn);
          runList.appendChild(li);
        });
        runsBody.appendChild(runList);
        runsFold.appendChild(runsBody);
        body.appendChild(runsFold);
      }

      // Inline recovery receipt
      if (state.receipt && state.receipt.message) {
        const receiptBox = frame.el(doc, 'div', 'ss-receipt', {
          role: 'status',
          'aria-live': 'polite',
          'data-garmin-receipt': 'true',
        });
        receiptBox.appendChild(frame.text(doc, 'span', null, state.receipt.message));
        const receiptActions = frame.el(doc, 'span', 'ss-receipt-actions');
        if (state.receipt.trashId) {
          const recId = state.receipt.trashId;
          const recBtn = frame.text(doc, 'button', 'ss-btn', t('journal.window.settings.consent.trash.copy.recover.recover'), {
            type: 'button',
            'data-garmin-action': 'recover-run',
            'data-focus-id': 'garmin-recover-run',
          });
          if (state.busy === 'recover-run') {
            recBtn.setAttribute('aria-busy', 'true');
            recBtn.setAttribute('aria-disabled', 'true');
          }
          recBtn.addEventListener('click', () => recoverRun(recId));
          receiptActions.appendChild(recBtn);
        }
        if (state.receipt.showTrashLink) {
          receiptActions.appendChild(frame.link(
            doc,
            'ss-inline-link',
            t('journal.window.settings.garmin.runs.open.trash'),
            TRASH_HREF,
          ));
        }
        if (receiptActions.childNodes.length > 0) {
          receiptBox.appendChild(receiptActions);
        }
        body.appendChild(receiptBox);
      }

      if (state.actionError) {
        body.appendChild(frame.renderNotice(doc, { tone: 'err', text: state.actionError }));
      }

      root.appendChild(shell.card);
      restoreFocus(held, explicitFocusIds);
    }

    // While it polls, the poll reads on return.
    ctx.onReturn(() => {
      if (!state.facetOffer) state.facetLoadedForConnect = false;
      return state.pollMs ? undefined : readAgain(true);
    });

    fetchStatus(false).catch((error) => {
      if (!ended()) global.logError?.(error, { context: 'sources-garmin' });
    });

    return {
      dispose() {
        clearPoll();
        closeModal();
      },
    };
  }

  if (global.SolSelectiveSync && typeof global.SolSelectiveSync.registerDetail === 'function') {
    global.SolSelectiveSync.registerDetail('garmin', { mount });
  }
  if (typeof module !== 'undefined' && module.exports) {
    module.exports = { mount };
  }
})(typeof window !== 'undefined' ? window : globalThis);
