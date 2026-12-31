// SPDX-License-Identifier: AGPL-3.0-only
// Copyright (c) 2026 sol pbc

// The view contract.
//
//     SolViews.register(name, { needs(route, read), mount(ctx) })
//
// A view's script only registers; nothing of the view runs when the script
// loads. `mount(ctx)` draws the view into the page and returns its dispose
// function, or `{ dispose, update }` when the view can take a change of
// parameters in place (a day step) without being mounted again.
//
// `needs(route, read)` says what the view can't draw without at an address, and
// runs before the view takes the page: `await read(url, { usable })` for each.
// The view on the page stays until every one of them has given a usable answer,
// and `mount` or `update` then gets the same answers from its own reads of the
// same addresses. `usable` lists the refusals the view draws as what they are,
// such as `[404]` for a day that isn't there. Something the view can do
// without doesn't belong here: its failure would keep the view from opening.
// `route` is the address being opened, since the page's own is still the old
// one, and `route.entry` is the id of its history entry, null for a new one. A
// view that still holds what that entry showed has no need to read it again.
// `route.place` is the view's own kept state when it is opened where the owner
// left it (`ctx.keep`), so it can read far enough for that to be there.
//
// A view registered with `staged: true` reads a change of parameters itself:
// `update(params, move)` reads with `move.read`, then draws once
// `move.commit()` has said yes (moves.js).
//
// Everything a view adds to the page outside its own markup goes through
// `ctx`, which takes it all back when the view goes: listeners on the
// document or the window, timers, observers, live-stream subscriptions,
// globals, body classes and the document title. Its reads go through
// `ctx.read` and `ctx.fetch`, which end with it. A mount that throws part-way
// takes back what it had added before the throw, so trying again starts
// clean.
(function () {
  const READ_AGAIN_MS = 4000;
  const views = new Map();
  let current = null;
  let serial = 0;

  function logError(error, context) {
    if (typeof window.logError === 'function') window.logError(error, context);
    else console.error(error);
  }

  function routeOf(loc) {
    loc = loc || {};
    const parts = String(loc.pathname || '').split('/');
    const view = parts[1] === 'app' && parts[2] ? decodeURIComponent(parts[2]) : null;
    const segment = view && parts[3] ? decodeURIComponent(parts[3]) : null;
    return {
      view,
      pathname: loc.pathname || '',
      search: loc.search || '',
      hash: loc.hash || '',
      day: segment && /^\d{8}$/.test(segment) ? segment : null
    };
  }

  // Listeners are kept per target, type and phase, so adding the same
  // function twice is one listener, as the browser counts it.
  function listenerKey(type, options) {
    const capture = typeof options === 'boolean' ? options : !!options?.capture;
    return `${type}\u0000${capture ? 1 : 0}`;
  }

  function createContext(name, route) {
    const abort = window.SolStore.createAbort();
    const reads = window.SolStore.scope(abort.signal);
    const listeners = new Map();
    const timeouts = new Set();
    const intervals = new Set();
    const observers = new Set();
    const undo = [];
    const bodyClasses = new Set();
    const titleBefore = typeof document !== 'undefined' ? document.title : '';
    let titleSet = null;
    let disposed = false;

    const ctx = {
      view: name,
      route,
      // The state `save()` gave when the owner left, or null when the view is
      // opened afresh, as a link to something named does.
      place: window.solPlaces?.arriving(name) ?? null,
      // Which row and control to reveal, even if the link didn't take focus.
      placeControl: window.solPlaces?.arrivingControl?.(name) ?? null,
      // The `out` it gave with that.
      placeOut: window.solPlaces?.arrivingOut?.(name) ?? null,
      kept: null,
      signal: abort.signal,
      get disposed() { return disposed; },

      on(target, type, listener, options) {
        if (disposed || !target || typeof target.addEventListener !== 'function') return () => {};
        // A view hears of a back only when it is to an entry of its own.
        // Nor before this journal is known to be the one that answers (router.js).
        const fn = target === window && (type === 'popstate' || type === 'hashchange')
          ? (event) => {
            if (window.solRouter?.tookBack?.(event)) return;
            const tell = () => { if (!disposed) listener.call(target, event); };
            if (!window.solRouter?.awaitBack?.(event, tell)) tell();
          }
          : listener;
        target.addEventListener(type, fn, options);
        let byTarget = listeners.get(target);
        if (!byTarget) listeners.set(target, (byTarget = new Map()));
        const key = listenerKey(type, options);
        let fns = byTarget.get(key);
        if (!fns) byTarget.set(key, (fns = new Map()));
        fns.set(fn, options);
        return () => {
          target.removeEventListener?.(type, fn, options);
          fns.delete(fn);
        };
      },

      // Those changes can end while the view is up again, and what it read before that can
      // be from before them. `read` is called once the last of them has ended, and again a
      // while later for as long as it answers false.
      whenSent(read) {
        const going = (ctx.placeOut || []).filter((one) => window.SolWrites.standing([one]) === 'going');
        if (!going.length) return;
        const look = async () => {
          if (!disposed && ctx.placeOut && (await read()) === false) ctx.setTimeout(look, READ_AGAIN_MS);
        };
        void window.SolWrites.ended(going).then(look);
      },

      setTimeout(fn, ms, ...args) {
        if (disposed) return 0;
        const id = window.setTimeout(() => {
          timeouts.delete(id);
          fn(...args);
        }, ms);
        timeouts.add(id);
        return id;
      },
      clearTimeout(id) {
        timeouts.delete(id);
        window.clearTimeout(id);
      },
      setInterval(fn, ms, ...args) {
        if (disposed) return 0;
        const id = window.setInterval(fn, ms, ...args);
        intervals.add(id);
        return id;
      },
      clearInterval(id) {
        intervals.delete(id);
        window.clearInterval(id);
      },
      // Runs while the page is in view (AppServices.visibleInterval).
      visibleInterval(fn, ms) {
        if (disposed) return () => {};
        const stop = window.AppServices?.visibleInterval?.(fn, ms);
        if (typeof stop === 'function') undo.push(stop);
        return stop || (() => {});
      },

      // Once each time the page has returned to use (continuity.js): read again
      // what is on screen. A view whose first load failed is mounted again
      // instead, unless it reads again by itself.
      onReturn(fn) {
        if (disposed) return () => {};
        const stop = window.solContinuity.onReturn(() => {
          const failed = current?.ctx === ctx && current.state === 'error' && !current.rereadsItself;
          return failed ? undefined : fn();
        });
        undo.push(stop);
        return stop;
      },

      // An observer the view created; it is disconnected with the view.
      observe(observer) {
        if (!observer) return observer;
        if (disposed) {
          observer.disconnect?.();
          return observer;
        }
        observers.add(observer);
        const disconnect = observer.disconnect;
        if (typeof disconnect === 'function') {
          observer.disconnect = function () {
            observers.delete(observer);
            return disconnect.apply(this, arguments);
          };
        }
        return observer;
      },

      // The live stream, as `appEvents` offers it. A view hears nothing while the
      // page rests (continuity.js), and reads again on the return.
      listen(tract, optionsOrFn, fn) {
        const events = window.appEvents;
        if (disposed || !events?.listen) return () => {};
        const hear = fn === undefined ? optionsOrFn : fn;
        const inUse = (...told) => { if (!window.solContinuity.resting()) hear(...told); };
        const stop = fn === undefined ? events.listen(tract, inUse) : events.listen(tract, optionsOrFn, inUse);
        if (typeof stop === 'function') undo.push(stop);
        return stop || (() => {});
      },
      onConnectionState(fn) {
        const events = window.appEvents;
        if (disposed || !events?.onConnectionState) return () => {};
        const stop = events.onConnectionState(fn);
        if (typeof stop === 'function') undo.push(stop);
        return stop || (() => {});
      },

      // A name on `window` that the view's markup or other code calls. The
      // value before the mount comes back with dispose.
      global(globalName, value) {
        if (disposed) return;
        const had = Object.prototype.hasOwnProperty.call(window, globalName);
        const before = window[globalName];
        window[globalName] = value;
        undo.push(() => {
          if (window[globalName] !== value) return;
          if (had) window[globalName] = before;
          else delete window[globalName];
        });
      },

      title(text) {
        if (disposed) return;
        titleSet = String(text);
        document.title = titleSet;
      },

      bodyClass(className, on = true) {
        if (disposed && on) return;
        document.body?.classList?.toggle(className, !!on);
        if (on) bodyClasses.add(className);
        else bodyClasses.delete(className);
      },

      // A move of the view's own: a new search, filter, facet or year. The view
      // stays as it is until `fn(move)` has something to draw and calls
      // `move.commit()` (moves.js). `url` is null for something with no address.
      // `label` names where it goes. Resolves with how it ended.
      move(url, { mode = 'push', label = null } = {}, fn) {
        if (disposed) return Promise.resolve('cancelled');
        const next = url === null ? null : new URL(url, window.location.href);
        return window.solRouter.moveInView({
          url: next,
          mode,
          label,
          onCommit() { if (next) ctx.route = routeOf(next); }
        }, fn);
      },

      // Takes part in keeping the owner's place (places.js).
      // - `save()` answers `{ state, position, href, unfinished, out }`, each optional.
      //   `state` is plain data, kept in this page's memory. Never a password, a
      //   code, a PIN, consent, a confirmation or anything already sent. It can be
      //   asked at any time and changes nothing. It is given `{ whole }`, true when a
      //   load of the whole page is what it's asked for. `out` is what the view gave
      //   as `carries` (writes.js) with the changes that all of the unfinished work went
      //   with, if it did.
      // - `restoring(control)` can return the pending read that draws that
      //   control, to keep following it until it arrives or the owner acts.
      // - `blocks()` is for work `state` can't hold: true, or `{ message, action }`,
      //   when leaving would lose it.
      // The shell puts the scroll and the focus back by the `data-place` of a row
      // and the `data-place-part` of a control in it.
      keep(hooks) {
        if (!disposed) ctx.kept = hooks;
      },
      // For a view that draws a sheet over the page: the way back goes in the
      // sheet's `[data-view-return]` as well (places.js).
      showReturn() {
        if (!disposed) window.solPlaces.showReturn();
      },
      // Asks whether to go on when a step inside the view would lose something.
      // `{ back: true }` from the view's own `popstate` (router.js).
      confirmLoss: (options) => window.solRouter.confirmLoss(Object.assign({}, options, { signal: abort.signal })),
      // For the view's own back when it reads without `ctx.move`, which waits by
      // itself: true once the journal that answers has said it is this page's. False
      // when the view has gone, or the page is on its way to another (router.js).
      sameJournal: () => window.solRouter.sameJournal(abort.signal),

      // Sends a change once. While the link is known to be lost, or the PIN is
      // needed, it isn't sent at all, and rejects at once as `not_sent`
      // (`writeOutcome`). `resumes` is for a sender that finds its own place
      // again.
      write(url, options) {
        return window.apiJson(url, Object.assign({ method: 'POST' }, options));
      },

      // The view's own history entries (a segment, a tab). They keep the
      // entry's place in the page's history, so going back and forward and
      // the scroll restore still know whose entry it is. A view that is gone
      // writes none. `{ link: true }` is for one the owner sees as another page,
      // such as a person opened from a list: a phone's Back undoes it. `{ back: true }` is for
      // the view's own way back to that list, and leaves nothing for Back to undo.
      history: {
        push(url, options) {
          if (disposed) return;
          if (window.solRouter?.viewEntry) window.solRouter.viewEntry('push', url, options);
          else window.history.pushState(null, '', url);
        },
        replace(url, options) {
          if (disposed) return;
          if (window.solRouter?.viewEntry) window.solRouter.viewEntry('replace', url, options);
          else window.history.replaceState(window.history.state, '', url);
        }
      },

      read: reads.read,
      fetch: reads.fetch,
      ready(state) { ctx.reportReady?.(state); },
      onDispose(fn) {
        if (disposed) {
          try { fn(); } catch (error) { logError(error, { context: 'view-dispose', view: name }); }
          return;
        }
        undo.push(fn);
      },

      // What the mount still holds; for tests and the leak check.
      held() {
        let listenerCount = 0;
        listeners.forEach((byTarget) => byTarget.forEach((fns) => { listenerCount += fns.size; }));
        return {
          listeners: listenerCount,
          timeouts: timeouts.size,
          intervals: intervals.size,
          observers: observers.size,
          undo: undo.length,
          bodyClasses: bodyClasses.size,
          reads: reads.inflightCount()
        };
      },

      teardown() {
        if (disposed) return;
        disposed = true;
        abort.abort();
        while (undo.length) {
          const fn = undo.pop();
          try { fn(); } catch (error) { logError(error, { context: 'view-dispose', view: name }); }
        }
        listeners.forEach((byTarget, target) => {
          byTarget.forEach((fns, key) => {
            const type = key.split('\u0000')[0];
            fns.forEach((options, fn) => target.removeEventListener?.(type, fn, options));
          });
        });
        listeners.clear();
        timeouts.forEach((id) => window.clearTimeout(id));
        timeouts.clear();
        intervals.forEach((id) => window.clearInterval(id));
        intervals.clear();
        observers.forEach((observer) => {
          try { observer.disconnect(); } catch (_) {}
        });
        observers.clear();
        bodyClasses.forEach((className) => document.body?.classList?.remove(className));
        bodyClasses.clear();
        // The next view's title is already there when a move put it.
        if (titleSet !== null && document.title === titleSet) document.title = titleBefore;
        // A write that is still out holds `ctx`. It shouldn't hold the gone page with it.
        ctx.kept = null;
      }
    };
    return ctx;
  }

  // What the view reads before it takes the page at `route`. A view from
  // another build may not say, and then `early`, its declared first reads,
  // stand in for it.
  async function needs(name, route, read, early) {
    const definition = views.get(name);
    if (typeof definition.needs === 'function') await definition.needs(route, read);
    else await Promise.all(early.map((url) => read(url)));
  }

  function register(name, definition) {
    if (!definition || typeof definition.mount !== 'function') {
      throw new Error(`View ${name} needs a mount function`);
    }
    views.set(name, definition);
  }

  function teardown(instance) {
    try {
      instance.handle?.dispose?.();
    } catch (error) {
      logError(error, { context: 'view-dispose', view: instance.name });
    }
    instance.ctx.teardown();
  }

  // What a mounted view says about its first load, or the load of a step. A
  // view that failed and later drew what it was asked for has not failed any
  // more, so nothing mounts it again over what it shows.
  function reporter(instance, report) {
    return (state) => {
      if (['content', 'empty', 'error'].includes(state)) {
        if (instance.state === null) {
          instance.state = state;
          instance.readyWaiters.splice(0).forEach((resolve) => resolve(state));
        } else if (instance.state === 'error') {
          instance.state = state;
        }
        if (state !== 'error' && current === instance) window.solPlaces?.drew(instance.name);
      }
      report(state);
    };
  }

  // Ends the view on the page, if any.
  function dispose() {
    const instance = current;
    current = null;
    if (instance) teardown(instance);
  }

  // Mounts a registered view into the page as it is now: its markup is in
  // place and the address is the view's. `reportReady` is the mount's
  // readiness report. Resolves with the mounted view, or rejects after taking
  // back whatever the mount added.
  async function mount(name, options = {}) {
    const definition = views.get(name);
    if (!definition) throw new Error(`View ${name} isn't registered`);
    dispose();
    const ctx = createContext(name, routeOf(options.location || window.location));
    const instance = {
      id: ++serial,
      name,
      ctx,
      handle: null,
      state: null,
      options,
      // A view that reads again on the stream's reconnect by itself.
      rereadsItself: !!definition.rereadsOnReconnect,
      // A view that manages its own subpaths through ctx.history and popstate.
      ownsSubpaths: !!definition.ownsSubpaths,
      staged: !!definition.staged,
      readyWaiters: []
    };
    ctx.reportReady = reporter(instance, options.reportReady || (() => {}));
    current = instance;
    try {
      const result = await definition.mount(ctx);
      instance.handle = typeof result === 'function' ? { dispose: result } : (result || {});
    } catch (error) {
      if (current === instance) current = null;
      teardown(instance);
      throw error;
    }
    if (ctx.disposed && current === instance) current = null;
    return instance;
  }

  // The view on the page takes the address it has just been given: its route,
  // and a readiness of its own.
  function turn(options) {
    const instance = current;
    instance.ctx.route = routeOf(options.location || window.location);
    instance.state = null;
    if (options.reportReady) instance.ctx.reportReady = reporter(instance, options.reportReady);
  }

  // A change of parameters the mounted view takes in place. False when the
  // view can't, and the caller mounts it again instead.
  function update(params, options = {}) {
    const instance = current;
    if (!instance || typeof instance.handle?.update !== 'function') return false;
    turn(options);
    instance.handle.update(params);
    return true;
  }

  // The same for a `staged` view, which reads first. `move.commit()` turns it.
  function updateStaged(params, move) {
    return current.handle.update(params, move);
  }

  // Resolves with the mounted view's readiness, or null after `ms`.
  function whenReady(instance, ms) {
    if (!instance) return Promise.resolve(null);
    if (instance.state !== null) return Promise.resolve(instance.state);
    return new Promise((resolve) => {
      instance.readyWaiters.push(resolve);
      if (ms !== undefined) window.setTimeout(() => resolve(null), ms);
    });
  }

  window.SolViews = {
    register,
    registered: (name) => views.has(name),
    mount,
    update,
    updateStaged,
    turn,
    needs,
    dispose,
    whenReady,
    current: () => current,
    routeOf
  };
})();
