// SPDX-License-Identifier: AGPL-3.0-only
// Copyright (c) 2026 sol pbc

// Memories shares the reader, linked moments and mount lifetime with Transcripts.
(() => {
  'use strict';

  const spans = [15, 30, 60, 240, 1440];
  const validSpan = value => Number.isInteger(value) && value >= 15 && value <= 1440 && value % 15 === 0;
  const modes = ['list', 'previews', 'hours'];
  // Minutes into a later hour an entry has to run to show there, as the read has it.
  const RUNS_ON = 5;
  // The second an entry ends, where its segment says: its row ends on the minute.
  const endsAt = r => r.seg?.end_sec > r.start * 60 ? Math.min(r.seg.end_sec, r.end * 60) : r.end * 60;
  const inWindow = (r, start, end) => r.start !== null && r.start < end && r.end > start;
  const clamp = (m, max) => Math.min(max, Math.max(0, m));
  const render = (id, args = {}) => window.JournalI18n.render(
    'journal.window.transcripts.browse.' + id, Object.entries(args));
  const element = (tag, cls, text) => {
    const el = document.createElement(tag);
    if (cls) el.className = 'tr-b-' + cls;
    if (text != null) el.textContent = text;
    return el;
  };
  const box = (cls, ...children) => {
    const div = element('div', cls);
    div.append(...children);
    return div;
  };
  function button(label, action, cls, text = label) {
    const b = element('button', cls, text);
    b.type = 'button';
    if (label !== text) b.setAttribute('aria-label', label);
    b.addEventListener('click', action);
    return b;
  }
  // Pictograms shared by the day key, source menu, entries and view switcher.
  const paths = {
    top: 'M5 4h14M12 20V8M6 14l6-6 6 6',
    close: 'M5 5l14 14M19 5L5 19',
    left: 'M15 5l-7 7 7 7', right: 'M9 5l7 7-7 7', up: 'M6 15l6-6 6 6', down: 'M6 9l6 6 6-6',
    hours: 'M3 3h7v7H3zM14 3h7v7h-7zM3 14h7v7H3zM14 14h7v7h-7z',
    list: 'M8 5h13M8 12h13M8 19h13M3 5h1M3 12h1M3 19h1',
    filter: 'M3 7h6m4 0h8M3 17h11m4 0h3M9 4v6h4V4zM14 14v6h4v-6Z',
    image: 'M3 4h18v16H3ZM3 17l5-5 4 4 3-3 6 6M15 9h1',
    browser: 'M4 3h16v18H4ZM4 8h16M8 12h8m-8 4h5',
    map: 'M3 6l6-3 6 3 6-3v15l-6 3-6-3-6 3zM9 3v15M15 6v15',
    location: 'M12 22S4 14 4 10a8 8 0 1 1 16 0c0 4-8 12-8 12ZM15 10a3 3 0 1 1-6 0 3 3 0 1 1 6 0',
    multi: 'M12 3 2 8l10 5 10-5-10-5ZM2 13l10 5 10-5M2 18l10 5 10-5',
  };
  function glyph(kind) {
    const el = element('span', 'glyph');
    const path = paths[kind];
    const key = { audio: 'audio-lines', screen: 'monitor', both: 'monitor', glow: 'sparkles',
      body: 'activity', screenshots: 'monitor', trash: 'trash-2', clock: 'clock' }[kind] || 'file-text';
    el.innerHTML = path ? '<svg viewBox="0 0 24 24" fill="none" stroke="currentColor" stroke-width="1.8" stroke-linecap="round" stroke-linejoin="round"><path d="' + path + '"/></svg>'
      : window.ConveyIcons.svg(key);
    el.setAttribute('aria-hidden', 'true');
    return el;
  }
  function arrow(key, delta, act, disabled, icon) {
    const b = button(render(key), () => act(delta), 'arrow', '');
    b.append(glyph(icon || (delta < 0 ? 'left' : 'right')));
    b.disabled = disabled;
    return b;
  }
  function pressed(b, on) {
    b.setAttribute('aria-pressed', String(on));
    return b;
  }

  const batchLimit = 24;
  // The most the journal deletes under one confirmation.
  const pickLimit = 500;
  const SUPPORT_URL = 'https://support.solstone.app/';
  const PARTIAL_REPORT_MAX_CHARS = 4000;
  function provenance(cue) {
    // A folder's file that came in without its contents. A place or a meeting
    // title is metadata too, and has nothing missing to name.
    if (cue.provenance === 'metadata') {
      return cue.modality === 'folder_activity' ? window.JournalI18n.render('journal.window.transcripts.folder.details.only') : '';
    }
    if (cue.provenance === 'described') return render('generated');
    if (cue.provenance === 'extracted') return render('screen');
    return '';
  }

  async function readPreviews(host, day, rows, signal) {
    const pairs = rows.map(r => [r.seg.stream, r.seg.key]);
    const query = new URLSearchParams({ mode: 'picks', picks: JSON.stringify(pairs) });
    const data = await host.read('/app/transcripts/api/browser/window/' + day + '?' + query, { signal });
    if (signal.aborted) return { items: new Map(), staleRevision: false };
    if (data.revision !== host.state().revision) {
      return { items: new Map(), staleRevision: true };
    }
    const result = new Map();
    for (const item of data.items) {
      result.set(host.identity(item), {
        lines: item.lines.map(cue => ({ ...cue, by: provenance(cue) })),
        image: item.visual?.thumb_url,
        state: item.preview_state,
        incomplete: item.partial || item.damaged,
      });
    }
    return { items: result, staleRevision: false };
  }

  function mount(ctx, host) {
    const byId = id => document.getElementById(id);
    const root = byId('trBrowse');
    const wrap = root.closest('.tr-wrap');
    const nav = byId('trBrowseNav');
    const nearby = byId('trBrowseNearby');
    const reader = byId('trContent');
    reader.dataset.placeScroll = 'reader';
    reader.dataset.askedFrom = 'entry';
    const overview = box('aside');
    // It can scroll, and Firefox makes that a stop of its own for Tab. The hours are the stops.
    overview.tabIndex = -1;
    // Firefox leaves an hour cut off when a part of it already shows.
    overview.addEventListener('focusin', event => {
      if (event.target !== overview && event.target.matches(':focus-visible')) event.target.scrollIntoView({ block: 'nearest', inline: 'nearest' });
    });
    const header = reader.querySelector('.tr-header');
    const momentBar = byId('trMomentBar');
    const tabs = byId('trTabs');
    const films = box('film');
    momentBar?.append(films);
    const top = wrap.querySelector('.tr-b-top');
    const filter = button(render('sources'), pickSource, 'filter');
    filter.prepend(glyph('filter'));
    root.hidden = false;
    wrap.classList.add('tr-browsing');
    // On a clock with AM and PM a time takes more room.
    wrap.classList.toggle('tr-b-am-pm', host.shortClock(780) !== host.clock(780));
    if (header) nav.append(header);
    top?.append(filter);
    root.parentElement.append(overview);
    // The same for a row of the list. A redraw that gives focus back moves nothing.
    let givingBack = false;
    root.addEventListener('focusin', event => {
      if (!givingBack && event.target.closest('.tr-b-scroll') && event.target.matches('[data-row]:focus-visible')) event.target.scrollIntoView({ block: 'nearest' });
    });
    const { clock, clockLabel, shortClock, hourClock, identity, minutes } = host;
    const dialog = element('dialog', 'dialog');
    wrap.append(dialog);
    const liveRegion = element('div', 'partial-live');
    liveRegion.className = 'visually-hidden tr-b-partial-live';
    liveRegion.setAttribute('role', 'status');
    liveRegion.setAttribute('aria-live', 'polite');
    liveRegion.setAttribute('aria-atomic', 'true');
    wrap.append(liveRegion);
    const detail = element('div', 'dialog-content');
    const heading = element('h2');
    heading.id = 'trBrowseHeading';
    dialog.setAttribute('aria-labelledby', heading.id);
    dialog.append(box('bar', heading, button(render('close'), () => dialog.close(), 'arrow', '×')), detail);

    let displayDay = '';
    let mode = 'list', lane = '', at = 0, span = 60, cursor = 0, line = 0;
    let rows = [], sources = [], shown = [], current = null;
    // Index only visible members. A source can share a key with another source.
    const groups = new Map();
    // What each source is called, and the source each stream is shown under.
    const sourceNames = new Map();
    const sourceMembers = new Map();
    function burst(seg) {
      return groups.get(identity(seg)) || null;
    }

    function scrollToEntry(entry) {
      if (!entry.getBoundingClientRect || !reader.clientHeight) return;
      const bounds = entry.getBoundingClientRect();
      const viewport = reader.getBoundingClientRect();
      if (bounds.top >= viewport.top + 56 && bounds.bottom <= viewport.bottom) return;
      const anchor = Math.max(56, (viewport.height - bounds.height) / 2);
      reader.scrollTop += bounds.top - viewport.top - anchor;
    }
    function revealMoment(container, moment, reveal) {
      const key = moment.clock;
      for (const time of container.querySelectorAll('.tr-msg-who time[datetime]')) {
        const parts = window.JournalClock?.parts(time.getAttribute('datetime'));
        if (!parts || String(parts.year) + parts.month + parts.day !== displayDay
            || parts.hour + parts.minute + parts.second !== key) continue;
        const entry = time.closest('.tr-msg');
        reveal(container, entry);
        entry.classList.add('tr-entry-active');
        scrollToEntry(entry);
        moment.cued = true;
        return;
      }
      const selector = '.tr-group-item[data-clock],.tr-glow-frame-card-meta span,.tr-entry-time,.tr-md-content :is(h1,h2,h3,h4,h5,h6)';
      for (const stamp of container.querySelectorAll(selector)) {
        const match = (stamp.dataset.clock || stamp.textContent).trim().match(/^(\d{2}):(\d{2})(?::(\d{2}))?/);
        if (!match || !key.startsWith(match.slice(1).join(''))) continue;
        const entry = stamp.closest('.tr-entry') || stamp.closest('.tr-glow-frame-card') || stamp;
        const header = entry.closest('.tr-group')?.querySelector('.tr-group-header');
        if (header?.getAttribute('aria-expanded') === 'false') header.click();
        reveal(container, entry);
        entry.classList.add('tr-entry-active');
        scrollToEntry(entry);
        moment.cued = true;
        return;
      }
    }

    function indexMinutes(container, reveal) {
      if (container.querySelector('.tr-b-jump')) return;
      const targets = new Map();
      for (const stamp of container.querySelectorAll('.tr-entry-time,.tr-md-content :is(h1,h2,h3,h4,h5,h6)')) {
        const label = (stamp.dataset.clock || stamp.textContent).trim().match(/^(?:[01]\d|2[0-3]):[0-5]\d/)?.[0];
        if (label && !targets.has(label)) targets.set(label, stamp.closest('.tr-entry') || stamp);
      }
      if (targets.size < 3 || container.textContent.length < 1800) return;
      const jump = element('select', 'jump');
      jump.setAttribute('aria-label', render('minute'));
      jump.append(new Option(render('minute'), ''));
      for (const label of targets.keys()) jump.append(new Option(clock(minutes(label)), label));
      jump.addEventListener('change', () => {
        const entry = targets.get(jump.value);
        if (!entry) return;
        reveal(container, entry);
        entry.tabIndex = -1;
        entry.focus({ preventScroll: true });
        scrollToEntry(entry);
      });
      container.prepend(jump);
    }
    let reading = false, returnWindow = null;
    let scroll = 0, stripLeft = 0, stripWindow = '';
    // The list of what else was on, and the entry it was drawn for.
    let around = null;
    // Where the owner was in the list when another view took the page, until the
    // day is read again.
    let left = host.place;
    let weekRead;
    let retriedRevision = '';
    const preview = new Map();
    // Previews still shown after the day changed, until they are read again.
    const stale = new Set();
    const failures = new Set();
    let retryWeek;
    const slots = new Map();
    let observer, controller, batchTimer;
    const choice = r => r && current && r.id === current.id;
    // Entries being chosen, to delete several at once. What the list shows is
    // all there is to choose from.
    let picking = false, listed = [];
    // An empty journal's own words, for the day they were read for.
    let blank = null;
    // Incomplete-day warning disclosure & polite announcement state.
    let partialDetailsOpen = false;
    let announcedPartialSig = '';
    let hadPartialForDay = false;
    let liveTimer = null;
    let drawAnnouncedPartial = false;
    const partialSummaryText = count => window.JournalI18n.render('journal.window.transcripts.browse.partial', [
      ['quantity', window.JournalI18n.cardinalQuantity(count)],
      ['count', String(count)],
    ]);
    const partialDetailLines = unreadable => unreadable
      .map(item => (item?.error ? `${item.path}: ${item.error}` : String(item?.path || '')))
      .filter(Boolean)
      .join('\n');
    function announceLive(message) {
      ctx.clearTimeout(liveTimer);
      liveRegion.textContent = '';
      if (!message) return;
      liveTimer = ctx.setTimeout(() => {
        liveRegion.textContent = message;
      }, 50);
    }
    function partialBanner(unreadable) {
      const section = element('section', 'partial');
      section.setAttribute('aria-label', render('partial.region'));
      const text = element('p', 'partial-text', partialSummaryText(unreadable.length));
      const detailText = partialDetailLines(unreadable);
      const retry = button(render('retry'), () => host.retryPartial?.(), 'partial-retry');
      if (host.state().retryingPartial) {
        retry.disabled = true;
        retry.setAttribute('aria-busy', 'true');
      }
      const canReport = window.CONVEY_SETTINGS?.reportingEnabled !== false
        && typeof window.convey?.reportError === 'function';
      const helpLabel = window.JournalI18n.render('journal.window.health.link.label.get.help');
      const help = canReport
        ? button(helpLabel, () => window.convey.reportError({
          app: 'memories',
          heading: render('partial.heading'),
          apiError: {
            reasonCode: 'partial_day_unreadable',
            message: (detailText || render('partial.heading')).slice(0, PARTIAL_REPORT_MAX_CHARS),
          },
        }), 'partial-help')
        : (() => {
          const link = element('a', 'partial-help', helpLabel);
          link.setAttribute('href', SUPPORT_URL);
          link.setAttribute('target', '_blank');
          link.setAttribute('rel', 'noopener noreferrer');
          link.setAttribute('data-solstone-outside', '');
          return link;
        })();
      section.append(text, box('partial-actions', retry, help));
      if (detailText) {
        const details = element('details', 'partial-details');
        details.open = partialDetailsOpen;
        details.addEventListener('toggle', () => {
          partialDetailsOpen = Boolean(details.open);
        });
        const summary = element('summary', 'partial-summary',
          window.JournalI18n.render('journal.window.shell.technical.details'));
        const pre = element('pre', 'partial-pre', detailText);
        pre.setAttribute('dir', 'ltr');
        pre.setAttribute('lang', 'en');
        details.append(summary, pre);
        section.append(details);
      }
      return section;
    }
    const pool = () => rows.filter(r => !lane || r.source === lane);
    const timed = () => pool().filter(r => r.start !== null);
    const counted = list => list.some(r => r.seg) ? list.filter(r => r.seg) : list;
    const entryCount = count => window.JournalI18n.render('journal.window.transcripts.browse.entries.count', [
      ['quantity', window.JournalI18n.cardinalQuantity(count)], ['count', String(count)],
    ]);
    const windowText = () => window.JournalFormat.clockSpan(clock(at), at + span === 1440 ? clockLabel(1440) : clock(at + span));
    const segmentClock = r => r.start === null ? render('untimed') : clock(r.start);

    function makeRow(seg) {
      const start = seg.timing === 'date_only' || (!seg.timing && host.untimed(seg)) ? null
        : seg.start_sec != null ? Math.floor(seg.start_sec / 60) : minutes(seg.start);
      const end = seg.end_sec != null ? Math.ceil(seg.end_sec / 60) : minutes(seg.end);
      const point = seg.timing ? seg.timing === 'moment' : seg.locationRow || host.moment(seg);
      return {
        seg, start, end: start === null ? null : point || end === start ? start + 1 : end < start ? 1440 : end,
        id: identity(seg), source: host.sourceOf(seg), label: [host.label(seg), seg.capture_zone?.label].filter(Boolean).join(' · '),
        kind: host.kind(seg), photo: !!seg.visual || (!seg.timing && host.photo(seg)), title: host.title(seg),
      };
    }

    function collect(data) {
      rows = data.segments.map(makeRow);
      const seen = new Set(rows.map(r => r.id));
      for (const seg of data.locations) {
        if (!seen.has(identity(seg))) rows.push(makeRow({ ...seg, locationRow: true }));
      }
      for (const event of data.events) {
        const start = Math.max(0, host.minuteForIso(event.start));
        const end = Math.min(1440, host.minuteForIso(event.end));
        if (start >= end) continue;
        rows.push({ start, end, kind: 'body', event, label: render('body'), title: event.label,
          id: JSON.stringify(['body', event.start, event.end, event.kind]), source: '@body' });
      }
      rows.sort((a, b) => (a.start ?? 1440) - (b.start ?? 1440));
      nameSources();
      sources = [...new Set(rows.map(r => r.source))];
      groups.clear();
      const byKey = new Map(rows.filter(r => r.seg).map(r => [r.id, r.seg]));
      for (const group of data.groups || []) {
        if (group.members.length < 2) continue;
        const members = group.members.map(m => byKey.get(identity({ stream: group.stream, key: m.key }))).filter(Boolean);
        if (members.length > 1) {
          for (const seg of members) groups.set(identity(seg), members);
        }
      }
      const was = current?.id;
      current = data.selected && rows.find(r => r.id === identity(data.selected));
      if (was && was !== current?.id) forgetLink();
    }

    // What is said of a link that failed goes with the entry it was pressed in.
    function forgetLink() {
      window.solMoves?.forgetFailed('entry');
    }

    // Two sources that would read the same in the chooser are told apart by
    // their account. Where the journal holds no such name they are one source.
    function nameSources() {
      sourceNames.clear();
      sourceMembers.clear();
      const bySource = new Map();
      for (const r of rows) {
        if (!bySource.has(r.source)) bySource.set(r.source, []);
        bySource.get(r.source).push(r);
      }
      const named = [...bySource].map(([source, group]) => ({ source, group, name: sourcePresentation(source, group).name }));
      const first = new Map();
      for (const { source, group, name } of named) {
        const alike = named.filter(other => other.name === name).length > 1;
        const full = alike ? [name, host.sourceAccount(source)].filter(Boolean).join(' · ') : name;
        const kept = first.get(full) || source;
        first.set(full, kept);
        sourceNames.set(kept, full);
        for (const r of group) {
          r.source = kept;
          if (r.seg) sourceMembers.set(r.seg.stream, kept);
        }
        sourceMembers.set(source, kept);
      }
    }

    function writeAddress(push = false, clear = false) {
      const u = new URL(window.location.href);
      const q = u.searchParams;
      q.set('view', mode);
      q.set('from', String(at));
      q.set('span', String(span));
      q.set('minute', String(cursor));
      if (lane) q.set('source', lane); else q.delete('source');
      if (line) q.set('line', String(line)); else q.delete('line');
      if (clear) {
        q.delete('stream');
        u.hash = '';
      }
      const href = u.pathname + u.search + u.hash;
      if (u.href !== window.location.href) ctx.history[push ? 'push' : 'replace'](href, { back: clear });
    }

    function restore() {
      const q = new URLSearchParams(window.location.search);
      const next = q.get('view');
      const { range } = host.state();
      mode = modes.includes(next) ? next : 'list';
      span = validSpan(+q.get('span')) ? +q.get('span') : 60;
      const number = (key, fallback, max) => /^\d+$/.test(q.get(key)) ? clamp(Number(q.get(key)), max) : fallback;
      at = number('from', clamp(range.start, 1440 - span), 1440 - span);
      cursor = Math.max(at, number('minute', at, at + span - 1));
      line = number('line', 0, 2);
      lane = q.get('source') || '';
    }

    function position(minute, length = span) {
      cursor = clamp(minute, 1439);
      span = length;
      at = clamp(Math.floor(cursor / span) * span, 1440 - span);
    }

    function seek(minute) {
      const length = mode === 'hours' || span === 1440 ? 60 : span;
      if (length === span && minute >= at && minute < at + span) cursor = minute;
      else position(minute, length);
      if (mode === 'hours') mode = 'list';
      line = 0;
      filterChanged(true);
    }
    function move(next, length = span, adjacent = false) {
      position(next, length);
      if (adjacent) at = cursor = clamp(next, 1440 - span);
      if (mode === 'hours') mode = 'list';
      line = 0;
      filterChanged();
    }
    function filterChanged(seeking = false) {
      returnWindow = null;
      const exclude = current && ((lane && current.source !== lane)
        || (seeking && !inWindow(current, cursor, cursor + 1)) || !inWindow(current, at, at + span));
      if (exclude) {
        host.clear();
        current = null;
        reading = false;
      }
      writeAddress(true, Boolean(exclude));
      scroll = 0;
      draw(true, seeking);
      (root.querySelector('.tr-b-time') || root.querySelector('.tr-b-sources'))?.focus({ preventScroll: true });
    }
    function open(r, keepMinute = false, thumbnail = false, pressed = null) {
      if (r.event) return host.openBody(r.event, pressed);
      // The entry a link was pressed in goes, and what the link was opening goes with it.
      window.solMoves?.giveUp('entry');
      // A photo opens on its photos, from the strip and the list alike.
      const photo = r.seg.types?.includes('image') && (thumbnail || ['image', 'screenshots'].includes(r.kind));
      const cue = photo ? null : cueFor(r);
      const minute = cue?.clock ? minutes(cue.clock.slice(0, 2) + ':' + cue.clock.slice(2, 4)) : r.start;
      if (!current && inWindow(r, at, at + span) && cue?.clock && (minute < at || minute >= at + span)) {
        returnWindow = { at, cursor, scroll };
      } else returnWindow = null;
      if (lane && lane !== r.source) lane = '';
      if (minute !== null && !keepMinute) {
        if (!inWindow(r, at, at + span) || (cue?.clock && (minute < at || minute >= at + span))) position(minute);
        else cursor = Math.max(at, Math.min(at + span - 1, minute));
      }
      remember();
      host.open(r.seg, photo ? 'image' : cue?.tab, keepMinute ? null : cue?.clock);
      reading = true;
      writeAddress();
      reader.scrollTop = 0;
      nav.querySelector('button:not(:disabled)')?.focus({ preventScroll: true });
    }
    function back() {
      // Closing an entry gives up what a link in it was opening. A back the owner took
      // goes on.
      if (reading) window.solMoves?.giveUp();
      forgetLink();
      const id = current?.id;
      reading = false;
      host.clear();
      current = null;
      if (returnWindow) {
        ({ at, cursor, scroll } = returnWindow);
        returnWindow = null;
      }
      writeAddress(true, true);
      draw(true);
      focusRow(id);
    }
    function focusRow(id) {
      const row = Array.from(root.querySelectorAll('.tr-b-scroll [data-row]')).find(el => el.dataset.row === id);
      row?.scrollIntoView({ block: 'nearest' });
      (row || root.querySelector('.tr-b-time') || root.querySelector('.tr-b-sources') || root.querySelector('.tr-b-partial-retry'))?.focus({ preventScroll: true });
      if (row) {
        row._returnedAt = row.closest('.tr-b-scroll').scrollTop;
        row.addEventListener('blur', () => { delete row._returnedAt; }, { once: true });
      }
    }

    function focusFirst(...selectors) {
      const target = selectors.map(selector => root.querySelector(selector)).find(Boolean);
      (target || root.querySelector('.tr-b-sources') || root.querySelector('.tr-b-partial-retry'))?.focus({ preventScroll: true });
    }
    const focusTime = () => focusFirst('.tr-b-time');
    const focusFoot = () => focusFirst('.tr-b-select', '.tr-b-time');

    // The open entry was deleted. The day takes its place in the address, so
    // Back does not lead to it.
    function gone() {
      reading = false;
      current = returnWindow = null;
      writeAddress(false, true);
      sync('refresh');
      focusTime();
    }

    function showDialog(name, ...nodes) {
      weekRead?.abort();
      retryWeek = null;
      heading.textContent = render(name);
      detail.replaceChildren(...nodes);
      dialog.showModal();
    }
    dialog.addEventListener('close', () => {
      if (dialog.open) return;
      weekRead?.abort();
      retryWeek = null;
      host.settleDay();
    });
    const KIND_ORDER = ['audio', 'screen', 'screenshots', 'image', 'location', 'browser', 'social', 'glow', 'folder', 'markdown', 'body'];
    function sourcePresentation(source, group) {
      if (!source) return { name: render('all'), kind: 'list' };
      const sourceName = () => host.sourceLabel(source)
        + (group.length || !host.sourceAccount(source) ? '' : ' · ' + host.sourceAccount(source));
      const rawKinds = [];
      for (const r of group) {
        if (r.kind === 'both') rawKinds.push('audio', 'screen');
        else if (r.kind && r.kind !== 'unknown') rawKinds.push(r.kind);
      }
      const uniqueKinds = [...new Set(rawKinds)].sort((a, b) => {
        const ia = KIND_ORDER.indexOf(a);
        const ib = KIND_ORDER.indexOf(b);
        return (ia < 0 ? 99 : ia) - (ib < 0 ? 99 : ib);
      });
      if (uniqueKinds.length > 1) {
        const device = sourceName();
        const labels = [];
        for (const k of uniqueKinds) {
          const text = typeof host.kindLabel === 'function' ? host.kindLabel(k) : k;
          if (text && !labels.includes(text)) labels.push(text);
        }
        const suffix = window.JournalI18n.list(labels);
        const name = device ? (suffix ? device + ' · ' + suffix : device) : (suffix || device);
        return { name: sourceNames.get(source) || name, kind: 'multi' };
      }
      return {
        name: sourceNames.get(source) || group[0]?.label || sourceName(),
        kind: group[0]?.kind || 'unknown',
      };
    }
    // A picked source with nothing in view is shown at its entry nearest the
    // time that was.
    function toNearest() {
      const list = timed();
      if (!lane || !list.length || list.some(r => inWindow(r, at, at + span))) return false;
      const away = r => Math.max(r.start - cursor, cursor - r.end + 1, 0);
      position(list.reduce((nearest, r) => away(r) < away(nearest) ? r : nearest).start);
      return true;
    }
    function pickSource() {
      const choices = lane && !sources.includes(lane) ? [lane, ...sources] : sources;
      const options = ['', ...choices].map(source => {
        const group = source ? rows.filter(r => r.source === source) : rows;
        const { name, kind } = sourcePresentation(source, group);
        const b = button('', () => {
          dialog.close();
          lane = source;
          line = 0;
          filterChanged(toNearest());
        }, 'option');
        b.dataset.kind = kind;
        b.append(glyph(kind), element('span', 'name', name), element('b', 'count', source ? group.length : counted(group).length));
        return pressed(b, lane === source);
      });
      showDialog('sources', ...options);
    }
    function pickTime() {
      const form = element('form', 'time-form');
      const label = element('label', 'time-label', render('time'));
      label.setAttribute('for', 'trBrowseTime');
      const time = element('input', 'time-input');
      time.id = 'trBrowseTime';
      time.type = 'time';
      time.required = true;
      time.value = host.clockValue(cursor);
      const go = element('button', 'go', render('go'));
      go.type = 'submit';
      form.append(label, box('time-row', time, go));
      form.addEventListener('submit', e => {
        e.preventDefault();
        dialog.close();
        seek(minutes(time.value));
      });
      showDialog('window', form, ...spans.map((length, i) =>
        pressed(button(render(['quarter', 'half', 'hour', 'four', 'day'][i]), () => {
          dialog.close();
          move(cursor, length);
        }, 'option'), length === span)), ...(rows.length && !host.state().partial ? [stretchRow()] : []));
    }
    function stretchRow() {
      const row = button(host.stretch.label(), () => {
        dialog.close();
        host.stretch.open(at, at + span);
      }, 'option tr-b-stretch', '');
      row.append(glyph('trash'), element('span', 'name', host.stretch.label()));
      return row;
    }

    function coverage(data) {
      const slider = element('input', 'slider');
      slider.type = 'range';
      slider.min = '0';
      slider.max = '1439';
      slider.value = String(cursor);
      slider.setAttribute('aria-label', render('choose'));
      slider.setAttribute('aria-valuetext', clock(cursor));
      const marks = element('div', 'marks');
      marks.dir = 'ltr';
      marks.setAttribute('aria-hidden', 'true');
      const tracks = lane ? [lane] : sources;
      for (const r of data) {
        const mark = element('i', 'mark');
        mark.dataset.kind = r.kind;
        mark.style.left = r.start / 14.4 + '%';
        mark.style.width = (r.end - r.start) / 14.4 + '%';
        const height = Math.min(85 / tracks.length, 22);
        mark.style.top = (tracks.indexOf(r.source) + .5) * 100 / tracks.length - height / 2 + '%';
        mark.style.height = height + '%';
        marks.append(mark);
      }
      const region = element('span', 'region');
      region.style.left = at / 14.4 + '%';
      region.style.width = span / 14.4 + '%';
      // The fill represents elapsed time. Give short windows a wider handle
      // without magnifying the interval or cropping the grip at midnight.
      const grip = element('span', 'grip');
      const width = 'max(32px, ' + Math.max(span, Math.min(span * 2, 120)) / 14.4 + '%)';
      grip.style.width = width;
      grip.style.left = 'clamp(0px, ' + (at + span / 2) / 14.4 + '% - ' + width + ' / 2, 100% - ' + width + ')';
      const tip = element('output', 'tip');
      tip.hidden = true;
      slider.addEventListener('input', () => {
        tip.hidden = false;
        cursorMark.style.left = +slider.value / 14.4 + '%';
        tip.textContent = clock(+slider.value);
        tip.style.left = clamp(+slider.value / 14.4 - 10, 80) + '%';
        slider.setAttribute('aria-valuetext', tip.textContent);
      });
      function commitTime() {
        if (!slider.isConnected) return;
        seek(+slider.value);
        root.querySelector('.tr-b-slider')?.focus({ preventScroll: true });
      }
      slider.addEventListener('change', commitTime);
      // WebKit can end a tap with input alone. A native change has already
      // replaced this slider by the next frame, so it wins when present.
      slider.addEventListener('touchend', () => {
        if (!tip.hidden) window.requestAnimationFrame(commitTime);
      });
      slider.addEventListener('touchcancel', () => {
        slider.value = String(cursor);
        cursorMark.style.left = cursor / 14.4 + '%';
        slider.setAttribute('aria-valuetext', clock(cursor));
        tip.hidden = true;
      });
      const cursorMark = element('span', 'cursor');
      cursorMark.style.left = cursor / 14.4 + '%';
      marks.append(region, grip, cursorMark);
      if (host.now() !== null) marks.append(element('span', 'nowline'));
      const ticks = box('bar', ...['00', '04', '08', '12', '16', '20', '24'].map(t => element('span', '', shortClock(t * 60, t))));
      ticks.dir = 'ltr';
      slider.dir = 'ltr';
      return box('coverage', marks, box('scrub', slider), tip, ticks);
    }

    // Where now is, on today: on the strip, in its hour, and in the list when
    // the open window holds it. The minute's tick moves it and nothing else.
    const nowText = () => window.JournalI18n.render('journal.window.transcripts.visible.text.now');
    function placeNow() {
      const now = host.now();
      const line = root.querySelector('.tr-b-nowline');
      if (line && now === null) line.remove();
      else if (line) line.style.left = now / 14.4 + '%';
      for (const cell of wrap.querySelectorAll('.tr-b-hour')) {
        const tag = cell.querySelector('.tr-b-nowtag');
        const here = now !== null && Number(cell.dataset.hour) === Math.floor(now / 60);
        if (tag && !here) tag.remove();
        else if (here && !tag) cell.querySelector('time').after(element('span', 'nowtag', nowText()));
      }
      const list = root.querySelector('.tr-b-list');
      let mark = list?.querySelector('.tr-b-now');
      if (!list || picking || now === null || now < at || now >= at + span) {
        mark?.remove();
        return;
      }
      mark ||= element('div', 'now', nowText());
      const next = [...list.children].find(el => el !== mark && el.dataset.start !== undefined && +el.dataset.start > now);
      if (next) {
        if (mark.nextElementSibling !== next) next.before(mark);
      } else if (list.lastElementChild !== mark) list.append(mark);
    }

    function cueText(cue, style, text, asCue = false) {
      const el = element('span', cue || asCue ? 'cue' : 'source', text);
      // A meeting title, notes and summary also use the audio modality.
      if (style !== 'card' && cue?.modality === 'audio' && cue.provenance === 'recorded' && cue.clock) {
        el.setAttribute('dir', 'auto');
        if (cue.tab === 'transcript') {
          const parts = window.JournalFormat.speechParts(text, { speaker: true });
          if (parts.labels.length) el.replaceChildren(element('bdi', '', parts.labels[0]), ' ' + parts.text);
        }
      }
      return el;
    }

    function cueFor(r) {
      const lines = preview.get(r.id)?.lines || [];
      return lines[Math.min(lines.length - 1, mode === 'previews' ? line : 0)];
    }
    // Native lazy loading can fetch an entire horizontally scrolling strip.
    // Start a still only when it comes into view, including in a disclosure.
    const stills = new IntersectionObserver(entries => {
      for (const { target, isIntersecting } of entries) {
        if (!isIntersecting || !target.isConnected) continue;
        host.whenNamed(() => {
          stills.unobserve(target);
          if (target.isConnected) target.src = target.dataset.src;
        });
      }
    });
    function thumbnail(parent, r) {
      const src = r.seg?.visual?.thumb_url || preview.get(r.id)?.image;
      if (!src || !src.startsWith('/app/transcripts/api/browser/thumb/')) return;
      const img = element('img', 'photo');
      img.alt = '';
      img.loading = 'lazy';
      img.decoding = 'async';
      img.addEventListener('error', () => img.remove(), { once: true });
      img.dataset.src = src;
      parent.append(img);
      stills.observe(img);
    }
    function tile(r, style, keep = false) {
      const choosing = picking && listed.includes(r);
      const b = button('', () => {
        if (choosing) {
          const on = !host.pick.has(r.seg);
          if (!on || host.pick.size() < pickLimit) host.pick.set([r.seg], on);
          paintPicks();
        } else open(r, keep, style === 'thumb', b);
      }, style);
      if (choosing) b.setAttribute('role', 'checkbox');
      // A body row holds nothing to choose.
      else b.disabled = picking;
      if (choice(r)) b.setAttribute('aria-current', 'true');
      b.dataset.kind = r.kind;
      b.dataset.row = r.id;
      // The list's own row for it. A strip or the reader can show it as well.
      if (style !== 'thumb' && !keep) b.dataset.place = r.id;
      const media = element('span', 'media');
      thumbnail(media, r);
      // While choosing, a card stands for its own entry alone.
      const group = !choosing && r.photo && (style === 'card' || style === 'thumb') && burst(r.seg);
      // Keep every frame reachable. Only the leading card of a group
      // identified by the journal offers a contact sheet.
      const first = group && identity(group[0]) === r.id;
      if (first && style === 'card') {
        media.classList.add('tr-b-sheet');
        for (const seg of group.slice(1, 4)) thumbnail(media, { seg, id: identity(seg) });
      }
      function paint() {
        const cue = cueFor(r);
        const data = preview.get(r.id);
        // Rows are ordered by when each one starts, so that is the time shown.
        const time = element('time', 'clock', segmentClock(r));
        const icon = glyph(r.kind);
        const label = element('span', 'source', r.label);
        const words = element('span', 'words');
        if (data?.state === 'unavailable' && r.title) {
          words.append(element('small', 'by', render('missing')));
        } else if (data?.state === 'analyzing' || data?.state === 'pending') {
          words.append(element('small', 'by', window.JournalI18n.render('journal.window.transcripts.analysis.state.' + data.state)));
        } else if (data?.incomplete || data?.state === 'failed' || data?.state === 'waiting_for_language') {
          words.append(element('small', 'by', host.stateLabel(r.seg) || render('missing')));
        }
        // A generated description of a single still is available in the
        // reader. Keep captions, stepped text and incomplete states visible.
        const stillOnly = r.kind === 'image' && cue?.provenance === 'described'
          && data.lines.length === 1 && data.state === 'ready' && !data.incomplete;
        words.classList.toggle('tr-b-still-only', stillOnly);
        // A list row's label sits beside the source and speaks for the whole
        // entry, so one file without contents does not label a folder with some.
        const someContents = style === 'row' && cue?.modality === 'folder_activity' && r.seg?.folder?.content_count > 0;
        if (cue?.by && !someContents) {
          const by = element('small', 'by', cue.by);
          if (style === 'row') label.append(by);
          else words.append(by);
        }
        words.append(cueText(cue, style, cue?.text || r.title || (data ? render('missing') : ''), r.seg?.place));
        if (style !== 'card') {
          media.querySelector('.tr-b-glyph')?.remove();
          media.prepend(icon);
        }
        if (!r.seg?.visual?.thumb_url && data?.image && !media.querySelector('img')) thumbnail(media, r);
        const amount = first ? [element('b', 'amount', group.length)] : [];
        if (style !== 'thumb') label.append(...amount);
        // The count has its own corner, so the time has the width to itself.
        if (style === 'thumb') b.replaceChildren(media, ...amount, time);
        else if (style === 'card') b.replaceChildren(box('lead', icon, time), media, words, label);
        else if (r.start === null) b.replaceChildren(media, box('copy', label, words));
        else b.replaceChildren(time, media, box('copy', label, words), choosing ? '' : glyph('right'));
        if (choosing) {
          b.prepend(element('span', 'check'));
          paintPick(b, r);
        }
      }
      paint();
      if (r.seg && style !== 'thumb') slots.set(b, { r, paint });
      if (r.seg?.locationRow && !choosing) {
        const link = element('a', 'map-link', window.JournalI18n.render('journal.window.transcripts.link.label.open.in.map'));
        link.href = host.locationMapHref(r.seg);
        link.setAttribute('aria-label', link.textContent);
        link.title = link.textContent;
        link.replaceChildren(glyph('map'));
        return box('location', b, link);
      }
      return b;
    }

    function paintPick(b, r) {
      b.setAttribute('aria-checked', String(host.pick.has(r.seg)));
      const note = host.pick.note(r.seg);
      b.querySelector('.tr-b-note')?.remove();
      if (note) b.append(element('span', 'note', note));
    }
    function paintPicks() {
      const byId = new Map(listed.map(r => [r.id, r]));
      for (const b of root.querySelectorAll('.tr-b-scroll [role="checkbox"]')) paintPick(b, byId.get(b.dataset.row));
      const bar = root.querySelector('.tr-b-picks');
      if (!bar) return;
      const { words } = host.pick;
      const count = host.pick.size();
      const on = bar.contains(document.activeElement);
      const done = button(words.done, () => {
        host.pick.stop();
        focusFoot();
      }, 'done');
      const partial = Boolean(host.state().partial);
      const all = button(words.selectAll, () => {
        if (host.state().partial) return;
        const more = listed.filter(r => !host.pick.has(r.seg)).slice(0, pickLimit - host.pick.size());
        host.pick.set(more.map(r => r.seg), true);
        paintPicks();
      }, 'all');
      const remove = button(words.delete, () => host.pick.remove(), 'remove');
      const most = partial || count >= Math.min(listed.length, pickLimit);
      bar.replaceChildren(...(most ? [] : [all]), ...(count ? [element('span', '', host.pick.count(count)), remove] : []), done);
      // A press swaps the buttons under it.
      if (on) (count ? remove : bar).focus({ preventScroll: true });
    }
    function startPicks() {
      if (current) {
        host.clear();
        current = returnWindow = null;
        reading = false;
        writeAddress(true, true);
      }
      host.pick.start();
      root.querySelector('.tr-b-picks')?.focus({ preventScroll: true });
    }

    function lineControls() {
      const bar = root.querySelector('.tr-b-lines');
      if (!bar) return;
      const count = shown.reduce((max, r) => Math.max(max, preview.get(r.id)?.lines.length || 0), 0);
      bar.hidden = count < 2;
      if (bar.hidden) return;
      const step = delta => {
        line = clamp(line + delta, count - 1);
        writeAddress();
        for (const { paint } of slots.values()) paint();
        lineControls();
        const buttons = bar.querySelectorAll('button');
        (buttons[delta > 0 ? 1 : 0].disabled ? bar.querySelector('button:not(:disabled)') : buttons[delta > 0 ? 1 : 0]).focus();
      };
      bar.replaceChildren(arrow('before', -1, step, line === 0),
        element('span', '', render('line', { line: String(Math.min(line + 1, count)), total: String(count) })),
        arrow('after', 1, step, line >= count - 1));
    }

    function stopPreviews() {
      controller?.abort();
      observer?.disconnect();
      ctx.clearTimeout(batchTimer);
    }
    function cancelPreviews() {
      stopPreviews();
      stills.disconnect();
      slots.clear();
    }
    // What had no answer is asked for again, where it stands.
    function again() {
      if (failures.size) {
        failures.clear();
        retriedRevision = '';
        stopPreviews();
        watchTiles();
      }
      if (dialog.open) retryWeek?.();
    }
    // Visible tiles share a batch, even when the same picture occurs on the
    // strip and in the list. Scrolling queues the next batch, never a fan-out.
    function watchTiles() {
      controller = new AbortController();
      const { signal } = controller;
      const pending = new Map();
      let busy = false;
      const error = root.querySelector('.tr-b-failed');
      const syncError = () => {
        error.hidden = ![...slots.values()].some(({ r }) => failures.has(r.id));
      };
      async function flush() {
        if (busy || signal.aborted) return;
        const needed = [...new Set(pending.values())].filter(r => (!preview.has(r.id) || stale.has(r.id)) && !failures.has(r.id));
        if (!needed.length) return;
        const request = needed.slice(0, batchLimit);
        busy = true;
        try {
          const { items: result, staleRevision } = await readPreviews(host, displayDay, request, signal);
          if (signal.aborted) return;
          if (staleRevision) {
            const revKey = displayDay + '|' + (host.state().revision || '');
            // A redraw can replace the tile observer during the read.
            // Every batch waits, but only the first starts a refresh.
            const retry = retriedRevision !== revKey;
            retriedRevision = revKey;
            await host.refreshInventory(retry);
            if (signal.aborted || retry) return;
            for (const r of request) failures.add(r.id);
          } else {
            for (const r of request) {
              stale.delete(r.id);
              if (result.has(r.id)) preview.set(r.id, result.get(r.id));
              else failures.add(r.id);
            }
            const whole = wholeRow();
            for (const { r, paint } of slots.values()) if (request.includes(r)) paint();
            whole?.scrollIntoView({ block: 'nearest' });
            if (whole?._returnedAt != null) whole._returnedAt = whole.closest('.tr-b-scroll').scrollTop;
            lineControls();
          }
        } catch (err) {
          if (signal.aborted) return;
          for (const r of request) failures.add(r.id);
          console.warn('transcripts: preview batch failed', err);
        } finally {
          busy = false;
          if (!signal.aborted) {
            syncError();
            if (pending.size) batchTimer = ctx.setTimeout(flush, 20);
          }
        }
      }
      observer = new IntersectionObserver(entries => {
        if (signal.aborted) return;
        for (const entry of entries) {
          if (entry.isIntersecting) pending.set(entry.target, slots.get(entry.target).r);
          else pending.delete(entry.target);
        }
        ctx.clearTimeout(batchTimer);
        batchTimer = ctx.setTimeout(flush, 60);
      }, { rootMargin: '80px' });
      for (const [el, { r }] of slots) if (!preview.has(r.id) || stale.has(r.id)) observer.observe(el);
      syncError();
      lineControls();
    }
    function cameUpEmpty(r) {
      const states = Object.values(r.seg?.data_state || {});
      return states.length > 0 && states.every(state => state === 'empty');
    }
    function hours(data, compact = false) {
      const grid = box('hours');
      for (let hour = 0; hour < 24; hour++) {
        const m = hour * 60;
        // One that only just runs in from the hour before stays with that hour.
        const set = data.filter(r => inWindow(r, m, m + 60) && (r.start >= m || endsAt(r) >= (m + RUNS_ON) * 60));
        const cell = button('', () => move(m, 60), 'hour');
        cell.dataset.hour = hour;
        // An entry counts once, in the hour it starts, though every hour a
        // long one runs on into shows it.
        const starts = data.filter(r => Math.floor(r.start / 60) === hour).length;
        // The short label takes the full one's place where the column is narrow.
        const time = element('time', '', clock(m));
        const brief = hourClock(m);
        if (brief) time.replaceChildren(element('span', 'full', clock(m)), element('span', 'brief', brief));
        const title = box('bar', time, element('span', 'count', starts));
        cell.append(title);
        if (cursor >= m && cursor < m + 60) cell.setAttribute('aria-current', 'true');
        // A recording with nothing in it speaks for the hour only when nothing else can.
        const clue = set.find(r => r.photo) || set.find(r => !r.seg?.locationRow && !cameUpEmpty(r))
          || set.find(r => r.seg?.locationRow) || set[0];
        if (clue) {
          const hint = box('hint');
          const paint = () => {
            const cue = cueFor(clue);
            hint.replaceChildren();
            if (cue?.by) hint.append(element('small', 'by', cue.by));
            hint.append(cueText(cue, 'hour', cue?.text || clue.title || clue.label));
            thumbnail(hint, clue);
          };
          paint();
          if (clue.seg && !clue.photo && !clue.seg.locationRow) slots.set(cell, { r: clue, paint });
          cell.append(hint);
          const mix = box('mix');
          mix.setAttribute('aria-hidden', 'true');
          for (const kind of new Set(set.map(r => r.kind))) {
            const swatch = element('i');
            swatch.dataset.kind = kind;
            mix.append(swatch);
          }
          cell.append(mix);
        } else cell.classList.add('tr-b-quiet');
        grid.append(cell);
      }
      return grid;
    }
    function ledger(data, incomplete) {
      const list = box(mode === 'previews' ? 'cards' : 'list');
      let end = at;
      const gap = (from, to) => element('div', 'break',
        render(lane ? 'gap.source' : 'gap.span', { span: window.JournalFormat.clockSpan(clock(from), clock(to)) }));
      for (const r of shown) {
        if (r.start - end >= 10 && !incomplete) list.append(gap(end, r.start));
        const entry = tile(r, mode === 'list' ? 'row' : 'card');
        entry.dataset.start = r.start;
        list.append(entry);
        end = Math.max(end, r.end);
      }
      if (!shown.length && !incomplete) {
        const before = data.filter(r => r.start < at).at(-1);
        const after = data.find(r => r.start >= at + span);
        const blank = box('blank', element('p', '', render(!lane ? 'gap' : pool().length ? 'filtered' : 'absent')));
        const go = (r, e) => picking ? seek(r.start) : open(r, false, false, e.currentTarget);
        if (before) blank.append(button(render('past', { time: segmentClock(before) }), e => go(before, e)));
        if (after) blank.append(button(render('future', { time: segmentClock(after) }), e => go(after, e)));
        if (lane) blank.append(button(render('all'), () => { lane = ''; filterChanged(); }));
        list.append(blank);
      }
      return list;
    }
    function compare() {
      showDialog('week', element('p', '', windowText()));
      weekRead = new AbortController();
      const { signal } = weekRead;
      const params = new URLSearchParams({ from_min: at, to_min: at + span });
      if (lane) params.set('stream', lane);
      const url = '/app/transcripts/api/browser/compare/' + displayDay + '?' + params;
      const queue = [];
      const failed = new Set();
      let active = 0;

      // Keep each date in place, including empty days. A slow read occupies
      // one slot while the other can keep filling in the rest of the week.
      function enqueue(row) {
        failed.delete(row);
        row.b.disabled = true;
        row.b.replaceChildren(element('b', '', row.title), element('span', '', render('loading')));
        queue.push(row);
      }
      function pump() {
        while (!signal.aborted && dialog.open && active < 2 && queue.length) {
          active++;
          readDate(queue.shift());
        }
      }
      async function readDate(row) {
        const { day, title, b } = row;
        try {
          const response = await host.read(url + '&days=' + day, { signal });
          if (signal.aborted || !dialog.open) return;
          const d = response.days.find(result => result.day === day);
          if (!d) throw new Error('Missing comparison day');
          const cues = box('copy', element('b', '', title));
          // A day with only an entry that began earlier has something to show
          // and nothing to count.
          if (d.count) cues.append(element('span', 'source', entryCount(d.count)));
          else if (!d.streams?.length) cues.append(element('span', 'source', render('none')));
          for (const c of d.cues || []) {
            const by = provenance(c);
            if (by) cues.append(element('small', 'by', by));
            cues.append(element('span', 'cue', c.text));
          }
          b.replaceChildren(cues);
          if (d.visual?.thumb_url) {
            const media = box('media');
            thumbnail(media, { seg: d });
            b.append(media);
          }
          pressed(b, day === displayDay);
        } catch (err) {
          if (signal.aborted || !dialog.open) return;
          failed.add(row);
          b.replaceChildren(box('copy', element('b', '', title),
            element('span', 'source', err.serverMessage || render('compareerror'))),
            element('span', '', render('retry')));
        } finally {
          active--;
          if (!signal.aborted && dialog.open) {
            b.disabled = false;
            pump();
          }
        }
      }
      const start = window.DateNav.weekStart(displayDay);
      const today = host.todayKey();
      for (let i = 0; i < 7; i++) {
        const day = window.DateNav.stepDay(start, i);
        if (day > today && day !== displayDay) continue;
        const row = { day, title: window.DateNav.controlLabel(day) };
        row.b = button('', () => {
          if (failed.has(row)) {
            enqueue(row);
            pump();
            return;
          }
          dialog.close();
          if (displayDay === day) return;
          const target = new URL(window.location.href);
          target.searchParams.delete('stream');
          target.searchParams.set('view', 'list');
          const href = '/app/memories/' + day + target.search;
          if (!window.solRouter?.navigate?.(href)) window.location.href = href;
        }, 'option');
        detail.append(row.b);
        enqueue(row);
      }
      retryWeek = () => {
        for (const row of failed) enqueue(row);
        pump();
      };
      pump();
    }

    function step(delta) {
      if (picking) return;
      const list = pool().filter(r => r.seg);
      const i = current ? list.findIndex(choice) : delta < 0 ? list.length : -1;
      if (list[i + delta]) open(list[i + delta]);
    }
    // Panels are cached on tab switches but replaced on a new selection.
    // Keep the same navigation controls in both layouts. Put them back
    // beside the tabs when the selected picture or its pane goes away.
    function resetFilm() {
      const focus = document.activeElement;
      const inside = momentBar.contains(focus);
      films.replaceChildren();
      if (tabs?.parentElement === reader && momentBar.parentElement !== reader) tabs.before(momentBar);
      if (inside && !momentBar.hidden) {
        const control = momentBar.contains(focus) ? focus : momentBar.querySelector('button:not(:disabled)');
        control?.focus({ preventScroll: true });
      }
    }
    function placeFilm() {
      const focus = document.activeElement;
      const shot = reader.querySelector('#tr-tabpanel-image.active .tr-entry-photo .tr-entry-shot-open');
      if (shot && films.childElementCount) {
        if (shot.nextElementSibling !== momentBar) shot.after(momentBar);
      } else if (tabs?.parentElement === reader && momentBar.parentElement !== reader) tabs.before(momentBar);
      if (momentBar.contains(focus) && document.activeElement !== focus) focus.focus({ preventScroll: true });
      const chosen = films.querySelector('[aria-current="true"]');
      if (chosen) films.scrollLeft = chosen.offsetLeft - (films.clientWidth - chosen.offsetWidth) / 2;
    }
    function readerControls() {
      const list = pool().filter(r => r.seg);
      const index = list.findIndex(choice);
      nav.hidden = nearby.hidden = !current;
      wrap.classList.toggle('tr-has-entry', !!current);
      wrap.classList.toggle('tr-reading', !!current && reading);
      if (!current) {
        around = null;
        return;
      }
      const details = button(window.JournalI18n.render('journal.window.shared.app.disclosure.label.show.details'), () => {
        reader.scrollTop = 0;
        const title = reader.querySelector('.tr-title');
        title.tabIndex = -1;
        title.focus({ preventScroll: true });
      }, 'details', '');
      details.append(glyph('top'));
      if (current.start !== null) details.append(element('span', 'return-time', clock(cursor)));
      details.hidden = reader.scrollTop < 50;
      const exit = button(render('back'), back, 'back');
      exit.setAttribute('aria-label', render('back') + ' · ' + window.DateNav.controlLabel(displayDay));
      exit.title = render('back');
      const date = window.DateNav.controlLabel(displayDay, undefined, true);
      exit.replaceChildren(glyph('close'), glyph('left'), element('span', 'back-name', date));
      const position = render('position', { current: String(index + 1), total: String(list.length) });
      const compact = element('span', 'compact', (index + 1) + ' / ' + list.length);
      compact.setAttribute('aria-hidden', 'true');
      const steps = box('steps',
        arrow('prev', -1, step, index <= 0, 'up'), element('span', 'position', position), compact,
        arrow('next', 1, step, index < 0 || index >= list.length - 1, 'down'));
      steps.setAttribute('role', 'group');
      steps.setAttribute('aria-label', position);
      nav.replaceChildren(exit, details, steps);
      if (header) nav.insertBefore(header, details);
      const kept = around?.id === current.id ? around.group.open : null;
      around = null;
      nearby.replaceChildren();
      if (current.start === null) return;
      const group = current.photo && burst(current.seg);
      if (group) {
        const frames = new Map(rows.map(r => [r.id, r]));
        for (const seg of group) {
          const frame = frames.get(identity(seg));
          const item = tile(frame, 'thumb');
          if (Number.isFinite(seg.start_sec)) {
            item.querySelector('time').textContent = clock(frame.start, seg.start_sec % 60);
          }
          films.append(item);
        }
        placeFilm();
      }
      const others = rows.filter(r => !choice(r) && inWindow(r, cursor, cursor + 1));
      if (others.length) {
        const group = element('details');
        // Where the entry takes the day's place, the list would fill the screen before it.
        group.open = kept ?? (current.photo && !host.opensAsPage());
        const summary = element('summary');
        summary.append(element('b', '', render('at', { time: clock(cursor) })));
        summary.append(element('span', '', render('nearby')), element('span', 'count', others.length));
        group.append(summary);
        for (const r of others) group.append(tile(r, 'row', true));
        nearby.append(group);
        around = { id: current.id, group };
      }
    }

    reader.addEventListener('scroll', () => {
      const details = nav.querySelector('.tr-b-details');
      if (details) details.hidden = reader.scrollTop < 50;
    }, { passive: true });

    function remember() {
      const list = root.querySelector('.tr-b-scroll');
      const strip = root.querySelector('.tr-b-strip');
      if (list && list.clientHeight) scroll = list.scrollTop;
      if (strip && strip.clientWidth) stripLeft = strip.scrollLeft;
    }

    function place() {
      if (left) return left;
      remember();
      return { scroll, stripLeft, returnWindow, untimed: Boolean(root.querySelector('.tr-b-untimed')?.open) };
    }

    // Only a day that lists nothing asks, and only once.
    function readEmptiness() {
      if (rows.length || host.state().partial || blank?.day === displayDay) return;
      const asked = blank = { day: displayDay, is: null };
      host.emptiness().then(is => {
        if (blank !== asked || !is || rows.length || host.state().dayLoad !== 'ready') return;
        asked.is = is;
        draw();
      }, err => {
        if (err?.name !== 'AbortError') console.warn('transcripts: whether the journal is empty was not read:', err);
      });
    }
    function firstEntryInvite({ waiting }) {
      const invite = box('start', glyph('clock'), element('h2', '', render('start.heading')),
        element('p', '', render(waiting ? 'start.waiting' : 'start.invite')));
      if (!waiting) {
        const link = element('a', '', window.JournalI18n.render('journal.window.year.copy.empty.action.see.your.sources'));
        link.href = '/app/sources/';
        invite.append(link);
      }
      return invite;
    }

    // A redraw replaces every control. The one holding the focus is found again
    // by what it stands for, or the nearest one that is left.
    function focusHeld() {
      const el = document.activeElement;
      if (!el || !root.contains(el)) return null;
      const name = el.className.split(' ').find(cls => cls.startsWith('tr-b-'));
      const label = el.getAttribute('aria-label');
      const { row, hour } = el.dataset;
      const href = el.getAttribute('href');
      return () => {
        const same = (name || label) && Array.from(root.querySelectorAll(name ? '.' + name : 'button')).find(b => b.dataset.row === row
          && b.dataset.hour === hour && b.getAttribute('href') === href && (row || b.getAttribute('aria-label') === label));
        if (same && !same.disabled) {
          givingBack = true;
          same.focus({ preventScroll: true });
          givingBack = false;
        } else focusFirst('.tr-b-picks', '.tr-b-time');
      };
    }
    // Keep a whole row in view as its words arrive, for keyboard focus and
    // also on return by touch. Let go as soon as the owner scrolls on.
    function wholeRow() {
      const list = root.querySelector('.tr-b-scroll');
      const row = document.activeElement;
      if (!list?.contains(row)) return null;
      if (row._returnedAt != null && row._returnedAt !== list.scrollTop) row._returnedAt = null;
      if (row._returnedAt === null) return null;
      if (row._returnedAt == null && !row.matches('[data-row]:focus-visible')) return null;
      const at = row.getBoundingClientRect();
      const { top } = list.getBoundingClientRect();
      return at.top >= top - 1 && at.bottom <= top + list.clientHeight + 1 ? row : null;
    }
    // What the owner is looking at stays where it is when rows come or go above
    // it: the first row in view that is still listed keeps its place.
    function placeHeld() {
      const list = root.querySelector('.tr-b-scroll');
      // At its top the list shows what's new there, unless entries are being chosen.
      if (!list?.clientHeight || !(picking || list.scrollTop)) return null;
      const { top } = list.getBoundingClientRect();
      const seen = Array.from(list.querySelectorAll('[data-row]'), el => {
        const at = el.getBoundingClientRect();
        return { id: el.dataset.row, from: at.top - top, to: at.bottom - top };
      }).filter(el => el.to > 0 && el.from < list.clientHeight);
      return next => {
        const now = new Map(Array.from(next.querySelectorAll('[data-row]')).map(el => [el.dataset.row, el]));
        const kept = seen.find(el => now.has(el.id));
        if (kept) next.scrollTop += now.get(kept.id).getBoundingClientRect().top - next.getBoundingClientRect().top - kept.from;
      };
    }
    function draw(reset = false, reveal = false, untimedOpen = false) {
      const state = host.state();
      picking = state.picking;
      const refocus = !reset && focusHeld();
      const keepPlace = !reset && !reveal && placeHeld();
      const expanded = untimedOpen || (!reset && root.querySelector('.tr-b-untimed')?.open);
      if (!reset) remember();
      cancelPreviews();
      root.replaceChildren();
      resetFilm();
      nearby.replaceChildren();
      overview.replaceChildren();
      const ready = state.dayLoad === 'ready';
      wrap.classList.toggle('tr-b-ready', ready);
      drawAnnouncedPartial = false;
      if (!ready) {
        nav.hidden = nearby.hidden = true;
        return;
      }
      const unreadable = Array.isArray(state.unreadable) ? state.unreadable : [];
      const partial = unreadable.length > 0;
      if (!partial) {
        partialDetailsOpen = false;
        if (hadPartialForDay) {
          hadPartialForDay = false;
          announcedPartialSig = '';
          announceLive(render('partial.resolved'));
          drawAnnouncedPartial = true;
        }
      } else {
        hadPartialForDay = true;
        const sig = displayDay + '|' + unreadable.length;
        if (sig !== announcedPartialSig) {
          announcedPartialSig = sig;
          announceLive(partialSummaryText(unreadable.length));
          drawAnnouncedPartial = true;
        }
      }
      const invited = !rows.length && !partial && blank?.day === displayDay && blank.is;
      wrap.classList.toggle('tr-b-empty', Boolean(invited));
      if (invited) {
        nav.hidden = nearby.hidden = true;
        wrap.classList.remove('tr-b-map', 'tr-has-entry', 'tr-reading');
        root.append(firstEntryInvite(invited));
        return;
      }
      if (partial) {
        root.append(partialBanner(unreadable));
        if (!rows.length) {
          const notice = host.linkNotice();
          if (notice) root.append(box('notice', notice, button(render('close'), back, 'arrow', '×')));
          root.dataset.mode = mode;
          wrap.classList.remove('tr-b-map');
          readerControls();
          if (refocus) refocus();
          return;
        }
      }
      const data = timed();
      const untimed = pool().filter(r => r.start === null);
      const onlyDates = !data.length && untimed.length > 0;
      shown = data.filter(r => inWindow(r, at, at + span));
      listed = (onlyDates ? untimed : shown).filter(r => r.seg);
      if (picking) {
        if (mode === 'hours') mode = 'list';
        host.pick.keep(listed.map(r => r.seg));
      }
      const views = box('views');
      for (const name of modes) {
        if (picking && name === 'hours') continue;
        const b = pressed(button(render(name), () => {
          mode = name;
          scroll = 0;
          writeAddress();
          draw(true, true);
          root.querySelector('.tr-b-views [aria-pressed="true"]').focus({ preventScroll: true });
        }), mode === name);
        b.setAttribute('aria-label', render(name));
        b.replaceChildren(glyph(name === 'previews' ? 'image' : name), element('span', 'view-name', render(name)));
        views.append(b);
      }
      const source = button('', pickSource, 'sources');
      const { name } = sourcePresentation(lane, pool());
      const said = element('span', 'said');
      said.append(element('span', 'count', entryCount(counted(pool()).length)), ' ', element('span', 'source', name));
      source.append(glyph('filter'), said);
      pressed(filter, !!lane);
      // The views come first, so they stay put when the page under them widens.
      const toolbar = box('bar');
      if (!onlyDates) toolbar.append(views);
      toolbar.append(pressed(source, !!lane));
      root.append(toolbar);
      if (!onlyDates) root.append(coverage(data));

      if (mode === 'list') {
        const photos = data.filter(r => r.photo);
        if (photos.length && !picking) {
          const strip = box('strip');
          strip.setAttribute('aria-label', render('photos'));
          for (const r of photos) strip.append(tile(r, 'thumb'));
          root.append(strip);
          const windowKey = JSON.stringify([displayDay, lane, at, span]);
          if (stripWindow !== windowKey && strip.clientWidth) {
            const index = photos.findIndex(r => r.start >= at);
            const el = strip.children[index < 0 ? photos.length - 1 : index];
            stripLeft = Math.max(0, el.offsetLeft - strip.clientWidth / 3);
            stripWindow = windowKey;
          }
          strip.scrollLeft = stripLeft;
        }
      }
      const shift = delta => move(at + delta * span, span, true);
      if (!onlyDates && mode !== 'hours') {
        const time = button(windowText(), pickTime, 'time');
        time.append(glyph('down'));
        root.append(box('bar', arrow('earlier', -1, shift, at === 0), time,
          arrow('later', 1, shift, at + span === 1440)));
      }
      if (!onlyDates && mode === 'previews') root.append(box('lines'));
      const failed = box('failed', element('span', '', render('previewserror')),
        button(render('retry'), () => {
          again();
          // The button goes with the line it is on.
          (root.querySelector('.tr-b-time') || root.querySelector('.tr-b-sources'))?.focus({ preventScroll: true });
        }));
      failed.hidden = true;
      root.append(failed);
      const list = box('scroll');
      list.dataset.placeScroll = 'list';
      const incomplete = state.locationLoad !== 'ready';
      if (incomplete) {
        list.append(state.locationLoad === 'error'
          ? box('failed', element('span', '', render('locationerror')), button(render('retry'), host.retryLocation))
          : element('span', 'break', render('loading')));
      }
      const absent = lane && !pool().length;
      if (!onlyDates) list.append(mode === 'hours' && !absent ? hours(data) : ledger(data, incomplete));
      if (untimed.length && (!picking || onlyDates)) {
        const group = element('details', 'untimed');
        group.open = Boolean(expanded) || untimed.some(choice) || !data.length;
        group.append(element('summary', '', render('untimed') + ' (' + untimed.length + ')'));
        for (const r of untimed) group.append(tile(r, 'row'));
        list.prepend(group);
      }
      const notice = host.linkNotice();
      if (notice) list.prepend(box('notice', notice, button(render('close'), back, 'arrow', '×')));
      root.append(list);
      // The other days are asked for by one stream, so a source of several has
      // no such comparison.
      const comparable = !lane || (pool().length ? pool().every(r => r.seg?.stream === lane) : !lane.startsWith('import.') && lane !== '@body');
      if (picking) {
        const bar = box('picks');
        bar.tabIndex = -1;
        root.append(bar);
        paintPicks();
      } else {
        const foot = box('foot');
        if (!onlyDates && comparable) foot.append(button(render('week'), compare, 'week'));
        if (listed.length && (onlyDates || mode !== 'hours')) foot.append(button(host.pick.words.select, startPicks, 'select'));
        if (foot.children.length) root.append(foot);
      }
      root.dataset.mode = mode;
      const map = !onlyDates && !current && mode !== 'hours';
      wrap.classList.toggle('tr-b-map', map);
      if (map) {
        overview.append(element('p', '', render('prompt')), hours(data, true));
      }
      placeNow();
      readerControls();
      list.scrollTop = scroll;
      if (keepPlace) keepPlace(list);
      const activeTile = list.querySelector('[aria-current="true"]');
      if (reveal && list.clientHeight && mode !== 'hours') {
        if (activeTile) {
          list.scrollTop += activeTile.getBoundingClientRect().top - list.getBoundingClientRect().top - 54;
        } else if (cursor > at && list.scrollHeight > list.clientHeight) {
          const target = shown.find(r => inWindow(r, cursor, cursor + 1))
            || shown.find(r => r.start > cursor) || shown.at(-1);
          const el = Array.from(list.querySelectorAll('[data-row]')).find(b => b.dataset.row === target?.id);
          if (el) {
            const delta = el.getBoundingClientRect().top - list.getBoundingClientRect().top;
            if (delta > list.clientHeight * .35) list.scrollTop += delta;
          }
        }
      }
      const thumb = root.querySelector('.tr-b-thumb[aria-current="true"]');
      if (thumb && reveal && thumb.clientWidth) thumb.parentNode.scrollLeft = thumb.offsetLeft - thumb.parentNode.clientWidth / 2 + thumb.clientWidth / 2;
      watchTiles();
      if (refocus) refocus();
    }
    // Where a day opens when its address gives no time: at a linked entry's own
    // time, today at the current hour, and any other day on its hours.
    function openDay(data) {
      const q = new URLSearchParams(window.location.search);
      if (q.has('from')) return;
      const placed = timed();
      const first = placed.find(r => !r.seg?.locationRow) || placed[0];
      const linked = host.linkedMinute();
      position(linked ?? host.now() ?? first?.start ?? data.range.start);
      if (linked === null && !data.today && placed.length && !q.has('view') && !q.has('minute')) mode = 'hours';
      writeAddress();
    }
    function sync(reason) {
      const data = host.state();
      const changed = data.day !== displayDay;
      const was = reason === 'history' && !changed && current?.id;
      if (changed || ['history', 'refresh', 'pending'].includes(reason)) {
        returnWindow = null;
        weekRead?.abort();
        if (dialog.open) dialog.close();
      }
      if (changed || reason === 'history') {
        displayDay = data.day;
        if (changed) {
          preview.clear();
          stale.clear();
          failures.clear();
          retriedRevision = '';
          scroll = stripLeft = 0;
          reading = false;
          partialDetailsOpen = false;
          announcedPartialSig = '';
          hadPartialForDay = false;
        }
        restore();
      }
      collect(data);
      // An address can name one stream of a source shown as one.
      lane = sourceMembers.get(lane) || lane;
      if (reason === 'pending' || reason === 'ready' || reason === 'receipt') {
        preview.clear();
        stale.clear();
        failures.clear();
      }
      if (reason === 'refresh') {
        detail.replaceChildren();
        for (const id of preview.keys()) stale.add(id);
        failures.clear();
        if (data.selected && !current) {
          host.clear();
          writeAddress(false, true);
        }
      }
      if (current) {
        if (lane && current.source !== lane) lane = '';
        if (current.start !== null && !inWindow(current, cursor, cursor + 1)) {
          if (!inWindow(current, at, at + span)) position(current.start);
          else cursor = Math.max(at, current.start);
        }
        reading = true;
      } else reading = false;
      if (reason === 'ready' && !current) openDay(data);
      if (reason === 'receipt') scroll = 0;
      // A back out of an entry leaves the list where it is, not at the time in the address.
      const leaves = was && !current;
      const back = data.dayLoad === 'ready' && left;
      if (back) {
        ({ scroll, stripLeft, returnWindow } = back);
        left = null;
      }
      draw(changed || Boolean(back) || reason === 'receipt' || reason === 'selection',
        changed || reason === 'selection' || (reason === 'history' && !leaves) || reason === 'ready', back?.untimed);
      // And it leads to the entry's row, as its close does. Focus outside of the entry stays.
      const on = document.activeElement;
      if (leaves && (!on || on === document.body || reader.contains(on))) focusRow(was);
      if (data.dayLoad === 'ready') readEmptiness();
    }
    function announcePartial() {
      const unreadable = Array.isArray(host.state().unreadable) ? host.state().unreadable : [];
      if (!unreadable.length || drawAnnouncedPartial) return;
      announceLive(partialSummaryText(unreadable.length));
    }
    const focusPartialRetry = () => focusFirst('.tr-b-partial-retry', '.tr-b-time');
    const focusNoticeRetry = () => focusFirst('.tr-b-notice-retry', '.tr-b-notice .tr-b-arrow', '.tr-b-time');
    const focusNoticeClose = () => focusFirst('.tr-b-notice .tr-b-arrow', '.tr-b-time');
    ctx.onDispose(() => {
      cancelPreviews();
      weekRead?.abort();
      ctx.clearTimeout(liveTimer);
      liveRegion.remove();
      dialog.close();
    });
    return { sync, again, place, resetFilm, placeFilm, back, gone, indexMinutes, revealMoment, scrollToEntry, burst, step,
      placeNow, focusTime, focusFoot, focusPartialRetry, focusNoticeRetry, focusNoticeClose, announcePartial,
      busy: () => dialog.open };
  }

  window.TranscriptBrowser = { mount };
})();
