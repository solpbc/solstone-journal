// SPDX-License-Identifier: AGPL-3.0-only
// Copyright (c) 2026 sol pbc

// The front page: everything in the archive and on its way in, and a search in
// the names and in what's inside. What is picked and typed is in the address, so
// Back and a reload bring the same list.
(function (global) {
  'use strict';

  const look = global.SolArchiveLook;
  const { API, esc, text, plain, icon, counted, list, many } = look;

  const PAGE = 50;
  const MOST = 1000; // rows of one answer
  const TYPED_MS = 400;
  // Something moves, all of it waits for the owner, or nothing is on its way.
  const MOVES_MS = 2000;
  const WAITS_MS = 10000;
  const STILL_MS = 30000;
  const COMING = 'queued,reading,saving,refused,damaged';
  const ON_ITS_WAY = ['queued', 'reading', 'saving'];
  const YEARS = 30;

  // ── what is picked ──
  const FROM = {
    drive: 'journal.window.archive.list.drives',
    folder: 'journal.window.archive.list.folders',
    files: 'journal.window.archive.list.files',
  };
  const SORTS = {
    added: 'journal.window.archive.list.sort.added',
    years: 'journal.window.archive.list.sort.years',
    size: 'journal.window.archive.list.sort.size',
    name: 'journal.window.archive.list.sort.name',
  };
  function addressFrom(search) {
    const given = new URLSearchParams(search);
    const show = given.get('show') || '';
    const sort = given.get('sort') || '';
    const q = given.get('q') || '';
    return {
      show: Object.hasOwn(FROM, show) || ['way', 'me'].includes(show) || /^s:\w{1,64}$/.test(show) ? show : '',
      sort: Object.hasOwn(SORTS, sort) && sort !== 'added' ? sort : '',
      q: q.trim() ? q : '',
    };
  }
  function urlOf(at) {
    const given = new URLSearchParams(Object.entries(at).filter(([, value]) => value));
    return `/app/archive/${String(given) ? `?${given}` : ''}`;
  }
  // The journal's own question. Words look in everything, whatever is picked.
  function question({ show, sort, q }) {
    if (q) return { q };
    const picked = Object.hasOwn(FROM, show) ? { from: show }
      : show === 'way' ? { state: ON_ITS_WAY.join() } : show === 'me' ? { needs_you: '1' }
        : show ? { service: show.slice(2) } : {};
    return { ...picked, ...(sort ? { sort } : {}) };
  }

  const sum = (numbers, names) => names.reduce((all, name) => all + many(numbers && numbers[name]), 0);
  const saved = (answer) => many(answer.counts && answer.counts.state && answer.counts.state.in_archive);
  const allOf = (answer) => many(answer.counts && answer.counts.all) + list(answer.no_record).length;

  // Each with its number, which is always of the whole archive. One that holds
  // nothing, or holds everything, leaves nothing to pick.
  function filters(answer, picked) {
    const counts = answer.counts || {};
    const names = counts.services || {};
    const all = many(counts.all);
    const shown = (one) => one.show === picked || (one.count > 0 && one.count < allOf(answer));
    return [
      { show: '', label: plain('journal.window.archive.list.all'), count: all },
      ...Object.entries(FROM).map(([show, id]) => ({ show, label: plain(id), count: many(counts.from && counts.from[show]) })).filter(shown),
      ...Object.keys(names).sort((a, b) => String(names[a]).localeCompare(String(names[b]), global.JournalI18n.formatLocale))
        .map((id) => ({ show: `s:${id}`, label: String(names[id]), count: many(counts.service && counts.service[id]) })).filter(shown),
      ...[
        { show: 'me', label: plain('journal.window.archive.front.way.needs'), count: many(counts.needs_you), look: true },
        { show: 'way', label: plain('journal.window.archive.front.way'), count: sum(counts.state, ON_ITS_WAY), look: true },
      ].filter((one) => one.show === picked || one.count > 0),
    ];
  }

  // ── a row ──
  const ICONS = { drive: 'hard-drive', folder: 'folder', files: 'folder-archive' };
  const STATES = {
    queued: 'journal.window.archive.front.way.queued',
    reading: 'journal.window.archive.front.way.reading',
    saving: 'journal.window.archive.front.way.saving',
    refused: 'journal.window.archive.front.way.refused',
    damaged: 'journal.window.archive.list.damaged',
    lost: 'journal.window.archive.list.lost',
  };
  function chip(one) {
    const needs = one.needs_you || ['refused', 'damaged', 'lost'].includes(one.state);
    const words = one.needs_you && one.state !== 'damaged' ? text('journal.window.archive.front.way.needs')
      : one.state === 'saving' && Number.isFinite(one.percent) ? text('journal.window.archive.front.way.percent', [['percent', String(one.percent)]])
        : STATES[one.state] ? text(STATES[one.state]) : '';
    return words && `<span class="archive-chip${needs ? ' archive-chip--needs' : ''}">${words}</span>`;
  }

  const thisYear = () => new Date(Date.now()).getFullYear();
  // Every row's bars stand on the same years, so two rows can be compared. What
  // is older than that is in the words.
  function years(row) {
    const all = Object.keys(row.years || {}).map(Number).filter((year) => Number.isInteger(year) && many(row.years[year])).sort((a, b) => a - b);
    if (!all.length) return '<span class="archive-row-years"></span>';
    const [first, last] = [all[0], all.at(-1)];
    const words = first === last ? esc(String(first)) : text('journal.window.archive.list.years', [['from', String(first)], ['to', String(last)]]);
    const start = thisYear() - YEARS + 1;
    const runs = [];
    for (const year of all.filter((one) => one >= start && one < start + YEARS)) {
      if (runs.length && runs.at(-1).to === year - 1) runs.at(-1).to = year;
      else runs.push({ from: year, to: year });
    }
    const share = (count) => `${((count / YEARS) * 100).toFixed(2)}%`;
    return `<span class="archive-row-years"><span>${words}</span><span class="archive-years" aria-hidden="true">${runs.map((run) =>
      `<i style="inset-inline-start:${share(run.from - start)};width:${share(run.to - run.from + 1)}"></i>`).join('')}</span></span>`;
  }

  function row(one) {
    const name = one.name || look.nameless();
    const groups = list(one.groups).filter((each) => many(each.files)).sort((a, b) => b.files - a.files).slice(0, 3);
    const parts = list(one.without_parts);
    const facts = [
      ...groups.map(look.group),
      one.no_list && text('journal.window.archive.list.unsure'),
      many(one.not_saved) && text('journal.window.archive.list.without.files', counted(one.not_saved)),
      parts.length && text('journal.window.archive.list.without.parts', [['names', global.JournalI18n.list(parts)]]),
    ].filter(Boolean);
    return `${icon(ICONS[one.from] || 'folder-archive')}
      <div class="archive-row-name"><a class="archive-row-link" href="/app/archive/?bundle=${encodeURIComponent(one.id)}" data-archive-bundle="${esc(one.id)}"><b>${esc(name)}</b></a>
        ${chip(one)}${facts.length ? `<span class="archive-row-facts">${facts.map((fact) => `<span>${fact}</span>`).join('')}</span>` : ''}</div>
      ${years(one)}<span class="archive-row-size">${many(one.bytes) ? look.size(one.bytes) : ''}</span>`;
  }

  const to = (one, label) => `<a class="archive-link" href="/app/archive/?${new URLSearchParams({ place: one.place })}" data-archive-look>${text(label)}</a>`;
  // On a drive, and not in this journal yet: because that still goes on or has
  // stopped, or because their lists are damaged.
  const partly = (one, label) => `<p class="archive-card archive-card--note">${text('journal.window.archive.list.reading', [['place', one.name || plain('journal.window.archive.setup.nameless')]])}
    ${to(one, label)}</p>`;
  const unlisted = (answer) => list(answer.unlisted).filter((one) => many(one.count));
  const yet = (one) => `<p class="archive-card archive-card--note">${text('journal.window.archive.list.yet', counted(many(one.count), [['place', one.name || plain('journal.window.archive.setup.nameless')]]))}
    ${to(one, 'journal.window.archive.list.yet.go')}</p>`;
  // Above the list, one note for each drive with something that isn't in it. When
  // only parts of an archive don't open, nobody knows of a bundle to count.
  function missing(now, answer) {
    const unread = global.SolArchiveJoin.unread(now);
    const counts = unlisted(answer);
    const closed = list(now.unlisted).filter((one) => ![...unread, ...counts].some((other) => other.place === one.place));
    return [...unread.map((one) => partly(one, 'journal.window.archive.list.reading.go')), ...closed.map((one) => partly(one, 'journal.window.archive.list.yet.go')), ...counts.map(yet)];
  }

  // A file or folder that was found: where it leads, the words around what was
  // typed, and where it is.
  function hit(one, names, typed) {
    const steps = look.steps(one.path);
    const name = steps.pop() || '';
    const shut = one.what === 'folder' && (!one.open || one.problem || one.not_saved);
    const to = shut ? '' : one.open && !one.not_saved ? look.folderAt(one.bundle, one.open) : look.fileAt(one.bundle, one.id);
    const date = one.taken || one.modified;
    const words = `<b>${look.mark(name, typed)}</b>`;
    return `${one.what === 'folder' ? icon('folder') : look.picture(one.bundle, one.id, one.kind, one.preview)}
      <div class="archive-row-name">${to ? `<a class="archive-row-link" href="${esc(to)}" data-archive-look>${words}</a>` : words}
        ${one.not_saved ? `<span class="archive-chip archive-chip--needs">${text('journal.window.archive.look.absent')}</span>`
    : shut ? `<span class="archive-row-facts">${text(look.shut(one))}</span>` : ''}
        ${one.by === 'text' && one.line ? `<span class="archive-row-line">${look.mark(String(one.line), typed)}</span>` : ''}
        <span class="archive-row-where">${look.where([(names && names[one.bundle]) || look.nameless(), ...steps])}</span></div>
      <span class="archive-row-size">${date ? esc(look.day(date)) : ''}</span>`;
  }

  // ── the parts around the rows ──
  function side(all, at, twice) {
    const one = (each) => `<button type="button" class="archive-filter" data-list-show="${esc(each.show)}" aria-pressed="${each.show === at.show}"><span>${esc(each.label)}</span><span>${look.number(each.count)}</span></button>`;
    const [kinds, worth] = [all.filter((each) => !each.look), all.filter((each) => each.look)];
    return `<div class="archive-side" role="group" aria-label="${text('journal.window.archive.list.show')}">${kinds.map(one).join('')}
      ${worth.length || twice ? `<p class="archive-side-title">${text('journal.window.archive.list.worth')}</p>${worth.map(one).join('')}${twice ? twiceLink() : ''}` : ''}</div>`;
  }
  const twiceLink = () => `<a class="archive-filter" href="/app/archive/?page=twice" data-archive-look><span>${text('journal.window.archive.list.twice')}</span></a>`;
  function picks(all, at, twice) {
    const option = (value, label, on) => `<option value="${esc(value)}"${on ? ' selected' : ''}>${esc(label)}</option>`;
    return `<label class="archive-pick archive-pick--show"><span class="visually-hidden">${text('journal.window.archive.list.show')}</span><select data-list-pick="show">${all.map((one) => option(one.show, plain('journal.window.archive.list.numbered', [['name', one.label], ['count', look.number(one.count)]]), one.show === at.show)).join('')}</select></label>
      <label class="archive-pick"><span class="visually-hidden">${text('journal.window.archive.list.sort')}</span><select data-list-pick="sort">${Object.entries(SORTS).map(([sort, id]) => option(sort, plain(id), sort === (at.sort || 'added'))).join('')}</select></label>
      ${twice ? `<p class="archive-pick-twice">${twiceLink()}</p>` : ''}`;
  }
  function axis(rows) {
    const start = thisYear() - YEARS + 1;
    const ticks = Array.from({ length: YEARS }, (_, n) => start + n).filter((year) => year % 10 === 5);
    return rows.some((one) => one.years) ? `<span class="archive-axis" aria-hidden="true">${ticks.map((year) => `<i style="inset-inline-start:${(((year - start) / YEARS) * 100).toFixed(2)}%">${year}</i>`).join('')}</span>` : '';
  }
  const failure = (name, id) => `<p class="archive-note" role="alert">${text(id)}</p><div class="archive-actions"><button type="button" class="archive-button" data-list-again="${name}">${text('journal.window.archive.setup.again')}</button></div>`;
  const section = (id, count) => `<h2 class="archive-section">${text(id)}${count === null ? '' : ` <span class="archive-count">${look.number(count)}</span>`}</h2>`;

  // Before there is anything to list: what the archive is, or that the first
  // bundle is on its way.
  function first(now, answer) {
    const s = global.SolArchiveStars;
    const coming = list(answer.bundles).filter((one) => ON_ITS_WAY.includes(one.state) && !one.needs_you).length;
    const names = s.parts(now).map((part) => part.name);
    return `<div class="archive-card">
      ${coming > 1 ? '' : `<h2>${text(coming ? 'journal.window.archive.front.first.title' : 'journal.window.archive.front.empty.title')}</h2>`}
      <p>${text('journal.window.archive.front.empty.what')}</p>
      <p>${text('journal.window.archive.front.empty.list')}</p>
      ${names.length === 1 ? `<p>${esc(s.say(['journal.window.archive.front.empty.where', { place: names[0] }], { whole: true }))}</p>` : ''}
    </div>`;
  }

  const SKELETON = `<div data-zone="head"></div>
    <div class="archive-cols"><div data-zone="side"></div><div class="archive-main">
      <div class="archive-tools"><div class="archive-search" data-zone="search"></div><div class="archive-picks" data-zone="picks"></div></div>
      <p class="visually-hidden" role="status" data-zone="said"></p>
      <div data-zone="yet"></div><div data-zone="top"></div><ul class="archive-rows" data-zone="rows"></ul><div data-zone="end"></div>
      <div data-zone="hits-top"></div><ul class="archive-rows archive-rows--hits" data-zone="hits"></ul><div data-zone="hits-end"></div>
    </div></div>
    <div data-zone="first"></div>`;

  function mount(box, ctx, host) {
    box.innerHTML = SKELETON;
    const canvas = look.canvas(box);
    let at = addressFrom(global.location.search);
    // What this entry of the history has open: `list` as it was last read, `of`
    // the question it answers, `want` rows, and the files that were found.
    let kept = host.kept();
    let gone = false;
    let turn = 0; // the newest question; an older answer is dropped
    let reading = false;
    let readAt = 0;
    let growing = false;
    let error = null;
    let typing = null;
    let found = kept.hits || null; // the files on the page, until newer ones are here

    const field = () => box.querySelector('#archive-q');
    const asked = (one = at) => JSON.stringify(question(one));
    const isOld = () => kept.of !== asked();

    async function pull(want, given) {
      const all = [];
      let answer;
      do {
        const part = new URLSearchParams({ ...given, ...(all.length ? { after: String(answer.next) } : {}), limit: String(Math.min(MOST, want - all.length)) });
        answer = await ctx.read(`${API}bundles?${part}`, { fresh: true });
        if (!answer || !Array.isArray(answer.bundles)) throw new Error('the list answered without bundles');
        all.push(...answer.bundles);
      } while (answer.next && answer.bundles.length && all.length < want);
      return { ...answer, bundles: all };
    }

    async function load() {
      const mine = ++turn;
      const [into, of] = [kept, asked()];
      reading = true;
      readAt = Date.now();
      try {
        const answer = await pull(Math.max(PAGE, many(into.want)), question(at));
        if (mine !== turn) return false;
        Object.assign(into, { list: answer, of });
        error = null;
        for (const one of answer.bundles) host.names.set(one.id, one.name || '');
        // A service nobody here knows is no filter.
        if (at.show.startsWith('s:') && answer.counts && !Object.hasOwn(answer.counts.services || {}, at.show.slice(2))) {
          reading = false;
          go({ ...at, show: '' });
          return false;
        }
        if (at.q && !kept.hits) seek();
      } catch (failed) {
        if (mine !== turn) return false;
        error = failed;
      }
      reading = false;
      draw();
      return !error;
    }

    // Only what is on its way, so nothing else on the page is touched. When the
    // numbers moved, something came or went, and the list is read again.
    async function follow() {
      if (reading || growing || !kept.list || isOld()) return;
      const mine = turn;
      reading = true;
      readAt = Date.now();
      let again = false;
      try {
        const answer = await pull(MOST, { state: COMING });
        if (mine !== turn) return;
        const newest = new Map(answer.bundles.map((one) => [one.id, one]));
        again = JSON.stringify(answer.counts) !== JSON.stringify(kept.list.counts);
        kept.list = { ...kept.list, bundles: kept.list.bundles.map((one) => newest.get(one.id) || one) };
      } catch { /* The next one comes soon, and the line under the stars says how the archive is. */ }
      if (mine !== turn) return;
      reading = false;
      if (again) load();
      else draw();
    }

    function seek() {
      if (!at.q || !kept.list || !saved(kept.list)) { kept.hits = null; found = null; return; }
      const { q } = at;
      kept.hits = look.feed(ctx, {
        page: PAGE, key: (one) => `${one.bundle} ${one.id}`, rows: (answer) => list(answer && answer.hits),
        url: (after, limit) => `${API}search?${new URLSearchParams({ q, ...(after ? { after: String(after) } : {}), limit: String(limit) })}`,
      });
      Object.assign(kept.hits, { typed: q, changed: draw });
      if (!found) found = kept.hits;
    }

    // ── drawing ──
    function draw() {
      if (gone) return;
      const now = host.now();
      const { list: answer } = kept;
      const some = Boolean(answer) && allOf(answer) > 0;
      canvas.put('head', `<h1 class="page-title" tabindex="-1">${text('journal.window.view.archive.label')}</h1>
        <p class="archive-lede">${text('journal.window.archive.front.lede')}</p>${host.buttons(now)}`);
      if (!answer) {
        canvas.put('first', error ? failure('list', 'journal.window.archive.list.failed') : global.SurfaceState.loading({ text: plain('journal.window.archive.list.loading'), busy: false }));
        // What another list left here isn't this one's.
        for (const zone of ['side', 'picks', 'said', 'yet', 'top', 'end', 'hits-top', 'hits-end']) canvas.put(zone, '');
        for (const zone of ['rows', 'hits']) canvas.rows(zone, []);
        return;
      }
      canvas.put('first', saved(answer) || list(answer.no_record).length || missing(now, answer).length ? '' : first(now, answer));
      if (some && saved(answer) && canvas.put('search', `${icon('search')}<label class="visually-hidden" for="archive-q">${text('journal.window.archive.search.label')}</label>
        <input id="archive-q" type="search" maxlength="200" autocomplete="off" autocapitalize="off" spellcheck="false" enterkeyhint="search" placeholder="${text('journal.window.archive.search.label')}">`)) field().value = at.q;
      const pick = some && !at.q && allOf(answer) > 1;
      const all = pick ? filters(answer, at.show) : [];
      const twice = saved(answer) > 1;
      canvas.put('side', pick ? side(all, at, twice) : '');
      // A list that is open would close if it were drawn again.
      const select = box.ownerDocument.activeElement;
      if (!pick || !select || select.tagName !== 'SELECT' || !canvas.zone('picks').contains(select)) canvas.put('picks', pick ? picks(all, at, twice) : '');
      for (const [name, value] of [['show', at.show], ['sort', at.sort || 'added']]) {
        const one = box.querySelector(`[data-list-pick="${name}"]`);
        if (one && one.value !== value) one.value = value;
      }
      canvas.put('yet', missing(now, answer).join(''));
      bundles(answer);
      hits(answer);
      say(answer);
      host.drawn();
    }

    // A record that is damaged has no number and fits no filter. Its name can
    // still be looked for.
    function lostIn(answer) {
      const words = global.JournalI18n.filterText(at.q).split(/\s+/).filter(Boolean);
      return at.show && !at.q ? [] : list(answer.no_record).filter((one) => words.every((word) => global.JournalI18n.filterText(one.name || '').includes(word)));
    }
    const countOf = (answer) => many(answer.found) + lostIn(answer).length;

    function bundles(answer) {
      const old = isOld();
      const rows = [...answer.bundles, ...(answer.next ? [] : lostIn(answer))];
      const count = countOf(answer);
      canvas.zone('rows').classList.toggle('is-old', old);
      canvas.put('top', at.q ? section('journal.window.archive.search.names', old ? null : count)
        : allOf(answer) > 1 ? `<div class="archive-rows-top"><span>${text('journal.window.archive.list.count', counted(count))}</span>${axis(rows)}</div>` : '');
      canvas.rows('rows', rows.map((one) => ({ key: one.id, html: row(one) })));
      const none = rows.length || old ? '' : at.q ? 'journal.window.archive.search.names.none' : allOf(answer) ? 'journal.window.archive.list.none' : '';
      canvas.put('end', `${error ? failure('list', 'journal.window.archive.list.failed') : none ? `<p class="archive-note">${text(none)}</p>` : ''}
        ${answer.next && !old ? `<div class="archive-actions"><button type="button" class="archive-button" data-archive-more="list"${growing ? ' aria-busy="true"' : ''}>${text('journal.window.archive.bring.more')}</button></div>` : ''}`);
    }

    function hits() {
      if (!at.q || !kept.hits) {
        for (const zone of ['hits-top', 'hits-end']) canvas.put(zone, '');
        canvas.rows('hits', []);
        return;
      }
      const newest = kept.hits;
      if (newest.answer || newest.error) found = newest;
      const old = found !== newest;
      const { answer } = found;
      const told = answer && !old ? unsearched(answer) : [];
      canvas.zone('hits').classList.toggle('is-old', old);
      canvas.put('hits-top', section('journal.window.archive.search.inside', answer && !old ? sumOf(answer) : null));
      canvas.rows('hits', found.rows.map((one) => ({ key: `${one.bundle} ${one.id}`, html: hit(one, answer && answer.names, found.typed) })));
      const none = !answer || old || found.rows.length ? '' : look.readies(answer) ? 'journal.window.archive.search.yet' : 'journal.window.archive.search.inside.none';
      canvas.put('hits-end', `${found.error && !old ? failure('hits', 'journal.window.archive.search.failed') : ''}
        ${!answer && !found.error ? `<p class="archive-note">${text('journal.window.archive.search.looking')}</p>` : none ? `<p class="archive-note">${text(none)}</p>` : ''}
        ${old ? '' : look.moreButton(found, 'hits')}
        ${told.map((line) => `<p class="archive-note archive-note--told">${line}</p>`).join('')}`);
    }
    const unsearched = (answer) => [...look.unsearched(answer), ...(many(answer.waiting) ? [text('journal.window.archive.search.waiting', counted(answer.waiting))] : [])];
    const sumOf = (answer) => list(answer.bundles).reduce((all, one) => all + many(one.files), 0);

    // Read aloud once an answer is whole, not on every key.
    function say(answer) {
      if (isOld() || (at.q && kept.hits && !kept.hits.answer)) return;
      const files = kept.hits && kept.hits.answer;
      canvas.put('said', !at.q ? text('journal.window.archive.list.count', counted(countOf(answer)))
        : [text('journal.window.archive.search.said', [['names', look.number(countOf(answer))], ['files', look.number(files ? sumOf(files) : 0)]]), ...(files ? unsearched(files) : [])].join(' '));
    }

    // ── what the owner does ──
    // A filter and an order are a step that Back takes again. Typing isn't.
    function go(next, { step = false } = {}) {
      clearTimeout(typing);
      if (urlOf(next) === urlOf(at)) return;
      const before = kept;
      const words = next.q !== at.q;
      at = next;
      host.move(urlOf(at), { push: step });
      kept = host.kept();
      Object.assign(kept, { want: PAGE, list: before.list, of: before.of });
      error = null;
      if (words) seek();
      draw();
      load();
    }
    const type = () => { if (field()) go({ ...at, q: field().value.trim() ? field().value : '' }); };
    function clearTimeout(id) { if (id !== null) ctx.clearTimeout(id); typing = null; }

    async function more() {
      if (growing) return;
      const open = kept.list.bundles.length;
      growing = true;
      kept.want = open + PAGE;
      draw();
      const read = await load();
      growing = false;
      if (gone) return;
      draw();
      if (read) focusRow('rows', open);
    }
    async function moreHits() {
      const own = found;
      const open = own.rows.length;
      await own.grow();
      if (!gone && own === found && own.more === '') focusRow('hits', open);
    }
    const focusRow = (zone, n) => canvas.zone(zone).children[n]?.querySelector('a')?.focus({ preventScroll: true });

    ctx.on(box, 'click', (event) => {
      const given = (name) => event.target.closest(`[${name}]`)?.getAttribute(name);
      const show = given('data-list-show');
      const grows = given('data-archive-more');
      const again = given('data-list-again');
      if (show !== undefined) go({ ...at, show }, { step: true });
      else if (grows === 'list') more();
      else if (grows === 'hits') moreHits();
      else if (again === 'list') { error = null; load(); } else if (again === 'hits') kept.hits.again();
    });
    ctx.on(box, 'change', (event) => {
      const pick = event.target.getAttribute('data-list-pick');
      if (pick === 'show') go({ ...at, show: event.target.value }, { step: true });
      if (pick === 'sort') go({ ...at, sort: event.target.value === 'added' ? '' : event.target.value }, { step: true });
    });
    ctx.on(box, 'focusout', (event) => { if (event.target.tagName === 'SELECT') ctx.setTimeout(draw, 0); });
    ctx.on(box, 'input', (event) => {
      if (event.target !== field()) return;
      clearTimeout(typing);
      typing = ctx.setTimeout(type, TYPED_MS);
    });
    ctx.on(box, 'keydown', (event) => { if (event.target === field() && event.key === 'Enter' && !event.isComposing) type(); });
    ctx.on(box, 'error', (event) => { if (event.target.hasAttribute?.('data-archive-picture')) event.target.closest('.archive-thumb').innerHTML = icon('image'); }, { capture: true });

    function open() {
      if (kept.hits) { kept.hits.changed = draw; found = kept.hits; }
      draw();
      load();
    }
    open();

    return {
      draw,
      tick() {
        kept.hits?.tick();
        const rows = list(kept.list && kept.list.bundles).filter((one) => ON_ITS_WAY.includes(one.state));
        const due = rows.some((one) => !one.needs_you) ? MOVES_MS : rows.length ? WAITS_MS : STILL_MS;
        if (Date.now() - readAt < due || reading) return;
        if (kept.list && !isOld()) follow();
        else load();
      },
      popped() {
        clearTimeout(typing);
        at = addressFrom(global.location.search);
        kept = host.kept();
        error = null;
        found = null;
        if (field()) field().value = at.q;
        open();
      },
      ready: () => Boolean(kept.list || error),
      finished: () => false,
      go() {
        gone = true;
        turn += 1;
        clearTimeout(typing);
        if (kept.hits) kept.hits.changed = () => {};
      },
    };
  }

  global.SolArchiveList = { mount, addressFrom, urlOf, question, filters, row, hit, years };
})(typeof window !== 'undefined' ? window : globalThis);
