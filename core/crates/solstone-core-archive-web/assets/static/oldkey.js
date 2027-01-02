// SPDX-License-Identifier: AGPL-3.0-only
// Copyright (c) 2026 sol pbc

// The recovery key was changed. Every drive has its own copy of the file that
// the key opens, so one that hasn't been there since only knows the key from
// before. Nothing else on it has to change.
(function (global) {
  'use strict';

  const { API, esc, text } = global.SolArchiveLook;
  const stars = () => global.SolArchiveStars;
  const line = ([id, args = {}]) => `<p>${text(id, Object.entries(args))}</p>`;
  const KNOWN = ['place_full', 'place_failing'];

  // One sentence for each drive that still needs a key from before. What's
  // already said beside the stars isn't said twice.
  function notes(now, id) {
    const said = now && now.archive === 'on' ? JSON.stringify(stars().why(now)) : '';
    return stars().behind(now || {}).filter((one) => (!id || one.place === id) && JSON.stringify(one.words) !== said).map((one) => line(one.words)).join('');
  }
  const shut = (one) => line(['journal.window.archive.old.newer', { place: stars().nameOf(one) }]);
  const card = (inside) => (inside ? `<div class="archive-card archive-card--note">${inside}</div>` : '');

  // On the drive's own page: the same sentence, and what the owner can do when
  // the journal couldn't give it the new key, or has an older one itself.
  function about(drive, now, asked) {
    if (drive.taken_over && drive.state !== 'lost') return card(`${line(['journal.window.archive.join.taken', { place: stars().nameOf(drive) }])}
      <div class="archive-actions"><a class="archive-button" href="/app/archive/?page=setup" data-archive-page="setup">${text('journal.window.archive.join.taken.go')}</a></div>`);
    const key = drive.state !== 'lost' && drive.key;
    if (key && key.is === 'newer') {
      return card(`${shut(drive)}
        <div class="archive-actions"><a class="archive-button archive-button--main" href="/app/archive/?page=setup" data-archive-page="setup">${text('journal.window.archive.join.newer.go')}</a><a class="archive-button" href="${API}key/instructions" download>${text('journal.window.archive.key.keep.save')}</a></div>`);
    }
    const failed = key && key.is === 'earlier' && !key.waits_for && !(key.opens && key.code === 'damaged') && key.code;
    return card(`${notes(now, drive.id)}${key && key.others ? line(['journal.window.archive.join.others']) : ''}${!failed ? '' : `${key.opens ? '' : KNOWN.includes(key.code) ? line(['journal.window.archive.old.failed'])
      : `${line(['journal.window.archive.bundle.last.other'])}<p class="archive-code">${esc(key.code)}</p>`}
      ${asked ? `<p role="status">${text('journal.window.archive.bundle.asked')}</p>`
        : `<div class="archive-actions"><button type="button" class="archive-button archive-button--main" data-drive="try_again">${text('journal.window.archive.setup.again')}</button></div>`}`}`);
  }

  // While it's off, a drive that this journal can't open is named here too.
  const all = (now) => `${stars().newer(now).map(shut).join('')}${notes(now)}`;
  global.SolArchiveOldKey = { about, notes, all, card: (now) => card(notes(now)), allCard: (now) => card(all(now)) };
})(typeof window !== 'undefined' ? window : globalThis);
