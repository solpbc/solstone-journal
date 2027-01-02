// SPDX-License-Identifier: AGPL-3.0-only
// Copyright (c) 2026 sol pbc

// Something that's being taken out: how far it is, what it waits for, and how it
// ended. What didn't come out is always said, and "all" only when that's so.
(function (global) {
  'use strict';

  const look = global.SolArchiveLook;
  const { API, esc, text, plain, icon, size, counted, list, many, codeOf, head } = look;
  const stars = () => global.SolArchiveStars;

  const RUNS_MS = 2000;
  const WAITS_MS = 10000;
  const STILL_MS = 30000;
  const ASKED_MS = 60000;
  const PAGE = 100;
  const ID = /^[\w-]{1,64}$/;
  const KEPT = '/app/archive/?page=kept';
  const sends = (value = {}) => ({ method: 'POST', headers: { 'Content-Type': 'application/json' }, body: JSON.stringify(value), bounds: global.READ_BOUNDS.read, noAuthRedirect: true });

  // ── addresses ──
  const at = (id) => `/app/archive/?${new URLSearchParams({ out: id })}`;
  const askAt = (what) => `/app/archive/?${new URLSearchParams({ page: 'out', ...what })}`;

  // One that's under way, what somebody wants to take out, or null.
  function pageOf(search) {
    const given = new URLSearchParams(search);
    const id = given.get('out') || '';
    if (ID.test(id)) return { id };
    if (given.get('page') !== 'out') return null;
    const [bundle, file, place] = ['bundle', 'file', 'lost'].map((name) => given.get(name) || '');
    if (ID.test(bundle)) return /^\d{1,15}$/.test(file) ? { what: 'file', bundle, file: Number(file) } : { what: 'bundle', bundle };
    if (ID.test(place)) return { what: 'lost', place };
    return given.has('all') ? { what: 'everything' } : null;
  }

  // The page that asks for the same once more.
  const sameAt = (it) => askAt(it.what === 'file' ? { bundle: it.bundle, file: it.file } : it.what === 'bundle' ? { bundle: it.bundle } : it.what === 'lost' ? { lost: it.place } : { all: '1' });

  // Where somebody asked for it, which is where they go back to.
  function homeOf(it, name) {
    if (it.what === 'file') return { url: look.fileAt(it.bundle, String(it.file)), label: name || plain('journal.window.archive.file.title') };
    if (it.what === 'bundle') return { url: look.at(it.bundle), label: name || plain('journal.window.archive.bundle.title') };
    if (it.what === 'lost') return { url: global.SolArchiveDrive.at(it.place), label: name || plain('journal.window.archive.drive.title') };
    return { url: KEPT, label: plain('journal.window.archive.kept.title') };
  }

  const OVER = ['done', 'stopped', 'refused'];
  const isOver = (out) => OVER.includes(out.state);
  const came = (out) => many(out.done && out.done.files);
  const lacks = (out) => ['files', 'folders', 'links'].reduce((sum, what) => sum + many(out.missing && out.missing[what]), 0);
  const folderOf = (out) => (out.to && out.to.folder) || plain('journal.window.archive.look.unnamed');
  // What came out is on the disk that's gone, so only that one helps. Of a
  // single file there's nothing to keep.
  const keeps = (out) => Boolean(out.state === 'waits' && out.what !== 'file' && came(out) && out.waits
    && out.waits.why !== 'plug_in_target' && list(out.waits.can).includes('finish'));

  const BEHIND = {
    on_its_way: 'journal.window.archive.out.behind.way',
    only_on_lost: 'journal.window.archive.out.behind.lost',
    damaged: 'journal.window.archive.out.behind.damaged',
    in_trash: 'journal.window.archive.out.behind.trash',
  };
  function behind(one) {
    const named = [['name', one.name || look.nameless()]];
    if (one.why === 'only_on_lost') named.push(['place', one.place || plain('journal.window.archive.setup.nameless')]);
    return text(BEHIND[one.why] || 'journal.window.archive.out.behind.other', named);
  }
  // Ones that the journal has no list of have no name either, so each drive gets one line.
  function behinds(rows) {
    const drives = new Map();
    for (const one of rows) if (one.why === 'no_list') drives.set(one.place, (drives.get(one.place) || 0) + 1);
    return [...[...drives].map(([place, count]) => text('journal.window.archive.out.behind.unlisted', counted(count, [['place', place || plain('journal.window.archive.setup.nameless')]]))),
      ...rows.filter((one) => one.why !== 'no_list').map(behind)];
  }

  const WHY = {
    damaged: 'journal.window.archive.out.why.damaged',
    not_saved: 'journal.window.archive.out.why.never',
    never_opened: 'journal.window.archive.out.why.closed',
    place_gone: 'journal.window.archive.out.why.place',
    ended_early: 'journal.window.archive.out.why.early',
    in_trash: 'journal.window.archive.out.why.trash',
    too_large_there: 'journal.window.archive.out.why.large',
    cannot_write_there: 'journal.window.archive.out.why.write',
    no_links_there: 'journal.window.archive.out.why.links',
  };
  const EARLY = ['place_gone', 'ended_early'];

  const button = (act, label, main = false) => `<button type="button" class="archive-button${main ? ' archive-button--main' : ''}" data-out="${act}">${text(label)}</button>`;
  const line = (id, args) => `<p>${text(id, args)}</p>`;
  const acts = (...buttons) => (buttons.filter(Boolean).length ? `<div class="archive-actions">${buttons.filter(Boolean).join('')}</div>` : '');
  const card = (title, ...lines) => `<div class="archive-card">${title ? `<h2>${title}</h2>` : ''}${lines.filter(Boolean).join('')}</div>`;
  const needs = (title, ...lines) => `<div class="archive-card archive-card--needs" role="status"><h2>${icon('triangle-alert')}<span>${title}</span></h2>${lines.filter(Boolean).join('')}</div>`;
  const up = (url, label) => `<a class="sol-parent" href="${esc(url)}" data-archive-look data-archive-up>${esc(label)}</a>`;

  // What goes where, as a heading.
  const fromTo = (out, source) => (out.what === 'lost'
    ? text('journal.window.archive.out.from.lost', [['place', source.name], ['folder', folderOf(out)]])
    : text('journal.window.archive.out.from', [['name', out.name || look.nameless()], ['folder', folderOf(out)]]));
  // Only whole files are counted, and a big one has none for a while.
  function far(out) {
    const sizes = [['done', size(many(out.done && out.done.bytes))], ['size', size(many(out.of && out.of.bytes))]];
    return came(out) ? text('journal.window.archive.out.far', counted(came(out), sizes)) : text('journal.window.archive.out.far.none', sizes);
  }
  const some = (out) => text('journal.window.archive.out.some', counted(many(out.of && out.of.files), [['done', look.number(came(out))]]));

  function bar(out) {
    const all = many(out.of && out.of.bytes);
    const share = all ? Math.min(1, many(out.done && out.done.bytes) / all) : 0;
    return `<span class="archive-bar" aria-hidden="true"><span class="archive-bar-place"><i class="archive-bar-fresh" style="width:${(share * 100).toFixed(2)}%"></i></span></span>`;
  }

  // ── how it stands ──
  function stage(state) {
    const { out } = state;
    if (state.missing) return 'gone';
    if (!out) return state.failed ? 'failed' : 'loading';
    if (isOver(out)) return out.state;
    if (out.state === 'stopping' || state.asked === 'stop') return 'stopping';
    if (state.asking === 'stop') return 'stop';
    if (state.asking === 'keep' && keeps(out)) return 'keep';
    return out.state === 'waits' && out.waits ? 'waits' : 'runs';
  }

  const DOING = { everything: 'journal.window.archive.out.doing.all', lost: 'journal.window.archive.out.doing.lost' };
  const doing = (out) => plain(DOING[out.what] || 'journal.window.archive.out.doing');

  function stay(state) {
    const { source, target } = state;
    if (source.internal) return text('journal.window.archive.out.close');
    return target ? text('journal.window.archive.out.leave.both') : text('journal.window.archive.out.leave', [['place', source.name]]);
  }

  function runs(state) {
    const { out, source, target } = state;
    const isWaiting = out.state === 'queued' && !came(out);
    // Nobody knows which drive it is when there are two.
    const quiet = !out.quiet ? '' : needs(text('journal.window.archive.out.quiet.title'),
      came(out) ? `<p>${some(out)}</p>` : '',
      line(target ? 'journal.window.archive.out.quiet.both' : 'journal.window.archive.out.quiet'),
      came(out) && out.what !== 'file' && !target && !source.internal && !source.unsure ? line('journal.window.archive.out.quiet.keep', [['place', source.name]]) : '');
    return `${quiet}${card(fromTo(out, source), isWaiting ? '' : bar(out),
      isWaiting ? line('journal.window.archive.drive.check.turn') : `<p>${far(out)}</p>`,
      out.part && out.what !== 'file' ? line('journal.window.archive.out.part', [['name', out.part]]) : '',
      out.quiet || source.unsure ? '' : `<p>${stay(state)}</p>`)}`;
  }

  // Drives that are there, and that this journal can't read.
  const SHUT = {
    newer_key: ['journal.window.archive.bundle.wait.newer.title', 'journal.window.archive.old.newer'],
    taken_over: ['journal.window.archive.why.taken'],
  };
  function waits(state) {
    const { out, source } = state;
    const it = out.waits;
    const code = it.code || '';
    const again = (label, main = true) => button('try_again', label, main);
    const keep = keeps(out) ? button('keep', 'journal.window.archive.out.keep.go') : '';
    const do_ = (...buttons) => (state.asked ? `<p role="status">${text('journal.window.archive.bundle.asked')}</p>` : acts(...buttons));
    const so = came(out) ? `<p>${some(out)}</p>` : '';
    const back = (name, rest) => needs(text('journal.window.archive.out.plug.title', [['place', name]]),
      came(out) ? so : line('journal.window.archive.out.plug.none'), came(out) ? line(rest) : '',
      keep ? line('journal.window.archive.out.plug.keep') : '', do_(again('journal.window.archive.out.plug.again'), keep));
    if (it.why === 'plug_in_place') return back(source.name, 'journal.window.archive.out.plug');
    if (Object.hasOwn(SHUT, it.why)) return needs(...SHUT[it.why].map((id, n) => (n ? line : text)(id, [['place', source.name]])), so, keep ? do_(keep) : '');
    // The disk is there, and its own folder on it was moved or deleted. Before it
    // began that's the one the owner picked.
    if (it.why === 'plug_in_target' && it.there) {
      return needs(text(out.part ? 'journal.window.archive.out.folder.title' : 'journal.window.archive.out.folder.picked.title', [['folder', folderOf(out)]]), out.part ? line('journal.window.archive.out.folder', [['name', out.part]]) : line('journal.window.archive.out.folder.picked', [['folder', folderOf(out)]]), do_(again('journal.window.archive.setup.again')));
    }
    if (it.why === 'plug_in_target') return back(it.target || state.target, 'journal.window.archive.out.plug.there');
    if (it.why === 'make_room') {
      const own = it.on === 'journal';
      return needs(own ? text('journal.window.archive.out.room.own.title') : text('journal.window.archive.out.room.title', [['folder', folderOf(out)]]),
        // On another drive nobody sees that there's room now.
        line(own ? 'journal.window.archive.out.room' : 'journal.window.archive.out.room.there', [['size', size(many(it.free_up))]]), so, do_(again('journal.window.archive.setup.again'), keep));
    }
    if (code === 'place_locked') return needs(source.unsure ? text('journal.window.archive.out.other.title') : text('journal.window.archive.why.locked', [['place', source.name]]), line('journal.window.archive.out.locked.other'), so, do_(again('journal.window.archive.setup.again'), keep));
    if (code === 'cannot_write') return needs(text('journal.window.archive.out.write.title', [['folder', folderOf(out)]]), line('journal.window.archive.out.write'), so, do_(again('journal.window.archive.setup.again'), keep));
    return needs(text('journal.window.archive.out.other.title'), line('journal.window.archive.out.other'), code ? `<p class="archive-code">${esc(code)}</p>` : '', so, do_(again('journal.window.archive.setup.again'), keep));
  }

  // The drives that were called lost since this was asked for. The rest of it can
  // be on one of those. From a drive that was lost before, nothing is in it.
  const lostSince = (out, places) => list(places).filter((one) => one.state === 'lost' && !(Date.parse(one.since) < Date.parse(out.since)));

  // The source is a drive that doesn't count anymore, or may not come back, or
  // nobody knows which one it is.
  const mayBeLast = (out, source) => source.lost || source.unsure || (out.waits && out.waits.why === 'plug_in_place');

  function stop(state) {
    const { out, source } = state;
    const files = came(out);
    const isAway = out.waits && out.waits.why === 'plug_in_target';
    const gone = !files ? line('journal.window.archive.out.stop.none')
      : isAway ? (!out.waits.there ? line('journal.window.archive.out.stop.away', [['target', out.waits.target || state.target]]) : line('journal.window.archive.out.stop.lost'))
        : line('journal.window.archive.out.stop.what', counted(files, [['folder', folderOf(out)]]));
    const yes = button('stop_yes', files && !isAway ? 'journal.window.archive.out.stop.yes' : 'journal.window.archive.out.stop.yes.none');
    const no = (main) => button('no', out.state === 'waits' ? 'journal.window.archive.out.keep.no' : 'journal.window.archive.out.stop.no', main);
    if (files && !isAway && mayBeLast(out, source)) {
      const can = keeps(out);
      return needs(source.lost || source.unsure ? text('journal.window.archive.out.stop.last.title') : text('journal.window.archive.out.stop.last.away.title', [['place', source.name]]),
        gone, can || out.what === 'file' || source.unsure ? '' : line('journal.window.archive.out.stop.last', [['place', source.name]]),
        acts(can ? button('keep', 'journal.window.archive.out.keep.go', true) : no(true), yes, can ? no(false) : ''));
    }
    return `${card('', gone, source.unsure ? '' : line('journal.window.archive.out.stop.safe', [['place', source.name]]))}${acts(yes, no(true))}`;
  }

  function keep(state) {
    const { out, source } = state;
    const rest = Math.max(0, many(out.of && out.of.files) - came(out));
    const why = out.waits.why;
    const then = why === 'plug_in_place' ? line('journal.window.archive.out.keep.place', [['place', source.name]])
      : line(why === 'make_room' ? 'journal.window.archive.out.keep.room' : 'journal.window.archive.out.keep.later');
    return `${card('', line('journal.window.archive.out.keep.what', counted(came(out), [['folder', folderOf(out)]])),
      rest ? line('journal.window.archive.out.keep.rest', counted(rest)) : '', then)}
      ${acts(button('finish', 'journal.window.archive.out.keep.yes'), button('no', 'journal.window.archive.out.keep.no', true))}`;
  }

  // ── how it ended ──
  const isFile = (one) => !['folder', 'link'].includes(one.what);
  const row = (one) => `<li><b class="archive-path">${esc(one.path)}</b><span>${text((one.why === 'not_saved' && one.what === 'folder' ? WHY.never_opened : WHY[one.why]) || 'journal.window.archive.out.why.other')}</span>${one.bundle ? `<span class="archive-path">${esc(one.bundle)}</span>` : ''}</li>`;

  // They were unplugged from it, or had enough: then the text file names the
  // rest, and there can be thousands.
  const early = (state) => list(state.lost && state.lost.rows).find((one) => EARLY.includes(one.why));

  function absent(state) {
    const { out, source, lost } = state;
    const files = many(out.missing && out.missing.files);
    const title = files ? text('journal.window.archive.out.missed.title', counted(files)) : text('journal.window.archive.out.missed.title.other');
    const first = early(state);
    if (first && came(out)) return needs(title, first.why === 'place_gone' && !source.unsure ? line('journal.window.archive.out.missed.place', [['place', source.name]]) : line('journal.window.archive.out.missed.early'));
    const rows = list(lost && lost.rows);
    return needs(title, rows.length ? `<ul class="archive-left">${rows.map(row).join('')}</ul>${look.moreButton(lost, 'lost')}` : '',
      lost && lost.error ? `${line('journal.window.archive.bundle.left.failed')}${acts(button('missed', 'journal.window.archive.setup.again'))}` : '',
      came(out) && out.what !== 'file' ? line('journal.window.archive.out.missed.text') : '');
  }

  function renamed(state) {
    const count = many(state.out.renamed);
    if (!count) return '';
    const names = state.names;
    const rows = names && names.rows.map((one) => `<li><b class="archive-path">${esc(one.path)}</b><span>${text('journal.window.archive.out.renamed.now', [['name', one.now]])}</span>${one.bundle ? `<span class="archive-path">${esc(one.bundle)}</span>` : ''}</li>`).join('');
    return card(text('journal.window.archive.out.renamed.title'), line('journal.window.archive.out.renamed', counted(count)),
      acts(button('names', names ? 'journal.window.archive.bundle.left.hide' : 'journal.window.archive.bundle.left.show')),
      rows ? `<ul class="archive-left">${rows}</ul>${look.moreButton(names, 'names')}` : '', names && names.error ? line('journal.window.archive.bundle.left.failed') : '');
  }

  const remain = (out) => (list(out.not_in).length ? needs(text('journal.window.archive.out.behind.done', counted(list(out.not_in).length)),
    `<ul class="archive-facts-list">${behinds(list(out.not_in)).map((one) => `<li>${one}</li>`).join('')}</ul>`) : '');
  // What comes out of a locked zip isn't locked. Only the zip itself is.
  const lock = (bundle, file = '.zip') => (bundle && bundle.password && /\.zip$/i.test(file) ? line(bundle.password.saved ? 'journal.window.archive.out.locked.saved' : 'journal.window.archive.out.locked') : '');

  function done(state) {
    const { out, source } = state;
    const files = came(out);
    const isMany = ['everything', 'lost'].includes(out.what);
    // No folder was made, so none is named.
    if (!files) return `${lacks(out) ? absent(state) : ''}${remain(out)}${acts(button('ok', 'journal.window.archive.bundle.ok', true))}`;
    // What the journal hasn't read or can't open didn't come out either.
    // And how that drive stands has to be known first. Of a bundle whose list
    // wasn't whole on its drive, nobody knows if that's all.
    const sure = out.what === 'lost' ? source.known : out.what !== 'everything' || !source.unsure;
    const all = sure && !out.no_list && !lacks(out) && !list(out.not_in).length && !source.unread && !(out.what === 'everything' && state.partly);
    const heading = out.what === 'file' ? text('journal.window.archive.out.done.title', [['folder', folderOf(out)]])
      : isMany && all ? text('journal.window.archive.out.done.bundles', counted(many(out.bundles)))
        : text(all ? 'journal.window.archive.out.done.files' : 'journal.window.archive.out.done.some', counted(files));
    const where = out.what === 'file' ? (state.target ? line('journal.window.archive.out.done.file.drive', [['drive', state.target]]) : state.isHere ? line('journal.window.archive.out.done.file') : '')
      : line('journal.window.archive.out.done.where', [['name', out.name || look.nameless()], ['folder', folderOf(out)]]);
    const part = early(state);
    // All of it can be in the archive again, or none of it came out whole enough.
    const isBack = source.lost && out.what === 'lost' && !(Array.isArray(out.instead_of) && !out.instead_of.length);
    // In everything there can be some that the archive still has. What was only
    // on the lost drive is on a list of its own, each with its way back in.
    const isMixed = source.lost && out.what === 'everything';
    return `${lacks(out) ? absent(state) : ''}${remain(out)}
      ${card(heading, where, !sure ? '' : isBack || (source.lost && out.what !== 'lost') ? line(source.unread ? 'journal.window.archive.out.done.unread' : 'journal.window.archive.out.done.lost', [['place', source.name]]) : source.lost || source.unsure ? '' : line('journal.window.archive.out.keeps'), lock(state.bundle, out.what === 'file' ? out.name : undefined),
        acts(isBack ? button('bring', 'journal.window.archive.out.done.bring', true) : isMixed ? `<a class="archive-button archive-button--main" href="${esc(global.SolArchiveLost.at())}" data-archive-look>${text('journal.window.archive.lost.title', [['place', source.name]])}</a>` : '', button('ok', 'journal.window.archive.bundle.ok', !isBack && !isMixed),
          part && !source.lost ? `<a class="archive-button" href="${esc(sameAt(out))}" data-archive-look>${text('journal.window.archive.out.whole')}</a>` : ''))}
      ${renamed(state)}`;
  }

  const REFUSED = {
    damaged: 'journal.window.archive.out.refused.damaged',
    no_such_bundle: 'journal.window.archive.out.refused.gone',
    no_room: 'journal.window.archive.out.refused.room',
  };

  function ended(state) {
    const { out } = state;
    if (out.state === 'refused') {
      const known = REFUSED[out.code];
      return `${needs(text('journal.window.archive.out.refused.title'), line(known || 'journal.window.archive.bundle.last.other'), known || !out.code ? '' : `<p class="archive-code">${esc(out.code)}</p>`, line('journal.window.archive.out.refused'))}
        ${acts(`<a class="archive-button archive-button--main" href="${esc(sameAt(out))}" data-archive-look>${text('journal.window.archive.setup.again')}</a>`, button('ok', 'journal.window.archive.bundle.ok'))}`;
    }
    return `${card(text('journal.window.archive.out.stopped.title'), out.left
      ? line('journal.window.archive.out.stopped.left', [['folder', folderOf(out)], ['name', out.left]]) : line('journal.window.archive.out.stopped', [['folder', folderOf(out)]]))}
      ${acts(button('ok', 'journal.window.archive.bundle.ok', true))}`;
  }

  function titleOf(state) {
    const { out } = state;
    switch (stage(state)) {
      case 'gone': return plain('journal.window.archive.out.gone.title');
      case 'loading': case 'failed': return plain('journal.window.archive.out.doing');
      case 'stop': return plain(['everything', 'lost'].includes(out.what) ? 'journal.window.archive.out.stop.title.many' : 'journal.window.archive.out.stop.title');
      case 'keep': return plain('journal.window.archive.out.keep.title');
      case 'done': {
        const folder = [['folder', folderOf(out)]];
        if (!came(out)) return plain('journal.window.archive.out.done.title.none');
        if (out.what === 'file') return out.name || look.nameless();
        if (early(state)) return plain('journal.window.archive.out.done.title.part', folder);
        return plain(['everything', 'lost'].includes(out.what) ? 'journal.window.archive.out.done.title.many' : 'journal.window.archive.out.done.title', folder);
      }
      case 'refused': case 'stopped': return out.name || look.nameless();
      default: return doing(out);
    }
  }

  function body(state) {
    switch (stage(state)) {
      case 'gone': return `<p class="archive-lede">${text('journal.window.archive.out.gone')}</p>`;
      case 'loading': return global.SurfaceState.loading({ text: plain('journal.window.archive.out.loading'), busy: false });
      case 'failed': return `<p class="archive-card" role="alert">${text('journal.window.archive.out.failed')}</p>${acts(button('again', 'journal.window.archive.setup.again'))}`;
      case 'stop': return stop(state);
      case 'keep': return keep(state);
      // Only this, also with a drive that's quiet: to unplug it now keeps nothing.
      case 'stopping': return card(fromTo(state.out, state.source), `<p role="status">${text('journal.window.archive.out.stopping')}</p>`);
      case 'waits': return waits(state);
      // The list of what's missing says which sentence is true.
      case 'done': return lacks(state.out) && !(state.lost && (state.lost.answer || state.lost.error))
        ? global.SurfaceState.loading({ text: plain('journal.window.archive.out.loading'), busy: false }) : done(state);
      case 'refused': case 'stopped': return ended(state);
      default: return runs(state);
    }
  }

  function end(state) {
    const is = stage(state);
    const unsent = state.unsent ? `<p class="archive-note" role="alert">${text(state.unsent)}</p>` : '';
    if (!['runs', 'waits'].includes(is) || state.asked) return unsent;
    return `${unsent}${state.out.quiet ? `<p class="archive-note">${text('journal.window.archive.out.quiet.stop')}</p>` : acts(button('stop', 'journal.window.archive.out.stop'))}`;
  }

  // ── its page ──
  function mount(box, ctx, host) {
    const page = pageOf(global.location.search) || { id: '' };
    if (!page.id) return global.SolArchiveTake.mount(box, ctx, host, page);
    box.innerHTML = '<div data-zone="head"></div><div data-zone="body"></div><div data-zone="end"></div>';
    const canvas = look.canvas(box);
    const url = `${API}out/${encodeURIComponent(page.id)}`;
    const nameless = () => plain('journal.window.archive.setup.nameless');
    const state = { out: null, missing: false, failed: false, asking: '', asked: '', askedAt: 0, unsent: '', bundle: null, source: { name: nameless() }, target: '', lost: null, names: null, drives: null, sure: null };
    const places = new Map(); // what the journal says of a drive that isn't in the strip
    let gone = false;
    let reading = null;
    let readAt = 0;
    let learned = '';
    let asking = 0; // the newest time that was asked
    let known = ''; // the drives in use when that was last answered, or null

    const feed = (what) => Object.assign(look.feed(ctx, {
      url: (after, limit) => `${url}/${what}?${new URLSearchParams({ ...(after ? { after: String(after) } : {}), limit: String(limit) })}`,
      rows: (answer) => list(answer && answer[what]), key: (one) => JSON.stringify([one.bundle, one.path, one.what]), page: PAGE,
    }), { changed: draw });

    // The drive that it's read from, by the name the owner gave it.
    function sourceOf() {
      const { out, bundle } = state;
      const own = stars().parts(host.now());
      const copies = list(bundle && bundle.places).filter((one) => ['saved', 'lost'].includes(one.state));
      const copy = ['saved', 'lost'].map((is) => copies.filter((one) => one.state === is)).map((some_) => some_.find((one) => one.there) || some_[0]).find(Boolean);
      // Everything comes from whichever drive has it, so one that was called lost
      // meanwhile comes first. A bundle has its own list. Nobody knows before that
      // was read for the drives that are in use now.
      const isAll = out.what === 'everything';
      // The one that wasn't read to its end is the one to keep.
      const turned = isAll ? lostSince(out, state.drives).sort((a, b) => Boolean(b.unread) - Boolean(a.unread)) : [];
      const id = (out.waits && out.waits.place) || (out.what === 'lost' ? out.place : copy ? copy.place : turned.length ? turned[0].id : (own[0] || {}).place);
      const part = own.find((one) => one.place === id);
      const other = places.get(id) || copies.find((one) => one.place === id) || turned.find((one) => one.id === id);
      const name = (out.waits && out.waits.place_name) || (part && part.name) || (other && other.name) || nameless();
      return { id, name, unread: Boolean(other && other.state === 'lost' && other.unread), internal: Boolean((part || other || {}).kind === 'internal'), known: Boolean(part || other), unsure: Boolean(out.waits && Object.hasOwn(SHUT, out.waits.why)) || (out.what !== 'lost' && (state.sure !== inUse() || !(part || other))),
        // What the bundle says of its own copy can be newer than the strip.
        lost: turned.length > 0 || Boolean(copy && copy.state === 'lost') || (!part && (out.what === 'lost' || Boolean(other && other.state === 'lost'))) };
    }

    const inUse = () => stars().parts(host.now()).map((one) => one.place).join(' ');
    // What the sentences name. Which drive it is can change while it runs, so
    // that's asked again when the archive's own drives did, and until it's known.
    async function learn() {
      const { out } = state;
      const wants = [];
      asking += 1;
      const mine = asking;
      const now = inUse();
      const got = {};
      let sure = now;
      let again = false;
      known = now;
      if (out.what === 'everything') wants.push(ctx.read(`${API}places`, { fresh: true }).then((answer) => { got.drives = list(answer && answer.places); }).catch(() => { sure = null; again = true; }));
      if (out.bundle) wants.push(ctx.read(`${API}bundles/${encodeURIComponent(out.bundle)}`, { fresh: true }).then((bundle) => { got.bundle = bundle; if (bundle) host.names.set(out.bundle, bundle.name || ''); }).catch((error) => {
        // One that isn't in the archive anymore has no copy there, and there's no use in asking.
        sure = null;
        again = codeOf(error) !== 'no_such_bundle';
      }));
      if (out.to && out.to.path && !learned) wants.push(ctx.read(`${API}browse`).then((answer) => { const starts = list(answer && answer.entries);
        state.target = driveAround(starts, out.to.path);
        // Somewhere else it can be a drive that isn't plugged in now.
        state.isHere = !state.target && starts.some((one) => one.is !== 'drive' && one.path && look.isUnder(out.to.path, one.path));
      }));
      learned = 'asked';
      await Promise.all(wants.map((one) => one.catch(() => {})));
      // The drives can have changed again meanwhile, and that was asked about since.
      if (gone || mine !== asking) return;
      Object.assign(state, got);
      const { id, known: isKnown } = sourceOf();
      if (id && !isKnown && !places.has(id)) {
        try { places.set(id, await ctx.read(`${API}places/${encodeURIComponent(id)}`)); } catch (error) { if (error && error.status === 404) places.set(id, null); else again = true; }
        if (gone || mine !== asking) return;
      }
      if (again) known = null;
      state.sure = sure;
      draw();
    }

    function draw() {
      if (gone) return;
      const { out } = state;
      if (out) Object.assign(state, { source: sourceOf(), partly: global.SolArchiveJoin.lacks(host.now()) });
      const asks = ['stop', 'keep'].includes(stage(state));
      const home = homeOf(out || {}, out && (out.what === 'file' ? out.name : out.what === 'lost' ? state.source.known && state.source.name : host.names.get(out.bundle)));
      const title = titleOf(state);
      canvas.put('head', `${up(asks ? at(page.id) : home.url, asks ? doing(out) : home.label)}${head(`<span class="archive-path">${esc(title)}</span>`)}`);
      canvas.put('body', body(state));
      canvas.put('end', end(state));
      host.drawn();
    }

    const stands = (out) => JSON.stringify(out && [out.state, out.waits && out.waits.why, Boolean(out.quiet)]);
    async function pull() {
      readAt = Date.now();
      try {
        const answer = await ctx.read(`${API}out`, { fresh: true });
        if (gone) return;
        const out = list(answer && answer.out).find((one) => one.id === page.id);
        const moved = stands(out) !== stands(state.out);
        if (moved && state.out) host.refresh();
        if (moved || Date.now() - state.askedAt >= ASKED_MS) state.asked = '';
        if (moved) Object.assign(state, { asking: '', unsent: '' });
        Object.assign(state, { missing: !out, failed: false, out: out || state.out });
        if (out && out.state === 'done' && lacks(out) && !state.lost) state.lost = feed('missing');
        if (out && (moved || known !== inUse())) learn();
      } catch {
        if (gone) return;
        if (!state.out) state.failed = true;
      }
      draw();
    }
    function read() {
      if (!reading && !gone) reading = pull().finally(() => { reading = null; });
      return reading;
    }

    async function ask(act) {
      if (state.asked) return;
      Object.assign(state, { asked: act, askedAt: Date.now(), asking: '', unsent: '' });
      draw();
      try {
        await ctx.write(`${url}/${act}`, sends());
        if (gone) return;
        if (act === 'seen') { host.up(homeOf(state.out).url); return; }
        host.refresh();
      } catch (error) {
        if (gone) return;
        // Somebody has seen it on another device, and it's off the list.
        if (act === 'seen' && codeOf(error) === 'no_such_out') { host.up(homeOf(state.out).url); return; }
        Object.assign(state, { asked: '', unsent: [400, 403, 404, 409].includes(error && error.status) ? 'journal.window.archive.bundle.refused.now' : 'journal.window.archive.bundle.unsent' });
      }
      draw();
      await reading;
      await read();
    }

    ctx.on(box, 'click', (event) => {
      const more = event.target.closest('[data-archive-more]');
      if (more) { (more.getAttribute('data-archive-more') === 'lost' ? state.lost : state.names).grow(); return; }
      if (event.target.closest('[data-out="missed"]')) { state.lost.start(); return; }
      // The way up from a question is back to what it's about.
      if (event.target.closest('[data-archive-up]') && state.asking) { event.preventDefault(); event.stopPropagation?.(); state.asking = ''; draw(); return; }
      const on = event.target.closest('[data-out]');
      const act = on && on.getAttribute('data-out');
      if (['stop', 'keep'].includes(act)) { state.asking = act; draw(); } else if (act === 'no') { state.asking = ''; draw(); } else if (act === 'again') { state.failed = false; draw(); read(); } else if (act === 'names') {
        state.names = state.names ? null : feed('renamed');
        draw();
      } else if (act === 'bring') host.go(global.SolArchiveLost.bringAt(page.id));
      else if (act) ask({ stop_yes: 'stop', ok: 'seen' }[act] || act);
    });

    draw();
    read();

    return {
      draw,
      ready: () => Boolean(state.out || state.missing || state.failed),
      tick() {
        if (state.missing) return;
        for (const one of [state.lost, state.names]) one?.tick();
        const { out } = state;
        const every = !out || state.asked || !(isOver(out) || out.state === 'waits') ? RUNS_MS : out.state === 'waits' ? WAITS_MS : STILL_MS;
        if (Date.now() - readAt >= every) read();
      },
      title: () => titleOf(state),
      finished: () => false,
      go() { gone = true; for (const one of [state.lost, state.names]) if (one) one.changed = () => {}; },
    };
  }

  // The drive that a folder is on, when it's one that can be unplugged.
  function driveAround(starts, path) {
    const home = starts.find((one) => one.is === 'home' && one.path);
    // The computer's own drive has the home folder on it.
    const isOwn = (one) => one.path === '/' || Boolean(home) && look.isUnder(home.path, one.path);
    const around = starts.filter((one) => one.is === 'drive' && one.path && !isOwn(one) && look.isUnder(path, one.path));
    return (around.sort((a, b) => b.path.length - a.path.length)[0] || {}).name || '';
  }

  // ── where it was asked for ──
  // What's under way or ended unseen, each with its state and a way to its page.
  function brief(out) {
    const title = esc(plain('journal.window.archive.out.from', [['name', out.name || look.nameless()], ['folder', folderOf(out)]]));
    const how = out.state === 'done' ? text(lacks(out) || list(out.not_in).length ? 'journal.window.archive.out.brief.some' : 'journal.window.archive.out.brief.done')
      : out.state === 'stopped' ? text('journal.window.archive.out.stopped.title')
        : out.state === 'refused' ? text('journal.window.archive.out.refused.title')
          : out.state === 'stopping' ? text('journal.window.archive.out.stopping')
            : out.state === 'waits' ? text('journal.window.archive.front.way.needs')
              : out.state === 'queued' ? text('journal.window.archive.front.way.queued') : far(out);
    const wrong = ['waits', 'refused'].includes(out.state);
    return `<div class="archive-card${wrong ? ' archive-card--needs' : ''}"><h2>${wrong ? icon('triangle-alert') : ''}<span>${title}</span></h2><p>${how}</p>
      <p>${look.linkTo(at(out.id), text('journal.window.archive.out.brief.see'), ` aria-label="${esc(plain('journal.window.archive.out.brief.see.named', [['name', out.name || look.nameless()]]))}"`)}</p></div>`;
  }

  // Read by the page that shows them, as often as they change.
  function watch(ctx, { of = () => true, changed }) {
    const own = { all: null, html: () => list(own.all).filter(of).map(brief).join('') };
    let gone = false;
    let reading = false;
    let readAt = 0;
    own.read = async () => {
      if (reading || gone) return;
      reading = true;
      readAt = Date.now();
      try {
        const answer = await ctx.read(`${API}out`, { fresh: true });
        own.all = list(answer && answer.out);
      } catch { own.all = own.all || []; }
      reading = false;
      if (!gone) changed();
    };
    own.tick = () => {
      const all = list(own.all).filter(of);
      const every = all.some((one) => !isOver(one) && one.state !== 'waits') ? RUNS_MS : all.some((one) => one.state === 'waits') ? WAITS_MS : STILL_MS;
      if (Date.now() - readAt >= every) own.read();
    };
    own.go = () => { gone = true; };
    own.read();
    return own;
  }

  // One that isn't over and has this bundle in it. What hasn't come out of a
  // bundle is left out once that's removed.
  const holding = (answer, id) => list(answer && answer.out).find((one) => !isOver(one) && (['everything', 'lost'].includes(one.what) || one.bundle === id)) || null;

  global.SolArchiveOut = { holding, lostSince, mount, pageOf, at, askAt, sameAt, homeOf, stage, watch, behinds, lock, driveAround, isOver, came, lacks, up, sends };
})(typeof window !== 'undefined' ? window : globalThis);
