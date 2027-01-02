// SPDX-License-Identifier: AGPL-3.0-only
// Copyright (c) 2026 sol pbc

// What solstone can import out of one bundle: one row for each export in it.
// Importing makes an import ready, and the owner reviews it on the import page,
// so nothing here says that anything is in the journal.
(function (global) {
  'use strict';

  const look = global.SolArchiveLook;
  const { API, esc, text, plain, icon, counted, codeOf, list, many, head } = look;

  const COMES_MS = 3000;
  const AWAY_MS = 10000;
  const STILL_MS = 30000;
  const sends = (value) => ({ method: 'POST', headers: { 'Content-Type': 'application/json' }, body: JSON.stringify(value), bounds: global.READ_BOUNDS.read, noAuthRedirect: true });

  const WHY = {
    too_many: 'journal.window.archive.parts.why.many',
    too_big: 'journal.window.archive.parts.why.big',
    no_room: 'journal.window.archive.parts.why.room',
    file_changed: 'journal.window.archive.parts.why.changed',
    kept_failing: 'journal.window.archive.parts.why.failing',
    needs_password: 'journal.window.archive.parts.why.password',
  };
  const REFUSED = {
    place_gone: 'journal.window.archive.parts.refused.place',
    no_room: 'journal.window.archive.parts.refused.room',
    getting_ready: 'journal.window.archive.parts.refused.ready',
    busy: 'journal.window.archive.parts.refused.ready',
    not_now: 'journal.window.archive.parts.refused.ready',
    needs_password: 'journal.window.archive.parts.why.password',
    source_gone: 'journal.window.archive.bundle.last.source',
    file_changed: 'journal.window.archive.bundle.last.changed',
  };

  const addressOf = (bundle) => look.at(bundle, { page: 'import' });

  // How many can be imported, and how many of them are on the import page by now.
  // One in a locked zip can't be once its password isn't here.
  function tally(answer) {
    const all = list(answer && answer.parts);
    const can = all.filter((one) => one.import || one.bringing || !one.needs_password);
    return { all: can.length, locked: all.length - can.length, done: all.filter((one) => one.import).length, skipped: many(answer && answer.not_asked && answer.not_asked.count) };
  }

  // The way here from the bundle's page, or nothing when there is nothing to do.
  function way(bundle, answer) {
    const { all, locked, done, skipped } = tally(answer);
    if (!all && !locked && !skipped) return '';
    const line = !all ? text(locked ? 'journal.window.archive.parts.locked' : 'journal.window.archive.parts.skipped', counted(locked || skipped))
      : done ? text('journal.window.archive.parts.done', [['done', look.number(done)], ['all', look.number(all + locked)]])
        : text('journal.window.archive.parts.count', counted(all));
    return `<div class="archive-card"><p>${line}</p>${all || skipped ? `<div class="archive-actions"><a class="archive-button" href="${esc(addressOf(bundle))}" data-archive-look>${text(all ? 'journal.window.archive.parts.go' : 'journal.window.archive.parts.go.left')}</a></div>` : ''}</div>`;
  }

  // The button, what comes in its place and the link have one id, so whoever is
  // on it stays there.
  function control(one, { can, asked }) {
    const id = `id="archive-part-${Number(one.file)}"`;
    const named = [['name', one.name]];
    if (one.import) return `<a ${id} class="archive-button" href="/app/import/${encodeURIComponent(one.import)}" aria-label="${text('journal.window.archive.parts.open.it', named)}">${text('journal.window.archive.parts.open')}</a>`;
    if (one.bringing || asked.has(one.file)) return `<span ${id} class="archive-row-facts" tabindex="-1" role="status">${text('journal.window.archive.parts.coming')}</span>`;
    if (one.needs_password) return `<span ${id} class="archive-row-facts" tabindex="-1">${text('journal.window.archive.parts.why.password')}</span>`;
    return can ? `<button ${id} type="button" class="archive-button" data-part="${Number(one.file)}" aria-label="${text('journal.window.archive.parts.import.it', named)}">${text('journal.window.archive.parts.import')}</button>` : '';
  }

  function row(one, names, state) {
    const around = [...list(one.inside), ...look.steps([one.path]).slice(0, -1)];
    const facts = [names && names[one.importer] && esc(names[one.importer]), Number.isFinite(one.size) && look.size(one.size)].filter(Boolean);
    return `${icon('folder-archive')}<div class="archive-row-name"><b>${esc(one.name)}</b>
        ${around.length ? `<span class="archive-row-where">${look.where(around)}</span>` : ''}
        ${facts.length ? `<span class="archive-row-facts">${facts.map((fact) => `<span>${fact}</span>`).join('')}</span>` : ''}</div>
      <div class="archive-part-act">${control(one, state)}</div>`;
  }

  // Where it's read from, when that matters right now.
  function source(from, place, now) {
    if (from.is === 'source') return text('journal.window.archive.parts.source');
    if (from.there) return '';
    // No drive is named, so nothing is said about one being unplugged.
    return from.place && !global.SolArchiveStars.ahead(now, from.place) ? text('journal.window.archive.parts.away', [['place', place]]) : text('journal.window.archive.parts.part');
  }

  function skipped(answer) {
    const { count, first } = (answer && answer.not_asked) || {};
    if (!many(count)) return '';
    const rows = list(first);
    return `<h2 class="archive-section">${text('journal.window.archive.parts.skipped', counted(many(count)))}</h2>
      <ul class="archive-left">${rows.map((one) => `<li><b class="archive-path">${esc(one.name)}</b><span>${text(WHY[one.why] || 'journal.window.archive.parts.why.other')}</span></li>`).join('')}</ul>
      ${many(count) > rows.length ? `<p class="archive-note">${text('journal.window.archive.parts.skipped.more', counted(many(count) - rows.length))}</p>` : ''}`;
  }

  const SKELETON = '<div data-zone="head"></div><div data-zone="last"></div><div data-zone="top"></div><ul class="archive-rows archive-rows--parts" data-zone="rows"></ul><div data-zone="end"></div>';

  function mount(box, ctx, host) {
    box.innerHTML = SKELETON;
    const canvas = look.canvas(box);
    const id = host.bundle;
    const url = `${API}bundles/${encodeURIComponent(id)}`;
    const state = { answer: null, bundle: null, missing: false, ready: true, failed: false, unsent: '', seen: false };
    const asked = new Map(); // the files that were pressed, and when
    let gone = false;
    let reading = null;
    let readAt = 0;
    let pause = look.SOON_MS;

    const name = () => (state.bundle && state.bundle.name) || host.names.get(id) || plain('journal.window.archive.bundle.title');
    const from = () => (state.answer && state.answer.from) || {};
    const can = () => from().is === 'source' || Boolean(from().there);
    function placeName() {
      const found = [...list(state.bundle && state.bundle.places).map((one) => [one.place, one.name]), ...global.SolArchiveStars.parts(host.now()).map((one) => [one.place, one.name])];
      return (found.find(([place, called]) => place === from().place && called) || [])[1] || plain('journal.window.archive.setup.nameless');
    }

    function top() {
      if (!state.ready) return `<p class="archive-card" role="status">${text('journal.window.archive.parts.ready')}</p>`;
      if (!state.answer) {
        return state.failed ? `<p class="archive-card" role="alert">${text('journal.window.archive.parts.failed')}</p><div class="archive-actions"><button type="button" class="archive-button" data-part="again">${text('journal.window.archive.setup.again')}</button></div>`
          : global.SurfaceState.loading({ text: plain('journal.window.archive.parts.loading'), busy: false });
      }
      const { all, locked, done } = tally(state.answer);
      if (!all) return `<p class="archive-note">${locked ? text('journal.window.archive.parts.locked', counted(locked)) : text('journal.window.archive.parts.none')}</p>`;
      const where = done < all ? source(from(), placeName(), host.now()) : '';
      return `<p class="archive-lede">${text(from().is === 'source' ? 'journal.window.archive.parts.what.coming' : 'journal.window.archive.parts.what')}</p>
        ${where ? `<p class="archive-card archive-card--note" role="status">${where}</p>` : ''}
        ${state.unsent ? `<p class="archive-note" role="alert">${text(state.unsent)}</p>` : ''}`;
    }

    function draw() {
      if (gone) return;
      const missing = state.missing;
      canvas.put('head', `<a class="sol-parent" href="/app/archive/?${esc(new URLSearchParams({ bundle: id }))}" data-archive-look data-archive-up>${esc(name())}</a>${missing
        ? head(text('journal.window.archive.bundle.gone.title'), text('journal.window.archive.bundle.gone')) : head(text('journal.window.archive.parts.title'))}`);
      const last = !missing && state.bundle && state.bundle.last && state.bundle.last.ask === 'import' ? state.bundle : null;
      canvas.put('last', last ? global.SolArchiveBundle.last(last, state) : '');
      canvas.put('top', missing ? '' : top());
      const given = { can: can(), asked };
      canvas.rows('rows', missing ? [] : list(state.answer && state.answer.parts).map((one) => ({ key: String(one.file), html: row(one, state.answer.names, given) })));
      canvas.put('end', missing ? '' : skipped(state.answer));
      host.drawn();
    }

    async function pull() {
      const began = Date.now();
      readAt = began;
      const [parts, bundle] = await Promise.allSettled([ctx.read(`${url}/parts`, { fresh: true }), ctx.read(url, { fresh: true })]);
      if (gone) return;
      if (bundle.status === 'fulfilled' && bundle.value) {
        state.bundle = bundle.value;
        host.names.set(id, bundle.value.name || '');
        if (!bundle.value.last) state.seen = false;
      }
      if (parts.status === 'fulfilled' && parts.value) {
        const away = state.answer && !can();
        Object.assign(state, { answer: parts.value, ready: true, failed: false, missing: false });
        if (away && can() && state.unsent === REFUSED.place_gone) state.unsent = '';
        pause = look.SOON_MS;
        // From here on the journal says how far each one is.
        for (const [file, at] of asked) if (at && at < began) asked.delete(file);
      } else {
        const error = parts.reason;
        const instead = error && error.payload && error.payload.instead;
        if (error && error.status === 404 && instead && instead !== id) { host.open(instead, { replace: true }); return; }
        if (error && error.status === 404) state.missing = true;
        else if (!state.answer && codeOf(error) === 'getting_ready') { state.ready = false; pause = Math.min(look.LATER_MS, pause * 2); } else if (!state.answer) Object.assign(state, { failed: true, ready: true });
      }
      draw();
    }
    function read() {
      if (!reading && !gone) reading = pull().finally(() => { reading = null; });
      return reading;
    }
    async function readAnew() {
      await reading;
      await read();
    }

    async function bring(file) {
      asked.set(file, 0);
      state.unsent = '';
      draw();
      try {
        await ctx.write(`${url}/import`, sends({ files: [file] }));
        if (gone) return;
        asked.set(file, Date.now());
      } catch (error) {
        if (gone) return;
        asked.delete(file);
        // It's an import already, and the next answer has the link to it.
        if (codeOf(error) !== 'already_imported') {
          state.unsent = REFUSED[codeOf(error)] || ([400, 403, 404, 409].includes(error && error.status) ? 'journal.window.archive.bundle.refused.now' : 'journal.window.archive.bundle.unsent');
        }
      }
      draw();
      await readAnew();
    }

    async function seen() {
      state.seen = true;
      draw();
      try { await ctx.write(`${url}/seen`, sends({})); } catch { if (!gone) state.seen = false; }
      await readAnew();
    }

    ctx.on(box, 'click', (event) => {
      const part = event.target.closest('button[data-part]');
      if (event.target.closest('[data-bundle="seen"]')) seen();
      else if (part && part.getAttribute('data-part') === 'again') { state.failed = false; draw(); read(); } else if (part) bring(Number(part.getAttribute('data-part')));
    });

    draw();
    read();

    return {
      draw,
      ready: () => Boolean(state.answer || state.missing || state.failed || !state.ready),
      tick() {
        if (state.missing) return;
        const comes = asked.size || list(state.answer && state.answer.parts).some((one) => one.bringing);
        const every = !state.ready ? pause : comes ? COMES_MS : state.answer && can() ? STILL_MS : AWAY_MS;
        if (Date.now() - readAt >= every) read();
      },
      title: () => plain('journal.window.archive.parts.title'),
      finished: () => false,
      go() { gone = true; },
    };
  }

  global.SolArchiveParts = { mount, way, tally, addressOf };
})(typeof window !== 'undefined' ? window : globalThis);
