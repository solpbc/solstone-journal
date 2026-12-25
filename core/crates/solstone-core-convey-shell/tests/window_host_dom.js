// SPDX-License-Identifier: AGPL-3.0-only
// Copyright (c) 2026 sol pbc

// The page's half of contracts/journal-web-host/window.json: what it tells a
// desktop app that draws its window buttons over the page, and what it does
// with a view the app asks for.

const assert = require('assert');
const fs = require('fs');
const path = require('path');
const vm = require('vm');

const crateDir = process.argv[2];
assert.ok(crateDir, 'crate directory argument is required');
const contract = JSON.parse(fs.readFileSync(
  path.join(__dirname, '../../../../contracts/journal-web-host/window-host-contract.json'), 'utf8'
));
const source = fs.readFileSync(path.join(crateDir, 'assets/static/window_host.js'), 'utf8');

function target(extra) {
  const listeners = [];
  return Object.assign(extra, {
    addEventListener: (type, fn, capture = false) => listeners.push({ type, fn, capture }),
    removeEventListener: (type, fn, capture = false) => {
      const at = listeners.findIndex(each => each.type === type && each.fn === fn && each.capture === capture);
      if (at >= 0) listeners.splice(at, 1);
    },
    heard: (type, event, capture = false) => {
      for (const each of listeners.filter(one => one.type === type && one.capture === capture)) each.fn(event);
    }
  });
}

function page({ types = [contract.menu, contract.escape], names = [], host = true } = {}) {
  const p = { sent: [], pressed: [], rooms: [], covered: false, dialog: false, nativeDialog: false, changes: [], links: [] };
  p.draw = list => {
    p.links = list.map(name => ({
      dataset: { appName: name },
      querySelector: () => ({ textContent: `the ${name}` }),
      click: () => p.pressed.push(name)
    }));
  };
  p.draw(names);
  const document = {
    documentElement: { hasAttribute: name => name === 'data-dashboard-covered' && p.covered },
    body: { classList: { contains: name => name === 'has-managed-dialog' && p.dialog } },
    fullscreenElement: null,
    getElementById: () => null,
    querySelector: selector => {
      if (selector === ':popover-open') throw new Error('an older engine');
      return selector === 'dialog[open]' && p.nativeDialog ? {} : null;
    },
    querySelectorAll: () => p.links
  };
  const window = target({
    solstoneWindowContract: contract,
    solDashboardHost: { onScreen: true },
    solWindowRoom: room => p.rooms.push(room)
  });
  window.top = window;
  if (host) {
    window.solstoneJournalHost = {
      version: contract.version, types, send: message => { p.sent.push(message); return Promise.resolve({}); }
    };
  }
  class MutationObserver {
    observe() {}
    disconnect() {}
    takeRecords() { return p.changes; }
  }
  vm.runInNewContext(source, { window, document, MutationObserver, HTMLCanvasElement: class {}, Promise, Object, Array, Number, JSON, Math });
  p.window = window;
  p.says = detail => window.heard(contract.event, { detail: { version: contract.messageVersion, ...detail } });
  // One press of a key: down through the window, what the page does, back up.
  p.press = (options = {}) => {
    const event = {
      key: 'Escape', defaultPrevented: false, isComposing: false, repeat: false,
      target: { closest: () => (options.field ? {} : null) }, ...options.event
    };
    p.changes = [];
    window.heard('keydown', event, true);
    options.page?.(event);
    if (!options.stopped) window.heard('keydown', event);
  };
  p.of = type => p.sent.filter(message => message.type === type);
  return p;
}

const MANY = ['home', 'one', 'two', 'three', 'more', 'four', 'five', 'six', 'seven', 'eight', 'nine'];
const cases = {
  'the menu is told once drawn, in order, at most nine, and again only when it changes'() {
    const p = page({ names: MANY });
    p.window.solWindowHost.menuDrawn();
    p.window.solWindowHost.menuDrawn();
    assert.strictEqual(p.of(contract.menu).length, 1);
    const [{ items, id, version }] = p.of(contract.menu);
    assert.deepStrictEqual(items.map(item => item.id), MANY.slice(0, contract.menuMax));
    assert.strictEqual(items[1].label, 'the one');
    assert.ok(id);
    assert.strictEqual(version, contract.messageVersion);
    p.draw(['home', 'two']);
    p.window.solWindowHost.menuDrawn();
    assert.strictEqual(p.of(contract.menu).length, 2);
    assert.notStrictEqual(p.of(contract.menu)[1].id, id);
  },
  'a number opens that view, and one past the menu opens none'() {
    const p = page({ names: MANY });
    p.says({ open: 3 });
    assert.deepStrictEqual(p.pressed, ['two']);
    p.draw(['home']);
    for (const open of [2, 0, 10, 1.5, '1']) p.says({ open });
    assert.deepStrictEqual(p.pressed, ['two']);
  },
  'a number waits for the menu, the PIN and the window, and only the last one opens'() {
    const p = page();
    p.says({ open: 2 });
    p.covered = true;
    p.draw(MANY);
    p.window.solWindowHost.menuDrawn();
    p.says({ open: 4 });
    assert.deepStrictEqual(p.pressed, []);
    p.covered = false;
    p.window.heard('sol-dashboard-unlocked', {});
    p.window.heard('sol-dashboard-unlocked', {});
    assert.deepStrictEqual(p.pressed, ['three']);
  },
  'a number asked for before the window shows opens then, and closing the window ends one'() {
    const p = page({ names: MANY });
    const shown = value => { p.window.solDashboardHost.onScreen = value; p.window.heard('sol-host-state', {}); };
    p.covered = true;
    p.says({ open: 3 });
    shown(false);
    p.covered = false;
    shown(true);
    assert.deepStrictEqual(p.pressed, []);
    shown(false);
    p.says({ open: 2 });
    shown(false);
    assert.deepStrictEqual(p.pressed, []);
    shown(true);
    assert.deepStrictEqual(p.pressed, ['one']);
  },
  'a number does nothing under a dialog, then or later'() {
    for (const kind of ['dialog', 'nativeDialog']) {
      const p = page({ names: MANY });
      p[kind] = true;
      p.says({ open: 2 });
      p[kind] = false;
      p.window.heard('sol-host-state', {});
      assert.deepStrictEqual(p.pressed, [], kind);
    }
  },
  'room is taken from the app, and only in words this page knows'() {
    const p = page({ names: MANY });
    p.says({ strip: 32, start: 0, end: 32 });
    p.says({ open: 1 });
    p.window.heard(contract.event, { detail: { version: 99, strip: 50, open: 2 } });
    p.window.heard(contract.event, {});
    assert.strictEqual(p.rooms.length, 1);
    assert.deepStrictEqual(p.pressed, ['home']);
  },
  'Escape is told only when the page had no use for it'() {
    const p = page();
    const told = () => p.of(contract.escape).length;
    p.press({ page: () => { p.changes = [{}]; } });
    p.press({ page: event => { event.defaultPrevented = true; } });
    p.press({ stopped: true });
    p.press({ field: true });
    p.press({ event: { isComposing: true } });
    p.press({ event: { repeat: true } });
    p.press({ event: { key: 'Enter' } });
    p.nativeDialog = true;
    p.press();
    p.nativeDialog = false;
    assert.strictEqual(told(), 0);
    p.press();
    assert.strictEqual(told(), 1);
    p.press();
    assert.strictEqual(told(), 2);
  },
  'an app that knows none of it is told nothing'() {
    const p = page({ names: MANY, types: ['import.pick'] });
    p.window.solWindowHost.menuDrawn();
    p.press();
    assert.deepStrictEqual(p.sent, []);
    const plain = page({ names: MANY, host: false });
    plain.window.solWindowHost.menuDrawn();
    plain.says({ open: 1, strip: 32 });
    plain.press();
    assert.deepStrictEqual([plain.sent, plain.pressed, plain.rooms], [[], [], []]);
  }
};

for (const [name, run] of Object.entries(cases)) {
  try { run(); } catch (error) { error.message = `${name}: ${error.message}`; throw error; }
}
console.log(`DOM CASES: ${Object.keys(cases).length} passed`);
