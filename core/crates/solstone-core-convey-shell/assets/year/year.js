// SPDX-License-Identifier: AGPL-3.0-only
// Copyright (c) 2026 sol pbc

// One calendar year, two ways: each day, and the places and names that run
// through it. Everything drawn is a count of stored records or a date. Counting
// stored records or days and sorting by the count is fine: rows keep the order
// the read gives them, most days first, and those on one day fold away under
// that count. What the view never does is judge what a memory is worth or pick
// the ones that matter.

(function (global) {
  'use strict';

  const COPY = {
    title: global.JournalI18n.render('journal.window.year.copy.title.year'),
    days: global.JournalI18n.render('journal.window.year.copy.days.days'),
    threads: global.JournalI18n.render('journal.window.year.copy.threads.threads'),
    switchLabel: global.JournalI18n.render('journal.window.year.copy.switch.label.how.to.see.this.year'),
    stepLabel: global.JournalI18n.render('journal.window.year.copy.step.label.other.years'),
    daysLede: {
      experiences: global.JournalI18n.render('journal.window.year.copy.days.lede.experiences'),
      activities: global.JournalI18n.render('journal.window.year.copy.days.lede.activities'),
      location: global.JournalI18n.render('journal.window.year.copy.days.lede.location'),
    },
    layerLabel: global.JournalI18n.render('journal.window.year.copy.layer.label.what.to.count'),
    threadsLede: global.JournalI18n.render('journal.window.year.copy.threads.lede.each.row.is.a.place.or'),
    find: global.JournalI18n.render('journal.window.year.copy.find.find.a.place.or.a.name'),
    places: global.JournalI18n.render('journal.window.year.copy.places.places'),
    otherNames: global.JournalI18n.render('journal.window.year.copy.other.names.other.names'),
    namesUnavailable: global.JournalI18n.render('journal.window.year.copy.names.unavailable.names.aren.t.listed.your.journal'),
    placesUnavailable: global.JournalI18n.render('journal.window.year.copy.places.unavailable.places.aren.t.listed.the.place'),
    peekHint: global.JournalI18n.render('journal.window.year.copy.peek.hint.choose.a.row.or.a.week'),
    seenOnce: global.JournalI18n.render('journal.window.year.thread.group.seen.once'),
    cameUpOnce: global.JournalI18n.render('journal.window.year.thread.group.came.up.once'),
    weekBefore: global.JournalI18n.render('journal.window.year.copy.week.before.the.earlier.week.with.days.on'),
    weekAfter: global.JournalI18n.render('journal.window.year.copy.week.after.the.later.week.with.days.on'),
    empty: global.JournalI18n.render('journal.window.year.copy.empty.nothing.here.yet'),
    emptyDetail: global.JournalI18n.render('journal.window.year.copy.empty.detail.once.your.journal.has.activities.places'),
    emptyAction: global.JournalI18n.render('journal.window.year.copy.empty.action.see.your.sources'),
    error: global.JournalI18n.render('journal.window.year.copy.error.this.didn.t.load'),
    retry: global.JournalI18n.render('journal.window.year.copy.retry.try.again'),
  };

  const PATH = '/app/year/';
  const READ = '/app/year/api/view';
  const SOURCES = '/app/sources/';
  const THREAD_PAGE_SIZE = 50;
  // Names a kind needs for a heading of its own.
  const OWN_HEADING = 5;

  function formatCount(value) {
    try {
      return new Intl.NumberFormat(global.JournalI18n?.formatLocale || undefined).format(value);
    } catch (_) {
      return String(value);
    }
  }

  // What a day cell can count. Each is a count its own app already shows,
  // with that app's nouns; a day opens on that app's page for it.
  const DEFAULT_LAYER = 'activities';
  const LAYERS = [
    { key: 'experiences', label: global.JournalI18n.render('journal.window.year.source.or.date.unit.label.experiences'), path: '/app/experiences', unit: { countMessage: 'journal.window.view.experiences.date.count', one: global.JournalI18n.render('journal.window.year.source.or.date.unit.label.experience'), other: global.JournalI18n.render('journal.window.year.source.or.date.unit.label.experiences'), none: global.JournalI18n.render('journal.window.year.source.or.date.unit.label.no.experiences') } },
    { key: 'activities', label: global.JournalI18n.render('journal.window.year.source.or.date.unit.label.activities'), path: '/app/activities', unit: { countMessage: 'journal.window.view.activities.date.count', one: global.JournalI18n.render('journal.window.year.source.or.date.unit.label.activity'), other: global.JournalI18n.render('journal.window.year.source.or.date.unit.label.activities'), none: global.JournalI18n.render('journal.window.year.source.or.date.unit.label.no.activities') } },
    { key: 'location', label: global.JournalI18n.render('journal.window.year.source.or.date.unit.label.location'), path: '/app/map', unit: { countMessage: 'journal.window.view.map.date.count', one: global.JournalI18n.render('journal.window.year.source.or.date.unit.label.record'), other: global.JournalI18n.render('journal.window.year.source.or.date.unit.label.records'), none: global.JournalI18n.render('journal.window.year.source.or.date.unit.label.no.location') } },
  ];

  const TYPE_LABELS = {
    person: global.JournalI18n.render('journal.window.year.type.labels.person.people'),
    company: global.JournalI18n.render('journal.window.year.type.labels.organization.organizations'),
    project: global.JournalI18n.render('journal.window.year.type.labels.project.projects'),
    tool: global.JournalI18n.render('journal.window.year.type.labels.tool.tools'),
    place: global.JournalI18n.render('journal.window.year.type.labels.place.named.places'),
  };

  const MONTHS = [global.JournalI18n.render('journal.window.year.months.label.jan'), global.JournalI18n.render('journal.window.year.months.label.feb'), global.JournalI18n.render('journal.window.year.months.label.mar'), global.JournalI18n.render('journal.window.year.months.label.apr'), global.JournalI18n.render('journal.window.year.months.label.may'), global.JournalI18n.render('journal.window.year.months.label.jun'), global.JournalI18n.render('journal.window.year.months.label.jul'), global.JournalI18n.render('journal.window.year.months.label.aug'), global.JournalI18n.render('journal.window.year.months.label.sep'), global.JournalI18n.render('journal.window.year.months.label.oct'), global.JournalI18n.render('journal.window.year.months.label.nov'), global.JournalI18n.render('journal.window.year.months.label.dec')];
  const WEEKDAYS = [
    global.JournalI18n.render('journal.window.date.weekdays.short.sun'),
    global.JournalI18n.render('journal.window.date.weekdays.short.mon'),
    global.JournalI18n.render('journal.window.date.weekdays.short.tue'),
    global.JournalI18n.render('journal.window.date.weekdays.short.wed'),
    global.JournalI18n.render('journal.window.date.weekdays.short.thu'),
    global.JournalI18n.render('journal.window.date.weekdays.short.fri'),
    global.JournalI18n.render('journal.window.date.weekdays.short.sat')
  ];

  function isYear(value) {
    return typeof value === 'string' && /^\d{4}$/.test(value);
  }

  // Day keys are plain calendar dates: UTC arithmetic keeps them free of the
  // browser's zone and of daylight saving.
  function utc(day) {
    return Date.UTC(Number(day.slice(0, 4)), Number(day.slice(4, 6)) - 1, Number(day.slice(6, 8)));
  }

  function dayKey(ms) {
    const date = new Date(ms);
    return String(date.getUTCFullYear()).padStart(4, '0') +
      String(date.getUTCMonth() + 1).padStart(2, '0') +
      String(date.getUTCDate()).padStart(2, '0');
  }

  function weekday(day) {
    return new Date(utc(day)).getUTCDay();
  }

  function weekOffset(day) {
    return global.DateNav.weekOffset(weekday(day));
  }

  // Column 0 holds January 1, even when the week started in December.
  function weekIndex(day) {
    const first = `${day.slice(0, 4)}0101`;
    const offset = Math.round((utc(day) - utc(first)) / 86400000);
    return Math.floor((offset + weekOffset(first)) / 7);
  }

  function weekCount(year) {
    return weekIndex(`${year}1231`) + 1;
  }

  // The first and last day of a week column that fall inside the year.
  function weekSpan(year, week) {
    const first = `${year}0101`;
    const start = utc(first) + (week * 7 - weekOffset(first)) * 86400000;
    const from = Math.max(start, utc(first));
    const to = Math.min(start + 6 * 86400000, utc(`${year}1231`));
    return { from: dayKey(from), to: dayKey(to) };
  }

  function localDay(day, options) {
    return global.JournalI18n.formatDate(utc(day), { day: 'numeric', timeZone: 'UTC', ...options });
  }

  function shortDate(day) {
    return localDay(day, { month: 'short' }) || `${MONTHS[Number(day.slice(4, 6)) - 1]} ${Number(day.slice(6, 8))}`;
  }

  function weekdayDate(day) {
    return localDay(day, { weekday: 'short' }) || `${WEEKDAYS[weekday(day)]} ${Number(day.slice(6, 8))}`;
  }

  function heat(count) {
    if (count <= 0) return 0;
    return 0.15 + 0.85 * (Math.log1p(count) / Math.log1p(7));
  }

  // The view's state is its address's query. Defaults are left out of it.
  function stateFromSearch(search) {
    const params = new URLSearchParams(search || '');
    const year = params.get('year');
    const layer = params.get('layer');
    return {
      year: isYear(year) ? year : null,
      view: params.get('view') === 'threads' ? 'threads' : 'days',
      layer: LAYERS.some((item) => item.key === layer) ? layer : DEFAULT_LAYER,
    };
  }

  function urlFor(state) {
    const params = new URLSearchParams();
    if (state.year) params.set('year', state.year);
    if (state.view === 'threads') params.set('view', 'threads');
    if (state.layer && state.layer !== DEFAULT_LAYER) params.set('layer', state.layer);
    const query = params.toString();
    return query ? `${PATH}?${query}` : PATH;
  }

  // The days view reads only its counts: the places and names behind the
  // threads view take far longer, so they are read when that view is shown.
  function readUrl(year, view) {
    const params = [];
    if (year) params.push(`year=${year}`);
    if (view !== 'threads') params.push('part=days');
    return params.length ? `${READ}?${params.join('&')}` : READ;
  }

  function thread(kind, id, label, days, year) {
    const weeks = {};
    days.forEach((day) => {
      const week = weekIndex(day);
      (weeks[week] = weeks[week] || []).push(day);
    });
    const held = Object.keys(weeks).map(Number).sort((a, b) => a - b);
    return { kind, id, label, days, weeks, held, year };
  }

  // Places, then one section per kind of name in alphabetical order, then the
  // names of every other kind. The rows keep the order the read gave them.
  function sections(payload) {
    const year = payload.year;
    const out = [];
    const places = (payload.places || []).map((place) => thread('place', `place:${place.id}`, place.label, place.days, year));
    if (places.length) out.push({ key: 'places', title: COPY.places, rows: places });
    const byType = {};
    (payload.names || []).forEach((name) => {
      const type = String(name.type || '').toLowerCase();
      // An older entry stored as "Organization" is with the companies, which show as organizations.
      const key = type === 'organization' ? 'company' : type;
      (byType[key] = byType[key] || []).push(thread('name', `name:${key}:${name.name}`, name.name, name.days, year));
    });
    // A kind this view has no word for needs a few names to be worth a heading.
    const other = [];
    Object.keys(byType).forEach((key) => {
      if (TYPE_LABELS[key] || (key && byType[key].length >= OWN_HEADING)) return;
      other.push(...byType[key]);
      delete byType[key];
    });
    const named = Object.keys(byType).map((key) => ({
      key: `names:${key}`,
      title: TYPE_LABELS[key] || key,
      rows: byType[key],
    }));
    // Kinds of name go by their heading, alphabetically.
    named.sort((a, b) => (a.title < b.title ? -1 : a.title > b.title ? 1 : 0));
    if (other.length) {
      other.sort((a, b) => b.days.length - a.days.length);
      named.push({ key: 'names:', title: COPY.otherNames, rows: other });
    }
    return out.concat(named);
  }

  function gridData(payload, layer) {
    const year = payload.year;
    const end = `${year}1231`;
    return {
      coverage: { start: `${year}0101`, end: payload.today && payload.today < end && payload.today.slice(0, 4) === year ? payload.today : end },
      days: (payload.layers && payload.layers[layer]) || {},
    };
  }

  function el(doc, tag, className, text) {
    const node = doc.createElement(tag);
    if (className) node.className = className;
    if (text != null) node.textContent = text;
    return node;
  }

  function setHidden(node, hidden) {
    if (hidden) node.setAttribute('hidden', '');
    else node.removeAttribute('hidden');
  }

  // `key` names the control across redraws, so focus can return to it.
  function link(doc, className, text, href, onGo, key) {
    const node = el(doc, 'a', className, text);
    node.setAttribute('href', href);
    node.setAttribute('data-year-focus', key);
    node.addEventListener('click', (event) => {
      if (event && (event.metaKey || event.ctrlKey || event.shiftKey || event.altKey || event.button > 0)) return;
      if (event && typeof event.preventDefault === 'function') event.preventDefault();
      onGo(href);
    });
    return node;
  }

  function drawFailure(doc, root, opts, read) {
    // The shared error state carries the reason and the report affordance.
    const shared = global.SurfaceState;
    if (shared && typeof shared.error === 'function') {
      const holder = el(doc, 'div', 'year-state year-error');
      const status = read && read.status;
      holder.innerHTML = shared.error({
        retry: true,
        detail: {
          status: status || '',
          statusText: status ? 'error' : '',
          url: READ,
          rawDetail: (read && read.error) || '',
          timestamp: new Date().toISOString(),
        },
      });
      const again = holder.querySelector('.surface-state-retry');
      if (again) again.addEventListener('click', () => opts.reload());
      root.appendChild(holder);
      return;
    }
    const box = el(doc, 'div', 'year-state year-error');
    box.setAttribute('role', 'alert');
    box.appendChild(el(doc, 'p', null, COPY.error));
    const retry = el(doc, 'button', 'year-retry', COPY.retry);
    retry.setAttribute('type', 'button');
    retry.addEventListener('click', () => opts.reload());
    box.appendChild(retry);
    root.appendChild(box);
  }

  function drawHead(doc, root, payload, state, opts) {
    const head = el(doc, 'header', 'year-head');
    const title = el(doc, 'h1', 'page-title year-title', payload.year);
    head.appendChild(title);

    const years = payload.years || [];
    const at = years.indexOf(payload.year);
    const before = at > 0 ? years[at - 1] : years.filter((year) => year < payload.year).pop();
    const after = at >= 0 ? years[at + 1] : years.find((year) => year > payload.year);
    if (before || after) {
      const step = el(doc, 'nav', 'year-step');
      step.setAttribute('aria-label', COPY.stepLabel);
      if (before) step.appendChild(link(doc, 'year-step-link', `‹ ${before}`, urlFor({ year: before, view: state.view, layer: state.layer }), opts.go, 'step:before'));
      if (after) step.appendChild(link(doc, 'year-step-link', `${after} ›`, urlFor({ year: after, view: state.view, layer: state.layer }), opts.go, 'step:after'));
      head.appendChild(step);
    }

    const tabs = el(doc, 'nav', 'year-switch');
    tabs.setAttribute('aria-label', COPY.switchLabel);
    [['days', COPY.days], ['threads', COPY.threads]].forEach(([view, label]) => {
      const tab = link(doc, 'year-switch-item', label, urlFor({ year: state.year, view, layer: state.layer }), opts.go, `view:${view}`);
      tab.setAttribute('data-view', view);
      if (state.view === view) tab.setAttribute('aria-current', 'page');
      tabs.appendChild(tab);
    });
    head.appendChild(tabs);
    root.appendChild(head);
  }

  function drawDays(doc, root, payload, state, opts) {
    const section = el(doc, 'section', 'year-days');
    const layer = LAYERS.find((item) => item.key === state.layer) || LAYERS.find((item) => item.key === DEFAULT_LAYER) || LAYERS[0];
    section.appendChild(el(doc, 'p', 'year-lede', COPY.daysLede[layer.key]));

    const chips = el(doc, 'div', 'year-chips');
    chips.setAttribute('role', 'group');
    chips.setAttribute('aria-label', COPY.layerLabel);
    LAYERS.forEach((item) => {
      const chip = link(doc, 'year-chip', item.label, urlFor({ year: state.year, view: 'days', layer: item.key }), opts.go, `layer:${item.key}`);
      chip.setAttribute('data-layer', item.key);
      if (state.layer === item.key) chip.setAttribute('aria-current', 'true');
      chips.appendChild(chip);
    });
    section.appendChild(chips);

    const data = gridData(payload, layer.key);
    if (Object.keys(data.days).length === 0) {
      section.appendChild(el(doc, 'p', 'year-none', global.JournalI18n.render('journal.window.year.days.empty', [['year', String(payload.year)]])));
    } else {
      // One host for the life of the view: mounting on it again ends the
      // grid that was there, listeners and all.
      const host = opts.gridHost || el(doc, 'div', 'year-grid');
      const legend = el(doc, 'div', 'year-legend');
      section.appendChild(host);
      section.appendChild(legend);
      // The grid needs its host in the page to size and scroll itself.
      root.appendChild(section);
      if (opts.dayGrid) {
        opts.dayGrid.mount(host, { data, mode: 'navigate', appPath: layer.path, unit: layer.unit, today: payload.today, scale: 'rank', viewed: opts.left?.viewed });
        opts.dayGrid.legend(legend, { unit: layer.unit, data });
        opts.save = () => ({ viewed: opts.dayGrid.viewed(host) });
      }
      return;
    }
    root.appendChild(section);
  }

  function cellLabel(row, week) {
    const span = weekSpan(row.year, week);
    return global.JournalI18n.render('journal.window.year.thread.cell.week.days', [['thread_name', row.label], ['week_start', shortDate(span.from)], ['days_quantity', global.JournalI18n.cardinalQuantity(row.weeks[week].length)], ['days_count', String(row.weeks[week].length)]]);
  }

  function drawPeek(doc, peek, row, week, select) {
    peek.textContent = '';
    if (week == null) {
      peek.appendChild(el(doc, 'h3', 'year-peek-title', row.label));
      peek.appendChild(el(doc, 'p', 'year-peek-meta', global.JournalI18n.render('journal.window.year.thread.days.in.year', [['days_quantity', global.JournalI18n.cardinalQuantity(row.days.length)], ['days_count', String(row.days.length)], ['year', String(row.year)], ['first_day', shortDate(row.days[0])], ['last_day', shortDate(row.days[row.days.length - 1])], ['weeks_quantity', global.JournalI18n.cardinalQuantity(row.held.length)], ['weeks_count', String(row.held.length)]])));
      const start = el(doc, 'button', 'year-peek-start', global.JournalI18n.render('journal.window.year.thread.jump.to.first.day', [['first_day', shortDate(row.days[0])]]));
      start.setAttribute('type', 'button');
      start.addEventListener('click', () => select(row, row.held[0], 1));
      peek.appendChild(start);
      return;
    }
    const at = row.held.indexOf(week);
    const step = el(doc, 'span', 'year-peek-step');
    [[-1, '‹', COPY.weekBefore], [1, '›', COPY.weekAfter]].forEach(([delta, glyph, label]) => {
      const button = el(doc, 'button', 'year-peek-step-button', glyph);
      button.setAttribute('type', 'button');
      button.setAttribute('aria-label', label);
      const target = row.held[at + delta];
      button.setAttribute('data-step', String(delta));
      button.setAttribute('data-place-part', `step ${delta}`);
      if (target == null) button.setAttribute('disabled', '');
      else button.addEventListener('click', () => select(row, target, delta));
      step.appendChild(button);
    });
    peek.appendChild(step);
    const span = weekSpan(row.year, week);
    peek.appendChild(el(doc, 'p', 'year-peek-when', global.JournalI18n.render('journal.window.year.thread.week.range', [['start_day', shortDate(span.from)], ['end_day', shortDate(span.to)]])));
    peek.appendChild(el(doc, 'h3', 'year-peek-title', row.label));
    const days = row.weeks[week];
    const line = el(doc, 'p', 'year-peek-meta');
    const links = doc.createDocumentFragment();
    const base = row.kind === 'place' ? '/app/map' : '/app/activities';
    days.forEach((day, index) => {
      if (index) links.appendChild(el(doc, 'span', null, ', '));
      const open = el(doc, 'a', 'year-peek-day', weekdayDate(day));
      open.setAttribute('href', `${base}/${day}`);
      open.setAttribute('data-day', day);
      open.setAttribute('data-place-part', `day ${day}`);
      links.appendChild(open);
    });
    line.append(...global.JournalI18n.renderMarkup('journal.window.year.thread.week.day.links', [
      ['days_quantity', global.JournalI18n.cardinalQuantity(days.length)], ['days_count', String(days.length)]
    ], { fixed: { day_links: links } }));
    peek.appendChild(line);
  }

  function drawThreads(doc, root, payload, state, opts) {
    const section = el(doc, 'section', 'year-threads');
    section.appendChild(el(doc, 'p', 'year-lede', COPY.threadsLede));
    if (payload.places_unavailable) section.appendChild(el(doc, 'p', 'year-notice', COPY.placesUnavailable));
    if (payload.names_unavailable) section.appendChild(el(doc, 'p', 'year-notice', COPY.namesUnavailable));

    let groups = sections(payload);
    if (!groups.length) {
      const none = payload.places_unavailable || payload.names_unavailable ? 'journal.window.year.thread.list.empty' : 'journal.window.year.thread.empty';
      section.appendChild(el(doc, 'p', 'year-none', global.JournalI18n.render(none, [['year', String(payload.year)]])));
      root.appendChild(section);
      return;
    }

    const findLabel = el(doc, 'label', 'year-find-label', COPY.find);
    findLabel.setAttribute('for', 'year-find');
    const find = el(doc, 'input', 'year-find');
    find.setAttribute('id', 'year-find');
    find.setAttribute('type', 'search');
    find.setAttribute('autocomplete', 'off');
    section.appendChild(findLabel);
    section.appendChild(find);
    section.appendChild(el(doc, 'p', 'year-hint', COPY.peekHint));

    const columns = weekCount(payload.year);
    const table = el(doc, 'div', 'year-th');
    table.setAttribute('style', `--year-cols:${columns}`);
    const months = el(doc, 'div', 'year-th-head');
    months.setAttribute('aria-hidden', 'true');
    MONTHS.forEach((month, index) => {
      const mark = el(doc, 'span', null, month);
      // A month is marked at the first week that starts inside it.
      const first = `${payload.year}${String(index + 1).padStart(2, '0')}01`;
      const week = weekIndex(first) + (index > 0 && weekOffset(first) > 0 ? 1 : 0);
      mark.setAttribute('style', `--year-w:${week}`);
      months.appendChild(mark);
    });
    table.appendChild(months);

    const peek = el(doc, 'div', 'year-peek');
    peek.setAttribute('aria-live', 'polite');
    let chosen = null;
    // `toward` is the step a peek button asked for: focus stays on that
    // button, or moves to the other one at the row's end.
    function select(row, week, toward) {
      if (chosen) {
        chosen.row.node.removeAttribute('data-selected');
        chosen.row.labelNode.setAttribute('aria-expanded', 'false');
        if (chosen.cell) chosen.cell.removeAttribute('data-selected');
      }
      row.node.setAttribute('data-selected', '');
      row.labelNode.setAttribute('aria-expanded', 'true');
      const cell = week == null ? null : row.cells[week];
      if (cell) cell.setAttribute('data-selected', '');
      chosen = { row, week, cell };
      drawPeek(doc, peek, row, week, select);
      // The days open under the row they belong to.
      row.node.appendChild(peek);
      if (toward) {
        const buttons = Array.from(peek.querySelectorAll('.year-peek-step-button'));
        const wanted = buttons.find((button) => button.getAttribute('data-step') === String(toward) && !button.hasAttribute('disabled'))
          || buttons.find((button) => !button.hasAttribute('disabled'));
        if (wanted && typeof wanted.focus === 'function') wanted.focus();
      }
    }

    function ensureRowNode(row) {
      if (row.node) return row.node;
      const node = el(doc, 'div', 'year-th-row');
      node.setAttribute('data-thread', row.id);
      node.setAttribute('data-place', row.id);
      const label = el(doc, 'button', 'year-th-label');
      label.appendChild(el(doc, 'span', 'year-th-name', row.label));
      label.setAttribute('type', 'button');
      label.setAttribute('title', row.label);
      label.setAttribute('aria-expanded', 'false');
      label.setAttribute('data-place-part', 'name');
      row.labelNode = label;
      label.addEventListener('click', () => select(row, null));
      // Left and right walk the weeks this row holds.
      label.addEventListener('keydown', (event) => {
        if (!event || (event.key !== 'ArrowRight' && event.key !== 'ArrowLeft')) return;
        if (typeof event.preventDefault === 'function') event.preventDefault();
        const at = chosen && chosen.row === row && chosen.week != null ? row.held.indexOf(chosen.week) : -1;
        const next = event.key === 'ArrowRight' ? Math.min(at + 1, row.held.length - 1) : Math.max(at - 1, 0);
        select(row, row.held[next]);
      });
      node.appendChild(label);
      row.cells = {};
      row.held.forEach((week) => {
        const cell = el(doc, 'button', 'year-th-cell');
        cell.setAttribute('type', 'button');
        cell.setAttribute('tabindex', '-1');
        cell.setAttribute('data-week', String(week));
        cell.setAttribute('data-place-part', `week ${week}`);
        cell.setAttribute('aria-label', cellLabel(row, week));
        cell.setAttribute('style', `--year-w:${week};--year-heat:${heat(row.weeks[week].length).toFixed(3)}`);
        cell.addEventListener('click', () => select(row, week));
        row.cells[week] = cell;
        node.appendChild(cell);
      });
      row.node = node;
      return node;
    }

    // Rows in pages: a journal can hold thousands, so a page is drawn at a time.
    function rowList() {
      const list = { rows: [], matched: [], limit: THREAD_PAGE_SIZE };
      list.host = el(doc, 'div', 'year-th-rows');
      list.moreWrap = el(doc, 'div', 'year-th-more-wrap');
      list.moreBtn = el(doc, 'button', 'year-th-more');
      list.moreBtn.setAttribute('type', 'button');
      list.moreBtn.addEventListener('click', () => {
        const before = Math.min(list.matched.length, list.limit);
        list.limit += THREAD_PAGE_SIZE;
        appendRows(list, before);
        // The last page takes the button away, so focus goes to its first row.
        if (list.moreWrap.hasAttribute('hidden')) list.matched[before].labelNode.focus();
      });
      list.moreWrap.appendChild(list.moreBtn);
      return list;
    }

    function appendRows(list, from) {
      const to = Math.min(list.matched.length, list.limit);
      for (let i = from; i < to; i += 1) list.host.appendChild(ensureRowNode(list.matched[i]));
      const remaining = list.matched.length - to;
      if (remaining > 0) {
        list.moreBtn.textContent = global.JournalI18n.render('journal.window.year.threads.show.more', [['remaining', formatCount(remaining)]]);
      }
      setHidden(list.moreWrap, remaining === 0);
    }

    function drawList(list, open) {
      list.host.textContent = '';
      setHidden(list.host, !open || list.matched.length === 0);
      if (open) appendRows(list, 0);
      else setHidden(list.moreWrap, true);
    }

    function drawFold(group) {
      group.foldButton.setAttribute('aria-expanded', group.foldOpen ? 'true' : 'false');
      setHidden(group.fold, group.once.matched.length === 0);
      drawList(group.once, group.foldOpen);
    }

    // The rows a search finds are all shown, so one that finds a row in a
    // closed fold opens it until the search is cleared.
    function drawGroup(group, query, keepPages) {
      [group.rest, group.once].forEach((list) => {
        if (!keepPages) list.limit = THREAD_PAGE_SIZE;
        list.matched = query ? list.rows.filter((row) => global.JournalI18n.filterText(row.label).includes(query)) : list.rows;
      });
      if (query && !group.searched) group.foldBefore = group.foldOpen;
      if (query) group.foldOpen = true;
      else if (group.searched) group.foldOpen = group.foldBefore;
      group.searched = Boolean(query);
      drawList(group.rest, true);
      drawFold(group);
      const found = group.rest.matched.length + group.once.matched.length;
      setHidden(group.heading, found === 0);
      return found;
    }

    function makeGroup(group) {
      group.heading = el(doc, 'h2', 'year-th-section', `${group.title} `);
      group.count = el(doc, 'small');
      group.heading.appendChild(group.count);
      group.rest = rowList();
      group.once = rowList();
      group.fold = el(doc, 'h3', 'year-th-fold');
      group.foldButton = el(doc, 'button', 'year-th-fold-button', `${group.key === 'places' ? COPY.seenOnce : COPY.cameUpOnce} `);
      group.foldButton.setAttribute('type', 'button');
      group.onceCount = el(doc, 'small');
      group.foldButton.appendChild(group.onceCount);
      group.foldOpen = false;
      group.foldButton.addEventListener('click', () => {
        group.foldOpen = !group.foldOpen;
        group.once.limit = THREAD_PAGE_SIZE;
        drawFold(group);
      });
      group.fold.appendChild(group.foldButton);
      return group;
    }

    function fillGroup(group, rows) {
      group.rows = rows;
      group.rest.rows = rows.filter((row) => row.days.length > 1);
      group.once.rows = rows.filter((row) => row.days.length === 1);
      group.count.textContent = `· ${formatCount(rows.length)}`;
      group.onceCount.textContent = `· ${formatCount(group.once.rows.length)}`;
    }

    const none = el(doc, 'p', 'year-none', global.JournalI18n.render('journal.window.year.thread.find.empty', [['year', String(payload.year)]]));

    function placeGroups() {
      table.textContent = '';
      table.appendChild(months);
      groups.forEach((group) => {
        [group.heading, group.rest.host, group.rest.moreWrap, group.fold, group.once.host, group.once.moreWrap]
          .forEach((node) => table.appendChild(node));
      });
      table.appendChild(none);
    }

    function drawGroups(keepPages) {
      const query = global.JournalI18n.filterText(String(find.value || '').trim());
      let any = false;
      groups.forEach((group) => {
        if (drawGroup(group, query, keepPages) > 0) any = true;
      });
      setHidden(none, any);
    }

    // The rows on the page, in order.
    function drawnRows() {
      return groups.flatMap((group) => (group.foldOpen ? [group.rest, group.once] : [group.rest]))
        .flatMap((list) => list.matched.slice(0, list.limit));
    }

    // Takes a newer answer for the same year in place. What the owner searched
    // for, opened, paged to and chose stays, with the focus and the rows in
    // view where they are. Says no to an answer that has to be drawn whole.
    function take(next) {
      const fresh = sections(next);
      const same = next.year === payload.year
        && ['places_unavailable', 'names_unavailable'].every((key) => Boolean(next[key]) === Boolean(payload[key]));
      if (!same || !fresh.length) return false;

      const scrolled = global.scrollY > 0;
      const heights = scrolled
        ? drawnRows().map((row) => [row.id, row.node.getBoundingClientRect().top]).filter(([, top]) => top >= 0)
        : [];
      const active = doc.activeElement;
      const focused = active && table.contains(active) ? active : null;
      const focusedRow = focused && drawnRows().find((row) => row.node.contains(focused));

      const before = new Map(groups.flatMap((group) => group.rows).map((row) => [row.id, row]));
      const after = new Map();
      const made = new Map(groups.map((group) => [group.key, group]));
      groups = fresh.map((group) => {
        const drawn = made.get(group.key) || makeGroup(group);
        fillGroup(drawn, group.rows.map((row) => {
          // A row that says the same keeps its node, and the days open under it.
          const old = before.get(row.id);
          const kept = old && old.label === row.label && old.days.join() === row.days.join() ? old : row;
          after.set(row.id, kept);
          return kept;
        }));
        return drawn;
      });
      if (chosen) {
        const { row, week } = chosen;
        const now = after.get(row.id);
        if (!now) {
          chosen = null;
        } else if (now !== row) {
          ensureRowNode(now);
          select(now, now.weeks[week] ? week : null);
        }
      }
      placeGroups();
      drawGroups(true);

      if (focused) {
        let again = focused;
        const row = focusedRow && after.get(focusedRow.id);
        if (row && row !== focusedRow && row.node) {
          const name = ['data-week', 'data-step', 'data-day'].find((key) => focused.hasAttribute(key));
          again = (name && row.node.querySelector(`[${name}="${focused.getAttribute(name)}"]`)) || row.labelNode;
        }
        if (table.contains(again)) again.focus({ preventScroll: true });
      }
      const anchor = heights.find(([id]) => after.has(id) && table.contains(after.get(id).node));
      if (anchor) global.scrollBy(0, after.get(anchor[0]).node.getBoundingClientRect().top - anchor[1]);
      return true;
    }

    // What the owner searched for, opened, paged to and chose.
    function save() {
      return {
        find: find.value,
        lists: groups.map((group) => [group.key, group.rest.limit, group.once.limit, group.searched ? group.foldBefore : group.foldOpen]),
        chosen: chosen && [chosen.row.id, chosen.week],
      };
    }

    // A row that has gone since leaves the rest as it was.
    function resume(left) {
      find.value = left.find || '';
      (left.lists || []).forEach(([key, rest, once, open]) => {
        const group = groups.find((item) => item.key === key);
        if (group) Object.assign(group, { foldOpen: open, rest: Object.assign(group.rest, { limit: rest }), once: Object.assign(group.once, { limit: once }) });
      });
      drawGroups(true);
      const [id, week] = left.chosen || [];
      const row = id && groups.flatMap((group) => group.rows).find((item) => item.id === id);
      if (!row) return;
      ensureRowNode(row);
      select(row, row.weeks[week] ? week : null);
    }

    groups.forEach((group) => fillGroup(makeGroup(group), group.rows));
    placeGroups();
    if (opts.left?.lists) resume(opts.left);
    else drawGroups(false);
    opts.save = save;
    find.addEventListener('input', () => drawGroups(false));
    opts.take = take;

    section.appendChild(table);
    root.appendChild(section);
  }

  const isGood = (read) => Boolean(read && read.status === 200 && read.body && typeof read.body === 'object' && isYear(read.body.year));

  // Draws the whole view from what the read answered and the address's state.
  // A failed read keeps the year/view switcher, so the owner can still go to
  // the other view without reload.
  function render(doc, root, read, state, opts) {
    root.textContent = '';
    opts.take = null;
    if (!isGood(read)) {
      drawHead(doc, root, { year: state.year || COPY.title, years: [] }, state, opts);
      drawFailure(doc, root, opts, read);
      return 'error';
    }
    const payload = read.body;
    const shown = { year: payload.year, view: state.view, layer: state.layer };
    const years = payload.years || [];
    if (years.length === 0) {
      root.appendChild(el(doc, 'h1', 'page-title year-title', COPY.title));
      const box = el(doc, 'div', 'year-state year-empty');
      box.appendChild(el(doc, 'p', 'year-empty-heading', COPY.empty));
      box.appendChild(el(doc, 'p', null, COPY.emptyDetail));
      const action = el(doc, 'a', 'year-empty-action', COPY.emptyAction);
      action.setAttribute('href', SOURCES);
      box.appendChild(action);
      root.appendChild(box);
      return 'empty';
    }
    drawHead(doc, root, payload, shown, opts);
    if (years.indexOf(payload.year) === -1) {
      root.appendChild(el(doc, 'p', 'year-none', global.JournalI18n.render('journal.window.year.view.empty', [['year', String(payload.year)]])));
      return 'empty';
    }
    if (state.view === 'threads') drawThreads(doc, root, payload, shown, opts);
    else drawDays(doc, root, payload, shown, opts);
    return 'content';
  }

  // Working out the threads can take longer than one request may wait. The
  // journal then says it is still at it, and the page asks after the same work
  // again instead of giving up on it.
  async function answered(read, url) {
    let body;
    do {
      body = await read(url);
    } while (body && body.working === true);
    return body;
  }

  async function load(opts, year, view) {
    try {
      return { status: 200, body: await answered(opts.read, readUrl(year, view)), error: '' };
    } catch (err) {
      return { status: (err && err.status) || 0, body: null, error: (err && err.message) ? String(err.message) : '' };
    }
  }

  function sameState(a, b, heldYear) {
    return (a.year || heldYear) === (b.year || heldYear) && a.view === b.view && a.layer === b.layer;
  }

  // An answer that the work is still under way opens the view, which waits for
  // it under its own heading.
  function needs(route, read) {
    const { year, view } = stateFromSearch(route.search);
    return read(readUrl(year, view));
  }

  // The view on the contract. Its state is the address's query: a change of
  // view or of what to count draws again from the read it has, and a change
  // of year reads again.
  function mount(ctx) {
    const doc = global.document;
    const root = doc.getElementById('year-root');
    if (!root) throw new Error('year has no root');
    let read = null;
    let readYear;
    let reported = null;
    let asks = 0;
    const gridHost = el(doc, 'div', 'year-grid');
    const heldYear = () => (isGood(read) ? read.body.year : null);
    const opts = {
      read: ctx.read,
      dayGrid: global.DayGrid,
      gridHost,
      go(href) {
        const query = href.indexOf('?') === -1 ? '' : href.slice(href.indexOf('?'));
        const next = stateFromSearch(query);
        // An address that says the same thing takes this entry's place: a
        // second entry for it would make going back look like nothing.
        const same = sameState(next, stateFromSearch(global.location.search), heldYear());
        move(href, next, same ? 'replace' : 'push');
      },
      reload: first,
      // How the page was left, for the first thing drawn. The address says the rest.
      left: ctx.place || null,
      save: null,
    };
    ctx.keep?.({ save: () => ({ state: opts.left || (opts.save ? opts.save() : null) }) });

    // Whether the read this view has says all that a state shows. Threads that
    // were kept from before are listed with that time's counts, so the days are
    // read for themselves.
    function holds(state) {
      return isGood(read) && (readYear === state.year || heldYear() === state.year)
        && (state.view === 'threads' ? read.body.threads !== false : read.body.kept !== true);
    }

    // Threads that were kept from before something changed are being worked out
    // again. The page takes the new ones when they are ready, and keeps what it
    // shows when there is nothing new or the work failed. It lets go of threads
    // that show what the owner has since taken away, also when there are none
    // to take their place; a press on threads then reads them again.
    async function follow() {
      const held = read;
      if (!isGood(held) || held.body.refreshing !== true) return;
      const url = `${readUrl(held.body.year, 'threads')}&after=${encodeURIComponent(held.body.version)}`;
      let body = null;
      try {
        body = await answered(ctx.read, url);
      } catch (_) {}
      if (body && body.withdrawn === true) {
        body = Object.assign({}, held.body, {
          threads: false, places: [], names: [], places_unavailable: true, names_unavailable: true, refreshing: false,
        });
      }
      const next = { status: 200, body };
      if (ctx.disposed || read !== held || !isGood(next)) return;
      read = next;
      const state = stateFromSearch(global.location.search);
      if (state.view === 'threads' && !(opts.take && opts.take(body))) draw(state);
      follow();
    }

    // What is drawn stays until the next is read. A move that needs no read is
    // one too, so that it ends an earlier one still waiting for its answer.
    function move(href, state, mode) {
      const anotherYear = state.year && state.year !== heldYear();
      const label = anotherYear ? state.year : COPY[state.view];
      return ctx.move(href, { mode, label }, async (step) => {
        const body = holds(state) ? null : await answered(step.read, readUrl(state.year, state.view));
        const next = { status: 200, body };
        if (body && !isGood(next)) throw new Error('year answered without a year');
        if (!step.commit()) return;
        asks += 1;
        if (body) {
          read = next;
          readYear = state.year;
        }
        draw(state);
        if (body) follow();
      });
    }

    // Draws again, with focus kept on the control that had it.
    function keepFocus(drawing) {
      const active = doc.activeElement;
      const key = active && typeof active.getAttribute === 'function' ? active.getAttribute('data-year-focus') : null;
      // A grid on the host ends before the host is drawn into again or left out.
      if (opts.dayGrid) opts.dayGrid.mount(gridHost, { mode: 'select' });
      drawing();
      if (!key) return;
      const again = Array.from(root.querySelectorAll('[data-year-focus]'))
        .find((node) => node.getAttribute('data-year-focus') === key);
      if (again && typeof again.focus === 'function') again.focus();
    }

    function draw(state) {
      let readiness;
      opts.save = null;
      keepFocus(() => {
        try {
          readiness = render(doc, root, read, state, opts);
        } catch (error) {
          // An answer that can't be drawn is one the owner can ask for again.
          console.error('year: drawing failed', error);
          read = { status: 0, body: null, error: String((error && error.message) || '') };
          readiness = render(doc, root, read, state, opts);
        }
      });
      if (readiness !== 'error') opts.left = null;
      if (readiness !== reported) {
        reported = readiness;
        ctx.ready(readiness);
      }
    }

    // The first read, and the same again after it failed. It can take a while
    // on a busy journal, so the heading and the days/threads switcher are
    // there from the start, and only what is under them waits.
    async function first() {
      const state = stateFromSearch(global.location.search);
      asks += 1;
      const ask = asks;
      if (global.SurfaceState && typeof global.SurfaceState.loading === 'function') {
        const loadingKey = state.view === 'threads' ? 'journal.window.loading.threads' : 'journal.window.loading.year';
        keepFocus(() => {
          root.textContent = '';
          drawHead(doc, root, { year: state.year || COPY.title, years: [] }, state, opts);
          const loadingSlot = el(doc, 'div', 'year-loading');
          loadingSlot.innerHTML = global.SurfaceState.loading({ text: global.JournalI18n.render(loadingKey), busy: false });
          root.appendChild(loadingSlot);
        });
      }
      const answer = await load(opts, state.year, state.view);
      if (ctx.disposed || ask !== asks) return;
      read = answer;
      readYear = state.year;
      draw(state);
      follow();
    }

    ctx.on(global, 'popstate', () => {
      const { pathname, search } = global.location;
      move(`${pathname}${search}`, stateFromSearch(search), 'pop');
    });
    ctx.onDispose(() => {
      if (opts.dayGrid) opts.dayGrid.mount(gridHost, { mode: 'select' });
    });
    first();
  }

  const api = {
    COPY,
    LAYERS,
    weekIndex,
    weekCount,
    weekSpan,
    stateFromSearch,
    urlFor,
    readUrl,
    sections,
    gridData,
    render,
    load,
    needs,
    mount,
  };

  if (typeof module !== 'undefined' && module.exports) module.exports = api;
  if (global.SolViews && typeof global.SolViews.register === 'function') {
    global.SolViews.register('year', { needs, mount });
  }
})(typeof window !== 'undefined' ? window : globalThis);
