// SPDX-License-Identifier: AGPL-3.0-only
// Copyright (c) 2026 sol pbc

(function () {
  const DAY_RE = /^\d{8}$/;
  const APP_DAY_RE = /^\/app\/[a-z0-9_-]+\/(\d{8})\/?$/;
  const MS_PER_DAY = 24 * 60 * 60 * 1000;
  const WEEKDAYS = [
    window.JournalI18n.render('journal.window.date.weekdays.sunday'),
    window.JournalI18n.render('journal.window.date.weekdays.monday'),
    window.JournalI18n.render('journal.window.date.weekdays.tuesday'),
    window.JournalI18n.render('journal.window.date.weekdays.wednesday'),
    window.JournalI18n.render('journal.window.date.weekdays.thursday'),
    window.JournalI18n.render('journal.window.date.weekdays.friday'),
    window.JournalI18n.render('journal.window.date.weekdays.saturday')
  ];
  const WEEKDAYS_SHORT = [
    window.JournalI18n.render('journal.window.date.weekdays.short.sun'),
    window.JournalI18n.render('journal.window.date.weekdays.short.mon'),
    window.JournalI18n.render('journal.window.date.weekdays.short.tue'),
    window.JournalI18n.render('journal.window.date.weekdays.short.wed'),
    window.JournalI18n.render('journal.window.date.weekdays.short.thu'),
    window.JournalI18n.render('journal.window.date.weekdays.short.fri'),
    window.JournalI18n.render('journal.window.date.weekdays.short.sat')
  ];
  const WEEKDAYS_NARROW = [
    window.JournalI18n.render('journal.window.transcripts.date.narrow.sunday'),
    window.JournalI18n.render('journal.window.transcripts.date.narrow.monday'),
    window.JournalI18n.render('journal.window.transcripts.date.narrow.tuesday'),
    window.JournalI18n.render('journal.window.transcripts.date.narrow.wednesday'),
    window.JournalI18n.render('journal.window.transcripts.date.narrow.thursday'),
    window.JournalI18n.render('journal.window.transcripts.date.narrow.friday'),
    window.JournalI18n.render('journal.window.transcripts.date.narrow.saturday')
  ];
  const MONTHS = [
    window.JournalI18n.render('journal.window.shared.date.nav.months.label.january'),
    window.JournalI18n.render('journal.window.shared.date.nav.months.label.february'),
    window.JournalI18n.render('journal.window.shared.date.nav.months.label.march'),
    window.JournalI18n.render('journal.window.shared.date.nav.months.label.april'),
    window.JournalI18n.render('journal.window.shared.date.nav.months.label.may'),
    window.JournalI18n.render('journal.window.shared.date.nav.months.label.june'),
    window.JournalI18n.render('journal.window.shared.date.nav.months.label.july'),
    window.JournalI18n.render('journal.window.shared.date.nav.months.label.august'),
    window.JournalI18n.render('journal.window.shared.date.nav.months.label.september'),
    window.JournalI18n.render('journal.window.shared.date.nav.months.label.october'),
    window.JournalI18n.render('journal.window.shared.date.nav.months.label.november'),
    window.JournalI18n.render('journal.window.shared.date.nav.months.label.december')
  ];
  const MONTHS_SHORT = [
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

  // While an index says it is still counting, re-read it on these delays and
  // then stop: a wait has an end, and a `change` envelope still wakes the view.
  const FRESHNESS_REREAD_DELAYS_MS = [2000, 4000, 8000, 16000, 30000, 30000, 30000];
  const CHANGE_SETTLE_MS = 500;

  const CALENDAR_ICON =
    '<svg class="date-nav-content__icon" viewBox="0 0 24 24" fill="none" stroke="currentColor" stroke-width="1.8" stroke-linecap="round" stroke-linejoin="round" aria-hidden="true">' +
    '<rect x="3" y="5" width="18" height="16" rx="3"></rect><path d="M3 10h18M8 3v4M16 3v4"></path></svg>';

  let mountAbort = null;
  let freshnessTimer = null;
  let freshnessRereads = 0;
  let changeSettleTimer = null;
  let scopedMount = null;
  let parsedDayInitialized = false;

  const state = {
    appName: null,
    config: null,
    day: null,
    host: null,
    root: null,
    heading: null,
    trigger: null,
    warning: null,
    popover: null,
    grid: null,
    title: null,
    prev: null,
    next: null,
    panelPrev: null,
    panelNext: null,
    open: false,
    zoom: 'days',
    month: null,
    year: null,
    coverage: null,
    months: {},
    indexLoaded: false,
    indexInflight: null,
    indexError: null,
    freshness: null,
    monthCache: new Map(),
    monthInflight: new Map(),
    monthError: new Map(),
    warningVisible: false,
    facet: null,
    currentMax: 0,
    fetchGeneration: 0,
    focusOwed: null
  };

  function parseDayString(value) {
    if (!DAY_RE.test(String(value || ''))) return null;
    const text = String(value);
    const year = Number(text.slice(0, 4));
    const month = Number(text.slice(4, 6));
    const day = Number(text.slice(6, 8));
    const date = new Date(year, month - 1, day);
    if (
      date.getFullYear() !== year ||
      date.getMonth() !== month - 1 ||
      date.getDate() !== day
    ) {
      return null;
    }
    return text;
  }

  function parseDayFromPath(pathname) {
    const match = String(pathname || '').match(APP_DAY_RE);
    return match ? parseDayString(match[1]) : null;
  }

  function DateNavDay() {
    if (parsedDayInitialized) return state.day;
    return parseDayFromPath(window.location.pathname);
  }

  function dateFromDay(day) {
    const normalized = parseDayString(day);
    if (!normalized) return null;
    return new Date(
      Number(normalized.slice(0, 4)),
      Number(normalized.slice(4, 6)) - 1,
      Number(normalized.slice(6, 8))
    );
  }

  function currentNow() {
    return window.JournalClock ? window.JournalClock.now() : new Date();
  }

  function nowDayKey(now) {
    if (!now) {
      return window.JournalClock ? window.JournalClock.today() : dayString(new Date());
    }
    if (typeof now === 'string' && DAY_RE.test(now)) return now;
    if (window.JournalClock) {
      return window.JournalClock.dayKey(now);
    }
    return dayString(now instanceof Date ? now : new Date(now));
  }

  function dayDelta(day, now) {
    const target = dateFromDay(day);
    if (!target) return null;
    const baseKey = nowDayKey(now);
    const baseDate = dateFromDay(baseKey);
    if (!baseDate) return null;
    return Math.round((target.getTime() - baseDate.getTime()) / MS_PER_DAY);
  }

  function dayString(date) {
    return (
      String(date.getFullYear()) +
      String(date.getMonth() + 1).padStart(2, '0') +
      String(date.getDate()).padStart(2, '0')
    );
  }

  // A month key from a Date built out of a day or month key (a calendar
  // date, not an instant), so it is read with the same local getters that
  // built it and never shifted into the journal's zone.
  function monthString(date) {
    return (
      String(date.getFullYear()) +
      String(date.getMonth() + 1).padStart(2, '0')
    );
  }

  // The journal's current month and year, from its today. `now` may be an
  // instant or a day key.
  function nowMonthKey(now) {
    return nowDayKey(now).slice(0, 6);
  }

  function nowYear(now) {
    return Number(nowDayKey(now).slice(0, 4));
  }

  function addDays(day, delta) {
    const date = dateFromDay(day);
    if (!date) return null;
    date.setDate(date.getDate() + delta);
    return dayString(date);
  }

  function leafZoom() {
    return state.config?.step === 'week' ? 'weeks' : 'days';
  }

  function isWeekStep() {
    return state.config?.step === 'week';
  }

  function sundayOf(day) {
    const date = dateFromDay(day);
    return date ? addDays(day, -date.getDay()) : null;
  }

  function stepDay(day, delta, config) {
    return addDays(day, delta * (config?.step === 'week' ? 7 : 1));
  }

  function addMonths(month, delta) {
    if (!/^\d{6}$/.test(String(month || ''))) return null;
    const date = new Date(Number(month.slice(0, 4)), Number(month.slice(4, 6)) - 1, 1);
    date.setMonth(date.getMonth() + delta);
    return monthString(date);
  }

  function headingLabel(day, now) {
    const activeNow = now !== undefined ? now : currentNow();
    const target = dateFromDay(day);
    if (!target) return '';
    const delta = dayDelta(day, activeNow);
    if (delta === 0) return window.JournalI18n.render('journal.window.date.today');
    if (delta === -1) return window.JournalI18n.render('journal.window.date.yesterday');
    if (delta === 1) return window.JournalI18n.render('journal.window.date.tomorrow');
    // Within the week a day is its bare weekday, as every view says it.
    if (delta >= -6 && delta <= -2) return WEEKDAYS[target.getDay()];
    return dateLabel(day, activeNow);
  }

  // Always a date ("Tuesday, July 14"), for a sentence that "today" or a bare
  // weekday would break.
  function dateLabel(day, now) {
    const activeNow = now !== undefined ? now : currentNow();
    const target = dateFromDay(day);
    if (!target) return '';
    const otherYear = target.getFullYear() !== nowYear(activeNow);
    const local = window.JournalI18n.formatDate(target, {
      weekday: 'long', month: 'long', day: 'numeric', year: otherYear ? 'numeric' : undefined,
    });
    if (local) return local;
    let label = `${WEEKDAYS[target.getDay()]}, ${MONTHS[target.getMonth()]} ${target.getDate()}`;
    if (otherYear) {
      label += `, ${target.getFullYear()}`;
    }
    return label;
  }

  function controlLabel(day, now, compact = false) {
    const activeNow = now !== undefined ? now : currentNow();
    const target = dateFromDay(day);
    if (!target) return '';
    const otherYear = target.getFullYear() !== nowYear(activeNow);
    const local = window.JournalI18n.formatDate(target, {
      month: 'short', day: 'numeric',
      ...(compact ? {} : { weekday: 'short', year: otherYear ? 'numeric' : undefined }),
    });
    if (local) return local;
    const date = `${MONTHS_SHORT[target.getMonth()]} ${target.getDate()}`;
    if (compact) return date;
    let label = `${WEEKDAYS_SHORT[target.getDay()]}, ${date}`;
    if (otherYear) {
      label += ` '${String(target.getFullYear()).slice(-2)}`;
    }
    return label;
  }

  function weekControlLabel(day, now) {
    const activeNow = now !== undefined ? now : currentNow();
    const target = dateFromDay(day);
    if (!target) return '';
    let label = window.JournalI18n.render('journal.window.shared.date.nav.week.headline.month.day', [['month', String(MONTHS_SHORT[target.getMonth()])], ['day', String(target.getDate())]]);
    if (target.getFullYear() !== nowYear(activeNow)) {
      label += ` '${String(target.getFullYear()).slice(-2)}`;
    }
    return label;
  }

  function weekHeadingLabel(day, now) {
    const activeNow = now !== undefined ? now : currentNow();
    const target = dateFromDay(day);
    if (!target) return '';
    const normalized = dayString(target);
    const thisSunday = sundayOf(nowDayKey(activeNow));
    const lastSunday = thisSunday ? addDays(thisSunday, -7) : null;
    if (normalized === thisSunday) return window.JournalI18n.render('journal.window.shared.date.nav.week.current');
    if (normalized === lastSunday) return window.JournalI18n.render('journal.window.shared.date.nav.week.previous');
    let label = window.JournalI18n.render('journal.window.shared.date.nav.week.headline.month.day', [['month', String(MONTHS_SHORT[target.getMonth()])], ['day', String(target.getDate())]]);
    if (target.getFullYear() !== nowYear(activeNow)) {
      label += `, ${target.getFullYear()}`;
    }
    return label;
  }

  function countLabel(count, unit) {
    const normalized = coerceCount(count);
    const noun = unit || {};
    if (normalized <= 0) return noun.none || '';
    if (noun.holdsMessage) return window.JournalI18n.render(noun.holdsMessage);
    if (noun.countMessage) {
      return window.JournalI18n.render(noun.countMessage, [
        ['quantity', window.JournalI18n.cardinalQuantity(normalized)], ['count', String(normalized)]
      ]);
    }
    // An unregistered calendar can still provide its own labels.
    return normalized === 1 ? `1 ${noun.one}` : `${normalized} ${noun.other}`;
  }

  function coerceCount(value) {
    if (value == null) return 0;
    if (typeof value === 'number') return Number.isFinite(value) ? value : 0;
    if (typeof value === 'object' && !Array.isArray(value)) {
      return Object.values(value).reduce((total, item) => {
        const numeric = Number(item);
        return total + (Number.isFinite(numeric) ? numeric : 0);
      }, 0);
    }
    return 0;
  }

  function heatIntensity(value, max) {
    const numeric = coerceCount(value);
    const maximum = coerceCount(max);
    if (numeric <= 0 || maximum <= 0) return 0;
    return 0.15 + 0.85 * (Math.log1p(numeric) / Math.log1p(maximum));
  }

  function yearTotals(months) {
    const totals = {};
    Object.entries(months || {}).forEach(([month, value]) => {
      if (!/^\d{6}$/.test(month)) return;
      const year = month.slice(0, 4);
      totals[year] = (totals[year] || 0) + coerceCount(value);
    });
    return totals;
  }

  function openingMonth(indexPayload, now) {
    const activeNow = now !== undefined ? now : currentNow();
    const end = indexPayload?.coverage?.end;
    const thisMonth = nowMonthKey(activeNow);
    if (parseDayString(end) && end.slice(0, 6) < thisMonth) return end.slice(0, 6);
    return thisMonth;
  }

  function logDateNavError(error, context) {
    if (window.logError) {
      window.logError(error, context);
      return;
    }
    if (window.console && typeof window.console.error === 'function') {
      window.console.error(error, context);
    }
  }

  function apiBase() {
    if (state.appName === 'memories') return '/app/transcripts/';
    return `/app/${state.appName || 'transcripts'}/`;
  }

  function indexPayload() {
    return { coverage: state.coverage, months: state.months };
  }

  function normalizeIndexPayload(payload) {
    return {
      coverage: payload?.coverage || null,
      months: payload?.months || {},
      freshness: payload?.freshness || null
    };
  }

  async function fetchIndex(force = false) {
    if (state.indexInflight) return state.indexInflight;
    if (!force && state.indexLoaded) {
      return { data: indexPayload(), error: state.indexError };
    }

    const gen = state.fetchGeneration;
    const keepSearch = Boolean(state.host && state.host.hasAttribute('data-date-nav-keep-search'));
    const search = keepSearch && window.location.search ? window.location.search : '';

    state.indexInflight = (async () => {
      try {
        const payload = normalizeIndexPayload(
          await window.apiJson(`${apiBase()}api/index${search}`)
        );
        if (gen !== state.fetchGeneration) {
          return { data: null, error: null };
        }
        state.coverage = payload.coverage;
        state.months = payload.months;
        state.freshness = payload.freshness;
        state.indexLoaded = true;
        state.indexError = null;
        state.warningVisible = false;
        updateLabels();
        syncIndexFreshness();
        return { data: payload, error: null };
      } catch (error) {
        if (gen !== state.fetchGeneration) {
          return { data: null, error: null };
        }
        state.indexError = error;
        state.warningVisible = true;
        updateLabels();
        syncIndexFreshness();
        logDateNavError(error, {
          context: 'date-nav:index',
          url: `${apiBase()}api/index${search}`
        });
        return {
          data: state.indexLoaded ? indexPayload() : null,
          error
        };
      } finally {
        if (gen === state.fetchGeneration) {
          state.indexInflight = null;
        }
      }
    })();
    return state.indexInflight;
  }

  async function fetchMonth(month, force = false) {
    if (!/^\d{6}$/.test(String(month || ''))) {
      return { data: {}, error: null };
    }
    if (state.monthInflight.has(month)) return state.monthInflight.get(month);
    if (!force && state.monthCache.has(month)) return state.monthCache.get(month);

    const gen = state.fetchGeneration;
    const keepSearch = Boolean(state.host && state.host.hasAttribute('data-date-nav-keep-search'));
    const search = keepSearch && window.location.search ? window.location.search : '';

    const request = (async () => {
      try {
        const data = await window.apiJson(`${apiBase()}api/stats/${month}${search}`);
        if (gen !== state.fetchGeneration) {
          return { data: {}, error: null };
        }
        const result = { data: data || {}, error: null };
        state.monthCache.set(month, result);
        state.monthError.delete(month);
        state.warningVisible = false;
        updateLabels();
        return result;
      } catch (error) {
        if (gen !== state.fetchGeneration) {
          return { data: {}, error: null };
        }
        state.monthError.set(month, error);
        state.warningVisible = true;
        updateLabels();
        const stale = state.monthCache.get(month) || null;
        return { data: stale ? stale.data : {}, error };
      } finally {
        if (gen === state.fetchGeneration) {
          state.monthInflight.delete(month);
        }
      }
    })();
    state.monthInflight.set(month, request);
    return request;
  }

  function refresh(options = {}) {
    const lazy = Boolean(options && options.lazy);
    state.fetchGeneration += 1;
    state.monthCache.clear();
    state.monthError.clear();
    state.indexLoaded = false;
    state.indexError = null;
    state.indexInflight = null;
    state.monthInflight.clear();

    if (lazy && !state.open) {
      updateLabels();
      return Promise.resolve();
    }

    const indexPromise = fetchIndex(true);
    let monthPromise = null;
    if (state.month) {
      monthPromise = fetchMonth(state.month, true);
      if (state.open) {
        prefetchAdjacentMonths(state.month);
      }
    }
    updateLabels();
    if (state.open) {
      renderPanel();
    }
    return Promise.all([indexPromise, monthPromise]).then(() => {
      updateLabels();
      if (state.open) {
        renderPanel();
      }
    });
  }

  function clearFreshnessTimers() {
    if (freshnessTimer !== null) window.clearTimeout(freshnessTimer);
    if (changeSettleTimer !== null) window.clearTimeout(changeSettleTimer);
    freshnessTimer = null;
    changeSettleTimer = null;
    freshnessRereads = 0;
  }

  function freshnessNote() {
    const freshness = state.freshness;
    if (!freshness || freshness.complete !== false) return '';
    if (freshness.behind > 0) return window.JournalI18n.render('journal.window.shared.date.nav.days.counting');
    if (freshness.failed > 0) {
      return window.JournalI18n.render('journal.window.shared.date.nav.index.failed.day.count', [['quantity', window.JournalI18n.cardinalQuantity(freshness.failed)], ['count', String(freshness.failed)]]);
    }
    // Not complete with nothing counted: the journal couldn't be read at all.
    return window.JournalI18n.render('journal.window.shared.date.nav.window.explanation.couldn.t.load.which.months.have');
  }

  // Only an index that answers with `freshness` takes part, so every other
  // date-nav view keeps its single read.
  function syncIndexFreshness() {
    if (state.freshnessNode) {
      const note = freshnessNote();
      state.freshnessNode.textContent = note;
      state.freshnessNode.hidden = !note;
    }
    if (freshnessTimer !== null) window.clearTimeout(freshnessTimer);
    freshnessTimer = null;
    // Failed days retry on the server and announce themselves; anything else
    // that isn't complete has only this timer to get it unstuck.
    if (!(state.freshness?.complete === false && !(state.freshness.behind === 0 && state.freshness.failed > 0))) {
      freshnessRereads = 0;
      return;
    }
    if (freshnessRereads >= FRESHNESS_REREAD_DELAYS_MS.length) return;
    freshnessTimer = window.setTimeout(() => {
      freshnessTimer = null;
      rereadCalendar();
    }, FRESHNESS_REREAD_DELAYS_MS[freshnessRereads]);
    freshnessRereads += 1;
  }

  function calendarSnapshot() {
    return JSON.stringify([state.coverage, state.months, state.monthCache.get(state.month)?.data]);
  }

  // A quiet re-read: what's on screen stays until the new answer arrives, and
  // the panel redraws, keeping keyboard focus, only if the answer differs.
  async function rereadCalendar() {
    const signal = mountAbort?.signal;
    if (!signal) return;
    if (state.indexInflight) await state.indexInflight;
    if (signal.aborted) return;
    const before = calendarSnapshot();
    const keepMonth = state.monthCache.has(state.month) ? state.month : null;
    Array.from(state.monthCache.keys()).forEach((month) => {
      if (month !== keepMonth) state.monthCache.delete(month);
    });
    await Promise.all([fetchIndex(true), keepMonth ? fetchMonth(keepMonth, true) : null]);
    if (signal.aborted || calendarSnapshot() === before) return;
    updateLabels();
    if (!state.open) return;
    renderPanel();
  }

  function settleThenReread() {
    if (!state.freshness) return;
    freshnessRereads = 0;
    if (changeSettleTimer !== null) window.clearTimeout(changeSettleTimer);
    changeSettleTimer = window.setTimeout(() => {
      changeSettleTimer = null;
      rereadCalendar();
    }, CHANGE_SETTLE_MS);
  }

  function handleChangeEnvelope(msg) {
    if (msg?.kind === 'day' || (msg?.kind === 'system' && msg?.key === 'calendar')) settleThenReread();
  }

  function listenForCalendarChanges(signal) {
    if (!window.appEvents) return;
    const stopChange = window.appEvents.listen('change', handleChangeEnvelope);
    signal.addEventListener('abort', stopChange, { once: true });
    if (!window.appEvents.onConnectionState) return;
    // A change can be missed across a reconnect or a bus gap.
    const stopConnection = window.appEvents.onConnectionState(({ connected }) => {
      if (connected) settleThenReread();
    });
    signal.addEventListener('abort', stopConnection, { once: true });
  }

  function prefetchAdjacentMonths(month) {
    const previous = addMonths(month, -1);
    const next = addMonths(month, 1);
    if (previous) fetchMonth(previous).catch(() => {});
    const todayMonth = (window.JournalClock ? window.JournalClock.today() : dayString(new Date())).slice(0, 6);
    if (next && (allowFutureDates() || !/^\d{6}$/.test(todayMonth) || next <= todayMonth)) {
      fetchMonth(next).catch(() => {});
    }
  }

  function getApp(shell, appName) {
    const apps = shell?.apps || window.solShellData?.apps || [];
    return apps.find((app) => app.name === appName) || null;
  }

  const calendarCountMessages = new Map([
    ['activities', 'journal.window.view.activities.date.count'],
    ['body', 'journal.window.view.body.date.count'],
    ['map', 'journal.window.view.map.date.count'],
    ['speakers', 'journal.window.view.speakers.date.count'],
    ['transcripts', 'journal.window.view.transcripts.date.count'],
  ]);

  // The day counts Memories shades its calendar by are of stretches, not of the
  // entries it lists, so a day says that it has entries and not how many.
  function selectedUnit() {
    return { ...state.config?.unit, countMessage: calendarCountMessages.get(state.appName),
      holdsMessage: state.appName === 'memories' ? 'journal.window.view.memories.date.holds' : null };
  }

  function allowFutureDates() {
    return Boolean(state.config?.allow_future);
  }

  function isFutureDay(day, now) {
    const activeNow = now !== undefined ? now : currentNow();
    const delta = dayDelta(day, activeNow);
    return delta !== null && delta > 0;
  }

  function isSelectableFutureDay(day, config = {}, now) {
    const activeNow = now !== undefined ? now : currentNow();
    return Boolean(config?.allow_future) && isFutureDay(day, activeNow);
  }

  function isSelectableFutureMonth(month, now) {
    const activeNow = now !== undefined ? now : currentNow();
    if (!/^\d{6}$/.test(String(month || ''))) return false;
    return compareMonth(month, nowMonthKey(activeNow)) >= 0;
  }

  function isSelectableFutureYear(year, now) {
    const activeNow = now !== undefined ? now : currentNow();
    return Number(year) >= nowYear(activeNow);
  }

  function resetMountState() {
    if (mountAbort) mountAbort.abort();
    mountAbort = null;
    clearFreshnessTimers();
    state.appName = null;
    state.config = null;
    state.day = null;
    state.host = null;
    state.root = null;
    state.heading = null;
    state.trigger = null;
    state.warning = null;
    state.popover = null;
    state.grid = null;
    state.title = null;
    state.prev = null;
    state.next = null;
    state.panelPrev = null;
    state.panelNext = null;
    state.open = false;
    state.zoom = 'days';
    state.month = null;
    state.year = null;
    state.coverage = null;
    state.months = {};
    state.indexLoaded = false;
    state.indexInflight = null;
    state.indexError = null;
    state.freshness = null;
    state.freshnessNode = null;
    state.monthCache = new Map();
    state.monthInflight = new Map();
    state.monthError = new Map();
    state.warningVisible = false;
    state.facet = null;
    state.currentMax = 0;
    state.focusOwed = null;
    if (state.host && state.host.refresh) {
      delete state.host.refresh;
    }
    state.fetchGeneration = 0;
    parsedDayInitialized = false;
  }

  function renderShell() {
    const previous = window.JournalI18n.renderHtml(isWeekStep()
      ? 'journal.window.transcripts.date.previous.week' : 'journal.window.shared.date.nav.accessible.name.previous.day');
    const next = window.JournalI18n.renderHtml(isWeekStep()
      ? 'journal.window.transcripts.date.next.week' : 'journal.window.shared.date.nav.accessible.name.next.day');
    state.host.innerHTML =
      '<div class="date-nav-content" data-date-nav-root>' +
      '<div class="date-nav-content__bar">' +
      `<button class="date-nav-content__arrow" type="button" data-date-nav-prev aria-label="${previous}">‹</button>` +
      '<button class="date-nav-content__trigger" type="button" data-date-nav-trigger aria-haspopup="grid" aria-expanded="false">' +
      '<span data-date-nav-label></span>' +
      CALENDAR_ICON +
      '<span class="date-nav-content__warning" data-date-nav-warning aria-hidden="true" hidden>!</span>' +
      '</button>' +
      `<button class="date-nav-content__arrow" type="button" data-date-nav-next aria-label="${next}">›</button>` +
      '</div>' +
      // A named group: as a dialog, TalkBack reads out the whole month on opening.
      '<div class="date-nav-content__popover" data-date-nav-popover role="group" hidden>' +
      '<div class="date-nav-content__panelbar">' +
      `<button class="date-nav-content__panel-arrow" type="button" data-date-nav-panel-prev aria-label="${window.JournalI18n.renderHtml('journal.window.shared.date.nav.accessible.name.previous')}">‹</button>` +
      // Named by the month it shows; what a press does is its description.
      '<button class="date-nav-content__panel-title" type="button" data-date-nav-title aria-describedby="date-nav-title-hint"></button>' +
      `<button class="date-nav-content__today" type="button" data-date-nav-today aria-label="${window.JournalI18n.renderHtml('journal.window.shared.date.nav.accessible.name.go.to.today')}">` +
      `<span class="date-nav-content__today-full">${window.JournalI18n.renderHtml('journal.window.shared.date.nav.visible.text.today')}</span>` +
      `<span class="date-nav-content__today-short" aria-hidden="true">${window.JournalI18n.renderHtml('journal.window.transcripts.date.today.narrow')}</span>` +
      '</button>' +
      `<button class="date-nav-content__panel-arrow" type="button" data-date-nav-panel-next aria-label="${window.JournalI18n.renderHtml('journal.window.shared.date.nav.accessible.name.next')}">›</button>` +
      '</div>' +
      '<div class="date-nav-content__grid" data-date-nav-grid role="grid"></div>' +
      '<div class="date-nav-content__freshness" data-date-nav-freshness role="status" hidden></div>' +
      `<span id="date-nav-title-hint" hidden>${window.JournalI18n.renderHtml('journal.window.shared.date.nav.accessible.name.change.date.level')}</span>` +
      '</div>' +
      '</div>';

    state.root = state.host.querySelector('[data-date-nav-root]');
    state.trigger = state.host.querySelector('[data-date-nav-trigger]');
    state.warning = state.host.querySelector('[data-date-nav-warning]');
    state.popover = state.host.querySelector('[data-date-nav-popover]');
    state.grid = state.host.querySelector('[data-date-nav-grid]');
    state.freshnessNode = state.host.querySelector('[data-date-nav-freshness]');
    state.title = state.host.querySelector('[data-date-nav-title]');
    state.prev = state.host.querySelector('[data-date-nav-prev]');
    state.next = state.host.querySelector('[data-date-nav-next]');
    state.panelPrev = state.host.querySelector('[data-date-nav-panel-prev]');
    state.panelNext = state.host.querySelector('[data-date-nav-panel-next]');
    updateLabels();
  }

  function updateLabels() {
    const dayless = !state.day;
    if (state.root) state.root.classList.toggle('date-nav-content--dayless', dayless);
    if (state.prev) state.prev.hidden = dayless;
    if (state.next) state.next.hidden = dayless;
    if (state.heading) {
      const heading = state.day ? (isWeekStep() ? weekHeadingLabel(state.day) : headingLabel(state.day)) : '';
      state.heading.hidden = !heading;
      if (heading) {
        let textNode = null;
        for (let i = 0; i < state.heading.childNodes.length; i++) {
          if (state.heading.childNodes[i].nodeType === 3 /* Node.TEXT_NODE */) {
            textNode = state.heading.childNodes[i];
            break;
          }
        }
        if (!textNode) {
          textNode = document.createTextNode(heading);
          state.heading.insertBefore(textNode, state.heading.firstChild);
        } else {
          textNode.nodeValue = heading;
        }
        if (window.JournalClock) {
          // A view that shows the date only here hides its heading, and the
          // note still has to be seen.
          const hidden = state.heading.classList.contains('visually-hidden');
          window.JournalClock.placeNote(state.heading, { inside: !hidden });
        }
      } else {
        state.heading.textContent = '';
      }
    }
    const label = state.host?.querySelector('[data-date-nav-label]');
    if (label) {
      label.textContent = dayless
        ? window.JournalI18n.render('journal.window.shared.date.nav.visible.text.pick.a.day')
        : isWeekStep()
        ? weekControlLabel(state.day)
        : controlLabel(state.day);
    }
    if (state.warning) state.warning.hidden = !state.warningVisible;
    if (state.trigger) {
      state.trigger.setAttribute('aria-expanded', String(state.open));
      state.trigger.classList.toggle('date-nav-content__trigger--warning', state.warningVisible);
    }
    updateArrowState();
  }

  function compareDay(left, right) {
    if (!left || !right) return 0;
    return left.localeCompare(right);
  }

  function compareMonth(left, right) {
    if (!left || !right) return 0;
    return left.localeCompare(right);
  }

  // A record can carry a date that hasn't come yet, so coverage alone would
  // open a tomorrow with nothing in it. Unless a view plans ahead, it ends today.
  function lastDay() {
    const today = nowDayKey(currentNow());
    if (allowFutureDates()) return state.coverage?.end || today;
    return state.coverage && state.coverage.end < today ? state.coverage.end : today;
  }

  function canNavigateDay(delta) {
    if (!state.day) return false;
    // Recording coverage is a hint. Photos and locations can exist outside it.
    if (state.appName === 'memories') return delta < 0 || state.day < nowDayKey(currentNow());
    if (delta < 0) {
      if (!state.coverage) return false;
      return compareDay(state.day, state.coverage.start) > 0;
    }
    if (delta > 0) {
      if (allowFutureDates()) return true;
      if (!state.coverage) return false;
      return compareDay(stepDay(state.day, delta, state.config), lastDay()) <= 0;
    }
    return false;
  }

  function canNavigatePanel(delta) {
    if (state.appName === 'memories' && state.zoom !== 'years') {
      if (delta < 0) return true;
      return state.zoom === 'days' ? state.month < nowMonthKey(currentNow()) : state.year < nowYear(currentNow());
    }
    if (state.zoom === 'days' || state.zoom === 'weeks') {
      if (delta > 0 && allowFutureDates()) return true;
      if (!state.coverage) return false;
      const startMonth = state.coverage.start.slice(0, 6);
      const endMonth = lastDay().slice(0, 6);
      if (delta < 0) return compareMonth(state.month, startMonth) > 0;
      if (delta > 0) return compareMonth(state.month, endMonth) < 0;
    }
    if (state.zoom === 'months') {
      if (delta > 0 && allowFutureDates()) return true;
      if (!state.coverage) return false;
      const startYear = Number(state.coverage.start.slice(0, 4));
      const endYear = Number(lastDay().slice(0, 4));
      if (delta < 0) return state.year > startYear;
      if (delta > 0) return state.year < endYear;
    }
    return false;
  }

  // A button turned off while it has focus drops focus to the page. So an
  // arrow about to be turned off first hands its focus to the button between
  // the arrows, which names where the step landed and doesn't step back on a
  // second press; to the other arrow only when that button can't take it.
  function setArrows(prev, next, prevOff, nextOff, middle) {
    const held = document.activeElement;
    const losing = held === prev ? prevOff : held === next ? nextOff : false;
    if (losing && !held.disabled) {
      const other = held === prev ? next : prev;
      const otherOff = held === prev ? nextOff : prevOff;
      const to = middle && !middle.disabled && !middle.hidden ? middle : otherOff ? null : other;
      if (to) to.focus({ preventScroll: true });
    }
    prev.disabled = prevOff;
    next.disabled = nextOff;
  }

  function updateArrowState() {
    if (!state.prev || !state.next) return;
    const usePanel = state.open;
    setArrows(
      state.prev,
      state.next,
      usePanel ? !canNavigatePanel(-1) : !canNavigateDay(-1),
      usePanel ? !canNavigatePanel(1) : !canNavigateDay(1),
      state.trigger
    );
    if (state.panelPrev && state.panelNext) {
      setArrows(state.panelPrev, state.panelNext, !canNavigatePanel(-1), !canNavigatePanel(1), state.title);
    }
  }

  // The arrows keep where the owner is in the day. A day picked from the
  // calendar is a date alone, so it drops what `data-date-nav-window` names.
  function daySearch(picked) {
    const keepSearch = Boolean(state.host && state.host.hasAttribute('data-date-nav-keep-search'));
    const search = keepSearch && window.location.search ? window.location.search : '';
    const names = picked && search && state.host.getAttribute('data-date-nav-window');
    if (!names) return search;
    const params = new URLSearchParams(search);
    let dropped = false;
    for (const name of names.split(' ')) {
      dropped ||= params.has(name);
      params.delete(name);
    }
    if (!dropped) return search;
    const left = params.toString();
    return left && `?${left}`;
  }

  function navigateTo(day, picked = false) {
    const normalized = parseDayString(day);
    if (!normalized || !state.appName) return;
    const search = daySearch(picked);
    const href = `/app/${state.appName}/${normalized}${search}`;
    // A view that takes a new day in place does so inside the page; every
    // other view loads the day's page.
    if (window.solRouter?.navigate?.(href)) return;
    window.location.href = href;
  }

  // Says something to a screen reader through the shell's polite region.
  function announce(text) {
    const region = document.getElementById('view-announcer');
    if (!region || !text) return;
    region.textContent = '';
    window.setTimeout(() => {
      region.textContent = text;
    }, 50);
  }

  // The view moved to another day in place. The heading, the label and the
  // arrows follow it; the calendar it already read stays.
  function setDay(day) {
    const normalized = parseDayString(day);
    if (!normalized || !state.config) return;
    const before = state.day;
    state.day = isWeekStep() ? (sundayOf(normalized) || normalized) : normalized;
    state.month = state.day.slice(0, 6);
    state.year = Number(state.month.slice(0, 4));
    // A day picked in the calendar closes it, and focus goes back to the date
    // button rather than to nowhere.
    const held = state.open && state.popover?.contains(document.activeElement);
    if (state.open) hidePanel({ restoreFocus: false });
    updateLabels();
    if (held) state.trigger?.focus({ preventScroll: true });
    // The page changed in place, so nothing else says which day it shows now.
    if (before && before !== state.day) {
      announce(isWeekStep() ? weekHeadingLabel(state.day) : dateLabel(state.day));
    }
  }

  function navigateDay(delta) {
    if (!canNavigateDay(delta)) return;
    const nextDay = stepDay(state.day, delta, state.config);
    if (nextDay) navigateTo(nextDay);
  }

  function movePanel(delta) {
    if (!canNavigatePanel(delta)) return;
    if (state.zoom === 'days' || state.zoom === 'weeks') {
      state.month = addMonths(state.month, delta);
      state.year = Number(state.month.slice(0, 4));
    } else if (state.zoom === 'months') {
      state.year += delta;
      state.month = `${state.year}${String(Number(state.month.slice(4, 6))).padStart(2, '0')}`;
    }
    renderPanel();
    // Focus stays on the arrow, so say where it landed.
    if (state.open && document.activeElement !== state.title) announce(titleLabel());
  }

  function showPanel() {
    state.open = true;
    state.zoom = leafZoom();
    fetchIndex().then((result) => {
      const payload = result.data || indexPayload();
      state.month = state.day ? state.day.slice(0, 6) : openingMonth(payload);
      state.year = Number(state.month.slice(0, 4));
      renderPanel();
      focusInitialCell();
    });
    renderPanel();
  }

  function hidePanel({ restoreFocus = true } = {}) {
    state.open = false;
    state.focusOwed = null;
    renderPanel();
    if (restoreFocus && state.trigger) state.trigger.focus();
  }

  function togglePanel() {
    if (state.open) hidePanel();
    else showPanel();
  }

  function titleLabel() {
    if (state.zoom === 'years') return window.JournalI18n.render('journal.window.transcripts.date.years');
    if (state.zoom === 'months') return String(state.year);
    return monthLabel(state.month);
  }

  function monthLabel(month) {
    const date = new Date(Number(month.slice(0, 4)), Number(month.slice(4, 6)) - 1, 1);
    return window.JournalI18n.formatDate(date, { month: 'long', year: 'numeric' })
      || `${MONTHS[date.getMonth()]} ${date.getFullYear()}`;
  }

  function maxPositive(values) {
    return values.reduce((max, value) => Math.max(max, coerceCount(value)), 0);
  }

  function clearGrid() {
    state.grid.innerHTML = '';
  }

  // The grid is honest about not knowing yet: while a month's counts or the
  // coverage index are still loading it says so, and a failed read offers a
  // retry — never a month of disabled days that reads as "nothing here".
  function renderGridNote(text, retry) {
    clearGrid();
    state.grid.className = 'date-nav-content__grid date-nav-content__grid--note';
    delete state.grid.dataset.cols;
    const note = document.createElement('div');
    note.className = 'date-nav-content__note';
    note.setAttribute('role', 'status');
    note.textContent = text;
    state.grid.appendChild(note);
    if (retry) {
      const button = document.createElement('button');
      button.type = 'button';
      button.className = 'date-nav-content__retry';
      button.textContent = window.JournalI18n.render('journal.window.shared.date.nav.visible.text.try.again');
      button.addEventListener('click', retry);
      state.grid.appendChild(button);
    }
  }

  function renderIndexPending() {
    if (state.indexLoaded) return false;
    if (state.indexInflight) {
      renderGridNote(window.JournalI18n.render('journal.window.shared.date.nav.months.loading'));
      state.indexInflight.then(() => {
        if (state.open) renderPanel();
      });
      return true;
    }
    if (state.indexError) {
      renderGridNote(window.JournalI18n.render('journal.window.shared.date.nav.window.explanation.couldn.t.load.which.months.have'), () => {
        state.indexError = null;
        fetchIndex(true).then(() => {
          if (state.open) renderPanel();
        });
        renderGridNote(window.JournalI18n.render('journal.window.shared.date.nav.months.loading'));
      });
      return true;
    }
    fetchIndex(true).then(() => {
      if (state.open) renderPanel();
    });
    renderGridNote(window.JournalI18n.render('journal.window.shared.date.nav.months.loading'));
    return true;
  }

  // A cell is a gridcell holding a button. The button carries the name,
  // because several readers say a gridcell's own text ("9") and skip a label
  // put on it. `spoken` is the date in full. `selected` is the highlight, which
  // in the month and year views follows the browsing. `chosen` is the cell that
  // holds the page's day: only it says so, in its name too, because not every
  // reader says the state.
  function renderCell({ value, label, spoken = label, count, selected = false, chosen = selected, disabled = false, kind }) {
    const normalized = coerceCount(count);
    const slot = document.createElement('span');
    slot.className = 'date-nav-content__slot';
    slot.setAttribute('role', 'gridcell');
    if (chosen) slot.setAttribute('aria-selected', 'true');
    const button = document.createElement('button');
    button.type = 'button';
    button.className = 'date-nav-content__cell';
    button.dataset.dateNavCell = kind;
    button.dataset.value = value;
    const quantityLabel = countLabel(normalized, selectedUnit());
    const said = chosen
      ? window.JournalI18n.render('journal.window.shared.date.nav.cell.selected', [['day_label', spoken]])
      : spoken;
    button.setAttribute('aria-label', window.JournalI18n.render('journal.window.shared.date.nav.cell.date.and.count', [
      ['day_label', said], ['quantity_label', quantityLabel]
    ]));
    button.style.setProperty('--intensity', String(heatIntensity(normalized, state.currentMax || 0)));
    const ahead = String(value) > nowDayKey(currentNow()).slice(0, String(value).length);
    if (state.appName === 'memories' && !normalized) {
      disabled = ahead;
      button.setAttribute('aria-label', said);
    } else if (ahead && !allowFutureDates()) {
      disabled = true;
    }
    // The page's day stays reachable: it is where the calendar opens.
    button.disabled = disabled && !chosen;
    button.tabIndex = -1;
    if (selected) button.classList.add('date-nav-content__cell--selected');
    if (normalized <= 0) button.classList.add('date-nav-content__cell--empty');
    // The count belongs in the tooltip + aria-label, not as visible text in
    // every cell — that noise buries the day number and the heat. Week rows
    // (L3) are a list, not a grid, and DO show the meta inline.
    if (kind === 'week') {
      button.textContent = label;
      const meta = document.createElement('span');
      meta.className = 'date-nav-content__cell-count';
      meta.textContent = quantityLabel;
      button.appendChild(meta);
    } else {
      // The tooltip sits on the visible face, so a reader doesn't hear the
      // count a second time as the button's description.
      const face = document.createElement('span');
      face.className = 'date-nav-content__face';
      face.setAttribute('aria-hidden', 'true');
      face.textContent = label;
      if (state.appName !== 'memories' || normalized) face.title = quantityLabel;
      button.appendChild(face);
    }
    slot.appendChild(button);
    return slot;
  }

  function appendRows(cells, columns, header = null) {
    clearGrid();
    state.grid.className = `date-nav-content__grid date-nav-content__grid--${columns}`;
    state.grid.dataset.cols = String(columns);
    if (header) state.grid.appendChild(header);
    for (let index = 0; index < cells.length; index += columns) {
      const row = document.createElement('div');
      row.className = 'date-nav-content__row';
      row.setAttribute('role', 'row');
      cells.slice(index, index + columns).forEach((cell) => row.appendChild(cell));
      state.grid.appendChild(row);
    }
    normalizeRovingTabindex();
  }

  function renderYears() {
    if (renderIndexPending()) return;
    const totals = yearTotals(state.months);
    const years = Object.keys(totals).sort();
    if (years.length === 0) years.push(String(nowYear(currentNow())));
    const max = maxPositive(years.map((year) => totals[year] || 0));
    state.currentMax = max;
    appendRows(
      years.map((year) => {
        const count = coerceCount(totals[year]);
        const selectableFuture = allowFutureDates() && isSelectableFutureYear(year);
        return renderCell({
          value: year,
          label: year,
          count,
          selected: Number(year) === state.year,
          chosen: year === state.day?.slice(0, 4),
          disabled: count <= 0 && !selectableFuture,
          kind: 'year'
        });
      }),
      3
    );
  }

  function renderMonths() {
    if (renderIndexPending()) return;
    const cells = [];
    const counts = [];
    for (let month = 1; month <= 12; month += 1) {
      const key = `${state.year}${String(month).padStart(2, '0')}`;
      counts.push(coerceCount(state.months[key]));
    }
    state.currentMax = maxPositive(counts);
    for (let month = 1; month <= 12; month += 1) {
      const key = `${state.year}${String(month).padStart(2, '0')}`;
      const count = coerceCount(state.months[key]);
      const selectableFuture = allowFutureDates() && isSelectableFutureMonth(key);
      cells.push(
        renderCell({
          value: key,
          label: MONTHS_SHORT[month - 1],
          spoken: monthLabel(key),
          count,
          selected: key === state.month,
          chosen: key === state.day?.slice(0, 6),
          disabled: count <= 0 && !selectableFuture,
          kind: 'month'
        })
      );
    }
    appendRows(cells, 3);
  }

  function renderDays() {
    const month = state.month || openingMonth(indexPayload());
    state.month = month;
    state.year = Number(month.slice(0, 4));
    const cached = state.monthCache.get(month);
    if (!cached) {
      if (state.monthError.has(month)) {
        renderGridNote(window.JournalI18n.render('journal.window.shared.date.nav.window.explanation.couldn.t.load.which.days.have'), () => {
          state.monthError.delete(month);
          renderGridNote(window.JournalI18n.render('journal.window.shared.date.nav.days.loading'));
          fetchMonth(month, true).then(() => {
            if (state.open && state.zoom === 'days' && state.month === month) renderPanel();
          });
        });
        return;
      }
      fetchMonth(month).then(() => {
        if (state.open && state.zoom === 'days' && state.month === month) {
          renderPanel();
          prefetchAdjacentMonths(month);
        }
      });
      renderGridNote(window.JournalI18n.render('journal.window.shared.date.nav.days.loading'));
      return;
    }
    prefetchAdjacentMonths(month);

    const data = cached?.data || {};
    const year = Number(month.slice(0, 4));
    const monthIndex = Number(month.slice(4, 6)) - 1;
    const daysInMonth = new Date(year, monthIndex + 1, 0).getDate();
    const values = [];
    for (let day = 1; day <= daysInMonth; day += 1) {
      values.push(coerceCount(data[`${month}${String(day).padStart(2, '0')}`]));
    }
    state.currentMax = maxPositive(values);

    // Sunday-first, like the weeks zoom: the 1st sits under its own weekday.
    const cells = [];
    const leading = new Date(year, monthIndex, 1).getDay();
    for (let index = 0; index < leading; index += 1) cells.push(padCell());
    for (let day = 1; day <= daysInMonth; day += 1) {
      const key = `${month}${String(day).padStart(2, '0')}`;
      const count = coerceCount(data[key]);
      const selectableFuture = isSelectableFutureDay(key, state.config);
      cells.push(
        renderCell({
          value: key,
          label: String(day),
          spoken: dateLabel(key),
          count,
          selected: key === state.day,
          disabled: count <= 0 && !selectableFuture,
          kind: 'day'
        })
      );
    }
    appendRows(cells, 7, weekdayHeader());
  }

  function weekdayHeader() {
    const row = document.createElement('div');
    row.className = 'date-nav-content__row date-nav-content__weekdays';
    row.setAttribute('role', 'row');
    // Each day's name says its weekday, so a reader isn't told it twice.
    row.setAttribute('aria-hidden', 'true');
    WEEKDAYS.forEach((name, index) => {
      const heading = document.createElement('span');
      heading.className = 'date-nav-content__weekday';
      heading.setAttribute('role', 'columnheader');
      heading.setAttribute('aria-label', name);
      heading.textContent = WEEKDAYS_NARROW[index];
      row.appendChild(heading);
    });
    return row;
  }

  // An empty slot before the 1st: not a day, never focusable.
  function padCell() {
    const pad = document.createElement('span');
    pad.className = 'date-nav-content__pad';
    pad.setAttribute('role', 'gridcell');
    return pad;
  }

  function renderWeeks() {
    const month = state.month || openingMonth(indexPayload());
    state.month = month;
    state.year = Number(month.slice(0, 4));
    const cached = state.monthCache.get(month);
    if (!cached) {
      fetchMonth(month).then(() => {
        if (state.open && state.zoom === 'weeks' && state.month === month) {
          renderPanel();
          prefetchAdjacentMonths(month);
        }
      });
    } else {
      prefetchAdjacentMonths(month);
    }

    const data = cached?.data || {};
    const year = Number(month.slice(0, 4));
    const monthIndex = Number(month.slice(4, 6)) - 1;
    const daysInMonth = new Date(year, monthIndex + 1, 0).getDate();
    const sundays = [];
    for (let day = 1; day <= daysInMonth; day += 1) {
      const date = new Date(year, monthIndex, day);
      if (date.getDay() === 0) sundays.push(dayString(date));
    }

    state.currentMax = 1;
    const cells = sundays.map((sundayKey) => {
      const date = dateFromDay(sundayKey);
      const present = coerceCount(data[sundayKey]) > 0;
      return renderCell({
        value: sundayKey,
        label: window.JournalI18n.render('journal.window.shared.date.nav.week.option.month.day', [['month', String(MONTHS_SHORT[date.getMonth()])], ['day', String(date.getDate())]]),
        count: present ? 1 : 0,
        selected: sundayKey === state.day,
        disabled: !present,
        kind: 'week'
      });
    });
    appendRows(cells, 1);
  }

  function renderPanel() {
    if (!state.popover || !state.grid) return;
    state.popover.hidden = !state.open;
    if (state.trigger) state.trigger.setAttribute('aria-expanded', String(state.open));
    updateArrowState();
    if (!state.open) return;
    if (!state.month) state.month = state.day ? state.day.slice(0, 6) : openingMonth(indexPayload());
    if (!state.year) state.year = Number(state.month.slice(0, 4));
    state.title.textContent = titleLabel();
    state.popover.setAttribute('aria-label', titleLabel());
    // A redraw replaces the cells, so the one that had focus takes it again. A
    // month can be drawn twice as it arrives.
    const held = state.grid.contains(document.activeElement) ? document.activeElement.dataset.value : null;
    if (state.zoom === 'years') renderYears();
    else if (state.zoom === 'months') renderMonths();
    else if (state.zoom === 'weeks') renderWeeks();
    else renderDays();
    placePanel();
    if (held) {
      const cells = focusableCells();
      focusGridCell(cells, cells.findIndex((cell) => cell.dataset.value === held));
    }
    // The cells a press was waiting for are drawn now. Not if the owner has
    // moved somewhere else since.
    if (state.focusOwed && focusableCells().length) {
      const at = document.activeElement;
      if (at === state.focusOwed || at === document.body) focusInitialCell();
      else state.focusOwed = null;
    }
  }

  // The calendar opens inward from the control's right edge, which suits a
  // control at the right of the page. Where that would leave the page, it opens
  // from the left edge instead, and it always stays clear of the rail and of
  // both sides of the window.
  function placePanel() {
    const page = document.querySelector('#main-content')?.getBoundingClientRect();
    if (!state.open || !state.popover || !page) return;
    const { style } = state.popover;
    style.left = style.right = '';
    const root = state.root.getBoundingClientRect();
    const control = state.root.querySelector('.date-nav-content__bar').getBoundingClientRect();
    const { width } = state.popover.getBoundingClientRect();
    const gap = 8;
    const first = Math.max(page.left, 0) + gap;
    const last = Math.min(page.right, document.documentElement.clientWidth) - gap - width;
    const opened = root.right - width;
    if (opened >= first && opened <= last) return;
    const left = opened < first ? control.left : opened;
    style.right = 'auto';
    style.left = `${Math.max(first, Math.min(left, last)) - root.left}px`;
  }

  function focusableCells() {
    return Array.from(state.grid?.querySelectorAll('[data-date-nav-cell]:not(:disabled)') || []);
  }

  function normalizeRovingTabindex() {
    const cells = focusableCells();
    if (cells.length === 0) return;
    const selected = cells.find((cell) => cell.classList.contains('date-nav-content__cell--selected'));
    cells.forEach((cell) => {
      cell.tabIndex = cell === (selected || cells[0]) ? 0 : -1;
    });
  }

  function focusInitialCell() {
    const selected = state.grid?.querySelector('.date-nav-content__cell--selected:not(:disabled)');
    const target = selected || focusableCells()[0];
    // A month still being read has no day yet: renderPanel comes back to this.
    state.focusOwed = target ? null : document.activeElement;
    if (target) target.focus();
  }

  function focusGridCell(cells, index) {
    const target = cells[index];
    if (!target) return;
    cells.forEach((cell) => {
      cell.tabIndex = -1;
    });
    target.tabIndex = 0;
    target.focus();
  }

  function gridColumnCount() {
    return Number(state.grid?.dataset.cols) || 7;
  }

  // Moves by grid position, so up and down keep the column, and steps past
  // cells that can't be picked rather than counting only the pickable ones.
  function moveGridFocus(event, offset) {
    const cells = Array.from(state.grid?.querySelectorAll('[data-date-nav-cell]') || []);
    const currentIndex = cells.indexOf(event.target);
    if (currentIndex < 0) return;
    event.preventDefault();
    for (let index = currentIndex + offset; index >= 0 && index < cells.length; index += offset) {
      if (!cells[index].disabled) {
        focusGridCell(cells, index);
        return;
      }
    }
  }

  function handleGridKeydown(event) {
    if (!event.target.matches('[data-date-nav-cell]')) return;
    if (
      ['ArrowRight', 'ArrowLeft', 'ArrowDown', 'ArrowUp', 'Home', 'End', 'Enter', ' ', 'Escape'].includes(event.key)
    ) {
      event.stopPropagation();
    }
    if (event.key === 'ArrowRight') moveGridFocus(event, 1);
    if (event.key === 'ArrowLeft') moveGridFocus(event, -1);
    if (event.key === 'ArrowDown') moveGridFocus(event, gridColumnCount());
    if (event.key === 'ArrowUp') moveGridFocus(event, -gridColumnCount());
    if (event.key === 'Home') {
      const cells = focusableCells();
      if (cells.length > 0) {
        event.preventDefault();
        focusGridCell(cells, 0);
      }
    }
    if (event.key === 'End') {
      const cells = focusableCells();
      if (cells.length > 0) {
        event.preventDefault();
        focusGridCell(cells, cells.length - 1);
      }
    }
    if (event.key === 'Enter' || event.key === ' ') {
      event.preventDefault();
      event.target.click();
    }
    if (event.key === 'Escape') {
      event.preventDefault();
      hidePanel();
    }
  }

  function handleRootClick(event) {
    const trigger = event.target.closest('[data-date-nav-trigger]');
    if (trigger) {
      togglePanel();
      return;
    }

    if (event.target.closest('[data-date-nav-prev]')) {
      if (state.open) movePanel(-1);
      else navigateDay(-1);
      return;
    }
    if (event.target.closest('[data-date-nav-next]')) {
      if (state.open) movePanel(1);
      else navigateDay(1);
      return;
    }
    if (event.target.closest('[data-date-nav-panel-prev]')) {
      movePanel(-1);
      return;
    }
    if (event.target.closest('[data-date-nav-panel-next]')) {
      movePanel(1);
      return;
    }
    if (event.target.closest('[data-date-nav-today]')) {
      navigateTo(window.JournalClock ? window.JournalClock.today() : dayString(new Date()), true);
      return;
    }
    if (event.target.closest('[data-date-nav-title]')) {
      if (state.zoom === 'days' || state.zoom === 'weeks') state.zoom = 'months';
      else if (state.zoom === 'months') state.zoom = 'years';
      renderPanel();
      focusInitialCell();
      return;
    }

    const cell = event.target.closest('[data-date-nav-cell]');
    if (!cell || cell.disabled) return;
    const value = cell.dataset.value;
    if (cell.dataset.dateNavCell === 'year') {
      state.year = Number(value);
      state.month = `${value}01`;
      state.zoom = 'months';
      renderPanel();
      focusInitialCell();
      return;
    }
    if (cell.dataset.dateNavCell === 'month') {
      state.month = value;
      state.year = Number(value.slice(0, 4));
      state.zoom = leafZoom();
      renderPanel();
      focusInitialCell();
      return;
    }
    if (cell.dataset.dateNavCell === 'week') {
      navigateTo(value);
      return;
    }
    if (cell.dataset.dateNavCell === 'day') {
      // The day already on the page, with nothing else open on it: some views
      // do nothing with that, so close the calendar here and give focus back to
      // the date button. A fragment names a detail the pick should still clear.
      const here = `${window.location.pathname}${window.location.search || ''}${window.location.hash || ''}`;
      if (value === state.day && here === `/app/${state.appName}/${value}${daySearch(true)}`) {
        hidePanel();
        return;
      }
      navigateTo(value, true);
    }
  }

  function handleDocumentClick(event) {
    if (!state.open || !state.root) return;
    // The path as it was pressed: a month or year cell has been redrawn away by
    // the time the press gets here.
    if (!event.composedPath().includes(state.root)) hidePanel({ restoreFocus: false });
  }

  function isTypingTarget(target) {
    if (!target || !target.matches) return false;
    return target.matches('input, textarea, select, [contenteditable="true"]');
  }

  function handleDocumentKeydown(event) {
    if (event.defaultPrevented) return;
    if (!state.config || isTypingTarget(event.target)) return;
    if (state.root && state.root.contains(event.target) && event.target.matches('[data-date-nav-cell]')) return;
    if (event.key === 'Escape' && state.open) {
      event.preventDefault();
      hidePanel();
    }
    if (event.key === 'ArrowLeft') {
      event.preventDefault();
      if (state.open) movePanel(-1);
      else navigateDay(-1);
    }
    if (event.key === 'ArrowRight') {
      event.preventDefault();
      if (state.open) movePanel(1);
      else navigateDay(1);
    }
    if (event.key === 't' || event.key === 'T') {
      event.preventDefault();
      navigateTo(window.JournalClock ? window.JournalClock.today() : dayString(new Date()), true);
    }
  }


  function mountContentDateNav(shell, appName) {
    const app = getApp(shell, appName);
    const host = document.querySelector('[data-date-nav]');
    const heading = document.querySelector('[data-date-nav-heading]');
    const config = app?.date_nav || null;

    if (!config || host?.dataset.dateNavSuppressed === 'true') return;
    if (!host) {
      logDateNavError(new Error('content date_nav config missing workspace host'), {
        context: 'date-nav:missing-host',
        app: appName
      });
      return;
    }

    mountAbort = new AbortController();
    state.appName = appName;
    state.config = config;
    state.day = parseDayFromPath(window.location.pathname);
    if (isWeekStep() && state.day) state.day = sundayOf(state.day) || state.day;
    parsedDayInitialized = true;
    state.host = host;
    state.heading = heading;
    state.month = state.day ? state.day.slice(0, 6) : null;
    state.year = state.month ? Number(state.month.slice(0, 4)) : null;

    renderShell();
    if (host.hasAttribute('data-date-nav-keep-search')) {
      host.refresh = refresh;
    }
    state.root.addEventListener('click', handleRootClick, { signal: mountAbort.signal });
    state.root.addEventListener('keydown', handleGridKeydown, { signal: mountAbort.signal });
    document.addEventListener('click', handleDocumentClick, { signal: mountAbort.signal });
    window.addEventListener('resize', placePanel, { signal: mountAbort.signal });
    listenForCalendarChanges(mountAbort.signal);
    fetchIndex(true).then(() => {
      updateLabels();
      if (state.open) renderPanel();
    });
  }

  function handleWorkspaceMounted(event) {
    const appName = event.detail?.appName || null;
    resetMountState();
    if (!appName) return;
    if (window.solShellData) {
      mountContentDateNav(window.solShellData, appName);
      return;
    }
    if (window.whenShellReady) {
      window.whenShellReady((shell) => {
        mountContentDateNav(shell, appName);
      });
    }
  }

  // Scoped consumers (stats, thinking) own a controller. They deliberately do
  // not use the legacy module singleton above, parse a path day, or
  // hard-navigate. With `fieldLabel` the day between the arrows also picks: it
  // has no calendar of its own, so the browser's date field lies over it.
  const FIRST_FIELD_DAY = '19000101';
  const fieldDay = day => `${day.slice(0, 4)}-${day.slice(4, 6)}-${day.slice(6)}`;

  function createScopedController(options) {
    const apiBase = String(options.apiBase || '').replace(/\/?$/, '/');
    const local = {
      host: options.host,
      apiBase,
      day: parseDayString(options.initialDay),
      allowFuture: Boolean(options.allowFuture),
      onSelect: options.onSelect,
      withField: Boolean(options.fieldLabel),
      abort: new AbortController()
    };
    if (!local.host || !local.day || typeof local.onSelect !== 'function') return null;
    const arrowClass = local.withField ? 'class="date-nav-content__arrow" ' : '';
    const previous = `<button ${arrowClass}type="button" data-date-nav-prev aria-label="${window.JournalI18n.renderHtml('journal.window.shared.date.nav.accessible.name.previous.day')}">‹</button>`;
    const next = `<button ${arrowClass}type="button" data-date-nav-next aria-label="${window.JournalI18n.renderHtml('journal.window.shared.date.nav.accessible.name.next.day')}">›</button>`;
    local.host.innerHTML =
      '<div class="date-nav-content" data-date-nav-root>' +
      (local.withField
        ? '<div class="date-nav-content__bar">' + previous +
          '<span class="date-nav-content__trigger date-nav-content__trigger--field" data-date-nav-face>' +
          '<span data-date-nav-label aria-hidden="true"></span>' + CALENDAR_ICON +
          '<input class="date-nav-content__field" type="date" data-date-nav-field>' +
          '</span>' + next + '</div>'
        : previous + '<span data-date-nav-label></span>' + next) +
      '</div>';
    const label = local.host.querySelector('[data-date-nav-label]');
    const prevButton = local.host.querySelector('[data-date-nav-prev]');
    const nextButton = local.host.querySelector('[data-date-nav-next]');
    const face = local.host.querySelector('[data-date-nav-face]');
    const field = local.host.querySelector('[data-date-nav-field]');
    const nextIsBlocked = () => !local.allowFuture && isFutureDay(addDays(local.day, 1));
    const render = () => {
      label.textContent = controlLabel(local.day);
      if (field) {
        field.value = fieldDay(local.day);
        field.max = local.allowFuture ? '' : fieldDay(nowDayKey(currentNow()));
      }
      setArrows(prevButton, nextButton, false, nextIsBlocked(), field);
      if (window.JournalClock) {
        window.JournalClock.placeNote(label, { inside: false });
      }
    };
    // Scoped mode has no calendar grid to populate — unlike
    // mountContentDateNav's fetchIndex/fetchMonth above, there is nothing
    // here to render coverage or month totals into. A prior version of this
    // controller still issued an api/index + api/stats/{month} request pair
    // on every mount and every day change and discarded both responses;
    // that redundant round trip was contributing to api/index being
    // requested twice per stats page open (X-07). Removed rather than kept
    // "for later" — a scoped consumer that needs coverage data again should
    // ask for it explicitly, not inherit an unused calendar fetch.
    const setDay = day => {
      const normalized = parseDayString(day);
      if (!normalized) return null;
      local.day = normalized;
      render();
      return normalized;
    };
    const select = day => {
      const normalized = setDay(day);
      if (!normalized) return;
      local.onSelect(normalized);
    };
    local.host.querySelector('[data-date-nav-prev]').addEventListener('click', () => select(addDays(local.day, -1)), { signal: local.abort.signal });
    nextButton.addEventListener('click', () => {
      if (nextIsBlocked()) return;
      select(addDays(local.day, 1));
    }, { signal: local.abort.signal });
    if (field) {
      field.setAttribute('aria-label', options.fieldLabel);
      field.min = fieldDay(FIRST_FIELD_DAY);
      field.addEventListener('change', () => {
        // A typed year is a date at every digit, and the first ones are
        // centuries back.
        const day = parseDayString(field.value.replace(/-/g, ''));
        if (!day || day < FIRST_FIELD_DAY || (!local.allowFuture && isFutureDay(day))) return;
        select(day);
      }, { signal: local.abort.signal });
      // The day in words is what shows, except while one is being typed.
      field.addEventListener('keydown', () => face.classList.add('date-nav-content__trigger--typing'), { signal: local.abort.signal });
      field.addEventListener('blur', () => {
        face.classList.remove('date-nav-content__trigger--typing');
        render();
      }, { signal: local.abort.signal });
    }
    render();
    return { setDay, unmount: () => { local.abort.abort(); local.host.replaceChildren(); } };
  }

  function mountScoped(options) {
    if (scopedMount) return null;
    const controller = createScopedController(options || {});
    if (!controller) return null;
    scopedMount = controller;
    return {
      unmount() {
        controller.unmount();
        if (scopedMount === controller) scopedMount = null;
      },
      setDay(day) {
        controller.setDay(day);
      }
    };
  }

  document.addEventListener('keydown', handleDocumentKeydown);
  document.addEventListener('workspace:mounted', handleWorkspaceMounted);

  window.DateNav = {
    day: DateNavDay,
    parseDayFromPath,
    headingLabel,
    dateLabel,
    controlLabel,
    heatIntensity,
    yearTotals,
    countLabel,
    coerceCount,
    openingMonth,
    isSelectableFutureDay,
    weekControlLabel,
    weekHeadingLabel,
    stepDay,
    sundayOf,
    mountScoped,
    setDay
  };
})();
