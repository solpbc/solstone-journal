// SPDX-License-Identifier: AGPL-3.0-only
// Copyright (c) 2026 sol pbc

// Bringing something in, and one bundle's page: each against made-up answers in
// the shape the journal gives them.
const assert = require('assert');
const fs = require('fs');
const path = require('path');
const vm = require('vm');
const { journalContext } = require('../../solstone-core-convey-shell/tests/journal_catalog_dom.js');
const { writesSource } = require('../../solstone-core-convey-shell/tests/view_writes.js');

const SHELL = path.join(__dirname, '../../solstone-core-convey-shell/assets/static');
const OWN = path.join(__dirname, '../assets/static');
const GB = 1e9;
// What the journal says when it says nothing.
const SILENCE = Symbol('silence');
const API = '/app/archive/api/';

let cases = 0;
async function test(name, fn) {
  try {
    await fn();
    cases += 1;
  } catch (error) {
    error.message = `${name}: ${error.message}`;
    throw error;
  }
}

const refuse = (code, status = 409, more = {}) => Object.assign(new Error(code), { status, payload: { reason_code: code, ...more } });
const NOW = { archive: 'on', bar: { of: 1, parts: [{ place: 'p1', name: 'blue drive' }] }, key: { state: 'tested' } };

// One page in a box. `answer(url, body)` is the journal. A control can only be
// pressed if it is drawn and not disabled.
function panel(which, { now = NOW, bundle = '', answer }) {
  const clock = { now: 1_800_000_000_000 };
  const timers = new Map();
  let timed = 0;
  const later = (fn, ms) => { timed += 1; timers.set(timed, { at: clock.now + ms, fn }); return timed; };
  const sandbox = {
    URLSearchParams,
    AbortController,
    document: { hidden: false, addEventListener() {} },
    Date: class extends Date {
      constructor(...args) { super(...(args.length ? args : [clock.now])); }
      static now() { return clock.now; }
    },
  };
  const context = journalContext(sandbox);
  for (const file of ['journal_clock.js', 'date_format.js', 'convey_icons.js']) {
    vm.runInContext(fs.readFileSync(path.join(SHELL, file), 'utf8'), context, { filename: file });
  }
  const { window } = context;
  window.AppServices = { escapeHtml: (value) => String(value).replaceAll('&', '&amp;').replaceAll('<', '&lt;').replaceAll('>', '&gt;').replaceAll('"', '&quot;') };
  window.SurfaceState = {
    loading: ({ text }) => `<div class="loading">${text}</div>`,
    // The shell's card has a key of its own each time, so no two are the same.
    error: ({ heading }) => `<div class="error" data-report-key="${cards += 1}">${heading}<button class="surface-state-retry"></button></div>`,
  };
  window.CSS = { escape: (value) => value };
  // What the shell's own helper for a change stands on. The helper is the real one.
  Object.assign(window, {
    READ_BOUNDS: { read: { firstByteMs: 30_000, stallMs: 20_000 } },
    location: { pathname: '/app/archive/' },
    sessionStorage: { getItem: () => null, setItem() {}, removeItem() {} },
    addEventListener() {},
    SolStore: { createAbort: () => new AbortController() },
    appEvents: { linkLost: () => at.cut, onLink: () => () => {} },
    solContinuity: { resting: () => false },
    SolQuestion: { ask: async () => { questions.push(1); return typeof at.goOn === 'function' ? at.goOn() : at.goOn; } },
    writeOutcome: (error, { refused }) => (refused(error) ? 'refused' : 'unknown'),
    readOutcome: () => 'failed',
  });
  const questions = [];
  let cards = 0;
  vm.runInContext(writesSource, context, { filename: 'writes.js' });
  const history = { entries: [{ id: 'e0' }], at: 0 };
  window.history = { get state() { return { solRoute: { id: history.entries[history.at].id } }; } };
  for (const file of ['stars.js', 'look.js', 'key.js', 'join.js', 'inside.js', 'parts.js', 'drive.js', 'out.js', 'lost.js', 'off.js', 'archive.js', 'bring.js', 'lock.js', 'bundle.js']) {
    vm.runInContext(fs.readFileSync(path.join(OWN, file), 'utf8'), context, { filename: file });
  }

  let html = '';
  let made = {};
  const doc = { activeElement: null };
  const box = {
    ownerDocument: doc,
    draws: 0,
    get innerHTML() { return html; },
    set innerHTML(next) {
      html = next;
      box.draws += 1;
      made = {};
      for (const [, id, value] of next.matchAll(/<input id="([\w-]+)"[^>]*()>/g)) {
        made[`#${id}`] = {
          id, value,
          selectionStart: 0, selectionEnd: 0, hasAttribute: (name) => name === 'id', getAttribute: (name) => (name === 'id' ? id : null),
          focus() { doc.activeElement = this; }, setSelectionRange(from, to) { this.selectionStart = from; this.selectionEnd = to; },
        };
      }
      // A checkbox and a button have no caret, and a browser says so loudly.
      for (const [, id] of next.matchAll(/<(?:input type="checkbox"|button type="\w+") id="([\w-]+)"/g)) {
        made[`#${id}`] = { id, selectionStart: null, selectionEnd: null, getAttribute: () => null, focus() { doc.activeElement = this; }, setSelectionRange() { throw new Error('no caret here'); } };
      }
      // What a page puts somewhere itself is never in its markup.
      if (next.includes('data-lock-shown')) made['[data-lock-shown]'] = { textContent: '' };
      doc.activeElement = null;
    },
    contains: (node) => Boolean(node && Object.values(made).includes(node)),
    querySelector(selector) {
      if (made[selector]) return made[selector];
      if (selector === '.page-title') return { focus() { box.titled = (box.titled || 0) + 1; } };
      const attribute = selector.match(/^\[([\w-]+)="(.*)"\]$/);
      return attribute && html.includes(`${attribute[1]}="${attribute[2]}"`) ? { focus() {} } : null;
    },
  };

  const events = {};
  const outside = {}; // what the page hears from the window
  const asked = [];
  const sent = [];
  const opened = [];
  const pushed = [];
  const settle = async () => { for (let turn = 0; turn < 6; turn += 1) await new Promise((resolve) => setImmediate(resolve)); };
  // A 403 is a lost sign-in, with no reason left in it, unless the page takes it.
  const reply = async (url, body, options) => {
    const got = await answer(url.replace(API, ''), body);
    if (got === SILENCE) return new Promise((_, lost) => { if (options.bounds) later(() => lost(new Error('no answer')), options.bounds.firstByteMs); });
    if (got instanceof Error && got.status === 403 && !options.noAuthRedirect) { opened.push(['/']); throw Object.assign(new Error('access ended'), { status: 403 }); }
    if (got instanceof Error) throw got;
    return got === undefined ? got : structuredClone(got);
  };
  const ctx = {
    on(target, type, fn) { if (target === box) { events[type] = fn; return; } assert.ok(target && target.JournalI18n, 'neither the box nor the window'); outside[type] = fn; },
    async read(url, options) { asked.push(url.replace(API, '')); return reply(url, undefined, options); },
    async write(url, options) { const body = JSON.parse(options.body); sent.push([url.replace(API, ''), body]); return reply(url, body, options); },
    view: 'archive',
    disposed: false,
    onReturn() {},
    onDispose() {},
    setTimeout: later,
    clearTimeout: (id) => timers.delete(id),
    // The way back adds an entry too: it leaves nothing for Back to undo.
    history: { push(url, options) { pushed.push([url, options]); history.entries.splice(history.at + 1); history.at = history.entries.push({ id: `e${history.entries.length + pushed.length}` }) - 1; } },
  };
  const host = {
    now: () => now, refresh() {}, bundle, names: new Map(), drawn() {},
    open(id, options = {}) { opened.push([id, options.replace === true]); },
    addPart(id) { opened.push(['part', id]); },
    leave() { opened.push(['front']); },
  };
  const api = window[which === 'bring' ? 'SolArchiveBring' : 'SolArchiveBundle'];
  const at = {
    cut: false, goOn: false, questions,
    box, ctx, asked, sent, opened, pushed, clock, history, window, settle, doc,
    shows: () => html,
    cards: () => cards,
    says: (id, args) => html.includes(window.JournalI18n.renderHtml(`journal.window.archive.${id}`, args)),
    text: () => html.replace(/<[^>]*>/g, ' ').replace(/\s+/g, ' ').trim(),
    acts: (name = which === 'bring' ? 'data-bring' : 'data-bundle') => [...html.matchAll(new RegExp(`<button [^>]*\\b${name}="([^"]*)"[^>]*>`, 'g'))].filter(([tag]) => !tag.includes('disabled')).map(([, act]) => act),
    field: (id) => made[`#${id}`],
    async press(act, name = which === 'bring' ? 'data-bring' : 'data-bundle') {
      assert.ok(at.acts(name).includes(act), `no button ${name}="${act}" in ${html}`);
      events.click({ target: { closest: (selector) => (selector === `[${name}]` ? { getAttribute: () => act } : null) } });
      await settle();
    },
    async pick(n, checked = true) {
      assert.ok(html.includes(`data-bring-pick="${n}"`));
      events.change({ target: { checked, getAttribute: (name) => (name === 'data-bring-pick' ? String(n) : null) } });
      await settle();
    },
    on(type) { events[type]({}); },
    async cover(type) { outside[type]({}); await settle(); },
    async tick(name, checked = true) {
      assert.ok(html.includes(`data-lock="${name}"`));
      events.change({ target: { checked, getAttribute: (attribute) => (attribute === 'data-lock' ? name : null) } });
      await settle();
    },
    async retry() {
      assert.ok(html.includes('surface-state-retry'));
      events.click({ target: { closest: (selector) => (selector === '.surface-state-retry' ? {} : null) } });
      await settle();
    },
    async submit() {
      events.submit({ preventDefault() {}, target: { closest: (selector) => (html.includes(selector.slice(1, -1)) ? {} : null) } });
      await settle();
    },
    async pass(ms, step = 2_000) {
      for (let left = ms; left > 0; left -= step) {
        clock.now += step;
        for (const [id, timer] of [...timers]) if (timer.at <= clock.now) { timers.delete(id); timer.fn(); }
        own.tick();
        await settle();
      }
    },
    async back() { history.at -= 1; own.popped(); await settle(); },
  };
  const own = api.mount(box, ctx, host);
  at.own = own;
  return settle().then(() => at);
}

// ── bringing something in ──
const OLD = { drive: 'd2', name: 'THINKPAD', size: 320 * GB, free: 1, used: 212 * GB, kind: 'external', refused: 'cant_write' };
const PLACE = { drive: 'd1', name: 'blue drive', size: 8000 * GB, free: 2000 * GB, kind: 'external', source_refused: 'a_place' };
const LOOK = { name: 'THINKPAD', what: 'drive', files: 118364, bytes: 212 * GB, more: false, room: { place: 'p1', free: 2000 * GB, fits: true } };
const entries = (count, at = 0) => Array.from({ length: count }, (_, n) => ({ name: `file ${at + n}.zip`, path: `/home/sam/in/file ${at + n}.zip`, what: 'file', size: 1000, opens: true }));
const START = { entries: [{ name: 'Downloads', path: '/home/sam/Downloads', what: 'folder' }, { name: 'sam', path: '/home/sam', what: 'folder' }] };
const DOWNLOADS = {
  at: '/home/sam/Downloads', up: '/home/sam', hidden: 12, next: null,
  entries: [
    { name: 'old laptop', path: '/home/sam/Downloads/old laptop', what: 'folder' },
    { name: 'takeout-1.zip', path: '/home/sam/Downloads/takeout-1.zip', what: 'file', size: 2 * GB, opens: true },
    { name: 'thinkpad.dmg', path: '/home/sam/Downloads/thinkpad.dmg', what: 'file', size: 64 * GB },
  ],
};
const bring = (over = {}, { now, part } = {}) => {
  const journal = { drives: { drives: [OLD, PLACE] }, browse: START, look: LOOK, bundles: { id: 'b8' }, ...over };
  return panel('bring', {
    now, bundle: part, answer(url, body) {
      const key = url.startsWith('browse?at=') ? decodeURIComponent(url.slice(10)) : url;
      const got = key in journal ? journal[key] : url.startsWith('browse') ? journal.browse : undefined;
      if (got === undefined) throw new Error(`asked for ${url}`);
      return typeof got === 'function' ? got(body, url) : got;
    },
  }).then((at) => Object.assign(at, { journal }));
};

const counts = (at, count) => [['count_quantity', at.window.JournalI18n.cardinalQuantity(count)], ['count', String(count)]];

(async () => {
  await test('a whole drive goes in after one look and one yes', async () => {
    const at = await bring();
    await at.press('d2', 'data-bring-drive');
    assert.deepStrictEqual(at.sent, [['look', { drive: 'd2' }]]);
    assert.ok(/118,364/.test(at.text()) && /212 GB/.test(at.text()) && /2\.0 TB/.test(at.text()));
    await at.press('send');
    assert.deepStrictEqual(at.sent.slice(1), [['bundles', { drive: 'd2' }]]);
    assert.deepStrictEqual(at.opened, [['b8', false]]);
  });

  await test('the disk a computer runs from comes in with a name', async () => {
    const at = await bring({ drives: { drives: [{ ...OLD, name: '/' }] }, look: { ...LOOK, name: '/' } });
    const main = at.window.JournalI18n.render('journal.window.archive.setup.main');
    assert.ok(at.text().includes(main) && !at.text().split(' ').includes('/'));
    await at.press('d2', 'data-bring-drive');
    assert.ok(at.text().includes(`&quot;${main}&quot;`) && !at.text().includes('&quot;/&quot;'), at.text());
    await at.press('send');
    assert.deepStrictEqual(at.sent.at(-1), ['bundles', { drive: 'd2', name: main }]);

    // The same disk in the file picker.
    const files = await bring({ browse: { entries: [{ name: '/', path: '/', what: 'folder', is: 'drive' }] }, 'browse?at=%2F': { at: '/', name: '/', entries: [] }, look: { ...LOOK, name: '/', what: 'folder' } });
    await files.press('browse');
    assert.ok(files.text().includes(main) && files.shows().includes(`open &quot;${main}&quot;`) && !files.text().split(' ').includes('/'), files.text());
    assert.ok(files.says('bring.drive') && !files.says('bring.folder'), files.text());
    await files.pick(0);
    await files.press('look');
    assert.ok(files.text().includes(`&quot;${main}&quot;`) && !files.text().includes('&quot;/&quot;'), files.text());
    files.journal.look = () => new Promise(() => {});
    await files.press('back');
    await files.press('look');
    assert.ok(files.text().includes(`&quot;${main}&quot;`) && !files.text().includes('&quot;/&quot;'), files.text());
    const inside = await bring({ browse: { entries: [{ name: '/', path: '/', what: 'folder', is: 'drive' }] }, '/': { at: '/', entries: [] } });
    await inside.press('browse');
    await inside.press('0', 'data-bring-open');
    assert.ok(inside.text().includes(main) && !inside.text().split(' ').includes('/'), inside.text());
  });

  await test('a drive that can only be read can come in, and one that can\'t be read can\'t', async () => {
    for (const refused of ['cant_write', 'cant_be_checked', 'not_ours']) {
      const at = await bring({ drives: { drives: [{ ...OLD, refused }] } });
      assert.deepStrictEqual(at.acts('data-bring-drive'), ['d2'], refused);
    }
    for (const source of ['cannot_open', 'source_in_journal', 'zzz']) {
      const at = await bring({ drives: { drives: [{ ...OLD, source_refused: source }] } });
      assert.deepStrictEqual(at.acts('data-bring-drive'), [], source);
      assert.ok(/THINKPAD/.test(at.text()) && !at.text().includes(source));
    }
    const quiet = await bring({ drives: { drives: [{ ...OLD, quiet: true }] } });
    assert.deepStrictEqual(quiet.acts('data-bring-drive'), []);
    // The archive's own drive isn't even named.
    assert.ok(!/blue drive/.test((await bring()).text()));
  });

  await test('a drive is found while the page is open, and one brought in before has the way to it', async () => {
    const at = await bring({ drives: { drives: [] } });
    assert.deepStrictEqual(at.acts('data-bring-drive'), []);
    at.journal.drives = { drives: [{ ...OLD, brought_in: 'b3' }] };
    await at.pass(12_000);
    assert.deepStrictEqual(at.acts('data-bring-drive'), ['d2']);
    assert.ok(/data-archive-bundle="b3"/.test(at.shows()) && at.says('bring.already') && at.says('bring.already.rest'), at.text());
  });

  await test('no page asks which of the owner\'s devices it is on', async () => {
    for (const file of ['archive', 'stars', 'setup', 'key', 'bring', 'bundle']) {
      const source = fs.readFileSync(path.join(OWN, `${file}.js`), 'utf8');
      assert.ok(!/\.here\b|host_required/.test(source), file);
    }
    // It names the computer that the files are on, which needn't be this one.
    const at = await bring();
    assert.ok(at.says('bring.files') && at.acts().includes('browse'));
    await at.press('browse');
    assert.ok(at.says('bring.browse.start'));
    // What can't be opened isn't said to be empty.
    const shut = await bring({ browse: () => refuse('cannot_open') });
    await shut.press('browse');
    assert.ok(shut.says('bring.refused.open') && !shut.says('bring.empty'));
  });

  await test('the list of folders goes in, up and back, and never into the address', async () => {
    const at = await bring({ '/home/sam/Downloads': DOWNLOADS, '/home/sam': { at: '/home/sam', up: '', entries: [START.entries[0]] } });
    await at.press('browse');
    await at.press('0', 'data-bring-open');
    assert.ok(/old laptop/.test(at.text()) && /12/.test(at.text()));
    await at.press('up');
    assert.ok(/<h1[^>]*>sam</.test(at.shows()));
    await at.back();
    assert.ok(/old laptop/.test(at.text()));
    await at.back();
    await at.back();
    assert.deepStrictEqual(at.acts('data-bring-drive'), ['d2']);
    assert.ok(at.pushed.length === 3 && at.pushed.every(([url]) => url === '/app/archive/?page=bring'));
  });

  await test('a folder on windows is called by its name', async () => {
    const at = await bring({ browse: { entries: [{ name: 'BLUE (E:)', path: 'E:\\', what: 'folder', is: 'drive' }] },
      'E:\\': { at: 'E:\\', entries: [{ name: 'photos', path: 'E:\\photos', what: 'folder' }] }, 'E:\\photos': { at: 'E:\\photos', up: 'E:\\', entries: [] } });
    await at.press('browse');
    await at.press('0', 'data-bring-open');
    assert.ok(/<h\d[^>]*>E:</.test(at.shows()), at.shows());
    await at.press('0', 'data-bring-open');
    assert.ok(/<h\d[^>]*>photos</.test(at.shows()) && !at.text().includes('\\'), at.shows());
  });

  await test('several go in as themselves, and another folder lets go of them', async () => {
    const at = await bring({ '/home/sam/Downloads': DOWNLOADS, '/home/sam/Downloads/old laptop': { at: '/home/sam/Downloads/old laptop', up: '/home/sam/Downloads', entries: [] }, look: { ...LOOK, name: 'Downloads' } });
    await at.press('browse');
    assert.ok(!at.acts().includes('look'));
    await at.press('0', 'data-bring-open');
    await at.pick(0);
    await at.pick(1);
    await at.pick(0, false);
    await at.press('look');
    assert.deepStrictEqual(at.sent, [['look', { paths: ['/home/sam/Downloads/takeout-1.zip'] }]]);
    await at.press('back');
    assert.ok(at.acts().includes('look') && /old laptop/.test(at.text()));
    await at.press('0', 'data-bring-open');
    assert.ok(!at.acts().includes('look'));
    assert.ok(!/<ul class="archive-entries"><li/.test(at.shows()));
  });

  await test('a disk image says what it is before it\'s picked, and names are only text', async () => {
    const nasty = '<img src=x onerror=alert(1)>';
    const at = await bring({ browse: { at: '/x', up: '', entries: [...DOWNLOADS.entries, { name: nasty, path: `/x/${nasty}`, what: 'folder' }], hidden: 0 } });
    await at.press('browse');
    const rows = at.shows().split('<li').slice(1);
    assert.ok(rows[2].length > rows[1].length + 30, 'the disk image has its sentence');
    assert.ok(!at.shows().includes('<img'));
  });

  await test('a long folder comes in pages, and one that doesn\'t open says so', async () => {
    const at = await bring({ browse: (_body, url) => {
      const after = Number(new URLSearchParams(url.split('?')[1] || '').get('after')) || 0;
      return { at: '/x', up: '', entries: entries(200, after), next: after < 4800 ? after + 200 : null, hidden: 0 };
    } });
    await at.press('browse');
    await at.pick(3);
    for (let pages = 0; at.acts().includes('more'); pages += 1) { assert.ok(pages < 30); await at.press('more'); }
    assert.strictEqual(at.shows().split('data-bring-pick=').length - 1, 5000);
    assert.strictEqual(at.shows().split(' checked').length - 1, 1);
    const shut = await bring({ '/home/sam/Downloads': () => refuse('cannot_open') });
    await shut.press('browse');
    await shut.press('0', 'data-bring-open');
    assert.ok(/role="alert"/.test(shut.shows()) && /Downloads/.test(shut.text()));
    // What was picked before it is still picked.
    const kept = await bring({ '/home/sam/Downloads': DOWNLOADS, '/home/sam/Downloads/old laptop': () => refuse('cannot_open') });
    await kept.press('browse');
    await kept.press('0', 'data-bring-open');
    await kept.pick(1);
    await kept.press('0', 'data-bring-open');
    assert.ok(/role="alert"/.test(kept.shows()) && kept.acts().includes('look') && kept.shows().split(' checked').length === 2);
  });

  await test('what was found is what the page says', async () => {
    const found = async (look, drive = OLD) => {
      const at = await bring({ look: { ...LOOK, ...look }, drives: { drives: [drive] } });
      await at.press('d2', 'data-bring-drive');
      return at;
    };
    const plain = await found({});
    const fits = plain.text();
    const notes = (at) => at.shows().split('archive-card--note').length - 1;
    assert.strictEqual(notes(plain), 0);
    // Counting stopped, so "it fits" is never said for it. A drive's own size still counts.
    const more = await found({ more: true, bytes: 5 * GB }, { ...OLD, used: undefined });
    assert.ok(more.acts().includes('send') && more.says('bring.found.least', [['count', LOOK.files.toLocaleString(more.window.JournalI18n.formatLocale)]]) && notes(more) === 1);
    const whole = await found({ more: true, bytes: 5 * GB });
    assert.ok(/212 GB/.test(whole.text()) && whole.acts().includes('send'));
    const big = await found({ more: true, bytes: 5 * GB }, { ...OLD, used: 2100 * GB });
    assert.ok(!big.acts().some((act) => ['send', 'again', 'as_is'].includes(act)) && /100 GB/.test(big.text()));
    const short = await found({ bytes: 212 * GB, room: { place: 'p1', free: 96 * GB, fits: false } });
    assert.deepStrictEqual(short.acts(), ['back']);
    assert.ok(/116 GB/.test(short.text()));
    const nothing = await found({ files: 0, bytes: 0, missing: ['x'], already: 'b3' });
    assert.deepStrictEqual(nothing.acts(), ['back']);
    const away = await found({ room: { place: 'p1', there: false } });
    assert.ok(away.acts().includes('send') && notes(away) === 1 && !away.says('bring.found.free') && plain.says('bring.found.free'));
    // Two drives and one port: swapping them would never finish.
    assert.ok(away.says('bring.away.drive'));
    const both = await found({ missing: ['takeout-003.zip'], already: 'b3' });
    assert.ok(/takeout-003\.zip/.test(both.text()) && /data-archive-bundle="b3"/.test(both.shows()) && both.says('bring.as.is.what'));
    await both.press('again');
    assert.deepStrictEqual(both.sent.at(-1), ['bundles', { drive: 'd2', again: true, as_is: true }]);
    // The same card with new photos on it, or another that says the same of
    // itself: nobody may think that all of it is saved.
    const had = async (bundle, look = {}) => {
      const at = await bring({ look: { ...LOOK, already: 'b3', ...look }, drives: { drives: [OLD] } });
      at.journal['bundles/b3'] = () => { if (bundle instanceof Error) throw bundle; return bundle; };
      await at.press('d2', 'data-bring-drive');
      return at;
    };
    const BEFORE = { id: 'b3', name: 'nikon', from: 'drive', state: 'in_archive', stars: 2, added: '2026-12-03T09:00:00Z' };
    const when = [['day', both.window.SolArchiveStars.day(BEFORE.added)]];
    const card = await had(BEFORE);
    assert.ok(card.says('bring.already') && card.says('bring.already.when', when) && card.says('bring.already.rest'), card.text());
    assert.ok(/data-archive-bundle="b3"/.test(card.shows()) && card.acts().includes('again') && !card.acts().includes('send'));
    for (const quiet of [new Error('lost'), null, { ...BEFORE, added: undefined }]) {
      const at = await had(quiet);
      assert.ok(at.says('bring.already') && at.says('bring.already.rest') && !/it was added|undefined|Invalid|NaN/.test(at.text()), at.text());
    }
    assert.ok(!plain.says('bring.already.rest'));
    // Nothing waits for that, a name typed meanwhile stays, and it never lands
    // on what was picked next.
    const slow = async () => {
      const say = [];
      const at = await bring({ look: { ...LOOK, already: 'b3' }, drives: { drives: [OLD] }, 'bundles/b3': () => new Promise((end) => { say.push(() => end(BEFORE)); }) });
      await at.press('d2', 'data-bring-drive');
      assert.ok(at.says('bring.already') && at.says('bring.already.rest') && !at.says('bring.already.when', when) && say.length === 1, at.text());
      return { at, say: async () => { say[0](); await at.settle(); } };
    };
    const typing = await slow();
    typing.at.field('archive-bring-name').value = 'nikon, december';
    await typing.say();
    assert.ok(typing.at.says('bring.already.when', when) && typing.at.field('archive-bring-name').value === 'nikon, december', typing.at.text());
    const next = await slow();
    await next.at.press('back');
    Object.assign(next.at.journal, { look: { ...LOOK, name: 'another', already: 'b5' } });
    next.at.journal['bundles/b5'] = () => { throw new Error('lost'); };
    await next.at.press('d2', 'data-bring-drive');
    await next.say();
    assert.ok(next.at.says('bring.already') && !next.at.says('bring.already.when', when), next.at.text());
    const gap = await found({ missing: ['takeout-003.zip'] });
    assert.ok(!gap.acts().includes('send'));
    await gap.press('as_is');
    assert.deepStrictEqual(gap.sent.at(-1), ['bundles', { drive: 'd2', as_is: true }]);
    const parts = await found({ parts: [{ name: 'takeout-2024', have: [1, 2, 3] }, { name: 'other', have: [1] }] });
    // A gap says nothing about what comes after it, so both are said.
    const unsure = await found({ missing: ['t-3.zip'], parts: [{ name: 't', have: [1, 2, 4] }] });
    assert.ok(/t-3\.zip/.test(unsure.text()) && /1, 2, 4/.test(unsure.text()) && unsure.says('bring.as.is.what') && !parts.says('bring.as.is.what'));
    // Counting stopped early and it's too big already: no size is made up.
    const some = await found({ more: true, bytes: 5 * GB, room: { place: 'p1', free: 96 * GB, fits: false } }, { ...OLD, used: undefined });
    assert.ok(some.says('bring.short.some') && !/\b0 B\b/.test(some.text()));
    assert.ok(/takeout-2024.*1, 2, 3/.test(parts.text()) && /"other"/.test(parts.text().replaceAll('&quot;', '"')));
  });

  await test('the name is the owner\'s, and stays while the page is drawn again', async () => {
    const at = await bring();
    await at.press('d2', 'data-bring-drive');
    at.field('archive-bring-name').value = 'old "ThinkPad" <b>';
    at.own.draw();
    assert.strictEqual(at.field('archive-bring-name').value, 'old "ThinkPad" <b>');
    await at.press('send');
    assert.deepStrictEqual(at.sent.at(-1), ['bundles', { drive: 'd2', name: 'old "ThinkPad" <b>' }]);
  });

  await test('a lost answer is looked up, and nothing is sent again by itself', async () => {
    let drives = [OLD];
    const at = await bring({ drives: () => ({ drives }), bundles: () => { drives = [{ ...OLD, brought_in: 'b8' }]; return new Error('lost'); } });
    await at.press('d2', 'data-bring-drive');
    await at.press('send');
    assert.deepStrictEqual(at.opened, [['b8', false]]);
    assert.strictEqual(at.sent.filter(([url]) => url === 'bundles').length, 1);
    // The journal started again, and the same number is another drive now.
    let after = [OLD];
    const other = await bring({ drives: () => ({ drives: after }), bundles: () => { after = [{ ...OLD, name: 'PHOTOS', used: 3, brought_in: 'b1' }]; return new Error('lost'); } });
    await other.press('d2', 'data-bring-drive');
    other.field('archive-bring-name').value = 'studio';
    await other.press('send');
    assert.deepStrictEqual([other.opened, other.says('bring.unsent'), other.field('archive-bring-name').value], [[], true, 'studio']);
    await other.pass(20_000);
    assert.strictEqual(other.sent.filter(([url]) => url === 'bundles').length, 1);
    // The same name isn't enough to call it the same drive.
    for (const differs of [{ used: 3 }, { size: 500 * GB }]) {
      let now = [OLD];
      const twin = await bring({ drives: () => ({ drives: now }), bundles: () => { now = [{ ...OLD, ...differs, brought_in: 'b1' }]; return new Error('lost'); } });
      await twin.press('d2', 'data-bring-drive');
      await twin.press('send');
      assert.deepStrictEqual(twin.opened, []);
    }
    // Nobody can say where it went: the page asks again, with the name that was given.
    const never = await bring({ '/home/sam/Downloads': DOWNLOADS, bundles: () => new Error('lost') });
    await never.press('browse');
    await never.press('0', 'data-bring-open');
    await never.pick(1);
    await never.press('look');
    never.field('archive-bring-name').value = 'studio';
    await never.press('send');
    assert.ok(/role="alert"/.test(never.shows()) && never.opened.length === 0);
    assert.strictEqual(never.field('archive-bring-name').value, 'studio');
    const files = await bring({ '/home/sam/Downloads': DOWNLOADS, look: () => ({ ...LOOK, name: 'takeout-1' }), bundles: () => { files.journal.look = { ...LOOK, already: 'b9' }; return new Error('lost'); } });
    await files.press('browse');
    await files.press('0', 'data-bring-open');
    await files.pick(1);
    await files.press('look');
    await files.press('send');
    assert.deepStrictEqual(files.opened, [['b9', false]]);
  });

  await test('a drive that the journal no longer knows is picked again, never another one sent', async () => {
    for (const where of ['look', 'bundles']) {
      const at = await bring({ [where]: () => refuse('drive_gone') });
      at.journal.drives = { drives: [{ ...OLD, drive: 'd2-next', name: 'PHOTOS' }] };
      await at.press('d2', 'data-bring-drive');
      if (where === 'bundles') await at.press('send');
      assert.ok(at.says('bring.drive.lost') && at.opened.length === 0, where);
      assert.deepStrictEqual(at.acts('data-bring-drive'), ['d2-next'], where);
    }
    // And then no list either: what was listed before can't be pressed, and the
    // page looks again by itself.
    const at = await bring({ bundles: () => { at.journal.drives = () => new Error('restarting'); return refuse('drive_gone'); } });
    await at.press('d2', 'data-bring-drive');
    await at.press('send');
    assert.deepStrictEqual([at.acts('data-bring-drive'), at.says('bring.drive.lost')], [[], true]);
    at.journal.drives = { drives: [{ ...OLD, drive: 'd9' }] };
    await at.pass(12_000);
    assert.deepStrictEqual([at.acts('data-bring-drive'), at.says('bring.drive.lost')], [['d9'], true]);
  });

  await test('a drive that says nothing is never an empty one', async () => {
    for (const look of [{ quiet: true }, { ...LOOK, files: 0, bytes: 0, quiet: true }, null]) {
      const at = await bring({ look });
      await at.press('d2', 'data-bring-drive');
      assert.ok(!at.says('bring.nothing.title') && at.says('bring.bad', [['source', 'THINKPAD']]), JSON.stringify(look));
      assert.strictEqual(at.says('bring.refused.quiet'), look !== null);
      assert.deepStrictEqual(at.acts(), ['retry', 'back']);
    }
    const at = await bring({ '/home/sam/Downloads': { quiet: true } });
    await at.press('browse');
    await at.press('0', 'data-bring-open');
    assert.ok(at.says('bring.refused.quiet') && /role="alert"/.test(at.shows()) && !at.says('bring.empty') && /Downloads/.test(at.text()));
    const long = await bring({ browse: (_body, url) => (url.includes('after=') ? { quiet: true } : { at: '/x', up: '', entries: entries(200), next: 200 }) });
    await long.press('browse');
    await long.press('more');
    assert.ok(long.says('bring.more.failed') && long.acts().includes('more') && long.shows().split('data-bring-pick=').length === 201);
  });

  const look1 = async (over = {}, more = {}) => {
    const at = await bring({ '/home/sam/Downloads': DOWNLOADS, look: { ...LOOK, name: 'takeout-1' }, ...over }, more);
    if (!more.part) await at.press('browse');
    await at.press('0', 'data-bring-open');
    await at.pick(1);
    return at;
  };
  await test('when one came in before is never said of what was picked after it', async () => {
    const at = await look1({ look: { ...LOOK, name: 'takeout-1', already: 'b3' }, 'bundles/b3': { id: 'b3', name: 'old', state: 'in_archive', added: '2026-12-03T09:00:00Z' } });
    const when = [['day', at.window.SolArchiveStars.day('2026-12-03T09:00:00Z')]];
    await at.press('look');
    assert.ok(at.says('bring.already.when', when), at.text());
    await at.press('back');
    at.journal.look = { ...LOOK, name: 'takeout-2', already: 'b5' };
    await at.press('look');
    assert.ok(at.says('bring.already') && !at.says('bring.already.when', when), at.text());
  });

  await test('going back while the journal looks leaves that look, and a page that works', async () => {
    let answer;
    const at = await look1({ look: () => new Promise((done) => { answer = done; }) });
    await at.press('look');
    assert.deepStrictEqual(at.acts(), []);
    await at.back();
    assert.ok(/<h1/.test(at.shows()) && at.acts('data-bring-open').length === 2 && at.acts().includes('up'));
    answer(LOOK);
    await at.settle();
    assert.ok(!at.acts().includes('send') && at.acts().includes('up'));
  });

  await test('a folder that is still opening can\'t be looked at with what was picked before', async () => {
    const at = await look1({ '/home/sam/Downloads/old laptop': () => new Promise(() => {}) });
    assert.ok(at.acts().includes('look'));
    await at.press('0', 'data-bring-open');
    assert.ok(!at.acts().includes('look') && at.acts().includes('up'));
  });

  await test('going back while it is being sent still ends at the bundle, or where the owner is', async () => {
    let answer;
    const sending = async () => {
      const at = await look1({ bundles: () => new Promise((done) => { answer = done; }) });
      await at.press('look');
      await at.press('send');
      await at.back();
      assert.ok(at.says('bring.sending', [['source', 'takeout-1']]));
      return at;
    };
    const at = await sending();
    answer({ id: 'b8' });
    await at.settle();
    assert.deepStrictEqual(at.opened, [['b8', false]]);
    const no = await sending();
    answer(refuse('source_not_there'));
    await no.settle();
    assert.ok(no.says('bring.refused.gone'));
    await no.press('back');
    // The browser is on the folder before, and so is the page.
    assert.ok(no.says('bring.browse') && no.acts().includes('up'));
    const part = await look1({ 'bundles/b7/add_part': () => new Promise((done) => { answer = done; }) }, { part: 'b7' });
    await part.press('look');
    await part.back();
    answer(refuse('source_not_there'));
    await part.settle();
    assert.ok(part.says('bring.refused.gone') && part.says('bring.browse') && part.opened.length === 0);
  });

  await test('a journal that never answers doesn\'t hold the page', async () => {
    const look = await bring({ look: () => SILENCE });
    await look.press('d2', 'data-bring-drive');
    await look.pass(40_000);
    assert.deepStrictEqual(look.acts(), ['retry', 'back']);
    // It was made, and only the answer is missing. Then no answer and no bundle.
    for (const made of [true, false]) {
      const at = await bring({ bundles: () => { if (made) at.journal.drives = { drives: [{ ...OLD, brought_in: 'b8' }] }; return SILENCE; } });
      await at.press('d2', 'data-bring-drive');
      await at.press('send');
      await at.pass(70_000);
      assert.deepStrictEqual(at.opened, made ? [['b8', false]] : []);
      assert.strictEqual(at.says('bring.unsent') && at.acts().includes('send'), !made);
      assert.strictEqual(at.sent.filter(([url]) => url === 'bundles').length, 1);
    }
  });

  await test('an answer that says nothing about the bundle is looked up, whatever its reason', async () => {
    const at = await bring({ bundles: () => { at.journal.drives = { drives: [{ ...OLD, brought_in: 'b8' }] }; return refuse('internal', 500); } });
    await at.press('d2', 'data-bring-drive');
    await at.press('send');
    assert.deepStrictEqual(at.opened, [['b8', false]]);
  });

  await test('the same again after no answer is the same bundle, and a second new one is asked about', async () => {
    const at = await look1({ bundles: () => new Error('lost') });
    await at.press('look');
    await at.press('send');
    at.journal.bundles = { id: 'b8' };
    await at.press('send');
    assert.deepStrictEqual([at.questions.length, at.opened], [0, [['b8', false]]]);
    const again = await look1({ look: { ...LOOK, name: 'takeout-1', already: 'b3' }, bundles: () => new Error('lost') });
    await again.press('look');
    await again.press('again');
    again.journal.bundles = { id: 'b9' };
    await again.press('again');
    assert.deepStrictEqual([again.questions.length, again.opened], [1, []]);
    again.goOn = true;
    await again.press('again');
    assert.deepStrictEqual(again.opened, [['b9', false]]);
  });

  await test('a bundle that only the second press finds is opened, and no third one is made', async () => {
    for (const act of ['send', 'again']) {
      const before = act === 'again' ? 'b3' : undefined;
      for (const drive of [true, false]) {
        let out = false; // the link is gone with the answer, so nothing can be looked up either
        let now = before;
        const over = {
          bundles: () => { now = 'b8'; out = true; return new Error('lost'); },
          drives: () => (out ? new Error('out') : { drives: [{ ...OLD, brought_in: now }] }),
          look: () => (out ? new Error('out') : { ...LOOK, name: 'takeout-1', already: now }),
        };
        const at = drive ? await bring(over) : await look1(over);
        await (drive ? at.press('d2', 'data-bring-drive') : at.press('look'));
        await at.press(act);
        await at.pass(70_000);
        assert.ok(at.says('bring.unsent') && !at.opened.length, `${act} ${drive}`);
        out = false;
        await at.press(act);
        assert.deepStrictEqual([at.opened, at.questions.length, at.sent.filter(([url]) => url === 'bundles').length], [[['b8', false]], 0, 1], `${act} ${drive}`);
      }
    }
  });

  await test('the same one again, with a name that was changed after a lost answer, is still one bundle', async () => {
    for (const drive of [true, false]) {
      let out = false;
      let now = 'b3';
      const over = {
        bundles: () => { now = 'b8'; out = true; return new Error('lost'); },
        drives: () => (out ? new Error('out') : { drives: [{ ...OLD, brought_in: now }] }),
        look: () => (out ? new Error('out') : { ...LOOK, name: 'takeout-1', already: now }),
        'bundles/b8/name': {},
      };
      const at = drive ? await bring(over) : await look1(over);
      await (drive ? at.press('d2', 'data-bring-drive') : at.press('look'));
      await at.press('again');
      await at.pass(70_000);
      assert.ok(at.says('bring.unsent'));
      out = false;
      at.field('archive-bring-name').value = 'studio';
      await at.press('again');
      assert.deepStrictEqual([at.opened, at.questions.length], [[['b8', false]], 0]);
      assert.deepStrictEqual(at.sent.filter(([url]) => url.startsWith('bundles')).map(([url]) => url), ['bundles', 'bundles/b8/name']);
      assert.deepStrictEqual(at.sent.at(-1)[1], { name: 'studio' });
    }
    // Until its name has been changed it is still on its way: nothing can be
    // pressed, and the way back is kept for when it's done.
    for (const drive of [true, false]) {
      let now = 'b3';
      let named;
      const at = await (drive ? bring : look1)({
        bundles: () => { now = 'b8'; return new Error('lost'); },
        drives: () => (now === 'b8' && !named ? new Error('out') : { drives: [{ ...OLD, brought_in: now }] }),
        look: () => (now === 'b8' && !named ? new Error('out') : { ...LOOK, name: 'takeout-1', already: now }),
        'bundles/b8/name': () => new Promise((done) => { named = done; }),
      });
      await (drive ? at.press('d2', 'data-bring-drive') : at.press('look'));
      await at.press('again');
      await at.pass(70_000);
      assert.ok(at.says('bring.unsent'));
      named = () => {};
      at.field('archive-bring-name').value = 'studio';
      await at.press('again');
      at.own.draw();
      assert.deepStrictEqual([at.acts(), at.opened], [[], []]);
      named({});
      await at.settle();
      assert.deepStrictEqual(at.opened, [['b8', false]]);
      assert.strictEqual(at.sent.filter(([url]) => url === 'bundles').length, 1);
    }
    // It turns up only after the owner was asked about it.
    let now = 'b3';
    const turned = await bring({
      bundles: () => new Error('lost'),
      drives: () => ({ drives: [{ ...OLD, brought_in: now }] }),
      look: () => ({ ...LOOK, already: now }),
      'bundles/b8/name': {},
    });
    turned.goOn = () => { now = 'b8'; return true; };
    await turned.press('d2', 'data-bring-drive');
    await turned.press('again');
    await turned.pass(70_000);
    turned.field('archive-bring-name').value = 'studio';
    await turned.press('again');
    assert.deepStrictEqual([turned.questions.length, turned.opened], [1, [['b8', false]]]);
    assert.strictEqual(turned.sent.filter(([url]) => url === 'bundles').length, 1);
    // Also its own name again counts, when the lost press had another.
    const again = await bring({ bundles: () => new Error('lost') });
    await again.press('d2', 'data-bring-drive');
    again.field('archive-bring-name').value = 'studio';
    await again.press('send');
    again.field('archive-bring-name').value = OLD.name;
    Object.assign(again.journal, { bundles: { id: 'b8' }, 'bundles/b8/name': {} });
    await again.press('send');
    assert.deepStrictEqual([again.sent.at(-1), again.opened], [['bundles/b8/name', { name: OLD.name }], [['b8', false]]]);
    // Of several lost presses, any can be the one that made it.
    const twice = await bring({ bundles: () => new Error('lost') });
    await twice.press('d2', 'data-bring-drive');
    await twice.press('send');
    twice.field('archive-bring-name').value = 'studio';
    await twice.press('send');
    Object.assign(twice.journal, { bundles: { id: 'b8' }, 'bundles/b8/name': {} });
    await twice.press('send');
    assert.deepStrictEqual([twice.sent.at(-1), twice.opened], [['bundles/b8/name', { name: 'studio' }], [['b8', false]]]);
    // A name that was given to it somewhere else since stays.
    for (const name of [OLD.name, 'studio']) {
      const renamed = await bring({ bundles: () => new Error('lost') });
      await renamed.press('d2', 'data-bring-drive');
      renamed.field('archive-bring-name').value = name;
      await renamed.press('send');
      renamed.journal.bundles = { id: 'b8' };
      await renamed.press('send');
      assert.deepStrictEqual([renamed.opened, renamed.sent.filter(([url]) => url.endsWith('/name'))], [[['b8', false]], []]);
    }
    // The bundle opens also when its name can't be changed. One that was made
    // at the first press got its name with it.
    const late = await bring({ bundles: () => new Error('lost') });
    await late.press('d2', 'data-bring-drive');
    await late.press('send');
    late.field('archive-bring-name').value = 'studio';
    Object.assign(late.journal, { bundles: { id: 'b8' }, 'bundles/b8/name': new Error('no') });
    await late.press('send');
    assert.deepStrictEqual(late.opened, [['b8', false]]);
    const plain = await bring();
    await plain.press('d2', 'data-bring-drive');
    plain.field('archive-bring-name').value = 'studio';
    await plain.press('send');
    assert.ok(!plain.sent.some(([url]) => url.endsWith('/name')));
  });

  await test('a lost answer about one thing asks nothing about another, or about the same one with a name', async () => {
    const at = await bring({ drives: { drives: [OLD, { ...OLD, drive: 'd5', name: 'PHOTOS', used: 9 * GB }] }, bundles: () => new Error('lost') });
    await at.press('d2', 'data-bring-drive');
    await at.press('send');
    at.field('archive-bring-name').value = 'studio';
    await at.press('send');
    await at.press('back');
    await at.press('d5', 'data-bring-drive');
    at.journal.bundles = { id: 'b9' };
    await at.press('send');
    assert.deepStrictEqual([at.questions.length, at.opened], [0, [['b9', false]]]);
    assert.deepStrictEqual(at.sent.filter(([url]) => url === 'bundles').map(([, body]) => body), [{ drive: 'd2' }, { drive: 'd2', name: 'studio' }, { drive: 'd5' }]);
    // A new one with another name could be a second one. The owner says no.
    const again = await look1({ look: { ...LOOK, name: 'takeout-1', already: 'b3' }, bundles: () => new Error('lost') });
    await again.press('look');
    await again.press('again');
    again.field('archive-bring-name').value = 'studio';
    await again.press('again');
    assert.ok(again.questions.length === 1 && again.shows().includes(again.window.JournalI18n.renderHtml('journal.window.shared.write.not.sent')) && !again.says('bring.unsent'));
    assert.strictEqual(again.sent.filter(([url]) => url === 'bundles').length, 1);
  });

  await test('a name that isn\'t proper text is shown, and can\'t be picked or opened', async () => {
    const at = await bring({ browse: { at: '/x', up: '', entries: [{ name: 'caf?', what: 'folder' }, { name: 'ok.zip', path: '/x/ok.zip', what: 'file', size: 5, opens: true }, { name: '<img src=x>', what: 'file', size: 5 }], hidden: 0 } });
    await at.press('browse');
    assert.ok(at.says('bring.whole') && /caf\?/.test(at.text()) && !/data-bring-pick="[02]"/.test(at.shows()) && !at.shows().includes('<img'));
    assert.deepStrictEqual(at.acts('data-bring-open'), []);
    await at.pick(1);
    await at.press('look');
    assert.deepStrictEqual(at.sent.at(-1), ['look', { paths: ['/x/ok.zip'] }]);
  });

  await test('a part without an answer is left to its bundle\'s page', async () => {
    for (const [answer, to] of [[new Error('lost'), 'b7'], [refuse('internal', 503), 'b7'], [refuse('no_such_bundle', 404, { instead: 'b12' }), 'b12']]) {
      const at = await look1({ 'bundles/b7/add_part': () => answer }, { part: 'b7' });
      await at.press('look');
      assert.deepStrictEqual(at.opened, [[to, true]]);
    }
  });

  await test('a drive is told apart by its size too', async () => {
    const at = await bring({ drives: { drives: [{ ...OLD, used: undefined }, { ...OLD, drive: 'd3', size: 500 * GB, used: undefined }, { drive: 'd4', name: 'odd' }] } });
    assert.ok(/320 GB/.test(at.text()) && /500 GB/.test(at.text()) && !/undefined|NaN/.test(at.text()));
    assert.ok(at.shows().includes(`<span>${at.window.JournalI18n.renderHtml('journal.window.archive.bring.drive')}</span>`));
    assert.ok(/212 GB.*320 GB/.test((await bring()).text()));
  });

  await test('typing draws nothing again, and a word that is being put together is never cut off', async () => {
    const found = await bring();
    await found.press('d2', 'data-bring-drive');
    const named = await panel('bundle', { bundle: 'b7', answer: () => found.bundle });
    for (const [at, id] of [[found, 'archive-bring-name'], [named, 'archive-bundle-name']]) {
      if (at === named) {
        found.bundle = { id: 'b7', name: 'old', state: 'reading', reading: { done: { files: 1 }, of: {} } };
        await at.pass(4_000);
        await at.press('name');
      }
      const before = at.box.draws;
      at.field(id).value = 'と';
      at.own.draw();
      assert.strictEqual(at.box.draws, before);
    }
    const input = named.field('archive-bundle-name');
    named.on('compositionstart');
    found.bundle = { ...found.bundle, reading: { done: { files: 900 }, of: {} } };
    await named.pass(4_000);
    assert.strictEqual(named.field('archive-bundle-name'), input);
    input.value = '東京';
    named.on('compositionend');
    assert.ok(/900/.test(named.text()) && named.field('archive-bundle-name').value === '東京');
  });

  await test('a second press while it goes sends nothing', async () => {
    let go;
    const at = await bring({ bundles: () => new Promise((resolve) => { go = resolve; }) });
    await at.press('d2', 'data-bring-drive');
    await at.press('send');
    assert.deepStrictEqual(at.acts(), []);
    go({ id: 'b8' });
    await at.settle();
    assert.deepStrictEqual(at.opened, [['b8', false]]);
  });

  await test('each refusal has a sentence of its own, and no code', async () => {
    const said = new Set();
    const codes = ['source_not_there', 'source_in_journal', 'a_place', 'no_place', 'no_room', 'cannot_open', 'zzz'];
    for (const code of codes) {
      const at = await bring({ bundles: () => refuse(code) });
      await at.press('d2', 'data-bring-drive');
      await at.press('send');
      assert.deepStrictEqual(at.acts(), ['retry', 'back'], code);
      assert.ok(!at.text().includes(code));
      said.add(at.text());
    }
    assert.strictEqual(said.size, codes.length);
  });

  await test('the missing part goes to its bundle', async () => {
    const at = await bring({ '/home/sam/Downloads': DOWNLOADS, 'bundles/b7/add_part': { id: 'b12' } }, { part: 'b7' });
    await at.press('0', 'data-bring-open');
    await at.pick(1);
    await at.press('look');
    assert.deepStrictEqual(at.sent, [['bundles/b7/add_part', { paths: ['/home/sam/Downloads/takeout-1.zip'] }]]);
    assert.deepStrictEqual(at.opened, [['b12', true]]);
    assert.ok(at.pushed.every(([url]) => url === '/app/archive/?page=bring&part=b7'));
    const no = await bring({ 'bundles/b7/add_part': () => refuse('source_not_there') }, { part: 'b7' });
    await no.pick(0);
    await no.press('look');
    assert.ok(/role="alert"/.test(no.shows()) && no.opened.length === 0);
  });

  // ── one bundle ──
  const B7 = { id: 'b7', name: 'thinkpad, old', from: 'drive', bytes: 112 * GB, files: 48248 };
  const LEFT = { id: '9f2c', count: 37, changed: 2 };
  const saving = (waits) => ({ ...B7, state: 'saving', saving: { place: 'p1', done: { files: 48211, bytes: 111 * GB }, of: { files: 48248, bytes: 112 * GB }, ...(waits ? { waits } : {}) } });
  const reading = (waits) => ({ ...B7, state: 'reading', reading: { done: { files: 41200, bytes: 74 * GB }, of: { bytes: 112 * GB }, ...(waits ? { waits } : {}) } });
  const IN = {
    ...B7, state: 'in_archive', stars: 2, original: { is: 'keep', why: 'only_place' },
    places: [{ place: 'p1', name: 'blue drive', there: true, state: 'saved', since: '2026-12-31T10:12:00Z', checked: '2026-12-31', tone: 'fresh' }],
    groups: [{ kind: 'photo', files: 21050 }, { kind: 'document', files: 1 }], problems: {}, closed_folders: 0, not_saved: 0, left_out_journal: false, without_parts: [],
  };
  const open = (bundle, over = {}, now = NOW) => {
    const journal = { b7: bundle, left: { left: [], next: null }, post: () => ({}), ...over };
    return panel('bundle', {
      now, bundle: 'b7', answer(url, body) {
        if (body) return journal.post(url.replace('bundles/b7/', ''), body, journal);
        const got = url.startsWith('bundles/b7/left') ? journal.left : journal.b7;
        return typeof got === 'function' ? got(url) : got;
      },
    }).then((at) => Object.assign(at, { journal }));
  };

  await test('one failure is drawn once, also when it is asked again and again', async () => {
    const list = await bring({ drives: new Error('no') });
    const one = await open(new Error('no'));
    for (const at of [list, one]) {
      assert.ok(at.shows().includes('class="error"'));
      const draws = at.box.draws;
      const asked = at.asked.length;
      const cards = at.cards();
      await at.pass(60_000);
      at.own.draw();
      assert.ok(at.asked.length > asked + 3);
      // The shell keeps what the newest cards were about, and only so many.
      assert.deepStrictEqual([at.box.draws, at.cards()], [draws, cards]);
      await at.retry();
      assert.ok(at.box.draws > draws && at.shows().includes('class="error"'));
    }
  });

  await test('every state has its own words, and none is a code', async () => {
    const states = [
      { ...B7, state: 'queued' }, { ...B7, state: 'refused', last: { ask: 'bring', code: 'source_not_there' } }, reading(), saving(), IN, { ...B7, state: 'damaged' }, { id: 'b7', name: B7.name, state: 'damaged' }, { ...B7, state: 'zzz' },
    ];
    const said = new Set();
    for (const bundle of states) {
      const at = await open(bundle);
      assert.ok(/thinkpad, old/.test(at.text()) && !/undefined|NaN|zzz/.test(at.text()), bundle.state);
      assert.strictEqual(at.acts().includes('stop'), ['queued', 'reading', 'saving'].includes(bundle.state) || (bundle.state === 'damaged' && 'from' in bundle), bundle.state);
      said.add(at.text());
    }
    assert.strictEqual(said.size, states.length);
  });

  const CAN = {
    unread_files: [saving, ['try_again', 'finish_without'], { left: LEFT }],
    plug_in_source: [saving, ['try_again', 'finish_without'], { left: { id: '9f2d', count: 12000 } }],
    nothing_saved: [saving, ['try_again'], {}],
    closed_folders: [saving, ['finish_without', 'start_over'], { left: { id: '9f2e', count: 3 } }],
    plug_in_place: [saving, ['try_again'], {}],
    place_failing: [saving, ['try_again'], {}],
    failed: [saving, ['try_again'], { code: 'odd_thing' }],
    make_room: [saving, ['try_again'], { free_up: 63 * GB }],
    password: [reading, ['stop'], {}],
    unknown_lock: [reading, ['stop'], {}],
    unread_zips: [reading, ['try_again'], { names: ['a.zip', 'b.zip'] }],
    locked_with_others: [reading, ['apart'], { names: ['a.zip', 'b.zip'] }],
    missing_part: [reading, ['add_part', 'go_on_without'], { names: ['takeout-003.zip'] }],
    source_changed: [reading, ['try_again', 'start_over'], {}],
    brand_new: [reading, ['try_again'], {}],
  };
  await test('each thing it waits for has its words, and exactly the steps that are possible', async () => {
    const said = new Set();
    for (const [why, [kind, can, more]] of Object.entries(CAN)) {
      const at = await open(kind({ why, can, ...more }));
      const steps = at.acts().filter((act) => !['name', 'which', 'stop'].includes(act));
      assert.deepStrictEqual([...steps].sort(), can.filter((act) => act !== 'stop').sort(), why);
      assert.strictEqual(at.acts().filter((act) => act === 'stop').length, 1, why);
      assert.ok(/archive-card--needs/.test(at.shows()));
      said.add(at.shows().match(/archive-card--needs">.*?<\/p>/s)[0]);
    }
    // A reason nobody has heard of and one that only failed share their sentence.
    assert.strictEqual(said.size, Object.keys(CAN).length - 1);
    assert.ok(/brand_new/.test((await open(reading({ why: 'brand_new', can: [] }))).text()));
    assert.ok(/odd_thing/.test((await open(saving({ why: 'failed', code: 'odd_thing', can: [] }))).text()));
    const own = await open(reading({ why: 'make_room', free_up: 2 * GB, on: 'journal', can: ['try_again'] }));
    assert.ok(!/blue drive/.test(own.text()) && /2\.0 GB/.test(own.text()));
  });

  await test('a step that can\'t be taken back is never the one that stands out', async () => {
    const main = (at) => (at.shows().match(/archive-button--main" data-bundle="(\w+)"/) || [])[1];
    const part = { why: 'missing_part', names: ['t-3.zip'], can: ['add_part', 'go_on_without'] };
    assert.strictEqual(main(await open(reading(part))), 'add_part');
    const only = await open(reading({ ...part, can: ['go_on_without'] }));
    assert.deepStrictEqual([main(only), only.acts().includes('go_on_without')], [undefined, true]);
    assert.strictEqual(main(await open(saving({ why: 'closed_folders', left: { id: 'x', count: 3 }, can: ['finish_without', 'start_over'] }))), 'start_over');
    assert.strictEqual(main(await open(saving({ why: 'unread_files', left: LEFT, can: ['try_again', 'finish_without'] }))), 'try_again');
  });

  await test('without the list it would leave out, there is no way to finish without it', async () => {
    const at = await open(saving({ why: 'plug_in_source', left: { count: 4 }, can: ['try_again', 'finish_without'] }));
    assert.ok(!at.acts().includes('finish_without'));
  });

  // ── a zip that is locked ──
  const ZIP = { ...B7, name: 'taxes-2016.zip', from: 'file' };
  const locked = () => ({ ...ZIP, state: 'reading', reading: { done: {}, waits: { why: 'password', can: ['stop'] } } });
  const listing = () => ({ ...ZIP, state: 'reading', reading: { done: { files: 3 } } });
  const PASSWORD = '#archive-lock-password';
  const type = (at, value) => { const field = at.field(PASSWORD.slice(1)); field.value = value; field.focus(); field.setSelectionRange(2, 2); return field; };
  const typed = (at) => at.field(PASSWORD.slice(1)).value;

  await test('a locked zip takes its password just as it was typed, and then goes on', async () => {
    const at = await open(locked(), { post: (_act, _body, journal) => { journal.b7 = listing(); return { right: true }; } });
    assert.ok(at.says('bundle.wait.password.title') && at.says('bundle.wait.password') && at.acts().includes('stop'));
    assert.ok(!at.says('lock.save.what') && /class="is-hidden"/.test(at.shows()));
    type(at, ' Steuer 2016 ');
    await at.submit();
    assert.deepStrictEqual(at.sent, [['bundles/b7/password', { password: ' Steuer 2016 ', save: false }]]);
    assert.ok(at.says('lock.right') && at.says('bundle.reading.title') && !at.field(PASSWORD.slice(1)));
  });

  await test('saving the password is the owner\'s choice, and says what it means', async () => {
    const at = await open(locked(), { post: (_act, _body, journal) => { journal.b7 = listing(); return { right: true }; } });
    type(at, 'abc');
    await at.tick('save');
    assert.ok(at.says('lock.save.what') && typed(at) === 'abc');
    await at.tick('show');
    assert.ok(!/class="is-hidden"/.test(at.shows()) && typed(at) === 'abc');
    await at.submit();
    assert.deepStrictEqual(at.sent[0][1], { password: 'abc', save: true });
    assert.ok(at.says('lock.right.saved'));
  });

  await test('a password that isn\'t right stays in the field and nowhere else', async () => {
    const at = await open(locked(), { post: () => ({ right: false }) });
    await at.submit();
    assert.ok(at.says('key.empty') && !at.sent.length);
    type(at, 'hunter2');
    at.doc.activeElement = null; // on the button, which a page that is drawn again doesn't keep
    await at.submit();
    assert.ok(at.says('lock.wrong') && typed(at) === 'hunter2' && !at.shows().includes('hunter2'));
    assert.strictEqual(at.doc.activeElement, at.field(PASSWORD.slice(1)));
    // The journal says something new about the bundle while somebody types.
    const field = type(at, 'hunter3');
    at.journal.b7 = { ...locked(), name: 'taxes.zip' };
    await at.pass(60_000);
    assert.ok(at.text().includes('taxes.zip') && at.field(PASSWORD.slice(1)) !== field);
    assert.deepStrictEqual([typed(at), at.doc.activeElement === at.field(PASSWORD.slice(1)), at.doc.activeElement.selectionStart], ['hunter3', true, 2]);
    await at.submit();
    assert.strictEqual(at.sent.length, 2);
  });

  await test('what stands in the way of a password has its own words, and the journal decides what nobody knows', async () => {
    for (const [code, id] of [['source_gone', 'lock.gone'], ['source_changed', 'lock.changed'], ['quiet', 'lock.quiet'], ['brand_new', 'bundle.refused.now']]) {
      const at = await open(locked(), { post: () => refuse(code) });
      type(at, 'abc');
      await at.submit();
      assert.ok(at.says(id) && typed(at) === 'abc', code);
    }
    const lost = await open(locked(), { post: () => new Error('the link went away') });
    type(lost, 'abc');
    await lost.submit();
    assert.ok(lost.says('key.answer') && typed(lost) === 'abc');
    // Somebody gave it in another window.
    const other = await open(locked(), { post: (_act, _body, journal) => { journal.b7 = listing(); return refuse('not_waiting'); } });
    type(other, 'abc');
    await other.submit();
    assert.ok(other.says('bundle.reading.title') && !/role="alert">[^<]/.test(other.shows()) && !other.says('lock.right'));
    other.journal.b7 = locked();
    await other.pass(30_000);
    assert.ok(other.field(PASSWORD.slice(1)) && !/role="alert">[^<]/.test(other.shows()));
  });

  await test('a zip that waits for its password again asks for it again', async () => {
    const at = await open(locked(), { post: () => ({ right: true }) });
    type(at, 'abc');
    await at.submit();
    // The journal needs a moment to go on.
    assert.ok(at.says('lock.right') && !at.field(PASSWORD.slice(1)));
    at.journal.b7 = listing();
    await at.pass(30_000);
    assert.ok(at.says('lock.right'));
    at.journal.b7 = locked();
    await at.pass(30_000);
    assert.ok(at.field(PASSWORD.slice(1)) && typed(at) === '' && !at.says('lock.right'));
    const stuck = await open(locked(), { post: () => ({ right: true }) });
    type(stuck, 'abc');
    await stuck.submit();
    await stuck.pass(300_000);
    assert.ok(stuck.field(PASSWORD.slice(1)) && !stuck.says('lock.right'));
  });

  await test('covering the page empties the field and hides a password that is shown', async () => {
    const at = await open(locked());
    type(at, 'abc');
    await at.cover('sol-dashboard-pin-needed');
    assert.strictEqual(typed(at), '');
    type(at, 'abc');
    await at.cover('pagehide');
    assert.strictEqual(typed(at), '');
    type(at, 'abc');
    at.own.go();
    assert.strictEqual(typed(at), '');
    const saved = await open({ ...IN, password: { saved: true, backup: false } }, { post: () => ({ password: 's3 cret' }) });
    await saved.press('lock_show');
    await saved.cover('pagehide');
    assert.ok(!saved.shows().includes('data-lock-shown') && saved.acts().includes('lock_show'));
  });

  await test('a password that arrives after the page was covered, left or told to hide it is not shown', async () => {
    const SAVED = { ...IN, password: { saved: true, backup: false } };
    const answers = [];
    const late = () => open(SAVED, { post: () => new Promise((done, lost) => { answers.push([() => done({ password: 's3 cret' }), () => lost(refuse('unreadable'))]); }) });
    const hidden = (at) => !at.shows().includes('data-lock-shown') && !at.says('lock.show.damaged');
    for (const type of ['pagehide', 'sol-dashboard-pin-needed']) {
      for (const how of [0, 1]) {
        const at = await late();
        await at.press('lock_show');
        await at.cover(type);
        answers.pop()[how]();
        await at.settle();
        assert.ok(hidden(at) && at.acts().includes('lock_show'), `${type} ${how}`);
        // The next press is a new one.
        await at.press('lock_show');
        answers.pop()[0]();
        await at.settle();
        assert.strictEqual(at.box.querySelector('[data-lock-shown]').textContent, 's3 cret');
      }
    }
    const covered = await late();
    await covered.press('lock_show');
    covered.window.solDashboardLock = { covered: true };
    answers.pop()[0]();
    await covered.settle();
    assert.ok(hidden(covered) && !covered.shows().includes('aria-busy'));
    covered.window.solDashboardLock = { covered: false };
    await covered.press('lock_show');
    answers.pop()[0]();
    await covered.settle();
    assert.strictEqual(covered.box.querySelector('[data-lock-shown]').textContent, 's3 cret');
    const left = await late();
    await left.press('lock_show');
    const { draws } = left.box;
    left.own.go();
    answers.pop()[0]();
    await left.settle();
    assert.ok(hidden(left) && left.box.draws === draws);
    // A second press while the first is out asks nothing more.
    const twice = await late();
    await twice.press('lock_show');
    await twice.press('lock_show');
    assert.ok(twice.sent.length === 1 && /id="archive-lock-see" aria-busy="true"/.test(twice.shows()));
    answers.pop()[0]();
    await twice.settle();
    await twice.press('lock_hide');
    assert.ok(hidden(twice) && twice.acts().includes('lock_show'));
    // It was removed from another window meanwhile.
    const removed = await late();
    await removed.press('lock_show');
    removed.journal.b7 = IN;
    await removed.pass(60_000);
    removed.journal.b7 = SAVED;
    await removed.pass(60_000);
    answers.pop()[0]();
    await removed.settle();
    assert.ok(hidden(removed) && removed.acts().includes('lock_show'));
  });

  await test('after another question, the password is hidden again and can be shown again', async () => {
    const answers = [];
    const at = await open({ ...IN, password: { saved: true, backup: false } }, { post: () => new Promise((done) => { answers.push(() => done({ password: 's3 cret' })); }) });
    const show = async () => { await at.press('lock_show'); answers.pop()(); await at.settle(); };
    await show();
    await at.press('lock_remove');
    await at.press('no');
    assert.ok(!at.shows().includes('data-lock-shown') && at.acts().includes('lock_show'));
    // The answer comes while the question is on the page.
    await at.press('lock_show');
    await at.press('lock_remove');
    answers.pop()();
    await at.settle();
    await at.press('no');
    assert.ok(!at.shows().includes('data-lock-shown') && at.acts().includes('lock_show'));
    await show();
    assert.strictEqual(at.box.querySelector('[data-lock-shown]').textContent, 's3 cret');
  });

  await test('whoever is on a box or a button for the password stays there', async () => {
    const at = await open(locked());
    const on = (id) => at.doc.activeElement === at.field(id);
    const { titled } = at.box; // once, when the page came
    for (const name of ['show', 'save']) {
      at.field(`archive-lock-${name}`).focus();
      await at.tick(name);
      assert.ok(on(`archive-lock-${name}`) && at.box.titled === titled, name);
    }
    const saved = await open({ ...IN, password: { saved: true, backup: false } }, { post: () => ({ password: 's3 cret' }) });
    for (const act of ['lock_show', 'lock_hide', 'lock_show']) {
      saved.field('archive-lock-see').focus();
      await saved.press(act);
      assert.ok(saved.doc.activeElement === saved.field('archive-lock-see') && saved.box.titled === titled, act);
    }
  });

  await test('what can be imported is read again once the password is gone', async () => {
    const at = await open({ ...IN, password: { saved: true, backup: false } });
    const reads = () => at.asked.filter((url) => url === 'bundles/b7/parts').length;
    const before = reads();
    await at.pass(60_000);
    assert.strictEqual(reads(), before);
    at.journal.b7 = IN;
    await at.pass(60_000);
    assert.strictEqual(reads(), before + 1);
  });

  await test('a saved password is only asked for when the owner presses, and is never in the markup', async () => {
    const at = await open({ ...IN, password: { saved: true, backup: false } }, { post: () => ({ password: 's3 <b>cret' }) });
    assert.ok(at.says('lock.saved.title') && at.says('lock.saved') && !at.sent.length);
    await at.press('lock_show');
    assert.deepStrictEqual(at.sent, [['bundles/b7/password/show', {}]]);
    const pane = () => at.box.querySelector('[data-lock-shown]');
    assert.ok(pane().textContent === 's3 <b>cret' && !/s3/.test(at.shows()));
    at.journal.b7 = { ...IN, name: 'taxes', password: { saved: true, backup: false } };
    await at.pass(60_000);
    assert.ok(at.text().includes('taxes') && pane().textContent === 's3 <b>cret');
    await at.press('lock_hide');
    assert.ok(!at.shows().includes('data-lock-shown') && at.acts().includes('lock_show'));
    for (const [code, id] of [['unreadable', 'lock.show.damaged'], ['no_password', 'lock.show.failed']]) {
      const bad = await open({ ...IN, password: { saved: true, backup: false } }, { post: () => refuse(code) });
      await bad.press('lock_show');
      assert.ok(bad.says(id) && !bad.shows().includes('data-lock-shown') && !bad.shows().includes('aria-busy'), code);
      // Said anew, so that a screen reader says it again too.
      const { draws } = bad.box;
      await bad.press('lock_show');
      assert.ok(bad.says(id) && bad.box.draws === draws + 2, code);
    }
    assert.ok(!(await open(IN)).says('lock.saved.title'));
  });

  await test('removing a saved password asks first, and says where it still is', async () => {
    const place = (at, name) => at.says('lock.place', [['place', name]]);
    const away = { saved: false, backup: true, still_on: [{ place: 'p1', name: 'blue drive', there: false, lost: false }, { place: 'p2', name: 'red drive', there: false, lost: true }] };
    const at = await open({ ...IN, password: { saved: true, backup: true } }, { post: (_act, _body, journal) => { journal.b7 = { ...IN, password: away }; return {}; } });
    await at.press('lock_remove');
    assert.ok(at.says('lock.remove.title') && at.says('lock.remove.what') && at.says('lock.remove.now') && place(at, 'blue drive') && at.says('lock.backup') && !at.sent.length);
    await at.press('no');
    assert.ok(at.says('lock.saved.title') && !at.sent.length);
    // A drive that doesn't have the zip yet doesn't have its password either.
    const two = await open({ ...IN, places: [...IN.places, { place: 'p2', name: 'green drive', there: true, state: 'waiting' }], password: { saved: true, backup: false } });
    await two.press('lock_remove');
    assert.ok(place(two, 'blue drive') && !two.text().includes('green drive'));
    await at.press('lock_remove');
    await at.press('lock_remove_yes');
    assert.deepStrictEqual(at.sent, [['bundles/b7/password/remove', {}]]);
    assert.ok(at.says('lock.removed') && at.says('lock.gone.journal') && place(at, 'blue drive') && at.says('lock.place.lost', [['place', 'red drive']]) && at.says('lock.backup') && !at.says('lock.gone.all'));
    // The drive was there, and so was everything else.
    at.journal.b7 = { ...IN };
    await at.pass(60_000);
    assert.ok(at.says('lock.gone.all') && !place(at, 'blue drive') && at.says('lock.backup'));
    // Without Backup nothing is said about one.
    const none = await open({ ...IN, password: { saved: true, backup: false } });
    await none.press('lock_remove');
    assert.ok(!none.says('lock.backup'));
    assert.ok((await open({ ...IN, password: { saved: true, removing: true } })).says('lock.removing'));
    const refused = await open({ ...IN, password: { saved: true, backup: false } }, { post: () => refuse('not_now') });
    await refused.press('lock_remove');
    await refused.press('lock_remove_yes');
    assert.ok(refused.says('bundle.refused.now') && refused.says('lock.saved.title') && !refused.says('lock.removed'));
  });

  await test('locked zips picked with others come in by themselves when the owner says so', async () => {
    const one = await open(reading({ why: 'locked_with_others', names: ['a.zip'], can: ['apart'] }), { post: () => ({ id: 'b9' }) });
    const names = (at, all) => [counts(at, all.length)[0], ['names', all.join(' and ')]];
    assert.ok(one.says('bundle.wait.among.title', names(one, ['a.zip']).slice(0, 1)) && one.says('bundle.wait.among', names(one, ['a.zip'])));
    await one.press('apart');
    assert.deepStrictEqual([one.sent, one.opened], [[['bundles/b7/apart', {}]], [['b9', true]]]);
    const two = await open(reading({ why: 'locked_with_others', names: ['a.zip', 'b.zip'], can: ['apart'] }));
    assert.ok(two.says('bundle.wait.among', names(two, ['a.zip', 'b.zip'])) && !two.says('bundle.wait.among.title', names(two, ['a.zip']).slice(0, 1)));
    // "and" is the page's own: what the browser speaks only counts for dates.
    for (const words of [{ formatLocale: undefined, locale: 'de' }, { formatLocale: 'de', locale: 'my' }]) {
      const other = await open(reading({ why: 'locked_with_others', names: ['a.zip', 'b.zip'], can: ['apart'] }));
      other.window.JournalI18n = { ...other.window.JournalI18n, ...words };
      other.journal.b7 = reading({ why: 'locked_with_others', names: ['a.zip', 'c.zip'], can: ['apart'] });
      await other.pass(60_000);
      assert.ok(other.text().includes('a.zip und c.zip'), other.text());
    }
    // All of it was there by itself already, and another window asked first.
    const ended = await open(reading({ why: 'locked_with_others', names: ['a.zip'], can: ['apart'] }), { post: (_act, _body, journal) => { journal.b7 = refuse('no_such_bundle', 404); return refuse('not_now'); } });
    await ended.press('apart');
    assert.ok(ended.says('bundle.gone.title') && !ended.acts().includes('apart') && !ended.opened.length);
    // Another file of the pick is gone: the zips came in, and the rest asks again.
    const part = reading({ why: 'locked_with_others', names: ['a.zip'], can: ['apart'] });
    const rest = await open(part, { post: (_act, _body, journal) => { journal.b7 = { ...part, last: { ask: 'apart', code: 'source_gone', at: '2027-01-02T08:00:00Z' } }; return { id: 'b7' }; } });
    await rest.press('apart');
    assert.ok(rest.says('bundle.last.source') && rest.acts().includes('apart') && !rest.opened.length, rest.text());
    const unread = await open(reading({ why: 'unread_zips', names: ['a.zip'], can: ['try_again'] }));
    assert.ok(unread.says('bundle.wait.zips', names(unread, ['a.zip'])) && !unread.says('bundle.hold.drive'));
  });

  await test('a missing part is picked on a page of its own', async () => {
    const at = await open(reading({ why: 'missing_part', names: ['takeout-003.zip'], can: ['add_part', 'go_on_without'] }));
    await at.press('add_part');
    assert.deepStrictEqual(at.opened, [['part', 'b7']]);
  });

  await test('finishing without sends the list that was seen, and a new list is asked about again', async () => {
    const waits = (left) => saving({ why: 'unread_files', left, can: ['try_again', 'finish_without'] });
    const at = await open(waits(LEFT), { post: (_act, _body, journal) => { journal.b7 = waits({ id: 'aaaa', count: 40, changed: 0 }); return refuse('left_changed'); } });
    await at.press('finish_without');
    assert.deepStrictEqual(at.sent, []);
    // Two of them kept changing and go in as they are, so 35 stay out.
    assert.ok(at.says('bundle.finish.title', counts(at, 35)) && !/37/.test(at.text()) && at.says('bundle.finish.yes') && at.says('bundle.finish.keep'));
    await at.press('finish_yes');
    assert.deepStrictEqual(at.sent, [['bundles/b7/finish_without', { left: '9f2c' }]]);
    assert.ok(/40/.test(at.text()) && /role="alert"/.test(at.shows()));
    await at.pass(30_000);
    assert.strictEqual(at.sent.length, 1);
    at.journal.post = () => ({});
    await at.press('finish_yes');
    assert.deepStrictEqual(at.sent[1], ['bundles/b7/finish_without', { left: 'aaaa' }]);
    const no = await open(waits(LEFT));
    await no.press('finish_without');
    await no.press('no');
    assert.ok(no.acts().includes('finish_without') && !no.sent.length);
    const all = await open(waits({ id: 'x', count: 2, changed: 2 }));
    assert.ok(all.says('bundle.finish.now') && !all.says('bundle.finish'));
    await all.press('finish_without');
    assert.ok(all.says('bundle.finish.now.title') && all.says('bundle.finish.now.yes') && all.says('bundle.keep.other') && !all.says('bundle.finish.keep'));
    for (const [why, away] of [['unread_files', false], ['plug_in_source', true]]) {
      const gone = await open(saving({ why, left: { id: 'x', count: 3 }, can: ['finish_without'] }));
      await gone.press('finish_without');
      assert.strictEqual(gone.says('bundle.finish.what.away', counts(gone, 3)), away, why);
    }
  });

  await test('folders that never opened are counted as folders', async () => {
    const at = await open(saving({ why: 'closed_folders', left: { id: 'x', count: 3 }, can: ['finish_without', 'start_over'] }));
    const files = await open(saving({ why: 'unread_files', left: { id: 'x', count: 3 }, can: ['finish_without'] }));
    for (const one of [at, files]) await one.press('finish_without');
    assert.ok(at.says('bundle.finish.folders.title', counts(at, 3)) && !at.says('bundle.finish.title', counts(at, 3)));
    // It's asked before anything is copied, so the original is still needed.
    assert.ok(at.says('bundle.finish.folders.next') && at.says('bundle.hold.drive') && at.says('bundle.finish.folders.yes') && at.says('bundle.finish.folders.keep') && !at.says('bundle.finish.keep') && !files.says('bundle.finish.folders.next'));
    assert.ok(files.says('bundle.finish.title', counts(files, 3)));
  });

  await test('the list names what is missing, a page at a time, and where it is', async () => {
    const row = (n) => ({ name: `photos/<b>${n}.jpg`, file: `/Volumes/THINKPAD/photos/${n}.jpg`, what: 'file', why: n % 2 ? 'changed' : 'could_not_read' });
    const left = (url) => { const after = Number(new URLSearchParams(url.split('?')[1]).get('after')); return { left: Array.from({ length: 100 }, (_, n) => row(after + n)), next: after < 100 ? 100 : null }; };
    const bundle = saving({ why: 'unread_files', left: LEFT, can: ['try_again'] });
    const at = await open(bundle, { left });
    await at.press('which');
    await at.press('left');
    assert.strictEqual(at.shows().split('<li>').length - 1, 200);
    assert.ok(/\/Volumes\/THINKPAD/.test(at.text()) && !/<b>1\.jpg/.test(at.shows()) && !at.acts().includes('left'));
    // The list on the page is let go once it's about something else.
    at.journal.b7 = saving({ why: 'unread_files', left: { id: 'new', count: 2 }, can: ['try_again'] });
    await at.pass(12_000);
    assert.ok(!/jpg/.test(at.text()));
  });

  await test('after a press the buttons wait for something to change, and nothing goes twice', async () => {
    const waits = saving({ why: 'unread_files', left: LEFT, can: ['try_again', 'finish_without'] });
    const at = await open(waits);
    await at.press('try_again');
    assert.deepStrictEqual(at.acts().filter((act) => act !== 'which' && act !== 'name'), []);
    await at.pass(6_000);
    assert.deepStrictEqual(at.sent, [['bundles/b7/try_again', {}]]);
    at.journal.b7 = { ...waits, last: { ask: 'try_again', code: 'place_gone', at: '2027-01-02T08:00:00Z' } };
    await at.pass(4_000);
    assert.ok(at.acts().includes('try_again') && at.acts().includes('seen'));
    // One that leaves everything as it is gives the buttons back in the end.
    const same = await open(waits);
    await same.press('try_again');
    await same.pass(70_000);
    assert.ok(same.acts().includes('try_again'));
    const lost = await open(waits, { post: () => new Error('lost') });
    await lost.press('try_again');
    assert.ok(/role="alert"/.test(lost.shows()) && lost.acts().includes('try_again') && lost.sent.length === 1);
  });

  await test('a count that goes on doesn\'t say that the press was heard', async () => {
    let files = 10;
    const moving = (more = {}) => ({ ...saving(), saving: { place: 'p1', done: { files: files += 1 }, of: { files: 48248 } }, ...more });
    const at = await open(() => moving());
    await at.press('stop');
    await at.press('stop_yes');
    await at.pass(20_000);
    assert.ok(at.says('bundle.asked') && !at.acts().includes('stop'));
    assert.strictEqual(at.sent.length, 1);
    at.journal.b7 = () => moving({ last: { ask: 'stop', code: 'already_saved', at: '2027-01-02T08:00:00Z' } });
    await at.pass(4_000);
    assert.ok(!at.says('bundle.asked'));
    // Asked from somewhere else, or before this page was loaded.
    const before = await open(() => moving({ stopping: true }));
    await before.pass(90_000);
    assert.ok(before.says('bundle.asked') && !before.acts().includes('stop'));
  });

  await test('a press without an answer is told until the bundle moves on', async () => {
    const waits = saving({ why: 'unread_files', left: LEFT, can: ['try_again'] });
    const at = await open(waits, { post: () => SILENCE });
    await at.press('try_again');
    await at.pass(40_000);
    assert.ok(at.says('bundle.unsent') && at.acts().includes('try_again'));
    at.journal.b7 = IN;
    await at.pass(12_000);
    assert.ok(!at.says('bundle.unsent') && /blue drive/.test(at.text()));
    const name = await open(IN, { post: () => SILENCE });
    await name.press('name');
    name.field('archive-bundle-name').value = 'studio';
    await name.submit();
    await name.pass(40_000);
    assert.ok(name.says('bundle.name.failed') && !/disabled/.test(name.shows()));
  });

  await test('a slow list is waited for, and asked for again only when the journal says it isn\'t ready', async () => {
    const bundle = saving({ why: 'unread_files', left: LEFT, can: ['try_again'] });
    let answer;
    const at = await open(bundle, { left: () => new Promise((done) => { answer = done; }) });
    await at.press('which');
    await at.pass(20_000);
    assert.strictEqual(at.asked.filter((url) => url.includes('/left')).length, 1);
    answer({ left: [{ name: 'a.jpg', why: 'changed' }] });
    await at.settle();
    assert.ok(/a\.jpg/.test(at.text()));
    const late = await open(bundle, { left: () => refuse('getting_ready') });
    await late.press('which');
    await late.pass(4_000);
    late.journal.left = { left: [{ name: 'b.jpg', why: 'changed' }] };
    await late.pass(4_000);
    assert.ok(/b\.jpg/.test(late.text()));
  });

  await test('the question never asks again about the list that was just refused', async () => {
    const waits = (left) => saving({ why: 'unread_files', left, can: ['try_again', 'finish_without'] });
    // A read from before the refusal is still out, with the old list in it.
    let old;
    let slow = false;
    const at = await open(() => (slow ? new Promise((done) => { old = done; }) : waits(LEFT)), { post: () => { slow = false; at.journal.b7 = waits({ id: 'aaaa', count: 40 }); return refuse('left_changed'); } });
    await at.press('finish_without');
    slow = true;
    await at.pass(10_000);
    await at.press('finish_yes');
    assert.ok(!/35/.test(at.text()) || !at.acts().includes('finish_yes'));
    old(waits(LEFT));
    await at.settle();
    assert.ok(/40/.test(at.text()) && at.acts().includes('finish_yes'));
    const same = await open(waits(LEFT), { post: () => refuse('left_changed') });
    await same.press('finish_without');
    await same.press('finish_yes');
    assert.ok(!same.acts().includes('finish_yes') && same.says('bundle.refused.now'));
  });

  await test('a question goes when there is nothing left to ask', async () => {
    const waits = saving({ why: 'unread_files', left: LEFT, can: ['try_again', 'finish_without'] });
    for (const next of [{ ...IN, not_saved: 37 }, saving(), saving({ why: 'plug_in_place', left: LEFT, can: ['try_again'] })]) {
      const at = await open(waits);
      await at.press('finish_without');
      at.journal.b7 = next;
      await at.pass(12_000);
      assert.ok(!at.acts().includes('finish_yes'), next.state);
    }
    const at = await open(saving());
    await at.press('stop');
    at.journal.b7 = { ...saving(), quiet: true };
    await at.pass(4_000);
    assert.ok(at.says('bundle.quiet') && !at.acts().includes('stop_yes') && at.acts().includes('no'));
    // Asked from another window, or by a press whose answer was lost.
    const other = await open(saving());
    await other.press('stop');
    other.journal.b7 = { ...saving(), stopping: true };
    await other.pass(4_000);
    assert.ok(other.says('bundle.asked') && !other.acts().includes('stop_yes'));
    const lost = await open(saving(), { post: (_act, _body, journal) => { journal.b7 = { ...saving(), stopping: true }; return new Error('lost'); } });
    await lost.press('stop');
    await lost.press('stop_yes');
    assert.ok(lost.says('bundle.asked') && !lost.says('bundle.unsent') && !lost.says('bundle.refused.now'));
  });

  await test('a press that was refused is never said to have got lost', async () => {
    const waits = saving({ why: 'unread_files', left: LEFT, can: ['try_again'] });
    for (const [answer, id] of [[refuse('not_now'), 'bundle.refused.now'], [refuse('internal', 500), 'bundle.unsent'], [new Error('lost'), 'bundle.unsent']]) {
      const at = await open(waits, { post: () => answer });
      await at.press('try_again');
      assert.deepStrictEqual(['bundle.refused.now', 'bundle.unsent'].filter((each) => at.says(each)), [id]);
    }
  });

  await test('an answer without a state is not waited on for good', async () => {
    const at = await open({ id: 'b7' });
    assert.ok(/class="error"/.test(at.shows()));
    const named = await open({ id: 'b7', name: '', state: 'damaged' });
    assert.ok(named.says('bundle.damaged') && named.says('bundle.nameless') && !named.acts().includes('stop'));
  });

  await test('how the last press ended shows in every state, and only a press says it was read', async () => {
    const last = { ask: 'start_over', code: 'source_gone', at: '2027-01-02T08:00:00Z' };
    for (const bundle of [{ ...B7, state: 'queued' }, reading(), saving(), saving({ why: 'unread_files', left: LEFT, can: ['try_again'] }), IN, { ...B7, state: 'damaged' }, { ...B7, state: 'refused' }]) {
      const at = await open({ ...bundle, last });
      assert.ok(at.acts().includes('seen'), bundle.state);
      await at.pass(40_000);
      assert.deepStrictEqual(at.sent, []);
      await at.press('seen');
      assert.deepStrictEqual(at.sent, [['bundles/b7/seen', {}]]);
      assert.deepStrictEqual(at.opened, bundle.state === 'refused' ? [['front']] : []);
    }
  });

  await test('a new id takes the old one\'s place, and a bundle that isn\'t there says so', async () => {
    const at = await open(reading({ why: 'source_changed', can: ['try_again', 'start_over'] }), { post: () => ({ id: 'b12' }) });
    await at.press('start_over');
    assert.deepStrictEqual(at.opened, [['b12', true]]);
    const moved = await open(refuse('no_such_bundle', 404, { instead: 'b3' }));
    assert.deepStrictEqual(moved.opened, [['b3', true]]);
    const none = await open(refuse('no_such_bundle', 404));
    assert.deepStrictEqual([none.opened, none.acts()], [[], []]);
    assert.ok(!/class="(loading|error)"/.test(none.shows()));
    const reads = none.asked.length;
    await none.pass(60_000);
    assert.strictEqual(none.asked.length, reads);
    const failed = await open(new Error('offline'));
    assert.ok(/class="error"/.test(failed.shows()));
    failed.journal.b7 = IN;
    await failed.pass(4_000);
    assert.ok(/blue drive/.test(failed.text()));
  });

  await test('in the archive it says what it is missing, and nothing when that is nothing', async () => {
    const whole = await open(IN);
    assert.ok(!whole.acts().includes('which'));
    const plain = whole.shows().split('archive-card').length;
    for (const more of [{ not_saved: 37 }, { without_parts: ['takeout-003.zip'] }, { closed_folders: 3 }, { left_out_journal: true }, { problems: { locked: 2 } }, { problems: { brand_new: 4 } }]) {
      const at = await open({ ...IN, ...more });
      assert.ok(at.shows().split('archive-card').length > plain, JSON.stringify(more));
      assert.ok(!/brand_new/.test(at.text()));
      assert.strictEqual(at.acts().includes('which'), 'not_saved' in more);
    }
    for (const quiet of [{ problems: 3 }, { problems: { already_opened: 9, could_not_read: 2 } }]) {
      assert.strictEqual((await open({ ...IN, ...quiet })).shows().split('archive-card').length, plain);
    }
  });

  await test('the original is kept for its own reason, and never let go with one drive', async () => {
    const said = new Set();
    const reasons = ['not_saved', 'files_missing', 'key_untested', 'key_again', 'not_checked', 'only_place', 'zzz'];
    for (const why of reasons) {
      const at = await open({ ...IN, original: { is: 'keep', why } });
      assert.ok(!/zzz/.test(at.text()));
      said.add(at.shows().match(/archive-card--note">([^<]*)/)[1]);
    }
    assert.strictEqual(said.size, reasons.length);
    assert.ok(!/archive-card--note/.test((await open({ ...IN, original: { is: 'let_go' } })).shows()));
  });

  await test('a drive stays plugged in, and files stay where they are', async () => {
    for (const [from, kind] of [['drive', '.drive'], ['files', ''], ['folder', ''], [undefined, '']]) {
      const other = kind ? '' : '.drive';
      for (const bundle of [saving(), reading(), { ...B7, state: 'queued' }]) {
        const at = await open({ ...bundle, from });
        assert.ok(at.says(`bundle.stay${kind}`) && !at.says(`bundle.stay${other}`), `${from} ${bundle.state}`);
      }
      for (const why of ['unread_files', 'plug_in_place', 'place_failing', 'make_room', 'closed_folders', 'password', 'missing_part', 'failed', 'something_new']) {
        const at = await open({ ...saving({ why, can: [], free_up: GB, left: { count: 1 } }), from });
        assert.ok(at.says(`bundle.hold${kind}`) && !at.says(`bundle.hold${other}`), `${from} ${why}`);
      }
      for (const why of ['plug_in_source', 'source_changed', 'nothing_saved']) assert.ok(!(await open({ ...saving({ why, can: [] }), from })).says(`bundle.hold${kind}`), why);
    }
    const files = await bring({ '/home/sam/Downloads': DOWNLOADS, look: { ...LOOK, room: { place: 'p1', there: false } } });
    await files.press('browse');
    await files.press('0', 'data-bring-open');
    await files.pick(1);
    await files.press('look');
    assert.ok(files.says('bring.stay') && !files.says('bring.stay.drive') && files.says('bring.away') && !files.says('bring.away.drive') && !/both/.test(files.text()));
  });

  await test('what is saved on a drive that isn\'t there is not said to be cleared', async () => {
    const away = { ...NOW, bar: { of: GB, parts: [{ place: 'p1', name: 'blue drive', there: false }] } };
    for (const [bundle, now, says] of [[saving(), NOW, false], [saving(), away, true], [saving({ why: 'plug_in_place', can: [] }), NOW, true], [reading(), away, false], [reading({ why: 'plug_in_place', can: [] }), away, false]]) {
      const at = await open(bundle, {}, now);
      await at.press('stop');
      assert.strictEqual(at.says('bundle.stop.away', [['place', 'blue drive']]), says);
    }
  });

  await test('a moment is a day on the page', async () => {
    const at = await open({ ...IN, places: [{ ...IN.places[0], since: '2026-11-04T03:12:00Z' }] });
    // Where the journal is, it was still the evening before.
    at.window.JournalClock.seed({ tz: 'America/Denver' });
    at.own.draw();
    assert.ok(/nov 3\b/.test(at.text()) && !/10:12|T10|t10/.test(at.text()), at.text());
  });

  await test('a change that isn\'t allowed keeps the owner on the page', async () => {
    const no = () => Object.assign(refuse('not_allowed'), { status: 403 });
    const drive = await bring({ look: no });
    await drive.press('d2', 'data-bring-drive');
    const one = await open(saving({ why: 'plug_in_place', can: ['try_again'] }), { post: no });
    await one.press('try_again');
    for (const page of [drive, one]) assert.ok(!page.opened.some(([to]) => to === '/'));
  });

  await test('stopping asks first, and can\'t be asked while the drive is silent', async () => {
    const at = await open(saving());
    await at.press('stop');
    assert.deepStrictEqual([at.sent, at.acts()], [[], ['stop_yes', 'no']]);
    await at.pass(10_000);
    assert.deepStrictEqual(at.acts(), ['stop_yes', 'no']);
    await at.press('stop_yes');
    assert.deepStrictEqual(at.sent, [['bundles/b7/stop', {}]]);
    assert.ok(!(await open({ ...saving(), quiet: true })).acts().includes('stop'));
    // It got there in the meantime, so there's nothing left to stop.
    const late = await open(saving());
    await late.press('stop');
    late.journal.b7 = IN;
    await late.pass(4_000);
    assert.ok(!late.acts().includes('stop_yes') && /blue drive/.test(late.text()));
  });

  await test('a name that is being changed stays, and is only text', async () => {
    const at = await open({ ...saving(), name: '<i>old</i>' });
    assert.ok(!/<i>old/.test(at.shows()));
    await at.press('name');
    at.field('archive-bundle-name').value = 'studio & co';
    at.journal.b7 = { ...saving(), name: '<i>old</i>', files: 48249 };
    await at.pass(6_000);
    assert.strictEqual(at.field('archive-bundle-name').value, 'studio & co');
    await at.submit();
    assert.deepStrictEqual(at.sent, [['bundles/b7/name', { name: 'studio & co' }]]);
    const failed = await open(IN, { post: () => new Error('no') });
    await failed.press('name');
    failed.field('archive-bundle-name').value = 'studio';
    await failed.submit();
    assert.ok(/role="alert"/.test(failed.shows()) && failed.field('archive-bundle-name').value === 'studio');
  });

  await test('it reads often only while something moves', async () => {
    const reads = async (bundle) => { const at = await open(bundle); const all = () => at.asked.filter((url) => url !== 'out').length; const before = all(); await at.pass(60_000); return all() - before; };
    assert.strictEqual(await reads(saving()), 30);
    assert.strictEqual(await reads(saving({ why: 'plug_in_place', can: ['try_again'] })), 6);
    assert.strictEqual(await reads(IN), 2);
    assert.strictEqual(await reads({ ...B7, state: 'damaged' }), 2);
  });

  await test('an answer that says the same draws nothing again', async () => {
    const at = await open(saving());
    const before = at.box.draws;
    await at.pass(20_000);
    assert.strictEqual(at.box.draws, before);
  });

  console.log(`DOM CASES: ${cases} passed`);
})().catch((error) => {
  console.error(error);
  process.exit(1);
});
