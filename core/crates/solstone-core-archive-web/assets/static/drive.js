// SPDX-License-Identifier: AGPL-3.0-only
// Copyright (c) 2026 sol pbc

// One drive that the archive is kept on: how it stands, the check that reads
// everything on it back, and which files couldn't be read.
(function (global) {
  'use strict';

  const look = global.SolArchiveLook;
  const { API, esc, text, plain, icon, size, counted, list, many, head } = look;
  const day = (value) => global.SolArchiveStars.day(value);
  const keyOf = (value) => global.SolArchiveStars.dayKey(value);

  const RUNS_MS = 2000;
  const AWAY_MS = 10000;
  const STILL_MS = 30000;
  const ASKED_MS = 60000;
  const PAGE = 200;
  const ID = /^[\w-]{1,64}$/;
  const sends = (value = {}) => ({ method: 'POST', headers: { 'Content-Type': 'application/json' }, body: JSON.stringify(value), bounds: global.READ_BOUNDS.read, noAuthRedirect: true });

  const KEPT = '/app/archive/?page=kept';
  const at = (place, more = {}) => `/app/archive/?${new URLSearchParams({ place, ...more })}`;
  const unreadAt = (place, bundle, open = '') => at(place, { unread: bundle, ...(open ? { in: open } : {}) });

  // The drive, or the files on it that couldn't be read back, or null.
  function pageOf(search) {
    const given = new URLSearchParams(search);
    const place = given.get('place') || '';
    if (!ID.test(place)) return null;
    const unread = given.get('unread') || '';
    return ID.test(unread) ? { place, unread, open: given.get('in') || '' } : { place };
  }

  const nameOf = (drive) => (drive && drive.name) || plain('journal.window.archive.setup.nameless');
  const button = (act, label, main = false) => `<button type="button" class="archive-button${main ? ' archive-button--main' : ''}" data-drive="${act}">${text(label)}</button>`;
  const card = (title, ...lines) => `<div class="archive-card"><h2>${text(title)}</h2>${lines.filter(Boolean).join('')}</div>`;
  const line = (id, args) => `<p>${text(id, args)}</p>`;
  const acts = (...buttons) => (buttons.filter(Boolean).length ? `<div class="archive-actions">${buttons.filter(Boolean).join('')}</div>` : '');

  const found = (drive) => drive.found || {};
  // This journal can't read one with a newer key, or that another journal uses
  // now, plugged in or not.
  const shut = (drive) => Boolean(drive.taken_over || (drive.key && drive.key.is === 'newer'));
  // Both keep a bundle from counting as checked, however often the drive is.
  const held = (drive) => list(found(drive).no_key).length + list(found(drive).no_record).length > 0;

  // When it's to be checked again. By its day the stars take the copies for old.
  function due(drive, today) {
    if (!drive.amber || held(drive) || shut(drive)) return {};
    if (today <= keyOf(drive.amber)) return { by: drive.amber };
    if (!drive.red || today <= keyOf(drive.red)) return { late: 'journal.window.archive.drive.due' };
    return { late: drive.kind === 'internal' ? 'journal.window.archive.drive.over.inside' : 'journal.window.archive.drive.over' };
  }

  // `left` when something on it isn't in the list, so that none is no answer.
  function facts(drive, today, left) {
    const fact = (label, value) => (value ? `<div><dt>${text(label)}</dt><dd>${value}</dd></div>` : '');
    const { by, late } = due(drive, today);
    const checked = found(drive).at || drive.checked;
    const isLost = drive.state === 'lost';
    const there = shut(drive) ? '' : drive.there ? line('journal.window.archive.drive.there')
      : drive.seen ? line('journal.window.archive.drive.seen', [['day', day(drive.seen)]]) : line('journal.window.archive.kept.away');
    return `<div class="archive-card archive-place">${icon('hard-drive')}<div class="archive-place-name">
        ${line(drive.kind === 'internal' ? 'journal.window.archive.kept.inside' : 'journal.window.archive.kept.external')}
        ${isLost ? line('journal.window.archive.drive.lost') : there}</div>
      ${isLost ? '' : `<dl class="archive-facts archive-place-held">
        ${fact('journal.window.archive.drive.free', Number.isFinite(drive.free) && Number.isFinite(drive.size) ? text('journal.window.archive.drive.free.of', [['free', size(drive.free)], ['size', size(drive.size)]]) : '')}
        ${fact('journal.window.archive.drive.holds', drive.taken_over || (left && !many(drive.holds)) ? '' : look.number(many(drive.holds)))}
        ${fact('journal.window.archive.drive.lacks', many(drive.lacks) && !drive.taken_over ? look.number(many(drive.lacks)) : '')}
        ${fact('journal.window.archive.drive.checked', checked ? day(checked) : '')}
        ${fact('journal.window.archive.drive.by', by ? day(by) : '')}</dl>`}
      ${late && !drive.coming && !reads(drive) ? `<p class="archive-place-held archive-place-bad">${text(late)}</p>` : ''}</div>`;
  }

  // What another journal put there, or this one before it was put back to an
  // earlier day, still comes in, or that has stopped.
  function coming(drive, asked) {
    const it = drive.coming;
    if (!it || drive.state === 'lost' || shut(drive)) return '';
    if (!it.code) return card('journal.window.archive.kept.unread', line('journal.window.archive.join.doing.how'), global.SolArchiveJoin.steps({ ...it, name: nameOf(drive) }));
    return stuck(it, asked);
  }
  const retry = (asked) => (asked ? `<p role="status">${text('journal.window.archive.bundle.asked')}</p>` : acts(button('try_again', 'journal.window.archive.setup.again', true)));
  const stuck = (it, asked) => `<div class="archive-card archive-card--needs"><h2>${icon('triangle-alert')}<span>${text('journal.window.archive.kept.unread')}</span></h2>${global.SolArchiveJoin.stopped(it.code)}
      ${retry(asked)}</div>`;

  // Bundles whose own list isn't whole. The journal reads what's there, which can
  // take a night, and each one it can name is in the list from then on. What's left
  // after that said no name at all, and no other try changes it.
  // Lists that still come in go first, and until then this only waits.
  const rests = (drive) => (!shut(drive) && !drive.coming && drive.reading) || null;
  const reads = (drive) => Boolean(rests(drive)) && !drive.reading.code && !drive.reading.waits;
  function rest(drive, asked) {
    const count = many(drive.unlisted);
    const it = rests(drive);
    const note = (id) => (count ? `<p class="archive-card archive-card--note">${text(id, counted(count))}</p>` : '');
    if (!it) return note(shut(drive) || drive.coming ? 'journal.window.archive.join.unlisted' : 'journal.window.archive.join.nameless');
    if (it.code) return stuck(it, asked) + note('journal.window.archive.join.unlisted');
    // One that's plugged in and still can't be read may need to be asked again.
    return card('journal.window.archive.join.rest.title', count ? line('journal.window.archive.join.unlisted', counted(count)) : '', line('journal.window.archive.join.rest'),
      global.SolArchiveJoin.waits({ ...it, name: nameOf(drive) }), global.SolArchiveJoin.far(it), it.waits === 'drive' && drive.there ? retry(asked) : '');
  }

  function check(drive, asked, back) {
    const it = drive.check;
    // None begins until everything is in, or while the rest is being read.
    if ((drive.coming || reads(drive)) && !(it && it.state === 'running')) return '';
    // One that was lost and is back has to be read whole, and has no day yet.
    if (drive.state === 'lost' || shut(drive) || (!it && !drive.checked && !many(drive.holds) && !many(drive.lacks))) return '';
    const asks = (...buttons) => (asked ? `<p role="status">${text('journal.window.archive.drive.check.asked')}</p>` : acts(...buttons));
    const far = it && Number.isFinite(it.done) && many(it.of) ? [['done', size(it.done)], ['size', size(it.of)]] : null;
    const title = 'journal.window.archive.drive.check.title';
    // It was lost and is back, and nothing on it counts until this is done.
    if (it && it.state === 'running' && back) {
      return card('journal.window.archive.lost.reading.title', !drive.there ? line('journal.window.archive.drive.check.away') : far ? line('journal.window.archive.lost.reading', far) : line('journal.window.archive.lost.reading.turn'),
        drive.quiet ? line('journal.window.archive.bundle.quiet') : line('journal.window.archive.lost.reading.stay'));
    }
    if (it && it.state === 'running') {
      const how = !drive.there ? line('journal.window.archive.drive.check.away') : far ? line('journal.window.archive.drive.check.far', far) : line('journal.window.archive.drive.check.turn');
      return card('journal.window.archive.drive.check.running', how, drive.quiet ? line('journal.window.archive.bundle.quiet') : asks(button('stop', 'journal.window.archive.drive.check.stop')));
    }
    if (it) {
      return card(title, line(far ? 'journal.window.archive.drive.check.cut' : 'journal.window.archive.drive.check.cut.short', far || undefined),
        drive.there ? asks(button('check', 'journal.window.archive.drive.check.on', true)) : line('journal.window.archive.drive.check.plug.on'));
    }
    return card(title, line('journal.window.archive.drive.check.what'),
      drive.there ? asks(button('check', 'journal.window.archive.drive.check.go', true)) : line('journal.window.archive.drive.check.plug'));
  }

  // How the last check ended, when it couldn't be done. A new one clears it.
  function last(drive) {
    const it = drive.last;
    if (!it || !it.code || it.ask !== 'check' || drive.check?.state === 'running') return '';
    const known = global.SolArchiveBundle.LAST[it.code];
    return `<div class="archive-card archive-card--needs" role="status"><h2>${icon('triangle-alert')}<span>${text('journal.window.archive.drive.check.failed')}</span></h2>
      <p>${text(known || 'journal.window.archive.bundle.last.other')}</p>${known ? '' : `<p class="archive-code">${esc(it.code)}</p>`}</div>`;
  }

  // What couldn't be read back, each bundle under its own reason. Where nobody
  // can say which files, there is no number and nothing to open.
  function bad(drive) {
    const { unreadable, no_key: noKey, no_record: noRecord, names } = found(drive);
    const [keyless, recordless] = [list(noKey), list(noRecord)];
    const other = list(unreadable).filter((one) => !keyless.includes(one.bundle) && !recordless.includes(one.bundle));
    const files = other.filter((one) => many(one.files));
    const part = other.filter((one) => !many(one.files)).map((one) => one.bundle);
    const called = (id) => (names && names[id]) || look.nameless();
    const group = (id, ids) => (ids.length ? line(id, [['names', look.named(ids, names)]]) : '');
    const rows = files.map(({ bundle, files: count }) => `<li><b class="archive-path">${esc(called(bundle))}</b>${look.linkTo(unreadAt(drive.id, bundle), text('journal.window.archive.drive.found.files', counted(many(count))), ` aria-label="${text('journal.window.archive.drive.found.files.of', counted(many(count), [['bundle', called(bundle)]]))}"`)}</li>`);
    const all = [
      rows.length ? `<ul class="archive-shared">${rows.join('')}</ul>` : '',
      group('journal.window.archive.drive.found.part', part),
      group('journal.window.archive.drive.found.key', keyless),
      // With a number, the page with the files says it. One with a
      // damaged record can't be removed, so this doesn't stand under those.
      drive.there && (part.length || keyless.length) ? line('journal.window.archive.drive.found.again') : '',
      group('journal.window.archive.drive.found.record', recordless),
    ].filter(Boolean);
    return all.length ? card('journal.window.archive.drive.found.title.now', ...all) : '';
  }
  // What no key of this journal opens is nobody's here, and is never removed.
  const closed = (drive) => (many(drive.unknown_pieces) ? card('journal.window.archive.join.closed.title', line('journal.window.archive.join.closed', counted(many(drive.unknown_pieces)))) : '');
  // What an earlier check found says nothing next to one that couldn't be done.
  const good = (drive) => (found(drive).at && drive.state !== 'lost' && !drive.taken_over && !last(drive) && !drive.coming && !many(drive.unknown_pieces) && !many(drive.unlisted) ? card('journal.window.archive.drive.found.title', line('journal.window.archive.drive.found.all', [['day', day(found(drive).at)]])) : '');

  function still(drive) {
    const left = drive.still_there && many(drive.still_there.bundles);
    return left ? `<p class="archive-note">${text('journal.window.archive.drive.still', counted(left))}</p>` : '';
  }

  const up = (url, label) => `<a class="sol-parent" href="${esc(url)}" data-archive-look data-archive-up>${label}</a>`;
  const again = () => acts(button('again', 'journal.window.archive.setup.again'));
  const lost = () => global.SolArchiveLost;

  function mountDrive(box, ctx, host, { place }) {
    box.innerHTML = ['head', 'key', 'coming', 'rest', 'last', 'bad', 'facts', 'lost', 'check', 'end'].map((name) => `<div data-zone="${name}"></div>`).join('');
    const canvas = look.canvas(box);
    const url = `${API}places/${encodeURIComponent(place)}`;
    const state = { drive: null, missing: false, failed: false, naming: false, saving: false, unnamed: false, asked: '', askedAt: 0, unsent: '', asking: false, saying: false, drives: null };
    let gone = false;
    let reading = null;
    let readAt = 0;
    let renamed = 0;

    const field = () => box.querySelector('#archive-drive-name');

    function title() {
      const { drive } = state;
      const to = up(KEPT, text('journal.window.archive.kept.title'));
      if (state.missing) return `${to}${head(text('journal.window.archive.drive.gone.title'), text('journal.window.archive.drive.gone'))}`;
      if (!drive) return `${to}${head(text('journal.window.archive.drive.title'))}`;
      if (!state.naming) return `${to}${head(`<span class="archive-path">${esc(nameOf(drive))}</span>`)}${acts(button('name', 'journal.window.archive.bundle.name'))}`;
      return `${to}<h1 class="page-title visually-hidden" tabindex="-1">${esc(nameOf(drive))}</h1>
        <form class="archive-name" data-drive-name><div class="archive-field"><label for="archive-drive-name">${text('journal.window.archive.bring.name')}</label>
        <input id="archive-drive-name" type="text" maxlength="200" autocomplete="off"></div>
        <div class="archive-actions"><button type="submit" class="archive-button archive-button--main"${state.saving ? ' disabled' : ''}>${text('journal.window.archive.bundle.name.save')}</button>${button('unname', 'journal.window.archive.bundle.not.now')}</div>
        ${state.unnamed ? `<p class="archive-note" role="alert">${text('journal.window.archive.bundle.name.failed')}</p>` : ''}</form>`;
    }

    const left = (drive) => Boolean(drive.coming || drive.reading) || many(drive.unlisted) > 0 || many(drive.unknown_pieces) > 0 || global.SolArchiveJoin.lacks(host.now(), place);
    // Asked before it's said, because it counts at once.
    function asks({ drive }) {
      const name = nameOf(drive);
      return `${up(at(place), esc(name))}${lost().question({ name, unread: left(drive), holds: many(drive.holds), lacks: many(drive.lacks), there: drive.there, on: true })}
        ${state.unsent ? `<p class="archive-note" role="alert">${text(state.unsent)}</p>` : ''}
        ${state.saying ? `<p class="archive-note" role="status">${text('journal.window.archive.bundle.asked')}</p>` : acts(button('lost_yes', 'journal.window.archive.lost.ask.yes'), button('lost_no', 'journal.window.archive.bundle.not.now', true))}`;
    }

    function draw() {
      if (gone) return;
      const { drive } = state;
      const asking = Boolean(state.asking && drive && !state.missing && drive.state !== 'lost');
      if (asking) {
        canvas.put('head', asks(state));
        for (const name of ['key', 'coming', 'rest', 'last', 'bad', 'facts', 'lost', 'check', 'end']) canvas.put(name, '');
        host.drawn();
        return;
      }
      const typed = field() ? field().value : null;
      if (canvas.put('head', title()) && field()) field().value = typed ?? nameOf(drive);
      const here = drive && !state.missing ? drive : null;
      canvas.put('key', here ? global.SolArchiveOldKey.about(here, host.now(), state.asked === 'try_again') : '');
      canvas.put('coming', here ? coming(here, state.asked === 'try_again') : '');
      canvas.put('last', here ? last(here) : '');
      canvas.put('facts', here ? facts(here, keyOf(new Date().toISOString()), left(here))
        : state.missing ? '' : state.failed ? `<p class="archive-card" role="alert">${text('journal.window.archive.drive.failed')}</p>${again()}`
          : global.SurfaceState.loading({ text: plain('journal.window.archive.drive.loading'), busy: false }));
      const now = host.now();
      const back = Boolean(now && now.reason && now.reason.code === 'not_checked' && now.reason.place === place && drive && !drive.checked);
      canvas.put('lost', here && here.state === 'lost' ? lost().about(here, state.drives, now) : '');
      canvas.put('check', here ? `${check(here, Boolean(state.asked) && state.asked !== 'try_again', back)}${state.unsent ? `<p class="archive-note" role="alert">${text(state.unsent)}</p>` : ''}` : '');
      const wrong = here ? bad(here) : '';
      canvas.put('bad', here ? wrong + closed(here) : wrong);
      canvas.put('rest', here ? rest(here, state.asked === 'try_again') : '');
      canvas.put('end', here ? `${wrong ? '' : good(here)}${still(here)}${here.state === 'lost' ? '' : acts(button('lost', 'journal.window.archive.lost.ask.go'))}` : '');
      host.drawn();
    }

    const stands = (drive) => JSON.stringify(drive && [drive.check && drive.check.state, drive.last, drive.key, Boolean(drive.coming), drive.coming && drive.coming.code, Boolean(drive.reading), drive.reading && [drive.reading.code, drive.reading.waits], drive.unlisted]);
    async function pull() {
      const began = Date.now();
      readAt = began;
      try {
        const drive = await ctx.read(url, { fresh: true });
        // Whether it turned up is for the journal to say: it knows the drive.
        if (drive && drive.state === 'lost') state.drives = await ctx.read(`${API}drives`, { fresh: true }).catch(() => state.drives);
        if (gone) return;
        if (!drive || !drive.id) throw new Error('a drive answered without an id');
        // What was read before it got its new name doesn't know of it.
        if (began <= renamed) drive.name = state.drive.name;
        const moved = stands(drive) !== stands(state.drive);
        if (moved && state.drive) host.refresh();
        if (moved) Object.assign(state, { asked: '', unsent: '' });
        else if (Date.now() - state.askedAt >= ASKED_MS) state.asked = '';
        Object.assign(state, { drive, missing: false, failed: false });
      } catch (error) {
        if (gone) return;
        if (error && error.status === 404) state.missing = true;
        else if (!state.drive) state.failed = true;
      }
      draw();
    }
    function read() {
      if (!reading && !gone) reading = pull().finally(() => { reading = null; });
      return reading;
    }

    async function ask(act) {
      Object.assign(state, { asked: act, askedAt: Date.now(), unsent: '' });
      draw();
      try {
        await ctx.write(`${url}/${act}`, sends());
        host.refresh();
      } catch (error) {
        if (gone) return;
        Object.assign(state, { asked: '', unsent: [400, 403, 404, 409].includes(error && error.status) ? 'journal.window.archive.bundle.refused.now' : 'journal.window.archive.bundle.unsent' });
      }
      draw();
      await reading;
      await read();
    }

    async function sayLost() {
      if (state.saying) return;
      Object.assign(state, { saying: true, unsent: '' });
      draw();
      try {
        await lost().say(ctx, place);
        if (gone) return;
        host.refresh();
        host.go(lost().at(), { replace: true });
      } catch (error) {
        if (gone) return;
        Object.assign(state, { saying: false, unsent: [400, 403, 404, 409].includes(error && error.status) ? 'journal.window.archive.bundle.refused.now' : 'journal.window.archive.bundle.unsent' });
        draw();
        read();
      }
    }

    async function rename() {
      const name = field() ? field().value.trim() : '';
      if (state.saving) return;
      if (!name || name === nameOf(state.drive)) { state.naming = false; draw(); return; }
      Object.assign(state, { saving: true, unnamed: false });
      draw();
      try {
        await ctx.write(`${url}/name`, sends({ name }));
        if (gone) return;
        renamed = Date.now();
        Object.assign(state, { saving: false, naming: false, drive: { ...state.drive, name } });
        host.refresh();
      } catch {
        if (gone) return;
        Object.assign(state, { saving: false, unnamed: true });
      }
      draw();
    }

    ctx.on(box, 'click', (event) => {
      const on = event.target.closest('[data-drive]');
      const act = on && on.getAttribute('data-drive');
      if (act === 'name') { Object.assign(state, { naming: true, unnamed: false }); draw(); field()?.focus({ preventScroll: true }); } else if (act === 'unname') { state.naming = false; draw(); } else if (act === 'again') { state.failed = false; draw(); read(); } else if (act === 'lost' || act === 'lost_no') { Object.assign(state, { asking: act === 'lost', unsent: '' }); draw(); box.querySelector('.page-title')?.focus({ preventScroll: true }); } else if (act === 'lost_yes') sayLost(); else if (act) ask(act);
    });
    ctx.on(box, 'submit', (event) => {
      if (!event.target.closest('[data-drive-name]')) return;
      event.preventDefault();
      rename();
    });

    draw();
    read();

    return {
      draw,
      ready: () => Boolean(state.drive || state.missing || state.failed),
      tick() {
        if (state.missing) return;
        const { drive } = state;
        const comes = drive && ((drive.coming && !drive.coming.code && !drive.coming.waits) || reads(drive));
        const runs = state.asked || comes || (drive && drive.there && drive.check && drive.check.state === 'running');
        const every = runs || !drive ? RUNS_MS : drive.there && !drive.quiet ? STILL_MS : AWAY_MS;
        if (Date.now() - readAt >= every) read();
      },
      title: () => (state.drive ? nameOf(state.drive) : ''),
      finished: () => false,
      go() { gone = true; },
    };
  }

  // The files of one bundle that this drive couldn't give back. They're folders
  // first, each with how many are in it, and then the files right there.
  function files(box, ctx, host, { bundle: unread, open, url, at: folderAt, back: home, title: called, what: about, none }) {
    box.innerHTML = '<div data-zone="head"></div><div data-zone="top"></div><ul class="archive-rows archive-rows--files" data-zone="rows"></ul><div data-zone="end"></div>';
    const canvas = look.canvas(box);
    const kept = host.kept();
    const nameIn = (path) => String(path).split('/').at(-1);
    let gone = false;
    const own = kept.feed || (kept.feed = look.feed(ctx, {
      url: (after, limit) => url(new URLSearchParams({ ...(open ? { in: open } : {}), ...(after ? { after: String(after) } : {}), limit: String(limit) })),
      rows: (answer) => [...list(answer && answer.folders), ...list(answer && answer.files)],
      key: (one) => (typeof one === 'string' ? one : `${one.in}/`),
      page: PAGE,
    }));
    own.changed = draw;

    async function name() {
      if (host.names.has(unread)) return;
      try {
        const bundle = await ctx.read(`${API}bundles/${encodeURIComponent(unread)}`);
        host.names.set(unread, (bundle && bundle.name) || '');
      } catch { return; }
      draw();
    }

    const row = (one) => (typeof one === 'string' ? `${icon('file')}<div class="archive-row-name"><b>${esc(nameIn(one))}</b></div>`
      : `${icon('folder')}<div class="archive-row-name"><a class="archive-row-link" href="${esc(folderAt(one.in))}" data-archive-look><b>${esc(nameIn(one.in))}</b></a></div><span class="archive-row-count">${text('journal.window.archive.inside.files', counted(many(one.files)))}</span>`);

    const title = () => (open ? esc(nameIn(open)) : text(called));
    function draw() {
      if (gone) return;
      const above = open.includes('/') ? open.slice(0, open.lastIndexOf('/')) : '';
      const back = !open ? up(...home) : up(folderAt(above), above ? esc(nameIn(above)) : text(called));
      canvas.put('head', `${back}${own.missing ? head(text('journal.window.archive.bundle.gone.title'), text('journal.window.archive.inside.gone')) : head(`<span class="archive-path">${title()}</span>`)}`);
      const what = about(host.names.get(unread));
      canvas.put('top', own.missing ? '' : own.answer ? (own.rows.length ? `<p class="archive-card archive-card--note">${what}</p>` : '')
        : own.error || own.wait ? `<p class="archive-card" role="alert">${text('journal.window.archive.bundle.left.failed')}</p>${again()}`
          : global.SurfaceState.loading({ text: plain('journal.window.archive.bundle.left.loading'), busy: false }));
      canvas.rows('rows', own.missing ? [] : own.rows.map((one) => ({ key: typeof one === 'string' ? one : `${one.in}/`, html: row(one) })));
      canvas.put('end', own.answer && !own.missing ? `${look.moreButton(own, 'rows')}${own.rows.length ? '' : `<p class="archive-note">${text(none)}</p>`}` : '');
      host.drawn();
    }

    ctx.on(box, 'click', (event) => {
      if (event.target.closest('[data-archive-more]')) own.grow();
      else if (event.target.closest('[data-drive="again"]')) own.again();
    });

    draw();
    name();

    return {
      draw,
      ready: () => Boolean(own.answer || own.missing || own.error || own.wait),
      tick() { own.tick(); },
      title: () => (open ? nameIn(open) : plain(called)),
      finished: () => false,
      go() { gone = true; own.changed = () => {}; },
    };
  }

  function mountFiles(box, ctx, host, { place, unread, open }) {
    const drive = global.SolArchiveStars.parts(host.now()).find((one) => one.place === place);
    return files(box, ctx, host, {
      bundle: unread, open,
      url: (given) => { given.set('place', place); return `${API}bundles/${encodeURIComponent(unread)}/unreadable?${given}`; },
      at: (folder) => unreadAt(place, unread, folder),
      back: [at(place), esc((drive && drive.name) || plain('journal.window.archive.drive.title'))],
      title: 'journal.window.archive.drive.files.title',
      what: (name) => (name ? text('journal.window.archive.drive.files.what', [['bundle', name]]) : text('journal.window.archive.drive.files.what.unnamed')),
      none: 'journal.window.archive.drive.files.none',
    });
  }

  function mount(box, ctx, host) {
    const page = pageOf(global.location.search) || { place: '' };
    return page.unread ? mountFiles(box, ctx, host, page) : mountDrive(box, ctx, host, page);
  }

  global.SolArchiveDrive = { mount, pageOf, at, unreadAt, files };
})(typeof window !== 'undefined' ? window : globalThis);
