// SPDX-License-Identifier: AGPL-3.0-only
// Copyright (c) 2026 sol pbc

// When the page may ask the journal again.
//
// The page rests while it is hidden, while its link is known to be lost, and
// while the dashboard is locked. It has returned once none of those holds and
// the journal has answered since. Whatever ended, and however many of them
// ended together, that is one return, and each subscriber hears it once.
//
//     const stop = solContinuity.onReturn(fn, { onRest });
//
// `fn` may answer with a promise. A return that lands before it settles runs
// `fn` once more afterwards, so nothing that changed during a read is missed
// and no read is stacked on another.
(function () {
  const subscribers = new Set();
  // The page rested, and the return from it hasn't been told yet.
  let resting = false;
  let ticket = 0;

  const outOfUse = () => document.hidden === true || window.appEvents.linkLost();
  const covered = () => window.solDashboardLock?.covered === true;

  function run(subscriber) {
    if (subscriber.running) {
      subscriber.again = true;
      return;
    }
    subscriber.running = true;
    Promise.resolve()
      .then(() => (subscribers.has(subscriber) ? subscriber.fn() : undefined))
      .catch((error) => window.logError?.(error, { context: 'continuity-return' }))
      .then(() => {
        subscriber.running = false;
        const again = subscriber.again;
        subscriber.again = false;
        // While the page rests again, the next return tells it.
        if (again && !resting && subscribers.has(subscriber)) run(subscriber);
      });
  }

  function rest() {
    if (resting) return;
    resting = true;
    subscribers.forEach((subscriber) => {
      subscriber.owed = true;
      subscriber.onRest?.();
    });
  }

  // `answered`: the journal has just answered, so there is nothing to ask.
  async function reconsider(answered) {
    const mine = ++ticket;
    if (outOfUse()) {
      rest();
      return;
    }
    // A lock covers the page for a moment on every move, too. That is no rest,
    // but nothing returns behind a cover.
    if (!resting || covered()) return;
    const owed = Array.from(subscribers).some((subscriber) => subscriber.owed);
    // No answer means the link is lost. Its own return comes through here.
    if (owed && !answered && !(await window.appEvents.verify())) return;
    if (mine !== ticket || outOfUse() || covered()) return;
    resting = false;
    subscribers.forEach((subscriber) => {
      if (!subscriber.owed) return;
      subscriber.owed = false;
      run(subscriber);
    });
  }

  document.addEventListener('visibilitychange', () => reconsider(false));
  window.addEventListener('sol-dashboard-lock-engaged', rest);
  window.addEventListener('sol-dashboard-unlocked', () => reconsider(false));
  window.appEvents.onLink((lost) => reconsider(!lost));

  window.solContinuity = {
    // Nothing the page does by itself asks the journal now.
    resting: () => resting && (outOfUse() || covered()),

    // Something that starts while the page may ask has just read what it
    // needs, so it is owed nothing until the page next rests.
    onReturn(fn, { onRest = null } = {}) {
      const owed = window.solContinuity.resting();
      const subscriber = { fn, onRest, owed, running: false, again: false };
      subscribers.add(subscriber);
      return () => { subscribers.delete(subscriber); };
    }
  };

  reconsider(false);
})();
