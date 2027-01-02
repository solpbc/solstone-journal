// SPDX-License-Identifier: AGPL-3.0-only
// Copyright (c) 2026 sol pbc

// Turning the archive off. Nothing is deleted, and the page says what stops. It
// takes as long as what the journal is doing right now, so it's only said to be
// off once the journal says so.
(function (global) {
  'use strict';

  const look = global.SolArchiveLook;
  const { API, esc, text, icon, size, counted, list, many, head } = look;
  const stars = () => global.SolArchiveStars;
  const lost = () => global.SolArchiveLost;

  const MOVES_MS = 2000;
  const STILL_MS = 30000;
  const KEPT = '/app/archive/?page=kept';
  const refuses = (error) => [400, 403, 409].includes(error && error.status);
  const line = (id, args) => `<p>${text(id, args)}</p>`;
  const needs = (title, ...inside) => `<div class="archive-card archive-card--needs"><h2>${icon('triangle-alert')}<span>${title}</span></h2>${inside.join('')}</div>`;

  // What's on its way in, and stops there.
  function coming({ rows, count, far }, place) {
    if (!count) return '';
    if (count > 1 || !rows.length) return needs(text('journal.window.archive.off.busy.title.many', counted(count)), line('journal.window.archive.off.busy.many', [['place', place]]));
    return needs(text('journal.window.archive.off.busy.title', [['bundle', rows[0].name || look.nameless()]]),
      far ? line('journal.window.archive.off.busy', [['done', size(far.done)], ['size', size(far.of)], ['place', place]]) : line('journal.window.archive.off.busy.some', [['place', place]]));
  }

  const notes = (now) => global.SolArchiveOldKey.notes(now);

  // The archive once it's off: which drive it's on, and how to go on.
  function about(was, now) {
    const shut = stars().ahead(now, was.place);
    return `${head(text('journal.window.archive.off.done.title'), text('journal.window.archive.off.done.lede', [['day', look.day(was.since)]]))}
      <div class="archive-card"><h2>${text('journal.window.archive.off.done.has', counted(many(was.bundles), [['place', was.name || look.plain('journal.window.archive.setup.nameless')]]))}</h2>
        ${shut ? '' : line('journal.window.archive.off.done.what', [['size', size(many(was.bytes))]])}${line('journal.window.archive.off.key')}${global.SolArchiveOldKey.all(now)}
        <div class="archive-actions"><a class="archive-button archive-button--main" href="/app/archive/?page=setup" data-archive-page="setup">${text(shut ? 'journal.window.archive.about.on' : 'journal.window.archive.off.done.again')}</a></div></div>
      <p class="archive-note">${text('journal.window.archive.off.done.imports')}</p>`;
  }

  function mount(box, ctx, host) {
    box.innerHTML = '<div data-zone="main"></div>';
    const canvas = look.canvas(box);
    const state = { place: null, coming: null, out: false, failed: false, asked: false, unsent: '' };
    let gone = false;
    let reading = null;
    let readAt = 0;
    let shown = '';

    async function pull() {
      readAt = Date.now();
      try {
        const [places, way, outs] = await Promise.all([
          ctx.read(`${API}places`, { fresh: true }), ctx.read(`${API}bundles?${new URLSearchParams({ state: 'queued,reading,saving', limit: '2' })}`, { fresh: true }), ctx.read(`${API}out`, { fresh: true })]);
        const rows = list(way && way.bundles);
        const count = Math.max(rows.length, many(way && way.found));
        let far = null;
        if (count === 1 && rows[0].state === 'saving') {
          const { saving = {}, bytes } = await ctx.read(`${API}bundles/${encodeURIComponent(rows[0].id)}`, { fresh: true }).catch(() => ({}));
          const of = many(saving.of && saving.of.bytes) || many(bytes);
          if (many(saving.done && saving.done.bytes) && of) far = { done: Math.min(of, saving.done.bytes), of };
        }
        if (gone) return;
        Object.assign(state, { place: list(places && places.places).find((one) => one.state !== 'lost') || {}, coming: { rows, count, far }, out: list(outs && outs.out).some((one) => !global.SolArchiveOut.isOver(one)), failed: false });
      } catch {
        if (gone) return;
        state.failed = !state.place;
      }
      draw();
    }
    function read() {
      if (!reading && !gone) reading = pull().finally(() => { reading = null; });
      return reading;
    }

    function html() {
      const { place } = state;
      const top = `<a class="sol-parent" href="${KEPT}" data-archive-page="kept">${text('journal.window.archive.kept.title')}</a>`;
      if (state.asked) return ['asked', `${top}${head(text('journal.window.archive.off.going'))}<p class="archive-card" role="status">${text('journal.window.archive.off.going.line')}</p>`];
      const title = head(text('journal.window.archive.off.title'));
      if (!place) {
        return state.failed ? ['failed', `${top}${title}<p class="archive-card" role="alert">${text('journal.window.archive.off.failed')}</p><div class="archive-actions"><button type="button" class="archive-button" data-off="again">${text('journal.window.archive.setup.again')}</button></div>`]
          : ['loading', `${top}${title}${global.SurfaceState.loading({ text: look.plain('journal.window.archive.inside.loading'), busy: false })}`];
      }
      const name = place.name || look.plain('journal.window.archive.setup.nameless');
      const { strong } = lost();
      return ['ask', `${top}${title}${state.unsent ? `<p class="archive-note" role="alert">${text(state.unsent)}</p>` : ''}
        ${coming(state.coming, name)}${state.out ? needs(text('journal.window.archive.off.out.title'), line('journal.window.archive.off.out')) : ''}
        <div class="archive-card">${many(place.holds) ? strong('journal.window.archive.off.nothing', counted(many(place.holds), [['place', name]])) : strong('journal.window.archive.off.nothing.none')}
          ${strong('journal.window.archive.off.while')}${global.SolArchiveStars.ahead(host.now(), place.id) ? '' : strong('journal.window.archive.off.open')}${line('journal.window.archive.off.key')}${notes(host.now())}</div>
        <div class="archive-actions"><button type="button" class="archive-button" data-off="yes">${text('journal.window.archive.off.yes')}</button><a class="archive-button archive-button--main" href="${esc(KEPT)}" data-archive-page="kept">${text('journal.window.archive.off.no')}</a></div>`];
    }
    function draw() {
      if (gone) return;
      const [at, next] = html();
      const inside = box.contains(box.ownerDocument.activeElement);
      const before = shown;
      shown = at;
      if (canvas.put('main', next) && before && before !== at && inside) box.querySelector('.page-title')?.focus({ preventScroll: true });
      host.drawn();
    }

    // The view itself says that it's off, as soon as the journal does.
    async function yes() {
      if (state.asked) return;
      Object.assign(state, { asked: true, unsent: '' });
      draw();
      try { await ctx.write(`${API}off`, global.SolArchiveOut.sends()); } catch (error) {
        // It was off already: then that's what the journal says next.
        if (!(error && error.status === 404)) {
          Object.assign(state, { asked: false, unsent: refuses(error) ? 'journal.window.archive.bundle.refused.now' : 'journal.window.archive.bundle.unsent' });
        }
      }
      if (gone) return;
      readAt = Date.now();
      draw();
      host.refresh();
    }

    ctx.on(box, 'click', (event) => {
      const act = event.target.closest('[data-off]')?.getAttribute('data-off');
      if (act === 'yes') yes();
      else if (act === 'again') { state.failed = false; draw(); read(); }
    });

    draw();
    read();
    return {
      draw,
      ready: () => Boolean(state.place || state.failed),
      tick() {
        if (Date.now() - readAt < (state.asked ? MOVES_MS : STILL_MS)) return;
        if (!state.asked) { read(); return; }
        readAt = Date.now();
        host.refresh();
      },
      title: () => look.plain('journal.window.archive.off.title'),
      finished: () => false,
      go() { gone = true; },
    };
  }

  global.SolArchiveOff = { mount, about };
})(typeof window !== 'undefined' ? window : globalThis);
