// SPDX-License-Identifier: AGPL-3.0-only
// Copyright (c) 2026 sol pbc

// How safely the archive is kept, in words and as a bar. The journal works out
// the stars, the one reason and the one next step; this says them. It reads
// nothing and keeps nothing.
//
// A page is sent only the messages its own files name in full, so every code
// has its message's whole id here. Never build one.
(function (global) {
  'use strict';

  const STARS = 5;
  // A name the owner gave can be a whole path. The strip shows its start, so
  // the words after it keep their place. What is read aloud has all of it.
  const SHOWN_NAME = 28;

  const count = (value) => (Number.isFinite(value) && value > 0 ? value : 0);

  function short(name) {
    const letters = Array.from(String(name));
    return letters.length > SHOWN_NAME ? `${letters.slice(0, SHOWN_NAME - 1).join('').trimEnd()}…` : String(name);
  }

  function size(bytes) {
    const units = ['B', 'KB', 'MB', 'GB', 'TB', 'PB'];
    let value = count(bytes);
    let at = 0;
    while (value >= 1000 && at < units.length - 1) {
      value /= 1000;
      at += 1;
    }
    if (at === 0 || value >= 10) return `${Math.round(value)} ${units[at]}`;
    return `${global.JournalI18n.decimal(value, 1)} ${units[at]}`;
  }

  // A day, or a moment, which is a day on the journal's clock.
  const two = (value) => String(Number(value)).padStart(2, '0');
  const dayKey = (date) => {
    const at = String(date).includes('T') && global.JournalClock ? global.JournalClock.parts(date) : null;
    return at && at.year > 0 ? `${at.year}${two(at.month)}${two(at.day)}` : String(date).slice(0, 10).replaceAll('-', '');
  };
  const day = (date) => global.JournalI18n.dateInSentence(global.JournalFormat.day(dayKey(date)));

  // Always a date, and never "today" or only a weekday: which key it was has to
  // be clear much later, too.
  const dated = (date) => global.JournalI18n.dateInSentence(global.JournalFormat.dayFull(dayKey(date)));

  const parts = (now) => (Array.isArray(now.bar && now.bar.parts) ? now.bar.parts : []);
  const placeOf = (now, id) => parts(now).find((part) => part.place === id) || (parts(now).length === 1 ? parts(now)[0] : null);

  function bundleName(now, id) {
    const first = now.waiting && now.waiting.first;
    const reason = now.reason && { id: now.reason.bundle, name: now.reason.name };
    return [reason, first, now.lowest].find((one) => one && one.name && (!id || one.id === id))?.name || '';
  }

  // What waits is of three kinds: bundles that need the owner, bundles on their
  // way, and bundles the drive has all of that are too new to count.
  function waits(now) {
    const waiting = now.waiting || {};
    const all = count(waiting.count);
    const mine = Math.min(all, count(waiting.needs_you));
    const first = waiting.first || {};
    const saved = waiting.saved || (all === 1 && first.place_has_it === true ? { count: 1, bytes: waiting.bytes } : {});
    const inside = Math.min(all - mine, count(saved.count));
    return { mine, inside, coming: all - mine - inside, bytes: Math.max(0, count(waiting.bytes) - count(saved.bytes)), first };
  }

  const BACKUP = '/app/backup/';
  // A new key that nobody has confirmed yet. That's done where it was made.
  const isUnconfirmed = (now) => Boolean(now.key && now.key.state === 'none');
  // Every drive that only knows an earlier recovery key, with the one sentence
  // that is said of it anywhere.
  const needsOld = (place, before) => (before ? ['journal.window.archive.why.key.earlier', { place, day: dated(before) }] : ['journal.window.archive.why.key.earlier.some', { place }]);
  const nameOf = (one) => one.name || global.JournalI18n.render('journal.window.archive.setup.nameless');
  const once = (rows) => rows.filter((row, at) => rows.findIndex((one) => one.place === row.place && JSON.stringify(one.words) === JSON.stringify(row.words)) === at);
  // Where the new one opens everything already, something left over can still
  // need the one from before.
  const PART = 'journal.window.archive.old.part';
  const several = (place) => ['journal.window.archive.why.key.earlier.several', { place }];
  function behind(now) {
    const all = (Array.isArray(now.keep_key) ? now.keep_key : []).flatMap(({ before, places }) => (places || [])
      .map((one) => ({ place: one.place, rest: one.opens === true || Boolean(one.state), words: one.opens === true ? [PART, { place: nameOf(one) }] : needsOld(nameOf(one), before) })));
    // A drive is listed once for each key it may need. Two from one day, or two
    // without a date, can't be told apart.
    const alike = (a) => a.words[0] !== PART && all.some((b) => b !== a && b.place === a.place && JSON.stringify(b.words) === JSON.stringify(a.words));
    const unclear = new Set(all.filter(alike).map((one) => one.place));
    return once(all.map((one) => (unclear.has(one.place) ? { ...one, words: several(one.words[1].place) } : one)));
  }
  // In one line beside the stars. When it isn't known which of several still
  // opens a drive, none of them is the one to let go.
  function needsOne(all) {
    return all.length < 2 ? all[0] && all[0].words : several(all[0].words[1].place);
  }
  const oldOf = (now, id) => needsOne(behind(now).filter((one) => one.place === id));
  // The ones that have a newer key than this journal.
  const newer = (now) => (Array.isArray(now && now.newer_key) ? now.newer_key : []);
  const ahead = (now, id) => newer(now).some((one) => one.place === id);

  // Each answers [message id, arguments]. A name that isn't known changes the
  // sentence, and is never left as a gap in it.
  const WHY = {
    key_untested: (now) => [isUnconfirmed(now) ? 'journal.window.archive.why.key.unconfirmed' : 'journal.window.archive.why.key.untested'],
    key_overdue: () => ['journal.window.archive.why.key.overdue'],
    nowhere(now) {
      const bundle = bundleName(now, now.reason.bundle);
      return bundle ? ['journal.window.archive.why.nowhere', { bundle }] : ['journal.window.archive.why.nowhere.unnamed'];
    },
    place_locked(now) {
      const place = placeOf(now, now.reason.place);
      return place ? ['journal.window.archive.why.locked', { place: place.name }] : ['journal.window.archive.why.unknown'];
    },
    earlier_key(now) {
      const old = oldOf(now, now.reason.place);
      const place = placeOf(now, now.reason.place);
      return old || (place ? needsOld(place.name) : ['journal.window.archive.why.unknown']);
    },
    newer_key(now) {
      const place = placeOf(now, now.reason.place);
      return place ? ['journal.window.archive.why.key.newer', { place: place.name }] : ['journal.window.archive.why.unknown'];
    },
    taken_over(now) {
      const place = placeOf(now, now.reason.place);
      return place ? ['journal.window.archive.why.taken', { place: place.name }] : ['journal.window.archive.why.unknown'];
    },
    unreadable(now) {
      const bundle = bundleName(now, now.reason.bundle);
      return bundle ? ['journal.window.archive.why.unreadable', { bundle }] : ['journal.window.archive.why.unreadable.unnamed'];
    },
    not_checked(now) {
      const place = placeOf(now, now.reason.place);
      if (isBack(now)) return ['journal.window.archive.why.reading', { place: place.name }];
      return place ? ['journal.window.archive.why.unchecked', { place: place.name }] : ['journal.window.archive.why.unknown'];
    },
    only_copy(now) {
      const place = placeOf(now, now.reason.place);
      if (!place) return ['journal.window.archive.why.unknown'];
      return [place.kind === 'internal' ? 'journal.window.archive.why.only.inside' : 'journal.window.archive.why.only', { place: place.name }];
    },
  };

  // What was only on a drive that's gone comes before everything else. Once one is
  // in again, it's about that one.
  WHY.lost_drive = function lost(now) {
    const { count: all, bundle, place_name: place } = now.reason;
    const name = bundle && bundleName(now, bundle);
    if (now.next && now.next.do === 'remove_lost' && name) return ['journal.window.archive.why.again', { bundle: name }];
    if (!count(all)) return place ? ['journal.window.archive.why.lost.none', { place }] : ['journal.window.archive.why.lost.none.unnamed'];
    return place ? ['journal.window.archive.why.lost', { count: count(all), place }] : ['journal.window.archive.why.lost.unnamed', { count: count(all) }];
  };
  const isLost = (now) => Boolean(now.reason && now.reason.code === 'lost_drive');
  // It was lost and found again, and is being read from its first file to its
  // last. One that's only overdue still has the day it was checked.
  function isBack(now) {
    const place = now.reason && now.reason.code === 'not_checked' && now.next && now.next.do === 'wait' && placeOf(now, now.reason.place);
    return Boolean(place && !place.checked);
  }

  // The journal is giving the drive the recovery key of now.
  const isMoving = (now) => (now.reason ? now.reason.code === 'earlier_key' : Boolean(now.doing && now.doing.what === 'renew'));

  // The reasons that are about a bundle no drive has yet.
  const ABSENT = ['journal.window.archive.why.first', 'journal.window.archive.why.nowhere', 'journal.window.archive.why.nowhere.unnamed'];

  function why(now) {
    const code = now.reason && now.reason.code;
    // Nothing counts yet: nothing was put in, or the first is on its way, or it
    // is in and too new to count. Something that's wrong is said all the same.
    if (now.stars === undefined && !Object.hasOwn(WHY, code)) {
      const [old] = behind(now).filter((one) => !one.rest);
      if (old) return oldOf(now, old.place);
      const [one] = newer(now).filter((it) => !it.state);
      if (one) return ['journal.window.archive.why.key.newer', { place: nameOf(one) }];
      const { mine, inside, coming, first } = waits(now);
      if (!mine && !inside && !coming) {
        const [left] = [...(now.unread || []), ...(now.unlisted || [])];
        return left ? ['journal.window.archive.why.unlisted', { place: nameOf(left) }] : ['journal.window.archive.why.empty'];
      }
      if (first.place_has_it === true && first.counts_from) return ['journal.window.archive.why.first.in', { day: day(first.counts_from) }];
      // The oldest isn't in, and a newer one is.
      if (inside) return ['journal.window.archive.why.first.new'];
      return ['journal.window.archive.why.first'];
    }
    return Object.hasOwn(WHY, code) ? WHY[code](now) : ['journal.window.archive.why.unknown'];
  }

  const needs = (now, step) => {
    const bundle = bundleName(now, step.bundle);
    return bundle ? ['journal.window.archive.next.needs', { bundle }] : ['journal.window.archive.next.look'];
  };
  const plugBack = (now, step) => {
    const place = placeOf(now, step.place);
    return place ? ['journal.window.archive.next.plug', { place: place.name }] : ['journal.window.archive.next.look'];
  };

  const NEXT = {
    // "it" is the key only when the reason before it was about the key.
    test_key(now, step) {
      if (step.by) return ['journal.window.archive.next.key.by', { day: day(step.by) }];
      const code = now.reason && now.reason.code;
      if (code === 'key_overdue') return ['journal.window.archive.next.key.again'];
      if (code === 'key_untested') return [isUnconfirmed(now) ? 'journal.window.archive.next.key.confirm' : 'journal.window.archive.next.key'];
      return ['journal.window.archive.next.key.named'];
    },
    bring_in(now) {
      const inside = parts(now).length > 0 && parts(now).every((part) => part.kind === 'internal');
      return [inside ? 'journal.window.archive.next.first.inside' : 'journal.window.archive.next.first'];
    },
    keep_originals: () => ['journal.window.archive.next.keep'],
    plug_in: plugBack,
    plug_in_place: plugBack,
    place_failing: needs,
    check_place(now, step) {
      const place = placeOf(now, step.place);
      return place ? ['journal.window.archive.next.check', { place: place.name }] : ['journal.window.archive.next.look'];
    },
    see_files: () => ['journal.window.archive.next.files'],
    // "it" is what the reason before it was about, so that has to be what's on
    // its way. Otherwise what's left is time, and the original isn't to go
    // meanwhile, nor afterwards with one drive.
    wait: (now) => (isMoving(now) ? ['journal.window.archive.next.key.moving'] : isLost(now) ? [count(now.reason.count) === 1 ? 'journal.window.archive.next.again.way.one' : 'journal.window.archive.next.again.way'] : isBack(now) && !count(now.waiting && now.waiting.count) ? ['journal.window.archive.next.stay'] : [ABSENT.includes(why(now)[0]) ? 'journal.window.archive.next.wait' : 'journal.window.archive.next.keep']),
    add_drive: () => ['journal.window.archive.next.add'],
    renew_failed: () => ['journal.window.archive.next.key.see'],
    newer_key: () => ['journal.window.archive.next.key.see'],
    taken_over: () => ['journal.window.archive.next.key.see'],
    take_in: () => ['journal.window.archive.next.key.see'], // bringing in what's on a drive has stopped
    bring_in_again(now, step) {
      const bundle = bundleName(now, step.bundle);
      return bundle ? ['journal.window.archive.next.again', { bundle }] : ['journal.window.archive.next.again.unnamed'];
    },
    remove_lost: () => ['journal.window.archive.next.remove'],
    remove_damaged: () => ['journal.window.archive.next.remove.damaged'],
    unread_files(now, step) {
      const bundle = bundleName(now, step.bundle);
      return bundle ? ['journal.window.archive.next.missing', { bundle }] : ['journal.window.archive.next.look'];
    },
    plug_in_source(now, step) {
      if (step.source) return ['journal.window.archive.next.plug.source', { source: step.source }];
      return needs(now, step);
    },
    make_room(now, step) {
      const first = waits(now).first;
      const on = step.on || (first.why === 'make_room' && first.on);
      if (on === 'journal') return ['journal.window.archive.next.room.journal'];
      const place = on && placeOf(now, on);
      return place ? ['journal.window.archive.next.room', { place: place.name }] : ['journal.window.archive.next.look'];
    },
    missing_part: needs,
    password: needs,
    unknown_lock: needs,
    unread_zips: needs,
    locked_with_others: needs,
    closed_folders: needs,
    source_changed: needs,
    nothing_saved: needs,
    failed: needs,
  };

  function next(now) {
    const step = now.next || {};
    return Object.hasOwn(NEXT, step.do) ? NEXT[step.do](now, step) : ['journal.window.archive.next.look'];
  }

  // Where that step is done: a page, and the drive or bundle it's about. What
  // nobody has told about leads to where it's all kept.
  function to(now) {
    const step = now.next || {};
    const reason = now.reason || {};
    if (step.do === 'test_key') return isUnconfirmed(now) ? { url: BACKUP } : { page: 'key' };
    if (step.do === 'bring_in') return { page: 'bring' };
    if (step.do === 'add_drive') return { page: count(reason.count) ? 'lost' : 'setup' };
    if (['bring_in_again', 'remove_lost'].includes(step.do) || (step.do === 'wait' && isLost(now))) return { page: 'lost' };
    if (step.do === 'see_files' && (step.bundle || reason.bundle)) return { page: 'bundle', id: step.bundle || reason.bundle };
    const about = ['renew_failed', 'newer_key', 'taken_over', 'take_in'].includes(step.do) || (step.do === 'wait' && isMoving(now));
    const place = (about || ['check_place', 'plug_in', 'plug_in_place'].includes(step.do)) && placeOf(now, step.place || reason.place);
    if (place && !step.bundle) return { page: 'drive', id: place.place };
    if (step.bundle && Object.hasOwn(NEXT, step.do)) return { page: 'bundle', id: step.bundle };
    return { page: 'kept' };
  }

  const WAITS = {
    unread_files: 'journal.window.archive.way.unread',
    plug_in_source: 'journal.window.archive.way.source.gone',
    plug_in_place: 'journal.window.archive.way.place',
    place_failing: 'journal.window.archive.way.failing',
    make_room: 'journal.window.archive.way.room',
    missing_part: 'journal.window.archive.way.part',
    password: 'journal.window.archive.way.password',
    unknown_lock: 'journal.window.archive.way.lock',
    unread_zips: 'journal.window.archive.way.zips',
    locked_with_others: 'journal.window.archive.way.among',
    closed_folders: 'journal.window.archive.way.folders',
    source_changed: 'journal.window.archive.way.changed',
    nothing_saved: 'journal.window.archive.way.nothing',
    failed: 'journal.window.archive.way.failed',
  };

  // Something that's being taken out and can't go on without the owner. It never
  // changes the stars, so it has a line of its own.
  function out(now) {
    const it = now.out;
    if (!it || !it.id) return null;
    const says = (words) => ({ out: it.id, tone: 'needs', words });
    const name = it.name || '';
    if (!name) return says(['journal.window.archive.way.out.nameless']);
    const place = it.place_name || (placeOf(now, it.place) || {}).name;
    if (it.why === 'plug_in_place' && place) return says(['journal.window.archive.way.out.plug', { name, place }]);
    if (it.why === 'plug_in_target' && it.target && !it.there) return says(['journal.window.archive.way.out.plug', { name, place: it.target }]);
    if (it.why === 'make_room') return says(it.free_up ? ['journal.window.archive.way.out.room', { name, size: size(it.free_up) }] : ['journal.window.archive.way.out.room.some', { name }]);
    return says(['journal.window.archive.way.out', { name }]);
  }

  // What is on its way in has its own line, because the stars don't count it
  // yet. Null when there is nothing. What is in and too new to count has no line:
  // it is as safe as the drive it is on, and its own page says from when it counts.
  function way(now) {
    const { mine, coming, first, ...left } = waits(now);
    if (!mine && !coming) return null;
    const bundle = first.name || '';
    const bytes = left.bytes ? size(left.bytes) : '';
    if (mine) {
      // The first one is what the line is about, also while others come in.
      const to = mine === 1 && first.id ? { bundle: first.id } : {};
      const code = first.why;
      const source = now.next && now.next.do === code && now.next.source;
      if (mine === 1 && bundle && source) return { ...to, tone: 'needs', words: ['journal.window.archive.way.source', { bundle, source }] };
      const known = mine === 1 && bundle && Object.hasOwn(WAITS, code);
      return { ...to, tone: 'needs', words: known ? [WAITS[code], { bundle }] : ['journal.window.archive.way.needs', { count: mine }] };
    }
    // The one that is named is the oldest, which may be in by now.
    const many = coming > 1 || !bundle || first.place_has_it === true;
    const to = coming === 1 && first.id && first.place_has_it !== true ? { bundle: first.id } : {};
    if (!bytes) return { ...to, tone: '', words: many ? ['journal.window.archive.way.coming.many', { count: coming }] : ['journal.window.archive.way.coming', { bundle }] };
    return { ...to, tone: '', words: many ? ['journal.window.archive.way.coming.many.size', { count: coming, size: bytes }] : ['journal.window.archive.way.coming.size', { bundle, size: bytes }] };
  }

  const KINDS = ['fresh', 'amber', 'red', 'writing', 'unreadable'];

  // One part for each place. Its pieces are shares of everything in the
  // archive, and never add up to more than all of it.
  function bar(now) {
    const all = count(now.bar && now.bar.of);
    // Without a drive it's an empty one, so that it never looks full.
    if (!parts(now).length) return [{ place: '', pieces: [] }];
    return parts(now).map((part) => {
      let room = 1;
      const pieces = [];
      for (const kind of KINDS) {
        const share = all ? Math.min(room, count(part[kind]) / all) : 0;
        room -= share;
        if (share > 0) pieces.push({ kind, share });
      }
      return { place: part.place, pieces };
    });
  }

  const moving = (now) => Boolean(now && (parts(now).some((part) => count(part.writing))
    || waits(now).coming));

  // Arguments as the catalog takes them: a count picks the word form, and its
  // written form is a string beside it.
  function say([id, args = {}], { whole = false } = {}) {
    const given = [];
    for (const [name, value] of Object.entries(args)) {
      if (name === 'count') {
        given.push(['count_quantity', global.JournalI18n.cardinalQuantity(value)],
          ['count', value.toLocaleString(global.JournalI18n.formatLocale)]);
      } else {
        given.push([name, whole || name === 'day' || name === 'size' ? String(value) : short(value)]);
      }
    }
    return global.JournalI18n.render(id, given);
  }

  // How many, for someone who can't see them. None yet, and none right now,
  // are two different things.
  function spoken(now) {
    if (now.stars === undefined || (now.reason && now.reason.code === 'key_untested')) {
      return global.JournalI18n.render('journal.window.archive.stars.yet');
    }
    if (!now.stars) return global.JournalI18n.render('journal.window.archive.stars.none');
    return global.JournalI18n.render('journal.window.archive.stars.of', [['count', String(now.stars)]]);
  }

  const api = { STARS, KINDS, short, size, day, dayKey, parts, waits, behind, newer, ahead, nameOf, why, next, to, out, way, bar, moving, say, spoken };
  if (typeof module !== 'undefined' && module.exports) module.exports = api;
  global.SolArchiveStars = api;
})(typeof window !== 'undefined' ? window : globalThis);
