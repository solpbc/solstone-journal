// SPDX-License-Identifier: AGPL-3.0-only
// Copyright (c) 2026 sol pbc

// Taking something out of the archive, as part of the whole view: asking for it,
// where it goes, how it stands and how it ended.
const assert = require('assert');
const { test, passed, refuse, open, row, listed, later, B3, NOW, GB } = require('./archive_page.js');

const HOME = '/home/ada';
const DOWN = `${HOME}/Downloads`;
const DISK = '/media/ada/studio disk';
const STARTS = { hidden: 0, entries: [
  { name: 'studio disk', path: DISK, what: 'folder', is: 'drive' },
  { name: 'ada', path: HOME, what: 'folder', is: 'home' },
  { name: 'Downloads', path: DOWN, what: 'folder', is: 'downloads' },
] };
const LOOK = { name: 'google, march 2024', files: 30112, bytes: 96 * GB, missing: 0, bundles: 1, not_in: [] };
const ROOM = { free: 412 * GB, fits: true };
const OUT = { id: 'o1', what: 'bundle', bundle: 'b3', name: 'google, march 2024', state: 'working', to: { path: DOWN, folder: 'Downloads' }, since: '2027-01-01T09:00:00Z',
  done: { files: 11904, bytes: 37 * GB }, of: { files: 30112, bytes: 96 * GB }, missing: { files: 0, folders: 0, links: 0 }, renamed: 0, bundles: 1, not_in: [], part: 'google, march 2024.part' };
const AWAY = { state: 'waits', waits: { why: 'plug_in_place', place: 'p1', can: ['try_again', 'finish'] } };
const DONE = { state: 'done', ended: '2027-01-01T10:00:00Z', part: undefined, done: { files: 30112, bytes: 96 * GB } };
const LOST = { id: 'p1', name: 'blue drive', state: 'lost', since: '2027-01-01T09:00:00Z', there: true };
const GREY = { ...NOW, stars: 0, reason: { code: 'lost_drive', place: 'p1' }, bar: { of: GB, parts: [{ place: 'p2', name: 'grey drive', there: true }] } };

(async () => {
  const around = { bundles: listed(() => [row(3, B3), row(4)]), 'bundles/b3': B3, shared: { bundles: [], pairs: [] }, browse: STARTS, out: { out: [] } };
  const on = (search, journal = {}) => open(search, { ...around, ...journal }).mount();
  const ask = (journal = {}, search = '?page=out&bundle=b3') => on(search, { 'POST out/look': (given) => ({ ...LOOK, ...(given.path ? { room: ROOM } : {}) }), ...journal });
  const one = (over = {}, journal = {}) => on('?out=o1', { out: () => ({ out: [{ ...OUT, ...(typeof over === 'function' ? over() : over) }] }), ...journal });
  const acts = (at) => at.all('button[data-out]').map((el) => el.getAttribute('data-out'));
  const takes = (at) => at.all('button[data-take]').map((el) => el.getAttribute('data-take'));
  const main = (at) => at.all('.archive-button--main').map((el) => el.getAttribute('data-out') || el.getAttribute('data-take') || el.getAttribute('href'));
  const has = (at, words) => assert.ok(at.text().includes(words), `"${words}" isn't in: ${at.text()}`);
  const hasnt = (at, words) => assert.ok(!at.text().includes(words), `"${words}" is in: ${at.text()}`);
  const counted = (n) => [['count_quantity', n], ['count', n.toLocaleString('en-US')]];
  const choose = async (at, n) => { const el = at.one(`#archive-out-to-${n}`); el.focus(); at.fire('change', el); await at.settle(); };

  // ── asking ──
  await test('it says what comes out, where to and how much room there is, and nothing has started', async () => {
    const at = await ask();
    has(at, 'all 30,112 files, 96 GB, in one folder called "google, march 2024", with their own names, dates and folders. the archive keeps its copy.');
    has(at, "on your journal's computer, with room for 412 GB.");
    assert.deepStrictEqual(takes(at), ['browse', 'go', 'no']);
    assert.deepStrictEqual(main(at), ['go']);
    assert.ok(at.one('#archive-out-to-0').hasAttribute('checked'));
    assert.ok(at.sent.every(([name]) => name === 'POST out/look'));
    assert.deepStrictEqual(at.sent.at(-1)[1], { bundle: 'b3', path: DOWN });
    assert.ok(!at.url.includes('Downloads') && !at.url.includes('google'));
  });

  await test('nobody says "all" of a bundle that came back from a drive without a whole list', async () => {
    const looks = (more) => ask({ 'POST out/look': (given) => ({ ...LOOK, ...more, ...(given.path ? { room: ROOM } : {}) }) });
    for (const more of [{ no_list: true }, { no_list: true, damaged: 3 }, { damaged: 3 }]) {
      const at = await looks(more);
      hasnt(at, 'all 30,112');
      has(at, '30,112 files, 96 GB, in one folder');
      assert.strictEqual(at.says('out.take.damaged', counted(3)), Boolean(more.damaged), at.text());
      assert.ok(!at.says('out.take.missing', counted(3)), 'the drive damaged them, they did come in');
    }
    const both = await looks({ no_list: true, missing: 2, damaged: 1 });
    assert.ok(both.says('out.take.missing', counted(2)) && both.says('out.take.damaged', counted(1)), both.text());
    for (const [what, sure] of [['bundle', 'out.done.files'], ['everything', 'out.done.bundles']]) {
      const count = what === 'bundle' ? 30112 : 5;
      const it = (more) => one({ ...DONE, what, bundles: what === 'bundle' ? 1 : 5, ...more }, { places: { places: [] } });
      const whole = await it({});
      assert.ok(whole.says(sure, counted(count)), whole.text());
      const some = await it({ no_list: true });
      assert.ok(some.says('out.done.some', counted(30112)) && !some.says(sure, counted(count)), some.text());
    }
  });

  await test('"all" is left out when something never came in, or stays behind', async () => {
    const at = await ask({ 'POST out/look': (given) => ({ ...LOOK, missing: 3, ...(given.path ? { room: ROOM } : {}) }) });
    hasnt(at, 'all 30,112');
    has(at, "3 files or folders didn't come through when this went in");
    const all = await ask({ 'POST out/look': (given) => ({ ...LOOK, name: 'archive 2027-01-01', bundles: 188, bytes: 6000 * GB, not_in: [{ name: 'phone backup', why: 'on_its_way' }], ...(given.path ? { room: { free: 7100 * GB, fits: true } } : {}) }) }, '?page=out&all=1');
    has(all, '188 of 189 bundles, 6.0 TB, with a folder for each in "archive 2027-01-01".');
    has(all, "one bundle won't be in it");
    has(all, '"phone backup" isn\'t all in the archive yet.');
    has(all, 'this can take a day or longer.');
    assert.deepStrictEqual(all.sent.at(-1)[1], { everything: true, path: DOWN });
  });

  await test('one that stays behind is always named with its reason, and a long list is opened', async () => {
    const reasons = ['on_its_way', 'only_on_lost', 'damaged', 'in_trash', 'something_new'];
    const not_in = [...reasons, ...reasons].map((why, n) => ({ name: `old ${n}`, why, ...(why === 'only_on_lost' ? { place: 'blue drive' } : {}) }));
    const at = await ask({ 'POST out/look': { ...LOOK, bundles: 2, not_in, room: ROOM } }, '?page=out&all=1');
    assert.strictEqual(at.all('.archive-facts-list li').length, 5);
    assert.strictEqual(new Set(at.all('.archive-facts-list li').map((el) => el.textContent.replace(/old \d/, ''))).size, 5);
    await at.press('button[data-take="all"]');
    assert.strictEqual(at.all('.archive-facts-list li').length, 10);
  });

  await test('ones without a list have no name, so each drive says how many', async () => {
    const not_in = ['blue drive', 'red drive', 'blue drive', 'blue drive'].map((place) => ({ name: '', why: 'no_list', place }));
    const lines = (at) => at.all('.archive-facts-list li').map((el) => el.textContent);
    const SAID = [['blue drive', 3], ['red drive', 1]];
    const says = (at, [place, n]) => assert.ok(at.says('out.behind.unlisted', [['place', place], ['count', String(n)], ['count_quantity', n]]), at.text());
    const at = await ask({ 'POST out/look': { ...LOOK, bundles: 2, not_in: [...not_in, { name: 'phone backup', why: 'in_trash' }], room: ROOM } }, '?page=out&all=1');
    has(at, "5 bundles won't be in it");
    for (const said of SAID) says(at, said);
    has(at, '"phone backup" was removed from the archive.');
    assert.strictEqual(lines(at).length, 3);
    assert.ok(!at.all('button[data-take="all"]').length);
    const came = await one({ ...DONE, what: 'everything', bundle: undefined, name: 'archive 2027-01-01', bundles: 3, not_in }, { places: { places: [] } });
    has(came, "4 bundles aren't in it");
    hasnt(came, 'all 3');
    for (const said of SAID) says(came, said);
    assert.strictEqual(lines(came).length, 2);
  });

  await test('with no room there, it can\'t start, and it can once there is', async () => {
    let free = 40 * GB;
    const at = await ask({ 'POST out/look': (given) => ({ ...LOOK, ...(given.path ? { room: { free, fits: free > 96 * GB } } : {}) }) });
    has(at, "not enough room. it needs 96 GB, and there's room for 40 GB.");
    assert.deepStrictEqual(takes(at), ['browse', 'no']);
    assert.ok(at.one('#archive-out-to-0').disabled);
    free = 412 * GB;
    await at.pass(10_100);
    assert.deepStrictEqual(takes(at), ['browse', 'go', 'no']);
  });

  await test('each reason a folder can\'t be used is said, and never as room', async () => {
    const said = new Set();
    for (const code of ['target_not_there', 'target_in_journal', 'target_in_archive', 'cannot_write']) {
      const at = await ask({ 'POST out/look': (given) => (given.path ? refuse(code) : LOOK) });
      said.add(at.text('.archive-choice'));
      assert.ok(!takes(at).includes('go'), code);
      hasnt(at, 'free.');
    }
    const quiet = await ask({ 'POST out/look': (given) => ({ ...LOOK, ...(given.path ? { quiet: true } : {}) }) });
    said.add(quiet.text('.archive-choice'));
    assert.ok(said.size === 5 && !takes(quiet).includes('go'));
  });

  await test('another folder is picked step by step, and the way back goes over each', async () => {
    const at = await ask({ browse: (given) => (!given.at ? STARTS : given.at === DISK ? { at: DISK, name: 'studio disk', up: '', hidden: 0, entries: [{ name: 'taken out', path: `${DISK}/taken out`, what: 'folder' }, { name: 'notes.txt', path: `${DISK}/notes.txt`, what: 'file', size: 3 }] } : { at: given.at, name: 'taken out', up: DISK, hidden: 0, entries: [] }) });
    await at.press('button[data-take="browse"]');
    assert.deepStrictEqual(at.all('[data-take-open]').length, 3);
    assert.ok(!takes(at).includes('here'), 'nothing can be put where no folder is open');
    await at.press('[data-take-open="0"]');
    hasnt(at, 'notes.txt');
    await at.press('[data-take-open="0"]');
    has(at, 'there are no folders in here.');
    await at.press('button[data-take="here"]');
    has(at, 'on the drive "studio disk", with room for 412 GB.');
    assert.ok(at.one('#archive-out-to-1').hasAttribute('checked') && !at.one('#archive-out-to-0').hasAttribute('checked'));
    assert.ok(at.entries.every(({ url }) => !url.includes('studio') && !url.includes('taken')));
    await at.back();
    has(at, 'there are no folders in here.');
    await at.back(); await at.back(); await at.back();
    assert.deepStrictEqual(takes(at), ['browse', 'go', 'no']);
    await choose(at, 0);
    assert.ok(at.one('#archive-out-to-0').hasAttribute('checked'));
  });

  // On Windows a path has backslashes, and each drive has a letter.
  const WINDOWS = { hidden: 0, entries: [
    { name: 'Windows (C:)', path: 'C:\\', what: 'folder', is: 'drive' },
    { name: 'BLUE (E:)', path: 'E:\\', what: 'folder', is: 'drive' },
    { name: 'ada', path: 'C:\\Users\\ada', what: 'folder', is: 'home' },
    { name: 'Downloads', path: 'C:\\Users\\ada\\Downloads', what: 'folder', is: 'downloads' },
  ] };

  await test('a folder on a drive is picked on windows too', async () => {
    const at = await ask({ browse: (given) => (!given.at ? WINDOWS : given.at === 'E:\\' ? { at: 'E:\\', hidden: 0, entries: [{ name: 'photos', path: 'E:\\photos', what: 'folder' }] } : { at: given.at, up: 'E:\\', hidden: 0, entries: [] }) });
    await at.press('button[data-take="browse"]');
    await at.press('[data-take-open="1"]');
    await at.press('[data-take-open="0"]');
    has(at, 'photos');
    hasnt(at, '\\');
    await at.press('button[data-take="here"]');
    has(at, 'on the drive "BLUE (E:)", with room for 412 GB.');
    hasnt(at, '\\');
  });

  await test('a folder that was picked stays picked, also when it has no room', async () => {
    const at = await ask({ browse: (given) => (given.at ? { at: DISK, name: 'studio disk', up: '', entries: [] } : STARTS), 'POST out/look': (given) => ({ ...LOOK, ...(given.path ? { room: given.path === DISK ? { free: GB, fits: false } : ROOM } : {}) }) });
    await at.press('button[data-take="browse"]');
    await at.press('[data-take-open="0"]');
    await at.press('button[data-take="here"]');
    await at.pass(10_100);
    assert.deepStrictEqual(takes(at), ['browse', 'no']);
    await choose(at, 0);
    assert.ok(takes(at).includes('go'));
  });

  await test('a drive that is plugged in while they choose joins the list, and nobody loses their place', async () => {
    let entries = STARTS.entries.slice(1);
    const at = await ask({ browse: () => ({ hidden: 0, entries }) });
    await at.press('button[data-take="browse"]');
    at.one('button[data-take="up"]').focus();
    entries = [...entries, STARTS.entries[0]];
    await at.pass(10_100);
    assert.strictEqual(at.all('[data-take-open]').length, 3);
    assert.strictEqual(at.doc.activeElement.getAttribute('data-take'), 'up');
  });

  await test('with the drive it\'s on away, it asks for that one first, and goes on once it\'s there', async () => {
    let away = 'p1';
    const at = await ask({ 'POST out/look': (given) => ({ ...LOOK, ...(away ? { away } : {}), ...(given.path ? { room: ROOM } : {}) }) });
    has(at, 'plug in "blue drive" first');
    assert.ok(!takes(at).includes('go'));
    away = '';
    await at.pass(10_100);
    hasnt(at, 'plug in "blue drive"');
    assert.ok(takes(at).includes('go'));
  });

  await test('it\'s asked for once, and its own page opens in place of the question', async () => {
    let out = [];
    const at = await ask({ out: () => ({ out }), 'POST out': () => { out = [OUT]; return { id: 'o1' }; } });
    await at.press('button[data-take="go"]');
    assert.deepStrictEqual(at.sent.filter(([name]) => name === 'POST out'), [['POST out', { bundle: 'b3', path: DOWN }]]);
    assert.strictEqual(at.url, '/app/archive/?out=o1');
    assert.strictEqual(at.entries.length, 1);
    has(at, '37 GB of 96 GB so far, 11,904 files.');
  });

  await test('an answer that was lost is looked for, and one from before isn\'t taken for it', async () => {
    const before = { ...OUT, ...DONE, id: 'o0' };
    let out = [before];
    const at = await ask({ out: () => ({ out }), 'POST out': () => { out = [OUT, before]; return new Error('lost'); } });
    await at.press('button[data-take="go"]');
    await at.pass(1000);
    assert.strictEqual(at.url, '/app/archive/?out=o1');
    const none = await ask({ out: { out: [before] }, 'POST out': new Error('lost') });
    await none.press('button[data-take="go"]');
    await none.pass(70_000);
    assert.ok(!none.url.includes('out=o'), none.url);
    has(none, none.words('bundle.unsent'));
    // The journal knows a linked folder by where it really is.
    let real = [before];
    const linked = await ask({ out: () => ({ out: real }), 'POST out': () => { real = [{ ...OUT, to: { path: '/mnt/big/Downloads', folder: 'Downloads' } }, before]; return new Error('lost'); } });
    await linked.press('button[data-take="go"]');
    await linked.pass(1000);
    assert.strictEqual(linked.url, '/app/archive/?out=o1');
  });

  await test('what the journal refuses is said where it belongs', async () => {
    const full = await ask({ 'POST out': refuse('cannot_write') });
    await full.press('button[data-take="go"]');
    assert.ok(!full.url.includes('?out='));
    for (const code of ['needs_password', 'damaged', 'not_lost', 'no_such_bundle', 'brand_new']) {
      const at = await ask({ 'POST out/look': refuse(code) });
      assert.ok(!takes(at).includes('go') && takes(at).includes('no'), code);
      assert.strictEqual(at.text().includes('brand_new'), code === 'brand_new');
    }
  });

  await test('nothing to take out is said, and why', async () => {
    const at = await ask({ 'POST out/look': { ...LOOK, bundles: 0, files: 0, bytes: 0, not_in: [{ name: 'phone backup', why: 'on_its_way' }] } }, '?page=out&all=1');
    has(at, "there's nothing to take out");
    has(at, 'phone backup');
    assert.deepStrictEqual(takes(at), ['no']);
  });

  await test('one file has one card, with its folder in the sentence', async () => {
    const at = await ask({ 'POST out/look': (given) => ({ ...LOOK, name: 'beach.jpg', files: 1, bytes: 4_200_000, ...(given.path ? { room: ROOM } : {}) }) }, '?page=out&bundle=b3&file=412');
    has(at, 'from "google, march 2024"');
    has(at, '4.2 MB. it goes to "Downloads" on your journal\'s computer, and the archive keeps its copy.');
    assert.deepStrictEqual(takes(at), ['go', 'browse', 'no']);
    assert.deepStrictEqual(at.sent.at(-1)[1], { bundle: 'b3', file: 412, path: DOWN });
  });

  await test('a locked zip says that its password is needed, and where that is', async () => {
    const saved = await ask({ 'bundles/b3': { ...B3, password: { saved: true } } });
    assert.ok(saved.says('out.locked.saved') && !saved.says('out.locked'));
    const gone = await ask({ 'bundles/b3': { ...B3, password: { saved: false, still_on: [] } } });
    assert.ok(gone.says('out.locked'));
    assert.ok(!(await ask()).text().includes('locked zip'));
  });

  await test('what was only on a lost drive can\'t go to a drive of the archive', async () => {
    const at = await ask({ now: GREY, 'places/p1': LOST, browse: (given) => (given.at ? { at: DISK, name: 'studio disk', up: '', entries: [] } : STARTS),
      'POST out/look': (given) => ({ ...LOOK, bundles: 189, name: 'archive 2027-01-01', ...(given.path ? { room: ROOM, ...(given.path === DISK ? { a_place: true } : {}) } : {}) }) }, '?page=out&lost=p1');
    has(at, 'this changes nothing on "blue drive".');
    hasnt(at, 'the archive keeps its copy');
    await at.press('button[data-take="browse"]');
    await at.press('[data-take-open="0"]');
    await at.press('button[data-take="here"]');
    assert.ok(at.one('#archive-out-to-1').disabled && at.says('out.to.place'));
    // Any other take-out may go there.
    const all = await ask({ 'POST out/look': (given) => ({ ...LOOK, ...(given.path ? { room: ROOM, a_place: true } : {}) }) });
    assert.ok(takes(all).includes('go'));
  });

  // ── how it stands ──
  await test('on its way it says how far, and that the drive has to stay', async () => {
    const at = await one();
    has(at, '"google, march 2024" to "Downloads"');
    has(at, '37 GB of 96 GB so far, 11,904 files.');
    has(at, 'the folder is called "google, march 2024.part".');
    has(at, 'leave "blue drive" plugged in. you can close this page.');
    assert.deepStrictEqual(acts(at), ['stop']);
    assert.deepStrictEqual(main(at), []);
    const both = await one({ to: { path: `${DISK}/x`, folder: 'x' } });
    assert.ok(both.says('out.leave.both'));
    const inside = await one({}, { now: { ...NOW, bar: { of: GB, parts: [{ ...NOW.bar.parts[0], kind: 'internal' }] } } });
    hasnt(inside, 'plugged in');
  });

  await test('it goes on by itself on the page', async () => {
    let over = {};
    const at = await one(() => over);
    over = { done: { files: 20000, bytes: 60 * GB } };
    await at.pass(2100);
    has(at, '60 GB of 96 GB so far, 20,000 files.');
    over = DONE;
    await at.pass(2100);
    has(at, 'all 30,112 files came out');
  });

  await test('waiting its turn isn\'t taken for being under way', async () => {
    const at = await one({ state: 'queued', done: { files: 0, bytes: 0 }, part: undefined });
    assert.ok(at.says('drive.check.turn'));
    hasnt(at, 'so far');
    assert.ok(!at.all('[data-zone="body"] .archive-bar').length);
  });

  await test('a quiet drive: nobody knows which one, and it can\'t be stopped then', async () => {
    const at = await one({ quiet: true });
    has(at, "a drive hasn't answered for a while");
    has(at, 'to keep what came out, unplug "blue drive".');
    assert.deepStrictEqual(acts(at), []);
    const both = await one({ quiet: true, to: { path: DISK, folder: 'studio disk' } });
    assert.ok(both.says('out.quiet.both'));
    hasnt(both, 'unplug "blue drive"');
  });

  await test('while it\'s being stopped it says only that, also when a drive is quiet', async () => {
    const at = await one({ state: 'stopping', quiet: true });
    assert.ok(at.says('out.stopping'));
    hasnt(at, 'unplug');
    hasnt(at, 'hasn\'t answered');
    assert.deepStrictEqual(acts(at), []);
  });

  await test('with its drive away it asks for it, and offers to keep what came out', async () => {
    const at = await one(AWAY, { 'POST out/o1/finish': {}, 'POST out/o1/try_again': {} });
    has(at, 'plug "blue drive" back in');
    has(at, '11,904 of 30,112 files came out so far.');
    assert.deepStrictEqual(acts(at), ['try_again', 'keep', 'stop']);
    assert.deepStrictEqual(main(at), ['try_again']);
    await at.press('button[data-out="keep"]');
    has(at, '11,904 files stay in "Downloads", in a folder of their own.');
    has(at, "the other 18,208 won't come out.");
    assert.deepStrictEqual(main(at), ['no']);
    await at.press('button[data-out="finish"]');
    assert.deepStrictEqual(at.sent, [['POST out/o1/finish', {}]]);
    assert.ok(!acts(at).length, 'it is asked for once');
  });

  await test('keeping isn\'t offered for one file, for nothing, or when the target is what\'s away', async () => {
    const offers = async (over) => acts(await one(over)).includes('keep');
    assert.ok(await offers(AWAY));
    assert.ok(!(await offers({ ...AWAY, what: 'file', file: 4, done: { files: 1, bytes: 4 } })));
    assert.ok(!(await offers({ ...AWAY, done: { files: 0, bytes: 0 } })));
    assert.ok(!(await offers({ state: 'waits', to: { path: DISK, folder: 'studio disk' }, waits: { why: 'plug_in_target', target: 'studio disk', can: ['try_again', 'finish'] } })));
    assert.ok(!(await offers({ ...AWAY, waits: { ...AWAY.waits, can: ['try_again'] } })));
  });

  await test('a target that\'s away is called by its name, and a folder that\'s gone isn\'t a drive', async () => {
    const waits = { state: 'waits', waits: { why: 'plug_in_target', target: 'studio disk', can: ['try_again'] } };
    has(await one({ ...waits, to: { path: DISK, folder: 'studio disk' } }), 'plug "studio disk" back in');
    const gone = await one({ ...waits, waits: { ...waits.waits, target: '/', there: true } });
    has(gone, 'your journal can\'t find the copy in "Downloads"');
    hasnt(gone, 'plug');
  });

  await test('no room says where and how much', async () => {
    const waits = (more) => ({ state: 'waits', waits: { why: 'make_room', free_up: 59 * GB, can: ['try_again', 'finish'], ...more } });
    const there = await one(waits({ target: '/' }));
    has(there, 'there isn\'t enough room in "Downloads"');
    has(there, 'free up 59 GB there, then try again.');
    const own = await one(waits({ on: 'journal' }));
    has(own, "there isn't enough room on your journal's computer");
    hasnt(own, 'try again.');
    await there.press('button[data-out="keep"]');
    assert.ok(there.says('out.keep.room'));
  });

  await test('something that went wrong says what it can, with the code of one nobody knows', async () => {
    const fails = (code) => one({ state: 'waits', waits: { why: 'failed', code, can: ['try_again', 'finish'] } });
    const texts = [];
    for (const code of ['place_locked', 'cannot_write', 'brand_new']) {
      const at = await fails(code);
      texts.push(at.text('.archive-card--needs'));
      assert.deepStrictEqual(acts(at), ['try_again', 'keep', 'stop'], code);
      assert.strictEqual(at.text().includes(code), code === 'brand_new');
    }
    assert.strictEqual(new Set(texts).size, 3);
  });

  await test('stopping is asked about, and what can\'t be taken back is never the main button', async () => {
    const at = await one({}, { 'POST out/o1/stop': {} });
    await at.press('button[data-out="stop"]');
    has(at, 'the 11,904 files that came out so far will be deleted from "Downloads".');
    assert.deepStrictEqual(main(at), ['no']);
    await at.press('button[data-out="no"]');
    assert.deepStrictEqual(at.sent, []);
    await at.press('button[data-out="stop"]');
    await at.press('button[data-out="stop_yes"]');
    assert.deepStrictEqual(at.sent, [['POST out/o1/stop', {}]]);
    assert.ok(at.says('out.stopping'));
    const none = await one({ done: { files: 0, bytes: 0 } });
    await none.press('button[data-out="stop"]');
    hasnt(none, 'deleted from');
  });

  await test('stopping what may be the last copy leads to keeping it', async () => {
    const at = await one(AWAY);
    await at.press('button[data-out="stop"]');
    has(at, 'if "blue drive" doesn\'t come back, what came out may be the only copy you can get');
    assert.deepStrictEqual(main(at), ['keep']);
    const lost = await one({ what: 'lost', bundle: undefined, place: 'p1' }, { now: GREY, 'places/p1': LOST });
    await lost.press('button[data-out="stop"]');
    has(lost, 'what came out may be the only copy you can get');
    has(lost, 'to keep what came out, unplug "blue drive" first.');
    assert.deepStrictEqual(main(lost), ['no']);
  });

  const ALL = { what: 'everything', bundle: undefined, name: 'archive 2027-01-01', bundles: 3 };
  const P2 = { id: 'p2', name: 'grey drive', kind: 'external', there: true };
  await test('everything that began before a drive was lost may still come from that one', async () => {
    const both = { now: GREY, places: { places: [P2, LOST] } };
    const at = await one(ALL, both);
    has(at, 'leave "blue drive" plugged in.');
    hasnt(at, 'grey drive');
    await at.press('button[data-out="stop"]');
    has(at, 'what came out may be the only copy you can get');
    has(at, 'to keep what came out, unplug "blue drive" first.');
    hasnt(at, 'nothing changes on');
    assert.deepStrictEqual(main(at), ['no']);
    const done = await one({ ...ALL, ...DONE }, both);
    hasnt(done, 'the archive keeps its copy');
    has(done, 'until they\'re in, keep "blue drive" too.');
    assert.ok(!acts(done).includes('bring'));
    assert.deepStrictEqual(main(done), ['/app/archive/?page=lost']);
    // It waits for the other one by now, and the lost one still counts.
    const waits = await one({ ...ALL, ...AWAY, waits: { ...AWAY.waits, place: 'p2', place_name: 'grey drive' } }, both);
    await waits.press('button[data-out="stop"]');
    assert.ok(waits.says('out.stop.last.title') && !waits.says('out.stop.last.away.title', [['place', 'grey drive']]), 'whether the grey one comes back or not');
    // Lost before this was asked for, nothing in it was only there.
    const later_ = await one({ ...ALL, since: '2027-01-01T11:00:00Z' }, both);
    has(later_, 'leave "grey drive" plugged in.');
    await later_.press('button[data-out="stop"]');
    assert.ok(later_.says('out.stop.safe', [['place', 'grey drive']]));
    assert.ok((await one({ ...ALL, ...DONE, since: '2027-01-01T11:00:00Z' }, both)).says('out.keeps'));
  });

  await test('a drive that is called lost meanwhile changes what the page says', async () => {
    let places = { places: [{ ...LOST, state: undefined, since: undefined }] };
    let now = NOW;
    const at = await one(ALL, { now: () => now, places: () => places });
    has(at, 'leave "blue drive" plugged in.');
    places = { places: [P2, LOST] };
    now = GREY;
    await at.pass(62_000);
    await at.press('button[data-out="stop"]');
    assert.ok(at.says('out.stop.last.title'));
  });

  await test('a drive that changed is asked about until the journal answers, and nothing is called safe before', async () => {
    const B3_LOST = { ...B3, state: 'lost', places: [{ place: 'p1', name: 'blue drive', state: 'lost', since: LOST.since }] };
    for (const [over, name, before, after] of [[{}, 'bundles/b3', B3, B3_LOST], [ALL, 'places', { places: [{ ...P2, id: 'p1', name: 'blue drive' }] }, { places: [P2, LOST] }]]) {
      let now = NOW;
      let answer = before;
      const at = await one(over, { now: () => now, [name]: () => answer });
      has(at, 'leave "blue drive" plugged in.');
      now = GREY;
      const held = later();
      answer = held.promise;
      await at.pass(64_000);
      hasnt(at, 'plugged in');
      answer = new Error('no answer');
      held.done(answer);
      await at.pass(4100);
      hasnt(at, 'plugged in');
      await at.press('button[data-out="stop"]');
      assert.ok(at.says('out.stop.last.title') && !at.says('out.stop.last', [['place', 'blue drive']]), name);
      hasnt(at, 'nothing changes on');
      answer = after;
      await at.pass(4100);
      assert.ok(at.says('out.stop.last', [['place', 'blue drive']]), `${name} is asked again`);
    }
  });

  await test('what the bundle says of its copy counts before the stars know of it', async () => {
    const copy = { place: 'p1', name: 'blue drive', state: 'lost', since: LOST.since, there: true };
    for (const over of [{}, { what: 'file', file: 5, name: 'lease.txt', done: { files: 1, bytes: 4 } }]) {
      const at = await one(over, { now: NOW, 'bundles/b3': { ...B3, state: 'lost', places: [copy] } });
      await at.press('button[data-out="stop"]');
      assert.ok(at.says('out.stop.last.title') && !at.says('out.stop.safe', [['place', 'blue drive']]), JSON.stringify(over));
      const done = await one({ ...DONE, ...over }, { now: NOW, 'bundles/b3': { ...B3, state: 'lost', places: [copy] } });
      assert.ok(done.says('out.done.lost', [['place', 'blue drive']]) && !done.says('out.keeps'), JSON.stringify(over));
      // With one that counts beside it, the archive still has it.
      const two = await one({ ...DONE, ...over }, { now: { ...NOW, bar: GREY.bar }, 'bundles/b3': { ...B3, places: [copy, { place: 'p2', name: 'grey drive', there: false, state: 'saved' }] } });
      assert.ok(two.says('out.keeps') && !two.says('out.done.lost', [['place', 'blue drive']]), JSON.stringify(over));
    }
  });

  await test('an answer that comes late doesn\'t take the place of a newer one', async () => {
    const held = later();
    let now = NOW;
    let answer = held.promise;
    const at = await one({}, { now: () => now, 'bundles/b3': () => answer });
    hasnt(at, 'plugged in');
    now = GREY;
    answer = { ...B3, places: [{ place: 'p2', name: 'grey drive', there: true, state: 'saved' }] };
    await at.pass(64_000);
    has(at, 'leave "grey drive" plugged in.');
    held.done(B3);
    await at.pass(4100);
    has(at, 'leave "grey drive" plugged in.');
  });

  await test('a bundle that can\'t be read has no drive, and one that is gone isn\'t kept anywhere', async () => {
    const down = { now: GREY, 'bundles/b3': new Error('no answer') };
    const at = await one({}, down);
    hasnt(at, 'grey drive');
    await at.press('button[data-out="stop"]');
    assert.ok(at.says('out.stop.last.title'));
    hasnt(at, 'grey drive');
    const quiet = await one({ quiet: true }, down);
    assert.ok(quiet.says('out.quiet.title'));
    hasnt(quiet, 'grey drive');
    assert.ok(!(await one(DONE, down)).says('out.keeps'));
    const none = await one({ done: { files: 0, bytes: 0 } }, down);
    await none.press('button[data-out="stop"]');
    assert.ok(none.says('out.stop.none') && !none.says('out.stop.safe', [['place', 'grey drive']]));
    const locked = await one({ state: 'waits', waits: { code: 'place_locked', can: ['try_again'] } }, down);
    assert.ok(locked.says('out.other.title') && locked.says('out.locked.other'));
    const part = await one({ ...DONE, done: { files: 30104, bytes: 95 * GB }, missing: { files: 8, folders: 0, links: 0 } }, { ...down, 'out/o1/missing': { missing: [{ path: ['x'], what: 'file', why: 'place_gone' }], next: null } });
    assert.ok(part.says('out.missed.early'));
    for (const each of [none, locked, part]) hasnt(each, 'grey drive');
    const gone_ = await one(DONE, { 'bundles/b3': refuse('no_such_bundle', 404) });
    assert.ok(!gone_.says('out.keeps') && gone_.says('bundle.ok'));
    const asked = gone_.reads('bundles/b3').length;
    await gone_.pass(95_000);
    assert.strictEqual(gone_.reads('bundles/b3').length, asked, 'it isn\'t asked for again');
  });

  await test('while nobody knows where everything comes from, no drive is named and nothing is called safe', async () => {
    let down = true;
    const journal = { places: () => { if (down) throw new Error('no answer'); return { places: [{ ...P2, id: 'p1', name: 'blue drive' }] }; } };
    const at = await one(ALL, journal);
    hasnt(at, 'plugged in');
    await at.press('button[data-out="stop"]');
    assert.ok(at.says('out.stop.last.title') && !at.says('out.stop.last', [['place', 'blue drive']]));
    assert.ok(!(await one({ ...ALL, ...DONE }, journal)).says('out.keeps'));
    down = false;
    await at.pass(2100);
    assert.ok(at.says('out.stop.safe', [['place', 'blue drive']]), 'it is asked again');
  });

  await test('with the target away, stopping doesn\'t say that anything is deleted', async () => {
    const at = await one({ state: 'waits', to: { path: DISK, folder: 'studio disk' }, waits: { why: 'plug_in_target', target: 'studio disk', can: ['try_again', 'finish'] } });
    await at.press('button[data-out="stop"]');
    has(at, 'what came out so far stays on "studio disk".');
    hasnt(at, 'deleted from');
    const nowhere = await one({ state: 'waits', waits: { why: 'plug_in_target', target: '/', there: true, can: ['try_again', 'finish'] } });
    await nowhere.press('button[data-out="stop"]');
    has(nowhere, "your journal can't find what came out, so it deletes nothing.");
    hasnt(nowhere, 'stays on');
  });

  await test('a question is gone when what it was about has changed', async () => {
    let over = AWAY;
    const at = await one(() => over);
    await at.press('button[data-out="keep"]');
    over = {};
    await at.pass(10_100);
    assert.deepStrictEqual(acts(at), ['stop']);
    over = { ...AWAY };
    await at.pass(2100);
    await at.press('button[data-out="stop"]');
    over = { quiet: true };
    await at.pass(10_100);
    assert.ok(!acts(at).length && at.says('out.quiet.title'));
  });

  // ── how it ended ──
  await test('all of it is out', async () => {
    const at = await one(DONE, { 'POST out/o1/seen': {} });
    has(at, 'a copy is in "Downloads"');
    has(at, 'all 30,112 files came out');
    has(at, 'look in the folder "google, march 2024" in "Downloads".');
    assert.deepStrictEqual(acts(at), ['ok']);
    await at.press('button[data-out="ok"]');
    assert.deepStrictEqual(at.sent, [['POST out/o1/seen', {}]]);
    assert.strictEqual(at.url, '/app/archive/?bundle=b3');
  });

  await test('one file is said to be where it is, and nowhere when nobody knows', async () => {
    const file = { ...DONE, what: 'file', file: 412, name: 'beach.jpg', done: { files: 1, bytes: 4_200_000 }, of: { files: 1, bytes: 4_200_000 } };
    has(await one(file), "it's on your journal's computer.");
    const disk = await one({ ...file, to: { path: `${DISK}/taken out`, folder: 'taken out' } });
    has(disk, 'it\'s on the drive "studio disk".');
    // Its drive isn't plugged in now.
    const away = await one({ ...file, to: { path: '/media/ada/old stick', folder: 'old stick' } });
    hasnt(away, "it's on");
    has(away, 'a copy is in "old stick"');
    // A name can have a backslash in it, and start as another one does.
    const slash = await one({ ...file, to: { path: `${DISK}\\old`, folder: 'studio disk\\old' } });
    hasnt(slash, "it's on");
    const windows = (path) => one({ ...file, to: { path, folder: 'taken out' } }, { browse: WINDOWS });
    has(await windows('E:\\taken out'), 'it\'s on the drive "BLUE (E:)".');
    has(await windows('E:\\'), 'it\'s on the drive "BLUE (E:)".');
    // The computer's own drive can't be unplugged.
    has(await windows('C:\\Users\\ada\\taken out'), "it's on your journal's computer.");
    hasnt(await windows('C:\\Users\\adam\\taken out'), "it's on");
    const nameless = await one({ ...file, to: { path: `${DISK}/taken out`, folder: 'taken out' } }, { browse: { hidden: 0, entries: STARTS.entries.map((start) => (start.is === 'drive' ? { ...start, name: '' } : start)) } });
    hasnt(nameless, "it's on");
  });

  await test('one file out of a locked zip isn\'t locked, and the zip itself is', async () => {
    const locked = { 'bundles/b3': { ...B3, password: { saved: false } } };
    const file = { ...DONE, what: 'file', file: 412, done: { files: 1, bytes: 9 }, of: { files: 1, bytes: 9 } };
    const photo = await one({ ...file, name: 'beach.jpg' }, locked);
    assert.ok(!photo.says('out.locked') && !photo.says('out.locked.saved'));
    assert.ok((await one({ ...file, name: 'photos.ZIP' }, locked)).says('out.locked'));
  });

  await test('everything from a lost drive is brought in only when something in it is still missing', async () => {
    const lost = { ...DONE, what: 'lost', bundle: undefined, place: 'p1', name: 'archive 2027-01-01', bundles: 2 };
    const way = (given) => one({ ...lost, ...given }, { now: GREY, 'places/p1': LOST });
    assert.deepStrictEqual(acts(await way({ instead_of: ['b1'] })), ['bring', 'ok']);
    assert.deepStrictEqual(acts(await way({})), ['bring', 'ok']);
    const none = await way({ instead_of: [] });
    assert.deepStrictEqual(acts(none), ['ok']);
    hasnt(none, 'to have them in the archive again');
    assert.ok(main(none).includes('ok') && !none.says('out.keeps'));
  });

  await test('before the first file is whole, only the size is said', async () => {
    const at = await one({ done: { files: 0, bytes: 37 * GB } });
    has(at, '37 GB of 96 GB so far.');
    hasnt(at, '0 of');
  });

  await test('the folder that\'s missing is called what it\'s called now, and that it starts over is said', async () => {
    const waits = { state: 'waits', waits: { why: 'plug_in_target', target: '/', there: true, can: ['try_again', 'finish'] } };
    has(await one(waits), 'if you moved "google, march 2024.part", put it back, then try again. if it\'s gone, this starts over.');
    const bare = await one({ ...waits, part: undefined });
    has(bare, 'if you moved "Downloads", put it back, then try again.');
    hasnt(bare, 'starts over');
    has(bare, 'your journal can\'t find "Downloads"');
  });

  await test('it\'s put away once, however often that\'s pressed', async () => {
    const slow = later();
    const at = await one(DONE, { 'POST out/o1/seen': () => slow.promise });
    await at.press('button[data-out="ok"]');
    await at.press('button[data-out="ok"]');
    slow.done({});
    await at.settle();
    assert.strictEqual(at.sent.length, 1);
  });

  await test('until it\'s known what is missing, nothing is said of how it ended', async () => {
    const slow = later();
    const at = await one({ ...DONE, missing: { files: 3, folders: 0, links: 0 } }, { 'out/o1/missing': () => slow.promise });
    hasnt(at, 'came out');
    slow.done({ missing: [{ path: 'a.jpg', what: 'file', why: 'damaged' }] });
    await at.settle();
    has(at, "3 files didn't come out");
  });

  await test('the way back from asking again is to the one that ended', async () => {
    const at = await one({ ...DONE, what: 'everything', bundle: undefined, done: { files: 9, bytes: GB }, missing: { files: 1, folders: 0, links: 0 } }, {
      'out/o1/missing': { missing: [{ path: 'a.jpg', what: 'file', why: 'ended_early' }] }, 'POST out/look': (given) => ({ ...LOOK, ...(given.path ? { room: ROOM } : {}) }) });
    await at.link(at.words('out.whole'));
    assert.ok(at.url.endsWith('?page=out&all=1') && takes(at).includes('go'));
    await at.back();
    has(at, 'part of a copy is in "Downloads"');
    await at.forward();
    assert.ok(takes(at).includes('go'));
  });

  await test('what\'s missing is listed with its reason, and nothing says that all came out', async () => {
    const why = ['damaged', 'not_saved', 'never_opened', 'in_trash', 'too_large_there', 'cannot_write_there', 'no_links_there', 'brand_new'];
    const missing = why.map((one_, n) => ({ path: `2019/${n}.jpg`, what: 'file', why: one_ }));
    const at = await one({ ...DONE, done: { files: 30104, bytes: 95 * GB }, missing: { files: 8, folders: 0, links: 0 } }, { 'out/o1/missing': { missing, next: null } });
    has(at, "8 files didn't come out");
    has(at, '30,104 files came out');
    hasnt(at, 'all 30');
    let down = true;
    const mute = await one({ ...DONE, done: { files: 30104, bytes: 95 * GB }, missing: { files: 8, folders: 0, links: 0 } }, { 'out/o1/missing': () => { if (down) throw new Error('no answer'); return { missing, next: null }; } });
    assert.ok(mute.says('bundle.left.failed') && mute.says('out.done.some', [['count_quantity', 30104], ['count', '30,104']]));
    down = false;
    await mute.press('button[data-out="missed"]');
    assert.ok(!mute.says('bundle.left.failed') && mute.all('.archive-left li').length === 8);
    assert.strictEqual(new Set(at.all('.archive-left li span').map((el) => el.textContent)).size, 8);
    has(at, '"missing.txt"');
  });

  await test('a folder or a link alone that\'s missing counts too', async () => {
    for (const what of ['folders', 'links']) {
      const at = await one({ ...DONE, missing: { files: 0, folders: 0, links: 0, [what]: 1 } }, { 'out/o1/missing': { missing: [{ path: 'x', what: 'folder', why: 'never_opened' }] } });
      has(at, 'not everything came out');
      hasnt(at, 'all 30,112 files came out');
    }
    // A folder that couldn't be read leaves out all that's in it, and a file only itself.
    const said = async (what) => (await one({ ...DONE, missing: { files: 0, folders: 1, links: 0 } }, { 'out/o1/missing': { missing: [{ path: 'x', what, why: 'not_saved' }] } })).says('out.why.closed');
    assert.ok((await said('folder')) && !(await said('file')));
  });

  await test('one that was ended early says so, and leads to a whole copy', async () => {
    for (const [why, words] of [['place_gone', '"blue drive" was unplugged, and you kept what there was.'], ['ended_early', 'you kept what there was.']]) {
      const at = await one({ ...DONE, done: { files: 11904, bytes: 37 * GB }, missing: { files: 18208, folders: 0, links: 0 } }, { 'out/o1/missing': { missing: [{ path: 'a.jpg', what: 'file', why }], next: 1 } });
      has(at, 'part of a copy is in "Downloads"');
      has(at, words);
      assert.ok(!at.all('.archive-left').length, 'thousands of names aren\'t a list');
      assert.ok(at.all('a').some((el) => el.getAttribute('href') === '/app/archive/?page=out&bundle=b3'));
    }
  });

  await test('with nothing out, no folder is named', async () => {
    const at = await one({ ...DONE, done: { files: 0, bytes: 0 }, missing: { files: 3, folders: 0, links: 0 } }, { 'out/o1/missing': { missing: [{ path: 'a.jpg', what: 'file', why: 'place_gone' }] } });
    has(at, 'nothing came out');
    hasnt(at, 'Downloads');
    hasnt(at, 'missing.txt');
  });

  await test('everything: bundles that stayed behind are named at the end too', async () => {
    const all = { ...DONE, what: 'everything', bundle: undefined, name: 'archive 2027-01-01', bundles: 189 };
    has(await one(all, { places: { places: [] } }), 'all 189 bundles came out');
    const at = await one({ ...all, bundles: 188, not_in: [{ name: 'phone backup', why: 'in_trash' }] }, { places: { places: [] } });
    hasnt(at, 'all 18');
    has(at, "one bundle isn't in it");
    has(at, '"phone backup" was removed from the archive.');
  });

  await test('names that had to change can be looked at', async () => {
    const at = await one({ ...DONE, renamed: 2 }, { 'out/o1/renamed': { renamed: [{ path: 'a:b.txt', now: 'a_b.txt' }, { path: 'c?.txt', now: 'c_.txt' }] } });
    has(at, "2 names couldn't be used as they were.");
    await at.press('button[data-out="names"]');
    has(at, 'it\'s called "a_b.txt" now');
    assert.strictEqual(at.all('.archive-left li').length, 2);
  });

  await test('one that was stopped says what\'s left of it', async () => {
    const at = await one({ state: 'stopped', ended: 'x', part: undefined });
    has(at, 'nothing from it is left in "Downloads".');
    const left = await one({ state: 'stopped', left: 'google, march 2024.part' });
    has(left, 'a folder called "google, march 2024.part" may still be in "Downloads"');
  });

  await test('one that couldn\'t be started says why, and can be asked for again', async () => {
    for (const code of ['damaged', 'no_such_bundle', 'no_room', 'brand_new']) {
      const at = await one({ state: 'refused', code, done: { files: 0, bytes: 0 } });
      has(at, 'nothing was written anywhere.');
      assert.deepStrictEqual(main(at), ['/app/archive/?page=out&bundle=b3']);
      assert.strictEqual(at.text().includes('brand_new'), code === 'brand_new');
    }
  });

  await test('one that\'s gone from the list, or never was, says so', async () => {
    const at = await on('?out=zz');
    has(at, "this isn't here anymore");
    const failed = await on('?out=o1', { out: new Error('down') });
    assert.ok(failed.says('out.failed'));
  });

  await test('seen on another device is as good as seen here', async () => {
    const at = await one(DONE, { 'POST out/o1/seen': refuse('no_such_out', 404) });
    await at.press('button[data-out="ok"]');
    assert.strictEqual(at.url, '/app/archive/?bundle=b3');
  });

  await test('the line under the stars tells of one that waits for the owner', async () => {
    const line = async (out) => (await on('', { now: { ...NOW, out: { id: 'o1', name: 'google, march 2024', ...out } } })).text('.archive-way');
    assert.strictEqual(await line({ why: 'plug_in_place', place: 'p1' }), 'the copy of "google, march 2024" is waiting for "blue drive". plug it back in.');
    assert.strictEqual(await line({ why: 'plug_in_target', target: 'studio disk' }), 'the copy of "google, march 2024" is waiting for "studio disk". plug it back in.');
    assert.strictEqual(await line({ why: 'plug_in_target', target: '/', there: true }), 'the copy of "google, march 2024" is waiting for you.');
    assert.strictEqual(await line({ why: 'make_room', free_up: 59 * GB }), 'the copy of "google, march 2024" is waiting for room. free up 59 GB.');
    for (const why of ['failed', 'brand_new', 'plug_in_target']) assert.strictEqual(await line({ why }), 'the copy of "google, march 2024" is waiting for you.');
    const at = await on('', { now: { ...NOW, out: { id: 'o1', name: 'x', why: 'failed' } } });
    assert.strictEqual(at.one('.archive-way a').getAttribute('href'), '/app/archive/?out=o1');
  });

  // ── where it starts ──
  await test('a bundle, a file and everything each have their way in, and show what\'s under way', async () => {
    const other = { ...OUT, id: 'o2', bundle: 'b4', name: 'old drive 4' };
    const file = { ...OUT, ...AWAY, id: 'o3', what: 'file', file: 412, name: 'beach.jpg' };
    const all = { ...OUT, ...DONE, id: 'o4', what: 'everything', bundle: undefined, name: 'archive 2027-01-01', missing: { files: 1, folders: 0, links: 0 } };
    const outs = { out: { out: [OUT, other, file, all] }, 'bundles/b3/files/412': { id: 412, what: 'file', path: ['2019/beach.jpg'], in: [], size: 4_200_000 } };
    const to = (at, url) => at.all('a').some((el) => el.getAttribute('href') === url);
    const shown = (at) => at.all('a').map((el) => el.getAttribute('href')).filter((url) => url.startsWith('/app/archive/?out='));
    const bundle = await on('?bundle=b3', outs);
    assert.ok(to(bundle, '/app/archive/?page=out&bundle=b3'));
    assert.deepStrictEqual(shown(bundle), ['/app/archive/?out=o1']);
    has(bundle, '37 GB of 96 GB so far');
    // A big file isn't counted before all of it is out. It's under way all the same.
    const big = await on('?bundle=b3', { ...outs, out: { out: [{ ...OUT, done: { files: 0, bytes: 4 * GB } }] } });
    has(big, '4.0 GB of 96 GB so far');
    assert.ok(!big.says('front.way.queued') && (await on('?bundle=b3', { ...outs, out: { out: [{ ...OUT, state: 'queued', done: undefined }] } })).says('front.way.queued'));
    const one_ = await on('?bundle=b3&file=412', outs);
    assert.ok(to(one_, '/app/archive/?page=out&bundle=b3&file=412'));
    assert.deepStrictEqual(shown(one_), ['/app/archive/?out=o3']);
    const kept = await on('?page=kept', outs);
    assert.ok(to(kept, '/app/archive/?page=out&all=1'));
    assert.deepStrictEqual(shown(kept), ['/app/archive/?out=o4']);
    has(kept, "it's done, but something didn't come out.");
    const empty = await on('?page=kept', { ...outs, now: { ...NOW, bar: { of: 0, parts: [{ place: 'p1', name: 'blue drive', there: true }] } } });
    assert.ok(!to(empty, '/app/archive/?page=out&all=1'), 'there is nothing to take out yet');
  });

  await test('nobody is taken off the bundle\'s page by what comes out of it', async () => {
    let bytes = 37;
    const at = await on('?bundle=b3', { out: () => ({ out: [{ ...OUT, done: { files: 11904, bytes: bytes * GB } }] }) });
    const links = at.all('a').map((el) => el.getAttribute('href')).filter((url) => url && !url.startsWith('#') && at.all(`[href="${url}"]`).length === 1 && at.all('.archive-page a').some((el) => el.getAttribute('href') === url));
    assert.ok(links.includes('/app/archive/?out=o1') && links.includes('/app/archive/?page=out&bundle=b3'));
    for (const url of links) {
      bytes += 1;
      at.all('a').find((el) => el.getAttribute('href') === url).focus();
      const rest = at.one('[href="/app/archive/?page=out&bundle=b3"]');
      await at.pass(2100);
      has(at, `${bytes} GB of 96 GB so far`);
      assert.strictEqual(at.doc.activeElement.getAttribute('href'), url);
      assert.ok(at.root.contains(rest), 'the rest of the page is left alone');
    }
    // When something else changes, everything is drawn again, and they're still there.
    let name = B3.name;
    const all = await on('?bundle=b3', { out: { out: [OUT] }, 'bundles/b3': () => ({ ...B3, name }) });
    for (const url of ['/app/archive/?out=o1', '/app/archive/?page=out&bundle=b3']) {
      all.one(`[href="${url}"]`).focus();
      name += ', again';
      await all.pass(31_000);
      has(all, name);
      assert.strictEqual(all.doc.activeElement.getAttribute('href'), url);
      has(all, '37 GB of 96 GB so far');
    }
  });

  await test('what has nothing in it, or never came in, can\'t be taken out', async () => {
    for (const over of [{ not_saved: true }, { what: 'link' }, { what: 'hard_link' }, { what: 'special' }]) {
      const at = await on('?bundle=b3&file=5', { 'bundles/b3/files/5': { id: 5, what: 'file', path: ['x'], in: [], size: 1, ...over } });
      assert.ok(!at.all('a').some((el) => el.getAttribute('href').includes('page=out')), JSON.stringify(over));
    }
    const coming = await on('?bundle=b3', { 'bundles/b3': { ...B3, state: 'saving', saving: { place: 'p1' } } });
    assert.ok(!coming.all('a').some((el) => el.getAttribute('href').includes('page=out')) && !coming.reads('out').length);
  });

  await test('a bundle that\'s still coming out can\'t be removed', async () => {
    const removes = (out) => on('?bundle=b3', { out: { out }, 'bundles/b3/remove': { frees: GB, erased_at: '2027-01-30T12:00:00Z', places: ['p1'] } });
    for (const out of [OUT, { ...OUT, ...AWAY }, { ...OUT, what: 'file', file: 3 }, { ...OUT, what: 'everything', bundle: undefined }, { ...OUT, what: 'lost', bundle: undefined, place: 'p1' }]) {
      const at = await removes([out]);
      await at.press('[data-bundle="remove"]');
      assert.ok(at.says('remove.out.title') && !at.all('[data-bundle="remove_next"]').length, out.what);
      assert.ok(at.all('a').some((el) => el.getAttribute('href') === '/app/archive/?out=o1'));
    }
    for (const out of [[], [{ ...OUT, ...DONE }], [{ ...OUT, state: 'stopped' }], [{ ...OUT, bundle: 'b4' }]]) {
      const at = await removes(out);
      await at.press('[data-bundle="remove"]');
      assert.ok(at.all('[data-bundle="remove_next"]').length === 1);
    }
  });

  await test('with the archive off, neither page asks for anything', async () => {
    for (const search of ['?out=o1', '?page=out&all=1']) {
      const at = await on(search, { now: { archive: 'can_turn_on', key: { state: 'tested' } } });
      assert.ok(!at.reads('out').length && !at.sent.length);
      assert.ok(at.says('about.lede'));
    }
  });

  passed();
})().catch((error) => { console.error(error); process.exit(1); });
