// SPDX-License-Identifier: AGPL-3.0-only
// Copyright (c) 2026 sol pbc

// What the list, the search and the pages inside a bundle have in common: a
// list that grows at its end, why something can't be looked at yet, where a file
// is, and the words that were found. Everything here only reads.
(function (global) {
  'use strict';

  const API = '/app/archive/api/';
  // The journal is making a bundle ready. That takes a moment, or minutes.
  const SOON_MS = 3000;
  const LATER_MS = 30000;
  const SHOWN_NAMES = 5;

  const esc = (value) => global.AppServices.escapeHtml(value);
  const text = (id, args) => global.JournalI18n.renderHtml(id, args);
  const plain = (id, args) => global.JournalI18n.render(id, args);
  const icon = (name) => `<span class="archive-icon" aria-hidden="true">${global.ConveyIcons.svg(name)}</span>`;
  const size = (bytes) => global.SolArchiveStars.size(bytes);
  const number = (value) => value.toLocaleString(global.JournalI18n.formatLocale);
  const counted = (value, more = []) => [['count_quantity', global.JournalI18n.cardinalQuantity(value)], ['count', number(value)], ...more];
  const list = (value) => (Array.isArray(value) ? value : []);
  const many = (value) => Number(value) || 0;
  const codeOf = (error) => (error && ((error.payload && error.payload.reason_code) || error.reasonCode)) || '';
  const nameless = () => plain('journal.window.archive.bundle.nameless');
  const head = (title, line = '') => `<h1 class="page-title" tabindex="-1">${title}</h1>${line ? `<p class="archive-lede">${line}</p>` : ''}`;

  // A time without a zone is a day where the file was made, not on the journal's clock.
  const day = (value) => global.SolArchiveStars.day(/(Z|[+-]\d\d:?\d\d)$/.test(value) ? value : String(value).slice(0, 10));

  const ICONS = { photo: 'image', video: 'film', audio: 'audio-lines', document: 'file-text', mail: 'mailbox', bundle: 'folder-archive', other: 'file' };
  const GROUPS = {
    photo: 'journal.window.archive.bundle.group.photo',
    video: 'journal.window.archive.bundle.group.video',
    audio: 'journal.window.archive.bundle.group.audio',
    document: 'journal.window.archive.bundle.group.document',
    mail: 'journal.window.archive.bundle.group.mail',
    bundle: 'journal.window.archive.bundle.group.bundle',
    other: 'journal.window.archive.bundle.group.other',
  };
  const group = (one) => text(GROUPS[one.kind] || GROUPS.other, counted(many(one.files)));

  // How much two bundles share, or up to that much.
  const SHARES = ['journal.window.archive.twice.files', 'journal.window.archive.twice.files.most'];
  const shares = (one) => text(SHARES[one.at_most ? 1 : 0], counted(many(one.files), [['size', size(many(one.bytes))]]));

  // ── addresses ──
  const OWN = '/app/archive/?';
  const at = (bundle, more = {}) => OWN + new URLSearchParams({ bundle, ...more });
  const linkTo = (url, label, more = '') => `<a class="archive-link" href="${esc(url)}" data-archive-look${more}>${label}</a>`;
  const folderAt = (bundle, open = '') => at(bundle, { in: open });
  const fileAt = (bundle, file) => at(bundle, { file });

  // ── where a file is ──
  // Each step of a path is inside one container, and holds the folders in it.
  const steps = (path) => list(path).flatMap((part) => String(part).split('/')).filter(Boolean);
  const nameIn = (path) => steps(path).at(-1) || '';

  // ── where a folder is on the computer ──
  // Only on Windows does a path start with a letter or two backslashes.
  // Anywhere else a backslash is part of a name.
  const between = (path) => (/^([a-z]:|\\\\)/i.test(String(path)) ? '\\' : '/');
  const lastOf = (path) => String(path).split(between(path)).filter(Boolean).at(-1) || '';
  const inFolder = (folder) => { const end = between(folder); return String(folder).endsWith(end) ? String(folder) : `${folder}${end}`; };
  const isUnder = (path, folder) => path === folder || String(path).startsWith(inFolder(folder));

  // Words with markup in them: each part goes where its stand-in is, in any language.
  const STANDS = ['\ue000', '\ue001'];
  const around = (words, parts) => parts.reduce((html, part, n) => html.replace(STANDS[n], () => part), words);
  // The arrow is only to look at. The spaces keep the names apart for a screen reader.
  const STEP = ' <span class="archive-step" aria-hidden="true">›</span> ';
  const where = (names) => names.map((name) => `<span class="archive-path">${esc(name)}</span>`).join(STEP);

  // ── a small picture ──
  // It's asked for as it comes into view. One that can't be shown leaves the name.
  function picture(bundle, file, kind, seen) {
    if (!seen) return icon(ICONS[kind] || ICONS.other);
    return `<span class="archive-thumb"><img src="${API}bundles/${encodeURIComponent(bundle)}/files/${Number(file)}/preview" alt="" loading="lazy" decoding="async" data-archive-picture></span>`;
  }

  // ── why there is nothing to look at ──
  const NOT_YET = {
    getting_ready: 'journal.window.archive.look.ready',
    no_room: 'journal.window.archive.look.room',
    not_now: 'journal.window.archive.look.now',
    damaged: 'journal.window.archive.look.damaged',
    not_saved_yet: 'journal.window.archive.look.yet',
  };
  const isWait = (code) => Object.hasOwn(NOT_YET, code);
  const waits = ({ code, free_up: bytes }) => text(NOT_YET[code], code === 'no_room' ? [['size', size(many(bytes))]] : undefined);

  const NOT_SEARCHED = {
    getting_ready: 'journal.window.archive.search.ready',
    no_room: 'journal.window.archive.search.room',
    damaged: 'journal.window.archive.search.damaged',
    not_now: 'journal.window.archive.search.now',
  };
  function named(ids, names) {
    const all = ids.map((id) => (names && names[id]) || nameless());
    const shown = all.length > SHOWN_NAMES + 1 ? all.slice(0, SHOWN_NAMES) : all;
    return global.JournalI18n.list([...shown, ...(shown.length < all.length ? [plain('journal.window.archive.search.others', counted(all.length - shown.length))] : [])]);
  }
  // Each reason once, with the bundles it's about. What is missing may be what
  // the owner is after, so this is said beside hits and beside none.
  function unsearched(answer) {
    const by = new Map();
    for (const one of list(answer && answer.not_searched)) {
      const why = Object.hasOwn(NOT_SEARCHED, one.why) ? one.why : 'not_now';
      by.set(why, [...(by.get(why) || []), one]);
    }
    return [...by].map(([why, all]) => text(NOT_SEARCHED[why], [
      ['names', named(all.map((one) => one.bundle), answer.names)],
      ...(why === 'no_room' ? [['size', size(Math.max(...all.map((one) => many(one.free_up))))]] : []),
    ]));
  }
  // A folder that couldn't be opened. Nobody knows what's in it.
  const shut = (one) => (one.problem === 'systems_own' ? 'journal.window.archive.inside.system' : 'journal.window.archive.inside.closed');
  const readies = (answer) => list(answer && answer.not_searched).some((one) => one.why === 'getting_ready');

  // ── a list that grows at its end ──
  // `url(after, limit)` asks for a part of it and `rows(answer)` takes them out.
  // It lives as long as its entry in the history, so a way back finds it as it
  // was. An answer changes only the list that asked for it.
  function feed(ctx, { url, rows, key = (row) => row.id, page }) {
    const own = { rows: [], answer: null, names: {}, next: null, wait: null, error: null, missing: false, more: '', reading: false, askAt: 0, pause: SOON_MS, changed() {} };
    let turn = 0;

    // Each answer names only the bundles in its own rows.
    function named(answer) {
      Object.assign(own.names, answer && answer.names);
      return { ...answer, names: own.names };
    }
    function failed(error) {
      const code = codeOf(error);
      if (isWait(code)) own.wait = { code, free_up: error.payload && error.payload.free_up };
      else if (error && error.status === 404) own.missing = true;
      else own.error = error || new Error('no answer');
    }
    // What is being made ready is asked about less and less often.
    function later(answer) {
      const waiting = (own.wait && own.wait.code === 'getting_ready') || readies(answer);
      own.askAt = waiting ? Date.now() + own.pause : 0;
      own.pause = waiting ? Math.min(LATER_MS, own.pause * 2) : SOON_MS;
    }

    own.start = async () => {
      const mine = ++turn;
      own.reading = true;
      own.askAt = 0;
      try {
        // As far as it's open by now, so that nothing that was shown goes.
        const open = own.rows.length;
        const limit = Math.max(page, Math.min(1000, open));
        const answer = await ctx.read(url(0, limit), { fresh: true });
        if (mine !== turn) return;
        const known = new Set(own.rows.map(key));
        const found = rows(answer);
        // What is found later joins at the end, under what the owner may be reading.
        // More of it may have been opened meanwhile, and then it goes on from there.
        const grown = own.rows.length > Math.max(open, limit);
        const next = own.rows.length > limit ? own.next : (answer && answer.next) || null;
        own.rows = own.answer ? [...own.rows, ...found.filter((row) => !known.has(key(row)))] : found;
        Object.assign(own, { answer: named(answer), next, wait: null, error: null, missing: false });
        later(answer);
        // It didn't reach as far as what's open now, so it's asked once more.
        if (grown) own.askAt = Date.now();
      } catch (error) {
        if (mine !== turn) return;
        if (!own.answer) { Object.assign(own, { wait: null, error: null, missing: false }); failed(error); }
        later(own.answer);
      }
      own.reading = false;
      own.changed();
    };

    own.grow = async () => {
      if (!own.next || own.more === 'reading') return;
      const mine = turn;
      own.more = 'reading';
      own.changed();
      try {
        const answer = await ctx.read(url(own.next, page), { fresh: true });
        const known = new Set(own.rows.map(key));
        if (mine === turn) {
          own.rows = [...own.rows, ...rows(answer).filter((row) => !known.has(key(row)))];
          own.next = (answer && answer.next) || null;
          own.answer = named({ ...own.answer, names: answer && answer.names });
        }
        own.more = '';
      } catch {
        own.more = 'failed';
      }
      own.changed();
    };

    own.again = () => { Object.assign(own, { wait: null, error: null, missing: false }); own.changed(); return own.start(); };
    own.tick = () => { if (own.askAt && !own.reading && own.more !== 'reading' && Date.now() >= own.askAt) own.start(); };
    own.start();
    return own;
  }

  const moreButton = (own, name) => (own.next ? `<div class="archive-actions"><button type="button" class="archive-button" data-archive-more="${name}"${own.more === 'reading' ? ' aria-busy="true"' : ''}>${text('journal.window.archive.bring.more')}</button></div>` : '')
    + (own.more === 'failed' ? `<p class="archive-note" role="alert">${text('journal.window.archive.bring.more.failed')}</p>` : '');

  // ── the words that were found ──
  // By the journal's own rules: case and accents don't count, every word is a
  // whole one, and only the last can be the beginning of a longer one. In these
  // scripts there are no spaces, and each character is a word.
  const ALONE = /[\u0e00-\u0eff\u1000-\u109f\ua9e0-\ua9ff\uaa60-\uaa7f\u1780-\u17ff\u3005-\u3007\u3040-\u30ff\u31f0-\u31ff\u3400-\u4dbf\u4e00-\u9fff\uf900-\ufaff\uff66-\uff9f\u{1b000}-\u{1b16f}\u{20000}-\u{3ffff}]/u;
  const LETTER = /[\p{Alphabetic}\p{N}]/u;
  // Never ends a word, and is none by itself: marks, joiners, a soft hyphen, and
  // the vowel and end of a Korean syllable that is written in its parts.
  const BELONGS = /[\p{M}\u1160-\u11ff\u00ad\u200c\u200d\u2060\uff9e\uff9f]/u;
  const SILENT = /[\u00ad\u200c\u200d\u2060]/g;
  const POINTS = /[\u0591-\u05c7\u0610-\u061a\u0640\u064b-\u065f\u0670\u06d6-\u06ed\ufe00-\ufe0f\u{e0100}-\u{e01ef}]/gu;
  const ACCENTS = /[\u0300-\u036f\u1ab0-\u1aff\u1dc0-\u1dff\u20d0-\u20ff]/g;
  const SAME = { ß: 'ss', æ: 'ae', œ: 'oe', ø: 'o', đ: 'd', ð: 'd', ł: 'l', ı: 'i', ς: 'σ' };

  function fold(letter) {
    let folded = letter.replace(SILENT, '').normalize('NFKD').toLowerCase().replace(POINTS, '');
    if (/^[\x00-\x7f\u00aa-\u02af\u0370-\u03ff\u1e00-\u1fff]/.test(folded)) folded = folded.replace(ACCENTS, '');
    return folded.replace(/^е\u0308/, 'е').replace(/[ßæœøđðłıς]/g, (one) => SAME[one]).normalize('NFC');
  }

  function wordsOf(line) {
    const words = [];
    let open = null;
    let last = null;
    let at = 0;
    for (const letter of String(line)) {
      const from = at;
      at += letter.length;
      if (last && BELONGS.test(letter)) { last.as += letter; last.to = at; continue; }
      if (!LETTER.test(letter)) { open = null; last = null; continue; }
      const alone = ALONE.test(letter);
      if (!open || alone) words.push(open = []);
      open.push(last = { as: letter, from, to: at });
      if (alone) open = null;
    }
    for (const word of words) for (const one of word) one.key = fold(one.as);
    return words;
  }
  const keyOf = (word) => word.map((letter) => letter.key).join('');
  const starts = (key) => Array.from(key).length > 2 || /^[가-힣]/.test(key);

  // Where a typed word ends in one of the line, or nothing when it isn't there.
  function ends(word, key, open) {
    if (!word) return 0;
    if (keyOf(word) === key) return word.at(-1).to;
    if (!open || ALONE.test(key) || !starts(key) || !keyOf(word).startsWith(key)) return 0;
    let so = '';
    return word.find((letter) => { so += letter.key; return so.length >= key.length; }).to;
  }

  function mark(line, typed) {
    const words = wordsOf(line);
    const parts = String(typed).split(/\s+/).map((part) => wordsOf(part).map(keyOf)).filter((part) => part.length);
    const openEnded = /[\p{Alphabetic}\p{N}\p{M}]$/u.test(typed);
    const found = [];
    parts.forEach((part, n) => {
      words.forEach((_, first) => {
        let end = 0;
        const all = part.every((key, k) => {
          end = ends(words[first + k], key, openEnded && n === parts.length - 1 && k === part.length - 1);
          return end > 0;
        });
        if (all) found.push([words[first][0].from, end]);
      });
    });
    let out = '';
    let done = 0;
    for (const [from, to] of found.sort((a, b) => a[0] - b[0] || b[1] - a[1])) {
      if (to <= done) continue;
      const start = Math.max(from, done);
      out += `${esc(line.slice(done, start))}<mark>${esc(line.slice(start, to))}</mark>`;
      done = to;
    }
    return out + esc(line.slice(done));
  }

  // ── drawing ──
  // Each part of a page is drawn apart, and only when it changed. A control that
  // is drawn again keeps the focus. From one that's gone it goes to the title.
  const HOLDS = ['data-archive-row', 'data-archive-more', 'data-list-show', 'data-list-pick', 'data-list-again', 'data-inside', 'data-drive', 'data-bundle', 'data-out', 'data-take', 'data-take-open', 'data-lost', 'data-off', 'href', 'id', 'tabindex'];
  function canvas(box) {
    const drawn = new Map();
    const zone = (name) => box.querySelector(`[data-zone="${name}"]`);
    function hold(within) {
      const on = box.ownerDocument.activeElement;
      if (!on || on === within || !within.contains(on)) return () => {};
      const held = HOLDS.find((name) => on.hasAttribute(name));
      const value = held ? on.getAttribute(held) : '';
      return () => {
        const next = held && within.querySelector(`[${held}="${global.CSS.escape(value)}"]`);
        (next || box.querySelector('.page-title'))?.focus({ preventScroll: true });
      };
    }
    return {
      zone,
      put(name, html) {
        if (drawn.get(name) === html) return false;
        const at = zone(name);
        const back = hold(at);
        drawn.set(name, html);
        at.innerHTML = html;
        back();
        return true;
      },
      // A list keeps the rows it has: what changed is drawn in its own row, and
      // what is new comes after them.
      rows(name, all) {
        const at = zone(name);
        const before = drawn.get(name) || [];
        const same = before.length <= all.length && before.every((one, n) => one.key === all[n].key);
        if (!same) {
          const back = hold(at);
          at.innerHTML = all.map(({ key, html }) => `<li data-key="${esc(key)}">${html}</li>`).join('');
          back();
        } else {
          before.forEach((one, n) => {
            if (one.html === all[n].html) return;
            const row = at.children[n];
            const back = hold(row);
            row.innerHTML = all[n].html;
            back();
          });
          if (all.length > before.length) {
            at.insertAdjacentHTML('beforeend', all.slice(before.length).map(({ key, html }) => `<li data-key="${esc(key)}">${html}</li>`).join(''));
          }
        }
        drawn.set(name, all);
      },
      forget() { drawn.clear(); },
    };
  }

  global.SolArchiveLook = {
    API, SOON_MS, LATER_MS, esc, text, plain, icon, size, number, counted, list, many, codeOf, nameless, head, day, group, shares,
    at, linkTo, STANDS, around, folderAt, fileAt, steps, nameIn, lastOf, inFolder, isUnder, STEP, where, picture, isWait, waits, named, unsearched, shut, readies, feed, moreButton, mark, canvas,
  };
})(typeof window !== 'undefined' ? window : globalThis);
