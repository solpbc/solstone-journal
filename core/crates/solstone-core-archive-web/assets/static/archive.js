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
  const STAR = 'M12 1.8l3.1 6.6 7.1.9-5.2 5 1.3 7.1L12 17.9l-6.3 3.5L7 14.3l-5.2-5 7.1-.9z';

  const stars = () => global.SolArchiveStars;
  const text = (id, args) => global.JournalI18n.renderHtml(id, args);
  const esc = (value) => global.AppServices.escapeHtml(value);
  const icon = (name) => `<span class="archive-icon" aria-hidden="true">${global.ConveyIcons.svg(name)}</span>`;

  // The pages of this view, each an address of its own. Anything else is the
  // front page.
  const PAGES = ['kept'];

  function pageFrom(search) {
    const page = new URLSearchParams(search).get('page');
    return PAGES.includes(page) ? page : '';
  }

  const urlFor = (page) => (page ? `${OWN_PATH}?page=${page}` : OWN_PATH);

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
  function strip(now, { old = false, open = false } = {}) {
    const s = stars();
    const why = s.why(now);
    const next = s.next(now);
    const way = s.way(now);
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
      </div>
      ${way ? `<p class="archive-way${way.tone ? ' archive-way--needs' : ''}">${way.tone ? icon('triangle-alert') : ''}<span>${esc(s.say(way.words))}</span></p>` : ''}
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

  // Before it is on: what it is for and what it takes. Turning it on gets its
  // button when there is a page behind it.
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
        <p>${text('journal.window.archive.about.out')}</p></div>`;
  }

  function front(now) {
    const s = stars();
    const { mine, coming } = s.waits(now);
    // What the journal counts includes what is still on its way in.
    const held = (now.bundles || 0) - mine - coming;
    const names = s.parts(now).map((part) => part.name);
    const head = `<h1 class="page-title" tabindex="-1">${text('journal.window.view.archive.label')}</h1>
      <p class="archive-lede">${text('journal.window.archive.front.lede')}</p>`;
    if (held > 0) {
      return `${head}<p class="archive-card">${esc(s.say(['journal.window.archive.front.bundles', { count: held }]))}</p>`;
    }
    return `${head}<div class="archive-card">
      <h2>${text(coming ? 'journal.window.archive.front.first.title' : 'journal.window.archive.front.empty.title')}</h2>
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

  function kept(now) {
    const rung = (lit, spoken, line) => `<li><span class="visually-hidden">${text(spoken)}</span>${starRow(lit, { small: true, only: true })}<span>${text(line)}</span></li>`;
    return `<a class="sol-parent" href="${urlFor('')}" data-archive-page="">${text('journal.window.view.archive.label')}</a>
      <h1 class="page-title" tabindex="-1">${text('journal.window.archive.kept.title')}</h1>
      ${stars().parts(now).map((part) => place(now, part)).join('')}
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
    let open = false;
    let reading = false;
    let readAt = 0;
    let goodAt = 0;
    let missed = 0;
    let drawn = '';
    let reported = '';
    let gone = false;

    const say = (state) => {
      if (state === reported) return;
      reported = state;
      ctx.ready(state);
    };

    // Draws only what changed, so a read every two seconds takes nobody's
    // focus or place. A control drawn again keeps the focus it had.
    function draw() {
      const on = now.archive === 'on';
      const body = !on ? about() : page === 'kept' ? kept(now) : front(now);
      const html = `${on ? strip(now, { old: missed > 1 && Date.now() - goodAt > OLD_AFTER_MS, open }) : ''}<div class="page-frame archive-page">${body}</div>`;
      ctx.bodyClass(STRIP_CLASS, on);
      ctx.title(global.JournalI18n.render(on && page === 'kept' ? 'journal.window.archive.kept.title' : 'journal.window.view.archive.label'));
      say('content');
      if (html === drawn) return;
      drawn = html;
      const held = doc.activeElement && root.contains(doc.activeElement)
        ? ['data-archive-info', 'data-archive-info-close', 'data-archive-again', 'data-archive-page'].find((name) => doc.activeElement.hasAttribute(name)) : '';
      const value = held ? doc.activeElement.getAttribute(held) : '';
      root.innerHTML = html;
      if (held) root.querySelector(held === 'data-archive-page' ? `[data-archive-page="${value}"]` : `[${held}]`)?.focus({ preventScroll: true });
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
      drawn = '';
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
      } catch (error) {
        if (gone) return;
        missed += 1;
        if (now) draw();
        else failed(error);
      } finally {
        reading = false;
      }
    }

    function show(next) {
      page = next;
      open = false;
      if (!now) return;
      draw();
      global.scrollTo(0, 0);
      (root.querySelector('.page-title') || root).focus?.({ preventScroll: true });
    }

    function setInfo(next) {
      open = next;
      draw();
      root.querySelector('[data-archive-info]')?.focus({ preventScroll: true });
    }

    ctx.on(root, 'click', (event) => {
      const link = event.target.closest('a[data-archive-page]');
      if (link) {
        if (event.defaultPrevented || event.button || event.metaKey || event.ctrlKey || event.shiftKey || event.altKey) return;
        event.preventDefault();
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
    ctx.on(global, 'popstate', () => show(pageFrom(global.location.search)));
    ctx.on(global, 'resize', measure);
    ctx.onDispose(() => {
      gone = true;
      root.ownerDocument.documentElement.style.removeProperty('--archive-strip-height');
    });

    root.innerHTML = `<div class="page-frame archive-page"><h1 class="page-title" tabindex="-1">${text('journal.window.view.archive.label')}</h1>${global.SurfaceState.loading({ text: global.JournalI18n.render('journal.window.archive.loading'), busy: false })}</div>`;
    read();
    ctx.visibleInterval(() => {
      const due = stars().moving(now) ? 0 : missed ? AGAIN_MS : QUIET_MS;
      if (Date.now() - readAt >= due) read({ fresh: true });
    }, TICK_MS);
  }

  const api = { mount, pageFrom, urlFor, strip, about, front, kept, TICK_MS, AGAIN_MS, QUIET_MS, OLD_AFTER_MS };
  if (typeof module !== 'undefined' && module.exports) module.exports = api;
  // It opens from "more" even when its one read fails, so it can say so itself.
  if (global.SolViews) global.SolViews.register('archive', { needs: async () => {}, mount });
})(typeof window !== 'undefined' ? window : globalThis);
