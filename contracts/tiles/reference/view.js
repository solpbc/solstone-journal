// SPDX-License-Identifier: AGPL-3.0-only
// Copyright (c) 2026 sol pbc

import { connect } from './lib/solstone-tile.js';
export function el(parent, tag, text = '', className = '') {
  const node = document.createElement(tag);
  node.textContent = text;
  node.className = className;
  parent.append(node);
  return node;
}
export function button(parent, text, action, kind = '') {
  const b = el(parent, 'button', text, kind);
  b.type = 'button';
  b.onclick = action;
  return b;
}
export function select(parent, index) {
  Array.from(parent.children).forEach((node, i) =>
    node.setAttribute('aria-pressed', String(index === i)),
  );
}
export const meta = (parent, text) => el(parent, 'div', text, 'meta');
export function status(parent, text = '') {
  const node = meta(parent, text);
  node.setAttribute('role', 'status');
  return node;
}
export function count(n, name) {
  return n.toLocaleString() + ' ' + name + (n === 1 ? '' : 's');
}
export function header(parent, title, info) {
  const row = el(parent, 'div', '', 'row line');
  el(row, 'h2', title);
  meta(row, info);
}
export function dateLabel(day, format = { month: 'short', day: 'numeric' }) {
  return new Date(day).toLocaleDateString('en-US', { ...format, timeZone: 'UTC' }).toLowerCase();
}
// Arithmetic on calendar dates, independent of the device zone and DST.
export function prior(day, n) {
  return new Date(Date.parse(day) - n * 86400000).toISOString().slice(0, 10);
}
export function range(from, to) {
  return (
    dateLabel(from) +
    (from === to
      ? ''
      : '–' + (from.slice(0, 7) === to.slice(0, 7) ? Number(to.slice(8)) : dateLabel(to)))
  );
}
export function available(api, op) {
  return api.ready?.capabilities.ops.includes('journal.v1.' + op);
}
export async function pages(api, op, query = {}, maxPages = 10) {
  const items = [];
  let partial = false,
    params = { ...query, limit: 100 };
  for (let i = 0; i < maxPages; i++) {
    const page = await api.read(op, params);
    items.push(...page.items);
    partial ||= !['exact', 'no_data'].includes(page.coverage) || page.items.some((x) => x.truncated);
    if (!page.has_more) return { items, partial };
    if (!page.next_cursor) break;
    params.cursor = page.next_cursor;
  }
  return { items, partial: true };
}
export function retry(parent, action) {
  status(parent, "couldn't load this view");
  button(parent, 'try again', action, 'action');
}
export function start(ops, show) {
  const root = document.getElementById('app');
  let api,
    closed = false;
  function close() {
    closed = true;
    api?.close();
    root.replaceChildren();
  }
  window.addEventListener('pagehide', close, { once: true });
  window.addEventListener(
    'session_expired',
    () => {
      close();
      status(root, 'session ended · reopen this tile');
    },
    { once: true },
  );
  async function run() {
    try {
      api = await connect();
      if (closed) {
        api?.close();
        return;
      }
      if (!api || !ops.every((op) => available(api, op))) {
        root.replaceChildren();
        status(root, "this view isn't available here");
        return;
      }
      const content = document.createElement('div');
      await show(content, api, api.ready.context.today);
      if (!closed) root.replaceChildren(content);
    } catch {
      api?.close();
      if (closed) return;
      root.replaceChildren();
      retry(root, () => {
        root.replaceChildren();
        status(root, 'loading…');
        run();
      });
    }
  }
  run();
}
