// SPDX-License-Identifier: AGPL-3.0-only
// Copyright (c) 2026 sol pbc

import { start, el, meta, button, select, status, pages, range, header, dateLabel } from './view.js';

start(['speakers', 'transcriptLines'], async (root, api, to) => {
  const from = to.slice(0, 8) + '01';
  const counts = await pages(api, 'speakers', { from, to });
  const people = counts.items.filter((p) => p.id !== 'owner').sort((a, b) => b.lines - a.lines);
  header(root, range(from, to), 'transcript lines');
  if (counts.partial) status(root, 'some counts may be incomplete');
  if (!people.length) {
    if (!counts.partial) status(root, 'no other speakers this month');
    return;
  }
  const list = el(root, 'div'),
    detail = el(root, 'div', '', 'excerpt');
  const names = people.map((p) => (p.id === 'unknown' ? 'unknown speakers' : p.name));
  const quotes = new Map();
  let current = 0;
  function show(i) {
    current = i;
    select(list, i);
    detail.replaceChildren();
    const p = people[i],
      line = quotes.get(p.id);
    meta(detail, [names[i], line && dateLabel(line.day), line?.time].filter(Boolean).join(' · '));
    if (line) el(detail, 'blockquote', '"' + line.text + (line.truncated ? '…' : '') + '"');
    const handle = p.latest_open_handle || line?.open_handle;
    if (handle)
      button(
        detail,
        p.latest_open_handle && !counts.partial
          ? 'open latest transcript in the app'
          : 'open a transcript in the app',
        async () => {
          try {
            await api.openRecord(handle);
          } catch {
            note.textContent = "couldn't open this transcript";
          }
        },
        'action',
      );
    const note = status(detail);
  }
  people.forEach((p, i) => {
    const b = button(
      list,
      '',
      () => {
        show(i);
        detail.scrollIntoView({ block: 'nearest' });
      },
      'speaker',
    );
    el(b, 'span', names[i]);
    el(b, 'strong', p.lines.toLocaleString());
    const bar = el(b, 'div', '', p.id === 'unknown' ? 'bar unknown' : 'bar');
    el(bar, 'i').style.width = (100 * p.lines) / people[0].lines + '%';
  });
  // Counts and the last transcript remain usable even on very busy months.
  show(0);
  try {
    const sample = await pages(api, 'transcriptLines', { from, to }, 3);
    for (const line of sample.items) quotes.set(line.speaker_id, line);
    if (sample.partial) meta(root, 'only some excerpts are available');
    show(current);
  } catch {
    meta(root, 'excerpts unavailable');
  }
});
