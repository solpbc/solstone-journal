// SPDX-License-Identifier: AGPL-3.0-only
// Copyright (c) 2026 sol pbc

// Navigation status and inline Health details
window.whenShellReady(() => {
  const statusPane = document.getElementById('status-pane');
  const statusConsoleLink = document.getElementById('status-pane-console-link');
  const liveRegion = document.getElementById('status-live-region');
  let statusPaneOpen = false;
  let lastCaptureStatusForPane = null;
  let systemStatusSeq = 0;
  let _lastHistoryLen = -1;

  // G3-204: the status map's silent-device row is a fixed singular label, and
  // health's banner counts the devices from the rollup. One screen was stating
  // the same fact twice with two different numbers. Both now read the count
  // from the one rollup this pane already fetches.
  const SILENT_DEVICE_MESSAGE = 'journal.window.shared.websocket.label.a.device.hasn.t.added.recently';
  const CONNECTION_STATES = {
    connected: 'journal.window.shared.websocket.message.live.updates.connected',
    connecting: 'journal.window.shared.websocket.label.connecting',
    disconnected: 'journal.window.shared.websocket.label.disconnected',
  };
  let silentDeviceCount = 0;
  function statusLabelText() {
    const label = window.appEvents?.statusLabel || window.JournalI18n.render('journal.window.shared.websocket.label.connecting');
    if (window.appEvents?.statusLabelMessage === SILENT_DEVICE_MESSAGE && silentDeviceCount > 1) {
      return window.JournalI18n.render('journal.window.shell.status.silent.devices', [['count', String(silentDeviceCount)]]);
    }
    return label;
  }

  // A paired device with no upload in the last 11–119 minutes is briefly quiet
  // rather than silent; keep the shell indicator and status pane consistent
  // with health.js so resting mobile devices don't look offline.
  const DEVICE_QUIET_GRACE_MS = 2 * 60 * 60 * 1000;

  function isBrieflyQuietClient(client) {
    if (!client || (client.status !== 'offline' && client.status !== 'stale')) return false;
    if (client.failing === true || client.clock_skew) return false;
    if (client.source_delivery && Object.values(client.source_delivery).some(row => row && row.state === 'needs_attention')) {
      return false;
    }
    const elapsed = typeof client.capture_elapsed_ms === 'number' && Number.isFinite(client.capture_elapsed_ms) && client.capture_elapsed_ms >= 0
      ? client.capture_elapsed_ms
      : captureAgeMs(client.last_accepted_ingest_at);
    return elapsed !== null && elapsed < DEVICE_QUIET_GRACE_MS;
  }

  function effectiveCaptureStatus(capture) {
    const raw = capture?.status ?? 'unknown';
    if (raw !== 'offline' && raw !== 'stale') return raw;
    const clients = Array.isArray(capture?.clients) ? capture.clients : [];
    if (!clients.length) return raw;
    const silent = clients.filter(client => (client.status === 'offline' || client.status === 'stale') && !isBrieflyQuietClient(client));
    if (silent.length > 0) return raw;
    return clients.some(client => client.status === 'active' || isBrieflyQuietClient(client)) ? 'active' : raw;
  }

  function countSilentDevices(capture) {
    return (capture && Array.isArray(capture.clients) ? capture.clients : [])
      .filter(client => (client.status === 'offline' || client.status === 'stale') && !isBrieflyQuietClient(client))
      .length;
  }

  let latestServerBadges = null;
  let badgesFetchFailed = false;
  let badgesRefreshTimer = null;
  let badgesInFlight = false;
  let badgesPendingImmediate = false;
  let badgesPendingScheduled = false;
  let lastBadgesCompletedAt = 0;
  const BADGES_SSE_DEBOUNCE_MS = 1500;
  const BADGES_SSE_COOLDOWN_MS = 6000;
  const BADGES_SAVE_DELAY_MS = 250;
  const BADGES_REST_MS = 60000;
  const BADGES_RETRY_MS = 15000;
  // When something last happened that can change a count. The journal keeps its
  // last count for every page, and one that began after this is as good as new.
  let badgesReasonAt = 0;
  let badgesRefreshAt = 0;
  let stopBadgesRest = null;

  // It waits while the page is hidden and runs again on return.
  const every = window.AppServices?.visibleInterval
    ? (fn, ms) => window.AppServices.visibleInterval(fn, ms)
    : (fn, ms) => {
      const id = window.setInterval(fn, ms);
      return () => window.clearInterval(id);
    };

  // Work that ends while the journal takes things in, over and over, says
  // nothing here: what it leaves behind is counted within the minute.
  const lastOwnerNotice = new Map();
  const CHANGES_A_COUNT = {
    change: (message) => message.kind === 'system' && message.key === 'search-health',
    importer: (message) => ['started', 'completed', 'error'].includes(message.event),
    supervisor: (message) => message.event === 'stopped'
      && /^(importer|brain|maintenance:backup)\b/.test(message.service || ''),
    // A notice is sent again for as long as it stands.
    owner_notice(message) {
      const said = JSON.stringify([message.event, message.title, message.message]);
      if (lastOwnerNotice.get(message.key) === said) return false;
      lastOwnerNotice.set(message.key, said);
      return true;
    }
  };

  // Asks again when the count just shown is a minute old, so that every page
  // asks at the same moment and one count does for them all.
  function restBadges(ms) {
    stopBadgesRest?.();
    stopBadgesRest = every(() => fetchShellBadges(), ms);
  }

  function syncHomeBadge() {
    if (!window.solShellChrome?.setBadge) return;
    const serverIssues = Number.isFinite(latestServerBadges?.home?.issues)
      ? Math.max(0, Math.floor(latestServerBadges.home.issues))
      : 0;
    const serverSeverity = latestServerBadges?.home?.severity || null;
    const delta = window.solShellChrome?.getHomeBadgeDelta?.() || null;
    const deltaIssues = Number.isFinite(delta?.issues) ? Math.max(0, Math.floor(delta.issues)) : 0;
    const deltaSeverity = delta?.severity || null;
    const totalIssues = serverIssues + deltaIssues;
    const combinedSeverity = (serverSeverity === 'red' || deltaSeverity === 'red')
      ? 'red'
      : (serverSeverity === 'amber' || deltaSeverity === 'amber' ? 'amber' : null);
    if (totalIssues > 0) {
      window.solShellChrome.setBadge('home', {
        count: totalIssues,
        tone: combinedSeverity === 'red' ? 'danger' : 'warn'
      });
      return;
    }
    const uncertain = badgesFetchFailed
      || serverSeverity === 'amber'
      || Boolean(delta?.uncertain)
      || lastCaptureStatusForPane === 'unknown';
    window.solShellChrome.setBadge('home', uncertain ? { count: 0, tone: 'warn', marker: '!' } : null);
  }

  if (typeof window.addEventListener === 'function') {
    window.addEventListener('sol:home-badge-delta', syncHomeBadge);
    window.addEventListener('sol:refresh-shell-badges', () => fetchShellBadges({ immediate: true }));
    window.addEventListener('sol:change-answered', () => recountBadges(BADGES_SAVE_DELAY_MS));
  }

  function fetchShellBadges(options) {
    const immediate = Boolean(options && options.immediate === true);
    if (immediate) badgesReasonAt = Date.now();
    if (badgesInFlight) {
      if (immediate) badgesPendingImmediate = true;
      else badgesPendingScheduled = true;
      return;
    }
    if (badgesRefreshTimer !== null) {
      window.clearTimeout(badgesRefreshTimer);
      badgesRefreshTimer = null;
    }
    badgesInFlight = true;
    const accepted = Math.min(BADGES_REST_MS - 1000, Math.max(0, Date.now() - badgesReasonAt));
    const asked = {
      credentials: 'same-origin',
      cache: 'no-store',
      headers: { 'Cache-Control': 'max-age=' + Math.floor(accepted / 1000) }
    };
    let age = 0;
    fetch('/api/shell/badges', window.solWindowRequest?.('/api/shell/badges', asked) || asked)
      .then(r => {
        age = Number(r.headers?.get?.('age')) || 0;
        return r.ok ? r.json() : null;
      })
      .catch(() => null)
      .then(data => {
        if (data && typeof data === 'object') {
          latestServerBadges = data;
          window.solShellBadges = data;
          badgesFetchFailed = false;
          syncHomeBadge();
          const curationCount = Number.isFinite(data.curation) ? Math.max(0, Math.floor(data.curation)) : 0;
          window.solShellChrome?.setBadge?.('curation', curationCount > 0 ? { count: curationCount, tone: 'neutral' } : null);
          const importCount = Number.isFinite(data.import) ? Math.max(0, Math.floor(data.import)) : 0;
          window.solShellChrome?.setBadge?.('import', importCount > 0 ? { count: importCount, tone: 'review' } : null);
          const sourcesCount = Number.isFinite(data.sources) ? Math.max(0, Math.floor(data.sources)) : 0;
          window.solShellChrome?.setBadge?.('sources', sourcesCount > 0 ? { count: sourcesCount, tone: 'danger' } : null);
          if (typeof data.tiles === 'number') {
            const tilesCount = Number.isFinite(data.tiles) ? Math.max(0, Math.floor(data.tiles)) : 0;
            window.solShellChrome?.setBadge?.('tiles', tilesCount > 0 ? { count: tilesCount, tone: 'neutral' } : null);
          }
          if (typeof window.dispatchEvent === 'function' && typeof window.CustomEvent === 'function') {
            try {
              window.dispatchEvent(new window.CustomEvent('sol:shell-badges', { detail: data }));
            } catch (_) {}
          }
        } else {
          badgesFetchFailed = true;
          syncHomeBadge();
        }
      })
      .then(() => {
        badgesInFlight = false;
        lastBadgesCompletedAt = Date.now();
        restBadges(badgesFetchFailed ? BADGES_RETRY_MS : Math.max(1000, BADGES_REST_MS - age * 1000));
        if (badgesPendingImmediate) {
          badgesPendingImmediate = false;
          badgesPendingScheduled = false;
          fetchShellBadges({ immediate: true });
        } else if (badgesPendingScheduled) {
          badgesPendingScheduled = false;
          scheduleBadgesRefresh();
        }
      });
  }

  function recountBadges(debounce) {
    badgesReasonAt = Date.now();
    scheduleBadgesRefresh(debounce);
  }

  function scheduleBadgesRefresh(debounce = BADGES_SSE_DEBOUNCE_MS) {
    if (badgesInFlight) {
      badgesPendingScheduled = true;
      return;
    }
    const elapsed = lastBadgesCompletedAt ? Math.max(0, Date.now() - lastBadgesCompletedAt) : BADGES_SSE_COOLDOWN_MS;
    const delay = Math.max(debounce, BADGES_SSE_COOLDOWN_MS - elapsed);
    if (badgesRefreshTimer !== null) {
      if (badgesRefreshAt <= Date.now() + delay) return;
      window.clearTimeout(badgesRefreshTimer);
    }
    badgesRefreshAt = Date.now() + delay;
    badgesRefreshTimer = window.setTimeout(() => {
      badgesRefreshTimer = null;
      fetchShellBadges();
    }, delay);
  }

  // Shared label updater — called from here and from websocket.js
  window.updateStatusLabel = function() {
    const label = statusLabelText();
    if (liveRegion && liveRegion.textContent !== label) liveRegion.textContent = label;
    syncHomeBadge();
  };

  function updateDiagnosticConsoleLink() {
    if (!statusConsoleLink) return;
    const base = window.CONVEY_COPY.CONSOLE_LINK_LABEL;
    const unread = window.convey?.diagnosticConsole?.unreadCount?.() || 0;
    const count = [['quantity', window.JournalI18n.cardinalQuantity(unread)], ['count', String(unread)]];
    statusConsoleLink.textContent = unread > 0 ? window.JournalI18n.render('journal.window.shared.console.link.message.count', count) : base;
    statusConsoleLink.setAttribute('aria-label', unread > 0 ? window.JournalI18n.render('journal.window.shared.console.link.unread.count', count) : base);
  }

  let initialDestinationPending = true;
  let initialHealthReady = false;

  // X-10: the pane is the last thing on health, so `block: start` has nothing
  // left to scroll into and the browser clamps at the end of the page — the
  // deep link landed the section below the fold. A gutter gives the scroller
  // the room the destination needs and nothing more. It is measured, not
  // guessed, and it is removed the moment the page grows enough on its own.
  const SCROLL_GUTTER_ID = 'deep-link-scroll-gutter';
  function ensureScrollEndGutter(target) {
    const existing = document.getElementById(SCROLL_GUTTER_ID);
    if (existing) existing.style.height = '0px';
    const scroller = document.scrollingElement || document.documentElement;
    const top = target.getBoundingClientRect().top + scroller.scrollTop;
    const scrollMarginTop = parseFloat(window.getComputedStyle(target).scrollMarginTop) || 0;
    const needed = Math.ceil(top - scrollMarginTop + window.innerHeight - scroller.scrollHeight);
    if (needed <= 0) {
      existing?.remove();
      return;
    }
    const gutter = existing || document.createElement('div');
    if (!existing) {
      gutter.id = SCROLL_GUTTER_ID;
      gutter.setAttribute('aria-hidden', 'true');
      document.body.appendChild(gutter);
    }
    gutter.style.height = needed + 'px';
  }

  function revealInitialDestination() {
    if (!statusPaneOpen || !initialDestinationPending) return;
    // A page the owner is back on is put where it was, by the shell.
    if (window.solRouter?.arrival?.() === 'pop' || window.SolViews?.current()?.ctx.place) return;
    const id = window.location.hash.slice(1);
    // Health may have signalled readiness before this script loaded. The
    // quiet section is rendered here on mount and needs no health reads.
    if (!initialHealthReady && id !== 'quiet-notifs-section') return;
    if (!['healthSystemDetails', 'quiet-notifs-section', 'registeredClientsCard'].includes(id)) return;
    // The version can be above the fold: land there, once a status read says so.
    const notice = id === 'healthSystemDetails' ? document.getElementById('healthVersionNotice') : null;
    if (notice && !notice.dataset.placed) return;
    const target = notice && !notice.hidden ? notice : document.getElementById(id);
    if (!target || target.getClientRects().length === 0) return;
    initialDestinationPending = false;
    requestAnimationFrame(() => {
      ensureScrollEndGutter(target);
      target.scrollIntoView({block: 'start'});
    });
  }
  // Initial API renders can change the page height after the workspace mounts.
  function healthRead() {
    initialHealthReady = true;
    revealInitialDestination();
    // G3-207: health's cards keep growing the page after that first scroll,
    // which left the destination three quarters down the fold. One more pass
    // once the page has settled, and only if the owner has not scrolled since,
    // because a refresh must never pull the page out from under them.
    const landedAt = window.scrollY;
    setTimeout(() => {
      if (window.scrollY !== landedAt) return;
      initialDestinationPending = true;
      revealInitialDestination();
    }, 700);
  }
  document.addEventListener('health:initial-ready', healthRead);

  statusConsoleLink?.addEventListener('click', (event) => {
    event.preventDefault();
    window.convey?.diagnosticConsole?.open?.();
    window.convey?.diagnosticConsole?.markAllRead?.();
    updateDiagnosticConsoleLink();
  });

  // Update status pane metrics
  let stopPaneTick = null;

  function startPaneTick() {
    if (stopPaneTick) return;
    if (window.AppServices?.visibleInterval) {
      stopPaneTick = window.AppServices.visibleInterval(updateStatusPane, 1000, { local: true });
    } else {
      const id = window.setInterval(updateStatusPane, 1000);
      stopPaneTick = () => window.clearInterval(id);
    }
  }

  function updateStatusPane() {
    window.renderStatusMark?.();
    updateDiagnosticConsoleLink();
    if (!window.appEvents) return;
    if (!statusPaneOpen) return;

    const metrics = window.appEvents.getMetrics();
    const statusSentence = document.getElementById('status-sentence');
    const statusDetail = document.getElementById('status-detail');
    const wsStatusRaw = document.getElementById('ws-status-raw');
    const wsUptimeRaw = document.getElementById('ws-uptime-raw');
    const wsLastMessageRaw = document.getElementById('ws-last-message-raw');

    if (statusSentence) {
      // Headline answers the same question the mark answers (is your journal
      // receiving your life right now?). Transport health stays in technical
      // details below — naming that axis, rather than claiming "all systems
      // connected" under an offline mark.
      const markLabel = window.appEvents?.statusLabel;
      if (markLabel) {
        statusSentence.textContent = statusLabelText();
        statusSentence.style.color = '';
      } else if (metrics.state === 'connecting') {
        statusSentence.textContent = window.CONVEY_COPY.CONNECTION_CONNECTING;
        statusSentence.style.color = '';
      } else {
        statusSentence.textContent = window.CONVEY_COPY.CONNECTION_RECONNECTING;
        statusSentence.style.color = '';
      }
    }

    if (statusDetail) {
      if (metrics.state === 'connected') {
        // G3-104: the pane speaks the shared relativeTime ladder, so the shell
        // and Health never describe the same instant differently. Under a
        // minute reads as "just now" rather than a vague "a few seconds".
        const MINUTE = 60000;
        const uptimeText = metrics.uptimeMs < MINUTE
          ? window.JournalI18n.render('journal.window.shared.status.pane.connection.just.now')
          : relativeTime(metrics.uptimeMs, 'journal.window.shared.status.pane.connected.elapsed');
        if (metrics.lastMessageMs !== null) {
          const lastUpdate = metrics.lastMessageMs < MINUTE
            ? window.JournalI18n.render('journal.window.shared.status.pane.update.just.now')
            : relativeTime(metrics.lastMessageMs, 'journal.window.shared.status.pane.updated.elapsed');
          statusDetail.textContent = `${uptimeText} · ${lastUpdate}`;
        } else {
          statusDetail.textContent = uptimeText;
        }
      } else if (metrics.state === 'connecting') {
        statusDetail.textContent = '';
      } else {
        statusDetail.textContent = window.CONVEY_COPY.CONNECTION_DELAYED;
      }
    }

    if (wsStatusRaw) {
      const said = CONNECTION_STATES[metrics.state];
      wsStatusRaw.textContent = said ? window.JournalI18n.render(said) : metrics.state;
    }

    if (wsUptimeRaw) {
      if (metrics.connected) {
        // G3-104: the ladder's floor said as a length of time. "24s" and
        // "0 seconds ago" were the same defect on two lines of one disclosure.
        wsUptimeRaw.textContent = metrics.uptimeMs < 60000
          ? window.JournalI18n.render('journal.window.shared.status.pane.visible.text.under.a.minute')
          : relativeTime(metrics.uptimeMs);
      } else {
        wsUptimeRaw.textContent = '-';
      }
    }

    if (wsLastMessageRaw) {
      if (metrics.lastMessageMs !== null) {
        wsLastMessageRaw.textContent = metrics.lastMessageMs < 60000
          ? window.JournalI18n.render('journal.window.shared.status.pane.visible.text.just.now')
          : relativeTime(metrics.lastMessageMs, 'journal.window.shared.status.pane.age.elapsed');
      } else if (metrics.connected) {
        wsLastMessageRaw.textContent = window.JournalI18n.render('journal.window.shared.status.pane.visible.text.no.messages.yet');
      } else {
        wsLastMessageRaw.textContent = '-';
      }
    }

    renderQuietNotifs();
    syncNotificationBlocks();
    const quietSection = document.getElementById('quiet-notifs-section');
    const quietBounds = quietSection?.getBoundingClientRect();
    if (document.visibilityState !== 'hidden' && quietBounds?.height > 0
        && quietBounds.bottom > 0 && quietBounds.top < window.innerHeight
        && window.AppServices?.quietNotifs?.unviewedCount() > 0) {
      window.AppServices.quietNotifs.markViewed();
    }
    // Update notification history
    updateNotificationHistory();
  }

  function fetchSystemStatus() {
    const seq = ++systemStatusSeq;
    fetch('/api/system/status')
      .then(r => r.ok ? r.json() : null)
      .catch(() => null)
      .then(data => {
        if (seq !== systemStatusSeq) return;
        if (data) {
          const captureStatus = effectiveCaptureStatus(data.capture);
          lastCaptureStatusForPane = captureStatus;
          silentDeviceCount = countSilentDevices(data.capture);
          window.updateStatusLabel?.();
          window.appEvents?.setCaptureStatus?.(captureStatus);
          syncHomeBadge();
          if (statusPaneOpen) {
            placeVersionSection(data.version, data.security);
            renderCaptureSection(data.capture);
            renderVersionSection(data.version);
            renderSecuritySection(data.security);
            renderAutomaticUpdate(data.version);
          }
          settleVersionNotice();
        } else {
          lastCaptureStatusForPane = 'unknown';
          silentDeviceCount = 0;
          window.appEvents?.setCaptureStatus?.('unknown');
          syncHomeBadge();
          settleVersionNotice();
        }
      });
  }

  // X-02: the pane printed its own lowercase 'sep 6'. Dates on a surface go
  // through the shared formatter, the way the rest of the shell reads them.
  // A "since …" sentence needs the day itself, absolute and lowercase (F-15).
  // It lives in JournalFormat now; status_pane.js and health.js each carried
  // their own copy of the same twelve months and the same year rule.
  const sinceDay = ms => window.JournalFormat.sinceDay(ms);

  // Plural forms are real: the pane read '1 uploads turned away'.
  function uploadsTurnedAway(count) {
    return window.JournalI18n.render('journal.window.shared.status.pane.capture.rejected.upload.count', [['quantity', window.JournalI18n.cardinalQuantity(count)], ['count', String(count)]]);
  }

	  function renderCaptureSection(capture) {
	    const section = document.getElementById('capture-status-section');
	    const text = document.getElementById('capture-status-text');
    if (!section || !text) return;

    section.style.display = '';
	    const status = effectiveCaptureStatus(capture);
		    if (status === 'active') {
		      text.style.color = 'var(--success-ink)';
		    } else if (status === 'degraded') {
		      text.textContent = '';
		      text.style.color = '';
		      const degraded = (capture.clients || []).filter(o => o.status === 'degraded' && o.ingest_rejection);
		      const appendLine = (value, cssText) => {
		        const line = document.createElement('div');
		        line.textContent = value;
		        if (cssText) line.style.cssText = cssText;
		        text.appendChild(line);
		        return line;
		      };
		      const appendDeviceOrHealthLink = (client) => {
		        const slug = String(client?.cid_short || client?.cid || '').trim().replace(/^sha256:/i, '').slice(0, 16).toLowerCase();
		        const onHealth = typeof window !== 'undefined'
		          && typeof window.location?.pathname === 'string'
		          && (window.location.pathname === '/app/health' || window.location.pathname.startsWith('/app/health/'));
		        if (slug) {
		          const link = document.createElement('a');
		          link.href = '/app/network/devices/' + encodeURIComponent(slug);
		          link.textContent = window.JournalI18n.render('journal.window.health.glance.devices.inspect');
		          link.style.cssText = 'display: inline-block; margin-top: 4px; color: var(--danger); font-size: 12px;';
		          text.appendChild(link);
		          return;
		        }
		        if (onHealth) return;
		        const link = document.createElement('a');
		        link.href = '/app/health/#registeredClientsCard';
		        link.textContent = window.JournalI18n.render('journal.window.shared.status.pane.visible.text.view.device.status');
		        link.style.cssText = 'display: inline-block; margin-top: 4px; color: var(--danger); font-size: 12px;';
		        text.appendChild(link);
		      };

		      if (!degraded.length) {
		        appendLine(window.JournalI18n.render('journal.window.shared.status.pane.status.text.a.device.needs.attention'), 'color: var(--danger); font-weight: 600;');
		        appendLine(window.JournalI18n.render('journal.window.shared.status.pane.status.text.a.device.isn.t.reaching.your'), 'color: var(--danger); font-size: 12px;');
		        appendDeviceOrHealthLink(null);
		        return;
		      }

		      const allClients = Array.isArray(capture.clients) ? capture.clients : [];
		      const nameCounts = captureClientNameCounts(allClients);
		      const first = degraded[0];
		      const rej = first.ingest_rejection;
		      const name = captureClientDisplayName(first, nameCounts);
		      const title = name ? window.JournalI18n.render('journal.window.shared.status.pane.capture.device.attention', [['device', String(name)]]) : window.JournalI18n.render('journal.window.shared.status.pane.window.explanation.a.device.needs.attention');
		      const firstMs = typeof rej.first === 'string' ? Date.parse(rej.first) : NaN;
		      const latestMs = typeof rej.latest === 'string' ? Date.parse(rej.latest) : NaN;
		      const hasFirstTs = Number.isFinite(firstMs);
		      const hasActiveCount = typeof rej.active_count === 'number' && isFinite(rej.active_count);
		      appendLine(title, 'color: var(--danger); font-weight: 600;');

		      // X-02: health's sentence is the source for this state. The pane
		      // echoes it, says what the device adds rather than what it senses,
		      // and counts in a real plural.
		      let consequence;
		      if (hasFirstTs && hasActiveCount) {
			        consequence = window.JournalI18n.render('journal.window.shared.status.pane.capture.last.reached.day', [['since_day', sinceDay(firstMs)]]) + ' ' + uploadsTurnedAway(rej.active_count);
		      } else if (hasActiveCount) {
			        consequence = window.JournalI18n.render('journal.window.shared.status.pane.window.explanation.what.it.adds.isn.t.reaching') + ' ' + uploadsTurnedAway(rej.active_count);
		      } else if (hasFirstTs) {
			        consequence = window.JournalI18n.render('journal.window.shared.status.pane.capture.last.reached.day', [['since_day', sinceDay(firstMs)]]);
		      } else {
			        consequence = window.JournalI18n.render('journal.window.shared.status.pane.window.explanation.what.it.adds.isn.t.reaching');
		      }
		      appendLine(consequence, 'color: var(--danger); font-size: 12px;');

		      appendLine(window.JournalI18n.render('journal.window.shared.status.pane.status.text.update.or.restart.it.on.that'), 'color: var(--ink-soft); font-size: 12px;');

		      const parts = [];
		      if (Number.isFinite(latestMs)) {
		        parts.push(relativeTime(Date.now() - latestMs, 'journal.window.shared.status.pane.rejected.elapsed'));
		      }
		      if (parts.length) {
		        appendLine(parts.join(' · '), 'color: var(--ink-soft); font-size: 11px;');
		      }

		      appendDeviceOrHealthLink(first);
		      if (degraded.length > 1) {
		        appendLine(window.JournalI18n.render('journal.window.shared.status.pane.capture.more.need.attention', [['quantity', window.JournalI18n.cardinalQuantity(degraded.length - 1)], ['count', String(degraded.length - 1)]]), 'color: var(--ink-soft); font-size: 12px; margin-top: 2px;');
		      }
		      return;
	    } else if (status === 'offline' || status === 'stale') {
      text.style.color = 'var(--ink-soft)';
    } else {
      text.style.color = 'var(--ink-faint)';
    }
    if (status === 'no_clients') {
      text.textContent = window.JournalI18n.render('journal.window.shared.status.pane.visible.text.no.devices.are.running.the.solstone');
    } else if (status === 'offline' || status === 'stale') {
      text.textContent = silentDeviceSentence(capture);
    } else if (status === 'active') {
      text.textContent = window.JournalI18n.render('journal.window.shared.status.pane.visible.text.devices.are.adding.to.your.journal');
    } else {
      text.textContent = window.JournalI18n.render('journal.window.shared.status.pane.visible.text.device.status.is.unavailable.right.now');
    }
  }

  function captureClientNameCounts(clients) {
    const counts = new Map();
    for (const client of (Array.isArray(clients) ? clients : [])) {
      const key = String(client?.name || '').trim().toLowerCase();
      if (key) counts.set(key, (counts.get(key) || 0) + 1);
    }
    return counts;
  }

  function captureClientDisplayName(client, nameCounts) {
    if (typeof client?.disambiguated_label === 'string' && client.disambiguated_label.trim()) {
      return client.disambiguated_label.trim();
    }
    const primary = String(client?.name || '').trim();
    if (!primary) return '';
    if ((nameCounts.get(primary.toLowerCase()) || 0) <= 1) return primary;
    const cue = String(client.cid_short || client.cid || '').trim().replace(/^sha256:/i, '').slice(0, 6);
    return cue ? `${primary} (${cue})` : primary;
  }

  // Name the device and how long it has been quiet. "a device" gave the owner
  // nothing to act on, and the health glance now carries the same rollup.
  function silentDeviceSentence(capture) {
    const allClients = (capture && Array.isArray(capture.clients)) ? capture.clients : [];
    const nameCounts = captureClientNameCounts(allClients);
    const named = allClients
      .filter(client => (client.status === 'offline' || client.status === 'stale') && !isBrieflyQuietClient(client))
      .map(client => ({
        name: captureClientDisplayName(client, nameCounts),
        ageMs: captureAgeMs(client.last_accepted_ingest_at)
      }))
      .filter(client => client.name)
      .sort((a, b) => (b.ageMs === null ? -1 : b.ageMs) - (a.ageMs === null ? -1 : a.ageMs));
    if (named.length === 0) {
      return window.JournalI18n.render('journal.window.shared.status.pane.window.explanation.a.device.hasn.t.added.to');
    }
    if (named.length === 1) {
      const only = named[0];
      return only.ageMs === null
        ? window.JournalI18n.render('journal.window.home.health.quiet.one.unknown', [['device', only.name]])
        : relativeTime(only.ageMs, 'journal.window.home.health.quiet.elapsed', [['device', only.name]]);
    }
    const devices = named.map(client => client.ageMs === null ? client.name
      : window.JournalI18n.render('journal.window.home.health.device.age', [
        ['device', client.name], ['age', relativeTime(client.ageMs)]
      ]));
    return window.JournalI18n.render('journal.window.home.health.quiet.devices', [
      ['quantity', window.JournalI18n.cardinalQuantity(named.length)],
      ['count', String(named.length)], ['devices', window.JournalI18n.list(devices)]
    ]);
  }

  function captureAgeMs(timestamp) {
    const parsed = timestamp ? Date.parse(timestamp) : NaN;
    if (!Number.isFinite(parsed)) return null;
    const age = Date.now() - parsed;
    return age < 0 ? null : age;
  }

  function renderVersionSection(version) {
    const section = document.getElementById('version-section');
    const text = document.getElementById('version-text');
    if (!section || !text) return;

    section.style.display = '';
    const isAvailable = version?.availability === 'available' || (!version?.availability && Boolean(version?.update_available));
    if (!version?.availability && version?.update_available === false) {
      text.textContent = version?.current
        ? 'v' + version.current
        : window.JournalI18n.render('journal.window.shared.status.pane.visible.text.unknown');
      text.style.color = 'var(--ink-faint)';
    } else if (isAvailable) {
      const differ = Boolean(
        version?.platform_version &&
        version?.latest_platform_version &&
        version.platform_version !== version.latest_platform_version
      );
      const targetVer = differ ? version.latest_platform_version : (version?.latest || '?');
      const span = document.createElement('span');
      span.style.color = 'var(--warn-ink)';
      text.replaceChildren(...window.JournalI18n.renderMarkup('journal.window.shared.status.pane.version.update.available', [
        ['current_version', String(version?.current || '?')], ['available_version', String(targetVer)]
      ], { elements: { notice: span } }));
      const how = automaticSuffix(version, true);
      if (how) text.appendChild(document.createTextNode(' · ' + how));
      text.style.color = '';
    } else if (version?.availability === 'installed') {
      text.textContent = window.JournalI18n.render('journal.window.shared.status.pane.version.update.installed', [
        ['current_version', String(version?.current || '?')],
        ['installed_version', String(version?.target?.journal_version || '?')]
      ]);
      text.style.color = '';
    } else if (version?.availability === 'not_available') {
      const how = automaticSuffix(version, false);
      const status = version?.current
        ? window.JournalI18n.render('journal.window.shared.status.pane.version.current.up.to.date', [['current_version', String(version.current)]])
        : window.JournalI18n.render('journal.window.shared.status.pane.version.unknown.up.to.date');
      text.textContent = how ? `${status} · ${how}` : status;
      text.style.color = '';
    } else {
      const unknown = window.JournalI18n.render('journal.window.shared.status.pane.visible.text.update.status.unknown');
      text.textContent = version?.current ? `v${version.current} · ${unknown}` : unknown;
      text.style.color = '';
    }
  }

  // The saved choice can outlive the installation it applied to.
  function eligibleAutomatic(version) {
    return version?.automatic?.eligible && !version.package ? version.automatic : null;
  }

  // How an update gets here, said after the version when the journal updates itself.
  function automaticSuffix(version, available) {
    const automatic = eligibleAutomatic(version);
    if (automatic?.choice !== 'on' || automatic.paused) return '';
    if (!available) return window.JournalI18n.render('journal.window.shared.status.pane.automatic.updates');
    if (automatic.last_result === 'metered') return window.JournalI18n.render('journal.window.shared.status.pane.window.explanation.installs.on.a.connection.that.isn');
    if (automatic.last_result === 'held') return window.JournalI18n.render('journal.window.shared.status.pane.automatic.held');
    // Nothing is promised while the release names no installer yet, or while
    // the hold can't be read.
    if (automatic.last_result === 'waiting-for-signed-installer' || automatic.last_result === 'hold-unknown') return '';
    return window.JournalI18n.render('journal.window.shared.status.pane.automatic.installs');
  }

  // A failed press says why under the button's own section; a pressed button
  // otherwise just shows the new state. `holds` says whether a status read after a
  // lost reply shows what the press asked for.
  function postSystem(path, body, box, holds) {
    return window.apiJson(path, {
      method: 'POST',
      headers: { 'Content-Type': 'application/json' },
      body: JSON.stringify(body || {})
    })
      .then(() => null, async error => {
        if (error.explained) return error.serverMessage;
        // Without a reply the press may have worked all the same.
        const outcome = window.writeOutcome(error, { refused: ({ status }) => status >= 400 && status < 500 });
        if (outcome !== 'unknown') return window.JournalI18n.render('journal.window.shared.status.pane.post.failed');
        const status = holds && await window.apiJson('/api/system/status').catch(() => null);
        return status && holds(status) ? null : window.SolWrites.unsettledText('unconfirmed');
      })
      .then(failed => {
        if (failed === null) {
          fetchSystemStatus();
          return;
        }
        if (box && failed) {
          // One reason at a time: pressing again replaces it.
          box.querySelector('[data-press-failure]')?.remove();
          const line = document.createElement('div');
          line.dataset.pressFailure = '';
          line.textContent = failed;
          line.style.color = 'var(--warn-ink)';
          box.appendChild(line);
        }
      });
  }

  function chooseAutomatic(on, box) {
    return postSystem('/api/system/updates/automatic', { on }, box,
      (status) => status.version?.automatic?.choice === (on ? 'on' : 'off'));
  }

  function actionButton(label, onPress) {
    const button = document.createElement('button');
    button.type = 'button';
    button.textContent = label;
    button.style.marginRight = '8px';
    button.addEventListener('click', function () {
      button.disabled = true;
      onPress();
    });
    return button;
  }

  // Automatic updates: the one-time question, a pause after two tries that
  // didn't work, and where a package install gets its updates.
  function renderAutomaticUpdate(version) {
    const box = document.getElementById('automatic-update-text');
    if (!box) return;
    box.replaceChildren();
    const automatic = eligibleAutomatic(version);
    const line = text => {
      const div = document.createElement('div');
      div.textContent = text;
      box.appendChild(div);
      return div;
    };
    if (version?.package) {
      if (version.package.repository) {
        line(window.JournalI18n.render('journal.window.shared.status.pane.window.explanation.installed.from.a.package.updates.come'));
      } else {
        const div = line('');
        const link = document.createElement('a');
        link.href = 'https://solstone.app/install#linux-packages';
        link.target = '_blank';
        link.rel = 'noreferrer';
        link.referrerPolicy = 'no-referrer';
        link.textContent = window.JournalI18n.render('journal.window.shared.status.pane.visible.text.solstone.app.install.linux.packages');
        div.append(...window.JournalI18n.renderMarkup('journal.window.shared.status.pane.version.package.repository.link', [], { fixed: { repository_link: link } }));
      }
    } else if (automatic?.choice === 'unasked') {
      const ask = line(window.JournalI18n.render('journal.window.shared.status.pane.window.explanation.update.your.journal.automatically'));
      ask.style.fontWeight = '600';
      line(automatic.with_app
        ? window.JournalI18n.render('journal.window.shared.status.pane.window.explanation.once.a.day.your.journal.and')
        : window.JournalI18n.render('journal.window.shared.status.pane.window.explanation.once.a.day.your.journal.checks'));
      const buttons = document.createElement('div');
      buttons.style.marginTop = '4px';
      buttons.appendChild(actionButton(window.JournalI18n.render('journal.window.shared.status.pane.automatic.enable'), () => chooseAutomatic(true, box)));
      buttons.appendChild(actionButton(window.JournalI18n.render('journal.window.shared.status.pane.automatic.decline'), () => chooseAutomatic(false, box)));
      box.appendChild(buttons);
    } else if (automatic?.choice === 'on' && automatic.paused) {
      line(window.JournalI18n.render('journal.window.shared.status.pane.automatic.paused')).style.color = 'var(--warn-ink)';
      const buttons = document.createElement('div');
      buttons.style.marginTop = '4px';
      buttons.appendChild(actionButton(window.JournalI18n.render('journal.window.shared.status.pane.automatic.retry'), () => postSystem('/api/system/updates/retry', {}, box, (status) => status.version?.automatic?.paused === false)));
      box.appendChild(buttons);
    }
    box.style.display = box.childNodes.length ? '' : 'none';
  }

  // While the version has something to act on, or its security check couldn't
  // finish, it shows above health's closed technical details, with its update
  // link and buttons. Otherwise it is in them.
  const versionSection = document.getElementById('version-section');
  const afterVersion = document.getElementById('notice-history-link')?.parentElement;
  function placeVersionSection(version, security) {
    const notice = document.getElementById('healthVersionNotice');
    if (!notice || !versionSection || !afterVersion) return;
    const automatic = eligibleAutomatic(version);
    const needed = version?.availability === 'available' || (!version?.availability && Boolean(version?.update_available))
      || Boolean(security?.flags?.length) || security?.state === 'unconfirmed'
      || (automatic?.choice === 'unasked') || (automatic?.choice === 'on' && Boolean(automatic.paused));
    if (needed && versionSection.parentElement !== notice) notice.appendChild(versionSection);
    if (!needed && versionSection.parentElement !== afterVersion.parentElement) afterVersion.parentElement.insertBefore(versionSection, afterVersion);
    notice.hidden = !needed;
  }

  // The first status read a page gets, failed or not, settles where the version
  // is. A link to it waits for that; a later read never moves the page.
  function settleVersionNotice() {
    const notice = document.getElementById('healthVersionNotice');
    if (!statusPaneOpen || !notice || notice.dataset.placed) return;
    notice.dataset.placed = 'true';
    document.dispatchEvent(new CustomEvent('health:version-placed'));
    revealInitialDestination();
  }

  // What the security advisory check found. Nothing shows while it checks
  // or when nothing is behind; an advisory it couldn't confirm says so.
  function renderSecuritySection(security) {
    const text = document.getElementById('security-text');
    if (!text) return;
    const flags = Array.isArray(security?.flags) ? security.flags : [];
    text.textContent = '';
    text.style.color = '';
    if (flags.length) {
      text.style.color = 'var(--warn-ink)';
      flags.forEach(function (flag) {
        const line = document.createElement('div');
        const appendNotesLink = () => {
          if (typeof flag?.notes === 'string' && flag.notes.startsWith('https://')) {
            line.appendChild(document.createTextNode(' '));
            const notesLink = document.createElement('a');
            notesLink.href = flag.notes;
            notesLink.target = '_blank';
            notesLink.rel = 'noreferrer';
            notesLink.referrerPolicy = 'no-referrer';
            notesLink.textContent = window.JournalI18n.render('journal.window.home.action.what.it.fixes');
            line.appendChild(notesLink);
          }
        };
        if (flag?.restart) {
          line.textContent = window.JournalI18n.render('journal.window.shared.status.pane.visible.text.a.security.update.is.installed.restart');
          appendNotesLink();
          text.appendChild(line);
          const buttons = document.createElement('div');
          buttons.style.marginTop = '4px';
          buttons.appendChild(actionButton(window.JournalI18n.render('journal.window.shared.status.pane.security.restart'), () => postSystem('/api/system/restart', {}, text)));
          text.appendChild(buttons);
          return;
        }
        const fixedVersion = typeof flag?.fixed_in === 'string' && flag.fixed_in.trim()
          ? flag.fixed_in.trim()
          : '';
        const deviceSlug = typeof flag?.cid === 'string'
          ? flag.cid.trim().replace(/^sha256:/i, '').slice(0, 16).toLowerCase()
          : '';
        if (flag?.subject === 'journal') {
          line.textContent = fixedVersion
            ? window.JournalI18n.render(
              'journal.window.shared.status.pane.security.journal.update.version',
              [['fixed_version', fixedVersion]],
            )
            : window.JournalI18n.render('journal.window.shared.status.pane.security.journal.update.generic');
        } else if (flag?.device && deviceSlug) {
          const fence = '\uFDD0';
          const rendered = fixedVersion
            ? window.JournalI18n.render(
              'journal.window.shared.status.pane.security.device.update.version',
              [
                ['fixed_version', fixedVersion.replaceAll(fence, fence + fence)],
                ['device_name', `${fence}0\uFDD1`],
              ],
            )
            : window.JournalI18n.render(
              'journal.window.shared.status.pane.security.device.update.generic',
              [['device_name', `${fence}0\uFDD1`]],
            );
          const tokenRe = /\uFDD0(?:\uFDD0|(0)\uFDD1)/g;
          let pos = 0;
          for (const match of rendered.matchAll(tokenRe)) {
            if (match.index > pos) line.appendChild(document.createTextNode(rendered.slice(pos, match.index)));
            if (match[1] === undefined) {
              line.appendChild(document.createTextNode(fence));
            } else {
              const link = document.createElement('a');
              link.href = '/app/network/devices/' + encodeURIComponent(deviceSlug);
              link.textContent = String(flag.device);
              line.appendChild(link);
            }
            pos = match.index + match[0].length;
          }
          if (pos < rendered.length) line.appendChild(document.createTextNode(rendered.slice(pos)));
        } else if (flag?.device) {
          line.textContent = fixedVersion
            ? window.JournalI18n.render(
              'journal.window.shared.status.pane.security.device.update.version',
              [['fixed_version', fixedVersion], ['device_name', String(flag.device)]],
            )
            : window.JournalI18n.render(
              'journal.window.shared.status.pane.security.device.update.generic',
              [['device_name', String(flag.device)]],
            );
        } else {
          line.textContent = fixedVersion
            ? window.JournalI18n.render(
              'journal.window.shared.status.pane.security.unnamed.device.update.version',
              [['fixed_version', fixedVersion]],
            )
            : window.JournalI18n.render('journal.window.shared.status.pane.security.unnamed.device.update.generic');
        }
        appendNotesLink();
        text.appendChild(line);
      });
    } else if (security?.state === 'unconfirmed') {
      text.textContent = window.JournalI18n.render('journal.window.shared.status.pane.visible.text.couldn.t.check.for.security.updates');
      text.style.color = 'var(--ink-faint)';
    }
    text.style.display = text.textContent ? '' : 'none';
  }

	  function renderQuietNotifs() {
    const section = document.getElementById('quiet-notifs-section');
    const list = document.getElementById('quiet-notifs-list');
    if (!section || !list) return;

    const notifs = window.AppServices?.quietNotifs?.getAll() || [];
    // The settings notifications row links straight here, so the section stays
    // on the page with an honest empty state rather than collapsing to 0x0 and
    // landing the owner at the top of health (G3-107).
    section.style.display = '';

    if (notifs.length === 0) {
      list.textContent = '';
      const empty = document.createElement('span');
      empty.style.color = 'var(--ink-faint-paper)';
      empty.textContent = window.JournalI18n.render('journal.window.shared.status.pane.visible.text.no.notifications.held.back');
      list.appendChild(empty);
      return;
    }

    const newIds = new Set(notifs.map(n => String(n.id)));
    const existingById = new Map();
    for (const child of Array.from(list.children)) {
      const k = child.getAttribute('data-id');
      if (k) existingById.set(k, child);
    }
    // drop stale rows AND any non-keyed node (e.g. a prior "no quiet notifications" span)
    for (const child of Array.from(list.children)) {
      const k = child.getAttribute('data-id');
      if (!k || !newIds.has(k)) list.removeChild(child);
    }

    for (const n of notifs) {
      const key = String(n.id);
      let row = existingById.get(key);
      let btn, panel;
      if (!row) {
        row = document.createElement('div');
        row.setAttribute('data-id', key);
        row.style.cssText = 'padding: 4px 0;';

        const panelId = 'quiet-notif-panel-' + key;
        btn = document.createElement('button');
        btn.type = 'button';
        btn.setAttribute('data-action', 'toggle-quiet-notif');
        btn.setAttribute('aria-expanded', 'false');
        btn.setAttribute('aria-controls', panelId);
        btn.style.cssText = 'display: flex; align-items: center; gap: 8px; width: 100%; text-align: left; background: none; border: none; padding: 0; margin: 0; font: inherit; color: inherit; cursor: pointer;';
        row.appendChild(btn);

        panel = document.createElement('div');
        panel.id = panelId;
        panel.hidden = true;
        panel.setAttribute('data-quiet-notif-panel', 'true');
        panel.style.cssText = 'padding: 4px 0 2px; color: var(--danger); font-size: 13px; white-space: pre-wrap; overflow-wrap: anywhere;';
        row.appendChild(panel);
      } else {
        btn = row.querySelector('[data-action="toggle-quiet-notif"]');
        panel = row.querySelector('[data-quiet-notif-panel]');
      }

      const relativeAge = window.AppServices.notifications._getRelativeTime(n.ts);
      btn.textContent = '';
      const ageSpan = document.createElement('span');
      ageSpan.style.cssText = 'color: var(--ink-faint); font-size: 11px; flex-shrink: 0;';
      ageSpan.textContent = relativeAge;
      btn.appendChild(ageSpan);

      const srcCode = document.createElement('code');
      srcCode.style.cssText = 'flex-shrink: 0; font-size: 11px;';
      srcCode.textContent = n.source || '';
      btn.appendChild(srcCode);

      const snippet = document.createElement('span');
      snippet.style.cssText = 'color: var(--danger); font-size: 13px; flex: 1 1 auto; min-width: 0; overflow: hidden; text-overflow: ellipsis; white-space: nowrap;';
      snippet.textContent = n.message || '';
      btn.appendChild(snippet);

      const hint = document.createElement('span');
      hint.setAttribute('data-quiet-notif-hint', 'true');
      hint.style.cssText = 'flex-shrink: 0; color: var(--ink-faint); font-size: 11px;';
      hint.textContent = btn.getAttribute('aria-expanded') === 'true' ? window.JournalI18n.render('journal.window.shared.status.pane.visible.text.hide.details') : window.JournalI18n.render('journal.window.shared.status.pane.visible.text.show.details');
      btn.appendChild(hint);

      panel.textContent = n.message || '';

      list.appendChild(row);
    }
  }

  const quietNotifsList = document.getElementById('quiet-notifs-list');
  if (quietNotifsList) {
    quietNotifsList.addEventListener('click', (e) => {
      const btn = e.target.closest('[data-action="toggle-quiet-notif"]');
      if (!btn) return;
      const expanded = btn.getAttribute('aria-expanded') === 'true';
      btn.setAttribute('aria-expanded', expanded ? 'false' : 'true');
      const panel = document.getElementById(btn.getAttribute('aria-controls'));
      if (panel) panel.hidden = expanded;
      const hint = btn.querySelector('[data-quiet-notif-hint]');
      if (hint) hint.textContent = expanded ? window.JournalI18n.render('journal.window.shared.status.pane.visible.text.show.details') : window.JournalI18n.render('journal.window.shared.status.pane.visible.text.hide.details');
    });
  }

  // G3-206: two kickers, two explanatory lines and two empty states for one
  // subject said nothing, twice, at the foot of the trust page. When neither
  // list holds anything the block is one line with no heading; the split returns
  // the moment either has content.
  function syncNotificationBlocks() {
    const quietHeading = document.getElementById('quiet-notifs-heading');
    const quietExplainer = document.getElementById('quiet-notifs-explainer');
    const quietList = document.getElementById('quiet-notifs-list');
    const recentHeading = document.getElementById('recent-notifs-heading');
    const history = document.getElementById('notification-history');
    if (!quietHeading || !quietList || !recentHeading || !history) return;

    const quietCount = window.AppServices?.quietNotifs?.getAll?.()?.length || 0;
    const recentCount = window.AppServices?.notifications?.getHistory?.()?.length || 0;
    const bothEmpty = quietCount === 0 && recentCount === 0;

    // Settings links here even when the journal has unread notices elsewhere.
    const compact = bothEmpty && window.location.hash !== '#quiet-notifs-section';
    quietHeading.hidden = compact;
    if (quietExplainer) quietExplainer.hidden = compact;
    recentHeading.hidden = bothEmpty;
    history.hidden = bothEmpty;

    if (compact) {
      quietList.textContent = '';
      // The count above already says there are some to read.
      if (noticeUnread > 0) return;
      const line = document.createElement('span');
      line.style.color = 'var(--ink-faint-paper)';
      line.textContent = window.JournalI18n.render('journal.window.shared.status.pane.visible.text.nothing.held.back.nothing.new');
      quietList.appendChild(line);
    }
  }

  function updateNotificationHistory() {
    const container = document.getElementById('notification-history');
    if (!container || !window.AppServices?.notifications) return;

    const history = window.AppServices.notifications.getHistory();
    if (!statusPaneOpen && history.length === _lastHistoryLen) return;
    _lastHistoryLen = history.length;
    const escape = window.AppServices.escapeHtml;
    const resolveIcon = value => window.AppServices.notifications._resolveIcon(value);

    if (history.length === 0) {
      container.innerHTML = `<span style="color: var(--ink-faint-paper);">${window.JournalI18n.renderHtml('journal.window.shared.status.pane.visible.text.no.notifications.yet')}</span>`;
      return;
    }

    container.innerHTML = history.map(n => {
      const relativeAge = window.AppServices.notifications._getRelativeTime(n.timestamp);

      const action = window.AppServices.sameOriginPath(n.action);
      if (action) {
        return `<a href="${escape(action)}" class="status-pane-history-item" style="display: flex; align-items: center; gap: 8px; padding: 6px 8px; margin: 0 -8px; border-radius: 4px; text-decoration: none; color: inherit;">
          <span class="icon-slot" style="font-size: 16px; flex-shrink: 0;" aria-hidden="true">${resolveIcon(n.icon)}</span>
          <span style="font-weight: 500; flex: 1; overflow: hidden; text-overflow: ellipsis; white-space: nowrap;">${escape(n.title)}</span>
          <span style="color: var(--ink-faint); font-size: 11px; flex-shrink: 0;">${escape(relativeAge)}</span>
        </a>`;
      } else {
        return `<div style="display: flex; align-items: center; gap: 8px; padding: 6px 8px; margin: 0 -8px;">
          <span class="icon-slot" style="font-size: 16px; flex-shrink: 0;" aria-hidden="true">${resolveIcon(n.icon)}</span>
          <span style="font-weight: 500; flex: 1; overflow: hidden; text-overflow: ellipsis; white-space: nowrap;">${escape(n.title)}</span>
          <span style="color: var(--ink-faint); font-size: 11px; flex-shrink: 0;">${escape(relativeAge)}</span>
        </div>`;
      }
    }).join('');
  }

  let noticeDoorTicket = 0;
  let noticeUnread = 0;

  function renderNoticeDoorText(id, args, fallback) {
    if (window.JournalI18n && typeof window.JournalI18n.render === 'function') {
      try {
        return window.JournalI18n.render(id, args || []);
      } catch (error) {
        if (!String(error && error.message || '').includes('Unknown message')) throw error;
      }
    }
    return fallback;
  }

  async function fetchNoticeDoorCount() {
    if (!statusPaneOpen) return;
    const slot = document.getElementById('notice-history-count');
    if (!slot || typeof fetch !== 'function') return;
    const mine = ++noticeDoorTicket;
    try {
      const response = await fetch('/api/notifications?limit=1', { method: 'GET' });
      const ok = Boolean(response && (response.ok === true || (response.ok === undefined && response.status === 200)));
      const body = ok && typeof response.json === 'function' ? await response.json() : null;
      if (mine !== noticeDoorTicket || !statusPaneOpen) return;
      if (!body || typeof body.unread_total !== 'number' || !Number.isFinite(body.unread_total)) {
        slot.textContent = renderNoticeDoorText('journal.window.notifications.door.unknown', [], 'recent notifications');
        return;
      }
      noticeUnread = body.unread_total;
      syncNotificationBlocks();
      if (body.unread_total === 0) {
        slot.textContent = renderNoticeDoorText('journal.window.notifications.door.zero', [], 'all caught up');
        return;
      }
      slot.textContent = renderNoticeDoorText(
        'journal.window.notifications.door.count',
        [['count', body.unread_total]],
        String(body.unread_total) + ' unread in your journal',
      );
    } catch (_) {
      if (mine !== noticeDoorTicket || !statusPaneOpen) return;
      slot.textContent = renderNoticeDoorText('journal.window.notifications.door.unknown', [], 'recent notifications');
    }
  }

  // Health's first mount can happen before this file arrives. Adopt that
  // mount now, and each one after it.
  function onWorkspaceMounted() {
    const host = document.getElementById('healthSystemDetails');
    statusPaneOpen = Boolean(host);
    if (!statusPaneOpen) noticeDoorTicket += 1;
    if (statusPaneOpen) startPaneTick();
    if (host && statusPane) {
      host.appendChild(statusPane);
      statusPane.hidden = false;
      renderQuietNotifs();
      syncNotificationBlocks();
      updateStatusPane();
      fetchSystemStatus();
      fetchNoticeDoorCount();
      // Health may have read everything before this file arrived.
      if (host.dataset.read) healthRead();
      else revealInitialDestination();
    }
  }
  // The view takes its markup with it. The block is the shell's, so it goes back
  // out of sight first, with the version in it, and the next visit starts anew.
  document.addEventListener('health:leaving', () => {
    statusPaneOpen = false;
    stopPaneTick?.();
    stopPaneTick = null;
    noticeDoorTicket += 1;
    initialDestinationPending = true;
    initialHealthReady = false;
    document.getElementById(SCROLL_GUTTER_ID)?.remove();
    if (!statusPane) return;
    if (versionSection && afterVersion) afterVersion.parentElement.insertBefore(versionSection, afterVersion);
    statusPane.hidden = true;
    document.body.appendChild(statusPane);
  });
  if (window.bindWorkspaceMount) window.bindWorkspaceMount(onWorkspaceMounted);
  else document.addEventListener('workspace:mounted', onWorkspaceMounted);

  fetchSystemStatus();
  // Defer the first badge fetch until after the current frame paints.
  if (typeof window.requestAnimationFrame === 'function') {
    window.requestAnimationFrame(() => window.setTimeout(() => fetchShellBadges(), 0));
  } else {
    window.setTimeout(() => fetchShellBadges(), 0);
  }
  // The capture rollup, the quiet-device count and the version come from this
  // read only.
  every(fetchSystemStatus, 60000);
  restBadges(BADGES_REST_MS);
  if (window.appEvents?.listen) {
    for (const [tract, changesACount] of Object.entries(CHANGES_A_COUNT)) {
      window.appEvents.listen(tract, (message) => {
        if (changesACount(message)) recountBadges();
      });
    }
    window.appEvents.listen('notifications', () => {
      if (statusPaneOpen) fetchNoticeDoorCount();
    });
  }
  let statusEverConnected = false;
  let statusConnectionLost = false;
  window.appEvents?.onConnectionState?.((state) => {
    const connected = Boolean(state && state.connected);
    syncHomeBadge();
    if (!connected) {
      if (statusEverConnected) statusConnectionLost = true;
      return;
    }
    const first = !statusEverConnected;
    statusEverConnected = true;
    const needsRecovery = statusConnectionLost
      || (first && (lastCaptureStatusForPane === 'unknown' || badgesFetchFailed));
    if (needsRecovery) {
      statusConnectionLost = false;
      fetchSystemStatus();
      fetchShellBadges({ immediate: true });
      if (statusPaneOpen) fetchNoticeDoorCount();
    }
  });
  // The pane's clock ticks only while the pane is on the page and in view;
  // the mark redraws itself on every change in connection or capture.
  if (statusPaneOpen) startPaneTick();
  window.addEventListener('diagnostic-console-updated', updateDiagnosticConsoleLink);
  // Initial update
  setTimeout(updateStatusPane, 100);
});
