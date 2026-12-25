// SPDX-License-Identifier: AGPL-3.0-only
// Copyright (c) 2026 sol pbc

// A phone or tablet app takes its own Back and has to know before the gesture
// starts what the page would undo with it (contracts/journal-web-host/back.json):
// something open over the view, a move on its way, the last link, or nothing. The page says it when
// it is first ready and on each change. The app can also read it at any time, and
// asks for the one step with a call that answers at once. What the answer means is
// router.js's. In a browser nothing here runs, and an app that doesn't list the message
// isn't sent any.
(function () {
  'use strict';

  const words = window.solstoneBackContract;
  const host = () => window.solstoneJournalHost;
  if (!words || window.top !== window || !host()) return;

  let messages = 0;
  let sent = null;
  let due = false;
  const outOfSight = () => document.hidden || window.solDashboardHost?.onScreen === false;
  let away = outOfSight();

  const state = () => window.solRouter?.backState() || 'none';

  function tell() {
    due = false;
    const now = state();
    if (now === sent) return;
    const app = host();
    if (app?.version !== words.version || typeof app.send !== 'function'
        || !Array.isArray(app.types) || !app.types.includes(words.state)) return;
    sent = now;
    try {
      Promise.resolve(app.send({ type: words.state, id: `back:${++messages}`, version: words.messageVersion, state: now }))
        .catch(() => {});
    } catch (_) {}
  }

  // One step can close a glance, open a view and clear the links. The app hears
  // how that ended.
  function changed() {
    if (due) return;
    due = true;
    window.setTimeout(tell, 0);
  }

  // Which dialog is on top is marked a frame after one came or went (modal_layer.js): one
  // that is drawn again, or lay under the one that closed, is open all the while.
  const settled = () => window.requestAnimationFrame(changed);

  // An app can miss what is said while the journal is out of sight, and it starts over with
  // each page it shows. So the page says where it stands once more when it is seen again,
  // the same state too. That is the only repeat: a message the app refused isn't sent again.
  function seen() {
    if (outOfSight()) { away = true; return; }
    if (!away) return;
    away = false;
    sent = null;
    changed();
  }

  window[words.read] = state;
  window[words.undo] = () => {
    try {
      return window.solRouter?.back() === true;
    } finally {
      settled();
    }
  };

  // Dialogs open and close in many places, the browser's own ones too, and the
  // lock covers them all. One that closes by being taken out of the page changes nothing
  // that is still in it, so what goes and what comes is looked through for one.
  const OPEN = 'dialog[open], [data-convey-active-dialog]';
  const holdsOne = (nodes) => Array.from(nodes).some((node) => node.matches?.(OPEN) || node.querySelector?.(OPEN));
  new MutationObserver((records) => {
    if (records.some((one) => one.type === 'attributes')) changed();
    else if (records.some((one) => holdsOne(one.removedNodes) || holdsOne(one.addedNodes))) settled();
  }).observe(document, {
    subtree: true, childList: true, attributes: true, attributeFilter: ['open', 'data-convey-active-dialog', 'data-dashboard-covered']
  });
  document.addEventListener('visibilitychange', seen);
  window.addEventListener('pagehide', () => { away = true; });
  window.addEventListener('pageshow', seen);
  // The app's own word for it.
  window.addEventListener('sol-host-state', seen);
  window.addEventListener('sol-dashboard-unlocked', changed);
  window.addEventListener('sol-dashboard-journal-left', changed);
  // The router, a move (moves.js) and the trail of links (places.js) say when
  // something of theirs changed.
  window.solBackHost = { changed };
  changed();
})();
