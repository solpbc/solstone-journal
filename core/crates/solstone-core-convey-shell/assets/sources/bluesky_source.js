// SPDX-License-Identifier: AGPL-3.0-only
// Copyright (c) 2026 sol pbc

// First-class Bluesky and Atmosphere source detail view (`/app/sources/bluesky`)
// built on the shared selective-sync frame (`SolSelectiveSync`).
//
// Backed by `/app/settings/api/bluesky*` endpoints.
// All DOM construction avoids innerHTML and reads owner copy from JournalI18n.

(function (global) {
  'use strict';

  const API_BASE = '/app/settings/api/bluesky';
  const HEALTH_HREF = '/app/health/';
  const MOBILE_REDIRECT = 'app.solstone:/callback';
  const POLL_SYNC_MS = 2500;
  const POLL_SIGNIN_MS = 1500;
  const POLL_PREVIEW_MS = 2500;
  const PREVIEW_MAX_POLLS = 8;

  const KIND_ORDER = Object.freeze(['post', 'article', 'repost', 'like']);
  const WRITING_KINDS = Object.freeze(['post', 'article']);
  const REACTION_KINDS = Object.freeze(['repost', 'like']);
  const RANGE_ORDER = Object.freeze(['all', '1y', '6m', '30d', 'future']);

  const COLLECTION_TO_KIND = Object.freeze({
    post: 'post',
    article: 'article',
    repost: 'repost',
    like: 'like',
    'app.bsky.feed.post': 'post',
    'site.standard.document': 'article',
    'com.whtwnd.blog.entry': 'article',
    'app.bsky.feed.repost': 'repost',
    'app.bsky.feed.like': 'like',
  });

  function t(key, args) {
    return global.JournalI18n.render(key, args || []);
  }

  function counted(value) {
    return [['quantity', global.JournalI18n.cardinalQuantity(Number(value))], ['count', new Intl.NumberFormat(global.JournalI18n.formatLocale, { numberingSystem: 'latn' }).format(Number(value))]];
  }

  // This source says why in a field of its own. A refusal from in front of it
  // has a reason code, and its own sentence.
  function codeOf(error) {
    const body = error && !error.reasonCode ? error.payload : null;
    return (body && (body.error_code || body.error)) || '';
  }

  function accountLabel(acct) {
    if (!acct) return '';
    const handle = typeof acct.handle === 'string' ? acct.handle.trim() : '';
    if (handle) return handle.startsWith('@') ? handle : '@' + handle;
    return typeof acct.did === 'string' ? acct.did.trim() : '';
  }

  function normalizeHandleInput(raw) {
    const trimmed = String(raw || '').trim();
    return trimmed.startsWith('@') ? trimmed.slice(1).trim() : trimmed;
  }

  function totalItemCount(counts) {
    if (!counts || typeof counts !== 'object') return 0;
    return (
      Number(counts.post || 0)
      + Number(counts.article || 0)
      + Number(counts.repost || 0)
      + Number(counts.like || 0)
    );
  }

  function mapCollectionKind(raw) {
    if (typeof raw !== 'string') return null;
    const key = raw.trim();
    return Object.prototype.hasOwnProperty.call(COLLECTION_TO_KIND, key)
      ? COLLECTION_TO_KIND[key]
      : null;
  }

  function errorMessageFor(code, handle) {
    const clean = typeof code === 'string' ? code.trim() : '';
    const label = handle ? (handle.startsWith('@') || handle.startsWith('did:') ? handle : '@' + handle) : '';
    switch (clean) {
      case 'cancelled':
      case 'canceled':
        return t('journal.window.sources.bluesky.err.canceled');
      case 'scope_mismatch':
        return t('journal.window.sources.bluesky.err.scope');
      case 'identity_mismatch':
        return t('journal.window.sources.bluesky.err.identity', [['handle', label || handle || '']]);
      case 'invalid_handle':
      case 'account_unavailable':
        return t('journal.window.sources.bluesky.err.notfound', [['handle', handle || label || '']]);
      case 'host_unsupported':
      case 'redirect_uri':
        return t('journal.window.sources.bluesky.err.unsupported');
      case 'expired':
      case 'proof_required':
        return t('journal.window.sources.bluesky.err.expired');
      case 'busy':
        return t('journal.window.sources.bluesky.err.busy');
      case 'callback':
      case 'state':
        return t('journal.window.sources.bluesky.err.callback');
      case 'pds_unreachable':
      case 'offline':
      case 'network':
        return t('journal.window.sources.bluesky.err.network');
      case 'storage':
        return t('journal.window.sources.bluesky.err.storage');
      default:
        return t('journal.window.sources.bluesky.err.network');
    }
  }

  function sinceForRange(range, nowMs) {
    const now = typeof nowMs === 'number' ? nowMs : Date.now();
    const d = new Date(now);
    if (range === '30d') {
      d.setUTCDate(d.getUTCDate() - 30);
      return d.toISOString();
    }
    if (range === '6m') {
      d.setUTCMonth(d.getUTCMonth() - 6);
      return d.toISOString();
    }
    if (range === '1y') {
      d.setUTCFullYear(d.getUTCFullYear() - 1);
      return d.toISOString();
    }
    return null;
  }

  function inferRangeFromSelection(sel) {
    if (!sel || typeof sel !== 'object') return 'all';
    if (sel.future_only) return 'future';
    if (!sel.since) return 'all';
    const ms = Date.parse(sel.since);
    if (!Number.isFinite(ms)) return 'all';
    const days = (Date.now() - ms) / 86400000;
    if (days <= 45) return '30d';
    if (days <= 210) return '6m';
    if (days <= 400) return '1y';
    return 'all';
  }

  function rangeLabelFor(range, frame) {
    if (range === 'future') return t('journal.window.sources.bluesky.confirm.range.future');
    return frame.rangeLabel(range);
  }

  function selectionSummary(sel, frame, timeZone) {
    if (!sel || typeof sel !== 'object') return '';
    const kinds = Array.isArray(sel.kinds) ? sel.kinds : [];
    const kindNames = KIND_ORDER
      .filter((k) => kinds.includes(k))
      .map((k) => t('journal.window.sources.bluesky.kind.' + k));
    let rangePart;
    if (sel.future_only) {
      rangePart = t('journal.window.sources.bluesky.confirm.range.future');
    } else if (sel.since) {
      const formatted = frame.formatShortDate(sel.since, timeZone) || sel.since.slice(0, 10);
      rangePart = t('journal.window.sources.bluesky.fact.since', [['date', formatted]]);
    } else {
      rangePart = frame.rangeLabel('all');
    }
    return kindNames.length > 0 ? rangePart + ' · ' + global.JournalI18n.list(kindNames) : rangePart;
  }

  function pageStateFor(accounts, step) {
    if (step === 'waiting' || step === 'confirm') return 'setting_up';
    if (!Array.isArray(accounts) || accounts.length === 0) return 'ready_to_set_up';
    if (accounts.some((a) => a.connected && a.state === 'needs_attention')) return 'needs_attention';
    if (accounts.some((a) => a.connected && !a.paused)) return 'on';
    if (accounts.some((a) => a.connected && a.paused)) return 'paused';
    return 'off';
  }

  function previewComplete(verified) {
    if (!verified || typeof verified !== 'object') return false;
    const c = verified.counts;
    if (!c || typeof c !== 'object') return false;
    const allCounts = KIND_ORDER.every((k) => typeof c[k] === 'number');
    return allCounts && verified.estimate !== null && verified.estimate !== undefined;
  }

  function previewSettledFor(verified) {
    return Boolean(verified && (verified.preview_done === true || previewComplete(verified)));
  }

  function previewSnapshotKey(v) {
    if (!v || typeof v !== 'object') return '';
    return JSON.stringify({
      state: v.state || null,
      did: v.did || null,
      handle: v.handle || null,
      pds: v.pds || null,
      already_connected: Boolean(v.already_connected),
      counts: v.counts || null,
      unsupported_collections: v.unsupported_collections || null,
      estimate: v.estimate || null,
      preview_done: Boolean(v.preview_done),
    });
  }

  const DRAFT_STORAGE_PREFIX = 'solstone.bluesky.confirmDraft.';

  function readConfirmDraft(attemptId) {
    if (!attemptId) return null;
    try {
      const storage = global.sessionStorage;
      if (!storage || typeof storage.getItem !== 'function') return null;
      const raw = storage.getItem(DRAFT_STORAGE_PREFIX + attemptId);
      if (!raw) return null;
      const parsed = JSON.parse(raw);
      if (!parsed || typeof parsed !== 'object') return null;
      const kinds = Array.isArray(parsed.kinds)
        ? parsed.kinds.filter((k) => KIND_ORDER.includes(k))
        : null;
      const range = typeof parsed.range === 'string' && RANGE_ORDER.includes(parsed.range)
        ? parsed.range
        : null;
      if (!kinds && !range) return null;
      return { kinds, range };
    } catch (_) {
      return null;
    }
  }

  function saveConfirmDraft(attemptId, kindsSet, range) {
    if (!attemptId) return;
    try {
      const storage = global.sessionStorage;
      if (!storage || typeof storage.setItem !== 'function') return;
      const kinds = KIND_ORDER.filter((k) => kindsSet.has(k));
      storage.setItem(DRAFT_STORAGE_PREFIX + attemptId, JSON.stringify({ kinds, range }));
    } catch (_) {}
  }

  function clearConfirmDraft(attemptId) {
    if (!attemptId) return;
    try {
      const storage = global.sessionStorage;
      if (!storage || typeof storage.removeItem !== 'function') return;
      storage.removeItem(DRAFT_STORAGE_PREFIX + attemptId);
    } catch (_) {}
  }

  function mount(ctx, root, frame) {
    const doc = global.document;
    const ended = () => !!ctx.disposed;
    const nowFn = typeof ctx.now === 'function' ? ctx.now : () => Date.now();
    const timeZone = ctx.timeZone || global.JournalClock?.zone?.() || undefined;

    const state = {
      accounts: null,
      loadFailed: false,
      reported: '',
      busy: false,
      step: 'list', // 'list' | 'waiting' | 'confirm'
      showAddForm: false,
      handleDraft: '',
      connectError: '',
      actionNotice: null, // { tone, text }
      pendingAttempt: null, // { id, handle, authorizeUrl, expectedState, redirectUri, callbackUrl, handed, unsent }
      brokerAbort: null,
      pasteDraft: '',
      pasteError: '',
      verified: null,
      previewPolls: 0,
      chosenKinds: new Set(KIND_ORDER),
      chosenRange: 'all',
      kindsError: false,
      editingDid: null,
      editKinds: new Set(KIND_ORDER),
      editRange: 'all',
      editError: false,
      stopSyncPoll: null,
      stopSigninPoll: null,
      stopPreviewPoll: null,
      activeModal: null,
      openFolds: new Set(),
      accountsSnapshot: '',
      pendingId: '', // the setup the last read showed
    };
    let accountsSeq = 0;

    function reportReady(kind) {
      // Content after a first load that failed: the view hasn't failed any more.
      if ((state.reported && state.reported !== 'error') || state.reported === kind || typeof ctx.ready !== 'function') return;
      state.reported = kind;
      ctx.ready(kind);
    }

    function stopPoll(field) {
      if (state[field]) state[field]();
      state[field] = null;
    }

    function stopAllPolls() {
      stopPoll('stopSyncPoll');
      stopPoll('stopSigninPoll');
      stopPoll('stopPreviewPoll');
    }

    function closeModal() {
      if (state.activeModal) {
        state.activeModal.close(false);
        state.activeModal = null;
      }
    }

    function scheduleSyncPollIfNeeded() {
      if (ended() || !Array.isArray(state.accounts)) return;
      const anySyncing = state.accounts.some((a) => a && ((a.likes_job && a.likes_job.left && !a.likes_job.stalled) || (a.connected && (a.phase === 'syncing' || (a.progress && a.progress.active)))));
      if (!anySyncing) stopPoll('stopSyncPoll');
      else state.stopSyncPoll ||= frame.pollWith(ctx, () => fetchAccounts(true), POLL_SYNC_MS);
    }

    function schedulePreviewPollIfNeeded() {
      stopPoll('stopPreviewPoll');
      if (ended() || state.step !== 'confirm' || !state.verified || !state.pendingAttempt) return;
      if (previewSettledFor(state.verified) || state.previewPolls >= PREVIEW_MAX_POLLS) return;
      const attempt = state.pendingAttempt;
      state.stopPreviewPoll = frame.pollWith(ctx, async () => {
        // One that got no answer counts for nothing: the next asks again.
        const body = await readAttempt(attempt.id).catch(() => null);
        if (!body || ended() || state.step !== 'confirm' || state.pendingAttempt !== attempt || state.busy) return;
        state.previewPolls += 1;
        if (body.state === 'signed_in') {
          const changed = previewSnapshotKey(state.verified) !== previewSnapshotKey(body);
          state.verified = body;
          if (changed) render();
        } else if (body.state === 'expired') {
          await endGone(attempt, t('journal.window.sources.bluesky.err.expired'));
          return;
        }
        if (previewSettledFor(state.verified) || state.previewPolls >= PREVIEW_MAX_POLLS) stopPoll('stopPreviewPoll');
      }, POLL_PREVIEW_MS);
    }

    // The journal says when a sign-in has expired. This page can have been away
    // while it finished.
    function scheduleSigninPoll() {
      stopPoll('stopSigninPoll');
      if (ended() || state.step !== 'waiting' || !state.pendingAttempt) return;
      const attempt = state.pendingAttempt;
      state.stopSigninPoll = frame.pollWith(ctx, async () => {
        const body = await readAttempt(attempt.id).catch(() => null);
        if (body && !ended() && state.step === 'waiting' && state.pendingAttempt === attempt && !attempt.leaving) {
          await handleAttemptProgress(body, attempt);
        }
      }, POLL_SIGNIN_MS);
    }

    // The address a sign-in comes back to works once. While the journal may not
    // have it, it is held here and nowhere else.
    function forgetCallback() {
      if (state.pendingAttempt) state.pendingAttempt.callbackUrl = '';
      state.pasteDraft = '';
    }

    function dropCallback() {
      forgetCallback();
      if (state.step === 'waiting') render();
    }

    // Back to the list, with why.
    function endAttempt(text) {
      stopPoll('stopSigninPoll');
      stopPoll('stopPreviewPoll');
      forgetCallback();
      if (state.pendingAttempt) global.SolWrites.settled(ctx, callbackOf(state.pendingAttempt));
      state.step = 'list';
      state.pendingAttempt = null;
      state.connectError = text;
      // The words are on the form, and a sign-in found on arrival never opened it.
      if (text) state.showAddForm = true;
      render();
    }

    // The journal has no such attempt any more. While a change of it is in doubt,
    // that one can be why, so the page looks at what came of it.
    async function endGone(attempt, text) {
      attempt.gone = true;
      if (attempt.inDoubt) {
        const read = !(await changes.lookAgain()) || await readAccounts().catch(() => null);
        // It asks again.
        if (!read || ended() || state.pendingAttempt !== attempt) return;
      }
      clearConfirmDraft(attempt.id);
      state.openFolds.delete('confirm-unsupported');
      state.verified = null;
      if (attempt.inDoubt) endInDoubt();
      else endAttempt(text);
    }

    function endInDoubt() {
      state.actionNotice = { tone: 'err', text: global.SolWrites.unsettledText('unconfirmed') };
      endAttempt('');
    }

    const readAttempt = (id) => ctx.read(API_BASE + '/signin/' + encodeURIComponent(id), { fresh: true, noAuthRedirect: true })
      .catch((error) => {
        if (global.readOutcome(error) === 'denied') dropCallback();
        throw error;
      });

    // What a read or a reply says about the accounts, kept.
    function takeAccounts(body) {
      accountsSeq += 1;
      state.accounts = body.accounts;
      state.accountsSnapshot = JSON.stringify(body.accounts);
      state.loadFailed = false;
    }

    // Reads the accounts into the page, unless a newer answer is there already.
    // Rejects as `ctx.read` does.
    async function readAccounts() {
      accountsSeq += 1;
      const asked = accountsSeq;
      const before = state.accountsSnapshot;
      const body = await ctx.read(API_BASE, { fresh: true });
      if (!body || !Array.isArray(body.accounts)) throw new Error('bluesky accounts');
      if (asked !== accountsSeq) return body;
      takeAccounts(body);
      scheduleSyncPollIfNeeded();
      state.pendingId = (body.pending_setup && body.pending_setup.attempt_id) || '';
      if (state.step === 'list' && state.accountsSnapshot !== before) render();
      changes.seen(body);
      return body;
    }

    const changes = frame.sourceChanges(ctx, { readSaved: () => readAccounts() });
    // The accounts right before a change goes. It is answered also when the
    // owner has left, so that the press ends in words.
    const readNow = () => global.SolWrites.page().read(API_BASE, { fresh: true, scope: 'shell' });
    // Sends one change. `who` is the account its reasons are about.
    function change({ path, who, ...rest }) {
      return changes.send({
        url: API_BASE + path,
        words: (error) => codeOf(error) && errorMessageFor(codeOf(error), who),
        take: (answer) => { if (Array.isArray(answer.accounts)) takeAccounts(answer); },
        ...rest,
      });
    }
    const idle = () => { state.busy = false; };

    function enterVerifiedStep(body) {
      stopPoll('stopSigninPoll');
      forgetCallback();
      state.verified = body;
      state.step = 'confirm';
      state.connectError = '';
      state.pasteError = '';
      const attemptId = (state.pendingAttempt && state.pendingAttempt.id) || (body && body.attempt_id) || '';
      const draft = readConfirmDraft(attemptId);
      state.chosenKinds = draft && Array.isArray(draft.kinds) ? new Set(draft.kinds) : new Set(KIND_ORDER);
      state.chosenRange = draft && draft.range ? draft.range : 'all';
      state.kindsError = state.chosenKinds.size === 0;
      state.previewPolls = 0;
      render();
      schedulePreviewPollIfNeeded();
    }

    function handleAttemptProgress(body, attempt) {
      if (body && ['signed_in', 'failed', 'expired'].includes(body.state)) {
        if (body.state === 'signed_in') {
          global.SolWrites.settled(ctx, callbackOf(attempt));
          enterVerifiedStep(body);
        } else if (body.state === 'failed') endAttempt(errorMessageFor(body.error_code || body.error, attempt.handle));
        else return endGone(attempt, errorMessageFor('expired', attempt.handle));
        return undefined;
      }
      if (!state.stopSigninPoll) scheduleSigninPoll();
      return undefined;
    }

    const attemptFrom = (body, handle) => ({
      id: body.attempt_id,
      handle,
      authorizeUrl: body.authorize_url || '',
      expectedState: body.expected_state || '',
      redirectUri: body.redirect_uri || '',
    });

    function waitFor(attempt) {
      state.pendingAttempt = attempt;
      state.step = 'waiting';
      state.connectError = '';
      render();
    }

    async function fetchAccounts(isPoll) {
      let body;
      try {
        body = await readAccounts();
      } catch (error) {
        if (ended()) return;
        if (global.readOutcome(error) === 'denied') dropCallback();
        // It says nothing about the accounts already on the page.
        if (state.accounts !== null) {
          scheduleSyncPollIfNeeded();
          return;
        }
        state.loadFailed = true;
        reportReady('error');
        render();
        return;
      }
      if (ended()) return;
      const pending = body.pending_setup && typeof body.pending_setup === 'object'
        ? body.pending_setup
        : null;
      reportReady(state.accounts.length > 0 || Boolean(pending) ? 'content' : 'empty');
      if (!isPoll && state.step === 'list' && pending && pending.attempt_id) {
        if (pending.state === 'signed_in') {
          state.pendingAttempt = attemptFrom(pending, pending.handle || pending.did || '');
          enterVerifiedStep(pending);
          return;
        }
        if (pending.state === 'pending') {
          waitFor(attemptFrom(pending, pending.handle || ''));
          scheduleSigninPoll();
          return;
        }
      }
      if (!isPoll) render();
    }

    async function cancelPendingSignIn(silent) {
      const attempt = state.pendingAttempt;
      if (!attempt || attempt.leaving) return;
      attempt.leaving = true;
      stopPoll('stopSigninPoll');
      stopPoll('stopPreviewPoll');
      if (state.brokerAbort) {
        const ab = state.brokerAbort;
        state.brokerAbort = null;
        try { ab.abort(); } catch (_) {}
      }
      state.busy = true;
      state.actionNotice = null;
      render();
      // One that is over can have been finished in another window.
      let canceled = false;
      await change({
        subject: 'bluesky sign-in ' + attempt.id,
        repeatable: true,
        path: '/signin/' + encodeURIComponent(attempt.id),
        method: 'DELETE',
        who: attempt.handle,
        refused: [410],
        already: () => true,
        check: () => readAttempt(attempt.id),
        shown: (read) => read.state === 'expired',
        take() { canceled = true; },
        saved() {
          clearConfirmDraft(attempt.id);
          if (state.pendingAttempt !== attempt) return;
          state.busy = false;
          state.openFolds.delete('confirm-unsupported');
          state.openFolds.delete('waiting-fallback');
          state.verified = null;
          state.pasteError = '';
          state.actionNotice = null;
          frame.notifyBadgesRefresh();
          endAttempt(canceled && !silent ? t('journal.window.sources.bluesky.err.canceled') : '');
          return canceled ? undefined : fetchAccounts(true);
        },
        failed(text, error, how) {
          attempt.leaving = false;
          attempt.inDoubt = attempt.inDoubt || how === 'unconfirmed';
          state.busy = false;
          state.actionNotice = { tone: 'err', text };
          render();
          scheduleSigninPoll();
          schedulePreviewPollIfNeeded();
        },
      });
    }

    // Asks the journal to start a sign-in. Answers with the attempt, or throws
    // with the owner's words for why there is none. `still`, here and below, is
    // false once the PIN was needed after the owner's press: then nothing goes.
    async function beginSignIn(handle, redirectUri, still) {
      const before = state.pendingId;
      let attempt = null;
      let reason = null;
      await change({
        subject: 'bluesky sign-in',
        kind: 'start',
        path: '/signin',
        body: redirectUri ? { handle, redirect_uri: redirectUri } : { handle },
        first: still && (async () => still()),
        who: handle,
        refused: [400, 409],
        // One that comes back to an address of the app's own isn't in the status.
        shown: redirectUri ? null : ({ pending_setup: setup }) => Boolean(setup)
          && setup.state === 'pending' && setup.handle === handle && setup.attempt_id !== before,
        saved(answer, { newest, read }) {
          const started = answer.attempt_id ? answer : answer.pending_setup;
          if (!started || !started.attempt_id) {
            reason = errorMessageFor('network', handle);
            return;
          }
          attempt = attemptFrom(started, handle);
          // Found after the owner was told that it couldn't be confirmed.
          if (reason === null || redirectUri || !newest || state.step !== 'list' || state.busy) return;
          // It is over by now.
          if (read && !(read.pending_setup && read.pending_setup.attempt_id === attempt.id)) {
            endAttempt('');
            return;
          }
          waitFor(attempt);
          scheduleSigninPoll();
        },
        failed(text) { reason = text; },
      });
      if (attempt) return attempt;
      throw Object.assign(new Error('sign-in not started'), { text: reason });
    }

    const callbackOf = (attempt) => 'bluesky callback ' + attempt.id;

    // Hands the journal the address the sign-in came back to. Without an answer
    // the sign-in goes on being watched, since the journal may have it.
    async function sendCallback(attempt, callbackUrl, failed, still) {
      const waiting = () => state.pendingAttempt === attempt && state.step === 'waiting';
      if (callbackUrl !== attempt.callbackUrl) {
        attempt.callbackUrl = callbackUrl;
        attempt.handed = (attempt.handed || 0) + 1;
      }
      attempt.unsent = false;
      let answer = null;
      await change({
        subject: callbackOf(attempt),
        kind: 'finish',
        path: '/callback',
        body: { attempt_id: attempt.id, callback_url: callbackUrl },
        intent: 'address ' + attempt.handed,
        first: still && (async () => still()),
        who: attempt.handle,
        refused: [400, 410],
        check: () => readAttempt(attempt.id),
        shown: (read) => ['signed_in', 'failed'].includes(read.state),
        saved(reply, { read }) {
          const body = read || reply;
          answer = body;
          attempt.callbackUrl = '';
          if (!waiting()) return;
          state.busy = false;
          if (body.state === 'failed') failed(errorMessageFor(body.error_code || body.error, attempt.handle));
          else handleAttemptProgress(body, attempt);
        },
        failed(text, error, how) {
          const code = codeOf(error);
          if (how === 'refused') attempt.callbackUrl = '';
          attempt.unsent = how === 'not_sent';
          if (!waiting()) return;
          if (how === 'denied') forgetCallback();
          state.busy = false;
          if (code === 'expired') endAttempt(text);
          else if (code && how !== 'unconfirmed') failed(text);
          else {
            state.pasteError = text;
            render();
            scheduleSigninPoll();
          }
        },
      });
      return answer;
    }

    async function startSignIn(rawInput) {
      if (state.busy) return;
      const handle = normalizeHandleInput(rawInput);
      if (!handle) {
        state.connectError = t('journal.window.sources.bluesky.err.notfound', [['handle', '']]);
        render();
        return;
      }
      state.handleDraft = handle;
      state.connectError = '';
      state.actionNotice = null;
      state.busy = true;
      render();

      const broker = global.solstoneOAuthBroker;
      if (broker && typeof broker.run === 'function') {
        const controller = new AbortController();
        const still = global.solContinuity.visit();
        state.brokerAbort = controller;
        try {
          const preferences = [{ mode: 'loopback', host: '127.0.0.1', path: '/callback' }];
          if (typeof broker.supportsNativeBroker === 'function' && broker.supportsNativeBroker()) {
            preferences.push({ mode: 'custom_scheme', uri: MOBILE_REDIRECT });
          }
          const result = await broker.run({
            preferences,
            allowJournalLoopback: true,
            signal: controller.signal,
            start: async ({ redirectUri }) => {
              const attempt = await beginSignIn(handle, redirectUri, still);
              state.busy = false;
              waitFor(attempt);
              return {
                attemptId: attempt.id,
                authorizeUrl: attempt.authorizeUrl,
                expectedState: attempt.expectedState,
                redirectUri: attempt.redirectUri,
              };
            },
            finish: ({ callbackUrl }) => sendCallback(state.pendingAttempt, callbackUrl, endAttempt, still),
            onPasteFallback: ({ openUrl, authorizeUrl }) => new Promise((resolve) => {
              if (controller.signal.aborted) { resolve({ cancelled: true }); return; }
              controller.signal.addEventListener('abort', () => resolve({ cancelled: true }), { once: true });
              if (state.pendingAttempt) {
                state.pendingAttempt.openUrl = openUrl;
                state.pendingAttempt.authorizeUrl = authorizeUrl || state.pendingAttempt.authorizeUrl;
              }
              scheduleSigninPoll();
              render();
            }),
          });
          // Called off, and drawn by whoever did.
          if (ended() || controller.signal.aborted) return;
          state.brokerAbort = null;
          state.busy = false;
          const attempt = state.pendingAttempt;
          if (!attempt || state.step !== 'waiting') return;
          if (result && !result.ok && result.outcome !== 'cancelled') {
            // The journal may have finished it even so.
            const body = await readAttempt(attempt.id).catch(() => null);
            if (ended() || state.pendingAttempt !== attempt || state.step !== 'waiting' || attempt.leaving) return;
            if (body && body.state === 'signed_in') enterVerifiedStep(body);
            else endAttempt(errorMessageFor(result.reason || result.outcome, handle));
            return;
          }
          scheduleSigninPoll();
        } catch (err) {
          if (ended() || controller.signal.aborted) return;
          state.brokerAbort = null;
          state.busy = false;
          if (state.step !== 'confirm') endAttempt((err && err.text) || errorMessageFor('network', handle));
        }
        return;
      }

      // Direct fallback when solstoneOAuthBroker is absent: backend binds loopback listener.
      try {
        const attempt = await beginSignIn(handle);
        if (ended()) return;
        state.busy = false;
        if (attempt.authorizeUrl && typeof global.open === 'function') {
          try { global.open(attempt.authorizeUrl, '_blank', 'noopener,noreferrer'); } catch (_) {}
        }
        waitFor(attempt);
        scheduleSigninPoll();
      } catch (err) {
        if (ended()) return;
        state.busy = false;
        state.connectError = err.text || errorMessageFor('network', handle);
        render();
      }
    }

    async function submitManualCallback(urlText) {
      const attempt = state.pendingAttempt;
      if (!attempt || !attempt.id) return;
      const trimmed = String(urlText || '').trim() || attempt.callbackUrl;
      if (!trimmed) {
        state.pasteError = t('journal.window.sources.bluesky.err.callback');
        render();
        return;
      }
      if (state.busy) return;
      state.pasteError = '';
      state.busy = true;
      render();
      await sendCallback(attempt, trimmed, (text) => {
        state.pasteError = text;
        render();
      });
    }

    // Whether the account is connected, with this choice of what to bring in.
    function holds(accounts, did, { kinds, since, future_only: futureOnly }) {
      const acct = (accounts || []).find((a) => a.did === did);
      const now = acct && acct.connected && acct.selection;
      return Boolean(now) && Boolean(now.future_only) === futureOnly
        && KIND_ORDER.every((k) => now.kinds.includes(k) === kinds.includes(k))
        && (futureOnly || (now.since || null) === since);
    }

    async function confirmVerifiedAccount() {
      if (!state.pendingAttempt || !state.verified) return;
      const kinds = KIND_ORDER.filter((k) => state.chosenKinds.has(k));
      if (kinds.length === 0) {
        state.kindsError = true;
        render();
        return;
      }
      state.kindsError = false;
      state.busy = true;
      state.actionNotice = null;
      render();
      const attempt = state.pendingAttempt;
      const { did } = state.verified;
      const futureOnly = state.chosenRange === 'future';
      const since = futureOnly ? null : sinceForRange(state.chosenRange, nowFn());
      const selection = { kinds, since, future_only: futureOnly };
      const well = (accounts) => holds(accounts, did, selection) && accountIn({ accounts }, did).state !== 'needs_attention';
      const had = well(state.accounts);
      let judged = false;
      const leave = () => {
        clearConfirmDraft(attempt.id);
        state.openFolds.delete('confirm-unsupported');
        state.openFolds.delete('waiting-fallback');
        state.verified = null;
      };
      await change({
        subject: 'bluesky confirm ' + attempt.id,
        kind: 'connect',
        path: '/confirm',
        body: { attempt_id: attempt.id, selection },
        who: state.handleDraft,
        refused(error) {
          if (error.status === 410) attempt.gone = true;
          return [400, 409, 410].includes(error.status);
        },
        // The setup goes in the same step that connects the account, and also
        // when it is called off. An account that was connected this way before
        // doesn't tell which. Once the setup is known to be gone, it is as the
        // owner asked either way.
        shown(read) {
          judged = true;
          return (!read.pending_setup || read.pending_setup.attempt_id !== attempt.id)
            && well(read.accounts) && (Boolean(attempt.gone) || !had);
        },
        saved(answer, { newest }) {
          frame.notifyBadgesRefresh();
          scheduleSyncPollIfNeeded();
          if (state.pendingAttempt === attempt) {
            state.busy = false;
            leave();
            state.showAddForm = false;
            state.handleDraft = '';
            state.actionNotice = null;
            endAttempt('');
          } else {
            if (newest) state.actionNotice = null;
            render();
          }
        },
        failed(text, error, how) {
          const code = codeOf(error);
          if (state.pendingAttempt !== attempt) return;
          state.busy = false;
          attempt.inDoubt = attempt.inDoubt || how === 'unconfirmed';
          if (code === 'expired' || code === 'proof_required') {
            leave();
            // An earlier press can be why, or the accounts couldn't be read to
            // see what came of this one.
            if (attempt.inDoubt || (attempt.gone && !judged)) endInDoubt();
            else endAttempt(text);
          } else {
            state.actionNotice = { tone: 'err', text };
            render();
          }
        },
      });
    }

    async function saveAccountSelection(acct) {
      const kinds = KIND_ORDER.filter((k) => state.editKinds.has(k));
      if (kinds.length === 0) {
        state.editError = true;
        render();
        return;
      }
      state.editError = false;
      state.busy = true;
      state.actionNotice = null;
      render();
      const picks = () => KIND_ORDER.filter((k) => state.editKinds.has(k)).join() + ' ' + state.editRange;
      const pressed = picks();
      const futureOnly = state.editRange === 'future';
      const since = futureOnly ? null : sinceForRange(state.editRange, nowFn());
      const selection = { kinds, since, future_only: futureOnly };
      await change({
        subject: 'bluesky selection ' + acct.did,
        kind: 'choose',
        path: '/selection',
        body: { did: acct.did, selection },
        who: accountLabel(acct),
        refused: [400, 409],
        // A choice that was there before shows nothing about this press.
        shown: holds(state.accounts, acct.did, selection) ? null : (read) => holds(read.accounts, acct.did, selection),
        saved(answer, { newest }) {
          if (newest) state.actionNotice = null;
          // Another account's choice, or a newer one, stays open.
          if (state.editingDid === acct.did && picks() === pressed) state.editingDid = null;
          frame.notifyBadgesRefresh();
          render();
          scheduleSyncPollIfNeeded();
        },
        ends: idle,
        failed: failedNotice,
      });
    }

    function failedNotice(text) {
      state.actionNotice = { tone: 'err', text };
      render();
    }

    const accountIn = (read, did) => (read.accounts || []).find((a) => a.did === did);

    async function checkAccountNow(acct) {
      state.busy = true;
      state.actionNotice = null;
      render();
      await change({
        subject: 'bluesky check ' + acct.did,
        kind: 'start',
        path: '/sync',
        body: { did: acct.did },
        who: accountLabel(acct),
        // Each of these comes before the check starts, or because it couldn't.
        refused: (error) => error.status === 404 || codeOf(error) === 'storage',
        first: readNow,
        again: true,
        // One that ran already ends without saying whose it was.
        shown(read, before) {
          const now = accountIn(read, acct.did);
          const was = accountIn(before, acct.did);
          return Boolean(now && was) && was.phase !== 'syncing'
            && (now.phase === 'syncing' || now.last_checked !== was.last_checked);
        },
        async saved(answer, { newest, read }) {
          const paused = !read && answer.accepted === false && answer.phase === 'paused';
          if (newest) state.actionNotice = paused ? { tone: '', text: t('journal.window.sources.bluesky.state.paused') } : null;
          render();
          scheduleSyncPollIfNeeded();
          if (!paused && !read && !answer.accounts) await fetchAccounts(false);
        },
        ends: idle,
        failed: failedNotice,
      });
    }

    async function togglePauseAccount(acct, paused) {
      state.busy = true;
      state.actionNotice = null;
      render();
      await change({
        subject: 'bluesky pause ' + acct.did,
        // Resuming starts a check as well.
        ...(paused ? { repeatable: true } : { kind: 'start' }),
        path: '/pause',
        body: { did: acct.did, paused },
        who: accountLabel(acct),
        refused: [409],
        shown(read) {
          const now = accountIn(read, acct.did);
          return Boolean(now) && now.connected && Boolean(now.paused) === paused;
        },
        saved(answer, { newest }) {
          if (newest) state.actionNotice = null;
          frame.notifyBadgesRefresh();
          render();
          scheduleSyncPollIfNeeded();
        },
        ends: idle,
        failed: failedNotice,
      });
    }

    function likeButton(key, click) {
      const btn = frame.text(doc, 'button', 'ss-btn', t('journal.window.sources.bluesky.likes.' + key),
        { type: 'button', 'data-action': 'likes-' + key });
      btn.addEventListener('click', click);
      return btn;
    }

    function submitLikes(acct, body, close, expected) {
      if (state.busy) return;
      state.busy = true;
      return change({
        subject: 'bluesky likes ' + acct.did,
        kind: 'choose',
        who: accountLabel(acct),
        path: '/likes',
        body,
        refused: [],
        shown(read) {
          const now = accountIn(read, acct.did);
          const job = now && now.likes_job;
          if (body.retry) return job && job.operation === body.retry && !job.stalled;
          return job && (body.operation ? job.operation === body.operation && job.recovering : job.operation === expected);
        },
        ends() {
          idle();
          if (close) {
            close(false);
            state.activeModal = null;
          }
        },
        saved() {
          state.actionNotice = null;
          render();
          scheduleSyncPollIfNeeded();
        },
        failed(text) {
          state.actionNotice = { tone: 'err', text };
          render();
        },
      });
    }

    function savedLikes(card, acct) {
      const job = acct.likes_job;
      const actions = frame.el(doc, 'div', 'ss-act-row');
      if (job) {
        const progress = [['done', frame.formatCount(job.total - job.left)], ['total', frame.formatCount(job.total)]];
        const line = job.left
          ? t(job.recovering ? 'journal.window.sources.bluesky.likes.recovering' : 'journal.window.sources.bluesky.likes.moving', progress)
          : t(job.recovering ? 'journal.window.sources.bluesky.likes.back' : 'journal.window.sources.bluesky.likes.moved', counted(job.done));
        const detail = job.stalled ? '' : job.left ? t('journal.window.sources.bluesky.likes.retry')
          : job.skipped ? t('journal.window.sources.bluesky.likes.skipped', counted(job.skipped)) : '';
        // The progress count has no full stop, so the help that goes with it takes its own line.
        card.appendChild(frame.text(doc, 'p', 'ss-helper-note', job.left ? line : [line, detail].join(' ').trim(), { role: 'status' }));
        if (job.left && detail) card.appendChild(frame.text(doc, 'p', 'ss-helper-note', detail));
        if (job.stalled) {
          card.appendChild(frame.renderNotice(doc, { tone: 'err', text: t('journal.window.sources.bluesky.err.storage') }));
          const retry = frame.text(doc, 'button', 'ss-btn', t('journal.window.sources.selective.action.try.again'), { type: 'button' });
          retry.addEventListener('click', () => submitLikes(acct, { retry: job.operation }));
          card.appendChild(retry);
        }
        if (job.left) return;
        if (!job.recovering && job.done) {
          actions.appendChild(likeButton('undo', () => submitLikes(acct, { did: acct.did, operation: job.operation })));
          actions.appendChild(frame.text(doc, 'a', 'ss-btn', t('journal.window.sources.bluesky.likes.trash'), { href: '/app/settings#trash' }));
        }
      }
      if (acct.counts && acct.counts.like) actions.appendChild(likeButton('review', () => reviewLikes(acct)));
      if (actions.children.length) card.appendChild(actions);
    }

    function reviewLikes(acct) {
      if (state.busy) return;
      closeModal();
      const dates = frame.el(doc, 'div', 'ss-act-row');
      const all = likeButton('clear', () => {
        allPages = !allPages;
        exceptions.clear();
        draw();
      });
      all.setAttribute('data-action', 'likes-all');
      const list = frame.el(doc, 'div', 'bsky-likes-list');
      const nav = frame.el(doc, 'div', 'ss-act-row');
      const previous = likeButton('previous', () => loadPage(Math.max(0, offset - pageSize)));
      const next = likeButton('next', () => loadPage(offset + page.rows.length));
      const position = frame.el(doc, 'span', 'ss-helper-note', { role: 'status' });
      nav.appendChild(previous);
      nav.appendChild(position);
      nav.appendChild(next);
      const days = frame.el(doc, 'p', 'ss-helper-note');
      const nodes = [dates, all, list, nav, frame.text(doc, 'p', null, t('journal.window.sources.bluesky.likes.local')), days];
      if (acct.connected && !acct.paused && acct.selection && Array.isArray(acct.selection.kinds) && acct.selection.kinds.includes('like')) {
        nodes.push(frame.text(doc, 'p', 'ss-helper-note', t('journal.window.sources.bluesky.likes.future')));
      }
      const exceptions = new Set();
      let page = null;
      let offset = 0;
      let pageSize = 0;
      let allPages = false;
      let seq = 0;
      let ready = false;
      const modal = frame.openConfirmModal(doc, ctx, root, {
        id: 'bluesky-likes',
        title: t('journal.window.sources.bluesky.likes.title', [['account', accountLabel(acct)]]),
        bodyNodes: nodes,
        confirmLabel: t('journal.window.sources.bluesky.likes.move', counted(0)),
        danger: true,
        onCancel() { state.activeModal = null; },
        onConfirm(close) {
          if (!ready || !selected()) return;
          const choice = { start: page.start, end: page.end, all: allPages, exceptions: Array.from(exceptions) };
          return submitLikes(acct, { token: page.token, choice }, close, page.operation);
        },
      });
      state.activeModal = modal;
      const iso = (day) => day.slice(0, 4) + '-' + day.slice(4, 6) + '-' + day.slice(6);
      function dateField(key) {
        const label = frame.text(doc, 'label', 'ss-helper-note', t('journal.window.sources.bluesky.likes.' + key));
        const field = frame.el(doc, 'input', null, { type: 'date' });
        field.disabled = true;
        field.addEventListener('change', () => {
          allPages = false;
          exceptions.clear();
          loadPage(0);
        });
        label.appendChild(field);
        dates.appendChild(label);
        return field;
      }
      const from = dateField('from');
      const through = dateField('through');
      function selected() {
        return allPages ? page.end - page.start - exceptions.size : exceptions.size;
      }
      function updateCount() {
        const n = ready ? selected() : 0;
        modal.confirmBtn.disabled = !n;
        modal.confirmBtn.textContent = t('journal.window.sources.bluesky.likes.move', counted(n));
      }
      function draw() {
        const total = page.end - page.start;
        all.disabled = !total;
        all.textContent = allPages ? t('journal.window.sources.bluesky.likes.clear') : t('journal.window.sources.bluesky.likes.all', counted(total));
        previous.disabled = offset === 0;
        next.disabled = offset + page.rows.length >= total;
        position.textContent = total ? t('journal.window.sources.bluesky.likes.page', [
          ['first', frame.formatCount(offset + 1)], ['last', frame.formatCount(offset + page.rows.length)], ['total', frame.formatCount(total)],
        ]) : t('journal.window.sources.bluesky.likes.empty');
        list.textContent = '';
        list.scrollTop = 0;
        page.rows.forEach((row) => {
          const label = frame.el(doc, 'label', 'bsky-like');
          const input = frame.el(doc, 'input', null, { type: 'checkbox' });
          input.checked = allPages !== exceptions.has(row.index);
          input.addEventListener('change', () => {
            if (input.checked === allPages) exceptions.delete(row.index);
            else exceptions.add(row.index);
            updateCount();
          });
          label.appendChild(input);
          const time = row.time.slice(0, 2) + ':' + row.time.slice(2, 4) + ':' + row.time.slice(4, 6);
          const entry = frame.text(doc, 'span', null, iso(row.day) + ' · ' + time);
          entry.appendChild(frame.text(doc, 'small', null, row.target || t('journal.window.sources.bluesky.likes.unknown')));
          label.appendChild(entry);
          list.appendChild(label);
        });
        updateCount();
      }
      async function loadPage(at) {
        const request = ++seq;
        ready = false;
        updateCount();
        previous.disabled = next.disabled = all.disabled = true;
        list.textContent = '';
        const query = new URLSearchParams();
        if (page) {
          if (!from.value || !through.value || from.value > through.value) {
            position.textContent = t('journal.window.sources.bluesky.likes.dates');
            return;
          }
          query.set('token', page.token);
          query.set('from', from.value.replace(/-/g, ''));
          query.set('through', through.value.replace(/-/g, ''));
          query.set('offset', String(at));
        } else query.set('did', acct.did);
        position.textContent = t('journal.window.sources.bluesky.likes.loading');
        try {
          const data = await ctx.read(API_BASE + '/likes?' + query, { fresh: true });
          if (ended() || state.activeModal !== modal || request !== seq) return;
          if (!data || data.did !== acct.did || !Array.isArray(data.rows)) throw new Error('likes');
          if (!page) {
            from.value = iso(data.first);
            through.value = iso(data.last);
            from.disabled = through.disabled = false;
            pageSize = data.rows.length;
            days.textContent = t('journal.window.sources.bluesky.likes.days', counted(data.days));
          }
          page = data;
          offset = at;
          ready = true;
          draw();
        } catch (_) {
          if (request === seq) position.textContent = t('journal.window.sources.bluesky.likes.error');
        }
      }
      loadPage(0);
    }

    function openDisconnectModal(acct) {
      if (state.busy) return;
      closeModal();
      const label = accountLabel(acct);
      const done = (close) => {
        close(false);
        // The owner may have opened another since.
        if (state.activeModal && state.activeModal.close === close) state.activeModal = null;
      };
      const connectedCount = (state.accounts || []).filter((a) => a && a.connected).length;
      const safeKey = connectedCount > 1
        ? 'journal.window.sources.bluesky.disc.safe.many'
        : 'journal.window.sources.bluesky.disc.safe.one';
      const bodyNodes = [
        frame.text(doc, 'p', null, t(safeKey, [['account', label]])),
        frame.text(doc, 'p', null, t('journal.window.sources.bluesky.disc.changes', [['account', label]])),
        frame.text(doc, 'p', 'ss-helper-note', t('journal.window.sources.bluesky.disc.reopen')),
      ];
      state.activeModal = frame.openConfirmModal(doc, ctx, root, {
        id: 'bluesky-disconnect',
        title: t('journal.window.sources.bluesky.disc.title', [['account', label]]),
        bodyNodes,
        confirmLabel: t('journal.window.sources.bluesky.disc.confirm', [['account', label]]),
        cancelLabel: t('journal.window.sources.bluesky.disc.cancel'),
        danger: true,
        onConfirm: async (close) => {
          state.busy = true;
          await change({
            ends() {
              idle();
              done(close);
            },
            subject: 'bluesky disconnect ' + acct.did,
            kind: 'disconnect',
            path: '/disconnect',
            body: { did: acct.did },
            who: label,
            refused: [],
            shown(read) {
              const now = accountIn(read, acct.did);
              return !now || !now.connected;
            },
            saved(answer, { newest, stands }) {
              if (stands && state.editingDid === acct.did) state.editingDid = null;
              if (newest) {
                state.actionNotice = stands
                  ? { tone: 'ok', text: t('journal.window.sources.bluesky.disc.receipt', [['account', label]]) }
                  : null;
              }
              frame.notifyBadgesRefresh();
              render();
              scheduleSyncPollIfNeeded();
            },
            failed(text) {
              state.actionNotice = { tone: 'err', text };
              render();
            },
          });
        },
        onCancel: () => { state.activeModal = null; },
      });
    }

    // ---- Rendering helpers ----
    function createFold(foldId, summaryText, forceOpen) {
      if (forceOpen) state.openFolds.add(foldId);
      const fold = frame.el(doc, 'details', 'ss-fold', { 'data-fold-id': foldId });
      if (state.openFolds.has(foldId)) {
        fold.open = true;
        fold.setAttribute('open', '');
      }
      fold.addEventListener('toggle', () => {
        if (fold.open) state.openFolds.add(foldId);
        else state.openFolds.delete(foldId);
      });
      fold.appendChild(frame.text(doc, 'summary', null, summaryText));
      return fold;
    }

    function renderTrustDisclosure() {
      const box = frame.el(doc, 'div', 'bsky-trust-box');
      box.appendChild(frame.text(doc, 'p', 'bsky-trust-surface', t('journal.window.sources.bluesky.trust.surface')));
      const fold = createFold('trust', t('journal.window.sources.bluesky.trust.summary'));
      const body = frame.el(doc, 'div', 'ss-fold-body');
      const ul = frame.el(doc, 'ul', 'bsky-trust-list');
      ['b1', 'b2', 'b3', 'b4'].forEach((b) => {
        ul.appendChild(frame.text(doc, 'li', null, t('journal.window.sources.bluesky.trust.' + b)));
      });
      body.appendChild(ul);
      fold.appendChild(body);
      box.appendChild(fold);
      return box;
    }

    function renderConnectCard(isAdditional) {
      const card = frame.el(doc, 'section', 'bsky-panel', { 'data-section': 'connect' });
      const headingKey = isAdditional
        ? 'journal.window.sources.bluesky.connect.heading.another'
        : 'journal.window.sources.bluesky.connect.heading.first';
      card.appendChild(frame.text(doc, 'h2', null, t(headingKey)));
      if (isAdditional) {
        card.appendChild(frame.text(doc, 'p', 'ss-helper-note', t('journal.window.sources.bluesky.connect.another.note')));
      }
      if (state.connectError) {
        card.appendChild(frame.renderNotice(doc, { tone: 'err', text: state.connectError }));
      }
      const field = frame.el(doc, 'div', 'ss-field');
      const inputId = 'bsky-handle-input';
      field.appendChild(frame.text(doc, 'label', null, t('journal.window.sources.bluesky.connect.field.label'), { for: inputId }));
      const input = frame.el(doc, 'input', 'ss-input', {
        id: inputId,
        type: 'text',
        autocomplete: 'username',
        autocapitalize: 'none',
        spellcheck: 'false',
        placeholder: t('journal.window.sources.bluesky.connect.field.placeholder'),
        value: state.handleDraft,
      });
      input.value = state.handleDraft;
      input.addEventListener('input', () => { state.handleDraft = input.value; });
      input.addEventListener('keydown', (e) => {
        if (e.key === 'Enter') { e.preventDefault(); startSignIn(input.value); }
      });
      field.appendChild(input);
      field.appendChild(frame.text(doc, 'p', 'ss-helper-note', t('journal.window.sources.bluesky.connect.field.hint')));
      card.appendChild(field);

      const act = frame.el(doc, 'div', 'ss-act-row');
      const submitBtn = frame.text(doc, 'button', 'ss-btn pri', t('journal.window.sources.bluesky.connect.action'), {
        type: 'button',
        'data-action': 'start-signin',
      });
      if (state.busy) {
        submitBtn.disabled = true;
        submitBtn.setAttribute('disabled', 'disabled');
      }
      submitBtn.addEventListener('click', () => startSignIn(input.value));
      act.appendChild(submitBtn);
      if (isAdditional && state.showAddForm) {
        const cancelAdd = frame.text(doc, 'button', 'ss-btn', t('journal.window.sources.selective.action.cancel'), { type: 'button' });
        cancelAdd.addEventListener('click', () => {
          state.showAddForm = false;
          state.connectError = '';
          render();
        });
        act.appendChild(cancelAdd);
      }
      card.appendChild(act);
      return card;
    }

    function renderWaitingStep() {
      const attempt = state.pendingAttempt;
      const card = frame.el(doc, 'section', 'bsky-panel', { 'data-section': 'waiting' });
      card.appendChild(frame.text(doc, 'h2', null, t('journal.window.sources.bluesky.waiting.heading')));
      card.appendChild(frame.text(doc, 'p', null, t('journal.window.sources.bluesky.waiting.body', [['handle', attempt ? attempt.handle : '']])));

      const act = frame.el(doc, 'div', 'ss-act-row');
      if (attempt && attempt.authorizeUrl) {
        const openBtn = frame.text(doc, 'button', 'ss-btn pri', t('journal.window.sources.bluesky.waiting.open'), {
          type: 'button',
          'data-action': 'open-signin',
        });
        openBtn.addEventListener('click', () => {
          if (typeof attempt.openUrl === 'function') attempt.openUrl(attempt.authorizeUrl);
          else if (global.solstoneOutside && typeof global.solstoneOutside.openDelayed === 'function') global.solstoneOutside.openDelayed(attempt.authorizeUrl);
          else if (typeof global.open === 'function') global.open(attempt.authorizeUrl, '_blank', 'noopener,noreferrer');
        });
        act.appendChild(openBtn);
      }
      const cancelBtn = frame.text(doc, 'button', 'ss-btn', t('journal.window.sources.bluesky.waiting.cancel'), {
        type: 'button',
        'data-action': 'cancel-signin',
      });
      cancelBtn.addEventListener('click', () => cancelPendingSignIn(false));
      act.appendChild(cancelBtn);
      card.appendChild(act);

      const fold = createFold('waiting-fallback', t('journal.window.sources.bluesky.waiting.fallback.summary'), Boolean(state.pasteError));
      const foldBody = frame.el(doc, 'div', 'ss-fold-body');
      foldBody.appendChild(frame.text(doc, 'p', 'ss-fold-note', t('journal.window.sources.bluesky.waiting.fallback.body')));
      if (state.pasteError) {
        foldBody.appendChild(frame.renderNotice(doc, { tone: 'err', text: state.pasteError }));
      }
      const field = frame.el(doc, 'div', 'ss-field');
      const pasteId = 'bsky-redirect-paste';
      field.appendChild(frame.text(doc, 'label', null, t('journal.window.sources.bluesky.waiting.fallback.label'), { for: pasteId }));
      const pasteInput = frame.el(doc, 'input', 'ss-input', {
        id: pasteId,
        type: 'url',
        value: state.pasteDraft,
        placeholder: 'http://127.0.0.1/callback?state=...&code=...',
      });
      pasteInput.value = state.pasteDraft;
      pasteInput.addEventListener('input', () => { state.pasteDraft = pasteInput.value; });
      field.appendChild(pasteInput);
      foldBody.appendChild(field);

      const pasteAct = frame.el(doc, 'div', 'ss-act-row');
      const finishBtn = frame.text(doc, 'button', 'ss-btn', t('journal.window.sources.bluesky.waiting.fallback.submit'), {
        type: 'button',
        'data-action': 'submit-callback',
      });
      if (state.busy) {
        finishBtn.disabled = true;
        finishBtn.setAttribute('disabled', 'disabled');
      }
      finishBtn.addEventListener('click', () => {
        submitManualCallback(pasteInput.value);
      });
      pasteAct.appendChild(finishBtn);
      foldBody.appendChild(pasteAct);
      fold.appendChild(foldBody);
      card.appendChild(fold);
      return card;
    }

    function renderKindCheckboxes(selectedSet, countsObj, onToggle) {
      const wrap = frame.el(doc, 'div', 'bsky-kind-groups');
      const groups = [
        { headingKey: 'journal.window.sources.bluesky.confirm.group.writing', kinds: WRITING_KINDS, reaction: false },
        { headingKey: 'journal.window.sources.bluesky.confirm.group.reactions', kinds: REACTION_KINDS, reaction: true },
      ];
      groups.forEach((group) => {
        wrap.appendChild(frame.text(doc, 'h3', 'bsky-group-head', t(group.headingKey)));
        const list = frame.el(doc, 'div', 'ss-choice-list');
        group.kinds.forEach((kind) => {
          const checked = selectedSet.has(kind);
          const row = frame.el(doc, 'label', checked ? 'ss-choice-row sel' : 'ss-choice-row', { 'data-kind': kind });
          const left = frame.el(doc, 'span', 'ss-choice-row-l');
          const input = frame.el(doc, 'input', null, { type: 'checkbox', name: 'bsky-kind', value: kind });
          input.checked = checked;
          if (checked) input.setAttribute('checked', 'checked');
          input.addEventListener('change', () => onToggle(kind, input.checked));
          left.appendChild(input);

          const titleWrap = frame.el(doc, 'span', null);
          titleWrap.appendChild(frame.text(doc, 'span', 'ss-choice-row-t', t('journal.window.sources.bluesky.kind.' + kind)));
          if (group.reaction) {
            titleWrap.appendChild(frame.text(doc, 'span', 'ss-choice-row-d', t('journal.window.sources.bluesky.kind.reaction.note')));
          }
          left.appendChild(titleWrap);
          row.appendChild(left);

          if (countsObj !== null) {
            const right = frame.el(doc, 'span', 'ss-choice-row-r');
            const val = countsObj && typeof countsObj[kind] === 'number' ? countsObj[kind] : null;
            const countText = val !== null
              ? t('journal.window.sources.bluesky.confirm.count.found', [['count', frame.formatCount(val)]])
              : t('journal.window.sources.bluesky.confirm.count.unknown');
            right.appendChild(frame.text(doc, 'span', 'ss-choice-sub-tag', countText));
            row.appendChild(right);
          }
          list.appendChild(row);
        });
        wrap.appendChild(list);
      });
      return wrap;
    }

    function renderUnsupportedFold(list) {
      if (!Array.isArray(list) || list.length === 0) return null;
      const fold = createFold(
        'confirm-unsupported',
        t('journal.window.sources.bluesky.confirm.unsupported.summary', [['count', frame.formatCount(list.length)]]),
      );
      const body = frame.el(doc, 'div', 'ss-fold-body');
      body.appendChild(frame.text(doc, 'p', 'ss-fold-note', t('journal.window.sources.bluesky.confirm.unsupported.body')));
      const ul = frame.el(doc, 'ul', 'ss-reason-list bsky-unsupported-list');
      list.forEach((entry) => {
        const li = frame.el(doc, 'li', null);
        const name = typeof entry === 'string' ? entry : (entry && entry.collection) || '';
        li.appendChild(frame.text(doc, 'code', null, name));
        if (entry && typeof entry.count === 'number') {
          li.appendChild(frame.text(doc, 'b', null, frame.formatCount(entry.count)));
        }
        ul.appendChild(li);
      });
      body.appendChild(ul);
      fold.appendChild(body);
      return fold;
    }

    function renderStatusGloss() {
      const p = frame.el(doc, 'p', 'ss-helper-note');
      p.replaceChildren(...global.JournalI18n.renderMarkup('journal.window.sources.bluesky.prog.separate', [], {
        elements: { status: frame.link(doc, 'ss-inline-link', '', HEALTH_HREF) },
      }));
      return p;
    }

    function renderConfirmStep() {
      const v = state.verified;
      const wrap = frame.el(doc, 'div', 'bsky-confirm-wrap', { 'data-section': 'confirm' });

      const verifiedBanner = frame.renderNotice(doc, {
        tone: 'ok',
        children: [
          frame.text(doc, 'strong', 'bsky-notice-title', t('journal.window.sources.bluesky.confirm.verified.heading')),
          frame.text(doc, 'span', null, t('journal.window.sources.bluesky.confirm.verified.note')),
        ],
      });
      wrap.appendChild(verifiedBanner);

      if (v.already_connected) {
        wrap.appendChild(frame.renderNotice(doc, {
          tone: '',
          text: t('journal.window.sources.bluesky.err.already', [['account', accountLabel(v)]]),
        }));
      }

      // Variant A: single unified confirmation card
      const card = frame.el(doc, 'section', 'bsky-panel bsky-unified-confirm');
      card.appendChild(frame.renderFactsList(doc, [
        { key: 'account', label: t('journal.window.sources.bluesky.confirm.fact.account'), value: accountLabel(v) },
        { key: 'host', label: t('journal.window.sources.bluesky.confirm.fact.host'), value: v.pds || '' },
        { key: 'did', label: t('journal.window.sources.bluesky.confirm.fact.did'), value: v.did || '' },
        { key: 'signin', label: t('journal.window.sources.bluesky.confirm.fact.signin'), value: t('journal.window.sources.bluesky.confirm.fact.signin.val') },
      ]));

      const kindsSec = frame.el(doc, 'div', 'bsky-confirm-block');
      kindsSec.appendChild(frame.text(doc, 'h2', null, t('journal.window.sources.bluesky.confirm.kinds.heading')));
      kindsSec.appendChild(renderKindCheckboxes(state.chosenKinds, v.counts || {}, (kind, on) => {
        if (on) state.chosenKinds.add(kind);
        else state.chosenKinds.delete(kind);
        state.kindsError = state.chosenKinds.size === 0;
        saveConfirmDraft(state.pendingAttempt && state.pendingAttempt.id, state.chosenKinds, state.chosenRange);
        render();
      }));
      kindsSec.appendChild(frame.text(doc, 'p', 'ss-helper-note', t('journal.window.sources.bluesky.confirm.zero.note')));
      if (state.kindsError || state.chosenKinds.size === 0) {
        kindsSec.appendChild(frame.renderNotice(doc, {
          tone: 'err',
          text: t('journal.window.sources.bluesky.confirm.kinds.err'),
        }));
      }
      const unsupFold = renderUnsupportedFold(v.unsupported_collections);
      if (unsupFold) kindsSec.appendChild(unsupFold);
      card.appendChild(kindsSec);

      const rangeSec = frame.el(doc, 'div', 'bsky-confirm-block');
      const rangeOptions = RANGE_ORDER.map((r) => ({
        value: r,
        label: rangeLabelFor(r, frame),
        subLabel: r === 'all'
          ? t('journal.window.sources.bluesky.confirm.range.all.sub')
          : r === 'future'
            ? t('journal.window.sources.bluesky.confirm.range.future.sub')
            : '',
      }));
      rangeSec.appendChild(frame.renderRangeChooser(doc, {
        heading: t('journal.window.sources.bluesky.confirm.range.heading'),
        name: 'bsky-confirm-range',
        selected: state.chosenRange,
        options: rangeOptions,
        helperNote: t('journal.window.sources.bluesky.confirm.host.limit'),
        onChange: (val) => {
          state.chosenRange = val;
          saveConfirmDraft(state.pendingAttempt && state.pendingAttempt.id, state.chosenKinds, state.chosenRange);
          render();
        },
      }));
      card.appendChild(rangeSec);

      // 3-unit processing estimate band (zero money)
      const est = v.estimate;
      const allFourChecked = KIND_ORDER.every((k) => state.chosenKinds.has(k));
      const estMatchesChoice = est && typeof est.segments === 'number' && state.chosenRange === 'all' && allFourChecked;
      if (state.chosenRange === 'future') {
        card.appendChild(frame.renderEstimateBand(doc, {
          heading: t('journal.window.sources.bluesky.confirm.est.heading'),
          isZero: true,
          zeroLine: t('journal.window.sources.bluesky.confirm.range.future.sub'),
        }));
      } else if (estMatchesChoice) {
        card.appendChild(frame.renderEstimateBand(doc, {
          heading: t('journal.window.sources.bluesky.confirm.est.heading'),
          isZero: false,
          units: [
            t('journal.window.sources.bluesky.confirm.est.segment.count', counted(est.segments)),
            t('journal.window.sources.selective.estimate.days', counted(est.days || 0)),
            t('journal.window.sources.bluesky.confirm.est.thought.count', counted(est.thoughts || 0)),
          ],
          glossNodes: [frame.text(doc, 'p', 'ss-helper-note', t('journal.window.sources.bluesky.confirm.est.gloss'))],
        }));
      } else {
        card.appendChild(frame.renderEstimateBand(doc, {
          heading: t('journal.window.sources.bluesky.confirm.est.heading'),
          isZero: true,
          zeroLine: t('journal.window.sources.bluesky.confirm.est.unknown.title'),
          glossNodes: [frame.text(doc, 'p', 'ss-helper-note', t('journal.window.sources.bluesky.confirm.est.unknown.gloss'))],
        }));
      }

      // Compute confirm button copy
      const selectedCountsKnown = state.chosenRange === 'all'
        && v.counts
        && KIND_ORDER.filter((k) => state.chosenKinds.has(k)).every((k) => typeof v.counts[k] === 'number');
      let confirmLabel;
      if (state.chosenRange === 'future') {
        confirmLabel = t('journal.window.sources.bluesky.confirm.action.future');
      } else if (selectedCountsKnown && state.chosenKinds.size > 0) {
        const sum = KIND_ORDER
          .filter((k) => state.chosenKinds.has(k))
          .reduce((acc, k) => acc + Number(v.counts[k] || 0), 0);
        confirmLabel = t('journal.window.sources.bluesky.confirm.action.item.count', counted(sum));
      } else {
        confirmLabel = t('journal.window.sources.bluesky.confirm.action.history');
      }

      const act = frame.el(doc, 'div', 'ss-act-row');
      const confirmBtn = frame.text(doc, 'button', 'ss-btn pri', confirmLabel, {
        type: 'button',
        'data-action': 'confirm-account',
      });
      if (state.busy || state.chosenKinds.size === 0) {
        confirmBtn.disabled = true;
        confirmBtn.setAttribute('disabled', 'disabled');
      }
      confirmBtn.addEventListener('click', () => confirmVerifiedAccount());
      act.appendChild(confirmBtn);

      const cancelBtn = frame.text(doc, 'button', 'ss-btn', t('journal.window.sources.bluesky.confirm.action.cancel'), {
        type: 'button',
        'data-action': 'cancel-confirm',
      });
      if (state.busy) {
        cancelBtn.disabled = true;
        cancelBtn.setAttribute('disabled', 'disabled');
      }
      cancelBtn.addEventListener('click', () => cancelPendingSignIn(true));
      act.appendChild(cancelBtn);
      card.appendChild(act);

      wrap.appendChild(card);
      return wrap;
    }

    function renderAccountCard(acct) {
      const card = frame.el(doc, 'article', 'bsky-panel bsky-account-card', {
        'data-did': acct.did || '',
        'data-phase': acct.phase || '',
      });
      const label = accountLabel(acct);
      const pillState = !acct.connected ? 'off' : acct.state || 'on';

      const head = frame.el(doc, 'div', 'ss-detail-head');
      const left = frame.el(doc, 'div', 'ss-detail-head-l');
      left.appendChild(frame.text(doc, 'h2', null, label));
      if (acct.pds) {
        left.appendChild(frame.text(doc, 'span', 'ss-detail-sub', acct.pds));
      }
      head.appendChild(left);
      head.appendChild(frame.renderStatePill(doc, pillState));
      card.appendChild(head);

      const counts = acct.counts || {};
      const errCode = acct.error && acct.error.code ? String(acct.error.code) : '';

      // Phase-specific status notices & progress
      const isStorageAttn = errCode === 'storage';
      const isHostAttn = errCode === 'pds_unreachable'
        || errCode === 'offline'
        || errCode === 'unreadable_records'
        || errCode === 'host_migration_failed';
      if (!acct.connected || acct.phase === 'disconnected') {
        card.appendChild(frame.renderNotice(doc, { tone: '', text: t('journal.window.sources.bluesky.row.off') }));
      } else if (acct.phase === 'needs_attention') {
        let attnText;
        if (isStorageAttn) {
          attnText = t('journal.window.sources.bluesky.state.attn.storage', [['account', label]]);
        } else if (isHostAttn) {
          attnText = t('journal.window.sources.bluesky.state.attn.host', [['pds', acct.pds || label]]);
        } else {
          attnText = t('journal.window.sources.bluesky.state.attn.account', [['account', label]]);
        }
        card.appendChild(frame.renderNotice(doc, { tone: 'err', text: attnText }));
      } else if (acct.phase === 'paused' || acct.paused) {
        card.appendChild(frame.renderNotice(doc, { tone: '', text: t('journal.window.sources.bluesky.state.paused') }));
      } else if (acct.phase === 'retrying') {
        let retryText;
        if (errCode === 'rate_limited') {
          const when = acct.retry_after
            ? (typeof frame.formatRetryTime === 'function'
              ? frame.formatRetryTime(acct.retry_after, nowFn(), timeZone)
              : frame.formatShortDate(acct.retry_after, timeZone))
            : '';
          retryText = when
            ? t('journal.window.sources.bluesky.state.ratelimit', [['when', when]])
            : t('journal.window.sources.bluesky.state.ratelimit.plain');
        } else {
          retryText = t('journal.window.sources.bluesky.state.offline', [['pds', acct.pds || label]]);
        }
        card.appendChild(frame.renderNotice(doc, { tone: '', text: retryText }));
      } else if (acct.phase === 'syncing' || (acct.progress && acct.progress.active)) {
        const prog = acct.progress || {};
        const fetched = Number(prog.fetched || totalItemCount(counts));
        const target = typeof prog.target === 'number' && prog.target > 0 ? prog.target : null;
        const colKind = mapCollectionKind(prog.collection);
        const colLabel = colKind ? ' · ' + t('journal.window.sources.bluesky.prog.col.' + colKind) : '';
        const headline = target !== null
          ? t('journal.window.sources.bluesky.prog.of.count', [
            ['quantity', global.JournalI18n.cardinalQuantity(target)],
            ['fetched', frame.formatCount(fetched)], ['target', frame.formatCount(target)],
          ]) + colLabel
          : t('journal.window.sources.bluesky.prog.open', [['fetched', frame.formatCount(fetched)]]) + colLabel;
        card.appendChild(frame.renderProgress(doc, {
          value: target !== null ? fetched : 1,
          max: target !== null ? target : 3,
          label: headline,
        }));
        card.appendChild(renderStatusGloss());
      } else if (acct.phase === 'empty') {
        card.appendChild(frame.renderNotice(doc, { tone: 'ok', text: t('journal.window.sources.bluesky.state.empty') }));
      } else if (acct.phase === 'partial') {
        card.appendChild(frame.renderNotice(doc, { tone: '', text: t('journal.window.sources.bluesky.state.partial') }));
      }

      // Secondary partial-degradation counts (media pending / missing / unreadable)
      const extras = [];
      // Nothing is on its way, or tried again, while the account is paused.
      if (!acct.paused && Number(counts.media_pending || 0) > 0) {
        extras.push(t('journal.window.sources.bluesky.state.media.pending.count', counted(counts.media_pending)));
      }
      if (!acct.paused && Number(counts.media_failing || 0) > 0) {
        extras.push(t('journal.window.sources.bluesky.state.media.failing.count', counted(counts.media_failing)));
      }
      if (Number(counts.media_missing || 0) > 0) {
        extras.push(t('journal.window.sources.bluesky.state.media.missing.count', counted(counts.media_missing)));
      }
      if (Number(counts.unreadable || 0) > 0) {
        extras.push(t('journal.window.sources.bluesky.state.unreadable.count', counted(counts.unreadable)));
      }
      if (extras.length > 0 && acct.connected) {
        card.appendChild(frame.renderNotice(doc, { tone: '', text: extras.join(' ') }));
      }

      // Facts list
      const countsLine = t('journal.window.sources.bluesky.fact.counts', [
        ['posts', frame.formatCount(counts.post || 0)],
        ['articles', frame.formatCount(counts.article || 0)],
        ['reposts', frame.formatCount(counts.repost || 0)],
        ['likes', frame.formatCount(counts.like || 0)],
      ]);
      const lastCheck = acct.last_success
        ? frame.relativeTime(acct.last_success, nowFn(), timeZone)
        : t('journal.window.sources.bluesky.fact.last.check.none');
      const facts = [
        { key: 'counts', label: t('journal.window.sources.bluesky.fact.in.journal'), value: countsLine },
        { key: 'selection', label: t('journal.window.sources.bluesky.fact.bringing'), value: selectionSummary(acct.selection, frame, timeZone) },
        { key: 'last_check', label: t('journal.window.sources.bluesky.fact.last.check'), value: lastCheck },
      ];
      if (Number(counts.removed_by_owner || 0) > 0) {
        facts.push({
          key: 'removed',
          label: t('journal.window.sources.bluesky.fact.removed'),
          value: t('journal.window.sources.bluesky.fact.removed.count', counted(counts.removed_by_owner)),
        });
      }
      card.appendChild(frame.renderFactsList(doc, facts));
      savedLikes(card, acct);

      // Account details fold (DID + unsupported collections)
      const unsup = Array.isArray(acct.unsupported_collections) ? acct.unsupported_collections : [];
      const summaryText = unsup.length > 0
        ? t('journal.window.sources.bluesky.acct.details.with.unsupported', [['count', frame.formatCount(unsup.length)]])
        : t('journal.window.sources.bluesky.acct.details.summary');
      const detailsFold = createFold('acct-details:' + (acct.did || ''), summaryText);
      const detBody = frame.el(doc, 'div', 'ss-fold-body');
      const didP = frame.el(doc, 'p', 'ss-fold-note');
      didP.appendChild(frame.text(doc, 'code', null, acct.did || ''));
      didP.appendChild(doc.createTextNode(' · ' + t('journal.window.sources.bluesky.acct.did.note')));
      detBody.appendChild(didP);
      if (unsup.length > 0) {
        detBody.appendChild(frame.text(doc, 'p', 'ss-fold-note', t('journal.window.sources.bluesky.confirm.unsupported.body')));
        const ul = frame.el(doc, 'ul', 'ss-reason-list bsky-unsupported-list');
        unsup.forEach((item) => {
          const li = frame.el(doc, 'li', null);
          const col = typeof item === 'string' ? item : (item && item.collection) || '';
          li.appendChild(frame.text(doc, 'code', null, col));
          ul.appendChild(li);
        });
        detBody.appendChild(ul);
      }
      detailsFold.appendChild(detBody);
      card.appendChild(detailsFold);

      // Action buttons (primary recovery action first, destructive disconnect last)
      const act = frame.el(doc, 'div', 'ss-act-row');
      if (!acct.connected || acct.phase === 'disconnected') {
        const reconn = frame.text(doc, 'button', 'ss-btn pri', t('journal.window.sources.bluesky.action.reconnect'), {
          type: 'button',
          'data-action': 'reconnect',
        });
        reconn.addEventListener('click', () => {
          state.handleDraft = acct.handle || acct.did || '';
          state.showAddForm = true;
          state.connectError = '';
          render();
        });
        act.appendChild(reconn);
      } else {
        const needsVerify = acct.phase === 'needs_attention' && !isStorageAttn && !isHostAttn;
        if (needsVerify) {
          const verifyBtn = frame.text(doc, 'button', 'ss-btn pri', t('journal.window.sources.bluesky.action.verify'), {
            type: 'button',
            'data-action': 'verify-again',
          });
          verifyBtn.addEventListener('click', () => {
            state.handleDraft = acct.handle || acct.did || '';
            state.showAddForm = true;
            state.connectError = '';
            render();
          });
          act.appendChild(verifyBtn);
        }
        if (!acct.paused && acct.phase !== 'syncing') {
          const checkCls = acct.phase === 'needs_attention' && !needsVerify ? 'ss-btn pri' : 'ss-btn';
          const checkBtn = frame.text(doc, 'button', checkCls, t('journal.window.sources.bluesky.action.check'), {
            type: 'button',
            'data-action': 'check-now',
          });
          if (state.busy) { checkBtn.disabled = true; checkBtn.setAttribute('disabled', 'disabled'); }
          checkBtn.addEventListener('click', () => checkAccountNow(acct));
          act.appendChild(checkBtn);
        }
        if (!needsVerify) {
          const changeBtn = frame.text(doc, 'button', 'ss-btn', t('journal.window.sources.bluesky.action.change'), {
            type: 'button',
            'data-action': 'change-selection',
          });
          changeBtn.addEventListener('click', () => {
            if (state.editingDid === acct.did) {
              state.editingDid = null;
            } else {
              state.editingDid = acct.did;
              const existing = (acct.selection && Array.isArray(acct.selection.kinds)) ? acct.selection.kinds : KIND_ORDER;
              state.editKinds = new Set(existing);
              state.editRange = inferRangeFromSelection(acct.selection);
              state.editError = false;
            }
            render();
          });
          act.appendChild(changeBtn);

          const pauseBtn = frame.text(
            doc,
            'button',
            acct.paused ? 'ss-btn pri' : 'ss-btn',
            t(acct.paused ? 'journal.window.sources.bluesky.action.resume' : 'journal.window.sources.bluesky.action.pause'),
            { type: 'button', 'data-action': acct.paused ? 'resume' : 'pause' },
          );
          if (state.busy) { pauseBtn.disabled = true; pauseBtn.setAttribute('disabled', 'disabled'); }
          pauseBtn.addEventListener('click', () => togglePauseAccount(acct, !acct.paused));
          act.appendChild(pauseBtn);
        }
        const discBtn = frame.text(doc, 'button', 'ss-btn danger', t('journal.window.sources.selective.action.disconnect'), {
          type: 'button',
          'data-action': 'disconnect',
        });
        discBtn.addEventListener('click', () => openDisconnectModal(acct));
        act.appendChild(discBtn);
      }
      card.appendChild(act);

      // Inline widen/narrow selection editor
      if (state.editingDid === acct.did && acct.connected) {
        const panel = frame.el(doc, 'div', 'bsky-widen-panel', { 'data-section': 'widen' });
        panel.appendChild(frame.text(doc, 'h3', null, t('journal.window.sources.bluesky.action.change')));
        panel.appendChild(frame.text(doc, 'p', 'ss-helper-note', t('journal.window.sources.bluesky.widen.intro')));
        panel.appendChild(renderKindCheckboxes(state.editKinds, null, (kind, on) => {
          if (on) state.editKinds.add(kind);
          else state.editKinds.delete(kind);
          state.editError = state.editKinds.size === 0;
          render();
        }));
        if (state.editError || state.editKinds.size === 0) {
          panel.appendChild(frame.renderNotice(doc, { tone: 'err', text: t('journal.window.sources.bluesky.confirm.kinds.err') }));
        }
        panel.appendChild(frame.renderRangeChooser(doc, {
          heading: t('journal.window.sources.bluesky.confirm.range.heading'),
          name: 'bsky-edit-range-' + (acct.did || 'acct'),
          selected: state.editRange,
          options: RANGE_ORDER.map((r) => ({
            value: r,
            label: rangeLabelFor(r, frame),
            subLabel: r === 'future' ? t('journal.window.sources.bluesky.confirm.range.future.sub') : '',
          })),
          onChange: (val) => {
            state.editRange = val;
            render();
          },
        }));
        const wAct = frame.el(doc, 'div', 'ss-act-row');
        const saveBtn = frame.text(doc, 'button', 'ss-btn pri', t('journal.window.sources.bluesky.widen.save'), {
          type: 'button',
          'data-action': 'save-selection',
        });
        if (state.busy || state.editKinds.size === 0) {
          saveBtn.disabled = true;
          saveBtn.setAttribute('disabled', 'disabled');
        }
        saveBtn.addEventListener('click', () => saveAccountSelection(acct));
        const cancelBtn = frame.text(doc, 'button', 'ss-btn', t('journal.window.sources.bluesky.widen.cancel'), { type: 'button' });
        cancelBtn.addEventListener('click', () => {
          state.editingDid = null;
          render();
        });
        wAct.appendChild(saveBtn);
        wAct.appendChild(cancelBtn);
        panel.appendChild(wAct);
        card.appendChild(panel);
      }

      return card;
    }

    function setRoot(node) {
      const focusAgain = frame.holdFocus(doc, root);
      root.textContent = '';
      root.appendChild(node);
      // A question the owner has open stays open.
      if (state.activeModal) root.appendChild(state.activeModal.wrap);
      focusAgain();
    }

    function render() {
      if (ended()) return;
      const accounts = Array.isArray(state.accounts) ? state.accounts : [];
      const shellState = state.loadFailed ? 'unavailable' : pageStateFor(accounts, state.step);
      const shell = frame.renderDetailShell(doc, {
        title: t('journal.window.sources.bluesky.page.title'),
        state: shellState,
        lede: t('journal.window.sources.bluesky.page.lede'),
      });
      const body = shell.body;

      body.appendChild(renderTrustDisclosure());

      if (state.actionNotice) {
        body.appendChild(frame.renderNotice(doc, state.actionNotice));
      }

      if (state.loadFailed && state.accounts === null) {
        body.appendChild(frame.renderNotice(doc, { tone: 'err', text: t('journal.window.sources.bluesky.err.load') }));
        const retry = frame.text(doc, 'button', 'ss-btn', t('journal.window.sources.selective.action.try.again'), { type: 'button' });
        retry.addEventListener('click', () => { state.loadFailed = false; fetchAccounts(false); });
        body.appendChild(retry);
        setRoot(shell.card);
        return;
      }

      if (state.step === 'waiting') {
        body.appendChild(renderWaitingStep());
        setRoot(shell.card);
        return;
      }

      if (state.step === 'confirm' && state.verified) {
        body.appendChild(renderConfirmStep());
        setRoot(shell.card);
        return;
      }

      if (accounts.length === 0) {
        body.appendChild(renderConnectCard(false));
      } else {
        accounts.forEach((acct) => body.appendChild(renderAccountCard(acct)));
        if (state.showAddForm) {
          body.appendChild(renderConnectCard(true));
        } else {
          const addCard = frame.el(doc, 'section', 'bsky-panel bsky-add-another');
          addCard.appendChild(frame.text(doc, 'h2', null, t('journal.window.sources.bluesky.connect.heading.another')));
          addCard.appendChild(frame.text(doc, 'p', 'ss-helper-note', t('journal.window.sources.bluesky.connect.another.note')));
          const act = frame.el(doc, 'div', 'ss-act-row');
          const addBtn = frame.text(doc, 'button', 'ss-btn', t('journal.window.sources.bluesky.connect.heading.another'), {
            type: 'button',
            'data-action': 'show-add-another',
          });
          addBtn.addEventListener('click', () => {
            state.showAddForm = true;
            state.connectError = '';
            render();
          });
          act.appendChild(addBtn);
          addCard.appendChild(act);
          body.appendChild(addCard);
        }

        const foot = frame.el(doc, 'div', 'bsky-boundary-foot');
        foot.appendChild(frame.text(doc, 'p', 'ss-helper-note', t('journal.window.sources.bluesky.footer.edits')));
        foot.appendChild(frame.text(doc, 'p', 'ss-helper-note', t('journal.window.sources.bluesky.footer.trash')));
        body.appendChild(foot);
      }

      setRoot(shell.card);
    }

    // An address the owner typed is still there after a lock, and so is one the
    // journal was never sent: the owner's next press sends it.
    ctx.on(global, 'sol-dashboard-pin-needed', () => {
      if (state.pendingAttempt && !state.pendingAttempt.unsent) state.pendingAttempt.callbackUrl = '';
    });

    // One read, which starts the poll again: a poll reads on return by itself.
    ctx.onReturn(async () => {
      if (state.busy) return;
      stopPoll('stopSyncPoll');
      if (await changes.lookAgain()) await fetchAccounts(true);
    });

    fetchAccounts(false);

    return {
      dispose() {
        stopAllPolls();
        closeModal();
        forgetCallback();
        if (state.brokerAbort) {
          try { state.brokerAbort.abort(); } catch (_) {}
          state.brokerAbort = null;
        }
      },
    };
  }

  const blueskyApi = { mount };
  if (global.SolSelectiveSync && typeof global.SolSelectiveSync.registerDetail === 'function') {
    global.SolSelectiveSync.registerDetail('bluesky', blueskyApi);
  }
  if (typeof module !== 'undefined' && module.exports) module.exports = blueskyApi;
  global.SolBlueskySource = blueskyApi;
})(typeof window !== 'undefined' ? window : globalThis);
