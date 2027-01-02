// SPDX-License-Identifier: AGPL-3.0-only
// Copyright (c) 2026 sol pbc

// The owner shows that they still have their recovery key. The key is in the
// field and in the one request that asks about it, and nowhere else: not in the
// page's markup, its address, its storage, or what the shell keeps of a change.
(function (global) {
  'use strict';

  const API = '/app/archive/api/';
  const TOOL = 'https://github.com/FiloSottile/age/releases';
  const KEY_FILE = 'journal-recovery-key.txt';

  const text = (id, args) => global.JournalI18n.renderHtml(id, args);
  const plain = (id, args) => global.JournalI18n.render(id, args);
  const esc = (value) => global.AppServices.escapeHtml(value);
  const day = (value) => global.SolArchiveStars.day(value);

  const ASKS = ['untested', 'due', 'overdue'];
  // The key was never shown to work, or it is time to show it again.
  const wanted = (now) => Boolean(now && now.key && ASKS.includes(now.key.state));
  const known = (now) => wanted(now) || Boolean(now && now.key && now.key.state === 'tested');
  // A key that was on screen just before its test is checked again within weeks,
  // not a year: it may have been copied from there and never saved.
  const SOON_DAYS = 60;
  const soon = (now) => {
    const { tested, due } = (now && now.key) || {};
    return Boolean(tested && due) && Date.parse(due) - Date.parse(tested) < SOON_DAYS * 86_400_000;
  };
  const groupsOf = (ask) => (ask && ask.ask === 'groups' && Array.isArray(ask.groups) ? ask.groups.filter(Number.isInteger) : []);

  // The one thing to show.
  function stage(state, now) {
    if (state.passed) return 'passed';
    if (!wanted(now)) return 'tested';
    if (state.lost) return state.shown ? 'shown' : 'lost';
    if (!state.ask) return state.error ? 'failed' : 'loading';
    return 'ask';
  }

  const head = (title, line) => `<h1 class="page-title" tabindex="-1">${title}</h1>${line ? `<p class="archive-lede">${line}</p>` : ''}`;
  const button = (act, label, main = false) => `<button type="button" class="archive-button${main ? ' archive-button--main' : ''}" data-key="${act}">${label}</button>`;
  const onward = (label, main = false) => `<a class="archive-button${main ? ' archive-button--main' : ''}" href="/app/archive/" data-archive-page="">${label}</a>`;

  function field(id, label, rows) {
    return `<div class="archive-key-field"><label for="${id}">${label}</label>
      <textarea id="${id}" class="is-hidden" data-key-part rows="${rows}" autocomplete="off" autocapitalize="off" autocorrect="off" spellcheck="false" writingsuggestions="false" data-1p-ignore data-lpignore="true" aria-describedby="archive-key-say"></textarea></div>`;
  }

  function keep() {
    return `<div class="archive-card"><h2>${text('journal.window.archive.key.keep.title')}</h2>
      <p>${text('journal.window.archive.key.keep')}</p>
      <div class="archive-actions">
        <a class="archive-button" href="${API}key/instructions" download>${text('journal.window.archive.key.keep.save')}</a>
        <a class="archive-button" href="${TOOL}" target="_blank" rel="noopener noreferrer">${text('journal.window.archive.key.keep.tool')}</a>
      </div></div>`;
  }

  function ask(state, now) {
    const groups = groupsOf(state.ask);
    const late = now.key.state === 'overdue';
    const fields = groups.length
      ? groups.map((group) => field(`archive-key-${group}`, text('journal.window.archive.key.group', [['number', String(group)], ['of', String(state.ask.of || 16)]]), 1)).join('')
      : field('archive-key-all', text('journal.window.archive.key.all'), 3);
    const title = !groups.length ? text('journal.window.archive.key.title')
      : text(soon(now) ? 'journal.window.archive.key.saved.title' : 'journal.window.archive.key.again.title');
    const line = !groups.length ? text('journal.window.archive.key.what')
      : soon(now) ? text(late ? 'journal.window.archive.key.saved.late' : 'journal.window.archive.key.saved.why')
        : text(late ? 'journal.window.archive.key.again.late' : 'journal.window.archive.key.again');
    return `${head(title, line)}
      <form class="archive-card" data-key-form autocomplete="off">
        <div class="archive-key-fields">${fields}</div>
        ${groups.length ? `<p>${text('journal.window.archive.key.count')}</p>` : ''}
        <label class="archive-key-show"><input type="checkbox" data-key-show>${text('journal.window.archive.key.show')}</label>
        <p class="archive-key-say" id="archive-key-say" role="alert"></p>
        <div class="archive-actions"><button type="submit" class="archive-button archive-button--main">${text('journal.window.archive.key.test')}</button>${button('lost', text('journal.window.archive.key.lost'))}</div>
      </form>
      ${old(now)}${groups.length ? '' : keep()}
      <p class="archive-note">${text(groups.length ? 'journal.window.archive.key.later.again' : 'journal.window.archive.key.later.why')}</p>
      <div class="archive-actions">${onward(text('journal.window.archive.key.later'))}</div>`;
  }

  const old = (now) => global.SolArchiveOldKey.card(now);

  // When the key is asked for again, once the journal has said so.
  function passed(now) {
    if (!now.key || now.key.state !== 'tested' || !now.key.due) return text('journal.window.archive.key.passed.what');
    return text(soon(now) ? 'journal.window.archive.key.passed.soon' : 'journal.window.archive.key.passed.due', [['due', day(now.key.due)]]);
  }

  function html(state, now) {
    switch (stage(state, now)) {
      case 'passed': return `${head(text('journal.window.archive.key.passed'), passed(now))}
        ${old(now)}${keep()}<div class="archive-actions">${onward(text('journal.window.archive.setup.done.go'), true)}</div>`;
      case 'tested': return `${head(text('journal.window.archive.key.tested.title'), now.key && now.key.tested && now.key.due
        ? text('journal.window.archive.key.tested', [['day', day(now.key.tested)], ['due', day(now.key.due)]]) : text('journal.window.archive.key.passed.what'))}
        ${old(now)}${keep()}
        <div class="archive-actions"><a class="archive-button" href="/app/backup/">${text('journal.window.backup.copy.management.rotate.key.summary')}</a></div>`;
      case 'lost': return `${head(text('journal.window.archive.key.lost.title'), text('journal.window.archive.key.lost.what'))}
        <p class="archive-card">${text('journal.window.archive.key.lost.both')}</p>
        <p class="archive-key-say" id="archive-key-say" role="alert"></p>
        <div class="archive-actions">${button('reveal', text('journal.window.archive.key.reveal'), true)}${button('back', text('journal.window.archive.key.back'))}</div>`;
      case 'shown': return `${head(text('journal.window.archive.key.shown.title'), text('journal.window.archive.key.shown.what'))}
        <div class="archive-card archive-key-shown" data-key-shown></div>
        <p class="archive-key-say" id="archive-key-say" role="alert"></p>
        <div class="archive-actions">${button('save', text('journal.window.archive.key.save'))}${button('back', text('journal.window.archive.key.saved'), true)}</div>`;
      case 'ask': return ask(state, now);
      case 'failed': return `${head(text('journal.window.archive.key.title'))}${global.SurfaceState.error({ heading: plain('journal.window.archive.key.failed'), serverMessage: '', detail: state.error, retry: true })}`;
      default: return `${head(text('journal.window.archive.key.title'))}${global.SurfaceState.loading({ text: plain('journal.window.archive.key.loading'), busy: false })}`;
    }
  }

  function mount(box, ctx, host) {
    // `shown` only says that a key is on the page. The key itself is never here.
    const state = { ask: null, error: null, lost: false, shown: false, passed: false };
    let gone = false;
    let drawn = '';
    let at = '';
    let testing = false;

    const parts = () => Array.from(box.querySelectorAll('[data-key-part]'));
    const codeOf = (error) => (error && ((error.payload && error.payload.reason_code) || error.reasonCode)) || '';

    function say(id) {
      const line = box.querySelector('#archive-key-say');
      if (line) line.textContent = id ? plain(id) : '';
    }

    // What an owner types is only ever in the field. Everything that leaves this
    // page, or covers it, empties it.
    function clear() {
      parts().forEach((part) => { part.value = ''; });
      box.querySelector('[data-key-shown]')?.replaceChildren();
    }

    // The same question is never drawn twice, so nothing that is typed is lost
    // to what the archive says meanwhile.
    function draw() {
      if (gone) return;
      const next = stage(state, host.now());
      const same = next === 'ask' ? `ask ${groupsOf(state.ask).join()} ${host.now().key.state}` : ['tested', 'passed'].includes(next) ? html(state, host.now()) : next;
      if (same === drawn) return;
      if (drawn) clear();
      drawn = same;
      const held = box.contains(box.ownerDocument.activeElement);
      box.innerHTML = html(state, host.now());
      if (held || (at && at !== next)) box.querySelector('.page-title')?.focus({ preventScroll: true });
      at = next;
    }

    async function look() {
      if (!wanted(host.now())) { draw(); return; }
      try {
        const answer = await ctx.read(`${API}key/test`, { fresh: true });
        if (gone) return;
        state.ask = answer && (answer.ask === 'all' || groupsOf(answer).length) ? answer : null;
        state.error = state.ask ? null : new Error('the key test asks for nothing');
      } catch (error) {
        if (gone) return;
        if (!state.ask) state.error = error;
      }
      draw();
    }

    // Asks once. Trying a key changes nothing that could be done twice, so the
    // owner can press again freely. An answer that says neither is looked up, and
    // only the journal's own word that the key is tested counts for it. A journal
    // that says nothing at all ends the wait, so the button comes back.
    async function sent(body) {
      try {
        const answer = await ctx.write(`${API}key/test`, { method: 'POST', headers: { 'Content-Type': 'application/json' }, body, bounds: global.READ_BOUNDS.read, noAuthRedirect: true });
        if (answer && typeof answer.right === 'boolean') return { right: answer.right };
      } catch (error) {
        if ([400, 403, 409].includes(error.status)) return { code: codeOf(error) || 'refused' };
      }
      try {
        const now = await ctx.read(`${API}now`, { fresh: true });
        if (now && now.key && now.key.state === 'tested') return { right: true };
      } catch { /* Nobody can say, and the page says so. */ }
      return {};
    }

    async function test() {
      if (testing) return;
      const fields = parts();
      const groups = groupsOf(state.ask);
      if (!fields.length || fields.some((part) => !part.value.trim())) {
        say('journal.window.archive.key.empty');
        fields.find((part) => !part.value.trim())?.focus();
        return;
      }
      testing = true;
      say('');
      const go = box.querySelector('[data-key-form] [type="submit"]');
      go?.setAttribute('aria-busy', 'true');
      const body = () => JSON.stringify(groups.length
        ? { groups: Object.fromEntries(groups.map((group, n) => [String(group), fields[n].value])) }
        : { key: fields[0].value });
      const { right, code } = await sent(body());
      testing = false;
      if (gone) return;
      go?.removeAttribute('aria-busy');
      if (right === true) {
        clear();
        state.passed = true;
        await host.refresh();
        draw();
      } else if (right === false) {
        say(groups.length ? 'journal.window.archive.key.wrong.groups' : 'journal.window.archive.key.wrong');
      } else if (code === 'not_asked') {
        // Another window passed it, or asks for other groups by now.
        await host.refresh();
        await look();
        if (!gone && stage(state, host.now()) === 'ask') say('journal.window.archive.key.other');
      } else {
        // A lock may have emptied the field meanwhile.
        say(parts().some((part) => part.value.trim()) ? 'journal.window.archive.key.answer' : 'journal.window.archive.key.empty');
      }
    }

    async function reveal() {
      say('');
      try {
        const answer = await ctx.write('/app/backup/recovery-key/reveal', { method: 'POST', noAuthRedirect: true });
        if (gone || !state.lost || global.solDashboardLock?.covered === true) return;
        const groups = String((answer && answer.recovery_key_display) || '').split(/\s+/).filter(Boolean);
        if (!groups.length) throw new Error('no key was shown');
        state.shown = true;
        draw();
        const doc = box.ownerDocument;
        box.querySelector('[data-key-shown]').replaceChildren(...groups.map((group) => {
          const block = doc.createElement('code');
          block.textContent = group;
          return block;
        }));
      } catch (error) {
        if (!gone) say('journal.window.archive.key.reveal.failed');
      }
    }

    async function save() {
      const groups = Array.from(box.querySelectorAll('[data-key-shown] code'), (block) => block.textContent);
      if (!groups.length) return;
      const file = new global.File([`${groups.join(' ')}\n`], KEY_FILE, { type: 'text/plain' });
      try {
        if (global.navigator.canShare && global.navigator.canShare({ files: [file] })) {
          await global.navigator.share({ files: [file] });
          return;
        }
        const url = global.URL.createObjectURL(file);
        const link = box.ownerDocument.createElement('a');
        link.href = url;
        link.download = KEY_FILE;
        box.ownerDocument.body.append(link);
        link.click();
        link.remove();
        // The window's own timer: the page may be left before it ends.
        global.setTimeout(() => global.URL.revokeObjectURL(url), 1000);
      } catch (error) {
        if (error.name !== 'AbortError') say('journal.window.archive.key.save.failed');
      }
    }

    function cover() {
      clear();
      state.shown = false;
      say('');
      draw();
    }

    ctx.on(box, 'submit', (event) => {
      event.preventDefault();
      test();
    });
    ctx.on(box, 'change', (event) => {
      if (!event.target.matches?.('[data-key-show]')) return;
      parts().forEach((part) => part.classList.toggle('is-hidden', !event.target.checked));
    });
    // Enter sends it, as in any field of one line. A pasted line break is kept.
    ctx.on(box, 'keydown', (event) => {
      if (event.key !== 'Enter' || event.isComposing || !event.target.matches?.('[data-key-part]')) return;
      event.preventDefault();
      test();
    });
    ctx.on(box, 'click', (event) => {
      if (event.target.closest('.surface-state-retry')) { state.error = null; draw(); look(); return; }
      const act = event.target.closest('[data-key]')?.getAttribute('data-key');
      if (act === 'lost') { state.lost = true; draw(); }
      else if (act === 'back') { clear(); state.lost = false; state.shown = false; draw(); }
      else if (act === 'reveal') reveal();
      else if (act === 'save') save();
    });
    ctx.on(global, 'sol-dashboard-pin-needed', cover);
    ctx.on(global, 'pagehide', cover);

    draw();
    look();
    return {
      draw() {
        draw();
        if (!state.ask && !state.error && at === 'loading') look();
      },
      tick() {},
      finished: () => state.passed,
      go() { clear(); gone = true; },
    };
  }

  const api = { stage, html, mount, wanted, known, field };
  if (typeof module !== 'undefined' && module.exports) module.exports = api;
  global.SolArchiveKey = api;
})(typeof window !== 'undefined' ? window : globalThis);
