// SPDX-License-Identifier: AGPL-3.0-only
// Copyright (c) 2026 sol pbc

// How a page's changes go out, for a view tested without the whole shell: the
// shared helper as it ships, and `ctx.write` where the view contract under test
// doesn't give one.
const fs = require('fs');
const path = require('path');

module.exports.writesSource = fs.readFileSync(path.join(__dirname, '../assets/static/writes.js'), 'utf8');

module.exports.withWrites = function withWrites(window) {
  const { register } = window.SolViews;
  window.SolViews = {
    ...window.SolViews,
    register: (name, view) => register(name, {
      ...view,
      mount(ctx, ...rest) {
        ctx.write ||= (url, options) => window.apiJson(url, { method: 'POST', ...options });
        return view.mount(ctx, ...rest);
      },
    }),
  };
};
