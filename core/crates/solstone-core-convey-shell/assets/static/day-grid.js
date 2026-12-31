// SPDX-License-Identifier: AGPL-3.0-only
// Copyright (c) 2026 sol pbc

(function () {
  'use strict';

  const MONTH_SHORT = [
    window.JournalI18n.render('journal.window.date.months.short.jan'),
    window.JournalI18n.render('journal.window.date.months.short.feb'),
    window.JournalI18n.render('journal.window.date.months.short.mar'),
    window.JournalI18n.render('journal.window.date.months.short.apr'),
    window.JournalI18n.render('journal.window.date.months.short.may'),
    window.JournalI18n.render('journal.window.date.months.short.jun'),
    window.JournalI18n.render('journal.window.date.months.short.jul'),
    window.JournalI18n.render('journal.window.date.months.short.aug'),
    window.JournalI18n.render('journal.window.date.months.short.sep'),
    window.JournalI18n.render('journal.window.date.months.short.oct'),
    window.JournalI18n.render('journal.window.date.months.short.nov'),
    window.JournalI18n.render('journal.window.date.months.short.dec')
  ];
  const WEEKDAY_SHORT = [
    window.JournalI18n.render('journal.window.date.weekdays.short.sun'),
    window.JournalI18n.render('journal.window.date.weekdays.short.mon'),
    window.JournalI18n.render('journal.window.date.weekdays.short.tue'),
    window.JournalI18n.render('journal.window.date.weekdays.short.wed'),
    window.JournalI18n.render('journal.window.date.weekdays.short.thu'),
    window.JournalI18n.render('journal.window.date.weekdays.short.fri'),
    window.JournalI18n.render('journal.window.date.weekdays.short.sat')
  ];
  const DAY_RE = /^\d{8}$/;
  const DAY_ATTR = 'data-daygrid-date';
  const MIN_AUTOSCROLL_OVERFLOW = 24;
  const stateByHost = new WeakMap();

  function dateNav() {
    const nav = window.DateNav;
    if (
      !nav ||
      typeof nav.heatIntensity !== 'function' ||
      typeof nav.countLabel !== 'function' ||
      typeof nav.coerceCount !== 'function'
    ) {
      throw new Error('DayGrid requires DateNav');
    }
    return nav;
  }

  function dateFromDay(day) {
    if (typeof day !== 'string' || !DAY_RE.test(day)) return null;
    const y = Number(day.slice(0, 4));
    const m = Number(day.slice(4, 6));
    const d = Number(day.slice(6, 8));
    const date = new Date(y, m - 1, d);
    if (
      date.getFullYear() !== y ||
      date.getMonth() !== m - 1 ||
      date.getDate() !== d
    ) {
      return null;
    }
    return date;
  }

  function validDay(day) {
    return typeof day === 'string' && DAY_RE.test(day) && Boolean(dateFromDay(day));
  }

  function dayString(date) {
    return String(date.getFullYear()).padStart(4, '0') +
      String(date.getMonth() + 1).padStart(2, '0') +
      String(date.getDate()).padStart(2, '0');
  }

  function addDays(day, delta) {
    const date = dateFromDay(day);
    if (!date) return null;
    date.setDate(date.getDate() + delta);
    return dayString(date);
  }

  function sundayOf(day) {
    const date = dateFromDay(day);
    if (!date) return null;
    date.setDate(date.getDate() - date.getDay());
    return dayString(date);
  }

  function daysInSpan(start, end) {
    if (!validDay(start) || !validDay(end) || start > end) return 0;
    let count = 1;
    let cursor = start;
    while (cursor !== end) {
      cursor = addDays(cursor, 1);
      if (!cursor) return 0;
      count += 1;
    }
    return count;
  }

  function own(map, key) {
    return Object.prototype.hasOwnProperty.call(map || {}, key);
  }

  function activeDayKeys(data) {
    const nav = dateNav();
    const out = new Set();
    for (const [day, value] of Object.entries(data?.days || {})) {
      if (validDay(day) && nav.coerceCount(value) > 0) out.add(day);
    }
    for (const [day, value] of Object.entries(data?.pending || {})) {
      if (validDay(day) && nav.coerceCount(value) > 0) out.add(day);
    }
    return Array.from(out).sort();
  }

  function gate(data, opts = {}) {
    const minSpanDays = Number(opts.minSpanDays ?? 70);
    const minActiveDays = Number(opts.minActiveDays ?? 14);
    const coverage = data?.coverage || null;
    const span = coverage ? daysInSpan(coverage.start, coverage.end) : 0;
    if (span < minSpanDays) return { ok: false, reason: 'span-too-short' };
    if (activeDayKeys(data).length < minActiveDays) {
      return { ok: false, reason: 'too-few-active-days' };
    }
    return { ok: true, reason: null };
  }

  function scrollTargetDay(data, today) {
    const coverage = data?.coverage || null;
    if (!coverage || !validDay(coverage.start) || !validDay(coverage.end)) return null;
    if (validDay(today) && today >= coverage.start && today <= coverage.end) {
      return today;
    }
    const active = activeDayKeys(data);
    return active.length ? active[active.length - 1] : coverage.end;
  }

  function maxRolledCount(data) {
    const nav = dateNav();
    return Object.values(data?.days || {}).reduce((max, value) => {
      return Math.max(max, nav.coerceCount(value));
    }, 0);
  }

  // The same four steps the legend shows.
  const HEAT_STEPS = [0.15, 0.45, 0.72, 1];

  // One very busy day squeezes every ordinary day into a single shade on a
  // count scale. A rank scale puts a quarter of the days on each step; days
  // with the same count share a step.
  function rankHeat(data) {
    const nav = dateNav();
    const counts = Object.values(data?.days || {})
      .map((value) => nav.coerceCount(value))
      .filter((count) => count > 0)
      .sort((left, right) => left - right);
    const steps = new Map();
    for (let first = 0; first < counts.length;) {
      let next = first;
      while (next < counts.length && counts[next] === counts[first]) next += 1;
      const middle = (first + next) / 2 / counts.length;
      steps.set(counts[first], HEAT_STEPS[Math.min(HEAT_STEPS.length - 1, Math.floor(middle * HEAT_STEPS.length))]);
      first = next;
    }
    return (count) => steps.get(nav.coerceCount(count)) || 0;
  }

  function todayString(now) {
    if (now) {
      return dayString(now instanceof Date ? now : new Date(now));
    }
    if (window.JournalClock) {
      return window.JournalClock.today();
    }
    return dayString(new Date());
  }

  // The peek and the cell's accessible name are prose, not an instrument reading:
  // they get the shared human ladder (Today / Yesterday / Last Saturday /
  // Saturday, July 11), never a hand-rolled ISO string a screen reader spells out.
  // The ladder is anchored to the mount's own `today`; week mode keeps that prose
  // anchor separate from the Sunday cell that wears the today ring.
  function displayDay(day, today) {
    // Pass the key itself: a Date built from it would be read as an instant
    // and shifted into the journal's zone.
    return today ? dateNav().headingLabel(day, today) : dateNav().headingLabel(day);
  }

  // A range's ends are dates in every sentence, never "today" or a weekday.
  function rangeDay(day, today) {
    return today ? dateNav().dateLabel(day, today) : dateNav().dateLabel(day);
  }

  function rangeFor(first, second) {
    return first <= second
      ? { from: first, to: second }
      : { from: second, to: first };
  }

  function monthLabel(month) {
    const index = Number(month.slice(4, 6)) - 1;
    return MONTH_SHORT[index];
  }

  function firstOfMonth(day) {
    return `${day.slice(0, 6)}01`;
  }

  function lastOfMonth(day) {
    const date = dateFromDay(firstOfMonth(day));
    if (!date) return null;
    date.setMonth(date.getMonth() + 1);
    date.setDate(0);
    return dayString(date);
  }

  function addMonths(month, delta) {
    if (!/^\d{6}$/.test(String(month || ''))) return null;
    const date = new Date(Number(month.slice(0, 4)), Number(month.slice(4, 6)) - 1, 1);
    date.setMonth(date.getMonth() + delta);
    return String(date.getFullYear()).padStart(4, '0') +
      String(date.getMonth() + 1).padStart(2, '0');
  }

  function joinPath(appPath, value) {
    return `${String(appPath || '').replace(/\/+$/, '')}/${value}`;
  }

  function yearDay(year, suffix) {
    return `${String(year).padStart(4, '0')}${suffix}`;
  }

  function saturdayOf(day) {
    const sunday = sundayOf(day);
    return sunday ? addDays(sunday, 6) : null;
  }

  // A week column belongs to exactly one month: the month of its Saturday. Placing
  // labels by the month's own first/last day instead lets consecutive months claim
  // the same straddling column, and grid resolves that overlap by wrapping the
  // label row onto a second line.
  function monthColumnRanges(block) {
    const ranges = new Map();
    const december = `${String(block.year).padStart(4, '0')}12`;
    let cursor = block.gridStart;
    let index = 1;
    while (cursor && cursor <= block.gridEnd) {
      const saturday = addDays(cursor, 6);
      if (!saturday) break;
      // the block's trailing column can end in January of the next year — keep it
      // with December so the last week of the year still carries a label
      const key = saturday.slice(0, 4) === String(block.year).padStart(4, '0')
        ? saturday.slice(0, 6)
        : december;
      const range = ranges.get(key);
      if (range) range.end = index;
      else ranges.set(key, { start: index, end: index });
      cursor = addDays(cursor, 7);
      index += 1;
    }
    return ranges;
  }

  function renderMonthLabels(block, config) {
    const row = document.createElement('div');
    row.className = 'daygrid-months';
    const linkMonths = config.mode === 'navigate' && config.monthLinks;
    if (!linkMonths) row.setAttribute('aria-hidden', 'true');

    const ranges = monthColumnRanges(block);
    let month = `${String(block.year).padStart(4, '0')}01`;
    const lastMonth = `${String(block.year).padStart(4, '0')}12`;
    while (month <= lastMonth) {
      const range = ranges.get(month);
      if (range) {
        const label = linkMonths
          ? document.createElement('a')
          : document.createElement('span');
        label.textContent = monthLabel(month);
        label.style.gridColumnStart = String(range.start);
        label.style.gridColumnEnd = `span ${range.end - range.start + 1}`;
        if (linkMonths) label.href = joinPath(config.appPath, month);
        row.appendChild(label);
      }
      const next = addMonths(month, 1);
      if (!next || next <= month) break;
      month = next;
    }
    return row;
  }

  // `data` is optional but wanted: the pending key is only drawn when the grid
  // actually holds pending days. A key for a state the surface cannot be in is
  // scaffolding — search has no rollups at all, so it must never advertise one.
  function legend(host, { unit, data, encode } = {}) {
    if (!host) throw new Error('DayGrid.legend requires a host element');
    dateNav();
    host.replaceChildren();
    const mode = encode === 'presence' ? 'presence' : 'heat';

    const root = document.createElement('div');
    root.className = 'daygrid-legend';

    const scale = document.createElement('div');
    scale.className = 'daygrid-legend-scale';
    scale.setAttribute('aria-hidden', 'true');
    if (mode === 'presence') {
      root.classList.add('daygrid-legend--presence');
      scale.classList.add('daygrid-legend-scale--presence');
      const empty = document.createElement('span');
      empty.className = 'daygrid-legend-swatch daygrid-legend-swatch--empty';
      const present = document.createElement('span');
      present.className = 'daygrid-legend-swatch daygrid-legend-swatch--presence';
      // Each swatch is named from the declared nouns. A heat ramp carries its own
      // order (less → more), so bare swatches still read; two presence swatches do
      // not — without words, nothing says which square is the one that happened.
      const emptyLabel = document.createElement('span');
      emptyLabel.textContent = unit?.none || window.JournalI18n.render('journal.window.shared.day.grid.visible.text.none');
      const presentLabel = document.createElement('span');
      presentLabel.textContent = unit?.one || window.JournalI18n.render('journal.window.shared.day.grid.visible.text.yes');
      scale.append(empty, emptyLabel, present, presentLabel);
      root.append(scale);
      host.appendChild(root);
      return root;
    }

    const less = document.createElement('span');
    less.textContent = window.JournalI18n.render('journal.window.shared.day.grid.visible.text.less');
    scale.appendChild(less);
    const empty = document.createElement('span');
    empty.className = 'daygrid-legend-swatch daygrid-legend-swatch--empty';
    scale.appendChild(empty);
    HEAT_STEPS.forEach((heat) => {
      const swatch = document.createElement('span');
      swatch.className = 'daygrid-legend-swatch';
      swatch.style.setProperty('--daygrid-heat', String(heat));
      scale.appendChild(swatch);
    });
    const more = document.createElement('span');
    more.textContent = window.JournalI18n.render('journal.window.shared.day.grid.visible.text.more');
    scale.appendChild(more);

    const hasPending = data
      ? Object.values(data.pending || {}).some((value) => dateNav().coerceCount(value) > 0)
      : true;
    if (hasPending) {
      const pending = document.createElement('div');
      pending.className = 'daygrid-legend-pending';
      pending.innerHTML = `<span class="daygrid-legend-pending-mark" aria-hidden="true"></span><span>${window.JournalI18n.renderHtml('journal.window.shared.day.grid.visible.text.pending.rollup')}</span>`;
      root.append(scale, pending);
    } else {
      root.append(scale);
    }
    host.appendChild(root);
    return root;
  }

  // A worklist grid has two zeros that mean opposite things — nothing happened, or
  // everything happened and is done — so the done one is spoken with the adopter's
  // own activity noun ("26 segments, all named"), never a bare count. The vocabulary
  // stays in the adopter's copy; the component only picks which noun applies.
  function cellLabel(day, count, unit, pending, today, activityCount, activityUnit) {
    const nav = dateNav();
    const normalized = nav.coerceCount(count);
    const activity = nav.coerceCount(activityCount);
    const label = normalized === 0 && activity > 0 && activityUnit
      ? nav.countLabel(activity, activityUnit)
      : nav.countLabel(normalized, unit);
    return window.JournalI18n.render(pending ? 'journal.window.shared.day.grid.cell.date.and.pending.count' : 'journal.window.shared.day.grid.cell.date.and.count', [
      ['day_label', displayDay(day, today)], ['quantity_label', label]
    ]);
  }

  function buildCells(data, config) {
    const start = data.coverage.start;
    const end = data.coverage.end;
    const startYear = Number(start.slice(0, 4));
    const endYear = Number(end.slice(0, 4));
    if (!Number.isInteger(startYear) || !Number.isInteger(endYear)) return null;

    const nav = dateNav();
    const maxCount = maxRolledCount(data);
    const heatOf = config.scale === 'rank'
      ? rankHeat(data)
      : (count) => nav.heatIntensity(count, maxCount);
    const blocks = [];
    const focusable = [];

    for (let year = endYear; year >= startYear; year -= 1) {
      const gridStart = sundayOf(yearDay(year, '0101'));
      const gridEnd = saturdayOf(yearDay(year, '1231'));
      if (!gridStart || !gridEnd) return null;

      const block = {
        year,
        gridStart,
        gridEnd,
        cells: [],
        rowItemsByWeekday: [[], [], [], [], [], [], []],
      };

      let cursor = gridStart;
      while (cursor <= gridEnd) {
        const cursorYear = Number(cursor.slice(0, 4));
        const inCoverage = cursorYear === year && cursor >= start && cursor <= end;
        const isRolled = inCoverage && own(data.days, cursor);
        const isPending = inCoverage && own(data.pending, cursor);
        const rawCount = isRolled ? data.days[cursor] : data.pending?.[cursor];
        const count = nav.coerceCount(rawCount);
        const date = dateFromDay(cursor);
        if (!date) return null;
        const weekday = config.granularity === 'week' ? 0 : date.getDay();
        let cell;
        if (!inCoverage) {
          cell = document.createElement('span');
          cell.className = 'daygrid-cell daygrid-cell--pad';
          cell.setAttribute('aria-hidden', 'true');
        } else if ((isRolled || isPending) && count > 0) {
          cell = document.createElement(config.mode === 'select' ? 'button' : 'a');
          cell.className = 'daygrid-cell';
          cell.setAttribute(DAY_ATTR, cursor);
          // Coming back to the view finds the day that was opened.
          cell.setAttribute('data-place-part', `day ${cursor}`);
          cell.textContent = String(Number(cursor.slice(6, 8)));
          if (config.mode === 'select') {
            cell.type = 'button';
          } else {
            cell.href = joinPath(config.appPath, cursor);
          }
          if (cursor === config.todayCell) cell.classList.add('daygrid-cell--today');
          if (isRolled) {
            if (config.encode === 'presence') {
              cell.classList.add('daygrid-cell--presence');
            } else {
              cell.classList.add('daygrid-cell--data');
              cell.style.setProperty('--daygrid-heat', String(heatOf(count)));
            }
          } else {
            cell.classList.add('daygrid-cell--pending');
          }
          const label = cellLabel(
            cursor,
            count,
            config.unit,
            isPending && !isRolled,
            config.today,
            data.activity?.[cursor],
            config.activityUnit
          );
          cell.setAttribute('aria-label', label);
          cell.title = label;
          cell.tabIndex = -1;
        } else {
          cell = document.createElement(config.mode === 'select' ? 'button' : 'span');
          cell.className = 'daygrid-cell daygrid-cell--empty';
          cell.setAttribute(DAY_ATTR, cursor);
          if (config.mode === 'select') {
            cell.type = 'button';
          } else {
            cell.setAttribute('role', 'button');
            cell.setAttribute('aria-disabled', 'true');
          }
          cell.textContent = String(Number(cursor.slice(6, 8)));
          if (cursor === config.todayCell) cell.classList.add('daygrid-cell--today');
          const label = cellLabel(
            cursor,
            0,
            config.unit,
            false,
            config.today,
            data.activity?.[cursor],
            config.activityUnit
          );
          cell.setAttribute('aria-label', label);
          cell.title = label;
          cell.tabIndex = -1;
        }
        const item = { day: cursor, element: cell, inCoverage, block, weekday };
        block.cells.push(item);
        if (inCoverage) {
          block.rowItemsByWeekday[weekday].push(item);
          focusable.push(item);
        }
        cursor = addDays(cursor, config.granularity === 'week' ? 7 : 1);
        if (!cursor) break;
      }
      blocks.push(block);
    }
    return { blocks, focusable };
  }

  function clamp(value, min, max) {
    return Math.max(min, Math.min(max, value));
  }

  function normalizeConfig(options) {
    const config = {
      data: options?.data || null,
      unit: options?.unit || {},
      activityUnit: options?.activityUnit || null,
      mode: options?.mode || 'navigate',
      appPath: options?.appPath || '',
      monthLinks: Boolean(options?.monthLinks),
      onRange: typeof options?.onRange === 'function' ? options.onRange : null,
      // The days already chosen, when a calendar is drawn again.
      range: validDay(options?.range?.from) && validDay(options.range.to)
        ? { from: options.range.from, to: options.range.to }
        : null,
      today: validDay(options?.today) ? options.today : todayString(),
      granularity: options?.granularity === 'week' ? 'week' : 'day',
      encode: options?.encode === 'presence' ? 'presence' : 'heat',
      scale: options?.scale === 'rank' ? 'rank' : 'count',
    };
    config.todayCell = config.granularity === 'week'
      ? sundayOf(config.today) || config.today
      : config.today;
    if (!['navigate', 'select'].includes(config.mode)) {
      throw new Error('DayGrid.mount supports mode "navigate" or "select"');
    }
    if (config.mode === 'navigate' && !config.appPath) {
      throw new Error('DayGrid.mount requires appPath');
    }
    if (config.mode !== 'navigate') config.monthLinks = false;
    return config;
  }

  function renderGutter(block, granularity) {
    const gutter = document.createElement('div');
    gutter.className = 'daygrid-gutter';
    if (granularity === 'week') gutter.classList.add('daygrid-gutter--week');
    gutter.setAttribute('aria-hidden', 'true');

    const year = document.createElement('span');
    year.className = 'daygrid-year-label';
    year.textContent = String(block.year);

    if (granularity === 'week') {
      gutter.append(year);
      return gutter;
    }

    const weekdays = document.createElement('div');
    weekdays.className = 'daygrid-weekdays';
    WEEKDAY_SHORT.forEach((label, index) => {
      const item = document.createElement('span');
      item.className = 'daygrid-weekday-label';
      item.textContent = [1, 3, 5].includes(index) ? label : '';
      weekdays.appendChild(item);
    });

    gutter.append(year, weekdays);
    return gutter;
  }

  function renderBlock(block, config) {
    const row = document.createElement('section');
    row.className = 'daygrid-year-block';
    row.setAttribute('aria-label', window.JournalI18n.render('journal.window.shared.day.grid.calendar.year', [['year', String(block.year)]]));

    const grid = document.createElement('div');
    grid.className = 'daygrid-year-grid';
    grid.appendChild(renderMonthLabels(block, config));

    const track = document.createElement('div');
    track.className = 'daygrid-track';
    if (config.granularity === 'week') track.classList.add('daygrid-track--week');
    for (const item of block.cells) track.appendChild(item.element);
    grid.appendChild(track);

    row.append(renderGutter(block, config.granularity), grid);
    return row;
  }

  function mount(host, options = {}) {
    if (!host) throw new Error('DayGrid.mount requires a host element');
    dateNav();

    const previous = stateByHost.get(host);
    if (previous) previous.abort.abort();
    host.replaceChildren();

    const config = normalizeConfig(options);
    const data = config.data;
    const coverage = data?.coverage || null;
    if (!coverage || !validDay(coverage.start) || !validDay(coverage.end)) {
      stateByHost.delete(host);
      return null;
    }

    const abort = new AbortController();
    const signal = abort.signal;
    const built = buildCells(data, config);
    if (!built) return null;
    const targetDay = scrollTargetDay(data, config.todayCell);

    const root = document.createElement('div');
    root.className = 'daygrid';
    if (config.granularity === 'week') root.classList.add('daygrid--week');
    root.__dayGridScrollTarget = targetDay || '';

    const scroller = document.createElement('div');
    scroller.className = 'daygrid-scroller';
    scroller.tabIndex = -1;

    const body = document.createElement('div');
    body.className = 'daygrid-body';
    for (const block of built.blocks) body.appendChild(renderBlock(block, config));
    scroller.appendChild(body);

    const peek = document.createElement('div');
    peek.className = 'daygrid-peek';
    peek.hidden = true;
    const live = document.createElement('div');
    live.className = 'daygrid-live';
    live.setAttribute('aria-live', 'polite');
    const earlierCue = document.createElement('button');
    earlierCue.type = 'button';
    earlierCue.className = 'daygrid-scroll-earlier';
    earlierCue.hidden = true;
    earlierCue.textContent = '← ' + window.JournalI18n.render('journal.window.year.days.scroll.earlier');
    earlierCue.addEventListener('click', () => {
      if (typeof scroller.scrollTo === 'function') {
        scroller.scrollTo({ left: 0, behavior: 'smooth' });
      } else {
        scroller.scrollLeft = 0;
      }
      updateOverflowCues();
    }, { signal });
    root.append(scroller, earlierCue, peek, live);
    host.appendChild(root);

    const focusable = built.focusable;
    const byDay = new Map(focusable.map((item) => [item.day, item]));
    let active = byDay.get(targetDay) || focusable[0] || null;
    let peekCell = null;
    let armedCell = null;
    let selectionAnchor = null;
    let previewDay = null;
    let selectedRange = config.range;
    let dragStartDay = null;
    let suppressNextSelectClick = false;
    const coarsePointer = Boolean(
      window.matchMedia && window.matchMedia('(pointer: coarse)').matches
    );

    function applyTabStop(next, shouldFocus) {
      if (!next) return;
      if (active) active.element.tabIndex = -1;
      active = next;
      active.element.tabIndex = 0;
      if (shouldFocus) active.element.focus();
    }

    function dayForMove(currentDay, key) {
      const date = dateFromDay(currentDay);
      if (!date) return currentDay;
      if (key === 'ArrowLeft') return addDays(currentDay, -7) || currentDay;
      if (key === 'ArrowRight') return addDays(currentDay, 7) || currentDay;
      if (key === 'ArrowUp') return date.getDay() === 0 ? currentDay : addDays(currentDay, -1) || currentDay;
      if (key === 'ArrowDown') return date.getDay() === 6 ? currentDay : addDays(currentDay, 1) || currentDay;
      return currentDay;
    }

    function moveFocus(key) {
      if (!active) return;
      const target = dayForMove(active.day, key);
      applyTabStop(byDay.get(target) || byDay.get(active.day), true);
    }

    function hidePeek() {
      peek.hidden = true;
      peekCell = null;
      armedCell = null;
    }

    function announce(message) {
      live.textContent = '';
      window.setTimeout(() => {
        if (!signal.aborted) live.textContent = message;
      }, 0);
    }

    function syncRangeClasses() {
      const current = selectionAnchor
        ? rangeFor(selectionAnchor, previewDay || selectionAnchor)
        : selectedRange;
      for (const item of focusable) {
        const cell = item.element;
        cell.classList.remove(
          'daygrid-cell--range-endpoint',
          'daygrid-cell--range-inner',
          'daygrid-cell--range-outside'
        );
        if (!current) continue;
        if (item.day < current.from || item.day > current.to) {
          cell.classList.add('daygrid-cell--range-outside');
        } else if (item.day === current.from || item.day === current.to) {
          cell.classList.add('daygrid-cell--range-endpoint');
        } else {
          cell.classList.add('daygrid-cell--range-inner');
        }
      }
    }

    if (selectedRange) syncRangeClasses();

    function startAnchor(day) {
      selectionAnchor = day;
      previewDay = day;
      selectedRange = null;
      syncRangeClasses();
      announce(window.JournalI18n.render('journal.window.shared.day.grid.range.first', [['start_day', rangeDay(day, config.today)]]));
    }

    function commitRange(range) {
      selectionAnchor = null;
      previewDay = null;
      selectedRange = range;
      syncRangeClasses();
      announce(window.JournalI18n.render('journal.window.shared.day.grid.range.shown', [
        ['first_day', rangeDay(range.from, config.today)], ['last_day', rangeDay(range.to, config.today)],
      ]));
      if (config.onRange) config.onRange({ ...range });
    }

    function clearPendingAnchor() {
      if (!selectionAnchor) return false;
      selectionAnchor = null;
      previewDay = null;
      syncRangeClasses();
      announce(window.JournalI18n.render('journal.window.shared.day.grid.range.cleared'));
      if (config.onRange) config.onRange(null);
      return true;
    }

    function clearAppliedRange() {
      if (!selectedRange) return false;
      selectedRange = null;
      syncRangeClasses();
      announce(window.JournalI18n.render('journal.window.shared.day.grid.range.cleared'));
      if (config.onRange) config.onRange(null);
      return true;
    }

    function updatePreview(day) {
      if (!selectionAnchor) return;
      previewDay = day;
      syncRangeClasses();
    }

    function activateSelectCell(cell) {
      const day = cell.getAttribute(DAY_ATTR);
      if (!day) return;
      if (!selectionAnchor) {
        startAnchor(day);
        return;
      }
      commitRange(rangeFor(selectionAnchor, day));
    }

    function cellAtPoint(event) {
      const node = document.elementFromPoint(event.clientX, event.clientY);
      const cell = node?.closest?.(`.daygrid-cell[${DAY_ATTR}]`);
      return cell && root.contains(cell) ? cell : null;
    }

    function showPeek(cell) {
      const day = cell.getAttribute(DAY_ATTR);
      if (!day) return;
      const isRolled = own(data.days, day);
      const isPending = own(data.pending, day);
      const count = isRolled ? data.days[day] : data.pending?.[day] || 0;
      const label = cellLabel(
        day,
        count,
        config.unit,
        isPending && !isRolled,
        config.today,
        data.activity?.[day],
        config.activityUnit
      );
      const text = document.createElement('span');
      text.textContent = label;
      peek.replaceChildren(text);
      if (config.mode === 'select' && selectionAnchor) {
        const hint = document.createElement('span');
        hint.className = 'daygrid-peek-hint';
        hint.textContent = window.JournalI18n.render('journal.window.shared.day.grid.range.last', [['start_day', rangeDay(selectionAnchor, config.today)]]);
        peek.appendChild(hint);
      }
      if (cell.matches('a[href]')) {
        const open = document.createElement('a');
        open.className = 'daygrid-peek-open';
        open.href = cell.href;
        open.setAttribute('data-place-part', cell.getAttribute('data-place-part'));
        open.textContent = window.JournalI18n.render('journal.window.shared.day.grid.visible.text.open');
        peek.appendChild(open);
      }
      peek.hidden = false;
      peekCell = cell;
      const rootRect = root.getBoundingClientRect();
      const cellRect = cell.getBoundingClientRect();
      const peekWidth = peek.offsetWidth || 0;
      const margin = 8;
      const centeredLeft = cellRect.left + cellRect.width / 2 - rootRect.left - peekWidth / 2;
      const maxLeft = Math.max(margin, rootRect.width - peekWidth - margin);
      const left = clamp(centeredLeft, margin, maxLeft);
      peek.style.left = `${left}px`;
      const peekHeight = peek.offsetHeight || 0;
      const top = clamp(
        cellRect.top - rootRect.top - peekHeight - 6,
        0,
        Math.max(0, rootRect.height - peekHeight)
      );
      peek.style.top = `${top}px`;
    }

    root.addEventListener('keydown', (event) => {
      const targetCell = event.target.closest(`.daygrid-cell[${DAY_ATTR}]`);
      if (!targetCell) return;
      if (['ArrowLeft', 'ArrowRight', 'ArrowUp', 'ArrowDown'].includes(event.key)) {
        event.preventDefault();
        moveFocus(event.key);
        return;
      }
      if (event.key === 'Home' || event.key === 'End') {
        event.preventDefault();
        const item = byDay.get(event.target.closest(`.daygrid-cell[${DAY_ATTR}]`).getAttribute(DAY_ATTR)) || active;
        const row = item?.block?.rowItemsByWeekday?.[item.weekday] || [];
        const next = event.key === 'Home' ? row[0] : row[row.length - 1];
        applyTabStop(next || item, true);
        return;
      }
      if (
        event.key.toLowerCase() === 't' &&
        !event.ctrlKey &&
        !event.metaKey &&
        !event.altKey
      ) {
        const todayItem = byDay.get(config.todayCell);
        if (todayItem) {
          event.preventDefault();
          applyTabStop(todayItem, true);
        }
        return;
      }
      if (
        event.key === 'Enter' ||
        event.key === ' '
      ) {
        if (config.mode === 'select') {
          event.preventDefault();
          activateSelectCell(targetCell);
        } else if (targetCell.closest('.daygrid-cell--empty')) {
          event.preventDefault();
        }
      }
    }, { signal });

    root.addEventListener('click', (event) => {
      if (event.target.closest('.daygrid-peek-open')) return;
      const cell = event.target.closest(`.daygrid-cell[${DAY_ATTR}]`);
      if (!cell) return;
      if (config.mode === 'select') {
        event.preventDefault();
        if (suppressNextSelectClick) {
          suppressNextSelectClick = false;
          return;
        }
        activateSelectCell(cell);
        return;
      }
      if (cell.closest('.daygrid-cell--empty')) {
        event.preventDefault();
        if (coarsePointer && event.detail > 0) {
          armedCell = cell;
          showPeek(cell);
        }
        return;
      }
      if (
        coarsePointer &&
        event.detail > 0 &&
        cell.matches('.daygrid-cell[href]') &&
        armedCell !== cell
      ) {
        event.preventDefault();
        armedCell = cell;
        showPeek(cell);
      }
    }, { signal });

    root.addEventListener('focusin', (event) => {
      const cell = event.target.closest(`.daygrid-cell[${DAY_ATTR}]`);
      if (cell) {
        const item = byDay.get(cell.getAttribute(DAY_ATTR));
        if (item) applyTabStop(item, false);
        updatePreview(cell.getAttribute(DAY_ATTR));
        showPeek(cell);
      }
    }, { signal });

    root.addEventListener('focusout', (event) => {
      if (!root.contains(event.relatedTarget)) hidePeek();
    }, { signal });

    root.addEventListener('mouseover', (event) => {
      if (armedCell) return;
      const cell = event.target.closest(`.daygrid-cell[${DAY_ATTR}]`);
      if (cell) {
        updatePreview(cell.getAttribute(DAY_ATTR));
        showPeek(cell);
      }
    }, { signal });

    root.addEventListener('mouseout', (event) => {
      // A tap can send a compatibility mouseout just after the click.
      if (!armedCell && !root.contains(event.relatedTarget)) hidePeek();
    }, { signal });

    scroller.addEventListener('scroll', () => {
      if (peekCell && !peek.hidden) showPeek(peekCell);
    }, { signal, passive: true });

    if (config.mode === 'select' && !coarsePointer) {
      root.addEventListener('pointerdown', (event) => {
        if (event.button !== 0) return;
        const cell = event.target.closest(`.daygrid-cell[${DAY_ATTR}]`);
        if (!cell) return;
        try {
          root.setPointerCapture(event.pointerId);
        } catch (error) {
          if (event.isTrusted) throw error;
        }
        dragStartDay = cell.getAttribute(DAY_ATTR);
      }, { signal });

      root.addEventListener('pointermove', (event) => {
        if (!dragStartDay) return;
        const cell = cellAtPoint(event);
        if (!cell) return;
        const day = cell.getAttribute(DAY_ATTR);
        if (day !== dragStartDay) {
          if (selectionAnchor !== dragStartDay) startAnchor(dragStartDay);
          updatePreview(day);
          showPeek(cell);
        }
      }, { signal });

      root.addEventListener('pointerup', (event) => {
        if (!dragStartDay) return;
        const startDay = dragStartDay;
        dragStartDay = null;
        const cell = cellAtPoint(event) ||
          event.target.closest(`.daygrid-cell[${DAY_ATTR}]`);
        if (!cell) return;
        const endDay = cell.getAttribute(DAY_ATTR);
        const shouldCommit = endDay !== startDay;
        if (!shouldCommit) return;
        commitRange(rangeFor(startDay, endDay));
        suppressNextSelectClick = true;
        window.setTimeout(() => {
          suppressNextSelectClick = false;
        }, 0);
      }, { signal });

      root.addEventListener('pointercancel', () => {
        dragStartDay = null;
      }, { signal });
    }

    document.addEventListener('keydown', (event) => {
      if (event.key !== 'Escape') return;
      hidePeek();
      if (
        config.mode === 'select' &&
        root.contains(document.activeElement) &&
        (clearPendingAnchor() || clearAppliedRange())
      ) {
        event.preventDefault();
      }
    }, { signal });

    document.addEventListener('pointerdown', (event) => {
      if (!root.contains(event.target)) hidePeek();
    }, { signal });

    applyTabStop(active, false);

    // The grid is wider than a phone and scrolls inside its own container. Say
    // so: content fades out as it slides under the sticky gutter, and at an edge
    // with more beyond it.
    function updateOverflowCues() {
      // scrollWidth counts the reserved scrollbar gutter, so it overstates the
      // reachable end by the gutter width. The body's own width does not.
      const overflow = Math.max(0, body.offsetWidth - scroller.clientWidth);
      const hasLeft = scroller.scrollLeft > 1;
      root.classList.toggle('daygrid--scrolled', hasLeft);
      root.style.setProperty('--daygrid-scroll-left', `${scroller.scrollLeft}px`);
      root.classList.toggle('daygrid--more-right', scroller.scrollLeft < overflow - 1);
      // Only a host that caps the height scrolls this way.
      root.classList.toggle('daygrid--more-above', scroller.scrollTop > 1);
      root.classList.toggle('daygrid--more-below', scroller.scrollTop + scroller.clientHeight < scroller.scrollHeight - 1);
      earlierCue.hidden = !hasLeft;
    }
    // Keep a date anchor as layout changes. A fully visible year has no
    // scroll position to preserve; a manually browsed phone grid does.
    let viewedDay = options.viewed || targetDay;
    let layoutWidth = scroller.clientWidth;
    // Where the grid last scrolled itself. Against an end of the range the
    // anchor sits off-centre, so only a scroll away from here may move it.
    let placedLeft = null;
    const cells = Array.from(root.querySelectorAll(`[${DAY_ATTR}]`));
    function rememberViewedDate() {
      if (scroller.clientWidth !== layoutWidth) return;
      if (placedLeft === null || Math.abs(scroller.scrollLeft - placedLeft) >= 1) {
        placedLeft = null;
        if (body.offsetWidth - scroller.clientWidth > MIN_AUTOSCROLL_OVERFLOW) {
          const bounds = scroller.getBoundingClientRect();
          const center = bounds.left + bounds.width / 2;
          let nearest = null;
          let distance = Infinity;
          for (const cell of cells) {
            const rect = cell.getBoundingClientRect();
            const delta = Math.abs(rect.left + rect.width / 2 - center);
            if (delta < distance) { nearest = cell; distance = delta; }
          }
          if (nearest) viewedDay = nearest.getAttribute(DAY_ATTR);
        }
      }
      updateOverflowCues();
    }
    function restoreViewedDate() {
      if (signal.aborted) return;
      layoutWidth = scroller.clientWidth;
      const target = viewedDay ? root.querySelector(`[${DAY_ATTR}="${viewedDay}"]`) : null;
      const maxScroll = Math.max(0, scroller.scrollWidth - scroller.clientWidth);
      // A few pixels of overflow aren't worth a nudge, unless they cut off the day.
      if (target && (maxScroll > MIN_AUTOSCROLL_OVERFLOW
          || target.offsetLeft + target.clientWidth > scroller.clientWidth)) {
        const rawLeft = target.offsetLeft - scroller.clientWidth / 2 + target.clientWidth / 2;
        scroller.scrollLeft = clamp(rawLeft, 0, maxScroll);
        placedLeft = scroller.scrollLeft;
      }
      updateOverflowCues();
    }
    scroller.addEventListener('scroll', rememberViewedDate, { signal, passive: true });
    window.addEventListener('resize', restoreViewedDate, { signal });
    updateOverflowCues();
    requestAnimationFrame(() => {
      if (signal.aborted) return;
      // On a return to Year, WebKit can re-enable the grid's stylesheet a
      // frame late. Until then the columns are unstyled and scrollLeft is ignored.
      if (!options.viewed || window.getComputedStyle(scroller).overflowX !== 'visible') {
        restoreViewedDate();
        return;
      }
      const waiting = new AbortController();
      for (const type of ['wheel', 'pointerdown', 'keydown']) {
        scroller.addEventListener(type, () => waiting.abort(), { passive: true, signal: waiting.signal });
      }
      requestAnimationFrame(() => {
        if (!waiting.signal.aborted && !scroller.scrollLeft) restoreViewedDate();
        waiting.abort();
      });
    });

    stateByHost.set(host, { abort, viewed: () => viewedDay });
    return root;
  }

  // The day the grid on `host` is keeping in view, to give back as `viewed`:
  // the one it opened on until the owner scrolls, then the one mid-view.
  const viewed = (host) => stateByHost.get(host)?.viewed() || null;

  window.DayGrid = Object.freeze({ mount, legend, gate, viewed });
})();
