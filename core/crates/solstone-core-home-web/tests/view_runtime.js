// SPDX-License-Identifier: AGPL-3.0-only
// Copyright (c) 2026 sol pbc

// Home is on the view contract: its script registers, and the page mounts it.
// A harness runs the page's own read store and view contract beside home's
// source, then mounts home the way the page does.

// Every harness that loads this file gets the test guard, also when it is run
// straight from node instead of through cargo.
require('../../../../tests/node/solstone-node-test-guard.js');

const fs = require('fs');
const path = require('path');

const shellStatic = path.join(__dirname, '../../solstone-core-convey-shell/assets/static');
const runtime = ['store.js', 'views.js']
  .map((name) => fs.readFileSync(path.join(shellStatic, name), 'utf8'))
  .join('\n');

const languages = path.join(__dirname, '../../../../i18n/generated/window/classic/journal-window/locales');
const catalog = [
  ...fs.readdirSync(languages).map(name => path.join(languages, name)),
  path.join(__dirname, '../../../../i18n/generated/window/classic/journal-window/api.js'),
  path.join(shellStatic, 'convey_copy.js'),
].map((file) => fs.readFileSync(file, 'utf8')).join('\n');

// Where home's code hands its functions to a harness.
const EXPORT_ANCHOR = "    ctx.global('selectAccountSide', selectAccountSide);\n";

function withViewRuntime(source, view = 'home') {
  return `${catalog}\n${runtime}\n${source}\nwindow.SolViews.mount(${JSON.stringify(view)});\n`;
}

module.exports = { withViewRuntime, EXPORT_ANCHOR, runtime };
