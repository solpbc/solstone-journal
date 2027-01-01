// SPDX-License-Identifier: AGPL-3.0-only
// Copyright (c) 2026 sol pbc

// `room`: there is nearly always a line for this view, so its card is drawn with
// space for it. Without that, each line that arrives moves every card below.
const MORE_STATE_FIELDS = [
  {"view":"experiences","url":"/app/experiences/api/index","path":["coverage"],"room":true},
  {"view":"activities","url":"/app/activities/api/index","path":["coverage"],"room":true},
  {"view":"memories","url":"/app/transcripts/api/index","path":["coverage"],"room":true},
  {"view":"archive","url":"/app/archive/api/now","path":["archive"],"room":true},
  {"view":"map","url":"/app/map/api/index","path":["coverage"],"room":true},
  {"view":"body","url":"/app/body/api/index","path":["coverage"],"room":true},
  {"view":"items","url":"/app/items/api/list?limit=0","path":["total_all"],"room":true},
  {"view":"speakers","url":"/app/speakers/api/index","path":["coverage"],"room":true},
  {"view":"entities","url":"/app/entities/api/journal/summary","path":["folder_counts","all"],"room":true},
  {"view":"import","url":"/app/import/api/list","path":["total"],"room":true},
  {"view":"network","url":"/app/network/api/clients","path":["clients"]},
  {"view":"thinking","url":"/app/thinking/api/state","path":["providers","active_lane","lane"]},
  {"view":"curation","url":"/app/curation/api/summary","path":["to_review"],"room":true},
  {"view":"agents","url":"/app/agents/api/state","path":["connections"],"room":true},
  {"view":"backup","url":"/app/backup/status","path":["success"]}
];

// More on the view contract: this script only registers. Nothing of the view
// runs when the script loads. The backup helper is the fragment's, loaded
// once for the page, and dispose does not remove it.
(function () {
  // A pin outlives the view: the owner can leave while it is on its way. Its
  // answer is drawn on whichever page is open by then, and one that got none
  // is looked up by the next page.
  const pinWrites = new Set();
  let page = null; // the page as it is drawn now: { ctx, root, settle }
  // Counts every change of a pin that goes out or is answered.
  let pinMoves = 0;
  // How long the page waits for those pins before it draws the cards.
  const PIN_WAIT_MS = 1000;
  const STATE_CACHE_TTL_MS = 30000;
  const STATE_CONCURRENCY = 3;
  const stateCache = new Map();
  const latestRead = new WeakMap();

  const GROUPS = [
    ['keeps', window.JournalI18n.render('journal.window.more.window.explanation.what.your.journal.keeps'), window.JournalI18n.render('journal.window.more.window.explanation.your.days.as.your.journal.holds')],
    ['shape', window.JournalI18n.render('journal.window.more.group.shape'), window.JournalI18n.render('journal.window.more.window.explanation.fix.and.tidy.what.it.keeps')],
    ['runs', window.JournalI18n.render('journal.window.more.group.runs'), window.JournalI18n.render('journal.window.more.window.explanation.set.it.up.and.keep.it')]
  ];
  const COVERAGE_VIEWS = ['experiences', 'activities', 'memories', 'map', 'body', 'speakers'];
  // lucide `pin`, inlined so the page doesn't fetch the whole icon catalogue for it.
  const PIN_ICON = '<svg xmlns="http://www.w3.org/2000/svg" viewBox="0 0 24 24" fill="none" stroke="currentColor" stroke-width="1.5" stroke-linecap="round" stroke-linejoin="round" aria-hidden="true"><path d="M12 17v5"/><path class="more-pin-head" d="M9 10.76a2 2 0 0 1-1.11 1.79l-1.78.9A2 2 0 0 0 5 15.24V16a1 1 0 0 0 1 1h12a1 1 0 0 0 1-1v-.76a2 2 0 0 0-1.11-1.79l-1.78-.9A2 2 0 0 1 15 10.76V7a1 1 0 0 1 1-1 2 2 0 0 0 0-4H8a2 2 0 0 0 0 4 1 1 0 0 1 1 1z"/></svg>';

  function escapeHtml(value) {
    return window.AppServices && window.AppServices.escapeHtml
      ? window.AppServices.escapeHtml(String(value))
      : String(value)
        .replace(/&/g, '&amp;')
        .replace(/</g, '&lt;')
        .replace(/>/g, '&gt;')
        .replace(/"/g, '&quot;');
  }

  function leaf(body, path) {
    let current = body;
    for (const key of path) {
      if (current === null || current === undefined || typeof current !== 'object') return undefined;
      current = current[key];
    }
    return current;
  }

  function formatCount(n) {
    try {
      return new Intl.NumberFormat(window.JournalI18n?.formatLocale || undefined).format(n);
    } catch (_) {
      return String(n);
    }
  }

  function stateFor(view, body) {
    if (body === null || typeof body !== 'object') return null;
    if (COVERAGE_VIEWS.indexOf(view) !== -1) {
      if (!Object.prototype.hasOwnProperty.call(body, 'coverage')) return null;
      if (body.freshness && body.freshness.complete === false) return null;
      if (body.coverage === null) return { text: window.JournalI18n.render('journal.window.more.text.nothing.yet'), action: false };
      if (typeof body.coverage !== 'object' || typeof body.coverage.start !== 'string') return null;
      const since = window.JournalFormat && typeof window.JournalFormat.sinceDay === 'function'
        ? window.JournalFormat.sinceDay(body.coverage.start)
        : '';
      if (!since) return null;
      return { text: window.JournalI18n.render('journal.window.more.coverage.start', [['date', String(since)]]), action: false };
    }
    if (view === 'entities') {
      const count = leaf(body, ['folder_counts', 'all']);
      if (typeof count !== 'number') return null;
      if (count > 0) return { text: window.JournalI18n.render('journal.window.more.entities.count', [['quantity', window.JournalI18n.cardinalQuantity(count)], ['count', formatCount(count)]]), action: false };
      if (count === 0) return { text: window.JournalI18n.render('journal.window.more.text.nothing.yet'), action: false };
      return null;
    }
    if (view === 'items') {
      const count = body.total_all;
      if (typeof count !== 'number' || !Number.isFinite(count) || count < 0) return null;
      if (count > 0) return { text: window.JournalI18n.render('journal.window.more.items.count', [['quantity', window.JournalI18n.cardinalQuantity(count)], ['count', formatCount(count)]]), action: false };
      return { text: window.JournalI18n.render('journal.window.more.text.nothing.yet'), action: false };
    }
    if (view === 'archive') {
      if (body.archive === 'can_turn_on') return { text: window.JournalI18n.render('journal.window.archive.more.off'), action: false };
      if (body.archive !== 'on') return null;
      if (!body.bundles) return { text: window.JournalI18n.render('journal.window.more.text.nothing.yet'), action: false };
      if (!Number.isInteger(body.stars)) return { text: window.JournalI18n.render('journal.window.archive.more.yet'), action: false };
      return body.stars > 0
        ? { text: window.JournalI18n.render('journal.window.archive.more.stars', [['count', String(body.stars)]]), action: false }
        : { text: window.JournalI18n.render('journal.window.archive.more.none'), action: true };
    }
    if (view === 'import') {
      if (typeof body.total !== 'number') return null;
      if (body.total === 0) return { text: window.JournalI18n.render('journal.window.more.text.none.yet'), action: false };
      if (body.total >= 1) return { text: window.JournalI18n.render('journal.window.more.imports.count', [['quantity', window.JournalI18n.cardinalQuantity(body.total)], ['count', formatCount(body.total)]]), action: false };
      return null;
    }
    if (view === 'network') {
      if (!Array.isArray(body.clients)) return null;
      if (body.clients.length === 0) return { text: window.JournalI18n.render('journal.window.more.text.no.devices.yet'), action: true };
      return null;
    }
    if (view === 'thinking') {
      const lane = leaf(body, ['providers', 'active_lane', 'lane']);
      if (lane === undefined || lane === 'none') return { text: window.JournalI18n.render('journal.window.more.text.not.set.up.yet'), action: true };
      return null;
    }
    if (view === 'curation') {
      const count = body.to_review;
      if (typeof count !== 'number' || !Number.isFinite(count) || count < 0) return null;
      if (count > 0) return { text: window.JournalI18n.render('journal.window.more.review.count', [['quantity', window.JournalI18n.cardinalQuantity(count)], ['count', formatCount(count)]]), action: true };
      if (count === 0) return { text: window.JournalI18n.render('journal.window.more.text.nothing.to.review'), action: false };
      return null;
    }
    if (view === 'agents') {
      if (!Array.isArray(body.connections)) return null;
      const count = body.connections.length;
      if (count > 0) return { text: window.JournalI18n.render('journal.window.more.agents.count', [['quantity', window.JournalI18n.cardinalQuantity(count)], ['count', formatCount(count)]]), action: false };
      if (count === 0) return { text: window.JournalI18n.render('journal.window.more.text.none.yet'), action: false };
      return null;
    }
    if (view === 'tiles') {
      if (!Array.isArray(body.installed) || !Array.isArray(body.suggested)) return null;
      const installed = body.installed.length;
      const suggested = body.suggested.length;
      const updates = body.installed.filter((tile) => tile && tile.pending).length;
      const parts = [];
      if (installed > 0) {
        parts.push(window.JournalI18n.render('journal.window.more.tiles.state.counts', [
          ['quantity', window.JournalI18n.cardinalQuantity(installed)],
          ['count', String(installed)]
        ]));
      }
      if (suggested > 0) {
        parts.push(window.JournalI18n.render('journal.window.more.tiles.state.suggested', [
          ['quantity', window.JournalI18n.cardinalQuantity(suggested)],
          ['count', String(suggested)]
        ]));
      }
      if (updates > 0) {
        parts.push(window.JournalI18n.render('journal.window.more.tiles.state.updates', [
          ['quantity', window.JournalI18n.cardinalQuantity(updates)],
          ['count', String(updates)]
        ]));
      }
      if (parts.length === 0) {
        return { text: window.JournalI18n.render('journal.window.more.tiles.state.empty'), action: false };
      }
      return { text: parts.join(' · '), action: suggested > 0 || updates > 0 };
    }
    if (view === 'backup') {
      if (body.success !== true) return null;
      if (!window.BackupStatus || typeof window.BackupStatus.initialPanel !== 'function') return null;
      const panel = window.BackupStatus.initialPanel(body);
      if (panel === 'intro') return { text: window.JournalI18n.render('journal.window.more.text.not.set.up.yet'), action: true };
      return null;
    }
    return null;
  }

  function appsIn(shell, group) {
    return (shell.apps || [])
      .filter((app) => app.name !== 'more' && app.focus && app.focus.group === group)
      .sort((left, right) => left.focus.rank - right.focus.rank);
  }

  function pinnedSet(shell) {
    return new Set(Array.isArray(shell.pinned) ? shell.pinned : []);
  }

  function hasRoom(view) {
    return view === 'tiles' || MORE_STATE_FIELDS.some((field) => field.room && field.view === view);
  }

  function cardMarkup(app, pinned, pinIcon) {
    const icon = app.icon_svg || '';
    const source = app.source
      ? `<span class="more-card-source">${escapeHtml(app.source)}</span>`
      : '';
    const control = app.pinnable
      ? `<button type="button" class="more-pin more-pin-button" data-place-part="pin" data-pin-view="${escapeHtml(app.name)}" aria-pressed="${pinned ? 'true' : 'false'}" aria-label="${escapeHtml(pinLabel(app, pinned))}" title="${escapeHtml(pinLabel(app, pinned))}">${pinIcon}</button>`
      : `<span class="more-pin more-pin-static" title="${window.JournalI18n.renderHtml('journal.window.more.tooltip.always.in.the.side.rail')}" aria-hidden="true">${pinIcon}</span>`;
    return (
      `<article class="more-card" data-app-name="${escapeHtml(app.name)}" data-place="${escapeHtml(app.name)}">` +
      `<a class="more-card-link" data-place-part="open" data-menu-view="${escapeHtml(app.name)}" href="/app/${encodeURIComponent(app.name)}/">` +
      `<span class="more-card-top"><span class="more-card-icon app-chrome-icon" aria-hidden="true">${icon}</span>` +
      `<span class="more-card-label">${escapeHtml(app.label)}</span></span>` +
      (hasRoom(app.name) ? '<span class="more-line"><span class="more-state" hidden></span></span>' : '<span class="more-state" hidden></span>') +
      `<span class="more-card-desc">${escapeHtml(app.description || '')}</span>` +
      source +
      `</a>` +
      control +
      `</article>`
    );
  }

  // The views left with work unfinished, pinned or not. Only a view's name and
  // how far along it was: what is in it is the owner's and stays there.
  function unfinishedMarkup(shell) {
    const cards = (window.solPlaces?.unfinished() || []).map(({ view, position, href }) => {
      const app = (shell.apps || []).find((item) => item.name === view);
      if (!app) return '';
      const at = position && window.JournalI18n.render('journal.window.more.unfinished.position', [
        ['at', formatCount(position.at)], ['of', formatCount(position.of)]
      ]);
      // The one page of today's that keeps work. Its card is a link to it, and not
      // today's in the menu.
      const label = href ? window.JournalI18n.render('journal.window.home.originals.page.title') : app.label;
      return (
        (href ? `<a class="more-resume" href="${escapeHtml(href)}">`
          : `<a class="more-resume" data-menu-view="${escapeHtml(view)}" href="/app/${encodeURIComponent(view)}/">`) +
        `<span class="more-card-icon app-chrome-icon" aria-hidden="true">${app.icon_svg || ''}</span>` +
        `<span class="more-card-label">${escapeHtml(label)}</span>` +
        (at ? `<span class="more-state">${escapeHtml(at)}</span>` : '') +
        '</a>'
      );
    }).join('');
    return cards && (
      '<section class="more-unfinished" aria-labelledby="more-unfinished-heading">' +
      `<h2 id="more-unfinished-heading">${window.JournalI18n.renderHtml('journal.window.more.unfinished.heading')}</h2>` +
      `<div class="more-resumes">${cards}</div></section>`
    );
  }

  // Today and the pins that have no room in the bar at the bottom, first and whole. The
  // filter below leaves them alone.
  function drawFirst(root, shell) {
    const box = root.querySelector('#more-first');
    if (!box) return;
    const names = window.solShellChrome?.dockAside?.() || [];
    const at = box.contains(document.activeElement) ? document.activeElement.getAttribute('data-app-name') : null;
    box.innerHTML = names.map((name) => (shell.apps || []).find((app) => app.name === name)).filter(Boolean).map((app, index) => (
      `<a class="more-resume" data-place="bar:${escapeHtml(app.name)}" data-place-part="open" data-app-name="${escapeHtml(app.name)}" data-menu-view="${escapeHtml(app.name)}" href="/app/${encodeURIComponent(app.name)}/"${index ? '' : ' data-arrival-focus="first"'}>` +
      `<span class="more-card-icon app-chrome-icon" aria-hidden="true">${app.icon_svg || ''}</span>` +
      `<span class="more-card-label">${escapeHtml(app.label)}</span>` +
      `${window.solShellChrome.badgeMarkup(app.name)}</a>`
    )).join('');
    box.hidden = !names.length;
    // It says the bar shows them.
    root.querySelector('.more-dock-pins').hidden = names.length > 0;
    if (at) (box.querySelector(`[data-app-name="${at}"]`) || root).focus({ preventScroll: true });
  }

  // The bar changed under an open page: a pin, the phone turned, larger type. What the
  // owner has in front of them stays where it is.
  function redrawFirst(root, shell, ctx) {
    const below = root.querySelector('#more-filter');
    if (!below) return;
    const page = document.documentElement;
    const top = below.getBoundingClientRect().top;
    page.style.overflowAnchor = 'none';
    drawFirst(root, shell);
    if (top < 0) window.scrollBy(0, below.getBoundingClientRect().top - top);
    ctx.setTimeout(() => page.style.removeProperty('overflow-anchor'), 100);
  }

  function pinLabel(app, pinned) {
    return pinned
      ? window.JournalI18n.render('journal.window.more.pin.status.action.unpin', [['view', String(app.name || '')], ['view_name', String(app.label)]])
      : window.JournalI18n.render('journal.window.more.pin.status.action.pin', [['view', String(app.name || '')], ['view_name', String(app.label)]]);
  }

  function paint(root, shell, pinIcon) {
    const pins = pinnedSet(shell);
    const groups = GROUPS.map(([group, title, subtitle]) => {
      const cards = appsIn(shell, group).map((app) => cardMarkup(app, pins.has(app.name), pinIcon)).join('');
      return (
        `<section class="more-group" data-focus="${group}">` +
        `<h2>${title}</h2>` +
        `<p class="more-sub">${subtitle}</p>` +
        `<div class="more-grid">${cards}</div>` +
        `</section>`
      );
    }).join('');
    root.innerHTML =
      `<h1 class="page-title">${window.JournalI18n.renderHtml('journal.window.more.page.heading.more')}</h1>` +
      '<div id="more-first" class="more-resumes more-first" hidden></div>' +
      `<p class="more-lede">${window.JournalI18n.renderHtml('journal.window.more.visible.text.every.view.your.journal.has.what')}</p>` +
      unfinishedMarkup(shell) +
      `<p class="more-dock-pins">${window.JournalI18n.renderHtml('journal.window.more.dock.pins')}</p>` +
      `<label class="visually-hidden" for="more-filter">${window.JournalI18n.renderHtml('journal.window.more.field.label.filter.views')}</label>` +
      `<input id="more-filter" class="more-filter" type="search" placeholder="${window.JournalI18n.renderHtml('journal.window.more.field.placeholder.type.to.filter.views')}" autocomplete="off">` +
      groups +
      `<p class="more-empty" hidden>${window.JournalI18n.renderHtml('journal.window.more.visible.text.no.views.match.that')}</p>`;
  }

  function syncPins(root, shell) {
    const pins = pinnedSet(shell);
    root.querySelectorAll('[data-pin-view]').forEach((button) => {
      const app = (shell.apps || []).find((item) => item.name === button.getAttribute('data-pin-view'));
      if (!app) return;
      const pinned = pins.has(app.name);
      button.setAttribute('aria-pressed', pinned ? 'true' : 'false');
      const label = pinLabel(app, pinned);
      button.setAttribute('aria-label', label);
      button.setAttribute('title', label);
    });
  }

  function applyPinned(root, shell, pinned) {
    if (window.solShellChrome && typeof window.solShellChrome.updatePinnedViews === 'function') {
      window.solShellChrome.updatePinnedViews(shell, pinned);
    } else {
      shell.pinned = Array.isArray(pinned) ? pinned.slice() : [];
    }
    if (root) syncPins(root, shell);
  }

  // Draws a list of pins, asked for when the count above was `since`. Answers can
  // come in any order: with a change since then, the list says only what became of
  // `view`, the pin it was asked about.
  function drawPins(shell, pinned, since, view) {
    if (since !== pinMoves) {
      const now = Array.from(shell.pinned || []);
      if (!view || now.includes(view) === pinned.includes(view)) return;
      pinned = pinned.includes(view) ? now.concat(view) : now.filter((name) => name !== view);
    }
    const open = page && here(page.ctx, page.root) ? page : null;
    applyPinned(open && open.root, shell, pinned);
    if (open) open.settle();
  }

  // On the card whose pin was pressed: the page can be scrolled far from its
  // top. Added with its words, so a screen reader announces it.
  function showSaveError(button, text) {
    const card = button.closest('.more-card');
    if (!card) return;
    clearSaveError(button);
    const line = document.createElement('p');
    line.className = 'more-pin-error';
    line.setAttribute('role', 'alert');
    line.textContent = text;
    card.appendChild(line);
  }

  function clearSaveError(button) {
    const card = button.closest('.more-card');
    const line = card && card.querySelector('.more-pin-error');
    if (line) line.remove();
  }

  function applyFilter(root) {
    const input = root.querySelector('#more-filter');
    const empty = root.querySelector('.more-empty');
    if (!input) return;
    const query = window.JournalI18n.filterText(input.value.trim());
    let visible = 0;
    root.querySelectorAll('.more-card').forEach((card) => {
      const name = card.getAttribute('data-app-name');
      const app = card._app;
      const keywords = app && app.keywords ? app.keywords.join(' ') : '';
      const source = app && app.source ? app.source : '';
      const description = app && app.description ? app.description : '';
      const label = app && app.label ? app.label : '';
      const blob = window.JournalI18n.filterText(label + ' ' + name + ' ' + description + ' ' + source + ' ' + keywords);
      const matches = blob.includes(query);
      card.hidden = !matches;
      if (matches) visible += 1;
    });
    root.querySelectorAll('.more-group').forEach((group) => {
      group.hidden = !group.querySelector('.more-card:not([hidden])');
    });
    // Each of those views has its card below, which the filter finds.
    const unfinished = root.querySelector('.more-unfinished');
    if (unfinished) unfinished.hidden = query !== '';
    if (empty) empty.hidden = visible !== 0;
  }

  function rememberApps(root, shell) {
    root.querySelectorAll('.more-card').forEach((card) => {
      const name = card.getAttribute('data-app-name');
      card._app = (shell.apps || []).find((app) => app.name === name) || null;
    });
  }

  function here(ctx, root) {
    return !ctx.disposed && root && root.isConnected;
  }

  function installPins(root, shell, ctx) {
    const busy = new Set();
    // The pins the owner was told couldn't be confirmed, and what they asked for.
    const unsure = new Map();
    page = {
      ctx,
      root,
      // Whatever the pins drawn now answer is no longer in doubt.
      settle() {
        const pins = pinnedSet(shell);
        unsure.forEach(({ button, want }, name) => {
          if (busy.has(name) || pins.has(name) !== want) return;
          unsure.delete(name);
          clearSaveError(button);
          window.SolWrites.settled(ctx, `pin:${name}`);
        });
      },
    };
    const readPins = async (view) => {
      const since = pinMoves;
      const fresh = await ctx.read('/api/shell', { fresh: true, noAuthRedirect: true });
      if (!Array.isArray(fresh?.pinned)) throw new Error('shell response');
      drawPins(shell, fresh.pinned, since, view);
      return fresh.pinned;
    };
    ctx.onReturn(async () => {
      if (unsure.size && !busy.size) await readPins().catch(() => {});
    });
    root.querySelectorAll('[data-pin-view]').forEach((button) => {
      ctx.on(button, 'click', async () => {
        const name = button.getAttribute('data-pin-view');
        if (busy.has(name)) return;
        busy.add(name);
        // Not `disabled`: that would drop the keyboard focus from the pin.
        button.setAttribute('aria-disabled', 'true');
        clearSaveError(button);
        const want = button.getAttribute('aria-pressed') !== 'true';
        let write = null;
        const tell = (result) => {
          const text = result.state === 'refused' || result.state === 'denied'
            ? window.JournalI18n.render('journal.window.more.visible.text.couldn.t.save.that.try.again')
            : window.SolWrites.unsettledText(result.state);
          if (text) showSaveError(button, text);
          else clearSaveError(button);
          if (result.state === 'unconfirmed') unsure.set(name, { button, want });
          else unsure.delete(name);
        };
        const result = await window.SolWrites.settle(ctx, {
          subject: `pin:${name}`,
          intent: String(want),
          repeatable: true,
          refused: ['invalid_config_value'],
          send: () => {
            const since = pinMoves += 1;
            const request = ctx.read('/api/shell/pins', {
              method: 'PUT',
              headers: { 'content-type': 'application/json' },
              body: JSON.stringify({ view: name, pinned: want }),
              noAuthRedirect: true
            }).then((response) => {
              if (!response || !Array.isArray(response.pinned)) throw new Error('pins response');
              drawPins(shell, response.pinned, since, name);
              pinMoves += 1;
              return response;
            });
            write = request.then(() => { pinWrites.delete(write); return true; }, () => false);
            pinWrites.add(write);
            return request;
          },
          check: () => readPins(name),
          shown: (pinned) => pinned.includes(name) === want,
          late: tell
        });
        busy.delete(name);
        if (!here(ctx, root)) return;
        pinWrites.delete(write);
        button.removeAttribute('aria-disabled');
        tell(result);
      });
    });
  }

  function paintSlot(slot, state) {
    if (!state) return;
    slot.textContent = state.text;
    slot.className = state.action ? 'more-state more-state-action' : 'more-state';
    slot.hidden = false;
  }

  function loadStates(root, ctx, timeout, useCache) {
    const fields = MORE_STATE_FIELDS.slice();
    // Optional view: fetched only when the shell advertises its card.
    if (root.querySelector('.more-card[data-app-name="tiles"]')) {
      fields.push({ view: 'tiles', url: '/app/tiles/api/list' });
    }
    const pending = [];
    const read = {};
    const now = Date.now();
    for (const field of fields) {
      const card = root.querySelector('.more-card[data-app-name="' + field.view + '"]');
      const slot = card && card.querySelector('.more-state');
      if (!slot) continue;
      // An answer can change the queue while More is away.
      const cacheable = useCache && field.view !== 'curation';
      if (cacheable) {
        const cached = stateCache.get(field.url);
        if (cached && now - cached.at < STATE_CACHE_TTL_MS) {
          paintSlot(slot, cached.state);
          continue;
        }
      }
      latestRead.set(slot, read);
      pending.push({ field, slot, cacheable });
    }
    if (!pending.length) return Promise.resolve();

    let cursor = 0;
    const workerCount = Math.min(STATE_CONCURRENCY, pending.length);
    const workers = Array.from({ length: workerCount }, async () => {
      while (cursor < pending.length) {
        if (!here(ctx, root)) return;
        const { field, slot, cacheable } = pending[cursor++];
        if (latestRead.get(slot) !== read) continue;
        const controller = new AbortController();
        if (ctx.signal.aborted) controller.abort();
        else ctx.on(ctx.signal, 'abort', () => controller.abort());
        const timer = ctx.setTimeout(() => controller.abort(), timeout);
        try {
          const body = await window.apiJson(field.url, { noAuthRedirect: true, signal: controller.signal });
          if (!here(ctx, root)) return;
          if (latestRead.get(slot) !== read) continue;
          const state = stateFor(field.view, body);
          if (state) {
            if (cacheable) stateCache.set(field.url, { at: Date.now(), state });
            paintSlot(slot, state);
          } else {
            slot.hidden = true;
          }
        } catch (error) {
          // One that took too long is stopped here: it says nothing either.
          const missed = controller.signal.aborted || window.readOutcome(error) === 'transient';
          if (here(ctx, root) && latestRead.get(slot) === read && (!missed || field.view === 'curation')) slot.hidden = true;
        } finally {
          ctx.clearTimeout(timer);
        }
      }
    });
    return Promise.all(workers);
  }

  function shellFromPage() {
    return new Promise((resolve) => {
      if (typeof window.whenShellReady !== 'function') resolve(null);
      else window.whenShellReady(resolve);
    });
  }

  async function drawMore(ctx, root, timeout, useCache) {
    const shell = await shellFromPage();
    if (!shell || ctx.disposed) return;

    if (pinWrites.size) {
      const looked = Array.from(pinWrites, async (write) => {
        if (await write || ctx.disposed) return;
        const since = pinMoves;
        const fresh = await window.apiJson('/api/shell', { scope: 'shell', noAuthRedirect: true, signal: ctx.signal });
        if (ctx.disposed || !Array.isArray(fresh?.pinned)) return;
        pinWrites.delete(write);
        drawPins(shell, fresh.pinned, since);
      });
      // The shell already in hand still paints. A pin nobody could look up is
      // left for the next page.
      const corrected = Promise.all(looked.map((look) => look.catch(() => {})));
      let timer;
      await Promise.race([corrected, new Promise((resolve) => { timer = ctx.setTimeout(resolve, PIN_WAIT_MS); })]);
      ctx.clearTimeout(timer);
    }
    if (ctx.disposed) return;

    paint(root, shell, PIN_ICON);
    drawFirst(root, shell);
    ctx.on(window, 'sol-dock-fit', () => { if (here(ctx, root)) redrawFirst(root, shell, ctx); });
    rememberApps(root, shell);
    const input = root.querySelector('#more-filter');
    if (input) {
      input.value = ctx.place?.filter || '';
      applyFilter(root);
      ctx.on(input, 'input', () => applyFilter(root));
    }
    // Pressed in the bar once more, as the way to what isn't in it: from the top again.
    ctx.on(window, 'sol-more-again', () => {
      if (!here(ctx, root)) return;
      if (input) input.value = '';
      applyFilter(root);
      window.scrollTo(0, 0);
      root.querySelector('[data-arrival-focus="first"]')?.focus({ preventScroll: true });
    });
    installPins(root, shell, ctx);
    ctx.ready('content');
    ctx.onReturn(() => loadStates(root, ctx, timeout, false));
    await loadStates(root, ctx, timeout, useCache);
  }

  function mountMore(ctx) {
    // A test may set a shorter bound before mount. Production stays at 4s.
    const hasTestTimeout = Number.isFinite(window.__moreStateTimeout);
    const timeout = hasTestTimeout ? window.__moreStateTimeout : 4000;
    const useCache = !hasTestTimeout;
    delete window.__moreStateTimeout;

    const root = document.getElementById('more-root');
    ctx.on(document, 'keydown', (event) => {
      if (!here(ctx, root)) return;
      const input = root.querySelector('#more-filter');
      if (!input || event.key !== 'Escape' || document.activeElement !== input) return;
      if (!input.value) return;
      input.value = '';
      applyFilter(root);
    });
    if (!root) throw new Error('more has no root');
    ctx.keep({ save: () => ({ state: { filter: root.querySelector('#more-filter')?.value || '' } }) });

    // The swap waits for mount to return, and the click paints that frame.
    // The cards are drawn on the next task, after that paint.
    let frame = 0;
    const painted = new Promise((resolve, reject) => {
      const start = () => {
        if (ctx.disposed) { resolve(); return; }
        Promise.resolve(drawMore(ctx, root, timeout, useCache)).then(resolve, reject);
      };
      if (typeof window.requestAnimationFrame !== 'function') {
        ctx.setTimeout(start, 0);
        return;
      }
      frame = window.requestAnimationFrame(() => {
        if (ctx.disposed) { resolve(); return; }
        ctx.setTimeout(start, 0);
      });
      ctx.on(ctx.signal, 'abort', () => {
        if (typeof window.cancelAnimationFrame === 'function') window.cancelAnimationFrame(frame);
        resolve();
      });
    });
    window.__morePainted = painted;
    painted.catch((error) => {
      if (!ctx.disposed) window.logError?.(error, { context: 'more' });
    });
  }

  // It draws from the shell already on the page. What each card adds can come later.
  window.SolViews.register('more', { needs: async () => {}, mount: mountMore });
})();
