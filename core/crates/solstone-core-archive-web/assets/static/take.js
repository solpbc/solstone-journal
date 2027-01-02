// SPDX-License-Identifier: AGPL-3.0-only
// Copyright (c) 2026 sol pbc

// Asking for something to be taken out: what it comes to, where it goes and
// whether it fits there. Nothing starts before the owner says so. No path or
// name is ever in the address.
(function (global) {
  'use strict';

  const look = global.SolArchiveLook;
  const { API, esc, text, plain, icon, size, counted, list, many, codeOf, head } = look;
  const own = () => global.SolArchiveOut;

  // A drive can be plugged in, or room made, while the page is open.
  const AGAIN_MS = 10000;
  const SHOWN = 5;
  // From about here it's a matter of days on an ordinary drive.
  const DAYS = 1e12;
  const REFUSES = [400, 403, 404, 409];

  const nameOf = (one) => (!one || !one.name ? plain('journal.window.archive.setup.nameless') : one.name === '/' ? plain('journal.window.archive.setup.main') : one.name);
  const button = (act, label, main = false) => `<button type="button" class="archive-button${main ? ' archive-button--main' : ''}" data-take="${act}">${label}</button>`;
  const acts = (...buttons) => (buttons.filter(Boolean).length ? `<div class="archive-actions">${buttons.filter(Boolean).join('')}</div>` : '');
  const note = (html, role = '') => `<p class="archive-note"${role ? ` role="${role}"` : ''}>${html}</p>`;
  const needs = (title, ...lines) => `<div class="archive-card archive-card--needs" role="status"><h2>${icon('triangle-alert')}<span>${title}</span></h2>${lines.filter(Boolean).join('')}</div>`;

  // ── where it can go ──
  const BAD = {
    target_not_there: 'journal.window.archive.out.to.gone',
    target_in_journal: 'journal.window.archive.out.to.journal',
    target_in_archive: 'journal.window.archive.out.to.archive',
    cannot_write: 'journal.window.archive.out.to.write',
    drive_gone: 'journal.window.archive.out.to.gone',
    a_place: 'journal.window.archive.out.to.place',
  };
  const isOf = (what, more) => what.what === more;
  // It can't be brought in again from a drive that is or was the archive's own.
  const badOf = (what, target) => target.bad || (isOf(what, 'lost') && target.place ? 'a_place' : '');
  const fits = (what, target) => Boolean(target && target.room && target.room.fits && !badOf(what, target) && !target.quiet);

  function lineOf(state, target) {
    const bad = badOf(state.what, target);
    if (bad) return text(BAD[bad] || 'journal.window.archive.out.to.other');
    if (target.quiet) return text('journal.window.archive.setup.quiet');
    if (!target.room) return text(target.failed ? 'journal.window.archive.out.to.failed' : 'journal.window.archive.out.to.looking');
    const free = ['free', size(many(target.room.free))];
    if (!target.room.fits) {
      const needed = many(state.about && state.about.bytes);
      // What a file is packed in has to come out for a moment too.
      return needed > many(target.room.free) ? text('journal.window.archive.out.to.short', [['size', size(needed)], free]) : text('journal.window.archive.out.to.short.some', [free]);
    }
    if (target.is === 'drive') return text('journal.window.archive.out.to.drive', [free]);
    return target.drive ? text('journal.window.archive.out.to.drive.named', [['drive', target.drive], free]) : text('journal.window.archive.out.to.computer', [free]);
  }

  function choice(state, target, n) {
    const can = fits(state.what, target);
    const on = state.chosen === target.path;
    return `<li><label class="archive-choice${on && can ? ' is-on' : ''}${can ? '' : ' is-off'}"><input type="radio" name="archive-out-to" id="archive-out-to-${n}" data-take-to="${n}"${on && can ? ' checked' : ''}${can ? '' : ' disabled'}>
      ${icon(target.is === 'drive' ? 'hard-drive' : 'folder')}<span><b>${esc(nameOf(target))}</b><span>${lineOf(state, target)}</span></span></label></li>`;
  }

  // ── what it comes to ──
  const TITLES = {
    everything: 'journal.window.archive.out.take.title.all',
    lost: 'journal.window.archive.out.take.title.lost',
  };
  const GOES = {
    everything: 'journal.window.archive.out.take.go.all',
    lost: 'journal.window.archive.out.take.go.lost',
  };

  function comesTo(state) {
    const { about, what } = state;
    const named = ['name', about.name || look.nameless()];
    const bytes = ['size', size(many(about.bytes))];
    if (what.what === 'bundle') {
      // One that came from a drive without a whole list may have had more files.
      const id = about.missing || about.damaged || about.no_list ? 'journal.window.archive.out.take.files' : 'journal.window.archive.out.take.files.all';
      return `${text(id, counted(many(about.files), [bytes, named]))} ${text('journal.window.archive.out.keeps')}`;
    }
    const left = list(about.not_in).length;
    const count = many(about.bundles);
    const first = left ? text('journal.window.archive.out.take.bundles', counted(count + left, [['some', look.number(count)], bytes, named]))
      : text('journal.window.archive.out.take.bundles.all', counted(count, [bytes, named]));
    const keeps = what.what === 'lost' ? text('journal.window.archive.out.take.lost', [['place', state.place]]) : text('journal.window.archive.out.keeps');
    return `${first} ${keeps}`;
  }

  // What stays behind, and why. A long list is opened by whoever wants it.
  function stays(state) {
    const all = own().behinds(list(state.about.not_in));
    const count = list(state.about.not_in).length;
    if (!count) return '';
    const shown = state.all || all.length <= SHOWN + 1 ? all : all.slice(0, SHOWN);
    return `<div class="archive-card"><h2>${text('journal.window.archive.out.behind.title', counted(count))}</h2>
      <ul class="archive-facts-list">${shown.map((one) => `<li>${one}</li>`).join('')}</ul>
      ${shown.length < all.length ? acts(button('all', text('journal.window.archive.out.behind.all', counted(count)))) : ''}</div>`;
  }

  const away = (state) => needs(text('journal.window.archive.out.away.title', [['place', state.place]]), `<p>${text('journal.window.archive.out.away')}</p>`);
  const unsent = (state) => (state.unsent ? note(text(state.unsent), 'alert') : '');
  const chosen = (state) => state.targets.find((one) => one.path === state.chosen);

  function file(state) {
    const { about } = state;
    const target = chosen(state) || state.targets[0];
    const can = !about.away && fits(state.what, target);
    const line = !target ? text('journal.window.archive.out.to.none')
      : can ? text(target.is === 'drive' || target.drive ? 'journal.window.archive.out.take.file.drive' : 'journal.window.archive.out.take.file', [['size', size(many(about.bytes))], ['folder', nameOf(target)]])
        : `<b class="archive-path">${esc(nameOf(target))}</b> ${lineOf(state, target)}`;
    return `${about.away ? away(state) : ''}
      <div class="archive-card"><h2>${text('journal.window.archive.out.take.file.title')}</h2><p>${line}</p>${own().lock(state.bundle, about.name)}${unsent(state)}
        ${acts(can ? button('go', text('journal.window.archive.out.take.go'), true) : '', button('browse', text('journal.window.archive.out.take.file.other'), !can && !about.away), button('no', text('journal.window.archive.bundle.not.now')))}</div>`;
  }

  function ask(state) {
    const { about, what } = state;
    if (what.what === 'file') return file(state);
    if (!many(about.bundles)) return `${needs(text('journal.window.archive.out.nothing.title'), `<p>${text('journal.window.archive.out.nothing')}</p>`)}${stays(state)}${acts(button('no', text('journal.window.archive.bundle.ok'), true))}`;
    const can = !about.away && fits(what, chosen(state));
    return `${about.away ? away(state) : ''}
      ${about.missing ? note(text('journal.window.archive.out.take.missing', counted(many(about.missing)))) : ''}
      ${about.damaged ? note(text('journal.window.archive.out.take.damaged', counted(many(about.damaged)))) : ''}
      ${stays(state)}
      ${state.bundle && state.bundle.password ? `<div class="archive-card">${own().lock(state.bundle)}</div>` : ''}
      <fieldset class="archive-fieldset"><legend class="archive-section">${text('journal.window.archive.out.to.title')}</legend>
        <ul class="archive-choices">${state.targets.map((one, n) => choice(state, one, n)).join('')}</ul></fieldset>
      ${acts(button('browse', text('journal.window.archive.out.to.another')))}
      ${many(about.bytes) >= DAYS ? note(text('journal.window.archive.out.take.days')) : ''}
      ${unsent(state)}
      ${acts(can ? button('go', text(GOES[what.what] || 'journal.window.archive.out.take.go'), true) : '', button('no', text('journal.window.archive.bundle.not.now')))}`;
  }

  // ── a folder ──
  const isStart = (at) => !at || !at.at;
  function folderRow(entry, n) {
    const about = entry.is === 'drive' ? text('journal.window.archive.bring.drive') : text('journal.window.archive.bring.folder');
    return `<li class="archive-source">${icon(entry.is === 'drive' ? 'hard-drive' : 'folder')}<div><b>${esc(nameOf(entry))}</b><span>${about}</span></div>
      <button type="button" class="archive-button" data-take-open="${n}" aria-label="${text('journal.window.archive.bring.open.named', [['folder', nameOf(entry)]])}">${text('journal.window.archive.bring.open')}</button></li>`;
  }

  function browse(state) {
    const { at } = state;
    if (!at) return global.SurfaceState.loading({ text: plain('journal.window.archive.bring.opening'), busy: false });
    const start = isStart(at);
    return `${acts(button('up', text(start ? 'journal.window.archive.bring.back' : 'journal.window.archive.bring.up')))}
      ${state.shut ? note(text(state.shut), 'alert') : ''}
      ${at.folders.length ? `<ul class="archive-sources">${at.folders.map(folderRow).join('')}</ul>` : state.shut ? '' : note(text('journal.window.archive.out.pick.empty'))}
      ${at.next ? acts(button('more', text('journal.window.archive.bring.more'))) : ''}
      ${start ? '' : `<div class="archive-actions archive-actions--stay"><span></span>${button('here', text('journal.window.archive.out.pick.here', [['folder', nameOf({ name: at.name })]]), true)}</div>`}`;
  }

  function stage(state) {
    if (state.sending) return 'sending';
    if (state.browsing) return 'browse';
    if (state.bad) return 'bad';
    if (!state.about) return state.failed ? 'failed' : 'loading';
    return 'ask';
  }

  const WRONG = {
    needs_password: 'journal.window.archive.out.bad.password',
    no_such_bundle: 'journal.window.archive.out.refused.gone',
    no_such_file: 'journal.window.archive.out.bad.file',
    not_lost: 'journal.window.archive.out.bad.lost',
    damaged: 'journal.window.archive.out.refused.damaged',
  };

  function titleOf(state) {
    if (stage(state) === 'browse') return isStart(state.at) ? plain('journal.window.archive.out.pick.title') : nameOf({ name: state.at.name });
    if (state.what.what === 'file' && state.about) return state.about.name || look.nameless();
    return state.what.what === 'lost' ? plain(TITLES.lost, [['place', state.place]]) : plain(TITLES[state.what.what] || 'journal.window.archive.out.take.title');
  }

  function body(state) {
    switch (stage(state)) {
      case 'sending': return note(text('journal.window.archive.out.take.asking'), 'status');
      case 'browse': return browse(state);
      case 'bad': return `<div class="archive-card"><p>${text(WRONG[state.bad] || 'journal.window.archive.out.bad.other')}</p>${WRONG[state.bad] ? '' : `<p class="archive-code">${esc(state.bad)}</p>`}</div>${acts(WRONG[state.bad] ? '' : button('retry', text('journal.window.archive.setup.again'), true), button('no', text('journal.window.archive.bundle.ok'), Boolean(WRONG[state.bad])))}`;
      case 'failed': return `<p class="archive-card" role="alert">${text('journal.window.archive.out.failed')}</p>${acts(button('retry', text('journal.window.archive.setup.again')))}`;
      case 'loading': return global.SurfaceState.loading({ text: plain('journal.window.archive.out.loading'), busy: false });
      default: return ask(state);
    }
  }

  function lede(state) {
    if (stage(state) === 'browse') return isStart(state.at) ? text('journal.window.archive.out.pick.lede') : '';
    if (stage(state) !== 'ask') return '';
    if (state.what.what === 'file') return state.bundle && state.bundle.name ? text('journal.window.archive.out.take.from', [['bundle', state.bundle.name]]) : '';
    return many(state.about.bundles) ? comesTo(state) : '';
  }

  function mount(box, ctx, host, what) {
    box.innerHTML = '<div data-zone="head"></div><div data-zone="body"></div>';
    const canvas = look.canvas(box);
    const state = {
      what, about: null, failed: false, bad: '', bundle: null, place: plain('journal.window.archive.setup.nameless'),
      starts: [], targets: [], chosen: '', all: false, browsing: false, at: null, shut: '', sending: false, unsent: '',
    };
    const asks = { ...(what.bundle ? { bundle: what.bundle } : {}), ...(what.what === 'file' ? { file: what.file } : {}), ...(what.what === 'everything' ? { everything: true } : {}), ...(what.what === 'lost' ? { lost: what.place } : {}) };
    // The folder each entry of the history stands for, and none for the question.
    const places = new Map();
    let gone = false;
    let turn = 0;
    let readAt = 0;
    let reading = false;

    const entry = () => global.history.state?.solRoute?.id || '';
    const post = (url, value) => ctx.write(`${API}${url}`, own().sends(value));
    const home = () => own().homeOf(what, what.what === 'file' ? state.about && state.about.name : what.what === 'lost' ? state.place : host.names.get(what.bundle));

    function draw() {
      if (gone) return;
      const title = titleOf(state);
      canvas.put('head', `${state.browsing ? '' : own().up(home().url, home().label)}${head(`<span class="archive-path">${esc(title)}</span>`, lede(state))}`);
      canvas.put('body', body(state));
      host.drawn();
    }

    // The drive that has to be there, by the name the owner gave it.
    async function learn(id) {
      if (!id) return;
      const part = global.SolArchiveStars.parts(host.now()).find((one) => one.place === id);
      try { state.place = (part && part.name) || (await ctx.read(`${API}places/${encodeURIComponent(id)}`)).name || state.place; } catch { /* It's called a drive with no name. */ }
      draw();
    }

    // How much room there is, in every folder on the list. The answer also has
    // what it comes to by now.
    async function weigh(target) {
      try {
        const answer = await post('out/look', { ...asks, path: target.path });
        Object.assign(target, { room: answer.room || null, quiet: Boolean(answer.quiet), place: Boolean(answer.a_place), bad: '', failed: false });
        return answer;
      } catch (error) {
        const code = codeOf(error);
        if (code && Object.hasOwn(BAD, code)) Object.assign(target, { bad: code, room: null, quiet: false });
        else if (code) throw error;
        else target.failed = true;
        return null;
      }
    }

    // The first one that it fits on, until the owner picks another.
    function settle() {
      if (fits(what, chosen(state))) return;
      const first = state.targets.find((one) => fits(what, one));
      if (first && !state.picked) state.chosen = first.path;
    }

    async function read() {
      if (reading || gone) return;
      reading = true;
      readAt = Date.now();
      try {
        const before = state.about && state.about.away;
        const [about] = await Promise.all([post('out/look', asks), ...(state.about ? [] : [begin()])]);
        if (gone) return;
        Object.assign(state, { about, failed: false, bad: '' });
        if (what.what === 'lost') { if (!before && !state.known) { state.known = true; learn(what.place); } } else if (about.away && about.away !== before) learn(about.away);
        draw();
        await Promise.all(state.targets.map(weigh));
        settle();
      } catch (error) {
        if (gone) return;
        const code = codeOf(error);
        if (code) state.bad = code;
        else if (!state.about) state.failed = true;
      } finally {
        reading = false;
      }
      draw();
    }

    async function begin() {
      const wants = [ctx.read(`${API}browse`, { fresh: true }).then((answer) => {
        state.starts = list(answer && answer.entries).filter((one) => one.path);
        const first = state.starts.find((one) => one.is === 'downloads') || state.starts.find((one) => one.is === 'home');
        if (first && !state.targets.length) state.targets.push({ path: first.path, name: first.name, is: first.is, drive: '' });
      })];
      if (what.bundle) wants.push(ctx.read(`${API}bundles/${encodeURIComponent(what.bundle)}`).then((bundle) => { state.bundle = bundle; if (bundle) host.names.set(what.bundle, bundle.name || ''); }));
      await Promise.all(wants.map((one) => one.catch(() => {})));
    }

    // ── choosing a folder ──
    async function open(path, { push = false } = {}) {
      const mine = ++turn;
      const before = state.at;
      Object.assign(state, { browsing: true, at: null, shut: '' });
      draw();
      try {
        const answer = await ctx.read(`${API}browse${path ? `?at=${encodeURIComponent(path)}` : ''}`, { fresh: true });
        if (gone || mine !== turn) return;
        if (!answer || answer.quiet) throw Object.assign(new Error('quiet'), { reasonCode: 'quiet' });
        state.at = { ...answer, name: answer.name || look.lastOf(answer.at || '') || answer.at || '', folders: foldersOf(answer) };
        if (!path) state.starts = state.at.folders;
        if (push) step(path);
      } catch (error) {
        if (gone || mine !== turn) return;
        state.at = before || { folders: [] };
        state.shut = codeOf(error) === 'quiet' ? 'journal.window.archive.bring.refused.quiet' : 'journal.window.archive.bring.refused.open';
      }
      readAt = Date.now();
      draw();
    }
    // A drive that's plugged in now joins the list of where to start.
    async function again() {
      const mine = turn;
      const { at } = state;
      readAt = Date.now();
      try {
        const answer = await ctx.read(`${API}browse`, { fresh: true });
        if (gone || mine !== turn || state.at !== at) return;
        state.starts = foldersOf(answer);
        state.at = { ...at, folders: state.starts };
        draw();
      } catch { /* What was there stays. */ }
    }
    const foldersOf = (answer) => list(answer && answer.entries).filter((one) => one.what === 'folder' && one.path);
    function step(path, way = { link: true }) {
      ctx.history.push(global.location.pathname + global.location.search, way);
      places.set(entry(), path);
    }

    async function more() {
      const { at } = state;
      const mine = turn;
      try {
        const answer = await ctx.read(`${API}browse?${at.at ? `at=${encodeURIComponent(at.at)}&` : ''}after=${encodeURIComponent(at.next)}`, { fresh: true });
        if (gone || mine !== turn) return;
        state.at = { ...at, folders: [...at.folders, ...foldersOf(answer)], next: answer && answer.next };
      } catch {
        if (gone || mine !== turn) return;
        state.shut = 'journal.window.archive.bring.more.failed';
      }
      draw();
    }

    function here() {
      const { at } = state;
      const start = state.starts.find((one) => one.path === at.at);
      const target = { path: at.at, name: at.name, is: start ? start.is : '', drive: start ? '' : own().driveAround(state.starts, at.at) };
      // One the owner picked before makes way for this one.
      const first = state.targets[0];
      state.targets = first && first.path !== target.path ? [first, target] : [target];
      Object.assign(state, { chosen: target.path, picked: true, browsing: false, at: null, shut: '' });
      turn += 1;
      step(null);
      draw();
      weigh(target).then(() => draw(), () => read());
    }

    function follow() {
      const path = places.get(entry());
      if (typeof path === 'string') open(path);
      else { turn += 1; Object.assign(state, { browsing: false, at: null, shut: '' }); draw(); }
    }

    // ── asking ──
    // The journal can know the folder by another path, so it isn't gone by.
    const same = (one) => one.what === what.what && (one.bundle || '') === (what.bundle || '') && (what.what !== 'file' || Number(one.file) === what.file)
      && (what.what !== 'lost' || one.place === what.place);
    async function send() {
      const target = chosen(state) || state.targets[0];
      if (state.sending || !fits(what, target)) return;
      Object.assign(state, { sending: true, unsent: '' });
      draw();
      const value = { ...asks, path: target.path };
      const all = async () => list((await ctx.read(`${API}out`, { fresh: true })).out).filter(same);
      let before = null;
      const result = await global.SolWrites.settle(ctx, {
        subject: `out ${JSON.stringify(asks)}`, kind: 'out', intent: JSON.stringify(value),
        refused: (error) => REFUSES.includes(error.status),
        first: async () => { before = new Set((await all()).map((one) => one.id)); },
        send: () => post('out', value),
        check: all,
        shown: (found) => before !== null && found.some((one) => !before.has(one.id)),
      });
      if (gone || result.state === 'dropped') return;
      if (result.state === 'saved') {
        const id = (result.value && result.value.id) || (await all().catch(() => [])).find((one) => before && !before.has(one.id))?.id;
        if (gone) return;
        host.refresh();
        if (id) host.go(own().at(id), { replace: true });
        else host.up(home().url);
        return;
      }
      state.sending = false;
      const code = codeOf(result.error);
      if (code && Object.hasOwn(WRONG, code)) state.bad = code;
      else if (code && Object.hasOwn(BAD, code)) target.bad = code;
      // No room, or a drive that's gone: the next look says which.
      else if (!['no_room', 'place_gone', 'nothing_to_take_out', 'quiet'].includes(code)) {
        state.unsent = result.state === 'not_sent' ? 'journal.window.shared.write.not.sent' : ['refused', 'denied'].includes(result.state) ? 'journal.window.archive.bundle.refused.now' : 'journal.window.archive.bundle.unsent';
      }
      draw();
      if (!state.bad) read();
    }

    ctx.on(box, 'click', (event) => {
      const folder = event.target.closest('[data-take-open]');
      if (folder) {
        const one = state.at && state.at.folders[Number(folder.getAttribute('data-take-open'))];
        if (one) open(one.path, { push: true });
        return;
      }
      switch (event.target.closest('[data-take]')?.getAttribute('data-take')) {
        case 'go': send(); break;
        case 'no': host.up(home().url); break;
        case 'all': state.all = true; draw(); break;
        case 'browse': open('', { push: true }); break;
        case 'more': more(); break;
        case 'here': here(); break;
        case 'up': if (isStart(state.at)) { step(null, { back: true }); follow(); } else open(state.at.up || '', { push: true }); break;
        case 'retry': Object.assign(state, { failed: false, bad: '' }); draw(); read(); break;
        default:
      }
    });
    ctx.on(box, 'change', (event) => {
      const one = state.targets[Number(event.target.getAttribute?.('data-take-to') ?? NaN)];
      if (!one) return;
      Object.assign(state, { chosen: one.path, picked: true });
      draw();
    });

    draw();
    read();

    return {
      draw,
      ready: () => stage(state) !== 'loading',
      tick() {
        if (Date.now() - readAt < AGAIN_MS || state.sending) return;
        if (stage(state) === 'ask') read();
        else if (stage(state) === 'browse' && state.at && isStart(state.at) && !state.at.next) again();
      },
      popped: follow,
      title: () => titleOf(state),
      finished: () => false,
      go() { gone = true; },
    };
  }

  global.SolArchiveTake = { mount, stage, fits };
})(typeof window !== 'undefined' ? window : globalThis);
