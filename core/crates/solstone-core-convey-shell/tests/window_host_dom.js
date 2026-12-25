// SPDX-License-Identifier: AGPL-3.0-only
// Copyright (c) 2026 sol pbc

// The page's half of contracts/journal-web-host/window.json: what it tells a
// desktop app that draws its window buttons over the page, and what it does
// with a view the app asks for.

require('../../../../tests/node/solstone-node-test-guard.js');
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
const head = [...fs.readFileSync(path.join(crateDir, 'assets/static/shell.html'), 'utf8')
  .matchAll(/<script>([\s\S]*?)<\/script>/g)].map(found => found[1]).filter(text => text.includes('window.solWindowRoom ='));
assert.strictEqual(head.length, 1, 'the page sets the room in one script of its own');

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

function page({ types = [contract.menu, contract.escape], names = [], host = true, room, early } = {}) {
  const p = { sent: [], pressed: [], room: {}, covered: false, dialog: false, nativeDialog: false, links: [] };
  p.draw = list => {
    p.links = list.map(name => ({
      dataset: { appName: name },
      querySelector: () => ({ textContent: `the ${name}` }),
      click: () => p.pressed.push(name)
    }));
  };
  p.draw(names);
  const document = {
    documentElement: {
      hasAttribute: name => name === 'data-dashboard-covered' && p.covered,
      toggleAttribute: (name, on) => { p.room[name] = on; },
      style: { setProperty: (name, value) => { p.room[name] = value; } }
    },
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
    solDashboardHost: { onScreen: true }
  });
  window.top = window;
  if (host) {
    window.solstoneJournalHost = {
      version: contract.version, types, send: message => { p.sent.push(message); return Promise.resolve({}); },
      [contract.property]: room
    };
  }
  // As a browser does it: a change reaches the callback between two listeners,
  // and is gone from takeRecords() by the time the next one runs.
  const watching = new Set();
  class MutationObserver {
    constructor(callback) { this.callback = callback; this.records = []; }
    observe(on, options) { this.options = options; watching.add(this); }
    disconnect() { watching.delete(this); this.records = []; }
    takeRecords() { return this.records.splice(0); }
  }
  // Changes happen deep in the page, and what an attribute was is told only to
  // an observer that asked.
  const change = ({ was, is } = {}) => {
    for (const { options, records } of watching) {
      if (!options.subtree) continue;
      if (was === undefined) {
        if (options.childList) records.push({ type: 'childList' });
      } else if (options.attributes) {
        records.push({
          type: 'attributes', attributeNamespace: null, attributeName: 'hidden',
          oldValue: options.attributeOldValue ? was : null, target: { getAttributeNS: () => is }
        });
      }
    }
  };
  const deliver = () => {
    for (const each of watching) if (each.records.length) each.callback(each.takeRecords(), each);
  };
  p.window = window;
  p.says = detail => window.heard(contract.event, { detail: { version: contract.messageVersion, ...detail } });
  const context = vm.createContext({
    window, document, MutationObserver, HTMLCanvasElement: class {}, Promise, Object, Array, Number, JSON, Math
  });
  vm.runInContext(head[0], context);
  if (early) p.says(early);
  vm.runInContext(source, context);
  // One press of a key: down through the window, what the page does, back up.
  p.press = (options = {}) => {
    const event = {
      key: 'Escape', defaultPrevented: false, isComposing: false, repeat: false,
      target: { closest: () => (options.field ? {} : null) }, ...options.event
    };
    window.heard('keydown', event, true);
    options.page?.(event);
    if (options.changes) change(options.changes);
    if (options.changes !== 'last') deliver();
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
    const sizes = p => ['strip', 'start', 'end'].map(side => p.room[`--window-${side}`]);
    const version = contract.messageVersion;
    const p = page({ names: MANY, room: { version, strip: 32, start: 34, end: 0 } });
    assert.deepStrictEqual(sizes(p), ['32px', '34px', '0px']);
    assert.strictEqual(p.room['data-window-top'], true);
    p.says({ open: 1 });
    p.window.heard(contract.event, { detail: { version: 99, strip: 50, open: 2 } });
    p.window.heard(contract.event, {});
    assert.deepStrictEqual(sizes(p), ['32px', '34px', '0px']);
    assert.deepStrictEqual(p.pressed, ['home']);
    p.says({ strip: 0, start: 0, end: 0 });
    assert.strictEqual(p.room['data-window-top'], false);
    // Before a PIN only the page's head is there to hear it.
    const locked = page({ room: { version, strip: 32, start: 0, end: 32 }, early: { strip: 40, start: 0, end: 40 } });
    assert.deepStrictEqual(sizes(locked), ['40px', '0px', '40px']);
  },
  'Escape is told only when the page had no use for it'() {
    const p = page();
    const told = () => p.of(contract.escape).length;
    p.press({ changes: true });
    p.press({ changes: 'last' });
    p.press({ changes: { was: null, is: '' } });
    p.press({ changes: { was: '', is: null } });
    p.press({ page: event => { event.defaultPrevented = true; } });
    p.press({ stopped: true });
    p.press({ field: true });
    p.press({ event: { isComposing: true } });
    p.press({ event: { repeat: true } });
    p.press({ event: { key: 'Enter' } });
    // A dialog that is open keeps the key, also one too busy to close.
    for (const kind of ['nativeDialog', 'dialog']) {
      p[kind] = true;
      p.press();
      p[kind] = false;
    }
    assert.strictEqual(told(), 0);
    p.press();
    assert.strictEqual(told(), 1);
    // Hiding what is hidden already is no use of the key.
    p.press({ changes: { was: '', is: '' } });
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
    assert.deepStrictEqual([plain.sent, plain.pressed, plain.room], [[], [], {}]);
  }
};

for (const [name, run] of Object.entries(cases)) {
  try { run(); } catch (error) { error.message = `${name}: ${error.message}`; throw error; }
}
console.log(`DOM CASES: ${Object.keys(cases).length} passed`);
