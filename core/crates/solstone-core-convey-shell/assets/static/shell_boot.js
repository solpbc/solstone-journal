// SPDX-License-Identifier: AGPL-3.0-only
// Copyright (c) 2026 sol pbc

(function () {
  const DAY_RE = /^\d{8}$/;
  const badgesByView = new Map();

  function pathContext() {
    const parts = window.location.pathname.split('/');
    const isAppPath = parts[1] === 'app' && parts[2];
    const segment = isAppPath && parts[3] ? decodeURIComponent(parts[3]) : null;
    return {
      appName: isAppPath ? decodeURIComponent(parts[2]) : null,
      segment,
      day: segment && DAY_RE.test(segment) ? segment : null
    };
  }

  window.solPathContext = pathContext;

  function findApp(shell, appName) {
    return (shell?.apps || []).find((app) => app.name === appName) || null;
  }

  const escapeHtml = window.AppServices?.escapeHtml || ((value) => String(value ?? '')
    .replaceAll('&', '&amp;')
    .replaceAll('<', '&lt;')
    .replaceAll('>', '&gt;')
    .replaceAll('"', '&quot;')
    .replaceAll("'", '&#39;'));

  function applyChromeCopy() {
    const statusLink = document.getElementById('status-pane-console-link');
    const consoleLabel = window.CONVEY_COPY.CONSOLE_LINK_LABEL;
    if (statusLink) {
      statusLink.textContent = consoleLabel;
      statusLink.setAttribute('aria-label', consoleLabel);
    }

    const consoleHeading = window.CONVEY_COPY.CONSOLE_HEADING;
    const title = document.getElementById('diagnostic-console-title');
    if (title) title.textContent = consoleHeading;
    const tabs = document.querySelector('.diagnostic-console-tabs');
    if (tabs) tabs.setAttribute('aria-label', consoleHeading);

    const actions = {
      clear: window.CONVEY_COPY.CONSOLE_ACTION_CLEAR,
      'send-all': window.CONVEY_COPY.CONSOLE_ACTION_SEND_ALL
    };
    for (const [action, label] of Object.entries(actions)) {
      const button = document.querySelector(`[data-diagnostic-action="${action}"]`);
      if (button) button.textContent = label;
    }
    const close = document.querySelector('[data-diagnostic-action="close"]');
    if (close) {
      close.setAttribute('aria-label', window.CONVEY_COPY.CONSOLE_ACTION_CLOSE);
    }

    const reportingOff = document.querySelector('[data-diagnostic-reporting-off]');
    if (reportingOff) {
      reportingOff.textContent = window.CONVEY_COPY.CONSOLE_REPORTING_OFF;
    }

    const tabLabels = {
      all: window.CONVEY_COPY.CONSOLE_TAB_ALL,
      error: window.CONVEY_COPY.CONSOLE_TAB_ERRORS,
      warning: window.CONVEY_COPY.CONSOLE_TAB_WARNINGS,
      info: window.CONVEY_COPY.CONSOLE_TAB_INFO
    };
    for (const [filter, label] of Object.entries(tabLabels)) {
      const button = document.querySelector(`[data-diagnostic-filter="${filter}"]`);
      const count = button?.querySelector('[data-diagnostic-count]');
      if (button) {
        button.textContent = `${label} `;
        if (count) button.appendChild(count);
      }
    }

    const empty = document.getElementById('diagnostic-console-empty');
    if (empty) {
      empty.textContent = window.CONVEY_COPY.CONSOLE_EMPTY;
    }
  }

  function bootErrorHtml(target, messageId, dataKey, fallback) {
    if (window.JournalI18n && window.CONVEY_COPY) {
      try {
        return window.JournalI18n.renderHtml(messageId);
      } catch (_) {}
    }
    const preset = target?.dataset?.[dataKey]
      || (typeof target?.getAttribute === 'function'
        ? target.getAttribute('data-' + dataKey.replace(/[A-Z]/g, (c) => '-' + c.toLowerCase()))
        : null);
    return escapeHtml(preset || fallback);
  }

  function showShellError(retry, detail) {
    const target = document.getElementById('main-content') || document.body;
    if (window.SurfaceState && window.JournalI18n && window.CONVEY_COPY) {
      target.innerHTML = window.SurfaceState.error({ retry: true, detail });
    } else {
      const heading = bootErrorHtml(
        target,
        'journal.window.shared.shell.boot.section.heading.couldn.t.load.this.section',
        'bootErrorHeading',
        "couldn't load this section"
      );
      const desc = bootErrorHtml(
        target,
        'journal.window.shared.shell.boot.visible.text.reload.to.try.again',
        'bootErrorDesc',
        'reload to try again'
      );
      const retryLabel = bootErrorHtml(
        target,
        'journal.window.shared.shell.boot.button.label.try.again',
        'bootErrorRetry',
        'try again'
      );
      target.innerHTML =
        '<div class="surface-state surface-state--error" role="alert">' +
        `<h2 class="surface-state-heading">${heading}</h2>` +
        `<p class="surface-state-desc">${desc}</p>` +
        `<button type="button" class="surface-state-retry">${retryLabel}</button>` +
        '</div>';
    }
    const button = target.querySelector('.surface-state-retry');
    if (button) {
      button.addEventListener('click', retry, { once: true });
    }
    window.failBeforeView?.();
  }

  function applyBodyState(app) {
    document.title = window.JournalI18n.render('journal.window.chrome.view.status.document.title', [
      ['view', String(app.name || '')], ['fallback_label', String(app.label)]
    ]);
  }

  function appsByRank(shell, groupField, rankField, group) {
    return [...(shell.apps || [])]
      .filter((app) => app[groupField] === group)
      .sort((left, right) => left[rankField] - right[rankField]);
  }

  function normalizeBadgeSpec(spec) {
    if (!spec || typeof spec !== 'object') return null;
    const count = Number.isFinite(spec.count) && spec.count > 0 ? Math.floor(spec.count) : 0;
    const marker = typeof spec.marker === 'string' ? spec.marker.trim() : '';
    if (count <= 0 && !marker) return null;
    const tone = ['danger', 'warn', 'review', 'neutral'].includes(spec.tone) ? spec.tone : 'neutral';
    return { count, tone, marker };
  }

  function badgeSrText(appName, spec) {
    if (appName === 'home') {
      return spec.count > 0
        ? window.JournalI18n.render('journal.window.shell.badge.attention', [['count', String(spec.count)]])
        : window.JournalI18n.render('journal.window.shell.badge.uncertain');
    }
    return spec.count > 0
      ? window.JournalI18n.render('journal.window.shell.badge.review', [['count', String(spec.count)]])
      : '';
  }

  function badgeMarkup(appName) {
    const spec = badgesByView.get(appName);
    if (!spec) return '';
    return badgeHtml(appName, spec, badgeSrText(appName, spec));
  }

  function badgeHtml(appName, spec, sr) {
    const visible = spec.count > 0 ? (spec.count > 99 ? '99+' : String(spec.count)) : spec.marker;
    return (
      `<span class="app-chrome-badge app-chrome-badge--${escapeHtml(spec.tone)}" data-chrome-badge="${escapeHtml(appName)}">` +
      `<span aria-hidden="true">${escapeHtml(visible)}</span>` +
      (sr ? `<span class="visually-hidden"> ${escapeHtml(sr)}</span>` : '') +
      '</span>'
    );
  }

  function setBadge(view, spec) {
    if (typeof view !== 'string' || !view) return;
    const normalized = normalizeBadgeSpec(spec);
    if (normalized) badgesByView.set(view, normalized);
    else badgesByView.delete(view);

    for (const containerId of ['app-rail', 'app-dock', 'more-first']) {
      const nav = document.getElementById(containerId);
      if (!nav) continue;
      const links = nav.querySelectorAll ? nav.querySelectorAll('[data-app-name]') : [];
      for (const link of links) {
        if (link.getAttribute('data-app-name') !== view) continue;
        const existing = link.querySelector('[data-chrome-badge]');
        if (!normalized) {
          existing?.remove();
          continue;
        }
        const wrapper = document.createElement('span');
        wrapper.innerHTML = badgeMarkup(view);
        const nextNode = wrapper.firstElementChild;
        if (!nextNode) continue;
        if (existing) existing.replaceWith(nextNode);
        else link.appendChild(nextNode);
      }
    }
    markAside();
  }

  function getBadge(view) {
    const found = badgesByView.get(view);
    return found ? Object.assign({}, found) : null;
  }

  function appLink(app, currentAppName, className) {
    const isCurrent = app.name === currentAppName;
    const icon = app.icon_svg || escapeHtml(app.icon);
    const label = escapeHtml(app.label);
    return (
      `<a class="${className}${isCurrent ? ' is-current' : ''}" href="${escapeHtml(`/app/${encodeURIComponent(app.name)}/`)}"` +
      ` data-app-name="${escapeHtml(app.name)}"${isCurrent ? ' aria-current="page"' : ''}>` +
      `<span class="app-chrome-icon" aria-hidden="true">${icon}</span>` +
      `<span class="app-chrome-label">${label}</span>` +
      badgeMarkup(app.name) +
      '</a>'
    );
  }

  function pinnedApps(shell) {
    const names = Array.isArray(shell.pinned) ? shell.pinned : [];
    const seen = new Set();
    const apps = [];
    for (const name of names) {
      if (name === 'home' || name === 'more' || seen.has(name)) continue;
      const app = findApp(shell, name);
      if (!app) continue;
      seen.add(name);
      apps.push(app);
    }
    return apps;
  }

  function moreLink(shell, currentAppName, surfaceApps, className) {
    const more = findApp(shell, 'more');
    const icon = more && more.icon_svg ? more.icon_svg : '';
    const onMore = currentAppName === 'more';
    const onSurface = surfaceApps.some((app) => app.name === currentAppName);
    const isCurrent = onMore || !onSurface;
    return (
      `<a class="${className}${isCurrent ? ' is-current' : ''}" href="/app/more/" data-app-name="more"${onMore ? ' aria-current="page"' : ''}>` +
      `<span class="app-chrome-icon" aria-hidden="true">${icon}</span>` +
      `<span class="app-chrome-label">${window.JournalI18n.renderHtml('journal.window.shared.shell.boot.visible.text.more')}</span>` +
      badgeMarkup('more') +
      '</a>'
    );
  }

  function aboutLink(shell) {
    const version = String(shell.version || '').replace(/^v/, '');
    return `<a class="journal-about-link" href="/app/settings/#about" aria-label="${window.JournalI18n.renderHtml('journal.window.shared.shell.boot.accessible.name.about')}">${escapeHtml(version)}</a>`;
  }

  function railGroupMarkup(group, labelId, itemsHtml) {
    const headingId = `app-rail-group-${group}`;
    return (
      `<div class="app-rail-group" role="group" data-rail-group="${group}" aria-labelledby="${headingId}">` +
      `<div class="app-rail-group-label" id="${headingId}">${window.JournalI18n.renderHtml(labelId)}</div>` +
      itemsHtml.join('') +
      '</div>'
    );
  }

  // An item of the menu like the others, so it takes the same icon and word.
  function dashboardLockAction(className) {
    if (!window.solDashboardLock?.enabled) return '';
    return (
      `<button type="button" data-sol-lock-now class="${className} dashboard-lock-action" aria-label="${window.JournalI18n.renderHtml('journal.window.dashboard.lock.now.hint')}">` +
      `<span class="app-chrome-icon" aria-hidden="true">${window.ConveyIcons.svg('lock')}</span>` +
      `<span class="app-chrome-label">${window.JournalI18n.renderHtml('journal.window.dashboard.lock.now')}</span>` +
      '</button>'
    );
  }

  function renderAppRail(shell, currentAppName) {
    const rail = document.getElementById('app-rail');
    const currentApp = findApp(shell, currentAppName);
    if (!rail || !currentApp) return;
    const home = findApp(shell, 'home');
    const pins = pinnedApps(shell);
    const keepsPins = pins.filter((app) => !app.focus || app.focus.group === 'keeps');
    const shapePins = pins.filter((app) => app.focus && app.focus.group === 'shape');
    const runsPins = pins.filter((app) => app.focus && app.focus.group === 'runs');
    const management = appsByRank(shell, 'rail_group', 'rail_rank', 'management');
    const surfaceApps = [
      ...(home ? [home] : []),
      ...keepsPins,
      ...shapePins,
      ...runsPins,
      ...management
    ];
    const keepsItems = [
      ...(home ? [home] : []),
      ...keepsPins
    ].map((app) => appLink(app, currentAppName, 'app-rail-link'));
    const shapeItems = [
      ...shapePins.map((app) => appLink(app, currentAppName, 'app-rail-link')),
      moreLink(shell, currentAppName, surfaceApps, 'app-rail-link')
    ];
    const runsItems = [
      ...runsPins.map((app) => appLink(app, currentAppName, 'app-rail-link')),
      ...management.map((app) => appLink(app, currentAppName, 'app-rail-link')),
      dashboardLockAction('app-rail-link'),
      aboutLink(shell)
    ];

    rail.innerHTML = [
      railGroupMarkup('keeps', 'journal.window.shell.rail.group.keeps', keepsItems),
      '<div class="app-rail-divider app-rail-divider--between" aria-hidden="true"></div>',
      railGroupMarkup('shape', 'journal.window.shell.rail.group.shape', shapeItems),
      '<div class="app-rail-spacer" aria-hidden="true"></div>',
      '<div class="app-rail-divider" aria-hidden="true"></div>',
      railGroupMarkup('runs', 'journal.window.shell.rail.group.runs', runsItems)
    ].join('');
    window.solWindowHost?.menuDrawn();
  }

  function renderAppDock(shell, currentAppName) {
    const dock = document.getElementById('app-dock');
    const currentApp = findApp(shell, currentAppName);
    if (!dock || !currentApp) return;
    const home = findApp(shell, 'home');
    const pins = pinnedApps(shell).slice(0, 2);
    const top = home ? [home, ...pins] : pins;
    dock.innerHTML = [
      ...top.map((app) => appLink(app, currentAppName, 'app-dock-link')),
      moreLink(shell, currentAppName, top, 'app-dock-link'),
      dashboardLockAction('app-dock-link')
    ].join('');
    watchDock(dock);
    fitDock();
  }

  // The bar at the bottom shows every name in it whole. Where one would be cut, by large
  // type, a long word or a narrow page, more and the lock keep their room and the others
  // follow from the front, by name alone, as many as fit. The rest are at the top of More.
  // What fits never depends on a count, so one that comes or goes moves nothing.
  const DOCK_LINK_MAX = 56;
  let dockWatch = null;
  let dockPressed = false;
  let dockFrame = 0;
  let dockTold = '';

  const dockLinks = (dock) => Array.from(dock.children);
  const labelOf = (link) => link.querySelector('.app-chrome-label');

  // Today and the pins that have no room in the bar as it is drawn now.
  function dockAside() {
    const dock = document.getElementById('app-dock');
    return dock ? dockLinks(dock).filter((link) => link.hidden).map((link) => link.getAttribute('data-app-name')) : [];
  }

  function fitDock() {
    dockFrame = 0;
    const dock = document.getElementById('app-dock');
    // Not under a finger: what it went down on is still there when it comes up.
    if (!dock || dockPressed) return;
    const root = document.documentElement;
    const links = dockLinks(dock);
    const focused = links.find((link) => link === document.activeElement);
    dock.classList.remove('is-short', 'is-tight');
    links.forEach((link) => { link.hidden = false; });
    if (dock.offsetHeight) {
      const whole = links.every((link) => {
        const label = labelOf(link);
        return label.scrollWidth <= label.clientWidth && link.offsetHeight <= DOCK_LINK_MAX;
      });
      if (!whole) {
        dock.classList.add('is-short');
        const over = () => dock.scrollWidth > dock.clientWidth;
        const places = links.filter((link) => !['more', null].includes(link.getAttribute('data-app-name')));
        while (over() && places.length) {
          places.pop().hidden = true;
        }
        if (over()) dock.classList.add('is-tight');
      }
      // What it reserves is what it takes, without the phone's own strip under it.
      const strip = parseFloat(window.getComputedStyle(dock).paddingBottom) - 8 || 0;
      root.style.setProperty('--app-dock-height', `${Math.round(dock.offsetHeight - strip)}px`);
    } else {
      root.style.removeProperty('--app-dock-height');
    }
    markAside();
    if (focused?.hidden) dock.querySelector('[data-app-name="more"]')?.focus({ preventScroll: true });
    // Told against what was last told: a bar drawn anew has nothing aside to compare with.
    const aside = dockAside().join();
    if (aside === dockTold) return;
    dockTold = aside;
    window.dispatchEvent(new window.CustomEvent('sol-dock-fit'));
  }

  // More stands for what isn't in the bar: it is current for them, and carries the most
  // pressing of their counts, each read out with its name.
  function markAside() {
    const dock = document.getElementById('app-dock');
    const more = dock?.querySelector?.('[data-app-name="more"]');
    if (!more) return;
    const aside = dockAside();
    more.querySelector('[data-chrome-badge="aside"]')?.remove();
    if (more.hasAttribute('data-stands-in')) {
      more.removeAttribute('data-stands-in');
      more.classList.remove('is-current');
    }
    if (!aside.length) return;
    if (aside.some((name) => dock.querySelector(`[data-app-name="${name}"]`)?.classList.contains('is-current'))) {
      more.setAttribute('data-stands-in', '');
      more.classList.add('is-current');
    }
    const counted = aside.filter((name) => badgesByView.has(name));
    if (!counted.length || more.querySelector('[data-chrome-badge]')) return;
    const order = ['danger', 'warn', 'review', 'neutral'];
    const spec = counted.map((name) => badgesByView.get(name))
      .sort((one, other) => order.indexOf(one.tone) - order.indexOf(other.tone))[0];
    const said = counted.map((name) => `${findApp(window.solShellData, name)?.label || ''} ${badgeSrText(name, badgesByView.get(name))}`.trim());
    const wrapper = document.createElement('span');
    wrapper.innerHTML = badgeHtml('aside', spec, said.join(', '));
    more.appendChild(wrapper.firstElementChild);
  }

  function fitDockSoon() {
    if (dockFrame) return;
    dockFrame = window.requestAnimationFrame(fitDock);
  }

  // The page turned, its type grew, a font arrived. The names are watched as well: a
  // phone's own text size reaches them without a word to the page.
  function watchDock(dock) {
    if (typeof window.ResizeObserver !== 'function') return;
    if (!dockWatch) {
      dockWatch = new window.ResizeObserver(fitDockSoon);
      dock.addEventListener('pointerdown', () => { dockPressed = true; });
      const up = () => {
        if (!dockPressed) return;
        // After the click that follows.
        window.setTimeout(() => { dockPressed = false; fitDockSoon(); }, 0);
      };
      window.addEventListener('pointerup', up, true);
      window.addEventListener('pointercancel', up, true);
    }
    dockWatch.disconnect();
    dockWatch.observe(dock);
    dockLinks(dock).forEach((link) => dockWatch.observe(labelOf(link)));
  }

  function renderStatusInstrument() {
    // Retained as a safe no-op for callers; Home and the Home rail/dock badge
    // now carry live status without a standalone chrome box.
  }

  // The view the rail marks as current, after a move inside the page.
  function markCurrent(name) {
    const shell = window.solShellData;
    if (!shell || !findApp(shell, name)) return;
    renderAppRail(shell, name);
    renderAppDock(shell, name);
  }

  // The lock comes and goes with its setting. The first answer about it mostly changes
  // nothing, and links that are drawn again lose a press or the focus that is on them.
  window.addEventListener('sol-dashboard-policy', () => {
    const shown = !!document.querySelector('#app-dock [data-sol-lock-now]');
    if (shown !== !!window.solDashboardLock?.enabled) markCurrent(pathContext().appName);
  });

  function updatePinnedViews(shell, pinnedList) {
    shell.pinned = Array.isArray(pinnedList) ? pinnedList.slice() : [];
    const current = pathContext().appName;
    if (!current || !findApp(shell, current)) return;
    renderAppRail(shell, current);
    renderAppDock(shell, current);
  }

  function updatePinOffersSeen(shell, seenList) {
    if (!shell) return;
    shell.pin_offers_seen = Array.isArray(seenList) ? seenList.slice() : [];
  }

  function shouldShowPinOffer(view, shellArg) {
    const shell = shellArg || window.solShellData;
    if (!shell || typeof view !== 'string' || !view) return false;
    if (typeof window.matchMedia === 'function' && window.matchMedia('(max-width: 700px)').matches) {
      return false;
    }
    const app = findApp(shell, view);
    if (!app || !app.pinnable) return false;
    const pinned = Array.isArray(shell.pinned) ? shell.pinned : [];
    const seen = Array.isArray(shell.pin_offers_seen) ? shell.pin_offers_seen : [];
    return !pinned.includes(view) && !seen.includes(view);
  }

  // Saves one of the shell's own lists. The reply can be lost after the save, so
  // the shell is read before anything is said of it. `take` draws what the journal
  // holds, and `holds` says whether this change is in it.
  async function saveShell(path, body, take, holds) {
    const drawn = (reply) => { take(reply); return reply; };
    const result = await window.SolWrites.settle(window.SolWrites.page(), {
      subject: `${path} ${body.view}`,
      intent: JSON.stringify(body),
      repeatable: true,
      refused: ['invalid_config_value'],
      send: () => window.apiJson(path, {
        method: 'PUT',
        headers: { 'Content-Type': 'application/json' },
        body: JSON.stringify(body)
      }).then(drawn),
      check: () => window.apiJson('/api/shell', { scope: 'shell' }).then(drawn),
      shown: holds
    });
    if (result.error) window.logError?.(result.error, { context: 'pin-offer', view: body.view });
    return result.state;
  }

  function mountPinOffer(hostEl, opts) {
    if (!hostEl || !opts || typeof opts.view !== 'string') return false;
    const view = opts.view;
    const message = String(opts.message || '').trim();
    if (!message) {
      hostEl.replaceChildren?.();
      hostEl.hidden = true;
      return false;
    }
    if (!window.solShellData && typeof window.whenShellReady === 'function') {
      window.whenShellReady(() => {
        if (hostEl.isConnected === false) return;
        mountPinOffer(hostEl, opts);
      });
      return false;
    }
    const shell = window.solShellData;
    if (!shell) return false;
    const app = findApp(shell, view);
    if (!app || !app.pinnable) {
      hostEl.replaceChildren?.();
      hostEl.hidden = true;
      return false;
    }

    if (hostEl.dataset?.pinOfferState === 'pinned' && hostEl.dataset?.pinOfferView === view) {
      return true;
    }

    if (!shouldShowPinOffer(view, shell)) {
      if (hostEl.dataset) {
        delete hostEl.dataset.pinOfferState;
        delete hostEl.dataset.pinOfferView;
      }
      hostEl.replaceChildren?.();
      hostEl.hidden = true;
      return false;
    }

    const primaryLink = opts.primaryLink && opts.primaryLink.href && opts.primaryLink.label
      ? `<a class="pin-offer-link" href="${escapeHtml(opts.primaryLink.href)}">${escapeHtml(opts.primaryLink.label)}</a>`
      : '';
    const pinLabel = window.JournalI18n.render('journal.window.pin.offer.action.pin', [
      ['view', view],
      ['view_name', String(app.label || view)]
    ]);
    const notNowLabel = window.JournalI18n.render('journal.window.pin.offer.not.now');
    const pinnedText = window.JournalI18n.render('journal.window.pin.offer.pinned', [
      ['view', view],
      ['view_name', String(app.label || view)]
    ]);
    const undoLabel = window.JournalI18n.render('journal.window.pin.offer.undo');

    const closeOffer = () => {
      if (hostEl.dataset) {
        delete hostEl.dataset.pinOfferState;
        delete hostEl.dataset.pinOfferView;
      }
      hostEl.replaceChildren?.();
      hostEl.hidden = true;
    };

    const setBusy = (busy) => {
      const buttons = hostEl.querySelectorAll ? hostEl.querySelectorAll('button') : [];
      for (const btn of buttons) btn.disabled = busy;
    };

    const savePin = (pinned) => saveShell('/api/shell/pins', { view, pinned },
      (reply) => { if (Array.isArray(reply?.pinned)) updatePinnedViews(shell, reply.pinned); },
      (reply) => Array.isArray(reply?.pinned) && reply.pinned.includes(view) === pinned);
    const saveSeen = () => saveShell('/api/shell/pin-offers', { view },
      (reply) => { if (Array.isArray(reply?.pin_offers_seen)) updatePinOffersSeen(shell, reply.pin_offers_seen); },
      (reply) => Array.isArray(reply?.pin_offers_seen) && reply.pin_offers_seen.includes(view));

    // The offer stays, with its buttons, and says what isn't known.
    const stay = (state) => {
      setBusy(false);
      const text = window.SolWrites.unsettledText(state);
      const line = hostEl.querySelector('.pin-offer-text');
      if (text && line) line.textContent = text;
    };

    const renderPinnedState = () => {
      if (hostEl.dataset) {
        hostEl.dataset.pinOfferView = view;
        hostEl.dataset.pinOfferState = 'pinned';
      }
      hostEl.hidden = false;
      hostEl.innerHTML =
        `<div class="pin-offer pin-offer--pinned" role="status" aria-live="polite" data-pin-offer="${escapeHtml(view)}">` +
        `<p class="pin-offer-text">${escapeHtml(pinnedText)}</p>` +
        '<div class="pin-offer-actions">' +
        primaryLink +
        `<button type="button" class="pin-offer-btn pin-offer-btn--quiet" data-pin-offer-action="undo">${escapeHtml(undoLabel)}</button>` +
        '</div>' +
        '</div>';
      const undoBtn = hostEl.querySelector('[data-pin-offer-action="undo"]');
      undoBtn?.addEventListener('click', async () => {
        setBusy(true);
        const state = await savePin(false);
        if (state === 'saved') closeOffer();
        else stay(state);
      });
    };

    if (hostEl.dataset) {
      hostEl.dataset.pinOfferView = view;
      hostEl.dataset.pinOfferState = 'offer';
    }
    hostEl.hidden = false;
    hostEl.innerHTML =
      `<div class="pin-offer" data-pin-offer="${escapeHtml(view)}">` +
      `<p class="pin-offer-text">${escapeHtml(message)}</p>` +
      '<div class="pin-offer-actions">' +
      primaryLink +
      `<button type="button" class="pin-offer-btn pin-offer-btn--primary" data-pin-offer-action="pin">${escapeHtml(pinLabel)}</button>` +
      `<button type="button" class="pin-offer-btn pin-offer-btn--quiet" data-pin-offer-action="dismiss">${escapeHtml(notNowLabel)}</button>` +
      '</div>' +
      '</div>';

    const pinBtn = hostEl.querySelector('[data-pin-offer-action="pin"]');
    const dismissBtn = hostEl.querySelector('[data-pin-offer-action="dismiss"]');

    pinBtn?.addEventListener('click', async () => {
      setBusy(true);
      const state = await savePin(true);
      if (state !== 'saved') { stay(state); return; }
      // After the pin, so that a question the owner still has to answer is about the
      // pin. Nothing waits for it: a pinned view makes no offer anyway.
      saveSeen();
      const seen = Array.isArray(shell.pin_offers_seen) ? shell.pin_offers_seen : [];
      if (!seen.includes(view)) updatePinOffersSeen(shell, [...seen, view]);
      renderPinnedState();
    });

    dismissBtn?.addEventListener('click', async () => {
      setBusy(true);
      const state = await saveSeen();
      if (state === 'saved') closeOffer();
      else stay(state);
    });

    return true;
  }

  let homeBadgeDelta = null;

  function setHomeBadgeDelta(delta) {
    if (delta && typeof delta === 'object') {
      const issues = Number.isFinite(delta.issues) ? Math.max(0, Math.floor(delta.issues)) : 0;
      const severity = delta.severity === 'red' ? 'red' : (delta.severity === 'amber' ? 'amber' : null);
      const uncertain = Boolean(delta.uncertain);
      homeBadgeDelta = { issues, severity, uncertain };
    } else {
      homeBadgeDelta = null;
    }
    if (typeof window.dispatchEvent === 'function' && typeof window.CustomEvent === 'function') {
      try {
        window.dispatchEvent(new window.CustomEvent('sol:home-badge-delta', { detail: homeBadgeDelta }));
      } catch (_) {}
    }
  }

  function getHomeBadgeDelta() {
    return homeBadgeDelta ? { ...homeBadgeDelta } : null;
  }

  if (!window.solShellChrome) {
    window.solShellChrome = {
      renderAppRail,
      renderAppDock,
      renderStatusInstrument,
      updatePinnedViews,
      updatePinOffersSeen,
      markCurrent,
      setBadge,
      getBadge,
      badgeMarkup,
      dockAside,
      setHomeBadgeDelta,
      getHomeBadgeDelta,
      shouldShowPinOffer,
      mountPinOffer,
    };
  }

  function seedGlobals(shell) {
    if (window.JournalClock && shell.clock) {
      window.JournalClock.seed(shell.clock);
    }
    window.CONVEY_SETTINGS = {
      reportingEnabled: shell.settings?.reporting_enabled !== false
    };
    window.solstoneOutside?.setPortalLanguage?.(shell.language ?? null);
  }

  async function loadBackground(app) {
    if (!app.background_url) return;
    try {
      const response = await fetch(app.background_url, { credentials: 'same-origin' });
      if (!response.ok) {
        throw new Error(window.JournalI18n.render('journal.window.shared.api.request.failed.http', [['http_status', String(response.status)]]));
      }
      const code = await response.text();
      new Function(code)();
    } catch (err) {
      window.AppServices?.markBackgroundFailing?.(app.name, err);
      window.logError?.(err, { context: 'app-bg-register', app: app.name });
    }
  }

  // The shell's state as the rest of the shell reads it: the app definitions
  // that ship in this bundle, for the apps this journal serves (named by
  // `/api/shell`), with the per-request part beside them.
  // A name this bundle has no definition for means the journal is now another
  // build than this page: the page reloads once (the same rule as a stale
  // asset), and meanwhile shows the apps it does know.
  const SHELL_BUILD_RELOAD_STAMP_KEY = 'solstone.shellBuildReloadAt';

  function localizeApp(app) {
    const text = (value) => typeof value === "string" && value.startsWith("journal.window.") ? window.JournalI18n.render(value) : value;
    const nav = app.date_nav;
    const dateNav = nav && {
      ...nav,
      unit: {
        one: text(nav.unit.one),
        other: text(nav.unit.other),
        none: text(nav.unit.none)
      }
    };
    return {
      ...app,
      label: text(app.label),
      description: text(app.description),
      source: text(app.source),
      date_nav: dateNav
    };
  }

  function shellFrom(state) {
    const registry = window.SOL_SHELL_REGISTRY || {};
    const definitions = new Map((registry.apps || []).map((app) => [app.name, app]));
    const names = Array.isArray(state && state.app_names) ? state.app_names : [];
    if (names.some((name) => !definitions.has(name)) && typeof window.reloadOnce === 'function') {
      window.reloadOnce(SHELL_BUILD_RELOAD_STAMP_KEY);
    }
    return Object.assign({}, state, {
      apps: names.map((name) => definitions.get(name)).filter(Boolean).map(localizeApp),
      settings: registry.settings || {}
    });
  }

  // The answer the page's head started is taken inside apiJson, by its address.
  async function readShell() {
    return shellFrom(await window.apiJson('/api/shell', { scope: 'shell' }));
  }

  // The rest of the shell is a second file. A fast view loads it when that
  // view is ready, so the wait for the view does not include it. A view
  // still reading loads it three seconds after this script starts, so a
  // slow first read does not hold the rest of the page. It runs as soon as it
  // is here (`async`): in order, it would hold the scripts of a view opened
  // while it loads. The answer says whether it ran, for a press that needs it.
  // A load that failed can be asked for again.
  const SHELL_REST_AFTER_MS = 3000;
  const CATALOG_PROBE_DEADLINE_MS = 3000;
  let shellRest = null;
  function loadShellRest() {
    if (shellRest) return shellRest;
    const holder = document.querySelector('script[data-shell-part="rest"]');
    const src = holder && holder.getAttribute('data-src');
    if (!src) return Promise.resolve(false);
    shellRest = new Promise((resolve) => {
      const el = document.createElement('script');
      el.src = src;
      el.async = true;
      el.onload = () => resolve(true);
      el.onerror = () => {
        shellRest = null;
        resolve(false);
      };
      document.head.appendChild(el);
    });
    return shellRest;
  }
  window.loadShellRest = loadShellRest;
  const shellRestTimer = setTimeout(loadShellRest, SHELL_REST_AFTER_MS);

  function probeStaleCatalogAssets() {
    if (typeof window.recoverFromStaleAsset !== 'function'
      || typeof document.querySelectorAll !== 'function') {
      return Promise.resolve(false);
    }
    const urls = Array.from(document.querySelectorAll('script[data-shell-part="catalog"]'))
      .map((script) => (typeof script?.getAttribute === 'function' ? script.getAttribute('src') : null) || script?.src || '')
      .filter(Boolean);
    if (!urls.length) {
      return Promise.resolve(false);
    }
    return new Promise((resolve) => {
      let settled = false;
      let pending = urls.length;
      const controller = typeof AbortController === 'function' ? new AbortController() : null;
      const finish = (reloaded) => {
        if (settled) return;
        settled = true;
        clearTimeout(timer);
        controller?.abort();
        resolve(reloaded);
      };
      const timer = setTimeout(() => finish(false), CATALOG_PROBE_DEADLINE_MS);
      const onSettled = (reloaded) => {
        if (reloaded) {
          finish(true);
        } else if (--pending === 0) {
          finish(false);
        }
      };
      for (const url of urls) {
        let probe;
        try {
          probe = Promise.resolve(
            window.recoverFromStaleAsset(url, controller ? { signal: controller.signal } : undefined)
          );
        } catch (_) {
          onSettled(false);
          continue;
        }
        probe.then(onSettled, () => onSettled(false));
      }
    });
  }

  // `allMessages`: a message was missing the time before, so "try again" asks
  // for every view's messages, not only this one's.
  async function boot({ allMessages = false } = {}) {
    performance.mark('shell:scripts-loaded');
    if (!window.JournalI18n || !window.CONVEY_COPY) {
      clearTimeout(shellRestTimer);
      window.settleEarly?.();
      if (await probeStaleCatalogAssets()) {
        return;
      }
      showShellError(window.solLoadPageAgain, new Error('Catalog unavailable'));
      return;
    }
    const startedAt = Date.now();
    // The provenance table loads beside the shell API; the workspace mounts
    // once it settles or 1500 ms after boot began, whichever is first.
    const labelsPromise = (window.JournalFormat && typeof window.JournalFormat.beginStreamLabels === 'function')
      ? window.JournalFormat.beginStreamLabels()
      : Promise.resolve(false);

    const context = pathContext();
    applyChromeCopy();
    try {
      const shell = await readShell();
      performance.mark('shell:answered');
      const app = findApp(shell, context.appName);
      if (!app) {
        throw new Error('Unknown app');
      }
      seedGlobals(shell);
      renderAppRail(shell, app.name);
      renderAppDock(shell, app.name);
      applyBodyState(app);
      if (await window.solDashboardLock?.mayOpen?.() === false) return;
      // Back can have gone to another view's address in the meantime.
      if (pathContext().appName !== context.appName) {
        await boot({ allMessages });
        return;
      }
      await window.solRouter.openDay(app);
      window.resolveSolShellReady(shell);

      for (const backgroundApp of shell.apps || []) {
        await loadBackground(backgroundApp);
      }

      if (!app.workspace_url) {
        throw new Error('Workspace unavailable');
      }

      let raceTimerId = null;
      const raceTimeoutPromise = new Promise((resolve) => {
        const remaining = Math.max(0, 1500 - (Date.now() - startedAt));
        raceTimerId = setTimeout(() => {
          resolve('timeout');
        }, remaining);
      });

      const winner = await Promise.race([
        labelsPromise.then(() => 'labels', () => 'labels'),
        raceTimeoutPromise,
      ]);
      if (winner === 'labels' && raceTimerId !== null) {
        clearTimeout(raceTimerId);
      }
      if (winner === 'timeout' && window.JournalFormat
        && typeof window.JournalFormat.logStreamLabelProblem === 'function') {
        window.JournalFormat.logStreamLabelProblem('slow');
      }

      try {
        await window.mountWorkspaceFragment(app.workspace_url, { appName: app.name, allMessages });
      } finally {
        // A pilot view keeps the page from here on, even one whose first
        // load failed: it reads again when the live stream connects.
        window.solRouter?.start(app.name);
      }
    } catch (error) {
      loadShellRest();
      if (window.logError) {
        window.logError(error, { context: 'shell-boot' });
      }
      const every = allMessages || error?.name === 'MissingMessageError';
      // Once, whether it is the owner who presses or the journal that answers after all.
      let begun = false;
      const again = () => {
        if (begun) return;
        begun = true;
        boot({ allMessages: every });
      };
      // Nobody had said whose journal this is. When it is said after all, the view opens.
      if (error?.name === 'JournalUnknown') window.addEventListener('sol-dashboard-journal-heard', again, { once: true });
      showShellError(again, error);
    }
  }

  boot();
})();
