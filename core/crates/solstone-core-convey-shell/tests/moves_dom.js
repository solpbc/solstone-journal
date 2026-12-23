// SPDX-License-Identifier: AGPL-3.0-only
// Copyright (c) 2026 sol pbc
//
// The shell's moves.js, for a view's own harness: the real file, over a link
// that stays up unless the harness says otherwise. A move to another view puts
// it on the page with the harness's own `mountWorkspaceFragment`.

'use strict';

const fs = require('node:fs');
const path = require('node:path');
const vm = require('node:vm');

const source = fs.readFileSync(path.join(__dirname, '../assets/static/moves.js'), 'utf8');

function loadMoves(context) {
  const { window } = context;
  window.appEvents = Object.assign({
    linkLost: () => false,
    onLink: () => () => {},
    want: () => () => {},
    checkLink: async () => true,
    heartbeatLate: () => false
  }, window.appEvents);
  window.JournalClock ??= { today: () => '20260101' };
  window.solContinuity ??= { onReturn: () => () => {}, resting: () => false };
  window.__solEarlyRoute ??= () => ({ reads: {} });
  window.installEarly ??= () => {};
  window.settleEarly ??= () => {};
  window.readFragment ??= async () => '';
  window.prepareView ??= async (app) => ({
    place: () => window.mountWorkspaceFragment(app.workspace_url, { appName: app.name })
  });
  vm.runInContext(source, context, { filename: 'moves.js' });
}

module.exports = { loadMoves };
