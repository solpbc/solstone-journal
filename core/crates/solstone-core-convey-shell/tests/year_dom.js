// SPDX-License-Identifier: AGPL-3.0-only
// Copyright (c) 2026 sol pbc

const assert = require('assert');
const path = require('path');
const { journalContext } = require('./journal_catalog_dom.js');
const context = journalContext({ document: { addEventListener() {} } });
const fs = require('fs');
const vm = require('vm');
for (const file of ['journal_clock.js', 'date-nav.js']) {
  vm.runInContext(fs.readFileSync(path.join(__dirname, '../assets/static', file), 'utf8'), context);
}
globalThis.JournalI18n = context.JournalI18n;
globalThis.DateNav = context.DateNav;
context.JournalClock.seed({ week_start: 0 });
const { addMoves } = require('./view_moves.js');
const { firstReads } = require('./view_needs.js');
const year = require(path.join(__dirname, '../assets/year/year.js'));

function matches(node, sel) {
  if (sel.startsWith('.')) return node.className.split(/\s+/).includes(sel.slice(1));
  if (sel.startsWith('[')) {
    const eq = sel.match(/^\[([^\]]+)="([^"]*)"\]$/);
    if (eq) return node.attrs[eq[1]] === eq[2];
    const has = sel.match(/^\[([^\]]+)\]$/);
    return Boolean(has && Object.prototype.hasOwnProperty.call(node.attrs, has[1]));
  }
  return node.tagName === sel.toUpperCase();
}

function walk(node, out) {
  node.children.forEach((child) => {
    out.push(child);
    walk(child, out);
  });
  return out;
}

let focused = null;

function make(tag) {
  const node = {
    tagName: String(tag).toUpperCase(),
    className: '',
    children: [],
    attrs: {},
    listeners: {},
    text: '',
    parent: null,
    value: '',
  };
  Object.defineProperty(node, 'textContent', {
    get() {
      return node.text + node.children.map((child) => child.textContent).join('');
    },
    set(value) {
      node.text = value == null ? '' : String(value);
      // As in a page, what is taken out of it loses the focus.
      if (focused && node.children.some((child) => child.contains(focused))) focused = null;
      node.children.forEach((child) => { child.parent = null; });
      node.children = [];
    },
  });
  node.contains = (other) => {
    for (let at = other; at; at = at.parent) if (at === node) return true;
    return false;
  };
  // Every row is 40 high, and the page is scrolled past what is above them.
  node.getBoundingClientRect = () => {
    let top = node;
    while (top.parent) top = top.parent;
    return { top: 40 * top.querySelectorAll('.year-th-row').indexOf(node) - 40 };
  };
  node.setAttribute = (key, value) => { node.attrs[key] = String(value); };
  node.removeAttribute = (key) => { delete node.attrs[key]; };
  node.getAttribute = (key) => (Object.prototype.hasOwnProperty.call(node.attrs, key) ? node.attrs[key] : null);
  node.hasAttribute = (key) => Object.prototype.hasOwnProperty.call(node.attrs, key);
  // As in a page, a node has one parent: appending it again moves it.
  node.appendChild = (child) => {
    if (child.tagName === '#FRAGMENT') {
      [...child.children].forEach(node.appendChild);
      return child;
    }
    if (child.parent) child.parent.children = child.parent.children.filter((item) => item !== child);
    child.parent = node;
    node.children.push(child);
    return child;
  };
  node.append = (...parts) => parts.forEach((part) => {
    if (typeof part === 'string') {
      node.text += part;
    } else {
      node.appendChild(part);
    }
  });
  node.addEventListener = (type, fn) => { (node.listeners[type] = node.listeners[type] || []).push(fn); };
  node.fire = (type, event) => (node.listeners[type] || []).forEach((fn) => fn(event || { preventDefault() {} }));
  node.click = () => node.fire('click');
  node.focus = () => { focused = node; };
  node.querySelectorAll = (sel) => walk(node, []).filter((item) => matches(item, sel));
  node.querySelector = (sel) => node.querySelectorAll(sel)[0] || null;
  return node;
}

function shown(node) {
  for (let at = node; at; at = at.parent) if (at.hasAttribute('hidden')) return false;
  return true;
}

const PAYLOAD = {
  year: '2025',
  years: ['2024', '2025'],
  today: '20261117',
  layers: {
    experiences: { 20250105: 2 },
    activities: { 20250105: 3, 20250106: 1 },
    location: { 20250105: 40 },
  },
  places: [
    { id: 'aa', label: 'the bakery', days: ['20250105', '20250106', '20250107', '20250301'] },
  ],
  names: [
    { type: 'Person', name: 'Ben Okri', days: ['20250105'] },
    { type: 'Company', name: 'Acme', days: ['20250210'] },
    { type: 'Person', name: 'Ada Wong', days: ['20250301', '20250302'] },
  ],
  places_unavailable: false,
  names_unavailable: false,
};

function draw(read, search, extra) {
  const root = make('main');
  const doc = { createElement: make, createDocumentFragment: () => make('#fragment') };
  const went = [];
  const grids = [];
  const opts = Object.assign({
    go: (href) => went.push(href),
    reload: () => { went.push('reload'); },
    dayGrid: {
      mount: (host, options) => grids.push(options),
      legend: () => {},
    },
  }, extra);
  const readiness = year.render(doc, root, read, year.stateFromSearch(search || ''), opts);
  return { root, went, grids, readiness };
}

const ok = (body) => ({ status: 200, body: Object.assign({}, PAYLOAD, body) });

let cases = 0;
// Cases run one after another: the mounted ones share the page's globals.
let chain = Promise.resolve();
function test(name, fn) {
  chain = chain.then(async () => {
    try {
      await fn();
      cases += 1;
    } catch (error) {
      console.error(`FAILED: ${name}`);
      throw error;
    }
  });
}

// A mounted view over a page that answers `answers` in order. `settle` lets
// the reads in flight answer.
function mounted(search, answers, place) {
  const root = make('main');
  const asked = [];
  const entries = [];
  const ready = [];
  const grids = [];
  const listeners = {};
  const disposers = [];
  const waits = [];
  focused = null;
  globalThis.document = {
    createElement: make,
    createDocumentFragment: () => make('#fragment'),
    getElementById: (id) => (id === 'year-root' ? root : null),
    get activeElement() { return focused; },
  };
  globalThis.location = { search };
  // As the grid does: it refuses a mount that would navigate with nowhere to go.
  globalThis.DayGrid = {
    mount: (host, options) => {
      if ((options.mode || 'navigate') === 'navigate' && !options.appPath) throw new Error('DayGrid.mount requires appPath');
      grids.push(options);
      return options.data ? host : null;
    },
    legend: () => {},
    viewed: () => '20250106',
  };
  let hooks = null;
  const ctx = {
    disposed: false,
    place: place || null,
    keep: (given) => { hooks = given; },
    read: (url) => {
      asked.push(url);
      const answer = answers.shift();
      const wait = answer.after || Promise.resolve();
      waits.push(wait);
      return wait.then(() => {
        if (answer.status !== 200) throw Object.assign(new Error('no'), { status: answer.status });
        return answer.body;
      });
    },
    ready: (state) => ready.push(state),
    on: (target, type, fn) => { listeners[type] = fn; },
    onDispose: (fn) => disposers.push(fn),
    history: {
      push: (url) => { entries.push(['push', url]); globalThis.location.search = url.includes('?') ? url.slice(url.indexOf('?')) : ''; },
      replace: (url) => { entries.push(['replace', url]); globalThis.location.search = url.includes('?') ? url.slice(url.indexOf('?')) : ''; },
    },
  };
  addMoves(ctx);
  year.mount(ctx);
  const settle = async () => {
    await Promise.all(waits.slice());
    for (let turn = 0; turn < 5; turn += 1) await new Promise((resolve) => setImmediate(resolve));
  };
  const answer = (next) => answers.push(next);
  // Through JSON, as the shell keeps it.
  const left = () => JSON.parse(JSON.stringify(hooks.save().state));
  return { root, asked, entries, ready, grids, listeners, disposers, ctx, settle, answer, left };
}

test('thread columns break on the journal weekday and clip at the year', () => {
  for (const [first, end, next] of [[1, '20270103', '20270104'], [6, '20270101', '20270102'], [5, '20270107', '20270108'], [0, '20270102', '20270103']]) {
    context.JournalClock.seed({ week_start: first });
    assert.deepStrictEqual(year.weekSpan('2027', 0), { from: '20270101', to: end });
    assert.strictEqual(year.weekIndex(end), 0);
    assert.strictEqual(year.weekIndex(next), 1);
    assert.strictEqual(year.weekSpan('2027', 1).from, next);
  }
});

test('February starts on Monday in the same column as its first day', () => {
  context.JournalClock.seed({ week_start: 1 });
  const { root } = draw(ok({
    year: '2027', years: ['2027'], today: '20270202', names: [],
    places: [{ id: 'aa', label: 'the bakery', days: ['20270131', '20270201'] }],
  }), '?year=2027&view=threads');
  const february = root.querySelector('.year-th-head').children[1];
  assert.strictEqual(february.getAttribute('style'), '--year-w:5');
  assert.deepStrictEqual(root.querySelectorAll('.year-th-cell').map(cell => cell.getAttribute('data-week')), ['4', '5']);
});

test('week columns start on sunday and january 1 is in the first', () => {
  context.JournalClock.seed({ week_start: 0 });
  // 2025 starts on a Wednesday.
  assert.strictEqual(year.weekIndex('20250101'), 0);
  assert.strictEqual(year.weekIndex('20250104'), 0);
  assert.strictEqual(year.weekIndex('20250105'), 1);
  assert.strictEqual(year.weekIndex('20251231'), 52);
  assert.strictEqual(year.weekCount('2025'), 53);
  // 2028 is a leap year that starts on a Saturday: 54 columns.
  assert.strictEqual(year.weekCount('2028'), 54);
  assert.deepStrictEqual(year.weekSpan('2025', 0), { from: '20250101', to: '20250104' });
  assert.deepStrictEqual(year.weekSpan('2025', 1), { from: '20250105', to: '20250111' });
  assert.deepStrictEqual(year.weekSpan('2025', 52), { from: '20251228', to: '20251231' });
});

test('what it needs to open is the read it then makes', async () => {
  for (const search of ['', '?year=2025', '?year=2025&view=threads', '?year=nope&layer=people']) {
    const { asked } = mounted(search, [{ status: 500 }]);
    assert.deepStrictEqual(await firstReads(year.needs, `/app/year/${search}`), asked);
  }
});

test('the address query is the state, and defaults stay out of it', () => {
  assert.deepStrictEqual(year.stateFromSearch(''), { year: null, view: 'days', layer: 'activities' });
  assert.deepStrictEqual(year.stateFromSearch('?year=2024&view=threads&layer=location'), { year: '2024', view: 'threads', layer: 'location' });
  assert.deepStrictEqual(year.stateFromSearch('?year=24&view=weeks&layer=steps'), { year: null, view: 'days', layer: 'activities' });
  assert.strictEqual(year.urlFor({ year: null, view: 'days', layer: 'activities' }), '/app/year/');
  assert.strictEqual(year.urlFor({ year: '2024', view: 'threads', layer: 'location' }), '/app/year/?year=2024&view=threads&layer=location');
  assert.strictEqual(year.readUrl(null), '/app/year/api/view?part=days');
  assert.strictEqual(year.readUrl('2024'), '/app/year/api/view?year=2024&part=days');
  assert.strictEqual(year.readUrl('2024', 'threads'), '/app/year/api/view?year=2024');
  assert.strictEqual(year.readUrl(null, 'threads'), '/app/year/api/view');
});

test('days mounts the grid for one year, on the chosen count and its app', () => {
  const first = draw(ok(), '');
  assert.strictEqual(first.readiness, 'content');
  assert.strictEqual(first.grids.length, 1);
  assert.deepStrictEqual(first.grids[0].data.coverage, { start: '20250101', end: '20251231' });
  assert.deepStrictEqual(first.grids[0].data.days, PAYLOAD.layers.activities);
  assert.strictEqual(first.grids[0].appPath, '/app/activities');
  assert.strictEqual(first.grids[0].mode, 'navigate');
  assert.strictEqual(first.root.querySelector('.year-threads'), null);

  const second = draw(ok(), '?layer=location');
  assert.deepStrictEqual(second.grids[0].data.days, PAYLOAD.layers.location);
  assert.strictEqual(second.grids[0].appPath, '/app/map');
  assert.notDeepStrictEqual(second.grids[0].unit, first.grids[0].unit);

  const third = draw(ok(), '?layer=experiences');
  assert.deepStrictEqual(third.grids[0].data.days, PAYLOAD.layers.experiences);
  assert.strictEqual(third.grids[0].appPath, '/app/experiences');
  assert.notDeepStrictEqual(third.grids[0].unit, first.grids[0].unit);

  // The current year's grid stops at today.
  const current = draw(ok({ year: '2026', years: ['2026'], layers: { activities: { 20260105: 1 }, location: {} } }), '');
  assert.deepStrictEqual(current.grids[0].data.coverage, { start: '20260101', end: '20261117' });
});

test('a count with nothing in the year mounts no grid', () => {
  const view = draw(ok({ layers: { activities: {}, location: {} } }), '');
  assert.strictEqual(view.grids.length, 0);
  assert.ok(view.root.querySelector('.year-none'));
});

test('the switch and the chips are links that move the address', () => {
  const view = draw(ok(), '');
  const tabs = view.root.querySelectorAll('.year-switch-item');
  assert.deepStrictEqual(tabs.map((tab) => tab.getAttribute('data-view')), ['days', 'threads']);
  assert.ok(tabs[0].hasAttribute('aria-current'));
  assert.ok(!tabs[1].hasAttribute('aria-current'));
  assert.strictEqual(tabs[1].getAttribute('href'), '/app/year/?year=2025&view=threads');
  tabs[1].click();
  view.root.querySelector('[data-layer="location"]').click();
  assert.deepStrictEqual(view.went, ['/app/year/?year=2025&view=threads', '/app/year/?year=2025&layer=location']);
  // A modified click is the browser's: a new tab, not a move in this one.
  tabs[1].fire('click', { metaKey: true, preventDefault() { throw new Error('prevented'); } });
  assert.strictEqual(view.went.length, 2);

  const threads = draw(ok(), '?view=threads');
  assert.ok(threads.root.querySelectorAll('.year-switch-item')[1].hasAttribute('aria-current'));
  assert.strictEqual(threads.root.querySelector('.year-days'), null);
  assert.strictEqual(threads.grids.length, 0);
});

test('the year stepper offers only held years and keeps the view', () => {
  const view = draw(ok(), '?view=threads');
  const steps = view.root.querySelectorAll('.year-step-link');
  assert.deepStrictEqual(steps.map((step) => step.getAttribute('href')), ['/app/year/?year=2024&view=threads']);
  const middle = draw(ok({ years: ['2024', '2025', '2026'] }), '');
  assert.deepStrictEqual(
    middle.root.querySelectorAll('.year-step-link').map((step) => step.getAttribute('href')),
    ['/app/year/?year=2024', '/app/year/?year=2026'],
  );
  const only = draw(ok({ years: ['2025'] }), '');
  assert.strictEqual(only.root.querySelector('.year-step'), null);
});

test('threads keeps the order the read gave, places first then kinds by name', () => {
  const view = draw(ok(), '?view=threads');
  const rows = () => view.root.querySelectorAll('.year-th-row').map((row) => row.getAttribute('data-thread'));
  assert.deepStrictEqual(rows(), ['place:aa', 'name:person:Ada Wong']);
  view.root.querySelectorAll('.year-th-fold-button').forEach((button) => button.click());
  assert.deepStrictEqual(rows(), ['place:aa', 'name:company:Acme', 'name:person:Ada Wong', 'name:person:Ben Okri']);
  // One cell per held week, in the week's column.
  const bakery = view.root.querySelector('[data-thread="place:aa"]');
  assert.deepStrictEqual(bakery.querySelectorAll('.year-th-cell').map((cell) => cell.getAttribute('data-week')), ['1', '8']);
});

test('a name stored as an organization is with the companies, under one heading', () => {
  const names = [
    { type: 'Company', name: 'Acme', days: ['20250210', '20250301'] },
    { type: 'Organization', name: 'Chess Club', days: ['20250105', '20250302'] },
  ];
  const view = draw(ok({ names, places: [] }), '?view=threads');
  const heads = view.root.querySelectorAll('.year-th-section').map((head) => head.textContent.trim());
  assert.strictEqual(heads.length, 1);
  assert.ok(heads[0].startsWith('organizations'), heads[0]);
  assert.deepStrictEqual(
    view.root.querySelectorAll('.year-th-row').map((row) => row.getAttribute('data-thread')),
    ['name:company:Acme', 'name:company:Chess Club'],
  );
});

test('a week opens its days under its row, and steps along the row', () => {
  const view = draw(ok(), '?view=threads');
  const bakery = view.root.querySelector('[data-thread="place:aa"]');
  const cells = bakery.querySelectorAll('.year-th-cell');
  cells[0].click();
  let peek = view.root.querySelector('.year-peek');
  assert.strictEqual(peek.parent, bakery);
  assert.ok(cells[0].hasAttribute('data-selected'));
  assert.deepStrictEqual(peek.querySelectorAll('.year-peek-day').map((day) => day.getAttribute('href')),
    ['/app/map/20250105', '/app/map/20250106', '/app/map/20250107']);
  const [before, after] = peek.querySelectorAll('.year-peek-step-button');
  assert.ok(before.hasAttribute('disabled'));
  after.click();
  peek = view.root.querySelector('.year-peek');
  assert.deepStrictEqual(peek.querySelectorAll('.year-peek-day').map((day) => day.getAttribute('data-day')), ['20250301']);
  assert.ok(!cells[0].hasAttribute('data-selected'));
  assert.ok(cells[1].hasAttribute('data-selected'));

  // A name's days open on the activities day, and the one peek moves rows.
  const ada = view.root.querySelector('[data-thread="name:person:Ada Wong"]');
  ada.querySelector('.year-th-cell').click();
  assert.strictEqual(view.root.querySelectorAll('.year-peek').length, 1);
  peek = view.root.querySelector('.year-peek');
  assert.strictEqual(peek.parent, ada);
  assert.ok(!bakery.hasAttribute('data-selected'));
  assert.deepStrictEqual(peek.querySelectorAll('.year-peek-day').map((day) => day.getAttribute('href')),
    ['/app/activities/20250301']);
});

test('a row label opens its summary, and arrows walk its weeks', () => {
  const view = draw(ok(), '?view=threads');
  const bakery = view.root.querySelector('[data-thread="place:aa"]');
  const label = bakery.querySelector('.year-th-label');
  label.click();
  assert.strictEqual(view.root.querySelector('.year-peek').querySelectorAll('.year-peek-day').length, 0);
  view.root.querySelector('.year-peek-start').click();
  assert.strictEqual(view.root.querySelector('.year-peek').querySelectorAll('.year-peek-day').length, 3);
  label.fire('keydown', { key: 'ArrowRight', preventDefault() {} });
  assert.strictEqual(view.root.querySelector('.year-peek').querySelectorAll('.year-peek-day').length, 1);
  label.fire('keydown', { key: 'ArrowRight', preventDefault() {} });
  assert.strictEqual(view.root.querySelector('.year-peek').querySelectorAll('.year-peek-day').length, 1);
  label.fire('keydown', { key: 'ArrowLeft', preventDefault() {} });
  assert.strictEqual(view.root.querySelector('.year-peek').querySelectorAll('.year-peek-day').length, 3);
});

test('the find box hides rows and sections that do not match', () => {
  const view = draw(ok(), '?view=threads');
  const find = view.root.querySelector('.year-find');
  const visible = () => view.root.querySelectorAll('.year-th-row').filter(shown).map((row) => row.getAttribute('data-thread'));
  const headings = () => view.root.querySelectorAll('.year-th-section').filter(shown).length;
  const none = view.root.querySelectorAll('.year-none')[0];
  find.value = ' ADA ';
  find.fire('input');
  assert.deepStrictEqual(visible(), ['name:person:Ada Wong']);
  assert.strictEqual(headings(), 1);
  assert.ok(!shown(none));
  find.value = 'nobody';
  find.fire('input');
  assert.deepStrictEqual(visible(), []);
  assert.ok(shown(none));
  // A row in a closed fold is found, and the fold closes again after.
  find.value = 'okri';
  find.fire('input');
  assert.deepStrictEqual(visible(), ['name:person:Ben Okri']);
  find.value = '';
  find.fire('input');
  assert.deepStrictEqual(visible(), ['place:aa', 'name:person:Ada Wong']);
  assert.strictEqual(headings(), 3);
  // One the owner opened stays open.
  const fold = view.root.querySelectorAll('.year-th-fold-button').filter(shown).pop();
  fold.click();
  find.value = 'ada';
  find.fire('input');
  find.value = '';
  find.fire('input');
  assert.deepStrictEqual(visible(), ['place:aa', 'name:person:Ada Wong', 'name:person:Ben Okri']);
});

test('a place on the map and a name that came up are not said to be the same thing', () => {
  const view = draw(ok({
    places: [{ id: 'aa', label: 'the bakery', days: ['20250105'] }],
    names: [{ type: 'Place', name: 'the bakery', days: ['20250105'] }, { type: 'Person', name: 'Ben Okri', days: ['20250105'] }],
  }), '?view=threads');
  const [onMap, ...cameUp] = view.root.querySelectorAll('.year-th-fold-button').filter(shown).map((fold) => fold.textContent);
  assert.strictEqual(cameUp.length, 2);
  assert.ok(cameUp.every((said) => said === cameUp[0] && said !== onMap), [onMap, ...cameUp].join(' | '));
});

test('names on one day fold away, counted, and open a page at a time', () => {
  const names = [{ type: 'Person', name: 'Ada Wong', days: ['20250105', '20250106'] }];
  for (let i = 1; i <= 1120; i += 1) {
    names.push({ type: 'Person', name: `Person ${String(i).padStart(4, '0')}`, days: ['20250105'] });
  }
  const view = draw(ok({ places: [], names }), '?view=threads');
  const mounted = () => view.root.querySelectorAll('.year-th-row').length;
  assert.strictEqual(mounted(), 1);
  const folds = view.root.querySelectorAll('.year-th-fold-button').filter(shown);
  assert.strictEqual(folds.length, 1);
  assert.strictEqual(folds[0].getAttribute('aria-expanded'), 'false');
  assert.ok(folds[0].textContent.includes('1,120'), folds[0].textContent);
  const more = () => view.root.querySelectorAll('.year-th-more').filter(shown);
  assert.strictEqual(more().length, 0);
  folds[0].click();
  assert.strictEqual(folds[0].getAttribute('aria-expanded'), 'true');
  assert.strictEqual(mounted(), 51);
  more()[0].click();
  assert.strictEqual(mounted(), 101);
  // The last page takes the button away: focus goes to the first row it added.
  while (more().length) more()[0].click();
  assert.strictEqual(mounted(), 1121);
  assert.strictEqual(focused.textContent, 'Person 1101');
  folds[0].click();
  assert.strictEqual(mounted(), 1);
});

test('what could not be listed is said, and the rest still shows', () => {
  const view = draw(ok({ names: [], names_unavailable: true }), '?view=threads');
  assert.strictEqual(view.root.querySelectorAll('.year-notice').length, 1);
  assert.strictEqual(view.root.querySelectorAll('.year-th-row').length, 1);
  const both = draw(ok({ names: [], places: [], names_unavailable: true, places_unavailable: true }), '?view=threads');
  assert.strictEqual(both.root.querySelectorAll('.year-notice').length, 2);
  assert.strictEqual(both.root.querySelectorAll('.year-th-row').length, 0);
  const neither = draw(ok(), '?view=threads');
  assert.strictEqual(neither.root.querySelectorAll('.year-notice').length, 0);
});

test('nothing held, a year with nothing, and a failed read are three states', () => {
  const empty = draw(ok({ years: [], layers: { activities: {}, location: {} }, places: [], names: [] }), '');
  assert.strictEqual(empty.readiness, 'empty');
  assert.ok(empty.root.querySelector('.year-empty'));
  assert.strictEqual(empty.root.querySelector('.year-switch'), null);

  const other = draw(ok({ year: '1999', layers: { activities: {}, location: {} }, places: [], names: [] }), '?year=1999');
  assert.strictEqual(other.readiness, 'empty');
  assert.strictEqual(other.root.querySelector('.year-empty'), null);
  assert.deepStrictEqual(other.root.querySelectorAll('.year-step-link').map((step) => step.getAttribute('href')), ['/app/year/?year=2024']);

  for (const read of [{ status: 503, body: { error: 'x' } }, { status: 0, body: null }, { status: 200, body: {} }]) {
    const failed = draw(read, '');
    assert.strictEqual(failed.readiness, 'error');
    assert.ok(failed.root.querySelector('.year-error'));
    assert.strictEqual(failed.grids.length, 0);
    failed.root.querySelector('.year-retry').click();
    assert.deepStrictEqual(failed.went, ['reload']);
  }
});

test('a failed read is asked again on retry, and draws when it answers', async () => {
  const asked = [];
  const answers = [Object.assign(new Error('busy'), { status: 503 }), PAYLOAD];
  const read = async (url) => {
    asked.push(url);
    const answer = answers.shift();
    if (answer instanceof Error) throw answer;
    return answer;
  };
  const first = await year.load({ read }, '2025');
  assert.strictEqual(first.status, 503);
  const second = await year.load({ read }, '2025');
  assert.deepStrictEqual(asked, ['/app/year/api/view?year=2025&part=days', '/app/year/api/view?year=2025&part=days']);
  assert.strictEqual(draw(second, '').readiness, 'content');
  const thrown = await year.load({ read: async () => { throw new Error('offline'); } }, null);
  assert.deepStrictEqual(thrown, { status: 0, body: null, error: 'offline' });
});

test('a mounted view reads once, moves by its own links, and keeps focus on them', async () => {
  const page = mounted('', [{ status: 200, body: PAYLOAD }]);
  await page.settle();
  assert.deepStrictEqual(page.asked, ['/app/year/api/view?part=days']);
  assert.deepStrictEqual(page.ready, ['content']);

  // The same view again takes the entry's place and reads nothing.
  const days = page.root.querySelector('[data-view="days"]');
  days.click();
  await page.settle();
  assert.deepStrictEqual(page.entries, [['replace', '/app/year/?year=2025']]);

  // Another view is a new entry, drawn from the read it has, with focus kept.
  const threads = page.root.querySelector('[data-view="threads"]');
  threads.focus();
  threads.click();
  await page.settle();
  assert.deepStrictEqual(page.entries[1], ['push', '/app/year/?year=2025&view=threads']);
  assert.ok(page.root.querySelector('.year-threads'));
  assert.strictEqual(focused.getAttribute('data-view'), 'threads');
  assert.notStrictEqual(focused, threads);
  assert.deepStrictEqual(page.asked.length, 1);
  assert.deepStrictEqual(page.ready, ['content']);

  // Going back restores what the address says.
  globalThis.location.search = '?year=2025';
  page.listeners.popstate();
  await page.settle();
  assert.ok(page.root.querySelector('.year-days'));
  assert.strictEqual(page.root.querySelector('.year-threads'), null);
});

test('the days view reads only its counts, and threads reads the rest when shown', async () => {
  const page = mounted('', [
    { status: 200, body: Object.assign({}, PAYLOAD, { places: [], names: [], threads: false }) },
    { status: 200, body: PAYLOAD },
  ]);
  await page.settle();
  assert.deepStrictEqual(page.asked, ['/app/year/api/view?part=days']);
  page.root.querySelector('[data-view="threads"]').click();
  await page.settle();
  assert.deepStrictEqual(page.asked, ['/app/year/api/view?part=days', '/app/year/api/view?year=2025']);
  assert.ok(page.root.querySelector('.year-threads'));
  // Back to days draws from the full read it now has.
  globalThis.location.search = '?year=2025';
  page.listeners.popstate();
  await page.settle();
  assert.strictEqual(page.asked.length, 2);
  assert.ok(page.root.querySelector('.year-days'));
});

test('a mounted view ends its grid when it draws again and when it goes', async () => {
  const page = mounted('', [{ status: 200, body: PAYLOAD }]);
  await page.settle();
  const live = () => page.grids.filter((options) => options.data).length;
  const ended = () => page.grids.filter((options) => !options.data).length;
  assert.strictEqual(live(), 1);
  page.root.querySelector('[data-view="threads"]').click();
  await page.settle();
  assert.strictEqual(live(), 1);
  assert.ok(ended() >= 2);
  const before = ended();
  page.disposers.forEach((fn) => fn());
  assert.strictEqual(ended(), before + 1);
});

test('another year reads again, and only the latest ask draws', async () => {
  let release;
  const slow = new Promise((resolve) => { release = resolve; });
  const page = mounted('?year=2024', [
    { status: 200, body: Object.assign({}, PAYLOAD, { year: '2024' }), after: slow },
    { status: 200, body: PAYLOAD },
  ]);
  // The owner moves on to 2025 before 2024 answers.
  globalThis.location.search = '?year=2025';
  page.listeners.popstate();
  release();
  await page.settle();
  assert.deepStrictEqual(page.asked, ['/app/year/api/view?year=2024&part=days', '/app/year/api/view?year=2025&part=days']);
  assert.strictEqual(page.root.querySelector('.year-title').textContent, '2025');
  assert.deepStrictEqual(page.ready, ['content']);
});

test('a mounted view that failed reads again on retry, and one that has gone draws nothing', async () => {
  const page = mounted('', [{ status: 503, body: {} }, { status: 200, body: PAYLOAD }]);
  await page.settle();
  assert.deepStrictEqual(page.ready, ['error']);
  page.root.querySelector('.year-retry').click();
  await page.settle();
  assert.strictEqual(page.asked.length, 2);
  assert.ok(page.root.querySelector('.year-days'));
  assert.deepStrictEqual(page.ready, ['error', 'content']);

  const gone = mounted('', [{ status: 200, body: PAYLOAD }]);
  gone.ctx.disposed = true;
  await gone.settle();
  assert.strictEqual(gone.root.children.length, 0);
  assert.deepStrictEqual(gone.ready, []);
});

test('an answer that cannot be drawn says so and is asked for again on retry', async () => {
  const { error } = console;
  console.error = () => {};
  try {
    const page = mounted('?year=2025&view=threads', [
      { status: 200, body: Object.assign({}, PAYLOAD, { names: [null] }) },
      { status: 200, body: PAYLOAD },
    ]);
    await page.settle();
    assert.deepStrictEqual(page.ready, ['error']);
    assert.strictEqual(page.root.querySelector('.year-loading'), null);
    assert.ok(page.root.querySelector('.year-switch'));
    page.root.querySelector('.year-retry').click();
    await page.settle();
    assert.strictEqual(page.root.querySelector('.year-error'), null);
    assert.ok(page.root.querySelector('.year-threads'));
  } finally {
    console.error = error;
  }
});

test('kinds of name are in the order of their headings', () => {
  const view = draw(ok({ names: [
    { type: 'Tool', name: 'Lathe', days: ['20250105'] },
    { type: 'Place', name: 'The Yard', days: ['20250105'] },
    { type: 'Person', name: 'Ben Okri', days: ['20250105'] },
  ] }), '?view=threads');
  const titles = view.root.querySelectorAll('.year-th-section').map((heading) => heading.text.trim());
  assert.deepStrictEqual(titles.slice(1), titles.slice(1).slice().sort());
  assert.strictEqual(titles.length, 4);
});

test('a switch or a step that fails or is cancelled leaves the view and the address as they are', async () => {
  const daysOnly = Object.assign({}, PAYLOAD, { threads: false, places: [], names: [] });
  let release;
  const slow = new Promise((resolve) => { release = resolve; });
  const page = mounted('', [
    { status: 200, body: daysOnly },
    { status: 503, body: {} },
    { status: 200, body: Object.assign({}, daysOnly, { year: '2024' }), after: slow },
    { status: 200, body: PAYLOAD },
  ]);
  await page.settle();
  const stays = (why) => {
    assert.ok(page.root.querySelector('.year-days'), why);
    assert.strictEqual(page.root.querySelector('.year-error'), null, why);
    assert.strictEqual(page.root.querySelector('.year-title').textContent, '2025', why);
    assert.deepStrictEqual(page.entries, [], why);
  };
  page.root.querySelector('[data-view="threads"]').click();
  await page.settle();
  stays('failed');

  page.root.querySelector('.year-step-link').click();
  stays('held');
  page.ctx.cancelMove();
  release();
  await page.settle();
  stays('cancelled');

  page.root.querySelector('[data-view="threads"]').click();
  await page.settle();
  assert.ok(page.root.querySelector('.year-threads'), 'and the next press works');
});

test('threads paginates long groups at 50 rows, filters across all rows, and formats large counts', () => {
  const manyNames = [];
  for (let i = 1; i <= 1005; i += 1) {
    manyNames.push({ type: 'Person', name: `Person ${String(i).padStart(4, '0')}`, days: ['20250105', '20250106'] });
  }
  const view = draw(ok({ places: [], names: manyNames }), '?view=threads');
  const heading = view.root.querySelector('.year-th-section');
  assert.ok(heading.textContent.includes('1,005'), `expected comma-formatted count, got: ${heading.textContent}`);
  assert.strictEqual(view.root.querySelectorAll('.year-th-row').length, 50);
  const moreBtn = view.root.querySelector('.year-th-more');
  assert.ok(shown(moreBtn), 'show more button is visible');
  assert.ok(moreBtn.textContent.includes('955'), `expected 955 remaining, got: ${moreBtn.textContent}`);

  // Clicking show more appends the next 50 rows.
  moreBtn.click();
  assert.strictEqual(view.root.querySelectorAll('.year-th-row').length, 100);
  assert.ok(moreBtn.textContent.includes('905'), `expected 905 remaining, got: ${moreBtn.textContent}`);

  // Find searches across unrendered rows beyond the first page.
  const find = view.root.querySelector('.year-find');
  find.value = 'Person 0999';
  find.fire('input');
  assert.deepStrictEqual(
    view.root.querySelectorAll('.year-th-row').map((row) => row.getAttribute('data-thread')),
    ['name:person:Person 0999']
  );
  assert.ok(!shown(moreBtn), 'show more hides when all matches fit');
});

test('days stays while threads is read, and pressing it again takes the switch back', async () => {
  const daysOnly = Object.assign({}, PAYLOAD, { threads: false, places: [], names: [] });
  let release;
  const slow = new Promise((resolve) => { release = resolve; });
  const page = mounted('', [
    { status: 200, body: daysOnly },
    { status: 200, body: PAYLOAD, after: slow },
  ]);
  await page.settle();
  page.root.querySelector('[data-view="threads"]').click();
  assert.ok(page.root.querySelector('.year-days'));
  page.root.querySelector('[data-view="days"]').click();
  release();
  await page.settle();
  assert.ok(page.root.querySelector('.year-days'), 'the late answer draws nothing');
  assert.strictEqual(page.root.querySelector('.year-threads'), null);
});

test('threads opened directly has its heading and switcher before it is read', async () => {
  let release;
  const slow = new Promise((resolve) => { release = resolve; });
  globalThis.SurfaceState = {
    loading: ({ text }) => `<div class="surface-state--loading">${text}</div>`,
  };
  try {
    const page = mounted('?year=2025&view=threads', [
      { status: 200, body: PAYLOAD, after: slow },
      { status: 200, body: Object.assign({}, PAYLOAD, { threads: false, places: [], names: [] }) },
    ]);
    assert.strictEqual(page.root.querySelector('.year-title').textContent, '2025');
    assert.ok(page.root.querySelector('.year-loading'));
    const days = page.root.querySelector('[data-view="days"]');
    assert.strictEqual(days.getAttribute('href'), '/app/year/?year=2025');
    // The owner moves on before it answers, and the late answer draws nothing.
    days.focus();
    days.click();
    release();
    await page.settle();
    assert.ok(focused.parent, 'focus is on a control that is on the page');
    assert.ok(page.root.querySelector('.year-days'));
    assert.strictEqual(page.root.querySelector('.year-threads'), null);
    assert.strictEqual(page.root.querySelector('.year-loading'), null);
    assert.strictEqual(focused.getAttribute('data-view'), 'days');

    // With no year in the address, only the answer says which one it is.
    const latest = mounted('?view=threads', [{ status: 200, body: PAYLOAD }]);
    assert.strictEqual(latest.root.querySelector('.year-title').textContent, 'year');
    assert.ok(latest.root.querySelector('.year-switch'));
    await latest.settle();
    assert.strictEqual(latest.root.querySelector('.year-title').textContent, '2025');
  } finally {
    delete globalThis.SurfaceState;
  }
});

const PEOPLE = Array.from({ length: 120 }, (_, i) => ({
  type: 'Person', name: `Person ${String(i + 1).padStart(3, '0')}`, days: ['20250105', '20250112'],
}));
const KEPT = {
  version: 'v1', kept: true, refreshing: true,
  names: [
    ...PEOPLE,
    { type: 'Person', name: 'Ben Okri', days: ['20250105'] },
    { type: 'Company', name: 'Acme', days: ['20250210', '20250211'] },
  ],
};

test('a kind of only a few names goes with the other names, last', () => {
  const many = Array.from({ length: 5 }, (_, i) => ({ type: 'Recipe', name: `Recipe ${i}`, days: ['20250302', '20250303'] }));
  const view = draw(ok({ places: [], names: [
    { type: 'Zeppelin', name: 'Graf', days: ['20250302', '20250303'] },
    { type: 'Song', name: 'Blue', days: ['20250302', '20250303', '20250304'] },
    { type: 'Tool', name: 'Hammer', days: ['20250302', '20250303'] },
    ...many,
  ] }), '?view=threads');
  assert.deepStrictEqual(view.root.querySelectorAll('.year-th-row').map((row) => row.getAttribute('data-thread')), [
    ...many.map(({ name }) => `name:recipe:${name}`), 'name:tool:Hammer', 'name:song:Blue', 'name:zeppelin:Graf',
  ]);
});

test('coming back to threads finds the search, the folds, the pages and the chosen week', async () => {
  const names = Array.from({ length: 120 }, (_, i) => ({ type: 'Person', name: `Person ${String(i).padStart(3, '0')}`, days: ['20250302', '20250303'] }))
    .concat([{ type: 'Person', name: 'Only Once', days: ['20250105'] }]);
  const body = Object.assign({}, PAYLOAD, { names });
  const rows = (page) => page.root.querySelectorAll('.year-th-row').length;
  const page = mounted('?year=2025&view=threads', [{ status: 200, body }]);
  await page.settle();
  page.root.querySelectorAll('.year-th-more').find((button) => !button.parent.hasAttribute('hidden')).click();
  page.root.querySelectorAll('.year-th-fold-button').find((button) => !button.parent.hasAttribute('hidden')).click();
  page.root.querySelector('[data-thread="place:aa"]').querySelector('.year-th-cell').click();
  const shown = rows(page);
  const week = page.root.querySelector('.year-peek-when').textContent;

  const back = mounted('?year=2025&view=threads', [{ status: 200, body }], page.left());
  await back.settle();
  assert.strictEqual(rows(back), shown);
  assert.strictEqual(back.root.querySelector('.year-peek-when').textContent, week);
  assert.strictEqual(back.root.querySelector('[data-thread="place:aa"]').getAttribute('data-place'), 'place:aa');

  // A search, too, and what it hides is there when it is cleared.
  const find = back.root.querySelector('.year-find');
  find.value = 'person 11';
  find.fire('input');
  const searched = mounted('?year=2025&view=threads', [{ status: 200, body }], back.left());
  await searched.settle();
  assert.strictEqual(searched.root.querySelector('.year-find').value, 'person 11');
  assert.strictEqual(rows(searched), rows(back));

  // The row that was open has gone since. The rest is as it was.
  const gone = mounted('?year=2025&view=threads', [{ status: 200, body: Object.assign({}, body, { places: [] }) }], page.left());
  await gone.settle();
  assert.strictEqual(gone.root.querySelector('.year-peek-when'), null);
  assert.strictEqual(rows(gone), shown - 1);
});

test('coming back to days finds the grid where it was, once', async () => {
  const page = mounted('?year=2025', [{ status: 200, body: PAYLOAD }], { viewed: '20250301' });
  await page.settle();
  const drawn = () => page.grids.filter((options) => options.data).pop();
  assert.strictEqual(drawn().viewed, '20250301');
  assert.deepStrictEqual(page.left(), { viewed: '20250106' });
  page.root.querySelector('[data-layer="experiences"]').click();
  await page.settle();
  assert.ok(!drawn().viewed, 'another count starts where a grid starts');

  // A read that fails keeps what there is to come back to.
  const failed = mounted('?year=2025', [{ status: 500 }], { viewed: '20250301' });
  await failed.settle();
  assert.deepStrictEqual(failed.left(), { viewed: '20250301' });
});

test('newer threads take the place of kept ones without moving the owner', async () => {
  let release;
  const slow = new Promise((resolve) => { release = resolve; });
  const newer = {
    version: 'v2', kept: false, refreshing: false,
    names: [
      { type: 'Person', name: 'New Person', days: ['20250105', '20250112', '20250119'] },
      // One row has a new day, one is gone, one was found again on another day.
      ...PEOPLE.slice(1).map((row) => (row.name === 'Person 060' ? { ...row, days: [...row.days, '20250119'] } : row)),
      { type: 'Person', name: 'Cy Young', days: ['20250301'] },
      { type: 'Tool', name: 'Hammer', days: ['20250105', '20250106', '20250107'] },
    ],
  };
  const page = mounted('?view=threads', [
    ok(KEPT),
    { status: 200, body: Object.assign({}, PAYLOAD, newer), after: slow },
  ]);
  for (let turn = 0; turn < 5; turn += 1) await new Promise((resolve) => setImmediate(resolve));
  assert.deepStrictEqual(page.asked, ['/app/year/api/view', '/app/year/api/view?year=2025&after=v1']);
  const find = page.root.querySelector('.year-find');
  const row = (id) => page.root.querySelector(`[data-thread="${id}"]`);
  const button = (name) => page.root.querySelectorAll(name).filter(shown);
  // The owner pages on, opens the fold and chooses a week of a row.
  button('.year-th-more')[0].click();
  button('.year-th-fold-button').find((node) => node.textContent.includes('1')).click();
  assert.ok(row('name:person:Ben Okri'));
  const cell = row('name:person:Person 060').querySelector('[data-week="2"]');
  cell.focus();
  cell.click();
  const other = row('name:person:Person 070');
  const moved = [];
  globalThis.scrollY = 500;
  globalThis.scrollBy = (x, y) => moved.push(y);
  try {
    release();
    await page.settle();
  } finally {
    delete globalThis.scrollY;
    delete globalThis.scrollBy;
  }
  assert.strictEqual(page.root.querySelector('.year-find'), find, 'the page is not drawn again');
  assert.ok(row('name:person:New Person'));
  assert.ok(row('name:tool:Hammer'));
  assert.strictEqual(row('name:person:Person 001'), null);
  assert.strictEqual(row('name:company:Acme'), null);
  assert.strictEqual(row('name:person:Person 070'), other, 'a row that says the same stays as it is');
  // The pages, the fold and the week chosen are as they were.
  assert.ok(shown(row('name:person:Person 099')));
  assert.ok(shown(row('name:person:Cy Young')), 'the fold is still open');
  assert.strictEqual(row('name:person:Ben Okri'), null);
  const chosen = row('name:person:Person 060');
  assert.strictEqual(chosen.querySelectorAll('.year-th-cell').length, 3);
  assert.ok(chosen.querySelector('.year-peek-when'));
  assert.strictEqual(page.root.querySelectorAll('[data-selected]').length, 2);
  assert.strictEqual(focused, chosen.querySelector('[data-week="2"]'));
  // Two rows above the one that stays are gone and one is new, so the page
  // moves by one row to keep it where it was.
  assert.deepStrictEqual(moved, [-40]);
  assert.deepStrictEqual(page.ready, ['content']);
});

test('newer threads are searched for what the owner is looking for', async () => {
  let release;
  const slow = new Promise((resolve) => { release = resolve; });
  const page = mounted('?view=threads', [
    ok(KEPT),
    Object.assign(ok({ version: 'v2', names: [...PEOPLE, { type: 'Tool', name: 'Person counter', days: ['20250105'] }] }), { after: slow }),
  ]);
  for (let turn = 0; turn < 5; turn += 1) await new Promise((resolve) => setImmediate(resolve));
  const find = page.root.querySelector('.year-find');
  find.focus();
  find.value = 'counter';
  find.fire('input');
  assert.ok(shown(page.root.querySelectorAll('.year-none').pop()));
  release();
  await page.settle();
  assert.strictEqual(focused, find);
  assert.deepStrictEqual(
    page.root.querySelectorAll('.year-th-row').filter(shown).map((row) => row.getAttribute('data-thread')),
    ['name:tool:Person counter']
  );
  assert.ok(!shown(page.root.querySelectorAll('.year-none').pop()));
});

test('kept threads stay when there is nothing newer or the work failed', async () => {
  for (const answer of [{ status: 200, body: { version: 'v1', unchanged: true } }, { status: 500 }]) {
    const page = mounted('?view=threads', [ok(KEPT), answer]);
    await page.settle();
    assert.strictEqual(page.asked.length, 2);
    assert.ok(page.root.querySelector('.year-threads'));
    assert.strictEqual(page.root.querySelector('.year-error'), null);
    assert.deepStrictEqual(page.ready, ['content']);
  }
});

test('threads that were withdrawn are cleared, also when nothing takes their place', async () => {
  const partial = ok({ version: 'v2', kept: false, refreshing: false, places: [], names: [], places_unavailable: true, names_unavailable: false });
  for (const answer of [{ status: 200, body: { version: 'v1', withdrawn: true } }, partial]) {
    const page = mounted('?view=threads', [ok(KEPT), answer]);
    await page.settle();
    assert.strictEqual(page.root.querySelectorAll('.year-th-row').length, 0);
    assert.ok(!page.root.textContent.includes('Ben Okri'));
    assert.ok(page.root.querySelector('.year-notice'), 'and it says that they could not be listed');
    assert.strictEqual(page.asked.length, 2, 'it is not asked after again');
  }
  // A press on threads reads them again, also from the threads themselves.
  const page = mounted('?view=threads', [ok(KEPT), { status: 200, body: { version: 'v1', withdrawn: true } }]);
  await page.settle();
  page.answer(ok({}));
  page.root.querySelector('[data-view="threads"]').click();
  await page.settle();
  assert.strictEqual(page.asked.length, 3);
  assert.ok(page.root.querySelector('.year-th-row'));
});

test('work still under way is asked after, not given up on', async () => {
  const working = { status: 200, body: { working: true } };
  const page = mounted('?view=threads', [working, working, ok({ kept: true })]);
  await page.settle();
  assert.deepStrictEqual(page.asked, Array(3).fill('/app/year/api/view'));
  assert.ok(page.root.querySelector('.year-threads'));
  assert.deepStrictEqual(page.ready, ['content']);
  // The counts that came with kept threads may be old, so the days are read.
  const days = { status: 200, body: Object.assign({}, PAYLOAD, { threads: false, places: [], names: [] }) };
  page.asked.length = 0;
  page.answer(days);
  page.root.querySelector('[data-view="days"]').click();
  await page.settle();
  assert.deepStrictEqual(page.asked, ['/app/year/api/view?year=2025&part=days']);
  assert.ok(page.root.querySelector('.year-days'));
  // From the days, the threads take as long as they take.
  page.answer(working);
  page.answer(ok({}));
  page.root.querySelector('[data-view="threads"]').click();
  await page.settle();
  assert.strictEqual(page.asked.length, 3);
  assert.ok(page.root.querySelector('.year-threads'));
});

chain.then(() => {
  console.log(`DOM CASES: ${cases} passed`);
}, (error) => {
  console.error(error);
  process.exit(1);
});
