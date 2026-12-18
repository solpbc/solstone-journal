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

function duration(seconds) {
  const minutes = Math.round(seconds / 60);
  return Math.floor(minutes / 60) + 'h ' + (minutes % 60) + 'm';
}
function highest(series, field) {
  return series.filter((r) => Number.isFinite(r[field])).sort((a, b) => b[field] - a[field])[0];
}
start(['bodyDays'], async (root, api, to) => {
  const from = prior(to, 6);
  const result = await pages(api, 'bodyDays', { from, to });
  const days = Array.from({ length: 7 }, (_, i) => {
    const day = prior(to, 6 - i);
    const r = result.items.find((item) => item.day === day);
    const movement = highest(r?.movement || [], 'steps'),
      night = highest(r?.nights || [], 'asleep_seconds');
    const sleep = night ? duration(night.asleep_seconds) : 'missing';
    const steps = movement ? count(movement.steps, 'step') : 'steps missing';
    return { day, movement, night, label: dateLabel(day) + ' · sleep ' + sleep + ' · ' + steps };
  });
  header(root, range(from, to), 'sleep and steps');
  if (result.partial) status(root, 'some days may be incomplete');
  else if (!days.some((d) => d.movement || d.night))
    status(root, 'no sleep or steps recorded in the last seven days');
  const chart = el(root, 'div', '', 'plot');
  meta(root, 'top · sleep     /     bottom · steps     /     line · goal');
  const info = el(root, 'p'),
    sources = meta(root, '');
  info.setAttribute('aria-live', 'polite');
  function show(i) {
    const d = days[i];
    select(chart, i);
    info.textContent = d.label;
    sources.textContent = [
      d.night && 'longest sleep · ' + d.night.source,
      d.movement && 'highest step count · ' + d.movement.source,
    ]
      .filter(Boolean)
      .join(' / ');
  }
  function draw(goal) {
    const max = Math.max(15000, goal, ...days.map((d) => d.movement?.steps || 0));
    const hours = Math.max(36000, ...days.map((d) => d.night?.asleep_seconds || 0));
    chart.replaceChildren();
    days.forEach((d, i) => {
      const b = button(chart, dateLabel(d.day, { weekday: 'short' }), () => show(i));
      b.setAttribute('aria-label', d.label);
      for (const [value, total, kind] of [
        [d.night?.asleep_seconds, hours, 'sleep'],
        [d.movement?.steps, max, 'walk'],
      ]) {
        const bar = el(el(b, 'div', '', kind), 'i', '', 'bar');
        if (value == null) {
          bar.textContent = '–';
          continue;
        }
        el(bar, 'b').style.height = (100 * value) / total + '%';
        if (kind === 'walk' && goal)
          el(bar, 'span', '', 'tick').style.bottom = Math.min(99, (100 * goal) / total) + '%';
      }
    });
  }
  const g = el(root, 'div', '', 'goal');
  const input = el(el(g, 'label', 'daily step goal'), 'input');
  Object.assign(input, {
    type: 'number',
    min: '1',
    max: '99999',
    step: '1',
    required: true,
    inputMode: 'numeric',
  });
  const save = el(g, 'button', 'save goal', 'action');
  const message = status(root);
  let goal = 0;
  try {
    const saved = Number((await api.store.get('step-goal')).value);
    goal = Number.isInteger(saved) && saved >= 1 && saved <= 99999 ? saved : 10000;
    input.value = goal;
  } catch {
    message.textContent = "couldn't load your goal";
  }
  draw(goal);
  show(6);
  // Locked viewers can disable form submission, including local handlers.
  input.onkeydown = (event) => {
    if (event.key === 'Enter') {
      event.preventDefault();
      save.click();
    }
  };
  save.type = 'button';
  save.onclick = async () => {
    if (save.disabled || !input.reportValidity()) return;
    const next = input.valueAsNumber;
    const day = Array.from(chart.children).findIndex((b) => b.getAttribute('aria-pressed') === 'true');
    input.disabled = save.disabled = true;
    message.textContent = '';
    try {
      await api.store.put('step-goal', String(next));
      draw(next);
      show(day);
      message.textContent = 'goal saved · ' + count(next, 'step');
    } catch {
      message.textContent = "couldn't save your goal";
    } finally {
      input.disabled = save.disabled = false;
    }
  };
});
