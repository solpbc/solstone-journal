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
  `  window.__today = { renderTodayHtml, PULSE_URL, BRIEFING_URL };
${EXPORT_ANCHOR}`,
);

function mount(hash = '') {
  const document = {
    readyState: 'loading',
    addEventListener() {},
    querySelector() { return null; },
  };
  const window = { createViewReady: () => () => {},
    location: { href: '', hash },
    document,
    addEventListener() {},
    JournalFormat: { time: () => '12:00 PM' },
  };
  window.window = window;
  document.defaultView = window;
  vm.runInNewContext(withViewRuntime(source), { window, document, console }, { filename: 'home.js' });
  return window.__today;
}

const { renderTodayHtml, PULSE_URL, BRIEFING_URL } = mount();
assert(renderTodayHtml, 'renderTodayHtml exported');

// A concurrent pair: both rows render, each with its own source element
// carrying the server's label. A row without a label gets no source element.
const html = renderTodayHtml({
  activities: [
    { id: 'a', day: '20260602', facet: 'work', display_time: '2026-06-02T12:00:00+00:00', description: 'first half', source_label: 'SOURCE-A' },
    { id: 'b', day: '20260602', facet: 'work', display_time: '2026-06-02T12:01:00+00:00', description: 'second half', source_label: 'SOURCE-<b>' },
    { id: 'c', day: '20260602', facet: 'work', display_time: '2026-06-02T09:00:00+00:00', description: 'alone' },
    { id: 'd', day: '20260602', facet: 'work', display_time: '2026-06-02T08:00:00+00:00', description: 'blank label', source_label: '  ' },
  ],
});

const rows = html.split('<a class="pulse-activity"').slice(1);
assert.strictEqual(rows.length, 4, html);
assert(rows[0].includes('href="/app/activities/20260602?facet=work#work/a"'), rows[0]);
assert(rows[0].includes('first half<span class="pulse-activity-source">SOURCE-A</span>'), rows[0]);
assert(rows[1].includes('href="/app/activities/20260602?facet=work#work/b"'), rows[1]);
assert(rows[1].includes('<span class="pulse-activity-source">SOURCE-&lt;b&gt;</span>'), rows[1]);
assert(rows[2].includes('href="/app/activities/20260602?facet=work#work/c"'), rows[2]);
assert(!rows[2].includes('pulse-activity-source'), rows[2]);
assert(rows[3].includes('href="/app/activities/20260602?facet=work#work/d"'), rows[3]);
assert(!rows[3].includes('pulse-activity-source'), rows[3]);

assert(html.includes('href="/app/activities/" data-copy-key="home-today-link"'));

const emptyHtml = renderTodayHtml({});
assert(!emptyHtml.includes('home-today-link'), 'no link to a list with nothing in it');

assert.strictEqual(PULSE_URL, '/app/home/api/pulse');
assert.strictEqual(BRIEFING_URL, '/app/home/api/briefing');
const demo = mount('#today=2025-10-22T15:30');
assert.strictEqual(demo.PULSE_URL, PULSE_URL + '?today=2025-10-22T15:30');
assert.strictEqual(demo.BRIEFING_URL, BRIEFING_URL + '?today=2025-10-22T15:30');
const walk = [{ id: 'a', facet: 'work', description: 'a walk' }];
assert(demo.renderTodayHtml({ today: '20251022', now: '2025-10-22T15:30:00.000000', activities: walk })
  .includes('href="/app/activities/20251022"'));
assert(demo.renderTodayHtml({ today: '20261117', now: '2026-11-17T15:30:00.000000', activities: walk })
  .includes('href="/app/activities/"'));
assert.strictEqual(mount('#today=bad').PULSE_URL, PULSE_URL);

// Facet marks on Home: chips always carry facet titles and marks; activity rows
// carry facet marks only when more than one enabled facet exists.
function mountWithFacetMarks() {
  const document = {
    readyState: 'loading',
    addEventListener() {},
    querySelector() { return null; },
  };
  const window = {
    createViewReady: () => () => {},
    location: { href: '', hash: '' },
    document,
    addEventListener() {},
    JournalFormat: { time: () => '12:00 PM' },
    ConveyFacetMark: {
      html: (facet, size) => `<span class="facet-mark facet-mark--${size}" data-mark="${facet.icon || facet.emoji || 'dot'}"></span>`,
    },
  };
  window.window = window;
  document.defaultView = window;
  vm.runInNewContext(withViewRuntime(source), { window, document, console }, { filename: 'home.js' });
  return window.__today.renderTodayHtml;
}

const renderWithMarks = mountWithFacetMarks();
const oneFacetHtml = renderWithMarks({
  facets: { 'side-project': { title: 'Side Project', color: '#ffcc33', emoji: '🧪', icon: '', muted: false } },
  facet_data: { 'side-project': { minutes: 35 } },
  activities: [{ id: '1', day: '20260602', facet: 'side-project', display_time: '2026-06-02T12:00:00+00:00', description: 'sketched parser' }],
});
const oneRow = oneFacetHtml.split('<a class="pulse-activity"')[1].split('</a>')[0];
assert(!oneRow.includes('facet-mark'), 'single-facet activity rows stay uncluttered');
assert(oneFacetHtml.includes('Side Project · 35m') && !oneFacetHtml.includes('side-project · 35m'), 'facet chip uses facet title instead of raw slug');
assert(oneFacetHtml.includes('data-mark="🧪"'), 'facet chip renders facet mark even on a single-facet journal');

const multiFacetHtml = renderWithMarks({
  facets: {
    consulting: { title: 'Consulting', color: '#e8913a', emoji: '', icon: 'briefcase', icon_svg: '<svg></svg>', muted: false },
    'side-project': { title: 'Side Project', color: '#ffcc33', emoji: '🧪', icon: '', muted: false },
  },
  facet_data: { consulting: { minutes: 95 }, 'side-project': { minutes: 35 } },
  activities: [{ id: '1', day: '20260602', facet: 'consulting', display_time: '2026-06-02T12:00:00+00:00', description: 'review' }],
});
const multiRow = multiFacetHtml.split('<a class="pulse-activity"')[1].split('</a>')[0];
assert(multiRow.includes('data-mark="briefcase"'), 'multi-facet activity rows show the facet mark');

// Inline backticks in activity descriptions render as escaped inline <code> spans.
const backtickHtml = renderTodayHtml({
  activities: [{
    id: 'bt1',
    day: '20260602',
    facet: 'work',
    display_time: '2026-06-02T12:00:00+00:00',
    description: 'Checked `svc:alpha` and `<script>` tags',
  }],
});
assert(backtickHtml.includes('<code class="pulse-activity-code">svc:alpha</code>'), backtickHtml);
assert(backtickHtml.includes('<code class="pulse-activity-code">&lt;script&gt;</code>'), backtickHtml);
assert(!backtickHtml.includes('<script>'), backtickHtml);
