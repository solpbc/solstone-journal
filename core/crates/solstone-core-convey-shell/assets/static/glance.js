// SPDX-License-Identifier: AGPL-3.0-only
// Copyright (c) 2026 sol pbc

// A look at something without leaving the task it was opened from: a person, a
// recording, a passage. It only reads. Whatever opened it stays as it was
// underneath, and closing goes back to the control that opened it.
//
// The modal layer makes the page inert, keeps focus in and draws it on top. The
// shape, a sheet or a card, is the stylesheet's alone, so a pane that changes
// width never moves what is shown, and a player in it plays on.
//
// Its full link is a plain link. The move it starts leaves the glance as it is
// until the next view takes the page, so one that fails or is given up loses
// nothing. The router calls `leave()` as that move commits.
(function (global) {
  const words = (id, args) => global.JournalI18n.render(id, args);
  const HEAD = ['kind', 'title', 'source', 'full'];

  const HOLD_PAGE = 'sol-glance-holds-page';

  let shown = null;
  // Gives back the browser's own Back (router.js). One for as long as any glance
  // is up, so one that replaces another adds no step.
  let releaseBack = null;
  // The way back to the task, once a lock that closed the glance is opened.
  let afterUnlock = null;

  function element(tag, className) {
    const node = document.createElement(tag);
    node.className = className;
    return node;
  }

  const found = (opener) => (typeof opener === 'function' ? opener() : opener);

  // Focus that fell to nothing goes to the view.
  function focusLost() {
    if (document.activeElement === document.body) document.getElementById('main-content')?.focus({ preventScroll: true });
  }

  function focusOpener(opener) {
    const target = found(opener);
    if (target?.isConnected && !target.disabled) target.focus({ preventScroll: true });
    focusLost();
  }

  const onTop = (layer) => layer.hasAttribute('data-convey-active-dialog');

  // Back closes the glance and nothing else. What is open over it, a question or
  // the error box, takes the step first, so the next one is asked for again. The
  // router hears a back before those do (modal_layer.js).
  function holdBack() {
    releaseBack = global.solRouter?.holdBack?.(() => {
      releaseBack = null;
      if (onTop(shown.layer)) shown.close();
      else holdBack();
    }) || null;
  }

  // - `signal`: the view's own. The glance ends with the view.
  // - `opener`: the control to go back to, or what finds it, for a list that is
  //   drawn again. The control in focus if none is given.
  // - `kind`, `title`, `source`: what it is, its name and where it was read.
  // - `load({ read, signal })`: gives the node to show, or null for nothing. It
  //   can give `{ node, title, … }` instead, when the words come with the answer.
  //   It runs again on "try again", so it never writes.
  // - `empty`: what is said when there is nothing. An answer that shows why something
  //   isn't there gives those words as `said` too, or only its title would be said.
  // - `full`: `{ label, href }`, the way to all of it.
  function open({ signal, opener = document.activeElement, load, empty = '', ...head }) {
    const before = shown;
    // One at a time. Another opened from inside takes its place, and closing that
    // still goes back to the task.
    const from = before ? before.from : opener;

    const overlay = element('div', 'sol-glance');
    overlay.setAttribute('role', 'dialog');
    overlay.setAttribute('aria-modal', 'true');
    overlay.setAttribute('aria-labelledby', 'sol-glance-title');
    const card = element('div', 'sol-glance-card');
    // A press on plain words in it keeps focus, and the keys, inside.
    card.tabIndex = -1;
    const top = element('div', 'sol-glance-head');
    const named = element('div', 'sol-glance-words');
    const kind = element('p', 'sol-glance-kind');
    const title = element('h2', 'sol-glance-title');
    title.id = 'sol-glance-title';
    const source = element('p', 'sol-glance-source');
    named.append(kind, title, source);
    const dismiss = element('button', 'sol-glance-close');
    dismiss.type = 'button';
    dismiss.setAttribute('data-glance-close', '');
    dismiss.textContent = words('journal.window.chrome.console.action.close');
    top.append(named, dismiss);
    const body = element('div', 'sol-glance-body');
    // The page's own live regions are inert under a dialog. This one says that
    // what was being waited for has come. It repeats the title, so it stands last,
    // not in the way of a screen reader going from close to what is shown.
    const said = element('p', 'visually-hidden');
    said.setAttribute('role', 'status');
    const foot = element('div', 'sol-glance-foot');
    const full = element('a', 'sol-glance-full');
    // What a move has to say (moves.js) has its place here, by the link that
    // started it, so it covers nothing.
    const told = element('div', 'sol-glance-told');
    foot.append(told, full);
    // The foot comes before what is shown, however much that is, and is seen under it.
    // At a press on the link, Safari puts a screen reader back at the first line, and
    // from there cancel is a few steps away. The link can't have a tabindex to keep it:
    // then swiping goes past the notice, though it is there.
    card.append(top, foot, body, said);
    overlay.append(card);

    let finished = false;
    let settle;
    const closed = new Promise((resolve) => { settle = resolve; });
    let attempt = null;
    let pressedOutside = false;

    function drawHead() {
      title.textContent = head.title || head.kind || '';
      kind.textContent = head.title ? head.kind || '' : '';
      kind.hidden = !kind.textContent;
      source.textContent = head.source || '';
      source.hidden = !head.source;
      // A late reply can remove the link after the owner has tabbed to it.
      if (!head.full && document.activeElement === full) dismiss.focus();
      full.hidden = !head.full;
      if (head.full) {
        full.textContent = head.full.label;
        full.setAttribute('href', head.full.href);
      }
    }

    // Focus on something that is taken out falls to the page behind.
    function fill(content) {
      const held = body.contains(document.activeElement);
      body.replaceChildren();
      if (typeof content === 'string') body.innerHTML = content;
      else if (content) body.append(content);
      if (held) dismiss.focus({ preventScroll: true });
    }

    // One attempt at the content. What an older one, or one a close or a lock
    // ended, still brings is never drawn.
    async function run() {
      attempt?.abort();
      const mine = global.SolStore.createAbort();
      attempt = mine;
      said.textContent = '';
      fill(global.SurfaceState.loading({ text: words('journal.window.shell.loading'), busy: false }));
      let answer;
      try {
        answer = await load({ read: global.SolStore.scope(mine.signal).read, signal: mine.signal });
      } catch (error) {
        if (mine.signal.aborted) return;
        global.logError?.(error, { context: 'glance' });
        fill(global.SurfaceState.error({
          serverMessage: global.SurfaceState.serverMessageFrom(error),
          retry: true,
          detail: error,
          headingLevel: 'h3'
        }));
        // Tab comes back up from the full link. The sticky heading or footer
        // can cover an action even when the browser considers it in view.
        body.querySelector('.surface-state--error').addEventListener('focusin', ({ target }) => {
          if (target.matches(':focus-visible')) target.scrollIntoView({ block: 'center', inline: 'nearest' });
        });
        body.querySelector('.surface-state-retry').addEventListener('click', (event) => {
          event.stopPropagation();
          run();
        });
        return;
      }
      if (mine.signal.aborted) return;
      const plain = !answer || answer.nodeType;
      if (!plain) HEAD.forEach((name) => { if (name in answer) head[name] = answer[name]; });
      const node = plain ? answer : answer.node;
      drawHead();
      fill(node || global.SurfaceState.empty({ desc: empty }));
      said.textContent = (!plain && answer.said) || (node ? title.textContent : empty);
    }

    function finish(how) {
      if (finished) return;
      finished = true;
      attempt?.abort();
      signal?.removeEventListener('abort', leave);
      global.removeEventListener('keydown', onStrayKey, true);
      global.removeEventListener('popstate', onMoved);
      global.removeEventListener('hashchange', onMoved);
      global.removeEventListener('pagehide', leave);
      overlay.querySelectorAll('audio, video').forEach((player) => player.pause());
      // One about a full open that failed goes with the glance it was asked from.
      // Any other is the page's.
      global.solMoves?.forgetFailed(handle);
      overlay.remove();
      overlay.replaceChildren();
      if (shown === handle) {
        shown = null;
        document.documentElement.classList.remove(HOLD_PAGE);
        const release = releaseBack;
        releaseBack = null;
        release?.();
        global.ConveyModalLayer.reconcile({ restore: false });
      }
      settle(how);
    }

    // Closed by the owner. A move the glance itself started goes with it.
    function close() {
      if (finished) return;
      const move = global.solMoves?.current();
      finish('closed');
      if (move?.from === handle && !move.committed) move.end('cancelled');
      focusOpener(from);
    }

    // The page moved on, and a move to another view places focus. One inside this
    // view may not.
    function leave() {
      if (finished) return;
      finish('left');
      global.setTimeout(() => { if (!shown && !signal?.aborted) focusLost(); });
    }

    // The view under it went to another place of its own. A back the router took
    // for something else isn't that.
    function onMoved(event) {
      if (!global.solRouter?.tookBack?.(event)) leave();
    }

    function lock() {
      finish('locked');
      afterUnlock = from;
    }

    // The view underneath has keys of its own, and none of them is for it now. Tab
    // is the modal layer's.
    function onKey(event) {
      if (event.key === 'Tab') return;
      event.stopPropagation();
      if (event.key !== 'Escape' || event.isComposing || event.defaultPrevented) return;
      event.preventDefault();
      close();
    }

    // Focus can be on nothing, once what had it was drawn again. A key then
    // reaches the page and not the glance.
    function onStrayKey(event) {
      if (event.target === document.body && onTop(overlay)) onKey(event);
    }

    // A press on nothing in here isn't one outside something in the view. Links
    // and buttons go on to the router and the shared states.
    function onPress(event) {
      const outside = event.target === overlay;
      if (outside || !event.target.closest('a[href], button')) event.stopPropagation();
      if (outside && pressedOutside) close();
    }

    function showNotice(notice) {
      told.append(notice);
    }

    const handle = {
      from,
      get opener() { return found(from); },
      layer: overlay,
      showNotice,
      close,
      leave,
      lock,
      closed
    };
    if (signal?.aborted) {
      settle('left');
      return handle;
    }

    dismiss.addEventListener('click', (event) => {
      event.stopPropagation();
      close();
    });
    // Text selected inside and let go outside is not a press on the backdrop.
    overlay.addEventListener('pointerdown', (event) => { pressedOutside = event.target === overlay; });
    overlay.addEventListener('click', onPress);
    overlay.addEventListener('keydown', onKey);
    global.addEventListener('keydown', onStrayKey, true);
    signal?.addEventListener('abort', leave, { once: true });
    global.addEventListener('popstate', onMoved);
    global.addEventListener('hashchange', onMoved);
    global.addEventListener('pagehide', leave);

    afterUnlock = null;
    shown = handle;
    drawHead();
    document.body.appendChild(overlay);
    before?.leave();
    global.ConveyModalLayer.reconcile();
    dismiss.focus({ preventScroll: true });
    // The page stays where it was scrolled to. A page too short to scroll is left
    // alone, because holding it would make room for a scrollbar it doesn't have.
    const root = document.documentElement;
    if (!before && root.scrollHeight > root.clientHeight) root.classList.add(HOLD_PAGE);
    if (!before) holdBack();
    run();
    return handle;
  }

  // The link again, once its list was drawn anew under the glance: in the same part
  // of the same row (places.js), the one to the same address, or the only one there.
  // Never another of several, which would be someone else.
  function finds(link, root) {
    const nameOf = (node, name) => node.closest(`[${name}]`)?.getAttribute(name) ?? null;
    const spot = (node) => [node.getAttribute('data-look'), nameOf(node, 'data-place'), nameOf(node, 'data-place-part')];
    const href = link.getAttribute('href');
    const at = spot(link);
    const named = at[1] !== null || at[2] !== null;
    return () => {
      if (link.isConnected) return link;
      const there = Array.from(root.querySelectorAll('a[data-look]')).filter((other) => spot(other).every((name, i) => name === at[i]));
      return there.find((other) => other.getAttribute('href') === href) || (named && there.length === 1 ? there[0] : undefined);
    };
  }

  // What opens a marked link, by the name in its `data-look`. A preview adds itself
  // as it loads, which can be after the first view is up.
  const looks = Object.create(null);

  // Every link in `root` marked `data-look="<look>"` calls that look with what a
  // glance needs. One whose look isn't here yet is the plain link it is, and one
  // pressed for a new tab, or to save, is left to the browser.
  function listen(root, { signal }) {
    root.addEventListener('click', (event) => {
      const link = event.target.closest?.('a[data-look]');
      const show = link && looks[link.getAttribute('data-look')];
      if (!show) return;
      if (event.defaultPrevented || event.button !== 0 || event.metaKey || event.ctrlKey || event.shiftKey || event.altKey) return;
      if ((link.target && link.target !== '_self') || link.hasAttribute('download')) return;
      event.preventDefault();
      show({ link, href: link.getAttribute('href'), opener: finds(link, root), signal });
    }, { signal });
  }

  // Said for a real lock only. The cover a move puts up for a moment is not one.
  global.addEventListener('sol-dashboard-pin-needed', () => shown?.lock());
  global.addEventListener('sol-dashboard-unlocked', () => {
    const opener = afterUnlock;
    afterUnlock = null;
    if (opener && document.activeElement === document.body) focusOpener(opener);
  });
  // Another journal answers, or the owner's access is over. Neither
  // needs a PIN to be asked for, and what is shown is from before.
  global.addEventListener('sol-dashboard-journal-left', () => {
    shown?.lock();
    afterUnlock = null;
  });

  global.SolGlance = {
    open,
    looks,
    listen,
    current: () => shown,
    leave: () => shown?.leave()
  };
})(window);
