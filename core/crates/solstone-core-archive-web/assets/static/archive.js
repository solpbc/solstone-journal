// SPDX-License-Identifier: AGPL-3.0-only
// Copyright (c) 2026 sol pbc

(function (global) {
  'use strict';

  const OWN_PATH = '/app/archive/';
  const NOW = '/app/archive/api/now';
  const STRIP_CLASS = 'archive-strip-shown';
  // Something is being written or is on its way in, or nothing is.
  const TICK_MS = 2000;
  const QUIET_MS = 30000;
  // One read that doesn't answer is asked again and nothing to tell. Two, and
  // this long without an answer, is.
  const AGAIN_MS = 10000;
  const OLD_AFTER_MS = 20000;
  // The way back to a place on a page waits this long for what the page reads.
  const ARRIVES_MS = 5000;
  const REMEMBERED = 40;
  const STAR = 'M12 1.8l3.1 6.6 7.1.9-5.2 5 1.3 7.1L12 17.9l-6.3 3.5L7 14.3l-5.2-5 7.1-.9z';

  const stars = () => global.SolArchiveStars;
  const text = (id, args) => global.JournalI18n.renderHtml(id, args);
  const esc = (value) => global.AppServices.escapeHtml(value);
  const icon = (name) => `<span class="archive-icon" aria-hidden="true">${global.ConveyIcons.svg(name)}</span>`;

  // The pages of this view, each an address of its own. Anything else is the
  // front page.
  const PAGES = ['kept', 'setup', 'key', 'bring', 'off'];
  const ID = /^[\w-]{1,64}$/;

  // One bundle has an address too, and so do the pages inside it and the part
  // that it's missing.
  function pageFrom(search) {
    const given = new URLSearchParams(search);
    const page = given.get('page');
    if (global.SolArchiveOut.pageOf(search)) return 'out';
    if (global.SolArchiveLost.pageOf(search)) return 'lost';
    if (global.SolArchiveDrive.pageOf(search)) return 'drive';
    if (ID.test(given.get('bundle') || '') && page === 'import') return 'parts';
    if (global.SolArchiveInside.pageOf(search)) return 'inside';
    if (ID.test(given.get('bundle') || '')) return 'bundle';
    return PAGES.includes(page) ? page : '';
  }
  function bundleFrom(search) {
    const given = new URLSearchParams(search);
    const id = given.get('bundle') || (given.get('page') === 'bring' ? given.get('part') : '') || '';
    return ID.test(id) ? id : '';
  }

  const urlFor = (page, bundle = '') => (page === 'bundle' ? `${OWN_PATH}?bundle=${encodeURIComponent(bundle)}`
    : page ? `${OWN_PATH}?page=${page}${bundle ? `&part=${encodeURIComponent(bundle)}` : ''}` : OWN_PATH);

  const addressOf = ({ page, id }) => (page === 'drive' ? global.SolArchiveDrive.at(id) : urlFor(page, id));
  const keptLink = () => `<a class="archive-link archive-link--own" href="${urlFor('kept')}" data-archive-page="kept">${text('journal.window.archive.kept.title')}</a>`;

  const bundleLink = (id, label) => `<a class="archive-link" href="${urlFor('bundle', id)}" data-archive-bundle="${esc(id)}">${label}</a>`;

  function starRow(lit, { small = false, only = false } = {}) {
    const total = only ? lit : stars().STARS;
    const row = Array.from({ length: total }, (_, at) =>
      `<svg viewBox="0 0 24 24"${at < lit ? ' class="is-lit"' : ''}><path d="${STAR}"/></svg>`).join('');
    return `<span class="archive-stars${small ? ' archive-stars--small' : ''}" aria-hidden="true">${row}</span>`;
  }

  function barRow(now) {
    return `<span class="archive-bar" aria-hidden="true">${stars().bar(now).map((part) =>
      `<span class="archive-bar-place">${part.pieces.map(({ kind, share }) =>
        `<i class="archive-bar-${kind}" style="width:${(share * 100).toFixed(2)}%"></i>`).join('')}</span>`).join('')}</span>`;
  }

  // Always in view: the stars, the bar, why, and one next step. The (i) stands
  // beside the link, because a button can't be inside one. The lines under it
  // come and go, so they scroll with the page.
  function strip(now, { open = false } = {}) {
    const s = stars();
    const why = s.why(now);
    const next = s.next(now);
    const whole = [s.spoken(now), s.say(why, { whole: true }), s.say(next, { whole: true })].join(' ');
    const to = s.to(now);
    const see = next[0] === 'journal.window.archive.next.look' || to.page !== 'kept' ? '' : ` ${global.JournalI18n.render('journal.window.archive.strip.open')}`;
    return `<div class="archive-strip" data-archive-strip>
        <a class="archive-strip-link" href="${esc(to.url || addressOf(to))}" data-archive-to${to.url ? '' : ' data-archive-look'} aria-label="${esc(`${whole}${see}`)}">
          ${starRow(now.stars || 0)}
          ${barRow(now)}
          <span class="archive-strip-words"><span>${esc(s.say(why))}</span> <b>${esc(s.say(next))}</b></span>
        </a>
        <button type="button" class="archive-info" data-archive-info aria-expanded="${open}" aria-controls="archive-info-box" aria-label="${text('journal.window.archive.bar.title')}">${icon('info')}</button>
        ${infoBox(now, open)}
      </div>`;
  }

  // Under the strip, and gone again when there is nothing to say.
  function lines(now, { old = false } = {}) {
    const s = stars();
    const way = s.way(now);
    const words = way && (way.bundle ? bundleLink(way.bundle, esc(s.say(way.words))) : `<span>${esc(s.say(way.words))}</span>`);
    const out = s.out(now);
    return `${out ? `<p class="archive-way archive-way--needs">${icon('triangle-alert')}${global.SolArchiveLook.linkTo(global.SolArchiveOut.at(out.out), esc(s.say(out.words)))}</p>` : ''}${way ? `<p class="archive-way${way.tone ? ' archive-way--needs' : ''}">${way.tone ? icon('triangle-alert') : ''}${words}</p>` : ''}
      ${old ? `<p class="archive-way archive-way--old" role="status"><span>${text('journal.window.archive.old')}</span><button type="button" class="archive-again" data-archive-again>${text('journal.window.shared.shell.boot.button.label.try.again')}</button></p>` : ''}`;
  }

  const LEGEND = {
    fresh: 'journal.window.archive.bar.fresh',
    writing: 'journal.window.archive.bar.writing',
    amber: 'journal.window.archive.bar.amber',
    red: 'journal.window.archive.bar.red',
    unreadable: 'journal.window.archive.bar.unreadable',
    rest: 'journal.window.archive.bar.rest',
  };

  function infoBox(now, open) {
    const drawn = new Set(stars().bar(now).flatMap((part) => part.pieces.map((piece) => piece.kind)));
    const rows = Object.keys(LEGEND).filter((kind) => ['fresh', 'writing', 'rest'].includes(kind) || drawn.has(kind));
    return `<div class="archive-info-box" id="archive-info-box" role="region" aria-label="${text('journal.window.archive.bar.title')}"${open ? '' : ' hidden'}>
      <h2>${text('journal.window.archive.bar.title')}</h2>
      <p>${text('journal.window.archive.bar.how')}</p>
      <ul>${rows.map((kind) => `<li><i class="archive-swatch archive-bar-${kind}" aria-hidden="true"></i><span>${text(LEGEND[kind])}</span></li>`).join('')}</ul>
      <p>${text('journal.window.archive.bar.lowest')}</p>
      <p>${keptLink()}</p>
      <button type="button" class="archive-button" data-archive-info-close>${text('journal.window.archive.bar.close')}</button>
    </div>`;
  }

  // Before it is on: what it is for, what it takes, and the way to turn it on.
  function about(was, now) {
    if (was && was.bundles && was.since) return global.SolArchiveOff.about(was, now);
    const point = (title, line) => `<li><h2>${text(title)}</h2><p>${text(line)}</p></li>`;
    return `<h1 class="page-title" tabindex="-1">${text('journal.window.view.archive.label')}</h1>
      <p class="archive-lede">${text('journal.window.archive.about.lede')}</p>
      ${global.SolArchiveOldKey.allCard(now)}<p class="archive-card archive-what">${text('journal.window.archive.about.what')}</p>
      <ul class="archive-points">
        ${point('journal.window.archive.about.whole.title', 'journal.window.archive.about.whole')}
        ${point('journal.window.archive.about.alongside.title', 'journal.window.archive.about.alongside')}
        ${point('journal.window.archive.about.inside.title', 'journal.window.archive.about.inside')}
        ${point('journal.window.archive.about.safe.title', 'journal.window.archive.about.safe')}
      </ul>
      <div class="archive-card"><h2>${text('journal.window.archive.about.need.title')}</h2>
        <p>${text('journal.window.archive.about.need')}</p><p>${text('journal.window.archive.join.about')}</p></div>
      <div class="archive-actions"><a class="archive-button archive-button--main" href="${urlFor('setup')}" data-archive-page="setup">${text('journal.window.archive.about.on')}</a></div>`;
  }

  // As long as the key hasn't been tested, or has to be again, the way to it is
  // on both pages.
  const keyButton = (now) => (global.SolArchiveKey.wanted(now)
    ? `<div class="archive-actions"><a class="archive-button archive-button--main" href="${urlFor('key')}" data-archive-page="key">${text(now.key.state === 'untested' ? 'journal.window.archive.key.go' : 'journal.window.archive.key.go.again')}</a></div>` : '');

  // The way in is the main button once nothing about the key is asked first.
  const bringButton = (now) => `<div class="archive-actions"><a class="archive-button${global.SolArchiveKey.wanted(now) ? '' : ' archive-button--main'}" href="${urlFor('bring')}" data-archive-page="bring">${text('journal.window.archive.bring.go')}</a></div>`;

  function place(now, part) {
    const s = stars();
    const all = (now.bar && now.bar.of) || 0;
    const has = ['fresh', 'amber', 'red'].reduce((sum, kind) => sum + (part[kind] || 0), 0);
    // What this journal had there says nothing once another one uses the drive.
    const taken = global.SolArchiveJoin.taken(now, part.place) ? text('journal.window.archive.why.taken', [['place', part.name]]) : '';
    const left = global.SolArchiveJoin.lacks(now, part.place) ? text('journal.window.archive.kept.unread') : '';
    const held = left && !has ? '' : !all ? text('journal.window.archive.kept.nothing')
      : has >= all ? text('journal.window.archive.kept.all', [['size', s.size(all)]])
        : text('journal.window.archive.kept.some', [['size', s.size(has)], ['all', s.size(all)]]);
    const kind = part.kind === 'internal' ? 'journal.window.archive.kept.inside' : 'journal.window.archive.kept.external';
    return `<div class="archive-card archive-place">
      ${icon('hard-drive')}
      <div class="archive-place-name"><h2>${global.SolArchiveLook.linkTo(global.SolArchiveDrive.at(part.place), esc(part.name))}</h2><p>${text(kind)}</p></div>
      ${part.checked && !taken ? `<p class="archive-place-checked">${text('journal.window.archive.kept.checked', [['day', s.day(part.checked)]])}</p>` : ''}
      ${barRow({ bar: { of: all, parts: taken ? [] : [part] } })}
      ${(taken ? [taken] : [held, left]).filter(Boolean).map((words) => `<p class="archive-place-held">${words}</p>`).join('')}${part.there || taken || stars().ahead(now, part.place) ? '' : `
      <p class="archive-place-held">${text('journal.window.archive.kept.away')}</p>`}
    </div>`;
  }

  // Nothing is on the drive, so another one can take its place.
  const untouched = (now) => stars().parts(now).length > 0
    && stars().parts(now).every((part) => !global.SolArchiveJoin.lacks(now, part.place) && ['fresh', 'amber', 'red', 'writing', 'unreadable'].every((kind) => !part[kind]));

  function kept(now) {
    return `<a class="sol-parent" href="${urlFor('')}" data-archive-page="">${text('journal.window.view.archive.label')}</a>
      <h1 class="page-title" tabindex="-1">${text('journal.window.archive.kept.title')}</h1>
      ${keyButton(now)}${stars().parts(now).map((part) => place(now, part)).join('')}
      ${untouched(now) ? `<div class="archive-actions"><a class="archive-button" href="${urlFor('setup')}" data-archive-page="setup">${text('journal.window.archive.setup.another')}</a></div>` : ''}`;
  }

  function earn() {
    const rung = (lit, spoken, line) => `<li><span class="visually-hidden">${text(spoken)}</span>${starRow(lit, { small: true, only: true })}<span>${text(line)}</span></li>`;
    return `<h2 class="archive-section">${text('journal.window.archive.kept.earn')}</h2>
      <ul class="archive-rungs">
        ${rung(2, 'journal.window.archive.kept.two', 'journal.window.archive.kept.two.line')}
        ${rung(1, 'journal.window.archive.kept.one', 'journal.window.archive.kept.one.line')}
      </ul>
      <p class="archive-note">${text('journal.window.archive.kept.limit')}</p>
      <p class="archive-note">${text('journal.window.archive.bar.lowest')}</p>`;
  }

  function mount(ctx) {
    const doc = global.document;
    const root = doc.getElementById('archive-root');
    let now = null;
    let page = pageFrom(global.location.search);
    let bundle = bundleFrom(global.location.search);
    let open = false;
    let reading = null;
    let again = null;
    let readAt = 0;
    let goodAt = 0;
    let missed = 0;
    let drawn = { top: '', lines: '', body: '' };
    let panel = null; // what the owner is answering, and the page it is on
    let reported = '';
    let gone = false;
    // What each entry of the history has open and where it stands, so that the
    // way back finds it as it was.
    const entries = new Map();
    let at = entryOf();
    let arriving = null; // where a page goes once what it reads is here

    const say = (state) => {
      if (state === reported) return;
      reported = state;
      ctx.ready(state);
    };

    const zone = (name) => root.querySelector(`[data-archive-zone="${name}"]`);
    const HOLDS = ['data-archive-to', 'data-archive-info', 'data-archive-info-close', 'data-archive-again', 'data-archive-page', 'data-archive-bundle', 'href'];

    // The strip, the lines under it and the page are drawn apart, each only when
    // it changed. So a read every two seconds takes nobody's focus or place, and
    // nothing above a question touches what the owner has answered so far. A
    // control that is drawn again keeps the focus it had.
    function put(name, html) {
      if (drawn[name] === html) return;
      const box = zone(name);
      const at = doc.activeElement;
      const held = at && box.contains(at) ? HOLDS.find((one) => at.hasAttribute(one)) : '';
      const value = held ? at.getAttribute(held) : '';
      drawn[name] = html;
      box.innerHTML = html;
      if (held) box.querySelector(value ? `[${held}="${global.CSS.escape(value)}"]` : `[${held}]`)?.focus({ preventScroll: true });
    }

    // Turning it on, or a first drive that turned out to be the wrong one. The
    // page that says it worked stays until the owner goes on.
    function asking(on) {
      const done = panel?.page === page && panel.finished();
      // A drive with a newer key than the journal's is used again there too.
      if (page === 'setup' && (!on || untouched(now) || !stars().parts(now).length || stars().newer(now).length || global.SolArchiveJoin.had(now) || global.SolArchiveJoin.unread(now).length || done)) return 'setup';
      if (!on) return '';
      if (page === 'key') return global.SolArchiveKey.known(now) || done ? 'key' : 'front';
      return ['kept', 'bring', 'bundle', 'parts', 'inside', 'drive', 'out', 'lost', 'off'].includes(page) ? page : 'front';
    }
    const PANELS = {
      front: { title: 'journal.window.view.archive.label', mount: (...all) => global.SolArchiveList.mount(...all) },
      inside: { title: 'journal.window.archive.bundle.title', mount: (...all) => global.SolArchiveInside.mount(...all) },
      parts: { title: 'journal.window.archive.parts.title', mount: (...all) => global.SolArchiveParts.mount(...all) },
      drive: { title: 'journal.window.archive.drive.title', mount: (...all) => global.SolArchiveDrive.mount(...all) },
      kept: { title: 'journal.window.archive.kept.title', mount: (...all) => global.SolArchiveKept.mount(...all) },
      out: { title: 'journal.window.archive.out.take.title', mount: (...all) => global.SolArchiveOut.mount(...all) },
      lost: { title: 'journal.window.archive.lost.title.several', mount: (...all) => global.SolArchiveLost.mount(...all) },
      off: { title: 'journal.window.archive.off.title', mount: (...all) => global.SolArchiveOff.mount(...all) },
      setup: { title: 'journal.window.archive.setup.title', mount: (...all) => global.SolArchiveSetup.mount(...all) },
      key: { title: 'journal.window.archive.key.title', mount: (...all) => global.SolArchiveKey.mount(...all) },
      bring: { title: 'journal.window.archive.bring.title', mount: (...all) => global.SolArchiveBring.mount(...all) },
      bundle: { title: 'journal.window.archive.bundle.title', mount: (...all) => global.SolArchiveBundle.mount(...all) },
    };
    // What a page can do outside itself: open a bundle, or go back to the front.
    const HOST = {
      now: () => now,
      refresh: () => read({ fresh: true }),
      names: new Map(), // what bundles are called, as far as the pages have read
      kept: () => at,
      move,
      drawn() {
        if (panel) entitle();
        arrive();
      },
      buttons: (state) => `${keyButton(state)}${bringButton(state)}<div class="archive-actions">${keptLink()}</div>`,
      open(id, { replace = false } = {}) {
        if (gone) return;
        if (replace) move(urlFor('bundle', id));
        else move(urlFor('bundle', id), { push: true, way: { link: true } });
        show('bundle', id);
        read({ fresh: true });
      },
      addPart(id) {
        move(urlFor('bring', id), { push: true, way: { link: true } });
        show('bring', id);
      },
      leave() {
        if (gone) return;
        up(urlFor(''));
      },
      // To another page of this view, in place of this one or on top of it.
      go(url, { replace = false } = {}) {
        if (gone) return;
        move(url, replace ? {} : { push: true, way: { link: true } });
        show(pageFrom(global.location.search), bundleFrom(global.location.search));
      },
      up(url) {
        if (!gone) up(url);
      },
    };
    // The next page gets a box of its own, so nothing of this one answers in it.
    function close() {
      if (panel) drawn.body = '';
      panel?.go();
      panel = null;
    }

    // The newest entry with this address, for a way up that goes back to it. The
    // front page is the list as the owner left it, with its filter and words.
    const isFront = (url) => pageFrom(new URL(url, global.location.origin).search) === '';
    const last = (url) => [...entries.values()].findLast((one) => (url === urlFor('') ? isFront(one.url) : one.url === url));
    function entryId() { return global.history.state?.solRoute?.id || global.location.href; }
    function entryOf() {
      const id = entryId();
      const one = entries.get(id) || { url: global.location.pathname + global.location.search };
      // Last in line is where the owner was last, not what was opened last.
      entries.delete(id);
      entries.set(id, one);
      if (entries.size > REMEMBERED) entries.delete(entries.keys().next().value);
      return one;
    }
    // On a page that was opened by its address, the shell names the entry only
    // after this view is there. While a way back is held, the browser is on
    // another entry already, and that one isn't this page's.
    function settle() {
      if (global.location.pathname + global.location.search !== at.url || entries.get(entryId()) === at) return;
      for (const [id, one] of entries) if (one === at) entries.delete(id);
      entries.set(entryId(), at);
    }
    // A page on its way to where it stood isn't there yet, and keeps that place.
    const stand = () => { if (!arriving) at.y = global.scrollY; };
    function move(url, { push = false, way = {} } = {}) {
      settle();
      stand();
      if (push) ctx.history.push(url, way);
      else ctx.history.replace(url);
      at = entryOf();
      at.url = url;
    }
    function up(url) {
      const before = last(url);
      const to = before ? before.url : url;
      move(to, { push: true, way: { back: true } });
      Object.assign(at, before, { url: to });
      const { search } = new URL(to, global.location.origin);
      show(pageFrom(search), bundleFrom(search), { back: true });
    }
    // To where the page stood, on the link it was left by, once its rows are here.
    function arrive() {
      if (!arriving) return;
      // By now the owner is somewhere on the page already.
      if (Date.now() >= arriving.until) { arriving = null; return; }
      const { y, on } = arriving;
      const link = on && `a[href="${global.CSS.escape(on)}"]`;
      // The line under the stars can lead to the same place as a row.
      const row = link && zone('body').querySelector(link);
      if (panel?.ready && !panel.ready(Boolean(row))) return;
      arriving = null;
      if (link) (row || root.querySelector(link))?.focus({ preventScroll: true });
      global.scrollTo(0, y || 0);
    }

    function draw() {
      settle();
      if (!zone('body')) {
        root.innerHTML = `<div class="archive-zone" data-archive-zone="top"></div><div class="archive-zone" data-archive-zone="lines"></div><div class="page-frame archive-page" data-archive-zone="body"></div>`;
        drawn = { top: '', lines: '', body: '' };
      }
      const on = now.archive === 'on';
      const asks = asking(on);
      ctx.bodyClass(STRIP_CLASS, on);
      say('content');
      put('top', on ? strip(now, { open }) : '');
      put('lines', on ? lines(now, { old: missed > 1 && Date.now() - goodAt > OLD_AFTER_MS }) : '');
      if (panel && panel.page !== asks) close();
      if (panel) panel.draw();
      else if (asks) {
        put('body', `${['front', 'kept', 'inside', 'parts', 'drive', 'out', 'lost', 'off'].includes(asks) ? '' : `<a class="sol-parent" href="${urlFor('')}" data-archive-page="">${text('journal.window.view.archive.label')}</a>`}<div data-archive-panel="${asks}"></div>`);
        panel = { page: asks, ...PANELS[asks].mount(root.querySelector('[data-archive-panel]'), ctx, { ...HOST, bundle }) };
      } else put('body', about(now.was, now));
      entitle();
      measure();
      arrive();
    }

    // What the page is about is often only known once it has been read.
    function entitle() {
      ctx.title(panel?.title?.() || global.JournalI18n.render(panel ? PANELS[panel.page].title : 'journal.window.view.archive.label'));
    }

    // What the keyboard reaches stops below the strip, not under it.
    function measure() {
      const bar = root.querySelector('[data-archive-strip]');
      if (bar && typeof bar.getBoundingClientRect === 'function') {
        root.ownerDocument.documentElement.style.setProperty('--archive-strip-height', `${Math.ceil(bar.getBoundingClientRect().height)}px`);
      }
    }

    // Asked again every while, so it is drawn once: the owner may be on its button.
    function failed(error) {
      if (reported === 'error') return;
      ctx.bodyClass(STRIP_CLASS, false);
      root.innerHTML = `<div class="page-frame archive-page"><h1 class="page-title" tabindex="-1">${text('journal.window.view.archive.label')}</h1>${global.SurfaceState.error({
        heading: global.JournalI18n.render('journal.window.archive.failed'),
        serverMessage: global.SurfaceState.serverMessageFrom ? global.SurfaceState.serverMessageFrom(error) : '',
        detail: error,
        retry: true,
      })}</div>`;
      say('error');
    }

    // What's asked for while an answer is out is asked again after it: that one
    // can be from before whatever just happened.
    function read({ fresh = false } = {}) {
      if (!reading) {
        reading = ask(fresh).finally(() => { reading = null; });
        return reading;
      }
      const next = () => { again = null; return gone ? undefined : read({ fresh: true }); };
      again = again || reading.then(next, next);
      return again;
    }

    async function ask(fresh) {
      readAt = Date.now();
      try {
        const answer = await ctx.read(NOW, { fresh });
        if (gone) return;
        if (!answer || !['on', 'can_turn_on'].includes(answer.archive)) throw new Error('archive answered without a state');
        now = answer;
        goodAt = Date.now();
        missed = 0;
        // It's off now, and the page that asked about that is over.
        if (page === 'off' && now.archive !== 'on') { move(urlFor('')); close(); page = ''; }
        draw();
      } catch (error) {
        if (gone) return;
        missed += 1;
        if (now) draw();
        else failed(error);
      }
    }

    function show(next, id = '', { back = false } = {}) {
      if (next !== page || id !== bundle || ['inside', 'drive', 'out', 'lost'].includes(next)) close();
      page = next;
      bundle = id;
      open = false;
      arriving = null;
      if (!now) return;
      draw();
      global.scrollTo(0, 0);
      (root.querySelector('.page-title') || root).focus?.({ preventScroll: true });
      if (back && (at.y || at.on)) {
        arriving = { y: at.y, on: at.on, until: Date.now() + ARRIVES_MS };
        arrive();
      }
      // What was on its way can have gone on since.
      if (page === '') read({ fresh: true });
    }

    function setInfo(next) {
      open = next;
      draw();
      root.querySelector('[data-archive-info]')?.focus({ preventScroll: true });
    }

    ctx.on(root, 'click', (event) => {
      const own = event.target.closest('a[data-archive-bundle]');
      const link = own || event.target.closest('a[data-archive-page], a[data-archive-look]');
      if (link) {
        if (event.defaultPrevented || event.button || event.metaKey || event.ctrlKey || event.shiftKey || event.altKey) return;
        event.preventDefault();
        // The stars can lead to the page that's open.
        if (link.hasAttribute('data-archive-to') && link.getAttribute('href') === global.location.pathname + global.location.search) return;
        at.on = link.getAttribute('href');
        if (link.hasAttribute('data-archive-up')) { up(at.on); return; }
        if (link.hasAttribute('data-archive-look')) {
          move(at.on, { push: true, way: { link: true } });
          show(pageFrom(global.location.search), bundleFrom(global.location.search));
          return;
        }
        if (own) {
          const id = own.getAttribute('data-archive-bundle');
          if (page !== 'bundle' || id !== bundle) HOST.open(id);
          return;
        }
        const to = link.getAttribute('data-archive-page');
        if (to === page) return;
        // The way up goes back over the entry that opened the page.
        if (!to) { up(urlFor('')); return; }
        move(urlFor(to), { push: true, way: { link: true } });
        show(to);
        return;
      }
      if (event.target.closest('[data-archive-info-close]')) setInfo(false);
      else if (event.target.closest('[data-archive-info]')) setInfo(!open);
      else if (event.target.closest('[data-archive-again], .surface-state-retry')) read({ fresh: true });
    });
    ctx.on(doc, 'keydown', (event) => {
      if (event.key === 'Escape' && open) setInfo(false);
    });
    // Whoever scrolls or presses something is where they want to be.
    for (const type of ['wheel', 'touchmove', 'pointerdown', 'keydown']) ctx.on(doc, type, () => { arriving = null; }, { passive: true });
    ctx.on(global, 'popstate', () => {
      // Nothing has moved yet, so this is where the page that's left stood.
      stand();
      const from = at.url;
      at = entryOf();
      const [to, id] = [pageFrom(global.location.search), bundleFrom(global.location.search)];
      // Folders in the picker share one address, and the list has many.
      if (to === page && id === bundle && panel?.popped && (to !== 'out' || at.url === from)) {
        panel.popped();
        if (to === '') { arriving = { ...at, until: Date.now() + ARRIVES_MS }; arrive(); }
      } else show(to, id, { back: true });
    });
    ctx.on(global, 'resize', measure);
    ctx.onDispose(() => {
      gone = true;
      close();
      root.ownerDocument.documentElement.style.removeProperty('--archive-strip-height');
    });

    root.innerHTML = `<div class="page-frame archive-page"><h1 class="page-title" tabindex="-1">${text('journal.window.view.archive.label')}</h1>${global.SurfaceState.loading({ text: global.JournalI18n.render('journal.window.archive.loading'), busy: false })}</div>`;
    read();
    ctx.visibleInterval(() => {
      panel?.tick();
      const due = stars().moving(now) ? 0 : missed ? AGAIN_MS : QUIET_MS;
      if (!reading && Date.now() - readAt >= due) read({ fresh: true });
    }, TICK_MS);
  }

  const api = { mount, pageFrom, bundleFrom, urlFor, starRow, strip, lines, about, kept, earn, TICK_MS, AGAIN_MS, QUIET_MS, OLD_AFTER_MS };
  if (typeof module !== 'undefined' && module.exports) module.exports = api;
  global.SolArchivePage = api;
  // It opens from "more" even when its one read fails, so it can say so itself.
  if (global.SolViews) global.SolViews.register('archive', { needs: async () => {}, mount });
})(typeof window !== 'undefined' ? window : globalThis);
