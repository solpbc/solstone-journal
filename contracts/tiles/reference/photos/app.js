// SPDX-License-Identifier: AGPL-3.0-only
// Copyright (c) 2026 sol pbc

import { start, el, meta, button, status, pages, dateLabel, prior, count, retry } from './view.js';

start(['facets', 'photos', 'media'], async (root, api, to) => {
  const facets = await pages(api, 'facets');
  if (facets.partial) status(root, 'some facets may be missing');
  if (!facets.items.length) {
    if (!facets.partial) status(root, 'no facets yet');
    return;
  }
  const picker = el(el(root, 'label', 'facet'), 'select');
  for (const facet of facets.items) el(picker, 'option', facet.name).value = facet.id;
  const container = el(root, 'div');
  let revision = 0;
  async function load() {
    const selected = ++revision,
      facet = picker.value;
    container.replaceChildren();
    const note = status(container, 'loading photos…');
    const view = el(container, 'div');
    try {
      const { items, partial } = await pages(api, 'photos', { facet, from: prior(to, 364), to }, 2);
      if (selected !== revision) return;
      const photos = items
        .filter((p) => p.has_thumb)
        .sort((a, b) => b.day.localeCompare(a.day))
        .slice(0, 48);
      const incomplete = partial || photos.length < items.length;
      note.textContent =
        (incomplete ? 'showing ' + count(photos.length, 'thumbnail') : count(photos.length, 'photo')) +
        ' · past year';
      if (incomplete) meta(container, "some photos aren't shown");
      if (!photos.length) return;
      const grid = el(view, 'div', '', 'sheet');
      const links = photos.map((p, i) => {
        const b = button(grid, '', () => zoom(i));
        b.disabled = true;
        el(b, 'span', dateLabel(p.day));
        return b;
      });
      function zoom(i) {
        view.replaceChildren();
        const frame = el(view, 'div', '', 'frame'),
          bar = el(view, 'div', '', 'row');
        frame.setAttribute('aria-live', 'polite');
        function draw() {
          frame.replaceChildren(links[i].firstChild.cloneNode(true));
          meta(frame, dateLabel(photos[i].day) + ' · ' + (i + 1) + ' of ' + photos.length);
        }
        function move(step) {
          // Keep the current image until another thumbnail is ready.
          for (let offset = 1; offset < links.length; offset++) {
            const j = (i + step * offset + links.length) % links.length;
            if (!links[j].disabled) {
              i = j;
              draw();
              return;
            }
          }
        }
        button(bar, '‹ previous', () => move(-1));
        button(bar, 'back to grid', () => {
          view.replaceChildren(grid);
          (links[i].disabled ? picker : links[i]).focus();
        }).focus();
        button(bar, 'next ›', () => move(1));
        draw();
      }
      for (const [i, p] of photos.entries()) {
        if (selected !== revision || !api.ready) return;
        const b = links[i];
        const src = await api.thumbnail(p.ref).catch(() => null);
        if (!src) {
          b.prepend(document.createTextNode('thumbnail unavailable'));
          continue;
        }
        const image = new Image();
        image.alt = p.title || p.description || dateLabel(p.day);
        image.onerror = () => {
          b.disabled = true;
          image.replaceWith(document.createTextNode('thumbnail unavailable'));
        };
        b.prepend(image);
        image.src = src;
        b.disabled = false;
      }
    } catch {
      if (selected === revision) {
        container.replaceChildren();
        retry(container, load);
      }
    }
  }
  picker.onchange = load;
  load();
});
