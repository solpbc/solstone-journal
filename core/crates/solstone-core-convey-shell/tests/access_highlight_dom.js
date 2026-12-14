// SPDX-License-Identifier: AGPL-3.0-only
// Copyright (c) 2026 sol pbc

'use strict';

const assert = require('node:assert');
const path = require('node:path');
const {
  flush,
  deferred,
  jsonResponse,
  createWindow,
  createRunner,
} = require('./notice_dom_harness');

const crateDir = process.argv[2] ? path.resolve(process.argv[2]) : path.resolve(__dirname, '..');
const noticeContextPath = path.join(crateDir, 'assets', 'static', 'notice_context.js');

const OCC1 = 'aaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaa';
const OCC2 = 'bbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbb';

function makeCtx(win) {
  const cleanups = [];
  const ac = new AbortController();
  const ctx = {
    disposed: false,
    signal: ac.signal,
    on(target, type, fn, opts) {
      target.addEventListener(type, fn, opts);
      cleanups.push(() => target.removeEventListener(type, fn, opts));
    },
    setTimeout(fn) {
      Promise.resolve().then(() => {
        if (!ctx.disposed) fn();
      });
      return 0;
    },
    onDispose(fn) {
      cleanups.push(fn);
    },
    dispose() {
      if (ctx.disposed) return;
      ctx.disposed = true;
      ac.abort();
      while (cleanups.length) {
        try { cleanups.pop()(); } catch (_) {}
      }
    },
  };
  return ctx;
}

function setupWindow(opts = {}) {
  const env = createWindow({
    pathname: opts.pathname || '/app/agents',
    search: opts.search || '',
    fetch: opts.fetch,
    extra: {
      solRouter: { arrival: () => opts.arrival || 'push' },
      ...(opts.extra || {}),
    },
  });
  env.runFile(noticeContextPath);
  return env;
}

async function main() {
  const runner = createRunner('HIGHLIGHT CASES');

  await runner.test('highlightOccurrence accepts only sole 32-hex highlight query parameter', async () => {
    const env = setupWindow();
    const { highlightOccurrence } = env.window.SolNotice;
    assert.strictEqual(highlightOccurrence({ search: `?highlight=${OCC1}` }), OCC1);
    assert.strictEqual(highlightOccurrence({ search: '' }), '');
    assert.strictEqual(highlightOccurrence({ search: '?highlight=short' }), '');
    assert.strictEqual(highlightOccurrence({ search: `?highlight=${OCC1.toUpperCase()}` }), '');
    assert.strictEqual(highlightOccurrence({ search: `?highlight=${OCC1}&other=1` }), '');
  });

  await runner.test('applyAccessHighlight highlights matching card, opens collapsed details only when revealDetails is true, escapes banners, and manages focus tabindex', async () => {
    const env = setupWindow();
    const { applyAccessHighlight, focusAccessHighlight } = env.window.SolNotice;
    const root = env.document.createElement('div');
    const bannerBox = env.document.createElement('div');
    bannerBox.hidden = true;
    env.document.body.appendChild(bannerBox);
    env.document.body.appendChild(root);
    root.innerHTML = '<details id="grp"><summary>More</summary><article class="client-card" data-cid="c1">Device</article></details>';

    const details = root.querySelector('#grp');
    const card = root.querySelector('.client-card');

    // Without revealDetails, card inside closed <details> is not revealed or highlighted.
    const hiddenRes = applyAccessHighlight(root, { card: 'c1' }, {
      cardSelector: '.client-card', attr: 'data-cid', bannerContainer: bannerBox, occurrence: OCC1, revealDetails: false, ready: true,
    });
    assert.strictEqual(hiddenRes.revealed, false);
    assert.strictEqual(card.classList.contains('access-notice'), false);

    // With revealDetails: true, opens ancestor <details> and highlights + stamps occurrence.
    const openRes = applyAccessHighlight(root, { card: 'c1' }, {
      cardSelector: '.client-card', attr: 'data-cid', bannerContainer: bannerBox, occurrence: OCC1, revealDetails: true, ready: true,
    });
    assert.strictEqual(details.open, true);
    assert.strictEqual(openRes.revealed, true);
    assert.strictEqual(openRes.acknowledged, true);
    assert.strictEqual(card.classList.contains('access-notice'), true);
    assert.strictEqual(card.getAttribute('data-notice-highlight'), OCC1);

    // Non-native focusable card gets tabindex=-1 and scrolls into view on focus, then cleans up when cleared.
    assert.strictEqual(focusAccessHighlight(card), true);
    assert.strictEqual(card.getAttribute('tabindex'), '-1');
    assert.strictEqual(card.getAttribute('data-notice-tabindex'), '1');
    assert.strictEqual(env.document.activeElement, card);
    assert.strictEqual(card.scrollCalls.length, 1);

    // Removed/still banners escape HTML labels and stamp data-notice-highlight; quiet banner omits data-notice-highlight.
    const removedRes = applyAccessHighlight(root, { banner: 'removed', label: '<img onerror=alert(1)>' }, {
      bannerContainer: bannerBox, occurrence: OCC1, ready: true,
    });
    assert.strictEqual(removedRes.kind, 'banner');
    assert.strictEqual(removedRes.acknowledged, true);
    assert.strictEqual(bannerBox.hidden, false);
    const bannerEl = bannerBox.querySelector('.access-notice-banner');
    assert.ok(bannerEl.textContent.includes('<img onerror=alert(1)>'));
    assert.strictEqual(bannerEl.querySelector('img'), null, 'banner text is never parsed as HTML');
    assert.strictEqual(bannerEl.getAttribute('data-notice-highlight'), OCC1);

    const quietRes = applyAccessHighlight(root, { banner: 'quiet', label: 'Quiet label' }, {
      bannerContainer: bannerBox, occurrence: OCC1, ready: true,
    });
    assert.strictEqual(quietRes.kind, 'quiet');
    assert.strictEqual(quietRes.acknowledged, false);
    assert.strictEqual(bannerBox.querySelector('.access-notice-banner').getAttribute('data-notice-highlight'), null);

    // Clearing removes classes, attributes, tabindex, and hides banner host.
    applyAccessHighlight(root, null, { bannerContainer: bannerBox, ready: false });
    assert.strictEqual(bannerBox.hidden, true);
    assert.strictEqual(card.getAttribute('tabindex'), null);
    assert.strictEqual(card.classList.contains('access-notice'), false);
  });

  await runner.test('bindAccessHighlight drives Agents guards (unreadable state, route, dialog, owner interaction) and one-shot arrival focus', async () => {
    let state = { agent_state_unreadable: false };
    let route = { name: 'home' };
    let dialog = null;
    const env = setupWindow({
      pathname: '/app/agents',
      search: `?highlight=${OCC1}`,
      fetch: async (url) => {
        if (url === `/app/agents/api/access-highlight/${OCC1}`) {
          return jsonResponse(200, { card: 'oauth:claude' });
        }
        return jsonResponse(404, {});
      },
    });
    const root = env.document.createElement('div');
    const banner = env.document.createElement('div');
    banner.hidden = true;
    const view = env.document.createElement('div');
    view.innerHTML = '<button class="ag-row" data-connection="oauth:claude">Claude</button>';
    root.appendChild(banner);
    root.appendChild(view);
    env.document.body.appendChild(root);

    const ctx = makeCtx(env.window);
    const ctrl = env.window.SolNotice.bindAccessHighlight({
      ctx,
      endpoint: '/app/agents/api/access-highlight',
      root: view,
      interactionRoot: root,
      ignoreFocusTarget: (t) => t === root || t === view,
      bannerContainer: banner,
      cardSelector: 'button.ag-row',
      attr: 'data-connection',
      revealDetails: false,
      isReady: () => Boolean(state && route.name === 'home'),
      canFocus: () => Boolean(state && !state.agent_state_unreadable && route.name === 'home' && !dialog),
      prepare(payload, occ) {
        const unreadable = Boolean(state.agent_state_unreadable);
        return {
          payload: unreadable ? (payload && payload.banner === 'quiet' ? payload : null) : payload,
          occurrence: unreadable ? '' : occ,
          focusable: !unreadable && !dialog,
        };
      },
    });
    await flush();

    const row = view.querySelector('button.ag-row');
    assert.strictEqual(row.classList.contains('access-notice'), true);
    assert.strictEqual(row.getAttribute('data-notice-highlight'), OCC1);
    assert.strictEqual(env.document.activeElement, row, 'focuses highlighted row on first arrival');

    // Switching away from home clears highlight; unreadable state suppresses non-quiet highlight.
    route = { name: 'detail' };
    ctrl.paint();
    assert.strictEqual(row.classList.contains('access-notice'), false);
    route = { name: 'home' };
    state = { agent_state_unreadable: true };
    ctrl.paint();
    assert.strictEqual(row.classList.contains('access-notice'), false);
    state = { agent_state_unreadable: false };
    ctrl.paint();
    assert.strictEqual(row.classList.contains('access-notice'), true);

    // Open dialog blocks arrival focus on a fresh mount with dialog open.
    const dlgEnv = setupWindow({
      pathname: '/app/agents',
      search: `?highlight=${OCC1}`,
      fetch: async () => jsonResponse(200, { card: 'oauth:claude' }),
    });
    const dlgRoot = dlgEnv.document.createElement('div');
    const dlgView = dlgEnv.document.createElement('div');
    dlgView.innerHTML = '<button class="ag-row" data-connection="oauth:claude">Claude</button>';
    dlgRoot.appendChild(dlgView);
    dlgEnv.document.body.appendChild(dlgRoot);
    dialog = { open: true };
    const dlgCtx = makeCtx(dlgEnv.window);
    dlgEnv.window.SolNotice.bindAccessHighlight({
      ctx: dlgCtx,
      endpoint: '/app/agents/api/access-highlight',
      root: dlgView,
      interactionRoot: dlgRoot,
      cardSelector: 'button.ag-row',
      attr: 'data-connection',
      revealDetails: false,
      isReady: () => true,
      canFocus: () => !dialog,
      prepare: (payload, occ) => ({ payload, occurrence: occ, focusable: !dialog }),
    });
    await flush();
    assert.strictEqual(dlgView.querySelector('button.ag-row').classList.contains('access-notice'), true);
    assert.strictEqual(dlgEnv.document.activeElement, null, 'open dialog suppresses arrival focus');
    dlgCtx.dispose();

    ctx.dispose();
  });

  await runner.test('bindAccessHighlight for Network suppresses maybeLandOnDevices, reveals collapsed details once only, and suppresses focus after owner interaction', async () => {
    const fetchGate = deferred();
    const env = setupWindow({
      pathname: '/app/network',
      search: `?highlight=${OCC1}`,
      fetch: async () => {
        await fetchGate.promise;
        return jsonResponse(200, { card: 'dev-9' });
      },
    });
    const workspace = env.document.createElement('div');
    const banner = env.document.createElement('div');
    banner.hidden = true;
    const list = env.document.createElement('div');
    list.innerHTML = '<details id="collapsed"><summary>Older</summary><article class="client-card" data-cid="dev-9">Phone</article></details><button id="other">Other</button>';
    workspace.appendChild(banner);
    workspace.appendChild(list);
    env.document.body.appendChild(workspace);

    const ctx = makeCtx(env.window);
    const ctrl = env.window.SolNotice.bindAccessHighlight({
      ctx,
      endpoint: '/app/network/api/access-highlight',
      root: list,
      interactionRoot: workspace,
      bannerContainer: banner,
      cardSelector: '.client-card',
      attr: 'data-cid',
      revealDetails: true,
      isReady: () => true,
      canFocus: () => true,
    });

    assert.strictEqual(ctrl.hasOccurrence(), true, 'hasOccurrence suppresses #devices landing immediately');

    // Owner interacts before highlight resolves -> arrival focus must NOT steal focus.
    const otherBtn = list.querySelector('#other');
    otherBtn.focus();
    workspace.dispatchEvent({ type: 'pointerdown', target: otherBtn, bubbles: true });
    fetchGate.resolve();
    await flush();

    const details = list.querySelector('#collapsed');
    assert.strictEqual(details.open, true, 'reveals collapsed details on first arrival');
    assert.strictEqual(env.document.activeElement, otherBtn, 'does not steal focus after owner interaction');

    // Owner collapses details again; subsequent redraw must NOT re-open it.
    details.open = false;
    ctrl.invalidate();
    ctrl.paint();
    assert.strictEqual(details.open, false, 'does not re-open details after owner closed it');

    ctx.dispose();
  });

  await runner.test('popstate clears stale highlights when ?highlight= is removed and aborts/replaces in-flight highlight when switching to a new occurrence', async () => {
    const gate1 = deferred();
    const gate2 = deferred();
    const signals = {};
    const env = setupWindow({
      pathname: '/app/network',
      search: `?highlight=${OCC1}`,
      fetch: async (url, init) => {
        if (url.endsWith(OCC1)) {
          signals.occ1 = init.signal;
          await gate1.promise;
          return jsonResponse(200, { card: 'dev-1' });
        }
        if (url.endsWith(OCC2)) {
          signals.occ2 = init.signal;
          await gate2.promise;
          return jsonResponse(200, { card: 'dev-2' });
        }
        return jsonResponse(404, {});
      },
    });
    const workspace = env.document.createElement('div');
    const banner = env.document.createElement('div');
    banner.hidden = true;
    const list = env.document.createElement('div');
    list.innerHTML = '<article class="client-card" data-cid="dev-1">One</article><article class="client-card" data-cid="dev-2">Two</article>';
    workspace.appendChild(banner);
    workspace.appendChild(list);
    env.document.body.appendChild(workspace);

    const popBefore = env.window.listenerCount('popstate');
    const ctx = makeCtx(env.window);
    const ctrl = env.window.SolNotice.bindAccessHighlight({
      ctx,
      endpoint: '/app/network/api/access-highlight',
      root: list,
      interactionRoot: workspace,
      bannerContainer: banner,
      cardSelector: '.client-card',
      attr: 'data-cid',
      revealDetails: true,
      isReady: () => true,
      canFocus: () => true,
    });
    await flush(4);
    assert.ok(signals.occ1 && !signals.occ1.aborted, 'occ1 fetch in flight');

    // Switch via popstate to OCC2 before OCC1 resolves -> OCC1 aborted and ignored even if resolved late!
    env.window.location.search = `?highlight=${OCC2}`;
    env.window.dispatchEvent('popstate');
    await flush(4);
    assert.strictEqual(signals.occ1.aborted, true, 'popstate aborted stale occ1 fetch');
    assert.ok(signals.occ2 && !signals.occ2.aborted, 'occ2 fetch started');

    gate1.resolve();
    gate2.resolve();
    await flush();
    const card1 = list.querySelector('[data-cid="dev-1"]');
    const card2 = list.querySelector('[data-cid="dev-2"]');
    assert.strictEqual(card1.classList.contains('access-notice'), false, 'stale occ1 did not paint');
    assert.strictEqual(card2.classList.contains('access-notice'), true, 'occ2 painted');
    assert.strictEqual(card2.getAttribute('data-notice-highlight'), OCC2);

    // Popstate removing ?highlight= immediately clears OCC2 highlight.
    env.window.location.search = '';
    env.window.dispatchEvent('popstate');
    await flush();
    assert.strictEqual(ctrl.hasOccurrence(), false);
    assert.strictEqual(card2.classList.contains('access-notice'), false, 'popstate cleared stale highlight');
    assert.strictEqual(card2.getAttribute('data-notice-highlight'), null);

    ctx.dispose();
    assert.strictEqual(env.window.listenerCount('popstate'), popBefore, 'dispose removes view popstate listener');
  });

  runner.finish();
}

main().catch((err) => {
  console.error(err);
  process.exit(1);
});
