// SPDX-License-Identifier: AGPL-3.0-only
// Copyright (c) 2026 sol pbc

/**
 * Callosum SSE Bridge
 *
 * Connects to /sse/events and broadcasts Callosum events to registered listeners.
 * Provides window.appEvents API for subscribing to events by tract.
 */
(function(){
  // The status marks sit beside this script in its asset tree. Under a hashed
  // address they resolve hashed too, so a repeat visit takes them from cache;
  // anywhere else they keep their stable path.
  const STATUS_MARKS = (() => {
    try {
      const src = document.currentScript && document.currentScript.src;
      if (src && /^\/static\/[0-9a-f]{16}\//.test(new URL(src).pathname)) {
        return new URL('sol-status/', src).pathname;
      }
    } catch (_) {}
    return '/static/sol-status/';
  })();
  const DISCONNECT_FIRST_PHASE_MS = 5000;
  const DISCONNECT_SECOND_PHASE_MS = 30000;
  const listeners = {};
  const parseErrorHandlers = new Set();
  const connectionStateHandlers = new Set();
  let eventSource;
  let statusIcon = null;

  // Connection metrics
  let connectedAt = null;
  let lastMessageAt = null;
  let connectionState = 'disconnected';
  let lastCaptureStatus = null;
  let lastRenderedStem = null;
  let lastRenderedConnecting = null;
  let disconnectTimerId = null;
  let disconnectCardId = null;
  let disconnectSecondPhaseTimerId = null;
  let firstDisconnectAt = null;
  let disconnectSecondPhase = false;
  let reconnectAttempts = [];

  function getTractListeners(tract) {
    if (!listeners[tract]) {
      listeners[tract] = [];
    }
    return listeners[tract];
  }

  function notifyParseError(error, rawPayload) {
    parseErrorHandlers.forEach(handler => {
      try {
        handler(error, rawPayload);
      } catch (handlerError) {
        if (typeof window.logError === 'function') {
          window.logError(handlerError, { context: 'sse-parse-handler' });
        }
      }
    });

    if (typeof window.logError === 'function') {
      window.logError(error, { context: 'sse-parse' });
    }
  }

  function notifyConnectionState() {
    const payload = { connected: connectionState === 'connected', state: connectionState };
    connectionStateHandlers.forEach(handler => {
      try {
        handler(payload);
      } catch (handlerError) {
        if (typeof window.logError === 'function') {
          window.logError(handlerError, { context: 'sse-connection-handler' });
        }
      }
    });
  }

  function createPendingController(options) {
    const pending = new Map();
    const hasTimeout = Number.isFinite(options.timeout) && options.timeout > 0;
    const onTimeout = typeof options.onTimeout === 'function' ? options.onTimeout : null;

    return {
      track(correlationId) {
        if (!hasTimeout || !onTimeout || correlationId == null) {
          return correlationId;
        }
        this.clear(correlationId);
        const timeoutId = window.setTimeout(() => {
          pending.delete(correlationId);
          onTimeout(correlationId);
        }, options.timeout);
        pending.set(correlationId, timeoutId);
        return correlationId;
      },

      clear(correlationId) {
        if (correlationId == null) {
          return;
        }
        const timeoutId = pending.get(correlationId);
        if (timeoutId) {
          window.clearTimeout(timeoutId);
          pending.delete(correlationId);
        }
      },

      clearAll() {
        pending.forEach(timeoutId => window.clearTimeout(timeoutId));
        pending.clear();
      }
    };
  }

  function getCorrelationId(msg, correlationKey) {
    if (!msg) {
      return undefined;
    }
    if (typeof correlationKey === 'function') {
      return correlationKey(msg);
    }
    return msg[correlationKey || 'use_id'];
  }

  function validateSchema(msg, schema) {
    if (!schema) {
      return;
    }
    if (Array.isArray(schema)) {
      const missing = schema.filter(key => msg == null || msg[key] === undefined);
      if (missing.length > 0) {
        throw new Error(`Missing required SSE field(s): ${missing.join(', ')}`);
      }
      return;
    }
    if (typeof schema === 'function') {
      const result = schema(msg);
      if (result === false) {
        throw new Error('SSE schema validation failed');
      }
    }
  }

  function createListenerRecord(fn, options) {
    return {
      fn,
      options,
      pending: createPendingController(options)
    };
  }

  function addListenerRecord(tract, record) {
    getTractListeners(tract).push(record);
  }

  function removeListenerRecord(tract, record) {
    if (!listeners[tract]) {
      return;
    }
    record.pending.clearAll();
    listeners[tract] = listeners[tract].filter(candidate => candidate !== record);
  }

  function dispatchToRecords(tract, msg) {
    const records = listeners[tract];
    if (!records || records.length === 0) {
      return;
    }

    records.slice().forEach(record => {
      try {
        const correlationId = getCorrelationId(msg, record.options.correlationKey);
        if (correlationId != null) {
          record.pending.clear(correlationId);
        }

        validateSchema(msg, record.options.schema);
        record.fn(msg);
      } catch (err) {
        if (record.options.schema) {
          if (typeof record.options.onDrop === 'function') {
            try {
              record.options.onDrop(msg, err);
            } catch (dropError) {
              if (typeof window.logError === 'function') {
                window.logError(dropError, { context: 'sse-drop' });
              }
            }
          }
          notifyParseError(err, msg);
          return;
        }

        console.error(`[SSE] Error in ${tract} listener:`, err);
      }
    });
  }

  // STATUS_MAP is JSON-shaped on purpose because a --lib contract test in this
  // crate extracts and asserts it.
  const STATUS_MAP = [
    {"ws": "connecting", "capture": "*", "unviewed": "*", "variant": "mark-connecting", "label_message": "journal.window.shared.websocket.label.connecting"},
    {"ws": "connected", "capture": null, "unviewed": "*", "variant": "mark-connecting", "label_message": "journal.window.shared.websocket.label.connecting"},
    {"ws": "disconnected", "capture": "*", "unviewed": "*", "variant": "mark-offline", "label_message": "journal.window.shared.websocket.label.disconnected"},
    {"ws": "*", "capture": "degraded", "unviewed": "*", "variant": "mark-attention", "label_message": "journal.window.shared.websocket.label.a.device.needs.attention"},
    {"ws": "*", "capture": "*", "unviewed": true, "variant": "mark-attention", "label_message": "journal.window.shared.websocket.label.attention"},
    {"ws": "*", "capture": "offline", "unviewed": "*", "variant": "mark-paused", "label_message": "journal.window.shared.websocket.label.a.device.hasn.t.added.recently"},
    {"ws": "*", "capture": "stale", "unviewed": "*", "variant": "mark-paused", "label_message": "journal.window.shared.websocket.label.a.device.hasn.t.added.recently"},
    {"ws": "*", "capture": "no_clients", "unviewed": "*", "variant": "mark-paused", "label_message": "journal.window.shared.websocket.label.no.devices.connected"},
    {"ws": "*", "capture": "active", "unviewed": "*", "variant": "mark", "label_message": "journal.window.shared.websocket.label.going.in"},
    {"ws": "*", "capture": "*", "unviewed": "*", "variant": "mark-offline", "label_message": "journal.window.shared.websocket.label.can.t.confirm"}
  ];

  function statusFieldMatches(expected, actual) {
    return expected === '*' || expected === actual;
  }

  function statusUnviewedMatches(expected, actual) {
    return expected === '*' || (expected === true && !!actual);
  }

  function deriveStatusMark(wsState, captureStatus, hasUnviewedNotifs) {
    for (const row of STATUS_MAP) {
      if (!statusFieldMatches(row.ws, wsState)) {
        continue;
      }
      if (!statusFieldMatches(row.capture, captureStatus)) {
        continue;
      }
      if (!statusUnviewedMatches(row.unviewed, hasUnviewedNotifs)) {
        continue;
      }
      return {
        variant: row.variant,
        connecting: row.variant === 'mark-connecting',
        labelMessage: row.label_message,
        label: window.JournalI18n.render(row.label_message)
      };
    }
    throw new Error('STATUS_MAP has no matching row');
  }

  // The animated mark is for a wait long enough to notice. A stream that
  // connects first never asks for the file at all.
  const CONNECTING_ANIMATION_DELAY_MS = 1500;
  let connectingSince = 0;
  let connectingAnimationTimer = null;

  function connectingAnimationDue(connecting) {
    if (!connecting) {
      connectingSince = 0;
      window.clearTimeout(connectingAnimationTimer);
      connectingAnimationTimer = null;
      return false;
    }
    if (!connectingSince) connectingSince = Date.now();
    const remaining = CONNECTING_ANIMATION_DELAY_MS - (Date.now() - connectingSince);
    if (remaining <= 0) return true;
    if (connectingAnimationTimer === null) {
      connectingAnimationTimer = window.setTimeout(() => {
        connectingAnimationTimer = null;
        renderStatusMark();
      }, remaining);
    }
    return false;
  }

  let lastPublishedStatusKey = '';

  function publishShellStatus(mark, stem) {
    const detail = {
      variant: mark.variant,
      stem,
      label: mark.label,
      labelMessage: mark.labelMessage,
      connecting: mark.connecting,
      wsState: connectionState,
      captureStatus: lastCaptureStatus,
      statusMarksBase: STATUS_MARKS
    };
    window.solShellStatus = detail;
    const nextKey = `${stem}|${mark.labelMessage}|${connectionState}|${String(lastCaptureStatus)}`;
    if (nextKey !== lastPublishedStatusKey) {
      lastPublishedStatusKey = nextKey;
      if (typeof window.dispatchEvent === 'function' && typeof window.CustomEvent === 'function') {
        try {
          window.dispatchEvent(new window.CustomEvent('sol:shell-status', { detail }));
        } catch (_) {}
      }
    }
  }

  function renderStatusMark() {
    if (!statusIcon) {
      statusIcon = document.querySelector('#status-instrument .status-icon');
    }

    const badge = statusIcon ? statusIcon.querySelector('#quiet-notif-badge') : null;
    const unviewedCount = window.AppServices?.quietNotifs?.unviewedCount?.();
    const hasUnviewed = typeof unviewedCount === 'number'
      ? unviewedCount > 0
      : (!!badge && badge.style.display !== 'none');
    const mark = deriveStatusMark(connectionState, lastCaptureStatus, hasUnviewed);
    if (window.appEvents) {
      window.appEvents.statusLabel = mark.label;
      window.appEvents.statusLabelMessage = mark.labelMessage;
    }

    const reduced = window.matchMedia?.('(prefers-reduced-motion: reduce)')?.matches;
    const stem = connectingAnimationDue(mark.connecting) && !reduced
      ? 'mark-connecting-animated'
      : mark.variant;
    publishShellStatus(mark, stem);

    if (!statusIcon) {
      lastRenderedStem = stem;
      lastRenderedConnecting = mark.connecting;
      window.updateStatusLabel?.();
      return;
    }

    if (stem === lastRenderedStem && mark.connecting === lastRenderedConnecting) {
      window.updateStatusLabel?.();
      return;
    }

    let img = statusIcon.querySelector('img.status-indicator');
    if (!img) {
      img = document.createElement('img');
      img.className = 'status-indicator';
      img.alt = '';
      img.setAttribute('aria-hidden', 'true');
      img.width = 22;
      img.height = 22;
      statusIcon.insertBefore(img, badge || statusIcon.firstChild);
    }
    if (!img.onerror) {
      img.onerror = () => {
        const stable = '/static/sol-status/' + img.dataset.stem + '.svg';
        if (img.dataset.stem && new URL(img.src, window.location.href).pathname !== stable) {
          img.src = stable;
          return;
        }
        img.style.visibility = 'hidden';
      };
    }

    img.style.visibility = '';
    img.dataset.stem = stem;
    img.src = STATUS_MARKS + stem + '.svg';
    img.classList.toggle('status-indicator--connecting', mark.connecting);
    lastRenderedStem = stem;
    lastRenderedConnecting = mark.connecting;
    window.updateStatusLabel?.();
  }

  function updateStatusIcon(state) {
    if (!statusIcon) {
      statusIcon = document.querySelector('#status-instrument .status-icon');
    }

    const previousState = connectionState;
    connectionState = state;
    if (previousState !== state) {
      notifyConnectionState();
    }
    renderStatusMark();
  }

	  function reconnectAttemptDetails() {
	    if (!reconnectAttempts.length) return window.JournalI18n.render('journal.window.shared.websocket.reconnect.failed.no.history');
	    const formatTime = ts => {
	      if (window.JournalClock) {
	        return window.JournalClock.formatInstant(ts, { hour: '2-digit', minute: '2-digit', second: '2-digit' });
	      }
	      return new Date(ts).toLocaleTimeString([], { hour: '2-digit', minute: '2-digit', second: '2-digit' });
	    };
	    return window.JournalI18n.render('journal.window.shared.websocket.reconnect.failed.history', [['attempt_times', reconnectAttempts.map(formatTime).join(', ')]]);
	  }

	  function enterDisconnectSecondPhase() {
	    if (
	      disconnectSecondPhase
	      || disconnectCardId === null
	      || firstDisconnectAt === null
	      || Date.now() - firstDisconnectAt < DISCONNECT_SECOND_PHASE_MS
	    ) {
	      return;
	    }
	    disconnectSecondPhase = true;
	    window.AppServices?.notifications?.update(disconnectCardId, {
	      title: window.JournalI18n.render('journal.window.shared.websocket.title.connection.lost'),
	      message: window.JournalI18n.render('journal.window.shared.websocket.message.last.reconnect.attempt.failed'),
	      buttons: [
	        {
	          label: window.JournalI18n.render('journal.window.shared.websocket.label.reconnect.now'),
	          onClick: () => reconnectNow(),
	          dismiss: false
	        },
	        {
	          label: window.JournalI18n.render('journal.window.shared.websocket.label.show.details'),
	          onClick: (notification) => {
	            window.AppServices?.notifications?.update(notification.id, {
	              message: reconnectAttemptDetails()
	            });
	          },
	          dismiss: false
	        }
	      ]
	    });
	  }

  // The stream sends a named heartbeat every few seconds, so silence means
  // something. After SUSPECT_SILENCE_MS with no event the page asks the
  // journal a trivial question: an answer means the stream alone is dead and
  // is opened again; a refusal means the sign-in is gone; no answer means the
  // link is down, and the question is asked again on a backoff. Whatever else
  // is pending, "connected" is never shown after HARD_SILENCE_MS of silence.
  const SUSPECT_SILENCE_MS = 15000;
  const HARD_SILENCE_MS = 40000;
  const WATCH_INTERVAL_MS = 2500;
  // A page coming back to the foreground has its buffered events delivered
  // first; give them a moment before reading the silence as a failure.
  const RETURN_GRACE_MS = 3000;
  const PROBE_URL = '/api/system/about';
  const PROBE_BOUNDS = { firstByteMs: 10000, stallMs: 10000 };
  const PROBE_DELAYS_MS = [1000, 2000, 4000, 8000, 15000];
  let lastEventAt = 0;
  let busConnected = false;
  let watchTimer = null;
  let probing = false;
  let probeAttempt = 0;
  let probeTimer = null;
  let visibleSince = 0;
  let serverBuild = null;
  let buildChanged = false;
  let marksPrefetched = false;

  function heardFromStream() {
    lastEventAt = Date.now();
    probeAttempt = 0;
    window.clearTimeout(probeTimer);
    probeTimer = null;
  }

  // The marks a lost link can show are fetched while the link is still up,
  // so the page has them when it needs them.
  function prefetchStatusMarks() {
    if (marksPrefetched) return;
    marksPrefetched = true;
    const start = () => {
      if (typeof fetch !== 'function') return;
      for (const stem of ['mark-offline', 'mark-connecting', 'mark-connecting-animated']) {
        fetch(STATUS_MARKS + stem + '.svg', { credentials: 'same-origin', priority: 'low' })
          .then((response) => response.arrayBuffer())
          .catch(() => {});
      }
    };
    if (window.requestIdleCallback) {
      window.requestIdleCallback(start, { timeout: 2000 });
    } else {
      setTimeout(start, 2000);
    }
  }

  function linkLost() {
    connectedAt = null;
    lastMessageAt = null;
    updateStatusIcon('disconnected');
    if (firstDisconnectAt === null) {
      firstDisconnectAt = Date.now();
      disconnectSecondPhase = false;
    }
    reconnectAttempts.push(Date.now());
    reconnectAttempts = reconnectAttempts.slice(-5);

    if (!disconnectTimerId && disconnectCardId === null) {
      disconnectTimerId = setTimeout(() => {
        disconnectTimerId = null;
        const id = window.AppServices?.notifications?.show({
          app: 'system',
          icon: 'triangle-alert',
          title: window.JournalI18n.render('journal.window.shared.websocket.title.connection.lost'),
          message: window.JournalI18n.render('journal.window.shared.websocket.message.reconnecting.some.features.may.be.delayed'),
          dismissible: false
        });
        if (id != null) {
          disconnectCardId = id;
        }
      }, DISCONNECT_FIRST_PHASE_MS);
    }

    if (!disconnectSecondPhaseTimerId) {
      disconnectSecondPhaseTimerId = setTimeout(() => {
        disconnectSecondPhaseTimerId = null;
        enterDisconnectSecondPhase();
      }, DISCONNECT_SECOND_PHASE_MS);
    }
    enterDisconnectSecondPhase();
  }

  function scheduleProbe() {
    const base = PROBE_DELAYS_MS[Math.min(probeAttempt, PROBE_DELAYS_MS.length - 1)];
    probeAttempt += 1;
    window.clearTimeout(probeTimer);
    probeTimer = window.setTimeout(() => {
      probeTimer = null;
      probe();
    }, Math.round(base * (0.7 + Math.random() * 0.6)));
  }

  // One question, asked on as many connections as a browser keeps to one
  // address. A link that dropped silently can leave the browser holding idle
  // connections that will never answer, and a single question can land on one
  // of them and wait out its bound. Each copy takes a different connection, so
  // whichever reaches the journal answers for all of them, and the rest are
  // stopped. The silent stream is closed first, so its connection is free.
  const PROBE_FANOUT = 6;

  function askOnce(signal) {
    if (window.boundedRequest) {
      return window.boundedRequest(PROBE_URL, { credentials: 'same-origin', cache: 'no-store' },
        { bounds: PROBE_BOUNDS, retry: false, signals: [signal] });
    }
    return fetch(PROBE_URL, { credentials: 'same-origin', cache: 'no-store', signal })
      .then((response) => ({ response, discard() {} }));
  }

  async function ask() {
    const stop = typeof AbortController === 'function' ? new AbortController() : null;
    const attempts = Array.from({ length: PROBE_FANOUT }, () => askOnce(stop?.signal));
    try {
      return await new Promise((resolve, reject) => {
        let failed = 0;
        attempts.forEach((attempt) => attempt.then(resolve, () => {
          failed += 1;
          if (failed === attempts.length) reject(new Error('no answer'));
        }));
      });
    } finally {
      stop?.abort();
      attempts.forEach((attempt) => attempt.then((request) => request.discard?.(), () => {}));
    }
  }

  async function probe() {
    if (probing) return;
    probing = true;
    let request = null;
    try {
      request = await ask();
    } catch (_) {
      request = null;
    } finally {
      probing = false;
    }
    window.appEvents.probeCount += 1;
    const response = request?.response;
    const askAgainNow = wokeDuringProbe;
    wokeDuringProbe = false;
    if (!response) {
      // No answer: the link is down. Ask again later, or at once if the
      // network came back while this question was out.
      if (connectionState !== 'disconnected') linkLost();
      if (askAgainNow) probe();
      else scheduleProbe();
      return;
    }
    if (window.isLoopbackRefusal?.(response)) {
      stopWatching();
      window.recoverFromLoopbackRefusal?.();
      return;
    }
    if (response.status === 401 || response.status === 403) {
      // The sign-in is gone; a new stream would be refused the same way.
      stopWatching();
      window.location.href = '/';
      return;
    }
    if (response.redirected && /^\/init(\/|$)/.test(new URL(response.url).pathname)) {
      stopWatching();
      window.location.href = response.url;
      return;
    }
    if (!response.ok) {
      if (connectionState !== 'disconnected') linkLost();
      scheduleProbe();
      return;
    }
    // The journal answers, so the stream alone is dead: open a new one.
    connect();
  }

  // The page is leaving for sign-in or setup: nothing more to ask.
  function stopWatching() {
    if (watchTimer !== null) {
      window.clearInterval(watchTimer);
      watchTimer = null;
    }
    window.clearTimeout(probeTimer);
    probeTimer = null;
    eventSource?.close();
    eventSource = null;
  }

  function watchStream() {
    if (!eventSource || document.hidden) return;
    const now = Date.now();
    const silence = now - lastEventAt;
    if (silence > HARD_SILENCE_MS && connectionState === 'connected') {
      linkLost();
    }
    if (probing || probeTimer !== null) return;
    if (now - visibleSince < RETURN_GRACE_MS) return;
    if (eventSource.readyState === 2 || silence > SUSPECT_SILENCE_MS) {
      // A silent stream is no longer trusted: it is closed, and the mark says
      // it is connecting until a new one is heard from.
      if (eventSource.readyState !== 2) {
        eventSource.close();
        if (connectionState === 'connected') updateStatusIcon('connecting');
      }
      // The first question goes at once; a stream that keeps failing after
      // the journal answered is asked about on the backoff, never in a loop.
      if (probeAttempt === 0) {
        probeAttempt = 1;
        probe();
      } else {
        scheduleProbe();
      }
    }
  }

  // The network coming back, or the page coming back into view, is the best
  // moment to ask again: a link that just returned shouldn't wait out the
  // backoff. Only a stream already known to be lost is asked about here; a
  // page that comes back to a stream that looked fine first gets a moment for
  // its buffered events (RETURN_GRACE_MS).
  let wokeDuringProbe = false;

  function streamKnownLost() {
    return probeTimer !== null
      || connectionState === 'disconnected'
      || (eventSource && eventSource.readyState === 2);
  }

  function wake() {
    if (!eventSource && watchTimer === null) return;
    if (!streamKnownLost()) return;
    probeAttempt = 0;
    window.clearTimeout(probeTimer);
    probeTimer = null;
    if (probing) {
      wokeDuringProbe = true;
      return;
    }
    probe();
  }

  document.addEventListener('visibilitychange', () => {
    if (document.hidden) return;
    visibleSince = Date.now();
    wake();
  });
  if (typeof window.addEventListener === 'function') {
    window.addEventListener('online', wake);
  }

  function connect() {
    if (eventSource) {
      eventSource.close();
    }
    window.clearTimeout(probeTimer);
    probeTimer = null;
    busConnected = false;
    lastEventAt = Date.now();
    updateStatusIcon('connecting');
    eventSource = new EventSource('/sse/events');
    if (watchTimer === null && typeof window.setInterval === 'function') {
      watchTimer = window.setInterval(watchStream, WATCH_INTERVAL_MS);
    }

    eventSource.onopen = () => {
      window.solDashboardLock?.refresh();
      lastEventAt = Date.now();
      updateStatusIcon('connecting');
    };

    function connected() {
      if (connectionState === 'connected') return;
      connectedAt = Date.now();
      updateStatusIcon('connected');
      prefetchStatusMarks();

      if (disconnectTimerId) {
        clearTimeout(disconnectTimerId);
        disconnectTimerId = null;
      }
      if (disconnectSecondPhaseTimerId) {
        clearTimeout(disconnectSecondPhaseTimerId);
        disconnectSecondPhaseTimerId = null;
      }
      firstDisconnectAt = null;
      disconnectSecondPhase = false;
      reconnectAttempts = [];

      if (disconnectCardId !== null) {
        window.AppServices?.notifications?.dismiss(disconnectCardId);
        const reconnectedId = window.AppServices?.notifications?.show({
          app: 'system',
          icon: 'check',
          title: window.JournalI18n.render('journal.window.shared.websocket.title.reconnected'),
          message: window.JournalI18n.render('journal.window.shared.websocket.message.live.updates.connected'),
          dismissible: true
        });
        if (reconnectedId != null) {
          setTimeout(() => window.AppServices?.notifications?.dismiss(reconnectedId), 3000);
        }
        disconnectCardId = null;
      }

      console.debug('[SSE] Connected to /sse/events');
    }

    // The journal names its build when the stream opens. A page that sees
    // the name change was loaded from an older build; its next mount loads
    // the whole page instead (mount-workspace.js).
    eventSource.addEventListener('hello', event => {
      heardFromStream();
      let hello;
      try {
        hello = JSON.parse(event.data);
      } catch (err) {
        notifyParseError(err, event.data);
        return;
      }
      const build = typeof hello?.server_build === 'string' ? hello.server_build : null;
      if (!build) return;
      if (serverBuild === null) {
        serverBuild = build;
      } else if (build !== serverBuild) {
        buildChanged = true;
      }
    });

    eventSource.addEventListener('heartbeat', event => {
      if (window.solDashboardLock) {
        let revision = null;
        try { revision = JSON.parse(event.data).dashboard_lock_revision; } catch (_) {}
        window.solDashboardLock.heartbeat(revision);
      }
      heardFromStream();
      if (busConnected && connectionState !== 'connected') connected();
    });

    eventSource.addEventListener('continuity', event => {
      heardFromStream();
      let continuity;
      try {
        continuity = JSON.parse(event.data);
      } catch (err) {
        notifyParseError(err, event.data);
        return;
      }
      if (continuity.state === 'connected') {
        busConnected = true;
        connected();
      } else {
        busConnected = false;
        connectedAt = null;
        lastMessageAt = null;
        updateStatusIcon(continuity.state === 'connecting' ? 'connecting' : 'disconnected');
      }
    });

    // Notice history names its invalidation. A default envelope is what marks
    // the bus connected; this event only tells the notice listeners to re-read.
    eventSource.addEventListener('changed', event => {
      let msg;
      try {
        msg = JSON.parse(event.data);
      } catch (_) {
        return;
      }
      if (!msg || msg.tract !== 'notifications' || msg.event !== 'changed') return;
      dispatchToRecords('notifications', msg);
    });

    eventSource.onerror = err => {
      busConnected = false;
      linkLost();
      // A lost stream is expected and handled here, so it isn't logged as
      // an error.
      console.warn('[SSE] stream lost; reconnecting', err);
    };

    eventSource.onmessage = event => {
      heardFromStream();

      let msg;
      try {
        msg = JSON.parse(event.data);
      } catch (err) {
        console.warn('[SSE] Failed to parse message:', err);
        notifyParseError(err, event.data);
        return;
      }

      // A fresh envelope also resumes delivery after a recoverable bus gap.
      // It does not restore any app's discarded status snapshot.
      busConnected = true;
      connected();
      lastMessageAt = Date.now();
      const tract = msg.tract;
      if (tract) {
        dispatchToRecords(tract, msg);
      }
      dispatchToRecords('*', msg);
    };
  }

  function reconnectNow() {
    probeAttempt = 0;
    probe();
  }

  window.renderStatusMark = renderStatusMark;

  window.appEvents = {
    statusLabel: window.JournalI18n.render('journal.window.shared.websocket.label.connecting'),
    statusLabelMessage: 'journal.window.shared.websocket.label.connecting',
    probeCount: 0,

    buildChanged() {
      return buildChanged;
    },

    serverBuild() {
      return serverBuild;
    },

    setCaptureStatus(status) {
      lastCaptureStatus = status ?? null;
      renderStatusMark();
    },

    /**
     * Listen for events from a specific tract or all events.
     *
     * @param {string} tract - Tract name ('cortex', 'observe', 'indexer', etc.) or '*' for all
     * @param {function|object} optionsOrFn - Callback or options object
     * @param {function} [fn] - Callback when using the `(tract, options, fn)` overload
     * @returns {function} Cleanup function with `.pending.track(correlationId)` and `.pending.clear(correlationId)`
     *
     * @example
     * const cleanup = window.appEvents.listen('importer', {
     *   schema: ['event', 'use_id'],
     *   timeout: 15000,
     *   onTimeout(useId) {
     *     console.warn('Importer request timed out:', useId);
     *   }
     * }, (msg) => {
     *   console.log('Importer event:', msg.event);
     * });
     * cleanup.pending.track('abc123');
     */
    listen(tract, optionsOrFn, fn) {
      const hasOptions = typeof optionsOrFn === 'object' && optionsOrFn !== null && typeof fn === 'function';
      const options = hasOptions ? optionsOrFn : {};
      const handler = hasOptions ? fn : optionsOrFn;

      if (typeof handler !== 'function') {
        throw new Error('appEvents.listen requires a callback');
      }

      const record = createListenerRecord(handler, {
        correlationKey: hasOptions ? options.correlationKey || 'use_id' : 'use_id',
        onDrop: hasOptions ? options.onDrop : null,
        onTimeout: hasOptions ? options.onTimeout : null,
        schema: hasOptions ? options.schema : null,
        timeout: hasOptions ? options.timeout : null
      });
      addListenerRecord(tract, record);

      const cleanup = () => {
        removeListenerRecord(tract, record);
      };
      cleanup.pending = record.pending;
      return cleanup;
    },

    unlisten(tract, fn) {
      if (!listeners[tract]) {
        return;
      }
      listeners[tract].slice().forEach(record => {
        if (record.fn === fn) {
          removeListenerRecord(tract, record);
        }
      });
    },

    onParseError(fn) {
      if (typeof fn !== 'function') {
        throw new Error('appEvents.onParseError requires a callback');
      }
      parseErrorHandlers.add(fn);
      return () => {
        parseErrorHandlers.delete(fn);
      };
    },

    onConnectionState(fn) {
      if (typeof fn !== 'function') {
        throw new Error('appEvents.onConnectionState requires a callback');
      }
      connectionStateHandlers.add(fn);
      fn({ connected: connectionState === 'connected', state: connectionState });
      return () => {
        connectionStateHandlers.delete(fn);
      };
    },

    getMetrics() {
      const now = Date.now();
      return {
        connected: connectionState === 'connected',
        state: connectionState,
        uptimeMs: connectedAt ? now - connectedAt : 0,
        lastMessageMs: lastMessageAt ? now - lastMessageAt : null,
        lastMessageAt: lastMessageAt,
        connectedAt: connectedAt
      };
    }
  };

  addListenerRecord('notification', createListenerRecord(function(msg) {
    window.AppServices?.notifications?.show(msg);
  }, {}));

  addListenerRecord('navigate', createListenerRecord(function(msg) {
    const path = window.AppServices?.sameOriginPath(msg.path);
    if (path) window.location.href = path;
  }, {}));

  if (document.readyState === 'loading') {
    document.addEventListener('DOMContentLoaded', connect);
  } else {
    connect();
  }
})();
