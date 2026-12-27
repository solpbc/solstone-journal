// SPDX-License-Identifier: AGPL-3.0-only
// Copyright (c) 2026 sol pbc

// Moving between views without loading a new page.
//
// Between two views on the view contract, the page stays: the rail, the
// status mark, the sun arc and the live stream are kept, and only the view in
// `<main>` changes. Every other move is a whole page load, as it always was:
// to or from any other view, out of the journal, or onto a page whose code
// this one doesn't have.
//
// A move changes nothing until it has what it needs to draw (moves.js). Until
// then the view on the page stays, with its address, and the owner can go on
// using it or give the move up. A whole page load waits for the journal the
// same way, because it would replace a page that works with one that can't load.
//
// Each history entry has one owner. The router's own entries are moves to
// another address path. An entry that keeps the path and changes only the
// query or the hash belongs to the view (a transcript segment and its tab),
// and the router leaves it alone.
//
// The menu opens a view where the owner left it. Any other link opens what it
// names, and leaves a way back to the view it was in (places.js).
(function () {
  const BUILD_RELOAD_STAMP_KEY = 'solstone.serverBuildReloadAt';
  const SHELL_BUILD_RELOAD_STAMP_KEY = 'solstone.shellBuildReloadAt';
  // A view transition waits for the next view's first reads this long at
  // most, so it never animates into an empty frame or waits on a slow read.
  const TRANSITION_WAIT_MS = 300;
  // How long a view's first load runs before it is announced as still
  // working, as the visual line says it.
  const STILL_WORKING_MS = 10000;
  const SCROLL_ENTRIES = 50;
  // How long a back holds its entry's scroll while the view draws (below).
  const SCROLL_HOLD_MS = 10000;
  const OWNER_INPUT = ['wheel', 'touchstart', 'pointerdown', 'keydown'];
  const HOVER_INTENT_MS = 100;
  const PRESS_HOLD_MS = 1000;
  const MOVE_MARKS = ['view:ready', 'view:update', 'router:start', 'router:reread', 'workspace:inserted', 'view:scripts-loaded'];

  let active = false;
  let mountedPath = null;
  let entryId = null;
  let entrySerial = 0;
  // The place of the entry on the page in this tab's history, and its address.
  // The browser changes the address on a back before anything is drawn, so
  // these say what a back that is given up returns to. The page's first script
  // (shell.html) numbers every entry as it is made, one the browser made too, and
  // says in `solEntry.how` what the browser did last.
  let position = 0;
  let drawnHref = null;
  // The entry before the view's own last back or forward.
  let previous = null;
  // Set while the browser walks to an entry the page is already showing.
  let restoring = null;
  // Entries of this page, by id, that can't be gone back to: something the browser added
  // took their place, or nothing says where they are.
  const cutOff = new Set();
  // Something open over the view that a back closes first (`holdBack`), and
  // whether a back is asking it to.
  let layer = null;
  let closing = false;
  // The back a phone asked for, while it settles.
  let undoing = null;
  let nextMode = null;
  let transition = null;
  let loadingTimer = null;
  let connectSerial = 0;
  let wasConnected = false;
  // The connect that last read a failed view again; at most once per connect.
  let rereadConnect = 0;
  // How the view on the page arrived: 'push', 'pop' or 'replace' for an
  // in-page move, null for the page's first view.
  let arrivalMode = null;
  const scrolls = new Map();
  const fragments = new Map();
  const prefetched = new Set();
  const fetchedCode = new Set();

  function entryTable() {
    return window.__SOL_ENTRY_TABLE__?.views || {};
  }

  function viewOf(pathname) {
    const match = /^\/app\/([^/]+)(\/|$)/.exec(pathname || '');
    if (!match) return null;
    const name = decodeURIComponent(match[1]);
    const rest = pathname.slice(match[0].length);
    if (rest.startsWith('api/') || rest.startsWith('static/')) return null;
    return name;
  }

  function isPilot(name) {
    return !!(name && entryTable()[name]?.contract && window.SolViews);
  }

  function knownApp(name) {
    return (window.solShellData?.apps || []).find((app) => app.name === name) || null;
  }

  function newEntryId() {
    entrySerial += 1;
    return `${Date.now().toString(36)}.${entrySerial}`;
  }

  function stateWith(id, owner) {
    const base = window.history.state && typeof window.history.state === 'object' ? window.history.state : {};
    const stay = window.solDashboardLock?.stay ?? base.solRoute?.stay;
    return Object.assign({}, base, { solRoute: { id, owner, at: position, ...(stay ? { stay } : {}) } });
  }

  // Behind the first page there is nothing of the journal's, so a back while its
  // move is still out would leave the journal. Such a move starts with a spare
  // entry of the same address: a back then only gives the move up. The address
  // the move ends on takes the spare one's place. `spareOut` is while it hasn't.
  let spareOut = false;
  const onSpare = () => !!window.history.state?.solRoute?.spare;

  function spareState(owner) {
    const state = stateWith(entryId, owner);
    Object.assign(state.solRoute, { at: position + 1, spare: true });
    return state;
  }

  // Something opened over the view, such as a glance, that a back should close
  // while the view stays. It stands on a spare entry of its own, so the
  // browser's back and a phone's both reach it, and a move made from it takes
  // that entry's place. Answers with what to call once it has closed. `onBack` can
  // hold again, when something over it took the back: then it stays, on its entry.
  function holdBack(onBack) {
    const mine = { onBack };
    if (!active || heldPop()) return () => {};
    layer = mine;
    window.solBackHost?.changed();
    if (!closing && !onSpare()) window.history.pushState(spareState(window.history.state?.solRoute?.owner || 'router'), '', window.location.href);
    return () => {
      if (layer !== mine) return;
      layer = null;
      window.solBackHost?.changed();
      // Not at once: what closed it can write the view's next entry in the same turn.
      window.setTimeout(() => {
        // A move that ended with it may be on its way back already.
        if (!layer && !restoring && onSpare() && !spareOut && !window.solMoves.current()) putBack(drawn());
      }, 0);
    };
  }

  function dropLayer() {
    if (!layer) return;
    layer = null;
    window.SolGlance?.leave?.();
  }

  function addEntry(owner, address) {
    const spare = onSpare();
    position = spare ? window.history.state.solRoute.at : position + 1;
    spareOut = false;
    entryId = newEntryId();
    window.history[spare ? 'replaceState' : 'pushState'](stateWith(entryId, owner), '', address);
    // Counted from the entry the browser was on, which isn't always the page's.
    position = window.history.state?.solRoute?.at ?? position;
  }

  // The page's address on an entry of its own again, after the one the browser is on.
  function standAnew() {
    addEntry('router', drawnHref);
    window.solPlaces?.step({ mode: 'push', entry: entryId, at: position });
  }

  function drawn() {
    return { position, entryId, href: drawnHref };
  }

  const RESTORE_WAIT_MS = 1000;
  // Long enough for a step that is on its way already to land.
  const QUIET_MS = 60;

  // The view may have replaced its address while the browser was on another entry.
  function correctAddress() {
    if (window.location.href !== drawnHref) window.history.replaceState(window.history.state, '', drawnHref);
  }

  function standAt(to) {
    ({ position, entryId, href: drawnHref } = to);
    mountedPath = new URL(drawnHref).pathname;
  }

  // Every step the page takes through the browser's entries. A step of none loads the
  // page again, which is never meant. False when there is none to take.
  function stepBy(steps) {
    if (!Number.isInteger(steps) || steps === 0) return false;
    window.history.go(steps);
    return true;
  }

  // A step to the entry `to` that is decided already: `agreed` is what the owner said yes
  // to losing, and `returning` that it is the return button's. That holds for landing on
  // that very entry within a moment, and for nothing the browser does instead: another
  // entry can have the number, from another run or in the place of one that is gone.
  const sameEntry = (one, other) => one?.at === other?.at && (one?.id ?? null) === (other?.id ?? null);
  let decided = null;
  let landed = null;
  function stepTo(to, from, { agreed = null, returning = false } = {}) {
    const mine = { to, agreed, returning };
    decided = mine;
    if (!Number.isInteger(from) || !stepBy(to.at - from)) {
      decided = null;
      return false;
    }
    window.setTimeout(() => { if (decided === mine) decided = null; }, RESTORE_WAIT_MS);
    return true;
  }

  // Walks the browser from the entry at `from` to the one at `to`. The page
  // already shows what is there.
  function walkTo(to, from) {
    restoring?.done();
    let done;
    let quiet = null;
    const walk = { to, over: new Promise((resolve) => { done = resolve; }) };
    walk.done = () => {
      if (restoring === walk) restoring = null;
      window.clearTimeout(timer);
      window.clearTimeout(quiet);
      done();
    };
    // The owner took steps of their own meanwhile. Each lands by itself, so the way
    // from there is taken once, when no more come.
    walk.elsewhere = () => {
      window.clearTimeout(quiet);
      quiet = window.setTimeout(() => {
        const at = window.history.state?.solRoute?.at;
        if (Number.isInteger(at)) stepBy(to - at);
      }, QUIET_MS);
    };
    const timer = window.setTimeout(() => {
      walk.done();
      // The browser never got there, so the page's address stands where it is now.
      if (to === position && window.history.state?.solRoute?.at !== position && !window.solDashboardLock?.left) standAnew();
    }, RESTORE_WAIT_MS);
    restoring = walk;
    // It is there already.
    if (!stepBy(to - from)) walk.done();
  }

  // Puts the address of the view that stayed back in the browser.
  function putBack(to) {
    // The page is being replaced, and a walk through its entries would get in the way.
    if (window.solDashboardLock?.left) return;
    standAt(to);
    if (cutOff.has(entryId)) {
      standAnew();
      return;
    }
    const at = window.history.state?.solRoute?.at;
    if (at === position) {
      correctAddress();
      return;
    }
    if (Number.isInteger(at)) walkTo(position, at);
  }

  // The browser is at another address than the page: a back is being read, or the browser
  // is still on its way from one that is over.
  const away = () => heldPop() || !!restoring;

  // The address on the page.
  function here() {
    return new URL(away() ? drawnHref : window.location.href);
  }

  const ownPath = (url) => url.origin === here().origin && url.pathname === here().pathname;

  // Gives up a move that is still out.
  function giveUp() {
    const held = window.solMoves.current();
    if (held && !held.committed) held.end('cancelled');
  }

  // What was pressed while the browser was away happens once it is back, unless something
  // came in between: a newer press, the lock, or a dialog that wasn't there.
  let waiting = null;
  function onceBack(then) {
    const mine = {};
    const dialog = dialogOnTop();
    const over = layer;
    waiting = mine;
    giveUp();
    browserStill().then(() => {
      if (waiting !== mine) return;
      waiting = null;
      const lock = window.solDashboardLock;
      if (!lock?.left && !lock?.covered && dialogOnTop() === dialog && layer === over) then();
    });
  }

  function heldPop() {
    const held = window.solMoves.current();
    return !!held && held.mode === 'pop' && !held.committed;
  }

  function rememberScroll() {
    if (!entryId) return;
    scrolls.delete(entryId);
    scrolls.set(entryId, window.scrollY || 0);
    while (scrolls.size > SCROLL_ENTRIES) scrolls.delete(scrolls.keys().next().value);
  }

  // A view's own history entry (`ctx.history`). A new entry gets an id of its
  // own; a replaced one keeps the entry's id.
  function viewEntry(kind, url, { link = false, back = false } = {}) {
    // The browser is on the entry of a back that is still held.
    if (heldPop()) return;
    let next = null;
    try { next = new URL(url, restoring ? drawnHref : window.location.href); } catch (_) {}
    // Another view's address is the router's to write. A view writing it
    // would add a second entry for a move the router already made, and the
    // first step back would stay on the page the owner just opened. The
    // first load has no mounted path yet, and an address that does not
    // parse still writes.
    if (next && mountedPath && viewOf(next.pathname) !== viewOf(mountedPath)) return;
    // The browser is still on its way to the page's entry, and this one is another.
    // The address is put right there (`correctAddress`).
    if (restoring && next) {
      if (kind === 'push') {
        restoring.over.then(() => viewEntry(kind, next.href, { link, back }));
        return;
      }
      drawnHref = next.href;
      if (mountedPath) mountedPath = next.pathname;
      return;
    }
    if (kind === 'push') {
      rememberScroll();
      addEntry('view', url);
      window.solPlaces?.step({ mode: 'push', intent: link ? 'link' : back ? 'back' : 'view', entry: entryId, at: position });
    } else {
      // The first entry gets its id here when the view writes before `start`.
      if (!entryId) entryId = newEntryId();
      const owner = window.history.state?.solRoute?.owner || 'view';
      window.history.replaceState(onSpare() ? spareState(owner) : stateWith(entryId, owner), '', url);
      if (back) window.solPlaces?.step({ mode: 'replace', intent: 'back', entry: entryId, at: position });
    }
    // A view may replace an undated address with that day's address before
    // it draws. The path is still this view's, so later entries on it stay
    // the view's. The first load has no mounted path yet: start() reads the
    // address after the view returns.
    if (next && mountedPath && viewOf(next.pathname) === viewOf(mountedPath)) {
      mountedPath = next.pathname;
    }
    drawnHref = window.location.href;
  }

  function fullLoad(url, stampKey, mode) {
    // Another page is on its way already, and this address was the old journal's.
    if (window.solDashboardLock?.left) return true;
    // Assign and reload can still be declined. Aborting a view read first
    // would leave the page that stays with a read that never settles.
    if (stampKey) {
      try {
        window.sessionStorage.setItem(stampKey, String(Date.now()));
      } catch (_) {}
    }
    if (mode === 'pop') window.location.reload();
    else window.location[onSpare() ? 'replace' : 'assign'](url.href);
    return true;
  }

  // Where a link or a day step should go: the router, or the browser.
  function decide(url) {
    if (!active || url.origin !== window.location.origin) return false;
    const at = here();
    const from = window.SolViews?.current()?.name || viewOf(at.pathname);
    if (!isPilot(from) || !isPilot(viewOf(url.pathname))) return false;
    if (url.pathname === at.pathname) {
      // The same page again is a fresh mount; the same path with another
      // query or hash is the view's own address, left to the browser.
      return url.search === at.search && url.hash === at.hash;
    }
    return true;
  }

  // This page's address without the hash it has. The browser loads the whole page for
  // that. With a `#` in it, even an empty one, an address stays on the page.
  function dropsHash(url) {
    const at = here();
    return url.origin === at.origin && url.pathname === at.pathname && url.search === at.search
      && !!at.hash && !url.href.includes('#');
  }

  // As `decide`, for what no view took as its own.
  const drawsWithoutHash = (url) => dropsHash(url)
    && decide(here());

  // A link the browser would load as a page of the journal in place of this one.
  function leavesPage(url) {
    const at = here();
    return url.origin === at.origin && viewOf(url.pathname) !== null
      && !/^\/app\/[^/]+\/api\//.test(url.pathname)
      && (url.pathname !== at.pathname || url.search !== at.search || dropsHash(url));
  }

  // The view a press in the menu names: the rail, the dock, a card in More. A
  // link that names more than a view, as the rail's version does, isn't one.
  const menuView = (link) => (link.closest('#app-rail, #app-dock')
    ? link.getAttribute('data-app-name') : link.getAttribute('data-menu-view'));

  const addressOf = (url) => url.pathname + url.search + url.hash;

  // Today itself, and not a week or the originals, which are pages of the same view.
  const isToday = (url) => url.pathname.replace(/\/$/, '') === '/app/home';

  // The address a plain press on a link opens in this tab, or null.
  function pressedLink(event) {
    if (event.defaultPrevented || event.button !== 0) return null;
    if (event.metaKey || event.ctrlKey || event.shiftKey || event.altKey) return null;
    const link = event.target?.closest?.('a[href]');
    if (!link) return null;
    if ((link.target && link.target !== '_self') || link.hasAttribute('download')) return null;
    try {
      return Object.assign(new URL(link.getAttribute('href'), here()), { link });
    } catch (_) {
      return null;
    }
  }

  // More, pressed in the bar at the bottom while Today or a pin has no room there. It is the
  // way to those, so it opens at its top, where they are, also when it is open already.
  const standsIn = (name, url) => name === 'more' && !!url.link?.closest('#app-dock')
    && !!window.solShellChrome?.dockAside?.().length;

  // The menu. A view that keeps its place is opened there, and pressing the one
  // on the page leaves it as it is, also one that only has a hash for the part it
  // shows, except that Today opens today from its other pages. False when the
  // browser, or a link like any other, should have it.
  function openView(name, url = new URL(`/app/${encodeURIComponent(name)}/`, window.location.href)) {
    const current = window.SolViews?.current();
    if (!active || !isPilot(name)) return false;
    const afresh = standsIn(name, url);
    const elsewhere = name === 'home' && !isToday(here());
    if (current?.name === name && (current.ctx.kept || dropsHash(url)) && current.state !== 'error' && !elsewhere) {
      window.solMoves.current()?.end('cancelled');
      if (afresh) window.dispatchEvent(new window.CustomEvent('sol-more-again'));
      return true;
    }
    const place = (!afresh && window.solPlaces?.forMenu(name)) || null;
    const target = place ? new URL(place.href, window.location.href) : url;
    // A page that failed to open can have its work on another item of the same address.
    if (!decide(target) && !drawsWithoutHash(target) && !(place && target.pathname === here().pathname)) return false;
    go(target, target.pathname === here().pathname ? 'replace' : 'push', { intent: 'menu', place });
    return true;
  }

  // Back to a kept place: a step back in the browser when it is behind this
  // page, so nothing is left to step through afterwards.
  function returnTo(place) {
    if (!place) return;
    if (restoring) {
      const shown = window.solPlaces.isOrigin(place);
      onceBack(() => { if (window.solPlaces.isOrigin(place) === shown) returnTo(place); });
      return;
    }
    const at = window.history.state?.solRoute?.at;
    if (window.solPlaces.standsAt(place) && Number.isInteger(at) && place.at < position) {
      // Pressed twice, it is on its way there. So it is when the back being read goes
      // there: that is a step of none, and none is taken.
      const to = { at: place.at, id: place.entry };
      if (decided && sameEntry(decided.to, to)) return;
      stepTo(to, at, { returning: window.solPlaces.isOrigin(place) });
      return;
    }
    go(new URL(place.href, window.location.href), 'push', { intent: 'return', place });
  }

  // The dialog on top, unless it is a glance, which has an entry of its own. A
  // native one lies over everything. The lock's is the page's cover, not a layer.
  function dialogOnTop() {
    const native = Array.from(document.querySelectorAll('dialog[open]')).filter((node) => node.id !== 'dashboard-lock-screen').pop();
    const dialog = native || document.querySelector('[data-convey-active-dialog]');
    return dialog && !dialog.closest('.sol-glance') && !cameByLink(dialog) ? dialog : null;
  }

  // A narrow page opens a detail in a sheet. The one a link opened is the page the
  // owner came to, with the way back in its head, and no layer over it.
  const cameByLink = (dialog) => !!dialog.querySelector('[data-view-return]')
    && window.solPlaces.linkFrom(position) === position - 1;

  // As Escape does it. A script's Escape closes no native dialog, so that one is
  // asked, and can say no as it does to the key.
  function putAway(dialog) {
    if (!dialog.matches('dialog')) {
      // A press on plain words in it leaves focus on nothing, and it is still the one asked.
      const focused = document.activeElement;
      (dialog.contains(focused) ? focused : dialog).dispatchEvent(new window.KeyboardEvent('keydown', { key: 'Escape', bubbles: true, cancelable: true }));
    } else if (typeof dialog.requestClose === 'function') {
      dialog.requestClose();
    } else if (dialog.dispatchEvent(new window.Event('cancel', { cancelable: true }))) {
      dialog.close();
    }
  }

  // What a phone's own Back would undo: what is open over the view ('layer'), a
  // move that is still on its way ('move'), a link ('link'), or nothing, and then
  // the app shows its home. The reconnect box can't be put away.
  function backState() {
    if (!active || window.solDashboardLock?.covered) return 'none';
    const held = window.solMoves.current();
    const dialog = dialogOnTop();
    if (dialog?.id === 'reconnect-modal') return 'none';
    if (dialog || layer) return 'layer';
    if (held?.asked && !held.committed) return 'move';
    return window.solPlaces.linkFrom(position) === null ? 'none' : 'link';
  }

  // Undoes that one thing. True when there was one, at once, whether or not a
  // question about unfinished work comes first. The browser takes its step later,
  // so a second press before the first has settled does nothing more.
  function back() {
    const state = backState();
    if (state === 'none') return false;
    const dialog = dialogOnTop();
    if (dialog) putAway(dialog);
    else if (undoing || restoring) return true;
    else if (layer) undo(-1);
    else if (state === 'move') window.solMoves.current().end('cancelled');
    else undo(window.solPlaces.linkFrom(position) - position);
    return true;
  }

  function undo(steps) {
    const step = { done() { if (undoing === step) undoing = null; } };
    undoing = step;
    step.timer = window.setTimeout(step.done, RESTORE_WAIT_MS);
    if (stepBy(steps)) return;
    window.clearTimeout(step.timer);
    step.done();
  }

  function follow(url, anchor = null) {
    const back = window.solPlaces?.backAt(addressOf(url));
    if (back) returnTo(back);
    else go(url, url.pathname === here().pathname ? 'replace' : 'push', { intent: 'link', anchor });
  }

  // While the browser is away, a part of this page or another address of its view would be
  // one of another page to it. So the link is pressed again once the browser is back, where
  // the browser and the view each take what is theirs. Only that link, as it was: a row
  // drawn anew can be somebody else's.
  function onAway(event) {
    waiting = null;
    const url = away() && pressedLink(event);
    if (!url || menuView(url.link) || !ownPath(url)) return;
    const { link } = url;
    const named = link.getAttribute('href');
    event.preventDefault();
    event.stopImmediatePropagation();
    onceBack(() => {
      if (link.getAttribute('href') === named && rendered(link)
        && !link.closest('[inert], [aria-disabled="true"]')) link.click();
    });
  }

  // Drawn on the page, scrolled to or not.
  const rendered = (node) => (typeof node.checkVisibility === 'function'
    ? node.checkVisibility({ visibilityProperty: true }) : node.getClientRects().length > 0);

  function onClick(event) {
    const url = pressedLink(event);
    if (!url) return;
    const name = menuView(url.link);
    if (name ? !openView(name, url) : !decide(url)) return;
    event.preventDefault();
    if (!name) follow(url, url.link);
  }

  // What nothing else took is the browser's. A page load is asked about first,
  // because one that finds the journal gone leaves nothing on the screen. A
  // download, or anything else that leaves this page up, just goes.
  function onLeave(event) {
    const url = pressedLink(event);
    if (!url || !leavesPage(url)) return;
    event.preventDefault();
    if (drawsWithoutHash(url)) go(url, 'push', { intent: 'link' });
    else leave(url, 'push');
  }

  // ---- asking before something is lost

  // What the owner has said yes to losing: how far `inputs` was, and everything they
  // were asked about on the way. It doesn't cover what they do after it.
  const agreement = (risk, earlier = null) => ({
    inputs, keys: [...pastOf(earlier), risk?.hold ?? risk?.key ?? null]
  });
  const pastOf = (agreed) => (agreed?.inputs === inputs ? agreed.keys : []);
  const covers = (agreed, risk) => !!agreed && agreed.inputs === inputs && (!risk || agreed.keys.includes(risk.hold ?? risk.key));
  // What a new page would lose that the owner hasn't agreed to. One question can be
  // about one view only, so what else is held is looked for after each.
  const wholeRisk = (agreed = null) => window.solPlaces?.risk({ whole: true, past: pastOf(agreed) }) || null;
  // The entry a back went to, or null for any other move.
  const poppedTo = (mode) => {
    const { at, id } = (mode === 'pop' && window.history.state?.solRoute) || {};
    return Number.isInteger(at) ? { at, id } : null;
  };

  // Asks, and on yes runs `again(agreed)`. A back has already moved the browser,
  // so it returns to the view that stayed first, and yes is that step again.
  async function askThen(to, risk, again, { agreed: earlier = null, intent = null } = {}) {
    // An earlier step whose view is still being read is over, or that view would open
    // under the question.
    giveUp();
    if (to && !restoring) putBack(drawn());
    await browserStill();
    const whole = risk.key === 'whole' || risk.key === 'page';
    if (!(await askLeave(risk, whole))) return 'cancelled';
    const agreed = agreement(risk, earlier);
    // By that step again, or as a link does when there is no step to take.
    if (!to || !stepTo(to, position, { agreed, returning: intent === 'return' })) return again(agreed);
    return 'cancelled';
  }

  // A question ends when the address changes, and a changed hash is told after
  // its back.
  async function browserStill() {
    if (restoring) await restoring.over;
    await new Promise((resolve) => { window.setTimeout(resolve, 0); });
  }

  async function askLeave({ message, action } = {}, whole = false, signal = undefined) {
    const words = (id) => window.JournalI18n.render(id);
    return !!(await window.SolQuestion.ask({
      message: message || words(whole ? 'journal.window.shared.leave.page.question' : 'journal.window.shared.leave.question'),
      action: action || words(whole ? 'journal.window.shared.move.reload.action' : 'journal.window.shared.leave.action'),
      signal
    }));
  }

  // The same question for a view, about a step of its own. `back` is for its own
  // back or forward: the address returns to what is on the page while it asks. A
  // yes then answers false and takes the step again, and that time it is true.
  let stepsAsked = 0;
  async function confirmLoss({ back: popped = false, message, action, signal } = {}) {
    const agreed = landed?.agreed;
    landed = null;
    if (popped && covers(agreed)) return true;
    const stays = popped ? previous : null;
    const to = { at: position, id: entryId };
    const step = popped ? stepsAsked += 1 : null;
    if (stays) putBack(stays);
    await browserStill();
    // Another step came before this one could ask, and that one asks.
    if (popped && step !== stepsAsked) return false;
    const yes = await askLeave({ message, action }, false, signal);
    if (!stays || !yes) return yes;
    // A link to the hash that is there already took no step.
    return !stepTo(to, position, { agreed: agreement() });
  }

  // The backs that weren't to an entry of the view on the page: they went to
  // another view, or only gave up a held move. The view stays as it is until the
  // move is done, so `ctx.on` doesn't tell it (views.js).
  const taken = new WeakSet();
  let tookLast = false;
  function take(event) {
    taken.add(event);
    tookLast = true;
  }
  // A changed hash is told after its back, so it is taken with it.
  function tookBack(event) {
    return event.type === 'popstate' ? taken.has(event) : tookLast;
  }

  // The view's own back counts before it is drawn. Until then the page is still
  // where the first one began, however many follow, and so is what starts next.
  function undrawn() {
    const held = window.solMoves.current();
    return held?.mode === 'pop' && !held.committed ? previous : null;
  }

  function onPopState(event) {
    const step = undoing;
    const settled = popped(event);
    if (!step) return;
    window.clearTimeout(step.timer);
    Promise.resolve(settled).then(step.done, step.done);
  }

  function popped(event) {
    if (!active || window.solDashboardLock?.left) return;
    let route = window.history.state?.solRoute;
    const how = window.solEntry?.how;
    // An entry the browser has only just made.
    const made = how === 'push';
    tookLast = false;
    landed = null;
    // The hash that is there already, pressed again: nobody went anywhere.
    if (how === 'same') {
      if (restoring || heldPop()) take(event);
      else previous = drawn();
      return;
    }
    if (!restoring && how === 'traverse' && decided && sameEntry(decided.to, route)) landed = decided;
    decided = null;
    if (made || how === 'lost') {
      // It took the place of every entry from there on, the page's own among them when
      // the browser was on an earlier one. It counts as the newest press. When nothing
      // says where the browser went, it counts from nought, and none before leads back.
      [drawn(), previous].forEach((entry) => {
        if (entry?.entryId && entry.position >= route.at) cutOff.add(entry.entryId);
      });
      restoring?.done();
      if (!route.id) {
        route = Object.assign({}, route, { id: newEntryId(), owner: 'view' });
        window.history.replaceState(Object.assign({}, window.history.state, { solRoute: route }), '');
      }
      if (made) window.solPlaces?.step({ mode: 'push', entry: route.id, at: route.at });
      else window.solPlaces?.lost();
    }
    if (restoring) {
      take(event);
      if (Number.isInteger(route?.at) && route.at !== restoring.to) {
        restoring.elsewhere();
        return;
      }
      restoring.done();
      correctAddress();
      return;
    }
    const path = window.location.pathname;
    if (layer) {
      const { onBack } = layer;
      layer = null;
      window.solBackHost?.changed();
      closing = true;
      try { onBack(); } finally { closing = false; }
      if (layer) {
        take(event);
        if (cutOff.has(entryId)) {
          // No way back is known, so the page and the layer get new entries, after this one.
          standAnew();
          window.history.pushState(spareState('router'), '', drawnHref);
        } else if (Number.isInteger(route?.at)) {
          walkTo(position + 1, route.at);
        }
        return restoring?.over;
      }
      // What it was opening goes with it.
      window.solMoves.giveUp();
      if (route?.at === position && !cutOff.has(entryId)) {
        take(event);
        correctAddress();
        return;
      }
    }
    const held = window.solMoves.current();
    // Back gives up a move that is still out. The browser has already gone
    // back by then, so it returns to the view that stayed. Off the spare entry it
    // is there already. The owner never saw a new day being read, so their back
    // goes back.
    if (held?.asked && !held.committed && held.mode !== 'pop' && !made && Number.isInteger(route?.at)
        && (route.at !== position || cutOff.has(entryId) || spareOut)) {
      const stays = drawn();
      take(event);
      held.end('cancelled');
      putBack(stays);
      return;
    }
    const began = undrawn();
    const current = window.SolViews?.current?.();
    const place = window.solPlaces?.atEntry(viewOf(path), route?.id) || null;
    if (!place && (path === mountedPath || (current?.ownsSubpaths && viewOf(path) === current.name))) {
      // The view's own entry: it restores itself. A back that was held is over.
      if (held && !held.committed) {
        nextMode = 'pop';
        held.end('superseded');
      }
      previous = began || drawn();
      mountedPath = path;
      const here = !Number.isInteger(route?.at) || route.at === position;
      entryId = route?.id || (here ? entryId : newEntryId());
      cutOff.delete(entryId);
      if (!here) position = route.at;
      // Its own entry again, numbered anew on the way there: that is where a no leads.
      if (previous.entryId === entryId) previous.position = position;
      drawnHref = window.location.href;
      // One the browser made is the view's own from here on, like one the view adds. So
      // is one from before this page numbered them, and the spare entry of a move that
      // was given up, on a forward to it.
      if (!route?.id || route.spare) window.history.replaceState(stateWith(entryId, route?.owner || 'view'), '');
      window.solPlaces?.step({ mode: 'pop', entry: entryId, at: position });
      return;
    }
    take(event);
    if (began) standAt(began);
    previous = null;
    const url = new URL(window.location.href);
    const agreed = landed?.agreed || null;
    const intent = landed?.returning ? 'return' : null;
    return isPilot(viewOf(path)) ? go(url, 'pop', { place, agreed, intent }) : leave(url, 'pop', agreed);
  }

  // While a view transition runs, the browser hit-tests the page as its root
  // element, so a press reaches no link and its mousedown takes focus to the
  // body. A press during the router's own transition ends it, so the tap
  // lands on the page. A move made while a press is down doesn't animate,
  // because a tap that started before the transition would end inside it.
  const presses = new Map();
  let skippedAt = -Infinity;
  function onPress(event) {
    presses.set(event.pointerId, Date.now());
    if (transition) {
      skippedAt = Date.now();
      try { transition.skipTransition(); } catch (_) {}
    }
  }
  function onRelease(event) {
    presses.delete(event.pointerId);
  }
  function pressDown() {
    const now = Date.now();
    // A release the page never saw (a mouse let go outside the window) ends
    // the press after a second, so it can't keep transitions off.
    presses.forEach((at, id) => { if (now - at > PRESS_HOLD_MS) presses.delete(id); });
    return presses.size > 0;
  }
  // An engine that still sends a press during a transition to the root
  // element, or keeps that target for the tap after the press ended it,
  // leaves focus where the move put it, never on the body. Outside these the
  // root is never a press's target: the body fills the page.
  function onRootMouseDown(event) {
    if (event.target !== document.documentElement) return;
    if (transition || Date.now() - skippedAt < PRESS_HOLD_MS) event.preventDefault();
  }

  function canAnimate() {
    return typeof document.startViewTransition === 'function'
      && document.visibilityState === 'visible'
      && !window.matchMedia?.('(prefers-reduced-motion: reduce)')?.matches
      && !pressDown();
  }

  // Runs `place` inside a view transition where one can run, and settles once
  // it has run. A rejected transition is expected when a newer move skips it.
  function swapWith(place) {
    if (transition) {
      try { transition.skipTransition(); } catch (_) {}
      transition = null;
    }
    if (!canAnimate()) return Promise.resolve(place());
    // The engine can keep a finished transition, and its callback, reachable
    // after it ends. The callback lets go of the swap once it has run, so a
    // finished transition never keeps a view that has since gone.
    let job = place;
    const run = () => {
      const fn = job;
      job = null;
      return fn ? Promise.resolve(fn()) : Promise.resolve();
    };
    let ran = null;
    const started = document.startViewTransition(() => {
      ran = run();
      return ran;
    });
    transition = started;
    ['ready', 'finished'].forEach((name) => started[name]?.catch?.(() => {}));
    // The transition runs on past its callback, through the animation, and a
    // press in that time is lost the same way: it is the running one until
    // it finishes.
    const over = () => { if (transition === started) transition = null; };
    if (typeof started.finished?.then === 'function') started.finished.then(over, over);
    return started.updateCallbackDone.then(
      () => ran,
      () => ran || run()
    ).finally(() => {
      ran = null;
      if (typeof started.finished?.then !== 'function') over();
    });
  }

  function focusQuietly(node) {
    try {
      node.focus({ preventScroll: true });
    } catch (_) {
      node.focus();
    }
  }

  // A heading the view's markup ships with stays where it is. One the view
  // draws can be drawn again as its reads come in (home's are), and focus on
  // a heading that is taken out falls to the page. So a move focuses the
  // shipped heading, or else the workspace.
  // A view whose first heading isn't its title (network's is "devices",
  // partway down) marks its root `data-arrival-focus="main"`, and a move
  // focuses the workspace.
  let placedHeading = null;
  function placed(target) {
    placedHeading = target.querySelector('[data-arrival-focus="main"]') ? null : target.querySelector('h1, h2');
  }

  // A heading the view's markup ships hidden until its state is known (an
  // empty state's) can't take focus, and focus on it would stay on the page.
  // Where the engine can't say whether it is drawn, the `hidden` attribute is
  // the only sign.
  function shown(node) {
    if (node.closest('[hidden]')) return false;
    if (typeof node.checkVisibility === 'function') return node.checkVisibility();
    if (typeof node.getClientRects === 'function') return node.getClientRects().length > 0;
    return true;
  }

  function focusView() {
    const main = document.getElementById('main-content');
    const heading = placedHeading;
    placedHeading = null;
    if (!main) return;
    if (!main.hasAttribute('tabindex')) main.setAttribute('tabindex', '-1');
    const into = heading && heading.isConnected && main.contains(heading) && shown(heading) ? heading : main;
    if (into !== main && !into.hasAttribute('tabindex')) into.setAttribute('tabindex', '-1');
    focusQuietly(into);
  }

  // A view opened afresh can say what comes first in it: more, while something has no
  // room in the bar.
  function focusFirst() {
    const first = document.getElementById('main-content')?.querySelector('[data-arrival-focus="first"]');
    if (first && shown(first)) focusQuietly(first);
  }

  function announce(text) {
    const region = document.getElementById('view-announcer');
    if (!region) return;
    region.textContent = '';
    // A new text node in the live region is what a screen reader announces.
    window.setTimeout(() => {
      region.textContent = text;
    }, 50);
  }

  function stillWorkingWords() {
    return window.CONVEY_COPY.STILL_WORKING;
  }

  // A view's first load says it is still working once it runs past ten
  // seconds. This is the one place that says it: the visual line in a pilot
  // view's loading state is hidden from assistive technology.
  function watchLoading() {
    window.clearTimeout(loadingTimer);
    const instance = () => window.SolViews?.current();
    loadingTimer = window.setTimeout(() => {
      const view = instance();
      if (view && view.state === null) announce(stillWorkingWords());
    }, STILL_WORKING_MS);
    const settle = () => {
      const view = instance();
      if (!view) return;
      window.SolViews.whenReady(view).then(() => window.clearTimeout(loadingTimer));
    };
    window.setTimeout(settle, 0);
  }

  // A back can reach an entry before its view has drawn as far down as the
  // owner left it, so the scroll is cut short there, and as the view's later
  // reads draw, the browser's scroll anchoring carries it further on. So the
  // entry's scroll is held while the view grows, until the owner scrolls,
  // presses or types, the next move starts, or the hold's time is up.
  let releaseHold = null;
  function releaseScroll() {
    if (releaseHold) releaseHold();
  }

  function holdScroll(y) {
    releaseScroll();
    const main = document.getElementById('main-content');
    if (!main || typeof window.ResizeObserver !== 'function') return;
    const observer = new window.ResizeObserver(() => {
      if (Math.round(window.scrollY || 0) !== y) window.scrollTo(0, y);
    });
    const timer = window.setTimeout(releaseScroll, SCROLL_HOLD_MS);
    releaseHold = () => {
      releaseHold = null;
      observer.disconnect();
      window.clearTimeout(timer);
      OWNER_INPUT.forEach((type) => window.removeEventListener(type, releaseScroll, true));
    };
    OWNER_INPUT.forEach((type) => window.addEventListener(type, releaseScroll, { capture: true, passive: true }));
    observer.observe(main);
  }

  function restoreScroll(mode) {
    if (mode === 'pop' && entryId && scrolls.has(entryId)) {
      const y = scrolls.get(entryId);
      window.scrollTo(0, y);
      holdScroll(y);
    } else if (mode !== 'pop') {
      window.scrollTo(0, 0);
    }
  }

  // A new view takes focus at its heading and is announced by name. A day
  // step keeps focus where the owner left it, on the step they pressed.
  function settleAfterMove(mode, label) {
    const view = window.SolViews?.current();
    window.SolViews?.whenReady(view, TRANSITION_WAIT_MS).then(() => {
      const on = label && window.SolViews.current() === view;
      if (on) focusView();
      const put = label && window.solPlaces?.restore();
      if (!put) restoreScroll(mode);
      if (on && !put && mode !== 'pop') focusFirst();
      if (label) announce(label);
    });
  }

  // The view's day in the address, for a view that takes a day in place.
  function dayParams(url, name) {
    const route = window.SolViews.routeOf(url);
    if (route.view !== name || !route.day) return null;
    if (route.pathname !== `/app/${encodeURIComponent(name)}/${route.day}`) return null;
    return { day: route.day };
  }

  // What a move is called where it is shown (moves.js): a day of the view on
  // the page, or the view it goes to.
  function placeName(url, app) {
    const route = window.SolViews.routeOf(url);
    if (route.day && window.SolViews.current()?.name === route.view) {
      return { place: window.JournalI18n.dateInSentence(window.JournalFormat.dayFull(route.day)) };
    }
    return { view: String(app?.label || route.view) };
  }

  // Starts to hold the page's address for a move. Answers with what puts it back
  // when the move ends elsewhere. A newer move of the same kind goes on from
  // wherever the browser is now.
  function holdAddress(mode, stays, asked) {
    nextMode = mode;
    // Off the contract nothing here hears a back, so it leaves such a page as ever.
    if (active && asked && mode === 'push' && position === 0 && !onSpare() && !undrawn()) {
      window.solMoves.focusPressed();
      window.history.pushState(spareState('router'), '', window.location.href);
      spareOut = true;
    }
    return (result) => {
      const goesOn = result === 'superseded' && nextMode === mode;
      if (goesOn) return;
      if (layer && mode !== 'pop') {
        // The entry stays, under what is open over the view.
        spareOut = false;
        return;
      }
      if (onSpare()) putBack(drawn());
      else if (stays && mode === 'pop') putBack(stays);
      spareOut = false;
    };
  }

  // Starts the page's one move. `commit` is what the move does to the page as
  // it takes over, after its address is in place. `trip` is how the owner asked
  // for it: `view`, `intent`, the `place` it opens, the `anchor` they pressed.
  function startMove({ url, mode, to, again, asked = true, agreed = null, trip = {} }, onCommit, job) {
    const stays = drawn();
    const popped = mode === 'pop' ? window.history.state?.solRoute || {} : null;
    const target = { url, whole: false };
    const restore = holdAddress(mode, stays, asked);
    return window.solMoves.run({
      url: url.href,
      mode,
      to,
      asked,
      again: again || (() => {
        // A back that failed has been put back. Trying again is that step again.
        if (!Number.isInteger(popped?.at) || !stepBy(popped.at - position)) go(url, mode === 'pop' ? 'push' : mode, trip);
      }),
      write() {
        if (target.whole) return;
        const places = window.solPlaces;
        const sameView = viewNow() === trip.view;
        const left = trip.step || trip.remount ? null : places?.capture({
          href: drawnHref, entry: entryId, at: position, anchor: anchorOf(trip.anchor)
        });
        const address = target.url.pathname + target.url.search + target.url.hash;
        if (mode !== 'replace') rememberScroll();
        if (mode === 'push') {
          addEntry('router', address);
        } else {
          if (mode === 'pop') {
            entryId = popped.id || null;
            cutOff.delete(entryId);
            if (Number.isInteger(popped.at)) position = popped.at;
          }
          if (target.url.href !== window.location.href) window.history.replaceState(window.history.state, '', address);
        }
        mountedPath = target.url.pathname;
        drawnHref = window.location.href;
        drawnDay = window.JournalClock.today();
        arrivalMode = mode;
        if (trip.step) places?.step({ mode, intent: 'step', entry: entryId, at: position });
        else places?.turn(Object.assign({}, trip, { mode, left, entry: entryId, at: position, sameView, today: isToday(target.url) }));
        dropLayer();
        onCommit?.();
      },
      restore,
      before: trip.remembered ? ownJournal(viewOf(url.pathname), { agreed }) : null
    }, async (move) => {
      releaseScroll();
      window.solPlaces?.release();
      if (restoring) await restoring.over;
      return job(move, target);
    });
  }

  // The view on the page, also when it couldn't be put there and shows its error.
  const viewNow = () => window.SolViews.current()?.name || viewOf(mountedPath);

  // A link in a glance leaves the control that opened the glance.
  const anchorOf = (link) => (link?.closest?.('.sol-glance') ? window.SolGlance?.current?.()?.opener ?? null : link);

  // Whether the lock lets the page show another view. A policy that couldn't be
  // read says nothing, so the move waits and it is read again.
  const POLICY_AGAIN_MS = 5000;

  // A pause before the lock is asked once more.
  function pause(signal) {
    return new Promise((resolve) => {
      const done = () => {
        window.clearTimeout(timer);
        window.removeEventListener('sol-dashboard-unlocked', done);
        signal?.removeEventListener('abort', done);
        resolve();
      };
      const timer = window.setTimeout(done, POLICY_AGAIN_MS);
      window.addEventListener('sol-dashboard-unlocked', done);
      signal?.addEventListener('abort', done);
    });
  }

  // ---- whose memory this is

  // A place the page kept, and an address in its history, are of the journal this
  // page is of, and what is read for them carries the owner's words. So a move that
  // brings one back asks first which journal answers now (`sameJournal`,
  // dashboard-lock.js), and again whenever the event stream that was open then isn't
  // any more. Until it has said, the view on the page stays, and nothing kept is read
  // or drawn. Another journal replaces the page by itself.
  // `agreed` and `pressed` are for the question that starting over asks.
  function ownJournal(view, { agreed = null, pressed = true } = {}) {
    let stream = null;
    let asking = null;
    const open = () => window.appEvents.openStream?.() || null;
    async function ask(held) {
      const before = open();
      const answer = await window.solDashboardLock.sameJournal();
      if (held.signal.aborted) return false;
      // Another stream since then, and the answer can be from before it.
      if (answer === 'late' || (['same', 'unread', 'nameless'].includes(answer) && open() && before !== open())) return false;
      if (answer === 'same') {
        stream = before;
        return true;
      }
      if (answer === 'unproved') {
        held.end('cancelled');
        startOver(view, { agreed, pressed });
      } else if (await window.appEvents.checkLink() !== false) {
        await pause(held.signal);
      }
      return false;
    }
    return (held) => {
      if (!window.solDashboardLock || (stream && stream === open())) return true;
      // The parts of a move start together, and one answer does for all of them.
      asking ??= ask(held).finally(() => { asking = null; });
      return asking;
    };
  }

  // The same for work that isn't a move. Each call of what this returns waits as a
  // move does, sending nothing while the link is lost, and answers false when the
  // work is no longer to go on.
  function journalCheck(signal = null, { pressed = true } = {}) {
    const over = window.SolStore.createAbort();
    const held = {
      signal: window.SolStore.eitherSignal(signal, over.signal),
      before: ownJournal(viewNow(), { pressed }),
      end: () => over.abort()
    };
    return () => window.solMoves.ready(held).then(() => true, () => false);
  }

  const sameJournal = (signal = null) => journalCheck(signal)();

  // A view's own back or forward goes to the listener it has (`ctx.on`). While this
  // journal isn't known to be the one that answers, it waits as any move out of the
  // page's memory does, and one given up puts the address back. `tell` runs then.
  let backHeld = null;
  function awaitBack(event, tell) {
    if (backHeld && (event.type === 'hashchange' || backHeld.event === event)) {
      backHeld.tells.push(tell);
      return true;
    }
    if (!active || window.solDashboardLock?.proven !== false) return false;
    const held = { event, tells: [tell] };
    const putAddressBack = holdAddress('pop', previous || drawn(), true);
    backHeld = held;
    window.solMoves.run({
      mode: 'pop',
      to: placeName(here(), knownApp(viewNow())),
      restore(result) {
        // What comes while the move winds down is a back of its own.
        if (backHeld === held) backHeld = null;
        putAddressBack(result);
      },
      before: ownJournal(viewNow())
    }, async (move) => {
      if (restoring) await restoring.over;
      await move.ready();
      if (!move.commit()) return;
      backHeld = null;
      held.tells.forEach((fn) => fn());
    });
    return true;
  }

  // Whether the page may load again, or the view be mounted once more (`mayMount`),
  // with what the owner has in hand: true, or false when they say no or nobody pressed
  // for it and there is something to ask. `still` waits until the journal is known to be
  // the same, and null is its no. It comes before each question, which is looked at
  // again after it: the owner can type for as long as the link is out.
  const may = (riskNow, whole) => async ({ agreed = null, pressed = true, still = null } = {}) => {
    for (let yes = agreed; ;) {
      if (still && !(await still())) return null;
      const risk = riskNow(yes);
      if (!risk) return true;
      if (!pressed || !(await askLeave(risk, whole))) return false;
      yes = agreement(risk, yes);
    }
  };
  const mayLoad = may(wholeRisk, true);
  const mayMount = may((yes) => window.solPlaces?.risk({ again: true, past: pastOf(yes) }) || null, false);

  // Nothing can tell whose journal this is any more, so nothing of this page goes on
  // into it: a new page opens the view as if for the first time. Unfinished work
  // would go with this one, so the owner is asked, and it stays here if they say no.
  // One that nobody pressed for asks nothing, and leaves the page as it is.
  // It can come before any view is up, and on a page that has none.
  async function startOver(view, { agreed = null, pressed = true } = {}) {
    await browserStill();
    if (!(await mayLoad({ agreed, pressed }))) return;
    window.solPlaces?.loadAgreed();
    const name = view || viewOf(window.location.pathname);
    window.solDashboardLock.startOver(name ? `/app/${encodeURIComponent(name)}/` : '/');
  }

  async function admitted(move) {
    for (;;) {
      const answer = await move.attempt(async () => window.solDashboardLock?.beforeNavigation() ?? 'open');
      if (move.signal.aborted) throw move.signal.reason;
      if (answer !== 'unread') return answer === 'open';
      if ((await window.appEvents.checkLink()) === false) continue;
      await pause(move.signal);
    }
  }

  // Loads the address as a new page, once the journal is there to give it. Only
  // the owner's own move does that: one the page started fails instead, and
  // "try again" is theirs. `mayGo` has the last word before the page goes.
  async function loadWhole(move, target, stampKey, mode, mayGo = () => true) {
    if (!move.asked) throw new Error('Only a new page can show this');
    await move.linkReady();
    // Asked last: the owner can type for as long as the link is out.
    if (!mayGo()) return;
    target.whole = true;
    if (!move.commit()) return;
    window.solPlaces?.loadAgreed();
    fullLoad(target.url, stampKey, mode);
  }

  // The lock is up. The owner's move loads the address it asked for, whose own
  // protected bootstrap resumes there after admission. One the page started ends
  // behind the lock, and the return after it starts another.
  async function lockedOut(move, target, mode) {
    if (!move.asked) return;
    // A new page would take unfinished work with it. This one stays, behind the
    // lock, and asks for the PIN itself.
    if (wholeRisk()) return void window.solDashboardLock.pinNeeded;
    move.passLock();
    await loadWhole(move, target, null, mode);
  }

  // A page off the view contract, on either side of the move.
  async function leave(url, mode, agreed = null, remembered = mode === 'pop') {
    const name = viewOf(url.pathname);
    const app = knownApp(name);
    // As in `go`. The address can say what the owner was looking for.
    if (mode !== 'pop' && window.solDashboardLock?.doubtful) return startOver(name, { agreed }).then(() => 'cancelled');
    const first = wholeRisk(agreed);
    const to = poppedTo(mode);
    const askAbout = (risk) => askThen(to, risk, (yes) => leave(url, 'push', yes, remembered), { agreed });
    if (first && !covers(agreed, first)) return askAbout(first);
    let ask = null;
    const result = await startMove({ url, mode, to: placeName(url, app), again: () => leave(url, 'push', null, remembered), agreed, trip: { remembered } }, null,
      (move, target) => loadWhole(move, target, null, mode, () => {
        const risk = wholeRisk(agreed);
        if (risk && !covers(agreed, risk)) ask = risk;
        return !ask;
      }));
    return ask ? askAbout(ask) : result;
  }

  // What each field held before the owner first changed it. Kept only as long as
  // the field itself.
  const before = new WeakMap();
  // Goes up with every change the owner makes to a field.
  let inputs = 0;
  const FIELDS = 'input, textarea, select, [contenteditable]';
  const picks = (field) => /^(checkbox|radio)$/.test(field.type);
  const holds = (field) => (picks(field) ? String(field.checked) : field.value ?? field.textContent);
  const TYPED = /^(text|search|email|url|tel|password|number|textarea)$/;

  function onBeforeChange(event) {
    const field = event.target;
    if (field?.matches?.(FIELDS) && !before.has(field)) before.set(field, holds(field));
  }

  function onChange(event) {
    const field = event.target;
    if (!field?.matches?.(FIELDS)) return;
    inputs += 1;
    // Safari doesn't focus a box or a list that is clicked, so nothing came
    // before this.
    if (!before.has(field)) before.set(field, picks(field) ? String(!field.checked) : null);
  }

  // A search the page's address carries comes back with that address, and an
  // empty one is nothing to lose.
  const carried = (field) => field.type === 'search'
    && ['', ...here().searchParams.values()].some((words) => words.trim() === field.value.trim());

  // Something here would be lost with the page: a dialog is open, a field no
  // longer holds what it did before the owner changed it, or it holds text its
  // markup doesn't, as a draft the view put back does. Read from the fields as
  // they are now.
  function edited() {
    const dialog = document.querySelector('[data-convey-active-dialog]');
    // A glance only shows something, so nothing in it can be lost.
    return !!(dialog && !dialog.closest('.sol-glance'))
      || Array.from(document.getElementById('main-content').querySelectorAll(FIELDS))
        .some((field) => !carried(field) && !field.closest('.sol-glance') && ((before.has(field) && holds(field) !== before.get(field))
          || (TYPED.test(field.type) && !field.readOnly && !field.disabled && field.value.trim() !== '' && field.value !== field.defaultValue)));
  }

  // The journal is another build, so only a new page can show the address, and
  // it takes what is typed here with it. That is asked about once the move has
  // ended: a question isn't something to wait for.
  async function askFirst(url, mode, trip, agreed) {
    if (restoring) await restoring.over;
    const risk = wholeRisk(agreed);
    // What is waiting on another view goes with the page too, and the reload
    // question only speaks of this one.
    const yes = await (risk ? askLeave(risk, true) : window.SolQuestion.ask({
      message: window.JournalI18n.render('journal.window.shared.move.reload.question'),
      action: window.JournalI18n.render('journal.window.shared.move.reload.action')
    }));
    if (!yes) return 'cancelled';
    return go(url, mode === 'pop' ? 'push' : mode, Object.assign({}, trip, { agreed: agreement(risk, agreed) }));
  }

  async function go(url, mode, { asked = true, agreed = null, intent = null, place = null, anchor = null, remembered = mode === 'pop' || !!place } = {}) {
    const name = viewOf(url.pathname);
    const app = knownApp(name);
    const current = window.SolViews.current();
    // The same view, another day: the view takes it in place. Not once the
    // journal is another build, whose data this page's code may not know.
    const params = current && current.name === name ? dayParams(url, name) : null;
    const sameView = viewNow() === name;
    const remount = sameView && mode === 'replace' && url.href === here().href;
    const trip = { view: name, intent, place, anchor, remount, remembered };
    // What the owner would lose by this move, if they haven't said yes to it.
    const unasked = () => {
      const risk = asked && window.solPlaces?.risk({ intent, sameView, place, today: isToday(url), past: pastOf(agreed) });
      return risk && !covers(agreed, risk) ? risk : null;
    };
    const to = poppedTo(mode);
    const askAbout = (risk) => askThen(to, risk, (yes) => go(url, mode, Object.assign({}, trip, { agreed: yes })), { agreed, intent });
    // This page can't tell whose it is, and stayed for what is unfinished in it. It
    // can't show another view, so the press opens that one in a new page. A back
    // finds out by itself (`ownJournal`).
    if (asked && mode !== 'pop' && window.solDashboardLock?.doubtful) return startOver(name, { agreed }).then(() => 'cancelled');
    const first = unasked();
    if (first) return askAbout(first);
    let install = null;
    let ask = false;
    let lost = null;
    // The view stays in use while the next one is read, so it is asked again
    // before the page turns.
    const mayTurn = () => {
      lost = unasked();
      return !lost;
    };
    // Not for a return to a place, which is a mount of its own, nor for the day that is
    // there already with a detail open: its address without the hash is the day alone.
    if (params && !place && !dropsHash(url) && typeof current.handle?.update === 'function' && !window.appEvents?.buildChanged?.()) {
      const stepped = await step(url, mode, name, params, current.staged, asked, mayTurn, remembered);
      return lost ? askAbout(lost) : stepped;
    }
    const loadNewBuild = (move, target, stampKey) => loadWhole(move, target, stampKey, mode, () => {
      const risk = wholeRisk(agreed);
      ask = !covers(agreed, risk) && (edited() || !!risk);
      return !ask;
    });
    const result = await startMove({ url, mode, to: placeName(url, app), asked, agreed, trip }, () => install?.(), async (move, target) => {
      if (!(await admitted(move))) return lockedOut(move, target, mode);
      // A page that has learned the journal is another build, or that doesn't
      // know the view's app, has the old code: it loads the new page instead.
      if (window.appEvents?.buildChanged?.()) return loadNewBuild(move, target, BUILD_RELOAD_STAMP_KEY);
      if (!app || !app.workspace_url) return loadNewBuild(move, target, SHELL_BUILD_RELOAD_STAMP_KEY);
      try {
        return await change(move, target, app, mode, place, mayTurn, (fn) => { install = fn; });
      } catch (error) {
        // Only markup from another build says that. Anything else that can't be
        // had leaves the view here, and "try again" asks for it again.
        if (move.signal.aborted || error?.reason !== 'build') throw error;
        return loadNewBuild(move, target, BUILD_RELOAD_STAMP_KEY);
      }
    });
    if (lost) return askAbout(lost);
    return ask ? askFirst(url, mode, trip, agreed) : result;
  }

  function clearMarks() {
    // A page that stays would keep every move's marks for its whole life:
    // only the latest move's are kept.
    MOVE_MARKS.forEach((mark) => performance.clearMarks?.(mark));
  }

  // Reads what the view says it needs at `url`, each judged as its own reads
  // are (`neededAnswer`). Resolves with the answers, as the early reads the view
  // takes them from. The declared first reads start beside them, so nothing is
  // asked twice and what the view can do without is on its way too. A lost link
  // starts all of it over on its return: answers from before it may be old.
  async function readNeeds(move, name, url, registered, place = null) {
    const route = Object.assign(window.SolViews.routeOf(url), {
      place: place && window.solPlaces.stateIn(place),
      entry: { push: null, replace: entryId, pop: window.history.state?.solRoute?.id || null }[move.mode]
    });
    let early = null;
    const drop = () => { if (early && !move.committed) window.settleEarly(early); };
    move.signal.addEventListener('abort', drop, { once: true });
    await move.attempt(async (signal) => {
      if (early) window.settleEarly(early);
      early = window.__solEarlyRoute(url);
      early.view = name;
      const declared = Object.keys(early.reads);
      await registered;
      await window.SolViews.needs(name, route,
        (address, { usable } = {}) => window.neededAnswer(address, { signal, early, usable }), declared);
    });
    return early;
  }

  // Another day of the view on the page. A `staged` view reads that day itself
  // and commits when it has it. For any other the day is read first here, and
  // the view then turns with the answers waiting.
  function step(url, mode, name, params, staged, asked, mayTurn, remembered) {
    let reportReady = null;
    let early = null;
    const onCommit = () => {
      clearMarks();
      if (early) window.installEarly(early, { claimed: true });
      else window.settleEarly?.();
      reportReady = window.beginViewReady(name, { update: true });
      if (staged) window.SolViews.turn({ reportReady });
      // A day still loading at ten seconds says so, as a new view's does.
      watchLoading();
      performance.mark('view:update', { detail: { view: name } });
    };
    return startMove({ url, mode, to: placeName(url, knownApp(name)), asked, trip: { view: name, step: true, remembered } }, onCommit, async (move, target) => {
      if (!(await admitted(move))) return lockedOut(move, target, mode);
      if (staged) {
        await window.SolViews.updateStaged(params, Object.create(move, { commit: { value: () => mayTurn() && move.commit() } }));
      } else {
        early = await readNeeds(move, name, url);
        await move.ready();
        if (mayTurn() && move.commit()) window.SolViews.update(params, { reportReady });
      }
      if (move.committed && !move.signal.aborted) settleAfterMove(mode, null);
    });
  }

  // The views that opened short of a message.
  const incomplete = new Set();

  // Another view. Its markup, its messages, its code and what it needs are all
  // here before the page changes.
  async function change(move, target, app, mode, place, mayTurn, onPlace) {
    const { name } = app;
    clearMarks();
    // Unused code fetched ahead goes; a fragment that was used stays, one
    // per view, for the life of the page.
    prefetched.forEach((view) => {
      if (view !== name) fragments.delete(view);
    });
    prefetched.clear();
    performance.mark('router:start', { detail: { view: name, mode } });
    target.url = await dayFor(app, target.url, move.read);
    const path = target.url.pathname;
    const kept = fragments.get(name);
    // With nothing fetched ahead, the view's code starts now too, beside its
    // fragment: its scripts would otherwise wait for the fragment and then for
    // each other. A press that fetched ahead fetched the code.
    if (!kept) fetchCode(entryTable()[name], path, 'high');
    // Its messages too. After one was missing, every view's are asked for.
    const messages = move.attempt((signal) => window.JournalI18n.ready(name, { signal, all: incomplete.has(name) }));
    messages.catch(() => {});
    const prepared = (async () => {
      const html = kept?.text ?? (await kept?.pending) ?? await move.attempt((signal) => window.readFragment(app.workspace_url, signal));
      await messages;
      return window.prepareView(app, { html, path, signal: move.signal });
    })();
    let view;
    let early;
    try {
      [view, early] = await Promise.all([prepared, readNeeds(move, name, target.url, prepared, place)]);
    } catch (error) {
      if (!move.signal.aborted) {
        if (error?.name === 'MissingMessageError') incomplete.add(name);
        if (error?.reason === 'denied') return window.accessEnded('/');
      }
      throw error;
    }
    if (!view || move.signal.aborted) return;
    await move.ready();
    await swapWith(async () => {
      // The owner took something in hand while the new day was being read.
      if (!move.asked && inHand()) return;
      if (!mayTurn()) return;
      onPlace(() => window.installEarly(early));
      if (!move.commit()) return;
      // Before the view draws: one that names what it shows sets its own.
      document.title = window.JournalI18n.render('journal.window.chrome.view.status.document.title', [
        ['view', String(app.name || '')], ['fallback_label', String(app.label)]
      ]);
      await view.place();
      // Its first frame is where the owner was, when it has drawn by now.
      window.solPlaces?.putScroll();
    });
    if (!move.committed || move.signal.aborted) return;
    window.solShellChrome?.markCurrent?.(name);
    settleAfterMove(mode, app.label);
  }

  // ---- a new day

  // The addresses that name no day and show the journal's own. Transcripts and
  // activities put the day they open on in theirs, and a week names itself.
  const TODAY_PATHS = /^\/app\/(home|body)\/?$/;
  // The journal's day when the page last drew a view.
  let drawnDay = null;
  let renewal = null;

  // Something is open or filled in that a new day would take away.
  function inHand() {
    return !!document.querySelector('#main-content form, [data-convey-active-dialog]')
      || Array.from(document.querySelectorAll('#main-content input, #main-content textarea'))
        .some((field) => field.value !== field.defaultValue || field.checked !== field.defaultChecked);
  }

  // A page kept overnight comes back on the day it was left. It takes the new
  // one before it is shown (mount-workspace.js), as a move nobody pressed. A day
  // the address names stays, and so does anything the owner has in hand. If the
  // new day can't be read, the old one stays and the notice says so.
  function renew() {
    if (renewal) return renewal;
    const url = here();
    if (!active || !TODAY_PATHS.test(url.pathname) || window.JournalClock.today() === drawnDay
      || window.solContinuity.resting() || window.solMoves.current() || inHand()) return Promise.resolve();
    renewal = go(url, 'replace', { asked: false }).finally(() => { renewal = null; });
    return renewal;
  }

  // A move of the view's own (`ctx.move`). Its entry is the view's.
  function moveInView({ url, mode, label, onCommit }, fn) {
    // The view's own back has already been counted, in `onPopState`.
    const restore = holdAddress(mode, mode === 'pop' ? previous : drawn(), !!url);
    return window.solMoves.run({
      url: url && url.href,
      mode,
      to: label ? { place: label } : placeName(url || here(), knownApp(window.SolViews.current().name)),
      again: () => moveInView({ url, mode: mode === 'pop' ? 'push' : mode, label, onCommit }, fn),
      write() {
        if (url && mode !== 'pop') viewEntry(mode, url.href);
        onCommit();
      },
      restore,
      before: mode === 'pop' ? ownJournal(viewNow()) : null
    }, async (move) => {
      if (restoring) await restoring.over;
      // The view can draw this from what it holds, without a read.
      await move.ready();
      return fn(move);
    });
  }

  // A view can open on an address with no day, and name a read that picks one
  // on the journal's clock. The page takes that address before the view runs,
  // so the view only ever sees a day in its path. The page's first view and
  // every move to such an address go through here.
  async function dayFor(app, url, read) {
    const open = entryTable()[app.name]?.openDay;
    if (!open || url.pathname !== open.route) return url;
    const { day } = await read(open.url);
    if (typeof day !== 'string' || !/^\d{8}$/.test(day)) {
      throw new Error('No day to open');
    }
    return new URL(`${open.route}${day}${url.search}${url.hash}`, url);
  }

  async function openDay(app) {
    const url = await dayFor(app, new URL(window.location.href), window.apiJson);
    if (url.href !== window.location.href) {
      window.history.replaceState(window.history.state, '', url.pathname + url.search + url.hash);
    }
  }

  // A day step or another in-page move asked for by code. False when the
  // browser should load it instead.
  function navigate(href) {
    let url;
    try {
      url = new URL(href, here());
    } catch (_) {
      return false;
    }
    waiting = null;
    const back = decide(url) && window.solPlaces?.backAt(addressOf(url));
    if (back) returnTo(back);
    else if (decide(url) || drawsWithoutHash(url)) go(url, 'push', { intent: 'link' });
    else if (leavesPage(url)) leave(url, 'push');
    // A part of this page. The browser takes it once it is back.
    else if (away() && ownPath(url)) onceBack(() => { window.location.hash = url.hash; });
    else return false;
    return true;
  }

  // Code ahead of a move, never data: a scroll over the rail on a phone
  // presses on links it never opens, and a read on a large journal is seconds
  // of the journal's work. The fragment is kept in memory, one per view; its
  // scripts and styles go to the browser's cache under their hashed names.
  function prefetchView(name) {
    if (!active || !isPilot(name) || fragments.has(name)) return;
    // A page that has learned the journal is another build loads the next
    // page whole: this page's names for its code are the old build's, and
    // asking for them would only be refused.
    if (window.appEvents?.buildChanged?.()) return;
    const entry = entryTable()[name];
    const app = knownApp(name);
    if (!entry || !app) return;
    // The read's answer, for a move made while it is still out: the text, or
    // null when there is none to use. Once it has answered the record keeps
    // only the text, or goes, and only its own record: a fragment a mount kept
    // meanwhile stays.
    const record = { text: null, pending: null };
    fragments.set(name, record);
    prefetched.add(name);
    record.pending = fetch(entry.fragment, { credentials: 'same-origin', priority: 'low' })
      .then((response) => {
        if (response.ok && !response.redirected) return response.text();
        response.body?.cancel?.()?.catch?.(() => {});
        return null;
      })
      .catch(() => null)
      .then((text) => {
        record.pending = null;
        if (typeof text === 'string') record.text = text;
        else if (fragments.get(name) === record) fragments.delete(name);
        return typeof text === 'string' ? text : null;
      });
    fetchCode(entry, null, 'low');
  }

  // A view's code, fetched into the HTTP cache ahead of the scripts its mount
  // adds. Each address once for the page's life, unless that fetch failed:
  // then it can be fetched again. Nothing here is the code's only way in. The
  // mount's script elements make their own requests (from the cache when this
  // worked), which a failed <link rel=preload> would not: the browser hands
  // a script element the preload's failed answer.
  function fetchCode(entry, path, priority) {
    if (!entry) return;
    const scripts = entry.scripts
      .filter((script) => !script.routePrefix || (path && path.indexOf(script.routePrefix) === 0))
      .map((script) => script.src);
    [...scripts, ...entry.styles].forEach((href) => {
      if (fetchedCode.has(href)) return;
      fetchedCode.add(href);
      fetch(href, { credentials: 'same-origin', priority })
        .then((response) => {
          if (!response.ok) fetchedCode.delete(href);
          return response.arrayBuffer();
        })
        .catch(() => { fetchedCode.delete(href); });
    });
  }

  function intentTarget(event) {
    const link = event.target?.closest?.('#app-rail a[href], #app-dock a[href]');
    if (!link) return null;
    try {
      const url = new URL(link.href, window.location.href);
      return decide(url) ? viewOf(url.pathname) : null;
    } catch (_) {
      return null;
    }
  }

  let hoverTimer = null;
  function onPointerDown(event) {
    const name = intentTarget(event);
    if (name) prefetchView(name);
  }
  function onPointerOver(event) {
    window.clearTimeout(hoverTimer);
    const name = intentTarget(event);
    if (name) hoverTimer = window.setTimeout(() => prefetchView(name), HOVER_INTENT_MS);
  }

  // A view whose first load ended in its error state reads again when the
  // live stream next connects, once per connect: a mount that fails again
  // waits for the connect after.
  function onConnection(state) {
    const connected = !!state?.connected;
    if (connected && !wasConnected) connectSerial += 1;
    wasConnected = connected;
    if (!connected || rereadConnect === connectSerial) return;
    if (rereadFailed()) rereadConnect = connectSerial;
  }

  // True when the failed view is being mounted again. A link that came back
  // is told twice, by the stream and as the page's return, and is one mount.
  let rereading = false;
  function rereadFailed() {
    if (!active || window.solMoves.current() || rereading) return false;
    const view = window.SolViews?.current();
    // The view on the page, or the one whose mount itself failed (its
    // fragment or code never arrived).
    const name = view ? view.name : viewOf(window.location.pathname);
    const failed = view ? view.state === 'error' && !view.rereadsItself : isPilot(name);
    if (!failed) return false;
    const app = knownApp(name);
    if (!app) return false;
    rereading = true;
    performance.mark('router:reread', { detail: { view: name } });
    window.mountWorkspaceFragment(app.workspace_url, {
      appName: name,
      fragmentText: fragments.get(name)?.text,
      again: 'connected'
    }).catch(() => {}).then(() => { rereading = false; });
    return true;
  }

  // Turned on once the page's first view is a pilot view and mounted.
  function start(name, fragmentText) {
    if (active || !isPilot(name)) return;
    active = true;
    mountedPath = window.location.pathname;
    entryId = window.history.state?.solRoute?.id || newEntryId();
    position = window.history.state?.solRoute?.at ?? 0;
    window.history.replaceState(stateWith(entryId, window.history.state?.solRoute?.owner || 'router'), '');
    // The page's first script knows the number, also of an entry the browser emptied.
    position = window.history.state?.solRoute?.at ?? position;
    drawnHref = window.location.href;
    drawnDay = window.JournalClock.today();
    window.solPlaces?.start({ view: name, entry: entryId, at: position });
    document.addEventListener('click', onClick);
    document.addEventListener('focusin', onBeforeChange);
    document.addEventListener('beforeinput', onBeforeChange);
    document.addEventListener('input', onChange);
    if ('scrollRestoration' in window.history) window.history.scrollRestoration = 'manual';
    if (typeof fragmentText === 'string') fragments.set(name, { text: fragmentText });
    window.solBackHost?.changed();
    document.addEventListener('pointerdown', onPointerDown, { passive: true });
    document.addEventListener('pointerover', onPointerOver, { passive: true });
    window.addEventListener('pointerdown', onPress, { capture: true, passive: true });
    window.addEventListener('pointerup', onRelease, { capture: true, passive: true });
    window.addEventListener('pointercancel', onRelease, { capture: true, passive: true });
    window.addEventListener('mousedown', onRootMouseDown, { capture: true });
    window.appEvents?.onConnectionState?.(onConnection);
    window.solContinuity.onReturn(rereadFailed);
    window.solContinuity.onReturn(renew);
  }

  // The fragment a mount used, kept for the next move to that view: it is
  // this build's code, and a page on another build loads a new page anyway.
  function keepFragment(name, text) {
    if (isPilot(name) && typeof text === 'string') {
      fragments.set(name, { text });
      prefetched.delete(name);
    }
  }

  // From here on, and not from `start`: a view that opens the page adds its own
  // listener before that, and the router has to hear a back first.
  window.addEventListener('popstate', onPopState);

  // On every page of the journal, so one off the view contract holds its links
  // too. On the window: before anything else on the page hears it, and after the
  // view has had its own turn.
  window.addEventListener('click', onAway, { capture: true });
  window.addEventListener('click', onLeave);

  window.solRouter = {
    start,
    navigate,
    openView,
    returnTo,
    back,
    backState,
    holdBack,
    confirmLoss,
    sameJournal,
    journalCheck,
    awaitBack,
    mayLoad,
    mayMount,
    // By itself, so only with nothing unfinished in the page.
    startOver: () => startOver(viewNow(), { pressed: false }),
    // The view on the page is about to be put there once more (mount-workspace.js).
    mountsAgain: () => window.solPlaces?.mountsAgain({ href: drawnHref, entry: entryId, at: position }),
    renew,
    moveInView,
    openDay,
    viewEntry,
    watchLoading,
    placed,
    keepFragment,
    isActive: () => active,
    tookBack,
    arrival: () => arrivalMode,
    // For tests and the leak check.
    held: () => ({
      scrolls: scrolls.size,
      fragments: fragments.size,
      // What each kept fragment record holds, by field.
      records: [...fragments.values()].map((record) => Object.keys(record).filter((key) => record[key] !== null).sort().join(',')),
      active,
      mountedPath,
      entryId
    })
  };
})();
