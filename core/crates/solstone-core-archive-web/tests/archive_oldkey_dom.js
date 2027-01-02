// SPDX-License-Identifier: AGPL-3.0-only
// Copyright (c) 2026 sol pbc

// The recovery key was changed: the one sentence about a drive that doesn't
// know it yet, where it's said, and a drive that is ahead of this journal.
const assert = require('assert');
const { test, passed, open, NOW, GB } = require('./archive_page.js');

const BEFORE = '2027-01-10T17:30:00Z';
const P1 = { id: 'p1', name: 'blue drive', kind: 'external', there: true, holds: 189, lacks: 0, size: 8000 * GB, free: 2000 * GB, checked: '2026-12-21', found: {} };
const PARTS = (over = {}) => ({ of: GB, parts: [{ place: 'p1', name: 'blue drive', kind: 'external', there: true, fresh: GB, ...over }] });
const KEPT = [{ before: BEFORE, places: [{ place: 'p1', name: 'blue drive', there: false }] }];
const ONE = [['place', 'blue drive'], ['day', "sun jan 10 '27"]];
const DRIVE = '/app/archive/?place=p1';
const behind = (step, over) => ({ ...NOW, stars: 0, reason: { code: 'earlier_key', place: 'p1' }, next: step, bar: PARTS(over), keep_key: KEPT });
const AHEAD = { ...NOW, stars: 0, reason: { code: 'newer_key', place: 'p1' }, next: { do: 'newer_key', place: 'p1' }, bar: PARTS({ there: false }), newer_key: [{ place: 'p1', name: 'blue drive', there: false }] };

(async () => {
  const on = (search, journal = {}) => open(search, { now: NOW, places: { places: [P1] }, 'places/p1': P1, out: { out: [] }, drives: { drives: [] }, ...journal }).mount();
  const drive = (key, over = {}, journal = {}) => on('?place=p1', { 'places/p1': { ...P1, ...over, key }, ...journal });
  const strip = async (now) => { const at = await on('', { now }); return [at.text('.archive-strip-words'), at.one('[data-archive-to]').getAttribute('href')]; };
  const times = (at, id, args) => { const words = at.words(id, args); return at.text().split(words).length - 1; };
  const acts = (at) => at.all('[data-zone="key"] button').map((el) => el.getAttribute('data-drive'));

  await test('beside the stars, it names the drive and the key to keep, and what to do leads to the drive', async () => {
    const at = await on('', { now: behind({ do: 'plug_in', place: 'p1' }, { there: false }) });
    assert.ok(at.says('why.key.earlier', ONE) && at.says('next.plug', [['place', 'blue drive']]), at.text());
    for (const [now, id] of [[behind({ do: 'plug_in', place: 'p1' }, { there: false }), 'next.plug'], [behind({ do: 'wait' }), 'next.key.moving'], [behind({ do: 'renew_failed', place: 'p1', code: 'place_full' }), 'next.key.see'], [AHEAD, 'next.key.see']]) {
      const [words, href] = await strip(now);
      assert.ok(words.endsWith(at.words(id, id === 'next.plug' ? [['place', 'blue drive']] : undefined)), `${id}: ${words}`);
      assert.strictEqual(href, DRIVE, id);
    }
    assert.ok((await strip(AHEAD))[0].startsWith(at.words('why.key.newer', [['place', 'blue drive']])));
    // With more than one drive, it's the one the reason is about.
    const two = PARTS(); two.parts.push({ place: 'p2', name: 'grey drive', kind: 'external', there: true, fresh: GB });
    assert.strictEqual((await strip({ ...behind({ do: 'wait' }), bar: two }))[1], DRIVE);
    // The journal doesn't always know when a key was replaced, or which drive it is.
    const some = { ...behind({ do: 'wait' }), keep_key: [{ before: null, places: KEPT[0].places }] };
    for (const now of [some, { ...some, keep_key: undefined }]) assert.ok((await strip(now))[0].startsWith(at.words('why.key.earlier.some', [['place', 'blue drive']])));
    for (const now of [{ ...some, keep_key: undefined, bar: { of: GB, parts: [] } }, { ...AHEAD, bar: { of: GB, parts: [] } }]) {
      const [words, href] = await strip(now);
      assert.ok(words.startsWith(at.words('why.unknown')), words);
      assert.strictEqual(href, '/app/archive/?page=kept');
    }
  });

  await test('when a drive can need one of two earlier keys, none of them is the one to let go', async () => {
    const keep_key = [{ before: BEFORE, places: KEPT[0].places }, { before: '2027-01-03T08:00:00Z', places: KEPT[0].places }];
    const [words] = await strip({ ...behind({ do: 'wait' }), keep_key });
    const at = await on('', { now: NOW });
    assert.ok(words.startsWith(at.words('why.key.earlier.several', [['place', 'blue drive']])), words);
    assert.ok(!words.includes('jan'), 'and no date of only one of them');
    const fresh = await strip({ ...NOW, stars: undefined, reason: undefined, next: { do: 'wait' }, bar: PARTS(), keep_key });
    assert.ok(fresh[0].startsWith(at.words('why.key.earlier.several', [['place', 'blue drive']])), fresh[0]);
    // Two from one day have the same date, and so do two without one.
    // The journal groups by the time, so two without one come as one entry.
    const [blue] = KEPT[0].places;
    for (const same of [[BEFORE, '2027-01-10T20:05:00Z'].map((before) => ({ before, places: [blue] })), [{ before: null, places: [blue, blue] }]]) {
      for (const now of [behind({ do: 'wait' }), { ...NOW, stars: undefined, reason: undefined, next: { do: 'wait' }, bar: PARTS() }]) {
        assert.ok((await strip({ ...now, keep_key: same }))[0].startsWith(at.words('why.key.earlier.several', [ONE[0]])));
      }
      // The drive's own page has the stars too, so it isn't said again there.
      // While the archive is off there are none, and it's said once.
      const notes = (page) => page.all('.archive-card--note p').map((el) => el.textContent);
      assert.deepStrictEqual(notes(await on('?place=p1', { now: { ...behind({ do: 'wait' }), keep_key: same } })), []);
      assert.deepStrictEqual(notes(await on('', { now: { archive: 'can_turn_on', key: NOW.key, keep_key: same } })), [at.words('why.key.earlier.several', [ONE[0]])]);
    }
    // Two drives can have one name.
    const named = await strip({ ...behind({ do: 'wait' }), keep_key: [{ before: BEFORE, places: KEPT[0].places }, { before: BEFORE, places: [{ ...KEPT[0].places[0], place: 'p2' }] }] });
    assert.ok(named[0].startsWith(at.words('why.key.earlier', ONE)), named[0]);
    // Two drives that each need one are not one drive that needs two.
    const two = [{ before: BEFORE, places: [...KEPT[0].places, { place: 'p2', name: 'grey drive', there: false }] }];
    for (const now of [behind({ do: 'wait' }), { ...NOW, stars: undefined, reason: undefined, next: { do: 'wait' }, bar: PARTS() }]) {
      assert.ok((await strip({ ...now, keep_key: two }))[0].startsWith(at.words('why.key.earlier', ONE)));
    }
    // On the drive's own page each has its date.
    const own = await on('?place=p1', { now: { ...behind({ do: 'wait' }), keep_key } });
    assert.strictEqual(own.all('.archive-card--note p').length, 2);
  });

  await test('which key it is has a date, also when that was this week', async () => {
    for (const [before, day] of [['2026-12-31T09:00:00Z', 'thu dec 31'], ['2026-12-27T09:00:00Z', 'sun dec 27']]) {
      const at = await on('', { now: { ...behind({ do: 'wait' }), keep_key: [{ before, places: KEPT[0].places }] } });
      assert.ok(at.says('why.key.earlier', [['place', 'blue drive'], ['day', day]]), at.text());
    }
  });

  await test('a new key that nobody confirmed is confirmed where it was made', async () => {
    const at = await on('', { now: { ...NOW, stars: 0, reason: { code: 'key_untested' }, next: { do: 'test_key' }, key: { state: 'none' } } });
    assert.ok(at.says('why.key.unconfirmed') && at.says('next.key.confirm'), at.text());
    assert.deepStrictEqual([at.one('[data-archive-to]').getAttribute('href'), at.one('[data-archive-to]').getAttribute('data-archive-look')], ['/app/backup/', null]);
    const untested = await on('', { now: { ...NOW, stars: 0, reason: { code: 'key_untested' }, next: { do: 'test_key' }, key: { state: 'untested' } } });
    assert.ok(untested.says('why.key.untested') && untested.one('[data-archive-to]').getAttribute('href') === '/app/archive/?page=key');
  });

  await test('it is said once on a page, and never on one about a drive that knows the key', async () => {
    const now = behind({ do: 'plug_in', place: 'p1' }, { there: false });
    const key = { is: 'earlier', waits_for: 'drive', before: BEFORE };
    for (const at of [await drive(key, { there: false }, { now }), await on('?page=key', { now }), await on('?page=off', { now, bundles: { bundles: [], found: 0 } }), await on('?page=kept', { now })]) assert.strictEqual(times(at, 'why.key.earlier', ONE), 1, at.text());
    // The stars name something else first, so the page says it.
    const other = { ...now, reason: { code: 'key_untested' }, next: { do: 'test_key' }, key: { state: 'none' } };
    for (const at of [await drive(key, { there: false }, { now: other }), await on('?page=key', { now: { ...other, key: { state: 'untested' } }, 'key/test': { ask: 'all' } }), await on('?page=off', { now: other, bundles: { bundles: [], found: 0 } })]) assert.strictEqual(times(at, 'why.key.earlier', ONE), 1, at.text());
    const grey = await on('?place=p2', { now: other, 'places/p2': { ...P1, id: 'p2', name: 'grey drive' } });
    assert.strictEqual(times(grey, 'why.key.earlier', ONE), 0);
    const none = await on('?place=p1');
    assert.ok(!none.text('[data-zone="key"]') && !/recovery key/.test(none.text()), none.text());
  });

  await test('with more than one drive, each has its own sentence', async () => {
    const keep_key = [{ before: BEFORE, places: [{ place: 'p1', name: 'blue drive' }, { place: 'p3', name: 'red drive' }] }, { before: null, places: [{ place: 'p0', name: '', state: 'lost' }] }];
    const at = await on('?page=key', { now: { ...NOW, keep_key, key: { state: 'tested', tested: '2027-01-10', due: '2027-01-24' } } });
    for (const name of ['blue drive', 'red drive']) assert.ok(at.says('why.key.earlier', [['place', name], ONE[1]]), at.text());
    assert.ok(at.says('why.key.earlier.some', [['place', at.words('setup.nameless')]]), at.text());
    assert.ok(at.all('a').some((el) => el.getAttribute('href') === '/app/backup/'), 'the key is replaced in backup');
    assert.ok(!(await on('?page=key', { now: { ...NOW, key: { state: 'tested', tested: '2027-01-10', due: '2027-01-24' } } })).text().includes(' know about your new'));
  });

  await test('with the archive off, it is said there and before it is turned off', async () => {
    const was = { place: 'p1', name: 'blue drive', bundles: 3, bytes: GB, since: '2027-01-11' };
    const off = await on('', { now: { archive: 'can_turn_on', key: NOW.key, keep_key: KEPT, was } });
    assert.ok(off.says('why.key.earlier', ONE) && off.says('off.key') && off.says('off.done.again'), off.text());
    const plain = await on('', { now: { archive: 'can_turn_on', key: NOW.key, was } });
    assert.ok(!plain.says('why.key.earlier', ONE) && plain.says('off.key'));
    // The only drive is lost, so no drive was turned off. It can still turn up.
    const lost = { place: 'p1', name: 'blue drive', state: 'lost' };
    const gone = await on('', { now: { archive: 'can_turn_on', key: NOW.key, keep_key: [{ before: BEFORE, places: [lost] }] } });
    assert.ok(gone.says('about.what') && times(gone, 'why.key.earlier', ONE) === 1, gone.text());
    assert.ok((await on('', { now: { archive: 'can_turn_on', key: NOW.key, newer_key: [lost] } })).says('old.newer', [ONE[0]]));
    assert.ok(!(await on('', { now: { archive: 'can_turn_on', key: NOW.key } })).all('.archive-card--note').length);
    // It can't be turned on again with one that this journal can't open.
    const shut = await on('', { now: { archive: 'can_turn_on', key: NOW.key, newer_key: [{ place: 'p1', name: 'blue drive' }], was } });
    assert.ok(shut.says('old.newer', [ONE[0]]) && shut.says('off.key') && !shut.says('off.done.again') && !/plug/.test(shut.text()), shut.text());
    assert.strictEqual(shut.one('a[data-archive-page="setup"]').textContent, shut.words('about.on'), 'another drive can be picked');
    const grey = await on('', { now: { archive: 'can_turn_on', key: NOW.key, newer_key: [{ place: 'p2', name: 'grey drive', state: 'off' }], was } });
    assert.ok(grey.says('old.newer', [['place', 'grey drive']]) && grey.says('off.done.again'), grey.text());
  });

  await test('before anything counts, it is said beside the stars too', async () => {
    const early = (over) => ({ ...NOW, stars: undefined, reason: undefined, bar: PARTS(), waiting: { count: 1, bytes: GB, first: { bundle: 'b1', name: 'old ThinkPad', place_has_it: true, counts_from: '2027-01-20' } }, keep_key: KEPT, ...over });
    for (const [now, id] of [[early({ next: { do: 'renew_failed', place: 'p1' } }), 'next.key.see'], [early({ next: { do: 'wait' }, doing: { what: 'renew', place: 'p1' } }), 'next.key.moving']]) {
      const at = await on('', { now });
      assert.deepStrictEqual(await strip(now), [`${at.words('why.key.earlier', ONE)} ${at.words(id)}`, DRIVE]);
    }
    const newer = early({ keep_key: undefined, newer_key: [{ place: 'p1', name: 'blue drive' }], next: { do: 'newer_key', place: 'p1' } });
    assert.ok((await strip(newer))[0].includes('newer recovery key'));
    // One that isn't used anymore is no reason here, and neither is a leftover.
    for (const over of [{ state: 'off' }, { state: 'lost' }, { opens: true }]) {
      const [words] = await strip(early({ next: { do: 'bring_in' }, keep_key: [{ before: BEFORE, places: [{ ...KEPT[0].places[0], ...over }] }] }));
      assert.ok(!/recovery key/.test(words), words);
    }
    assert.ok(!/recovery key/.test((await strip(early({ next: { do: 'bring_in' }, keep_key: undefined, newer_key: [{ place: 'p1', name: 'blue drive', state: 'off' }] })))[0]));
  });

  await test('where the new key opens everything, only what is left over needs an old one', async () => {
    const keep_key = [{ before: BEFORE, places: [{ place: 'p1', name: 'blue drive', there: true, opens: true }] }];
    for (const [code, buttons] of [['place_failing', ['try_again']], ['damaged', []]]) {
      const at = await drive({ is: 'earlier', waits_for: null, opens: true, code }, {}, { now: { ...NOW, keep_key } });
      assert.ok(at.says('old.part', [ONE[0]]) && !at.says('why.key.earlier', ONE) && !at.says('old.failed') && !at.says('bundle.last.other') && !at.text().includes(code), at.text());
      assert.deepStrictEqual(acts(at), buttons, code);
      const twice = await drive({ is: 'earlier', waits_for: null, opens: true, code }, {}, { now: { ...NOW, keep_key: [...keep_key, { ...keep_key[0], before: '2026-06-02T17:30:00Z' }] } });
      assert.strictEqual(times(twice, 'old.part', [ONE[0]]), 1, twice.text());
    }
  });

  await test('when the drive could not be updated, it can be tried again, once', async () => {
    const at = await drive({ is: 'earlier', waits_for: null, code: 'place_full' }, {}, { 'POST places/p1/try_again': {} });
    assert.ok(at.says('old.failed'), at.text());
    assert.deepStrictEqual(acts(at), ['try_again']);
    await at.press('button[data-drive="try_again"]');
    assert.deepStrictEqual(at.sent.map(([name]) => name).filter((name) => name.startsWith('POST')), ['POST places/p1/try_again']);
    assert.ok(!acts(at).length && at.says('bundle.asked'), at.text());
    assert.ok(at.all('button[data-drive="check"]').length === 1 && !at.all('[data-zone="check"] [role="status"]').length, "the check wasn't asked for");
    const other = await drive({ is: 'earlier', waits_for: null, code: 'zzz_code' });
    assert.ok(other.text().includes('zzz_code') && !other.says('old.failed') && acts(other).length === 1);
    const unheard = await drive({ is: 'earlier', waits_for: null, code: 'place_failing' }, {}, { 'POST places/p1/try_again': new Error('no answer') });
    await unheard.press('button[data-drive="try_again"]');
    assert.ok(unheard.says('bundle.unsent') && acts(unheard).length === 1, unheard.text());
    // One that only waits has nothing to press, and a lost one isn't waited for.
    assert.deepStrictEqual(acts(await drive({ is: 'earlier', waits_for: 'drive', before: BEFORE }, { there: false })), []);
    assert.deepStrictEqual(acts(await drive({ is: 'earlier', waits_for: null, code: 'place_full' }, { state: 'lost', there: false })), []);
    // It failed, and now it waits for something else first.
    for (const waits_for of ['drive', 'test']) {
      const waiting = await drive({ is: 'earlier', waits_for, code: 'place_full' });
      assert.ok(!acts(waiting).length && !waiting.says('old.failed'), waiting.text());
    }
  });

  await test('the page moves on once the drive knows the new key', async () => {
    let key = { is: 'earlier', waits_for: null, code: 'place_full' };
    const at = await on('?place=p1', { 'places/p1': () => ({ ...P1, key }), 'POST places/p1/try_again': () => { key = undefined; return {}; } });
    await at.press('button[data-drive="try_again"]');
    await at.pass(3_100);
    assert.ok(!at.says('old.failed') && !at.says('bundle.asked'), at.text());
    // It can fail for another reason, and then it can be tried again right away.
    let code = 'place_full';
    const again = await on('?place=p1', { 'places/p1': () => ({ ...P1, key: { is: 'earlier', waits_for: null, code } }), 'POST places/p1/try_again': () => { code = 'place_failing'; return {}; } });
    await again.press('button[data-drive="try_again"]');
    await again.pass(3_100);
    assert.deepStrictEqual(acts(again), ['try_again'], again.text());
  });

  await test('a bundle that waits for it says so, and goes on by itself', async () => {
    const saving = (why) => ({ id: 'b1', name: 'old ThinkPad', state: 'saving', saving: { place: 'p1', done: { files: 0, bytes: 0 }, of: { files: 3, bytes: GB }, waits: { why, place: 'p1', can: [] } }, places: [{ place: 'p1', name: 'blue drive', there: true }] });
    const at = await on('?bundle=b1', { 'bundles/b1': saving('new_key') });
    assert.ok(at.says('bundle.wait.key.title', [['place', 'blue drive']]) && at.says('bundle.wait.key') && !at.text().includes('new_key'), at.text());
    const newer = await on('?bundle=b1', { 'bundles/b1': saving('newer_key') });
    assert.ok(newer.says('bundle.wait.newer.title', [['place', 'blue drive']]) && newer.says('old.newer', [['place', 'blue drive']]) && !newer.text().includes('newer_key'), newer.text());
    const taken = await on('?bundle=b1', { 'bundles/b1': saving('taken_over') });
    assert.ok(taken.says('why.taken', [['place', 'blue drive']]) && !taken.says('bundle.wait.newer.title', [['place', 'blue drive']]) && !taken.text().includes('taken_over') && !taken.all('.archive-card--needs p').some((el) => !el.textContent.trim()), taken.text());
    for (const one of [newer, taken]) assert.ok(one.all('.archive-card--needs a').some((el) => el.getAttribute('href') === DRIVE), 'what to do is on the page of the drive');
    assert.ok(!at.all('.archive-card--needs a').length);
    // It was tried and couldn't be done, so it doesn't go on by itself.
    const stuck = await on('?bundle=b1', { 'bundles/b1': saving('new_key'), now: behind({ do: 'renew_failed', place: 'p1', code: 'place_full' }) });
    assert.ok(stuck.says('old.failed') && !stuck.says('bundle.wait.key') && stuck.all('.archive-card--needs a').some((el) => el.getAttribute('href') === DRIVE), stuck.text());
    for (const why of ['new_key', 'newer_key', 'taken_over']) {
      const front = await on('', { now: { ...NOW, waiting: { count: 1, needs_you: 1, bytes: GB, first: { bundle: 'b1', name: 'old ThinkPad', why } } } });
      assert.ok(front.text().includes('1 bundle is waiting for you.') && !front.says('way.place', [['bundle', 'old ThinkPad']]), front.text());
    }
  });

  // ── a journal that's older than the drive ──
  await test('a drive with a newer key is never called another one, or unplugged, and can be opened without this journal', async () => {
    const at = await on('?place=p1', { now: AHEAD, 'places/p1': { ...P1, there: false, seen: '2026-12-30', amber: '2026-12-22', red: '2026-12-23', key: { is: 'newer' } } });
    assert.ok(at.says('old.newer', [['place', 'blue drive']]), at.text());
    assert.ok(at.all('[data-zone="key"] a').some((el) => el.getAttribute('href') === '/app/archive/api/key/instructions'));
    assert.ok(!/plug/.test(at.text()) && !at.says('drive.check.what') && !at.says('drive.over') && !at.all('button[data-drive="check"]').length, at.text());
    const setup = await on('?page=setup', { now: { archive: 'can_turn_on', key: NOW.key }, drives: { drives: [{ drive: 1, name: 'blue drive', refused: 'newer_key' }] } });
    assert.ok(setup.says('setup.refused.newer') && !setup.says('setup.refused.other.journal'), setup.text());
    const chosen = await on('?page=setup', { now: { archive: 'can_turn_on', key: NOW.key }, drives: { drives: [] }, 'places/new': { state: 'failed', try: 1, drive: 'd1', name: 'blue drive', steps: [], code: 'newer_key' } });
    assert.ok(chosen.says('setup.refused.newer'), chosen.text());
    const P = { place: 'p1', name: 'blue drive', kind: 'external', there: false, state: 'saved' };
    const B = { id: 'b1', name: 'old ThinkPad', state: 'in_archive', stars: 0, places: [P], files: 3, bytes: GB, groups: [], left: 0 };
    for (const [search, journal] of [['?page=kept', {}], ['?bundle=b1', { 'bundles/b1': B }]]) {
      assert.ok(!(await on(search, { now: AHEAD, ...journal })).says('kept.away'), search);
      assert.ok((await on(search, { now: { ...NOW, bar: PARTS({ there: false }) }, ...journal })).says('kept.away'), search);
    }
    for (const [code, id] of [['newer_key', 'bundle.last.locked'], ['taken_over', 'bundle.last.taken']]) {
      const last = await on('?bundle=b1', { now: AHEAD, 'bundles/b1': { ...B, last: { ask: 'import', code } } });
      assert.ok(last.says(id) && !last.text().includes(code), last.text());
    }
    // Off and on again with that drive wouldn't work, so that isn't promised.
    const off = (now) => on('?page=off', { now, bundles: { bundles: [], found: 0 } });
    const promise = 'turn it on with the same drive';
    assert.ok(!(await off(AHEAD)).text().includes(promise) && (await off(NOW)).text().includes(promise));
    const parts = { parts: [{ part: 'g1', name: 'Takeout', kind: 'photos', bytes: GB, files: 3 }], from: { is: 'place', place: 'p1', there: false } };
    const from = (now) => on('?bundle=b1&page=import', { now, 'bundles/b1': B, 'bundles/b1/parts': parts });
    assert.ok(!(await from(AHEAD)).says('parts.away', [['place', 'blue drive']]));
  });

  await test('what was being taken out of it stops there, and may be the only copy', async () => {
    const out = { id: 'o1', what: 'bundle', bundle: 'b1', name: 'old ThinkPad', state: 'waits', to: { path: '/home/jo/Downloads', folder: 'Downloads' }, since: BEFORE, done: { files: 4, bytes: GB }, of: { files: 9, bytes: 2 * GB },
      missing: { files: 0, folders: 0, links: 0 }, renamed: 0, bundles: 1, not_in: [], part: 'old ThinkPad.part', waits: { why: 'newer_key', place: 'p1', place_name: 'blue drive', can: ['finish'] } };
    const does = (at) => at.all('button[data-out]').map((el) => el.getAttribute('data-out'));
    const at = await on('?out=o1', { out: { out: [out] }, 'bundles/b1': { id: 'b1', name: 'old ThinkPad', state: 'in_archive', places: [{ place: 'p1', name: 'blue drive', there: true }] } });
    assert.ok(at.says('bundle.wait.newer.title', [['place', 'blue drive']]) && at.says('old.newer', [['place', 'blue drive']]) && !/plug|newer_key/.test(at.text()), at.text());
    assert.ok(does(at).includes('keep') && !does(at).includes('try_again'), does(at).join());
    const taken = await on('?out=o1', { out: { out: [{ ...out, waits: { ...out.waits, why: 'taken_over' } }] }, 'bundles/b1': { id: 'b1', name: 'old ThinkPad', state: 'in_archive', places: [{ place: 'p1', name: 'blue drive', there: true }] } });
    assert.ok(taken.says('why.taken', [['place', 'blue drive']]) && !taken.says('bundle.wait.newer.title', [['place', 'blue drive']]) && !/plug|taken_over/.test(taken.text()), taken.text());
    assert.ok(does(taken).includes('keep') && !does(taken).includes('try_again'), does(taken).join());
    for (const one of [at, taken]) {
      await one.press('button[data-out="stop"]');
      assert.ok(one.says('out.stop.last.title') && !one.says('out.stop.last', [['place', 'blue drive']]), one.text());
    }
  });

  passed();
})().catch((error) => { console.error(error); process.exit(1); });
