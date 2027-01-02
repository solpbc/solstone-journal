// SPDX-License-Identifier: AGPL-3.0-only
// Copyright (c) 2026 sol pbc

// The protected HTML runs only this file and the contract's words
// (journal-web-host.js), then loads the normal boot bundle after admission. The same file in that bundle also serves PIN-free pages.
(function () {
  if (window.solDashboardLock) return;
  const root = document.documentElement;
  const screen = document.getElementById('dashboard-lock-screen');
  if (!screen) return;
  const node = name => document.getElementById('dashboard-lock-' + name);
  const pin = node('pin');
  const form = node('form');
  const error = node('error');
  // A reader can be on these, and they are gone over at every key and every answer: what
  // stays the same is left alone.
  const put = (at, what, value) => { if (at[what] !== value) at[what] = value; };
  const prompt = node('prompt').textContent;
  const another = node('switched').textContent;
  const tab = Math.random().toString(36).slice(2);
  // This tab's stay in this journal, a random word. Each entry of the page in the
  // browser's history carries it, across page loads, so an entry from a journal
  // that was left can be told from this one's (shell.html).
  const STAY = 'solstone:stay';
  const LEFT = 'solstone:left';
  // Which journal that stay is of, once it has said its name: a hash of the two, so the
  // name itself is nowhere in the tab.
  const HEARD = 'solstone:heard';
  // What a page that goes leaves for the next one's lock, with nothing of the journal it was
  // of. One of these, until the owner has seen the dashboard of a journal with a name:
  //   a random word, and a hash of it with the name of the journal that has taken over
  //   `changed`: after that any other one has answered, and the first can be back
  //   `left`: somebody was here and it isn't known who, so no later one is known to be
  //   another one
  const SWITCHED = 'solstone:switched';
  const stay = (() => {
    try {
      if (!sessionStorage.getItem(STAY)) sessionStorage.setItem(STAY, tab);
      return sessionStorage.getItem(STAY);
    } catch (_) {
      return null;
    }
  })();
  const freshness = 15000;
  let policy = null;
  let journal = null; // whose page this is, once it has said
  let journalName = null; // what the last answer called it: 'unmarked' is a journal with no name
  let left = false; // that journal is gone from here, or the owner's access to it
  // A journal that has never said a name is only known by the page's first event
  // stream. Once that is gone, whichever answers could be another one, and so could
  // one that then says a name.
  let unnamedOn = null;
  let unproved = false;
  // The stream on which the journal last said whose it is.
  let heardOn = null;
  let hearFor = null; // the stream it is asking for
  let hearTimer = null;
  let hearWait = 0;
  let checked = 0;
  let lastClock = Date.now();
  let sequence = 0;
  let pending = null;
  let timer = null;
  let coldTimer = null;
  let cooldownTimer = null;
  let verifying = false;
  let policyWrite = null;
  let suspended = false;
  let offline = false;
  // The lock that answers can't be told from another journal's (strange).
  let otherLock = false;
  // The app refused this browser tab's last question about the lock (`inTab`).
  let tabRefused = false;
  // The questions about the lock so far, and the last one whose answer was this journal's.
  let questions = 0;
  // Those that are out now.
  const out = new Set();
  let placed = 0;
  let bootFailed = false;
  let localGrant = null;
  let storageBlocked = false;
  let title = null;
  let focusBefore = null;
  let scrolledTo = 0;
  let focusPinOnPrompt = false;

  const covered = () => root.hasAttribute('data-dashboard-covered');
  const now = () => Date.now();
  const grantKey = () => 'solstone:dashboard-grant:' + policy.journal_id;
  const signalKey = 'solstone:dashboard-policy';

  const deviceTypes = ['dashboardLock.policy', 'dashboardLock.openSettings', 'dashboardLock.lock'];
  let deviceSupported = false;
  let deviceEnabled = false;
  let deviceActivity = null;
  let pinRequiredHere = false;
  let clearPinOnPolicy = false;
  let sentPolicy = null;
  let messageId = 0;

  function deviceHost() {
    const host = window.solstoneJournalHost;
    return host?.version === 2 && typeof host.send === 'function' && Array.isArray(host.types)
      && deviceTypes.every(type => host.types.includes(type)) ? host : null;
  }
  function sendDevice(type, fields = {}, onFailure = () => {}) {
    try {
      Promise.resolve(deviceHost().send({ type, version: 1, id: tab + ':' + ++messageId, ...fields }))
        .catch(onFailure);
    } catch (_) { onFailure(); }
  }

  // ---- the app around this page (contracts/journal-web-host/continuity.json)
  //
  // An app can keep this page while it isn't on screen, prepare it before it
  // is opened, and restore its access. It says which, and the page answers.
  // Everything it says is a hint: it never admits anyone, uncovers the page
  // or stands for the journal's own answer. An app that says none of it, or a
  // plain browser, leaves the page as it was. It is in this file because
  // before the PIN no other one runs.
  const hostWords = window.solstoneContinuityContract;
  const policyWait = 5000;
  const wakeWait = 5000;
  let hostState = null;
  let hostMessages = 0;
  // The showing a policy read was started for goes with the read. Only one that
  // was started for the current showing, and answered, proves how the page
  // stands. An earlier read, a heartbeat and the clock prove nothing.
  let pendingFor;
  let pendingOn = null; // the stream that was open when it went out
  let whenProved = null;
  let proofTimer = null;
  let requests = 0;
  let restoredThrough = 0;
  let restoring = null;
  let pinNeeded = false;
  let leftAt = 0;
  // When the device's own lock was last known open, while the page is away or the
  // app hasn't said yet.
  let deviceLeft = null;
  // The policy is known to have changed, and the new one isn't read yet.
  let outdated = false;
  let movesAsking = 0;
  let describeView;
  const viewKnown = new Promise(resolve => { describeView = resolve; });

  function continuityHost() {
    const host = window.solstoneJournalHost;
    return hostWords && window.top === window && host?.version === hostWords.version
      && typeof host.send === 'function' && Array.isArray(host.types)
      && [hostWords.ready, hostWords.settled, hostWords.wake].every(type => host.types.includes(type)) ? host : null;
  }
  // A state with an unknown value is no state at all. An unknown field is ignored.
  function readHostState(value) {
    if (value?.version !== hostWords.messageVersion || typeof value.session !== 'string' || !value.session
        || !Number.isSafeInteger(value.sequence) || value.sequence < 0
        || !hostWords.visibility.includes(value.visibility)
        || !hostWords.availability.includes(value.availability)) return null;
    const { session, sequence, visibility, availability } = value;
    return { session, sequence, visibility, availability };
  }
  async function tellHost(type, fields) {
    try {
      return await continuityHost().send({
        type, id: tab + ':' + ++messageId, version: hostWords.messageVersion,
        session: hostState?.session, sequence: ++hostMessages, ...fields
      });
    } catch (_) { return null; }
  }
  const onScreen = () => !hostState || hostState.visibility === 'visible';
  const preparing = () => hostState?.visibility === 'preparing';

  function hostSays(next) {
    if (!next) return;
    if (hostState && (hostState.visibility === 'retired' || next.session !== hostState.session
        || next.sequence <= hostState.sequence)) return;
    hostState = next;
    if (onScreen()) {
      resume();
    } else {
      // The page is about to end its stream itself. What a view saves as it goes is
      // sent before that, while the page is still sure whose journal answers.
      if (!suspended) window.dispatchEvent(new Event('sol-page-resting'));
      suspend();
    }
    window.dispatchEvent(new Event('sol-host-state'));
    answerHost();
  }
  // One answer each time the app shows the page or has it prepared. It says how
  // the page stands, never what is on it.
  function answerHost() {
    const answers = hostState.sequence;
    const current = () => hostState.sequence === answers;
    // A different journal can answer during proof or while the view settles.
    // Only the replacement page can tell the app it is ready to show.
    const say = state => {
      if (current()) tellHost(hostWords.settled, { answers, state: left ? 'unverified' : state });
    };
    whenProved = null;
    clearInterval(proofTimer);
    if (preparing()) {
      // Nothing is shown on this answer, so it needs no proof.
      if (window.solDeferredDashboardEntry) say('locked');
      else viewKnown.then(view => view()).then(say);
      return;
    }
    if (!onScreen()) return;
    // The app uncovers the page on this answer, so it takes the journal's word
    // on the lock, given for this showing (`pendingFor`). Until then the page is
    // unverified, which is said once, and it goes on asking.
    whenProved = async () => {
      if (!covered()) {
        const state = await (await viewKnown)();
        if (!covered()) { say(state); return; }
      }
      say('locked');
    };
    const waiting = () => current() && whenProved !== null;
    let told = false;
    const unproved = () => {
      if (told || !waiting()) return;
      told = true;
      say('unverified');
    };
    const ask = () => { Promise.resolve(refresh()).then(unproved); };
    proofTimer = setInterval(() => {
      if (left || !waiting()) { clearInterval(proofTimer); return; }
      unproved();
      ask();
    }, policyWait);
    ask();
  }
  // Asks the app for something and waits a moment for what it did.
  function wakeHost(reason) {
    if (!continuityHost() || !onScreen()) return Promise.resolve(null);
    return Promise.race([
      tellHost(hostWords.wake, { reason }),
      new Promise(resolve => setTimeout(resolve, wakeWait, null))
    ]);
  }
  // The phone app's proxy refused a request, so the journal never saw it.
  // True when the app has restored access since the request was sent: it may
  // be asked once more. Requests refused together share one question, and one
  // sent before the last restore needs none.
  function restoreAccess(sent) {
    if (sent <= restoredThrough) return Promise.resolve(true);
    restoring ??= wakeHost('refused').then(reply => {
      restoring = null;
      if (reply?.restored !== true) return false;
      restoredThrough = requests;
      return true;
    });
    return restoring;
  }
  const refusedByProxy = response => response.status === 403 && response.headers.has('X-SPL-Loopback-Refused');
  // A browser's own tab: none of the marks an app puts on the window it shows this page
  // in (external-navigation.js). Without the contract's words that can't be told.
  function inTab() {
    const marks = window.solstoneJournalWebHost;
    return Boolean(marks) && !window.solstoneJournalHost && !window[marks.javascriptCapability]
      && !(window.navigator?.userAgent || '').split(' ').includes(marks.userAgentProduct);
  }
  // Before the PIN this file is alone, so it reloads by itself, once a while.
  function reloadForAccess() {
    // Its own address would take the place of the one it is on its way to.
    if (left) return;
    if (window.recoverFromLoopbackRefusal) { window.recoverFromLoopbackRefusal(); return; }
    const key = 'solstone.loopbackRefusedReloadAt';
    try {
      if (now() - Number(sessionStorage.getItem(key) || 0) < 10000) return;
      sessionStorage.setItem(key, String(now()));
    } catch (_) { return; }
    location.reload();
  }
  window.solDashboardHost = {
    // False while the app says the page isn't on screen.
    get onScreen() { return onScreen(); },
    get preparing() { return preparing(); },
    get retired() { return hostState?.visibility === 'retired'; },
    get availability() { return hostState?.availability ?? null; },
    // The full page says how its view stands, as a promise of its state.
    describeView: fn => describeView(fn),
    // An app that can restore access was asked before a refusal reaches the page
    // (`restoreAccess`). When it couldn't, it has no link to the journal itself.
    // So the page stays as it is and goes on asking. A load would be refused too,
    // and take what is on the page with it.
    get restoresAccess() { return Boolean(continuityHost()); },
    // The solstone app also serves the journal to a browser on its computer. Each run of
    // the app has a new key, and a tab gets it only when the owner opens the journal from
    // the app, which lets every tab in again. Until then a load is refused like any other
    // request, so the page stays, says that, and goes on asking.
    get inTab() { return inTab(); },
    // A number for a request about to be sent, for `restoreAccess`.
    sending: () => ++requests,
    restoreAccess,
    wake: wakeHost
  };

  function publishPolicy() {
    if (!deviceHost() || !policy || offline || preparing()) return;
    if (sentPolicy?.enabled === policy.enabled && sentPolicy.timeout_seconds === policy.timeout_seconds) return;
    const sent = sentPolicy = policy;
    sendDevice('dashboardLock.policy', { pinEnabled: sent.enabled, timeoutSeconds: sent.timeout_seconds }, () => {
      if (sentPolicy === sent) sentPolicy = null;
    });
  }
  function deviceState(state) {
    if (!deviceHost() || state?.version !== 1 ||
        !['supported', 'enabled', 'unlocked'].every(key => typeof state[key] === 'boolean')) return;
    const enabled = state.supported && state.enabled;
    if (deviceEnabled !== enabled) {
      pinRequiredHere = true;
      if (verifying) supersede();
    }
    const changed = deviceSupported !== state.supported || deviceEnabled !== enabled;
    deviceSupported = state.supported;
    deviceEnabled = enabled;
    if (enabled && state.unlocked && !document.hidden && !suspended) {
      if (deviceActivity === null) deviceActivity = now();
      deviceLeft = null;
    } else {
      deviceLeft = state.unlocked ? deviceActivity ?? deviceLeft ?? now() : null;
      deviceActivity = null;
    }
    if (changed) {
      root.toggleAttribute('data-dashboard-device', enabled);
      window.dispatchEvent(new Event('sol-dashboard-policy'));
    }
    if (enabled && deviceActivity === null) cover();
    if (enabled && !state.unlocked) needPin();
    render(); assess();
  }
  function deviceScreenLocked() {
    if (!deviceHost()) return;
    pinRequiredHere = true;
    // A reloaded document can otherwise reuse the PIN grant from before screen lock.
    clearPinOnPolicy = !policy;
    if (policy?.enabled) saveGrant(null);
    deviceActivity = deviceLeft = null;
    supersede();
    if (!policy || policy.enabled || deviceEnabled) cover();
    needPin();
    if (!policy) refresh();
    render(); assess();
  }

  function stored(key) {
    try { return JSON.parse(localStorage.getItem(key)); }
    catch (_) { return null; }
  }
  function write(key, value) {
    try { localStorage.setItem(key, JSON.stringify(value)); return true; }
    catch (_) { return false; }
  }
  function announce(action) {
    if (policy) write(signalKey, { journal: policy.journal_id, revision: policy.revision, action, event: Math.random() });
  }
  function grant() {
    if (storageBlocked) return localGrant;
    const shared = stored(grantKey());
    if (!shared?.privateId) return shared;
    // A successful settings write keeps only this tab admitted. Preserve
    // that across full-document navigation without granting its siblings.
    try {
      const session = JSON.parse(sessionStorage.getItem(grantKey()));
      return session?.privateId === shared.privateId ? session : null;
    } catch (_) { return localGrant?.privateId === shared.privateId ? localGrant : null; }
  }
  function saveGrant(value) {
    localGrant = value;
    if (storageBlocked) return;
    if (value?.privateId) {
      try { sessionStorage.setItem(grantKey(), JSON.stringify(value)); } catch (_) {}
      return;
    }
    if (!write(grantKey(), value)) { storageBlocked = true; }
  }
  function lifetime() { return (policy.timeout_seconds || 60) * 1000; }
  function valid(value, time) {
    return value && value.revision === policy.revision && Number.isFinite(value.activity)
      && time >= value.activity && time - value.activity < lifetime()
      && (!value.leaving || (value.leaving.tab !== tab && time >= value.leaving.at && time - value.leaving.at < 250));
  }

  function pauseMedia() {
    for (const el of document.querySelectorAll('audio,video')) {
      if (!el.paused) el.pause();
      if (el.webkitDisplayingFullscreen) el.webkitExitFullscreen?.();
    }
    if (document.fullscreenElement) document.exitFullscreen?.().catch(() => {});
  }
  const coverTitle = () => (left ? 'solstone' : node('heading').textContent);
  function cover() {
    if (!covered()) {
      title = document.title;
      focusBefore = document.activeElement;
      // Nothing under the cover has a height, so the browser goes to the top.
      scrolledTo = window.scrollY || 0;
      focusPinOnPrompt = true;
      root.setAttribute('data-dashboard-covered', '');
      pauseMedia();
      window.ConveyModalLayer?.reconcile({ restore: false });
      window.dispatchEvent(new Event('sol-dashboard-locked'));
    }
    document.title = coverTitle();
    if (left) return;
    sayWhetherSwitched();
    if (!screen.open && typeof screen.showModal === 'function') screen.showModal();
    const hiddenFocus = form.hidden && form.contains(document.activeElement);
    const seen = !document.hidden && onScreen();
    if (seen && focusPinOnPrompt && !form.hidden && !pin.disabled) {
      pin.focus({ preventScroll: true });
      focusPinOnPrompt = false;
    } else if (seen && (!screen.contains(document.activeElement) || hiddenFocus)) {
      node('heading').focus({ preventScroll: true });
    }
  }
  function onBootError() {
    if (bootFailed) return;
    bootFailed = true;
    supersede();
    offline = true;
    render();
    cover();
  }
  function reveal() {
    if (document.hidden || suspended || !covered() || bootFailed || left) return;
    // Set the class synchronously. The deferred bundle is loaded exactly once;
    // subsequent covers keep the in-progress view and its native picker alive.
    root.removeAttribute('data-dashboard-covered');
    openedHere();
    pinNeeded = false;
    if (screen.open) screen.close();
    window.ConveyModalLayer?.reconcile({ restore: false });
    if (title !== null) document.title = title;
    if (scrolledTo) window.scrollTo(0, scrolledTo);
    if (window.solDeferredDashboardEntry) {
      clearTimeout(coldTimer);
      window.solDeferredDashboardEntry();
      delete window.solDeferredDashboardEntry;
      window.solWatchCode(() => !!window.apiJson);
      const tag = document.querySelector('script[data-dashboard-boot]');
      const bootSrc = tag.dataset.dashboardBoot;
      const before = Array.from(document.querySelectorAll('script[data-dashboard-boot-before]'))
        .map(el => el.dataset.dashboardBootBefore || el.getAttribute('data-dashboard-boot-before'))
        .filter(Boolean);
      const appendBoot = () => {
        if (bootFailed) return;
        const script = document.createElement('script');
        script.async = false;
        script.src = bootSrc;
        script.onerror = onBootError;
        document.head.appendChild(script);
      };
      if (!before.length) {
        appendBoot();
      } else {
        const preload = document.createElement('link');
        preload.rel = 'preload';
        preload.as = 'script';
        preload.href = bootSrc;
        document.head.appendChild(preload);
        let remaining = before.length;
        for (const src of before) {
          const script = document.createElement('script');
          script.async = false;
          script.src = src;
          script.onload = () => {
            if (!bootFailed && --remaining === 0) appendBoot();
          };
          script.onerror = onBootError;
          document.head.appendChild(script);
        }
      }
    } else {
      if (focusBefore?.isConnected) focusBefore.focus({ preventScroll: true });
      window.dispatchEvent(new Event('sol-dashboard-unlocked'));
    }
    // The sun draws nothing while the page is covered, and looks again only each minute.
    window.SunArc?.recompute();
  }
  function clearEntry() {
    verifying = false;
    pin.value = '';
    error.textContent = '';
    clearInterval(cooldownTimer);
    cooldownTimer = null;
    node('seconds').textContent = '';
    setFormEnabled(true);
  }
  function setFormEnabled(enabled) {
    for (const control of form.elements) control.disabled = !enabled;
  }
  function render() {
    const blocked = offline || bootFailed;
    form.hidden = !policy?.enabled || deviceEnabled || blocked;
    node('offline').hidden = !blocked;
    node('unavailable').hidden = otherLock;
    node('why').hidden = otherLock || tabRefused;
    node('refused').hidden = otherLock || !tabRefused;
    node('unsure').hidden = node('other').hidden = node('today').hidden = !otherLock;
    // The journal is asked every few seconds, and the question stays through that.
    if (!otherLock) node('leave').hidden = true;
    node('import').hidden = !location.pathname.startsWith('/app/import/') || !location.hash;
    // The whole mark or the address, never half a mark.
    const mark = policy?.mark;
    const icons = [mark?.icon1, mark?.icon2];
    const words = Array.isArray(mark?.words) ? mark.words : [];
    if (words.length !== 2 || !icons.every((icon) => icon?.svg && /^#[a-f0-9]{6}$/i.test(icon.color?.hex))) {
      put(node('words'), 'textContent', location.host);
      node('mark').replaceChildren();
      return;
    }
    const dot = document.createElement('span');
    dot.textContent = ' · ';
    if (node('words').textContent !== words.join(' · ')) node('words').replaceChildren(words[0], dot, words[1]);
    node('mark').replaceChildren(...icons.map((icon) => {
      // Inline, as the workspace's identity mark draws it: the dashboard's CSP refuses data: images.
      const tile = document.createElement('span');
      tile.innerHTML = '<svg xmlns="http://www.w3.org/2000/svg" viewBox="0 0 24 24" fill="none" stroke="' + icon.color.hex + '" stroke-width="2" stroke-linecap="round" stroke-linejoin="round">' + icon.svg + '</svg>';
      tile.style.borderColor = icon.color.hex;
      tile.style.backgroundColor = icon.color.hex + '1f';
      if (icon.rot === 45) tile.style.transform = 'rotate(45deg)';
      return tile;
    }));
  }

  function assess() {
    clearTimeout(timer);
    if (bootFailed) { render(); cover(); return; }
    const time = now();
    const backwards = time < lastClock;
    lastClock = time;
    if (!policy || (pending && covered())) return;
    if (deviceEnabled) {
      if (offline || document.hidden || suspended || deviceActivity === null) { cover(); return; }
      const deadline = deviceActivity + lifetime();
      if (backwards || time < deviceActivity || time >= deadline) { lock(); return; }
      reveal();
      timer = setTimeout(assess, deadline - time);
      return;
    }
    if (!policy.enabled) {
      if (!offline) reveal();
      // Without a PIN it is open as soon as it is seen.
      if (!covered() && !document.hidden && !suspended) openedHere();
      return;
    }
    if (offline || backwards || (checked && (time < checked || time - checked >= freshness))) {
      if (backwards) saveGrant(null);
      cover();
      if (!offline && !document.hidden && !suspended) refresh();
      return;
    }
    if (document.hidden || suspended) { cover(); return; }
    const value = grant();
    if (!pinRequiredHere && valid(value, time)) {
      if (value.leaving) saveGrant({ ...value, leaving: null });
      reveal();
      timer = setTimeout(assess, Math.max(1, Math.min(value.activity + lifetime(), checked + freshness) - time));
    } else {
      cover();
      // A move that finds this out itself loads the page the PIN opens.
      if (!movesAsking) needPin();
    }
  }

  // This page is of a journal that no longer answers here, or that its owner can no
  // longer open. No PIN brings it back: nothing on it, or still added to it, is seen,
  // read out or sent on from here, and a new page takes its place. That goes for a
  // browser that brings this one back too, and for what the tab had stored.
  function leave(next) {
    if (left) return;
    left = true;
    // A field can keep the keyboard while it isn't shown.
    document.activeElement?.blur?.();
    window.dispatchEvent(new Event('sol-dashboard-journal-left'));
    supersede(); clearTimeout(coldTimer);
    // api.js asks once more for a question that was refused or cut while the page was hidden.
    for (const question of out) question.abort();
    root.style.setProperty('display', 'none', 'important');
    cover();
    window.dispatchEvent(new Event('sol-dashboard-lock-engaged'));
    const known = next && `${tab} ${hashOf(next, tab)}`;
    const earlierNote = switchNote();
    const note = !earlierNote ? known || 'left' : !next && earlierNote === 'left' ? 'left' : 'changed';
    // Only what is this journal's: the next page has named its own stay, and this
    // one can still be brought back after it.
    const forget = () => {
      try {
        const now = sessionStorage.getItem(STAY);
        if (now && now !== stay) return;
        const earlier = (sessionStorage.getItem(LEFT) || '').split(' ').filter(word => word && word !== stay);
        sessionStorage.clear();
        if (stay) sessionStorage.setItem(LEFT, [...earlier, stay].slice(-20).join(' '));
        sessionStorage.setItem(SWITCHED, note);
      } catch (_) {}
    };
    forget();
    window.addEventListener('pagehide', forget);
  }
  // An earlier page of this tab can be brought back whole, with what it showed.
  window.addEventListener('pageshow', event => {
    if (!event.persisted || !(left || window.solLeftBehind?.({ solRoute: { stay } }))) return;
    leave();
    window.location.replace('/');
  });

  // Another journal can answer here now. writes.js comes with the dashboard.
  // It has no name while its identity can't be read, and that is no other one.
  // `on` is the stream that was open when it was asked. An answer that comes behind a
  // newer one can be from before it, and says nothing of who answers there now.
  // `own`: nothing could have come between the page and its journal by then.
  const openNow = () => window.appEvents?.openStream?.() || null;
  const openings = () => window.appEvents?.openings?.() || 0;
  // The page's journal had no name, its stream has broken since, and the one that
  // answers on the stream that is open has none either.
  const unnamedHere = () => {
    const stream = openNow();
    return unproved && journalName === 'unmarked' && !!stream && stream === heardOn;
  };
  // Not `crypto.subtle`: that one answers later, and is missing on a plain address.
  function hashOf(name, word = stay) {
    let a = 0xdeadbeef;
    let b = 0x41c6ce57;
    for (const letter of `${word} ${name}`) {
      a = Math.imul(a ^ letter.codePointAt(0), 2654435761);
      b = Math.imul(b ^ letter.codePointAt(0), 1597334677);
    }
    a = Math.imul(a ^ (a >>> 16), 2246822507) ^ Math.imul(b ^ (b >>> 13), 3266489909);
    b = Math.imul(b ^ (b >>> 16), 2246822507) ^ Math.imul(a ^ (a >>> 13), 3266489909);
    return (4294967296 * (2097151 & b) + (a >>> 0)).toString(36);
  }
  function lastHeard() {
    try { return sessionStorage.getItem(HEARD); } catch (_) { return null; }
  }
  function switchNote() {
    try {
      const note = sessionStorage.getItem(SWITCHED);
      return /^(left|changed|[0-9a-z]+ [0-9a-z]+)$/.test(note) ? note : null;
    } catch (_) { return null; }
  }
  // Whether the note is of this very journal.
  function notedAs(name) {
    const [word, hash] = switchNote()?.split(' ') ?? [];
    return hash === hashOf(name, word);
  }
  // The journal the note is of can have gone again before its own lock was drawn. One
  // without a name can be any, so it only leaves that somebody was here.
  function noteAnswer(name) {
    const note = switchNote();
    if (name === 'unmarked' ? note : !note?.includes(' ') || notedAs(name)) return;
    try { sessionStorage.setItem(SWITCHED, name === 'unmarked' ? 'left' : 'changed'); } catch (_) {}
  }
  // Above the PIN field and at it: this is another journal than before, or it can be one.
  function sayWhetherSwitched() {
    const name = policy?.journal_id;
    const note = switchNote();
    const says = !!note && note !== 'left' && !!name && name !== 'unmarked';
    const line = node('switched');
    put(line, 'hidden', !says);
    // Compared here too: a browser can refuse to change the note and still give it back.
    put(line, 'textContent', says && !notedAs(name) ? line.dataset.check : another);
    put(node('prompt'), 'textContent', says ? node('prompt').dataset.switched : prompt);
    // Named by id, so a line that is hidden would still be read out at the field.
    const tied = `${says ? 'dashboard-lock-switched ' : ''}dashboard-lock-words`;
    if (pin.getAttribute('aria-describedby') !== tied) pin.setAttribute('aria-describedby', tied);
  }
  // The owner has seen this journal open. From here on its lock is like any other. A page
  // that can't tell whose it still is shows what may be another's than the one that answers.
  function openedHere() {
    try { sessionStorage.removeItem(SWITCHED); } catch (_) {}
    if (policy) noteAnswer(unproved ? 'unmarked' : policy.journal_id);
    sayWhetherSwitched();
  }
  // The first journal to say its name on this page: whether it is the one the tab was in.
  function asBefore(name) {
    if (!stay) return true;
    const heard = lastHeard();
    if (heard && heard !== hashOf(name)) return false;
    try { sessionStorage.setItem(HEARD, hashOf(name)); } catch (_) {}
    return true;
  }
  // Where a page goes that isn't of the journal the tab was in. Its address can have that
  // one's search in it, unless it was opened here just now: that is for whoever answers.
  // It still takes a new page, because this one has read what the tab kept.
  const elsewhere = () => (window.solEntry?.fromBefore === false ? null : '/');
  // For the page's first view (shell_boot.js): whether it may open. In a tab that was in
  // a journal with a name, that waits until this one has said its own. False when the page
  // is on its way out. It throws when nobody answers, and the page offers to try again.
  async function mayOpen() {
    if (left) return false;
    if (journal || !lastHeard()) return true;
    const began = now();
    // The question that is out, or another that has taken its place meanwhile.
    let asked = null;
    while (pending && pending !== asked && journalName === null && !left) {
      asked = pending;
      await asked;
    }
    // Once more, for one that failed at once or was given up while the page was hidden.
    // One that got no answer in all its time has kept the owner waiting long enough.
    if (journalName === null && !left && (document.hidden || now() - began < 4000)) await whoAnswers();
    // The tab was in a journal with a name, and nothing says it is this one. Trying
    // again could go on like that for good.
    if (!journal && !left && journalName === 'unmarked') startOver(elsewhere());
    if (left) return false;
    if (!journal) throw Object.assign(new Error('journal unknown'), { name: 'JournalUnknown' });
    return true;
  }
  function answeredBy(name, on, own) {
    if (left) return;
    const stream = openNow();
    const current = on === stream;
    if (current && stream && (name !== 'unmarked' || !journal)) heardOn = stream;
    if (!journal) {
      // A page that hasn't had a name takes one only while nothing has broken since it
      // began: before its first stream, or on that one. If it was answered without a
      // name before, that one stream is all that ties the two together.
      if (name !== 'unmarked') {
        if (!own || (journalName !== null && (!current || !stream || stream !== unnamedOn))) unproved = true;
      } else if (current && stream) {
        if (own) unnamedOn = stream;
        else unproved = true;
      }
    }
    journalName = name;
    window.appEvents?.reach?.();
    if (name === 'unmarked') {
      window.dispatchEvent(new Event('sol-dashboard-journal-heard'));
      return;
    }
    const another = journal ? journal !== name : !asBefore(name);
    const path = journal ? '/' : elsewhere();
    journal = name;
    if (another) startOver(path, name);
    // What is on the page can be another's than the one that has said its name, so a
    // new page takes over once the owner has nothing unfinished in this one.
    else if (unproved) window.solRouter?.startOver ? window.solRouter.startOver() : startOver(location.pathname.match(/^\/app\/[^/]+\//)?.[0] || '/');
    else window.dispatchEvent(new Event('sol-dashboard-journal-heard'));
  }
  // Behind a new stream there can be another journal. The page asks as the stream
  // opens, and when that gets no usable answer it goes on asking, less and less often,
  // or it would stay on the screen as the old one's until the owner's next move.
  function hearAgain() {
    const stream = openNow();
    const over = !stream || stream === heardOn || left || bootFailed || suspended || document.hidden;
    if (over || stream !== hearFor) { clearTimeout(hearTimer); hearTimer = null; hearWait = 0; }
    hearFor = stream;
    if (over || hearTimer !== null) return;
    hearWait = Math.min(hearWait * 2 || 2000, 60000);
    hearTimer = setTimeout(() => { hearTimer = null; if (!refresh(true)) hearAgain(); }, hearWait);
  }
  // Leaves everything of this page's journal behind and opens `path` in a new page, or
  // without one the address this page has. `next`: the other journal that is known to
  // answer now.
  function startOver(path, next) {
    if (left) return;
    window.SolWrites?.otherJournal();
    leave(next);
    // The view goes with its reads, its timers and any question it asks a page
    // that is leaving.
    try { window.SolViews?.dispose?.(); } finally {
      if (path) window.location.replace(path);
      else window.solEntry.loadAgain();
    }
  }

  // Whether the journal that answers now is the one this page is of, for what comes
  // out of the page's memory or its history (router.js). 'same', or 'unread' while it
  // hasn't said: a journal answers without its name when it can't read it just then.
  // 'late' when a new stream opened meanwhile, also one that is gone again, so the
  // answer can be from before it.
  // 'nameless' when neither has one and no stream is open to tie the two together.
  // 'unproved' when it never had one and the stream has broken since, so nothing can
  // tell it from another. 'other' when this page is on its way out.
  async function sameJournal(forRead = false) {
    const heard = journalName !== null;
    const answer = await whoAnswers();
    if (left) return 'other';
    // What is asked for afresh still goes to a journal without a name, as long as it
    // is one that answers now: 'unnamed'.
    if (forRead && unproved && journalName === 'unmarked') {
      if (!answer?.name) return 'unread';
      if (answer.late) return 'late';
      return answer.name === 'unmarked' ? 'unnamed' : 'unproved';
    }
    if (unproved) return 'unproved';
    if (!answer?.name) return 'unread';
    if (answer.late) return 'late';
    if (journal) return answer.name === 'unmarked' ? 'unread' : 'same';
    return openNow() || (!heard && window.appEvents?.unbroken?.() !== false) ? 'same' : 'nameless';
  }

  // The same for a change (api.js): 'same', 'late' or 'no'. The name is enough, said
  // just now. With another stream since then, the answer can be from before it. Two
  // journals that never had a name can't be told apart.
  async function sameForChange() {
    const answer = await whoAnswers();
    if (left || !answer?.name || (answer.name === 'unmarked' ? journal : unproved)) return 'no';
    return answer.late ? 'late' : 'same';
  }

  // The same for reads (api.js), which can be many at once. On the stream that is open,
  // the page's own question does for all of them. Otherwise one does for every read
  // that was made before it went out, so its answer is never older than the read.
  let line = {};
  async function sameForReads() {
    const stream = openNow();
    if (stream && pending && pendingOn === stream) {
      await pending;
      if (left) return 'other';
      if (unproved) return unnamedHere() ? 'unnamed' : 'unproved';
      if (stream !== openNow()) return 'late';
      return stream === heardOn ? 'same' : 'unread';
    }
    const mine = line;
    mine.next ??= Promise.resolve(mine.out).then(() => {
      mine.next = null;
      mine.out = sameJournal(true);
      return mine.out;
    });
    return mine.next;
  }

  // The stream that has said this lock's own number (heartbeat), which is random, so that
  // stream is this journal's. And the number a stream said last.
  let confirmedOn = null;
  let announced = null;

  // An answer about the lock counts only when nothing is missing in it.
  const whole = next => typeof next?.enabled === 'boolean' && !!next.revision && typeof next.revision === 'string'
    && !!next.journal_id && typeof next.journal_id === 'string'
    && (!next.enabled || [0, 60, 300, 900].includes(next.timeout_seconds));

  // Whether an answer is of a lock that can't be told from another journal's. It is asked
  // before anything is learned from the answer. What is open in a page with a PIN stays
  // behind the lock it has. A name the page knows has to come back. Without one it goes by
  // the lock's number, or a new one said on the stream that said the old one and hasn't
  // broken since. "unmarked" and "off" say nothing of whose they are.
  function strange(next, on) {
    // Another name is another journal, and the page goes (answeredBy).
    if (journal) return next.journal_id === 'unmarked' && (!!policy?.enabled || !!next.enabled);
    if (!policy?.enabled || (next.enabled && next.revision === policy.revision)) return false;
    return !(confirmedOn && confirmedOn === on && on === openNow() && next.revision === announced);
  }

  // Which journal answers now: `{ name, revision }`, `{ refused: true }` when it answers but
  // won't say, `{ strange: true }` when it can't be told whose it is, or null when nothing
  // usable came. Always a read of its own, on
  // screen or off it: one that is already out can have been answered before
  // whatever asks this began.
  async function whoAnswers() {
    const mine = ++questions;
    try {
      const { status, data, proxy, on, opened, own } = await request('', undefined, { offScreen: true });
      if (proxy) return null;
      if (!left && (status === 401 || status === 403)) window.accessEnded?.('/');
      if (status >= 400 && status < 500) return { refused: true };
      if (status !== 200 || !whole(data)) return null;
      if (strange(data, on)) {
        // Nothing is sent from here on, until the page has taken a lock again. This can be
        // its own journal's all the same: from before the lock was last read, or by a change
        // this tab is saving. Then the page stays as it is meanwhile. Otherwise it is held,
        // and what was asked before counts no more.
        otherLock = true;
        if (mine > placed && !(policyWrite && !covered())) {
          supersede();
          failed(false, true);
        }
        refresh();
        return { strange: true };
      }
      placed = Math.max(placed, mine);
      answeredBy(data.journal_id, on, own);
      const still = () => on === openNow() && opened === openings();
      return { name: data.journal_id, revision: data.revision, still, late: !still() };
    } catch (_) {
      return null;
    }
  }

  // True once the page has this lock. `sure`: the caller knows it is this journal's.
  function accept(next, on, own, sure = false) {
    if (bootFailed || left) return false;
    if (!whole(next)) throw new Error('dashboard policy unavailable');
    if (!sure && strange(next, on)) {
      failed(false, true);
      return false;
    }
    if (policy?.enabled && now() < lastClock) saveGrant(null);
    if (policy?.revision !== next.revision || policy?.journal_id !== next.journal_id) {
      localGrant = null; clearEntry();
      node('forgot').open = false;
    }
    answeredBy(next.journal_id, on, own);
    if (left) return false;
    noteAnswer(next.journal_id);
    const toggled = policy?.enabled !== next.enabled;
    if (next.enabled && (toggled || offline)) focusPinOnPrompt = true;
    policy = next;
    outdated = otherLock = false;
    if (clearPinOnPolicy) {
      if (policy.enabled) saveGrant(null);
      clearPinOnPolicy = false;
    }
    if (toggled) window.dispatchEvent(new Event('sol-dashboard-policy'));
    root.toggleAttribute('data-dashboard-pin', next.enabled);
    checked = lastClock = now();
    offline = false;
    render(); publishPolicy();
    return true;
  }
  // Read only the owner's dashboard policy. No error path prints request bodies.
  // The app's word that the journal is away stands until the journal answers what
  // was asked after it, and again once a read gets no answer. This is the number of
  // the message it last answered under.
  let answeredUnder;
  const away = () => hostState?.availability === 'unavailable' && answeredUnder !== hostState.sequence;
  // `before`: asked each time this goes out, the second time after a refusal as well. It
  // throws, or gives a last look that is taken in the same turn as the send: from there
  // to the browser's own fetch nothing waits, in api.js neither.
  async function request(path, options, { again = false, offScreen = false, before = null } = {}) {
    const holds = before && await before();
    if (holds && !holds()) throw new Error('the PIN stays here');
    // The next page asks for itself, however long it takes to come.
    if (left) throw new Error('this page has left');
    const sent = ++requests;
    const on = openNow();
    const opened = openings();
    const own = window.appEvents?.unbroken?.() !== false;
    const controller = new AbortController();
    const deadline = setTimeout(() => controller.abort(), 8000);
    if (!options) out.add(controller);
    // An answer, or none, counts only for the word it was asked under: a slow one
    // to an earlier question says nothing against a newer one's.
    const under = hostState?.sequence;
    const heard = (answered) => { if (under === hostState?.sequence) answeredUnder = answered ? under : undefined; };
    try {
      const headers = { Accept: 'application/json' };
      if (options) headers['Content-Type'] = 'application/json';
      if (root.lang) headers['X-Solstone-Locale'] = root.lang;
      const response = await fetch('/api/dashboard-lock' + path, {
        method: options ? 'POST' : 'GET', credentials: 'same-origin', cache: 'no-store',
        redirect: 'error', headers, signal: controller.signal, body: options ? JSON.stringify(options) : undefined, offScreen
      });
      tabRefused = refusedByProxy(response) && inTab();
      if (refusedByProxy(response)) {
        clearTimeout(deadline);
        // On the full page api.js has already asked a refused read once more.
        const reasked = again || (!options && window.recoverFromLoopbackRefusal);
        if (!reasked && await restoreAccess(sent)) return request(path, options, { again: true, offScreen, before });
        if (!options && !continuityHost() && !tabRefused) reloadForAccess();
      }
      // A refusal is one whatever it is written in.
      const data = await response.json().catch(error => {
        if (options || response.ok) throw error;
        return null;
      });
      // The phone's proxy answers for a journal it can't reach with a 502.
      heard(response.status < (options ? 500 : 300));
      return { status: response.status, data, proxy: refusedByProxy(response), on, opened, own };
    } catch (error) {
      tabRefused = false;
      heard(false);
      throw error;
    } finally { clearTimeout(deadline); out.delete(controller); }
  }
  // `other`: a lock answered, but not one this page can take (strange). It stays that way
  // until the page takes one (accept), through answers that say nothing as well.
  function failed(invalid, other = false) {
    if (bootFailed) return;
    offline = true;
    otherLock ||= other;
    cover(); clearEntry(); render();
    if (invalid) { node('forgot').open = true; node('offline').hidden = true; }
  }
  // A question about the lock that gets no answer closes a page with a PIN, and one that
  // has met a lock it can't place.
  const closes = () => policy?.enabled || covered() || otherLock;
  // `ask`: the owner does, or the stream has just opened.
  function refresh(ask = false) {
    if (left || bootFailed) return;
    if (policyWrite && !covered() && !suspended) {
      policyWrite.recheck = true;
      return;
    }
    if (verifying) return;
    // The app says the journal can't be reached. That is the answer a read would
    // get, so none goes out. The app's next word asks again.
    if (away() && !ask) {
      // What was asked before the app said so tells nothing of now.
      if (pending && pendingFor !== hostState.sequence) { sequence++; pending = null; }
      if (!offline && closes()) failed(false);
      return;
    }
    const showing = hostState?.sequence;
    // A read from before the stream that is open now can be the last journal's word.
    const stream = openNow();
    if (pending && pendingFor === showing && (!stream || pendingOn === stream)) return pending;
    pendingFor = showing;
    pendingOn = stream;
    const ticket = ++sequence;
    const mine = ++questions;
    const job = (async () => {
      try {
        const answer = await request('');
        // Whoever waits for this one waits for the read that took its place. It still
        // says whose page this is, when it was asked before anything came between.
        if (ticket !== sequence) {
          if (!journal && answer.own && answer.status === 200 && whole(answer.data) && !strange(answer.data, answer.on)) answeredBy(answer.data.journal_id, answer.on, true);
          return pendingOn !== stream && pending ? await pending : undefined;
        }
        pending = null;
        if (answer.status !== 200) {
          const invalid = answer.data?.reason_code === 'dashboard_lock_invalid';
          if (invalid || closes()) failed(invalid);
          return;
        }
        // One from before the last answer (whoAnswers).
        if (mine < placed && strange(answer.data, answer.on)) {
          otherLock = true;
          return refresh();
        }
        if (accept(answer.data, answer.on, answer.own)) placed = Math.max(placed, mine);
        if (left) return;
        assess();
        if (whenProved && showing === hostState.sequence) {
          const proved = whenProved;
          whenProved = null;
          proved();
        }
      } catch (_) {
        if (ticket === sequence && closes()) failed(false);
      } finally {
        if (ticket === sequence) pending = null;
        hearAgain();
      }
    })();
    pending = job;
    return job;
  }
  // Until first admission the regular dashboard event stream has never
  // started. Watch only the public policy, so a host reset/repair opens a
  // visible lock screen without another PIN attempt or page reload. Without a mark
  // nothing says that it is this journal's reset: that page is held (strange).
  function scheduleColdCheck() {
    clearTimeout(coldTimer);
    if (left || !window.solDeferredDashboardEntry || document.hidden || suspended) return;
    coldTimer = setTimeout(async () => {
      if (!document.hidden && !suspended && window.solDeferredDashboardEntry) await refresh();
      scheduleColdCheck();
    }, 5000);
  }
  function supersede() { sequence++; pending = null; clearEntry(); }
  // sol-dashboard-locked fires on every cover, navigation and page hide
  // included. Hosts that must end something only on a real lock (a native
  // tile window) listen for this one instead.
  function engaged() {
    window.dispatchEvent(new Event('sol-dashboard-lock-engaged'));
    needPin();
  }
  // Nothing here may be seen until the PIN is entered, or the device's own lock
  // is opened: the page was locked, or its grant ran out. Said once each time,
  // for this page's own code.
  function needPin() {
    if (pinNeeded || left || !covered()) return;
    pinNeeded = true;
    window.dispatchEvent(new Event('sol-dashboard-pin-needed'));
  }
  // Whether a change has to wait for the PIN or the device's own lock. Judged when
  // something asks: a grant can run out on a page that is hidden, or is back with
  // the policy still being read, and nothing says so until that read is answered.
  // The device's own lock has the same time, from when it was last known open: the
  // app keeps it open that long, and says so when it doesn't. What a view saves as
  // the page is being hidden still goes, and so does what is sent under the short
  // cover of a move.
  function lockOpen(time) {
    if (!policy) return !covered();
    if (outdated || otherLock) return false;
    if (!deviceEnabled) return !policy.enabled || (!pinRequiredHere && valid(grant(), time));
    if (deviceActivity !== null) return time >= deviceActivity && time - deviceActivity < lifetime();
    return deviceLeft !== null && policy.timeout_seconds !== 0 && time >= deviceLeft && time - deviceLeft < lifetime();
  }
  function judgeLock() {
    if (pinNeeded || left) return true;
    const time = now();
    if (lockOpen(time) || (suspended && time >= leftAt && time - leftAt < 1000)) return false;
    if (!covered()) assess();
    // Whether the new policy asks for the PIN is for its answer to say, and a lock that
    // may be another journal's asks for none of this page's.
    else if (!movesAsking && !outdated && !otherLock) needPin();
    return covered();
  }
  function lock() {
    if (deviceEnabled) {
      deviceActivity = deviceLeft = null;
      pinRequiredHere = true;
      supersede(); cover(); render();
      engaged();
      sendDevice('dashboardLock.lock');
      return;
    }
    if (!policy?.enabled) return;
    supersede();
    saveGrant(null);
    announce('lock'); cover(); render();
    engaged();
  }
  // The journal can broadcast its commit before the Settings POST returns.
  // Let the saving tab apply its own receipt first. Other tabs react as usual.
  // Manual locks and hidden pages still cover immediately. A lost receipt
  // releases the hold and re-reads the journal, even if Settings was unmounted.
  // `under`: the number the change is sent under. The journal takes it only while its lock has that one.
  function beginSettingsWrite(under = policy?.revision) {
    if (policyWrite || covered() || document.hidden) return null;
    ++sequence;
    pending = null;
    const controller = new AbortController();
    const write = { recheck: false };
    policyWrite = write;
    const deadline = setTimeout(() => { controller.abort(); finish(); }, 8000);
    function finish() {
      if (policyWrite !== write) return;
      clearTimeout(deadline);
      policyWrite = null;
      if (write.recheck || controller.signal.aborted) refresh();
    }
    return { signal: controller.signal, finish, under };
  }
  // The receipt of the change `sent`. True when the page has the lock it is for, or had the one before it.
  function changed(next, sent) {
    if (bootFailed) return false;
    supersede();
    // A receipt that comes after another change, or from elsewhere, opens nothing and is told to nobody.
    const current = whole(next) && (!policy || [sent?.under, next.revision].includes(policy.revision));
    if (!current || (journal && next.journal_id !== journal) || !accept(next, undefined, undefined, true)) {
      refresh();
      return false;
    }
    if (policy.enabled && !deviceEnabled) {
      pinRequiredHere = false;
      // The setting-changing page alone remains admitted under the new revision.
      const privateId = tab + ':' + Math.random().toString(36).slice(2);
      storageBlocked = !write(grantKey(), { privateId });
      saveGrant({ revision: policy.revision, activity: now(), privateId });
    }
    announce('changed'); assess();
    return true;
  }
  function cooldown(seconds) {
    clearEntry(); setFormEnabled(false);
    error.textContent = error.dataset.wait;
    const ends = now() + Math.max(1, Number(seconds) || 1) * 1000;
    function tick() {
      const left = Math.max(0, Math.ceil((ends - now()) / 1000));
      node('seconds').textContent = left ? String(left) : '';
      if (!left) { clearEntry(); pin.focus({ preventScroll: true }); }
    }
    cooldownTimer = setInterval(tick, 250); tick();
  }
  // The PIN is for the lock on the screen, so the journal that answers has to show that
  // very lock first, each time the PIN goes. A link can be dead for a while before the
  // page knows. A changed lock gets none, in the same journal neither: it is asked for
  // again. An answer from before another stream opened proves nothing, and is asked for
  // once more. Hiding or leaving the page ends the press.
  async function lockAnswers(ticket, shown) {
    for (let asked = 0; asked < 2; asked += 1) {
      const answer = await whoAnswers();
      if (ticket !== sequence || !(answer?.name || answer?.strange)) break;
      if (answer.revision !== shown.revision) {
        clearEntry(); await refresh();
        break;
      }
      if (!answer.late) return () => ticket === sequence && answer.still();
    }
    throw new Error('the PIN stays here');
  }
  form.addEventListener('submit', async event => {
    event.preventDefault();
    // Nobody sees the page now, so nobody is entering this PIN for it.
    if (suspended) { pin.value = ''; return; }
    if (!covered() || document.hidden || deviceEnabled || verifying || cooldownTimer !== null || !policy?.enabled || offline || bootFailed || !/^[0-9]+$/.test(pin.value)) return;
    const ticket = ++sequence;
    pending = null;
    verifying = true; setFormEnabled(false);
    const value = pin.value; pin.value = '';
    const shown = policy;
    try {
      const { status, data, on, own } = await request('/verify', { pin: value, revision: shown.revision },
        { before: () => lockAnswers(ticket, shown) });
      if (ticket !== sequence || document.hidden || suspended) return;
      if (status === 429) { cooldown(data.retry_after); return; }
      if (status === 401) { error.textContent = error.dataset.wrong; return; }
      if (status === 409) { clearEntry(); await refresh(); return; }
      if (status !== 200 || data.revision !== policy.revision) { failed(data?.reason_code === 'dashboard_lock_invalid'); return; }
      if (!accept(data, on, own)) return;
      clearEntry();
      pinRequiredHere = false;
      storageBlocked = false;
      saveGrant({ revision: policy.revision, activity: now() });
      assess();
    } catch (_) { if (ticket === sequence) failed(false); }
    finally {
      if (ticket === sequence && cooldownTimer === null) {
        verifying = false; setFormEnabled(true);
        if (covered() && !offline) pin.focus({ preventScroll: true });
        if (whenProved) refresh();
      }
    }
  });
  form.addEventListener('click', event => {
    const button = event.target.closest('button');
    if (button?.hasAttribute('data-lock-digit')) pin.value += button.dataset.lockDigit;
    else if (button === node('delete')) pin.value = pin.value.slice(0, -1);
    else return;
    pin.focus({ preventScroll: true });
  });
  pin.addEventListener('input', () => { pin.value = pin.value.replace(/[^0-9]/g, ''); });
  document.addEventListener('click', event => {
    if (!event.target.closest?.('#dashboard-lock-now, [data-sol-lock-now]')) return;
    // Taken here, so a view doesn't take it for a tap outside what it has open.
    event.preventDefault();
    lock();
  });
  // A fresh start gives up what is open here, so it asks first. Nothing of it is shown,
  // and nothing goes with the new page.
  // A page that never got past its lock has nothing open.
  node('today').addEventListener('click', () => {
    if (window.solDeferredDashboardEntry) { startOver('/'); return; }
    node('leave').hidden = false; node('leave-no').focus();
  });
  node('leave-no').addEventListener('click', () => { node('leave').hidden = true; node('today').focus(); });
  node('leave-yes').addEventListener('click', () => { startOver('/'); });
  node('retry').addEventListener('click', () => {
    if (bootFailed) window.solPageAnswers().then(answers => { if (answers && !left) location.reload(); });
    else refresh(true);
  });
  screen.addEventListener('cancel', event => event.preventDefault());
  // The lock is over the page, not in it. A view would take a tap on its keys for one
  // outside what the owner has open there, and close that.
  for (const kind of ['keydown', 'pointerdown', 'click']) {
    screen.addEventListener(kind, event => event.stopPropagation());
  }

  // The page was shown or hidden, so what is asked from here on is asked anew.
  function turned() {
    line = {};
    window.appEvents?.turned?.();
  }
  function suspend() {
    turned();
    if (suspended) return;
    suspended = true; clearTimeout(coldTimer); supersede();
    leftAt = !covered() && lockOpen(now()) ? now() : 0;
    // A native veil can hide the WebView before the first policy read finishes.
    // Complete discovery behind that veil; reveal() still requires visibility.
    if (deviceHost() && !policy) refresh();
    if (deviceEnabled) { deviceLeft = deviceActivity ?? deviceLeft; deviceActivity = null; cover(); return; }
    if (!policy?.enabled && !covered()) return;
    if (policy?.enabled && policy.timeout_seconds === 0 && !covered()) {
      const value = grant();
      if (valid(value, now())) saveGrant({ ...value, leaving: { tab, at: now() } });
    }
    if (storageBlocked) localGrant = null;
    cover();
  }
  function resume() {
    turned();
    if (document.hidden || !onScreen()) return;
    const returning = suspended;
    suspended = false;
    // Typed while nobody saw the page.
    if (returning) pin.value = '';
    if (returning) sentPolicy = null;
    if (returning && !deviceEnabled && policy?.enabled) {
      cover();
      const value = grant();
      if (value?.leaving && valid(value, now())) saveGrant({ ...value, leaving: null });
    }
    // A page that came unseen hasn't been open for anybody until now.
    if (returning || covered() || switchNote()) refresh();
    scheduleColdCheck();
  }
  function activity(event) {
    if (!policy?.enabled && !deviceEnabled) return;
    const wasOpen = !covered();
    assess();
    if (covered()) {
      if (wasOpen || !screen.contains(event.target)) {
        event.preventDefault(); event.stopImmediatePropagation();
      // The lock's own keys and presses need no one else, and a view can listen before
      // they get to the screen. A click goes on to the lock's button.
      } else if (event.type !== 'click') event.stopImmediatePropagation();
      return;
    }
    if (!event.isTrusted || document.hidden) return;
    if (deviceEnabled) {
      if (now() - deviceActivity >= 500) { deviceActivity = now(); assess(); }
      return;
    }
    const value = grant();
    if (value && now() - value.activity >= 500) {
      saveGrant({ ...value, activity: now() });
      assess();
    }
  }
  // A native host's tile window is part of this journal's view. Its owner input
  // keeps the device deadline from locking the journal (and closing the tile)
  // mid-use. It never unlocks or reveals: a covered or hidden page ignores it.
  function deviceActivityFromHost() {
    if (!deviceEnabled || deviceActivity === null || covered() || document.hidden || suspended) return;
    if (now() - deviceActivity >= 500) { deviceActivity = now(); assess(); }
  }
  for (const kind of ['pointerdown', 'keydown', 'wheel', 'touchstart', 'click']) {
    window.addEventListener(kind, activity, { capture: true, passive: false });
  }
  document.addEventListener('play', event => { if (covered()) event.target.pause?.(); }, true);
  window.addEventListener('storage', event => {
    if (event.key === signalKey) {
      const notice = stored(signalKey);
      if (!notice || (policy?.journal_id && policy.journal_id !== notice.journal)) return;
      if (notice.action === 'lock' && policy?.enabled) { supersede(); localGrant = null; assess(); engaged(); }
      else if (notice.action === 'changed') { outdated = true; supersede(); cover(); refresh(); }
    } else if (policy?.enabled && event.key === grantKey()) {
      const value = grant();
      if (!value) supersede();
      assess();
    }
  });
  document.addEventListener('visibilitychange', () => document.hidden ? suspend() : resume());
  window.addEventListener('pagehide', suspend);
  window.addEventListener('pageshow', event => { if (event.persisted) resume(); });
  window.addEventListener('online', () => refresh());
  new MutationObserver(() => {
    if (covered() && document.title !== coverTitle()) {
      title = document.title;
      document.title = coverTitle();
    }
  }).observe(document.querySelector('title'), { childList: true, subtree: true, characterData: true });

  // The settings view calls changed only with the journal's successful write
  // response. Native admission belongs only to this document.
  window.solDashboardLock = {
    changed, lock, refresh, beginSettingsWrite, deviceState, deviceScreenLocked,
    // For continuity.js: whose journal this is, as last read and as read now.
    // The last name it was known by, or 'unmarked' if it never had one.
    get journalName() { return journal ?? journalName; },
    whoAnswers,
    sameJournal,
    sameForReads,
    sameForChange,
    // Nothing can have come between since the page began, or this journal has said its
    // name on the stream that is open now.
    get proven() {
      const stream = openNow();
      return !left && !unproved && (window.appEvents?.unbroken?.() !== false || (!!stream && stream === heardOn));
    },
    // Neither the page's journal nor the one on the stream that is open has a name, so
    // nothing will tell the two apart. On any other stream, or none, it is asked.
    get nameless() { return unnamedHere(); },
    // The last to answer has a name, and can be another than the page's.
    get doubtful() { return unproved && journalName !== 'unmarked'; },
    startOver,
    mayOpen,
    stay,
    // The owner's access has ended (api.js).
    leave,
    get left() { return left; },
    deviceActivity: deviceActivityFromHost,
    deviceUnlockVersion: 1,
    // Nothing here may be seen, or done, until the PIN is entered.
    get pinNeeded() { return judgeLock(); },
    // A lock answered that may be another journal's, and none of this page's has since.
    get held() { return otherLock; },
    get deviceSupported() { return deviceSupported; },
    get deviceEnabled() { return deviceEnabled; },
    openDeviceSettings() {
      if (deviceSupported && !covered() && !document.hidden) sendDevice('dashboardLock.openSettings');
    },
    // Whether the page may show another view: 'open', 'locked', or 'unread'
    // when the policy couldn't be read, which says nothing about the lock.
    async beforeNavigation() {
      if (!policy?.enabled && !covered()) { refresh(); return 'open'; }
      cover();
      movesAsking += 1;
      try {
        await refresh();
      } finally {
        movesAsking -= 1;
      }
      if (!covered()) return 'open';
      return offline || !policy || outdated ? 'unread' : 'locked';
    },
    get enabled() { return !!policy?.enabled || deviceEnabled; },
    get covered() { return covered(); },
    heartbeat(revision) {
      const stream = openNow();
      if (stream && policy?.enabled && revision === policy.revision) confirmedOn = stream;
      announced = revision;
      if (document.hidden || suspended || verifying) return;
      answeredUnder = hostState?.sequence;
      if (policyWrite && !covered() && revision !== policy?.revision) {
        policyWrite.recheck = true;
        return;
      }
      if (revision === 'off' && !policy && !covered() && !deviceHost()) return;
      if (typeof revision !== 'string' || revision !== policy?.revision || offline) {
        // A read that is already out may still answer with the old one.
        if (policy && !outdated && typeof revision === 'string' && revision !== policy.revision) {
          outdated = true;
          supersede();
        }
        if (policy?.enabled || (revision && revision !== 'off')) cover();
        refresh(); return;
      }
      checked = now(); publishPolicy(); assess();
      // The question that would end it can have been dropped.
      if (otherLock) refresh();
    }
  };
  const hostDropEvent = window.solstoneImportContract && window.solstoneImportContract.drop;
  if (hostDropEvent) {
    window.addEventListener(hostDropEvent, event => {
      if (!covered() && (policy?.enabled || deviceEnabled)) assess();
      if (!covered()) return;
      event.preventDefault();
      event.stopImmediatePropagation();
    });
  }
  if (continuityHost()) {
    hostState = readHostState(continuityHost()[hostWords.property]);
    window.addEventListener(hostWords.event, event => hostSays(readHostState(event.detail)));
  }
  if ((deviceHost() && document.hidden) || !onScreen()) suspended = true;
  if (covered()) { cover(); refresh(); scheduleColdCheck(); }
  // Whose page this is, before anything can come between.
  else refresh();
  if (continuityHost()) {
    if (hostState) answerHost();
    tellHost(hostWords.ready).then(reply => hostSays(readHostState(reply)));
  }
})();
