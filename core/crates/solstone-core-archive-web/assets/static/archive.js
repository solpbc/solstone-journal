// SPDX-License-Identifier: AGPL-3.0-only
// Copyright (c) 2026 sol pbc

(function (global) {
  'use strict';

  const OWN_PATH = '/app/archive/';
  const NOW = '/app/archive/api/now';
  const COMING = '/app/archive/api/bundles?state=queued,reading,saving,refused,damaged';
  const STRIP_CLASS = 'archive-strip-shown';
  // Something is being written or is on its way in, or nothing is.
  const TICK_MS = 2000;
  const QUIET_MS = 30000;
  // One read that doesn't answer is asked again and nothing to tell. Two, and
  // this long without an answer, is.
  const AGAIN_MS = 10000;
  const OLD_AFTER_MS = 20000;
  const STAR = 'M12 1.8l3.1 6.6 7.1.9-5.2 5 1.3 7.1L12 17.9l-6.3 3.5L7 14.3l-5.2-5 7.1-.9z';

  const stars = () => global.SolArchiveStars;
  const text = (id, args) => global.JournalI18n.renderHtml(id, args);
  const esc = (value) => global.AppServices.escapeHtml(value);
  const icon = (name) => `<span class="archive-icon" aria-hidden="true">${global.ConveyIcons.svg(name)}</span>`;

  // The pages of this view, each an address of its own. Anything else is the
  // front page.
  const PAGES = ['kept', 'setup', 'key', 'bring'];
  const ID = /^[\w-]{1,64}$/;

  // One bundle has an address too, and so does the part that one is missing.
  function pageFrom(search) {
    const given = new URLSearchParams(search);
    const page = given.get('page');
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
    const see = next[0] === 'journal.window.archive.next.look' ? '' : ` ${global.JournalI18n.render('journal.window.archive.strip.open')}`;
    return `<div class="archive-strip" data-archive-strip>
        <a class="archive-strip-link" href="${urlFor('kept')}" data-archive-page="kept" aria-label="${esc(`${whole}${see}`)}">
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
    return `${way ? `<p class="archive-way${way.tone ? ' archive-way--needs' : ''}">${way.tone ? icon('triangle-alert') : ''}${words}</p>` : ''}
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
      <button type="button" class="archive-button" data-archive-info-close>${text('journal.window.archive.bar.close')}</button>
    </div>`;
  }

  // Before it is on: what it is for, what it takes, and the way to turn it on.
  function about() {
    const point = (title, line) => `<li><h2>${text(title)}</h2><p>${text(line)}</p></li>`;
    return `<h1 class="page-title" tabindex="-1">${text('journal.window.view.archive.label')}</h1>
      <p class="archive-lede">${text('journal.window.archive.about.lede')}</p>
      <p class="archive-card archive-what">${text('journal.window.archive.about.what')}</p>
      <ul class="archive-points">
        ${point('journal.window.archive.about.whole.title', 'journal.window.archive.about.whole')}
        ${point('journal.window.archive.about.alongside.title', 'journal.window.archive.about.alongside')}
        ${point('journal.window.archive.about.inside.title', 'journal.window.archive.about.inside')}
        ${point('journal.window.archive.about.safe.title', 'journal.window.archive.about.safe')}
      </ul>
      <div class="archive-card"><h2>${text('journal.window.archive.about.need.title')}</h2>
        <p>${text('journal.window.archive.about.need')}</p>
        <p>${text('journal.window.archive.about.out')}</p></div>
      <div class="archive-actions"><a class="archive-button archive-button--main" href="${urlFor('setup')}" data-archive-page="setup">${text('journal.window.archive.about.on')}</a></div>`;
  }

  // As long as the key hasn't been tested, or has to be again, the way to it is
  // on both pages.
  const keyButton = (now) => (global.SolArchiveKey.wanted(now)
    ? `<div class="archive-actions"><a class="archive-button archive-button--main" href="${urlFor('key')}" data-archive-page="key">${text(now.key.state === 'untested' ? 'journal.window.archive.key.go' : 'journal.window.archive.key.go.again')}</a></div>` : '');

  const STATES = {
    queued: 'journal.window.archive.front.way.queued',
    reading: 'journal.window.archive.front.way.reading',
    saving: 'journal.window.archive.front.way.saving',
  };

  // What is on its way in, each with how far it is and the way to its page. One
  // that couldn't come in says why on its own page, and goes once that is read.
  function onItsWay(rows) {
    const line = (one) => (one.needs_you ? text('journal.window.archive.front.way.needs')
      : one.state === 'saving' && Number.isFinite(one.percent) ? text('journal.window.archive.front.way.percent', [['percent', String(one.percent)]])
        : text(STATES[one.state] || STATES.queued));
    const row = (one, mark, said) => `<li class="archive-source">${mark}<div>${bundleLink(one.id, esc(one.name || global.JournalI18n.render('journal.window.archive.bundle.nameless')))}${said ? `<span>${said}</span>` : ''}</div></li>`;
    const list = (title, all, draw) => (all.length ? `<h2 class="archive-section">${text(title)}</h2><ul class="archive-sources">${all.map(draw).join('')}</ul>` : '');
    const [off, on] = [true, false].map((refused) => (rows || []).filter((one) => (one.state === 'refused') === refused));
    return `${list('journal.window.archive.front.way', on, (one) => row(one, one.needs_you ? icon('triangle-alert') : icon('hard-drive'), line(one)))}
      ${list('journal.window.archive.front.way.refused', off, (one) => row(one, icon('triangle-alert'), ''))}`;
  }

  // The way in is the main button once nothing about the key is asked first.
  const bringButton = (now) => `<div class="archive-actions"><a class="archive-button${global.SolArchiveKey.wanted(now) ? '' : ' archive-button--main'}" href="${urlFor('bring')}" data-archive-page="bring">${text('journal.window.archive.bring.go')}</a></div>`;

  function front(now, rows) {
    const s = stars();
    const { mine, coming } = s.waits(now);
    // What the journal counts includes what is still on its way in.
    const held = (now.bundles || 0) - mine - coming;
    const names = s.parts(now).map((part) => part.name);
    const head = `<h1 class="page-title" tabindex="-1">${text('journal.window.view.archive.label')}</h1>
      <p class="archive-lede">${text('journal.window.archive.front.lede')}</p>${keyButton(now)}${bringButton(now)}${onItsWay(rows)}`;
    if (held > 0) {
      return `${head}<p class="archive-card">${esc(s.say(['journal.window.archive.front.bundles', { count: held }]))}</p>`;
    }
    return `${head}<div class="archive-card">
      ${coming > 1 ? '' : `<h2>${text(coming ? 'journal.window.archive.front.first.title' : 'journal.window.archive.front.empty.title')}</h2>`}
      <p>${text('journal.window.archive.front.empty.what')}</p>
      <p>${text('journal.window.archive.front.empty.list')}</p>
      ${names.length === 1 ? `<p>${esc(s.say(['journal.window.archive.front.empty.where', { place: names[0] }], { whole: true }))}</p>` : ''}
    </div>`;
  }

  function place(now, part) {
    const s = stars();
    const all = (now.bar && now.bar.of) || 0;
    const has = ['fresh', 'amber', 'red'].reduce((sum, kind) => sum + (part[kind] || 0), 0);
    const held = !all ? text('journal.window.archive.kept.nothing')
      : has >= all ? text('journal.window.archive.kept.all', [['size', s.size(all)]])
        : text('journal.window.archive.kept.some', [['size', s.size(has)], ['all', s.size(all)]]);
    const kind = part.kind === 'internal' ? 'journal.window.archive.kept.inside' : 'journal.window.archive.kept.external';
    return `<div class="archive-card archive-place">
      ${icon('hard-drive')}
      <div class="archive-place-name"><h2>${esc(part.name)}</h2><p>${text(kind)}</p></div>
      ${part.checked ? `<p class="archive-place-checked">${text('journal.window.archive.kept.checked', [['day', s.day(part.checked)]])}</p>` : ''}
      ${barRow({ bar: { of: all, parts: [part] } })}
      <p class="archive-place-held">${held}</p>${part.there ? '' : `
      <p class="archive-place-held">${text('journal.window.archive.kept.away')}</p>`}
    </div>`;
  }

  // Nothing is on the drive, so another one can take its place.
  const untouched = (now) => stars().parts(now).length > 0
    && stars().parts(now).every((part) => ['fresh', 'amber', 'red', 'writing', 'unreadable'].every((kind) => !part[kind]));

  function kept(now) {
    const rung = (lit, spoken, line) => `<li><span class="visually-hidden">${text(spoken)}</span>${starRow(lit, { small: true, only: true })}<span>${text(line)}</span></li>`;
    return `<a class="sol-parent" href="${urlFor('')}" data-archive-page="">${text('journal.window.view.archive.label')}</a>
      <h1 class="page-title" tabindex="-1">${text('journal.window.archive.kept.title')}</h1>
      ${keyButton(now)}${stars().parts(now).map((part) => place(now, part)).join('')}
      ${untouched(now) ? `<div class="archive-actions"><a class="archive-button" href="${urlFor('setup')}" data-archive-page="setup">${text('journal.window.archive.setup.another')}</a></div>` : ''}
      <h2 class="archive-section">${text('journal.window.archive.kept.earn')}</h2>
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
    let coming = null; // the bundles on their way in, for the front page
    let open = false;
    let reading = false;
    let readAt = 0;
    let goodAt = 0;
    let missed = 0;
    let drawn = { top: '', lines: '', body: '' };
    let panel = null; // what the owner is answering, and the page it is on
    let reported = '';
    let gone = false;

    const say = (state) => {
      if (state === reported) return;
      reported = state;
      ctx.ready(state);
    };

    const zone = (name) => root.querySelector(`[data-archive-zone="${name}"]`);
    const HOLDS = ['data-archive-info', 'data-archive-info-close', 'data-archive-again', 'data-archive-page', 'data-archive-bundle'];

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
      if (page === 'setup') return !on || untouched(now) || done ? 'setup' : '';
      if (page === 'key') return on && (global.SolArchiveKey.known(now) || done) ? 'key' : '';
      return on && (page === 'bring' || page === 'bundle') ? page : '';
    }
    const PANELS = {
      setup: { title: 'journal.window.archive.setup.title', mount: (...all) => global.SolArchiveSetup.mount(...all) },
      key: { title: 'journal.window.archive.key.title', mount: (...all) => global.SolArchiveKey.mount(...all) },
      bring: { title: 'journal.window.archive.bring.title', mount: (...all) => global.SolArchiveBring.mount(...all) },
      bundle: { title: 'journal.window.archive.bundle.title', mount: (...all) => global.SolArchiveBundle.mount(...all) },
    };
    // What a page can do outside itself: open a bundle, or go back to the front.
    const HOST = {
      now: () => now,
      refresh: () => read({ fresh: true }),
      open(id, { replace = false } = {}) {
        if (gone) return;
        if (replace) ctx.history.replace(urlFor('bundle', id));
        else ctx.history.push(urlFor('bundle', id), { link: true });
        show('bundle', id);
        read({ fresh: true });
      },
      addPart(id) {
        ctx.history.push(urlFor('bring', id), { link: true });
        show('bring', id);
      },
      leave() {
        if (gone) return;
        ctx.history.push(urlFor(''), { back: true });
        show('');
        read({ fresh: true });
      },
    };
    function close() {
      panel?.go();
      panel = null;
    }

    function draw() {
      if (!zone('body')) {
        root.innerHTML = `<div class="archive-zone" data-archive-zone="top"></div><div class="archive-zone" data-archive-zone="lines"></div><div class="page-frame archive-page" data-archive-zone="body"></div>`;
        drawn = { top: '', lines: '', body: '' };
      }
      const on = now.archive === 'on';
      const asks = asking(on);
      const at = on && page === 'kept' ? 'kept' : '';
      ctx.bodyClass(STRIP_CLASS, on);
      say('content');
      put('top', on ? strip(now, { open }) : '');
      put('lines', on ? lines(now, { old: missed > 1 && Date.now() - goodAt > OLD_AFTER_MS }) : '');
      if (panel && panel.page !== asks) close();
      if (panel) panel.draw();
      else if (asks) {
        put('body', `<a class="sol-parent" href="${urlFor('')}" data-archive-page="">${text('journal.window.view.archive.label')}</a><div data-archive-panel="${asks}"></div>`);
        panel = { page: asks, ...PANELS[asks].mount(root.querySelector('[data-archive-panel]'), ctx, { ...HOST, bundle }) };
      } else put('body', !on ? about() : at === 'kept' ? kept(now) : front(now, coming));
      ctx.title(panel?.title?.() || global.JournalI18n.render(asks ? PANELS[asks].title : at ? 'journal.window.archive.kept.title' : 'journal.window.view.archive.label'));
      measure();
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

    async function read({ fresh = false } = {}) {
      if (reading) return;
      reading = true;
      readAt = Date.now();
      try {
        const answer = await ctx.read(NOW, { fresh });
        if (gone) return;
        if (!answer || !['on', 'can_turn_on'].includes(answer.archive)) throw new Error('archive answered without a state');
        now = answer;
        goodAt = Date.now();
        missed = 0;
        draw();
        if (page === '' && now.archive === 'on') await list();
      } catch (error) {
        if (gone) return;
        missed += 1;
        if (now) draw();
        else failed(error);
      } finally {
        reading = false;
      }
    }

    // The front page's own list. Without it the page still stands.
    async function list() {
      try {
        const answer = await ctx.read(COMING, { fresh: true });
        if (gone || page !== '') return;
        coming = Array.isArray(answer && answer.bundles) ? answer.bundles : [];
        draw();
      } catch { /* The line under the stars still says what is on its way. */ }
    }

    function show(next, id = '') {
      if (next !== page || id !== bundle) close();
      page = next;
      bundle = id;
      open = false;
      if (!now) return;
      draw();
      global.scrollTo(0, 0);
      (root.querySelector('.page-title') || root).focus?.({ preventScroll: true });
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
      const link = own || event.target.closest('a[data-archive-page]');
      if (link) {
        if (event.defaultPrevented || event.button || event.metaKey || event.ctrlKey || event.shiftKey || event.altKey) return;
        event.preventDefault();
        if (own) {
          const id = own.getAttribute('data-archive-bundle');
          if (page !== 'bundle' || id !== bundle) HOST.open(id);
          return;
        }
        const to = link.getAttribute('data-archive-page');
        if (to === page) return;
        // The way up goes back over the entry that opened the page.
        ctx.history.push(urlFor(to), to ? { link: true } : { back: true });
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
    ctx.on(global, 'popstate', () => {
      const [to, id] = [pageFrom(global.location.search), bundleFrom(global.location.search)];
      // Folders in the picker share one address.
      if (to === page && id === bundle && panel?.popped) panel.popped();
      else show(to, id);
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
      if (Date.now() - readAt >= due) read({ fresh: true });
    }, TICK_MS);
  }

  const api = { mount, pageFrom, bundleFrom, urlFor, starRow, strip, lines, about, front, kept, TICK_MS, AGAIN_MS, QUIET_MS, OLD_AFTER_MS };
  if (typeof module !== 'undefined' && module.exports) module.exports = api;
  global.SolArchivePage = api;
  // It opens from "more" even when its one read fails, so it can say so itself.
  if (global.SolViews) global.SolViews.register('archive', { needs: async () => {}, mount });
})(typeof window !== 'undefined' ? window : globalThis);
