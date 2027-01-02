// SPDX-License-Identifier: AGPL-3.0-only
// Copyright (c) 2026 sol pbc

// The trash page's states and acts. Asserts which copy key reaches which element
// and which state renders; no assertion pins the words.
const assert = require('assert');
const fs = require('fs');
const path = require('path');
const vm = require('vm');
const { loadWindowCatalog, journalContext } = require('../../solstone-core-convey-shell/tests/journal_catalog_dom.js');

const crateDir = process.argv[2];
const html = fs.readFileSync(path.join(crateDir, 'assets/workspace.html'), 'utf8');
const start = html.indexOf('// ========== TRASH ==========');
const end = html.indexOf('// ========== END TRASH ==========');
assert.ok(start > 0 && end > start, 'the trash block is marked');
const history = html.slice(html.indexOf('// Removal history:'), html.indexOf('function renderRemovalHistory'));
const sourceNames = html.slice(html.indexOf('// ========== SOURCE NAMES =========='), html.indexOf('// ========== END SOURCE NAMES =========='));
assert.ok(sourceNames.includes('REMOVAL_SOURCE'), 'the source names block is marked');

class El {
  constructor(tag) { this.tag = tag; this.children = []; this.dataset = {}; this.style = {}; this.hidden = false; this.listeners = {}; this.className = ''; this._text = ''; this.classes = new Set(); this.classList = { toggle: (name, on) => { if (on) this.classes.add(name); else this.classes.delete(name); }, contains: (name) => this.classes.has(name) }; }
  set textContent(value) { this._text = String(value); this.children = []; }
  get textContent() { return this._text + this.children.map((child) => child.textContent).join(''); }
  append(...nodes) { this.children.push(...nodes); }
  replaceChildren(...nodes) { this.children = nodes; this._text = ''; }
  addEventListener(name, fn) { this.listeners[name] = fn; }
  fire(name, event = {}) { return this.listeners[name]({ currentTarget: this, target: this, ...event }); }
  focus() { document.activeElement = this; }
  scrollIntoView() {}
  setAttribute(name, value) { (this.attributes ||= {})[name] = String(value); }
  getAttribute(name) { return this.attributes && name in this.attributes ? this.attributes[name] : null; }
  removeAttribute(name) { if (this.attributes) delete this.attributes[name]; }
  hasAttribute(name) { return Boolean(this.attributes && name in this.attributes); }
  get tagName() { return this.tag.toUpperCase(); }
  contains(node) { return node === this || this.children.some((child) => child.contains && child.contains(node)); }
  // What the shell draws where a check fails: its one button.
  set innerHTML(drawn) { const again = new El('button'); again.className = drawn; this.children = [again]; this._text = ''; }
  querySelector(cls) { return this.all(cls.slice(cls.lastIndexOf('.') + 1))[0] || null; }
  all(cls) { const out = []; for (const child of this.children) { if (child.className === cls) out.push(child); if (child.all) out.push(...child.all(cls)); } return out; }
}
const ids = ['section-trash', 'trashBar', 'trashBarIdle', 'trashBarSome', 'trashCount', 'trashSelectAll', 'trashSelectAllLabel', 'trashEmptyBtn', 'trashRecoverBtn', 'trashEraseBtn', 'trashResult', 'trashList', 'trashEraseAfterDays', 'trashHeading', 'trashConfirmHeading', 'trashConfirmBody', 'trashConfirmCancel', 'trashConfirmErase', 'trashConfirmModal', 'trashConfirmChoice', 'trashBackupsField', 'trashBackupsLine', 'trashBackupsWayOut', 'trashLeft', 'trashBackupsSetting', 'trashBackupsNote', 'trashBackupsSettingLabel', 'trashBackupsMoreSummary', 'trashBackupsMoreList'];
const TRASH_OPENER_IDS = ['trashRecoverBtn', 'trashEraseBtn', 'trashEmptyBtn'];
const byId = Object.fromEntries(ids.map((id) => { const el = new El('div'); el.id = id; return [id, el]; }));
const modal = byId.trashConfirmModal;
modal._openAccessible = (trigger) => { modal.open = true; modal._triggerEl = trigger; };
modal._closeAccessible = () => { modal.open = false; };
byId.trashEraseAfterDays.disabled = true;
const document = {
  activeElement: null,
  getElementById: (id) => byId[id],
  createElement: (tag) => new El(tag),
  createTextNode: (text) => { const node = new El('#text'); node.textContent = text; return node; },
  querySelectorAll: (selector = '') => {
    if (String(selector).includes('trash-row-recover')) {
      return byId.trashList.children
        .flatMap((row) => row.children || [])
        .filter((el) => el && el.tag === 'button' && String(el.className || '').includes('trash-row-recover'));
    }
    return byId.trashList.children.map((row) => row.children && row.children[0]).filter((box) => box && box.tag === 'input');
  },
};

let answers = {};
const calls = [];
// What a confirm asks about originals waiting in the trash, kept apart from the
// acts. None wait unless a test says so.
const originalsAsked = [];
let originalsSignal = null;
let originalsAnswer = () => ({ goes: false, stays: false });
const statuses = [];
const saves = [];
const window = {
  crypto: require('crypto').webcrypto,
  // The shell's focus helpers, as the page has them.
  SolFocus: require(path.join(crateDir, '..', 'solstone-core-convey-shell', 'assets', 'static', 'focus.js')),
  JournalClock: { dayKey: (instant) => instant.toISOString().slice(0, 10).replace(/-/g, ''), placeNote: () => {} },
  JournalFormat: {
    entityType: (type) => String(type || '').toLowerCase(),
    day: (key) => key,
    dayFull: (key) => `full:${key}`,
    eraseArgs: (key) => [['when', 'date'], ['erase_day', key]],
    stream: (stream) => `label:${stream}`,
  },
  // The backup view's own help and error, as it draws them.
  BackupStatus: {
    helpAction: (help, heading) => Object.assign(new El('button'), { help, heading }),
    errorDetails: (errors) => Object.assign(new El('details'), { errors }),
  },
  SolWrites: { unsettledText: (state) => (state === 'unconfirmed' ? 'UNSETTLED' : '') },
  readOutcome: (error) => (error.status ? 'failed' : 'transient'),
  SurfaceState: { error: () => 'surface-state-retry' },
  apiJson: async (url, options) => {
    if (url === '/app/settings/api/trash/originals') {
      originalsAsked.push(JSON.parse(options.body));
      originalsSignal = options.signal;
      return originalsAnswer();
    }
    calls.push({ url, options });
    const answer = answers[url];
    if (answer instanceof Error) throw answer;
    return typeof answer === 'function' ? answer() : answer;
  },
};
let focusables = 0;
const sandbox = {
  AbortController,
  refreshModalFocusables: () => { focusables += 1; },
  window, document, Intl, Date, Set, Number, JSON, Object, Array, console,
  removalEl: (tag, cls, text) => { const el = new El(tag); el.className = cls || ''; if (text != null) el.textContent = text; return el; },
  removalDay: (key) => key,
  removalSegmentTime: (key) => (key ? `time:${key}` : null),
  loadRemovalHistory: () => {},
  showFieldStatus: (el, type, message) => statuses.push({ type, message }),
  saveField: (el, section, key, value) => saves.push({ section, key, value }),
  // The mount's read and write, and its state, as the trash block sees them.
  TRASH_URL: '/app/settings/api/trash',
  settingsApi: (url, options) => window.apiJson(url, options),
  settingsChange: (url, { method, body }) => window.apiJson(url, { method, body: JSON.stringify(body()) }).then(
    (value) => ({ state: 'saved', value }),
    (error) => ({ state: error.status === 400 ? 'refused' : 'unconfirmed', error }),
  ),
  readTrashed: async () => ({ items: [], entries: [] }),
  // The trash is the section on screen throughout.
  tellIfLeft: () => false,
  unread: new Set(),
  ctx: { disposed: false },
  // What the owner had ticked when they left the page.
  came: null,
  settingsPage: null,
};
sandbox.settingsPage = document;
vm.createContext(sandbox);
loadWindowCatalog(sandbox);
// The shell's own check of what waits in the trash, and its backups choice.
const shell = fs.readFileSync(path.join(crateDir, '..', 'solstone-core-convey-shell', 'assets', 'static', 'app.js'), 'utf8');
const shellPiece = (opening, closing) => {
  const at = shell.indexOf(opening);
  assert.ok(at >= 0, opening);
  return shell.slice(at, shell.indexOf(closing, at) + closing.length);
};
vm.runInContext(`{ ${shellPiece('function reportingEnabled(', '\n}\n')} ${shellPiece('window.EraseOriginals = {', '\n};\n')} }`, sandbox);
// The landings go through settings' one landing, as the page has it.
const land = html.slice(html.indexOf('function settingsLand('), html.indexOf('function settingsHeld('));
assert.ok(land.includes('SolFocus.refocus'), 'the settings landing is sliced');
const reads = ['leftTrash', 'drawnAlready'].map((name) => {
  const at = html.indexOf(`\nfunction ${name}(`);
  assert.ok(at > 0, `${name} is sliced`);
  return html.slice(at, html.indexOf('\n}\n', at) + 3);
}).join('');
vm.runInContext(`${sourceNames}\n${land}\n${reads}\n${html.slice(start, end)};this.api={trashOutcome,trashLandings,TRASH_COPY,renderTrash,loadTrash,trashEraseDate,trashResultLine,trashConfirmCopy,setupTrash,saveTrashDays,renderTrashBackups,renderTrashLeft,trashSelected,trashKindMessage,trashRowNote,REMOVAL_SOURCE,removalImportedLabel,TRASH_KIND_LABEL};`, sandbox);
{
  const chosen = Array.from({ length: 203 }, (_, i) => ({ id: 'likes-' + String(i).padStart(32, '0') }));
  const done = chosen.map(row => row.id);
  const erased = done.slice(0, 201);
  const read = { items: [chosen[202]], entries: [{ id: done[201], event: 'recovered' }] };
  const outcome = sandbox.api.trashOutcome('erase', chosen, chosen, { done, erased }, read);
  assert.strictEqual(outcome.made.length, 201);
  assert.strictEqual(outcome.other[0].id, done[201]);
  assert.strictEqual(outcome.gone[0].id, done[202]);
}

const { api } = sandbox;
const C = api.TRASH_COPY;
const counted = (id, name, n) => window.JournalI18n.renderEnglish(
  'journal.window.settings.' + id, [['quantity', n], [name, String(n)]]
);
api.setupTrash();

const LATER = '2099-11-15T00:00:00.000Z';
const seg = (id, extra = {}) => ({ id, kind: 'segment', day: '20261101', stream: 'field', segment: '070000_300', erase_at: LATER, bytes: 2048, replaces: false, ...extra });
const mem = (id) => ({ id, kind: 'memory', day: '20261101', stream: 'agent-memory-x', segment: '080000_1', erase_at: LATER, bytes: 10, replaces: false });
const imp = (id, extra = {}) => ({ id, kind: 'import', source: 'chatgpt', import_id: '20261102_161200', label: 'conversations.zip', imported_day: '20261102', segments: 12, days: ['20261005', '20261009'], erase_at: LATER, bytes: 3 * 1000 * 1000, replaces: false, ...extra });
const flush = () => new Promise((resolve) => setImmediate(resolve));

// Counted as they run, so a run that stopped short can't pass for a whole one.
let cases = 0;

// A time of day is on the clock of the page's language, not the browser's.
cases += 1;
for (const lang of ['de', 'en']) {
  const page = journalContext({ document: { documentElement: { lang } }, removalDay: (key) => key });
  for (const file of ['journal_clock.js', 'date_format.js']) {
    vm.runInContext(fs.readFileSync(path.join(crateDir, '..', 'solstone-core-convey-shell', 'assets', 'static', file), 'utf8'), page, { filename: file });
  }
  for (const name of ['noticeRegisteredLabel', 'removalSegmentTime', 'stretchWall', 'stretchBounds', 'trashClock', 'trashBackupRetry']) {
    const from = html.indexOf(`function ${name}(`);
    assert.ok(from > 0, `${name} is on the page`);
    vm.runInContext(html.slice(from, html.indexOf('\n}\n', from) + 3), page);
  }
  // A stretch inside one day is written as every page writes one, whether or
  // not it crosses noon.
  for (const [from, to] of [['14:05', '15:35'], ['11:05', '15:35']]) {
    const clock = (time) => new Date(`2026-12-22T${time}`).toLocaleTimeString(page.window.JournalI18n.formatLocale, { hour: 'numeric', minute: '2-digit' });
    assert.strictEqual(
      vm.runInContext(`stretchBounds('2026-12-22T${from}', '2026-12-22T${to}')`, page),
      `20261222, ${page.window.JournalFormat.clockSpan(clock(from), clock(to))}`,
    );
  }
  if (lang === 'en') continue;
  const shown = vm.runInContext(`[noticeRegisteredLabel('2026-12-22T14:05:00'), removalSegmentTime('140500_5400'),
    stretchBounds('2026-12-22T14:05', '2026-12-22T15:35'), stretchBounds('2026-12-22T14:05', '2026-12-23T01:10'),
    trashClock('14:05'), trashBackupRetry('2026-12-22T14:05:00')]`, page);
  for (const time of shown) assert.match(time, /\b14:05\b/);
}

// What erases today or tomorrow is marked as soon in every language.
cases += 1;
for (const lang of ['de', 'en']) {
  const page = journalContext({ document: { documentElement: { lang } }, TRASH_COPY: { erasingSoon: '', erasesOn: () => '' } });
  const shell = path.join(crateDir, '..', 'solstone-core-convey-shell', 'assets', 'static');
  for (const file of ['journal_clock.js', 'date_format.js']) {
    vm.runInContext(fs.readFileSync(path.join(shell, file), 'utf8'), page, { filename: file });
  }
  page.window.JournalClock.seed({ tz: 'America/Denver', label: 'Denver' });
  const now = new Date('2026-10-21T04:00:00Z'); // still the 20th in Denver
  page.window.JournalClock.setNow(() => now.getTime());
  const from = html.indexOf('function trashEraseDate(');
  vm.runInContext(html.slice(from, html.indexOf('\n}\n', from) + 3), page);
  for (const [at, soon] of [['2026-10-21T05:00:00Z', true], ['2026-10-21T18:00:00Z', true], ['2026-10-22T18:00:00Z', false]]) {
    assert.strictEqual(page.trashEraseDate(at, now).soon, soon, `${lang} ${at}`);
  }
}

(async () => {
  // Error is never the empty line.
  cases += 1;
  answers['/app/settings/api/trash'] = new Error('down');
  assert.strictEqual(await api.loadTrash(), false);
  assert.strictEqual(byId.trashList.children[0].textContent, C.error);
  assert.strictEqual(byId.trashBar.hidden, true);
  assert.strictEqual(api.renderTrash({ not: 'a list' }), false);

  // Empty.
  cases += 1;
  answers['/app/settings/api/trash'] = { erase_after_days: 7, items: [] };
  await api.loadTrash();
  assert.strictEqual(byId.trashList.children[0].textContent, C.empty);
  assert.strictEqual(byId.trashBar.hidden, true);
  assert.strictEqual(byId.trashEraseAfterDays.value, '7');
  assert.strictEqual(byId.trashEraseAfterDays.__lastKnownValue, '7');
  assert.strictEqual(byId.trashEraseAfterDays.disabled, false);

  // Rows: a segment names its stream and size, a memory does neither.
  cases += 1;
  answers['/app/settings/api/trash'] = { erase_after_days: 7, items: [seg('a', { replaces: true }), mem('b')] };
  await api.loadTrash();
  assert.strictEqual(byId.trashBar.hidden, false);
  assert.strictEqual(byId.trashBarIdle.hidden, false);
  assert.strictEqual(byId.trashBarSome.hidden, true);
  const [segRow, memRow] = byId.trashList.children;
  assert.ok(segRow.textContent.includes('label:field'));
  assert.ok(segRow.textContent.includes('2 KB'));
  assert.ok(segRow.textContent.includes(C.returned));
  assert.ok(!memRow.textContent.includes('label:'));
  assert.ok(!memRow.textContent.includes(C.returned));

  // An import names its source, its own file name and the day it came in, then
  // its segments and size; its returned line is its own.
  cases += 1;
  answers['/app/settings/api/trash'] = { erase_after_days: 7, items: [imp('i', { replaces: true }), imp('j', { label: null, source: 'not-a-source', segments: 1 })] };
  await api.loadTrash();
  const [impRow, bareRow] = byId.trashList.children;
  const quals = (row) => row.all('removal-qual').map((node) => node.textContent);
  assert.strictEqual(impRow.all('removal-what')[0].textContent, api.TRASH_KIND_LABEL.import);
  assert.deepStrictEqual(quals(impRow), [api.REMOVAL_SOURCE.chatgpt, 'conversations.zip', api.removalImportedLabel('20261102')]);
  assert.ok(impRow.textContent.includes('12 segments'));
  assert.ok(impRow.textContent.includes('3.0 MB'));
  assert.ok(impRow.textContent.includes(C.returnedImport));
  assert.ok(!impRow.textContent.includes(C.returned));
  assert.deepStrictEqual(quals(bareRow), [api.removalImportedLabel('20261102')], 'no file name and an unknown source leave no empty qualifier');
  assert.ok(bareRow.textContent.includes('1 segment'));
  answers['/app/settings/api/trash'] = {
    erase_after_days: 7,
    items: [imp('g1', { source: 'garmin', label: 'ignored-file', days: ['20261101', '20261105'], imported_day: '20261106' })],
  };
  await api.loadTrash();
  const [garminRow] = byId.trashList.children;
  assert.deepStrictEqual(
    quals(garminRow),
    [api.REMOVAL_SOURCE.garmin, api.TRASH_COPY.bodySpan({ first: '20261101', last: '20261105' }), api.removalImportedLabel('20261106')],
    'a Garmin body sync run names Garmin and its day span instead of a filename',
  );
  assert.strictEqual(api.trashKindMessage('recover', [imp('i')], 1), 'recovered 1 import.');
  assert.strictEqual(api.trashKindMessage('recover', [imp('i'), imp('j')], 2), 'recovered 2 imports.');
  assert.strictEqual(api.trashKindMessage('recover', [imp('i'), seg('a')], 2), 'recovered 2 things.');
  assert.strictEqual(api.trashKindMessage('recover', [{ kind: 'workout' }], 1), 'recovered 1 workout.');
  answers['/app/settings/api/trash'] = { erase_after_days: 7, items: [seg('a', { replaces: false }), mem('b')] };
  await api.loadTrash();

  // The date: never in the past.
  cases += 1;
  const now = new Date('2026-11-08T00:00:00Z');
  assert.deepStrictEqual({ ...api.trashEraseDate('2026-11-07T00:00:00Z', now) }, { text: C.erasingSoon, soon: true });
  assert.strictEqual(api.trashEraseDate(LATER, now).soon, false);
  assert.ok(api.trashEraseDate(LATER, now).text.includes('20991115'));

  // Selection swaps the strip; select all means every row.
  cases += 1;
  byId.trashSelectAll.fire('change');
  assert.strictEqual(api.trashSelected.size, 2);
  assert.strictEqual(byId.trashBarSome.hidden, false);
  assert.strictEqual(byId.trashBarIdle.hidden, true);
  assert.ok(byId.trashCount.textContent.includes('2'));
  assert.strictEqual(document.activeElement, byId.trashRecoverBtn, 'select all moves focus to the reversible act');

  // Recover with no replacing items has no confirm, and sends the selected ids.
  cases += 1;
  answers['/app/settings/api/trash/recover'] = { done: ['a', 'b'], failed: [] };
  answers['/app/settings/api/trash'] = { erase_after_days: 7, items: [] };
  byId.trashRecoverBtn.fire('click');
  await flush();
  const recover = calls.find((call) => call.url === '/app/settings/api/trash/recover');
  assert.deepStrictEqual(JSON.parse(recover.options.body).ids, ['a', 'b']);
  assert.strictEqual(modal.open, undefined);
  assert.strictEqual(byId.trashResult.hidden, false);

  // Every trashed row exposes a direct recover button that acts on that item alone.
  cases += 1;
  answers['/app/settings/api/trash'] = { erase_after_days: 7, items: [seg('a', { replaces: false }), seg('r', { replaces: true })] };
  await api.loadTrash();
  calls.length = 0;
  const rowButtons = document.querySelectorAll('#trashList .trash-row-recover');
  assert.strictEqual(rowButtons.length, 2, 'each trashed row renders a direct recover button');
  answers['/app/settings/api/trash/recover'] = { done: ['a'], failed: [] };
  answers['/app/settings/api/trash'] = { erase_after_days: 7, items: [seg('r', { replaces: true })] };
  rowButtons[0].fire('click', { stopPropagation: () => {} });
  await flush();
  assert.deepStrictEqual(JSON.parse(calls.find((call) => call.url === '/app/settings/api/trash/recover').options.body).ids, ['a']);
  const replaceButtons = document.querySelectorAll('#trashList .trash-row-recover');
  assert.strictEqual(replaceButtons.length, 1);
  calls.length = 0;
  replaceButtons[0].fire('click', { stopPropagation: () => {} });
  assert.strictEqual(modal.open, true, 'row recover confirms when recovering would replace a live item');
  byId.trashConfirmCancel.fire('click');

  // Erase now always confirms, and only the confirm acts.
  cases += 1;
  answers['/app/settings/api/trash'] = { erase_after_days: 7, items: [seg('a')] };
  await api.loadTrash();
  byId.trashSelectAll.fire('change');
  calls.length = 0;
  byId.trashEraseBtn.fire('click');
  assert.strictEqual(modal.open, true);
  assert.strictEqual(calls.length, 0);
  byId.trashConfirmCancel.fire('click');
  assert.strictEqual(modal.open, false);
  assert.strictEqual(calls.length, 0);
  byId.trashEraseBtn.fire('click');
  answers['/app/settings/api/trash/erase'] = { done: ['a'], failed: [] };
  answers['/app/settings/api/trash'] = { erase_after_days: 7, items: [] };
  byId.trashConfirmErase.fire('click');
  await flush();
  assert.ok(calls.some((call) => call.url === '/app/settings/api/trash/erase'));

  // Empty confirms too, and posts the rows it confirmed.
  cases += 1;
  answers['/app/settings/api/trash'] = { erase_after_days: 7, items: [seg('a')] };
  await api.loadTrash();
  calls.length = 0;
  byId.trashEmptyBtn.fire('click');
  assert.strictEqual(modal.open, true);
  answers['/app/settings/api/trash/empty'] = { done: ['a'], failed: [] };
  byId.trashConfirmErase.fire('click');
  await flush();
  assert.deepStrictEqual(JSON.parse(calls.find((call) => call.url === '/app/settings/api/trash/empty').options.body), { ids: ['a'], backups: false }, 'empty names what was confirmed');

  // One act at a time: a held erase keeps its opener busy, never disabled,
  // the other acts are off without being busy, and no press starts another.
  cases += 1;
  answers['/app/settings/api/trash'] = { erase_after_days: 7, items: [seg('a'), seg('c')] };
  await api.loadTrash();
  byId.trashSelectAll.fire('change');
  calls.length = 0;
  let releaseErase = null;
  answers['/app/settings/api/trash/erase'] = () => new Promise((resolve) => { releaseErase = () => resolve({ done: ['a', 'c'], failed: [] }); });
  byId.trashEraseBtn.fire('click');
  await flush();
  byId.trashConfirmErase.fire('click');
  await flush();
  const attr = (el, name) => el.getAttribute(name);
  assert.ok(attr(byId.trashEraseBtn, 'aria-busy') === 'true' && attr(byId.trashEraseBtn, 'aria-disabled') === 'true', 'the pressed opener is busy');
  assert.ok(!byId.trashEraseBtn.disabled, 'and not disabled');
  assert.ok(attr(byId.trashRecoverBtn, 'aria-disabled') === 'true' && attr(byId.trashRecoverBtn, 'aria-busy') === null, 'recover is off, not busy');
  assert.ok(attr(byId.trashEmptyBtn, 'aria-disabled') === 'true' && attr(byId.trashEmptyBtn, 'aria-busy') === null, 'empty is off, not busy');
  byId.trashEraseBtn.fire('click');
  byId.trashEmptyBtn.fire('click');
  byId.trashRecoverBtn.fire('click');
  await flush();
  assert.strictEqual(modal.open, false, 'no second confirm opens while the erase is out');
  assert.ok(calls.filter((call) => call.url.startsWith('/app/settings/api/trash/')).length === 1, 'one act sent');
  answers['/app/settings/api/trash'] = { erase_after_days: 7, items: [] };
  releaseErase();
  await flush(); await flush();
  assert.ok(TRASH_OPENER_IDS.every((id) => attr(byId[id], 'aria-disabled') === null && attr(byId[id], 'aria-busy') === null), 'the answer clears them all');

  // Where an act lands: the row after the first one it took, else the one
  // before, else the heading; nothing taken, the result line.
  cases += 1;
  answers['/app/settings/api/trash'] = { erase_after_days: 7, items: [seg('a'), seg('c')] };
  await api.loadTrash();
  const landing = (act, chosen, order) => api.trashLandings(act, chosen.map((id) => ({ id })), order, true).map((el) => (el ? (el.dataset.trashId || el === byId.trashHeading && 'heading' || el === byId.trashResult && 'result' || el === byId.trashEmptyBtn && 'empty') : null)).join(' ');
  assert.strictEqual(landing('erase', ['b'], ['a', 'b', 'c']), 'c a heading', 'b gone: c next, a before');
  assert.strictEqual(landing('erase', ['x', 'b'], ['a', 'x', 'b', 'c']), 'c a heading', 'the first one taken decides, not the first chosen');
  assert.strictEqual(landing('recover', ['c', 'd'], ['a', 'c', 'd']), ' c heading', 'the last row taken: the one before it, a refused one included');
  assert.strictEqual(landing('erase', ['a'], ['a', 'c']), 'result heading', 'nothing taken: the result line');
  assert.strictEqual(landing('empty', [], ['a', 'c']), 'empty result heading', 'an empty that left rows: its button');
  const survivors = Array.from({ length: 1024 }, (_, i) => seg(String(i)));
  answers['/app/settings/api/trash'] = { erase_after_days: 7, items: survivors };
  await api.loadTrash();
  const order = survivors.map(row => row.id);
  order.splice(512, 0, 'taken');
  assert.strictEqual(landing('erase', ['taken'], order), '512 511 heading');
  answers['/app/settings/api/trash'] = { erase_after_days: 7, items: [] };
  await api.loadTrash();
  assert.strictEqual(landing('empty', [], ['a', 'c']), 'heading', 'an empty that took everything: the heading');
  assert.strictEqual(api.trashLandings('erase', [{ id: 'a' }], ['a'], false).map((el) => el.id).join(' '), 'trashResult trashHeading', 'no list drawn: the result line');

  // Confirm wording follows count and kind.
  cases += 1;
  const K = (act, items) => { const copy = api.trashConfirmCopy(act, items); return { title: copy.title, paragraphs: Array.from(copy.paragraphs) }; };
  // A segment's erase changes nothing more of what was made from it (that was
  // made again at its delete); a memory's line is its own.
  assert.deepStrictEqual(K('erase', [seg('a')]).paragraphs, [C.bodyOne, C.madeOne]);
  assert.deepStrictEqual(K('erase', [seg('a'), seg('c')]).paragraphs, [C.bodyMany, C.madeMany]);
  assert.deepStrictEqual(K('erase', [mem('b')]).paragraphs, [C.bodyOne, C.staysOne, C.agentOne]);
  assert.strictEqual(K('empty', [seg('a')]).title, C.confirmEmpty);
  // An import or a workout in the selection: summaries and entities.
  assert.deepStrictEqual(K('erase', [imp('i')]).paragraphs, [C.bodyOne, C.madeOne]);
  assert.deepStrictEqual(K('erase', [imp('i'), seg('a')]).paragraphs, [C.bodyMany, C.madeMany]);
  assert.deepStrictEqual(K('erase', [{ kind: 'workout' }, seg('a')]).paragraphs, [C.bodyMany, C.madeMany]);

  // Entities, facets, the voices wipe and a merge's files: each row tells
  // itself apart from its own record, and says what recovering does.
  const ent = (id, extra = {}) => ({ id, kind: 'entity', label: 'Dana Ruiz', entity_type: 'Person', facets: 3, same_name: false, trashed_at: '2026-11-09T10:00:00Z', erase_at: LATER, bytes: 10, ...extra });
  const fac = (id, extra = {}) => ({ id, kind: 'facet', label: 'work 2024', name: 'work-2024', replaces: false, trashed_at: '2026-11-09T10:00:00Z', erase_at: LATER, bytes: 10, ...extra });
  const wipe = (id) => ({ id, kind: 'speakers', files: 12, trashed_at: '2026-11-05T10:00:00Z', erase_at: LATER, bytes: 5 * 1000 * 1000 });
  const merge = (id, state, title) => ({ id, kind: 'facet_file', dest: 'work', dest_state: state, dest_title: title, files: 4, trashed_at: '2026-11-05T10:00:00Z', erase_at: LATER, bytes: 99 });
  const rowOf = (item) => { answers['/app/settings/api/trash'] = { erase_after_days: 7, items: [item] }; return api.loadTrash().then(() => byId.trashList.children[0]); };
  const lines = (row, cls) => row.all(cls).map((node) => node.textContent);
  {
    const row = await rowOf(ent('e1'));
    assert.strictEqual(row.all('removal-what')[0].textContent, api.TRASH_KIND_LABEL.entity);
    assert.deepStrictEqual(quals(row), ['Dana Ruiz', 'person'], 'an entity shows its name and its type, lowercased');
    assert.ok(row.textContent.includes('in 3 facets'));
    assert.deepStrictEqual(lines(row, 'trash-returned'), [], 'no other of its name: no line');
    assert.ok(!(await rowOf(ent('e0', { facets: 0 }))).textContent.includes('in 1 facet'), 'no facets: no count');
    assert.ok((await rowOf(ent('e2', { facets: ['a'] }))).textContent.includes('in 1 facet'));
    assert.deepStrictEqual(lines(await rowOf(ent('e3', { same_name: true })), 'trash-returned'), [C.entitySameName], 'another of its name: both will be there');
    const hidden = await rowOf(ent('e4', { hidden: true }));
    assert.deepStrictEqual(quals(hidden), ['Dana Ruiz', 'person', C.entityHidden], 'a hidden entity says so after its type');
    assert.deepStrictEqual(lines(hidden, 'trash-returned'), [C.entityHiddenBack], 'a hidden one comes back hidden');
    assert.deepStrictEqual(lines(await rowOf(ent('e5', { hidden: true, same_name: true })), 'trash-returned'), [C.entitySameName, C.entityHiddenBack], 'both lines, the same-name one first');
    assert.ok(!quals(row).includes(C.entityHidden), 'a visible one has no hidden mark');
  }
  {
    const row = await rowOf(fac('f1'));
    assert.strictEqual(row.all('removal-what')[0].textContent, api.TRASH_KIND_LABEL.facet);
    assert.deepStrictEqual(quals(row), ['work 2024'], 'a facet shows its title');
    assert.deepStrictEqual(lines(await rowOf(fac('f2', { replaces: true })), 'trash-returned'), [C.facetReplaces]);
  }
  {
    const row = await rowOf(wipe('w1'));
    assert.strictEqual(row.all('removal-what')[0].textContent, api.TRASH_KIND_LABEL.speakers);
    assert.deepStrictEqual(quals(row), [C.cleared({ day: '20261105' })], 'the wipe shows the day it was cleared');
    assert.ok(row.textContent.includes('5.0 MB'), 'and its size');
    assert.deepStrictEqual(lines(row, 'trash-returned'), [C.speakersReplaces, C.speakersKept], 'what recovering replaces, every time');
  }
  {
    const live = await rowOf(merge('m1', 'live', 'work'));
    assert.strictEqual(live.all('removal-what')[0].textContent, api.TRASH_KIND_LABEL.facet_file);
    assert.deepStrictEqual(quals(live), [C.mergedInto({ title: 'work' })]);
    assert.deepStrictEqual(lines(live, 'trash-returned'), [C.mergeLive({ title: 'work' })], 'a live destination: what recovering erases');
    const trashed = await rowOf(merge('m2', 'trashed', 'clients'));
    assert.deepStrictEqual(quals(trashed), [C.mergedInto({ title: 'clients' })]);
    assert.deepStrictEqual(lines(trashed, 'trash-returned'), [C.mergeTrashed({ title: 'clients' })], 'a destination in the trash: recover that first');
    const gone = await rowOf(merge('m3', 'gone', null));
    assert.deepStrictEqual(quals(gone), [], 'a gone destination has no qualifier');
    assert.deepStrictEqual(lines(gone, 'trash-returned'), [C.mergeGone]);
    const none = await rowOf(merge('m4', 'none', null));
    assert.strictEqual(none.all('removal-what')[0].textContent, api.TRASH_KIND_LABEL.facet_file_unfinished, 'no manifest: its own kind words');
    assert.deepStrictEqual(quals(none), []);
    assert.deepStrictEqual(lines(none, 'trash-returned'), [C.mergeNoManifest]);
    const tricky = await rowOf(merge('m5', 'live', "a$&b"));
    assert.ok(lines(tricky, 'trash-returned')[0].includes('a$&b'), 'a title is filled in as it is');
  }
  assert.strictEqual(api.trashKindMessage('recover', [ent('a')], 1), 'recovered 1 entity.');
  assert.strictEqual(api.trashKindMessage('recover', [ent('a'), ent('b')], 2), 'recovered 2 entities.');
  assert.strictEqual(api.trashKindMessage('recover', [fac('a'), fac('b')], 2), 'recovered 2 facets.');
  assert.strictEqual(api.trashKindMessage('recover', [wipe('a')], 1), 'recovered 1 thing.');
  assert.strictEqual(api.trashKindMessage('recover', [ent('a'), fac('b')], 2), 'recovered 2 things.');

  // Rows that stopped part way lead the list, with no box, and nothing counts them.
  cases += 1;
  answers['/app/settings/api/trash'] = { erase_after_days: 7, items: [seg('a')], stopped: [{ ...ent('s1'), state: 'detaching' }, { ...fac('s2'), state: 'attaching' }, { ...seg('s3'), state: 'erasing' }] };
  await api.loadTrash();
  {
    const [first, second, third] = byId.trashList.children;
    assert.strictEqual(byId.trashList.children.length, 3, 'a stopped erase is not listed');
    assert.strictEqual(first.className, 'trash-row trash-row--stopped');
    assert.strictEqual(first.children[0].className, 'trash-row-gap', 'a spacer holds the column');
    assert.strictEqual(lines(first, 'trash-stopped')[0], C.stopped.detaching);
    assert.strictEqual(lines(second, 'trash-stopped')[0], C.stopped.attaching);
    assert.ok(!first.textContent.includes(C.erasesOn([['when', 'date'], ['erase_day', '']])), 'the sentence stands in place of the date');
    assert.strictEqual(third.children[0].tag, 'input');
    byId.trashSelectAll.fire('change');
    assert.deepStrictEqual([...api.trashSelected], ['a'], 'select all leaves stopped rows out');
  }
  answers['/app/settings/api/trash'] = { erase_after_days: 7, items: [], stopped: [{ ...ent('s1'), state: 'attaching' }] };
  await api.loadTrash();
  assert.ok(!byId.trashList.children.some((row) => row.className === 'log-empty'), 'only stopped rows: the trash is not empty');
  assert.strictEqual(byId.trashBar.hidden, true, 'and there is nothing to act on');

  // A refused recover: the row says why, from the code and what it names.
  cases += 1;
  {
    const items = [ent('p1'), ent('p2'), wipe('w1'), fac('f1'), ent('p3'), merge('m1', 'gone', null), fac('f9')];
    answers['/app/settings/api/trash'] = { erase_after_days: 7, items };
    await api.loadTrash();
    byId.trashSelectAll.fire('change');
    answers['/app/settings/api/trash/recover'] = { done: [], failed: [
      { id: 'p1', reason: 'waits_facets', detail: { code: 'waits_facets', title: 'clients', others: 0 } },
      { id: 'p2', reason: 'waits_facets', detail: { code: 'waits_facets', title: 'clients', others: 2 } },
      { id: 'w1', reason: 'waits_wipe', detail: { code: 'waits_wipe', segments: 3, imports: 0, people: 2, name: 'Ada' } },
      { id: 'f1', reason: 'name_redirected', detail: { code: 'name_redirected' } },
      { id: 'p3', reason: 'taken', detail: { code: 'taken' } },
      { id: 'm1', reason: 'merge_dest_missing', detail: { code: 'merge_dest_missing' } },
      { id: 'f9', reason: 'something the page has no words for' },
    ] };
    byId.trashRecoverBtn.fire('click');
    await flush();
    const N = C.notes;
    const note = (id) => lines(byId.trashList.children[items.findIndex((item) => item.id === id)], 'trash-row-note');
    assert.deepStrictEqual(note('p1'), [N.waitsFacetNone({ title: 'clients' })]);
    assert.deepStrictEqual(note('p2'), [N.waitsFacetMany({ title: 'clients', n: 2 })], 'the count is the rest');
    assert.deepStrictEqual(note('w1'), [`${counted('trash.refusal.segments.count', 'segments', 3)} ${N.waitsPersonOne({ name: 'Ada' })}`]);
    assert.deepStrictEqual(note('f1'), [N.redirected]);
    assert.deepStrictEqual(note('p3'), [N.taken]);
    assert.deepStrictEqual(note('m1'), [], "a merge's row already says why");
    assert.deepStrictEqual(note('f9'), [], 'an unknown code adds no note');
    assert.ok(!JSON.stringify(byId.trashList).includes('has no words'), 'no server reason shows');
    assert.strictEqual(byId.trashResult.textContent, C.recoverFailedMany, 'something here could change: try again');
    answers['/app/settings/api/trash/recover'] = { done: [], failed: [{ id: 'p3', reason: 'taken' }, { id: 'f1', reason: 'name_redirected' }] };
    byId.trashSelectAll.fire('change');
    byId.trashRecoverBtn.fire('click');
    await flush();
    assert.strictEqual(byId.trashResult.textContent, C.recoverStuckMany, 'nothing here can change: no try again');
    assert.deepStrictEqual(note('p1'), [], 'notes are from the last act only');
  }
  {
    const N = C.notes;
    const wipeNote = (detail) => api.trashRowNote({ reason: 'waits_wipe', detail });
    assert.strictEqual(wipeNote({ segments: 1, imports: 0, people: 0 }), counted('trash.refusal.segments.count', 'segments', 1));
    assert.strictEqual(wipeNote({ segments: 0, imports: 1, people: 0 }), counted('trash.refusal.imports.count', 'imports', 1));
    assert.strictEqual(wipeNote({ segments: 0, imports: 2, people: 0 }), counted('trash.refusal.imports.count', 'imports', 2));
    assert.strictEqual(wipeNote({ segments: 2, imports: 1, people: 0 }), N.waitsBoth);
    assert.strictEqual(wipeNote({ segments: 0, imports: 0, people: 1, name: 'Bo' }), N.waitsPersonNone({ name: 'Bo' }));
    assert.strictEqual(wipeNote({ segments: 0, imports: 0, people: 4, name: 'Bo' }), N.waitsPersonMany({ name: 'Bo', n: 3 }));
    assert.strictEqual(api.trashRowNote({ reason: 'busy' }), N.busy);
    assert.strictEqual(api.trashRowNote({ reason: 'waits_dest', detail: { title: 'work' } }), null);
    assert.strictEqual(api.trashRowNote({ reason: 'waits_facets', detail: {} }), null, 'nothing to name: no note');
  }

  // Originals released from a segment: named by what was released, read as
  // their segment's row, and say what recovering does by where it stands.
  cases += 1;
  {
    const orig = (id, extra = {}) => ({ id, kind: 'originals', day: '20261110', stream: 'desk', segment: '070000_300', modalities: ['audio', 'screen'], segment_state: 'live', trashed_at: '2026-11-10T10:00:00Z', erase_at: LATER, bytes: 5 * 1000 * 1000, surface: 'home', ...extra });
    const L = api.TRASH_KIND_LABEL;
    const both = await rowOf(orig('o1'));
    assert.strictEqual(both.all('removal-what')[0].textContent, L.originals);
    assert.deepStrictEqual(quals(both), ['20261110', 'time:070000_300', 'label:desk'], 'its day, time range and stream, as a segment row');
    assert.ok(both.textContent.includes('5.0 MB'), 'and its size');
    assert.deepStrictEqual(lines(both, 'trash-returned'), [C.originalsLive], 'a live segment: what recovering does');
    assert.strictEqual((await rowOf(orig('o2', { modalities: ['audio'] }))).all('removal-what')[0].textContent, L.originals_audio);
    assert.strictEqual((await rowOf(orig('o3', { modalities: ['screen'] }))).all('removal-what')[0].textContent, L.originals_screen);
    const paper = await rowOf(orig('o8', { modalities: ['document'] }));
    assert.strictEqual(paper.all('removal-what')[0].textContent, 'original document');
    assert.deepStrictEqual(lines(paper, 'trash-returned'), [], 'retention never marks a document');
    assert.deepStrictEqual(lines(await rowOf(orig('o9', { modalities: ['audio', 'document'] })), 'trash-returned'), [C.originalsLive]);
    assert.strictEqual((await rowOf(orig('o4', { modalities: undefined }))).all('removal-what')[0].textContent, L.originals, 'not given: both');
    assert.deepStrictEqual(lines(await rowOf(orig('o5', { segment_state: 'trashed' })), 'trash-returned'), [C.originalsSegmentTrashed]);
    assert.deepStrictEqual(lines(await rowOf(orig('o6', { segment_state: 'gone' })), 'trash-returned'), [C.originalsSegmentGone]);
    assert.deepStrictEqual(lines(await rowOf(orig('o7', { segment_state: undefined })), 'trash-returned'), [], 'no state: no line');
    assert.strictEqual(api.trashKindMessage('recover', [orig('a')], 1), 'recovered 1 thing.');
    assert.strictEqual(api.trashKindMessage('recover', [orig('a'), orig('b')], 2), 'recovered 2 things.');

    // A stopped one reads as part 2a's stopped rows.
    answers['/app/settings/api/trash'] = { erase_after_days: 7, items: [], stopped: [{ ...orig('s1', { modalities: ['screen'] }), state: 'detaching' }] };
    await api.loadTrash();
    const stoppedRow = byId.trashList.children[0];
    assert.strictEqual(stoppedRow.className, 'trash-row trash-row--stopped');
    assert.strictEqual(stoppedRow.all('removal-what')[0].textContent, L.originals_screen);
    assert.deepStrictEqual(lines(stoppedRow, 'trash-stopped'), [C.stopped.detaching]);
    assert.deepStrictEqual(lines(stoppedRow, 'trash-returned'), []);

    // A recover its segment refuses: the row that already says why takes no note,
    // one whose view didn't carry the state does, and trying again won't help.
    const items = [orig('r1', { segment_state: 'trashed' }), orig('r2', { segment_state: undefined }), orig('r3', { segment_state: 'gone' })];
    answers['/app/settings/api/trash'] = { erase_after_days: 7, items };
    await api.loadTrash();
    byId.trashSelectAll.fire('change');
    answers['/app/settings/api/trash/recover'] = { done: [], failed: [
      { id: 'r1', reason: 'recording_in_trash', detail: { code: 'recording_in_trash' } },
      { id: 'r2', reason: 'recording_in_trash', detail: { code: 'recording_in_trash' } },
      { id: 'r3', reason: 'segment_gone', detail: { code: 'segment_gone' } },
    ] };
    byId.trashRecoverBtn.fire('click');
    await flush();
    const note = (id) => lines(byId.trashList.children[items.findIndex((item) => item.id === id)], 'trash-row-note');
    assert.deepStrictEqual(note('r1'), [], 'its line already says its segment is in the trash');
    assert.deepStrictEqual(note('r2'), [C.notes.recordingInTrash]);
    assert.deepStrictEqual(note('r3'), [], 'a gone segment is said by the row');
    assert.strictEqual(byId.trashResult.textContent, C.recoverStuckMany, 'no try again');

    // The erase confirm adds what stays when an originals item is picked.
    assert.deepStrictEqual(K('erase', [orig('a')]).paragraphs, [C.bodyOne, C.originalsStaysOne]);
    assert.deepStrictEqual(K('erase', [orig('a'), orig('b')]).paragraphs, [C.bodyMany, C.originalsStaysMany]);
    assert.deepStrictEqual(K('erase', [orig('a'), seg('b')]).paragraphs, [C.bodyMany, C.madeMany, C.originalsStaysMany], 'after the line the other kinds take');
    assert.deepStrictEqual(K('erase', [orig('a'), ent('b')]).paragraphs, [C.bodyMany, C.mentionsMany, C.originalsStaysMany]);
  }

  // Erasing a recording says what happens to its originals waiting in the trash,
  // once the journal has said, and nothing is erased before that.
  cases += 1;
  {
    const O = window.EraseOriginals.COPY;
    const close = () => byId.trashConfirmCancel.fire('click');
    const body = () => byId.trashConfirmBody.children
      .flatMap((part) => (part.className === 'erase-originals' ? part.children : [part])).map((part) => part.textContent);
    const erase = byId.trashConfirmErase;
    const held = [];
    originalsAnswer = () => new Promise((resolve, reject) => { held.push({ resolve, reject }); });
    const answer = async (at, reply) => { if (reply instanceof Error) held[at].reject(reply); else held[at].resolve(reply); await flush(); await flush(); };
    const open = async (items) => {
      answers['/app/settings/api/trash'] = { erase_after_days: 7, items };
      await api.loadTrash();
      byId.trashSelectAll.fire('change');
      held.length = originalsAsked.length = calls.length = 0;
      byId.trashEraseBtn.fire('click');
      await flush();
    };
    const entity = { id: 'e', kind: 'entity', name: 'e', erase_at: LATER, bytes: 1, replaces: false };
    for (const [items, one, rest] of [[[seg('a')], true, [C.madeOne]], [[seg('a'), imp('i')], false, [C.madeMany]]]) {
      for (const [goes, stays] of [[false, false], [true, false], [false, true], [true, true]]) {
        await open(items);
        const first = one ? C.bodyOne : C.bodyMany;
        assert.deepStrictEqual(body(), [first, O.checking, ...rest]);
        assert.ok(erase.disabled && !byId.trashConfirmCancel.disabled, 'erase now waits, and cancel does not');
        const seen = focusables;
        await answer(0, { goes, stays });
        assert.deepStrictEqual(body(), [first, ...(goes ? [one ? O.goesOne : O.goesMany] : []), ...(stays ? [O.stays] : []), ...rest]);
        assert.ok(!erase.disabled && focusables > seen, 'the button can be reached again');
        answers['/app/settings/api/trash/erase'] = { done: items.map((item) => item.id), failed: [] };
        erase.fire('click');
        await flush();
        const sent = JSON.parse(calls.find((call) => call.url === '/app/settings/api/trash/erase').options.body);
        assert.deepStrictEqual(originalsAsked, [{ ids: sent.ids }], 'asked once, of what is sent');
        await flush();
      }
    }

    // No answer: still off, with another try and a way out.
    await open([seg('a')]);
    for (const [turn, reply] of [new Error('down'), {}].entries()) {
      await answer(turn, reply);
      const again = byId.trashConfirmBody.children[1].children[0];
      assert.strictEqual(again.className, 'surface-state-retry');
      assert.ok(erase.disabled && !byId.trashConfirmCancel.disabled);
      again.fire('click');
      await flush();
      assert.deepStrictEqual(body(), [C.bodyOne, O.checking, C.madeOne]);
    }
    await answer(2, { goes: false, stays: true });
    assert.deepStrictEqual(body(), [C.bodyOne, O.stays, C.madeOne]);
    assert.ok(!erase.disabled);
    close();

    // An answer is only for the confirm that asked, whichever comes first.
    await open([seg('a')]);
    const [earlier] = held;
    assert.ok(!originalsSignal.aborted);
    close();
    assert.ok(originalsSignal.aborted, 'closing it gives up the question');
    await open([seg('a'), seg('b')]);
    earlier.resolve({ goes: true, stays: true });
    await flush(); await flush();
    assert.deepStrictEqual(body(), [C.bodyMany, O.checking, C.madeMany]);
    assert.ok(erase.disabled);
    await answer(0, { goes: false, stays: false });
    assert.ok(!erase.disabled);
    close();

    // Nothing else asks, even after one that is still waiting.
    for (const items of [[mem('m')], [entity], [{ ...seg('o'), kind: 'originals', files: ['audio.flac'] }]]) {
      await open([seg('a')]);
      close();
      await open(items);
      assert.deepStrictEqual(originalsAsked, [], items[0].kind);
      assert.ok(!erase.disabled, items[0].kind);
      close();
    }
    for (const opener of [byId.trashEmptyBtn, byId.trashRecoverBtn]) {
      await open([seg('a', { replaces: true, trashed_at: '2026-11-03T10:00:00Z' })]);
      close();
      originalsAsked.length = 0;
      opener.fire('click');
      await flush();
      assert.strictEqual(modal.open, true);
      assert.deepStrictEqual(originalsAsked, []);
      assert.ok(!erase.disabled);
      close();
    }

    // Ticked, the backups choice says it covers a damaged original's copies.
    vm.runInContext(shellPiece('window.BackupErase = {', '\n};\n'), sandbox);
    for (const setting of [true, false]) {
      answers['/app/settings/api/trash/backups'] = { set_up: true, available: true, paused: false, setting };
      window.BackupErase.forget();
      for (const early of [true, false]) {
        await open([seg('a')]);
        if (early) await answer(0, { goes: true, stays: true });
        await flush(); await flush();
        const [row] = byId.trashConfirmChoice.children;
        const { box, warning } = row._backupErase;
        box.checked = !setting;
        box.fire('change');
        if (!early) await answer(0, { goes: true, stays: true });
        assert.strictEqual(byId.trashConfirmChoice.children[0], row);
        assert.strictEqual(warning.textContent, setting ? '' : O.backups);
        box.checked = setting;
        box.fire('change');
        assert.strictEqual(warning.textContent, setting ? O.backups : '');
        close();
      }
      await open([seg('a')]);
      await answer(0, { goes: true, stays: false });
      await flush();
      assert.strictEqual(byId.trashConfirmChoice.children[0]._backupErase.warning.textContent, '');
      close();
    }
    delete window.BackupErase;
    delete answers['/app/settings/api/trash/backups'];
    originalsAnswer = () => ({ goes: false, stays: false });
  }

  // A segment its import's file still holds: the row says where that import is,
  // a refused recover's note is only for a row that doesn't, and erasing the
  // import says its waiting segments go too.
  cases += 1;
  {
    const own = (id, state, extra = {}) => seg(id, { import: { id: '20261110_090000', label: 'standup.m4a', state }, ...extra });
    assert.deepStrictEqual(lines(await rowOf(own('i1', 'trashed')), 'trash-returned'), [C.importTrashedLabel({ label: 'standup.m4a' })]);
    assert.deepStrictEqual(lines(await rowOf(own('i2', 'trashed', { import: { id: 'x', label: null, state: 'trashed' } })), 'trash-returned'), [C.importTrashed]);
    assert.deepStrictEqual(lines(await rowOf(own('i3', 'gone')), 'trash-returned'), [C.importGone]);
    assert.deepStrictEqual(lines(await rowOf(own('i4', 'live')), 'trash-returned'), [], 'its import is in the journal: nothing new');
    const items = [own('r1', 'trashed'), seg('r2'), own('r3', 'gone')];
    answers['/app/settings/api/trash'] = { erase_after_days: 7, items };
    await api.loadTrash();
    byId.trashSelectAll.fire('change');
    answers['/app/settings/api/trash/recover'] = { done: [], failed: [
      { id: 'r1', reason: 'import_in_trash', detail: { code: 'import_in_trash' } },
      { id: 'r2', reason: 'import_in_trash', detail: { code: 'import_in_trash' } },
      { id: 'r3', reason: 'import_gone', detail: { code: 'import_gone' } },
    ] };
    byId.trashRecoverBtn.fire('click');
    await flush();
    const note = (id) => lines(byId.trashList.children[items.findIndex((item) => item.id === id)], 'trash-row-note');
    assert.deepStrictEqual(note('r1'), [], 'its line already says its import is in the trash');
    assert.deepStrictEqual(note('r2'), [C.notes.importInTrash]);
    assert.deepStrictEqual(note('r3'), [], 'a gone import is said by the row');
    assert.strictEqual(byId.trashResult.textContent, C.recoverStuckMany, 'no try again');
    const upload = { id: 'u1', kind: 'import', source: 'audio', import_id: '20261110_090000', label: 'standup.m4a', imported_day: '20261110', segments: 1, days: ['20261110', '20261110'], trashed_at: '2026-11-10T10:00:00Z', erase_at: LATER, bytes: 1024, surface: 'transcripts', takes: 2 };
    answers['/app/settings/api/trash'] = { erase_after_days: 7, items: [upload, own('w1', 'trashed'), own('w2', 'trashed')] };
    await api.loadTrash();
    assert.ok(K('erase', [upload]).paragraphs.includes(C.waitingOwnOneMany({ w: 2 })));
    assert.ok(!K('erase', [upload, own('w1', 'trashed')]).paragraphs.includes(C.waitingOwnOneMany({ w: 2 })), 'a picked segment is listed already');
    assert.ok(K('erase', [upload, own('w1', 'trashed')]).paragraphs.includes(C.waitingOwnOneOne()));
  }

  // A facet recovered over another of its name confirms first; nothing else does.
  cases += 1;
  {
    answers['/app/settings/api/trash'] = { erase_after_days: 7, items: [fac('f1', { replaces: true }), ent('e1'), fac('f2')] };
    await api.loadTrash();
    calls.length = 0;
    byId.trashList.children[0].children[0].checked = true;
    byId.trashList.children[0].children[0].fire('change');
    byId.trashRecoverBtn.fire('click');
    assert.strictEqual(modal.open, true, 'the replace confirm opens');
    assert.strictEqual(calls.length, 0, 'nothing is recovered before the confirm');
    assert.strictEqual(byId.trashConfirmHeading.textContent, C.replaceTitle);
    assert.deepStrictEqual(byId.trashConfirmBody.children.map((p) => p.textContent), [C.replaceOne]);
    assert.strictEqual(byId.trashConfirmErase.textContent, C.replaceConfirm);
    byId.trashConfirmCancel.fire('click');
    assert.strictEqual(calls.length, 0);
    const K2 = (items) => Array.from(api.trashConfirmCopy('replace', items).paragraphs);
    assert.deepStrictEqual(K2([fac('a', { replaces: true }), ent('b')]), [C.replaceSomeOne]);
    assert.deepStrictEqual(K2([fac('a', { replaces: true }), fac('b', { replaces: true })]), [C.replaceSomeMany({ k: 2 })]);
    // A facet and something else: a line for each, and the second counts no facet
    // and nothing that comes back beside what is there.
    const facets = [fac('a', { replaces: true }), fac('b', { replaces: true })];
    const others = [seg('c', { replaces: true }), imp('d', { replaces: true })];
    assert.deepStrictEqual(K2([facets[0], others[0]]), [C.replaceSomeOne, C.replaceItemBodyMany({ k: 1 })]);
    assert.deepStrictEqual(K2([others[1], ...facets, seg('e'), others[0], ent('g')]), [C.replaceSomeMany({ k: 2 }), C.replaceItemBodyMany({ k: 2 })]);
    assert.deepStrictEqual(K2([fac('f'), ...others]), [C.replaceItemBodyMany({ k: 2 })], 'a facet that replaces nothing adds no line');
    const both = api.trashConfirmCopy('replace', [facets[0], others[0]]);
    assert.deepStrictEqual([both.title, both.confirm, both.cancel], [C.replaceTitle, C.replaceConfirm, C.replaceKeepNewer]);
    assert.strictEqual(api.trashConfirmCopy('replace', [facets[0], ent('g')]).cancel, C.cancel);
    byId.trashSelectAll.fire('change');
    byId.trashRecoverBtn.fire('click');
    answers['/app/settings/api/trash/recover'] = { done: ['f1', 'e1', 'f2'], failed: [] };
    answers['/app/settings/api/trash'] = { erase_after_days: 7, items: [] };
    byId.trashConfirmErase.fire('click');
    await flush();
    const recover = calls.find((call) => call.url === '/app/settings/api/trash/recover');
    assert.deepStrictEqual(JSON.parse(recover.options.body).ids, ['f1', 'e1', 'f2'], 'the confirm recovers');
    answers['/app/settings/api/trash'] = { erase_after_days: 7, items: [ent('e1'), ent('e2', { same_name: true })] };
    await api.loadTrash();
    byId.trashSelectAll.fire('change');
    modal.open = false;
    answers['/app/settings/api/trash/recover'] = { done: ['e1', 'e2'], failed: [] };
    byId.trashRecoverBtn.fire('click');
    assert.strictEqual(modal.open, false, 'people keep both, so no confirm');
    await flush();
    answers['/app/settings/api/trash'] = { erase_after_days: 7, items: [seg('a')] };
    await api.loadTrash();
    byId.trashSelectAll.fire('change');
    byId.trashEraseBtn.fire('click');
    assert.strictEqual(byId.trashConfirmErase.textContent, C.eraseNow, 'the erase confirm keeps its own button');
    byId.trashConfirmCancel.fire('click');

    // Non-facet items with replaces: true also confirm before overwriting the live copy.
    answers['/app/settings/api/trash'] = { erase_after_days: 7, items: [seg('s1', { replaces: true, trashed_at: '2026-11-03T10:00:00Z' }), mem('m1')] };
    await api.loadTrash();
    calls.length = 0;
    byId.trashList.children[0].children[0].checked = true;
    byId.trashList.children[0].children[0].fire('change');
    assert.strictEqual(byId.trashRecoverBtn.textContent, C.replaceConfirm, 'colliding selection labels action recover and replace');
    byId.trashRecoverBtn.fire('click');
    assert.strictEqual(modal.open, true, 'non-facet replacing segment opens the replace confirm');
    assert.strictEqual(calls.length, 0, 'nothing is recovered before confirm');
    assert.strictEqual(byId.trashConfirmHeading.textContent, C.replaceItemTitleOne);
    assert.deepStrictEqual(K('replace', [seg('s1', { replaces: true, trashed_at: '2026-11-03T10:00:00Z' })]).paragraphs, [C.replaceItemBodyDated({ day: 'full:20261103' })], 'the dialog gives the whole date, never "yesterday" or a bare weekday');
    assert.strictEqual(byId.trashConfirmCancel.textContent, C.replaceKeepNewer);
    assert.strictEqual(byId.trashConfirmErase.textContent, C.replaceConfirm);
    byId.trashConfirmCancel.fire('click');
    assert.strictEqual(calls.length, 0);
  }

  // The erase confirm's what-stays lines follow what's picked.
  cases += 1;
  assert.deepStrictEqual(K('erase', [ent('a')]).paragraphs, [C.bodyOne, C.mentionsOne]);
  assert.deepStrictEqual(K('erase', [fac('a')]).paragraphs, [C.bodyOne, C.mentionsOne, C.sortedOne]);
  assert.deepStrictEqual(K('erase', [fac('a'), seg('b')]).paragraphs, [C.bodyMany, C.mentionsMany, C.sortedMany]);
  assert.deepStrictEqual(K('erase', [ent('a'), imp('b')]).paragraphs, [C.bodyMany, C.mentionsMany], 'an entity or facet picked takes the mentions line');
  assert.deepStrictEqual(K('erase', [wipe('a')]).paragraphs, [C.bodyOne], 'the wipe alone adds none');
  assert.deepStrictEqual(K('erase', [wipe('a'), merge('b', 'live', 'w')]).paragraphs, [C.bodyMany], "nor with a merge's files");
  assert.deepStrictEqual(K('erase', [wipe('a'), seg('b')]).paragraphs, [C.bodyMany, C.madeMany]);
  assert.deepStrictEqual(K('empty', [ent('a'), seg('b')]).paragraphs.slice(1), [C.mentionsMany]);

  // Results: what the answer says, checked against the reloaded list.
  cases += 1;
  const items = [seg('a'), seg('c')];
  const line = (act, answer, listed) => api.trashResultLine(act, items, answer, listed);
  const failA = { id: 'a', reason: 'busy' };
  assert.ok(line('recover', { done: ['a', 'c'], failed: [] }, new Set()).length > 0);
  assert.strictEqual(line('recover', { done: ['c'], failed: [failA] }, new Set(['a'])), C.partialRecoverOne({ done: 1, n: 2 }));
  assert.strictEqual(line('erase', { done: [], failed: [failA] }, new Set(['a'])), C.eraseFailedOne);
  assert.strictEqual(line('recover', { done: [], failed: [failA, { id: 'c' }] }, new Set(['a', 'c'])), C.recoverFailedMany);
  assert.strictEqual(line('empty', { done: [], failed: [failA] }, new Set(['a'])), C.emptyFailed);
  // A failed id no longer listed isn't "still in the trash", and no server reason shows.
  cases += 1;
  assert.strictEqual(line('erase', { done: [], failed: [failA] }, new Set()), C.goneOne());
  assert.strictEqual(line('erase', { done: [], failed: [failA, { id: 'c' }] }, new Set()), C.goneMany());
  assert.strictEqual(line('recover', { done: ['c'], failed: [failA] }, new Set()), `recovered 1 segment. ${C.goneMoreOne()}`);
  // No answer and no list: nothing is claimed.
  cases += 1;
  assert.strictEqual(line('erase', null, null), '');
  assert.strictEqual(line('erase', { done: [], failed: [failA] }, null), '');

  // The setting: out of range shows the error and saves nothing.
  cases += 1;
  const input = byId.trashEraseAfterDays;
  for (const bad of ['0', '31', '1.5', 'x', '']) {
    input.value = bad;
    api.saveTrashDays(input);
  }
  assert.strictEqual(saves.length, 0);
  assert.strictEqual(statuses.length, 5);
  assert.ok(statuses.every((status) => status.type === 'error' && status.message === C.range));
  input.value = '30';
  api.saveTrashDays(input);
  assert.deepStrictEqual(saves[0], { section: 'trash', key: 'erase_after_days', value: 30 });
  // The same number saves again: a failed save can be retried.
  cases += 1;
  api.saveTrashDays(input);
  assert.strictEqual(saves.length, 2);

  // History rows read by event; a timer erase reads as its own line.
  cases += 1;
  const rows = journalContext({
    document,
    window: { JournalFormat: { day: (key) => `d${key}`, entityType: (type) => String(type || '').toLowerCase() } },
  });
  vm.runInContext(`${history}
    this.removalHow = removalHow; this.removalWhat = removalWhat;
    this.removalGroupWhat = removalGroupWhat; this.REMOVAL_SOURCE = REMOVAL_SOURCE;`, rows);
  const web = { surface: 'web', page: 'settings' };
  assert.strictEqual(rows.removalHow({ ...web, event: 'trashed' }), 'moved to the trash in settings');
  assert.strictEqual(rows.removalHow({ surface: 'cli', event: 'recovered' }), 'recovered from the command line');
  assert.notStrictEqual(rows.removalHow({ surface: 'policy', policy: 'trash', event: 'erased' }), rows.removalHow({ ...web, event: 'erased' }));
  assert.strictEqual(rows.removalHow({ ...web, event: 'removed', action: 'segment_delete' }), 'deleted in settings');
  assert.strictEqual(rows.removalHow({ ...web, event: 'recovered' }, { erasing: true, except: true }),
    'recovered in settings, erasing what was in the way, except notes in facets no longer in your journal');

  // An import's line keeps its source and arrival day without its file name.
  cases += 1;
  const historyLine = (unit) => {
    const node = rows.removalWhat(unit);
    return { what: node.all('removal-what').map((n) => n.textContent), quals: node.all('removal-qual').map((n) => n.textContent) };
  };
  const importLine = historyLine({ kind: 'import', source: 'chatgpt', id: '20261102_161200', file: 'secret.zip' });
  assert.deepStrictEqual(importLine.what, ['import']);
  assert.strictEqual(importLine.quals.length, 2);
  assert.strictEqual(importLine.quals[0], rows.REMOVAL_SOURCE.chatgpt);
  assert.ok(importLine.quals[1].includes('d20261102'));
  assert.ok(!JSON.stringify(importLine).includes('secret'), 'the history keeps nothing that was in it');
  assert.ok(historyLine({ kind: 'import', source: '', id: '20261102_161200' }).quals.length === 1, 'a source-less import shows no empty qualifier');
  assert.ok(historyLine({ kind: 'import', source: 'toString', id: 'bad' }).quals.length === 0);
  const workoutLine = historyLine({ kind: 'workout', source: 'strava', id: 'w1' });
  assert.deepStrictEqual(workoutLine.what, ['workout']);
  assert.deepStrictEqual(workoutLine.quals, [rows.REMOVAL_SOURCE.strava], 'without its day a workout reads as its kind and source');
  assert.deepStrictEqual(historyLine({ kind: 'workout', source: 'strava', day: '20261108' }).quals, ['d20261108', rows.REMOVAL_SOURCE.strava]);
  const group = rows.removalGroupWhat({ units: [{ unit: { kind: 'import', source: 'chatgpt', id: '20261102_161200' } }, { unit: { kind: 'import', source: 'document', id: '20261101_094000' } }] });
  assert.ok(group.all('removal-what')[0].textContent.endsWith('imports'), 'a group of imports keeps the plural kind');

  // Originals released from a segment read as original media with the day and
  // time range, and a group counts segments, not files. Older rows keep theirs.
  cases += 1;
  {
    const unit = { kind: 'originals', day: '20261110', stream: 'desk', segment: '070000_300', files: ['070000_300.flac', 'screen.webm'] };
    const one = historyLine(unit);
    assert.deepStrictEqual(one.what, ['original media']);
    assert.strictEqual(one.quals.length, 2);
    assert.strictEqual(one.quals[0], 'd20261110');
    assert.ok(!JSON.stringify(one).includes('.flac') && !JSON.stringify(one).includes('desk'), 'no file name and no stream');
    const group = rows.removalGroupWhat({ units: [{ unit }, { unit: { ...unit, segment: '080000_300' } }, { unit: { ...unit, segment: '090000_300' } }] });
    assert.deepStrictEqual(group.all('removal-what').map((n) => n.textContent), ['original media from 3 segments']);
    assert.deepStrictEqual(group.all('removal-qual').map((n) => n.textContent), ['d20261110'], 'the day they share');
    const old = historyLine({ kind: 'original', file: '120000_300.m4a', day: '20261105', segment: '120000_300' });
    assert.deepStrictEqual(old.what, ['original media']);
    assert.strictEqual(old.quals[0], '120000_300.m4a', 'an older row keeps its file name');
    const oldGroup = rows.removalGroupWhat({ units: [{ unit: { kind: 'original', day: '20261105' } }, { unit: { kind: 'original', day: '20261105' } }] });
    assert.ok(oldGroup.all('removal-what')[0].textContent.endsWith('originals'), 'an older group keeps its count and plural');

    // A document isn't media, alone or with others. Beside a recording, neither is named.
    const pdf = { ...unit, files: ['original.pdf'], modalities: ['document'] };
    const paper = historyLine(pdf);
    assert.deepStrictEqual(paper, { what: ['original document'], quals: one.quals });
    const whatOf = (...units) => rows.removalGroupWhat({ units: units.map((each) => ({ unit: each })) }).all('removal-what').map((n) => n.textContent);
    assert.deepStrictEqual(whatOf(pdf, { ...pdf, segment: '080000_300' }), ['original documents from 2 segments']);
    assert.deepStrictEqual(whatOf(pdf, { ...pdf, files: ['report.docx'] }), ['original documents from 1 segment']);
    assert.deepStrictEqual(whatOf(pdf, { ...unit, modalities: ['audio'] }), ['2 things']);
    assert.deepStrictEqual(historyLine({ ...unit, modalities: ['audio'] }).what, ['original media']);
  }

  // A merge's files have a label of their own and no name to keep.
  cases += 1;
  const mergeLine = historyLine({ kind: 'facet_file' });
  assert.deepStrictEqual(mergeLine.what, ['files from a facet merge']);
  assert.deepStrictEqual(mergeLine.quals, [], "it isn't one of the nameless kinds");
  assert.deepStrictEqual(historyLine({ kind: 'entity' }).quals.length, 1, 'an entity keeps its name-not-kept qualifier');

  // Mail deleted in the mailbox reads as email and attached files with only
  // the day, says the mailbox removed it, and never reads as a segment.
  cases += 1;
  {
    const i18n = vm.runInContext('window.JournalI18n', rows);
    const key = (id) => `journal.window.settings.removal.${id}`;
    const email = { kind: 'email', day: '20261128', segment: '140500_300' };
    const file = { kind: 'email_attachment', day: '20261128', segment: '140500_300' };
    const one = historyLine(email);
    assert.deepStrictEqual(one.what, [i18n.render(key('kind.email'))]);
    assert.deepStrictEqual(one.quals, ['d20261128'], 'only the day, no time of the message');
    assert.deepStrictEqual(historyLine(file).what, [i18n.render(key('kind.email.attachment'))]);
    assert.deepStrictEqual(historyLine(file).quals, ['d20261128']);
    const mailbox = { action: 'mailbox_delete', event: 'removed', surface: 'policy', policy: 'email_sync' };
    const how = (count) => i18n.render(key('history.action.mailbox.delete'), [['quantity', i18n.cardinalQuantity(count)]]);
    assert.strictEqual(rows.removalHow(mailbox), how(1));
    assert.strictEqual(rows.removalHow(mailbox, undefined, 3), how(3));
    assert.notStrictEqual(how(1), rows.removalHow({ ...mailbox, action: 'unknown_action' }), 'not the bare fallback');
    const both = rows.removalGroupWhat({ units: [{ unit: email }, { unit: email }, { unit: file }] });
    assert.deepStrictEqual(both.all('removal-what').map((n) => n.textContent), [i18n.render(key('history.group.email.with.attachments.count'), [
      ['quantity', i18n.cardinalQuantity(2)], ['count', '2'], ['files_quantity', i18n.cardinalQuantity(1)], ['files', '1'],
    ])]);
    assert.deepStrictEqual(both.all('removal-qual').map((n) => n.textContent), ['d20261128']);
    const emails = rows.removalGroupWhat({ units: [{ unit: email }, { unit: email }] });
    assert.deepStrictEqual(emails.all('removal-what').map((n) => n.textContent), [i18n.render(key('history.group.email.count'), [
      ['quantity', i18n.cardinalQuantity(2)], ['count', '2'],
    ])]);
  }

  // What a recover erased in its way folds into the recover's how-line and
  // leaves the group's count.
  cases += 1;
  const fold = journalContext({});
  vm.runInContext(`
    function removalHow(entry, fold) {
      const detail = fold?.erasing && fold.except ? '+BOTH' : fold?.erasing ? '+ERASING' : fold?.except ? '+EXCEPT' : '';
      return 'HOW:' + entry.event + detail;
    }
    ${html.slice(html.indexOf('function removalGroups(entries)'), html.indexOf('function removalGroupWhat'))}
    this.removalGroups = removalGroups; this.removalGroupHow = removalGroupHow;
  `, fold);
  const at = (event, kind, operation) => ({ event, operation, unit: { kind } });
  const groups = (entries) => Array.from(fold.removalGroups(entries));
  {
    const [one] = groups([at('erased', 'facet', 'op1'), at('recovered', 'facet', 'op1')]);
    assert.strictEqual(one.units.length, 1, 'one facet recovered over another counts one');
    assert.strictEqual(one.units[0].event, 'recovered');
    assert.strictEqual(fold.removalGroupHow(one), 'HOW:recovered+ERASING');
    const [person] = groups([at('recovered', 'entity', 'op2'), at('erased', 'entity', 'op2')]);
    assert.strictEqual(fold.removalGroupHow(person), 'HOW:recovered+EXCEPT');
    const [both] = groups([at('recovered', 'facet', 'op3'), at('erased', 'facet', 'op3'), at('recovered', 'entity', 'op3'), at('erased', 'entity', 'op3')]);
    assert.strictEqual(both.units.length, 2);
    assert.strictEqual(fold.removalGroupHow(both), 'HOW:recovered+BOTH');
    const [wipeBack] = groups([at('recovered', 'speakers', 'op4'), at('erased', 'speakers', 'op4')]);
    assert.strictEqual(fold.removalGroupHow(wipeBack), 'HOW:recovered+ERASING');
    const [plain] = groups([at('erased', 'segment', 'op5'), at('erased', 'segment', 'op5')]);
    assert.strictEqual(plain.units.length, 2, 'an erase on its own is not folded');
    assert.strictEqual(fold.removalGroupHow(plain), 'HOW:erased');
    const [loose] = groups([at('recovered', 'facet', undefined)]);
    assert.strictEqual(fold.removalGroupHow(loose), 'HOW:recovered');
    // A set moved and erased at once records both under its one operation:
    // its erases and its moves are each a row, so neither counts twice.
    const set = groups([at('erased', 'entity', 'op6'), at('trashed', 'entity', 'op6'), at('erased', 'entity', 'op6'), at('trashed', 'entity', 'op6')]);
    assert.deepStrictEqual(set.map((group) => [fold.removalGroupHow(group), group.units.length]), [['HOW:erased', 2], ['HOW:trashed', 2]]);
    const partly = groups([at('erased', 'entity', 'op7'), at('trashed', 'entity', 'op7'), at('trashed', 'entity', 'op7')]);
    assert.deepStrictEqual(partly.map((group) => group.units.length), [1, 2], 'one whose erase was refused is still counted as moved');
  }

  // The backups line: can't finish warns; where an older backup still holds
  // it, the part words show with a plain "why", never the stays words.
  cases += 1;
  {
    const B = C.backups;
    const line = byId.trashBackupsLine;
    const backups = (state, reason) => ({ set_up: true, available: true, setting: false, state, reason, pending: 1, staying: 1 });
    api.renderTrashBackups(backups('stays', 'elsewhere'));
    assert.ok(line.classList.contains('trash-backups-warn'), 'a part state warns');
    assert.ok(line.textContent.startsWith(counted('trash.backup.partly.erased.count', 'erased', 1)), 'the part words, not the stays words');
    assert.ok(line.textContent.includes(B.part.elsewhere));
    assert.strictEqual(line.children[1].children[0].textContent, B.whyOnly, 'nothing to do, so the summary is only why');
    for (const reason of ['legacy_archive', 'unnamed_archive', 'uploaded_zip']) {
      api.renderTrashBackups(backups('stays', reason));
      assert.ok(line.textContent.startsWith(counted('trash.backup.partly.erased.count', 'erased', 1)), reason);
      assert.ok(B.part[reason] && line.textContent.includes(B.part[reason]), `${reason} has its own why`);
    }
    api.renderTrashBackups({ ...backups('stays', 'elsewhere'), staying: 3, partly: 1, keeps: 'versions' });
    assert.ok(line.textContent.startsWith(counted('trash.backup.partly.erased.count', 'erased', 1)), 'the part words count only what an older backup holds');
    assert.ok(line.textContent.includes(B.own.versions), 'the rest are said as what the storage keeps');
    api.renderTrashBackups(backups('stays', 'versions'));
    assert.strictEqual(line.children[1].children[0].textContent, B.why);
    api.renderTrashBackups(backups('running', null));
    assert.ok(!line.classList.contains('trash-backups-warn'), 'a running removal does not warn');
    api.renderTrashBackups({ set_up: false });
    assert.ok(line.hidden && byId.trashBackupsField.hidden, 'nothing shows while backup is not set up');
  }

  // What went wrong opens under the line, with help. What waits its turn, and
  // what the storage keeps by its own rules, has nothing to open.
  cases += 1;
  // What an erase can't reach is said for as long as it's there.
  {
    const block = byId.trashLeft;
    const show = (left) => { api.renderTrashLeft(left); return block.hidden ? null : block.children; };
    assert.strictEqual(show({}), null);
    assert.strictEqual(show({ set_aside: 0, unread: 0 }), null);
    const [aside, ...more] = show({ set_aside: 2, unread: 0 });
    assert.ok(aside.textContent.includes('2') && more.length === 0);
    assert.strictEqual(aside.children.at(-1).href, '/app/backup/#restored');
    assert.strictEqual(show({ set_aside: 2, unread: 0 })[0], aside, 'the same news is not drawn again');
    const [unread, help] = show({ set_aside: 0, unread: 1 });
    assert.strictEqual(help.heading, unread.textContent);
    assert.strictEqual(help.help.code, 'trash_unreadable');
    assert.strictEqual(show({ set_aside: 1, unread: 3 }).length, 3);
    assert.strictEqual(show({}), null);
  }
  {
    const B = C.backups;
    const line = byId.trashBackupsLine;
    const block = byId.trashBackupsWayOut;
    const show = (state, reason, more = {}) => {
      api.renderTrashBackups({ set_up: true, available: true, setting: false, state, reason, pending: 1, staying: state === 'stays' ? 1 : 0, ...more });
      return block.hidden ? null : { help: block.children[0], error: block.children[1].errors[0] };
    };
    const said = 'Access Denied.';
    for (const [state, reason] of [['stays', 'refused'], ['stays', 'residue'], ['failed', 'refused'], ['failed', 'error'], ['stopped', 'stopped'], ['waiting', 'offline'], ['waiting', 'error']]) {
      const shown = show(state, reason, { error_code: 'access', error_text: said });
      assert.ok(shown, `${state}/${reason} can be opened`);
      assert.deepStrictEqual([shown.error.code, shown.error.message, shown.help.help.message], ['access', said, said]);
      assert.strictEqual(shown.help.heading, line.textContent, 'help is told what the line says');
      const bare = show(state, reason);
      assert.deepStrictEqual([bare.error.code, bare.error.message], [reason, undefined], 'with nothing saved, the block says so');
      assert.strictEqual(bare.help.help.message, line.textContent);
    }
    for (const [state, reason, more] of [['running'], ['waiting', 'busy'], ['waiting', 'paused'], ['waiting', 'offline', { paused: true }],
      ['stays', 'versions'], ['stays', 'elsewhere'], ['idle', null]]) {
      assert.strictEqual(show(state, reason, more), null, `${state}/${reason} has nothing to open`);
    }
    const first = show('failed', 'error', { error_text: said }).help;
    assert.strictEqual(show('failed', 'error', { error_text: said }).help, first, 'read again, an open error stays open');
    assert.notStrictEqual(show('failed', 'error', { error_text: 'again' }).help, first);

    // Refused before every backup let go of it, some can still restore it.
    show('failed', 'refused', { error_code: 'access' });
    const refused = window.JournalI18n.render('journal.window.settings.trash.backup.delete.refused');
    assert.ok(line.textContent.startsWith(`${counted('trash.backup.failed.count', 'erased', 1)} ${refused} `), line.textContent);
    assert.ok(!line.textContent.includes(counted('trash.backup.refused.count', 'remaining', 1)));
    show('failed', 'error');
    assert.ok(!line.textContent.includes(refused));
    // Storage run for the owner has no key of theirs to change.
    const step = window.JournalI18n.render('journal.window.settings.trash.backup.storage.refused');
    for (const [state, said] of [['failed', refused], ['stays', step]]) {
      show(state, 'refused');
      assert.ok(line.textContent.includes(said), state);
      show(state, 'refused', { operated: true });
      assert.ok(!line.textContent.includes(said) && !line.textContent.includes('undefined'), state);
    }

    // Only no answer is "can't reach". Any other answer is on the backup view.
    for (const code of [undefined, 'timeout', 'unreachable', 'broker_unreachable']) {
      show('waiting', 'offline', { error_code: code });
      assert.ok(line.textContent.includes(B.waitOffline), String(code));
    }
    for (const code of ['credentials_refused', 'access', 'auth_failed', 'repo_missing', 'hosted_entitlement_inactive', 'failed']) {
      show('waiting', 'offline', { error_code: code });
      assert.ok(line.textContent.includes(B.waitRefused) && !line.textContent.includes(B.waitOffline), code);
      assert.strictEqual(line.children.at(-1).href, '/app/backup');
    }
    show('waiting', 'error');
    assert.ok(line.textContent.includes(B.waitError));
    show('stays', 'elsewhere');
    assert.ok(line.textContent.includes(B.partHelp), 'what an older backup holds has a way out');
    api.renderTrashBackups({ set_up: false });
    assert.ok(block.hidden, 'the error goes with its line');
  }

  // A row from the backup half names backups in its action, so it adds no place word.
  cases += 1;
  {
    for (const action of ['backup_erase', 'backup_erase_shared', 'backup_erase_stays', 'backup_erase_partly']) {
      const id = `journal.window.settings.removal.history.action.${action.replaceAll('_', '.')}`;
      assert.strictEqual(
        rows.removalHow({ action, surface: 'web', page: 'backup' }),
        window.JournalI18n.render(id, [['presentation', 'none-plain']]),
        action,
      );
    }
  }

  // A quarantined incoming file renders with its dedicated label, filename, day,
  // segment time, and size in Trash (using generic confirm/recover copy), and in
  // Removal History with its qualifiers, plural group count, and action line.
  cases += 1;
  {
    const qi = (id, extra = {}) => ({
      id,
      kind: 'quarantined_ingest',
      day: '20261110',
      segment: '093000_120',
      file: '093000_120_conflict_1700000000.flac',
      erase_at: LATER,
      bytes: 4096,
      replaces: false,
      ...extra,
    });
    const row = await rowOf(qi('q1'));
    assert.strictEqual(
      row.all('removal-what')[0].textContent,
      window.JournalI18n.render('journal.window.settings.trash.kind.label.quarantined.ingest'),
    );
    assert.deepStrictEqual(quals(row), ['093000_120_conflict_1700000000.flac', '20261110', 'time:093000_120']);
    assert.ok(row.textContent.includes('4 KB'));
    assert.strictEqual(
      api.trashKindMessage('recover', [qi('q1')], 1),
      window.JournalI18n.render('journal.window.settings.trash.recover.generic.count', [['quantity', window.JournalI18n.cardinalQuantity(1)], ['count', '1']]),
      'quarantined_ingest uses generic confirm/recover count copy',
    );

    const historyEntry = historyLine({
      kind: 'quarantined_ingest',
      file: '093000_120_conflict_1700000000.flac',
      day: '20261110',
      segment: '093000_120',
    });
    assert.deepStrictEqual(historyEntry.what, [
      window.JournalI18n.render('journal.window.settings.removal.kind.quarantined.ingest'),
    ]);
    assert.strictEqual(historyEntry.quals[0], '093000_120_conflict_1700000000.flac');
    assert.strictEqual(historyEntry.quals[1], 'd20261110');
    assert.strictEqual(historyEntry.quals.length, 3);

    const qiGroup = rows.removalGroupWhat({
      units: [
        { unit: { kind: 'quarantined_ingest', day: '20261110', segment: '093000_120', file: 'a.flac' } },
        { unit: { kind: 'quarantined_ingest', day: '20261110', segment: '094500_120', file: 'b.flac' } },
      ],
    });
    assert.strictEqual(
      qiGroup.all('removal-what')[0].textContent,
      window.JournalI18n.render('journal.window.settings.removal.history.group.quarantined.ingest.count', [['quantity', window.JournalI18n.cardinalQuantity(2)], ['count', '2']]),
    );
    assert.deepStrictEqual(qiGroup.all('removal-qual').map((n) => n.textContent), ['d20261110']);
    assert.strictEqual(
      rows.removalHow({ event: 'removed', action: 'quarantined_ingest_discard', surface: 'web', page: 'health' }),
      window.JournalI18n.render('journal.window.settings.removal.history.action.segment.delete', [['presentation', 'none-plain']]),
    );
  }

  // The ZIP uploaded for a journal merge is stored as an import's. It reads as
  // the ZIP everywhere, and never as its import, which is still in the journal.
  cases += 1;
  {
    const said = (id, args) => window.JournalI18n.render(`journal.window.settings.${id}`, args);
    const item = { id: 'z1', kind: 'merged_zip', label: 'made-up.zip', imported_day: '20261103', erase_at: LATER, bytes: 4096, replaces: false };
    const row = await rowOf(item);
    assert.strictEqual(row.all('removal-what')[0].textContent, said('trash.kind.label.merged.zip'));
    assert.strictEqual(quals(row).length, 2);
    assert.strictEqual(quals(row)[0], 'made-up.zip');
    assert.ok(row.textContent.includes('4 KB'));
    const words = Array.from(api.trashConfirmCopy('erase', [item]).paragraphs);
    assert.deepStrictEqual(words, [api.TRASH_COPY.bodyOne], 'nothing was made from the ZIP itself');

    const zip = { kind: 'import', source: 'journal_archive_zip', id: '20261103_120000' };
    const imported = { kind: 'import', source: 'ics', id: '20261103_130000' };
    const line = historyLine(zip);
    assert.deepStrictEqual(line.what, [said('removal.kind.merged.zip')]);
    assert.strictEqual(line.quals.length, 1, 'the day it came in, and never its file name');
    assert.deepStrictEqual(historyLine(imported).what, [said('removal.kind.import.import')]);

    const policy = { surface: 'policy', policy: 'trash' };
    const moved = { event: 'trashed', action: 'import_delete', ...policy };
    assert.strictEqual(rows.removalHow({ ...moved, unit: zip }), said('removal.history.event.trashed.by.update'));
    assert.strictEqual(
      rows.removalHow({ ...moved, unit: imported }),
      said('removal.history.event.trashed', [['presentation', 'none-plain']]),
    );
    assert.strictEqual(
      rows.removalHow({ event: 'recovered', action: 'recover', surface: 'web', page: 'settings', unit: zip }),
      said('removal.history.event.recovered', [['presentation', 'settings-plain']]),
    );
    assert.strictEqual(
      rows.removalHow({ event: 'removed', action: 'backup_erase', surface: 'web', page: 'backup', unit: zip }),
      said('removal.history.action.backup.erase', [['presentation', 'none-plain']]),
    );

    const count = (id, n) => said(id, [['quantity', window.JournalI18n.cardinalQuantity(n)], ['count', String(n)]]);
    const group = units => rows.removalGroupWhat({ units: units.map(unit => ({ unit })) }).all('removal-what')[0].textContent;
    assert.strictEqual(group([zip, { ...zip, id: '20261104_120000' }]), count('removal.history.group.merged.zip.count', 2));
    assert.strictEqual(group([zip, imported]), count('removal.history.group.mixed.count', 2));
  }

  // A saved bundle. Its row has the name its owner gave it, and the history
  // only has its kind.
  cases += 1;
  {
    const said = (id, args) => window.JournalI18n.render(`journal.window.settings.${id}`, args);
    const item = { id: 'b1', kind: 'bundle', label: 'Made-up drive', erase_at: LATER, bytes: 4096, replaces: false };
    const row = await rowOf(item);
    assert.ok(!row.textContent.includes('4 KB'), 'that would be the size of its list');
    assert.deepStrictEqual(Array.from(api.trashConfirmCopy('erase', [item]).paragraphs), [api.TRASH_COPY.bodyOne]);
    assert.strictEqual(row.all('removal-what')[0].textContent, said('trash.kind.label.bundle'));
    assert.strictEqual(quals(row)[0], 'Made-up drive');
    const line = historyLine({ kind: 'bundle', id: '0'.repeat(32) });
    assert.deepStrictEqual(line, { what: [said('removal.kind.bundle')], quals: [said('removal.copy.namenotkept.its.name.isn.t.kept')] });
    const units = ['1', '2'].map(n => ({ unit: { kind: 'bundle', id: n.repeat(32) } }));
    assert.strictEqual(
      rows.removalGroupWhat({ units }).all('removal-what')[0].textContent,
      said('removal.history.group.bundle.count', [['quantity', window.JournalI18n.cardinalQuantity(2)], ['count', '2']]),
    );
  }
  process.stdout.write(`DOM CASES: ${cases} passed\n`);
})().catch((error) => { console.error(error); process.exit(1); });
