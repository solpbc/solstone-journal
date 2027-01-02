// SPDX-License-Identifier: AGPL-3.0-only
// Copyright (c) 2026 sol pbc

// A drive that's lost or broken: saying so, what was only on it, and bringing
// that in again. A lost bundle may still be the last copy somebody can get, so
// what could cost them that is never offered without saying it.
(function (global) {
  'use strict';

  const look = global.SolArchiveLook;
  const { API, esc, text, plain, icon, size, number, counted, list, many, codeOf, day, head, linkTo } = look;
  const stars = () => global.SolArchiveStars;
  const out = () => global.SolArchiveOut;
  const drive = () => global.SolArchiveDrive;

  const SOON_MS = 2000;
  const MOVES_MS = 5000;
  const STILL_MS = 30000;
  const PAGE = 40;
  const MOST = 1000;
  const ASKS = 5;
  const ID = /^[\w-]{1,64}$/;
  const COMING = 'queued,reading,saving,refused,damaged';
  const SETUP = '/app/archive/?page=setup';
  const refuses = (error) => [400, 403, 404, 409].includes(error && error.status);
  const sends = (value = {}) => ({ method: 'POST', headers: { 'Content-Type': 'application/json' }, body: JSON.stringify(value), bounds: global.READ_BOUNDS.read, noAuthRedirect: true });

  // ── addresses ──
  const at = (more = {}) => `/app/archive/?${new URLSearchParams({ page: 'lost', ...more })}`;
  const againAt = (id) => `/app/archive/?${new URLSearchParams({ page: 'bring', again: id })}`;
  const bringAt = (id) => `/app/archive/?${new URLSearchParams({ page: 'bring', taken: id })}`;
  const filesAt = (bundle, open = '') => at({ bundle, files: '1', ...(open ? { in: open } : {}) });

  function pageOf(search) {
    const given = new URLSearchParams(search);
    if (given.get('page') !== 'lost') return null;
    const bundle = given.get('bundle') || '';
    if (ID.test(bundle)) return given.has('files') ? { what: 'files', bundle, open: given.get('in') || '' } : { what: 'one', bundle };
    return { what: given.has('all') ? 'rest' : 'list' };
  }

  const nameOf = (one) => (one && one.name) || look.nameless();
  const placeName = (place) => (place && place.name) || plain('journal.window.archive.setup.nameless');
  const up = (url, label) => `<a class="sol-parent" href="${esc(url)}" data-archive-look data-archive-up>${label}</a>`;
  const button = (act, label, main = false) => `<button type="button" class="archive-button${main ? ' archive-button--main' : ''}" data-lost="${act}">${label}</button>`;
  const go = (url, label, main = false) => `<a class="archive-button${main ? ' archive-button--main' : ''}" href="${esc(url)}" data-archive-look>${label}</a>`;
  const acts = (...all) => (all.filter(Boolean).length ? `<div class="archive-actions">${all.filter(Boolean).join('')}</div>` : '');
  const card = (title, ...inside) => `<div class="archive-card"><h2>${title}</h2>${inside.filter(Boolean).join('')}</div>`;
  const needs = (title, ...inside) => `<div class="archive-card archive-card--needs"><h2>${icon('triangle-alert')}<span>${title}</span></h2>${inside.filter(Boolean).join('')}</div>`;
  const line = (id, args) => `<p>${text(id, args)}</p>`;
  const note = (html, more = '') => `<p class="archive-note"${more}>${html}</p>`;
  // The first words of a line stand out. Where they end is the translation's.
  const strong = (id, args = []) => `<p>${look.around(text(id, [...args, ['strong', look.STANDS[0]], ['end', look.STANDS[1]]]), ['<b>', '</b>'])}</p>`;

  // ── is it lost? ──
  // `on` is whether the archive is. While it's off there are no stars to lose,
  // and nothing can be taken out. `holds` is what it has all of, and `lacks` is
  // what it has less of, for which there's no number: a failing drive can have
  // most of each of them.
  // `unread` is for one from another journal whose lists aren't all in yet.
  function question({ name, holds, lacks, there, on, unread }) {
    const knows = unread ? strong('journal.window.archive.join.unread') : holds === 0 && lacks === 0 ? strong('journal.window.archive.lost.ask.knows.none')
      : holds && lacks === 0 ? strong('journal.window.archive.lost.ask.knows', counted(holds)) : strong('journal.window.archive.lost.ask.knows.some');
    return `${head(text('journal.window.archive.lost.ask.title', [['place', name]]))}
      ${there ? needs(text('journal.window.archive.lost.here.title'), line(on ? 'journal.window.archive.lost.here' : 'journal.window.archive.lost.here.off'),
    on ? acts(go(out().askAt({ all: '1' }), text('journal.window.archive.out.go.all'))) : '') : ''}
      <div class="archive-card">${on ? strong('journal.window.archive.lost.ask.counts') : ''}${knows}${strong('journal.window.archive.lost.ask.back')}</div>`;
  }
  // Said twice, it's the same.
  const say = (ctx, place) => ctx.write(`${API}places/${encodeURIComponent(place)}/lost`, sends());

  // ── what was only there ──
  // As many as are wanted, or all of them, the largest first.
  async function rowsOf(ctx, want = Infinity) {
    const rows = new Map();
    let after = 0;
    let answer = null;
    do {
      answer = await ctx.read(`${API}bundles?${new URLSearchParams({ state: 'lost', sort: 'size', ...(after ? { after: String(after) } : {}), limit: String(Math.min(MOST, want - rows.size)) })}`, { fresh: true });
      for (const row of list(answer && answer.bundles)) rows.set(row.id, row);
      after = (answer && answer.next) || 0;
    } while (after && rows.size < want);
    return { rows: [...rows.values()], more: Boolean(after), unknown: list(answer && answer.no_record).filter((one) => one.lost) };
  }
  const lostOf = (answer) => list(answer && answer.places).filter((one) => one.state === 'lost');
  const pluggedIn = (answer, place) => list(answer && answer.drives).some((one) => one.already === place && !one.quiet);

  // One that isn't over and has any of these in it: any at all from a lost drive,
  // where it isn't known which drive they were on, and everything, when that was
  // asked for before the drive was called lost. What hasn't come out of a bundle
  // is left out once that's removed.
  function holding(answer, rows, lost) {
    const ids = new Set(rows.map((one) => one.id));
    const places = new Set(rows.map((one) => one.place));
    const has = {
      lost: (one) => places.has(one.place) || places.has(undefined),
      everything: (one) => [...places].some((id) => { const at = lost.find((place) => place.id === id); return !at || out().lostSince(one, [at]).length > 0; }),
    };
    return list(answer && answer.out).find((one) => !out().isOver(one) && (Object.hasOwn(has, one.what) ? has[one.what](one) : ids.has(one.bundle))) || null;
  }
  const held = (it) => needs(text('journal.window.archive.remove.out.title'), line('journal.window.archive.remove.out'), `<p>${linkTo(out().at(it.id), text('journal.window.archive.out.brief.see'))}</p>`);
  // It can be read right now, and after this nothing on it can be had here.
  const readable = (place) => needs(text('journal.window.archive.lost.here.title'), line('journal.window.archive.lost.here'), acts(go(out().askAt({ lost: place }), text('journal.window.archive.lost.turned.go'))));

  const FROM = {
    drive: 'journal.window.archive.lost.from.drive',
    folder: 'journal.window.archive.lost.from.folder',
    files: 'journal.window.archive.lost.from.files',
  };
  const ICONS = { drive: 'hard-drive', folder: 'folder', files: 'folder-archive' };
  function origin(row) {
    if (row.state === 'damaged') return text('journal.window.archive.lost.record');
    const from = row.service ? text('journal.window.archive.lost.from.export') : row.source && FROM[row.from] ? text(FROM[row.from], [['source', row.source]]) : '';
    return [text('journal.window.archive.lost.size', counted(many(row.files), [['size', size(many(row.bytes))]])), from].filter(Boolean).join(' ');
  }

  // Whether the new one has all of it is only known with a number.
  const unknown = (weight) => Boolean(weight.cannot_compare) || !Number.isFinite(weight.not_in_it);
  const keyOf = (row) => `${row.id} ${row.again}`;
  // Where one of them is by now.
  function stand(row, { ways, weighed }) {
    if (going.has(row.id)) return 'going';
    if (!row.again) return 'gone';
    const way = ways.get(row.again);
    if (way) return way.needs_you || ['refused', 'damaged'].includes(way.state) ? 'needs' : 'way';
    const weight = weighed.get(keyOf(row));
    return !weight ? 'looking' : weight.again ? 'in' : 'way';
  }
  // Asked to go from here, in that order. The list has them until they're gone.
  const going = new Set();

  function lacks(weight, id) {
    if (unknown(weight)) return text('journal.window.archive.lost.lacks.unknown');
    const count = many(weight.not_in_it);
    return count ? `${text('journal.window.archive.lost.lacks', counted(count))} ${linkTo(filesAt(id), text('journal.window.archive.bundle.shared.which'))}` : text('journal.window.archive.lost.lacks.none');
  }

  function rowHtml(row, state, { main, can }) {
    const stands = stand(row, state);
    const way = row.again && state.ways.get(row.again);
    const far = way && way.far;
    const weight = state.weighed.get(keyOf(row));
    const lines = {
      going: () => [text('journal.window.archive.lost.going')],
      gone: () => [origin(row)],
      way: () => [far ? text('journal.window.archive.lost.way.far', [['done', size(far.done)], ['size', size(far.of)]]) : text('journal.window.archive.lost.way')],
      needs: () => [`${text('journal.window.archive.lost.needs')} ${linkTo(look.at(row.again), text('journal.window.archive.lost.needs.go'))}`],
      looking: () => [text('journal.window.archive.lost.looking')],
      in: () => [text('journal.window.archive.lost.in'), lacks(weight, row.id)],
    }[stands]();
    const buttons = stands === 'gone' && can ? acts(go(againAt(row.id), text('journal.window.archive.lost.again.go'), main), go(at({ bundle: row.id }), text('journal.window.archive.lost.forget.go')))
      : stands === 'in' ? acts(go(look.at(row.again), text('journal.window.archive.lost.see')), go(at({ bundle: row.id }), text('journal.window.archive.lost.remove.go'))) : '';
    return `${icon(ICONS[row.from] || 'folder-archive')}<div class="archive-row-name"><b class="archive-path">${esc(nameOf(row))}</b>${lines.map((one) => `<span class="archive-row-line">${one}</span>`).join('')}</div>${buttons}`;
  }

  const again = () => acts(button('again', text('journal.window.archive.setup.again')));
  const loading = () => global.SurfaceState.loading({ text: plain('journal.window.archive.inside.loading'), busy: false });
  const titleOf = (lost) => (lost.length === 1 ? text('journal.window.archive.lost.title', [['place', placeName(lost[0])]]) : text('journal.window.archive.lost.title.several'));
  const plainTitle = (lost) => (lost.length === 1 ? plain('journal.window.archive.lost.title', [['place', placeName(lost[0])]]) : plain('journal.window.archive.lost.title.several'));

  function mountList(box, ctx, host) {
    box.innerHTML = '<div data-zone="head"></div><div data-zone="top"></div><ul class="archive-rows archive-rows--lost" data-zone="rows"></ul><div data-zone="end"></div>';
    const canvas = look.canvas(box);
    const kept = host.kept();
    const state = { rows: null, unknown: [], more: false, lost: [], ways: new Map(), weighed: new Map(), failed: false };
    kept.open = kept.open || PAGE;
    let gone = false;
    let reading = null;
    let weighing = false;
    let readAt = 0;

    const all = () => [...state.rows, ...state.unknown];

    // How far the new ones are. Only one is being saved at a time.
    async function onTheirWay(rows) {
      const wanted = new Set(rows.map((row) => row.again).filter(Boolean));
      if (!wanted.size) return new Map();
      const answer = await ctx.read(`${API}bundles?${new URLSearchParams({ state: COMING, limit: String(MOST) })}`, { fresh: true });
      const ways = new Map(list(answer && answer.bundles).filter((one) => wanted.has(one.id)).map((one) => [one.id, one]));
      const saving = [...ways.values()].find((one) => one.state === 'saving' && !one.needs_you);
      if (saving) {
        try {
          const { saving: it = {}, bytes } = await ctx.read(`${API}bundles/${encodeURIComponent(saving.id)}`, { fresh: true });
          const of = many(it.of && it.of.bytes) || many(bytes);
          if (many(it.done && it.done.bytes) && of) ways.set(saving.id, { ...saving, far: { done: Math.min(of, it.done.bytes), of } });
        } catch { /* It's on its way all the same. */ }
      }
      return ways;
    }

    // What the new one lacks takes the journal a second or two, so one is asked
    // after the other, and only for the ones that are open here.
    async function weigh() {
      if (weighing || gone) return;
      weighing = true;
      for (const row of all().filter((one) => stand(one, state) === 'looking')) {
        let weight = null;
        try { weight = await ctx.read(`${API}bundles/${encodeURIComponent(row.id)}/remove`, { fresh: true }); } catch { /* The next look asks again. */ }
        if (gone) return;
        if (weight) state.weighed.set(keyOf(row), weight);
        draw();
      }
      weighing = false;
    }

    // One that couldn't be removed is in the list as before. The journal takes them
    // in the order they were asked for, so none after one that waits has failed.
    async function stillGoing() {
      for (const id of [...going].filter((one) => all().some((row) => row.id === one)).slice(0, ASKS)) {
        let one = null;
        try { one = await ctx.read(url(id), { fresh: true }); } catch { /* It's gone, or the next look asks again. */ }
        if (gone || !one || one.removing) return;
        going.delete(id);
      }
    }

    async function pull() {
      readAt = Date.now();
      try {
        const [found, places] = await Promise.all([rowsOf(ctx, kept.open), ctx.read(`${API}places`, { fresh: true })]);
        const ways = await onTheirWay([...found.rows, ...found.unknown]);
        if (gone) return;
        Object.assign(state, found, { lost: lostOf(places), ways, failed: false });
        // One that isn't whole on a drive yet says nothing, and is asked again.
        for (const [key, weight] of state.weighed) if (!weight.again) state.weighed.delete(key);
        if (!found.more) for (const id of going) if (!all().some((row) => row.id === id)) going.delete(id);
        await stillGoing();
        if (gone) return;
      } catch {
        if (gone) return;
        state.failed = !state.rows;
      }
      draw();
      if (state.rows) weigh();
    }
    function read() {
      if (!reading && !gone) reading = pull().finally(() => { reading = null; });
      return reading;
    }

    function top(now) {
      const used = stars().parts(now);
      const [one] = state.lost;
      // What was on one that wasn't read to its end can't be listed.
      const unread = state.lost.filter((place) => place.unread).map((place) => `<p class="archive-card archive-card--note">${text('journal.window.archive.list.reading', [['place', placeName(place)]])}</p>`).join('');
      return `${unread}${rest(now, used, one, unread)}`;
    }

    function rest(now, used, one, unread) {
      if (!all().length) {
        return `${unread ? '' : `<p class="archive-lede">${text('journal.window.archive.lost.none')}</p>`}${used.length ? '' : acts(go(SETUP, text('journal.window.archive.lost.add.go'), true))}`;
      }
      const reason = now.reason && now.reason.code === 'lost_drive' ? now.reason : {};
      const open = all().filter((row) => stand(row, state) === 'gone');
      const found = state.lost.length ? go(state.lost.length === 1 ? drive().at(one.id) : SETUP, text('journal.window.archive.lost.found.go')) : '';
      if (used.length) {
        // The archive has a drive, so each of the others has its own page with
        // what can be done. To pick it would be to call the one in use lost.
        const each = state.lost.map((place) => go(drive().at(place.id), text('journal.window.archive.lost.found.go.named', [['place', placeName(place)]])));
        return `${open.length ? `<p class="archive-lede">${text('journal.window.archive.lost.ready', [['place', placeName(used[0])]])}</p>` : ''}${state.lost.length > 1 ? acts(...each) : acts(found)}`;
      }
      const said = state.lost.length === 1 && one.since ? text('journal.window.archive.lost.since', [['day', day(one.since)]]) : '';
      const count = many(reason.count) ? text('journal.window.archive.lost.count', counted(many(reason.count), [['size', size(many(reason.bytes))]])) : '';
      return `<p class="archive-lede">${[said, count].filter(Boolean).join(' ')}</p>
        ${card(text('journal.window.archive.lost.add.title'), line('journal.window.archive.lost.add'), acts(go(SETUP, text('journal.window.archive.lost.add.go'), true), found))}`;
    }

    function end(now) {
      const stands = all().map((row) => stand(row, state));
      const open = state.rows.filter((row) => stand(row, state) === 'gone').length;
      const short = all().some((row) => many((state.weighed.get(keyOf(row)) || {}).not_in_it));
      const more = state.more ? acts(`<button type="button" class="archive-button" data-archive-more="rows"${reading ? ' aria-busy="true"' : ''}>${text('journal.window.archive.bring.more')}</button>`) : '';
      return `${more}${stands.includes('in') ? note(text(short ? 'journal.window.archive.lost.why' : 'journal.window.archive.lost.holds')) : ''}
        ${stars().parts(now).length && (open > 1 || (open && state.more)) ? acts(go(at({ all: '1' }), text('journal.window.archive.lost.rest.go'))) : ''}
        ${all().length ? note(text('journal.window.archive.lost.search')) : ''}`;
    }

    function draw() {
      if (gone) return;
      const now = host.now();
      const ready = Boolean(state.rows);
      canvas.put('head', `${up('/app/archive/', text('journal.window.view.archive.label'))}${head(ready && !all().length && !state.lost.some((place) => place.unread) ? text('journal.window.archive.lost.none.title') : titleOf(state.lost))}`);
      canvas.put('top', ready ? top(now) : state.failed ? `<p class="archive-card" role="alert">${text('journal.window.archive.lost.failed')}</p>${again()}` : loading());
      const can = stars().parts(now).length > 0;
      const first = ready && all().find((row) => stand(row, state) === 'gone');
      canvas.rows('rows', ready ? all().map((row) => ({ key: row.id, html: rowHtml(row, state, { can, main: row === first }) })) : []);
      canvas.put('end', ready ? end(now) : '');
      host.drawn();
    }

    ctx.on(box, 'click', (event) => {
      if (event.target.closest('[data-archive-more]')) { kept.open += PAGE; read()?.then(() => read()); } else if (event.target.closest('[data-lost="again"]')) { state.failed = false; draw(); read(); }
    });

    draw();
    read();
    return {
      draw,
      ready: () => Boolean(state.rows || state.failed),
      tick() {
        const moves = state.rows && all().some((row) => ['way', 'looking', 'going'].includes(stand(row, state)));
        if (Date.now() - readAt >= (moves || state.failed || !state.rows ? MOVES_MS : STILL_MS)) read();
      },
      title: () => plainTitle(state.lost),
      finished: () => false,
      go() { gone = true; },
    };
  }

  const url = (id) => `${API}bundles/${encodeURIComponent(id)}`;
  const trashed = () => acts(go(at(), text('journal.window.archive.lost.back'), true), `<a class="archive-button" href="/app/settings/#trash">${text('journal.window.archive.remove.trash.go')}</a>`);
  const toList = (place) => up(at(), place ? text('journal.window.archive.lost.title', [['place', placeName(place)]]) : text('journal.window.archive.lost.title.several'));

  // A page that asks once and draws what it's told. What it asks about can have
  // changed by the time the owner answers, so that's read again before.
  function asks(box, ctx, host, { state, pull, html, press, title }) {
    box.innerHTML = '<div data-zone="main"></div>';
    const canvas = look.canvas(box);
    let gone = false;
    let shown = '';
    let readAt = 0;
    let reading = null;
    const own = {
      isGone: () => gone,
      draw() {
        if (gone) return;
        const { at: stage, html: next } = html();
        const inside = box.contains(box.ownerDocument.activeElement);
        const before = shown;
        shown = stage;
        if (canvas.put('main', next) && before && before !== stage && inside) box.querySelector('.page-title')?.focus({ preventScroll: true });
        host.drawn();
      },
      read() {
        if (gone) return null;
        readAt = Date.now();
        reading = reading || (async () => {
          let known = true;
          try { await pull(); state.failed = false; } catch (error) {
            known = false;
            if (error && error.status === 404) state.missing = true;
            else state.failed = !state.ready;
          }
          reading = null;
          own.draw();
          return known;
        })();
        return reading;
      },
      // What the journal says from now on, and whether it said anything at all.
      async fresh() {
        if (reading) await reading;
        return own.read();
      },
    };
    ctx.on(box, 'click', (event) => {
      const act = event.target.closest('[data-lost]')?.getAttribute('data-lost');
      if (act === 'again') { state.failed = false; own.draw(); own.read(); } else if (act) press(act);
    });
    own.draw();
    own.read();
    return Object.assign(own, {
      panel: {
        draw: own.draw,
        ready: () => Boolean(state.ready || state.failed || state.missing),
        tick() { if (!state.over && !state.runs && Date.now() - readAt >= (state.moving ? SOON_MS : state.asked ? MOVES_MS : STILL_MS)) own.read(); },
        title, finished: () => false,
        go() { gone = true; },
      },
    });
  }
  const failing = () => ({ at: 'failed', html: `${toList(null)}<p class="archive-card" role="alert">${text('journal.window.archive.lost.failed')}</p>${again()}` });

  // ── removing one ──
  function mountOne(box, ctx, host, { bundle: id }) {
    const state = { ready: false, failed: false, missing: false, bundle: null, leaving: null, outs: null, drives: null, lost: [], place: null, asked: false, sent: false, runs: false, moving: false, over: false, unsent: '' };

    // It's in the trash when the journal has no such bundle anymore, and not when
    // it was only asked to. Until then it can still fail.
    async function pull() {
      let bundle = null;
      try { bundle = await ctx.read(url(id), { fresh: true }); } catch (error) {
        if (!(state.moving || state.sent) || codeOf(error) !== 'no_such_bundle') throw error;
        Object.assign(state, { ready: true, moving: false, over: true });
        host.refresh();
        return;
      }
      if (bundle && bundle.removing) {
        going.add(id);
        host.names.set(id, bundle.name || '');
        Object.assign(state, { ready: true, bundle, moving: true, unsent: '' });
        return;
      }
      going.delete(id);
      const [leaving, outs, places, drives] = await Promise.all([ctx.read(`${url(id)}/remove`, { fresh: true }), ctx.read(`${API}out`, { fresh: true }),
        ctx.read(`${API}places`, { fresh: true }), ctx.read(`${API}drives`, { fresh: true })]);
      if (!bundle || !leaving || !leaving.erased_at) throw new Error('no answer about removing it');
      const was = bundle.place || (list(bundle.places).find((one) => one.state === 'lost') || {}).place;
      const place = lostOf(places).find((one) => one.id === was) || null;
      Object.assign(state, { ready: true, moving: false, sent: false, bundle, leaving, outs, drives, lost: lostOf(places), place, isLost: bundle.state === 'lost' || (bundle.state === 'damaged' && Boolean(bundle.lost || !list(leaving.places).length)) });
      host.names.set(id, bundle.name || '');
    }

    // How the last try ended. A new one clears it.
    function failed(bundle) {
      const it = bundle.last;
      if (!it || it.ask !== 'remove') return '';
      const why = global.SolArchiveBundle.LAST[it.code];
      return needs(text('journal.window.archive.bundle.last.remove'), line(why || 'journal.window.archive.bundle.last.other'), why ? '' : `<p class="archive-code">${esc(it.code)}</p>`);
    }

    function stays(weight) {
      const count = weight.not_in_it;
      if (unknown(weight)) return line('journal.window.archive.lost.remove.stays.unknown');
      return many(count) ? `<p>${text('journal.window.archive.lost.remove.stays', counted(many(count)))} ${linkTo(filesAt(id), text('journal.window.archive.bundle.shared.which'))}</p>` : line('journal.window.archive.lost.remove.stays.all');
    }

    function html() {
      const { bundle, leaving, place } = state;
      if (state.missing) return { at: 'missing', html: `${toList(null)}${head(text('journal.window.archive.bundle.gone.title'), text('journal.window.archive.inside.gone'))}` };
      if (!state.ready) return state.failed ? failing() : { at: 'loading', html: `${toList(null)}${loading()}` };
      const top = toList(place);
      const called = [['bundle', nameOf(bundle)]];
      const where = [['place', placeName(place)]];
      if (state.over) return { at: 'over', html: `${top}${head(text('journal.window.archive.remove.done.title', called))}${leaving ? `<div class="archive-card">${line('journal.window.archive.lost.remove.trash', [['day', day(leaving.erased_at)]])}</div>` : ''}${trashed()}` };
      if (state.moving) return { at: 'moving', html: `${top}${head(`<span class="archive-path">${esc(nameOf(bundle))}</span>`)}<div class="archive-card" role="status"><h2>${text('journal.window.archive.remove.moving')}</h2>${line('journal.window.archive.remove.moving.line')}</div>${acts(go(at(), text('journal.window.archive.lost.back'), true))}` };
      if (state.asked) return { at: 'asked', html: `${top}${head(text('journal.window.archive.remove.moving'))}` };
      if (!state.isLost) return { at: 'not', html: `${top}${head(esc(nameOf(bundle)))}<p class="archive-card">${text('journal.window.archive.lost.remove.not')}</p>${acts(go(look.at(id), text('journal.window.archive.bring.see')))}` };
      const title = head(text(leaving.again ? 'journal.window.archive.lost.remove.title' : 'journal.window.archive.remove.title', called));
      if (bundle.again && !leaving.again) return { at: 'way', html: `${top}${title}${card(text('journal.window.archive.lost.remove.way.title'), line('journal.window.archive.lost.remove.way'))}${acts(go(at(), text('journal.window.archive.lost.back'), true))}` };
      const it = holding(state.outs, [{ id, place: place ? place.id : undefined }], state.lost);
      if (it) return { at: 'held', html: `${top}${title}${held(it)}${acts(go(at(), text('journal.window.archive.lost.back'), true))}` };
      const here = place && pluggedIn(state.drives, place.id) && !(leaving.again && !unknown(leaving) && !leaving.not_in_it);
      return { at: 'ask', says: JSON.stringify([Boolean(here), leaving.again, unknown(leaving), leaving.not_in_it]), html: `${top}${title}${failed(bundle)}${state.unsent ? note(text(state.unsent), ' role="alert"') : ''}${here ? readable(place.id) : ''}
        <div class="archive-card">${leaving.again ? stays(leaving) : line('journal.window.archive.lost.remove.only', where)}
          ${line('journal.window.archive.lost.remove.trash', [['day', day(leaving.erased_at)]])}${line('journal.window.archive.lost.remove.after', where)}</div>
        ${acts(button('yes', text('journal.window.archive.remove.yes')), go(at(), text('journal.window.archive.remove.keep'), true))}` };
    }

    async function yes() {
      if (state.asked) return;
      const before = html().says;
      Object.assign(state, { asked: true, unsent: '' });
      own.draw();
      try {
        // A copy of it can have begun to come out since this was drawn, or the
        // drive is there by now. What they weren't told, they haven't agreed to.
        const known = await own.fresh();
        state.asked = false;
        if (own.isGone() || state.over || state.moving) return;
        if (!known || html().says !== before) {
          if (!known) state.unsent = 'journal.window.archive.lost.failed';
          own.draw();
          return;
        }
        // What's read before it's answered says nothing about it.
        Object.assign(state, { asked: true, runs: true });
        await ctx.write(`${url(id)}/remove`, sends());
        going.add(id);
        Object.assign(state, { moving: true, sent: true });
        host.refresh();
      } catch (error) {
        state.sent = !refuses(error);
        state.unsent = refuses(error) ? 'journal.window.archive.bundle.refused.now' : 'journal.window.archive.bundle.unsent';
      }
      Object.assign(state, { asked: false, runs: false });
      own.draw();
      own.read();
    }

    const own = asks(box, ctx, host, { state, pull, html, press: (act) => { if (act === 'yes') yes(); }, title: () => (state.bundle ? nameOf(state.bundle) : '') });
    return own.panel;
  }

  // ── removing all the others ──
  // Only the ones that nobody is bringing in again. They go one after another,
  // and the page says how far it is.
  function mountRest(box, ctx, host) {
    const state = { ready: false, failed: false, rows: [], except: [], unknown: 0, lost: [], places: [], outs: null, drives: null, until: '', runs: false, over: false, cut: false, done: 0, of: 0, checking: false, unsent: '' };
    const open = (found) => found.rows.filter((row) => !row.again && !going.has(row.id));

    async function pull() {
      const [found, outs, places, drives] = await Promise.all([rowsOf(ctx), ctx.read(`${API}out`, { fresh: true }), ctx.read(`${API}places`, { fresh: true }), ctx.read(`${API}drives`, { fresh: true })]);
      const rows = open(found);
      const until = rows.length ? (await ctx.read(`${url(rows[0].id)}/remove`, { fresh: true })).erased_at : '';
      if (state.runs) return;
      const ids = new Set(rows.map((row) => row.place));
      Object.assign(state, { ready: true, rows, until, outs, drives, except: found.rows.filter((row) => row.again && !going.has(row.id)), unknown: found.unknown.length, places: lostOf(places), lost: lostOf(places).filter((one) => !rows.length || ids.has(one.id) || ids.has(undefined)) });
    }

    function except() {
      const all = state.except;
      if (!all.length) return '';
      return all.length === 1 ? line('journal.window.archive.lost.rest.except', [['bundle', nameOf(all[0])]]) : line('journal.window.archive.lost.rest.except.many', counted(all.length));
    }

    function html() {
      const [one] = state.lost;
      const single = state.lost.length === 1;
      const top = toList(single ? one : null);
      if (!state.ready) return state.failed ? failing() : { at: 'loading', html: `${top}${loading()}` };
      if (state.runs) return { at: 'runs', html: `${top}${head(text('journal.window.archive.lost.rest.moving'))}<p class="archive-card" role="status">${text('journal.window.archive.lost.rest.far', counted(state.of, [['done', number(state.done)]]))}</p>` };
      if (state.over) return { at: 'over', html: `${top}${head(text('journal.window.archive.lost.rest.done', counted(state.done)))}<div class="archive-card">${line('journal.window.archive.lost.rest.trash', [['day', day(state.until)]])}</div>${trashed()}` };
      if (state.cut) return { at: 'cut', html: `${top}${head(text('journal.window.archive.lost.rest.cut.title', counted(state.of, [['done', number(state.done)]])))}<p class="archive-card" role="alert">${text('journal.window.archive.lost.rest.cut')}</p>${state.unsent ? note(text(state.unsent), ' role="alert"') : ''}${acts(button('yes', text('journal.window.archive.setup.again')), go(at(), text('journal.window.archive.lost.back'), true))}` };
      if (!state.rows.length) return { at: 'none', html: `${top}${head(text('journal.window.archive.lost.rest.none'))}${acts(go(at(), text('journal.window.archive.lost.back'), true))}` };
      const others = state.except.length + state.unknown;
      const title = head(text(others ? 'journal.window.archive.lost.rest.title' : 'journal.window.archive.lost.rest.title.all', counted(state.rows.length)));
      const it = holding(state.outs, state.rows, state.places);
      if (it) return { at: 'held', html: `${top}${title}${held(it)}${acts(go(at(), text('journal.window.archive.lost.back'), true))}` };
      const here = state.lost.find((each) => pluggedIn(state.drives, each.id));
      const where = single ? [['place', placeName(one)]] : undefined;
      return { at: 'ask', says: here ? here.id : 'away', html: `${top}${title}${state.unsent ? note(text(state.unsent), ' role="alert"') : ''}${here ? readable(here.id) : ''}
        <div class="archive-card">${line(single ? 'journal.window.archive.lost.rest.only' : 'journal.window.archive.lost.rest.only.several', where)}${except()}
          ${state.unknown ? line('journal.window.archive.lost.rest.unknown', counted(state.unknown)) : ''}
          ${line('journal.window.archive.lost.rest.trash', [['day', day(state.until)]])}${line(single ? 'journal.window.archive.lost.rest.after' : 'journal.window.archive.lost.rest.after.several', where)}
          ${line('journal.window.archive.lost.rest.might')}</div>
        ${acts(button('yes', text('journal.window.archive.lost.rest.yes')), go(at(), text('journal.window.archive.lost.rest.keep'), true))}` };
    }

    async function yes() {
      if (state.runs || state.checking) return;
      state.checking = true;
      const asked = new Set(state.rows.map((row) => row.id));
      const before = state.cut ? { done: state.done, of: state.of } : { done: 0, of: asked.size };
      const cut = state.cut;
      Object.assign(state, { cut: false, unsent: '' });
      const told = html().says;
      const known = await own.fresh();
      state.checking = false;
      if (own.isGone()) return;
      if (!known) { Object.assign(state, { cut, unsent: 'journal.window.archive.lost.failed' }); own.draw(); return; }
      // Nobody said yes to one that wasn't there, and one that's being brought in
      // again by now isn't among them anymore.
      const all = state.rows.filter((row) => asked.has(row.id));
      if (!all.length || html().at !== 'ask' || html().says !== told) { own.draw(); return; }
      Object.assign(state, { runs: true, ...before, of: before.done + all.length });
      own.draw();
      for (const row of all) {
        try { await ctx.write(`${url(row.id)}/remove`, sends()); } catch (error) {
          if (!(error && error.status === 404)) { state.cut = true; break; }
        }
        going.add(row.id);
        state.done += 1;
        if (own.isGone()) return;
        own.draw();
      }
      Object.assign(state, { runs: false, over: !state.cut });
      host.refresh();
      if (state.cut) state.rows = all.filter((row) => !going.has(row.id));
      own.draw();
    }

    const own = asks(box, ctx, host, { state, pull, html, press: (act) => { if (act === 'yes') yes(); }, title: () => plain('journal.window.archive.lost.title.several') });
    return own.panel;
  }

  // ── which files the new one hasn't got ──
  function mountFiles(box, ctx, host, { bundle, open }) {
    return drive().files(box, ctx, host, {
      bundle, open,
      url: (given) => `${url(bundle)}/not_in_it?${given}`,
      at: (folder) => filesAt(bundle, folder),
      back: [at(), text('journal.window.archive.lost.back')],
      title: 'journal.window.archive.lost.files.title',
      what: (called) => text(called ? 'journal.window.archive.lost.files.what' : 'journal.window.archive.lost.files.what.unnamed', called ? [['bundle', called]] : undefined),
      none: 'journal.window.archive.lost.files.none',
    });
  }

  // ── on the page of a drive that's lost ──
  // That something is plugged in where it was says nothing. It turned up when the
  // journal knows it as that one.
  function about(own, drives, now) {
    const name = placeName(own);
    const [used] = stars().parts(now);
    const said = own.since ? text('journal.window.archive.lost.since', [['day', day(own.since)]]) : '';
    const rest = acts(go(at(), text('journal.window.archive.lost.title', [['place', name]])));
    if (!pluggedIn(drives, own.id)) return `<div class="archive-card">${said ? `<p>${said}</p>` : ''}${line('journal.window.archive.lost.away')}</div>${rest}`;
    const title = text('journal.window.archive.lost.turned.title', [['place', name]]);
    if (!used) return `${card(title, line('journal.window.archive.lost.turned.pick'), acts(go(SETUP, text('journal.window.archive.lost.turned.pick.go'), true)))}${rest}`;
    return `${card(title, line('journal.window.archive.lost.turned.other', [['drive', placeName(used)], ['place', name]]), line('journal.window.archive.lost.turned.out'), acts(go(out().askAt({ lost: own.id }), text('journal.window.archive.lost.turned.go'), true)))}${rest}`;
  }

  function mount(box, ctx, host) {
    const page = pageOf(global.location.search) || { what: 'list' };
    return { list: mountList, one: mountOne, rest: mountRest, files: mountFiles }[page.what](box, ctx, host, page);
  }

  global.SolArchiveLost = { mount, pageOf, at, againAt, bringAt, question, say, about, pluggedIn, strong };
})(typeof window !== 'undefined' ? window : globalThis);
