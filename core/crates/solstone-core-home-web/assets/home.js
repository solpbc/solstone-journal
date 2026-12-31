// SPDX-License-Identifier: AGPL-3.0-only
// Copyright (c) 2026 sol pbc

(function () {
  // Home on the view contract: everything below runs when home is mounted,
  // and what it adds to the page goes when it is disposed. Home reads again
  // on the stream's reconnect by itself (connectionRecovery).
  window.SolViews.register('home', { rereadsOnReconnect: true, needs, mount: mountHome });

  const WEEK_PAGE = '/app/home/week/';
  const ORIGINALS_PAGE = '/app/home/originals/';

  function accountTimeFromFragment(hash = window.location.hash) {
    return hash?.match(/^#today=(\d{4}-\d{2}-\d{2}T\d{2}:\d{2})$/)?.[1];
  }

  const accountQueryAt = (time) => (time ? '?today=' + time : '');
  const pulseUrl = (time) => '/app/home/api/pulse' + accountQueryAt(time);
  const weekStem = (pathname) => (pathname.startsWith(WEEK_PAGE) ? pathname.slice(WEEK_PAGE.length).split('/')[0] : '');

  // A week and the originals are pages of home that read only their own.
  async function needs(route, read) {
    const stem = weekStem(route.pathname);
    if (stem) await window.HomeWeek.needs(stem, read);
    else if (route.pathname.startsWith(ORIGINALS_PAGE)) await window.HomeOriginals.needs(read, route.place);
    else await read(pulseUrl(accountTimeFromFragment(route.hash)));
  }

  // Going back to today shows it as it was left: the side of the day card that
  // was chosen, and the lists that were opened. Kept by the id of that step in
  // the browser's history, for the day it was left on.
  const STEPS = 50;
  const steps = new Map();
  const stepId = () => window.history?.state?.solRoute?.id;

  // Text above the passage being read can change height at any time: a status
  // note comes or goes, a newer story replaces this one, a font arrives. This
  // remembers which passages were on screen, and where, and puts the one being
  // read back where it was. If its own words changed, an unchanged one above it
  // is put back instead, and with none the page is left alone. The browser does
  // this itself on some versions, but never for a passage drawn again. It only ever
  // answers a change in the page: while the reader is moving it stands aside,
  // and then remembers afresh from wherever they stopped.
  const PASSAGES = 'p, li, h1, h2, h3, h4, blockquote, pre, dt, dd, summary, button, a';
  // Connections and the week. While they stand side by side, a line in one
  // cannot be held without moving the other, so the row is held by its top.
  const ROW = '.pulse-pair--two';
  // A list of names shows only its first few, so a new one pushes the last off
  // and every name between moves a row while the list stays where it was. A name
  // is held by itself while it is there. When it goes, its list is held by its
  // top, and it is the end of the list that stands in for a line below it.
  const LIST = 'data-place-list';
  const READING_LINE = 0.3;
  const STILL_MS = 150;
  const RESTORE_MS = 10000;

  function keepPlace(ctx, root) {
    let seen = [];
    // The lists the passages in view belong to, and the one that is held since
    // the name being read went from it.
    let lists = [];
    let held = null;
    let at = 0;
    let moving = false;
    let still = null;
    // Our own redraw is laid out next, and no one has touched the page.
    let drew = false;
    // After a back, the router holds the page at the place it was left until
    // the reader's first input, or for this long.
    let restoring = window.solRouter?.arrival?.() === 'pop' || Boolean(ctx.place);

    function look() {
      moving = false;
      seen = [];
      lists = [];
      held = null;
      at = window.scrollY || 0;
      if (at <= 0) return;
      const line = window.innerHeight * READING_LINE;
      const row = root.querySelector(ROW);
      const [one, two] = row ? Array.from(row.children, function (el) { return el.getBoundingClientRect(); }) : [];
      const beside = Boolean(two) && two.top < one.bottom;
      const see = function (el, text) {
        const box = el.getBoundingClientRect();
        if (!box.height || box.bottom <= 0 || box.top >= window.innerHeight) return;
        const off = box.top > line ? box.top - line : Math.max(0, line - box.bottom);
        const within = text ? null : el.closest('[' + LIST + ']');
        let list = within && lists.find(function (other) { return other.el === within; });
        if (within && !list) {
          const { top, bottom } = within.getBoundingClientRect();
          list = { el: within, text: LIST + ' ' + within.getAttribute(LIST), top, bottom };
          lists.push(list);
        }
        seen.push({ el, text: text || el.tagName + ' ' + el.textContent, top: box.top, off, list });
      };
      root.querySelectorAll(PASSAGES).forEach(function (el) { if (!beside || !row.contains(el)) see(el); });
      if (beside) see(row, ROW);
      seen.sort(function (a, b) { return a.off - b.off; });
    }

    function wait() {
      moving = true;
      ctx.clearTimeout(still);
      still = ctx.setTimeout(look, STILL_MS);
    }

    // Finds a remembered passage that is still on the page, in place or drawn
    // again with the same words. Words that appear twice name neither.
    function finder() {
      let drawn = null;
      return function (passage) {
        if (passage.el.isConnected && passage.el.getClientRects().length) return true;
        if (!drawn) {
          drawn = new Map();
          root.querySelectorAll(PASSAGES).forEach(function (el) {
            const text = el.tagName + ' ' + el.textContent;
            drawn.set(text, drawn.has(text) ? null : el);
          });
          root.querySelectorAll('[' + LIST + ']').forEach(function (el) { drawn.set(LIST + ' ' + el.getAttribute(LIST), el); });
          drawn.set(ROW, root.querySelector(ROW));
        }
        const again = drawn.get(passage.text);
        if (!again || !again.getClientRects().length) return false;
        passage.el = again;
        return true;
      };
    }

    // What to put back, by which edge, and from where. First the passage being
    // read, then the list it was in. When its words changed, the nearest
    // unchanged thing above it: one below would move the page by however much
    // the new words are longer.
    function standing(here) {
      const read = seen[0];
      if (!held && here(read)) return { passage: read, edge: 'top' };
      const list = held || read.list;
      if (list && here(list)) return { passage: list, edge: 'top', list };
      const above = seen.filter(function (other) { return other !== read && other.top < read.top; })
        .map(function (other) { return { passage: other, edge: 'top', at: other.top }; })
        .concat(lists.filter(function (other) { return other !== list && other.bottom <= read.top + 1; })
          .map(function (other) { return { passage: other, edge: 'bottom', at: other.bottom }; }))
        .sort(function (a, b) { return b.at - a.at; });
      return above.find(function (other) { return here(other.passage); });
    }

    function hold() {
      const redrawn = drew;
      drew = false;
      if (moving || restoring) return;
      if (!seen.length) { wait(); return; }
      const ours = redrawn && Boolean(held || seen[0].list || seen[0].text === ROW);
      const now = window.scrollY || 0;
      const page = document.scrollingElement || document.documentElement;
      // Something else has moved the page since: the reader, a focus, or the
      // browser's own anchoring. That stands, so look again rather than undo it.
      // When a list of names, or the row it stands in, is drawn again it can only
      // be the anchoring, which may have followed something the reader wasn't on:
      // what is remembered says where they were. For any other line it stands:
      // when the status card grows below one, it keeps the story in place.
      // A page that got too short for the place it was at is no one's move. The
      // end of a page can be part of a pixel past what its whole height says.
      if (!ours && Math.abs(now - at) > 1 && at <= page.scrollHeight - window.innerHeight + 1) { wait(); return; }
      const here = finder();
      const found = standing(here);
      if (!found) { look(); return; }
      const { passage, edge, list } = found;
      const moved = passage.el.getBoundingClientRect()[edge] - passage[edge];
      if (Math.abs(moved) >= 1) {
        window.scrollTo({ top: now + moved, left: window.scrollX || 0, behavior: 'instant' });
      }
      at = window.scrollY || 0;
      const off = passage.el.getBoundingClientRect()[edge] - passage[edge];
      if (at > 0 && Math.abs(off) < 1) {
        // Remember afresh, with whatever this change brought. The passage being
        // read still comes first. One that only stood in for it does not: what
        // is being read is then what that passage was changed to.
        const read = passage === seen[0] ? passage.el : null;
        look();
        seen.forEach(function (other) { other.top -= off; });
        lists.forEach(function (other) { other.top -= off; other.bottom -= off; });
        seen.sort(function (a, b) { return (b.el === read) - (a.el === read); });
        // A list goes on being held until the reader moves. The names now under
        // the eye are not what they chose to read, so they are not followed.
        if (list && seen.length) held = { el: list.el, text: list.text, top: list.top };
        return;
      }
      // At the very top, or on a page too short to reach its place, what shows
      // is not what was being read. The same passages are kept, each where it
      // now stands beside this one.
      seen.concat(lists, held || []).forEach(function (other) {
        if (other === passage || !here(other)) return;
        const box = other.el.getBoundingClientRect();
        other.top = box.top - off;
        other.bottom = box.bottom - off;
      });
    }

    ctx.on(window, 'scroll', function () {
      if (moving) wait();
      else if (!seen.length || Math.abs((window.scrollY || 0) - at) > 1) hold();
    }, { passive: true });
    ctx.on(window, 'touchstart', function () {
      restoring = false;
      moving = true;
      ctx.clearTimeout(still);
    }, { capture: true, passive: true });
    // A press or a key changes the page on purpose, so it is not undone.
    ['touchend', 'touchcancel', 'pointerdown', 'wheel', 'keydown', 'click'].forEach(function (type) {
      ctx.on(window, type, function () { restoring = false; wait(); }, { capture: true, passive: true });
    });
    if (restoring) ctx.setTimeout(function () { if (restoring) { restoring = false; look(); } }, RESTORE_MS);
    if (typeof window.ResizeObserver !== 'function') return { check: hold };
    const watcher = new window.ResizeObserver(hold);
    // A shell from before an update may not offer to look after it.
    if (typeof ctx.observe === 'function') ctx.observe(watcher);
    else ctx.onDispose?.(function () { watcher.disconnect(); });
    watcher.observe(root);
    // Part of the page was drawn again. Watching afresh always reports once,
    // after the whole change is laid out and before it is seen, even when the
    // page came out the same height.
    return { check() { drew = !moving; watcher.unobserve(root); watcher.observe(root); } };
  }

  function mountHome(ctx) {
    const reportHomeReady = ctx.ready;

    const accountTime = accountTimeFromFragment();
    const accountQuery = accountQueryAt(accountTime);
    const PULSE_URL = pulseUrl(accountTime);
    const BRIEFING_URL = '/app/home/api/briefing' + accountQuery;
    const FIRST_MINUTES_URL = '/app/home/api/first-minutes';
    const AGENTS_STATE_URL = '/app/agents/api/state';
    const SOURCES_CATALOG_URL = '/app/sources/api/catalog';
    const SHELL_BADGES_URL = '/api/shell/badges';
    const SYSTEM_RESTART_URL = '/api/system/restart';
    const RESTART_WAIT_MS = 30000;
    const RESTART_LOOK_MS = 3000;
    const SETUP_ACTION_URL = '/init/api/action';
    const LANGUAGE_NOTE_URL = '/app/home/api/language-note';
    // The page's sections in the order they stand. A live refresh that brings a
    // section back inserts it after whichever of these is already there.
    const SURFACE_ORDER = ['vitals', 'ready-to-shape', 'getting-started', 'account', 'pair', 'welcome'];
    const ACCOUNT_SIDES = ['today', 'yesterday'];

    const SERVICE_NAMES = {
      supervisor: window.JournalI18n.render('journal.window.health.service.names.supervisor.system.manager'),
      convey: window.JournalI18n.render('journal.window.health.service.names.convey.web.interface'),
      cortex: window.JournalI18n.render('journal.window.health.service.names.cortex.model.runtime'),
      sense: window.JournalI18n.render('journal.window.health.service.names.sense.media.processor'),
      observe: window.JournalI18n.render('journal.window.health.service.names.observe.screen.audio'),
      think: window.JournalI18n.render('journal.window.health.service.names.think.background.analysis'),
      importer: window.JournalI18n.render('journal.window.health.service.names.importer.file.importer'),
      schedule: window.JournalI18n.render('journal.window.health.service.names.schedule.task.scheduler'),
      spl: window.JournalI18n.render('journal.window.health.service.names.spl.private.network'),
      parakeet: window.JournalI18n.render('journal.window.health.service.names.parakeet.transcription'),
    };

    const PIN_OFFER_KEYS = {
      body: 'journal.window.pin.offer.body.text',
      places: 'journal.window.pin.offer.map.text',
      location: 'journal.window.pin.offer.map.location.text',
      unnamed: 'journal.window.pin.offer.speakers.text',
      named: 'journal.window.pin.offer.speakers.named.text',
      experiences: 'journal.window.pin.offer.experiences.text',
    };

    let homeInitialized = false;
    let interactionsWired = false;
    let realtimeWired = false;
    let root = null;
    let surface = null;
    let lastPulse = null;
    let noticeUnread = null;
    let noticeUnreadRequest = null;
    let noticeUnreadStale = false;
    let noticeUnreadFollow = false;
    let languageNoteTag = null;
    let languageNoteDismissed = false;
    let lastBackupIssue = null;
    let backupObservedAt = null;
    let shellBadges = isPlainObject(window.solShellBadges) ? window.solShellBadges : null;
    let shellBadgesFallbackRequested = false;
    let securityState = null;
    let securityReadFailed = false;
    let securityReadVersion = 0;
    let securityRestartInFlight = false;
    let securityRestartError = '';
    let lastSecurityPayload = null;
    let pulseRequest = null;
    let dropPulseRequest = null;
    let pulseAskedAt = null;
    // The reader's place on the first page (keepPlace).
    let place = null;
    let vitalsRequest = null;
    let narrativeRequest = null;
    let trailingPulseRefresh = null;
    let pulseReadVersion = 0;
    let pulseAppliedVersion = 0;
    let pulseReadFailed = false;
    let pulseObservedAt = null;
    let heldWorkSnapshot = null;
    let heldWorkCurrent = false;
    let pageLoadedAt = Date.now();
    let queuedWorkAuthoritySeen = false;
    let heldWorkExpiry = null;
    // The yesterday side's account: the pulse's copy at a full paint, then each
    // briefing read's.
    let briefingData = null;
    // Briefing reads in the order they were asked, and the newest one shown.
    let briefingReadVersion = 0;
    let briefingAppliedVersion = 0;
    let briefingAnswered = false;
    let briefingError = null;
    // Which side of the day switch the last full paint opened on. A live
    // refresh never re-decides it, so the switch does not move under the owner.
    // Null in the welcome state, which has no switch.
    let paintedSide = null;
    let selectedSide = null;
    // What the step this page came back to was left with, until it is painted.
    // Any other visit to it opens afresh, and what was chosen before is over.
    let leftWith = ctx.place || (window.solRouter?.arrival?.() === 'pop' ? steps.get(stepId()) : null);
    if (!leftWith) steps.delete(stepId());
    // The originals list's whole-list item total: undefined until read, null
    // when it couldn't be read. Page state, not pulse data, so every re-render
    // of the status block keeps it.
    let originalsTotal;
    let isFirstPage = false;
    const ACTIVITY_PREVIEW = 6;
    let todayActivitiesExpanded = false;
    let yesterdayActivitiesDay = null;
    let yesterdayActivitiesData = null;
    let yesterdayActivitiesExpanded = false;
    let yesterdayActivitiesVersion = 0;
    let yesterdayActivitiesInFlight = null;
    let yesterdayActivitiesStale = false;
    let mentionsOpen = false;
    // The day each connection was last mentioned, for the journal day it was
    // read on, and what the days were last asked for.
    let connectionDays = { today: '', of: new Map() };
    let connectionDaysAsked = null;

    let firstMinutesPayload = null;
    let firstMinutesClosed = false;
    let setupPayload = null;
    let agentsPayload = null;
    let agentsSettled = false;
    let sourcesPayload = null;
    let sourcesSettled = false;
    let sourcesRequest = null;
    let firstMinutesRequest = null;
    let agentsRequest = null;
    let downloadTimer = null; // what stops it
    let speechRetryInFlight = false;
    let speechRetryError = '';
    let speechRetryFor = null; // the attempt it's about

    function esc(value) {
      return String(value ?? '')
        .replace(/&/g, '&amp;')
        .replace(/</g, '&lt;')
        .replace(/>/g, '&gt;')
        .replace(/"/g, '&quot;')
        .replace(/'/g, '&#39;');
    }

    function renderInlineBackticks(value) {
      const raw = String(value ?? '');
      let out = '';
      let last = 0;
      const re = /`([^`\n]+)`/g;
      let match;
      while ((match = re.exec(raw)) !== null) {
        out += esc(raw.slice(last, match.index));
        out += '<code class="pulse-activity-code">' + esc(match[1]) + '</code>';
        last = re.lastIndex;
      }
      out += esc(raw.slice(last));
      return out;
    }

    function markdown(raw) {
      if (window.AppServices && typeof window.AppServices.renderMarkdown === 'function') {
        return window.AppServices.renderMarkdown(raw || '');
      }
      return esc(raw || '').replace(/\n/g, '<br>');
    }

    // Home's reads belong to this mount, through the page's read store. Home
    // keeps one read of each in flight itself (pulseRequest and the rest), so
    // each one it starts is a read of its own.
    function apiJson(url) {
      return ctx.read(url, { fresh: true });
    }

    // Initial paint and live updates share the same observation. Event bursts
    // must not queue whole-journal reads while that observation is in flight.
    // Which of pulse and briefing the page still has to read, each on its own: a
    // page that opened into an outage reads again on the stream's first connect
    // (connectionRecovery). Only an answer the page used takes one out.
    const needsRead = new Set();

    function readPulse() {
      if (!pulseRequest) {
        const abort = window.SolStore?.createAbort?.();
        // Letting go is the page's own act: the read ends here at once, and a
        // reply that still lands is no one's, whatever the network did.
        const letGo = new Promise(function (_, reject) {
          dropPulseRequest = function () {
            reject(new Error('home: pulse read let go'));
            abort?.abort();
          };
        });
        const read = ctx.read(PULSE_URL, abort ? { fresh: true, signal: abort.signal } : { fresh: true });
        const request = Promise.race([letGo, read]).catch(function (error) {
          if (pulseRequest === request) needsRead.add('pulse');
          throw error;
        }).finally(function () { if (pulseRequest === request) pulseRequest = null; });
        pulseAskedAt = Date.now();
        pulseRequest = request;
      }
      return pulseRequest;
    }

    // A read asked before the link was lost may never be answered. It is let
    // go when the link is back, so the next one doesn't wait behind it.
    function dropPulseRead() {
      if (!pulseRequest) return;
      pulseAppliedVersion = ++pulseReadVersion;
      pulseRequest = null;
      vitalsRequest = null;
      narrativeRequest = null;
      dropPulseRequest();
    }

    // What a failed read says: 'transient', 'denied' or 'failed'. A shell loaded
    // before an update has no answer to give, and then every failure is shown.
    function readKind(error) {
      return typeof window.readOutcome === 'function' ? window.readOutcome(error) : 'failed';
    }

    // ── What was last confirmed, while an answer is late ──
    // A phone or tablet loses its link for a moment all day long, and what the
    // page last confirmed stays as it was meanwhile. Two clocks end that. Health
    // is only as good as its age, so it runs out on time whatever the link or
    // the reader is doing. A story or a count is still what the journal said, so
    // it waits out a lost link in silence. Its clock runs only while the journal
    // can be reached and someone is looking, and it adds up: coming back never
    // starts it again, or a failure that lasts would never be said to a reader
    // who only looks in. A source that ran out says so until it is confirmed.
    const KEEP_MS = 30000;
    const ASK_AGAIN_MS = 3000;
    const kept = new Map(); // source -> when it runs out, on its own clock
    const overdue = new Set(); // sources whose failure is showing
    let streamUp = false;
    // The page rests, and its return is still to come (continuity.js).
    let returnOwed = false;
    let reached = 0; // time spent in reach and in view, before `reachedSince`
    let reachedSince = null; // null while out of reach or out of view
    let keptTimer = null;
    let askTimer = null;

    const KEPT = {
      pulse: {
        health: true,
        read() { refreshVitals(); refreshNarrative(); },
        overdue() { pulseReadFailed = true; if (lastPulse) renderVitals(lastPulse); },
      },
      briefing: {
        read() { refreshBriefing(); },
        overdue() { briefingAppliedVersion = briefingReadVersion; showBriefingError(briefingError); },
      },
      firstMinutes: { read() { readFirstMinutes(); }, overdue() { forgetFirstMinutes(); } },
      agents: { read() { readAgents(); }, overdue() { showAgentsFailed(); } },
      notices: { read() { refreshNoticeUnread(); }, overdue() { markNoticeUnreadStale(); } },
    };

    function reachedMs() {
      return reached + (reachedSince === null ? 0 : Date.now() - reachedSince);
    }

    function clockOf(source) {
      return KEPT[source].health ? Date.now() : reachedMs();
    }

    // `asked` is when the read that brought nothing was asked, on that clock.
    function keep(source, asked) {
      if (overdue.has(source)) return;
      if (!kept.has(source)) kept.set(source, asked + KEEP_MS);
      checkKept();
      askAgain();
    }

    function confirmed(source) {
      needsRead.delete(source);
      kept.delete(source);
      overdue.delete(source);
    }

    // A failure that shows at once, and stays until this source is confirmed.
    function failed(source) {
      kept.delete(source);
      overdue.add(source);
    }

    function checkKept() {
      if (keptTimer !== null) ctx.clearTimeout(keptTimer);
      keptTimer = null;
      let next = Infinity;
      Array.from(kept).forEach(function ([source, until]) {
        if (reachedSince === null && !KEPT[source].health) return;
        const left = until - clockOf(source);
        if (left > 0) { next = Math.min(next, left); return; }
        failed(source);
        KEPT[source].overdue();
      });
      if (next < Infinity) keptTimer = ctx.setTimeout(checkKept, next);
    }

    // The stream coming back reads for itself, so this asks only while it is up.
    function askAgain() {
      if (askTimer !== null || !streamUp || !kept.size) return;
      askTimer = ctx.setTimeout(function () {
        askTimer = null;
        if (!streamUp || document.hidden || returnOwed) return;
        Array.from(kept.keys()).forEach(function (source) { KEPT[source].read(); });
      }, ASK_AGAIN_MS);
    }

    // The stream or the reader came or went.
    function reachChanged() {
      reached = reachedMs();
      reachedSince = streamUp && !document.hidden ? Date.now() : null;
      checkKept();
      askAgain();
    }

    // ── Coming back to the page ──
    // What the page last said of the journal's health is from before, and it
    // takes a moment to ask again. For that moment the status says it is
    // checking: neither the old answer nor a warning. That lasts ten seconds of
    // looking, and it adds up over short looks. A warning that was showing when
    // the reader left stays until the journal answers.
    const CHECK_MS = 10000;
    // left: what remains of the ten seconds. since: when this look began, null
    // while away. asked: pulse from before this is too old to stand on. stands:
    // nothing had run out when it began, so a problem that was showing stays as
    // it was. One that was already only the last known stays that.
    let checking = null;
    let checkingTimer = null;
    const inView = () => !document.hidden && window.solDashboardHost?.onScreen !== false
      && window.solDashboardLock?.covered !== true;
    let awaySince = inView() ? null : Date.now();

    function checkingLeft() {
      if (!checking) return 0;
      return checking.left - (checking.since === null ? 0 : Date.now() - checking.since);
    }

    function stopChecking() {
      if (checkingTimer !== null) ctx.clearTimeout(checkingTimer);
      checkingTimer = null;
      checking = null;
    }

    function startChecking(stands) {
      if (!checking) checking = { left: CHECK_MS, since: null, asked: null, stands };
      if (checking.since !== null || awaySince !== null) return;
      checking.since = Date.now();
      checkingTimer = ctx.setTimeout(checkingRanOut, checking.left);
    }

    // An app can have the page ready before it shows it.
    if (awaySince !== null) startChecking(true);

    function checkingRanOut() {
      const old = pulseIsOld();
      stopChecking();
      if (old) {
        failed('pulse');
        pulseReadFailed = true;
      }
      if (lastPulse) renderVitals(lastPulse);
    }

    function pulseIsOld() {
      return Boolean(checking?.asked && pulseObservedAt < checking.asked);
    }

    // The reader left or came back: the page was hidden, its app went off
    // screen, or the lock covered it.
    function viewChanged() {
      if (inView() === (awaySince === null)) return;
      if (awaySince === null) {
        const { due } = statusNow();
        awaySince = Date.now();
        if (checking) {
          checking.left = Math.max(0, checkingLeft());
          checking.since = null;
          ctx.clearTimeout(checkingTimer);
          checkingTimer = null;
        } else if (!due) {
          startChecking(true);
        }
        return;
      }
      const ranOut = Date.now() - awaySince >= KEEP_MS;
      awaySince = null;
      if (checking) {
        if (ranOut) checking.asked = Date.now();
        startChecking();
      } else if (ranOut) {
        // A warning was showing. It stays until everything has answered.
        failed('pulse');
        pulseReadFailed = true;
      }
      if (lastPulse) renderVitals(lastPulse);
    }

    // What the page can stand on now. `due`: some of it ran out. It is then
    // being checked, or the journal can't be reached, or it answers and doesn't
    // say.
    function statusNow() {
      const now = Date.now();
      const workCurrent = Boolean(heldWorkCurrent && heldWorkSnapshot
        && now - heldWorkSnapshot.observedAt < 30000);
      const workGrace = !queuedWorkAuthoritySeen && now - pageLoadedAt < 15000;
      const workDue = !workCurrent && !workGrace;
      const due = pulseReadFailed || workDue || pulseIsOld();
      const isChecking = due && checkingLeft() > 0;
      return {
        workCurrent, workDue, due, checking: isChecking, stands: isChecking && checking.stands,
        unreachable: due && !isChecking && window.appEvents?.linkLost?.() === true,
      };
    }

    // Everything on the status has been said again since the reader came back.
    function settleChecking() {
      if (!checking || checking.since === null || statusNow().due) return;
      if (heldWorkSnapshot?.observedAt >= checking.since) stopChecking();
    }

    function logError(error, context) {
      if (typeof window.logError === 'function') {
        window.logError(error, { context });
      }
    }

    function surfaceLoading(text) {
      if (window.SurfaceState && typeof window.SurfaceState.loading === 'function') {
        return window.SurfaceState.loading({ text, busy: false });
      }
      return '<div class="surface-state surface-state--loading" role="status">'
        + '<div class="surface-state-spinner" aria-hidden="true"></div>'
        + '<span class="surface-state-text" data-role="loading-status">' + esc(text) + '</span>'
        + `<span class="surface-state-still" data-role="still-working" aria-hidden="true">${window.JournalI18n.renderHtml('journal.window.chrome.still.working')}</span>`
        + '</div>';
    }

    function surfaceError(error, heading) {
      if (window.SurfaceState && typeof window.SurfaceState.error === 'function') {
        return window.SurfaceState.error({
          heading,
          desc: window.CONVEY_COPY?.RELOAD_HINT || window.JournalI18n.render('journal.window.home.window.explanation.reload.to.try.again'),
          retry: true,
          serverMessage: window.SurfaceState.serverMessageFrom(error),
          detail: error
        });
      }
      return '<div class="surface-state surface-state--error" role="alert">'
        + '<h2 class="surface-state-heading">' + esc(heading) + '</h2>'
        + `<button type="button" class="surface-state-retry">${window.JournalI18n.renderHtml('journal.window.home.button.label.try.again')}</button>`
        + '</div>';
    }

    function malformedHomeResponse(url, serverMessage) {
      if (typeof window.ApiError === 'function') {
        return new window.ApiError({
          status: 200,
          statusText: 'OK',
          serverMessage,
          url,
          cause: 'parse'
        });
      }
      const error = new Error(serverMessage);
      error.serverMessage = serverMessage;
      error.url = url;
      return error;
    }

    function isPlainObject(value) {
      return value !== null && typeof value === 'object' && !Array.isArray(value);
    }

    function validatePulse(data) {
      if (!isPlainObject(data) || !isPlainObject(data.health_glance)) {
        throw malformedHomeResponse(PULSE_URL, window.JournalI18n.render('journal.window.home.response.pulse.invalid'));
      }
      if (!Object.prototype.hasOwnProperty.call(data, 'narrative_content')) {
        throw malformedHomeResponse(PULSE_URL, window.JournalI18n.render('journal.window.home.response.pulse.invalid'));
      }
      if (!Array.isArray(data.needs_you_items)) {
        throw malformedHomeResponse(PULSE_URL, window.JournalI18n.render('journal.window.home.response.pulse.invalid'));
      }
    }

    function validateBriefing(data) {
      if (!isPlainObject(data) || typeof data.exists !== 'boolean' || typeof data.phase !== 'string') {
        throw malformedHomeResponse(BRIEFING_URL, window.JournalI18n.render('journal.window.home.response.briefing.invalid'));
      }
      if (data.exists && !isPlainObject(data.sections)) {
        throw malformedHomeResponse(BRIEFING_URL, window.JournalI18n.render('journal.window.home.response.briefing.invalid'));
      }
    }

    // What each card and panel was last drawn from, so an answer that changes
    // nothing leaves it, and anyone reading or selecting in it, alone.
    const drawnCards = new Map();
    const drawnParts = new WeakMap();

    function fillMarkup(el, parts) {
      if (!el) return;
      el.innerHTML = '';
      for (const part of parts) {
        el.appendChild(typeof part === 'string' ? document.createTextNode(part) : part);
      }
    }

    function hydrateGettingStartedMarkup() {
      if (!surface || typeof surface.querySelector !== 'function') return;
      if (typeof document?.createElement !== 'function' || typeof document?.createTextNode !== 'function') return;
      const freshEl = surface.querySelector('[data-proof-heard-fresh]');
      const proof = firstMinutesPayload?.proof;
      if (freshEl && proof && proof.state === 'heard' && proof.fresh === true) {
        const time = proof.start_at
          ? (window.JournalFormat ? window.JournalFormat.timestamp(proof.start_at) : proof.start_at)
          : '';
        const quote = document.createElement('q');
        quote.appendChild(document.createTextNode(String(proof.text || '')));
        fillMarkup(freshEl, window.JournalI18n.renderMarkup(
          'journal.window.home.proof.heard.fresh',
          [['time', String(time)]],
          { fixed: { quote } },
        ));
      }
    }

    function setSurfaceHtml(html) {
      if (!surface) return;
      drawnCards.clear();
      surface.innerHTML = html;
      hydrateGettingStartedMarkup();
      nameParts();
      keepGettingStartedFirst();
    }

    // Names each section, and each link in it by its address, for coming back to it.
    function nameParts() {
      surface?.querySelectorAll?.('[data-home-surface]')?.forEach?.(function (section) {
        section.setAttribute('data-place', section.getAttribute('data-home-surface'));
      });
      surface?.querySelectorAll?.('[data-home-surface] a[href]')?.forEach?.(function (link) {
        link.setAttribute('data-place-part', link.getAttribute('href'));
      });
    }

    // The first-minutes card leads the story cards right after status (and
    // ready-to-shape when present), whichever read finished first.
    function keepGettingStartedFirst() {
      if (!surface || typeof surface.querySelector !== 'function') return;
      const card = surface.querySelector('[data-home-surface="getting-started"]');
      const anchor = surface.querySelector('[data-home-surface="ready-to-shape"]')
        || surface.querySelector('[data-home-surface="vitals"]');
      if (!card || !anchor) return;
      if (typeof anchor.after === 'function') {
        if (anchor.nextElementSibling === card) return;
        anchor.after(card);
        return;
      }
      if (anchor.parentNode && typeof anchor.parentNode.insertBefore === 'function') {
        const siblings = anchor.parentNode.children;
        const idx = siblings && typeof siblings.indexOf === 'function' ? siblings.indexOf(anchor) : -1;
        const next = idx >= 0 ? (siblings[idx + 1] || null) : (anchor.nextSibling || null);
        if (next === card) return;
        anchor.parentNode.insertBefore(card, next);
      }
    }

    // The names shelf is opened after it is drawn, so that an unchanged card is
    // still left alone.
    function openMentions() {
      const shelf = mentionsOpen && surface?.querySelector?.('[data-mentions-shelf]');
      if (shelf) shelf.open = true;
    }

    function replaceHomeSurface(name, html, previousNames) {
      if (!surface || typeof surface.querySelector !== 'function') return;
      const current = surface.querySelector('[data-home-surface="' + name + '"]');
      if (current && html && drawnCards.get(name) === html) return;
      drawnCards.set(name, html);
      if (current) {
        if (html) {
          current.outerHTML = html;
        } else {
          current.remove();
        }
        nameParts();
        keepGettingStartedFirst();
        openMentions();
        place?.check();
        return;
      }
      if (!html) return;
      let anchor = null;
      previousNames.forEach(function (previousName) {
        const candidate = surface.querySelector('[data-home-surface="' + previousName + '"]');
        if (candidate) anchor = candidate;
      });
      if (anchor && typeof anchor.insertAdjacentHTML === 'function') {
        anchor.insertAdjacentHTML('afterend', html);
      } else if (typeof surface.insertAdjacentHTML === 'function') {
        surface.insertAdjacentHTML('beforeend', html);
      }
      nameParts();
      keepGettingStartedFirst();
      openMentions();
      place?.check();
    }

    function renderRefreshError(containerId, error, heading, retry = null) {
      const container = document.getElementById(containerId);
      if (!container || !window.SurfaceState || typeof window.SurfaceState.error !== 'function') return;
      clearPulseRefreshError(containerId);
      container.insertAdjacentHTML(
        'afterend',
        '<div class="surface-state-refresh-error">'
        + window.SurfaceState.error({
          heading,
          desc: window.CONVEY_COPY?.RELOAD_HINT || window.JournalI18n.render('journal.window.home.window.explanation.reload.to.try.again'),
          retry: Boolean(retry),
          serverMessage: window.SurfaceState.serverMessageFrom(error),
          detail: error
        })
        + '</div>'
      );
      if (retry) container.nextElementSibling?.querySelector?.('.surface-state-retry')?.addEventListener('click', retry);
    }

    function bindSurfaceRetry() {
      if (!surface || typeof surface.querySelector !== 'function') return;
      const retry = surface.querySelector('.surface-state-retry');
      if (!retry) return;
      retry.addEventListener('click', function () {
        loadPulse();
      });
    }

    function loadPulse() {
      if (!surface) return;
      surface.innerHTML = surfaceLoading(window.JournalI18n.render('journal.window.loading.home'));
      const read = ++pulseReadVersion;
      return readPulse()
        .then(function (data) {
          if (read < pulseAppliedVersion) return;
          pulseAppliedVersion = read;
          renderPulse(data);
          reportHomeReady(data.home_state === 'welcome' ? 'empty' : 'content');
        })
        .catch(function (error) {
          if (read < pulseAppliedVersion) return;
          pulseAppliedVersion = read;
          // The early briefing read was for this first page. A retry reads a
          // fresh one rather than draw what was read before the failure.
          earlyBriefing = null;
          logError(error, 'home: loadPulse failed');
          surface.innerHTML = surfaceError(error, window.JournalI18n.render('journal.window.home.response.pulse.failed'));
          bindSurfaceRetry();
          reportHomeReady('error');
        });
    }

    function dayHasMaterial(pulse) {
      if (Number(pulse?.segment_count || 0) > 0) return true;
      if (typeof pulse?.narrative_content === 'string' && pulse.narrative_content.trim()) return true;
      return Array.isArray(pulse?.activities) && pulse.activities.length > 0;
    }

    function predecessors(name) {
      const index = SURFACE_ORDER.indexOf(name);
      return index > 0 ? SURFACE_ORDER.slice(0, index) : [];
    }

    function currentShellBadges() {
      if (isPlainObject(shellBadges)) return shellBadges;
      if (isPlainObject(window.solShellBadges)) return window.solShellBadges;
      return null;
    }

    function serviceDisplayName(internal) {
      return SERVICE_NAMES[internal] || String(internal || '').replace(/[_:-]+/g, ' ');
    }

    function syncHomePinOffer(pulse) {
      const host = document.getElementById?.('home-pin-offer');
      if (!host) return;
      if (typeof window.solShellChrome?.mountPinOffer !== 'function'
          || typeof window.solShellChrome?.shouldShowPinOffer !== 'function') {
        host.replaceChildren?.();
        host.hidden = true;
        return;
      }
      const candidates = Array.isArray(pulse?.pin_candidates)
        ? pulse.pin_candidates.filter(isPlainObject)
        : [];
      const chosen = candidates.find(function (entry) {
        return typeof entry.view === 'string'
          && PIN_OFFER_KEYS[entry.kind]
          && window.solShellChrome.shouldShowPinOffer(entry.view);
      });
      if (!chosen) {
        host.replaceChildren?.();
        host.hidden = true;
        return;
      }
      host.hidden = false;
      window.solShellChrome.mountPinOffer(host, {
        view: chosen.view,
        message: window.JournalI18n.render(PIN_OFFER_KEYS[chosen.kind]),
      });
    }

    function syncHomeLiveBadge(pulse) {
      if (typeof window.solShellChrome?.setHomeBadgeDelta !== 'function') return;
      if (!pulse) {
        window.solShellChrome.setHomeBadgeDelta(null);
        return;
      }
      const status = statusNow();
      const liveIssues = [];
      if (status.workCurrent || status.stands) {
        crashedServiceIssues().forEach(function (issue) { liveIssues.push(issue); });
        heldWorkIssues().forEach(function (issue) { liveIssues.push(issue); });
      }
      if (!pulseReadFailed || status.stands) {
        damagedVoiceIssues(pulse).forEach(function (issue) { liveIssues.push(issue); });
      }
      const liveUncertain = !status.checking && (status.due || securityState === 'unconfirmed');
      const severity = liveIssues.length === 0
        ? null
        : (liveIssues.some(function (issue) { return issue.severity === 'red'; }) ? 'red' : 'amber');
      window.solShellChrome.setHomeBadgeDelta({
        issues: liveIssues.length,
        severity,
        uncertain: liveUncertain,
      });
    }

    // The day card as a visit opens it: on yesterday until today has material,
    // then on today, with its lists short. Only a full paint and a new day
    // decide this. Going back opens it as it was left, if the day is the same.
    function openAccount(data) {
      briefingData = normalizeBriefingFromPulse(data);
      const nextYesterdayDay = yesterdayDayKey();
      const prevYesterdayDay = yesterdayActivitiesDay || yesterdayActivitiesInFlight?.day || null;
      if (prevYesterdayDay && prevYesterdayDay !== nextYesterdayDay) {
        resetYesterdayActivities();
      }
      const left = leftWith?.day === data.today ? leftWith : null;
      leftWith = null;
      paintedSide = left?.side || (dayHasMaterial(data) ? 'today' : 'yesterday');
      selectedSide = paintedSide;
      todayActivitiesExpanded = left?.today === true;
      yesterdayActivitiesExpanded = left?.yesterday === true;
      if (left) mentionsOpen = left.mentions === true;
    }

    // Once the card is on the page.
    function settleAccount(data) {
      // The next read leaves alone what it would only draw the same.
      [['narrative', renderNarrativeHtml], ['activities', renderTodayHtml]].forEach(function ([part, html]) {
        const container = accountPart(part);
        if (container) drawnParts.set(container, html(data));
      });
      placeAccountZoneNote();
      if (selectedSide === 'yesterday') syncYesterdayActivities();
      overdue.delete('briefing'); // a card painted afresh shows no failure of it
      refreshBriefing();
    }

    function accountPart(name) {
      return surface?.querySelector?.('[data-account-part="' + name + '"]');
    }

    // The journal's day changed while the page was open. What the card showed
    // is another day's now, so it starts over as a fresh visit would open it.
    function dayTurned(data) {
      return Boolean(lastPulse?.today && data.today && data.today !== lastPulse.today);
    }

    function startAccountOver(data) {
      const hadFocus = document.getElementById('pulse-account')?.contains?.(document.activeElement);
      openAccount(data);
      replaceHomeSurface('account', renderAccountHtml(data), predecessors('account'));
      settleAccount(data);
      if (hadFocus) document.getElementById('pulse-account-tab-' + selectedSide)?.focus({ preventScroll: true });
    }

    // What the owner chose or opened, for coming back to this step.
    function rememberStep(change) {
      const id = stepId();
      if (!id || !lastPulse) return;
      const before = steps.get(id);
      steps.delete(id);
      steps.set(id, Object.assign({}, before?.day === lastPulse.today ? before : null, { day: lastPulse.today }, change));
      while (steps.size > STEPS) steps.delete(steps.keys().next().value);
    }

    // A full paint: the first read, a retry, or the journal leaving the welcome
    // state.
    function renderPulse(data) {
      validatePulse(data);
      lastPulse = data;
      confirmed('pulse');
      pulseReadFailed = false;
      pulseObservedAt = Date.now();
      observeBackup(data);
      observeOriginalsTotal(data);
      renderLanguageNote(data);
      const welcome = data.home_state === 'welcome';
      if (welcome) {
        briefingData = normalizeBriefingFromPulse(data);
        resetYesterdayActivities();
        yesterdayActivitiesExpanded = false;
        paintedSide = null;
        selectedSide = null;
      } else {
        openAccount(data);
      }
      const awaitingOpen = Boolean(document.querySelector('#pulse-vitals [data-home-devices-awaiting]')?.open);
      const cards = [renderVitalsHtml(data, { awaitingOpen })];
      const shapeHtml = renderReadyToShapeHtml(data);
      if (shapeHtml) cards.push(shapeHtml);
      if (isGettingStartedVisible()) cards.push(renderGettingStartedHtml());
      if (welcome) {
        earlyBriefing = null;
        cards.push(renderWelcomeHtml());
        setSurfaceHtml(cards.join(''));
        syncHomePinOffer(data);
        syncHomeLiveBadge(data);
        reportHomeReady('empty');
        return;
      }
      cards.push(renderAccountHtml(data));
      syncConnectionDays(data);
      cards.push(renderPairHtml(data));
      setSurfaceHtml(cards.join(''));
      openMentions();
      syncHomePinOffer(data);
      syncHomeLiveBadge(data);
      settleAccount(data);
      reportHomeReady('content');
    }

    function crashedServiceIssues() {
      if (!heldWorkSnapshot || !Array.isArray(heldWorkSnapshot.crashed)) return [];
      return heldWorkSnapshot.crashed
        .filter(function (entry) { return isPlainObject(entry) && typeof entry.name === 'string' && entry.name.trim(); })
        .map(function (entry) {
          const label = serviceDisplayName(entry.name.trim());
          const retrying = entry.phase === 'backoff';
          return {
            text: window.JournalI18n.render(
              retrying
                ? 'journal.window.home.status.service.restarting'
                : 'journal.window.home.status.service.stopped',
              [['service', label]],
            ),
            severity: retrying ? 'amber' : 'red',
            href: '/app/health/',
          };
        });
    }

    function heldWorkIssues() {
      if (!heldWorkSnapshot) return [];
      const queues = heldWorkSnapshot.queues;
      const reasons = {
        daily: 'journal.window.home.held.daily.safety.check',
        activity: 'journal.window.home.held.activity.safety.check',
        segment: 'journal.window.home.held.segment.safety.check',
        flush: 'journal.window.home.held.flush.safety.check',
        weekly: 'journal.window.home.held.weekly.safety.check',
        indexer: 'journal.window.home.held.search.safety.check'
      };
      const messages = heldWorkSnapshot.held.filter(hold => queues[hold.partition] > 0)
        .map(hold => reasons[hold.partition] || 'journal.window.home.held.queued.safety.check');
      if (heldWorkSnapshot.queue_hold && Object.values(queues).some(count => count > 0)) {
        messages.unshift('journal.window.home.held.all.safety.check');
      }
      return messages.map(id => ({ text: window.JournalI18n.render(id),
        severity: 'amber', href: '/app/health/#processingHolds' }));
    }

    function observeBackup(pulse) {
      if (pulse.backup?.available !== true || typeof pulse.backup.issue !== 'boolean') return;
      backupObservedAt = Date.now();
      if (pulse.backup.issue !== true) {
        lastBackupIssue = null;
        return;
      }
      const key = pulse.backup.reason === 'auth_failed'
        ? 'journal.window.home.status.backup.auth.failed'
        : 'journal.window.home.status.backup.attention';
      lastBackupIssue = {
        text: window.JournalI18n.render(key),
        severity: 'amber',
        href: '/app/health/#backup',
      };
    }

    function damagedVoiceIssues(pulse) {
      const items = Array.isArray(pulse?.needs_you_items) ? pulse.needs_you_items : [];
      const out = [];
      items.forEach(function (item) {
        if (!isPlainObject(item) || item.source_id !== 'owner_voice:damaged') return;
        const text = typeof item.text === 'string' ? item.text.trim() : '';
        if (!text) return;
        const href = item.kind === 'route' && typeof item.payload?.href === 'string'
          && item.payload.href.startsWith('/') && !item.payload.href.startsWith('//')
          ? item.payload.href
          : '/app/speakers/';
        out.push({ text, severity: 'amber', href });
      });
      return out;
    }

    function homeHealthGlance(pulse) {
      const g = Object.assign({}, pulse.health_glance || {});
      const nightIssues = nightRows(pulse).map(function (row) {
        return { text: row.text || '', severity: 'amber', href: row.href || '/app/thinking/' };
      });
      const baseIssues = (g.issues || []).concat(nightIssues).concat(damagedVoiceIssues(pulse));
      const crashed = crashedServiceIssues();
      const holds = heldWorkIssues();
      const status = statusNow();
      const workStands = status.workCurrent || status.stands;
      const pulseStands = !pulseReadFailed || status.stands;
      const backupCurrent = pulseStands && pulse.backup?.available === true
        && typeof pulse.backup.issue === 'boolean';
      const backupIssues = lastBackupIssue ? [lastBackupIssue] : [];
      const current = (pulseStands ? baseIssues : [])
        .concat(workStands ? crashed : [])
        .concat(workStands ? holds : [])
        .concat(backupCurrent ? backupIssues : []);
      const retained = issue => Object.assign({}, issue, { text: window.JournalI18n.render('journal.window.home.vitals.last.known', [['issue', String(issue.text)]]), severity: 'amber' });
      g.issues = baseIssues.map(issue => pulseStands ? issue : retained(issue))
        .concat(crashed.map(issue => workStands ? issue : retained(issue)))
        .concat(holds.map(issue => workStands ? issue : retained(issue)))
        .concat(backupIssues.map(issue => backupCurrent ? issue : retained(issue)));
      let notes = [];
      const checked = at => at ? window.JournalI18n.render('journal.window.home.vitals.last.check.timestamp', [['checked_at', new Date(at).toLocaleString(window.JournalI18n.formatLocale)]]) : '';
      if (pulseReadFailed) notes.push({text: [window.JournalI18n.render('journal.window.home.text.service.status.is.unavailable'), checked(pulseObservedAt)].filter(Boolean).join(' '), href:'/app/health/'});
      if (status.workDue) notes.push({text: [window.JournalI18n.render('journal.window.home.text.queued.work.status.is.unavailable'), checked(heldWorkSnapshot?.observedAt)].filter(Boolean).join(' '), href:'/app/health/#processingHolds'});
      const backupUnavailable = !backupCurrent && (pulse.backup || backupObservedAt);
      if (backupUnavailable) notes.push({text: [window.JournalI18n.render('journal.window.home.text.backup.status.is.unavailable'), checked(backupObservedAt)].filter(Boolean).join(' '), href:'/app/health/#backup'});
      const securityUnconfirmed = securityState === 'unconfirmed';
      if (securityUnconfirmed) {
        notes.push({
          text: window.JournalI18n.render('journal.window.shared.status.pane.visible.text.couldn.t.check.for.security.updates'),
          href: '/app/health/#healthSystemDetails',
        });
      }
      // One cause is one line. What can't be checked is only said by itself once
      // the journal answers and still doesn't say.
      if (status.checking || status.unreachable) notes = [];
      if (status.unreachable) {
        const at = Math.max(pulseObservedAt || 0, heldWorkSnapshot?.observedAt || 0);
        g.last_reached = at ? window.JournalFormat.timestamp(at) : '';
      }
      if (current.length) {
        g.verdict = 'attention';
        g.severity = current.some(issue => issue.severity === 'red') ? 'red' : 'amber';
        g.headline = window.JournalI18n.render('journal.window.home.health.attention.count', [['quantity', window.JournalI18n.cardinalQuantity(g.issues.length)], ['count', String(g.issues.length)]]);
      } else if (status.checking) {
        g.verdict = 'checking';
        g.severity = 'neutral';
        g.headline = window.JournalI18n.render('journal.window.agents.status.text.checking');
        g.last_observation = null;
        g.cta = null;
      } else if (status.unreachable) {
        g.verdict = 'unreachable';
        g.severity = 'amber';
        g.headline = window.JournalI18n.render('journal.window.network.status.offline');
        g.last_observation = null;
        g.cta = null;
      } else if (notes.length) {
        g.verdict = 'unavailable';
        g.severity = 'amber';
        g.headline = pulseReadFailed ? window.JournalI18n.render('journal.window.home.window.explanation.service.status.is.unavailable.right.now')
          : status.workDue ? window.JournalI18n.render('journal.window.home.window.explanation.queued.work.status.is.unavailable.right')
          : backupUnavailable ? window.JournalI18n.render('journal.window.home.window.explanation.backup.status.is.unavailable.right.now')
          : window.JournalI18n.render('journal.window.home.status.headline.uncertain');
        g.last_observation = null;
        g.cta = null;
      }
      return { glance: g, notes };
    }

    // A needs-you item becomes a row as it is: a route links where the item
    // would have sent the owner, and a disabled item shows its reason instead.
    function needsRow(item) {
      const text = item && typeof item.text === 'string' ? item.text : '';
      if (!text) return null;
      if (item.disabled) {
        return { text, reason: typeof item.reason === 'string' ? item.reason : '' };
      }
      const href = item.kind === 'route' && item.payload ? item.payload.href : null;
      if (typeof href === 'string' && href.startsWith('/') && !href.startsWith('//')) {
        return { text, href };
      }
      return { text };
    }

    // A night that went wrong stays on the page as at most two rows. The
    // missing account gets its own row unless the yesterday side, open since the
    // paint, already says so; everything else that didn't finish is one row.
    function nightRows(pulse) {
      const night = pulse?.yesterday_processing;
      if (!isPlainObject(night) || night.mode !== 'degraded') return [];
      const day = night.analysis_day || pulse.briefing_analysis_day;
      const runs = '/app/thinking/#runs/' + encodeURIComponent(day || '');
      const accountRun = runs + '/morning_briefing';
      const links = (Array.isArray(night.gap_links) ? night.gap_links : []).filter(isPlainObject);
      // The missing account and the briefing's own failed run are one event:
      // say it once, as the account.
      const isAccount = link => link.href === accountRun || String(link.href || '').startsWith(accountRun + '/');
      const accountLinks = links.filter(isAccount);
      const rows = [];
      const account = accountLinks.find(link => link.href === accountRun) || accountLinks[0];
      const sameDay = day === pulse.briefing_analysis_day;
      if (account && (!sameDay || (paintedSide !== 'yesterday' && !briefingData?.exists))) {
        rows.push({ text: account.text, href: account.href });
      }
      const rest = links.filter(link => !isAccount(link));
      const unknown = Array.isArray(night.status_reasons) && night.status_reasons.includes('pipeline_unavailable');
      if (unknown || rest.length > 1) {
        rows.push({ text: night.summary_line || '', href: runs });
      } else if (rest.length === 1) {
        rows.push({ text: rest[0].text, href: rest[0].href });
      }
      return rows;
    }

    function originalsShapeRow() {
      if (originalsTotal === undefined || originalsTotal === 0) return null;
      if (originalsTotal === null) {
        return {
          text: window.JournalI18n.render('journal.window.home.text.originals.the.list.couldn.t.be'),
          href: ORIGINALS_PAGE,
        };
      }
      const fmt = n => n.toLocaleString(window.JournalI18n.formatLocale);
      return {
        text: window.JournalI18n.render('journal.window.home.shape.originals.count', [
          ['quantity', window.JournalI18n.cardinalQuantity(originalsTotal)],
          ['count', fmt(originalsTotal)],
        ]),
        href: ORIGINALS_PAGE,
      };
    }

    function readyToShapeRows(pulse) {
      const shapeRows = [];
      const badges = currentShellBadges();
      const fmtCount = n => n.toLocaleString(window.JournalI18n.formatLocale);
      const curationCount = Number.isFinite(badges?.curation) ? Math.max(0, Math.floor(badges.curation)) : 0;
      if (curationCount > 0) {
        shapeRows.push({
          text: window.JournalI18n.render('journal.window.home.shape.suggestions.review'),
          href: '/app/curation/',
        });
      }
      const duplicatesCount = Number.isFinite(pulse?.possible_duplicates_count)
        ? Math.max(0, Math.floor(pulse.possible_duplicates_count))
        : 0;
      if (duplicatesCount > 0) {
        shapeRows.push({
          text: window.JournalI18n.render('journal.window.home.shape.duplicates.count', [
            ['quantity', window.JournalI18n.cardinalQuantity(duplicatesCount)],
            ['count', fmtCount(duplicatesCount)],
          ]),
          href: '/app/entities/?folder=duplicates',
        });
      }
      const originals = originalsShapeRow();
      if (originals) shapeRows.push(originals);
      (Array.isArray(pulse?.needs_you_items) ? pulse.needs_you_items : []).forEach(function (item) {
        if (!item) return;
        if (isPlainObject(item) && item.source_id === 'owner_voice:damaged') return;
        if (isPlainObject(item) && item.source_id === 'owner_voice:candidate_ready') {
          shapeRows.push({
            text: window.JournalI18n.render('journal.window.home.shape.voice.candidate'),
            href: '/app/speakers/#your-voice',
          });
          return;
        }
        if (isPlainObject(item) && item.source_id === 'owner_voice:not_established') {
          shapeRows.push({
            text: window.JournalI18n.render('journal.window.home.shape.voice.teach'),
            href: '/app/speakers/#your-voice',
          });
          return;
        }
        const row = needsRow(item);
        if (row) shapeRows.push(row);
      });
      return shapeRows;
    }

    function shapeRowHtml(row) {
      if (row.href) {
        return '<li class="pulse-shape-row"><a href="' + esc(row.href) + '"><span>' + esc(row.text) + '</span></a></li>';
      }
      const reason = row.reason ? '<span class="pulse-waiting-reason">' + esc(row.reason) + '</span>' : '';
      return '<li class="pulse-shape-row"><span>' + esc(row.text) + reason + '</span></li>';
    }

    function renderReadyToShapeHtml(pulse) {
      const shapeRows = readyToShapeRows(pulse);
      if (!shapeRows.length) return '';
      return '<section class="pulse-ready-to-shape" id="pulse-ready-to-shape" data-home-surface="ready-to-shape" aria-labelledby="pulse-shape-heading">'
        + '<h2 class="pulse-shape-heading" id="pulse-shape-heading">'
        + window.JournalI18n.renderHtml('journal.window.home.shape.heading') + '</h2>'
        + '<ul class="pulse-shape-list" aria-labelledby="pulse-shape-heading">'
        + shapeRows.map(shapeRowHtml).join('') + '</ul>'
        + '</section>';
    }

    function renderReadyToShape(pulse) {
      if (!surface) return;
      const html = renderReadyToShapeHtml(pulse);
      const current = surface.querySelector?.('[data-home-surface="ready-to-shape"]');
      if (!html && !current) return;
      if (current && current.outerHTML === html) return;
      replaceHomeSurface('ready-to-shape', html, predecessors('ready-to-shape'));
    }

    function durationPartsFromMs(ms) {
      let seconds = Math.floor(ms / 1000);
      if (!Number.isFinite(seconds) || seconds < 0) seconds = 0;
      if (seconds < 60) return { unit: 'second', count: seconds };
      const minutes = Math.floor(seconds / 60);
      if (minutes < 60) return { unit: 'minute', count: minutes };
      const hours = Math.floor(minutes / 60);
      if (hours < 24) return { unit: 'hour', count: hours };
      const days = Math.floor(hours / 24);
      if (days < 7) return { unit: 'day', count: days };
      if (days < 28) return { unit: 'week', count: Math.floor(days / 7) };
      if (days < 60) return { unit: 'month', count: 1 };
      return { unit: 'month', count: Math.floor(days / 30) };
    }

    function formatAgoMs(ms) {
      if (!Number.isFinite(ms) || ms < 45000) {
        return window.JournalI18n.render('journal.window.home.health.age.just.now');
      }
      const { unit, count } = durationPartsFromMs(ms);
      return window.JournalI18n.render('journal.window.home.time.ago.' + unit, [
        ['quantity', window.JournalI18n.cardinalQuantity(count)],
        ['count', String(count)],
      ]);
    }

    function formatQuietDuration(ms) {
      if (!Number.isFinite(ms) || ms < 45000) {
        return window.JournalI18n.render('journal.window.home.health.age.just.now');
      }
      if (typeof window.relativeTime === 'function') {
        return window.relativeTime(ms);
      }
      const { unit, count } = durationPartsFromMs(ms);
      return window.JournalI18n.render('journal.window.time.duration.' + unit + '.count', [
        ['quantity', window.JournalI18n.cardinalQuantity(count)],
        ['count', String(count)],
      ]);
    }

    function clientElapsedMs(client) {
      if (Number.isFinite(client?.capture_elapsed_ms) && client.capture_elapsed_ms >= 0) {
        return client.capture_elapsed_ms;
      }
      if (typeof client?.last_accepted_ingest_at === 'string' && client.last_accepted_ingest_at) {
        const parsed = Date.parse(client.last_accepted_ingest_at);
        if (Number.isFinite(parsed)) {
          const diff = Date.now() - parsed;
          return diff >= 0 ? diff : 0;
        }
      }
      return null;
    }

    function deviceUtilityLinksHtml(pulse) {
      let links = '<a href="/app/sources/">' + window.JournalI18n.renderHtml('journal.window.view.sources.label') + '</a>';
      links += '<a href="/app/network/">' + window.JournalI18n.renderHtml('journal.window.view.network.label') + '</a>';
      if (Number(pulse?.segment_count || 0) > 0) {
        links += '<a href="/app/memories/">' + window.JournalI18n.renderHtml('journal.window.home.status.transcripts.today') + '</a>';
      }
      return '<div class="pulse-device-utilities">' + links + '</div>';
    }

    function clientHasSourceAttention(client) {
      if (!isPlainObject(client?.source_delivery)) return false;
      return Object.values(client.source_delivery).some(function (row) {
        return isPlainObject(row) && row.state === 'needs_attention';
      });
    }

    function renderDeviceStripHtml(pulse, options = {}) {
      const capture = pulse?.capture_health;
      if (!isPlainObject(capture)) return '';
      const clients = Array.isArray(capture.clients) ? capture.clients.filter(isPlainObject) : [];
      const unassessed = Array.isArray(capture.unassessed) ? capture.unassessed.filter(isPlainObject) : [];
      const awaitingUnassessed = unassessed
        .filter(function (row) { return row.reason === 'awaiting_first_delivery'; });
      const declaredQuietUnassessed = unassessed
        .filter(function (row) { return row.reason === 'declared_quiet'; });
      const registry = typeof capture.registry === 'string' ? capture.registry : '';
      const isEmptyRegistry = registry === 'registry_empty'
        || (capture.status === 'no_clients'
          && clients.length === 0
          && awaitingUnassessed.length === 0
          && declaredQuietUnassessed.length === 0
          && registry !== 'registry_unknown'
          && registry !== 'partial_registry');
      if (isEmptyRegistry) {
        return '<div class="pulse-device-strip" data-home-device-strip="empty">'
          + '<div class="pulse-device-empty"><span>'
          + window.JournalI18n.renderHtml('journal.window.home.status.devices.none')
          + '</span> <a href="/app/network/#devices">'
          + window.JournalI18n.renderHtml('journal.window.home.status.devices.pair')
          + '</a></div>'
          + deviceUtilityLinksHtml(pulse)
          + '</div>';
      }
      if (clients.length === 0 && awaitingUnassessed.length === 0 && declaredQuietUnassessed.length === 0) {
        return '<div class="pulse-device-strip" data-home-device-strip="utilities">'
          + deviceUtilityLinksHtml(pulse)
          + '</div>';
      }
      const fallbackDevice = window.JournalI18n.render('journal.window.health.status.an.unnamed.device');
      const deviceNameCounts = new Map();
      clients.concat(declaredQuietUnassessed, awaitingUnassessed).forEach(function (entry) {
        const key = (String(entry && entry.name || '').trim() || fallbackDevice).toLowerCase();
        deviceNameCounts.set(key, (deviceNameCounts.get(key) || 0) + 1);
      });
      const displayDeviceLabel = function (entry) {
        if (typeof entry?.disambiguated_label === 'string' && entry.disambiguated_label.trim()) {
          return entry.disambiguated_label.trim();
        }
        const base = String(entry && entry.name || '').trim() || fallbackDevice;
        if ((deviceNameCounts.get(base.toLowerCase()) || 0) > 1) {
          const shortId = String(entry && (entry.cid_short || entry.cid) || '').trim().replace(/^sha256:/i, '').slice(0, 6);
          if (shortId) return base + ' (' + shortId + ')';
        }
        return base;
      };
      const deviceHrefFor = function (entry, fallbackHref) {
        const slug = String(entry && (entry.cid_short || entry.cid) || '')
          .trim()
          .replace(/^sha256:/i, '')
          .slice(0, 16)
          .toLowerCase();
        return slug ? '/app/network/devices/' + encodeURIComponent(slug) : (fallbackHref || '');
      };
      const renderChip = function (entry, cls, stateAttr, bodyHtml, label, fallbackHref) {
        const href = deviceHrefFor(entry, fallbackHref);
        if (href) {
          const aria = window.JournalI18n.render('journal.window.devices.inspect.aria', [['device', label]]);
          return '<a class="pulse-device-chip ' + cls + '" data-device-chip="' + stateAttr + '" href="' + esc(href) + '" aria-label="' + esc(aria) + '">'
            + bodyHtml
            + '</a>';
        }
        return '<span class="pulse-device-chip ' + cls + '" data-device-chip="' + stateAttr + '">'
          + bodyHtml
          + '</span>';
      };
      const failingChips = [];
      const activeChips = [];
      const quietChips = [];
      const awaitingChips = [];
      clients.forEach(function (client, index) {
        const label = displayDeviceLabel(client);
        if (client.failing === true || clientHasSourceAttention(client)) {
          failingChips.push({
            elapsed: clientElapsedMs(client),
            index,
            html: renderChip(
              client,
              'pulse-device-chip--failing',
              'failing',
              window.JournalI18n.renderHtml('journal.window.home.status.device.turned.away', [['device', label]]),
              label,
              '/app/health/#registeredClientsCard',
            ),
          });
          return;
        }
        const elapsed = clientElapsedMs(client);
        if (client.status === 'active') {
          activeChips.push({
            elapsed: elapsed === null ? 0 : elapsed,
            index,
            html: renderChip(
              client,
              'pulse-device-chip--active',
              'active',
              window.JournalI18n.renderHtml('journal.window.home.status.device.active', [
                ['device', label],
                ['relative', formatAgoMs(elapsed === null ? 0 : elapsed)],
              ]),
              label,
            ),
          });
          return;
        }
        if (elapsed === null) {
          awaitingChips.push(renderChip(
            client,
            'pulse-device-chip--quiet',
            'awaiting',
            window.JournalI18n.renderHtml('journal.window.home.status.device.awaiting', [['device', label]]),
            label,
          ));
          return;
        }
        quietChips.push({
          elapsed,
          index,
          html: renderChip(
            client,
            'pulse-device-chip--quiet',
            'quiet',
            window.JournalI18n.renderHtml('journal.window.home.status.device.quiet', [
              ['device', label],
              ['age', formatQuietDuration(elapsed)],
            ]),
            label,
          ),
        });
      });
      declaredQuietUnassessed.forEach(function (entry, index) {
        const label = displayDeviceLabel(entry);
        quietChips.push({
          elapsed: Number.POSITIVE_INFINITY,
          index: clients.length + index,
          html: renderChip(
            entry,
            'pulse-device-chip--quiet',
            'quiet',
            window.JournalI18n.renderHtml('journal.window.home.status.device.active', [
              ['device', label],
              ['relative', window.JournalI18n.render('journal.window.health.status.quiet')],
            ]),
            label,
          ),
        });
      });
      const byMostRecent = function (a, b) {
        const ae = a.elapsed === null || a.elapsed === undefined ? Number.POSITIVE_INFINITY : a.elapsed;
        const be = b.elapsed === null || b.elapsed === undefined ? Number.POSITIVE_INFINITY : b.elapsed;
        return ae !== be ? ae - be : a.index - b.index;
      };
      activeChips.sort(byMostRecent);
      quietChips.sort(byMostRecent);
      const chips = []
        .concat(failingChips.map(function (c) { return c.html; }))
        .concat(activeChips.map(function (c) { return c.html; }))
        .concat(quietChips.map(function (c) { return c.html; }));
      awaitingUnassessed.forEach(function (entry) {
        const label = displayDeviceLabel(entry);
        awaitingChips.push(renderChip(
          entry,
          'pulse-device-chip--quiet',
          'awaiting',
          window.JournalI18n.renderHtml('journal.window.home.status.device.awaiting', [['device', label]]),
          label,
        ));
      });
      const awaitingHtml = awaitingChips.length > 0
        ? '<details class="pulse-device-awaiting" data-home-devices-awaiting' + (options.awaitingOpen ? ' open' : '') + '>'
          + '<summary class="pulse-device-awaiting-summary">'
          + window.JournalI18n.renderHtml('journal.window.home.status.devices.awaiting.count', [
            ['quantity', window.JournalI18n.cardinalQuantity(awaitingChips.length)],
            ['count', String(awaitingChips.length)],
          ])
          + '</summary>'
          + '<div class="pulse-device-list">' + awaitingChips.join('') + '</div>'
          + '</details>'
        : '';
      return '<div class="pulse-device-strip" data-home-device-strip="paired">'
        + (chips.length > 0 ? '<div class="pulse-device-list">' + chips.join('') + '</div>' : '')
        + '<div class="pulse-device-foot">' + awaitingHtml + deviceUtilityLinksHtml(pulse) + '</div>'
        + '</div>';
    }

    function renderImportReviewRowHtml() {
      const badges = currentShellBadges();
      const reviews = Array.isArray(badges?.import_reviews)
        ? badges.import_reviews.filter(function (entry) { return isPlainObject(entry) && typeof entry.id === 'string' && entry.id; })
        : [];
      if (!reviews.length) return '';
      const totalWaiting = Number.isFinite(badges?.import)
        ? Math.max(reviews.length, Math.floor(badges.import))
        : reviews.length;
      const first = reviews[0];
      const sourceLabel = String(first.source || '').trim()
        || window.JournalI18n.render('journal.window.view.import.label');
      const subKey = first.swept_after_hour === true
        ? 'journal.window.home.status.import.swept.note'
        : 'journal.window.home.status.import.waiting.note';
      const moreCount = totalWaiting - 1;
      const moreHtml = moreCount > 0
        ? '<a href="/app/import/" data-import-review-more>'
          + window.JournalI18n.renderHtml('journal.window.home.status.import.more.count', [
            ['quantity', window.JournalI18n.cardinalQuantity(moreCount)],
            ['count', String(moreCount)],
          ])
          + '</a>'
        : '';
      return '<div class="pulse-import-reviews" data-home-import-reviews>'
        + '<div class="pulse-import-review-row" data-home-import-review="' + esc(first.id) + '">'
        + '<div class="pulse-import-review-copy">'
        + '<span class="pulse-import-review-title">'
        + window.JournalI18n.renderHtml('journal.window.home.status.import.ready', [['source', sourceLabel]])
        + '</span>'
        + '<span class="pulse-import-review-sub">' + window.JournalI18n.renderHtml(subKey) + '</span>'
        + '</div>'
        + '<div class="pulse-import-review-actions">'
        + '<a href="/app/import/' + encodeURIComponent(first.id) + '">'
        + window.JournalI18n.renderHtml('journal.window.home.status.import.action')
        + '</a>'
        + moreHtml
        + '</div>'
        + '</div>'
        + '</div>';
    }

    function waitingRowHtml(row) {
      const severity = row.severity === 'red' ? ' red' : '';
      const ring = '<span class="pulse-waiting-ring" aria-hidden="true"></span>';
      if (row.href) {
        return '<li class="pulse-waiting-row' + severity + '">' + ring
          + '<a href="' + esc(row.href) + '">' + esc(row.text) + '</a></li>';
      }
      const reason = row.reason ? '<span class="pulse-waiting-reason">' + esc(row.reason) + '</span>' : '';
      return '<li class="pulse-waiting-row' + severity + '">' + ring + '<span>' + esc(row.text) + reason + '</span></li>';
    }

    function renderIntegritySlotHtml(pulse) {
      const integrity = isPlainObject(pulse?.integrity) ? pulse.integrity : null;
      const text = typeof integrity?.text === 'string' ? integrity.text.trim() : '';
      if (!integrity || !text || integrity.tone === 'none') {
        return '<div class="pulse-integrity-slot" data-home-integrity-slot hidden></div>';
      }
      const href = typeof integrity.href === 'string' && integrity.href.startsWith('/') && !integrity.href.startsWith('//')
        ? integrity.href
        : '/app/health/#integrity';
      const stateAttr = typeof integrity.state === 'string' ? integrity.state : '';
      const toneClass = integrity.tone === 'warn'
        ? ' pulse-integrity-slot--warn'
        : ' pulse-integrity-slot--calm';
      return '<div class="pulse-integrity-slot' + toneClass + '" data-home-integrity-slot data-integrity-state="' + esc(stateAttr) + '">'
        + '<a class="pulse-integrity-link" href="' + esc(href) + '">'
        + '<span class="pulse-vitals-note-mark" aria-hidden="true">i</span>'
        + '<span>' + esc(text) + ' →</span>'
        + '</a></div>';
    }

    function renderVitalsHtml(pulse, options = {}) {
      const { glance: g, notes } = homeHealthGlance(pulse);
      const severity = g.severity || 'amber'; // 'neutral' is truthy; do not fold it into this fallback
      const faultRows = (g.issues || []).map(function (issue) {
        return {
          text: issue.text || '',
          href: issue.href || '/app/health/',
          severity: issue.severity || 'amber',
        };
      });
      const hasCaptureHealth = isPlainObject(pulse?.capture_health);
      let html = '<div class="pulse-status" id="pulse-vitals" data-home-surface="vitals" role="status" aria-live="polite">'
        + '<div class="pulse-vitals">'
        + '<div class="pulse-vitals-item"><span class="pulse-vitals-dot ' + esc(severity) + `" aria-hidden="true"></span>`
        + '<span class="pulse-vitals-verdict ' + esc(severity) + '" id="pulse-status-headline">'
        + esc(g.headline || '') + '</span></div>';
      if (g.last_reached) {
        html += `<div class="pulse-vitals-sep"></div><div class="pulse-vitals-item">${window.JournalI18n.renderHtml('journal.window.home.vitals.last.reached.timestamp', [['last_reached_at', g.last_reached]])}</div>`;
      }
      if (!hasCaptureHealth) {
        if (!g.issues?.length && g.last_observation) {
          html += `<div class="pulse-vitals-sep"></div><div class="pulse-vitals-item">${window.JournalI18n.renderHtml('journal.window.home.vitals.last.reached.timestamp', [['last_reached_at', g.last_observation]])}</div>`;
        }
        if (g.cta) {
          html += '<div class="pulse-vitals-sep"></div><a class="pulse-vitals-item pulse-vitals-cta" href="' + esc(g.cta.href || '#') + '">'
            + esc(g.cta.text || '') + '</a>';
        }
      }
      function noticePhrase(id, fallback, args) {
        try {
          return window.JournalI18n.renderHtml(id, args || []);
        } catch (error) {
          if (!String(error && error.message || '').includes('Unknown message')) throw error;
        }
        return fallback;
      }
      let noticeLabel = 'notifications';
      if (noticeUnreadStale) {
        noticeLabel = noticePhrase('journal.window.notifications.today.stale', 'notifications · count may be out of date');
      } else if (noticeUnread == null) {
        noticeLabel = noticePhrase('journal.window.notifications.today.unknown', 'notifications');
      } else if (noticeUnread === 0) {
        noticeLabel = noticePhrase('journal.window.notifications.today.zero', 'notifications');
      } else {
        noticeLabel = noticePhrase('journal.window.notifications.today.count', 'notifications · ' + String(noticeUnread), [['count', noticeUnread]]);
      }
      html += '<a class="pulse-vitals-notices-link" href="/app/notifications/" data-notice-unread="'
        + (noticeUnread == null ? 'unknown' : String(noticeUnread)) + '"'
        + (noticeUnreadStale ? ' data-notice-stale="true"' : '') + '>'
        + noticeLabel + '</a>';
      html += '<a class="pulse-vitals-health-link" href="/app/health/">'
        + window.JournalI18n.renderHtml('journal.window.view.status.label')
        + '</a>';
      if (hasCaptureHealth) {
        html += renderDeviceStripHtml(pulse, options);
      }
      // Not yet, and that's fine: a calm row on any verdict, never a chip and
      // never in the count (the day-0 rule).
      const note = isPlainObject(g.note) ? g.note : null;
      if (note && note.text) {
        html += '<a class="pulse-vitals-note" href="' + esc(note.href || '/app/health/') + '">'
          + '<span class="pulse-vitals-ring" aria-hidden="true"></span>'
          + '<span>' + esc(note.text) + ' →</span></a>';
      }
      html += '</div>';
      html += renderImportReviewRowHtml();
      if (faultRows.length) {
        html += '<ul class="pulse-waiting" aria-labelledby="pulse-status-headline">'
          + faultRows.map(waitingRowHtml).join('') + '</ul>';
      }
      html += renderIntegritySlotHtml(pulse);
      if (notes.length) {
        html += '<div class="pulse-vitals-notes">';
        notes.forEach(statusNote => {
          html += '<a class="pulse-vitals-note pulse-vitals-note--footnote" href="' + esc(statusNote.href) + '">'
            + '<span class="pulse-vitals-note-mark" aria-hidden="true">i</span>'
            + '<span>' + esc(statusNote.text) + ' →</span></a>';
        });
        html += '</div>';
      }
      html += '</div>';
      return html;
    }

    function paintNoticeUnread() {
      if (lastPulse) renderVitals(lastPulse);
    }

    // A failed or unreadable count stays on the last number, or unknown when
    // none has arrived. It is marked stale so the page does not present zero.
    function markNoticeUnreadStale() {
      if (noticeUnreadStale) return;
      noticeUnreadStale = true;
      paintNoticeUnread();
    }

    function applyNoticeUnreadBody(body) {
      if (!body || body.protocol_version !== 1 || typeof body.unread_total !== 'number') {
        markNoticeUnreadStale();
        return;
      }
      const same = noticeUnread === body.unread_total;
      const wasStale = noticeUnreadStale;
      noticeUnread = body.unread_total;
      noticeUnreadStale = false;
      confirmed('notices');
      if (same && !wasStale) return;
      paintNoticeUnread();
    }

    // One count is in flight at a time. An invalidation that arrives during it
    // waits, then reads once more, so the visible number is the later total.
    function refreshNoticeUnread() {
      if (noticeUnreadRequest) {
        noticeUnreadFollow = true;
        return noticeUnreadRequest;
      }
      noticeUnreadFollow = false;
      const asked = reachedMs();
      noticeUnreadRequest = apiJson('/api/notifications?limit=1').then(function (body) {
        noticeUnreadRequest = null;
        const follow = noticeUnreadFollow;
        noticeUnreadFollow = false;
        applyNoticeUnreadBody(body);
        if (follow) return refreshNoticeUnread();
      }, function (error) {
        noticeUnreadRequest = null;
        const follow = noticeUnreadFollow;
        noticeUnreadFollow = false;
        if (noticeUnread !== null && readKind(error) === 'transient') keep('notices', asked);
        else markNoticeUnreadStale();
        if (follow) return refreshNoticeUnread();
      });
      return noticeUnreadRequest;
    }

    function renderVitals(pulse) {
      validatePulse(pulse);
      settleChecking();
      const current = document.getElementById('pulse-vitals');
      const awaitingOpen = Boolean(current?.querySelector('[data-home-devices-awaiting]')?.open);
      const active = document.activeElement;
      const focusedHref = current?.contains(active) && active.tagName === 'A' ? active.getAttribute('href') : null;
      const html = renderVitalsHtml(pulse, { awaitingOpen });
      if (!current || drawnCards.get('vitals') !== html) {
        replaceHomeSurface('vitals', html, []);
        if (focusedHref) {
          const next = Array.from(document.querySelectorAll('#pulse-vitals a'))
            .find(link => link.getAttribute('href') === focusedHref)
            || document.querySelector('#pulse-vitals .pulse-vitals-health-link');
          next?.focus({ preventScroll: true });
        }
      }
      renderReadyToShape(pulse);
      syncHomePinOffer(pulse);
      syncHomeLiveBadge(pulse);
    }

    function renderWelcomeHtml() {
      return '<p class="pulse-welcome" data-home-surface="welcome">'
        + window.JournalI18n.renderHtml('journal.window.home.window.explanation.this.is.where.your.day.comes')
        + '</p>';
    }

    function downloadProgress(message, fallback, { bytes_done: done, bytes_total: total }) {
      if (!Number.isFinite(done) || !Number.isFinite(total) || total <= 0) {
        return window.JournalI18n.renderHtml(fallback);
      }
      return window.JournalI18n.renderHtml(message, [
        ['downloaded_gb', window.JournalI18n.decimal(done / 1e9, 1)],
        ['total_gb', window.JournalI18n.decimal(total / 1e9, 1)]
      ]);
    }

    function renderDownloadBar(kind, done, total) {
      if (!Number.isFinite(done) || !Number.isFinite(total) || total <= 0) {
        return '';
      }
      return '<progress class="pulse-progress" data-download-bar="' + esc(kind) + '" value="' + esc(done) + '" max="' + esc(total) + '"></progress>';
    }

    // Asking for a sentence makes sense once sound reaches the journal. Before
    // that, turning a source on is the step, and the rows below say so.
    function sentenceIsShown() {
      const state = firstMinutesPayload?.proof?.state;
      return Boolean(state) && !['none', 'waiting', 'no_audio'].includes(state);
    }

    function renderSayASentence() {
      if (!sentenceIsShown()) return '';
      const proof = firstMinutesPayload.proof;
      const state = proof.state;

      const time = proof.start_at
        ? (window.JournalFormat ? window.JournalFormat.timestamp(proof.start_at) : proof.start_at)
        : '';
      const timeArgs = [['time', String(time)]];

      let innerHtml = '';
      if (state !== 'heard') {
        innerHtml += `<h4>${window.JournalI18n.renderHtml('journal.window.home.visible.text.say.a.sentence.out.loud')}</h4>`
          + `<p>${window.JournalI18n.renderHtml('journal.window.home.visible.text.it.appears.here.as.text')}</p>`;
      }

      if (state === 'transcribing') {
        innerHtml += `<p>${window.JournalI18n.renderHtml('journal.window.home.proof.transcribing', timeArgs)}</p>`;
      } else if (state === 'nothing_heard') {
        innerHtml += `<p>${window.JournalI18n.renderHtml('journal.window.home.proof.nothing.heard', timeArgs)}</p>`;
      } else if (state === 'failed') {
        innerHtml += `<p>${window.JournalI18n.renderHtml('journal.window.home.proof.failed', timeArgs)}</p>`
          + '<a href="' + esc(proof.href || '/app/health/') + `">${window.JournalI18n.renderHtml('journal.window.home.action.see.status')}</a>`;
      } else if (state === 'heard') {
        if (proof.fresh === true) {
          innerHtml += '<p data-proof-heard-fresh></p>'
            + '<a href="' + esc(proof.href || '#') + `">${window.JournalI18n.renderHtml('journal.window.home.action.open.it')}</a>`;
        } else {
          innerHtml += `<p>${window.JournalI18n.renderHtml('journal.window.home.proof.heard.saved', timeArgs)}</p>`
            + '<a href="' + esc(proof.href || '#') + `">${window.JournalI18n.renderHtml('journal.window.home.action.open.it')}</a>`;
        }
      }

      return '<div class="pulse-getting-started-step" data-proof-state="' + esc(state) + '">'
        + innerHtml
        + '</div>';
    }

    function placesPrecision(read) {
      const cats = Array.isArray(read?.categories) ? read.categories : [];
      if (!cats.includes('places')) return 'full';
      if (cats.includes('places_names')) return 'names';
      if (cats.includes('places_approx')) return 'approx';
      if (cats.includes('places_full')) return 'full';
      return 'names';
    }

    function starterQuestionsForConnection(connection, journalKinds) {
      if (!isPlainObject(connection) || connection.paused) return [];
      const read = connection.permission?.read;
      if (!isPlainObject(read)) return [];
      const cats = new Set(Array.isArray(read.categories) ? read.categories : []);
      const isWhole = read.scope?.kind === 'whole_journal';
      const hasFacetIds = read.scope?.kind === 'facets'
        && Array.isArray(read.scope?.ids)
        && read.scope.ids.length > 0;
      const jk = isPlainObject(journalKinds) ? journalKinds : {};
      const out = [];
      if (jk.transcript_days_7_plus && jk.has_summaries && isWhole && cats.has('transcripts') && cats.has('facets')) {
        out.push({ id: 'chapter', promptKey: 'journal.window.agents.ideas.prompt.chapter', usesKey: 'journal.window.agents.ideas.uses.transcripts.summaries' });
      }
      if (jk.has_entities && jk.has_summaries && isWhole && cats.has('entities') && cats.has('facets') && cats.has('transcripts')) {
        out.push({ id: 'people-circles', promptKey: 'journal.window.agents.ideas.prompt.people.circles', usesKey: 'journal.window.agents.ideas.uses.entities.summaries.transcripts' });
      } else if (jk.has_entities && cats.has('entities') && (isWhole || hasFacetIds)) {
        out.push({ id: 'entities', promptKey: 'journal.window.agents.ideas.prompt.entities', usesKey: 'journal.window.agents.ideas.uses.entities' });
      }
      if (jk.has_places && isWhole && cats.has('places')) {
        const precision = placesPrecision(read);
        out.push({
          id: precision === 'names' ? 'places-list' : 'places-map',
          promptKey: precision === 'names' ? 'journal.window.agents.ideas.prompt.places.list' : 'journal.window.agents.ideas.prompt.places.map',
          usesKey: 'journal.window.agents.ideas.uses.places',
        });
      }
      if (jk.has_photos && isWhole && cats.has('photos')) {
        out.push({ id: 'photos', promptKey: 'journal.window.agents.ideas.prompt.photos', usesKey: 'journal.window.agents.ideas.uses.photos' });
      }
      if (out.length === 0 && jk.has_transcripts && isWhole && cats.has('transcripts')) {
        out.push({ id: 'today', promptKey: 'journal.window.agents.ideas.prompt.today', usesKey: 'journal.window.agents.ideas.uses.transcripts' });
      }
      return out.slice(0, 2);
    }

    function renderAgentStarterHtml(connection, items) {
      if (!connection || !Array.isArray(items) || !items.length) return '';
      const agentName = String(connection.name || '').trim()
        || window.JournalI18n.render('journal.window.view.agents.label');
      const rowsHtml = items.map(function (item) {
        const promptText = window.JournalI18n.render(item.promptKey);
        const qId = 'home-agent-idea-' + item.id;
        return '<li class="pulse-agent-idea-row" data-agent-idea="' + esc(item.id) + '">'
          + '<div class="pulse-agent-idea-main">'
          + '<q class="pulse-agent-idea-q" id="' + esc(qId) + '">' + esc(promptText) + '</q>'
          + '<small class="pulse-agent-idea-uses">' + window.JournalI18n.renderHtml(item.usesKey) + '</small>'
          + '</div>'
          + '<button type="button" class="pulse-copy-button" data-copy-agent-idea data-prompt="' + esc(promptText) + '" aria-describedby="' + esc(qId) + '">'
          + window.JournalI18n.renderHtml('journal.window.agents.button.label.copy')
          + '</button>'
          + '</li>';
      }).join('');
      return '<div class="pulse-agent-ideas" data-home-agent-ideas>'
        + '<h4 class="pulse-agent-ideas-head">'
        + window.JournalI18n.renderHtml('journal.window.agents.ideas.heading', [['agent_name', agentName]])
        + '</h4>'
        + '<p class="pulse-agent-ideas-lead">'
        + window.JournalI18n.renderHtml('journal.window.agents.ideas.lead', [['agent_name', agentName]])
        + '</p>'
        + '<ul class="pulse-agent-ideas-list">' + rowsHtml + '</ul>'
        + '</div>';
    }

    function agentCheckState() {
      if (!agentsSettled) {
        return { inFlight: true, done: false, showStep: false, showStarter: false };
      }
      if (agentsPayload && agentsPayload.failed) {
        return { inFlight: false, done: true, showStep: false, showStarter: false };
      }
      if (!agentsPayload || !Array.isArray(agentsPayload.connections)) {
        return { inFlight: false, done: false, showStep: false, showStarter: false };
      }
      if (agentsPayload.connections.length > 0) {
        const anyUsedThisWeek = agentsPayload.connections.some(function (conn) {
          return isPlainObject(conn) && Number(conn.requests_this_week) > 0;
        });
        if (!anyUsedThisWeek && isPlainObject(agentsPayload.journal_kinds)) {
          for (let i = 0; i < agentsPayload.connections.length; i += 1) {
            const conn = agentsPayload.connections[i];
            if (!isPlainObject(conn) || conn.requests_this_week !== 0) continue;
            const starterItems = starterQuestionsForConnection(conn, agentsPayload.journal_kinds);
            if (starterItems.length > 0) {
              return {
                inFlight: false,
                done: false,
                showStep: false,
                showStarter: true,
                starterConnection: conn,
                starterItems,
              };
            }
          }
        }
        return { inFlight: false, done: true, showStep: false, showStarter: false };
      }
      return { inFlight: false, done: false, showStep: true, showStarter: false };
    }

    function isGettingStartedVisible() {
      if (!firstMinutesPayload || firstMinutesPayload.window_open !== true) {
        return false;
      }
      const agentState = agentCheckState();
      // The sources can change which step comes first, so the card waits for
      // them too: the filled button must not move as the page loads.
      if (agentState.inFlight || !sourcesSettled) {
        return false;
      }
      const checks = firstMinutesPayload.checks || {};
      const phoneNotDone = checks.phone !== true;
      const thinkingNotDone = checks.thinking !== true;
      const agentNotDone = !agentState.done;
      const heardNotDone = checks.heard === false && sentenceIsShown();
      return phoneNotDone || thinkingNotDone || agentNotDone || heardNotDone;
    }

    const FIRST_DEVICE_AGE = Object.assign(Object.create(null), {
      second: 'journal.window.home.device.last.added.second',
      minute: 'journal.window.home.device.last.added.minute',
      hour: 'journal.window.home.device.last.added.hour',
      day: 'journal.window.home.device.last.added.day',
      week: 'journal.window.home.device.last.added.week',
      month: 'journal.window.home.device.last.added.month'
    });

    function renderDeviceLine(device) {
      const state = device.state || 'other';
      let copy = '';
      if (state === 'awaiting_first') {
        copy = window.JournalI18n.renderHtml('journal.window.home.device.paired.awaiting', [['name', String(device.name || '')]]);
      } else if (state === 'receiving' || state === 'quiet') {
        const age = device.last_added_age;
        const message = age && FIRST_DEVICE_AGE[age.unit];
        if (message) {
          copy = window.JournalI18n.renderHtml(message, [
            ['name', String(device.name || '')],
            ['quantity', window.JournalI18n.cardinalQuantity(age.count)],
            ['count', String(age.count)]
          ]);
        } else {
          copy = window.JournalI18n.renderHtml('journal.window.home.device.paired', [['name', String(device.name || '')]]);
        }
      } else {
        copy = window.JournalI18n.renderHtml('journal.window.home.device.paired', [['name', String(device.name || '')]]);
      }
      return '<div class="pulse-device-line" data-device-state="' + esc(state) + '">'
        + '<p>' + copy + '</p>'
        + '</div>';
    }

    // One thing left to do: what it is, then what to press. The first one on the
    // card stands out (see `.pulse-getting-started-steps` in workspace.html).
    function renderStepHtml(name, attribute, title, body, actions) {
      const titleId = 'getting-started-' + name;
      return '<div class="pulse-getting-started-step" ' + attribute + '>'
        + '<div class="pulse-step-text"><h4 id="' + titleId + '">' + title + '</h4>' + body + '</div>'
        + '<div class="pulse-step-actions">'
        + actions.map(function (action) {
          return '<a href="' + esc(action.href) + '" aria-describedby="' + titleId + '">' + action.text + '</a>';
        }).join('')
        + '</div></div>';
    }

    function renderAgentStepHtml() {
      return renderStepHtml('agent', 'data-agent-step',
        window.JournalI18n.renderHtml('journal.window.home.visible.text.connect.an.agent'),
        `<p>${window.JournalI18n.renderHtml('journal.window.home.setup.agent.description', [['agent', 'ChatGPT']])}</p>`,
        [{ href: '/app/agents/', text: window.JournalI18n.renderHtml('journal.window.agents.button.label.set.it.up') }]);
    }

    function renderPhoneStepHtml() {
      return renderStepHtml('phone', 'data-phone-step',
        window.JournalI18n.renderHtml('journal.window.home.visible.text.add.your.phone'),
        `<p>${window.JournalI18n.renderHtml('journal.window.home.setup.phone.download', [['site', 'solstone.app/mobile']])}</p>`,
        [{ href: '/app/network/#devices', text: window.JournalI18n.renderHtml('journal.window.home.link.label.pair.a.device') }]);
    }

    // Photos and email fill days that are already past, so they are worth
    // offering first. A row stays until the owner has chosen what comes in:
    // before that, nothing does.
    const FIRST_SOURCES = [
      ['photos', 'journal.window.home.setup.sources.photos', 'journal.window.sources.photos.row.open'],
      ['email', 'journal.window.home.setup.sources.email', 'journal.window.sources.syncs.action.connect'],
    ];

    function sourceSyncs() {
      return Array.isArray(sourcesPayload?.syncs) ? sourcesPayload.syncs.filter(isPlainObject) : [];
    }

    function renderSourceStepsHtml() {
      const syncs = sourceSyncs();
      return FIRST_SOURCES.map(function ([slug, line, open]) {
        const sync = syncs.find(function (item) { return item.slug === slug; });
        const started = sync?.status === 'setting_up';
        if ((!started && sync?.status !== 'available') || !sync.name) return '';
        return renderStepHtml(slug, 'data-source-step="' + slug + '"',
          esc(sync.name),
          `<p>${window.JournalI18n.renderHtml(line)}</p>`,
          [{ href: '/app/sources/' + slug, text: window.JournalI18n.renderHtml(started ? 'journal.window.home.setup.action.finish' : open) }]);
      }).filter(Boolean);
    }

    // Whether the journal holds anything an agent could read yet: a segment from
    // anywhere, imports included, or a source that has been bringing things in.
    function somethingIsIn() {
      if (firstMinutesPayload?.holds_anything === true) return true;
      return sourceSyncs().some(function (sync) {
        return ['connected', 'paused', 'attention'].includes(sync.status);
      });
    }

    function renderThinkingStepHtml(step) {
      const words = function (id) { return window.JournalI18n.renderHtml(id); };
      const attribute = 'data-thinking-step="' + esc(step) + '"';
      if (step === 'choose') {
        // Setup recommends this computer only where local thinking fits it
        // comfortably. Anywhere else the owner compares the ways first.
        const fits = setupPayload?.thinking?.fit === 'comfortable';
        return renderStepHtml('thinking', attribute,
          words('journal.window.home.setup.thinking.title'),
          `<p>${words('journal.window.home.setup.thinking.body')}</p>`
            + (fits ? `<p>${words('journal.window.home.setup.thinking.fits')}</p>` : ''),
          fits
            ? [
              { href: '/app/thinking/#local-setup', text: words('journal.window.home.setup.thinking.action.local') },
              { href: '/app/thinking/', text: words('journal.window.home.setup.thinking.action.other') },
            ]
            : [{ href: '/app/thinking/', text: words('journal.window.home.setup.thinking.action.how') }]);
      }
      if (step === 'cant_run') {
        return renderStepHtml('thinking', attribute,
          words('journal.window.home.window.explanation.your.journal.s.computer.can.t'),
          `<p>${words('journal.window.home.visible.text.choose.another.way.when.you.re')}</p>`,
          [{ href: '/app/thinking/', text: words('journal.window.home.setup.action.choose') }]);
      }
      const unfinished = {
        byo: ['journal.window.home.window.explanation.finish.setting.up.your.own.model', '/app/thinking/#byo-setup'],
        confidential: ['journal.window.home.window.explanation.finish.setting.up.confidential.processing', '/app/thinking/#confidential-setup'],
        local: ['journal.window.home.window.explanation.finish.setting.up.local.thinking', '/app/thinking/#local-setup'],
      }[step];
      if (!unfinished) return '';
      return renderStepHtml('thinking', attribute, words(unfinished[0]), '',
        [{ href: unfinished[1], text: words('journal.window.home.setup.action.finish') }]);
    }

    function renderGettingStartedHtml() {
      if (!firstMinutesPayload) return '';

      let html = '<div class="pulse-getting-started" id="getting-started" data-home-surface="getting-started">'
        + `<h2>${window.JournalI18n.renderHtml('journal.window.home.section.heading.getting.started')}</h2>`;

      if (firstMinutesPayload.devices_known !== false && Array.isArray(firstMinutesPayload.devices)) {
        firstMinutesPayload.devices.forEach(function (device) {
          html += renderDeviceLine(device);
        });
      }

      if (setupPayload && setupPayload.downloads) {
        const dl = setupPayload.downloads;
        if (dl.thinking) {
          const state = dl.thinking.state;
          if (state === 'downloading') {
            const message = downloadProgress('journal.window.home.download.thinking.progress', 'journal.window.home.visible.text.downloading.the.local.model', dl.thinking);
            const bar = renderDownloadBar('thinking', dl.thinking.bytes_done, dl.thinking.bytes_total);
            html += '<div class="pulse-download" data-download="thinking" data-download-state="downloading">'
              + `<p>${message}</p>`
              + bar
              + `<a href="/app/thinking/#local-setup">${window.JournalI18n.renderHtml('journal.window.home.link.label.cancel.on.the.thinking.page')}</a>`
              + '</div>';
          } else if ((state === 'error' || state === 'cancelled') && setupPayload?.thinking?.capability !== 'blocked') {
            html += '<div class="pulse-download" data-download="thinking" data-download-state="' + esc(state) + '">'
              + `<p>${window.JournalI18n.renderHtml('journal.window.home.visible.text.the.local.model.didn.t.finish')}</p>`
              + `<a href="/app/thinking/#local-setup">${window.JournalI18n.renderHtml('journal.window.home.link.label.try.again.on.the.thinking.page')}</a>`
              + '</div>';
          }
        }
        if (dl.speech) {
          const state = dl.speech.state;
          if (state === 'downloading') {
            const message = downloadProgress('journal.window.home.download.speech.progress', 'journal.window.home.visible.text.downloading.the.speech.model', dl.speech);
            const bar = renderDownloadBar('speech', dl.speech.bytes_done, dl.speech.bytes_total);
            html += '<div class="pulse-download" data-download="speech" data-download-state="downloading">'
              + `<p>${message}</p>`
              + bar
              + '</div>';
          } else if (state === 'error' || state === 'cancelled') {
            // A missing bundled speech package is fixed by repairing the
            // install, not by downloading again: say what the journal says to
            // do, and offer no retry.
            const packageMissing = dl.speech.error?.code === 'speech_package_unavailable';
            const guidance = packageMissing && typeof dl.speech.error.detail === 'string'
              ? '<p data-speech-guidance>' + esc(dl.speech.error.detail) + '</p>' : '';
            // Nothing was downloaded in that case, only a bundle checked, so the
            // download line would be false: the journal's guidance stands alone.
            if (packageMissing) {
              if (guidance) {
                html += '<div class="pulse-download" data-download="speech" data-download-state="' + esc(state) + '">'
                  + guidance + '</div>';
              }
            } else {
              // Setup actions answer only on the journal's own computer, so a
              // linked device sees the line without a button it can't use.
              const retry = setupPayload.actions === true
                ? '<button type="button" data-speech-retry' + (speechRetryInFlight ? ' disabled' : '') + `>${window.JournalI18n.renderHtml('journal.window.home.visible.text.try.again')}</button>`
                : '';
              html += '<div class="pulse-download" data-download="speech" data-download-state="' + esc(state) + '">'
                + `<p>${window.JournalI18n.renderHtml('journal.window.home.visible.text.the.speech.model.didn.t.finish')}</p>`
                + retry
                + (speechRetryError && (dl.speech.attempt_id ?? null) === speechRetryFor ? '<p role="alert">' + esc(speechRetryError) + '</p>' : '')
                + '</div>';
            }
          }
        }
      }

      if (firstMinutesPayload.first_segment) {
        const seg = firstMinutesPayload.first_segment;
        const time = window.JournalFormat ? window.JournalFormat.timestamp(seg.start_at) : seg.start_at;
        let text = '';
        if (seg.thinking === 'read') {
          text = window.JournalI18n.renderHtml('journal.window.home.first.segment.read', [['time', String(time)]]);
        } else if (seg.thinking === 'pending') {
          text = window.JournalI18n.renderHtml('journal.window.home.first.segment.pending', [['time', String(time)]]);
        } else {
          text = window.JournalI18n.renderHtml('journal.window.home.first.segment.arrived', [['time', String(time)]]);
        }
        html += '<div class="pulse-first-segment" data-segment-thinking="' + esc(seg.thinking || 'none') + '">'
          + '<p>' + text + '</p>'
          + '<a href="' + esc(seg.href || '#') + `">${window.JournalI18n.renderHtml('journal.window.home.action.open.it')}</a>`
          + '</div>';
      } else if (typeof firstMinutesPayload.first_import?.href === 'string') {
        html += '<div class="pulse-first-segment" data-first-import>'
          + `<p>${window.JournalI18n.renderHtml('journal.window.home.health.imported.headline')}</p>`
          + '<a href="' + esc(firstMinutesPayload.first_import.href) + `">${window.JournalI18n.renderHtml('journal.window.home.action.open.it')}</a>`
          + '</div>';
      }

      html += renderSayASentence();

      // In the order they matter: thinking, because everything waits for it, then
      // the phone, then what fills past days, then asking about any of it.
      const stepsHtml = [];
      const agentState = agentCheckState();
      const checks = firstMinutesPayload.checks || {};
      let step = firstMinutesPayload.thinking?.step;
      const capability = setupPayload?.thinking?.capability;
      const thinkingDownloadState = setupPayload?.downloads?.thinking?.state;
      // Setup saves a choice before any lane is active, so "nothing chosen"
      // can still have a saved intention behind it: continue that lane. Once a
      // lane is active the brain decides, so a later change by the owner wins.
      const savedChoice = setupPayload?.thinking?.choice;
      if (step === 'choose' && savedChoice === 'byo') {
        step = 'byo';
      } else if (step === 'choose' && savedChoice === 'spp') {
        step = 'confidential';
      } else if (step === 'choose' && savedChoice === 'local') {
        step = 'local';
      }
      if (capability === 'blocked' && (step === 'choose' || step === 'local')) {
        step = 'cant_run';
      }
      if (step === 'local' && thinkingDownloadState === 'downloading') {
        step = 'none';
      }
      if (step && step !== 'none') {
        const thHtml = renderThinkingStepHtml(step);
        if (thHtml) stepsHtml.push(thHtml);
      }
      if (checks.phone === false) {
        stepsHtml.push(renderPhoneStepHtml());
      }
      const sourceSteps = renderSourceStepsHtml();
      stepsHtml.push(...sourceSteps);
      // An agent has nothing to read in an empty journal, so it waits, unless
      // it is all that's left.
      if (agentState.showStep && (somethingIsIn() || stepsHtml.length === 0)) {
        stepsHtml.push(renderAgentStepHtml());
      }

      if (stepsHtml.length > 0) {
        html += `<h3 data-getting-started-next>${window.JournalI18n.renderHtml('journal.window.home.section.heading.next')}</h3>`
          + '<div class="pulse-getting-started-steps">' + stepsHtml.join('') + '</div>';
        if (sourceSteps.length > 0) {
          html += `<p class="pulse-step-all"><a href="/app/sources/">${window.JournalI18n.renderHtml('journal.window.home.setup.sources.all')}</a></p>`;
        }
      }

      if (agentState.showStarter) {
        html += renderAgentStarterHtml(agentState.starterConnection, agentState.starterItems);
      }

      html += '</div>';
      return html;
    }

    // Getting started comes and goes on its own; the welcome line beside it
    // stays put.
    function updateGettingStartedSurface() {
      if (!surface || !lastPulse) return;
      const current = surface.querySelector('[data-home-surface="getting-started"]');
      if (isGettingStartedVisible()) {
        const html = renderGettingStartedHtml();
        if (current) {
          current.outerHTML = html;
        } else {
          replaceHomeSurface('getting-started', html, predecessors('getting-started'));
        }
        hydrateGettingStartedMarkup();
        keepGettingStartedFirst();
      } else if (current) {
        drawnCards.delete('getting-started');
        current.remove();
      }
    }

    function hasActiveDownload() {
      if (!setupPayload || !setupPayload.downloads) return false;
      const dl = setupPayload.downloads;
      return dl.thinking?.state === 'downloading' || dl.speech?.state === 'downloading';
    }

    function clearDownloadTimer() {
      downloadTimer?.();
      downloadTimer = null;
    }

    function scheduleOrClearDownloadTimer() {
      if (firstMinutesClosed) {
        clearDownloadTimer();
        return;
      }
      const proof = firstMinutesPayload?.proof;
      const proofNeedsTimer = proof && (
        proof.state === 'waiting' ||
        proof.state === 'transcribing' ||
        (proof.state === 'heard' && proof.fresh === true)
      );
      if (!hasActiveDownload() && !proofNeedsTimer) clearDownloadTimer();
      else if (!downloadTimer) downloadTimer = ctx.visibleInterval(readFirstMinutes, 15000);
    }

    function readFirstMinutes() {
      if (firstMinutesClosed) return Promise.resolve(null);
      if (!firstMinutesRequest) {
        const asked = reachedMs();
        firstMinutesRequest = apiJson(FIRST_MINUTES_URL)
          .then(function (data) {
            confirmed('firstMinutes');
            if (!data || typeof data.window_open !== 'boolean') {
              firstMinutesPayload = null;
              setupPayload = null;
            } else if (data.window_open === false) {
              firstMinutesClosed = true;
              firstMinutesPayload = null;
              setupPayload = null;
              clearDownloadTimer();
            } else {
              firstMinutesPayload = data;
              // Setup progress and the saved choice come with first minutes,
              // which a linked device can read; `/init/api/state` stays local.
              setupPayload = isPlainObject(data.setup) ? data.setup : null;
              if (!sourcesSettled) readSources();
            }
            scheduleOrClearDownloadTimer();
            updateGettingStartedSurface();
            return data;
          })
          .catch(function (error) {
            if (firstMinutesPayload && readKind(error) === 'transient') {
              keep('firstMinutes', asked);
              scheduleOrClearDownloadTimer();
            } else {
              forgetFirstMinutes();
            }
            return null;
          })
          .finally(function () {
            firstMinutesRequest = null;
          });
      }
      return firstMinutesRequest;
    }

    function forgetFirstMinutes() {
      firstMinutesPayload = null;
      setupPayload = null;
      scheduleOrClearDownloadTimer();
      updateGettingStartedSurface();
    }

    function showAgentsFailed() {
      agentsSettled = true;
      agentsPayload = { failed: true };
      updateGettingStartedSurface();
    }

    function readAgents() {
      if (firstMinutesClosed) return Promise.resolve(null);
      if (typeof ctx.read !== 'function') {
        showAgentsFailed();
        return Promise.resolve(null);
      }
      if (!agentsRequest) {
        const asked = reachedMs();
        agentsRequest = ctx.read(AGENTS_STATE_URL, { noAuthRedirect: true })
          .then(function (data) {
            agentsSettled = true;
            agentsPayload = isPlainObject(data) ? data : { connections: null };
            confirmed('agents');
            updateGettingStartedSurface();
            return data;
          })
          .catch(function (error) {
            if (agentsPayload && !agentsPayload.failed && readKind(error) === 'transient') keep('agents', asked);
            else showAgentsFailed();
            return null;
          })
          .finally(function () {
            agentsRequest = null;
          });
      }
      return agentsRequest;
    }

    // Which sources the owner has started. Only the first-minutes card uses it,
    // so it is read once that card is known to be open. A read that fails leaves
    // the rows as they were.
    function readSources() {
      if (firstMinutesClosed) return Promise.resolve(null);
      if (typeof ctx.read !== 'function') {
        sourcesSettled = true;
        return Promise.resolve(null);
      }
      if (!sourcesRequest) {
        sourcesRequest = ctx.read(SOURCES_CATALOG_URL, { noAuthRedirect: true })
          .then(function (data) {
            if (isPlainObject(data)) sourcesPayload = data;
            return data;
          })
          .catch(function () { return null; })
          .finally(function () {
            sourcesRequest = null;
            sourcesSettled = true;
            updateGettingStartedSurface();
          });
      }
      return sourcesRequest;
    }

    // Why a change on this page didn't go through, or that nobody can say.
    function unmadeText({ state, error }) {
      return window.SolWrites.unsettledText(state)
        || (typeof error?.serverMessage === 'string' ? error.serverMessage.trim() : '');
    }

    // Starting the download again is a new attempt with its own id, so a read
    // tells whether it began.
    async function handleSpeechRetry(button) {
      if (speechRetryInFlight || typeof ctx.write !== 'function') return;
      speechRetryInFlight = true;
      speechRetryError = '';
      if (button) button.disabled = true;
      const attempt = (setup) => setup?.downloads?.speech?.attempt_id ?? null;
      const before = attempt(setupPayload);
      const result = await window.SolWrites.settle(ctx, {
        subject: 'speech download',
        intent: 'retry_speech_download',
        kind: 'speech-download',
        refused: ['init_local_only', 'restore_pending', 'invalid_request', 'invalid_operation_for_state', 'status_unreadable', 'lease_unavailable'],
        send: () => ctx.write(SETUP_ACTION_URL, {
          method: 'POST',
          headers: { 'Content-Type': 'application/json' },
          body: JSON.stringify({ action: 'retry_speech_download' }),
          noAuthRedirect: true,
        }),
        check: () => ctx.read(FIRST_MINUTES_URL, { fresh: true, noAuthRedirect: true }),
        shown: (read) => attempt(read?.setup) !== null && attempt(read.setup) !== before,
        late: () => {
          speechRetryError = '';
          readFirstMinutes();
        },
      });
      if (result.state === 'dropped') return;
      speechRetryInFlight = false;
      if (result.state !== 'saved') {
        speechRetryError = unmadeText(result);
        speechRetryFor = before;
        if (button) button.disabled = false;
        updateGettingStartedSurface();
      }
      readFirstMinutes();
    }

    function handleCopyAgentIdea(button) {
      const prompt = button.getAttribute('data-prompt') || '';
      if (!prompt) return;
      const clipboard = (window.navigator || (typeof navigator !== 'undefined' ? navigator : null))?.clipboard;
      let copy;
      try {
        if (window.convey && typeof window.convey.copyToClipboard === 'function') {
          copy = window.convey.copyToClipboard(prompt);
        } else if (clipboard && typeof clipboard.writeText === 'function') {
          copy = clipboard.writeText(prompt);
        } else {
          return;
        }
      } catch (error) {
        logError(error, 'home: copy agent idea failed');
        return;
      }
      Promise.resolve(copy).then(function () {
        if (ctx.disposed || button.isConnected === false) return;
        button.innerHTML = window.JournalI18n.renderHtml('journal.window.agents.visible.text.copied');
      }, function (error) {
        logError(error, 'home: copy agent idea failed');
      });
    }

    const waitsForRestart = (status) => (Array.isArray(status?.security?.flags) ? status.security.flags : [])
      .some((flag) => flag?.restart === true);

    // The restart ends the very process that would answer, so no reply is the
    // usual one. The journal has restarted once it no longer asks for it, which
    // the first reads may still do: it goes down a moment later.
    async function handleSecurityRestart(button) {
      if (securityRestartInFlight || typeof ctx.write !== 'function') return;
      securityRestartInFlight = true;
      securityRestartError = '';
      if (button) button.disabled = true;
      if (lastSecurityPayload) renderSecurity(lastSecurityPayload);
      const until = Date.now() + RESTART_WAIT_MS;
      let answered = false;
      const status = () => ctx.read('/api/system/status', { fresh: true, noAuthRedirect: true });
      const result = await window.SolWrites.settle(ctx, {
        subject: 'restart',
        intent: 'restart',
        kind: 'restart',
        send: () => ctx.write(SYSTEM_RESTART_URL, {
          method: 'POST',
          headers: { 'Content-Type': 'application/json' },
          body: '{}',
          noAuthRedirect: true,
        }).catch((error) => {
          answered = Boolean(error?.status);
          throw error;
        }),
        check: async () => {
          let now = await status();
          while (!answered && waitsForRestart(now) && Date.now() < until) {
            await new Promise((resolve) => ctx.setTimeout(resolve, RESTART_LOOK_MS));
            now = await status();
          }
          return now;
        },
        shown: (now) => isPlainObject(now?.security) && !waitsForRestart(now),
        late: () => {
          securityRestartError = '';
          readSecurity({ fresh: true });
        },
      });
      if (result.state === 'dropped') return;
      securityRestartInFlight = false;
      if (result.state === 'saved') {
        readSecurity({ fresh: true });
        return;
      }
      securityRestartError = unmadeText(result);
      if (lastSecurityPayload) renderSecurity(lastSecurityPayload);
      else if (button) button.disabled = false;
    }

    function narrativeScope(pulse) {
      if (pulse.narrative_source !== 'pulse') return '';
      const scope = pulse.narrative_window;
      const keys = ['segments', 'activities', 'input_segments', 'input_activities'];
      if (!scope || !keys.every(key => Number.isSafeInteger(scope[key]) && scope[key] >= 0)) {
        return `<p class="pulse-narrative-meta" data-narrative-scope="unknown">${window.JournalI18n.renderHtml('journal.window.home.visible.text.what.this.summary.covers.wasn.t')}</p>`;
      }
      const wholeDay = Number.isSafeInteger(scope.day_activities) && scope.day_activities > 0;
      const since = scope.since_ms > 0 && Number.isFinite(scope.since_ms) && Math.abs(scope.since_ms) <= 8640000000000000
        ? window.JournalFormat.timestamp(new Date(scope.since_ms).toISOString())
        : '';
      const day = [['activity_quantity', window.JournalI18n.cardinalQuantity(scope.day_activities || 0)],
        ['count', String(scope.day_activities || 0)]];
      // A full day is written from some of its activities. An account stored
      // before the day's own number was kept can't say how many there were.
      const partOfDay = wholeDay && Number.isSafeInteger(scope.day_total) && scope.day_total > scope.day_activities;
      const part = [['activity_quantity', window.JournalI18n.cardinalQuantity(scope.day_total || 0)],
        ['count', String(scope.day_activities || 0)], ['total', String(scope.day_total || 0)]];
      const sentences = partOfDay ? [
        since
          ? window.JournalI18n.render('journal.window.home.narrative.coverage.day.part.since', [...part, ['start_time', since]])
          : window.JournalI18n.render('journal.window.home.narrative.coverage.day.part', part)
      ] : wholeDay ? [
        since
          ? window.JournalI18n.render('journal.window.home.narrative.coverage.day.since', [...day, ['start_time', since]])
          : window.JournalI18n.render('journal.window.home.narrative.coverage.day', day)
      ] : [
        window.JournalI18n.render('journal.window.home.narrative.coverage.batch.counts', [
          ['segment_quantity', window.JournalI18n.cardinalQuantity(scope.input_segments)],
          ['activity_quantity', window.JournalI18n.cardinalQuantity(scope.input_activities)],
          ['processed_segments', String(scope.segments)], ['batch_segments', String(scope.input_segments)],
          ['processed_activities', String(scope.activities)], ['batch_activities', String(scope.input_activities)]
        ]),
        window.JournalI18n.render('journal.window.home.narrative.coverage.overlap')
      ];
      if (!wholeDay && since) {
        sentences.push(window.JournalI18n.render('journal.window.home.narrative.coverage.started', [['start_time', since]]),
          window.JournalI18n.render('journal.window.home.narrative.coverage.clock'));
      }
      const gaps = Array.isArray(scope.gaps) ? scope.gaps : [];
      return `<details class="pulse-narrative-meta"><summary>${window.JournalI18n.renderHtml('journal.window.home.disclosure.label.what.this.summary.covers')}</summary><p>` + esc(sentences.join(' ')) + '</p>'
        + (gaps.length ? `<p>${window.JournalI18n.renderHtml('journal.window.home.visible.text.some.source.material.was.unavailable')}</p><ul>` + gaps.map(gap => '<li>' + esc(gap) + '</li>').join('') + '</ul>' : '') + '</details>';
    }

    // Where "how this was written" goes: the run that wrote these words, when
    // the journal stored which one, else the list its kind of run is in. The
    // newest run is no stand-in, since one with nothing new writes nothing.
    function writtenByHref(run, listHref) {
      return typeof run === 'string' && run
        ? '/app/thinking/#runs/run/' + encodeURIComponent(run)
        : listHref;
    }

    // Today's account says only its hour. One still showing from another day
    // says which day too.
    function narrativeUpdatedAt(pulse) {
      const at = pulse.narrative_updated_at;
      const clock = window.JournalClock;
      return clock && clock.dayKey(at) === clock.today()
        ? window.JournalFormat.time(at)
        : window.JournalFormat.timestamp(at);
    }

    // The today side's written account. The tab is its heading, so it carries
    // none of its own.
    function renderNarrativeHtml(pulse) {
      if (pulse.narrative_content !== null && pulse.narrative_content !== undefined) {
        const updated = pulse.narrative_updated_at
          ? `<span>${window.JournalI18n.renderHtml('journal.window.home.narrative.updated.timestamp', [['updated_at', narrativeUpdatedAt(pulse)]])}</span>`
          : '';
        const runs = '/app/thinking/#runs/' + encodeURIComponent(pulse.today) + '/' + encodeURIComponent(pulse.narrative_source || 'pulse');
        return '<div class="pulse-narrative" id="pulse-narrative">'
          + '<div class="pulse-narrative-content" id="pulse-narrative-content">' + markdown(pulse.narrative_content || '') + '</div>'
          + '<div class="pulse-account-meta">' + updated
          + '<a class="pulse-tell-more" href="' + esc(writtenByHref(pulse.narrative_run, runs)) + `">${window.JournalI18n.renderHtml('journal.window.home.action.how.this.was.written')}</a>`
          + '</div>'
          + narrativeScope(pulse)
          + '</div>';
      }
      const empty = window.JournalI18n.render(Array.isArray(pulse.activities) && pulse.activities.length
        ? 'journal.window.home.today.summary.not.written.yet'
        : 'journal.window.home.today.nothing.written.yet');
      return '<div class="pulse-narrative" id="pulse-narrative">'
        + '<div class="pulse-narrative-empty">' + esc(empty) + '</div>'
        + '</div>';
    }

    function renderNarrative(pulse) {
      replaceAccountContent(accountPart('narrative'), renderNarrativeHtml(pulse));
    }

    function renderWeeklyReflectionHtml(pulse) {
      const reflection = pulse?.latest_weekly_reflection;
      if (!reflection || typeof reflection !== 'object') return '';
      if (reflection.state === 'week' && typeof reflection.url === 'string' && reflection.url) {
        let html = '<div class="pulse-reflection" data-home-surface="reflection">'
          + `<h2 class="pulse-section-header">${window.JournalI18n.renderHtml('journal.window.home.section.heading.your.week')}</h2>`
          + '<div class="pulse-reflection-title">' + esc(reflection.title || '') + '</div>';
        if (typeof reflection.memory === 'string' && reflection.memory) {
          // One day's line, so it says which day.
          if (typeof reflection.memory_day === 'string' && reflection.memory_day) {
            html += '<div class="pulse-reflection-day">' + esc(reflection.memory_day) + '</div>';
          }
          html += '<div class="pulse-reflection-memory">' + markdown(reflection.memory) + '</div>';
        }
        if (typeof reflection.empty === 'string' && reflection.empty) {
          html += '<div class="pulse-reflection-empty">' + esc(reflection.empty) + '</div>';
        }
        html += '<a class="pulse-reflection-link" href="' + esc(reflection.url) + `">${window.JournalI18n.renderHtml('journal.window.home.action.open.your.week')}</a>`
          + '</div>';
        return html;
      }
      if (typeof reflection.line === 'string' && reflection.line) {
        return '<div class="pulse-reflection" data-home-surface="reflection">'
          + '<div class="pulse-reflection-line">' + esc(reflection.line) + '</div>'
          + '</div>';
      }
      return '';
    }


    // The day's stats file measures time for the segments it managed to measure,
    // which is not the same set as the activity list. Every facet the list holds
    // gets a chip, and a facet with no measured time says so rather than being
    // left out of the row entirely. G1-101.
    // An activity written under two facets is collapsed onto one row that carries
    // every facet it touched in `facets` (readers.rs merge_faceted_activity).
    // Reading only `facet` credited the merge to whichever copy landed first and
    // dropped the others from the chips entirely (F-10).
    function activityFacets(activity) {
      const many = Array.isArray(activity.facets) ? activity.facets : [activity.facet];
      const names = [];
      many.forEach(function (value) {
        const facet = typeof value === 'string' ? value.trim() : '';
        if (facet && names.indexOf(facet) === -1) names.push(facet);
      });
      return names;
    }

    // 226 reads as "3h 46m"; under an hour stays "45m".
    function hoursAndMinutes(minutes) {
      const hours = Math.floor(minutes / 60);
      const rest = minutes % 60;
      if (!hours) return window.JournalI18n.render('journal.window.home.today.duration.minute.count', [['quantity', window.JournalI18n.cardinalQuantity(rest)], ['minutes', String(rest)]]);
      return rest
        ? window.JournalI18n.render('journal.window.home.today.duration.hour.and.minute.count', [
          ['quantity', window.JournalI18n.cardinalQuantity(hours)],
          ['minute_quantity', window.JournalI18n.cardinalQuantity(rest)], ['hours', String(hours)], ['minutes', String(rest)]
        ])
        : window.JournalI18n.render('journal.window.home.today.duration.hour.count', [['quantity', window.JournalI18n.cardinalQuantity(hours)], ['hours', String(hours)]]);
    }

    function facetChipRows(pulse, activities) {
      const measuredFacets = isPlainObject(pulse.facet_data) ? pulse.facet_data : {};
      const facetMarks = isPlainObject(pulse.facets) ? pulse.facets : {};
      const names = Object.keys(measuredFacets);
      activities.forEach(function (activity) {
        activityFacets(activity).forEach(function (facet) {
          if (names.indexOf(facet) === -1) names.push(facet);
        });
      });
      return names.map(function (name) {
        const data = measuredFacets[name];
        const meta = isPlainObject(facetMarks[name]) ? facetMarks[name] : null;
        const minutes = isPlainObject(data) ? (parseInt(data.minutes || 0, 10) || 0) : 0;
        // No `count` here on purpose: facet_data counts the whole day, and the
        // label beside these chips counts the window the card shows.
        return {
          name: name,
          title: meta && meta.title ? meta.title : name,
          meta: meta,
          text: isPlainObject(data) ? hoursAndMinutes(minutes) : window.JournalI18n.render('journal.window.home.text.no.time.measured'),
        };
      });
    }

    // "25 activities", or "6 of 25 activities" while the rest are a click away.
    function activityCountLabel(shown, total) {
      return shown === total
        ? window.JournalI18n.render('journal.window.home.today.activity.count', [['quantity', window.JournalI18n.cardinalQuantity(total)], ['activity_count', String(total)]])
        : window.JournalI18n.render('journal.window.home.today.activity.preview.count', [['quantity', window.JournalI18n.cardinalQuantity(total)], ['preview_count', String(shown)], ['activity_count', String(total)]]);
    }

    function renderTodayHtml(pulse) {
      const activities = Array.isArray(pulse.activities) ? pulse.activities : [];
      const facetMarks = isPlainObject(pulse.facets) ? pulse.facets : {};
      const enabledFacets = Object.keys(facetMarks).filter(function (name) {
        const f = facetMarks[name];
        return isPlainObject(f) && !f.muted;
      }).length;
      const showRowMarks = enabledFacets > 1;
      const day = accountTime && pulse.now?.slice(0, 16) === accountTime ? pulse.today : '';
      const allActivities = '<a class="pulse-today-link" href="/app/activities/' + esc(day)
        + `" data-copy-key="home-today-link">${window.JournalI18n.renderHtml('journal.window.home.action.all.of.todays.activities')}</a>`;
      const todayExpNote = '<div class="pulse-today-exp-note">'
        + '<span>' + window.JournalI18n.renderHtml('journal.window.home.today.experiences.note') + '</span>'
        + '<a class="pulse-today-exp-link" href="/app/experiences/">'
        + window.JournalI18n.renderHtml('journal.window.home.action.open.experiences')
        + '</a></div>';
      // The story above already says what there is so far.
      if (!activities.length) {
        return '<div class="pulse-today" id="pulse-today">' + todayExpNote + '</div>';
      }
      let html = '<div class="pulse-today" id="pulse-today">';
      if (activities.length) {
        // The header counted all of them, the list showed six, and the chips
        // measured a third population. Each number now says what it counts, and
        // the rest of the list is one click away instead of gone. G1-101.
        const shown = todayActivitiesExpanded ? activities : activities.slice(0, ACTIVITY_PREVIEW);
        const label = activityCountLabel(shown.length, activities.length);
        const showAll = shown.length === activities.length
          ? ''
          : `<button type="button" class="pulse-activities-more" data-activities-show-all>${window.JournalI18n.renderHtml('journal.window.home.button.label.show.all')}</button>`;
        html += '<div class="pulse-activities-label"><span class="pulse-activities-heading">' + esc(label) + '</span>' + showAll + '</div><div class="pulse-activities">';
        shown.forEach(function (activity) {
          const description = activity.description || activity.activity || '';
          // Two capture streams can record one stretch as two activities. Both
          // stay on the list, and the server names the source of each only when
          // another stream ran alongside it in the same facet.
          const source = typeof activity.source_label === 'string' ? activity.source_label.trim() : '';
          const day = activity.day || pulse.today || pulse.day || '';
          const facet = activity.facet || (Array.isArray(activity.facets) ? activity.facets[0] : '') || '';
          const id = activity.id || '';
          const href = '/app/activities/' + esc(day)
            + '?facet=' + esc(encodeURIComponent(facet))
            + '#' + esc(encodeURIComponent(facet)) + '/' + esc(encodeURIComponent(id));
          const mark = showRowMarks && window.ConveyFacetMark && isPlainObject(facetMarks[facet])
            ? window.ConveyFacetMark.html(facetMarks[facet], 'sm')
            : '';
          html += '<a class="pulse-activity" href="' + href + '">'
            + '<span class="pulse-activity-time">' + esc(activity.display_time ? window.JournalFormat.time(activity.display_time) : '') + '</span>'
            + mark
            + '<span class="pulse-activity-text">' + renderInlineBackticks(description)
            + (source ? '<span class="pulse-activity-source">' + esc(source) + '</span>' : '')
            + '</span>'
            + '</a>';
        });
        html += '</div>';
      }
      const facetChips = facetChipRows(pulse, activities);
      if (facetChips.length) {
        // Both halves of "N of M" have to count the same population. The
        // facet_data counts are whole-day and cover every facet, while
        // `activities` holds one row per activity, so summing the
        // counts against it printed a numerator larger than its denominator.
        // Count the shown activities that land in a measured facet instead.
        // G1-101.
        const measuredFacets = isPlainObject(pulse.facet_data) ? pulse.facet_data : {};
        const measured = activities.filter(function (activity) {
          return activityFacets(activity).some(function (facet) {
            return isPlainObject(measuredFacets[facet]);
          });
        }).length;
        // Only a partial measure needs its count: "5 of 5" says nothing.
        const chipLabel = activities.length && measured < activities.length
          ? window.JournalI18n.render('journal.window.home.today.facets.measured.count', [['quantity', window.JournalI18n.cardinalQuantity(activities.length)], ['measured_count', String(measured)], ['activity_count', String(activities.length)]])
          : window.JournalI18n.render('journal.window.home.window.explanation.time.in.each.facet');
        html += '<div class="pulse-activities-label">' + esc(chipLabel) + '</div><div class="pulse-facet-dist">';
        facetChips.forEach(function (chip) {
          const mark = window.ConveyFacetMark && chip.meta ? window.ConveyFacetMark.html(chip.meta, 'sm') : '';
          html += '<span class="pulse-facet-chip">' + mark + esc(chip.title) + ' · ' + esc(chip.text) + '</span>';
        });
        html += '</div>';
      }
      html += allActivities;
      html += todayExpNote;
      html += '</div>';
      return html;
    }

    function renderToday(pulse) {
      replaceAccountContent(accountPart('activities'), renderTodayHtml(pulse));
    }

    function ensureFocusable(el) {
      if (!el || typeof el.focus !== 'function') return null;
      const tag = el.tagName;
      const native = tag === 'A' || tag === 'BUTTON' || tag === 'INPUT' || tag === 'SELECT' || tag === 'TEXTAREA' || tag === 'SUMMARY';
      if (!native && !el.hasAttribute?.('tabindex')) {
        el.setAttribute?.('tabindex', '-1');
      }
      return el;
    }

    function revealForKeyboard(el) {
      if (!el || typeof el.getBoundingClientRect !== 'function' || typeof el.scrollIntoView !== 'function') return;
      const vh = window.innerHeight || 0;
      if (!(vh > 0)) return;
      const rect = el.getBoundingClientRect();
      if (!rect || !rect.height) return;
      const rootStyle = typeof window.getComputedStyle === 'function' && document.documentElement
        ? window.getComputedStyle(document.documentElement)
        : null;
      const padTop = parseFloat(rootStyle?.scrollPaddingTop) || 0;
      const padBottom = parseFloat(rootStyle?.scrollPaddingBottom) || 0;
      const topEdge = padTop + 4;
      const bottomEdge = vh - padBottom - 4;
      if (bottomEdge > topEdge && rect.top >= topEdge && rect.bottom <= bottomEdge) return;
      el.scrollIntoView({ block: rect.top < topEdge ? 'center' : 'nearest' });
    }

    function focusExpandedActivities(container, keyboard) {
      const panel = selectedSide ? document.getElementById('pulse-account-panel-' + selectedSide) : null;
      const target = container?.querySelector?.('.pulse-activity')
        || container?.querySelector?.('.pulse-today-link')
        || container?.querySelector?.('a[href]')
        || ensureFocusable(panel);
      if (!target || typeof target.focus !== 'function') return;
      target.focus({ preventScroll: true });
      if (keyboard || Boolean(target.matches?.(':focus-visible'))) {
        revealForKeyboard(target);
      }
    }

    function captureAccountFocus(container) {
      const active = document.activeElement;
      if (!container || container.hidden || closest(container, '[data-account-panel]')?.hidden) return null;
      if (!active || typeof container.contains !== 'function' || !container.contains(active)) return null;
      const host = container.hasAttribute?.('data-yesterday-activities-host')
        ? container
        : container.querySelector?.('[data-yesterday-activities-host]');
      const inActivitiesHost = Boolean(host && typeof host.contains === 'function' && host.contains(active));
      if (active.tagName === 'A') {
        return { kind: 'link', href: active.getAttribute('href'), inActivitiesHost };
      }
      if (active.hasAttribute?.('data-activities-show-all')) {
        return { kind: 'selector', selector: '[data-activities-show-all]', inActivitiesHost };
      }
      if (active.hasAttribute?.('data-yesterday-activities-show-all')) {
        return { kind: 'selector', selector: '[data-yesterday-activities-show-all]', inActivitiesHost };
      }
      if (active.tagName === 'SUMMARY' && closest(active, '.pulse-narrative-meta')) {
        return { kind: 'narrative-summary', inActivitiesHost };
      }
      if (active.classList?.contains?.('surface-state-retry')) {
        return { kind: 'selector', selector: '.surface-state-retry', inActivitiesHost };
      }
      return { kind: 'other', inActivitiesHost };
    }

    function restoreAccountFocus(container, saved) {
      if (!saved || !container) return;
      let next = null;
      if (saved.kind === 'link' && saved.href) {
        next = Array.from(container.querySelectorAll('a'))
          .find(link => link.getAttribute('href') === saved.href) || null;
      } else if (saved.kind === 'selector') {
        next = container.querySelector?.(saved.selector) || null;
      } else if (saved.kind === 'narrative-summary') {
        next = container.querySelector?.('.pulse-narrative-meta')?.querySelector?.('summary') || null;
      }
      if (!next) {
        let heading = null;
        if (container.hasAttribute?.('data-yesterday-activities-host') || saved.inActivitiesHost) {
          const host = container.hasAttribute?.('data-yesterday-activities-host')
            ? container
            : container.querySelector?.('[data-yesterday-activities-host]');
          if (host && !host.hidden) heading = host.querySelector?.('.pulse-yesterday-subhead') || null;
        } else if (container.getAttribute?.('data-account-part') === 'activities' && !container.hidden) {
          heading = container.querySelector?.('.pulse-activities-heading') || null;
        }
        const panel = selectedSide ? document.getElementById('pulse-account-panel-' + selectedSide) : null;
        next = ensureFocusable(heading || panel);
      }
      next?.focus({ preventScroll: true });
    }

    // Replace part of the account card in place. Focus that was inside it goes
    // back to the same control, or to the section heading or active day panel,
    // rather than out to the day tabs or page. Says whether it drew: the same
    // content again is left as it is.
    function replaceAccountContent(container, html, options) {
      if (!container) return false;
      const hasHidden = typeof options?.hidden === 'boolean';
      if (drawnParts.get(container) === html && (!hasHidden || container.hidden === options.hidden)) return false;
      drawnParts.set(container, html);
      const restore = options?.restoreFocus !== false;
      const saved = restore ? captureAccountFocus(container) : null;
      container.innerHTML = html;
      if (hasHidden) container.hidden = options.hidden;
      nameParts();
      place?.check();
      if (saved) restoreAccountFocus(container, saved);
      return true;
    }

    // The day the shown side covers: yesterday's side the briefing's analysis
    // day, today's side today, each from the payload its content came from.
    function accountDayText(side, pulse) {
      const day = side === 'yesterday'
        ? (briefingData?.analysis_day || pulse?.briefing_analysis_day)
        : pulse?.today;
      if (!day) return '';
      return window.JournalFormat ? window.JournalFormat.dayFull(day) : String(day);
    }

    // The journal clock's zone note sits beside the date, so an owner on a
    // device in another zone sees it whichever side is shown.
    function placeAccountZoneNote() {
      const day = document.querySelector('[data-account-day]');
      if (day && window.JournalClock) window.JournalClock.placeNote(day, { inside: true });
    }

    function updateAccountDay() {
      const text = document.querySelector('[data-account-day-text]');
      if (text) text.textContent = accountDayText(selectedSide, lastPulse);
      placeAccountZoneNote();
    }

    function renderTodaySideHtml(pulse) {
      return '<div data-account-part="narrative">' + renderNarrativeHtml(pulse) + '</div>'
        + '<div data-account-part="activities">' + renderTodayHtml(pulse) + '</div>';
    }

    function renderAccountHtml(pulse) {
      const tab = side => '<button type="button" role="tab" class="pulse-account-tab"'
        + ' id="pulse-account-tab-' + side + '" aria-controls="pulse-account-panel-' + side + '"'
        + ' aria-selected="' + (selectedSide === side) + '" tabindex="' + (selectedSide === side ? '0' : '-1') + '"'
        + ' data-account-tab="' + side + '">' + window.JournalI18n.renderHtml(side === 'today'
          ? 'journal.window.home.account.tab.today' : 'journal.window.home.account.tab.yesterday') + '</button>';
      const panel = (side, inner) => '<div class="pulse-account-panel" role="tabpanel"'
        + ' id="pulse-account-panel-' + side + '" aria-labelledby="pulse-account-tab-' + side + '"'
        + ' data-account-panel="' + side + '"' + (selectedSide === side ? '' : ' hidden') + '>' + inner + '</div>';
      return '<section class="pulse-account" id="pulse-account" data-home-surface="account">'
        + '<div class="pulse-account-head">'
        + `<div class="pulse-account-tabs" role="tablist" aria-label="${window.JournalI18n.renderHtml('journal.window.home.accessible.name.which.day')}">` + ACCOUNT_SIDES.map(tab).join('') + '</div>'
        + '<span class="pulse-account-day" data-account-day><span data-account-day-text>' + esc(accountDayText(selectedSide, pulse)) + '</span></span>'
        + '</div>'
        + panel('today', renderTodaySideHtml(pulse))
        + panel('yesterday', renderYesterdaySideHtml(briefingData, pulse))
        + '</section>';
    }

    function selectAccountSide(side, moveFocus) {
      if (ACCOUNT_SIDES.indexOf(side) === -1 || !surface) return;
      selectedSide = side;
      surface.querySelectorAll('[data-account-tab]').forEach(tab => {
        const on = tab.dataset.accountTab === side;
        tab.setAttribute('aria-selected', String(on));
        tab.setAttribute('tabindex', on ? '0' : '-1');
      });
      surface.querySelectorAll('[data-account-panel]').forEach(panel => {
        if (panel.dataset.accountPanel === side) panel.removeAttribute('hidden');
        else panel.setAttribute('hidden', '');
      });
      updateAccountDay();
      if (side === 'yesterday') syncYesterdayActivities();
      if (moveFocus) document.getElementById('pulse-account-tab-' + side)?.focus();
    }

    // Every date on this dashboard is one shape, and the shape is the shared
    // ladder's: JournalFormat.day for a day, JournalFormat.time for a stamp
    // inside today. The connections shelf used to spell its own lowercase
    // 'sep 5' beside the activity list's 'Sep 6, 3:38 PM'. G1-105.
    // `JournalFormat.day` capitalises its relative tokens ("Yesterday",
    // "Wednesday") because it usually opens a line or a cell. Only the three
    // deictic words go lowercase mid-sentence; a weekday is a proper noun and
    // keeps its capital, as does an absolute day ("Thu Sep 3").
    const RELATIVE_DAY_WORDS = new Set([
      window.JournalI18n.render('journal.window.date.today'),
      window.JournalI18n.render('journal.window.date.yesterday'),
      window.JournalI18n.render('journal.window.date.tomorrow')
    ].map(word => word.toLocaleLowerCase(window.JournalI18n.formatLocale)));

    function formatConnectionDay(day) {
      const asOf = accountTime && lastPulse?.now?.slice(0, 16) === accountTime
        ? new Date(accountTime)
        : undefined;
      return window.JournalFormat.day(day, asOf);
    }

    function midSentenceDay(day) {
      const text = String(day === null || day === undefined ? '' : day);
      const lower = text.toLocaleLowerCase(window.JournalI18n.formatLocale);
      return RELATIVE_DAY_WORDS.has(lower) ? lower : text;
    }

    function connectionEntityHref(entityId) {
      return '/app/entities#' + String(entityId || '');
    }

    function connectionKindChipsHtml(neighbor, connections) {
      const kindWords = isPlainObject(connections.kind_words) ? connections.kind_words : {};
      const attendanceKinds = new Set(Array.isArray(connections.attendance_kinds) ? connections.attendance_kinds : []);
      const kinds = Array.isArray(neighbor.kinds) ? neighbor.kinds : [];
      const chips = kinds
        .filter(function (item) {
          return isPlainObject(item)
            && typeof item.kind === 'string'
            && !attendanceKinds.has(item.kind)
            && typeof kindWords[item.kind] === 'string';
        })
        .slice(0, 2)
        .map(function (item) {
          const label = kindWords[item.kind];
          return '<span class="pulse-connections-chip">' + esc(label) + '</span>';
        });
      if (!chips.length) return '';
      return '<span class="pulse-connections-chip-list">' + chips.join('') + '</span>';
    }

    const lastMentionedOn = neighbor => connectionDays.of.get(neighbor.entity_id) || '';

    // A bare four-digit count reads as authoritative without saying what it
    // covers. The count carries its unit and a thousands separator. Beside it is
    // the day the connection's own page gives, once that is known. G1-102.
    function connectionRowMeta(neighbor) {
      const count = Number(neighbor.count || 0);
      const moments = window.JournalI18n.render('journal.window.home.connections.moments.count', [['quantity', window.JournalI18n.cardinalQuantity(count)], ['count', count.toLocaleString(window.JournalI18n.formatLocale)]]);
      const day = lastMentionedOn(neighbor);
      return day
        ? moments + ' · ' + window.JournalI18n.render('journal.window.entities.list.last.mentioned.short.day', [['day', midSentenceDay(formatConnectionDay(day))]])
        : moments;
    }

    // The connections with a row of their own: the ones the journal knows by
    // more than a mention, and the ones it only saw mentioned.
    function connectionRows(connections) {
      const neighbors = connections.neighbors.filter(isPlainObject);
      const mentionOnly = neighbor => Array.isArray(neighbor.kinds) && neighbor.kinds.length > 0 && neighbor.kinds.every(item => item.kind === 'mentioned');
      return {
        relationship: neighbors
          .filter(function (neighbor) { return neighbor.evidence_class !== 'attendance' && neighbor.evidence_class !== 'scheduled' && !mentionOnly(neighbor); })
          .slice(0, 6),
        mention: neighbors.filter(mentionOnly).slice(0, 6),
      };
    }

    // Newest first. One with no day known keeps its place after those.
    function newestMentionFirst(rows) {
      return rows.slice().sort((left, right) => Number(lastMentionedOn(right)) - Number(lastMentionedOn(left)));
    }

    // Finding the days takes the journal a while, so they are read apart from
    // pulse, after the card is drawn: once for these connections on this day,
    // whatever came of it. Until they arrive, and if they never do, the card
    // says the counts.
    function syncConnectionDays(pulse) {
      const today = String(pulse?.today || '');
      if (connectionDays.today !== today) connectionDays = { today, of: new Map() };
      const connections = pulse?.connections;
      if (connections?.state !== 'ok' || !Array.isArray(connections.neighbors)) return;
      const rows = connectionRows(connections);
      const ids = rows.relationship.concat(rows.mention).map(neighbor => neighbor.entity_id)
        .filter(id => typeof id === 'string' && id).sort();
      const asked = JSON.stringify([today, ids]);
      if (!ids.length || asked === connectionDaysAsked || typeof ctx?.read !== 'function') return;
      connectionDaysAsked = asked;
      const url = '/app/entities/api/journal/last-mentioned?' + ids.map(id => 'entity=' + encodeURIComponent(id)).join('&');
      ctx.read(url, { noAuthRedirect: true, fresh: true })
        .then(function (data) {
          if (asked !== connectionDaysAsked) return;
          if (!isPlainObject(data?.days)) throw new Error('invalid last mentioned payload');
          connectionDays.of = new Map(ids
            .map(id => [id, data.days[id]])
            .filter(([, day]) => /^\d{8}$/.test(day) && day <= today));
          renderPair(lastPulse);
        })
        .catch(function (error) {
          if (asked === connectionDaysAsked) logError(error, 'home: syncConnectionDays failed');
        });
    }

    // The evidence line repeated the name back under itself on every row but one,
    // and the one row where it differed read like a truncation bug. G1-27.
    function connectionEvidenceHtml(neighbor, name) {
      const label = typeof neighbor.latest_label === 'string' ? neighbor.latest_label.trim() : '';
      if (!label || label.toLowerCase() === String(name || '').trim().toLowerCase()) return '';
      if (neighbor.latest_kind !== 'mentioned') return '';
      return `<span class="pulse-connections-evidence">${window.JournalI18n.renderHtml('journal.window.home.connections.evidence.transcription', [['label', label]])}</span>`;
    }

    function connectionRowHtml(neighbor, connections) {
      const entityId = typeof neighbor.entity_id === 'string' ? neighbor.entity_id : '';
      const name = typeof neighbor.name === 'string' && neighbor.name ? neighbor.name : entityId;
      if (!entityId || !name) return '';
      return '<div class="pulse-connections-row">'
        + '<a class="pulse-connections-name" href="' + esc(connectionEntityHref(entityId)) + '">' + esc(name) + '</a>'
        + connectionKindChipsHtml(neighbor, connections)
        + '<span class="pulse-connections-meta">' + esc(connectionRowMeta(neighbor)) + '</span>'
        + connectionEvidenceHtml(neighbor, name)
        + '</div>';
    }

    function connectionAttendanceItemHtml(neighbor) {
      const entityId = typeof neighbor.entity_id === 'string' ? neighbor.entity_id : '';
      const name = typeof neighbor.name === 'string' && neighbor.name ? neighbor.name : entityId;
      if (!entityId || !name) return '';
      const count = Number(neighbor.count || 0);
      const eventCount = window.JournalI18n.render('journal.window.home.connections.events.count', [['quantity', window.JournalI18n.cardinalQuantity(count)], ['count', String(count)]]);
      return '<a href="' + esc(connectionEntityHref(entityId)) + '">' + esc(name) + '</a>'
        + ' <span class="pulse-connections-cluster-count">' + esc(eventCount) + '</span>';
    }

    function connectionCalendarItemHtml(neighbor) {
      const entityId = typeof neighbor.entity_id === 'string' ? neighbor.entity_id : '';
      const name = typeof neighbor.name === 'string' && neighbor.name ? neighbor.name : entityId;
      if (!entityId || !name) return '';
      return '<a href="' + esc(connectionEntityHref(entityId)) + '">' + esc(name) + '</a>';
    }

    function renderConnectionsHtml(pulse) {
      const connections = isPlainObject(pulse?.connections) ? pulse.connections : null;
      if (!connections || typeof connections.state !== 'string') return '';
      // Nothing yet is no card at all: sections appear as material arrives.
      if (connections.state === 'empty') return '';
      if (connections.state === 'unnamed') {
        // Every neighbor the index had was an unnamed voice cluster. Say that,
        // and point at the one place it can be fixed. X-02.
        return '<div class="pulse-empty-state" data-home-surface="connections">'
          + `<h2 class="pulse-section-header">${window.JournalI18n.renderHtml('journal.window.home.section.heading.connections')}</h2>`
          + `<div class="pulse-empty-message">${window.JournalI18n.renderHtml('journal.window.home.visible.text.no.named.connections.yet')} `
          + `<a href="/app/speakers/">${window.JournalI18n.renderHtml('journal.window.home.link.label.name.voices.in.speakers')}</a></div>`
          + '</div>';
      }
      if (connections.state === 'unavailable') {
        return '<div class="pulse-empty-state" data-home-surface="connections">'
          + `<h2 class="pulse-section-header">${window.JournalI18n.renderHtml('journal.window.home.section.heading.connections')}</h2>`
          + `<div class="pulse-empty-message">${window.JournalI18n.renderHtml('journal.window.home.visible.text.connections.are.unavailable.right.now')} `
          + `<a href="/app/health/">${window.JournalI18n.renderHtml('journal.window.home.link.label.check.journal.status')}</a></div>`
          + '</div>';
      }
      if (connections.state !== 'ok' || !Array.isArray(connections.neighbors)) return '';

      const neighbors = connections.neighbors.filter(isPlainObject);
      const rows = connectionRows(connections);
      const mentionRows = newestMentionFirst(rows.mention);
      const relationshipRows = newestMentionFirst(rows.relationship);
      const attendanceRows = neighbors
        .filter(function (neighbor) { return neighbor.evidence_class === 'attendance'; })
        .slice(0, 8);
      const calendarRows = neighbors
        .filter(function (neighbor) { return neighbor.evidence_class === 'scheduled'; })
        .slice(0, 8);
      const relationshipItems = relationshipRows.map(function (neighbor) {
        return connectionRowHtml(neighbor, connections);
      }).filter(Boolean);
      const attendanceItems = attendanceRows.map(connectionAttendanceItemHtml).filter(Boolean);
      const calendarItems = calendarRows.map(connectionCalendarItemHtml).filter(Boolean);
      let html = '<div class="pulse-connections" data-home-surface="connections">'
        + `<h2 class="pulse-section-header">${window.JournalI18n.renderHtml('journal.window.home.section.heading.connections')}</h2>`;

      if (relationshipItems.length) {
        // The shelf label only tells the owner anything when a second shelf is
        // there to tell it apart from. Alone it is the card heading again. G1-28.
        const shelfLabel = attendanceItems.length || calendarItems.length
          ? `<div class="pulse-connections-shelf-label">${window.JournalI18n.renderHtml('journal.window.home.visible.text.connections.found.in.your.journal')}</div>`
          : '';
        html += '<div class="pulse-connections-shelf" data-shelf="journal">'
          + shelfLabel
          + '<div class="pulse-connections-list" data-place-list="journal">'
          + relationshipItems.join('')
          + '</div></div>';
      } else if (!attendanceItems.length && !calendarItems.length && !mentionRows.length) {
        // Nothing to show is one line, not four blocks. The shelves below state
        // their own kind, so the note only earns its space when it is the only
        // thing the section has to say. G1-107, X-04.
        html += `<div class="pulse-connections-note">${window.JournalI18n.renderHtml('journal.window.home.visible.text.no.direct.connections.yet')}</div>`;
      }

      if (attendanceItems.length) {
        html += '<div class="pulse-connections-shelf" data-shelf="attendance">'
          + `<div class="pulse-connections-shelf-label">${window.JournalI18n.renderHtml('journal.window.home.visible.text.often.around.events.only')}</div>`
          + '<div class="pulse-connections-cluster" data-place-list="attendance">' + attendanceItems.join(' · ') + '</div>'
          + '</div>';
      }

      if (calendarItems.length) {
        html += '<div class="pulse-connections-shelf" data-shelf="calendar">'
          + `<div class="pulse-connections-shelf-label">${window.JournalI18n.renderHtml('journal.window.home.visible.text.on.your.calendar.only')}</div>`
          + '<div class="pulse-connections-cluster" data-place-list="calendar">' + calendarItems.join(' · ') + '</div>'
          + '</div>';
      }

      if (mentionRows.length) {
        // The summary says how many rows the disclosure holds, so it stays useful
        // as the only shelf on the card rather than restating the section. G1-28.
        const mentionSummary = window.JournalI18n.render('journal.window.home.connections.mentions.count', [['quantity', window.JournalI18n.cardinalQuantity(mentionRows.length)], ['count', String(mentionRows.length)]]);
        html += '<details class="pulse-connections-shelf" data-mentions-shelf><summary>' + esc(mentionSummary) + '</summary><div class="pulse-connections-list" data-place-list="mentions">'
          + mentionRows.map(neighbor => connectionRowHtml(neighbor, connections)).join('') + '</div></details>';
      }
      const rendered = relationshipItems.length + attendanceItems.length + calendarItems.length + mentionRows.length;
      const moreLink = Number(connections.total || 0) > rendered
        ? `<a class="pulse-connections-more" href="/app/entities">${window.JournalI18n.renderHtml('journal.window.home.link.label.all.connections')}</a>`
        : '';
      if (moreLink) {
        html += '<div class="pulse-connections-footer">' + moreLink + '</div>';
      }
      return html + '</div>';
    }

    // Connections and your week stand side by side under the account.
    function renderPairHtml(pulse) {
      const parts = [renderConnectionsHtml(pulse), renderWeeklyReflectionHtml(pulse)].filter(Boolean);
      if (!parts.length) return '';
      return '<div class="pulse-pair' + (parts.length === 2 ? ' pulse-pair--two' : '') + '" data-home-surface="pair">'
        + parts.join('') + '</div>';
    }

    // The welcome page has no pair: a live refresh must not add one to it.
    function renderPair(pulse) {
      if (lastPulse?.home_state === 'welcome') return;
      syncConnectionDays(pulse);
      const pair = () => surface?.querySelector?.('[data-home-surface="pair"]');
      const focused = document.activeElement;
      const held = focused && pair()?.contains?.(focused) ? focused : null;
      const alike = () => Array.from(pair()?.querySelectorAll?.(held.tagName) || [])
        .filter(item => item.getAttribute('href') === held.getAttribute('href'));
      const at = held ? alike().indexOf(held) : -1;
      replaceHomeSurface('pair', renderPairHtml(pulse), predecessors('pair'));
      // Drawn again, focus stays on the link it was on, wherever that is now.
      if (at >= 0 && !held.isConnected) alike()[at]?.focus?.({ preventScroll: true });
    }

    function normalizeBriefingFromPulse(pulse) {
      return normalizeBriefing({
        exists: pulse.briefing_exists,
        phase: pulse.briefing_phase,
        saved_lane: pulse.briefing_saved_lane,
        analysis_day: pulse.briefing_analysis_day,
        meta: pulse.briefing_meta,
        sections: pulse.briefing_sections,
        body: pulse.briefing_body,
        experiences: pulse.briefing_experiences,
        waiting_speech: pulse.briefing_waiting_speech,
        run: pulse.briefing_run
      });
    }

    function normalizeBriefing(data) {
      return {
        exists: Boolean(data.exists),
        phase: data.phase || 'eod',
        saved_lane: data.saved_lane ?? null,
        analysis_day: typeof data.analysis_day === 'string' ? data.analysis_day : null,
        meta: isPlainObject(data.meta) ? data.meta : null,
        sections: isPlainObject(data.sections) ? data.sections : {},
        body: Array.isArray(data.body) ? data.body.filter(isPlainObject) : [],
        experiences: Array.isArray(data.experiences) ? data.experiences.filter(isPlainObject) : [],
        waiting_speech: isPlainObject(data.waiting_speech) ? data.waiting_speech : null,
        run: typeof data.run === 'string' ? data.run : null
      };
    }

    // The briefing's stamp is the journal's own wall time with no offset. Show
    // its hour and minute as written: parsing it as an instant would shift it
    // by the browser's zone.
    function clockLabel(hhmm) {
      const match = /^(\d{2}):(\d{2})$/.exec(String(hhmm || ''));
      if (!match || Number(match[1]) > 23 || Number(match[2]) > 59) return '';
      return new Date(2000, 0, 1, Number(match[1]), Number(match[2]))
        .toLocaleString(window.JournalI18n.formatLocale, { hour: 'numeric', minute: '2-digit' });
    }

    function writtenAtTime(generated) {
      const match = /T(\d{2}:\d{2})/.exec(String(generated || ''));
      return match ? clockLabel(match[1]) : '';
    }

    // Before the nightly run has had its first chance, say when the first
    // account is due rather than calling it late or missing.
    const BRIEFING_NOT_YET = Object.assign(Object.create(null), {
      awaiting_engine: window.JournalI18n.render('journal.window.home.window.explanation.yesterday.shows.here.once.you.choose'),
      first_night: window.JournalI18n.render('journal.window.home.window.explanation.your.first.day.shows.here.by'),
      first_night_empty: window.JournalI18n.render('journal.window.home.window.explanation.yesterday.shows.here.the.morning.after')
    });

    const BRIEFING_AWAITING_ENGINE_LANES = Object.assign(Object.create(null), {
      byo: window.JournalI18n.render('journal.window.home.window.explanation.yesterday.shows.here.once.your.own'),
      spp: window.JournalI18n.render('journal.window.home.window.explanation.yesterday.shows.here.once.confidential.processing'),
      local: window.JournalI18n.render('journal.window.home.window.explanation.yesterday.shows.here.once.local.thinking')
    });

    function briefingRunHref(data, pulseContext) {
      return '/app/thinking/#runs/' + encodeURIComponent(data?.analysis_day || pulseContext?.briefing_analysis_day || '') + '/morning_briefing';
    }

    // The yesterday side never renders empty. Silence is the worst failure mode.
    function briefingPlaceholderHtml(data, pulseContext) {
      if (data.exists) return '';
      // Nothing the owner did yesterday, so no briefing is coming. The body
      // lines stand alone; with none, say only that.
      if (data.phase === 'none_owed') {
        if ((Array.isArray(data.body) && data.body.length) || (Array.isArray(data.experiences) && data.experiences.length)) return '';
        return `<div class="pulse-briefing-placeholder">${window.JournalI18n.renderHtml('journal.window.home.visible.text.nothing.from.yesterday.to.write.up')}</div>`;
      }
      const run = esc(briefingRunHref(data, pulseContext));
      if (data.phase === 'awaiting_engine') {
        const text = BRIEFING_AWAITING_ENGINE_LANES[data.saved_lane] || BRIEFING_NOT_YET.awaiting_engine;
        return '<div class="pulse-briefing-placeholder">' + esc(text) + '</div>';
      }
      const notYet = BRIEFING_NOT_YET[data.phase];
      if (notYet) return '<div class="pulse-briefing-placeholder">' + esc(notYet) + '</div>';
      if (data.phase === 'pending') {
        const lateness = pulseContext?.briefing_lateness || {};
        if (lateness.late) {
          return '<div class="pulse-briefing-placeholder">'
            + window.JournalI18n.renderHtml('journal.window.home.briefing.expected.time') + ' ' + window.JournalI18n.renderHtml('journal.window.home.briefing.late.hour.count', [
              ['quantity', window.JournalI18n.cardinalQuantity(Number(lateness.late_hours || 0))],
              ['hours', String(lateness.late_hours || 0)]
            ])
            + '<a class="pulse-briefing-status-link" href="' + run + `">${window.JournalI18n.renderHtml('journal.window.home.action.check.status')}</a>`
            + '</div>';
        }
        return `<div class="pulse-briefing-placeholder">${window.JournalI18n.renderHtml('journal.window.home.visible.text.yesterday.is.being.written.up')}</div>`;
      }
      // Missing, and any hour with no account that no not-yet state explains.
      return '<div class="pulse-briefing-placeholder">'
        + window.JournalI18n.renderHtml('journal.window.home.night.briefing.not.written') + ' '
        + '<a class="pulse-briefing-status-link" href="' + run + `">${window.JournalI18n.renderHtml('journal.window.home.action.see.the.run')}</a>`
        + '</div>';
    }

    // A time on the journal's clock, "HH:MM", said the way this page says every
    // time, and on which date when it isn't the day's.
    function bodyMoment(at) {
      if (!isPlainObject(at)) return '';
      const time = clockLabel(at.time);
      if (!time) return '';
      const date = /^(\d{4})(\d{2})(\d{2})$/.exec(String(at.date || ''));
      if (!date) return time;
      const day = window.JournalI18n.dateInSentence(new Date(Number(date[1]), Number(date[2]) - 1, Number(date[3]))
        .toLocaleString(window.JournalI18n.formatLocale, { month: 'short', day: 'numeric' }));
      return window.JournalI18n.render('journal.window.home.body.time.with.day', [['time', String(time)], ['day', String(day)]]);
    }

    function listed(names) {
      if (names.length < 2) return names.join('');
      return window.JournalI18n.render('journal.window.shared.list.and', [['leading', window.JournalI18n.list(names.slice(0,-1))], ['last', String(names[names.length - 1])]]);
    }

    // One workout, night or session, in plain words: what, when, how far, and
    // what recorded it. Never an assessment.
    function bodyLineText(line) {
      const start = bodyMoment(line.start);
      const end = bodyMoment(line.end);
      const clock = start && end ? 'range' : start ? 'start' : 'untimed';
      const distance = typeof line.distance === 'string' ? line.distance : '';
      const from = Array.isArray(line.from)
        ? line.from.filter((name) => typeof name === 'string' && name) : [];
      const source = line.logged ? 'logged' : from.length ? 'recorded' : 'no-source';
      const arrangement = [clock, distance ? 'distance' : 'no-distance', source,
        line.part_removed ? 'part-removed' : 'intact'].join('-');
      return window.JournalI18n.render('journal.window.home.body.activity.line', [
        ['arrangement', arrangement], ['activity', String(line.name || '')],
        ['started_at', start], ['ended_at', end],
        ['distance', distance], ['source_names', listed(from)]
      ]);
    }

    // The day's workouts, sleep and mindfulness, one plain line each, composed
    // when read. They sit apart from the briefing, which never wrote them.
    function bodyLinesHtml(lines) {
      if (!Array.isArray(lines) || !lines.length) return '';
      return `<div class="pulse-activities-label">${window.JournalI18n.renderHtml('journal.window.home.visible.text.from.your.devices.and.apps')}</div>`
        + '<div class="pulse-briefing-body"><ul>'
        + lines.map((line) => '<li>' + esc(bodyLineText(line)) + '</li>').join('')
        + '</ul></div>';
    }

    function formatExperienceTimeRange(startedAt, endedAt) {
      const start = writtenAtTime(startedAt);
      const end = writtenAtTime(endedAt);
      return window.JournalFormat.clockSpan(start, end);
    }

    function renderYesterdayExperiencesHtml(data, pulseContext) {
      const experiences = Array.isArray(data?.experiences) ? data.experiences.filter(isPlainObject) : [];
      if (!experiences.length) return '';
      const facetMarks = isPlainObject(pulseContext?.facets) ? pulseContext.facets : {};
      const day = data?.analysis_day || pulseContext?.briefing_analysis_day || '';
      const openHref = day ? '/app/experiences/' + encodeURIComponent(day) : '/app/experiences/';
      const cards = experiences.map(function (exp) {
        const facet = typeof exp.primary_facet === 'string' ? exp.primary_facet : '';
        const meta = isPlainObject(facetMarks[facet]) ? facetMarks[facet] : null;
        const facetTitle = meta && meta.title ? meta.title : facet;
        const mark = window.ConveyFacetMark && meta ? window.ConveyFacetMark.html(meta, 'sm') : '';
        const timeRange = formatExperienceTimeRange(exp.started_at, exp.ended_at);
        const metaParts = [facetTitle, timeRange].filter(Boolean);
        const href = typeof exp.href === 'string' && exp.href.startsWith('/') ? exp.href : openHref;
        const title = typeof exp.title === 'string' && exp.title.trim() ? exp.title.trim() : facetTitle;
        const summary = typeof exp.summary === 'string' ? exp.summary.trim() : '';
        return '<a class="pulse-exp-card" href="' + esc(href) + '">'
          + '<div class="pulse-exp-card-meta">' + mark + '<span>' + esc(metaParts.join(' · ')) + '</span></div>'
          + '<div class="pulse-exp-card-title">' + esc(title) + '</div>'
          + (summary ? '<div class="pulse-exp-card-summary">' + esc(summary) + '</div>' : '')
          + '</a>';
      }).join('');
      return '<div class="pulse-yesterday-experiences" data-yesterday-experiences>'
        + '<div class="pulse-yesterday-section-head">'
        + '<h3 class="pulse-yesterday-subhead">' + window.JournalI18n.renderHtml('journal.window.home.yesterday.experiences.heading') + '</h3>'
        + '<a class="pulse-yesterday-more" href="' + esc(openHref) + '">' + window.JournalI18n.renderHtml('journal.window.home.action.open.experiences') + '</a>'
        + '</div>'
        + '<div class="pulse-exp-list">' + cards + '</div>'
        + '</div>';
    }

    // The day's activities the way today lists its own: newest first, and one
    // filed under two facets once. The read has them facet by facet. One with
    // no time of its own comes last.
    function yesterdayActivityItems(view) {
      const seen = new Set();
      const startOf = it => (Number.isFinite(it.start_min) ? it.start_min : -1);
      return (Array.isArray(view?.items) ? view.items : [])
        .filter(function (it) {
          if (!isPlainObject(it) || it.hidden) return false;
          if (typeof it.id !== 'string' || !it.id) return true;
          if (seen.has(it.id)) return false;
          seen.add(it.id);
          return true;
        })
        .sort((left, right) => startOf(right) - startOf(left));
    }

    function renderYesterdayActivitiesHtml(day, view, pulseContext) {
      const items = yesterdayActivityItems(view);
      if (!items.length) return '';
      const facetMarks = isPlainObject(pulseContext?.facets) ? pulseContext.facets : {};
      const enabledFacets = Object.keys(facetMarks).filter(function (name) {
        const f = facetMarks[name];
        return isPlainObject(f) && !f.muted;
      }).length;
      const showRowMarks = enabledFacets > 1;
      const shown = yesterdayActivitiesExpanded ? items : items.slice(0, ACTIVITY_PREVIEW);
      const showAll = shown.length === items.length
        ? ''
        : `<button type="button" class="pulse-activities-more" data-yesterday-activities-show-all>${window.JournalI18n.renderHtml('journal.window.home.button.label.show.all')}</button>`;
      const rows = shown.map(function (it) {
        const facet = typeof it.facet === 'string' ? it.facet : '';
        const id = typeof it.id === 'string' ? it.id : '';
        const href = '/app/activities/' + esc(day)
          + '?facet=' + esc(encodeURIComponent(facet))
          + '#' + esc(encodeURIComponent(facet)) + '/' + esc(encodeURIComponent(id));
        const mark = showRowMarks && window.ConveyFacetMark && isPlainObject(facetMarks[facet])
          ? window.ConveyFacetMark.html(facetMarks[facet], 'sm')
          : '';
        const time = it.start ? clockLabel(it.start) || it.start : '';
        const label = it.title || it.description || '';
        return '<a class="pulse-activity" href="' + href + '">'
          + '<span class="pulse-activity-time">' + esc(time) + '</span>'
          + mark
          + '<span class="pulse-activity-text">' + renderInlineBackticks(label) + '</span>'
          + '</a>';
      }).join('');
      return '<div class="pulse-yesterday-section-head">'
        + '<h3 class="pulse-yesterday-subhead">' + esc(activityCountLabel(shown.length, items.length)) + '</h3>'
        + showAll
        + '</div>'
        + '<div class="pulse-activities">' + rows + '</div>'
        + '<a class="pulse-today-link" href="/app/activities/' + esc(day) + '">'
        + window.JournalI18n.renderHtml('journal.window.home.action.all.of.yesterdays.activities')
        + '</a>';
    }

    function yesterdayDayKey() {
      const raw = String(briefingData?.analysis_day || lastPulse?.briefing_analysis_day || '').replace(/-/g, '');
      return /^\d{8}$/.test(raw) ? raw : '';
    }

    function resetYesterdayActivities() {
      yesterdayActivitiesVersion += 1;
      yesterdayActivitiesInFlight = null;
      yesterdayActivitiesDay = null;
      yesterdayActivitiesData = null;
      yesterdayActivitiesStale = false;
    }

    function reconcileYesterdayActivitiesDay(day) {
      const prevDay = yesterdayActivitiesDay || yesterdayActivitiesInFlight?.day || null;
      if (prevDay && prevDay !== day) {
        yesterdayActivitiesExpanded = false;
        resetYesterdayActivities();
      }
    }

    function paintYesterdayActivitiesHost(options) {
      const day = yesterdayDayKey();
      reconcileYesterdayActivitiesDay(day);
      const host = surface?.querySelector?.('[data-yesterday-activities-host]');
      if (!host) return;
      if (!day || yesterdayActivitiesDay !== day || !yesterdayActivitiesData) {
        replaceAccountContent(host, '', Object.assign({}, options, { hidden: true }));
        return;
      }
      const html = renderYesterdayActivitiesHtml(day, yesterdayActivitiesData, lastPulse);
      replaceAccountContent(host, html, Object.assign({}, options, { hidden: !html }));
    }

    function syncYesterdayActivities({ force = false, restoreFocus = true } = {}) {
      const day = yesterdayDayKey();
      // The account above may read the same on a new day and be left as drawn,
      // with the day before's list still in it.
      paintYesterdayActivitiesHost({ restoreFocus });
      if (!day || typeof ctx?.read !== 'function') return;
      if (!force && !yesterdayActivitiesStale && yesterdayActivitiesDay === day && yesterdayActivitiesData) return;
      if (!force && yesterdayActivitiesInFlight && yesterdayActivitiesInFlight.day === day) return;
      const version = ++yesterdayActivitiesVersion;
      yesterdayActivitiesInFlight = { day, version };
      ctx.read('/app/activities/api/day/' + day + '/view', { noAuthRedirect: true, fresh: true })
        .then(function (data) {
          if (version !== yesterdayActivitiesVersion || day !== yesterdayDayKey()) return;
          yesterdayActivitiesInFlight = null;
          if (!isPlainObject(data) || !Array.isArray(data.items)) {
            yesterdayActivitiesStale = true;
            logError(new Error('invalid yesterday activities payload'), 'home: syncYesterdayActivities failed');
            return;
          }
          yesterdayActivitiesDay = day;
          yesterdayActivitiesData = data;
          yesterdayActivitiesStale = false;
          paintYesterdayActivitiesHost();
        })
        .catch(function (error) {
          if (version !== yesterdayActivitiesVersion || day !== yesterdayDayKey()) return;
          yesterdayActivitiesInFlight = null;
          yesterdayActivitiesStale = true;
          logError(error, 'home: syncYesterdayActivities failed');
        });
    }

    function refreshYesterdayActivities() {
      yesterdayActivitiesVersion += 1;
      yesterdayActivitiesInFlight = null;
      yesterdayActivitiesStale = true;
      if (selectedSide === 'yesterday') {
        syncYesterdayActivities({ force: true });
      }
    }

    function renderYesterdaySideHtml(data, pulseContext) {
      if (!data) return '';
      let body = '';
      if (data.exists) {
        const raw = typeof data.sections.yesterday === 'string' ? data.sections.yesterday : '';
        // An empty section carries no time: "written at" beside "nothing was
        // written up" would contradict it.
        const time = raw ? writtenAtTime(data.meta?.generated) : '';
        body += (raw
          ? '<div class="pulse-briefing-body" id="pulse-briefing-body">' + markdown(raw) + '</div>'
          : `<div class="pulse-briefing-placeholder">${window.JournalI18n.renderHtml('journal.window.home.visible.text.nothing.from.yesterday.was.written.up')}</div>`)
          + '<div class="pulse-account-meta">'
          + (time ? `<span>${window.JournalI18n.renderHtml('journal.window.home.briefing.written.timestamp', [['written_at', time]])}</span>` : '')
          + '<a class="pulse-tell-more" href="' + esc(writtenByHref(data.run, briefingRunHref(data, pulseContext))) + `">${window.JournalI18n.renderHtml('journal.window.home.action.how.this.was.written')}</a>`
          + '</div>';
      } else {
        body += briefingPlaceholderHtml(data, pulseContext);
      }
      const waiting = Number(data.waiting_speech?.entries) || 0;
      if (waiting) {
        const name = '\uFDD0';
        const line = window.JournalI18n.render('journal.window.day.speech.waits', [['count', waiting], ['language', name]]);
        body += '<p class="pulse-briefing-waiting">' + esc(line).split(name).join(
          '<span lang="' + esc(data.waiting_speech.tag) + '">' + esc(data.waiting_speech.language) + '</span>') + '</p>';
      }
      body += renderYesterdayExperiencesHtml(data, pulseContext);
      body += bodyLinesHtml(data.body);
      body += '<div class="pulse-yesterday-activities" data-yesterday-activities-host hidden></div>';
      return '<div class="pulse-briefing" id="pulse-briefing" data-phase="' + esc(data.phase) + '">' + body + '</div>';
    }

    function yesterdayPanel() {
      return surface?.querySelector?.('#pulse-account-panel-yesterday') || null;
    }

    // A briefing read updates the yesterday side in place and the waiting list
    // with it: an account that arrives takes its missing-account row away.
    function renderBriefing(data, pulseContext = lastPulse) {
      validateBriefing(data);
      briefingData = normalizeBriefing(data);
      const panel = yesterdayPanel();
      const saved = captureAccountFocus(panel);
      const redrawn = replaceAccountContent(panel, renderYesterdaySideHtml(briefingData, pulseContext), { restoreFocus: false });
      if (selectedSide === 'yesterday') {
        updateAccountDay();
        syncYesterdayActivities({ restoreFocus: !redrawn });
      } else {
        paintYesterdayActivitiesHost({ restoreFocus: !redrawn });
      }
      if (redrawn && saved) restoreAccountFocus(panel, saved);
      if (lastPulse) renderVitals(lastPulse);
    }

    function renderBriefingError(error) {
      const panel = yesterdayPanel();
      if (!panel) return;
      if (!replaceAccountContent(panel, '<div class="pulse-briefing" id="pulse-briefing" data-phase="error">'
        + surfaceError(error, window.JournalI18n.render('journal.window.home.response.yesterday.failed'))
        + '</div>')) return;
      const retry = panel.querySelector('.surface-state-retry');
      if (retry) {
        retry.addEventListener('click', function () {
          refreshBriefing();
        });
      }
    }

    // The welcome page has no account to update in place: once the journal
    // has something to show, the page is painted afresh. So it is when a new
    // day in a journal's first week begins with nothing to show.
    function paintsAfresh(data) {
      if (!lastPulse) return true;
      const was = lastPulse.home_state === 'welcome';
      const is = data.home_state === 'welcome';
      return was ? !is : is && dayTurned(data);
    }

    // The originals list's item total, for the waiting list's originals row.
    // Pulse carries it, so the first page needn't read the list as well.
    function observeOriginalsTotal(data) {
      const total = data?.originals_total;
      if (total === undefined) return;
      originalsTotal = Number.isSafeInteger(total) && total >= 0 ? total : null;
    }

    function refreshVitals() {
      if (!firstMinutesClosed) {
        readFirstMinutes();
      }
      if (!vitalsRequest) {
        const request = readVitals().finally(function () { if (vitalsRequest === request) vitalsRequest = null; });
        vitalsRequest = request;
      }
      return vitalsRequest;
    }

    function readVitals() {
      const read = ++pulseReadVersion;
      return readPulse()
        .then(function (data) {
          if (read < pulseAppliedVersion) return;
          pulseAppliedVersion = read;
          validatePulse(data);
          if (paintsAfresh(data)) { renderPulse(data); return; }
          const turned = dayTurned(data);
          lastPulse = Object.assign({}, lastPulse || {}, data);
          confirmed('pulse');
          pulseReadFailed = false;
          pulseObservedAt = Date.now();
          observeBackup(data);
          observeOriginalsTotal(data);
          renderLanguageNote(data);
          if (turned && data.home_state !== 'welcome') startAccountOver(data);
          renderPair(data);
          renderVitals(data);
          clearPulseRefreshError('pulse-vitals');
        })
        .catch(function (error) {
          if (!pulseReadMissed(read, error, 'home: refreshVitals failed')) return;
          renderRefreshError('pulse-vitals', error, window.JournalI18n.render('journal.window.home.window.explanation.couldn.t.refresh.service.status.showing'));
        });
    }

    // A pulse read that brought nothing. Says whether that is to be shown: not
    // for one already overtaken, nor when no answer came and the page still has
    // its last one to stand on.
    function pulseReadMissed(read, error, context) {
      if (read < pulseAppliedVersion) return false;
      pulseAppliedVersion = read;
      logError(error, context);
      if (lastPulse && readKind(error) === 'transient') {
        keep('pulse', pulseAskedAt);
        return false;
      }
      failed('pulse');
      pulseReadFailed = true;
      if (lastPulse) {
        renderVitals(lastPulse);
      } else if (surface) {
        surface.innerHTML = surfaceError(error, window.JournalI18n.render('journal.window.home.response.pulse.failed'));
        bindSurfaceRetry();
        reportHomeReady('error');
      }
      return true;
    }

    function refreshNarrative() {
      if (!narrativeRequest) {
        const request = readNarrative().finally(function () { if (narrativeRequest === request) narrativeRequest = null; });
        narrativeRequest = request;
      }
      return narrativeRequest;
    }

    function readNarrative() {
      const read = ++pulseReadVersion;
      return readPulse()
        .then(function (data) {
          validatePulse(data);
          const turned = dayTurned(data);
          // A newer vitals read does not paint the narrative. Keep this
          // refresher's own result even when its health evidence was superseded.
          // The story and the list under it come from the same read.
          if (!paintsAfresh(data) && !turned) {
            renderNarrative(data);
            renderToday(data);
            clearPulseRefreshError('pulse-narrative');
          }
          if (read < pulseAppliedVersion) return;
          pulseAppliedVersion = read;
          if (paintsAfresh(data)) { renderPulse(data); return; }
          lastPulse = Object.assign({}, lastPulse || {}, data);
          confirmed('pulse');
          pulseReadFailed = false;
          pulseObservedAt = Date.now();
          observeBackup(data);
          observeOriginalsTotal(data);
          renderLanguageNote(data);
          if (turned && data.home_state !== 'welcome') startAccountOver(data);
          renderVitals(data);
          renderPair(data);
          clearPulseRefreshError('pulse-vitals');
        })
        .catch(function (error) {
          if (!pulseReadMissed(read, error, 'home: refreshNarrative failed')) return;
          renderRefreshError('pulse-narrative', error, window.JournalI18n.render('journal.window.home.window.explanation.couldn.t.refresh.narrative.showing.last'));
        });
    }

    // The first briefing read starts beside pulse, so the first page isn't
    // waiting on one before asking for the other.
    let earlyBriefing = null;

    function startBriefingEarly() {
      earlyBriefing = apiJson(BRIEFING_URL);
      earlyBriefing.catch(function () {});
    }

    // Yesterday's side has something confirmed on it: a briefing read's answer,
    // or the account that came with pulse.
    function yesterdayKnown() {
      return Boolean(briefingAnswered || briefingData?.exists);
    }

    // An account already there stays, with the failure and its retry after it. A
    // side with none gives its place to them.
    function showBriefingError(error) {
      if (briefingData?.exists) {
        renderRefreshError('pulse-briefing', error, window.JournalI18n.render('journal.window.home.response.yesterday.failed'),
          function () { refreshBriefing(); });
      } else {
        renderBriefingError(error);
      }
    }

    // Replies can land out of order. An older answer never replaces a newer
    // one or takes back a failure that is showing, and an older failure is the
    // newer read's to settle.
    async function refreshBriefing() {
      const read = ++briefingReadVersion;
      const asked = reachedMs();
      try {
        // A refresh follows a change, so it asks for the briefing as it is now.
        const request = earlyBriefing || apiJson(BRIEFING_URL);
        earlyBriefing = null;
        const data = await request;
        if (read < briefingAppliedVersion) return;
        validateBriefing(data);
        briefingAppliedVersion = read;
        renderBriefing(data, lastPulse);
        briefingAnswered = true;
        clearPulseRefreshError('pulse-briefing');
        const wasSaid = overdue.delete('briefing');
        if (read !== briefingReadVersion) {
          // The failure is no longer showing, so a newer read's own can be said.
          if (wasSaid) keep('briefing', reachedMs());
          return;
        }
        confirmed('briefing');
      } catch (error) {
        if (read !== briefingReadVersion) return;
        needsRead.add('briefing');
        briefingError = error;
        logError(error, 'home: refreshBriefing failed');
        const transient = readKind(error) === 'transient';
        if (!transient) {
          briefingAppliedVersion = read;
          failed('briefing');
        }
        if (!transient || !yesterdayKnown()) showBriefingError(error);
        if (transient) keep('briefing', asked);
      }
    }

    function clearPulseRefreshError(containerId) {
      const container = document.getElementById(containerId);
      const siblingError = container?.nextElementSibling;
      if (siblingError && siblingError.classList.contains('surface-state-refresh-error')) {
        const hadFocus = containerId === 'pulse-briefing' && siblingError.contains?.(document.activeElement);
        siblingError.remove();
        if (hadFocus) document.getElementById('pulse-account-tab-' + selectedSide)?.focus({ preventScroll: true });
      }
    }

    function closest(target, selector) {
      return target && typeof target.closest === 'function' ? target.closest(selector) : null;
    }

    function handleDashboardClick(event) {
      const target = event.target;
      const tab = closest(target, '[data-account-tab]');
      if (tab) {
        event.preventDefault();
        chooseSide(tab.dataset.accountTab, false);
        return;
      }
      const showAll = closest(target, '[data-activities-show-all]');
      if (showAll) {
        event.preventDefault();
        const keyboard = event.detail === 0 || Boolean(showAll.matches?.(':focus-visible'));
        todayActivitiesExpanded = true;
        rememberStep({ side: selectedSide, today: true });
        if (lastPulse) {
          const container = accountPart('activities');
          replaceAccountContent(container, renderTodayHtml(lastPulse), { restoreFocus: false });
          focusExpandedActivities(container, keyboard);
        }
        return;
      }
      const showAllYesterday = closest(target, '[data-yesterday-activities-show-all]');
      if (showAllYesterday) {
        event.preventDefault();
        const keyboard = event.detail === 0 || Boolean(showAllYesterday.matches?.(':focus-visible'));
        yesterdayActivitiesExpanded = true;
        rememberStep({ side: selectedSide, yesterday: true });
        const host = surface?.querySelector?.('[data-yesterday-activities-host]');
        paintYesterdayActivitiesHost({ restoreFocus: false });
        focusExpandedActivities(host, keyboard);
        return;
      }
      const speechRetry = closest(target, '[data-speech-retry]');
      if (speechRetry) {
        event.preventDefault();
        handleSpeechRetry(speechRetry);
        return;
      }
      const copyIdea = closest(target, '[data-copy-agent-idea]');
      if (copyIdea) {
        event.preventDefault();
        handleCopyAgentIdea(copyIdea);
        return;
      }
      const restartBtn = closest(target, '[data-security-restart-btn]');
      if (restartBtn) {
        event.preventDefault();
        handleSecurityRestart(restartBtn);
        return;
      }
      if (closest(target, '[data-language-note-dismiss]')) {
        event.preventDefault();
        dismissLanguageNote();
        return;
      }
    }

    // The day switch is a tab list: arrow keys, Home and End move the selection.
    function handleDashboardKeydown(event) {
      const tab = closest(event.target, '[data-account-tab]');
      if (!tab) return;
      const index = ACCOUNT_SIDES.indexOf(tab.dataset.accountTab);
      let next = null;
      if (event.key === 'ArrowRight' || event.key === 'ArrowDown') next = ACCOUNT_SIDES[(index + 1) % ACCOUNT_SIDES.length];
      else if (event.key === 'ArrowLeft' || event.key === 'ArrowUp') next = ACCOUNT_SIDES[(index + ACCOUNT_SIDES.length - 1) % ACCOUNT_SIDES.length];
      else if (event.key === 'Home') next = ACCOUNT_SIDES[0];
      else if (event.key === 'End') next = ACCOUNT_SIDES[ACCOUNT_SIDES.length - 1];
      if (!next) return;
      event.preventDefault();
      chooseSide(next, true);
    }

    function chooseSide(side, moveFocus) {
      selectAccountSide(side, moveFocus);
      rememberStep({ side: selectedSide });
    }

    function wireInteractions() {
      if (interactionsWired || !root) return;
      root.addEventListener('click', handleDashboardClick);
      root.addEventListener('keydown', handleDashboardKeydown);
      // An opened list says so without bubbling.
      root.addEventListener('toggle', function (event) {
        if (!event.target?.matches?.('[data-mentions-shelf]')) return;
        mentionsOpen = event.target.open;
        rememberStep({ mentions: mentionsOpen });
      }, true);
      interactionsWired = true;
    }

    // Events sent while the stream is down are not replayed, so the first
    // connected state after a disconnect re-reads what those events would have
    // refreshed. The stream's first connect re-reads only when `firstReadFailed`
    // says the page's own read didn't succeed (it opened into an outage);
    // otherwise that read is what the connect would refresh.
    function connectionRecovery(refresh, firstReadFailed) {
      let everConnected = false;
      let lost = false;
      return function (state) {
        const connected = !!(state && state.connected);
        if (!connected) {
          if (everConnected) lost = true;
          return;
        }
        const first = !everConnected;
        everConnected = true;
        if (lost || (first && firstReadFailed && firstReadFailed())) {
          const wasLost = lost;
          lost = false;
          refresh(wasLost);
        }
      };
    }

    function invalidateHeldWork() {
      heldWorkCurrent = false;
      if (lastPulse) renderVitals(lastPulse);
    }

    function receiveSupervisorStatus(msg) {
      if (msg.event === 'status' || msg.event === 'status-error') {
        queuedWorkAuthoritySeen = true;
      }
      if (msg.event === 'status-error') {
        invalidateHeldWork();
        return;
      }
      if (msg.event !== 'status') return;
      heldWorkSnapshot = {
        queues: msg.queues || {},
        held: msg.held || [],
        crashed: rows(msg.crashed),
        queue_hold: msg.queue_hold || null,
        observedAt: Date.now(),
      };
      heldWorkCurrent = true;
      ctx.clearTimeout(heldWorkExpiry);
      // Match Health's freshness boundary; unrelated bus activity cannot renew it.
      heldWorkExpiry = ctx.setTimeout(invalidateHeldWork, 30000);
      if (lastPulse) renderVitals(lastPulse);
      // The supervisor reports every few seconds. Pulse is read again only
      // when something it reports has changed, not on every report.
      const key = supervisorStatusKey(msg);
      if (key === lastSupervisorKey) return;
      lastSupervisorKey = key;
      refreshVitals();
    }

    // What in a supervisor report can change what pulse says: which services
    // run and how, what crashed, which tasks run, finished or are held, and
    // which heartbeats are stale. Not pids, uptimes or durations, which move on
    // every report.
    let lastSupervisorKey = null;
    const observeStatusKeys = new Map();

    function rows(value) {
      return Array.isArray(value) ? value : [];
    }

    function supervisorStatusKey(msg) {
      return JSON.stringify([
        rows(msg.services).map(function (s) { return [s?.name, s?.phase, s?.reason_code]; }),
        rows(msg.crashed).map(function (c) { return [c?.name, c?.phase, c?.reason_code]; }),
        rows(msg.tasks).map(function (t) { return [t?.reference, t?.name, !!t?.slow, !!t?.stuck]; }),
        rows(msg.recent_tasks).map(function (t) { return [t?.reference, t?.exit_status]; }),
        rows(msg.held).map(function (h) { return [h?.reference, h?.reasons]; }),
        msg.queue_hold ? [msg.queue_hold.reason] : null,
        rows(msg.stale_heartbeats).map(function (h) { return h?.source_filename ?? h?.name ?? null; })
      ]);
    }

    // An observer reports its counters every few seconds; only its mode moving
    // (idle, screencast, terminal) is news for pulse.
    function observeStatusChanged(msg) {
      const stream = String(msg.stream ?? '');
      const key = String(msg.mode ?? '');
      if (observeStatusKeys.get(stream) === key) return false;
      observeStatusKeys.set(stream, key);
      return true;
    }

    // A day's material changed. Pulse speaks for today and yesterday.
    function changeTouchesPulse(msg) {
      if (msg.event !== 'changed' || msg.kind !== 'day') return false;
      const today = lastPulse?.today;
      if (!today) return true;
      const key = String(msg.key ?? '');
      return key >= previousDayKey(today);
    }

    function changeTouchesYesterday(msg) {
      if (msg?.event !== 'changed' || msg.kind !== 'day') return false;
      const day = yesterdayDayKey();
      if (!day) return false;
      const key = String(msg.key ?? '').replace(/-/g, '');
      return key === day;
    }

    function previousDayKey(day) {
      const value = String(day).replace(/-/g, '');
      if (!/^\d{8}$/.test(value)) return '';
      const date = new Date(Date.UTC(+value.slice(0, 4), +value.slice(4, 6) - 1, +value.slice(6, 8)));
      date.setUTCDate(date.getUTCDate() - 1);
      return date.toISOString().slice(0, 10).replace(/-/g, '');
    }

    // Some of what pulse says moves with time alone (a device going quiet, a
    // briefing coming due), so it is read once a minute while the page is in
    // view, as well as on each change.
    const PULSE_FLOOR_MS = 60000;

    // A finished narrative or a recovered connection invalidates any earlier
    // observation. Follow an in-flight read once, even if several events arrive.
    function refreshChangedPulse() {
      if (!firstMinutesClosed) {
        readFirstMinutes();
      }
      if (trailingPulseRefresh) return trailingPulseRefresh;
      const pending = [pulseRequest, vitalsRequest, narrativeRequest].filter(Boolean);
      const refresh = function () { return Promise.all([refreshVitals(), refreshNarrative()]); };
      if (!pending.length) return refresh();
      trailingPulseRefresh = Promise.allSettled(pending).then(function () {
        trailingPulseRefresh = null;
        return refresh();
      });
      return trailingPulseRefresh;
    }

    // New material arrived. A pulse read already in flight may have been
    // answered before it, so read once more after that read lands. Status
    // reports repeat every few seconds and are simply folded into the read in
    // flight.
    let trailingVitalsRefresh = null;
    function refreshVitalsAfterInFlight() {
      const pending = [pulseRequest, vitalsRequest].filter(Boolean);
      if (!pending.length) return refreshVitals();
      if (trailingVitalsRefresh) return trailingVitalsRefresh;
      trailingVitalsRefresh = Promise.allSettled(pending).then(function () {
        trailingVitalsRefresh = null;
        return refreshVitals();
      });
      return trailingVitalsRefresh;
    }

    // Home subscribes to the live stream before it reads anything, so on a page
    // whose stream is already connected (a move from another view) no event
    // can fall between its first read and its subscription.
    function wireRealtime() {
      if (realtimeWired) return;
      const readAgain = function () {
        refreshChangedPulse();
        refreshBriefing();
        refreshYesterdayActivities();
        readSecurity({ fresh: true });
        refreshNoticeUnread();
      };
      let leftToConnect = false;
      const recover = connectionRecovery(function (wasLost) {
        // On the first connect nothing was lost, and the read that is out may
        // be about to answer.
        if (wasLost) dropPulseRead();
        leftToConnect = false;
        if (!returnOwed) readAgain();
      }, function () {
        return leftToConnect || needsRead.size > 0 || securityReadFailed || securityState === 'unconfirmed';
      });
      // The stream's events are not heard while the page rests, so the return
      // reads what they bring. With the stream down the connect does that, once
      // nothing more can be missed: one of the two reads, never both. This comes
      // before the intervals below, whose own reads on a return then join these.
      returnOwed = window.solContinuity.resting();
      ctx.onDispose(window.solContinuity.onReturn(function () {
        returnOwed = false;
        if (streamUp) readAgain();
        else leftToConnect = true;
        askAgain();
      }, { onRest: function () { returnOwed = true; } }));
      ctx.onConnectionState(function (state) {
        const wasStreamUp = streamUp;
        if (!state?.connected) {
          // The first HTTP read still needs to settle the page while the
          // event stream is unavailable. Once painted, the page's last answers
          // stand while they are fresh, the supervisor's report for its own 30
          // seconds; an answer asked for before the loss can't renew them.
          streamUp = false;
          reachChanged();
          if (lastPulse) {
            if (pulseRequest) needsRead.add('pulse');
            pulseAppliedVersion = ++pulseReadVersion;
          }
          if (lastPulse && !pulseReadFailed) {
            keep('pulse', Date.now());
          } else {
            pulseReadFailed = true;
            if (lastPulse) renderVitals(lastPulse);
          }
        } else if (!streamUp) {
          streamUp = true;
          reachChanged();
        }
        recover(state);
        if (!wasStreamUp && state?.connected && !returnOwed
            && yesterdayActivitiesStale && selectedSide === 'yesterday' && !yesterdayActivitiesInFlight) {
          syncYesterdayActivities();
        }
      });
      // The link coming back is the journal answering: what ran out meanwhile is
      // checked before anything is said of it.
      const stopLink = window.appEvents.onLink?.(function (lost) {
        if (!lost) startChecking(!statusNow().due);
        if (lastPulse) renderVitals(lastPulse);
      });
      if (stopLink) ctx.onDispose(stopLink);
      ctx.listen('supervisor', receiveSupervisorStatus);
      ctx.listen('observe', function (msg) {
        if (msg.event === 'observed') refreshVitalsAfterInFlight();
        else if (msg.event === 'status' && observeStatusChanged(msg)) refreshVitals();
      });
      ctx.listen('change', function (msg) {
        if (changeTouchesPulse(msg) ||
            (msg.event === 'changed' && msg.kind === 'system' && msg.key === 'search-health')) {
          refreshChangedPulse();
        }
        if (changeTouchesYesterday(msg)) {
          refreshYesterdayActivities();
        }
      });
      ctx.visibleInterval(refreshVitals, PULSE_FLOOR_MS);
      ctx.listen('cortex', function (msg) {
        if (msg.event === 'finish' && (msg.name === 'flow' || msg.name === 'pulse')) refreshChangedPulse();
        if (msg.event === 'finish' && msg.name === 'morning_briefing') refreshBriefing();
        if (msg.event === 'error') refreshVitals();
      });
      ctx.listen('notifications', function (msg) {
        if (msg && msg.event === 'changed') refreshNoticeUnread();
      });
      realtimeWired = true;
    }

    // A security update the journal's advisory check found, for this journal
    // or a paired app. The banner stays until the status says the install is
    // no longer below its floor; a failed read leaves it as it was.
    function securityLineHtml(flag) {
      const notes = typeof flag.notes === 'string' && flag.notes.startsWith('https://') ? flag.notes : null;
      const link = notes ? ' <a href="' + esc(notes) + `" target="_blank" rel="noreferrer" referrerpolicy="no-referrer">${window.JournalI18n.renderHtml('journal.window.home.action.what.it.fixes')}</a>` : '';
      if (flag.restart === true) {
        const errHtml = securityRestartError
          ? '<span class="pulse-security-error" data-press-failure>' + esc(securityRestartError) + '</span>'
          : '';
        return '<div class="pulse-security-restart" data-security-restart>'
          + '<p>' + window.JournalI18n.renderHtml('journal.window.shared.status.pane.visible.text.a.security.update.is.installed.restart') + link + '</p>'
          + '<div class="pulse-security-actions">'
          + '<button type="button" class="pulse-security-restart-btn" data-security-restart-btn' + (securityRestartInFlight ? ' disabled' : '') + '>'
          + window.JournalI18n.renderHtml('journal.window.shared.status.pane.security.restart')
          + '</button>'
          + errHtml
          + '</div>'
          + '</div>';
      }
      const fixedIn = typeof flag.fixed_in === 'string' ? flag.fixed_in : '';
      const deviceSlug = typeof flag.cid === 'string'
        ? flag.cid.trim().replace(/^sha256:/i, '').slice(0, 16).toLowerCase()
        : '';
      if (flag.subject !== 'journal' && typeof flag.device === 'string' && flag.device && deviceSlug) {
        const fence = '\uFDD0';
        const rendered = window.JournalI18n.render('journal.window.home.security.device', [
          ['device', `${fence}0\uFDD1`],
          ['version', String(fixedIn).replaceAll(fence, fence + fence)],
        ]);
        const tokenRe = /\uFDD0(?:\uFDD0|(0)\uFDD1)/g;
        let out = '';
        let pos = 0;
        for (const match of rendered.matchAll(tokenRe)) {
          if (match.index > pos) out += esc(rendered.slice(pos, match.index));
          if (match[1] === undefined) {
            out += esc(fence);
          } else {
            out += '<a class="pulse-security-device-link" href="' + esc('/app/network/devices/' + encodeURIComponent(deviceSlug)) + '">' + esc(flag.device) + '</a>';
          }
          pos = match.index + match[0].length;
        }
        if (pos < rendered.length) out += esc(rendered.slice(pos));
        return '<p>' + out + link + '</p>';
      }
      const text = flag.subject === 'journal'
        ? window.JournalI18n.render('journal.window.home.security.journal', [['version', String(fixedIn)]])
        : typeof flag.device === 'string' && flag.device
          ? window.JournalI18n.render('journal.window.home.security.device', [['device', flag.device], ['version', fixedIn]])
          : window.JournalI18n.render('journal.window.home.security.unnamed.device', [['version', fixedIn]]);
      return '<p>' + esc(text) + link + '</p>';
    }

    // A one-time note for a journal whose language, or whose viewer's
    // interface language, transcription can't read yet, or whose recordings
    // wait because confidential processing can't. The pulse names the language
    // in its own script. Dismissing it is once per journal; a save that fails
    // leaves it for the next visit.
    function renderLanguageNote(data) {
      const host = document.getElementById?.('language-note');
      if (!host) return;
      const note = isPlainObject(data?.language_note) ? data.language_note : null;
      const tag = typeof note?.tag === 'string' ? note.tag : null;
      const name = typeof note?.name === 'string' ? note.name : '';
      if (!tag || !name || languageNoteDismissed) {
        host.hidden = true;
        host.innerHTML = '';
        languageNoteTag = null;
        return;
      }
      const kind = typeof note.kind === 'string' ? note.kind : 'unsupported';
      const dedupeKey = `${tag}|${kind}`;
      if (dedupeKey === languageNoteTag && !host.hidden) return;
      languageNoteTag = dedupeKey;

      const makeLangSpan = () => {
        const span = document.createElement('span');
        span.setAttribute('lang', tag);
        span.textContent = name;
        return span;
      };
      const renderInto = (el, id, extraArgs = []) => {
        const fence = '\uFDD0';
        const input = (extraArgs || []).map(([k, v]) => [k, typeof v === 'string' ? v.replaceAll(fence, fence + fence) : v]);
        input.push(['language', `${fence}0\uFDD1`]);
        const rendered = window.JournalI18n.render(id, input);
        const parts = [];
        const tokenRe = /\uFDD0(?:\uFDD0|(0)\uFDD1)/g;
        let pos = 0;
        for (const match of rendered.matchAll(tokenRe)) {
          if (match.index > pos) parts.push(document.createTextNode(rendered.slice(pos, match.index)));
          if (match[1] === undefined) parts.push(document.createTextNode(fence));
          else parts.push(makeLangSpan());
          pos = match.index + match[0].length;
        }
        if (pos < rendered.length) parts.push(document.createTextNode(rendered.slice(pos)));
        el.replaceChildren(...parts);
      };

      const heading = document.createElement('h2');
      heading.id = 'language-note-heading';
      const body = document.createElement('p');
      const tell = document.createElement('p');
      const actions = document.createElement('div');
      actions.className = 'language-note-actions';

      let actionLink = null;
      if (kind === 'hosted_unavailable') {
        renderInto(heading, 'journal.window.home.languages.hosted.unavailable.heading');
        renderInto(body, 'journal.window.home.languages.hosted.unavailable.body');
        tell.textContent = window.JournalI18n.render('journal.window.home.languages.hosted.unavailable.tell');
        actionLink = document.createElement('a');
        actionLink.className = 'language-note-action';
        actionLink.setAttribute('href', '/app/thinking/');
        actionLink.setAttribute('data-language-note-action', 'thinking');
        actionLink.textContent = window.JournalI18n.render('journal.window.home.languages.hosted.unavailable.action');
      } else {
        renderInto(heading, 'journal.window.home.languages.unsupported.heading');
        renderInto(body, kind === 'waits_until_offered'
          ? 'journal.window.home.languages.waits.body'
          : 'journal.window.home.languages.unsupported.body');
        tell.textContent = window.JournalI18n.render('journal.window.home.languages.unsupported.tell');
      }

      if (actionLink) actions.appendChild(actionLink);
      const dismissBtn = document.createElement('button');
      dismissBtn.type = 'button';
      dismissBtn.className = 'language-note-dismiss';
      dismissBtn.setAttribute('data-language-note-dismiss', '');
      dismissBtn.textContent = window.JournalI18n.render('journal.window.health.visible.text.dismiss');
      actions.appendChild(dismissBtn);

      host.setAttribute('data-language-note-kind', kind);
      host.replaceChildren(heading, body, tell, actions);
      host.hidden = false;
    }

    function dismissLanguageNote() {
      languageNoteDismissed = true;
      renderLanguageNote(null);
      if (typeof ctx.write !== 'function') return;
      ctx.write(LANGUAGE_NOTE_URL, { method: 'PUT', noAuthRedirect: true }).catch(function (error) {
        logError(error, 'home: language note dismissal was not saved');
      });
    }

    function renderSecurity(status) {
      if (!isPlainObject(status)) return false;
      lastSecurityPayload = status;
      const nextState = typeof status.security?.state === 'string' ? status.security.state : null;
      const stateChanged = nextState !== securityState;
      securityState = nextState;
      const banner = document.getElementById?.('security-banner');
      if (banner) {
        const flags = Array.isArray(status.security?.flags) ? status.security.flags.filter(isPlainObject) : [];
        banner.innerHTML = flags.map(securityLineHtml).join('');
        banner.hidden = flags.length === 0;
      }
      if (stateChanged && lastPulse) {
        renderVitals(lastPulse);
      }
      return true;
    }

    function readSecurity(opts) {
      if (typeof ctx.read !== 'function') return Promise.resolve();
      const version = ++securityReadVersion;
      const reqOpts = opts && opts.fresh === true
        ? { noAuthRedirect: true, fresh: true }
        : { noAuthRedirect: true };
      return ctx.read('/api/system/status', reqOpts).then(
        function (status) {
          if (version !== securityReadVersion) return;
          if (renderSecurity(status)) {
            securityReadFailed = false;
          } else {
            securityReadFailed = true;
          }
        },
        function () {
          if (version !== securityReadVersion) return;
          securityReadFailed = true;
        },
      );
    }

    function applyShellBadges(data) {
      if (!isPlainObject(data)) return;
      shellBadges = data;
      if (lastPulse) renderVitals(lastPulse);
    }

    function readShellBadgesFallback() {
      if (shellBadgesFallbackRequested || typeof ctx.read !== 'function') return;
      if (isPlainObject(shellBadges) || isPlainObject(window.solShellBadges)) return;
      shellBadgesFallbackRequested = true;
      ctx.read(SHELL_BADGES_URL, { noAuthRedirect: true }).then(applyShellBadges, function () {});
    }

    function initHome() {
      if (homeInitialized) return;
      root = document.querySelector('[data-home-root]');
      surface = document.querySelector('[data-pulse-surface]');
      if (!root || !surface) return;
      homeInitialized = true;
      const pathname = window.location.pathname || '';
      if (pathname.startsWith(WEEK_PAGE)) {
        const stem = weekStem(pathname);
        if (stem && window.HomeWeek) {
          window.HomeWeek.mount(ctx, stem);
        }
        return;
      }
      // The originals page is the originals list alone; it reads nothing else
      // home reads.
      if (pathname.startsWith(ORIGINALS_PAGE)) {
        surface.innerHTML = '';
        window.HomeOriginals?.mount(ctx);
        return;
      }
      isFirstPage = true;
      place = keepPlace(ctx, root);
      ctx.keep?.({ save: () => ({
        state: leftWith || {
          day: lastPulse?.today,
          side: selectedSide,
          today: todayActivitiesExpanded,
          yesterday: yesterdayActivitiesExpanded,
          mentions: mentionsOpen,
        },
      }) });
      ctx.on(window, 'hashchange', function () {
        // The browser owns same-path fragment changes. Start afresh only if
        // the account clock changes, so reads from the old mount cannot win.
        if (window.location.pathname === pathname && accountTimeFromFragment() !== accountTime
            && !window.solRouter?.navigate?.(window.location.href)) {
          window.location.reload();
        }
      });
      ctx.on(window, 'sol:shell-badges', function (event) {
        applyShellBadges(event?.detail || window.solShellBadges);
      });
      wireInteractions();
      wireRealtime();
      startBriefingEarly();
      loadPulse();
      readFirstMinutes();
      readAgents();
      readSecurity();
      refreshNoticeUnread();
      if (!isPlainObject(window.solShellBadges)) {
        if (typeof window.solShellChrome?.setBadge === 'function') {
          ctx.setTimeout(readShellBadgesFallback, 2500);
        } else {
          readShellBadgesFallback();
        }
      }
      ctx.visibleInterval(readSecurity, 60000);
    }

    ctx.onDispose?.(function () {
      window.solShellChrome?.setHomeBadgeDelta?.(null);
    });

    ['sol-host-state', 'sol-dashboard-pin-needed', 'sol-dashboard-unlocked'].forEach(function (type) {
      ctx.on(window, type, viewChanged);
    });

    ctx.on(document, 'visibilitychange', function () {
      reachChanged();
      viewChanged();
      if (isFirstPage && !firstMinutesClosed) {
        readAgents();
        if (firstMinutesPayload) readSources();
      }
    });

    // Back from the originals page can restore this page from the browser's
    // cache without mounting it again, so read the total once more.
    ctx.on(window, 'pageshow', function (event) {
      if (isFirstPage && event && event.persisted && !returnOwed) {
        refreshVitals();
        refreshNoticeUnread();
        refreshYesterdayActivities();
      }
    });

    ctx.global('selectAccountSide', selectAccountSide);
    initHome();
  }
})();
