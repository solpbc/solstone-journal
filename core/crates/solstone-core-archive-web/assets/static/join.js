// SPDX-License-Identifier: AGPL-3.0-only
// Copyright (c) 2026 sol pbc

// A drive that has an archive on it already that this journal doesn't know. The
// owner types its recovery key once, unless the journal's own opens it, and the
// journal learns what's on it. The key is in the field and in the one request that
// tries it, and nowhere else: not in what the shell keeps of a change, so this
// doesn't go through the helper that the other changes go through.
(function (global) {
  'use strict';

  const text = (id, args) => global.JournalI18n.renderHtml(id, args);
  const plain = (id, args) => global.JournalI18n.render(id, args);
  const line = (id, args) => `<p>${text(id, args)}</p>`;
  const icon = (name) => `<span class="archive-icon" aria-hidden="true">${global.ConveyIcons.svg(name)}</span>`;
  const head = (title, words) => `<h1 class="page-title" tabindex="-1">${title}</h1>${words ? `<p class="archive-lede">${words}</p>` : ''}`;
  const nameless = () => plain('journal.window.archive.setup.nameless');
  const placed = (one) => [['place', (one && one.name) || nameless()]];

  const SAME = 'same_key';
  const NEWER = 'newer_key';
  const has = (drive) => Boolean(drive) && [SAME, NEWER, 'other'].includes(drive.archive) && !drive.refused;
  // One that can be used once its key was typed.
  const locked = (drive) => has(drive) && drive.archive !== SAME;
  const bare = (now) => Boolean(now && now.key && now.key.state === 'none');
  // One that was made and never confirmed is a key all the same.
  const unconfirmed = (now) => bare(now) && now.key.unconfirmed === true;
  // Without a key of its own, the journal takes the one that's typed.
  const takes = (now) => bare(now) && !unconfirmed(now);
  // The other journal has it now, so a backup of that one is no way to get it back.
  const had = (now) => Boolean(now && now.taken_over && now.taken_over.length);
  // Drives with bundles that aren't all in yet, also when that stopped.
  const unread = (now) => (now && now.unread) || [];
  // And those with something on them that no list or key of this journal covers.
  // Without a place, it's whether there is any.
  const lacks = (now, place) => [...unread(now), ...((now && now.unlisted) || [])].some((one) => !place || one.place === place);
  const taken = (now, place) => had(now) && now.taken_over.some((one) => one.place === place);

  // The journal never locks a drive with a key that's older than the drive's. Its
  // own has to change first, or is typed too when that can't be told.
  const changes = (drive) => drive.own === 'change' || drive.archive === NEWER;
  const both = (drive) => drive.own === 'type';

  // ── the better way, when there's a backup ──
  // How to get there from a journal that's set up already.
  const BESIDE = ['solstone journal config journal ~/journal-restored --switch --yes', 'solstone journal open'];
  const backup = (title, words) => `<div class="archive-card"><h2>${text(title)}</h2>${line(words)}
      <details class="archive-how"><summary>${text('journal.window.archive.join.backup.how')}</summary>
        ${line('journal.window.archive.join.backup.needs')}${line('journal.window.archive.join.backup.safe')}
        <ul>
          <li>${text('journal.window.archive.join.backup.app')}</li>
          <li>${text('journal.window.archive.join.backup.linux')} ${BESIDE.map((one) => `<code>${one}</code>`).join('')}</li>
        </ul>
        ${line('journal.window.archive.join.backup.then')}</details></div>`;

  // A journal that takes its drive back doesn't remove what was removed here before.
  const again = (now) => (had(now) ? line('journal.window.archive.join.again') : '');

  // ── in the list of drives ──
  const row = (drive) => (drive.archive === SAME ? 'journal.window.archive.join.row.same' : drive.archive === NEWER ? 'journal.window.archive.join.row.newer'
    : changes(drive) ? 'journal.window.archive.join.row.taken' : 'journal.window.archive.join.row');
  // No key to ask for, so what it means is said before the button all the same.
  const card = (drive, now) => (locked(drive) ? '' : `<div class="archive-card">${line('journal.window.archive.join.same')}${line('journal.window.archive.join.old')}${again(now)}</div>`);

  // ── the key ──
  const NEEDED = 'journal.window.archive.join.both.needed';
  // What the owner agrees to stands between the field and the button.
  function before(drive, now) {
    if (!takes(now)) return `${line('journal.window.archive.join.key.what')}${line('journal.window.archive.join.then')}${again(now)}`;
    return `${line('journal.window.archive.join.own')}
      <p><a class="archive-link archive-link--own" href="/app/backup/">${text('journal.window.archive.join.own.make')}</a></p>${line('journal.window.archive.join.old')}${again(now)}`;
  }

  const show = () => `<label class="archive-key-show"><input type="checkbox" data-join-show>${text('journal.window.archive.key.show')}</label>`;
  const field = (id, label) => `<div class="archive-key-fields">${global.SolArchiveKey.field(id, text(label), 4)}</div>`;
  // The second field stands under what it's for.
  const second = () => `${line('journal.window.archive.join.both')}${field('archive-join-own', 'journal.window.archive.join.key.own')}${show()}
      <details class="archive-how"><summary>${text('journal.window.archive.join.both.lost')}</summary>${line('journal.window.archive.join.both.lost.how')}
        <p><a class="archive-link archive-link--own" href="/app/backup/">${text('journal.window.archive.join.change.go')}</a></p></details>`;
  const form = (drive, now, note) => `<form class="archive-card" data-join-form${takes(now) ? ' data-join-owns' : ''} autocomplete="off">
      ${field('archive-join-key', 'journal.window.archive.join.key')}${both(drive) ? '' : show()}
      ${before(drive, now)}${both(drive) ? second() : ''}
      <p class="archive-key-say" id="archive-key-say" role="alert">${note ? text(note) : ''}</p>
      <div class="archive-actions"><button type="submit" class="archive-button archive-button--main">${text('journal.window.archive.join.go')}</button>${another()}</div></form>`;
  const another = () => `<button type="button" class="archive-button" data-setup="back">${text('journal.window.archive.setup.another')}</button>`;

  // Nothing is typed for a drive with a newer key than the journal's. With a
  // backup, that is the way: the key can't be changed here once it was changed
  // there. When another journal took the drive over, this one's backup has no
  // newer key.
  function ways(drive) {
    const own = drive.archive === NEWER;
    return `${head(text('journal.window.archive.join.title', placed(drive)), text(own ? 'journal.window.archive.join.lede.newer' : 'journal.window.archive.join.lede.taken'))}
    ${own ? backup('journal.window.archive.join.newer.backup.title', 'journal.window.archive.join.newer.backup') : ''}
    <div class="archive-card">${own ? `<h2>${text('journal.window.archive.join.change.title')}</h2>` : ''}${line('journal.window.archive.join.change')}
      <div class="archive-actions"><a class="archive-button" href="/app/backup/">${text('journal.window.archive.join.change.go')}</a></div></div>
    <div class="archive-actions">${another()}</div>`;
  }
  // `own` when the journal has asked for its own key too, and `other` when what the
  // page had said of the key wasn't so.
  const ask = (drive, now, own, other) => (changes(drive) ? ways(drive) : `${head(text('journal.window.archive.join.title', placed(drive)), text('journal.window.archive.join.lede'))}
    ${had(now) ? '' : backup('journal.window.archive.join.backup.title', 'journal.window.archive.join.backup')}${form(own ? { ...drive, own: 'type' } : drive, now, other ? 'journal.window.archive.key.other' : own && NEEDED)}`);

  // ── while it goes on ──
  const STEPS = [
    ['reading', 'journal.window.archive.join.step.read', 'journal.window.archive.join.step.read.done'],
    ['adding', 'journal.window.archive.join.step.add', 'journal.window.archive.join.step.add.done'],
  ];
  // What it waits for. It goes on by itself once that's there.
  function waits(job) {
    const words = job.waits === 'drive' ? text('journal.window.archive.join.waits', placed(job))
      : job.waits !== 'room' ? '' : Number(job.free_up) ? text('journal.window.archive.join.waits.room', [['size', global.SolArchiveStars.size(job.free_up)]]) : text('journal.window.archive.join.waits.room.some');
    return words && `<p role="status">${words}</p>`;
  }
  // How much of it was read, where the journal can tell.
  function far(job, tag = 'p') {
    const of = Number(job && job.of) || 0;
    return of ? `<${tag}>${text('journal.window.archive.join.far', [['percent', String(Math.floor((100 * Math.min(of, Number(job.done) || 0)) / of))]])}</${tag}>` : '';
  }
  function steps(job) {
    const on = job && job.state === 'done' ? STEPS.length : Math.max(0, STEPS.findIndex(([step]) => step === (job && job.step)));
    return `${waits(job || {})}<ol class="archive-steps">${STEPS.map(([, doing, did], n) => `<li class="is-${n < on ? 'ok' : 'waits'}">${n < on ? icon('circle-check') : '<i class="archive-step-waits" aria-hidden="true"></i>'}<span>${text(n < on ? did : doing)}</span>${n === on ? far(job, 'span') : ''}</li>`).join('')}</ol>`;
  }
  const title = (job) => head(text('journal.window.archive.join.doing', placed(job)), text('journal.window.archive.join.doing.how'));

  // ── when it stopped ──
  const HALTED = {
    place_failing: 'journal.window.archive.join.halted.failing',
    no_room: 'journal.window.archive.join.halted.room',
    place_full: 'journal.window.archive.join.halted.full',
    needs_key: 'journal.window.archive.join.halted.early',
    // These say the same when an empty drive is tried.
    drive_gone: 'journal.window.archive.setup.bad.gone',
    place_gone: 'journal.window.archive.setup.bad.gone',
    key_changing: 'journal.window.archive.setup.bad.key',
  };
  function stopped(code) {
    const known = HALTED[code];
    return `<p>${text(known || 'journal.window.archive.join.halted.other')}</p>${known ? '' : `<p class="archive-code">${global.AppServices.escapeHtml(code || '')}</p>`}${line('journal.window.archive.join.halted.keep')}`;
  }
  const halted = (job) => `${head(text('journal.window.archive.join.halted', placed(job)))}
      <div class="archive-card archive-card--needs" role="status">${stopped(job.code)}</div>
      <div class="archive-actions"><button type="button" class="archive-button archive-button--main" data-setup="again">${text('journal.window.archive.setup.again')}</button>${another()}</div>`;

  // ── trying a key ──
  const REFUSED = {
    wrong_recovery_key: 'journal.window.archive.join.wrong',
    wrong_own_key: 'journal.window.archive.join.wrong.own',
    own_key_needed: NEEDED,
    own_key_first: 'journal.window.archive.join.lede.newer',
    keys_damaged: 'journal.window.archive.join.damaged',
    place_newer_version: 'journal.window.archive.join.version',
    drive_gone: 'journal.window.archive.join.gone',
    drive_quiet: 'journal.window.archive.join.quiet',
    place_gone: 'journal.window.archive.join.gone',
    no_room: 'journal.window.archive.join.room',
  };
  // These aren't about the drive, or don't name it.
  const UNNAMED = ['wrong_own_key', 'own_key_needed', 'own_key_first', 'no_room'];
  // The answers that say nothing was begun.
  const REFUSALS = [400, 403, 404, 409];
  // `named` has the page's own words for what can be wrong with any drive.
  const said = (code, drive, named) => {
    const own = Object.hasOwn(REFUSED, code);
    return plain(own ? REFUSED[code] : Object.hasOwn(named, code) ? named[code] : 'journal.window.archive.key.answer', own && !UNNAMED.includes(code) ? placed(drive) : undefined);
  };

  // `send` tries what was typed, and answers with what to say, or with nothing.
  // Once the question is gone or covered, the press is void: `send` asks for that
  // right before the key would go out. It's also given whether the page said that
  // the key becomes the journal's own, as the owner saw it when they pressed.
  function asker(box, ctx, send) {
    let turn = 0; // goes up with each of them
    let busy = false; // until the press has its answer, whatever became of the question
    const fields = () => [...box.querySelectorAll('[data-join-form] [data-key-part]')];
    const press = () => box.querySelector('[data-join-form] [type="submit"]');
    function say(words) {
      const own = box.querySelector('[data-join-form] #archive-key-say');
      if (own) own.textContent = words;
    }
    // Nothing else is begun meanwhile.
    function hold() {
      if (busy) press()?.setAttribute('aria-busy', 'true');
      else press()?.removeAttribute('aria-busy');
      for (const one of box.querySelectorAll('[data-join-form] [data-setup]')) one.disabled = busy;
    }
    async function go() {
      const typed = fields();
      if (busy || !typed.length) return;
      const none = typed.find((one) => !one.value.trim());
      if (none) { say(plain('journal.window.archive.key.empty')); none.focus(); return; }
      const mine = turn;
      busy = true;
      say('');
      hold();
      let words;
      try { words = await send(typed.map((one) => one.value), () => mine !== turn, Boolean(box.querySelector('[data-join-owns]'))); } finally { busy = false; hold(); }
      if (mine !== turn) {
        // A lock over the same question emptied it. What's typed since is the owner's.
        if (fields()[0] === typed[0] && !typed.some((one) => one.value)) say(plain('journal.window.archive.key.empty'));
        return;
      }
      if (words) say(words);
    }
    // Whatever leaves the question or covers it empties the field.
    function cover() {
      turn += 1;
      for (const one of fields()) one.value = '';
      say('');
    }
    ctx.on(box, 'submit', (event) => { if (event.target.closest('[data-join-form]')) { event.preventDefault(); go(); } });
    ctx.on(box, 'keydown', (event) => {
      if (event.key !== 'Enter' || event.isComposing || !event.target.closest?.('[data-join-form] [data-key-part]')) return;
      event.preventDefault();
      go();
    });
    ctx.on(box, 'change', (event) => { if (event.target.hasAttribute?.('data-join-show')) for (const one of fields()) one.classList.toggle('is-hidden', !event.target.checked); });
    ctx.on(global, 'sol-dashboard-pin-needed', cover);
    ctx.on(global, 'pagehide', cover);
    return { cover, hold };
  }

  global.SolArchiveJoin = { REFUSALS, has, locked, changes, bare, takes, unconfirmed, had, unread, lacks, taken, row, card, ask, title, steps, waits, far, stopped, halted, said, asker };
})(typeof window !== 'undefined' ? window : globalThis);
