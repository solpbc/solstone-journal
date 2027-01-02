// SPDX-License-Identifier: AGPL-3.0-only
// Copyright (c) 2026 sol pbc

// A drive that has an archive on it already: its recovery key is typed once,
// and the archive is in this journal. What's typed goes out once and stays
// nowhere.
const assert = require('assert');
const { test, passed, refuse, open, listed, row, later, B3, NOW, GB } = require('./archive_page.js');

const KEY = '0123 4567 89AB CDEF GHJK MNPQ RSTV WXYZ 0123 4567 89AB CDEF GHJK MNPQ RSTV WXYZ';
const OWN = 'ZYXW VTSR QPNM KJHG FEDC BA98 7654 3210 ZYXW VTSR QPNM KJHG FEDC BA98 7654 3210';
const PLACE = [['place', 'blue drive']];
const BLUE = { drive: 'd1', name: 'blue drive', size: 8000 * GB, free: 2000 * GB, kind: 'external', archive: 'other' };
const GREY = { drive: 'd2', name: 'grey drive', size: 4000 * GB, free: 1000 * GB, kind: 'external', stars: 2 };
const OFF = { archive: 'can_turn_on', key: { state: 'tested', tested: '2026-12-30', due: '2027-12-30' } };
const BARE = { archive: 'can_turn_on', key: { state: 'none' } };
const ON = { ...NOW, stars: 0, reason: { code: 'not_checked', place: 'p1' }, next: { do: 'wait' } };
const HALTED = { try: 3, state: 'failed', joins: true, code: 'no_room', drive: 'd1', name: 'blue drive', kind: 'external', steps: [] };
const HERE = { id: 'p1', name: 'blue drive', kind: 'external', there: true, holds: 0, lacks: 0, found: {} };
const STAYS = ['join.key.what', 'join.then', 'join.both', 'join.own', 'join.old', 'join.change'];

(async () => {
  const setup = (over = {}) => open('?page=setup', { now: OFF, drives: { drives: [BLUE, GREY] }, 'places/new': { state: 'none' }, 'POST places': { try: 1 }, out: { out: [] }, bundles: listed(() => [row(1), row(2)]), ...over }).mount();
  const use = (at) => at.press('[data-setup="use"]');
  const choose = async (at, drive = 'd1') => { await at.pick(`input[value="${drive}"]`, drive); await use(at); };
  const asking = async (over) => { const at = await setup(over); await choose(at); return at; };
  const field = (at) => at.one('#archive-join-key');
  async function send(at, typed = KEY, own) {
    field(at).value = typed;
    if (own !== undefined) at.one('#archive-join-own').value = own;
    at.fire('submit', at.one('[data-join-form]'));
    await at.settle();
  }
  const said = (at) => at.text('#archive-key-say');
  // Everything there is in the page, and in what it asked for and kept, in one
  // piece and without the spaces.
  const inPage = (el) => [el.textContent, el.typed || '', ...el.attrs.values(), ...el.children.flatMap(inPage)];
  const flat = (all) => JSON.stringify(all).replace(/%[0-9A-F]{2}|[\s+-]/gi, '');
  const pieces = [KEY, OWN].flatMap((key) => Array.from({ length: 9 }, (_, n) => flat(key).slice(1 + n * 7, 9 + n * 7)));
  const notes = (at) => STAYS.filter((id) => at.says(id));
  const posts = (at) => at.sent.filter(([name]) => name === 'POST places').map(([, given]) => given);

  await test('a drive with an archive on it can be picked, and then its key is asked for', async () => {
    const at = await setup();
    assert.ok(at.says('join.row', [['size', '2.0 TB']]), at.text());
    await at.pick('input[value="d1"]', 'd1');
    // What a new drive can earn, and that it's the only copy, is for a new one.
    assert.ok(!at.says('setup.one.copy') && !at.says('setup.earns.two', PLACE));
    await use(at);
    assert.ok(at.says('join.title', PLACE) && at.says('join.lede') && at.says('join.backup'), at.text());
    assert.deepStrictEqual(notes(at), ['join.key.what', 'join.then']);
    assert.strictEqual(at.doc.activeElement, at.one('.page-title'), 'the new question is read out');
    assert.ok(at.text().indexOf(at.words('join.backup')) < at.text().indexOf(at.words('join.key')), 'the better way comes before the field');
    assert.deepStrictEqual(posts(at), [], 'nothing was asked of the journal yet');
    await at.press('[data-setup="back"]');
    assert.ok(at.says('setup.title'));
    // Another drive goes on as it did.
    await choose(at, 'd2');
    assert.deepStrictEqual(posts(at), [{ drive: 'd2', kind: 'external' }]);
  });

  await test('a journal without a key of its own takes the one that is typed, and says what that means', async () => {
    const at = await asking({ now: BARE });
    assert.deepStrictEqual(notes(at), ['join.own', 'join.old']);
    assert.strictEqual(at.all('[data-join-form] a')[0].getAttribute('href'), '/app/backup/');
    await send(at);
    assert.strictEqual(posts(at)[0].key, KEY);
    // A drive with nothing on it still needs a key first, and so does no drive.
    for (const drives of [[GREY], []]) {
      const other = await setup({ now: BARE, drives: { drives } });
      assert.ok(other.says('setup.key.title'), other.text());
    }
    const grey = await setup({ now: BARE, 'POST places': refuse('no_recovery_key') });
    await choose(grey, 'd2');
    assert.ok(grey.says('setup.key.title'), grey.text());
  });

  await test('with a newer key on the drive nothing is typed, and a backup is the first way', async () => {
    for (const [archive, own] of [['newer_key', 'change'], ['newer_key', undefined]]) {
      const at = await asking({ drives: { drives: [{ ...BLUE, archive, own }] } });
      assert.ok(at.says('join.title', PLACE) && at.says('join.lede.newer') && !at.all('[data-key-part]').length && !at.says('join.backup'), at.text());
      const [first, then] = [at.words('join.newer.backup'), at.words('join.change')].map((words) => at.text().indexOf(words));
      assert.ok(first > 0 && first < then && at.says('join.backup.how') && at.says('join.change.title'), at.text());
      assert.deepStrictEqual(at.all('.archive-actions a').map((one) => one.getAttribute('href')), ['/app/backup/']);
      // The key was changed, so the one for the drive can be typed.
      at.journal.drives = { drives: [BLUE] };
      await at.pass(12000);
      assert.ok(at.says('join.lede') && at.all('[data-key-part]').length === 1, at.text());
    }
    const back = await asking({ drives: { drives: [{ ...BLUE, archive: 'newer_key', own: 'change' }] } });
    await back.press('[data-setup="back"]');
    assert.ok(back.says('setup.title'));
    const newer = [{ place: 'p1', name: 'blue drive', there: true }];
    const P1 = { id: 'p1', name: 'blue drive', kind: 'external', there: true, holds: 2, lacks: 0, found: {}, key: { is: 'newer' } };
    const now = { ...NOW, stars: 0, reason: { code: 'newer_key', place: 'p1' }, next: { do: 'newer_key', place: 'p1' }, newer_key: newer };
    const page = await open('?place=p1', { now, 'places/p1': P1, out: { out: [] }, drives: { drives: [{ ...BLUE, archive: 'newer_key', own: 'change' }] }, 'places/new': { state: 'none' } }).mount();
    await page.link(page.words('join.newer.go'));
    assert.ok(page.url.endsWith('?page=setup') && page.says('join.row.newer', [['size', '2.0 TB']]), page.text());
    await choose(page);
    assert.ok(page.says('join.newer.backup'), page.text());
  });

  await test('the journal is told what the page said of the key, and refuses when that isn\'t so', async () => {
    // A page that was open while another journal began at the same address, and the other way round.
    for (const [was, is] of [[OFF, BARE], [BARE, OFF]]) {
      const at = await asking({ now: was, 'POST places': () => { at.journal.now = is; return refuse('not_told'); } });
      const [before, after] = (was === BARE ? ['join.own', 'join.key.what'] : ['join.key.what', 'join.own']);
      assert.ok(at.says(before) && !at.says(after), at.text());
      await send(at);
      assert.deepStrictEqual(posts(at)[0], { drive: 'd1', kind: 'external', key: KEY, ...(was === BARE ? { becomes_own: true } : {}) });
      assert.ok(at.says(after) && !at.says(before), at.text());
      assert.strictEqual(said(at), at.words('key.other'));
      assert.strictEqual(field(at).value, '', 'it was typed for something else');
      at.journal['POST places'] = { try: 1 };
      await send(at);
      assert.deepStrictEqual(posts(at)[1], { drive: 'd1', kind: 'external', key: KEY, ...(is === BARE ? { becomes_own: true } : {}) });
    }
    // It's about that press, and not about the next drive.
    const left = await asking({ 'POST places': () => { left.journal.now = BARE; return refuse('not_told'); } });
    await send(left);
    await left.press('[data-setup="back"]');
    await choose(left);
    assert.ok(left.says('join.own') && !said(left), left.text());
    // The same when the drive was there again under another number.
    const anew = await asking({ now: BARE, 'POST places': () => { anew.journal.drives = { drives: [{ ...BLUE, drive: 'd7' }] }; anew.journal['POST places'] = { try: 1 }; return refuse('drive_gone'); } });
    await send(anew);
    assert.deepStrictEqual(posts(anew).map((one) => [one.drive, one.becomes_own]), [['d1', true], ['d7', true]]);
    // And when its state can't be read, it says so all the same.
    const mute = await asking({ 'POST places': () => { mute.journal.now = refuse('unavailable'); return refuse('not_told'); } });
    for (const n of [1, 2, 3]) {
      await send(mute);
      assert.strictEqual(said(mute), mute.words('key.other'), `press ${n}`);
      assert.strictEqual(posts(mute).length, n);
    }
    // The other journal has no key that could be asked for, whoever asked for it before.
    for (const [first, drives, number] of [['', [{ ...BLUE }], 'd1'], ['', [GREY, { ...BLUE, drive: 'd7' }], 'd7'], ['own_key_needed', [{ ...BLUE }], 'd1'], ['own_key_needed', [{ ...BLUE, drive: 'd7' }], 'd7']]) {
      const at = await asking({ drives: { drives: [first ? BLUE : { ...BLUE, own: 'type' }] } });
      if (first) { at.journal['POST places'] = refuse(first); await send(at); }
      assert.strictEqual(at.all('[data-key-part]').length, 2);
      at.journal['POST places'] = () => { Object.assign(at.journal, { now: BARE, drives: { drives }, 'POST places': { try: 1 } }); return refuse('not_told'); };
      await send(at, KEY, OWN);
      assert.ok(at.says('join.own') && !at.says('join.both') && at.all('[data-key-part]').length === 1, at.text());
      assert.strictEqual(said(at), at.words('key.other'));
      await send(at);
      assert.deepStrictEqual(posts(at).at(-1), { drive: number, kind: 'external', key: KEY, becomes_own: true });
    }
    // Once it was begun, that's over, also when it has to be typed again.
    const over = await asking({ 'POST places': () => { over.journal.now = BARE; return refuse('not_told'); } });
    await send(over);
    over.journal['POST places'] = () => { over.journal['places/new'] = { ...HALTED, try: 1, code: 'needs_key' }; return { try: 1 }; };
    await send(over);
    await over.pass(3_100);
    await over.press('[data-setup="again"]');
    assert.ok(over.says('join.own') && !said(over), over.text());
    // And when the drive is gone and another one is picked.
    const away = await asking({ 'POST places': () => { Object.assign(away.journal, { now: BARE, drives: { drives: [{ ...BLUE, drive: 'd2', name: 'red drive' }] } }); return refuse('not_told'); } });
    await send(away);
    assert.ok(away.says('setup.lost'), away.text());
    await choose(away, 'd2');
    assert.ok(away.says('join.own') && !said(away), away.text());
    // The next drive isn't asked for the key that only the first one needed.
    const next = await asking({ 'POST places': refuse('own_key_needed') });
    await send(next);
    assert.strictEqual(next.all('[data-key-part]').length, 2);
    Object.assign(next.journal, { drives: { drives: [{ ...BLUE, drive: 'd2', name: 'red drive' }] }, 'POST places': refuse('own_key_first') });
    await send(next, KEY, OWN);
    assert.ok(next.says('setup.lost'), next.text());
    await choose(next, 'd2');
    assert.ok(next.all('[data-key-part]').length === 1 && !next.says('join.both'), next.text());
  });

  await test('an older copy of a journal is asked for its own key in the same form', async () => {
    const drives = { drives: [{ ...BLUE, own: 'type' }] };
    const at = await asking({ drives });
    assert.deepStrictEqual(notes(at), ['join.key.what', 'join.then', 'join.both']);
    assert.ok(at.says('join.backup') && at.says('join.key.own') && at.says('join.both.lost') && at.says('join.both.lost.how'), at.text());
    assert.strictEqual(at.all('[data-key-part]').length, 2);
    assert.ok(at.text().indexOf(at.words('join.then')) < at.text().indexOf(at.words('join.key.own')), 'each field has its own words under or over it');
    at.one('[data-join-show]').checked = true;
    at.fire('change', at.one('[data-join-show]'));
    assert.ok(at.all('[data-key-part]').every((one) => !one.classList.contains('is-hidden')));
    for (const [typed, own, empty] of [[KEY, '', 1], [' ', OWN, 0]]) {
      await send(at, typed, own);
      assert.strictEqual(said(at), at.words('key.empty'));
      assert.strictEqual(at.doc.activeElement.getAttribute('id'), ['archive-join-key', 'archive-join-own'][empty]);
    }
    assert.deepStrictEqual(posts(at), []);
    at.journal['POST places'] = refuse('wrong_own_key');
    await send(at, KEY, OWN);
    assert.strictEqual(said(at), at.words('join.wrong.own'));
    assert.deepStrictEqual(at.all('[data-key-part]').map((one) => one.value), [KEY, OWN], 'both stay');
    const typed = at.all('[data-key-part]');
    at.journal['POST places'] = { try: 1 };
    await send(at, KEY, OWN);
    assert.deepStrictEqual(posts(at)[1], { drive: 'd1', kind: 'external', key: KEY, own_key: OWN });
    assert.ok(typed.every((one) => one.value === '') && at.says('join.doing', PLACE));
    const left = await asking({ drives });
    const fields = left.all('[data-key-part]');
    fields[0].value = KEY;
    fields[1].value = OWN;
    left.fireWindow('sol-dashboard-pin-needed');
    assert.ok(fields.every((one) => one.value === ''));
  });

  await test('what the journal finds out only from the typed key changes the page', async () => {
    const at = await asking({ 'POST places': refuse('own_key_needed') });
    await send(at);
    assert.ok(said(at) === at.words('join.both.needed') && at.all('[data-key-part]').length === 2 && at.says('join.both'), at.text());
    assert.ok(at.all('[data-key-part]').every((one) => one.value === ''));
    at.journal['POST places'] = { try: 1 };
    await send(at, KEY, OWN);
    assert.deepStrictEqual(posts(at)[1], { drive: 'd1', kind: 'external', key: KEY, own_key: OWN });
    // It's for that drive only, and only until it's left.
    const other = await asking({ 'POST places': refuse('own_key_needed') });
    await send(other);
    await other.press('[data-setup="back"]');
    await choose(other);
    assert.strictEqual(other.all('[data-key-part]').length, 1);
    const first = await asking({ 'POST places': refuse('own_key_first') });
    first.journal.drives = { drives: [{ ...BLUE, archive: 'newer_key', own: 'change' }] };
    await send(first);
    assert.ok(first.says('join.newer.backup') && !first.all('[data-key-part]').length, first.text());
    const slow = await asking({ 'POST places': refuse('own_key_first') });
    await send(slow);
    assert.strictEqual(said(slow), slow.words('join.lede.newer'), 'said all the same');
    // The drive was used elsewhere since it was listed, so its key is needed now.
    const was = await setup({ drives: { drives: [{ ...BLUE, archive: 'same_key' }] }, 'POST places': refuse('needs_key') });
    await choose(was);
    assert.ok(was.says('join.title', PLACE) && was.all('[data-key-part]').length === 1, was.text());
    // Whoever is typing isn't disturbed by a drive that's gone for a moment.
    const typing = await asking();
    field(typing).value = KEY;
    typing.journal.drives = { drives: [] };
    await typing.pass(12000);
    assert.strictEqual(field(typing).value, KEY);
    was.journal['POST places'] = { try: 1 };
    await send(was);
    assert.deepStrictEqual(posts(was)[1], { drive: 'd1', kind: 'external', key: KEY });
  });

  await test('a drive that cannot be used says why, and is not one to pick', async () => {
    const at = await setup({ drives: { drives: [{ ...BLUE, archive: undefined, refused: 'one_drive' }, { ...BLUE, drive: 'd3', quiet: true }, GREY] } });
    assert.ok(at.says('setup.refused.one') && at.one('input[value="d1"]').disabled && at.one('input[value="d3"]').disabled);
    const bare = await setup({ now: BARE, drives: { drives: [{ ...BLUE, refused: 'cant_be_checked' }] } });
    assert.ok(bare.says('setup.key.title') && bare.says('join.first'), bare.text());
    assert.ok(at.says('setup.quiet') && !at.says('join.row', [['size', '2.0 TB']]), at.text());
  });

  await test('when the computer cannot tell what kind of drive it is, that is asked first, and one inside needs no second yes', async () => {
    for (const [kind, press] of [['unknown', 'internal'], ['unknown', 'external'], ['internal', '']]) {
      const at = await asking({ drives: { drives: [{ ...BLUE, kind }] } });
      if (press) { assert.ok(at.says('setup.kind')); await at.press(`[data-setup="${press}"]`); }
      assert.ok(at.says('join.title', PLACE), at.text());
      await send(at);
      const is = press || kind;
      assert.deepStrictEqual(posts(at), [{ drive: 'd1', kind: is, key: KEY, ...(is === 'internal' ? { internal_ok: true } : {}) }]);
    }
  });

  await test('the key is in the one request and nowhere else', async () => {
    const kept = [];
    const at = await open('?page=setup', { now: OFF, drives: { drives: [{ ...BLUE, own: 'type' }] }, 'places/new': { state: 'none' }, 'POST places': { try: 1 }, out: { out: [] } });
    at.window.sessionStorage.setItem = (...all) => kept.push(all);
    await at.mount();
    await choose(at);
    const typed = field(at);
    assert.ok(typed.classList.contains('is-hidden'), 'it is covered until the owner wants to see it');
    at.one('[data-join-show]').checked = true;
    at.fire('change', at.one('[data-join-show]'));
    assert.ok(!typed.classList.contains('is-hidden'));
    await send(at, KEY, OWN);
    assert.strictEqual(posts(at).length, 1);
    assert.strictEqual(typed.value, '', 'the field is emptied once it was taken');
    const nowhere = () => {
      const seen = flat([kept, at.asked, at.entries, at.ctx.titled, inPage(at.root)]);
      return !pieces.some((piece) => seen.includes(piece));
    };
    assert.ok(nowhere());
    // What this looks at does show a key that was left somewhere.
    const note = at.one('[data-setup-note]');
    const ways = [
      [() => { note.textContent = `x ${KEY}`; }, () => { note.textContent = ''; }],
      [() => note.setAttribute('data-x', KEY), () => note.removeAttribute('data-x')],
      [() => { note.typed = KEY; }, () => { note.typed = ''; }],
      [() => kept.push(['k', KEY.replaceAll(' ', '')]), () => kept.pop()],
      [() => at.entries.push({ url: `/?k=${encodeURIComponent(KEY)}` }), () => at.entries.pop()],
    ];
    for (const [leave, clear] of [...ways, [() => { note.textContent = OWN; }, () => { note.textContent = ''; }]]) {
      leave();
      assert.ok(!nowhere(), String(leave));
      clear();
      assert.ok(nowhere());
    }
  });

  await test('leaving the page, or the lock over it, empties the field', async () => {
    for (const type of ['sol-dashboard-pin-needed', 'pagehide']) {
      const at = await asking();
      field(at).value = KEY;
      at.fireWindow(type);
      assert.strictEqual(field(at).value, '', type);
    }
    const at = await asking();
    const typed = field(at);
    typed.value = KEY;
    await at.press('.sol-parent');
    assert.strictEqual(typed.value, '');
    // The lock came while the key was on its way, so there's nothing left to check.
    const wait = later();
    const locked = await asking({ 'POST places': () => wait.promise });
    field(locked).value = KEY;
    locked.fire('submit', locked.one('[data-join-form]'));
    await locked.settle();
    locked.fireWindow('sol-dashboard-pin-needed');
    wait.done(refuse('wrong_recovery_key'));
    await locked.settle();
    assert.strictEqual(said(locked), locked.words('key.empty'));
    // And what it would have led to isn't shown over it.
    for (const code of ['no_recovery_key', 'own_key_needed']) {
      const cut = later();
      const over = await asking({ 'POST places': () => cut.promise });
      await send(over);
      over.fireWindow('sol-dashboard-pin-needed');
      cut.done(refuse(code));
      await over.settle();
      assert.ok(over.says('join.title', PLACE) && over.all('[data-key-part]').length === 1 && said(over) === over.words('key.empty'), over.text());
    }
  });

  await test('a key that does not fit says so, and what was typed stays', async () => {
    for (const [code, id, args] of [['wrong_recovery_key', 'join.wrong', PLACE], ['keys_damaged', 'join.damaged', PLACE], ['place_newer_version', 'join.version', PLACE], ['drive_gone', 'join.gone', PLACE], ['drive_quiet', 'join.quiet', PLACE], ['no_room', 'join.room'], ['key_changing', 'setup.bad.key'], ['place_in_use', 'setup.bad.used'], ['cant_write', 'setup.bad.write'], ['something_new', 'key.answer'], ['constructor', 'key.answer']]) {
      const at = await asking({ 'POST places': refuse(code) });
      await send(at);
      assert.strictEqual(said(at), at.words(id, args), code);
      assert.strictEqual(field(at).value, KEY, code);
      assert.ok(!at.one('[type="submit"]').hasAttribute('aria-busy') || at.one('[type="submit"]').getAttribute('aria-busy') === null, code);
    }
    const at = await asking();
    await send(at, '  ');
    assert.strictEqual(said(at), at.words('key.empty'));
    assert.deepStrictEqual(posts(at), []);
  });

  await test('whoever leaves the question before the key went out has sent nothing', async () => {
    const ways = {
      leave: (at) => at.press('.sol-parent'),
      lock: (at) => at.fireWindow('sol-dashboard-pin-needed'),
      hide: (at) => at.fireWindow('pagehide'),
    };
    for (const [name, leave] of Object.entries(ways)) {
      const wait = later();
      const at = await asking();
      at.journal['places/new'] = () => wait.promise;
      const typed = field(at);
      await send(at);
      await leave(at);
      assert.strictEqual(typed.value, '', name);
      wait.done({ state: 'none' });
      await at.settle();
      assert.deepStrictEqual(posts(at), [], name);
      assert.ok(!at.says('join.doing', PLACE), name);
      if (!['lock', 'hide'].includes(name)) continue;
      assert.strictEqual(said(at), at.words('key.empty'), name);
      assert.ok(!at.one('[type="submit"]').hasAttribute('aria-busy'), name);
      at.journal['places/new'] = { state: 'none' };
      await send(at);
      assert.strictEqual(posts(at).length, 1, name);
    }
    // What it says about the journal's own key changed meanwhile.
    const turned = later();
    const other = await asking();
    Object.assign(other.journal, { now: { ...OFF, key: { state: 'none' } }, 'places/new': () => turned.promise });
    await send(other);
    await other.pass(70000);
    assert.ok(other.says('join.own') && field(other).value === '', other.text());
    assert.ok(other.one('[data-setup="back"]').disabled);
    turned.done({ state: 'none' });
    await other.settle();
    assert.ok(!posts(other).length && !other.one('[data-setup="back"]').disabled);
    // What's typed after the lock stays, when the press from before ends.
    const wait = later();
    const at = await asking();
    at.journal['places/new'] = () => wait.promise;
    await send(at);
    at.fireWindow('sol-dashboard-pin-needed');
    field(at).value = 'new';
    wait.done({ state: 'none' });
    await at.settle();
    assert.deepStrictEqual([field(at).value, said(at), posts(at)], ['new', '', []]);
    // While it's out nothing else can be begun, and the lock changes nothing of that.
    const out = later();
    const late = await asking({ 'POST places': () => out.promise });
    await send(late);
    assert.ok(late.one('[data-setup="back"]').disabled && late.one('[type="submit"]').getAttribute('aria-busy') === 'true');
    late.fireWindow('sol-dashboard-pin-needed');
    await send(late);
    assert.ok(late.one('[data-setup="back"]').disabled && posts(late).length === 1, 'the key goes out once');
    out.done({ try: 1 });
    await late.settle();
    assert.ok(late.says('join.doing', PLACE), late.text());
    const wrong = await asking({ 'POST places': refuse('wrong_recovery_key') });
    await send(wrong);
    await wrong.press('[data-setup="back"]');
    assert.ok(wrong.says('setup.title'));
  });

  await test('two presses are one, and Enter is a press', async () => {
    const wait = later();
    const at = await asking({ 'POST places': () => wait.promise });
    field(at).value = KEY;
    const press = at.fire('keydown', field(at), { key: 'Enter' });
    at.fire('submit', at.one('[data-join-form]'));
    await at.settle();
    assert.ok(press.defaultPrevented);
    assert.strictEqual(posts(at).length, 1);
    const other = await asking();
    field(other).value = KEY;
    other.fire('keydown', field(other), { key: 'Enter', isComposing: true });
    await other.settle();
    assert.deepStrictEqual(posts(other), [], 'an Enter that only finishes a word is none');
    wait.done({ try: 1 });
    await at.settle();
    assert.ok(at.says('join.doing', PLACE), at.text());
  });

  await test('an answer that was lost is looked up, and only what the journal says counts', async () => {
    const lost = () => new Error('lost');
    for (const [job, began] of [[{ state: 'working', joins: true, try: 4, name: 'blue drive' }, true], [{ state: 'working', try: 4, name: 'blue drive' }, false], [{ state: 'failed', joins: true, try: 3, name: 'blue drive', code: 'x' }, false]]) {
      let asked = 0;
      const at = await asking({ 'places/new': () => { asked += 1; return asked < 3 ? { state: 'done', try: 3 } : job; }, 'POST places': lost });
      await send(at);
      assert.strictEqual(at.says('join.doing', PLACE), began, JSON.stringify(job));
      if (!began) assert.strictEqual(said(at), at.words('key.answer'));
    }
    // It can also begin a bit later. Another drive's try isn't this one's.
    const grey = { state: 'done', joins: true, try: 4, name: 'grey drive', drive: 'd2' };
    const at = await asking({ 'POST places': lost });
    await send(at);
    at.journal['places/new'] = grey;
    await at.pass(4000);
    assert.ok(at.says('join.title', PLACE) && said(at) === at.words('key.answer') && field(at).value === KEY, at.text());
    const typed = field(at);
    Object.assign(at.journal, { now: ON, 'places/new': { ...grey, try: 5, name: 'blue drive', drive: 'd1' } });
    await at.pass(4000);
    assert.strictEqual(at.url, '/app/archive/');
    assert.strictEqual(typed.value, '');
    // Pressed again before the page knows, the key doesn't go out twice.
    const twice = await asking({ 'POST places': lost });
    await send(twice);
    twice.journal['places/new'] = { state: 'working', joins: true, try: 1, drive: 'd1', name: 'blue drive' };
    await send(twice);
    assert.ok(twice.says('join.doing', PLACE) && posts(twice).length === 1, twice.text());
    // The lock came while it was out, and by now it's through or has stopped.
    for (const [state, id] of [['done', ''], ['failed', 'join.halted']]) {
      const cut = later();
      const locked = await asking({ 'POST places': () => cut.promise });
      await send(locked);
      locked.fireWindow('sol-dashboard-pin-needed');
      cut.done(lost());
      await locked.settle();
      const ended = { state, joins: true, try: 1, drive: 'd1', name: 'blue drive', code: 'x' };
      Object.assign(locked.journal, { now: ON, 'places/new': ended });
      if (id) await send(locked); else await locked.pass(4000);
      assert.ok(id ? locked.says(id, PLACE) : locked.url === '/app/archive/', locked.text());
      assert.strictEqual(posts(locked).length, 1);
    }
    // One without its drive is told apart by its name.
    for (const [name, took] of [['blue drive', true], ['red drive', false]]) {
      const unnamed = await asking({ 'POST places': lost });
      await send(unnamed);
      unnamed.journal['places/new'] = { state: 'failed', joins: true, try: 1, name, code: 'x' };
      await unnamed.pass(4000);
      assert.strictEqual(unnamed.says('join.halted', PLACE), took, unnamed.text());
      // And one that's going on for another drive doesn't keep this one's key back.
      const second = await asking({ 'POST places': { try: 2 } });
      second.journal['places/new'] = { state: 'working', joins: true, try: 1, name };
      await send(second);
      assert.strictEqual(posts(second).length, took ? 0 : 1, name);
    }
    // An older try of the same drive that failed isn't the press that got lost.
    const older = await asking({ 'POST places': lost });
    older.journal['places/new'] = { ...HALTED };
    await send(older);
    await send(older);
    assert.strictEqual(posts(older).length, 2, older.text());
    // After "another drive" it isn't this question's anymore.
    const walked = await asking({ 'POST places': lost });
    await send(walked);
    await walked.press('[data-setup="back"]');
    await choose(walked, 'd1');
    const before = walked.reads('places/new').length;
    await walked.pass(6000);
    assert.strictEqual(walked.reads('places/new').length, before);
    // It has a limit of its own, so that it ends.
    const bounds = [];
    const limited = await asking();
    const write = limited.ctx.write;
    limited.ctx.write = (url, init) => { bounds.push(init.bounds); return write(url, init); };
    await send(limited);
    assert.deepStrictEqual(bounds, [limited.window.READ_BOUNDS.read]);
    // And a try for the other one doesn't keep this one from going out.
    const other = await asking();
    other.journal['places/new'] = { ...grey, state: 'working' };
    await send(other);
    assert.strictEqual(posts(other).length, 1);
    const grown = await asking({ 'POST places': () => { grown.journal['places/new'] = { ...grey, state: 'failed' }; return lost(); } });
    await send(grown);
    assert.strictEqual(said(grown), grown.words('key.answer'));
  });

  await test('after the journal started again, the drive that was picked is still the same one', async () => {
    const anew = { ...BLUE, drive: 'd1b' };
    const gone = refuse('drive_gone');
    for (const [drives, twice] of [[[GREY, anew], true], [[BLUE], false], [[], false], [[anew, { ...anew, drive: 'd1c' }], false], [[{ ...anew, archive: 'same_key' }], true], [[{ ...anew, archive: undefined }], false],
      [[{ ...anew, size: 1 }], false], [[{ ...anew, name: 'red drive' }], false], [[{ ...anew, kind: 'internal' }], false], [[{ ...anew, quiet: true }], false]]) {
      const at = await asking({ 'POST places': (given) => (given.drive === 'd1b' ? { try: 2 } : gone) });
      at.journal.drives = { drives };
      await send(at);
      assert.deepStrictEqual(posts(at).map(({ drive, key }) => [drive, key]), twice ? [['d1', KEY], ['d1b', KEY]] : [['d1', KEY]]);
      assert.ok(twice ? at.says('join.doing', PLACE) : said(at) === at.words('join.gone', PLACE) && field(at).value === KEY, at.text());
    }
    // It may be gone again, and that's the end of it.
    const never = await asking({ 'POST places': gone });
    never.journal.drives = { drives: [anew] };
    await send(never);
    assert.ok(posts(never).length === 2 && said(never) === never.words('join.gone', PLACE), never.text());
    // Nor does it go on for as long as the numbers change.
    let n = 0;
    const spins = await asking({ 'POST places': gone });
    spins.journal.drives = () => { n += 1; return { drives: [{ ...BLUE, drive: `n${n}` }] }; };
    await send(spins);
    assert.ok(posts(spins).length === 2 && said(spins) === spins.words('join.gone', PLACE), String(posts(spins).length));
    // Whoever left meanwhile hasn't sent it a second time.
    const wait = later();
    const left = await asking({ 'POST places': gone });
    left.journal.drives = () => wait.promise;
    await send(left);
    left.fireWindow('sol-dashboard-pin-needed');
    wait.done({ drives: [anew] });
    await left.settle();
    assert.strictEqual(posts(left).length, 1);
    // What the owner agreed to has changed, so they are asked again.
    const other = await asking({ 'POST places': gone });
    other.journal.drives = { drives: [{ ...anew, own: 'type' }] };
    await send(other);
    assert.ok(posts(other).length === 1 && other.all('[data-key-part]').length === 2 && !field(other).value, other.text());
  });

  await test('while it goes on, the page says how far it is, and then it is the archive', async () => {
    const at = await asking();
    await send(at);
    const job = (over) => { at.journal['places/new'] = { state: 'working', joins: true, try: 1, name: 'blue drive', steps: [], ...over }; return at.pass(2000); };
    await job({ step: 'reading' });
    assert.ok(at.says('join.doing', PLACE) && at.says('join.doing.how') && !at.says('join.far', [['percent', '0']]));
    const title = at.one('.page-title');
    await job({ step: 'reading', done: 41, of: 400 });
    assert.ok(at.says('join.far', [['percent', '10']]), at.text());
    assert.strictEqual(at.one('.page-title'), title, 'only the steps are drawn again');
    assert.strictEqual(at.all('.archive-steps .is-ok').length, 0);
    // One bundle is in, so the archive is on, and this isn't through yet.
    at.journal.now = { ...ON, unread: [{ place: 'p1', name: 'blue drive' }] };
    await at.pass(70000);
    assert.ok(at.says('join.doing', PLACE), at.text());
    at.journal.now = ON; // it knows a moment earlier that the lists are in
    await at.pass(70000);
    assert.ok(at.says('join.doing', PLACE), at.text());
    await job({ step: 'adding' });
    assert.ok(at.all('.archive-steps .is-ok').length === 1 && !at.says('join.step.add.done'));
    await job({ step: 'reading', done: 500, of: 400 });
    assert.ok(at.says('join.far', [['percent', '100']]), at.text());
    await at.pass(70000);
    assert.ok(!at.says('setup.long'), 'a large archive takes long, and nothing is wrong');
    const known = [];
    const wait = later();
    // Until the archive is known to be on, these steps stay.
    Object.assign(at.journal, { now: () => wait.promise, 'places/new': { state: 'done', joins: true, try: 1, place: 'p1', name: 'blue drive' } });
    await at.pass(2000);
    assert.ok(at.says('join.doing', PLACE) && at.all('.archive-steps .is-ok').length === 2, at.text());
    at.journal.now = new Error('lost');
    wait.done(OFF);
    await at.pass(4000);
    assert.ok(at.says('join.doing', PLACE) && at.url.endsWith('?page=setup'), at.text());
    Object.assign(at.journal, { now: () => { known.push(at.url); return ON; }, 'places/new': { state: 'done', joins: true, try: 1, place: 'p1', name: 'blue drive' } });
    await at.pass(2000);
    assert.strictEqual(at.url, '/app/archive/');
    assert.ok(known[0].endsWith('?page=setup'), 'the archive is known before its page opens');
    assert.ok(at.text().includes('old drive 1') && !at.says('join.doing', PLACE), at.text());
    assert.strictEqual(at.entries.length, 1, 'back does not lead to the key again');
  });

  await test('opened again while it goes on, or after it is done, it is right', async () => {
    const at = await setup({ now: BARE, 'places/new': { state: 'working', joins: true, try: 5, name: 'blue drive', step: 'adding' } });
    assert.ok(at.says('join.doing', PLACE), at.text());
    const done = await setup({ 'places/new': { state: 'done', joins: true, try: 5, name: 'blue drive', place: 'p1' } });
    assert.ok(done.says('setup.title') && done.url.endsWith('?page=setup'));
  });

  await test('without the drive it waits, and nothing has to be typed again', async () => {
    const at = await asking();
    await send(at);
    at.journal['places/new'] = { state: 'working', joins: true, try: 1, name: 'blue drive', step: 'reading', done: 40, of: 400, waits: 'drive' };
    await at.pass(2000);
    assert.ok(at.says('join.waits', PLACE) && at.says('join.doing', PLACE) && !at.all('[data-key-part]').length, at.text());
    at.journal['places/new'] = { ...at.journal['places/new'], waits: 'room', free_up: 3 * GB };
    await at.pass(2000);
    assert.ok(at.says('join.waits.room', [['size', '3.0 GB']]) && !at.says('join.waits', PLACE), at.text());
    delete at.journal['places/new'].free_up;
    await at.pass(2000);
    assert.ok(at.says('join.waits.room.some'), at.text());
    delete at.journal['places/new'].waits;
    await at.pass(2000);
    assert.ok(!at.says('join.waits', PLACE));
    // One that was begun elsewhere since is named as what it is.
    at.journal['places/new'] = { state: 'working', joins: true, try: 2, name: 'grey drive', drive: 'd2', step: 'reading' };
    await at.pass(2000);
    assert.ok(at.says('join.doing', [['place', 'grey drive']]) && !at.says('join.doing', PLACE), at.text());
  });

  await test('when it stopped it says why, and trying again asks for the key', async () => {
    for (const [code, id] of [['place_failing', 'join.halted.failing'], ['no_room', 'join.halted.room'], ['place_full', 'join.halted.full'], ['drive_gone', 'setup.bad.gone'], ['place_gone', 'setup.bad.gone'], ['key_changing', 'setup.bad.key'], ['odd_code', 'join.halted.other']]) {
      const at = await setup({ now: BARE, 'places/new': { ...HALTED, code } });
      assert.ok(at.says('join.halted', PLACE) && at.says(id) && at.says('join.halted.keep') && !at.says('setup.bad.off'), `${code}: ${at.text()}`);
      assert.strictEqual(at.text().includes('odd_code'), code === 'odd_code');
      assert.strictEqual(at.all('[data-setup="back"]').length, 1);
      await at.press('[data-setup="again"]');
      assert.ok(at.says('join.title', PLACE), at.text());
      await send(at);
      assert.deepStrictEqual(posts(at), [{ drive: 'd1', kind: 'external', key: KEY, becomes_own: true }], code);
    }
    // Once the drive is on record, the journal has its keys.
    for (const [answer, id] of [[{ try: 4 }, ''], [{}, ''], [refuse('x'), 'bundle.refused.now'], [new Error('lost'), 'bundle.unsent']]) {
      const wait = later();
      const at = await setup({ now: BARE, 'places/new': { ...HALTED, place: 'p1' }, 'POST places/p1/try_again': () => wait.promise });
      assert.ok(!at.all('[data-key-part]').length);
      await at.press('[data-setup="again"]');
      assert.ok(at.says('join.doing', PLACE) && !at.all('[data-setup="again"]').length, 'one press is enough');
      wait.done(answer);
      await at.settle();
      assert.ok(id ? at.says(id) && at.says('join.halted', PLACE) : at.says('join.doing', PLACE) && !at.says('join.halted', PLACE), at.text());
      assert.deepStrictEqual(at.sent, [['POST places/p1/try_again', {}]]);
      // The journal gets to it later, and it may stop again.
      await at.pass(4000);
      assert.strictEqual(at.says('join.halted', PLACE), Boolean(id), at.text());
      at.journal['places/new'] = { ...HALTED, try: 4, place: 'p1', code: 'place_failing' };
      await at.pass(2000);
      assert.ok(at.says('join.halted.failing') && !(id && at.says(id)), at.text());
    }
    // A drive that can't be read isn't the end: another one leads to the question
    // whether this one is lost.
    const stuck = await setup({ now: { ...ON, unread: [{ place: 'p1', name: 'blue drive' }] }, 'places/new': { ...HALTED, place: 'p1' } });
    await stuck.press('[data-setup="back"]');
    await stuck.pick('input[value="d2"]', 'd2');
    stuck.journal['POST places'] = () => { stuck.journal['places/new'] = { state: 'failed', try: 4, drive: 'd2', name: 'grey drive', code: 'place_in_use', in_use: { place: 'p1', name: 'blue drive' }, steps: [] }; return { try: 4 }; };
    await use(stuck);
    await stuck.press('[data-setup="lost"]');
    assert.ok(stuck.says('join.unread', [['strong', ''], ['end', '']]), stuck.text());
    stuck.journal['POST places/p1/lost'] = () => { stuck.journal.now = { ...OFF, archive: 'can_turn_on' }; return {}; };
    stuck.journal['POST places'] = () => { stuck.journal['places/new'] = { state: 'working', try: 5, drive: 'd2', name: 'grey drive', steps: [] }; return { try: 5 }; };
    await stuck.press('[data-setup="lost_yes"]');
    assert.ok(stuck.says('setup.trying', [['place', 'grey drive']]), stuck.text());
    // The one picked instead has an archive too, so its key is asked for first.
    const red = { ...BLUE, drive: 'd3', name: 'red drive' };
    const typed = await setup({ drives: { drives: [red, GREY] }, 'places/new': { state: 'none' } });
    await typed.pick('input[value="d3"]', 'd3');
    await use(typed);
    typed.journal['POST places'] = () => { typed.journal['places/new'] = { state: 'failed', joins: true, try: 4, drive: 'd3', name: 'red drive', code: 'place_in_use', in_use: { place: 'p1', name: 'blue drive' }, steps: [] }; return { try: 4 }; };
    await send(typed);
    await typed.press('[data-setup="lost"]');
    typed.journal['POST places/p1/lost'] = {};
    await typed.press('[data-setup="lost_yes"]');
    assert.ok(typed.says('join.title', [['place', 'red drive']]) && typed.all('[data-key-part]').length === 1, typed.text());
    typed.journal['POST places'] = { try: 5 };
    await send(typed);
    assert.strictEqual(posts(typed).length, 2);
    // It was pulled out before the journal had changed its key.
    for (const [now, id] of [[BARE, 'join.first'], [OFF, 'setup.lost']]) {
      const early = await setup({ now, 'places/new': { ...HALTED, code: 'needs_key', place: 'p1' }, drives: { drives: [] } });
      assert.ok(early.says('join.halted.early') && early.says('join.halted.keep') && !early.text().includes('needs_key'), early.text());
      await early.press('[data-setup="again"]');
      assert.ok(early.says(id) && !early.sent.length, early.text());
    }
    const soon = await setup({ now: BARE, 'places/new': { ...HALTED, code: 'needs_key', place: 'p1' }, 'POST places': { try: 4 } });
    await soon.press('[data-setup="again"]');
    await send(soon);
    assert.deepStrictEqual(soon.sent, [['POST places', { drive: 'd1', kind: 'external', key: KEY, becomes_own: true }]]);
    assert.ok(soon.says('join.doing', PLACE), soon.text());
    // Without a key of its own and without the drive, it's still about the drive.
    const away = await setup({ now: BARE, 'places/new': { ...HALTED, drive: undefined }, drives: { drives: [] } });
    assert.ok(away.says('join.halted', PLACE), away.text());
  });

  await test('what the journal says is never read as a part of the page', async () => {
    const at = await setup({ 'places/new': { ...HALTED, code: '<b>odd</b>', name: '<i>blue</i>', place: '"><i>' } });
    assert.ok(at.text().includes('<b>odd</b>') && at.text().includes('<i>blue</i>') && !at.all('i').length && at.all('b').length === 0, at.text());
  });

  await test('a journal with a key that was never confirmed has one, and is sent to confirm it', async () => {
    const at = await setup({ now: { ...BARE, key: { state: 'none', unconfirmed: true } } });
    assert.ok(at.says('join.confirm.title') && at.says('join.confirm') && at.says('join.confirm.go') && !at.all('[data-setup="back"]').length && !at.says('setup.key.title') && !at.says('setup.key.how') && !at.says('join.row', [['size', '2.0 TB']]), at.text());
    const bare = await setup({ now: { ...BARE, key: { state: 'none', unconfirmed: true } }, drives: { drives: [] } });
    assert.ok(bare.says('join.confirm.title') && !bare.says('join.first'), bare.text());
  });

  await test('a key that cannot become its own leads to making one first, and then it is asked for again', async () => {
    const at = await asking({ now: BARE, 'POST places': refuse('no_recovery_key') });
    await send(at);
    assert.ok(at.says('setup.key.title') && at.says('join.not.own', PLACE) && !at.says('join.first') && !at.all('[data-key-part]').length, at.text());
    at.journal.now = OFF;
    await at.pass(70000);
    assert.ok(at.says('join.title', PLACE) && !at.says('join.not.own', PLACE), at.text());
    assert.deepStrictEqual(notes(at), ['join.key.what', 'join.then']);
    const other = await asking({ now: BARE, 'POST places': refuse('no_recovery_key') });
    await send(other);
    await other.press('[data-setup="back"]');
    assert.ok(other.says('setup.title'));
    // The empty drive was picked by mistake.
    other.journal['POST places'] = refuse('no_recovery_key');
    await choose(other, 'd2');
    assert.ok(other.says('setup.key.title') && !other.says('join.not.own', PLACE) && !other.says('join.first'), other.text());
    await other.press('[data-setup="back"]');
    assert.ok(other.says('join.row', [['size', '2.0 TB']]), other.text());
    // Without one that has an archive there's nothing to go back to.
    const none = await setup({ now: BARE, drives: { drives: [GREY] } });
    assert.strictEqual(none.all('[data-setup="back"]').length, 0);
    const empty = await setup({ drives: { drives: [GREY] }, 'POST places': refuse('no_recovery_key') });
    await choose(empty, 'd2');
    assert.ok(empty.says('setup.key.title') && !empty.all('[data-setup="back"]').length, empty.text());
  });

  await test('without a key and without a drive yet, it says that an old drive brings one', async () => {
    const at = await setup({ now: BARE, drives: { drives: [] } });
    assert.ok(at.says('setup.key.title') && at.says('join.first'), at.text());
    at.journal.drives = { drives: [BLUE] };
    await at.pass(12000);
    assert.ok(at.says('setup.title') && at.says('join.row', [['size', '2.0 TB']]), at.text());
  });

  await test('a drive that this journal has the key of is used without typing it', async () => {
    for (const kind of ['external', 'internal']) {
      const at = await setup({ drives: { drives: [{ ...BLUE, kind, archive: 'same_key' }] } });
      assert.ok(at.says('join.row.same', [['size', '2.0 TB']]), at.text());
      await at.pick('input[value="d1"]', 'd1');
      assert.ok(at.says('join.same') && at.says('join.old') && !at.says('setup.one.copy'), 'what it means is said before the button');
      await use(at);
      assert.deepStrictEqual(posts(at), [{ drive: 'd1', kind, ...(kind === 'internal' ? { internal_ok: true } : {}) }]);
      assert.ok(at.says('join.doing', PLACE) && !at.says('setup.trying', PLACE), at.text());
    }
  });

  await test('what may still need another key is said on the page of the drive', async () => {
    for (const others of [true, undefined]) {
      const at = await open('?place=p1', { 'places/p1': { id: 'p1', name: 'blue drive', kind: 'external', there: true, holds: 2, lacks: 0, found: {}, key: { is: 'current', others } }, out: { out: [] }, drives: { drives: [] } }).mount();
      assert.strictEqual(at.says('join.others'), Boolean(others), at.text());
    }
  });

  await test('what may be missing is said where the bundle is, and on the drive', async () => {
    const at = await open('', { bundles: listed(() => [row(1, { no_list: true }), row(2)]), out: { out: [] } }).mount();
    assert.strictEqual(at.text('.archive-row-facts').split(at.words('list.unsure')).length, 2, at.text());
    const yet = [{ place: 'p1', name: 'blue drive', count: 2 }, { place: 'p2', name: 'red drive', count: 1 }, { place: 'p3', name: 'grey drive', count: 0 }];
    const some = await open('', { bundles: listed(() => [row(1), row(2)], { unlisted: yet }), out: { out: [] } }).mount();
    const notes = some.all('[data-zone="yet"] p').map((one) => one.textContent.replace(/\s+/g, ' ').trim());
    assert.strictEqual(notes.length, 2, some.text());
    assert.ok(notes[0].startsWith(some.words('list.yet', [['count', '2'], ['count_quantity', 2], ['place', 'blue drive']])) && notes[1].includes('red drive'), notes.join());
    assert.strictEqual(some.all('[data-zone="yet"] a')[0].getAttribute('href'), '/app/archive/?place=p1');
    const found = await open('?q=old', { bundles: listed(() => [row(1), row(2)], { unlisted: yet }), search: { hits: [] }, out: { out: [] } }).mount();
    assert.ok(found.text().includes('old drive 1') && found.all('[data-zone="yet"] p').length === 2, 'whoever looks for one that is missing needs it most');
    const zero = await open('', { bundles: listed(() => [], { unlisted: yet.slice(2) }), out: { out: [] } }).mount();
    assert.ok(zero.text('[data-zone="first"]'), zero.text());
    const none = await open('', { bundles: listed(() => [], { unlisted: yet }), out: { out: [] } }).mount();
    assert.ok(none.all('[data-zone="yet"] p').length === 2 && !none.text('[data-zone="first"]'), none.text());
    // Parts that don't open are no bundle to count, and the archive isn't empty all the same.
    const named = (over) => open('', { now: { ...ON, unlisted: [{ place: 'p1', name: 'blue drive' }], ...over }, bundles: listed(() => []), out: { out: [] } }).mount();
    const parts = await named({});
    assert.ok(parts.says('list.reading', PLACE) && parts.says('list.yet.go') && !parts.says('list.reading.go') && !parts.text('[data-zone="first"]'), parts.text());
    const going = await named({ unread: [{ place: 'p1', name: 'blue drive' }] });
    assert.ok(going.all('[data-zone="yet"] p').length === 1 && going.says('list.reading.go'), 'one note for each drive');
    const count = await open('', { now: { ...ON, unlisted: [{ place: 'p1', name: 'blue drive' }] }, bundles: listed(() => [], { unlisted: yet }), out: { out: [] } }).mount();
    assert.ok(count.all('[data-zone="yet"] p').length === 2 && !count.says('list.reading', PLACE), count.text());
    for (const no_list of [true, undefined]) {
      const one = await open('?bundle=b3', { 'bundles/b3': { ...B3, files: 21052, not_saved: 0, no_list }, out: { out: [] } }).mount();
      assert.strictEqual(one.says('join.unsure'), Boolean(no_list), one.text());
    }
    // Not one whole file: there is nothing to take out, and no doubt that something is missing.
    // What is missing is counted in `files` too.
    const LOST_ONE = { files: 1, not_saved: 1, bytes: 0, groups: [{ kind: 'video', files: 1 }], problems: { damaged: 1 } };
    const nothing = (more) => open('?bundle=b3', { 'bundles/b3': { ...B3, stars: 2, no_list: true, ...LOST_ONE, original: { is: 'keep', why: 'files_missing' }, ...more }, 'bundles/b3/remove': { frees: 0, places: [], erased_at: '2027-02-01T09:00:00Z', imports_stay: 0 }, 'bundles/b3/parts': { parts: [] }, out: { out: [] } }).mount();
    const newOne = (a) => a.getAttribute('href') === '/app/archive/?bundle=n3';
    const back = await nothing({ again: 'n3' });
    assert.ok(back.says('join.bare.again') && !back.says('join.bare') && back.all('a').some(newOne), back.text());
    const half = await nothing({ again: 'n3', files: 3 });
    assert.ok(!half.says('join.bare.again') && !half.all('a').some(newOne), half.text());
    for (const [files, last] of [[1, false], [3, true]]) {
      const leaves = await nothing({ files });
      await leaves.press('[data-bundle="remove"]');
      assert.ok(leaves.says('remove.next') && leaves.says('remove.last') === last && !leaves.says('remove.again'), leaves.text());
    }
    const away = await nothing({ files: 3, state: 'lost', places: [{ place: 'p1', name: 'blue drive', state: 'lost', since: '2027-01-01T09:00:00Z' }] });
    assert.ok(away.says('bundle.keep.missing') && !away.says('join.unsure'), away.text());
    const leaves = await nothing({ again: 'n3' });
    await leaves.press('[data-bundle="remove"]');
    assert.ok(leaves.says('remove.again') && !leaves.says('remove.last'), leaves.text());
    const ALL_WHOLE = { files: 3, not_saved: 0, bytes: 9, groups: [{ kind: 'video', files: 3 }], problems: {} };
    for (const [more, is] of [[{ no_list: true, ...LOST_ONE }, 'bare'], [{ no_list: true, files: 0, not_saved: 0, bytes: 0, groups: [], problems: {} }, 'bare'], [{ no_list: true, ...LOST_ONE, files: 3 }, 'keep'], [{ no_list: true, ...ALL_WHOLE }, 'unsure'], [LOST_ONE, 'keep'], [ALL_WHOLE, 'keep']]) {
      const bare = is === 'bare';
      const one = await open('?bundle=b3', { 'bundles/b3': { ...B3, stars: 2, original: { is: 'keep', why: 'files_missing' }, ...more }, out: { out: [] } }).mount();
      assert.ok(one.says('join.bare') === bare && (one.says('bundle.keep.missing') || one.says('bundle.keep.damaged')) === (is === 'keep') && one.says('out.go') === !bare && one.says('remove.go'), one.text());
      assert.strictEqual(one.says('join.unsure'), is === 'unsure', 'either something is known to be missing, or nobody can tell');
      assert.strictEqual(one.says('stars.of', [['count', '2']]), !bare, 'stars are for a whole copy: ' + one.text());
    }
    for (const unlisted of [1, 2]) {
      const page = await open('?place=p1', { 'places/p1': { id: 'p1', name: 'blue drive', kind: 'external', there: true, holds: 2, lacks: 0, found: { at: '2026-12-21' }, unlisted }, out: { out: [] }, drives: { drives: [] } }).mount();
      const many = [['count', String(unlisted)], ['count_quantity', unlisted]];
      assert.ok(!page.says('drive.found.title'));
      assert.ok(page.says('join.nameless', many) && !page.says('join.unlisted', many), 'everything was read: ' + page.text());
    }
    for (const unknown_pieces of [0, 1, 7]) {
      const P1 = { id: 'p1', name: 'blue drive', kind: 'external', there: true, holds: 2, lacks: 0, checked: '2026-12-21', found: { at: '2026-12-21' }, unknown_pieces };
      const page = await open('?place=p1', { 'places/p1': P1, out: { out: [] }, drives: { drives: [] } }).mount();
      assert.strictEqual(page.says('join.closed.title'), unknown_pieces > 0, page.text());
      assert.ok(!page.says('list.unsure') && !page.text().includes('0 bundles'));
      assert.strictEqual(page.says('drive.found.title'), !unknown_pieces, page.text());
      if (unknown_pieces) assert.ok(page.says('join.closed', [['count', String(unknown_pieces)], ['count_quantity', unknown_pieces]]), page.text());
    }
  });

  await test('the journal that had the drive before says whose it is now', async () => {
    const taken_over = [{ place: 'p1', name: 'blue drive' }];
    const now = { ...NOW, stars: 0, reason: { code: 'taken_over', place: 'p1' }, next: { do: 'taken_over', place: 'p1' }, taken_over };
    const P1 = { id: 'p1', name: 'blue drive', kind: 'external', there: false, seen: '2026-12-30', holds: 2, lacks: 0, checked: '2026-12-21', found: {}, taken_over: true };
    const at = await open('', { now, out: { out: [] }, bundles: listed(() => [row(1)]) }).mount();
    assert.ok(at.text('.archive-strip-words').startsWith(at.words('why.taken', PLACE)) && at.says('next.key.see'), at.text());
    assert.strictEqual(at.one('[data-archive-to]').getAttribute('href'), '/app/archive/?place=p1');
    const page = await open('?place=p1', { now, 'places/p1': P1, out: { out: [] }, drives: { drives: [] } }).mount();
    assert.ok(page.says('join.taken', PLACE), page.text());
    const again = await asking({ now, drives: { drives: [BLUE] } });
    assert.ok(again.says('join.title', PLACE) && !again.says('join.backup'), 'a backup of the other journal is no way back');
    assert.ok((await asking({ now: { ...OFF, taken_over: [], unread: [] } })).says('join.backup'), 'an empty list is none');
    // What was removed here stays on the drive, and is said before the button.
    const none = { state: 'none' };
    for (const mine of [now.key, none]) {
      assert.ok((await asking({ now: { ...now, key: mine }, drives: { drives: [BLUE] } })).says('join.again'), JSON.stringify(mine));
      assert.ok(!(await asking({ now: { ...OFF, key: mine }, drives: { drives: [BLUE] } })).says('join.again'), JSON.stringify(mine));
    }
    for (const [is, where] of [[true, now], [false, OFF]]) {
      const same = await setup({ now: where, drives: { drives: [{ ...BLUE, archive: 'same_key' }] } });
      await same.pick('input[value="d1"]', 'd1');
      assert.ok(same.says('join.same') && same.says('join.again') === is, same.text());
    }
    const change = await asking({ now, drives: { drives: [{ ...BLUE, own: 'change' }] } });
    assert.ok((await setup({ now, drives: { drives: [{ ...BLUE, own: 'change' }] } })).says('join.row.taken', [['size', '2.0 TB']]), 'the key of the drive is not enough');
    // Also once it was called lost there. Only its own newer key is in a backup of its own.
    const gave = await asking({ drives: { drives: [{ ...BLUE, own: 'change' }] } });
    assert.ok(gave.says('join.lede.taken') && !gave.says('join.newer.backup'), gave.text());
    const newer = await asking({ now, drives: { drives: [{ ...BLUE, archive: 'newer_key', own: 'change' }] } });
    assert.ok(newer.says('join.lede.newer') && newer.says('join.newer.backup') && newer.says('join.change.title'), newer.text());
    assert.ok(change.says('join.lede.taken') && change.says('join.change') && !change.says('join.newer.backup') && !change.says('join.change.title') && !change.says('join.lede.newer'), change.text());
    // What it knew of the drive isn't so anymore, wherever it says so.
    for (const there of [true, false]) {
      const bar = { of: 40 * GB, parts: [{ place: 'p1', name: 'blue drive', kind: 'external', there, checked: '2026-12-21', fresh: 40 * GB }] };
      const places = [{ place: 'p1', name: 'blue drive', state: 'saved', there, checked: '2026-12-21', since: '2026-12-20', unreadable: 2 }];
      for (const given of [taken_over, [], [{ place: 'p2', name: 'red drive' }]]) {
        const is = given === taken_over;
        const card = await open('?page=kept', { now: { ...now, taken_over: given, bar }, out: { out: [] } }).mount();
        const mine = await open('?bundle=b3', { now: { ...now, taken_over: given, bar }, 'bundles/b3': { ...B3, state: 'in_archive', places }, out: { out: [] } }).mount();
        for (const one of [card, mine]) {
          const words = one.text('.archive-place');
          assert.strictEqual(words.includes(one.words('why.taken', PLACE)), is, words);
          assert.strictEqual(one.all('.archive-place .archive-bar i').length > 0, one === card && !is, 'the bar says it too');
          assert.strictEqual(words.includes(one.words('kept.checked', [['day', one.window.SolArchiveStars.day('2026-12-21')]])), !is, words);
          assert.strictEqual(words.includes(one.words('kept.away')), !is && !there, words);
        }
      }
    }
    const facts = await open('?place=p1', { now, 'places/p1': { ...P1, lacks: 1, found: { at: '2026-12-21' } }, out: { out: [] }, drives: { drives: [] } }).mount();
    assert.ok(!facts.says('drive.holds') && !facts.says('drive.lacks') && !facts.says('drive.found.title') && facts.says('drive.checked'), facts.text());
    assert.ok(!page.says('drive.seen', [['day', page.window.SolArchiveStars.day('2026-12-30')]]) && !page.all('[data-drive="check"]').length && !page.says('drive.check.plug'), page.text());
    assert.strictEqual(page.all('[data-drive="lost"]').length, 1, 'and they can start with another one');
    const lost = await open('?place=p1', { now: { ...NOW, reason: { code: 'lost_drive', count: 1 } }, 'places/p1': { ...P1, state: 'lost', since: '2027-01-01T09:00:00Z' }, out: { out: [] }, drives: { drives: [] } }).mount();
    assert.ok(!lost.says('join.taken', PLACE), 'nobody here uses it anymore');
    page.journal['places/new'] = { state: 'none' };
    page.journal.drives = { drives: [{ ...BLUE, archive: 'same_key' }] };
    await page.link(page.words('join.taken.go'));
    assert.ok(page.url.endsWith('?page=setup') && page.says('join.row.same', [['size', '2.0 TB']]), page.text());
    // Something else can stand beside the stars first.
    const due = await open('?page=setup', { now: { ...now, reason: { code: 'key_overdue' }, next: { do: 'test_key' } }, drives: { drives: [BLUE] }, 'places/new': { state: 'none' }, out: { out: [] } }).mount();
    assert.ok(due.says('join.row', [['size', '2.0 TB']]), due.text());
  });

  await test('a drive that was not read to its end is not one with nothing on it', async () => {
    const unread = [{ place: 'p1', name: 'blue drive' }];
    for (const [more, now, id] of [[{ holds: 0 }, { ...NOW, unread }, 'join.unread'], [{ holds: 2 }, { ...NOW, unread }, 'join.unread'], [{ holds: 0 }, { ...NOW, unread: [{ place: 'p2' }] }, 'lost.ask.knows.none']]) {
      const at = await open('?place=p1', { now, 'places/p1': { id: 'p1', name: 'blue drive', kind: 'external', there: true, holds: 0, lacks: 0, found: {}, ...more }, out: { out: [] }, drives: { drives: [] } }).mount();
      const none = id === 'join.unread' && !more.holds;
      assert.strictEqual(at.says('drive.holds'), !none, at.text());
      await at.press('[data-drive="lost"]');
      const is = (one) => at.says(one, [['strong', ''], ['end', '']]);
      assert.ok(is(id) && is('join.unread') === (id === 'join.unread') && is('lost.ask.knows.none') === (id !== 'join.unread'), at.text());
    }
    for (const more of [{ unlisted: 2 }, { unknown_pieces: 1 }]) {
      const at = await open('?place=p1', { 'places/p1': { id: 'p1', name: 'blue drive', kind: 'external', there: true, holds: 0, lacks: 0, found: {}, ...more }, out: { out: [] }, drives: { drives: [] } }).mount();
      assert.ok(!at.says('drive.holds'), at.text());
      await at.press('[data-drive="lost"]');
      assert.ok(at.says('join.unread', [['strong', ''], ['end', '']]), at.text());
    }
    // One that only has bundles no list of this journal covers isn't empty either.
    const unlisted = [{ place: 'p1', name: 'blue drive' }];
    const closed = await open('?page=kept', { now: { ...ON, unlisted, bar: { of: 0, parts: [{ place: 'p1', name: 'blue drive', kind: 'external', there: true }] } }, out: { out: [] } }).mount();
    assert.ok(closed.says('kept.unread') && !closed.says('kept.nothing') && !closed.says('setup.another'), closed.text());
    for (const more of [{ unread }, { unlisted }, { unread: [], unlisted: [] }]) {
      const quiet = await open('', { now: { ...ON, stars: undefined, reason: undefined, next: { do: 'bring_in' }, waiting: {}, ...more }, bundles: listed(() => []), out: { out: [] } }).mount();
      const some = Boolean((more.unread || more.unlisted).length);
      assert.ok(quiet.text('.archive-strip-words').startsWith(some ? quiet.words('why.unlisted', PLACE) : quiet.words('why.empty')), quiet.text('.archive-strip-words'));
    }
    // Where it's all kept, too: it isn't empty, and no other drive is offered.
    for (const [fresh, of] of [[0, 0], [0, 40 * GB], [40 * GB, 40 * GB]]) {
      for (const left of [unread, []]) {
        const at = await open('?page=kept', { now: { ...ON, unread: left, bar: { of, parts: [{ place: 'p1', name: 'blue drive', kind: 'external', there: true, fresh }] } }, out: { out: [] } }).mount();
        assert.strictEqual(at.says('kept.unread'), left.length > 0, at.text());
        assert.strictEqual(at.says('kept.nothing'), !left.length && !of, at.text());
        assert.strictEqual(at.says('setup.another'), !left.length && !fresh, at.text());
        assert.strictEqual(at.text().includes('40 GB') || at.text().includes('40.0 GB'), of > 0 && (fresh > 0 || !left.length), at.text());
      }
    }
    // When that stopped, the line beside the stars leads there.
    const halt = await open('', { now: { ...ON, next: { do: 'take_in', place: 'p1' }, unread }, bundles: listed(() => []), 'places/new': { ...HALTED, place: 'p1' }, drives: { drives: [BLUE] }, out: { out: [] } }).mount();
    assert.ok(halt.text('.archive-strip-words').endsWith(halt.words('next.key.see')) && halt.one('[data-archive-to]').getAttribute('href') === '/app/archive/?place=p1', halt.text());
    // After that, nobody can say that nothing was lost.
    const LOST = { id: 'p1', name: 'blue drive', state: 'lost', since: '2027-01-01T09:00:00Z' };
    for (const [places, rows, says] of [[[{ ...LOST, unread: true }], [], true], [[LOST], [], false], [[{ ...LOST, unread: true }, { ...LOST, id: 'p2', name: 'red drive' }], [row(1, { state: 'lost' })], true]]) {
      const gave = await open('?page=lost', { now: { ...ON, reason: { code: 'lost_drive', count: rows.length } }, places: { places }, bundles: listed(() => rows), 'bundles/b1/remove': {}, out: { out: [] }, drives: { drives: [] } }).mount();
      assert.strictEqual(gave.says('list.reading', PLACE), says, gave.text());
      assert.ok(!gave.says('list.reading', [['place', 'red drive']]));
      assert.strictEqual(gave.says('lost.none'), !says, gave.text());
      assert.strictEqual(gave.says('lost.none.title'), !says, gave.text());
    }
    // And what came out of it isn't all there was.
    for (const [more, all] of [[{ unread }, false], [{ unlisted }, false], [{}, true]]) {
      for (const what of ['everything', 'lost']) {
        const o1 = { id: 'o1', what, place: what === 'lost' ? 'p1' : undefined, name: 'archive 2027-01-01', state: 'done', to: { path: '/home/ada/Downloads', folder: 'Downloads' }, since: '2027-01-01T18:00:00Z', ended: '2027-01-01T19:00:00Z', done: { files: 12, bytes: GB }, of: { files: 12, bytes: GB }, missing: { files: 0, folders: 0, links: 0 }, renamed: 0, bundles: 3, not_in: [] };
        const came = await open('?out=o1', { now: { ...ON, ...more }, 'out/o1': o1, out: { out: [o1] }, places: { places: [] }, 'places/p1': LOST, browse: { entries: [] }, bundles: listed(() => []), drives: { drives: [] } }).mount();
        const whole = all || what === 'lost';
        assert.strictEqual(came.says('out.done.bundles', [['count', '3'], ['count_quantity', 3]]), whole, came.text());
        assert.strictEqual(came.says('out.done.some', [['count', '12'], ['count_quantity', 12]]), !whole, came.text());
      }
    }
    // Nor when the drive was called lost before or since, and then it's to be kept.
    for (const unread_ of [true, undefined]) {
      for (const what of ['everything', 'lost']) {
        const one = { ...LOST, since: '2027-01-02T09:00:00Z', unread: unread_ };
        const o1 = { id: 'o1', what, place: what === 'lost' ? 'p1' : undefined, name: 'archive 2027-01-01', state: 'done', to: { path: '/home/ada/Downloads', folder: 'Downloads' }, since: '2027-01-01T18:00:00Z', ended: '2027-01-01T19:00:00Z', done: { files: 12, bytes: GB }, of: { files: 12, bytes: GB }, missing: { files: 0, folders: 0, links: 0 }, renamed: 0, bundles: 3, not_in: [] };
        const came = await open('?out=o1', { now: { ...ON, bar: { of: 0, parts: [] } }, 'out/o1': o1, out: { out: [o1] }, places: { places: [one] }, 'places/p1': one, browse: { entries: [] }, bundles: listed(() => []), drives: { drives: [] } }).mount();
        assert.strictEqual(came.says('out.done.bundles', [['count', '3'], ['count_quantity', 3]]), !unread_, came.text());
        assert.ok(came.says(unread_ ? 'out.done.unread' : 'out.done.lost', PLACE) && !came.says(unread_ ? 'out.done.lost' : 'out.done.unread', PLACE), came.text());
      }
    }
    // Nor before it's known how the drive stands.
    for (const what of ['everything', 'lost']) {
      const o3 = { id: 'o1', what, place: what === 'lost' ? 'p1' : undefined, name: 'archive 2027-01-01', state: 'done', to: { path: '/home/ada/Downloads', folder: 'Downloads' }, since: '2027-01-01T18:00:00Z', ended: '2027-01-01T19:00:00Z', done: { files: 12, bytes: GB }, of: { files: 12, bytes: GB }, missing: { files: 0, folders: 0, links: 0 }, renamed: 0, bundles: 3, not_in: [] };
      const came = await open('?out=o1', { now: { ...ON, bar: { of: 0, parts: [] } }, 'out/o1': o3, out: { out: [o3] }, places: refuse('place_failing'), 'places/p1': refuse('place_failing'), browse: { entries: [] }, bundles: listed(() => []), drives: { drives: [] } }).mount();
      assert.ok(came.says('out.done.some', [['count', '12'], ['count_quantity', 12]]) && !came.says('out.done.bundles', [['count', '3'], ['count_quantity', 3]]) && !came.text().includes('until they'), came.text());
    }
    // Of two that were called lost, it names the one that wasn't read to its end.
    const two = [{ ...LOST, id: 'p2', name: 'red drive', since: '2027-01-02T08:00:00Z' }, { ...LOST, since: '2027-01-02T09:00:00Z', unread: true }];
    const o2 = { id: 'o1', what: 'everything', name: 'archive 2027-01-01', state: 'done', to: { path: '/home/ada/Downloads', folder: 'Downloads' }, since: '2027-01-01T18:00:00Z', ended: '2027-01-01T19:00:00Z', done: { files: 12, bytes: GB }, of: { files: 12, bytes: GB }, missing: { files: 0, folders: 0, links: 0 }, renamed: 0, bundles: 3, not_in: [] };
    const which = await open('?out=o1', { now: { ...ON, bar: { of: 0, parts: [] } }, 'out/o1': o2, out: { out: [o2] }, places: { places: two }, 'places/p1': two[1], 'places/p2': two[0], browse: { entries: [] }, bundles: listed(() => []), drives: { drives: [] } }).mount();
    assert.ok(which.says('out.done.unread', PLACE), which.text());
    // Giving it up promises no list of what was on it.
    for (const more of [{ unread }, { unlisted }, { unread: [] }]) {
      const [left] = Object.values(more);
      const at = await setup({ now: { ...OFF, ...more }, 'places/new': { state: 'failed', try: 4, drive: 'd2', name: 'grey drive', code: 'place_in_use', in_use: { place: 'p1', name: 'blue drive' }, steps: [] } });
      const grey = [['drive', 'grey drive']];
      assert.ok(at.says('setup.used.other.unread', grey) === left.length > 0 && at.says('setup.used.other', grey) === !left.length, at.text());
    }
    // The front page says so too, and leads to how far it is.
    const at = await open('', { now: { ...ON, unread }, bundles: listed(() => [row(1)]), 'places/new': { state: 'none' }, 'places/p1': { ...HERE, coming: { step: 'reading', done: 40, of: 400 } }, drives: { drives: [] }, out: { out: [] } }).mount();
    assert.ok(at.says('list.reading', PLACE) && at.text().includes('old drive 1'), at.text());
    await at.link(at.words('list.reading.go'));
    assert.ok(at.url.endsWith('?place=p1') && at.says('join.far', [['percent', '10']]), at.text());
    for (const [more, says] of [[{ now: { ...ON, unread } }, true], [{ now: ON }, false]]) {
      const none = await open('', { bundles: listed(() => []), out: { out: [] }, ...more }).mount();
      assert.strictEqual(none.says('list.reading', PLACE), says);
      assert.strictEqual(Boolean(none.text('[data-zone="first"]')), !says, 'it is not an archive with nothing in it');
    }
  });

  await test('the page of the drive says how far it is, whoever began it, and goes on when it stopped', async () => {
    const zone = (at) => at.text('[data-zone="coming"]');
    const drive = (more) => open('?place=p1', { now: { ...ON, unread: [{ place: 'p1', name: 'blue drive' }] }, 'places/p1': { ...HERE, holds: 1, checked: '2026-12-21', found: { at: '2026-12-21' }, ...more }, out: { out: [] }, drives: { drives: [] } }).mount();
    const at = await drive({ coming: { step: 'reading', done: 40, of: 400 } });
    assert.ok(at.says('kept.unread') && at.says('join.doing.how') && at.says('join.step.read') && at.says('join.far', [['percent', '10']]), at.text());
    assert.ok(!at.all('[data-drive="check"]').length && !at.says('drive.found.title') && !at.all('[data-drive="try_again"]').length, 'no check begins while bundles come in');
    for (const coming of [{ step: 'reading' }, undefined]) {
      const late = await drive({ coming, amber: '2026-10-01' });
      assert.strictEqual(late.says('drive.due'), !coming, late.text());
    }
    await at.press('[data-drive="lost"]');
    assert.ok(!zone(at) && at.says('join.unread', [['strong', ''], ['end', '']]), at.text());
    // The drive's own answer is enough for that.
    const alone = await open('?place=p1', { now: ON, 'places/p1': { ...HERE, coming: { step: 'reading' } }, out: { out: [] }, drives: { drives: [] } }).mount();
    assert.ok(!alone.says('drive.holds'), alone.text());
    await alone.press('[data-drive="lost"]');
    assert.ok(alone.says('join.unread', [['strong', ''], ['end', '']]), alone.text());
    await at.press('[data-drive="lost_no"]');
    at.journal['places/p1'] = { ...at.journal['places/p1'], coming: { step: 'adding' } };
    await at.pass(2000);
    assert.ok(at.says('join.step.read.done') && !at.says('join.far', [['percent', '10']]), at.text());
    for (const [more, id, args] of [[{ waits: 'drive' }, 'join.waits', PLACE], [{ waits: 'room', free_up: 3 * GB }, 'join.waits.room', [['size', '3.0 GB']]]]) {
      assert.ok((await drive({ coming: { step: 'adding', ...more } })).says(id, args), id);
    }
    // While it only waits, there's no need to look every two seconds.
    const idle = await drive({ coming: { step: 'adding', waits: 'drive' } });
    const looks = idle.reads('places/p1').length;
    await idle.pass(8000);
    assert.strictEqual(idle.reads('places/p1').length, looks);
    at.journal['places/p1'] = { ...at.journal['places/p1'], coming: { step: 'reading', code: 'place_failing' } };
    const before = at.reads('now').length;
    await at.pass(2000);
    assert.ok(at.says('join.halted.failing') && at.says('join.halted.keep') && !at.says('join.doing.how') && at.reads('now').length > before, at.text());
    at.journal['POST places/p1/try_again'] = {};
    await at.press('[data-drive="try_again"]');
    assert.ok(zone(at).includes(at.words('bundle.asked')) && !at.all('[data-drive="try_again"]').length, 'one press is enough');
    assert.deepStrictEqual(at.sent, [['POST places/p1/try_again', {}]]);
    at.journal['places/p1'] = { ...at.journal['places/p1'], coming: { step: 'reading', done: 0, of: 400 } };
    await at.pass(2000);
    assert.ok(at.says('join.doing.how') && !zone(at).includes(at.words('bundle.asked')), at.text());
    delete at.journal['places/p1'].coming;
    at.journal.now = ON;
    at.journal['places/p1'] = { ...at.journal['places/p1'] };
    await at.pass(2000);
    assert.ok(!zone(at) && !at.says('kept.unread') && at.all('[data-drive="check"]').length === 1, at.text());
    // A reason this page doesn't know is said as it came.
    const odd = await drive({ coming: { code: 'odd_<b>' } });
    assert.ok(odd.says('join.halted.other') && zone(odd).includes('odd_<b>'), odd.text());
    // One check that's under way already is said, and nothing of a drive that isn't this journal's.
    assert.ok((await drive({ coming: { step: 'reading' }, check: { state: 'running', done: 1, of: 2 } })).says('drive.check.running'));
    for (const more of [{ state: 'lost', since: '2027-01-01T09:00:00Z' }, { taken_over: true }, { key: { is: 'newer' } }]) assert.ok(!zone(await drive({ coming: { step: 'reading' }, ...more })), JSON.stringify(more));
  });

  await test('bundles without a whole list: how far it is, what it waits for, and what is left in the end', async () => {
    const zone = (at) => at.text('[data-zone="rest"]');
    const two = [['count', '2'], ['count_quantity', 2]];
    const drive = (more) => open('?place=p1', { now: { ...ON, unlisted: [{ place: 'p1', name: 'blue drive' }] }, 'places/p1': { ...HERE, holds: 1, checked: '2026-12-21', found: { at: '2026-12-21' }, unlisted: 2, ...more }, out: { out: [] }, drives: { drives: [] } }).mount();
    const at = await drive({ reading: { done: 40, of: 400 }, amber: '2026-10-01' });
    assert.ok(at.says('join.rest.title') && at.says('join.unlisted', two) && at.says('join.rest') && at.says('join.far', [['percent', '10']]), at.text());
    assert.ok(!at.all('[data-drive="try_again"]').length && !at.says('join.nameless', two) && !at.says('kept.unread'), at.text());
    assert.ok(!at.all('[data-drive="check"]').length && !at.says('drive.due'), 'no check begins before the end');
    // It counts down, and is read again every two seconds.
    at.journal['places/p1'] = { ...at.journal['places/p1'], reading: { done: 300, of: 400 }, unlisted: 1 };
    const before = at.reads('now').length;
    await at.pass(2000);
    assert.ok(zone(at).includes(at.words('join.unlisted', [['count', '1'], ['count_quantity', 1]])) && at.says('join.far', [['percent', '75']]) && at.reads('now').length > before, at.text());
    await at.press('[data-drive="lost"]');
    assert.ok(!zone(at) && at.says('join.unread', [['strong', ''], ['end', '']]), at.text());
    await at.press('[data-drive="lost_no"]');
    // Before the first answer nobody knows how much it is.
    const turn = await open('?place=p1', { now: ON, 'places/p1': { ...HERE, holds: 1, reading: {} }, out: { out: [] }, drives: { drives: [] } }).mount();
    assert.ok(turn.says('join.rest') && !/%/.test(zone(turn)), zone(turn));
    await turn.press('[data-drive="lost"]');
    assert.ok(turn.says('join.unread', [['strong', ''], ['end', '']]), turn.text());
    // A check doesn't wait while it only waits.
    for (const [more, id, args, again] of [[{ waits: 'drive' }, 'join.waits', PLACE, 1], [{ waits: 'room', free_up: 3 * GB }, 'join.waits.room', [['size', '3.0 GB']], 0]]) {
      const waits = await drive({ reading: { done: 40, of: 400, ...more } });
      assert.ok(waits.says(id, args) && waits.all('[data-drive="check"]').length === 1 && waits.all('[data-drive="try_again"]').length === again, waits.text());
      const looks = waits.reads('places/p1').length;
      await waits.pass(8000);
      assert.strictEqual(waits.reads('places/p1').length, looks);
    }
    const away = await drive({ there: false, reading: { waits: 'drive' } });
    assert.ok(away.says('join.waits', PLACE) && !away.all('[data-drive="try_again"]').length, 'a drive that is away has to be plugged in first');
    // The line beside the stars is read again once that changes.
    const stopped = await drive({ reading: { done: 40, of: 400 } });
    for (const reading of [{ waits: 'drive' }, { code: 'place_failing' }]) {
      const reads = stopped.reads('now').length;
      stopped.journal['places/p1'] = { ...stopped.journal['places/p1'], reading };
      await stopped.pass(reading.code ? 30000 : 2000);
      assert.ok(stopped.reads('now').length > reads, JSON.stringify(reading));
    }
    assert.ok(stopped.says('kept.unread') && stopped.says('join.halted.failing') && stopped.says('join.unlisted', two) && !stopped.says('join.rest') && stopped.all('[data-drive="check"]').length === 1, stopped.text());
    stopped.journal['POST places/p1/try_again'] = {};
    await stopped.press('[data-drive="try_again"]');
    assert.ok(zone(stopped).includes(stopped.words('bundle.asked')) && !stopped.all('[data-drive="try_again"]').length, stopped.text());
    assert.deepStrictEqual(stopped.sent, [['POST places/p1/try_again', {}]]);
    // The lists come first, and nothing is final before this has begun.
    const first = await drive({ coming: { step: 'reading' } });
    assert.ok(first.says('join.unlisted', two) && !first.says('join.nameless', two) && !first.says('join.rest.title'), first.text());
    // What's left said no name at all. Whoever gives up that drive still has to know that.
    const end = await open('?place=p1', { now: ON, 'places/p1': { ...HERE, holds: 1, checked: '2026-12-21', unlisted: 2 }, out: { out: [] }, drives: { drives: [] } }).mount();
    assert.ok(end.says('join.nameless', two) && !end.says('join.unlisted', two) && end.all('[data-drive="check"]').length === 1, end.text());
    await end.press('[data-drive="lost"]');
    assert.ok(end.says('join.unread', [['strong', ''], ['end', '']]), end.text());
    // When a new list turns up in between, that goes first, and everything is said once.
    for (const more of [{ step: 'reading' }, { step: 'reading', waits: 'drive' }, { code: 'place_failing' }]) {
      const both = await drive({ coming: more, reading: { done: 40, of: 400, ...(more.step ? more : { code: 'place_failing' }) } });
      assert.ok(both.says('join.unlisted', two) && !both.says('join.rest.title') && !both.says('join.nameless', two) && both.text().split(both.words('kept.unread')).length === 2, both.text());
      assert.strictEqual(both.all('[data-drive="try_again"]').length, more.code ? 1 : 0, JSON.stringify(more));
    }
    const halt = await drive({ coming: { code: 'place_failing' }, reading: { done: 40, of: 400 } });
    const looked = halt.reads('places/p1').length;
    await halt.pass(8000);
    assert.strictEqual(halt.reads('places/p1').length, looked, 'nothing goes on, so nothing is asked every two seconds');
    // Nobody reads on from a drive that this journal's key doesn't open.
    const newer = await drive({ reading: { done: 1, of: 2 }, key: { is: 'newer' } });
    assert.ok(newer.says('join.unlisted', two) && !newer.says('join.rest.title') && !newer.says('join.nameless', two), newer.text());
  });

  await test('the first page says that an old drive can be used', async () => {
    const at = await open('', { now: OFF, out: { out: [] } }).mount();
    assert.ok(at.says('join.about'), at.text());
  });

  passed();
})().catch((error) => { console.error(error); process.exitCode = 1; });
