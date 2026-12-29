// SPDX-License-Identifier: AGPL-3.0-only
// Copyright (c) 2026 sol pbc

// First-class Plaud source detail view (`/app/sources/plaud`) built on the
// shared selective-sync frame (`SolSelectiveSync`).
//
// Backed by the existing `/app/settings/api/plaud*`, `/app/settings/api/sync`,
// and `/app/import/api/keep-originals` endpoints.

(function (global) {
  'use strict';

  const PLAUD_API = '/app/settings/api/plaud';
  const SIGN_IN_API = '/app/settings/api/plaud/sign-in';
  const SYNC_NOW_API = '/app/settings/api/plaud/sync';
  const SYNC_PREFS_API = '/app/settings/api/sync';
  const KEEP_ORIGINALS_API = '/app/import/api/keep-originals';
  const POLL_SYNCING_MS = 2000;
  // How long the look right before a change may hold it up.
  const BEFORE_BOUNDS = { firstByteMs: 10000, stallMs: 10000 };
  const POLL_ATTEMPT_MS = 1500;
  const MAX_POLL_ERRORS = 12;
  // The journal exchanges the address with Plaud, then waits its turn to save.
  const FINISH_LIMIT_MS = 120000;
  const JSON_TYPE = { 'Content-Type': 'application/json' };
  // Another device's attempt, or a caller with none: nothing is touched.
  const NOT_YOURS = ['attempt_owner_mismatch', 'owner_required'];

  const BROKER_PREFERENCES = [
    { mode: 'loopback', host: '127.0.0.1', path: '/auth/callback', port: 0 },
    { mode: 'custom_scheme', uri: 'solstone://oauth/callback' },
  ];

  function t(key, args) {
    return global.JournalI18n.render(key, args || []);
  }

  function cardinal(n) {
    return typeof global.JournalI18n.cardinalQuantity === 'function'
      ? global.JournalI18n.cardinalQuantity(n)
      : Number(n);
  }

  const codeOf = (error) => (error.payload && error.payload.code) || '';

  function modeFor(data, signingIn) {
    if (signingIn) return 'setting_up';
    if (data.attention || data.attention_code) return 'needs_attention';
    if (!data.connected) return Number(data.recordings || 0) > 0 ? 'off' : 'ready_to_set_up';
    return data.enabled ? 'on' : 'paused';
  }

  function snapshotKey(state) {
    const data = state.data;
    if (!data) return '';
    return JSON.stringify([
      Boolean(data.connected),
      Boolean(data.enabled),
      Boolean(data.syncing),
      data.account_label || null,
      Number(data.recordings || 0),
      data.last_sync || null,
      data.last_added || null,
      data.attention || null,
      data.attention_code || null,
      state.syncLoaded,
      state.syncEnabled,
      state.syncFailed,
      state.keepOriginalsLoaded,
      state.keepOriginals,
      state.originalsFailed,
    ]);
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
      syncLoaded: false,
      syncEnabled: false,
      syncFailed: false,
      keepOriginalsLoaded: false,
      keepOriginals: false,
      originalsFailed: false,
      busy: false,
      // What a switch is being set to, while it is.
      savingSync: null,
      savingOriginals: null,
      syncFeedback: '',
      syncFeedbackErr: false,
      originalsFeedback: '',
      originalsFeedbackErr: false,
      signingIn: false,
      signInController: null,
      signInCancellation: null,
      pending: null,
      // The address of a sign-in works once: it is kept nowhere but here, and
      // only while its attempt is open. One the app handed over, which the owner
      // never typed, goes with a lock. If it is unsent it is held instead: not
      // drawn, and sent at the next press.
      pasteDraft: '',
      pasteHanded: false,
      pasteUnsent: false,
      pasteHeld: false,
      pasteError: '',
      signInError: '',
      actionError: '',
      stopPoll: null,
      statusSeq: 0,
      syncSeq: 0,
      originalsSeq: 0,
      activeModal: null,
    };
    // Changes nothing has confirmed yet, by subject. A later read can.
    const unconfirmed = new Map();
    // Changes on their way, and what a return that came meanwhile has still to
    // read: that waits until they have ended, unless the page has read it again
    // by itself since.
    let changing = 0;
    const owed = new Set();

    function reportReady(kind) {
      // Content after a first load that failed: the view hasn't failed any more.
      if (state.reported === 'content' || state.reported === kind || typeof ctx.ready !== 'function') return;
      state.reported = kind;
      ctx.ready(kind);
    }

    function clearPoll() {
      if (state.stopPoll) state.stopPoll();
      state.stopPoll = null;
    }

    function closeModal() {
      if (state.activeModal) {
        state.activeModal.close(false);
        state.activeModal = null;
      }
    }

    function schedulePollIfNeeded() {
      if (ended() || !state.data || state.signingIn || !state.data.syncing) clearPoll();
      else if (!state.stopPoll) state.stopPoll = ctx.visibleInterval(() => readAgain([readStatus]), POLL_SYNCING_MS);
    }

    // Reads the status and keeps it, unless a newer read has been asked for.
    async function readStatus(fresh, from = ctx, options = {}) {
      owed.delete(readStatus);
      state.statusSeq += 1;
      const asked = state.statusSeq;
      const read = await from.read(PLAUD_API, { fresh, ...options });
      if (!read || typeof read.connected !== 'boolean') throw new TypeError('unreadable status');
      if (asked !== state.statusSeq || ended()) return read;
      const prev = state.data;
      state.data = read;
      state.loadFailed = false;
      if (read.connected && state.syncLoaded) state.syncEnabled = Boolean(read.enabled);
      if (prev && !prev.connected && read.connected) state.signInError = '';
      if (prev && ((prev.syncing && !read.syncing) || prev.connected !== read.connected
          || (prev.attention_code || '') !== (read.attention_code || ''))) {
        frame.notifyBadgesRefresh();
      }
      confirmFrom(readStatus, read);
      return read;
    }

    // A setting that was read stays as it is when a later read gets no answer.
    async function readSync() {
      owed.delete(readSync);
      state.syncSeq += 1;
      const asked = state.syncSeq;
      try {
        const read = await ctx.read(SYNC_PREFS_API, { fresh: true });
        if (asked !== state.syncSeq) return read;
        const plaud = read.plaud || {};
        state.syncLoaded = true;
        state.syncFailed = false;
        state.syncEnabled = plaud.available ? Boolean(plaud.enabled) : false;
        confirmFrom(readSync, read);
        return read;
      } catch (error) {
        if (!state.syncLoaded || global.readOutcome(error) !== 'transient') state.syncFailed = true;
        throw error;
      }
    }

    async function readOriginals() {
      owed.delete(readOriginals);
      state.originalsSeq += 1;
      const asked = state.originalsSeq;
      try {
        const read = await ctx.read(KEEP_ORIGINALS_API, { fresh: true });
        if (asked !== state.originalsSeq) return read;
        state.keepOriginalsLoaded = true;
        state.originalsFailed = false;
        state.keepOriginals = read.keep_originals?.plaud === true;
        confirmFrom(readOriginals, read);
        return read;
      } catch (error) {
        if (!state.keepOriginalsLoaded || global.readOutcome(error) !== 'transient') state.originalsFailed = true;
        throw error;
      }
    }

    const attemptUrl = (attemptId) => SIGN_IN_API + '/' + encodeURIComponent(attemptId);
    // Another device's attempt is an ordinary 403 here.
    const readAttempt = (attemptId) => {
      owed.clear();
      return ctx.read(attemptUrl(attemptId), { fresh: true, noAuthRedirect: true });
    };

    function confirmFrom(source, read) {
      unconfirmed.forEach((change, subject) => {
        if (change.read !== source || !change.shown(read)) return;
        unconfirmed.delete(subject);
        global.SolWrites.settled(ctx, subject);
        state.lastKey = '';
        change.saved(true);
      });
    }

    // What is so right before a change goes, which can be newer than what is
    // drawn. It answers also when the page has gone, so the change can end.
    const readBefore = () => readStatus(true, global.SolWrites.page(),
      { scope: 'shell', bounds: BEFORE_BOUNDS, retry: false }).catch(() => null);
    const reasonOf = (result) => result.error && result.error.payload && result.error.payload.error;

    // Settles a change that is `compared` with what was so right before it.
    // `shown` gets that too, or null when no read said so, and `keep` the test
    // for this one change. With `anew` each press is a change of its own. `still`
    // is false once the PIN was needed after the owner's press: then nothing goes.
    async function settleCompared({ shown, keep = () => {}, anew = false, still = () => true, ...change }) {
      const settle = () => {
        let before = null;
        const proves = (read) => shown(read, before);
        keep(proves);
        return global.SolWrites.settle(ctx, {
          ...change,
          shown: proves,
          first: async (end) => {
            // A doubt about an earlier one must not settle this one.
            unconfirmed.delete(change.subject);
            if (!still()) end({ state: 'not_sent' });
            else before = await readBefore();
            if (ended()) end({ state: 'not_sent' });
          },
        });
      };
      let result = await settle();
      // The one before was made after all, and this press asks for one of its own.
      if (anew && result.earlier && !ended() && !state.data.syncing) result = await settle();
      return result;
    }

    // Sends one change. The journal can make it and then lose the reply or
    // answer with an error, so a read tells.
    async function make(change) {
      const { subject, read } = change;
      let { shown } = change;
      async function take(result) {
        if (ended() || result.state === 'dropped') return;
        let saved = result.state === 'saved';
        // An answer that it is already so.
        if (result.state === 'refused' && change.already && change.already(result.error)) {
          saved = await read(true).then(shown, () => false);
        }
        if (result.state === 'unconfirmed') unconfirmed.set(subject, { ...change, shown });
        else if (result.state !== 'not_sent') unconfirmed.delete(subject);
        if (saved) {
          change.saved();
          if (read === readStatus && !shown(state.data)) {
            state.statusSeq += 1;
            state.data = { ...state.data, ...change.becomes };
            // It is made, whatever becomes of this read.
            await readStatus(true).catch(() => {});
          }
        } else {
          change.say(global.SolWrites.unsettledText(result.state) || reasonOf(result) || change.failure);
        }
        repaint();
        schedulePollIfNeeded();
      }
      const options = {
        subject,
        intent: change.intent,
        kind: change.kind,
        repeatable: change.repeatable,
        refused: change.refused,
        send: () => ctx.read(change.url, { ...change.request, noAuthRedirect: true }),
        check: () => read(true),
        shown,
        late: take,
      };
      const result = await (change.compared
        ? settleCompared({ ...options, anew: change.anew, keep(proves) { shown = proves; } })
        : global.SolWrites.settle(ctx, options));
      if (ended()) return;
      change.release();
      await take(result);
    }

    const send = (change) => during(() => make(change));

    // Keeps a return's reads until a change has ended.
    async function during(work) {
      changing += 1;
      try { return await work(); } finally {
        changing -= 1;
        catchUp();
      }
    }
    function catchUp() {
      if (owed.size && !changing && !ended()) readAgain(Array.from(owed), true);
    }

    function released() {
      state.busy = false;
      closeModal();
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

    function openAuthorizeUrl(url) {
      if (global.solstoneOutside && typeof global.solstoneOutside.openDelayed === 'function') {
        if (global.solstoneOutside.openDelayed(url)) return;
      }
      if (typeof global.open === 'function') {
        global.open(url, '_blank', 'noopener,noreferrer');
      }
    }

    // Sends the address the sign-in came back to. Answers with how the attempt
    // ended, or, while it goes on, with what to say. `late` gets the same once
    // more if the answer comes after that.
    async function finishAttempt(attemptId, callbackUrl, late, still) {
      const current = () => state.pending?.attemptId === attemptId && !state.pending.cancelPending;
      let seen = null;
      const look = async () => {
        // This write can outlive the observer that settled a cancellation.
        if (!current()) return { state: 'cancelled' };
        seen = await readAttempt(attemptId);
        return seen;
      };
      const ending = async (result) => {
        if (result.state === 'saved') return { ...result.value, state: 'signed_in' };
        if (result.state === 'refused') await look().catch(() => {});
        if (seen && seen.state && seen.state !== 'pending') return seen;
        if (result.state === 'denied' && current()) forgetReturn();
        return {
          state: 'pending',
          lost: result.state === 'unconfirmed',
          ours: result.state !== 'denied' && !NOT_YOURS.includes(codeOf(result.error || {})),
          error: global.SolWrites.unsettledText(result.state) || reasonOf(result)
            || t('journal.window.settings.plaud.response.callback.invalid'),
        };
      };
      const result = await global.SolWrites.settle(ctx, {
        subject: `plaud attempt ${attemptId}`,
        intent: callbackUrl,
        kind: 'plaud-finish',
        // Its other answers can follow an attempt that is over: a read tells.
        refused: (error) => codeOf(error) === 'callback_invalid' || NOT_YOURS.includes(codeOf(error)),
        ...(still ? { first: async (end) => { if (!still()) end({ state: 'not_sent' }); } } : {}),
        send: () => {
          state.pasteUnsent = false;
          return ctx.read(attemptUrl(attemptId) + '/finish', {
            method: 'POST', headers: JSON_TYPE, body: JSON.stringify({ callback_url: callbackUrl }), noAuthRedirect: true,
          });
        },
        check: look,
        shown: (read) => read.state === 'signed_in',
        limitMs: FINISH_LIMIT_MS,
        late: async (answer) => late(await ending(answer)),
      });
      if (!current()) return { state: 'cancelled' };
      state.pasteUnsent = result.state === 'not_sent';
      if (state.pasteHeld && !state.pasteUnsent) forgetReturn();
      return ending(result);
    }

    function forgetReturn() {
      state.pasteDraft = '';
      state.pasteHanded = state.pasteHeld = false;
      const field = root.querySelector('#plaudPasteUrlInput');
      if (field) field.value = '';
    }

    // Shows an attempt and waits for its end: by the address pasted here, or
    // somewhere else, which `follow` reads for.
    function awaitAttempt({ mode, attemptId, authorizeUrl, showPaste, signal }) {
      return new Promise((resolve) => {
        let settled = false;
        let stopFollowing = null;
        let failures = 0;
        const done = (outcome) => {
          if (settled) return;
          settled = true;
          if (stopFollowing) stopFollowing();
          if (signal) signal.removeEventListener('abort', cancel);
          resolve(outcome);
        };
        const cancel = () => done({ state: 'cancelled' });
        let looking = false;
        const look = async () => {
          if (looking || settled) return;
          looking = true;
          try {
            const read = await readAttempt(attemptId);
            failures = 0;
            if (read.state && read.state !== 'pending') done(read);
          } catch (error) {
            // A read without an answer says nothing about the attempt.
            if (global.readOutcome(error) === 'transient') return;
            failures += 1;
            if (codeOf(error) || failures >= MAX_POLL_ERRORS) {
              done({ state: 'failed', error: error.payload && error.payload.error });
            }
          } finally {
            looking = false;
          }
        };
        const follow = () => {
          if (!stopFollowing && !settled) stopFollowing = ctx.visibleInterval(() => readAgain([readAttempt]), POLL_ATTEMPT_MS);
        };
        if (signal && signal.aborted) {
          cancel();
          return;
        }
        if (signal) signal.addEventListener('abort', cancel, { once: true });

        state.pending = {
          mode,
          attemptId,
          authorizeUrl,
          showPaste,
          submitting: false,
          openUrl: openAuthorizeUrl,
          cancel,
          follow,
          look,
          // What became of an address that was sent.
          took(outcome, focusIds) {
            if (ended() || settled) return;
            if (outcome.state !== 'pending') {
              done(outcome);
              return;
            }
            // It may still be signed in.
            if (outcome.lost) follow();
            state.pending.submitting = false;
            state.pasteError = outcome.error;
            paint(focusIds);
          },
          submitPaste: async (callbackUrl) => {
            const { took } = state.pending;
            state.pending.submitting = true;
            state.pasteError = '';
            paint();
            await during(async () => took(await finishAttempt(attemptId, callbackUrl, took), ['plaud-paste-url']));
          },
        };
        if (mode === 'loopback') follow();
        catchUp();
      });
    }

    async function afterSignIn(outcome) {
      const attemptId = state.pending && state.pending.attemptId;
      // An attempt that is over answers for whatever was sent to it.
      if (attemptId && outcome.state !== 'pending' && !ended()) {
        global.SolWrites.settled(ctx, `plaud attempt ${attemptId}`);
        global.SolWrites.settled(ctx, `plaud cancel ${attemptId}`);
        state.actionError = '';
      }
      state.signingIn = false;
      state.busy = false;
      state.pending = null;
      owed.delete(readAttempt);
      forgetReturn();
      if (ended()) return;
      const cancelled = outcome.state === 'cancelled';
      if (outcome.state === 'signed_in') {
        state.signInError = '';
        state.statusSeq += 1;
        state.data = { ...state.data, connected: true, attention: null, attention_code: null };
        if (outcome.account_label) state.data.account_label = outcome.account_label;
        frame.notifyBadgesRefresh();
      } else if (!cancelled) {
        state.signInError = outcome.error || t('journal.window.settings.plaud.signin.failed');
      }
      // An unconfirmed start has just been looked for.
      if (!outcome.looked) await Promise.allSettled([readStatus(true), readSync(), readOriginals()]);
      if (ended()) return;
      paint(cancelled ? ['plaud-sign-in', 'plaud-sign-in-again', 'plaud-check'] : undefined);
      schedulePollIfNeeded();
      catchUp();
    }

    function hydratePending(ps) {
      if (!ps || !ps.attempt_id || state.signingIn) return;
      const mode = ps.mode === 'paste' ? 'paste' : 'loopback';
      state.signingIn = true;
      state.busy = 'sign-in';
      state.signInError = '';
      state.pasteError = '';
      awaitAttempt({
        mode, attemptId: ps.attempt_id, authorizeUrl: ps.authorize_url || '', showPaste: mode === 'paste',
      }).then(afterSignIn);
    }

    async function loadInitial(fresh = false) {
      const prefs = reloadPrefs();
      try {
        await readStatus(fresh);
      } catch (_) {
        if (ended()) return;
        state.loadFailed = true;
        paint();
        reportReady('error');
        return;
      }
      // Without a status, a newer read is still out.
      if (ended() || !state.data) return;
      hydratePending(state.data.pending_setup);
      paint();
      schedulePollIfNeeded();
      reportReady('content');
      await prefs;
    }

    // Each is drawn as it comes; what failed is told by its own state.
    function readEach(reads, fresh) {
      return Promise.all(reads.map(async (read) => {
        await read(fresh).catch(() => {});
        repaintChanged();
        if (read === readStatus) schedulePollIfNeeded();
      }));
    }

    const PREFS = [readSync, readOriginals];
    function reloadPrefs() {
      return readEach(PREFS, true);
    }

    // While the page waits for a sign-in, that is what there is to read.
    function readAgain(reads, fresh = false) {
      const look = state.pending && state.pending.look;
      if (changing || (state.signingIn && !look)) {
        reads.forEach((read) => owed.add(read));
        return undefined;
      }
      return state.signingIn ? look() : readEach(reads, fresh);
    }

    // A dialog on the page isn't drawn over; closing it draws what it held back.
    function repaint() {
      if (state.activeModal) state.paintDeferred = true;
      else paint();
    }

    function repaintChanged() {
      if (!ended() && state.data && snapshotKey(state) !== state.lastKey) repaint();
    }

    async function toggleHourlySync(nextEnabled) {
      if (state.savingSync !== null || !state.syncLoaded || !state.data || !state.data.connected) return;
      state.savingSync = nextEnabled;
      state.syncFeedback = '';
      state.syncFeedbackErr = false;
      paint();
      await send({
        subject: 'plaud hourly',
        intent: String(nextEnabled),
        kind: 'plaud-hourly',
        repeatable: true,
        url: SYNC_PREFS_API,
        request: { method: 'PUT', headers: JSON_TYPE, body: JSON.stringify({ plaud: { enabled: nextEnabled } }) },
        refused: [400],
        read: readSync,
        shown: (read) => Boolean(read.plaud && read.plaud.enabled) === nextEnabled,
        release() { state.savingSync = null; },
        saved() {
          // Reads asked for before it don't know of it.
          state.syncSeq += 1;
          state.statusSeq += 1;
          state.syncEnabled = nextEnabled;
          state.data = { ...state.data, enabled: nextEnabled };
          state.syncFeedback = t('journal.window.sources.plaud.toggle.saved');
          state.syncFeedbackErr = false;
        },
        failure: t('journal.window.sources.plaud.toggle.failed'),
        say(text) {
          state.syncFeedback = text;
          state.syncFeedbackErr = true;
        },
      });
    }

    async function toggleKeepOriginals(nextKeep) {
      if (state.savingOriginals !== null || !state.keepOriginalsLoaded || !state.data || !state.data.connected) return;
      state.savingOriginals = nextKeep;
      state.originalsFeedback = '';
      state.originalsFeedbackErr = false;
      paint();
      await send({
        subject: 'plaud originals',
        intent: String(nextKeep),
        kind: 'plaud-originals',
        repeatable: true,
        url: KEEP_ORIGINALS_API,
        request: { method: 'PUT', headers: JSON_TYPE, body: JSON.stringify({ source: 'plaud', keep: nextKeep }) },
        refused: [400],
        read: readOriginals,
        shown: (read) => (read.keep_originals?.plaud === true) === nextKeep,
        release() { state.savingOriginals = null; },
        saved() {
          state.originalsSeq += 1;
          state.keepOriginals = nextKeep;
          state.originalsFeedback = t('journal.window.sources.plaud.toggle.saved');
          state.originalsFeedbackErr = false;
        },
        failure: t('journal.window.sources.plaud.toggle.failed'),
        say(text) {
          state.originalsFeedback = text;
          state.originalsFeedbackErr = true;
        },
      });
    }

    // Lets go of the attempt on this page. The journal keeps it.
    function leaveSignIn() {
      const { pending, signInController } = state;
      if (pending && pending.cancel) pending.cancel();
      if (signInController) signInController.abort();
    }

    async function cancelSignIn() {
      if (!state.pending || state.signInCancellation) return;
      const { attemptId } = state.pending;
      state.actionError = '';
      const take = (result) => {
        // The attempt can have ended meanwhile.
        if (ended() || result.state === 'dropped' || !state.pending || state.pending.attemptId !== attemptId) return;
        if (result.state === 'saved') {
          leaveSignIn();
          return;
        }
        // It may still be cancelled.
        if (result.state === 'unconfirmed') {
          if (state.pending.mode === 'native' && !state.pending.cancelPending) {
            // Stop accepting the browser's reply. Only the journal can tell
            // whether this attempt ended before the cancellation reached it.
            leaveSignIn();
            state.signInController = null;
            forgetReturn();
            awaitAttempt({ mode: 'native', attemptId }).then(afterSignIn);
            state.pending.cancelPending = true;
          }
          state.pending.follow();
        }
        state.actionError = global.SolWrites.unsettledText(result.state)
          || reasonOf(result) || t('journal.window.settings.plaud.signin.failed');
        paint();
      };
      state.signInCancellation = global.SolWrites.settle(ctx, {
        subject: `plaud cancel ${attemptId}`,
        intent: 'cancel',
        kind: 'plaud-cancel',
        refused: (error) => NOT_YOURS.includes(codeOf(error)),
        send: () => ctx.read(SIGN_IN_API, { method: 'DELETE', noAuthRedirect: true }),
        check: () => readAttempt(attemptId),
        shown: (read) => Boolean(read.state) && read.state !== 'pending',
        late: take,
      });
      paint();
      await during(async () => {
        const result = await state.signInCancellation;
        state.signInCancellation = null;
        take(result);
      });
    }

    // Starts an attempt. A lost reply is made good by the status, which names
    // the attempt this device has open.
    async function beginAttempt(payload, still) {
      const subject = 'plaud sign-in';
      let shown = null;
      const result = await settleCompared({
        subject,
        intent: JSON.stringify(payload),
        kind: 'plaud-sign-in',
        still,
        refused: (error) => ['invalid_redirect_uri', 'busy', 'signin_unavailable', ...NOT_YOURS].includes(codeOf(error)),
        send: () => ctx.read(SIGN_IN_API, {
          method: 'POST', headers: JSON_TYPE, body: JSON.stringify(payload), noAuthRedirect: true,
        }),
        check: () => readStatus(true),
        shown: (read, before) => Boolean(before && read.pending_setup)
          && read.pending_setup.attempt_id !== (before.pending_setup && before.pending_setup.attempt_id)
          && (!payload.redirect_uri || read.pending_setup.redirect_uri === payload.redirect_uri),
        keep(proves) { shown = proves; },
        async late(answer) {
          unconfirmed.delete(subject);
          if (state.signingIn) return;
          if (answer.state === 'saved') {
            await readStatus(true).catch(() => {});
            if (ended()) return;
            hydratePending(state.data.pending_setup || answer.value);
          } else {
            state.signInError = reasonOf(answer) || t('journal.window.settings.plaud.signin.failed');
          }
          repaint();
        },
      });
      if (result.state === 'saved') {
        unconfirmed.delete(subject);
        return result.value || state.data.pending_setup;
      }
      if (result.state === 'unconfirmed') {
        unconfirmed.set(subject, { read: readStatus, shown, saved: () => hydratePending(state.data.pending_setup) });
      }
      const error = new Error(result.state);
      error.serverMessage = global.SolWrites.unsettledText(result.state) || reasonOf(result);
      throw error;
    }

    async function startSignIn() {
      if (state.busy || state.signingIn) return;
      state.actionError = '';
      const broker = global.solstoneOAuthBroker;
      if (!broker || typeof broker.run !== 'function') {
        state.signInError = t('journal.window.settings.plaud.signin.failed');
        paint();
        return;
      }

      const controller = new AbortController();
      const still = global.solContinuity.visit();
      state.signInController = controller;
      forgetReturn();
      state.signingIn = true;
      state.busy = 'sign-in';
      state.signInError = '';
      state.pasteError = '';
      clearPoll();
      paint();

      let outcome = null;
      try {
        const run = await broker.run({
          service: 'plaud',
          preferences: BROKER_PREFERENCES,
          signal: controller.signal,
          start: async ({ strategy, redirectUri }) => {
            const native = strategy === broker.STRATEGIES.NATIVE_BROKER;
            const attempt = await during(() => beginAttempt(native && redirectUri ? { redirect_uri: redirectUri } : {}, still));
            if (native) {
              state.pending = { mode: 'native', attemptId: attempt.attempt_id };
              paint();
            }
            return {
              attemptId: attempt.attempt_id,
              authorizeUrl: attempt.authorize_url,
              expectedState: attempt.expected_state || new URL(attempt.authorize_url).searchParams.get('state'),
              redirectUri: attempt.redirect_uri,
            };
          },
          finish: async ({ attemptId, callbackUrl, started, signal }) => {
            if (state.signInCancellation) await state.signInCancellation;
            if (ended() || signal.aborted) return { state: 'cancelled' };
            let took = null;
            state.pasteDraft = callbackUrl;
            state.pasteHanded = state.pasteUnsent = true;
            state.pasteHeld = !still();
            // Native sign-in already defers reads until it has an observer.
            // A lost cancellation must be able to check even while finish waits.
            outcome = await finishAttempt(attemptId, callbackUrl, (answer) => took && took(answer), still);
            if (outcome.state === 'pending' && outcome.ours && !ended() && !signal.aborted) {
              // Its attempt is still open, so the address can be sent from here.
              const waiting = awaitAttempt({
                mode: 'paste', attemptId, authorizeUrl: started.authorizeUrl, showPaste: true, signal,
              });
              took = state.pending.took;
              took(outcome, ['plaud-paste-url']);
              outcome = await waiting;
            }
            return outcome;
          },
          waitForCompletion: async ({ attemptId, started, opened, signal }) => {
            const waiting = awaitAttempt({
              mode: 'loopback', attemptId, authorizeUrl: started.authorizeUrl, showPaste: !opened, signal,
            });
            paint();
            outcome = await waiting;
            return outcome;
          },
          onPasteFallback: async ({ attemptId, authorizeUrl, signal }) => {
            const waiting = awaitAttempt({ mode: 'paste', attemptId, authorizeUrl, showPaste: true, signal });
            paint(['plaud-paste-url']);
            outcome = await waiting;
            return { outcome: outcome.state };
          },
        });
        if (!outcome) outcome = { state: run.outcome === 'cancelled' ? 'cancelled' : 'failed' };
      } catch (error) {
        outcome = { state: 'failed', error: error.serverMessage, looked: error.message === 'unconfirmed' };
      }
      if (state.signInCancellation) await state.signInCancellation;
      if (state.signInController !== controller) return;
      state.signInController = null;
      await afterSignIn(controller.signal.aborted ? { state: 'cancelled' } : outcome);
    }

    async function submitPaste() {
      if (!state.pending || state.pending.submitting) return;
      const raw = state.pasteDraft.trim();
      if (!raw) {
        state.pasteError = t('journal.window.settings.plaud.signin.paste.empty');
        paint(['plaud-paste-url']);
        return;
      }
      await state.pending.submitPaste(raw);
    }

    async function checkNow() {
      if (state.busy || (state.data && state.data.syncing)) return;
      state.busy = 'check';
      state.actionError = '';
      paint();
      await send({
        subject: 'plaud check',
        intent: 'check',
        kind: 'plaud-check',
        url: SYNC_NOW_API,
        request: { method: 'POST' },
        // Every error it answers with comes before the check starts.
        refused: (error) => Boolean(codeOf(error)),
        already: (error) => codeOf(error) === 'busy',
        read: readStatus,
        compared: true,
        anew: true,
        shown: (read, before) => Boolean(read.syncing) || Boolean(before && read.last_sync !== before.last_sync),
        becomes: { syncing: true },
        release: released,
        saved() { state.actionError = ''; },
        failure: t('journal.window.settings.plaud.check.failed'),
        say(text) { state.actionError = text; },
      });
    }

    function askDisconnect() {
      if (state.busy) return;
      closeModal();
      state.activeModal = frame.openConfirmModal(doc, ctx, root, {
        id: 'disconnect-plaud',
        title: t('journal.window.sources.plaud.disconnect.modal.title'),
        body: t('journal.window.sources.plaud.disconnect.modal.body'),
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
            subject: 'plaud',
            intent: 'disconnect',
            kind: 'plaud-disconnect',
            url: PLAUD_API,
            request: { method: 'DELETE' },
            // The sign-in goes first, so its other errors can follow that.
            refused: (error) => codeOf(error) === 'owner_required',
            read: readStatus,
            shown: (read) => !read.connected,
            becomes: { connected: false, enabled: false, syncing: false, account_label: null, attention: null, attention_code: null },
            release: released,
            saved(found) {
              state.actionError = '';
              frame.notifyBadgesRefresh();
              if (!found) reloadPrefs();
            },
            failure: t('journal.window.settings.plaud.disconnect.failed'),
            say(text) { state.actionError = text; },
          });
        },
      });
    }

    function paint(explicitFocusIds) {
      if (ended()) return;
      const held = explicitFocusIds ? null : captureFocus();
      closeModal();
      state.paintDeferred = false;
      state.lastKey = snapshotKey(state);
      root.textContent = '';

      const title = t('journal.window.sources.syncs.provider.plaud');
      if (state.loadFailed) {
        const shell = frame.renderDetailShell(doc, {
          title,
          state: 'unavailable',
        });
        shell.body.appendChild(frame.renderNotice(doc, {
          tone: 'err',
          text: t('journal.window.sources.plaud.load.failed'),
        }));
        const actions = frame.el(doc, 'div', 'ss-act-row');
        const retryBtn = frame.text(doc, 'button', 'ss-btn', t('journal.window.sources.selective.action.try.again'), {
          type: 'button',
          'data-plaud-action': 'retry-load',
          'data-focus-id': 'plaud-retry',
        });
        retryBtn.addEventListener('click', () => {
          loadInitial();
        });
        actions.appendChild(retryBtn);
        shell.body.appendChild(actions);
        root.appendChild(shell.card);
        restoreFocus(held, explicitFocusIds);
        return;
      }

      if (!state.data) return;
      const data = state.data;
      const mode = modeFor(data, state.signingIn);
      const recordings = Number(data.recordings || 0);
      const showPending = state.signingIn && Boolean(state.pending);
      const authFault = data.connected && data.attention_code === 'auth';
      const showAttention = !state.signingIn && Boolean(data.attention || data.attention_code);

      const shell = frame.renderDetailShell(doc, {
        title,
        subtitle: data.connected && data.account_label ? data.account_label : '',
        state: mode,
        lede: t('journal.window.settings.plaud.description'),
      });
      const body = shell.body;

      // Syncing notice
      if (data.syncing && !state.signingIn) {
        body.appendChild(frame.renderNotice(doc, {
          text: t('journal.window.settings.plaud.check.started'),
        }));
      }

      // Attention notice (covers both connected faults and unreadable credential faults)
      if (showAttention) {
        const kids = [];
        const fallbackKey = data.attention_code === 'credentials_unreadable'
          ? 'journal.window.settings.plaud.response.credentials.unreadable'
          : 'journal.window.settings.plaud.response.storage';
        const reason = data.attention || t(fallbackKey);
        kids.push(frame.text(doc, 'p', 'ss-notice-line', reason));
        kids.push(frame.text(
          doc,
          'p',
          'ss-notice-line',
          recordings > 0
            ? t('journal.window.settings.plaud.attention.recordings', [
              ['quantity', cardinal(recordings)],
              ['count', String(recordings)],
            ])
            : t('journal.window.settings.settings.feedback.nothing.in.your.journal.was.changed'),
        ));
        body.appendChild(frame.renderNotice(doc, { tone: 'warn', children: kids }));
      }

      // Disconnected kept note
      if (!state.signingIn && !data.connected && !showAttention && recordings > 0) {
        const keptText = [
          t('journal.window.settings.granola.disconnected.status'),
          t('journal.window.settings.plaud.disconnected.recordings', [
            ['quantity', cardinal(recordings)],
            ['count', String(recordings)],
          ]),
          t('journal.window.settings.plaud.disconnected.reconnect'),
        ].join(' ');
        body.appendChild(frame.renderNotice(doc, { text: keptText }));
      }

      // Facts list
      if (data.connected && !state.signingIn) {
        const rows = [];
        if (data.account_label) {
          rows.push({ label: t('journal.window.settings.plaud.fact.account'), value: data.account_label });
        }
        const recVal = recordings > 0
          ? t('journal.window.settings.plaud.recordings.in.journal', [['count', frame.formatCount(recordings)]])
          : t('journal.window.settings.plaud.recordings.none');
        rows.push({ label: t('journal.window.settings.plaud.fact.recordings'), value: recVal });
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

      // Pending OAuth sign-in panel
      if (showPending) {
        const pending = state.pending;
        const panel = frame.el(doc, 'div', 'ss-oauth-wait', { 'data-plaud-pending': 'true' });
        if (pending.mode !== 'paste' && !pending.cancelPending) {
          panel.appendChild(frame.text(doc, 'p', null, t('journal.window.settings.plaud.signin.waiting'), { role: 'status', 'aria-live': 'polite' }));
        }
        const waitActions = frame.el(doc, 'div', 'ss-act-row');
        if (pending.authorizeUrl) {
          const openBtn = frame.text(doc, 'button', 'ss-btn', t('journal.window.settings.plaud.action.open.again'), {
            type: 'button',
            'data-plaud-action': 'open-again',
            'data-focus-id': 'plaud-open-again',
          });
          openBtn.addEventListener('click', () => {
            if (typeof pending.openUrl === 'function') pending.openUrl(pending.authorizeUrl);
          });
          waitActions.appendChild(openBtn);
        }
        if (pending.mode !== 'native' && !pending.showPaste) {
          const showPasteBtn = frame.text(doc, 'button', 'ss-btn', t('journal.window.settings.plaud.action.paste.link'), {
            type: 'button',
            'data-plaud-action': 'show-paste',
            'data-focus-id': 'plaud-show-paste',
          });
          showPasteBtn.addEventListener('click', () => {
            if (!state.pending) return;
            state.pending.showPaste = true;
            paint(['plaud-paste-url']);
          });
          waitActions.appendChild(showPasteBtn);
        }
        const cancelBtn = frame.text(doc, 'button', 'ss-btn', t('journal.window.settings.button.label.cancel'), {
          type: 'button',
          'data-plaud-action': 'cancel-sign-in',
          'data-focus-id': 'plaud-cancel-sign-in',
        });
        if (state.signInCancellation) {
          cancelBtn.setAttribute('aria-busy', 'true');
          cancelBtn.setAttribute('aria-disabled', 'true');
        }
        cancelBtn.addEventListener('click', cancelSignIn);
        waitActions.appendChild(cancelBtn);
        panel.appendChild(waitActions);

        if (pending.showPaste) {
          const pasteField = frame.el(doc, 'div', 'ss-field', { 'data-plaud-paste-panel': 'true' });
          pasteField.appendChild(frame.text(doc, 'label', null, t('journal.window.settings.plaud.signin.paste.help'), { for: 'plaudPasteUrlInput' }));
          const urlInput = frame.el(doc, 'input', 'ss-input', {
            id: 'plaudPasteUrlInput',
            type: 'url',
            autocomplete: 'off',
            spellcheck: 'false',
            placeholder: t('journal.window.settings.plaud.signin.paste.placeholder'),
            'aria-describedby': 'plaudPasteErr',
            'data-1p-ignore': '',
            'data-lpignore': 'true',
            'data-bwignore': 'true',
            'data-focus-id': 'plaud-paste-url',
          });
          urlInput.value = state.pasteHeld ? '' : state.pasteDraft;
          urlInput.addEventListener('input', () => {
            state.pasteDraft = urlInput.value;
            state.pasteHanded = state.pasteHeld = false;
            if (state.pasteError) {
              state.pasteError = '';
              const e = root.querySelector('#plaudPasteErr');
              if (e) { e.textContent = ''; e.hidden = true; }
            }
          });
          urlInput.addEventListener('keydown', (event) => {
            if (event.key === 'Enter') {
              event.preventDefault();
              submitPaste();
            }
          });
          pasteField.appendChild(urlInput);
          const pasteErr = frame.text(doc, 'p', 'ss-field-err', state.pasteError || '', { id: 'plaudPasteErr', role: 'alert' });
          if (!state.pasteError) pasteErr.hidden = true;
          pasteField.appendChild(pasteErr);
          const pasteAct = frame.el(doc, 'div', 'ss-act-row');
          const finishBtn = frame.text(doc, 'button', 'ss-btn pri', t('journal.window.settings.plaud.action.finish'), {
            type: 'button',
            'data-plaud-action': 'paste-submit',
            'data-focus-id': 'plaud-paste-submit',
          });
          if (pending.submitting) {
            finishBtn.setAttribute('aria-busy', 'true');
            finishBtn.setAttribute('aria-disabled', 'true');
          }
          finishBtn.addEventListener('click', submitPaste);
          pasteAct.appendChild(finishBtn);
          pasteField.appendChild(pasteAct);
          panel.appendChild(pasteField);
        }
        body.appendChild(panel);
      }

      // Signed-out panel
      if (!data.connected && !showPending) {
        const actions = frame.el(doc, 'div', 'ss-act-row');
        const signInBtn = frame.text(doc, 'button', 'ss-btn pri', t('journal.window.settings.plaud.action.sign.in'), {
          type: 'button',
          'data-plaud-action': 'sign-in',
          'data-focus-id': 'plaud-sign-in',
        });
        if (state.busy === 'sign-in') {
          signInBtn.setAttribute('aria-busy', 'true');
          signInBtn.setAttribute('aria-disabled', 'true');
        } else if (state.busy) {
          signInBtn.setAttribute('aria-disabled', 'true');
        }
        signInBtn.addEventListener('click', startSignIn);
        actions.appendChild(signInBtn);
        body.appendChild(actions);
        if (state.signInError) {
          body.appendChild(frame.renderNotice(doc, { tone: 'err', text: state.signInError }));
        }
      }

      // Connected controls + hourly sync + keep originals toggles
      if (data.connected && !showPending) {
        if (state.syncFailed || state.originalsFailed) {
          const retryNotice = frame.el(doc, 'div', 'ss-notice warn', { role: 'status', 'aria-live': 'polite' });
          retryNotice.appendChild(frame.text(doc, 'span', null, t('journal.window.sources.plaud.settings.load.failed')));
          const retryPrefsBtn = frame.text(doc, 'button', 'ss-btn ss-btn-inline', t('journal.window.sources.selective.action.try.again'), {
            type: 'button',
            'data-plaud-action': 'retry-prefs',
            'data-focus-id': 'plaud-retry-prefs',
          });
          retryPrefsBtn.addEventListener('click', reloadPrefs);
          retryNotice.appendChild(retryPrefsBtn);
          body.appendChild(retryNotice);
        }

        const prefsBox = frame.el(doc, 'div', 'ss-prefs-panel');

        // Hourly sync toggle
        const syncRow = frame.el(doc, 'div', 'ss-toggle-row');
        const syncLabel = frame.el(doc, 'label', 'ss-toggle-label', { for: 'plaudSyncEnabledInput' });
        const syncInput = frame.el(doc, 'input', 'ss-checkbox', {
          id: 'plaudSyncEnabledInput',
          type: 'checkbox',
          'data-plaud-control': 'hourly-sync',
          'data-focus-id': 'plaud-sync-enabled',
        });
        syncInput.checked = state.savingSync ?? state.syncEnabled;
        const syncDisabled = !state.syncLoaded || !data.connected || state.busy === 'disconnect' || state.savingSync !== null;
        syncInput.disabled = syncDisabled;
        if (syncDisabled) syncInput.setAttribute('disabled', 'disabled');
        if (state.savingSync !== null) syncInput.setAttribute('aria-busy', 'true');
        syncInput.addEventListener('change', () => toggleHourlySync(Boolean(syncInput.checked)));
        syncLabel.appendChild(syncInput);
        const syncCopy = frame.el(doc, 'span', 'ss-toggle-copy');
        syncCopy.appendChild(frame.text(doc, 'span', 'ss-toggle-title', t('journal.window.settings.field.label.hourly.sync')));
        syncCopy.appendChild(frame.text(doc, 'span', 'ss-toggle-desc', t('journal.window.settings.visible.text.sync.and.import.plaud.material.every')));
        syncLabel.appendChild(syncCopy);
        syncRow.appendChild(syncLabel);
        if (state.syncFeedback) {
          syncRow.appendChild(frame.text(
            doc,
            'p',
            state.syncFeedbackErr ? 'ss-field-err' : 'ss-toggle-saved',
            state.syncFeedback,
            { role: state.syncFeedbackErr ? 'alert' : 'status' },
          ));
        }
        prefsBox.appendChild(syncRow);

        // Keep originals toggle (`GET`/`PUT /app/import/api/keep-originals` `{ source: 'plaud', keep }`)
        const origRow = frame.el(doc, 'div', 'ss-toggle-row');
        const origLabel = frame.el(doc, 'label', 'ss-toggle-label', { for: 'plaudKeepOriginalsInput' });
        const origInput = frame.el(doc, 'input', 'ss-checkbox', {
          id: 'plaudKeepOriginalsInput',
          type: 'checkbox',
          'data-plaud-control': 'keep-originals',
          'data-focus-id': 'plaud-keep-originals',
        });
        origInput.checked = state.savingOriginals ?? state.keepOriginals;
        const origDisabled = !state.keepOriginalsLoaded || !data.connected || state.busy === 'disconnect' || state.savingOriginals !== null;
        origInput.disabled = origDisabled;
        if (origDisabled) origInput.setAttribute('disabled', 'disabled');
        if (state.savingOriginals !== null) origInput.setAttribute('aria-busy', 'true');
        origInput.addEventListener('change', () => toggleKeepOriginals(Boolean(origInput.checked)));
        origLabel.appendChild(origInput);
        const origCopy = frame.el(doc, 'span', 'ss-toggle-copy');
        origCopy.appendChild(frame.text(doc, 'span', 'ss-toggle-title', t('journal.window.settings.field.label.keep.originals')));
        origCopy.appendChild(frame.text(doc, 'span', 'ss-toggle-desc', t('journal.window.settings.visible.text.turn.this.on.if.you.want')));
        origLabel.appendChild(origCopy);
        origRow.appendChild(origLabel);
        if (state.originalsFeedback) {
          origRow.appendChild(frame.text(
            doc,
            'p',
            state.originalsFeedbackErr ? 'ss-field-err' : 'ss-toggle-saved',
            state.originalsFeedback,
            { role: state.originalsFeedbackErr ? 'alert' : 'status' },
          ));
        }
        prefsBox.appendChild(origRow);

        body.appendChild(prefsBox);

        const actions = frame.el(doc, 'div', 'ss-act-row');
        if (authFault) {
          const reconnectBtn = frame.text(doc, 'button', 'ss-btn pri', t('journal.window.settings.plaud.action.sign.in.again'), {
            type: 'button',
            'data-plaud-action': 'sign-in-again',
            'data-focus-id': 'plaud-sign-in-again',
          });
          if (state.busy === 'sign-in') {
            reconnectBtn.setAttribute('aria-busy', 'true');
            reconnectBtn.setAttribute('aria-disabled', 'true');
          } else if (state.busy) {
            reconnectBtn.setAttribute('aria-disabled', 'true');
          }
          reconnectBtn.addEventListener('click', startSignIn);
          actions.appendChild(reconnectBtn);
        } else {
          const checkBtn = frame.text(
            doc,
            'button',
            'ss-btn',
            data.syncing
              ? t('journal.window.settings.settings.feedback.checking')
              : t('journal.window.settings.button.label.check.now'),
            {
              type: 'button',
              'data-plaud-action': 'check',
              'data-focus-id': 'plaud-check',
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

        const discBtn = frame.text(doc, 'button', 'ss-btn', t('journal.window.settings.button.label.disconnect'), {
          type: 'button',
          'data-plaud-action': 'disconnect',
          'data-focus-id': 'plaud-disconnect',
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

        body.appendChild(frame.text(doc, 'p', 'ss-note', t('journal.window.settings.plaud.disconnect.note')));
        if (state.signInError) {
          body.appendChild(frame.renderNotice(doc, { tone: 'err', text: state.signInError }));
        }
      }

      if (state.actionError) {
        body.appendChild(frame.renderNotice(doc, { tone: 'err', text: state.actionError }));
      }

      root.appendChild(shell.card);
      restoreFocus(held, explicitFocusIds);
    }

    ctx.on(global, 'sol-dashboard-pin-needed', () => {
      if (!state.pasteHanded) return;
      if (!state.pasteUnsent) forgetReturn();
      else {
        state.pasteHeld = true;
        const field = root.querySelector('#plaudPasteUrlInput');
        if (field) field.value = '';
      }
    });
    // A poll reads on return by itself.
    ctx.onReturn(() => (state.data ? readAgain(state.stopPoll ? PREFS : [readStatus, ...PREFS], true) : loadInitial(true)));

    loadInitial().catch((error) => {
      if (!ended()) global.logError?.(error, { context: 'sources-plaud' });
    });

    return {
      dispose() {
        clearPoll();
        leaveSignIn();
        forgetReturn();
        closeModal();
      },
    };
  }

  if (global.SolSelectiveSync && typeof global.SolSelectiveSync.registerDetail === 'function') {
    global.SolSelectiveSync.registerDetail('plaud', { mount });
  }
  if (typeof module !== 'undefined' && module.exports) {
    module.exports = { mount };
  }
})(typeof window !== 'undefined' ? window : globalThis);
