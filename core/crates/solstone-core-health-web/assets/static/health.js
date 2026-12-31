// SPDX-License-Identifier: AGPL-3.0-only
// Copyright (c) 2026 sol pbc

// Its body keeps the indent it had as a script of its own.
window.SolViews.register('health', {
  // Every part says for itself what it couldn't read, so a journal in trouble
  // never keeps this view from opening.
  needs: async () => {},
  // It reads again on the return by itself.
  rereadsOnReconnect: true,
  mount(ctx) {
  // These end with the view.
  const { setTimeout, clearTimeout, setInterval, clearInterval, fetch } = ctx;
  const requestAnimationFrame = (fn) => window.requestAnimationFrame(() => { if (!ctx.disposed) fn(); });
  const reportHealthReady = (kind) => {
    ctx.ready(kind);
    landOnce();
  };

  const HEALTH_LOGS_COPY = {
    "LOGS_LEVEL_FILTER_LABEL": window.JournalI18n.render('journal.window.health.logs.labels.logs.level.filter.level'),
    "LOGS_LEVEL_OPTION_ALL": window.JournalI18n.render('journal.window.health.logs.labels.logs.level.option.all.levels'),
    "LOGS_LEVEL_OPTION_ERROR": window.JournalI18n.render('journal.window.health.logs.labels.logs.level.option.errors.only'),
    "LOGS_LEVEL_OPTION_INFO": window.JournalI18n.render('journal.window.health.logs.labels.logs.level.option.info.above'),
    "LOGS_LEVEL_OPTION_WARNING": window.JournalI18n.render('journal.window.health.logs.labels.logs.level.option.warnings.errors'),
    "LOGS_SERVICE_FILTER_LABEL": window.JournalI18n.render('journal.window.health.logs.labels.logs.service.filter.service'),
    "LOGS_STREAM_FILTER_LABEL": window.JournalI18n.render('journal.window.health.logs.labels.logs.stream.filter.stream')
  };
  const HEALTH_GLANCE_COPY = {
    HEALTH_OBSERVE_LOCAL_SILENT: window.JournalI18n.render('journal.window.health.glance.observe.local.your.journal.s.computer.isn.t'),
    HEALTH_OBSERVE_UNKNOWN_SILENT: window.JournalI18n.render('journal.window.health.glance.observe.unknown.can.t.identify.your.journal.s'),
    HEALTH_DEVICES_EMPTY: window.JournalI18n.render('journal.window.health.glance.devices.empty.no.devices.are.paired.yet'),
    HEALTH_DEVICES_PAIR_LINK: window.JournalI18n.render('journal.window.health.glance.devices.pair.pair.a.device'),
    HEALTH_DEVICES_SEE_LINK: window.JournalI18n.render('journal.window.health.glance.devices.see.see.your.devices.in.network'),
    HEALTH_DEVICES_MANAGE_LINK: window.JournalI18n.render('journal.window.health.glance.devices.manage.manage.in.network'),
    HEALTH_DEVICES_INSPECT_LINK: window.JournalI18n.render('journal.window.health.glance.devices.inspect'),
  };
  const HEALTH_GLANCE_MESSAGES = {
    HEALTH_GLANCE_CATCHING_UP: 'journal.window.health.glance.catching.up',
    HEALTH_GLANCE_CHECKING: 'journal.window.health.glance.glance.checking.checking.where.your.journal.stands',
    HEALTH_GLANCE_CLIENT_SILENT: 'journal.window.health.glance.glance.client.one.of.your.devices.hasn.t',
    HEALTH_GLANCE_DEVICE_FAILING: 'journal.window.health.glance.device.failing',
    HEALTH_GLANCE_DEVICES_FAILING: 'journal.window.health.glance.devices.failing',
    HEALTH_GLANCE_DEVICE_SECURITY: 'journal.window.health.glance.device.security',
    HEALTH_GLANCE_DEVICES_SECURITY: 'journal.window.health.glance.devices.security',
    HEALTH_GLANCE_DEVICE_SILENT: 'journal.window.health.glance.device.silent',
    HEALTH_GLANCE_DEVICE_SILENT_NO_AGE: 'journal.window.health.glance.device.silent.no.age',
    HEALTH_GLANCE_DEVICES_SILENT: 'journal.window.health.glance.devices.silent',
    HEALTH_GLANCE_DEVICES_UNAVAILABLE: 'journal.window.health.glance.glance.devices.your.devices.delivery.status.is.unavailable',
    HEALTH_GLANCE_DEVICES_UNKNOWN: 'journal.window.health.glance.glance.devices.delivery.from.some.of.your.devices',
    HEALTH_GLANCE_WORK_HELD: 'journal.window.health.glance.glance.work.some.queued.work.is.on.hold',
    HEALTH_GLANCE_WORK_RETRY: 'journal.window.health.glance.work.retry',
    HEALTH_GLANCE_BRAIN_UNAVAILABLE: 'journal.window.health.visible.text.processing.status.unavailable',
    HEALTH_GLANCE_WORK_UNAVAILABLE: 'journal.window.health.glance.glance.work.queued.work.status.is.unavailable.right',
    HEALTH_GLANCE_OK: 'journal.window.home.health.ready',
    HEALTH_GLANCE_CHECKIN_STALE: 'journal.window.health.glance.checkin.stale',
    HEALTH_GLANCE_CHECKINS_STALE: 'journal.window.health.glance.checkins.stale',
    HEALTH_GLANCE_SERVICE_ATTENTION: 'journal.window.health.glance.service.attention',
    HEALTH_GLANCE_SERVICES_ATTENTION: 'journal.window.health.glance.services.attention',
    HEALTH_GLANCE_SERVICES_UNREACHABLE: 'journal.window.health.glance.glance.services.the.journal.s.services.couldn.t',
    HEALTH_GLANCE_INTEGRITY_ATTENTION: 'journal.window.health.glance.integrity.attention',
    HEALTH_GLANCE_INTEGRITY_INCOMPLETE: 'journal.window.health.glance.integrity.incomplete',
    HEALTH_GLANCE_INTEGRITY_UNAVAILABLE: 'journal.window.health.glance.integrity.unavailable',
    HEALTH_DEVICES_COUNT_MANY: 'journal.window.health.glance.devices.count.many',
  };
  // Worst signal wins, and green is earned: a verdict may not read "everything's
  // working" while the device rows below it say a device has gone quiet, and a
  // failure to derive device delivery renders unavailable, never green.
  const GLANCE_DEVICES_ACTION = { href: '#registeredClientsCard', label: window.JournalI18n.render('journal.window.health.label.view.devices') };

  let backlogCopy = {};

  fetch('/app/stats/api/usage?day=' + todayKey())
    .then(r => {
      if (!r.ok) throw new Error('token usage unavailable');
      return r.json();
    })
    .then(data => {
      const tokens = Number(data?.total?.tokens);
      if (Number.isFinite(tokens)) {
        state.todayTokens = tokens;
      }
      renderBrainHealth();
    })
    .catch(() => {
      state.todayTokens = null;
      renderBrainHealth();
    });

  // State management
  let connectError = false;

  const state = {
    loadedAt: Date.now(),
    queuedWorkAuthoritySeen: false,
    backupConfigured: false,
    backupView: { tone: 'neutral', text: window.JournalI18n.render('journal.window.health.text.checking.backup.status') },
    integrity: null,
    journalDisk: null,
    integrityBusy: false,        // An integrity action is out, or its question is open
    heldWorkSnapshot: null,
    heldWorkCurrent: false,
    readOnly: false,
    thinkingRetryAt: null,
    supervisorSeen: false,
    supervisorStatusAt: null,
    cortexStatusAt: null,
    cortexSeen: false,
    registeredClients: null,
    registeredClientsObservedAt: null,
    services: new Map(),        // Running services
    connected: false,
    crashed: new Map(),         // Crashed services (separate from running)
    tasks: [],
    backupRunDrawn: false,
    health: null,
    searchIndex: null,
    queues: {},                 // From supervisor.status
    schedules: [],              // From supervisor.status
    agents: new Map(),
    agentCount: 0,              // Quick count from cortex.status
    imports: new Map(),
    think: null,                // Think status snapshot (null when idle)
    thinkActive: false,         // Whether think is currently running
    serviceLogs: new Map(),     // service name -> array of {ts, stream, line}
    logFollow: true,            // Auto-scroll log viewport
    logsCollapsed: true,
    logLevelFilter: 'all',
    logCollapsedServices: new Map(),
    logErrorCount: 0,
    logTotalCount: 0,
    lastLogTs: null,
    lastAgentFinishTs: null,
    todayTokens: null,
    clients: new Map(),       // keyed by stream name
    recentErrors: [],
    agentErrorsOk: true,
    // G3-202: until /app/health/api/state answers, the error count is unknown.
    // Neither path below may paint a confident zero from an empty list.
    agentErrorsLoaded: false,
    recentErrorsFilter: null,
    pendingRecentErrorsFocus: false,
    pendingLogAnchor: null,
    localHost: null,
    hostCapabilities: null,
    deepLinkMode: false,
    lastLogFilter: null,        // Last rendered filter state for incremental append
    lastEventTs: null,           // Timestamp of last event from WebSocket
    unheard: new Set(),          // Parts of the journal not heard since live updates were lost
    unheardSince: null,          // When the stream carried on without them
  };

  const escapeHtml = (value) => window.AppServices.escapeHtml(value);

  // DOM elements
  const elements = {
    healthGlance: document.getElementById('healthGlance'),
    healthGlanceSentence: document.getElementById('healthGlanceSentence'),
    healthGlanceNote: document.getElementById('healthGlanceNote'),
    healthGlanceUnread: document.getElementById('healthGlanceUnread'),
    glanceErrorsValue: document.getElementById('glanceErrorsValue'),
    glanceErrorsLabel: document.getElementById('glanceErrorsLabel'),
    serviceDots: document.getElementById('serviceDots'),
    agentsValue: document.getElementById('agentsValue'),
    tasksValue: document.getElementById('tasksValue'),
    healthValue: document.getElementById('healthValue'),
    vitalsStatus: document.getElementById('vitalsStatus'),
    observeModeBadge: document.getElementById('observeModeBadge'),
    observeModeLabel: document.getElementById('observeModeLabel'),
    screencastStatus: document.getElementById('screencastStatus'),
    screencastDetail: document.getElementById('screencastDetail'),
    tmuxStatus: document.getElementById('tmuxStatus'),
    tmuxDetail: document.getElementById('tmuxDetail'),
    audioStatus: document.getElementById('audioStatus'),
    audioDetail: document.getElementById('audioDetail'),
    activityStatus: document.getElementById('activityStatus'),
    activityDetail: document.getElementById('activityDetail'),
    describeStatus: document.getElementById('describeStatus'),
    describeDetail: document.getElementById('describeDetail'),
    transcribeStatus: document.getElementById('transcribeStatus'),
    transcribeDetail: document.getElementById('transcribeDetail'),
    observeSourceNote: document.getElementById('observeSourceNote'),
    clientsCard: document.getElementById('clientsCard'),
    clientsGrid: document.getElementById('clientsGrid'),
    registeredClientsCard: document.getElementById('registeredClientsCard'),
    registeredClientsStrip: document.getElementById('registeredClientsStrip'),
    observeContent: document.getElementById('observeContent'),
    observeEmpty: document.getElementById('observeEmpty'),
    cortexSection: document.getElementById('cortexSection'),
    cortexGrid: document.getElementById('cortexGrid'),
    importerSection: document.getElementById('importerSection'),
    importerGrid: document.getElementById('importerGrid'),
    errorSummary: document.getElementById('errorSummary'),
    errorSummaryContent: document.getElementById('errorSummaryContent'),
    allQuietCard: document.getElementById('allQuietCard'),
    idleCardStats: document.getElementById('idleCardStats'),
    thinkCard: document.getElementById('thinkCard'),
    thinkInfo: document.getElementById('thinkInfo'),
    thinkProgress: document.getElementById('thinkProgress'),
    thinkAgents: document.getElementById('thinkAgents'),
    queuesSection: document.getElementById('queuesSection'),
    queuesValue: document.getElementById('queuesValue'),
    schedulesSection: document.getElementById('schedulesSection'),
    schedulesValue: document.getElementById('schedulesValue'),
    logsViewport: document.getElementById('logsViewport'),
    logServiceFilter: document.getElementById('logServiceFilter'),
    logLevelFilter: document.getElementById('logLevelFilter'),
    logStreamFilter: document.getElementById('logStreamFilter'),
    logFollowBtn: document.getElementById('logFollowBtn'),
    logClearBtn: document.getElementById('logClearBtn'),
    logErrorBadge: document.getElementById('logErrorBadge'),
    logsConnectionNote: document.getElementById('logsConnectionNote'),
    logsSummaryBadge: document.getElementById('logsSummaryBadge'),
    brainHealthStatus: document.getElementById('brainHealthStatus'),
    brainCheckBtn: document.getElementById('brainCheckBtn'),
    logsAnnouncer: document.getElementById('logsAnnouncer'),
    logsCollapseIndicator: document.getElementById('logsCollapseIndicator'),
    connectionIndicator: document.getElementById('connectionIndicator'),
    vitalsBar: document.querySelector('.vitals-bar'),
    logExportBtn: document.getElementById('logExportBtn'),
  };

  function renderCount(id, count, displayed = String(count)) {
    return window.JournalI18n.render(id, [
      ['count', displayed], ['quantity', window.JournalI18n.cardinalQuantity(count)]
    ]);
  }

  // What each read of the page last answered. `reading` alone says whether that
  // still holds, and whatever shows it asks there as it is drawn: the card, its
  // labels, the headline. An answer holds for three minutes, the time the work
  // list goes by, and then for as long as nothing has put it in doubt: a lost
  // link, or a later read without an answer. An error the journal answers with
  // ends it at once. What isn't known is null, and undefined until a first read
  // has ended.
  const readings = new Map();
  const HOLDS_MS = 180000;
  // A time of this page's own clock that is ahead of it is from before the clock
  // was set back. How long ago that was isn't known, so it is old.
  const isOld = (at, ms, now = Date.now()) => !(now >= at && now - at < ms);
  let turns = 0;
  const askNow = () => ({ turn: turns += 1, at: Date.now() });
  function readingOf(name) {
    if (!readings.has(name)) readings.set(name, { turn: 0, draw() {} });
    return readings.get(name);
  }
  function reading(name) {
    const { value, at, doubted } = readingOf(name);
    return value && doubted && isOld(at, HOLDS_MS) ? null : value;
  }

  // `draw` shows what a read answered or, given null, that it isn't known.
  function drawnBy(name, draw) {
    readingOf(name).draw = draw;
  }
  function drawReadings() {
    readings.forEach((last, name) => {
      const value = reading(name);
      // Once too old it stays so, wherever the clock is set to next.
      if (value === null) last.value = null;
      if (value === last.drawn) return;
      last.drawn = value;
      try {
        last.draw(value, last.error);
      } catch (error) {
        // What can't be drawn isn't known, and stops no other part.
        logHealthError(error, `${name} could not be drawn`);
        if (value) missed(name, error);
      }
    });
  }

  // An answer is as old as the asking, and one asked for since tells more. So
  // too for what the reply to a change says of a part: it was asked for at the
  // press. False when it came too late to be told, or was made on an earlier
  // visit to the page (`asked` is null).
  function inTurn(name, asked) {
    const last = readingOf(name);
    if (!asked || asked.turn < last.turn) return false;
    last.turn = asked.turn;
    return true;
  }
  function answered(name, value, asked = askNow()) {
    if (!inTurn(name, asked)) return false;
    Object.assign(readingOf(name), { value, at: asked.at, doubted: isOld(asked.at, HOLDS_MS), error: null });
    drawReadings();
    return true;
  }
  // `error` is what the read ended with. Without one, nothing came.
  function missed(name, error = null) {
    const last = readingOf(name);
    const refused = error && window.readOutcome(error) !== 'transient';
    // Report the latest failure even when a slow or failed state read is
    // already showing its warning.
    if (name === 'state' && error && !last.error && last.drawn === null) last.drawn = undefined;
    Object.assign(last, { value: refused ? null : last.value ?? null, doubted: true, error });
    drawReadings();
  }

  // A read of the view's own. It is asked for anew, never shared with one that
  // may be from before a change, and one that ends after the view draws nothing.
  function readAnew(path, options) {
    return ctx.read(path, { ...options, fresh: true });
  }

  // Reads one part of the page. Whoever asks for it while it is out shares the
  // answer, and one asked for earlier never replaces a later one. One that is out
  // for ten seconds puts the last answer in doubt, too. Out for thirty, it counts
  // as missed until its answer comes.
  function readPart(name, path, take = (payload) => payload, options) {
    const last = readingOf(name);
    if (last.out) return last.out;
    const asked = askNow();
    const { turn } = asked;
    const timer = setTimeout(() => {
      if (turn < last.turn) return;
      last.doubted = true;
      drawReadings();
    }, 10000);
    setTimeout(() => { if (last.out === out) missed(name); }, 30000);
    if (!window.solContinuity.resting()) last.asked = true;
    const out = (async () => {
      let payload = null;
      try {
        payload = await readAnew(path, options);
        if (turn > last.turn) answered(name, take(payload), asked);
      } catch (error) {
        last.asked = false;
        // One asked for since tells more than this one's end.
        if (turn >= last.turn && (!last.out || last.out === out)) missed(name, error);
        // An answer without this part still tells a change what it asked.
        if (!payload) throw error;
      } finally {
        clearTimeout(timer);
        if (last.out === out) last.out = null;
      }
      settleOpen(payload);
      return payload;
    })();
    last.out = out;
    return out;
  }
  // From here on a read has to be asked for anew.
  function unshare() {
    readings.forEach((last) => { last.out = null; });
  }

  function readState() {
    return readPart('state', '/app/health/api/state');
  }

  // Settings lists the facets there are, and what is in the trash. Only they
  // say what became of a finding's file: the finding is also gone when something
  // else listed, moved, repaired or took back the file.
  const PROOFS = { facets: ['/app/settings/api/facets?all=true', 'facets'], trash: ['/app/settings/api/trash', 'items'] };
  async function withProof(state, proof) {
    const [saved, ...lists] = await Promise.all([state, ...proof.map(name => readAnew(PROOFS[name][0]).then(list => list[PROOFS[name][1]]))]);
    if (!lists.every(Array.isArray)) throw new Error('invalid settings list');
    return { ...saved, ...Object.fromEntries(proof.map((name, i) => [name, lists[i]])) };
  }

  // One change to the journal, sent once by this page. A browser can send it a
  // second time by itself, and the answer is then the second one's. So `refused`
  // leaves out what the journal says of a thing already gone, or in use: like a
  // lost reply, that takes a read. When the reply is lost, writes.js
  // looks for the change in what the journal holds. With `compare` that is read
  // as the change is sent, too, and `shown` is told of both reads: what was
  // there before the press doesn't speak for it. `proof` names the lists that
  // `shown` needs besides the state. `late` tells what became of the change
  // once the page has said that nobody knows. `asked` is the turn it was sent in.
  const sentIn = new Map();
  async function changeHealth(url, body, { method = 'POST', compare = false, proof = [], late, ...change }) {
    const sent = JSON.stringify(body);
    const { subject, check, shown } = change;
    let went = false;
    let before = null;
    let was = null;
    const look = async () => (await Promise.all([check(), before]))[0];
    const shows = (read) => (!compare || was !== null) && shown(read, was) === true;
    const told = (outcome) => ({ ...outcome, asked: sentIn.get(subject) ?? null });
    const outcome = await window.SolWrites.settle(ctx, {
      intent: `${url} ${sent}`,
      ...change,
      ...(check && { shown: shows, check: look }),
      late: late && ((answer) => {
        openChanges.delete(subject);
        late(told(answer));
      }),
      send: () => {
        went = true;
        openChanges.delete(subject);
        unshare();
        if (compare) before = check().then((read) => { was = read; }, () => {});
        sentIn.set(subject, askNow());
        return ctx.read(url, {
          method, headers: { 'Content-Type': 'application/json' }, body: sent, noAuthRedirect: true,
        }).finally(unshare);
      },
    });
    // The view went, so nothing of it draws or sends any more. What became of
    // the change reaches the owner as a notice (writes.js).
    if (ctx.disposed) return new Promise(() => {});
    if (outcome.state === 'unconfirmed' && check && went) {
      openChanges.set(subject, { shown: shows, proof, done: () => late({ state: 'saved' }) });
    }
    return told(outcome);
  }

  // The changes nobody could confirm. Every read of the page's own comes by
  // here. When it shows one, the page says so where it said that nobody knows,
  // and the next press starts afresh. The others keep their line.
  const openChanges = new Map();
  function settleOpen(read) {
    openChanges.forEach(async (change, subject) => {
      // The lists go with the state, not with every read.
      if (change.proof.length && !read?.integrity) return;
      try {
        if (!change.shown(change.proof.length ? await withProof(read, change.proof) : read)) return;
      } catch (error) {
        return; // The next read asks again.
      }
      if (openChanges.get(subject) !== change) return;
      openChanges.delete(subject);
      window.SolWrites.settled(ctx, subject);
      change.done();
    });
  }

  // What to say of a change that wasn't saved, or that nothing can vouch for.
  function unsavedText({ state, error }, fallback) {
    return window.SolWrites.unsettledText(state) || (error?.explained && error.serverMessage) || fallback;
  }

  // A timer's own work waits while the page is hidden, locked or cut off.
  function unlessResting(fn) {
    return () => { if (!window.solContinuity.resting()) fn(); };
  }

  // Opens another page. The router keeps this one until the journal answers.
  // For an address it doesn't take, this one stays while the link is lost,
  // because the other couldn't load.
  function openPage(href) {
    if (window.solRouter?.navigate?.(href) || window.appEvents.linkLost()) return;
    window.location.href = href;
  }

  // Parts of the journal whose live reports, still drawn, may be out of date.
  function unheard(part, live = state) {
    return Boolean(live.unheard?.has(part));
  }

  // An import is heard by its own events, whichever other one is reported.
  function importUnheard(imp, live = state) {
    return unheard('importer', live) || Boolean(live.unheardSince && (imp.lastSeen || 0) < live.unheardSince);
  }

  function logHealthError(error, context) {
    if (window.logError) {
      window.logError(error, { context });
    } else if (window.console && window.console.error) {
      window.console.error(error);
    }
  }

  function applyHealthCopy() {
    document.querySelectorAll('[data-health-copy]').forEach((element) => {
      const key = element.getAttribute('data-health-copy');
      if (!key || !Object.hasOwn(HEALTH_LOGS_COPY, key)) {
        logHealthError(new Error(`missing health copy key: ${key || ''}`), 'health copy render');
        return;
      }
      element.textContent = HEALTH_LOGS_COPY[key];
    });
  }

  async function getJson(path, options = {}) {
    return readAnew(path, options);
  }

  const backupSection = document.getElementById('backup');
  let backupReadPending = false;
  async function loadBackupStatus() {
    const section = backupSection;
    if (!section?.isConnected || document.hidden || backupReadPending) return;
    backupReadPending = true;
    const asked = askNow();
    const controller = new AbortController();
    const timeout = setTimeout(() => controller.abort(), 10000);
    try {
      const payload = await getJson('/app/backup/status', { signal: controller.signal });
      if (payload?.success !== true) throw Object.assign(new Error('invalid backup status'), { status: 200 });
      // A read started on a removed workspace cannot repaint its replacement.
      if (section.isConnected) answered('backup', payload, asked);
    } catch (error) {
      logHealthError(error, 'backup status fetch failed');
      if (section.isConnected) missed('backup', controller.signal.aborted ? null : error);
    } finally {
      clearTimeout(timeout);
      backupReadPending = false;
    }
  }

  drawnBy('backup', (snapshot, error) => {
    state.backupRunDrawn = window.BackupStatus.running?.() === true;
    state.backupView = window.BackupStatus.renderSummary(
      backupSection.querySelector('[data-backup-summary]'), snapshot, Number(error?.status) || 0);
    // The facts are dated records, so the last ones stay under a summary that
    // says the status is unavailable.
    if (snapshot || !readingOf('backup').at) {
      window.BackupStatus.renderFacts(backupSection.querySelector('[data-backup-facts]'), snapshot);
    }
    if (snapshot) {
      state.backupConfigured = snapshot.enabled === true;
      if (typeof drawIntegrity === 'function' && state.integrity) drawIntegrity();
    }
    updateStatusSummary();
  });

  function focusBackupDetails() {
    if (window.location.hash === '#backup' && backupSection?.isConnected) {
      backupSection.scrollIntoView({ block: 'start' });
    }
  }

  function focusIntegrityCard() {
    if (window.location.hash !== '#integrity') return;
    const section = document.getElementById('integrity');
    if (section?.isConnected) {
      section.scrollIntoView({ block: 'start' });
      section.focus?.({ preventScroll: true });
    }
  }

  // A link to anything under "technical details" opens it first: a closed fold
  // has nothing to scroll to. The status pane joins it once the page mounts.
  function openTechnicalDetails() {
    const fold = document.getElementById('technicalDetails');
    if (fold) fold.open = true;
  }

  function focusTechnicalDetails() {
    const target = document.getElementById(window.location.hash.slice(1));
    // The shell shows a version that needs you above the fold, so a link to
    // where it usually is waits for the shell to say which.
    const notice = target?.id === 'healthSystemDetails' ? document.getElementById('healthVersionNotice') : null;
    if (notice && !notice.dataset.placed) return;
    if (notice && !notice.hidden) {
      notice.scrollIntoView({ block: 'start' });
      return;
    }
    if (!target?.closest('#technicalDetails, #status-pane')) return;
    openTechnicalDetails();
    target.scrollIntoView({ block: 'start' });
  }

  // Follows the address to a part of this page. A list that isn't drawn yet
  // opens as it is drawn.
  function followHash() {
    const id = window.location.hash.slice(1);
    const target = document.getElementById(id);
    if (id === 'backup') focusBackupDetails();
    else if (id === 'integrity') focusIntegrityCard();
    else if (id === 'processingHolds') { if (target && !target.hidden) openHeldWork(); }
    else if (id.startsWith('focus=')) focusRecentErrors();
    else if (target?.closest('#technicalDetails, #status-pane')) focusTechnicalDetails();
    else target?.scrollIntoView({ block: 'start' });
  }

  // The shell puts a page it opens at its top once the page says it is ready, so
  // a link to a part of it is followed after that. A back is put where it was.
  // So is a page the owner is back on from the menu or the return button.
  const kept = ctx.place;
  const cameBack = Boolean(kept) || window.solRouter?.arrival?.() === 'pop';
  let landed = cameBack;
  function landOnce() {
    if (landed) return;
    landed = true;
    setTimeout(followHash, 0);
  }

  // The same link pressed again only goes there again. To the shell it would be
  // this page, opened anew.
  const page = document.querySelector('.health-dashboard');
  if (page) ctx.on(page, 'click', (event) => {
    if (event.defaultPrevented || event.button || event.metaKey || event.ctrlKey || event.shiftKey || event.altKey) return;
    const link = event.target?.closest?.('a[href]');
    if (!link || !window.location.hash || link.href !== window.location.href) return;
    event.preventDefault();
    followHash();
  });

  const SPEECH_SETUP_COPY = {
    waiting: {
      state: window.JournalI18n.render('journal.window.health.speech.setup.copy.state.waiting.for.setup'),
      explanation: window.JournalI18n.render('journal.window.health.speech.setup.copy.explanation.setup.hasn.t.started.yet'),
      summary: window.JournalI18n.render('journal.window.health.speech.setup.copy.summary.setup.details'),
    },
    downloading: {
      state: window.JournalI18n.render('journal.window.health.speech.setup.copy.state.downloading'),
      explanation: null,
      summary: window.JournalI18n.render('journal.window.health.speech.setup.copy.summary.setup.details'),
    },
    verifying: {
      state: window.JournalI18n.render('journal.window.health.speech.setup.copy.state.checking.the.download'),
      explanation: null,
      summary: window.JournalI18n.render('journal.window.health.speech.setup.copy.summary.setup.details'),
    },
    installing: {
      state: window.JournalI18n.render('journal.window.health.speech.setup.copy.state.installing'),
      explanation: null,
      summary: window.JournalI18n.render('journal.window.health.speech.setup.copy.summary.setup.details'),
    },
    paused: {
      state: window.JournalI18n.render('journal.window.health.speech.setup.copy.state.setup.paused'),
      explanation: window.JournalI18n.render('journal.window.health.speech.setup.copy.explanation.setup.was.cancelled'),
      summary: window.JournalI18n.render('journal.window.health.speech.setup.copy.summary.show.recovery.steps'),
    },
    cooling: {
      state: window.JournalI18n.render('journal.window.health.speech.setup.copy.state.setup.couldn.t.finish'),
      explanation: window.JournalI18n.render('journal.window.health.speech.setup.copy.explanation.automatic.setup.is.waiting.to.try'),
      summary: window.JournalI18n.render('journal.window.health.speech.setup.copy.summary.show.recovery.steps'),
    },
    attention: {
      state: window.JournalI18n.render('journal.window.health.speech.setup.copy.state.setup.needs.attention'),
      explanation: window.JournalI18n.render('journal.window.health.speech.setup.copy.explanation.local.speech.recognition.isn.t.ready'),
      summary: window.JournalI18n.render('journal.window.health.speech.setup.copy.summary.show.recovery.steps'),
    },
    unavailable: {
      state: window.JournalI18n.render('journal.window.health.speech.setup.copy.state.status.unavailable'),
      explanation: window.JournalI18n.render('journal.window.health.speech.setup.copy.explanation.speech.recognition.setup.couldn.t.be'),
      summary: window.JournalI18n.render('journal.window.health.speech.setup.copy.summary.setup.details'),
    },
  };

  function validSpeechSetup(payload) {
    if (!payload || typeof payload !== 'object' || Array.isArray(payload)
        || typeof payload.applicable !== 'boolean' || typeof payload.visible !== 'boolean') return false;
    if (!payload.visible) return payload.state == null && payload.tone == null;
    const nullableText = value => value == null || typeof value === 'string';
    const nullableBytes = value => value == null || (Number.isSafeInteger(value) && value >= 0);
    return payload.applicable && typeof payload.state === 'string'
      && Object.hasOwn(SPEECH_SETUP_COPY, payload.state)
      && ['neutral', 'calm', 'attention', 'unavailable'].includes(payload.tone)
      && nullableBytes(payload.bytes_received) && nullableBytes(payload.bytes_total)
      && nullableText(payload.cause) && nullableText(payload.command)
      && typeof payload.recovery_representable === 'boolean'
      && (payload.command == null || (payload.recovery_representable && payload.state !== 'unavailable'));
  }

  function formatSpeechBytes(bytes) {
    if (typeof bytes !== 'number' || !Number.isFinite(bytes) || bytes < 0) return '';
    const units = ['B', 'KB', 'MB', 'GB', 'TB'];
    let val = bytes;
    let idx = 0;
    while (val >= 1000 && idx < units.length - 1) {
      val /= 1000;
      idx += 1;
    }
    return idx === 0 ? `${val} B` : `${window.JournalI18n.decimal(val, 1)} ${units[idx]}`;
  }

  function clearSpeechBytes() {
    const bytesEl = document.getElementById('speechSetupBytes');
    if (bytesEl) {
      bytesEl.hidden = true;
      bytesEl.textContent = '';
      bytesEl.removeAttribute('data-received');
      bytesEl.removeAttribute('data-total');
    }
  }

  function hideSpeechSetup() {
    const setupEl = document.getElementById('speechSetup');
    if (!setupEl) return;
    if (document.activeElement?.closest('#speechSetup') === setupEl) {
      const target = document.querySelector('#brain .card-title') || document.getElementById('brainHealthStatus');
      if (target) {
        target.setAttribute('tabindex', '-1');
        target.focus({ preventScroll: true });
      }
    }
    setupEl.hidden = true;
    setupEl.removeAttribute('data-state');
    setupEl.classList.remove(
      'speech-setup-tone-neutral',
      'speech-setup-tone-calm',
      'speech-setup-tone-attention',
      'speech-setup-tone-unavailable'
    );
    clearSpeechBytes();
  }

  function renderSpeechSetup(payload) {
    const brainCard = document.getElementById('brain');
    const setupEl = document.getElementById('speechSetup');
    if (!brainCard || !setupEl) return;

    const mediaBacklog = document.getElementById('mediaBacklogLine');
    if (mediaBacklog && mediaBacklog.parentNode === brainCard) {
      if (setupEl.nextSibling !== mediaBacklog) {
        brainCard.insertBefore(setupEl, mediaBacklog);
      }
    }

    setupEl.hidden = false;
    if (payload.state) {
      setupEl.setAttribute('data-state', payload.state);
    } else {
      setupEl.removeAttribute('data-state');
    }

    setupEl.classList.remove(
      'speech-setup-tone-neutral',
      'speech-setup-tone-calm',
      'speech-setup-tone-attention',
      'speech-setup-tone-unavailable'
    );
    if (payload.tone) {
      setupEl.classList.add(`speech-setup-tone-${payload.tone}`);
    }

    const copy = SPEECH_SETUP_COPY[payload.state] || {
      state: payload.state || '',
      explanation: null,
      summary: window.JournalI18n.render('journal.window.health.status.setup.details'),
    };

    const stateEl = document.getElementById('speechSetupState');
    if (stateEl && stateEl.textContent !== copy.state) {
      stateEl.textContent = copy.state;
    }

    const expEl = document.getElementById('speechSetupExplanation');
    if (expEl) {
      if (copy.explanation) {
        expEl.hidden = false;
        expEl.textContent = copy.explanation;
      } else {
        expEl.hidden = true;
        expEl.textContent = '';
      }
    }

    const bytesEl = document.getElementById('speechSetupBytes');
    if (bytesEl) {
      const hasReceived = typeof payload.bytes_received === 'number';
      const hasTotal = typeof payload.bytes_total === 'number';
      if (hasReceived || hasTotal) {
        bytesEl.hidden = false;
        if (hasReceived) bytesEl.setAttribute('data-received', String(payload.bytes_received));
        else bytesEl.removeAttribute('data-received');
        if (hasTotal) bytesEl.setAttribute('data-total', String(payload.bytes_total));
        else bytesEl.removeAttribute('data-total');

        if (hasReceived && hasTotal) {
          bytesEl.textContent = window.JournalI18n.render('journal.window.health.speech.setup.download.bytes', [['received', String(formatSpeechBytes(payload.bytes_received))], ['total', String(formatSpeechBytes(payload.bytes_total))]]);
        } else if (hasReceived) {
          bytesEl.textContent = formatSpeechBytes(payload.bytes_received);
        } else {
          bytesEl.textContent = formatSpeechBytes(payload.bytes_total);
        }
      } else {
        bytesEl.hidden = true;
        bytesEl.textContent = '';
        bytesEl.removeAttribute('data-received');
        bytesEl.removeAttribute('data-total');
      }
    }

    const summaryEl = document.getElementById('speechSetupSummary');
    if (summaryEl && summaryEl.textContent !== copy.summary) {
      summaryEl.textContent = copy.summary;
    }

    const causeEl = document.getElementById('speechSetupCause');
    const hasCause = typeof payload.cause === 'string' && payload.cause.trim().length > 0;
    if (causeEl) {
      if (hasCause) {
        causeEl.hidden = false;
        causeEl.textContent = payload.cause;
      } else {
        causeEl.hidden = true;
        causeEl.textContent = '';
      }
    }

    const instructionEl = document.getElementById('speechSetupInstruction');
    const commandWrapper = document.getElementById('speechSetupCommandWrapper');
    const commandEl = document.getElementById('speechSetupCommand');
    const hasCommand = payload.recovery_representable && payload.state !== 'unavailable'
      && typeof payload.command === 'string' && payload.command.trim().length > 0;
    if (hasCommand) {
      if (instructionEl) instructionEl.hidden = false;
      if (commandWrapper) commandWrapper.hidden = false;
      if (commandEl) {
        commandEl.hidden = false;
        commandEl.textContent = payload.command;
      }
    } else {
      if (instructionEl) instructionEl.hidden = true;
      if (commandWrapper) commandWrapper.hidden = true;
      if (commandEl) {
        commandEl.hidden = true;
        commandEl.textContent = '';
      }
    }
    const detailsEl = document.getElementById('speechSetupDetails');
    if (detailsEl) {
      if (!hasCause && !hasCommand && document.activeElement?.closest('#speechSetupDetails') === detailsEl && stateEl) {
        stateEl.setAttribute('tabindex', '-1');
        stateEl.focus({ preventScroll: true });
      }
      detailsEl.hidden = !hasCause && !hasCommand;
    }
  }

  let speechReadPending = false;
  let speechApplicableLatched = document.getElementById('speechSetup')?.dataset.applicable === 'true';
  let speechAttempt = 0;

  function speechSetupUnknown() {
    clearSpeechBytes();
    if (!speechApplicableLatched) {
      hideSpeechSetup();
      return;
    }
    renderSpeechSetup({
      applicable: true,
      visible: true,
      state: 'unavailable',
      tone: 'unavailable',
      bytes_received: null,
      bytes_total: null,
      cause: null,
      recovery_representable: false,
      command: null,
    });
  }

  drawnBy('speech-setup', (payload) => {
    if (!payload) {
      speechSetupUnknown();
      return;
    }
    speechApplicableLatched = payload.applicable;
    if (!payload.applicable || payload.visible === false) hideSpeechSetup();
    else renderSpeechSetup(payload);
  });

  async function loadSpeechSetup() {
    if (state.hostCapabilities?.terminal_speech_setup === false) {
      speechApplicableLatched = false;
      hideSpeechSetup();
      return;
    }
    const card = document.getElementById('brain');
    if (!card?.isConnected || document.hidden || speechReadPending) return;
    speechReadPending = true;
    const attempt = ++speechAttempt;
    let settled = false;
    const controller = new AbortController();
    const timeout = setTimeout(() => {
      if (settled || attempt !== speechAttempt) return;
      settled = true;
      controller.abort();
      speechReadPending = false;
      if (card.isConnected) missed('speech-setup');
    }, 10000);

    try {
      const asked = askNow();
      const payload = await getJson('/app/health/api/speech-setup', { signal: controller.signal });
      if (settled || attempt !== speechAttempt) return;
      if (!card.isConnected) return;

      if (!validSpeechSetup(payload)) {
        throw new Error('invalid speech-setup payload');
      }

      settled = true;
      clearTimeout(timeout);
      speechReadPending = false;
      answered('speech-setup', payload, asked);
    } catch (error) {
      if (settled || attempt !== speechAttempt) return;
      settled = true;
      clearTimeout(timeout);
      speechReadPending = false;
      if (!card.isConnected) return;
      logHealthError(error, 'speech setup fetch failed');
      missed('speech-setup', error);
    } finally {
      clearTimeout(timeout);
      if (attempt === speechAttempt && !settled) {
        speechReadPending = false;
      }
    }
  }

  async function loadLocalPrograms() {
    const section = document.getElementById('localPrograms');
    if (!section) return;
    await healthInfoReady;
    if (!state.localProgramsAvailable) { section.hidden = true; return; }
    await readPart('local-programs', '/app/health/api/local-programs').catch(() => {});
  }

  drawnBy('local-programs', (data) => {
    const section = document.getElementById('localPrograms');
    const host = section.querySelector('[data-local-programs]');
    const arriving = section.hidden;
    if (data) {
      host.replaceChildren();
      for (const item of data.items) {
        const row = document.createElement('p');
        const seenAt = window.JournalFormat?.relativeTimestamp ? window.JournalFormat.relativeTimestamp(item.last_seen * 1000) : new Date(item.last_seen * 1000).toLocaleString(window.JournalI18n?.formatLocale);
        row.textContent = window.JournalI18n.render('journal.window.health.local.program.requests', [['program', item.program], ['count', String(item.count)], ['last_seen', seenAt], ['quantity', window.JournalI18n.cardinalQuantity(item.count)]]);
        host.appendChild(row);
      }
      if (!data.items.length) host.textContent = window.JournalI18n.render('journal.window.health.visible.text.none.since.this.journal.started');
    } else {
      // The last list stays, with the word that it may be out of date.
      if (!readingOf('local-programs').at) host.replaceChildren();
      const note = document.createElement('p');
      note.textContent = window.JournalI18n.render('journal.window.health.visible.text.this.list.could.not.be.read');
      host.appendChild(note);
    }
    section.hidden = false;
    if (arriving && !kept && window.location?.hash === '#localPrograms') focusTechnicalDetails();
  });

  function formatSpeechPacksBytes(bytes) {
    const n = Number(bytes);
    if (!Number.isFinite(n) || n < 0) return '';
    if (n === 0) return '0 MB';
    if (n >= 1e9) return `${window.JournalI18n.decimal(n / 1e9, 1)} GB`;
    if (n >= 1e6) return `${Math.round(n / 1e6)} MB`;
    if (n >= 1e3) return `${Math.round(n / 1e3)} KB`;
    return `${Math.round(n)} B`;
  }

  function validSpeechPacks(payload) {
    if (!payload || typeof payload !== 'object' || Array.isArray(payload)) return false;
    if (typeof payload.applicable !== 'boolean') return false;
    if (payload.applicable && typeof payload.visible !== 'boolean') return false;
    if (payload.items !== undefined && !Array.isArray(payload.items)) return false;
    return true;
  }

  let speechPacksReadPending = false;
  let speechPacksApplicableLatched = false;
  let speechPacksAttempt = 0;
  let speechPacksPollTimer = null;
  const speechPacksLastTransitions = new Map();

  function stopSpeechPacksPoller() {
    if (speechPacksPollTimer) {
      clearInterval(speechPacksPollTimer);
      speechPacksPollTimer = null;
    }
  }

  function syncSpeechPacksPoller(items) {
    // A read that failed doesn't say that a download has ended.
    if (Array.isArray(items) && items.length > 0 && items.every(item => item?.state === 'unknown')) return;
    const active = Array.isArray(items) && items.some(item =>
      item
      && (item.state === 'downloading'
        || item.state === 'verifying'
        || item.update_status === 'downloading'
        || item.update_status === 'verifying')
    );
    const card = document.getElementById('brain');
    if (active && card?.isConnected && !document.hidden) {
      if (!speechPacksPollTimer) {
        speechPacksPollTimer = setInterval(unlessResting(loadSpeechPacks), 3000);
      }
    } else {
      stopSpeechPacksPoller();
    }
  }

  function ensureSpeechPacksHost() {
    let host = document.getElementById('speechPacksStatus');
    if (!host) {
      const brainCard = document.getElementById('brain');
      if (!brainCard) return null;
      host = document.createElement('div');
      host.id = 'speechPacksStatus';
      host.hidden = true;
      const live = document.createElement('p');
      live.id = 'speechPacksLive';
      live.className = 'sr-only';
      live.setAttribute('role', 'status');
      live.setAttribute('aria-live', 'polite');
      live.setAttribute('aria-atomic', 'true');
      const list = document.createElement('div');
      list.id = 'speechPacksList';
      host.appendChild(live);
      host.appendChild(list);
      const speechSetupEl = document.getElementById('speechSetup');
      if (speechSetupEl && speechSetupEl.parentNode === brainCard) {
        brainCard.insertBefore(host, speechSetupEl.nextSibling);
      } else {
        brainCard.appendChild(host);
      }
    }
    return host;
  }

  function hideSpeechPacks() {
    stopSpeechPacksPoller();
    const host = document.getElementById('speechPacksStatus');
    if (!host) return;
    if (document.activeElement?.closest('#speechPacksStatus') === host) {
      const target = document.querySelector('#brain .card-title') || document.getElementById('brainHealthStatus');
      if (target) {
        target.setAttribute('tabindex', '-1');
        target.focus({ preventScroll: true });
      }
    }
    host.hidden = true;
    host.removeAttribute('data-overall-tone');
    const list = document.getElementById('speechPacksList');
    if (list) list.replaceChildren();
    speechPacksLastTransitions.clear();
  }

  function renderSpeechPackMarkup(target, id, args, tag, autonym) {
    const fence = '\uFDD0';
    const input = (args || []).map(([k, v]) => [k, typeof v === 'string' ? v.replaceAll(fence, fence + fence) : v]);
    input.push(['language', `${fence}0\uFDD1`]);
    const rendered = window.JournalI18n.render(id, input);
    const parts = [];
    const tokenRe = /\uFDD0(?:\uFDD0|(0)\uFDD1)/g;
    let pos = 0;
    for (const match of rendered.matchAll(tokenRe)) {
      if (match.index > pos) parts.push(document.createTextNode(rendered.slice(pos, match.index)));
      if (match[1] === undefined) {
        parts.push(document.createTextNode(fence));
      } else {
        const span = document.createElement('span');
        if (tag) span.setAttribute('lang', String(tag));
        span.textContent = String(autonym || tag || '');
        parts.push(span);
      }
      pos = match.index + match[0].length;
    }
    if (pos < rendered.length) parts.push(document.createTextNode(rendered.slice(pos)));
    target.replaceChildren(...parts);
  }

  function renderSpeechPacks(payload) {
    const brainCard = document.getElementById('brain');
    const host = ensureSpeechPacksHost();
    if (!brainCard || !host) return;

    const speechSetupEl = document.getElementById('speechSetup');
    const mediaBacklog = document.getElementById('mediaBacklogLine');
    if (speechSetupEl && speechSetupEl.parentNode === brainCard && speechSetupEl.nextSibling !== host) {
      brainCard.insertBefore(host, speechSetupEl.nextSibling);
    } else if (!speechSetupEl && mediaBacklog && mediaBacklog.parentNode === brainCard && host.nextSibling !== mediaBacklog) {
      brainCard.insertBefore(host, mediaBacklog);
    }

    const items = Array.isArray(payload.items) ? payload.items : [];
    if (!items.length) {
      hideSpeechPacks();
      return;
    }

    host.hidden = false;
    if (payload.overall_tone) host.setAttribute('data-overall-tone', payload.overall_tone);
    else host.removeAttribute('data-overall-tone');

    const listEl = document.getElementById('speechPacksList') || host;
    const liveEl = document.getElementById('speechPacksLive');
    const renderedRows = [];
    const announcedParts = [];
    const activeTags = new Set();

    for (const item of items) {
      if (!item || typeof item !== 'object') continue;
      const tag = String(item.tag || '');
      const autonym = String(item.autonym || tag);
      const itemState = String(item.state || 'unknown');
      const updateStatus = String(item.update_status || 'none');
      const tone = String(item.tone || 'neutral');
      const waitingCount = Number(item.waiting_count || 0);
      if (itemState === 'ready' && updateStatus === 'none') {
        continue;
      }
      if (itemState === 'not_installed_auto' && waitingCount === 0) {
        continue;
      }
      activeTags.add(tag);

      const row = document.createElement('div');
      row.className = `speech-packs-item speech-packs-tone-${tone}`;
      row.setAttribute('data-pack-tag', tag);
      row.setAttribute('data-pack-state', itemState);
      if (autonym) {
        row.setAttribute('role', 'group');
        row.setAttribute('aria-label', window.JournalI18n.render('journal.window.health.speech.packs.row.title', [['language', autonym]]));
      }
      if (updateStatus && updateStatus !== 'none') {
        row.setAttribute('data-update-status', updateStatus);
      }

      const stateP = document.createElement('p');
      stateP.className = 'speech-packs-state';
      stateP.setAttribute('data-role', 'pack-state');

      const expP = document.createElement('p');
      expP.className = 'speech-packs-explanation';
      expP.setAttribute('data-role', 'pack-explanation');
      let hasExplanation = false;
      let progressEl = null;
      const links = [];

      const received = Number(item.bytes_received || 0);
      const total = Number(item.bytes_total || 0);
      const complete = item.total_bytes_complete === true && total > 0;
      const isUpdateFailed = itemState === 'ready' && updateStatus === 'failed';
      const isUpdateMetered = itemState === 'ready' && updateStatus === 'metered_hold';
      const isActiveDownload = itemState === 'downloading'
        || (itemState === 'not_installed_auto' && waitingCount > 0)
        || (itemState === 'ready' && updateStatus === 'downloading');
      const isVerifying = itemState === 'verifying' || (itemState === 'ready' && updateStatus === 'verifying');

      let announceKey = '';
      if (isUpdateFailed) {
        renderSpeechPackMarkup(stateP, 'journal.window.health.speech.packs.state.update.failed', [], tag, autonym);
        renderSpeechPackMarkup(expP, 'journal.window.health.speech.packs.explanation.update.failed', [], tag, autonym);
        hasExplanation = true;
        announceKey = window.JournalI18n.render('journal.window.health.speech.packs.state.update.failed', [['language', autonym]]);
        links.push({ href: '/app/settings/#transcription', id: 'journal.window.health.speech.packs.open.settings', role: 'open-settings' });
      } else if (isUpdateMetered) {
        renderSpeechPackMarkup(stateP, 'journal.window.health.speech.packs.state.update.metered', [], tag, autonym);
        renderSpeechPackMarkup(expP, 'journal.window.health.speech.packs.explanation.update.metered', [], tag, autonym);
        hasExplanation = true;
        announceKey = window.JournalI18n.render('journal.window.health.speech.packs.state.update.metered', [['language', autonym]]);
        links.push({ href: '/app/settings/#transcription', id: 'journal.window.health.speech.packs.open.settings', role: 'open-settings' });
      } else if (isActiveDownload) {
        if (complete) {
          renderSpeechPackMarkup(stateP, 'journal.window.health.speech.packs.state.downloading', [], tag, autonym);
          const recStr = formatSpeechPacksBytes(received);
          const totStr = formatSpeechPacksBytes(total);
          expP.textContent = window.JournalI18n.render('journal.window.health.speech.setup.download.bytes', [['received', recStr], ['total', totStr]]);
          hasExplanation = true;
          progressEl = document.createElement('progress');
          progressEl.className = 'speech-packs-progress';
          progressEl.setAttribute('value', String(received));
          progressEl.setAttribute('max', String(total));
          progressEl.setAttribute('aria-label', window.JournalI18n.render('journal.window.health.speech.packs.state.downloading', [['language', autonym]]));
          progressEl.setAttribute('aria-valuetext', `${recStr} / ${totStr}`);
        } else if (received > 0) {
          renderSpeechPackMarkup(stateP, 'journal.window.health.speech.packs.state.downloading.received.only', [['received', formatSpeechPacksBytes(received)]], tag, autonym);
          progressEl = document.createElement('progress');
          progressEl.className = 'speech-packs-progress';
          progressEl.setAttribute('aria-label', window.JournalI18n.render('journal.window.health.speech.packs.state.downloading', [['language', autonym]]));
        } else {
          renderSpeechPackMarkup(stateP, 'journal.window.health.speech.packs.state.downloading', [], tag, autonym);
          progressEl = document.createElement('progress');
          progressEl.className = 'speech-packs-progress';
          progressEl.setAttribute('aria-label', window.JournalI18n.render('journal.window.health.speech.packs.state.downloading', [['language', autonym]]));
        }
        announceKey = window.JournalI18n.render('journal.window.health.speech.packs.state.downloading', [['language', autonym]]);
        links.push({ href: '/app/settings/#transcription', id: 'journal.window.health.speech.packs.open.settings', role: 'open-settings' });
      } else if (isVerifying) {
        renderSpeechPackMarkup(stateP, 'journal.window.health.speech.packs.state.verifying', [], tag, autonym);
        progressEl = document.createElement('progress');
        progressEl.className = 'speech-packs-progress';
        progressEl.setAttribute('aria-label', window.JournalI18n.render('journal.window.health.speech.packs.state.verifying', [['language', autonym]]));
        announceKey = window.JournalI18n.render('journal.window.health.speech.packs.state.verifying', [['language', autonym]]);
        links.push({ href: '/app/settings/#transcription', id: 'journal.window.health.speech.packs.open.settings', role: 'open-settings' });
      } else if (itemState === 'offline_retrying') {
        renderSpeechPackMarkup(stateP, 'journal.window.health.speech.packs.state.offline', [], tag, autonym);
        const saved = Number(item.resumable_bytes || item.bytes_received || 0);
        if (saved > 0) {
          expP.textContent = window.JournalI18n.render('journal.window.health.speech.packs.explanation.offline', [['saved', formatSpeechPacksBytes(saved)]]);
        } else {
          expP.textContent = window.JournalI18n.render('journal.window.health.speech.packs.explanation.offline.zero.saved');
        }
        hasExplanation = true;
        announceKey = window.JournalI18n.render('journal.window.health.speech.packs.state.offline', [['language', autonym]]);
        links.push({ href: '/app/settings/#transcription', id: 'journal.window.health.speech.packs.open.settings', role: 'open-settings' });
      } else if (itemState === 'metered_hold') {
        renderSpeechPackMarkup(stateP, 'journal.window.health.speech.packs.state.metered', [], tag, autonym);
        renderSpeechPackMarkup(expP, 'journal.window.health.speech.packs.explanation.metered', [], tag, autonym);
        hasExplanation = true;
        announceKey = window.JournalI18n.render('journal.window.health.speech.packs.state.metered', [['language', autonym]]);
        links.push({ href: '/app/settings/#transcription', id: 'journal.window.health.speech.packs.open.settings', role: 'open-settings' });
      } else if (itemState === 'not_installed_manual') {
        renderSpeechPackMarkup(stateP, 'journal.window.health.speech.packs.state.manual', [], tag, autonym);
        renderSpeechPackMarkup(expP, 'journal.window.health.speech.packs.explanation.manual', [], tag, autonym);
        hasExplanation = true;
        announceKey = window.JournalI18n.render('journal.window.health.speech.packs.state.manual', [['language', autonym]]);
        links.push({ href: '/app/settings/#transcription', id: 'journal.window.health.speech.packs.open.settings', role: 'open-settings' });
      } else if (itemState === 'suppressed') {
        renderSpeechPackMarkup(stateP, 'journal.window.health.speech.packs.state.suppressed', [], tag, autonym);
        renderSpeechPackMarkup(expP, 'journal.window.health.speech.packs.explanation.suppressed', [], tag, autonym);
        hasExplanation = true;
        announceKey = window.JournalI18n.render('journal.window.health.speech.packs.state.suppressed', [['language', autonym]]);
        links.push({ href: '/app/settings/#transcription', id: 'journal.window.health.speech.packs.open.settings', role: 'open-settings' });
      } else if (itemState === 'low_disk') {
        renderSpeechPackMarkup(stateP, 'journal.window.health.speech.packs.state.low.disk', [], tag, autonym);
        expP.textContent = window.JournalI18n.render('journal.window.health.speech.packs.explanation.low.disk', [
          ['required', formatSpeechPacksBytes(item.required_space_bytes || 0)],
          ['free', formatSpeechPacksBytes(item.free_space_bytes || 0)],
        ]);
        hasExplanation = true;
        announceKey = window.JournalI18n.render('journal.window.health.speech.packs.state.low.disk', [['language', autonym]]);
        links.push({ href: '/app/settings/#transcription', id: 'journal.window.health.speech.packs.open.settings', role: 'open-settings' });
      } else if (itemState === 'failed_integrity' || itemState === 'failed_runtime') {
        renderSpeechPackMarkup(stateP, 'journal.window.health.speech.packs.state.failed', [], tag, autonym);
        expP.textContent = window.JournalI18n.render('journal.window.health.speech.packs.explanation.failed');
        hasExplanation = true;
        announceKey = window.JournalI18n.render('journal.window.health.speech.packs.state.failed', [['language', autonym]]);
        links.push({ href: '/app/settings/#transcription', id: 'journal.window.health.speech.packs.open.settings', role: 'open-settings' });
      } else if (itemState === 'hosted_unavailable') {
        renderSpeechPackMarkup(stateP, 'journal.window.health.speech.packs.state.hosted.unavailable', [], tag, autonym);
        const canLocal = item.next_action === 'open_thinking';
        if (canLocal) {
          renderSpeechPackMarkup(expP, 'journal.window.health.speech.packs.explanation.hosted.unavailable.can.local', [], tag, autonym);
          links.push({ href: '/app/thinking/', id: 'journal.window.health.speech.packs.open.thinking', role: 'open-thinking' });
        } else {
          expP.textContent = window.JournalI18n.render('journal.window.health.speech.packs.explanation.hosted.unavailable.no.local');
        }
        hasExplanation = true;
        announceKey = window.JournalI18n.render('journal.window.health.speech.packs.state.hosted.unavailable', [['language', autonym]]);
      } else if (itemState === 'target_unsupported') {
        renderSpeechPackMarkup(stateP, 'journal.window.health.speech.packs.state.target.unsupported', [], tag, autonym);
        announceKey = window.JournalI18n.render('journal.window.health.speech.packs.state.target.unsupported', [['language', autonym]]);
      } else if (itemState === 'unsupported_language' || itemState === 'not_offered_yet') {
        renderSpeechPackMarkup(stateP, 'journal.window.health.speech.packs.state.unsupported.language', [], tag, autonym);
        renderSpeechPackMarkup(expP, itemState === 'not_offered_yet'
          ? 'journal.window.health.speech.packs.explanation.not.offered.yet'
          : 'journal.window.health.speech.packs.explanation.unsupported.language', [], tag, autonym);
        hasExplanation = true;
        announceKey = window.JournalI18n.render('journal.window.health.speech.packs.state.unsupported.language', [['language', autonym]]);
      } else if (autonym) {
        renderSpeechPackMarkup(stateP, 'journal.window.health.speech.packs.state.unknown', [], tag, autonym);
        renderSpeechPackMarkup(expP, 'journal.window.health.speech.packs.explanation.unknown', [], tag, autonym);
        hasExplanation = true;
        announceKey = window.JournalI18n.render('journal.window.health.speech.packs.state.unknown', [['language', autonym]]);
      } else {
        stateP.textContent = window.JournalI18n.render('journal.window.health.speech.packs.state.unknown.generic');
        expP.textContent = window.JournalI18n.render('journal.window.health.speech.packs.explanation.unknown.generic');
        hasExplanation = true;
        announceKey = window.JournalI18n.render('journal.window.health.speech.packs.state.unknown.generic');
      }

      row.appendChild(stateP);
      if (hasExplanation) row.appendChild(expP);
      if (progressEl) row.appendChild(progressEl);

      if (waitingCount > 0) {
        const waitP = document.createElement('p');
        waitP.className = 'speech-packs-waiting';
        waitP.setAttribute('data-role', 'pack-waiting');
        waitP.textContent = window.JournalI18n.render('journal.window.health.speech.packs.waiting', [
          ['count', window.JournalI18n.cardinalQuantity(waitingCount)],
        ]);
        row.appendChild(waitP);
        links.push({ href: '/app/memories/', id: 'journal.window.health.speech.packs.open.transcripts', role: 'open-transcripts' });
      }

      if (links.length > 0) {
        const linksDiv = document.createElement('div');
        linksDiv.className = 'speech-packs-links';
        for (const linkSpec of links) {
          const a = document.createElement('a');
          a.className = 'speech-packs-link';
          a.setAttribute('href', linkSpec.href);
          a.setAttribute('data-role', linkSpec.role);
          a.dataset.placePart = linkSpec.role;
          a.textContent = window.JournalI18n.render(linkSpec.id);
          linksDiv.appendChild(a);
        }
        row.appendChild(linksDiv);
      }

      const transitionToken = `${itemState}|${updateStatus}`;
      if (speechPacksLastTransitions.get(tag) !== transitionToken) {
        speechPacksLastTransitions.set(tag, transitionToken);
        if (announceKey) announcedParts.push(announceKey);
      }
      renderedRows.push(row);
    }

    if (renderedRows.length === 0) {
      hideSpeechPacks();
      return;
    }

    for (const prevTag of [...speechPacksLastTransitions.keys()]) {
      if (!activeTags.has(prevTag)) speechPacksLastTransitions.delete(prevTag);
    }

    listEl.replaceChildren(...renderedRows);
    if (liveEl && announcedParts.length > 0) {
      liveEl.textContent = announcedParts.join(' · ');
    }
    syncSpeechPacksPoller(items);
  }

  function speechPacksUnknown() {
    if (!speechPacksApplicableLatched) {
      hideSpeechPacks();
      return;
    }
    renderSpeechPacks({
      applicable: true,
      visible: true,
      overall_tone: 'unavailable',
      items: [{ tag: '', autonym: '', state: 'unknown', update_status: 'none', tone: 'unavailable', waiting_count: 0 }],
    });
  }

  drawnBy('speech-packs', (payload) => {
    if (!payload) {
      speechPacksUnknown();
      return;
    }
    speechPacksApplicableLatched = payload.applicable;
    if (!payload.applicable || payload.visible === false || !payload.items?.length) hideSpeechPacks();
    else renderSpeechPacks(payload);
  });

  async function loadSpeechPacks() {
    const card = document.getElementById('brain');
    if (!card?.isConnected || document.hidden || speechPacksReadPending) return;
    speechPacksReadPending = true;
    const attempt = ++speechPacksAttempt;
    let settled = false;
    const controller = new AbortController();
    const timeout = setTimeout(() => {
      if (settled || attempt !== speechPacksAttempt) return;
      settled = true;
      controller.abort();
      speechPacksReadPending = false;
      if (card.isConnected) missed('speech-packs');
    }, 10000);

    try {
      const asked = askNow();
      const payload = await getJson('/app/health/api/speech-packs', { signal: controller.signal });
      if (settled || attempt !== speechPacksAttempt) return;
      if (!card.isConnected) return;
      if (!validSpeechPacks(payload)) {
        throw new Error('invalid speech-packs payload');
      }
      settled = true;
      clearTimeout(timeout);
      speechPacksReadPending = false;
      answered('speech-packs', payload, asked);
    } catch (error) {
      if (settled || attempt !== speechPacksAttempt) return;
      settled = true;
      clearTimeout(timeout);
      speechPacksReadPending = false;
      if (!card.isConnected) return;
      const isNotFound = Number(error?.status) === 404 || String(error?.message || '').includes('404');
      if (isNotFound && !speechPacksApplicableLatched) {
        hideSpeechPacks();
        return;
      }
      logHealthError(error, 'speech packs fetch failed');
      missed('speech-packs', error);
    } finally {
      clearTimeout(timeout);
      if (attempt === speechPacksAttempt && !settled) {
        speechPacksReadPending = false;
      }
    }
  }

  function formatOcrPackBytes(bytes) {
    const n = Number(bytes);
    if (!Number.isFinite(n) || n < 0) return '';
    if (n === 0) return '0 MB';
    if (n >= 1e9) return `${window.JournalI18n.decimal(n / 1e9, 1)} GB`;
    if (n >= 1e8) return `${Math.round(n / 1e6)} MB`;
    if (n >= 1e6) return `${window.JournalI18n.decimal(n / 1e6, 1)} MB`;
    if (n >= 1e3) return `${Math.round(n / 1e3)} KB`;
    return `${Math.round(n)} B`;
  }

  function validOcrPackHealth(payload) {
    if (!payload || typeof payload !== 'object' || Array.isArray(payload)) return false;
    if (typeof payload.applicable !== 'boolean') return false;
    if (payload.applicable && typeof payload.visible !== 'boolean') return false;
    return true;
  }

  let ocrPackReadPending = false;
  let ocrPackApplicableLatched = false;
  let ocrPackLatchedLangTag = '';
  let ocrPackAttempt = 0;
  let ocrPackPollTimer = null;
  let ocrPackLastTransition = '';

  function stopOcrPackPoller() {
    if (ocrPackPollTimer) {
      clearInterval(ocrPackPollTimer);
      ocrPackPollTimer = null;
    }
  }

  function syncOcrPackPoller(state) {
    // A read that failed doesn't say that a download has ended.
    if (state === 'unknown') return;
    const active = state === 'downloading' || state === 'verifying';
    const card = document.getElementById('brain');
    if (active && card?.isConnected && !document.hidden) {
      if (!ocrPackPollTimer) {
        ocrPackPollTimer = setInterval(unlessResting(loadOcrPackHealth), 3000);
      }
    } else {
      stopOcrPackPoller();
    }
  }

  function ensureOcrPackHealthHost() {
    let host = document.getElementById('ocrPackHealthStatus');
    if (!host) {
      const brainCard = document.getElementById('brain');
      if (!brainCard) return null;
      host = document.createElement('div');
      host.id = 'ocrPackHealthStatus';
      host.hidden = true;
      const live = document.createElement('p');
      live.id = 'ocrPackHealthLive';
      live.className = 'sr-only';
      live.setAttribute('role', 'status');
      live.setAttribute('aria-live', 'polite');
      live.setAttribute('aria-atomic', 'true');
      const rowWrap = document.createElement('div');
      rowWrap.id = 'ocrPackHealthRow';
      host.appendChild(live);
      host.appendChild(rowWrap);
      const speechPacksEl = document.getElementById('speechPacksStatus');
      if (speechPacksEl && speechPacksEl.parentNode === brainCard) {
        brainCard.insertBefore(host, speechPacksEl.nextSibling);
      } else {
        brainCard.appendChild(host);
      }
    }
    return host;
  }

  function hideOcrPackHealth() {
    stopOcrPackPoller();
    const host = document.getElementById('ocrPackHealthStatus');
    if (!host) return;
    if (document.activeElement?.closest('#ocrPackHealthStatus') === host) {
      const target = document.querySelector('#brain .card-title') || document.getElementById('brainHealthStatus');
      if (target) {
        target.setAttribute('tabindex', '-1');
        target.focus({ preventScroll: true });
      }
    }
    host.hidden = true;
    const rowWrap = document.getElementById('ocrPackHealthRow');
    if (rowWrap) rowWrap.replaceChildren();
    ocrPackLastTransition = '';
  }

  function renderOcrPackHealth(payload) {
    const brainCard = document.getElementById('brain');
    const host = ensureOcrPackHealthHost();
    if (!brainCard || !host) return;

    const state = String(payload?.state || 'unknown');
    if (state === 'ready' || state === 'removed' || state === 'not_installed') {
      hideOcrPackHealth();
      return;
    }

    const tag = String(payload.language_tag || payload.pack_id || '');
    const autonym = String(payload.language_name || tag);
    const isCalm = state === 'downloading'
      || state === 'verifying'
      || state === 'waiting_metered'
      || state === 'offline';
    const toneClass = isCalm ? 'speech-packs-tone-calm' : 'speech-packs-tone-unavailable';

    const row = document.createElement('div');
    row.className = `speech-packs-item ${toneClass} ocr-pack-health-item`;
    row.setAttribute('role', 'group');
    row.setAttribute('data-ocr-pack-tag', tag);
    row.setAttribute('data-ocr-pack-state', state);
    if (autonym) {
      row.setAttribute('aria-label', window.JournalI18n.render('journal.window.health.ocr.packs.row.title', [['language', autonym]]));
    }

    const stateP = document.createElement('p');
    stateP.className = 'speech-packs-state';
    stateP.setAttribute('data-role', 'ocr-health-state');

    const expP = document.createElement('p');
    expP.className = 'speech-packs-explanation';
    expP.setAttribute('data-role', 'ocr-health-explanation');
    let hasExplanation = false;
    let progressEl = null;
    let announceText = '';

    const received = Number(payload?.downloaded_bytes || 0);
    const total = Number(payload?.total_bytes || payload?.size_bytes || 0);
    const saved = Number(payload?.resumable_bytes || received || 0);
    const autoDownload = payload?.auto_download !== false;

    if (state === 'downloading') {
      if (received > 0 && total > 0) {
        renderSpeechPackMarkup(stateP, 'journal.window.health.ocr.packs.state.downloading', [], tag, autonym);
        const recStr = formatOcrPackBytes(received);
        const totStr = formatOcrPackBytes(total);
        expP.textContent = window.JournalI18n.render('journal.window.health.speech.setup.download.bytes', [['received', recStr], ['total', totStr]]);
        hasExplanation = true;
        progressEl = document.createElement('progress');
        progressEl.className = 'speech-packs-progress';
        progressEl.setAttribute('value', String(received));
        progressEl.setAttribute('max', String(total));
        progressEl.setAttribute('aria-label', window.JournalI18n.render('journal.window.health.ocr.packs.state.downloading', [['language', autonym]]));
        progressEl.setAttribute('aria-valuetext', `${recStr} / ${totStr}`);
      } else if (received > 0) {
        renderSpeechPackMarkup(stateP, 'journal.window.health.ocr.packs.state.downloading.received.only', [['received', formatOcrPackBytes(received)]], tag, autonym);
        progressEl = document.createElement('progress');
        progressEl.className = 'speech-packs-progress';
        progressEl.setAttribute('aria-label', window.JournalI18n.render('journal.window.health.ocr.packs.state.downloading', [['language', autonym]]));
      } else {
        renderSpeechPackMarkup(stateP, 'journal.window.health.ocr.packs.state.downloading', [], tag, autonym);
        progressEl = document.createElement('progress');
        progressEl.className = 'speech-packs-progress';
        progressEl.setAttribute('aria-label', window.JournalI18n.render('journal.window.health.ocr.packs.state.downloading', [['language', autonym]]));
      }
      announceText = window.JournalI18n.render('journal.window.health.ocr.packs.state.downloading', [['language', autonym]]);
    } else if (state === 'verifying') {
      renderSpeechPackMarkup(stateP, 'journal.window.health.ocr.packs.state.verifying', [], tag, autonym);
      progressEl = document.createElement('progress');
      progressEl.className = 'speech-packs-progress';
      progressEl.setAttribute('aria-label', window.JournalI18n.render('journal.window.health.ocr.packs.state.verifying', [['language', autonym]]));
      announceText = window.JournalI18n.render('journal.window.health.ocr.packs.state.verifying', [['language', autonym]]);
    } else if (state === 'waiting_metered') {
      renderSpeechPackMarkup(stateP, 'journal.window.health.ocr.packs.state.waiting.metered', [], tag, autonym);
      expP.textContent = window.JournalI18n.render('journal.window.health.ocr.packs.explanation.waiting.metered');
      hasExplanation = true;
      announceText = window.JournalI18n.render('journal.window.health.ocr.packs.state.waiting.metered', [['language', autonym]]);
    } else if (state === 'offline') {
      if (!autoDownload) {
        renderSpeechPackMarkup(stateP, 'journal.window.health.ocr.packs.state.offline.manual', [], tag, autonym);
        expP.textContent = saved > 0
          ? window.JournalI18n.render('journal.window.health.ocr.packs.explanation.offline.manual', [['saved', formatOcrPackBytes(saved)]])
          : window.JournalI18n.render('journal.window.health.ocr.packs.explanation.offline.manual.zero.saved');
        announceText = window.JournalI18n.render('journal.window.health.ocr.packs.state.offline.manual', [['language', autonym]]);
      } else {
        renderSpeechPackMarkup(stateP, 'journal.window.health.ocr.packs.state.offline', [], tag, autonym);
        expP.textContent = saved > 0
          ? window.JournalI18n.render('journal.window.health.ocr.packs.explanation.offline', [['saved', formatOcrPackBytes(saved)]])
          : window.JournalI18n.render('journal.window.health.ocr.packs.explanation.offline.zero.saved');
        announceText = window.JournalI18n.render('journal.window.health.ocr.packs.state.offline', [['language', autonym]]);
      }
      hasExplanation = true;
    } else if (state === 'low_disk') {
      renderSpeechPackMarkup(stateP, 'journal.window.health.ocr.packs.state.low.disk', [], tag, autonym);
      const reqStr = formatOcrPackBytes(payload?.required_bytes ?? total);
      const hasFree = payload?.available_bytes != null && Number.isFinite(Number(payload.available_bytes));
      expP.textContent = hasFree
        ? window.JournalI18n.render('journal.window.health.ocr.packs.explanation.low.disk', [
            ['required', reqStr],
            ['free', formatOcrPackBytes(payload.available_bytes)],
          ])
        : window.JournalI18n.render('journal.window.health.ocr.packs.explanation.low.disk.unknown.free', [
            ['required', reqStr],
          ]);
      hasExplanation = true;
      announceText = window.JournalI18n.render('journal.window.health.ocr.packs.state.low.disk', [['language', autonym]]);
    } else if (state === 'failed') {
      renderSpeechPackMarkup(stateP, 'journal.window.health.ocr.packs.state.failed', [], tag, autonym);
      expP.textContent = window.JournalI18n.render('journal.window.health.ocr.packs.explanation.failed');
      hasExplanation = true;
      announceText = window.JournalI18n.render('journal.window.health.ocr.packs.state.failed', [['language', autonym]]);
    } else {
      renderSpeechPackMarkup(stateP, 'journal.window.health.ocr.packs.state.unknown', [], tag, autonym);
      renderSpeechPackMarkup(expP, 'journal.window.health.ocr.packs.explanation.unknown', [], tag, autonym);
      hasExplanation = true;
      announceText = window.JournalI18n.render('journal.window.health.ocr.packs.state.unknown', [['language', autonym]]);
    }

    row.appendChild(stateP);
    if (hasExplanation) row.appendChild(expP);
    if (progressEl) row.appendChild(progressEl);

    const linksDiv = document.createElement('div');
    linksDiv.className = 'speech-packs-links';
    const settingsLink = document.createElement('a');
    settingsLink.className = 'speech-packs-link';
    settingsLink.setAttribute('href', '/app/settings/#profile');
    settingsLink.setAttribute('data-role', 'open-profile-settings');
    settingsLink.dataset.placePart = 'open-profile-settings';
    settingsLink.textContent = window.JournalI18n.render('journal.window.health.ocr.packs.open.settings');
    linksDiv.appendChild(settingsLink);
    row.appendChild(linksDiv);

    const rowWrap = document.getElementById('ocrPackHealthRow') || host;
    rowWrap.replaceChildren(row);
    host.hidden = false;

    const transitionToken = `${tag}|${state}`;
    const liveEl = document.getElementById('ocrPackHealthLive');
    if (liveEl && ocrPackLastTransition !== transitionToken) {
      ocrPackLastTransition = transitionToken;
      if (announceText) liveEl.textContent = announceText;
    }
    syncOcrPackPoller(state);
  }

  function ocrPackUnknown() {
    if (!ocrPackApplicableLatched) {
      hideOcrPackHealth();
      return;
    }
    renderOcrPackHealth({
      applicable: true,
      visible: true,
      language_tag: ocrPackLatchedLangTag || 'hi',
      state: 'unknown',
    });
  }

  drawnBy('ocr-packs', (payload) => {
    if (!payload) {
      ocrPackUnknown();
      return;
    }
    ocrPackApplicableLatched = payload.applicable;
    if (!payload.applicable) ocrPackLatchedLangTag = '';
    else if (payload.language_tag) ocrPackLatchedLangTag = String(payload.language_tag);
    if (!payload.applicable || payload.visible === false) hideOcrPackHealth();
    else renderOcrPackHealth(payload);
  });

  async function loadOcrPackHealth() {
    const card = document.getElementById('brain');
    if (!card?.isConnected || document.hidden || ocrPackReadPending) return;
    ocrPackReadPending = true;
    const attempt = ++ocrPackAttempt;
    let settled = false;
    const controller = new AbortController();
    const timeout = setTimeout(() => {
      if (settled || attempt !== ocrPackAttempt) return;
      settled = true;
      controller.abort();
      ocrPackReadPending = false;
      if (card.isConnected) missed('ocr-packs');
    }, 10000);

    try {
      const asked = askNow();
      const payload = await getJson('/app/health/api/ocr-packs', { signal: controller.signal });
      if (settled || attempt !== ocrPackAttempt) return;
      if (!card.isConnected) return;
      if (!validOcrPackHealth(payload)) {
        throw new Error('invalid ocr-packs payload');
      }
      settled = true;
      clearTimeout(timeout);
      ocrPackReadPending = false;
      answered('ocr-packs', payload, asked);
    } catch (error) {
      if (settled || attempt !== ocrPackAttempt) return;
      settled = true;
      clearTimeout(timeout);
      ocrPackReadPending = false;
      if (!card.isConnected) return;
      const isNotFound = Number(error?.status) === 404 || String(error?.message || '').includes('404');
      if (isNotFound && !ocrPackApplicableLatched) {
        hideOcrPackHealth();
        return;
      }
      logHealthError(error, 'ocr packs fetch failed');
      missed('ocr-packs', error);
    } finally {
      clearTimeout(timeout);
      if (attempt === ocrPackAttempt && !settled) {
        ocrPackReadPending = false;
      }
    }
  }

  function refreshStatusReads() {
    loadLocalPrograms();
    loadRegisteredClients();
    loadBackupStatus();
    loadSpeechSetup();
    loadSpeechPacks();
    loadOcrPackHealth();
    // These two are renewed well before their last answer is too old to show, so
    // that a slow one has the time to come.
    const due = ({ doubted, at }) => doubted || isOld(at, 75000);
    if (due(readingOf('brain'))) loadHealthInfo();
    if (due(readingOf('state'))) loadHealthState();
  }

  function clearHealthStateError() {
    const errorHost = document.querySelector('[data-health-state-error]');
    if (!errorHost) return;
    errorHost.hidden = true;
    errorHost.textContent = '';
  }

  function renderHealthStateError(error) {
    if (error) logHealthError(error, 'health state fetch failed');
    const errorHost = document.querySelector('[data-health-state-error]');
    if (!errorHost) return;
    errorHost.hidden = false;
    if (window.SurfaceState) {
      errorHost.innerHTML = window.SurfaceState.error({
        heading: window.JournalI18n.render('journal.window.health.heading.status.state.couldn.t.be.loaded'),
        desc: window.CONVEY_COPY?.RELOAD_HINT || window.JournalI18n.render('journal.window.health.window.explanation.reload.to.try.again'),
        retry: true,
        retryLabel: window.JournalI18n.render('journal.window.health.button.label.try.again'),
        detail: error,
        headingLevel: 'h3'
      });
    } else {
      errorHost.innerHTML = `<button type="button" class="surface-state-retry">${window.JournalI18n.renderHtml('journal.window.health.button.label.try.again')}</button>`;
    }
    const retry = errorHost.querySelector('.surface-state-retry');
    retry?.addEventListener('click', async () => {
      // A slow read is still in flight. Keep the warning until it answers.
      // Replace the report details on a failed retry, without announcing
      // the same failure every minute on automatic refreshes.
      readingOf('state').error = null;
      window.SolFocus.setBusy(retry, true);
      try { await loadHealthState(); } finally { window.SolFocus.setBusy(retry, false); }
    });
  }

  // "1 day is still catching up" named no day and went nowhere. When the day is
  // known and it is the only thing outstanding, name it through the shared date
  // helper and link it; otherwise keep the sentence and point at the oldest.
  function renderBacklogVerdict(line, data, stuckCount) {
    const day = typeof data.oldest_pending_day === 'string' ? data.oldest_pending_day : '';
    const pending = Number(data.pending_days) || 0;
    state.backlogPendingDay = day;
    state.backlogPendingDays = pending;
    const label = day ? window.JournalFormat.day(day) : '';
    if (!day || !label) {
      line.textContent = data.scope ? window.JournalI18n.render('journal.window.health.backlog.verdict.scoped', [['scope', data.scope], ['verdict', data.verdict || '']]) : data.verdict || '';
      return;
    }
    // The link leads to what is holding the work, chosen when it is clicked:
    // the held-work list arrives over the status stream after this renders.
    const link = document.createElement('a');
    link.className = 'backlog-verdict-day';
    // A single day is named, so with nothing held the link opens that day's runs.
    const namesDay = pending === 1 && stuckCount === 0;
    link.href = namesDay ? `/app/thinking/#runs/${encodeURIComponent(day)}` : '#processingHolds';
    link.addEventListener('click', (event) => goToWaitingWork(event, namesDay));
    if (namesDay) {
      link.textContent = window.JournalI18n.render('journal.window.health.backlog.catching.up.day', [['day', String(label.replace(/^(Today|Yesterday|Tomorrow)$/, (word) => word.toLowerCase()))]]);
      drawLinkLine(line, link, link);
      return;
    }
    drawLinkLine(line, link, ...window.JournalI18n.renderMarkup('journal.window.health.backlog.verdict.with.waiting.link', [['verdict', data.verdict || '']], {elements: { waiting_link: link }}));
  }

  // A line that says the same again keeps its link, and with it focus.
  function drawLinkLine(line, link, ...parts) {
    const text = parts.map(part => part.textContent ?? part).join('');
    if (line.querySelector('a')?.href !== link.href || line.textContent !== text) line.replaceChildren(...parts);
  }

  function goToWaitingWork(event, namesDay = false) {
    const held = document.getElementById('processingHolds');
    const setAside = setAsideHolds();
    const pendingDay = state.backlogPendingDay || '';
    const pendingDays = Number(state.backlogPendingDays) || 0;
    const hasRelevantHold = queuedWorkHolds(state.heldWorkSnapshot).length > 0
      || (pendingDays === 1
        ? Boolean(pendingDay && setAside.some(hold => hold.day === pendingDay))
        : setAside.length > 0);
    if (held && !held.hidden && hasRelevantHold) {
      event?.preventDefault?.();
      openHeldWork();
      return;
    }
    if (namesDay) return;
    event?.preventDefault?.();
    document.getElementById('workProgress')?.scrollIntoView?.({ block: 'start' });
  }

  function renderBacklogState(backlogState, searchIndex) {
    const data = backlogState || {};
    backlogCopy = data.copy || {};
    const host = document.querySelector('[data-backlog-stuck-rows]');
    const rowsHost = host && host.querySelector('[data-backlog-rows]');
    const rows = Array.isArray(data.stuck_rows) ? data.stuck_rows : [];
    state.legacyHolds = rows;
    renderHeldWork();
    const verdictLine = document.querySelector('#backlogVerdict .backlog-verdict-line');
    if (verdictLine) renderBacklogVerdict(verdictLine, data, rows.length);
    // Before the nightly run's first chance: calm, not a warning (the day-0 rule).
    const verdictCard = document.getElementById('backlogVerdict');
    if (verdictCard) {
      verdictCard.hidden = false;
      const notYet = typeof data.not_yet === 'string' && data.not_yet.length > 0;
      verdictCard.classList.toggle('is-not-yet', notYet);
      // Anything short of a fresh, finished answer keeps the warning edge. A search
      // check going on behind a good answer isn't short of one: the line under it says so.
      verdictCard.classList.toggle('is-caught-up', !notYet && data.freshness?.state === 'fresh'
        && data.degraded === false && !data.oldest_pending_day && !data.pending_days && rows.length === 0
        && !data.unfinished_activities?.activities && searchIndex?.state === 'ok'
        && !searchIndex.index?.edges_failed && !searchIndex.index?.retained_prune_guarded);
    }

    const unfinishedLine = document.querySelector('#backlogVerdict .backlog-unfinished-line');
    if (unfinishedLine) {
      const unfinished = data.unfinished_activities || {};
      const activities = Number(unfinished.activities) || 0;
      const dayCount = Number(unfinished.day_count) || 0;
      const oldestDay = typeof unfinished.oldest_day === 'string' ? unfinished.oldest_day : '';
      if (activities > 0 && oldestDay) {
        const label = window.JournalFormat ? window.JournalFormat.day(oldestDay) : oldestDay;
        const formattedDay = label.replace(/^(Today|Yesterday|Tomorrow)$/, (word) => word.toLowerCase());
        const available = dayCount > 1 ? backlogCopy.unfinished_template_many_days
          : dayCount === 1 && (activities === 1
            ? backlogCopy.unfinished_template_one : backlogCopy.unfinished_template_many_one_day);
        if (available) {
          const id = dayCount > 1 ? 'journal.window.stats.backlog.unfinished.multiple.days'
            : 'journal.window.stats.backlog.unfinished.one.day';
          const text = window.JournalI18n.render(id, [
            ['oldest_day', formattedDay], ['count', String(activities)],
            ['quantity', window.JournalI18n.cardinalQuantity(activities)]
          ]);
          const link = document.createElement('a');
          link.className = 'backlog-verdict-day';
          // The failed activity runs are in Thinking, not on the day's timeline.
          link.href = `/app/thinking/#runs/${encodeURIComponent(oldestDay)}`;
          link.dataset.placePart = 'oldest-day';
          link.textContent = text;
          drawLinkLine(unfinishedLine, link, link);
          unfinishedLine.hidden = false;
        } else {
          unfinishedLine.hidden = true;
          unfinishedLine.replaceChildren();
        }
      } else {
        unfinishedLine.hidden = true;
        unfinishedLine.replaceChildren();
      }
    }

    const searchLine = document.querySelector('#backlogVerdict .backlog-search-line');
    if (searchLine) {
      if (searchIndex && typeof searchIndex.text === 'string' && searchIndex.text.length > 0) {
        searchLine.textContent = searchIndex.text;
        const index = searchIndex.index;
        if (index) {
          const details = [];
          // Changes on their way and a nightly check that ran are how a working
          // journal looks: they're listed only when something is wrong.
          if (index.queued > 0 && searchIndex.state !== 'ok') details.push(renderCount('journal.window.health.search.queued', index.queued));
          if (index.failed_deletions > 0) details.push(renderCount('journal.window.health.search.removals', index.failed_deletions));
          if (index.check_overdue === true && Number.isFinite(index.last_finished_check_at_ms)) {
            const hours = Math.max(0, Math.floor((Date.now() - index.last_finished_check_at_ms) / 3600000));
            details.push(hours < 1 ? window.JournalI18n.render('journal.window.health.search.checked.recent')
              : renderCount('journal.window.health.search.checked.elapsed', hours));
            if (index.check_indexed > 0) details.push(renderCount('journal.window.health.search.checked.updated', index.check_indexed));
            if (index.check_removed > 0) details.push(renderCount('journal.window.health.search.checked.removed', index.check_removed));
          }
          if (index.refreshing_age_seconds != null) details.push(window.JournalI18n.render('journal.window.health.search.refresh', [['age', ageAgo(index.refreshing_age_seconds * 1000)]]));
          if (details.length) searchLine.textContent = window.JournalI18n.render('journal.window.health.search.summary.details', [['status', searchIndex.text], ['details', details.join('; ')]]);
        }
        searchLine.hidden = false;
      } else {
        searchLine.hidden = true;
        searchLine.textContent = '';
      }
    }

    const searchNote = document.querySelector('#backlogVerdict .backlog-search-note');
    if (searchNote) {
      const idx = searchIndex?.index;
      const notes = [];
      if (idx && idx.retained_prune_guarded === true) {
        const gone = Number(idx.gone_days);
        const indexed = Number(idx.indexed_days);
        if (Number.isFinite(gone) && gone > 0 && Number.isFinite(indexed) && indexed > 0) {
          notes.push(window.JournalI18n.render('journal.window.health.backlog.search.prune.guarded', [
            ['gone', String(gone)],
            ['indexed', String(indexed)],
            ['quantity', window.JournalI18n.cardinalQuantity(indexed)],
          ]));
        } else {
          notes.push(window.JournalI18n.render('journal.window.health.backlog.search.prune.guarded.generic'));
        }
      }
      if (idx && idx.edges_failed === true) {
        notes.push(window.JournalI18n.render('journal.window.health.backlog.search.edges.failed'));
      }
      if (notes.length > 0) {
        const link = document.createElement('a');
        link.href = '#integrity';
        link.textContent = `${window.JournalI18n.render('journal.window.health.backlog.search.review.integrity')} →`;
        drawLinkLine(searchNote, link, document.createTextNode(notes.join(' ') + ' '), link);
        searchNote.hidden = false;
      } else {
        searchNote.hidden = true;
        searchNote.replaceChildren();
      }
    }

    clearHealthStateError();

    if (host) host.hidden = true;
    if (rowsHost) rowsHost.replaceChildren();
  }

  function renderAgentErrorsState(agentErrors) {
    const data = agentErrors || {};
    const again = state.agentErrorsLoaded && state.agentErrorsOk === (data.ok !== false);
    state.agentErrorsOk = data.ok !== false;
    state.agentErrorsLoaded = true;
    seedAgentErrors(Array.isArray(data.items) ? data.items : [], again);
    if (elements.glanceErrorsValue) {
      // G3-202: a missing count is not zero. The glance may never paint a
      // confident '0 errors' before the real number lands.
      const reported = Number(data.count);
      elements.glanceErrorsValue.textContent = state.agentErrorsOk && Number.isFinite(reported)
        ? String(reported)
        : '—';
      elements.glanceErrorsValue.classList.toggle('has-errors', state.agentErrorsOk && reported > 0);
    }
    if (elements.glanceErrorsLabel) {
      elements.glanceErrorsLabel.textContent = data.label || window.JournalI18n.render('journal.window.health.visible.text.errors.today');
    }
    updateStatusSummary();
  }

  function renderMediaBacklog(media, failed) {
    const card = document.getElementById('brain');
    const existing = document.getElementById('mediaBacklogLine');
    if (!card) return;
    const count = Number(media?.not_sensed);
    const age = media?.refreshing_age_seconds;
    const checking = media?.state === 'checking';
    const lines = [];
    if (failed) lines.push(window.JournalI18n.render('journal.window.health.backlog.media.error'));
    else if (checking) lines.push(window.JournalI18n.render('journal.window.health.backlog.media.checking'));
    else if (Number.isFinite(count) && (count > 0 || age != null)) {
      lines.push(renderCount('journal.window.health.backlog.media.segments', count));
    }
    if (age != null) lines.push(window.JournalI18n.render('journal.window.health.backlog.media.refresh', [['age', ageAgo(age * 1000)]]));
    if (!lines.length) {
      existing?.remove();
      return;
    }
    const el = existing || document.createElement('p');
    el.id = 'mediaBacklogLine';
    el.className = 'brain-health-pending';
    if (failed || checking) el.dataset.state = failed ? 'error' : 'checking';
    else delete el.dataset.state;
    el.textContent = lines.join(' ');
    if (!existing) card.appendChild(el);
  }

  function loadMediaBacklog() {
    return readPart('media-backlog', '/app/health/api/media-backlog', undefined, { noAuthRedirect: true }).catch(() => {});
  }

  drawnBy('media-backlog', (payload) => {
    const media = payload?.segment_backlog;
    state.mediaChecking = media?.state === 'checking' || media?.refreshing_age_seconds != null;
    state.mediaFailed = !media || media.errors?.length > 0;
    renderMediaBacklog(media, state.mediaFailed);
    updateStatusSummary();
  });

  function renderWorkProgress(work) {
    const section = document.getElementById('workProgress');
    if (!section) return;
    state.work = work;
    renderHeldWork();
    const inventory = work?.inventory;
    const reach = section.querySelector('[data-work-reach]');
    const rows = section.querySelector('[data-work-bands]');
    let caughtUp = false;
    rows.replaceChildren();
    // The import band's own row says it once; the list doesn't repeat it.
    // A finished pass stays current until its next one is due, as on the journal.
    const fresh = inventory && Date.now() >= inventory.as_of_ms
      && Date.now() - Math.max(inventory.as_of_ms, inventory.next_pass_ms ?? inventory.as_of_ms) < 180000;
    const backfillShown = renderWorkBackfill(work, fresh);
    if (!inventory) {
      reach.textContent = window.JournalI18n.render('journal.window.health.visible.text.the.journal.has.not.finished.checking');
    } else {
      const fmtDay = sentenceDay;
      const range = inventory.oldest_day
        ? `${fmtDay(inventory.oldest_day)}–${fmtDay(inventory.newest_day)}`
        : window.JournalI18n.render('journal.window.health.status.no.recorded.days');
      const fmtInt = (value) => Number(value || 0).toLocaleString(window.JournalI18n.formatLocale);
      const args = [['checked', fmtInt(inventory.days_inspected)], ['total', fmtInt(inventory.days_total)],
        ['range', range], ['quantity', window.JournalI18n.cardinalQuantity(inventory.days_total)]];
      const uniqueUnreadable = [...new Set(inventory.unreadable || [])];
      const allInspectedWithUnreadable = fresh && !inventory.complete
        && inventory.days_total > 0
        && inventory.days_inspected === inventory.days_total
        && uniqueUnreadable.length > 0;
      const freshness = !fresh ? 'stale' : inventory.complete ? 'complete' : allInspectedWithUnreadable ? 'unreadable' : 'incomplete';
      if (allInspectedWithUnreadable) {
        const unreadableCount = uniqueUnreadable.length;
        args.push(['unreadable', fmtInt(unreadableCount)], ['unreadable_quantity', window.JournalI18n.cardinalQuantity(unreadableCount)]);
      } else {
        args.push(['checked_quantity', window.JournalI18n.cardinalQuantity(inventory.days_inspected)]);
      }
      if (!fresh) {
        const checkedAt = window.JournalFormat?.relativeTimestamp
          ? window.JournalFormat.relativeTimestamp(inventory.as_of_ms)
          : new Date(inventory.as_of_ms).toLocaleString(window.JournalI18n?.formatLocale);
        args.push(['checked_at', checkedAt]);
      }
      const unchecked = allInspectedWithUnreadable ? uncheckedDays(uniqueUnreadable, fmtDay) : '';
      caughtUp = fresh && Boolean(inventory.complete || unchecked) && Boolean(inventory.history?.caught_up_since)
        && nothingLeft(inventory) && !olderWorkPending(work?.backfill);
      reach.textContent = caughtUp
        ? [window.JournalI18n.render(setAsideHolds().length ? 'journal.window.health.work.done.aside' : 'journal.window.health.work.done',
          [['day', String(fmtDay(inventory.history.caught_up_since))]]), unchecked].filter(Boolean).join(' ')
        : unchecked
          ? [window.JournalI18n.render('journal.window.health.work.inspection.incomplete.days', [
            ['checked', fmtInt(inventory.days_inspected - uncheckedDayKeys(uniqueUnreadable).length)], ['total', fmtInt(inventory.days_total)],
            ['range', range], ['quantity', window.JournalI18n.cardinalQuantity(inventory.days_total)]]), unchecked].join(' ')
          : window.JournalI18n.render(`journal.window.health.work.inspection.${freshness}`, args);
      const names = [window.JournalI18n.render('journal.window.health.status.today'), window.JournalI18n.render('journal.window.health.window.explanation.your.requests.and.yesterday'), window.JournalI18n.render('journal.window.health.status.recent.days'), window.JournalI18n.render('journal.window.health.status.imports'), window.JournalI18n.render('journal.window.health.status.finishing.older.days'), window.JournalI18n.render('journal.window.health.status.updating.older.days')];
      inventory.bands.forEach((band, i) => {
        if (backfillShown && i === 3) return;
        const row = document.createElement('li');
        const args = [['band', names[i]], ['recordings_ready', fmtInt(band.segments_complete)],
          ['recordings_left', fmtInt(band.segments_owed)], ['outputs_ready', fmtInt(band.daily_units_complete)],
          ['outputs_left', fmtInt(band.daily_units_owed)],
          ['recordings_ready_quantity', window.JournalI18n.cardinalQuantity(band.segments_complete)],
          ['recordings_left_quantity', window.JournalI18n.cardinalQuantity(band.segments_owed)],
          ['outputs_ready_quantity', window.JournalI18n.cardinalQuantity(band.daily_units_complete)],
          ['outputs_left_quantity', window.JournalI18n.cardinalQuantity(band.daily_units_owed)]];
        const details = [];
        if (band.activities_owed) details.push(renderCount('journal.window.health.work.band.activities', band.activities_owed));
        if (band.owner_requests) details.push(renderCount('journal.window.health.work.band.owner.requests', band.owner_requests));
        // Pause holds every band from imports on, and those holds are the
        // owner's choice, not a permission they still owe.
        if (work?.backfill?.paused === true && i >= 3) {
          if (band.permission_held) details.push(window.JournalI18n.render('journal.window.health.work.band.paused'));
        } else if (band.permission_held) details.push(renderCount('journal.window.health.work.band.permission', band.permission_held));
        if (band.prerequisite_held) details.push(renderCount('journal.window.health.work.band.recordings', band.prerequisite_held));
        if (details.length) args.push(['details', details.join('; ')]);
        row.textContent = window.JournalI18n.render(details.length
          ? 'journal.window.health.work.band.progress.details' : 'journal.window.health.work.band.progress', args);
        rows.appendChild(row);
      });
    }
    const history = section.querySelector('[data-work-history]');
    const progress = inventory?.history;
    // Caught up is said once, above.
    history.hidden = !progress || caughtUp;
    history.textContent = '';
    if (progress && !caughtUp) {
      const count = value => Number(value).toLocaleString(window.JournalI18n?.formatLocale);
      const day = key => (typeof key === 'string' && /^\d{8}$/.test(key) && typeof window.JournalFormat?.day === 'function')
        ? window.JournalI18n.dateInSentence(window.JournalFormat.day(key))
        : new Date(Number(key.slice(0, 4)), Number(key.slice(4, 6)) - 1, Number(key.slice(6, 8)))
          .toLocaleDateString(window.JournalI18n?.formatLocale, { month: 'short', day: 'numeric', year: 'numeric' });
      const range = progress.caught_up_since
        ? window.JournalI18n.render('journal.window.health.history.caught.up.since', [['day', String(day(progress.caught_up_since))]])
        : inventory.oldest_day && inventory.oldest_day <= progress.through_day
          ? window.JournalI18n.render('journal.window.health.window.explanation.older.history.is.still.catching.up') : window.JournalI18n.render('journal.window.health.window.explanation.no.older.history.to.check');
      const left = [['segments', progress.segments_owed], ['outputs', progress.daily_units_owed]].filter(([, owed]) => owed > 0)
        .map(([kind, owed]) => window.JournalI18n.render(`journal.window.health.history.left.${kind}`,
          [['count', count(owed)], ['quantity', window.JournalI18n.cardinalQuantity(owed)]]));
      const parts = [range, ...left];
      if (fresh && progress.net_per_hour > 0) parts.push(window.JournalI18n.render('journal.window.health.history.rate.hourly', [['rate', String(progress.net_per_hour.toLocaleString(window.JournalI18n?.formatLocale, { maximumSignificantDigits: 3 }))]]));
      history.textContent = window.JournalI18n.render(fresh ? 'journal.window.health.history.summary.current'
        : 'journal.window.health.history.summary.stale', [['metrics', parts.join(' · ')], ['through_day', day(progress.through_day)]]);
      if (left.length) history.textContent += ' ' + window.JournalI18n.render('journal.window.health.history.left.excluded');
      // No older history and none left: there is nothing to say.
      history.hidden = parts.length === 1 && !progress.caught_up_since && !(inventory.oldest_day && inventory.oldest_day <= progress.through_day);
    }
    const cost = section.querySelector('[data-work-cost]');
    const older = inventory?.bands?.slice(4);
    const count = (key) => older?.reduce((total, band) => total + (band[key] || 0), 0);
    cost.textContent = older && fresh && inventory.complete
      ? window.JournalI18n.render('journal.window.health.history.cost.consent', [['recordings', String(count('segments_owed'))], ['day_outputs', String(count('daily_units_owed'))], ['activities', String(count('activities_owed'))]])
      : window.JournalI18n.render('journal.window.health.visible.text.finishing.older.recordings.and.day.updates');
    section.querySelector('[data-work-confirm]').hidden = !work?.confirmation_available || work.history_confirmed;
    const details = section.querySelector('[data-work-details]');
    const errors = [...new Set([...(work?.error ? [work.error] : inventory?.unreadable || []), ...(work?.retry_errors || [])])];
    details.hidden = errors.length === 0 && rows.children.length === 0;
    const errorText = details.querySelector('pre');
    errorText.textContent = errors.join('\n');
    errorText.hidden = errors.length === 0;
    const button = section.querySelector('[data-work-allow]');
    const confirmBox = section.querySelector('[data-work-allow-confirm]');
    const confirmBody = section.querySelector('[data-work-allow-confirm-body]');
    const confirmBtn = section.querySelector('[data-work-allow-confirm-btn]');
    const cancelBtn = section.querySelector('[data-work-allow-cancel-btn]');
    if (confirmBody) {
      const recordingsCount = count('segments_owed');
      const dayOutputsCount = count('daily_units_owed');
      confirmBody.textContent = older && fresh && inventory.complete && recordingsCount > 0 && dayOutputsCount > 0
        ? window.JournalI18n.render('journal.window.health.work.allow.confirm.body.counted', [
            ['recordings', String(recordingsCount)],
            ['day_outputs', String(dayOutputsCount)],
            ['recording_quantity', window.JournalI18n.cardinalQuantity(recordingsCount)],
            ['output_quantity', window.JournalI18n.cardinalQuantity(dayOutputsCount)],
          ])
        : window.JournalI18n.render('journal.window.health.work.allow.confirm.body.generic');
    }
    const submitAllowOlder = async () => {
      const pressed = confirmBtn || button;
      if (window.SolFocus.isBusy(pressed)) return;
      const result = section.querySelector('[data-work-action-result]');
      const tell = async (outcome) => {
        if (outcome.state === 'dropped') return;
        if (outcome.state !== 'saved') {
          result.textContent = unsavedText(outcome, window.JournalI18n.render('journal.window.health.visible.text.your.choice.could.not.be.saved'));
          return;
        }
        if (confirmBox) confirmBox.hidden = true;
        result.textContent = window.JournalI18n.render('journal.window.health.visible.text.older.work.is.allowed.to.use');
        if ('value' in outcome) await loadHealthState();
      };
      window.SolFocus.setBusy(pressed, true);
      result.hidden = false;
      result.textContent = window.JournalI18n.render('journal.window.health.visible.text.saving.your.choice');
      const outcome = await changeHealth('/app/settings/api/config', { section: 'processing', data: { history_confirmed: true } }, {
        method: 'PUT',
        subject: 'allow-older',
        kind: 'allow-older',
        repeatable: true,
        refused: ['missing_request_body', 'invalid_config_value', 'missing_required_field'],
        check: readState,
        shown: (saved) => saved?.work?.history_confirmed === true,
        late: tell,
      });
      window.SolFocus.setBusy(pressed, false);
      await tell(outcome);
    };
    if (confirmBox && confirmBtn && cancelBtn) {
      button.onclick = () => openAllowConfirm({ scroll: false });
      cancelBtn.onclick = () => {
        confirmBox.hidden = true;
        button.focus?.();
      };
      confirmBtn.onclick = submitAllowOlder;
    } else {
      button.onclick = submitAllowOlder;
    }
  }

  // Shows the allow-older-work confirm; never saves on its own. Without the
  // confirm markup it only brings the button into view.
  function openAllowConfirm({ scroll = true } = {}) {
    const section = document.getElementById('workProgress');
    if (!section) return;
    if (scroll) section.scrollIntoView?.({ block: 'start' });
    const confirmBox = section.querySelector('[data-work-allow-confirm]');
    const cancelBtn = section.querySelector('[data-work-allow-cancel-btn]');
    if (confirmBox && cancelBtn && section.querySelector('[data-work-allow-confirm-btn]')) {
      confirmBox.hidden = false;
      cancelBtn.focus?.();
    } else {
      section.querySelector('[data-work-allow]')?.focus?.();
    }
  }

  // Imports and older history (the import band) get their own calm progress
  // row, apart from anything that needs a hand, and a pause that leaves
  // recent days running. Returns whether the row is showing.
  function renderWorkBackfill(work, fresh) {
    const block = document.getElementById('workProgress')?.querySelector('[data-work-backfill]');
    if (!block) return false;
    const backfill = work?.backfill;
    const number = value => Math.max(0, Number(value) || 0);
    const paused = backfill?.paused === true;
    const emailPending = number(backfill?.email_exchanges_done) < number(backfill?.email_exchanges_total);
    const emailTotal = emailPending ? number(backfill.email_exchanges_total) : 0;
    const emailDone = emailPending ? number(backfill.email_exchanges_done) : 0;
    const segmentTotal = number(backfill?.landed_segments);
    const total = segmentTotal + emailTotal;
    const done = Math.min(number(backfill?.interpreted_segments), segmentTotal) + emailDone;
    // Shown while items are left or while paused, so the owner can resume.
    // Day outputs or activities left with no items stay in the band list.
    const shown = Boolean(backfill) && (paused || number(backfill.owed_segments) > 0 || emailPending);
    block.hidden = !shown;
    if (!shown) return false;
    block.classList.toggle('is-paused', paused);
    const bar = block.querySelector('[data-work-backfill-bar]');
    bar.hidden = total === 0;
    bar.setAttribute('aria-valuemax', String(total));
    bar.setAttribute('aria-valuenow', String(done));
    bar.querySelector('[data-work-backfill-fill]').style.width = total ? `${(done / total) * 100}%` : '0%';
    const args = [['done', done.toLocaleString(window.JournalI18n?.formatLocale)], ['total', total.toLocaleString(window.JournalI18n?.formatLocale)],
      ['quantity', window.JournalI18n.cardinalQuantity(total)]];
    block.querySelector('[data-work-backfill-line]').textContent = paused && total === 0
      ? window.JournalI18n.render('journal.window.health.work.backfill.paused.empty')
      : window.JournalI18n.render(paused ? 'journal.window.health.work.backfill.paused' : 'journal.window.health.work.backfill.progress', args);
    const waits = fresh && !paused && number(backfill.owed_segments) > 0 ? backfill.segment_waits : null;
    const gate = waits ? backfill.processing_wait : null;
    const visible = {
      daily: waits?.daily > 0 && !gate,
      retry: waits?.retry > 0,
      model: waits?.thinking_unavailable > 0 && backfill.model_missing === true,
      schedule: gate === 'needs_schedule',
      offhours: gate === 'off_hours',
      battery: gate === 'battery',
      restore: gate === 'restore',
      sleep: gate === 'sleep',
      unreadable: gate === 'unreadable',
      email: emailPending && !paused && !backfill.email_needs_owner,
      emailaction: emailPending && backfill.email_needs_owner === true,
    };
    for (const node of block.querySelectorAll('[data-backfill-wait]')) {
      node.hidden = !visible[node.getAttribute('data-backfill-wait')];
    }
    const toggle = block.querySelector('[data-work-backfill-toggle]');
    toggle.textContent = window.JournalI18n.render(paused
      ? 'journal.window.health.work.backfill.resume' : 'journal.window.health.work.backfill.pause');
    toggle.onclick = async () => {
      if (window.SolFocus.isBusy(toggle)) return;
      const result = block.querySelector('[data-work-backfill-result]');
      const tell = async (outcome) => {
        if (outcome.state === 'dropped') return;
        result.hidden = outcome.state === 'saved';
        result.textContent = outcome.state === 'saved' ? ''
          : unsavedText(outcome, window.JournalI18n.render('journal.window.health.visible.text.your.choice.could.not.be.saved'));
        if ('value' in outcome) await loadHealthState();
      };
      window.SolFocus.setBusy(toggle, true);
      result.hidden = true;
      result.textContent = '';
      const outcome = await changeHealth('/app/health/api/work/pause-backfill', { paused: !paused }, {
        subject: 'pause-older',
        kind: 'pause-older',
        repeatable: true,
        refused: ['missing_required_field'],
        check: readState,
        shown: (saved) => saved?.work?.backfill?.paused === !paused,
        late: tell,
      });
      await tell(outcome);
      window.SolFocus.setBusy(toggle, false);
    };
    return true;
  }

  // Every band finished, and nothing waiting on the owner's permission.
  function nothingLeft(inventory) {
    return (inventory.bands || []).every(band => ['segments_owed', 'daily_units_owed', 'activities_owed', 'owner_requests', 'permission_held', 'prerequisite_held']
      .every(key => !band[key]));
  }

  // Imported history still being read, or email still being summarized.
  function olderWorkPending(backfill) {
    if (!backfill) return false;
    return ['owed_segments', 'activities_owed', 'daily_units_owed'].some(key => backfill[key] > 0)
      || (Number(backfill.email_exchanges_done) || 0) < (Number(backfill.email_exchanges_total) || 0);
  }

  const sentenceDay = (day) => (typeof day === 'string' && /^\d{8}$/.test(day) && typeof window.JournalFormat?.day === 'function')
    ? window.JournalI18n.dateInSentence(window.JournalFormat.day(day))
    : day;

  // The days the last pass couldn't check, by date. Each error starts with its
  // day, and one day can have several; the errors stay under inspection details.
  function uncheckedDayKeys(errors) {
    const days = [...new Set(errors.map(error => /^(\d{8})\b/.exec(String(error))?.[1]))];
    return days.includes(undefined) ? [] : days.sort();
  }

  // The days of a pass that couldn't be read, when each can be named and others
  // could. Without both, how the work stands isn't known.
  function unreadDays(inventory) {
    const days = uncheckedDayKeys(inventory?.unreadable || []);
    return days.length < Number(inventory?.days_inspected || 0) ? days : [];
  }

  function uncheckedDays(errors, formatDay) {
    const days = uncheckedDayKeys(errors);
    if (!days.length) return '';
    const NAMED = 3;
    const named = window.JournalI18n.list(days.slice(0, NAMED).map(formatDay));
    const more = days.length - NAMED;
    return more > 0
      ? window.JournalI18n.render('journal.window.health.work.unchecked.more', [['days', named], ['count', String(more)], ['quantity', window.JournalI18n.cardinalQuantity(more)]])
      : window.JournalI18n.render('journal.window.health.work.unchecked.days', [['days', named]]);
  }

  function loadHealthState() {
    // Render the primary state before asking for the separate media detail.
    return readState().catch(() => {}).then(() => { loadMediaBacklog(); });
  }

  drawnBy('state', (saved, error) => {
    if (!saved) {
      renderHealthStateError(error);
      const verdictCard = document.getElementById('backlogVerdict');
      if (verdictCard) verdictCard.hidden = true;
      ['.backlog-search-line', '.backlog-search-note'].forEach((part) => {
        const search = document.querySelector(`#backlogVerdict ${part}`);
        if (search) search.hidden = true;
      });
      drawIntegrity();
      if (state.work) renderWorkProgress(state.work);
      updateStatusSummary();
      reportHealthReady('error');
      return;
    }
    renderStoragePrivacy(saved.storage_privacy);
    renderWorkProgress(saved.work);
    state.searchIndex = saved.search_index || null;
    state.searchChecking = state.searchIndex?.state === 'checking'
      || state.searchIndex?.index?.refreshing_age_seconds != null;
    if (state.mediaChecking === undefined) state.mediaChecking = true;
    state.journalDisk = saved.journal_disk ?? null;
    keepReceipt(saved.integrity);
    drawIntegrity();
    renderBacklogState(saved.backlog, saved.search_index);
    renderAgentErrorsState(saved.agent_errors);
    updateStatusSummary();
    reportHealthReady('content');
  });

  function renderStoragePrivacy(privacy) {
    state.storagePrivacy = privacy || null;
    const section = document.getElementById('storagePrivacy');
    if (!section) return;
    section.hidden = !privacy || privacy.private;
    if (!privacy || privacy.private) return;
    section.querySelector('[data-storage-privacy-message]').textContent = privacy.message;
    const button = section.querySelector('[data-storage-privacy-consent]');
    button.hidden = privacy.consented || privacy.unavailable;
    section.style.background = privacy.consented ? '' : 'var(--warn-wash)';
    button.onclick = async () => {
      if (window.SolFocus.isBusy(button)) return;
      const result = section.querySelector('[data-storage-privacy-result]');
      const tell = async (outcome) => {
        if (outcome.state === 'dropped') return;
        result.hidden = outcome.state === 'saved';
        if (outcome.state !== 'saved') {
          result.textContent = unsavedText(outcome, window.JournalI18n.render('journal.window.health.visible.text.your.choice.could.not.be.saved.variant2'));
        } else if (outcome.value?.message && inTurn('state', outcome.asked)) {
          renderStoragePrivacy(outcome.value);
          updateStatusSummary();
        } else if ('value' in outcome) {
          await loadHealthState();
        }
      };
      window.SolFocus.setBusy(button, true);
      result.hidden = true;
      const outcome = await changeHealth('/app/health/api/storage-privacy/consent', { filesystem_type: privacy.filesystem_type }, {
        subject: 'storage-privacy',
        kind: 'storage-privacy',
        repeatable: true,
        refused: [409],
        check: readState,
        shown: (saved) => saved?.storage_privacy?.consented === true,
        late: tell,
      });
      window.SolFocus.setBusy(button, false);
      await tell(outcome);
    };
  }

  // ========== JOURNAL INTEGRITY ==========
  function isIntegritySetAsideEligible(rel) {
    if (typeof rel !== 'string' || !rel || rel.startsWith('/') || rel.includes('\\') || rel.includes('\0')) {
      return false;
    }
    const parts = rel.split('/');
    if (parts.length !== 4 && parts.length !== 5) return false;
    if (parts.some(part => !part || part === '.' || part === '..')) return false;
    if (parts[0] !== 'chronicle' || !/^\d{8}$/.test(parts[1])) return false;
    if (parts[2] === 'observer' || parts[2] === 'health') return false;
    const leaf = parts[parts.length - 1];
    // The lines a repair set aside are not a transcript.
    if (!leaf.endsWith('.jsonl') || leaf.includes('.wedged-')) return false;
    // audio.jsonl or screen.jsonl, alone or named for a source, a display or a segment.
    const recording = leaf.replace(/^\d{6}_\d+_(?=.)/, '');
    return recording === 'audio.jsonl'
      || recording === 'screen.jsonl'
      || recording.endsWith('_audio.jsonl')
      || recording.endsWith('_screen.jsonl')
      || leaf === 'conversation_transcript.jsonl'
      || leaf === 'imported_audio.jsonl'
      || leaf.startsWith('browser_')
      || leaf.endsWith('_desktop_activity.jsonl')
      || (leaf.startsWith('p') && leaf.length > 7 && /^\d/.test(leaf.slice(1)));
  }

  function normalizeIntegrityState(rawReceipt, rawJournalDisk) {
    const receipt = rawReceipt && typeof rawReceipt === 'object' ? rawReceipt : null;
    const disk = (rawJournalDisk && typeof rawJournalDisk === 'object' ? rawJournalDisk : null)
      || (receipt?.journal_disk && typeof receipt.journal_disk === 'object' ? receipt.journal_disk : null);
    if (!receipt || receipt.state === 'unavailable' || receipt.unavailable === true) {
      const unavailableFindings = [];
      if (disk && disk.low === true) {
        unavailableFindings.push({
          tier: 1,
          kind: 'low_disk_space',
          free_bytes: disk.free_bytes,
          total_bytes: disk.total_bytes,
          floor_bytes: disk.floor_bytes,
          percent_used: disk.percent_used,
        });
      }
      return {
        receipt,
        disk,
        effectiveState: unavailableFindings.length > 0 ? 'needs_attention' : 'unavailable',
        receiptUnavailable: true,
        findings: unavailableFindings,
        urgentCount: unavailableFindings.length,
        maintenanceCount: 0,
        olderMissing: [],
        daysChecked: 0,
        daysTotal: 0,
        daysUnreadable: 0,
        incomplete: false,
        checksums: null,
        checkedAtMs: null,
      };
    }

    const findings = Array.isArray(receipt.findings)
      ? receipt.findings.filter(f => f && typeof f === 'object')
      : [];
    if (disk && disk.low === true && !findings.some(f => f.kind === 'low_disk_space')) {
      findings.unshift({
        tier: 1,
        kind: 'low_disk_space',
        free_bytes: disk.free_bytes,
        total_bytes: disk.total_bytes,
        floor_bytes: disk.floor_bytes,
        percent_used: disk.percent_used,
      });
    }
    const olderMissing = Array.isArray(receipt.older_missing_originals)
      ? receipt.older_missing_originals.filter(item => item && typeof item === 'object')
      : [];
    const urgentCount = findings.filter(f => f.tier === 1).length;
    const maintenanceCount = findings.filter(f => f.tier === 2).length;
    const daysChecked = Math.max(0, Number(receipt.days_checked) || 0);
    const daysTotal = Math.max(0, Number(receipt.days_total) || 0);
    const daysUnreadable = Math.max(0, Number(receipt.days_unreadable) || 0);
    const incomplete = receipt.incomplete === true || daysUnreadable > 0;
    // No time, null or zero, is a check that never ran, not one from 1970.
    const checkedAtMs = Number(receipt.checked_at_ms) > 0 ? Number(receipt.checked_at_ms) : null;

    let effectiveState;
    if (urgentCount > 0) {
      effectiveState = 'needs_attention';
    } else if (receipt.state === 'not_checked_yet' || checkedAtMs === null) {
      effectiveState = 'not_checked_yet';
    } else if (receipt.state === 'incomplete' || incomplete) {
      effectiveState = 'incomplete';
    } else if (maintenanceCount > 0 || receipt.state === 'maintenance') {
      effectiveState = 'maintenance';
    } else {
      effectiveState = 'ok';
    }

    return {
      receipt,
      disk,
      effectiveState,
      receiptUnavailable: false,
      findings,
      urgentCount,
      maintenanceCount,
      olderMissing,
      daysChecked,
      daysTotal,
      daysUnreadable,
      incomplete,
      checksums: receipt.checksums && typeof receipt.checksums === 'object' ? receipt.checksums : null,
      checkedAtMs,
    };
  }

  function formatIntegrityDay(day) {
    if (typeof day !== 'string' || !/^\d{8}$/.test(day)) return '';
    if (window.JournalFormat && typeof window.JournalFormat.day === 'function') {
      return window.JournalI18n.dateInSentence(window.JournalFormat.day(day));
    }
    return day;
  }

  function formatIntegrityTimestamp(ms) {
    if (!Number.isFinite(ms)) return '';
    const date = new Date(ms);
    if (Number.isNaN(date.getTime())) return '';
    if (window.JournalFormat && typeof window.JournalFormat.relativeTimestamp === 'function') {
      return window.JournalFormat.relativeTimestamp(ms);
    }
    if (window.JournalFormat && typeof window.JournalFormat.timestamp === 'function') {
      return window.JournalFormat.timestamp(date.toISOString());
    }
    return date.toLocaleString(window.JournalI18n?.formatLocale);
  }

  function formatIntegrityBytes(bytes) {
    const value = Number(bytes);
    if (!Number.isFinite(value) || value < 0) return '';
    if (value < 1000) return `${Math.round(value)} B`;
    if (value < 1e6) return `${window.JournalI18n.decimal(value / 1e3, 1)} KB`;
    if (value < 1e9) return `${window.JournalI18n.decimal(value / 1e6, 1)} MB`;
    return `${window.JournalI18n.decimal(value / 1e9, 1)} GB`;
  }

  function integritySegmentHref(day, stream, segment) {
    if (typeof day !== 'string' || !/^\d{8}$/.test(day)) return null;
    const base = `/app/memories/${encodeURIComponent(day)}`;
    if (typeof stream === 'string' && stream && typeof segment === 'string' && segment) {
      return `${base}?stream=${encodeURIComponent(stream)}#${encodeURIComponent(segment)}`;
    }
    return base;
  }

  function setIntegrityStatus(message, isError = false) {
    const el = document.getElementById('integrityActionStatus');
    if (!el) return;
    if (!message) {
      el.hidden = true;
      el.textContent = '';
      delete el.dataset.tone;
      return;
    }
    el.textContent = message;
    el.dataset.tone = isError ? 'error' : 'info';
    el.hidden = false;
  }

  // The status line of the row or card a button sits on, made on first use.
  function integrityHostStatus(host, message = '', isError = false) {
    let el = host.querySelector('[data-integrity-result]');
    if (!el) {
      el = document.createElement('p');
      el.className = 'integrity-action-status';
      el.dataset.integrityResult = '';
      el.setAttribute('role', 'status');
      el.tabIndex = -1;
      host.appendChild(el);
    }
    el.textContent = message;
    el.dataset.tone = isError ? 'error' : 'info';
    el.hidden = !message;
    return el;
  }

  // What wasn't done, or can't be confirmed, by the finding it is about. A newer
  // receipt draws the rows again, and one that lists the finding still says so.
  const integrityUndone = new Map();
  const findingKey = ({ kind = 'missing_original', path, facet, search_reason: reason }) => JSON.stringify([kind, path ?? facet ?? reason]);
  function hostFinding(host, finding) {
    host.finding = findingKey(finding);
    if (integrityUndone.has(host.finding)) integrityHostStatus(host, integrityUndone.get(host.finding), true);
  }

  // A result shows where the button was pressed. When the fix took that row
  // off the page, it shows at the top of the section instead. Returns its line.
  function showIntegrityResult(host, message, isError = false) {
    const row = !host || host.isConnected ? host
      : Array.from(document.querySelectorAll('[data-integrity-host]')).find(other => other.finding && other.finding === host.finding);
    if (isError && row?.finding) integrityUndone.set(row.finding, message);
    else integrityUndone.delete(host?.finding);
    if (row) return integrityHostStatus(row, message, isError);
    setIntegrityStatus(message, isError);
    return document.getElementById('integrityActionStatus');
  }

  async function askIntegrityConfirm({ title, body, action, cancelLabel, opener, trash }) {
    if (!window.SolQuestion || typeof window.SolQuestion.ask !== 'function') {
      return false;
    }
    // The question is true without how long the trash keeps things, so it doesn't wait long to say.
    const days = trash && await Promise.race([window.TrashDays?.said(), new Promise((done) => { setTimeout(done, 1000); })]);
    const approved = await window.SolQuestion.ask({
      message: `${title}\n\n${[body, days].filter(Boolean).join(' ')}`,
      action,
      cancelLabel,
      opener,
      signal: ctx.signal,
    });
    return Boolean(approved);
  }

  // How long a scan or a check of the originals may run before its answer is
  // given up on: the journal's own limit for the longer one.
  const INTEGRITY_LIMIT_MS = 300000;

  // A read that began before an action can answer after it, with a receipt from
  // before it. One that names no time has no age to go by.
  function receiptTime(receipt) {
    return Math.max(Number(receipt?.checked_at_ms) || 0, Number(receipt?.checksums?.verified_at_ms) || 0);
  }
  function keepReceipt(receipt) {
    if (receiptTime(receipt) && receiptTime(receipt) < receiptTime(state.integrity)) return;
    state.integrity = receipt ?? null;
  }

  // The card waits while an action is out or its question is open: the button
  // that was pressed is on it. Only one runs at a time, and the other buttons
  // are marked unavailable until it ends.
  function drawIntegrity() {
    if (!state.integrityBusy) renderIntegrityCard(state.integrity, state.journalDisk);
  }
  function holdIntegrity(held) {
    state.integrityBusy = held;
    document.querySelectorAll('[data-integrity-action]').forEach(btn => window.SolFocus.setBusy(btn, held));
    if (!held) drawIntegrity();
  }

  // The trash row this finding's file would get, with all the finding knows of
  // it. A row names a segment and what kind of original it was, or an upload, and
  // no path.
  function trashRow(finding) {
    const { kind, day, stream, segment, file } = finding;
    if (kind === 'undeclared_facet') return { kind: 'facet', name: finding.facet };
    if (kind === 'quarantined_ingest') return { kind, day, segment, file, bytes: finding.size_bytes };
    return { kind: 'originals', day, stream, segment, modalities: finding.modality,
      bytes: kind === 'zero_byte_original' ? 0 : finding.size_bytes };
  }

  // Proof that this finding's file went to the trash: its row is there and
  // wasn't when the change was sent. When the finding doesn't know the size,
  // another one would get the same row, or a later scan still lists it, the row
  // could be another file's.
  function movedToTrash(finding) {
    const wanted = Object.entries(trashRow(finding));
    const same = (row) => wanted.every(([key, value]) => value !== undefined && String(row[key]) === String(value));
    const others = (state.integrity?.findings || []).filter(item => item.path !== finding.path);
    const listed = ({ findings = [] }) => findings.some(item => item.kind === finding.kind && item.path === finding.path);
    return ({ integrity, trash }, was) => !others.some(item => same(trashRow(item)))
      && !(receiptTime(integrity) > receiptTime(was.integrity) && listed(integrity))
      && trash.some(row => same(row) && !was.trash.some(old => old.id === row.id));
  }

  // `change` is how writes.js settles this action. `shown` is asked about the
  // state and the lists named in `proof`; without it only the reply confirms
  // the action. `already` is the refusal that means it was done before, and
  // `refusal` has what to say of others that aren't a failure, by reason code.
  let integrityPresses = 0;
  async function postIntegrityJson(url, body, triggerBtn, busyLabel, doneMessage, change, onDone) {
    const press = integrityPresses += 1;
    const {
      failed = 'journal.window.health.integrity.action.failed', shown = () => false, already, refusal = {}, ...settling
    } = change;
    const host = triggerBtn.closest('[data-integrity-host]');
    const idleLabel = triggerBtn.textContent;
    if (busyLabel) triggerBtn.textContent = busyLabel;
    setIntegrityStatus('');
    if (host) integrityHostStatus(host);

    const tell = (outcome, held = document.activeElement === triggerBtn) => {
      if (outcome.state === 'dropped') return;
      const told = outcome.value?.integrity;
      const done = outcome.state === 'saved' && (!('value' in outcome) || Boolean(told && typeof told === 'object'));
      if (told && typeof told === 'object') {
        keepReceipt(told);
        if (state.integrity === told) state.journalDisk = told.journal_disk || state.journalDisk;
      }
      if (done) onDone?.record(doneMessage, state.integrity);
      drawIntegrity();
      updateStatusSummary();
      const line = say(outcome, done, held);
      // When the button went with its card, what happened takes focus: that
      // reads it out and brings it into view.
      const section = document.getElementById('integrity');
      window.SolFocus.refocus(document, held, [
        section?.querySelector(`#integrityActions [data-integrity-action="${triggerBtn.dataset.integrityAction}"]`), line, section,
      ]);
    };
    const say = (outcome, done, held) => {
      if (done && onDone) {
        integrityUndone.delete(host?.finding);
        onDone.show(held);
        return null;
      }
      // The line at the top is the last press's.
      if (done) return doneMessage || press === integrityPresses ? showIntegrityResult(host, doneMessage) : null;
      if (outcome.error) logHealthError(outcome.error, `integrity action ${url}`);
      const explain = outcome.state === 'refused' && refusal[outcome.error.reasonCode];
      if (explain) return showIntegrityResult(host, explain());
      const said = window.SolWrites.unsettledText(outcome.state === 'saved' ? 'unconfirmed' : outcome.state)
        || (outcome.state === 'denied' && outcome.error.explained && outcome.error.serverMessage);
      return showIntegrityResult(host, said || window.JournalI18n.render(failed), true);
    };

    const { proof = [] } = settling;
    let outcome = await changeHealth(url, body, {
      limitMs: INTEGRITY_LIMIT_MS,
      check: () => withProof(readState(), proof),
      shown,
      late: tell,
      ...settling,
    });
    // Its `first` found that the question has to be asked again.
    if (outcome.state === 'changed') {
      triggerBtn.textContent = idleLabel;
      return outcome;
    }
    if (outcome.state === 'refused') {
      if (already && outcome.error.reasonCode === already) outcome = { state: 'saved' };
      // What it was about may not be there any more.
      await readState().catch(() => {});
    }
    triggerBtn.textContent = idleLabel;
    // Drawing the card again can take the button away, and focus with it.
    const held = document.activeElement === triggerBtn;
    holdIntegrity(false);
    tell(outcome, held);
    return outcome;
  }

  async function postIntegritySearchAction(url, triggerBtn) {
    const host = triggerBtn.closest('[data-integrity-host]');
    const idleLabel = triggerBtn.textContent;
    triggerBtn.textContent = window.JournalI18n.render('journal.window.health.integrity.action.working');
    setIntegrityStatus('');
    const tell = (outcome) => {
      if (outcome.state === 'dropped') return;
      if (outcome.state === 'saved' && outcome.value?.status === 'queued') {
        showIntegrityResult(host, window.JournalI18n.render('journal.window.health.integrity.finding.search.queued'));
        return;
      }
      if (outcome.error) logHealthError(outcome.error, `integrity search action ${url}`);
      showIntegrityResult(host, unsavedText({ ...outcome, state: outcome.state === 'saved' ? 'unconfirmed' : outcome.state },
        window.JournalI18n.render('journal.window.health.integrity.action.failed')), true);
    };
    // Nothing the page can read says whether an update was asked for.
    const outcome = await changeHealth(url, {}, { subject: url, kind: 'search-update', late: tell });
    triggerBtn.textContent = idleLabel;
    holdIntegrity(false);
    tell(outcome);
  }

  function makeIntegrityLink(href, label) {
    const link = document.createElement('a');
    link.className = 'integrity-link';
    link.href = href;
    link.dataset.placePart = `open:${href}`;
    link.textContent = label;
    return link;
  }

  function makeIntegrityButton(label, variant, actionName, onClick) {
    const btn = document.createElement('button');
    btn.type = 'button';
    btn.className = variant ? `integrity-btn integrity-btn--${variant}` : 'integrity-btn';
    if (actionName) btn.dataset.integrityAction = actionName;
    btn.textContent = label;
    btn.addEventListener('click', async () => {
      if (state.integrityBusy) return;
      holdIntegrity(true);
      try {
        await onClick(btn);
      } finally {
        if (state.integrityBusy) holdIntegrity(false);
      }
    });
    return btn;
  }

  function appendIntegrityDetails(card, lines) {
    const filtered = (Array.isArray(lines) ? lines : []).filter(Boolean);
    if (!filtered.length) return;
    const details = document.createElement('details');
    details.className = 'integrity-finding-details';
    const summary = document.createElement('summary');
    summary.textContent = window.JournalI18n.render('journal.window.health.integrity.details.trigger');
    details.appendChild(summary);
    if (filtered.length === 1) {
      const code = document.createElement('code');
      code.textContent = filtered[0];
      details.appendChild(code);
    } else {
      const ul = document.createElement('ul');
      for (const entry of filtered) {
        const li = document.createElement('li');
        li.textContent = entry;
        ul.appendChild(li);
      }
      details.appendChild(ul);
    }
    card.appendChild(details);
  }

  // Short facts on one line. It breaks after a dot, never inside a date or a
  // name; something long, such as a list of files, still breaks where it must.
  function factLine(parts) {
    return parts.filter(Boolean).flatMap(part => String(part).split(' · '))
      .map(part => part.length > 28 ? part : part.replaceAll(' ', '\u00a0')).join('\u00a0· ');
  }

  // When a damaged original is from: its day and start time, as its card, the
  // question before a move and the result all say it. Imported documents share
  // a name and can start a second apart, so seconds show where another listed
  // one would read the same. They stay until the owner leaves: without them, a
  // card that is left would take the name of the one that went.
  const toTheSecond = new Set();
  const isDamagedOriginal = ({ kind, segment }) => ['zero_byte_original', 'checksum_mismatch'].includes(kind) && Boolean(segment);
  function originalWhen(finding, findings) {
    const minute = ({ day, segment, file }) => `${day} ${String(segment).slice(0, 4)} ${file}`;
    const own = minute(finding);
    if (findings.some(item => item.path !== finding.path && isDamagedOriginal(item) && minute(item) === own)) toTheSecond.add(own);
    const start = window.JournalFormat.segmentTimeOfDay(finding.segment, { omitMissing: true, seconds: toTheSecond.has(own) });
    return [formatIntegrityDay(finding.day), window.JournalI18n.dateInSentence(start || '')].filter(Boolean).join(' · ');
  }

  function renderIntegrityFindingRow(finding, findings) {
    const row = document.createElement('article');
    row.className = 'integrity-finding';
    row.dataset.integrityHost = '';
    row.dataset.findingKind = String(finding.kind || 'unknown');
    if (finding.tier === 2) {
      row.classList.add('integrity-finding--maintenance');
    } else if (['damaged_core_record', 'missing_original', 'zero_byte_original', 'checksum_mismatch'].includes(finding.kind)) {
      row.classList.add('integrity-finding--danger');
    }

    const head = document.createElement('div');
    head.className = 'integrity-finding-head';
    const titleEl = document.createElement('span');
    head.appendChild(titleEl);
    const bodyEl = document.createElement('p');
    bodyEl.className = 'integrity-finding-body';
    const actionsEl = document.createElement('div');
    actionsEl.className = 'integrity-finding-actions';
    const detailLines = [];

    const dayLabel = formatIntegrityDay(finding.day);
    const segHref = integritySegmentHref(finding.day, finding.stream, finding.segment);
    const contextParts = [];
    const when = isDamagedOriginal(finding) ? originalWhen(finding, findings) : dayLabel;
    if (when) contextParts.push(when);
    if (finding.file) contextParts.push(finding.file);
    else if (Array.isArray(finding.files) && finding.files.length > 0) contextParts.push(finding.files.join(', '));
    else if (finding.kind === 'undeclared_facet' && (finding.path || finding.facet)) {
      contextParts.push(finding.path || `facets/${finding.facet}`);
    }
    if (contextParts.length > 0) {
      const ctxEl = document.createElement('span');
      ctxEl.className = 'integrity-finding-context';
      ctxEl.textContent = factLine(contextParts);
      head.appendChild(ctxEl);
    }

    switch (finding.kind) {
      case 'damaged_transcript_jsonl': {
        const damaged = Math.max(1, Number(finding.damaged_lines) || 1);
        const valid = Math.max(0, Number(finding.valid_lines) || 0);
        const tailOnly = finding.truncated_tail === true && (Number(finding.interior_damaged) || 0) === 0;
        titleEl.textContent = renderCount('journal.window.health.integrity.finding.damaged.transcript.title', damaged);
        if (valid > 0) {
          bodyEl.textContent = window.JournalI18n.render(
            tailOnly
              ? 'journal.window.health.integrity.finding.damaged.transcript.body.kept.tail'
              : 'journal.window.health.integrity.finding.damaged.transcript.body.kept',
            [['valid', String(valid)], ['valid_quantity', window.JournalI18n.cardinalQuantity(valid)]]
          );
        } else {
          bodyEl.textContent = window.JournalI18n.render('journal.window.health.integrity.finding.damaged.transcript.body.none');
        }
        if (isIntegritySetAsideEligible(finding.path)) {
          actionsEl.appendChild(makeIntegrityButton(
            window.JournalI18n.render('journal.window.health.integrity.finding.damaged.transcript.action', [
              ['quantity', window.JournalI18n.cardinalQuantity(damaged)],
            ]),
            'primary',
            'set-aside-lines',
            async (btn) => {
              const ok = await askIntegrityConfirm({
                title: renderCount('journal.window.health.integrity.finding.damaged.transcript.confirm.title', damaged),
                body: window.JournalI18n.render('journal.window.health.integrity.finding.damaged.transcript.confirm.body', [
                  ['quantity', window.JournalI18n.cardinalQuantity(damaged)],
                ]),
                action: window.JournalI18n.render('journal.window.health.integrity.finding.damaged.transcript.confirm.action'),
                opener: btn,
              });
              if (!ok) return;
              await postIntegrityJson(
                '/app/health/api/integrity/set-aside-lines',
                { paths: [finding.path] },
                btn,
                window.JournalI18n.render('journal.window.health.integrity.action.working'),
                window.JournalI18n.render('journal.window.health.integrity.finding.damaged.transcript.done', [
                  ['quantity', window.JournalI18n.cardinalQuantity(damaged)],
                ]),
                { subject: `finding:${finding.path}`, kind: 'set-aside', refused: ['invalid_request', 'invalid_path', 'not_found'] },
              );
            },
          ));
        }
        if (segHref && dayLabel) {
          actionsEl.appendChild(makeIntegrityLink(
            segHref,
            window.JournalI18n.render('journal.window.health.integrity.link.open.day', [['day', dayLabel]]),
          ));
        }
        if (finding.path) {
          detailLines.push(window.JournalI18n.render('journal.window.health.integrity.finding.damaged.transcript.detail', [
            ['path', String(finding.path)],
            ['damaged', String(damaged)],
            ['valid', String(valid)],
          ]));
        }
        break;
      }

      case 'missing_original': {
        titleEl.textContent = window.JournalI18n.render('journal.window.health.integrity.finding.missing.original.title');
        bodyEl.textContent = window.JournalI18n.render('journal.window.health.integrity.finding.missing.original.body');
        if (state.backupConfigured) {
          actionsEl.appendChild(makeIntegrityLink(
            '/app/health/#backup',
            window.JournalI18n.render('journal.window.health.integrity.link.open.backup'),
          ));
        }
        if (segHref && dayLabel) {
          actionsEl.appendChild(makeIntegrityLink(
            segHref,
            window.JournalI18n.render('journal.window.health.integrity.link.open.day', [['day', dayLabel]]),
          ));
        }
        if (finding.day && finding.segment) {
          const segPayload = {
            day: finding.day,
            stream: finding.stream || undefined,
            segment: finding.segment,
            file: finding.file || (Array.isArray(finding.files) && finding.files.length === 1 ? finding.files[0] : undefined),
          };
          actionsEl.appendChild(makeIntegrityButton(
            window.JournalI18n.render('journal.window.health.integrity.finding.missing.original.action'),
            '',
            'record-missing',
            async (btn) => {
              const ok = await askIntegrityConfirm({
                title: window.JournalI18n.render('journal.window.health.integrity.finding.missing.original.confirm.title'),
                body: window.JournalI18n.render('journal.window.health.integrity.finding.missing.original.confirm.body'),
                action: window.JournalI18n.render('journal.window.health.integrity.finding.missing.original.confirm.action'),
                opener: btn,
              });
              if (!ok) return;
              await postIntegrityJson(
                '/app/health/api/integrity/record-missing',
                { segments: [segPayload] },
                btn,
                window.JournalI18n.render('journal.window.health.integrity.action.working'),
                window.JournalI18n.render('journal.window.health.integrity.finding.missing.original.done'),
                { subject: `finding:${finding.path}`, kind: 'record-missing', refused: ['invalid_request', 'invalid_path', 'not_found'] },
              );
            },
          ));
        }
        if (finding.path) detailLines.push(finding.path);
        break;
      }

      case 'zero_byte_original':
      case 'checksum_mismatch': {
        const isZeroByte = finding.kind === 'zero_byte_original';
        const hasSegmentTarget = Boolean(finding.day && finding.segment && finding.file);
        const canTrash = hasSegmentTarget && finding.can_trash !== false;
        const file = when ? `${finding.file} (${when})` : String(finding.file);
        titleEl.textContent = window.JournalI18n.render(
          isZeroByte
            ? 'journal.window.health.integrity.finding.zero.byte.title'
            : 'journal.window.health.integrity.finding.checksum.mismatch.title',
        );
        bodyEl.textContent = window.JournalI18n.render(
          isZeroByte
            ? canTrash
              ? 'journal.window.health.integrity.finding.zero.byte.body'
              : 'journal.window.health.integrity.finding.zero.byte.body.stays'
            : hasSegmentTarget
              ? 'journal.window.health.integrity.finding.checksum.mismatch.body.segment'
              : 'journal.window.health.integrity.finding.checksum.mismatch.body.import',
        );
        const appendWay = (way) => {
          if (actionsEl.children.length) {
            const sep = document.createElement('span');
            sep.className = 'integrity-link-sep';
            sep.setAttribute('aria-hidden', 'true');
            sep.textContent = '·';
            actionsEl.appendChild(sep);
          }
          actionsEl.appendChild(way);
        };
        if (state.backupConfigured) {
          appendWay(makeIntegrityLink('/app/health/#backup', window.JournalI18n.render('journal.window.health.integrity.link.open.backup')));
        }
        if (hasSegmentTarget) {
          if (segHref && dayLabel) {
            appendWay(makeIntegrityLink(segHref, window.JournalI18n.render('journal.window.health.integrity.link.open.day', [['day', dayLabel]])));
          }
          if (!canTrash) {
            const help = window.BackupStatus.helpAction({ app: 'health', code: finding.kind, message: bodyEl.textContent }, titleEl.textContent);
            help.classList.add('integrity-link');
            appendWay(help);
          } else actionsEl.appendChild(makeIntegrityButton(
            window.JournalI18n.render('journal.window.health.integrity.finding.trash.original.action'),
            'danger',
            'trash-original',
            async (btn) => {
              const ok = await askIntegrityConfirm({
                title: window.JournalI18n.render('journal.window.health.integrity.finding.trash.original.confirm.title'),
                body: window.JournalI18n.render('journal.window.health.integrity.finding.trash.original.confirm.body', [['file', file]]),
                action: window.JournalI18n.render('journal.window.health.integrity.finding.trash.original.confirm.action'),
                trash: true,
                opener: btn,
              });
              if (!ok) return;
              await postIntegrityJson(
                '/app/health/api/integrity/trash-original',
                {
                  day: finding.day,
                  stream: finding.stream || undefined,
                  segment: finding.segment,
                  file: finding.file,
                },
                btn,
                window.JournalI18n.render('journal.window.health.integrity.action.working'),
                window.JournalI18n.render('journal.window.health.integrity.finding.trash.original.done'),
                {
                  subject: `finding:${finding.path}`,
                  kind: 'trash-original',
                  refused: ['invalid_request', 'invalid_path', 'original_not_damaged', 'original_unreadable'],
                  refusal: {
                    original_not_damaged: () => {
                      const now = (state.integrity?.findings || []).find(item => item.path === finding.path);
                      // Its card has no button any more, and says why.
                      if (now?.can_trash === false) return '';
                      return window.JournalI18n.render(now
                        ? 'journal.window.health.integrity.finding.trash.original.not.damaged'
                        : 'journal.window.health.integrity.finding.trash.original.not.damaged.unlisted', [['file', file]]);
                    },
                  },
                  proof: ['trash'],
                  compare: true,
                  shown: movedToTrash(finding),
                },
              );
            },
          ));
        } else {
          actionsEl.appendChild(makeIntegrityLink(
            '/app/import/',
            window.JournalI18n.render('journal.window.health.integrity.link.open.import'),
          ));
        }
        if (finding.path) detailLines.push(finding.path);
        break;
      }

      case 'quarantined_ingest': {
        titleEl.textContent = window.JournalI18n.render('journal.window.health.integrity.finding.quarantined.ingest.title');
        bodyEl.textContent = window.JournalI18n.render('journal.window.health.integrity.finding.quarantined.ingest.body');
        if (finding.path) {
          const dl = makeIntegrityLink(
            `/app/health/api/integrity/observer-failed/download?path=${encodeURIComponent(finding.path)}`,
            window.JournalI18n.render('journal.window.health.integrity.finding.quarantined.ingest.download'),
          );
          dl.setAttribute('download', '');
          actionsEl.appendChild(dl);
          actionsEl.appendChild(makeIntegrityButton(
            window.JournalI18n.render('journal.window.health.integrity.finding.quarantined.ingest.trash'),
            'danger',
            'trash-quarantined-ingest',
            async (btn) => {
              const label = finding.file || finding.path;
              const ok = await askIntegrityConfirm({
                title: window.JournalI18n.render('journal.window.health.integrity.finding.quarantined.ingest.confirm.title'),
                body: window.JournalI18n.render('journal.window.health.integrity.finding.quarantined.ingest.confirm.body', [
                  ['file', String(label)],
                ]),
                action: window.JournalI18n.render('journal.window.health.integrity.finding.trash.original.confirm.action'),
                trash: true,
                opener: btn,
              });
              if (!ok) return;
              await postIntegrityJson(
                '/app/health/api/integrity/observer-failed/trash',
                { path: finding.path },
                btn,
                window.JournalI18n.render('journal.window.health.integrity.action.working'),
                window.JournalI18n.render('journal.window.health.integrity.finding.quarantined.ingest.done'),
                {
                  subject: `finding:${finding.path}`,
                  kind: 'trash-quarantined',
                  refused: ['invalid_request', 'invalid_path'],
                  proof: ['trash'],
                  compare: true,
                  shown: movedToTrash(finding),
                },
              );
            },
          ));
          detailLines.push(finding.path);
        }
        break;
      }

      case 'damaged_core_record': {
        const rel = String(finding.path || '');
        titleEl.textContent = window.JournalI18n.render('journal.window.health.integrity.finding.damaged.core.title');
        if (rel === 'config/journal.json') {
          bodyEl.textContent = window.JournalI18n.render('journal.window.health.integrity.finding.damaged.core.body.config');
        } else if (rel === 'entities/retired.json') {
          bodyEl.textContent = window.JournalI18n.render('journal.window.health.integrity.finding.damaged.core.body.entities.retired');
        } else if (rel === 'facets/retired.json') {
          bodyEl.textContent = window.JournalI18n.render('journal.window.health.integrity.finding.damaged.core.body.facets.retired');
        } else if (rel.startsWith('facets/') && rel.endsWith('/facet.json')) {
          bodyEl.textContent = window.JournalI18n.render('journal.window.health.integrity.finding.damaged.core.body.facet');
          actionsEl.appendChild(makeIntegrityLink(
            '/app/settings/#facets',
            window.JournalI18n.render('journal.window.health.integrity.link.open.facets'),
          ));
        } else {
          bodyEl.textContent = window.JournalI18n.render('journal.window.health.integrity.finding.damaged.core.body.other');
        }
        if (state.backupConfigured) {
          actionsEl.appendChild(makeIntegrityLink(
            '/app/health/#backup',
            window.JournalI18n.render('journal.window.health.integrity.link.open.backup'),
          ));
        }
        if (rel) detailLines.push(rel);
        break;
      }

      case 'operational_heal_recurrence': {
        titleEl.textContent = window.JournalI18n.render('journal.window.health.integrity.finding.heal.recurrence.title');
        bodyEl.textContent = window.JournalI18n.render('journal.window.health.integrity.finding.heal.recurrence.body');
        if (Array.isArray(finding.logs)) {
          finding.logs.forEach(entry => { if (typeof entry === 'string' && entry) detailLines.push(entry); });
        } else if (finding.path) {
          detailLines.push(finding.path);
        }
        break;
      }

      case 'low_disk_space': {
        titleEl.textContent = window.JournalI18n.render('journal.window.health.integrity.finding.low.disk.title');
        const free = formatIntegrityBytes(finding.free_bytes);
        const used = Number.isFinite(Number(finding.percent_used)) ? String(finding.percent_used) : '';
        if (free && used) {
          bodyEl.textContent = window.JournalI18n.render('journal.window.health.integrity.finding.low.disk.body', [
            ['free', free],
            ['used', used],
          ]);
        } else {
          bodyEl.textContent = window.JournalI18n.render('journal.window.health.integrity.finding.low.disk.body.short');
        }
        actionsEl.appendChild(makeIntegrityLink(
          '/app/settings/#storage',
          window.JournalI18n.render('journal.window.health.integrity.link.open.storage'),
        ));
        break;
      }

      case 'search_index_issue': {
        const reason = String(finding.search_reason || '');
        if (reason === 'retained_prune_guarded') {
          titleEl.textContent = window.JournalI18n.render('journal.window.health.integrity.finding.search.title.prune.guarded');
          bodyEl.textContent = window.JournalI18n.render('journal.window.health.integrity.finding.search.body.prune.guarded');
          actionsEl.appendChild(makeIntegrityButton(
            window.JournalI18n.render('journal.window.health.integrity.finding.search.action.clear.removed'),
            'primary',
            'search-clear-removed',
            (btn) => postIntegritySearchAction('/app/health/api/search/clear-removed', btn),
          ));
        } else if (reason === 'edges_failed') {
          titleEl.textContent = window.JournalI18n.render('journal.window.health.integrity.finding.search.title.edges.failed');
          bodyEl.textContent = window.JournalI18n.render('journal.window.health.integrity.finding.search.body.edges.failed');
          actionsEl.appendChild(makeIntegrityButton(
            window.JournalI18n.render('journal.window.health.integrity.finding.search.action.update'),
            'primary',
            'search-update',
            (btn) => postIntegritySearchAction('/app/health/api/search/update', btn),
          ));
        } else if (reason === 'newer_generation') {
          titleEl.textContent = window.JournalI18n.render('journal.window.health.integrity.finding.search.title.newer.generation');
          bodyEl.textContent = window.JournalI18n.render('journal.window.health.integrity.finding.search.body.newer.generation');
        } else if (reason === 'repeated_rebuild') {
          titleEl.textContent = window.JournalI18n.render('journal.window.health.integrity.finding.search.title.repeated.rebuild');
          bodyEl.textContent = window.JournalI18n.render('journal.window.health.integrity.finding.search.body.repeated.rebuild');
        } else if (reason === 'check_overdue') {
          titleEl.textContent = window.JournalI18n.render('journal.window.health.integrity.finding.search.title.check.overdue');
          bodyEl.textContent = window.JournalI18n.render('journal.window.health.integrity.finding.search.body.check.overdue');
          actionsEl.appendChild(makeIntegrityButton(
            window.JournalI18n.render('journal.window.health.integrity.finding.search.action.update'),
            'primary',
            'search-update',
            (btn) => postIntegritySearchAction('/app/health/api/search/update', btn),
          ));
        } else {
          titleEl.textContent = window.JournalI18n.render('journal.window.health.integrity.finding.search.title.rebuild');
          bodyEl.textContent = window.JournalI18n.render('journal.window.health.integrity.finding.search.body.rebuild');
          actionsEl.appendChild(makeIntegrityButton(
            window.JournalI18n.render('journal.window.health.integrity.finding.search.action.rebuild'),
            'primary',
            'search-rebuild',
            (btn) => postIntegritySearchAction('/app/health/api/search/rebuild', btn),
          ));
        }
        break;
      }

      default: {
        titleEl.textContent = String(finding.kind || '');
        bodyEl.textContent = '';
        if (finding.path) detailLines.push(finding.path);
        break;
      }
    }

    row.appendChild(head);
    if (bodyEl.textContent) row.appendChild(bodyEl);
    if (actionsEl.children.length > 0) row.appendChild(actionsEl);
    appendIntegrityDetails(row, detailLines);
    hostFinding(row, finding);
    return row;
  }

  // Folders the journal made when it couldn't file an activity. Any other name,
  // however close, may be a facet the owner made.
  const LEFTOVER_FACETS = new Set(['__', '__RUNTIME_FACETS__']);

  const facetsWaiting = findings => findings.filter(finding => !state.integrityFacetResults?.has(String(finding.facet || ''))).length;
  // A folder named like one facet of the owner's can have its activities moved
  // there, unless that facet is muted.
  const canMoveToLike = finding => Boolean(finding.like_facet) && !finding.like_facet_muted && finding.activity_count !== 0;

  // Facet folders that settings doesn't list, behind one closed line. The rows
  // that can be put right with a move come first.
  function renderUndeclaredFacets(unlisted, leftovers, open) {
    // Once each is seen to there is nothing to count, only what was done.
    const waiting = facetsWaiting([...unlisted, ...leftovers]);
    const fold = document.createElement(waiting ? 'details' : 'div');
    fold.className = 'integrity-finding integrity-finding--maintenance';
    if (waiting) {
      fold.classList.add('integrity-facets');
      fold.open = open;
      const summary = document.createElement('summary');
      summary.textContent = renderCount('journal.window.health.integrity.facets.fold', waiting);
      fold.appendChild(summary);
    }
    const both = unlisted.length > 0 && leftovers.length > 0;
    if (unlisted.length) fold.appendChild(renderFacetGroup([...unlisted.filter(canMoveToLike), ...unlisted.filter(finding => !canMoveToLike(finding))], both));
    if (leftovers.length) fold.appendChild(renderFacetGroup(leftovers, both, true));
    return fold;
  }

  // The explanation is the same for every folder of a group, so it's said once,
  // and each row says what its folder holds.
  function renderFacetGroup(findings, titled, leftover = false) {
    const group = document.createElement('section');
    group.className = 'integrity-facet-group';
    group.dataset.findingKind = 'undeclared_facet';
    const waiting = facetsWaiting(findings);
    if (waiting > 0) {
      if (titled) {
        const head = document.createElement('div');
        head.className = 'integrity-finding-head';
        const title = document.createElement('span');
        title.textContent = renderCount(leftover ? 'journal.window.health.integrity.facets.leftover.title' : 'journal.window.health.integrity.facets.title', waiting);
        head.appendChild(title);
        group.appendChild(head);
      }
      const body = document.createElement('p');
      body.className = 'integrity-finding-body';
      body.textContent = leftover ? window.JournalI18n.render('journal.window.health.integrity.facets.leftover.body', [['quantity', window.JournalI18n.cardinalQuantity(waiting)]])
        : window.JournalI18n.render('journal.window.health.integrity.facets.body');
      group.appendChild(body);
    }
    const list = document.createElement('div');
    list.className = 'integrity-facet-list';
    for (const finding of findings) list.appendChild(renderUndeclaredFacetRow(finding));
    group.appendChild(list);
    return group;
  }

  function renderUndeclaredFacetRow(finding) {
    const facet = String(finding.facet || '');
    const leftover = LEFTOVER_FACETS.has(facet);
    const row = document.createElement('div');
    row.className = 'integrity-facet-row';
    row.dataset.facet = facet;
    row.dataset.integrityHost = '';
    const name = document.createElement('span');
    name.className = 'integrity-facet-name';
    name.textContent = leftover ? window.JournalI18n.render('journal.window.health.integrity.facets.leftover.name', [['folder', facet]]) : facet;
    const holds = document.createElement('span');
    holds.className = 'integrity-facet-holds';
    const parts = [];
    if ((leftover || canMoveToLike(finding)) && Number.isFinite(finding.activity_count)) parts.push(renderCount('journal.window.health.integrity.facets.activities', finding.activity_count));
    if (Number.isFinite(finding.file_count)) parts.push(renderCount('journal.window.health.integrity.facets.files', finding.file_count));
    const newest = formatIntegrityDay(finding.newest_day);
    if (newest) parts.push(window.JournalI18n.render('journal.window.health.integrity.facets.newest', [['day', newest]]));
    if (finding.like_facet) {
      parts.unshift(window.JournalI18n.render(finding.like_facet_muted ? 'journal.window.health.integrity.facets.like.muted'
        : 'journal.window.health.integrity.facets.like', [['facet', String(finding.like_facet)]]));
    }
    holds.textContent = parts.join(' · ');
    row.append(name, holds);
    const done = state.integrityFacetResults?.get(facet);
    if (done) {
      row.tabIndex = -1;
      integrityHostStatus(row, done.message);
      return row;
    }
    const actions = document.createElement('div');
    actions.className = 'integrity-finding-actions';
    const act = (url, key, btn, change) => postIntegrityJson(
      url,
      { facet },
      btn,
      window.JournalI18n.render('journal.window.health.integrity.action.working'),
      window.JournalI18n.render(key, [['facet', facet]]),
      // Both read both lists, so either can be asked about the other's read.
      { subject: `facet:${facet}`, proof: ['facets', 'trash'], compare: true, ...change },
      {
        record: (message, receipt) => {
          state.integrityFacetResults ??= new Map();
          state.integrityFacetResults.set(facet, { message, finding, checked: Number(receipt?.checked_at_ms) || 0 });
        },
        // The button is gone, so the row takes focus and its result is read out.
        show: (held) => {
          if (!held) return;
          const row = Array.from(document.querySelectorAll('.integrity-facet-row')).find(item => item.dataset.facet === facet);
          row?.focus?.({ preventScroll: true });
        },
      },
    );
    if (leftover || canMoveToLike(finding) || leftoverMoves.get(facet)?.result) drawLeftoverMove(row, actions, finding);
    // Adding a leftover folder would make a facet with its name.
    if (!leftover) actions.appendChild(makeIntegrityButton(
      window.JournalI18n.render('journal.window.health.integrity.finding.undeclared.facet.action.add'),
      '',
      'facet-add',
      (btn) => act('/app/health/api/integrity/facets/add', 'journal.window.health.integrity.finding.undeclared.facet.added', btn,
        {
          kind: 'facet-add',
          refused: ['invalid_request', 'invalid_facet', 'not_found', 'already_declared', 'record_damaged'],
          already: 'already_declared',
          shown: ({ facets }, was) => facets.some(item => item.name === facet) && !was.facets.some(item => item.name === facet),
        }),
    ));
    actions.appendChild(makeIntegrityButton(
      window.JournalI18n.render('journal.window.health.integrity.finding.undeclared.facet.action.trash'),
      'danger',
      'facet-discard',
      async (btn) => {
        const ok = await askIntegrityConfirm({
          title: window.JournalI18n.render('journal.window.health.integrity.finding.undeclared.facet.confirm.title', [['facet', facet]]),
          body: window.JournalI18n.render(leftover ? 'journal.window.health.integrity.facets.leftover.confirm.body'
            : 'journal.window.health.integrity.finding.undeclared.facet.confirm.body', [['facet', facet]]),
          action: window.JournalI18n.render('journal.window.health.integrity.finding.trash.original.confirm.action'),
          trash: true,
          opener: btn,
        });
        if (!ok) return;
        await act('/app/health/api/integrity/facets/discard', 'journal.window.health.integrity.finding.undeclared.facet.trashed', btn,
          {
            kind: 'facet-discard',
            refused: ['invalid_request', 'invalid_facet'],
            shown: movedToTrash(finding),
          });
      },
    ));
    row.insertBefore(actions, holds.nextSibling);
    hostFinding(row, finding);
    return row;
  }

  // Moving such a folder's activities to a facet. What is kept here outlives
  // the row, which every newer receipt draws again: whether its panel is open,
  // what the folder holds, what is chosen, and what the last move did.
  const leftoverMoves = new Map();
  function leftoverMove(folder) {
    if (!leftoverMoves.has(folder)) leftoverMoves.set(folder, { open: false, found: null, chosen: new Set(), facet: '', result: null });
    return leftoverMoves.get(folder);
  }
  const leftoverText = (key, ...args) => window.JournalI18n.render(`journal.window.health.integrity.facets.leftover.move.${key}`, args);
  const leftoverCount = (key, count, facet) => leftoverText(key, ['count', String(count)],
    ['quantity', window.JournalI18n.cardinalQuantity(count)], ...(facet === undefined ? [] : [['facet', facet]]));

  function leftoverParagraph(text, tone = '') {
    const line = document.createElement('p');
    line.className = 'integrity-action-status';
    if (tone) line.dataset.tone = tone;
    line.textContent = text;
    return line;
  }

  // What went wrong, then a way to get help, then the actual error.
  function appendLeftoverHelp(host, errors, heading = '') {
    const message = errors.join('\n');
    const help = window.BackupStatus?.helpAction
      ? window.BackupStatus.helpAction({ app: 'health', code: 'undeclared_facet', message }, heading)
      : makeIntegrityLink('https://support.solstone.app/', window.JournalI18n.render('journal.window.health.link.label.get.help'));
    if (window.BackupStatus?.helpAction) {
      help.classList.add('integrity-link');
    }
    host.appendChild(help);
    if (!errors.length) return;
    const details = document.createElement('details');
    details.className = 'integrity-finding-details';
    const summary = document.createElement('summary');
    summary.textContent = window.JournalI18n.render('journal.window.health.visible.text.technical.details');
    const list = document.createElement('ul');
    for (const error of errors) {
      const line = document.createElement('li');
      line.dir = 'ltr';
      line.lang = 'en';
      line.textContent = error;
      list.appendChild(line);
    }
    details.append(summary, list);
    host.appendChild(details);
  }
  const errorLines = (error) => (error ? [[error.status, error.reasonCode, error.serverMessage || error.message].filter(Boolean).join(' ')] : []);

  function drawLeftoverMove(row, actions, finding) {
    const folder = String(finding.facet);
    const move = leftoverMove(folder);
    if (move.result) {
      const result = document.createElement('div');
      result.className = 'integrity-facet-result';
      result.dataset.leftoverResult = '';
      result.setAttribute('role', 'status');
      for (const line of move.result.lines) result.appendChild(leftoverParagraph(line, move.result.tone));
      if (move.result.help) appendLeftoverHelp(result, move.result.errors, move.result.lines[0] || '');
      row.tabIndex = -1;
      row.appendChild(result);
    }
    if (finding.activity_count === 0) return;
    const panel = document.createElement('div');
    panel.className = 'integrity-facet-move';
    // An id takes no spaces, and a folder's name can have them.
    panel.id = `integrity-move-${encodeURIComponent(folder)}`;
    const toggle = document.createElement('button');
    toggle.type = 'button';
    toggle.className = 'integrity-btn';
    toggle.dataset.leftoverOpen = '';
    toggle.textContent = finding.like_facet ? leftoverText('like', ['facet', String(finding.like_facet)]) : leftoverText('open');
    toggle.setAttribute('aria-controls', panel.id);
    const show = () => {
      toggle.setAttribute('aria-expanded', String(move.open));
      panel.hidden = !move.open;
      if (move.open) fillLeftoverPanel(panel, folder);
    };
    toggle.addEventListener('click', () => {
      if (state.integrityBusy) return;
      move.open = !move.open;
      if (move.open) move.found = null;
      show();
    });
    actions.appendChild(toggle);
    row.appendChild(panel);
    show();
  }

  async function readLeftover(folder) {
    const found = await readAnew(`/app/health/api/integrity/facets/unfiled?source=${encodeURIComponent(folder)}`);
    if (!Array.isArray(found?.activities) || !Array.isArray(found.facets)) throw new Error('invalid list of activities');
    return found;
  }

  async function fillLeftoverPanel(panel, folder) {
    const move = leftoverMove(folder);
    if (!move.found) {
      panel.replaceChildren(leftoverParagraph(window.JournalI18n.render('journal.window.health.integrity.action.working')));
      const found = await readLeftover(folder).catch((error) => {
        logHealthError(error, 'leftover activities');
        return { error };
      });
      // The row can have been drawn again, or its panel closed, meanwhile.
      if (!panel.isConnected || panel.hidden) return;
      move.found = found;
    }
    const { error, activities, days_unreadable: unread, facets } = move.found;
    panel.replaceChildren();
    if (error) {
      panel.appendChild(leftoverParagraph(leftoverText('load.failed'), 'error'));
      const again = document.createElement('button');
      again.type = 'button';
      again.className = 'integrity-btn';
      again.textContent = window.JournalI18n.render('journal.window.health.button.label.try.again');
      again.addEventListener('click', () => {
        move.found = null;
        fillLeftoverPanel(panel, folder);
      });
      panel.appendChild(again);
      appendLeftoverHelp(panel, errorLines(error), leftoverText('load.failed'));
      return;
    }
    if (unread) {
      panel.appendChild(leftoverParagraph(leftoverCount('unread', unread)));
      appendLeftoverHelp(panel, [], leftoverCount('unread', unread));
    }
    if (!activities.length) {
      if (!unread) panel.appendChild(leftoverParagraph(leftoverText('none.left')));
      return;
    }
    if (!facets.length) {
      panel.append(leftoverParagraph(leftoverText('facet.none')),
        makeIntegrityLink('/app/settings/#facets', window.JournalI18n.render('journal.window.health.integrity.link.open.facets')));
      return;
    }
    panel.append(leftoverList(move, activities), leftoverForm(folder, move, activities, facets));
  }

  const leftoverKey = ({ day, id }) => `${day}/${id}`;

  // They needn't all belong to one facet, so the owner says which ones go.
  function leftoverList(move, activities) {
    const keys = new Set(activities.map(leftoverKey));
    move.chosen.forEach((key) => { if (!keys.has(key)) move.chosen.delete(key); });
    if (keys.size === 1) move.chosen = new Set(keys);
    const list = document.createElement('ul');
    list.className = 'integrity-move-list';
    const boxes = [];
    const addBox = (text, when, onChange) => {
      const item = document.createElement('li');
      const label = document.createElement('label');
      const box = document.createElement('input');
      box.type = 'checkbox';
      box.addEventListener('change', () => {
        onChange(box.checked);
        show();
      });
      const name = document.createElement('span');
      name.textContent = text;
      label.append(box, name);
      if (when) {
        const day = document.createElement('span');
        day.className = 'integrity-finding-context';
        day.textContent = when;
        label.appendChild(day);
      }
      item.appendChild(label);
      list.appendChild(item);
      return box;
    };
    const all = keys.size > 1 ? addBox(leftoverCount('all', activities.length), '', (on) => { move.chosen = new Set(on ? keys : []); }) : null;
    for (const activity of activities) {
      const key = leftoverKey(activity);
      const day = formatIntegrityDay(activity.day);
      boxes.push([key, addBox(activity.title || window.JournalI18n.render('journal.window.home.activity.title.fallback'),
        activity.hidden ? leftoverText('hidden', ['day', day]) : day,
        (on) => { if (on) move.chosen.add(key); else move.chosen.delete(key); })]);
    }
    const show = () => {
      for (const [key, box] of boxes) box.checked = move.chosen.has(key);
      if (!all) return;
      all.checked = move.chosen.size === keys.size;
      all.indeterminate = move.chosen.size > 0 && !all.checked;
    };
    show();
    return list;
  }

  function leftoverForm(folder, move, activities, facets) {
    const form = document.createElement('div');
    form.className = 'integrity-move-form';
    const label = document.createElement('label');
    const select = document.createElement('select');
    select.id = `integrity-move-facet-${encodeURIComponent(folder)}`;
    label.setAttribute('for', select.id);
    label.textContent = leftoverText('facet.label');
    // Which facet is the owner's to say, unless there is only one.
    const options = facets.length === 1 ? facets : [{ name: '', title: leftoverText('facet.choose') }, ...facets];
    for (const { name, title } of options) {
      const option = document.createElement('option');
      option.value = name;
      option.textContent = title;
      select.appendChild(option);
    }
    if (!options.some(({ name }) => name === move.facet)) move.facet = options[0].name;
    select.value = move.facet;
    const missing = leftoverParagraph('', 'error');
    missing.id = `integrity-move-missing-${encodeURIComponent(folder)}`;
    missing.setAttribute('role', 'alert');
    missing.hidden = true;
    const ask = (key) => {
      missing.hidden = !key;
      missing.textContent = key ? leftoverText(key) : '';
      for (const name of ['aria-invalid', 'aria-describedby']) select.removeAttribute(name);
    };
    select.addEventListener('change', () => {
      move.facet = select.value;
      ask('');
    });
    const submit = makeIntegrityButton(leftoverText('submit'), '', 'leftover-move', async (btn) => {
      const chosen = activities.filter(activity => move.chosen.has(leftoverKey(activity)));
      const facet = facets.find(({ name }) => name === move.facet);
      ask(chosen.length ? '' : 'none.chosen');
      if (!chosen.length) return;
      if (!facet) {
        ask('facet.missing');
        select.setAttribute('aria-invalid', 'true');
        select.setAttribute('aria-describedby', missing.id);
        select.focus();
        return;
      }
      const ok = await askIntegrityConfirm({
        title: leftoverCount('confirm.title', chosen.length, facet.title),
        body: leftoverText('confirm.body', ['facet', facet.title]),
        action: leftoverText('confirm.action', ['facet', facet.title]),
        cancelLabel: leftoverText('confirm.cancel'),
        opener: btn,
      });
      if (ok) await moveLeftover(folder, chosen, facet, btn);
    });
    form.append(label, select, submit, missing);
    return form;
  }

  // What the journal says of each day, as the row tells it.
  function leftoverResult(days, facet) {
    const all = Object.entries(days).sort(([a], [b]) => a.localeCompare(b));
    const sum = (key) => all.reduce((total, [, day]) => total + (Number(day[key]) || 0), 0);
    const unfinished = all.filter(([, day]) => day.status !== 'filed');
    const [moved, conflicts] = [sum('moved'), sum('conflicts')];
    const lines = [];
    if (moved) lines.push(leftoverCount('done', moved, facet));
    if (unfinished.length) lines.push(leftoverText('unfinished', ['facet', facet]));
    if (conflicts) lines.push(leftoverCount('conflicts', conflicts, facet));
    if (!lines.length) lines.push(leftoverText('gone'));
    const noMessage = window.JournalI18n.render('journal.window.backup.status.no.message');
    const errors = unfinished.map(([day, { detail }]) => `${day}: ${detail || noMessage}`);
    return { lines, ...(unfinished.length && { tone: 'error', help: true, again: true, errors }) };
  }

  async function moveLeftover(folder, chosen, facet, btn) {
    const move = leftoverMove(folder);
    const unread = move.found?.days_unreadable || 0;
    btn.textContent = window.JournalI18n.render('journal.window.health.integrity.action.working');
    const tell = (outcome) => {
      if (outcome.state === 'dropped') return;
      const held = document.activeElement === btn;
      const { state: end, value, error } = outcome;
      const failure = (text, more = {}) => ({ lines: [text], tone: 'error', errors: errorLines(error), ...more });
      const failed = window.JournalI18n.render('journal.window.health.integrity.action.failed');
      let result;
      if (end === 'saved' && !('value' in outcome)) result = { lines: [leftoverCount('done', chosen.length, facet.title)] };
      else if (end === 'saved' && value?.days && typeof value.days === 'object') result = leftoverResult(value.days, facet.title);
      else if (end === 'refused') {
        const known = { invalid_destination: leftoverText('changed', ['facet', facet.title]), invalid_source: leftoverText('gone') }[error.reasonCode];
        result = failure(known || failed, known ? {} : { help: true });
      } else if (end === 'denied' || end === 'not_sent') result = failure(unsavedText(outcome, failed), { again: true });
      else result = failure(leftoverText('unfinished', ['facet', facet.title]), { again: true, help: true });
      if (error) logHealthError(error, 'leftover move');

      if (value?.integrity && typeof value.integrity === 'object') {
        keepReceipt(value.integrity);
        if (state.integrity === value.integrity) state.journalDisk = value.integrity.journal_disk || state.journalDisk;
      } else if (end === 'saved') {
        // The count drawn here is from before.
        for (const finding of state.integrity?.findings || []) if (finding.kind === 'undeclared_facet' && finding.facet === folder) delete finding.activity_count;
      }
      // The folder is read again before another move. The same facet finishes
      // what didn't end, so only then is it kept.
      Object.assign(move, { result, found: null });
      if (!result.again) Object.assign(move, { facet: '', chosen: new Set() });
      integrityDrawn = '';
      drawIntegrity();
      updateStatusSummary();
      // The button is gone, so the row takes focus and its result is read out.
      if (held) Array.from(document.querySelectorAll('.integrity-facet-row')).find(row => row.dataset.facet === folder)?.focus?.({ preventScroll: true });
    };
    const outcome = await changeHealth('/app/health/api/integrity/facets/move-activities', {
      source: folder,
      destination: facet.name,
      destination_id: facet.id,
      activities: chosen.map(({ day, id }) => ({ day, id })),
      confirm_sharing: true,
    }, {
      subject: `facet:${folder}`,
      kind: 'facet-move',
      // The journal knows its own unchanged copies, so sending it again is safe.
      repeatable: true,
      limitMs: INTEGRITY_LIMIT_MS,
      refused: ['invalid_request', 'invalid_source', 'invalid_destination'],
      // Whether the folder, read now, still holds any of them. A day that
      // can't be read any more could, so it settles nothing.
      check: () => readLeftover(folder),
      shown: (read) => Array.isArray(read?.activities) && !(read.days_unreadable > unread) && !read.activities.some(left => chosen.some(one => leftoverKey(one) === leftoverKey(left))),
      late: tell,
    });
    // What it was about may not be there any more.
    if (outcome.state === 'refused') await readState().catch(() => {});
    state.integrityBusy = false;
    tell(outcome);
    holdIntegrity(false);
  }

  function renderIntegrityOlderMissing(olderList) {
    const host = document.getElementById('integrityOlderMissing');
    if (!host) return;
    const wasOpen = Boolean(host.querySelector('details')?.open);
    host.replaceChildren();
    if (!Array.isArray(olderList) || olderList.length === 0) {
      host.hidden = true;
      return;
    }
    const count = olderList.length;
    const summaryText = document.createElement('p');
    summaryText.className = 'integrity-older-summary-text';
    summaryText.textContent = renderCount('journal.window.health.integrity.older.missing.summary', count);
    host.appendChild(summaryText);

    const details = document.createElement('details');
    details.className = 'integrity-older-details';
    details.open = wasOpen;
    const summary = document.createElement('summary');
    summary.textContent = window.JournalI18n.render('journal.window.health.integrity.older.missing.trigger');
    details.appendChild(summary);

    const controls = document.createElement('div');
    controls.className = 'integrity-older-controls';
    controls.appendChild(makeIntegrityButton(
      window.JournalI18n.render('journal.window.health.integrity.older.missing.bulk.action'),
      '',
      'record-all-older-missing',
      async (btn) => {
        // The journal records all that its list holds by then. So the question
        // names that list, and is asked again if it isn't the same any more.
        const listed = () => (state.integrity?.older_missing_originals || []).map(entry => entry.path);
        let outcome;
        do {
          const named = listed();
          if (!named.length) return;
          const ok = await askIntegrityConfirm({
            title: renderCount('journal.window.health.integrity.older.missing.bulk.confirm.title', named.length),
            body: window.JournalI18n.render(
              named.length === 1
                ? 'journal.window.health.integrity.older.missing.one.confirm.body'
                : 'journal.window.health.integrity.older.missing.bulk.confirm.body',
            ),
            action: window.JournalI18n.render('journal.window.health.integrity.finding.missing.original.confirm.action'),
            opener: btn,
          });
          if (!ok) return;
          outcome = await postIntegrityJson(
            '/app/health/api/integrity/record-missing',
            { older_missing_originals: true },
            btn,
            window.JournalI18n.render('journal.window.health.integrity.action.working'),
            window.JournalI18n.render('journal.window.health.integrity.older.missing.bulk.done'),
            {
              subject: 'older-missing',
              kind: 'record-missing',
              // One it can't record is refused after others have been.
              refused: ['invalid_request'],
              first: async (end) => {
                unshare();
                await readState();
                if (String(listed()) !== String(named)) end({ state: 'changed' });
              },
            },
          );
        } while (outcome.state === 'changed');
      },
    ));
    details.appendChild(controls);

    const list = document.createElement('ul');
    list.className = 'integrity-older-list';
    for (const entry of olderList) {
      const li = document.createElement('li');
      li.className = 'integrity-older-row';
      li.dataset.integrityHost = '';
      const dayLabel = formatIntegrityDay(entry.day) || String(entry.day || '');
      const files = Array.isArray(entry.files) && entry.files.length ? entry.files.join(', ') : '';
      const meta = document.createElement('span');
      meta.className = 'integrity-older-row-meta';
      meta.textContent = factLine([dayLabel, files || entry.segment]);
      li.appendChild(meta);

      const rowActions = document.createElement('span');
      rowActions.className = 'integrity-older-row-actions';
      const href = integritySegmentHref(entry.day, entry.stream, entry.segment);
      if (href && dayLabel) {
        rowActions.appendChild(makeIntegrityLink(
          href,
          window.JournalI18n.render('journal.window.health.integrity.link.open.day', [['day', dayLabel]]),
        ));
      }
      rowActions.appendChild(makeIntegrityButton(
        window.JournalI18n.render('journal.window.health.integrity.finding.missing.original.action'),
        '',
        'record-older-missing-one',
        async (btn) => {
          const ok = await askIntegrityConfirm({
            title: window.JournalI18n.render('journal.window.health.integrity.finding.missing.original.confirm.title'),
            body: window.JournalI18n.render('journal.window.health.integrity.older.missing.one.confirm.body'),
            action: window.JournalI18n.render('journal.window.health.integrity.finding.missing.original.confirm.action'),
            opener: btn,
          });
          if (!ok) return;
          await postIntegrityJson(
            '/app/health/api/integrity/record-missing',
            {
              segments: [{
                day: entry.day,
                stream: entry.stream || undefined,
                segment: entry.segment,
              }],
            },
            btn,
            window.JournalI18n.render('journal.window.health.integrity.action.working'),
            window.JournalI18n.render('journal.window.health.integrity.finding.missing.original.done'),
            { subject: `finding:${entry.path}`, kind: 'record-missing', refused: ['invalid_request', 'invalid_path', 'not_found'] },
          );
        },
      ));
      li.appendChild(rowActions);
      hostFinding(li, entry);
      list.appendChild(li);
    }
    details.appendChild(list);
    host.appendChild(details);
    host.hidden = false;
  }

  let integrityDrawn = '';
  function renderIntegrityCard(rawReceipt, rawJournalDisk) {
    const section = document.getElementById('integrity');
    if (!section) return;
    // A missed page read says nothing about whether a saved check can be read.
    const missedState = reading('state') === null;
    const norm = normalizeIntegrityState(rawReceipt, rawJournalDisk);
    // Drawing the same buttons and findings again would close what is open,
    // and drop focus and a result shown on a row.
    const drawing = JSON.stringify([norm.effectiveState, norm.checkedAtMs, norm.checksums, norm.incomplete, norm.findings,
      norm.olderMissing, state.backupConfigured, [...(state.integrityFacetResults?.keys() || [])]]);
    const same = drawing === integrityDrawn;
    integrityDrawn = drawing;
    // Without a read that holds, the last receipt keeps its date and what it
    // found, and no longer says that the records are fine.
    const verdict = !missedState || ['needs_attention', 'maintenance'].includes(norm.effectiveState)
      ? norm.effectiveState : 'unavailable';
    section.dataset.verdict = verdict;

    const badge = document.getElementById('integrityBadge');
    const actions = document.getElementById('integrityActions');
    const headline = document.getElementById('integrityHeadline');
    const meta = document.getElementById('integrityMeta');
    const checksumLine = document.getElementById('integrityChecksumLine');
    const scopeNote = document.getElementById('integrityScopeNote');
    const findingsHost = document.getElementById('integrityFindings');
    const coverage = document.getElementById('integrityCoverage');

    if (badge) {
      badge.replaceChildren();
      const badgeMap = {
        ok: { tone: 'ok', key: 'journal.window.health.integrity.badge.ok' },
        not_checked_yet: { tone: 'neutral', key: 'journal.window.health.integrity.badge.not.checked', ring: true },
        incomplete: { tone: 'warn', key: 'journal.window.health.integrity.badge.incomplete' },
        unavailable: { tone: 'warn', key: 'journal.window.health.integrity.badge.unavailable' },
        needs_attention: { tone: 'danger', key: 'journal.window.health.integrity.badge.needs.attention' },
        maintenance: { tone: 'warn', key: 'journal.window.health.integrity.badge.maintenance' },
      };
      const spec = badgeMap[verdict] || badgeMap.unavailable;
      badge.dataset.tone = spec.tone;
      if (spec.ring) {
        const ring = document.createElement('span');
        ring.className = 'integrity-badge-ring';
        ring.setAttribute('aria-hidden', 'true');
        badge.appendChild(ring);
      }
      badge.appendChild(document.createTextNode(window.JournalI18n.render(spec.key)));
      badge.hidden = false;
    }

    if (headline) headline.hidden = missedState && verdict === 'unavailable';
    if (missedState && !rawReceipt) {
      // Even an unavailable receipt, when it does arrive, has actions to draw.
      integrityDrawn = '';
      return;
    }
    if (actions && !same) {
      actions.replaceChildren();
      const runCheck = (mode, btn) => postIntegrityJson(
        '/app/health/api/integrity/check',
        { mode },
        btn,
        window.JournalI18n.render('journal.window.health.integrity.action.checking'),
        '',
        {
          kind: 'integrity-check',
          subject: 'integrity-check',
          refused: ['invalid_mode'],
          compare: true,
          shown: ({ integrity }, was) => integrity?.scope_kind === mode
            && Number(integrity.checked_at_ms) > (Number(was.integrity?.checked_at_ms) || 0),
          failed: 'journal.window.health.integrity.check.failed',
        },
      );
      const runVerify = (btn) => postIntegrityJson(
        '/app/health/api/integrity/verify-originals',
        {},
        btn,
        window.JournalI18n.render('journal.window.health.integrity.action.verifying.originals'),
        '',
        {
          kind: 'verify-originals',
          subject: 'verify-originals',
          compare: true,
          shown: ({ integrity }, was) => Number(integrity?.checksums?.verified_at_ms) > (Number(was.integrity?.checksums?.verified_at_ms) || 0),
          failed: 'journal.window.health.integrity.verify.failed',
        },
      );

      if (norm.effectiveState === 'incomplete') {
        actions.appendChild(makeIntegrityButton(
          window.JournalI18n.render('journal.window.health.integrity.action.finish.check'),
          'primary',
          'finish-check',
          (btn) => runCheck('continue', btn),
        ));
        actions.appendChild(makeIntegrityButton(
          window.JournalI18n.render('journal.window.health.integrity.action.check.from.start'),
          '',
          'check-from-start',
          (btn) => runCheck('full', btn),
        ));
        actions.appendChild(makeIntegrityButton(
          window.JournalI18n.render('journal.window.health.integrity.action.verify.originals'),
          '',
          'verify-originals',
          runVerify,
        ));
      } else if (norm.effectiveState === 'unavailable') {
        actions.appendChild(makeIntegrityButton(
          window.JournalI18n.render('journal.window.health.integrity.action.run.check.now'),
          'primary',
          'check-now',
          (btn) => runCheck('routine', btn),
        ));
      } else if (norm.effectiveState === 'not_checked_yet') {
        actions.appendChild(makeIntegrityButton(
          window.JournalI18n.render('journal.window.health.integrity.action.check.now'),
          'primary',
          'check-now',
          (btn) => runCheck('routine', btn),
        ));
        actions.appendChild(makeIntegrityButton(
          window.JournalI18n.render('journal.window.health.integrity.action.verify.originals'),
          '',
          'verify-originals',
          runVerify,
        ));
      } else {
        if (norm.incomplete) {
          actions.appendChild(makeIntegrityButton(
            window.JournalI18n.render('journal.window.health.integrity.action.finish.check'),
            'primary',
            'finish-check',
            (btn) => runCheck('continue', btn),
          ));
        }
        actions.appendChild(makeIntegrityButton(
          window.JournalI18n.render('journal.window.health.integrity.action.check.now'),
          norm.incomplete ? '' : 'primary',
          'check-now',
          (btn) => runCheck('routine', btn),
        ));
        actions.appendChild(makeIntegrityButton(
          window.JournalI18n.render('journal.window.health.integrity.action.verify.originals'),
          '',
          'verify-originals',
          runVerify,
        ));
      }
    }

    const whenText = formatIntegrityTimestamp(norm.checkedAtMs);
    const cs = norm.checksums;
    const csWhen = cs ? formatIntegrityTimestamp(Number(cs.verified_at_ms)) : '';
    const csVerified = cs ? Math.max(0, Number(cs.checksums_verified) || 0) : 0;
    const csTotalKept = cs ? Math.max(0, Number(cs.checksums_total_kept) || 0) : 0;
    const csOlder = cs ? Math.max(0, Number(cs.checksums_unavailable_older) || 0) : 0;
    const csMismatches = cs ? Math.max(0, Number(cs.mismatches) || 0) : 0;
    const csPartial = Boolean(cs && (csOlder > 0 || cs.incomplete === true || csMismatches > 0 || csVerified < csTotalKept));

    if (headline) {
      if (verdict === 'ok') {
        headline.textContent = window.JournalI18n.render(
          (!cs || csTotalKept === 0 || csVerified === 0)
            ? 'journal.window.health.integrity.headline.ok.routine'
            : csPartial
              ? 'journal.window.health.integrity.headline.ok.checksums.partial'
              : 'journal.window.health.integrity.headline.ok.checksums.full',
        );
      } else if (verdict === 'incomplete') {
        headline.textContent = window.JournalI18n.render('journal.window.health.integrity.headline.incomplete');
      } else if (verdict === 'not_checked_yet') {
        headline.textContent = window.JournalI18n.render('journal.window.health.integrity.headline.not.checked');
      } else if (verdict === 'unavailable') {
        headline.textContent = window.JournalI18n.render('journal.window.health.integrity.headline.unavailable');
      } else if (verdict === 'maintenance') {
        headline.textContent = renderCount('journal.window.health.integrity.headline.maintenance', norm.maintenanceCount);
      } else if (norm.incomplete && norm.daysTotal > 0 && norm.daysChecked < norm.daysTotal) {
        headline.textContent = window.JournalI18n.render('journal.window.health.integrity.headline.needs.attention.incomplete', [
          ['count', String(norm.urgentCount)],
          ['quantity', window.JournalI18n.cardinalQuantity(norm.urgentCount)],
          ['checked', String(norm.daysChecked)],
          ['total', String(norm.daysTotal)],
          ['total_quantity', window.JournalI18n.cardinalQuantity(norm.daysTotal)],
        ]);
      } else if (norm.daysUnreadable > 0) {
        headline.textContent = window.JournalI18n.render('journal.window.health.integrity.headline.needs.attention.unreadable', [
          ['count', String(norm.urgentCount)],
          ['quantity', window.JournalI18n.cardinalQuantity(norm.urgentCount)],
          ['unreadable', String(norm.daysUnreadable)],
          ['unreadable_quantity', window.JournalI18n.cardinalQuantity(norm.daysUnreadable)],
        ]);
      } else {
        headline.textContent = renderCount('journal.window.health.integrity.headline.needs.attention', norm.urgentCount);
      }
    }

    const fmtInt = (value) => Number(value || 0).toLocaleString(window.JournalI18n.formatLocale);
    if (meta) {
      let metaText = '';
      if (norm.effectiveState === 'incomplete') {
        const remaining = Math.max(0, norm.daysTotal - norm.daysChecked);
        if (norm.daysUnreadable > 0 && remaining > 0) {
          metaText = window.JournalI18n.render('journal.window.health.integrity.meta.incomplete.both', [
            ['checked', fmtInt(norm.daysChecked)],
            ['total', fmtInt(norm.daysTotal)],
            ['total_quantity', window.JournalI18n.cardinalQuantity(norm.daysTotal)],
            ['unreadable', fmtInt(norm.daysUnreadable)],
            ['quantity', window.JournalI18n.cardinalQuantity(norm.daysUnreadable)],
          ]);
        } else if (norm.daysUnreadable > 0) {
          metaText = window.JournalI18n.render('journal.window.health.integrity.meta.incomplete.unreadable', [
            ['checked', fmtInt(norm.daysChecked)],
            ['total', fmtInt(norm.daysTotal)],
            ['total_quantity', window.JournalI18n.cardinalQuantity(norm.daysTotal)],
            ['unreadable', fmtInt(norm.daysUnreadable)],
            ['quantity', window.JournalI18n.cardinalQuantity(norm.daysUnreadable)],
          ]);
        } else {
          metaText = window.JournalI18n.render('journal.window.health.integrity.meta.incomplete.budget', [
            ['checked', fmtInt(norm.daysChecked)],
            ['total', fmtInt(norm.daysTotal)],
            ['total_quantity', window.JournalI18n.cardinalQuantity(norm.daysTotal)],
            ['remaining', fmtInt(remaining)],
            ['quantity', window.JournalI18n.cardinalQuantity(remaining)],
          ]);
        }
      } else if (norm.checkedAtMs !== null) {
        if (norm.daysTotal === 0) {
          metaText = window.JournalI18n.render('journal.window.health.integrity.meta.checked.none', [['when', whenText]]);
        } else {
          metaText = window.JournalI18n.render('journal.window.health.integrity.meta.checked.days', [
            ['checked', fmtInt(norm.daysChecked)],
            ['total', fmtInt(norm.daysTotal)],
            ['quantity', window.JournalI18n.cardinalQuantity(norm.daysTotal)],
            ['when', whenText],
          ]);
        }
      } else if (norm.effectiveState === 'needs_attention' && norm.disk?.low === true) {
        metaText = window.JournalI18n.render('journal.window.health.integrity.meta.disk.live');
      }
      meta.textContent = metaText;
      meta.hidden = !metaText;
    }

    if (checksumLine) {
      let csText = '';
      if (cs) {
        const verified = csVerified;
        const total = csTotalKept;
        const older = csOlder;
        const mismatches = csMismatches;
        if (cs.incomplete === true) {
          csText = window.JournalI18n.render('journal.window.health.integrity.scope.checksums.incomplete', [
            ['verified', fmtInt(verified)],
            ['total', fmtInt(total)],
            ['total_quantity', window.JournalI18n.cardinalQuantity(total)],
            ['when', csWhen],
          ]);
        } else if (older > 0) {
          csText = window.JournalI18n.render('journal.window.health.integrity.scope.checksums.partial', [
            ['verified', fmtInt(verified)],
            ['total', fmtInt(total)],
            ['total_quantity', window.JournalI18n.cardinalQuantity(total)],
            ['older', fmtInt(older)],
            ['quantity', window.JournalI18n.cardinalQuantity(older)],
            ['when', csWhen],
          ]);
        } else if (total === 0) {
          csText = window.JournalI18n.render('journal.window.health.integrity.scope.checksums.none', [
            ['when', csWhen],
          ]);
        } else if (mismatches > 0 || verified < total) {
          csText = window.JournalI18n.render('journal.window.health.integrity.scope.checksums.mismatches', [
            ['verified', fmtInt(verified)],
            ['total', fmtInt(total)],
            ['total_quantity', window.JournalI18n.cardinalQuantity(total)],
            ['when', csWhen],
          ]);
        } else {
          csText = window.JournalI18n.render('journal.window.health.integrity.scope.checksums.full', [
            ['verified', fmtInt(verified)],
            ['quantity', window.JournalI18n.cardinalQuantity(verified)],
            ['when', csWhen],
          ]);
        }
      }
      checksumLine.textContent = csText;
      checksumLine.hidden = !csText;
    }

    if (scopeNote) {
      let noteText = '';
      if (norm.effectiveState === 'ok' && !cs) {
        noteText = window.JournalI18n.render('journal.window.health.integrity.scope.routine');
      } else if (norm.effectiveState === 'not_checked_yet') {
        noteText = window.JournalI18n.render('journal.window.health.integrity.scope.not.checked');
      } else if (norm.effectiveState === 'unavailable' || norm.receiptUnavailable) {
        noteText = window.JournalI18n.render('journal.window.health.integrity.scope.unavailable');
      } else if (norm.daysUnreadable > 0) {
        noteText = window.JournalI18n.render('journal.window.health.integrity.scope.unreadable.guidance');
      }
      scopeNote.textContent = noteText;
      scopeNote.hidden = !noteText;
    }

    // A finding that left the list and is found again is a new one.
    if (!same && !norm.receiptUnavailable) {
      const listed = new Set([...norm.findings, ...norm.olderMissing].map(findingKey));
      integrityUndone.forEach((_, finding) => { if (!listed.has(finding)) integrityUndone.delete(finding); });
    }

    if (findingsHost && !same) {
      const prevMoreOpen = Boolean(findingsHost.querySelector('.integrity-maintenance-more')?.open);
      const facetsOpen = Boolean(findingsHost.querySelector('.integrity-facets')?.open);
      findingsHost.replaceChildren();
      const urgentFindings = [];
      const maintenanceFindings = [];
      // A facet just added or moved keeps its row, with what happened to it,
      // until the owner leaves.
      const facets = new Map([...(state.integrityFacetResults || [])].map(([facet, done]) => [facet, done.finding]));
      for (const finding of norm.findings) {
        if (finding.kind === 'undeclared_facet') {
          const facet = String(finding.facet || '');
          // A later check that finds the folder again outranks the old result.
          if (Number(norm.checkedAtMs) > (state.integrityFacetResults?.get(facet)?.checked ?? Infinity)) state.integrityFacetResults.delete(facet);
          facets.set(facet, finding);
        }
        else if (finding.tier === 2) maintenanceFindings.push(finding);
        else urgentFindings.push(finding);
      }
      const undeclared = [...facets.entries()].sort(([a], [b]) => a.localeCompare(b)).map(([, finding]) => finding);
      for (const finding of urgentFindings) {
        findingsHost.appendChild(renderIntegrityFindingRow(finding, norm.findings));
      }
      const MAINTENANCE_VISIBLE = 3;
      const shownMaintenance = maintenanceFindings.slice(0, MAINTENANCE_VISIBLE);
      const hiddenMaintenance = maintenanceFindings.slice(MAINTENANCE_VISIBLE);
      if (urgentFindings.length > 0 && (shownMaintenance.length > 0 || undeclared.length > 0)) {
        const maintHead = document.createElement('h3');
        maintHead.className = 'integrity-maintenance-heading';
        maintHead.textContent = window.JournalI18n.render('journal.window.health.integrity.maintenance.heading');
        findingsHost.appendChild(maintHead);
      }
      for (const finding of shownMaintenance) {
        findingsHost.appendChild(renderIntegrityFindingRow(finding, norm.findings));
      }
      if (hiddenMaintenance.length > 0) {
        const more = document.createElement('details');
        more.className = 'integrity-maintenance-more';
        more.open = prevMoreOpen;
        const summary = document.createElement('summary');
        summary.textContent = renderCount(
          'journal.window.health.integrity.maintenance.show.more',
          hiddenMaintenance.length,
        );
        const list = document.createElement('div');
        list.className = 'integrity-maintenance-more-list';
        for (const finding of hiddenMaintenance) {
          list.appendChild(renderIntegrityFindingRow(finding, norm.findings));
        }
        more.append(summary, list);
        findingsHost.appendChild(more);
      }
      const leftovers = undeclared.filter(finding => LEFTOVER_FACETS.has(finding.facet));
      const unlisted = undeclared.filter(finding => !LEFTOVER_FACETS.has(finding.facet));
      if (undeclared.length > 0) findingsHost.appendChild(renderUndeclaredFacets(unlisted, leftovers, facetsOpen));
      findingsHost.hidden = findingsHost.children.length === 0;
    }

    if (!same) renderIntegrityOlderMissing(norm.olderMissing);

    if (coverage) {
      coverage.hidden = norm.effectiveState === 'unavailable';
    }
  }
  // ========== END JOURNAL INTEGRITY ==========

  let timeoutFired = false;
  let programmaticScroll = false;
  const STALE_MS = 30000;
  // Human-readable service names
  // Owner words for every service the supervisor can report. A service with no
  // entry here is a codename on the trust page, so the map covers the ones that
  // ship (spl, parakeet) rather than letting them through raw (X-18).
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
    mcp: window.JournalI18n.render('journal.window.health.service.names.mcp'),
    mcp_local_door: window.JournalI18n.render('journal.window.health.service.names.mcp.local.door'),
    'mcp-local-door': window.JournalI18n.render('journal.window.health.service.names.mcp.local.door'),
  };

  function serviceName(internal) {
    return SERVICE_NAMES[internal] || String(internal || '').replace(/[_:-]+/g, ' ');
  }

  // Readable names for talent ids that do not humanize cleanly; everything else
  // falls back to the humanized id. Mirrors thinking.js talentLabel so the two
  // surfaces name the same talent the same way (X-18).
  const TALENT_NAMES = {
    'entities:detection': window.JournalI18n.render('journal.window.health.talent.names.entities.detection.entity.detection'),
    'entities:entity_observer': window.JournalI18n.render('journal.window.health.talent.names.entities.entity.observer.entity.facts'),
    'entities:possible_names': window.JournalI18n.render('journal.window.health.talent.names.entities.possible.names.possible.names'),
    screen: window.JournalI18n.render('journal.window.health.talent.names.screen.screen.descriptions'),
  };

  function talentName(name) {
    const id = String(name || '');
    if (!id) return '';
    return TALENT_NAMES[id] || id.replace(/[_:]+/g, ' ');
  }

  // Owner words for the schedule keys the server ships. Returns null for an
  // unmapped key so callers can fall back to a generic phrase instead of
  // printing a colon-delimited task identifier (G3-102).
  const SCHEDULE_NAMES = {
    'brain': window.JournalI18n.render('journal.window.health.schedule.names.brain.processing.check'),
    'cadence': window.JournalI18n.render('journal.window.health.schedule.names.cadence.processing.schedule'),
    'heartbeat': window.JournalI18n.render('journal.window.health.schedule.names.heartbeat.journal.review'),
    'facet-candidates': window.JournalI18n.render('journal.window.health.schedule.names.facet.candidates.facet.suggestions'),
    'maintenance:backup:run': window.JournalI18n.render('journal.window.health.schedule.names.maintenance.backup.run.backup'),
    'maintenance:backup:prune': window.JournalI18n.render('journal.window.health.schedule.names.maintenance.backup.prune.backup.cleanup'),
    'maintenance:backup:verify': window.JournalI18n.render('journal.window.health.schedule.names.maintenance.backup.verify.backup.check'),
    'maintenance:backup:offload': window.JournalI18n.render('journal.window.health.schedule.names.maintenance.backup.offload.original.media.cleanup'),
    'maintenance:health:mark-raw': window.JournalI18n.render('journal.window.health.schedule.names.maintenance.health.mark.raw.original.media.review'),
    'maintenance:health:prune-logs': window.JournalI18n.render('journal.window.health.schedule.names.maintenance.health.prune.logs.log.cleanup'),
    'maintenance:retention:owner-voice-originals': window.JournalI18n.render('journal.window.health.schedule.names.maintenance.retention.owner.voice.audio.deletion.catch.up'),
    'maintenance:trash:erase': window.JournalI18n.render('journal.window.health.schedule.names.maintenance.trash.erase.trash.erase'),
    'maintenance:speakers:discover-voices': window.JournalI18n.render('journal.window.health.schedule.names.maintenance.speakers.discover.voices.voice.discovery'),
    'maintenance:speakers:candidate-pair-suggestions': window.JournalI18n.render('journal.window.health.schedule.names.maintenance.speakers.candidate.pair.speaker.suggestions'),
    'maintenance:speakers:name-variants': window.JournalI18n.render('journal.window.health.schedule.names.maintenance.speakers.name.variants.speaker.name.suggestions'),
    'maintenance:speakers:consolidate-pool': window.JournalI18n.render('journal.window.health.schedule.names.maintenance.speakers.consolidate.pool.speaker.cleanup'),
    'maintenance:speakers:backfill-pool': window.JournalI18n.render('journal.window.health.schedule.names.maintenance.speakers.backfill.pool.voice.list.catch.up'),
    'maintenance:speakers:backfill-labels': window.JournalI18n.render('journal.window.health.schedule.names.maintenance.speakers.backfill.labels.speaker.naming.catch.up'),
  };

  function scheduleName(name) {
    return SCHEDULE_NAMES[String(name || '')] || null;
  }

  // G3-201: a vital that has not answered yet is loading, not unavailable.
  // "unavailable" is a verdict about a service and the worst one to guess, so
  // every vitals cell keeps the same pulsing placeholder services and health
  // already use until either its value lands or the sweep below gives up.
  function vitalPending(el) {
    return Boolean(el && el.querySelector('.skeleton, .skeleton-dark'));
  }

  function writeVital(el, seen, value) {
    if (!el) return;
    if (seen) {
      el.replaceChildren(document.createTextNode(value));
      return;
    }
    if (vitalPending(el)) return;
    el.replaceChildren(document.createTextNode(window.JournalI18n.render('journal.window.health.status.unavailable')));
  }

  // The word a vitals group reads out before its value lands. Screen readers
  // heard "unavailable" permanently because the static aria-label was never
  // rewritten; it is written from this path now, alongside the value.
  function pendingVitalLabel() {
    return timeoutFired || (state.health && !state.supervisorSeen)
      ? window.JournalI18n.render('journal.window.health.status.unavailable') : window.JournalI18n.render('journal.window.health.status.loading');
  }

  function sweepUnresolvedSkeletons() {
    if (timeoutFired) return;
    timeoutFired = true;

    const targets = [
      elements.vitalsStatus,
      elements.serviceDots,
      elements.healthValue,
      elements.agentsValue,
      elements.tasksValue,
      elements.queuesValue,
      elements.schedulesValue,
    ];
    for (const el of targets) {
      if (el && el.querySelector('.skeleton, .skeleton-dark')) {
        el.textContent = window.JournalI18n.render('journal.window.health.visible.text.unavailable');
        el.classList.add('unavailable');
      }
    }
    if (elements.agentsValue && !state.cortexSeen) {
      elements.agentsValue.textContent = window.JournalI18n.render('journal.window.health.visible.text.unavailable');
      elements.agentsValue.classList.add('unavailable');
    }
    updateVitalsA11y();
    // The brain card narrates its own pending state, so it has to hear the
    // same timeout the vitals do (F-16).
    renderBrainHealth();
  }

  // The supervisor reports status every 5 s, so a vital still pending 7 s
  // after the live stream connects is unavailable. The clock starts at the
  // connection, not at page load: on a slow link the stream can take longer
  // than that to open, and a value that is still on its way is "loading".
  let skeletonTimer = null;
  function armSkeletonTimeout() {
    if (timeoutFired || skeletonTimer) return;
    skeletonTimer = setTimeout(sweepUnresolvedSkeletons, 7000);
  }

  // Utility functions
  function formatElapsed(seconds) {
    if (seconds < 60) return `${seconds}s`;
    const minutes = Math.floor(seconds / 60);
    const secs = seconds % 60;
    return `${minutes}m ${secs}s`;
  }

  // One relative-time ladder for the whole page: the shared helper in
  // /static/relative-time.js (loaded by the shell), never a compact shadow.
  function relativeTime(ms, messageFamily) {
    if (typeof window.relativeTime === 'function') return window.relativeTime(ms, messageFamily);
    return formatElapsed(Math.floor(ms / 1000));
  }

  // Every owner-visible age on this page goes through here: spelled units from
  // the shared ladder, "just now" under a minute, and the "ago" suffix built in
  // so no caller invents its own. Abbreviated units, "a few seconds" and
  // "0 seconds ago" are all the same defect (G3-104).
  function ageAgo(ms) {
    const value = Number.isFinite(ms) && ms > 0 ? ms : 0;
    if (value < 60000) return window.JournalI18n.render('journal.window.health.status.just.now');
    return relativeTime(value, 'journal.window.home.time.ago');
  }

  // A duration that is still running is not an age, so it gets the ladder
  // without the "ago" and with the floor said as a length of time rather than
  // "just now". A bare "8s" is the same defect as "0 seconds ago" (G3-104).
  function runningFor(ms) {
    const value = Number.isFinite(ms) && ms > 0 ? ms : 0;
    if (value < 60000) return window.JournalI18n.render('journal.window.health.status.under.a.minute');
    return relativeTime(value);
  }

	  function truncate(str, len) {
	    if (!str) return '';
	    return str.length > len ? str.substring(0, len).replace(/\s+\S*$/, '') + '…' : str;
	  }

	  function dayKeyFromTimestamp(ts) {
	    if (window.JournalClock) {
	      return window.JournalClock.dayKey(ts);
	    }
	    const date = new Date(ts);
	    if (Number.isNaN(date.getTime())) return '';
	    const year = String(date.getFullYear());
	    const month = String(date.getMonth() + 1).padStart(2, '0');
	    const day = String(date.getDate()).padStart(2, '0');
	    return year + month + day;
	  }

	  function todayKey() {
	    if (window.JournalClock) {
	      return window.JournalClock.today();
	    }
	    return dayKeyFromTimestamp(Date.now());
	  }

	  function resolveRecentErrorsDay(day) {
	    if (!day || day === 'today') return todayKey();
	    return /^\d{8}$/.test(day) ? day : null;
	  }

	  function recentErrorMatchesFilter(entry) {
	    const filter = state.recentErrorsFilter;
	    if (!filter) return true;
	    const requestedDay = resolveRecentErrorsDay(filter.day);
	    if (requestedDay && dayKeyFromTimestamp(entry.ts) !== requestedDay) return false;
	    if (filter.talent && entry.name !== filter.talent) return false;
	    return true;
	  }

  function getAgentId(id) {
    return String(id).slice(-4);
  }

  function formatNextRun(epochMs) {
    if (!epochMs) return '';
    const delta = epochMs - Date.now();
    if (delta < 0) return window.JournalI18n.render('journal.window.health.status.due.now');
    // Spelled units, same ladder as every other age on the page (G3-104).
    if (delta < 60000) return window.JournalI18n.render('journal.window.health.window.explanation.in.under.a.minute');
    return window.JournalI18n.render('journal.window.health.schedule.next.duration', [['duration', String(relativeTime(delta))]]);
  }

  function renderInfoItems(parent, items) {
    const filtered = items.filter(item => item.value != null);
    while (parent.children.length > filtered.length) {
      parent.removeChild(parent.lastChild);
    }
    filtered.forEach((item, i) => {
      let el = parent.children[i];
      if (!el) {
        el = document.createElement('div');
        el.className = 'info-item';
        const label = document.createElement('div');
        label.className = 'info-label';
        el.appendChild(label);
        el.appendChild(document.createElement('div'));
        parent.appendChild(el);
      }
      el.children[0].textContent = item.label;
      el.children[1].textContent = item.value;
    });
  }

  function registeredClientName(client) {
    return client.display_label || client.device_label || client.cid_short || client.cid || window.JournalI18n.render('journal.window.health.status.an.unnamed.device');
  }

  function registeredClientHasSecurityAdvisory(client) {
    return Boolean(
      client
      && client.security_advisory
      && typeof client.security_advisory === 'object'
      && typeof client.security_advisory.fixed_in === 'string'
      && client.security_advisory.fixed_in.trim() !== '',
    );
  }

  function deviceDetailHref(clientOrCid) {
    const raw = typeof clientOrCid === 'string'
      ? clientOrCid
      : (clientOrCid && (clientOrCid.cid_short || clientOrCid.cid)) || '';
    const slug = String(raw).trim().replace(/^sha256:/i, '').slice(0, 16).toLowerCase();
    return slug ? '/app/network/devices/' + encodeURIComponent(slug) : '/app/network/#devices';
  }

  function registeredClientDisambiguator(client, counts) {
    const primary = registeredClientName(client);
    if ((counts.get(primary.trim().toLowerCase()) || 0) <= 1) return '';
    return client.device_label && client.device_label !== primary
      ? client.device_label
      : String(client.cid_short || client.cid || '').trim().replace(/^sha256:/i, '').slice(0, 6);
  }

  function registeredClientNameCounts(clients) {
    const counts = new Map();
    for (const c of (Array.isArray(clients) ? clients : [])) {
      const key = registeredClientName(c).trim().toLowerCase();
      counts.set(key, (counts.get(key) || 0) + 1);
    }
    return counts;
  }

  function registeredClientDisplayName(client, counts) {
    if (typeof client?.disambiguated_label === 'string' && client.disambiguated_label.trim()) {
      return client.disambiguated_label.trim();
    }
    const primary = registeredClientName(client);
    const cue = counts ? registeredClientDisambiguator(client, counts) : '';
    return cue ? `${primary} (${cue})` : primary;
  }

  function registeredClientAge(client) {
    return Number.isFinite(client.capture_elapsed_ms) ? relativeTime(client.capture_elapsed_ms) : null;
  }

  function describeRegisteredClient(client, counts) {
    const age = registeredClientAge(client);
    const name = registeredClientDisplayName(client, counts);
    return age ? `${name} (${age})` : name;
  }

  function byQuietestFirst(a, b) {
    return (Number.isFinite(b.capture_elapsed_ms) ? b.capture_elapsed_ms : -1)
      - (Number.isFinite(a.capture_elapsed_ms) ? a.capture_elapsed_ms : -1);
  }

  function rejectedClientSources(client) {
    return Object.entries(client.source_delivery || {})
      .filter(([, source]) => source.state === 'needs_attention');
  }

  function registeredClientNeedsAttention(client) {
    return client.failing === true || rejectedClientSources(client).length > 0;
  }

  function describeRejectedClient(client, counts) {
    const sources = rejectedClientSources(client).map(([name]) => name || window.JournalI18n.render('journal.window.health.status.default'));
    return registeredClientDisplayName(client, counts) + (sources.length ? ` (${window.JournalI18n.list(sources)})` : '');
  }

  // The device-delivery half of the verdict. Returns null when device delivery
  // has nothing to say, so the caller falls through to the other signals.
  // A paired device with no upload in the last 11–119 minutes is briefly quiet
  // rather than broken; keep it out of top-of-page alarms and label it quiet.
  const DEVICE_QUIET_GRACE_MS = 2 * 60 * 60 * 1000;
  function isBrieflyQuietClient(client) {
    if (!client) return false;
    if (client.capture_state !== 'offline' && client.capture_state !== 'stale') return false;
    if (registeredClientNeedsAttention(client) || client.clock_skew) return false;
    const elapsed = Number(client.capture_elapsed_ms);
    return typeof client.capture_elapsed_ms === 'number' && Number.isFinite(elapsed) && elapsed >= 0 && elapsed < DEVICE_QUIET_GRACE_MS;
  }

  function selectDeviceVerdict() {
    const clients = state.registeredClients;
    if (reading('devices') === null) {
      return { key: 'HEALTH_GLANCE_DEVICES_UNAVAILABLE', vars: {}, action: GLANCE_DEVICES_ACTION };
    }
    if (!Array.isArray(clients)) return null;
    const nameCounts = registeredClientNameCounts(clients);
    const failing = clients.filter(registeredClientNeedsAttention).sort(byQuietestFirst);
    if (failing.length === 1) {
      return {
        key: 'HEALTH_GLANCE_DEVICE_FAILING',
        vars: { device: describeRejectedClient(failing[0], nameCounts) },
        action: GLANCE_DEVICES_ACTION,
      };
    }
    if (failing.length > 1) {
      return {
        key: 'HEALTH_GLANCE_DEVICES_FAILING',
        vars: { count: failing.length, devices: window.JournalI18n.list(failing.map(c => describeRejectedClient(c, nameCounts))) },
        action: GLANCE_DEVICES_ACTION,
      };
    }
    const securityFlagged = clients.filter(registeredClientHasSecurityAdvisory);
    if (securityFlagged.length === 1) {
      return {
        key: 'HEALTH_GLANCE_DEVICE_SECURITY',
        vars: { device: registeredClientDisplayName(securityFlagged[0], nameCounts) },
        action: {
          href: deviceDetailHref(securityFlagged[0]),
          label: HEALTH_GLANCE_COPY.HEALTH_DEVICES_INSPECT_LINK,
        },
      };
    }
    if (securityFlagged.length > 1) {
      return {
        key: 'HEALTH_GLANCE_DEVICES_SECURITY',
        vars: {
          count: securityFlagged.length,
          devices: window.JournalI18n.list(securityFlagged.map(c => registeredClientDisplayName(c, nameCounts))),
        },
        action: GLANCE_DEVICES_ACTION,
      };
    }
    const silent = clients
      .filter(client => (client.capture_state === 'offline' || client.capture_state === 'stale') && !isBrieflyQuietClient(client))
      .sort(byQuietestFirst);
    if (silent.length === 1) {
      const age = registeredClientAge(silent[0]);
      const name = registeredClientDisplayName(silent[0], nameCounts);
      return {
        key: age ? 'HEALTH_GLANCE_DEVICE_SILENT' : 'HEALTH_GLANCE_DEVICE_SILENT_NO_AGE',
        vars: age ? { device: name, age }
          : { device: name },
        action: GLANCE_DEVICES_ACTION,
      };
    }
    if (silent.length > 1) {
      return {
        key: 'HEALTH_GLANCE_DEVICES_SILENT',
        vars: { count: silent.length, devices: window.JournalI18n.list(silent.map(c => describeRegisteredClient(c, nameCounts))) },
        action: GLANCE_DEVICES_ACTION,
      };
    }
    if (clients.some(client => client.capture_state === 'unknown')) {
      return { key: 'HEALTH_GLANCE_DEVICES_UNKNOWN', vars: {}, action: GLANCE_DEVICES_ACTION };
    }
    return null;
  }

  // Only the complete status snapshot joins a hold to queued intended work.
  // The one-off held event does not establish that consequence.
  function queuedWorkHolds(snapshot) {
    if (!snapshot) return [];
    const queues = Object.entries(snapshot.queues).filter(([, count]) => count > 0);
    const holds = snapshot.held.filter(hold => snapshot.queues[hold.partition] > 0)
      .map(hold => ({ key: 'partition:' + hold.partition, partition: hold.partition,
        count: snapshot.queues[hold.partition], evidence: hold }));
    if (snapshot.queueHold && queues.length) {
      holds.unshift({ key: 'queue', partition: null,
        count: queues.reduce((sum, [, count]) => sum + count, 0),
        evidence: { ...snapshot.queueHold, queues: Object.fromEntries(queues) } });
    }
    return holds;
  }

  function formatHoldItemLabel(day, segment, talent) {
    const dayLabel = (typeof day === 'string' && /^\d{8}$/.test(day))
      ? (typeof window.JournalFormat?.dayFull === 'function'
          ? window.JournalFormat.dayFull(day)
          : (typeof window.JournalFormat?.day === 'function' ? window.JournalFormat.day(day) : day))
      : day;
    const timeLabel = (typeof segment === 'string' && segment.trim())
      ? (typeof window.JournalFormat?.segmentTimeOfDay === 'function'
          ? window.JournalFormat.segmentTimeOfDay(segment, { omitMissing: true })
          : null)
      : null;
    const when = [dayLabel, timeLabel].filter(Boolean).join(' · ');
    return [when || day, talent].filter(Boolean).join(' · ');
  }

  function setAsideHolds() {
    const inventory = state.work?.inventory;
    const records = new Map((state.work?.retry_records || []).map(record => [record.id, record]));
    // A pause the owner chose is shown with its own row, never as set-aside work.
    const holds = (inventory?.holds || []).filter(hold => hold.reason !== 'backfill_paused').map((hold, index) => ({
      key: hold.retry_unit ? 'unit:' + hold.retry_unit : 'work:' + [hold.day, hold.stream, hold.segment, hold.reason].join(':'),
      unit: hold.retry_unit, day: hold.day, reason: hold.reason, count: hold.count || 1,
      label: formatHoldItemLabel(hold.day, hold.segment, talentName(records.get(hold.retry_unit)?.unit?.talent)),
      step: talentName(records.get(hold.retry_unit)?.unit?.talent), first: hold.first || hold,
      evidence: records.get(hold.retry_unit) || hold,
    }));
    const listed = [...holds];
    for (const row of state.legacyHolds || []) {
      const sameDay = listed.filter(hold => hold.day === row.day);
      if (sameDay.some(failedHold)) continue;
      // The day keeps failing while other work waits on it, so the waiting
      // row stands for both. A file no retry can help never stands for the day.
      const waiting = sameDay.find(hold => !unretryableHold(hold));
      if (waiting) {
        Object.assign(waiting, { failed: true, displayReason: row.reason });
        continue;
      }
      holds.push({ key: 'day:' + row.day, day: row.day, failed: true,
        displayReason: row.reason, talent: typeof row.talent === 'string' ? row.talent : '',
        label: formatHoldItemLabel(row.day, '', row.talent && talentName(row.talent)), evidence: row });
    }
    const backfillError = state.work?.backfill?.consolidation_error;
    if (typeof backfillError === 'string' && backfillError.trim()) {
      const unreadable = state.work?.backfill?.consolidation_error_kind === 'unreadable';
      holds.push({
        key: 'backfill:consolidation',
        reason: 'backfill_consolidation_failed',
        label: window.JournalI18n.render('journal.window.health.work.hold.backfill.consolidation.label'),
        displayReason: window.JournalI18n.render(
          unreadable
            ? 'journal.window.health.work.hold.backfill.consolidation.unreadable'
            : 'journal.window.health.work.hold.backfill.consolidation.failed',
        ),
        evidence: { error: backfillError },
      });
    }
    // What failed and can be tried again comes first, then work that only
    // waits. Files no retry can help come last, in their own part of the list.
    const rows = [...new Map(holds.map(hold => [hold.key, hold])).values()];
    const part = hold => failedHold(hold) ? 0 : !unretryableHold(hold) ? 1 : unreadableHold(hold) ? 3 : 2;
    const inTime = (a, b) => {
      const [left, right] = [a.day || '~', b.day || '~'];
      return left < right ? -1 : left > right ? 1 : 0;
    };
    return rows.sort((a, b) => part(a) - part(b) || inTime(a, b));
  }

  // The list's rows: the steps that failed on one day share a row and one
  // "try again".
  function heldRows(holds) {
    const rows = [];
    const days = new Map();
    for (const hold of holds) {
      if (!hold.unit || !hold.day || unretryableHold(hold)) {
        rows.push(hold);
        continue;
      }
      const group = days.get(hold.day);
      if (group) {
        group.items.push(hold);
      } else {
        const first = { ...hold, items: [hold] };
        days.set(hold.day, first);
        rows.push(first);
      }
    }
    for (const row of days.values()) {
      if (row.items.length < 2) continue;
      row.key = 'units:' + row.day;
      row.label = formatHoldItemLabel(row.day, '', '');
      row.evidence = row.items.map(hold => hold.evidence);
    }
    return rows;
  }

  function heldRowLine(hold, reason) {
    const quantity = ['quantity', window.JournalI18n.cardinalQuantity(hold.items?.length || hold.count)];
    if (hold.items?.length > 1) {
      const steps = [...new Set(hold.items.map(item => item.step).filter(Boolean))];
      const args = [['day', hold.label], ['count', String(hold.items.length)], quantity];
      return steps.length
        ? window.JournalI18n.render('journal.window.health.work.hold.day.steps', [...args, ['steps', window.JournalI18n.list(steps)]])
        : window.JournalI18n.render('journal.window.health.work.hold.day.count', args);
    }
    const files = { corrupt_input: 'journal.window.health.work.hold.unreadable.files', no_audio_stream: 'journal.window.health.work.hold.silent.files' }[hold.reason];
    if (files) return window.JournalI18n.render(files, [['day', hold.label], ['count', Number(hold.count).toLocaleString(window.JournalI18n.formatLocale)], quantity]);
    return hold.count > 1 ? window.JournalI18n.render('journal.window.health.work.hold.reason.count', [['item', hold.label], ['reason', reason], ['count', String(hold.count)], quantity])
      : window.JournalI18n.render('journal.window.health.work.hold.reason', [['item', hold.label], ['reason', reason]]);
  }

  // The reprocess codes come before anything is asked for. `held` doesn't have
  // to: the journal also says it of a request it has saved, when that couldn't
  // be read back or didn't free the work. So a next press asks the owner first.
  const REPROCESS_REFUSED = ['missing_required_field', 'invalid_request_value', 'invalid_day', 'reprocess_past_only', 'reprocess_no_thinking_engine'];

  // Work stays listed until it has run, and each request for it may cost the
  // owner, so this page keeps the answers to its own, by what was asked for: a
  // step, or else a day or what holds the queue. They say what a press still has
  // to ask for, and what a row has to say of all it stands for now.
  const retries = new Map();
  const pressedRows = new Set();

  // What a press on several still has to ask for: not those saved. With all of
  // them saved, the press asks for the work `anew`.
  function retriesLeft(units) {
    const left = units.filter(unit => !retries.get(unit)?.saved);
    return left.length ? { units: left, anew: false } : { units, anew: true };
  }

  // The last request for each step: the page's turn it was answered in, and the
  // answer. One that is out has yet to be. `retries` forgets a step that leaves
  // the list, and this doesn't.
  const asks = new Map();
  const askedSince = (unit, began) => asks.get(unit)?.turn > began;
  const savedSince = (unit, began) => (askedSince(unit, began) && asks.get(unit).answer?.saved ? asks.get(unit).answer : null);

  // A press on several stops at an answer that nobody can vouch for, and at a
  // lock, also one that is over by then. What it didn't get to is told as not
  // sent, but for what another press asked for since this one `began`.
  const neverSent = (units, began) => units.filter(unit => !retries.get(unit)?.saved && !retries.get(unit)?.open && !askedSince(unit, began));
  function leftUnsent(units, began, told = retries) {
    const message = window.SolWrites.unsettledText('not_sent');
    neverSent(units, began).forEach(unit => told.set(unit, { settled: false, saved: false, open: false, message }));
  }

  // The presses on several that are still being sent, each as what it has left.
  // Without the page, a notice says so. The one that is out has its own.
  const sending = new Set();
  function tellUnsent() {
    const left = new Set([...sending].flatMap(rest => rest()));
    if (!left.size) return;
    window.AppServices?.notifications?.show({
      icon: 'triangle-alert',
      title: window.SolWrites.unsettledText('not_sent'),
      message: retryAllCount('journal.window.health.glance.work.retry', left.size),
      action: '/app/health/#processingHolds',
    });
  }

  // Asks for one piece of work again. No read shows a request that was saved,
  // so a lost reply stays unconfirmed. `settled`: the journal has answered for
  // this one, whatever it said. `late` hears an answer that came after all.
  async function postRetryWork(about, body, endpoint = '/app/health/api/retry-work', late = null) {
    const read = ({ state: outcome, value, error }) => {
      const reply = outcome === 'saved' ? value : error?.payload;
      const held = reply?.status === 'held';
      const settled = held || outcome === 'refused' || (outcome === 'saved' && Boolean(value?.status));
      const saved = settled && ['saved', 'queued'].includes(reply?.status);
      const open = outcome === 'unconfirmed' || (outcome === 'saved' && !settled);
      const answer = {
        settled,
        saved,
        // Nothing vouches for the one before it either, until one is answered.
        open: open || (!settled && Boolean(retries.get(about)?.open)),
        message: (settled && reply?.message) || (saved
          ? window.JournalI18n.render('journal.window.health.visible.text.your.request.is.saved')
          : unsavedText({ state: outcome === 'saved' ? 'unconfirmed' : outcome, error }, window.JournalI18n.render('journal.window.health.visible.text.this.work.could.not.be.retried'))),
      };
      retries.set(about, answer);
      asks.set(about, { turn: askNow().turn, answer });
      retriedAll?.hear(about, answer);
      return answer;
    };
    asks.set(about, { turn: Infinity });
    // It is on its way again, whatever kept it before.
    if (!retries.get(about)?.saved && !retries.get(about)?.open) {
      retries.delete(about);
      retriedAll?.hear(about);
    }
    return read(await changeHealth(endpoint, body, {
      subject: `retry:${body.unit || body.day || 'safety'}`,
      kind: 'retry',
      refused: REPROCESS_REFUSED,
      late: late && ((outcome) => late(read(outcome))),
    }));
  }

  // What to say of the requests for several pieces of work: how many were saved,
  // and of the others what can't be confirmed and what wasn't sent, or else why
  // one was refused. `told` holds the answers a press for all of them got, because
  // work that has run leaves `retries`. `gone` are open ones of steps that left.
  function retriedText(units, told = retries, others = answer => !answer.saved, gone = []) {
    const answers = [...gone, ...units.map(unit => told.get(unit) || retries.get(unit)).filter(Boolean)];
    const saved = answers.filter(answer => answer.saved).length;
    const unsettled = answers.filter(answer => !answer.settled);
    const unsaved = unsettled.length ? unsettled : answers.filter(others).slice(0, 1);
    return [window.JournalI18n.render('journal.window.health.work.hold.retry.all.result', [
      ['saved', String(saved)], ['total', String(units.length)],
      ['saved_quantity', window.JournalI18n.cardinalQuantity(saved)], ['total_quantity', window.JournalI18n.cardinalQuantity(units.length)]]),
    ...new Set(unsaved.map(answer => answer.message))].filter(Boolean).join(' ');
  }

  const unitsOf = hold => (hold.items || [hold]).map(item => item.unit).filter(Boolean);
  // What a request for a hold without a step is kept by.
  const wholeOf = hold => hold.day || hold.key;

  // The one row that says what became of a request without a step: the one it
  // was made on, or else the first of the same day, or else that of its steps.
  function tellsWhole(hold, holds) {
    const row = retries.get(wholeOf(hold))?.row;
    const same = holds.filter(other => !unretryableHold(other) && wholeOf(other) === wholeOf(hold));
    return hold === (same.find(other => other.key === row) || same.find(other => !unitsOf(other).length) || same[0]);
  }

  // Steps pressed on the row of this one that have left the list with nobody
  // able to say what became of the request.
  function goneFrom(hold, holds) {
    if (!hold.unit) return [];
    const listed = new Set(holds.flatMap(unitsOf));
    return [...retries.keys()].filter(unit => retries.get(unit).open && retries.get(unit).day === hold.day && !listed.has(unit));
  }

  // A row's line, for the steps it has now. Of one nobody asked for it only says
  // that it isn't among those saved, and a day that was is no word on a step.
  function retriedLine(hold, holds) {
    const units = unitsOf(hold);
    const answers = units.map(unit => retries.get(unit)).filter(Boolean);
    const gone = goneFrom(hold, holds).map(unit => retries.get(unit));
    const lines = units.length > 1 && answers.length ? [retriedText(units, undefined, undefined, gone)]
      : [...gone, ...answers.filter(answer => !answer.quiet)].map(answer => answer.message);
    const whole = retries.get(wholeOf(hold));
    if (whole && tellsWhole(hold, holds) && !(units.length && whole.saved)) lines.push(whole.message);
    return lines.filter((line, i) => line && !lines.slice(0, i).some(said => said.includes(line))).join(' ');
  }

  // Leaving for an item keeps the open list and its row on this history entry,
  // so back lands on them also when the page was loaded anew since. A later entry
  // copies the state but not the entry's id, so it opens as usual.
  function rememberHeldPlace(key) {
    const kept = window.history.state && typeof window.history.state === 'object' ? window.history.state : {};
    window.history.replaceState({ ...kept, healthHeld: { entry: kept.solRoute?.id || '', key } }, '');
  }

  let heldPlace = (() => {
    const entry = window.history?.state;
    const place = kept ? null : entry?.healthHeld;
    return place && place.entry === (entry.solRoute?.id || '') ? place : null;
  })();

  function restoreHeldPlace(section) {
    if (!heldPlace) return;
    const row = Array.from(section.querySelectorAll('.held-work-row')).find(item => item.dataset.key === heldPlace.key);
    if (!row) return;
    heldPlace = null;
    heldWorkDeepLinkScrolled = true;
    row.closest('[data-held-list]').open = true;
    requestAnimationFrame(() => {
      row.scrollIntoView({ block: 'center' });
      row.querySelector('a')?.focus?.({ preventScroll: true });
    });
  }

  // A file that can't be processed however often it is tried.
  function unreadableHold(hold) {
    return hold.reason === 'corrupt_input' || hold.reason === 'no_audio_stream';
  }

  function unretryableHold(hold) {
    return unreadableHold(hold) || hold.reason === 'backfill_consolidation_failed';
  }

  // Set-aside work that failed and a retry could finish. The headline and the
  // list's own total both count this: files no retry can help would leave a
  // warning that never clears, and work that only waits hasn't failed.
  function failedHold(hold) {
    return !unretryableHold(hold) && Boolean(hold.unit || hold.failed);
  }

  function heldReason(reason) {
    const reasons = {
      corrupt_input: window.JournalI18n.render('journal.window.health.window.explanation.the.recording.could.not.be.read'),
      no_audio_stream: window.JournalI18n.render('journal.window.health.window.explanation.the.recording.has.no.audio.stream'),
      'embedded-duration-budget': window.JournalI18n.render('journal.window.health.window.explanation.this.recording.exceeds.the.audio.processing'),
      'embedded-input-budget': window.JournalI18n.render('journal.window.health.window.explanation.this.recording.is.larger.than.the'),
      segment_prerequisites: window.JournalI18n.render('journal.window.health.window.explanation.waiting.for.the.recordings.on.this'),
      spending_confirmation: window.JournalI18n.render('journal.window.health.window.explanation.waiting.for.permission.to.process.older'),
      thinking_unavailable: window.JournalI18n.render('journal.window.health.window.explanation.choose.a.model.in.thinking.before'),
      retry_wait: window.JournalI18n.render('journal.window.health.window.explanation.waiting.before.another.attempt'),
      analysis_failed: window.JournalI18n.render('journal.window.health.window.explanation.analysis.has.failed.repeatedly'),
      schema_invalid: window.JournalI18n.render('journal.window.health.window.explanation.the.model.repeatedly.returned.an.unusable'),
      schema_validation_failed: window.JournalI18n.render('journal.window.health.window.explanation.the.model.repeatedly.returned.an.unusable'),
    };
    return reasons[reason] || (reason && reason.includes(' ') ? reason : window.JournalI18n.render('journal.window.health.window.explanation.this.processing.step.has.been.set'));
  }

  function heldWorkVerdict() {
    const action = { href: '#processingHolds', label: window.JournalI18n.render('journal.window.health.label.view.queued.work') };
    const inventory = state.work?.inventory;
    const workStale = inventory && !(Date.now() >= inventory.as_of_ms
        && Date.now() - Math.max(inventory.as_of_ms, inventory.next_pass_ms ?? inventory.as_of_ms) < 180000);
    if (state.heldWorkCurrent && queuedWorkHolds(state.heldWorkSnapshot).length) return { key: 'HEALTH_GLANCE_WORK_HELD', vars: {}, action };
    const unlisted = workStale || state.work?.error;
    const failingDays = reading('state') ? state.legacyHolds?.length || 0 : 0;
    if (!failingDays && unlisted) {
      return { key: 'HEALTH_GLANCE_WORK_UNAVAILABLE', vars: {}, action };
    }
    if (!failingDays && !state.heldWorkCurrent) {
      const grace = state.queuedWorkAuthoritySeen !== true && typeof state.loadedAt === 'number' && !isOld(state.loadedAt, 15000);
      return grace ? null : { key: 'HEALTH_GLANCE_WORK_UNAVAILABLE', vars: {}, action };
    }
    // An old count says nothing about now.
    const retryable = unlisted ? failingDays : reading('state') ? setAsideHolds().filter(failedHold).length : 0;
    return retryable ? {
      key: 'HEALTH_GLANCE_WORK_RETRY',
      vars: { count: retryable },
      // A note under the line, as today leaves it out of its own. Today does
      // warn about a day that keeps failing, so with one of those this leads.
      calm: !failingDays,
      action: { href: '#processingHolds', label: window.JournalI18n.render('journal.window.health.label.view.set.aside') },
    } : null;
  }

  let heldWorkDeepLinkScrolled = cameBack;
  // The page each part of the list is on.
  const heldWorkPage = { work: 0, files: 0, ...kept?.heldPages };
  const HELD_WORK_PAGE_SIZE = 30;

  // One page of a part's rows, with that part's page buttons drawn to match.
  function heldWorkPageRows(section, part, holds) {
    const pages = Math.max(1, Math.ceil(holds.length / HELD_WORK_PAGE_SIZE));
    const placed = heldPlace ? holds.findIndex(hold => hold.key === heldPlace.key) : -1;
    if (placed >= 0) heldWorkPage[part] = Math.floor(placed / HELD_WORK_PAGE_SIZE);
    // The list is drawn before all of it is read, so until then a page it doesn't have is still the owner's.
    const page = Math.min(heldWorkPage[part], pages - 1);
    if (state.work && state.heldWorkCurrent) heldWorkPage[part] = page;
    const list = section.querySelector(`[data-held-list="${part}"]`);
    const pager = list?.querySelector('nav');
    if (pager) {
      pager.hidden = pages === 1;
      pager.querySelector('span').textContent = window.JournalI18n.render('journal.window.health.work.hold.page', [['page', String(page + 1)], ['pages', String(pages)]]);
      const previous = pager.querySelector('[data-held-previous]');
      const next = pager.querySelector('[data-held-next]');
      previous.disabled = page === 0;
      next.disabled = page === pages - 1;
      // The new page may be shorter than the one it replaces, so the list's
      // top comes into view. Focus stays on the button, or on its neighbour
      // once the button has nowhere left to go.
      const turn = (button, other, by) => {
        heldWorkPage[part] = page + by;
        renderHeldWork();
        list.scrollIntoView({ block: 'start' });
        (button.disabled ? other : button).focus({ preventScroll: true });
      };
      previous.onclick = () => turn(previous, next, -1);
      next.onclick = () => turn(next, previous, 1);
    }
    return holds.slice(page * HELD_WORK_PAGE_SIZE, (page + 1) * HELD_WORK_PAGE_SIZE);
  }

  function renderHeldWork() {
    const section = document.getElementById('processingHolds');
    if (!section) return;
    const setAside = setAsideHolds();
    const queuedHolds = queuedWorkHolds(state.heldWorkSnapshot);
    const files = setAside.filter(unreadableHold);
    const work = [...queuedHolds, ...heldRows(setAside.filter(hold => !unreadableHold(hold)))];
    const holds = [...work, ...files];
    const inventory = state.work?.inventory;
    // Work that left the list and is held again is a new failure. A request for
    // it that nobody could confirm is still told, on the row of its day's steps.
    if (inventory) {
      const held = new Set([...(inventory.holds || []).map(hold => hold.retry_unit),
        ...holds.filter(hold => !unretryableHold(hold)).map(wholeOf)]);
      const days = new Set(holds.filter(hold => hold.unit).map(hold => hold.day));
      retries.forEach(({ open, day }, about) => { if (!held.has(about) && !(open && days.has(day))) retries.delete(about); });
    }
    const workStale = inventory && !(Date.now() >= inventory.as_of_ms
        && Date.now() - Math.max(inventory.as_of_ms, inventory.next_pass_ms ?? inventory.as_of_ms) < 180000);
    const current = state.heldWorkCurrent && !workStale && !state.work?.error;
    section.hidden = current && holds.length === 0;
    section.dataset.current = String(current);
    const summaryEl = section.querySelector('[data-held-work-summary]');
    if (summaryEl) {
      const itemCount = counted => counted.reduce((sum, hold) => sum + (Number(hold.count) || 1), 0);
      const queueAggregate = queuedHolds.find(hold => hold.key === 'queue');
      const queuedItems = itemCount(queueAggregate ? [queueAggregate] : queuedHolds);
      const totalItems = itemCount(setAside);
      const retryableItems = setAside.filter(failedHold).length;
      const fmtInt = (value) => Number(value || 0).toLocaleString(window.JournalI18n.formatLocale);
      const total = (id, items) => window.JournalI18n.render(id, [['total', fmtInt(items)], ['quantity', window.JournalI18n.cardinalQuantity(items)]]);
      const lines = [];
      if (totalItems > 0) {
        lines.push(retryableItems > 0 && retryableItems < totalItems
          ? window.JournalI18n.render('journal.window.health.work.hold.summary.retryable', [
              ['total', fmtInt(totalItems)],
              ['retryable', fmtInt(retryableItems)],
              ['total_quantity', window.JournalI18n.cardinalQuantity(totalItems)],
            ])
          : total('journal.window.health.work.hold.summary.aside', totalItems));
      }
      if (queuedItems > 0) lines.push(total('journal.window.health.work.hold.summary.all', queuedItems));
      summaryEl.hidden = lines.length === 0;
      summaryEl.textContent = lines.join(' ');
    }
    const notice = section.querySelector('[data-held-work-notice]');
    const fmtTs = (ms) => window.JournalFormat?.relativeTimestamp ? window.JournalFormat.relativeTimestamp(ms) : new Date(ms).toLocaleString(window.JournalI18n?.formatLocale);
    notice.textContent = workStale ? window.JournalI18n.render('journal.window.health.work.hold.stale', [['checked_at', fmtTs(inventory.as_of_ms)]]) : current ? '' : state.heldWorkSnapshot
      ? window.JournalI18n.render('journal.window.health.work.hold.unavailable', [['checked_at', fmtTs(state.heldWorkSnapshot.observedAt)]])
      : window.JournalI18n.render('journal.window.health.visible.text.queued.work.status.is.unavailable');
    notice.hidden = current;
    const rows = section.querySelector('[data-held-work-rows]');
    const fileRows = section.querySelector('[data-held-file-rows]');
    section.querySelector('[data-held-list="work"]').hidden = work.length === 0;
    // Work the queue is holding was never set aside, so it goes by its own name.
    section.querySelector('[data-held-work-label]').textContent = window.JournalI18n.render(work.length > queuedHolds.length
      ? 'journal.window.health.disclosure.label.review.items.on.hold' : 'journal.window.health.label.view.queued.work');
    const fileList = section.querySelector('[data-held-list="files"]');
    fileList.hidden = files.length === 0;
    if (files.length) {
      const count = files.reduce((sum, hold) => sum + hold.count, 0);
      const days = new Set(files.map(hold => hold.day)).size;
      fileList.querySelector('[data-held-files-line]').textContent = window.JournalI18n.render('journal.window.health.work.hold.files.aside', [
        ['count', count.toLocaleString(window.JournalI18n.formatLocale)], ['quantity', window.JournalI18n.cardinalQuantity(count)],
        ['days', days.toLocaleString(window.JournalI18n.formatLocale)], ['days_quantity', window.JournalI18n.cardinalQuantity(days)],
      ]);
    }
    const visible = [...heldWorkPageRows(section, 'work', work), ...heldWorkPageRows(section, 'files', files)];
    const keys = new Set(visible.map(hold => hold.key));
    // The key goes by what is set aside now. A row with any of the same steps, or
    // the same day's, is still that row, and a pressed one also while the list
    // shows another page: focus, and the press while it is out, stay with it.
    const isRowOf = hold => (row) => unitsOf(hold).some(unit => row.heldUnits.includes(unit))
      || (Boolean(hold.day) && !unretryableHold(hold) && row.heldDay === hold.day);
    pressedRows.forEach((row) => { if (!holds.some(hold => isRowOf(hold)(row))) pressedRows.delete(row); });
    const known = Array.from(new Set([...section.querySelectorAll('.held-work-row'), ...pressedRows]));
    const existingRows = new Map(known.filter(row => keys.has(row.dataset.key)).map(row => [row.dataset.key, row]));
    const spare = known.filter(row => !keys.has(row.dataset.key));
    // The day's own rows choose first.
    for (const hold of visible.filter(item => !existingRows.has(item.key)).sort((a, b) => !unitsOf(b).length - !unitsOf(a).length)) {
      const at = spare.findIndex(row => !holds.some(other => other.key === row.dataset.key) && isRowOf(hold)(row));
      if (at < 0) continue;
      spare[at].dataset.key = hold.key;
      existingRows.set(hold.key, spare.splice(at, 1)[0]);
    }
    spare.forEach(row => row.remove());
    const drawn = new Map([[rows, 0], [fileRows, 0]]);
    for (const hold of visible) {
      let row = existingRows.get(hold.key);
      if (!row) {
        row = document.createElement('div');
        row.className = 'held-work-row';
        row.dataset.key = hold.key;
        const line = document.createElement('p');
        const details = document.createElement('details');
        const summary = document.createElement('summary');
        summary.textContent = window.JournalI18n.render('journal.window.health.visible.text.technical.details');
        details.append(summary, document.createElement('pre'));
        const retry = document.createElement('button');
        retry.type = 'button';
        retry.className = 'action-btn';
        retry.textContent = window.JournalI18n.render('journal.window.health.visible.text.try.again');
        const guidance = document.createElement('p');
        guidance.className = 'held-work-guidance';
        guidance.dataset.holdGuidance = '';
        guidance.hidden = true;
        const feedback = document.createElement('p');
        feedback.dataset.retryFeedback = '';
        feedback.setAttribute('role', 'status');
        row.append(line, retry, guidance, feedback, details);
      }
      // Only a row out of its place moves, so a refresh leaves focus alone.
      const host = unreadableHold(hold) ? fileRows : rows;
      const place = drawn.get(host);
      if (host.children[place] !== row) host.insertBefore(row, host.children[place] || null);
      drawn.set(host, place + 1);
      const names = { daily: window.JournalI18n.render('journal.window.health.status.daily.processing'), activity: window.JournalI18n.render('journal.window.health.status.activity.processing'),
        segment: window.JournalI18n.render('journal.window.health.status.segment.processing'), flush: window.JournalI18n.render('journal.window.health.status.finishing.activities'), weekly: window.JournalI18n.render('journal.window.health.status.weekly.reflection'),
        indexer: window.JournalI18n.render('journal.window.health.status.search.updates') };
      const scope = hold.partition
        ? names[hold.partition] || scheduleName(hold.partition) || window.JournalI18n.render('journal.window.health.status.queued.processing')
        : window.JournalI18n.render('journal.window.health.status.all.queued.work');
      const reason = hold.displayReason || heldReason(hold.reason);
      let line;
      if (hold.label) {
        line = heldRowLine(hold, reason);
      } else {
        const id = state.heldWorkCurrent ? 'journal.window.health.work.hold.tasks.current'
          : 'journal.window.health.work.hold.tasks.last.check';
        line = window.JournalI18n.render(id, [['scope', scope], ['count', String(hold.count)],
          ['quantity', window.JournalI18n.cardinalQuantity(hold.count)]]);
      }
      row.heldUnits = unitsOf(hold);
      row.heldDay = row.heldUnits.length || unretryableHold(hold) ? null : hold.day;
      row.dataset.place = `held:${hold.key}`;
      row.querySelector('p').textContent = line;
      const feedback = row.querySelector('[data-retry-feedback]');
      const said = row.asking ? feedback.textContent : retriedLine(hold, holds);
      if (feedback.textContent !== said) feedback.textContent = said;
      row.querySelector('pre').textContent = JSON.stringify(hold.evidence, null, 2);
      const retry = row.querySelector('button');
      const guidance = row.querySelector('[data-hold-guidance]');
      const unretryable = hold.reason === 'corrupt_input' || hold.reason === 'no_audio_stream';
      const noManualRetry = hold.reason === 'backfill_consolidation_failed';
      if (unretryable) {
        retry.hidden = true;
        retry.onclick = null;
        if (guidance) {
          const href = integritySegmentHref(hold.day, hold.first?.stream, hold.first?.segment);
          // A refresh leaves the same link in place, and focus on it.
          if ((guidance.querySelector('a')?.getAttribute('href') || '') !== (href || '')) guidance.replaceChildren();
          if (href && !guidance.querySelector('a')) {
            const link = document.createElement('a');
            link.href = href;
            link.dataset.placePart = 'open';
            link.textContent = window.JournalI18n.render('journal.window.health.work.hold.open.transcripts');
            link.addEventListener('click', () => rememberHeldPlace(hold.key));
            guidance.appendChild(link);
          }
          guidance.hidden = !href;
        }
      } else if (noManualRetry) {
        retry.hidden = true;
        retry.onclick = null;
        if (guidance) {
          guidance.hidden = true;
          guidance.replaceChildren();
        }
      } else {
        retry.hidden = false;
        // A day held only for permission can still be run on its own; the one
        // choice that lets all older work run sits beside it.
        const allowOffered = hold.reason === 'spending_confirmation' && !hold.unit
          && state.work?.confirmation_available === true && state.work?.history_confirmed !== true;
        retry.textContent = window.JournalI18n.render(allowOffered
          ? 'journal.window.health.backlog.action.process.now' : 'journal.window.health.visible.text.try.again');
        if (guidance) {
          const links = [];
          if (hold.talent && typeof hold.day === 'string' && /^\d{8}$/.test(hold.day)) {
            const link = document.createElement('a');
            link.href = `/app/thinking/#runs/${encodeURIComponent(hold.day)}/${encodeURIComponent(hold.talent)}`;
            link.dataset.placePart = 'open';
            link.textContent = window.JournalI18n.render('journal.window.health.work.hold.see.what.went.wrong');
            links.push(link);
          }
          if (allowOffered) {
            const link = document.createElement('a');
            link.href = '#workProgress';
            link.textContent = window.JournalI18n.render('journal.window.health.work.hold.allow.older.work');
            link.addEventListener('click', (event) => {
              event?.preventDefault?.();
              openAllowConfirm();
            });
            links.push(link);
          }
          guidance.replaceChildren(...links);
          guidance.hidden = links.length === 0;
        }
        retry.onclick = async () => {
          if (window.SolFocus.isBusy(retry)) return;
          window.SolFocus.setBusy(retry, true);
          pressedRows.add(row);
          row.asking = true;
          feedback.textContent = window.JournalI18n.render('journal.window.health.visible.text.checking.this.work');
          try {
            const endpoint = hold.unit || !hold.day ? '/app/health/api/retry-work' : '/app/health/api/reprocess';
            const units = hold.items ? hold.items.map(item => item.unit) : [hold.unit];
            const left = retriesLeft(units);
            if (left.anew) units.forEach(unit => retries.delete(unit));
            // What the row said of the whole day, or of a step that left, has been read.
            if (hold.unit && tellsWhole(hold, holds)) retries.delete(hold.day);
            goneFrom(hold, holds).forEach(unit => retries.delete(unit));
            const still = window.solContinuity.visit();
            const began = askNow().turn;
            let reached = 0;
            const rest = () => neverSent(left.units.slice(reached), began);
            sending.add(rest);
            for (const unit of left.units) {
              if (!still()) break;
              reached += 1;
              // Saved meanwhile, as one of all that is set aside.
              if (savedSince(unit, began)) continue;
              const wasOpen = retries.get(unit)?.open;
              const body = unit ? { unit } : hold.day ? { day: hold.day, flavor: 'process-now' } : { safety: true };
              const from = { row: hold.key, day: unit && hold.day };
              const answer = await postRetryWork(unit || wholeOf(hold), body, endpoint, (late) => {
                Object.assign(late, from);
                renderHeldWork();
              });
              Object.assign(answer, from);
              // Nothing vouches for this one, so the rest wait for the owner.
              // One already open is passed over: the owner has been asked.
              if (!answer.settled && !wasOpen) break;
            }
            sending.delete(rest);
            leftUnsent(left.units.slice(reached), began);
            row.asking = false;
            renderHeldWork();
            await loadHealthState();
          } finally {
            row.asking = false;
            window.SolFocus.setBusy(retry, false);
          }
        };
      }
    }
    renderRetryAll(section, holds);
    const supportEl = section.querySelector('[data-held-work-support]');
    supportEl.hidden = holds.length === 0;
    if (holds.length > 0 && window.BackupStatus?.helpAction) {
      const heading = window.JournalI18n.render('journal.window.health.section.heading.set.aside.work');
      const details = holds
        .map(hold => [hold.day, hold.reason, hold.detail || hold.error || ''].filter(Boolean).join(': '))
        .filter(Boolean);
      const message = details.join('\n') || heading;
      const sig = `${heading}\0${message}`;
      if (supportEl.dataset.helpSignature !== sig || !supportEl.querySelector('.backup-way-out-help')) {
        const help = window.BackupStatus.helpAction(
          { app: 'health', code: 'processing_holds', message },
          heading,
        );
        help.classList.add('integrity-link');
        supportEl.replaceChildren(help);
        supportEl.dataset.helpSignature = sig;
      }
    }
    restoreHeldPlace(section);
    if (!section.hidden && !heldWorkDeepLinkScrolled && window.location.hash === '#processingHolds') {
      openHeldWork();
    }
  }

  // "Try all" for set-aside retries. The set is the one the owner confirmed:
  // it is captured when the confirm opens, and renders leave it alone until
  // the loop has finished.
  let retryAll = null;
  let retriedAll = null; // What hears the answers for the last one's work

  function retryAllUnits(holds) {
    return holds.filter(hold => hold.unit && !unretryableHold(hold)).map(hold => hold.unit);
  }

  function retryAllCount(id, count) {
    return window.JournalI18n.render(id, [['count', String(count)], ['quantity', window.JournalI18n.cardinalQuantity(count)]]);
  }

  function renderRetryAll(section, holds) {
    const block = section.querySelector('[data-held-retry-all]');
    if (!block) return;
    const open = block.querySelector('[data-held-retry-all-open]');
    const confirm = block.querySelector('[data-held-retry-all-confirm]');
    const confirmButton = block.querySelector('[data-held-retry-all-confirm-button]');
    const cancel = block.querySelector('[data-held-retry-all-cancel]');
    const result = section.querySelector('[data-held-retry-all-result]');
    if (retryAll) return;
    const units = retryAllUnits(setAsideHolds());
    // A saved retry runs only when thinking is available.
    block.hidden = units.length < 2 || state.work?.thinking_available !== true;
    confirm.hidden = true;
    if (block.hidden) return;
    open.textContent = retryAllCount('journal.window.health.work.hold.retry.all.open', units.length);
    window.SolFocus.setBusy(open, false);
    open.onclick = () => {
      if (retryAll?.running) return;
      const listed = retryAllUnits(setAsideHolds());
      if (listed.length < 2) return;
      const left = retriesLeft(listed);
      const chosen = left.units;
      retryAll = { ...left, began: askNow().turn, running: false };
      result.hidden = true;
      result.textContent = '';
      const body = block.querySelector('[data-held-retry-all-body]');
      body.textContent = [retryAllCount('journal.window.health.work.hold.retry.all.body', chosen.length),
        state.work?.confirmation_available === true ? window.JournalI18n.render('journal.window.health.work.hold.retry.all.charge') : '']
        .filter(Boolean).join(' ');
      confirmButton.textContent = retryAllCount('journal.window.health.work.hold.retry.all.confirm', chosen.length);
      confirm.hidden = false;
      cancel.focus?.();
    };
    cancel.onclick = () => {
      if (retryAll?.running) return;
      retryAll = null;
      confirm.hidden = true;
      open.focus?.();
      renderHeldWork();
    };
    confirmButton.onclick = async () => {
      if (!retryAll || retryAll.running) return;
      const { units, began } = retryAll;
      retryAll.running = true;
      if (retryAll.anew) units.forEach(unit => retries.delete(unit));
      const controls = [open, confirmButton, cancel];
      controls.forEach(control => window.SolFocus.setBusy(control, true));
      result.hidden = false;
      // What a row's own press has saved since the question opened counts, too.
      const told = new Map(units.map(unit => [unit, savedSince(unit, began)]).filter(([, answer]) => answer));
      const tellAll = () => { result.textContent = retriedText(units, told, () => false); };
      // Also an answer to a row's own press, and one that comes after the result.
      // Without one, the step is on its way again.
      const hear = (unit, answer = null) => {
        if (!units.includes(unit) || told.get(unit)?.saved) return;
        if (answer) told.set(unit, answer);
        else if (!told.get(unit)?.open) told.delete(unit);
        if (!retryAll) tellAll();
      };
      retriedAll = { hear };
      const still = window.solContinuity.visit();
      let reached = 0;
      const rest = () => neverSent(units.slice(reached), began);
      sending.add(rest);
      for (const unit of units) {
        if (!still()) break;
        reached += 1;
        result.textContent = window.JournalI18n.render('journal.window.health.work.hold.retry.all.progress', [
          ['done', String(reached)], ['total', String(units.length)], ['quantity', window.JournalI18n.cardinalQuantity(units.length)]]);
        // Saved meanwhile, by its own row.
        if ((told.get(unit) || retries.get(unit))?.saved) continue;
        // One not saved says why on its own row. One saved leaves it to the
        // result of them all, unless its row has others.
        const tellRow = (answer) => {
          const row = Array.from(section.querySelector('[data-held-work-rows]')?.children || []).find(r => r.heldUnits?.includes(unit));
          answer.quiet = answer.saved && !(row?.heldUnits.length > 1);
          renderHeldWork();
        };
        const wasOpen = retries.get(unit)?.open;
        const asked = postRetryWork(unit, { unit }, undefined, tellRow);
        renderHeldWork();
        const answer = await asked;
        tellRow(answer);
        // Nothing vouches for this one, so the rest wait for the owner. One
        // already open is passed over: the owner has been asked.
        if (!answer.settled && !wasOpen) break;
      }
      sending.delete(rest);
      leftUnsent(units.slice(reached), began, told);
      retryAll = null;
      controls.forEach(control => window.SolFocus.setBusy(control, false));
      confirm.hidden = true;
      tellAll();
      result.focus?.();
      await loadHealthState();
    };
  }

  // Opens the held-work list and brings it into view. Consumes the load-time
  // deep link too, so a later render never scrolls the owner back here.
  function openHeldWork() {
    heldWorkDeepLinkScrolled = true;
    const section = document.getElementById('processingHolds');
    if (!section) return;
    const list = section.querySelector('[data-held-list="work"]');
    if (list) list.open = true;
    requestAnimationFrame(() => section.scrollIntoView({ block: 'start' }));
  }

  function selectIntegrityGlance(currentState) {
    const receipt = currentState?.integrity;
    const disk = currentState?.journalDisk || receipt?.journal_disk || null;
    if (!receipt && !(disk && disk.low === true)) return null;
    const findings = Array.isArray(receipt?.findings)
      ? receipt.findings.filter(f => f && typeof f === 'object')
      : [];
    let urgent = findings.filter(f => f.tier === 1).length;
    if (disk && disk.low === true && !findings.some(f => f.kind === 'low_disk_space')) {
      urgent += 1;
    }
    const action = {
      href: '#integrity',
      label: window.JournalI18n.render('journal.window.health.glance.integrity.action'),
    };
    if (urgent > 0) {
      return { key: 'HEALTH_GLANCE_INTEGRITY_ATTENTION', vars: { count: urgent }, action };
    }
    if (receipt?.state === 'unavailable' || receipt?.unavailable === true) {
      return { key: 'HEALTH_GLANCE_INTEGRITY_UNAVAILABLE', vars: {}, action };
    }
    if (receipt?.state === 'incomplete' || receipt?.incomplete === true || Number(receipt?.days_unreadable || 0) > 0) {
      return { key: 'HEALTH_GLANCE_INTEGRITY_INCOMPLETE', vars: {}, action };
    }
    return null;
  }

	  function selectGlanceSentence(state, now) {
    const activeAgents = unheard('cortex', state) ? 0 : Array.from(state.agents.values()).filter(agent => agent.event !== 'finish' && agent.event !== 'error').length;
    const activeImports = Array.from(state.imports.values()).filter(imp => imp.event !== 'completed' && imp.event !== 'error' && !importUnheard(imp, state)).length;
    const staleHeartbeats = state.health?.stale_heartbeats || [];

    if (state.connected === false && connectError === true) {
      return { key: 'HEALTH_GLANCE_SERVICES_UNREACHABLE', vars: {} };
    }

    // What the state said is said here only while it holds; its cards date it.
    const saved = reading('state');
    if (saved && state.storagePrivacy && !state.storagePrivacy.private && !state.storagePrivacy.consented) {
      return { key: 'HEALTH_GLANCE_STORAGE_PRIVACY', vars: { message: state.storagePrivacy.message },
        action: { href: '#storagePrivacy', label: window.JournalI18n.render('journal.window.health.label.review.folder.privacy') } };
    }

    // An old status says nothing about the services now.
    const statusLost = state.supervisorSeen === false;
    if (state.crashed.size > 0 && !statusLost) {
      const names = Array.from(state.crashed.keys()).sort();
      return {
        key: names.length === 1 ? 'HEALTH_GLANCE_SERVICE_ATTENTION' : 'HEALTH_GLANCE_SERVICES_ATTENTION',
        vars: names.length === 1
          ? { services: serviceName(names[0]) }
          : { count: names.length, services: window.JournalI18n.list(names.map(serviceName)) },
      };
    }

    // A stale check-in is a journal run that stopped updating its heartbeat:
    // an earlier run here or one on another computer, never a service of this
    // run. It keeps the page off green, with its own sentence and its names as
    // written.
    if (staleHeartbeats.length > 0 && !statusLost) {
      const names = Array.from(new Set(staleHeartbeats.map(String))).sort();
      return names.length === 1
        ? { key: 'HEALTH_GLANCE_CHECKIN_STALE', vars: { run: names[0] } }
        : { key: 'HEALTH_GLANCE_CHECKINS_STALE', vars: { count: names.length, runs: window.JournalI18n.list(names) } };
    }

    const brain = reading('brain');
    const brainVerdict = { key: 'HEALTH_GLANCE_BRAIN_ATTENTION', vars: { headline: brain?.headline || '' } };
    const settingUp = brain?.state === 'blocked'
      && (brain.progressing || brain.reason_code === 'thinking_engine_not_chosen');
    if (!settingUp && brain && ['blocked', 'unhealthy'].includes(brain.state)) return brainVerdict;

    // Device delivery is part of the verdict, not only of the rows below it.
    const deviceVerdict = selectDeviceVerdict();
    const deviceUnassessed = deviceVerdict && ['HEALTH_GLANCE_DEVICES_UNAVAILABLE', 'HEALTH_GLANCE_DEVICES_UNKNOWN'].includes(deviceVerdict.key);
    const quietDevice = deviceVerdict && ['HEALTH_GLANCE_DEVICE_SILENT', 'HEALTH_GLANCE_DEVICE_SILENT_NO_AGE', 'HEALTH_GLANCE_DEVICES_SILENT'].includes(deviceVerdict.key);
    if (deviceVerdict && !deviceUnassessed && !quietDevice) return deviceVerdict;

    const workVerdict = heldWorkVerdict();
    const searchFailing = saved && state.searchIndex?.state === 'failing';
    if (workVerdict?.key === 'HEALTH_GLANCE_WORK_HELD' && !searchFailing) return workVerdict;

    if (searchFailing && state.searchIndex.text) {
      return {
        key: 'HEALTH_GLANCE_BRAIN_ATTENTION',
        vars: { headline: state.searchIndex.text },
      };
    }

    const integrityVerdict = saved ? selectIntegrityGlance(state) : null;
    if (integrityVerdict?.key === 'HEALTH_GLANCE_INTEGRITY_ATTENTION') return integrityVerdict;

    const backupVerdict = state.backupView.tone !== 'neutral'
      ? { key: 'HEALTH_GLANCE_BACKUP', vars: { headline: state.backupView.text },
        action: { href: '#backup', label: window.JournalI18n.render('journal.window.health.label.view.backup.details') } } : null;
    if (state.backupView.tone === 'attention') return backupVerdict;
    if (workVerdict?.key === 'HEALTH_GLANCE_WORK_RETRY' && !workVerdict.calm) return workVerdict;
    if (integrityVerdict?.key === 'HEALTH_GLANCE_INTEGRITY_INCOMPLETE') return integrityVerdict;

    if (quietDevice) return deviceVerdict;
    const clients = Array.from(state.clients.values());
    // A device isn't silent while it's the page that hears nothing.
    if (!deviceUnassessed && !unheard('observe', state) && clients.length > 0 && clients.every(client => isOld(client.lastSeen, STALE_MS, now))) {
      return {
        key: 'HEALTH_GLANCE_CLIENT_SILENT',
        action: GLANCE_DEVICES_ACTION,
      };
    }

    // What is known to be wrong is all above. From here on, what isn't known.
    if (deviceVerdict) return deviceVerdict;
    if (workVerdict && !workVerdict.calm) return workVerdict;
    if (integrityVerdict) return integrityVerdict;
    if (backupVerdict) {
      return { key: 'HEALTH_GLANCE_BACKUP', vars: { headline: state.backupView.text },
        action: { href: '#backup', label: window.JournalI18n.render('journal.window.health.label.view.backup.details') } };
    }

    // So is work of a day, or set aside, that the journal couldn't read. A few
    // days that can be named are a note under the line instead. A pass that only
    // isn't finished is no such thing.
    if (state.mediaFailed || saved === null || (saved?.work?.inventory?.unreadable?.length && !unreadDays(saved.work.inventory).length)
      || saved?.work?.retry_errors?.length) {
      return { key: 'HEALTH_GLANCE_WORK_UNAVAILABLE', vars: {} };
    }
    // An answer can also say that it doesn't know. A new journal's answers do,
    // until its first pass, and that is no problem.
    if (saved && !saved.backlog?.not_yet) {
      if (saved.backlog?.degraded === true || ['stale', 'unknown'].includes(saved.backlog?.freshness?.state)) {
        return { key: 'HEALTH_GLANCE_BRAIN_ATTENTION', vars: { headline: saved.backlog.verdict } };
      }
      // A read-only journal never takes stock of its work: nothing is queued there.
      if (saved.work?.inventory === null && !state.readOnly) return { key: 'HEALTH_GLANCE_WORK_UNAVAILABLE', vars: {} };
    }
    // Nothing tells the page how a check of thinking ended, so it reads as one
    // for as long as a read may stay out.
    if (brain === null || (brain?.state === 'checking' && isOld(checkingSince, 30000, now))) return { key: 'HEALTH_GLANCE_BRAIN_UNAVAILABLE', vars: {} };
    if (brain?.state === 'unknown') return brainVerdict;
    // Thinking reports all the time, also when nothing runs. Not heard for as
    // long, it is unavailable, as the vitals say.
    if (state.cortexAwaitedSince && isOld(state.cortexAwaitedSince, 30000, now)) return { key: 'HEALTH_GLANCE_BRAIN_UNAVAILABLE', vars: {} };

    // A part that hasn't answered yet is no answer, good or bad.
    if (state.searchChecking || state.mediaChecking || !state.heldWorkCurrent || ['brain', 'state', 'devices', 'backup'].some(name => reading(name) === undefined)
      || brain.state === 'checking' || state.cortexAwaitedSince) {
      return { key: 'HEALTH_GLANCE_CHECKING', vars: {} };
    }

    if (settingUp) return { key: 'HEALTH_GLANCE_BRAIN_SETUP', vars: brainVerdict.vars };

    if (activeAgents > 0 || activeImports > 0) {
      const catchingUp = activeAgents + activeImports;
      return {
        key: 'HEALTH_GLANCE_CATCHING_UP',
        vars: {
          count: catchingUp,
          age: ageAgo(now - (state.lastEventTs || now)),
        },
      };
    }

    if (state.services.size > 0 || state.crashed.size > 0) {
      return {
        key: 'HEALTH_GLANCE_OK',
        vars: {},
      };
    }

    return null;
  }

  function formatGlanceSentence(selection) {
    if (!selection) return '';
    const vars = selection.vars || {};
    if (selection.key === 'HEALTH_GLANCE_STORAGE_PRIVACY') return vars.message || '';
    if (selection.key === 'HEALTH_GLANCE_BACKUP' || selection.key === 'HEALTH_GLANCE_BRAIN_ATTENTION' || selection.key === 'HEALTH_GLANCE_BRAIN_SETUP') {
      return vars.headline || '';
    }
    const id = HEALTH_GLANCE_MESSAGES[selection.key];
    if (!id) return '';
    const args = Object.entries(vars).map(([key, value]) => [key, String(value ?? '')]);
    if (Object.hasOwn(vars, 'count')) args.push(['quantity', window.JournalI18n.cardinalQuantity(vars.count)]);
    return window.JournalI18n.render(id, args);
  }

  const GLANCE_ATTENTION_KEYS = new Set([
    'HEALTH_GLANCE_STORAGE_PRIVACY',
    'HEALTH_GLANCE_BACKUP',
    'HEALTH_GLANCE_SERVICES_UNREACHABLE',
    'HEALTH_GLANCE_SERVICE_ATTENTION',
    'HEALTH_GLANCE_SERVICES_ATTENTION',
    'HEALTH_GLANCE_BRAIN_ATTENTION',
    'HEALTH_GLANCE_CHECKIN_STALE',
    'HEALTH_GLANCE_CHECKINS_STALE',
    'HEALTH_GLANCE_DEVICE_FAILING',
    'HEALTH_GLANCE_DEVICES_FAILING',
    'HEALTH_GLANCE_DEVICE_SECURITY',
    'HEALTH_GLANCE_DEVICES_SECURITY',
    'HEALTH_GLANCE_DEVICES_UNAVAILABLE',
    'HEALTH_GLANCE_WORK_HELD',
    'HEALTH_GLANCE_WORK_RETRY',
    'HEALTH_GLANCE_BRAIN_UNAVAILABLE',
    'HEALTH_GLANCE_WORK_UNAVAILABLE',
    'HEALTH_GLANCE_INTEGRITY_ATTENTION',
    'HEALTH_GLANCE_INTEGRITY_INCOMPLETE',
    'HEALTH_GLANCE_INTEGRITY_UNAVAILABLE',
  ]);

  // Anything the verdict calls out has to be somewhere the owner can go.
  function renderGlanceVerdict(selection) {
    const line = elements.healthGlanceSentence;
    // The state warning and its controls already occupy this line. Keep any
    // more pressing problem alongside them.
    line.hidden = reading('state') === null && selection?.key === 'HEALTH_GLANCE_WORK_UNAVAILABLE';
    line.textContent = formatGlanceSentence(selection);
    const action = selection && selection.action;
    if (action) {
      line.appendChild(document.createTextNode(' '));
      const link = document.createElement('a');
      link.className = 'glance-action';
      link.href = action.href;
      link.textContent = `${action.label} →`;
      line.appendChild(link);
    }
    elements.healthGlance?.classList.toggle(
      'glance-attention',
      Boolean(selection && GLANCE_ATTENTION_KEYS.has(selection.key))
    );
  }

  function renderGlanceNote(workVerdict) {
    const note = elements.healthGlanceNote;
    if (!note) return;
    note.hidden = !workVerdict?.calm;
    if (!note.hidden) note.querySelector('span').textContent = formatGlanceSentence(workVerdict);
  }

  function renderGlanceUnread() {
    const note = elements.healthGlanceUnread;
    if (!note) return;
    const inventory = reading('state')?.work?.inventory;
    note.hidden = !unreadDays(inventory).length;
    if (!note.hidden) note.querySelector('span').textContent = uncheckedDays(inventory.unreadable, sentenceDay);
  }

  function updateStatusSummary() {
    drawReadings();
    renderHeldWork();
    const now = Date.now();
    const selection = selectGlanceSentence(state, now);
    renderGlanceVerdict(selection);
    renderGlanceNote(heldWorkVerdict());
    renderGlanceUnread();

    const today = todayKey();
    if (!state.agentErrorsOk || !state.agentErrorsLoaded) {
      elements.glanceErrorsValue.textContent = '—';
      elements.glanceErrorsValue.classList.remove('has-errors');
      elements.glanceErrorsLabel.textContent = window.JournalI18n.render('journal.window.health.visible.text.errors.today');
    } else {
      const errorsToday = state.recentErrors.filter(error => dayKeyFromTimestamp(error.ts) === today).length;
      elements.glanceErrorsValue.textContent = String(errorsToday);
      elements.glanceErrorsValue.classList.toggle('has-errors', errorsToday > 0);
      elements.glanceErrorsLabel.textContent = (errorsToday === 1 ? window.JournalI18n.render('journal.window.health.visible.text.error.today') : window.JournalI18n.render('journal.window.health.visible.text.errors.today'));
    }
  }

  let healthInfoRead = false;
  let infoAskedAt = null;
  function readInfo() {
    infoAskedAt = Date.now();
    return readPart('brain', '/app/health/api/info', (info) => {
      healthInfoRead = true;
      state.localHost = info.hostname;
      state.localProgramsAvailable = info.local_tcp_programs === true;
      state.hostCapabilities = info.host_capabilities || null;
      return info.brain || null;
    });
  }
  function loadHealthInfo() {
    return readInfo().catch(() => {});
  }

  // Since when thinking is being checked. The journal saying so once more is no
  // new check; a press is.
  let checkingSince = null;
  // Nothing tells the page how a check ended, and the reply to a press still says
  // what was known before it. So thinking is read again every ten seconds while
  // it is being checked, and for half a minute after a press.
  let checkAnsweredAt = null;
  function followCheck() {
    const pressed = checkAnsweredAt !== null && !isOld(checkAnsweredAt, 30000);
    if ((pressed || reading('brain')?.state === 'checking') && isOld(infoAskedAt, 10000)) loadHealthInfo();
  }
  drawnBy('brain', (brain) => {
    checkingSince = brain?.state === 'checking' ? checkingSince ?? Date.now() : null;
    if (!brain && !state.connected && !healthInfoRead) connectError = true;
    updateObserve();
    renderBrainHealth();
    updateStatusSummary();
  });

  function renderBrainHealth() {
    const box = elements.brainHealthStatus;
    if (!box) return;
    // G3-304: on a cold load every neighbouring card narrates and this one
    // painted an empty white box, which reads as broken rather than as loading.
    const brain = reading('brain');
    if (!brain) {
      const unknown = brain === null || timeoutFired;
      box.replaceChildren();
      const pending = document.createElement('p');
      pending.className = 'brain-health-pending';
      // G3-304 painted an empty box on a cold load, so this card narrates. But
      // a read that never lands is not still loading: once the page's own
      // timeout fires the card says so and the retry comes back, instead of
      // waiting forever with the only way out hidden (F-16).
      pending.textContent = unknown ? window.JournalI18n.render('journal.window.health.visible.text.processing.status.unavailable') : window.JournalI18n.render('journal.window.health.visible.text.checking.processing');
      if (unknown) pending.classList.add('unavailable');
      box.appendChild(pending);
      appendBrainCheckNote(box);
      const button = elements.brainCheckBtn;
      if (button) {
        button.hidden = !unknown;
        if (unknown) {
          button.textContent = window.JournalI18n.render('journal.window.health.visible.text.check.again');
          button.onclick = () => requestBrainCheck();
        }
      }
      return;
    }
    const identity = brain.identity || {};
    const evidence = brain.evidence || {};
    const lines = [];
    if (brain.headline) lines.push(brain.headline);
    if (identity.lane && identity.provider && identity.model) {
      if (brain.state === 'ready') {
        // age_text is the server's compact form ("10h"); the page speaks one
        // vocabulary, so derive from age_seconds, which always comes with it.
        const checkedAge = Number.isFinite(evidence.age_seconds) ? ageAgo(evidence.age_seconds * 1000) : '';
        const lane = window.JournalFormat.processingLane(identity.lane);
        lines.push(checkedAge ? window.JournalI18n.render('journal.window.health.thinking.brain.checked', [['lane', lane], ['age', checkedAge]]) : lane);
      } else {
        lines.push(window.JournalI18n.render('journal.window.health.thinking.brain.reason', [['lane', window.JournalFormat.processingLane(identity.lane)], ['reason', brain.reason_text || '']]));
      }
    } else if (identity.lane || identity.provider || identity.model) {
      lines.push(brain.reason_text || '');
    }
    const identityOpen = box.querySelector('details')?.open || false;
    const identityFocused = document.activeElement === box.querySelector('summary');
    box.innerHTML = '';
    lines.forEach((line) => {
      const p = document.createElement('p');
      p.textContent = line;
      box.appendChild(p);
    });
    const identityText = [identity.lane, identity.provider, identity.model].filter(Boolean).join(' · ');
    // Token counts are provider internals: real, but not something the owner
    // acts on, so they sit in the processing disclosure rather than leading the
    // page as a headline figure (G3-106).
    const tokensText = Number.isFinite(state.todayTokens)
      ? renderCount('journal.window.health.thinking.tokens.today', state.todayTokens, String(window.JournalFormat.compactTokens(state.todayTokens)))
      : '';
    if (identityText || tokensText) {
      const details = document.createElement('details');
      details.open = identityOpen;
      const summary = document.createElement('summary');
      summary.textContent = window.JournalI18n.render('journal.window.health.visible.text.processing.details');
      details.append(summary);
      if (identityText) {
        const value = document.createElement('p');
        value.textContent = identityText;
        details.append(value);
      }
      if (tokensText) {
        const tokens = document.createElement('p');
        const link = document.createElement('a');
        link.className = 'brain-tokens-link';
        link.dataset.placePart = 'tokens';
        link.href = '/app/stats/#tokens';
        link.textContent = tokensText;
        tokens.append(link);
        details.append(tokens);
      }
      box.appendChild(details);
      if (identityFocused) summary.focus({preventScroll: true});
    }
    appendBrainCheckNote(box);
    const action = brain.action || null;
    const button = elements.brainCheckBtn;
    if (!button) return;
    if (!action?.label) {
      button.hidden = true;
      button.onclick = null;
      return;
    }
    button.textContent = action.label;
    button.hidden = false;
    if (action.href) {
      button.onclick = () => openPage(action.href);
    } else if (action.refresh) {
      button.onclick = () => requestBrainCheck();
    } else {
      button.onclick = null;
    }
  }

  async function requestBrainCheck() {
    const button = elements.brainCheckBtn;
    window.SolFocus.setBusy(button, true);
    brainCheckNote = '';
    renderBrainHealth();
    const tell = (outcome) => {
      if (outcome.state === 'dropped') return;
      const started = outcome.state === 'saved' && (outcome.value ? outcome.value.ok === true : true);
      if (outcome.value?.brain) checkingSince = null;
      if (outcome.value?.brain && !answered('brain', outcome.value.brain, outcome.asked)) loadHealthInfo();
      // The journal says so itself when it couldn't ask for the check.
      brainCheckNote = started ? '' : outcome.value?.ok === false ? window.SolWrites.unsettledText('not_sent')
        : unsavedText({ ...outcome, state: outcome.state === 'saved' ? 'unconfirmed' : outcome.state }, '');
      renderBrainHealth();
      updateStatusSummary();
    };
    const outcome = await changeHealth('/app/health/api/brain/check', {}, {
      subject: 'brain-check',
      kind: 'brain-check',
      check: readInfo,
      compare: true,
      shown: ({ brain }, { brain: was }) => Boolean(was && brain) && ((brain.progressing === true && was.progressing !== true)
        || Boolean(brain.evidence?.observed_at && brain.evidence.observed_at !== was.evidence?.observed_at)),
      late: tell,
    });
    window.SolFocus.setBusy(button, false);
    checkAnsweredAt = Date.now();
    tell(outcome);
  }

  // What a check that didn't start, or that nothing vouches for, left to say.
  let brainCheckNote = '';
  function appendBrainCheckNote(box) {
    if (!brainCheckNote) return;
    const note = document.createElement('p');
    note.dataset.brainCheckNote = '';
    note.textContent = brainCheckNote;
    box.appendChild(note);
  }

  function updateAllQuiet() {
    // G3-301: the vitals bar read 'TALENTS 1 running' three cards above
    // 'everything is idle'. The card's claim covers talents, so the talent
    // count is part of the test that lets it speak.
    const retryingLater = state.supervisorSeen && state.thinkingRetryAt > Date.now();
    const wait = document.getElementById('thinkingRetryWait');
    if (wait) wait.hidden = !retryingLater;
    const allHidden = !retryingLater && state.supervisorSeen && state.cortexSeen && state.tasks.length === 0 &&
      state.agentCount === 0 &&
      elements.cortexSection.classList.contains('hidden') &&
      elements.importerSection.classList.contains('hidden') &&
      elements.thinkCard.classList.contains('hidden');
    if (allHidden) updateAllQuietContent();
    elements.allQuietCard.classList.toggle('hidden', !allHidden);
  }

  function updateAllQuietContent() {
    const container = elements.idleCardStats;
    let idx = 0;

    function ensureChild(i) {
      let el = container.children[i];
      if (!el) {
        el = document.createElement('div');
        el.className = 'idle-stat';
        container.appendChild(el);
      }
      return el;
    }

    // A finish time is a claim about the talent read. When that read never
    // landed, the vital says 'unavailable' and this line may not contradict it.
    if (state.lastAgentFinishTs && state.cortexSeen) {
      const el = ensureChild(idx++);
      el.textContent = window.JournalI18n.render('journal.window.health.thinking.last.run.finished', [['age', ageAgo(Date.now() - state.lastAgentFinishTs)]]);
      el.style.color = '';
    }

    const errCount = state.recentErrors.length;
    const errEl = ensureChild(idx++);
    if (!state.agentErrorsOk) {
      errEl.textContent = window.JournalI18n.render('journal.window.health.visible.text.couldn.t.check.thinking.errors.today');
      errEl.style.color = 'var(--warn-ink)';
    } else if (errCount > 0) {
      errEl.textContent = renderCount('journal.window.health.thinking.recent.errors', errCount);
      errEl.style.color = 'var(--danger)';
    } else {
      errEl.textContent = window.JournalI18n.render('journal.window.health.visible.text.no.recent.errors');
      errEl.style.color = '';
    }

    const now = Date.now();
    const nextSchedule = state.schedules
      .filter(s => s.next_run && s.next_run > now)
      .sort((a, b) => a.next_run - b.next_run)[0];
    if (nextSchedule) {
      const el = ensureChild(idx++);
      // The raw schedule key is a task identifier, not a name the owner chose.
      // Unmapped keys get the generic phrase; the exact key stays in the
      // schedules disclosure in the vitals bar (G3-102).
      const label = scheduleName(nextSchedule.name);
      el.textContent = label
        ? window.JournalI18n.render('journal.window.health.schedule.next.named', [['name', label], ['when', formatNextRun(nextSchedule.next_run)]])
        : window.JournalI18n.render('journal.window.health.schedule.next.unnamed', [['when', formatNextRun(nextSchedule.next_run)]]);
      el.style.color = '';
    }

    while (container.children.length > idx) {
      container.removeChild(container.lastChild);
    }
  }

  function updateLogsBadge() {
    if (state.deepLinkMode) return;
    let text = renderCount('journal.window.health.logs.lines.count', state.logTotalCount);
    if (state.lastLogTs) {
      if (window.JournalClock?.parts) {
        const p = window.JournalClock.parts(state.lastLogTs);
        if (p) text += ' · ' + p.hour + ':' + p.minute + ':' + p.second;
      } else {
        const d = new Date(state.lastLogTs);
        const hh = String(d.getHours()).padStart(2, '0');
        const mm = String(d.getMinutes()).padStart(2, '0');
        const ss = String(d.getSeconds()).padStart(2, '0');
        text += ' · ' + hh + ':' + mm + ':' + ss;
      }
    }
    elements.logsSummaryBadge.textContent = text;
    const titleEl = document.querySelector('.logs-title');
    if (titleEl && window.JournalClock?.placeNote) {
      window.JournalClock.placeNote(titleEl, { inside: false });
    }
  }
  updateLogsBadge();

  function isAtBottom(viewport, tol = 50) {
    return viewport.scrollHeight - viewport.scrollTop - viewport.clientHeight <= tol;
  }

  function scrollLogsToBottom(viewport = elements.logsViewport) {
    programmaticScroll = true;
    viewport.scrollTop = viewport.scrollHeight;
    requestAnimationFrame(() => {
      programmaticScroll = false;
    });
  }

  function recentErrorGroupKey(entry) {
    if (entry.key) return entry.key;
    if (entry.reason_code) {
      return [
        entry.reason_code || '',
        entry.provider || '',
        entry.model || '',
      ].join(':');
    }
    return [
      'fallback',
      entry.type || '',
      entry.service || '',
      entry.name || '',
      entry.stage || '',
      entry.error || '',
    ].join(':');
  }

  // The row summary is interface copy, not the engine's exception string: a
  // hook name, an internal failure code and a sentence cut at one letter are
  // not something the owner can act on. The raw message keeps its place in the
  // row's disclosure panel and in the service logs (G3-103).
  function recentErrorOwnerPhrase(entry) {
    if (entry.type === 'agent') return window.JournalI18n.render('journal.window.health.status.didn.t.finish');
    if (entry.type === 'import') return window.JournalI18n.render('journal.window.health.status.didn.t.finish.importing');
    return window.JournalI18n.render('journal.window.health.window.explanation.ran.into.a.problem');
  }

  // The name an owner recognises for whatever produced the error.
  function recentErrorName(entry) {
    if (entry.type === 'agent') return talentName(entry.name);
    if (entry.type === 'import') return String(entry.name || window.JournalI18n.render('journal.window.health.status.import'));
    return serviceName(entry.name);
  }

  function recentErrorOwnerMessage(entry) {
    if (entry.summary) return entry.summary;
    if (entry.reason_code && window.renderChatReason) {
      return window.renderChatReason(entry.reason_code, entry.provider || '').message;
    }
    return entry.error || window.CONVEY_COPY.UNKNOWN_ERROR;
  }

  function recentErrorDetailText(entry) {
    const parts = [];
    if (entry.reason_code) parts.push(`reason_code=${entry.reason_code}`);
    if (entry.provider) parts.push(`provider=${entry.provider}`);
    if (entry.model) parts.push(`model=${entry.model}`);
    if (entry.service) parts.push(`service=${entry.service}`);
    if (entry.stage) parts.push(`stage=${entry.stage}`);
    return parts.join(' · ');
  }

  function groupedRecentErrors() {
    const groups = new Map();
    state.recentErrors.forEach((entry, realIdx) => {
      if (!recentErrorMatchesFilter(entry)) return;
      const key = recentErrorGroupKey(entry);
      const existing = groups.get(key);
      if (!existing) {
        groups.set(key, {
          key,
          e: entry,
          realIdx,
          count: 1,
          lastTs: entry.ts || 0,
        });
        return;
      }
      existing.count += 1;
      if ((entry.ts || 0) >= existing.lastTs) {
        existing.e = entry;
        existing.realIdx = realIdx;
        existing.lastTs = entry.ts || 0;
      }
    });
    return Array.from(groups.values()).sort((a, b) => a.lastTs - b.lastTs);
  }

  const dismissedErrors = new Set();

  function appendRecentError(entry) {
    if (entry?.id) {
      const dedupeIdx = state.recentErrors.findIndex(existing =>
        existing?.id === entry.id && (existing.type || '') === (entry.type || '')
      );
      if (dedupeIdx !== -1) {
        state.recentErrors[dedupeIdx] = { ...state.recentErrors[dedupeIdx], ...entry };
        updateErrorSummary();
        return;
      }
    }
    state.recentErrors.push(entry);
    if (state.recentErrors.length > 50) state.recentErrors.shift();
    updateErrorSummary();
  }

  let recentErrorPanelSeq = 0;

  function updateErrorSummary() {
    if (state.recentErrors.length === 0 && !state.recentErrorsFilter && state.agentErrorsOk) {
      elements.errorSummary.classList.add('hidden');
      return;
    }

    elements.errorSummary.classList.remove('hidden');
    const container = elements.errorSummaryContent;
    const recent = groupedRecentErrors().slice(-10).reverse();

    const newKeys = new Set();
    const entries = recent.map(group => {
      const { e, realIdx, key, count } = group;
      newKeys.add(key);
      return { e, realIdx, key, count };
    });

    const existingByKey = new Map();
    for (const child of Array.from(container.children)) {
      const k = child.getAttribute('data-key');
      if (k) existingByKey.set(k, child);
    }

    for (const [k, child] of existingByKey) {
      if (!newKeys.has(k)) container.removeChild(child);
    }

    for (const child of Array.from(container.children)) {
      if (!child.getAttribute('data-key')) container.removeChild(child);
    }

    if (!state.agentErrorsOk && entries.length > 0) {
      const degraded = document.createElement('div');
      degraded.style.cssText = 'padding: 0.3em 0; font-size: 0.85em; color: var(--warn-ink);';
      degraded.textContent = window.JournalI18n.render('journal.window.health.visible.text.couldn.t.check.thinking.errors.today');
      container.appendChild(degraded);
    }

    if (state.recentErrorsFilter) {
      const filter = state.recentErrorsFilter;
      const label = document.createElement('div');
      label.style.cssText = 'padding: 0.2em 0 0.45em; font-size: 0.8em; color: var(--ink-soft); display: flex; gap: 0.5em; align-items: center;';
      const args = filter.day === 'today' ? [] : [['day', filter.day]];
      const scope = filter.day === 'today' ? 'today' : 'day';
      if (filter.talent) args.push(['talent', talentName(filter.talent)]);
      const id = `journal.window.health.errors.filter.${scope}${filter.talent ? '.talent' : ''}`;
      label.appendChild(document.createTextNode(window.JournalI18n.render(id, args)));
      const clearBtn = document.createElement('button');
      clearBtn.type = 'button';
      clearBtn.setAttribute('data-action', 'clear-error-filter');
      clearBtn.className = 'error-advice-link';
      clearBtn.textContent = window.JournalI18n.render('journal.window.health.visible.text.clear');
      label.appendChild(clearBtn);
      container.appendChild(label);
    }

    if (entries.length === 0) {
      const empty = document.createElement('div');
      empty.style.cssText = 'padding: 0.3em 0; font-size: 0.85em; color: var(--ink-soft);';
      empty.textContent = !state.agentErrorsOk
        ? window.JournalI18n.render('journal.window.health.visible.text.couldn.t.check.thinking.errors.today')
        : (state.recentErrorsFilter ? window.JournalI18n.render('journal.window.health.visible.text.no.matching.recent.errors.yet') : window.JournalI18n.render('journal.window.health.visible.text.no.recent.errors.variant2'));
      container.appendChild(empty);
      if (state.pendingRecentErrorsFocus) {
        state.pendingRecentErrorsFocus = false;
        requestAnimationFrame(() => elements.errorSummary.scrollIntoView({ behavior: 'smooth', block: 'start' }));
      }
      return;
    }

    for (const { e, realIdx, key, count } of entries) {
      let row = existingByKey.get(key);
      if (!row) {
        row = document.createElement('div');
        row.setAttribute('data-key', key);
        row.style.cssText = 'padding: 0.3em 0; font-size: 0.85em; color: var(--ink); border-bottom: 1px solid var(--hairline); display: flex; align-items: baseline; gap: 0.4em; flex-wrap: wrap;';

        const panelId = 'recent-error-panel-' + (++recentErrorPanelSeq);

        const summaryBtn = document.createElement('button');
        summaryBtn.type = 'button';
        summaryBtn.setAttribute('data-action', 'toggle-error');
        summaryBtn.setAttribute('aria-expanded', 'false');
        summaryBtn.setAttribute('aria-controls', panelId);
        summaryBtn.className = 'error-summary-btn';
        summaryBtn.style.cssText = 'flex: 1 1 auto; min-width: 0; text-align: left; background: none; border: none; margin: 0; font: inherit; color: inherit; cursor: pointer;';
        row.appendChild(summaryBtn);

        const actions = document.createElement('span');
        actions.style.cssText = 'margin-left: auto; display: flex; gap: 0.3em;';
        const viewBtn = document.createElement('button');
        viewBtn.setAttribute('data-action', 'view-logs');
        viewBtn.className = 'error-action-btn';
        viewBtn.textContent = window.JournalI18n.render('journal.window.health.visible.text.view.logs');
        actions.appendChild(viewBtn);
        const dismissBtn = document.createElement('button');
        dismissBtn.setAttribute('data-action', 'dismiss');
        dismissBtn.className = 'error-dismiss-btn';
        dismissBtn.textContent = window.JournalI18n.render('journal.window.health.visible.text.dismiss');
        actions.appendChild(dismissBtn);
        row.appendChild(actions);

        const panel = document.createElement('div');
        panel.id = panelId;
        panel.hidden = true;
        panel.setAttribute('data-error-panel', 'true');
        panel.style.cssText = 'flex-basis: 100%; width: 100%; padding: 0.35em 0 0.1em; color: var(--ink);';
        row.appendChild(panel);
      }

      const icon = e.type === 'agent' ? '⚙' : e.type === 'import' ? '↓' : '⚠';
      const ago = ageAgo(Date.now() - (e.ts || Date.now()));
      const summaryBtn = row.querySelector('[data-action="toggle-error"]');
      summaryBtn.textContent = '';
      summaryBtn.appendChild(document.createTextNode(icon + ' '));
      const strong = document.createElement('strong');
      strong.textContent = recentErrorName(e);
      summaryBtn.appendChild(strong);
      summaryBtn.appendChild(document.createTextNode(': ' + recentErrorOwnerPhrase(e) + ' '));
      if (count > 1) {
        const countSpan = document.createElement('span');
        countSpan.style.cssText = 'color: var(--ink-faint); font-size: 0.85em; font-weight: 600;';
        countSpan.textContent = `×${count} `;
        summaryBtn.appendChild(countSpan);
      }
      const timeSpan = document.createElement('span');
      timeSpan.style.cssText = 'color: var(--ink-faint); font-size: 0.85em;';
      timeSpan.textContent = ago;
      summaryBtn.appendChild(timeSpan);

      const panel = row.querySelector('[data-error-panel]');
      panel.textContent = '';
      const fullMsg = document.createElement('div');
      fullMsg.textContent = recentErrorOwnerMessage(e);
      panel.appendChild(fullMsg);
      const detailText = recentErrorDetailText(e);
      if (detailText) {
        const tech = document.createElement('div');
        tech.style.cssText = 'margin-top: 0.3em; font-size: 0.85em; color: var(--ink-soft);';
        tech.textContent = detailText;
        panel.appendChild(tech);
      }

      const viewBtn = row.querySelector('[data-action="view-logs"]');
      viewBtn.setAttribute('data-error-index', realIdx);
      const dismissBtn = row.querySelector('[data-action="dismiss"]');
      dismissBtn.setAttribute('data-error-index', realIdx);

      container.appendChild(row);
    }

    if (state.pendingRecentErrorsFocus) {
      state.pendingRecentErrorsFocus = false;
      requestAnimationFrame(() => elements.errorSummary.scrollIntoView({ behavior: 'smooth', block: 'start' }));
    }

    // Error-type-specific advice templates
    const types = new Set(recent.map(({ e }) => e.type));
    if (types.has('agent')) {
      const advice = document.createElement('div');
      advice.style.cssText = 'padding: 0.25em 0; font-size: 0.8em; color: var(--ink-faint);';
      const btn = document.createElement('button');
      btn.setAttribute('data-action', 'view-logs');
      btn.setAttribute('data-service', 'cortex');
      btn.className = 'error-advice-link';
      advice.append(...window.JournalI18n.renderMarkup('journal.window.health.errors.advice.thinking', [], {elements: { log_link: btn }}));
      container.appendChild(advice);
    }
    if (types.has('import')) {
      const importErr = recent.find(({ e }) => e.type === 'import')?.e;
      const stage = importErr?.stage && importErr.stage !== 'unknown' ? String(importErr.stage) : '';
      const advice = document.createElement('div');
      advice.style.cssText = 'padding: 0.25em 0; font-size: 0.8em; color: var(--ink-faint);';
      const btn = document.createElement('button');
      btn.setAttribute('data-action', 'view-logs');
      btn.setAttribute('data-service', 'importer');
      btn.className = 'error-advice-link';
      advice.append(...(stage ? window.JournalI18n.renderMarkup('journal.window.health.errors.advice.import.stage', [['stage', stage]], {elements: { log_link: btn }})
        : window.JournalI18n.renderMarkup('journal.window.health.errors.advice.import', [], {elements: { log_link: btn }})));
      container.appendChild(advice);
    }
    // Default fallback for any unrecognized error types (connection/service errors)
    if (Array.from(types).some(t => t !== 'agent' && t !== 'import')) {
      const advice = document.createElement('div');
      advice.style.cssText = 'padding: 0.25em 0; font-size: 0.8em; color: var(--ink-faint);';
      const btn = document.createElement('button');
      btn.setAttribute('data-action', 'view-logs');
      btn.setAttribute('data-service', 'supervisor');
      btn.className = 'error-advice-link';
      advice.append(...window.JournalI18n.renderMarkup('journal.window.health.errors.advice.service', [], {elements: { log_link: btn }}));
      container.appendChild(advice);
    }
  }

	  function viewServiceLogs(service, ts) {
	    // Set filter to the relevant service
	    const option = Array.from(elements.logServiceFilter.options).find(o => o.value === service);
	    if (option) {
	      elements.logServiceFilter.value = service;
	    }
	    if (ts) state.pendingLogAnchor = ts;
	    // Expand logs if collapsed
	    if (state.logsCollapsed) {
      state.logsCollapsed = false;
      document.querySelector('.logs-card').classList.remove('logs-collapsed');
      elements.logsCollapseIndicator.textContent = window.JournalI18n.render('journal.window.health.visible.text.hide');
      document.querySelector('.logs-header').setAttribute('aria-expanded', 'true');
    }
    renderLogs();
    openTechnicalDetails();
    document.querySelector('.logs-card').scrollIntoView({ behavior: 'smooth' });
  }

  elements.errorSummaryContent.addEventListener('click', (e) => {
    const btn = e.target.closest('[data-action]');
    if (!btn) return;
    const action = btn.dataset.action;
    if (action === 'toggle-error') {
      const expanded = btn.getAttribute('aria-expanded') === 'true';
      btn.setAttribute('aria-expanded', expanded ? 'false' : 'true');
      const panel = document.getElementById(btn.getAttribute('aria-controls'));
      if (panel) panel.hidden = expanded;
      return;
    }
    if (action === 'dismiss') {
      const idx = parseInt(btn.dataset.errorIndex, 10);
      if (!isNaN(idx) && idx >= 0 && idx < state.recentErrors.length) {
        const [dismissed] = state.recentErrors.splice(idx, 1);
        if (dismissed.id) dismissedErrors.add(dismissed.id);
        updateErrorSummary();
        updateStatusSummary();
      }
	    } else if (action === 'view-logs') {
      // If data-service is set (from advice template), use it directly
      const service = btn.dataset.service;
      if (service) {
        viewServiceLogs(service);
        return;
      }
      // Otherwise derive from the error entry
      const idx = parseInt(btn.dataset.errorIndex, 10);
	      if (!isNaN(idx) && idx >= 0 && idx < state.recentErrors.length) {
	        const err = state.recentErrors[idx];
	        const svc = err.service || (err.type === 'agent' ? 'cortex' : err.type === 'import' ? 'importer' : 'supervisor');
	        viewServiceLogs(svc, err.ts);
	      }
	    } else if (action === 'clear-error-filter') {
	      state.recentErrorsFilter = null;
	      updateErrorSummary();
	    }
	  });

  // Client-side elapsed time updater
  let elapsedTimer = null;
  function updateElapsed() {
    // Nothing says these runs are still going.
    if (unheard('cortex')) return;
    // Update agent elapsed times based on start timestamp
    let needsUpdate = false;
    const now = Date.now();
    state.agents.forEach((agent, id) => {
      if (agent.startTs && agent.event !== 'finish' && agent.event !== 'error') {
        agent.elapsed_seconds = Math.floor((now - agent.startTs) / 1000);
        needsUpdate = true;
      }
    });
    // Stop timer when no agents remain
    if (state.agents.size === 0) {
      clearInterval(elapsedTimer);
      elapsedTimer = null;
      return;
    }
    if (needsUpdate) {
      updateCortexGrid();
    }
  }

  function startElapsedTimer() {
    if (elapsedTimer || document.hidden) return;
    elapsedTimer = setInterval(updateElapsed, 1000);
  }

  function updateVitalsA11y() {
    const sections = document.querySelectorAll('.vitals-content > .vitals-section');
    const runningCount = state.services.size;
    const crashedCount = Array.from(state.crashed.values()).filter(info => info.phase !== 'backoff').length;
    const retryingCount = state.crashed.size - crashedCount;
    const serviceParts = [];
    if (runningCount > 0) serviceParts.push(renderCount('journal.window.health.vitals.services.active', runningCount));
    if (retryingCount > 0) serviceParts.push(renderCount('journal.window.health.vitals.services.retrying', retryingCount));
    if (crashedCount > 0) serviceParts.push(renderCount('journal.window.health.vitals.services.attention', crashedCount));
    const services = state.supervisorSeen ? window.JournalI18n.list(serviceParts) || window.JournalI18n.render('journal.window.health.accessible.label.none') : pendingVitalLabel();
    sections[0]?.setAttribute('aria-label', window.JournalI18n.render('journal.window.health.vitals.services.accessible', [['status', services]]));
    const cortexUp = state.services.has('cortex') && !state.crashed.has('cortex');
    const thinking = state.crashed.has('cortex')
      ? window.JournalI18n.render('journal.window.health.status.unavailable')
      : state.cortexSeen
        ? renderCount('journal.window.health.vitals.thinking.running', state.agentCount)
        : (state.supervisorSeen && !cortexUp)
          ? window.JournalI18n.render('journal.window.health.status.unavailable')
          : pendingVitalLabel();
    sections[1]?.setAttribute('aria-label', window.JournalI18n.render('journal.window.health.vitals.thinking.accessible', [['status', thinking]]));
    const tasks = state.supervisorSeen ? renderCount('journal.window.health.vitals.tasks.active', state.tasks.length) : pendingVitalLabel();
    sections[2]?.setAttribute('aria-label', window.JournalI18n.render('journal.window.health.vitals.tasks.accessible', [['status', tasks]]));

    const staleCount = state.health?.stale_heartbeats?.length || 0;
    let healthLabel = timeoutFired ? window.JournalI18n.render('journal.window.health.status.unavailable') : window.JournalI18n.render('journal.window.health.status.loading');
    if (state.health && !state.supervisorSeen) {
      healthLabel = window.JournalI18n.render('journal.window.health.status.unavailable');
    } else if (crashedCount > 0) {
      healthLabel = window.JournalI18n.render('journal.window.health.window.explanation.error.services.need.attention');
    } else if (staleCount > 0) {
      healthLabel = renderCount('journal.window.health.vitals.heartbeat.warning', staleCount);
    } else if (retryingCount > 0) {
      healthLabel = window.JournalI18n.render('journal.window.health.status.warning.services.retrying');
    } else if (state.health) {
      healthLabel = window.JournalI18n.render('journal.window.health.status.ok');
    }
    sections[3]?.setAttribute('aria-label', window.JournalI18n.render('journal.window.health.vitals.status.accessible', [['status', healthLabel]]));

    const queueEntries = Object.entries(state.queues).filter(([, count]) => count > 0);
    const queues = state.supervisorSeen ? queueEntries.map(([cmd, size]) => cmd + ' ' + size).join(', ')
      || window.JournalI18n.render('journal.window.health.accessible.label.none') : pendingVitalLabel();
    sections[4]?.setAttribute('aria-label', window.JournalI18n.render('journal.window.health.vitals.queues.accessible', [['status', queues]]));

    const schedules = !state.supervisorSeen ? pendingVitalLabel()
      : state.schedules.length ? renderCount('journal.window.health.vitals.schedules.count', state.schedules.length)
        : window.JournalI18n.render('journal.window.health.accessible.label.none');
    sections[5]?.setAttribute('aria-label', window.JournalI18n.render('journal.window.health.vitals.schedules.accessible', [['status', schedules]]));
  }

  // Update vitals bar
  function updateVitals() {
    // Once the last status is out of date, only the names in it stay: nothing
    // drawn from it may say what the journal does now.
    const outOfDate = Boolean(state.health) && !state.supervisorSeen;
    // Combine running and crashed services
    const allServices = [];

    // Running services first
    state.services.forEach((info, name) => {
      allServices.push({ name, info, crashed: false });
    });

    // Then crashed services
    state.crashed.forEach((info, name) => {
      allServices.push({ name, info, crashed: true });
    });

    if (allServices.length > 0) {
      const container = elements.serviceDots;
      if (!container.children.length) container.textContent = '';
      const existingByKey = new Map();
      for (const child of Array.from(container.children)) {
        const key = child.getAttribute('data-service');
        if (key) {
          existingByKey.set(key, child);
        } else {
          container.removeChild(child);
        }
      }

      const newKeys = new Set(allServices.map(s => s.name));

      for (const [key, child] of existingByKey) {
        if (!newKeys.has(key)) container.removeChild(child);
      }

      for (const { name, info, crashed } of allServices) {
        let dot = existingByKey.get(name);
        if (!dot) {
          dot = document.createElement('div');
          dot.setAttribute('data-service', name);
          const indicator = document.createElement('span');
          dot.appendChild(indicator);
          const label = document.createElement('span');
          dot.appendChild(label);
          container.appendChild(dot);
        }
        const retrying = crashed && info.phase === 'backoff';
        const statusClass = retrying ? 'restarting' : (crashed ? 'crashed' : 'active');
        const state = retrying ? 'retrying' : crashed ? 'crashed' : 'active';
        const service = serviceName(name);
        if (outOfDate) {
          dot.className = 'service-dot';
          dot.children[0].className = 'status-indicator';
          dot.children[0].removeAttribute('aria-label');
          continue;
        }
        dot.className = retrying ? 'service-dot restarting' : (crashed ? 'service-dot crashed' : 'service-dot');
        dot.children[0].className = 'status-indicator ' + statusClass;
        dot.children[0].setAttribute('aria-label', window.JournalI18n.render(`journal.window.health.vitals.service.${state}`, [['service', service]]));
        dot.children[1].setAttribute('title', name);
        dot.children[1].textContent = retrying ? window.JournalI18n.render('journal.window.health.vitals.service.retrying.label', [['service', service]]) : service;
      }
    }

    if (outOfDate) {
      elements.healthValue.textContent = window.JournalI18n.render('journal.window.health.visible.text.unavailable');
      updateVitalsStatus('unavailable');
    } else if (!state.supervisorSeen && timeoutFired) {
      elements.serviceDots.textContent = window.JournalI18n.render('journal.window.health.visible.text.unavailable');
      elements.healthValue.textContent = window.JournalI18n.render('journal.window.health.visible.text.unavailable');
      updateVitalsStatus('unavailable');
    }

    // G3-304: the button acted on a read that had not landed. It comes alive
    // when the vitals do, or when the sweep gives up on them.


    // Agents count: crashed cortex resolves to unavailable immediately; a live
    // cortex report (including ReadOnlyLive's 0 running at rest) renders its
    // count; otherwise a live supervisor without cortex resolves to unavailable,
    // while a running cortex awaiting its first tick shows calm loading until
    // it reports or the 7 s sweep marks it unavailable.
    const cortexUp = state.services.has('cortex') && !state.crashed.has('cortex');
    if (state.crashed.has('cortex')) {
      if (elements.agentsValue) {
        elements.agentsValue.textContent = window.JournalI18n.render('journal.window.health.visible.text.unavailable');
        elements.agentsValue.classList.add('unavailable');
      }
    } else if (state.cortexSeen) {
      elements.agentsValue?.classList.remove('unavailable');
      writeVital(elements.agentsValue, true, renderCount('journal.window.health.vitals.thinking.running', state.agentCount));
    } else if (timeoutFired || (state.supervisorSeen && !cortexUp)) {
      if (elements.agentsValue) {
        elements.agentsValue.textContent = window.JournalI18n.render('journal.window.health.visible.text.unavailable');
        elements.agentsValue.classList.add('unavailable');
      }
    } else if (state.supervisorSeen && elements.agentsValue) {
      elements.agentsValue.textContent = window.JournalI18n.render('journal.window.health.status.loading');
      elements.agentsValue.classList.add('unavailable');
    } else {
      writeVital(elements.agentsValue, false, renderCount('journal.window.health.vitals.thinking.running', state.agentCount));
    }

    // Tasks
    const taskCount = state.tasks.length;
    writeVital(elements.tasksValue, state.supervisorSeen, renderCount('journal.window.health.vitals.tasks.active', taskCount));

    // Health with stale heartbeat names
    if (state.health && !outOfDate) {
      const staleHeartbeats = state.health.stale_heartbeats || [];
      const staleCount = staleHeartbeats.length;
      const hasCrashed = Array.from(state.crashed.values()).some(info => info.phase !== 'backoff');
      const hasRetrying = state.crashed.size > 0 && !hasCrashed;

      const hv = elements.healthValue;
      if (!hv.querySelector('.health-main')) {
        hv.textContent = '';
        const main = document.createElement('span');
        main.className = 'health-main';
        hv.appendChild(main);
        const staleList = document.createElement('span');
        staleList.className = 'stale-list';
        hv.appendChild(staleList);
      }
      const mainSpan = hv.querySelector('.health-main');
      const staleListSpan = hv.querySelector('.stale-list');
      if (hasCrashed || staleCount === 0) hv.replaceChildren(mainSpan, staleListSpan);

      if (hasCrashed) {
        mainSpan.textContent = window.JournalI18n.render('journal.window.health.visible.text.services.need.attention');
        mainSpan.style.color = 'var(--danger)';
        staleListSpan.textContent = '';
        staleListSpan.style.display = 'none';
        updateVitalsStatus('error');
      } else if (staleCount > 0) {
        mainSpan.textContent = '';
        mainSpan.style.color = 'var(--warn-ink)';
        staleListSpan.textContent = '';
        staleListSpan.style.display = '';
        const parts = window.JournalI18n.renderMarkup('journal.window.health.vitals.heartbeat.stopped', [
          ['count', String(staleCount)], ['run_names', window.JournalI18n.list(staleHeartbeats)],
          ['quantity', window.JournalI18n.cardinalQuantity(staleCount)]
        ], {elements: {warning: mainSpan, runs: staleListSpan}});
        hv.replaceChildren(...parts);
        updateVitalsStatus('warning');
      } else if (hasRetrying) {
        mainSpan.textContent = window.JournalI18n.render('journal.window.health.visible.text.services.retrying');
        mainSpan.style.color = 'var(--warn-ink)';
        staleListSpan.textContent = '';
        staleListSpan.style.display = 'none';
        updateVitalsStatus('warning');
      } else {
        mainSpan.textContent = window.JournalI18n.render('journal.window.health.visible.text.ok');
        mainSpan.style.color = '';
        staleListSpan.textContent = '';
        staleListSpan.style.display = 'none';
        updateVitalsStatus('ok');
      }
    }

    // Queues (always visible)
    const queueEntries = Object.entries(state.queues).filter(([, count]) => count > 0);
    if (queueEntries.length > 0 && !outOfDate) {
      let wrapper = elements.queuesValue.querySelector('.vitals-chips');
      if (!wrapper) {
        elements.queuesValue.textContent = '';
        wrapper = document.createElement('div');
        wrapper.className = 'vitals-chips';
        elements.queuesValue.appendChild(wrapper);
      }
      const existingByKey = new Map();
      for (const child of Array.from(wrapper.children)) {
        existingByKey.set(child.getAttribute('data-key'), child);
      }
      const newKeys = new Set(queueEntries.map(([cmd]) => cmd));
      for (const [key, child] of existingByKey) {
        if (!newKeys.has(key)) wrapper.removeChild(child);
      }
      for (const [cmd, count] of queueEntries) {
        let chip = existingByKey.get(cmd);
        if (!chip) {
          chip = document.createElement('span');
          chip.className = 'vitals-chip';
          chip.setAttribute('data-key', cmd);
          wrapper.appendChild(chip);
        }
        chip.textContent = cmd + ': ' + count;
      }
    } else {
      writeVital(elements.queuesValue, state.supervisorSeen, window.JournalI18n.render('journal.window.health.accessible.label.none'));
    }

    // Keep the inventory available without turning the glance into a long list.
    const listed = elements.schedulesValue.querySelector('details');
    if (outOfDate && listed) {
      // The list stays open if it was; its summary says it is out of date.
      listed.querySelector('summary').textContent = window.JournalI18n.render('journal.window.health.status.unavailable');
    } else if (state.schedules.length > 0) {
      let details = elements.schedulesValue.querySelector('details');
      if (!details) {
        details = document.createElement('details');
        details.append(document.createElement('summary'), document.createElement('ul'));
        elements.schedulesValue.replaceChildren(details);
      }
      const schedules = [...state.schedules].sort((a, b) => Number(a.next_run || Infinity) - Number(b.next_run || Infinity));
      // "next overdue" is not a sentence: when something is already due, say so
      // and count it; otherwise say when the soonest one runs.
      const dueNow = schedules.filter(schedule => schedule.due
        || (schedule.next_run && Number(schedule.next_run) <= Date.now())).length;
      const next = formatNextRun(schedules[0].next_run);
      const scheduled = schedules.length;
      const summaryArgs = [['count', String(scheduled)]];
      let summaryId;
      if (dueNow > 0) {
        summaryId = 'journal.window.health.schedule.summary.due';
        summaryArgs.push(['due', String(dueNow)], ['due_quantity', window.JournalI18n.cardinalQuantity(dueNow)],
          ['scheduled_quantity', window.JournalI18n.cardinalQuantity(scheduled)]);
      } else {
        summaryId = next ? 'journal.window.health.schedule.summary.next' : 'journal.window.health.schedule.summary.idle';
        summaryArgs.push(['quantity', window.JournalI18n.cardinalQuantity(scheduled)]);
        if (next) summaryArgs.push(['when', next]);
      }
      details.querySelector('summary').textContent = window.JournalI18n.render(summaryId, summaryArgs);
      details.querySelector('ul').innerHTML = schedules.map(schedule => {
        const name = schedule.name || window.JournalI18n.render('journal.window.health.status.unnamed');
        const label = scheduleName(name) || name.replace(/^maintenance:/, '').replace(/[:_-]+/g, ' ');
        const next = schedule.due ? window.JournalI18n.render('journal.window.health.status.due.now') : formatNextRun(schedule.next_run);
        return `<li>${escapeHtml(label)}${next ? ' · ' + escapeHtml(next) : ''}<code>${escapeHtml(name)}</code></li>`;
      }).join('');
    } else {
      writeVital(elements.schedulesValue, state.supervisorSeen, window.JournalI18n.render('journal.window.health.accessible.label.none'));
    }

    updateVitalsA11y();
    updateStatusSummary();
  }

  function updateVitalsStatus(status) {
    const el = elements.vitalsStatus;
    el.classList.remove('warning', 'error', 'unavailable');

    // Ensure stable child structure: [indicator, text, severity-label]
    if (!el.querySelector('.status-indicator') || el.children.length < 3 || !el.querySelector('.severity-label')) {
      el.textContent = '';
      const indicator = document.createElement('span');
      indicator.className = 'status-indicator';
      el.appendChild(indicator);
      const text = document.createElement('span');
      el.appendChild(text);
      const severity = document.createElement('span');
      severity.className = 'severity-label';
      el.appendChild(severity);
    }

    const indicator = el.children[0];
    const text = el.children[1];
    const severity = el.children[2];

    // This chip reads service and process state only. It is NOT the page
    // verdict: device delivery, processing and the backlog do not reach it, so
    // its words stay scoped to services and the glance sentence above carries
    // the worst signal for the whole page (G3-101).
    if (status === 'ok') {
      indicator.className = 'status-indicator active';
      indicator.setAttribute('aria-label', window.JournalI18n.render('journal.window.health.accessible.label.services.all.running'));
      text.textContent = window.JournalI18n.render('journal.window.health.visible.text.all.services.running');
      severity.textContent = '';
    } else if (status === 'warning') {
      indicator.className = 'status-indicator restarting';
      indicator.setAttribute('aria-label', window.JournalI18n.render('journal.window.health.accessible.label.services.warning'));
      text.textContent = window.JournalI18n.render('journal.window.health.visible.text.some.services.slow.to.respond');
      severity.textContent = window.JournalI18n.render('journal.window.health.visible.text.warning');
      el.classList.add('warning');
    } else if (status === 'error') {
      indicator.className = 'status-indicator crashed';
      indicator.setAttribute('aria-label', window.JournalI18n.render('journal.window.health.accessible.label.services.need.attention'));
      text.textContent = window.JournalI18n.render('journal.window.health.visible.text.services.need.attention');
      severity.textContent = window.JournalI18n.render('journal.window.health.visible.text.error');
      el.classList.add('error');
    } else {
      indicator.className = 'status-indicator';
      indicator.setAttribute('aria-label', window.JournalI18n.render('journal.window.health.accessible.label.services.status.unavailable'));
      text.textContent = window.JournalI18n.render('journal.window.health.visible.text.service.status.unavailable');
      severity.textContent = '';
      el.classList.add('unavailable');
    }
  }

  // What the observe card can honestly say when no stream is reporting live.
  // The registered-device list is a separate population from the observe
  // stream, so "unavailable" is only true when that list is unreadable too.
  function observeQuietState() {
    if (reading('devices') === null) {
      return { badge: window.JournalI18n.render('journal.window.health.status.unavailable'), unavailable: true, heading: window.JournalI18n.render('journal.window.health.heading.device.activity.is.unavailable.right.now') };
    }
    if (!Array.isArray(state.registeredClients)) {
      return { badge: window.JournalI18n.render('journal.window.health.status.checking'), unavailable: false, heading: window.JournalI18n.render('journal.window.health.heading.checking.device.activity') };
    }
    if (state.registeredClients.length === 0) {
      return { badge: window.JournalI18n.render('journal.window.health.status.no.devices'), unavailable: false, heading: window.JournalI18n.render('journal.window.health.heading.no.devices.are.linked.to.your') };
    }
    const adding = state.registeredClients
      .filter(client => client.capture_state === 'active')
      .sort((a, b) => (Number.isFinite(a.capture_elapsed_ms) ? a.capture_elapsed_ms : Infinity)
        - (Number.isFinite(b.capture_elapsed_ms) ? b.capture_elapsed_ms : Infinity));
    if (adding.length > 0) {
      const age = registeredClientAge(adding[0]);
      const name = registeredClientDisplayName(adding[0], registeredClientNameCounts(state.registeredClients));
      return {
        badge: window.JournalI18n.render('journal.window.health.status.adding'),
        unavailable: false,
        heading: age
          ? window.JournalI18n.render('journal.window.health.device.capture.offline.last.added', [['device', String(name)], ['age', String(ageAgo(adding[0].capture_elapsed_ms))]])
          : window.JournalI18n.render('journal.window.health.device.capture.offline.adding', [['device', String(name)]]),
      };
    }
    if (state.registeredClients.some(client => client.capture_state === 'unknown')) {
      return { badge: window.JournalI18n.render('journal.window.health.status.unknown'), unavailable: true, heading: window.JournalI18n.render('journal.window.health.glance.glance.devices.delivery.from.some.of.your.devices') };
    }
    return { badge: window.JournalI18n.render('journal.window.health.status.quiet'), unavailable: false, heading: window.JournalI18n.render('journal.window.health.heading.no.device.is.reporting.live.activity') };
  }

  // Update observe mode badge
  function updateObserveMode(displayedClient = null) {
    if (!displayedClient && !Array.from(state.clients.values()).some(client => !isOld(client.lastSeen, STALE_MS))) {
      elements.observeModeBadge.className = 'health-badge idle';
      elements.observeModeLabel.textContent = observeQuietState().badge;
      return;
    }

    const mode = (displayedClient || state.clients.get(state.localHost))?.mode;
    const badge = elements.observeModeBadge;
    const label = elements.observeModeLabel;

    if (mode === 'screencast') {
      badge.className = 'health-badge recording';
      label.textContent = window.JournalI18n.render('journal.window.health.visible.text.taking.in.your.screen');
    } else if (mode === 'tmux') {
      badge.className = 'health-badge tmux';
      label.textContent = window.JournalI18n.render('journal.window.health.visible.text.terminal.sessions');
    } else if (mode === 'idle') {
      badge.className = 'health-badge idle';
      label.textContent = window.JournalI18n.render('journal.window.health.visible.text.idle');
    } else {
      badge.className = 'health-badge idle';
      label.textContent = window.JournalI18n.render('journal.window.health.visible.text.idle');
    }
  }

  // Update observe card
  function updateObserve() {
    const now = Date.now();
    const freshClients = new Map(Array.from(state.clients.entries())
      .filter(([, client]) => !isOld(client.lastSeen, STALE_MS, now)));
    if (unheard('observe')) {
      // What the devices last reported stays, and says it isn't current.
      document.querySelector('.observe-card').dataset.unavailable = 'true';
      elements.observeModeBadge.className = 'health-badge idle';
      elements.observeModeLabel.textContent = window.JournalI18n.render('journal.window.health.status.unavailable');
      elements.observeEmpty.querySelector('.surface-state-heading').textContent = window.JournalI18n.render('journal.window.health.heading.device.activity.is.unavailable.right.now');
      updateStatusSummary();
      return;
    }
    const quiet = freshClients.size === 0 ? observeQuietState() : null;
    document.querySelector('.observe-card').dataset.unavailable = String(Boolean(quiet && quiet.unavailable));
    if (quiet) {
      elements.observeEmpty.classList.remove('hidden');
      const heading = elements.observeEmpty.querySelector('.surface-state-heading');
      heading.textContent = quiet.heading;
      elements.observeContent.classList.add('hidden');
      elements.observeSourceNote.classList.add('hidden');
      elements.observeSourceNote.textContent = '';
      updateObserveMode();
      updateStatusSummary();
      return;
    }
    elements.observeEmpty.classList.add('hidden');
    elements.observeContent.classList.remove('hidden');

    const confirmedPrimary = state.localHost ? freshClients.get(state.localHost) : null;
    const fallbackEntry = Array.from(freshClients.entries())
      .filter(([stream]) => !stream.endsWith('.tmux'))
      .sort((a, b) => (b[1].lastSeen || 0) - (a[1].lastSeen || 0))[0] || null;
    const displayedStream = confirmedPrimary ? state.localHost : (fallbackEntry ? fallbackEntry[0] : null);
    const primary = confirmedPrimary || (fallbackEntry ? fallbackEntry[1] : null);
    const tmux = displayedStream ? freshClients.get(displayedStream + '.tmux') : null;
    const confirmedLocal = Boolean(state.localHost && confirmedPrimary && displayedStream === state.localHost);
    if (!confirmedLocal && displayedStream && state.hostCapabilities?.desktop_capture === true) {
      const label = window.JournalFormat.stream(displayedStream);
      const unknown = label === window.JournalFormat.stream('_default');
      if (unknown) {
        elements.observeSourceNote.textContent = state.localHost
          ? HEALTH_GLANCE_COPY.HEALTH_OBSERVE_LOCAL_SILENT
          : HEALTH_GLANCE_COPY.HEALTH_OBSERVE_UNKNOWN_SILENT;
      } else {
        const labelEl = document.createElement('span');
        labelEl.textContent = label;
        labelEl.title = displayedStream;
        const id = state.localHost ? 'journal.window.health.observe.local.reporting'
          : 'journal.window.health.observe.unknown.reporting';
        elements.observeSourceNote.replaceChildren(...window.JournalI18n.renderMarkup(id, [], {
          fixed: { stream: labelEl }
        }));
      }
      elements.observeSourceNote.classList.remove('hidden');
    } else {
      elements.observeSourceNote.textContent = '';
      elements.observeSourceNote.classList.add('hidden');
    }
    const channels = [
      {
        statusEl: elements.screencastStatus,
        detailEl: elements.screencastDetail,
        idleText: window.JournalI18n.render('journal.window.health.status.idle'),
        extract: () => {
          if (!primary?.screencast) return null;
          const recording = primary.screencast.recording;
          if (!recording) return { status: window.JournalI18n.render('journal.window.health.status.idle') };
          const streams = primary.screencast.streams || [];
          const elapsed = primary.screencast.window_elapsed_seconds || 0;
          const streamCount = streams.length;
          const mins = Math.max(1, Math.round(elapsed / 60));
          return {
            status: window.JournalI18n.render('journal.window.health.capture.screen.displays', [['count', String(streamCount)], ['minutes', String(mins)], ['quantity', window.JournalI18n.cardinalQuantity(streamCount)], ['minute_quantity', window.JournalI18n.cardinalQuantity(mins)]]),
            detail: streamCount > 0
              ? streams.map(s => `${s.position || 'unknown'} ${s.connector || 'unknown'}`).join(', ')
              : '',
          };
        },
      },
      {
        statusEl: elements.tmuxStatus,
        detailEl: elements.tmuxDetail,
        idleText: window.JournalI18n.render('journal.window.health.status.idle'),
        extract: () => {
          if (!tmux?.tmux) return null;
          if (!tmux.tmux.capturing) return { status: window.JournalI18n.render('journal.window.health.status.idle') };
          const captures = tmux.tmux.captures || 0;
          const sessions = tmux.tmux.sessions || [];
          const elapsed = tmux.tmux.window_elapsed_seconds || 0;
          const mins = Math.max(1, Math.round(elapsed / 60));
          return {
            status: window.JournalI18n.render('journal.window.health.capture.terminal.snapshots', [['count', String(captures)], ['minutes', String(mins)], ['quantity', window.JournalI18n.cardinalQuantity(captures)], ['minute_quantity', window.JournalI18n.cardinalQuantity(mins)]]),
            detail: sessions.length > 0 ? sessions.join(', ') : '',
          };
        },
      },
      {
        statusEl: elements.audioStatus,
        detailEl: elements.audioDetail,
        idleText: window.JournalI18n.render('journal.window.health.capture.audio.quiet'),
        extract: () => {
          if (!primary?.audio) return null;
          const hits = primary.audio.threshold_hits || 0;
          const id = primary.audio.will_save ? 'journal.window.health.capture.audio.sounds.saving'
            : 'journal.window.health.capture.audio.sounds';
          return {
            status: hits === 0 ? window.JournalI18n.render('journal.window.health.capture.audio.quiet')
              : window.JournalI18n.render(id, [['count', String(hits)], ['quantity', window.JournalI18n.cardinalQuantity(hits)]]),
          };
        },
      },
      {
        statusEl: elements.activityStatus,
        detailEl: elements.activityDetail,
        idleText: window.JournalI18n.render('journal.window.health.status.idle'),
        extract: () => {
          if (!primary?.activity) return null;
          const idleMs = primary.activity.idle_time_ms || 0;
          if (primary.activity.power_save) return { status: window.JournalI18n.render('journal.window.health.status.power.saving') };
          if (primary.activity.screen_locked) return { status: window.JournalI18n.render('journal.window.health.status.screen.locked') };
          if (primary.activity.sink_muted) return { status: window.JournalI18n.render('journal.window.health.status.audio.muted') };
          return { status: window.JournalI18n.render('journal.window.health.device.capture.idle', [['seconds', String(Math.floor(idleMs/1000))], ['seconds_quantity', window.JournalI18n.cardinalQuantity(Math.floor(idleMs/1000))]]) };
        },
      },
      {
        statusEl: elements.describeStatus,
        detailEl: elements.describeDetail,
        idleText: window.JournalI18n.render('journal.window.health.status.idle'),
        extract: () => {
          if (!primary?.describe) return null;
          return { processor: primary.describe };
        },
      },
      {
        statusEl: elements.transcribeStatus,
        detailEl: elements.transcribeDetail,
        idleText: window.JournalI18n.render('journal.window.health.status.idle'),
        extract: () => {
          if (!primary?.transcribe) return null;
          return { processor: primary.transcribe };
        },
      },
    ];

    updateObserveMode(primary);

    channels.forEach(ch => {
      const result = ch.extract();
      if (!result) {
        ch.statusEl.textContent = ch.idleText;
        ch.detailEl.textContent = '';
      } else if (result.processor) {
        // Describe/transcribe processor logic
        const p = result.processor;
        const running = p.running || [];
        const isRunning = running.length > 0;
        const queued = p.queued?.length || 0;
        if (isRunning && queued > 0) {
          ch.statusEl.textContent = running.length > 1
            ? window.JournalI18n.render('journal.window.health.device.processing.running.and.queued', [['running', String(running.length)], ['queued', String(queued)],
              ['running_quantity', window.JournalI18n.cardinalQuantity(running.length)], ['queue_quantity', window.JournalI18n.cardinalQuantity(queued)]])
            : window.JournalI18n.render('journal.window.health.device.processing.running.with.queue', [['queued', String(queued)], ['queue_quantity', window.JournalI18n.cardinalQuantity(queued)]]);
        } else if (isRunning) {
          ch.statusEl.textContent = running.length > 1 ? window.JournalI18n.render('journal.window.health.device.processing.running.count', [['running', String(running.length)], ['running_quantity', window.JournalI18n.cardinalQuantity(running.length)]]) : window.JournalI18n.render('journal.window.health.visible.text.running');
        } else if (queued > 0) {
          ch.statusEl.textContent = window.JournalI18n.render('journal.window.health.device.processing.queued', [['queued', String(queued)], ['queue_quantity', window.JournalI18n.cardinalQuantity(queued)]]);
        } else {
          ch.statusEl.textContent = ch.idleText;
        }
        if (isRunning && running[0]?.file) {
          ch.detailEl.textContent = truncate(running[0].file.split('/').pop(), 30);
        } else {
          ch.detailEl.textContent = '';
        }
      } else {
        ch.statusEl.textContent = result.status;
        ch.detailEl.textContent = result.detail || '';
      }
      ch.statusEl.classList.toggle('idle', ch.statusEl.textContent === ch.idleText);
    });

    updateStatusSummary();
  }

  // Update clients
  function updateClients() {
    if (state.clients.size === 0) {
      elements.clientsCard.classList.add('hidden');
      return;
    }

    elements.clientsCard.classList.remove('hidden');

    const byHost = new Map();
    for (const [stream, data] of state.clients) {
      const registered = data.cid && (state.registeredClients || []).find(client => client.cid === data.cid);
      const reported = registered?.reported || data.reported;
      const named = registered?.disambiguated_label || registered?.display_label || reported?.name || data.host;
      const cid = registered?.cid || data.cid || '';
      const host = cid || data.host || stream;
      if (!byHost.has(host)) byHost.set(host, []);
      byHost.get(host).push({ stream, data, named, reported, cid });
    }

    const now = Date.now();
    const lost = unheard('observe');

    elements.clientsGrid.innerHTML = '';
    for (const [host, streams] of byHost) {
      const card = document.createElement('div');
      card.className = 'client-host-card';

      const anyActive = !lost && streams.some(({ data }) => !isOld(data.lastSeen, STALE_MS, now));
      if (anyActive) card.classList.add('active');
      if (!anyActive) card.classList.add('stale');

      const nameEl = document.createElement('div');
      nameEl.className = 'client-host-name';
      const labelText = streams[0]?.named || window.JournalI18n.render('journal.window.health.visible.text.journal.source');
      const hostCid = streams[0]?.cid || '';
      if (hostCid) {
        const hostLink = document.createElement('a');
        hostLink.href = deviceDetailHref(hostCid);
        hostLink.dataset.placePart = `source:${hostCid}`;
        hostLink.textContent = labelText;
        hostLink.style.color = 'inherit';
        nameEl.appendChild(hostLink);
      } else {
        nameEl.textContent = labelText;
      }
      nameEl.title = host;
      const statusIcon = document.createElement('span');
      statusIcon.className = 'status-indicator ' + (anyActive ? 'active' : 'stale');
      statusIcon.setAttribute('aria-label', anyActive ? window.JournalI18n.render('journal.window.health.accessible.label.active') : window.JournalI18n.render('journal.window.health.accessible.label.stale'));
      nameEl.prepend(statusIcon);
      nameEl.style.display = 'flex';
      nameEl.style.alignItems = 'center';
      nameEl.style.gap = '0.4em';
      card.appendChild(nameEl);

      const platform = streams[0]?.reported?.platform || streams[0]?.data?.platform || '';
      if (platform) {
        const platEl = document.createElement('div');
        platEl.className = 'client-host-platform';
        platEl.textContent = platform;
        card.appendChild(platEl);
      }

      for (const { stream, data, reported } of streams) {
        const row = document.createElement('div');
        row.className = 'client-stream-row';

        const stale = lost || isOld(data.lastSeen, STALE_MS, now);
        if (stale) row.classList.add('stale');

        const qualEl = document.createElement('div');
        qualEl.className = 'client-stream-qualifier';
        qualEl.textContent = window.JournalFormat.stream(stream);
        qualEl.title = stream;
        row.appendChild(qualEl);

        if (data.mode) {
          const modeEl = document.createElement('div');
          modeEl.className = 'client-stream-mode';
          modeEl.textContent = data.mode;
          row.appendChild(modeEl);
        }

        if (stale) {
          const badgeEl = document.createElement('span');
          badgeEl.className = 'stale-badge';
          badgeEl.setAttribute('aria-label', lost ? window.JournalI18n.render('journal.window.health.accessible.label.stale')
            : window.JournalI18n.render('journal.window.health.accessible.label.stale.not.responding'));
          badgeEl.textContent = window.JournalI18n.render('journal.window.health.visible.text.stale');
          row.appendChild(badgeEl);
        }

        card.appendChild(row);
      }

      elements.clientsGrid.appendChild(card);
    }
  }

	  // A "since …" sentence needs the day itself, absolute and lowercase (F-15).
	  // It lives in JournalFormat now; health.js and status_pane.js each carried
	  // their own copy of the same twelve months and the same year rule.
	  const sinceDay = ms => window.JournalFormat.sinceDay(ms);

	  function registeredClientMeta(client) {
	    const lastCapture = client.last_accepted_ingest_at && Date.parse(client.last_accepted_ingest_at);
	    if (Number.isFinite(lastCapture)) {
	      const deltaMs = Date.now() - lastCapture;
	      if (deltaMs < 0) return window.JournalI18n.render('journal.window.health.window.explanation.last.added.from.future');
	      return window.JournalI18n.render('journal.window.health.device.activity.last.added', [['age', String(ageAgo(deltaMs))]]);
	    }
	    const lastSeen = client.last_seen_at && Date.parse(client.last_seen_at);
	    if (Number.isFinite(lastSeen)) {
	      const seenDelta = Date.now() - lastSeen;
	      if (seenDelta < 0) return window.JournalI18n.render('journal.window.health.window.explanation.last.seen.from.future');
	      return window.JournalI18n.render('journal.window.health.device.activity.last.reported', [['age', String(ageAgo(seenDelta))]]);
	    }
	    // G3-208: a device that has never reported still has an age the owner can
	    // judge staleness by — the day it was paired. Blank was the least useful
	    // answer on a row whose whole question is "can I get rid of this?".
	    const paired = client.paired_at && Date.parse(client.paired_at);
	    if (Number.isFinite(paired)) {
	      const pairedDelta = Date.now() - paired;
	      if (pairedDelta < 0) return window.JournalI18n.render('journal.window.health.status.never.reported');
	      return window.JournalI18n.render('journal.window.health.device.activity.paired', [['age', String(ageAgo(pairedDelta))]]);
	    }
	    return window.JournalI18n.render('journal.window.health.status.never.reported');
	  }

  // The devices card ships hidden and only appears once there are devices to
  // list, which is after the browser has already tried to honour the hash. The
  // first time it appears we take the owner there ourselves, once: a later
  // refresh must not pull the page out from under them.
  let devicesDeepLinkScrolled = cameBack;

  function renderIngestRejection(row, rejection, sourceName, key, openKeys) {
    const detail = document.createElement('span');
    detail.className = 'registered-client-detail';
    const count = typeof rejection?.active_count === 'number' && Number.isFinite(rejection.active_count)
      ? rejection.active_count : null;
    const firstMs = typeof rejection?.first === 'string' ? Date.parse(rejection.first) : NaN;
    const args = [];
    let id = 'journal.window.health.device.upload.' + (count === null ? 'unknown' : 'count');
    if (sourceName !== null) {
      id += '.source';
      args.push(['source', sourceName || window.JournalI18n.render('journal.window.health.visible.text.default')]);
    }
    if (Number.isFinite(firstMs)) {
      id += '.since';
      args.push(['day', sinceDay(firstMs)]);
    }
    if (count !== null) args.push(['count', String(count)], ['quantity', window.JournalI18n.cardinalQuantity(count)]);
    detail.textContent = window.JournalI18n.render(id, args);
    row.appendChild(detail);
    if (rejection?.reason_code) {
      const tech = document.createElement('details');
      tech.className = 'registered-client-tech';
      tech.dataset.rejectionKey = key;
      tech.open = openKeys.has(key);
      const summary = document.createElement('summary');
      summary.textContent = sourceName === null ? window.JournalI18n.render('journal.window.health.visible.text.technical.details') : window.JournalI18n.render('journal.window.health.device.source.technical.details', [['source', String(sourceName || window.JournalI18n.render('journal.window.health.status.default'))]]);
      tech.appendChild(summary);
      const code = document.createElement('div');
      code.textContent = window.JournalI18n.render('journal.window.health.device.upload.reason.code', [['code', String(rejection.reason_code)]]);
      tech.appendChild(code);
      row.appendChild(tech);
    }
  }

  function appendDeviceSubhead(id, group) {
    const subhead = document.createElement('p');
    subhead.className = 'registered-clients-subhead';
    subhead.dataset.deviceGroup = group;
    subhead.textContent = window.JournalI18n.render(id);
    elements.registeredClientsStrip.appendChild(subhead);
  }

  function renderRegisteredClients(clients) {
    elements.registeredClientsCard.classList.remove('hidden');
    if (!devicesDeepLinkScrolled && window.location.hash === '#registeredClientsCard') {
      devicesDeepLinkScrolled = true;
      const card = elements.registeredClientsCard;
      requestAnimationFrame(() => card.scrollIntoView({ block: 'start' }));
    }
    const openKeys = new Set(Array.from(elements.registeredClientsStrip.querySelectorAll('.registered-client-tech'))
      .filter(detail => detail.open).map(detail => detail.dataset.rejectionKey));
    const focusedKey = document.activeElement?.closest('.registered-client-tech')?.dataset.rejectionKey;
    const focusedClient = document.activeElement?.closest('.registered-client-row')?.dataset.cid;
    elements.registeredClientsStrip.innerHTML = '';

    const list = Array.isArray(clients) ? clients : [];

    const isAttention = client => {
      const capture = client.capture_state;
      return capture === 'degraded' || capture === 'stale' || capture === 'offline' || capture === 'unknown'
        || registeredClientNeedsAttention(client)
        || registeredClientHasSecurityAdvisory(client)
        || Boolean(client.clock_skew);
    };

    // Quiet for a short while is normal, so those devices sit apart from the
    // ones that need something.
    const isOnlyQuiet = client => isBrieflyQuietClient(client) && !registeredClientNeedsAttention(client)
      && !registeredClientHasSecurityAdvisory(client) && !client.clock_skew;
    const attentionClients = list
      .filter(isAttention)
      .slice()
      .sort((a, b) => {
        if (isOnlyQuiet(a) !== isOnlyQuiet(b)) return isOnlyQuiet(a) ? 1 : -1;
        const aFail = registeredClientNeedsAttention(a) ? 0 : 1;
        const bFail = registeredClientNeedsAttention(b) ? 0 : 1;
        if (aFail !== bFail) return aFail - bFail;
        const aSec = registeredClientHasSecurityAdvisory(a) ? 0 : 1;
        const bSec = registeredClientHasSecurityAdvisory(b) ? 0 : 1;
        if (aSec !== bSec) return aSec - bSec;
        const aElapsed = Number.isFinite(a.capture_elapsed_ms) ? a.capture_elapsed_ms : Number.POSITIVE_INFINITY;
        const bElapsed = Number.isFinite(b.capture_elapsed_ms) ? b.capture_elapsed_ms : Number.POSITIVE_INFINITY;
        return aElapsed - bElapsed;
      });

    if (reading('devices') === null) {
      const notice = document.createElement('p');
      notice.className = 'registered-client-recovery';
      notice.dataset.readState = 'unavailable';
      let id = 'journal.window.health.device.delivery.unavailable';
      const args = [];
      if (state.registeredClientsObservedAt !== null) {
        id += '.checked';
        const checkedAt = window.JournalFormat?.relativeTimestamp
          ? window.JournalFormat.relativeTimestamp(state.registeredClientsObservedAt)
          : new Date(state.registeredClientsObservedAt).toLocaleString(window.JournalI18n?.formatLocale);
        args.push(['checked_at', checkedAt]);
      }
      if (attentionClients.length) id += '.rows';
      notice.textContent = window.JournalI18n.render(id, args);
      elements.registeredClientsStrip.appendChild(notice);
    } else if (list.length === 0) {
      const emptyP = document.createElement('p');
      emptyP.className = 'registered-clients-empty';
      emptyP.textContent = HEALTH_GLANCE_COPY.HEALTH_DEVICES_EMPTY;
      elements.registeredClientsStrip.appendChild(emptyP);

      const pairLink = document.createElement('a');
      pairLink.className = 'registered-clients-manage';
      pairLink.href = '/app/network/#devices';
      pairLink.dataset.placePart = 'devices';
      pairLink.textContent = HEALTH_GLANCE_COPY.HEALTH_DEVICES_PAIR_LINK;
      elements.registeredClientsStrip.appendChild(pairLink);
      return;
    } else {
      const activeCount = list.filter(c => c.capture_state === 'active').length;
      if (activeCount > 0) {
        const countP = document.createElement('p');
        countP.className = 'registered-clients-count';
        countP.textContent = renderCount('journal.window.health.glance.devices.count.many', activeCount);
        elements.registeredClientsStrip.appendChild(countP);
      }
      if (activeCount > 0 && attentionClients.some(client => !isOnlyQuiet(client))) {
        appendDeviceSubhead('journal.window.health.glance.devices.not.adding.recently', 'attention');
      }
    }

    const unnamedLabel = window.JournalI18n.render('journal.window.health.status.an.unnamed.device');
    const primaryNameOf = (c) => c.display_label || c.device_label || c.cid_short || c.cid || unnamedLabel;
    const nameCounts = new Map();
    for (const c of list) {
      const key = primaryNameOf(c).trim().toLowerCase();
      nameCounts.set(key, (nameCounts.get(key) || 0) + 1);
    }

    let quietHeaded = reading('devices') === null;
    for (const client of attentionClients) {
      if (!quietHeaded && isOnlyQuiet(client)) {
        quietHeaded = true;
        appendDeviceSubhead('journal.window.health.devices.recently.quiet', 'quiet');
      }
      const needsAttention = registeredClientNeedsAttention(client);
      const hasSec = registeredClientHasSecurityAdvisory(client);
      let stateClass = ['connected', 'stale', 'disconnected'].includes(client.state)
        ? client.state
        : 'disconnected';
      let labelText = window.JournalI18n.render('journal.window.health.status.not.adding');
      if (client.capture_state === 'active') {
        stateClass = 'connected';
        labelText = window.JournalI18n.render('journal.window.health.status.adding');
      } else if (client.capture_state === 'stale') {
        stateClass = 'stale';
        labelText = window.JournalI18n.render('journal.window.health.status.not.adding');
      } else if (client.capture_state === 'offline') {
        stateClass = 'disconnected';
        labelText = window.JournalI18n.render('journal.window.health.status.not.adding');
      } else if (client.capture_state === 'no_capture') {
        stateClass = 'disconnected';
        labelText = window.JournalI18n.render('journal.window.network.delivery.never');
      }
      if (needsAttention) {
        stateClass = 'failing';
        labelText = window.JournalI18n.render('journal.window.health.status.uploads.rejected');
      } else if (hasSec) {
        stateClass = 'failing';
        labelText = window.JournalI18n.render('journal.window.devices.security.update.needed');
      } else if (isBrieflyQuietClient(client)) {
        stateClass = 'quiet';
        labelText = window.JournalI18n.render('journal.window.health.status.quiet');
      } else if (client.capture_state === 'unknown') {
        labelText = window.JournalI18n.render('journal.window.health.status.delivery.unknown');
      }
      if (reading('devices') === null) {
        stateClass = 'disconnected';
        labelText = window.JournalI18n.render('journal.window.health.device.delivery.last.known', [['status', labelText]]);
      }
      const row = document.createElement('div');
      row.className = 'registered-client-row';
      row.dataset.cid = client.cid;
      row.dataset.place = `device:${client.cid}`;

      const nameEl = document.createElement('a');
      nameEl.className = 'registered-client-name';
      nameEl.dataset.placePart = 'name';
      nameEl.href = deviceDetailHref(client);
      nameEl.style.color = 'inherit';
      nameEl.style.textDecoration = 'none';
      if (typeof client.disambiguated_label === 'string' && client.disambiguated_label.trim()) {
        nameEl.textContent = client.disambiguated_label.trim();
      } else {
        const primaryName = primaryNameOf(client);
        nameEl.textContent = primaryName;
        const altLabel = registeredClientDisambiguator(client, nameCounts);
        if (altLabel) {
          const cue = document.createElement('span');
          cue.className = 'registered-client-disambig';
          cue.textContent = ` (${altLabel})`;
          nameEl.appendChild(cue);
        }
      }
      row.appendChild(nameEl);

      const labelEl = document.createElement('span');
      labelEl.className = `registered-client-label ${stateClass}`;
      labelEl.textContent = labelText;
      row.appendChild(labelEl);

      if (hasSec && needsAttention) {
        const secPill = document.createElement('span');
        secPill.className = 'registered-client-label failing';
        secPill.textContent = window.JournalI18n.render('journal.window.devices.security.update.needed');
        row.appendChild(secPill);
      }

      if (hasSec) {
        const adv = client.security_advisory;
        const secDetail = document.createElement('span');
        secDetail.className = 'registered-client-detail';
        const verText = (typeof adv.version === 'string' && adv.version.trim())
          ? window.JournalI18n.render('journal.window.devices.security.version.running', [
            ['installed', adv.version.trim()],
            ['fixed_in', adv.fixed_in.trim()],
          ])
          : window.JournalI18n.render('journal.window.devices.security.version.target', [
            ['fixed_in', adv.fixed_in.trim()],
          ]);
        secDetail.appendChild(document.createTextNode(verText));
        if (typeof adv.notes === 'string' && adv.notes.startsWith('https://')) {
          secDetail.appendChild(document.createTextNode(' '));
          const notesLink = document.createElement('a');
          notesLink.href = adv.notes;
          notesLink.target = '_blank';
          notesLink.rel = 'noreferrer';
          notesLink.referrerPolicy = 'no-referrer';
          notesLink.textContent = window.JournalI18n.render('journal.window.home.action.what.it.fixes');
          secDetail.appendChild(notesLink);
        }
        row.appendChild(secDetail);
      }

      if (needsAttention) {
        const sources = rejectedClientSources(client);
        if (sources.length) {
          for (const [source, delivery] of sources) {
            renderIngestRejection(row, delivery.ingest_rejection, source,
              JSON.stringify([client.cid, source]), openKeys);
          }
        } else if (client.ingest_rejection) {
          renderIngestRejection(row, client.ingest_rejection, null,
            JSON.stringify([client.cid, null]), openKeys);
        }
        const advice = document.createElement('span');
        advice.className = 'registered-client-meta';
        advice.textContent = window.JournalI18n.render('journal.window.shared.status.pane.status.text.update.or.restart.it.on.that');
        row.appendChild(advice);
      }

      const metaText = registeredClientMeta(client);
      if (metaText && metaText !== labelText) {
        const metaEl = document.createElement('span');
        metaEl.className = 'registered-client-meta';
        metaEl.textContent = metaText;
        row.appendChild(metaEl);
      }

      if (client.clock_skew) {
        const skewEl = document.createElement('span');
        skewEl.className = 'registered-client-skew';
        skewEl.textContent = window.JournalI18n.render('journal.window.health.visible.text.clock.skew');
        row.appendChild(skewEl);
      }

      const manage = document.createElement('a');
      manage.className = 'registered-clients-manage';
      manage.href = deviceDetailHref(client);
      manage.dataset.placePart = 'manage';
      manage.textContent = HEALTH_GLANCE_COPY.HEALTH_DEVICES_INSPECT_LINK;
      row.appendChild(manage);

      elements.registeredClientsStrip.appendChild(row);
    }

    if (list.length > 0) {
      const seeDevices = document.createElement('a');
      seeDevices.className = 'registered-clients-manage';
      seeDevices.href = '/app/network/#devices';
      seeDevices.dataset.placePart = 'devices';
      seeDevices.textContent = HEALTH_GLANCE_COPY.HEALTH_DEVICES_SEE_LINK;
      elements.registeredClientsStrip.appendChild(seeDevices);
    }

    if (focusedKey) {
      const detail = Array.from(elements.registeredClientsStrip.querySelectorAll('.registered-client-tech'))
        .find(item => item.dataset.rejectionKey === focusedKey);
      detail?.querySelector('summary')?.focus({ preventScroll: true });
    } else if (focusedClient) {
      const row = Array.from(elements.registeredClientsStrip.querySelectorAll('.registered-client-row'))
        .find(item => item.dataset.cid === focusedClient);
      row?.querySelector('.registered-clients-manage')?.focus({ preventScroll: true });
    }
  }

  function loadRegisteredClients() {
    return readPart('devices', '/app/network/api/clients', (payload) => {
      if (!Array.isArray(payload.clients)) throw new Error('Invalid device list');
      return payload.clients;
    }).catch((err) => { console.warn('Failed to load registered clients:', err); });
  }

  drawnBy('devices', (clients) => {
    if (clients) {
      state.registeredClients = clients;
      state.registeredClientsObservedAt = Date.now();
    }
    renderRegisteredClients(state.registeredClients);
    updateObserve();
    if (!clients) return;
    updateClients();
    document.dispatchEvent(new CustomEvent('health:devices-loaded'));
  });

  // Update cortex grid
  function updateCortexGrid() {
    const activeAgents = Array.from(state.agents.values()).filter(a => a.event !== 'finish' && a.event !== 'error');

    if (activeAgents.length === 0) {
      elements.cortexSection.classList.add('hidden');
      updateAllQuiet();
      updateStatusSummary();
      return;
    }

    elements.cortexSection.classList.remove('hidden');

    const container = elements.cortexGrid;
    const existingByKey = new Map();
    for (const child of Array.from(container.children)) {
      const k = child.getAttribute('data-key');
      if (k) existingByKey.set(k, child);
    }
    const newKeys = new Set(activeAgents.map(a => a.use_id));
    for (const [k, child] of existingByKey) {
      if (!newKeys.has(k)) container.removeChild(child);
    }
    for (const agent of activeAgents) {
      const key = agent.use_id;
      let card = existingByKey.get(key);
      if (!card) {
        card = document.createElement('div');
        card.className = 'activity-card agent-active';
        card.setAttribute('data-key', key);
        // The run id is an exact identifier, so it lives behind a disclosure
        // rather than on the face of the card. It stays at index 0 so the
        // field indexing below is unchanged, and because the card is built
        // once and only its text is updated afterwards, an open disclosure
        // survives a live refresh. G3 health leftovers.
        const idEl = document.createElement('details');
        idEl.className = 'activity-card-id';
        const idSummary = document.createElement('summary');
        idSummary.textContent = window.JournalI18n.render('journal.window.health.visible.text.run.id');
        idEl.appendChild(idSummary);
        const idValue = document.createElement('code');
        idValue.className = 'activity-card-id-value';
        idEl.appendChild(idValue);
        card.appendChild(idEl);
        const nameEl = document.createElement('div');
        nameEl.className = 'activity-card-name';
        card.appendChild(nameEl);
        const stateEl = document.createElement('div');
        stateEl.className = 'activity-card-state';
        card.appendChild(stateEl);
        const elapsedEl = document.createElement('div');
        elapsedEl.className = 'activity-card-elapsed';
        card.appendChild(elapsedEl);
        const providerEl = document.createElement('div');
        providerEl.className = 'activity-card-provider';
        card.appendChild(providerEl);
        container.appendChild(card);
      }
      const stateLabel = unheard('cortex') ? window.JournalI18n.render('journal.window.health.status.unavailable') : agent.event === 'thinking' ? window.JournalI18n.render('journal.window.health.status.working') :
                        (agent.event === 'tool_start' || agent.event === 'tool_end') ? window.JournalI18n.render('journal.window.health.status.working') : window.JournalI18n.render('journal.window.health.status.running.variant2');
      const elapsed = runningFor(Number(agent.elapsed_seconds) * 1000);
      card.children[0].querySelector('.activity-card-id-value').textContent = '…' + getAgentId(agent.use_id);
      const runName = Object.hasOwn(SERVICE_NAMES, agent.name) ? SERVICE_NAMES[agent.name] : talentName(agent.name);
      card.children[1].textContent = runName || window.JournalI18n.render('journal.window.health.visible.text.default');
      card.children[2].textContent = stateLabel;
      card.children[3].textContent = elapsed;
      card.children[4].textContent = agent.provider || window.JournalI18n.render('journal.window.health.visible.text.unknown');
    }
    updateAllQuiet();
    updateStatusSummary();
  }

  // Update importer grid
  function updateImporterGrid() {
    const activeImports = Array.from(state.imports.values()).filter(i => i.event !== 'completed');

    if (activeImports.length === 0) {
      elements.importerSection.classList.add('hidden');
      updateAllQuiet();
      updateStatusSummary();
      return;
    }

    elements.importerSection.classList.remove('hidden');

    const container = elements.importerGrid;
    const existingByKey = new Map();
    for (const child of Array.from(container.children)) {
      const k = child.getAttribute('data-key');
      if (k) existingByKey.set(k, child);
    }
    const newKeys = new Set(activeImports.map(i => i.import_id));
    for (const [k, child] of existingByKey) {
      if (!newKeys.has(k)) container.removeChild(child);
    }
    for (const imp of activeImports) {
      const key = imp.import_id;
      const isError = imp.event === 'error';
      let card = existingByKey.get(key);
      if (!card) {
        card = document.createElement('div');
        card.setAttribute('data-key', key);
        const idEl = document.createElement('div');
        idEl.className = 'activity-card-id';
        card.appendChild(idEl);
        const nameEl = document.createElement('div');
        nameEl.className = 'activity-card-name';
        card.appendChild(nameEl);
        const stateEl = document.createElement('div');
        stateEl.className = 'activity-card-state';
        card.appendChild(stateEl);
        const errorEl = document.createElement('div');
        errorEl.className = 'activity-card-error';
        card.appendChild(errorEl);
        const retryWrap = document.createElement('div');
        retryWrap.style.marginTop = '0.3em';
        const openLink = document.createElement('a');
        openLink.setAttribute('data-action', 'open-import');
        openLink.className = 'import-retry-btn';
        openLink.textContent = window.JournalI18n.render('journal.window.health.importer.open.import');
        retryWrap.appendChild(openLink);
        card.appendChild(retryWrap);
        const progressWrap = document.createElement('div');
        progressWrap.className = 'activity-card-progress';
        const progressBar = document.createElement('div');
        progressBar.className = 'activity-card-progress-bar';
        progressWrap.appendChild(progressBar);
        card.appendChild(progressWrap);
        const elapsedEl = document.createElement('div');
        elapsedEl.className = 'activity-card-elapsed';
        card.appendChild(elapsedEl);
        const providerEl = document.createElement('div');
        providerEl.className = 'activity-card-provider';
        card.appendChild(providerEl);
        container.appendChild(card);
      }

      const cardClass = isError ? 'import-error' : 'import-active';
      card.className = 'activity-card ' + cardClass;
      const progress = imp.stage === 'initialization' ? 25 :
                      imp.stage === 'transcribing' ? 50 :
                      imp.stage === 'segmenting' ? 75 : 90;
      const elapsed = runningFor(Number(imp.elapsed_ms));
      const humanStage = imp.stage === 'initialization' ? window.JournalI18n.render('journal.window.health.status.starting') :
                         imp.stage === 'transcribing' ? window.JournalI18n.render('journal.window.health.status.transcribing.audio') :
                         imp.stage === 'segmenting' ? window.JournalI18n.render('journal.window.health.status.organizing.segments') : window.JournalI18n.render('journal.window.health.status.processing');

      if (isError && imp.error) {
        card.children[3].textContent = truncate(imp.error, 40);
        card.children[3].style.display = '';
        card.children[4].style.display = '';
        const openLink = card.children[4].querySelector('a');
        if (openLink) {
          openLink.href = imp.import_id ? `/app/import/${encodeURIComponent(imp.import_id)}` : '/app/import/';
        }
      } else {
        card.children[3].textContent = '';
        card.children[3].style.display = 'none';
        card.children[4].style.display = 'none';
      }

      card.children[0].textContent = '…' + getAgentId(imp.import_id);
      card.children[1].textContent = truncate(imp.input_file || window.JournalI18n.render('journal.window.health.status.import'), 20);
      card.children[2].textContent = (isError ? '! ' : '')
        + (importUnheard(imp) ? window.JournalI18n.render('journal.window.health.status.unavailable') : humanStage);
      card.children[2].setAttribute('data-internal-stage', imp.stage || 'processing');
      card.children[5].children[0].style.width = progress + '%';
      card.children[6].textContent = elapsed;
      card.children[7].textContent = imp.file_type || window.JournalI18n.render('journal.window.health.visible.text.unknown');
    }
    updateAllQuiet();
    updateStatusSummary();
  }

  function handleThinkEvent(msg) {
    if (msg.event === 'started') {
      state.thinkActive = true;
      state.think = { mode: msg.mode, day: msg.day };
      updateThinkCard();
    } else if (msg.event === 'status') {
      state.thinkActive = true;
      state.think = { ...state.think, ...msg };
      updateThinkCard();
    } else if (msg.event === 'completed') {
      state.thinkActive = false;
      state.think = null;
      updateThinkCard();
    }
  }

  function updateThinkCard() {
    if (!state.thinkActive || !state.think) {
      elements.thinkCard.classList.add('hidden');
      updateAllQuiet();
      updateStatusSummary();
      return;
    }

    elements.thinkCard.classList.remove('hidden');
    const d = state.think;

    // Info fields
    const thinkDay = d.day
      ? ((typeof d.day === 'string' && /^\d{8}$/.test(d.day) && typeof window.JournalFormat?.day === 'function')
          ? window.JournalI18n.dateInSentence(window.JournalFormat.day(d.day))
          : d.day)
      : null;
    renderInfoItems(elements.thinkInfo, [
      { label: window.JournalI18n.render('journal.window.health.status.mode'), value: d.mode || null },
      { label: window.JournalI18n.render('journal.window.health.status.day'), value: thinkDay },
      { label: window.JournalI18n.render('journal.window.health.status.facet'), value: d.facet || null },
      { label: window.JournalI18n.render('journal.window.health.status.segment'), value: d.segment || null },
    ]);

    // Progress bars
    const progressItems = [];
    if (d.agents_total > 0) {
      progressItems.push({ label: window.JournalI18n.render('journal.window.health.thinking.check.progress.runs', [['completed', String(d.agents_completed || 0)], ['total', String(d.agents_total)]]), pct: Math.round((d.agents_completed || 0) / d.agents_total * 100) });
    }
    if (d.segments_total > 0) {
      progressItems.push({ label: window.JournalI18n.render('journal.window.health.thinking.check.progress.segments', [['completed', String(d.segments_completed || 0)], ['total', String(d.segments_total)]]), pct: Math.round((d.segments_completed || 0) / d.segments_total * 100) });
    }
    const progContainer = elements.thinkProgress;
    while (progContainer.children.length > progressItems.length) {
      progContainer.removeChild(progContainer.lastChild);
    }
    progressItems.forEach((item, i) => {
      let wrap = progContainer.children[i];
      if (!wrap) {
        wrap = document.createElement('div');
        wrap.className = 'think-progress';
        const label = document.createElement('div');
        label.className = 'think-progress-label';
        wrap.appendChild(label);
        const bar = document.createElement('div');
        bar.className = 'think-progress-bar';
        const fill = document.createElement('div');
        fill.className = 'think-progress-fill';
        bar.appendChild(fill);
        wrap.appendChild(bar);
        progContainer.appendChild(wrap);
      }
      wrap.children[0].textContent = item.label;
      wrap.children[1].children[0].style.width = item.pct + '%';
    });

    // Current agents
    if (unheard('think')) {
      elements.thinkAgents.textContent = window.JournalI18n.render('journal.window.health.status.unavailable');
    } else if (d.current_agents && d.current_agents.length > 0) {
      elements.thinkAgents.textContent = window.JournalI18n.render('journal.window.health.thinking.check.running', [['agents', window.JournalI18n.list(d.current_agents)]]);
    } else {
      elements.thinkAgents.textContent = '';
    }

    updateAllQuiet();
    updateStatusSummary();
  }

  const LOG_BUFFER_SIZE = 50;

  // Browser-side classification for streamed diagnostic lines.
  function classifyLogLevel(stream, line) {
    const normalizedStream = (stream || '').trim().toLowerCase();
    const text = line || '';

    if (normalizedStream === 'stderr' && /\b(?:ERROR|CRITICAL|FATAL)\b/.test(text)) return 'error';
    if (/^Traceback \(most recent call last\):/.test(text)) return 'error';
    if (/: error while loading shared libraries:/.test(text)) return 'error';
    if (/\bsolstone isn't running\b/.test(text)) return 'error';
    if (/\b(?:ERROR|CRITICAL|FATAL)\b/.test(text)) return 'error';

    if (/\b(?:WARNING|WARN)\b/.test(text)) return 'warning';
    if (/\bUserWarning\b/.test(text)) return 'warning';
    if (/^\S+\s+W\s+/.test(text)) return 'warning';
    if (/\b(?:not reachable|Connection refused)\b/.test(text)) return 'warning';

    if (/\bDEBUG\b/.test(text)) return 'debug';

    if (/\bINFO\b/.test(text)) return 'info';
    if (/^\S+\s+I\s+/.test(text)) return 'info';

    return 'info';
  }

  function stripLogPrefix(line) {
    return line.replace(/^\S+\s+\[[^\]]+\]\s+/, '');
  }

  function logLevelMatchesFilter(level) {
    if (state.logLevelFilter === 'error') return level === 'error';
    if (state.logLevelFilter === 'warning') return level === 'error' || level === 'warning';
    if (state.logLevelFilter === 'info') return level === 'error' || level === 'warning' || level === 'info';
    return true;
  }

  function formatLogTime(ts) {
    if (window.JournalClock?.parts) {
      const p = window.JournalClock.parts(ts);
      if (p) return p.hour + ':' + p.minute + ':' + p.second;
    }
    const date = new Date(ts);
    if (Number.isNaN(date.getTime())) return '';
    return [date.getHours(), date.getMinutes(), date.getSeconds()]
      .map(part => String(part).padStart(2, '0'))
      .join(':');
  }

  function filteredLogRecords(records) {
    const streamFilter = elements.logStreamFilter.value;
    return records.filter((record) => {
      const streamMatch = streamFilter === 'all' || streamFilter === record.stream;
      if (!streamMatch) return false;
      return logLevelMatchesFilter(classifyLogLevel(record.stream, record.line));
    });
  }

  function countErrorRecords(records) {
    return records.filter(record => classifyLogLevel(record.stream, record.line) === 'error').length;
  }

  function toggleLogServiceCollapse(service) {
    const collapsed = state.logCollapsedServices.get(service) === true;
    state.logCollapsedServices.set(service, !collapsed);
    renderLogs();
  }

  function makeLogServiceHeader(service, records) {
    const collapsed = state.logCollapsedServices.get(service) === true;
    const header = document.createElement('div');
    header.className = 'logs-service-header';
    header.setAttribute('data-svc', service);
    header.setAttribute('role', 'button');
    header.setAttribute('tabindex', '0');
    header.setAttribute('aria-expanded', String(!collapsed));
    if (collapsed) {
      const lines = records.length;
      const errors = countErrorRecords(records);
      header.textContent = window.JournalI18n.render('journal.window.health.logs.service.collapsed', [
        ['service', serviceName(service)], ['lines', String(lines)], ['errors', String(errors)],
        ['line_quantity', window.JournalI18n.cardinalQuantity(lines)],
        ['error_quantity', window.JournalI18n.cardinalQuantity(errors)]
      ]);
    } else {
      header.textContent = '── ' + serviceName(service) + ' ──';
    }
    header.addEventListener('click', () => toggleLogServiceCollapse(service));
    header.addEventListener('keydown', (event) => {
      if (event.key === 'Enter' || event.key === ' ') {
        event.preventDefault();
        toggleLogServiceCollapse(service);
      }
    });
    return header;
  }

  function appendLogLine(parent, service, record) {
    const level = classifyLogLevel(record.stream, record.line);
    if (!logLevelMatchesFilter(level)) return false;

    const line = document.createElement('div');
    line.className = 'logs-line logs-level-' + level;
    if (state.logCollapsedServices.get(service) === true) {
      line.classList.add('logs-svc-collapsed');
    }
    if (record.ts) {
      line.dataset.ts = String(record.ts);
      line.dataset.hhmmss = formatLogTime(record.ts);
    }
    line.appendChild(document.createTextNode(record.line));
    parent.appendChild(line);
    return true;
  }

  function applyPendingLogAnchor() {
    const anchor = state.pendingLogAnchor;
    if (!anchor) return;
    state.pendingLogAnchor = null;
    const lines = Array.from(elements.logsViewport.querySelectorAll('.logs-line[data-ts]'));
    if (lines.length === 0) return;
    let best = lines[0];
    let bestDelta = Math.abs(Number(best.dataset.ts) - anchor);
    for (const line of lines.slice(1)) {
      const delta = Math.abs(Number(line.dataset.ts) - anchor);
      if (delta < bestDelta) {
        best = line;
        bestDelta = delta;
      }
    }
    best.classList.add('log-row-anchored');
    best.scrollIntoView({ behavior: 'smooth', block: 'center' });
    setTimeout(() => best.classList.remove('log-row-anchored'), 1600);
  }

  function handleLogsEvent(msg) {
    if (msg.event !== 'line') return;

    const name = msg.name || 'unknown';
    const record = { ts: msg.ts || Date.now(), stream: msg.stream || 'stdout', line: msg.line || '' };
    state.logTotalCount++;
    state.lastLogTs = record.ts;

    // Check if this is a new service before adding to buffer
    const isNew = !state.serviceLogs.has(name);

    // Buffer per service
    if (isNew) {
      state.serviceLogs.set(name, []);
    }
    const buf = state.serviceLogs.get(name);
    buf.push(record);
    if (buf.length > LOG_BUFFER_SIZE) buf.shift();

    if (classifyLogLevel(record.stream, record.line) === 'error') {
      window.AppServices?.quietNotifs?.add({
        source: name,
        message: stripLogPrefix(record.line),
        ts: record.ts
      });
      elements.logsAnnouncer.textContent = stripLogPrefix(record.line);
      state.logErrorCount++;
      elements.logErrorBadge.textContent = renderCount('journal.window.health.logs.errors.count', state.logErrorCount);
      elements.logErrorBadge.classList.remove('hidden');
      if (state.logsCollapsed) {
        state.logsCollapsed = false;
        document.querySelector('.logs-card').classList.remove('logs-collapsed');
        elements.logsCollapseIndicator.textContent = window.JournalI18n.render('journal.window.health.visible.text.hide');
        document.querySelector('.logs-header').setAttribute('aria-expanded', 'true');
        renderLogs();
        state.lastLogFilter = null;
      }
    }

    // Update service filter dropdown if new service
    if (isNew) listLogService(name);

    renderLogs(name, record);
    updateLogsBadge();
  }

  function listLogService(name) {
    if (Array.from(elements.logServiceFilter.children).some(opt => opt.value === name)) return;
    const opt = document.createElement('option');
    opt.value = name;
    opt.textContent = serviceName(name);
    elements.logServiceFilter.appendChild(opt);
  }

  function renderLogs(newService, newRecord) {
    if (state.deepLinkMode) return;
    const serviceFilter = elements.logServiceFilter.value;
    const viewport = elements.logsViewport;
    const filterKey = serviceFilter + ':' + elements.logStreamFilter.value + ':' + state.logLevelFilter;
    const atBottom = isAtBottom(viewport);

    // Incremental append: when following, filters unchanged, and we have a new record
    if (newRecord && state.lastLogFilter === filterKey && viewport.children.length > 0) {
      const serviceMatch = serviceFilter === 'all' || serviceFilter === newService;
      const streamMatch = elements.logStreamFilter.value === 'all' || elements.logStreamFilter.value === newRecord.stream;
      const levelMatch = logLevelMatchesFilter(classifyLogLevel(newRecord.stream, newRecord.line));
      if (serviceMatch && streamMatch && levelMatch) {
        if (state.logCollapsedServices.get(newService) === true) {
          renderLogs();
          return;
        }
        if (serviceFilter === 'all' && !viewport.querySelector(`[data-svc="${CSS.escape(newService)}"]`)) {
          viewport.appendChild(makeLogServiceHeader(newService, filteredLogRecords(state.serviceLogs.get(newService) || [])));
        }
        appendLogLine(viewport, newService, newRecord);
        if (state.logFollow && atBottom) {
          scrollLogsToBottom(viewport);
        }
        return;
      }
    }

    state.lastLogFilter = filterKey;

    // Check if user has scrolled away from bottom before updating
    const wasAtBottom = isAtBottom(viewport);

    const fragment = document.createDocumentFragment();
    const services = serviceFilter === 'all'
      ? Array.from(state.serviceLogs.keys()).sort()
      : (state.serviceLogs.has(serviceFilter) ? [serviceFilter] : []);

    for (const svc of services) {
      const lines = state.serviceLogs.get(svc) || [];
      const filtered = filteredLogRecords(lines);
      if (filtered.length === 0) continue;

      fragment.appendChild(makeLogServiceHeader(svc, filtered));

      for (const rec of filtered) {
        appendLogLine(fragment, svc, rec);
      }
    }

    viewport.textContent = '';
    viewport.appendChild(fragment);

    // Auto-scroll if following
    if (state.logFollow && wasAtBottom) {
      scrollLogsToBottom(viewport);
    }
    applyPendingLogAnchor();
  }

  // Event handlers by tract
  function handleSupervisorEvent(msg) {
    if (msg.event === 'status-error') {
      state.queuedWorkAuthoritySeen = true;
      invalidateRealtime();
      return;
    }
    if (msg.event === 'status') {
      state.queuedWorkAuthoritySeen = true;
      state.supervisorSeen = true;
      state.supervisorStatusAt = Date.now();
      state.readOnly = msg.read_only === true;
      state.thinkingRetryAt = msg.thinking_retry_at_ms ?? null;
      state.heldWorkSnapshot = {
        queues: msg.queues || {}, held: msg.held || [], queueHold: msg.queue_hold || null,
        observedAt: state.supervisorStatusAt,
      };
      state.heldWorkCurrent = true;
      if (!state.connected) {
        state.connected = true;
        connectError = false;
      }

      // Update running services
      const cortexWasRunning = state.services.has('cortex');
      if (msg.services) {
        state.services.clear();
        msg.services.forEach(svc => {
          state.services.set(svc.name, svc);
        });
      }

      // Update crashed services (separate array)
      if (msg.crashed) {
        state.crashed.clear();
        msg.crashed.forEach(svc => {
          state.crashed.set(svc.name, svc);
        });
      } else {
        state.crashed.clear();
      }

      const cortexDownInSnapshot = state.crashed.has('cortex')
        || (cortexWasRunning && Array.isArray(msg.services) && !state.services.has('cortex'));
      if (cortexDownInSnapshot) {
        state.cortexSeen = false;
        state.cortexStatusAt = null;
        state.agentCount = 0;
        if (state.agents) state.agents.clear();
        if (typeof updateCortexGrid === 'function') updateCortexGrid();
      }

      state.cortexAwaitedSince = state.cortexSeen ? null : state.cortexAwaitedSince ?? Date.now();

      // Update tasks
      state.tasks = msg.tasks || [];
      if ((window.BackupStatus?.running?.() === true) !== state.backupRunDrawn) {
        readingOf('backup').drawn = undefined;
        drawReadings();
      }

      // Update health
      state.health = {
        stale_heartbeats: msg.stale_heartbeats || []
      };

      // Update queues
      state.queues = msg.queues || {};
      state.schedules = msg.schedules || [];

      if (typeof armSkeletonTimeout === 'function') armSkeletonTimeout();
      updateVitals();
      updateAllQuiet();
    }
  }

  function handleCortexEvent(msg) {
    // Handle status event first (no use_id at top level)
    if (msg.event === 'status') {
      // Update agent count for vitals
      state.cortexSeen = true;
      state.cortexAwaitedSince = null;
      state.cortexStatusAt = Date.now();
      state.agentCount = msg.running_uses || 0;

      // Status event contains array of uses
      if (msg.uses) {
        // Clear uses not in status (they finished)
        const activeIds = new Set(msg.uses.map(a => a.use_id));
        state.agents.forEach((_, id) => {
          if (!activeIds.has(id)) {
            state.agents.delete(id);
          }
        });

        // Update/add uses from status
        msg.uses.forEach(agent => {
          const existing = state.agents.get(agent.use_id) || {};
          state.agents.set(agent.use_id, {
            ...existing,
            use_id: agent.use_id,
            name: agent.name,
            provider: agent.provider,
            elapsed_seconds: agent.elapsed_seconds,
            event: existing.event || 'thinking'
          });
        });
      }

      updateVitals();
      updateCortexGrid();
      return;
    }

    // Individual agent events require use_id
    const agentId = msg.use_id;
    if (!agentId) return;

    // Track start time for client-side elapsed updates
    const existing = state.agents.get(agentId) || {};
    const startTs = msg.event === 'start' ? msg.ts : existing.startTs;

    state.agents.set(agentId, {
      ...existing,
      use_id: agentId,
      name: msg.name || existing.name,
      provider: msg.provider || existing.provider,
      model: msg.model || existing.model,
      event: msg.event,
      ts: msg.ts,
      startTs: startTs
    });

    // Start elapsed timer when first agent appears
    if (state.agents.size > 0) {
      startElapsedTimer();
    }

    // Remove finished/error agents after delay
    if (msg.event === 'finish' || msg.event === 'error') {
      state.lastAgentFinishTs = msg.ts || Date.now();
      if (msg.event === 'error') {
        appendRecentError({
          type: 'agent',
          id: agentId,
          name: msg.name || existing.name || 'unknown',
          error: msg.error || window.CONVEY_COPY.UNKNOWN_ERROR,
          summary: msg.summary || msg.message || null,
          key: msg.key || msg.semantic_key || null,
          reason_code: msg.reason_code || null,
          provider: msg.provider || existing.provider || null,
          model: msg.model || existing.model || null,
          service: 'cortex',
          ts: Date.now()
        });
      }
      setTimeout(() => {
        state.agents.delete(agentId);
        updateCortexGrid();
      }, 5000);
    }

    updateCortexGrid();
  }

  function handleObserveEvent(msg) {
    if (!msg.stream) return;
    const existing = state.clients.get(msg.stream) || {};
    state.clients.set(msg.stream, { ...existing, ...msg, lastSeen: Date.now() });
    updateObserve();
    updateClients();
    // A stream first met on the socket re-reads the label table once, then
    // renders again with what it learned.
    if (window.JournalFormat.needsStreamLabel(msg.stream)) {
      window.JournalFormat.noteLiveStream(msg.stream).then(() => {
        updateObserve();
        updateClients();
      });
    }
  }

  function handleImporterEvent(msg) {
    const importId = msg.import_id;
    if (!importId) return;

    if (msg.event === 'started') {
      state.imports.set(importId, {
        import_id: importId,
        input_file: msg.input_file,
        file_type: msg.file_type,
        stage: msg.stage,
        event: 'started',
        elapsed_ms: 0,
        lastSeen: Date.now()
      });
    } else if (msg.event === 'status') {
      const existing = state.imports.get(importId) || {};
      state.imports.set(importId, {
        ...existing,
        stage: msg.stage,
        elapsed_ms: msg.elapsed_ms,
        event: 'status',
        lastSeen: Date.now()
      });
    } else if (msg.event === 'completed') {
      const existing = state.imports.get(importId) || {};
      state.imports.set(importId, {
        ...existing,
        event: msg.event
      });

      // Remove after delay
      setTimeout(() => {
        state.imports.delete(importId);
        updateImporterGrid();
      }, 5000);
    } else if (msg.event === 'error') {
      const existing = state.imports.get(importId) || {};
      state.imports.set(importId, {
        ...existing,
        event: 'error',
        error: msg.error || window.CONVEY_COPY.UNKNOWN_ERROR,
        lastSeen: Date.now()
      });

      appendRecentError({
        type: 'import',
        id: importId,
        name: msg.input_file || existing.input_file || 'unknown',
        error: msg.error || window.CONVEY_COPY.UNKNOWN_ERROR,
        summary: msg.summary || msg.message || null,
        key: msg.key || msg.semantic_key || null,
        reason_code: msg.reason_code || null,
        provider: msg.provider || null,
        model: msg.model || null,
        service: 'importer',
        stage: existing.stage || msg.stage || 'unknown',
        ts: Date.now()
      });

      // Keep error visible longer
      setTimeout(() => {
        state.imports.delete(importId);
        updateImporterGrid();
      }, 15000);
    }

    updateImporterGrid();
  }

  // Main event handler
  function handleEvent(msg) {
    const eventTs = Date.now();
    state.lastEventTs = eventTs;
    const tract = msg.tract;
    // One run's event says nothing of the others; only a status names them all.
    if (tract !== 'cortex' || msg.event === 'status') state.unheard.delete(tract);
    if (tract === 'supervisor') handleSupervisorEvent(msg);
    else if (tract === 'cortex') handleCortexEvent(msg);
    else if (tract === 'observe') handleObserveEvent(msg);
    else if (tract === 'importer') handleImporterEvent(msg);
    else if (tract === 'think') handleThinkEvent(msg);
    else if (tract === 'logs') handleLogsEvent(msg);
    updateConnectionHealth();
    updateStatusSummary();
  }

  // Log controls
  // A phone's late blur as a filter's menu closes goes back to the filter.
  elements.logServiceFilter.addEventListener('change', () => {
    renderLogs();
    window.SolFocus.keepAfterPick(elements.logServiceFilter);
  });
  elements.logLevelFilter.addEventListener('change', () => {
    state.logLevelFilter = elements.logLevelFilter.value;
    renderLogs();
    window.SolFocus.keepAfterPick(elements.logLevelFilter);
  });
  elements.logStreamFilter.addEventListener('change', () => {
    renderLogs();
    window.SolFocus.keepAfterPick(elements.logStreamFilter);
  });
  elements.logsViewport.addEventListener('scroll', () => {
    if (programmaticScroll) return;
    if (!isAtBottom(elements.logsViewport)) {
      state.logFollow = false;
      elements.logFollowBtn.classList.remove('active');
    }
  });
  function toggleLogsCollapse() {
    state.logsCollapsed = !state.logsCollapsed;
    const card = document.querySelector('.logs-card');
    const header = document.querySelector('.logs-header');
    card.classList.toggle('logs-collapsed', state.logsCollapsed);
    header.setAttribute('aria-expanded', String(!state.logsCollapsed));
    elements.logsCollapseIndicator.textContent = state.logsCollapsed ? window.JournalI18n.render('journal.window.health.visible.text.show') : window.JournalI18n.render('journal.window.health.visible.text.hide');
    if (!state.logsCollapsed) renderLogs();
  }
  // Lines that arrived while the fold was closed had no height to follow.
  document.getElementById('technicalDetails')?.addEventListener('toggle', () => {
    if (!state.logsCollapsed) renderLogs();
  });
  document.querySelector('.logs-header').addEventListener('click', (e) => {
    if (state.deepLinkMode || e.target.closest('.logs-controls')) return;
    toggleLogsCollapse();
  });
  document.querySelector('.logs-header').addEventListener('keydown', (e) => {
    if (state.deepLinkMode || e.target.closest('.logs-controls')) return;
    if (e.key === 'Enter' || e.key === ' ') {
      e.preventDefault();
      toggleLogsCollapse();
    }
  });
  elements.logFollowBtn.addEventListener('click', () => {
    state.logFollow = !state.logFollow;
    elements.logFollowBtn.classList.toggle('active', state.logFollow);
    if (state.logFollow) {
      scrollLogsToBottom(elements.logsViewport);
    }
  });
  elements.logClearBtn.addEventListener('click', () => {
    state.serviceLogs.clear();
    state.logTotalCount = 0;
    state.logErrorCount = 0;
    state.lastLogTs = null;
    state.lastLogFilter = null;
    state.logCollapsedServices.clear();
    elements.logErrorBadge.textContent = '';
    elements.logErrorBadge.classList.add('hidden');
    elements.logServiceFilter.innerHTML = `<option value="all">${window.JournalI18n.renderHtml('journal.window.health.option.label.all.services')}</option>`;
    updateLogsBadge();
    renderLogs();
  });
  function exportLogsText(viewport = elements.logsViewport) {
    const lines = Array.from(viewport.children)
      .filter((child) => !child.classList.contains('logs-svc-collapsed'))
      .map((child) => child.textContent.replace(/(?:\r\n|\r|\n)$/, ''));
    return lines.length > 0 ? lines.join('\n') + '\n' : '';
  }
  elements.logExportBtn.addEventListener('click', () => {
    const content = exportLogsText();
    const blob = new Blob([content], { type: 'text/plain' });
    const url = URL.createObjectURL(blob);
    const a = document.createElement('a');
    a.href = url;
    a.download = 'solstone-logs-' + new Date().toISOString().slice(0, 19).replace(/:/g, '') + '.txt';
    document.body.appendChild(a);
    a.click();
    document.body.removeChild(a);
    URL.revokeObjectURL(url);
  });

  // Deep-link: display log file content if ?log= param is present
  const deepLinkLog = new URLSearchParams(window.location.search).get('log');
  if (deepLinkLog) {
    state.logsCollapsed = false;
    document.querySelector('.logs-card').classList.remove('logs-collapsed');
    elements.logsCollapseIndicator.textContent = window.JournalI18n.render('journal.window.health.visible.text.hide');
    document.querySelector('.logs-header').setAttribute('aria-expanded', 'true');
    const viewport = elements.logsViewport;
    const logsCard = viewport.closest('.logs-card');
    const logsTitle = logsCard.querySelector('.logs-title');
    const logsControls = logsCard.querySelector('.logs-controls');

    // Hide dashboard cards and suppress live log rendering
    const dashboard = document.querySelector('.health-dashboard');
    dashboard.querySelectorAll('.vitals-bar, .observe-card, .clients-card, .registered-clients-card, .activity-grids, .think-card').forEach(el => el.style.display = 'none');
    state.deepLinkMode = true;
    elements.logsSummaryBadge.style.display = 'none';

    // Replace header with log file context
    logsTitle.textContent = window.JournalI18n.render('journal.window.health.visible.text.log.file');
    logsControls.innerHTML = `<button id="logBackBtn">${window.JournalI18n.renderHtml('journal.window.health.button.label.back.to.dashboard')}</button>`;
    function parseDeepLinkLogLine(rawLine) {
      const prefixed = rawLine.match(/^\S+\s+\[([^\]]+)\]\s?(.*)$/) || rawLine.match(/^\[([^\]]+)\]\s?(.*)$/);
      if (!prefixed) return { stream: 'log', classifierLine: rawLine };
      const label = prefixed[1];
      const splitAt = label.lastIndexOf(':');
      if (splitAt === -1) return { stream: 'log', classifierLine: rawLine };
      return { stream: label.slice(splitAt + 1), classifierLine: prefixed[2] || '' };
    }

    function appendDeepLinkLogLine(parent, rawLine, streamOverride, classifierOverride) {
      const parsed = parseDeepLinkLogLine(rawLine);
      const stream = streamOverride || parsed.stream;
      const classifierLine = classifierOverride || (streamOverride ? rawLine : parsed.classifierLine);
      const level = classifyLogLevel(stream, classifierLine);
      const line = document.createElement('div');
      line.className = 'logs-line logs-level-' + level;
      line.textContent = rawLine;
      parent.appendChild(line);
    }

    viewport.textContent = '';
    appendDeepLinkLogLine(viewport, window.JournalI18n.render('journal.window.health.status.loading.variant2'), 'stdout');

    fetch('/app/health/api/log?path=' + encodeURIComponent(deepLinkLog))
      .then(r => r.json().then(data => ({ok: r.ok, data})))
      .then(({ok, data}) => {
        viewport.textContent = '';
        if (!ok) {
          const message = data.error || window.CONVEY_COPY.LOG_READ_FAILED;
          appendDeepLinkLogLine(viewport, message, 'stderr', 'ERROR: ' + message);
          return;
        }
        const pathHeader = document.createElement('div');
        pathHeader.className = 'logs-service-header';
        pathHeader.textContent = '── ' + data.path + ' ──';
        viewport.appendChild(pathHeader);
        data.content.split('\n').forEach((rawLine) => {
          appendDeepLinkLogLine(viewport, rawLine);
        });
      })
      .catch(() => {
        viewport.textContent = '';
        appendDeepLinkLogLine(viewport, window.JournalI18n.render('journal.window.health.window.explanation.network.error.loading.log.file'), 'stderr', 'ERROR: network error loading log file');
      });

    ctx.on(document, 'click', function(e) {
      if (e.target && e.target.id === 'logBackBtn') {
        openPage('/app/health');
      }
    });

	    // Scroll logs card into view
	    if (!kept) {
	      openTechnicalDetails();
	      logsCard.scrollIntoView({behavior: 'smooth'});
	    }
	  }

	  function runRecentErrorsFocus(day, talent) {
	    state.recentErrorsFilter = { day, talent };
	    state.pendingRecentErrorsFocus = true;
	    updateErrorSummary();
	  }
	  function focusRecentErrors() {
	    const hashParams = new URLSearchParams(window.location.hash.replace(/^#/, ''));
	    if (deepLinkLog || hashParams.get('focus') !== 'recent-errors') return;
	    const day = hashParams.get('day') || 'today';
	    const talent = hashParams.get('talent') || '';
	    runRecentErrorsFocus(day, talent);
	  }
		  // Drawing the list drops focus from it, so one listed already is left as it is.
		  function seedAgentErrors(seed, again = false) {
		    const listed = entry => entry?.id && state.recentErrors.some(item => item.id === entry.id
		      && JSON.stringify({ ...item, ...entry }) === JSON.stringify(item));
		    const entries = (Array.isArray(seed) ? seed : []).filter(entry => !dismissedErrors.has(entry?.id) && !listed(entry));
		    entries.forEach(entry => appendRecentError(entry));
		    if (entries.length === 0 && !again) updateErrorSummary();
		    updateStatusSummary();
		  }

			  // Listen to all Callosum events
  const healthInfoReady = loadHealthInfo();
  const registeredClientsReady = loadRegisteredClients();
	  let healthInitialized = false;

  // Live updates were lost. What they drew stays, because a link that drops for
  // a moment brings it back, and each part says it is out of date until it is
  // heard again. `streamUp`: only the status stopped coming.
  function invalidateRealtime({ streamUp = true } = {}) {
    if (state.agents.size || state.imports.size || state.clients.size || state.think) {
      state.unheard = new Set(['cortex', 'importer', 'observe', 'think']);
      state.unheardSince = streamUp ? Date.now() : null;
    }
    state.heldWorkCurrent = false;
    state.thinkingRetryAt = null;
    state.connected = false;
    state.supervisorSeen = false;
    state.cortexSeen = false;
    state.cortexAwaitedSince = null;
    state.supervisorStatusAt = null;
    state.cortexStatusAt = null;
    state.lastEventTs = null;
    updateLive();
    updateConnectionHealth();
  }

  function updateLive() {
    updateVitals();
    updateCortexGrid();
    updateImporterGrid();
    updateThinkCard();
    updateObserve();
    updateClients();
  }

  // What isn't reported again soon after the stream is back is over.
  function dropUnheard() {
    const since = state.unheardSince;
    state.unheardSince = null;
    if (unheard('cortex')) state.agents.clear();
    if (unheard('think')) {
      state.think = null;
      state.thinkActive = false;
    }
    state.imports.forEach((imp, id) => {
      if ((imp.lastSeen || 0) < since) state.imports.delete(id);
    });
    state.unheard = new Set();
    updateLive();
  }

	  function initHealthRealtime() {
	    if (window.appEvents) {
	      // The stream is heard while the tab is hidden, too: its reports date what is shown.
	      ctx.onDispose(window.appEvents.listen('*', handleEvent));
          const cachedSupervisor = window.appEvents.latestStatus?.('supervisor');
          if (cachedSupervisor) handleEvent(cachedSupervisor);
          const cortexCrashed = typeof state !== 'undefined' && state.crashed.has('cortex');
          const cachedCortex = cortexCrashed ? null : window.appEvents.latestStatus?.('cortex');
          if (cachedCortex) handleEvent(cachedCortex);
          let streamAttempted = false;
          ctx.onConnectionState(({ connected, state: streamState }) => {
            if (connected) {
              streamAttempted = true;
              if (state.unheard?.size) state.unheardSince = Date.now();
              armSkeletonTimeout();
              return;
            }
            invalidateRealtime({ streamUp: false });
            if (streamState === 'connecting') {
              streamAttempted = true;
            } else if (streamAttempted) {
              // The stream opened or tried to and then failed: nothing pending
              // is still on its way.
              sweepUnresolvedSkeletons();
            }
          });
    } else {
      armSkeletonTimeout();
    }
	  }

	  function initHealth() {
	    if (healthInitialized) return;
	    healthInitialized = true;
	    applyHealthCopy();
    // Do not hold the first Health paint or its existing readiness signal on
    // this independent read. Later reads share the existing visible-tab cycle.
    const backupReady = new Promise(resolve => requestAnimationFrame(() => resolve(loadBackupStatus())));
    requestAnimationFrame(() => loadSpeechSetup());
    requestAnimationFrame(() => loadSpeechPacks());
    requestAnimationFrame(() => loadLocalPrograms());
    ctx.on(window, 'hashchange', focusBackupDetails);
    ctx.on(window, 'hashchange', focusTechnicalDetails);
    // With the owner's place, their folds are as they left them. A back without it, as after
    // a reload, opens what its address names.
    ctx.on(document, 'health:version-placed', () => {
      if (!kept && window.location.hash === '#healthSystemDetails') focusTechnicalDetails();
    });
    if (!kept) focusTechnicalDetails();
    if (typeof focusIntegrityCard === 'function') {
      ctx.on(window, 'hashchange', focusIntegrityCard);
    }
    const initialReady = Promise.all([healthInfoReady, registeredClientsReady, loadHealthState()]);
    initialReady.then(() => {
      // The shell's own part of this page can arrive after this.
      const details = document.getElementById('healthSystemDetails');
      if (details) details.dataset.read = 'true';
      document.dispatchEvent(new CustomEvent('health:initial-ready'));
      if (cameBack) return;
      requestAnimationFrame(focusTechnicalDetails);
      if (typeof focusIntegrityCard === 'function') requestAnimationFrame(focusIntegrityCard);
    });
    Promise.all([initialReady, backupReady]).then(() => {
      if (!cameBack) requestAnimationFrame(focusBackupDetails);
    });
	    if (!kept) focusRecentErrors();
	    ctx.on(window, 'hashchange', focusRecentErrors);
	    document.getElementById('glanceErrors')?.addEventListener('click', (e) => {
	      e.preventDefault();
	      runRecentErrorsFocus('today', '');
	    });
	    initHealthRealtime();
	  }

	  // The shell's status block stands in this view and goes back before the view does.
	  ctx.onDispose(() => document.dispatchEvent(new CustomEvent('health:leaving')));
	  ctx.onDispose(tellUnsent);

  function sweepStale() {
    // What wasn't heard while live updates were lost gets its own wait first.
    if (state.unheard.size) return;
    const cutoff = Date.now() - 5 * 60 * 1000;
    let changed = false;
    state.agents.forEach((agent, id) => {
      if ((agent.ts || 0) < cutoff) {
        state.agents.delete(id);
        changed = true;
      }
    });
    if (changed) updateCortexGrid();

    changed = false;
    state.imports.forEach((imp, id) => {
      if (isOld(imp.lastSeen || 0, 5 * 60 * 1000)) {
        state.imports.delete(id);
        changed = true;
      }
    });
    if (changed) updateImporterGrid();
  }

  function updateConnectionHealth() {
    // A busy event bus cannot keep an old supervisor or cortex snapshot fresh.
    if (state.unheardSince && isOld(state.unheardSince, STALE_MS)) dropUnheard();
    if (state.supervisorStatusAt && isOld(state.supervisorStatusAt, 30000)) {
      invalidateRealtime();
      return;
    }
    if (state.cortexStatusAt && isOld(state.cortexStatusAt, 30000)) {
      state.cortexAwaitedSince = state.cortexStatusAt;
      state.cortexStatusAt = null;
      state.cortexSeen = false;
      state.agents.clear();
      updateVitals();
      updateCortexGrid();
    }
    const el = elements.connectionIndicator;
    if (!state.lastEventTs || state.lastEventTs > Date.now()) {
      el.textContent = window.JournalI18n.render('journal.window.health.visible.text.waiting.for.live.updates');
      el.className = 'connection-indicator';
      elements.logsConnectionNote.textContent = window.JournalI18n.render('journal.window.health.visible.text.log.updates.may.be.delayed');
      elements.logsConnectionNote.classList.remove('hidden');
      return;
    }
    const ageMs = Date.now() - state.lastEventTs;
    const ago = Math.floor(ageMs / 1000);
    if (ago >= 60) {
      el.textContent = window.JournalI18n.render('journal.window.health.vitals.connection.quiet.since', [['duration', String(relativeTime(ageMs))]]);
      el.className = 'connection-indicator disconnected';
      elements.logsConnectionNote.textContent = window.JournalI18n.render('journal.window.health.visible.text.log.updates.may.be.delayed');
      elements.logsConnectionNote.classList.remove('hidden');
    } else if (ago >= 30) {
      el.textContent = window.JournalI18n.render('journal.window.health.visible.text.updates.are.slow');
      el.className = 'connection-indicator stale';
      elements.logsConnectionNote.textContent = window.JournalI18n.render('journal.window.health.visible.text.log.updates.may.be.delayed');
      elements.logsConnectionNote.classList.remove('hidden');
    } else {
      el.textContent = window.JournalI18n.render('journal.window.health.vitals.connection.updated', [['age', String(ageAgo(ageMs))]]);
      el.className = 'connection-indicator';
      elements.logsConnectionNote.textContent = '';
      elements.logsConnectionNote.classList.add('hidden');
    }
  }

  // Sweep stale agents and imports every 60s
  let staleSweepTimer = setInterval(unlessResting(sweepStale), 60000);

  let registeredClientsTimer = setInterval(unlessResting(refreshStatusReads), 60000);

  // Connection health indicator — updated every 5s
  // What is on the page gets old while it rests, too.
  const keepTime = () => {
    drawReadings();
    if (window.solContinuity.resting()) return;
    if (state.searchChecking) readState().catch(() => {});
    if (state.mediaChecking) loadMediaBacklog();
    updateConnectionHealth();
    followCheck();
  };
  let connectionHealthTimer = setInterval(keepTime, 5000);

  // What the page missed is read once when it returns. A tab that was only
  // hidden has just read its statuses, unless the link was lost since. What a
  // change has read since the page rested counts, too.
  let readOnShow = false;
  ctx.onDispose(window.appEvents.onLink((lost) => {
    if (!lost) return;
    readOnShow = false;
    readings.forEach((last) => { last.doubted = true; });
  }));
  ctx.onDispose(window.solContinuity.onReturn(() => {
    sweepStale();
    updateConnectionHealth();
    if (!readOnShow) refreshStatusReads();
    readOnShow = false;
    if (!readingOf('brain').asked) loadHealthInfo();
    return readingOf('state').asked ? readingOf('state').out?.catch(() => {}) : loadHealthState();
  }, {
    onRest: () => {
      unshare();
      readings.forEach((last) => { last.asked = false; });
    },
  }));

  // Pause intervals when tab is hidden
  ctx.on(document, 'visibilitychange', () => {
    if (document.hidden) {
      clearInterval(staleSweepTimer);
      staleSweepTimer = null;
      clearInterval(connectionHealthTimer);
      connectionHealthTimer = null;
      clearInterval(registeredClientsTimer);
      registeredClientsTimer = null;
      stopSpeechPacksPoller();
      stopOcrPackPoller();
      if (elapsedTimer) {
        clearInterval(elapsedTimer);
        elapsedTimer = null;
      }
    } else {
      drawReadings();
      sweepStale();
      updateConnectionHealth();
      if (state.agents.size > 0) {
        updateElapsed();
        startElapsedTimer();
      }
      staleSweepTimer = setInterval(unlessResting(sweepStale), 60000);
      if (!window.solContinuity.resting()) {
        refreshStatusReads();
        readOnShow = true;
      }
      registeredClientsTimer = setInterval(unlessResting(refreshStatusReads), 60000);
      connectionHealthTimer = setInterval(keepTime, 5000);
    }
  });

  // What the owner has open and chosen here, for when they are back.
  const FOLDS = ['#technicalDetails', '[data-work-details]', '#integrityCoverage', '#speechSetupDetails',
    '[data-held-list="work"]', '[data-held-list="files"]'];
  ctx.keep({
    save: () => ({
      state: {
        open: FOLDS.filter(fold => page?.querySelector(fold)?.open),
        heldPages: heldWorkPage,
        errors: state.recentErrorsFilter,
        logs: deepLinkLog ? kept?.logs : {
          shown: !state.logsCollapsed,
          service: elements.logServiceFilter.value,
          level: state.logLevelFilter,
          stream: elements.logStreamFilter.value,
        },
      },
    }),
  });
  if (kept) {
    kept.open.forEach((fold) => {
      const drawn = page?.querySelector(fold);
      if (drawn) drawn.open = true;
    });
    state.recentErrorsFilter = kept.errors;
    if (kept.logs && !deepLinkLog) {
      const { shown, service, level, stream } = kept.logs;
      if (service !== 'all') listLogService(service);
      elements.logServiceFilter.value = service;
      elements.logLevelFilter.value = state.logLevelFilter = level;
      elements.logStreamFilter.value = stream;
      if (shown) toggleLogsCollapse();
    }
  }
  initHealth();
  }
});
