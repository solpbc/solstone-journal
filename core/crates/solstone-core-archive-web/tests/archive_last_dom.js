// SPDX-License-Identifier: AGPL-3.0-only
// Copyright (c) 2026 sol pbc

// Choosing what to import, a drive and its check, and removing a bundle, each
// as part of the whole view. An answer that takes a write is named `POST …`.
const assert = require('assert');
const fs = require('fs');
const path = require('path');
const { test, passed, refuse, open, row, listed, later, B3, NOW, GB } = require('./archive_page.js');

const OWN = path.join(__dirname, '../assets/static');
const ROWS = '[data-zone="rows"] li';
const TAKEOUT = { file: 3, name: 'takeout-001.zip', path: 'takeout-001.zip', inside: [], size: 2 * GB, importer: 'google_takeout' };
const CALENDAR = { file: 5120, name: 'calendar.ics', path: 'Takeout/calendar.ics', inside: ['takeout-002.zip'], size: 88100, importer: 'ics', import: '20270102_081200' };
const CHATS = { file: 7, name: 'chats.zip', path: 'older/chats.zip', inside: [], size: 9000, importer: 'chatgpt', bringing: true };
const NAMES = { google_takeout: 'Google Takeout', ics: 'Calendar', chatgpt: 'ChatGPT' };
const AT_P1 = { is: 'place', place: 'p1', there: true };
const PARTS = { parts: [TAKEOUT, CALENDAR, CHATS], names: NAMES, not_asked: { count: 0, first: [] }, from: AT_P1 };
const P1 = { id: 'p1', name: 'blue drive', kind: 'external', there: true, added: '2026-12-01T09:00:00Z', seen: '2026-12-31T09:00:00Z', size: 4000 * GB, free: 1000 * GB, holds: 3, lacks: 0, checked: '2026-12-20', amber: '2027-03-20', red: '2027-06-20' };
const FOUND = { at: '2026-12-20', unreadable: [], no_key: [], no_record: [] };

(async () => {
  const around = { bundles: listed(() => [row(3, B3), row(4)]), 'bundles/b3': B3, shared: { bundles: [], pairs: [] }, out: { out: [] } };
  const on = (search, journal = {}) => open(search, { ...around, 'bundles/b3/parts': PARTS, 'places/p1': P1, ...journal }).mount();
  const choose = (parts, journal = {}) => on('?bundle=b3&page=import', { 'bundles/b3/parts': parts, ...journal });
  const drive = (over, journal = {}) => on('?place=p1', { 'places/p1': { ...P1, ...over }, ...journal });
  const buttons = (at, name) => at.all(`button[data-${name}]`).map((one) => one.getAttribute(`data-${name}`));

  // ── choosing what to import ──
  await test('each export has its own row, with a button, a word or a link', async () => {
    const at = await choose(PARTS);
    const rows = at.all(ROWS);
    assert.deepStrictEqual(rows.map((one) => one.querySelector('b').textContent), ['takeout-001.zip', 'calendar.ics', 'chats.zip']);
    assert.deepStrictEqual(rows.map((one) => ['button', 'a', '[role="status"]'].filter((what) => one.querySelector(what))), [['button'], ['a'], ['[role="status"]']]);
    assert.strictEqual(rows[1].querySelector('a').getAttribute('href'), '/app/import/20270102_081200');
    assert.ok(['Google Takeout', 'Calendar', 'ChatGPT'].every((name, n) => rows[n].textContent.includes(name)));
    assert.ok(rows[1].textContent.includes('takeout-002.zip') && rows[1].textContent.includes('Takeout') && rows[2].textContent.includes('older'));
    assert.ok(at.one('button[data-part]').getAttribute('aria-label').includes('takeout-001.zip') && rows[1].querySelector('a').getAttribute('aria-label').includes('calendar.ics'));
    assert.ok(!at.says('parts.source') && at.says('parts.what') && at.text('.archive-strip').length);
  });

  await test('an import is asked for once, and whoever pressed it stays on it until it can be opened', async () => {
    const slow = later();
    let parts = PARTS;
    const at = await choose(() => parts, { 'POST bundles/b3/import': () => slow.promise });
    const pressed = at.one('button[data-part]');
    await at.press(pressed);
    at.fire('click', at.one('#archive-part-3'));
    await at.settle();
    assert.deepStrictEqual(at.sent, [['POST bundles/b3/import', { files: [3] }]]);
    assert.ok(!at.all('button[data-part]').length && at.doc.activeElement.getAttribute('id') === 'archive-part-3');
    // What was read before the journal had the wish doesn't know of it.
    await at.pass(4_100);
    assert.ok(at.reads('bundles/b3/parts').length > 1 && !at.all('button[data-part]').length);
    parts = { ...PARTS, parts: [{ ...TAKEOUT, bringing: true }, CALENDAR, CHATS] };
    slow.done({});
    await at.pass(3100);
    parts = { ...PARTS, parts: [{ ...TAKEOUT, import: '20270102_090000' }, CALENDAR, CHATS] };
    await at.pass(3100);
    assert.deepStrictEqual([at.doc.activeElement.getAttribute('id'), at.doc.activeElement.getAttribute('href')], ['archive-part-3', '/app/import/20270102_090000']);
    assert.strictEqual(at.sent.length, 1);
  });

  await test('with its drive away nothing can be imported, and it can again when the drive is back', async () => {
    let from = { ...AT_P1, there: false };
    const at = await choose(() => ({ ...PARTS, parts: [TAKEOUT, CALENDAR], from }));
    assert.ok(!at.all('button[data-part]').length && at.all(ROWS).length === 2);
    assert.ok(at.says('parts.away', [['place', 'blue drive']]));
    const up = at.one('[data-archive-up]');
    up.focus();
    from = AT_P1;
    await at.pass(10_100);
    assert.ok(at.all('button[data-part]').length === 1 && at.doc.activeElement === up && !at.says('parts.away', [['place', 'blue drive']]));
    // Nobody knows of a drive, so nobody is told to plug one in.
    from = { is: 'place', there: false };
    await at.pass(30_100);
    assert.ok(!at.all('button[data-part]').length && at.says('parts.part') && !at.text('.archive-card--note').includes('blue drive'));
  });

  await test('while it is being saved it is read from the original, and the page says so', async () => {
    const at = await choose({ ...PARTS, from: { is: 'source' } }, { 'bundles/b3': { ...B3, state: 'saving', saving: { place: 'p1' } } });
    assert.ok(at.all('button[data-part]').length === 1 && at.says('parts.source') && at.says('parts.what.coming') && !at.says('parts.what'));
    const all = await choose({ ...PARTS, parts: [CALENDAR], from: { is: 'source' } });
    assert.ok(!all.says('parts.source'));
  });

  await test('each way it can be refused is said, and another try takes that away', async () => {
    const said = { place_gone: 'parts.refused.place', no_room: 'parts.refused.room', getting_ready: 'parts.refused.ready', source_gone: 'bundle.last.source', file_changed: 'bundle.last.changed', needs_password: 'parts.why.password', something_new: 'bundle.refused.now' };
    for (const [code, sentence] of Object.entries(said)) {
      const at = await choose(PARTS, { 'POST bundles/b3/import': refuse(code) });
      await at.press('button[data-part]');
      assert.ok(at.says(sentence) && at.all('[role="alert"]').length === 1 && at.all('button[data-part]').length === 1, code);
      at.journal['POST bundles/b3/import'] = {};
      await at.press('button[data-part]');
      assert.ok(!at.all('[role="alert"]').length, code);
    }
    const lost = await choose(PARTS, { 'POST bundles/b3/import': new Error('offline') });
    await lost.press('button[data-part]');
    assert.ok(lost.says('bundle.unsent'));
  });

  await test('that the drive is gone is not said once it is back', async () => {
    let from = AT_P1;
    const at = await choose(() => ({ ...PARTS, parts: [TAKEOUT], from }), { 'POST bundles/b3/import': refuse('place_gone') });
    await at.press('button[data-part]');
    assert.ok(at.says('parts.refused.place'));
    from = { ...AT_P1, there: false };
    await at.pass(30_100);
    assert.ok(at.says('parts.refused.place') && !at.all('button[data-part]').length);
    from = AT_P1;
    await at.pass(10_100);
    assert.ok(!at.says('parts.refused.place') && at.all('button[data-part]').length === 1);
  });

  await test('one that is an import already gets its link, and nothing is said to have gone wrong', async () => {
    let parts = PARTS;
    const at = await choose(() => parts, { 'POST bundles/b3/import': () => { parts = { ...PARTS, parts: [{ ...TAKEOUT, import: '20270101_101010' }] }; return refuse('already_imported', 409, { import: '20270101_101010' }); } });
    await at.press('button[data-part]');
    assert.ok(!at.all('[role="alert"]').length && at.one('#archive-part-3').getAttribute('href') === '/app/import/20270101_101010');
  });

  await test('an import that could not be made ready is told by its file, until ok is pressed, on both pages', async () => {
    const codes = { place_gone: 'bundle.last.place', file_changed: 'bundle.last.import.changed', no_room: 'bring.refused.room', source_gone: 'bundle.last.source' };
    for (const page of ['?bundle=b3&page=import', '?bundle=b3']) {
      for (const [code, sentence] of Object.entries(codes)) {
        const at = await on(page, { 'bundles/b3': { ...B3, last: { ask: 'import', file: 3, name: 'takeout-001.zip', code } } });
        assert.ok(at.says(sentence) && at.says('bundle.last.import.named', [['name', 'takeout-001.zip']]), `${page} ${code}`);
      }
      let bundle = { ...B3, last: { ask: 'import', code: 'sunspots' } };
      const at = await on(page, { 'bundles/b3': () => bundle, 'POST bundles/b3/seen': () => { bundle = B3; return {}; } });
      assert.ok(at.text('.archive-code') === 'sunspots' && at.says('bundle.last.import') && at.says('bundle.last.other'));
      await at.press('[data-bundle="seen"]');
      assert.ok(!at.all('.archive-code').length && at.sent.length === 1, page);
    }
    // What went wrong with the bundle itself is told on its own page.
    const other = await choose(PARTS, { 'bundles/b3': { ...B3, last: { ask: 'finish_without', code: 'place_gone' } } });
    assert.ok(!other.all('.archive-card--needs').length);
  });

  await test('the way to importing counts what is there, and comes by itself', async () => {
    const way = (at) => at.all('a').filter((one) => one.getAttribute('href') === '/app/archive/?bundle=b3&page=import').map((one) => one.textContent);
    const at = await on('?bundle=b3');
    assert.deepStrictEqual(way(at), [at.words('parts.go')]);
    assert.ok(at.says('parts.done', [['done', '1'], ['all', '3']]));
    const none = await on('?bundle=b3', { 'bundles/b3/parts': { ...PARTS, parts: [] } });
    assert.deepStrictEqual(way(none), []);
    // The password wasn't saved, so the journal can't open it again.
    const shut = await on('?bundle=b3&page=import', { 'bundles/b3/parts': { ...PARTS, parts: [{ ...TAKEOUT, needs_password: true }, { ...TAKEOUT, file: 4 }], not_asked: { count: 1, first: [{ file: 9, name: 'in.zip', why: 'needs_password' }] } } });
    const unsaved = shut.words('parts.why.password');
    assert.ok(shut.text('[data-zone="rows"]').includes(unsaved) && shut.text('.archive-left').includes(unsaved));
    assert.deepStrictEqual(shut.all('button').map((one) => one.getAttribute('data-part')).filter(Boolean), ['4']);
    // Only what can still be imported counts, and when that's nothing it says why.
    const LOCKED = { ...TAKEOUT, needs_password: true };
    const some = await on('?bundle=b3', { 'bundles/b3/parts': { ...PARTS, parts: [LOCKED, { ...TAKEOUT, file: 4 }] } });
    assert.ok(some.says('parts.count', [['count_quantity', 1], ['count', '1']]) && way(some).includes(some.words('parts.go')));
    const two = [['count_quantity', 2], ['count', '2']];
    const nothing = { ...PARTS, parts: [LOCKED, { ...LOCKED, file: 4 }], from: { is: 'place', place: 'p1', there: false } };
    const dead = await on('?bundle=b3', { 'bundles/b3/parts': nothing });
    assert.ok(dead.says('parts.locked', two));
    assert.deepStrictEqual(way(dead), []);
    const begun = await on('?bundle=b3', { 'bundles/b3/parts': { ...PARTS, parts: [{ ...LOCKED, import: '20270101_101010' }, { ...LOCKED, file: 4 }, { ...LOCKED, file: 5 }] } });
    assert.ok(begun.says('parts.done', [['done', '1'], ['all', '3']]));
    const none_of = await on('?bundle=b3&page=import', { 'bundles/b3/parts': nothing });
    assert.ok(none_of.says('parts.locked', two) && !none_of.says('parts.none') && !none_of.says('parts.what') && !none_of.all('button[data-part]').length);
    const left = await on('?bundle=b3', { 'bundles/b3/parts': { ...PARTS, parts: [], not_asked: { count: 3, first: [{ file: 9, name: 'huge.zip', why: 'too_big' }, { file: 10, name: 'odd.zip', why: 'sunspots' }] } } });
    assert.deepStrictEqual(way(left), [left.words('parts.go.left')]);
    await left.press(left.all('a').find((one) => one.getAttribute('href') === '/app/archive/?bundle=b3&page=import'));
    assert.ok(left.text('.archive-left').includes('huge.zip') && left.says('parts.why.big') && left.says('parts.why.other') && left.says('parts.none'));
    assert.ok(/1/.test(left.text('[data-zone="end"] p')));

    // Nobody knows yet, then the save goes on, and then the exports are known.
    const saving = { ...B3, state: 'saving', saving: { place: 'p1' } };
    const coming = await on('?bundle=b3', { 'bundles/b3': saving, 'bundles/b3/parts': refuse('getting_ready') });
    assert.deepStrictEqual(way(coming), []);
    coming.journal['bundles/b3/parts'] = { ...PARTS, from: { is: 'source' } };
    await coming.pass(4_100);
    assert.deepStrictEqual(way(coming), [coming.words('parts.go')]);
    // One that is in the archive is hardly read again, and its exports come anyway.
    const still = await on('?bundle=b3', { 'bundles/b3/parts': refuse('getting_ready') });
    still.journal['bundles/b3/parts'] = PARTS;
    await still.pass(8_100);
    assert.deepStrictEqual([way(still).length, still.reads('bundles/b3').length], [1, 1]);
    // One that is only being read has none to ask for.
    const reading = await on('?bundle=b3', { 'bundles/b3': { ...B3, state: 'reading' } });
    assert.ok(!reading.reads('bundles/b3/parts').length && !way(reading).length);
  });

  await test('the page waits for the journal to find the exports, and says when it cannot', async () => {
    const at = await choose(refuse('getting_ready'));
    assert.ok(at.says('parts.ready') && !at.all(ROWS).length);
    at.journal['bundles/b3/parts'] = PARTS;
    await at.pass(8_100);
    assert.ok(at.all(ROWS).length === 3 && !at.says('parts.ready'));
    const failed = await choose(new Error('offline'));
    assert.ok(failed.says('parts.failed'));
    failed.journal['bundles/b3/parts'] = PARTS;
    await failed.press('[data-part="again"]');
    assert.strictEqual(failed.all(ROWS).length, 3);
    const gone = await choose(refuse('no_such_bundle', 404), { 'bundles/b3': refuse('no_such_bundle', 404) });
    assert.ok(gone.says('bundle.gone.title') && !gone.all(ROWS).length);
  });

  await test('being imported is never told as being in the journal', async () => {
    const bundle = (imported) => on('?bundle=b3', { 'bundles/b3': { ...B3, parts: { count: 3, imported } } });
    assert.strictEqual((await bundle(0)).text(), (await bundle(3)).text());
    for (const file of ['parts.js', 'lock.js', 'bundle.js', 'list.js', 'inside.js', 'look.js']) {
      const lines = fs.readFileSync(path.join(OWN, file), 'utf8').split('\n').filter((one) => /\bimported\b/.test(one.replace(/\/\/.*$/, '')));
      assert.ok(lines.every((one) => /already_imported|JSON\.stringify/.test(one)), `${file}: ${lines.join(' ')}`);
    }
  });

  await test('from a bundle to its import and back', async () => {
    const at = await on('?bundle=b3', { 'POST bundles/b3/import': {} });
    at.view.scrollY = 80;
    await at.link(at.words('parts.go'));
    assert.strictEqual(at.url, '/app/archive/?bundle=b3&page=import');
    await at.press('button[data-part]');
    at.journal['bundles/b3/parts'] = { ...PARTS, parts: [{ ...TAKEOUT, import: '20270102_090000' }] };
    await at.pass(4_100);
    await at.press('#archive-part-3');
    assert.deepStrictEqual(at.left, ['/app/import/20270102_090000']);
    const slow = later();
    at.journal['bundles/b3/parts'] = () => slow.promise;
    await at.press('[data-archive-up]');
    slow.done(PARTS);
    await at.settle();
    assert.deepStrictEqual([at.url, at.view.scrollY, at.doc.activeElement.textContent], ['/app/archive/?bundle=b3', 80, at.words('parts.go')]);
  });

  // ── a drive ──
  const RUNNING = { state: 'running', done: 2 * GB, of: 50 * GB };
  const CUT = { state: 'cut_off', done: 2 * GB, of: 50 * GB };
  const far = [['done', '2.0 GB'], ['size', '50 GB']];
  // What's said, what isn't, and what can be pressed.
  const STANDS = {
    'nothing on it yet': [{ holds: 0, checked: undefined, amber: undefined, red: undefined }, [], ['drive.checked', 'drive.by', 'drive.check.title', 'drive.found.title'], []],
    'back, and not read whole yet': [{ holds: 0, lacks: 3, checked: undefined, amber: undefined, red: undefined }, ['drive.check.title'], ['drive.checked', 'drive.by', 'drive.found.title'], ['check']],
    fresh: [{ found: FOUND }, ['drive.there', 'drive.checked', 'drive.by', 'drive.check.what'], ['drive.due', 'drive.over', 'drive.lacks'], ['check']],
    'due today': [{ amber: '2026-12-31' }, ['drive.by'], ['drive.due'], ['check']],
    due: [{ amber: '2026-12-30' }, ['drive.due'], ['drive.by', 'drive.over'], ['check']],
    'overdue, and counting less': [{ amber: '2026-09-30', red: '2026-12-30' }, ['drive.over'], ['drive.due'], ['check']],
    'overdue inside the computer': [{ kind: 'internal', amber: '2026-09-30', red: '2026-12-30' }, ['drive.over.inside', 'kept.inside'], ['drive.over', 'kept.external'], ['check']],
    running: [{ check: RUNNING }, ['drive.check.running', ['drive.check.far', far]], ['drive.check.what'], ['stop']],
    'waiting its turn': [{ check: { state: 'running' } }, ['drive.check.turn'], [], ['stop']],
    'running and away': [{ check: RUNNING, there: false }, ['drive.check.away'], [['drive.check.far', far]], ['stop']],
    'running while it is quiet': [{ check: RUNNING, quiet: true }, ['bundle.quiet'], [], []],
    'cut off': [{ check: CUT }, [['drive.check.cut', far]], ['drive.check.what'], ['check']],
    'cut off before it began': [{ check: { state: 'cut_off' } }, ['drive.check.cut.short'], [], ['check']],
    'cut off and away': [{ check: CUT, there: false }, [['drive.check.cut', far], 'drive.check.plug.on'], ['drive.there'], []],
    away: [{ there: false }, ['drive.check.plug', ['drive.seen', [['day', 'today']]]], ['drive.there'], []],
    failed: [{ last: { ask: 'check', code: 'place_gone' } }, ['drive.check.failed', 'bundle.last.place'], ['bundle.last.other'], ['check']],
    'failed for a reason nobody knows': [{ last: { ask: 'check', code: 'sunspots' } }, ['bundle.last.other'], [], ['check']],
    'asked for something else before': [{ last: { ask: 'name', code: 'sunspots' } }, [], ['drive.check.failed'], ['check']],
    'checked again after it failed': [{ check: RUNNING, last: { ask: 'check', code: 'place_gone' } }, ['drive.check.running'], ['drive.check.failed'], ['stop']],
    lost: [{ state: 'lost', since: '2026-12-30', there: false }, ['drive.lost'], ['drive.check.title', 'drive.free', 'drive.check.plug'], []],
    'without some of it': [{ lacks: 2 }, ['drive.lacks'], [], ['check']],
  };
  for (const [name, [over, said, unsaid, acts]] of Object.entries(STANDS)) {
    await test(`a drive that is ${name}`, async () => {
      const at = await drive(over);
      const says = (one) => (Array.isArray(one) ? at.says(...one) : at.all('dt, h2, p, h1, span').some((el) => el.textContent.replace(/\s+/g, ' ').trim() === at.words(one)));
      said.forEach((one) => assert.ok(says(one), `says ${one} in ${at.text()}`));
      unsaid.forEach((one) => assert.ok(!says(one), `doesn't say ${one} in ${at.text()}`));
      assert.deepStrictEqual(buttons(at, 'drive').filter((one) => !['name', 'lost'].includes(one)), acts);
      assert.strictEqual(buttons(at, 'drive').includes('lost'), over.state !== 'lost');
      assert.strictEqual(at.text('.archive-code'), said.includes('bundle.last.other') ? 'sunspots' : '');
      assert.ok(at.all('h1').length === 1 && at.text('h1') === 'blue drive' && at.text('.archive-strip').length);
    });
  }

  await test('all of it could be read back only where nothing is listed', async () => {
    const clean = await drive({ found: FOUND });
    const all = ['drive.found.all', [['day', 'sun dec 20']]];
    assert.ok(clean.says(...all));
    const names = { b3: 'google, march 2024', b4: 'stick' };
    const ways = {
      files: [{ unreadable: [{ bundle: 'b3', files: 1 }] }, ['drive.found.files', clean.window.SolArchiveLook.counted(1)], 1],
      'nobody knows which': [{ unreadable: [{ bundle: 'b3', files: 0 }] }, ['drive.found.part', [['names', 'google, march 2024']]], 0],
      'no number': [{ unreadable: [{ bundle: 'b3' }] }, ['drive.found.part', [['names', 'google, march 2024']]], 0],
      key: [{ unreadable: [{ bundle: 'b3', files: 0 }], no_key: ['b3'] }, ['drive.found.key', [['names', 'google, march 2024']]], 0],
      record: [{ no_record: ['b4'] }, ['drive.found.record', [['names', 'stick']]], 0],
    };
    for (const [way, [found, sentence, links]] of Object.entries(ways)) {
      const at = await drive({ found: { ...FOUND, ...found, names } });
      const zone = at.text('[data-zone="bad"]');
      assert.ok(at.says(...sentence), `${way}: ${zone}`);
      // What to do about it is on the page with the files, where there is one.
      const again = ['nobody knows which', 'no number', 'key'].includes(way);
      assert.ok(at.says('drive.found.again') === again, `${way}: ${zone}`);
      assert.ok(!at.says(...all) && at.all('[data-zone="bad"] a').length === links && at.all('[data-zone="bad"] p, [data-zone="bad"] li').length === 1 + again, `${way}: ${zone}`);
    }
    const both = await drive({ found: { ...FOUND, unreadable: [{ bundle: 'b3', files: 0 }], no_record: ['b4'], names } });
    const card = both.text('[data-zone="bad"]');
    assert.ok(card.indexOf(both.words('drive.found.again')) < card.indexOf(both.words('drive.found.record', [['names', 'stick']])) && both.says('drive.found.again'));
    // Nothing can come in to a drive that isn't there.
    const away = await drive({ there: false, found: { ...FOUND, unreadable: [{ bundle: 'b3', files: 0 }], names } });
    assert.ok(away.says('drive.found.part', [['names', 'google, march 2024']]) && !away.says('drive.found.again'));
    // Until those two are settled a check doesn't help, so none is due.
    const held = await drive({ amber: '2026-01-01', red: '2026-02-01', found: { ...FOUND, no_key: ['b3'], names } });
    assert.ok(!held.says('drive.over') && !held.says('drive.due'));
    // A bundle whose name is gone is still told.
    const nameless = await drive({ found: { ...FOUND, unreadable: [{ bundle: 'b3', files: 4 }] } });
    assert.ok(nameless.all('[data-zone="bad"] a').length === 1 && !nameless.text('[data-zone="bad"]').includes('b3'));
    const still = await drive({ found: FOUND, still_there: { bundles: 2, pieces: 900 } });
    assert.ok(/2/.test(still.text('[data-zone="end"] .archive-note')));
  });

  await test('a check is asked for once, and can be stopped and gone on with', async () => {
    const slow = later();
    let now = P1;
    const at = await on('?place=p1', { 'places/p1': () => now, 'POST places/p1/check': () => slow.promise, 'POST places/p1/stop': {} });
    await at.press('[data-drive="check"]');
    assert.ok(!at.all('[data-drive="check"]').length && at.says('drive.check.asked'));
    slow.done({});
    await at.settle();
    // The journal has the wish, and begins a little later.
    assert.ok(at.says('drive.check.asked'));
    now = { ...P1, check: RUNNING };
    await at.pass(4_100);
    assert.ok(at.says('drive.check.far', far) && !at.says('drive.check.asked'));
    now = { ...P1, check: { ...RUNNING, done: 40 * GB } };
    await at.pass(2_100);
    assert.ok(at.says('drive.check.far', [['done', '40 GB'], far[1]]));
    await at.press('[data-drive="stop"]');
    now = { ...P1, check: CUT };
    await at.pass(4_100);
    await at.press('[data-drive="check"]');
    assert.deepStrictEqual(at.sent, [['POST places/p1/check', {}], ['POST places/p1/stop', {}], ['POST places/p1/check', {}]]);
    const refused = await drive({}, { 'POST places/p1/check': refuse('place_gone') });
    await refused.press('[data-drive="check"]');
    assert.ok(refused.says('bundle.refused.now') && refused.all('[data-drive="check"]').length === 1);
  });

  await test('somebody on a button stays on it while the check goes on', async () => {
    let now = { ...P1, check: RUNNING };
    const at = await on('?place=p1', { 'places/p1': () => now });
    at.one('[data-drive="stop"]').focus();
    now = { ...P1, check: { ...RUNNING, done: 40 * GB } };
    await at.pass(4_100);
    assert.ok(at.says('drive.check.far', [['done', '40 GB'], far[1]]));
    assert.strictEqual(at.doc.activeElement.getAttribute('data-drive'), 'stop');
  });

  await test('why a check could not be done is said', async () => {
    const said = { place_gone: 'bundle.last.place', place_failing: 'bundle.last.failing', no_recovery_key: 'bundle.last.key', key_changing: 'setup.bad.key', keys_need_another_recovery_key: 'bundle.last.locked' };
    for (const [code, sentence] of Object.entries(said)) {
      const at = await drive({ found: FOUND, last: { ask: 'check', code } });
      assert.ok(at.says(sentence) && !at.all('.archive-code').length, code);
      assert.ok(!at.all('[data-zone="end"] .archive-card').length, code);
    }
  });

  await test('a drive gets another name, and the one that is typed stays while it is read again', async () => {
    const slow = later();
    const at = await drive({}, { 'POST places/p1/name': () => slow.promise });
    await at.press('[data-drive="name"]');
    const field = at.one('#archive-drive-name');
    assert.ok(field.value === 'blue drive' && at.doc.activeElement === field && at.all('h1').length === 1);
    field.value = ' red drive ';
    await at.pass(31_000);
    assert.strictEqual(at.one('#archive-drive-name').value, ' red drive ');
    assert.ok(at.fire('submit', at.one('[data-drive-name]')).defaultPrevented);
    at.fire('submit', at.one('[data-drive-name]'));
    at.journal['places/p1'] = { ...P1, name: 'red drive' };
    slow.done({});
    await at.settle();
    assert.deepStrictEqual(at.sent, [['POST places/p1/name', { name: 'red drive' }]]);
    assert.ok(at.text('h1') === 'red drive' && at.ctx.titled.includes('red drive'));
    const failed = await drive({}, { 'POST places/p1/name': new Error('offline') });
    await failed.press('[data-drive="name"]');
    failed.one('#archive-drive-name').value = 'red drive';
    failed.fire('submit', failed.one('[data-drive-name]'));
    await failed.settle();
    assert.ok(failed.says('bundle.name.failed') && failed.one('#archive-drive-name').value === 'red drive');
  });

  await test('an answer from before the new name does not bring the old one back', async () => {
    for (const [what, page, url, one] of [['drive', '?place=p1', 'places/p1', P1], ['bundle', '?bundle=b3', 'bundles/b3', B3]]) {
      const slow = later();
      let answer = () => one;
      const at = await on(page, { [url]: () => answer(), [`POST ${url}/name`]: {} });
      answer = () => slow.promise;
      await at.pass(31_000);
      await at.press(`[data-${what}="name"]`);
      at.one(`#archive-${what}-name`).value = 'red one';
      at.fire('submit', at.one(`[data-${what}-name]`));
      await at.settle();
      assert.strictEqual(at.text('h1'), 'red one', what);
      slow.done(one);
      await at.settle();
      assert.strictEqual(at.text('h1'), 'red one', what);
      // What is read from here on counts again.
      answer = () => ({ ...one, name: 'green one' });
      await at.pass(31_000);
      assert.strictEqual(at.text('h1'), 'green one', what);
    }
  });

  await test('a drive that is not one of the archive, and one that cannot be looked up', async () => {
    const gone = await on('?place=p9');
    assert.ok(gone.says('drive.gone.title') && !gone.all('button[data-drive]').length);
    const failed = await on('?place=p1', { 'places/p1': new Error('offline') });
    assert.ok(failed.says('drive.failed'));
    failed.journal['places/p1'] = P1;
    await failed.press('[data-drive="again"]');
    assert.ok(failed.text('h1') === 'blue drive' && !failed.says('drive.failed'));
  });

  await test('the files a drive could not give back are in their folders, and back goes up one', async () => {
    const folders = (given) => {
      assert.strictEqual(given.place, 'p1');
      if (given.in === 'dcim/2019') return { folders: [], files: ['dcim/2019/beach.jpg'] };
      if (given.in === 'dcim') return { folders: [{ in: 'dcim/2019', files: 1 }], files: [] };
      const all = Array.from({ length: 250 }, (_, n) => `notes ${n}.txt`);
      const from = Number(given.after || 0);
      return { folders: from ? [] : [{ in: 'dcim', files: 1 }], files: all.slice(from, from + 199), ...(from ? {} : { next: 199 }) };
    };
    const at = await on('?place=p1', { 'places/p1': { ...P1, found: { ...FOUND, unreadable: [{ bundle: 'b3', files: 251 }], names: { b3: 'google, march 2024' } } }, 'bundles/b3/unreadable': folders });
    await at.press('[data-zone="bad"] a');
    assert.strictEqual(at.url, '/app/archive/?place=p1&unread=b3');
    assert.ok(at.all(ROWS).length === 200 && at.all(ROWS)[0].querySelector('a') && !at.all(ROWS)[1].querySelector('a'));
    assert.ok(at.says('drive.files.what', [['bundle', 'google, march 2024']]));
    await at.press('[data-archive-more]');
    assert.ok(at.all(ROWS).length === 251 && !at.all('[data-archive-more]').length);
    await at.link('dcim');
    await at.link('2019');
    assert.deepStrictEqual([at.url, at.text('h1'), at.text(ROWS)], ['/app/archive/?place=p1&unread=b3&in=dcim%2F2019', '2019', 'beach.jpg']);
    await at.press('[data-archive-up]');
    assert.ok(at.text('h1') === 'dcim' && at.url === '/app/archive/?place=p1&unread=b3&in=dcim');
    await at.press('[data-archive-up]');
    assert.ok(at.url === '/app/archive/?place=p1&unread=b3' && at.all(ROWS).length === 251);
    await at.press('[data-archive-up]');
    assert.ok(at.url === '/app/archive/?place=p1' && at.text('h1') === 'blue drive');
    const none = await on('?place=p1&unread=b3', { 'bundles/b3/unreadable': { folders: [], files: [] } });
    assert.ok(none.says('drive.files.none') && !none.says('drive.files.what', [['bundle', 'google, march 2024']]));
    // From its own page, too.
    const from = await on('?bundle=b3', { 'bundles/b3': { ...B3, places: [{ ...B3.places[0], unreadable: 2 }] } });
    assert.ok(from.all('.archive-place-bad a').map((one) => one.getAttribute('href')).join() === '/app/archive/?place=p1&unread=b3');
  });

  await test('a bundle is told as saved only where all of it could be read back', async () => {
    const SAVED = B3.places[0];
    const since = (at) => at.says('bundle.since', [['day', at.window.SolArchiveStars.day(SAVED.since)]]);
    const of = (place, why = 'not_checked') => on('?bundle=b3', { 'bundles/b3': { ...B3, original: { is: 'keep', why }, places: [place] } });
    const whole = await of(SAVED);
    assert.ok(since(whole) && whole.says('bundle.keep.unchecked') && !whole.all('.archive-place-bad').length);
    // The drive was emptied: nobody can say which files, and its page says more.
    const part = await of({ ...SAVED, unreadable: 0 });
    assert.ok(!since(part) && part.says('bundle.place.part') && part.says('bundle.keep.unread') && !part.says('bundle.keep.unchecked'));
    assert.deepStrictEqual(part.all('.archive-place-bad a').map((one) => one.getAttribute('href')), ['/app/archive/?place=p1']);
    const some = await of({ ...SAVED, unreadable: 2 });
    assert.ok(since(some) && some.says('bundle.keep.unread') && !some.says('bundle.place.part'));
    const only = await of({ ...SAVED, unreadable: 2 }, 'key_untested');
    assert.ok(only.says('bundle.keep.key'));
    const waits = await of({ place: 'p1', name: 'blue drive', there: true, state: 'waiting' });
    assert.ok(waits.says('bundle.place.waiting') && !waits.says('bundle.there') && !waits.all('.archive-place-bad').length);
    const lost = await of({ ...SAVED, state: 'lost' });
    assert.ok(lost.says('drive.lost') && !since(lost));
  });

  // ── removing ──
  const LEAVES = { frees: 20 * GB, erased_at: '2027-01-30T12:00:00Z', places: ['p1'], imports_stay: 2 };
  const DAY = [['day', "sat jan 30 '27"]];
  const removes = (journal = {}) => on('?bundle=b3', { 'bundles/b3/remove': LEAVES, 'POST bundles/b3/remove': {}, ...journal });

  await test('removing takes two answers, and keeping it sends nothing', async () => {
    const at = await removes();
    await at.press('[data-bundle="remove"]');
    assert.ok(at.says('remove.title', [['bundle', 'google, march 2024']]) && at.says('remove.trash', DAY) && at.says('remove.last') && at.says('remove.coming'));
    assert.ok(at.text('.archive-card').includes('blue drive') && at.text('.archive-card').includes('20 GB') && /2/.test(at.text()));
    assert.ok(at.says('remove.drive', [['place', 'blue drive'], ['size', '20 GB']]));
    await at.press('[data-bundle="no"]');
    assert.ok(at.all('[data-bundle="remove"]').length === 1 && !at.sent.length);
    await at.press('[data-bundle="remove"]');
    await at.press('[data-bundle="remove_next"]');
    assert.ok(at.says('remove.sure.title', [['bundle', 'google, march 2024']]) && at.says('remove.sure', DAY) && !at.all('[data-bundle="remove_next"]').length);
    await at.pass(31_000);
    assert.ok(at.all('[data-bundle="remove_sure"]').length === 1 && !at.sent.length);
    await at.press('[data-bundle="no"]');
    assert.ok(at.all('[data-bundle="remove"]').length === 1 && !at.sent.length);
    // Nothing is on its way out of it, and nothing of it was imported.
    const plain = await removes({ 'bundles/b3/parts': { ...PARTS, parts: [CALENDAR] }, 'bundles/b3/remove': { ...LEAVES, imports_stay: 0, places: [] } });
    await plain.press('[data-bundle="remove"]');
    assert.ok(!plain.says('remove.coming') && plain.all('.archive-card p').length === 2);
    // One drive with a name is called by it. Without one, or with more of them, they're listed.
    for (const places of [['p7'], ['p1', 'p7']]) {
      const more = await removes({ 'bundles/b3/remove': { ...LEAVES, places } });
      await more.press('[data-bundle="remove"]');
      const words = more.window.JournalI18n;
      const names = places.map((id) => (id === 'p1' ? 'blue drive' : words.render('journal.window.archive.setup.nameless')));
      assert.ok(more.says('remove.drives', [['places', words.list(names)], ['size', '20 GB']]), more.text('.archive-card'));
    }
  });

  await test('where nobody knows what is on its way, the question says that it would end', async () => {
    for (const [answer, said] of [[new Error('offline'), true], [refuse('busy'), true], [refuse('getting_ready'), false]]) {
      const at = await removes({ 'bundles/b3/parts': answer });
      await at.press('[data-bundle="remove"]');
      assert.ok(at.all('[data-bundle="remove_next"]').length === 1 && at.says('remove.coming') === said, String(answer));
    }
  });

  await test('it is in the trash only when it is gone from the archive', async () => {
    const at = await removes();
    await at.press('[data-bundle="remove"]');
    await at.press('[data-bundle="remove_next"]');
    const sure = at.one('[data-bundle="remove_sure"]');
    await at.press(sure);
    at.fire('click', sure);
    await at.settle();
    at.journal['bundles/b3'] = { ...B3, removing: true };
    await at.pass(2_100);
    assert.ok(at.says('remove.moving') && !at.says('remove.done', DAY) && !at.all('button[data-bundle]').length);
    assert.deepStrictEqual(at.sent, [['POST bundles/b3/remove', {}]]);
    at.journal['bundles/b3'] = refuse('no_such_bundle', 404);
    await at.pass(2_100);
    assert.ok(at.says('remove.done.title', [['bundle', 'google, march 2024']]) && at.says('remove.done', DAY));
    assert.ok(at.all('[data-archive-panel] a').some((one) => one.getAttribute('href') === '/app/settings/#trash'));
    // Asked for on another page: this one never saw the day.
    const other = await on('?bundle=b3', { 'bundles/b3': { ...B3, removing: true } });
    assert.ok(other.says('remove.moving'));
    other.journal['bundles/b3'] = refuse('no_such_bundle', 404);
    await other.pass(2_100);
    assert.ok(other.says('remove.done.undated'));
    // One that was never there isn't said to be in the trash.
    const never = await on('?bundle=b9');
    assert.ok(never.says('bundle.gone.title') && !never.says('remove.done.undated'));
  });

  await test('a removal that failed is told on the bundle, and one that is refused is, too', async () => {
    const at = await removes();
    await at.press('[data-bundle="remove"]');
    await at.press('[data-bundle="remove_next"]');
    at.journal['bundles/b3'] = { ...B3, last: { ask: 'remove', code: 'place_gone' } };
    await at.press('[data-bundle="remove_sure"]');
    await at.pass(2_100);
    assert.ok(at.says('bundle.last.remove') && at.says('bundle.last.place') && !at.says('remove.moving'));
    const refused = await removes({ 'POST bundles/b3/remove': refuse('quiet') });
    await refused.press('[data-bundle="remove"]');
    await refused.press('[data-bundle="remove_next"]');
    await refused.press('[data-bundle="remove_sure"]');
    assert.ok(refused.says('bundle.refused.now') && refused.all('[data-bundle="remove"]').length === 1);
    const unknown = await removes({ 'bundles/b3/remove': refuse('not_now') });
    await unknown.press('[data-bundle="remove"]');
    assert.ok(unknown.says('bundle.refused.now') && !unknown.all('[data-bundle="remove_next"]').length);
    // One that isn't whole yet is stopped instead.
    const saving = await on('?bundle=b3', { 'bundles/b3': { ...B3, state: 'saving', saving: { place: 'p1' } } });
    assert.ok(!saving.all('[data-bundle="remove"]').length && saving.all('[data-bundle="stop"]').length === 1);
  });

  await test('a removal without an answer is in the trash once the bundle is gone', async () => {
    const at = await removes({ 'POST bundles/b3/remove': new Error('offline') });
    await at.press('[data-bundle="remove"]');
    await at.press('[data-bundle="remove_next"]');
    await at.press('[data-bundle="remove_sure"]');
    assert.ok(at.says('bundle.unsent') && !at.says('remove.moving'));
    at.journal['bundles/b3'] = refuse('no_such_bundle', 404);
    await at.pass(31_000);
    assert.ok(at.says('remove.done.title', [['bundle', 'google, march 2024']]));
    const refused = await removes({ 'POST bundles/b3/remove': refuse('quiet') });
    await refused.press('[data-bundle="remove"]');
    await refused.press('[data-bundle="remove_next"]');
    await refused.press('[data-bundle="remove_sure"]');
    refused.journal['bundles/b3'] = refuse('no_such_bundle', 404);
    await refused.pass(31_000);
    assert.ok(refused.says('bundle.gone.title'));
    // Pressed again, it's answered that the bundle isn't there, which is why.
    const twice = await removes({ 'POST bundles/b3/remove': new Error('offline') });
    const sure = async () => { for (const act of ['remove', 'remove_next', 'remove_sure']) await twice.press(`[data-bundle="${act}"]`); };
    await sure();
    twice.journal['POST bundles/b3/remove'] = () => { twice.journal['bundles/b3'] = refuse('no_such_bundle', 404); return refuse('no_such_bundle', 404); };
    await sure();
    assert.ok(twice.says('remove.done.title', [['bundle', 'google, march 2024']]));
    // With the archive turned off, no bundle is anywhere.
    const off = await removes({ 'POST bundles/b3/remove': new Error('offline') });
    for (const act of ['remove', 'remove_next', 'remove_sure']) await off.press(`[data-bundle="${act}"]`);
    off.journal['bundles/b3'] = refuse('not_on', 404);
    await off.pass(31_000);
    assert.ok(!off.says('remove.done.title', [['bundle', 'google, march 2024']]));
  });

  // ── where the strip leads ──
  await test('the next step leads to where it is done', async () => {
    const leads = [
      [{ do: 'test_key' }, '?page=key'], [{ do: 'bring_in' }, '?page=bring'], [{ do: 'keep_originals' }, '?page=kept'], [{ do: 'wait' }, '?page=kept'],
      [{ do: 'check_place', place: 'p1' }, '?place=p1'], [{ do: 'plug_in', place: 'p1' }, '?place=p1'], [{ do: 'plug_in_place', place: 'p1' }, '?place=p1'], [{ do: 'check_place' }, '?place=p1'],
      [{ do: 'see_files', bundle: 'b3' }, '?bundle=b3'], [{ do: 'remove_damaged', bundle: 'b3', place: 'p1' }, '?bundle=b3'], [{ do: 'unread_files', bundle: 'b3' }, '?bundle=b3'], [{ do: 'plug_in_source', bundle: 'b3' }, '?bundle=b3'], [{ do: 'password', bundle: 'b3' }, '?bundle=b3'],
      [{ do: 'dance', bundle: 'b3' }, '?page=kept'], [{ do: 'dance' }, '?page=kept'], [undefined, '?page=kept'],
    ];
    for (const [next, to] of leads) {
      const at = await on('', { now: { ...NOW, next, waiting: next && next.bundle ? { first: { bundle: 'b3', name: 'google, march 2024', why: next.do } } : undefined } });
      assert.strictEqual(at.one('.archive-strip-link').getAttribute('href'), `/app/archive/${to}`, JSON.stringify(next));
    }
    const at = await on('', { now: { ...NOW, next: { do: 'check_place', place: 'p1' } } });
    await at.press('.archive-strip-link');
    assert.ok(at.url === '/app/archive/?place=p1' && at.text('h1') === 'blue drive');
    await at.press('.archive-strip-link');
    assert.deepStrictEqual([at.entries.length, at.left], [2, []]);
  });

  await test('where it is all kept has its own way in, and its drives lead to their pages', async () => {
    const at = await on('', { now: { ...NOW, next: { do: 'check_place', place: 'p1' } } });
    await at.press('button[data-archive-info]');
    assert.strictEqual(at.all('a[data-archive-page="kept"]').length, 2);
    await at.press(at.all('[data-archive-panel] a[data-archive-page="kept"]')[0]);
    assert.strictEqual(at.url, '/app/archive/?page=kept');
    await at.link('blue drive');
    assert.strictEqual(at.url, '/app/archive/?place=p1');
    await at.back();
    assert.ok(at.url === '/app/archive/?page=kept' && at.text('h1') === at.words('kept.title'));
  });

  await test('another drive is another page, with nothing of the one before', async () => {
    const bundle = await on('?bundle=b3');
    assert.ok(bundle.ctx.titled.includes('google, march 2024'));
    const at = await on('?place=p1', { 'places/p2': { ...P1, id: 'p2', name: 'red drive', found: FOUND }, now: { ...NOW, next: { do: 'check_place', place: 'p2' }, bar: { of: GB, parts: [NOW.bar.parts[0], { ...NOW.bar.parts[0], place: 'p2', name: 'red drive' }] } } });
    await at.press('.archive-strip-link');
    assert.ok(at.url === '/app/archive/?place=p2' && at.text('h1') === 'red drive' && at.ctx.titled.includes('red drive'));
    await at.back();
    assert.ok(at.text('h1') === 'blue drive' && !at.says('drive.found.title'));
  });

  // ── what an owner just did ──
  const ON_ITS_WAY = { id: 'b3', name: 'google, march 2024', from: 'files', state: 'queued', stars: 0, groups: [], places: [] };
  const nows = (at) => at.reads('now').length;

  await test('what was stopped ends on the list', async () => {
    const at = await on('?bundle=b3', { 'bundles/b3': ON_ITS_WAY, 'POST bundles/b3/stop': {}, bundles: listed(() => [row(4)]) });
    await at.press('[data-bundle="stop"]');
    await at.press('[data-bundle="stop_yes"]');
    at.journal['bundles/b3'] = { ...ON_ITS_WAY, stopping: true };
    await at.pass(2_100);
    assert.ok(at.says('bundle.asked') && at.url.includes('bundle=b3'));
    const before = nows(at);
    at.journal['bundles/b3'] = refuse('no_such_bundle', 404);
    await at.pass(2_100);
    assert.ok(!at.url.includes('bundle=') && !at.says('bundle.gone.title') && at.text().includes('old drive 4'));
    assert.ok(nows(at) > before);
    // One that nobody stopped here still says that it's gone, and a journal
    // that can't be asked says nothing about it.
    const gone = await on('?bundle=b3', { 'bundles/b3': ON_ITS_WAY });
    gone.journal['bundles/b3'] = refuse('no_such_bundle', 404);
    await gone.pass(2_100);
    assert.ok(gone.says('bundle.gone.title') && gone.url.includes('bundle=b3'));
    const quiet = await on('?bundle=b3', { 'bundles/b3': ON_ITS_WAY, 'POST bundles/b3/stop': {} });
    await quiet.press('[data-bundle="stop"]');
    await quiet.press('[data-bundle="stop_yes"]');
    quiet.journal['bundles/b3'] = new Error('offline');
    await quiet.pass(4_100);
    assert.ok(quiet.url.includes('bundle=b3') && !quiet.says('bundle.gone.title'));
  });

  await test('the stars don\'t wait when something happened on the page', async () => {
    // Nothing moves, so by themselves they'd be asked for in half a minute.
    const still = await on('?bundle=b3');
    await still.pass(6_100);
    assert.strictEqual(nows(still), 1);
    // Read again and again, with nothing new in it.
    const same = await on('?bundle=b3', { 'bundles/b3': ON_ITS_WAY });
    await same.pass(12_100);
    assert.ok(same.reads('bundles/b3').length > 3);
    assert.strictEqual(nows(same), 1);

    const saved = await on('?bundle=b3', { 'bundles/b3': ON_ITS_WAY });
    await saved.pass(4_100);
    const waits = nows(saved);
    saved.journal['bundles/b3'] = B3;
    await saved.pass(2_100);
    assert.strictEqual(nows(saved), waits + 1);

    const gone = await on('?bundle=b3', { 'bundles/b3': ON_ITS_WAY });
    const there = nows(gone);
    gone.journal['bundles/b3'] = refuse('no_such_bundle', 404);
    await gone.pass(6_100);
    assert.strictEqual(nows(gone), there + 1);

    const named = await on('?bundle=b3', { 'POST bundles/b3/name': {} });
    const old = nows(named);
    await named.press('[data-bundle="name"]');
    named.one('[data-bundle-name] input').value = 'takeout';
    named.fire('submit', named.one('[data-bundle-name]'));
    await named.settle();
    assert.strictEqual(nows(named), old + 1);

    const checked = await drive({ check: RUNNING });
    await checked.pass(6_100);
    const runs = nows(checked);
    assert.ok(checked.reads('places/p1').length > 2);
    assert.strictEqual(runs, 1);
    checked.journal['places/p1'] = P1;
    await checked.pass(2_100);
    assert.strictEqual(nows(checked), runs + 1);
  });

  await test('stars asked for while an older answer is out are asked for again', async () => {
    const answers = [];
    const at = await on('?bundle=b3', { 'bundles/b3': ON_ITS_WAY });
    at.journal.now = () => new Promise((resolve) => { answers.push(resolve); });
    await at.pass(30_100);
    assert.strictEqual(answers.length, 1);
    // It went while that one was out, and the owner went on to the list. Both
    // ask, and one more answer is enough for both.
    at.journal['bundles/b3'] = refuse('no_such_bundle', 404);
    await at.pass(4_100);
    at.journal.bundles = listed(() => [row(4)]);
    await at.press('a.sol-parent');
    assert.strictEqual(answers.length, 1);
    answers[0]({ ...NOW, stars: 1 });
    await at.settle();
    assert.strictEqual(answers.length, 2);
    answers[1]({ ...NOW, stars: 2 });
    await at.pass(4_100);
    assert.strictEqual(answers.length, 2);
    assert.strictEqual(at.all('.archive-strip .is-lit').length, 2);

    // Its own turn coming round meanwhile isn't asking for more.
    const moves = [];
    const busy = await on('?bundle=b3', { now: () => new Promise((resolve) => { moves.push(resolve); }) });
    const MOVING = { ...NOW, waiting: { count: 1, bytes: GB, needs_you: 0, first: { id: 'b3', name: 'google, march 2024', why: 'on_its_way', place_has_it: false } } };
    moves[0](MOVING);
    await busy.pass(2_100);
    assert.strictEqual(moves.length, 2);
    await busy.pass(8_100);
    moves[1](MOVING);
    await busy.settle();
    assert.strictEqual(moves.length, 2);
  });

  await test('what came in damaged isn\'t said to be missing', async () => {
    const keeps = async (over) => { const at = await on('?bundle=b3', { 'bundles/b3': { ...B3, original: { is: 'keep', why: 'files_missing' }, ...over } }); return ['damaged', 'missing'].filter((one) => at.says(`bundle.keep.${one}`)); };
    assert.deepStrictEqual(await keeps({ problems: { damaged: 1 } }), ['damaged']);
    assert.deepStrictEqual(await keeps({ problems: { damaged: 1, locked: 3 } }), ['damaged']);
    for (const over of [{ problems: {} }, { problems: {}, not_saved: 2 }, { problems: { damaged: 1 }, not_saved: 2 }, { problems: { damaged: 1 }, closed_folders: 1 }, { problems: { damaged: 1, could_not_read: 1 } }, { problems: { damaged: 1, changed: 1 } }]) assert.deepStrictEqual(await keeps(over), ['missing'], JSON.stringify(over));
    assert.deepStrictEqual(await keeps({ problems: { damaged: 1 }, original: { is: 'keep', why: 'only_place' } }), []);
  });

  passed();
})().catch((error) => { console.error(error); process.exit(1); });
