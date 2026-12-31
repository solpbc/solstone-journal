// SPDX-License-Identifier: AGPL-3.0-only
// Copyright (c) 2026 sol pbc

// Every harness that loads this file gets the test guard, also when it is run
// straight from node instead of through cargo.
require('../../../../tests/node/solstone-node-test-guard.js');

const assert = require('node:assert');
const { webcrypto } = require('crypto');
const fs = require('node:fs');
const path = require('node:path');
const vm = require('node:vm');

function script(file) {
  return new vm.Script(fs.readFileSync(path.join(__dirname, file), 'utf8'), { filename: file });
}

const classic = path.resolve(__dirname, '../../../../i18n/generated/window/classic/journal-window');
const bundle = new vm.Script([
  ...fs.readdirSync(path.join(classic, 'locales')).map(name => fs.readFileSync(path.join(classic, 'locales', name), 'utf8')),
  fs.readFileSync(path.join(classic, 'api.js'), 'utf8'),
].join('\n'));
const runtime = script('../assets/static/convey_copy.js');

// The generated bundle carries every released locale's catalog. A harness makes a fresh context
// per case, so the bundle is evaluated once per process and its frozen renderer shared: each
// context still runs its own copy runtime over it, as the page does.
let windowBundle = null;

function loadWindowCatalog(context) {
  if (!context.window.JournalI18n) {
    if (!windowBundle) {
      const home = vm.createContext({});
      bundle.runInContext(home);
      windowBundle = home.SolstoneI18nBundles['journal-window'];
    }
    vm.runInContext('globalThis.SolstoneI18nBundles ??= Object.create(null);', context);
    vm.runInContext('globalThis', context).SolstoneI18nBundles['journal-window'] = windowBundle;
    runtime.runInContext(context);
  }
}

function journalContext(sandbox) {
  sandbox.window ??= sandbox;
  // Every change a page sends is given a random name (api.js).
  sandbox.window.crypto ??= webcrypto;
  sandbox.Headers ??= Headers;
  const context = vm.createContext(sandbox);
  loadWindowCatalog(context);
  return context;
}

function runWithJournalCatalog(source, sandbox = {}, options) {
  return vm.runInContext(source, journalContext(sandbox), options);
}

function readCopyTable(file) {
  const render = journalContext({}).JournalI18n.renderEnglish;
  function resolve(value) {
    if (Array.isArray(value)) return value.map(resolve);
    if (value && typeof value === 'object') {
      return Object.fromEntries(Object.entries(value).map(([key, entry]) => [key, resolve(entry)]));
    }
    return typeof value === 'string' && /^!?journal\.window\./.test(value)
      ? render(value.replace(/^!/, '')) : value;
  }
  return resolve(JSON.parse(fs.readFileSync(file, 'utf8')));
}

// The markup renderer uses text nodes, fragments, and small inline elements.
function markupNode(tag = '') {
  function escapeText(value) {
    return String(value).replaceAll('&', '&amp;').replaceAll('<', '&lt;').replaceAll('>', '&gt;');
  }
  let body = '';
  return {
    attrs: {},
    className: '',
    setAttribute(name, value) { this.attrs[name] = String(value); },
    append(...parts) {
      for (const part of parts) body += typeof part === 'string' ? escapeText(part) : part.outerHTML;
    },
    appendChild(part) { this.append(part); return part; },
    set textContent(value) { body = escapeText(value); },
    get innerHTML() { return body; },
    set innerHTML(value) { body = String(value); },
    get outerHTML() {
      const attrs = Object.entries(this.attrs);
      if (this.className) attrs.unshift(['class', this.className]);
      for (const name of ['target', 'rel']) if (this[name]) attrs.push([name, this[name]]);
      const suffix = attrs.map(([name, value]) =>
        ` ${name}="${escapeText(value).replaceAll('"', '&quot;')}"`).join('');
      return tag ? `<${tag}${suffix}>${body}</${tag}>` : body;
    },
  };
}

const translationsDir = path.join(__dirname, '../../../../i18n/catalog/translations');
// A draft language has translations here before any build carries it.
const packaged = new Set(JSON.parse(fs.readFileSync(path.join(__dirname, '../../../../tools/i18n/locales.json'), 'utf8'))
  .locales.filter((locale) => locale.production === 'released').map((locale) => locale.tag));

function portalEnglishNoticeLocales() {
  const noticeDef = /^journal\.window\.chrome\.portal\.english\.notice\s*=/m;
  const shown = [];
  const omitted = [];
  const entries = fs.readdirSync(translationsDir, { withFileTypes: true })
    .filter((entry) => entry.isDirectory() && packaged.has(entry.name))
    .map((entry) => entry.name)
    .sort();
  for (const locale of entries) {
    const dir = path.join(translationsDir, locale);
    const hasNotice = fs.readdirSync(dir)
      .filter((name) => name.endsWith('.ftl'))
      .some((name) => noticeDef.test(fs.readFileSync(path.join(dir, name), 'utf8')));
    (hasNotice ? shown : omitted).push(locale);
  }
  assert.ok(shown.length > 0, 'at least one translated locale carries the portal English notice');
  assert.ok(omitted.length > 0, 'at least one translated locale omits the portal English notice');
  return { shown, omitted };
}

module.exports = { loadWindowCatalog, journalContext, runWithJournalCatalog, readCopyTable, markupNode, portalEnglishNoticeLocales };
