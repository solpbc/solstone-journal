// SPDX-License-Identifier: AGPL-3.0-only
// Copyright (c) 2026 sol pbc

// The shell's script bundle under Node: every file and the bundle parse; each
// file's top-level names are exactly the globals the bundle hands over; and in
// a bundle of throwaway files, one that throws stops only itself, a strict file
// stays strict, globals are live both ways, and an error's position names its
// file.
//
// This parse is the full syntax check of the bundle. The build's own lexer
// catches the common breakages on every build; a parse needs a JavaScript
// engine, and `make ci` starts no process, so it lives here, in `make ci-full`.
// Every journal release runs `make ci-full` on its final source and a failure
// holds it, so an unparsable bundle can't reach an owner. Keep this in the
// full suite.

'use strict';

const assert = require('assert');
const fs = require('fs');
const path = require('path');
const vm = require('vm');
const { journalContext } = require('./journal_catalog_dom.js');

const [bundlePath, restPath, staticDir, isolationPath, splitBootPath, splitRestPath, catalogDir, localeList] = process.argv.slice(2);
const bundle = fs.readFileSync(bundlePath, 'utf8');
const restBundle = fs.readFileSync(restPath, 'utf8');
const splitBoot = fs.readFileSync(splitBootPath, 'utf8');
const splitRest = fs.readFileSync(splitRestPath, 'utf8');
const packagedLocales = (localeList || '').split(',').filter(Boolean);
let passed = 0;

function check(name, fn) {
  try {
    fn();
    passed += 1;
  } catch (error) {
    console.error(`FAIL ${name}: ${error && error.stack || error}`);
    process.exitCode = 1;
  }
}

function segmentTable(text) {
  const match = /var segments = (\[.*?\]);/.exec(text);
  assert(match, 'the bundle has a segment table');
  return JSON.parse(match[1]);
}

// Ask V8 what a file declares at its top level, without running any of it: a
// leading throw stops it after declarations are made. var and function names
// are then properties of the global object; a let, const or class name is a
// global binding that never initialised, so even `typeof` on it throws.
function declaredNames(source, filename) {
  const context = journalContext({});
  const before = new Set(Object.getOwnPropertyNames(context));
  try {
    vm.runInContext('throw 0;\n' + source, context, { filename });
  } catch (_) {}
  const names = new Set(
    Object.getOwnPropertyNames(context).filter((name) => !before.has(name))
  );
  const candidates = new Set(source.match(/[A-Za-z_$][\w$]*/g) || []);
  for (const name of candidates) {
    if (names.has(name)) continue;
    try {
      vm.runInContext(`typeof ${name}`, context);
    } catch (error) {
      // `typeof` never throws for an undeclared name, so a ReferenceError
      // here is a declared binding that never initialised. (The error comes
      // from the other context, so its name is compared, not its class.)
      if (error && error.name === 'ReferenceError') names.add(name);
    }
  }
  return [...names].sort();
}

function exportedNames(segmentText) {
  const names = [];
  const pattern = /Object\.defineProperty\(globalThis, '([\w$]+)', \{ configurable/g;
  let found;
  while ((found = pattern.exec(segmentText))) names.push(found[1]);
  return names.sort();
}

function checkBundle(label, text, minSegments) {
  check(`${label} parses`, () => {
    new vm.Script(text, { filename: label });
  });
  const table = segmentTable(text);
  check(`every file in ${label} parses on its own`, () => {
    assert(table.length >= minSegments, `${label} has only ${table.length} segments`);
    for (const [, name] of table) {
      assert.notStrictEqual(name, 'static/journal-catalog.js', `${label} must not bundle journal-catalog.js`);
      const sourcePath = path.join(staticDir, name.replace(/^static\//, ''));
      const source = fs.readFileSync(sourcePath, 'utf8');
      try {
        new vm.Script(source, { filename: '/' + name });
      } catch (error) {
        throw new Error(`/${name} doesn't parse: ${error.message}`);
      }
    }
  });
  return table;
}

const bootTable = checkBundle('shell.js', bundle, 20);
const restTable = checkBundle('shell-rest.js', restBundle, 1);

check('each file hands over exactly the names it declares at its top level', () => {
  let total = 0;
  for (const [text, table] of [[bundle, bootTable], [restBundle, restTable]]) {
    const lines = text.split('\n');
    for (const [line, name] of table) {
      const sourcePath = path.join(staticDir, name.replace(/^static\//, ''));
      const source = fs.readFileSync(sourcePath, 'utf8');
      const header = lines[line - 2];
      assert(header.startsWith('try { (function () {'), `/${name}'s wrapper`);
      const exported = exportedNames(header);
      assert.deepStrictEqual(exported, declaredNames(source, name), `/${name}`);
      total += exported.length;
    }
  }
  assert(total >= 20, `only ${total} names handed over`);
  assert(bootTable.length + restTable.length >= 25, 'a shell file is in neither bundle');
});

check('compiled split catalog assets match the complete catalog across all packaged locales', () => {
  assert(catalogDir && packagedLocales.length >= 10, `expected packaged locales, got ${packagedLocales.join(',')}`);
  const asciiOnly = /^[\x00-\x7f]*$/;
  const runtimeSource = fs.readFileSync(path.join(catalogDir, 'journal-catalog.js'), 'utf8');
  assert(asciiOnly.test(runtimeSource), 'compiled journal-catalog.js must be ASCII');
  new vm.Script(runtimeSource, { filename: '/static/journal-catalog.js' });

  const enSource = fs.readFileSync(path.join(catalogDir, 'en-US.js'), 'utf8');
  assert(asciiOnly.test(enSource), 'compiled en-US.js must be ASCII');
  const conveyCopySource = fs.readFileSync(path.join(staticDir, 'convey_copy.js'), 'utf8');
  const classic = path.resolve(staticDir, '../../../../../i18n/generated/window/classic/journal-window');
  const completeScript = new vm.Script([
    ...packagedLocales.map(tag => fs.readFileSync(path.join(classic, 'locales', tag + '.js'), 'utf8')),
    fs.readFileSync(path.join(classic, 'api.js'), 'utf8'),
  ].join('\n'));
  const copyScript = new vm.Script(conveyCopySource, { filename: '/static/convey_copy.js' });
  const runtimeScript = new vm.Script(runtimeSource, { filename: '/static/journal-catalog.js' });
  const enScript = new vm.Script(enSource, { filename: '/static/journal-catalog/en-US.js' });

  // Reference oracle evaluated once; each locale gets its own convey_copy context over it.
  const oracleHome = vm.createContext({});
  completeScript.runInContext(oracleHome);
  const oracleBundle = oracleHome.SolstoneI18nBundles['journal-window'];

  // Enter and Escape that accept or drop a word from an input method never reach
  // a page. Safari has already ended the word, so only the key code tells there.
  {
    const listeners = [];
    const sandbox = {
      document: { documentElement: { lang: 'en' } },
      addEventListener: (type, listener, capture) => listeners.push({ type, listener, capture }),
    };
    sandbox.window = sandbox;
    const context = vm.createContext(sandbox);
    enScript.runInContext(context);
    runtimeScript.runInContext(context);
    copyScript.runInContext(context);
    const guard = listeners.filter(({ type, capture }) => type === 'keydown' && capture === true);
    assert.strictEqual(guard.length, 1, 'one capture-phase keydown guard');
    const stopped = event => {
      let count = 0;
      guard[0].listener({ isComposing: false, keyCode: 0, ...event, stopImmediatePropagation: () => { count += 1; } });
      return count === 1;
    };
    for (const key of ['Enter', 'Escape']) {
      assert(stopped({ key, isComposing: true }), `${key} while composing`);
      assert(stopped({ key, keyCode: 229 }), `${key} that Safari sends after the word`);
      assert(!stopped({ key, keyCode: key === 'Enter' ? 13 : 27 }), `${key} on its own`);
    }
    assert(!stopped({ key: 'a', isComposing: true, keyCode: 229 }), 'a typed letter');
  }

  for (const locale of packagedLocales) {
    const localeSource = fs.readFileSync(path.join(catalogDir, `${locale}.js`), 'utf8');
    assert(asciiOnly.test(localeSource), `compiled ${locale}.js must be ASCII`);
    const langAttr = locale === 'en-US' ? 'en' : locale;

    const splitSandbox = { document: { documentElement: { lang: langAttr } } };
    splitSandbox.window = splitSandbox;
    const splitCtx = vm.createContext(splitSandbox);
    enScript.runInContext(splitCtx);
    if (locale !== 'en-US') {
      vm.runInContext(localeSource, splitCtx, { filename: `/static/journal-catalog/${locale}.js` });
    }
    runtimeScript.runInContext(splitCtx);
    copyScript.runInContext(splitCtx);

    const oracleSandbox = { document: { documentElement: { lang: langAttr } } };
    oracleSandbox.window = oracleSandbox;
    const oracleCtx = vm.createContext(oracleSandbox);
    vm.runInContext('globalThis.SolstoneI18nBundles = Object.create(null);', oracleCtx);
    vm.runInContext('globalThis', oracleCtx).SolstoneI18nBundles['journal-window'] = oracleBundle;
    copyScript.runInContext(oracleCtx);

    const splitI18n = splitCtx.window.JournalI18n;
    const oracleI18n = oracleCtx.window.JournalI18n;
    assert.strictEqual(splitI18n.locale, oracleI18n.locale, locale);
    assert.strictEqual(
      splitI18n.render('journal.window.shell.title'),
      oracleI18n.render('journal.window.shell.title'),
      `${locale} plain`
    );
    assert.strictEqual(
      splitI18n.render('journal.window.shared.api.request.failed.http', [['http_status', '503']]),
      oracleI18n.render('journal.window.shared.api.request.failed.http', [['http_status', '503']]),
      `${locale} parameterized`
    );
    for (const count of [1, 5]) {
      const args = [['quantity', splitI18n.cardinalQuantity(count)], ['count', String(count)]];
      assert.strictEqual(
        splitI18n.render('journal.window.agents.activity.summary.count.partial', args),
        oracleI18n.render('journal.window.agents.activity.summary.count.partial', args),
        `${locale} cardinal ${count}`
      );
    }
    for (const route of ['local', 'relay']) {
      assert.strictEqual(
        splitI18n.render('journal.window.agents.connection.route', [['route', route]]),
        oracleI18n.render('journal.window.agents.connection.route', [['route', route]]),
        `${locale} enum ${route}`
      );
    }
    assert.strictEqual(
      splitI18n.renderEnglish('journal.window.shell.title'),
      oracleI18n.renderEnglish('journal.window.shell.title'),
      `${locale} renderEnglish`
    );
    assert.deepStrictEqual(
      JSON.parse(JSON.stringify(splitCtx.window.CONVEY_COPY)),
      JSON.parse(JSON.stringify(oracleCtx.window.CONVEY_COPY)),
      `${locale} CONVEY_COPY`
    );

    // An unloaded sibling locale must throw Unknown catalog.
    const unloaded = packagedLocales.find((other) => other !== 'en-US' && other !== locale);
    assert.throws(
      () => vm.runInContext(
        `globalThis.SolstoneI18nBundles['journal-window'].render(${JSON.stringify(unloaded)}, 'journal.window.shell.title')`,
        splitCtx
      ),
      /Unknown catalog/,
      `${locale} must not have ${unloaded} loaded`
    );
  }

  // Negative twin: non-English locale without en-US.js throws Unknown catalog
  // on direct English render AND prevents convey_copy.js from publishing half-initialized globals.
  const frSource = fs.readFileSync(path.join(catalogDir, 'fr.js'), 'utf8');
  const noEnSandbox = { document: { documentElement: { lang: 'fr' } } };
  noEnSandbox.window = noEnSandbox;
  const noEnCtx = vm.createContext(noEnSandbox);
  vm.runInContext(frSource, noEnCtx, { filename: '/static/journal-catalog/fr.js' });
  runtimeScript.runInContext(noEnCtx);
  assert.throws(
    () => vm.runInContext(
      `globalThis.SolstoneI18nBundles['journal-window'].render('en-US', 'journal.window.shell.title')`,
      noEnCtx
    ),
    /Unknown catalog/
  );
  assert.throws(() => copyScript.runInContext(noEnCtx), /Unknown catalog/);
  assert.strictEqual(noEnCtx.window.JournalI18n, undefined);
  assert.strictEqual(noEnCtx.window.CONVEY_COPY, undefined);
});

const isolation = fs.readFileSync(isolationPath, 'utf8');

function runIsolation() {
  const reported = [];
  const src = 'http://journal.test/static/0123456789abcdef/shell.js';
  const context = journalContext({
    document: { currentScript: { src } },
    setTimeout,
    reportError: (error) => reported.push(error),
  });
  vm.runInContext(isolation, context, { filename: src });
  return { context, reported, src };
}

check('a file that throws stops only itself, and its error is reported once', () => {
  const { context, reported } = runIsolation();
  assert.strictEqual(reported.length, 1);
  assert.strictEqual(reported[0].message, 'b broke');
  assert.strictEqual(vm.runInContext('cRan', context), true);
  assert.strictEqual(vm.runInContext('dRan', context), true);
});

check('top-level names stay globals with live bindings, both ways', () => {
  const { context } = runIsolation();
  const read = (code) => vm.runInContext(code, context);
  assert.strictEqual(read('typeof helper'), 'function');
  assert.strictEqual(read('helper()'), 'h');
  assert.strictEqual(read('first'), 1);
  assert.strictEqual(read('LIMIT'), 3);
  assert.strictEqual(read('typeof Box'), 'function');
  // c.js bumped a's counter, then set it to 5 by name; a sees both.
  assert.strictEqual(read('sawCounterLive'), true);
  assert.strictEqual(read('bump()'), 6);
  assert.strictEqual(read('counter'), 6);
  assert.strictEqual(read('typeof notDeclaredAnywhere'), 'undefined');
  // A hoisted function is a global from its file's first line, as before.
  assert.strictEqual(read('earlyCall'), 'h');
  // A name declared after a file throws is still that file's: b's function
  // was hoisted before its throw.
  assert.strictEqual(read('typeof afterThrow'), 'function');
});

check('a strict file stays strict and a sloppy one stays sloppy', () => {
  const { context } = runIsolation();
  assert.strictEqual(vm.runInContext('strictThis', context), true);
  assert.strictEqual(vm.runInContext('sloppyThisIsGlobal', context), true);
});

check("an error's position names its file and line", () => {
  const { context, src } = runIsolation();
  const shell = vm.runInContext('__solShell', context);
  const segments = shell.segments;
  const b = segments.find(([, name]) => name === 'static/b.js');
  assert(b, 'b.js is in the table');
  assert.deepStrictEqual(
    JSON.parse(JSON.stringify(shell.locate(src, b[0] + 1))),
    { file: '/static/b.js', line: 2 }
  );
  assert.strictEqual(shell.locate('http://elsewhere/x.js', b[0]), null);
  const stack = `Error: b broke\n    at http://journal.test/static/0123456789abcdef/shell.js:${b[0]}:7`;
  assert.strictEqual(shell.stack(stack), 'Error: b broke\n    at /static/b.js:1:7');
});

function runSplit(order) {
  const reported = [];
  const bootUrl = 'http://journal.test/static/0123456789abcdef/shell.js';
  const restUrl = 'http://journal.test/static/0123456789abcdef/shell-rest.js';
  const currentScript = { src: bootUrl };
  const context = journalContext({
    document: { currentScript },
    setTimeout,
    reportError: (error) => reported.push(error),
  });
  for (const which of order) {
    currentScript.src = which === 'rest' ? restUrl : bootUrl;
    const text = which === 'rest' ? splitRest : splitBoot;
    vm.runInContext(text, context, { filename: currentScript.src });
  }
  return { context, reported, bootUrl, restUrl };
}

check('an error in the rest file names its own file, whichever file ran first', () => {
  const row = segmentTable(splitRest).find(([, name]) => name === 'static/rest.js');
  assert(row, 'rest.js is in the rest table');
  for (const order of [['boot', 'rest'], ['rest', 'boot']]) {
    const { context, reported, restUrl } = runSplit(order);
    assert.strictEqual(reported.length, 1, order.join(' then '));
    assert.strictEqual(reported[0].message, 'rest broke');
    const shell = vm.runInContext('__solShell', context);
    assert.deepStrictEqual(
      JSON.parse(JSON.stringify(shell.locate(restUrl, row[0] + 1))),
      { file: '/static/rest.js', line: 2 }
    );
    const stack = `Error: rest broke\n    at ${restUrl}:${row[0]}:1`;
    assert.strictEqual(shell.stack(stack), 'Error: rest broke\n    at /static/rest.js:1:1');
    assert.strictEqual(shell.locate('http://elsewhere/x.js', row[0]), null);
  }
});

function host() {
  const sandbox = journalContext({
    console: { error() {}, debug() {} },
    setTimeout,
    clearTimeout,
    URL,
  });
  sandbox.window = sandbox;
  sandbox.addEventListener = function () {};
  sandbox.document = {
    readyState: 'complete',
    baseURI: 'http://journal.test/',
    visibilityState: 'visible',
    addEventListener() {},
    getElementById() { return null; },
    querySelector() { return null; },
  };
  sandbox.location = {
    pathname: '/app/journal/',
    href: 'http://journal.test/app/journal/',
    origin: 'http://journal.test',
    reload() { sandbox.reloads += 1; },
  };
  sandbox.reloads = 0;
  const store = new Map();
  sandbox.sessionStorage = {
    getItem(key) { return store.has(key) ? store.get(key) : null; },
    setItem(key, value) { store.set(key, String(value)); },
  };
  return sandbox;
}

function bootWithRest() {
  const timers = [];
  const created = [];
  const restSrc = '/static/0123456789abcdef/shell-rest.js';
  const holder = {
    getAttribute(name) {
      return name === 'data-src' ? restSrc : null;
    },
  };
  const sandbox = journalContext({
    console: { warn() {}, error() {}, debug() {} },
    setTimeout(fn, ms) {
      timers.push({ fn, ms });
      return timers.length;
    },
    clearTimeout() {},
    URL,
    performance: { mark() {} },
    AppServices: {
      escapeHtml(value) {
        return String(value == null ? '' : value);
      },
    },
  });
  sandbox.window = sandbox;
  sandbox.addEventListener = function () {};
  sandbox.location = { pathname: '/app/journal/' };
  sandbox.document = {
    currentScript: null,
    getElementById() { return null; },
    querySelector(selector) {
      return selector === 'script[data-shell-part="rest"]' ? holder : null;
    },
    createElement() {
      const el = { async: true, src: '' };
      created.push(el);
      return el;
    },
    head: { appendChild() {} },
  };
  // The promise has to be born in this context. One from outside does not
  // suspend the await, and the boot failure path would load the file at once.
  vm.runInContext(
    'window.apiJson = function () { return new Promise(function () {}); };',
    sandbox
  );
  vm.runInContext(
    fs.readFileSync(path.join(staticDir, 'shell_boot.js'), 'utf8'),
    sandbox,
    { filename: '/static/shell_boot.js' }
  );
  return { sandbox, created, timers, restSrc };
}

check('a view that is not ready by three seconds still gets the rest file', () => {
  const { sandbox, created, timers, restSrc } = bootWithRest();
  assert.strictEqual(
    created.length,
    0,
    `rest loaded before the delay; timers ${timers.map((timer) => timer.ms).join(',')}`
  );
  const wait = timers.filter((timer) => timer.ms === 3000);
  assert.strictEqual(wait.length, 1);
  wait[0].fn();
  assert.strictEqual(created.length, 1);
  assert.strictEqual(created[0].src, restSrc);
  // In order, it would hold the scripts of a view opened while it loads.
  assert.strictEqual(created[0].async, true);
  const first = sandbox.loadShellRest();
  assert.strictEqual(created.length, 1, 'asked again while it loads: the same file');
  created[0].onload();
  assert.strictEqual(sandbox.loadShellRest(), first, 'and once it ran, no other');
  assert.strictEqual(created.length, 1);
});

check('a rest file that failed to load is asked for again', () => {
  const { sandbox, created } = bootWithRest();
  sandbox.loadShellRest();
  assert.strictEqual(created.length, 1);
  created[0].onerror();
  sandbox.loadShellRest();
  assert.strictEqual(created.length, 2);
});

check('an error before the diagnostic console loads is shown once the console loads', () => {
  const sandbox = host();
  vm.runInContext(
    fs.readFileSync(path.join(staticDir, 'error-handler.js'), 'utf8'),
    sandbox,
    { filename: '/static/error-handler.js' }
  );
  sandbox.logError(new Error('kept'), { kind: 'test' });
  assert.strictEqual(sandbox.convey.pendingDiagnostics.length, 1);
  assert.strictEqual(sandbox.convey.pendingDiagnostics[0].detail.message, 'kept');
  const got = [];
  sandbox.convey.deliverPendingDiagnostics({ push(entry) { got.push(entry); } });
  assert.strictEqual(got.length, 1);
  assert.strictEqual(got[0].detail.message, 'kept');
  assert.strictEqual(sandbox.convey.pendingDiagnostics.length, 0);
});

check('ConveyFacetMark renders icon, emoji, dot, empty, and escaped marks via AppServices', () => {
  const sandbox = host();
  sandbox.ConveyIcons = { svg: () => '<svg></svg>' };
  sandbox.navigator = { userAgent: '' };
  sandbox.matchMedia = () => ({ matches: false, addEventListener() {} });
  sandbox.localStorage = { getItem() { return null; }, setItem() {} };
  sandbox.EventSource = function () { this.close = () => {}; };
  sandbox.setInterval = () => 0;
  sandbox.clearInterval = () => {};
  sandbox.document.documentElement = { setAttribute() {}, dataset: {} };
  sandbox.document.body = { classList: { add() {}, remove() {}, toggle() {} } };
  sandbox.document.querySelectorAll = () => [];
  vm.runInContext(
    fs.readFileSync(path.join(staticDir, 'app.js'), 'utf8'),
    sandbox,
    { filename: '/static/app.js' }
  );
  const mark = sandbox.ConveyFacetMark;
  assert.strictEqual(mark.kind({ icon_svg: '<svg><path/></svg>', emoji: '🏰', color: 'var(--gold)' }), 'icon');
  assert.strictEqual(mark.kind({ emoji: '🏰', color: '#dc143c' }), 'emoji');
  assert.strictEqual(mark.kind({ color: '#28a745' }), 'dot');
  assert.strictEqual(mark.kind({}), 'none');

  const iconHtml = mark.html(
    { color: 'var(--gold)', icon_svg: '<svg width="24" height="24"><rect width="20" height="14" x="2" y="6"/></svg>' },
    'sm'
  );
  assert.ok(
    iconHtml.includes('facet-mark--icon')
      && iconHtml.includes('--fc:var(--gold)')
      && !iconHtml.includes('<svg width="24"')
      && iconHtml.includes('<rect width="20" height="14" x="2" y="6"/>')
  );
  assert.strictEqual(mark.html({}, 'sm'), '');
  const escaped = mark.html({ color: '"onmouseover=x', emoji: '<b>' }, 'md', 'a"b');
  assert.ok(escaped.includes('&lt;b&gt;') && escaped.includes('&quot;onmouseover=x') && escaped.includes('a&quot;b'));
});

async function staleAssetCase() {
  const sandbox = host();
  const url = 'http://journal.test/static/0123456789abcdef/shell-rest.js';
  sandbox.fetch = async () => { throw new Error('offline'); };
  vm.runInContext(
    fs.readFileSync(path.join(staticDir, 'api.js'), 'utf8'),
    sandbox,
    { filename: '/static/api.js' }
  );
  assert.strictEqual(await sandbox.recoverFromStaleAsset(url), false);
  assert.strictEqual(sandbox.reloads, 0);
  sandbox.fetch = async () => ({ status: 404 });
  assert.strictEqual(await sandbox.recoverFromStaleAsset(url), true);
  assert.strictEqual(sandbox.reloads, 1);
  assert.strictEqual(await sandbox.recoverFromStaleAsset(url), false);
  assert.strictEqual(sandbox.reloads, 1);
  passed += 1;
}

async function partialCatalogRecoveryCases() {
  const runtimeSource = fs.readFileSync(path.join(catalogDir, 'journal-catalog.js'), 'utf8');
  const frSource = fs.readFileSync(path.join(catalogDir, 'fr.js'), 'utf8');
  const conveyCopySource = fs.readFileSync(path.join(staticDir, 'convey_copy.js'), 'utf8');
  const errorHandlerSource = fs.readFileSync(path.join(staticDir, 'error-handler.js'), 'utf8');
  const apiSource = fs.readFileSync(path.join(staticDir, 'api.js'), 'utf8');
  const shellBootSource = fs.readFileSync(path.join(staticDir, 'shell_boot.js'), 'utf8');

  function makeShellBootSandbox({ lang = 'en', catalogUrls = [], fetchImpl = null } = {}) {
    const timers = new Map();
    let nextTimerId = 1;
    const createdScripts = [];
    const debugLogs = [];
    let settleEarlyCalls = 0;
    let reloads = 0;
    let pageRetries = 0;
    let retryHandler = null;
    const restHolder = { getAttribute: (name) => (name === 'data-src' ? '/static/0123456789abcdef/shell-rest.js' : null) };
    const catalogNodes = catalogUrls.map((src) => ({
      getAttribute(name) { return name === 'src' ? src : null; },
    }));
    const main = {
      innerHTML: '<div id="shell-first-paint-loading">loading</div>',
      dataset: {
        bootErrorHeading: 'localized heading',
        bootErrorDesc: 'localized detail',
        bootErrorRetry: 'localized retry',
      },
      querySelector(selector) {
        if (selector === '.surface-state-retry' && this.innerHTML.includes('surface-state-retry')) {
          return {
            addEventListener(type, fn) {
              if (type === 'click') retryHandler = fn;
            },
          };
        }
        return null;
      },
    };
    const store = new Map();
    const sandbox = {
      console: {
        warn() {},
        error() {},
        debug(...args) { debugLogs.push(args); },
      },
      setTimeout(fn, ms) {
        const id = nextTimerId++;
        timers.set(id, { fn, ms });
        return id;
      },
      clearTimeout(id) {
        timers.delete(id);
      },
      URL,
      AbortController,
      performance: { mark() {} },
      sessionStorage: {
        getItem(k) { return store.has(k) ? store.get(k) : null; },
        setItem(k, v) { store.set(k, String(v)); },
      },
      location: {
        pathname: '/app/home/',
        href: 'http://journal.test/app/home/',
        origin: 'http://journal.test',
        reload() { reloads += 1; },
      },
      addEventListener() {},
      settleEarly() { settleEarlyCalls += 1; },
      // The shell page's own inline script has this ready before any file runs.
      solLoadPageAgain() { pageRetries += 1; },
      fetch: fetchImpl || (async () => { throw new Error('offline'); }),
      document: {
        readyState: 'complete',
        baseURI: 'http://journal.test/',
        visibilityState: 'visible',
        documentElement: { lang },
        addEventListener() {},
        getElementById(id) { return id === 'main-content' ? main : null; },
        querySelector(selector) {
          if (selector === 'script[data-shell-part="rest"]') return restHolder;
          return null;
        },
        querySelectorAll(selector) {
          if (selector === 'script[data-shell-part="catalog"]') return catalogNodes;
          return [];
        },
        createElement() {
          const el = { async: true, src: '' };
          createdScripts.push(el);
          return el;
        },
        head: { appendChild() {} },
        body: main,
      },
    };
    sandbox.window = sandbox;
    const context = vm.createContext(sandbox);
    return {
      context,
      timers,
      createdScripts,
      debugLogs,
      main,
      reloads: () => reloads,
      pageRetries: () => pageRetries,
      settleEarlyCalls: () => settleEarlyCalls,
      clickRetry: () => { if (retryHandler) retryHandler(); },
      fireAllTimers: () => {
        for (const [id, entry] of [...timers.entries()]) {
          timers.delete(id);
          entry.fn();
        }
      },
    };
  }

  // 1. Locale-file failure while journal-catalog.js loaded (English without en-US.js,
  //    French without fr.js, and French with fr.js but without en-US.js):
  //    convey_copy.js must not publish half-initialized globals; error-handler.js
  //    must survive both ownerSummary and noteNavigationAbort without throwing.
  for (const scenario of [
    { label: 'en missing en-US.js', lang: 'en', preload: [] },
    { label: 'fr missing fr.js', lang: 'fr', preload: [] },
    { label: 'fr missing en-US.js', lang: 'fr', preload: [frSource] },
  ]) {
    const env = makeShellBootSandbox({ lang: scenario.lang });
    for (const src of scenario.preload) {
      vm.runInContext(src, env.context);
    }
    vm.runInContext(runtimeSource, env.context, { filename: '/static/journal-catalog.js' });
    assert.throws(
      () => vm.runInContext(conveyCopySource, env.context, { filename: '/static/convey_copy.js' }),
      /Unknown catalog/,
      scenario.label
    );
    assert.strictEqual(env.context.window.JournalI18n, undefined, scenario.label);
    assert.strictEqual(env.context.window.CONVEY_COPY, undefined, scenario.label);

    vm.runInContext(errorHandlerSource, env.context, { filename: '/static/error-handler.js' });
    env.context.window.logError(new Error('bundle segment broke'), { kind: 'test' });
    env.context.window.logError({ name: 'AbortError', message: 'aborted' }, { kind: 'nav' });
    assert(env.debugLogs.length >= 1, `${scenario.label}: noteNavigationAbort logged cleanly`);
    assert(env.context.window.convey.pendingDiagnostics.length >= 1, `${scenario.label}: ownerSummary recorded`);

    // Throwing-JournalI18n twin for error-handler.js (ownerSummary + noteNavigationAbort).
    env.context.window.JournalI18n = { render() { throw new Error('Unknown catalog: broken'); } };
    env.context.window.logError(new Error('Failed to fetch'), { kind: 'net' });
    env.context.window.logError({ name: 'AbortError', message: 'aborted again' }, { kind: 'nav2' });
    delete env.context.window.JournalI18n;

    // shell_boot.js with zero catalog tags settles immediately without arming a 3 s probe timer.
    vm.runInContext(shellBootSource, env.context, { filename: '/static/shell_boot.js' });
    await Promise.resolve();
    await Promise.resolve();
    assert.strictEqual(env.timers.size, 0, `${scenario.label}: no lingering shellRest or probe timers`);
    assert.strictEqual(env.settleEarlyCalls(), 1, `${scenario.label}: settleEarly called`);
    assert(env.main.innerHTML.includes('surface-state--error'), `${scenario.label}: rendered error state`);
    assert(env.main.innerHTML.includes('localized heading'), `${scenario.label}: used server-localized heading`);
    assert(env.main.innerHTML.includes('localized retry'), `${scenario.label}: used server-localized retry`);
    env.clickRetry();
    assert.deepStrictEqual([env.pageRetries(), env.reloads()], [1, 0], `${scenario.label}: the retry is the page's own`);
    env.fireAllTimers();
    assert.strictEqual(env.createdScripts.length, 0, `${scenario.label}: shell-rest.js never appended`);
  }
  passed += 1;

  // 2. Parallel short-circuit probe: probe #1 stalls indefinitely while probe #2 returns 404.
  //    Must reload once immediately, clear the 3 s probe timer, cancel shellRest, and not render error.
  const drainMicrotasks = () => new Promise((resolve) => setImmediate(resolve));
  {
    const url1 = '/static/0123456789abcdef/journal-catalog/en-US.js';
    const url2 = '/static/0123456789abcdef/journal-catalog/my.js';
    const env = makeShellBootSandbox({
      lang: 'my',
      catalogUrls: [url1, url2],
      fetchImpl: (url) => {
        if (String(url).includes('en-US.js')) {
          return new Promise(() => {});
        }
        return Promise.resolve({ status: 404 });
      },
    });
    vm.runInContext(apiSource, env.context, { filename: '/static/api.js' });
    let settleCalls = 0;
    const realSettle = env.context.window.settleEarly;
    env.context.window.settleEarly = () => { settleCalls += 1; return realSettle(); };
    vm.runInContext(shellBootSource, env.context, { filename: '/static/shell_boot.js' });
    await drainMicrotasks();
    assert.strictEqual(env.reloads(), 1, '404 on probe #2 triggers immediate one-shot reload');
    assert.strictEqual(env.timers.size, 0, 'both shellRest and 3 s probe timers cleared');
    assert.strictEqual(settleCalls, 1, 'settleEarly called');
    assert(!env.main.innerHTML.includes('surface-state--error'), 'did not render error when reloading');
  }
  passed += 1;

  // 3. All probes stalled: renders localized error state once the 3 s deadline fires.
  {
    const url1 = '/static/0123456789abcdef/journal-catalog/en-US.js';
    const url2 = '/static/0123456789abcdef/journal-catalog.js';
    const env = makeShellBootSandbox({
      lang: 'en',
      catalogUrls: [url1, url2],
      fetchImpl: () => new Promise(() => {}),
    });
    vm.runInContext(apiSource, env.context, { filename: '/static/api.js' });
    let settleCalls = 0;
    const realSettle = env.context.window.settleEarly;
    env.context.window.settleEarly = () => { settleCalls += 1; return realSettle(); };
    vm.runInContext(shellBootSource, env.context, { filename: '/static/shell_boot.js' });
    await drainMicrotasks();
    assert.strictEqual(env.reloads(), 0);
    assert.strictEqual(settleCalls, 1, 'settleEarly called');
    assert(!env.main.innerHTML.includes('surface-state--error'), 'waits for probe deadline');
    const probeTimers = [...env.timers.entries()].filter(([, entry]) => entry.ms === 3000);
    assert.strictEqual(probeTimers.length, 1, 'only the 3 s probe deadline timer remains among 3 s timers');
    env.timers.delete(probeTimers[0][0]);
    probeTimers[0][1].fn();
    await drainMicrotasks();
    assert.strictEqual(env.timers.size, 0, 'aborting stalled probes clears boundedFetch timers too');
    assert(env.main.innerHTML.includes('surface-state--error'), 'renders error after 3 s deadline');
    assert.strictEqual(env.createdScripts.length, 0, 'shell-rest.js never appended');
    env.clickRetry();
    assert.deepStrictEqual([env.pageRetries(), env.reloads()], [1, 0], 'the retry is the page\'s own');
  }
  passed += 1;
}

Promise.resolve()
  .then(staleAssetCase)
  .then(partialCatalogRecoveryCases)
  .then(() => {
    console.log(`DOM CASES: ${passed} passed`);
  })
  .catch((error) => {
    console.error(`FAIL async shell bundle case: ${error && error.stack || error}`);
    process.exitCode = 1;
    console.log(`DOM CASES: ${passed} passed`);
  });
