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
  const POLL_ATTEMPT_MS = 1500;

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

  function parseJsonSafe(res) {
    if (!res || typeof res.json !== 'function') return Promise.resolve(null);
    return res.json().catch(() => null);
  }

  function modeFor(data, signingIn) {
    if (signingIn) return 'setting_up';
    if (data.attention || data.attention_code) return 'needs_attention';
    if (!data.connected) return Number(data.recordings || 0) > 0 ? 'off' : 'ready_to_set_up';
    return data.enabled ? 'on' : 'paused';
  }

  function snapshotKey(data, keepOriginals, keepLoaded, syncLoaded) {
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
      Boolean(keepOriginals),
      Boolean(keepLoaded),
      Boolean(syncLoaded),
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
      reported: false,
      syncLoaded: false,
      syncAvailable: false,
      syncEnabled: false,
      keepOriginalsLoaded: false,
      keepOriginals: false,
      prefsLoadFailed: false,
      busy: false,
      savingSync: false,
      savingOriginals: false,
      syncFeedback: '',
      syncFeedbackErr: false,
      originalsFeedback: '',
      originalsFeedbackErr: false,
      signingIn: false,
      signInController: null,
      signInCancellation: null,
      pending: null,
      pasteDraft: '',
      pasteError: '',
      signInError: '',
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
      if (ended() || !state.data || state.signingIn) return;
      if (state.data.syncing && doc.visibilityState !== 'hidden') {
        state.pollTimer = ctx.setTimeout(() => {
          state.pollTimer = 0;
          fetchPlaudStatus(true);
        }, POLL_SYNCING_MS);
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

    function applyPrefs(syncRes, origRes) {
      let failed = false;
      if (syncRes && syncRes.ok && syncRes.body && typeof syncRes.body === 'object') {
        const p = syncRes.body.plaud || {};
        state.syncLoaded = true;
        state.syncAvailable = Boolean(p.available);
        state.syncEnabled = p.available ? Boolean(p.enabled) : false;
      } else {
        state.syncLoaded = false;
        failed = true;
      }
      if (origRes && origRes.ok && origRes.body && typeof origRes.body === 'object') {
        state.keepOriginalsLoaded = true;
        state.keepOriginals = origRes.body.keep_originals?.plaud === true;
      } else {
        state.keepOriginalsLoaded = false;
        failed = true;
      }
      state.prefsLoadFailed = failed;
    }

    function openAuthorizeUrl(url) {
      if (global.solstoneOutside && typeof global.solstoneOutside.openDelayed === 'function') {
        if (global.solstoneOutside.openDelayed(url)) return;
      }
      if (typeof global.open === 'function') {
        global.open(url, '_blank', 'noopener,noreferrer');
      }
    }

    function hydratePending(ps) {
      if (!ps || typeof ps !== 'object' || !ps.attempt_id) return;
      const attemptId = ps.attempt_id;
      const mode = ps.mode === 'paste' ? 'paste' : 'loopback';
      let settled = false;
      let pollTimer = 0;
      let consecutiveErrors = 0;
      const MAX_POLL_ERRORS = 12;
      let offVis = null;

      const stopLocal = () => {
        if (settled) return;
        settled = true;
        if (pollTimer) {
          ctx.clearTimeout(pollTimer);
          pollTimer = 0;
        }
        if (typeof offVis === 'function') {
          offVis();
          offVis = null;
        }
      };

      const finishResumed = async (outcome) => {
        stopLocal();
        state.signingIn = false;
        state.busy = false;
        state.pending = null;
        if (ended()) return;
        const cancelled = outcome && outcome.state === 'cancelled';
        const failed = outcome && (outcome.state === 'failed' || outcome.state === 'expired');
        if (failed) {
          state.signInError = outcome.error || t('journal.window.settings.plaud.signin.failed');
        } else if (!cancelled) {
          state.signInError = '';
          frame.notifyBadgesRefresh();
        }
        await Promise.all([fetchPlaudStatus(false), reloadPrefs()]);
        if (cancelled) paint(['plaud-sign-in', 'plaud-sign-in-again', 'plaud-check']);
      };

      state.signingIn = true;
      state.busy = 'sign-in';
      state.signInError = '';
      state.pasteError = '';
      state.pending = {
        mode,
        attemptId,
        authorizeUrl: ps.authorize_url || '',
        showPaste: mode === 'paste',
        submitting: false,
        resumed: true,
        openUrl: openAuthorizeUrl,
        submitPaste: async (callbackUrl) => {
          if (settled || !state.pending) return;
          state.pending.submitting = true;
          state.pasteError = '';
          paint();
          const res = await apiRequest(
            SIGN_IN_API + '/' + encodeURIComponent(attemptId) + '/finish',
            'POST',
            { callback_url: callbackUrl },
          );
          if (ended() || settled) return;
          if (res && res.ok && res.body) {
            await finishResumed({ state: 'signed_in', account_label: res.body.account_label || null });
          } else if (state.pending) {
            state.pending.submitting = false;
            state.pasteError = (res && res.body && res.body.error)
              || t('journal.window.settings.plaud.response.callback.invalid');
            paint(['plaud-paste-url']);
          }
        },
        cancel: () => {
          stopLocal();
        },
      };

      if (mode === 'loopback') {
        const scheduleAttemptPoll = () => {
          if (settled || ended() || doc.visibilityState === 'hidden') return;
          if (pollTimer) ctx.clearTimeout(pollTimer);
          pollTimer = ctx.setTimeout(pollStatus, POLL_ATTEMPT_MS);
        };
        const pollStatus = async () => {
          pollTimer = 0;
          if (settled || ended() || doc.visibilityState === 'hidden') return;
          const res = await apiRequest(SIGN_IN_API + '/' + encodeURIComponent(attemptId), 'GET');
          if (settled || ended()) return;
          if (res && res.ok && res.body) {
            consecutiveErrors = 0;
            if (res.body.state && res.body.state !== 'pending') {
              await finishResumed(res.body);
              return;
            }
          } else {
            consecutiveErrors += 1;
            if (consecutiveErrors >= MAX_POLL_ERRORS) {
              await finishResumed({ state: 'failed', error: t('journal.window.settings.plaud.signin.failed') });
              return;
            }
          }
          scheduleAttemptPoll();
        };
        if (ctx && typeof ctx.on === 'function') {
          offVis = ctx.on(doc, 'visibilitychange', () => {
            if (settled || ended()) return;
            if (doc.visibilityState === 'hidden') {
              if (pollTimer) {
                ctx.clearTimeout(pollTimer);
                pollTimer = 0;
              }
            } else {
              consecutiveErrors = 0;
              pollStatus();
            }
          });
        }
        scheduleAttemptPoll();
      }
    }

    async function loadInitial() {
      // Fetch all 3 declared first-reads in parallel so early reads are adopted once.
      const [plaudRes, syncRes, origRes] = await Promise.all([
        apiRequest(PLAUD_API, 'GET'),
        apiRequest(SYNC_PREFS_API, 'GET'),
        apiRequest(KEEP_ORIGINALS_API, 'GET'),
      ]);
      if (ended() || !plaudRes) return;
      if (!plaudRes.ok || !plaudRes.body || typeof plaudRes.body !== 'object' || typeof plaudRes.body.connected !== 'boolean') {
        state.loadFailed = true;
        paint();
        reportReady('error');
        return;
      }
      state.data = plaudRes.body;
      state.loadFailed = false;
      applyPrefs(syncRes, origRes);
      if (plaudRes.body.pending_setup && plaudRes.body.pending_setup.attempt_id) {
        hydratePending(plaudRes.body.pending_setup);
      }
      state.lastKey = snapshotKey(state.data, state.keepOriginals, state.keepOriginalsLoaded, state.syncLoaded);
      paint();
      schedulePollIfNeeded();
      reportReady('content');
    }

    async function reloadPrefs() {
      const [syncRes, origRes] = await Promise.all([
        apiRequest(SYNC_PREFS_API, 'GET'),
        apiRequest(KEEP_ORIGINALS_API, 'GET'),
      ]);
      if (ended()) return;
      applyPrefs(syncRes, origRes);
      state.lastKey = snapshotKey(state.data, state.keepOriginals, state.keepOriginalsLoaded, state.syncLoaded);
      paint();
    }

    async function fetchPlaudStatus(fromPoll) {
      const prevSyncing = Boolean(state.data && state.data.syncing);
      const prevConnected = Boolean(state.data && state.data.connected);
      const prevAttn = state.data ? (state.data.attention_code || '') : '';
      const res = await apiRequest(PLAUD_API, 'GET');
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
      const nextKey = snapshotKey(res.body, state.keepOriginals, state.keepOriginalsLoaded, state.syncLoaded);
      const changed = nextKey !== state.lastKey || state.loadFailed;
      const nextAttn = res.body.attention_code || '';
      state.data = res.body;
      state.loadFailed = false;
      if (res.body.connected && state.syncLoaded) {
        state.syncAvailable = true;
        state.syncEnabled = Boolean(res.body.enabled);
      }
      state.lastKey = snapshotKey(state.data, state.keepOriginals, state.keepOriginalsLoaded, state.syncLoaded);
      if ((prevSyncing && !res.body.syncing) || prevConnected !== Boolean(res.body.connected) || prevAttn !== nextAttn) {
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

    async function toggleHourlySync(nextEnabled) {
      if (state.savingSync || !state.syncLoaded || !state.data || !state.data.connected) return;
      const prev = state.syncEnabled;
      state.savingSync = true;
      state.syncEnabled = nextEnabled;
      state.syncFeedback = '';
      state.syncFeedbackErr = false;
      paint();
      const res = await apiRequest(SYNC_PREFS_API, 'PUT', { plaud: { enabled: nextEnabled } });
      if (ended() || !res) return;
      state.savingSync = false;
      if (res.ok) {
        state.data = Object.assign({}, state.data, { enabled: nextEnabled });
        state.syncFeedback = t('journal.window.sources.plaud.toggle.saved');
        state.syncFeedbackErr = false;
      } else {
        state.syncEnabled = prev;
        state.syncFeedback = (res.body && res.body.error) || t('journal.window.sources.plaud.toggle.failed');
        state.syncFeedbackErr = true;
      }
      state.lastKey = snapshotKey(state.data, state.keepOriginals, state.keepOriginalsLoaded, state.syncLoaded);
      paint();
    }

    async function toggleKeepOriginals(nextKeep) {
      if (state.savingOriginals || !state.keepOriginalsLoaded || !state.data || !state.data.connected) return;
      const prev = state.keepOriginals;
      state.savingOriginals = true;
      state.keepOriginals = nextKeep;
      state.originalsFeedback = '';
      state.originalsFeedbackErr = false;
      paint();
      const res = await apiRequest(KEEP_ORIGINALS_API, 'PUT', { source: 'plaud', keep: nextKeep });
      if (ended() || !res) return;
      state.savingOriginals = false;
      if (res.ok) {
        state.originalsFeedback = t('journal.window.sources.plaud.toggle.saved');
        state.originalsFeedbackErr = false;
      } else {
        state.keepOriginals = prev;
        state.originalsFeedback = (res.body && res.body.error) || t('journal.window.sources.plaud.toggle.failed');
        state.originalsFeedbackErr = true;
      }
      state.lastKey = snapshotKey(state.data, state.keepOriginals, state.keepOriginalsLoaded, state.syncLoaded);
      paint();
    }

    async function cancelSignIn(notifyServer) {
      clearPoll();
      const controller = state.signInController;
      if (!notifyServer) {
        if (state.pending && typeof state.pending.cancel === 'function') {
          state.pending.cancel();
        }
        if (controller && !controller.signal.aborted) {
          controller.abort();
        }
        return;
      }
      if (!state.pending && (!controller || controller.signal.aborted)) return;
      if (state.signInCancellation) return;
      state.actionError = '';
      const cancelPromise = apiRequest(SIGN_IN_API, 'DELETE');
      state.signInCancellation = cancelPromise;
      if (!ended()) paint();
      const res = await cancelPromise;
      state.signInCancellation = null;
      if (ended()) return;
      if (!res || (!res.ok && res.status !== 404 && res.status !== 410)) {
        state.actionError = (res && res.body && res.body.error)
          || t('journal.window.settings.plaud.signin.failed');
        paint();
        return;
      }
      const wasResumed = Boolean(state.pending && state.pending.resumed);
      if (state.pending && typeof state.pending.cancel === 'function') {
        state.pending.cancel();
      }
      if (controller && !controller.signal.aborted) {
        controller.abort();
      } else if (wasResumed) {
        state.signingIn = false;
        state.busy = false;
        state.pending = null;
        frame.notifyBadgesRefresh();
        await Promise.all([fetchPlaudStatus(false), reloadPrefs()]);
        paint(['plaud-sign-in', 'plaud-sign-in-again', 'plaud-check']);
      }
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
      state.signInController = controller;
      state.signingIn = true;
      state.busy = 'sign-in';
      state.signInError = '';
      state.pasteError = '';
      state.pasteDraft = '';
      paint();

      let runResult = null;
      let caughtError = null;
      try {
        runResult = await broker.run({
          service: 'plaud',
          preferences: BROKER_PREFERENCES,
          signal: controller.signal,
          start: async ({ strategy, redirectUri }) => {
            const payload = strategy === broker.STRATEGIES.NATIVE_BROKER && redirectUri
              ? { redirect_uri: redirectUri }
              : {};
            const res = await apiRequest(SIGN_IN_API, 'POST', payload);
            if (!res || !res.ok || !res.body) {
              const err = new Error((res && res.body && res.body.error) || t('journal.window.settings.plaud.signin.failed'));
              err.serverMessage = res && res.body && res.body.error;
              throw err;
            }
            if (strategy === broker.STRATEGIES.NATIVE_BROKER) {
              state.pending = { mode: 'native' };
              paint();
            }
            return {
              attemptId: res.body.attempt_id,
              authorizeUrl: res.body.authorize_url,
              expectedState: res.body.expected_state,
              redirectUri: res.body.redirect_uri,
            };
          },
          finish: async ({ attemptId, callbackUrl }) => {
            const res = await apiRequest(
              SIGN_IN_API + '/' + encodeURIComponent(attemptId) + '/finish',
              'POST',
              { callback_url: callbackUrl },
            );
            if (!res || !res.ok || !res.body) {
              const err = new Error((res && res.body && res.body.error) || t('journal.window.settings.plaud.response.callback.invalid'));
              err.serverMessage = res && res.body && res.body.error;
              throw err;
            }
            return res.body;
          },
          waitForCompletion: ({ attemptId, started, opened, signal }) => new Promise((resolve) => {
            let settled = false;
            let pollTimer = 0;
            let consecutiveErrors = 0;
            const MAX_POLL_ERRORS = 12;
            let offVis = null;
            const done = (value) => {
              if (settled) return;
              settled = true;
              if (pollTimer) {
                ctx.clearTimeout(pollTimer);
                pollTimer = 0;
              }
              if (typeof offVis === 'function') {
                offVis();
                offVis = null;
              }
              if (signal && typeof signal.removeEventListener === 'function') {
                signal.removeEventListener('abort', onAbort);
              }
              resolve(value);
            };
            const onAbort = () => done({ state: 'cancelled' });
            if (signal && typeof signal.addEventListener === 'function') {
              if (signal.aborted) {
                onAbort();
                return;
              }
              signal.addEventListener('abort', onAbort, { once: true });
            }

            const openAgain = (url) => {
              if (global.solstoneOutside && typeof global.solstoneOutside.openDelayed === 'function') {
                if (global.solstoneOutside.openDelayed(url)) return;
              }
              if (typeof global.open === 'function') {
                global.open(url, '_blank', 'noopener,noreferrer');
              }
            };

            state.pending = {
              mode: 'loopback',
              attemptId,
              authorizeUrl: started.authorizeUrl,
              showPaste: !opened,
              submitting: false,
              openUrl: openAgain,
              submitPaste: async (callbackUrl) => {
                if (settled) return;
                state.pending.submitting = true;
                state.pasteError = '';
                paint();
                const res = await apiRequest(
                  SIGN_IN_API + '/' + encodeURIComponent(attemptId) + '/finish',
                  'POST',
                  { callback_url: callbackUrl },
                );
                if (ended() || settled) return;
                if (res && res.ok && res.body) {
                  done({ state: 'signed_in', account_label: res.body.account_label || null });
                } else if (state.pending) {
                  state.pending.submitting = false;
                  state.pasteError = (res && res.body && res.body.error)
                    || t('journal.window.settings.plaud.response.callback.invalid');
                  paint(['plaud-paste-url']);
                }
              },
              cancel: () => done({ state: 'cancelled' }),
            };
            paint();

            const scheduleAttemptPoll = () => {
              if (settled || ended() || doc.visibilityState === 'hidden') return;
              if (pollTimer) ctx.clearTimeout(pollTimer);
              pollTimer = ctx.setTimeout(pollStatus, POLL_ATTEMPT_MS);
            };
            const pollStatus = async () => {
              pollTimer = 0;
              if (settled || ended() || doc.visibilityState === 'hidden') return;
              const res = await apiRequest(SIGN_IN_API + '/' + encodeURIComponent(attemptId), 'GET');
              if (settled || ended()) return;
              if (res && res.ok && res.body) {
                consecutiveErrors = 0;
                if (res.body.state && res.body.state !== 'pending') {
                  done(res.body);
                  return;
                }
              } else {
                consecutiveErrors += 1;
                if (consecutiveErrors >= MAX_POLL_ERRORS) {
                  done({ state: 'failed', error: t('journal.window.settings.plaud.signin.failed') });
                  return;
                }
              }
              scheduleAttemptPoll();
            };
            if (ctx && typeof ctx.on === 'function') {
              offVis = ctx.on(doc, 'visibilitychange', () => {
                if (settled || ended()) return;
                if (doc.visibilityState === 'hidden') {
                  if (pollTimer) {
                    ctx.clearTimeout(pollTimer);
                    pollTimer = 0;
                  }
                } else {
                  consecutiveErrors = 0;
                  pollStatus();
                }
              });
            }
            scheduleAttemptPoll();
          }),
          onPasteFallback: ({ attemptId, authorizeUrl, submitCallbackUrl, openUrl, signal }) => new Promise((resolve) => {
            let settled = false;
            const done = (value) => {
              if (settled) return;
              settled = true;
              if (signal && typeof signal.removeEventListener === 'function') {
                signal.removeEventListener('abort', onAbort);
              }
              resolve(value);
            };
            const onAbort = () => done({ outcome: 'cancelled' });
            if (signal && typeof signal.addEventListener === 'function') {
              if (signal.aborted) {
                onAbort();
                return;
              }
              signal.addEventListener('abort', onAbort, { once: true });
            }

            state.pending = {
              mode: 'paste',
              attemptId,
              authorizeUrl,
              showPaste: true,
              submitting: false,
              openUrl,
              submitPaste: async (callbackUrl) => {
                if (settled) return;
                state.pending.submitting = true;
                state.pasteError = '';
                paint();
                try {
                  const out = await submitCallbackUrl(callbackUrl);
                  done({ outcome: 'signed_in', result: out });
                } catch (err) {
                  if (!settled && state.pending) {
                    state.pending.submitting = false;
                    state.pasteError = err?.serverMessage
                      || t('journal.window.settings.plaud.response.callback.invalid');
                    paint(['plaud-paste-url']);
                  }
                }
              },
              cancel: () => done({ outcome: 'cancelled' }),
            };
            paint(['plaud-paste-url']);
          }),
        });
      } catch (err) {
        caughtError = err;
      } finally {
        if (state.signInCancellation) await state.signInCancellation;
        state.signInCancellation = null;
        state.signingIn = false;
        state.busy = false;
        state.pending = null;
        state.signInController = null;
      }

      if (ended()) return;

      const cancelled = controller.signal.aborted
        || runResult?.outcome === 'cancelled'
        || runResult?.result?.state === 'cancelled';
      const innerFailed = runResult?.result?.state === 'failed'
        || runResult?.result?.state === 'expired';
      if (!cancelled && caughtError) {
        state.signInError = caughtError?.serverMessage
          || t('journal.window.settings.plaud.signin.failed');
      } else if (!cancelled && (!runResult?.ok || innerFailed)) {
        state.signInError = runResult?.result?.error
          || t('journal.window.settings.plaud.signin.failed');
      } else if (!cancelled) {
        state.signInError = '';
        frame.notifyBadgesRefresh();
      }
      await Promise.all([fetchPlaudStatus(false), reloadPrefs()]);
      if (cancelled) paint(['plaud-sign-in', 'plaud-sign-in-again', 'plaud-check']);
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
      const res = await apiRequest(SYNC_NOW_API, 'POST');
      if (ended() || !res) return;
      state.busy = false;
      if (!res.ok) {
        state.actionError = (res.body && res.body.error)
          || t('journal.window.settings.plaud.check.failed');
      }
      await fetchPlaudStatus(false);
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
        onConfirm: async (close) => {
          state.busy = 'disconnect';
          state.actionError = '';
          const res = await apiRequest(PLAUD_API, 'DELETE');
          if (ended() || !res) return;
          close(false);
          state.activeModal = null;
          state.busy = false;
          if (!res.ok) {
            state.actionError = (res.body && res.body.error)
              || t('journal.window.settings.plaud.disconnect.failed');
          } else {
            frame.notifyBadgesRefresh();
          }
          await Promise.all([fetchPlaudStatus(false), reloadPrefs()]);
        },
      });
    }

    function paint(explicitFocusIds) {
      if (ended()) return;
      const held = explicitFocusIds ? null : captureFocus();
      closeModal();
      state.paintDeferred = false;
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
          state.loadFailed = false;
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
        if (pending.mode !== 'paste') {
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
        cancelBtn.addEventListener('click', () => cancelSignIn(true));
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
          urlInput.value = state.pasteDraft;
          urlInput.addEventListener('input', () => {
            state.pasteDraft = urlInput.value;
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
        if (state.prefsLoadFailed) {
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
        syncInput.checked = state.syncLoaded ? Boolean(state.syncEnabled) : false;
        const syncDisabled = !state.syncLoaded || !data.connected || state.busy === 'disconnect' || state.savingSync;
        syncInput.disabled = syncDisabled;
        if (syncDisabled) syncInput.setAttribute('disabled', 'disabled');
        if (state.savingSync) syncInput.setAttribute('aria-busy', 'true');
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
        origInput.checked = state.keepOriginalsLoaded ? Boolean(state.keepOriginals) : false;
        const origDisabled = !state.keepOriginalsLoaded || !data.connected || state.busy === 'disconnect' || state.savingOriginals;
        origInput.disabled = origDisabled;
        if (origDisabled) origInput.setAttribute('disabled', 'disabled');
        if (state.savingOriginals) origInput.setAttribute('aria-busy', 'true');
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

    if (ctx && typeof ctx.on === 'function') {
      ctx.on(doc, 'visibilitychange', () => {
        if (doc.visibilityState === 'visible') {
          fetchPlaudStatus(true);
        } else {
          clearPoll();
        }
      });
    }

    loadInitial().catch((error) => {
      if (!ended()) global.logError?.(error, { context: 'sources-plaud' });
    });

    return {
      dispose() {
        clearPoll();
        cancelSignIn(false);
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
