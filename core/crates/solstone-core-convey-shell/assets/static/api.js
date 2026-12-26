// SPDX-License-Identifier: AGPL-3.0-only
// Copyright (c) 2026 sol pbc

(function() {
  const savedControlValues = new WeakMap();
  // Timers, where the host has them. Without them a read has no deadline.
  function startTimer(fn, ms) {
    return typeof setTimeout === 'function' ? setTimeout(fn, ms) : null;
  }

  function stopTimer(id) {
    if (id !== null && id !== undefined && typeof clearTimeout === 'function') clearTimeout(id);
  }

  // Every browser the dashboard supports has AbortController. Without it
  // (a bare script host), requests simply can't be cut short.
  const Abort = typeof AbortController === 'function' ? AbortController : class {
    constructor() {
      this.signal = {
        aborted: false,
        addEventListener() {},
        removeEventListener() {}
      };
    }

    abort() {
      this.signal.aborted = true;
    }
  };

  // Built once, while nothing is mid-move. Aborting with a fresh exception
  // records the stack of whoever aborted, and that stack keeps the function
  // that was replacing the view for as long as the signal lives. Every abort
  // here passes a reason: this one, or one its caller already built.
  const ABORT_REASON = typeof DOMException === 'function'
    ? new DOMException('The view has gone', 'AbortError')
    : null;

  // The reason to pass on from an aborted signal, built by whoever aborted it.
  function reasonOf(signal) {
    const reason = signal?.reason;
    return reason !== undefined && reason !== null ? reason : (ABORT_REASON || undefined);
  }

  class ApiError extends Error {
    constructor({
      status,
      statusText,
      serverMessage,
      url,
      cause,
      correlationId = '',
      timestamp = null,
      reasonCode = null,
      rawDetail = null,
      payload = null,
      explained = true
    }) {
      super(serverMessage);
      this.name = 'ApiError';
      this.status = status;
      this.statusText = statusText;
      this.serverMessage = serverMessage;
      // False when the journal gave no reason and serverMessage is only the
      // stand-in sentence.
      this.explained = explained;
      this.url = url;
      this.correlationId = correlationId || '';
      this.timestamp = timestamp ?? null;
      if (cause) {
        this.cause = cause;
      }
      this.reasonCode = reasonCode;
      this.rawDetail = rawDetail;
      this.payload = payload;
    }
  }

  // Options apiJson reads itself, never passed on to fetch.
  const REQUEST_OPTION_KEYS = new Set(['headers', 'noAuthRedirect', 'scope', 'bounds', 'retry', 'early', 'usable', 'keep', 'resumes']);

  function normalizeRequestOptions(opts) {
    const source = opts || {};
    const fetchOptions = { credentials: 'same-origin' };

    Object.keys(source).forEach(key => {
      if (REQUEST_OPTION_KEYS.has(key)) return;
      fetchOptions[key] = source[key];
    });

    if (source.headers !== undefined) {
      fetchOptions.headers = new Headers(source.headers);
    }

    return {
      fetchOptions,
      noAuthRedirect: !!source.noAuthRedirect,
      scope: source.scope === 'shell' ? 'shell' : 'view',
      bounds: source.bounds,
      retry: source.retry,
      early: source.early,
      usable: source.usable || [],
      keep: source.keep,
      resumes: !!source.resumes
    };
  }

  function parseJsonPayload(text) {
    if (text === '') {
      return { ok: true, payload: {} };
    }
    try {
      return { ok: true, payload: JSON.parse(text) };
    } catch (error) {
      return { ok: false, error };
    }
  }

  function getEscapeHtml() {
    if (window.AppServices && typeof window.AppServices.escapeHtml === 'function') {
      return window.AppServices.escapeHtml;
    }
    return function escapeHtml(value) {
      const div = document.createElement('div');
      div.textContent = String(value ?? '');
      return div.innerHTML;
    };
  }

  function readControlValue(el) {
    if (el instanceof HTMLInputElement) {
      const type = (el.type || '').toLowerCase();
      if (type === 'checkbox' || type === 'radio') {
        return el.checked;
      }
      return el.value;
    }
    if (el instanceof HTMLSelectElement || el instanceof HTMLTextAreaElement) {
      return el.value;
    }
    if ('value' in el) {
      return el.value;
    }
    return undefined;
  }

  function writeControlValue(el, value) {
    if (el instanceof HTMLInputElement) {
      const type = (el.type || '').toLowerCase();
      if (type === 'checkbox' || type === 'radio') {
        el.checked = !!value;
        return;
      }
      el.value = value ?? '';
      return;
    }
    if (el instanceof HTMLSelectElement || el instanceof HTMLTextAreaElement) {
      el.value = value ?? '';
      return;
    }
    if ('value' in el) {
      el.value = value ?? '';
    }
  }

  function getInitialControlValue(el) {
    if (el instanceof HTMLInputElement) {
      const type = (el.type || '').toLowerCase();
      if (type === 'checkbox' || type === 'radio') {
        return el.defaultChecked;
      }
      return el.defaultValue ?? el.value;
    }
    if (el instanceof HTMLSelectElement || el instanceof HTMLTextAreaElement) {
      return el.defaultValue ?? el.value;
    }
    if ('defaultValue' in el) {
      return el.defaultValue ?? el.value;
    }
    return readControlValue(el);
  }

  function pushApiErrorToConsole(apiError, url, fetchOptions) {
    const method = String(fetchOptions?.method || 'GET').toUpperCase();
    const entry = {
      severity: 'error',
      source: 'api',
      // Owner language on the owner's instrument; the method, status, url,
      // server message and correlation id stay in the detail below (G1-118).
      summary: window.CONVEY_COPY?.CONSOLE_SUMMARY_REQUEST_FAILED || window.JournalI18n.render('journal.window.shared.api.window.explanation.couldn.t.finish.that.request'),
      detail: {
        apiError: {
          method,
          status: apiError.status,
          statusText: apiError.statusText,
          serverMessage: apiError.serverMessage,
          url: apiError.url,
          correlationId: apiError.correlationId,
          timestamp: apiError.timestamp,
          reasonCode: apiError.reasonCode,
          rawDetail: apiError.rawDetail
        }
      }
    };
    if (typeof window.convey?.keepDiagnostic === 'function') {
      window.convey.keepDiagnostic(entry);
      return;
    }
    const diagnosticConsole = window.convey?.diagnosticConsole;
    if (!diagnosticConsole || typeof diagnosticConsole.push !== 'function') {
      return;
    }
    diagnosticConsole.push(entry);
  }

  function getExistingControlError(el, errorHost) {
    if (errorHost) {
      return errorHost.querySelector('[data-control-save-error]');
    }
    const sibling = el.nextElementSibling;
    if (sibling && sibling.matches('[data-control-save-error]')) {
      return sibling;
    }
    return null;
  }

  function clearControlError(el, errorHost) {
    const existing = getExistingControlError(el, errorHost);
    if (existing) {
      existing.remove();
    }
  }

  function renderControlError(el, errorHost, message) {
    const escaped = getEscapeHtml()(message);
    const html = `<span class="control-save-error" role="alert" data-control-save-error>${escaped}</span>`;
    const existing = getExistingControlError(el, errorHost);
    if (existing) {
      existing.remove();
    }
    if (errorHost) {
      errorHost.insertAdjacentHTML('beforeend', html);
      return;
    }
    el.insertAdjacentHTML('afterend', html);
  }

  function isSetupUrl(value) {
    try {
      const path = new URL(value, window.location.href).pathname;
      return path === '/init' || path.startsWith('/init/');
    } catch (_) {
      return false;
    }
  }

  // Reload the current page once per stamp key. A second attempt inside the
  // window returns false and leaves the caller on its error state, so a cause
  // a reload can't fix never turns into a loop. Without storage for the stamp
  // there is no reload at all.
  const RELOAD_ONCE_WINDOW_MS = 10000;

  // `asked` when nothing unfinished is on the page, or the owner has agreed to lose
  // it. Otherwise that is looked at here, and a page that holds some stays.
  function reloadOnce(stampKey, { asked = false } = {}) {
    if (window.solDashboardLock?.left) return false;
    if (!asked && window.solPlaces?.risk({ whole: true })) return false;
    const now = Date.now();
    try {
      const last = Number(window.sessionStorage.getItem(stampKey)) || 0;
      if (last > 0 && now - last < RELOAD_ONCE_WINDOW_MS) {
        return false;
      }
      window.sessionStorage.setItem(stampKey, String(now));
    } catch (_) {
      return false;
    }
    if (asked) window.solPlaces?.loadAgreed?.();
    window.location.reload();
    return true;
  }

  // A phone app's in-app proxy answers 403 with this header when it refuses a
  // request itself (for example a stale capability). That is never a sign-in
  // failure, and the journal never sends it. The page reloads its current URL
  // once, so the host app can re-establish access; a second refusal inside the
  // window is left to the caller's error state instead of reloading again. An app
  // that can restore access without a load is asked for that instead, and then a
  // refusal is a lost link (`isGatewayFailure`) and never reloads.
  const LOOPBACK_REFUSED_HEADER = 'X-SPL-Loopback-Refused';
  // Every change this page sends has its own name. A browser that finds its
  // connection cut may send the request again by itself, name and all, and the
  // journal then answers that it has already taken the change (change_once.rs).
  const CHANGE_HEADER = 'X-Solstone-Change';
  // In the type of the answer: a phone's private link drops headers it doesn't know.
  const CHANGE_TAKEN = /;\s*solstone-change=taken\s*(;|$)/i;
  const LOOPBACK_RELOAD_STAMP_KEY = 'solstone.loopbackRefusedReloadAt';

  function isLoopbackRefusal(response) {
    return response?.status === 403
      && typeof response?.headers?.has === 'function'
      && response.headers.has(LOOPBACK_REFUSED_HEADER);
  }

  // The sign-in is gone, or setup comes first: another owner may be next in
  // this tab, so nothing of an unanswered change stays behind (writes.js, which
  // the setup page itself does without).
  function accessEnded(address) {
    window.SolWrites?.dropAll();
    window.solDashboardLock?.leave?.();
    window.location.href = address;
  }

  function recoverFromLoopbackRefusal(options) {
    return reloadOnce(LOOPBACK_RELOAD_STAMP_KEY, options);
  }

  // Code and styles are served under a hash of the build that made them, and
  // the journal serves only its own build's hashes. A page from an older build
  // that asks for one after an upgrade gets a 404, so it reloads once to pick
  // up the new build's page. It reloads only on that answer: a journal that is
  // restarting or out of reach answers nothing, and the page waits for it
  // rather than reloading onto nothing. A page in use (mount-workspace.js) is
  // left alone: what needed the file fails where it is.
  const STALE_ASSET_RELOAD_STAMP_KEY = 'solstone.staleAssetReloadAt';
  const HASHED_ASSET_PATH = /^\/(?:static\/(?:vendor\/[^/]+\/)?|app\/[^/]+\/static\/)[0-9a-f]{16}\//;

  function isHashedAssetUrl(value) {
    try {
      const url = new URL(value, window.location.href);
      return url.origin === window.location.origin && HASHED_ASSET_PATH.test(url.pathname);
    } catch (_) {
      return false;
    }
  }

  async function recoverFromStaleAsset(value, options) {
    if (!isHashedAssetUrl(value) || window.solPageInUse?.()) {
      return false;
    }
    let response;
    try {
      const fetchOptions = { method: 'HEAD', cache: 'no-store', credentials: 'same-origin' };
      if (options?.signal) {
        fetchOptions.signal = options.signal;
      }
      response = await fetch(value, fetchOptions);
    } catch (_) {
      return false;
    }
    if (response?.status !== 404 || window.solPageInUse?.()) {
      return false;
    }
    return reloadOnce(STALE_ASSET_RELOAD_STAMP_KEY);
  }

  // Shell scripts and stylesheets that fail after this file has run. Images
  // are left alone: a missing picture never warrants reloading the page.
  if (typeof window.addEventListener === 'function') {
    window.addEventListener('error', (event) => {
      const target = event?.target;
      if (!target || target === window) return;
      const url = target.tagName === 'SCRIPT' ? target.src
        : (target.tagName === 'LINK' ? target.href : '');
      if (url) recoverFromStaleAsset(url);
    }, true);
  }

  // Every read has two clocks, and neither is a limit on the whole read: the
  // time to its first byte, and how long its body may go with no new bytes.
  // A slow read that keeps arriving is never cut off. Each bound sits well
  // above the slowest honest read measured on a large journal, so a bound
  // only ends a read that has stopped.
  //
  // The routes below answer a request that arrives mid-run from the server's
  // next run, so their wait can reach two runs. Their first-byte bound is at
  // least twice the slowest run measured (about 21 s, cold).
  const READ_BOUNDS = Object.freeze({ firstByteMs: 30000, stallMs: 20000 });
  const COALESCED_READ_BOUNDS = Object.freeze({ firstByteMs: 60000, stallMs: 20000 });
  const COALESCED_PATHS = new Set([
    '/app/speakers/api/index',
    '/app/health/api/state',
    '/app/health/api/media-backlog',
    '/app/search/api/search',
    '/app/transcripts/api/index',
    '/app/settings/api/storage',
    '/app/backup/offload/status'
  ]);
  const COALESCED_PREFIXES = ['/app/transcripts/api/stats/'];

  function readBoundsFor(url) {
    let path = '';
    try {
      path = new URL(url, window.location.href).pathname;
    } catch (_) {
      return READ_BOUNDS;
    }
    if (COALESCED_PATHS.has(path) || COALESCED_PREFIXES.some(prefix => path.startsWith(prefix))) {
      return COALESCED_READ_BOUNDS;
    }
    return READ_BOUNDS;
  }

  // A read that passed its bound. Named like the browser's own timeout, so
  // the error state treats it as a dropped connection, not a server message.
  class ReadDeadlineError extends Error {
    constructor(kind, ms, url) {
      super(`no ${kind === 'stall' ? 'new bytes' : 'answer'} within ${ms} ms`);
      this.name = 'TimeoutError';
      this.deadline = kind;
      this.boundMs = ms;
      this.url = url;
    }
  }

  // Only a read is retried, only when the answer never came or a gateway in
  // between (the relay, a phone's proxy) said so, and only twice. A read that
  // passed its bound is not retried: the server is probably still working on
  // it, and asking again would start a second run.
  const RETRY_DELAYS_MS = [1000, 3000];
  const GATEWAY_STATUSES = new Set([502, 503, 504]);

  // A phone app that can restore access and couldn't has no link either.
  function isGatewayFailure(response) {
    if (isLoopbackRefusal(response)) return Boolean(window.solDashboardHost?.restoresAccess);
    return GATEWAY_STATUSES.has(response?.status);
  }

  // Says when part of a read's answer arrives, for the question in websocket.js
  // of whether the link is lost. Slow reads can hold every connection, and that
  // question then waits out its time on a link that works. Only the journal's
  // own answers count, not files the browser can have kept.
  const API_PATH = /^\/(?:app\/[^/]+\/)?api\//;

  function isApiUrl(value) {
    try {
      const url = new URL(value, window.location.href);
      return url.origin === window.location.origin && API_PATH.test(url.pathname);
    } catch (_) {
      return false;
    }
  }

  function arrivalsOf(value) {
    const visit = window.appEvents?.visit?.();
    const own = isApiUrl(value);
    return (response) => {
      if (!own || isGatewayFailure(response) || isLoopbackRefusal(response)) return;
      window.appEvents?.arriving?.(visit);
    };
  }

  function isTransportFailure(error) {
    return error instanceof TypeError;
  }

  // The app around the page can take it off its screen. Reads still out are
  // ended there and then, and asked once more when the page is shown again, so
  // being hidden is never an error a view has to draw.
  const PARKED = ABORT_REASON ? new DOMException('The page is off screen', 'AbortError') : null;
  let parking = new Abort();
  if (typeof window.addEventListener === 'function') {
    window.addEventListener('sol-host-state', () => {
      const { onScreen, preparing } = window.solDashboardHost;
      if (onScreen || preparing) return;
      parking.abort(PARKED);
      parking = new Abort();
    });
  }

  function shownAgain(signals) {
    return new Promise((resolve, reject) => {
      const done = () => {
        const stopped = signals.find((signal) => signal.aborted);
        if (!stopped && window.solDashboardHost.onScreen === false) return;
        window.removeEventListener('sol-host-state', done);
        signals.forEach((signal) => signal.removeEventListener('abort', done));
        if (stopped) reject(reasonOf(stopped));
        else resolve();
      };
      window.addEventListener('sol-host-state', done);
      signals.forEach((signal) => signal.addEventListener('abort', done));
      done();
    });
  }

  // What a page off its screen doesn't send yet. One that is hidden starts no
  // reads. One being prepared does nothing but read, so if the owner never
  // opens it the journal has heard of no change. Either goes once it is shown.
  function waitsToBeShown(method) {
    const host = window.solDashboardHost;
    if (!host || host.onScreen) return false;
    return (method === 'GET' || method === 'HEAD') !== host.preparing;
  }

  function waitFor(ms, signals) {
    return new Promise((resolve, reject) => {
      const live = signals.filter(Boolean);
      // Settles with the reason the signal was aborted with. A new exception
      // here would be built inside whoever aborted, a view's dispose included.
      const stop = () => {
        stopTimer(timer);
        live.forEach(signal => signal.removeEventListener('abort', stop));
        const aborted = live.find(signal => signal.aborted);
        reject(reasonOf(aborted) || new Error('aborted'));
      };
      const timer = startTimer(() => {
        live.forEach(signal => signal.removeEventListener('abort', stop));
        resolve();
      }, ms);
      if (timer === null) {
        resolve();
        return;
      }
      if (live.some(signal => signal.aborted)) {
        stop();
        return;
      }
      live.forEach(signal => signal.addEventListener('abort', stop, { once: true }));
    });
  }

  function jittered(ms) {
    return Math.round(ms * (0.7 + Math.random() * 0.6));
  }

  // The page's head starts a view's first reads beside the shell's own files
  // (`window.__solEarly`). A read here takes one of those by its exact address,
  // once, instead of asking again. It takes the request whatever its age, under
  // what is left of the bound from the moment it started, so it behaves as if
  // the view had sent it then. Only an answer the ordinary path has to handle
  // itself is asked for again: a redirect, a refusal or the wrong type.
  function earlyTable() {
    const table = window.__solEarly;
    return table && table.reads ? table : null;
  }

  function takeEarly(url, init, table = earlyTable()) {
    if (!table?.reads) return null;
    if (String(init?.method || 'GET').toUpperCase() !== 'GET' || init?.body) return null;
    let href;
    try {
      href = new URL(url, window.location.href).href;
    } catch (_) {
      return null;
    }
    const entry = table.reads[href];
    if (!entry) return null;
    delete table.reads[href];
    return entry;
  }

  function earlyIsPlain(entry, response, usable) {
    const type = response.headers?.get?.('content-type') || '';
    const wanted = entry.expect === 'html' ? 'text/html' : 'application/json';
    return (response.ok || usable.includes(response.status)) && !response.redirected && type.includes(wanted);
  }

  function countEarly(field) {
    const stats = window.__solEarly?.stats;
    if (stats) stats[field] = (stats[field] || 0) + 1;
  }

  // The ordinary request, for a read whose early one didn't do.
  function resend(gate, ask) {
    const how = { resent: true };
    const go = () => (gate.stopped() ? gate.ask(how).then(go) : ask());
    return () => (!gate || gate.sure(how) ? ask() : gate.ask(how).then(go));
  }

  // Resolves as the request would. `ask` makes the ordinary request. A gateway
  // failure comes back as itself, so it spends one of the ordinary retries.
  function adoptEarly(entry, signal, ask, usable = []) {
    const cancel = () => entry.controller?.abort(reasonOf(signal));
    if (signal.aborted) cancel();
    else signal.addEventListener('abort', cancel, { once: true });
    return entry.response.then((response) => {
      if (entry.whole || earlyIsPlain(entry, response, usable) || isGatewayFailure(response)) {
        countEarly('adopted');
        return response;
      }
      countEarly('refetched');
      try {
        response.body?.cancel?.()?.catch?.(() => {});
      } catch (_) {}
      entry.controller?.abort(ABORT_REASON || undefined);
      return ask();
    });
  }

  function earlyFirstByteMs(entry, boundMs) {
    return Math.max(1, boundMs - Math.max(0, Date.now() - entry.startedAt));
  }

  // A read the next view can't draw without, made before that view replaces the
  // one on the page. It is judged as the view's own read would be, and has to
  // have something in it. The answer is then left in `early`, for the view to
  // take by its address. `usable` lists the refusals that the view draws as
  // what they are, such as a day that isn't there.
  async function neededAnswer(url, { signal, early, usable = [] }) {
    let kept = null;
    const payload = await apiJson(url, {
      signal,
      scope: 'shell',
      early,
      usable,
      keep(response, text) {
        if (text !== '') kept = new Response(text, { status: response.status, headers: response.headers });
      }
    });
    if (!kept || payload === null || typeof payload !== 'object') throw new Error(`Nothing usable in the answer from ${url}`);
    early.reads[new URL(url, window.location.href).href] = {
      response: Promise.resolve(kept), controller: null, startedAt: Date.now(), expect: 'json', whole: true
    };
    return payload;
  }

  // The page's early reads are now the ones a move made. `claimed` when the
  // view that takes them is already on the page.
  function installEarly(early, { claimed = false } = {}) {
    settleEarly();
    early.claimed = claimed;
    window.__solEarly = early;
  }

  // The mount that owns the early reads. A different view, or a later mount,
  // ends whatever hasn't been taken.
  function claimEarlyView(view) {
    const table = earlyTable();
    if (!table) return false;
    if (table.claimed || table.view !== view) {
      settleEarly();
      return false;
    }
    table.claimed = true;
    return true;
  }

  // Ends every early read nothing took. After this nothing is adopted.
  function settleEarly(table = earlyTable()) {
    if (!table?.reads) return;
    for (const href of Object.keys(table.reads)) {
      countEarly('unclaimed');
      table.reads[href].controller?.abort(ABORT_REASON || undefined);
      delete table.reads[href];
    }
    table.reads = null;
  }

  // One attempt of one request, under both clocks. Resolves with the
  // response once its headers are in; `readText()` then reads the body under
  // the stall clock. Any signal in `signals` aborts it.
  function boundedAttempt(url, fetchOptions, bounds, signals, { early: table, usable, gate } = {}) {
    const controller = new Abort();
    const arrived = arrivalsOf(url);
    let failure = null;
    let timer = null;
    const live = signals.filter(Boolean);
    const onAbort = (event) => controller.abort(reasonOf(event?.target));
    live.forEach(signal => {
      if (signal.aborted) controller.abort(reasonOf(signal));
      else signal.addEventListener('abort', onAbort, { once: true });
    });
    const release = () => {
      stopTimer(timer);
      live.forEach(signal => signal.removeEventListener('abort', onAbort));
    };
    const arm = (kind, ms, delay = ms) => {
      stopTimer(timer);
      if (!ms) return;
      // A deadline aborts with its own error, which is what the read rejects
      // with; it is never mistaken for a view that has gone.
      timer = startTimer(() => {
        failure = new ReadDeadlineError(kind, ms, url);
        controller.abort(failure);
      }, delay);
    };
    const ask = () => {
      arm('first-byte', bounds?.firstByteMs);
      const options = { ...fetchOptions, signal: controller.signal };
      return sendOut(rawFetch(), url, window.solWindowRequest?.(url, options) ?? options, url);
    };

    let started;
    const early = takeEarly(url, fetchOptions, table);
    if (early) {
      if (bounds?.firstByteMs) {
        arm('first-byte', bounds.firstByteMs, earlyFirstByteMs(early, bounds.firstByteMs));
      }
      started = adoptEarly(early, controller.signal, resend(gate, ask), usable);
    } else {
      started = ask();
    }
    return started.then(
      (response) => {
        arrived(response);
        arm('stall', bounds?.stallMs);
        const readText = async () => {
          try {
            const reader = response.body && typeof response.body.getReader === 'function'
              && typeof TextDecoder === 'function'
              ? response.body.getReader()
              : null;
            if (!reader) {
              return await response.text();
            }
            const decoder = new TextDecoder();
            let text = '';
            for (;;) {
              const { done, value } = await reader.read();
              if (done) break;
              arrived(response);
              arm('stall', bounds?.stallMs);
              text += decoder.decode(value, { stream: true });
            }
            return text + decoder.decode();
          } catch (error) {
            throw failure || error;
          } finally {
            release();
            if (!isRead(fetchOptions?.method)) tell('sol:change-read');
          }
        };
        const discard = () => {
          release();
          try {
            // A body already ended by an abort refuses the cancel; that's fine.
            response.body?.cancel?.()?.catch?.(() => {});
          } catch (_) {}
        };
        return { response, readText, discard };
      },
      (error) => {
        release();
        throw failure || error;
      }
    );
  }

  // A request under the read bounds, retried as above when it is a read.
  // `signals` abort it; the caller decides what an abort means.
  // While the link is known to be lost a change isn't tried at all: it could
  // only fail, or arrive long after the owner stopped expecting it. Nor is one
  // that comes up behind the PIN screen: whoever is there now didn't ask for it.
  // It is not kept to send later either. The PIN has its own words for this, and
  // a sender that `resumes` finds its own place again, but not while the lock that
  // answers may be another journal's.
  let toldOver = false;
  function stoppedChange(url, method, resumes) {
    if (method === 'GET' || method === 'HEAD') return null;
    const lock = window.solDashboardLock;
    if (resumes && !lock?.left && !lock?.doubtful && !lock?.held) return null;
    const lost = window.appEvents?.linkLost();
    if (!lost && !lock?.pinNeeded && !lock?.doubtful && !lock?.held) return null;
    if (!stoppable(url)) return null;
    // The PIN has its own words for this, and a page that is leaving shows none.
    const over = !!lock?.doubtful && !lock.left && !lock.pinNeeded;
    // A sender that goes on by itself would say it at every try. The words for a lock that
    // may be another journal's are about what is open, not about what was just sent.
    if (((lost || over) && !(resumes && toldOver)) || (lock?.held && !lock.left && !resumes)) window.solMoves.changeStopped({ over });
    if (over) toldOver = true;
    return notSent(url, over);
  }

  function stoppable(url) {
    const target = new URL(url, window.location.href);
    return target.origin === window.location.origin && target.pathname !== '/api/dashboard-lock/verify';
  }

  function notSent(url, over = false) {
    const error = new ApiError({
      status: 0,
      statusText: '',
      serverMessage: window.JournalI18n.render(over ? 'journal.window.shared.change.page.over' : 'journal.window.shared.change.not.saved'),
      url: String(url),
      cause: 'not_sent',
      timestamp: Date.now()
    });
    writeFailures.set(error, 'not_sent');
    return error;
  }

  // A read goes only to the journal this page is of. Its address can hold what the
  // owner searched for in it, and its answer is drawn as that journal's. The stream
  // that is open says which journal answers, once it has said its name on it. While
  // that isn't so, a read asks who answers now before it goes. One sent again asks
  // unless it was made on a stream that is still open. What asks that itself, or whether
  // the link works, is never held, nor are the files that are the same in any journal.
  //
  // `sure()` answers whether it may go at once. `ask()` waits until it may, and rejects
  // when nobody says it is still this journal: the read then ends as one without an
  // answer. `resent`: it was out before. `late`: the page was off its screen since it
  // was made. A journal that never had a name can't be told from another, so there
  // only a read made just now goes.
  const NEVER_HELD = /^\/(?:api\/dashboard-lock|api\/system\/about|static\/.*)$/;

  function gateFor(url, signals) {
    const lock = window.solDashboardLock;
    const events = window.appEvents;
    const open = () => events?.openStream?.() || null;
    let on = open();
    const mine = !!lock?.sameForReads && isOwnUrl(url)
      && !NEVER_HELD.test(new URL(url, window.location.href).pathname);
    const fresh = ({ resent = false, late = false }) => !resent && !late;
    const stopped = () => mine && !!(lock.held || lock.left || lock.doubtful);
    return {
      // What answers now may be another journal's (`held`, `doubtful`), or is one, and the
      // page is on its way out.
      // Looked at again in the turn a read is sent, since the page can learn it after
      // `ask()` was answered.
      stopped,
      sure(how) {
        if (!mine) return true;
        if (stopped()) return false;
        if (lock.nameless && fresh(how)) return true;
        return lock.proven !== false && (on ? on === open() : fresh(how));
      },
      async ask(how) {
        for (let asked = 0; ; asked += 1) {
          const stream = open();
          let answer = 'other';
          if (!lock.left) answer = events?.linkLost?.() ? 'unread' : await lock.sameForReads();
          // It can be the word of a stream from before the hold, or of an older question.
          if (lock.held) answer = 'unread';
          const aborted = signals.find((signal) => signal.aborted);
          if (aborted) throw reasonOf(aborted);
          if (answer === 'same' || (['nameless', 'unnamed'].includes(answer) && fresh(how))) {
            on = stream;
            return;
          }
          if (!['unread', 'nameless', 'late'].includes(answer) || asked === RETRY_DELAYS_MS.length) {
            events?.checkLink?.();
            const error = new TypeError('Not sent: the journal has not said who it is');
            outcomes.set(error, 'transient');
            throw error;
          }
          if (answer !== 'late') await waitFor(jittered(RETRY_DELAYS_MS[asked]), signals);
        }
      }
    };
  }

  // Null when a change may go at once, or what to wait for. While the page isn't sure
  // whose journal answers, that journal has to say its name first. It needs no open
  // stream for that, and no second try: what the owner pressed for goes now or not at all.
  // One question does for every change made before it was asked, so its answer is never
  // older than the change. They all go as soon as the page is sure, in the order they
  // were made (the order they are saved in is `SolWrites`' to keep), with nothing but
  // microtasks between what was said and what is sent. Until then the page holds
  // something unfinished. Throws, or rejects, for a change that doesn't go. What it
  // resolves to is one last look, to be taken in the same turn as the send: the page can
  // learn of another lock in between.
  let line = [];
  let waiting = 0; // in line, or let go and not sent yet
  let ahead = Promise.resolve();
  let asking = false;
  const sure = () => window.solDashboardLock.proven !== false || window.solDashboardLock.nameless;

  function changeWaits(url, method, resumes, signals) {
    const lock = window.solDashboardLock;
    const look = () => {
      const gone = signals.find((signal) => signal.aborted);
      if (gone) throw reasonOf(gone);
      const stopped = stoppedChange(url, method, resumes);
      if (stopped) throw stopped;
    };
    look();
    if (!lock?.sameForChange || !stoppable(url) || (!waiting && sure())) return null;
    const change = {
      look,
      asked: 0,
      refuse() {
        // A sender that `resumes` goes on by itself, so nothing was lost yet.
        if (!lock.left && !resumes) window.solMoves.changeStopped();
        return notSent(url);
      }
    };
    change.done = new Promise((go, stop) => Object.assign(change, { go, stop }));
    waiting += 1;
    const letGo = window.solPlaces?.holdPage?.(() => true);
    change.done.then(() => {}, () => {}).then(() => { waiting -= 1; letGo?.(); });
    // One given up ends at once, whatever its question does.
    signals.forEach((signal) => signal.addEventListener('abort', () => {
      line = line.filter((other) => other !== change);
      change.stop(reasonOf(signal));
    }, { once: true }));
    line.push(change);
    askForLine();
    return change.done;
  }

  function release(changes, same) {
    for (const change of changes) {
      ahead = ahead.then(() => {
        try {
          change.look();
          if (!same) throw change.refuse();
          change.go(change.look);
        } catch (error) {
          change.stop(error);
        }
        return change.done.then(() => {}, () => {});
      }).then(() => {});
    }
  }

  function releaseWhenSure() {
    if (line.length && sure()) release(line.splice(0), true);
  }

  async function askForLine() {
    releaseWhenSure();
    if (asking) return;
    asking = true;
    while (line.length) {
      const asked = [...line];
      const answer = await window.solDashboardLock.sameForChange().catch(() => 'no');
      releaseWhenSure();
      const over = asked.filter((change) => line.includes(change)
        && (answer !== 'late' || (change.asked += 1) > RETRY_DELAYS_MS.length));
      line = line.filter((change) => !over.includes(change));
      release(over, answer === 'same');
    }
    asking = false;
  }
  // A question can hang while the page becomes sure another way.
  window.addEventListener('sol-dashboard-journal-heard', releaseWhenSure);

  // Waits until a read may go: the page is on its screen, and the gate lets it. That
  // is looked at again after each wait.
  async function untilSent(waits, signals, gate, resent = false, late = false) {
    for (let asked = false; ;) {
      if (waits()) {
        await shownAgain(signals);
        late = true;
        asked = false;
      } else if (asked || gate.sure({ resent, late })) {
        return;
      } else {
        await gate.ask({ resent, late });
        asked = true;
      }
    }
  }

  async function boundedRequest(url, fetchOptions, options = {}) {
    const method = String(fetchOptions?.method || 'GET').toUpperCase();
    const bounds = options.bounds === undefined ? readBoundsFor(url) : options.bounds;
    const retriable = method === 'GET' && options.retry !== false;
    const signals = (options.signals || []).filter(Boolean);
    let reasked = false;
    let parked = options.parked === true;
    const gate = options.gate || gateFor(url, signals);
    let out = parked;
    for (let attempt = 0; ; attempt += 1) {
      let result;
      if (method !== 'GET') {
        if (waitsToBeShown(method)) await shownAgain(signals);
        const waits = changeWaits(url, method, options.resumes, signals);
        if (waits) (await waits)();
      } else if (waitsToBeShown(method) || !gate.sure({ resent: out, late: parked })) {
        do await untilSent(() => waitsToBeShown(method), signals, gate, out, parked); while (gate.stopped());
      }
      out = true;
      const sent = window.solDashboardHost?.sending();
      try {
        result = await boundedAttempt(url, fetchOptions, bounds,
          method === 'GET' ? [...signals, parking.signal] : signals, { ...options, gate });
      } catch (error) {
        if (PARKED && error === PARKED && !parked) {
          parked = true;
          continue;
        }
        if (retriable && attempt < RETRY_DELAYS_MS.length && isTransportFailure(error)
            && !signals.some(signal => signal.aborted)) {
          await waitFor(jittered(RETRY_DELAYS_MS[attempt]), signals);
          continue;
        }
        throw error;
      }
      if (method === 'GET' && !reasked && isLoopbackRefusal(result.response)
          && await window.solDashboardHost?.restoreAccess(sent)) {
        reasked = true;
        result.discard();
        continue;
      }
      if (retriable && attempt < RETRY_DELAYS_MS.length && isGatewayFailure(result.response)) {
        result.discard();
        await waitFor(jittered(RETRY_DELAYS_MS[attempt]), signals);
        continue;
      }
      if (method !== 'GET' || parked) return result;
      return { ...result, readText: () => readParked(result, url, fetchOptions, { ...options, gate }) };
    }
  }

  // A body cut off by the page going off screen is read from a new answer. The
  // caller has acted on the first one's status, so the new one must match it.
  async function readParked(result, url, fetchOptions, options) {
    try {
      return await result.readText();
    } catch (error) {
      if (!PARKED || error !== PARKED) throw error;
      const next = await boundedRequest(url, fetchOptions, { ...options, parked: true });
      if (next.response.status !== result.response.status) {
        next.discard();
        throw error;
      }
      return next.readText();
    }
  }

  // Views also read with plain `fetch`. Those reads get the same two clocks,
  // with no retry and nothing else changed: a same-origin GET or HEAD only,
  // never the live stream, never a write.
  const nativeFetch = typeof fetch === 'function'
    ? (typeof window.fetch === 'function' ? window.fetch.bind(window) : fetch)
    : null;
  const NULL_BODY_STATUSES = new Set([101, 103, 204, 205, 304]);

  // The fetch a bounded request goes out on: the browser's own, or whatever
  // a test host put in its place after this file ran.
  function rawFetch() {
    const current = typeof fetch === 'function' ? fetch : null;
    return current && current !== boundedFetch ? current : nativeFetch;
  }

  function isRequest(input) {
    return typeof Request === 'function' && input instanceof Request;
  }

  function boundedFetchApplies(input, init) {
    const method = String(init?.method || (isRequest(input) ? input.method : 'GET')).toUpperCase();
    if (method !== 'GET' && method !== 'HEAD') return false;
    if (init?.keepalive) return false;
    let url;
    try {
      url = new URL(isRequest(input) ? input.url : String(input), window.location.href);
    } catch (_) {
      return false;
    }
    return url.origin === window.location.origin && !url.pathname.startsWith('/sse/');
  }

  // A response whose body is read through the stall clock. The fields a
  // caller reads from a fetched response stay as fetch gave them.
  function streamedResponse(attempt) {
    const { response, discard } = attempt;
    if (!response.body || NULL_BODY_STATUSES.has(response.status) || typeof ReadableStream !== 'function'
        || typeof Response !== 'function') {
      return response;
    }
    const reader = response.body.getReader();
    const stalled = attempt.stalled;
    const body = new ReadableStream({
      async pull(controller) {
        try {
          const { done, value } = await reader.read();
          if (done) {
            attempt.finish();
            controller.close();
            return;
          }
          attempt.progress();
          controller.enqueue(value);
        } catch (error) {
          attempt.finish();
          const reason = stalled() || error;
          attempt.unanswered(reason);
          controller.error(reason);
        }
      },
      cancel(reason) {
        discard();
        return reader.cancel(reason).catch(() => {});
      }
    });
    const wrapped = new Response(body, {
      status: response.status,
      statusText: response.statusText,
      headers: response.headers
    });
    for (const field of ['url', 'redirected', 'type']) {
      Object.defineProperty(wrapped, field, { value: response[field] });
    }
    return wrapped;
  }

  // A read asked with plain `fetch` is asked once more too, after the page was
  // off screen or the phone app restored its access. That covers one cut off
  // before its answer began. A body already being read ends as `transient`.
  function boundedFetch(input, init) {
    const url = isRequest(input) ? input.url : String(input);
    init = window.solWindowRequest?.(url, init, isRequest(input) ? input.headers : undefined) ?? init;
    if (!nativeFetch) return Promise.reject(new TypeError('fetch unavailable'));
    const caller = init?.signal || (isRequest(input) ? input.signal : null);
    const method = String(init?.method || (isRequest(input) ? input.method : 'GET')).toUpperCase();
    // `offScreen`: a read that work the owner left running needs, such as an upload.
    const shown = () => (!init?.offScreen && waitsToBeShown(method) ? shownAgain(caller ? [caller] : []) : null);
    if (!boundedFetchApplies(input, init)) {
      const send = () => {
        try {
          const waits = changeWaits(url, method, init?.resumes, caller ? [caller] : []);
          return waits ? waits.then((look) => { look(); return out(); }) : out();
        } catch (stopped) {
          return Promise.reject(stopped);
        }
      };
      const out = () => {
        if (!isOwnUrl(url)) return sendOut(nativeFetch, input, init, url);
        const sent = window.solDashboardHost?.sending();
        return sendOut(nativeFetch, input, init, url).then((response) => {
          // The app is asked to restore access. The change isn't sent again.
          if (isLoopbackRefusal(response)) window.solDashboardHost?.restoreAccess(sent);
          return response;
        });
      };
      const wait = isOwnUrl(url) && shown();
      return wait ? wait.then(send) : send();
    }
    const signals = caller ? [caller] : [];
    const gate = gateFor(url, signals);
    const waits = () => !init?.offScreen && waitsToBeShown(method);
    const ask = (parked, reasked, resent = false) => {
      const late = parked;
      if (waits() || !gate.sure({ resent, late })) return untilSent(waits, signals, gate, resent, late).then(() => (gate.stopped() ? ask(parked, reasked, resent) : send(parked, reasked)));
      return send(parked, reasked);
    };
    const send = (parked, reasked) => {
      const sent = window.solDashboardHost?.sending();
      return fetchOnce(input, init, url, gate).then(async (response) => {
        if (reasked || !isLoopbackRefusal(response) || !(await window.solDashboardHost?.restoreAccess(sent))) return response;
        response.body?.cancel?.()?.catch?.(() => {});
        return ask(parked, true, true);
      }, async (error) => {
        if (parked || !PARKED || error !== PARKED) throw error;
        return ask(true, reasked, true);
      });
    };
    return ask(false, false);
  }

  // The one way out of the page, for reads and changes. A change to this journal
  // gets a new name each time it is sent: the same press sent once more, by the
  // page itself or the owner, is another change to the journal. Setup's have none:
  // its page doesn't read back what became of a step, so it needs the answer that
  // the browser's own second copy brings.
  function sendOut(send, input, init, url) {
    if (isRead(init?.method || (isRequest(input) ? input.method : null)) || !isOwnUrl(url) || isSetupUrl(url)) return send(input, init);
    const headers = new Headers(init?.headers || (isRequest(input) ? input.headers : undefined));
    const name = window.crypto.getRandomValues(new Uint8Array(16));
    headers.set(CHANGE_HEADER, Array.from(name, (byte) => byte.toString(16).padStart(2, '0')).join(''));
    const answered = send(input, { ...init, headers }).then((response) => {
      // The answer to the change itself went with the cut connection, so this is
      // a lost reply. It says nothing of how the change ended.
      if (CHANGE_TAKEN.test(response.headers.get('content-type') || '')) throw new TypeError('The reply was lost');
      return response;
    });
    // A lost reply or a refusal may have changed something too.
    answered.then(tellOfChange, tellOfChange);
    return answered;
  }

  const isRead = (method) => ['GET', 'HEAD', 'OPTIONS', 'TRACE'].includes(String(method || 'GET').toUpperCase());

  function tell(name) {
    if (typeof window.dispatchEvent !== 'function' || typeof CustomEvent !== 'function') return;
    window.dispatchEvent(new CustomEvent(name));
  }

  // Told as an answer begins. `sol:change-read` comes at the end of its body, which can
  // be a good while later, and only then does the view know what became of the change.
  const tellOfChange = () => tell('sol:change-answered');

  function isOwnUrl(value) {
    try {
      return new URL(value, window.location.href).origin === window.location.origin;
    } catch (_) {
      return false;
    }
  }

  function fetchOnce(input, init, url, gate) {
    const fetchImpl = nativeFetch;
    const bounds = readBoundsFor(url);
    const arrived = arrivalsOf(url);
    const controller = new Abort();
    const callerSignal = init?.signal || (isRequest(input) ? input.signal : null);
    let failure = null;
    let timer = null;
    const parked = parking.signal;
    const finish = () => {
      stopTimer(timer);
      callerSignal?.removeEventListener('abort', onAbort);
      parked.removeEventListener('abort', onPark);
    };
    const onPark = () => {
      failure = PARKED;
      controller.abort(PARKED);
      finish();
    };
    if (!init?.offScreen) parked.addEventListener('abort', onPark, { once: true });
    // An aborted read is over: a body nobody reads keeps no stall clock.
    const onAbort = () => {
      controller.abort(reasonOf(callerSignal));
      finish();
    };
    if (callerSignal) {
      if (callerSignal.aborted) controller.abort(reasonOf(callerSignal));
      else callerSignal.addEventListener('abort', onAbort, { once: true });
    }
    const arm = (kind, ms, delay = ms) => {
      stopTimer(timer);
      // A deadline aborts with its own error, which is what the read rejects
      // with; it is never mistaken for a view that has gone.
      timer = startTimer(() => {
        failure = new ReadDeadlineError(kind, ms, url);
        controller.abort(failure);
      }, delay);
    };
    // A read that ended with no whole answer, which `readOutcome` tells. One
    // its caller stopped says nothing about the journal.
    const unanswered = (reason) => {
      if (callerSignal?.aborted || reason === null || typeof reason !== 'object') return;
      outcomes.set(reason, 'transient');
    };
    const ask = () => {
      arm('first-byte', bounds.firstByteMs);
      return fetchImpl(input, { ...(init || {}), signal: controller.signal });
    };
    let started;
    const early = isRequest(input) ? null : takeEarly(url, init);
    if (early) {
      arm('first-byte', bounds.firstByteMs, earlyFirstByteMs(early, bounds.firstByteMs));
      started = adoptEarly(early, controller.signal, resend(gate, ask));
    } else {
      started = ask();
    }
    return started.then(
      (response) => {
        arrived(response);
        arm('stall', bounds.stallMs);
        return streamedResponse({
          response,
          discard: finish,
          finish,
          unanswered,
          progress: () => {
            arrived(response);
            arm('stall', bounds.stallMs);
          },
          stalled: () => failure
        });
      },
      (error) => {
        finish();
        const reason = failure || error;
        unanswered(reason);
        throw reason;
      }
    );
  }

  if (nativeFetch && typeof window.fetch === 'function') {
    window.fetch = boundedFetch;
  }

  // Each view mount is a generation. A read a view starts belongs to the
  // generation it started in; when the next mount begins, the read is
  // aborted and its answer is never delivered, so an older view can't draw
  // onto a newer one or put its error state there. Reads the shell itself
  // makes pass `scope: 'shell'` and outlive mounts.
  let viewGeneration = new Abort();

  function beginViewGeneration() {
    if (ABORT_REASON) viewGeneration.abort(ABORT_REASON);
    else viewGeneration.abort();
    viewGeneration = new Abort();
  }

  // A fresh pending promise per call. One shared promise would keep every
  // caller waiting on it for the life of the page.
  function never() { return new Promise(() => {}); }

  // What a failed read says about the journal, noted where `apiJson` rejects,
  // because only here is it known. `transient`: no usable answer came, so what
  // a view already shows still stands. `denied`: this address was refused, which
  // outranks anything shown from it. `failed`: the journal answered, and not
  // with what was asked. Every other error is `failed` too: a mistake in a view
  // must never pass for a dropped connection, nor may a write, which can have
  // been saved even though its reply was lost.
  const outcomes = new WeakMap();

  function readOutcome(error) {
    return outcomes.get(error) || 'failed';
  }

  // For a read made without `apiJson`: no answer came from the journal, or
  // only a gateway's saying it couldn't be reached.
  function noteUnanswered(error, response) {
    if ((!response || isGatewayFailure(response)) && error !== null && typeof error === 'object') {
      outcomes.set(error, 'transient');
    }
    return error;
  }

  // What a failed write says about the change. Only two things can be told
  // from here. `denied`: the journal refused this page. `not_sent`: the change
  // never reached the journal, because the page held it back or the phone app's
  // proxy refused it. A refusal of either kind says that only of a change that
  // went out once: see `cutsSoFar`.
  // `refused` needs the caller to know the endpoint: `refused` lists the
  // statuses and reason codes it answers with before it changes anything, or
  // is a function of the error. Everything else is `unknown`, a 500 included:
  // the journal can save a change and then fail, and a gateway's answer says
  // nothing about it. So a bare status from 500 up is never a refusal.
  const writeFailures = new WeakMap();
  const cutOff = new WeakSet();

  function writeOutcome(error, { refused = [] } = {}) {
    if (error instanceof ApiError) {
      // No endpoint's answer, whatever its status: the gate turned the page away.
      // Closing local access ends the access of the page that asked for it, so a
      // second copy of that very change is answered like this too.
      if (error.reasonCode === GATE_CLOSED) return 'denied';
      const listed = typeof refused === 'function' ? refused(error) === true
        : refused.some((entry) => (typeof entry === 'number'
          ? entry === error.status && entry < 500
          : entry === error.reasonCode));
      if (listed) return cutOff.has(error) ? 'unknown' : 'refused';
    }
    return writeFailures.get(error) || 'unknown';
  }

  // How a closed local port answers everything once the browser's access ends.
  const GATE_CLOSED = 'local_access_closed';

  function statusOutcome(status, reasonCode) {
    if (status === 401 || status === 403) return 'denied';
    if (reasonCode === GATE_CLOSED) return 'denied';
    return status === 0 || GATEWAY_STATUSES.has(status) ? 'transient' : 'failed';
  }

  // How often the link was lost and the page hidden. Either can cut off a change
  // on its way. The browser may then send it again by itself, and a refusal of the
  // second copy says nothing about the first. The change's name settles that for
  // the journal's own refusals, unless a restart, which loses the link, has made
  // it forget the name. It doesn't for whoever decides on access before the names
  // are looked at: that is `denied`, not a refusal of the change. And the phone's
  // proxy knows no names.
  let cuts = null;
  function cutsSoFar() {
    if (!cuts) {
      cuts = { lost: 0, hidden: 0 };
      document.addEventListener('visibilitychange', () => { if (document.hidden) cuts.hidden += 1; });
      window.appEvents?.onLink((lost) => { if (lost) cuts.lost += 1; });
    }
    return { ...cuts };
  }

  async function apiJson(url, opts) {
    const { fetchOptions, noAuthRedirect, scope, bounds, retry, early, usable, keep, resumes } = normalizeRequestOptions(opts);
    const method = String(fetchOptions.method || 'GET').toUpperCase();
    const generation = method === 'GET' && scope !== 'shell' ? viewGeneration.signal : null;
    const callerSignal = fetchOptions.signal || null;
    const before = method === 'GET' ? null : cutsSoFar();
    delete fetchOptions.signal;
    // A caller that aborted knows why it has no answer, and the reason it gets
    // back can be one object shared by many requests, so nothing is noted on it.
    // Nor on a bare value, which a map can't hold: the caller still gets it.
    const noted = (error, outcome) => {
      const holds = error !== null && typeof error === 'object';
      if (!holds || callerSignal?.aborted) return error;
      if (method === 'GET') {
        outcomes.set(error, outcome);
        return error;
      }
      const byProxy = error.cause === 'loopback_refused';
      const now = cutsSoFar();
      const cut = now.lost !== before.lost || (byProxy && now.hidden !== before.hidden);
      if (cut) cutOff.add(error);
      if (outcome === 'denied') {
        writeFailures.set(error, !byProxy ? 'denied' : cut ? 'unknown' : 'not_sent');
      }
      return error;
    };
    // Writes take no deadline: abandoning one would leave its outcome unknown.
    const requestBounds = bounds !== undefined ? bounds : (method === 'GET' ? undefined : null);
    const sent = window.solDashboardHost?.sending();
    let request;
    try {
      request = await boundedRequest(url, fetchOptions, {
        bounds: requestBounds,
        retry,
        early,
        usable,
        resumes,
        signals: [callerSignal, generation]
      });
    } catch (error) {
      if (generation?.aborted && !callerSignal?.aborted) return never();
      if (error instanceof ReadDeadlineError) {
        pushApiErrorToConsole(new ApiError({
          status: 0,
          statusText: '',
          serverMessage: error.message,
          url,
          cause: 'deadline',
          timestamp: Date.now()
        }), url, fetchOptions);
      }
      throw noted(error, 'transient');
    }
    if (generation?.aborted && !callerSignal?.aborted) {
      request.discard();
      return never();
    }
    const { response } = request;

    if (isLoopbackRefusal(response)) {
      request.discard();
      const apiError = new ApiError({
        status: response.status,
        statusText: response.statusText,
        serverMessage: window.CONVEY_COPY?.CONSOLE_SUMMARY_REQUEST_FAILED || window.JournalI18n.render('journal.window.shared.api.window.explanation.couldn.t.finish.that.request'),
        url: url,
        cause: 'loopback_refused',
        timestamp: Date.now()
      });
      pushApiErrorToConsole(apiError, url, fetchOptions);
      // A change that was refused never left the phone. The owner can send it
      // again, so what they typed is worth more than a new page.
      if (method !== 'GET') window.solDashboardHost?.restoreAccess(sent);
      else if (isGatewayFailure(response)) throw noted(apiError, 'transient');
      else if (!noAuthRedirect) recoverFromLoopbackRefusal();
      throw noted(apiError, 'denied');
    }

    if ((response.status === 401 || response.status === 403) && !noAuthRedirect) {
      request.discard();
      const correlationId = response?.headers?.get('X-Solstone-Request-Id') || '';
      const timestamp = Date.now();
      accessEnded('/');
      const apiError = new ApiError({
        status: response.status,
        statusText: response.statusText,
        serverMessage: window.JournalI18n.render('journal.window.shared.api.authentication.required'),
        url: url,
        correlationId,
        timestamp
      });
      pushApiErrorToConsole(apiError, url, fetchOptions);
      throw noted(apiError, 'denied');
    }

    // The session gate answers every app route with a redirect to /init until
    // setup finishes; fetch follows it and gets the setup page, not JSON.
    if (response.redirected && isSetupUrl(response.url)) {
      request.discard();
      const apiError = new ApiError({
        status: response.status,
        statusText: response.statusText,
        serverMessage: window.CONVEY_COPY?.CONSOLE_SUMMARY_REQUEST_FAILED || window.JournalI18n.render('journal.window.shared.api.window.explanation.couldn.t.finish.that.request'),
        url: url,
        cause: 'setup_required',
        correlationId: response.headers.get('X-Solstone-Request-Id') || '',
        timestamp: Date.now()
      });
      pushApiErrorToConsole(apiError, url, fetchOptions);
      accessEnded(response.url);
      throw noted(apiError, 'denied');
    }

    let text;
    try {
      text = await request.readText();
    } catch (error) {
      if (generation?.aborted && !callerSignal?.aborted) return never();
      if (error instanceof ReadDeadlineError) {
        pushApiErrorToConsole(new ApiError({
          status: response.status,
          statusText: response.statusText,
          serverMessage: error.message,
          url,
          cause: 'deadline',
          timestamp: Date.now()
        }), url, fetchOptions);
      }
      // The status had arrived; losing the body behind it doesn't undo it.
      throw noted(error, response.ok ? 'transient' : statusOutcome(response.status));
    }
    if (generation?.aborted && !callerSignal?.aborted) return never();

    if (!response.ok) {
      let payload = null;
      if (text !== '') {
        const parsed = parseJsonPayload(text);
        payload = parsed.ok ? parsed.payload : null;
      }
      // Only the journal's own words count: a proxy can answer with the same
      // status and a page of its own.
      if (payload && usable.includes(response.status)) {
        keep(response, text);
        return payload;
      }
      const payloadError = typeof payload?.error === 'string' && payload.error.trim() ? payload.error.trim() : '';
      const payloadMessage = typeof payload?.message === 'string' && payload.message.trim() ? payload.message.trim() : '';
      const explained = payloadError || payloadMessage;
      const serverMessage = explained || window.JournalI18n.render('journal.window.shared.api.request.failed');
      const correlationId = response.headers.get('X-Solstone-Request-Id') || '';
      const timestamp = Date.now();
      const reasonCode = payload?.reason_code ?? null;
      const rawDetail = payload?.detail ?? null;
      const apiError = new ApiError({
        status: response.status,
        statusText: response.statusText,
        serverMessage,
        explained: Boolean(explained),
        url: url,
        correlationId,
        timestamp,
        reasonCode,
        rawDetail,
        payload
      });
      pushApiErrorToConsole(apiError, url, fetchOptions);
      throw noted(apiError, statusOutcome(response.status, reasonCode));
    }

    const parsed = parseJsonPayload(text);
    if (parsed.ok) {
      keep?.(response, text);
      return parsed.payload;
    }

    const correlationId = response.headers.get('X-Solstone-Request-Id') || '';
    const timestamp = Date.now();
    const apiError = new ApiError({
      status: response.status,
      statusText: response.statusText,
      serverMessage: window.JournalI18n.render('journal.window.shared.api.malformed.response'),
      url: url,
      cause: 'parse',
      correlationId,
      timestamp
    });
    pushApiErrorToConsole(apiError, url, fetchOptions);
    throw apiError;
  }

  function saveControl({
    el,
    fetchArgs,
    revertOnError = true,
    onSuccess,
    onError,
    errorHost,
    readValue,
    writeValue,
    failureText = ''
  }) {
    if (!el) {
      throw new Error('saveControl requires an element');
    }

    const hasCustomReader = typeof readValue === 'function';
    const reader = hasCustomReader ? readValue : readControlValue;
    const writer = typeof writeValue === 'function' ? writeValue : writeControlValue;
    const previousValue = hasCustomReader
      ? reader(el)
      : (savedControlValues.has(el) ? savedControlValues.get(el) : getInitialControlValue(el));

    const promise = (async () => {
      try {
        const result = Array.isArray(fetchArgs)
          ? await apiJson(fetchArgs[0], fetchArgs[1])
          : await fetchArgs();
        savedControlValues.set(el, readControlValue(el));
        clearControlError(el, errorHost);
        if (typeof onSuccess === 'function') {
          onSuccess(result);
        }
        return result;
      } catch (error) {
        // Without a reply it may be saved, so the control keeps what the owner chose.
        const unsure = writeOutcome(error, { refused: ({ status }) => status >= 400 && status < 500 }) === 'unknown';
        if (revertOnError !== false && !unsure) {
          writer(el, previousValue);
        }
        // A caller that knows what didn't happen says so, unless the journal
        // gave its own reason.
        const reason = error instanceof ApiError && error.explained ? error.serverMessage : '';
        const serverMessage = reason || (unsure ? window.SolWrites?.unsettledText('unconfirmed') : failureText)
          || window.JournalI18n.render('journal.window.shared.api.request.failed');
        renderControlError(el, errorHost, serverMessage);
        if (typeof onError === 'function') {
          onError(error);
        }
        throw error;
      }
    })();

    return promise;
  }

  window.ApiError = ApiError;
  window.ReadDeadlineError = ReadDeadlineError;
  window.boundedRequest = boundedRequest;
  window.neededAnswer = neededAnswer;
  window.noteUnanswered = noteUnanswered;
  window.installEarly = installEarly;
  window.beginViewGeneration = beginViewGeneration;
  window.claimEarlyView = claimEarlyView;
  window.settleEarly = settleEarly;
  window.READ_BOUNDS = { read: READ_BOUNDS, coalesced: COALESCED_READ_BOUNDS };
  window.apiJson = apiJson;
  window.readOutcome = readOutcome;
  window.writeOutcome = writeOutcome;
  window.isLoopbackRefusal = isLoopbackRefusal;
  window.isGatewayFailure = isGatewayFailure;
  window.accessEnded = accessEnded;
  window.recoverFromLoopbackRefusal = recoverFromLoopbackRefusal;
  window.recoverFromStaleAsset = recoverFromStaleAsset;
  window.reloadOnce = reloadOnce;
  window.saveControl = saveControl;
})();
