// SPDX-License-Identifier: AGPL-3.0-only
// Copyright (c) 2026 sol pbc

const assert = require('assert');
const fs = require('fs');
const path = require('path');
const vm = require('vm');
const { withViewRuntime, EXPORT_ANCHOR } = require('./view_runtime');

const manifestDir = process.argv[2];
if (!manifestDir) throw new Error('manifest directory required');

let source = fs.readFileSync(path.join(manifestDir, 'assets/home.js'), 'utf8');
source = source.replace(
  EXPORT_ANCHOR,
  `  window.__home = { renderNarrativeHtml, briefingPlaceholderHtml, renderYesterdaySideHtml, renderWeeklyReflectionHtml, writtenAtTime };
${EXPORT_ANCHOR}`,
);

const location = { href: '' };
const document = {
  readyState: 'loading',
  addEventListener() {},
  querySelector() { return null; },
  getElementById() { return null; },
};
const window = { createViewReady: () => () => {},
  location,
  document,
  addEventListener() {},
};
window.window = window;
document.defaultView = window;

vm.runInNewContext(withViewRuntime(source), { window, document, console }, { filename: 'home.js' });
const { renderNarrativeHtml, briefingPlaceholderHtml, renderYesterdaySideHtml, renderWeeklyReflectionHtml, writtenAtTime } = window.__home;
assert(renderNarrativeHtml, 'renderNarrativeHtml exported');
assert(briefingPlaceholderHtml, 'briefingPlaceholderHtml exported');
assert(renderWeeklyReflectionHtml, 'renderWeeklyReflectionHtml exported');

// Weekly reflection card assertions with AppServices unset
const weekWithMemory = renderWeeklyReflectionHtml({
  latest_weekly_reflection: {
    state: 'week',
    title: 'week of august 10',
    url: '/app/home/week/20260810',
    memory: 'a kept line',
    memory_day: 'wed 12',
    empty: null
  }
});
assert(weekWithMemory.includes('your week'), 'contains your week');
assert(weekWithMemory.includes('week of august 10'), 'contains title');
assert(weekWithMemory.includes('a kept line'), 'contains memory text');
assert(weekWithMemory.includes('wed 12'), 'contains the day it is from');
assert(weekWithMemory.includes('open your week →'), 'contains open link');

const weekEmpty = renderWeeklyReflectionHtml({
  latest_weekly_reflection: {
    state: 'week',
    title: 'week of august 10',
    url: '/app/home/week/20260810',
    memory: null,
    empty: 'nothing from this week is showing.'
  }
});
assert(weekEmpty.includes('nothing from this week is showing.'), 'contains empty sentence');
assert(weekEmpty.includes('open your week →'), 'contains open link');
assert.strictEqual(weekEmpty.includes('a kept line'), false, 'does not contain memory');

const weekBothNull = renderWeeklyReflectionHtml({
  latest_weekly_reflection: {
    state: 'week',
    title: 'week of august 10',
    url: '/app/home/week/20260810',
    memory: null,
    empty: null
  }
});
assert(weekBothNull.includes('your week'), 'contains your week');
assert(weekBothNull.includes('open your week →'), 'contains open link');
assert.strictEqual(weekBothNull.includes('nothing from this week is showing.'), false, 'does not contain empty sentence');

const weekMemoryMarkdown = renderWeeklyReflectionHtml({
  latest_weekly_reflection: {
    state: 'week',
    title: 'week of august 10',
    url: '/app/home/week/20260810',
    memory: null,
    empty: null,
    memory_markdown: 'should not appear'
  }
});
assert.strictEqual(weekMemoryMarkdown.includes('should not appear'), false, 'does not contain memory_markdown');

const weekUnreadable = renderWeeklyReflectionHtml({
  latest_weekly_reflection: {
    state: 'unreadable',
    line: "the week of september 20 couldn't be read."
  }
});
assert(weekUnreadable.includes("the week of september 20 couldn&#39;t be read.") || weekUnreadable.includes("the week of september 20 couldn't be read."), 'contains unreadable line');
assert.strictEqual(weekUnreadable.includes('open your week'), false, 'does not contain open your week');

const weekUnchecked = renderWeeklyReflectionHtml({
  latest_weekly_reflection: {
    state: 'unchecked',
    line: "your week couldn't be checked."
  }
});
assert(weekUnchecked.includes("your week couldn&#39;t be checked.") || weekUnchecked.includes("your week couldn't be checked."), 'contains unchecked line');

const weekFirst = renderWeeklyReflectionHtml({
  latest_weekly_reflection: {
    state: 'first',
    line: 'your first week comes on monday.'
  }
});
assert(weekFirst.includes('your first week comes on monday.'), 'contains first week line');

// A day with no audio in it yet is not a fault, so it offers no fault recovery:
// the health page is green and sending the owner there teaches them to ignore
// recovery links.
const emptyDay = renderNarrativeHtml({ narrative_content: null, segment_count: 0 });
assert(emptyDay.includes('nothing written up from today yet.'), emptyDay);
assert.strictEqual(emptyDay.includes('/app/health'), false, emptyDay);
assert.strictEqual(emptyDay.includes('check system health'), false, emptyDay);

// The same is said once audio is in: the owner has nothing else to do or know.
assert.strictEqual(renderNarrativeHtml({ narrative_content: null, segment_count: 4 }), emptyDay);

// The yesterday side never renders empty: any hour with no account and no
// not-yet state says it wasn't written up, with the run. X-04.
for (const phase of ['eod', 'active', 'missing']) {
  const html = briefingPlaceholderHtml(
    { phase, exists: false },
    { briefing_lateness: { late: true, late_hours: 1 }, briefing_analysis_day: '20260906' },
  );
  assert(html.includes('/app/thinking/#runs/20260906/morning_briefing'), `${phase}: ${html}`);
  assert(html.includes('pulse-briefing-status-link'), `${phase}: ${html}`);
}
assert.strictEqual(briefingPlaceholderHtml({ phase: 'pending', exists: true }, {}), '');

// Being written: one line, no link. Late: the run linked.
const pending = briefingPlaceholderHtml({ phase: 'pending', exists: false }, { briefing_lateness: { late: false } });
assert(pending.includes('pulse-briefing-placeholder'), pending);
assert.strictEqual(pending.includes('<a'), false, pending);
const late = briefingPlaceholderHtml(
  { phase: 'pending', exists: false },
  { briefing_lateness: { late: true, late_hours: 3 }, today: '20260906', briefing_analysis_day: '20260905' },
);
assert(late.includes('3h'), late);
assert(late.includes('/app/thinking/#runs/20260905/morning_briefing'), late);
assert.strictEqual(/\bI\b|I'm|\bmy\b/.test(late), false, late);

// Before the nightly run's first chance, the side says when, never "late" or
// "wasn't written" (the day-0 rule), and a saved lane says which.
for (const phase of ['awaiting_engine', 'first_night', 'first_night_empty']) {
  const html = briefingPlaceholderHtml({ phase, exists: false }, { briefing_lateness: { late: true, late_hours: 3 } });
  assert(html.includes('pulse-briefing-placeholder'), `${phase}: ${html}`);
  assert.strictEqual(html.includes('late'), false, html);
  assert.strictEqual(html.includes('<a'), false, html);
}
assert.notStrictEqual(
  briefingPlaceholderHtml({ phase: 'awaiting_engine', exists: false, saved_lane: 'local' }, {}),
  briefingPlaceholderHtml({ phase: 'awaiting_engine', exists: false }, {}),
);

// An account shows its yesterday section, when it was written and how. It
// never shows a forecast or the dropped needs-attention section.
const ready = renderYesterdaySideHtml(
  {
    phase: 'eod', exists: true, analysis_day: '20261023',
    meta: { generated: '2026-10-24T07:12:00' },
    sections: { yesterday: '- a steady morning.', your_day: 'a planned call.', needs_attention: '- a pipeline gap' },
  },
  { briefing_analysis_day: '20261023' },
);
assert(ready.includes('a steady morning.'), ready);
assert(ready.includes('pulse-briefing-body'), ready);
assert(ready.includes('/app/thinking/#runs/20261023/morning_briefing'), ready);
assert(ready.includes('7:12'), ready);
assert.strictEqual(ready.includes('a planned call.'), false, ready);
assert.strictEqual(ready.includes('a pipeline gap'), false, ready);
assert.strictEqual(ready.includes('pulse-briefing-status-link'), false, ready);

// With the run that wrote it stored, "how this was written" opens that run. A
// missing account has no writer, so its links stay on the list.
const written = renderYesterdaySideHtml(
  { phase: 'eod', exists: true, analysis_day: '20261023', run: '1794436971417', sections: { yesterday: '- a steady morning.' } },
  { briefing_analysis_day: '20261023' },
);
assert(written.includes('href="/app/thinking/#runs/run/1794436971417"'), written);
assert(!written.includes('#runs/20261023/'), written);
assert(!briefingPlaceholderHtml({ phase: 'eod', exists: false, run: '1794436971417' }, { briefing_analysis_day: '20261023' })
  .includes('#runs/run/'));

// An account whose yesterday section is empty is still an account: it says
// so plainly, with its run, and never "wasn't written up".
const quiet = renderYesterdaySideHtml(
  { phase: 'active', exists: true, analysis_day: '20261023', meta: null, sections: {} },
  { briefing_analysis_day: '20261023' },
);
assert(quiet.includes('pulse-briefing-placeholder'), quiet);
assert(quiet.includes('pulse-tell-more'), quiet);
assert.strictEqual(quiet.includes('pulse-briefing-status-link'), false, quiet);

// The day's body lines sit after the briefing and its stamp, under their own
// label, and never inside what the briefing wrote. A day with no briefing
// keeps its placeholder and still shows them; a day with none shows nothing.
const lines = [
  { name: 'running', start: { time: '07:00', date: null }, end: { time: '07:40', date: null },
    distance: '5.0 km', from: ['Synthetic Watch', '<b>Ring</b>'], logged: false, part_removed: false },
  { name: 'sleep', start: { time: '22:10', date: null }, end: { time: '06:20', date: '20261024' },
    distance: null, from: ['Synthetic Watch'], logged: false, part_removed: true },
  { name: 'mindfulness', start: { time: '07:00', date: null }, end: { time: '07:10', date: null },
    distance: null, from: [], logged: true, part_removed: false },
];
const withBody = renderYesterdaySideHtml(
  {
    phase: 'eod', exists: true, analysis_day: '20261023',
    meta: { generated: '2026-10-24T07:12:00' },
    sections: { yesterday: '- a steady morning.' },
    body: lines,
  },
  { briefing_analysis_day: '20261023' },
);
// Every time on the panel is said one way: the briefing's stamp and the lines.
const clock = (h, m) => new Date(2000, 0, 1, h, m).toLocaleString(window.JournalI18n.formatLocale, { hour: 'numeric', minute: '2-digit' });
assert(withBody.includes('from your devices and apps'), withBody);
assert(withBody.includes('running, ' + clock(7, 0) + ' to ' + clock(7, 40) + ', 5.0 km, from Synthetic Watch and &lt;b&gt;Ring&lt;/b&gt;.'), withBody);
assert(withBody.includes('sleep, ' + clock(22, 10) + ' to ' + clock(6, 20) + ' on oct 24, from Synthetic Watch, part of it removed.'), withBody);
assert(withBody.includes('mindfulness, ' + clock(7, 0) + ' to ' + clock(7, 10) + ', which you logged.'), withBody);
assert(withBody.indexOf(clock(7, 12)) < withBody.indexOf('from your devices and apps'), withBody);
assert.strictEqual(withBody.includes('<b>Ring</b>'), false, withBody);
const notYet = renderYesterdaySideHtml(
  { phase: 'eod', exists: false, analysis_day: '20261023', meta: null, sections: {}, body: lines },
  { briefing_analysis_day: '20261023' },
);
assert(notYet.includes('running, '), notYet);
assert.strictEqual(notYet.includes('written at'), false, notYet);
assert.strictEqual(ready.includes('from your devices and apps'), false, ready);

// A yesterday that owes no briefing: nothing on the side says one is late,
// pending, due or missing, and the lines stand alone. With none, it says only
// that there was nothing to write up.
const bodyOnly = renderYesterdaySideHtml(
  { phase: 'none_owed', exists: false, analysis_day: '20261023', meta: null, sections: {}, body: lines },
  { briefing_lateness: { late: true, late_hours: 3 }, briefing_analysis_day: '20261023' },
);
assert(bodyOnly.includes('running, '), bodyOnly);
assert.strictEqual(bodyOnly.includes('pulse-briefing-placeholder'), false, bodyOnly);
assert.strictEqual(/written|late|being|shows here|<a/.test(bodyOnly), false, bodyOnly);
const nothingOwed = renderYesterdaySideHtml(
  { phase: 'none_owed', exists: false, analysis_day: '20261023', meta: null, sections: {}, body: [] },
  { briefing_lateness: { late: true, late_hours: 3 }, briefing_analysis_day: '20261023' },
);
assert(nothingOwed.includes('nothing from yesterday to write up.'), nothingOwed);
assert.strictEqual(/late|being|shows here|<a/.test(nothingOwed), false, nothingOwed);
// A capture day whose briefing is late keeps saying so, lines or not.
const lateWithLines = renderYesterdaySideHtml(
  { phase: 'pending', exists: false, analysis_day: '20261023', meta: null, sections: {}, body: lines },
  { briefing_lateness: { late: true, late_hours: 3 }, briefing_analysis_day: '20261023' },
);
assert(lateWithLines.includes('3h late'), lateWithLines);
assert(lateWithLines.indexOf('3h late') < lateWithLines.indexOf('running, '), lateWithLines);

// The stamp is the journal's wall time: its hour and minute as written,
// whatever zone the browser is in.
assert(writtenAtTime('2026-10-24T07:12:00').includes('7:12'));
assert(writtenAtTime('2026-10-24T19:05:00').includes('7:05'));
assert.strictEqual(writtenAtTime(null), '');
assert.strictEqual(writtenAtTime('not a time'), '');

// The today side's account is named by its tab, not by the run that wrote
// it. X-03.
const live = renderNarrativeHtml({
  narrative_content: 'the morning remains steady.',
  narrative_header: 'pulse',
  segment_count: 4,
  today: '20260906',
});
assert.strictEqual(live.includes('pulse-section-header'), false, live);
assert.strictEqual(live.toLowerCase().includes('>pulse<'), false, live);
assert(live.includes('pulse-tell-more'), live);


assert(live.includes('href="/app/thinking/#runs/20260906/pulse"'), live);
const liveWritten = renderNarrativeHtml({
  narrative_content: 'the morning remains steady.',
  narrative_source: 'pulse',
  narrative_run: '1794436971417',
  today: '20260906',
});
assert(liveWritten.includes('href="/app/thinking/#runs/run/1794436971417"'), liveWritten);

const scopeBase = { narrative_content: 'current evidence', narrative_source: 'pulse', today: '20260907' };
const scoped = renderNarrativeHtml({...scopeBase, narrative_window: {segments: 2, activities: 1, input_segments: 10, input_activities: 4, since_ms: null, gaps: ['<missing>']}});
assert(scoped.includes('2 of 10') && scoped.includes('1 of 4'));
assert(scoped.includes('&lt;missing&gt;') && !scoped.includes('<missing>'));
assert(renderNarrativeHtml(scopeBase).includes('data-narrative-scope="unknown"'));
assert(renderNarrativeHtml({...scopeBase, narrative_window: {segments: -1}}).includes('data-narrative-scope="unknown"'));
assert(!renderNarrativeHtml({...scopeBase, narrative_source: 'flow'}).includes('data-narrative-scope'));

const firstBatch = renderNarrativeHtml({...scopeBase, narrative_window: {segments: 1, activities: 0, input_segments: 1, input_activities: 0, since_ms: 0, gaps: []}});
const clockSentence = window.JournalI18n.render('journal.window.home.narrative.coverage.clock');
assert(!firstBatch.includes(clockSentence), firstBatch);
const prevFormat = window.JournalFormat;
window.JournalFormat = { timestamp: (iso) => iso };
const laterBatch = renderNarrativeHtml({...scopeBase, narrative_window: {segments: 1, activities: 0, input_segments: 1, input_activities: 0, since_ms: 1700000000000, gaps: []}});
// An account of the day says so, and doesn't call itself anything less.
const dayWindow = {segments: 1, activities: 0, input_segments: 1, input_activities: 0, day_activities: 12, since_ms: 1700000000000, gaps: ['<missing>']};
const dayAccount = renderNarrativeHtml({...scopeBase, narrative_window: dayWindow});
// It says how many the day held only when it was written from fewer than that,
// and when the number was kept.
const unescaped = html => html.replaceAll('&#39;', "'").replaceAll('&quot;', '"').replaceAll('&amp;', '&');
const covers = (window_, key, args) => unescaped(renderNarrativeHtml({...scopeBase, narrative_window: {...dayWindow, ...window_}}))
  .includes(window.JournalI18n.render('journal.window.home.narrative.coverage.' + key, args));
const quantityOf = n => ['activity_quantity', window.JournalI18n.cardinalQuantity(n)];
const startTime = ['start_time', new Date(1700000000000).toISOString()];
const ofPart = [quantityOf(25), ['count', '12'], ['total', '25']];
const ofDay = [quantityOf(12), ['count', '12']];
assert(covers({day_total: 25}, 'day.part.since', [...ofPart, startTime]));
assert(covers({day_total: 25, since_ms: null}, 'day.part', ofPart));
assert(!covers({day_total: 25, since_ms: null}, 'day', ofDay));
for (const all of [{day_total: 12}, {}, {day_total: null}]) {
  assert(covers(all, 'day.since', [...ofDay, startTime]), JSON.stringify(all));
  assert(covers({...all, since_ms: null}, 'day', ofDay), JSON.stringify(all));
}
// Today's account says its hour. One left from another day says which day.
window.JournalFormat = { timestamp: (iso) => `day of ${iso}`, time: (iso) => `hour of ${iso}` };
const prevClock = window.JournalClock;
window.JournalClock = { today: () => '20260907', dayKey: (iso) => iso.slice(0, 10).replaceAll('-', '') };
const updated = (narrative_updated_at) => renderNarrativeHtml({...scopeBase, narrative_updated_at});
assert(updated('2026-09-07T09:00:00Z').includes('hour of 2026-09-07'));
assert(updated('2026-09-06T21:00:00Z').includes('day of 2026-09-06'));
window.JournalClock = prevClock;
window.JournalFormat = prevFormat;
assert(laterBatch.includes(clockSentence), laterBatch);
assert(dayAccount.includes('12') && dayAccount.includes(new Date(1700000000000).toISOString()), dayAccount);
assert(!dayAccount.includes(window.JournalI18n.render('journal.window.home.narrative.coverage.overlap')), dayAccount);
assert(dayAccount.includes('&lt;missing&gt;'), dayAccount);

const markdownCalls = [];
window.AppServices = {
  renderMarkdown(text) {
    markdownCalls.push(text);
    return `<span class="marker">${text}</span>`;
  },
};
const itemText = '- Review item with sol://20260901/100000_300 reference';
const rendered = renderYesterdaySideHtml(
  { phase: 'morning', exists: true, analysis_day: '20260905', meta: null, sections: { yesterday: itemText } },
  { briefing_analysis_day: '20260905' },
);
assert(rendered.includes('marker'), rendered);
assert.strictEqual(rendered.includes('data-yesterday-experiences'), false, 'zero yesterday experiences omits section');

// The shell's own way of writing a stretch of time.
vm.runInContext(
  fs.readFileSync(path.join(manifestDir, '../solstone-core-convey-shell/assets/static/date_format.js'), 'utf8'),
  vm.createContext({ window, Intl }),
);
const withExperiences = renderYesterdaySideHtml(
  {
    phase: 'morning',
    exists: true,
    analysis_day: '20260905',
    meta: null,
    sections: { yesterday: itemText },
    experiences: [{
      id: 'exp-1',
      primary_facet: 'household',
      anchor_day: '20260905',
      title: 'Dinner with neighbors',
      summary: 'Two hours over stew.',
      started_at: '2026-09-05T19:15:00',
      ended_at: '2026-09-05T21:45:00',
      href: '/app/experiences/20260905#household/exp-1',
    }],
  },
  { briefing_analysis_day: '20260905', facets: { household: { title: 'Household', color: '#e8913a' } } },
);
assert(withExperiences.includes('data-yesterday-experiences'), withExperiences);
assert(withExperiences.includes(`${writtenAtTime('2026-09-05T19:15:00').replace(/\s?PM$/, '')}–${writtenAtTime('2026-09-05T21:45:00')}`), withExperiences);
assert(withExperiences.includes('/app/experiences/20260905#household/exp-1'), withExperiences);
assert(withExperiences.indexOf('pulse-briefing-body') < withExperiences.indexOf('data-yesterday-experiences'), 'daily summary sits above experiences on yesterday');
assert(!withExperiences.includes('pulse-briefing-waiting'), 'a day that lacks no words says nothing about them');
const quietWithExperiences = renderYesterdaySideHtml(
  {
    phase: 'active',
    exists: true,
    analysis_day: '20260905',
    meta: null,
    sections: {},
    experiences: [{
      id: 'exp-1',
      primary_facet: 'household',
      anchor_day: '20260905',
      title: 'Dinner with neighbors',
      summary: 'Two hours over stew.',
      started_at: '2026-09-05T19:15:00',
      ended_at: '2026-09-05T21:45:00',
      href: '/app/experiences/20260905#household/exp-1',
    }],
  },
  { briefing_analysis_day: '20260905', facets: { household: { title: 'Household', color: '#e8913a' } } },
);
assert(quietWithExperiences.indexOf('pulse-briefing-placeholder') < quietWithExperiences.indexOf('data-yesterday-experiences'), 'empty daily summary placeholder and link sit above experiences');
assert(quietWithExperiences.includes('pulse-tell-more'), quietWithExperiences);
const noneOwedWithExperiences = renderYesterdaySideHtml(
  {
    phase: 'none_owed',
    exists: false,
    analysis_day: '20260905',
    meta: null,
    sections: {},
    experiences: [{
      id: 'exp-1',
      primary_facet: 'household',
      anchor_day: '20260905',
      title: 'Dinner with neighbors',
      summary: 'Two hours over stew.',
      started_at: '2026-09-05T19:15:00',
      ended_at: '2026-09-05T21:45:00',
      href: '/app/experiences/20260905#household/exp-1',
    }],
  },
  { briefing_analysis_day: '20260905', facets: { household: { title: 'Household', color: '#e8913a' } } },
);
assert(noneOwedWithExperiences.includes('<div class="pulse-briefing" id="pulse-briefing" data-phase="none_owed"><div class="pulse-yesterday-experiences"'), 'none_owed with experiences renders experiences as first child');
const withoutWords = renderYesterdaySideHtml(
  {
    phase: 'morning', exists: true, analysis_day: '20260905', meta: null,
    sections: { yesterday: itemText }, experiences: [],
    waiting_speech: { entries: 2, language: '한국어', tag: 'ko' },
  },
  { briefing_analysis_day: '20260905', facets: {} },
);
const waitingLine = /<p class="pulse-briefing-waiting">(.*?)<\/p>/.exec(withoutWords);
assert(waitingLine && waitingLine[1].includes('2') && waitingLine[1].includes('<span lang="ko">한국어</span>'), withoutWords);
assert(markdownCalls.includes(itemText), 'renderMarkdown called with the yesterday section');
assert(rendered.includes(`<span class="marker">${itemText}</span>`), rendered);

console.log('narrative and briefing render contract passed');
