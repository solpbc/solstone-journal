// SPDX-License-Identifier: AGPL-3.0-only
// Copyright (c) 2026 sol pbc

import {
  start,
  el,
  meta,
  button,
  select,
  status,
  pages,
  range,
  header,
  dateLabel,
  prior,
  count,
} from './view.js';

function svg(parent, tag, attrs) {
  const node = document.createElementNS('http://www.w3.org/2000/svg', tag);
  for (const [name, value] of Object.entries(attrs)) node.setAttribute(name, value);
  parent.append(node);
  return node;
}
start(['places'], async (root, api, to) => {
  const from = prior(to, 6);
  const result = await pages(api, 'places', { from, to });
  const groups = new Map();
  for (const r of result.items) {
    const key = r.place_id || JSON.stringify([r.name, r.area, r.lat, r.lon]);
    if (!groups.has(key)) groups.set(key, { ...r, dates: [] });
    groups.get(key).dates.push(r.day);
  }
  const places = Array.from(groups.values()).sort((a, b) => b.dates.length - a.dates.length);
  header(root, range(from, to), count(places.length, 'place') + ' · 7 days');
  if (result.partial) status(root, 'some visits may be missing');
  if (!places.length) {
    if (!result.partial) status(root, 'no visits recorded in the last seven days');
    return;
  }
  const points = places.filter((p) => Number.isFinite(p.lat) && Number.isFinite(p.lon));
  const map = el(root, 'div'),
    list = el(root, 'div');
  if (points.length < places.length) meta(map, 'some places have no coordinates');
  let plot;
  if (points.length) {
    plot = svg(map, 'svg', {
      class: 'map',
      role: 'img',
      'aria-label': 'relative positions of your visits',
      viewBox: '0 0 285 195',
    });
    const lats = points.map((p) => p.lat),
      lons = points.map((p) => p.lon);
    const lat = (Math.min(...lats) + Math.max(...lats)) / 2,
      lon = (Math.min(...lons) + Math.max(...lons)) / 2;
    const ratio = Math.cos((lat * Math.PI) / 180);
    const scale = Math.max(
      ((Math.max(...lons) - Math.min(...lons)) * ratio) / 240,
      (Math.max(...lats) - Math.min(...lats)) / 150,
      1e-9,
    );
    for (const p of points) {
      p.cx = 142.5 + ((p.lon - lon) * ratio) / scale;
      p.cy = 97.5 - (p.lat - lat) / scale;
    }
  }
  function show(i) {
    select(list, i);
    Array.from(list.children).forEach((b, j) => (b.lastChild.hidden = i !== j));
    if (!plot) return;
    plot.replaceChildren();
    for (let j = 1; j <= 5; j++)
      svg(plot, 'path', { d: 'M0 ' + j * 35 + 'H285M' + j * 48 + ' 0V195', stroke: 'var(--line)' });
    for (const p of points) {
      const { cx, cy } = p,
        r = 5 + Math.min(10, p.dates.length);
      const dot = svg(plot, 'circle', { cx, cy, r, fill: 'var(--teal)' });
      dot.style.cursor = 'pointer';
      dot.onclick = () => show(places.indexOf(p));
      if (p === places[i])
        svg(plot, 'circle', {
          cx,
          cy,
          r: r + 4,
          fill: 'none',
          stroke: 'var(--accent)',
          'stroke-width': 2.5,
          'pointer-events': 'none',
        });
    }
  }
  places.forEach((p, i) => {
    const b = button(list, '', () => show(i), 'visit');
    el(b, 'strong', p.name || p.area || 'unnamed place');
    el(b, 'span', count(p.dates.length, 'visit'));
    meta(
      b,
      [
        p.name && p.area,
        Array.from(new Set(p.dates))
          .map((day) => dateLabel(day))
          .join(', '),
      ]
        .filter(Boolean)
        .join(' · '),
    );
  });
  show(0);
});
