// SPDX-License-Identifier: AGPL-3.0-only
// Copyright (c) 2026 sol pbc

// What became of a change.
//
//     SolWrites.settle(ctx, { subject, intent, first, send, check, shown, refused, kind, repeatable, unasked, carries, late, where })
//
// A change is sent once. Its reply can be lost after the journal has saved
// it, and the journal can save it and then answer with an error, so a failed
// reply is not proof that nothing changed. `settle` never sends a change
// again: it reads the saved state and says what that shows.
//
// `subject` is the one thing being set, its id included, and `intent` is all
// that `send` sends for it. The same intent again, while the first has no
// answer, is the same act: it waits for that answer and sends nothing, also
// from a view the owner left and came back to. A new intent takes over the
// question, and goes only once the older change has been answered. If that
// answer doesn't come, or the link goes, it is `not_sent`. Nothing here is
// sent by a timer, a return, a lock or the view going.
//
// A change whose reply was lost may still land, however long ago that was, and
// a read that doesn't show it yet doesn't say otherwise. It could then be made
// twice, or undo a newer one. So it stays open until a read shows it, and any
// later press for that subject first reads, then asks the owner, who is told
// it may already be done.
//
// Only `repeatable` sends the same again without asking. It is for setting a
// value and nothing else: a change that also starts, makes or sends something
// is not. Every other change has a `kind`, a fixed word such as 'add'. A value
// may have one too, and then it names that one setting and no other.
//
// A notice about a change whose view is gone leads to `where`: the page's address
// without what follows its `#`, unless the view names a place on itself. That is an
// address a link could have, with a section or a tab after its `#`. It has no query and
// nothing the owner typed or searched for, because the notice carries it.
//
// `unasked` is for a change the page starts by itself. Where the owner would be
// asked, it is `not_sent` instead, and no notice tells of it.
//
// `carries` is an object of the view's own, one for each press, that stands for the
// words this change has in it. The view keeps it with those words, and names it in the
// `out` of its `save()` (places.js). What becomes of them is what becomes of this
// change, whatever else is sent for the same subject: `standing` says it.
//
// An owner who left while a change was out and is back has never stopped waiting for it.
// The view makes that press again, with `takeUp(out)` in place of new `carries`, so it is
// drawn, limited and told like any other. Such a press never sends: it waits for the
// change it stands for, or ends with what became of that. Where there was none, or it
// failed, it is `not_sent`, and where nobody knows `unconfirmed`. A newer press for the
// same subject comes first, and this one is `dropped`.
//
// The kind and the view's name are all that a reload or a lock leaves of a
// change still open. Afterwards the first press of each change of that kind
// asks: once for each setting, and for a setting with its own kind just once.
// If the one from before the lock is still on its way, a yes waits for it to end.
// Where that one was made and this one can be made twice, this one isn't sent and
// is `unconfirmed`: nobody knows any more whether it was the same.
// Another kind of change to the same subject waits for one on its way without a
// question. Once that is lost it no longer waits, and isn't asked about.
//
// `first` is for what has to be known before the change can go, such as what was
// there before. It only reads, and `send` is given what it answers with. Until
// it has, nothing has been sent, so a lock, a lost link or a view that goes ends
// the change right there, also when the lock is long over by the time the read
// is answered. A `send` that reads by itself can't be stopped like that. Where
// the read settles the question, `first` calls the function it is given with
// the result, and nothing goes. If it throws, the change is `not_sent`, or
// `denied`. It is given `{ asked }` too: true when the owner has just said to go on
// although an earlier change is in doubt. A read can then show the earlier one.
//
// `check` reads the saved state and answers true when it shows this change.
// Better, it answers with what it read and `shown` is asked about that, so a
// later press can ask it too; a change told by comparing with what was there
// before has to. Without either, only the reply can confirm a change.
//
// `refused` is a list of statuses and reason codes, or a function of the
// error: only what the endpoint answers before it changes anything.
//
// Resolves with `{ state, value, error, earlier }`, and never rejects:
//
//   saved        a readable reply said so (`value`), or `check` saw it. A reply
//                can still say in its body that it did only part. `earlier`: it
//                was the unconfirmed one before, and this press sent nothing
//   refused      an answer the caller lists as given before any change
//   denied       access was refused; if it has ended, the page is on its way out
//   not_sent     it never left this page; the control must not look saved. Not
//                said of one that was on its way when the link was lost or the
//                page was hidden
//   unconfirmed  none of these; it may be saved, now or later. If its answer
//                still comes while the view is there, `late` is called with it
//   dropped      a newer act took over, or the view went: draw nothing. What
//                becomes of it after that reaches the owner as a notice. `gone` says
//                the view went, or access ended, and `unsent` that this one
//                hadn't left: a run of several then stops, and says what it left
//
// A lock covers the view and leaves it there, with whatever waits for an answer.
// Nothing is told behind it. At the unlock, before the view's own return, every
// change that was open gets its answer: `not_sent` if it never was, or else
// `unconfirmed`, also when a reply came meanwhile. What the change was is gone by
// then, and what the reply said of it with it, so the next press of its kind asks.
// One that nobody waits for any more reaches the owner as a notice, as without a
// lock, but in the shell's words.
//
// `page()` is the context of a page that isn't a view, and of a change that has
// to outlive the view it was made in.
(function () {
  // How long a reply may take before the saved state is read instead, and how
  // long the whole question may stay open while the page is on screen.
  const ANSWER_MS = 30000;
  const LIMIT_MS = 60000;
  // Between reads that got no answer while the link isn't known to be lost.
  const AGAIN_MS = 5000;
  // The views and kinds of change that a reload left with one nobody can speak
  // for. Never what the change was.
  const OPEN_KEY = 'solstone.openWrites';
  // As a number, so that what is stored, also during a lock, names neither.
  const markOf = (view, kind) => {
    let mark = 5381;
    for (const letter of `${view} ${kind}`) mark = ((mark * 33) ^ letter.charCodeAt(0)) >>> 0;
    return mark.toString(36);
  };

  // The views with a question open, by their context.
  const pages = new Map();

  // The last change to each subject that nothing has settled, whichever visit
  // to the view sent it:
  //   lostAt   when its reply was lost, or null
  //   doubted  the owner was told it couldn't be confirmed
  //   done     the reply that said so, after all
  //   loose    the same change was sent before, and that one may still land
  //   asking   the acts waiting for its reply
  const unsettled = new Map();
  // By what a view gave as `carries`: how the act that took it stands. A view, or a
  // place it left, can hold on to that for long, so there is nothing in it of what was
  // sent or answered:
  //   saved  the act ended as saved
  //   open   it hasn't ended
  //   fate   its change, once it has one: `answered` as above, and `over` once it is
  //   over   when the act ended
  const carriers = new WeakMap();
  const takenUp = new WeakSet(); // those of a press made again on a return (`takeUp`)
  // Made out here: one made in `settle` would keep all that a change is about.
  const nothing = () => {};
  const keyOf = (ctx, subject) => `${ctx.view}\u0000${subject}`;
  // What a lock leaves of a subject while its change is on its way: a number of
  // this page's own, for whether the next change has to wait. It proves nothing
  // else, is never stored, and goes when the change has ended.
  const salt = Math.random();
  const aboutOf = (key) => markOf(salt, key);

  function stored() {
    try {
      const list = JSON.parse(window.sessionStorage.getItem(OPEN_KEY));
      return Array.isArray(list) ? list.filter((mark) => typeof mark === 'string') : [];
    } catch {
      return [];
    }
  }
  const carried = new Set(stored());
  // Those the owner has answered for since: by subject and intent, so that one
  // answer never speaks for another change.
  const vouched = new Set();

  // Changes from before a lock that may still land, or that the owner was told
  // may have been made, without what they were.
  const sealed = new Set();
  // From a lock until the unlock. Nothing is told or sent meanwhile.
  let locked = false;
  // Those of `sealed` whose reply came, or was lost, behind the lock.
  const behind = new Set();

  const marksOf = (list) => Array.from(list).filter((sent) => !sent.done).map((sent) => sent.mark);
  const guarded = (mark) => carried.has(mark) || marksOf(sealed).includes(mark);

  function store() {
    const open = new Set([...carried, ...marksOf(sealed), ...marksOf(unsettled.values())]);
    try {
      if (open.size) window.sessionStorage.setItem(OPEN_KEY, JSON.stringify(Array.from(open)));
      else window.sessionStorage.removeItem(OPEN_KEY);
    } catch { /* A page without storage only forgets on a reload. */ }
  }

  function forget() {
    try {
      window.sessionStorage.removeItem(OPEN_KEY);
    } catch { /* Nothing was stored. */ }
  }

  // A clock that stands still while the page is hidden, or its app says it
  // isn't on screen.
  const offScreen = () => document.hidden || window.solDashboardHost?.onScreen === false;
  let hiddenMs = 0;
  let hiddenAt = offScreen() ? Date.now() : null;
  const followScreen = () => {
    if (offScreen()) hiddenAt ??= Date.now();
    else if (hiddenAt !== null) {
      hiddenMs += Date.now() - hiddenAt;
      hiddenAt = null;
    }
  };
  document.addEventListener('visibilitychange', followScreen);
  window.addEventListener('sol-host-state', followScreen);
  const onScreenMs = () => (hiddenAt ?? Date.now()) - hiddenMs;

  // Ends what is open on a page that goes, or that nobody may hear from again.
  function drop(page) {
    Array.from(page.acts.values()).forEach((act) => act.end({ state: 'dropped', gone: true }));
    page.owed.splice(0).forEach(({ finish, sent }) => finish({ state: 'dropped', gone: true, unsent: !sent }));
  }

  // Closes what is open on a page that stays. Each act still gets its answer,
  // from `tell`, and until then only that is kept.
  function close(page) {
    Array.from(page.acts.values()).forEach((act) => page.owed.push(act.close()));
  }

  // Answers with the changes it told of.
  function tell(page) {
    return page.owed.splice(0).map(({ finish, sent }) => {
      const gone = Boolean(sent) && sent.answered !== 'not_sent';
      if (gone) sent.doubted = true;
      finish({ state: gone ? 'unconfirmed' : 'not_sent' });
      return sent;
    });
  }

  // What became of a change from before a lock that no control waits for.
  function report(sent) {
    let state = '';
    if (sent.answered === 'refused' || sent.answered === 'not_sent') state = 'not_sent';
    else if (sent.answered === 'unknown' && !sent.doubted) {
      state = 'unconfirmed';
      sent.doubted = true;
    }
    if (!sent.unasked) notice(unsettledText(state), `/app/${sent.view}/`);
  }

  // Lets go of a change from before a lock once it can't land any more, unless
  // the owner was told it may have been made: the same press again would make a
  // second one.
  function unseal(sent) {
    if (!sent.answered || sent.answered === 'unknown' || sent.loose) return;
    if (sent.answered === 'saved' && sent.doubted && !sent.repeatable) return;
    if (sealed.delete(sent)) store();
  }

  function standingOf(stands) {
    if (stands?.saved) return 'saved';
    if (!stands?.fate || (stands.fate.answered && stands.fate.answered !== 'saved')) return null;
    return stands.fate.answered ? 'saved' : 'going';
  }

  // Where the words stand that `out` stands for, each given as `carries`: 'saved' once
  // the journal has all of them, 'going' while none has failed and one has no answer
  // yet. Null for anything else, and so for one that was never sent, was refused or
  // lost, or waits behind another change.
  function standing(out) {
    if (!out?.length) return null;
    const all = out.map((one) => standingOf(carriers.get(one)));
    if (all.includes(null)) return null;
    return all.includes('going') ? 'going' : 'saved';
  }

  // Whether the journal has the change that `one` stands for, or can still get it: it has
  // no answer yet, waits to go, or its answer was lost. Not one that was refused, that
  // ended without going, or that nothing was started with.
  function canLand(one) {
    if (!one) return false;
    const stands = carriers.get(one);
    if (!stands) return false;
    if (stands.saved) return true;
    return stands.fate ? !stands.fate.answered || ['saved', 'unknown'].includes(stands.fate.answered) : stands.open;
  }

  // For a view: which changes its typed words went with. They are the ones that went only
  // while they are the same words and for the same thing (`about`, all that says where
  // they go): the owner can type on, or pick another facet, while a change is out.
  // `out` is the `carries` they went as, or the list of them.
  //
  // With a `name` it is the same one each time, so that a view knows on a return what else
  // it has sent. It ends with the page, and when the journal is left.
  const namedWords = new Map();
  window.addEventListener('sol-dashboard-journal-left', () => {
    namedWords.forEach((one) => one.end());
    namedWords.clear();
  });
  function sentWords(name) {
    if (name && namedWords.has(name)) return namedWords.get(name).words;
    const all = new Map();
    const standOf = ({ out }) => standing([].concat(out));
    // Those that say what the journal has, or will have, the newest last. A change goes
    // only after the one before it, so the last that was saved leaves none before it.
    const live = (about) => {
      // One is noted here before its change is started.
      const list = (all.get(about) || []).filter(({ out }) => [].concat(out).some((one) => one && (!carriers.has(one) || canLand(one))));
      return list.slice(Math.max(0, list.map(standOf).lastIndexOf('saved')));
    };
    const words = {
      went(about, words, out) { all.set(about, [...live(about).filter((one) => one.out !== out), { words, out }]); },
      // The press they went with is over: what it hadn't started doesn't go any more.
      over(about, out) {
        const one = (all.get(about) || []).find((each) => each.out === out);
        if (one) one.out = [].concat(out).filter((each) => carriers.has(each));
      },
      out(about, words) {
        const one = live(about).at(-1);
        return one && one.words === words ? one.out : null;
      },
      // Whether the journal has, or can still get, others than these from here, also from
      // a change before the last one. Its own text is then a change like any other, where
      // the owner has typed it: a field nobody typed in never holds one.
      others(about, words) {
        return live(about).some((one) => one.words !== words);
      },
      // Whether any of them can still land, or nobody knows, whatever its words.
      any(about) { return live(about).length > 0; },
      // Call it when the journal's own text is drawn again. What it had taken on by then
      // has nothing to do with what is typed from here on, though it can be the same
      // words: the journal may have moved on in between.
      drawn(about) {
        (about === undefined ? [...all.keys()] : [about]).forEach((key) => {
          const left = live(key).filter((one) => standOf(one) !== 'saved');
          if (left.length) all.set(key, left);
          else all.delete(key);
        });
      }
    };
    if (name) namedWords.set(name, { words, end: () => all.clear() });
    return words;
  }

  function pageOf(ctx) {
    let page = pages.get(ctx);
    if (page) return page;
    page = {
      acts: new Map(),
      owed: [], // the answers a lock holds back
      waiting: new Set() // reads to make on the next return
    };
    pages.set(ctx, page);
    const stopLink = window.appEvents.onLink((lost) => {
      if (lost) page.acts.forEach((act) => act.unsent?.());
    });
    ctx.onReturn(() => { Array.from(page.waiting).forEach((look) => look()); });
    ctx.onDispose(() => {
      stopLink();
      const unsent = Array.from(page.acts.values()).filter((act) => act.held);
      drop(page);
      pages.delete(ctx);
      // A lost change outlives the view, and must not keep it.
      unsettled.forEach((sent) => { if (sent.page === page) sent.page = sent.late = null; });
      unsent.forEach((act) => { if (!act.unasked) notice(unsettledText('not_sent'), act.where); });
    });
    return page;
  }

  // For when nothing on the page is waiting to say it any more. `where` is the
  // address the change was made at.
  function notice(title, where) {
    if (!title) return;
    window.AppServices?.notifications?.show({ icon: 'triangle-alert', title, action: where });
  }

  // `send` keeps a refusal from taking the page away, since some are ordinary
  // answers. If access has really ended, this read takes it.
  function checkAccess() {
    window.apiJson('/api/shell', { scope: 'shell' }).catch(() => {});
  }

  function settle(ctx, {
    subject, intent, first = null, send, check, shown, refused = [], kind = '', repeatable = false, unasked = false, carries = null, late = null,
    where = window.location.pathname, answerMs = ANSWER_MS, limitMs = LIMIT_MS
  }) {
    if (intent === undefined) throw new TypeError(`no intent for ${subject}`);
    if (!repeatable && !kind) throw new TypeError(`no kind for ${subject}`);
    if (ctx.disposed) return Promise.resolve({ state: 'dropped', gone: true, unsent: true });
    const page = pageOf(ctx);
    // A press from just before the lock, which got here behind it.
    if (locked) return new Promise((finish) => page.owed.push({ finish, sent: null }));
    const before = page.acts.get(subject);
    const again = takenUp.has(carries);
    const older = again ? carriers.get(carries) : null;
    if (before && before.intent === intent) {
      if (carries) carriers.set(carries, before.stands);
      return before.result;
    }
    if (again && before) return Promise.resolve({ state: 'dropped' });

    const key = keyOf(ctx, subject);
    const mark = markOf(ctx.view, kind || 'value');
    const voucher = repeatable ? key : `${key}\u0000${intent}`;
    let finish;
    let open = true;
    let overdue = false;
    let looking = false;
    let failure = null;
    let change = null; // this change, or the same one sent by an earlier press
    let doubted = null; // the same change, sent earlier, that this press asks about
    let asked = null; // the change whose reply this act is waiting for
    let insisted = false; // the owner said to go on although an earlier change is in doubt
    let vouch = null; // lets go of that doubt, once this change goes
    const ended = window.SolStore.createAbort();
    const timers = new Set();
    const act = {
      stands: { saved: false, open: true, fate: null, over: null },
      intent,
      unasked,
      where,
      held: false, // it hasn't been sent, and nobody has been asked about it
      result: new Promise((resolve) => { finish = resolve; })
    };
    act.stands.over = act.result.then(nothing);
    if (carries) carriers.set(carries, act.stands);

    function goesWith(sent) {
      change = sent;
      act.stands.fate = sent.fate;
    }

    function later(fn, ms) {
      const id = ctx.setTimeout(() => {
        timers.delete(id);
        fn();
      }, ms);
      timers.add(id);
    }

    act.end = (result) => {
      if (!open) return;
      act.stands.saved = result.state === 'saved';
      act.close();
      finish(result);
    };

    // Stops everything about it but its answer.
    act.close = () => {
      open = act.stands.open = false;
      timers.forEach((id) => ctx.clearTimeout(id));
      page.waiting.delete(look);
      asked?.asking.delete(act);
      if (page.acts.get(subject) === act) page.acts.delete(subject);
      ended.abort();
      return { finish, sent: change || doubted };
    };

    function unconfirmed() {
      if (open && change) change.doubted = true;
      act.end({ state: 'unconfirmed', error: failure });
    }

    function wait(on) {
      asked = on;
      on.asking.add(act);
      return on.answer;
    }

    // Whether the saved state, read now, shows a change; and if so, it is
    // settled. Another change to the subject can only be asked by its `shown`.
    async function finds(sent) {
      const read = await check();
      if ((sent.shown ? sent.shown(read) : sent.intent === intent && read) !== true) return false;
      if (unsettled.get(key) === sent) {
        if (sent.loose) sent.done = { state: 'saved' };
        else unsettled.delete(key);
        store();
      }
      return true;
    }

    // Reads the saved state. Only a read that got no answer is asked again.
    async function look() {
      if (!open || looking) return;
      const answered = change.lostAt !== null;
      if (!check) {
        if (answered || overdue) unconfirmed();
        return;
      }
      page.waiting.add(look);
      if (window.solContinuity.resting()) {
        if (overdue && !offScreen()) unconfirmed();
        return;
      }
      looking = true;
      let found = false;
      let again = false;
      try {
        found = await finds(change);
      } catch (error) {
        const outcome = window.readOutcome(error);
        if (outcome === 'denied') act.end({ state: 'denied', error });
        again = outcome === 'transient';
      } finally {
        looking = false;
      }
      if (!open) return;
      if (found) act.end({ state: 'saved' });
      else if (overdue || (answered && !again)) unconfirmed();
      else if (again) later(look, AGAIN_MS);
      // The answer went missing while this read was out.
      else if (change.lostAt !== null) look();
    }

    // The question's own limit, with one more look before it ends unanswered.
    function limit(until) {
      const left = until - onScreenMs();
      if (left > 0) {
        later(() => limit(until), offScreen() ? Math.max(left, AGAIN_MS) : left);
        return;
      }
      overdue = true;
      look();
    }

    // Sends the change, once. What it leaves in `unsettled` outlives this act
    // and its view.
    const say = (title) => { if (!unasked) notice(title, act.where); };

    function dispatch(loose, known) {
      vouch?.();
      const sent = {
        view: ctx.view === 'page' ? String(act.where).split(/[/#]/)[2] || 'home' : ctx.view,
        mark, intent, shown, repeatable, unasked, loose, page, late,
        lostAt: null, doubted: false, answered: null, done: null, asking: new Set(),
        fate: { answered: null, over: null }
      };
      unsettled.set(key, sent);
      store();
      sent.answer = (async () => {
        try {
          const value = await send(known);
          return { state: 'saved', value };
        } catch (error) {
          return { state: window.writeOutcome(error, { refused }), error };
        }
      })().then((answer) => {
        if (answer.state === 'denied') checkAccess();
        sent.answered = sent.fate.answered = answer.state;
        sent.about = null;
        if (sealed.has(sent)) {
          if (locked) behind.add(sent);
          else {
            report(sent);
            unseal(sent);
          }
        }
        const untold = !sent.asking.size;
        if (answer.state === 'unknown') {
          sent.lostAt = Date.now();
          if (untold && !sent.doubted && unsettled.get(key) === sent) {
            say(unsettledText('unconfirmed'));
          }
        } else if (unsettled.get(key) === sent) {
          const tell = untold && sent.doubted ? sent.late : null;
          // Told it couldn't be confirmed, the owner who presses the same
          // again is asking about this one, not for another.
          const owed = untold && sent.doubted && !tell && !repeatable;
          if (answer.state === 'saved' && (owed || sent.loose)) sent.done = answer;
          else if (sent.loose) sent.lostAt = Date.now(); // for the one before it
          else unsettled.delete(key);
          store();
          if (tell) tell(answer);
          else if (untold) {
            say(answer.state === 'refused' ? answer.error?.serverMessage
              : answer.state === 'not_sent' ? unsettledText('not_sent') : '');
          }
        }
        return answer;
      });
      sent.over = sent.fate.over = sent.answer.then(nothing, nothing);
      return sent;
    }

    // Until the change goes, a lost link or a wait that takes too long ends it.
    // Whoever waits clears `act.unsent` afterwards, and with it the time limit.
    function waitUnsent() {
      const unsent = () => act.end({ state: 'not_sent' });
      act.unsent = unsent;
      if (window.appEvents.linkLost()) unsent();
      if (open) later(() => { if (act.unsent === unsent) unsent(); }, answerMs);
    }

    // True once the older change has been answered.
    async function turn(older) {
      waitUnsent();
      const answer = await wait(older);
      older.asking.delete(act);
      if (answer.state === 'denied') act.end(answer);
      if (answer.state === 'unknown') act.unsent();
      act.unsent = null;
      return open;
    }

    // Waits for changes from before a lock to end. What they were is gone: where
    // one may still land, or wasn't allowed, this one isn't sent.
    async function sealedOver(out) {
      if (out.some((sent) => !sent.answered)) {
        act.held = true;
        waitUnsent();
        if (!open) return;
        // One that has ended itself doesn't hang on them any longer.
        await Promise.race([
          Promise.all(out.map((sent) => sent.over)),
          new Promise((stop) => ended.signal.addEventListener('abort', stop))
        ]);
        act.unsent = null;
      }
      if (out.some((sent) => ['unknown', 'denied'].includes(sent.answered))) act.end({ state: 'not_sent' });
    }

    // True when the saved state shows that the last change was made.
    async function landed(last) {
      if (!check) return false;
      try {
        return await finds(last);
      } catch (error) {
        failure = error;
        if (window.readOutcome(error) === 'denied') act.end({ state: 'denied', error });
        else held(last);
        return false;
      }
    }

    function held(last) {
      if (last?.intent !== intent) act.end({ state: 'not_sent' });
      else {
        goesWith(last);
        unconfirmed();
      }
    }

    // The owner is told that an earlier change may already be done, or may
    // still go through, and says whether this one goes all the same.
    async function acknowledged() {
      const answer = await window.SolQuestion.ask({
        message: window.JournalI18n.render('journal.window.shared.write.again.question'),
        action: window.JournalI18n.render('journal.window.shared.write.again.action'),
        signal: ended.signal
      });
      return answer !== null && answer !== false;
    }

    // Whether this change may be sent, given the last one to its subject.
    // Ends the act when it may not.
    async function mayGo(last) {
      const same = last?.intent === intent;
      doubted = same ? last : null;
      if (last ? last.lostAt !== null || (same && last.done && !repeatable) : false) {
        if (window.appEvents.linkLost()) {
          held(last);
          return false;
        }
        if (same && last.done && !check) {
          unsettled.delete(key);
          act.end({ ...last.done, earlier: true });
          return false;
        }
        const found = await landed(last);
        if (!open) return false;
        if (found && same) {
          act.end({ state: 'saved', earlier: true });
          return false;
        }
        if (found && !last.loose) return true;
        // It was made, and isn't there any more.
        if (last.done && !last.loose) return true;
      }
      if (same && repeatable) return true;
      if (last && last.lostAt === null && !last.loose) return true;
      if (unasked) {
        act.end({ state: 'not_sent' });
        return false;
      }
      const out = onItsWaySealed((sent) => sent.mark === mark);
      act.held = false;
      if (!(await acknowledged())) {
        held(last);
        return false;
      }
      insisted = true;
      await sealedOver(out);
      if (!open) return false;
      // What can be made twice goes only if none of them was made.
      if (!repeatable && out.some((sent) => sent.answered === 'saved')) act.end({ state: 'unconfirmed' });
      // It may have landed while the question was open.
      if (last && await landed(last) && same) act.end({ state: 'saved', earlier: true });
      // The owner has answered for it.
      if (!open) return false;
      vouch = () => {
        if (!last && repeatable && kind) {
          carried.delete(mark);
          sealed.forEach((sent) => { if (sent.mark === mark) sealed.delete(sent); });
        } else if (!last) vouched.add(voucher);
      };
      return true;
    }

    const onItsWay = (sent) => sent && sent.lostAt === null && !sent.done;
    const onItsWaySealed = (which) => Array.from(sealed).filter((sent) => !sent.answered && which(sent));

    // What `first` answers with. The act may have ended by then.
    async function readFirst() {
      act.held = true;
      waitUnsent();
      if (!open) return undefined;
      try {
        return await first((result) => act.end(result), { asked: insisted });
      } catch (error) {
        act.end({ state: window.readOutcome(error) === 'denied' ? 'denied' : 'not_sent', error });
        return undefined;
      } finally {
        act.unsent = null;
      }
    }

    // What became of the change that this press stands for, once it isn't on its way.
    async function tellOlder() {
      act.stands.fate = older?.fate || null;
      const how = older?.saved ? 'saved' : older?.fate && (older.fate.answered || 'unknown');
      if (how === 'saved') {
        // The view draws it from what `check` reads, if that comes.
        const tell = () => act.end({ state: 'saved', earlier: true });
        later(tell, answerMs);
        await check?.()?.catch?.(nothing);
        tell();
      } else act.end({ state: how === 'unknown' ? 'unconfirmed' : 'not_sent' });
    }

    async function run() {
      act.held = !again;
      let last = unsettled.get(key);
      if (again && !(older?.fate && last?.fate === older.fate && onItsWay(last))) {
        await tellOlder();
        return;
      }
      if (!again && onItsWay(last) && last.intent !== intent) {
        if (!(await turn(last))) return;
        last = unsettled.get(key);
      }
      // Another kind of change to the same thing goes first, as it does without a
      // lock. One of this kind is asked about.
      const others = again ? [] : onItsWaySealed((sent) => sent.about === aboutOf(key) && sent.mark !== mark);
      if (others.length) {
        await sealedOver(others);
        if (!open) return;
        last = unsettled.get(key);
      }
      if (onItsWay(last)) {
        goesWith(last);
        change.page = page;
        change.late = late;
      } else {
        // With nothing in the way it goes in the same turn as the press.
        const free = !last && (!guarded(mark) || vouched.has(voucher));
        if (!free && !(await mayGo(last))) return;
        // The page, a lock or another press may have ended this one meanwhile.
        if (!open) return;
        const known = first ? await readFirst() : undefined;
        if (!open) return;
        const now = unsettled.get(key);
        if (now && now !== last) {
          act.end({ state: 'not_sent' });
          return;
        }
        // A lock can be found out only by asking. It ends this one here, before the
        // earlier change is let go of for it.
        if (window.solDashboardLock?.pinNeeded) {
          act.end({ state: 'not_sent' });
          return;
        }
        goesWith(dispatch(Boolean(now && !insisted && last.intent === intent && (last.lostAt !== null || last.loose)), known));
      }
      act.held = false;
      limit(onScreenMs() + limitMs);
      if (change === last) look();
      later(look, answerMs);
      const answer = await wait(change);
      if (answer.state !== 'unknown') {
        act.end(answer);
        return;
      }
      failure = answer.error;
      look();
    }

    page.acts.set(subject, act);
    before?.end({ state: 'dropped' });
    run().catch((error) => {
      window.logError?.(error, { context: 'writes-settle' });
      act.end({ state: change ? 'unconfirmed' : 'not_sent', error });
    });
    return act.result;
  }

  // The owner's sentence for a change with no proof either way, or one that
  // never left. The other states have the view's own words.
  function unsettledText(state) {
    if (state === 'unconfirmed') return window.JournalI18n.render('journal.window.shared.write.unconfirmed');
    if (state === 'not_sent') return window.JournalI18n.render('journal.window.shared.write.not.sent');
    return '';
  }

  let whole = null;
  function wholePage() {
    whole ||= {
      // One name for the whole document: a change can go, or be asked about, once
      // the owner has moved on, and still has to find the one before it.
      view: 'page',
      disposed: false,
      setTimeout: (fn, ms) => window.setTimeout(fn, ms),
      clearTimeout: (id) => window.clearTimeout(id),
      // A view that goes takes its own reads with it, but not these.
      read: (url, options) => window.apiJson(url, { ...options, scope: 'shell' }),
      onReturn: (fn) => window.solContinuity.onReturn(fn),
      onDispose() {}
    };
    return whole;
  }

  function forgetAll() {
    [unsettled, sealed, behind, carried, vouched].forEach((held) => held.clear());
    forget();
  }

  // The first to hear of an unlock (continuity.js asks the journal before a view
  // returns), so a control is free by the time its view reads again. A cover that
  // was no lock left nothing to tell.
  window.addEventListener('sol-dashboard-unlocked', () => {
    locked = false;
    const told = new Set(Array.from(pages.values()).flatMap(tell));
    behind.forEach((sent) => { if (!told.has(sent)) report(sent); });
    behind.clear();
    sealed.forEach(unseal);
    store();
  });

  window.SolWrites = {
    settle,
    unsettledText,
    page: wholePage,

    standing,
    canLand,
    sentWords,

    // What `out` stood for, to make the same presses again on the owner's return. An entry
    // that stood for nothing, as with a second change that never went, never sends either.
    takeUp(out) {
      return (out || []).map((one) => {
        const carries = one || {};
        takenUp.add(carries);
        return carries;
      });
    },

    // `standing`, once no answer can change it any more.
    async ended(out) {
      await Promise.all(out.map(async (one) => {
        const stands = carriers.get(one);
        await stands?.over;
        await stands?.fate?.over;
      }));
      return standing(out);
    },

    // A read of the view's own has shown an unconfirmed change.
    settled(ctx, subject) {
      unsettled.delete(keyOf(ctx, subject));
      store();
    },

    // The page is covered, and may be uncovered by the same owner. Nothing open
    // may draw any more and nothing keeps what the changes were, here or in
    // storage. It still knows where one is open and of what kind, also after a
    // reload.
    lock() {
      locked = true;
      pages.forEach(close);
      unsettled.forEach((sent, key) => {
        sealed.add(sent);
        if (!sent.answered) sent.about = aboutOf(key);
        sent.intent = sent.shown = sent.page = sent.late = sent.answer = sent.done = null;
      });
      unsettled.clear();
      vouched.clear();
      store();
    },

    // Access has ended, and the page is on its way out.
    dropAll() {
      pages.forEach(drop);
      forgetAll();
    },

    // Another journal answers at this address: nothing the page knows of a change
    // holds there.
    otherJournal() {
      pages.forEach(close);
      forgetAll();
      if (!locked) pages.forEach(tell);
    }
  };
})();
