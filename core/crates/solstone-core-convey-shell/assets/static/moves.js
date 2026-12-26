// SPDX-License-Identifier: AGPL-3.0-only
// Copyright (c) 2026 sol pbc

// A move the owner asked for, from the press until there is something to show.
//
// The view on the page stays as it is, address included, until the move has
// usable data. Then `commit()` hands the page over in one turn. A read that
// gets no answer is tried again when the link returns, and only a journal that
// answers and still can't give the data makes the move fail. One move is out at
// a time: a newer one ends it, and so do cancel, Back and a real lock.
//
// What the owner sees meanwhile is decided here and nowhere else. A slow move
// says where it is going, with a way out. One the lost link holds up gets the
// dialog (websocket.js). One that failed says so over the view that stayed.
(function () {
  const PROGRESS_MS = 2000;
  // How long after a press something it set off still counts as its doing.
  const PRESS_MS = 1000;
  const SETTLE_MS = 500;
  // What a screen reader announces are words that come into a live region it already
  // knows, so a notice is on the page this long before its words and its buttons are.
  const WORDS_MS = 150;
  // After this they have been announced.
  const SAID_MS = 3000;
  // How often a move's read may lose its stream before the move has failed.
  const MAX_BROKEN = 3;
  const CONTROLS = 'a[href], button, input, select, textarea, label, summary, [role="button"], [role="switch"], [role="tab"], [role="option"]';

  const words = (id, args) => window.JournalI18n.render(id, args);

  // `to` is `{ view }`, a view by its name, or `{ place }`, a date or a part of
  // the view on the page.
  const opening = (to) => (to.view
    ? words('journal.window.shared.move.opening.view', [['view', to.view]])
    : words('journal.window.shared.move.opening.place', [['place', to.place]]));
  const failed = (to) => (to.view
    ? words('journal.window.shared.move.failed.view', [['view', to.view]])
    : words('journal.window.shared.move.failed.place', [['place', to.place]]));

  let out = null;
  let notice = null;
  let pressedAt = -Infinity;
  let pressed = null;
  let pointed = false;
  // What a move that is tried again was asked from, as `{ from }`, from the press on "try
  // again" until it runs. A glance isn't kept: it is the one that is open, or it is gone.
  let retried = null;
  let stoppedAt = -Infinity;

  // ---- what is shown over the view

  // How tall the notice is, for a sheet to keep that much clear of what it scrolls. It
  // grows with the owner's type and with a second button.
  const NOTICE_HEIGHT = '--move-notice-height';
  const measure = () => {
    if (notice) document.documentElement.style.setProperty(NOTICE_HEIGHT, `${notice.node.offsetHeight}px`);
  };
  const sized = typeof window.ResizeObserver === 'function' ? new window.ResizeObserver(measure) : null;

  // The notice that says an open is slow is on the page from the start, and in a dialog from
  // when it opens: empty and out of sight, with a line that is a live region. A screen reader
  // knows it by the time it gets its words, and can still read them once it has finished
  // what it is saying. Every other notice is made as it is needed.
  let standing = null;
  function theStanding() {
    if (!standing) {
      const node = document.querySelector('[data-notice="standing"]');
      if (node) standing = { node, line: node.querySelector('.move-notice-text') };
    }
    return standing;
  }
  function made() {
    const node = document.createElement('div');
    node.setAttribute('data-notice', '');
    const line = document.createElement('p');
    line.className = 'move-notice-text';
    node.appendChild(line);
    return { node, line };
  }
  function putToRest({ node, line, buttons }) {
    node.className = 'visually-hidden';
    ['id', 'data-kind', 'tabindex'].forEach((name) => node.removeAttribute(name));
    line.textContent = '';
    line.setAttribute('role', 'status');
    buttons.forEach((button) => { if (button.parentNode) button.remove(); });
  }

  // Focus a script sets is drawn with a ring, as if a key had brought it there. After a
  // touch or a click there is none, except on a field, which always shows it.
  const FIELDS = 'input, textarea, select, [contenteditable]';
  const focusOn = (node, byPointer) => node.focus({ preventScroll: true, ...(byPointer && !node.matches?.(FIELDS) ? { focusVisible: false } : {}) });

  // The panel a move was asked for in, if that is the last thing in the page: it says so
  // itself. A notice about it comes after it there, at the end, where Tab gets to it next.
  // Every other one is early in the page. Held loosely, or it would keep a view that is gone.
  function lastPanel(control) {
    const panel = control?.closest?.('[data-notice-end]');
    return panel ? new WeakRef(panel) : null;
  }
  function comesLast(about) {
    const panel = about?.panel?.deref();
    return !!panel?.isConnected && !panel.hidden;
  }
  // What focus is to go back to can be gone by then: drawn again with its list, or hidden
  // with a menu or a sheet. Drawn again, it is the same link in the same part of the page.
  // An address isn't enough to know it by: a look and the open beside it share one. If it
  // isn't certain which it was, focus stays in the panel, on nothing that does something
  // else, or outside of one goes to where it was as the notice came.
  const SAME = ['href', 'data-place-part', 'data-look'];
  // In a menu it is the view that says which, whatever is counted beside its name by now.
  const alike = (one, other) => {
    const view = one.getAttribute('data-app-name');
    if (view !== other.getAttribute('data-app-name')) return false;
    return !!view || (one.getAttribute('aria-label') === other.getAttribute('aria-label') && one.textContent === other.textContent);
  };
  const AREAS = '#app-rail, #app-dock, [role="dialog"], [data-notice-end], #main-content';
  const areas = new WeakMap();
  const remember = (node) => {
    const area = node?.closest?.(AREAS);
    if (area) areas.set(node, new WeakRef(area));
  };
  const holds = (node) => !!node?.isConnected && node !== document.body
    && (window.ConveyModalLayer?.isRendered?.(node) ?? true);
  function backOf({ back, held, opener }) {
    if (holds(back)) return back;
    const area = areas.get(back)?.deref();
    if (holds(area)) {
      const panel = area.matches('[data-notice-end]');
      const told = panel && back.getAttribute('data-place-part');
      const same = [...area.querySelectorAll('a[href]')].filter((link) => SAME.every((name) => link.getAttribute(name) === back.getAttribute(name))
        && (told || alike(link, back)) && holds(link));
      if (same.includes(held)) return held;
      if (same.length === 1) return same[0];
      if (panel) return area;
    }
    return [held, opener].find(holds) || null;
  }
  // Where a key goes on from when none of that is left: the last place focus was, whoever
  // put it there but for Tab on its way past, or else the page.
  let stood = null;
  const elsewhere = () => [stood?.deref(), document.getElementById('main-content')].find(holds) || null;

  function clearNotice() {
    if (!notice) return;
    // A button that is taken away leaves focus on nothing.
    const gone = notice;
    const { node, answered } = gone;
    const focused = node.contains(document.activeElement);
    // A touch that finds no way back leaves focus where it is.
    const back = backOf(gone) || (focused ? elsewhere() : null);
    window.clearTimeout(gone.timer);
    notice = null;
    sized?.unobserve(node);
    document.documentElement.style.removeProperty(NOTICE_HEIGHT);
    if (node === standing?.node) putToRest(gone);
    else node.remove();
    // A touch presses a button without giving it focus.
    if (!focused && !answered) return;
    // The page under a glance or a dialog can't take it.
    const top = window.SolGlance?.current()?.layer || dialogOver();
    const next = top && !top.contains(back) ? top.querySelector('[data-glance-close]') || top : back;
    if (next?.isConnected) focusOn(next, answered && pointed);
  }

  // The dialog on top, if there is one. The reconnect dialog speaks for itself, and what
  // it leaves behind belongs to whatever it covered.
  function dialogOver() {
    const top = document.querySelector('[data-convey-active-dialog]');
    return top && top.id !== 'reconnect-modal' ? top : null;
  }

  // Early in the page or the layer for who goes through it in order, however much there
  // is: after the views, or after a layer's own close. The styles say where it is seen.
  const atEnd = new WeakSet();
  function place(node, home, last) {
    const head = last ? null : home.querySelector('[data-notice-after]');
    if (head?.parentNode === home) head.after(node);
    else home.appendChild(node);
    if (last) atEnd.add(node);
    else atEnd.delete(node);
  }

  // Puts a notice where it is seen and can be pressed: the page is inert under a glance
  // or a dialog and lies behind it, and so would a notice there. A glance that closes leaves
  // what it held to be put back. True when it moved.
  function seat(node) {
    const glance = window.SolGlance?.current();
    const home = dialogOver() || document.body;
    const last = home === document.body && comesLast(notice?.node === node ? notice : out);
    if (glance ? glance.layer.contains(node) : node.parentNode === home && atEnd.has(node) === last) return false;
    const focused = node.contains(document.activeElement) ? document.activeElement : null;
    // Words that have been announced would be again where they come to now.
    if (notice?.node === node && notice.said) notice.line.setAttribute('role', 'none');
    if (glance) glance.showNotice(node);
    else place(node, home, last);
    focused?.focus({ preventScroll: true });
    return true;
  }

  // In a glance the link it came from is right under it and can have focus, so that comes
  // into view with it. The notice goes last: where there isn't room for both, it wins.
  // A sheet keeps it at its own end, in sight. Where that is an edge it sticks to, going to
  // it would scroll the sheet on each time.
  const intoView = (node) => {
    if (node.parentNode === document.body || node.parentNode?.matches?.('[data-notice-end]')) return;
    [node.closest?.('.sol-glance-foot'), node].forEach((part) => part?.scrollIntoView?.({ block: 'nearest' }));
  };

  // In a sheet the notice takes room from the part that scrolls, and a link at its lower end
  // that has focus would come to lie behind the foot. It is scrolled clear of that and no
  // further, and only if less of it is seen than before: one the owner has scrolled away from
  // stays where it is.
  function linesSeen(link) {
    // Line by line: where a link is wrapped, the last one can be short.
    return [...link.getClientRects()].flatMap(({ left, right, top, bottom }) => [top + 1, (top + bottom) / 2, bottom - 1]
      .filter((y) => link.contains(document.elementFromPoint((left + right) / 2, y)))).length;
  }
  function keepLink(change) {
    const at = document.activeElement;
    const kept = !window.SolGlance?.current() && at?.matches?.('a[href], button')
      && !notice.node.contains(at) && dialogOver()?.contains(at);
    const seen = kept ? linesSeen(at) : 0;
    change();
    measure();
    if (seen && linesSeen(at) < seen) at.scrollIntoView({ block: 'nearest' });
  }

  // A dialog is over the notice too, which makes it inert with the page.
  function covered(node) {
    const top = document.querySelector('[data-convey-active-dialog]');
    return !!top && !top.contains(node);
  }

  // Puts the words into the notice, for a screen reader to announce once. One that is
  // covered only shows them, and they come again when it no longer is.
  function say() {
    const mine = notice;
    window.clearTimeout(mine.timer);
    mine.line.textContent = '';
    mine.buttons.forEach((button) => { if (button.parentNode) button.remove(); });
    Object.assign(mine, { layer: mine.node.parentNode, due: true, said: false });
    mine.timer = window.setTimeout(() => {
      keepLink(() => {
        mine.line.textContent = mine.text;
        mine.buttons.forEach((button) => mine.node.appendChild(button));
      });
      if (document.activeElement === mine.node) {
        mine.node.querySelector('[data-notice-close]').focus({ preventScroll: true });
        mine.node.removeAttribute('tabindex');
      }
      Object.assign(mine, { due: false, said: !covered(mine.node) });
      if (mine.said && mine.kind === 'progress' && out) out.posted = true;
      intoView(mine.node);
      if (mine.said && mine.node !== standing?.node) mine.timer = window.setTimeout(() => mine.line.setAttribute('role', 'none'), SAID_MS);
    }, WORDS_MS);
  }

  // The one that waits goes where it will be needed while it is empty.
  function seatStanding() {
    const rests = theStanding();
    if (rests && rests.node !== notice?.node) seat(rests.node);
  }

  // A dialog or a glance opened or closed, or a dialog was drawn again (modal_layer.js).
  function seatNotice() {
    seatStanding();
    if (!notice) return;
    if (seat(notice.node)) intoView(notice.node);
    if (notice.due ? notice.layer !== notice.node.parentNode : !notice.said && !covered(notice.node)) say();
  }

  // The control the owner has just pressed. A touch doesn't give it focus, and focus can
  // still be on something else.
  const justPressed = () => (Date.now() - pressedAt < PRESS_MS && pressed?.deref()) || null;

  // What the owner asks for a move from, if that can go while the page stays: a glance, or
  // the part that shows what they opened. A part goes by its name, as it is drawn anew.
  // One tried again is still from where it was first, wherever focus has gone since.
  function askedFrom(mode, opener) {
    const again = retried;
    retried = null;
    if (again && mode !== 'pop' && Date.now() - pressedAt < PRESS_MS) return again.from;
    return window.SolGlance?.current() || opener?.closest?.('[data-asked-from]')?.getAttribute('data-asked-from') || null;
  }

  // A question is about what was pressed before it, and so is the answer to it.
  const questions = new WeakMap();

  // Focus that moves by itself as a control is pressed isn't where the owner went. Safari
  // gives a touched link or button none, but what holds it, such as a sheet, and VoiceOver
  // goes on from there to the first button in it. After a key or a touch it is theirs, and
  // in a field it always is. It only matters while there is a move or a notice.
  // Nor is what Tab only comes past, on the way to cancel for one, until something is typed
  // or changed in it. Nor a glance's close: to be on it does nothing, to press it ends the
  // glance, and a screen reader comes past it on the way to cancel.
  let touched = null;
  let settling = null;
  let tabbed = false;
  function settled() {
    window.clearTimeout(settling);
    settling = null;
  }
  function settle() {
    settled();
    settling = window.setTimeout(settled, SETTLE_MS);
  }
  window.addEventListener('keydown', ({ key }) => {
    settled();
    tabbed = key === 'Tab';
  }, { capture: true, passive: true });
  window.addEventListener('keyup', () => { tabbed = false; }, { capture: true, passive: true });
  window.addEventListener('mousedown', ({ target }) => {
    settled();
    tabbed = false;
    const control = target?.closest?.(CONTROLS);
    touched = control ? new WeakRef(control) : null;
  }, { capture: true, passive: true });
  function passing(type, node) {
    if (type === 'input') return false;
    // The reconnect dialog comes and goes by itself, and takes focus along.
    if (node.closest?.('#reconnect-modal') || window.ConveyModalLayer?.isReconnecting?.()) return true;
    if (tabbed || node.matches?.('[data-glance-close]')) return true;
    if (node.matches?.(FIELDS)) return false;
    const control = touched?.deref();
    if (control && node !== control && node.contains?.(control)) return true;
    return settling !== null;
  }

  // As a notice goes, focus goes back to what a move was asked with, or to where the owner
  // has gone since, before the notice came or beside it. A field that had focus all along
  // and is typed in is where they are, too.
  ['focusin', 'input'].forEach((type) => document.addEventListener(type, ({ target }) => {
    if (notice?.node.contains(target)) return;
    if (!tabbed && !target.closest?.('#reconnect-modal')) stood = new WeakRef(target);
    if (passing(type, target)) return;
    if (out || notice) remember(target);
    if (out) out.place = target;
    if (notice) notice.back = target;
  }));

  // `asked` is the move it is about, if it is about one.
  function showNotice(kind, text, actions, asked = { from: null, opener: justPressed(), place: null }) {
    const held = notice ? notice.held : document.activeElement;
    const back = notice ? notice.back : asked.place || asked.opener || held;
    remember(back);
    clearNotice();
    // That an open is slow is put to a screen reader once for a press. After a lost link it
    // is only shown again, to be found and read but not announced. Whether the first time was
    // read out can't be known here.
    const slow = kind === 'progress';
    const { node, line } = (slow && !out?.posted && theStanding()) || made();
    node.id = 'move-notice';
    node.setAttribute('data-kind', kind);
    if (!slow) line.setAttribute('role', 'alert');
    const buttons = actions.map(([label, act]) => {
      const button = document.createElement('button');
      button.type = 'button';
      button.className = 'move-notice-action';
      // A glance has a close of its own (glance.js), and one is enough.
      if (act === clearNotice) button.setAttribute('data-notice-close', '');
      button.textContent = label;
      button.addEventListener('click', act);
      return button;
    });
    notice = { kind, node, line, text, buttons, back, held, opener: asked.opener, from: asked.from, panel: asked.panel };
    // At rest it takes no room, and with its class it does.
    keepLink(() => {
      node.className = 'move-notice';
      seat(node);
    });
    say();
    measure();
    sized?.observe(node);
  }

  // ---- one move

  const openStream = () => window.appEvents.openStream?.() || null;
  const openings = () => window.appEvents.openings?.() || 0;

  function attemptable(held) {
    if (held.signal.aborted) return Promise.reject(held.signal.reason);
    if (!window.solContinuity.resting()) return Promise.resolve();
    return new Promise((resolve, reject) => {
      const stop = window.solContinuity.onReturn(() => {
        stop();
        held.signal.removeEventListener('abort', gone);
        // The owner left an edit that couldn't be sent behind this move. Going
        // now would take it off the screen, so they press again when ready.
        if (held.unsent) held.end('cancelled');
        if (held.signal.aborted) reject(held.signal.reason);
        else resolve();
      });
      const gone = () => {
        stop();
        reject(held.signal.reason);
      };
      held.signal.addEventListener('abort', gone, { once: true });
    });
  }

  // Waits until the move may read, or turn the page: the link is there, and what
  // `run` was given as `before` holds. That is asked again each time, because a
  // journal can have changed while the link was gone.
  async function ready(held) {
    for (;;) {
      await attemptable(held);
      const holds = held.committed || !held.before || await held.before(held);
      if (held.signal.aborted) throw held.signal.reason;
      if (holds && !window.solContinuity.resting()) return;
    }
  }

  // Runs `ask(signal)` until it has an answer. A link that is lost meanwhile
  // ends what is out, since that may never be answered even once the link is
  // back, and the move waits for the return. No answer on a link that is
  // thought to work is asked about first: if it does work, that is a failure.
  async function attempt(held, ask) {
    for (let broken = 0; ;) {
      await (held.before ? ready(held) : attemptable(held));
      // A cancel, or another loss, from just before this turn has no event left
      // to tell.
      if (held.signal.aborted) throw held.signal.reason;
      if (window.solContinuity.resting()) continue;
      const controller = window.SolStore.createAbort();
      const end = () => controller.abort();
      const on = openStream();
      const opened = openings();
      let lost = false;
      held.signal.addEventListener('abort', end, { once: true });
      const stopLink = window.appEvents.onLink((gone) => {
        if (!gone) return;
        lost = true;
        end();
      });
      try {
        const answer = await ask(controller.signal);
        if (held.signal.aborted) throw held.signal.reason;
        // One that came all the same is from before the loss.
        if (lost) continue;
        if (!held.before || held.committed || (on && on === openStream())) return answer;
        // The stream broke while it was out, so another journal can have given it.
        // Once this one has said it is there, it is asked again.
        await ready(held);
        if (!on && !openStream() && opened === openings()) return answer;
        broken += 1;
        if (broken === MAX_BROKEN) throw new Error('The stream broke each time it was asked');
      } catch (error) {
        if (held.signal.aborted) throw error;
        if (lost) continue;
        if (window.readOutcome(error) !== 'transient' || await window.appEvents.checkLink()) throw error;
        if (held.signal.aborted) throw error;
      } finally {
        stopLink();
        held.signal.removeEventListener('abort', end);
      }
    }
  }

  // Waits until the journal has just answered. A heartbeat from a moment ago
  // doesn't say that, and a page load that finds the link gone leaves nothing.
  async function linkReady(held) {
    for (;;) {
      await attemptable(held);
      const answers = await window.appEvents.checkLink();
      if (held.signal.aborted) throw held.signal.reason;
      if (!answers) continue;
      if (held.before) await ready(held);
      return;
    }
  }

  // Runs `job(move)` as the page's one move. Resolves with how it ended:
  // 'committed', 'cancelled', 'superseded' or 'failed'.
  // - `to`: what it is called where it is shown.
  // - `write()`: puts its address in place, inside `commit()`.
  // - `restore()`: puts the held view's address back, when the browser had
  //   already changed it (Back).
  // - `again()`: starts it over, for "try again".
  // - `before(held)`: for one that brings something out of the page's memory. It
  //   answers whether the move may go on, and false has it asked once more. It is
  //   asked before every read, and by `move.ready()` before the page turns.
  // - `asked`: false for one the page starts by itself. Nobody is waiting for
  //   it, so it says nothing while it is out, and a lost link ends it.
  async function run({ url = null, mode = 'push', to, write, restore, again, before = null, asked = true }, job) {
    out?.end('superseded');
    clearNotice();
    const controller = window.SolStore.createAbort();
    const { signal } = controller;
    const opener = mode === 'pop' ? null : justPressed();
    let ended = null;
    let committed = false;
    let release = null;
    let timer = null;

    const quiet = () => {
      window.clearTimeout(timer);
      if (out === held) settled();
      release?.();
      release = null;
      if (out === held) clearNotice();
    };
    const held = {
      url,
      mode,
      asked,
      signal,
      before,
      from: asked ? askedFrom(mode, opener) : null,
      opener,
      panel: lastPanel(opener),
      place: null,
      posted: false,
      unsent: Date.now() - stoppedAt < PRESS_MS,
      pastLock: false,
      get committed() { return committed; },
      end(result) {
        if (ended) return;
        ended = result;
        quiet();
        over();
        controller.abort();
        if (!committed) restore?.(result);
      }
    };
    const over = () => {
      if (out !== held) return;
      out = null;
      window.solBackHost?.changed();
      seatStanding();
    };
    out = held;
    window.solBackHost?.changed();
    settle();
    seatStanding();

    let slow = false;
    const progress = () => {
      // The dialog speaks for a lost link.
      if (!asked || !slow || window.appEvents.linkLost()) return;
      showNotice('progress', opening(to), [
        [words('journal.window.shared.question.visible.text.cancel'), () => held.end('cancelled')]
      ], held);
    };
    if (asked) release = window.appEvents.want(() => held.end('cancelled'));
    timer = window.setTimeout(() => {
      slow = true;
      progress();
      if (window.appEvents.heartbeatLate()) window.appEvents.checkLink();
    }, PROGRESS_MS);
    const stopLink = window.appEvents.onLink((lost) => {
      if (ended || committed) return;
      if (!lost) progress();
      else if (asked) clearNotice();
      else held.end('cancelled');
    });

    const move = {
      url,
      mode,
      asked,
      signal,
      get committed() { return committed; },
      attempt: (ask) => attempt(held, ask),
      linkReady: () => linkReady(held),
      ready: () => (before ? ready(held) : undefined),
      // From here it only loads the page that asks for the PIN at its address.
      passLock() { held.pastLock = true; },
      read: (address, options) => attempt(held, (asked) => window.apiJson(address, Object.assign({}, options, {
        signal: window.SolStore.eitherSignal(options?.signal || null, asked)
      }))),
      commit() {
        if (ended || committed) return false;
        committed = true;
        window.solBackHost?.changed();
        quiet();
        write?.();
        return true;
      }
    };

    try {
      await job(move);
      if (!ended && !committed) held.end('cancelled');
      return committed ? 'committed' : ended;
    } catch (error) {
      if (ended) return committed ? 'committed' : ended;
      window.logError?.(error, { context: 'move' });
      if (committed) return 'committed';
      const onCancel = out === held && !!notice?.node.contains(document.activeElement);
      held.end('failed');
      showNotice('failed', failed(to), [
        ...(again ? [[words('journal.window.shared.mount.workspace.button.label.try.again'), () => {
          clearNotice();
          retried = typeof held.from === 'string' || !held.from ? { from: held.from } : null;
          again();
        }]] : []),
        [words('journal.window.chrome.console.action.close'), clearNotice]
      ], held);
      // It can fail as its cancel is about to be pressed. Focus goes to close, which means
      // the same, not to the one that tries again. Until close is there it waits on the
      // notice, where a press does nothing. A glance has a close of its own.
      if (onCancel && !window.SolGlance?.current()) {
        notice.node.tabIndex = -1;
        notice.node.focus({ preventScroll: true });
      }
      return 'failed';
    } finally {
      stopLink();
      over();
    }
  }

  // ---- a change that didn't go: the link is lost, or whose journal answers isn't known

  // The last thing the owner did was press a control. A scroll, or a tap on
  // nothing, isn't one.
  function onPress(event) {
    const control = event.isTrusted !== false && event.target?.closest?.(CONTROLS);
    if (!control) return;
    pressedAt = Date.now();
    if (out || notice) settle();
    // A key that presses a control sends a click too, with no count.
    if (event.type === 'click') pointed = event.detail > 0;
    // One in the notice is about what the notice came from, so "try again" goes back there.
    const answers = !!notice?.node.contains(control);
    if (answers) notice.answered = true;
    const question = control.closest('.convey-question');
    // A question is about the press it came from, and so is what is tried again after it.
    const about = question ? questions.get(question) : null;
    retried = (!answers && about?.retried) || null;
    // Held loosely, or it would keep a view that is gone.
    const from = answers ? backOf(notice) : question ? about?.control.deref() : control;
    remember(from);
    pressed = from ? new WeakRef(from) : null;
  }
  ['click', 'change', 'submit'].forEach((type) => {
    document.addEventListener(type, onPress, { capture: true, passive: true });
  });

  function showUnsaved(message = 'journal.window.shared.change.not.saved') {
    showNotice('unsaved', words(message), [
      [words('journal.window.chrome.console.action.close'), clearNotice]
    ]);
  }

  // Every stopped change is shown, because the code that sent it may not say
  // so itself. The dialog says it when the owner has just pressed something,
  // and a dialog that goes because the link is back leaves the notice behind:
  // going without a word would look as if the change had been saved.
  // `over`: this page can't save any more, so doing it again won't help.
  function changeStopped({ over = false } = {}) {
    stoppedAt = Date.now();
    if (out) out.unsent = true;
    if (over) showUnsaved('journal.window.shared.change.page.over');
    else if (window.appEvents.linkLost() && Date.now() - pressedAt < PRESS_MS) window.appEvents.want(null, { stopped: true, onReturn: () => showUnsaved() });
    else showUnsaved();
  }

  // Escape does what cancel does once progress shows, and nothing else. It is
  // left to whatever is open, and to a field being typed in.
  const OPEN = '[data-convey-active-dialog], [aria-haspopup][aria-expanded="true"]';
  const HOLDS_KEYS = 'input, textarea, select, [contenteditable], [aria-expanded="true"], [role="dialog"], [role="alertdialog"], [role="menu"], [role="listbox"]';

  window.addEventListener('keydown', (event) => {
    if (event.key !== 'Escape' || event.isComposing || notice?.kind !== 'progress' || notice.due) return;
    if (document.querySelector(OPEN) || document.activeElement?.closest?.(HOLDS_KEYS)) return;
    event.preventDefault();
    event.stopImmediatePropagation();
    out.end('cancelled');
  }, true);

  // A lock ends the move, and so does a PIN grant that ran out. The cover a move
  // itself puts up doesn't, nor does the lock one is on its way to the page of.
  // That a change went nowhere is still so after the unlock.
  window.addEventListener('sol-dashboard-pin-needed', () => {
    window.SolWrites.lock();
    if (out?.pastLock) return;
    out?.end('cancelled');
    if (notice?.kind !== 'unsaved') clearNotice();
  });
  // Nor does one go on into another journal, whatever it was on its way to.
  window.addEventListener('sol-dashboard-journal-left', () => {
    out?.end('cancelled');
    clearNotice();
  });

  // Focus in a notice that goes with what it came from goes on with what the owner
  // pressed instead, which a screen reader or a touch presses without focus.
  function goOnFrom() {
    if (notice) notice.back = justPressed() || notice.back;
  }

  // What is said of a move that failed goes with what it was asked from (`from`), or "try
  // again" would open it from something else. Any other stays: one from the menu, a Back,
  // or the page's own under a glance.
  function forgetFailed(from) {
    if (notice?.kind !== 'failed' || notice.from !== from) return;
    goOnFrom();
    clearNotice();
  }

  window.solMoves = {
    run,
    // For a wait outside a move: `held` is `{ signal, before, end }`.
    ready,
    current: () => out,
    // For an address that changes under a page that stays: VoiceOver then goes to what has
    // focus, or to the top of the page, and a touch gives what it presses none. A field
    // keeps its focus. It can save as it loses it.
    focusPressed() {
      const control = justPressed();
      if (control && !document.activeElement?.matches?.(FIELDS)) focusOn(control, pointed);
    },
    // What the owner was opening goes with the layer they closed, or with what they opened
    // in its place. A press only: not what the page began by itself, one that has already
    // arrived, or a Back. With `from`, only what they asked for there: a filter they chose
    // goes on. True when it ended one. One that has failed is `forgetFailed`'s.
    giveUp(from = null) {
      if (!out?.asked || out.committed || out.mode === 'pop' || (from && out.from !== from)) return false;
      goOnFrom();
      out.end('cancelled');
      return true;
    },
    // Told by a question as it opens (question.js).
    asking(question) {
      const control = justPressed();
      if (control) questions.set(question, { control: new WeakRef(control), retried });
    },
    seatNotice,
    forgetFailed,
    changeStopped
  };
})();
