// SPDX-License-Identifier: AGPL-3.0-only
// Copyright (c) 2026 sol pbc

// The selected-day token detail is scoped to stats. It never changes the
// page-wide journal day or navigates to the retired token app.
//
// Stats is on the view contract, so this script only defines a factory:
// `StatsTokenCard.mount(ctx, root)` starts the card inside the view's markup
// and returns `{ rollup(byDay) }`. Nothing is kept here between mounts;
// everything a mount adds outside its markup goes through `ctx`, and the
// view's store ends its reads when the view goes.
(function (global) {
  'use strict';

  const OWN_PATH = '/app/stats/';

  function mount(ctx, root, kept = null) {
  const card = root.querySelector('.token-card');
  if (!card) return { rollup() {}, sorted() {} };

  const rollup = root.querySelector('#tokenRollup');
  const rollupAxis = root.querySelector('#tokenRollupAxis');
  const detail = root.querySelector('.token-detail');
  const heading = root.querySelector('#tokenDayHeading');
  const summary = root.querySelector('#tokenSummary');
  const status = root.querySelector('#tokenCardStatus');
  const comparison = root.querySelector('#tokenTypeComparison');
  const dateNavHost = root.querySelector('#statsDateNav');
  const providersHeading = root.querySelector('[data-token-heading="providers"]');
  const modelsHeading = root.querySelector('[data-token-heading="models"]');
  const tableBodies = {
    providers: root.querySelector('#tokenProviders'),
    models: root.querySelector('#tokenModels')
  };
  const tableData = { providers: [], models: [] };
  const tableHosts = {
    providers: root.querySelector('[data-token-table-host="providers"]'),
    models: root.querySelector('[data-token-table-host="models"]')
  };
  const tableSummaries = {
    providers: root.querySelector('[data-token-summary="providers"]'),
    models: root.querySelector('[data-token-summary="models"]')
  };
  const tableNotes = {
    providers: root.querySelector('[data-token-note="providers"]'),
    models: root.querySelector('[data-token-note="models"]')
  };
  const sorts = {
    providers: { key: 'tokens', direction: 'descending' },
    models: { key: 'tokens', direction: 'descending' }
  };
  // A metric column sorts biggest-first on its first click; only the two
  // name columns start A-to-Z (G2-B11).
  const NAME_SORT_KEYS = ['provider', 'model'];
  let selected = initialDay();
  let scopedDateNav = null;
  let usageSequence = 0;
  let usageRead = null;
  // The scroll hosts whose edge fades follow the window's width.
  const fadeHosts = new Set();

  function validDay(value) {
    return /^\d{8}$/.test(value || '');
  }

  function today() {
    return window.JournalClock ? window.JournalClock.today() : '';
  }

  function initialDay() {
    const query = new URLSearchParams(ctx.route?.search || '').get('tokens');
    return validDay(query) ? query : today();
  }

  function state(value, message) {
    card.dataset.tokenCardState = value;
    detail.hidden = value === 'loading' || value === 'usage-error';
    status.hidden = !message;
    status.textContent = message || '';
  }

  function number(value) {
    return Number(value || 0).toLocaleString();
  }

  function renderCount(id, value, args = []) {
    const count = Number(value || 0);
    return window.JournalI18n.render(id, [
      ...args, ['count', number(count)], ['quantity', window.JournalI18n.cardinalQuantity(count)]
    ]);
  }

  function requestCount(value) {
    return renderCount('journal.window.stats.tokens.request.count', value);
  }

  function tokenCount(value) {
    return renderCount('journal.window.stats.tokens.token.count', value);
  }

  function dayLabel(day) {
    const label = window.JournalFormat.day(day);
    // Owner-facing copy is lowercase sentence case (X-12); JournalFormat's
    // shared relative labels ("Today", "Yesterday", "Tomorrow") are
    // capitalized for contexts stats doesn't own, so lowercase them here
    // rather than editing the shared helper.
    const relativeDays = [
      window.JournalI18n.render('journal.window.date.today'),
      window.JournalI18n.render('journal.window.date.yesterday'),
      window.JournalI18n.render('journal.window.date.tomorrow')
    ];
    if (relativeDays.includes(label)) return label.toLowerCase();
    if (window.DateNav && typeof window.DateNav.controlLabel === 'function') {
      const control = window.DateNav.controlLabel(day);
      if (control && control.replace(',', '') === label) return control;
    }
    return label;
  }

  // A handful of local models self-report a raw wire id that differs from
  // the id we install and label them under. Both name the same physical
  // model; give the reader a readable name and keep the exact raw id(s)
  // behind a disclosure rather than showing either raw form on the surface
  // (G2-31). Unrecognized ids fall back to the raw id itself — this never
  // invents a name.
  const MODEL_LABELS = {
    'local/qwen3.5-4b': 'journal.window.thinking.window.explanation.qwen.b.local'
  };

  function readableModelLabel(id, render = window.JournalI18n.render, providerValue = '') {
    const key = String(id || '').toLowerCase();
    const prov = String(providerValue || '').toLowerCase();
    if (key === 'qwen/qwen3.5-4b' || (prov === 'spp' && (key === 'qwen3.5-4b' || key === 'local/qwen3.5-4b'))) {
      return 'Qwen 3.5 4B';
    }
    return Object.hasOwn(MODEL_LABELS, key) ? render(MODEL_LABELS[key]) : id;
  }

  // The provider column names the provider and the model column names the
  // model; "Claude" in both said one thing twice. This is the same set the
  // shell's JournalFormat.processingLane uses, and thinking's runs table now
  // agrees -- the two move together. The local lane is not a brand and keeps
  // its lowercase raw value (X-05, G2-43, S-5).
  const PROVIDER_LABELS = {
    anthropic: 'Anthropic',
    chatgpt: 'ChatGPT',
    google: 'Google',
    openai: 'OpenAI',
  };

  // 'unknown' is the internal sentinel for a row that arrived with no provider
  // on it. The owner never sees that word: a cell says what is missing, and a
  // sentence drops the clause it cannot fill (G2-31, F-21).
  const UNKNOWN_PROVIDER = 'unknown';

  function namedProvider(value) {
    return Boolean(value) && value !== UNKNOWN_PROVIDER;
  }

  function providerLabel(value, render = window.JournalI18n.render) {
    if (!namedProvider(value)) return render('journal.window.stats.tokens.provider.unnamed');
    const key = String(value).toLowerCase();
    if (key === 'spp') return render('journal.window.shared.date.format.lane.spp');
    return Object.hasOwn(PROVIDER_LABELS, key) ? PROVIDER_LABELS[key] : value;
  }

  function cell(value) {
    const node = document.createElement('td');
    node.textContent = String(value);
    return node;
  }

  // The model column shows a readable name; the exact raw id(s) this row
  // folded together live behind a disclosure, not on the surface (G2-31).
  function modelCell(item) {
    const node = document.createElement('td');
    node.className = 'token-model-cell';
    const ids = Array.isArray(item.models_used) && item.models_used.length
      ? item.models_used
      : [item.model];
    const details = document.createElement('details');
    const summary = document.createElement('summary');
    summary.textContent = readableModelLabel(item.model, window.JournalI18n.render, item.provider);
    details.appendChild(summary);
    const idList = document.createElement('p');
    idList.className = 'token-model-ids';
    idList.textContent = ids.join(', ');
    details.appendChild(idList);
    node.appendChild(details);
    return node;
  }

  // The model and provider columns show a readable label, not the raw id
  // stored on the row. Use the English labels as stable sort keys.
  function sortValue(item, key) {
    if (key === 'model') return readableModelLabel(item.model, window.JournalI18n.renderEnglish, item.provider);
    if (key === 'provider') return providerLabel(item.provider, window.JournalI18n.renderEnglish);
    return item[key];
  }

  function compareRows(left, right, key, direction) {
    const a = sortValue(left, key);
    const b = sortValue(right, key);
    const result = typeof a === 'number' || typeof b === 'number'
      ? Number(a || 0) - Number(b || 0)
      : String(a || '').localeCompare(String(b || ''));
    return direction === 'ascending' ? result : -result;
  }

  function share(value) {
    return window.JournalI18n.render('journal.window.stats.tokens.share', [['percent', String(window.JournalI18n.decimal(Number(value || 0), 1))]]);
  }

  // One provider and one model is the shipped default, and it is the case
  // where the table charges the owner eleven sort buttons and a sideways
  // drag to read two facts. Say the two facts instead; the table comes back
  // the moment there is more than one row to compare (G2-B11). When 100% of
  // the day came from a single lane, avoid repeating the total line already
  // shown right above.
  function renderSingleRowSummary(name, item, omitTotalDetail = false) {
    const host = tableSummaries[name];
    host.replaceChildren();
    const label = document.createElement('span');
    label.className = 'token-table-summary-name';
    const detail = document.createElement('span');
    detail.className = 'token-table-summary-detail';
    // cached_tokens is always a number on the wire (tokens.rs number_value), so
    // there is one rendering rule and no absent case to branch on (F-28).
    if (!omitTotalDetail) {
      const parts = [
        requestCount(item.requests),
        tokenCount(item.tokens),
        renderCount('journal.window.stats.tokens.cached.count', item.cached_tokens),
        share(item.percent),
      ];
      detail.textContent = parts.join(' · ');
    }
    if (name === 'providers') {
      label.textContent = namedProvider(item.provider)
        ? window.JournalI18n.render('journal.window.stats.tokens.provider.single', [['provider', String(providerLabel(item.provider))]])
        : window.JournalI18n.render('journal.window.stats.tokens.provider.single.unnamed');
      if (omitTotalDetail) host.append(label);
      else host.append(label, detail);
      return;
    }
    if (!item.model) {
      label.textContent = window.JournalI18n.render('journal.window.stats.tokens.model.single.unnamed');
    } else {
      const modelDisplay = String(readableModelLabel(item.model, window.JournalI18n.render, item.provider));
      const providerDisplay = namedProvider(item.provider) ? String(providerLabel(item.provider)) : '';
      const alreadyNamesProvider = providerDisplay
        && modelDisplay.toLowerCase().includes(`(${providerDisplay.toLowerCase()})`);
      if (providerDisplay && !alreadyNamesProvider) {
        label.textContent = window.JournalI18n.render('journal.window.stats.tokens.model.single.with.provider', [['model', modelDisplay], ['provider', providerDisplay]]);
      } else {
        label.textContent = window.JournalI18n.render('journal.window.stats.tokens.model.single', [['model', modelDisplay]]);
      }
    }
    if (omitTotalDetail) host.append(label);
    else host.append(label, detail);
    // The exact wire ids stay behind a disclosure, exactly as the model
    // column's own cell keeps them (G2-31).
    const ids = Array.isArray(item.models_used) && item.models_used.length
      ? item.models_used
      : [item.model];
    const details = document.createElement('details');
    const summaryLine = document.createElement('summary');
    summaryLine.textContent = window.JournalI18n.render('journal.window.stats.tokens.exact.ids');
    const idList = document.createElement('p');
    idList.className = 'token-model-ids';
    idList.textContent = ids.join(', ');
    details.append(summaryLine, idList);
    host.append(details);
  }

  function renderTable(name, options = {}) {
    const body = tableBodies[name];
    const { key, direction } = sorts[name];
    const rows = tableData[name];
    const host = tableHosts[name];
    const summaryHost = tableSummaries[name];
    const note = tableNotes[name];
    const sectionHeading = name === 'providers' ? providersHeading : modelsHeading;
    if (options.hideSection) {
      if (sectionHeading) sectionHeading.hidden = true;
      if (host) host.hidden = true;
      if (summaryHost) { summaryHost.hidden = true; summaryHost.replaceChildren(); }
      if (note) note.hidden = true;
      body.replaceChildren();
      return;
    }
    if (sectionHeading) sectionHeading.hidden = false;
    if (host && summaryHost && note) {
      host.hidden = rows.length < 2;
      summaryHost.hidden = rows.length !== 1;
      note.hidden = rows.length !== 0;
      if (rows.length === 0) {
        note.textContent = name === 'providers'
          ? window.JournalI18n.render('journal.window.stats.tokens.providers.empty')
          : window.JournalI18n.render('journal.window.stats.tokens.models.empty');
      }
      if (rows.length === 1) {
        renderSingleRowSummary(name, rows[0], Boolean(options.omitTotalDetail));
      }
      if (rows.length < 2) {
        body.replaceChildren();
        return;
      }
    }
    body.replaceChildren();
    [...tableData[name]].sort((left, right) => compareRows(left, right, key, direction)).forEach(item => {
      const row = document.createElement('tr');
      if (name === 'providers') {
        const values = [providerLabel(item.provider), item.requests, number(item.tokens), number(item.cached_tokens), `${window.JournalI18n.decimal(Number(item.percent || 0), 1)}%`];
        row.append(...values.map(cell));
      } else {
        const values = [item.requests, number(item.tokens), number(item.cached_tokens), `${window.JournalI18n.decimal(Number(item.percent || 0), 1)}%`];
        row.append(modelCell(item), cell(providerLabel(item.provider)), ...values.map(cell));
      }
      body.append(row);
    });
    bindScrollFade(scrollHostFor(name));
  }

  function renderComparison(byType) {
    comparison.replaceChildren();
    const legacy = byType.cogitate || {};
    const hasLegacy = Number(legacy.requests || 0) > 0 || Number(legacy.tokens || 0) > 0;
    comparison.hidden = !hasLegacy;
    if (!hasLegacy) return;
    ['generate', 'cogitate'].forEach(kind => {
      const data = byType[kind] || {};
      const section = document.createElement('section');
      section.className = 'token-comparison-card';
      const title = document.createElement('h4');
      title.textContent = kind === 'generate'
        ? window.JournalI18n.render('journal.window.stats.tokens.kind.generate')
        : window.JournalI18n.render('journal.window.stats.tokens.kind.cogitate');
      const detail = document.createElement('p');
      detail.textContent = [requestCount(data.requests), tokenCount(data.tokens)].join(' · ');
      section.append(title, detail);
      comparison.append(section);
    });
  }

  function renderUsage(data) {
    heading.textContent = dayLabel(data.day);
    tableData.providers = data.by_provider || [];
    tableData.models = data.by_model || [];
    const singleLane = tableData.providers.length === 1 && tableData.models.length === 1;
    const hideProviders = singleLane && Boolean(tableData.models[0]?.model);
    const summaryParts = [requestCount(data.total.requests), tokenCount(data.total.tokens)];
    const singleCached = singleLane ? Number(tableData.models[0]?.cached_tokens || 0) : 0;
    if (singleCached > 0) {
      summaryParts.push(renderCount('journal.window.stats.tokens.cached.count', singleCached));
    }
    summary.textContent = summaryParts.join(' · ');
    renderTable('providers', { hideSection: hideProviders, omitTotalDetail: tableData.providers.length === 1 });
    renderTable('models', { omitTotalDetail: singleLane });
    renderComparison(data.by_type || {});
    if (Number(data.total.requests || 0) === 0) {
      state('empty', window.JournalI18n.render('journal.window.stats.tokens.empty'));
    } else {
      state('ready', '');
    }
  }

  function select(day, options = {}) {
    if (!validDay(day)) return Promise.resolve();
    const sequence = ++usageSequence;
    // A newer day's read replaces this one: the older read is stopped, and
    // its answer, if it comes, is never drawn.
    usageRead?.abort();
    const read = typeof AbortController === 'function' ? new AbortController() : null;
    usageRead = read;
    selected = day;
    state('loading', window.JournalI18n.render('journal.window.stats.visible.text.loading.token.activity'));
    root.querySelectorAll('[data-tokens-day]').forEach(button => {
      button.setAttribute('aria-pressed', String(button.dataset.tokensDay === day));
    });
    if (options.syncNav !== false) scopedDateNav?.setDay(day);
    // The card's own entry, on stats' own path, through the router so the
    // entry keeps its id and its scroll.
    if (options.push) ctx.history.push(`${OWN_PATH}?tokens=${day}#tokens`);
    return ctx.fetch(`/app/stats/api/usage?day=${day}`, read ? { signal: read.signal } : undefined)
      .then(response => {
        if (!response.ok) throw new Error('usage');
        return response.json();
      })
      .then(data => {
        if (sequence !== usageSequence) return;
        renderUsage(data);
        if (options.focus) heading.focus();
      })
      .catch(() => {
        if (sequence === usageSequence) {
          state('usage-error', window.JournalI18n.render('journal.window.stats.tokens.day.error'));
        }
      });
  }

  function rollupTotal(models) {
    return Object.values(models || {}).reduce((total, counts) => {
      return total + Number(counts.total_tokens || 0);
    }, 0);
  }

  function renderRollup(byDay) {
    rollup.replaceChildren();
    const days = Object.keys(byDay || {}).sort().slice(-30);
    const totals = Object.fromEntries(days.map(day => [day, rollupTotal(byDay[day])]));
    const peak = Math.max(0, ...days.map(day => totals[day]));
    const max = Math.max(1, peak);
    days.forEach(day => {
      const button = document.createElement('button');
      button.type = 'button';
      button.className = 'token-rollup__bar';
      button.dataset.tokensDay = day;
      button.dataset.placePart = `day:${day}`;
      button.setAttribute('aria-label', renderCount('journal.window.stats.tokens.rollup.count', totals[day], [['day', String(dayLabel(day))]]));
      button.setAttribute('aria-pressed', String(day === selected));
      // The bar element itself stays full-height (a 44px+ hit target); only
      // the visible fill (--bar-fill, consumed by the CSS gradient) tracks
      // the day's share of the 30-day max (G2-10).
      button.style.setProperty('--bar-fill', `${Math.max(2, totals[day] / max * 100)}%`);
      button.addEventListener('click', () => select(day, { push: true, focus: true }));
      rollup.append(button);
    });
    // Days sort oldest-first; when the 30 bars don't fit the card, start
    // scrolled to the newest (rightmost) day rather than the oldest one, so
    // the visible window is the one most likely to matter (G2-34). A no-op
    // when everything already fits.
    rollup.scrollLeft = rollup.scrollWidth;
    bindScrollFade(rollup);
    if (rollupAxis) {
      rollupAxis.replaceChildren();
      if (days.length > 0) {
        const startEl = document.createElement('span');
        startEl.className = 'token-rollup-axis-start';
        const peakEl = document.createElement('span');
        peakEl.className = 'token-rollup-axis-peak';
        peakEl.textContent = window.JournalI18n.render('journal.window.stats.tokens.rollup.peak', [
          ['count', number(peak)],
          ['quantity', window.JournalI18n.cardinalQuantity(peak)],
        ]);
        const endEl = document.createElement('span');
        endEl.className = 'token-rollup-axis-end';
        rollupAxis.append(startEl, peakEl, endEl);
        rollupAxis.hidden = false;
        nameBarsInView();
      } else {
        rollupAxis.hidden = true;
      }
    }
  }

  // The dates under the bars stay put while the bars scroll, so they name the
  // first and last bar in view: one with at least half of it showing.
  function nameBarsInView() {
    const bars = Array.from(rollup.children);
    const start = rollupAxis && rollupAxis.querySelector('.token-rollup-axis-start');
    const end = rollupAxis && rollupAxis.querySelector('.token-rollup-axis-end');
    if (!bars.length || !start || !end) return;
    const frame = rollup.getBoundingClientRect();
    const shown = bars.filter(bar => {
      const box = bar.getBoundingClientRect();
      const middle = box.left + box.width / 2 - frame.left;
      return middle >= 0 && middle <= frame.width;
    });
    [[start, shown[0] || bars[0]], [end, shown[shown.length - 1] || bars[bars.length - 1]]].forEach(([label, bar]) => {
      const text = dayLabel(bar.dataset.tokensDay);
      if (label.textContent !== text) label.textContent = text;
    });
  }

  // Edge fades for a horizontally scrollable element with more content
  // off-screen (G2-34). Both edges are tracked: the rollup opens scrolled
  // to the newest day, so the content it hides is off to the left, and a
  // right-edge-only fade would show nothing in exactly that case. The CSS
  // rules live in workspace.html; this only tracks scroll position.
  function updateScrollFade(el) {
    const overflowing = el.scrollWidth > el.clientWidth + 1;
    const atEnd = el.scrollLeft + el.clientWidth >= el.scrollWidth - 1;
    el.classList.toggle('has-scroll-fade', overflowing && !atEnd);
    el.classList.toggle('has-scroll-fade-start', overflowing && el.scrollLeft > 1);
  }

  function bindScrollFade(el) {
    if (!el) return;
    if (!el.dataset.scrollFadeBound) {
      el.dataset.scrollFadeBound = 'true';
      el.addEventListener('scroll', () => updateScrollFade(el), {passive: true});
      fadeHosts.add(el);
    }
    updateScrollFade(el);
  }

  function scrollHostFor(name) {
    const body = tableBodies[name];
    return body && body.closest('.token-table-scroll');
  }

  function showSort(name) {
    root.querySelectorAll(`[data-token-table="${name}"]`).forEach(other => {
      other.closest('th').setAttribute('aria-sort', other.dataset.tokenKey === sorts[name].key ? sorts[name].direction : 'none');
    });
  }

  root.querySelectorAll('.token-sort').forEach(button => {
    button.dataset.placePart = `sort:${button.dataset.tokenTable}:${button.dataset.tokenKey}`;
    button.addEventListener('click', () => {
      const name = button.dataset.tokenTable;
      const key = button.dataset.tokenKey;
      const prior = sorts[name];
      const first = NAME_SORT_KEYS.includes(key) ? 'ascending' : 'descending';
      const flipped = first === 'ascending' ? 'descending' : 'ascending';
      chosen[name] = sorts[name] = {
        key,
        direction: prior.key === key && prior.direction === first ? flipped : first
      };
      showSort(name);
      renderTable(name);
    });
  });

  // The tables the owner sorted, in the order they left them in.
  const chosen = { ...kept };
  Object.keys(chosen).forEach(name => {
    sorts[name] = chosen[name];
    showSort(name);
  });

  rollup.addEventListener('scroll', nameBarsInView, { passive: true });

  // One resize listener for every bound host, taken back with the view.
  ctx.on(window, 'resize', () => {
    fadeHosts.forEach(updateScrollFade);
    nameBarsInView();
  });

  scopedDateNav = window.DateNav && window.DateNav.mountScoped({
    host: dateNavHost,
    apiBase: '/app/stats/',
    initialDay: selected,
    onSelect: day => select(day, { push: true, focus: true, syncNav: false })
  });
  // The scoped day control is one per page: it goes with the view, and with
  // a mount that throws part-way.
  if (scopedDateNav) ctx.onDispose(() => scopedDateNav.unmount());

  // The rollup comes from the stats read, after #mainContent is shown. This
  // card's own data (api/usage, below) can resolve and render before that;
  // bindScrollFade would then measure a hidden, zero-size ancestor and never
  // recheck, since nothing else fires a scroll or resize event afterward:
  // exactly the direct-390-load case where the fade never appears (G2-44).
  // The rollup's draw gives the two tables that "now visible" recheck too.
  function rollupFromStats(byDay) {
    renderRollup(byDay);
    ['providers', 'models'].forEach(name => bindScrollFade(scrollHostFor(name)));
  }

  // The scoped previous/next control and selected-day detail need only this
  // day. The dashboard already supplies the historical token bars.
  select(selected);

  // A back or forward between the card's own entries. A back that leaves
  // stats is the router's, and the card draws nothing for it.
  ctx.on(window, 'popstate', () => {
    if (window.location.pathname !== OWN_PATH) return;
    const day = new URLSearchParams(window.location.search).get('tokens');
    select(validDay(day) ? day : today(), { focus: true });
  });

  return { rollup: rollupFromStats, sorted: () => chosen };
  }

  global.StatsTokenCard = { mount };
}(window));
