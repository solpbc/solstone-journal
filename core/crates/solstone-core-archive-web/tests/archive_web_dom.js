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
  archive: 'on', here: true, bundles: 3, stars: 2,
  reason: { code: 'only_copy', place: 'p1' }, next: { do: 'keep_originals' },
  bar: { of: 812 * GB, parts: [part()] },
  key: { state: 'tested' },
  ...over,
});
const waiting = (over = {}, first = {}) => ({
  count: 1, bytes: 112 * GB, needs_you: 0,
  first: { id: 'b7', name: 'thinkpad, old', why: 'on_its_way', place_has_it: false, ...first }, ...over,
});
const OFF = { archive: 'can_turn_on', here: false, key: { state: 'none' } };
const EMPTY = { archive: 'on', here: true, next: { do: 'test_key' }, bar: { of: 0, parts: [part({ fresh: 0 })] }, key: { state: 'untested' } };
// The journal's own examples of its answer.
const EXAMPLES = [
  on({ bar: { of: 812 * GB, parts: [part({ fresh: 700 * GB, writing: 41 * GB })] }, waiting: waiting() }),
  EMPTY,
  on({ stars: 0, reason: { code: 'key_untested' }, next: { do: 'test_key' }, key: { state: 'untested' } }),
  on({ stars: 1, reason: { code: 'not_checked', place: 'p1' }, next: { do: 'plug_in', place: 'p1' }, bar: { of: 812 * GB, parts: [part({ there: false, fresh: 0, red: 812 * GB })] } }),
  on({ next: { do: 'unread_files', bundle: 'b7' }, waiting: waiting({ needs_you: 1 }, { why: 'unread_files' }) }),
];

function page({ search = '', answers = [] } = {}) {
  const title = { focused: 0, focus() { title.focused += 1; } };
  const events = { doc: {}, root: {}, global: {} };
  const clock = { now: 1_800_000_000_000 };
  const root = {
    innerHTML: '',
    contains: () => false,
    // A heading takes the keyboard only when its markup lets it.
    querySelector: (selector) => (selector === '.page-title' && /<h1 class="page-title" tabindex="-1">/.test(root.innerHTML) ? title : null),
    focus() {},
    ownerDocument: { documentElement: { style: { setProperty() {}, removeProperty() {} } } },
  };
  const document = { addEventListener() {}, getElementById: (id) => (id === 'archive-root' ? root : null), activeElement: null };
  const location = { search };
  const sandbox = {
    document, location, URLSearchParams, scrollTo() {},
    Date: class extends Date {
      constructor(...args) { super(...(args.length ? args : [clock.now])); }
      static now() { return clock.now; }
    },
  };
  const context = journalContext(sandbox);
  for (const file of ['journal_clock.js', 'date_format.js', 'convey_icons.js']) {
    vm.runInContext(fs.readFileSync(path.join(SHELL, file), 'utf8'), context, { filename: file });
  }
  context.window.AppServices = { escapeHtml: (value) => String(value).replaceAll('&', '&amp;').replaceAll('<', '&lt;').replaceAll('>', '&gt;').replaceAll('"', '&quot;') };
  context.window.SurfaceState = {
    loading: ({ text }) => `<div class="loading">${text}</div>`,
    error: ({ heading, retry }) => `<div class="error">${heading}${retry ? '<button class="surface-state-retry"></button>' : ''}</div>`,
    serverMessageFrom: () => '',
  };
  let view = null;
  context.window.SolViews = { register: (name, parts) => { view = { name, ...parts }; } };
  for (const file of ['stars.js', 'archive.js']) {
    vm.runInContext(fs.readFileSync(path.join(OWN, file), 'utf8'), context, { filename: file });
  }
  const asked = [];
  const said = [];
  const undo = [];
  const history = [];
  let tick = null;
  const ctx = {
    on(target, type, fn) { events[target === root ? 'root' : target === document ? 'doc' : 'global'][type] = fn; },
    bodyClass(name, shown) { ctx.pinned = shown; },
    title(text) { ctx.titled = text; },
    ready(state) { said.push(state); },
    onDispose(fn) { undo.push(fn); },
    visibleInterval(fn, ms) { tick = fn; ctx.every = ms; },
    history: { push(url, options) { history.push([url, options]); location.search = new URL(url, 'http://journal.test').search; } },
    async read(url, options) {
      asked.push([url, options]);
      const answer = answers.length > 1 ? answers.shift() : answers[0];
      if (answer instanceof Error) throw answer;
      return answer;
    },
  };
  const settle = () => new Promise((resolve) => setImmediate(resolve));
  return {
    title, view, ctx, root, asked, said, history, answers, clock, location,
    stars: context.window.SolArchiveStars,
    async open() { view.mount(ctx); await settle(); },
    async pass(ms) {
      for (let left = ms; left > 0; left -= ctx.every) {
        clock.now += ctx.every;
        tick();
        await settle();
      }
    },
    async click(matches) {
      const target = { closest: (selector) => (Object.keys(matches).some((one) => selector.includes(one)) ? { getAttribute: () => Object.values(matches)[0] } : null) };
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

  await test('every reason with each step it can have names what it is about', () => {
    const pairs = {
      key_untested: ['test_key'],
      key_overdue: ['test_key'],
      nowhere: ['wait', 'unread_files', 'plug_in_source', 'plug_in_place', 'make_room', 'missing_part', 'password', 'closed_folders', 'place_failing', 'source_changed', 'nothing_saved', 'failed'],
      place_locked: ['check_place', 'plug_in'],
      unreadable: ['see_files'],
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
    assert.strictEqual(at.asked.length, 1);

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

  await test('the front page counts what is in, not what is on its way', async () => {
    const shown = async (now) => {
      const at = page({ answers: [now] });
      await at.open();
      return at.root.innerHTML.split('archive-lede')[1];
    };
    const first = (needs) => on({ stars: undefined, bundles: 1, reason: undefined, next: { do: 'wait' }, waiting: waiting({ needs_you: needs }, { why: needs ? 'password' : 'on_its_way' }) });
    assert.strictEqual(await shown(on({ bundles: 3 })), await shown(on({ bundles: 4, waiting: waiting() })));
    assert.ok(/<h2>/.test(await shown(first(0))));
    assert.notStrictEqual(await shown(first(0)), await shown(first(1)));
    assert.strictEqual(await shown(first(1)), await shown(EMPTY));
  });

  await test('the empty archive never says to test "it" before naming the key', () => {
    const named = words(EMPTY)[1];
    assert.ok(/recovery key/.test(named), named);
    assert.ok(/recovery key/.test(words({ ...EMPTY, here: false })[1]));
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

  await test('off: what it is for, no stars, nothing pinned and no button to nowhere', async () => {
    const at = page({ answers: [OFF] });
    await at.open();
    assert.ok(!/archive-strip|archive-stars|<button/.test(at.root.innerHTML));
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
    let draws = 0;
    let html = alone.root.innerHTML;
    Object.defineProperty(alone.root, 'innerHTML', { get: () => html, set(next) { html = next; draws += 1; } });
    await alone.pass(12_000);
    assert.strictEqual(alone.asked.length, 2);
    assert.strictEqual(draws, 0);
    alone.answers[0] = on();
    await alone.pass(10_000);
    assert.ok(/archive-strip/.test(html));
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

  await test('it reads often only while something moves', async () => {
    const still = page({ answers: [on({ waiting: waiting({ needs_you: 1 }, { why: 'plug_in_source' }) })] });
    await still.open();
    await still.pass(28_000);
    assert.strictEqual(still.asked.length, 1);
    await still.pass(2_000);
    assert.strictEqual(still.asked.length, 2);
    const moving = page({ answers: [EXAMPLES[0]] });
    await moving.open();
    await moving.pass(10_000);
    assert.strictEqual(moving.asked.length, 6);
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

  console.log(`DOM CASES: ${cases} passed`);
})().catch((error) => {
  console.error(error);
  process.exit(1);
});
