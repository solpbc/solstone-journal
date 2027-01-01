// SPDX-License-Identifier: AGPL-3.0-only
// Copyright (c) 2026 sol pbc

// The list, the search and the pages inside a bundle, each as part of the whole
// view. Looking never changes anything, so no answer here takes a write.
const assert = require('assert');
const { test, passed, refuse, open, row, listed, later, B3, NOW, GB } = require('./archive_page.js');

const many = (count) => Array.from({ length: count }, (_, n) => row(n + 1));
const list = (rows, journal = {}, search = '') => open(search, { bundles: listed(() => rows), ...journal }).mount();
const ROWS = '[data-zone="rows"] li';
const HITS = '[data-zone="hits"] li';

(async () => {
  await test('a row says where it came from, what is in it, its years, its size and how it stands', async () => {
    const rows = [
      row(1, { name: 'studio <b>', service: 'google_takeout', from: 'files', groups: [{ kind: 'mail', files: 2 }, { kind: 'photo', files: 9000 }, { kind: 'video', files: 30 }, { kind: 'other', files: 5 }], years: { 2016: 3, 2017: 9, 2018: 7 }, not_saved: 37, without_parts: ['part-3.zip'] }),
      row(2, { state: 'saving', percent: 71 }), row(3, { state: 'saving' }), row(4, { state: 'reading' }), row(5, { state: 'queued' }), row(6, { state: 'refused' }),
      row(7, { state: 'damaged', needs_you: 'failed' }), row(8, { state: 'reading', needs_you: 'missing_part' }), { id: 'b9', name: '', state: 'in_archive' }, row(10, { years: {} }), row(11, { years: { 2009: 4 } }),
    ];
    const at = await list(rows);
    const said = at.all(ROWS).map((one) => one.textContent.replace(/\s+/g, ' ').trim());
    assert.strictEqual(said.length, 11);
    assert.ok(/studio <b>.*9,000 photos.*30 videos.*5 other files.*37 files missing.*missing: part-3\.zip.*2016 – 2018.*51 GB/.test(said[0]), said[0]);
    assert.ok(!/mail/.test(said[0]), 'three groups at most');
    const chips = at.all(ROWS).map((one) => one.querySelector('.archive-chip')?.textContent);
    assert.deepStrictEqual(chips.map((one) => one === undefined), [true, false, false, false, false, false, false, false, true, true, true]);
    assert.ok(chips[1].includes('71') && new Set(chips.slice(1, 8)).size === 7, chips.join());
    assert.ok(said[8].length > 3 && !/undefined|NaN|\bnull\b/.test(at.root.textContent));
    assert.ok(/2009/.test(said[10]) && !/–/.test(said[10]) && !/\d{4}/.test(said[9].replace('old drive 10', '').replace(/21,050|30,112/g, '')));
  });

  await test('the years of every row stand on the same scale, and older ones are only in the words', async () => {
    const at = await list([row(1, { years: { 1904: 1, 1997: 1, 1998: 2, 2000: 1 } }), row(2, { years: { 2000: 5, 2026: 1 } })]);
    const bars = at.all(ROWS).map((one) => one.querySelectorAll('.archive-years i').map((bar) => bar.getAttribute('style')));
    assert.strictEqual(bars[0].length, 2);
    assert.strictEqual(bars[0][1].split(';')[0], bars[1][0].split(';')[0]);
    assert.ok(/inset-inline-start:0\.00%;width:6\.67%/.test(bars[0][0]) && /inset-inline-start:96\.67%/.test(bars[1][1]), bars.join());
    assert.ok(at.text(ROWS).includes('1904 – 2000'));
  });

  await test('every filter has the whole archive\'s number and sends its own question', async () => {
    const rows = [row(1), row(2), row(3, { from: 'files', service: 'google_takeout' }), row(4, { from: 'folder' }), row(5, { from: 'files', service: 'chatgpt', state: 'saving', percent: 3, needs_you: 'plug_in_place' })];
    const at = await list(rows);
    const shown = at.all('.archive-side [data-list-show]').map((one) => [one.getAttribute('data-list-show'), Number(one.children[1].textContent)]);
    assert.deepStrictEqual(shown, [['', 5], ['drive', 2], ['folder', 1], ['files', 2], ['s:chatgpt', 1], ['s:google_takeout', 1], ['me', 1], ['way', 1]]);
    for (const [show, given, count] of [['drive', { from: 'drive' }, 2], ['s:chatgpt', { service: 'chatgpt' }, 1], ['me', { needs_you: '1' }, 1], ['way', { state: 'queued,reading,saving' }, 1], ['', {}, 5]]) {
      await at.press(`[data-list-show="${show}"]`);
      assert.deepStrictEqual(at.reads('bundles').at(-1), { ...given, limit: '50' });
      assert.strictEqual(at.all(ROWS).length, count);
      assert.strictEqual(at.one('[aria-pressed="true"]').getAttribute('data-list-show'), show);
      assert.strictEqual(at.doc.activeElement.getAttribute('data-list-show'), show);
      assert.ok(at.text('.archive-rows-top').startsWith(String(count)));
    }
    await at.pick('[data-list-pick="sort"]', 'years');
    assert.deepStrictEqual(at.reads('bundles').at(-1), { sort: 'years', limit: '50' });
    assert.strictEqual(at.url, '/app/archive/?sort=years');
    await at.back();
    assert.strictEqual(at.one('[data-list-pick="sort"]').value, 'added');
    // The picked one stays when it leaves nothing, and a made-up one is none.
    const none = await list([row(1), row(2)], {}, '?show=way&sort=zzz&q=%20');
    assert.ok(none.text('[data-zone="end"]').length > 5 && none.one('[data-list-show="way"]').getAttribute('aria-pressed') === 'true');
    const shows = (at_) => at_.all('.archive-side [data-list-show]').map((each) => each.getAttribute('data-list-show'));
    assert.deepStrictEqual(shows(none), ['', 'way'], 'what holds all of it is no choice');
    assert.deepStrictEqual(shows(await list([row(1), row(2)], {}, '?show=folder')), ['', 'folder']);
    const made = await list([row(1), row(2)], {}, '?show=zzz&sort=zzz');
    assert.deepStrictEqual(made.reads('bundles')[0], { limit: '50' });
  });

  await test('one bundle has no filters, and nothing saved has no search', async () => {
    const one = await list([row(1)]);
    assert.deepStrictEqual([one.all('[data-list-show]').length, one.all('select').length, one.all('#archive-q').length], [0, 0, 1]);
    const first = await list([row(1, { state: 'saving', percent: 2 })], { now: { ...NOW, stars: undefined, bundles: 1 } });
    assert.deepStrictEqual([first.all('#archive-q').length, first.all(ROWS).length], [0, 1]);
    assert.ok(first.text('[data-zone="first"]').includes('on its way in') && first.text('[data-zone="first"]').includes('blue drive'));
    const asks = await list([row(1, { state: 'saving', needs_you: 'plug_in_place' })], { now: { ...NOW, stars: undefined, bundles: 1 } });
    assert.ok(!asks.text('[data-zone="first"]').includes('on its way in'), 'it waits for the owner');
    const none = await list([], { now: { ...NOW, stars: undefined, bundles: 0 } });
    assert.ok(none.text('[data-zone="first"]').includes('cold storage') && !none.all(ROWS).length && !none.text('[data-zone="end"]'));
    // Only bundles whose record is damaged are still bundles.
    const lost = await list([], { bundles: listed(() => [], { no_record: [{ id: 'b4', name: '', state: 'damaged' }] }) });
    assert.ok(/damaged/.test(lost.text(ROWS)) && !lost.text('[data-zone="first"]'));
    assert.ok(lost.text('.archive-rows-top') === '', 'one row needs no count');
  });

  await test('more rows come once, below, with the focus on the first new one', async () => {
    const at = await list(many(120));
    assert.strictEqual(at.all(ROWS).length, 50);
    at.fire('click', at.one('[data-archive-more="list"]'));
    at.fire('click', at.one('[data-archive-more="list"]'));
    await at.settle();
    assert.strictEqual(at.all(ROWS).length, 100);
    assert.deepStrictEqual(at.reads('bundles').map((one) => one.limit), ['50', '100']);
    assert.strictEqual(at.doc.activeElement.getAttribute('data-archive-bundle'), 'b51');
    await at.press('[data-archive-more="list"]');
    assert.deepStrictEqual([at.all(ROWS).length, at.all('[data-archive-more]').length], [120, 0]);
    assert.strictEqual(new Set(at.all(ROWS).map((one) => one.getAttribute('data-key'))).size, 120);
  });

  await test('the way back from the 110th bundle is at the 110th bundle', async () => {
    const at = await list(many(120), { 'bundles/b110': { ...row(110), places: [] }, shared: { pairs: [] } });
    await at.press('[data-archive-more="list"]');
    await at.press('[data-archive-more="list"]');
    at.view.scrollY = 6000;
    await at.press('a[data-archive-bundle="b110"]');
    assert.ok(at.url.endsWith('?bundle=b110') && at.view.scrollY === 0);
    await at.back();
    assert.deepStrictEqual([at.all(ROWS).length, at.view.scrollY, at.doc.activeElement.getAttribute('data-archive-bundle')], [120, 6000, 'b110']);
    // The way up is the same place, with the filter and the order it had.
    await at.pick('[data-list-pick="sort"]', 'size');
    at.view.scrollY = 1200;
    await at.press('a[data-archive-bundle="b10"]');
    await at.press('a.sol-parent');
    assert.deepStrictEqual([at.url, at.view.scrollY], ['/app/archive/?sort=size', 1200]);
  });

  await test('while something moves only its own row changes', async () => {
    const rows = [row(1, { state: 'saving', percent: 3 }), ...many(60).slice(1)];
    const at = await list(rows);
    await at.press('[data-archive-more="list"]');
    const nodes = at.all(ROWS).map((one) => one.children[0]);
    at.view.scrollY = 900;
    at.one('a[data-archive-bundle="b1"]').focus();
    rows[0] = { ...rows[0], percent: 44 };
    await at.pass(2400);
    assert.ok(at.text(ROWS).includes('44%'));
    assert.strictEqual(at.reads('bundles').at(-1).state, 'queued,reading,saving,refused,damaged');
    assert.deepStrictEqual(at.all(ROWS).map((one, n) => one.children[0] === nodes[n]), [false, ...Array(59).fill(true)]);
    assert.deepStrictEqual([at.doc.activeElement.getAttribute('data-archive-bundle'), at.view.scrollY], ['b1', 900]);
    rows[0] = row(1, { years: { 2001: 1 } });
    await at.pass(2400);
    assert.ok(at.text(ROWS).includes('2001') && at.all(ROWS).length === 60 && at.all('.archive-chip').length === 0);
    // Nothing moves, so it's asked seldom.
    const [before, draws] = [at.reads('bundles').length, at.doc.draws];
    await at.pass(20_000);
    assert.strictEqual(at.reads('bundles').length, before);
    await at.pass(40_000);
    assert.ok(at.reads('bundles').length > before);
    assert.strictEqual(at.doc.draws, draws, 'the same again draws nothing');
  });

  await test('a list that is open stays open while the rows change', async () => {
    const rows = [row(1, { state: 'saving', percent: 3 }), row(2), row(3)];
    const at = await list(rows);
    const select = at.one('[data-list-pick="show"]');
    select.focus();
    rows.push(row(4));
    await at.pass(4400);
    assert.strictEqual(at.all(ROWS).length, 4);
    assert.strictEqual(at.one('[data-list-pick="show"]'), select);
    at.doc.activeElement = at.doc.body;
    at.fire('focusout', select);
    await at.pass(100);
    assert.ok(at.text('[data-list-pick="show"]').includes('4'));
  });

  await test('a list that can\'t be read says so, and one that could stays', async () => {
    const journal = { bundles: new Error('no') };
    const at = await open('', journal).mount();
    assert.ok(at.all('[data-list-again="list"]').length === 1 && !at.text('[data-zone="first"]').includes('cold storage'));
    journal.bundles = listed(() => many(3));
    await at.press('[data-list-again="list"]');
    assert.strictEqual(at.all(ROWS).length, 3);
    journal.bundles = new Error('no');
    await at.press('[data-list-show="drive"]').catch(() => {});
    await at.pick('[data-list-pick="sort"]', 'name');
    assert.ok(at.all(ROWS).length === 3 && at.all('[data-list-again="list"]').length === 1);
  });

  await test('a new question keeps the old rows, dimmed, and only its own answer changes them', async () => {
    const slow = { name: later(), size: later() };
    const rows = [row(1), row(2), row(3, { from: 'files' })];
    const at = await list(rows, { bundles: (given) => (given.sort ? slow[given.sort].promise : listed(() => rows)(given)) });
    await at.pick('[data-list-pick="sort"]', 'name');
    assert.ok(at.all(ROWS).length === 3 && at.one('[data-zone="rows"]').classList.contains('is-old'));
    await at.pick('[data-list-pick="sort"]', 'size');
    slow.size.done(listed(() => [rows[2], rows[0], rows[1]])({ limit: 50 }));
    await at.settle();
    slow.name.done(listed(() => [rows[1], rows[0], rows[2]])({ limit: 50 }));
    await at.settle();
    assert.deepStrictEqual(at.all(ROWS).map((one) => one.getAttribute('data-key')), ['b3', 'b1', 'b2']);
    assert.ok(!at.one('[data-zone="rows"]').classList.contains('is-old'));
  });

  await test('words that were typed just before the page is left go nowhere', async () => {
    const at = await list(many(3), { 'bundles/b2': row(2), shared: { pairs: [] } });
    at.type('beach');
    await at.press('a[data-archive-bundle="b2"]');
    await at.pass(1_000);
    assert.deepStrictEqual([at.url, at.reads('search').length], ['/app/archive/?bundle=b2', 0]);
    await at.back();
    assert.strictEqual(at.one('#archive-q').value, '');
  });

  // ── search ──
  const HIT = (n, over = {}) => ({ bundle: 'b2', id: n, path: [`photos/beach ${n}.jpg`], what: 'file', kind: 'photo', size: 4e6, modified: '2019-07-04T14:02:11', preview: true, by: 'name', ...over });
  const answer = (hits, more = {}) => ({ hits, bundles: [{ bundle: 'b2', files: hits.length }], names: { b1: 'old drive 1', b2: 'old drive 2' }, waiting: 0, ...more });

  await test('typing asks once it rests, Enter asks at once, and emptying it brings the list back', async () => {
    const at = await list(many(3), { search: answer([HIT(1), HIT(2)]) }, '?show=drive&sort=size');
    for (const words of ['d', 'dr', 'dri']) { at.type(words); await at.pass(200); }
    assert.strictEqual(at.reads('search').length, 0);
    await at.pass(300);
    assert.deepStrictEqual(at.reads('search'), [{ q: 'dri', limit: '50' }]);
    assert.deepStrictEqual(at.reads('bundles').at(-1), { q: 'dri', limit: '50' });
    assert.deepStrictEqual([at.all(ROWS).length, at.all(HITS).length, at.all('[data-list-show]').length, at.all('select').length], [3, 2, 0, 0]);
    at.type('drive 2');
    await at.enter();
    assert.deepStrictEqual([at.reads('search').at(-1).q, at.all(ROWS).length], ['drive 2', 1]);
    assert.strictEqual(at.entries.length, 1, 'typing leaves no steps for Back');
    assert.strictEqual(at.url, '/app/archive/?show=drive&sort=size&q=drive+2');
    assert.strictEqual(at.doc.activeElement.getAttribute('id'), 'archive-q');
    const asks = at.asked.length;
    await at.enter();
    at.type('drive');
    at.fire('keydown', at.one('#archive-q'), { key: 'Enter', isComposing: true });
    await at.settle();
    assert.strictEqual(at.asked.length, asks, 'the same words, and a word that is still being put together, ask nothing');
    at.type('');
    await at.enter();
    assert.deepStrictEqual([at.url, at.all(HITS).length, at.all(ROWS).length], ['/app/archive/?show=drive&sort=size', 0, 3]);
    assert.deepStrictEqual(at.reads('bundles').at(-1), { from: 'drive', sort: 'size', limit: '50' });
  });

  await test('each half has its own number, its own nothing and its own failure', async () => {
    const at = await list(many(3), { search: answer([HIT(1)], { bundles: [{ bundle: 'b1', files: 1200 }, { bundle: 'b2', files: 34 }] }) }, '?q=zebra');
    assert.ok(/1,234/.test(at.text('[data-zone="hits-top"]')) && /0/.test(at.text('[data-zone="top"]')));
    assert.ok(at.text('[data-zone="end"]').length > 10 && /1,234/.test(at.text('[data-zone="said"]')));
    const broken = await list(many(3), { search: new Error('no') }, '?q=old');
    assert.ok(broken.all(ROWS).length === 3 && broken.all('[data-list-again="hits"]').length === 1);
    broken.journal.search = answer([]);
    await broken.press('[data-list-again="hits"]');
    assert.ok(!broken.all('[data-list-again="hits"]').length && broken.text('[data-zone="hits-end"]').length > 10);
    const names = await list(many(3), { search: answer([HIT(1)]), bundles: (given) => (given.q ? new Error('no') : listed(() => many(3))(given)) });
    names.type('beach');
    await names.enter();
    assert.ok(names.all(HITS).length === 1 && names.all('[data-list-again="list"]').length === 1);
  });

  await test('a late answer for old words changes nothing', async () => {
    const slow = { one: later(), two: later() };
    const names = { one: later(), two: later() };
    const at = await list(many(3), { search: ({ q }) => slow[q].promise, bundles: (given) => (given.q ? names[given.q].promise : listed(() => many(3))(given)) });
    at.type('one');
    await at.enter();
    at.type('two');
    await at.enter();
    slow.two.done(answer([HIT(2)]));
    await at.settle();
    slow.one.done(answer([HIT(1), HIT(3)]));
    names.two.done(listed(() => [row(2)])({ limit: 50 }));
    await at.settle();
    names.one.done(listed(() => [row(1)])({ limit: 50 }));
    await at.settle();
    assert.deepStrictEqual(at.all(ROWS).map((one) => one.getAttribute('data-key')), ['b2']);
    assert.ok(!at.one('[data-zone="rows"]').classList.contains('is-old'));
    assert.deepStrictEqual(at.all(HITS).map((one) => one.getAttribute('data-key')), ['b2 2']);
  });

  await test('what was found stays, dimmed, until the next answer is here', async () => {
    const next = later();
    const names = later();
    const at = await list(many(3), { search: ({ q }) => (q === 'beach' ? answer([HIT(1)]) : next.promise), bundles: (given) => (given.q === '1' ? names.promise : listed(() => many(3))(given)) }, '?q=beach');
    at.type('1');
    await at.enter();
    assert.strictEqual(at.text(`${HITS} mark`), 'beach', 'marked with the words it was found by');
    assert.ok(at.all(HITS).length === 1 && at.one('[data-zone="hits"]').classList.contains('is-old'));
    assert.ok(!/\d/.test(at.text('[data-zone="hits-top"]') + at.text('[data-zone="top"]')), 'the old number isn\'t the new one');
    names.done(listed(() => many(3))({ limit: 50 }));
    next.done(answer([HIT(2), HIT(5)]));
    await at.settle();
    assert.ok(at.all(HITS).length === 2 && !at.one('[data-zone="hits"]').classList.contains('is-old'));
  });

  await test('a hit leads to its file, or into a folder or a zip, and back', async () => {
    const hits = [HIT(1), HIT(2, { what: 'folder', kind: undefined, open: '1-7', path: ['old/papers'], preview: false, by: 'folder' }), HIT(3, { kind: 'bundle', open: '1-9', path: ['old/more.zip'], preview: false }), HIT(4, { not_saved: true, preview: false }), HIT(5, { by: 'text', line: 'signed the lease <b> on', preview: false })];
    const at = await list(many(3), { search: answer(hits), 'bundles/b2/files/1': { bundle: 'b2', ...HIT(1), name: 'beach 1.jpg', in: [] }, 'bundles/b2/files': { in: [{ what: 'folder', open: '1-7', name: 'papers' }], entries: [] } }, '?q=lease');
    const links = at.all(`${HITS} a`).map((one) => one.getAttribute('href'));
    assert.deepStrictEqual(links, ['/app/archive/?bundle=b2&file=1', '/app/archive/?bundle=b2&in=1-7', '/app/archive/?bundle=b2&in=1-9', '/app/archive/?bundle=b2&file=4', '/app/archive/?bundle=b2&file=5']);
    assert.deepStrictEqual(at.all(`${HITS} img`).map((one) => one.getAttribute('src')), ['/app/archive/api/bundles/b2/files/1/preview']);
    assert.ok(at.all(HITS)[3].querySelector('.archive-chip') && at.text(HITS).includes('signed the lease <b> on'));
    assert.strictEqual(at.text(`${HITS} mark`), 'lease');
    assert.ok(at.text('.archive-row-where').startsWith('old drive 2 › photos'));
    at.view.scrollY = 200;
    await at.press(at.all(`${HITS} a`)[1]);
    assert.strictEqual(at.text('.page-title'), 'papers');
    await at.back();
    assert.deepStrictEqual([at.all(HITS).length, at.one('#archive-q').value, at.view.scrollY, at.doc.activeElement.getAttribute('href')], [5, 'lease', 200, links[1]]);
    assert.strictEqual(at.reads('search').length, 1, 'what was found is still there');
  });

  await test('words are marked the way the journal finds them', () => {
    const { mark } = open('', {}).window.SolArchiveLook;
    const marked = (line, typed) => [...mark(line, typed).matchAll(/<mark>(.*?)<\/mark>/g)].map(([, one]) => one);
    for (const [line, typed, found] of [
      ['a Café by the sea', 'cafe', ['Café']],
      ['a Cafe\u0301 by the sea', 'café', ['Cafe\u0301']],
      ['the other one went to them', 'to the', ['the', 'to', 'the']],
      ['leasehold', 'le', []],
      ['leasehold lea', 'lea', ['lea', 'lea']],
      ['leasehold lease', 'lease ', ['lease']],
      ['lease 2019', 'lease 201', ['lease', '201']],
      ['IMG_1234.jpg', 'IMG_123', ['IMG_123']],
      ['lease2019', 'lease20', ['lease20']],
      ['the lea\u00adse', 'lease', ['lea\u00adse']],
      ['ガス代', 'ガス', ['ガス']],
      ['ｶﾞｽ代', 'ガス', ['ｶﾞｽ']],
      ['サーバー', 'バー', ['バー']],
      ['ーabc', 'abc', ['abc']],
      ['昨日は東京に行った', '東京', ['東京']],
      ['東京abc', 'abc', ['abc']],
      ['a lease', 'lease lease', ['lease']],
      ['Straße und STRASSE', 'strasse', ['Straße', 'STRASSE']],
      ['İstanbul', 'istanbul', ['İstanbul']],
      ['e-mail and mail', 'e-mail', ['e-mail']],
      ['서울에서', '서', ['서']],
      ['서울에서'.normalize('NFD'), '서울', ['서울'.normalize('NFD')]],
      ['a.*b (c', '.* (c', ['c']],
      ['ёлка и елка', 'елка', ['ёлка', 'елка']],
      ['שָׁלוֹם', 'שלום', ['שָׁלוֹם']],
      ['nothing here', '***', []],
    ]) assert.deepStrictEqual(marked(line, typed), found, `${typed} in ${line}`);
    assert.strictEqual(mark('<b>lease</b> & "x"', 'b'), '&lt;b&gt;lease&lt;/b&gt; &amp; &quot;x&quot;'.replace(/&lt;b/, '&lt;<mark>b</mark>').replace(/\/b/, '/<mark>b</mark>'));
    assert.strictEqual(mark('<img src=x>', 'img src'), '&lt;<mark>img</mark> <mark>src</mark>=x&gt;');
  });

  await test('what wasn\'t searched is said beside hits and beside none, and asked again until it was', async () => {
    const journal = { search: answer([HIT(1)], { waiting: 2, not_searched: [{ bundle: 'b1', why: 'getting_ready' }, { bundle: 'b2', why: 'no_room', free_up: 900e6 }, { bundle: 'b3', why: 'zzz' }, { bundle: 'b4', why: 'damaged' }] }) };
    const at = await list(many(3), journal, '?q=beach');
    const told = at.text('.archive-note--told');
    assert.strictEqual(told.split(' | ').length, 5);
    assert.ok(/old drive 1/.test(told) && /old drive 2.*900 MB/.test(told) && !/zzz|undefined/.test(told), told);
    at.one(`${HITS} a`).focus();
    at.view.scrollY = 60;
    at.journal.search = answer([HIT(9), HIT(1)]);
    await at.pass(4400);
    assert.deepStrictEqual(at.all(HITS).map((one) => one.getAttribute('data-key')), ['b2 1', 'b2 9'], 'what came later is below');
    assert.ok(at.doc.activeElement.getAttribute('href').endsWith('file=1') && at.view.scrollY === 60 && !at.all('.archive-note--told').length);
    const asks = at.reads('search').length;
    await at.pass(40_000);
    assert.strictEqual(at.reads('search').length, asks);
    // Nothing found isn't said while it may still come.
    const empty = await list(many(3), { search: answer([], { not_searched: [{ bundle: 'b1', why: 'getting_ready' }] }) }, '?q=beach');
    const full = await list(many(3), { search: answer([]) }, '?q=beach');
    assert.notStrictEqual(empty.text('[data-zone="hits-end"] .archive-note').split(' | ')[0], full.text('[data-zone="hits-end"] .archive-note').split(' | ')[0]);
    await empty.pass(60_000);
    const times = empty.reads('search').length;
    assert.ok(times > 3 && times < 8, `${times} times in a minute`);
    empty.type('other');
    await empty.enter();
    assert.strictEqual(empty.reads('search').filter((one) => one.q === 'beach').length, times);
  });

  await test('a long list of names ends with how many more there are', async () => {
    const names = Object.fromEntries(many(9).map((one) => [one.id, one.name]));
    const at = await list(many(3), { search: answer([], { names, not_searched: many(9).map(({ id }) => ({ bundle: id, why: 'not_now' })) }) }, '?q=beach');
    const told = at.text('.archive-note--told');
    assert.ok(/old drive 5/.test(told) && !/old drive 6/.test(told) && /4/.test(told), told);
  });

  await test('more hits come below, and a failed step keeps what is there', async () => {
    const all = Array.from({ length: 120 }, (_, n) => HIT(n + 1));
    const at = await list(many(3), { search: ({ after = 0, limit }) => answer(all.slice(Number(after), Number(after) + Number(limit)), { next: Number(after) + 50 < 120 ? Number(after) + 48 : undefined }) }, '?q=beach');
    at.fire('click', at.one('[data-archive-more="hits"]'));
    at.fire('click', at.one('[data-archive-more="hits"]'));
    await at.settle();
    assert.strictEqual(at.reads('search').length, 2);
    assert.deepStrictEqual([at.all(HITS).length, at.doc.activeElement.getAttribute('href')], [98, '/app/archive/?bundle=b2&file=51'], 'one that is there isn\'t there twice');
    const search = at.journal.search;
    at.journal.search = new Error('no');
    await at.press('[data-archive-more="hits"]');
    assert.ok(at.all(HITS).length === 98 && at.all('[role="alert"]').length === 1);
    at.journal.search = search;
    await at.press('[data-archive-more="hits"]');
    assert.ok(at.all(HITS).length === 120 && !at.all('[data-archive-more]').length && !at.all('[role="alert"]').length);
  });

  await test('a bundle whose record is damaged is found by its name', async () => {
    const bundles = listed(() => many(2), { no_record: [{ id: 'b7', name: 'Überbau', state: 'damaged' }, { id: 'b8', name: 'attic', state: 'damaged' }] });
    const at = await list([], { bundles, search: answer([]) });
    assert.strictEqual(at.all(ROWS).length, 4);
    at.type('UBER');
    await at.enter();
    assert.deepStrictEqual(at.all(ROWS).map((one) => one.getAttribute('data-key')), ['b7']);
    const long = await list([], { bundles: listed(() => many(60), { no_record: [{ id: 'b77', name: 'x', state: 'damaged' }] }) });
    assert.ok(!long.all('[data-key="b77"]').length);
    await long.press('[data-archive-more="list"]');
    assert.strictEqual(long.all(ROWS).at(-1).getAttribute('data-key'), 'b77', 'it comes last');
    const filtered = await list([], { bundles }, '?show=drive');
    assert.ok(!filtered.text(ROWS).includes('Überbau'));
  });

  // ── inside ──
  const entry = (n, over = {}) => ({ id: n, name: `beach ${n}.jpg`, what: 'file', kind: 'photo', size: 4210331, modified: '2019-07-04T14:02:11', preview: true, ...over });
  const folder = (name, number, over = {}) => ({ open: `1-${number}`, name, what: 'folder', files: 1204, ...over });
  const inside = (search, journal = {}) => open(search, { bundles: listed(() => [row(3, B3), row(4)]), 'bundles/b3': B3, shared: { bundles: [], pairs: [] }, ...journal }).mount();
  const TOP = { in: [], entries: [folder('2019', 32), folder('shut', 33, { problem: 'could_not_read', files: 0 }), folder('System Volume Information', 34, { problem: 'systems_own', files: 0 }), folder('lost', 35, { not_saved: true, files: 0 }), entry(412), entry(413, { name: 'backup.zip', kind: 'bundle', problem: 'locked', preview: false }), entry(420, { name: 'old.zip', kind: 'bundle', open: '1-40', preview: false }), entry(414, { name: 'gone.mov', kind: 'video', not_saved: true }), { id: 415, name: 'pipe', what: 'special', kind: 'other' }, folder('uncounted', 36, { files: undefined })] };

  await test('a bundle that is in leads into each group and its folders, and one on its way does not', async () => {
    const at = await inside('?bundle=b3');
    assert.deepStrictEqual(at.all('.archive-groups a').map((one) => one.getAttribute('href')), ['/app/archive/?bundle=b3&kind=photo', '/app/archive/?bundle=b3&kind=mail']);
    assert.strictEqual(at.all('a[href="/app/archive/?bundle=b3&in="]').length, 1);
    const saving = await inside('?bundle=b3', { 'bundles/b3': { ...B3, state: 'saving', saving: {} } });
    assert.ok(saving.all('.archive-groups li').length === 2 && !saving.all('[data-archive-panel] [data-archive-look]').length && !saving.reads('shared').length);
  });

  await test('a folder: what opens, what doesn\'t, and what never came in', async () => {
    const at = await inside('?bundle=b3&in=', { 'bundles/b3/files': TOP });
    const rows = at.all(ROWS);
    assert.deepStrictEqual(rows.map((one) => one.querySelector('a')?.getAttribute('href').split('?')[1]), ['bundle=b3&in=1-32', undefined, undefined, undefined, 'bundle=b3&file=412', 'bundle=b3&file=413', 'bundle=b3&in=1-40', 'bundle=b3&file=414', 'bundle=b3&file=415', 'bundle=b3&in=1-36']);
    const said = rows.map((one) => one.textContent);
    assert.ok(/1,204/.test(said[0]) && said.slice(1, 4).every((one) => !/\d/.test(one) && one.replace(/\s/g, '').length > 12), said.slice(0, 4).join('|'));
    assert.notStrictEqual(rows[1].querySelector('.archive-row-facts').textContent, rows[2].querySelector('.archive-row-facts').textContent);
    assert.ok([5, 7].every((n) => rows[n].querySelector('.archive-chip')) && !rows[4].querySelector('.archive-chip'));
    assert.deepStrictEqual(at.all('img').map((one) => one.getAttribute('src')), ['/app/archive/api/bundles/b3/files/412/preview']);
    assert.ok(!/\d/.test(said[9]));
    assert.ok(/4\.2 MB/.test(said[4]) && !/2019-07/.test(said[4]));
    at.fire('error', at.one('img'));
    assert.ok(!at.all('img').length && at.text(ROWS).includes('beach 412.jpg'), 'the name stays');
  });

  await test('the way up goes through every folder and zip, also after a reload', async () => {
    const steps = [{ what: 'folder', open: '1-2', name: 'exports' }, { what: 'file', open: '1-4', name: 'takeout-001.zip' }, { what: 'folder', open: '1-31', name: 'Photos' }];
    const files = (given) => ({ in: steps.slice(0, { undefined: 0, '1-2': 1, '1-4': 2, '1-31': 3 }[given.in]), entries: [] });
    const at = await inside('?bundle=b3&in=1-31', { 'bundles/b3/files': files });
    assert.strictEqual(at.text('.page-title'), 'Photos');
    assert.deepStrictEqual(at.all('.archive-crumbs a').map((one) => [one.textContent, one.getAttribute('href').split('in=')[1]]), [['google, march 2024', ''], ['exports', '1-2'], ['takeout-001.zip', '1-4']]);
    assert.ok(/takeout-001\.zip.*google, march 2024/.test(at.text('[data-zone="top"] .archive-note')));
    const ups = [];
    for (let n = 0; n < 5; n += 1) { ups.push(at.one('a.sol-parent').getAttribute('href').split('?')[1] ?? ''); await at.press('a.sol-parent'); }
    assert.deepStrictEqual(ups, ['bundle=b3&in=1-4', 'bundle=b3&in=1-2', 'bundle=b3&in=', 'bundle=b3', '']);
    assert.strictEqual(at.all(ROWS).length, 2);
    const deep = await inside('?bundle=b3&in=1-50', { 'bundles/b3/files': { in: [...steps, { what: 'file', open: '1-50', name: 'inner.zip' }], entries: [] } });
    assert.ok(/inner\.zip.*google, march 2024/.test(deep.text('[data-zone="top"] .archive-note')), 'the nearest zip');
    for (const wrong of ['zzz', '1-2-3', '../x', '1']) assert.deepStrictEqual((await inside(`?bundle=b3&in=${wrong}`, { 'bundles/b3/files': files })).reads('bundles/b3/files'), [{ limit: '200' }]);
  });

  await test('an empty folder, one that is gone and one that can\'t be read are three things', async () => {
    const empty = await inside('?bundle=b3&in=1-2', { 'bundles/b3/files': { in: [{ what: 'folder', open: '1-2', name: 'x' }], entries: [] } });
    const gone = await inside('?bundle=b3&in=1-2', { 'bundles/b3/files': refuse('zzz', 404) });
    const failed = await inside('?bundle=b3&in=1-2', { 'bundles/b3/files': new Error('no') });
    const said = [empty, gone, failed].map((at) => at.text('.page-title') + at.text('[data-zone="top"]') + at.text('[data-zone="end"]') + at.text('.archive-lede'));
    assert.strictEqual(new Set(said).size, 3);
    assert.ok(!gone.all('[data-inside="again"]').length && !gone.all('.loading').length);
    failed.journal['bundles/b3/files'] = TOP;
    await failed.press('[data-inside="again"]');
    assert.strictEqual(failed.all(ROWS).length, TOP.entries.length);
  });

  const PAGES = { '?bundle=b3&in=': 'bundles/b3/files', '?bundle=b3&file=412': 'bundles/b3/files/412', '?bundle=b3&twice=1': 'bundles/b3/copies' };
  const FULL = { 'bundles/b3/files': TOP, 'bundles/b3/files/412': { bundle: 'b3', ...entry(412), path: ['2019/beach 412.jpg'], in: [folder('2019', 32)] }, 'bundles/b3/copies': { files: 1, bytes: 5, copies: [{ id: 77, path: ['p/b.jpg'], bytes: 5, first: { bundle: 'b4', id: 1, path: ['q/b.jpg'] } }], names: { b4: 'stick' } } };

  await test('not ready is never told as empty, and is asked again until it is', async () => {
    for (const [search, name] of Object.entries(PAGES)) {
      const said = [];
      for (const code of ['getting_ready', 'no_room', 'not_now', 'damaged', 'not_saved_yet']) {
        const at = await inside(search, { [name]: refuse(code, 409, { free_up: 900e6 }) });
        said.push(at.text('[data-zone="top"]'));
        assert.ok(!at.text('[data-zone="end"]') && at.all(ROWS).length === 0, `${search} ${code}`);
        assert.strictEqual(at.all('[data-inside="again"]').length, code === 'getting_ready' ? 0 : 1);
        if (code === 'no_room') assert.ok(at.text().includes('900 MB'));
        if (code !== 'getting_ready') continue;
        at.journal[name] = FULL[name];
        await at.pass(4400);
        assert.ok(at.all('.archive-thumb, [data-zone="rows"] li, .archive-shot').length > 0, search);
      }
      assert.strictEqual(new Set(said).size, 5, said.join(' / '));
    }
    for (const search of ['?bundle=b3&kind=photo', '?page=twice']) {
      const not = { bundle: 'b3', why: 'getting_ready' };
      const at = await inside(search, { search: { hits: [], bundles: [], names: { b3: 'google' }, not_searched: [not] }, shared: { pairs: [], bundles: [], names: { b3: 'google' }, not_searched: [not] } });
      assert.ok(at.text('[data-zone="end"]').includes('google') && at.all('[data-zone="end"] .archive-note').length === 1, at.text('[data-zone="end"]'));
      Object.assign(at.journal, { search: { hits: [], bundles: [] }, shared: { pairs: [], bundles: [] } });
      await at.pass(4400);
      assert.ok(!at.text('[data-zone="end"]').includes('google') && at.text('[data-zone="end"]').length > 5);
    }
  });

  await test('two hundred at a time, in order, and the way back to the last of them', async () => {
    const all = Array.from({ length: 450 }, (_, n) => entry(n + 1));
    const at = await inside('?bundle=b3&in=', { 'bundles/b3/files': ({ after = 0, limit }) => ({ in: [], entries: all.slice(Number(after), Number(after) + Number(limit)), ...(Number(after) + 200 < 450 ? { next: Number(after) + 200 } : {}) }), 'bundles/b3/files/301': { bundle: 'b3', ...entry(301), path: ['beach 301.jpg'], in: [] } });
    await at.press('[data-archive-more]');
    assert.ok(at.all(ROWS).length === 400 && at.doc.activeElement.getAttribute('href').endsWith('file=201'));
    at.view.scrollY = 17000;
    await at.press('a[href="/app/archive/?bundle=b3&file=301"]');
    assert.strictEqual(at.view.scrollY, 0);
    await at.press('a.sol-parent');
    assert.deepStrictEqual([at.all(ROWS).length, at.view.scrollY], [400, 17000]);
    await at.back();
    await at.back();
    assert.deepStrictEqual([at.all(ROWS).length, at.view.scrollY, at.reads('bundles/b3/files').length], [400, 17000, 2]);
  });

  await test('photos are a wall with names for who can\'t see it, the rest are rows', async () => {
    const hits = [HIT(1), HIT(2, { preview: false }), HIT(3, { path: ['a.zip', 'DCIM/img.jpg'] })];
    const at = await inside('?bundle=b3&kind=photo', { search: { hits, bundles: [{ bundle: 'b3', files: 21050 }] } });
    assert.deepStrictEqual(at.reads('search'), [{ bundle: 'b3', kind: 'photo', limit: '200' }]);
    assert.deepStrictEqual(at.all('.archive-wall a').map((one) => one.getAttribute('aria-label')), ['beach 1.jpg', 'beach 2.jpg', 'img.jpg']);
    assert.deepStrictEqual(at.all('.archive-wall img').map((one) => one.getAttribute('src')), ['/app/archive/api/bundles/b3/files/1/preview', '/app/archive/api/bundles/b3/files/3/preview']);
    assert.ok(at.text('[data-zone="top"]').includes('21,050'));
    const mail = await inside('?bundle=b3&kind=mail', { search: { hits: [HIT(4, { kind: 'mail', path: ['a.zip', 'Mail/All.mbox'], preview: false })], bundles: [{ bundle: 'b3', files: 1 }] } });
    assert.ok(mail.text(ROWS).includes('All.mbox') && mail.text('.archive-row-where') === 'a.zip › Mail' && !mail.all('.archive-wall').length);
    assert.ok((await inside('?bundle=b3&kind=zzz')).all('.archive-place').length, 'a made-up kind is the bundle');
  });

  const FILE = (over = {}) => ({ 'bundles/b3/files/412': { bundle: 'b3', ...entry(412), path: ['a.zip', '2019/beach 412.jpg'], in: [{ what: 'file', open: '1-4', name: 'a.zip' }, folder('2019', 32)], ...over } });
  const one = (over) => inside('?bundle=b3&file=412', FILE(over));

  await test('a file: what it looks like or says, its facts, and where it was', async () => {
    const at = await one({ taken: '2019-07-03T22:00:00', pixels: [4032, 3024], where: [52.5, -4.25], text: 'a <b>sign</b>', text_more: true });
    assert.strictEqual(at.text('.page-title'), 'beach 412.jpg');
    assert.ok(at.all('.archive-shot img').length && at.text('.archive-words').includes('a <b>sign</b>') && at.all('.archive-words p').length === 2);
    const facts = Object.fromEntries(at.all('dl div').map((each) => [each.children[0].textContent, each.children[1].textContent]));
    assert.ok(/4\.2 MB/.test(facts.size) && facts.pixels === '4,032 × 3,024' && facts['found in'] === 'google, march 2024 › a.zip › 2019' && !facts['last changed'] && /3/.test(facts['date taken']), JSON.stringify(facts));
    assert.ok(!/52\.5/.test(at.text()));
    assert.strictEqual(at.one('a.sol-parent').getAttribute('href'), '/app/archive/?bundle=b3&in=1-32');
    at.fire('error', at.one('.archive-shot img'));
    assert.ok(!at.all('.archive-shot').length);
    const top = await one({ in: [], path: ['beach 412.jpg'], modified: undefined, size: undefined, preview: false, kind: 'other' });
    assert.strictEqual(top.one('a.sol-parent').getAttribute('href'), '/app/archive/?bundle=b3&in=');
    assert.ok(!/undefined|NaN/.test(top.text()));
  });

  await test('each reason for no preview has a sentence, and a good file never sounds damaged', async () => {
    const codes = ['locked', 'damaged', 'unknown_format', 'too_deep', 'expands_too_far', 'already_opened', 'no_room', 'changed', 'could_not_read', 'held_back', 'empty', 'too_big'];
    const why = async (over) => (await one({ preview: false, ...over })).text('[data-zone="top"] .archive-card');
    const fine = await why({});
    const said = [];
    for (const code of codes) said.push(await why(['held_back', 'empty', 'too_big'].includes(code) ? { no_text: code } : { problem: code }));
    assert.strictEqual(new Set([...said, fine]).size, codes.length + 1, said.join(' / '));
    for (const over of [{ no_preview: 'no_reader' }, { no_text: 'not_text' }, { problem: 'zzz' }, { kind: 'video' }]) assert.strictEqual(await why(over), fine);
    assert.ok(!/damaged|couldn|wrong|fail/.test(fine), fine);
    // Words that were left alone are told beside a preview too.
    assert.ok(/passwords/.test((await one({ no_text: 'held_back' })).text('[data-zone="top"] .archive-card')));
    assert.ok((await why({ what: 'link' })) !== fine);
  });

  await test('a file that never came in is never called kept', async () => {
    const at = await one({ not_saved: true, preview: true, problem: 'could_not_read' });
    assert.ok(/not in the archive/.test(at.text()) && /keep the original/.test(at.text()));
    assert.ok(!/stays in the archive/.test(at.text()) && !at.all('img').length);
  });

  await test('a file that opens leads inside', async () => {
    const at = await one({ open: '1-40', preview: false, kind: 'bundle' });
    assert.ok(at.all('a[href="/app/archive/?bundle=b3&in=1-40"]').length === 1 && !at.all('[data-zone="top"] .archive-card').length);
  });

  await test('other places of a file: here, elsewhere, and a thousand', async () => {
    const other = (n, bundle = 'b4') => ({ bundle, id: n, path: [`x/copy ${n}.jpg`] });
    const at = await one({ also_in: [other(1, 'b3'), other(2)], names: { b3: 'google, march 2024', b4: 'stick' } });
    assert.deepStrictEqual(at.all('dd li').map((each) => each.textContent), ['x › copy 1.jpg', 'x › copy 2.jpgstick']);
    assert.ok(at.all('dd li a')[1].getAttribute('href').endsWith('bundle=b4&file=2'));
    const lots = await one({ also_in: Array.from({ length: 1000 }, (_, n) => other(n)), names: {} });
    assert.ok(lots.all('dd li').length === 20 && /980/.test(lots.text('dl')));
    const not = await one({ not_searched: [{ bundle: 'b4', why: 'not_now' }], names: { b4: 'stick' } });
    assert.ok(/stick/.test(not.text('.archive-note--told')));
  });

  // ── what's there twice ──
  await test('shared files are told from both sides, and only when there are any', async () => {
    const pair = { first: 'b3', later: 'b7', files: 4100, bytes: 9.1e9, at_most: true };
    const names = { b3: 'google, march 2024', b7: 'old <drive>' };
    const at = await inside('?bundle=b3', { shared: { pairs: [pair], names } });
    assert.deepStrictEqual(at.reads('shared'), [{ bundle: 'b3', limit: '3' }]);
    assert.ok(/old <drive>.*4,100 files, up to 9\.1 GB/.test(at.text('.archive-shared')), at.text('.archive-shared'));
    assert.strictEqual(at.one('.archive-shared a').getAttribute('href'), '/app/archive/?bundle=b7&twice=1');
    assert.ok(/^see which files.*old <drive>/.test(at.one('.archive-shared a').getAttribute('aria-label')), 'the page it opens is the later one\'s');
    await at.pass(65_000);
    assert.strictEqual(at.reads('shared').length, 1, 'the journal goes through every file for it');
    const other = await open('?bundle=b7', { 'bundles/b7': { ...B3, id: 'b7' }, shared: { pairs: [{ ...pair, at_most: undefined }], names } }).mount();
    assert.ok(/google, march 2024.*4,100 files, 9\.1 GB/.test(other.text('.archive-shared')));
    for (const shared of [{ pairs: [] }, new Error('no'), refuse('getting_ready')]) assert.ok(!(await inside('?bundle=b3', { shared })).all('.archive-shared').length);
  });

  await test('the pages about repeats name both bundles and lead to the files', async () => {
    const at = await inside('?page=twice', { shared: { pairs: [{ first: 'b3', later: 'b7', files: 1, bytes: 5 }, { first: 'b4', later: 'b7', files: 2, bytes: 5 }], bundles: [], names: { b3: 'google' } } });
    assert.ok(at.all(ROWS).length === 2 && at.text(ROWS).includes('google') && !/undefined|""/.test(at.text(ROWS)));
    assert.ok(at.all(`${ROWS} a`).map((each) => each.getAttribute('href')).includes('/app/archive/?bundle=b7&twice=1'));
    const copies = await inside('?bundle=b3&twice=1', FULL);
    assert.ok(/b\.jpg.*stick › q/.test(copies.text(ROWS)), copies.text(ROWS));
    const nothing = await inside('?bundle=b3&twice=1', { 'bundles/b3/copies': { files: 0, bytes: 0, copies: [] } });
    assert.ok(!nothing.text('[data-zone="top"]') && nothing.text('[data-zone="end"]').length > 5);
    const two = await list(many(2));
    const single = await list([row(1), row(2, { state: 'saving' })]);
    assert.deepStrictEqual([two, single].map((each) => each.all('.archive-side a[href="/app/archive/?page=twice"]').length), [1, 0]);
  });

  await test('the first minute: in, a folder, a photo, and back to the list both ways', async () => {
    const at = await inside('', { 'bundles/b3/files': ({ in: open_ }) => (open_ ? { in: [folder('2019', 32)], entries: [entry(412)] } : TOP), ...FILE({ in: [folder('2019', 32)] }) });
    await at.press('a[data-archive-bundle="b3"]');
    await at.press('a[href="/app/archive/?bundle=b3&in="]');
    await at.link('2019');
    await at.link('beach 412.jpg');
    const deep = at.entries.length;
    for (let n = 0; n < 4; n += 1) await at.press('a.sol-parent');
    assert.deepStrictEqual([at.url, at.all(ROWS).length, at.left], ['/app/archive/', 2, []]);
    for (let n = at.entries.length; n > deep; n -= 1) await at.back();
    assert.strictEqual(at.text('.page-title'), 'beach 412.jpg');
    for (let n = 0; n < 4; n += 1) await at.back();
    assert.deepStrictEqual([at.url, at.all(ROWS).length, at.doc.activeElement.getAttribute('data-archive-bundle')], ['/app/archive/', 2, 'b3']);
  });

  await test('each page comes back at the height it was left at, forward too', async () => {
    const rows = Array.from({ length: 30 }, (_, n) => entry(n + 1));
    const at = await inside('', { bundles: listed(() => many(40)), 'bundles/b3': { ...B3, groups: many(9).map((one, n) => ({ kind: ['photo', 'video', 'mail'][n % 3], files: n + 1 })) }, 'bundles/b3/files': { in: [], entries: rows }, 'bundles/b3/files/9': { bundle: 'b3', ...entry(9), path: ['beach 9.jpg'], in: [] } });
    at.view.scrollY = 900;
    await at.press('a[data-archive-bundle="b3"]');
    at.view.scrollY = 200;
    await at.press('a[href="/app/archive/?bundle=b3&in="]');
    at.view.scrollY = 700;
    await at.press('a[href="/app/archive/?bundle=b3&file=9"]');
    await at.back();
    assert.deepStrictEqual([at.view.scrollY, at.doc.activeElement.getAttribute('href')], [700, '/app/archive/?bundle=b3&file=9']);
    // This one is read again first, and only then is there anywhere to go back to.
    await at.back();
    assert.deepStrictEqual([at.view.scrollY, at.doc.activeElement.getAttribute('href')], [200, '/app/archive/?bundle=b3&in=']);
    at.view.scrollY = 150;
    await at.back();
    assert.strictEqual(at.view.scrollY, 900);
    at.view.scrollY = 800;
    await at.forward();
    assert.strictEqual(at.view.scrollY, 150);
    await at.back();
    assert.strictEqual(at.view.scrollY, 800);
    // Two orders of one list are two places as well.
    await at.pick('[data-list-pick="sort"]', 'name');
    at.view.scrollY = 300;
    await at.back();
    assert.strictEqual(at.view.scrollY, 800);
    await at.forward();
    assert.strictEqual(at.view.scrollY, 300);
    // And what was typed in one isn't in the other.
    at.type('drive 4');
    await at.enter();
    await at.back();
    assert.deepStrictEqual([at.one('#archive-q').value, at.all(ROWS).length], ['', 40]);
  });

  await test('back after the way up is on the way up', async () => {
    const at = await inside('?bundle=b3&in=1-32', { 'bundles/b3/files': ({ in: open_ }) => (open_ ? { in: [folder('2019', 32)], entries: [] } : TOP) });
    await at.press('a.sol-parent');
    await at.back();
    assert.ok(at.doc.activeElement.classList.contains('sol-parent'));
  });

  await test('only the page that is open answers a press', async () => {
    const files = ({ in: open_ = 'top', after }) => ({ in: open_ === 'top' ? [] : [folder('2019', 32)], entries: after ? [entry(99)] : [folder('2019', 32), entry(1)], next: after ? undefined : 2 });
    const at = await inside('?bundle=b3&in=', { 'bundles/b3/files': files });
    await at.press('a[href="/app/archive/?bundle=b3&in=1-32"]');
    await at.press('[data-archive-more="rows"]');
    assert.deepStrictEqual(at.reads('bundles/b3/files').filter((one) => one.after), [{ in: '1-32', after: '2', limit: '200' }]);
  });

  await test('the page is named after what is on it', async () => {
    const at = await inside('?bundle=b3&in=', { 'bundles/b3/files': TOP, ...FILE() });
    await at.press('a[href="/app/archive/?bundle=b3&file=412"]');
    assert.strictEqual(at.ctx.titled, 'beach 412.jpg');
    assert.strictEqual(at.doc.activeElement.textContent, 'beach 412.jpg');
  });

  await test('after the page is left nothing is drawn or asked', async () => {
    const [slow, name] = [later(), later()];
    const at = await inside('?bundle=b3&in=', { 'bundles/b3/files': () => slow.promise, 'bundles/b3': () => name.promise });
    at.leave();
    const draws = at.doc.draws;
    slow.done(TOP);
    name.done(B3);
    await at.settle();
    assert.strictEqual(at.doc.draws, draws);
  });

  // ── what's easy to get wrong ──
  await test('a folder that couldn\'t be opened has no way in, and is never called empty', async () => {
    const shut = { bundle: 'b2', id: 5, path: ['old/beach'], what: 'folder', open: '1-9', by: 'name' };
    const at = await list(many(3), { search: answer([{ ...shut, problem: 'could_not_read' }, { ...shut, id: 6, not_saved: true }, { ...shut, id: 7 }]) }, '?q=beach');
    const rows = at.all(HITS);
    assert.deepStrictEqual(rows.map((one) => Boolean(one.querySelector('a'))), [false, false, true]);
    assert.ok(rows[0].querySelector('.archive-row-facts') && rows[1].querySelector('.archive-chip'));
    const says = async (problem) => (await inside('?bundle=b3&in=1-33', { 'bundles/b3/files': { in: [{ what: 'folder', open: '1-33', name: 'shut', problem }], entries: [] } })).text('[data-zone="end"]');
    assert.strictEqual(new Set([await says('could_not_read'), await says('systems_own'), await says(undefined)]).size, 3);
  });

  await test('the way up goes to the list the owner was on last', async () => {
    const at = await list([row(1), row(2), row(3, { from: 'folder' })], { 'bundles/b3': { ...row(3), places: [] }, shared: { pairs: [] } });
    await at.press('[data-list-show="drive"]');
    await at.back();
    await at.press('a[data-archive-bundle="b3"]');
    await at.press('a.sol-parent');
    assert.deepStrictEqual([at.url, at.doc.activeElement.getAttribute('data-archive-bundle')], ['/app/archive/', 'b3']);
  });

  await test('words in the address are searched once the list could be read', async () => {
    const at = await list([], { bundles: new Error('no'), search: answer([HIT(1)]) }, '?q=beach');
    at.journal.bundles = listed(() => many(3));
    await at.press('[data-list-again="list"]');
    assert.deepStrictEqual([at.reads('search').length, at.all(HITS).length], [1, 1]);
    assert.ok(at.doc.activeElement.classList.contains('page-title'), 'the button is gone, and the focus is not');
  });

  await test('later rows bring the names of their own bundles', async () => {
    const copies = (given) => ({ files: 2, bytes: 5, copies: [{ id: given.after ? 78 : 77, path: ['p/b.jpg'], bytes: 5, first: { bundle: given.after ? 'b5' : 'b4', id: 1, path: ['q/b.jpg'] } }], names: given.after ? { b5: 'tin box' } : { b4: 'stick' }, next: given.after ? undefined : 1 });
    const at = await inside('?bundle=b3&twice=1', { 'bundles/b3/copies': copies });
    await at.press('[data-archive-more="rows"]');
    assert.ok(at.text(ROWS).includes('stick') && at.text(ROWS).includes('tin box'), at.text(ROWS));
  });

  await test('a repeat that was asked before more rows came doesn\'t take the next ones away', async () => {
    const slow = later();
    let asks = 0;
    const hits = Array.from({ length: 150 }, (_, n) => HIT(n + 1));
    const part = (given) => answer(hits.slice(Number(given.after || 0), Number(given.after || 0) + 50), { next: Number(given.after || 0) + 50 < 150 ? Number(given.after || 0) + 50 : undefined, not_searched: [{ bundle: 'b1', why: 'getting_ready' }] });
    const at = await list(many(3), { search: (given) => { asks += 1; return !given.after && asks === 2 ? slow.promise : part(given); } }, '?q=beach');
    await at.pass(4400);
    assert.strictEqual(asks, 2, 'asked again, and no answer yet');
    await at.press('[data-archive-more="hits"]');
    slow.done(part({}));
    await at.settle();
    await at.press('[data-archive-more="hits"]');
    assert.strictEqual(at.all(HITS).length, 150);
  });

  await test('a service nobody knows is no filter', async () => {
    let rows = [row(1), row(2, { service: 'chatgpt' }), row(3, { state: 'saving', percent: 1 })];
    const at = await list([], { bundles: (given) => listed(() => rows)(given) }, '?show=s:zzz&sort=size');
    assert.deepStrictEqual([at.url, at.all(ROWS).length, at.one('[aria-pressed="true"]').getAttribute('data-list-show')], ['/app/archive/?sort=size', 3, '']);
    await at.press('[data-list-show="s:chatgpt"]');
    rows = [row(1), row(3, { state: 'saving', percent: 1 })];
    await at.pass(31000);
    assert.deepStrictEqual([at.url, at.all(ROWS).length], ['/app/archive/?sort=size', 2]);
  });

  await test('a list that couldn\'t be read shows nothing of the one before it', async () => {
    const at = await list(many(3));
    at.entries.push({ id: 'e9', url: '/app/archive/?show=folder' });
    at.journal.bundles = new Error('no');
    await at.forward();
    assert.ok(!at.all(ROWS).length && !at.all('[data-list-show]').length && at.all('[data-list-again="list"]').length === 1);
  });

  await test('a name that couldn\'t be read isn\'t the same as none', async () => {
    const at = await inside('?bundle=b3&in=1-40', { 'bundles/b3': new Error('no'), 'bundles/b3/files': { in: [{ what: 'file', open: '1-40', name: 'a.zip' }], entries: [entry(1)] } });
    const nameless = at.window.SolArchiveLook.nameless();
    assert.ok(!at.text().includes(nameless) && !at.text('[data-zone="top"]').includes('"bundle"'), at.text());
    at.journal['bundles/b3'] = B3;
    await at.pass(31000);
    assert.ok(at.text('[data-zone="top"]').includes('google, march 2024'));
  });

  await test('a picture that doesn\'t come takes its words with it', async () => {
    const at = await inside('?bundle=b3&file=412', FULL);
    const before = at.text('[data-zone="top"] .archive-note');
    at.fire('error', at.one('[data-inside-shot]'));
    // It has one, so nothing is said about a kind that has none.
    assert.ok(before && !at.text().includes(before) && !at.all('.archive-shot').length && !at.all('p.archive-card').length);
    assert.ok(at.all('.archive-file-facts dd').length > 1);
  });

  await test('whoever is somewhere on the page already is left there', async () => {
    const slow = { first: later(), second: later() };
    let wait = null;
    const at = await inside('?bundle=b3', { 'bundles/b3': () => (wait ? wait.promise : B3), 'bundles/b3/files': TOP });
    const leave = async (next) => {
      wait = null;
      at.view.scrollY = 0;
      await at.press(at.all('a[href="/app/archive/?bundle=b3&in="]')[0]);
      wait = next;
      await at.back();
    };
    await leave(slow.first);
    at.one('[data-archive-info]').focus();
    await at.pass(12000);
    slow.first.done(B3);
    await at.settle();
    assert.ok(at.doc.activeElement.hasAttribute('data-archive-info'), 'too late');
    await leave(slow.second);
    at.one('[data-archive-info]').focus();
    at.fire('wheel', at.doc);
    slow.second.done(B3);
    await at.settle();
    assert.ok(at.doc.activeElement.hasAttribute('data-archive-info'), 'the owner moved');
  });

  await test('back to a bundle waits for what it shares, and lands on its row, not on the line above', async () => {
    const pairs = { bundles: [], pairs: [{ first: 'b3', later: 'b4', files: 2, bytes: 5 }], names: { b4: 'stick' } };
    let slow = null;
    const at = await inside('?bundle=b3', { shared: () => (slow ? slow.promise : pairs), 'bundles/b4/copies': { files: 0, copies: [] } });
    await at.press('.archive-shared a');
    slow = later();
    await at.back();
    slow.done(pairs);
    await at.settle();
    assert.strictEqual(at.doc.activeElement.getAttribute('href'), '/app/archive/?bundle=b4&twice=1');
    const rows = [row(1), row(2, { state: 'saving', needs_you: 'plug_in_place' })];
    const two = await list(rows, { now: { ...NOW, waiting: { count: 1, needs_you: 1, first: { id: 'b2', name: 'old drive 2', why: 'plug_in_place' } } }, 'bundles/b2': { ...rows[1], places: [] }, shared: { pairs: [] } });
    assert.ok(two.all('a[data-archive-bundle="b2"]').length === 2, 'the line and the row');
    await two.press(two.one(`${ROWS} a[data-archive-bundle="b2"]`));
    await two.back();
    assert.ok(two.one('[data-zone="rows"]').contains(two.doc.activeElement));
  });

  await test('back to a bundle is where it was before what it shares is there, and keeps its place meanwhile', async () => {
    const slow = later();
    let shares = { pairs: [], names: {} };
    const at = await inside('?bundle=b3', { 'bundles/b3': B3, shared: () => shares, search: answer([HIT(1)]) });
    const photos = at.all('.archive-groups a')[0].getAttribute('href');
    at.view.scrollY = 120;
    await at.press(at.all('.archive-groups a')[0]);
    shares = slow.promise;
    await at.back();
    assert.deepStrictEqual([at.view.scrollY, at.doc.activeElement.getAttribute('href')], [120, photos]);
    // One that is left again before it got there is still at its own place.
    const late = later();
    const two = await inside('', { 'bundles/b3': B3 });
    await two.press(two.all('a[data-archive-bundle="b3"]')[0]);
    two.view.scrollY = 90;
    await two.press(two.all('.archive-groups a')[0]);
    two.journal['bundles/b3'] = () => late.promise;
    await two.back();
    await two.back();
    late.done(B3);
    await two.forward();
    assert.deepStrictEqual([two.url, two.view.scrollY], ['/app/archive/?bundle=b3', 90]);
  });

  await test('a way back that is told late takes no other page\'s rows', async () => {
    const at = await inside('?bundle=b3&in=', { 'bundles/b3/files': (given) => (given.in ? FOLDER : TOP) });
    const top = at.all(ROWS).map((one) => one.textContent);
    await at.press(at.all(`${ROWS} a`).find((one) => one.getAttribute('href').includes('in=')));
    assert.notDeepStrictEqual(at.all(ROWS).map((one) => one.textContent), top);
    const told = at.held();
    await at.press('[data-archive-info]');
    await told();
    assert.deepStrictEqual(at.all(ROWS).map((one) => one.textContent), top);
    assert.strictEqual(at.url, '/app/archive/?bundle=b3&in=');
  });

  await test('a page that was loaded between two others is found again under the name it got afterwards', async () => {
    const at = await list(many(120));
    await at.press('[data-archive-more]');
    const open = at.all(ROWS).length;
    await at.pass(31_000);
    at.entries.push({ id: 'e9', url: '/app/archive/?page=kept' });
    await at.forward();
    await at.back();
    assert.ok(open === 100 && at.all(ROWS).length === open);
  });

  await test('a repeat that is overtaken by more rows is asked once more', async () => {
    const slow = later();
    let ready = false;
    let wait = null;
    const reply = (given) => {
      const all = Array.from({ length: ready ? 260 : 250 }, (_, n) => HIT(n + 1));
      const [from, limit] = [Number(given.after || 0), Number(given.limit)];
      return answer(all.slice(from, from + limit), { ...(from + limit < all.length ? { next: from + limit } : {}), not_searched: ready ? [] : [{ bundle: 'b9', why: 'getting_ready' }] });
    };
    const at = await inside('?bundle=b3&kind=document', { search: (given) => (wait && !given.after ? wait.promise.then(() => reply(given)) : reply(given)) });
    wait = slow;
    await at.pass(4000);
    await at.press('[data-archive-more]');
    assert.strictEqual(at.all(ROWS).length, 250);
    wait = null;
    ready = true;
    slow.done();
    await at.pass(5000);
    await at.press('[data-archive-more]');
    assert.strictEqual(at.all(ROWS).length, 260);
    const asks = at.reads('search').length;
    await at.pass(40_000);
    assert.strictEqual(at.reads('search').length, asks);
  });

  await test('what is read aloud has the number that shows, and what wasn\'t searched', async () => {
    const bundles = listed(() => many(2), { no_record: [{ id: 'b7', name: 'Überbau', state: 'damaged' }, { id: 'b8', name: 'attic', state: 'damaged' }] });
    const at = await list([], { bundles, search: answer([], { bundles: [], waiting: 2, not_searched: [{ bundle: 'b1', why: 'getting_ready' }] }) });
    assert.ok(/4/.test(at.text('[data-zone="said"]')) && /4/.test(at.text('.archive-rows-top')));
    at.type('uber');
    await at.enter();
    const said = at.text('[data-zone="said"]');
    assert.ok(/^\D*1\D/.test(said) && at.all('.archive-note--told').length === 2 && at.all('.archive-note--told').every((one) => said.includes(one.textContent.trim())), said);
  });

  passed();
})().catch((error) => { console.error(error); process.exit(1); });
