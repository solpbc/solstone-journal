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
  const PREVIEW_MAX_POLLS = 8;
  const SIGNIN_TTL_MS = 600000;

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
    'app.bsky.feed.repost': 'repost',
    'app.bsky.feed.like': 'like',
  });

  function t(key, args) {
    return global.JournalI18n.render(key, args || []);
  }

  function parseJsonSafe(res) {
    if (!res || typeof res.json !== 'function') return Promise.resolve(null);
    return res.json().catch(() => null);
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
    return kindNames.length > 0 ? rangePart + ' · ' + kindNames.join(', ') : rangePart;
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
    const timeZone = ctx.timeZone || Intl.DateTimeFormat().resolvedOptions().timeZone;

    const state = {
      accounts: null,
      loadFailed: false,
      reported: false,
      busy: false,
      step: 'list', // 'list' | 'waiting' | 'confirm'
      showAddForm: false,
      handleDraft: '',
      connectError: '',
      actionNotice: null, // { tone, text }
      pendingAttempt: null, // { id, handle, authorizeUrl, expectedState, redirectUri, startedAt }
      brokerAbort: null,
      pasteDraft: '',
      pasteError: '',
      verified: null,
      previewPolls: 0,
      previewSettled: false,
      chosenKinds: new Set(KIND_ORDER),
      chosenRange: 'all',
      kindsError: false,
      editingDid: null,
      editKinds: new Set(KIND_ORDER),
      editRange: 'all',
      editError: false,
      syncPollTimer: 0,
      signinPollTimer: 0,
      previewPollTimer: 0,
      activeModal: null,
      openFolds: new Set(),
      accountsSnapshot: '',
    };

    function reportReady(kind) {
      if (state.reported || typeof ctx.ready !== 'function') return;
      state.reported = true;
      ctx.ready(kind);
    }

    function clearTimer(field) {
      if (state[field]) {
        ctx.clearTimeout(state[field]);
        state[field] = 0;
      }
    }

    function clearAllTimers() {
      clearTimer('syncPollTimer');
      clearTimer('signinPollTimer');
      clearTimer('previewPollTimer');
    }

    function closeModal() {
      if (state.activeModal) {
        state.activeModal.close(false);
        state.activeModal = null;
      }
    }

    async function apiRequest(path, method, bodyObj) {
      const init = { method: method || 'GET', credentials: 'same-origin' };
      if (!method || method === 'GET') init.cache = 'no-store';
      if (bodyObj !== undefined) {
        init.headers = { 'Content-Type': 'application/json' };
        init.body = JSON.stringify(bodyObj);
      }
      try {
        const res = await ctx.fetch(API_BASE + path, init);
        if (ended()) return null;
        const body = await parseJsonSafe(res);
        if (ended()) return null;
        return { ok: !!(res && res.ok), status: res ? res.status : 0, body };
      } catch (_) {
        if (ended()) return null;
        return { ok: false, status: 0, body: null };
      }
    }

    function scheduleSyncPollIfNeeded() {
      clearTimer('syncPollTimer');
      if (ended() || !Array.isArray(state.accounts)) return;
      const anySyncing = state.accounts.some((a) => a && a.connected && (a.phase === 'syncing' || (a.progress && a.progress.active)));
      if (anySyncing && doc.visibilityState !== 'hidden') {
        state.syncPollTimer = ctx.setTimeout(() => {
          state.syncPollTimer = 0;
          fetchAccounts(true);
        }, POLL_SYNC_MS);
      }
    }

    function schedulePreviewPollIfNeeded() {
      clearTimer('previewPollTimer');
      if (ended() || state.step !== 'confirm' || !state.verified || !state.pendingAttempt) return;
      if (previewSettledFor(state.verified) || state.previewPolls >= PREVIEW_MAX_POLLS) {
        state.previewSettled = true;
        return;
      }
      if (doc.visibilityState === 'hidden') return;
      const attemptId = state.pendingAttempt.id;
      const delay = POLL_SIGNIN_MS + Math.min(state.previewPolls * 300, 1500);
      state.previewPollTimer = ctx.setTimeout(async () => {
        state.previewPollTimer = 0;
        if (ended() || state.step !== 'confirm' || !state.pendingAttempt || state.pendingAttempt.id !== attemptId) return;
        state.previewPolls += 1;
        const res = await apiRequest('/signin/' + encodeURIComponent(attemptId), 'GET');
        if (!res || ended() || state.step !== 'confirm' || !state.pendingAttempt || state.pendingAttempt.id !== attemptId) return;
        if (res.ok && res.body && res.body.state === 'signed_in') {
          const changed = previewSnapshotKey(state.verified) !== previewSnapshotKey(res.body);
          state.verified = res.body;
          if (previewSettledFor(res.body) || state.previewPolls >= PREVIEW_MAX_POLLS) {
            state.previewSettled = true;
          }
          if (changed) render();
          schedulePreviewPollIfNeeded();
        } else if (res.body && res.body.state === 'expired') {
          state.previewSettled = true;
          clearConfirmDraft(attemptId);
          state.openFolds.delete('confirm-unsupported');
          state.step = 'list';
          state.verified = null;
          state.pendingAttempt = null;
          state.connectError = t('journal.window.sources.bluesky.err.expired');
          render();
        } else {
          schedulePreviewPollIfNeeded();
        }
      }, delay);
    }

    function scheduleSigninPoll() {
      clearTimer('signinPollTimer');
      if (ended() || state.step !== 'waiting' || !state.pendingAttempt || doc.visibilityState === 'hidden') return;
      const attempt = state.pendingAttempt;
      if (nowFn() - attempt.startedAt > SIGNIN_TTL_MS) {
        state.step = 'list';
        state.pendingAttempt = null;
        state.connectError = t('journal.window.sources.bluesky.err.expired');
        render();
        return;
      }
      state.signinPollTimer = ctx.setTimeout(async () => {
        state.signinPollTimer = 0;
        if (ended() || state.step !== 'waiting' || !state.pendingAttempt || state.pendingAttempt.id !== attempt.id) return;
        const res = await apiRequest('/signin/' + encodeURIComponent(attempt.id), 'GET');
        if (!res || ended() || state.step !== 'waiting' || !state.pendingAttempt || state.pendingAttempt.id !== attempt.id) return;
        if (res.ok && res.body) {
          handleAttemptProgress(res.body, attempt);
        } else {
          scheduleSigninPoll();
        }
      }, POLL_SIGNIN_MS);
    }

    function enterVerifiedStep(body) {
      clearTimer('signinPollTimer');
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
      state.previewSettled = previewSettledFor(body);
      render();
      schedulePreviewPollIfNeeded();
    }

    function handleAttemptProgress(body, attempt) {
      if (!body) {
        scheduleSigninPoll();
        return;
      }
      if (body.state === 'signed_in') {
        enterVerifiedStep(body);
        return;
      }
      if (body.state === 'failed') {
        clearTimer('signinPollTimer');
        state.step = 'list';
        state.pendingAttempt = null;
        state.connectError = errorMessageFor(body.error_code || body.error, attempt.handle);
        render();
        return;
      }
      if (body.state === 'expired') {
        clearTimer('signinPollTimer');
        state.step = 'list';
        state.pendingAttempt = null;
        state.connectError = t('journal.window.sources.bluesky.err.expired');
        render();
        return;
      }
      scheduleSigninPoll();
    }

    async function fetchAccounts(isPoll) {
      const res = await apiRequest('', 'GET');
      if (!res || ended()) return;
      if (res.ok && res.body && Array.isArray(res.body.accounts)) {
        const nextSnapshot = JSON.stringify(res.body.accounts);
        const accountsChanged = nextSnapshot !== state.accountsSnapshot;
        state.accountsSnapshot = nextSnapshot;
        state.accounts = res.body.accounts;
        state.loadFailed = false;
        const pending = res.body.pending_setup && typeof res.body.pending_setup === 'object'
          ? res.body.pending_setup
          : null;
        reportReady(state.accounts.length > 0 || Boolean(pending) ? 'content' : 'empty');
        if (!isPoll && state.step === 'list' && pending && pending.attempt_id) {
          if (pending.state === 'signed_in') {
            state.pendingAttempt = {
              id: pending.attempt_id,
              handle: pending.handle || pending.did || '',
              startedAt: nowFn(),
            };
            enterVerifiedStep(pending);
            scheduleSyncPollIfNeeded();
            return;
          }
          if (pending.state === 'pending') {
            state.pendingAttempt = {
              id: pending.attempt_id,
              handle: pending.handle || '',
              authorizeUrl: pending.authorize_url || '',
              expectedState: pending.expected_state || '',
              redirectUri: pending.redirect_uri || '',
              startedAt: nowFn(),
            };
            state.step = 'waiting';
            render();
            scheduleSigninPoll();
            scheduleSyncPollIfNeeded();
            return;
          }
        }
        if (!isPoll || (state.step === 'list' && accountsChanged)) render();
        scheduleSyncPollIfNeeded();
      } else {
        if (!isPoll) {
          state.loadFailed = true;
          reportReady('error');
          render();
        }
      }
    }

    async function cancelPendingSignIn(silent) {
      const attempt = state.pendingAttempt;
      const wasConfirm = state.step === 'confirm' && Boolean(attempt && attempt.id);
      clearTimer('signinPollTimer');
      clearTimer('previewPollTimer');
      if (state.brokerAbort) {
        const ab = state.brokerAbort;
        state.brokerAbort = null;
        try { ab.abort(); } catch (_) {}
      }
      if (wasConfirm) {
        state.busy = true;
        state.actionNotice = null;
        render();
        const res = await apiRequest('/signin/' + encodeURIComponent(attempt.id), 'DELETE');
        if (ended()) return;
        state.busy = false;
        if (!res || (!res.ok && res.status !== 410)) {
          const code = (res && res.body && (res.body.error_code || res.body.error)) || 'network';
          state.actionNotice = { tone: 'err', text: errorMessageFor(code, attempt.handle) };
          render();
          schedulePreviewPollIfNeeded();
          return;
        }
      }
      if (attempt && attempt.id) clearConfirmDraft(attempt.id);
      state.openFolds.delete('confirm-unsupported');
      state.openFolds.delete('waiting-fallback');
      state.pendingAttempt = null;
      state.verified = null;
      state.step = 'list';
      state.pasteDraft = '';
      state.pasteError = '';
      if (!wasConfirm && attempt && attempt.id) {
        await apiRequest('/signin/' + encodeURIComponent(attempt.id), 'DELETE').catch(() => {});
      }
      if (ended()) return;
      if (!silent) {
        state.connectError = t('journal.window.sources.bluesky.err.canceled');
      }
      frame.notifyBadgesRefresh();
      render();
    }

    async function startSignIn(rawInput) {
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
        state.brokerAbort = controller;
        let currentAttemptId = null;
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
              const payload = redirectUri ? { handle, redirect_uri: redirectUri } : { handle };
              const res = await apiRequest('/signin', 'POST', payload);
              if (!res || !res.ok || !res.body || !res.body.attempt_id) {
                const code = (res && res.body && (res.body.error_code || res.body.error)) || 'network';
                const err = new Error(code);
                err.code = code;
                throw err;
              }
              currentAttemptId = res.body.attempt_id;
              state.busy = false;
              state.step = 'waiting';
              state.pendingAttempt = {
                id: res.body.attempt_id,
                handle,
                authorizeUrl: res.body.authorize_url,
                expectedState: res.body.expected_state,
                redirectUri: res.body.redirect_uri,
                startedAt: nowFn(),
              };
              render();
              return {
                attemptId: res.body.attempt_id,
                authorizeUrl: res.body.authorize_url,
                expectedState: res.body.expected_state,
                redirectUri: res.body.redirect_uri,
              };
            },
            finish: async ({ attemptId, callbackUrl }) => {
              const res = await apiRequest('/callback', 'POST', {
                attempt_id: attemptId,
                callback_url: callbackUrl,
              });
              if (!res || !res.ok || !res.body) {
                const code = (res && res.body && (res.body.error_code || res.body.error)) || 'callback';
                const err = new Error(code);
                err.code = code;
                throw err;
              }
              if (res.body.state === 'signed_in') {
                enterVerifiedStep(res.body);
                return res.body;
              }
              if (res.body.state === 'failed') {
                const code = res.body.error_code || res.body.error || 'callback';
                const err = new Error(code);
                err.code = code;
                throw err;
              }
              return res.body;
            },
            onPasteFallback: ({ submitCallbackUrl, openUrl, authorizeUrl }) => new Promise((resolve) => {
              if (controller.signal.aborted) { resolve({ cancelled: true }); return; }
              controller.signal.addEventListener('abort', () => resolve({ cancelled: true }), { once: true });
              if (state.pendingAttempt) {
                state.pendingAttempt.openUrl = openUrl;
                state.pendingAttempt.authorizeUrl = authorizeUrl || state.pendingAttempt.authorizeUrl;
                state.pendingAttempt.submitCallbackUrl = async (url) => {
                  const res = await submitCallbackUrl(url);
                  resolve(res || {});
                };
              }
              scheduleSigninPoll();
              render();
            }),
          });
          if (ended()) return;
          state.brokerAbort = null;
          state.busy = false;
          if (state.step === 'confirm') return;
          if (currentAttemptId && state.step === 'waiting') {
            const check = await apiRequest('/signin/' + encodeURIComponent(currentAttemptId), 'GET');
            if (ended() || !state.pendingAttempt || state.pendingAttempt.id !== currentAttemptId) return;
            if (check && check.ok && check.body && check.body.state === 'signed_in') {
              enterVerifiedStep(check.body);
              return;
            }
            if (result && result.ok) {
              handleAttemptProgress(check && check.ok ? check.body : null, state.pendingAttempt);
              return;
            }
          }
          if (result && !result.ok && !controller.signal.aborted && result.outcome !== 'cancelled') {
            state.step = 'list';
            state.pendingAttempt = null;
            state.connectError = errorMessageFor(result.reason || result.outcome, handle);
            render();
          }
        } catch (err) {
          if (ended()) return;
          state.brokerAbort = null;
          state.busy = false;
          if (!controller.signal.aborted && state.step !== 'confirm') {
            state.step = 'list';
            state.pendingAttempt = null;
            state.connectError = errorMessageFor((err && (err.code || err.message)) || 'network', handle);
            render();
          }
        }
        return;
      }

      // Direct fallback when solstoneOAuthBroker is absent: backend binds loopback listener.
      const res = await apiRequest('/signin', 'POST', { handle });
      if (ended()) return;
      state.busy = false;
      if (!res || !res.ok || !res.body || !res.body.attempt_id) {
        const code = (res && res.body && (res.body.error_code || res.body.error)) || 'network';
        state.connectError = errorMessageFor(code, handle);
        render();
        return;
      }
      state.step = 'waiting';
      state.pendingAttempt = {
        id: res.body.attempt_id,
        handle,
        authorizeUrl: res.body.authorize_url,
        expectedState: res.body.expected_state,
        redirectUri: res.body.redirect_uri,
        startedAt: nowFn(),
      };
      if (typeof global.open === 'function' && res.body.authorize_url) {
        try { global.open(res.body.authorize_url, '_blank', 'noopener,noreferrer'); } catch (_) {}
      }
      render();
      scheduleSigninPoll();
    }

    async function submitManualCallback(urlText) {
      const attempt = state.pendingAttempt;
      if (!attempt || !attempt.id) return;
      const trimmed = String(urlText || '').trim();
      if (!trimmed) {
        state.pasteError = t('journal.window.sources.bluesky.err.callback');
        render();
        return;
      }
      state.pasteError = '';
      state.busy = true;
      render();
      const res = await apiRequest('/callback', 'POST', {
        attempt_id: attempt.id,
        callback_url: trimmed,
      });
      if (ended()) return;
      state.busy = false;
      if (!res || !res.ok || !res.body) {
        const code = (res && res.body && (res.body.error_code || res.body.error)) || 'callback';
        state.pasteError = errorMessageFor(code, attempt.handle);
        render();
        return;
      }
      if (res.body.state === 'signed_in') {
        enterVerifiedStep(res.body);
      } else if (res.body.state === 'failed') {
        state.pasteError = errorMessageFor(res.body.error_code || res.body.error, attempt.handle);
        render();
      } else {
        handleAttemptProgress(res.body, attempt);
      }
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
      render();
      const futureOnly = state.chosenRange === 'future';
      const since = futureOnly ? null : sinceForRange(state.chosenRange, nowFn());
      const res = await apiRequest('/confirm', 'POST', {
        attempt_id: state.pendingAttempt.id,
        selection: { kinds, since, future_only: futureOnly },
      });
      if (ended()) return;
      state.busy = false;
      clearTimer('previewPollTimer');
      if (!res || !res.ok || !res.body) {
        const code = (res && res.body && (res.body.error_code || res.body.error)) || 'network';
        if (code === 'expired' || code === 'proof_required') {
          clearConfirmDraft(state.pendingAttempt && state.pendingAttempt.id);
          state.openFolds.delete('confirm-unsupported');
          state.step = 'list';
          state.pendingAttempt = null;
          state.verified = null;
          state.connectError = errorMessageFor(code, state.handleDraft);
        } else {
          state.actionNotice = { tone: 'err', text: errorMessageFor(code, state.handleDraft) };
        }
        render();
        return;
      }
      clearConfirmDraft(state.pendingAttempt && state.pendingAttempt.id);
      state.openFolds.delete('confirm-unsupported');
      state.openFolds.delete('waiting-fallback');
      state.pendingAttempt = null;
      state.verified = null;
      state.step = 'list';
      state.showAddForm = false;
      state.handleDraft = '';
      if (Array.isArray(res.body.accounts)) {
        state.accounts = res.body.accounts;
        state.accountsSnapshot = JSON.stringify(res.body.accounts);
      }
      frame.notifyBadgesRefresh();
      render();
      scheduleSyncPollIfNeeded();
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
      render();
      const futureOnly = state.editRange === 'future';
      const since = futureOnly ? null : sinceForRange(state.editRange, nowFn());
      const res = await apiRequest('/selection', 'POST', {
        did: acct.did,
        selection: { kinds, since, future_only: futureOnly },
      });
      if (ended()) return;
      state.busy = false;
      if (res && res.ok && res.body && Array.isArray(res.body.accounts)) {
        state.accounts = res.body.accounts;
        state.accountsSnapshot = JSON.stringify(res.body.accounts);
        state.editingDid = null;
        frame.notifyBadgesRefresh();
        render();
        scheduleSyncPollIfNeeded();
      } else {
        const code = (res && res.body && (res.body.error_code || res.body.error)) || 'network';
        state.actionNotice = { tone: 'err', text: errorMessageFor(code, accountLabel(acct)) };
        render();
      }
    }

    async function checkAccountNow(acct) {
      state.busy = true;
      state.actionNotice = null;
      render();
      const res = await apiRequest('/sync', 'POST', { did: acct.did });
      if (ended()) return;
      state.busy = false;
      if (!res || !res.ok) {
        const code = (res && res.body && (res.body.error_code || res.body.error)) || 'network';
        state.actionNotice = { tone: 'err', text: errorMessageFor(code, accountLabel(acct)) };
        render();
        return;
      }
      if (res.body && res.body.accepted === false && res.body.phase === 'paused') {
        state.actionNotice = { tone: '', text: t('journal.window.sources.bluesky.state.paused') };
        render();
        return;
      }
      await fetchAccounts(false);
    }

    async function togglePauseAccount(acct, paused) {
      state.busy = true;
      state.actionNotice = null;
      render();
      const res = await apiRequest('/pause', 'POST', { did: acct.did, paused });
      if (ended()) return;
      state.busy = false;
      if (res && res.ok && res.body && Array.isArray(res.body.accounts)) {
        state.accounts = res.body.accounts;
        state.accountsSnapshot = JSON.stringify(res.body.accounts);
        frame.notifyBadgesRefresh();
        render();
        scheduleSyncPollIfNeeded();
      } else {
        state.actionNotice = { tone: 'err', text: t('journal.window.sources.bluesky.err.network') };
        render();
      }
    }

    function openDisconnectModal(acct) {
      closeModal();
      const label = accountLabel(acct);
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
          const res = await apiRequest('/disconnect', 'POST', { did: acct.did });
          if (ended()) return;
          close(false);
          state.activeModal = null;
          if (res && res.ok && res.body && Array.isArray(res.body.accounts)) {
            state.accounts = res.body.accounts;
            state.accountsSnapshot = JSON.stringify(res.body.accounts);
            if (state.editingDid === acct.did) state.editingDid = null;
            state.actionNotice = {
              tone: 'ok',
              text: t('journal.window.sources.bluesky.disc.receipt', [['account', label]]),
            };
            frame.notifyBadgesRefresh();
            render();
            scheduleSyncPollIfNeeded();
          } else {
            state.actionNotice = { tone: 'err', text: t('journal.window.sources.bluesky.err.network') };
            render();
          }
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
        if (attempt && typeof attempt.submitCallbackUrl === 'function') {
          attempt.submitCallbackUrl(pasteInput.value);
        } else {
          submitManualCallback(pasteInput.value);
        }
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

    function renderStatusGloss(beforeKey, afterKey) {
      const p = frame.el(doc, 'p', 'ss-helper-note');
      p.appendChild(doc.createTextNode(t(beforeKey).trimEnd() + ' '));
      p.appendChild(frame.link(doc, 'ss-inline-link', t('journal.window.sources.email.choose.estimate.gloss2.link'), HEALTH_HREF));
      p.appendChild(doc.createTextNode(afterKey ? t(afterKey) : '.'));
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
            t('journal.window.sources.bluesky.confirm.est.segments', [['count', frame.formatCount(est.segments)]]),
            t('journal.window.sources.bluesky.confirm.est.days', [['count', frame.formatCount(est.days || 0)]]),
            t('journal.window.sources.bluesky.confirm.est.thoughts', [['count', frame.formatCount(est.thoughts || 0)]]),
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
        confirmLabel = t('journal.window.sources.bluesky.confirm.action.count', [['count', frame.formatCount(sum)]]);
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
          ? t('journal.window.sources.bluesky.prog.known', [['fetched', frame.formatCount(fetched)], ['target', frame.formatCount(target)]]) + colLabel
          : t('journal.window.sources.bluesky.prog.open', [['fetched', frame.formatCount(fetched)]]) + colLabel;
        card.appendChild(frame.renderProgress(doc, {
          value: target !== null ? fetched : 1,
          max: target !== null ? target : 3,
          label: headline,
        }));
        card.appendChild(renderStatusGloss(
          'journal.window.sources.bluesky.prog.sep.before',
          'journal.window.sources.bluesky.prog.sep.after',
        ));
      } else if (acct.phase === 'empty') {
        card.appendChild(frame.renderNotice(doc, { tone: 'ok', text: t('journal.window.sources.bluesky.state.empty') }));
      } else if (acct.phase === 'partial') {
        card.appendChild(frame.renderNotice(doc, { tone: '', text: t('journal.window.sources.bluesky.state.partial') }));
      }

      // Secondary partial-degradation counts (media pending / missing / unreadable)
      const extras = [];
      if (Number(counts.media_pending || 0) > 0) {
        extras.push(t('journal.window.sources.bluesky.state.media.pending', [['count', frame.formatCount(counts.media_pending)]]));
      }
      if (Number(counts.media_missing || 0) > 0) {
        extras.push(t('journal.window.sources.bluesky.state.media.missing', [['count', frame.formatCount(counts.media_missing)]]));
      }
      if (Number(counts.unreadable || 0) > 0) {
        extras.push(t('journal.window.sources.bluesky.state.unreadable', [['count', frame.formatCount(counts.unreadable)]]));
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
          value: t('journal.window.sources.bluesky.fact.removed.val', [['count', frame.formatCount(counts.removed_by_owner)]]),
        });
      }
      card.appendChild(frame.renderFactsList(doc, facts));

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
      root.textContent = '';
      root.appendChild(node);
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

    let offVis = null;
    if (ctx && typeof ctx.on === 'function') {
      offVis = ctx.on(doc, 'visibilitychange', () => {
        if (doc.visibilityState === 'hidden') {
          clearAllTimers();
        } else {
          scheduleSyncPollIfNeeded();
          scheduleSigninPoll();
          schedulePreviewPollIfNeeded();
        }
      });
    }

    fetchAccounts(false);

    return {
      dispose() {
        clearAllTimers();
        closeModal();
        if (state.brokerAbort) {
          try { state.brokerAbort.abort(); } catch (_) {}
          state.brokerAbort = null;
        }
        if (offVis) offVis();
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
