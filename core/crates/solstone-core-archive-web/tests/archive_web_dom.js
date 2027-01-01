// SPDX-License-Identifier: AGPL-3.0-only
// Copyright (c) 2026 sol pbc

const assert = require('assert');
const fs = require('fs');
const path = require('path');
const vm = require('vm');
const { journalContext } = require('../../solstone-core-convey-shell/tests/journal_catalog_dom.js');

const SHELL = path.join(__dirname, '../../solstone-core-convey-shell/assets/static');
const OWN = path.join(__dirname, '../assets/static');
const TB = 1e12;
const GB = 1e9;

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

const part = (over = {}) => ({
  place: 'p1', name: 'blue drive', kind: 'external', there: true, checked: '2026-12-31',
  fresh: 812 * GB, amber: 0, red: 0, writing: 0, unreadable: 0, ...over,
});
const on = (over = {}) => ({
  archive: 'on', bundles: 3, stars: 2,
  reason: { code: 'only_copy', place: 'p1' }, next: { do: 'keep_originals' },
  bar: { of: 812 * GB, parts: [part()] },
  key: { state: 'tested' },
  ...over,
});
const waiting = (over = {}, first = {}) => ({
  count: 1, bytes: 112 * GB, needs_you: 0,
  first: { id: 'b7', name: 'thinkpad, old', why: 'on_its_way', place_has_it: false, ...first }, ...over,
});
const OFF = { archive: 'can_turn_on', key: { state: 'none' } };
const EMPTY = { archive: 'on', next: { do: 'test_key' }, bar: { of: 0, parts: [part({ fresh: 0 })] }, key: { state: 'untested' } };
// The journal's own examples of its answer.
const EXAMPLES = [
  on({ bar: { of: 812 * GB, parts: [part({ fresh: 700 * GB, writing: 41 * GB })] }, waiting: waiting() }),
  EMPTY,
  on({ stars: 0, reason: { code: 'key_untested' }, next: { do: 'test_key' }, key: { state: 'untested' } }),
  on({ stars: 1, reason: { code: 'not_checked', place: 'p1' }, next: { do: 'plug_in', place: 'p1' }, bar: { of: 812 * GB, parts: [part({ there: false, fresh: 0, red: 812 * GB })] } }),
  on({ next: { do: 'unread_files', bundle: 'b7' }, waiting: waiting({ needs_you: 1 }, { why: 'unread_files' }) }),
];

function page({ search = '', answers = [], journal = null } = {}) {
  const events = { doc: {}, root: {}, global: {}, setup: {} };
  const listen = (at, type, fn) => { const own = events[at]; const before = own[type]; own[type] = before ? (event) => { before(event); fn(event); } : fn; };
  const clock = { now: 1_800_000_000_000 };
  // The page's own boxes: each holds what was last drawn into it, and counts how
  // often. The others are where the first of them puts them.
  const box = (inner = () => null) => {
    let html = '';
    const own = {
      draws: 0, focused: 0, ownerDocument: null,
      get innerHTML() { return html; },
      set innerHTML(next) { html = next; own.draws += 1; own.drawn?.(next); },
      contains: () => false,
      querySelector: (selector) => inner(selector),
      focus() {},
      // A change inside what is drawn, which leaves the rest of it standing.
      within(from, to, next) {
        const start = html.indexOf(from) + from.length;
        html = html.slice(0, start) + next + html.slice(html.indexOf(to, start));
      },
    };
    return own;
  };
  const title = { focus() { boxes.setup.focused += 1; } };
  // The fields and lines inside a panel, made anew each time it is drawn, so what
  // was typed in them is gone with it, as in a browser.
  let inside = {};
  const made = (html) => {
    const field = () => ({ value: '', classes: new Set(['is-hidden']), focus() {}, matches: (selector) => selector === '[data-key-part]', classList: { toggle(name, on) { if (on) this.of.classes.add(name); else this.of.classes.delete(name); } } });
    inside = { title, fields: (html.match(/<textarea/g) || []).map(() => { const one = field(); one.classList.of = one; return one; }) };
    if (html.includes('archive-key-say')) inside.say = { textContent: '' };
    if (html.includes('data-key-shown')) inside.shown = { blocks: [], replaceChildren(...blocks) { this.blocks = blocks; } };
    const live = (from, to) => ({ set innerHTML(next) { boxes.setup.within(from, to, next); boxes.setup.changes.push(next); } });
    if (html.includes('data-setup-steps')) Object.assign(inside, { steps: live('data-setup-steps>', '</div>\n        <div role="status"'), note: live('data-setup-note>', '</div>') });
    if (html.includes('type="submit"')) inside.submit = { setAttribute() {}, removeAttribute() {} };
  };
  const find = (selector) => ({ '.page-title': inside.title, '#archive-key-say': inside.say, '[data-key-shown]': inside.shown, '[data-setup-steps]': inside.steps, '[data-setup-note]': inside.note, '[data-key-form] [type="submit"]': inside.submit }[selector] || null);
  const boxes = { top: box(), lines: box(), body: box(), setup: box(find) };
  boxes.setup.drawn = made;
  boxes.setup.changes = [];
  boxes.setup.ownerDocument = { activeElement: null, body: { append() {} }, createElement: () => ({ textContent: '', click() {}, remove() {} }) };
  boxes.setup.querySelectorAll = (selector) => (selector === '[data-key-part]' ? inside.fields || [] : selector === '[data-key-shown] code' ? inside.shown?.blocks || [] : []);
  const outer = box();
  boxes.outer = outer;
  const heading = { focused: 0, focus() { heading.focused += 1; } };
  const zoned = () => outer.innerHTML.includes('data-archive-zone');
  const root = {
    get innerHTML() {
      return zoned() ? boxes.top.innerHTML + boxes.lines.innerHTML + boxes.body.innerHTML.replace(/<div data-archive-panel="\w+"><\/div>/, () => boxes.setup.innerHTML) : outer.innerHTML;
    },
    set innerHTML(next) { outer.innerHTML = next; },
    contains: () => false,
    querySelector(selector) {
      const zone = selector.match(/^\[data-archive-zone="(\w+)"\]$/);
      if (zone) return zoned() ? boxes[zone[1]] : null;
      // A heading takes the keyboard only when its markup lets it.
      if (selector === '.page-title') return /<h1 class="page-title" tabindex="-1">/.test(root.innerHTML) ? heading : null;
      return selector === '[data-archive-panel]' ? boxes.setup : null;
    },
    focus() {},
    ownerDocument: { documentElement: { style: { setProperty() {}, removeProperty() {} } } },
  };
  const document = { addEventListener() {}, getElementById: (id) => (id === 'archive-root' ? root : null), activeElement: null };
  const location = { search, origin: 'http://journal.test', pathname: '/app/archive/' };
  const sandbox = {
    document, location, URL, URLSearchParams, scrollTo() {},
    Date: class extends Date {
      constructor(...args) { super(...(args.length ? args : [clock.now])); }
      static now() { return clock.now; }
    },
  };
  const context = journalContext(sandbox);
  let cards = 0;
  for (const file of ['journal_clock.js', 'date_format.js', 'convey_icons.js']) {
    vm.runInContext(fs.readFileSync(path.join(SHELL, file), 'utf8'), context, { filename: file });
  }
  context.window.AppServices = { escapeHtml: (value) => String(value).replaceAll('&', '&amp;').replaceAll('<', '&lt;').replaceAll('>', '&gt;').replaceAll('"', '&quot;') };
  context.window.SurfaceState = {
    loading: ({ text }) => `<div class="loading">${text}</div>`,
    // The shell's card has a key of its own each time, so no two are the same.
    error: ({ heading, retry }) => `<div class="error" data-report-key="${cards += 1}">${heading}${retry ? '<button class="surface-state-retry"></button>' : ''}</div>`,
    serverMessageFrom: () => '',
  };
  let view = null;
  context.window.SolViews = { register: (name, parts) => { view = { name, ...parts }; } };
  context.window.CSS = { escape: (value) => value };
  // What the shell's helper promises (writes.js): it sends once, and a lost
  // reply is settled by what the journal says after it.
  context.window.READ_BOUNDS = { read: { firstByteMs: 30_000, stallMs: 20_000 } };
  context.window.SolWrites = {
    async settle(_ctx, { first = async () => {}, send, check, shown, refused, intent, subject, kind }) {
      wrote.push(JSON.stringify([intent, subject, kind]));
      // An earlier change can end this one before it has read or sent anything.
      if (journal.held) return { state: 'unconfirmed' };
      try { await first(() => {}); } catch (error) { return { state: 'not_sent', error }; }
      try { return { state: 'saved', value: await send() }; } catch (error) {
        if (error.status && refused(error)) return { state: 'refused', error };
        const value = await check();
        return shown(value) ? { state: 'saved', value } : { state: 'unconfirmed', error };
      }
    },
  };
  for (const file of ['stars.js', 'look.js', 'key.js', 'setup.js', 'bring.js', 'lock.js', 'bundle.js', 'parts.js', 'drive.js', 'take.js', 'out.js', 'lost.js', 'off.js', 'kept.js', 'list.js', 'inside.js', 'archive.js']) {
    vm.runInContext(fs.readFileSync(path.join(OWN, file), 'utf8'), context, { filename: file });
  }
  // The front page has its own test. Here it's a heading and its buttons.
  context.window.SolArchiveList.mount = (into, _ctx, host) => {
    const draw = () => { into.innerHTML = `<h1 class="page-title" tabindex="-1"></h1>${host.buttons(host.now())}`; };
    draw();
    return { draw, tick() {}, popped() {}, finished: () => false, go() {} };
  };
  // What's being taken out has its own test, and isn't on this page.
  context.window.SolArchiveKept.mount = (into, _ctx, host) => {
    const { kept, earn } = context.window.SolArchivePage;
    const draw = () => { const html = kept(host.now()) + earn(); if (into.innerHTML !== html) into.innerHTML = html; };
    draw();
    return { draw, tick() {}, title: () => context.window.JournalI18n.render('journal.window.archive.kept.title'), finished: () => false, go() {} };
  };
  context.window.history = { state: null };
  const wrote = [];
  const asked = [];
  const said = [];
  const undo = [];
  const history = [];
  let tick = null;
  // As the shell's apiJson does: a 403 is a lost sign-in, and the reason is
  // gone with it, unless the page said that it takes the answer itself.
  const denied = (error, options) => {
    if (error.status !== 403 || (options && options.noAuthRedirect)) return error;
    left.push('/');
    return Object.assign(new Error('access ended'), { status: 403 });
  };
  const left = [];
  const ctx = {
    on(target, type, fn) { listen(target === root ? 'root' : target === boxes.setup ? 'setup' : target === document ? 'doc' : 'global', type, fn); },
    bodyClass(name, shown) { ctx.pinned = shown; },
    title(text) { ctx.titled = text; },
    ready(state) { said.push(state); },
    onDispose(fn) { undo.push(fn); },
    visibleInterval(fn, ms) { tick = fn; ctx.every = ms; },
    history: { replace(url) { history.push([url, 'in place']); location.search = new URL(url, 'http://journal.test').search; }, push(url, options) { history.push([url, options]); location.search = new URL(url, 'http://journal.test').search; } },
    async read(url, options) {
      const at = url.replace('/app/archive/api/', '');
      if (journal && at in journal) {
        const answer = journal[at];
        if (answer instanceof Error) throw denied(answer, options);
        return structuredClone(answer);
      }
      asked.push([url, options]);
      const answer = answers.length > 1 ? answers.shift() : answers[0];
      if (answer instanceof Error) throw answer;
      return answer;
    },
  };
  ctx.write = async (url, options) => {
    const answer = await journal.post(options.body ? JSON.parse(options.body) : null, url);
    // The shell waits for a change as long as it takes, unless it's given a limit.
    if (answer === 'silence') { if (!options.bounds) await new Promise(() => {}); throw new Error('no answer in time'); }
    if (answer instanceof Error) throw denied(answer, options);
    return answer;
  };
  const settle = async () => { for (let turn = 0; turn < 4; turn += 1) await new Promise((resolve) => setImmediate(resolve)); };
  return {
    boxes, wrote, title: heading, cards: () => cards,
    inside: () => inside,
    type(...values) { values.forEach((value, n) => { inside.fields[n].value = value; }); },
    async key(act) {
      const target = { closest: (selector) => (selector === '[data-key]' ? { getAttribute: () => act } : null) };
      events.setup.click({ target });
      await settle();
    },
    async submit() { events.setup.submit({ preventDefault() {} }); await settle(); },
    async fire(type) { events.global[type]?.({}); await settle(); },
    messages: () => inside.say?.textContent,
    async press(act) {
      const target = { closest: (selector) => (selector === '[data-setup]' ? { getAttribute: () => act } : null) };
      events.setup.click({ target });
      await settle();
    },
    async choose(drive) {
      events.setup.change({ target: { name: 'archive-drive', value: drive } });
      await settle();
    },
    left, journal, window: context.window, view, ctx, root, asked, said, history, answers, clock, location,
    stars: context.window.SolArchiveStars,
    icons: context.window.ConveyIcons,
    async open() { view.mount(ctx); await settle(); },
    async pass(ms) {
      for (let left = ms; left > 0; left -= ctx.every) {
        clock.now += ctx.every;
        tick();
        await settle();
      }
    },
    async click(matches) {
      const target = { closest: (selector) => (Object.keys(matches).some((one) => selector.includes(one)) ? { getAttribute: () => Object.values(matches)[0], hasAttribute: () => false } : null) };
      events.root.click({ target, preventDefault() {} });
      await settle();
    },
    async back(to) { location.search = to; events.global.popstate(); await settle(); },
    leave() { undo.forEach((fn) => fn()); },
  };
}

// What the strip says, as an owner reads it.
function words(now) {
  const { stars } = page();
  return [stars.say(stars.why(now)), stars.say(stars.next(now))];
}

(async () => {
  const UNKNOWN = page().stars;
  const unknownWhy = UNKNOWN.why({ stars: 1, reason: { code: 'zzz' } })[0];
  const unknownNext = UNKNOWN.next({ next: { do: 'zzz' } })[0];

  await test('every example the journal gives has its own reason and step', () => {
    for (const now of EXAMPLES) {
      const { stars } = page();
      assert.notStrictEqual(stars.why(now)[0], unknownWhy);
      assert.notStrictEqual(stars.next(now)[0], unknownNext);
      words(now);
    }
  });

  await test('a bundle that waits says what for under the stars, each in its own words', () => {
    const { stars } = page();
    const said = new Map();
    for (const why of ['password', 'unknown_lock', 'unread_zips', 'locked_with_others', 'missing_part', 'closed_folders', 'failed']) {
      const line = stars.way(on({ waiting: waiting({ count: 1, needs_you: 1 }, { why, name: 'taxes-2016.zip' }) }));
      assert.ok(line.words[0].startsWith('journal.window.archive.way.') && line.words[0] !== 'journal.window.archive.way.needs', why);
      assert.strictEqual(line.words[1].bundle, 'taxes-2016.zip');
      said.set(line.words[0], why);
    }
    assert.strictEqual(said.size, 7);
  });

  await test('every reason with each step it can have names what it is about', () => {
    const pairs = {
      key_untested: ['test_key'],
      key_overdue: ['test_key'],
      nowhere: ['wait', 'unread_files', 'plug_in_source', 'plug_in_place', 'make_room', 'missing_part', 'password', 'unknown_lock', 'unread_zips', 'locked_with_others', 'closed_folders', 'place_failing', 'source_changed', 'nothing_saved', 'failed'],
      place_locked: ['check_place', 'plug_in'],
      unreadable: ['see_files', 'remove_damaged'],
      not_checked: ['check_place', 'plug_in'],
      only_copy: ['keep_originals', 'test_key', 'unread_files', 'plug_in_source', 'make_room'],
    };
    for (const [code, steps] of Object.entries(pairs)) {
      for (const step of steps) {
        const now = on({
          stars: 0, reason: { code, place: 'p1', bundle: 'b7' },
          next: { do: step, place: 'p1', bundle: 'b7', on: 'p1', source: 'THINKPAD' }, waiting: waiting(),
        });
        const { stars } = page();
        assert.notStrictEqual(stars.why(now)[0], unknownWhy, code);
        assert.notStrictEqual(stars.next(now)[0], unknownNext, `${code} ${step}`);
        const line = words(now).join(' ');
        assert.ok(!/undefined|\{|\[object/.test(line), line);
        if (!code.startsWith('key')) assert.ok(/blue drive|thinkpad, old|THINKPAD|originals|recovery key|files/.test(line), line);
      }
    }
  });

  await test('a code it does not know is one plain sentence, never the code', () => {
    const now = on({ reason: { code: 'zzz_code' }, next: { do: 'yyy_step' }, waiting: waiting({ needs_you: 1 }, { why: 'xxx_why' }) });
    const { view, stars } = page();
    assert.ok(view);
    assert.ok(words(now).every((line) => line.length > 5 && !/zzz|yyy/.test(line)));
    assert.ok(!/xxx/.test(stars.say(stars.way(now).words)));
  });

  await test('a name that is not known changes the sentence and leaves no gap', () => {
    const now = on({ stars: 0, bar: { of: 1, parts: [] }, reason: { code: 'nowhere', bundle: 'b1' }, next: { do: 'make_room', on: 'p9' } });
    assert.ok(words(now).every((line) => !/""|undefined/.test(line)), words(now).join(' '));
    for (const code of ['place_locked', 'not_checked', 'only_copy', 'unreadable']) {
      assert.ok(!/""|undefined/.test(words({ ...now, reason: { code } })[0]), code);
    }
  });

  await test('nothing in it, the first on its way, and no stars are three different things', async () => {
    const first = on({ stars: undefined, bundles: 1, reason: undefined, next: { do: 'wait' }, bar: { of: 112 * GB, parts: [part({ fresh: 0, writing: 3 * GB })] }, waiting: waiting() });
    const none = on({ stars: 0, reason: { code: 'unreadable', bundle: 'b2' }, next: { do: 'see_files' }, lowest: { id: 'b2', name: 'misc 2' } });
    const shown = [];
    for (const now of [EMPTY, first, none]) {
      const at = page({ answers: [now] });
      await at.open();
      shown.push(at.root.innerHTML);
      assert.strictEqual(at.root.innerHTML.match(/is-lit/g), null);
    }
    assert.strictEqual(new Set([EMPTY, first, none].map((now) => words(now)[0])).size, 3);
    assert.notStrictEqual(page().stars.spoken(EMPTY), page().stars.spoken(none));
    assert.ok(shown[1].includes('thinkpad, old'));
  });

  await test('the bundle in the reason is named from the reason itself', () => {
    for (const code of ['nowhere', 'unreadable']) {
      const now = on({ stars: 0, reason: { code, bundle: 'b3', name: 'google, march 2024' }, next: { do: 'wait' }, waiting: waiting() });
      assert.ok(words(now)[0].includes('google, march 2024'), words(now)[0]);
      assert.ok(!words(now)[0].includes('thinkpad, old'));
    }
  });

  await test('a bundle the drive has all of is never called on its way', async () => {
    const IN = { place_has_it: true, counts_from: '2027-01-18' };
    const full = { of: 112 * GB, parts: [part({ fresh: 112 * GB })] };
    const first = on({ stars: undefined, reason: undefined, bundles: 1, next: { do: 'wait' }, bar: full, waiting: waiting({}, IN) });
    const { stars } = page();
    assert.ok(words(first)[0].includes(stars.day('2027-01-18')), words(first)[0]);
    assert.notStrictEqual(words(first)[1], words({ ...first, waiting: waiting() })[1]);
    assert.strictEqual(stars.way(first), null);
    assert.strictEqual(stars.moving(first), false);
    const at = page({ answers: [first] });
    await at.open();
    assert.ok(!/on its way/.test(at.root.innerHTML), at.root.innerHTML);
    await at.pass(10_000);
    assert.strictEqual(at.asked.filter(([url]) => url.endsWith('/now')).length, 1);

    // Two are in and one is on its way: only that one is told, and only its size.
    const mixed = on({ bundles: 9, waiting: waiting({ count: 3, bytes: 150 * GB, saved: { count: 2, bytes: 140 * GB } }, IN) });
    const line = stars.say(stars.way(mixed).words);
    assert.ok(/1/.test(line) && line.includes('10 GB') && !line.includes('thinkpad, old'), line);
    assert.strictEqual(stars.moving(mixed), true);
    const settled = on({ bundles: 9, waiting: waiting({ count: 2, bytes: 140 * GB, saved: { count: 2, bytes: 140 * GB } }, IN) });
    assert.strictEqual(stars.way(settled), null);
    const shown = async (now) => { const one = page({ answers: [now] }); await one.open(); return one.root.innerHTML.split('archive-lede')[1]; };
    assert.strictEqual(await shown(settled), await shown(on({ bundles: 9 })));
  });

  await test('only what is on its way is called that', () => {
    const IN = { place_has_it: true, counts_from: '2027-01-18' };
    const next = (over) => page().stars.next(on({ next: { do: 'wait' }, ...over }))[0];
    const coming = next({ stars: undefined, reason: undefined, waiting: waiting() });
    assert.strictEqual(coming, 'journal.window.archive.next.wait');
    assert.strictEqual(next({ stars: 0, reason: { code: 'nowhere', bundle: 'b7' }, waiting: waiting() }), coming);
    // The first is in, and it's another one that isn't yet.
    const keep = next({ stars: undefined, reason: undefined, waiting: waiting({ count: 2, bytes: 115 * GB, saved: { count: 1, bytes: 3 * GB } }, IN) });
    assert.strictEqual(keep, 'journal.window.archive.next.keep');
    // A new one is in, and the oldest isn't.
    const early = (over, first) => page().stars.why(on({ stars: undefined, reason: undefined, waiting: waiting(over, first) }))[0];
    assert.strictEqual(early({ count: 2, saved: { count: 1, bytes: 3 * GB } }, { counts_from: '2027-01-18' }), 'journal.window.archive.why.first.new');
    assert.strictEqual(early({ count: 2, saved: { count: 1, bytes: 3 * GB } }, IN), 'journal.window.archive.why.first.in');
    assert.strictEqual(early({}, { counts_from: '2027-01-18' }), 'journal.window.archive.why.first');
    // The drive is being read again while something else comes in.
    const bar = { of: GB, parts: [part({ checked: undefined })] };
    for (const code of ['unreadable', 'not_checked']) assert.strictEqual(next({ stars: 0, reason: { code, bundle: 'b3', name: 'google, march 2024', place: 'p1' }, bar, waiting: waiting() }), keep);
    assert.strictEqual(next({ stars: 0, reason: { code: 'not_checked', place: 'p1' }, bar }), 'journal.window.archive.next.stay');
  });

  await test('what is wrong is said before anything counts', async () => {
    // Its two weeks aren't over, and the drive already gave some of it back wrong.
    const hurt = on({ stars: undefined, reason: { code: 'unreadable', bundle: 'b3', name: 'google, march 2024', place: 'p1' }, next: { do: 'see_files', bundle: 'b3', place: 'p1' }, bundles: 2, waiting: waiting({ count: 1, saved: { count: 1, bytes: GB } }, { place_has_it: true, counts_from: '2027-01-18' }) });
    assert.deepStrictEqual(words(hurt), words(on({ stars: 0, reason: hurt.reason, next: hurt.next })));
    const at = page({ answers: [hurt] });
    await at.open();
    assert.ok(at.root.innerHTML.includes('google, march 2024') && !/on its way/.test(at.root.innerHTML) && !/is-lit/.test(at.root.innerHTML));
    // A reason this page doesn't know isn't taken for one.
    const odd = { ...hurt, reason: { code: 'something_new' } };
    assert.ok(words(odd)[0].includes(page().stars.day('2027-01-18')));
  });

  await test('making room names a place only when the journal says which', () => {
    const room = (next, first = {}) => words(on({ next: { do: 'make_room', ...next }, waiting: waiting({ needs_you: 1 }, { why: 'make_room', ...first }) }))[1];
    assert.ok(room({ on: 'p1' }).includes('blue drive'));
    assert.ok(!room({ on: 'journal' }).includes('blue drive'));
    assert.strictEqual(room({}, { on: 'journal' }), room({ on: 'journal' }));
    assert.ok(!/blue drive|room/.test(room({})), room({}));
  });

  await test('a drive to plug back in is named only when there is one', () => {
    const { stars } = page();
    const line = (next) => stars.say(stars.way(on({ next, waiting: waiting({ needs_you: 1 }, { why: 'plug_in_source' }) })).words);
    assert.ok(line({ do: 'plug_in_source', bundle: 'b7', source: 'THINKPAD' }).includes('THINKPAD'));
    assert.notStrictEqual(line({ do: 'plug_in_source', bundle: 'b7' }), line({ do: 'plug_in_source', bundle: 'b7', source: 'THINKPAD' }));
    assert.strictEqual(line({ do: 'test_key' }), line({ do: 'plug_in_source', bundle: 'b7' }));
  });

  await test('the empty archive never says to test "it" before naming the key', () => {
    const named = words(EMPTY)[1];
    assert.ok(/recovery key/.test(named), named);
  });

  await test('the bar leaves what no place has empty', () => {
    const { stars } = page();
    const [drawn] = stars.bar(EXAMPLES[0]);
    const filled = drawn.pieces.reduce((sum, piece) => sum + piece.share, 0);
    assert.ok(Math.abs(filled - 741 / 812) < 1e-9, String(filled));
    assert.deepStrictEqual(Array.from(drawn.pieces, (piece) => piece.kind), ['fresh', 'writing']);
    assert.strictEqual(stars.bar(EMPTY)[0].pieces.length, 0);
    const over = stars.bar({ bar: { of: 10, parts: [part({ fresh: 9, writing: 9 })] } })[0];
    assert.ok(over.pieces.reduce((sum, piece) => sum + piece.share, 0) <= 1 + 1e-9);
  });

  await test('sizes up to a very large drive', () => {
    const { stars } = page();
    assert.deepStrictEqual([0, 999, 1500, 112 * GB, 1.5 * TB, 20 * TB].map(stars.size), ['0 B', '999 B', '1.5 KB', '112 GB', '1.5 TB', '20 TB']);
  });

  await test('names show as typed, and a long one is short on the strip and whole when read aloud', async () => {
    const odd = '<img src=x onerror=1> & "two" شكرا';
    const long = 'the drive from the old studio computer upstairs, second of two';
    for (const name of [odd, long]) {
      const at = page({ answers: [on({ bar: { of: 5, parts: [part({ name, fresh: 5 })] } })] });
      await at.open();
      assert.ok(!at.root.innerHTML.includes('<img'));
      const label = at.root.innerHTML.match(/class="archive-strip-link"[^>]*aria-label="([^"]*)"/)[1];
      const escaped = name.replaceAll('&', '&amp;').replaceAll('<', '&lt;').replaceAll('>', '&gt;').replaceAll('"', '&quot;');
      assert.ok(label.includes(escaped), label);
      if (name === long) assert.ok(at.root.innerHTML.includes('the drive from the old stud'.slice(0, 20)) && at.root.innerHTML.includes('…'));
    }
  });

  await test('off: what it is for, no stars, nothing pinned and one way to turn it on', async () => {
    const at = page({ answers: [OFF] });
    await at.open();
    assert.ok(!/archive-strip|archive-stars|<button/.test(at.root.innerHTML));
    assert.deepStrictEqual(at.root.innerHTML.match(/data-archive-page="[^"]*"/g), ['data-archive-page="setup"']);
    assert.strictEqual(at.ctx.pinned, false);
    assert.deepStrictEqual(at.said, ['content']);
  });

  await test('it opens before its read answers, and a first read that fails says so', async () => {
    const at = page({ answers: [new Error('404'), on()] });
    let needed = 0;
    await at.view.needs({}, () => { needed += 1; });
    assert.strictEqual(needed, 0);
    await at.open();
    assert.ok(/class="error"/.test(at.root.innerHTML) && !/archive-stars/.test(at.root.innerHTML));
    assert.deepStrictEqual(at.said, ['error']);
    await at.click({ 'surface-state-retry': '' });
    assert.ok(/archive-strip/.test(at.root.innerHTML));
    assert.deepStrictEqual(at.said, ['error', 'content']);

    // It asks again by itself, and a second failure leaves what is there alone.
    const alone = page({ answers: [new Error('404')] });
    await alone.open();
    const { draws } = alone.boxes.outer;
    await alone.pass(12_000);
    assert.strictEqual(alone.asked.length, 2);
    assert.strictEqual(alone.boxes.outer.draws, draws);
    alone.answers[0] = on();
    await alone.pass(10_000);
    assert.ok(/archive-strip/.test(alone.root.innerHTML));
  });

  await test('one missed read changes nothing, and a lasting one keeps the stars and says so', async () => {
    const at = page({ answers: [on()] });
    await at.open();
    const good = at.root.innerHTML;
    at.answers[0] = new Error('gone');
    await at.pass(at.view && 30_000);
    assert.strictEqual(at.root.innerHTML, good);
    await at.pass(12_000);
    assert.ok(/data-archive-again/.test(at.root.innerHTML) && /is-lit/.test(at.root.innerHTML));
    at.answers[0] = on();
    await at.click({ 'data-archive-again': '' });
    assert.strictEqual(at.root.innerHTML, good);
  });

  await test('the line under the stars leads to the one it names, and to none when there are more', async () => {
    const line = async (now) => { const at = page({ answers: [now] }); await at.open(); return at.boxes.lines.innerHTML; };
    assert.ok(/data-archive-bundle="b7"/.test(await line(on({ waiting: waiting() }))));
    assert.ok(/data-archive-bundle="b7"/.test(await line(EXAMPLES[4])));
    assert.ok(!/data-archive-bundle/.test(await line(on({ waiting: waiting({ count: 3 }) }))));
    // The one that needs the owner is named and led to, also while others come in.
    assert.ok(/data-archive-bundle="b7"/.test(await line(on({ waiting: waiting({ count: 3, needs_you: 1 }, { why: 'password' }) }))));
    assert.ok(!/data-archive-bundle/.test(await line(on({ waiting: waiting({ count: 3, needs_you: 2 }, { why: 'password' }) }))));
  });

  await test('a bundle\'s address opens it, back leaves it, and a made-up one is the front page', async () => {
    const IT = { id: 'b7', name: 'thinkpad', state: 'queued' };
    const at = page({ search: '?bundle=b7', journal: { now: on(), 'bundles/b7': IT } });
    await at.open();
    assert.ok(/thinkpad/.test(at.root.innerHTML) && /archive-strip/.test(at.boxes.top.innerHTML));
    await at.pass(2_000);
    await at.back('');
    assert.ok(!/data-archive-panel="(?!front)/.test(at.boxes.body.innerHTML));
    await at.back('?bundle=b7');
    at.journal['bundles/b8'] = { id: 'b8', name: 'stick', state: 'queued' };
    await at.back('?bundle=b8');
    assert.ok(/stick/.test(at.root.innerHTML) && !/thinkpad/.test(at.boxes.setup.innerHTML));
    await at.back('?page=bring&part=b7');
    assert.ok(/data-archive-panel="bring"/.test(at.boxes.body.innerHTML));
    for (const search of ['?bundle=', '?bundle=../now', `?bundle=${'x'.repeat(65)}`, '?bundle=%3Cb%3E']) {
      const odd = page({ search, answers: [on()] });
      await odd.open();
      assert.ok(!/data-archive-panel="(?!front)/.test(odd.boxes.body.innerHTML), search);
    }
    for (const search of ['?bundle=b7', '?page=bring']) {
      const off = page({ search, answers: [OFF] });
      await off.open();
      assert.ok(!/data-archive-panel="(?!front)/.test(off.boxes.body.innerHTML) && /data-archive-page="setup"/.test(off.boxes.body.innerHTML));
    }
  });

  await test('it reads often only while something moves', async () => {
    const still = page({ answers: [on({ waiting: waiting({ needs_you: 1 }, { why: 'plug_in_source' }) })] });
    await still.open();
    await still.pass(28_000);
    const reads = (at) => at.asked.filter(([url]) => url.endsWith('/now')).length;
    assert.strictEqual(reads(still), 1);
    await still.pass(2_000);
    assert.strictEqual(reads(still), 2);
    const moving = page({ answers: [EXAMPLES[0]] });
    await moving.open();
    await moving.pass(10_000);
    assert.strictEqual(reads(moving), 6);
    moving.leave();
  });

  await test('each page has its address, and back and reload find it', async () => {
    const at = page({ answers: [on()] });
    await at.open();
    assert.ok(!/archive-rungs/.test(at.root.innerHTML));
    await at.click({ 'a[data-archive-page]': 'kept' });
    assert.ok(/archive-rungs/.test(at.root.innerHTML));
    assert.strictEqual(JSON.stringify(at.history), JSON.stringify([['/app/archive/?page=kept', { link: true }]]));
    assert.strictEqual(at.title.focused, 1);
    const title = at.ctx.titled;
    await at.back('');
    assert.ok(!/archive-rungs/.test(at.root.innerHTML));
    assert.notStrictEqual(at.ctx.titled, title);
    const again = page({ search: '?page=kept', answers: [on()] });
    await again.open();
    assert.ok(/archive-rungs/.test(again.root.innerHTML));
    const unknown = page({ search: '?page=nothing', answers: [on()] });
    await unknown.open();
    assert.ok(!/archive-rungs/.test(unknown.root.innerHTML));
  });

  await test('an answer after the view is left draws nothing', async () => {
    const at = page({ answers: [on()] });
    at.view.mount(at.ctx);
    const before = at.root.innerHTML;
    at.leave();
    await new Promise((resolve) => setImmediate(resolve));
    assert.strictEqual(at.root.innerHTML, before);
  });

  // Turning it on.
  const CAN = { archive: 'can_turn_on', key: { state: 'untested' } };
  const BLUE = { drive: 'd1', name: 'BLUE', size: 20 * TB, free: 8 * TB, kind: 'external', stars: 2 };
  const DATA = { drive: 'd2', name: 'DATA', size: 4 * TB, free: 2 * TB, kind: 'internal' };
  const ODD = { drive: 'd3', name: 'ODD', size: 4 * TB, free: 2 * TB, kind: 'unknown' };
  const MAC = { drive: 'd4', name: 'Macintosh HD', size: TB, free: 210 * GB, kind: 'internal', refused: 'journals_own' };
  const setup = async ({ now = CAN, drives = [BLUE, DATA, ODD, MAC], latest = { state: 'none' }, post } = {}) => {
    const sent = [];
    const journal = { drives: { drives }, 'places/new': latest, post: async (body) => { sent.push(body); return post ? post(body, journal) : { try: 7 }; } };
    const at = page({ search: '?page=setup', answers: [now], journal });
    await at.open();
    return Object.assign(at, { journal, sent, shows: () => at.boxes.setup.innerHTML, says: (id) => at.boxes.setup.innerHTML.includes(at.window.JournalI18n.renderHtml(id, [])), acts: () => (at.boxes.setup.innerHTML.match(/data-setup="(\w+)"/g) || []).map((one) => one.slice(12, -1)) });
  };
  const refusal = (reason_code, status = 409) => Object.assign(new Error(reason_code), { status, payload: { reason_code } });

  await test('the drives come before any question about a key, and windows has none', async () => {
    const at = await setup({ now: OFF });
    at.journal.drives = { drives: [], refused: 'windows' };
    const other = page({ search: '?page=setup', answers: [OFF], journal: at.journal });
    await other.open();
    assert.ok(!/<input|<button|\/app\/backup/.test(other.boxes.setup.innerHTML));
    assert.notStrictEqual(other.boxes.setup.innerHTML, at.shows());
  });

  await test('with no key it opens backup', async () => {
    const none = { ...CAN, key: { state: 'none' } };
    assert.ok(/href="\/app\/backup\/"/.test((await setup({ now: none })).shows()));
    const late = await setup({ post: () => refusal('no_recovery_key') });
    await late.choose('d1');
    await late.press('use');
    assert.ok(/href="\/app\/backup\/"/.test(late.shows()));
  });

  await test('a drive that is refused says why and cannot be picked', async () => {
    const reasons = ['journals_own', 'cant_tell', 'not_ours', 'cant_write', 'cant_be_checked', 'zzz'];
    const at = await setup({ drives: [BLUE, ...reasons.map((refused, n) => ({ ...MAC, drive: `r${n}`, refused })), { ...BLUE, drive: 'q', quiet: true }] });
    const rows = at.shows().split('<li>').slice(1);
    assert.strictEqual(new Set(rows.map((row) => row.match(/<span id="[^"]*">([^<]*)</)[1])).size, rows.length);
    assert.ok(!rows.join('').includes('zzz'));
    assert.deepStrictEqual(rows.map((row) => / disabled/.test(row)), [false, ...reasons.map(() => true), true]);
    for (const drive of ['r0', 'r5', 'q', 'gone']) {
      await at.choose(drive);
      assert.ok(!at.acts().includes('use'), drive);
      await at.press('use');
    }
    assert.deepStrictEqual(at.sent, []);
  });

  await test('with none to use it says what is needed, and keeps the refused ones in view', async () => {
    const at = await setup({ drives: [MAC] });
    assert.ok(/Macintosh HD/.test(at.shows()));
    assert.deepStrictEqual(at.acts(), ['look']);
    at.journal.drives = { drives: [MAC, BLUE] };
    await at.press('look');
    assert.ok(/value="d1"/.test(at.shows()));
  });

  await test('nothing is picked for the owner, and an external drive goes as what it is', async () => {
    const at = await setup();
    assert.ok(!/ checked/.test(at.shows()) && !at.acts().includes('use'));
    await at.choose('d1');
    await at.press('use');
    assert.deepStrictEqual(at.sent, [{ drive: 'd1', kind: 'external' }]);
  });

  await test('a drive inside goes only after its own yes, and the safer answer is first', async () => {
    const at = await setup();
    await at.choose('d2');
    await at.press('use');
    assert.deepStrictEqual(at.sent, []);
    assert.deepStrictEqual(at.acts(), ['back', 'anyway']);
    await at.press('back');
    assert.ok(!/ checked/.test(at.shows()));
    await at.choose('d2');
    await at.press('use');
    await at.press('anyway');
    assert.deepStrictEqual(at.sent, [{ drive: 'd2', kind: 'internal', internal_ok: true }]);
  });

  await test('the disk a computer runs from has a name to go by', async () => {
    const at = await setup({ drives: [{ ...ODD, kind: 'internal', name: '/' }] });
    const main = page().window.JournalI18n.render('journal.window.archive.setup.main');
    assert.ok(main && at.shows().includes(`<b>${main}</b>`) && !at.shows().includes('<b>/</b>'));
    await at.choose('d3');
    await at.press('use');
    await at.press('anyway');
    assert.deepStrictEqual(at.sent, [{ drive: 'd3', kind: 'internal', internal_ok: true, name: main }]);
  });

  await test('what the journal cannot tell is asked, and the owner\'s answer is what goes', async () => {
    for (const kind of ['unknown', undefined, 'zzz']) {
      const at = await setup({ drives: [{ ...ODD, kind }] });
      await at.choose('d3');
      await at.press('use');
      assert.deepStrictEqual(at.sent, []);
      assert.deepStrictEqual(at.acts(), ['external', 'internal', 'back']);
      await at.press('external');
      assert.deepStrictEqual(at.sent, [{ drive: 'd3', kind: 'external' }]);
      const inside = await setup({ drives: [{ ...ODD, kind }] });
      await inside.choose('d3');
      await inside.press('use');
      await inside.press('internal');
      assert.deepStrictEqual(inside.sent, []);
      await inside.press('anyway');
      assert.deepStrictEqual(inside.sent, [{ drive: 'd3', kind: 'internal', internal_ok: true }]);
    }
  });

  await test('read again, the choice stays with its drive or is cleared out loud', async () => {
    const at = await setup();
    await at.choose('d1');
    at.journal.drives = { drives: [MAC, BLUE] };
    await at.pass(12_000);
    assert.ok(/value="d1" checked/.test(at.shows()) && !/role="status"/.test(at.shows()));
    for (const drives of [[DATA], [DATA, { ...BLUE, refused: 'cant_write' }], [DATA, { ...BLUE, drive: 'd9' }]]) {
      const other = await setup();
      await other.choose('d1');
      other.journal.drives = { drives };
      await other.pass(12_000);
      assert.ok(!/ checked/.test(other.shows()) && /role="status"/.test(other.shows()) && !other.acts().includes('use'));
    }
  });

  await test('what the archive says meanwhile, and the box under the stars, leave a choice alone', async () => {
    const at = await setup({ now: { ...EMPTY } });
    await at.choose('d2');
    await at.press('use');
    const draws = at.boxes.setup.draws;
    const body = at.boxes.body.draws;
    at.answers[0] = { ...EMPTY, waiting: undefined, bundles: 0, next: { do: 'keep_originals' }, key: { state: 'due' } };
    await at.pass(32_000);
    await at.click({ 'data-archive-info': '' });
    assert.deepStrictEqual([at.boxes.setup.draws, at.boxes.body.draws], [draws, body]);
    assert.ok(at.boxes.top.draws > 1);
    assert.deepStrictEqual(at.acts(), ['back', 'anyway']);
  });

  await test('every icon it names is one the dashboard has', () => {
    const named = ['stars.js', 'setup.js', 'key.js', 'archive.js'].flatMap((file) => {
      const source = fs.readFileSync(path.join(OWN, file), 'utf8');
      return [...source.matchAll(/\bicon\(([^)]*)\)/g)].flatMap(([, inner]) => [...inner.matchAll(/'([a-z]+(?:-[a-z0-9]+)*)'/g)].map(([, name]) => name)).filter((name) => !['ok', 'bad', 'waits'].includes(name));
    });
    assert.ok(named.length > 4);
    const { icons } = page();
    named.forEach((name) => assert.ok(/<(path|circle|line|rect|polyline)/.test(icons.svg(name) || ''), name));
  });

  await test('the steps come as they happen, and the archive is on when they have', async () => {
    const at = await setup();
    await at.choose('d1');
    await at.press('use');
    const step = (name, ok = true) => ({ step: name, ok });
    const job = { state: 'working', try: 7, drive: 'd1', name: 'BLUE', kind: 'external' };
    const seen = [at.shows()];
    for (const steps of [[step('wrote')], [step('wrote'), step('read_back')]]) {
      at.journal['places/new'] = { ...job, steps };
      await at.pass(2_000);
      seen.push(at.shows());
    }
    assert.deepStrictEqual(seen.map((html) => (html.match(/is-ok/g) || []).length), [0, 1, 2]);
    assert.deepStrictEqual(at.acts(), []);
    at.answers[0] = EMPTY;
    at.journal['places/new'] = { ...job, state: 'done', place: 'p1', steps: [step('wrote'), step('read_back'), step('matched')] };
    await at.pass(2_000);
    assert.ok(/archive-strip/.test(at.boxes.top.innerHTML));
    assert.ok(/data-archive-page="key"/.test(at.shows()) && at.boxes.setup.focused > 0);
    // Opened again, this address is the archive, not a question that's answered.
    assert.deepStrictEqual(at.history.at(-1), ['/app/archive/', 'in place']);
    await at.click({ 'a[data-archive-page]': '' });
    assert.ok(!/data-archive-panel="(?!front)/.test(at.boxes.body.innerHTML));
  });

  await test('each way it can fail has a sentence, a next try and another drive', async () => {
    const said = new Map();
    const codes = ['cant_write', 'drive_gone', 'no_room', 'key_changing', 'place_in_use', 'not_ours', 'place_failing'];
    for (const code of codes) {
      for (const steps of [[], [{ step: 'wrote', ok: true }, { step: 'read_back', ok: false }]]) {
        const at = await setup({ latest: { state: 'failed', try: 3, drive: 'd1', name: 'BLUE', kind: 'external', code, steps } });
        assert.deepStrictEqual(at.acts(), ['again', 'back'], code);
        assert.ok(/BLUE/.test(at.shows()) && !at.shows().includes(code));
        assert.strictEqual(/is-bad/.test(at.shows()), steps.length > 0);
        said.set(code, at.shows().match(/archive-lede">([^<]*)/)[1]);
      }
      const at = await setup({ post: () => refusal(code) });
      await at.choose('d1');
      await at.press('use');
      assert.strictEqual(at.shows().match(/archive-lede">([^<]*)/)[1], said.get(code));
    }
    assert.strictEqual(new Set(said.values()).size, codes.length);
  });

  await test('after a reload a failed try can go again, and asks again about a drive inside', async () => {
    const failed = { state: 'failed', try: 3, code: 'place_failing', steps: [] };
    const at = await setup({ latest: { ...failed, drive: 'd1', name: 'BLUE', kind: 'external' } });
    await at.press('again');
    assert.deepStrictEqual(at.sent, [{ drive: 'd1', kind: 'external' }]);
    const inside = await setup({ latest: { ...failed, drive: 'd2', name: 'DATA', kind: 'internal' } });
    await inside.press('again');
    assert.deepStrictEqual(inside.sent, []);
    assert.deepStrictEqual(inside.acts(), ['back', 'anyway']);
    const gone = await setup({ latest: { ...failed, name: 'BLUE', kind: 'external' } });
    await gone.press('again');
    assert.deepStrictEqual(gone.sent, []);
    assert.ok(/role="status"/.test(gone.shows()) && /value="d1"/.test(gone.shows()));
  });

  await test('an older failure is never told of a newer try', async () => {
    const old = { state: 'failed', try: 6, drive: 'd1', name: 'BLUE', kind: 'external', code: 'cant_write', steps: [] };
    const at = await setup({ latest: old });
    await at.press('back');
    assert.ok(/<input/.test(at.shows()));
    await at.pass(12_000);
    assert.ok(/<input/.test(at.shows()));
    await at.choose('d1');
    await at.press('use');
    await at.pass(4_000);
    assert.deepStrictEqual(at.acts(), []);
    at.journal['places/new'] = { ...old, try: 7 };
    await at.pass(2_000);
    assert.deepStrictEqual(at.acts(), ['again', 'back']);
  });

  await test('a newer try from another window is shown here too', async () => {
    const old = { state: 'failed', try: 6, drive: 'd1', name: 'BLUE', kind: 'external', code: 'cant_write', steps: [] };
    const at = await setup({ latest: old });
    await at.press('back');
    at.journal['places/new'] = { ...old, state: 'working', try: 7, code: undefined };
    await at.pass(12_000);
    assert.deepStrictEqual(at.acts(), []);
    assert.ok(!/<input/.test(at.shows()));
  });

  await test('an answer that says the same draws nothing again', async () => {
    const at = page({ answers: [EXAMPLES[0]] });
    await at.open();
    await at.pass(10_000);
    assert.ok(at.asked.length > 3);
    assert.deepStrictEqual([at.boxes.top.draws, at.boxes.lines.draws, at.boxes.body.draws], [1, 1, 1]);
  });

  await test('a second press sends nothing, and a lost reply is looked up before anything is said', async () => {
    let go;
    const at = await setup({ post: () => new Promise((resolve) => { go = resolve; }) });
    await at.choose('d1');
    await at.press('use');
    await at.press('use');
    assert.strictEqual(at.sent.length, 1);
    go({ try: 7 });
    const lost = await setup({ post: (_body, journal) => { journal['places/new'] = { state: 'working', try: 7, drive: 'd1', name: 'BLUE', steps: [] }; return new Error('lost'); } });
    await lost.choose('d1');
    await lost.press('use');
    assert.deepStrictEqual(lost.acts(), []);
    const never = await setup({ post: () => new Error('lost') });
    await never.choose('d1');
    await never.press('use');
    assert.deepStrictEqual(never.acts(), ['again', 'back']);
    const unsure = never.shows();
    assert.ok(!/is-ok|is-bad/.test(unsure));
    // It had been taken after all.
    never.journal['places/new'] = { state: 'working', try: 7, drive: 'd1', name: 'BLUE', steps: [] };
    await never.pass(2_000);
    assert.deepStrictEqual(never.acts(), []);
  });

  await test('the page names the drive that is being tried, not the one before', async () => {
    let go;
    const old = { state: 'failed', try: 6, drive: 'd2', name: 'DATA', kind: 'external', code: 'cant_write', steps: [] };
    const at = await setup({ latest: old, post: () => new Promise((resolve) => { go = resolve; }) });
    await at.press('back');
    await at.choose('d1');
    await at.press('use');
    assert.ok(/BLUE/.test(at.shows()) && !/DATA/.test(at.shows()), at.shows());
    go(refusal('cant_write'));
    await at.pass(2_000);
    assert.ok(/BLUE/.test(at.shows()) && !/DATA/.test(at.shows()), at.shows());
  });

  await test('what was never sent is never told as done', async () => {
    const done = { state: 'done', try: 6, drive: 'd2', name: 'DATA', place: 'p1', steps: [] };
    const at = await setup({ now: EMPTY, latest: done });
    await at.choose('d1');
    at.journal['places/new'] = new Error('no');
    await at.press('use');
    assert.deepStrictEqual(at.sent, []);
    assert.deepStrictEqual(at.acts(), ['again', 'back']);
    at.journal['places/new'] = done;
    await at.pass(4_000);
    assert.deepStrictEqual(at.acts(), ['again', 'back']);
    assert.ok(/BLUE/.test(at.shows()) && !/is-ok/.test(at.shows()));
    assert.ok(at.says('journal.window.shared.write.not.sent') && !at.says('journal.window.archive.setup.bad.answer'));
    at.journal.held = true;
    await at.press('again');
    assert.ok(at.says('journal.window.archive.setup.bad.answer'));
    await at.pass(4_000);
    assert.deepStrictEqual(at.acts(), ['again', 'back']);
    assert.deepStrictEqual(at.sent, []);
  });

  await test('a second press that never went doesn\'t lose sight of the first', async () => {
    for (const state of ['done', 'failed']) {
      const old = { state: 'failed', try: 6, drive: 'd2', name: 'DATA', code: 'cant_write', steps: [] };
      const at = await setup({ latest: old, post: () => new Error('lost') });
      at.journal['places/new'] = { state: 'none', try: 6 };
      await at.choose('d1');
      await at.press('use');
      at.journal.held = true;
      await at.press('again');
      assert.ok(at.says('journal.window.archive.setup.bad.answer'));
      at.answers[0] = EMPTY;
      at.journal['places/new'] = { state, try: 7, drive: 'd1', name: 'BLUE', ...(state === 'done' ? { place: 'p1' } : { code: 'cant_write' }), steps: [] };
      await at.pass(4_000);
      assert.ok(!at.says('journal.window.archive.setup.bad.answer'), state);
      assert.strictEqual(at.history.some(([url, how]) => url === '/app/archive/' && how === 'in place'), state === 'done');
    }
  });

  await test('the only drive goes while it is picked, and the page says so', async () => {
    const at = await setup({ drives: { drives: [{ drive: 'd1', name: 'BLUE', size: 20 * TB, free: 8 * TB, kind: 'external' }] } });
    await at.choose('d1');
    at.journal.drives = { drives: [{ drive: 'r', name: 'Macintosh HD', size: TB, free: 1, kind: 'internal', refused: 'journals_own' }] };
    await at.pass(12_000);
    assert.ok(/role="status"/.test(at.shows()) && !at.acts().includes('use'));
  });

  await test('a refusal keeps the owner on the page', async () => {
    const at = await setup({ post: () => refusal('cant_write', 403) });
    await at.choose('d1');
    await at.press('use');
    assert.deepStrictEqual(at.left, []);
    assert.deepStrictEqual(at.acts(), ['again', 'back']);
  });

  await test('a key that was made meanwhile lets the owner go on', async () => {
    const at = await setup({ post: () => refusal('no_recovery_key') });
    await at.choose('d1');
    at.answers[0] = { ...OFF, key: { state: 'none' } };
    await at.press('use');
    assert.ok(/href="\/app\/backup\/"/.test(at.shows()));
    at.answers[0] = { ...OFF, key: { state: 'untested' } };
    await at.pass(32_000);
    assert.ok(/<input/.test(at.shows()), at.shows());
  });

  await test('a try with no news says so after a while, and one that answers doesn\'t', async () => {
    const at = await setup();
    await at.choose('d1');
    await at.press('use');
    at.journal['places/new'] = { state: 'working', try: 7, drive: 'd1', name: 'BLUE', steps: [] };
    await at.pass(50_000);
    const slow = () => /data-setup-note>\s*<p class="archive-note"/.test(at.shows());
    const { draws, focused } = at.boxes.setup;
    assert.ok(!slow() && /role="status" data-setup-note/.test(at.shows()));
    await at.pass(14_000);
    assert.ok(slow());
    at.journal['places/new'].steps = [{ step: 'wrote', ok: true }];
    await at.pass(2_000);
    assert.ok(!slow() && at.shows().split('is-ok').length === 2);
    at.journal['places/new'].quiet = true;
    await at.pass(2_000);
    assert.ok(slow());
    // Each was said once, in a box that stood there before: nothing else was drawn
    // again, so the heading kept the focus.
    await at.pass(10_000);
    assert.deepStrictEqual([at.boxes.setup.draws, at.boxes.setup.focused], [draws, focused]);
    assert.strictEqual(at.boxes.setup.changes.length, 4);
    assert.ok(/aria-live="polite" data-setup-steps/.test(at.shows()));
  });

  await test('a wrong drive can be changed only while nothing is on it', async () => {
    const link = async (now) => {
      const at = page({ search: '?page=kept', answers: [now] });
      await at.open();
      return /data-archive-page="setup"/.test(at.root.innerHTML);
    };
    assert.strictEqual(await link(EMPTY), true);
    for (const kind of ['fresh', 'writing', 'red', 'unreadable']) {
      assert.strictEqual(await link({ ...EMPTY, bar: { of: GB, parts: [part({ fresh: 0, [kind]: 1 })] } }), false, kind);
    }
    assert.ok(!/data-archive-panel="(?!front)/.test((await setup({ now: on() })).boxes.body.innerHTML));
  });

  await test('a drive\'s name can be anything, missing or the same as another', async () => {
    const at = await setup({ drives: [{ ...BLUE, name: '<img src=x>' }, { ...BLUE, drive: 'd5', name: '' }, { ...BLUE, drive: 'd6', name: '<img src=x>' }] });
    assert.ok(!/<img/.test(at.shows()) && !/undefined|<b><\/b>/.test(at.shows()));
    await at.choose('d5');
    assert.ok(!/""|undefined/.test(at.shows()));
    await at.choose('d6');
    assert.strictEqual(at.shows().match(/ checked/g).length, 1);
    await at.press('use');
    assert.strictEqual(at.sent[0].drive, 'd6');
  });

  await test('what is in the way is not told as the drive\'s fault, and a lost answer claims nothing', async () => {
    const heading = async (code) => {
      const at = await setup({ post: () => (code ? refusal(code) : new Error('lost')) });
      await at.choose('d1');
      await at.press('use');
      return [at.shows().match(/<h1[^>]*>([^<]*)/)[1], (at.shows().match(/archive-note/g) || []).length];
    };
    const [drive, other, used, lost] = await Promise.all(['cant_write', 'key_changing', 'place_in_use', ''].map(heading));
    assert.strictEqual(other[0], used[0]);
    assert.strictEqual(new Set([drive[0], other[0], lost[0]]).size, 3);
    assert.deepStrictEqual([drive[1], lost[1]], [1, 0]);
  });

  await test('a list that can\'t be read says so and can be read again', async () => {
    const at = page({ search: '?page=setup', answers: [CAN], journal: { drives: new Error('gone'), 'places/new': { state: 'none' } } });
    await at.open();
    const card = at.boxes.setup.innerHTML;
    const cards = at.cards();
    assert.ok(/class="error"/.test(card));
    // Once, however often it's asked: the owner may be on its button, and the
    // shell keeps what only so many cards were about.
    await at.pass(60_000);
    assert.deepStrictEqual([at.boxes.setup.innerHTML, at.cards()], [card, cards]);
  });

  // The key test. Made up, in the shape the journal saves it in.
  const KEY = Array.from({ length: 16 }, (_, n) => `K${n.toString(16).toUpperCase()}Z7`).join(' ');
  const UNTESTED = { ...EMPTY };
  const keyed = async ({ now = UNTESTED, ask = { ask: 'all' }, post = () => ({ right: false }), search = '?page=key' } = {}) => {
    const sent = [];
    const journal = { 'key/test': ask, now: undefined, post: async (body, url) => { sent.push([url, body]); return post(body, url, journal); } };
    delete journal.now;
    const at = page({ search, answers: [now], journal });
    await at.open();
    return Object.assign(at, { journal, sent, shows: () => at.boxes.setup.innerHTML, asks: () => at.inside().fields?.length || 0 });
  };
  await test('what is typed stays in the field, and a saved key is let go of even when the page is left', async () => {
    const at = await keyed();
    const field = at.shows().match(/<textarea[^>]*>/)[0];
    for (const off of ['writingsuggestions="false"', 'spellcheck="false"', 'autocomplete="off"', 'autocorrect="off"']) assert.ok(field.includes(off), off);
    assert.ok(!/ name=/.test(field));
    const held = [];
    const timers = [];
    Object.assign(at.window, {
      File: class { constructor(parts) { this.parts = parts; } }, navigator: {},
      URL: { createObjectURL: () => { held.push('blob:1'); return 'blob:1'; }, revokeObjectURL: (url) => held.splice(held.indexOf(url), 1) },
      setTimeout: (fn) => timers.push(fn),
    });
    at.journal.post = () => ({ recovery_key_display: KEY });
    await at.key('lost');
    await at.key('reveal');
    await at.key('save');
    assert.strictEqual(held.length, 1);
    await at.leave();
    timers.forEach((fn) => fn());
    assert.deepStrictEqual(held, []);
  });

  const everywhere = (at) => JSON.stringify([at.root.innerHTML, at.wrote, at.asked, at.history, at.said, at.location, at.ctx.titled, at.messages(), at.ctx.keep || null]);

  await test('the page for the key is there only when there is something to say', async () => {
    const shown = async (now) => { const at = await keyed({ now }); return /data-archive-panel="key"/.test(at.boxes.body.innerHTML) ? at.asks() : null; };
    assert.strictEqual(await shown(OFF), null);
    for (const state of ['untested', 'due', 'overdue']) assert.strictEqual(await shown({ ...UNTESTED, key: { state } }), 1, state);
    assert.strictEqual(await shown({ ...UNTESTED, key: { state: 'tested', tested: '2026-12-31', due: '2027-12-31' } }), 0);
    assert.strictEqual(await shown({ ...UNTESTED, key: { state: 'zzz' } }), null);
  });

  await test('while the key has to be tested, both pages have the way to it', async () => {
    for (const search of ['', '?page=kept']) {
      for (const [state, there] of [['untested', true], ['due', true], ['overdue', true], ['tested', false]]) {
        const at = await keyed({ search, now: { ...UNTESTED, key: { state } } });
        assert.strictEqual(/data-archive-page="key"/.test(at.root.innerHTML), there, `${search} ${state}`);
      }
    }
  });

  await test('a no to the test or to showing the key keeps the owner and what was typed', async () => {
    const no = () => Object.assign(new Error('no'), { status: 403 });
    const late = await keyed({ post: no });
    late.type(KEY);
    await late.submit();
    assert.strictEqual(late.asks(), 1);
    const shown = await keyed({ post: no });
    await shown.key('lost');
    await shown.key('reveal');
    assert.ok(/data-key="reveal"/.test(shown.shows()));
    for (const at of [late, shown]) assert.ok(at.left.length === 0 && at.messages().length > 5);
  });

  await test('the whole key goes as it was pasted, and a wrong one stays to be corrected', async () => {
    const at = await keyed();
    await at.submit();
    assert.deepStrictEqual(at.sent, []);
    assert.ok(at.messages().length > 5);
    const pasted = `${KEY}\n`;
    at.type(pasted);
    await at.submit();
    assert.deepStrictEqual(at.sent, [['/app/archive/api/key/test', { key: pasted }]]);
    assert.strictEqual(at.inside().fields[0].value, pasted);
    assert.ok(at.messages().length > 5);
  });

  await test('the two groups go with their own numbers', async () => {
    const at = await keyed({ now: { ...UNTESTED, key: { state: 'overdue' } }, ask: { ask: 'groups', groups: [11, 3], of: 16 } });
    assert.strictEqual(at.asks(), 2);
    at.type('ABCD', '');
    await at.submit();
    assert.deepStrictEqual(at.sent, []);
    at.type('ABCD', 'WXYZ');
    await at.submit();
    assert.deepStrictEqual(at.sent[0][1], { groups: { 3: 'WXYZ', 11: 'ABCD' } });
  });

  await test('a key that was on screen before its test is asked for again with that reason', async () => {
    const dates = { soon: { tested: '2026-12-31', due: '2027-01-14' }, year: { tested: '2026-12-31', due: '2027-12-31' } };
    const heads = new Set();
    for (const [which, when] of Object.entries(dates)) {
      for (const state of ['due', 'overdue']) {
        const at = await keyed({ now: { ...UNTESTED, key: { state, ...when } }, ask: { ask: 'groups', groups: [3, 11], of: 16 } });
        const line = at.shows().split('<form')[0];
        assert.strictEqual(/on screen/.test(line), which === 'soon', line);
        heads.add(line);
      }
      const at = await keyed();
      at.type(KEY);
      at.answers[0] = { ...UNTESTED, key: { state: 'tested', ...when } };
      at.journal.post = async () => ({ right: true });
      await at.submit();
      assert.ok(at.shows().includes(at.stars.day(when.due)), at.shows());
      assert.strictEqual(/on screen/.test(at.shows()), which === 'soon');
    }
    assert.strictEqual(heads.size, 4);
  });

  await test('what the archive says meanwhile takes nothing that was typed', async () => {
    const at = await keyed();
    at.type(KEY);
    const draws = at.boxes.setup.draws;
    const strips = at.boxes.top.draws;
    const field = at.inside().fields[0];
    at.answers[0] = { ...UNTESTED, bundles: 1, waiting: waiting(), next: { do: 'wait' }, bar: { of: 5, parts: [part({ fresh: 0, writing: 2 })] } };
    await at.pass(40_000);
    await at.click({ 'data-archive-info': '' });
    assert.ok(at.boxes.top.draws > strips);
    assert.strictEqual(at.boxes.setup.draws, draws);
    assert.strictEqual(at.inside().fields[0], field);
    assert.strictEqual(field.value, KEY);
  });

  await test('the key is in the field and in the one request, and then gone', async () => {
    const ways = {
      pass: async (at) => { at.answers[0] = { ...UNTESTED, key: { state: 'tested', tested: '2026-12-31', due: '2027-12-31' } }; await at.submit(); },
      leave: async (at) => at.leave(),
      another: async (at) => { await at.submit(); await at.click({ 'a[data-archive-page]': '' }); },
      hide: async (at) => at.fire('pagehide'),
      lock: async (at) => at.fire('sol-dashboard-pin-needed'),
      lost: async (at) => at.key('lost'),
    };
    for (const [way, go] of Object.entries(ways)) {
      const at = await keyed({ post: () => ({ right: way === 'pass' }) });
      at.type(KEY);
      const field = at.inside().fields[0];
      assert.strictEqual(field.value, KEY);
      assert.ok(!everywhere(at).includes(KEY.slice(0, 9)));
      await go(at);
      assert.strictEqual(field.value, '', way);
      assert.ok(!everywhere(at).includes(KEY.slice(0, 9)), way);
      if (way === 'pass') assert.strictEqual(at.asks(), 0);
    }
  });

  await test('a lost answer is never called a wrong key', async () => {
    const at = await keyed({ post: () => new Error('lost') });
    at.type(KEY);
    await at.submit();
    const lost = at.messages();
    assert.strictEqual(at.inside().fields[0].value, KEY);
    const wrong = await keyed();
    wrong.type(KEY);
    await wrong.submit();
    assert.notStrictEqual(lost, wrong.messages());
    const passed = await keyed({ post: () => new Error('lost') });
    passed.type(KEY);
    passed.answers[0] = { ...UNTESTED, key: { state: 'tested' } };
    await passed.submit();
    assert.strictEqual(passed.asks(), 0);
    // It may be tried again as often as the owner likes, each time sent once.
    await at.submit();
    assert.strictEqual(at.sent.length, 2);
    // Only "right" is right: an answer that says nothing isn't.
    for (const nothing of [{}, { success: true }, { right: 'yes' }, null]) {
      const odd = await keyed({ post: () => nothing });
      odd.type(KEY);
      await odd.submit();
      assert.strictEqual(odd.asks(), 1, JSON.stringify(nothing));
      assert.strictEqual(odd.messages(), lost);
    }
    // A journal that never answers ends the wait, and the button comes back.
    const silent = await keyed({ post: () => 'silence' });
    silent.type(KEY);
    await silent.submit();
    assert.strictEqual(silent.messages(), lost);
    await silent.submit();
    assert.strictEqual(silent.sent.length, 2);
    // An answer that says nothing is looked up, and the journal's own word counts.
    const empty = await keyed({ post: () => { empty.answers[0] = { ...UNTESTED, key: { state: 'tested' } }; return {}; } });
    empty.type(KEY);
    await empty.submit();
    assert.strictEqual(empty.asks(), 0);
    // A lock emptied the field while it was out, so nothing is said to be there.
    const locked = await keyed({ post: async () => { await locked.fire('sol-dashboard-pin-needed'); return new Error('lost'); } });
    locked.type(KEY);
    await locked.submit();
    assert.ok(locked.messages().length > 5 && locked.messages() !== lost);
  });

  await test('another window that passed it, or asks for other groups, is read again', async () => {
    const due = { ...UNTESTED, key: { state: 'due' } };
    const moved = (body, _url, journal) => { journal['key/test'] = { ask: 'groups', groups: [5, 6], of: 16 }; return Object.assign(new Error('no'), { status: 409, payload: { reason_code: 'not_asked' } }); };
    const at = await keyed({ now: due, ask: { ask: 'groups', groups: [3, 11], of: 16 }, post: moved });
    at.type('ABCD', 'WXYZ');
    await at.submit();
    assert.ok(/archive-key-5/.test(at.shows()) && at.messages().length > 5);
    assert.deepStrictEqual(at.inside().fields.map((one) => one.value), ['', '']);
    const done = await keyed({ now: due, ask: { ask: 'groups', groups: [3, 11], of: 16 }, post: () => {
      done.answers[0] = { ...UNTESTED, key: { state: 'tested', tested: '2026-12-31', due: '2027-12-31' } };
      return Object.assign(new Error('no'), { status: 409, payload: { reason_code: 'not_asked' } });
    } });
    done.type('ABCD', 'WXYZ');
    await done.submit();
    assert.strictEqual(done.asks(), 0);
    assert.ok(!/class="(loading|error)"/.test(done.shows()));
  });

  await test('the journal can show the key again, and it goes with a lock, a leave and the way back', async () => {
    for (const away of ['lock', 'back', 'leave']) {
      const at = await keyed({ post: () => ({ success: true, recovery_key_display: KEY }) });
      await at.key('lost');
      assert.deepStrictEqual(at.sent, []);
      await at.key('reveal');
      assert.deepStrictEqual(at.sent.map(([url]) => url), ['/app/backup/recovery-key/reveal']);
      const shown = at.inside().shown;
      assert.strictEqual(shown.blocks.map((one) => one.textContent).join(' '), KEY);
      assert.ok(!everywhere(at).includes(KEY.slice(0, 9)));
      if (away === 'lock') await at.fire('sol-dashboard-pin-needed');
      else if (away === 'back') await at.key('back');
      else at.leave();
      assert.deepStrictEqual(shown.blocks, [], away);
      if (away === 'back') assert.strictEqual(at.asks(), 1);
    }
    // The lock came up while the journal was answering, so nothing is shown.
    const covered = await keyed({ post: () => { covered.window.solDashboardLock = { covered: true }; return { success: true, recovery_key_display: KEY }; } });
    await covered.key('lost');
    await covered.key('reveal');
    assert.strictEqual(covered.sent.length, 1);
    assert.ok(!covered.inside().shown && !everywhere(covered).includes(KEY.slice(0, 9)));
    const refused = await keyed({ post: () => new Error('no') });
    await refused.key('lost');
    await refused.key('reveal');
    assert.ok(refused.messages().length > 5 && !refused.inside().shown);
  });

  console.log(`DOM CASES: ${cases} passed`);
})().catch((error) => {
  console.error(error);
  process.exit(1);
});
