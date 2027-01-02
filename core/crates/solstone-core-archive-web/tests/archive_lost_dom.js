// SPDX-License-Identifier: AGPL-3.0-only
// Copyright (c) 2026 sol pbc

// A drive that's lost or broken, and turning the archive off, as part of the
// whole view.
const assert = require('assert');
const { test, passed, refuse, open, row, listed, later, B3, NOW, GB } = require('./archive_page.js');

const P1 = { id: 'p1', name: 'blue drive', kind: 'external', there: true, holds: 189, lacks: 0, size: 8000 * GB, free: 2000 * GB, checked: '2026-12-21', found: {} };
const LOST = { id: 'p1', name: 'blue drive', kind: 'external', there: false, state: 'lost', since: '2027-01-01T09:00:00Z', holds: 189, lacks: 0, found: {} };
const GREY = { id: 'p2', name: 'grey drive', kind: 'external', there: true, holds: 1, lacks: 0, found: {} };
const gone = (n, over = {}) => row(n, { state: 'lost', stars: 0, place: 'p1', source: `SOURCE ${n}`, ...over });
const REASON = { code: 'lost_drive', place: 'p1', place_name: 'blue drive', count: 3, bytes: 324 * GB, bundle: 'b1', name: 'old ThinkPad' };
const without = { ...NOW, stars: 0, reason: REASON, next: { do: 'add_drive' }, bar: { of: 324 * GB, parts: [] } };
const withGrey = { ...without, next: { do: 'bring_in_again', bundle: 'b1' }, bar: { of: 324 * GB, parts: [{ place: 'p2', name: 'grey drive', kind: 'external', there: true }] } };
const ENDS = '2027-01-08T12:00:00Z';
const REMOVE = { frees: 0, places: [], erased_at: ENDS, imports_stay: 0 };
const LIST = '/app/archive/?page=lost';

(async () => {
  const ROWS = [gone(1, { name: 'old ThinkPad', bytes: 212 * GB, files: 118364 }), gone(2, { name: 'google, march 2024', from: 'files', service: 'google_takeout', bytes: 96 * GB }), gone(3, { name: 'house papers', from: 'folder', bytes: 16 * GB, files: 4210 })];
  const on = (search, journal = {}) => {
    const rows = journal.rows || (() => ROWS);
    return open(search, {
      now: withGrey, bundles: listed(rows, journal.unknown ? { no_record: journal.unknown } : {}), shared: { bundles: [], pairs: [] }, out: { out: [] }, drives: { drives: [] }, places: { places: [GREY, LOST] },
      'places/p1': LOST, 'bundles/b1/remove': REMOVE, 'bundles/b2/remove': REMOVE, 'bundles/b3/remove': REMOVE,
      'bundles/b1': { ...ROWS[0], places: [{ place: 'p1', name: 'blue drive', state: 'lost', since: LOST.since }] }, ...journal,
    }).mount();
  };
  const B1 = { ...ROWS[0], places: [{ place: 'p1', name: 'blue drive', state: 'lost', since: LOST.since }] };
  const acts = (at, name = 'lost') => at.all(`button[data-${name}]`).map((el) => el.getAttribute(`data-${name}`));
  const links = (at) => at.all('a').map((el) => el.getAttribute('href'));
  const main = (at) => at.all('.archive-page .archive-button--main').map((el) => el.getAttribute('data-lost') || el.getAttribute('data-off') || el.getAttribute('data-setup') || el.getAttribute('data-drive') || el.getAttribute('data-bring') || el.getAttribute('href'));
  const has = (at, words) => assert.ok(at.text().includes(words), `"${words}" isn't in: ${at.text()}`);
  const hasnt = (at, words) => assert.ok(!at.text().includes(words), `"${words}" is in: ${at.text()}`);
  const posts = (at) => at.sent.map(([name]) => name).filter((name) => name.startsWith('POST'));
  const line = (at, n) => at.all('.archive-rows--lost li')[n].textContent.replace(/\s+/g, ' ').trim();

  // ── is it lost? ──
  await test('it\'s asked before it\'s said, and what counts is said first', async () => {
    const at = await on('?place=p1', { now: NOW, 'places/p1': { ...P1, there: false } });
    await at.press('button[data-drive="lost"]');
    has(at, 'is "blue drive" lost or broken?');
    has(at, 'it stops counting right away. the archive has no other copy, so there are no stars for now.');
    has(at, 'it lists the 189 bundles that were only there');
    hasnt(at, "it's plugged in right now");
    assert.deepStrictEqual(main(at), ['lost_no']);
    assert.ok(at.all('.archive-card b').length === 3 && !at.text().includes('\ue000'));
    assert.strictEqual(at.doc.activeElement, at.one('.page-title'));
    await at.press('button[data-drive="lost_no"]');
    assert.ok(at.all('button[data-drive="lost"]').length === 1 && !posts(at).length);
  });

  await test('while it\'s plugged in, the way to take things out first is there', async () => {
    const at = await on('?place=p1', { now: NOW, 'places/p1': P1 });
    await at.press('button[data-drive="lost"]');
    has(at, "it's plugged in right now");
    assert.ok(links(at).includes('/app/archive/?page=out&all=1'));
  });

  await test('said, it leads to what was only there. Not heard, nobody claims it', async () => {
    const at = await on('?place=p1', { now: NOW, 'places/p1': P1, 'POST places/p1/lost': {} });
    await at.press('button[data-drive="lost"]');
    await at.press('button[data-drive="lost_yes"]');
    assert.deepStrictEqual(posts(at), ['POST places/p1/lost']);
    assert.ok(at.url === LIST);
    const unheard = await on('?place=p1', { now: NOW, 'places/p1': P1, 'POST places/p1/lost': new Error('no answer') });
    await unheard.press('button[data-drive="lost"]');
    await unheard.press('button[data-drive="lost_yes"]');
    assert.ok(unheard.says('bundle.unsent') && unheard.all('button[data-drive="lost_yes"]').length === 1);
  });

  await test('only a drive with nothing at all on it has nothing to bring in again, and only whole ones are counted', async () => {
    const asked = async (given) => {
      const at = await on('?place=p1', { now: NOW, 'places/p1': { ...P1, ...given } });
      await at.press('button[data-drive="lost"]');
      return at;
    };
    const none = await asked({ holds: 0, lacks: 0 });
    has(none, 'no whole bundle was on it yet.');
    hasnt(none, 'it lists');
    // A failing drive has less of each, and then there's no number for it.
    for (const given of [{ holds: 0, lacks: 1 }, { holds: 189, lacks: 2 }]) {
      const some = await asked(given);
      has(some, 'it lists what was only there, so you can bring in the originals again.');
      hasnt(some, 'no whole bundle');
    }
    has(await asked({ holds: 189, lacks: 0 }), 'it lists the 189 bundles that were only there');
  });

  // ── what was only there ──
  await test('without a drive, another one comes first and nothing else is offered', async () => {
    const at = await on('?page=lost', { now: without, places: { places: [LOST] } });
    has(at, 'what was only on "blue drive"');
    has(at, '3 bundles, 324 GB, have no copy in the archive now.');
    assert.ok(links(at).includes('/app/archive/?page=setup') && links(at).includes('/app/archive/?place=p1'));
    assert.ok(!links(at).some((url) => url.includes('again=') || url.includes('bundle=') || url.includes('all=')));
    assert.strictEqual(line(at, 0), 'old ThinkPad 212 GB, 118,364 files. it came from the drive "SOURCE 1".'.replace('ThinkPad ', 'ThinkPad'));
    has(at, 'it came from an export.');
    has(at, 'it came from the folder "SOURCE 3".');
    assert.deepStrictEqual(at.reads('bundles')[0], { state: 'lost', sort: 'size', limit: '40' });
  });

  await test('with another drive, each can be brought in again, and only the first stands out', async () => {
    const at = await on('?page=lost');
    has(at, '"grey drive" is ready.');
    for (const n of [1, 2, 3]) assert.ok(links(at).includes(`/app/archive/?page=bring&again=b${n}`) && links(at).includes(`${LIST}&bundle=b${n}`));
    assert.deepStrictEqual(main(at), ['/app/archive/?page=bring&again=b1']);
    assert.ok(links(at).includes(`${LIST}&all=1`));
    has(at, "searching still finds their names and text, but the files aren't here.");
  });

  await test('one on its way says how far it is, and one that needs the owner isn\'t just on its way', async () => {
    const rows = [{ ...ROWS[0], again: 'n1' }, { ...ROWS[1], again: 'n2' }, ROWS[2], row(8, { id: 'n1', state: 'saving', bytes: 200 * GB }), row(9, { id: 'n2', state: 'reading', needs_you: 'password' })];
    const at = await on('?page=lost', { rows: () => rows, 'bundles/n1': { ...rows[3], saving: { place: 'p2', done: { bytes: 31 * GB, files: 9 }, of: { bytes: 200 * GB, files: 90 } } } });
    assert.ok(line(at, 0).endsWith("it's on its way in again. 31 GB of 200 GB so far."));
    assert.ok(line(at, 1).includes("it's on its way in again, and it needs you."));
    assert.ok(links(at).includes('/app/archive/?bundle=n2'));
    assert.ok(!links(at).includes(`${LIST}&bundle=b1`) && !links(at).includes(`${LIST}&all=1`), 'there is only one other');
  });

  await test('in again, it says what the new one lacks, and never that it\'s all there when nobody knows', async () => {
    const rows = [1, 2, 3].map((n) => ({ ...ROWS[n - 1], again: `n${n}` }));
    const slow = later();
    const at = await on('?page=lost', { rows: () => rows, 'bundles/b1/remove': () => slow.promise, 'bundles/b2/remove': { ...REMOVE, again: 'n2', not_in_it: 0 }, 'bundles/b3/remove': { ...REMOVE, again: 'n3', cannot_compare: true } });
    assert.ok(line(at, 0).includes('your journal is comparing the two.') && at.reads('bundles/b2/remove').length === 0);
    slow.done({ ...REMOVE, again: 'n1', not_in_it: 63 });
    await at.settle();
    await at.settle();
    assert.ok(line(at, 0).includes("63 files from the lost one aren't in the new one."));
    assert.ok(links(at).includes(`${LIST}&bundle=b1&files=1`));
    assert.ok(line(at, 1).includes('the new one has every file of the lost one.'));
    assert.ok(line(at, 2).includes("your journal can't tell if the new one has every file") && !line(at, 2).includes('the new one has every file of the lost one.'));
    assert.ok(links(at).includes('/app/archive/?bundle=n1') && !links(at).some((url) => url.includes('again=')));
    has(at, 'missing files may have been changed');
    await at.pass(31_000);
    assert.strictEqual(at.reads('bundles/b1/remove').length, 1, 'the count is asked for once');
  });

  await test('one that is saved and not whole on a drive yet is still on its way', async () => {
    const at = await on('?page=lost', { rows: () => [{ ...ROWS[0], again: 'n1' }] });
    assert.ok(line(at, 0).endsWith("it's on its way in again."));
    await at.pass(6_100);
    assert.ok(at.reads('bundles/b1/remove').length > 1);
  });

  await test('one with a damaged record is there too, and a long list opens further', async () => {
    const many = Array.from({ length: 90 }, (_, n) => gone(n + 10));
    const at = await on('?page=lost', { rows: () => many, unknown: [{ id: 'x1', name: 'phone', state: 'damaged', lost: true, place: 'p1' }, { id: 'x2', name: 'tax papers', state: 'damaged' }] });
    assert.strictEqual(at.all('.archive-rows--lost li').length, 41);
    has(at, "your journal's own record of it is damaged");
    hasnt(at, 'tax papers');
    assert.ok(links(at).includes('/app/archive/?page=bring&again=x1'));
    await at.press('[data-archive-more]');
    assert.strictEqual(at.all('.archive-rows--lost li').length, 81);
  });

  await test('two lost drives are never called by the name of one', async () => {
    const at = await on('?page=lost', { places: { places: [GREY, LOST, { ...LOST, id: 'p0', name: 'old one' }] } });
    has(at, 'what was only on lost or broken drives');
    // With one in use, each leads to its own page. To pick it would call the one in use lost.
    assert.deepStrictEqual(links(at).filter((url) => /page=setup|place=/.test(url)), ['/app/archive/?place=p1', '/app/archive/?place=p0']);
    has(at, 'i found "old one"');
    const none = await on('?page=lost', { now: without, places: { places: [LOST, { ...LOST, id: 'p0', name: 'old one' }] } });
    assert.ok(links(none).includes('/app/archive/?page=setup') && !links(none).some((url) => url.includes('place=')));
  });

  await test('nothing was lost with it: then only a drive is missing', async () => {
    const at = await on('?page=lost', { rows: () => [], now: { ...without, reason: { ...REASON, count: 0, bundle: undefined } }, places: { places: [LOST] } });
    has(at, 'nothing to bring in again');
    assert.deepStrictEqual(main(at), ['/app/archive/?page=setup']);
    const failed = await on('?page=lost', { places: new Error('no') });
    assert.ok(failed.says('lost.failed') && acts(failed).includes('again'));
  });

  // ── removing ──
  await test('removing one says that it was the only copy, and keeping it is what stands out', async () => {
    let b1 = B1;
    const at = await on(`${LIST.slice(13)}&bundle=b1`, { 'bundles/b1': () => b1, 'POST bundles/b1/remove': () => { b1 = { ...B1, removing: true }; return {}; } });
    has(at, 'remove "old ThinkPad" from the archive?');
    has(at, 'its only copy in the archive was on "blue drive".');
    has(at, "the trash doesn't have the files.");
    hasnt(at, "it's plugged in right now");
    assert.deepStrictEqual(main(at), [LIST]);
    await at.press('button[data-lost="yes"]');
    assert.deepStrictEqual(posts(at), ['POST bundles/b1/remove']);
    // Until the journal has done it, it was only asked for.
    assert.ok(at.says('remove.moving') && !at.says('remove.done.title', [['bundle', 'old ThinkPad']]) && !acts(at).length);
    await at.pass(4100);
    assert.ok(at.says('remove.moving'));
    b1 = refuse('no_such_bundle', 404);
    await at.pass(2100);
    assert.ok(at.says('remove.done.title', [['bundle', 'old ThinkPad']]));
    // The trash has the entry and not the files, before the press and after it.
    has(at, "until fri jan 8 '27 you can put the lost bundle back in the list from the trash. the trash doesn't have the files.");
    assert.ok(at.all('a').some((el) => el.getAttribute('href') === '/app/settings/#trash'));
  });

  await test('one that couldn\'t be removed is still there, with the reason, and can be tried again', async () => {
    let b1 = B1;
    const at = await on('?page=lost&bundle=b1', { 'bundles/b1': () => b1, 'POST bundles/b1/remove': () => { b1 = { ...B1, removing: true }; return {}; } });
    await at.press('button[data-lost="yes"]');
    await at.link(at.words('lost.back'));
    await at.pass(5100);
    assert.ok(line(at, 0).includes(at.words('lost.going')), line(at, 0));
    b1 = { ...B1, last: { ask: 'remove', code: 'zzz_code', at: ENDS } };
    await at.pass(5100);
    assert.ok(!line(at, 0).includes('on its way to the trash') && links(at).includes(`${LIST}&bundle=b1`), line(at, 0));
    const again = await on('?page=lost&bundle=b1', { 'bundles/b1': b1 });
    assert.ok(again.says('bundle.last.remove') && acts(again).includes('yes') && !again.says('remove.done.title', [['bundle', 'old ThinkPad']]));
    has(again, 'zzz_code');
    hasnt(await on('?page=lost&bundle=b1', { 'bundles/b1': { ...B1, last: { ask: 'check', code: 'zzz_code', at: ENDS } } }), 'zzz_code');
    // Seen on its own page first, the list has it right at once.
    b1 = B1;
    const seen = await on('?page=lost&bundle=b1', { 'bundles/b1': () => b1, 'POST bundles/b1/remove': () => { b1 = { ...B1, removing: true }; return {}; } });
    await seen.press('button[data-lost="yes"]');
    b1 = { ...B1, last: { ask: 'remove', code: 'zzz_code', at: ENDS } };
    await seen.pass(2100);
    has(seen, 'zzz_code');
    b1 = new Error('no answer');
    await seen.press(seen.all('a').find((el) => el.getAttribute('href') === LIST));
    assert.ok(!line(seen, 0).includes(seen.words('lost.going')), line(seen, 0));
    // Asked for on another device, and gone before this page could look.
    let other = { ...B1, removing: true };
    const moving = await on('?page=lost&bundle=b1', { 'bundles/b1': () => other });
    assert.ok(moving.says('remove.moving'));
    other = refuse('no_such_bundle', 404);
    await moving.pass(2100);
    assert.ok(moving.says('remove.done.title', [['bundle', 'old ThinkPad']]) && moving.says('remove.trash.go') && !moving.says('remove.done.undated'));
    // Never there isn't the same as in the trash.
    const never = await on('?page=lost&bundle=b1', { 'bundles/b1': refuse('no_such_bundle', 404) });
    assert.ok(never.says('bundle.gone.title') && !never.says('remove.trash.go'));
  });

  await test('what somebody else asked for meanwhile, and a slow answer, don\'t leave the page behind', async () => {
    let b1 = B1;
    const at = await on('?page=lost&bundle=b1', { 'bundles/b1': () => b1, 'POST bundles/b1/remove': {} });
    b1 = { ...B1, removing: true };
    await at.press('button[data-lost="yes"]');
    assert.ok(at.says('remove.moving') && !posts(at).length, 'it was asked for on another device');
    b1 = { ...B1, last: { ask: 'remove', code: 'zzz_code', at: ENDS } };
    await at.pass(2100);
    has(at, 'zzz_code');
    assert.ok(acts(at).includes('yes'));
    const held = later();
    let now = B1;
    const slow = await on('?page=lost&bundle=b1', { 'bundles/b1': () => now, 'POST bundles/b1/remove': () => held.promise });
    await slow.press('button[data-lost="yes"]');
    const before = slow.reads('bundles/b1').length;
    await slow.pass(40_000);
    assert.strictEqual(slow.reads('bundles/b1').length, before, 'what is read before it was answered says nothing about it');
    assert.ok(slow.says('remove.moving') && !acts(slow).length);
    now = { ...B1, removing: true };
    held.done({});
    await slow.settle();
    assert.ok(slow.says('remove.moving.line') && !acts(slow).length);
  });

  await test('without an answer it isn\'t said to be gone, and it\'s found out', async () => {
    let b1 = B1;
    const at = await on('?page=lost&bundle=b1', { 'bundles/b1': () => b1, 'POST bundles/b1/remove': () => { b1 = refuse('no_such_bundle', 404); return new Error('no answer'); } });
    await at.press('button[data-lost="yes"]');
    assert.ok(at.says('remove.done.title', [['bundle', 'old ThinkPad']]));
    const not = await on('?page=lost&bundle=b1', { 'POST bundles/b1/remove': new Error('no answer') });
    await not.press('button[data-lost="yes"]');
    assert.ok(not.says('bundle.unsent') && acts(not).includes('yes'));
  });

  await test('what they weren\'t told before they said yes is said first', async () => {
    const drives = { drives: [{ drive: 1, name: 'blue drive', already: 'p1' }] };
    for (const page of ['bundle=b1', 'all=1']) {
      let there = { drives: [] };
      const at = await on(`?page=lost&${page}`, { drives: () => there, 'POST bundles/b1/remove': {}, 'POST bundles/b2/remove': {}, 'POST bundles/b3/remove': {} });
      hasnt(at, "it's plugged in right now");
      there = drives;
      await at.press('button[data-lost="yes"]');
      has(at, "it's plugged in right now");
      assert.ok(!posts(at).length && acts(at).includes('yes'), page);
      await at.press('button[data-lost="yes"]');
      assert.ok(posts(at).length > 0, page);
      const mute = await on(`?page=lost&${page}`, { drives: new Error('no answer') });
      assert.ok(mute.says('lost.failed') && !acts(mute).includes('yes'), 'nobody knows if it can be read');
    }
    let leaving = { ...REMOVE, again: 'n1', not_in_it: 0 };
    const at = await on('?page=lost&bundle=b1', { 'bundles/b1': { ...B1, again: 'n1' }, 'bundles/b1/remove': () => leaving, 'POST bundles/b1/remove': {} });
    leaving = { ...leaving, not_in_it: 63 };
    await at.press('button[data-lost="yes"]');
    has(at, '63 files were only in the lost one.');
    assert.ok(!posts(at).length);
  });

  await test('the new one and what it lacks are said before the old one goes', async () => {
    const one = (more) => on('?page=lost&bundle=b1', { 'bundles/b1': { ...ROWS[0], again: 'n1', places: [{ place: 'p1', name: 'blue drive', state: 'lost' }] }, 'bundles/b1/remove': { ...REMOVE, ...more } });
    const some = await one({ again: 'n1', not_in_it: 63 });
    has(some, 'remove the lost "old ThinkPad"?');
    has(some, 'the new one stays. 63 files were only in the lost one.');
    const none = await one({ again: 'n1', not_in_it: 0 });
    has(none, 'it has every file of the lost one.');
    for (const more of [{ cannot_compare: true }, { cannot_compare: true, not_in_it: 0 }, {}]) {
      const unknown = await one({ again: 'n1', ...more });
      has(unknown, "your journal can't tell if it has every file");
    }
    const way = await one({});
    has(way, 'a new one is on its way in');
    assert.ok(!acts(way).length);
  });

  await test('what can still be read is offered first, and only when it says something', async () => {
    const drives = { drives: [{ drive: 1, name: 'blue drive', already: 'p1' }] };
    const at = await on('?page=lost&bundle=b1', { drives });
    has(at, "it's plugged in right now");
    assert.ok(links(at).includes('/app/archive/?page=out&lost=p1') && acts(at).includes('yes'));
    const whole = await on('?page=lost&bundle=b1', { drives, 'bundles/b1': { ...ROWS[0], again: 'n1', places: [{ place: 'p1', state: 'lost' }] }, 'bundles/b1/remove': { ...REMOVE, again: 'n1', not_in_it: 0 } });
    hasnt(whole, "it's plugged in right now");
    const unsure = await on('?page=lost&bundle=b1', { drives, 'bundles/b1': { ...ROWS[0], again: 'n1', places: [{ place: 'p1', state: 'lost' }] }, 'bundles/b1/remove': { ...REMOVE, again: 'n1', cannot_compare: true } });
    has(unsure, "it's plugged in right now");
    const other = await on('?page=lost&bundle=b1', { drives: { drives: [{ drive: 1, name: 'blue drive', already: 'p2' }] } });
    hasnt(other, "it's plugged in right now");
  });

  const TAKING = { id: 'o1', what: 'lost', place: 'p1', name: 'archive', state: 'waits', to: { path: '/x', folder: 'x' }, done: {}, of: {}, missing: {}, not_in: [] };
  await test('everything that was asked for before the drive was lost can still need it', async () => {
    const all = { ...TAKING, what: 'everything', place: undefined, state: 'working' };
    for (const page of ['bundle=b1', 'all=1']) {
      for (const since of ['2027-01-01T08:00:00Z', LOST.since, undefined]) {
        const at = await on(`?page=lost&${page}`, { out: { out: [{ ...all, since }] } });
        assert.ok(at.says('remove.out.title') && !acts(at).length, `${page} ${since}`);
      }
      const after = await on(`?page=lost&${page}`, { out: { out: [{ ...all, since: '2027-01-01T09:30:00Z' }] } });
      assert.deepStrictEqual(acts(after), ['yes'], 'what was only on the lost drive was never in it');
      const over = await on(`?page=lost&${page}`, { out: { out: [{ ...all, state: 'done' }] } });
      assert.deepStrictEqual(acts(over), ['yes']);
    }
    const unsaid = await on('?page=lost&all=1', { rows: () => ROWS.map(({ place, ...row_ }) => row_), out: { out: [{ ...all, since: '2027-01-01T09:30:00Z' }] } });
    assert.ok(unsaid.says('remove.out.title'), 'nobody knows which drive they were on');
  });

  await test('nothing that is still coming out of the lost drive can be removed, also when that began just now', async () => {
    for (const out of [TAKING, { ...TAKING, what: 'bundle', bundle: 'b1', place: undefined }]) {
      for (const page of ['bundle=b1', 'all=1']) {
        const at = await on(`?page=lost&${page}`, { out: { out: [out] } });
        assert.ok(at.says('remove.out.title') && !acts(at).length, page);
        assert.ok(links(at).includes('/app/archive/?out=o1'));
      }
    }
    const unsaid = await on('?page=lost&all=1', { rows: () => ROWS.map(({ place, ...row_ }) => row_), out: { out: [TAKING] } });
    assert.ok(unsaid.says('remove.out.title') && !acts(unsaid).length);
    const over = await on('?page=lost&bundle=b1', { out: { out: [{ ...TAKING, state: 'done' }] } });
    assert.deepStrictEqual(acts(over), ['yes']);
    for (const page of ['bundle=b1', 'all=1']) {
      let out = [];
      const at = await on(`?page=lost&${page}`, { out: () => ({ out }), 'POST bundles/b1/remove': {} });
      out = [TAKING];
      await at.press('button[data-lost="yes"]');
      assert.ok(at.says('remove.out.title') && !posts(at).length, page);
    }
  });

  await test('nothing is removed when the journal doesn\'t answer right before', async () => {
    for (const page of ['bundle=b1', 'all=1']) {
      let down = false;
      const at = await on(`?page=lost&${page}`, { out: () => { if (down) throw new Error('no answer'); return { out: [] }; }, 'POST bundles/b1/remove': {}, 'POST bundles/b2/remove': {}, 'POST bundles/b3/remove': {} });
      down = true;
      await at.press('button[data-lost="yes"]');
      assert.ok(!posts(at).length && at.says('lost.failed') && acts(at).includes('yes'), page);
      down = false;
      await at.press('button[data-lost="yes"]');
      assert.strictEqual(posts(at).length, page === 'all=1' ? 3 : 1);
    }
  });

  await test('one that isn\'t lost is never removed here', async () => {
    const at = await on('?page=lost&bundle=b3', { 'bundles/b3': B3, 'bundles/b3/remove': { ...REMOVE, frees: GB, places: ['p2'] } });
    assert.ok(at.says('lost.remove.not') && !acts(at).length);
  });

  // ── all the others ──
  await test('all the others are all of them, without the ones that are coming in again', async () => {
    let rows = [...Array.from({ length: 1100 }, (_, n) => gone(n + 10)), gone(5, { name: 'google, march 2024', again: 'n5' })];
    const removed = [];
    const at = await on('?page=lost&all=1', { rows: () => rows, 'bundles/b10/remove': REMOVE, 'bundles/b11/remove': REMOVE });
    has(at, 'remove the other 1,100 lost bundles?');
    has(at, '"google, march 2024" isn\'t one of them, because you\'ve started bringing it in again.');
    assert.deepStrictEqual(main(at), [LIST]);
    for (const one of rows) at.journal[`POST bundles/${one.id}/remove`] = () => { removed.push(one.id); return {}; };
    rows = [{ ...rows[0], again: 'n9' }, ...rows.slice(1), gone(2000)];
    await at.press('button[data-lost="yes"]');
    await at.pass(60_000);
    assert.ok(removed.length === 1099 && !['b10', 'b5', 'b2000'].some((id) => removed.includes(id)), String(removed.length));
    has(at, '1,099 bundles are going to the trash');
  });

  await test('they go one after another, and a failure says how many went', async () => {
    const slow = later();
    let down = true;
    const at = await on('?page=lost&all=1', { 'POST bundles/b1/remove': {}, 'POST bundles/b2/remove': () => slow.promise.then(() => { if (down) throw new Error('no answer'); return {}; }), 'POST bundles/b3/remove': {} });
    has(at, 'remove all 3 lost bundles?');
    await at.press('button[data-lost="yes"]');
    has(at, '1 of 3 so far. keep this page open');
    assert.deepStrictEqual(posts(at), ['POST bundles/b1/remove', 'POST bundles/b2/remove']);
    slow.done();
    await at.settle();
    has(at, 'going to the trash: 1 of 3');
    const { out } = at.journal;
    at.journal.out = new Error('no answer');
    await at.press('button[data-lost="yes"]');
    assert.ok(at.says('lost.failed') && at.says('lost.rest.cut'), 'the press is answered');
    at.journal.out = out;
    down = false;
    await at.press('button[data-lost="yes"]');
    has(at, '3 bundles are going to the trash');
    assert.strictEqual(posts(at).filter((name) => name.includes('b1/')).length, 1);
  });

  // ── which files ──
  await test('the files only the lost one had are listed by folder', async () => {
    const at = await on('?page=lost&bundle=b1&files=1', { 'bundles/b1/not_in_it': (given) => (given.in ? { folders: [], files: ['photos/2019/a.jpg'] } : { folders: [{ in: 'photos', files: 62 }], files: ['notes.txt'] }) });
    has(at, 'these were in the lost "old ThinkPad", and they aren\'t in the new one.');
    has(at, 'notes.txt');
    await at.link('photos');
    assert.strictEqual(at.url, `${LIST}&bundle=b1&files=1&in=photos`);
    has(at, 'a.jpg');
  });

  // ── it turned up ──
  await test('it turned up only when the journal knows it, and what to do depends on the other drive', async () => {
    const known = { drives: [{ drive: 1, name: 'blue drive', already: 'p1' }] };
    const away = await on('?place=p1', { 'places/p1': { ...LOST, there: true } });
    hasnt(away, 'turned up');
    assert.ok(!acts(away, 'drive').includes('lost'));
    const other = await on('?place=p1', { drives: known });
    has(other, '"blue drive" is plugged in');
    has(other, 'the archive uses "grey drive", and it can only use one drive for now.');
    assert.ok(links(other).includes('/app/archive/?page=out&lost=p1') && !links(other).includes('/app/archive/?page=setup'));
    const alone = await on('?place=p1', { now: without, drives: known, places: { places: [LOST] } });
    assert.ok(links(alone).includes('/app/archive/?page=setup') && !links(alone).includes('/app/archive/?page=out&lost=p1'));
  });

  await test('read again from its first file, it says what that is for', async () => {
    const now = { ...NOW, stars: 0, reason: { code: 'not_checked', place: 'p1' }, next: { do: 'wait' }, bar: { of: GB, parts: [{ ...NOW.bar.parts[0], checked: undefined }] } };
    const at = await on('?place=p1', { now, 'places/p1': { ...P1, checked: undefined, check: { state: 'running', done: 720 * GB, of: 6000 * GB } } });
    has(at, 'your journal is reading back everything the archive has on "blue drive". leave it plugged in.');
    has(at, '720 GB of 6.0 TB so far. it counts again once everything on it could be read back.');
    assert.ok(!acts(at, 'drive').includes('stop'));
    // One that's only overdue was never lost, and its check can be stopped.
    const late = await on('?place=p1', { now: { ...now, bar: { of: GB, parts: [{ ...NOW.bar.parts[0], checked: '2025-10-01' }] } }, 'places/p1': { ...P1, checked: '2025-10-01', check: { state: 'running', done: 720 * GB, of: 6000 * GB } } });
    hasnt(late, 'it counts again once');
    hasnt(late, 'your journal is reading back everything the archive has on "blue drive"');
    assert.ok(acts(late, 'drive').includes('stop'));
    // A new one that nobody has checked yet wasn't either.
    const fresh = await on('?place=p1', { 'places/p1': { ...P1, checked: undefined, check: { state: 'running', done: 720 * GB, of: 6000 * GB } } });
    hasnt(fresh, 'it counts again once');
    assert.ok(acts(fresh, 'drive').includes('stop'));
  });

  // ── the stars ──
  await test('the stars say what is lost, and each step leads where it is done', async () => {
    const strip = async (now) => { const at = await on('', { now }); return [at.text('.archive-strip-words'), at.one('[data-archive-to]').getAttribute('href'), at]; };
    const [words, to, at] = await strip(without);
    assert.strictEqual(words, '3 bundles were only on "blue drive", and it doesn\'t count anymore. add another drive.');
    assert.strictEqual(to, LIST);
    assert.ok(at.all('.archive-bar-place').length === 1 && !at.all('.archive-bar-place i').length, 'an empty bar, and never a full one');
    assert.deepStrictEqual((await strip({ ...without, reason: { ...REASON, count: 0 } })).slice(0, 2), ['"blue drive" doesn\'t count anymore. add another drive.', '/app/archive/?page=setup']);
    assert.deepStrictEqual((await strip(withGrey)).slice(0, 2), ['3 bundles were only on "blue drive", and it doesn\'t count anymore. bring "old ThinkPad" in again.', LIST]);
    assert.deepStrictEqual((await strip({ ...withGrey, next: { do: 'remove_lost', bundle: 'b1' } })).slice(0, 2), ['"old ThinkPad" is in the archive again. look through it, then remove the lost one.', LIST]);
    assert.deepStrictEqual((await strip({ ...withGrey, next: { do: 'wait' } })).slice(0, 2), ['3 bundles were only on "blue drive", and it doesn\'t count anymore. they\'re on their way in again.', LIST]);
    assert.ok((await strip({ ...withGrey, reason: { ...REASON, place_name: undefined } }))[0].startsWith('3 bundles were only on lost or broken drives.'));
  });

  await test('the list and its own page say that a bundle is lost, and it can still be looked through', async () => {
    const list = await on('');
    assert.ok(list.says('list.lost'));
    const at = await on('?bundle=b1');
    has(at, 'the archive has no copy of it now');
    assert.ok(links(at).includes(LIST) && links(at).includes('/app/archive/?bundle=b1&in='));
    assert.ok(!at.all('[data-bundle="remove"]').length && !links(at).some((url) => url.includes('page=out')));
  });

  // ── bringing it in again ──
  const SOURCE = { drives: [{ drive: 'd7', name: 'THINKPAD', kind: 'external', size: 500 * GB, used: 212 * GB, free: 9 }] };
  const FOUND = { name: 'THINKPAD', files: 9, bytes: GB, missing: [], parts: [], room: { free: 900 * GB, fits: true, there: true } };
  await test('what is brought in again says what it\'s for, under the name it had', async () => {
    const at = await on('?page=bring&again=b1', { drives: SOURCE, 'POST look': FOUND, 'POST bundles': { id: 'n1' }, 'bundles/n1': { ...B3, id: 'n1' } });
    has(at, 'bring "old ThinkPad" in again');
    await at.press('[data-bring-drive="d7"]');
    assert.strictEqual(at.one('#archive-bring-name').value, 'old ThinkPad');
    await at.press('[data-bring="send"]');
    assert.deepStrictEqual(at.sent.find(([name]) => name === 'POST bundles')[1], { drive: 'd7', name: 'old ThinkPad', instead_of: ['b1'] });
    assert.ok(at.url.endsWith('?bundle=n1'));
  });

  await test('what it\'s for isn\'t forgotten on the way through the folders', async () => {
    const at = await on('?page=bring&again=b1', { drives: SOURCE, browse: { hidden: 0, entries: [{ name: 'photos', path: '/x/photos', what: 'folder' }] } });
    await at.press('[data-bring="browse"]');
    assert.strictEqual(at.url, '/app/archive/?page=bring&again=b1');
    await at.press('[data-bring="up"]');
    assert.ok(at.url === '/app/archive/?page=bring&again=b1' && at.says('bring.for'));
  });

  await test('one that is in already can stand in for it', async () => {
    const at = await on('?page=bring&again=b1', { drives: SOURCE, 'POST look': { ...FOUND, already: 'b9' }, 'POST bundles': { id: 'b9' }, 'bundles/b9': { ...B3, id: 'b9' } });
    await at.press('[data-bring-drive="d7"]');
    assert.ok(at.says('bring.already') && at.says('bring.same.what') && !at.says('bring.already.rest'), at.text());
    await at.press('[data-bring="same"]');
    const [, sent] = at.sent.find(([name]) => name === 'POST bundles');
    assert.ok(sent.instead_of[0] === 'b1' && !('same' in sent) && !('again' in sent));
  });

  await test('what was taken out of a lost drive is brought in for all that are in it', async () => {
    const out = { out: [{ ...TAKING, state: 'done', name: 'archive 2027-01-01', to: { path: '/media/ada/studio', folder: 'studio' }, instead_of: ['b1', 'b2'] }] };
    const at = await on('?page=bring&taken=o1', { out, 'POST look': { ...FOUND, name: 'archive 2027-01-01' }, 'POST bundles': { id: 'n1' }, 'bundles/n1': { ...B3, id: 'n1' } });
    assert.deepStrictEqual(at.sent[0], ['POST look', { paths: ['/media/ada/studio/archive 2027-01-01'] }]);
    await at.press('[data-bring="send"]');
    assert.deepStrictEqual(at.sent.find(([name]) => name === 'POST bundles')[1].instead_of, ['b1', 'b2']);
    // Something else that's picked there stands in for none of them.
    const other = await on('?page=bring&taken=o1', { out, drives: SOURCE, 'POST look': (given) => ({ ...FOUND, ...(given.drive ? {} : { name: 'archive 2027-01-01' }) }), 'POST bundles': { id: 'n1' }, 'bundles/n1': { ...B3, id: 'n1' } });
    await other.press('[data-bring="back"]');
    await other.press('[data-bring-drive="d7"]');
    await other.press('[data-bring="send"]');
    assert.deepStrictEqual(other.sent.find(([name]) => name === 'POST bundles'), ['POST bundles', { drive: 'd7' }]);
    const gone_ = await on('?page=bring&taken=o9', { out });
    assert.ok(gone_.says('bring.taken.gone') && gone_.says('bring.title'));
    // It isn't known what it's for, and it can still be brought in.
    const { instead_of: _, ...bare } = out.out[0];
    const plain = await on('?page=bring&taken=o1', { out: { out: [bare] }, 'POST look': { ...FOUND, name: 'archive 2027-01-01', already: 'b9' } });
    assert.ok(!plain.all('[data-bring="same"]').length && plain.all('[data-bring="again"]').length === 1);
    assert.deepStrictEqual(plain.sent[0], ['POST look', { paths: ['/media/ada/studio/archive 2027-01-01'] }]);
    for (const [path, whole] of [['E:\\', 'E:\\archive 2027-01-01'], ['E:\\out', 'E:\\out\\archive 2027-01-01'], ['/', '/archive 2027-01-01']]) {
      const other = await on('?page=bring&taken=o1', { out: { out: [{ ...out.out[0], to: { path, folder: 'out' } }] }, 'POST look': FOUND });
      assert.deepStrictEqual(other.sent[0][1], { paths: [whole] });
    }
    // All of it is in the archive again.
    const none = await on('?page=bring&taken=o1', { out: { out: [{ ...out.out[0], instead_of: [] }] } });
    assert.ok(none.says('bring.title') && !none.says('bring.taken.gone') && !none.sent.length);
  });

  // ── turning it off ──
  const OFF = { archive: 'can_turn_on', key: { state: 'tested' }, was: { place: 'p1', name: 'blue drive', bundles: 189, bytes: 6000 * GB, since: '2027-01-01' } };
  const offs = (journal = {}) => on('?page=off', { now: NOW, places: { places: [P1] }, rows: () => [], ...journal });
  await test('turning it off says what stays and what stops, and is only done when the journal says so', async () => {
    let now = NOW;
    const at = await offs({ now: () => now, 'POST off': {} });
    has(at, 'the 189 bundles on "blue drive" stay there');
    has(at, "you can't search the archive or take anything out.");
    has(at, 'not even sol pbc.');
    assert.deepStrictEqual(main(at), ['/app/archive/?page=kept']);
    await at.press('button[data-off="yes"]');
    has(at, 'turning the archive off');
    hasnt(at, 'the archive is off');
    now = OFF;
    await at.pass(2_100);
    has(at, 'the archive is off');
    has(at, '"blue drive" still has 189 bundles');
    assert.ok(at.url === '/app/archive/' && !at.all('.archive-strip').length && links(at).includes('/app/archive/?page=setup'));
    assert.strictEqual(posts(at).length, 1);
  });

  await test('what stops halfway is named first', async () => {
    const one = row(5, { name: 'old ThinkPad', state: 'saving', bytes: 212 * GB });
    const at = await offs({ rows: () => [one], 'bundles/b5': { ...one, saving: { place: 'p1', done: { bytes: 74 * GB } } }, out: { out: [{ ...TAKING, what: 'bundle', bundle: 'b9' }] } });
    has(at, '"old ThinkPad" isn\'t all in the archive yet');
    has(at, '74 GB of 212 GB is on "blue drive" so far.');
    has(at, 'something is still being taken out');
    const two = await offs({ rows: () => [one, { ...one, id: 'b6' }, { ...one, id: 'b7' }] });
    has(two, "3 bundles aren't all in the archive yet");
  });

  await test('nobody claims that it\'s off when nothing was heard, or that it never was', async () => {
    const at = await offs({ 'POST off': new Error('no answer') });
    await at.press('button[data-off="yes"]');
    assert.ok(at.says('bundle.unsent') && acts(at, 'off').includes('yes'));
    const never = await on('', { now: { archive: 'can_turn_on', key: { state: 'tested' } } });
    hasnt(never, 'the archive is off');
    const empty = await on('', { now: { ...OFF, was: { place: 'p1', name: 'blue drive', since: '2027-01-01' } } });
    hasnt(empty, 'the archive is off');
    assert.ok(empty.says('about.need'));
    hasnt(never, 'typing commands');
  });

  await test('the ways to both are on the page with the drives', async () => {
    const at = await on('?page=kept', { now: { ...NOW, bar: { of: GB, parts: [{ place: 'p1', name: 'blue drive', there: true, fresh: GB }] } } });
    assert.ok(links(at).includes('/app/archive/?page=off') && !links(at).includes(LIST));
    const lost = await on('?page=kept', { now: without });
    assert.ok(!links(lost).includes('/app/archive/?page=off') && links(lost).includes(LIST));
  });

  // ── another drive, while it's on the first one ──
  await test('without a drive another one can be picked, also while the archive is on', async () => {
    const at = await on('?page=setup', { now: without, 'places/new': { state: 'none' }, drives: { drives: [{ drive: 'd4', name: 'grey drive', kind: 'external', size: 9, free: 8 }] } });
    assert.ok(at.all('input[name="archive-drive"]').length === 1);
  });

  await test('with another drive, the one in the way is named, and can be called lost', async () => {
    let job = { state: 'none' };
    const tries = [];
    const drives = { drives: [{ drive: 'd4', name: 'grey drive', kind: 'external', size: 9000 * GB, free: 8000 * GB, used: 1 }] };
    const at = await on('?page=setup', { now: OFF, drives, 'places/new': () => job, 'POST places': (given) => { tries.push(given); job = tries.length === 1 ? { state: 'failed', try: 1, name: 'grey drive', steps: [], code: 'place_in_use', in_use: { place: 'p1', name: 'blue drive', bundles: 189, bytes: GB } } : { state: 'working', try: 2, name: 'grey drive', steps: [] }; return { try: tries.length }; }, 'POST places/p1/lost': {} });
    await at.pick('input[name="archive-drive"]', 'd4');
    await at.press('[data-setup="use"]');
    await at.settle();
    has(at, 'your archive is on "blue drive"');
    has(at, '189 bundles are there');
    has(at, 'then you can start on "grey drive"');
    await at.press('[data-setup="lost"]');
    has(at, 'is "blue drive" lost or broken?');
    hasnt(at, 'no stars');
    assert.ok(!posts(at).includes('POST places/p1/lost') && main(at)[0] === 'lost_no');
    await at.press('[data-setup="lost_yes"]');
    await at.settle();
    assert.ok(posts(at).includes('POST places/p1/lost') && tries.length === 2);
    const back = await on('?page=setup', { now: OFF, drives, 'places/new': { state: 'failed', try: 1, drive: 'd4', name: 'grey drive', steps: [], code: 'place_in_use', in_use: { place: 'p1', name: 'blue drive' } } });
    has(back, 'the archive can only use one drive for now. plug in "blue drive"');
    await back.press('[data-setup="back"]');
    assert.ok(back.all('input[name="archive-drive"]').length === 1 && !back.text().includes('your archive is on'));
  });

  await test('the drive it was on already has bundles, so nothing says that another can be picked later', async () => {
    const drive = { drive: 'd4', name: 'blue drive', kind: 'external', size: 9000 * GB, free: 8000 * GB, used: 1 };
    const said = async (already) => { const at = await on('?page=setup', { now: OFF, drives: { drives: [{ ...drive, ...(already ? { already } : {}) }] } }); await at.pick('input[name="archive-drive"]', 'd4'); return at; };
    has(await said(''), 'you can pick another drive until something is saved on this one.');
    const same = await said('p1');
    has(same, 'it holds one copy, so keep your originals too.');
    hasnt(same, 'you can pick another drive');
  });

  passed();
})().catch((error) => { console.error(error); process.exit(1); });
