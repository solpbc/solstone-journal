// SPDX-License-Identifier: AGPL-3.0-only
// Copyright (c) 2026 sol pbc

// Where the owner was in each view, and the way back from a link.
//
// A view takes part with `ctx.keep({ save, blocks })` (views.js). As another
// view takes the page, the shell keeps one place for the view that goes: its
// address, what `save()` answers, and the row and the control the owner was on.
// The menu opens that place again. A link opens exactly what it names, and the
// view it was followed from becomes the origin, whose place the return button
// opens. A view that doesn't take part opens at its root.
//
// All of it is in this page's memory and nowhere else. It ends with the page,
// with the owner's access, and when another journal answers.
(function () {
  const FOLLOW_MS = 10000;
  const LOAD_MS = 1000;
  const QUIET_MS = 2000;
  const OWNER_INPUT = ['wheel', 'touchstart', 'pointerdown', 'keydown'];

  // One per view: the last one the owner left, or an older one that still holds
  // unfinished work.
  const stored = new Map();
  // This page's history entries: where each stands, how it was opened, and the
  // origin that was showing there.
  const trail = new Map();
  let origin = null;
  // The view on the page: the place it was opened with, whether it has drawn since,
  // whether leaving it replaces the view's stored place, and the list a detail was
  // opened from.
  let on = null;
  let lastFocus = null;
  let follow = null;

  const main = () => document.getElementById('main-content');
  const labelOf = (view) => (window.solShellData?.apps || []).find((app) => app.name === view)?.label || view;
  const hooks = () => window.SolViews?.current()?.ctx.kept || null;
  // Nothing in it is unsaved any more once the journal has what all of it went with.
  const unfinishedIn = (place) => !!place?.unfinished && window.SolWrites?.standing(place.out) !== 'saved';
  // Opened with a place that it hasn't drawn yet, or couldn't. That place is still
  // all there is of where the owner was, and of what they had in hand.
  const undrawn = () => {
    const view = window.SolViews?.current();
    return !!on?.place && !on.drew && (!view || view.state === null || view.state === 'error');
  };
  // The owner can have begun something in it all the same. That is newer, and has the
  // view's old place in it: `save()` carries that until the view has drawn it.
  const typedEarly = (about) => {
    const saved = ask('save', about);
    return saved === FAILED || saved?.unfinished ? saved : null;
  };
  // A visit takes over the view's stored place, unless unfinished work is waiting
  // there that this visit wasn't opened with.
  const takesOver = (kept, place) => (kept === place || !unfinishedIn(kept)) && (place ? place.own : true);

  // ---- keeping

  // What a hook answered, null, or FAILED: then nobody knows what the view holds,
  // and the owner is asked before it goes.
  const FAILED = Object.freeze({});

  function ask(name, about) {
    const fn = hooks()?.[name];
    if (typeof fn !== 'function') return null;
    try {
      const answer = fn(about) || null;
      if (name === 'save') JSON.stringify(answer?.state);
      return answer;
    } catch (error) {
      window.logError?.(error, { context: 'view-place', view: on?.view });
      return FAILED;
    }
  }

  function positionOf(value) {
    const { at, of } = value || {};
    return Number.isInteger(at) && Number.isInteger(of) && at >= 1 && at <= of ? { at, of } : null;
  }

  const stateText = (state) => (state === undefined || state === null ? null : JSON.stringify(state) ?? null);

  // A copy each time, so nothing a view does to it changes what is kept.
  const stateIn = (place) => (place?.state ? JSON.parse(place.state) : null);

  const rows = () => Array.from(main()?.querySelectorAll('[data-place]') || []);
  const rowOf = (key) => rows().find((row) => row.getAttribute('data-place') === key) || null;

  // The element that scrolls `node`, or null for the page itself. `fixed` when
  // something on the way stays put as that scrolls, as a sticky panel does.
  function scrollerOf(node) {
    let fixed = false;
    for (let at = node; at && at !== document.body && at !== document.documentElement; at = at.parentElement) {
      const style = window.getComputedStyle(at);
      if (at !== node && /^(auto|scroll)$/.test(style.overflowY) && at.scrollHeight > at.clientHeight) return { box: at, fixed };
      if (/^(fixed|sticky)$/.test(style.position)) fixed = true;
    }
    return { box: null, fixed };
  }

  // Folded away, or in a tab that isn't showing, a row has no size and stands
  // nowhere.
  function drawnAt(row) {
    const rect = row.getBoundingClientRect?.();
    return rect && (rect.width || rect.height) ? rect : null;
  }

  // Where the window begins and ends for `node`, within what scrolls around it. It
  // ends where the browser stops too when the keyboard reaches a control: short of
  // the dock, with room for the ring around it.
  function edgesFor(node) {
    const page = window.getComputedStyle(document.documentElement);
    const around = scrollerOf(node).box?.getBoundingClientRect();
    return {
      top: Math.max(parseFloat(page.scrollPaddingTop) || 0, around?.top ?? 0),
      bottom: Math.min(window.innerHeight - (parseFloat(page.scrollPaddingBottom) || 0), around?.bottom ?? Infinity)
    };
  }

  // On the screen, and in what scrolls around it: some of it, or the `whole` of it.
  function inSight(node, whole = false) {
    const rect = node && drawnAt(node);
    if (!rect) return false;
    const { top, bottom } = edgesFor(node);
    return whole ? rect.top >= top - 1 && rect.bottom <= bottom + 1 : rect.bottom > top && rect.top < bottom;
  }

  const topOf = (node, box) => node.getBoundingClientRect().top - (box ? box.getBoundingClientRect().top : 0);

  // One row for each thing that scrolls: the one the owner was on, when it is in
  // view, and otherwise the first one in view.
  function rowsInView(mine) {
    if (typeof window.getComputedStyle !== 'function') return [];
    const found = new Map();
    const byParent = new Map();
    for (const row of rows()) {
      const rect = drawnAt(row);
      if (!rect) continue;
      let scroller = byParent.get(row.parentElement);
      if (!scroller) byParent.set(row.parentElement, (scroller = scrollerOf(row)));
      const { box, fixed } = scroller;
      if (fixed || (found.has(box) && row !== mine)) continue;
      const top = topOf(row, box);
      const height = box ? box.clientHeight : window.innerHeight;
      if (top + rect.height <= 0 || top >= height) continue;
      found.set(box, { key: row.getAttribute('data-place'), top });
    }
    return [...found.values()];
  }

  const boxes = () => Array.from(main()?.querySelectorAll('[data-place-scroll]') || []);

  function controlOf(node) {
    if (!node || !main()?.contains(node)) return null;
    const row = node.closest('[data-place]')?.getAttribute('data-place') ?? null;
    const part = node.closest('[data-place-part]')?.getAttribute('data-place-part') ?? null;
    return row === null && part === null ? null : { row, part };
  }

  // The place of the view that is about to go, or null when it doesn't take
  // part. `anchor` is what the owner pressed to leave.
  function capture({ href, entry, at, anchor }) {
    if (!on || !(undrawn() || (window.SolViews?.current() && hooks()))) return null;
    let place;
    if (undrawn() && [null, FAILED].includes(typedEarly())) {
      place = Object.assign({}, on.place, { entry, at });
    } else {
      const saved = ask('save') || {};
      const url = new URL(typeof saved.href === 'string' ? saved.href : href, window.location.href);
      const pressed = anchor && main()?.contains(anchor) ? anchor : lastFocus;
      const control = controlOf(pressed);
      place = {
        view: on.view,
        href: url.pathname + url.search + url.hash,
        entry,
        at,
        state: stateText(saved.state),
        returnLabel: saved.returnLabel,
        position: positionOf(saved.position),
        unfinished: !!saved.unfinished,
        out: saved.out || null,
        rows: rowsInView(pressed?.closest?.('[data-place]') || null),
        boxes: boxes().map((box) => ({ name: box.getAttribute('data-place-scroll'), top: box.scrollTop })),
        control,
        seen: !!control && inSight(pressed),
        whole: !!control && inSight(pressed, true),
        y: window.scrollY || 0
      };
    }
    place.own = on.own;
    place.parent = on.parent;
    return place;
  }

  // ---- the trail

  const showing = (record) => (record && !record.ended ? record : null);

  // A view keeps one unfinished place, and this is a second one: the way back to it is
  // all there is of it. That stays, wherever the browser goes, until the place is opened
  // or the owner has let it go.
  const onlyIn = (from) => !!showing(from) && !from.place.own && unfinishedIn(from.place);

  const letGo = (place) => Object.assign(place, { state: null, unfinished: false });

  function endOrigin() {
    if (origin) {
      origin.ended = true;
      origin.place = null;
    }
    origin = null;
  }

  // The browser is on an entry of before. It is counted from now on, also one that
  // wasn't, or whose number was forgotten: the next link is followed from it. How the
  // owner came to one that wasn't isn't known, so it has no way back.
  function stand(entry, at, place = null) {
    const record = trail.get(entry);
    if (!onlyIn(origin) || origin.place === place) origin = showing(record?.origin);
    if (entry) trail.set(entry, { ...record, at, via: record?.via ?? null, origin: record?.origin ?? null });
  }

  // The page has changed hands. `left` is the place of the view that went, and
  // `place` the one the new view was opened with.
  function turn({ view, mode, intent, place = null, left = null, entry, at, sameView = false, today = false }) {
    // An entry left again is as the owner has it now, also for a page further on that
    // was opened from it before. The page can have been given another entry since it was
    // opened there, or have gone on by itself: what was unfinished then is on the page, or
    // done, and the way back still leads where its link was.
    if (left) trail.forEach((record) => {
      const from = showing(record.origin);
      if (!from || from.place.view !== left.view) return;
      if (from.place.entry === left.entry) from.place = left;
      else if (from.place === on?.place && from.place !== place && unfinishedIn(from.place)) {
        // The view's own work goes on: the way back leads to it, wherever it is by now.
        if (left.own && left.unfinished) from.place = left;
        else letGo(from.place);
      }
    });
    // Opened afresh where it is: what it was opened with was asked about, and let go.
    if (!left && sameView && place !== on?.place && unfinishedIn(on?.place)) letGo(on.place);
    if (mode === 'pop') {
      if (intent === 'return' && trail.has(entry)) trail.get(entry).via = intent;
      stand(entry, at, place);
    } else {
      if (mode === 'push') trail.forEach((record, id) => { if (record.at >= at) trail.delete(id); });
      // The list a detail was opened from is a return too, and not to the origin.
      // What the menu's question was about is let go with it, from every way back there is.
      if (intent === 'menu' && onlyIn(origin)) letGo(origin.place);
      if (intent === 'menu' || (intent === 'return' && !(onlyIn(origin) && origin.place !== place))) endOrigin();
      else if (intent === 'link' && left && !sameView && !origin) {
        origin = { view: left.view, place: left, ended: false };
      }
      trail.set(entry, { ...(mode === 'push' ? { via: intent } : { via: null, ...trail.get(entry) }), at, origin });
    }
    if (left && !sameView && left.own) stored.set(left.view, left);
    // A second one stays only as the way back that its link has just made. Left any other
    // way it was asked about, and the owner let it go, from every way back there is.
    else if (left && !sameView && left.unfinished && !(mode === 'push' && origin?.place === left)) letGo(left);
    lastFocus = null;
    if (sameView && today && on?.own && left?.unfinished) {
      // Today's own link opens it again, as after a visit to another view. With an
      // older one kept already, the owner was asked about this one and let it go.
      stored.set(view, left);
      on = { view, own: false, place: null, parent: null };
    } else if (sameView) {
      // The list stays kept while a detail of the same view is open. A draft in
      // it was asked about, and the owner let it go.
      if (left?.unfinished) letGo(left);
      // From a second visit to one of today's pages, today still leads to the first.
      const parent = place ? place.parent : on?.parent || (today && on && !on.own ? null : left);
      on = { view, own: (place || !on || on.own) && takesOver(stored.get(view), place), place, parent: parent || null };
    } else {
      on = { view, own: takesOver(stored.get(view), place), place, parent: place?.parent || null };
      settle();
    }
    // From here on the view itself knows where the owner is. It is kept again
    // when it goes, and until then a back to its entry is its own.
    if (on.own) stored.delete(view);
    if (unfinishedIn(on.place)) stir();
    else arm();
    showReturn();
  }

  // An entry the view on the page made, or a day it took in place.
  function step({ mode, intent = 'view', entry, at }) {
    if (!entry) return;
    if (mode === 'pop') {
      stand(entry, at);
    } else {
      if (mode === 'push') trail.forEach((record, id) => { if (record.at >= at) trail.delete(id); });
      // The list can also take the place of the item itself, as after a delete.
      const list = intent === 'back' ? listBehind(mode === 'push' ? at - 1 : at) : null;
      const record = mode === 'push' ? { via: intent, own: true } : { via: null, ...trail.get(entry) };
      trail.set(entry, { ...record, at, origin, ...(list && { via: 'back', list }) });
    }
    arm();
    showReturn();
  }

  function start({ view, entry, at }) {
    trail.set(entry, { at, via: null, origin: null });
    on = { view, own: true, place: null, parent: null };
  }

  // The place kept at a history entry, for a back or a forward to it.
  function atEntry(view, entry) {
    if (!entry) return null;
    return [origin?.place, on?.parent, stored.get(view)]
      .find((place) => place && place.view === view && place.entry === entry) || null;
  }

  // What the menu opens. Today always opens today. A view on the page that couldn't
  // draw its place is opened there again.
  const forMenu = (view) => (view === 'home' ? null : stored.get(view) || (on?.view === view && undrawn() ? on.place : null));

  // The place a link goes back to, when it names just that address: the origin,
  // the list the detail on the page was opened from, or from today and from More the
  // work left unfinished on another of today's pages.
  function backAt(address) {
    return [origin?.place, on?.parent, (on?.view === 'home' && !on.own) || on?.view === 'more' ? stored.get('home') : null]
      .find((place) => place?.href === address) || null;
  }

  // The last link the owner followed, and the entry it was pressed on, or null when there
  // is none since they last used the menu or the way back. Days, tabs and filters they went
  // through on the way don't count, and neither does an item they left for its list.
  function lastLink(at) {
    const byStep = new Map([...trail].map(([entry, record]) => [record.at, { entry, ...record }]));
    for (let step = at; byStep.has(step); step -= 1) {
      const { via, own, list } = byStep.get(step);
      if (via === 'link') return byStep.has(step - 1) ? { own, pressed: byStep.get(step - 1) } : null;
      const back = via === 'back' && trail.get(list)?.at;
      if (Number.isInteger(back) && back < step) step = back + 1;
      else if (via !== 'view' && via !== 'step' && via !== 'back') return null;
    }
    return null;
  }

  // The entry a view's list was on when the owner opened an item from it, however many
  // of its items they went through since. A link from another view is not the list's.
  function listBehind(at) {
    let list = null;
    for (let link = lastLink(at); link?.own; link = lastLink(link.pressed.at)) list = link.pressed.entry;
    return list;
  }

  // Where that last link was pressed, as a step in the history, or null.
  const linkFrom = (at) => lastLink(at)?.pressed.at ?? null;

  // The browser went to an entry that isn't counted from this page's: how far it is to
  // any of those before isn't known.
  const lost = () => trail.forEach((record) => { record.at = null; });

  const standsAt = (place) => trail.get(place.entry)?.at === place.at;
  const isOrigin = (place) => !!place && origin?.place === place;

  // Drawn above the view, and in the head of a sheet that covers that one. Such a
  // head has an element marked `data-view-return`, whether or not there is a way
  // back, and its view calls `ctx.showReturn` each time it has drawn it.
  function showReturn() {
    window.solBackHost?.changed();
    const detour = origin ? {
      view: origin.view,
      label: origin.place.returnLabel || labelOf(origin.view),
      position: origin.place.position,
      onReturn: () => window.solRouter.returnTo(origin?.place)
    } : null;
    for (const slot of document.querySelectorAll('#view-return, [data-view-return]')) window.SolReturn?.render?.(slot, detour);
  }

  // ---- what would be lost

  const pageHolds = new Set();

  // Work that a view started and that goes on without it: only a whole page load
  // stops it. `fn` answers as `blocks` does.
  function holdPage(fn) {
    if (over) return () => {};
    takeAgreed();
    pageHolds.add(fn);
    arm();
    // What it was about can be unsaved in the view again.
    return () => { if (pageHolds.delete(fn)) stir(); };
  }

  // One that can't say is asked about, as a view's own is.
  function heldNow(past = []) {
    for (const fn of pageHolds) {
      if (past.includes(fn)) continue;
      let held = true;
      try {
        held = fn();
      } catch (error) {
        window.logError?.(error, { context: 'view-place', view: on?.view });
      }
      if (held) return Object.assign({ hold: fn }, held === true ? {} : held);
    }
    return null;
  }

  // For a load or a close that doesn't come from here, the browser asks its own
  // question, about the same work as this page would. That is looked at as the page
  // goes, so what was searched for, or is saved by then, asks nothing. It listens only
  // while there can be such work, because an older browser doesn't keep a page that
  // listens for Back: from the first thing the owner does, or the answer to a change,
  // until it is quiet and there is nothing.
  let armed = false;
  let stirred = false;
  let quiet = null;
  // The journal was left. Nothing holds this page back any more, whatever still comes.
  let over = false;
  let agreed = null;
  function takeAgreed() {
    const was = agreed !== null;
    window.clearTimeout(agreed);
    agreed = null;
    return was;
  }
  let outside = false;
  function onUnload(event) {
    if (outside || takeAgreed()) return;
    if (risk({ whole: true, going: true })) event.preventDefault();
  }
  function arm() {
    const due = !over && (pageHolds.size > 0 || stirred || [origin?.place, ...stored.values()].some(unfinishedIn));
    if (armed === due) return;
    armed = due;
    takeAgreed();
    // Before a view's own, which can send off what this asks about.
    window[armed ? 'addEventListener' : 'removeEventListener']('beforeunload', onUnload, true);
  }
  function settle() {
    window.clearTimeout(quiet);
    quiet = null;
    stirred = false;
  }
  function stir() {
    if (over) return;
    settle();
    stirred = true;
    quiet = window.setTimeout(() => {
      quiet = null;
      // What a view would send off as the page goes counts here: it can still be refused.
      stirred = !!risk({ whole: true });
      arm();
    }, QUIET_MS);
    arm();
  }
  function touch(event) {
    if (event.repeat) return;
    // A yes was for what there was then. A field that is left can say so late.
    if (event.type !== 'change') takeAgreed();
    if ((event.type === 'keydown' && event.key !== 'Enter') || event.target?.closest?.('a[href]')) return;
    stir();
  }

  // The owner has said yes to the load that comes now. It is used once. When that load
  // never came, the yes ends with the next thing the owner does, or by itself.
  function loadAgreed() {
    if (!armed) return;
    takeAgreed();
    agreed = window.setTimeout(takeAgreed, LOAD_MS);
  }

  // `open` hands a link to the app around the page, which opens it somewhere else. This
  // page stays, and the owner has agreed to nothing, so only what the browser says
  // within that call goes unasked.
  function handOver(open) {
    outside = true;
    try {
      open();
    } finally {
      outside = false;
    }
  }

  // Null, or the question to ask before a move. `key` says what it was asked about,
  // and `place` is the one the move opens.
  // `past`: what the owner has agreed to lose already, so what else there is comes next.
  // `again`: the view is mounted once more where it is, with what it holds.
  // `going`: the whole page is on its way out now, and what a view sends as it goes with it.
  function risk({ whole = false, going = false, again = false, intent = null, sameView = false, place = null, today = false, past = [] } = {}) {
    if (over) return null;
    const blocked = !past.includes('blocks') && ask('blocks');
    const question = (value, key) => Object.assign({ key }, value === true ? {} : value);
    if (blocked) return question(blocked, 'blocks');
    const about = { whole: whole && !going };
    const saved = undrawn() ? typedEarly(about) || on.place : ask('save', about);
    if (saved === FAILED && !past.includes('blocks')) return { key: 'blocks' };
    const unsaved = unfinishedIn(saved);
    if (whole) {
      const held = heldNow(past);
      if (held) return question(held, 'page');
      if (past.includes('whole')) return null;
      if (unsaved || unfinishedIn(origin?.place)
        || [...stored.values()].some(unfinishedIn)) return { key: 'whole' };
      return null;
    }
    if (again) return null;
    // The view keeps one place, and this would mount it at another. Today keeps
    // what one of its other pages holds.
    if (unsaved && sameView && !(today && on?.own) && !(place && place === on?.place) && !past.includes('same')) return { key: 'same' };
    // One view holds one unfinished place. This visit would make a second. A yes to the
    // question above was about the same work.
    if (unsaved && on && !on.own && !(intent === 'link' && !origin) && !past.includes('second') && !past.includes('same')) return { key: 'second' };
    if (intent === 'menu' && !past.includes('origin') && onlyIn(origin)) return { key: 'origin' };
    return null;
  }

  // The views with work waiting, for the menu to say so: a name and a position,
  // never what is in it. Today in the menu opens today, so work on another of its
  // pages comes with the address that leads there.
  function unfinished() {
    return [...stored.values()]
      .filter((place) => place.view !== on?.view && unfinishedIn(place))
      .map(({ view, position, href }) => ({ view, position, ...(view === 'home' && { href }) }));
  }

  // ---- putting the owner back

  function release() {
    follow?.();
    follow = null;
  }

  function scrollBox(box, by) {
    if (Math.abs(by) < 1) return;
    if (box) box.scrollTop += by;
    else window.scrollBy(0, by);
  }

  // Focus is still where the move put it, so moving it on takes it from nobody.
  function focusIsFree() {
    const active = document.activeElement;
    return !active || active === document.body || active === main() || /^H[12]$/.test(active.tagName);
  }

  function focusControl({ row, part }) {
    const within = row === null ? main() : rowOf(row);
    if (!within) return false;
    // A control can be there twice, once for each layout: the one that is shown.
    const named = part === null ? [] : Array.from(within.querySelectorAll('[data-place-part]'))
      .filter((node) => node.getAttribute('data-place-part') === part);
    const target = named.find((node) => window.SolFocus?.isShown(node)) || named[0] || (row === null ? null : within);
    if (!target) return false;
    target.focus({ preventScroll: true });
    if (document.activeElement !== target) {
      target.setAttribute('tabindex', '-1');
      target.focus({ preventScroll: true });
    }
    return document.activeElement === target;
  }

  // What scrolls around it moves first, and the page only when that isn't enough. One
  // that was `whole` is whole again. From below, the page moves no further than it
  // takes. From above, a heading that stays put could cover it there, so it comes to
  // the middle.
  function showControl(node, whole) {
    if (inSight(node, whole)) return;
    const { box } = scrollerOf(node);
    if (box && !inSight(node)) scrollBox(box, topOf(node, box) - (box.clientHeight - node.getBoundingClientRect().height) / 2);
    if (!inSight(node, whole)) node.scrollIntoView({ block: node.getBoundingClientRect().top < edgesFor(node).top ? 'center' : 'nearest' });
  }

  function put(place) {
    // A row of the page that is there, even folded away, says where it stands. With
    // none left, the page goes back as far down as it was.
    let known = false;
    for (const { key, top } of place.rows) {
      const row = rowOf(key);
      if (!row) continue;
      const { box } = scrollerOf(row);
      if (!box) known = true;
      if (drawnAt(row)) scrollBox(box, topOf(row, box) - top);
    }
    for (const box of boxes()) {
      const kept = place.boxes.find(({ name }) => name === box.getAttribute('data-place-scroll'));
      if (kept && !place.rows.some(({ key }) => { const row = rowOf(key); return row && box.contains(row); })) box.scrollTop = kept.top;
    }
    if (!known) window.scrollTo(0, place.y);
  }

  // The scroll alone, for the first frame of a view that has drawn already.
  function putScroll() {
    if (on?.place) put(on.place);
  }

  // The view has drawn (views.js). From here on it holds what the owner has.
  function drew(view) {
    if (on?.view !== view) return;
    on.drew = true;
    // Words that were on their way as it was left can be back in it, refused.
    if (on.place?.state) stir();
  }

  // The view is about to be mounted again where it is. What it holds now goes with it.
  // One that never drew holds the place it was opened with, or what the owner began in
  // it all the same.
  function mountsAgain(stands) {
    if (!on || !hooks() || (undrawn() && [null, FAILED].includes(typedEarly()))) return;
    Object.assign(on, { place: capture(stands), drew: false });
    if (unfinishedIn(on.place)) stir();
  }

  // Puts back the scroll and the focus of the place the view on the page was
  // opened with. A row can be drawn long after the view is ready, or be drawn
  // again, so it is followed until the owner does something or the time is up.
  // False when there is nothing to put back.
  function restore() {
    release();
    const place = on?.place;
    if (!place) return false;
    let due = place.control;
    let frame = null;
    const position = () => {
      put(place);
      if (due && focusIsFree() && focusControl(due)) due = null;
      // Its row can be longer now: on a page of another width, where it can scroll in
      // another box too, or with a line that the journal has added.
      if (place.seen && !due && !focusIsFree()) showControl(document.activeElement, place.whole);
    };
    // WebKit can adjust both the pane and the page as the newly drawn rows
    // settle, after the observer ran. Check the two together on the next paint.
    const apply = () => {
      position();
      if (place.boxes.length && frame === null && window.requestAnimationFrame) {
        frame = window.requestAnimationFrame(() => {
          frame = null;
          position();
        });
      }
    };
    apply();
    const watching = [];
    if (typeof window.MutationObserver === 'function') {
      const drawn = new window.MutationObserver(apply);
      drawn.observe(main(), { childList: true, subtree: true });
      watching.push(drawn);
    }
    if (typeof window.ResizeObserver === 'function') {
      const grown = new window.ResizeObserver(apply);
      grown.observe(main());
      watching.push(grown);
    }
    const timer = window.setTimeout(() => {
      // A view may still be reading the row to focus. Owner input and
      // navigation still stop following it, even while that read is out.
      const pending = due && ask('restoring', due);
      if (!pending?.then) return release();
      const finish = () => { if (follow === stop) release(); };
      pending.then(finish, finish);
    }, FOLLOW_MS);
    OWNER_INPUT.forEach((type) => window.addEventListener(type, release, { capture: true, passive: true }));
    const stop = () => {
      if (frame !== null) window.cancelAnimationFrame(frame);
      watching.forEach((observer) => observer.disconnect());
      window.clearTimeout(timer);
      OWNER_INPUT.forEach((type) => window.removeEventListener(type, release, true));
    };
    follow = stop;
    return true;
  }

  // The view was mounted again where it is: a failed one, tried again.
  function mountedAgain() {
    const view = window.SolViews.current();
    if (!on?.place || view?.name !== on.view) return;
    window.SolViews.whenReady(view).then(() => { if (window.SolViews.current() === view) restore(); });
  }

  // The journal was left (dashboard-lock.js). The page is on its way out, and the
  // view on it keeps nothing more.
  function clear() {
    over = true;
    settle();
    release();
    stored.clear();
    endOrigin();
    trail.forEach((record) => { record.origin = null; });
    pageHolds.clear();
    lastFocus = null;
    if (on) Object.assign(on, { place: null, parent: null });
    arm();
    const view = window.SolViews?.current();
    if (view) Object.assign(view.ctx, { place: null, placeControl: null, placeOut: null, kept: null, keep() {} });
    showReturn();
  }
  window.addEventListener('sol-dashboard-journal-left', clear);

  // Safari gives no focus to a button or a link that is pressed, so a press counts
  // as well.
  const CONTROL = 'a, button, input, select, textarea, summary, [tabindex], [contenteditable]';
  const onControl = (event) => {
    const control = event.type === 'click' ? event.target?.closest?.(CONTROL) : event.target;
    if (control && main()?.contains(control)) lastFocus = control;
  };
  document.addEventListener('focusin', onControl);
  document.addEventListener('click', onControl, true);
  for (const type of ['input', 'change', 'drop', 'click', 'keydown']) document.addEventListener(type, touch, true);
  for (const type of ['sol:change-answered', 'sol:change-read']) window.addEventListener(type, stir);
  window.addEventListener('sol-dashboard-pin-needed', release);

  window.solPlaces = {
    start,
    capture,
    turn,
    step,
    atEntry,
    forMenu,
    backAt,
    linkFrom,
    lost,
    standsAt,
    isOrigin,
    showReturn,
    stateIn,
    // What the view being mounted was opened with.
    arriving: (view) => (on?.view === view && !on.drew ? stateIn(on.place) : null),
    arrivingControl: (view) => (on?.view === view && !on.drew && on.place?.control ? { ...on.place.control } : null),
    // And what stood for its unfinished work, when all of that went with changes.
    arrivingOut: (view) => (on?.view === view && !on.drew ? on.place?.out || null : null),
    returning: () => !!origin,
    risk,
    holdPage,
    loadAgreed,
    handOver,
    unfinished,
    putScroll,
    drew,
    mountsAgain,
    restore,
    mountedAgain,
    release,
    clear,
    // For tests and the leak check: counts and view names, never what is kept.
    held: () => ({
      views: [...stored.keys()],
      unfinished: unfinished().map(({ view }) => view),
      origin: origin?.view || null,
      parent: !!on?.parent,
      entries: trail.size,
      following: !!follow
    })
  };
})();
