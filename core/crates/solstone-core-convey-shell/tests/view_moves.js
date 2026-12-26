// SPDX-License-Identifier: AGPL-3.0-only
// Copyright (c) 2026 sol pbc

// `ctx.move` for a view tested without the router. It is the shell's own
// moves.js, in a small page of its own: its reads are `ctx.read`, and the
// address is written to `ctx.history` when the view commits.

const vm = require('node:vm');
const { loadMoves } = require('./moves_dom.js');

// The parts of the address a view reads from `ctx.route`.
function routeOf(url) {
  const { pathname, search, hash } = new URL(url, 'https://journal.example/');
  return { pathname, search, hash, day: /^\/app\/[^/]+\/(\d{8})(?:\/|$)/.exec(pathname)?.[1] ?? null };
}

const node = () => ({
  setAttribute() {}, appendChild() {}, addEventListener() {}, remove() {}, contains: () => false,
});

module.exports.addMoves = function addMoves(ctx) {
  const window = {
    setTimeout, clearTimeout, addEventListener() {},
    location: new URL('https://journal.example/'),
    JournalI18n: { render: (id) => id },
    SolStore: {
      createAbort: () => new AbortController(),
      eitherSignal: (one, other) => (one ? AbortSignal.any([one, other]) : other),
    },
    readOutcome: (error) => error?.outcome || 'failed',
    apiJson: (url, options) => ctx.read(url, options),
  };
  window.document = { addEventListener() {}, createElement: node, body: node(), activeElement: null, querySelector: () => null };
  loadMoves(vm.createContext({ window, document: window.document }));
  ctx.cancelMove = () => window.solMoves.current()?.end('cancelled');
  ctx.move = (url, { mode }, handler) => window.solMoves.run({
    url,
    mode,
    to: { place: '' },
    write() {
      if (url !== null && ctx.route) ctx.route = { ...ctx.route, ...routeOf(url) };
      if (url !== null && mode === 'push') ctx.history.push(url);
      else if (url !== null && mode === 'replace') ctx.history.replace(url);
    },
  }, async (move) => handler(move));
  return ctx;
};
