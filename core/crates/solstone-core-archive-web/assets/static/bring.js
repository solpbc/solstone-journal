// SPDX-License-Identifier: AGPL-3.0-only
// Copyright (c) 2026 sol pbc

// Bringing something in: a whole drive, or files and folders on the journal's
// computer. The owner picks it, the journal counts what's there, and the owner
// says yes. No path or name is ever in the address.
(function (global) {
  'use strict';

  const API = '/app/archive/api/';
  // A drive can be plugged in while the page is open.
  const LOOK_MS = 10000;
  // These come before anything is done. Any other failure says nothing about that.
  const refuses = (error) => [400, 403, 404, 409].includes(error.status);

  const esc = (value) => global.AppServices.escapeHtml(value);
  const text = (id, args) => global.JournalI18n.renderHtml(id, args);
  const plain = (id, args) => global.JournalI18n.render(id, args);
  const icon = (name) => `<span class="archive-icon" aria-hidden="true">${global.ConveyIcons.svg(name)}</span>`;
  const size = (bytes) => global.SolArchiveStars.size(bytes);
  // The disk a computer runs from can have no name but where it is.
  const nameOf = (drive) => (drive && drive.name === '/' ? plain('journal.window.archive.setup.main') : (drive && drive.name) || plain('journal.window.archive.setup.nameless'));
  const counted = (value) => [['count_quantity', global.JournalI18n.cardinalQuantity(value)], ['count', value.toLocaleString(global.JournalI18n.formatLocale)]];
  const codeOf = (error) => (error && ((error.payload && error.payload.reason_code) || error.reasonCode)) || '';
  const list = (value) => (Array.isArray(value) ? value : []);

  // Why it can't be read. That a drive can't be the archive's own place says
  // nothing about that: one that can't be written to is a good thing to bring in.
  const REFUSED = {
    cannot_open: 'journal.window.archive.bring.refused.open',
    source_in_journal: 'journal.window.archive.bring.refused.journal',
    source_not_there: 'journal.window.archive.bring.refused.gone',
    a_place: 'journal.window.archive.bring.refused.place',
    no_place: 'journal.window.archive.bring.refused.none',
    no_room: 'journal.window.archive.bring.refused.room',
    quiet: 'journal.window.archive.bring.refused.quiet',
    on_two_drives: 'journal.window.archive.bring.refused.two',
  };
  const refusal = (code) => REFUSED[code] || 'journal.window.archive.bring.refused.other';

  const ownPlace = (drive) => drive.refused === 'a_place' || drive.source_refused === 'a_place';
  const usable = (drive) => Boolean(drive) && !ownPlace(drive) && !drive.source_refused && !drive.quiet;

  // The one thing to show.
  function stage(state) {
    if (state.sending) return 'sending';
    if (state.look || state.looking || state.bad) return state.looking ? 'looking' : state.bad ? 'bad' : 'look';
    if (state.browsing) return 'browse';
    if (!state.drives) return state.error ? 'failed' : 'loading';
    return 'from';
  }

  const head = (title, line = '') => `<h1 class="page-title" tabindex="-1">${title}</h1>${line ? `<p class="archive-lede">${line}</p>` : ''}`;
  const button = (act, label, main = false, off = false) => `<button type="button" class="archive-button${main ? ' archive-button--main' : ''}" data-bring="${act}"${off ? ' disabled' : ''}>${label}</button>`;
  const bundleLink = (id, label) => `<a class="archive-link" href="/app/archive/?bundle=${encodeURIComponent(id)}" data-archive-bundle="${esc(id)}">${label}</a>`;

  function driveRow(drive) {
    const can = usable(drive);
    const line = drive.source_refused ? text(refusal(drive.source_refused))
      : drive.quiet ? text('journal.window.archive.setup.quiet')
        : !Number.isFinite(drive.size) ? text('journal.window.archive.bring.drive')
          : Number.isFinite(drive.used) ? text('journal.window.archive.bring.drive.used', [['size', size(drive.size)], ['used', size(drive.used)]])
            : text('journal.window.archive.bring.drive.size', [['size', size(drive.size)]]);
    const before = drive.brought_in ? `<span>${text('journal.window.archive.bring.already')} ${text('journal.window.archive.bring.already.rest')}</span>${bundleLink(drive.brought_in, text('journal.window.archive.bring.see'))}` : '';
    return `<li class="archive-source${can ? '' : ' is-off'}">${icon('hard-drive')}
      <div><b>${esc(nameOf(drive))}</b><span>${line}</span>${before}</div>
      ${can ? `<button type="button" class="archive-button" data-bring-drive="${esc(drive.drive)}" aria-label="${text('journal.window.archive.bring.drive.look.named', [['source', nameOf(drive)]])}">${text('journal.window.archive.bring.drive.look')}</button>` : ''}</li>`;
  }

  function from(state) {
    const drives = list(state.drives.drives).filter((drive) => !ownPlace(drive));
    return `${state.again ? head(state.called ? text('journal.window.archive.bring.for.title', [['bundle', state.called]]) : text('journal.window.archive.lost.again.go'), text('journal.window.archive.bring.for')) : head(text('journal.window.archive.bring.title'), text('journal.window.archive.bring.lede'))}
      ${state.lost ? `<p class="archive-note" role="status">${text(state.lost)}</p>` : ''}
      <h2 class="archive-section">${text('journal.window.archive.bring.drives')}</h2>
      ${drives.length ? `<ul class="archive-sources">${drives.map(driveRow).join('')}</ul>` : `<p class="archive-note">${text('journal.window.archive.bring.drives.none')}</p>`}
      <h2 class="archive-section">${text('journal.window.archive.bring.files')}</h2>
      <p class="archive-note">${text('journal.window.archive.bring.files.what')}</p><div class="archive-actions">${button('browse', text('journal.window.archive.bring.files.choose'))}</div>`;
  }

  // The lost bundles that this stands in for. What was taken out of a lost drive
  // stands in for what's in it, and nothing else that's picked here does.
  const standsFor = (state) => list((state.source && state.source.for) || state.for);

  const isImage = (entry) => entry.what === 'file' && !entry.opens && /\.(dmg|iso|img|vhdx?|vmdk|sparseimage|sparsebundle|e01|dd)$/i.test(entry.name || '');

  function entryRow(entry, n, state) {
    // A name that isn't proper text can't be asked for, only what it's in.
    if (!entry.path) return `<li class="archive-entry is-off"><div><b>${esc(entry.name)}</b><span>${text('journal.window.archive.bring.whole')}</span></div></li>`;
    const on = state.picks.has(entry.path);
    const about = entry.is === 'drive' ? text('journal.window.archive.bring.drive') : entry.what === 'folder' ? text('journal.window.archive.bring.folder')
      : isImage(entry) ? text('journal.window.archive.bring.image', [['size', size(entry.size)]])
        : size(entry.size);
    return `<li class="archive-entry"><label><input type="checkbox" data-bring-pick="${n}"${on ? ' checked' : ''}><span><b>${esc(nameOf(entry))}</b><span>${about}</span></span></label>
      ${entry.what === 'folder' ? `<button type="button" class="archive-button" data-bring-open="${n}" aria-label="${text('journal.window.archive.bring.open.named', [['folder', nameOf(entry)]])}">${text('journal.window.archive.bring.open')}</button>` : ''}</li>`;
  }

  function browse(state) {
    const at = state.at;
    const start = !at || !at.at;
    const title = start ? text('journal.window.archive.bring.browse') : esc(nameOf({ name: String(at.name || global.SolArchiveLook.lastOf(at.at) || at.at) }));
    const entries = list(at && at.entries);
    const picked = state.picks.size;
    return `${head(title, start ? text('journal.window.archive.bring.browse.start') : '')}
      <div class="archive-actions">${button('up', text(start ? 'journal.window.archive.bring.back' : 'journal.window.archive.bring.up'))}</div>
      ${state.shut ? `<p class="archive-note" role="alert">${text(state.shut)}</p>` : ''}
      ${!at ? global.SurfaceState.loading({ text: plain('journal.window.archive.bring.opening'), busy: false })
    : `<ul class="archive-entries">${entries.map((entry, n) => entryRow(entry, n, state)).join('')}</ul>
        ${entries.length || state.shut ? '' : `<p class="archive-note">${text('journal.window.archive.bring.empty')}</p>`}
        ${at.next ? `<div class="archive-actions">${button('more', text('journal.window.archive.bring.more'))}</div>` : ''}
        ${at.hidden ? `<p class="archive-note">${text('journal.window.archive.bring.hidden', counted(at.hidden))}</p>` : ''}`}
      <div class="archive-actions archive-actions--stay"><span role="status">${picked ? text('journal.window.archive.bring.picked', counted(picked)) : text('journal.window.archive.bring.picked.none')}</span>${button('look', text(state.part ? 'journal.window.archive.bring.part.add' : 'journal.window.archive.bring.look'), true, !picked || !at)}</div>`;
  }

  // The same card can have new photos on it, or be another one that says the
  // same of itself. So nobody may take from this that all of it is saved.
  function before(state) {
    return [
      text('journal.window.archive.bring.already'),
      state.added && text('journal.window.archive.bring.already.when', [['day', global.SolArchiveStars.day(state.added)]]),
      !standsFor(state).length && text('journal.window.archive.bring.already.rest'),
      bundleLink(state.look.already, text('journal.window.archive.bring.see')),
    ].filter(Boolean).join(' ');
  }

  // What the journal found. What it can't know yet is never said as if it did.
  function found(state) {
    const look = state.look;
    const files = Number(look.files) || 0;
    const drive = state.source.drive;
    // A whole drive knows how full it is before anyone has counted its files.
    const whole = drive && look.more && Number.isFinite(drive.used) ? drive.used : 0;
    const needs = whole || Number(look.bytes) || 0;
    const room = look.room || {};
    const away = room.there === false;
    const short = !away && (room.fits === false || (whole > 0 && Number.isFinite(room.free) && whole > room.free));
    // What was counted so far can still be less than what's free.
    const over = Number.isFinite(room.free) ? needs - room.free : 0;
    const parts = list(look.missing);
    const sets = list(look.parts).filter((one) => list(one.have).length);
    const name = state.source.name;
    const rows = [
      [text('journal.window.archive.bring.found.files'), look.more ? text('journal.window.archive.bring.found.least', [['count', files.toLocaleString(global.JournalI18n.formatLocale)]]) : files.toLocaleString(global.JournalI18n.formatLocale)],
      [text('journal.window.archive.bring.found.needs'), look.more && !whole ? text('journal.window.archive.bring.found.least.size', [['size', size(needs)]]) : size(needs)],
      ...(away || !Number.isFinite(room.free) ? [] : [[text('journal.window.archive.bring.found.free'), size(room.free)]]),
    ];
    if (!files && !look.more) {
      return `${head(text('journal.window.archive.bring.nothing.title'), text('journal.window.archive.bring.nothing', [['source', name]]))}
        <div class="archive-actions">${button('back', text('journal.window.archive.bring.other'), true)}</div>`;
    }
    const notes = [
      look.already && before(state),
      look.already && standsFor(state).length && text('journal.window.archive.bring.same.what'),
      parts.length && `${text('journal.window.archive.bring.missing', [['names', parts.join(', ')]])}`,
      ...sets.map((one) => text('journal.window.archive.bring.parts', [['name', one.name], ['parts', one.have.join(', ')]])),
      short && (over > 0 ? text('journal.window.archive.bring.short', [['size', size(over)]]) : text('journal.window.archive.bring.short.some')),
      !short && !away && look.more && !whole && text('journal.window.archive.bring.maybe'),
      away && text(drive ? 'journal.window.archive.bring.away.drive' : 'journal.window.archive.bring.away'),
    ].filter(Boolean);
    const goes = short ? '' : look.already && standsFor(state).length ? button('same', text('journal.window.archive.bring.same'), true)
      : look.already ? button('again', text('journal.window.archive.bring.again'))
      : parts.length ? button('as_is', text('journal.window.archive.bring.as.is')) : button('send', text('journal.window.archive.bring.send'), true);
    return `${head(text(drive ? 'journal.window.archive.bring.found.drive' : 'journal.window.archive.bring.found.title', [['source', name]]))}
      <div class="archive-card">
        <div class="archive-field"><label for="archive-bring-name">${text('journal.window.archive.bring.name')}</label><input id="archive-bring-name" type="text" maxlength="200" autocomplete="off"></div>
        <dl class="archive-facts">${rows.map(([what, value]) => `<div><dt>${what}</dt><dd>${value}</dd></div>`).join('')}</dl>
      </div>
      ${notes.map((note) => `<p class="archive-card archive-card--note">${note}</p>`).join('')}
      <p class="archive-note">${text(drive ? 'journal.window.archive.bring.stay.drive' : 'journal.window.archive.bring.stay')}</p>
      <p class="archive-note">${text(drive ? 'journal.window.archive.bring.trash' : 'journal.window.archive.bring.secrets')}</p>
      ${state.lost ? `<p class="archive-note" role="alert">${text(state.lost)}</p>` : ''}
      ${parts.length && !short ? `<p class="archive-note">${text('journal.window.archive.bring.as.is.what')}</p>` : ''}
      <div class="archive-actions">${goes}${parts.length && state.source.paths ? button('part', text('journal.window.archive.bring.part')) : ''}${button('back', text('journal.window.archive.bring.other'), short)}</div>`;
  }

  function html(state) {
    switch (stage(state)) {
      case 'loading': return `${head(text('journal.window.archive.bring.title'))}${global.SurfaceState.loading({ text: plain('journal.window.archive.setup.looking'), busy: false })}`;
      case 'failed': return `${head(text('journal.window.archive.bring.title'))}${state.lost ? `<p class="archive-note" role="status">${text(state.lost)}</p>` : ''}${global.SurfaceState.error({ heading: plain('journal.window.archive.setup.failed'), serverMessage: '', detail: state.error, retry: true })}`;
      case 'browse': return browse(state);
      case 'looking': return `${head(text('journal.window.archive.bring.looking', [['source', state.source.name]]), text('journal.window.archive.bring.looking.how'))}`;
      case 'bad': return `${head(text('journal.window.archive.bring.bad', [['source', state.source.name]]), text(refusal(state.bad)))}
        <div class="archive-actions">${button('retry', text('journal.window.archive.setup.again'), true)}${button('back', text('journal.window.archive.bring.other'))}</div>`;
      case 'look': return found(state);
      case 'sending': return `${head(text('journal.window.archive.bring.sending', [['source', state.source.name]]))}`;
      default: return from(state);
    }
  }

  function mount(box, ctx, host) {
    const fresh = () => ({ browsing: false, at: null, shut: '', picks: new Map(), source: null, look: null, added: '', looking: false, bad: '', name: '', sending: false, lost: '' });
    const given = new URLSearchParams(global.location.search);
    const idIn = (name) => (/^[\w-]{1,64}$/.test(given.get(name) || '') ? given.get(name) : '');
    // `again` is the lost bundle it's for, and `taken` what was taken out of a
    // lost drive, which can be for many.
    const state = { drives: null, error: null, part: host.bundle || '', again: idIn('again'), taken: idIn('taken'), called: '', for: null, ...fresh() };
    const own = `/app/archive/?${new URLSearchParams({ page: 'bring', ...(state.part ? { part: state.part } : state.again ? { again: state.again } : state.taken ? { taken: state.taken } : {}) })}`;
    // The folder each entry of the history stands for. It lives as long as the page.
    const places = new Map();
    let gone = false;
    let drawn = '';
    let shown = '';
    let readAt = 0;
    let reading = false;
    let turn = 0; // the newest thing the owner asked for; an older answer is dropped
    let moved = false; // the owner went back while something was on its way to the journal

    const entry = () => global.history.state?.solRoute?.id || '';
    const field = () => box.querySelector('#archive-bring-name');

    // Back to where the page began. What was on its way is answered to nobody.
    function clear(more = {}) {
      turn += 1;
      Object.assign(state, fresh(), more);
    }

    function draw() {
      if (gone) return;
      const typed = field();
      if (typed) state.name = typed.value;
      const at = `${stage(state)} ${state.at ? state.at.at || '' : ''}`;
      // No two cards about a failure are the same, and one is enough: the owner
      // may be on its button. Making another would take its report's place.
      const failed = stage(state) === 'failed' ? `failed ${state.lost}` : '';
      if (failed && failed === drawn) return;
      const next = html(state);
      const same = failed || next;
      if (same === drawn) return;
      const active = box.ownerDocument.activeElement;
      const held = active && box.contains(active) ? ['data-bring', 'data-bring-pick', 'data-bring-open', 'data-bring-drive', 'id'].find((name) => active.hasAttribute(name)) : '';
      const value = held ? active.getAttribute(held) : '';
      const caret = held === 'id' ? [active.selectionStart, active.selectionEnd] : null;
      drawn = same;
      box.innerHTML = next;
      if (field()) field().value = state.name;
      if (shown && shown !== at) box.querySelector('.page-title')?.focus({ preventScroll: true });
      else if (held) {
        const back = box.querySelector(`[${held}="${global.CSS.escape(value)}"]`);
        back?.focus({ preventScroll: true });
        if (caret) back?.setSelectionRange?.(...caret);
      }
      shown = at;
    }

    async function look() {
      if (reading) return;
      reading = true;
      readAt = Date.now();
      try {
        const answer = await ctx.read(`${API}drives`, { fresh: true });
        if (gone) return;
        state.drives = { drives: list(answer && answer.drives) };
        state.error = null;
      } catch (error) {
        if (!gone && !state.drives) state.error = error;
      } finally {
        reading = false;
        draw();
      }
    }

    // Opens a folder, or where to start. What was picked in the last one goes:
    // one bundle is things that lie side by side.
    async function open(path, { push = false, shut = '' } = {}) {
      const mine = ++turn;
      const before = state.at;
      Object.assign(state, { ...fresh(), browsing: true, picks: state.picks });
      draw();
      try {
        const answer = await ctx.read(`${API}browse${path ? `?at=${encodeURIComponent(path)}` : ''}`, { fresh: true });
        if (gone || mine !== turn) return;
        if (answer && answer.quiet) throw refused('quiet');
        state.at = { ...answer, entries: list(answer && answer.entries) };
        state.picks = new Map();
        state.shut = shut;
        if (push) ctx.history.push(own, { link: true });
        places.set(entry(), path);
      } catch (error) {
        if (gone || mine !== turn) return;
        state.at = before || { entries: [] };
        state.shut = refusal(codeOf(error) || 'cannot_open');
      }
      draw();
    }

    async function more() {
      const mine = turn;
      const at = state.at;
      try {
        const answer = await ctx.read(`${API}browse?${at.at ? `at=${encodeURIComponent(at.at)}&` : ''}after=${encodeURIComponent(at.next)}`, { fresh: true });
        if (gone || mine !== turn || state.at !== at) return;
        if (answer && answer.quiet) throw refused('quiet');
        state.at = { ...at, entries: [...at.entries, ...list(answer && answer.entries)], next: answer && answer.next };
      } catch {
        if (gone || mine !== turn || state.at !== at) return;
        state.shut = 'journal.window.archive.bring.more.failed';
      }
      draw();
    }

    const body = () => (state.source.drive ? { drive: state.source.drive.drive } : { paths: state.source.paths });
    const post = (url, value) => ctx.write(`${API}${url}`, {
      method: 'POST', headers: { 'Content-Type': 'application/json' }, body: JSON.stringify(value), bounds: global.READ_BOUNDS.read, noAuthRedirect: true,
    });
    const refused = (code) => Object.assign(new Error(code), { reasonCode: code });

    // The journal has started again, or the drive was taken out: its number is
    // nobody's now, and the owner picks again from a list that is read anew.
    function unknown() {
      clear({ lost: 'journal.window.archive.bring.drive.lost' });
      state.drives = null;
      draw();
      look();
    }

    // When the bundle that came from there before was added. Nothing waits for
    // it. Its number of files isn't said, because that has those in zips too,
    // and can't be compared with what's here.
    async function earlier(look) {
      try {
        const had = await ctx.read(`${API}bundles/${encodeURIComponent(look.already)}`, { fresh: true });
        if (gone || state.look !== look) return;
        state.added = had.added;
        draw();
      } catch { /* It's said without that. */ }
    }

    async function count(source) {
      const mine = ++turn;
      Object.assign(state, { source, look: null, added: '', looking: true, bad: '', lost: '' });
      draw();
      try {
        const answer = await post('look', body());
        if (gone || mine !== turn) return;
        // A drive that says nothing isn't an empty one.
        if (!answer || answer.quiet) throw refused(answer ? 'quiet' : 'other');
        state.look = answer;
        source.name = state.look.name ? nameOf(state.look) : source.name;
        state.name = state.called || source.name;
      } catch (error) {
        if (gone || mine !== turn) return;
        if (source.drive && codeOf(error) === 'drive_gone') { unknown(); return; }
        state.bad = codeOf(error) || 'other';
      }
      state.looking = false;
      draw();
      if (state.look && state.look.already) earlier(state.look);
    }

    // Which bundle this source became, going by what the journal says of it now.
    // A drive's number can be a new one, so it's the name and what it holds that
    // say it's the same.
    const asked = (source) => (source.drive ? ctx.read(`${API}drives`, { fresh: true }) : post('look', { paths: source.paths }));
    function bundleOf(source, answer) {
      if (!source.drive) return (answer && answer.already) || '';
      const same = list(answer && answer.drives).filter((drive) => ['name', 'size', 'used'].every((what) => drive[what] === source.drive[what]));
      return (same.length === 1 && same[0].brought_in) || '';
    }

    async function send(extra = {}) {
      if (state.sending) return;
      const mine = ++turn;
      const { source, look: found } = state;
      const name = (field() ? field().value : state.name).trim();
      const value = { ...body(), ...(name && name !== found.name ? { name } : {}), ...(standsFor(state).length ? { instead_of: standsFor(state) } : {}), ...extra };
      const before = (source.drive ? source.drive.brought_in : found.already) || '';
      let read = null; // the last look at what became of it, also of an earlier press
      Object.assign(state, { sending: true, lost: '' });
      draw();
      const made = (answer) => (extra.same ? false : ![before, ''].includes(bundleOf(source, answer)));
      // Asked twice, the journal says it's the same bundle. Only a new one from
      // the same place could be made twice, so only that one is asked about. An
      // earlier press that made it is enough, also when the name was another.
      const result = await global.SolWrites.settle(ctx, {
        intent: JSON.stringify(value), refused: refuses,
        ...(value.again ? { subject: `new ${JSON.stringify(body())}`, kind: 'new' } : { subject: `bring ${JSON.stringify(value)}`, repeatable: true }),
        send: () => { const { same, ...sent } = value; return post('bundles', sent); },
        check: async () => { read = await asked(source); return read; },
        shown: made,
        first: (end) => { if (value.again && read && made(read)) end({ state: 'saved', earlier: true }); },
      });
      if (gone || mine !== turn || result.state === 'dropped') return;
      if (result.state === 'saved') {
        const id = (result.value && result.value.id) || bundleOf(source, read);
        // The press that made it can have had another name, and the last one
        // counts. One given somewhere else since stays. It's still being sent
        // until then, so nothing can be pressed.
        if (id && name && list(source.lost).some((other) => other !== name)) {
          try { await post(`bundles/${encodeURIComponent(id)}/name`, { name }); } catch { /* Its page shows the name it has, and can change it. */ }
          if (gone || mine !== turn) return;
        }
        if (id) host.open(id);
        else host.leave();
        return;
      }
      state.sending = false;
      if (['refused', 'denied'].includes(result.state)) {
        const code = codeOf(result.error);
        if (source.drive && code === 'drive_gone') { unknown(); return; }
        state.bad = code || 'other';
      } else {
        if (result.state !== 'not_sent') source.lost = [...list(source.lost), name];
        state.lost = result.state === 'not_sent' ? 'journal.window.shared.write.not.sent' : 'journal.window.archive.bring.unsent';
      }
      draw();
    }

    // To the folder that the browser is on, or to the list of drives.
    function follow(shut = '') {
      moved = false;
      if (places.has(entry())) open(places.get(entry()), { shut });
      else { clear(); draw(); look(); }
    }

    function back() {
      if (moved || (state.source && state.source.paths && !state.at)) { follow(); return; }
      turn += 1;
      if (state.source && state.source.paths) Object.assign(state, { source: null, look: null, looking: false, bad: '', lost: '' });
      else { clear(); look(); }
      draw();
    }

    function press(act) {
      if (act === 'browse') open('', { push: true });
      else if (act === 'up') up();
      else if (act === 'more') more();
      else if (act === 'look') pickedLook();
      else if (act === 'back' || act === 'part') back();
      else if (act === 'retry') count(state.source);
      else if (act === 'send') send();
      else if (act === 'as_is') send({ as_is: true });
      else if (act === 'same') send({ same: true });
      else if (act === 'again') send({ again: true, ...(list(state.look.missing).length ? { as_is: true } : {}) });
    }

    // The bundle is listed again with its part, and may get a new id for that.
    async function addPart(paths) {
      if (state.sending) return;
      const mine = ++turn;
      Object.assign(state, { sending: true, shut: '', source: { paths, name: Array.from(state.picks.values())[0] } });
      draw();
      try {
        const answer = await post(`bundles/${encodeURIComponent(state.part)}/add_part`, { paths });
        if (gone || mine !== turn) return;
        host.open((answer && answer.id) || state.part, { replace: true });
      } catch (error) {
        if (gone || mine !== turn) return;
        // The bundle's own page knows if it went in, and the journal says where
        // that is when it has a new id by now.
        const instead = error && error.payload && error.payload.instead;
        if (instead || !refuses(error)) { host.open(instead || state.part, { replace: true }); return; }
        Object.assign(state, { sending: false, source: null, shut: refusal(codeOf(error)) });
        if (moved) follow(state.shut);
        else draw();
      }
    }

    function up() {
      if (state.at && state.at.at) open(state.at.up || '', { push: true });
      else if (state.part) host.open(state.part, { replace: true });
      else { ctx.history.push(own, { back: true }); clear(); places.delete(entry()); look(); draw(); }
    }

    function pickedLook() {
      const paths = Array.from(state.picks.keys());
      if (!paths.length) return;
      if (state.part) { addPart(paths); return; }
      const [first] = state.picks.values();
      count({ paths, name: paths.length === 1 ? first : plain('journal.window.archive.bring.several', counted(paths.length)) });
    }

    ctx.on(box, 'click', (event) => {
      const at = (name) => event.target.closest(`[${name}]`)?.getAttribute(name);
      if (event.target.closest('.surface-state-retry')) { state.error = null; draw(); look(); return; }
      const drive = at('data-bring-drive');
      const folder = at('data-bring-open');
      const act = at('data-bring');
      if (drive) {
        const one = list(state.drives && state.drives.drives).find((each) => each.drive === drive && usable(each));
        if (one) count({ drive: one, name: nameOf(one) });
      } else if (folder) {
        const one = state.at && state.at.entries[Number(folder)];
        if (one && one.what === 'folder' && one.path) open(one.path, { push: true });
      } else if (act) press(act);
    });
    ctx.on(box, 'change', (event) => {
      const n = event.target.getAttribute?.('data-bring-pick');
      const one = n && state.at ? state.at.entries[Number(n)] : null;
      if (!one || !one.path) return;
      if (event.target.checked) state.picks.set(one.path, nameOf(one));
      else state.picks.delete(one.path);
      draw();
    });


    // What the lost one is called, which the new one is called too unless the
    // owner says otherwise.
    async function begin() {
      if (state.again) {
        state.for = [state.again];
        try { state.called = ((await ctx.read(`${API}bundles/${encodeURIComponent(state.again)}`, { fresh: true })) || {}).name || ''; } catch { /* It's asked for without its name. */ }
        if (!gone) draw();
      }
      if (!state.taken) return;
      try {
        const answer = await ctx.read(`${API}out`, { fresh: true });
        const one = list(answer && answer.out).find((each) => each.id === state.taken && each.state === 'done');
        if (gone || !one || !one.to || !one.to.path || !one.name) throw new Error('nothing to bring in');
        // Nothing in it is missing from the archive.
        if (Array.isArray(one.instead_of) && !one.instead_of.length) { state.taken = ''; draw(); look(); return; }
        count({ paths: [`${global.SolArchiveLook.inFolder(one.to.path)}${one.name}`], name: one.name, for: list(one.instead_of) });
      } catch {
        if (gone) return;
        state.taken = '';
        state.lost = 'journal.window.archive.bring.taken.gone';
        draw();
        look();
      }
    }

    draw();
    if (state.part) open('');
    else if (!state.taken) look();
    begin();

    return {
      draw,
      tick() {
        if (['from', 'failed'].includes(stage(state)) && Date.now() - readAt >= LOOK_MS) look();
      },
      // Back or forward between folders, which all have the one address.
      popped() {
        // What is on its way goes on, and its own page opens when it's answered.
        if (state.sending) moved = true;
        else if (places.has(entry()) || state.browsing || state.source) follow();
      },
      finished: () => false,
      go() { gone = true; },
    };
  }

  const api = { stage, html, mount, usable, isImage, LOOK_MS };
  if (typeof module !== 'undefined' && module.exports) module.exports = api;
  global.SolArchiveBring = api;
})(typeof window !== 'undefined' ? window : globalThis);
