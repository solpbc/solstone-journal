// SPDX-License-Identifier: AGPL-3.0-only
// Copyright (c) 2026 sol pbc

const nodeAssert = require('assert');
const fs = require('fs');
const path = require('path');
const vm = require('vm');
const { journalContext } = require('./journal_catalog_dom.js');

let executedCases = 0;
let passedCases = 0;
function recordCase(assertion) {
  executedCases += 1;
  const result = assertion();
  passedCases += 1;
  return result;
}
const assert = new Proxy(nodeAssert, {
  apply(target, thisArg, args) {
    return recordCase(() => Reflect.apply(target, thisArg, args));
  },
  get(target, property) {
    const value = Reflect.get(target, property);
    if (typeof value !== 'function') return value;
    return (...args) => recordCase(() => Reflect.apply(value, target, args));
  },
});

class MockElement {
  constructor(tagName) {
    this.tagName = (tagName || 'DIV').toUpperCase();
    this.children = [];
    this.parentNode = null;
    this.nextSibling = null;
    this.attributes = {};
    this.textContent = '';
    this.className = '';
  }

  setAttribute(name, value) {
    this.attributes[name] = String(value);
  }

  getAttribute(name) {
    return this.attributes[name] || null;
  }

  hasAttribute(name) {
    return Object.prototype.hasOwnProperty.call(this.attributes, name);
  }

  appendChild(child) {
    if (child.parentNode) {
      child.parentNode.removeChild(child);
    }
    child.parentNode = this;
    const last = this.children[this.children.length - 1];
    if (last) last.nextSibling = child;
    child.nextSibling = null;
    this.children.push(child);
  }

  insertBefore(newChild, refChild) {
    if (newChild.parentNode) {
      newChild.parentNode.removeChild(newChild);
    }
    newChild.parentNode = this;
    if (!refChild) {
      this.appendChild(newChild);
      return;
    }
    const idx = this.children.indexOf(refChild);
    if (idx === -1) {
      this.appendChild(newChild);
      return;
    }
    const prev = idx > 0 ? this.children[idx - 1] : null;
    if (prev) prev.nextSibling = newChild;
    newChild.nextSibling = refChild;
    this.children.splice(idx, 0, newChild);
  }

  removeChild(child) {
    const idx = this.children.indexOf(child);
    if (idx === -1) return;
    const prev = idx > 0 ? this.children[idx - 1] : null;
    if (prev) {
      prev.nextSibling = child.nextSibling;
    }
    child.parentNode = null;
    child.nextSibling = null;
    this.children.splice(idx, 1);
  }

  get nextElementSibling() {
    return this.nextSibling;
  }

  querySelector(selector) {
    if (selector === '[data-zone-note]') {
      return this.children.find((c) => c.hasAttribute('data-zone-note')) || null;
    }
    return null;
  }
}

const crateDir = process.argv[2];
assert.ok(crateDir, 'crate directory argument is required');
const isReverse = process.argv.includes('reverse');

const copySrc = fs.readFileSync(
  path.join(crateDir, 'assets', 'static', 'convey_copy.js'),
  'utf8'
);
const clockSrc = fs.readFileSync(
  path.join(crateDir, 'assets', 'static', 'journal_clock.js'),
  'utf8'
);

function createBaseContext(customIntl, lang) {
  const windowObj = {
    document: {
      documentElement: { lang },
      createElement: (tag) => new MockElement(tag),
      addEventListener: () => {},
      removeEventListener: () => {},
    },
    addEventListener: () => {},
    removeEventListener: () => {},
  };
  const context = {
    window: windowObj,
    document: windowObj.document,
    Intl: customIntl || Intl,
    Date,
    console,
  };
  journalContext(context);
  vm.runInContext(copySrc, context, { filename: 'convey_copy.js' });
  vm.runInContext(clockSrc, context, { filename: 'journal_clock.js' });
  return context;
}

if (!isReverse) {
  // Denver-TZ child cases (TZ = America/Denver)
  const fixedInstant = Date.parse('2026-09-30T18:00:00.000Z');

  // 1. No seed. today() is Denver's day (20260930). parts hour 12. differs() is false.
  {
    const ctx = createBaseContext();
    const Clock = ctx.window.JournalClock;
    Clock.setNow(() => fixedInstant);

    assert.strictEqual(Clock.today(), '20260930');
    const p = Clock.parts(Clock.now());
    assert.strictEqual(p.hour, '12');
    assert.strictEqual(Clock.differs(), false);

    const parent = new MockElement('div');
    const anchor = new MockElement('span');
    parent.appendChild(anchor);
    Clock.placeNote(anchor, { inside: false });
    assert.strictEqual(anchor.nextSibling, null);
  }

  // 2. Seed {tz:'Asia/Tokyo', label:'Tokyo'}.
  {
    const ctx = createBaseContext();
    const Clock = ctx.window.JournalClock;
    Clock.setNow(() => fixedInstant);
    Clock.seed({ tz: 'Asia/Tokyo', label: 'Tokyo' });

    assert.strictEqual(Clock.today(), '20261001');
    assert.strictEqual(Clock.dayStart('20261001'), Date.parse('2026-09-30T15:00:00.000Z'));
    const p = Clock.parts(Clock.now());
    assert.strictEqual(p.month, '10');
    assert.strictEqual(p.day, '01');
    assert.strictEqual(p.hour, '03');
    assert.strictEqual(Clock.differs(), true);

    const anchor = new MockElement('span');
    Clock.placeNote(anchor, { inside: true });
    const note = anchor.querySelector('[data-zone-note]');
    assert.ok(note, 'creates one [data-zone-note] inside the anchor');
  }

  // 3. Seed {tz:'America/Denver', label:'Denver'}.
  {
    const ctx = createBaseContext();
    const Clock = ctx.window.JournalClock;
    Clock.setNow(() => fixedInstant);
    Clock.seed({ tz: 'Asia/Tokyo', label: 'Tokyo' });

    const parent = new MockElement('div');
    const anchor = new MockElement('span');
    parent.appendChild(anchor);
    Clock.placeNote(anchor, { inside: false });
    assert.ok(anchor.nextSibling && anchor.nextSibling.hasAttribute('data-zone-note'));

    Clock.seed({ tz: 'America/Denver', label: 'Denver' });
    assert.strictEqual(Clock.differs(), false);
    Clock.placeNote(anchor, { inside: false });
    assert.strictEqual(anchor.nextSibling, null);
  }

  // 4. Phoenix July differs true. Phoenix January differs false.
  {
    const ctx = createBaseContext();
    const Clock = ctx.window.JournalClock;
    Clock.seed({ tz: 'America/Phoenix', label: 'Phoenix' });

    Clock.setNow(() => Date.parse('2026-07-15T18:00:00.000Z'));
    assert.strictEqual(Clock.differs(), true);

    Clock.setNow(() => Date.parse('2026-01-15T18:00:00.000Z'));
    assert.strictEqual(Clock.differs(), false);
  }

  // 5. Denver spring-forward & fall-back, Santiago day start & hour 01
  {
    const ctx = createBaseContext();
    const Clock = ctx.window.JournalClock;
    Clock.seed({ tz: 'America/Denver', label: 'Denver' });

    assert.strictEqual(Clock.dayStart('20260308'), Date.parse('2026-03-08T07:00:00.000Z'));
    const pSpring = Clock.parts(new Date('2026-03-08T09:00:00.000Z'));
    assert.strictEqual(pSpring.hour, '03');

    assert.strictEqual(Clock.dayStart('20261101'), Date.parse('2026-11-01T06:00:00.000Z'));

    Clock.seed({ tz: 'America/Santiago', label: 'Santiago' });
    const santiagoStart = Date.parse('2024-09-08T04:00:00.000Z');
    assert.strictEqual(Clock.dayStart('20240908'), santiagoStart);
    const pSantiago = Clock.parts(new Date(santiagoStart));
    assert.strictEqual(pSantiago.hour, '01');
  }

  // 6. Stub Intl.DateTimeFormat RangeError on Asia/Tokyo
  {
    const OrigDTF = Intl.DateTimeFormat;
    function CustomDTF(locales, options) {
      if (options && options.timeZone === 'Asia/Tokyo') {
        throw new RangeError('Invalid time zone specified: Asia/Tokyo');
      }
      return new OrigDTF(locales, options);
    }
    CustomDTF.supportedLocalesOf = OrigDTF.supportedLocalesOf;
    CustomDTF.prototype = OrigDTF.prototype;

    const customIntl = Object.create(Intl, {
      DateTimeFormat: { value: CustomDTF },
    });

    const ctx = createBaseContext(customIntl);
    let logErrorCount = 0;
    ctx.window.logError = () => {
      logErrorCount += 1;
    };

    const Clock = ctx.window.JournalClock;
    Clock.seed({ tz: 'Asia/Tokyo', label: 'Tokyo' });
    assert.strictEqual(Clock.zone(), null);
    assert.strictEqual(Clock.differs(), false);

    for (let i = 0; i < 50; i++) {
      Clock.formatInstant(fixedInstant);
    }
    assert.strictEqual(logErrorCount, 1);
  }

  // 8. A zone this browser cannot read uses the day the shell sent.
  {
    const ctx = createBaseContext();
    const Clock = ctx.window.JournalClock;
    Clock.setNow(() => fixedInstant);
    Clock.seed({ tz: 'Not/AZone', label: 'Nope', today: '20261001' });
    assert.strictEqual(Clock.zone(), null);
    assert.strictEqual(Clock.today(), '20261001');
    Clock.seed({ tz: 'Not/AZone', label: 'Nope' });
    assert.strictEqual(Clock.today(), '20260930');
  }

  // 9. A zone this browser can read is read fresh, even when the sent day is old.
  {
    const ctx = createBaseContext();
    const Clock = ctx.window.JournalClock;
    Clock.setNow(() => fixedInstant);
    Clock.seed({ tz: 'Asia/Tokyo', label: 'Tokyo', today: '19990101' });
    assert.strictEqual(Clock.today(), '20261001');
  }

  // 10. Fixed display clock via payload.now_ms works with valid, omitted, and invalid tz.
  {
    const demoMs = Date.parse('2026-06-15T12:00:00.000Z');

    const ctxValid = createBaseContext();
    const ClockValid = ctxValid.window.JournalClock;
    ClockValid.seed({ tz: 'Europe/London', label: 'London', today: '20260615', now_ms: demoMs });
    assert.strictEqual(ClockValid.now().getTime(), demoMs);
    assert.strictEqual(ClockValid.today(), '20260615');

    const ctxNoTz = createBaseContext();
    const ClockNoTz = ctxNoTz.window.JournalClock;
    ClockNoTz.seed({ today: '20260615', now_ms: demoMs });
    assert.strictEqual(ClockNoTz.now().getTime(), demoMs);

    const ctxBadTz = createBaseContext();
    const ClockBadTz = ctxBadTz.window.JournalClock;
    ClockBadTz.seed({ tz: 'Not/AZone', label: 'Nope', today: '20260615', now_ms: demoMs });
    assert.strictEqual(ClockBadTz.now().getTime(), demoMs);
    assert.strictEqual(ClockBadTz.today(), '20260615');
  }

  // 7. span
  {
    const ctx = createBaseContext();
    const Clock = ctx.window.JournalClock;
    Clock.seed({ tz: 'Asia/Tokyo', label: 'Tokyo' });

    const spanTokyo = Clock.span('20261001', 0, 1440, null);
    assert.strictEqual(spanTokyo.fromMs, Clock.dayStart('20261001'));
    assert.strictEqual(spanTokyo.toMs, Clock.dayStart('20261002'));

    const spanTranscripts = Clock.span('20260930', 0, 1440, -21600);
    assert.strictEqual(spanTranscripts.fromMs, Date.parse('2026-09-30T06:00:00.000Z'));
    assert.strictEqual(spanTranscripts.toMs, Date.parse('2026-10-01T06:00:00.000Z'));
  }
} else {
  // Tokyo-TZ child (reverse)
  const ctx = createBaseContext();
  const Clock = ctx.window.JournalClock;
  Clock.seed({ tz: 'America/Denver', label: 'Denver' });
  Clock.setNow(() => Date.parse('2026-10-20T18:00:00.000Z'));

  const dateFormatSrc = fs.readFileSync(
    path.join(crateDir, 'assets', 'static', 'date_format.js'),
    'utf8'
  );
  const dateNavSrc = fs.readFileSync(
    path.join(crateDir, 'assets', 'static', 'date-nav.js'),
    'utf8'
  );
  const networkSrc = fs.readFileSync(
    path.join(crateDir, 'assets', 'network', 'network.js'),
    'utf8'
  );

  vm.runInContext(dateFormatSrc, ctx, { filename: 'date_format.js' });
  vm.runInContext(dateNavSrc, ctx, { filename: 'date-nav.js' });
  vm.runInContext(fs.readFileSync(path.join(crateDir, 'assets', 'static', 'focus.js'), 'utf8'), ctx, { filename: 'focus.js' });
  vm.runInContext(networkSrc, ctx, { filename: 'network.js' });

  const Format = ctx.window.JournalFormat;
  const DateNav = ctx.window.DateNav;
  const NetworkRender = ctx.window.NetworkRender;

  const shortStr = Format.day('20260930');
  const fullStr = Format.dayFull('20260930');
  assert.ok(shortStr.includes('30'), `formatDateShort must contain 30: ${shortStr}`);
  assert.ok(!shortStr.includes('29'), `formatDateShort must not contain 29: ${shortStr}`);
  assert.ok(fullStr.includes('30'), `formatDateFull must contain 30: ${fullStr}`);
  assert.ok(!fullStr.includes('29'), `formatDateFull must not contain 29: ${fullStr}`);

  const segTime = Format.segmentTime('143000');
  assert.ok(segTime.includes('14:30'), `segmentTime must contain 14:30: ${segTime}`);

  // Only a caller whose lines share a minute asks for the seconds.
  assert.ok(Format.segmentTimeOfDay('143007_0', { seconds: true }).includes('30:07'));
  assert.ok(!Format.segmentTimeOfDay('143007_0').includes('07'));
  // Both ends of a stretch of time share one AM or PM, whatever space the
  // reader's clock puts before it. A clock without one is written whole.
  assert.equal(Format.clockSpan('7:06 AM', '7:11 AM'), '7:06–7:11 AM');
  assert.equal(Format.clockSpan('7:06\u202fAM', '7:11\u202fAM'), '7:06–7:11\u202fAM');
  assert.equal(Format.clockSpan('11:58 AM', '12:03 PM'), '11:58 AM–12:03 PM');
  assert.equal(Format.clockSpan('19:06', '19:11'), '19:06–19:11');
  assert.equal(Format.clockSpan('7:06 AM', '7:06 AM'), '7:06 AM');
  assert.equal(Format.clockSpan('7:06 AM', ''), '7:06 AM');
  assert.equal(Format.clockSpan('', '7:11 AM'), '7:11 AM');
  {
    const original = ctx.window.JournalI18n;
    ctx.window.JournalI18n = { ...original, locale: 'ko', formatLocale: 'ko' };
    const clock = Format.segmentTimeOfDay;
    assert.equal(Format.clockSpan(clock('140500'), clock('152000')), '오후 2:05~3:20');
    assert.equal(Format.clockSpan('오전 9:05:01', '오전 9:05:20'), '오전 9:05:01~9:05:20');
    assert.equal(Format.clockSpan('오전 11:58', '오후 12:03'), '오전 11:58~오후 12:03');
    assert.equal(Format.clockSpan('오후 2:05', '오후 2:05'), '오후 2:05');
    assert.equal(Format.clockSpan('', '오후 2:05'), '오후 2:05');
    assert.equal(Format.clockSpan('오후 2:05', '오후 3:20 UTC+9'), '오후 2:05–오후 3:20 UTC+9');
    assert.equal(Format.clockSpan('오후 2:05', '15:20'), '오후 2:05–15:20');
    assert.equal(Format.clockSpan('PM 2:05', 'PM 3:20'), '오후 2:05~3:20');
    ctx.window.JournalI18n = { ...original, locale: 'ja', formatLocale: 'ja' };
    assert.equal(Format.clockSpan(clock('140500'), clock('152000')), '14:05–15:20');
    assert.equal(Format.clockSpan('오후 2:05', '오후 3:20'), '오후 2:05–오후 3:20');
    ctx.window.JournalI18n = original;
  }

  // The key's own wall time, rendered the way the page renders times, with
  // no zone applied to it.
  const segDisplay = NetworkRender.segmentDisplay({ day: '20260930', name: '143000' });
  const keyTime = new Date(Date.UTC(2026, 8, 30, 14, 30, 0))
    .toLocaleString(undefined, { timeZone: 'UTC', hour: 'numeric', minute: '2-digit' });
  assert.ok(segDisplay && segDisplay.readable.includes(keyTime), `segmentDisplay must contain ${keyTime}: ${segDisplay?.readable}`);

  // A day key passed as "now" is today's key, not an instant to re-zone.
  assert.strictEqual(DateNav.headingLabel('20261020', '20261020'), 'today');
  assert.strictEqual(DateNav.headingLabel('20261019', '20261020'), 'yesterday');

  // The current month comes from the journal's today.
  assert.strictEqual(DateNav.openingMonth({}), '202610');

  // With no fields asked for, an instant still renders with its time.
  assert.ok(/\d:\d\d/.test(Clock.formatInstant(Date.parse('2026-09-30T20:30:00.000Z'))), 'formatInstant with no options includes a time');

  const heading = DateNav.headingLabel('20260930');
  assert.ok(heading.includes('30'), `headingLabel must contain 30: ${heading}`);
  assert.ok(!heading.includes('29'), `headingLabel must not contain 29: ${heading}`);
}

// Another language writes the same calendar day its own way. Both passes run
// this: a dropped zone moves the day one way in Denver and the other in Tokyo.
{
  const asset = (...parts) => fs.readFileSync(path.join(crateDir, 'assets', ...parts), 'utf8');
  const dateFormatSrc = asset('static', 'date_format.js');
  const dateNavSrc = asset('static', 'date-nav.js');
  const zh = createBaseContext(undefined, 'zh-Hans');
  zh.window.JournalClock.seed({ tz: 'America/Denver', label: 'Denver' });
  zh.window.JournalClock.setNow(() => Date.parse('2026-10-20T18:00:00.000Z'));
  vm.runInContext(dateFormatSrc, zh, { filename: 'date_format.js' });
  const calendarDay = options => new Intl.DateTimeFormat('zh-Hans', { month: 'short', day: 'numeric', timeZone: 'UTC', ...options });
  assert.strictEqual(zh.window.JournalFormat.dayFull('20260930'),
    calendarDay({ weekday: 'short' }).format(Date.UTC(2026, 8, 30)));
  assert.strictEqual(zh.window.JournalFormat.sinceDay('20250930'),
    calendarDay({ year: 'numeric' }).format(Date.UTC(2025, 8, 30)));
  vm.runInContext(dateNavSrc, zh, { filename: 'date-nav.js' });
  assert.strictEqual(zh.window.DateNav.headingLabel('20260930'),
    calendarDay({ weekday: 'long', month: 'long' }).format(Date.UTC(2026, 8, 30)));
  assert.strictEqual(zh.window.DateNav.controlLabel('20260930', undefined, true),
    calendarDay({}).format(Date.UTC(2026, 8, 30)));

  // Chrome has no Burmese dates and would answer in its own language, so
  // the view keeps the catalog's own weekday and month names.
  const withoutBurmese = Object.create(Intl, { DateTimeFormat: { value: class extends Intl.DateTimeFormat {
    static supportedLocalesOf(locales, options) {
      return super.supportedLocalesOf(locales, options).filter(tag => tag !== 'my');
    }
  } } });
  const my = createBaseContext(withoutBurmese, 'my');
  my.window.JournalClock.seed({ tz: 'America/Denver', label: 'Denver' });
  my.window.JournalClock.setNow(() => Date.parse('2026-10-20T18:00:00.000Z'));
  vm.runInContext(dateFormatSrc, my, { filename: 'date_format.js' });
  vm.runInContext(dateNavSrc, my, { filename: 'date-nav.js' });
  const wednesday = my.window.JournalI18n.render('journal.window.date.weekdays.wednesday');
  assert.ok(my.window.DateNav.headingLabel('20260930').startsWith(wednesday));
  assert.ok(my.window.JournalFormat.dayFull('20260930').startsWith(
    my.window.JournalI18n.render('journal.window.date.weekdays.short.wed')));

  // The source pages' dates hold to the journal's zone, not the browser's.
  zh.URLSearchParams = URLSearchParams;
  vm.runInContext(asset('sources', 'selective_sync_frame.js'), zh, { filename: 'selective_sync_frame.js' });
  const frame = zh.window.SolSelectiveSync;
  zh.window.JournalClock.seed({ tz: 'America/Denver' });
  assert.strictEqual(frame.relativeTime('2026-12-30T23:00Z', Date.parse('2027-01-01T01:00Z')),
    zh.window.JournalI18n.render('journal.window.date.yesterday'));
  assert.strictEqual(frame.formatFullDate('2024-03-01T00:00:00Z', 'America/Denver'),
    calendarDay({ month: 'long', year: 'numeric' }).format(Date.UTC(2024, 1, 29)));
  assert.strictEqual(frame.formatFullDate('2024-03-01', 'America/Denver'),
    calendarDay({ month: 'long', year: 'numeric' }).format(Date.UTC(2024, 2, 1)));
  const now = Date.parse('2026-10-20T18:00:00.000Z');
  const minutes = zh.window.JournalI18n.render('journal.window.shared.status.pane.age.elapsed.minute', [['quantity', 5], ['count', '5']]);
  assert.strictEqual(frame.relativeTime(now - 5 * 60000, now, 'America/Denver'), minutes);
}

// Dates set into sentences, in the reader's language.
{
  const asset = (...parts) => fs.readFileSync(path.join(crateDir, 'assets', ...parts), 'utf8');
  const inLanguage = (lang) => {
    const context = createBaseContext(undefined, lang);
    context.window.JournalClock.seed({ tz: 'America/Denver', label: 'Denver' });
    context.window.JournalClock.setNow(() => Date.parse('2026-10-21T04:00:00.000Z')); // still the 20th in Denver
    vm.runInContext(asset('static', 'date_format.js'), context, { filename: 'date_format.js' });
    for (const file of ['date-nav.js', 'device_card.js']) vm.runInContext(asset('static', file), context, { filename: file });
    return context.window;
  };

  // German and Indonesian keep a weekday's capital; these others are lower case there.
  const keepsCapitals = (lang) => ['de', 'id'].includes(lang);
  for (const lang of ['de', 'id', 'it', 'fr', 'en']) {
    const { JournalI18n, JournalFormat } = inLanguage(lang);
    const friday = JournalI18n.render('journal.window.date.weekdays.friday');
    assert.strictEqual(JournalI18n.dateInSentence(JournalFormat.day('20261016')),
      keepsCapitals(lang) ? friday : friday.toLowerCase(), lang);
  }

  // A narrow column leaves the weekday out and keeps the year. Days this week
  // are still said by name.
  for (const [lang, last, week] of [['en', "Dec 31 '25", 'Friday'], ['de', '31. Dez. 2025', 'Freitag']]) {
    const { JournalFormat } = inLanguage(lang);
    const short = (day) => JournalFormat.day(day, undefined, { weekday: false });
    assert.strictEqual(short('20251231'), last);
    assert.strictEqual(short('20261016'), week);
    assert.ok(JournalFormat.day('20251231').length > last.length);
  }

  // So does the day a device was paired.
  for (const lang of ['de', 'id', 'fr']) {
    const day = new Intl.DateTimeFormat(lang, { month: 'short', day: 'numeric', year: 'numeric', timeZone: 'UTC' }).format(Date.UTC(2026, 9, 2));
    assert.strictEqual(inLanguage(lang).SolDeviceCard.formatExplicitDate('2026-10-02T12:00:00Z', 'UTC'), keepsCapitals(lang) ? day : day.toLowerCase());
  }

  // What erases says which kind of day it is, and always carries a real date.
  for (const lang of ['de', 'en']) {
    const { JournalI18n, JournalFormat } = inLanguage(lang);
    for (const [day, when] of [['20261020', 'today'], ['20261021', 'tomorrow'], ['20261022', 'date'], ['20261019', 'date']]) {
      const args = Object.fromEntries(JournalFormat.eraseArgs(day));
      assert.deepStrictEqual(args, { when, erase_day: JournalI18n.dateInSentence(JournalFormat.dayFull(day)) }, `${lang} ${day}`);
      assert.match(args.erase_day, new RegExp(`\\b${Number(day.slice(6))}\\b`));
    }
  }

  // A sentence that expects a date gets one with its time, however near the day.
  for (const lang of ['de', 'en']) {
    const { JournalI18n, JournalFormat } = inLanguage(lang);
    for (const [at, day, near] of [['2026-10-20T20:00:00Z', '20261020', 'today'], ['2026-10-19T20:00:00Z', '20261019', 'yesterday']]) {
      const word = JournalI18n.render(`journal.window.date.${near}`);
      const dated = JournalFormat.datedTimestamp(at);
      assert.ok(JournalFormat.relativeTimestamp(at).includes(word), `${lang} ${day}`);
      assert.ok(!dated.includes(word), dated);
      assert.ok(dated.includes(JournalFormat.dayFull(day)), dated);
      assert.ok(dated.includes(JournalFormat.time(at)), dated);
    }
  }

  // The date picker's range has a date at each end, today included.
  for (const lang of ['de', 'en']) {
    const { DateNav } = inLanguage(lang);
    assert.notStrictEqual(DateNav.dateLabel('20261020'), DateNav.headingLabel('20261020'), lang);
    assert.match(DateNav.dateLabel('20261020'), /\b20\b/);
  }

  // A stored "march 2011" reads in the reader's language; English and any
  // other text stay as they are.
  const march = new Intl.DateTimeFormat('de', { month: 'long', year: 'numeric', timeZone: 'UTC' }).format(Date.UTC(2011, 2, 1));
  assert.strictEqual(inLanguage('de').JournalFormat.namedMonth('march 2011'), march);
  assert.strictEqual(inLanguage('en').JournalFormat.namedMonth('march 2011'), 'march 2011');
  assert.strictEqual(inLanguage('de').JournalFormat.namedMonth('some time ago'), 'some time ago');

  // A range follows the language's order. English is the view's own.
  const range = (lang) => inLanguage(lang).JournalI18n.formatDateRange(
    new Date(2026, 4, 3), new Date(2026, 4, 8), { month: 'short', day: 'numeric' });
  assert.strictEqual(range('en'), null);
  assert.strictEqual(range('de'), new Intl.DateTimeFormat('de', { month: 'short', day: 'numeric' })
    .formatRange(new Date(2026, 4, 3), new Date(2026, 4, 8)));
  assert.ok(!/0\d/.test(range('it')), range('it'));

  // Italian shortens an article before a slot whose number starts with a
  // vowel, and changes nothing the slot holds.
  const italian = createBaseContext(undefined, 'it');
  const shown = italian.window.JournalI18n.render('journal.window.thinking.lane.switch.keep.current', [['current_setup', '8 marzo']]);
  assert.ok(shown.includes('\u20688 marzo\u2069'), 'a filled slot opens with an isolation mark');
  // A space a message protects is a filled slot of its own.
  assert.ok(inLanguage('de').DateNav.weekControlLabel('20261008').includes('\u2068 \u2069'));
  const bundleAsIs = { messageIds: [], render: (_locale, message) => message };
  const elided = (lang, message) => {
    const context = createBaseContext(undefined, lang);
    context.SolstoneI18nBundles = { ...context.SolstoneI18nBundles, 'journal-window': bundleAsIs };
    vm.runInContext(copySrc, context, { filename: 'convey_copy.js' });
    return context.window.JournalI18n.render(message);
  };
  const slot = (value) => `\u2068${value}\u2069`;
  for (const [written, read] of [
    [`dal ${slot('8 marzo')}`, `dall'${slot('8 marzo')}`],
    [`del\u00a0${slot(slot('11 marzo'))}`, `dell'${slot(slot('11 marzo'))}`],
    [`Il ${slot('8')}`, `L'${slot('8')}`],
    [`del${slot(' ')}${slot('8')}`, `dell'${slot('8')}`],
    [`pieno al ${slot('80')}%`, `pieno all'${slot('80')}%`],
  ]) {
    assert.strictEqual(elided('it', written), read);
    assert.strictEqual(elided('de', written), written);
  }
  for (const same of [
    ...['1', '7', '18', '110', '118'].map((day) => `il ${slot(`${day} marzo`)}`),
    `del${slot(' ')}${slot('18')}`, `nota: ${slot('dal 8 marzo')}`, `canal ${slot('8')}`, 'il 8 marzo',
  ]) assert.strictEqual(elided('it', same), same);

  // A short date that ends in its own stop also ends the sentence. The same
  // message keeps its stop after a word.
  const french = inLanguage('fr');
  const ending = (when) => french.JournalI18n.render('journal.window.health.integrity.meta.checked.none', [['when', when]]);
  const shortDay = french.JournalI18n.dateInSentence(french.JournalFormat.dayFull('20261202'));
  assert.ok(shortDay.endsWith('.'), shortDay);
  assert.ok(ending(shortDay).endsWith(slot(shortDay)), ending(shortDay));
  const today = french.JournalI18n.render('journal.window.date.today');
  assert.ok(ending(today).endsWith(`${slot(today)}.`), ending(today));
  for (const [written, read] of [
    [`au ${slot('2 déc.')}.`, `au ${slot('2 déc.')}`],
    [`${slot(slot('2:05 p.m.'))}. otra frase`, `${slot(slot('2:05 p.m.'))} otra frase`],
    [`${slot('dez.')}.${slot(' ')}mais`, `${slot('dez.')}${slot(' ')}mais`],
  ]) assert.strictEqual(elided('fr', written), read);
  for (const same of [
    `au ${slot('23 mai')}.`, `${slot('2 déc. 2025')}.`, `${slot('a.')}.enabled`, `${slot('a.')}.2`,
    `${slot('a.')}...`, `(${slot('2 déc.')}).`, `${slot('2 déc.')} .`, 'déc..',
  ]) assert.strictEqual(elided('fr', same), same);

  // Korean keeps a value and its ending in one word, so Chrome can't split it.
  // The message's own stop still goes first, and a right-to-left name keeps
  // the marks that keep its order. A draft language has no bundle here, so the
  // page starts in English.
  const korean = (render) => {
    const context = createBaseContext(undefined, 'en');
    context.document.documentElement.lang = 'ko';
    context.SolstoneI18nBundles = { ...context.SolstoneI18nBundles, 'journal-window': { messageIds: [], render } };
    vm.runInContext(copySrc, context, { filename: 'convey_copy.js' });
    return context.window.JournalI18n;
  };
  for (const [written, read] of [
    [`${slot('노트북')} · ${slot('5')}개월 동안`, '노트북 · 5개월 동안'],
    [`${slot('2:05 p.m.')}. 끝`, '2:05 p.m. 끝'],
    [`${slot('מחשב')}에서`, `${slot('מחשב')}에서`],
  ]) assert.strictEqual(korean((_locale, message) => message).render(written), read);
  // A link or a button holds its place with a mark of its own, which is not a
  // right-to-left letter, so a sentence with one is joined too.
  const link = {};
  const parts = korean((_locale, _id, args) => `${slot('5')}줄은 ${slot(Object.fromEntries(args).link)}에서`)
    .renderMarkup('any', [], { fixed: { link } });
  assert.deepStrictEqual([...parts], ['5줄은 ', link, '에서']);
}

// A figure keeps the digits `toFixed` gives it and takes the reader's own mark.
for (const [locale, written] of [['en-US', '1234.5'], ['de', '1234,5'], ['fr', '1234,5'], ['pt-BR', '1234,5'], ['hi', '1234.5']]) {
  const page = journalContext({ JOURNAL_LOCALE: locale, document: { documentElement: { lang: locale } } });
  assert.strictEqual(page.JournalI18n.decimal(1234.46, 1), written, locale);
}

console.log(`CLOCK CASES: ${passedCases} passed`);
