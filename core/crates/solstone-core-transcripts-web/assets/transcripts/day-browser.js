// SPDX-License-Identifier: AGPL-3.0-only
// Copyright (c) 2026 sol pbc

// A second navigator for the existing reader. Only the Transcripts mount owns
// the day, recordings, media, tabs, linked moments and cancellation on disposal.
(() => {
  'use strict';

  const spans = [15, 30, 60, 240, 1440];
  const validSpan = value => Number.isInteger(value) && value >= 15 && value <= 1440 && value % 15 === 0;
  const modes = ['list', 'previews', 'hours'];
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
  function arrow(key, delta, act, disabled) {
    const b = button(render(key), () => act(delta), 'arrow', delta < 0 ? '‹' : '›');
    b.disabled = disabled;
    return b;
  }
  function pressed(b, on) {
    b.setAttribute('aria-pressed', String(on));
    return b;
  }

  const batchLimit = 24;
  function provenance(cue) {
    if (cue.provenance === 'metadata') return window.JournalI18n.render('journal.window.transcripts.folder.details.only');
    if (cue.provenance === 'described') return render('generated');
    if (cue.provenance === 'extracted') return render('screen');
    return '';
  }

  async function readPreviews(host, day, rows, signal) {
    const pairs = rows.map(r => [r.seg.stream, r.seg.key]);
    const query = new URLSearchParams({ mode: 'picks', picks: JSON.stringify(pairs) });
    const data = await host.read('/app/transcripts/api/browser/window/' + day + '?' + query, { signal });
    if (signal.aborted) return new Map();
    if (data.revision !== host.state().revision) {
      throw new Error('transcripts: inventory changed while reading previews');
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
    return result;
  }

  function mount(ctx, host) {
    const byId = id => document.getElementById(id);
    const toggle = byId('trBrowseToggle');
    const root = byId('trBrowse');
    const wrap = root.closest('.tr-wrap');
    const nav = byId('trBrowseNav');
    const nearby = byId('trBrowseNearby');
    const reader = byId('trContent');
    const overview = box('aside');
    root.parentElement.append(overview);
    const { clock, identity, minutes } = host;
    const dialog = element('dialog', 'dialog');
    wrap.append(dialog);
    const detail = element('div', 'dialog-content');
    const heading = element('h2');
    heading.id = 'trBrowseHeading';
    dialog.setAttribute('aria-labelledby', heading.id);
    dialog.append(box('bar', heading, button(render('close'), () => dialog.close(), 'arrow', '×')), detail);

    let active = false;
    let displayDay = '';
    let mode = 'list', lane = '', at = 0, span = 60, cursor = 0, line = 0;
    let rows = [], sources = [], shown = [], current = null;
    function burst(seg) {
      const group = host.state().groups.find(g => g.stream === seg.stream
        && g.members.length > 1 && g.members.some(m => m.key === seg.key));
      if (!group) return null;
      const keys = new Set(group.members.map(m => m.key));
      const members = rows.filter(r => r.source === group.stream && r.seg && keys.has(r.seg.key));
      return members.length > 1 ? members.map(r => r.seg) : null;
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
        const label = stamp.textContent.trim().match(/^(?:[01]\d|2[0-3]):[0-5]\d/)?.[0];
        if (label && !targets.has(label)) targets.set(label, stamp.closest('.tr-entry') || stamp);
      }
      if (targets.size < 3 || container.textContent.length < 1800) return;
      const jump = element('select', 'jump');
      jump.setAttribute('aria-label', render('minute'));
      jump.append(new Option(render('minute'), ''));
      for (const label of targets.keys()) jump.append(new Option(label, label));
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
    let weekRead;
    const preview = new Map();
    const failures = new Set();
    const slots = new Map();
    let observer, controller, batchTimer;
    const choice = r => r && current && r.id === current.id;
    const pool = () => rows.filter(r => !lane || r.source === lane);
    const timed = () => pool().filter(r => r.start !== null);
    const windowText = () => clock(at) + ' – ' + clock(at + span);
    const segmentClock = r => r.start === null ? render('untimed') : clock(r.start);

    function makeRow(seg) {
      const start = seg.timing === 'date_only' || (!seg.timing && host.untimed(seg)) ? null
        : seg.start_sec != null ? Math.floor(seg.start_sec / 60) : minutes(seg.start);
      const end = seg.end_sec != null ? Math.ceil(seg.end_sec / 60) : minutes(seg.end);
      const point = seg.timing ? seg.timing === 'moment' : seg.locationRow || host.moment(seg);
      return {
        seg, start, end: start === null ? null : point || end === start ? start + 1 : end < start ? 1440 : end,
        id: identity(seg), source: seg.stream, label: [host.label(seg), seg.capture_zone?.label].filter(Boolean).join(' · '),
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
      sources = [...new Set(rows.map(r => r.source))];
      current = data.selected && rows.find(r => r.id === identity(data.selected));
    }

    function writeAddress(push = false, clear = false) {
      const u = new URL(window.location.href);
      const q = u.searchParams;
      if (active) {
        q.set('view', mode);
        q.set('from', String(at));
        q.set('span', String(span));
        q.set('minute', String(cursor));
        if (lane) q.set('source', lane); else q.delete('source');
        if (line) q.set('line', String(line)); else q.delete('line');
      } else {
        for (const key of ['view', 'from', 'span', 'minute', 'source', 'line']) q.delete(key);
      }
      if (clear) {
        q.delete('stream');
        u.hash = '';
      }
      const href = u.pathname + u.search + u.hash;
      if (u.href !== window.location.href) ctx.history[push ? 'push' : 'replace'](href);
    }

    function applyMode(on) {
      active = on;
      wrap.classList.toggle('tr-browsing', on);
      root.hidden = !on;
      toggle.textContent = render(on ? 'original' : 'try');
      toggle.setAttribute('aria-expanded', String(on));
      if (!on) {
        cancelPreviews();
        preview.clear();
        failures.clear();
        overview.replaceChildren();
        dialog.close();
        nav.hidden = nearby.hidden = true;
        wrap.classList.remove('tr-reading', 'tr-has-entry');
        root.replaceChildren();
        reader.scrollTop = 0;
      }
    }
    function restore() {
      const q = new URLSearchParams(window.location.search);
      const next = q.get('view');
      if (!modes.includes(next)) {
        if (active) applyMode(false);
        return;
      }
      applyMode(true);
      const { range } = host.state();
      mode = next;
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
    function open(r, keepMinute = false) {
      if (r.event) return host.openBody(r.event);
      const cue = cueFor(r);
      const minute = cue?.clock ? minutes(cue.clock.slice(0, 2) + ':' + cue.clock.slice(2, 4)) : r.start;
      if (!current && inWindow(r, at, at + span) && cue?.clock && (minute < at || minute >= at + span)) {
        returnWindow = { at, cursor, scroll };
      } else returnWindow = null;
      if (lane && lane !== r.source) lane = '';
      if (minute !== null && !keepMinute) {
        if (!inWindow(r, at, at + span) || (cue?.clock && (minute < at || minute >= at + span))) position(minute);
        else cursor = Math.max(at, Math.min(at + span - 1, minute));
      }
      if (mode === 'hours') mode = 'list';
      remember();
      host.open(r.seg, cue?.tab, keepMinute ? null : cue?.clock);
      reading = true;
      writeAddress();
      reader.scrollTop = 0;
      nav.querySelector('button:not(:disabled)')?.focus({ preventScroll: true });
    }
    function back() {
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
      const previous = Array.from(root.querySelectorAll('.tr-b-scroll [data-row]')).find(el => el.dataset.row === id);
      (previous || root.querySelector('.tr-b-time'))?.focus({ preventScroll: true });
    }

    function showDialog(name, ...nodes) {
      heading.textContent = render(name);
      detail.replaceChildren(...nodes);
      dialog.showModal();
    }
    dialog.addEventListener('close', () => { if (!dialog.open) weekRead?.abort(); });
    function pickSource() {
      const choices = lane && !sources.includes(lane) ? [lane, ...sources] : sources;
      const options = ['', ...choices].map(source => {
        const group = source ? rows.filter(r => r.source === source) : rows;
        const name = source ? group[0]?.label || host.sourceLabel(source) : render('all');
        const b = button(name, () => {
          dialog.close();
          lane = source;
          line = 0;
          filterChanged();
        }, 'option');
        b.append(element('span', 'count', group.length));
        return pressed(b, lane === source);
      });
      showDialog('sources', ...options);
    }
    function pickTime() {
      const form = element('form', 'bar');
      const label = element('label', '', render('time'));
      const time = element('input');
      time.type = 'time';
      time.required = true;
      time.value = clock(cursor);
      label.append(time);
      const go = element('button', '', render('go'));
      form.append(label, go);
      form.addEventListener('submit', e => {
        e.preventDefault();
        dialog.close();
        seek(minutes(time.value));
      });
      showDialog('window', form, ...spans.map((length, i) =>
        pressed(button(render(['quarter', 'half', 'hour', 'four', 'day'][i]), () => {
          dialog.close();
          move(cursor, length);
        }, 'option'), length === span)));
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
        mark.style.top = tracks.indexOf(r.source) * 100 / tracks.length + '%';
        mark.style.height = 85 / tracks.length + '%';
        marks.append(mark);
      }
      const region = element('span', 'region');
      region.style.left = at / 14.4 + '%';
      region.style.width = span / 14.4 + '%';
      const tip = element('output', 'tip');
      tip.hidden = true;
      slider.addEventListener('input', () => {
        tip.hidden = false;
        cursorMark.style.left = +slider.value / 14.4 + '%';
        tip.textContent = clock(+slider.value);
        tip.style.left = clamp(+slider.value / 14.4 - 10, 80) + '%';
        slider.setAttribute('aria-valuetext', tip.textContent);
      });
      slider.addEventListener('change', () => {
        seek(+slider.value);
        root.querySelector('.tr-b-slider')?.focus({ preventScroll: true });
      });
      const cursorMark = element('span', 'cursor');
      cursorMark.style.left = cursor / 14.4 + '%';
      marks.append(region, cursorMark);
      const ticks = box('bar', ...['00', '04', '08', '12', '16', '20', '24'].map(t => element('span', '', t)));
      ticks.dir = 'ltr';
      slider.dir = 'ltr';
      return box('coverage', marks, slider, tip, ticks);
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
        stills.unobserve(target);
        target.src = target.dataset.src;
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
      const b = button('', () => open(r, keep), style);
      if (choice(r)) b.setAttribute('aria-current', 'true');
      b.dataset.kind = r.kind;
      b.dataset.row = r.id;
      const media = element('span', 'media');
      thumbnail(media, r);
      function paint() {
        const cue = cueFor(r);
        const data = preview.get(r.id);
        const time = element('time', 'clock', cue?.clock
          ? cue.clock.slice(0, 2) + ':' + cue.clock.slice(2, 4) : segmentClock(r));
        const icon = element('span', 'glyph');
        const glyph = { audio: 'audio-lines', screen: 'monitor', both: 'monitor', glow: 'sparkles',
          location: 'satellite-dish', body: 'activity', browser: 'book-open', image: 'eye', screenshots: 'monitor' }[r.kind] || 'file-text';
        icon.innerHTML = window.ConveyIcons.svg(glyph);
        icon.setAttribute('aria-hidden', 'true');
        const label = element('span', 'source', r.label);
        const words = element('span', 'words');
        if (data?.state === 'unavailable' && r.title) {
          words.append(element('small', 'by', render('missing')));
        } else if (data?.state === 'analyzing' || data?.state === 'pending') {
          words.append(element('small', 'by', window.JournalI18n.render('journal.window.transcripts.analysis.state.' + data.state)));
        } else if (data?.incomplete || data?.state === 'failed') {
          words.append(element('small', 'by', host.stateLabel(r.seg) || render('missing')));
        }
        if (cue?.by) words.append(element('small', 'by', cue.by));
        words.append(element('span', cue ? 'cue' : 'source', cue?.text || r.title || (data ? render('missing') : '')));
        if (style !== 'card') {
          media.querySelector('.tr-b-glyph')?.remove();
          media.prepend(icon);
        }
        if (!r.seg?.visual?.thumb_url && data?.image && !media.querySelector('img')) thumbnail(media, r);
        if (style === 'thumb') b.replaceChildren(media, time);
        else if (style === 'card') b.replaceChildren(box('lead', icon, time), media, words, label);
        else if (r.start === null) b.replaceChildren(media, box('copy', label, words));
        else b.replaceChildren(time, media, box('copy', label, words));
      }
      paint();
      if (r.seg && style !== 'thumb') slots.set(b, { r, paint });
      if (r.seg?.locationRow) {
        const link = element('a', 'map-link', window.JournalI18n.render('journal.window.transcripts.link.label.open.in.map'));
        link.href = host.locationMapHref(r.seg);
        if (style === 'row') {
          link.setAttribute('aria-label', link.textContent);
          link.textContent = window.JournalI18n.render('journal.window.view.map.label');
        }
        return box('location', b, link);
      }
      return b;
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

    function cancelPreviews() {
      controller?.abort();
      observer?.disconnect();
      stills.disconnect();
      ctx.clearTimeout(batchTimer);
      slots.clear();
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
        const needed = [...new Set(pending.values())].filter(r => !preview.has(r.id) && !failures.has(r.id));
        if (!needed.length) return;
        const request = needed.slice(0, batchLimit);
        busy = true;
        try {
          const result = await readPreviews(host, displayDay, request, signal);
          if (signal.aborted) return;
          for (const r of request) {
            if (result.has(r.id)) preview.set(r.id, result.get(r.id));
            else failures.add(r.id);
          }
          for (const { r, paint } of slots.values()) if (request.includes(r)) paint();
          lineControls();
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
      for (const [el, { r }] of slots) if (!preview.has(r.id)) observer.observe(el);
      syncError();
      lineControls();
    }
    function hours(data, compact = false) {
      const grid = box('hours');
      for (let hour = 0; hour < 24; hour++) {
        const m = hour * 60;
        const set = data.filter(r => inWindow(r, m, m + 60));
        const cell = button('', () => move(m, 60), 'hour');
        const title = box('bar', element('time', '', clock(m)), element('span', 'count', set.length));
        cell.append(title);
        if (cursor >= m && cursor < m + 60) cell.setAttribute('aria-current', 'true');
        const clue = set.find(r => r.photo) || set[0];
        if (clue) {
          const hint = box('hint');
          const paint = () => {
            const cue = cueFor(clue);
            hint.replaceChildren();
            if (cue?.by) hint.append(element('small', 'by', cue.by));
            hint.append(element('span', cue ? 'cue' : 'source', cue?.text || clue.title || clue.label));
            thumbnail(hint, clue);
          };
          paint();
          if (!compact && clue.seg && !clue.photo) slots.set(cell, { r: clue, paint });
          cell.append(hint);
        } else cell.classList.add('tr-b-quiet');
        grid.append(cell);
      }
      return grid;
    }
    function ledger(data, incomplete) {
      const list = box(mode === 'previews' ? 'cards' : 'list');
      let end = at;
      const gap = (from, to) => element('div', 'break', clock(from) + ' – ' + clock(to));
      for (const r of shown) {
        if (r.start - end >= 10 && !incomplete) list.append(gap(end, r.start));
        list.append(tile(r, mode === 'list' ? 'row' : 'card'));
        end = Math.max(end, r.end);
      }
      if (!shown.length && !incomplete) {
        const before = data.filter(r => r.start < at).at(-1);
        const after = data.find(r => r.start >= at + span);
        const blank = box('blank', element('p', '', render(lane ? 'filtered' : 'gap')));
        if (before) blank.append(button(render('past', { time: segmentClock(before) }), () => open(before)));
        if (after) blank.append(button(render('future', { time: segmentClock(after) }), () => open(after)));
        if (lane) blank.append(button(render('all'), () => { lane = ''; filterChanged(); }));
        list.append(blank);
      }
      return list;
    }
    async function compare() {
      weekRead?.abort();
      weekRead = new AbortController();
      const { signal } = weekRead;
      const interval = windowText();
      const params = new URLSearchParams({ from_min: at, to_min: at + span });
      if (lane) params.set('stream', lane);
      if (!dialog.open) showDialog('week');
      detail.replaceChildren(element('p', '', render('loading')));
      try {
        const response = await host.read('/app/transcripts/api/browser/compare/' + displayDay + '?' + params, { signal });
        if (signal.aborted || !dialog.open) return;
        detail.replaceChildren(element('p', '', interval));
        for (const d of response.days) {
          const b = button('', () => {
            dialog.close();
            if (displayDay === d.day) return;
            const url = new URL(window.location.href);
            url.searchParams.delete('stream');
            url.searchParams.set('view', 'list');
            const href = '/app/transcripts/' + d.day + url.search;
            if (!window.solRouter?.navigate?.(href)) window.location.href = href;
          }, 'option');
          const title = window.DateNav.controlLabel(d.day);
          const cues = box('copy', element('b', '', title), element('span', 'source', d.count ? String(d.count) : render('none')));
          for (const c of d.cues || []) {
            const by = provenance(c);
            if (by) cues.append(element('small', 'by', by));
            cues.append(element('span', 'cue', c.text));
          }
          b.append(cues);
          if (d.visual?.thumb_url) {
            const media = box('media');
            thumbnail(media, { seg: d });
            b.append(media);
          }
          detail.append(pressed(b, d.day === displayDay));
        }
      } catch (err) {
        if (!signal.aborted && dialog.open) detail.replaceChildren(element('p', '', err.serverMessage || render('compareerror')),
          button(render('retry'), compare));
      }
    }

    function step(delta) {
      const list = pool().filter(r => r.seg);
      const i = current ? list.findIndex(choice) : delta < 0 ? list.length : -1;
      if (list[i + delta]) open(list[i + delta]);
    }
    function readerControls() {
      const list = pool().filter(r => r.seg);
      const index = list.findIndex(choice);
      nav.hidden = nearby.hidden = !current;
      wrap.classList.toggle('tr-has-entry', !!current);
      wrap.classList.toggle('tr-reading', !!current && reading);
      if (!current) return;
      const details = button(window.JournalI18n.render('journal.window.shared.app.disclosure.label.show.details'), () => {
        reader.scrollTop = 0;
        const title = reader.querySelector('.tr-title');
        title.tabIndex = -1;
        title.focus({ preventScroll: true });
      }, 'details', '↑ ' + (current.start === null ? '' : clock(cursor)));
      details.hidden = reader.scrollTop < 50;
      nav.replaceChildren(button(render('back'), back, 'back'), details,
        arrow('prev', -1, step, index <= 0), arrow('next', 1, step, index < 0 || index >= list.length - 1));
      nearby.replaceChildren();
      if (current.start === null) return;
      const others = rows.filter(r => !choice(r) && inWindow(r, cursor, cursor + 1));
      if (others.length) {
        const group = element('details');
        const summary = element('summary', '', render('at', { time: clock(cursor) }));
        summary.append(element('span', '', render('nearby')), element('span', 'count', others.length));
        group.append(summary);
        for (const r of others) group.append(tile(r, 'row', true));
        nearby.append(group);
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

    function draw(reset = false, reveal = false) {
      if (!active) return;
      const state = host.state();
      const restoreSlider = !reset && document.activeElement?.classList.contains('tr-b-slider');
      const expanded = !reset && root.querySelector('.tr-b-untimed')?.open;
      if (!reset) remember();
      cancelPreviews();
      root.replaceChildren();
      overview.replaceChildren();
      const ready = state.dayLoad === 'ready';
      wrap.classList.toggle('tr-b-ready', ready);
      if (!ready) {
        nav.hidden = nearby.hidden = true;
        return;
      }
      const data = timed();
      const untimed = pool().filter(r => r.start === null);
      const onlyDates = !data.length && untimed.length > 0;
      shown = data.filter(r => inWindow(r, at, at + span));
      const views = box('views');
      for (const name of modes) {
        const b = pressed(button(render(name), () => {
          mode = name;
          scroll = 0;
          writeAddress();
          draw(true, true);
          root.querySelector('.tr-b-views [aria-pressed="true"]').focus({ preventScroll: true });
        }), mode === name);
        views.append(b);
      }
      const source = button('', pickSource, 'sources');
      const name = lane ? pool()[0]?.label || host.sourceLabel(lane) : render('sources');
      source.append(element('span', 'source', name), element('span', 'count', pool().length));
      const toolbar = box('bar', pressed(source, !!lane));
      if (!onlyDates) toolbar.append(views);
      root.append(toolbar);
      if (!onlyDates) root.append(coverage(data));

      if (mode === 'list') {
        const photos = data.filter(r => r.photo);
        if (photos.length) {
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
      if (!onlyDates && mode !== 'hours') root.append(box('bar',
        arrow('earlier', -1, shift, at === 0), button(windowText(), pickTime, 'time'),
        arrow('later', 1, shift, at + span === 1440)));
      if (!onlyDates && mode === 'previews') root.append(box('lines'));
      const failed = box('failed', element('span', '', render('previewserror')),
        button(render('retry'), () => host.reload(at, span)));
      failed.hidden = true;
      root.append(failed);
      const list = box('scroll');
      const incomplete = state.locationLoad !== 'ready';
      if (incomplete) {
        list.append(state.locationLoad === 'error'
          ? box('failed', element('span', '', render('locationerror')), button(render('retry'), host.retryLocation))
          : element('span', 'break', render('loading')));
      }
      if (!onlyDates) list.append(mode === 'hours' ? hours(data) : ledger(data, incomplete));
      if (untimed.length) {
        const group = element('details', 'untimed');
        group.open = Boolean(expanded) || untimed.some(choice) || !data.length;
        group.append(element('summary', '', render('untimed') + ' (' + untimed.length + ')'));
        for (const r of untimed) group.append(tile(r, 'row'));
        list.prepend(group);
      }
      root.append(list);
      if (!onlyDates && lane !== '@body') root.append(button(render('week'), compare, 'week'));
      const map = !onlyDates && !current && mode !== 'hours';
      wrap.classList.toggle('tr-b-map', map);
      if (map) {
        overview.append(element('p', '', render('prompt')), hours(data, true));
      }
      readerControls();
      list.scrollTop = scroll;
      const activeTile = list.querySelector('[aria-current="true"]');
      if (reveal && list.clientHeight) {
        if (activeTile) {
          list.scrollTop += activeTile.getBoundingClientRect().top - list.getBoundingClientRect().top - 54;
        } else if (cursor > at) {
          const target = shown.find(r => inWindow(r, cursor, cursor + 1))
            || shown.find(r => r.start > cursor) || shown.at(-1);
          const el = Array.from(list.querySelectorAll('[data-row]')).find(b => b.dataset.row === target?.id);
          if (el) list.scrollTop += el.getBoundingClientRect().top - list.getBoundingClientRect().top;
        }
      }
      const thumb = root.querySelector('.tr-b-thumb[aria-current="true"]');
      if (thumb && reveal && thumb.clientWidth) thumb.parentNode.scrollLeft = thumb.offsetLeft - thumb.parentNode.clientWidth / 2 + thumb.clientWidth / 2;
      watchTiles();
      if (restoreSlider) root.querySelector('.tr-b-slider')?.focus({ preventScroll: true });
    }
    function sync(reason) {
      const data = host.state();
      const changed = data.day !== displayDay;
      if (changed || ['history', 'refresh', 'pending'].includes(reason)) {
        returnWindow = null;
        weekRead?.abort();
        if (dialog.open) dialog.close();
      }
      if (changed || reason === 'history') {
        displayDay = data.day;
        if (changed) {
          preview.clear();
          failures.clear();
          scroll = stripLeft = 0;
          reading = false;
        }
        restore();
      }
      if (!active) return;
      collect(data);
      if (reason === 'pending' || reason === 'ready') {
        preview.clear();
        failures.clear();
      }
      if (reason === 'refresh') {
        detail.replaceChildren();
        preview.clear();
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
      if (reason === 'ready' && !current && !new URLSearchParams(window.location.search).has('from')) {
        const first = timed()[0];
        position(data.today ? data.range.start : first?.start ?? data.range.start);
        writeAddress();
      }
      draw(changed || reason === 'selection', changed || reason === 'selection' || reason === 'history' || reason === 'ready');
    }
    toggle.addEventListener('click', () => {
      const data = host.state();
      if (data.picking) return;
      applyMode(!active);
      if (active) {
        collect(data);
        const length = data.range.end - data.range.start;
        span = validSpan(length) ? length : 60;
        at = clamp(data.range.start, 1440 - span);
        cursor = current?.start ?? at;
        if (current?.start != null && !inWindow(current, at, at + span)) position(cursor);
        reading = !!current;
        lane = '';
        mode = 'list';
        line = 0;
      }
      writeAddress(true);
      host.reload(at, span);
    });
    ctx.onDispose(() => {
      cancelPreviews();
      weekRead?.abort();
      dialog.close();
    });
    return { sync, active: () => active, back, indexMinutes, revealMoment, scrollToEntry, burst, step };
  }

  window.TranscriptBrowser = { mount };
})();
