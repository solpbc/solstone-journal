// SPDX-License-Identifier: AGPL-3.0-only
// Copyright (c) 2026 sol pbc

// Turning the archive on: the owner picks one drive, and the journal tries it
// with a small file. Once that passes, the archive is on.
(function (global) {
  'use strict';

  const API = '/app/archive/api/';
  const TICK_MS = 2000;
  // A drive can be plugged in while the page is open.
  const LOOK_MS = 10000;
  // A try that says nothing new for this long gets a line about it.
  const LONG_MS = 60000;

  const esc = (value) => global.AppServices.escapeHtml(value);
  const text = (id, args) => global.JournalI18n.renderHtml(id, args);
  const plain = (id, args) => global.JournalI18n.render(id, args);
  const named = (id, drive) => text(id, [['place', nameOf(drive)]]);
  // The disk a computer runs from can have no name but where it is.
  const nameOf = (drive) => (drive && drive.name === '/' ? plain('journal.window.archive.setup.main') : (drive && drive.name) || plain('journal.window.archive.setup.nameless'));
  const icon = (name) => `<span class="archive-icon" aria-hidden="true">${global.ConveyIcons.svg(name)}</span>`;
  const size = (bytes) => global.SolArchiveStars.size(bytes);

  const REFUSED = {
    journals_own: 'journal.window.archive.setup.refused.own',
    cant_tell: 'journal.window.archive.setup.refused.which',
    not_ours: 'journal.window.archive.setup.refused.other.journal',
    newer_key: 'journal.window.archive.setup.refused.newer',
    one_drive: 'journal.window.archive.setup.refused.one',
    cant_write: 'journal.window.archive.setup.refused.write',
    cant_be_checked: 'journal.window.archive.setup.refused.check',
  };
  const FAILED = {
    cant_write: 'journal.window.archive.setup.bad.write',
    drive_gone: 'journal.window.archive.setup.bad.gone',
    drive_changed: 'journal.window.archive.setup.bad.gone',
    no_room: 'journal.window.archive.setup.bad.room',
    key_changing: 'journal.window.archive.setup.bad.key',
    place_in_use: 'journal.window.archive.setup.bad.used',
    place_failing: 'journal.window.archive.setup.bad.failing',
    no_answer: 'journal.window.archive.setup.bad.answer',
    not_sent: 'journal.window.shared.write.not.sent',
    not_ours: 'journal.window.archive.setup.refused.other.journal',
    newer_key: 'journal.window.archive.setup.refused.newer',
    journals_own: 'journal.window.archive.setup.refused.own',
    cant_tell: 'journal.window.archive.setup.refused.which',
    cant_be_checked: 'journal.window.archive.setup.refused.check',
  };
  // What went wrong isn't always the drive, or known at all.
  const TITLES = {
    key_changing: 'journal.window.archive.setup.bad.yet',
    place_in_use: 'journal.window.archive.setup.bad.yet',
    no_answer: 'journal.window.archive.setup.bad.unknown',
    not_sent: 'journal.window.archive.setup.bad.yet',
  };
  const STEPS = [
    ['wrote', 'journal.window.archive.setup.step.write', 'journal.window.archive.setup.step.wrote'],
    ['read_back', 'journal.window.archive.setup.step.read', 'journal.window.archive.setup.step.read.back'],
    ['matched', 'journal.window.archive.setup.step.compare', 'journal.window.archive.setup.step.matched'],
  ];
  const NO_KEY = 'no_recovery_key';
  const UNSENT = 'not_sent';
  // Nothing opens the drive but a key that's typed, or typed again.
  const TYPE = 'needs_key';

  const joins = () => global.SolArchiveJoin;
  const listed = (state) => (state.drives && state.drives.drives) || [];
  const usable = (drive) => Boolean(drive) && !drive.refused && !drive.quiet;
  // What the owner said counts only where the journal can't tell by itself.
  const kindOf = (drive, said) => (['external', 'internal'].includes(drive.kind) ? drive.kind : said || '');

  // The drive that the archive is on, when that keeps another one from it.
  const used = (job) => (job && job.state === 'failed' && job.in_use && job.in_use.place ? job.in_use : null);
  const usedName = (it) => it.name || plain('journal.window.archive.setup.nameless');
  const many = (value) => Number(value) || 0;
  const counted = (value, more = []) => global.SolArchiveLook.counted(value, more);

  // The one thing to show. `state` is what has been read and picked so far.
  function stage(state, now) {
    const job = state.job || {};
    if (state.done) return 'done';
    if (state.arrives) return 'trying'; // until the archive's own page is known
    if (state.sending || (job.state === 'working' && !state.leftTry)) return 'trying';
    if (!state.drives) return state.error ? 'failed' : 'loading';
    // A drive with an archive on it brings a key along.
    const halted = job.state === 'failed' && job.joins && !state.leftTry && !state.code;
    if ((joins().bare(now) && !halted && (joins().unconfirmed(now) || !listed(state).some(joins().has))) || state.code === NO_KEY) return 'key';
    if (used(job) && !state.code && !state.leftTry) return state.asking === 'lost' ? 'lost' : 'used';
    if (state.code || (job.state === 'failed' && !state.leftTry)) return 'bad';
    const drive = picked(state);
    if (drive && state.asking === 'join') return 'join';
    if (drive && state.asking === 'kind') return 'kind';
    if (drive && state.asking === 'inside') return 'inside';
    return 'pick';
  }

  const picked = (state) => listed(state).find((drive) => drive.drive === state.pick && usable(drive));

  function head(title, line = '') {
    return `<h1 class="page-title" tabindex="-1">${title}</h1>${line ? `<p class="archive-lede">${line}</p>` : ''}`;
  }

  const button = (act, label, primary = false) => `<button type="button" class="archive-button${primary ? ' archive-button--main' : ''}" data-setup="${act}">${label}</button>`;

  function about(drive, said) {
    if (drive.refused) return text(REFUSED[drive.refused] || 'journal.window.archive.setup.refused.other');
    if (drive.quiet) return text('journal.window.archive.setup.quiet');
    const free = [['size', size(drive.free || 0)]];
    if (joins().has(drive)) return text(joins().row(drive), free);
    if (drive.already) return text('journal.window.archive.setup.before', free);
    const kind = kindOf(drive, said);
    if (kind === 'internal') return text('journal.window.archive.setup.internal', free);
    if (drive.kind === 'external') return text('journal.window.archive.setup.external', free);
    return text(kind === 'external' ? 'journal.window.archive.setup.external.said' : 'journal.window.archive.setup.unknown', free);
  }

  function row(drive, state) {
    const can = usable(drive);
    const on = can && drive.drive === state.pick;
    const id = `archive-drive-${esc(drive.drive)}`;
    return `<li><label class="archive-choice${on ? ' is-on' : ''}${can ? '' : ' is-off'}">
      <input type="radio" name="archive-drive" value="${esc(drive.drive)}"${on ? ' checked' : ''}${can ? '' : ' disabled'} aria-describedby="${id}">
      ${icon('hard-drive')}<span><b>${esc(nameOf(drive))}</b><span id="${id}">${about(drive, on ? state.said : '')}</span></span></label></li>`;
  }

  function pick(state, now) {
    const drives = state.drives.drives || [];
    const any = drives.some(usable);
    const waiting = drives.some((drive) => drive.quiet && !drive.refused);
    const drive = picked(state);
    const kind = drive ? kindOf(drive, state.said) : '';
    const lost = state.lost ? `<p class="archive-note" role="status">${text('journal.window.archive.setup.lost')}</p>` : '';
    const list = drives.length ? `<ul class="archive-choices">${drives.map((one) => row(one, state)).join('')}</ul>` : '';
    if (!any && !waiting) {
      return `${head(text('journal.window.archive.setup.none.title'), text('journal.window.archive.setup.none'))}${lost}${list}
        <p class="archive-note">${text('journal.window.archive.setup.none.until')}</p>
        <div class="archive-actions">${button('look', text('journal.window.archive.setup.look'), true)}</div>`;
    }
    return `${head(text('journal.window.archive.setup.title'), text('journal.window.archive.setup.lede'))}
      <fieldset class="archive-fieldset"><legend class="visually-hidden">${text('journal.window.archive.setup.title')}</legend>${list}</fieldset>
      ${lost}
      ${drive && joins().has(drive) ? joins().card(drive, now) : drive ? `<div class="archive-card"><h2>${kind === 'internal' ? named('journal.window.archive.setup.earns.one', drive) : kind === 'external' ? named('journal.window.archive.setup.earns.two', drive) : named('journal.window.archive.setup.earns.ask', drive)}</h2>
        <p>${text('journal.window.archive.setup.one.copy')}</p>${drive.already ? '' : `<p>${text('journal.window.archive.setup.change')}</p>`}</div>` : ''}
      <div class="archive-actions">${drive ? button('use', named('journal.window.archive.setup.use', drive), true) : ''}${button('look', text('journal.window.archive.setup.look'))}</div>`;
  }

  function steps(job) {
    const came = (job && job.steps) || [];
    return `<ol class="archive-steps">${STEPS.map(([step, doing, did]) => {
      const one = came.find((each) => each.step === step);
      const way = !one ? 'waits' : one.ok ? 'ok' : 'bad';
      return `<li class="is-${way}">${way === 'waits' ? '<i class="archive-step-waits" aria-hidden="true"></i>' : icon(way === 'ok' ? 'circle-check' : 'circle-x')}<span>${text(way === 'ok' ? did : doing)}</span>${way === 'bad' ? `<b>${text('journal.window.archive.setup.step.bad')}</b>` : ''}</li>`;
    }).join('')}</ol>`;
  }

  // Until the journal has taken this try, what it says is of the one before.
  // What's on the drive already is read, and no small file is tried there.
  const joining = (state) => Boolean(state.sending ? state.joins : state.job && state.job.joins);
  const doing = (state) => (joining(state) ? joins().steps : steps)(state.sending ? null : state.job);
  const nameNow = (state) => (!state.sending && !state.code && state.job && state.job.name) || state.name;
  // Reading a large archive is slow, and what it waits for is said already.
  const slow = (state) => (!state.sending && !joining(state) && ((state.job && state.job.quiet) || state.long)
    ? `<p class="archive-note">${text('journal.window.archive.setup.long')}</p>` : '');

  function html(state, now) {
    const at = stage(state, now);
    const job = state.job || {};
    const drive = at === 'trying' || at === 'bad' || at === 'done' ? { name: nameNow(state) } : picked(state);
    switch (at) {
      case 'loading': return `${head(text('journal.window.archive.setup.title'))}${global.SurfaceState.loading({ text: plain('journal.window.archive.setup.looking'), busy: false })}`;
      case 'failed': return `${head(text('journal.window.archive.setup.title'))}${global.SurfaceState.error({ heading: plain('journal.window.archive.setup.failed'), serverMessage: '', detail: state.error, retry: true })}`;
      case 'key': {
        // There's one, and only its confirmation is missing.
        const made = joins().unconfirmed(now);
        const old = listed(state).some(joins().has);
        const note = state.notOwn ? text('journal.window.archive.join.not.own', [['place', state.notOwn]])
          : joins().takes(now) && !old ? text('journal.window.archive.join.first') : '';
        return `${head(text(made ? 'journal.window.archive.join.confirm.title' : 'journal.window.archive.setup.key.title'), text('journal.window.archive.setup.key.what'))}
          ${note && `<p class="archive-card archive-card--note">${note}</p>`}
          <div class="archive-card">${made ? `<p>${text('journal.window.archive.join.confirm')}</p>` : `<p>${text('journal.window.archive.setup.key.how')}</p><p>${text('journal.window.archive.setup.key.then')}</p>`}</div>
          <div class="archive-actions"><a class="archive-button archive-button--main" href="/app/backup/">${text(made ? 'journal.window.archive.join.confirm.go' : 'journal.window.archive.setup.key.go')}</a>${state.code && old ? button('back', text('journal.window.archive.setup.another')) : ''}</div>`;
      }
      case 'kind': return `${head(named('journal.window.archive.setup.kind.title', drive), text('journal.window.archive.setup.kind'))}
        <div class="archive-actions">${button('external', text('journal.window.archive.setup.kind.yes'))}${button('internal', text('journal.window.archive.setup.kind.no'))}${button('back', text('journal.window.archive.setup.another'))}</div>`;
      case 'inside': return `${head(named('journal.window.archive.setup.inside.title', drive), text('journal.window.archive.setup.inside'))}
        <div class="archive-actions">${button('back', text('journal.window.archive.setup.inside.instead'), true)}${button('anyway', named('journal.window.archive.setup.inside.anyway', drive))}</div>`;
      case 'join': return joins().ask(drive, now, state.both, state.untold);
      case 'trying': return joining(state) ? `${joins().title(drive)}
        <div class="archive-card" data-setup-steps>${doing(state)}</div>
        <div role="status" data-setup-note>${slow(state)}</div>` : `${head(named('journal.window.archive.setup.trying', drive), text('journal.window.archive.setup.trying.how'))}
        <div class="archive-card" aria-live="polite" data-setup-steps>${steps(state.sending ? null : job)}</div>
        <div role="status" data-setup-note>${slow(state)}</div>`;
      case 'used': {
        const it = used(job);
        const place = usedName(it);
        return `${head(text('journal.window.archive.setup.used.title', [['place', place]]))}
          ${state.unsaid ? `<p class="archive-note" role="alert">${text(state.unsaid)}</p>` : ''}
          <div class="archive-card"><p>${many(it.bundles) ? text('journal.window.archive.setup.used', counted(many(it.bundles), [['place', place]])) : text('journal.window.archive.setup.used.some', [['place', place]])}</p>
            <p>${text(joins().lacks(now, it.place) ? 'journal.window.archive.setup.used.other.unread' : 'journal.window.archive.setup.used.other', [['drive', nameNow(state)]])}</p></div>
          <div class="archive-actions">${button('back', text('journal.window.archive.setup.used.look'), true)}${button('lost', text('journal.window.archive.lost.ask.go.named', [['place', place]]))}</div>`;
      }
      case 'lost': {
        const it = used(job);
        const there = ((state.drives && state.drives.drives) || []).some((one) => one.already === it.place && !one.quiet);
        return `${global.SolArchiveLost.question({ name: usedName(it), unread: joins().lacks(now, it.place), there, on: now.archive === 'on' })}
          ${state.unsaid ? `<p class="archive-note" role="alert">${text(state.unsaid)}</p>` : ''}
          ${state.saying ? `<p class="archive-note" role="status">${text('journal.window.archive.bundle.asked')}</p>` : `<div class="archive-actions">${button('lost_yes', text('journal.window.archive.lost.ask.yes'))}${button('lost_no', text('journal.window.archive.bundle.not.now'), true)}</div>`}`;
      }
      case 'bad': {
        const code = state.code || job.code;
        if (job.joins && !state.code) {
          return `${joins().halted(job)}${state.unsent ? `<p class="archive-note" role="alert">${text(state.unsent)}</p>` : ''}`;
        }
        return `${head(named(TITLES[code] || 'journal.window.archive.setup.bad.title', drive), text(FAILED[code] || 'journal.window.archive.setup.bad.other'))}
          ${state.code ? '' : `<div class="archive-card">${steps(job)}</div>`}
          ${code === 'no_answer' ? '' : `<p class="archive-note">${text('journal.window.archive.setup.bad.off')}</p>`}
          <div class="archive-actions">${button('again', text('journal.window.archive.setup.again'), true)}${button('back', text('journal.window.archive.setup.another'))}</div>`;
      }
      case 'done': return `${head(named('journal.window.archive.setup.done', drive), text('journal.window.archive.setup.done.how'))}
        <div class="archive-card">${steps(job)}</div>
        <p class="archive-note">${text('journal.window.archive.setup.done.folder')}</p>
        <div class="archive-actions">${global.SolArchiveKey.wanted(now)
    ? `<a class="archive-button archive-button--main" href="/app/archive/?page=key" data-archive-page="key">${text('journal.window.archive.setup.done.key')}</a>`
    : `<a class="archive-button archive-button--main" href="/app/archive/" data-archive-page="">${text('journal.window.archive.setup.done.go')}</a>`}</div>`;
      default: return pick(state, now);
    }
  }

  // `host` gives what the page already knows: `now()`, and `refresh()` once the
  // archive is on. Answers with what the page calls when it changes or goes.
  function mount(box, ctx, host) {
    const state = { drives: null, job: null, pick: '', said: '', asking: '', yes: false, code: '', name: '', sending: false, done: false, lost: false, long: false, error: null, leftTry: 0, mine: 0, before: null, unsure: null, notOwn: '', both: false, untold: false, arrives: false, saying: false, unsaid: '' };
    let gone = false;
    let drawn = '';
    let shown = '';
    let lookedAt = 0;
    let live = null;
    let looking = false;
    let asking = false;
    let movedAt = Date.now();

    function draw() {
      if (gone) return;
      // The key was made meanwhile, here or on another device.
      if (state.code === NO_KEY && keyNow() !== state.keyWas) state.code = '';
      const at = stage(state, host.now());
      // No two cards about a failure are the same, and one is enough: the owner
      // may be on its button. Making another would take its report's place.
      if (at === 'failed' && drawn === at) return;
      const next = html(state, host.now());
      const same = at === 'failed' ? at : next;
      if (same === drawn) return;
      // While a drive is tried only the steps change, so the heading keeps the
      // focus and each step is read out as it comes.
      const now = at === 'trying' ? { name: nameNow(state), steps: doing(state), note: slow(state) } : null;
      const before = live;
      live = now;
      if (now && before && before.name === now.name) {
        drawn = same;
        for (const part of ['steps', 'note']) {
          if (now[part] !== before[part]) box.querySelector(`[data-setup-${part}]`).innerHTML = now[part];
        }
        return;
      }
      const doc = box.ownerDocument;
      const held = doc && box.contains(doc.activeElement) ? doc.activeElement : null;
      const back = held && (held.getAttribute('data-setup') ? `[data-setup="${held.getAttribute('data-setup')}"]` : held.name === 'archive-drive' ? `input[value="${global.CSS.escape(held.value)}"]` : '');
      drawn = same;
      key.cover(); // what was agreed to above its button isn't there anymore
      box.innerHTML = next;
      key.hold();
      // A new question takes the focus, so it's read out. The same one keeps it.
      if (shown && shown !== at) box.querySelector('.page-title')?.focus({ preventScroll: true });
      else if (back) box.querySelector(back)?.focus({ preventScroll: true });
      shown = at;
    }

    async function look({ fresh = true } = {}) {
      if (looking) return;
      looking = true;
      lookedAt = Date.now();
      try {
        const answer = await ctx.read(`${API}drives`, { fresh });
        if (gone) return;
        state.drives = { ...answer, drives: Array.isArray(answer && answer.drives) ? answer.drives : [] };
        state.error = null;
        if (state.pick && !picked(state)) Object.assign(state, { pick: '', said: '', asking: '', yes: false, both: false, untold: false, lost: true });
      } catch (error) {
        if (!gone && !state.drives) state.error = error;
      } finally {
        looking = false;
        draw();
      }
    }

    function take(job) {
      // The try nobody could speak for did begin.
      if ((state.code === 'no_answer' || isOf(job, state.unsure)) && state.before !== null && job && Number(job.try) > state.before) Object.assign(state, { code: '', unsure: null, mine: Number(job.try) });
      // What the journal still says of an older try isn't about this one.
      if (!job || typeof job !== 'object' || (state.mine && !(Number(job.try) >= state.mine))) return;
      if (job.state === 'working') state.mine = Number(job.try) || state.mine;
      const before = JSON.stringify(state.job);
      state.job = job;
      if (JSON.stringify(job) !== before) { movedAt = Date.now(); state.unsent = ''; }
      state.long = job.state === 'working' && Date.now() - movedAt >= LONG_MS;
      // One the owner has walked away from stays away. A newer one doesn't.
      if (state.leftTry && job.try > state.leftTry) state.leftTry = 0;
      if (job.state === 'done' && state.mine && !state.done) {
        // The list of what's on the drive is the best proof that it worked.
        if (job.joins) { arrive(); return; }
        state.done = true;
        // Opened again, this address is the archive, not the question of which drive.
        ctx.history.replace('/app/archive/');
        host.refresh();
      }
    }

    // This page stays until the journal says that the archive is on.
    async function arrive() {
      if (state.arriving) return;
      Object.assign(state, { mine: 0, arrives: true, arriving: true });
      await host.refresh();
      state.arriving = false;
      const now = host.now();
      if (!gone && now && now.archive === 'on') host.go('/app/archive/', { replace: true });
    }

    async function ask() {
      if (asking) return;
      asking = true;
      try {
        const job = await ctx.read(`${API}places/new`, { fresh: true });
        if (!gone) take(job);
      } catch { /* The next look asks again, and the page says when that takes long. */
        if (!gone) state.long = Date.now() - movedAt >= LONG_MS;
      } finally {
        asking = false;
        draw();
      }
    }

    async function use() {
      const drive = picked(state);
      if (!drive || state.sending) return;
      const kind = kindOf(drive, state.said);
      if (!kind) { state.asking = 'kind'; draw(); return; }
      if (joins().locked(drive)) { state.asking = 'join'; draw(); return; }
      // What's already on a drive stays there, so one inside the computer isn't
      // asked about again.
      if (kind === 'internal' && !state.yes && !joins().has(drive)) { state.asking = 'inside'; draw(); return; }
      const value = { drive: drive.drive, kind, ...(kind === 'internal' ? { internal_ok: true } : {}), ...(drive.name === '/' ? { name: nameOf(drive) } : {}) };
      Object.assign(state, { sending: true, joins: joins().has(drive), code: '', asking: '', name: nameOf(drive), long: false, lost: false });
      movedAt = Date.now();
      draw();
      let before = null;
      const result = await global.SolWrites.settle(ctx, {
        subject: 'place', kind: 'place', intent: JSON.stringify(value),
        refused: (error) => error.status === 400 || error.status === 409 || error.status === 403,
        first: async () => { before = latest(await ctx.read(`${API}places/new`, { fresh: true })); },
        send: () => ctx.write(`${API}places`, { method: 'POST', headers: { 'Content-Type': 'application/json' }, body: JSON.stringify(value), noAuthRedirect: true }),
        check: () => ctx.read(`${API}places/new`, { fresh: true }),
        shown: (job) => before !== null && latest(job) > before && (!job.drive || job.drive === value.drive),
      });
      if (gone || result.state === 'dropped') return;
      // A press that ended before it read anything leaves the number an earlier one read.
      Object.assign(state, { sending: false, before: before ?? state.before });
      if (result.state === 'saved') {
        state.mine = latest(result.value) || (before || 0) + 1;
        state.leftTry = 0;
        state.job = { state: 'working', try: state.mine, name: state.name, steps: [], ...(joins().has(drive) ? { joins: true } : {}) };
        movedAt = Date.now();
        draw();
        await ask();
        return;
      }
      // Nothing was sent, so nothing can have been done.
      state.code = result.state === 'refused' ? codeOf(result.error) : ['not_sent', 'denied'].includes(result.state) ? UNSENT : 'no_answer';
      if (state.code === NO_KEY) { state.keyWas = keyNow(); host.refresh(); }
      if (state.code === TYPE) { Object.assign(state, { code: '', asking: 'join' }); look(); }
      draw();
    }

    const latest = (job) => (job && Number(job.try)) || 0;
    // Whether the journal speaks of this drive, and of what's on it already.
    const isOf = (job, drive) => Boolean(drive && job && job.joins) && (job.drive ? job.drive === drive.drive : nameOf(job) === nameOf(drive));
    // The journal numbers the drives anew when it starts again, and what was
    // picked before that is the same one.
    async function numbered(drive) {
      const answer = await ctx.read(`${API}drives`, { fresh: true }).catch(() => null);
      const same = listed({ drives: answer }).filter((one) => usable(one) && joins().has(one) && ['name', 'size', 'kind'].every((part) => one[part] === drive[part]));
      if (gone || same.length !== 1 || same[0].drive === drive.drive) return false;
      Object.assign(state, { drives: answer, pick: same[0].drive });
      draw();
      return true;
    }
    async function unlock([typed, own], isVoid, told, isAgain) {
      const drive = picked(state);
      if (!drive) return plain('journal.window.archive.setup.lost');
      const kind = kindOf(drive, state.said);
      const read = () => ctx.read(`${API}places/new`, { fresh: true });
      const value = { drive: drive.drive, kind, key: typed, ...(own ? { own_key: own } : {}), ...(told ? { becomes_own: true } : {}), ...(kind === 'internal' ? { internal_ok: true } : {}), ...(drive.name === '/' ? { name: nameOf(drive) } : {}) };
      // Once it was sent, it goes on, whatever the owner has pressed meanwhile.
      const begin = (number) => {
        if (gone) return '';
        Object.assign(state, { mine: number, leftTry: 0, code: '', unsure: null, untold: false, asking: '', lost: false, long: false, name: nameOf(drive), job: { state: 'working', joins: true, try: number, name: nameOf(drive), kind, drive: drive.drive } });
        movedAt = Date.now();
        draw();
        ask();
        return '';
      };
      let job;
      try { job = await read(); } catch { return joins().said('', drive, FAILED); }
      if (isVoid()) return '';
      // The answer to an earlier press was lost, and it did begin.
      if (isOf(job, drive) && (job.state === 'working' || (state.unsure && latest(job) > state.before))) return begin(latest(job));
      const before = latest(job);
      try {
        const answer = await ctx.write(`${API}places`, { method: 'POST', headers: { 'Content-Type': 'application/json' }, body: JSON.stringify(value), bounds: global.READ_BOUNDS.read, noAuthRedirect: true });
        return begin(latest(answer) || before + 1);
      } catch (error) {
        if (joins().REFUSALS.includes(error && error.status)) {
          const code = codeOf(error);
          if (gone || isVoid()) return '';
          if (code === 'drive_gone' && !isAgain && await numbered(drive)) return unlock([typed, own], isVoid, told, true);
          // Something on it opens with another key, so the journal needs one of its own.
          if (code === NO_KEY) { Object.assign(state, { code, keyWas: keyNow(), notOwn: nameOf(drive) }); host.refresh(); }
          // The drive, or the journal's key, isn't what this page was made for.
          if (code === 'own_key_needed') state.both = true;
          // What the page said of the key isn't so, or not anymore. The form with the
          // right words says so, and the key is typed again under them.
          if (code === 'not_told') {
            // It can be another journal by now, with its own numbers and its own asks.
            Object.assign(state, { untold: true, both: false });
            await Promise.resolve(host.refresh()).catch(() => {});
            if (!await numbered(drive)) await look();
            return plain('journal.window.archive.key.other');
          }
          draw();
          if (code === 'own_key_first') await look();
          return joins().said(code, drive, FAILED);
        }
      }
      // Nobody knows whether it got there. The journal does, now or a bit later.
      job = await read().catch(() => null);
      if (isOf(job, drive) && latest(job) > before) return begin(latest(job));
      Object.assign(state, { unsure: drive, before });
      return joins().said('', drive, FAILED);
    }
    const key = joins().asker(box, ctx, unlock);

    const keyNow = () => { const { key } = host.now(); return (key && key.state) || ''; };
    const codeOf = (error) => (error && ((error.payload && error.payload.reason_code) || error.reasonCode)) || 'unknown';

    // Away from a try that failed, back to the list. What it was isn't said again.
    function back() {
      if (state.job) state.leftTry = Number(state.job.try) || 1;
      Object.assign(state, { pick: '', said: '', asking: '', yes: false, code: '', notOwn: '', both: false, untold: false, unsure: null, lost: false });
      look();
      draw();
    }

    // The one they picked is used right after, as they wanted.
    async function sayLost() {
      const it = used(state.job);
      if (!it || state.saying) return;
      Object.assign(state, { saying: true, unsaid: '' });
      draw();
      try {
        await global.SolArchiveLost.say(ctx, it.place);
        if (gone) return;
        // The try that it stood in the way of is over, also when a key comes first.
        Object.assign(state, { saying: false, asking: '', leftTry: latest(state.job) || 1 });
        if (picked(state)) { await use(); return; }
        back();
      } catch (error) {
        if (gone) return;
        Object.assign(state, { saying: false, unsaid: [400, 403, 404, 409].includes(error && error.status) ? 'journal.window.archive.bundle.refused.now' : 'journal.window.archive.bundle.unsent' });
        draw();
      }
    }

    function press(act) {
      if (act === 'lost' || act === 'lost_no') { Object.assign(state, { asking: act === 'lost' ? 'lost' : '', unsaid: '' }); if (act === 'lost') look(); draw(); return; }
      if (act === 'lost_yes') { sayLost(); return; }
      if (act === 'look') look();
      else if (act === 'use') use();
      else if (act === 'external') { state.said = 'external'; state.asking = ''; use(); }
      else if (act === 'internal') { state.said = 'internal'; state.asking = ''; use(); }
      else if (act === 'anyway') { state.yes = true; use(); }
      else if (act === 'again') again();
      else if (act === 'back') back();
    }

    async function goOn(job) {
      Object.assign(state, { sending: true, joins: true, name: nameNow(state) });
      draw();
      let unsent = '';
      let mine = 0;
      try {
        const answer = await ctx.write(`${API}places/${encodeURIComponent(job.place)}/try_again`, { method: 'POST', headers: { 'Content-Type': 'application/json' }, body: '{}', bounds: global.READ_BOUNDS.read, noAuthRedirect: true });
        mine = latest(answer) || latest(job) + 1; // what it still says of the one that stopped is over
      } catch (error) {
        unsent = joins().REFUSALS.includes(error && error.status) ? 'journal.window.archive.bundle.refused.now' : 'journal.window.archive.bundle.unsent';
      }
      if (gone) return;
      Object.assign(state, { sending: false, unsent, ...(unsent ? {} : { mine, long: false, job: { ...job, try: mine, state: 'working', code: undefined } }) });
      movedAt = Date.now();
      draw();
      ask();
    }

    // The same drive once more. After a reload the page has only what the
    // journal says about the try, and an inside drive needs its yes again.
    function again() {
      const job = state.job || {};
      // The journal has the keys by then, so nothing is typed again.
      if (job.joins && job.place && job.code !== TYPE && !state.code) { goOn(job); return; }
      if (!state.pick && job.drive) Object.assign(state, { pick: job.drive, said: job.kind || '' });
      if (!picked(state)) { back(); state.lost = true; draw(); return; }
      state.leftTry = Number(job.try) || state.leftTry;
      state.code = '';
      use();
    }

    ctx.on(box, 'click', (event) => {
      const act = event.target.closest('[data-setup]');
      if (act) press(act.getAttribute('data-setup'));
      else if (event.target.closest('.surface-state-retry')) { state.error = null; draw(); look(); }
    });
    ctx.on(box, 'change', (event) => {
      if (event.target.name !== 'archive-drive') return;
      Object.assign(state, { pick: event.target.value, said: '', asking: '', yes: false, lost: false });
      draw();
    });

    draw();
    Promise.all([look({ fresh: false }), ask()]);

    return {
      draw,
      tick() {
        const at = stage(state, host.now());
        if (state.arrives) { if (!state.done) arrive(); return; }
        // What's wrong with a drive that had an archive can be put right elsewhere.
        if ((at === 'trying' && !state.sending) || (at === 'bad' && (state.code ? state.code === 'no_answer' : state.job.joins)) || (at === 'join' && state.unsure)) ask();
        // Where nothing is typed, the journal's key may have been changed meanwhile.
        else if ((at === 'pick' || (at === 'key' && !state.code) || (at === 'join' && joins().changes(picked(state)))) && Date.now() - lookedAt >= LOOK_MS) {
          look();
          ask();
        }
      },
      // The archive is on as soon as one bundle is in, and this goes on.
      finished: () => Boolean(state.done || state.arrives || (state.job && state.job.joins && state.job.state !== 'done' && !state.leftTry)),
      go() { key.cover(); gone = true; },
    };
  }

  const api = { stage, html, mount, kindOf, usable, TICK_MS, LOOK_MS, LONG_MS };
  if (typeof module !== 'undefined' && module.exports) module.exports = api;
  global.SolArchiveSetup = api;
})(typeof window !== 'undefined' ? window : globalThis);
