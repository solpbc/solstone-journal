// SPDX-License-Identifier: AGPL-3.0-only
// Copyright (c) 2026 sol pbc

(function () {
  let activeMount = null;
  // What a failed view's next mount is waiting for. It ends when another view takes
  // the page.
  let waitingMount = null;
  function setMount(mount, waiting = null) {
    if (waitingMount !== waiting) waitingMount?.abort();
    waitingMount = waiting;
    activeMount = mount;
  }
  // The rest of the shell can arrive after this event. A listener that binds
  // here hears the mount already on the page, then each mount after it.
  let currentWorkspaceMount = null;

  function publishWorkspaceMount(detail) {
    currentWorkspaceMount = detail;
    document.dispatchEvent(new CustomEvent('workspace:mounted', { detail: detail }));
  }

  window.bindWorkspaceMount = function (handler) {
    document.addEventListener('workspace:mounted', handler);
    if (currentWorkspaceMount) {
      handler(new CustomEvent('workspace:mounted', { detail: currentWorkspaceMount }));
    }
  };

  // Capture this mount before starting asynchronous reads. A late completion
  // from an earlier mount cannot mark the replacement view ready.
  window.createViewReady = function (view) {
    const mount = activeMount;
    return readyReporter(mount, view);
  };

  // A view that takes a change in place (a day step) reports it ready again,
  // as a new readiness of the same mount.
  window.beginViewReady = function (view, detail) {
    setMount({ view, ready: false, detail: detail || null }, waitingMount);
    return readyReporter(activeMount, view);
  };

  // A view has been drawn, or the owner has put something in. From then on the
  // page never loads itself again because one of its files is gone.
  let inUse = false;
  document.addEventListener('input', () => { inUse = true; }, true);
  window.solPageInUse = () => inUse;

  // The app around this page asks how its view stands, once it has settled.
  const viewSettled = [];
  const tellSettled = (state) => viewSettled.splice(0).forEach((resolve) => resolve(state));
  window.solDashboardHost?.describeView(async () => {
    // router.js, once it is there, brings a page from another day to this one.
    await window.solRouter?.renew();
    if (activeMount?.ready) return window.SolViews?.current()?.state || activeMount.state;
    return new Promise((resolve) => viewSettled.push(resolve));
  });

  // The page couldn't get as far as a view, and shows its own error. A view that
  // was started speaks for itself, and may have been started again by now.
  window.failBeforeView = function () {
    if (activeMount) return;
    activeMount = { view: null, ready: true, state: 'error' };
    tellSettled('error');
  };

  function readyReporter(mount, view) {
    return function (state) {
      if (!mount || mount !== activeMount || mount.ready || mount.view !== view) return;
      if (!['content', 'empty', 'error'].includes(state)) {
        console.warn('Unknown view readiness state');
        return;
      }
      mount.ready = true;
      mount.state = state;
      if (state !== 'error') inUse = true;
      tellSettled(state);
      performance.mark('view:ready', { detail: Object.assign({ view, state }, mount.detail || {}) });
      // A fast view loads the rest of the shell here, so those bytes stay
      // out of the wait. A view still reading is caught by the boot timer.
      window.loadShellRest?.();
      window.settleEarly?.();
      if (state !== 'error') prefetchDateViewCode();
    };
  }

  // The views with a date picker name this code themselves. Bringing it into
  // the browser's cache once the page is quiet means the first of those views
  // has nothing extra to wait for. Where it's cached already, this costs no
  // request. A failure here is ignored: the view makes its own request and
  // reports its own error.
  const PREFETCH_WAIT_MS = 2000;
  let prefetchScheduled = false;

  function prefetchDateViewCode() {
    if (prefetchScheduled) return;
    prefetchScheduled = true;
    const start = () => {
      for (const path of window.__SOL_ENTRY_TABLE__?.dateViewCode || []) {
        fetch(path, { credentials: 'same-origin', priority: 'low' })
          .then((response) => response.arrayBuffer())
          .catch(() => {});
      }
    };
    if (window.requestIdleCallback) {
      window.requestIdleCallback(start, { timeout: PREFETCH_WAIT_MS });
    } else {
      setTimeout(start, PREFETCH_WAIT_MS);
    }
  }

  function getTarget(options) {
    if (options && options.target) return options.target;
    return document.getElementById('main-content');
  }

  function renderFailure(target, retry, detail) {
    if (window.SurfaceState) {
      target.innerHTML = window.SurfaceState.error({ retry: true, detail });
    } else {
      target.innerHTML =
        '<div class="surface-state surface-state--error" role="alert">' +
        `<h2 class="surface-state-heading">${window.JournalI18n.renderHtml('journal.window.shared.mount.workspace.section.heading.couldn.t.load.this.section')}</h2>` +
        `<button type="button" class="surface-state-retry">${window.JournalI18n.renderHtml('journal.window.shared.mount.workspace.button.label.try.again')}</button>` +
        '</div>';
    }
    // One press at a time. It can be pressed again when the owner said no to losing
    // something, or the journal hadn't said which one it is.
    let out = false;
    target.querySelector('.surface-state-retry')?.addEventListener('click', () => {
      if (out) return;
      out = true;
      Promise.resolve(retry()).catch(() => {}).then(() => { out = false; });
    });
  }

  function cloneScript(script) {
    const clone = document.createElement('script');
    for (const attr of script.attributes) {
      clone.setAttribute(attr.name, attr.value);
    }
    if (!script.src) {
      clone.text = script.textContent;
    }
    return clone;
  }

  // A script element shows no bytes to the page, so its bound is on the whole
  // load, set as high as the longest read bound. The largest view script
  // takes a few seconds on a weak signal.
  const SCRIPT_LOAD_BOUND_MS = 60000;

  // A script past its bound can still end, and it ends as it would have: a
  // load means its code ran (so "try again" off the contract loads the page
  // rather than run it twice), an error recovers a stale asset. This holds the
  // clone and the chain only, never the markup the script was read from.
  function afterBound(clone, chain) {
    const late = (event) => {
      clone.removeEventListener('load', late);
      clone.removeEventListener('error', late);
      if (event && event.type === 'load') chain.ran = true;
      else if (!chain.held) window.recoverFromStaleAsset?.(clone.src);
    };
    clone.addEventListener('load', late);
    clone.addEventListener('error', late);
  }

  // `place` is where the script runs, when that isn't where it stands. `failed`
  // is the element whose load failed before this one.
  function runScript(script, chain, place, failed) {
    const at = failed || place || script;
    return new Promise((resolve, reject) => {
      const clone = cloneScript(script);
      if (place) clone.setAttribute('data-view-code', '');
      if (clone.src) {
        clone.async = false;
        // The script stays in the page, so whichever way it ends, it keeps no
        // listener: one left behind would keep the markup it was read from.
        const settle = () => {
          clearTimeout(timer);
          clone.removeEventListener('load', onLoad);
          clone.removeEventListener('error', onError);
        };
        const onLoad = () => {
          settle();
          chain.ran = true;
          resolve();
        };
        const onError = () => {
          settle();
          // The browser can give this element an earlier preload's failure
          // without asking the journal, so a file that is back would still fail
          // here. The next element asks.
          if (!failed) {
            runScript(script, chain, place, clone).then(resolve, reject);
            return;
          }
          // A view script from an older build: reload once for the new one.
          // A second failure stays on this view's error state. A move leaves
          // the page as it is, and "try again" asks for the file again.
          if (!chain.held) window.recoverFromStaleAsset?.(clone.src);
          reject(new Error(`Failed to load script ${clone.src}`));
        };
        const timer = setTimeout(() => {
          settle();
          afterBound(clone, chain);
          reject(new Error(`Script did not load within ${SCRIPT_LOAD_BOUND_MS} ms: ${clone.src}`));
        }, SCRIPT_LOAD_BOUND_MS);
        clone.addEventListener('load', onLoad);
        clone.addEventListener('error', onError);
        at.replaceWith(clone);
        return;
      }
      chain.ran = true;
      at.replaceWith(clone);
      resolve();
    });
  }

  // A script can name the one route it belongs to, so a view with several
  // pages doesn't load every page's code on each of them.
  function scriptRunsHere(script, path = window.location.pathname) {
    const prefix = script.getAttribute('data-route-prefix');
    return !prefix || (path || '').startsWith(prefix);
  }

  async function replayScripts(target, chain) {
    const scripts = Array.from(target.querySelectorAll('script'));
    for (const script of scripts) {
      if (!scriptRunsHere(script)) {
        script.remove();
        continue;
      }
      await runScript(script, chain);
    }
  }

  function parseFragment(html) {
    const template = document.createElement('template');
    template.innerHTML = html;
    return template.content;
  }

  // Every script starts downloading now, together. They still run one at a
  // time, each waiting for the one before it (replayScripts), so a failed
  // script stops the ones after it exactly as it always has. A script
  // element can take the answer of a preload that failed (see `runScript`).
  function preloadScripts(fragment) {
    const links = [];
    for (const script of fragment.querySelectorAll('script[src]')) {
      if (!scriptRunsHere(script)) continue;
      const link = document.createElement('link');
      link.setAttribute('rel', 'preload');
      link.setAttribute('as', 'script');
      link.setAttribute('href', script.getAttribute('src'));
      document.head.appendChild(link);
      links.push(link);
    }
    return links;
  }

  const STYLESHEET_WAIT_MS = 3000;
  const loadedStylesheets = new Map();

  // Only the mounted view's own stylesheets apply. A sheet another view
  // loaded stays in the page, switched off, so coming back to that view asks
  // for nothing.
  function applyStylesheets(fragment) {
    const wanted = new Set(
      Array.from(fragment.querySelectorAll('link[rel="stylesheet"]'), (link) => link.getAttribute('href'))
    );
    loadedStylesheets.forEach((link, href) => {
      link.disabled = !wanted.has(href);
    });
  }

  // A view's stylesheets are in place before its markup is shown, so it never
  // paints unstyled. A sheet that fails or hangs doesn't hold the view back;
  // a stale one is recovered by the listener in api.js.
  function loadStylesheets(fragment) {
    const pending = [];
    for (const source of fragment.querySelectorAll('link[rel="stylesheet"]')) {
      const href = source.getAttribute('href');
      if (loadedStylesheets.has(href)) continue;
      const link = document.createElement('link');
      link.setAttribute('rel', 'stylesheet');
      link.setAttribute('href', href);
      loadedStylesheets.set(href, link);
      pending.push(new Promise((resolve) => {
        link.addEventListener('load', resolve, { once: true });
        link.addEventListener('error', () => {
          // Forget it, so "try again" asks for it again.
          loadedStylesheets.delete(href);
          link.remove();
          resolve();
        }, { once: true });
      }));
      document.head.appendChild(link);
    }
    if (!pending.length) return Promise.resolve();
    return Promise.race([
      Promise.all(pending),
      new Promise((resolve) => setTimeout(resolve, STYLESHEET_WAIT_MS)),
    ]);
  }

  // A view on the view contract only registers when its script runs, so its
  // scripts run once in the life of the page, before its markup goes in, and
  // stay in the head. The view itself starts when it is mounted.
  const ranScripts = new Set();
  // The files of a view that didn't register. One of them was no good, which the
  // browser reports as loaded and may keep, so the next try asks the journal.
  const badFiles = new Set();
  const scriptKey = (script) => script.getAttribute('src') || script.textContent;

  // Whether an error event came from this script's own file.
  function ranFrom(script, event) {
    const src = script.getAttribute('src');
    // An inline script runs as it is put in the page, so what is reported then
    // is its own. Its file name is empty in some browsers and the page's
    // address in others.
    return !src || new URL(src, window.location.href).href === event.filename;
  }

  async function runContractScripts(fragment, chain, path) {
    for (const script of Array.from(fragment.querySelectorAll('script'))) {
      if (!scriptRunsHere(script, path)) continue;
      const key = scriptKey(script);
      if (ranScripts.has(key)) continue;
      if (badFiles.has(key)) {
        const fresh = await window.boundedRequest(key, { cache: 'reload', credentials: 'same-origin' });
        await fresh.readText();
      }
      const place = document.createElement('template');
      document.head.appendChild(place);
      // A script that draws text as it runs stops at a missing message before
      // it registers its view, and still counts as loaded. That miss is the
      // mount's failure, and the script runs again when it is tried again.
      let missed = null;
      const noteMiss = (event) => {
        if (event.error?.name === 'MissingMessageError' && ranFrom(script, event)) missed = event.error;
      };
      window.addEventListener('error', noteMiss);
      try {
        await runScript(script, chain, place);
        if (missed) throw missed;
      } catch (error) {
        place.remove();
        throw error;
      } finally {
        window.removeEventListener('error', noteMiss);
      }
      ranScripts.add(key);
    }
  }

  // A fragment that names hashed code this page's entry table doesn't list
  // comes from another build of the journal: its code mustn't run in this
  // page.
  const HASHED_CODE = /\/[0-9a-f]{16}\//;
  function fromAnotherBuild(appName, fragment) {
    const listed = new Set((window.__SOL_ENTRY_TABLE__?.views?.[appName]?.scripts || []).map((script) => script.src));
    return Array.from(fragment.querySelectorAll('script[src]')).some((script) => {
      const src = script.getAttribute('src') || '';
      return HASHED_CODE.test(src) && !listed.has(src);
    });
  }

  // A fragment's markup in the page's language, once its messages are here.
  // It changes nothing on the page, so a move can ask for it while the view
  // on the page is still there, and that view and its draft stay when it
  // fails. `allMessages` asks for every view's messages, for a second try
  // after a message was missing.
  async function prepareWorkspace(appName, html, { signal, allMessages = false } = {}) {
    await window.JournalI18n.ready?.(appName, { signal, all: allMessages });
    return window.JournalI18n.renderWorkspace(html);
  }

  // Whether the page can be loaded again. The page holds what the owner left
  // unfinished in every view, so it never goes by itself then. It asks them when
  // they pressed for it.
  const mayLoadAgain = async (pressed, still) => (window.solRouter?.mayLoad ? window.solRouter.mayLoad({ pressed, still }) : true);

  // What a mount does by itself when it can't have what it needs. It puts a
  // view where there is none, a page's first or one that failed, so it can load
  // the page again, once, when the journal is another build or the phone app's
  // proxy refused it. A denial leaves for the front door, as it does for any read.
  // `still` answers whether the mount is to go on, in this journal: the address goes
  // with the load. Answers whether there is nothing left for the mount to do.
  async function leavesFor(error, pressed, still) {
    if (error?.reason === 'denied') {
      window.accessEnded('/');
      return true;
    }
    const another = ['build', 'stale'].includes(error?.reason);
    if (!another && error?.reason !== 'refused') return false;
    const may = await mayLoadAgain(pressed, still);
    if (may === null) return true;
    if (!may) return false;
    return (another ? window.reloadOnce?.(BUILD_RELOAD_STAMP_KEY, { asked: true }) : window.recoverFromLoopbackRefusal?.({ asked: true })) === true;
  }

  function isContractView(appName) {
    return !!(appName && window.SolViews && window.__SOL_ENTRY_TABLE__?.views?.[appName]?.contract);
  }

  // Once any of a view's scripts has run, a view off the contract has its
  // listeners and timers on the page, and running the fragment again would
  // stack a second set on them. So "try again" after that point loads the
  // whole page; before it, nothing was attached and the fragment is simply
  // asked for again. A view on the contract took back what it added, so it is
  // always simply mounted again.
  async function retryAfter(chain, again) {
    if (chain.ran && !chain.contract) {
      if (await mayLoadAgain(true)) {
        window.solPlaces?.loadAgreed();
        window.location.reload();
      }
      return;
    }
    await again();
  }

  const BUILD_RELOAD_STAMP_KEY = 'solstone.serverBuildReloadAt';

  // The markup that goes into the page for a view on the contract: its
  // scripts already ran in the head, and its stylesheets are in the head.
  function contractMarkup(fragment) {
    const copy = fragment.cloneNode(true);
    copy.querySelectorAll('script, link[rel="stylesheet"]').forEach((node) => node.remove());
    return copy;
  }

  // Answers with the fragment's text. A caller that already holds it (the
  // router keeps each pilot view's fragment for the life of the page) passes
  // it in, and nothing is asked. A caller whose read of it is still out
  // passes that read: the fragment comes from it, or is asked for here when
  // it ends without one.
  async function fetchFragment(url, options) {
    if (typeof options.fragmentText === 'string') return { html: options.fragmentText, startedEarly: false };
    if (options.fragmentPending && typeof options.fragmentPending.then === 'function') {
      const text = await options.fragmentPending;
      if (options.signal?.aborted) return null;
      if (typeof text === 'string') return { html: text, startedEarly: false };
    }
    const request = window.boundedRequest
      ? await window.boundedRequest(url, { credentials: 'same-origin' }, { signals: [options.signal] })
      : await fetch(url, { credentials: 'same-origin' }).then((response) => ({
        response,
        readText: () => response.text(),
        discard: () => {}
      }));
    const { response } = request;
    if (window.isLoopbackRefusal?.(response) && !window.isGatewayFailure(response)) {
      window.recoverFromLoopbackRefusal?.();
    }
    if (response.redirected) {
      request.discard();
      // A fragment route redirects only when the whole page belongs
      // elsewhere (first-run setup, for one). Follow it as a page; never
      // mount the page it lands on as if it were this view's fragment.
      window.accessEnded(response.url);
      return null;
    }
    if (!response.ok) {
      request.discard();
      const error = new Error(window.JournalI18n.render('journal.window.shared.api.request.failed.http', [['http_status', String(response.status)]]));
      error.status = response.status;
      error.statusText = response.statusText || '';
      error.url = url;
      error.timestamp = Date.now();
      window.noteUnanswered?.(error, response);
      throw error;
    }
    return { html: await request.readText(), response };
  }

  // A view on the contract, ready to be put on the page: its markup, with its
  // code already run (which only registers it). Nothing the owner sees changes
  // here, so the view on the page goes on working while this waits.
  // A `build` error means the view's markup is from another build of the journal,
  // so this page can't show it. A file of its code that doesn't load says nothing
  // about that, and can be asked for again.
  async function prepareContractView(appName, html, { path, chain, signal, allMessages } = {}) {
    const checkBuild = (fragment) => {
      if (fromAnotherBuild(appName, fragment)) {
        throw Object.assign(new Error('The view is from another build of the journal'), { reason: 'build' });
      }
    };
    let markup;
    try {
      markup = await prepareWorkspace(appName, html, { signal, allMessages });
    } catch (error) {
      // Another build's markup can name a message this one doesn't have.
      if (error?.name === 'MissingMessageError') checkBuild(parseFragment(html));
      throw error;
    }
    const fragment = parseFragment(markup);
    checkBuild(fragment);
    // The scripts of the view only register it, so they run first; the view
    // draws once it is mounted into its markup.
    await loadStylesheets(fragment);
    await runContractScripts(fragment, chain, path);
    if (signal?.aborted) return null;
    if (!window.SolViews.registered(appName)) {
      for (const script of fragment.querySelectorAll('script')) {
        if (ranScripts.delete(scriptKey(script)) && script.getAttribute('src')) badFiles.add(scriptKey(script));
      }
      throw new Error(`View ${appName} didn't register`);
    }
    return fragment;
  }

  // A view's fragment for a move, or null when the page is leaving.
  async function readFragment(url, signal) {
    const fetched = await fetchFragment(url, { signal });
    return fetched && fetched.html;
  }

  // Puts a prepared view on the page in place of the one there.
  function placeContractView(target, appName, fragment, reportReady) {
    window.SolViews.dispose();
    applyStylesheets(fragment);
    target.replaceChildren(contractMarkup(fragment));
    performance.mark('workspace:inserted');
    window.solRouter?.placed?.(target);
    window.solRouter?.watchLoading?.(target);
    return window.SolViews.mount(appName, { reportReady });
  }

  // The router's move to another view, in the two steps `moves.js` needs. The
  // first touches nothing on the page. `place()` runs as the move commits.
  async function prepareView(app, { html, path, signal }) {
    const chain = { ran: false, contract: true, held: true };
    const fragment = await prepareContractView(app.name, html, { path, chain, signal });
    if (!fragment) return null;
    return {
      async place() {
        const target = getTarget();
        window.beginViewGeneration?.();
        window.claimEarlyView?.(app.name);
        setMount({ view: app.name, ready: false });
        const reportReady = window.createViewReady(app.name);
        try {
          await placeContractView(target, app.name, fragment, reportReady);
        } catch (error) {
          window.settleEarly?.();
          if (signal.aborted) return;
          window.SolViews.dispose();
          renderFailure(target, () => mountWorkspaceFragment(app.workspace_url, {
            appName: app.name, fragmentText: html, allMessages: error?.name === 'MissingMessageError', again: 'pressed'
          }), error);
          reportReady('error');
          window.logError?.(error, { context: 'workspace-fragment-mount', url: app.workspace_url });
          return;
        }
        if (signal.aborted) return;
        window.solRouter.keepFragment(app.name, html);
        performance.mark('view:scripts-loaded');
        publishWorkspaceMount({ appName: app.name, url: app.workspace_url });
      }
    };
  }

  // Options:
  // - `appName`: the view.
  // - `fragmentText`: the fragment, when the caller holds it.
  // - `fragmentPending`: a read of the fragment already out, answering with
  //   its text or null; never rejects.
  // - `allMessages`: load every view's messages first, not only this one's.
  // - `signal`: a newer navigation took over; stop without drawing.
  // - `again`: the view failed here, and is mounted once more because the owner
  //   'pressed' for it, or 'connected' because the stream is back.
  async function mountWorkspaceFragment(url, options = {}) {
    const target = getTarget(options);
    if (!target) {
      throw new Error('mountWorkspaceFragment requires a target');
    }

    const contract = isContractView(options.appName);
    const pressed = options.again === 'pressed';
    const inPlace = !!options.again && contract;
    let still = async () => true;
    let over = null;
    // The view that failed stays on the page, with what the owner has typed in it,
    // until the one that takes its place is ready.
    let stands = inPlace;
    const mayMount = () => window.solRouter.mayMount({ pressed, still });
    if (inPlace) {
      // Its address, and the place it was opened with, are of this page's journal. A
      // press that has to wait for the link says so, and can be given up there.
      over = window.SolStore.createAbort();
      setMount(activeMount, over);
      const check = window.solRouter.journalCheck(over.signal, { pressed });
      still = async () => {
        const release = pressed ? window.appEvents.want(() => over.abort()) : null;
        try {
          return await check();
        } finally {
          release?.();
        }
      };
      if (!(await mayMount())) return;
    }
    // The journal was upgraded under this page. A mount here would mix this
    // page's code with the new build's, so load the page from the new build.
    if (window.appEvents?.buildChanged?.()) {
      if (options.again && !(await mayLoadAgain(pressed, still))) return;
      if (window.reloadOnce?.(BUILD_RELOAD_STAMP_KEY, { asked: true })) return;
    }
    let startedEarly = false;
    let reportReady = null;
    const begin = () => {
      if (stands) window.solRouter.mountsAgain();
      stands = false;
      window.beginViewGeneration?.();
      startedEarly = window.claimEarlyView?.(options.appName || null) === true;
      setMount({ view: options.appName || null, ready: false }, over);
      reportReady = window.createViewReady(activeMount.view);
    };
    if (!stands) begin();
    const chain = { ran: false, contract, missing: false };
    const superseded = () => !!options.signal?.aborted || !!over?.signal.aborted;
    const retry = () => retryAfter(chain, () => {
      const again = Object.assign({}, options, {
        signal: null, allMessages: options.allMessages || chain.missing, again: 'pressed'
      });
      return mountWorkspaceFragment(url, again).catch((error) => {
        if (window.logError) {
          window.logError(error, { context: 'workspace-fragment-retry', url });
        }
      });
    });

    try {
      const fetched = await fetchFragment(url, options);
      if (!fetched || superseded()) return;
      const { html } = fetched;
      if (contract) {
        const fragment = await prepareContractView(options.appName, html, {
          chain, signal: options.signal, allMessages: options.allMessages
        });
        if (!fragment || superseded()) return;
        // Asked again here: the owner can have typed all the while.
        if (stands) {
          if (!(await mayMount()) || superseded()) return;
          begin();
        }
        await placeContractView(target, options.appName, fragment, reportReady);
        // The owner may have moved on while this view was still mounting.
        // Publishing it now would announce it over the view they opened.
        if (superseded()) return;
        window.solRouter?.keepFragment?.(options.appName, html);
        window.solPlaces?.mountedAgain();
      } else {
        const markup = await prepareWorkspace(options.appName, html, options);
        if (superseded()) return;
        const fragment = parseFragment(markup);
        // The head of the page already asked for these on a first mount.
        const preloads = startedEarly ? [] : preloadScripts(fragment);
        try {
          await loadStylesheets(fragment);
          window.SolViews?.dispose();
          target.innerHTML = markup;
          target.querySelectorAll('link[rel="stylesheet"]').forEach((link) => link.remove());
          performance.mark('workspace:inserted');
          await replayScripts(target, chain);
        } finally {
          preloads.forEach((link) => link.remove());
        }
      }
      performance.mark('view:scripts-loaded');
      // A contract view reports ready later, from its own first read. Loading
      // the rest of the shell here would put that request ahead of the mark.
      if (!contract) window.loadShellRest?.();
      publishWorkspaceMount({ appName: options.appName || null, url: url });
    } catch (error) {
      if (superseded() || await leavesFor(error, pressed, still) || superseded()) return;
      if (stands) {
        // What is on the page goes for the error, unless that would lose something.
        if (window.SolViews.current() && window.solPlaces?.risk({ again: true })) throw error;
        begin();
      }
      chain.missing = error?.name === 'MissingMessageError';
      window.settleEarly?.();
      // The error state is this view's, at its address: the view it replaces
      // goes first, so nothing of it stays working behind the error, and a
      // reconnect reads this view again.
      if (contract) window.SolViews.dispose();
      renderFailure(target, retry, error);
      reportReady('error');
      if (typeof options.onRetry === 'function') {
        options.onRetry(error);
      }
      if (window.logError) {
        window.logError(error, { context: 'workspace-fragment-mount', url });
      }
      throw error;
    }
  }

  window.mountWorkspaceFragment = mountWorkspaceFragment;
  window.prepareView = prepareView;
  window.readFragment = readFragment;
  window.prepareWorkspace = prepareWorkspace;
})();
