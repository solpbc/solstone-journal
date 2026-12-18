// SPDX-License-Identifier: AGPL-3.0-only
// Copyright (c) 2026 sol pbc

import { start, el, meta, button, pages, available, dateLabel, prior } from './view.js';

start([], async (root, api, to) => {
  const reduced = matchMedia('(prefers-reduced-motion: reduce)');
  let paused = reduced.matches,
    index = -1,
    glows = [],
    partial = false,
    animation,
    ticks = 0;
  const bubble = el(root, 'div', '', 'bubble');
  bubble.setAttribute('aria-live', 'polite');
  const thought = el(bubble, 'div', 'pet gib for a thought', 'serif'),
    by = meta(bubble, 'from your glows');
  const gib = button(root, '', pet, 'cat nap');
  gib.append(document.querySelector('#kitten').content.cloneNode(true));
  gib.setAttribute('aria-label', 'pet gib');
  const controls = el(root, 'div', '', 'row');
  const next = button(controls, 'show a glow', pet);
  const pause = button(controls, 'pause', () => {
    paused = !paused;
    rest();
  });
  pause.hidden = true;
  if (!available(api, 'glows')) {
    thought.textContent = "glows aren't available here";
    by.textContent = '';
    next.hidden = gib.disabled = true;
    return;
  }
  function rest() {
    gib.className = paused ? 'cat nap' : 'cat';
    pause.textContent = paused ? 'resume' : 'pause';
  }
  function act(kind) {
    if (reduced.matches) return;
    clearTimeout(animation);
    gib.className = 'cat ' + kind;
    animation = setTimeout(rest, kind === 'blink' ? 220 : 1250);
  }
  function choose() {
    index =
      (index + 1 + Math.floor(Math.random() * (glows.length - (index < 0 ? 0 : 1)))) % glows.length;
    const glow = glows[index];
    const chars = Array.from(glow.text);
    const clipped = chars.length > 130 || glow.truncated;
    thought.textContent = '"' + chars.slice(0, 130).join('') + (clipped ? '…' : '') + '"';
    by.textContent =
      'your glow · ' + dateLabel(glow.day) + (partial ? ' · some glows unavailable' : '');
  }
  async function pet() {
    if (!glows.length) {
      gib.disabled = next.disabled = true;
      thought.textContent = 'looking for a glow…';
      by.textContent = '';
      try {
        const result = await pages(api, 'glows', { from: prior(to, 364), to }, 3);
        partial = result.partial;
        glows = result.items.filter((g) => g.text.trim());
        if (!glows.length) {
          thought.textContent = partial
            ? "some glows aren't ready"
            : 'no words from your glows in the past year';
          by.textContent = partial ? '' : 'try adding a glow';
        }
      } catch {
        thought.textContent = "couldn't load your glows";
      } finally {
        gib.disabled = next.disabled = false;
      }
      if (!glows.length) {
        next.textContent = 'try again';
        return;
      }
      next.hidden = glows.length === 1;
      next.textContent = 'another excerpt';
      pause.hidden = false;
      idle();
    }
    choose();
    rest();
    act('pet');
  }
  function idle() {
    setTimeout(
      () => {
        if (!api.ready || !root.isConnected) return;
        if (!paused && !document.hidden) {
          if (++ticks % 4 === 0) choose();
          act(['blink', 'peek', 'twitch', 'swish'][Math.floor(Math.random() * 4)]);
        }
        idle();
      },
      2400 + Math.random() * 2000,
    );
  }
  reduced.addEventListener('change', () => {
    if (reduced.matches) {
      paused = true;
      rest();
    }
  });
});
