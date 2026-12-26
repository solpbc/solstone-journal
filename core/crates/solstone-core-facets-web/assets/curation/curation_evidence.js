// SPDX-License-Identifier: AGPL-3.0-only
// Copyright (c) 2026 sol pbc

(function (global) {
  'use strict';

  // --- owner-facing strings ---
  const META_SEPARATOR = ' · ';
  // --- end owner-facing strings ---

  const escapeHtml = global.AppServices.escapeHtml;

  function samplesFor(item) {
    const samples = item?.evidence?.samples;
    return Array.isArray(samples) ? samples : [];
  }

  function totalCountFor(item, sampleCount) {
    const count = Math.trunc(Number(item?.evidence?.count));
    return Number.isFinite(count) && count > sampleCount ? count : sampleCount;
  }

  function countArgs(name, value) {
    return [[name === 'count' ? 'quantity' : `${name}_quantity`, window.JournalI18n.cardinalQuantity(value)],
      [name, value.toLocaleString(window.JournalI18n.formatLocale)]];
  }

  // The fold says how much there is; how much of it is listed is said once it
  // is open, where the list is.
  function formatEvidenceLabel(totalCount) {
    return window.JournalI18n.render('journal.window.facets.curation.evidence.total.pieces', countArgs('count', totalCount));
  }

  function shownHtml(displayedCount, totalCount) {
    if (displayedCount >= totalCount) return '';
    return `<p class="curation-evidence-shown">${window.JournalI18n.renderHtml('journal.window.facets.curation.evidence.showing.partial', [
      ...countArgs('shown', displayedCount), ...countArgs('total', totalCount),
    ])}</p>`;
  }

  // Where a moment comes from is said only when that is known.
  function sourceHtml(stream) {
    const format = global.JournalFormat;
    if (!stream || format.stream(stream) === format.stream('')) return '';
    return `<span class="ev-meta" title="${escapeHtml(stream)}">${escapeHtml(format.stream(stream))}</span>`;
  }

  // What the moment was, then when. The row leads to it, by its stream too:
  // two recordings can share a segment.
  function renderSample(sample) {
    const field = (name) => String(sample[name] ?? '').trim();
    const [day, segment, title] = [field('day'), field('segment'), field('title')];
    const when = [day && global.JournalFormat.day(day), segment && global.JournalFormat.segmentTimeOfDay(segment)]
      .filter(Boolean).join(META_SEPARATOR);
    const name = escapeHtml(title || when);
    const stream = field('stream');
    const href = `/app/memories/${encodeURIComponent(day)}${stream ? `?stream=${encodeURIComponent(stream)}` : ''}#${encodeURIComponent(segment)}`;
    return '<li class="drawer-evidence-row">' +
      (day && segment
        ? `<a class="drawer-evidence-title" data-look="moment" data-place-part="moment ${escapeHtml(`${day} ${segment} ${stream}`)}" aria-haspopup="dialog" href="${escapeHtml(href)}">${name}</a>`
        : `<span class="drawer-evidence-title">${name}</span>`) +
      (title && when ? `<span class="ev-meta">${escapeHtml(when)}</span>` : '') +
      sourceHtml(stream) +
      '</li>';
  }

  function buildEvidenceDrawerProps(item) {
    const samples = samplesFor(item);
    const sampleCount = samples.length;
    if (sampleCount === 0) return null;
    const totalCount = totalCountFor(item, sampleCount);
    const bodyHtml = `${shownHtml(sampleCount, totalCount)}<ul class="drawer-evidence">${samples.map(renderSample).join('')}</ul>`;
    return {
      id: `curation-evidence:${String(item?.kind ?? '')}:${String(item?.key ?? '')}`,
      open: false,
      label: formatEvidenceLabel(totalCount),
      bodyHtml,
    };
  }

  const CurationEvidence = {
    buildEvidenceDrawerProps,
  };
  global.CurationEvidence = CurationEvidence;
  if (typeof module !== 'undefined' && module.exports) {
    module.exports = CurationEvidence;
  }
})(typeof window !== 'undefined' ? window : globalThis);
