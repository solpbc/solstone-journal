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
  // How long something the owner pressed is held on a lost link before the
  // dialog says so.
  const DIALOG_DELAY_MS = 400;
  const DISCONNECT_SECOND_PHASE_MS = 30000;
  const RECONNECT_TICK_MS = 250;
  const RECONNECT_ANNOUNCE_DELAY_MS = 50;
  const listeners = {};
  const parseErrorHandlers = new Set();
  const connectionStateHandlers = new Set();
  let eventSource;
  // Whether another journal can have taken over unseen since this page had its first
  // answer. Before that there is none it could be parted from.
  // `streams`: how many it has tried since, with the one that was on its way then.
  // `down`: the one before had failed by then, so nothing was there to tell.
  // `unwatched`: it was shown or hidden since with none open or on its way. A page the
  // app prepared begins like that.
  // `quiet`: the one that is open hasn't been heard from since the page was shown.
  let reached = false;
  let streams = 0;
  let down = false;
  let unwatched = false;
  let quiet = false;
  let openings = 0;
  let statusIcon = null;

  // Connection metrics
  let connectedAt = null;
  let lastMessageAt = null;
  let connectionState = 'disconnected';
  let lastCaptureStatus = null;
  let lastRenderedStem = null;
  let lastRenderedConnecting = null;
  let disconnectLongOutageTimerId = null;
  let reconnectTickTimerId = null;
  let reconnectAnnounceTimerId = null;
  let reconnectRecoveryAnnounceTimerId = null;
  let firstDisconnectAt = null;
  let reconnectLongOutage = false;
  let reconnectModalOpen = false;
  let reconnectModalRefs = null;
  let reconnectPhase = 'trying';
  let reconnectAttemptCount = 0;
  let reconnectNextProbeAt = 0;
  let reconnectWaitTotalMs = 0;
  let announcedLongOutage = false;
  let announcedOffline = false;
  let stoppedForExit = false;
  let manualProbeConnecting = false;
  let transportLost = false;
  // The link is known to be lost: something was asked of the journal, nothing
  // answered, and nothing has since. A dropped stream or a browser that says
  // it is offline only prompts the question, because either can happen while
  // the journal still answers. This is what stops changes and holds moves.
  let unanswered = false;
  // Counts the parts of answers that arrived in this visit, so a question that
  // got nothing can tell that others got through meanwhile. That keeps the link
  // from being called lost. It never brings a lost one back.
  let arrivals = 0;
  // Counts the times the page was hidden or shown. A question belongs to the
  // visit it was asked in: a late answer to an older one, a refusal included,
  // may be from before the phone app restored the page's access.
  let visits = 0;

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

  // Hidden by the browser, or by the app this page is in.
  function outOfSight() {
    return document.hidden || window.solDashboardHost?.onScreen === false;
  }

  function isBrowserOffline() {
    return typeof navigator !== 'undefined' && navigator !== null && navigator.onLine === false;
  }

  function canMountReconnectModal() {
    return typeof document !== 'undefined'
      && document !== null
      && Boolean(document.body)
      && typeof document.createElement === 'function';
  }

  function ensureReconnectModal() {
    if (reconnectModalRefs) return reconnectModalRefs;
    if (!canMountReconnectModal()) return null;

    const overlay = document.createElement('div');
    overlay.id = 'reconnect-modal';
    overlay.className = 'modal reconnect-modal';
    overlay.setAttribute('role', 'dialog');
    overlay.setAttribute('aria-modal', 'true');
    overlay.setAttribute('aria-labelledby', 'reconnect-modal-title');
    overlay.setAttribute('tabindex', '-1');
    overlay.setAttribute('data-phase', 'trying');

    const card = document.createElement('div');
    card.className = 'reconnect-modal-card';

    const ring = document.createElement('div');
    ring.className = 'reconnect-modal-ring';
    ring.setAttribute('aria-hidden', 'true');
    ring.innerHTML = '<svg viewBox="0 0 40 40" aria-hidden="true">'
      + '<circle class="reconnect-ring-track" cx="20" cy="20" r="16"/>'
      + '<circle class="reconnect-ring-arc" cx="20" cy="20" r="16" stroke-dasharray="30 100.53" stroke-dashoffset="0"/>'
      + '<circle class="reconnect-ring-core" cx="20" cy="20" r="3"/>'
      + '<g class="reconnect-ring-offline">'
      + '<path d="M 10.5 32.5 A 16 16 0 0 1 10.5 7.5"/>'
      + '<path d="M 29.5 7.5 A 16 16 0 0 1 29.5 32.5"/>'
      + '<line x1="15" y1="25" x2="25" y2="15"/>'
      + '</g></svg>';

    const titleEl = document.createElement('h2');
    titleEl.id = 'reconnect-modal-title';
    titleEl.className = 'reconnect-modal-title';

    const statusEl = document.createElement('p');
    statusEl.className = 'reconnect-modal-status';
    statusEl.setAttribute('aria-live', 'off');

    const dotEl = document.createElement('span');
    dotEl.className = 'reconnect-modal-dot';
    dotEl.setAttribute('aria-hidden', 'true');

    const statusTextEl = document.createElement('span');
    statusTextEl.className = 'reconnect-modal-status-text';
    statusEl.appendChild(dotEl);
    statusEl.appendChild(statusTextEl);

    const trackEl = document.createElement('div');
    trackEl.className = 'reconnect-modal-track';
    trackEl.setAttribute('aria-hidden', 'true');

    const trackBarEl = document.createElement('div');
    trackBarEl.className = 'reconnect-modal-track-bar';
    trackEl.appendChild(trackBarEl);

    const unsavedEl = document.createElement('p');
    unsavedEl.className = 'reconnect-modal-unsaved';
    unsavedEl.setAttribute('role', 'alert');
    unsavedEl.hidden = true;

    const helperEl = document.createElement('p');
    helperEl.className = 'reconnect-modal-helper';
    helperEl.hidden = true;

    const actionsEl = document.createElement('div');
    actionsEl.className = 'reconnect-modal-actions';

    const tryBtn = document.createElement('button');
    tryBtn.type = 'button';
    tryBtn.className = 'reconnect-modal-try-now';
    tryBtn.addEventListener('click', () => reconnectNow());
    actionsEl.appendChild(tryBtn);

    const cancelBtn = document.createElement('button');
    cancelBtn.type = 'button';
    cancelBtn.className = 'reconnect-modal-cancel';
    cancelBtn.textContent = window.JournalI18n.render('journal.window.shared.question.visible.text.cancel');
    cancelBtn.addEventListener('click', cancelWanted);
    actionsEl.appendChild(cancelBtn);

    const liveEl = document.createElement('span');
    liveEl.id = 'reconnect-modal-live';
    liveEl.className = 'visually-hidden';
    liveEl.setAttribute('role', 'status');
    liveEl.setAttribute('aria-live', 'polite');
    liveEl.setAttribute('aria-atomic', 'true');

    card.appendChild(ring);
    card.appendChild(titleEl);
    card.appendChild(unsavedEl);
    card.appendChild(statusEl);
    card.appendChild(trackEl);
    card.appendChild(helperEl);
    card.appendChild(actionsEl);
    card.appendChild(liveEl);
    overlay.appendChild(card);

    reconnectModalRefs = {
      overlay,
      titleEl,
      unsavedEl,
      statusTextEl,
      trackBarEl,
      helperEl,
      tryBtn,
      liveEl
    };
    return reconnectModalRefs;
  }

  function isReconnectModalTop(overlay) {
    if (overlay.hasAttribute('data-convey-active-dialog')) return true;
    return !document.querySelector('[data-convey-active-dialog]');
  }

  // Intercept Escape in capture phase before lower dialogs (error box, report dialog).
  document.addEventListener('keydown', (event) => {
    if (event.key !== 'Escape' || !reconnectModalOpen || !reconnectModalRefs) return;
    if (document.documentElement?.hasAttribute?.('data-dashboard-covered')) return;
    if (!isReconnectModalTop(reconnectModalRefs.overlay)) return;
    event.preventDefault();
    if (typeof event.stopImmediatePropagation === 'function') {
      event.stopImmediatePropagation();
    } else if (typeof event.stopPropagation === 'function') {
      event.stopPropagation();
    }
    cancelWanted();
  }, true);

  function announceInReconnectModal(messageKey) {
    if (!reconnectModalRefs || !reconnectModalOpen) return;
    if (reconnectAnnounceTimerId !== null) {
      window.clearTimeout(reconnectAnnounceTimerId);
      reconnectAnnounceTimerId = null;
    }
    const text = window.JournalI18n.render(messageKey);
    reconnectModalRefs.liveEl.textContent = '';
    reconnectAnnounceTimerId = window.setTimeout(() => {
      reconnectAnnounceTimerId = null;
      if (!reconnectModalOpen || !reconnectModalRefs) return;
      reconnectModalRefs.liveEl.textContent = text;
    }, RECONNECT_ANNOUNCE_DELAY_MS);
  }

  function stopReconnectTick() {
    if (reconnectTickTimerId !== null) {
      window.clearInterval(reconnectTickTimerId);
      reconnectTickTimerId = null;
    }
  }

  function startReconnectTick() {
    if (
      reconnectTickTimerId !== null
      || outOfSight()
      || probeTimer === null
      || typeof window.setInterval !== 'function'
    ) {
      return;
    }
    reconnectTickTimerId = window.setInterval(() => {
      if (!reconnectModalOpen || reconnectPhase !== 'waiting' || outOfSight() || probeTimer === null) {
        stopReconnectTick();
        return;
      }
      renderReconnectModal();
    }, RECONNECT_TICK_MS);
  }

  function renderReconnectModal() {
    if (!reconnectModalOpen || !reconnectModalRefs) return;
    const refs = reconnectModalRefs;
    const connectingActive = connectionState === 'connecting'
      && probeTimer === null
      && Boolean(eventSource && eventSource.readyState !== 2)
      && (manualProbeConnecting || !isBrowserOffline());
    const phase = (probing || connectingActive)
      ? 'trying'
      : (isBrowserOffline() ? 'offline' : 'waiting');
    reconnectPhase = phase;
    refs.overlay.setAttribute('data-phase', phase);
    refs.titleEl.textContent = window.JournalI18n.render('journal.window.shared.websocket.modal.title');
    const unsaved = Array.from(wanted).some((entry) => entry.stopped);
    if (refs.unsavedEl.hidden === unsaved) {
      refs.unsavedEl.hidden = !unsaved;
      refs.unsavedEl.textContent = unsaved ? window.JournalI18n.render('journal.window.shared.change.not.saved') : '';
    }

    if (phase === 'trying') {
      stopReconnectTick();
      const attempt = Math.max(1, reconnectAttemptCount);
      refs.statusTextEl.textContent = window.JournalI18n.render(
        'journal.window.shared.websocket.modal.status.trying',
        [['attempt', String(attempt)]]
      );
      if (refs.trackBarEl.style) refs.trackBarEl.style.width = '';
      // Capture focus before disabling the button: real browsers drop focus to <body> on disable.
      const hadTryFocus = document.activeElement === refs.tryBtn;
      refs.tryBtn.disabled = true;
      refs.tryBtn.textContent = window.JournalI18n.render('journal.window.shared.websocket.modal.action.trying');
      if (reconnectLongOutage) {
        refs.helperEl.hidden = false;
        refs.helperEl.textContent = window.JournalI18n.render('journal.window.shared.websocket.modal.helper.long');
      } else {
        refs.helperEl.hidden = true;
        refs.helperEl.textContent = '';
      }
      if (hadTryFocus && typeof refs.overlay.focus === 'function') {
        refs.overlay.focus();
      }
      return;
    }

    if (phase === 'offline') {
      stopReconnectTick();
      refs.statusTextEl.textContent = window.JournalI18n.render('journal.window.shared.websocket.modal.offline.status');
      if (refs.trackBarEl.style) refs.trackBarEl.style.width = '';
      refs.helperEl.hidden = false;
      refs.helperEl.textContent = window.JournalI18n.render('journal.window.shared.websocket.modal.offline.helper');
      refs.tryBtn.disabled = false;
      refs.tryBtn.textContent = window.JournalI18n.render('journal.window.shared.websocket.modal.action.try.now');
      if (!announcedOffline) {
        announcedOffline = true;
        announceInReconnectModal('journal.window.shared.websocket.modal.sr.offline');
      }
      return;
    }

    // Waiting between automatic reconnect attempts.
    const remainingMs = Math.max(0, reconnectNextProbeAt - Date.now());
    const remainingSec = Math.max(1, Math.ceil(remainingMs / 1000));
    const attempts = Math.max(1, reconnectAttemptCount);
    const quantity = typeof window.JournalI18n.cardinalQuantity === 'function'
      ? window.JournalI18n.cardinalQuantity(attempts)
      : attempts;
    refs.statusTextEl.textContent = window.JournalI18n.render(
      'journal.window.shared.websocket.modal.status.waiting',
      [
        ['quantity', quantity],
        ['seconds', String(remainingSec)],
        ['attempts', String(attempts)]
      ]
    );
    const pct = reconnectWaitTotalMs > 0
      ? Math.max(4, Math.min(100, Math.round((remainingMs / reconnectWaitTotalMs) * 100)))
      : 0;
    if (refs.trackBarEl.style) refs.trackBarEl.style.width = `${pct}%`;
    refs.tryBtn.disabled = false;
    refs.tryBtn.textContent = window.JournalI18n.render('journal.window.shared.websocket.modal.action.try.now');
    if (reconnectLongOutage) {
      refs.helperEl.hidden = false;
      refs.helperEl.textContent = window.JournalI18n.render('journal.window.shared.websocket.modal.helper.long');
    } else {
      refs.helperEl.hidden = true;
      refs.helperEl.textContent = '';
    }
    startReconnectTick();
  }

  function armDisconnectTimers() {
    if (outOfSight() || connectionState === 'connected' || stoppedForExit) return;
    if (firstDisconnectAt === null) {
      firstDisconnectAt = Date.now();
      reconnectLongOutage = false;
      announcedLongOutage = false;
      announcedOffline = false;
    }
    if (!disconnectLongOutageTimerId && !reconnectLongOutage) {
      const remainingLong = Math.max(0, DISCONNECT_SECOND_PHASE_MS - (Date.now() - firstDisconnectAt));
      disconnectLongOutageTimerId = window.setTimeout(() => {
        disconnectLongOutageTimerId = null;
        enterLongOutagePhase();
      }, remainingLong);
    }
  }

  // What the owner pressed that the lost link is holding up. The dialog is for
  // these alone. A link that drops while nothing is wanted changes only the
  // status mark, so nobody reading is interrupted.
  const wanted = new Set();
  let dialogTimer = null;

  function offerDialog() {
    if (unanswered && wanted.size && !stoppedForExit && !outOfSight()) {
      if (reconnectModalOpen) renderReconnectModal();
      if (reconnectModalOpen || dialogTimer !== null) return;
      // Once for what waits. The app may be sleeping between its own tries.
      window.solDashboardHost?.wake('blocked');
      dialogTimer = window.setTimeout(() => {
        dialogTimer = null;
        openReconnectModal();
      }, DIALOG_DELAY_MS);
      return;
    }
    window.clearTimeout(dialogTimer);
    dialogTimer = null;
    closeReconnectModal(!unanswered);
  }

  // The owner gave up on what the dialog is about.
  function cancelWanted() {
    const all = Array.from(wanted);
    wanted.clear();
    offerDialog();
    all.forEach((entry) => entry.cancel?.());
  }

  function openReconnectModal() {
    const refs = ensureReconnectModal();
    if (!refs) return;
    if (reconnectRecoveryAnnounceTimerId !== null) {
      window.clearTimeout(reconnectRecoveryAnnounceTimerId);
      reconnectRecoveryAnnounceTimerId = null;
    }
    reconnectModalOpen = true;
    refs.overlay.hidden = false;
    // Place last in <body> so the modal layer stacks it above any open view dialog.
    document.body.appendChild(refs.overlay);
    renderReconnectModal();
    if (typeof window.ConveyModalLayer?.reconcile === 'function') {
      window.ConveyModalLayer.reconcile();
    }
    if (reconnectPhase !== 'offline') {
      announceInReconnectModal('journal.window.shared.websocket.modal.sr.lost');
    }
  }

  function ensureRecoveryLiveRegion() {
    if (!canMountReconnectModal()) return null;
    let el = document.getElementById('reconnect-recovery-live');
    if (!el) {
      el = document.createElement('span');
      el.id = 'reconnect-recovery-live';
      el.className = 'visually-hidden';
      el.setAttribute('role', 'status');
      el.setAttribute('aria-live', 'polite');
      el.setAttribute('aria-atomic', 'true');
      document.body.appendChild(el);
    }
    return el;
  }

  function closeReconnectModal(announceRecovered) {
    stopReconnectTick();
    if (reconnectAnnounceTimerId !== null) {
      window.clearTimeout(reconnectAnnounceTimerId);
      reconnectAnnounceTimerId = null;
    }
    const wasOpen = reconnectModalOpen;
    reconnectModalOpen = false;
    reconnectPhase = 'trying';
    if (reconnectModalRefs) {
      reconnectModalRefs.overlay.hidden = true;
      reconnectModalRefs.overlay.remove();
      reconnectModalRefs.liveEl.textContent = '';
    }
    if (wasOpen) {
      if (typeof window.ConveyModalLayer?.reconcile === 'function') {
        window.ConveyModalLayer.reconcile();
      }
      if (announceRecovered) {
        if (reconnectRecoveryAnnounceTimerId !== null) {
          window.clearTimeout(reconnectRecoveryAnnounceTimerId);
          reconnectRecoveryAnnounceTimerId = null;
        }
        const liveRegion = ensureRecoveryLiveRegion();
        if (liveRegion) {
          const text = window.JournalI18n.render('journal.window.shared.websocket.modal.sr.reconnected');
          liveRegion.textContent = '';
          reconnectRecoveryAnnounceTimerId = window.setTimeout(() => {
            reconnectRecoveryAnnounceTimerId = null;
            if (reconnectModalOpen || stoppedForExit) return;
            liveRegion.textContent = text;
          }, RECONNECT_ANNOUNCE_DELAY_MS);
        }
      }
    }
  }

  function enterLongOutagePhase() {
    if (
      reconnectLongOutage
      || firstDisconnectAt === null
      || connectionState === 'connected'
      || stoppedForExit
      || outOfSight()
      || Date.now() - firstDisconnectAt < DISCONNECT_SECOND_PHASE_MS
    ) {
      return;
    }
    reconnectLongOutage = true;
    renderReconnectModal();
    if (reconnectModalOpen && !announcedLongOutage && reconnectPhase !== 'offline') {
      announcedLongOutage = true;
      announceInReconnectModal('journal.window.shared.websocket.modal.sr.still.trying');
    }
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
  const PROBE_DELAYS_MS = [2000, 4000, 8000, 12000, 15000];
  let lastEventAt = 0;
  let busConnected = false;
  let watchTimer = null;
  let probing = false;
  let probeAttempt = 0;
  let probeTimer = null;
  let visibleSince = 0;
  // The build this page was served by, which the page itself names. Without a
  // name, the first build the stream reports stands in for it.
  let serverBuild = document.documentElement?.getAttribute?.('data-build') || null;
  let buildChanged = false;
  let marksPrefetched = false;

  function heardFromStream() {
    lastEventAt = Date.now();
    window.clearTimeout(probeTimer);
    probeTimer = null;
    answered();
    // Frames from before the page was seen again are delivered first.
    if (lastEventAt - visibleSince < RETURN_GRACE_MS) return;
    const again = quiet;
    quiet = false;
    if (again) window.dispatchEvent(new Event('sol-dashboard-journal-heard'));
    endVerify(true);
  }

  // Lost and back, for what must rest in between.
  const linkHandlers = new Set();

  function setUnanswered(next) {
    if (unanswered === next) return;
    unanswered = next;
    // A press the loss stopped is over once the link is back. What still
    // waits (a move) ends its own.
    const stopped = next ? [] : Array.from(wanted).filter((entry) => entry.stopped);
    stopped.forEach((entry) => wanted.delete(entry));
    offerDialog();
    linkHandlers.forEach((fn) => fn(next));
    if (stopped.length) stopped[0].onReturn();
  }

  // The link works: the stream opened or spoke, or a question asked here in
  // this visit was answered as it should be. Nothing else says so. Another
  // read's answer can come from the browser's cache, from before the page was
  // hidden, or be a refusal.
  function answered() {
    arrivals += 1;
    setUnanswered(false);
  }

  const trying = () => !!eventSource && eventSource.readyState !== 2 && !quiet;

  // The page has its first answer. With no stream on its way it asks for the name of its
  // journal at once, which is as good as together. Nothing asked later is.
  function reach() {
    if (reached) return;
    reached = true;
    streams = trying() ? 1 : 0;
    if (!eventSource || trying()) return;
    if (!window.solDashboardLock?.journalName) window.solDashboardLock?.refresh(true);
    down = true;
  }

  const unbroken = () => !reached || (!down && !unwatched && (streams === 0 || (streams === 1 && trying())));

  // The page was shown or hidden. The lock says so before it asks anything. A stream
  // that was open and is late can still speak up. One that was on its way for that long
  // can have come out at another journal, so it is as good as none.
  function turned() {
    const late = Date.now() - lastEventAt > HEARTBEAT_LATE_MS;
    if (!outOfSight() && eventSource?.readyState === 1 && late) quiet = true;
    if (reached && !(eventSource?.readyState === 1 || (eventSource?.readyState === 0 && !late))) unwatched = true;
  }

  // Nothing came from the journal: no answer, or a gateway's or the phone app's
  // that it couldn't reach it. Any other bad answer decides nothing.
  function silent(response) {
    return !response || window.isGatewayFailure(response);
  }

  // Whether the journal answers now, for a page that was out of use. A frame
  // on the stream says so, and so does one small question of its own, so a
  // quiet stream doesn't hold the page up. A question that fails is asked
  // again, until one is answered or `signal` ends the wait. It is asked for one
  // return only: nothing it hears after `signal` counts, and a refusal then
  // doesn't move the page.
  const verifying = new Set();

  function endVerify(usable) {
    Array.from(verifying).forEach((end) => end(usable));
  }

  function verify(signal) {
    if (unanswered || stoppedForExit || signal.aborted) return Promise.resolve(false);
    return new Promise((resolve) => {
      const stop = new AbortController();
      let attempt = 0;
      let timer = null;
      const end = (usable) => {
        if (!verifying.delete(end)) return;
        window.clearTimeout(timer);
        stop.abort();
        resolve(usable);
      };
      const again = () => {
        const delay = PROBE_DELAYS_MS[Math.min(attempt, PROBE_DELAYS_MS.length - 1)];
        attempt += 1;
        timer = window.setTimeout(question, delay);
      };
      const question = () => {
        askOnce(stop.signal).then((request) => {
          request.discard?.();
          if (!verifying.has(end)) return;
          if (leaveIfRefused(request.response)) end(false);
          else if (request.response.ok) end(true);
          else again();
        }, () => {
          if (verifying.has(end)) again();
        });
      };
      verifying.add(end);
      signal.addEventListener('abort', () => end(false), { once: true });
      question();
    });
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

  function clearDisconnectState(announceRecovered) {
    if (disconnectLongOutageTimerId) {
      window.clearTimeout(disconnectLongOutageTimerId);
      disconnectLongOutageTimerId = null;
    }
    firstDisconnectAt = null;
    reconnectLongOutage = false;
    reconnectAttemptCount = 0;
    reconnectNextProbeAt = 0;
    reconnectWaitTotalMs = 0;
    announcedLongOutage = false;
    announcedOffline = false;
    manualProbeConnecting = false;
    reconnectPhase = 'trying';
    closeReconnectModal(announceRecovered);
    transportLost = false;
  }

  function streamLost() {
    busConnected = false;
    supervisorHadCortex = false;
    latestStatusByTract.clear();
    connectedAt = null;
    lastMessageAt = null;
    manualProbeConnecting = false;
    transportLost = true;
    if (isBrowserOffline()) askWhileOffline();
    updateStatusIcon('disconnected');
    if (!outOfSight() || reconnectModalOpen) {
      armDisconnectTimers();
      enterLongOutagePhase();
      renderReconnectModal();
    }
  }

  function scheduleProbe() {
    if (stoppedForExit) return;
    if (isBrowserOffline()) {
      window.clearTimeout(probeTimer);
      probeTimer = null;
      reconnectNextProbeAt = 0;
      reconnectWaitTotalMs = 0;
      renderReconnectModal();
      return;
    }
    const index = Math.min(Math.max(0, probeAttempt - 1), PROBE_DELAYS_MS.length - 1);
    const delay = PROBE_DELAYS_MS[index];
    probeAttempt += 1;
    reconnectWaitTotalMs = delay;
    reconnectNextProbeAt = Date.now() + delay;
    window.clearTimeout(probeTimer);
    probeTimer = window.setTimeout(() => {
      probeTimer = null;
      reconnectNextProbeAt = 0;
      probe();
    }, delay);
    renderReconnectModal();
  }

  // A browser with no network still reaches a journal on its own computer, so
  // the journal goes on being asked. The dialog keeps saying what the browser
  // says until an answer comes.
  let offlineTimer = null;
  let offlineAsking = false;
  let offlineAttempt = 0;

  function stopAskingOffline() {
    window.clearTimeout(offlineTimer);
    offlineTimer = null;
    offlineAttempt = 0;
  }

  async function askWhileOffline() {
    if (offlineAsking || offlineTimer !== null) return;
    offlineAsking = true;
    const before = arrivals;
    const visit = visits;
    let response = null;
    try {
      const request = await askOnce();
      request.discard?.();
      response = request.response;
    } catch (_) {}
    offlineAsking = false;
    if (stoppedForExit || connectionState === 'connected' || !isBrowserOffline()) return;
    if (visit === visits && response?.ok) {
      answered();
      stopAskingOffline();
      manualProbeConnecting = true;
      connect();
      return;
    }
    if (visit === visits && response && leaveIfRefused(response)) return;
    if (visit === visits && silent(response) && arrivals === before) setUnanswered(true);
    const delay = PROBE_DELAYS_MS[Math.min(offlineAttempt, PROBE_DELAYS_MS.length - 1)];
    offlineAttempt += 1;
    offlineTimer = window.setTimeout(() => {
      offlineTimer = null;
      if (!stoppedForExit && !outOfSight() && isBrowserOffline()) askWhileOffline();
    }, delay);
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

  const questions = new Set();

  function endQuestions() {
    questions.forEach((stop) => stop.abort());
  }

  async function ask() {
    const stop = new AbortController();
    questions.add(stop);
    const attempts = Array.from({ length: PROBE_FANOUT }, () => askOnce(stop.signal));
    try {
      return await new Promise((resolve, reject) => {
        let failed = 0;
        attempts.forEach((attempt) => attempt.then(resolve, () => {
          failed += 1;
          if (failed === attempts.length) reject(new Error('no answer'));
        }));
      });
    } finally {
      questions.delete(stop);
      stop.abort();
      attempts.forEach((attempt) => attempt.then((request) => request.discard?.(), () => {}));
    }
  }

  // Asked when something just got no answer, before that is called a failure.
  // True: the journal answers. False: the link is lost, and known to be from
  // here on. Null: the page was hidden or shown meanwhile, so nothing is known.
  let checking = null;

  function checkLink() {
    if (unanswered) return Promise.resolve(false);
    checking ??= (async () => {
      const before = arrivals;
      const visit = visits;
      let response = null;
      try {
        response = (await ask()).response;
      } catch (_) {}
      checking = null;
      if (visit !== visits) return null;
      if (response?.ok) answered();
      else if (silent(response) && arrivals === before) {
        setUnanswered(true);
        giveUpStream();
      }
      return !unanswered;
    })();
    return checking;
  }

  // This question found the link lost while the stream may still look open. It
  // is given up like any lost one, so the same tries bring it back: on the
  // backoff, on "try now", and when the browser or the app says it is back.
  function giveUpStream() {
    if (!eventSource || probing || probeTimer !== null) return;
    eventSource.close();
    streamLost();
    if (outOfSight()) return;
    // It was the first of those tries.
    probeAttempt = Math.max(1, probeAttempt);
    reconnectAttemptCount += 1;
    scheduleProbe();
  }

  // The stream sends something every 5 s. One that is late says nothing by
  // itself, but it is reason enough to ask.
  const HEARTBEAT_LATE_MS = 6500;

  function heartbeatLate() {
    return eventSource?.readyState !== 1 || Date.now() - lastEventAt > HEARTBEAT_LATE_MS;
  }

  async function probe() {
    if (probing || stoppedForExit) return;
    probing = true;
    window.clearTimeout(probeTimer);
    probeTimer = null;
    reconnectNextProbeAt = 0;
    reconnectAttemptCount += 1;
    renderReconnectModal();
    const before = arrivals;
    const visit = visits;
    let request = null;
    try {
      request = await ask();
    } catch (_) {
      request = null;
    } finally {
      probing = false;
    }
    window.appEvents.probeCount += 1;
    // Hidden or shown since: this question is over, and a page on screen asks
    // a new one.
    const current = visit === visits;
    if (current && !stoppedForExit) {
      if (request?.response.ok) answered();
      else if (silent(request?.response) && arrivals === before) setUnanswered(true);
    }
    if (
      stoppedForExit
      || connectionState === 'connected'
      || (!transportLost && eventSource && eventSource.readyState !== 2)
    ) {
      return;
    }
    const response = request?.response;
    const askAgainNow = wokeDuringProbe;
    wokeDuringProbe = false;
    if (!current) {
      if (!outOfSight()) {
        if (isBrowserOffline()) askWhileOffline();
        else probe();
      }
      return;
    }
    if (!response) {
      // No answer: the link is down. Ask again later, or at once if the
      // network came back while this question was out.
      if (connectionState !== 'disconnected' || firstDisconnectAt === null) streamLost();
      if (askAgainNow && !isBrowserOffline()) probe();
      else scheduleProbe();
      return;
    }
    if (leaveIfRefused(response)) return;
    if (!response.ok) {
      if (connectionState !== 'disconnected' || firstDisconnectAt === null) streamLost();
      scheduleProbe();
      return;
    }
    // The journal answers, so the stream alone is dead: open a new one.
    manualProbeConnecting = isBrowserOffline();
    connect();
  }

  // An answer that says this page has no place here: the proxy of a phone app
  // that can't restore access refused it, the sign-in is gone (a new stream would be refused the same
  // way), or setup comes first.
  function leaveIfRefused(response) {
    if (window.isGatewayFailure(response)) return false;
    if (window.isLoopbackRefusal?.(response)) {
      // With work in hand, or loaded again a moment ago, the page stays. It has no link
      // then, says so, and goes on asking.
      if (window.recoverFromLoopbackRefusal?.() === false && !window.solDashboardLock?.left) return false;
      stopWatching();
      return true;
    }
    if (response.status === 401 || response.status === 403) {
      stopWatching();
      window.accessEnded('/');
      return true;
    }
    if (response.redirected && /^\/init(\/|$)/.test(new URL(response.url).pathname)) {
      stopWatching();
      window.accessEnded(response.url);
      return true;
    }
    return false;
  }

  // The page is leaving for sign-in or setup: nothing more to ask.
  function stopWatching() {
    stoppedForExit = true;
    if (watchTimer !== null) {
      window.clearInterval(watchTimer);
      watchTimer = null;
    }
    window.clearTimeout(probeTimer);
    probeTimer = null;
    stopAskingOffline();
    endVerify(false);
    if (disconnectLongOutageTimerId) {
      window.clearTimeout(disconnectLongOutageTimerId);
      disconnectLongOutageTimerId = null;
    }
    if (reconnectRecoveryAnnounceTimerId !== null) {
      window.clearTimeout(reconnectRecoveryAnnounceTimerId);
      reconnectRecoveryAnnounceTimerId = null;
    }
    closeReconnectModal(false);
    eventSource?.close();
    eventSource = null;
  }

  function watchStream() {
    if (!eventSource || outOfSight()) return;
    const now = Date.now();
    const silence = now - lastEventAt;
    if (silence > HARD_SILENCE_MS && connectionState === 'connected') {
      streamLost();
    }
    if (probing || probeTimer !== null) return;
    if (connectionState === 'disconnected' && isBrowserOffline()) return;
    if (now - visibleSince < RETURN_GRACE_MS) return;
    if (eventSource.readyState === 2 || silence > SUSPECT_SILENCE_MS) {
      // A silent stream is no longer trusted: it is closed. If the stream was
      // already trying to open/reconnect, treat the stall as a lost link so
      // disconnect timers and waiting/offline state update cleanly.
      const wasConnected = connectionState === 'connected';
      if (eventSource.readyState !== 2) {
        eventSource.close();
      }
      if (wasConnected) {
        updateStatusIcon('connecting');
      } else {
        streamLost();
      }
      if (isBrowserOffline() && connectionState === 'disconnected') {
        renderReconnectModal();
        return;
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
      || transportLost
      || (eventSource && eventSource.readyState === 2);
  }

  function wake() {
    if (stoppedForExit) return;
    if (!eventSource && watchTimer === null) return;
    if (!streamKnownLost()) return;
    if (connectionState === 'connecting' && eventSource && eventSource.readyState !== 2) {
      return;
    }
    if (isBrowserOffline()) {
      renderReconnectModal();
      return;
    }
    announcedOffline = false;
    probeAttempt = 1;
    window.clearTimeout(probeTimer);
    probeTimer = null;
    reconnectNextProbeAt = 0;
    if (probing) {
      wokeDuringProbe = true;
      return;
    }
    probe();
  }

  function handleOffline() {
    if (stoppedForExit) return;
    if (!reconnectModalOpen && !streamKnownLost() && connectionState !== 'connecting') return;
    manualProbeConnecting = false;
    if (connectionState === 'connecting' && eventSource && eventSource.readyState !== 2) {
      eventSource.close();
    }
    window.clearTimeout(probeTimer);
    probeTimer = null;
    reconnectNextProbeAt = 0;
    reconnectWaitTotalMs = 0;
    streamLost();
  }

  document.addEventListener('visibilitychange', seenOrHidden);

  // An app that takes the page off its screen also wants its stream ended. It
  // opens again when the page is shown.
  window.addEventListener('sol-host-state', () => {
    const { onScreen, retired } = window.solDashboardHost;
    if (retired) {
      stopWatching();
      return;
    }
    if (onScreen && !streamParked) {
      wake();
      return;
    }
    streamParked = !onScreen;
    seenOrHidden();
    if (onScreen) connect();
    else parkStream();
  });

  function parkStream() {
    window.clearTimeout(probeTimer);
    probeTimer = null;
    clearDisconnectState(false);
    eventSource?.close();
    eventSource = null;
    updateStatusIcon('connecting');
  }

  function seenOrHidden() {
    visits += 1;
    turned();
    endQuestions();
    stopAskingOffline();
    offerDialog();
    if (outOfSight()) {
      stopReconnectTick();
      return;
    }
    visibleSince = Date.now();
    if (isBrowserOffline() && transportLost) askWhileOffline();
    if (streamKnownLost() && !reconnectModalOpen) {
      armDisconnectTimers();
    } else if (reconnectModalOpen) {
      enterLongOutagePhase();
      renderReconnectModal();
    }
    wake();
  }
  if (typeof window.addEventListener === 'function') {
    window.addEventListener('online', wake);
    window.addEventListener('offline', handleOffline);
  }

  // The app has the page off its screen, so there is no stream.
  let streamParked = window.solDashboardHost?.onScreen === false;

  function connect() {
    if (streamParked) return;
    stoppedForExit = false;
    if (eventSource) {
      eventSource.close();
    }
    window.clearTimeout(probeTimer);
    probeTimer = null;
    stopAskingOffline();
    reconnectNextProbeAt = 0;
    busConnected = false;
    supervisorHadCortex = false;
    latestStatusByTract.clear();
    lastEventAt = Date.now();
    updateStatusIcon('connecting');
    const source = new EventSource('/sse/events');
    eventSource = source;
    streams += 1;
    quiet = false;
    if (watchTimer === null && typeof window.setInterval === 'function') {
      watchTimer = window.setInterval(watchStream, WATCH_INTERVAL_MS);
    }
    renderReconnectModal();

    source.onopen = () => {
      openings += 1;
      if (source !== eventSource) return;
      reach();
      window.solDashboardLock?.refresh(true);
      lastEventAt = Date.now();
      answered();
      updateStatusIcon('connecting');
    };

    function connected() {
      if (connectionState === 'connected') return;
      connectedAt = Date.now();
      probeAttempt = 0;

      updateStatusIcon('connected');
      prefetchStatusMarks();
      clearDisconnectState(true);

      console.debug('[SSE] Connected to /sse/events');
    }

    // The journal names its build when the stream opens. A page that sees
    // the name change was loaded from an older build; its next mount loads
    // the whole page instead (mount-workspace.js).
    source.addEventListener('hello', event => {
      if (source !== eventSource) return;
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

    source.addEventListener('heartbeat', event => {
      if (source !== eventSource) return;
      if (window.solDashboardLock) {
        let revision = null;
        try { revision = JSON.parse(event.data).dashboard_lock_revision; } catch (_) {}
        window.solDashboardLock.heartbeat(revision);
      }
      heardFromStream();
      if (busConnected && connectionState !== 'connected') connected();
    });

    source.addEventListener('continuity', event => {
      if (source !== eventSource) return;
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
        supervisorHadCortex = false;
        latestStatusByTract.clear();
        connectedAt = null;
        lastMessageAt = null;
        updateStatusIcon(continuity.state === 'connecting' ? 'connecting' : 'disconnected');
        if (continuity.state === 'unavailable' || continuity.state === 'gapped') {
          // The HTTP stream to the dashboard is live and serving; only the internal
          // event bus is unavailable/gapped, so clear any transport-lost modal.
          probeAttempt = 0;
          clearDisconnectState(false);
        }
      }
    });

    // Notice history names its invalidation. A default envelope is what marks
    // the bus connected; this event only tells the notice listeners to re-read.
    source.addEventListener('changed', event => {
      if (source !== eventSource) return;
      let msg;
      try {
        msg = JSON.parse(event.data);
      } catch (_) {
        return;
      }
      if (!msg || msg.tract !== 'notifications' || msg.event !== 'changed') return;
      dispatchToRecords('notifications', msg);
    });

    source.onerror = err => {
      if (source !== eventSource) return;
      busConnected = false;
      supervisorHadCortex = false;
      latestStatusByTract.clear();
      if (source.readyState !== 2) {
        source.close();
      }
      streamLost();
      if (!outOfSight() && !probing && probeTimer === null) {
        if (isBrowserOffline()) {
          renderReconnectModal();
        } else if (probeAttempt === 0) {
          probeAttempt = 1;
          probe();
        } else {
          scheduleProbe();
        }
      }
      // A lost stream is expected and handled here, so it isn't logged as
      // an error.
      console.warn('[SSE] stream lost; reconnecting', err);
    };

    source.onmessage = event => {
      if (source !== eventSource) return;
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
      if (tract === 'supervisor' && msg.event === 'status-error') {
        supervisorHadCortex = false;
        latestStatusByTract.clear();
      } else if (tract === 'supervisor' && msg.event === 'status') {
        latestStatusByTract.set('supervisor', { msg, at: lastMessageAt });
        const hasServices = Array.isArray(msg.services);
        const hasCortex = hasServices && msg.services.some(svc => svc && svc.name === 'cortex');
        const crashedCortex = Array.isArray(msg.crashed) && msg.crashed.some(svc => svc && svc.name === 'cortex');
        if (crashedCortex || (supervisorHadCortex && hasServices && !hasCortex)) {
          latestStatusByTract.delete('cortex');
        }
        if (hasServices) {
          supervisorHadCortex = hasCortex;
        }
      } else if (tract === 'cortex' && msg.event === 'status') {
        latestStatusByTract.set('cortex', { msg, at: lastMessageAt });
      }
      if (tract) {
        dispatchToRecords(tract, msg);
      }
      dispatchToRecords('*', msg);
    };
  }

  let supervisorHadCortex = false;
  const LATEST_STATUS_TTL_MS = 7000;
  const latestStatusByTract = new Map();

  function reconnectNow() {
    if (probing || connectionState === 'connected' || stoppedForExit) return;
    announcedOffline = false;
    probeAttempt = 1;
    window.clearTimeout(probeTimer);
    probeTimer = null;
    reconnectNextProbeAt = 0;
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

    // The link is known to be lost: something was asked, nothing answered, and
    // nothing has since.
    linkLost() {
      return unanswered;
    },

    // The stream that is open, or null. As long as it is the same one, nothing
    // came between the page and the journal.
    openStream: () => (eventSource?.readyState === 1 && !quiet ? eventSource : null),
    // How many have opened. One can have come and gone while a question was out.
    openings: () => openings,
    // Nothing can have come between the page and the journal since the journal first
    // answered. A name asked for while this holds is the page's own.
    unbroken,
    reach,
    turned,

    // For api.js: which visit a read belongs to, and that part of its answer
    // arrived.
    visit: () => visits,
    arriving(visit) {
      if (visit === visits) arrivals += 1;
      reach();
    },

    onLink(fn) {
      linkHandlers.add(fn);
      return () => { linkHandlers.delete(fn); };
    },

    verify,
    checkLink,
    heartbeatLate,

    // Something the owner pressed needs the link. While that is lost the dialog
    // says so, and `cancel` runs if they give up. Returns what ends the wait.
    // `stopped`: the press was a change that was turned away already. Nothing
    // waits, the dialog says it wasn't saved, and the link's return ends it.
    want(cancel, { stopped = false, onReturn = null } = {}) {
      const entry = { cancel, stopped, onReturn };
      wanted.add(entry);
      offerDialog();
      return () => {
        if (wanted.delete(entry)) offerDialog();
      };
    },

    latestStatus(tract) {
      if (!busConnected) return null;
      const entry = latestStatusByTract.get(tract);
      if (!entry || Date.now() - entry.at > LATEST_STATUS_TTL_MS) return null;
      return entry.msg;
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
    if (path && !window.solRouter.navigate(path)) window.location.href = path;
  }, {}));

  if (document.readyState === 'loading') {
    document.addEventListener('DOMContentLoaded', connect);
  } else {
    connect();
  }
})();
