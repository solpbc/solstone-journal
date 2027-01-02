// SPDX-License-Identifier: AGPL-3.0-only
// Copyright (c) 2026 sol pbc

// One bundle: how it stands, the one thing it waits for, and only the steps the
// journal says are possible right now.
(function (global) {
  'use strict';

  const API = '/app/archive/api/bundles/';
  // Something is moving, it waits for the owner, or neither.
  const MOVES_MS = 2000;
  const WAITS_MS = 10000;
  const STILL_MS = 30000;
  // A press that changed nothing for this long gives the buttons back.
  const ASKED_MS = 60000;
  const LEFT = 100;
  // A refusal is an answer like any other, not a lost sign-in.
  const sends = (value = {}) => ({ method: 'POST', headers: { 'Content-Type': 'application/json' }, body: JSON.stringify(value), bounds: global.READ_BOUNDS.read, noAuthRedirect: true });

  const look = global.SolArchiveLook;
  const { esc, text, plain, icon, size, number, counted, codeOf, list, many, head } = look;
  const day = (value) => global.SolArchiveStars.day(value);
  const lockOf = () => global.SolArchiveLock;
  // Names that a sentence is about, with the language's own "and".
  const both = (names) => (typeof Intl.ListFormat === 'function' ? new Intl.ListFormat(global.JournalI18n.formatLocale || global.JournalI18n.locale, { type: 'conjunction' }).format(names) : global.JournalI18n.list(names));

  // What it waits for, as a heading and a sentence, each with what it names.
  const WAITS = {
    unread_files: [['journal.window.archive.bundle.wait.unread.title', 'count'], ['journal.window.archive.bundle.wait.unread']],
    plug_in_source: [['journal.window.archive.bundle.wait.source.title'], ['journal.window.archive.bundle.wait.source']],
    source_changed: [['journal.window.archive.bundle.wait.changed.title'], ['journal.window.archive.bundle.wait.changed']],
    nothing_saved: [['journal.window.archive.bundle.wait.nothing.title'], ['journal.window.archive.bundle.wait.nothing']],
    closed_folders: [['journal.window.archive.bundle.wait.closed.title', 'count'], ['journal.window.archive.bundle.wait.closed']],
    plug_in_place: [['journal.window.archive.bundle.wait.place.title', 'place'], ['journal.window.archive.bundle.wait.place']],
    place_failing: [['journal.window.archive.bundle.wait.failing.title', 'place'], ['journal.window.archive.bundle.wait.failing']],
    new_key: [['journal.window.archive.bundle.wait.key.title', 'place'], ['journal.window.archive.bundle.wait.key']],
    newer_key: [['journal.window.archive.bundle.wait.newer.title', 'place'], ['journal.window.archive.old.newer', 'place']],
    taken_over: [['journal.window.archive.why.taken', 'place']], // its own key may open it all the same
    make_room: [['journal.window.archive.bundle.wait.room.title', 'place'], ['journal.window.archive.bundle.wait.room', 'size']],
    password: [['journal.window.archive.bundle.wait.password.title'], ['journal.window.archive.bundle.wait.password']],
    missing_part: [['journal.window.archive.bundle.wait.part.title'], ['journal.window.archive.bundle.wait.part', 'names']],
    unknown_lock: [['journal.window.archive.bundle.wait.unknown.title'], ['journal.window.archive.bundle.wait.unknown']],
    unread_zips: [['journal.window.archive.bundle.wait.zips.title', 'zips'], ['journal.window.archive.bundle.wait.zips', 'zipNames']],
    locked_with_others: [['journal.window.archive.bundle.wait.among.title', 'zips'], ['journal.window.archive.bundle.wait.among', 'zipNames']],
  };
  // The journal's own disk is full, not the drive.
  const OWN_ROOM = [['journal.window.archive.bundle.wait.room.own.title'], ['journal.window.archive.bundle.wait.room.own', 'size']];
  const OTHER_WAIT = [['journal.window.archive.bundle.wait.other.title'], ['journal.window.archive.bundle.wait.other']];
  const STEPS = [
    ['try_again', 'journal.window.archive.setup.again'],
    ['add_part', 'journal.window.archive.bring.part'],
    ['apart', 'journal.window.archive.lock.apart'],
    ['go_on_without', 'journal.window.archive.bring.as.is'],
    ['finish_without', 'journal.window.archive.bundle.finish'],
    ['start_over', 'journal.window.archive.bundle.over'],
  ];
  // What can't be taken back is never the button that stands out.
  const ONE_WAY = ['go_on_without', 'finish_without'];
  const KEEP = {
    not_saved: 'journal.window.archive.bundle.keep.saving',
    files_missing: 'journal.window.archive.bundle.keep.missing',
    key_untested: 'journal.window.archive.bundle.keep.key',
    key_again: 'journal.window.archive.bundle.keep.key.again',
    not_checked: 'journal.window.archive.bundle.keep.unchecked',
    only_place: 'journal.window.archive.bundle.keep.only',
  };
  const PROBLEMS = {
    locked: 'journal.window.archive.bundle.problem.locked',
    damaged: 'journal.window.archive.bundle.problem.damaged',
    unknown_format: 'journal.window.archive.bundle.problem.unknown',
    too_deep: 'journal.window.archive.bundle.problem.deep',
    expands_too_far: 'journal.window.archive.bundle.problem.expands',
    no_room: 'journal.window.archive.bundle.problem.room',
    changed: 'journal.window.archive.bundle.problem.changed',
  };
  // Said with what is missing, or nothing to tell.
  const UNSAID = ['already_opened', 'missing_part', 'could_not_read'];
  // How the last thing the owner asked for ended, when it couldn't be done.
  const LAST = {
    source_gone: 'journal.window.archive.bundle.last.source',
    source_not_there: 'journal.window.archive.bundle.last.source',
    place_gone: 'journal.window.archive.bundle.last.place',
    place_failing: 'journal.window.archive.bundle.last.failing',
    no_recovery_key: 'journal.window.archive.bundle.last.key',
    needs_password: 'journal.window.archive.parts.why.password',
    key_changing: 'journal.window.archive.setup.bad.key',
    keys_need_another_recovery_key: 'journal.window.archive.bundle.last.locked',
    newer_key: 'journal.window.archive.bundle.last.locked',
    taken_over: 'journal.window.archive.bundle.last.taken',
    file_changed: 'journal.window.archive.bundle.last.changed',
    cannot_open: 'journal.window.archive.bring.refused.open',
    source_in_journal: 'journal.window.archive.bring.refused.journal',
    a_place: 'journal.window.archive.bring.refused.place',
    no_place: 'journal.window.archive.bring.refused.none',
    no_room: 'journal.window.archive.bring.refused.room',
  };
  function lastTitle(bundle) {
    const { ask, name } = bundle.last;
    if (bundle.state === 'refused') return text('journal.window.archive.bundle.refused');
    if (ask === 'import') return name ? text('journal.window.archive.bundle.last.import.named', [['name', name]]) : text('journal.window.archive.bundle.last.import');
    return text(ask === 'remove' ? 'journal.window.archive.bundle.last.remove' : 'journal.window.archive.bundle.last.title');
  }
  const WHY = {
    could_not_read: 'journal.window.archive.bundle.left.unread',
    changed: 'journal.window.archive.bundle.left.changed',
  };

  const button = (act, label, main = false) => `<button type="button" class="archive-button${main ? ' archive-button--main' : ''}" data-bundle="${act}">${label}</button>`;
  const named = (id, name, more = []) => text(id, [['bundle', name], ...more]);
  const nameOf = (bundle) => bundle.name || look.nameless();

  const waitOf = (bundle) => (bundle.state === 'saving' && bundle.saving && bundle.saving.waits)
    || (bundle.state === 'reading' && bundle.reading && bundle.reading.waits) || null;
  const REFUSED = 'journal.window.archive.bundle.refused.now';
  const UNLOCK = 'password/remove';
  const fromDrive = (bundle) => bundle.from === 'drive';
  // These are about the original itself. In every other wait it is still needed.
  const ORIGINAL = ['plug_in_source', 'source_changed', 'nothing_saved', 'unknown_lock', 'unread_zips'];
  const hold = (bundle) => `<p>${text(fromDrive(bundle) ? 'journal.window.archive.bundle.hold.drive' : 'journal.window.archive.bundle.hold')}</p>`;
  // Damaged on its way, it can only be stopped. One that is in has nothing but
  // its name left, and is still on the drive.
  const stuck = (bundle) => bundle.state === 'damaged' && Boolean(bundle.from);
  const onItsWay = (bundle) => ['queued', 'reading', 'saving'].includes(bundle.state) || stuck(bundle);
  // What an answer to the owner changes. How far it is moves on by itself.
  const standing = (bundle) => {
    const it = bundle && waitOf(bundle);
    return JSON.stringify(bundle && [bundle.state, it && it.why, it && it.left && it.left.id, bundle.last, bundle.removing, bundle.password]);
  };
  const finishes = (bundle) => {
    const it = bundle && waitOf(bundle);
    return Boolean(it && it.left && it.left.id && list(it.can).includes('finish_without'));
  };

  function stage(state) {
    if (state.missing) return state.removed ? 'removed' : 'missing';
    if (!state.bundle) return state.error ? 'failed' : 'loading';
    if (state.asking === 'finish' && state.finish) return 'finish';
    if (state.asking === 'stop' && onItsWay(state.bundle)) return 'stop';
    if (state.asked === 'remove') return 'removing';
    if (state.leaving && ['remove', 'remove_yes'].includes(state.asking)) return state.asking;
    if (state.asking === 'unlock' && state.bundle.password && state.bundle.password.saved) return 'unlock';
    return 'bundle';
  }

  // Where the bundle is or goes, by the name the owner gave the drive.
  function placeName(bundle, now, id) {
    const places = [...list(bundle.places).map((one) => [one.place, one.name]), ...list(now.bar && now.bar.parts).map((one) => [one.place, one.name])];
    const found = places.find(([place, name]) => name && (!id || place === id));
    return (found && found[1]) || plain('journal.window.archive.setup.nameless');
  }

  // The drive it's being copied to isn't there, so what is on it stays for now.
  function placeAway(bundle, now) {
    const it = waitOf(bundle);
    const id = bundle.saving && bundle.saving.place;
    if (bundle.state !== 'saving') return false;
    return Boolean(it && it.why === 'plug_in_place') || [...list(bundle.places), ...list(now.bar && now.bar.parts)].some((one) => one.place === id && one.there === false);
  }

  function far(step) {
    const { done = {}, of = {} } = step || {};
    if (many(of.files)) return text('journal.window.archive.bundle.far', counted(many(of.files), [['done', number(many(done.files))]]));
    if (many(of.bytes)) return text('journal.window.archive.bundle.far.size', [['done', size(many(done.bytes))], ['size', size(many(of.bytes))]]);
    return many(done.files) ? text('journal.window.archive.bundle.far.found', counted(many(done.files))) : '';
  }

  // Lists of files, with what happened to each, and where one is on the
  // journal's computer.
  function files(state) {
    const left = state.left;
    if (!left) return '';
    if (left.state === 'loading') return `<p class="archive-note" role="status">${text('journal.window.archive.bundle.left.loading')}</p>`;
    if (left.state === 'failed') return `<p class="archive-note" role="alert">${text('journal.window.archive.bundle.left.failed')} ${button('which', text('journal.window.archive.setup.again'))}</p>`;
    const row = (one) => {
      const why = one.what === 'folder' && !one.why ? 'journal.window.archive.bring.folder' : WHY[one.why] || (one.why ? 'journal.window.archive.bundle.left.other' : 'journal.window.archive.bundle.left.away');
      const where = one.file ? `<span class="archive-path">${esc(one.file)}</span>` : '';
      return `<li><b class="archive-path">${esc(one.name)}</b><span>${text(why)}</span>${where}</li>`;
    };
    return `<ul class="archive-left">${left.rows.map(row).join('')}</ul>${left.next ? `<div class="archive-actions">${button('left', text('journal.window.archive.bring.more'))}</div>` : ''}`;
  }

  function wait(state, now) {
    const bundle = state.bundle;
    const it = waitOf(bundle);
    const why = it.why;
    const left = it.left || {};
    const changed = many(left.changed);
    const own = why === 'make_room' && it.on === 'journal';
    if (why === 'password' && state.lock.opened) return lockOf().opened(state.lock);
    const [title, line] = own ? OWN_ROOM : WAITS[why] || OTHER_WAIT;
    const given = {
      count: () => counted(many(left.count)),
      size: () => [['size', size(many(it.free_up))]],
      names: () => [['names', list(it.names).join(', ')]],
      zips: () => counted(list(it.names).length).slice(0, 1),
      zipNames: () => [...given.zips(), ['names', both(list(it.names))]],
      place: () => [['place', placeName(bundle, now, bundle.saving && bundle.saving.place)]],
    };
    const words = ([id, names]) => text(id, names ? given[names]() : undefined);
    // It was tried, and couldn't be done. The drive's page has the way on.
    const stuck = why === 'new_key' && now && now.next && now.next.do === 'renew_failed' && global.SolArchiveStars.to(now);
    const on = stuck ? stuck.page === 'drive' && stuck.id : ['newer_key', 'taken_over'].includes(why) && it.place;
    const code = WAITS[why] ? '' : it.code || why || '';
    return `<div class="archive-card archive-card--needs"><h2>${icon('triangle-alert')}<span>${words(title)}</span></h2>
      ${stuck || line ? `<p>${stuck ? text('journal.window.archive.old.failed') : words(line)}</p>` : ''}
      ${on ? `<p>${global.SolArchiveLook.linkTo(`/app/archive/?place=${encodeURIComponent(on)}`, text('journal.window.archive.next.key.see'))}</p>` : ''}
      ${ORIGINAL.includes(why) ? '' : hold(bundle)}
      ${changed ? `<p>${text('journal.window.archive.bundle.wait.keep.changing', counted(changed))}</p>` : ''}
      ${why === 'plug_in_source' && many(left.count) ? `<p>${text('journal.window.archive.bundle.wait.source.left', counted(many(left.count)))}</p>` : ''}
      ${code ? `<p class="archive-code">${esc(code)}</p>` : ''}
      ${left.id ? `<div class="archive-actions">${button('which', text(state.left ? 'journal.window.archive.bundle.left.hide' : 'journal.window.archive.bundle.left.show'))}</div>${files(state)}` : ''}
      ${why === 'password' ? lockOf().form(state.lock) : ''}
      ${actions(state, it)}</div>`;
  }

  // Files that kept changing go in as they are. The others stay out.
  const stayOut = (left) => many(left && left.count) - many(left && left.changed);

  function actions(state, it) {
    if (state.asked) return `<p class="archive-note" role="status">${text('journal.window.archive.bundle.asked')}</p>`;
    const can = list(it && it.can);
    const steps = STEPS.filter(([act]) => can.includes(act) && !(act === 'finish_without' && !(it.left && it.left.id)));
    const main = (steps.find(([act]) => !ONE_WAY.includes(act)) || [])[0];
    const label = (act, usual) => (act !== 'finish_without' ? usual
      : it.why === 'closed_folders' ? 'journal.window.archive.bundle.finish.folders.go'
        : stayOut(it.left) > 0 ? usual : 'journal.window.archive.bundle.finish.now');
    return `${can.includes('go_on_without') ? `<p>${text('journal.window.archive.bring.as.is.what')}</p>` : ''}
      ${steps.length ? `<div class="archive-actions">${steps.map(([act, usual]) => button(act, text(label(act, usual)), act === main)).join('')}</div>` : ''}`;
  }

  // What is missing from it for good, each with its number.
  function missing(state) {
    const bundle = state.bundle;
    const parts = list(bundle.without_parts);
    const rows = [
      many(bundle.not_saved) && text('journal.window.archive.bundle.missing.files', counted(many(bundle.not_saved))),
      parts.length && text('journal.window.archive.bundle.missing.parts', [['names', parts.join(', ')]]),
      many(bundle.closed_folders) && text('journal.window.archive.bundle.missing.folders', counted(many(bundle.closed_folders))),
      bundle.left_out_journal && text('journal.window.archive.bundle.missing.journal'),
    ].filter(Boolean);
    const lines = (all) => `<ul class="archive-facts-list">${all.map((one) => `<li>${one}</li>`).join('')}</ul>`;
    const problems = typeof bundle.problems === 'object' && bundle.problems ? Object.entries(bundle.problems) : [];
    const closed = problems.filter(([code, count]) => many(count) && !UNSAID.includes(code))
      .map(([code, count]) => text(PROBLEMS[code] || 'journal.window.archive.bundle.problem.other', counted(many(count))));
    return `${rows.length ? `<div class="archive-card"><h2>${text('journal.window.archive.bundle.missing.title')}</h2>${lines(rows)}
        ${many(bundle.not_saved) ? `<div class="archive-actions">${button('which', text(state.left ? 'journal.window.archive.bundle.left.hide' : 'journal.window.archive.bundle.left.show'))}</div>${files(state)}` : ''}</div>` : ''}
      ${closed.length ? `<div class="archive-card"><h2>${text('journal.window.archive.bundle.problem.title')}</h2>${lines(closed)}</div>` : ''}`;
  }

  function stands(state, now) {
    const bundle = state.bundle;
    const it = waitOf(bundle);
    if (it) return wait(state, now);
    const opened = state.lock.opened && bundle.state === 'reading' ? lockOf().opened(state.lock) : '';
    const stay = `<p>${text(fromDrive(bundle) ? 'journal.window.archive.bundle.stay.drive' : 'journal.window.archive.bundle.stay')}</p>`;
    switch (bundle.state) {
      case 'queued': return `<div class="archive-card"><h2>${text('journal.window.archive.bundle.queued.title')}</h2><p>${text('journal.window.archive.bundle.queued')}</p>${stay}</div>`;
      case 'reading': {
        const at = far(bundle.reading);
        return `${opened}<div class="archive-card"><h2>${text('journal.window.archive.bundle.reading.title')}</h2>${at ? `<p>${at}</p>` : ''}${stay}</div>`;
      }
      case 'saving': {
        const at = far(bundle.saving);
        return `<div class="archive-card"><h2>${text('journal.window.archive.bundle.saving.title', [['place', placeName(bundle, now, bundle.saving && bundle.saving.place)]])}</h2>${at ? `<p>${at}</p>` : ''}${stay}</div>`;
      }
      // Why is said above it, in how the asking ended.
      case 'refused': return bundle.last && bundle.last.code ? '' : `<div class="archive-card archive-card--needs"><h2>${icon('triangle-alert')}<span>${text('journal.window.archive.bundle.refused')}</span></h2></div>`;
      case 'damaged': return `<div class="archive-card archive-card--needs"><h2>${icon('triangle-alert')}<span>${text('journal.window.archive.bundle.damaged.title')}</span></h2><p>${text(stuck(bundle) ? 'journal.window.archive.bundle.stuck' : 'journal.window.archive.bundle.damaged')}</p></div>`;
      case 'lost': {
        const [one] = list(bundle.places).filter((each) => each.state === 'lost');
        return `<div class="archive-card archive-card--needs"><h2>${icon('triangle-alert')}<span>${text('journal.window.archive.bundle.lost.title')}</span></h2><p>${text('journal.window.archive.bundle.lost', [['place', (one && one.name) || plain('journal.window.archive.setup.nameless')]])}</p>
          <p>${look.linkTo(global.SolArchiveLost.at(), text('journal.window.archive.bundle.lost.go'))}</p></div>`;
      }
      case 'in_archive': return list(bundle.places).map((one) => place(one, bundle.id, now)).join('');
      default: return `<div class="archive-card"><p>${text('journal.window.archive.bundle.unknown')}</p></div>`;
    }
  }

  // A copy the journal couldn't read all of. Without a number nobody can say
  // which files, as when the drive was emptied.
  const hurt = (one) => one.unreadable !== undefined && one.unreadable !== null;
  function held(one) {
    if (one.state === 'lost') return text('journal.window.archive.drive.lost');
    if (one.state !== 'saved') return text('journal.window.archive.bundle.place.waiting');
    if (hurt(one) && !many(one.unreadable)) return '';
    return one.since ? text('journal.window.archive.bundle.since', [['day', day(one.since)]]) : text('journal.window.archive.bundle.there');
  }
  function unread(one, id) {
    if (one.state !== 'saved' || !hurt(one)) return '';
    const count = many(one.unreadable);
    const [said, to, go] = count
      ? [text('journal.window.archive.bundle.unreadable', counted(count)), global.SolArchiveDrive.unreadAt(one.place, id), 'journal.window.archive.bundle.shared.which']
      : [text('journal.window.archive.bundle.place.part'), global.SolArchiveDrive.at(one.place), 'journal.window.archive.bundle.place.why'];
    return `<p class="archive-place-held archive-place-bad">${said} ${look.linkTo(to, text(go))}</p>`;
  }

  function place(one, id, now) {
    // What this journal had there says nothing once another one uses the drive.
    const taken = global.SolArchiveJoin.taken(now, one.place);
    const how = taken ? text('journal.window.archive.why.taken', [['place', one.name || plain('journal.window.archive.setup.nameless')]]) : held(one);
    return `<div class="archive-card archive-place">${icon('hard-drive')}
      <div class="archive-place-name"><h2>${esc(one.name || plain('journal.window.archive.setup.nameless'))}</h2>
        ${how ? `<p>${how}</p>` : ''}</div>
      ${taken ? '' : `${one.checked ? `<p class="archive-place-checked">${text('journal.window.archive.kept.checked', [['day', day(one.checked)]])}</p>` : ''}
      ${unread(one, id)}
      ${one.there === false && !global.SolArchiveStars.ahead(now, one.place) ? `<p class="archive-place-held">${text('journal.window.archive.kept.away')}</p>` : ''}`}</div>`;
  }

  function last(bundle, state) {
    const it = bundle.last;
    if (!it || !it.code) return '';
    // Saved or not, the file that was listed isn't what is read now.
    const known = it.ask === 'import' && it.code === 'file_changed' ? 'journal.window.archive.bundle.last.import.changed' : LAST[it.code];
    return `<div class="archive-card archive-card--needs" role="status"><h2>${icon('triangle-alert')}<span>${lastTitle(bundle)}</span></h2>
      <p>${text(known || 'journal.window.archive.bundle.last.other')}</p>${known ? '' : `<p class="archive-code">${esc(it.code)}</p>`}
      <div class="archive-actions">${state.seen ? '' : button('seen', text('journal.window.archive.bundle.ok'))}</div></div>`;
  }

  function title(state) {
    const bundle = state.bundle;
    if (state.naming) {
      return `<h1 class="page-title visually-hidden" tabindex="-1">${esc(nameOf(bundle))}</h1>
        <form class="archive-name" data-bundle-name><div class="archive-field"><label for="archive-bundle-name">${text('journal.window.archive.bring.name')}</label>
        <input id="archive-bundle-name" type="text" maxlength="200" autocomplete="off"></div>
        <div class="archive-actions"><button type="submit" class="archive-button archive-button--main"${state.saving ? ' disabled' : ''}>${text('journal.window.archive.bundle.name.save')}</button>${button('unname', text('journal.window.archive.bundle.not.now'))}</div>
        ${state.unnamed ? `<p class="archive-note" role="alert">${text('journal.window.archive.bundle.name.failed')}</p>` : ''}</form>`;
    }
    const stars = Number.isFinite(bundle.stars) && bundle.state === 'in_archive' && !bare(bundle)
      ? `<p class="archive-bundle-stars">${global.SolArchivePage.starRow(bundle.stars, { small: true })}<span>${esc(plain('journal.window.archive.stars.of', [['count', number(bundle.stars)]]))}</span></p>` : '';
    return `${head(`<span class="archive-path">${esc(nameOf(bundle))}</span>`)}
      <div class="archive-actions">${stars}${['damaged', 'refused'].includes(bundle.state) ? '' : button('name', text('journal.window.archive.bundle.name'))}</div>`;
  }

  // The other bundles that have some of the same files. Nothing to do about it.
  function shared(state) {
    const { pairs, names } = state.shared || {};
    if (!list(pairs).length) return '';
    const row = (one) => {
      const called = (id) => (names && names[id]) || look.nameless();
      return `<li><b class="archive-path">${esc(called(one.first === state.bundle.id ? one.later : one.first))}</b><span>${look.shares(one)}</span>${look.linkTo(look.at(one.later, { twice: '1' }), text('journal.window.archive.bundle.shared.which'), ` aria-label="${text('journal.window.archive.bundle.shared.which.with', [['bundle', called(one.later)]])}"`)}</li>`;
    };
    return `<h2 class="archive-section">${text('journal.window.archive.bundle.shared')}</h2><ul class="archive-shared">${pairs.map(row).join('')}</ul>`;
  }

  // All of it came in, and something in it was damaged already.
  function cameDamaged(bundle) {
    const problems = bundle.problems || {};
    return bundle.original.why === 'files_missing' && many(problems.damaged) && ![problems.could_not_read, problems.changed, bundle.not_saved, bundle.closed_folders].some(many);
  }

  // Why the original has to stay. A copy that isn't whole doesn't count as one.
  function why(bundle) {
    if (cameDamaged(bundle)) return 'journal.window.archive.bundle.keep.damaged';
    const saved = list(bundle.places).filter((one) => one.state === 'saved');
    if (bundle.original.why === 'not_checked' && saved.length && saved.every(hurt)) return 'journal.window.archive.bundle.keep.unread';
    return KEEP[bundle.original.why] || 'journal.window.archive.bundle.keep.other';
  }

  // It came from a drive without one whole file, so there's no copy to speak of.
  // The files that are missing count as files too.
  const bare = (bundle) => Boolean(bundle.no_list) && many(bundle.files) <= many(bundle.not_saved);
  // One line about the original. When the drive doesn't fully say what was in a
  // bundle, only a file it names and can't give back is known to be missing.
  function about(bundle, keep) {
    if (!bundle.no_list) return keep;
    if (bare(bundle)) return bundle.again ? 'journal.window.archive.join.bare.again' : 'journal.window.archive.join.bare';
    return many(bundle.not_saved) ? KEEP.files_missing : 'journal.window.archive.join.unsure';
  }

  function whole(state, now) {
    const bundle = state.bundle;
    const groups = list(bundle.groups).filter((one) => many(one.files));
    const keep = about(bundle, bundle.original && bundle.original.is === 'keep' && bundle.state === 'in_archive'
      ? why(bundle) : '');
    const stop = onItsWay(bundle) && !state.asked;
    const saved = bundle.state === 'in_archive';
    const opens = saved || bundle.state === 'lost'; // the journal still knows what's in it
    return `${title(state)}<div data-zone="outs"></div>${last(bundle, state)}${stands(state, now)}
      ${state.unsent ? `<p class="archive-note" role="alert">${text(state.unsent)}</p>` : ''}
      ${!waitOf(bundle) && state.asked && state.asked !== UNLOCK ? `<p class="archive-note" role="status">${text('journal.window.archive.bundle.asked')}</p>` : ''}
      ${keep ? `<p class="archive-card archive-card--note">${text(keep)}${bundle.again && bare(bundle) ? ` ${look.linkTo(look.at(bundle.again), text('journal.window.archive.bring.see'))}` : ''}</p>` : ''}
      ${saved ? missing(state) + lockOf().card(bundle, state.lock, state.asked === UNLOCK) : ''}
      ${groups.length ? `<h2 class="archive-section">${text('journal.window.archive.bundle.inside')}</h2>
        <ul class="archive-groups">${groups.map((one) => `<li>${opens ? look.linkTo(look.at(bundle.id, { kind: one.kind }), look.group(one)) : look.group(one)}</li>`).join('')}</ul>` : ''}
      ${global.SolArchiveParts.way(bundle.id, state.sorted)}
      ${opens ? `<div class="archive-actions"><a class="archive-button" href="${esc(look.folderAt(bundle.id))}" data-archive-look>${text('journal.window.archive.bundle.look')}</a></div>` : ''}
      ${saved ? `${shared(state)}
        <div class="archive-actions">${bare(bundle) ? '' : `<a class="archive-button" href="${esc(global.SolArchiveOut.askAt({ bundle: bundle.id }))}" data-archive-look>${text('journal.window.archive.out.go')}</a>`}${button('remove', text('journal.window.archive.remove.go'))}</div>` : ''}
      ${stop ? (bundle.quiet ? `<p class="archive-note">${text('journal.window.archive.bundle.quiet')}</p>` : `<div class="archive-actions">${button('stop', text('journal.window.archive.bundle.stop'))}</div>`) : ''}`;
  }

  function finish(state) {
    const left = state.finish;
    const changed = many(left.changed);
    const folders = state.folders;
    const out = stayOut(left);
    const title = folders ? text('journal.window.archive.bundle.finish.folders.title', counted(many(left.count)))
      : out > 0 ? text('journal.window.archive.bundle.finish.title', counted(out)) : text('journal.window.archive.bundle.finish.now.title');
    const yes = folders ? 'journal.window.archive.bundle.finish.folders.yes' : out > 0 ? 'journal.window.archive.bundle.finish.yes' : 'journal.window.archive.bundle.finish.now.yes';
    return `${head(title)}
      ${state.changed ? `<p class="archive-note" role="alert">${text('journal.window.archive.bundle.finish.changed')}</p>` : ''}
      <div class="archive-card">${folders ? `<p>${text('journal.window.archive.bundle.finish.folders')}</p><p>${text('journal.window.archive.bundle.finish.folders.next')}</p>${hold(state.bundle)}`
    : out > 0 ? `<p>${text(state.away ? 'journal.window.archive.bundle.finish.what.away' : 'journal.window.archive.bundle.finish.what', counted(out))}</p>` : ''}
        ${changed ? `<p>${text('journal.window.archive.bundle.finish.changing', counted(changed))}</p>` : ''}
        <p>${text(folders ? 'journal.window.archive.bundle.finish.folders.keep' : out > 0 ? 'journal.window.archive.bundle.finish.keep' : 'journal.window.archive.bundle.keep.other')}</p></div>
      <div class="archive-actions">${button('finish_yes', text(yes))}${button('no', text('journal.window.archive.bundle.not.now'), true)}</div>`;
  }

  // Two questions, and then it's moved. What it says about a drive is for after
  // the Trash: until then nothing on one changes.
  function remove(state) {
    const { bundle, leaving } = state;
    const own = list(leaving.places).map((id) => (list(bundle.places).find((one) => one.place === id) || {}).name);
    const names = own.map((name) => name || plain('journal.window.archive.setup.nameless'));
    const frees = ['size', size(many(leaving.frees))];
    const until = [['day', day(leaving.erased_at)]];
    if (leaving.out) {
      return `${head(named('journal.window.archive.remove.title', nameOf(bundle)))}
        <div class="archive-card archive-card--needs"><h2>${icon('triangle-alert')}<span>${text('journal.window.archive.remove.out.title')}</span></h2><p>${text('journal.window.archive.remove.out')}</p>
          <p>${look.linkTo(global.SolArchiveOut.at(leaving.out.id), text('journal.window.archive.out.brief.see'))}</p></div>
        <div class="archive-actions">${button('no', text('journal.window.archive.bundle.ok'), true)}</div>`;
    }
    if (state.asking === 'remove_yes') {
      return `${head(named('journal.window.archive.remove.sure.title', nameOf(bundle)))}
        <div class="archive-card"><p>${text('journal.window.archive.remove.sure', until)}</p></div>
        <div class="archive-actions">${button('remove_sure', text('journal.window.archive.remove.yes'))}${button('no', text('journal.window.archive.remove.keep'), true)}</div>`;
    }
    return `${head(named('journal.window.archive.remove.title', nameOf(bundle)))}
      <div class="archive-card"><p>${text('journal.window.archive.remove.trash', until)}</p>
        ${names.length ? `<p>${own.length === 1 && own[0] ? text('journal.window.archive.remove.drive', [['place', own[0]], frees]) : text('journal.window.archive.remove.drives', [['places', global.JournalI18n.list(names)], frees])}</p>` : ''}
        ${many(leaving.imports_stay) ? `<p>${text('journal.window.archive.remove.stay', counted(many(leaving.imports_stay)))}</p>` : ''}
        ${leaving.bringing ? `<p>${text('journal.window.archive.remove.coming')}</p>` : ''}
        ${!bare(bundle) ? `<p>${text('journal.window.archive.remove.last')}</p>` : bundle.again ? `<p>${text('journal.window.archive.remove.again')}</p>` : ''}</div>
      <div class="archive-actions">${button('remove_next', text('journal.window.archive.remove.next'))}${button('no', text('journal.window.archive.remove.keep'), true)}</div>`;
  }

  function removed(state) {
    const until = state.leaving && state.leaving.erased_at;
    return `${head(named('journal.window.archive.remove.done.title', nameOf(state.bundle)))}
      <div class="archive-card"><p>${until ? text('journal.window.archive.remove.done', [['day', day(until)]]) : text('journal.window.archive.remove.done.undated')}</p></div>
      <div class="archive-actions"><a class="archive-button" href="/app/settings/#trash">${text('journal.window.archive.remove.trash.go')}</a></div>`;
  }

  function html(state, now) {
    switch (stage(state)) {
      case 'loading': return `${head(text('journal.window.archive.bundle.title'))}${global.SurfaceState.loading({ text: plain('journal.window.archive.bundle.loading'), busy: false })}`;
      case 'failed': return `${head(text('journal.window.archive.bundle.title'))}${global.SurfaceState.error({ heading: plain('journal.window.archive.bundle.failed'), serverMessage: '', detail: state.error, retry: true })}`;
      case 'missing': return head(text('journal.window.archive.bundle.gone.title'), text('journal.window.archive.bundle.gone'));
      case 'finish': return finish(state);
      case 'remove': case 'remove_yes': return remove(state);
      case 'unlock': return lockOf().removing(state.bundle);
      case 'removing': return `${head(`<span class="archive-path">${esc(nameOf(state.bundle))}</span>`)}<div class="archive-card" role="status"><h2>${text('journal.window.archive.remove.moving')}</h2><p>${text('journal.window.archive.remove.moving.line')}</p></div>`;
      case 'removed': return removed(state);
      case 'stop': return `${head(named('journal.window.archive.bundle.stop.title', nameOf(state.bundle)))}
        <div class="archive-card"><p>${text('journal.window.archive.bundle.stop.what')}</p>${placeAway(state.bundle, now) ? `<p>${text('journal.window.archive.bundle.stop.away', [['place', placeName(state.bundle, now, state.bundle.saving.place)]])}</p>` : ''}</div>
        ${state.bundle.quiet ? `<p class="archive-note" role="status">${text('journal.window.archive.bundle.quiet')}</p>` : ''}
        <div class="archive-actions">${state.bundle.quiet ? '' : button('stop_yes', text('journal.window.archive.bundle.stop.yes'))}${button('no', text('journal.window.archive.bundle.stop.no'), true)}</div>`;
      default: return whole(state, now);
    }
  }

  function mount(box, ctx, host) {
    const id = host.bundle;
    const url = `${API}${encodeURIComponent(id)}`;
    const state = {
      bundle: null, missing: false, error: null, asking: '', finish: null, folders: false, away: false, changed: false,
      asked: '', askedAt: 0, unsent: '', seen: false, left: null, naming: false, name: '', saving: false, unnamed: false, shared: null,
      sorted: null, leaving: null, outs: null, removed: false, lock: lockOf().fresh(),
    };
    let gone = false;
    let drawn = '';
    let shown = '';
    let reading = null; // the read that is out
    let readAt = 0;
    let renamed = 0;
    let sent = false; // a removal nobody heard back about
    let turn = 0; // the newest list of files asked for
    const sorting = { of: '', at: 0, pause: look.SOON_MS, done: false };
    let composing = false; // a word is being put together in the name, which a new field would cut off

    const field = () => box.querySelector('#archive-bundle-name');
    const lock = lockOf().mount(box, ctx, { url, lock: state.lock, bundle: () => state.bundle, draw: () => draw(), readAnew: () => readAnew() });

    // Asked once for each visit: the journal goes through every file for it.
    async function share() {
      if (state.shared) return;
      state.shared = {};
      try { state.shared = (await ctx.read(`/app/archive/api/shared?${new URLSearchParams({ bundle: id, limit: '3' })}`)) || {}; } catch { /* Nothing is said about it then. */ }
      if (gone) return;
      state.sharing = false;
      draw();
      host.drawn();
    }

    // What can be imported from it. The journal finds that out once the list is
    // whole, which is before it's saved.
    async function sort() {
      const { state: stands, parts = {}, password } = state.bundle || {};
      if (!['saving', 'in_archive'].includes(stands)) { sorting.done = true; return; }
      const of = JSON.stringify([stands, parts.count, parts.imported, Boolean(password && password.saved)]);
      if (sorting.of === of && !(sorting.at && Date.now() >= sorting.at)) return;
      Object.assign(sorting, { of, at: 0 });
      try {
        state.sorted = await ctx.read(`${url}/parts`, { fresh: true });
        sorting.pause = look.SOON_MS;
      } catch {
        sorting.at = Date.now() + sorting.pause;
        sorting.pause = Math.min(look.LATER_MS, sorting.pause * 2);
      }
      if (gone) return;
      sorting.done = true;
      draw();
      host.drawn();
    }

    // What's coming out of it changes every other second. It's drawn apart, so
    // that nobody is taken off the rest of the page for it.
    const cards = look.canvas(box);
    const taking = () => Boolean(cards.zone('outs')) && cards.put('outs', state.outs ? state.outs.html() : '');

    function draw() {
      if (gone || composing) return;
      if (field()) state.name = field().value;
      const at = `${stage(state)}${state.naming ? ' naming' : ''}`;
      // No two cards about a failure are the same, and one is enough: the owner
      // may be on its button. Making another would take its report's place.
      if (at === 'failed' && drawn === at) return;
      const next = html(state, host.now());
      const same = at === 'failed' ? at : next;
      if (same === drawn) return;
      const active = box.ownerDocument.activeElement;
      const inside = Boolean(active && box.contains(active));
      const act = inside ? active.getAttribute('data-bundle') : '';
      const to = inside ? active.getAttribute('href') : '';
      const held = inside && active.id ? [active.id, active.selectionStart, active.selectionEnd] : null;
      const carried = lock.carry();
      drawn = same;
      box.innerHTML = next;
      cards.forget();
      taking();
      if (field()) field().value = state.name;
      carried();
      const again = held && box.querySelector(`#${held[0]}`);
      // Somebody who is on the line above, or further off, stays there.
      if (shown && shown !== at && (inside || !active || active === box.ownerDocument.body)) (field() || box.querySelector('.page-title'))?.focus({ preventScroll: true });
      else if (again) { again.focus({ preventScroll: true }); if (Number.isFinite(held[1])) again.setSelectionRange(held[1], held[2]); }
      else if (inside) ((act && box.querySelector(`[data-bundle="${act}"]`)) || (to && box.querySelector(`[href="${global.CSS.escape(to)}"]`)) || box.querySelector('.page-title'))?.focus({ preventScroll: true });
      shown = at;
      host.drawn();
    }

    const leftId = () => {
      const it = state.bundle && waitOf(state.bundle);
      return it ? (it.left && it.left.id) || '' : state.bundle && many(state.bundle.not_saved) ? 'for good' : '';
    };

    function take(bundle) {
      const before = standing(state.bundle);
      const known = Boolean(state.bundle);
      state.bundle = bundle;
      state.missing = false;
      state.error = null;
      const moved = standing(bundle) !== before;
      if (moved || Date.now() - state.askedAt >= ASKED_MS) state.asked = '';
      if (moved) state.unsent = '';
      // The stars don't wait for their own turn when something happened here.
      if (moved && known) host.refresh();
      // Asked for and not begun, also from another page or before a reload.
      if (bundle.stopping) Object.assign(state, { asked: 'stop', askedAt: Date.now(), asking: '', unsent: '' });
      if (bundle.removing) Object.assign(state, { asked: 'remove', askedAt: Date.now(), asking: '', unsent: '' });
      if (bundle.state !== 'in_archive' && ['remove', 'remove_yes', 'unlock'].includes(state.asking)) state.asking = '';
      lock.heard(bundle, ASKED_MS);
      if (!bundle.last) state.seen = false;
      host.names.set(id, bundle.name || '');
      if (bundle.state === 'in_archive') {
        share();
        state.outs = state.outs || global.SolArchiveOut.watch(ctx, { of: (one) => one.what === 'bundle' && one.bundle === id, changed: () => { if (!gone && taking()) host.drawn(); } });
      }
      sort();
      // The list on the page is of something else now.
      if (state.left && state.left.of !== leftId()) { state.left = null; turn += 1; }
      if (state.asking === 'finish' && !finishes(bundle)) state.asking = '';
    }

    function read() {
      if (!reading && !gone) reading = pull().finally(() => { reading = null; });
      return reading;
    }

    // What the journal says from here on, not what it was asked before.
    async function readAnew() {
      await reading;
      await read();
    }

    async function pull() {
      const began = Date.now();
      readAt = began;
      try {
        const bundle = await ctx.read(url, { fresh: true });
        if (gone) return;
        if (!bundle || !bundle.state) throw new Error('a bundle answered without a state');
        // What was read before it got its new name doesn't know of it.
        take(began <= renamed ? { ...bundle, name: state.bundle.name } : bundle);
      } catch (error) {
        if (gone) return;
        if (error && error.status === 404) {
          const instead = error.payload && error.payload.instead;
          if (instead && instead !== id) { host.open(instead, { replace: true }); return; }
          // It was stopped, so there's no page for it anymore.
          if (state.asked === 'stop' && codeOf(error) === 'no_such_bundle') { host.leave(); return; }
          if (state.bundle && !state.missing) host.refresh();
          state.missing = true;
          state.removed = (state.asked === 'remove' || sent) && codeOf(error) === 'no_such_bundle';
        } else if (!state.bundle) state.error = error;
      }
      draw();
    }

    async function which(after = 0) {
      const mine = ++turn;
      const of = leftId();
      const rows = after && state.left ? state.left.rows : [];
      if (!after) state.left = { state: 'loading', of, rows };
      draw();
      try {
        const answer = await ctx.read(`${url}/left?after=${after}&limit=${LEFT}`, { fresh: true });
        if (gone || mine !== turn) return;
        state.left = { state: 'ready', of, rows: [...rows, ...list(answer && answer.left)], next: answer && answer.next };
      } catch (error) {
        if (gone || mine !== turn) return;
        // The journal makes the list ready first, so it's asked again by itself.
        const ready = codeOf(error) !== 'getting_ready';
        state.left = { state: ready ? 'failed' : 'loading', again: ready ? 0 : Date.now() + MOVES_MS, of, rows };
      }
      draw();
    }

    function askFinish(changed = false) {
      const it = waitOf(state.bundle);
      Object.assign(state, { asking: 'finish', finish: it.left, folders: it.why === 'closed_folders', away: it.why === 'plug_in_source', changed });
    }

    // Sent once. What comes back is that it was asked for, never that it's done.
    async function ask(act, value) {
      if (state.asked) return;
      Object.assign(state, { asked: act, askedAt: Date.now(), asking: '', unsent: '' });
      draw();
      try {
        const answer = await ctx.write(`${url}/${act}`, sends(value));
        if (gone) return;
        const next = answer && answer.id;
        if (next && next !== id) { host.open(next, { replace: true }); return; }
      } catch (error) {
        if (gone) return;
        state.asked = '';
        if (act === 'finish_without' && codeOf(error) === 'left_changed') {
          await readAnew();
          if (gone) return;
          // The question is only asked again about a list the owner hasn't seen.
          if (finishes(state.bundle) && waitOf(state.bundle).left.id !== value.left) askFinish(true);
          else state.unsent = REFUSED;
          draw();
          return;
        }
        // Without an answer nobody can say if it arrived, so the page reads and
        // the owner decides.
        const refused = [400, 403, 404, 409].includes(error && error.status);
        state.unsent = refused ? REFUSED : 'journal.window.archive.bundle.unsent';
        if (act === 'remove' && !refused) sent = true;
      }
      draw();
      await readAnew();
    }

    async function leave() {
      if (state.busy) return;
      state.busy = true;
      state.unsent = '';
      try {
        const [leaving, parts, outs] = await Promise.all([ctx.read(`${url}/remove`, { fresh: true }), ctx.read(`${url}/parts`, { fresh: true }).catch((error) => error), ctx.read('/app/archive/api/out', { fresh: true })]);
        if (gone) return;
        if (!leaving || !leaving.erased_at) throw new Error('no answer about removing it');
        // Nothing is on its way before the exports were found. In any other
        // case that it isn't known, the owner is told that one would end.
        const bringing = parts && parts.parts ? list(parts.parts).some((one) => one.bringing) : codeOf(parts) !== 'getting_ready';
        Object.assign(state, { asking: 'remove', leaving: { ...leaving, bringing, out: global.SolArchiveOut.holding(outs, id) } });
      } catch {
        if (gone) return;
        state.unsent = REFUSED;
      }
      state.busy = false;
      draw();
    }

    async function seen() {
      const refused = state.bundle && state.bundle.state === 'refused';
      state.seen = true;
      draw();
      try {
        await ctx.write(`${url}/seen`, sends());
        if (gone) return;
        if (refused) { host.leave(); return; }
      } catch { if (!gone) state.seen = false; }
      await readAnew();
    }

    async function rename() {
      const name = field() ? field().value.trim() : '';
      if (state.saving) return;
      if (!name || name === nameOf(state.bundle)) { state.naming = false; draw(); return; }
      Object.assign(state, { saving: true, unnamed: false });
      draw();
      try {
        await ctx.write(`${url}/name`, sends({ name }));
        if (gone) return;
        renamed = Date.now();
        Object.assign(state, { saving: false, naming: false, bundle: { ...state.bundle, name } });
        host.refresh();
      } catch {
        if (gone) return;
        Object.assign(state, { saving: false, unnamed: true });
      }
      draw();
    }

    function press(act) {
      if (act === 'name') { Object.assign(state, { naming: true, name: nameOf(state.bundle), unnamed: false }); draw(); }
      else if (act === 'unname') { state.naming = false; draw(); }
      else if (act === 'which') { if (state.left && state.left.state !== 'failed') { state.left = null; turn += 1; draw(); } else which(); }
      else if (act === 'left') which(state.left.next);
      else if (act === 'seen') seen();
      else if (act === 'stop') { state.asking = 'stop'; draw(); }
      else if (act === 'no') { Object.assign(state, { asking: '', finish: null, changed: false }); draw(); }
      else if (act === 'stop_yes') ask('stop');
      else if (act === 'remove') leave();
      else if (act === 'remove_next') { state.asking = 'remove_yes'; draw(); }
      else if (act === 'remove_sure') ask('remove');
      else if (act === 'finish_without' && finishes(state.bundle)) { askFinish(); draw(); }
      else if (act === 'finish_yes') ask('finish_without', { left: state.finish.id });
      else if (act === 'add_part') host.addPart(id);
      else if (act === 'lock_remove') { state.asking = 'unlock'; draw(); }
      else if (act === 'lock_remove_yes') { state.lock.removed = { backup: state.bundle.password.backup }; ask(UNLOCK); }
      else if (act.startsWith('lock_')) lock.press(act);
      else if (['try_again', 'start_over', 'go_on_without', 'apart'].includes(act)) ask(act);
    }

    ctx.on(box, 'click', (event) => {
      const act = event.target.closest('[data-bundle]');
      if (act) press(act.getAttribute('data-bundle'));
      else if (event.target.closest('.surface-state-retry')) { state.error = null; draw(); read(); }
    });
    ctx.on(box, 'change', (event) => {
      const name = event.target.getAttribute('data-lock');
      if (name) lock.check(name, event.target.checked);
    });
    ctx.on(box, 'submit', (event) => {
      if (event.target.closest('[data-lock-form]')) { event.preventDefault(); lock.give(); return; }
      if (!event.target.closest('[data-bundle-name]')) return;
      event.preventDefault();
      rename();
    });

    ctx.on(box, 'compositionstart', () => { composing = true; });
    ctx.on(box, 'compositionend', () => { composing = false; draw(); });

    draw();
    read();

    return {
      draw,
      // What it shares with others takes long. That and what can be imported are
      // only waited for when the link that was left by isn't there yet.
      ready: (here) => Boolean(state.missing || state.error || (state.bundle && (here || ((state.bundle.state !== 'in_archive' || state.sharing === false) && sorting.done)))),
      tick() {
        if (state.missing) return;
        state.outs?.tick();
        const moves = state.asked || (state.bundle && onItsWay(state.bundle) && !waitOf(state.bundle) && !stuck(state.bundle));
        const every = moves || !state.bundle ? MOVES_MS : waitOf(state.bundle) ? WAITS_MS : STILL_MS;
        if (state.left && state.left.again && Date.now() >= state.left.again) which();
        if (sorting.at && Date.now() >= sorting.at) sort();
        if (Date.now() - readAt >= every) read();
      },
      title: () => (state.bundle ? nameOf(state.bundle) : ''),
      finished: () => false,
      go() { lock.go(); state.outs?.go(); gone = true; },
    };
  }

  const api = { stage, html, mount, waitOf, last, LAST, MOVES_MS, WAITS_MS, STILL_MS, ASKED_MS };
  if (typeof module !== 'undefined' && module.exports) module.exports = api;
  global.SolArchiveBundle = api;
})(typeof window !== 'undefined' ? window : globalThis);
