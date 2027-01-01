// SPDX-License-Identifier: AGPL-3.0-only
// Copyright (c) 2026 sol pbc

// Inside a bundle: its folders, one kind of file, one file, and what it shares
// with other bundles. It comes from the journal's own list, so no drive is
// needed, and nothing here changes anything.
(function (global) {
  'use strict';

  const look = global.SolArchiveLook;
  const { API, esc, text, plain, icon, counted, list, many, shares } = look;

  const PAGE = 200;
  const PAIRS = 50;
  const ALSO = 20; // other places of one file that are listed
  const OPEN = /^\d{1,15}-\d{1,15}$/;

  const TITLES = {
    photo: 'journal.window.archive.inside.photo',
    video: 'journal.window.archive.inside.video',
    audio: 'journal.window.archive.inside.audio',
    document: 'journal.window.archive.inside.document',
    mail: 'journal.window.archive.inside.mail',
    bundle: 'journal.window.archive.inside.bundle',
    other: 'journal.window.archive.inside.other',
  };

  // Which of these pages an address is, or null.
  function pageOf(search) {
    const given = new URLSearchParams(search);
    if (given.get('page') === 'twice' && !given.has('bundle')) return { what: 'pairs' };
    const bundle = given.get('bundle') || '';
    if (!/^[\w-]{1,64}$/.test(bundle)) return null;
    if (/^\d{1,15}$/.test(given.get('file') || '')) return { what: 'file', bundle, file: given.get('file') };
    if (Object.hasOwn(TITLES, given.get('kind') || '')) return { what: 'kind', bundle, kind: given.get('kind') };
    if (given.has('twice')) return { what: 'twice', bundle };
    if (given.has('in')) return { what: 'folder', bundle, open: OPEN.test(given.get('in')) ? given.get('in') : '' };
    return null;
  }

  // ── why a file has no preview and no words here ──
  const WHY = {
    locked: 'journal.window.archive.file.locked',
    damaged: 'journal.window.archive.file.damaged',
    unknown_format: 'journal.window.archive.file.format',
    too_deep: 'journal.window.archive.file.deep',
    expands_too_far: 'journal.window.archive.file.expands',
    already_opened: 'journal.window.archive.file.opened',
    no_room: 'journal.window.archive.file.room',
    changed: 'journal.window.archive.file.changed',
    could_not_read: 'journal.window.archive.file.unread',
    held_back: 'journal.window.archive.file.held',
    empty: 'journal.window.archive.file.empty',
    too_big: 'journal.window.archive.file.big',
    took_too_long: 'journal.window.archive.file.unread',
    ended_us: 'journal.window.archive.file.unread',
    not_tried: 'journal.window.archive.file.unread',
  };
  // A file the journal has no reader for is a good file. So is one nobody has
  // told anything about.
  function why(one) {
    if (one.what === 'folder') return look.shut(one);
    if (['link', 'hard_link'].includes(one.what)) return 'journal.window.archive.file.link';
    if (one.what === 'special') return 'journal.window.archive.file.special';
    const codes = [one.problem, one.no_text, one.no_preview].filter(Boolean);
    const known = codes.find((code) => Object.hasOwn(WHY, code));
    return known ? WHY[known] : 'journal.window.archive.file.none';
  }

  // ── rows ──
  const nameOf = (one) => one.name || plain('journal.window.archive.look.unnamed');
  function row(bundle, one) {
    // A folder that couldn't be opened has a way in too, to a list with nothing in it.
    const shut = one.what === 'folder' && (!one.open || one.problem || one.not_saved);
    const inside = Boolean(one.open) && !one.not_saved && !shut;
    const to = inside ? look.folderAt(bundle, one.open) : one.what === 'folder' ? '' : look.fileAt(bundle, one.id);
    const name = `<b>${esc(nameOf(one))}</b>`;
    const note = one.not_saved ? `<span class="archive-chip archive-chip--needs">${text('journal.window.archive.look.absent')}</span>`
      : shut ? `<span class="archive-row-facts">${text(why(one))}</span>`
        : one.problem === 'locked' ? `<span class="archive-chip">${text('journal.window.archive.inside.locked')}</span>` : '';
    const facts = one.what === 'folder' ? (shut || !Number.isFinite(one.files) ? '' : text('journal.window.archive.inside.files', counted(one.files)))
      : one.modified ? esc(look.day(one.modified)) : '';
    const sign = one.what === 'folder' ? icon('folder') : look.picture(bundle, one.id, one.kind, one.preview && !one.not_saved);
    return `${sign}<div class="archive-row-name">${to ? `<a class="archive-row-link" href="${esc(to)}" data-archive-look>${name}</a>` : name}${note}</div>
      ${one.what === 'folder' ? `<span class="archive-row-count">${facts}</span>`
        : `<span class="archive-row-date">${facts}</span><span class="archive-row-size">${Number.isFinite(one.size) ? look.size(one.size) : ''}</span>`}`;
  }
  const keyOf = (one) => `${one.open || ''}/${one.id ?? one.name}`;

  // A photo on the wall has its name for who can't see it.
  const photo = (bundle, one) => `<a href="${esc(look.fileAt(bundle, one.id))}" data-archive-look aria-label="${esc(look.nameIn(one.path) || nameOf(one))}">${look.picture(bundle, one.id, one.kind, one.preview && !one.not_saved)}</a>`;

  const found = (bundle, one) => row(bundle, { ...one, name: look.nameIn(one.path) })
    + `<span class="archive-row-where">${look.where(look.steps(one.path).slice(0, -1))}</span>`;

  // ── the page's parts ──
  const upTo = (url, label) => `<a class="sol-parent" href="${esc(url)}" data-archive-look data-archive-up>${esc(label)}</a>`;
  const bundleUrl = (id) => `/app/archive/?${new URLSearchParams({ bundle: id })}`;
  const bundleLink = (id, name) => look.linkTo(bundleUrl(id), esc(name || look.nameless()));

  function crumbs(bundle, name, steps) {
    const all = [[look.folderAt(bundle), name], ...steps.map((one) => [look.folderAt(bundle, one.open), nameOf(one)])];
    return `<nav class="archive-crumbs" aria-label="${text('journal.window.archive.inside.where')}">${all.map(([url, label], n) => (n === all.length - 1
      ? `<b aria-current="page" class="archive-path">${esc(label)}</b>` : look.linkTo(url, esc(label)))).join(look.STEP)}</nav>`;
  }

  const again = () => `<div class="archive-actions"><button type="button" class="archive-button" data-inside="again">${text('journal.window.archive.setup.again')}</button></div>`;
  // Nothing to show yet, and why. Never said as if there were nothing.
  function standing(own) {
    if (own.wait) return `<p class="archive-card" role="status">${look.waits(own.wait)}</p>${own.wait.code === 'getting_ready' ? '' : again()}`;
    if (own.error) return `<p class="archive-card" role="alert">${text('journal.window.archive.inside.failed')}</p>${again()}`;
    return global.SurfaceState.loading({ text: plain('journal.window.archive.inside.loading'), busy: false });
  }
  const told = (own) => look.unsearched(own.answer).map((line) => `<p class="archive-note archive-note--told">${line}</p>`).join('');

  function fact(label, value) { return value ? `<div><dt>${text(label)}</dt><dd>${value}</dd></div>` : ''; }
  // A link, or something only a computer uses, has nothing in it to take out.
  const comesOut = (one) => !one.not_saved && !['folder', 'link', 'hard_link', 'special'].includes(one.what);
  function file(bundle, one, name, blind, outs = '') {
    const pictured = one.preview && !one.not_saved;
    const seen = pictured && !blind;
    const words = typeof one.text === 'string' && one.text.trim() ? one.text : '';
    const path = list(one.path);
    const steps = look.steps(path).slice(0, -1);
    const also = list(one.also_in);
    const shown = also.slice(0, ALSO);
    const date = one.taken || one.modified;
    const opens = one.open && !one.not_saved;
    const open = opens || comesOut(one) ? `<div class="archive-actions">${opens ? `<a class="archive-button" href="${esc(look.folderAt(bundle, one.open))}" data-archive-look>${text('journal.window.archive.file.open')}</a>` : ''}${comesOut(one) ? `<a class="archive-button" href="${esc(global.SolArchiveOut.askAt({ bundle, file: one.id }))}" data-archive-look>${text('journal.window.archive.out.go')}</a>` : ''}</div>` : '';
    return `${outs}${one.not_saved ? `<div class="archive-card archive-card--needs"><h2>${icon('triangle-alert')}<span>${text('journal.window.archive.look.absent')}</span></h2><p>${text('journal.window.archive.file.absent')}</p></div>` : ''}
      ${seen ? `<div class="archive-shot"><img src="${API}bundles/${encodeURIComponent(bundle)}/files/${Number(one.id)}/preview" alt="" data-inside-shot></div>
        <p class="archive-note">${text('journal.window.archive.file.preview')}</p>` : ''}
      ${words ? `<div class="archive-card archive-words"><h2>${text('journal.window.archive.file.words')}</h2><p dir="auto">${esc(words)}</p>${one.text_more ? `<p class="archive-note">${text('journal.window.archive.file.words.more')}</p>` : ''}</div>` : ''}
      ${pictured || words || one.not_saved || opens ? '' : `<p class="archive-card">${text(why(one))}</p>`}
      ${(pictured || words) && one.no_text === 'held_back' ? `<p class="archive-card">${text(WHY.held_back)}</p>` : ''}${open}
      <dl class="archive-facts archive-file-facts">
        ${fact(one.taken ? 'journal.window.archive.file.taken' : 'journal.window.archive.file.dated', date ? esc(look.day(date)) : '')}
        ${fact('journal.window.archive.file.size', Number.isFinite(one.size) ? look.size(one.size) : '')}
        ${fact('journal.window.archive.file.pixels', list(one.pixels).length === 2 ? `${look.number(one.pixels[0])} × ${look.number(one.pixels[1])}` : '')}
        ${fact('journal.window.archive.file.was', `${bundleLink(bundle, name)}${steps.length ? `${look.STEP}${look.where(steps)}` : ''}`)}
        ${shown.length ? fact('journal.window.archive.file.also', `<ul>${shown.map((other) => `<li>${look.linkTo(look.fileAt(other.bundle, other.id), esc(look.steps(other.path).join(' › ')))}${other.bundle === bundle ? '' : `<span>${esc((one.names && one.names[other.bundle]) || look.nameless())}</span>`}</li>`).join('')}</ul>${also.length > shown.length ? text('journal.window.archive.file.also.more', counted(also.length - shown.length)) : ''}`) : ''}
      </dl>${look.unsearched(one).map((line) => `<p class="archive-note archive-note--told">${line}</p>`).join('')}`;
  }

  const pair = (one, names) => `<div class="archive-row-name"><span>${look.around(esc(global.JournalI18n.list(look.STANDS)), [one.first, one.later].map((id) => bundleLink(id, names && names[id])))}</span></div>
      <span class="archive-row-facts">${look.linkTo(look.at(one.later, { twice: '1' }), shares(one))}</span>`;
  const copy = (bundle, one, names) => `${icon('file')}<div class="archive-row-name"><a class="archive-row-link" href="${esc(look.fileAt(bundle, one.id))}" data-archive-look><b>${esc(look.nameIn(one.path))}</b></a>
      <span class="archive-row-where">${look.around(text('journal.window.archive.twice.first', [['place', look.STANDS[0]]]), [look.where([(names && names[one.first.bundle]) || look.nameless(), ...look.steps(one.first.path)])])}</span></div>
      <span class="archive-row-size">${look.size(many(one.bytes))}</span>`;

  // ── what each page asks for, and what it's called ──
  const query = (url, given) => (after, limit) => `${API}${url}?${new URLSearchParams({ ...given, ...(after ? { after: String(after) } : {}), limit: String(limit) })}`;
  const KINDS = {
    folder: {
      ask: (at) => ({ url: query(`bundles/${encodeURIComponent(at.bundle)}/files`, at.open ? { in: at.open } : {}), rows: (answer) => list(answer && answer.entries), key: keyOf, page: PAGE }),
      row: (at, one) => [keyOf(one), row(at.bundle, one)],
      none: 'journal.window.archive.inside.empty',
    },
    kind: {
      ask: (at) => ({ url: query('search', { bundle: at.bundle, kind: at.kind }), rows: (answer) => list(answer && answer.hits), page: PAGE }),
      row: (at, one) => [one.id, at.kind === 'photo' ? photo(at.bundle, one) : found(at.bundle, one)],
      none: 'journal.window.archive.inside.none',
    },
    twice: {
      ask: (at) => ({ url: query(`bundles/${encodeURIComponent(at.bundle)}/copies`, {}), rows: (answer) => list(answer && answer.copies), page: PAGE }),
      row: (at, one, answer) => [one.id, copy(at.bundle, one, answer.names)],
      none: 'journal.window.archive.twice.none.here',
    },
    pairs: {
      ask: () => ({ url: query('shared', {}), rows: (answer) => list(answer && answer.pairs), key: (one) => `${one.first} ${one.later}`, page: PAIRS }),
      row: (at, one, answer) => [`${one.first} ${one.later}`, pair(one, answer.names)],
      none: 'journal.window.archive.twice.none',
    },
  };

  const SKELETON = '<div data-zone="head"></div><div data-zone="top"></div><ul data-zone="rows"></ul><div data-zone="end"></div>';

  function mount(box, ctx, host) {
    box.innerHTML = SKELETON;
    const canvas = look.canvas(box);
    const at = pageOf(global.location.search) || { what: 'pairs' };
    const kept = host.kept();
    let gone = false;
    let shown = '';
    let blind = false; // its picture didn't come
    let namedAt = 0;
    const own = kept.feed || (kept.feed = at.what === 'file'
      ? look.feed(ctx, { url: () => `${API}bundles/${encodeURIComponent(at.bundle)}/files/${at.file}`, rows: (answer) => [answer], key: () => 'file', page: 1 })
      : look.feed(ctx, KINDS[at.what].ask(at)));
    own.changed = draw;

    // A folder's answer doesn't name its bundle. Without a name the page stands,
    // and it's asked again: not knowing it isn't the same as it having none.
    async function name() {
      if (!at.bundle || host.names.has(at.bundle) || (namedAt && Date.now() - namedAt < look.LATER_MS)) return;
      namedAt = Date.now();
      try {
        const bundle = await ctx.read(`${API}bundles/${encodeURIComponent(at.bundle)}`);
        host.names.set(at.bundle, (bundle && bundle.name) || '');
      } catch { return; }
      draw();
    }
    const bundle = () => host.names.get(at.bundle) || (host.names.has(at.bundle) ? look.nameless() : plain('journal.window.archive.bundle.title'));

    // The way up, and what the page is called.
    function called() {
      const answer = own.answer || {};
      const steps = list(answer.in);
      if (at.what === 'pairs') return { up: ['/app/archive/', plain('journal.window.view.archive.label')], title: plain('journal.window.archive.list.twice'), steps };
      const home = [bundleUrl(at.bundle), bundle()];
      if (at.what === 'kind') return { up: home, title: plain(TITLES[at.kind]), steps };
      if (at.what === 'twice') return { up: home, title: plain('journal.window.archive.twice.title'), steps };
      if (at.what === 'file') {
        const last = steps.at(-1);
        return { up: last ? [look.folderAt(at.bundle, last.open), nameOf(last)] : own.answer ? [look.folderAt(at.bundle), plain('journal.window.archive.inside.folders')] : home, title: own.answer ? nameOf(answer) : plain('journal.window.archive.file.title'), steps };
      }
      const before = steps.at(-2);
      return {
        up: !at.open ? home : before ? [look.folderAt(at.bundle, before.open), nameOf(before)] : [look.folderAt(at.bundle), plain('journal.window.archive.inside.folders')],
        title: steps.length ? nameOf(steps.at(-1)) : plain('journal.window.archive.inside.folders'), steps,
      };
    }

    // In a zip, the nearest one says what it came in as.
    function zip(steps) {
      const one = steps.findLast((step) => step.what === 'file');
      return one && host.names.has(at.bundle) ? `<p class="archive-note">${icon('folder-archive')} ${text('journal.window.archive.inside.zip', [['file', nameOf(one)], ['bundle', bundle()]])}</p>` : '';
    }

    function top(steps) {
      const { answer } = own;
      if (at.what === 'folder') return `${steps.length ? crumbs(at.bundle, bundle(), steps) : ''}${zip(steps)}${steps.length ? '' : `<p class="archive-note">${text('journal.window.archive.inside.list')}</p>`}`;
      if (at.what === 'kind') {
        const count = list(answer.bundles).reduce((all, one) => all + many(one.files), 0);
        return count ? `<p class="archive-note">${look.group({ kind: at.kind, files: count })}</p>` : '';
      }
      if (!own.rows.length) return '';
      return `${at.what === 'twice' && many(answer.files) ? `<p class="archive-note">${shares(answer)}</p>` : ''}<p class="archive-note">${text('journal.window.archive.twice.keeps')}</p>`;
    }

    function draw() {
      if (gone) return;
      const { up, title, steps } = called();
      shown = title;
      const missing = own.missing;
      canvas.put('head', `${upTo(...up)}${look.head(missing ? text('journal.window.archive.inside.gone.title') : `<span class="archive-path">${esc(title)}</span>`, missing ? text('journal.window.archive.inside.gone') : '')}`);
      const { answer } = own;
      // A card about what's missing is drawn once: the owner may be on its button.
      if (!answer) canvas.put('top', missing ? '' : standing(own));
      else if (at.what === 'file') canvas.put('top', file(at.bundle, answer, bundle(), blind, outs.html()));
      else {
        const { row: one, none } = KINDS[at.what];
        canvas.put('top', top(steps));
        const wall = at.what === 'kind' && at.kind === 'photo';
        canvas.zone('rows').className = wall ? 'archive-wall' : at.what === 'pairs' ? 'archive-rows archive-rows--pairs' : 'archive-rows archive-rows--files';
        canvas.rows('rows', own.rows.map((each) => { const [key, html] = one(at, each, answer); return { key, html }; }));
        // "None" is only said of a whole answer.
        const whole = !list(answer.not_searched).length;
        const last = at.what === 'folder' ? steps.at(-1) : null;
        const empty = last && last.problem ? look.shut(last) : none;
        canvas.put('end', `${look.moreButton(own, 'rows')}${!own.rows.length && whole ? `<p class="archive-note">${text(empty)}</p>` : ''}${told(own)}`);
      }
      ctx.title(shown);
      host.drawn();
    }

    async function more() {
      const open = own.rows.length;
      await own.grow();
      if (!gone && own.more === '') canvas.zone('rows').children[open]?.querySelector('a')?.focus({ preventScroll: true });
    }

    ctx.on(box, 'click', (event) => {
      if (event.target.closest('[data-archive-more]')) more();
      else if (event.target.closest('[data-inside="again"]')) own.again();
    });
    // A preview that doesn't come leaves the name, or its place on the wall.
    ctx.on(box, 'error', (event) => {
      if (event.target.hasAttribute?.('data-inside-shot')) { blind = true; draw(); }
      else if (event.target.hasAttribute?.('data-archive-picture')) event.target.closest('.archive-thumb').innerHTML = icon('image');
    }, { capture: true });

    const outs = at.what === 'file' ? global.SolArchiveOut.watch(ctx, { of: (one) => one.what === 'file' && one.bundle === at.bundle && String(one.file) === String(at.file), changed: () => draw() }) : { html: () => '', tick() {}, go() {} };
    draw();
    name();

    return {
      draw,
      ready: () => Boolean(own.answer || own.missing || own.error || own.wait),
      tick() { own.tick(); outs.tick(); name(); },
      title: () => shown,
      finished: () => false,
      go() { gone = true; outs.go(); own.changed = () => {}; },
    };
  }

  global.SolArchiveInside = { mount, pageOf, row, file, why };
})(typeof window !== 'undefined' ? window : globalThis);
