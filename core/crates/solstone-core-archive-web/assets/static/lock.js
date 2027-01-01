// SPDX-License-Identifier: AGPL-3.0-only
// Copyright (c) 2026 sol pbc

// A locked zip's password: giving it, and later the one that was saved. It's in
// the field, or on the page while an owner looks at it, and in the one request
// that carries it. It's never in the page's state, its markup or its address.
(function (global) {
  'use strict';

  const look = global.SolArchiveLook;
  const { text, icon, codeOf, list } = look;

  const FIELD = 'archive-lock-password';
  // The button that shows it and then hides it, so whoever is on it stays there.
  const see = (busy = false) => ` id="archive-lock-see"${busy ? ' aria-busy="true"' : ''}`;
  const SAID = {
    source_gone: 'journal.window.archive.lock.gone',
    source_changed: 'journal.window.archive.lock.changed',
    quiet: 'journal.window.archive.lock.quiet',
  };
  const sends = (value = {}) => ({ method: 'POST', headers: { 'Content-Type': 'application/json' }, body: JSON.stringify(value), bounds: global.READ_BOUNDS.read, noAuthRedirect: true });
  const button = (act, label, main = false, more = '') => `<button type="button"${more} class="archive-button${main ? ' archive-button--main' : ''}" data-bundle="${act}">${label}</button>`;
  const fresh = () => ({ show: false, save: false, say: '', busy: false, opened: '', openedAt: 0, moved: false, shown: false, asking: false, removed: null });

  const waits = (bundle) => Boolean(bundle && bundle.reading && bundle.reading.waits && bundle.reading.waits.why === 'password');

  function form(lock) {
    const check = (name, label) => `<label class="archive-key-show"><input type="checkbox" id="archive-lock-${name}" data-lock="${name}"${lock[name] ? ' checked' : ''}>${label}</label>`;
    return `<form data-lock-form autocomplete="off">
      <div class="archive-field"><label for="${FIELD}">${text('journal.window.archive.lock.field')}</label>
        <input id="${FIELD}" type="text"${lock.show ? '' : ' class="is-hidden"'} autocomplete="off" autocapitalize="off" autocorrect="off" spellcheck="false" writingsuggestions="false" data-1p-ignore data-lpignore="true" aria-describedby="archive-lock-say"></div>
      ${check('show', text('journal.window.archive.key.show'))}
      ${check('save', text('journal.window.archive.lock.save'))}
      ${lock.save ? `<p class="archive-note">${text('journal.window.archive.lock.save.what')}</p>` : ''}
      <p class="archive-key-say" id="archive-lock-say" role="alert">${lock.say ? text(lock.say) : ''}</p>
      <div class="archive-actions"><button type="submit" id="archive-lock-open" class="archive-button archive-button--main"${lock.busy ? ' aria-busy="true"' : ''}>${text('journal.window.archive.lock.open')}</button></div></form>`;
  }

  // It was the right one. The zip goes on by itself from here.
  const opened = (lock) => `<div class="archive-card" role="status"><p>${text(lock.opened === 'saved' ? 'journal.window.archive.lock.right.saved' : 'journal.window.archive.lock.right')}</p></div>`;

  const nameless = () => global.JournalI18n.render('journal.window.archive.setup.nameless');
  // Which drives have it still, and that older backups can.
  const still = (places, backup) => `${places.map((one) => `<p>${text(one.lost ? 'journal.window.archive.lock.place.lost' : 'journal.window.archive.lock.place', [['place', one.name || nameless()]])}</p>`).join('')}
    ${backup ? `<p>${text('journal.window.archive.lock.backup')}</p>` : ''}`;

  // On the page of a bundle that is in: the password saved with it, or where one
  // that was removed still is.
  function card(bundle, lock, asked) {
    const it = bundle.password;
    if (asked || (it && it.removing)) return `<div class="archive-card" role="status"><h2>${text('journal.window.archive.lock.removing')}</h2></div>`;
    if (it && it.saved) {
      return `<div class="archive-card archive-lock"><h2>${icon('lock')}<span>${text('journal.window.archive.lock.saved.title')}</span></h2>
        <p>${text('journal.window.archive.lock.saved')}</p>
        ${lock.shown ? '<p class="archive-lock-shown" data-lock-shown></p>' : ''}
        ${lock.say ? `<p class="archive-note" role="alert">${text(lock.say)}</p>` : ''}
        <div class="archive-actions">${lock.shown ? button('lock_hide', text('journal.window.archive.lock.hide'), false, see()) : button('lock_show', text('journal.window.archive.lock.show'), false, see(lock.asking))}
          ${button('lock_remove', text('journal.window.archive.lock.remove'))}</div></div>`;
    }
    if (!it && !lock.removed) return '';
    const places = it ? list(it.still_on) : [];
    return `<div class="archive-card"${lock.removed ? ' role="status"' : ''}><h2>${text('journal.window.archive.lock.removed')}</h2>
      <p>${text(places.length ? 'journal.window.archive.lock.gone.journal' : 'journal.window.archive.lock.gone.all')}</p>
      ${still(places, it ? it.backup : lock.removed.backup)}</div>`;
  }

  function removing(bundle) {
    const it = bundle.password || {};
    const places = list(bundle.places).filter((one) => ['saved', 'lost'].includes(one.state)).map((one) => ({ name: one.name, lost: one.state === 'lost' }));
    return `${look.head(text('journal.window.archive.lock.remove.title'))}
      <div class="archive-card"><p>${text('journal.window.archive.lock.remove.what')}</p>
        <p>${text('journal.window.archive.lock.remove.now')}</p>${still(places, it.backup)}</div>
      <div class="archive-actions">${button('lock_remove_yes', text('journal.window.archive.lock.remove.yes'))}${button('no', text('journal.window.archive.remove.keep'), true)}</div>`;
  }

  // `page` is the bundle's page: what it shows now, a way to draw it again, and a
  // way to hear from the journal anew.
  function mount(box, ctx, page) {
    const lock = page.lock;
    let gone = false;
    let turn = 0; // the newest time it was asked for or taken away
    const field = () => box.querySelector(`#${FIELD}`);
    const pane = () => box.querySelector('[data-lock-shown]');

    // Around each new drawing of the page. Nothing is kept of it in between.
    function carry() {
      const typed = field() ? field().value : '';
      const shown = pane() ? pane().textContent : '';
      return () => {
        if (field()) field().value = typed;
        if (pane()) pane().textContent = shown;
        // Another question took its place, so it isn't shown anymore.
        else if (lock.shown) clear();
      };
    }

    function clear() {
      if (field()) field().value = '';
      if (pane()) pane().textContent = '';
      lock.shown = false;
      turn += 1;
      lock.asking = false;
    }

    // Everything that leaves this page or covers it empties it.
    function cover() {
      clear();
      lock.say = '';
      page.draw();
    }

    function say(id) {
      lock.say = id;
      page.draw();
      field()?.focus();
    }

    // Trying one changes nothing, so the owner can press again freely. A zip may
    // have spaces in its password, so it's sent exactly as it was typed.
    async function give() {
      const password = field() ? field().value : '';
      if (lock.busy) return;
      if (!password) { say('journal.window.archive.key.empty'); return; }
      const save = lock.save;
      Object.assign(lock, { busy: true, say: '' });
      page.draw();
      let right;
      let code = '';
      try {
        const answer = await ctx.write(`${page.url}/password`, sends({ password, save }));
        right = answer && answer.right;
      } catch (error) {
        if ([400, 403, 404, 409].includes(error && error.status)) code = codeOf(error) || 'refused';
      }
      if (gone) return;
      lock.busy = false;
      if (right === true) {
        clear();
        Object.assign(lock, { opened: save ? 'saved' : 'open', openedAt: Date.now(), moved: false });
        page.draw();
        await page.readAnew();
        return;
      }
      if (right === false) { say('journal.window.archive.lock.wrong'); return; }
      if (SAID[code]) { say(SAID[code]); return; }
      // Another window may have given it, or nobody can say. The journal can.
      await page.readAnew();
      if (gone || !waits(page.bundle())) return;
      // A lock may have emptied the field meanwhile.
      say(!field() || !field().value ? 'journal.window.archive.key.empty' : code ? 'journal.window.archive.bundle.refused.now' : 'journal.window.archive.key.answer');
    }

    // An answer that comes after the page was covered, left or told to hide it is
    // dropped.
    async function show() {
      if (lock.asking) return;
      const mine = ++turn;
      Object.assign(lock, { asking: true, say: '' });
      page.draw();
      try {
        const answer = await ctx.write(`${page.url}/password/show`, sends());
        if (mine !== turn) return;
        if (global.solDashboardLock?.covered === true) { clear(); page.draw(); return; }
        if (!answer || typeof answer.password !== 'string') throw new Error('no password was shown');
        Object.assign(lock, { asking: false, shown: true });
        page.draw();
        if (pane()) pane().textContent = answer.password;
        else clear();
      } catch (error) {
        if (mine !== turn) return;
        lock.asking = false;
        lock.say = codeOf(error) === 'unreadable' ? 'journal.window.archive.lock.show.damaged' : 'journal.window.archive.lock.show.failed';
        page.draw();
      }
    }

    // What the journal says about the bundle settles what was said here before.
    function heard(bundle, lasts) {
      if (lock.opened && !waits(bundle)) lock.moved = true;
      if (lock.opened && waits(bundle) && (lock.moved || Date.now() - lock.openedAt >= lasts)) lock.opened = '';
      if ((lock.shown || lock.asking) && !(bundle.password && bundle.password.saved)) clear();
    }

    ctx.on(global, 'sol-dashboard-pin-needed', cover);
    ctx.on(global, 'pagehide', cover);
    return {
      field,
      carry,
      give,
      heard,
      check(name, on) {
        if (!['show', 'save'].includes(name)) return;
        lock[name] = on;
        page.draw();
      },
      press(act) {
        if (act === 'lock_show') show();
        else if (act === 'lock_hide') { clear(); page.draw(); }
      },
      go() { clear(); gone = true; },
    };
  }

  const api = { fresh, waits, form, opened, card, removing, mount };
  if (typeof module !== 'undefined' && module.exports) module.exports = api;
  global.SolArchiveLock = api;
})(typeof window !== 'undefined' ? window : globalThis);
