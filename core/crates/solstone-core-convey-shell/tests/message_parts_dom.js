// SPDX-License-Identifier: AGPL-3.0-only
// Copyright (c) 2026 sol pbc

// The window catalog's parts, as the shell serves them, under Node: every
// message drawn from the parts equals the same message drawn from the complete
// catalog, in every packaged language; and `JournalI18n.ready` loads a view's
// parts once, tells its failures apart, and works again after one.
//
// Each language is compared in its own worker, a few at a time.

'use strict';

require('../../../../tests/node/solstone-node-test-guard.js');
const assert = require('node:assert');
const fs = require('node:fs');
const os = require('node:os');
const path = require('node:path');
const vm = require('node:vm');
const { Worker, isMainThread, parentPort, workerData } = require('node:worker_threads');

const ENGLISH = 'en-US';

function run(files, sandbox = {}) {
  const context = vm.createContext(sandbox);
  for (const file of files) vm.runInContext(fs.readFileSync(file, 'utf8'), context, { filename: file });
  return context;
}

function partNames(directory, locale) {
  return fs.readdirSync(path.join(directory, locale)).filter((name) => name.endsWith('.json')).sort();
}

function readPart(directory, locale, name) {
  return JSON.parse(fs.readFileSync(path.join(directory, locale, name), 'utf8'));
}

// The served engine with every part of one page's languages.
function partsBundle(directory, locale) {
  const locales = [...new Set([ENGLISH, locale])];
  const context = run([
    ...locales.map((tag) => path.join(directory, tag, 'core.js')),
    path.join(directory, 'messages.js'),
  ]);
  const bundle = context.SolstoneI18nBundles['journal-window'];
  for (const tag of locales) {
    for (const name of partNames(directory, tag)) bundle.add(readPart(directory, tag, name));
  }
  return bundle;
}

// Argument sets that reach every enum value, an unknown one, and each plural
// category of the packaged languages.
function samples(info) {
  const counts = [0, 1, 2, 5, 11, 1000000];
  const enumValues = info.enumValues ? [...info.enumValues, 'a value no one lists'] : [null];
  const rounds = info.arguments.some((arg) => arg.type !== 'string') ? counts.length : 1;
  const sets = [];
  for (const value of enumValues) {
    for (let round = 0; round < rounds; round += 1) {
      sets.push(info.arguments.map((arg, index) => {
        if (arg.type === 'boolean') return [arg.name, (round + index) % 2 === 0];
        if (arg.type === 'cardinal' || arg.type === 'integer') {
          const count = counts[(round + index) % counts.length];
          return [arg.name, Math.min(Math.max(count, arg.min ?? count), arg.max ?? count)];
        }
        return [arg.name, info.formatIntent === 'enum' && info.selectorVar === arg.name ? value : `<${arg.name}>`];
      }));
    }
  }
  return sets;
}

function completeFiles(runtime, locale) {
  const tags = [...new Set([ENGLISH, locale])];
  return [...tags.map(tag => path.join(path.dirname(runtime), 'locales', tag + '.js')), runtime];
}

function compareLocale({ directory, completePath, locale }) {
  const complete = run(completeFiles(completePath, locale)).SolstoneI18nBundles['journal-window'];
  const parts = partsBundle(directory, locale);
  const ids = [...complete.messageIds].sort();
  assert.deepStrictEqual([...parts.messageIds].sort(), ids, `${locale}: the parts hold the same messages`);
  const listed = {};
  for (const name of partNames(directory, ENGLISH)) Object.assign(listed, readPart(directory, ENGLISH, name).messages);
  const core = [];
  run([path.join(directory, ENGLISH, 'core.js')], { __SOLSTONE_I18N_PARTS: core });
  Object.assign(listed, core[0].messages);
  let drawn = 0;
  for (const id of ids) {
    for (const args of samples(listed[id] ?? { formatIntent: 'text', arguments: [] })) {
      for (const useIsolating of [true, false]) {
        const expected = complete.render(locale, id, args, { useIsolating });
        const actual = parts.render(locale, id, args, { useIsolating });
        if (expected !== actual) assert.strictEqual(actual, expected, `${locale} ${id} ${JSON.stringify(args)}`);
        drawn += 1;
      }
    }
  }
  return drawn;
}

if (!isMainThread) {
  try {
    parentPort.postMessage({ drawn: compareLocale(workerData) });
  } catch (error) {
    parentPort.postMessage({ failure: `${workerData.locale}: ${error?.stack || error}` });
  }
} else {
  main(...process.argv.slice(2)).catch((error) => {
    console.error(error);
    process.exitCode = 1;
  });
}

async function main(directory, completePath, copyRuntime, localeList) {
  const locales = localeList.split(',');
  let passed = 0;
  const check = async (name, fn) => {
    try {
      await fn();
      passed += 1;
    } catch (error) {
      console.error(`FAIL ${name}: ${error?.stack || error}`);
      process.exitCode = 1;
    }
  };

  // Every message in every language, from the parts and from the whole.
  let drawn = 0;
  const waiting = [...locales];
  const compareNext = async () => {
    for (let locale = waiting.shift(); locale; locale = waiting.shift()) {
      await check(`every message in ${locale}`, async () => {
        const result = await new Promise((resolve, reject) => {
          const worker = new Worker(__filename, { workerData: { directory, completePath, locale } });
          worker.once('message', resolve);
          worker.once('error', reject);
          worker.once('exit', () => reject(new Error(`${locale}: the worker ended without an answer`)));
        });
        if (result.failure) throw new Error(result.failure);
        assert(result.drawn > 28000, `${locale}: only ${result.drawn} drawn`);
        drawn += result.drawn;
      });
    }
  };
  await Promise.all(Array.from({ length: Math.min(4, os.availableParallelism()) }, compareNext));

  // A page: the engine with core in English and its own language, the copy
  // runtime, and a journal that answers for the parts.
  const views = ['memories', 'settings'];
  const address = (locale, part) => `/static/0123456789abcdef/messages/${locale}/${part}.json`;
  function page(locale) {
    const tags = [...new Set([ENGLISH, locale])];
    const names = partNames(directory, ENGLISH).map((name) => name.replace('.json', ''));
    const table = { views: { home: { messages: [] } }, restMessages: tags.map((tag) => address(tag, 'rest')) };
    for (const view of names.filter((name) => name !== 'rest')) {
      table.views[view] = { messages: tags.map((tag) => address(tag, view)) };
    }
    const asked = [];
    const answers = new Map();
    const answer = (url) => {
      const [, tag, part] = /messages\/([^/]+)\/([^/]+)\.json$/.exec(url);
      return { status: 200, body: fs.readFileSync(path.join(directory, tag, `${part}.json`), 'utf8') };
    };
    const sandbox = {
      document: { documentElement: { lang: locale === ENGLISH ? 'en' : locale } },
      AbortController, DOMException,
      isLoopbackRefusal: (response) => response.status === 403 && response.headers.has('X-SPL-Loopback-Refused'),
      isGatewayFailure: (response) => [502, 503, 504].includes(response.status),
      // What api.js notes as an answer that never came, so a move waits for the link.
      unanswered: [],
      noteUnanswered(error) { sandbox.unanswered.push(error); return error; },
      logged: [],
      logError(error) { sandbox.logged.push(error.message); },
      __SOL_ENTRY_TABLE__: table,
      location: { reload() { throw new Error('the page was reloaded'); } },
      async boundedRequest(url, options, { signals }) {
        asked.push(url);
        const custom = answers.get(url);
        const result = custom ? await custom(signals[0]) : answer(url);
        const headers = new Headers(result.headers);
        return {
          response: { ok: result.status === 200, status: result.status, headers },
          readText: async () => result.body,
          discard() {},
        };
      },
    };
    sandbox.window = sandbox;
    run([
      ...tags.map((tag) => path.join(directory, tag, 'core.js')),
      path.join(directory, 'messages.js'),
      copyRuntime,
    ], sandbox);
    // A plain message of one part: one that no other part has, if there is one.
    const own = (view) => {
      const inPart = readPart(directory, ENGLISH, `${view}.json`);
      const plain = Object.keys(inPart.text).filter((id) => !id.includes('/') && !inPart.messages[id]);
      const others = names.filter((name) => name !== view).map((name) => readPart(directory, ENGLISH, `${name}.json`).text);
      return plain.find((id) => !others.some((text) => Object.hasOwn(text, id))) ?? plain[0];
    };
    return { i18n: sandbox.JournalI18n, asked, answers, table, own, tags, logged: sandbox.logged, unanswered: sandbox.unanswered };
  }
  const reason = async (promise) => promise.then(() => 'resolved', (error) => error.reason ?? error.name);

  for (const locale of locales) {
    await check(`a page in ${locale} loads a view once, in its languages only`, async () => {
      const { i18n, asked, own, tags } = page(locale);
      const complete = run(completeFiles(completePath, locale)).SolstoneI18nBundles['journal-window'];
      assert.strictEqual(i18n.has('home'), true);
      await i18n.ready('home');
      assert.deepStrictEqual(asked, []);
      for (const view of views) {
        const id = own(view);
        assert.strictEqual(i18n.has(view), false);
        assert.throws(() => page(locale).i18n.render(id), /Unknown message/);
        await Promise.all([i18n.ready(view), i18n.ready(view)]);
        assert.strictEqual(i18n.has(view), true);
        assert.strictEqual(i18n.render(id), complete.render(locale, id, [], { useIsolating: locale !== ENGLISH }));
      }
      await i18n.ready(views[0]);
      assert.deepStrictEqual(asked, views.flatMap((view) => tags.map((tag) => address(tag, view))));
    });
  }

  for (const [name, status, headers, expected] of [
    ['a missing part', 404, {}, 'stale'],
    ['a refusal by the phone app', 403, { 'X-SPL-Loopback-Refused': '1' }, 'refused'],
    ['a denial by the journal', 403, {}, 'denied'],
    ['a journal that wants a sign-in', 401, {}, 'denied'],
    ['a gateway failure', 503, {}, 'unreachable'],
    ['a server error', 500, {}, 'failed'],
    ['a page instead of a part', 200, {}, 'failed'],
  ]) {
    await check(`${name}, then the part`, async () => {
      const { i18n, answers, own, unanswered } = page('de');
      const missing = address('de', 'memories');
      answers.set(missing, async () => ({ status, headers, body: '<html>' }));
      const error = await i18n.ready('memories').then(() => null, (failure) => failure);
      assert.strictEqual(error.reason, expected);
      assert.strictEqual(unanswered.includes(error), expected === 'unreachable');
      assert.strictEqual(error.status, status === 200 ? undefined : status);
      assert.strictEqual(i18n.has('memories'), false);
      answers.delete(missing);
      await i18n.ready('memories');
      assert.strictEqual(typeof i18n.render(own('memories')), 'string');
    });
  }

  await check('no answer is unreachable, and the next call asks again', async () => {
    const { i18n, asked, answers } = page('my');
    const url = address('my', 'settings');
    answers.set(url, async () => { throw new TypeError('Load failed'); });
    assert.strictEqual(await reason(i18n.ready('settings')), 'unreachable');
    answers.delete(url);
    await i18n.ready('settings');
    assert.strictEqual(asked.filter((item) => item === url).length, 2);
    assert.strictEqual(asked.filter((item) => item === address(ENGLISH, 'settings')).length, 1);
  });

  await check('a download outlives one caller and stops with the last', async () => {
    const { i18n, answers, asked } = page(ENGLISH);
    const url = address(ENGLISH, 'settings');
    let release;
    let stopped = 0;
    answers.set(url, (signal) => new Promise((resolve, reject) => {
      signal.addEventListener('abort', () => { stopped += 1; reject(signal.reason); });
      release = () => resolve({ status: 200, body: fs.readFileSync(path.join(directory, ENGLISH, 'settings.json'), 'utf8') });
    }));
    const [first, second, third, fourth] = Array.from({ length: 4 }, () => new AbortController());
    const one = reason(i18n.ready('settings', { signal: first.signal }));
    const two = reason(i18n.ready('settings', { signal: second.signal }));
    first.abort();
    assert.strictEqual(await one, 'AbortError');
    assert.strictEqual(stopped, 0);
    second.abort();
    assert.strictEqual(await two, 'AbortError');
    assert.strictEqual(stopped, 1);
    const three = reason(i18n.ready('settings', { signal: third.signal }));
    const four = reason(i18n.ready('settings', { signal: fourth.signal }));
    third.abort();
    release();
    assert.strictEqual(await three, 'AbortError');
    assert.strictEqual(await four, 'resolved');
    assert.strictEqual(stopped, 1);
    assert.strictEqual(asked.length, 2);
    assert.strictEqual(await reason(i18n.ready('settings', { signal: AbortSignal.abort() })), 'AbortError');
  });

  await check('English that arrived alone is never drawn for German', async () => {
    const { i18n, answers, own } = page('de');
    answers.set(address('de', 'memories'), async () => ({ status: 404 }));
    assert.strictEqual(await reason(i18n.ready('memories')), 'stale');
    assert.throws(() => i18n.render(own('memories')), /Message not found/);
  });

  await check('a message no part here has is told once and loads nothing by itself', async () => {
    const { i18n, asked, tags, own, logged } = page('de');
    await i18n.ready('memories');
    const before = asked.length;
    for (let i = 0; i < 3; i += 1) {
      assert.throws(() => i18n.render(own('settings')), { name: 'MissingMessageError', message: /Unknown message/ });
    }
    await new Promise((resolve) => setImmediate(resolve));
    assert.deepStrictEqual(logged, [`Unknown message: ${own('settings')}`]);
    assert.strictEqual(asked.length, before);
    // The view's own parts are all it waits for, as before the miss.
    assert.strictEqual(i18n.has('memories'), true);
    await i18n.ready('memories');
    assert.strictEqual(asked.length, before);
    assert.strictEqual(asked.length, tags.length);
  });

  await check('asking for every part says so when one can\'t be had', async () => {
    const { i18n, asked, answers, table, own } = page('de');
    await i18n.ready('memories');
    answers.set(address('de', 'settings'), async () => { throw new TypeError('Load failed'); });
    assert.strictEqual(await reason(i18n.ready('memories', { all: true })), 'unreachable');
    assert.throws(() => i18n.render(own('settings')), /Message not found/);
    answers.delete(address('de', 'settings'));
    await i18n.ready('memories', { all: true });
    assert.strictEqual(typeof i18n.render(own('settings')), 'string');
    const every = Object.values(table.views).flatMap((row) => row.messages).concat(table.restMessages);
    assert.deepStrictEqual([...new Set(asked)].sort(), [...every].sort());
    assert.strictEqual(asked.length, every.length + 1);
  });

  // A first file that didn't arrive must stop the page's start, which then
  // asks whether the journal is another build. It must not run on without text.
  await check('a page missing any of its first messages publishes nothing', async () => {
    const first = {
      English: path.join(directory, ENGLISH, 'core.js'),
      German: path.join(directory, 'de', 'core.js'),
      engine: path.join(directory, 'messages.js'),
    };
    for (const missing of Object.keys(first)) {
      const sandbox = { document: { documentElement: { lang: 'de' } } };
      sandbox.window = sandbox;
      const files = Object.entries(first).filter(([name]) => name !== missing).map(([, file]) => file);
      assert.throws(() => run([...files, copyRuntime], sandbox), missing);
      assert.strictEqual(sandbox.JournalI18n, undefined, missing);
      assert.strictEqual(sandbox.CONVEY_COPY, undefined, missing);
    }
  });

  await check('a page with the complete catalog waits for nothing', async () => {
    const sandbox = { document: { documentElement: { lang: 'de' } } };
    sandbox.window = sandbox;
    run([...completeFiles(completePath, 'de'), copyRuntime], sandbox);
    assert.strictEqual(sandbox.JournalI18n.has('settings'), true);
    await sandbox.JournalI18n.ready('settings');
  });

  await check('portalEnglishNotice matches catalog presence in split parts and complete catalog across every packaged locale', async () => {
    const { portalEnglishNoticeLocales } = require('./journal_catalog_dom.js');
    const { shown, omitted } = portalEnglishNoticeLocales();
    const shownSet = new Set(shown);
    assert.deepStrictEqual([ENGLISH, ...shown, ...omitted].sort(), [...locales].sort(), 'every packaged locale is accounted for');
    const noticeId = 'journal.window.chrome.portal.english.notice';
    for (const locale of locales) {
      const splitNotice = page(locale).i18n.portalEnglishNotice();
      const sandbox = { document: { documentElement: { lang: locale === ENGLISH ? 'en' : locale } } };
      sandbox.window = sandbox;
      run([...completeFiles(completePath, locale), copyRuntime], sandbox);
      const completeI18n = sandbox.JournalI18n;
      const completeNotice = completeI18n.portalEnglishNotice();
      assert.strictEqual(splitNotice, completeNotice, `${locale}: split parts and complete catalog agree`);
      if (shownSet.has(locale)) {
        assert.ok(splitNotice.length > 0, `${locale}: notice is shown`);
        assert.strictEqual(splitNotice, completeI18n.render(noticeId), `${locale}: notice renders catalog translation`);
        assert.notStrictEqual(splitNotice, completeI18n.renderEnglish(noticeId), `${locale}: notice is not English fallback`);
      } else {
        assert.strictEqual(splitNotice, '', `${locale}: notice is omitted`);
      }
    }
  });

  if (!process.exitCode) console.log(`DOM CASES: ${passed} passed (${drawn} messages drawn both ways)`);
}
