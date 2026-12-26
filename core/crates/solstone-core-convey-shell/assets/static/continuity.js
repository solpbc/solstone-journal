// SPDX-License-Identifier: AGPL-3.0-only
// Copyright (c) 2026 sol pbc

// When the page may ask the journal again.
//
// The page rests while it is hidden, or its app says it isn't on screen, while
// its link is known to be lost, and while the dashboard is locked. It has returned once none of those holds and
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
  // How often the PIN has been needed on this page, or the journal it was opened
  // from was left: another one answers, or the owner's access has ended.
  let locks = 0;
  window.addEventListener('sol-dashboard-pin-needed', () => { locks += 1; });
  window.addEventListener('sol-dashboard-journal-left', () => { locks += 1; });
  // The page rested, and the return from it hasn't been told yet.
  let resting = false;
  // The question this return asks. Anything that ends the return, or starts
  // another, ends the question too, so an answer from before can't tell it.
  let question = null;

  function fence() {
    question?.abort();
    question = new AbortController();
    return question.signal;
  }

  const outOfUse = () => document.hidden === true || window.solDashboardHost?.onScreen === false
    || window.appEvents.linkLost();
  const covered = () => window.solDashboardLock?.covered === true;

  function run(subscriber) {
    if (subscriber.running) {
      subscriber.again = true;
      return;
    }
    subscriber.running = true;
    Promise.resolve()
      .then(() => {
        // The page can rest again before this runs. The next return tells it.
        if (resting || !subscribers.has(subscriber)) return undefined;
        subscriber.again = false;
        return subscriber.fn();
      })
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
    fence();
    if (resting) return;
    resting = true;
    subscribers.forEach((subscriber) => {
      subscriber.owed = true;
      subscriber.onRest?.();
    });
  }

  // `answered`: the journal has just answered, so there is nothing to ask.
  async function reconsider(answered) {
    const signal = fence();
    if (outOfUse()) {
      rest();
      return;
    }
    // A lock covers the page for a moment on every move, too. That is no rest,
    // but nothing returns behind a cover.
    if (!resting || covered()) return;
    const owed = Array.from(subscribers).some((subscriber) => subscriber.owed);
    // No answer means the link is lost. Its own return comes through here.
    if (owed && !answered && !(await window.appEvents.verify(signal))) return;
    if (signal.aborted || outOfUse() || covered()) return;
    resting = false;
    subscribers.forEach((subscriber) => {
      if (!subscriber.owed) return;
      subscriber.owed = false;
      run(subscriber);
    });
  }

  document.addEventListener('visibilitychange', () => reconsider(false));
  window.addEventListener('sol-host-state', () => reconsider(false));
  window.addEventListener('sol-dashboard-pin-needed', rest);
  window.addEventListener('sol-dashboard-unlocked', () => reconsider(false));
  window.appEvents.onLink((lost) => reconsider(!lost));

  window.solContinuity = {
    // What returns by itself waits now.
    resting: () => resting && (outOfUse() || covered()),

    // For work that goes on over several requests. What it returns answers true
    // until the PIN is needed or the journal is left, and never again after that,
    // however short it was:
    //
    //     const still = solContinuity.visit();
    //     for (const item of items) { if (!still()) break; await change(item); }
    visit() {
      const needed = () => window.solDashboardLock?.pinNeeded === true;
      const at = needed() ? -1 : locks;
      return () => !needed() && at === locks;
    },

    // For work that sends more without a new press. Taken at the press, and asked
    // right before each send:
    //
    //     const whose = solContinuity.thisJournal();
    //     if ((await whose()) === 'same') await send(part);
    //
    // Each time it reads which journal answers now, and says 'same', 'other',
    // 'refused' when it won't say, 'unread' when no usable answer came, or
    // 'unproved': its name came or went, or it has none. A journal with no name is
    // the same one only while the stream that was open at the press still is. When
    // none was open yet, only the first send goes: that one is the press itself.
    // An answer from before the stream changed says nothing about who gets the
    // send, so it is asked for again. Nothing here waits for a PIN. `visit()`
    // tells about that.
    //
    // `whose.journal` is what the journal was called in the last answer that said
    // 'same', 'unmarked' included, and undefined until there is one. A request can
    // carry it for the journal to compare: in its body only, never in an address,
    // a log line or an error.
    thisJournal() {
      const lock = window.solDashboardLock;
      const open = () => window.appEvents.openStream();
      const stream = open();
      let name = lock.journalName;
      const atPress = name === null
        ? lock.whoAnswers().then((answer) => (!stream || stream === open() ? answer?.name ?? null : null)) : null;
      let asked = 0;
      const whose = async () => {
        let first = (asked += 1) === 1;
        for (let reads = 0; reads < 3; reads += 1) {
          const before = open();
          const [then, answer] = await Promise.all([atPress, lock.whoAnswers()]);
          name ??= then;
          if (!answer || answer.strange) return 'unread';
          if (answer.refused) return 'refused';
          if (lock.doubtful) return 'unproved';
          const now = answer.name;
          // With no stream to go by, the first answer to the press is what it is held to.
          if (!stream && first) name ??= now;
          const byName = !!name && ![name, now].includes('unmarked');
          if (byName && now !== name) return 'other';
          if (name && now !== name) return 'unproved';
          const after = open();
          // Also when that stream has gone again.
          if (before !== after || answer.late) {
            if (before) first = false;
            continue;
          }
          const unbroken = stream ? stream === after : first;
          if (unbroken) name ??= now;
          if (!(byName || unbroken)) return 'unproved';
          whose.journal = now;
          return 'same';
        }
        return 'unread';
      };
      return whose;
    },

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
