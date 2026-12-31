// SPDX-License-Identifier: AGPL-3.0-only
// Copyright (c) 2026 sol pbc

// Thinking, on the view contract: the script only registers, and the view
// starts each time it is mounted. Everything it adds outside its markup goes
// through `ctx` and ends with it: its two page listeners, its timers and the
// sleeps its polls wait on, its history entries and its reads. A read the
// view still has out when it goes never answers, so a poll stops at its next
// read or sleep. The next mount starts from what the journal says, as a full
// load does, so an install, a turn-on or a sign-in still running picks up
// there.
window.SolViews.register('thinking', (() => {
  // What an address asks for, told from the address alone: `needs` runs while
  // the page still shows another view and that view's address.
  const STATE_URL = '/app/thinking/api/state';
  const PACE_URL = '/app/thinking/api/pace';
  const PACE_HASH = '#per-hour';

  function encodeThinkingSegment(value) {
    return encodeURIComponent(value);
  }

  function decodeThinkingSegment(value) {
    try {
      return decodeURIComponent(value);
    } catch (_) {
      return null;
    }
  }

  function todayThinkingDay() {
    if (window.JournalClock) return window.JournalClock.today();
    const now = new Date();
    return `${now.getFullYear()}${String(now.getMonth() + 1).padStart(2, '0')}${String(now.getDate()).padStart(2, '0')}`;
  }

  function thinkingRunsRoute({kind = 'runs', day = '', talent = '', useId = '', facet = '', facetExplicit = false}) {
    const resolvedFacet = facetExplicit && facet ? facet : '';
    const resolvedFacetExplicit = Boolean(resolvedFacet);
    const key = kind === 'run-id'
      ? `run:${useId}`
      : `runs:${day}:${talent}:${useId}`;
    return {kind, day, talent, useId, facet: resolvedFacet, facetExplicit: resolvedFacetExplicit, key};
  }

  function parseThinkingHash(address = window.location.hash) {
    const rawHash = address.replace(/^#/, '');
    const [hash, query = ''] = rawHash.split('?', 2);
    if (!hash.startsWith('runs')) return null;
    const params = new URLSearchParams(query);
    const facet = params.get('facet') || '';
    const facetExplicit = Boolean(facet);
    const parts = hash.split('/');
    if (parts[0] !== 'runs') return null;
    if (parts.length === 1) return {kind: 'runs-root', key: 'runs-root'};
    if (parts[1] === 'run') {
      if (parts.length !== 3 || !parts[2]) return {kind: 'runs-invalid', key: 'runs-invalid'};
      const useId = decodeThinkingSegment(parts[2]);
      return useId
        ? thinkingRunsRoute({kind: 'run-id', useId, facet, facetExplicit})
        : {kind: 'runs-invalid', key: 'runs-invalid'};
    }
    if (parts.length < 2 || parts.length > 4 || !/^\d{8}$/.test(parts[1])) {
      return {kind: 'runs-invalid', key: 'runs-invalid'};
    }
    const decoded = parts.slice(2).map(decodeThinkingSegment);
    if (decoded.some((part) => !part)) return {kind: 'runs-invalid', key: 'runs-invalid'};
    const [talent = '', useId = ''] = decoded;
    if (useId && !talent) return {kind: 'runs-invalid', key: 'runs-invalid'};
    return thinkingRunsRoute({
      kind: 'runs',
      day: parts[1],
      talent,
      useId,
      facet,
      facetExplicit,
    });
  }

  function thinkingDayUrl(day, facet) {
    const path = `/app/thinking/api/talents/${day}`;
    return facet ? `${path}?facet=${encodeURIComponent(facet)}` : path;
  }

  function thinkingRunUrl(useId) {
    return `/app/thinking/api/run/${encodeThinkingSegment(useId)}?presentation=owner`;
  }

  async function needs(route, read) {
    const reads = [read(STATE_URL)];
    if (route.hash === PACE_HASH) reads.push(read(PACE_URL));
    const runs = parseThinkingHash(route.hash);
    // A run that is gone is told in its place, beside the way to the others.
    if (runs?.useId) reads.push(read(thinkingRunUrl(runs.useId), { usable: [404] }));
    else if (runs) reads.push(read(thinkingDayUrl(runs.day || todayThinkingDay(), runs.facet)));
    await Promise.all(reads);
  }

  return { needs, mount };

  function mount(ctx) {
  // The view's only address. Its API lives under it.
  const THINKING_PATH = '/app/thinking/';
  // The view's own markup. Once it has gone, a write that answers late draws
  // into this markup, out of the page, never into a later mount's.
  const viewRoot = document.getElementById('providers');
  const NO_MARKUP = {querySelector: () => null, querySelectorAll: () => []};
  // The shell's focus helpers, in its boot part.
  const SolFocus = window.SolFocus;
  let markupRoot = null;
  let readyReported = false;

  // Readiness, once per mount.
  function reportThinkingReady(readyState) {
    if (readyReported || ctx.disposed) return;
    readyReported = true;
    ctx.ready(readyState);
  }

  function markup() {
    return markupRoot || document;
  }

  // An entry of thinking's own, on its own path. Nothing once it has gone:
  // the address belongs to whatever came next.
  function writeEntry(kind, hash) {
    if (ctx.disposed) return;
    ctx.history[kind](`${THINKING_PATH}${ctx.route.search || ''}${hash}`);
  }

  function disposeThinking() {
    const modal = $('thinkingRunsPromptModal');
    markupRoot = viewRoot || NO_MARKUP;
    // The move places focus, so the dialog's opener doesn't get it first.
    try {
      if (modal?.open) modal.close();
    } catch (_err) {}
    window.ConveyModalLayer?.reconcile?.({restore: false});
  }
  ctx.onDispose(disposeThinking);

  // A full load of /app/thinking is answered by a redirect to /app/thinking/.
  // In the page there is none, so the view takes that address itself.
  if (window.location.pathname === '/app/thinking') {
    ctx.history.replace(`${THINKING_PATH}${window.location.search}${window.location.hash}`);
  }

  // Thoughts per hour: its own section (attachPace, below).
  let pace = null;

  const state = {
    providers: {},
    keys: {},
    access: null,
    savedLane: null,
    localCapability: null,
    hostCapabilities: null,
    pressure: null,
    outputLanguage: null,
    schedule: null,
    scheduleDraft: null,
    scheduleDirty: false,
    dismissedPressure: new Set(),
    localModels: [],
    localAvailability: null,
    localAvailabilityModel: null,
    install: null,
    installPollGeneration: 0,
    installPollLive: false,
    runtimePollGeneration: 0,
    confidentialPollGeneration: 0,
    localConfirmGeneration: 0,
    brainFollowGeneration: 0,
    selectedByoProvider: '',
    byoMode: 'pick',
    byoSelectedModel: '',
    byoModelResolutionTargets: [],
    byoModelStatus: {},
    byoModelVerified: {},
    byoKeyOverride: {},
    pendingSwitchTarget: '',
    // The last refusal a local-setup action met. The card re-renders on every
    // poll tick, so the refusal lives here rather than only in the DOM.
    localSetupError: '',
    confidentialError: '',
    localSetupTone: '',
    runsNavigationGeneration: 0,
    runsRouteKey: '',
    runsLastHash: '',
    runsRequestGenerations: {day: 0, updatedDays: 0, run: 0, prompt: 0, output: 0},
    runsInFlight: {day: null, updatedDays: null, run: null, prompt: null, output: null},
    // The setup page that shows, or the one the runs or the hours were opened from.
    setupView: 'main',
    setupHidden: false,
    runsCache: {
      day: new Map(),
      run: new Map(),
      prompt: new Map(),
      output: new Map(),
    },
    runsFailuresOnly: false,
    runsGroupKey: '',
    runsGroupOpen: new Map(),
    runsGroupShown: new Map(),
    runsDayNav: null,
    runsFacet: '',
    runsFacetTitles: new Map(),
    runsFacetExplicit: false,
    // The last unfiltered run count for a day, {day, count}. The server
    // narrows the day payload to the picked facet, so a filtered render has no
    // way to count the day it is filtering (G2-B02).
    runsDayTotal: null,
    runsSelectedUseId: '',
    runsReturnUseId: '',
    runsDetail: null,
    // The day list on the page: the key it was read for, and its payload.
    runsDrawn: null,
    runsModalFocus: null,
    chatgpt: {
      screen: 'card',
      status: null,
      models: [],
      modelsLoading: false,
      selectedModel: '',
      attempt: null,
      pollToken: 0,
      pollTimer: null,
      pollInFlight: null,
      refreshGeneration: 0,
      notice: null,
      pendingNotice: null,
      damaged: false,
      liveStatus: 'pending_status',
      lastRefreshAt: 0,
      isSigningIn: false,
      isCancelling: false,
      isSigningOut: false,
      isSavingModel: false,
      activeLaunch: null,
    },
  };
  // The runs and the hours as the owner left them. The address has the day, the talent,
  // the run and the facet.
  const kept = ctx.place;
  if (kept) {
    state.runsLastHash = kept.lastRuns;
    state.runsFailuresOnly = kept.failuresOnly;
    state.runsGroupKey = kept.list;
    state.runsGroupOpen = new Map(kept.open);
    state.runsGroupShown = new Map(kept.shown);
  }
  ctx.keep({
    save: () => ({
      state: {
        lastRuns: state.runsLastHash,
        failuresOnly: state.runsFailuresOnly,
        list: state.runsGroupKey,
        open: [...state.runsGroupOpen],
        shown: [...state.runsGroupShown],
        range: pace?.range() || kept?.range,
      },
    }),
    blocks: unsavedSetup,
  });

  // Something typed or chosen in setup that isn't saved, so leaving asks first, also from
  // the runs or the hours. A key, a password and a sign-in address are never kept, and an
  // emptied field counts. What is on its way to the journal goes on without the page.
  const typed = new Set();
  ctx.on(document, 'input', (event) => { typed.add(event.target.id); });
  function unsavedSetup() {
    const saving = (id) => SolFocus.isBusy($(id));
    // Of a step the owner went on from, nothing is asked.
    const differs = (id, saved = '', asKept = (value) => value.trim()) => {
      const field = $(id);
      return typed.has(id) && !field.closest('section').hidden && field.value !== saved && asKept(field.value) !== saved;
    };
    const endpoint = userEndpointConfigured() ? (state.providers.local_override || {}) : {};
    const schedule = JSON.stringify(state.scheduleDraft) !== JSON.stringify(scheduleDraftFromPayload(state.schedule));
    return (state.scheduleDirty && schedule && !saving('localScheduleSave'))
      || (differs('byoKeyInput') && !saving('byoSaveKey'))
      || (differs('byoModelInput', preselectByoModel(selectedByoProvider(), state.providers)) && !saving('byoModelSave'))
      || (differs('chatgptRedirectUrl') && !saving('chatgptFinish'))
      || (!saving('localEndpointSave') && (differs('localEndpointCredential')
        || differs('localEndpointUrl', endpoint.endpoint_url || '', storedEndpointUrl(endpoint.endpoint_url))
        || differs('localEndpointModel', endpoint.served_model_id || '')));
  }

  let copy = {};
  const confidentialAudio = {known: true, busy: false, choice: false, epoch: 0, readSequence: 0};
  const CHATGPT_ATTEMPT_STORAGE_KEY = 'solstone.thinking.chatgptAttempt';
  const PRESSURE_DISMISS_STORAGE_KEY = 'solstone.thinking.dismissedPressure';
  let chatGptStartGateOwner = null;

  function releaseChatGptGate(owner) {
    if (chatGptStartGateOwner === owner) {
      chatGptStartGateOwner = null;
    }
  }

  function launchCurrent(launch) {
    return Boolean(launch && state.chatgpt.activeLaunch === launch && !launch.cancelled);
  }

  function closeChatGptPopup(launch) {
    const popup = launch?.popup;
    if (launch) launch.popup = null;
    try { if (popup && !popup.closed) popup.close(); } catch (_err) {}
  }

  // SIWC returns only to http://127.0.0.1:<port>/auth/callback, so a solstone app that can
  // catch the browser's return on the owner's computer is asked for exactly that.
  const CHATGPT_BROKER_PREFERENCES = Object.freeze([
    Object.freeze({ mode: 'loopback', host: '127.0.0.1', path: '/auth/callback', port: 0 }),
  ]);

  function chatGptBroker() {
    const broker = window.solstoneOAuthBroker;
    if (!broker || typeof broker.run !== 'function' || typeof broker.supportsNativeBroker !== 'function') {
      return null;
    }
    return broker.supportsNativeBroker() ? broker : null;
  }

  function cancelChatGptBroker() {
    const broker = window.solstoneOAuthBroker;
    if (broker && typeof broker.cancelActive === 'function') {
      Promise.resolve(broker.cancelActive()).catch(() => {});
    }
  }
  const confidentialTerminalPhases = new Set(['not_verified', 'repair_needed', 'early_access', 'journal_limit']);
  const installInFlightStates = new Set(['resolving', 'downloading', 'verifying', 'installing']);
  const installTerminalStates = new Set(['idle', 'installed', 'failed', 'unavailable']);
  const localServerUnhealthyReasons = new Set(['local_server_unhealthy', 'server_unhealthy']);
  const localSetupMissingReasons = new Set([
    'local_model_missing',
    'model_missing',
    'binary_missing',
    'runtime_missing',
    'artifact-not-ready',
    'manifest-missing',
    'manifest_missing',
    'manifest_pin_mismatch',
  ]);
  const pollIntervalMs = 1500;
  // The turn-on can wait 15 minutes, then 60 minutes after the portal says a
  // subscription is needed. The page waits a minute past that.
  const confidentialPollMaxMs = 76 * 60 * 1000;
  const views = new Set(['main', 'byo-setup', 'confidential-setup', 'local-setup', 'lane-switch', 'spare-computer']);
  // A day of ordinary processing is well over a thousand runs. Group them by
  // talent and page each group; a light day still renders in full.
  const thinkingRunsPageSize = 50;
  const thinkingRunsExpandAllBelow = 50;
  // Owner names for the talent ids whose own authored title is not one. These
  // win over the title: `entities:entity_observer` is titled "Entity Observer",
  // and "observer" is retired vocabulary, while "record" is a word the app
  // never aims at the owner's material — and talent prompts are not this app's
  // to edit. Everything else takes the talent's authored title from the day
  // payload (lowercased house style, see talentTitles); only a talent that
  // reports no title at all falls back to the humanized id, and the exact id
  // stays in the group's disclosure either way (X-04).
  const taskPhrases = {
    experiences_detect: window.JournalI18n.render('journal.window.thinking.runs.review.experiences'),
    experiences_detect_facet: window.JournalI18n.render('journal.window.thinking.runs.find.experiences'),
    'entities:entity_suggest': window.JournalI18n.render('journal.window.thinking.runs.suggest.facts'),
  };
  const talentLabels = {
    ...taskPhrases,
    morning_briefing: window.JournalI18n.render('journal.window.search.agent.morning.briefing'),
    'entities:detection': window.JournalI18n.render('journal.window.thinking.window.state.text.entity.detection'),
    'entities:entity_observer': window.JournalI18n.render('journal.window.thinking.window.state.text.entity.facts'),
    'entities:possible_names': window.JournalI18n.render('journal.window.thinking.window.state.text.possible.names'),
    screen: window.JournalI18n.render('journal.window.thinking.window.state.text.screen.descriptions'),
  };
  // Filled from each day payload's `talents` map; empty until one arrives.
  let talentTitles = {};
  const providerEnv = {
    anthropic: 'ANTHROPIC_API_KEY',
    google: 'GOOGLE_API_KEY',
    openai: 'OPENAI_API_KEY',
  };
  // X-03: the confidential lane is a provider like any other as far as a run
  // record is concerned, and with no entry here a confidential run rendered
  // its raw slug ("spp"). It is named the way the lane labels name it.
  const fallbackProviderLabels = {
    anthropic: 'Claude',
    google: 'Gemini',
    openai: 'GPT',
    local: window.JournalI18n.render('journal.window.thinking.provider.local'),
    spp: window.JournalI18n.render('journal.window.shared.date.format.lane.spp'),
  };
  let providerLabels = fallbackProviderLabels;
  // Mirrors stats' MODEL_LABELS (solstone-core-stats-web/assets/static/token-card.js):
  // a local model can self-report a raw wire id that reads fine in a log but
  // not as a fact on a table row. Keeping the same resolved name here means
  // the same runs read the same way in both apps (G2-43); the exact raw id
  // stays in this view's own "exact ids" disclosure, untouched by this.
  const LOCAL_MODEL_LABELS = {
    'local/qwen3.5-4b': window.JournalI18n.render('journal.window.thinking.window.explanation.qwen.b.local'),
  };
  const providerTerms = {
    anthropic: 'https://www.anthropic.com/legal/commercial-terms',
    google: 'https://ai.google.dev/gemini-api/terms',
    openai: 'https://openai.com/policies/services-agreement/',
  };
  const googleModelResolutionTargetsField = 'google_model_resolution_targets';

  function $(id) {
    if (markupRoot) return markupRoot.querySelector(`#${id}`);
    return document.getElementById(id);
  }

  // Every draw writes only what differs from what the page already shows, so
  // a poll whose answer changed nothing leaves the page as it is: no node is
  // replaced, and a screen reader doesn't read the focused control again.
  function writeText(el, text) {
    if (!el) return;
    const next = String(text || '');
    // Equal text over a link or other markup is still a change.
    const nodes = el.childNodes;
    const same = el.textContent === next && (!nodes
      || (nodes.length === 0 ? next === '' : nodes.length === 1 && nodes[0].nodeType === 3));
    if (!same) el.textContent = next;
  }

  function hasAttr(el, name) {
    return typeof el.hasAttribute === 'function' ? el.hasAttribute(name) : el.getAttribute?.(name) != null;
  }

  // An attribute set to its own value still counts as a change to the page.
  // A link's own properties are written as properties, as before.
  const LINK_PROPERTIES = new Set(['href', 'target', 'rel']);
  function writeAttr(el, name, value) {
    if (!el) return;
    if (value === null || value === undefined || value === false) {
      if (hasAttr(el, name)) el.removeAttribute(name);
      return;
    }
    const next = value === true ? '' : String(value);
    if (el.getAttribute?.(name) === next) return;
    if (LINK_PROPERTIES.has(name)) el[name] = next;
    else el.setAttribute(name, next);
  }

  function externalLink(el, href) {
    writeAttr(el, 'href', href);
    writeAttr(el, 'target', '_blank');
    writeAttr(el, 'rel', 'noopener noreferrer');
  }

  function writeHidden(el, hidden) {
    const held = heldByPress(el);
    if (held) {
      held.hidden = !!hidden;
      return;
    }
    if (el && el.hidden !== !!hidden) el.hidden = !!hidden;
  }

  function writeDisabled(el, disabled) {
    const held = heldByPress(el);
    if (held) {
      held.disabled = !!disabled;
      return;
    }
    if (el && el.disabled !== !!disabled) el.disabled = !!disabled;
  }

  // A part built from several values is built again only when they change,
  // or when something else has written into it since it was built.
  const drawnParts = new WeakMap();
  function drawPart(el, values, build) {
    if (!el) return;
    const key = JSON.stringify(values);
    const drawn = drawnParts.get(el);
    const nodes = Array.from(el.childNodes || el.children || []);
    if (drawn && drawn.key === key && drawn.nodes.length === nodes.length
      && drawn.nodes.every((node, i) => node === nodes[i])) return;
    build();
    drawnParts.set(el, {key, nodes: Array.from(el.childNodes || el.children || [])});
  }

  // ---- focus that stays where the owner is
  //
  // Thinking draws by showing, hiding and turning off its own controls, so a
  // press or a poll can take away the control that has focus. Each draw notes
  // the focused control first, and if the draw took it away, focus goes to the
  // first of: where the press that was out says, the nearest control left in
  // the same part of the page, and that part's heading. Focus anywhere else,
  // or nowhere, is left alone.

  let drawDepth = 0;
  const presses = [];
  const FOCUS_CONTROLS = 'button, a[href], input, select, textarea, summary';

  function heldByPress(el) {
    return el ? presses.find((entry) => entry.busy && entry.control === el) : undefined;
  }

  function partOf(el) {
    return el?.closest?.('[data-view], [data-thinking-section]') || null;
  }

  function shownView() {
    return Array.from(markup().querySelectorAll('#providers [data-view]')).find((view) => !view.hidden)?.dataset.view || 'main';
  }

  function partHeading(view) {
    return $({
      main: 'thinkingHeading',
      'local-setup': 'localSetupHeading',
      'confidential-setup': 'confidentialSetupHeading',
      'byo-setup': 'byoSetupTitle',
      'lane-switch': 'switchHeading',
      'spare-computer': 'spareComputerHeading',
    }[view] || 'thinkingHeading');
  }

  // Back on the lanes from a setup, the lane's own control is where the owner was.
  function laneControl(lane) {
    return lane ? $(`${lane}LaneStatus`) : null;
  }

  function laneOfView(view) {
    if (view === 'lane-switch') return state.pendingSwitchTarget || '';
    return {'local-setup': 'local', 'confidential-setup': 'confidential', 'byo-setup': 'byo'}[view] || '';
  }

  // The control's own row first (next, then previous), then the rest of the part.
  function nearestControls(part, from) {
    const near = (root) => {
      const all = Array.from(root.querySelectorAll(FOCUS_CONTROLS))
        .filter((el) => el.getAttribute('tabindex') !== '-1' && el.type !== 'hidden');
      const at = all.indexOf(from);
      return at < 0 ? all : [...all.slice(at + 1), ...all.slice(0, at).reverse()];
    };
    const row = from?.parentElement && from.parentElement !== part ? near(from.parentElement) : [];
    return [...row, ...near(part)];
  }

  function focusTargets(held, finished) {
    const targets = [];
    const part = partOf(held);
    const own = [finished, ...presses].find((entry) => entry
      && (entry.control === held || (part && partOf(entry.control) === part)));
    if (own?.landing) targets.push(...own.landing());
    if (part && SolFocus.isShown(part)) {
      targets.push(...nearestControls(part, held));
    } else if (part) {
      targets.push(laneControl(laneOfView(part.dataset.view)));
    }
    targets.push(partHeading(shownView()), $('thinkingHeading'));
    return targets.filter(Boolean);
  }

  function settleFocus(held, finished) {
    if (!held || ctx.disposed) return;
    if (SolFocus.isShown(held) && !held.disabled) return;
    // A browser can still report a control it has just turned off as focused.
    if (document.activeElement === held) held.blur?.();
    // Focus the owner has since moved to something still shown is left there.
    SolFocus.refocus(document, true, focusTargets(held, finished));
  }

  // Every draw goes through here; only the outermost one settles focus.
  function drawn(draw, finished = null) {
    if (drawDepth > 0) return draw();
    const active = document.activeElement;
    const held = active && active !== document.body && viewRoot?.contains(active) ? active : null;
    drawDepth += 1;
    try {
      return draw();
    } finally {
      drawDepth -= 1;
      settleFocus(held, finished);
    }
  }

  // A press whose write is out keeps its control: busy, still drawn, and deaf
  // to a second press, never `disabled`. A draw that would hide or turn it off
  // meanwhile is kept for the end, so focus moves once, when the press has
  // finished: to `landing()` if the control has gone, as each press says.
  async function pressing(control, landing, work, {busy = true, hideOnSuccess = null} = {}) {
    if (!control || SolFocus.isBusy(control) || ctx.disposed) return undefined;
    const entry = {control, landing, busy, hidden: null, disabled: null, left: false};
    presses.push(entry);
    if (busy) SolFocus.setBusy(control, true);
    let succeeded = false;
    try {
      const result = await whileUnderway(work);
      succeeded = true;
      return result;
    } finally {
      if (!entry.left) presses.splice(presses.indexOf(entry), 1);
      // Once thinking has gone, its markup is out of the page: touch nothing.
      if (!ctx.disposed && !entry.left) {
        drawn(() => {
          if (busy) SolFocus.setBusy(control, false);
          if (succeeded && hideOnSuccess) setHidden(hideOnSuccess, true);
          if (entry.hidden !== null) writeHidden(control, entry.hidden);
          if (entry.disabled !== null) writeDisabled(control, entry.disabled);
        }, entry);
      }
    }
  }

  // Every provider's step has these same controls, so a press made on one
  // doesn't keep them busy on the next, and its end leaves them alone.
  function leaveByoPresses() {
    ['byoSaveKey', 'byoClearKeyConfirmBtn', 'byoModelSave', 'byoCheckAgain'].forEach((id) => {
      const at = presses.findIndex((entry) => entry.control === $(id));
      if (at < 0) return;
      presses.splice(at, 1)[0].left = true;
      SolFocus.setBusy($(id), false);
    });
  }

  function setText(id, message) {
    writeText($(id), message);
  }

  function writeMessage(el, message, tone = '') {
    if (!el) return;
    writeText(el, message);
    if (tone) {
      if (el.getAttribute?.('data-tone') !== tone || el.dataset?.tone !== tone) el.dataset.tone = tone;
    } else if (hasAttr(el, 'data-tone') || el.dataset?.tone !== undefined) {
      el.removeAttribute('data-tone');
    }
  }

  function setMessage(id, message, tone = '') {
    writeMessage($(id), message, tone);
  }

  function showLocalSetupError(message, tone = 'error') {
    state.localSetupError = message || '';
    state.localSetupTone = state.localSetupError ? tone : '';
    setMessage('localSetupMessage', state.localSetupError, state.localSetupTone);
  }

  // Kept until the next press or page, so a poll's draw doesn't take it away.
  function showConfidentialError(message) {
    state.confidentialError = message || '';
    setMessage('confidentialLaneOperation', state.confidentialError, state.confidentialError ? 'error' : '');
  }

  function clearLocalSetupError() {
    state.localSetupError = '';
    state.localSetupTone = '';
  }

  // What local setup says when a request is turned down or its state can't be
  // read. The server's reason is engineering text ("installer admission timed
  // out"); apiJson has already put it, with the status and request id, in the
  // diagnostic console. "check again" is the page's own button: it re-reads the
  // true state, so a refusal that won't clear on its own doesn't loop the owner.
  const localSetupRefusals = {
    check: window.JournalI18n.render('journal.window.thinking.window.explanation.couldn.t.check.local.setup.check'),
    start: window.JournalI18n.render('journal.window.thinking.window.explanation.local.setup.didn.t.start.check'),
    busy: window.JournalI18n.render('journal.window.thinking.window.explanation.local.setup.is.already.running.check'),
    cancel: window.JournalI18n.render('journal.window.thinking.window.explanation.local.setup.couldn.t.be.cancelled'),
    // Turning local on and clearing a URL are also asked from views with no
    // "check again", and pressing the same button again is harmless.
    activate: window.JournalI18n.render('journal.window.thinking.window.explanation.local.thinking.couldn.t.be.turned'),
    clear: window.JournalI18n.render('journal.window.thinking.window.explanation.your.own.endpoint.couldn.t.be'),
  };

  // A refused request, rethrown in owner words. The setup redirect passes
  // through untouched: it is already taking the page to /init.
  function localSetupRefusal(err, kind) {
    if (err?.cause === 'setup_required') return err;
    // Turning local on or clearing a URL can be refused for a state the owner
    // has to change first ("turn off confidential processing first, …"). That
    // answer is written for the owner and says what to do, so it stays.
    // A computer that can't run local thinking is told so; checking again won't help.
    const says = ((kind === 'activate' || kind === 'clear')
      && err?.reasonCode === 'invalid_operation_for_state' && err?.message)
      || (err?.reasonCode === 'host_ineligible' && err?.message)
      // The change landed; saying it didn't would be false.
      || (err?.reasonCode === 'settings_saved_unlogged' && err?.message)
      // Whether it landed isn't known, so nothing says that it didn't.
      || (err?.unsettled && kind !== 'busy' && err?.message);
    const refusal = new Error(says || localSetupRefusals[kind]);
    // Setup already running is not a failure, so it doesn't read as one.
    refusal.localSetupTone = kind === 'busy' ? '' : 'error';
    return refusal;
  }

  // Every failure that reaches the local-setup line comes through here, so the
  // owner reads only words written for them, never a server's or browser's.
  function showLocalSetupFailure(err) {
    if (err?.cause === 'setup_required') return;
    if (typeof err?.localSetupTone === 'string') {
      showLocalSetupError(err.message, err.localSetupTone);
      return;
    }
    // A server answer is already in the console; a failed fetch or a page fault isn't.
    if (err?.status === undefined) {
      window.logError?.(typeof err?.cause === 'object' && err.cause ? err.cause : err, { context: 'thinking-local-setup' });
    }
    showLocalSetupError(localSetupRefusals.check);
  }

  // A poll that got no answer goes on, and the line says it couldn't check
  // unless it is saying something else. The next answer takes that back.
  function localPollMissed(err) {
    if (!state.localSetupError) showLocalSetupFailure(err);
  }

  function localPollAnswered() {
    if (state.localSetupError === localSetupRefusals.check) clearLocalSetupError();
  }

  function localCapabilityBlocked() {
    return state.localCapability?.overall === 'blocked';
  }

  function localCapabilityRefusedUnknown() {
    return state.localCapability?.overall === 'unknown'
      && state.localCapability?.local_admitted !== true;
  }

  function setElementData(el, key, attr, value) {
    if (!el) return;
    if (typeof el.getAttribute === 'function' && el.getAttribute(attr) === String(value)
      && (!el.dataset || el.dataset[key] === String(value))) return;
    if (el.dataset) el.dataset[key] = value;
    if (typeof el.setAttribute === 'function') el.setAttribute(attr, value);
  }

  function removeElementData(el, key, attr) {
    if (!el) return;
    if (el.dataset) delete el.dataset[key];
    if (typeof el.removeAttribute === 'function') el.removeAttribute(attr);
  }

  function setLocalReason(el, text) {
    if (!el) return;
    writeText(el, text);
    setElementData(el, 'localReason', 'data-local-reason', '');
    // classList.remove writes the attribute even when neither class is there.
    ['error', 'error-message'].forEach((name) => el.classList?.toggle(name, false));
  }

  function clearLocalReason(el) {
    if (!el) return;
    removeElementData(el, 'localReason', 'data-local-reason');
  }

  function setLink(id, url, text) {
    const el = $(id);
    if (!el) return;
    writeHidden(el, !url);
    writeAttr(el, 'href', url || '');
    writeText(el, url ? text : '');
  }

  function setHidden(id, hidden) {
    writeHidden($(id), hidden);
  }

  function setButtonState(id, visible, disabled) {
    const button = $(id);
    if (!button) return;
    writeHidden(button, !visible);
    writeDisabled(button, disabled);
  }

  function setButtonText(id, text) {
    writeText($(id), text);
  }

  function installIsInFlight(status) {
    return installInFlightStates.has(status?.install_state || '');
  }

  function installIsTerminal(status) {
    return installTerminalStates.has(status?.install_state || '');
  }

  function formatInstallBytes(received, total) {
    if (received === null || received === undefined || total === null || total === undefined) return '';
    const gb = 1e9;
    return window.JournalI18n.render('journal.window.thinking.local.download.quantity', [
      ['received', window.JournalI18n.decimal(Number(received) / gb, 1)],
      ['total', window.JournalI18n.decimal(Number(total) / gb, 1)],
    ]);
  }

  // Whether the journal took a start: setup is running, or its revision has
  // moved on since. With nothing known from before, only running shows it.
  function localSetupTaken(latest, previous) {
    if (installIsInFlight(latest)) return true;
    return Boolean(previous) && Number.isInteger(latest?.revision)
      && latest.revision > (Number.isInteger(previous.revision) ? previous.revision : 0);
  }

  function installCopyForStatus(status, text) {
    const phase = status?.install_state || '';
    const phaseLabel = text?.phases?.[phase] || phase;
    if (installInFlightStates.has(phase)) {
      const bytesLine = formatInstallBytes(status.progress_bytes_received, status.progress_bytes_total);
      return {
        pill: text?.pill_inflight || '',
        title: window.JournalI18n.render('journal.window.thinking.section.heading.local'),
        sub: phaseLabel,
        message: bytesLine || phaseLabel,
        notice: text?.notice_inflight || '',
        activate: false,
        bootstrap: false,
        bootstrapLabel: text?.install || '',
        // A cancel names the attempt it stops.
        cancel: Boolean(status.attempt_id),
        cancelLabel: text?.cancel || window.JournalI18n.render('journal.window.thinking.button.label.cancel'),
        tone: '',
      };
    }
    if (phase === 'failed') {
      const code = typeof status?.error_code === 'string' ? status.error_code.replace(/_/g, '-') : '';
      const stopped = code === 'install-cancelled' || code === 'install-interrupted'
        || status.install_error === 'install_cancelled' || status.install_error === 'install_interrupted';
      if (stopped) {
        const isCancelled = code === 'install-cancelled' || status.install_error === 'install_cancelled';
        const verdict = isCancelled ? text?.cancelled_verdict : text?.interrupted_verdict;
        return {
          pill: verdict || '',
          title: window.JournalI18n.render('journal.window.thinking.section.heading.local'),
          sub: verdict || '',
          message: '',
          notice: text?.stopped_reason || '',
          activate: false,
          bootstrap: true,
          bootstrapLabel: text?.retry || '',
          cancel: false,
          tone: 'bad',
        };
      }
      let classKey = 'unidentified_failed';
      if (code === 'sha256-mismatch' || code === 'download-digest-mismatch' || code === 'download-size-mismatch') {
        classKey = 'integrity_failed';
      } else if (code.startsWith('download-') || code === 'fetch-mint-failed' || code === 'model-download-failed') {
        classKey = 'download_failed';
      } else if (code === 'package-unavailable') {
        classKey = 'package_failed';
      } else if (code === 'package-invalid') {
        classKey = 'package_invalid';
      } else if (code === 'unsupported-platform' || code === 'unsupported-model') {
        classKey = 'unsupported_failed';
      } else if (code === 'disk-space-insufficient') {
        classKey = 'disk_failed';
      } else if (code === 'memory-insufficient') {
        classKey = 'memory_failed';
      } else if (code === 'gpu-memory-insufficient') {
        classKey = 'gpu_memory_insufficient';
      } else if (code === 'gpu-memory-unknown' || code === 'gpu-probe-failed') {
        classKey = 'gpu_memory_unknown';
      } else if (code === 'gpu-unavailable') {
        classKey = 'gpu_unavailable';
      }
      return {
        pill: text?.pill_failed || '',
        title: window.JournalI18n.render('journal.window.thinking.section.heading.local'),
        sub: text?.failed_verdict || '',
        message: '',
        notice: text?.[classKey] || text?.failed_reason || '',
        activate: false,
        bootstrap: true,
        bootstrapLabel: text?.retry || '',
        cancel: false,
        tone: 'bad',
      };
    }
    return null;
  }

  function localRuntimeCopy(runtime, active, text) {
    if (!runtime) return null;
    const states = text?.states || {};
    const view = (key, options = {}) => {
      const value = states[key] || {};
      return {
        pill: value.pill || '',
        title: window.JournalI18n.render('journal.window.thinking.section.heading.local'),
        sub: value.verdict || '',
        message: '',
        notice: value.reason || '',
        activate: false,
        bootstrap: false,
        retryRuntime: !!options.retryRuntime,
        retryRuntimeLabel: text?.retry || '',
        tone: options.tone || '',
        reason: options.reason || '',
      };
    };

    if (runtime.status === 'corrupt' || runtime.phase === 'state-corrupt') {
      return view('corrupt', {tone: 'bad'});
    }
    if (active && runtime.phase === 'ready-proof-unavailable') {
      return view('ready_proof_unavailable');
    }
    if (runtime.status === 'unavailable' || runtime.phase === 'state-unavailable') {
      return view('unavailable', {tone: 'bad'});
    }
    if (runtime.status === 'stale' || runtime.phase === 'state-stale') {
      return view('stale', {tone: 'bad'});
    }
    if (!active) {
      return runtime.phase === 'cleanup-failed'
        ? view('cleanup_failed', {tone: 'bad'})
        : null;
    }

    // A retry was asked for and the supervisor hasn't taken it yet. The journal
    // stops asking for reads when nothing takes it, and then the failure stands.
    if (runtime.phase === 'failed' && runtime.retry_pending === true && runtime.poll === true) {
      return view('retrying');
    }

    if (runtime.reason_code === 'gpu-allocation-failed') {
      return view('gpu_allocation_failed', {
        retryRuntime: runtime.can_retry === true,
        tone: 'bad',
      });
    }

    if (runtime.phase === 'ready') return view('ready');
    if (runtime.status === 'standby' || (runtime.phase === 'not-desired' && ['deferred-window-closed', 'paused-on-battery', 'idle-unloaded'].includes(runtime.reason_code))) {
      let prefix = 'journal.window.thinking.local.standby.idle';
      if (runtime.reason_code === 'deferred-window-closed') {
        prefix = state.schedule?.status?.no_active_condition === true
          ? 'journal.window.thinking.local.standby.paused'
          : 'journal.window.thinking.local.standby.deferred';
      } else if (runtime.reason_code === 'paused-on-battery') {
        prefix = 'journal.window.thinking.local.standby.battery';
      }
      return {
        pill: window.JournalI18n.render(`${prefix}.pill`),
        title: window.JournalI18n.render('journal.window.thinking.section.heading.local'),
        sub: window.JournalI18n.render(`${prefix}.verdict`),
        message: '',
        notice: window.JournalI18n.render(`${prefix}.reason`),
        activate: false,
        bootstrap: false,
        retryRuntime: false,
        retryRuntimeLabel: '',
        tone: '',
      };
    }
    if (runtime.phase === 'starting' || runtime.phase === 'warming') {
      return view('starting');
    }
    if (runtime.phase === 'backoff') return view('recovering');
    if (runtime.phase === 'retry-requested') return view('retrying');
    if (runtime.phase === 'host-blocked') {
      if (runtime.reason_code === 'package-unavailable' || runtime.reason_code === 'package-invalid') {
        const key = runtime.reason_code === 'package-invalid' ? 'package_invalid' : 'package_failed';
        return {...view('failed', {tone: 'bad'}), notice: copy.local_install?.[key] || states.failed?.reason || ''};
      }
      if (runtime.reason_code === 'platform-unsupported' || runtime.reason_code === 'gpu-unavailable') {
        return view('unsupported', {tone: 'bad'});
      }
      if (runtime.reason_code === 'gpu-memory-insufficient') {
        return view('gpu_memory_insufficient', {tone: 'bad'});
      }
      if (runtime.reason_code === 'gpu-probe-failed') {
        return view('gpu_probe_failed', {tone: 'bad', reason: 'gpu_probe_failed'});
      }
      return view('waiting');
    }
    if (runtime.phase === 'failed') {
      return view('failed', {
        retryRuntime: runtime.can_retry === true,
        tone: 'bad',
      });
    }
    if (runtime.phase === 'stop-deferred' || runtime.phase === 'stopping') {
      return view('changing');
    }
    if (runtime.phase === 'cleanup-failed') {
      return view('cleanup_failed', {tone: 'bad'});
    }
    if (runtime.phase === 'artifact-not-ready') return null;
    // Disposition: a stopped runtime carries no diagnosis of its own; defer to the
    // readiness chain, which knows whether local is blocked and why.
    if (runtime.phase === 'stopped') return null;
    return view('checking');
  }

  // A poll's read. One that got no answer says nothing about what is running,
  // so the poll goes on: it answers undefined, which no journal answer is.
  async function pollRead(fetchStatus, onMissed) {
    try {
      return await fetchStatus();
    } catch (err) {
      if (!err?.missed) throw err;
      onMissed(err);
      return undefined;
    }
  }

  async function pollLocalInstallUntilTerminal({
    fetchStatus,
    sleepFn,
    applyStatus,
    isCurrent,
    intervalMs,
    initialStatus = null,
    onMissed = () => {},
  }) {
    if (installTerminalStates.has(initialStatus?.install_state || '')) return initialStatus;
    if (installInFlightStates.has(initialStatus?.install_state || '')) {
      if (!isCurrent()) return null;
      await sleepFn(intervalMs);
    }
    while (isCurrent()) {
      const status = await pollRead(fetchStatus, onMissed);
      if (status !== undefined) {
        applyStatus(status);
        if (installTerminalStates.has(status?.install_state || '')) return status;
      }
      await sleepFn(intervalMs);
    }
    return null;
  }

  async function pollLocalRuntimeUntilStable({
    fetchStatus,
    sleepFn,
    applyStatus,
    isCurrent,
    intervalMs,
    initialStatus = null,
    onMissed = () => {},
  }) {
    let status = initialStatus;
    while (isCurrent() && status?.poll === true) {
      await sleepFn(intervalMs);
      if (!isCurrent()) return null;
      const next = await pollRead(fetchStatus, onMissed);
      if (next === undefined) continue;
      status = next;
      applyStatus(status);
    }
    return status;
  }

  function handleInstallPollError({
    generation,
    currentGeneration,
    clearInstallStatus: _clearInstallStatus,
    stopPoll,
    showError,
    error,
  }) {
    if (generation !== currentGeneration()) return false;
    stopPoll();
    showError(error?.message || '');
    return true;
  }

  function confidentialOperationIsTerminal(operation) {
    return !operation || confidentialTerminalPhases.has(operation.phase || '');
  }

  function confidentialEnableNeedsRecheck(activeLane) {
    return activeLane?.confidential_enabled === true
      && activeLane?.confidential_provenance_configured === true
      // The successful operation can expire while the consent browser is open.
      && (!activeLane.confidential_operation || activeLane.confidential_operation.phase === 'not_verified');
  }

  function confidentialOperationRender(operation, text) {
    const phase = operation?.phase || '';
    const states = text?.operation_states || {};
    if (phase === 'starting' || phase === 'waiting') {
      return {message: states[phase] || '', tone: ''};
    }
    if (phase === 'subscribing') return {message: states.subscribing || '', tone: ''};
    if (phase === 'journal_limit') return {message: states.journal_limit || '', tone: ''};
    if (phase === 'early_access') {
      return {message: states.early_access || '', tone: ''};
    }
    if (phase === 'not_verified') {
      return {message: '', tone: ''};
    }
    if (phase === 'repair_needed') {
      return {message: operation?.guidance || states.repair_needed || '', tone: 'error'};
    }
    return {message: operation?.guidance || '', tone: ''};
  }

  function confidentialSetupMetaLine(attestation, lastCheckedLabel = '') {
    const stateName = attestation?.state || '';
    const blocked = stateName === 'failed' || stateName === 'stale' || stateName === 'unreachable';
    if (!blocked || !lastCheckedLabel) return '';
    return window.JournalI18n.render('journal.window.thinking.runs.confirmation.time', [['confirmation_time', String(lastCheckedLabel)]]);
  }

  function confidentialNoticeLine(operation, text) {
    const message =
      (operation?.phase || '') === 'early_access' ? text?.operation_states?.early_access || '' : '';
    return {text: message, hidden: !message};
  }

  function confidentialSetupOperationLines(operation, text, attestationMessage = '') {
    const rendered = confidentialOperationRender(operation, text);
    const notice = confidentialNoticeLine(operation, text);
    if (!notice.hidden) {
      return {state: attestationMessage, operation: '', operationTone: '', notice};
    }
    // The operation line beside the button carries this; the status card doesn't repeat it.
    return {
      state: attestationMessage,
      operation: rendered.message || '',
      operationTone: rendered.tone,
      notice,
    };
  }

  // A journal that can't run the hardware check never offers confidential
  // processing: the page says so where turning it on would be, and a lane
  // turned on before can still be turned off.
  function confidentialOffered(attestation) {
    return (attestation?.state || 'off') !== 'not_on_platform';
  }

  function confidentialAudioSetting(activeLane) {
    return activeLane?.confidential_audio !== false;
  }

  function confidentialEgressLine(activeLane, beats) {
    return confidentialAudioSetting(activeLane)
      ? beats?.egress_audio_on || ''
      : beats?.egress_audio_off || '';
  }

  function confidentialAudioRender(activeLane, attestation, text) {
    const on = confidentialAudioSetting(activeLane);
    const audio = text?.audio || {};
    return {
      hidden: !confidentialOffered(attestation) || (attestation?.state || 'off') === 'off',
      on,
      label: audio.label || '',
      description: on ? audio.on || '' : audio.off || '',
      note: audio.note || '',
    };
  }

  function confidentialAudioDeferralLine(activeLane, attestation, text) {
    const stateName = attestation?.state || 'off';
    if (!confidentialAudioSetting(activeLane)) return '';
    // A pass that only ran out refused nothing: the next request checks the
    // service itself, so nothing is known to be waiting.
    if (attestation?.reason === 'brain_record_stale') return '';
    if (
      stateName !== 'verifying' &&
      stateName !== 'failed' &&
      stateName !== 'stale' &&
      stateName !== 'unreachable'
    ) {
      return '';
    }
    return text?.audio?.deferral || '';
  }

  function confidentialAttestationRender(attestation, text, checkedLabel = '') {
    const stateName = attestation?.state || 'off';
    const states = text?.attestation_states || {};
    if (stateName === 'verified') {
      return {
        pill: window.JournalI18n.render('journal.window.thinking.copy.active'),
        tone: 'hot',
        message: window.JournalI18n.render('journal.window.thinking.confidential.attestation.checked', [['checked_at', String(checkedLabel)]]),
        recheck: false,
      };
    }
    if (stateName === 'inactive') {
      return {
        pill: window.JournalI18n.render('journal.window.thinking.copy.available'),
        tone: '',
        message: states.inactive || '',
        recheck: false,
      };
    }
    if (stateName === 'failed' || stateName === 'stale' || stateName === 'unreachable') {
      return {
        pill: stateName === 'unreachable' ? window.JournalI18n.render('journal.window.thinking.confidential.status.unreachable') : window.JournalI18n.render('journal.window.thinking.window.state.text.not.ready'),
        tone: 'bad',
        message: states[stateName] || '',
        recheck: state.providers?.brain?.identity?.lane === 'spp',
      };
    }
    if (stateName === 'verifying') {
      return {
        pill: window.JournalI18n.render('journal.window.thinking.copy.checking'),
        tone: '',
        message: states.verifying || '',
        recheck: false,
      };
    }
    if (stateName === 'not_on_platform') {
      return {
        pill: window.JournalI18n.render('journal.window.thinking.window.state.text.not.yet'),
        tone: '',
        message: states.not_on_platform || '',
        recheck: false,
      };
    }
    return {
      pill: window.JournalI18n.render('journal.window.thinking.status.off'),
      tone: '',
      message: '',
      recheck: false,
    };
  }

  function clearConfidentialInProgressOperation(activeLane) {
    const operation = activeLane?.confidential_operation;
    if (!operation || confidentialOperationIsTerminal(operation)) return false;
    activeLane.confidential_operation = null;
    return true;
  }

  function confidentialGlanceForAttestation(attestation, text, checkedLabel = '') {
    const glance = text?.glance || {};
    const stateName = attestation?.state || 'off';
    if (stateName === 'off') {
      return {label: '', value: '', detail: ''};
    }
    if (stateName === 'verified') {
      const row = glance.confidential_verified || {};
      return {
        label: row.label || glance.lane_label || '',
        value: row.value || '',
        detail: window.JournalI18n.render('journal.window.thinking.confidential.attestation.checked', [['checked_at', String(checkedLabel)]]),
      };
    }
    if (stateName === 'inactive') {
      const row = glance.confidential_available || {};
      return {
        label: row.label || '',
        value: row.value || '',
        detail: row.detail || '',
      };
    }
    if (stateName === 'verifying') {
      const row = glance.confidential_checking || {};
      return {
        label: row.label || '',
        value: row.value || '',
        detail: row.detail || '',
      };
    }
    const row = glance.confidential_blocked || {};
    const message = confidentialAttestationRender(attestation, text?.confidential, checkedLabel).message;
    return {
      label: row.label || '',
      value: row.value || '',
      detail: message,
    };
  }

  async function pollConfidentialUntilTerminal({
    fetchStatus,
    sleepFn,
    applyStatus,
    isCurrent,
    intervalMs,
    maxElapsedMs,
    initialStatus = null,
    nowFn = Date.now,
    onMissed = () => {},
  }) {
    const started = nowFn();
    if (initialStatus) {
      applyStatus(initialStatus);
      if (confidentialOperationIsTerminal(initialStatus.active_lane?.confidential_operation)) return initialStatus;
    }
    while (isCurrent()) {
      // Out of time: leave whatever the journal last said on screen rather than
      // clearing it, so the owner still sees how the turn-on ended.
      const last = nowFn() - started >= maxElapsedMs;
      const status = await pollRead(fetchStatus, onMissed);
      if (status !== undefined) {
        applyStatus(status);
        if (last || confidentialOperationIsTerminal(status?.active_lane?.confidential_operation)) return status;
      }
      await sleepFn(intervalMs);
    }
    return null;
  }

  function handleConfidentialPollError({
    generation,
    currentGeneration,
    clearOperation,
    stopPoll,
    showError,
    error,
  }) {
    if (generation !== currentGeneration()) return false;
    clearOperation();
    stopPoll();
    showError(error?.message || '');
    return true;
  }

  function countArgs(name, value, display = String(value)) {
    return [[name + '_quantity', window.JournalI18n.cardinalQuantity(value)], [name + '_count', display]];
  }

  // Only a pasted key or its model lands here. ChatGPT sign-in has its own notices.
  function byoFailureCopy(reasonCode, providerName, modelName = null) {
    const reasonCodes = {
      provider_key_invalid: 'rejected',
      provider_quota_exceeded: 'quota',
      network_unreachable: 'network',
      brain_refresh_timeout: 'network',
    };
    const reason = Object.hasOwn(reasonCodes, reasonCode) ? reasonCodes[reasonCode] : 'other';
    const args = [['provider_name', providerName], ['reason', reason]];
    if (modelName === null) {
      return window.JournalI18n.render('journal.window.thinking.keys.failed.by.reason.v2', args);
    }
    if (reasonCode === 'model_not_found') {
      return window.JournalI18n.render('journal.window.thinking.keys.model.absent', [
        ['provider_name', providerName], ['model_name', modelName]
      ]);
    }
    return window.JournalI18n.render('journal.window.thinking.keys.model.failed.by.reason.v2', [
      ...args, ['model_name', modelName]
    ]);
  }

  function byoModelStepAllowed(provider, validation) {
    return validation?.valid === true;
  }

  function byoEntryMode(provider, validation) {
    if (provider === 'local') return 'endpoint';
    if (provider === 'chatgpt') return 'chatgpt';
    if (byoModelStepAllowed(provider, validation)) return 'model';
    return 'paste';
  }

  function byoKeyInputEmpty(value) {
    return String(value || '').trim() === '';
  }

  // The owner brings the model id with their key; there is no built-in catalog
  // to fall back to, because provider catalogs change faster than releases.
  function preselectByoModel(provider, providersPayload) {
    const remembered = String(providersPayload?.byo_models?.[provider] || '').trim();
    if (remembered) return remembered;
    const active = providersPayload?.active || {};
    const activeModel = String(active.model || '').trim();
    return active.provider === provider ? activeModel : '';
  }

  async function runByoKeyCheckFlow({
    apiFn,
    saveFn,
    stillHere,
    applyKeys,
    provider,
    providerName,
    envVar,
    value,
    text,
    providersPayload,
    setMode,
    selectModel,
    resetDraft,
    renderFn,
    showStatus,
  }) {
    if (byoKeyInputEmpty(value)) {
      showStatus(text?.key_hint || '', '');
      return {status: 'empty'};
    }
    showStatus(window.JournalI18n.render('journal.window.thinking.keys.checking.provider', [['provider_name', String(providerName)]]), '');
    const check = await apiFn('api/keys/check', {
      method: 'POST',
      body: JSON.stringify({env_var: envVar, value}),
    });
    if (check?.valid !== true) {
      const failure = byoFailureCopy(check?.reason_code, providerName);
      if (!stillHere()) return {status: 'moved', failure};
      resetDraft();
      setMode('paste');
      renderFn();
      showStatus(failure, 'error');
      // The provider can also have been out of reach, which says nothing about
      // the key: then it stays, to be tried again.
      return {status: 'invalid', validation: check, done: check?.reason_code === 'provider_key_invalid'};
    }
    const result = await saveFn();
    if (!result) return {status: 'empty'};
    await applyKeys(result);
    const validation = result?.key_validation?.[provider] || result?.validation || {};
    if (!stillHere()) {
      renderFn();
      return {status: 'moved', validation, failure: validation.valid === true ? '' : byoFailureCopy(validation.reason_code, providerName)};
    }
    if (validation.valid !== true) {
      resetDraft();
      setMode('paste');
      renderFn();
      showStatus(byoFailureCopy(validation.reason_code, providerName), 'error');
      return {status: 'invalid', validation, done: true};
    }
    resetDraft();
    if (byoModelStepAllowed(provider, validation)) {
      selectModel(preselectByoModel(provider, providersPayload));
      setMode('model');
      renderFn();
      return {status: 'model', validation, done: true};
    }
    setMode('paste');
    renderFn();
    return {status: 'checked', validation, done: true};
  }

  async function runByoModelSaveFlow({
    apiFn,
    saveFn,
    applyProviders,
    onChecking,
    onProbeFailed,
    onRestored,
    onSaveFailed,
    provider,
    model,
    googleModelResolutionTargets = [],
    renderFn,
  }) {
    const checkingMessage = window.JournalI18n.render('journal.window.thinking.keys.model.checking', [['model_name', String(model)]]);
    onChecking(checkingMessage);
    const probe = await apiFn('api/validate-model', {
      method: 'POST',
      body: JSON.stringify({provider, model}),
    });
    if (probe?.valid !== true) {
      const handled = onProbeFailed(probe);
      if (handled === 'key_rejected') return {status: 'key_rejected', probe};
      return {status: 'probe_failed', probe};
    }
    try {
      const body = {lane: 'byo', provider, model};
      if (Array.isArray(googleModelResolutionTargets) && googleModelResolutionTargets.length > 0) {
        body[googleModelResolutionTargetsField] = googleModelResolutionTargets;
      }
      const providers = await saveFn(body);
      if (!providers) return {status: 'dropped'};
      applyProviders(providers);
      if (providers?.active_lane?.lane === 'confidential') {
        const restoredMessage = window.JournalI18n.render('journal.window.thinking.keys.model.restored', [['model_name', String(model)]]);
        onRestored(restoredMessage);
        return {status: 'restored', providers};
      }
      renderFn();
      return {status: 'saved', providers};
    } catch (err) {
      onSaveFailed(err);
      return {status: 'save_failed', error: err};
    }
  }

  function laneCopy(id) {
    return (copy.lanes || []).find((lane) => lane.id === id) || {};
  }

  function laneDisplayLabel(lane) {
    if (lane.id === 'byo') return lane.label || window.JournalI18n.render('journal.window.thinking.lane.label.byo.short');
    return (lane.label || lane.id || '').toLowerCase();
  }

  function activeLaneLabel(kind) {
    return copy.active_lane_labels?.[kind] || kind || '';
  }

  function applyCopy(payload) {
    copy = payload || {};
    providerLabels = copy.provider_labels || fallbackProviderLabels;
    setText('thinkingHeading', copy.heading || window.JournalI18n.render('journal.window.thinking.copy.thinking'));
  }

  function renderInitialLoading() {
    const loading = $('thinking-loading');
    if (!loading) return;
    loading.innerHTML = window.SurfaceState.loading({ text: window.JournalI18n.render('journal.window.thinking.text.loading.thinking.settings') });
    loading.style.display = '';
    const app = $('thinkingApp');
    if (app) app.hidden = true;
  }

  function revealThinkingApp() {
    const loading = $('thinking-loading');
    if (loading) loading.style.display = 'none';
    const app = $('thinkingApp');
    if (app) app.hidden = false;
  }

  function renderInitialError(err) {
    window.logError?.(err, { context: 'thinking-state' });
    const loading = $('thinking-loading');
    if (!loading) return;
    loading.innerHTML = window.SurfaceState.error({
      heading: window.JournalI18n.render('journal.window.thinking.heading.couldn.t.load.thinking.settings'),
      desc: window.CONVEY_COPY.RELOAD_HINT,
      serverMessage: window.SurfaceState.serverMessageFrom(err),
      detail: err,
      retry: true,
    });
    loading.querySelector('.surface-state-retry')?.addEventListener('click', () => {
      init();
    });
  }

  // Whether confidential processing's subscription is active. The journal says
  // what it last heard, and `checking` while it asks the service again. That
  // takes up to ten seconds, so these waits outlast it.
  const accessWaitsMs = [1000, 2000, 4000, 8000];
  // Goes up when the subscription may be another one, or is asked about again.
  // A read from before that is not drawn.
  let accessRound = 0;

  function forgetAccess() {
    accessRound += 1;
    state.access = null;
  }

  // Only what says it: a draw of the whole page would take back a message that
  // has nothing to do with it.
  function renderAccess() {
    drawn(() => {
      renderConfidentialCard();
      renderConfidentialSetup();
    });
  }

  // Reads until no newer answer is coming. Only the access is taken from these
  // reads: the rest of the page may have been read or changed since.
  async function followAccess(waits = accessWaitsMs) {
    const round = accessRound += 1;
    for (const wait of waits) {
      if (!state.access?.checking) return;
      await sleep(wait);
      if (round !== accessRound) return;
      const payload = await readNow(STATE_URL).catch(() => null);
      if (round !== accessRound) return;
      if (!payload) continue;
      state.access = payload.access || null;
      renderAccess();
    }
  }

  function readAccess() {
    state.access = {...state.access, checking: true};
    return followAccess([0, ...accessWaitsMs]);
  }

  async function loadInitialState() {
    renderInitialLoading();
    try {
      const payload = await ctx.read(STATE_URL);
      state.keys = payload.keys || {};
      applyProvidersState(payload.providers || {});
      state.access = payload.access || null;
      state.savedLane = payload.saved_lane ?? null;
      state.localCapability = payload.local_capability || null;
      state.hostCapabilities = payload.host_capabilities || null;
      state.pressure = payload.pressure || null;
      state.outputLanguage = payload.output_language || null;
      applyCopy(payload.copy || {});
      followAccess();
      revealThinkingApp();
      return true;
    } catch (err) {
      renderInitialError(err);
      reportThinkingReady('error');
      return false;
    }
  }

  // Every address is absolute, so a read still answers for this view's API
  // whatever the page's address is by then.
  function addressOf(path) {
    return String(path).startsWith('/') ? path : `${THINKING_PATH}${path}`;
  }

  // Reads, and the checks that ask a provider something and save nothing the
  // owner set. What changes something goes through `change`.
  async function api(path, options = {}) {
    if (options.method || !known) return ask(path, options);
    if (!known.has(path)) known.set(path, ask(path, options));
    return known.get(path);
  }

  async function ask(path, options) {
    const url = addressOf(path);
    // A write already out when the view goes still finishes. One its code
    // would send next, after that one answers (a key's save after its check),
    // is never sent, as it never was once the page had gone.
    const method = String(options.method || 'GET').toUpperCase();
    if (ctx.disposed && method !== 'GET') return window.SolStore.never();
    let payload;
    try {
      const answer = ctx.read(url, {
        ...options,
        noAuthRedirect: true,
        headers: {
          ...(options.body ? {'Content-Type': 'application/json'} : {}),
          ...(options.headers || {}),
        },
      });
      if (method === 'GET' && !window.solContinuity.resting()) asked.set(addressOnly(path), answer);
      payload = await answer;
    } catch (err) {
      const refused = requestError(err, err?.payload);
      // The change landed even though the answer is an error. Re-read and render
      // what is now set before the caller writes the sentence, so a re-render
      // doesn't wipe it.
      if (refused.reasonCode === 'settings_saved_unlogged') await rereadSettings();
      if (refused.missed && method === 'GET') {
        readMissed = true;
        asked.delete(addressOnly(path));
      }
      throw refused;
    }
    if (method === 'GET') noted(path, payload);
    // A 200 can still say the action didn't happen (the brain check's
    // `check_not_started`); that `error` is a code, not words for the owner.
    if (payload?.error) {
      throw requestError({}, payload);
    }
    return payload;
  }

  // A refusal's `error` is the sentence written for the owner. Its `detail` is
  // diagnostics: apiJson has already put it, with the status and request id, in
  // the diagnostic console, so it stays on the error and never reaches the page.
  // Anything that isn't a refusal (a failed fetch, an answer that isn't JSON, a
  // bare code in a 200) reads as the shell's generic line.
  function requestError(err, payload) {
    if (err?.cause === 'setup_required') return err;
    const says = err?.status >= 400 && typeof payload?.error === 'string'
      ? payload.error.trim()
      : '';
    const wrapped = new Error(
      says || window.CONVEY_COPY?.CONSOLE_SUMMARY_REQUEST_FAILED || window.JournalI18n.render('journal.window.thinking.window.explanation.couldn.t.finish.that.request'),
    );
    wrapped.status = err?.status;
    wrapped.reasonCode = err?.reasonCode ?? payload?.reason_code ?? payload?.error ?? null;
    wrapped.detail = payload?.detail ?? null;
    // No status means no server answered: keep the original for the console.
    if (typeof err?.message === 'string' && err.status === undefined) wrapped.cause = err;
    // A read that got no answer, which says nothing about the journal's state.
    wrapped.missed = window.readOutcome(err) === 'transient';
    return wrapped;
  }

  function readNow(path) {
    const answer = ctx.read(addressOf(path), {fresh: true, noAuthRedirect: true});
    asked.set(addressOnly(path), answer);
    return answer;
  }

  // Something the page shows got no answer; it is read when the page is back.
  let readMissed = false;

  // What has been asked for since the page was last out of use, by address. A
  // return reads the rest of what it shows, once the presses that are out have
  // ended.
  const asked = new Map();
  const addressOnly = (path) => path.split('?')[0];
  const stopRest = window.solContinuity.onReturn(() => {}, {onRest: () => { asked.clear(); known = null; }});
  ctx.signal.addEventListener('abort', stopRest, {once: true});
  let returned = ''; // what a return still has to read: 'doubts', then 'rest'
  let underway = 0;
  const foundMeanwhile = [];

  async function whileUnderway(work) {
    underway += 1;
    try {
      return await work();
    } finally {
      underway -= 1;
      if (!underway) foundMeanwhile.splice(0).forEach((draw) => draw());
      if (returned) readOn();
    }
  }

  function readAfterReturn() {
    returned = 'doubts';
    readOn();
  }

  // A poll that waited for the return, and a change that ended with it, ask
  // first. So does what couldn't be confirmed, and what is drawn if it was done.
  function readOn() {
    ctx.setTimeout(async () => {
      if (!returned || underway) return;
      if (returned === 'doubts') {
        returned = '';
        await readDoubts((read) => asked.get(addressOnly(read)));
        returned ||= 'rest';
        readOn();
        return;
      }
      returned = '';
      readAgain();
    }, 0);
  }

  // The read that showed a change, and what drawing it asks for in the second
  // after. None of that is asked twice. What was read before may be older than
  // the change, so it doesn't count.
  let known = null;
  function handOn(path, payload) {
    const mine = new Map([[path, payload]]);
    known = mine;
    ctx.setTimeout(() => { if (known === mine) known = null; }, 1000);
  }

  // A read's answer is drawn only while nothing newer is: no later read's, and
  // no reply to a change that came after the read was sent.
  const order = {'api/keys': {sent: 0, drawn: 0}, 'api/schedule': {sent: 0, drawn: 0}};
  async function newest(address) {
    const mine = order[address].sent += 1;
    const payload = await api(address);
    if (mine <= order[address].drawn) return null;
    order[address].drawn = mine;
    return payload;
  }
  function outdated(address) {
    if (address === 'api/providers') confidentialAudio.readSequence += 1;
    else if (order[address]) order[address].drawn = order[address].sent;
  }

  // Stands for a secret where a change is told from the next, so that the secret
  // isn't kept there. The same one gives the same mark, on this page only.
  let salt = null;
  function markOf(secret) {
    salt ??= window.crypto.getRandomValues(new Uint32Array(2));
    let [a, b] = salt;
    for (const char of secret) {
      a = Math.imul(a ^ char.codePointAt(0), 2654435761);
      b = Math.imul(b ^ char.codePointAt(0), 1597334677);
    }
    return `${a >>> 0}.${b >>> 0}`;
  }

  // The owner's last choice for each key, and for what thinks, by its mark. A
  // press that asks a provider first goes only while that is still what it was.
  const choices = new Map();
  const thingOf = (subject) => (subject === 'confidential' ? 'chosen-provider' : subject);
  const choose = (subject, choice) => choices.set(thingOf(subject), markOf(choice));
  function chosen(subject, choice, ...also) {
    choose(subject, choice);
    const things = [subject, ...also].map(thingOf);
    const then = things.map((one) => choices.get(one));
    return () => things.every((one, i) => choices.get(one) === then[i]);
  }

  // Changes the owner was told couldn't be confirmed, by subject. Any read of
  // the page's own that shows one settles it, and until then each is looked for.
  const doubts = new Map();
  function noted(path, payload) {
    doubts.forEach((doubt, subject) => {
      if ((doubt.read !== path && doubt.read !== addressOnly(path)) || !doubt.shown(payload)) return;
      doubts.delete(subject);
      window.SolWrites.settled(ctx, subject);
      doubt.found(path, payload);
    });
  }

  let lookingForDoubts = false;
  async function lookForDoubts() {
    if (lookingForDoubts) return;
    lookingForDoubts = true;
    while (doubts.size) {
      await sleep(30000);
      await readDoubts();
    }
    lookingForDoubts = false;
  }

  function readDoubts(underWay = () => null) {
    const reads = new Set(Array.from(doubts.values(), ({read}) => read));
    return Promise.all(Array.from(reads, (read) => (underWay(read) || api(pathOf(read))).catch(() => {})));
  }

  // The providers answer names the picked local model.
  const pathOf = (read) => (read === 'api/providers' ? providersPath() : read);

  // Whether the owner can still read there that nobody knows.
  function unsure(id, anywhere = false) {
    const el = $(id);
    return Boolean(el) && (anywhere || !el.closest('[hidden]')) && el.textContent.includes(window.SolWrites.unsettledText('unconfirmed'));
  }

  function ownerIsWriting() {
    const held = document.activeElement;
    return ['INPUT', 'TEXTAREA'].includes(held?.tagName) && !['checkbox', 'radio'].includes(held.getAttribute('type'));
  }

  // What the journal answers before it touches the saved settings.
  const settingRefusals = [400, 'config_busy'];

  // One press's change, sent once. Its reply can be lost after the journal has
  // saved it, so the saved state tells how it ended: `read` is the address that
  // shows it and `shown` says whether an answer from there does. What was there
  // already is no proof: `first` reads that right before the change goes, and
  // `shown` gets it too. Resolves with what the journal replied, or with what a
  // reply would have carried, which `made` takes from that read, told whether
  // this press sent nothing because the one before it was done after all. With
  // `again` it goes then. Null means there is nothing left to draw, and whatever
  // the owner has to read is thrown.
  //
  // `finish` draws how it ended when that is only known after this has thrown,
  // and gets a promise of the same. It is asked while `line` still says that
  // nobody knows; an owner who has gone on or is writing is left alone, and
  // `show` puts the line right, or `done` once it is made. `reread` reads what
  // the change is about, and follows it if it runs; it is told whether the change
  // was made. `intent` tells one change from the next where `body` has a secret.
  // `choice` is what the owner chose by it, for a press that asks a provider
  // first. `within` is for a change whose reply is still wanted once the view has gone.
  async function change(path, {
    method = 'POST', body = '', intent = body, subject, read = '', shown = null, first = null, again = false, made = (now) => now,
    line = '', show = (text) => setMessage(line, text, text ? 'error' : ''), done = () => show(''), finish = null, reread = rereadSettings,
    refused = [], within = ctx, choice = `${method} ${path} ${intent}`, still = window.solContinuity.visit(), left = () => unsure(line, true), ...act
  }) {
    choose(subject, choice);
    const url = addressOf(path);
    const unsentText = window.SolWrites.unsettledText('not_sent');
    if (within.disposed) {
      window.AppServices?.notifications?.show({icon: 'triangle-alert', title: unsentText, action: THINKING_PATH});
      return null;
    }
    let now = null;
    let was = null;
    let went = false;
    let dropped = false;
    const holds = (found) => (!first || was !== null) && shown(found, was) === true;
    // `still` is of the press: a change that comes after another request doesn't
    // go once the PIN was needed.
    const settle = () => (!still() ? {state: 'not_sent'} : window.SolWrites.settle(within, {
      ...act,
      subject,
      ...(shown ? {
        shown: holds,
        check: async () => {
          now = await readNow(pathOf(read));
          return now;
        },
      } : {}),
      refused: [...refused, 'not_sent'],
      late,
      intent: `${method} ${url} ${intent}`,
      ...(first ? {
        first: async (end) => {
          let unread = null;
          was = await window.SolWrites.page().read(addressOf(read), {fresh: true, scope: 'shell', noAuthRedirect: true})
            .catch((err) => { unread = err; return null; });
          if (was) first(was);
          else end({state: 'not_sent', error: unread});
        },
      } : {}),
      send: async () => {
        went = true;
        known = null;
        doubts.delete(subject);
        const sending = body ? {body, headers: {'Content-Type': 'application/json'}} : {};
        // It can hold a secret, and this act can be kept for long.
        body = '';
        return ctx.read(url, {method, ...sending, noAuthRedirect: true}).catch((err) => {
          // The change landed even though the answer is an error.
          if (err?.reasonCode === 'settings_saved_unlogged') return {unlogged: err};
          throw err;
        }).then((reply) => {
          // Another choice took over from this one, and may yet be turned down.
          if (dropped && !ctx.disposed) {
            outdated(read);
            reread(true);
          }
          return reply;
        });
      },
    }));
    async function ending({state: ended, value, error, earlier}) {
      if (ended === 'dropped') return null;
      // The browser can send a request twice, and the second copy finds that it
      // is done already.
      if (ended === 'refused' && went && shown && error?.reasonCode === 'invalid_operation_for_state') {
        const found = await api(pathOf(read)).catch(() => null);
        if (found && holds(found)) return made(found, false);
      }
      if (ended === 'refused' || ended === 'denied') throw requestError(error, error?.payload);
      if (ended !== 'saved') {
        throw Object.assign(new Error(window.SolWrites.unsettledText(ended)), {unsettled: ended, answered: error?.reasonCode});
      }
      outdated(read);
      if (value?.unlogged) {
        await rereadSettings();
        throw requestError(value.unlogged, value.unlogged.payload);
      }
      if (value !== undefined) return value;
      // A change that ended while the page was locked, or was found by another
      // press of the same, comes without the read that shows it.
      if (!now || !holds(now)) {
        try {
          now = await api(pathOf(read));
        } catch (_err) {
          doubt();
          throw Object.assign(new Error(window.SolWrites.unsettledText('unconfirmed')), {unsettled: 'unconfirmed'});
        }
        handOn(pathOf(read), now);
      }
      return made(now, Boolean(earlier));
    }
    function doubt() {
      const draw = (path, seen) => {
        handOn(path, seen);
        whileUnderway(() => told(Promise.resolve(made(seen, false)))).catch(() => {});
      };
      doubts.set(subject, {
        read,
        shown: holds,
        found: (path, seen) => {
          if (underway) foundMeanwhile.push(() => draw(path, seen));
          else draw(path, seen);
        },
      });
      lookForDoubts();
    }
    async function late(result) {
      doubts.delete(subject);
      await told(ending(result));
    }
    async function told(end) {
      if (finish && unsure(line) && !ownerIsWriting()) {
        await finish(end);
        return;
      }
      const here = unsure(line);
      const failure = await end.then(() => null, (err) => err);
      if (failure && !here) {
        window.AppServices?.notifications?.show({icon: 'triangle-alert', title: failure.message, action: THINKING_PATH});
      }
      await reread(!failure);
      if (here && failure) show(failure.message);
      // Also on a page the owner has left (`left`), which would go on saying it.
      else if (!failure && (here || left())) done();
    }
    let result = await settle();
    if (again && result.earlier && !within.disposed) result = await settle();
    dropped = result.state === 'dropped';
    if (result.state === 'unconfirmed' && went && shown) doubt();
    return ending(result);
  }

  async function rereadSettings() {
    await Promise.all([refreshProviders(), refreshKeys()].map((read) => read.catch(() => {})));
  }

  // The owner has gone to another provider or page since the press, so its own
  // line isn't there to say how it ended.
  function tellElsewhere(what, text, icon = 'triangle-alert') {
    window.AppServices?.notifications?.show({
      icon, title: what, message: text, action: `${THINKING_PATH}#byo-setup`,
    });
  }

  // The owner chose something else while a provider was being asked. The line is
  // about that by now, so this is told beside it.
  function overtaken(provider) {
    tellElsewhere(providerLabel(provider), window.SolWrites.unsettledText('not_sent'));
    return null;
  }

  // Between a poll's reads. A page nobody sees, or one that has lost its link,
  // waits for its return before the next one.
  function sleep(ms) {
    return new Promise((resolve) => ctx.setTimeout(() => {
      if (!window.solContinuity.resting()) {
        resolve();
        return;
      }
      const stop = ctx.onReturn(() => {
        stop();
        resolve();
      });
    }, ms));
  }

  // The same wait, for a poll that only a setup page shows. While the runs or the
  // hours are open it goes on waiting, and it picks up where it was in setup.
  const setupReturns = new Set();
  async function setupSleep(ms) {
    await sleep(ms);
    while (state.setupHidden) await new Promise((resolve) => setupReturns.add(resolve));
  }

  function setupShows(view) {
    state.setupView = view;
    state.setupHidden = false;
    setupReturns.forEach((resolve) => resolve());
    setupReturns.clear();
  }

  function showView(name, options = {}) {
    return drawn(() => showViewNow(name, options));
  }

  function showViewNow(name, options = {}) {
    let target = views.has(name) ? name : 'main';
    if (target === 'lane-switch' && !state.pendingSwitchTarget) {
      target = 'main';
    }
    const nextHash = `#${target}`;
    // A hashless load already is the setup route: leave the address alone rather
    // than writing a route token the owner never asked for.
    const keepHashless = options.keepHashless && target === 'main' && !window.location.hash;
    if (!keepHashless && window.location.hash !== nextHash) {
      writeEntry(options.replace ? 'replace' : 'push', nextHash);
    }
    let previous = state.setupHidden ? state.setupView : '';
    // Back from the runs or the hours to the same page: its polls waited there.
    const stayed = previous === target;
    if (target !== 'local-setup') {
      clearLocalSetupError();
      if (!stayed) stopRuntimePoll();
    } else if (!bundledLocalUnavailable() && state.localModels.length > 0) {
      if (!installIsInFlight(state.install)) {
        refreshInstallStatus({autoResume: true}).catch((err) => {
          showLocalSetupFailure(err);
        });
      }
      stopRuntimePoll();
      refreshLocalRuntime({autoResume: true}).catch((err) => {
        showLocalSetupFailure(err);
      });
      refreshSchedule().catch(() => {});
    }
    // An install under way is followed to its end on both pages that show it: what
    // it changed is read there. A poll that gave up on an error starts again.
    if (installIsInFlight(state.install) && (target === 'main' || target === 'local-setup')) {
      if (!stayed || !state.installPollLive) startInstallPoll();
    } else if (target !== 'local-setup' && !stayed) {
      stopInstallPoll();
    }
    if (target !== 'confidential-setup') state.confidentialError = '';
    if (target !== 'byo-setup') {
      setHidden('byoClearKeyConfirm', true);
      stopChatGptPoll();
    } else if (
      state.chatgpt.screen === 'pending' &&
      state.chatgpt.attempt?.id &&
      document.visibilityState !== 'hidden'
    ) {
      if (state.chatgpt.pollInFlight == null && !state.chatgpt.pollTimer) {
        pollChatGptAttempt(state.chatgpt.attempt.id, state.chatgpt.pollToken).catch(() => {});
      }
    }
    markup().querySelectorAll('#providers [data-view]').forEach((section) => {
      if (!previous && !section.hidden) previous = section.dataset.view;
      writeHidden(section, section.dataset.view !== target);
    });
    const providersPanel = $('thinkingProvidersPanel');
    writeHidden($('thinkingIntro'), target !== 'main' || Boolean(providersPanel?.hidden));
    if (previous && previous !== target && !options.replace) {
      window.scrollTo?.(0, 0);
    }
    if (target !== 'main') {
      if (!stayed) {
        stopLocalConfirmation();
        stopBrainFollow();
      }
    } else if (previous && previous !== 'main') {
      // A setup page can change what the lane cards should say, and the main view
      // renders from the providers it last fetched.
      refreshProviders()
        .then(() => followLocalConfirmation())
        .catch((err) => setMessage('thinkingActiveDetail', err.message, 'error'));
    }
    setupShows(target);
  }

  function viewFromHash() {
    const hash = window.location.hash.replace(/^#/, '');
    return views.has(hash) ? hash : 'main';
  }

  function currentThinkingRunsRoute(route) {
    return thinkingRunsRoute({
      ...route,
      facet: state.runsFacet,
      facetExplicit: state.runsFacetExplicit,
    });
  }

  function thinkingRunsHash(route) {
    const suffix = route.facetExplicit && route.facet
      ? `?facet=${encodeURIComponent(route.facet)}`
      : '';
    if (route.kind === 'run-id') {
      return `#runs/run/${encodeThinkingSegment(route.useId)}${suffix}`;
    }
    const parts = ['#runs', route.day];
    if (route.talent) parts.push(encodeThinkingSegment(route.talent));
    if (route.useId) parts.push(encodeThinkingSegment(route.useId));
    return `${parts.join('/')}${suffix}`;
  }

  function replaceThinkingHash(hash) {
    if (window.location.hash !== hash) {
      writeEntry('replace', hash);
    }
  }

  function thinkingSelectedRunId(route) {
    return (route?.kind === 'runs' || route?.kind === 'run-id') ? route.useId || '' : '';
  }

  function setThinkingRoute(route) {
    if (route?.kind === 'runs' || route?.kind === 'run-id') {
      setRunsFacet(route.facet, route.facetExplicit);
      state.runsLastHash = thinkingRunsHash(route);
    }
    const selectedUseId = thinkingSelectedRunId(route);
    if (selectedUseId) linkThinkingRunsList(route);
    if (state.runsSelectedUseId !== selectedUseId) {
      state.runsReturnUseId = selectedUseId ? '' : state.runsSelectedUseId;
      state.runsSelectedUseId = selectedUseId;
      closeThinkingPrompt();
      clearThinkingRunRenderState();
    }
    if (state.runsRouteKey !== route.key) {
      state.runsRouteKey = route.key;
      state.runsNavigationGeneration += 1;
    }
  }

  // A run opens on its own, so this is the way to the others of its day.
  function allRunsLabel(day) {
    if (!day) return window.JournalI18n.render('journal.window.thinking.visible.text.show.all.runs');
    const date = window.JournalFormat.filedDay(day);
    return date
      ? window.JournalI18n.render('journal.window.thinking.runs.all.day', [['day', date]])
      : window.JournalI18n.render('journal.window.thinking.visible.text.all.runs.for.this.day');
  }

  function linkThinkingRunsList(route) {
    const link = $('thinkingRunsDetailAll');
    if (!link) return;
    link.setAttribute('href', route.day
      ? thinkingRunsHash(thinkingRunsRoute({...route, kind: 'runs', talent: '', useId: ''}))
      : '#runs');
    link.textContent = allRunsLabel(route.day);
  }

  function thinkingCacheKey(kind, values = {}) {
    if (kind === 'day') return `day:${values.day}:facet:${values.facet || ''}`;
    const locale = document.documentElement?.lang || 'en-US';
    if (kind === 'run') return `run:${locale}:${values.useId}`;
    if (kind === 'prompt') return `prompt:${values.talent}`;
    if (kind === 'output') return `output:${locale}:${values.day}:${values.file}`;
    return kind;
  }

  function beginThinkingRequest(kind) {
    const requestGeneration = (state.runsRequestGenerations[kind] || 0) + 1;
    state.runsRequestGenerations[kind] = requestGeneration;
    const token = {
      kind,
      navigationGeneration: state.runsNavigationGeneration,
      requestGeneration,
      hash: window.location.hash,
      selectionKey: currentRunsSelectionKey(),
    };
    state.runsInFlight[kind] = token;
    return token;
  }

  function isCurrentThinkingRequest(token) {
    return token.navigationGeneration === state.runsNavigationGeneration
      && token.requestGeneration === state.runsRequestGenerations[token.kind]
      && token.hash === window.location.hash
      && token.selectionKey === currentRunsSelectionKey();
  }

  function readThinkingCache(kind, key) {
    return state.runsCache[kind].get(key) || null;
  }

  function evictThinkingCache(kind, key) {
    state.runsCache[kind].delete(key);
  }

  function writeThinkingCache(kind, key, value, token) {
    if (!isCurrentThinkingRequest(token)) return false;
    state.runsCache[kind].set(key, value);
    return true;
  }

  async function loadThinkingRequest(kind, key, load, renderReady, renderFailed, shouldCache = () => true) {
    const token = beginThinkingRequest(kind);
    try {
      const value = await load();
      if (!isCurrentThinkingRequest(token)) return;
      if (!shouldCache(value)) {
        renderReady(value);
        return;
      }
      if (!writeThinkingCache(kind, key, value, token) || !isCurrentThinkingRequest(token)) return;
      renderReady(value);
    } catch (err) {
      if (!isCurrentThinkingRequest(token)) return;
      renderFailed(err);
      if (window.readOutcome(err) !== 'transient') return;
      const stop = ctx.onReturn(() => {
        stop();
        if (isCurrentThinkingRequest(token)) return loadThinkingRequest(kind, key, load, renderReady, renderFailed, shouldCache);
        return undefined;
      });
    } finally {
      if (isCurrentThinkingRequest(token)) state.runsInFlight[kind] = null;
    }
  }

  function setThinkingStatus(id, message) {
    const status = $(id);
    if (!status) return;
    status.textContent = message || '';
    status.hidden = !message;
  }

  function runContextFromRecord(route, record) {
    const day = record?.day;
    const talent = record?.name;
    const useId = record?.id || route.useId;
    if (!/^\d{8}$/.test(day || '') || !talent || !useId) return route;
    const contextual = thinkingRunsRoute({
      kind: 'runs', day, talent, useId,
      facet: route.facet,
      facetExplicit: route.facetExplicit,
    });
    if (route.day !== day || route.talent !== talent || route.useId !== useId || route.kind === 'run-id') {
      replaceThinkingHash(thinkingRunsHash(contextual));
    }
    return contextual;
  }

  function thinkingPanelHeading(tabId) {
    if (tabId === 'thinkingRunsTab') return $('thinkingRunsHeading');
    if (tabId === 'thinkingPaceTab') return $('thinkingPaceHeading');
    return $('thinkingHeading');
  }

  function activateThinkingTab(tabId, origin, tablistId, headingId = '') {
    const tablist = $(tablistId);
    const tab = $(tabId);
    if (!tab) return;
    const tabs = tablist?.querySelectorAll('[role="tab"]') || [];
    tabs.forEach((candidate) => {
      const selected = candidate === tab;
      candidate.setAttribute('aria-selected', String(selected));
      candidate.tabIndex = selected ? 0 : -1;
    });
    if (origin === 'pointer' || origin === 'keyboard') {
      tab.focus();
      return;
    }
    // Only an owner-initiated section change moves focus. A plain load ('reload')
    // must not draw a focus ring on a heading nobody asked for.
    if (origin === 'history' && !tablist?.contains(document.activeElement)) {
      (headingId ? $(headingId) : thinkingPanelHeading(tabId))?.focus({preventScroll: true});
    }
  }

  function activateThinkingSectionTab(tabId, origin) {
    activateThinkingTab(tabId, origin, 'thinkingSectionTabs');
  }

  function showThinkingSection(section, route, origin) {
    state.setupHidden = true;
    setHidden('byoClearKeyConfirm', true);
    setThinkingRoute(route);
    markup().querySelectorAll('#providers [data-view]').forEach((view) => {
      view.hidden = true;
    });
    markup().querySelectorAll('[data-thinking-section]').forEach((panel) => {
      panel.hidden = panel.dataset.thinkingSection !== section;
    });
    // The intro speaks for setup, so it goes with it.
    writeHidden($('thinkingIntro'), true);
    activateThinkingSectionTab(section === 'pace' ? 'thinkingPaceTab' : 'thinkingRunsTab', origin);
    if (section === 'pace') pace?.show().catch(() => {});
    if (section === 'runs') {
      writeHidden($('thinkingRunsDayView'), Boolean(route.useId));
      if (route.kind === 'runs') loadThinkingRuns(route);
      if (route.kind === 'run-id') {
        // The previous day's list cannot identify an unresolved direct link.
        $('thinkingRunsContent')?.replaceChildren();
        $('thinkingRunsSummary')?.replaceChildren();
      }
      if (route.useId) loadThinkingRun(route);
    }
  }

  function navigateThinkingSection(section, origin) {
    const hash = section === 'setup'
      ? '#main'
      : section === 'pace' ? PACE_HASH : (state.runsLastHash || '#runs');
    if (window.location.hash !== hash) writeEntry('push', hash);
    routeThinkingHash(origin);
  }

  function showThinkingSetup(origin) {
    setThinkingRoute({key: 'setup'});
    markup().querySelectorAll('[data-thinking-section]').forEach((panel) => {
      panel.hidden = true;
    });
    writeHidden($('thinkingIntro'), false);
    showView(viewFromHash(), {replace: true, keepHashless: true});
    activateThinkingSectionTab('thinkingSetupTab', origin);
  }

  function routeThinkingHash(origin = 'history') {
    const hash = window.location.hash;
    if (!hash) {
      showThinkingSetup(origin);
      return;
    }
    if (hash === PACE_HASH) {
      showThinkingSection('pace', {key: 'pace'}, origin);
      return;
    }
    const route = parseThinkingHash();
    if (route?.kind === 'runs-root') {
      const canonical = thinkingRunsRoute({kind: 'runs', day: todayThinkingDay()});
      replaceThinkingHash(thinkingRunsHash(canonical));
      showThinkingSection('runs', canonical, origin);
      return;
    }
    if (route?.kind === 'runs-invalid') {
      const canonical = thinkingRunsRoute({kind: 'runs', day: todayThinkingDay()});
      replaceThinkingHash(thinkingRunsHash(canonical));
      showThinkingSection('runs', canonical, origin);
      setThinkingStatus('thinkingRunsStatus', window.JournalI18n.render('journal.window.thinking.window.explanation.that.run.isn.t.available'));
      return;
    }
    if (route?.kind === 'runs' || route?.kind === 'run-id') {
      replaceThinkingHash(thinkingRunsHash(route));
      showThinkingSection('runs', route, origin);
      setThinkingStatus('thinkingRunsStatus', '');
      return;
    }
    showThinkingSetup(origin);
  }

  function bindThinkingTablist(tablistId, activate) {
    const thinkingTabs = Array.from($(tablistId)?.querySelectorAll('[role="tab"]') || []);
    thinkingTabs.forEach((tab) => {
      tab.addEventListener('click', () => {
        if (!tab.hidden) activate(tab, 'pointer');
      });
      tab.addEventListener('keydown', (event) => {
        const visibleTabs = thinkingTabs.filter((candidate) => !candidate.hidden);
        const currentIndex = visibleTabs.indexOf(tab);
        if (currentIndex === -1) return;
        let nextIndex = currentIndex;
        if (event.key === 'ArrowLeft') nextIndex = (currentIndex + visibleTabs.length - 1) % visibleTabs.length;
        else if (event.key === 'ArrowRight') nextIndex = (currentIndex + 1) % visibleTabs.length;
        else if (event.key === 'Home') nextIndex = 0;
        else if (event.key === 'End') nextIndex = visibleTabs.length - 1;
        else return;
        event.preventDefault();
        activate(visibleTabs[nextIndex], 'keyboard');
      });
    });
  }

  function bindThinkingSectionTabs() {
    const thinkingSectionForTab = (tab) => ({
      thinkingSetupTab: 'setup',
      thinkingRunsTab: 'runs',
      thinkingPaceTab: 'pace',
    })[tab.id];
    bindThinkingTablist('thinkingSectionTabs', (tab, origin) => {
      navigateThinkingSection(thinkingSectionForTab(tab), origin);
    });
  }

  function currentRunsSelectionKey() {
    return `${state.runsRouteKey}:facet:${state.runsFacet}`;
  }

  function setRunsFacet(value, explicit) {
    const next = value || '';
    if (state.runsFacet !== next || state.runsFacetExplicit !== explicit) {
      state.runsFacet = next;
      state.runsFacetExplicit = explicit;
      state.runsNavigationGeneration += 1;
    }
  }

  function runFacetLabel(run) {
    return state.runsFacetTitles.get(run.facet) || run.facet || '';
  }

  function thinkingRunFacts(run) {
    return [
      [window.JournalI18n.render('journal.window.thinking.runs.column.ran'), window.JournalFormat.timestamp(run.start)],
      [window.JournalI18n.render('journal.window.thinking.runs.column.model'), runModelLabel(run)],
      [window.JournalI18n.render('journal.window.thinking.runs.column.provider'), runProviderLabel(run)],
      [window.JournalI18n.render('journal.window.thinking.runs.column.runtime'), runRuntimeLabel(run)],
      [window.JournalI18n.render('journal.window.thinking.runs.column.status'), runStatusLabel(run)],
      [window.JournalI18n.render('journal.window.thinking.window.state.text.thinking.events'), run.thinking_count || ''],
      [window.JournalI18n.render('journal.window.thinking.window.state.text.tool.calls'), run.tool_count || ''],
      [window.JournalI18n.render('journal.window.thinking.runs.column.facet'), runFacetLabel(run)],
    ].filter(([, value]) => value !== null && value !== undefined && value !== '');
  }

  function appendThinkingRunFacts(host, run) {
    thinkingRunFacts(run).forEach(([label, value]) => {
      const item = document.createElement('span');
      item.textContent = `${label}: ${value}`;
      host.appendChild(item);
    });
  }

  function normalizedThinkingRuns(payload) {
    return Array.isArray(payload?.uses) ? payload.uses.map((run) => ({
      id: run.id,
      name: run.name,
      start: run.start,
      status: run.status,
      failed: run.failed === true,
      model: run.model,
      provider: run.provider,
      runtime_seconds: run.runtime_seconds,
      thinking_count: run.thinking_count,
      tool_count: run.tool_count,
      facet: run.facet,
      output_file: run.output_file,
    })).filter((run) => run.id && run.name) : [];
  }

  function renderThinkingRunsSummary(runs) {
    const summary = $('thinkingRunsSummary');
    if (!summary) return;
    summary.replaceChildren();
    const total = document.createElement('span');
    total.textContent = window.JournalI18n.render('journal.window.thinking.runs.total', [...countArgs('runs', runs.length)]);
    summary.appendChild(total);
    const failed = runs.filter((run) => run.failed).length;
    if (failed) {
      const item = document.createElement('span');
      item.textContent = window.JournalI18n.render('journal.window.thinking.runs.failed.total', [...countArgs('failed', failed)]);
      summary.appendChild(item);
    }
  }

  function thinkingRunControl(run, currentId) {
    const button = document.createElement('button');
    button.type = 'button';
    button.className = 'thinking-runs-run-control';
    button.dataset.useId = run.id;
    button.dataset.placePart = `run:${run.id}`;
    // An error can be the only event, even when both summary counts are zero.
    if (currentId && run.id === currentId) button.setAttribute('aria-current', 'true');
    button.textContent = window.JournalI18n.render('journal.window.thinking.visible.text.run.log');
    button.addEventListener('click', () => navigateThinkingRun(run));
    return button;
  }

  // The states a run is said to be in, or unknown for any other word.
  function runStatus(run) {
    if (run.failed) return 'failed';
    return run.status === 'completed' || run.status === 'running' ? run.status : 'unknown';
  }

  function runStatusLabel(run) {
    return window.JournalI18n.render(`journal.window.thinking.runs.status.${runStatus(run)}`);
  }

  // "duration unavailable" is what the app says about a fact it failed to get.
  // A run that started two minutes ago and has not finished has no runtime to
  // get yet, and that row read as a fault beside a healthy status (G2-B12).
  // Only the in-flight case moves; a finished run that recorded no runtime
  // keeps the sentinel.
  function runRuntimeLabel(run) {
    const missing = run.runtime_seconds === null || run.runtime_seconds === undefined;
    if (missing && !run.failed && run.status === 'running') return window.JournalI18n.render('journal.window.thinking.window.state.text.still.running');
    return window.JournalFormat.duration(run.runtime_seconds);
  }

  // Column order for the runs table. `hideable` columns can be lifted out
  // of the table (into the group summary sentence, or dropped outright when
  // every row in the group is blank) when a whole group agrees on them —
  // a ten-column table where three columns repeat one value on every row
  // and two are always empty answers "is my journal thinking?" with mostly
  // noise (G2-46). `ran` and the run-log control are never hidden.
  const thinkingRunColumns = [
    {key: 'status', label: window.JournalI18n.render('journal.window.thinking.runs.column.status'), hideable: true, value: runStatusLabel},
    {key: 'model', label: window.JournalI18n.render('journal.window.thinking.runs.column.model'), hideable: true, value: runModelLabel},
    {key: 'provider', label: window.JournalI18n.render('journal.window.thinking.runs.column.provider'), hideable: true, value: runProviderLabel},
    {key: 'runtime', label: window.JournalI18n.render('journal.window.thinking.runs.column.runtime'), hideable: false, value: runRuntimeLabel},
    {key: 'thinking_count', label: window.JournalI18n.render('journal.window.thinking.label.thinking.events'), hideable: true, value: (run) => run.thinking_count},
    {key: 'tool_count', label: window.JournalI18n.render('journal.window.thinking.label.tool.calls'), hideable: true, value: (run) => run.tool_count},
    {key: 'facet', label: window.JournalI18n.render('journal.window.thinking.runs.column.facet'), hideable: true, value: runFacetLabel},
    {key: 'output', label: window.JournalI18n.render('journal.window.thinking.runs.column.output'), hideable: true, value: (run) => (run.output_file ? window.JournalI18n.render('journal.window.thinking.runs.column.output') : '')},
  ];

  // Two reasons a hideable column earns its way out of the table, and they are
  // not interchangeable (G2-46). A column that is empty on every run in the
  // group carries nothing, so it can always go — a model column blank down all
  // 120 rows is the noise this was written to remove, whether or not the note
  // is shown. A column that repeats one *real* value is only redundant while
  // something else is saying that value, so it goes only when it is in
  // `spokenFor`; anything the note does not say stays in the table. Both are
  // read from the full group rather than the shown page, so the table shape
  // doesn't change as more rows page in.
  function thinkingRunHiddenColumns(group, spokenFor = new Set()) {
    const hidden = new Set();
    thinkingRunColumns.forEach((column) => {
      if (!column.hideable) return;
      if (group.every((run) => !column.value(run))) {
        hidden.add(column.key);
        return;
      }
      if (!spokenFor.has(column.key)) return;
      const values = new Set(group.map((run) => String(column.value(run) ?? '')));
      if (values.size === 1) hidden.add(column.key);
    });
    return hidden;
  }

  // "52 pulse runs completed on Qwen 3.5 4B (local), 20 sec each" — the
  // sentence a reader would otherwise have to derive by scanning 52 identical
  // rows, shown once when the group actually is that uniform (G2-46).
  function thinkingRunGroupNote(label, group) {
    if (!group.length) return null;
    const statuses = new Set(group.map(runStatus));
    const models = new Set(group.map(runModelLabel));
    const providers = new Set(group.map(runProviderLabel));
    // Each clause is a claim about every run in the group, so each earns its
    // place on its own columns' uniformity. They used to earn it together --
    // one differing status suppressed the whole note -- and a group with a run
    // still in flight is exactly a group whose statuses differ, so today's day
    // kept a table repeating one model and one provider down every row with
    // nothing standing in for them (prior G2-46 partial).
    //
    // The provider gate guards the *model* clause, not a provider clause -- do
    // not drop it on the grounds that the sentence never says the provider.
    // runModelLabel resolves LOCAL_MODEL_LABELS off a `${provider}/${model}`
    // key, so "Qwen 3.5 4B (local)" makes a lane claim that rides on the
    // provider; across two providers that resolve to one label, the lane would
    // be false for some of the runs.
    // An unknown status is nothing to claim, so its column stays.
    const status = statuses.size === 1 && !statuses.has('unknown') ? [...statuses][0] : '';
    const uniformModel = models.size === 1 && providers.size === 1;
    // Every clause here is a claim about every run in the group, not about the
    // group in aggregate — that is what the uniformity guards above buy the
    // status and the model, and the runtime has to earn it the same way. As an
    // average it never did, and failed twice over: an unrecorded runtime is
    // null, and Number(null) is 0 that passes Number.isFinite, so unknown
    // runtimes averaged in as zero and told an owner watching for signs of
    // life that the thinking took "about 0 sec" while the runtime column
    // beside it read "duration unavailable" for those same runs; and a group
    // of 2 sec and 38 sec averaged to "about 20 sec each", true of neither
    // run. So this is not an average at all: it is the runtime column's own
    // value, said once, and only when every run in the group reads the same.
    const runtimes = new Set(group.map(runRuntimeLabel));
    const sharedRuntime = runtimes.size === 1 ? [...runtimes][0] : null;
    // No hedge: this is not an average any more, it is the runtime column's
    // own string repeated, so "about" would be apologising for a figure that
    // is exact -- and formatDuration is to the second above a minute, which
    // made "about 5 min 3 sec each" read as generated.
    // "still running" joins "duration unavailable" as a value that is a state,
    // not a duration; neither belongs in a sentence about how long the runs
    // took (G2-B12).
    const measuredRuntime = group.every(run => run.runtime_seconds != null && Number.isFinite(Number(run.runtime_seconds)));
    const duration = sharedRuntime && measuredRuntime ? sharedRuntime : '';
    // A run can simply not record a model, and runModelLabel hands the absent
    // id straight back — which the sentence then read out as "completed on
    // undefined." Say nothing rather than name a lane the runs did not record;
    // the provider column stays in the table either way, so nothing is lost by
    // the silence.
    const modelLabel = uniformModel ? String([...models][0] ?? '').trim() : '';
    // No "all". It is a quantifier over the population, and the population
    // here is a filtered view -- `runs` is narrowed to failures when the
    // failed-runs-only box is checked, and the day payload is narrowed to one
    // facet when a facet is picked. A talent that ran 52 times and failed 3
    // then said "all 3 pulse runs failed", which reads as a dead lane; worse,
    // that filter forces statuses.size === 1, so the view that breaks the word
    // is the view that most reliably shows it. A bare count is true under
    // every filter, and the table below carries the completeness "all" was
    // reaching for. (The empty state at the top of renderThinkingRunsDay
    // already counts matchingRuns rather than runs for exactly this reason.)
    // The note reports what it said, so the columns lifted out of the table
    // cannot drift from the facts the sentence actually states. A static list
    // did drift: a whitespace-only model id is truthy in the column (so it is
    // not dropped as empty) but trims to nothing for the sentence, and the
    // column went while nothing stood in for it. Never the provider, either --
    // the note does not name it, and the model label only carries the lane for
    // the single id in LOCAL_MODEL_LABELS, so a BYO model falling through
    // runModelLabel as its bare wire id would take the one column saying
    // whether the thinking stayed on the owner's device with it. `facet` and
    // `output` are never here for the same reason: the note never says them,
    // so they only leave by being empty on every row.
    const spokenFor = new Set();
    if (status) spokenFor.add('status');
    if (modelLabel) spokenFor.add('model');
    // The runtime column is never lifted out of the table, so a runtime clause
    // on its own would only repeat what every row already shows. The note earns
    // its line by standing in for a column; the runtime rides along when it can.
    if (!spokenFor.size) return null;
    const args = [...countArgs('runs', group.length), ['talent_name', label]];
    if (modelLabel) args.push(['model_name', modelLabel]);
    if (duration) args.push(['duration', duration]);
    const id = `journal.window.thinking.runs.group.${status || 'summary'}${modelLabel ? '.model' : ''}${duration ? '.duration' : ''}`;
    return {text: window.JournalI18n.render(id, args), spokenFor};
  }

  function renderThinkingRunList(host, runs, hiddenColumns = new Set(), currentId = '') {
    const visibleColumns = thinkingRunColumns.filter((column) => !hiddenColumns.has(column.key));
    const table = document.createElement('table');
    table.className = 'thinking-runs-table';
    const head = document.createElement('thead');
    const headRow = document.createElement('tr');
    // G2-45: this column holds the run-log button, not the prompt — the
    // word "prompt" already names a different tab inside the run detail.
    const ran = window.JournalI18n.render('journal.window.thinking.runs.column.ran');
    for (const label of [ran, ...visibleColumns.map((column) => column.label), window.JournalI18n.render('journal.window.thinking.window.state.text.run.log')]) {
      const cell = document.createElement('th');
      cell.scope = 'col';
      cell.textContent = label;
      if (label === ran && window.JournalClock?.placeNote) {
        window.JournalClock.placeNote(cell, { inside: true });
      }
      headRow.appendChild(cell);
    }
    head.appendChild(headRow);
    table.appendChild(head);
    const body = document.createElement('tbody');
    runs.forEach((run) => {
      const row = document.createElement('tr');
      if (run.failed) row.className = 'thinking-run-failed';
      const values = [window.JournalFormat.timestamp(run.start), ...visibleColumns.map((column) => column.value(run))];
      for (const value of values) {
        const cell = document.createElement('td');
        if (value !== null && value !== undefined && value !== '') cell.textContent = value;
        row.appendChild(cell);
      }
      const runLog = document.createElement('td');
      runLog.appendChild(thinkingRunControl(run, currentId));
      row.appendChild(runLog);
      body.appendChild(row);
    });
    table.appendChild(body);
    host.appendChild(table);
    const cards = document.createElement('div');
    cards.className = 'thinking-runs-cards';
    runs.forEach((run) => {
      const card = document.createElement('article');
      card.className = 'thinking-runs-card';
      const heading = document.createElement('h4');
      heading.textContent = talentLabel(run.name);
      card.appendChild(heading);
      appendThinkingRunFacts(card, run);
      card.appendChild(thinkingRunControl(run, currentId));
      cards.appendChild(card);
    });
    host.appendChild(cards);
  }

  function renderThinkingRunsDay(payload, route) {
    rememberTalentTitles(payload);
    const dayRuns = normalizedThinkingRuns(payload);
    const matchingRuns = dayRuns.filter(run => !route.talent || run.name === route.talent);
    const runs = state.runsFailuresOnly ? matchingRuns.filter(run => run.failed) : matchingRuns;
    const facetFiltered = Boolean(state.runsFacetExplicit && state.runsFacet);
    // An unfiltered read of a day is the only thing that knows how many runs
    // the day had; remember it so a later filtered read of the same day can
    // say what the filter did rather than what the day did (G2-B02).
    if (!facetFiltered) state.runsDayTotal = {day: route.day, count: dayRuns.length};
    updateThinkingRunsDayControls(route);
    const returnedFacets = Array.isArray(payload?.facets)
      ? payload.facets
      : Object.entries(payload?.facets && typeof payload.facets === 'object' ? payload.facets : {})
        .map(([name, metadata]) => ({
          ...(metadata && typeof metadata === 'object' ? metadata : {}),
          name,
        }));
    returnedFacets.forEach((item) => {
      const name = item?.name ?? item;
      state.runsFacetTitles.set(name, item?.title || name);
    });
    if (state.runsDetail) {
      const facts = $('thinkingRunsDetailFacts');
      if (facts) {
        facts.replaceChildren();
        appendThinkingRunFacts(facts, state.runsDetail);
      }
    }
    const facet = $('thinkingRunsFacet');
    if (facet) {
      facet.replaceChildren();
      const all = document.createElement('option');
      all.value = '';
      all.textContent = window.JournalI18n.render('journal.window.thinking.visible.text.all');
      facet.appendChild(all);
      returnedFacets.forEach((item) => {
        const option = document.createElement('option');
        option.value = item.name || item;
        option.textContent = item.title || item.name || item;
        facet.appendChild(option);
      });
      facet.value = state.runsFacet;
    }
    const host = $('thinkingRunsContent');
    if (!host) return;
    host.replaceChildren();
    $('thinkingRunsDetail').hidden = !route.useId;
    renderThinkingRunsSummary(matchingRuns);
    const controls = document.createElement('div');
    controls.className = 'thinking-runs-filters';
    if (route.talent) {
      const context = document.createElement('span');
      context.textContent = talentLabel(route.talent);
      const all = document.createElement('a');
      all.href = thinkingRunsHash(thinkingRunsRoute({...route, talent: '', useId: ''}));
      all.textContent = allRunsLabel(route.day);
      controls.append(context, all);
    }
    const label = document.createElement('label');
    const input = document.createElement('input');
    input.type = 'checkbox'; input.checked = state.runsFailuresOnly;
    input.dataset.placePart = 'failed-only';
    input.addEventListener('change', () => { state.runsFailuresOnly = input.checked; renderThinkingRunsDay(payload, route); host.querySelector('input[type=checkbox]')?.focus(); });
    label.append(input, document.createTextNode(' '), document.createTextNode(window.JournalI18n.render('journal.window.thinking.runs.filter.failed.only')));
    controls.append(label); host.append(controls);
    if (!runs.length) {
      const picked = returnedFacets.find((item) => (item?.name ?? item) === state.runsFacet);
      const facetTitle = (picked && (picked.title || picked.name)) || state.runsFacet;
      const dayTotal = state.runsDayTotal && state.runsDayTotal.day === route.day ? state.runsDayTotal.count : null;
      const heading = document.createElement('p');
      heading.textContent = state.runsFailuresOnly
        ? window.JournalI18n.render('journal.window.thinking.visible.text.no.failed.runs.match.this.view')
        : route.talent
          ? window.JournalI18n.render('journal.window.thinking.visible.text.no.runs.of.this.kind.on')
          : facetFiltered
            ? window.JournalI18n.render('journal.window.thinking.visible.text.no.runs.in.this.facet.on')
            : window.JournalI18n.render('journal.window.thinking.visible.text.no.runs.on.this.day');
      const detail = document.createElement('p');
      // G2-33: the failures-only heading is filter-aware, but this line used to
      // fall through to "runs appear here when processing takes place" even on
      // a day where matchingRuns.length runs plainly did happen — just none of
      // them failed. Say what's true for that case instead.
      if (state.runsFailuresOnly && matchingRuns.length) {
        // X-03: the server narrows the day payload to the picked facet, so
        // matchingRuns is the facet's runs, not the day's. Reported as the day
        // it told the owner nothing failed when the runs it did not fetch may
        // well have. Name the filter that produced the number.
        const count = matchingRuns.length;
        detail.textContent = facetFiltered
          ? window.JournalI18n.render('journal.window.thinking.runs.facet.all.completed', [...countArgs('runs', count), ['facet_name', String(facetTitle)]])
          : window.JournalI18n.render('journal.window.thinking.runs.all.completed', [...countArgs('runs', count)]);
      } else if (route.talent) {
        detail.textContent = window.JournalI18n.render('journal.window.thinking.visible.text.no.runs.on.this.day.match');
      } else if (facetFiltered) {
        // G2-B02: the facet branch is the sibling G2-33 missed. It fell through
        // to "runs appear here when processing takes place" on a day with 591
        // of them, which answers "is my journal thinking?" with the opposite of
        // the truth. Say what the filter did, and count the day only when an
        // unfiltered read of this same day supplied the number.
        detail.textContent = dayTotal
          ? window.JournalI18n.render('journal.window.thinking.runs.day.none.in.facet', [...countArgs('runs', dayTotal), ['facet_name', String(facetTitle)]])
          : window.JournalI18n.render('journal.window.thinking.runs.none.for.facet', [['facet_name', String(facetTitle)]]);
      } else {
        detail.textContent = window.JournalI18n.render('journal.window.thinking.visible.text.runs.appear.here.when.processing.takes');
      }
      host.append(heading, detail);
      // X-03: this escape used to be withheld whenever the failures-only box
      // was ticked, which is the one combination the owner is most likely to
      // be stuck in — both filters on, nothing showing, and only one of the
      // two ways out offered. Both buttons appear when both filters apply.
      if (facetFiltered && !route.talent) {
        const showAll = document.createElement('button');
        showAll.type = 'button';
        showAll.className = 'thinking-runs-control';
        showAll.textContent = window.JournalI18n.render('journal.window.thinking.visible.text.show.all.facets');
        showAll.addEventListener('click', () => {
          const picker = $('thinkingRunsFacet');
          if (picker) picker.value = '';
          applyRunsFacetSelection('');
        });
        host.append(showAll);
      }
      if (state.runsFailuresOnly && matchingRuns.length) {
        const showAll = document.createElement('button');
        showAll.type = 'button';
        showAll.className = 'thinking-runs-control';
        showAll.textContent = window.JournalI18n.render('journal.window.thinking.visible.text.show.all.runs');
        showAll.addEventListener('click', () => {
          state.runsFailuresOnly = false;
          renderThinkingRunsDay(payload, route);
          // B41: the re-render replaces this button's own host, so without
          // this the focus falls back to body. Land on the same control the
          // checkbox handler lands on.
          host.querySelector('input[type=checkbox]')?.focus();
        });
        host.append(showAll);
      }
      return;
    }
    const groups = new Map();
    runs.forEach((run) => groups.set(run.name, [...(groups.get(run.name) || []), run]));
    const expandEveryGroup = Boolean(route.talent) || runs.length <= thinkingRunsExpandAllBelow;
    groups.forEach((group, name) => {
      const section = document.createElement('section');
      section.className = 'thinking-runs-group';
      section.dataset.place = `group:${name}`;
      const heading = document.createElement('h3');
      heading.textContent = talentLabel(name);
      section.appendChild(heading);
      const details = document.createElement('details');
      details.className = 'thinking-runs-group-detail';
      // Coming back from a run, its row is in view again.
      const returnIndex = route.useId ? -1 : group.findIndex((run) => run.id === state.runsReturnUseId);
      if (returnIndex >= 0) state.runsGroupOpen.set(name, true);
      details.open = state.runsGroupOpen.has(name) ? state.runsGroupOpen.get(name) : expandEveryGroup;
      const summary = document.createElement('summary');
      const failedInGroup = group.filter((run) => run.failed).length;
      const label = mapValue(taskPhrases, name)
        ? window.JournalI18n.render('journal.window.thinking.runs.quoted.task', [['task', heading.textContent]])
        : heading.textContent;
      // Computed from the whole group, not just the shown page, so the
      // note and the set of hidden columns don't change shape as more rows
      // page in (G2-46).
      const groupNote = thinkingRunGroupNote(label, group);
      // The note opens with the run count, so it stands in for the bare count
      // here rather than repeating it underneath. A group where only some runs
      // failed keeps the failed count, and the model gets a line of its own.
      const noteLeads = groupNote && (!failedInGroup || groupNote.spokenFor.has('status'));
      summary.textContent = noteLeads ? groupNote.text : failedInGroup
        ? window.JournalI18n.render('journal.window.thinking.runs.group.total.and.failed', [...countArgs('runs', group.length), ...countArgs('failed', failedInGroup)])
        : window.JournalI18n.render('journal.window.thinking.runs.total', [...countArgs('runs', group.length)]);
      details.appendChild(summary);
      details.addEventListener('toggle', () => state.runsGroupOpen.set(name, details.open));
      if (String(name).trim().toLowerCase() !== label.trim().toLowerCase()) {
        const exact = document.createElement('p');
        exact.className = 'thinking-runs-group-id';
        exact.textContent = window.JournalI18n.render('journal.window.thinking.runs.talent.exact.id', [['talent_id', String(name)]]);
        const ids = document.createElement('details');
        ids.className = 'thinking-runs-ids';
        const trigger = document.createElement('summary');
        trigger.textContent = window.JournalI18n.render('journal.window.thinking.disclosure.label.exact.ids');
        ids.append(trigger, exact);
        details.appendChild(ids);
      }
      if (groupNote && !noteLeads) {
        const note = document.createElement('p');
        note.className = 'thinking-runs-group-note';
        note.textContent = window.JournalI18n.render('journal.window.thinking.runs.group.model.line', [['model_name', runModelLabel(group[0])]]);
        details.appendChild(note);
      }
      const hiddenColumns = thinkingRunHiddenColumns(group, groupNote ? groupNote.spokenFor : new Set());
      const currentIndex = route.useId ? group.findIndex(run => run.id === route.useId) : -1;
      const shown = Math.max(state.runsGroupShown.get(name) || thinkingRunsPageSize, currentIndex + 1, returnIndex + 1);
      renderThinkingRunList(details, group.slice(0, shown), hiddenColumns, route.useId);
      if (group.length > shown) {
        const remaining = group.length - shown;
        const next = Math.min(thinkingRunsPageSize, remaining);
        const more = document.createElement('button');
        more.type = 'button';
        more.className = 'thinking-runs-control';
        more.textContent = window.JournalI18n.render('journal.window.thinking.runs.show.more', [...countArgs('next', next), ...countArgs('remaining', remaining)]);
        more.addEventListener('click', () => {
          state.runsGroupShown.set(name, shown + thinkingRunsPageSize);
          state.runsGroupOpen.set(name, true);
          renderThinkingRunsDay(payload, route);
        });
        details.appendChild(more);
      }
      section.appendChild(details);
      host.appendChild(section);
    });
    if (!route.useId) focusReturnedRun(host);
  }

  // The list was hidden behind the run, so its button lost the focus.
  function focusReturnedRun(host) {
    const useId = state.runsReturnUseId;
    if (!useId) return;
    state.runsReturnUseId = '';
    const active = document.activeElement;
    if (active && active !== document.body && active !== $('thinkingRunsHeading')) return;
    // The table and the cards both hold it, and the width shows one of them.
    const control = [...host.querySelectorAll('.thinking-runs-run-control')]
      .find((candidate) => candidate.dataset.useId === useId && SolFocus.isShown(candidate));
    control?.focus();
  }

  function renderThinkingRunsLoading() {
    const host = $('thinkingRunsContent');
    if (!host) return;
    state.runsDrawn = null;
    host.replaceChildren();
    const message = document.createElement('p');
    message.textContent = window.JournalI18n.render('journal.window.thinking.visible.text.loading.runs');
    host.appendChild(message);
  }

  function renderThinkingRunsFailure() {
    const host = $('thinkingRunsContent');
    if (!host) return;
    state.runsDrawn = null;
    host.replaceChildren();
    const message = document.createElement('p');
    message.textContent = window.JournalI18n.render('journal.window.thinking.visible.text.couldn.t.load.runs');
    const retry = document.createElement('button');
    retry.type = 'button';
    retry.className = 'thinking-runs-retry';
    retry.textContent = window.JournalI18n.render('journal.window.thinking.visible.text.try.again');
    retry.addEventListener('click', () => loadThinkingRuns(parseThinkingHash(), true));
    host.append(message, retry);
  }

  function renderThinkingUpdatedDays(days) {
    const host = $('thinkingRunsUpdated');
    if (!host) return;
    const prevOpen = Boolean(typeof host.querySelector === 'function' && host.querySelector('.thinking-runs-updated-fold')?.open);
    const openYears = new Set(typeof host.querySelectorAll === 'function'
      ? [...host.querySelectorAll('.thinking-runs-updated-year')].filter((year) => year.open).map((year) => year.dataset.year)
      : []);
    host.replaceChildren();
    // These are past days whose newest material the day's thinking hasn't
    // covered. The read can't tell a day waiting its turn from one that is held
    // back, so the label states where the day stands and promises no progress.
    const list = Array.isArray(days) ? days : [];
    host.hidden = list.length === 0;
    if (!list.length) return;
    const fold = document.createElement('details');
    fold.className = 'thinking-runs-updated-fold';
    if (prevOpen) fold.open = true;
    const summary = document.createElement('summary');
    summary.className = 'thinking-runs-updated-label';
    summary.textContent = window.JournalI18n.render('journal.window.thinking.runs.updated.days.summary', [
      ['quantity', window.JournalI18n.cardinalQuantity(list.length)],
      ['count', list.length.toLocaleString(window.JournalI18n.formatLocale)],
    ]);
    fold.appendChild(summary);
    const reason = document.createElement('p');
    reason.className = 'thinking-runs-updated-reason';
    reason.textContent = window.JournalI18n.render('journal.window.thinking.runs.updated.days.reason');
    fold.appendChild(reason);
    // An import can reach back years, so the days open a year at a time,
    // newest first.
    const years = new Map();
    [...list].sort().reverse().forEach((day) => {
      const year = String(day).slice(0, 4);
      years.set(year, [...(years.get(year) || []), day]);
    });
    years.forEach((yearDays, year) => {
      const section = document.createElement('details');
      section.className = 'thinking-runs-updated-year';
      section.dataset.year = year;
      section.open = years.size === 1 || openYears.has(year);
      const heading = document.createElement('summary');
      heading.textContent = window.JournalI18n.render('journal.window.thinking.runs.updated.days.year', [
        ['year', year],
        ['quantity', window.JournalI18n.cardinalQuantity(yearDays.length)],
        ['count', yearDays.length.toLocaleString(window.JournalI18n.formatLocale)],
      ]);
      section.appendChild(heading);
      const links = document.createElement('div');
      links.className = 'thinking-runs-updated-list';
      yearDays.forEach((day) => {
        const link = document.createElement('a');
        link.href = thinkingRunsHash(currentThinkingRunsRoute({kind: 'runs', day, talent: '', useId: ''}));
        link.textContent = window.JournalFormat.day(day);
        links.appendChild(link);
      });
      section.appendChild(links);
      fold.appendChild(section);
    });
    host.appendChild(fold);
  }

  function loadThinkingUpdatedDays() {
    const token = beginThinkingRequest('updatedDays');
    ctx.read('/app/thinking/api/updated-days').then((days) => {
      if (isCurrentThinkingRequest(token)) renderThinkingUpdatedDays(days);
    }).catch(() => {
      if (isCurrentThinkingRequest(token)) setThinkingStatus('thinkingRunsStatus', window.JournalI18n.render('journal.window.thinking.window.explanation.some.run.details.aren.t.available'));
    }).finally(() => {
      if (isCurrentThinkingRequest(token)) state.runsInFlight.updatedDays = null;
    });
  }

  // The shared day control stops at today: tomorrow hasn't happened, and an
  // empty future day reads as missing processing.
  function updateThinkingRunsDayControls(route) {
    state.runsDayNav?.setDay(route.day);
  }

  function resetThinkingRunGroups(key) {
    if (state.runsGroupKey === key) return;
    state.runsGroupKey = key;
    state.runsGroupOpen.clear();
    state.runsGroupShown.clear();
  }

  // X-03: a run that was mid-flight when the day was read is the one fact on
  // this page with a shelf life. Serving it from the day cache meant "still
  // running" outlived the run — the owner came back an hour later and the
  // table still said so. A day that holds one is read again, never cached.
  function thinkingDayHasRunningRun(payload) {
    return normalizedThinkingRuns(payload).some((run) => run.status === 'running');
  }

  // `again` is the page back on what it shows already.
  function loadThinkingRuns(route, force = false, again = false) {
    if (!route || route.kind !== 'runs') return;
    const key = thinkingCacheKey('day', {day: route.day, facet: state.runsFacet});
    updateThinkingRunsDayControls(route);
    resetThinkingRunGroups(key);
    let cached = readThinkingCache('day', key);
    if (cached && thinkingDayHasRunningRun(cached)) {
      evictThinkingCache('day', key);
      cached = null;
    }
    if (cached && !force) {
      renderThinkingRunsDay(cached, route);
      state.runsDrawn = {key, payload: cached};
      loadThinkingUpdatedDays();
      return;
    }
    // The same day read again keeps its list until the answer is in.
    const drawn = state.runsDrawn?.key === key ? state.runsDrawn.payload : null;
    if (!drawn) renderThinkingRunsLoading();
    else if (!again) renderThinkingRunsDay(drawn, route);
    loadThinkingRequest(
      'day',
      key,
      () => ctx.read(thinkingDayUrl(route.day, state.runsFacetExplicit ? state.runsFacet : '')),
      (payload) => {
        if (drawn) setThinkingStatus('thinkingRunsStatus', '');
        // Drawn anew, the list takes the owner's place in it away.
        if (!again || JSON.stringify(payload) !== JSON.stringify(drawn)) renderThinkingRunsDay(payload, route);
        state.runsDrawn = {key, payload};
        loadThinkingUpdatedDays();
      },
      (err) => {
        if (!drawn || window.readOutcome(err) !== 'transient') {
          renderThinkingRunsFailure();
          return;
        }
        setThinkingStatus('thinkingRunsStatus', window.JournalI18n.render('journal.window.thinking.visible.text.couldn.t.load.runs'));
      },
      (payload) => !thinkingDayHasRunningRun(payload),
    );
  }

  function navigateThinkingRun(run) {
    const route = parseThinkingHash();
    if (!route?.day) return;
    const next = thinkingRunsRoute({
      kind: 'runs', day: route.day, talent: run.name, useId: run.id,
      facet: route.facet,
      facetExplicit: route.facetExplicit,
    });
    writeEntry('push', thinkingRunsHash(next));
    routeThinkingHash('pointer');
  }

  function renderThinkingRunLog(run) {
    const panel = $('thinkingRunsLogPanel');
    if (!panel) return;
    panel.replaceChildren();
    if (run.status === 'running') {
      const progress = document.createElement('p');
      progress.textContent = window.JournalI18n.render('journal.window.thinking.visible.text.this.run.is.still.in.progress');
      panel.append(progress);
      return;
    }
    const events = Array.isArray(run.events) ? run.events : [];
    if (Array.isArray(run.events) && !events.length) {
      const empty = document.createElement('p');
      empty.textContent = window.JournalI18n.render('journal.window.thinking.tooltip.this.run.left.no.log');
      panel.appendChild(empty);
      return;
    }
    // A finished run's step with nothing recorded has nothing to say: only a
    // run that stopped says which step it stopped at. Identical notes in a row
    // are one line that says how many steps it stands for.
    const runFinished = run.failed !== true && run.status === 'completed';
    let lastEmptyNote = null;
    let lastEmptyNoteElement = null;
    let lastEmptyNoteCount = 0;
    events.forEach((event) => {
      const item = document.createElement('div');
      const fields = [['thinking', event.thinking], ['tools', event.tools], ['args', event.args], ['result', event.result], ['error', event.error]];
      fields.forEach(([label, value]) => {
        if (value === null || value === undefined || value === '') return;
        const fact = document.createElement('p');
        fact.textContent = `${label}: ${typeof value === 'string' ? value : JSON.stringify(value)}`;
        item.appendChild(fact);
      });
      if (!item.children.length) {
        if (runFinished) return;
        const noteText = event.event === 'tool_start'
          ? window.JournalI18n.render('journal.window.thinking.window.explanation.tool.call.did.not.complete')
          : window.JournalI18n.render('journal.window.thinking.window.state.text.did.not.complete');
        if (noteText === lastEmptyNote) {
          lastEmptyNoteCount += 1;
          if (lastEmptyNoteElement) {
            lastEmptyNoteElement.textContent = `${noteText} (×${lastEmptyNoteCount})`;
          }
          return;
        }
        lastEmptyNote = noteText;
        const note = document.createElement('p');
        note.textContent = noteText;
        item.appendChild(note);
        lastEmptyNoteElement = note;
        lastEmptyNoteCount = 1;
      } else {
        lastEmptyNote = null;
        lastEmptyNoteElement = null;
        lastEmptyNoteCount = 0;
      }
      panel.appendChild(item);
    });
    if (!panel.children.length && !thinkingRunWritten(run) && !thinkingRunFiled(run)) {
      const empty = document.createElement('p');
      empty.textContent = window.JournalI18n.render('journal.window.thinking.tooltip.this.run.left.no.log');
      panel.appendChild(empty);
    }
  }

  function thinkingRunLast(run) {
    return Array.isArray(run.events)
      ? run.events.findLast((event) => event.event === 'error' || event.event === 'finish')
      : undefined;
  }

  // A saved file has one place, and a later run writes over it. Only a run
  // that finished may speak from it.
  function thinkingRunFiled(run) {
    const last = thinkingRunLast(run);
    return Boolean(run.output_file) && run.failed !== true && last?.event === 'finish' && !last.skip_reason;
  }

  // What the run itself wrote, kept in its last event.
  function thinkingRunWritten(run) {
    const output = thinkingRunLast(run)?.output;
    return typeof output === 'string' ? output.trim() : '';
  }

  // A structured answer's own words, in reading order. The rest of it, such as
  // scores and the ids it chose, stays in the stored text.
  const RUN_WORD_FIELDS = ['title', 'one_sentence', 'summary', 'activity_summary', 'overview', 'narrative', 'body', 'full_details', 'points', 'yesterday', 'needs_you'];
  const RUN_WORD_HEADINGS = {
    yesterday: 'journal.window.date.yesterday',
    needs_you: 'journal.window.thinking.copy.needs.attention',
  };

  function thinkingRunWords(stored) {
    const raw = String(stored || '').trim();
    if (!/^[[{]/.test(raw)) return raw;
    let answer;
    try {
      answer = JSON.parse(raw);
    } catch {
      return raw.startsWith('{') ? '' : raw;
    }
    return RUN_WORD_FIELDS.flatMap((field) => {
      const value = answer?.[field];
      const text = typeof value === 'string' ? value.trim() : '';
      if (text) return [field === 'title' ? `### ${text}` : text];
      const lines = Array.isArray(value)
        ? value.map((line) => String((typeof line === 'string' ? line : line?.text ?? line?.point) || '').trim()).filter(Boolean)
        : [];
      if (!lines.length) return [];
      const heading = RUN_WORD_HEADINGS[field];
      return [...(heading ? [`#### ${window.JournalI18n.render(heading)}`] : []), lines.map((line) => `- ${line}`).join('\n')];
    }).join('\n\n');
  }

  function showThinkingRunWords(markdown) {
    const words = $('thinkingRunsWords');
    if (!words) return;
    words.replaceChildren();
    if (markdown) words.innerHTML = window.AppServices.renderMarkdown(markdown);
    words.hidden = !markdown;
  }

  // What the page says about a run in place of its words.
  function showThinkingRunNotes(...keys) {
    const words = $('thinkingRunsWords');
    if (!words) return;
    words.replaceChildren(...keys.map((key) => {
      const note = document.createElement('p');
      note.textContent = window.JournalI18n.render(key);
      return note;
    }));
    words.hidden = false;
  }

  // The words a run wrote, or why there are none yet. A run that failed for a
  // reason only its log gives opens the log.
  function renderThinkingRunOutcome(run) {
    const last = thinkingRunLast(run);
    const written = thinkingRunWritten(run);
    const filed = thinkingRunFiled(run);
    const truncated = run.failed === true && typeof last?.error === 'string'
      && last.error.endsWith('the model reached its output ceiling before its JSON answer was complete');
    const technical = $('thinkingRunsTechnical');
    technical.hidden = false;
    technical.open = run.failed === true && !truncated;
    $('thinkingRunsOutputTab').hidden = !filed && !written;
    renderThinkingStoredText(written);
    if (run.status === 'running') {
      showThinkingRunNotes('journal.window.thinking.visible.text.this.run.is.still.in.progress', 'journal.window.thinking.visible.text.check.back.soon');
    } else if (truncated) {
      showThinkingRunNotes('journal.window.thinking.runs.answer.truncated');
    } else {
      showThinkingRunWords(thinkingRunWords(written));
      // A document's file also has it in the journal's language.
      if (filed && (!written || /\.md$/i.test(run.output_file))) loadThinkingOutput(written);
    }
  }

  // What the run read, in the counts its writer stored. Most kinds of run
  // store none, and then this says nothing.
  function thinkingRunReadText(run) {
    const read = run.read;
    if (!read) return '';
    const day = ['day', window.JournalI18n.dateInSentence(window.JournalFormat.day(run.day))];
    const counted = (value) => [['quantity', window.JournalI18n.cardinalQuantity(value)], ['count', String(value)]];
    const sentences = [];
    if (read.activities > 0) {
      const args = [...counted(read.activities), day];
      if (read.stories > 0) {
        sentences.push(window.JournalI18n.render('journal.window.thinking.run.read.activities.stories', [...args, ['stories', String(read.stories)]]));
      } else if (read.since_ms > 0) {
        sentences.push(window.JournalI18n.render('journal.window.thinking.run.read.activities.since', [...args, ['start_time', window.JournalFormat.timestamp(new Date(read.since_ms).toISOString())]]));
      } else {
        sentences.push(window.JournalI18n.render('journal.window.thinking.run.read.activities', args));
      }
    } else if (read.entries > 0) {
      sentences.push(window.JournalI18n.render('journal.window.thinking.run.read.entries', [...counted(read.entries), day]));
    }
    if (read.incomplete) sentences.push(window.JournalI18n.render('journal.window.thinking.run.read.incomplete'));
    return sentences.join(' ');
  }

  function renderThinkingRunRead(run) {
    const text = run ? thinkingRunReadText(run) : '';
    setText('thinkingRunsDetailRead', text);
    setHidden('thinkingRunsDetailRead', !text);
  }

  function renderThinkingRunDetail(run, route) {
    // The same run drawn again keeps what the owner opened.
    const again = state.runsDetail === run;
    state.runsDetail = run;
    const detail = $('thinkingRunsDetail');
    if (detail) detail.hidden = false;
    setText('thinkingRunsDetailHeading', talentLabel(run.name || route.talent));
    renderThinkingRunRead(run);
    const exact = [run.name || route.talent, run.provider, run.model].filter(Boolean).join(' · ');
    setText('thinkingRunsDetailIdsText', exact);
    setHidden('thinkingRunsDetailIdsText', !exact);
    const facts = $('thinkingRunsDetailFacts');
    if (facts) {
      facts.replaceChildren();
      appendThinkingRunFacts(facts, run);
    }
    if (again) return;
    renderThinkingRunOutcome(run);
    renderThinkingRunLog(run);
    const logged = $('thinkingRunsLogPanel').children.length > 0;
    $('thinkingRunsLogTab').hidden = !logged;
    activateThinkingRunDetailTab(logged ? 'thinkingRunsLogTab' : 'thinkingRunsOutputTab', 'history');
  }

  function clearThinkingRunRenderState() {
    state.runsDetail = null;
    $('thinkingRunsDetail').hidden = true;
    renderThinkingRunRead(null);
    showThinkingRunWords('');
    $('thinkingRunsTechnical').hidden = true;
    $('thinkingRunsDetailFacts')?.replaceChildren();
    $('thinkingRunsOutputTab').hidden = true;
    $('thinkingRunsOutputPanel')?.replaceChildren();
  }

  function renderThinkingRunFailure() {
    showThinkingRunNotes('journal.window.thinking.visible.text.couldn.t.load.that.run');
  }

  function renderThinkingRunPending(route) {
    const detail = $('thinkingRunsDetail');
    if (detail) detail.hidden = false;
    setText('thinkingRunsDetailHeading', talentLabel(route.talent));
    $('thinkingRunsTechnical').hidden = true;
    $('thinkingRunsDetailFacts')?.replaceChildren();
    showThinkingRunNotes('journal.window.thinking.visible.text.this.run.is.still.in.progress', 'journal.window.thinking.visible.text.check.back.soon');
  }

  function loadThinkingRun(route) {
    if (!route?.useId) return;
    const selectedDetail = $('thinkingRunsDetail');
    if (selectedDetail) {
      selectedDetail.hidden = false;
      requestAnimationFrame(() => {
        if (selectedDetail.isConnected) selectedDetail.scrollIntoView({block: 'start'});
      });
    }
    const key = thinkingCacheKey('run', {useId: route.useId});
    const cached = readThinkingCache('run', key);
    if (cached) {
      const contextual = runContextFromRecord(route, cached);
      const contextChanged = contextual.key !== route.key;
      setThinkingRoute(contextual);
      renderThinkingRunDetail(cached, contextual);
      if (route.kind === 'run-id' || contextChanged) loadThinkingRuns(contextual);
      return;
    }
    const detail = $('thinkingRunsDetail');
    if (detail) detail.hidden = false;
    setText('thinkingRunsDetailHeading', talentLabel(route.talent));
    $('thinkingRunsTechnical').hidden = true;
    showThinkingRunNotes('journal.window.thinking.visible.text.loading.run.details');
    loadThinkingRequest(
      'run',
      key,
      () => ctx.read(thinkingRunUrl(route.useId)),
      (run) => {
        if (run?.reason_code === 'talent_run_pending') {
          renderThinkingRunPending(route);
          return;
        }
        const contextual = runContextFromRecord(route, run);
        const contextChanged = contextual.key !== route.key;
        setThinkingRoute(contextual);
        renderThinkingRunDetail(run, contextual);
        if (route.kind === 'run-id' || contextChanged) loadThinkingRuns(contextual);
      },
      renderThinkingRunFailure,
      (run) => run?.reason_code !== 'talent_run_pending',
    );
  }

  function activateThinkingRunDetailTab(tabId, origin) {
    if ($(tabId)?.hidden) return;
    const output = tabId === 'thinkingRunsOutputTab';
    $('thinkingRunsLogPanel').hidden = output;
    $('thinkingRunsOutputPanel').hidden = !output;
    activateThinkingTab(tabId, origin, 'thinkingRunsDetailTabs', 'thinkingRunsDetailHeading');
  }

  function renderThinkingStoredText(stored) {
    const text = document.createElement('pre');
    text.textContent = stored;
    $('thinkingRunsOutputPanel')?.replaceChildren(text);
  }

  function renderThinkingOutput(payload, written = '') {
    const raw = String(payload.content || '');
    const body = (text) => text.replace(/^---\r?\n[\s\S]*?\r?\n---(?:\r?\n|$)/, '');
    // The file says something else now: a later run wrote it.
    if (written && body(raw).trim() !== body(written).trim()) return;
    renderThinkingStoredText(raw);
    showThinkingRunWords(payload.format === 'md' ? body(payload.display_content ?? raw) : thinkingRunWords(raw));
  }

  // The words in the run's saved file. A run that kept its own words, passed
  // here, shows those until the file proves to be the same text.
  function loadThinkingOutput(written = '') {
    const run = state.runsDetail;
    if (!run?.output_file || !run.day) return;
    const key = thinkingCacheKey('output', {day: run.day, file: run.output_file});
    const cached = readThinkingCache('output', key);
    if (cached) {
      renderThinkingOutput(cached, written);
      return;
    }
    if (!written) showThinkingRunNotes('journal.window.thinking.visible.text.loading.output');
    const encoded = String(run.output_file).split('/').map(encodeThinkingSegment).join('/');
    // Another run can be open by the time the text arrives.
    const current = () => state.runsDetail === run;
    loadThinkingRequest(
      'output', key,
      () => ctx.read(`/app/thinking/api/output/${run.day}/${encoded}?presentation=owner`),
      (payload) => { if (current()) renderThinkingOutput(payload, written); },
      () => { if (current() && !written) showThinkingRunNotes('journal.window.thinking.visible.text.couldn.t.load.that.output'); },
    );
  }

  function openThinkingPrompt() {
    const run = state.runsDetail;
    if (!run?.name) return;
    const modal = $('thinkingRunsPromptModal');
    state.runsModalFocus = document.activeElement;
    modal.showModal();
    const content = $('thinkingRunsPromptContent');
    $('thinkingRunsRequestContent').textContent = run.prompt || window.JournalI18n.render('journal.window.thinking.visible.text.no.request.text.was.saved.for');
    content.textContent = window.JournalI18n.render('journal.window.thinking.visible.text.loading.current.template');
    const key = thinkingCacheKey('prompt', {talent: run.name});
    const cached = readThinkingCache('prompt', key);
    if (cached) {
      content.textContent = cached.full_prompt || '';
      return;
    }
    loadThinkingRequest(
      'prompt', key,
      () => ctx.read(`/app/thinking/api/preview/${encodeThinkingSegment(run.name)}`),
      (payload) => { content.textContent = payload.full_prompt || ''; },
      () => { content.textContent = window.JournalI18n.render('journal.window.thinking.visible.text.couldn.t.load.the.current.template'); },
    );
  }

  // One path for changing the facet, so the reset in the empty state and the
  // picker itself cannot drift apart (G2-B02).
  function applyRunsFacetSelection(value) {
    setRunsFacet(value, Boolean(value));
    const route = parseThinkingHash();
    if (route?.kind !== 'runs') return;
    const next = currentThinkingRunsRoute(route);
    writeEntry('push', thinkingRunsHash(next));
    routeThinkingHash('pointer');
  }

  function closeThinkingPrompt() {
    $('thinkingRunsPromptModal').close();
    // The modal layer sees a closed <dialog> only at its next change. Until
    // then it still holds the dialog active and pulls any focus back into it,
    // which, closed, leaves focus on the page.
    window.ConveyModalLayer?.reconcile?.({restore: false});
    state.runsModalFocus?.focus();
    state.runsModalFocus = null;
  }

  function bindThinkingRuns() {
    $('thinkingRunsPromptModal')?.addEventListener('cancel', (event) => {
      event.preventDefault();
      closeThinkingPrompt();
    });
    bindThinkingTablist('thinkingRunsDetailTabs', (tab, origin) => {
      activateThinkingRunDetailTab(tab.id, origin);
    });
    state.runsDayNav = window.DateNav.mountScoped({
      host: $('thinkingRunsDay'),
      initialDay: todayThinkingDay(),
      fieldLabel: window.JournalI18n.render('journal.window.thinking.field.label.journal.day'),
      onSelect: navigateThinkingRunsDay,
    });
    if (state.runsDayNav) ctx.onDispose(state.runsDayNav.unmount);
    $('thinkingRunsFacet')?.addEventListener('change', (event) => applyRunsFacetSelection(event.target.value));
    $('thinkingRunsPrompt')?.addEventListener('click', openThinkingPrompt);
    $('thinkingRunsPromptClose')?.addEventListener('click', closeThinkingPrompt);
  }

  function navigateThinkingRunsDay(day) {
    const next = currentThinkingRunsRoute({kind: 'runs', day, talent: '', useId: ''});
    writeEntry('push', thinkingRunsHash(next));
    routeThinkingHash('pointer');
  }

  // X-03: every map below is a plain object literal, and a run record supplies
  // the key. A model id or provider slug of `constructor` (or `toString`, or
  // `__proto__`) reached Object.prototype and rendered a function's source as
  // a fact on the table. Read own properties only.
  function mapValue(map, key) {
    if (!map || typeof map !== 'object' || typeof key !== 'string') return undefined;
    return Object.hasOwn(map, key) ? map[key] : undefined;
  }

  function providerLabel(provider) {
    return mapValue(providerLabels, provider) || provider || window.JournalI18n.render('journal.window.thinking.field.label.provider');
  }

  // Prior partial G2-05: the runs table and cards still showed the raw
  // provider-prefixed model id (`local/qwen3.5-4b`) and raw provider slug as
  // top-level facts. Readable names go in the fact/column; the exact ids stay
  // in the run detail view's existing "exact ids" disclosure, which reads
  // run.provider/run.model directly and is untouched by this.
  function runModelLabel(run) {
    const modelId = String(run.model || '').trim();
    if (!modelId) return run.model;
    const provider = String(run.provider || '').trim();
    const providerKey = provider.toLowerCase();
    const modelKey = modelId.toLowerCase();
    if (modelKey === 'qwen/qwen3.5-4b' || ((providerKey === 'confidential' || providerKey === 'spp') && modelKey === 'qwen3.5-4b')) {
      return 'Qwen 3.5 4B';
    }
    const prefix = `${provider}/`;
    // The local lane's bare wire id ("qwen3.5-4b") would otherwise disagree
    // with stats' "Qwen 3.5 4B (local)" for the same model (G2-43).
    const qualifiedId = prefix.length > 1 && modelId.startsWith(prefix) ? modelId : `${prefix}${modelId}`;
    const knownLabel = mapValue(LOCAL_MODEL_LABELS, qualifiedId.toLowerCase());
    if (knownLabel) return knownLabel;
    return prefix.length > 1 && modelId.startsWith(prefix) ? modelId.slice(prefix.length) : modelId;
  }

  // The runs table has a model column beside this one, so the provider column
  // names the provider and the model column names the model -- "Claude" in
  // both said one thing twice. This is the same set the shell's
  // JournalFormat.processingLane already uses, and stats' token-card.js now
  // agrees. providerLabel() is left alone: it serves the BYO chooser, where
  // the owner really does hold a "Claude key". The local lane is not a brand
  // and stays lowercase (X-05, G2-43, S-5).
  const RUN_PROVIDER_LABELS = {
    anthropic: 'Anthropic',
    google: 'Google',
    openai: 'OpenAI',
  };

  function runProviderLabel(run) {
    if (!run.provider) return run.provider;
    const key = String(run.provider).toLowerCase();
    if (key === 'local') return window.JournalI18n.render('journal.window.thinking.lane.label.local');
    if (key === 'confidential' || key === 'spp') {
      return window.JournalI18n.render('journal.window.shared.date.format.lane.spp');
    }
    return mapValue(RUN_PROVIDER_LABELS, key) || providerLabel(run.provider);
  }

  // X-03: the register is sentence case, and lowercasing the whole title also
  // flattened the third-party names inside it — "Gemini Summary" arrived as
  // "gemini summary", which is not what Google calls it. A vendor's own name
  // keeps the vendor's casing; every other word lowercases as before. A Map,
  // not an object literal, so a talent titled "constructor" reads as itself.
  const TITLE_BRANDS = ['AI', 'Anthropic', 'Claude', 'Cloudflare', 'Gemini', 'Google', 'GPT', 'OpenAI', 'Qwen'];
  const titleBrandByKey = new Map(TITLE_BRANDS.map((name) => [name.toLowerCase(), name]));

  function talentTitleCase(title) {
    return String(title).replace(/[A-Za-z]+/g, (word) => (
      titleBrandByKey.get(word.toLowerCase()) || word.toLowerCase()
    ));
  }

  // The day payload already carries every talent's authored title; the runs
  // view used to build its headings out of the raw id instead, so retired and
  // agent-internal vocabulary reached the owner as product words (X-04).
  function rememberTalentTitles(payload) {
    const talents = payload && typeof payload.talents === 'object' && payload.talents ? payload.talents : null;
    if (!talents) return;
    const titles = {};
    Object.entries(talents).forEach(([id, metadata]) => {
      const title = String((metadata && metadata.title) || '').trim();
      // The reads layer defaults a missing title to the talent key, so a title
      // equal to the id is "this talent has no title", not a name anyone chose.
      if (title && title !== id) titles[id] = talentTitleCase(title);
    });
    talentTitles = titles;
  }

  function talentLabel(name) {
    const id = String(name || '');
    if (!id) return '';
    return mapValue(talentLabels, id) || mapValue(talentTitles, id) || id.replace(/[_:]+/g, ' ');
  }

  function configuredProviders() {
    return Object.entries(state.keys.api_keys || {})
      .filter(([, configured]) => !!configured)
      .map(([provider]) => provider);
  }

  function localEndpointConfigured() {
    return !!state.providers.local_override?.enabled;
  }

  // Confidential processing writes local_override internally to route to the
  // attested service. Sibling cards must not read that managed override as a
  // user-configured custom endpoint.
  function userEndpointConfigured() {
    return localEndpointConfigured() && state.providers.active_lane?.lane !== 'confidential';
  }

  function byoIsUsable() {
    if (state.providers.active?.provider === 'chatgpt') return true;
    return configuredProviders().length > 0 || userEndpointConfigured();
  }

  function selectedByoProvider() {
    const select = $('byoProvider');
    return state.selectedByoProvider || select?.value || defaultByoProvider();
  }

  function defaultByoProvider() {
    const activeProvider = state.providers.active?.provider || '';
    if (activeProvider === 'chatgpt') return 'chatgpt';
    if (userEndpointConfigured() && activeProvider === 'local') return 'local';
    if (providerEnv[activeProvider]) return activeProvider;
    if (userEndpointConfigured() && configuredProviders().length === 0) return 'local';
    return configuredProviders()[0] || 'anthropic';
  }

  function laneProvider(lane) {
    if (lane === 'local') return 'local';
    return selectedByoProvider();
  }

  function localReadiness() {
    const avail = state.localAvailability;
    const availCode = avail?.reason_code;
    if (avail?.available === false) {
      return {
        status: 'blocked',
        reason: availCode || 'availability_unavailable',
        summary: avail.reason || '',
        detail: '',
      };
    }
    // An unselected provider has no Generate readiness yet. A successful
    // artifact check is enough to offer selection; activation owns runtime start.
    if (avail?.available === true && state.providers.active_lane?.lane !== 'local') {
      return {status: 'ready', reason: 'ready', summary: '', detail: ''};
    }
    const readiness = state.providers.provider_status?.local;
    if (readiness) {
      const ready = !!readiness.generate_ready;
      let issue = Array.isArray(readiness.issues) ? readiness.issues[0] : '';
      if (!ready && availCode && availCode !== 'ready') {
        issue = availCode;
      }
      return {
        status: ready ? 'ready' : 'blocked',
        reason: ready ? 'ready' : (issue || availCode || ''),
        summary: issue || avail?.reason || '',
        detail: '',
      };
    }
    return {status: '', reason: '', summary: '', detail: ''};
  }

  function localIsReady() {
    if (state.localAvailability?.available === false) return false;
    if (state.localAvailability?.available === true && state.providers.active_lane?.lane !== 'local') return true;
    const readiness = state.providers.provider_status?.local;
    return !!readiness?.generate_ready;
  }

  // Local is the selected lane and installed (the provider reports no issue), but
  // processing has not confirmed it ready yet.
  function localAwaitingConfirmation() {
    return state.providers.active_lane?.lane === 'local'
      && !localIsReady()
      && !localEndpointConfigured()
      && !localReadiness().summary;
  }

  function localUnreadyCopy() {
    if (localAwaitingConfirmation()) return window.JournalI18n.render('journal.window.thinking.window.explanation.installed.waiting.for.processing.to.confirm');
    if (!state.localAvailability) return window.JournalI18n.render('journal.window.thinking.window.explanation.checking.whether.your.journal.s.computer');
    return window.JournalI18n.render('journal.window.thinking.window.explanation.couldn.t.tell.whether.your.journal');
  }

  // What the main view's local card says when local is blocked, by reason. The
  // readiness summary it used to echo is a server phrase ("local runtime is not
  // installed") or, with local selected, a bare issue code. The card's link
  // leads to local setup, which says what to do next.
  const localLaneBlocked = {
    setup: window.JournalI18n.render('journal.window.thinking.window.explanation.not.set.up.on.your.journal'),
    ineligible: window.JournalI18n.render('journal.window.thinking.window.explanation.installed.but.it.won.t.start'),
    check: window.JournalI18n.render('journal.window.thinking.window.explanation.couldn.t.check.local.setup'),
    unhealthy: window.JournalI18n.render('journal.window.thinking.window.explanation.local.thinking.isn.t.ready.yet'),
    other: window.JournalI18n.render('journal.window.thinking.window.explanation.couldn.t.get.local.thinking.ready'),
  };

  function localLaneBlockedKind(reason) {
    if (localSetupMissingReasons.has(reason)) return 'setup';
    if (reason === 'host_ineligible') return 'ineligible';
    if (['local_probe_failed', 'gpu_probe_failed', 'availability_unavailable'].includes(reason)) return 'check';
    if (localServerUnhealthyReasons.has(reason)) return 'unhealthy';
    return 'other';
  }

  function localLaneUnreadyLine(local) {
    // Until availability arrives, readiness for an unselected local lane can
    // carry another lane's issues, so it is still checking.
    const settled = !!state.localAvailability || state.providers.active_lane?.lane === 'local';
    // A blocked state with no reason is installed and waiting for processing
    // to confirm it.
    if (local.status !== 'blocked' || !local.reason || !settled) return localUnreadyCopy();
    return localLaneBlocked[localLaneBlockedKind(local.reason)];
  }

  function localIsGpuBlocked() {
    const reason = localReadiness().reason;
    return reason === 'gpu_unavailable';
  }

  function activeLanePayload() {
    return state.providers.active_lane || {};
  }

  // Nobody has said what thinks since confidential processing went off.
  let askingLane = false;
  const laneUnknown = () => activeLanePayload().lane === 'unknown';
  const laneUnknownText = () => (askingLane
    ? window.JournalI18n.render('journal.window.thinking.copy.checking')
    : window.JournalI18n.render('journal.window.thinking.window.state.text.couldn.t.check'));

  function confidentialProvenancePresent() {
    return !!activeLanePayload().confidential_provenance_configured;
  }

  function byoKindForProvider(provider) {
    if (provider === 'local') return 'endpoint';
    if (provider === 'chatgpt') return 'chatgpt';
    return 'key';
  }

  function activeBrain() {
    const lane = state.providers.active_lane?.lane || 'none';
    const provider = state.providers.active?.provider || '';
    const byoUsable = byoIsUsable();

    if (lane === 'byo' && byoUsable) {
      return {
        kind: 'byo',
        byoKind: byoKindForProvider(provider),
        provider,
        providerLabel: providerLabel(provider),
      };
    }
    if (lane === 'local' && localIsReady()) {
      return {kind: 'local', providerLabel: window.JournalI18n.render('journal.window.thinking.provider.local')};
    }
    if (lane === 'confidential' && confidentialProvenancePresent()) {
      return {kind: 'confidential', providerLabel: window.JournalI18n.render('journal.window.thinking.window.state.text.confidential.processing')};
    }
    return {kind: 'none', providerLabel: ''};
  }

  function laneIsUsable(lane) {
    if (lane === 'byo') return byoIsUsable();
    if (lane === 'confidential') return confidentialProvenancePresent();
    if (lane === 'local') return localIsReady() && !userEndpointConfigured();
    return false;
  }

  function relativeTime(iso) {
    if (!iso) return '';
    const stamp = Date.parse(iso);
    if (Number.isNaN(stamp)) return '';
    const seconds = Math.max(0, Math.floor((Date.now() - stamp) / 1000));
    if (seconds < 60) return window.JournalI18n.render('journal.window.thinking.window.state.text.just.now');
    if (seconds < 86400) return window.relativeTime(seconds * 1000, 'journal.window.home.time.ago');
    return shortDate(iso);
  }

  function shortDate(iso) {
    if (!iso) return '';
    if (window.JournalClock?.formatInstant) {
      return window.JournalI18n.dateInSentence(window.JournalClock.formatInstant(iso, {month: 'short', day: 'numeric'}));
    }
    const date = new Date(iso);
    if (Number.isNaN(date.getTime())) return '';
    return window.JournalI18n.dateInSentence(date.toLocaleDateString(window.JournalI18n.formatLocale, {month: 'short', day: 'numeric'}));
  }

  // `unread` marks what a failed read of the status says, which holds until one succeeds.
  function buildNotice(key, { tone = '', owner = false, holdCard = false, unread = false } = {}) {
    if (!key) return null;
    const chatgptText = copy.byo_setup?.chatgpt || {};
    let text = chatgptText[key] || '';
    if (['denied', 'expired', 'unfinished'].includes(key) && chatgptText.keep_failing) {
      text = text ? `${text} ${chatgptText.keep_failing}` : chatgptText.keep_failing;
    }
    return { key, text, tone, owner, holdCard, unread };
  }

  function setChatGptNotice(key, options = {}) {
    state.chatgpt.notice = buildNotice(key, { tone: 'error', ...options });
  }

  // A failed change's notice, in the shared words when nobody knows how it ended.
  function setChatGptFailure(err, key, options) {
    if ([err?.reasonCode, err?.answered].includes('store_unavailable')) {
      setChatGptNotice('store_unavailable', options);
      return;
    }
    setChatGptNotice(key, options);
    if (err?.unsettled) state.chatgpt.notice.text = err.message;
  }

  // What the key store refused is told until a later read of the status succeeds.
  function endStoreNoticeWithARead() {
    if (state.chatgpt.notice?.key === 'store_unavailable') state.chatgpt.notice.unread = true;
  }

  // What the owner still has to know of a change that was saved.
  function chatGptRemainder(reply) {
    return [
      reply?.revoked === false && 'revoke_unconfirmed',
      reply?.saved_unlogged === true && 'saved_unlogged',
    ].filter(Boolean);
  }

  const chatGptWords = (keys) => keys.map((key) => copy.byo_setup?.chatgpt?.[key] || '').filter(Boolean).join(' ');

  function noteChatGptRemainder(reply, options) {
    const keys = chatGptRemainder(reply);
    if (!keys.length) return;
    setChatGptNotice(keys[0], { owner: true, ...options });
    state.chatgpt.notice.text = chatGptWords(keys);
  }

  // The key store that holds the sign-in can't be reached, so whether anybody
  // is signed in isn't known.
  function chatGptStoreDown() {
    return state.providers.provider_status?.chatgpt?.reason_code === 'store_unavailable';
  }

  function clearChatGptNotice(force = false) {
    if (!force && state.chatgpt.notice?.owner) return;
    state.chatgpt.notice = null;
  }

  function stopChatGptPoll() {
    state.chatgpt.pollToken = (state.chatgpt.pollToken || 0) + 1;
    if (state.chatgpt.pollTimer) {
      ctx.clearTimeout(state.chatgpt.pollTimer);
      state.chatgpt.pollTimer = null;
    }
  }

  function glanceConfirmation(laneLabel, elapsed) {
    if (!elapsed) return laneLabel;
    return window.JournalI18n.render('journal.window.thinking.glance.lane.confirmed.elapsed', [
      ['lane_label', String(laneLabel)], ['elapsed', String(elapsed)]
    ]);
  }

  function glanceFailure(laneLabel, failureDetail) {
    return window.JournalI18n.render('journal.window.thinking.glance.lane.details', [
      ['lane_label', String(laneLabel)], ['failure_detail', String(failureDetail)]
    ]);
  }

  function renderGlance() {
    return drawn(() => renderGlanceNow());
  }

  function renderGlanceNow() {
    const brain = state.providers.brain || {};
    let intro;
    let glanceState = null;
    let savedLaneAttr = null;
    let activeValue = laneUnknown() ? laneUnknownText() : brain.headline || '';

    if (brain.state === 'ready') {
      // the glance below already says thinking is ready, and this is setup
      intro = '';
    } else if (brain.reason_code === 'thinking_engine_not_chosen') {
      if (state.savedLane === 'byo') {
        glanceState = 'saved';
        savedLaneAttr = 'byo';
        activeValue = window.JournalI18n.render('journal.window.thinking.window.explanation.finish.setting.up.your.own.model');
        intro = window.JournalI18n.render('journal.window.thinking.window.explanation.finish.setting.up.your.own.model.variant2');
      } else if (state.savedLane === 'spp') {
        glanceState = 'saved';
        savedLaneAttr = 'spp';
        activeValue = window.JournalI18n.render('journal.window.thinking.window.explanation.finish.setting.up.confidential.processing');
        intro = window.JournalI18n.render('journal.window.thinking.window.explanation.finish.setting.up.confidential.processing.your');
      } else if (state.savedLane === 'local') {
        if (localCapabilityBlocked()) {
          glanceState = 'cant_run';
          savedLaneAttr = null;
          activeValue = bundledLocalUnavailable()
            ? window.JournalI18n.render('journal.window.thinking.window.explanation.local.thinking.isn.t.available.where')
            : window.JournalI18n.render('journal.window.thinking.window.explanation.your.journal.s.computer.can.t');
          intro = bundledLocalUnavailable()
            ? window.JournalI18n.render('journal.window.thinking.window.explanation.choose.another.thinking.option.your.journal')
            : window.JournalI18n.render('journal.window.thinking.window.explanation.your.journal.s.computer.can.t.variant2');
        } else {
          glanceState = 'saved';
          savedLaneAttr = 'local';
          activeValue = window.JournalI18n.render('journal.window.thinking.window.explanation.finish.setting.up.local.thinking');
          intro = window.JournalI18n.render('journal.window.thinking.window.explanation.finish.setting.up.local.thinking.your');
        }
      } else {
        glanceState = 'not_chosen';
        savedLaneAttr = null;
        activeValue = brain.headline || '';
        intro = window.JournalI18n.render('journal.window.thinking.window.explanation.choose.where.the.thinking.happens.your');
      }
    } else if (brain.progressing && ['local_artifact_not_ready', 'local_runtime_not_ready'].includes(brain.reason_code)) {
      intro = window.JournalI18n.render('journal.window.thinking.window.explanation.local.thinking.is.getting.ready.your');
    } else {
      intro = window.JournalI18n.render('journal.window.thinking.window.explanation.choose.or.check.your.model.in');
    }
    setText('thinkingIntro', intro);
    const glance = $('brainGlance');
    const glanceLabel = $('thinkingActiveLane');
    const identity = brain.identity || {};
    const evidence = brain.evidence || {};
    if (glance) {
      if (glanceState) {
        setElementData(glance, 'glanceState', 'data-glance-state', glanceState);
        if (savedLaneAttr) {
          setElementData(glance, 'savedLane', 'data-saved-lane', savedLaneAttr);
        } else {
          removeElementData(glance, 'savedLane', 'data-saved-lane');
        }
      } else {
        removeElementData(glance, 'glanceState', 'data-glance-state');
        removeElementData(glance, 'savedLane', 'data-saved-lane');
      }
      glance.classList.toggle('none', brain.state === 'unknown' && !brain.reason_code);
    }
    writeHidden(glanceLabel, false);
    setText('thinkingActiveLane', window.JournalI18n.render('journal.window.thinking.status.text.right.now'));
    setText('thinkingActiveValue', activeValue);

    renderBrainAction(brain.action || null);

    const isChatGpt = brain.identity?.provider === 'chatgpt' || (!brain.identity?.provider && state.providers.active?.provider === 'chatgpt');
    const chatgptText = copy.byo_setup?.chatgpt || {};
    const chatgptLabel = copy.provider_labels?.chatgpt || '';

    if (isChatGpt) {
      const reasonCode = brain.reason_code || '';
      const isConfigured = state.providers.provider_status?.chatgpt?.configured === true;

      setHidden('chatgptGlancePlan', true);
      setHidden('chatgptGlanceReminder', true);
      setHidden('chatgptGlanceTraining', true);
      setHidden('chatgptGlanceContinue', true);
      setHidden('chatgptGlanceUsage', true);
      setHidden('chatgptGlanceStartOver', true);
      setHidden('chatgptGlancePickOther', true);

      if (chatGptStoreDown()) {
        setText('thinkingActiveDetail', chatgptText.store_unavailable || '');
      } else if (reasonCode === 'chatgpt_usage_limit') {
        setText('thinkingActiveDetail', '');
        setHidden('chatgptGlanceUsage', false);
        setText('chatgptGlanceUsageLane', chatgptLabel);
        setText('chatgptGlanceUsageTitle', chatgptText.usage_limit_title || '');
        setText('chatgptGlanceUsageBody', chatgptText.usage_limit_body || '');
        setText('chatgptGlanceUsageManage', chatgptText.manage_usage_link || '');
        externalLink($('chatgptGlanceUsageManage'), 'https://chatgpt.com/settings/usage');
        setHidden('brainCheckAction', true);
      } else if (reasonCode === 'chatgpt_not_eligible') {
        setText('thinkingActiveDetail', chatgptText.not_eligible || '');
        setHidden('chatgptGlanceStartOver', false);
        setText('chatgptGlanceStartOver', chatgptText.start_over || '');
        setHidden('chatgptGlancePickOther', false);
        setText('chatgptGlancePickOther', chatgptText.pick_other || '');
        setHidden('brainCheckAction', true);
      } else if (reasonCode === 'chatgpt_sign_in_required') {
        setText('thinkingActiveDetail', brain.reason_text || '');
        setHidden('chatgptGlanceContinue', false);
        setText('chatgptGlanceContinueLabel', chatgptText.continue || '');
        setHidden('brainCheckAction', true);
      } else if (!isConfigured) {
        setText('thinkingActiveDetail', chatgptText.signed_out || '');
        setHidden('chatgptGlanceContinue', false);
        setText('chatgptGlanceContinueLabel', chatgptText.continue || '');
        setHidden('brainCheckAction', true);
      } else {
        if (brain.state === 'ready') {
          setText('thinkingActiveDetail', glanceConfirmation(chatgptLabel, evidence.age_text));
        } else {
          setText('thinkingActiveDetail', glanceFailure(chatgptLabel, brain.reason_text || ''));
        }
        setHidden('chatgptGlancePlan', false);
        setText('chatgptGlancePlanLabel', chatgptText.plan || '');
        setText('chatgptGlancePlanManage', chatgptText.manage_usage_link || '');
        externalLink($('chatgptGlancePlanManage'), 'https://chatgpt.com/settings/usage');
        setHidden('chatgptGlanceReminder', false);
        setText('chatgptGlanceReminder', chatgptText.reminder || '');
        setHidden('chatgptGlanceTraining', false);
        drawChatGptTraining('chatgptGlanceTraining');
      }
    } else {
      setHidden('chatgptGlancePlan', true);
      setHidden('chatgptGlanceReminder', true);
      setHidden('chatgptGlanceTraining', true);
      setHidden('chatgptGlanceContinue', true);
      setHidden('chatgptGlanceUsage', true);
      setHidden('chatgptGlanceStartOver', true);
      setHidden('chatgptGlancePickOther', true);

      if (identity.lane && identity.provider && identity.model) {
        if (brain.state === 'ready') {
          setText('thinkingActiveDetail', glanceConfirmation(window.JournalFormat.processingLane(identity.lane), evidence.age_text));
        } else {
          setText('thinkingActiveDetail', glanceFailure(window.JournalFormat.processingLane(identity.lane), brain.reason_text || ''));
        }
      } else if (identity.lane || identity.provider || identity.model) {
        setText('thinkingActiveDetail', brain.reason_text || '');
      } else {
        setText('thinkingActiveDetail', '');
      }
    }

    // A headline that names the saved choice already says what's next, so the
    // brain's "nothing chosen yet" must not sit under it.
    if (glanceState === 'saved' || glanceState === 'cant_run') {
      setText('thinkingActiveDetail', '');
    }

    const rawLane = String(identity.lane || '').trim();
    const rawProvider = String(identity.provider || '').trim();
    const rawModel = String(identity.model || '').trim();
    const laneDisplay = rawLane && rawLane !== 'none'
      ? (window.JournalFormat && typeof window.JournalFormat.processingLane === 'function'
        ? window.JournalFormat.processingLane(rawLane)
        : rawLane)
      : '';
    const providerMap = { openai: 'OpenAI', anthropic: 'Anthropic', google: 'Google', chatgpt: 'ChatGPT' };
    const providerLower = rawProvider.toLowerCase();
    const suppressProvider = !rawProvider
      || rawLane === 'spp'
      || rawLane === 'confidential'
      || rawLane === 'local'
      || rawLane === 'bundled'
      || providerLower === 'local'
      || providerLower === 'spp'
      || providerLower === rawLane.toLowerCase();
    const providerDisplay = suppressProvider
      ? ''
      : (providerMap[providerLower] || rawProvider);
    // Only the built-in model's name is ours to shorten. Any other is the
    // owner's own, shown whole: two servers can differ only before the slash.
    const modelDisplay = ['bundled', 'local'].includes(rawLane)
      ? rawModel.replace(/^[^/\s]+\//, '').replace(/\s+VLM\b/i, '').trim()
      : rawModel;
    const identityParts = [
      laneDisplay,
      providerDisplay.toLowerCase() === laneDisplay.toLowerCase() ? '' : providerDisplay,
      modelDisplay,
    ].filter(Boolean);
    const identityText = identityParts.join(' · ');
    setText('thinkingActiveIdentity', identityText);
    setHidden('thinkingIdentityDetails', !identityText);
  }

  function renderBrainAction(action) {
    const button = $('brainCheckAction');
    if (!button) return;
    // "open thinking" is for other pages; on this page it would go nowhere.
    if (!action?.label || (action.href && action.href.startsWith('/app/thinking'))) {
      writeHidden(button, true);
      button.onclick = null;
      return;
    }
    writeHidden(button, false);
    writeText(button, action.label);
    if (action.href) {
      button.onclick = () => {
        // Another view of the page opens in it where it can.
        if (!window.solRouter?.navigate?.(action.href)) window.location.href = action.href;
      };
      return;
    }
    if (action.refresh) {
      button.onclick = () => pressing(button, null, requestBrainCheck).catch((err) => {
        setMessage('thinkingActiveDetail', err.message, 'error');
      });
      return;
    }
    button.onclick = null;
  }

  async function requestBrainCheck() {
    let response;
    try {
      // This only asks for a new check and saves nothing, so it may be sent
      // again. The page asks for one by itself too, where no question belongs.
      response = await api('api/brain/check', {method: 'POST', body: '{}'});
    } catch (err) {
      // Only the journal gives a reason. Without one the reply was lost and the
      // check may still run, so its result is looked for.
      if (!err?.reasonCode && !(err?.status < 500)) followBrainCheck({newEvidence: true});
      throw err;
    }
    if (response.brain) state.providers.brain = response.brain;
    renderGlance();
    followBrainCheck({newEvidence: true});
  }

  async function refreshConfidentialReadiness() {
    readAccess();
    await requestBrainCheck();
    await refreshProviders();
  }

  function setCardActive(lane, active) {
    const card = $(`lane-${lane}`);
    if (!card) return;
    card.classList.toggle('active', active);
    writeHidden($(`${lane}ActiveTag`), !active);
  }

  function setPill(id, label, tone = '') {
    const pill = $(id);
    if (!pill) return;
    writeText(pill, label);
    pill.classList.toggle('hot', tone === 'hot');
    pill.classList.toggle('bad', tone === 'bad');
  }

  function renderConfidentialHowItWorks() {
    setText('confidentialLaneMore', copy.confidential?.more_label || '');
  }

  function confidentialCheckedLabel(attestation) {
    return relativeTime(attestation?.observed_at || '');
  }

  function renderConfidentialTrust() {
    return drawn(() => renderConfidentialTrustNow());
  }

  function renderConfidentialTrustNow() {
    const beats = copy.confidential?.setup?.trust_beats || {};
    const active = activeLanePayload();
    const attestation = active.confidential_attestation || {state: 'off'};
    const audio = confidentialAudioRender(active, attestation, copy.confidential);
    const audioKnown = confidentialAudio.known && !confidentialAudio.busy;
    // While its write is out the toggle stays drawn, busy, with the choice the
    // owner just made. What it says about where audio goes waits for the answer.
    const audioBusy = confidentialAudio.busy;
    const deferral = audioKnown ? confidentialAudioDeferralLine(active, attestation, copy.confidential) : '';
    setText('confidentialSetupHeading', beats.heading || '');
    setText('confidentialSetupSub', beats.sub || '');
    setText('confidentialTrustHeading', window.JournalI18n.render('journal.window.thinking.confidential.setup.trust.heading'));
    setText('confidentialTrustSub', '');
    setText('confidentialTrustEgress', audioKnown ? confidentialEgressLine(active, beats) : '');
    setHidden('confidentialAudioRow', audio.hidden || !(audioKnown || audioBusy));
    const audioToggle = $('confidentialAudioToggle');
    if (audioToggle) {
      audioToggle.checked = audioBusy ? confidentialAudio.choice : audioKnown && audio.on;
      writeDisabled(audioToggle, !audioKnown && !audioBusy);
      if (SolFocus.isBusy(audioToggle) !== audioBusy) SolFocus.setBusy(audioToggle, audioBusy);
    }
    setText('confidentialAudioLabel', audio.label);
    setText('confidentialAudioDescription', audioBusy ? '' : audio.description);
    setText('confidentialAudioNote', audio.note);
    setText('confidentialAudioDeferral', deferral);
    setHidden('confidentialAudioDeferral', !deferral);
    setText('confidentialTrustClaims', beats.claims || '');
    setText('confidentialTrustFailClosed', beats.attestation || '');
    setText('confidentialTrustSubstrate', beats.substrate || '');
    setText('confidentialTrustEarlyAccess', copy.confidential?.lane_detail?.early_access || '');
    const showEarlyAccess = confidentialOffered(attestation) && activeBrain().kind !== 'confidential';
    setHidden('confidentialTrustEarlyAccess', !showEarlyAccess);
  }

  function renderConfidentialCard() {
    const active = activeLanePayload();
    const lane = laneCopy('confidential');
    const attestation = active.confidential_attestation || {state: 'off'};
    const operation = active.confidential_operation;
    const confidentialCopy = copy.confidential || {};
    const checked = confidentialCheckedLabel(attestation);
    const rendered = confidentialAttestationRender(attestation, confidentialCopy, checked);
    const operationRendered = confidentialOperationRender(operation, confidentialCopy);
    const operationActive = !!operation && !confidentialOperationIsTerminal(operation);

    setCardActive('confidential', activeBrain().kind === 'confidential');
    const card = $('lane-confidential');
    if (card) card.classList.toggle('greyed', !confidentialOffered(attestation));
    if (!confidentialOffered(attestation)) {
      setPill('confidentialLanePill', rendered.pill, rendered.tone);
      setText('confidentialLaneDescription', rendered.message);
      setText('confidentialLaneStatus', active.confidential_provenance_configured ? window.JournalI18n.render('journal.window.thinking.status.text.manage') : '');
      setHidden('confidentialLaneStatus', !active.confidential_provenance_configured);
      return;
    }
    setHidden('confidentialLaneStatus', false);
    // The service refusing this sign-in outranks a passing hardware check: the card says
    // access ended, and the way back is one tap in (manage).
    const accessEnded = !operationActive
      && activeBrain().kind === 'confidential'
      && (state.access?.state === 'ended' || state.access?.state === 'credential_unknown');
    const accessLine = state.access?.state === 'ended'
      ? confidentialCopy.access_ended || ''
      : confidentialCopy.credential_unknown || '';
    setPill(
      'confidentialLanePill',
      operationActive ? operation.phase || '' : accessEnded ? window.JournalI18n.render('journal.window.thinking.window.state.text.not.active') : rendered.pill,
      operationActive ? '' : accessEnded ? 'bad' : rendered.tone,
    );
    setText(
      'confidentialLaneDescription',
      accessEnded ? accessLine : operationRendered.message || rendered.message || lane.description || '',
    );
    setText(
      'confidentialLaneStatus',
      operationActive
        ? window.JournalI18n.render('journal.window.thinking.status.text.continue.in.browser')
        : attestation.state === 'off'
          ? confidentialCopy.actions?.off || ''
          : rendered.recheck
            ? confidentialCopy.actions?.recheck || ''
            : window.JournalI18n.render('journal.window.thinking.status.text.manage'),
    );
  }

  function renderConfidentialSetup() {
    renderConfidentialTrust();
    const active = activeLanePayload();
    const attestation = active.confidential_attestation || {state: 'off'};
    const operation = active.confidential_operation;
    const configured = !!active.confidential_provenance_configured;
    const confidentialCopy = copy.confidential || {};
    const checked = confidentialCheckedLabel(attestation);
    const rendered = confidentialAttestationRender(attestation, confidentialCopy, checked);
    const lines = confidentialSetupOperationLines(operation, confidentialCopy, rendered.message);
    const operationActive = !!operation && !confidentialOperationIsTerminal(operation);
    const phase = operation?.phase || '';

    setText('confidentialSetupTitle', window.JournalI18n.render('journal.window.thinking.confidential.setup.status.heading'));
    setPill(
      'confidentialSetupPill',
      operationActive ? phase : rendered.pill,
      operationActive ? '' : rendered.tone,
    );
    setText('confidentialSetupState', lines.state);
    setText('confidentialSetupMeta', confidentialSetupMetaLine(attestation, checked));

    if (phase === 'subscribing' || phase === 'journal_limit') {
      setLink(
        'confidentialLaneOperationLink',
        operation?.subscribe_url || '',
        confidentialCopy.portal_link || '',
      );
    } else if (activeBrain().kind === 'confidential' && confidentialOperationIsTerminal(operation)) {
      if (state.access?.state === 'ended') {
        lines.operation = confidentialCopy.access_ended || '';
        setLink(
          'confidentialLaneOperationLink',
          state.access.subscribe_url || '',
          confidentialCopy.portal_link || '',
        );
      } else if (state.access?.state === 'credential_unknown') {
        lines.operation = confidentialCopy.credential_unknown || '';
        setLink('confidentialLaneOperationLink', '', '');
      } else {
        setLink('confidentialLaneOperationLink', '', '');
      }
    } else if (phase === 'starting' || phase === 'waiting') {
      setLink(
        'confidentialLaneOperationLink',
        operation?.portal_url || '',
        window.JournalI18n.render('journal.window.thinking.window.state.text.continue.in.browser'),
      );
    } else {
      setLink('confidentialLaneOperationLink', '', '');
    }

    setMessage(
      'confidentialLaneOperation',
      state.confidentialError || lines.operation,
      state.confidentialError ? 'error' : lines.operationTone,
    );
    setText('confidentialNotice', lines.notice.text);
    setHidden('confidentialNotice', lines.notice.hidden);
    const offered = confidentialOffered(attestation);
    setButtonState('confidentialEnable', offered && !configured && !operationActive, operationActive);
    setButtonText('confidentialEnable', confidentialCopy.actions?.off || '');
    setButtonState('confidentialDisable', configured, operationActive || !configured);
    setButtonText('confidentialDisable', confidentialCopy.actions?.enabled || '');
    setButtonState('confidentialRecheck', configured && rendered.recheck, operationActive);
    setButtonText('confidentialRecheck', confidentialCopy.actions?.recheck || '');
  }

  function bundledLocalUnavailable() {
    return state.hostCapabilities?.bundled_local_thinking === false;
  }

  function isPressureDismissed(fingerprint) {
    if (!fingerprint) return false;
    if (state.dismissedPressure.has(fingerprint)) return true;
    try {
      return window.localStorage?.getItem(PRESSURE_DISMISS_STORAGE_KEY) === fingerprint;
    } catch (_err) {
      return false;
    }
  }

  function dismissPressure(fingerprint) {
    if (!fingerprint) return;
    state.dismissedPressure.add(fingerprint);
    try {
      window.localStorage?.setItem(PRESSURE_DISMISS_STORAGE_KEY, fingerprint);
    } catch (_err) {}
    renderPressureBanner();
  }

  function renderPressureBanner() {
    const banner = $('thinkingPressureBanner');
    if (!banner) return;
    const p = state.pressure;
    if (!p || !p.kind || !p.fingerprint || isPressureDismissed(p.fingerprint)) {
      writeHidden(banner, true);
      return;
    }
    const primary = $('thinkingPressurePrimary');
    const secondary = $('thinkingPressureSecondary');
    const tertiary = $('thinkingPressureTertiary');
    if (p.kind === 'stt_memory_hold') {
      setText('thinkingPressureHeading', window.JournalI18n.render('journal.window.thinking.pressure.stt.heading'));
      const body = p.stt_floor_gb && p.stt_available_gb
        ? window.JournalI18n.render('journal.window.thinking.pressure.stt.body.measured', [
          ['floor', String(p.stt_floor_gb)],
          ['available', String(p.stt_available_gb)],
        ])
        : window.JournalI18n.render('journal.window.thinking.pressure.stt.body.fallback');
      setText('thinkingPressureBody', body);
      writeText(primary, window.JournalI18n.render('journal.window.thinking.pressure.stt.primary'));
      writeAttr(primary, 'data-pressure-action', 'confidential');
      writeHidden(primary, false);
      writeText(secondary, window.JournalI18n.render('journal.window.thinking.pressure.stt.secondary'));
      writeAttr(secondary, 'data-pressure-action', 'spare-computer');
      writeHidden(secondary, false);
      writeHidden(tertiary, true);
      writeHidden(banner, false);
      return;
    }
    if (p.kind === 'local_thinking_pressure') {
      setText('thinkingPressureHeading', window.JournalI18n.render('journal.window.thinking.pressure.local.heading'));
      const bodyKey = p.cause === 'gpu-allocation-failed'
        ? 'journal.window.thinking.pressure.local.body.gpu'
        : 'journal.window.thinking.pressure.local.body';
      setText('thinkingPressureBody', window.JournalI18n.render(bodyKey));
      writeText(primary, window.JournalI18n.render('journal.window.thinking.pressure.local.primary'));
      writeAttr(primary, 'data-pressure-action', 'schedule-off-hours');
      writeHidden(primary, false);
      writeText(secondary, window.JournalI18n.render('journal.window.thinking.pressure.local.secondary'));
      writeAttr(secondary, 'data-pressure-action', 'byo');
      writeHidden(secondary, false);
      writeText(tertiary, window.JournalI18n.render('journal.window.thinking.pressure.local.tertiary'));
      writeAttr(tertiary, 'data-pressure-action', 'spare-computer');
      writeHidden(tertiary, false);
      writeHidden(banner, false);
      return;
    }
    writeHidden(banner, true);
  }

  function localScheduleChipText(schedule) {
    if (!schedule || typeof schedule.mode !== 'string') return '';
    if (schedule.mode !== 'deferred') {
      return window.JournalI18n.render('journal.window.thinking.lane.schedule.realtime');
    }
    if (schedule.status?.no_active_condition === true) {
      return window.JournalI18n.render('journal.window.thinking.lane.schedule.paused');
    }
    if (schedule.gate?.time_window?.enabled === true) {
      return window.JournalI18n.render('journal.window.thinking.lane.schedule.window', [
        ['start', String(schedule.gate.time_window.start || '02:00')],
        ['end', String(schedule.gate.time_window.end || '06:00')],
      ]);
    }
    return window.JournalI18n.render('journal.window.thinking.lane.schedule.display');
  }

  function renderMainLanes() {
    return drawn(() => renderMainLanesNow());
  }

  function renderMainLanesNow() {
    renderPressureBanner();
    const brain = activeBrain();
    const localLane = laneCopy('local');
    const confidentialLane = laneCopy('confidential');
    const byoLane = laneCopy('byo');
    setText('localLaneTitle', laneDisplayLabel(localLane));
    setText('confidentialLaneTitle', laneDisplayLabel(confidentialLane));
    setText('byoLaneTitle', laneDisplayLabel(byoLane));
    const local = localReadiness();
    const localCard = $('lane-local');
    const localActive = brain.kind === 'local';
    const capabilityBlocked = localCapabilityBlocked();
    const capabilityUnknown = localCapabilityRefusedUnknown();
    const gpuBlocked = !capabilityBlocked && localIsGpuBlocked();
    const endpointOverride = localEndpointConfigured();
    const userEndpointOverride = userEndpointConfigured();
    const confidentialActive = state.providers.active_lane?.lane === 'confidential';
    const notInUse = laneUnknown() ? laneUnknownText() : window.JournalI18n.render('journal.window.thinking.status.off');
    const forkHintEl = $('forkHint');
    if (laneUnknown()) {
      setText('forkHint', '');
    } else if (brain.kind !== 'none') {
      setText('forkHint', window.JournalI18n.render('journal.window.thinking.status.text.one.at.a.time.the.one'));
      setElementData(forkHintEl, 'forkHint', 'data-fork-hint', 'active');
    } else if (capabilityBlocked || capabilityUnknown || gpuBlocked) {
      setText('forkHint', window.JournalI18n.render('journal.window.thinking.status.text.pick.one.of.these.or.choose'));
      setElementData(forkHintEl, 'forkHint', 'data-fork-hint', 'no-local');
    } else {
      setText('forkHint', window.JournalI18n.render('journal.window.thinking.status.text.pick.one.use.local.when.it'));
      setElementData(forkHintEl, 'forkHint', 'data-fork-hint', 'local-ready');
    }
    // A computer that can't run local thinking gets a plain card saying so,
    // in place of a local option it could never pick.
    setHidden('localCantRun', bundledLocalUnavailable() || !(gpuBlocked && !localActive));
    setCardActive('local', localActive);
    $('localLaneStatus')?.removeAttribute('data-tone');
    if (localCard) {
      writeHidden(localCard, bundledLocalUnavailable() || (gpuBlocked && !localActive));
      localCard.classList.toggle('greyed', userEndpointOverride);
      writeAttr(localCard, 'aria-disabled', 'false');
    }
    if (capabilityBlocked) {
      setPill('localLanePill', window.JournalI18n.render('journal.window.thinking.copy.unavailable'));
      const desc = $('localLaneDescription');
      if (desc) {
        setLocalReason(desc, state.localCapability?.detail || '');
      }
      setText('localLaneStatus', '');
      if (localCard) {
        removeElementData(localCard, 'openView', 'data-open-view');
      }
    } else if (capabilityUnknown) {
      const copyUnknown = localCopy();
      setPill('localLanePill', copyUnknown.pill);
      const desc = $('localLaneDescription');
      if (desc) {
        clearLocalReason(desc);
        setText('localLaneDescription', copyUnknown.sub || '');
      }
      setText('localLaneStatus', '');
      if (localCard) {
        removeElementData(localCard, 'openView', 'data-open-view');
      }
    } else {
      const desc = $('localLaneDescription');
      if (desc) {
        clearLocalReason(desc);
      }
      if (localCard) {
        setElementData(localCard, 'openView', 'data-open-view', 'local-setup');
      }
      if (localActive) {
        setPill('localLanePill', window.JournalI18n.render('journal.window.thinking.copy.active'), 'hot');
        setText('localLaneDescription', localLane.description || '');
        setText('localLaneStatus', window.JournalI18n.render('journal.window.thinking.status.text.manage'));
      } else if (confidentialActive && endpointOverride) {
        setPill('localLanePill', notInUse);
        setText('localLaneDescription', window.JournalI18n.render('journal.window.thinking.status.text.not.in.use.while.confidential.processing'));
        setText('localLaneStatus', local.status === 'ready'
          ? window.JournalI18n.render('journal.window.thinking.status.text.turn.on.local')
          : window.JournalI18n.render('journal.window.thinking.status.text.set.up.the.bundled.model'));
      } else if (userEndpointOverride) {
        setPill('localLanePill', window.JournalI18n.render('journal.window.thinking.local.status.endpoint'));
        setText('localLaneDescription', window.JournalI18n.render('journal.window.thinking.status.text.not.in.use.while.your.own'));
        setText('localLaneStatus', window.JournalI18n.render('journal.window.thinking.status.text.set.up.the.bundled.model'));
      } else if (gpuBlocked) {
        setPill('localLanePill', window.JournalI18n.render('journal.window.thinking.copy.unavailable'), 'bad');
        const desc = $('localLaneDescription');
        drawPart(desc, ['gpu'], () => {
          desc.textContent = window.JournalI18n.render('journal.window.thinking.local.hardware.gpu.required') + ' ';
          const link = document.createElement('a');
          link.className = 'textlink';
          link.href = 'https://support.solstone.app/kb/solstone-memory-and-local-models';
          link.target = '_blank';
          link.rel = 'noopener noreferrer';
          link.textContent = window.JournalI18n.render('journal.window.thinking.visible.text.minimum.requirements');
          desc.appendChild(link);
        });
        setText('localLaneStatus', window.JournalI18n.render('journal.window.thinking.status.text.not.available'));
      } else if (local.status === 'ready') {
        setPill('localLanePill', notInUse);
        setText('localLaneDescription', localLane.description || '');
        setText('localLaneStatus', window.JournalI18n.render('journal.window.thinking.status.text.turn.on.local'));
      } else if (installIsInFlight(state.install)) {
        // Mid-download is setup under way; "not set up" with "set up →" would
        // read as if nothing had started.
        setPill('localLanePill', notInUse);
        setText('localLaneDescription', window.JournalI18n.render('journal.window.thinking.status.text.downloading.the.local.model'));
        setText('localLaneStatus', window.JournalI18n.render('journal.window.thinking.status.text.details'));
      } else {
        setPill('localLanePill', localAwaitingConfirmation() ? window.JournalI18n.render('journal.window.thinking.window.state.text.not.ready') : notInUse);
        setText('localLaneDescription', localLaneUnreadyLine(local));
        setText('localLaneStatus', localAwaitingConfirmation() ? window.JournalI18n.render('journal.window.thinking.status.text.details') : window.JournalI18n.render('journal.window.thinking.status.text.set.up'));
      }
    }

    const showLocalScheduleChip = !bundledLocalUnavailable()
      && !capabilityBlocked
      && !capabilityUnknown
      && !gpuBlocked
      && !endpointOverride
      && Boolean(state.schedule && typeof state.schedule.mode === 'string');
    setHidden('localLaneScheduleChip', !showLocalScheduleChip);
    if (showLocalScheduleChip) {
      setText('localLaneScheduleChip', localScheduleChipText(state.schedule));
    }

    renderConfidentialCard();
    renderConfidentialOffReceipt();
    renderConfidentialHowItWorks();

    const configured = configuredProviders();
    const activeByo = brain.kind === 'byo';
    const byoProvider = activeByo ? brain.provider : configured[0] || defaultByoProvider();
    const chatgptText = copy.byo_setup?.chatgpt || {};
    const chatgptSignedIn = state.chatgpt.status?.signed_in === true;
    const activeChatGpt = activeByo && (brain.byoKind === 'chatgpt' || brain.provider === 'chatgpt');
    const activeOtherByo = activeByo && !activeChatGpt;
    const chatgptContinueLabel = chatgptText.continue || window.JournalI18n.render('journal.window.thinking.copy.continue.with.chatgpt');
    const chatgptReminder = chatgptText.reminder || window.JournalI18n.render('journal.window.thinking.copy.openai.will.see.the.parts.of');
    const chatgptPlanLabel = chatgptText.plan || window.JournalI18n.render('journal.window.thinking.copy.using.chatgpt.plan');
    const chatgptManageLink = chatgptText.manage_usage_link || window.JournalI18n.render('journal.window.thinking.copy.manage.usage.variant2');
    const showLaneChatGptQuickstart = !chatgptSignedIn && !activeOtherByo && !chatGptStoreDown() && Boolean(chatgptContinueLabel);
    const showLaneChatGptPlan = activeChatGpt && state.providers.provider_status?.chatgpt?.configured === true;
    setHidden('byoLaneChatGptQuickstart', !showLaneChatGptQuickstart);
    if (showLaneChatGptQuickstart) {
      setText('byoLaneChatGptContinueLabel', chatgptContinueLabel);
      setText('byoLaneChatGptReminder', chatgptReminder);
      drawChatGptTraining('byoLaneChatGptTraining');
    }
    setHidden('byoLaneChatGptPlan', !showLaneChatGptPlan);
    if (showLaneChatGptPlan) {
      setText('byoLaneChatGptPlanLabel', chatgptPlanLabel);
      setText('byoLaneChatGptManage', chatgptManageLink);
      externalLink($('byoLaneChatGptManage'), 'https://chatgpt.com/settings/usage');
    }
    setCardActive('byo', activeByo);
    setPill('byoLanePill', activeByo ? window.JournalI18n.render('journal.window.thinking.status.active') : notInUse, activeByo ? 'hot' : '');
    setText('byoLaneDescription', byoLane.description || '');
    if (activeByo) {
      if (brain.byoKind === 'endpoint') {
        setText('byoLaneStatus', window.JournalI18n.render('journal.window.thinking.status.text.using.endpoint.manage'));
      } else if (brain.byoKind === 'chatgpt' || brain.provider === 'chatgpt') {
        const isConfigured = state.providers.provider_status?.chatgpt?.configured === true || chatGptStoreDown();
        setText('byoLaneStatus', isConfigured ? (copy.byo_setup?.chatgpt?.lane_signed_in || '') : (copy.byo_setup?.chatgpt?.lane_signed_out || ''));
      } else {
        setText('byoLaneStatus', window.JournalI18n.render('journal.window.thinking.keys.in.use.manage', [['provider_name', String(providerLabel(byoProvider))]]));
      }
    } else if (userEndpointOverride) {
      setText('byoLaneStatus', window.JournalI18n.render('journal.window.thinking.status.text.manage.endpoint'));
    } else if (byoProvider === 'chatgpt') {
      const isConfigured = state.providers.provider_status?.chatgpt?.configured === true;
      setText('byoLaneStatus', isConfigured ? (copy.byo_setup?.chatgpt?.lane_signed_in || '') : (copy.byo_setup?.chatgpt?.lane_signed_out || ''));
    } else if (configured.length > 0) {
      setText('byoLaneStatus', window.JournalI18n.render('journal.window.thinking.keys.manage.provider', [['provider_name', String(providerLabel(byoProvider))]]));
    } else {
      setText('byoLaneStatus', window.JournalI18n.render('journal.window.thinking.status.text.add.a.key.or.endpoint'));
    }
  }

  function setSelectedByoProvider(provider) {
    const next = provider || defaultByoProvider();
    if (next !== state.selectedByoProvider) {
      setHidden('byoClearKeyConfirm', true);
      leaveByoPresses();
    }
    state.selectedByoProvider = next;
    const select = $('byoProvider');
    if (select) select.value = state.selectedByoProvider;
  }

  function setByoModelResolutionTargets(targets) {
    state.byoModelResolutionTargets = Array.isArray(targets)
      ? targets.filter((target) => typeof target === 'string'
        && (target !== 'confidential_prior' || state.providers.active_lane?.lane === 'confidential'))
      : [];
  }

  function clearByoModelResolutionTargets() {
    state.byoModelResolutionTargets = [];
  }

  function resetByoDraft() {
    state.byoSelectedModel = '';
    typed.delete('byoModelInput');
  }

  function changeByoProvider(provider) {
    state.byoKeyFailure = null;
    clearByoModelResolutionTargets();
    setSelectedByoProvider(provider);
    resetByoDraft();
    const keyInput = $('byoKeyInput');
    if (keyInput) keyInput.value = '';
    const modelInput = $('byoModelInput');
    if (modelInput) modelInput.value = '';
    const selected = selectedByoProvider();
    const validation = effectiveKeyValidation(selected);
    const mode = byoEntryMode(selected, validation);
    if (mode === 'model') state.byoSelectedModel = preselectByoModel(selected, state.providers);
    if (selected === 'chatgpt') {
      state.byoMode = 'chatgpt';
      if (state.chatgpt.status?.signed_in && state.chatgpt.models.length === 0) {
        loadChatGptModels().catch(() => {});
      }
    } else {
      state.byoMode = mode;
    }
    renderByo();
    renderMainLanes();
  }

  function syncKeyValidationFromProviders(providers) {
    const incoming = providers?.key_validation;
    if (!incoming || typeof incoming !== 'object') return;
    if (!state.keys || typeof state.keys !== 'object') state.keys = {};
    const current = state.keys.key_validation && typeof state.keys.key_validation === 'object'
      ? {...state.keys.key_validation}
      : {};
    for (const [provider, nextEntry] of Object.entries(incoming)) {
      if (!nextEntry || typeof nextEntry !== 'object') continue;
      const curEntry = current[provider];
      const nextTs = Date.parse(nextEntry.timestamp || '');
      const curTs = Date.parse(curEntry?.timestamp || '');
      if (!curEntry || (Number.isFinite(nextTs) && (!Number.isFinite(curTs) || nextTs >= curTs))) {
        current[provider] = nextEntry;
        const override = state.byoKeyOverride?.[provider];
        if (override && (nextEntry.timestamp ?? null) !== override.serverValidationTimestamp) {
          delete state.byoKeyOverride[provider];
        }
      }
    }
    state.keys.key_validation = current;
  }

  function applyProvidersState(providers) {
    const was = activeBrain().kind;
    state.providers = providers || {};
    syncKeyValidationFromProviders(state.providers);
    // What was heard of a subscription goes when it stops thinking here, on
    // this page or somewhere else, and is asked for once it starts.
    const now = activeBrain().kind;
    if (now === was) return;
    forgetAccess();
    if (now === 'confidential') readAccess();
  }

  function effectiveKeyValidation(provider) {
    const stored = state.keys.key_validation?.[provider];
    const override = state.byoKeyOverride?.[provider];
    if (override && override.serverValidationTimestamp === (stored?.timestamp ?? null)) {
      return {valid: false, reason_code: override.reasonCode};
    }
    return stored;
  }

  function byoKeyQuotaExhausted(provider, validation) {
    if (!provider || !providerEnv[provider]) return false;
    const currentModel = String(state.byoSelectedModel || preselectByoModel(provider, state.providers) || '').trim();
    const verified = state.byoModelVerified?.[provider];
    const brain = state.providers?.brain;
    const activeProvider = state.providers?.active?.provider || '';
    const brainObserved = brain?.evidence?.observed_at ?? null;
    if (validation?.probe_reason_code === 'provider_quota_exceeded') {
      const validationTs = Date.parse(validation.timestamp || '');
      const brainTs = Date.parse(brainObserved || '');
      const readyBrainSupersedes = activeProvider === provider
        && brain?.state === 'ready'
        && Number.isFinite(brainTs)
        && Number.isFinite(validationTs)
        && brainTs > validationTs;
      const verifiedModelSupersedes = Boolean(
        verified
        && currentModel
        && verified.model === currentModel
        && verified.validationTimestamp === (validation.timestamp ?? null),
      );
      if (!readyBrainSupersedes && !verifiedModelSupersedes) return true;
    }
    const status = state.byoModelStatus?.[provider];
    if (
      status?.kind === 'reason'
      && status.reasonCode === 'provider_quota_exceeded'
      && (!currentModel || status.model === currentModel)
    ) {
      return true;
    }
    if (
      activeProvider === provider
      && brain?.state === 'unhealthy'
      && brain?.reason_code === 'provider_quota_exceeded'
    ) {
      const verifiedSameBrain = Boolean(
        verified
        && verified.brainObservedAt !== null
        && verified.brainObservedAt === brainObserved
        && currentModel
        && verified.model === currentModel,
      );
      if (!verifiedSameBrain) return true;
    }
    return false;
  }

  function byoKeyCheckResult(providerName, timestamp) {
    const args = [['provider_name', String(providerName)]];
    if (typeof timestamp !== 'string' || !Number.isFinite(Date.parse(timestamp))) {
      return window.JournalI18n.render('journal.window.thinking.keys.worked.undated', args);
    }
    const options = {year: 'numeric', month: 'short', day: 'numeric'};
    const checked = window.JournalClock?.formatInstant
      ? window.JournalClock.formatInstant(timestamp, options)
      : new Date(timestamp).toLocaleDateString(window.JournalI18n.formatLocale, options);
    return window.JournalI18n.render('journal.window.thinking.keys.worked.date', [...args, ['checked_at', checked]]);
  }

  function renderByoModelPanel(provider, validation, byoText) {
    const providerName = providerLabel(provider);

    const checkstripText = byoKeyQuotaExhausted(provider, validation)
      ? window.JournalI18n.render('journal.window.thinking.keys.reason.quota', [['provider_name', String(providerName)]])
      : byoKeyCheckResult(providerName, validation?.timestamp);
    setText('byoKeyCheckstripText', checkstripText);
    setButtonText('byoCheckAgain', byoText.check_again || '');
    setText('byoModelHeading', byoText.model_heading || '');
    setText('byoModelSub', window.JournalI18n.render('journal.window.thinking.keys.model.provider.instructions', [['provider_name', String(providerName)]]));
    setText('byoModelInputLabel', byoText.model_label || '');
    setButtonText('byoDifferentKey', byoText.use_different_key || '');

    const modelInput = $('byoModelInput');
    if (modelInput && document.activeElement !== modelInput) {
      modelInput.value = state.byoSelectedModel;
    }
    const saveCopy = state.byoModelResolutionTargets.includes('confidential_prior')
      ? byoText.model_save_restore
      : byoText.model_save;
    setButtonText('byoModelSave', saveCopy || '');
    writeDisabled($('byoModelSave'), !String(state.byoSelectedModel || '').trim());
  }

  function renderChatGptCard(chatgptText) {
    const card = $('prov-chatgpt');
    if (!card) return;
    const picked = selectedByoProvider() === 'chatgpt';
    card.classList.toggle('active', picked);
    card.classList.toggle('greyed', false);
    setText('chatgptCardTitle', copy.provider_labels?.chatgpt || '');
    const pill = $('prov-chatgpt-pill');
    if (pill) {
      writeText(pill, picked
        ? 'selected'
        : (state.chatgpt.status?.signed_in ? (chatgptText.pill_signed_in || '') : 'pick'));
      pill.classList.toggle('hot', picked);
    }
    setText('chatgptCardBody', chatgptText.card_body || '');
    setText('chatgptCardReminder', chatgptText.reminder || '');
    drawChatGptTraining('chatgptCardTraining');
    writeMessage($('chatgptCardStatus'), state.chatgpt.notice?.text || '', state.chatgpt.notice?.tone || '');
    const signedIn = !!state.chatgpt.status?.signed_in;
    setHidden('chatgptCardManage', !signedIn);
    setButtonText('chatgptCardManage', chatgptText.manage || '');
    setHidden('chatgptCardContinue', signedIn);
    setText('chatgptCardContinueLabel', chatgptText.continue || '');
    const startOverKeys = [
      'denied',
      'expired',
      'unfinished',
      'account_mismatch',
      'registration_refused',
      'storage',
      'plan_usage_not_granted',
      'sign_out_failed',
    ];
    const showStartOver = !signedIn && startOverKeys.includes(state.chatgpt.notice?.key);
    setHidden('chatgptCardStartOver', !showStartOver);
    setButtonText('chatgptCardStartOver', chatgptText.start_over || '');
  }

  function renderChatGptPending(chatgptText) {
    const automaticReturn = state.chatgpt.attempt?.brokered === true
      || window.solstoneOAuthBroker?.isSameMachineBrowser();
    setText('chatgptPendingHeading', chatgptText.pending_heading || '');
    setText('chatgptPendingSub', chatgptText.pending_sub || '');
    setHidden('chatgptPendingSub', !automaticReturn);
    const pendingNotice = [state.chatgpt.pendingNotice, state.chatgpt.attempt?.unsettled].filter(Boolean).join('\n');
    setText('chatgptPendingNotice', pendingNotice);
    setHidden('chatgptPendingNotice', !pendingNotice);
    const liveStatusKey = state.chatgpt.liveStatus || 'pending_status';
    setText('chatgptPendingStatus', chatgptText[liveStatusKey] || '');
    setButtonText('chatgptReopen', chatgptText.reopen || '');
    setButtonText('chatgptCancel', chatgptText.cancel || '');
    setText('chatgptFallbackHeading', chatgptText.fallback_heading || '');
    setHidden('chatgptFallbackHeading', !automaticReturn);
    setText('chatgptFallbackExplanation', chatgptText.fallback_explanation || '');
    setText('chatgptAddressLabel', chatgptText.address_label || '');
    setButtonText('chatgptFinish', chatgptText.finish || '');
  }

  function renderChatGptPanel(chatgptText) {
    const email = state.chatgpt.status?.email;
    setText(
      'chatgptStrip',
      email ? window.JournalI18n.render('journal.window.thinking.chatgpt.account.signed.in', [['account_email', String(email)]]) : chatgptText.strip_no_email || '',
    );
    setButtonText('chatgptSignOut', chatgptText.sign_out || '');
    setText('chatgptModelHeading', chatgptText.model_heading || '');
    setText('chatgptModelSub', chatgptText.model_sub || '');

    const choices = $('chatgptModelChoices');
    drawPart(choices, state.chatgpt.models.map((model) => [model.slug, model.display_name || '']), () => {
      choices.replaceChildren();
      for (const model of state.chatgpt.models) {
        const label = document.createElement('label');
        const input = document.createElement('input');
        input.type = 'radio';
        input.name = 'chatgptModel';
        input.value = model.slug;
        input.checked = state.chatgpt.selectedModel === model.slug;
        input.addEventListener('change', () => {
          state.chatgpt.selectedModel = model.slug;
          renderByo();
        });
        const name = document.createElement('span');
        name.textContent = model.display_name || model.slug;
        label.append(input, name);
        if (model.display_name) {
          const slug = document.createElement('span');
          slug.className = 'chatgpt-model-slug';
          slug.textContent = model.slug;
          label.append(slug);
        }
        choices.appendChild(label);
      }
    });

    // The picked model can change without the list changing.
    choices?.querySelectorAll('input[name="chatgptModel"]').forEach((input) => {
      input.checked = state.chatgpt.selectedModel === input.value;
    });

    writeMessage($('chatgptModelStatus'), state.chatgpt.notice?.text || '', state.chatgpt.notice?.tone || '');

    setHidden('chatgptPlanRow', state.providers?.active?.provider !== 'chatgpt');
    setText('chatgptPanelPlanLabel', chatgptText.plan || '');
    setText('chatgptPanelManageUsage', chatgptText.manage_usage_link || '');
    externalLink($('chatgptPanelManageUsage'), 'https://chatgpt.com/settings/usage');
    setText('chatgptPanelReminder', chatgptText.reminder || '');
    drawChatGptTraining('chatgptPanelTraining');
    setButtonText('chatgptUseModel', chatgptText.model_save || '');
    writeDisabled($('chatgptUseModel'), !state.chatgpt.selectedModel);
    setButtonText('chatgptPanelStartOver', chatgptText.start_over || '');
    setButtonText('chatgptPickOther', chatgptText.pick_other || '');
    setHidden('chatgptPickOther', state.chatgpt.notice?.key !== 'not_eligible');
  }

  // The GPT card connects to OpenAI only. Its body names that and links any
  // other OpenAI-compatible provider to the endpoint form, where it belongs.
  function renderOpenaiCardDescription(byoText) {
    const desc = $('prov-openai-desc');
    if (!desc) return;
    drawPart(desc, [byoText.chooser_endpoint || ''], () => {
      const link = document.createElement('button');
      link.type = 'button';
      link.className = 'laneinline';
      link.textContent = byoText.chooser_endpoint || '';
      link.addEventListener('click', () => $('byoModeEndpoint')?.click());
      desc.replaceChildren(...window.JournalI18n.renderMarkup('journal.window.thinking.keys.openai.endpoint.option', [],
        { fixed: { endpoint_button: link } }));
    });
  }

  function renderByo() {
    return drawn(() => renderByoNow());
  }

  // The agreement is with the company, so the sentence names it, not its model.
  function drawByoTerms(el, provider, byoText) {
    const company = mapValue(RUN_PROVIDER_LABELS, provider) || providerLabel(provider);
    drawPart(el, [provider, company, byoText.terms_link || ''], () => {
      const link = document.createElement('a');
      link.className = 'textlink';
      link.href = providerTerms[provider] || providerTerms.anthropic;
      link.target = '_blank';
      link.rel = 'noopener noreferrer';
      link.textContent = byoText.terms_link || '';
      el.replaceChildren(...window.JournalI18n.renderMarkup('journal.window.thinking.keys.provider.processing.terms', [
        ['provider_name', company]
      ], { fixed: { terms_link: link } }));
    });
  }

  // Drawn wherever the ChatGPT visibility reminder is: seeing the content and
  // being able to train on it are two different things to an owner.
  function drawChatGptTraining(id) {
    const el = $(id);
    drawPart(el, [id], () => {
      const link = document.createElement('a');
      link.className = 'textlink';
      link.href = 'https://chatgpt.com/settings/data-controls';
      link.target = '_blank';
      link.rel = 'noopener noreferrer';
      el.replaceChildren(...window.JournalI18n.renderMarkup('journal.window.thinking.chatgpt.training', [], { elements: { controls: link } }));
    });
  }

  function renderByoNow() {
    if (!state.selectedByoProvider) setSelectedByoProvider(defaultByoProvider());
    const byoText = copy.byo_setup || {};
    const chatgptText = byoText.chatgpt || {};
    const provider = selectedByoProvider();
    const validation = effectiveKeyValidation(provider);
    const configured = !!state.keys.api_keys?.[provider];
    let mode = state.byoMode;
    if (mode === 'model' && !byoModelStepAllowed(provider, validation)) {
      resetByoDraft();
      mode = 'paste';
      state.byoMode = mode;
    }
    const endpointMode = mode === 'endpoint';
    const pickMode = mode === 'pick';
    const pasteMode = mode === 'paste';
    const modelMode = mode === 'model';
    const chatgptMode = mode === 'chatgpt';

    setText('byoSetupTitle', activeLaneLabel('byo'));
    setText('byoIntro', byoText.intro || '');
    setText('byoModeKey', byoText.chooser_key || '');
    setText('byoModeEndpoint', byoText.chooser_endpoint || '');
    setText('byoPickTitle', byoText.key_heading || '');
    setText('byoPickSub', byoText.key_sub || '');
    setText('byoEndpointTitle', byoText.endpoint_heading || '');
    setText('byoEndpointSub', byoText.endpoint_sub || '');
    setText('byoEndpointHonesty', byoText.endpoint_honesty || '');
    setButtonText('byoSaveKey', byoText.paste_cta || '');
    markup().querySelectorAll('[data-byo-key-link]').forEach((link) => {
      writeText(link, byoText.get_key || '');
    });
    const keyModeButton = $('byoModeKey');
    const endpointModeButton = $('byoModeEndpoint');
    if (keyModeButton) {
      keyModeButton.classList.toggle('primary', !endpointMode);
      writeAttr(keyModeButton, 'aria-pressed', endpointMode ? 'false' : 'true');
    }
    if (endpointModeButton) {
      endpointModeButton.classList.toggle('primary', endpointMode);
      writeAttr(endpointModeButton, 'aria-pressed', endpointMode ? 'true' : 'false');
    }

    const showChatGptPending = chatgptMode && state.chatgpt.screen === 'pending';
    const showChatGptPanel = chatgptMode && state.chatgpt.screen === 'panel';
    const showByoGrid = pickMode || (chatgptMode && state.chatgpt.screen === 'card');

    setHidden('byoPickPanel', !(pickMode || endpointMode));
    setHidden('byoProviderGrid', !showByoGrid);
    setHidden('byoPickTitle', !pickMode);
    setHidden('byoPickSub', !pickMode);
    setHidden('byoEndpointPanel', !endpointMode);
    setHidden('byoPastePanel', !pasteMode);
    if (!pasteMode) setHidden('byoClearKeyConfirm', true);
    setHidden('byoModelPanel', !modelMode);
    renderConfigurationGuidance(modelMode && provider === 'google' ? state.providers.configuration_guidance : null);
    setHidden('chatgptPending', !showChatGptPending);
    setHidden('chatgptPanel', !showChatGptPanel);

    setText('byoBackLink', (pasteMode || modelMode || chatgptMode) ? window.JournalI18n.render('journal.window.thinking.status.text.pick.a.different.provider') : window.JournalI18n.render('journal.window.thinking.status.text.thinking'));

    markup().querySelectorAll('[data-provider-card]').forEach((card) => {
      const cardProvider = card.dataset.providerCard;
      if (cardProvider === 'chatgpt') return;
      const picked = cardProvider === provider;
      card.classList.toggle('active', picked);
      card.classList.toggle('greyed', false);
      const pill = $(`prov-${cardProvider}-pill`);
      if (pill) {
        writeText(pill, picked ? 'selected' : (state.keys.api_keys?.[cardProvider] ? 'saved' : 'pick'));
        pill.classList.toggle('hot', picked);
      }
    });

    renderChatGptCard(chatgptText);

    if (showChatGptPending) {
      renderChatGptPending(chatgptText);
    }
    if (showChatGptPanel) {
      renderChatGptPanel(chatgptText);
    }

    setText('prov-google-desc', window.JournalI18n.render('journal.window.thinking.status.text.use.a.google.ai.studio.key'));
    renderOpenaiCardDescription(byoText);
    if (providerEnv[provider]) {
      setText('byoPasteTitle', window.JournalI18n.render('journal.window.thinking.keys.paste.provider', [['provider_name', String(providerLabel(provider))]]));
      setText('byoKeyLabel', window.JournalI18n.render('journal.window.thinking.keys.label.provider', [['provider_name', String(providerLabel(provider))]]));
      setText('byoKeyHint', byoText.key_hint || '');
      // A saved key opens on the model step, so both steps say the same thing.
      drawByoTerms($('byoTermsLine'), provider, byoText);
      drawByoTerms($('byoModelTermsLine'), provider, byoText);
    }
    setHidden('byoFreeKeyNote', provider !== 'google');
    setHidden('byoModelFreeKeyNote', provider !== 'google');

    writeDisabled($('byoSaveKey'), false);
    writeDisabled($('byoClearKey'), !configured);
    if (pasteMode && state.byoKeyFailure?.provider === provider) {
      setMessage('byoKeyStatus', state.byoKeyFailure.text, 'error');
    } else if (pasteMode && validation && validation.valid === false) {
      setMessage(
        'byoKeyStatus',
        byoFailureCopy(validation.reason_code, providerLabel(provider)),
        'error',
      );
    } else if (pasteMode && validation && validation.valid === true) {
      if (byoKeyQuotaExhausted(provider, validation)) {
        setMessage(
          'byoKeyStatus',
          window.JournalI18n.render('journal.window.thinking.keys.reason.quota', [['provider_name', String(providerLabel(provider))]]),
          'error',
        );
      } else {
        setMessage(
          'byoKeyStatus',
          byoKeyCheckResult(providerLabel(provider), validation.timestamp),
          'ok',
        );
      }
    } else {
      // The hint already sits under the field; this line is for check results.
      setMessage('byoKeyStatus', '', '');
    }
    const modelStatus = modelMode ? state.byoModelStatus?.[provider] : null;
    const currentModel = String(state.byoSelectedModel || '').trim();
    if (modelStatus && (!modelStatus.model || modelStatus.model === currentModel)) {
      if (modelStatus.kind === 'checking') {
        setMessage('byoModelStatus', modelStatus.message || '', '');
      } else if (modelStatus.kind === 'reason') {
        setMessage('byoModelStatus', byoFailureCopy(modelStatus.reasonCode, providerLabel(provider), modelStatus.model), 'error');
      } else if (modelStatus.kind === 'ok') {
        setMessage('byoModelStatus', modelStatus.message || '', 'ok');
      } else {
        setMessage('byoModelStatus', modelStatus.message || '', 'error');
      }
    } else {
      setMessage('byoModelStatus', '', '');
    }
    if (modelMode) {
      renderByoModelPanel(provider, validation, byoText);
    }
    renderByoTuning(byoText, modelMode, endpointMode, showChatGptPanel);
  }

  const BYO_THINKING_BUDGETS = [8192, 16384, 32768];

  function byoThinkingBudget() {
    const budget = Number(state.providers?.byo_thinking_budget);
    return BYO_THINKING_BUDGETS.includes(budget) ? budget : 0;
  }

  function thinkingBudgetLabel(budget) {
    return `${budget / 1024}k`;
  }

  // One thinking setting for the lane. It shows once there is a working key or
  // the endpoint form, and it speaks for the choice in view: a key lane can ask
  // the model to think, while an endpoint only gets room for thinking it does.
  function renderByoTuning(byoText, modelMode, endpointMode, showChatGptPanel = false) {
    const tuning = byoText.tuning || {};
    const chatgptText = byoText.chatgpt || {};
    setHidden('byoTuning', !(modelMode || endpointMode || showChatGptPanel));
    const text = (endpointMode ? tuning.endpoint : tuning.key) || {};
    const budget = byoThinkingBudget();
    setText('byoTuningName', tuning.label || '');
    const current = budget
      ? window.JournalI18n.render(endpointMode ? 'journal.window.thinking.budget.endpoint.current' : 'journal.window.thinking.budget.key.current', [
        ['token_budget', thinkingBudgetLabel(budget)]
      ])
      : tuning.default || '';
    setText('byoTuningState', `· ${current}`);
    const toggle = $('byoThinkingToggle');
    if (toggle) toggle.checked = budget > 0;
    setText('byoThinkingLabel', text.check || '');
    setHidden('byoThinkingBudget', budget === 0);
    setText('byoThinkingBudgetLegend', text.budget || '');
    markup().querySelectorAll('input[name="byoThinkingBudget"]').forEach((input) => {
      input.checked = Number(input.value) === budget;
    });
    markup().querySelectorAll('[data-thinking-budget-label]').forEach((label) => {
      const value = Number(label.dataset.thinkingBudgetLabel);
      writeText(label, window.JournalI18n.render('journal.window.thinking.budget.choice.tokens', [['token_budget', String(thinkingBudgetLabel(value))]]));
    });
    const noteText = showChatGptPanel ? (chatgptText.tuning_note || '') : (text.note || '');
    setText('byoTuningNote', noteText);
  }

  async function setByoThinkingBudget(budget) {
    const tuning = copy.byo_setup?.tuning || {};
    setMessage('byoTuningStatus', '');
    const finish = async (end) => {
      try {
        if (!await end) return;
      } catch (err) {
        setMessage('byoTuningStatus', err.message, 'error');
        renderByo();
        return;
      }
      // Known now, also when the read behind it gets no answer.
      state.providers.byo_thinking_budget = budget;
      renderByo();
      await refreshProviders().catch(() => {});
      setMessage('byoTuningStatus', tuning.saved || '', 'ok');
    };
    await finish(change('/app/settings/api/config', {
      method: 'PUT',
      body: JSON.stringify({
        section: 'providers',
        data: {byo_thinking_budget: budget},
      }),
      subject: 'thinking-budget',
      kind: 'budget',
      repeatable: true,
      refused: settingRefusals,
      read: 'api/providers',
      shown: (now) => (Number(now.byo_thinking_budget) || 0) === budget,
      line: 'byoTuningStatus',
      finish,
    }));
  }

  function openGoogleModelResolutionGuidance(guidance) {
    resetByoDraft();
    setByoModelResolutionTargets(guidance?.[googleModelResolutionTargetsField] || []);
    const validation = effectiveKeyValidation('google');
    if (byoModelStepAllowed('google', validation)) {
      state.byoMode = 'model';
      state.byoSelectedModel = preselectByoModel('google', state.providers);
    } else {
      state.byoMode = 'paste';
    }
    renderByo();
    showView('byo-setup');
  }

  function renderConfigurationGuidance(guidance) {
    const notice = $('byoConfigurationGuidance');
    if (!notice) return;
    if (!guidance) {
      writeText(notice, '');
      setHidden('byoConfigurationGuidance', true);
      return;
    }
    drawPart(notice, [guidance], () => {
      notice.textContent = '';
      const heading = document.createElement('strong');
      heading.textContent = guidance.heading || '';
      const action = guidance.action || {};
      const link = document.createElement('a');
      link.className = 'textlink';
      link.href = action.href || '#byo-setup';
      link.textContent = action.label || '';
      link.addEventListener('click', (event) => {
        event.preventDefault();
        openGoogleModelResolutionGuidance(guidance);
      });
      notice.append(heading, ' ', link);
    });
    setHidden('byoConfigurationGuidance', false);
  }

  function localCopy() {
    if (bundledLocalUnavailable()) {
      return {pill: window.JournalI18n.render('journal.window.thinking.copy.unavailable'), title: window.JournalI18n.render('journal.window.thinking.section.heading.local'),
        sub: window.JournalI18n.render('journal.window.thinking.sub.bundled.local.thinking.isn.t.available'),
        message: '', notice: window.JournalI18n.render('journal.window.thinking.notice.choose.another.thinking.option'),
        activate: false, bootstrap: false, cancel: false, tone: ''};
    }
    if (localCapabilityBlocked()) {
      return {
        pill: window.JournalI18n.render('journal.window.thinking.copy.unavailable'),
        title: window.JournalI18n.render('journal.window.thinking.section.heading.local'),
        sub: window.JournalI18n.render('journal.window.thinking.sub.your.journal.s.computer.can.t.variant2'),
        message: '',
        notice: state.localCapability?.detail || '',
        activate: false,
        bootstrap: false,
        cancel: false,
        tone: '',
      };
    }
    if (localCapabilityRefusedUnknown()) {
      const text = copy.local_recovery?.states?.local_probe_failed || {};
      return {
        pill: text.pill || window.JournalI18n.render('journal.window.thinking.window.state.text.couldn.t.check'),
        title: window.JournalI18n.render('journal.window.thinking.section.heading.local'),
        sub: text.verdict || window.JournalI18n.render('journal.window.thinking.sub.couldn.t.check.local.setup'),
        message: '',
        notice: text.reason || window.JournalI18n.render('journal.window.thinking.notice.try.checking.again.in.a.moment'),
        activate: false,
        bootstrap: false,
        tone: '',
      };
    }
    if (userEndpointConfigured()) {
      return {
        pill: window.JournalI18n.render('journal.window.thinking.local.status.endpoint'),
        title: window.JournalI18n.render('journal.window.thinking.section.heading.local'),
        sub: window.JournalI18n.render('journal.window.thinking.sub.you.re.pointed.at.your.own'),
        message: '',
        // the endpoint notice above the model carries this, with its clear button
        notice: '',
        activate: false,
        bootstrap: false,
        tone: '',
        endpointOverride: true,
      };
    }
    const inspectionFailed = state.install?.install_state === 'unavailable'
      || ['local_probe_failed', 'gpu_probe_failed', 'availability_unavailable'].includes(state.localAvailability?.reason_code);
    if (inspectionFailed) {
      const text = copy.local_recovery?.states?.local_probe_failed || {};
      return {pill: text.pill || window.JournalI18n.render('journal.window.thinking.window.state.text.couldn.t.check'), title: window.JournalI18n.render('journal.window.thinking.section.heading.local'),
        sub: text.verdict || window.JournalI18n.render('journal.window.thinking.sub.couldn.t.check.local.setup'), message: '',
        notice: text.reason || window.JournalI18n.render('journal.window.thinking.notice.try.checking.again.in.a.moment'),
        activate: false, bootstrap: false, tone: ''};
    }
    const installOverride = installCopyForStatus(state.install, copy.local_install || {});
    const runtimeOverride = localRuntimeCopy(
      state.providers.local_runtime,
      state.providers.active_lane?.lane === 'local',
      copy.local_recovery || {},
    );
    if (installIsInFlight(state.install)) return installOverride;
    if (
      runtimeOverride
      && state.localAvailability?.available !== false
      && (
        ['ready', 'ready-proof-unavailable'].includes(state.providers.local_runtime?.phase)
        || state.providers.local_runtime?.status === 'standby'
      )
    ) {
      return runtimeOverride;
    }
    if (installOverride) return installOverride;
    if (runtimeOverride) return runtimeOverride;
    const local = localReadiness();
    const reason = local.reason;
    // Disposition: ready is the only readiness branch that may offer activation.
    if (local.status === 'ready' || reason === 'ready') {
      return {
        pill: window.JournalI18n.render('journal.window.thinking.status.off'),
        title: window.JournalI18n.render('journal.window.thinking.section.heading.local'),
        sub: window.JournalI18n.render('journal.window.thinking.sub.your.journal.s.computer.can.run'),
        message: '',
        notice: copy.glance?.local?.detail || '',
        activate: true,
        bootstrap: false,
        tone: '',
      };
    }
    // Disposition: gpu_unavailable is honest unavailability — do not offer setup
    // when the required hardware is absent.
    if (reason === 'gpu_unavailable') {
      return {
        pill: window.JournalI18n.render('journal.window.thinking.copy.unavailable'),
        title: window.JournalI18n.render('journal.window.thinking.section.heading.local'),
        sub: window.JournalI18n.render('journal.window.thinking.sub.your.journal.s.computer.can.t'),
        message: '',
        notice: window.JournalI18n.render('journal.window.thinking.lane.unsupported.keep.active', [['active_lane', String(activeLaneLabel('byo'))]]),
        activate: false,
        bootstrap: false,
        tone: 'bad',
      };
    }
    // Disposition: gpu_probe_failed is retained for readiness outcomes even though
    // provider issues do not emit it.
    if (reason === 'gpu_probe_failed') {
      const copyProbe = copy.local_recovery?.states?.local_probe_failed;
      return {
        pill: copyProbe?.pill || window.JournalI18n.render('journal.window.thinking.window.state.text.couldn.t.check'),
        title: window.JournalI18n.render('journal.window.thinking.section.heading.local'),
        sub: copyProbe?.verdict || window.JournalI18n.render('journal.window.thinking.sub.couldn.t.check.local.setup'),
        message: '',
        notice: copyProbe?.reason || window.JournalI18n.render('journal.window.thinking.lane.check.failed.keep.active', [['active_lane', String(activeLaneLabel('byo'))]]),
        activate: false,
        bootstrap: false,
        tone: '',
      };
    }
    // The readiness branches below leave the message line empty. Their verdict
    // and notice already say what is wrong, and the readiness summary they used
    // to echo is a server phrase or a bare reason code ("binary_missing").
    // The line carries an install's progress or a refused action, nothing else.
    // Disposition: local_model_installing has no producer in this repository —
    // consumer-only vocabulary, kept inert.
    if (reason === 'local_model_installing') {
      return {
        pill: copy.local_install?.pill_inflight || '',
        title: window.JournalI18n.render('journal.window.thinking.section.heading.local'),
        sub: window.JournalI18n.render('journal.window.thinking.sub.setting.up.a.local.model'),
        message: '',
        notice: copy.local_install?.notice_inflight || '',
        activate: false,
        bootstrap: false,
        tone: '',
      };
    }
    // Disposition: local_model_loading has no producer in this repository —
    // consumer-only vocabulary, kept inert.
    if (reason === 'local_model_loading') {
      return {
        pill: window.JournalI18n.render('journal.window.thinking.copy.starting'),
        title: window.JournalI18n.render('journal.window.thinking.section.heading.local'),
        sub: window.JournalI18n.render('journal.window.thinking.sub.starting.the.local.model'),
        message: '',
        notice: window.JournalI18n.render('journal.window.thinking.notice.local.thinking.will.stay.in.your'),
        activate: false,
        bootstrap: false,
        tone: '',
      };
    }
    // Disposition: bundled setup gaps share one install action across local_model_missing,
    // model_missing, binary_missing, and runtime_missing.
    if (localSetupMissingReasons.has(reason)) {
      const downloadBytes = Number(state.install?.download_bytes || state.providers?.local?.download_bytes || 0);
      const sizeLabel = formatLocalDownloadSize(downloadBytes);
      return {
        pill: window.JournalI18n.render('journal.window.thinking.window.state.text.setup.needed'),
        title: window.JournalI18n.render('journal.window.thinking.section.heading.local'),
        sub: window.JournalI18n.render('journal.window.thinking.sub.local.setup.is.not.finished.yet'),
        message: '',
        notice: sizeLabel
          ? window.JournalI18n.render('journal.window.thinking.local.install.note.sized', [['size', sizeLabel]])
          : window.JournalI18n.render('journal.window.thinking.local.install.note.unsized'),
        activate: false,
        bootstrap: true,
        bootstrapLabel: sizeLabel
          ? window.JournalI18n.render('journal.window.thinking.local.install.button.sized', [['size', sizeLabel]])
          : (copy.local_install?.install || ''),
        tone: '',
      };
    }
    // Disposition: local_endpoint_unreachable cannot arrive here; the endpoint
    // override returns before readiness is consulted.
    if (reason === 'local_endpoint_unreachable') {
      return {
        pill: window.JournalI18n.render('journal.window.thinking.window.state.text.not.ready'),
        title: window.JournalI18n.render('journal.window.thinking.section.heading.local'),
        sub: window.JournalI18n.render('journal.window.thinking.sub.your.own.endpoint.didn.t.answer'),
        message: '',
        notice: window.JournalI18n.render('journal.window.thinking.lane.endpoint.check', [['active_lane', String(activeLaneLabel('byo'))]]),
        activate: false,
        bootstrap: false,
        tone: 'bad',
      };
    }
    // Disposition: local_server_unhealthy and server_unhealthy share the same
    // unhealthy local-service view.
    if (localServerUnhealthyReasons.has(reason)) {
      return {
        pill: window.JournalI18n.render('journal.window.thinking.window.state.text.not.ready'),
        title: window.JournalI18n.render('journal.window.thinking.section.heading.local'),
        sub: window.JournalI18n.render('journal.window.thinking.sub.local.thinking.isn.t.ready.yet'),
        message: '',
        notice: window.JournalI18n.render('journal.window.thinking.notice.check.again.after.the.local.service'),
        activate: false,
        bootstrap: false,
        tone: 'bad',
      };
    }
    // Disposition: ram_insufficient is retained for readiness outcomes; provider
    // issues do not emit it.
    if (reason === 'ram_insufficient') {
      return {
        pill: window.JournalI18n.render('journal.window.thinking.copy.unavailable'),
        title: window.JournalI18n.render('journal.window.thinking.section.heading.local'),
        sub: window.JournalI18n.render('journal.window.thinking.sub.your.journal.s.computer.needs.more'),
        message: '',
        notice: window.JournalI18n.render('journal.window.thinking.lane.current.can.continue', [['active_lane', String(activeLaneLabel('byo'))]]),
        activate: false,
        bootstrap: false,
        tone: 'bad',
      };
    }
    // Disposition: an installed model processing hasn't confirmed is no failure.
    if (state.localAvailability?.available === true && localAwaitingConfirmation()) {
      return {
        pill: window.JournalI18n.render('journal.window.thinking.window.state.text.not.ready'),
        title: window.JournalI18n.render('journal.window.thinking.section.heading.local'),
        sub: localUnreadyCopy(),
        message: '',
        notice: '',
        activate: false,
        bootstrap: false,
        tone: '',
      };
    }
    // Disposition: unknown blocked readiness stays bad and visible; missing
    // readiness data stays neutral.
    if (local.status === 'blocked') {
      return {
        pill: window.JournalI18n.render('journal.window.thinking.window.state.text.not.ready'),
        title: window.JournalI18n.render('journal.window.thinking.section.heading.local'),
        sub: window.JournalI18n.render('journal.window.thinking.sub.couldn.t.get.local.thinking.ready'),
        message: '',
        notice: window.JournalI18n.render('journal.window.thinking.lane.retry.or.use.active', [['active_lane', String(activeLaneLabel('byo'))]]),
        activate: false,
        bootstrap: false,
        tone: 'bad',
      };
    }
    return {
      pill: window.JournalI18n.render('journal.window.thinking.copy.checking'),
      title: window.JournalI18n.render('journal.window.thinking.section.heading.local'),
      sub: window.JournalI18n.render('journal.window.thinking.sub.checking.local.readiness'),
      message: '',
      notice: '',
      activate: false,
      bootstrap: false,
      tone: '',
    };
  }

  function renderLocal() {
    return drawn(() => renderLocalNow());
  }

  function renderLocalNow() {
    const unavailable = bundledLocalUnavailable();
    const local = localCopy();
    setHidden('localModelField', unavailable);
    setText('localSetupIntro', unavailable ? '' : window.JournalI18n.render('journal.window.thinking.status.text.run.a.thinking.model.right.in'));
    setPill('localSetupPill', local.pill, local.tone);
    setText('localSetupTitle', local.title);
    setText('localSetupSub', local.sub);
    if (state.localSetupError) {
      setMessage('localSetupMessage', state.localSetupError, state.localSetupTone);
    } else {
      setMessage('localSetupMessage', local.message, local.tone === 'bad' ? 'error' : '');
    }
    let notice = local.notice;
    if (state.install && typeof state.install.admission_warning === 'string' && state.install.admission_warning.length > 0) {
      notice = notice ? `${notice} ${state.install.admission_warning}` : state.install.admission_warning;
    }
    const noticeEl = $('localNotice');
    if (localCapabilityBlocked() && !unavailable) {
      setLocalReason(noticeEl, notice);
    } else {
      clearLocalReason(noticeEl);
      setText('localNotice', notice);
    }
    setText(
      'localOverrideNoticeText',
      state.providers?.active_lane?.lane === 'confidential'
        ? window.JournalI18n.render('journal.window.thinking.status.text.turn.off.confidential.processing.first.then')
        : window.JournalI18n.render('journal.window.thinking.status.text.you.re.pointed.at.your.own'),
    );
    setHidden('localOverrideNotice', !local.endpointOverride);
    setButtonState('localBootstrap', local.bootstrap, !local.bootstrap);
    setButtonText('localBootstrap', local.bootstrapLabel || copy.local_install?.install || '');
    setButtonState('localCancel', !!local.cancel, !local.cancel);
    setButtonText('localCancel', local.cancelLabel || copy.local_install?.cancel || window.JournalI18n.render('journal.window.thinking.button.label.cancel'));
    setButtonState('localRuntimeRetry', local.retryRuntime, !local.retryRuntime);
    setButtonText('localRuntimeRetry', local.retryRuntimeLabel || copy.local_recovery?.retry || '');
    setButtonState('localActivate', local.activate, !local.activate);
    setButtonState('localRefresh', !unavailable, false);
    const links = $('localSetupLinks');
    const showLinks = !unavailable && local.tone === 'bad' && state.install?.install_state !== 'failed' && local.reason !== 'gpu_probe_failed';
    drawPart(links, [showLinks, showLinks ? activeLaneLabel('byo') : ''], () => {
      links.textContent = '';
      if (showLinks) {
        const requirements = document.createElement('a');
        requirements.className = 'textlink';
        requirements.href = 'https://support.solstone.app/kb/solstone-memory-and-local-models';
        requirements.target = '_blank';
        requirements.rel = 'noopener noreferrer';
        requirements.textContent = window.JournalI18n.render('journal.window.thinking.visible.text.minimum.requirements');
        const byo = document.createElement('button');
        byo.type = 'button';
        byo.className = 'textlink';
        byo.dataset.openView = 'byo-setup';
        byo.textContent = activeLaneLabel('byo');
        byo.addEventListener('click', () => showView('byo-setup'));
        links.append(...window.JournalI18n.renderMarkup('journal.window.thinking.local.requirements.or.own.model', [], {
          fixed: { requirements_link: requirements, own_model_button: byo }
        }));
      }
    });
    renderLocalSchedule();
  }

  function scheduleDraftFromPayload(payload) {
    const tw = payload?.gate?.time_window || {};
    const dp = payload?.gate?.display_powersave || {};
    return {
      mode: payload?.mode === 'deferred' ? 'deferred' : 'realtime',
      windowEnabled: tw.enabled === true,
      start: typeof tw.start === 'string' && tw.start ? tw.start : '02:00',
      end: typeof tw.end === 'string' && tw.end ? tw.end : '06:00',
      displayEnabled: dp.enabled === true,
      unloadWhenIdle: payload?.unload_when_idle !== false,
      pauseOnBattery: payload?.pause_on_battery === true,
    };
  }

  function renderLocalSchedule() {
    const card = $('localScheduleCard');
    if (!card) return;
    const localAvailable = !bundledLocalUnavailable()
      && !localCapabilityBlocked()
      && !localCapabilityRefusedUnknown()
      && !userEndpointConfigured();
    // A saved off-hours schedule still gates work after switching engines.
    const show = state.scheduleDraft && typeof state.schedule?.mode === 'string'
      && (localAvailable || state.schedule.mode === 'deferred');
    writeHidden(card, !show);
    if (!show) return;

    const draft = state.scheduleDraft;
    const host = state.schedule.host || {};
    const displaySupported = host.display_powersave_supported !== false;
    const deferred = draft.mode === 'deferred';

    const realtimeRadio = $('localScheduleRealtime');
    if (realtimeRadio && realtimeRadio.checked !== !deferred) realtimeRadio.checked = !deferred;
    const deferredRadio = $('localScheduleDeferred');
    if (deferredRadio && deferredRadio.checked !== deferred) deferredRadio.checked = deferred;
    setHidden('localScheduleRules', !deferred);

    const winEnabled = $('localScheduleWindowEnabled');
    if (winEnabled && winEnabled.checked !== draft.windowEnabled) winEnabled.checked = draft.windowEnabled;
    const startEl = $('localScheduleWindowStart');
    if (startEl) {
      if (startEl.value !== draft.start) startEl.value = draft.start;
      writeDisabled(startEl, !draft.windowEnabled);
    }
    const endEl = $('localScheduleWindowEnd');
    if (endEl) {
      if (endEl.value !== draft.end) endEl.value = draft.end;
      writeDisabled(endEl, !draft.windowEnabled);
    }
    const sameTime = deferred && draft.windowEnabled && draft.start === draft.end;
    setHidden('localScheduleSameTimeWarning', !sameTime);

    const awakeNote = typeof state.schedule.awake_note === 'string' ? state.schedule.awake_note : '';
    const showAwake = deferred && draft.windowEnabled && Boolean(awakeNote);
    setHidden('localScheduleAwakeNote', !showAwake);
    if (showAwake) setText('localScheduleAwakeNote', awakeNote);

    const displayEl = $('localScheduleDisplayEnabled');
    if (displayEl) {
      const checked = displaySupported && draft.displayEnabled;
      if (displayEl.checked !== checked) displayEl.checked = checked;
      writeDisabled(displayEl, !displaySupported);
    }
    setText(
      'localScheduleDisplaySub',
      window.JournalI18n.render(
        displaySupported
          ? 'journal.window.thinking.schedule.display.sub'
          : 'journal.window.thinking.schedule.display.windows',
      ),
    );

    const noActiveRule = deferred && !draft.windowEnabled && !(displaySupported && draft.displayEnabled);
    setHidden('localScheduleNoRuleWarning', !noActiveRule);

    const unloadEl = $('localScheduleUnloadIdle');
    if (unloadEl && unloadEl.checked !== draft.unloadWhenIdle) unloadEl.checked = draft.unloadWhenIdle;

    const hasBattery = host.has_battery === true;
    setHidden('localScheduleBatteryRow', !hasBattery);
    const batteryEl = $('localSchedulePauseBattery');
    if (batteryEl && batteryEl.checked !== draft.pauseOnBattery) batteryEl.checked = draft.pauseOnBattery;

    writeDisabled($('localScheduleSave'), sameTime);
  }

  async function refreshSchedule() {
    const payload = await newest('api/schedule');
    if (!payload || typeof payload !== 'object' || typeof payload.mode !== 'string') return null;
    state.schedule = payload;
    if (!state.scheduleDirty || !state.scheduleDraft) {
      state.scheduleDraft = scheduleDraftFromPayload(payload);
    }
    drawn(() => {
      renderMainLanesNow();
      renderLocalNow();
    });
    return payload;
  }

  async function saveLocalSchedule() {
    if (!state.scheduleDraft) return;
    const draft = state.scheduleDraft;
    const sent = JSON.stringify(draft);
    const deferred = draft.mode === 'deferred';
    if (deferred && draft.windowEnabled && draft.start === draft.end) {
      renderLocalSchedule();
      return;
    }
    setMessage('localScheduleStatus', '');
    const finish = async (end) => {
      try {
        if (!await end) return;
      } catch (err) {
        setMessage(
          'localScheduleStatus',
          err?.message || window.JournalI18n.render('journal.window.thinking.schedule.save.error'),
          'error',
        );
        return;
      }
      // What the owner changed while it was being saved is still to be saved.
      if (JSON.stringify(state.scheduleDraft) === sent) state.scheduleDirty = false;
      await Promise.all([
        refreshSchedule().catch(() => {}),
        refreshLocalRuntime({autoResume: true}).catch(() => {}),
      ]);
      setMessage('localScheduleStatus', window.JournalI18n.render('journal.window.thinking.schedule.saved'), 'ok');
    };
    await finish(change('/app/settings/api/config', {
      method: 'PUT',
      body: JSON.stringify({
        section: 'processing',
        data: {
          mode: deferred ? 'deferred' : 'realtime',
          gate: {
            time_window: {
              enabled: draft.windowEnabled,
              start: draft.start,
              end: draft.end,
            },
            display_powersave: {
              enabled: draft.displayEnabled,
            },
          },
          unload_when_idle: draft.unloadWhenIdle,
          pause_on_battery: draft.pauseOnBattery,
        },
      }),
      subject: 'processing-schedule',
      kind: 'schedule',
      repeatable: true,
      refused: settingRefusals,
      read: 'api/schedule',
      shown: (now) => JSON.stringify(scheduleDraftFromPayload(now)) === sent,
      line: 'localScheduleStatus',
      finish,
      reread: () => refreshSchedule().catch(() => {}),
    }));
  }

  // A field shows the journal's saved value when that value changes. What the
  // owner has typed in it since stays, through any redraw, unless that is what
  // was saved: `asKept` writes it as the journal does.
  const savedEndpointDrawn = new WeakMap();
  function renderEndpointField(el, saved, asKept) {
    if (!el) return;
    const drawn = savedEndpointDrawn.get(el);
    if (drawn === saved) return;
    savedEndpointDrawn.set(el, saved);
    if (el.value !== saved && (drawn === undefined || el.value === drawn || asKept(el.value) === saved)) el.value = saved;
  }

  function renderLocalEndpoint() {
    const endpoint = userEndpointConfigured() ? (state.providers.local_override || {}) : {};
    renderEndpointField($('localEndpointUrl'), endpoint.endpoint_url || '', storedEndpointUrl(endpoint.endpoint_url));
    renderEndpointField($('localEndpointModel'), endpoint.served_model_id || '', (model) => model.trim());
  }

  function renderLocalModels() {
    const select = $('localModelSelect');
    if (!select) return;
    select.innerHTML = '';
    for (const model of state.localModels) {
      const option = document.createElement('option');
      option.value = model.name;
      option.textContent = String(model.label || model.name).replace(/\s+VLM\b/i, '').trim();
      select.appendChild(option);
    }
  }

  function byoSetupLabel(brain) {
    if (brain.kind !== 'byo') return activeLaneLabel(brain.kind);
    return brain.providerLabel || activeLaneLabel('byo');
  }

  function byoSavedSetupLabel(provider) {
    if (provider === 'local') return copy.lane_switch?.setup_endpoint || window.JournalI18n.render('journal.window.thinking.window.state.text.your.endpoint');
    return copy.lane_switch?.setup_key || window.JournalI18n.render('journal.window.thinking.window.state.text.a.saved.key');
  }

  function renderLaneSwitch() {
    return drawn(() => renderLaneSwitchNow());
  }

  function renderLaneSwitchNow() {
    const brain = activeBrain();
    const switchCopy = copy.lane_switch || {};
    const target = state.pendingSwitchTarget || '';
    const targetProvider = target === 'byo' ? selectedByoProvider() : laneProvider(target);
    const currentLabel = brain.kind === 'none' ? activeLaneLabel('none') : activeLaneLabel(brain.kind);
    const targetLabel = target === 'byo'
      ? activeLaneLabel('byo')
      : activeLaneLabel(target);
    setText('switchHeading', switchCopy.heading || '');
    setText('switchCurrentNodeLabel', switchCopy.current_label || '');
    setText('switchTargetNodeLabel', switchCopy.target_label || '');
    setText('switchCurrentLabel', currentLabel);
    setText('switchTargetLabel', targetLabel);
    setMessage('switchStatus', '');
    if (target === 'byo') {
      setText(
        'switchNote',
        window.JournalI18n.render('journal.window.thinking.lane.switch.byo', [['saved_setup', String(byoSavedSetupLabel(targetProvider))]]),
      );
    } else if (target === 'local') {
      setText(
        'switchNote',
        brain.kind === 'byo' && brain.byoKind === 'endpoint'
          ? window.JournalI18n.render('journal.window.thinking.lane.switch.local.from.endpoint')
          : window.JournalI18n.render('journal.window.thinking.lane.switch.local', [['current_setup', String(byoSetupLabel(brain))]]),
      );
    } else {
      setText('switchNote', window.JournalI18n.render('journal.window.thinking.status.text.you.can.switch.back.anytime'));
    }
    const primary = $('switchConfirmPrimary');
    if (primary) {
      writeAttr(primary, 'data-switch-lane', target);
      writeText(primary, switchCopy.confirm || '');
    }
    writeText($('switchCancel'), window.JournalI18n.render('journal.window.thinking.lane.switch.keep.current', [['current_setup', String(currentLabel)]]));
  }

  // The lines on how well each built-in model writes in each language show
  // only once summaries follow the journal's own language.
  function renderPortalEnglishNotice() {
    const text = window.JournalI18n?.portalEnglishNotice?.();
    if (!text) return;
    const appendTo = (host, cls) => {
      if (!host || host.querySelector('[data-portal-english-notice]')) return;
      const note = document.createElement('p');
      note.className = cls;
      note.setAttribute('data-portal-english-notice', '');
      note.textContent = text;
      host.appendChild(note);
    };
    appendTo($('confidentialOffReceipt'), 'micro');
    const enableBtn = $('confidentialEnable');
    const setupActions = enableBtn && enableBtn.parentElement;
    appendTo(setupActions && setupActions.parentElement, 'micro');
  }

  function renderLaneLanguages() {
    const shown = Boolean(state.outputLanguage);
    for (const id of ['localLaneLanguages', 'confidentialLaneLanguages']) {
      const line = $(id);
      if (line && line.hidden === shown) line.hidden = !shown;
    }
  }

  function renderAll() {
    return drawn(() => renderAllNow());
  }

  function renderAllNow() {
    if (ctx.disposed) return;
    renderGlance();
    renderMainLanes();
    renderLaneLanguages();
    renderPortalEnglishNotice();
    renderByo();
    renderLocalEndpoint();
    renderConfidentialSetup();
    renderLocal();
    renderLaneSwitch();
  }

  function providersPath() {
    const model = $('localModelSelect')?.value;
    const suffix = model ? `?local_model=${encodeURIComponent(model)}` : '';
    return `api/providers${suffix}`;
  }

  async function refreshProvidersPayload() {
    return api(providersPath());
  }

  async function refreshProviders({confirmAudio = false} = {}) {
    const epoch = confidentialAudio.epoch;
    const canApply = !confidentialAudio.busy || confirmAudio;
    const sequence = canApply ? ++confidentialAudio.readSequence : confidentialAudio.readSequence;
    const providers = await refreshProvidersPayload();
    if (!canApply || epoch !== confidentialAudio.epoch || sequence !== confidentialAudio.readSequence) return false;
    applyProvidersState(providers);
    confidentialAudio.known = true;
    renderAll();
    return true;
  }

  function stopLocalConfirmation() {
    state.localConfirmGeneration += 1;
  }

  // Processing confirms a newly ready local model with a real generate
  // probe, which takes tens of seconds. Follow it for up to five minutes so the
  // card turns active without a reload.
  async function followLocalConfirmation() {
    stopLocalConfirmation();
    const generation = state.localConfirmGeneration;
    for (let attempt = 0; attempt < 100 && localAwaitingConfirmation(); attempt += 1) {
      await setupSleep(pollIntervalMs * 2);
      if (generation !== state.localConfirmGeneration) return;
      await pollRead(refreshProviders, () => {});
    }
  }

  // A save or a check sends processing to check thinking again, and its result
  // lands seconds to tens of seconds later. Re-read what the journal reports
  // until that check is in, so the card shows it without a reload. A check the
  // owner asked for waits for new evidence; a save waits only while the journal
  // says a check is still due. Nothing here decides readiness.
  function brainCheckOutstanding() {
    const brain = state.providers?.brain || {};
    return brain.state === 'checking' || (brain.state === 'unknown' && brain.action?.refresh === true);
  }

  function stopBrainFollow() {
    state.brainFollowGeneration += 1;
  }

  async function followBrainCheck({newEvidence = false} = {}) {
    stopBrainFollow();
    const generation = state.brainFollowGeneration;
    const before = state.providers?.brain?.evidence?.observed_at ?? null;
    if (!newEvidence && !brainCheckOutstanding()) return;
    for (let attempt = 0; attempt < 40; attempt += 1) {
      await setupSleep(pollIntervalMs * 2);
      if (generation !== state.brainFollowGeneration) return;
      try {
        await refreshProviders();
      } catch (_) {
        continue;
      }
      const observed = state.providers?.brain?.evidence?.observed_at ?? null;
      if (!brainCheckOutstanding() && (!newEvidence || observed !== before)) return;
    }
  }

  async function refreshKeys() {
    const keys = await newest('api/keys');
    if (!keys) return;
    state.keys = keys;
    renderAll();
  }

  function openConsentTab(operation) {
    const url = operation?.portal_url;
    // A turn-on that answers after the owner left opens no window over the
    // page they went to. The journal goes on with it, and thinking shows it
    // when they come back.
    if (url && !ctx.disposed) {
      window.solstoneOutside.openDelayed(url);
    }
  }

  async function refreshLocalModels() {
    state.localModels = await api('api/local/models');
    renderLocalModels();
  }

  async function refreshLocalAvailability() {
    const model = $('localModelSelect')?.value || '';
    const suffix = model ? `?model=${encodeURIComponent(model)}` : '';
    // Another model can be picked before this one's answer is in.
    const stillAsked = () => model === ($('localModelSelect')?.value || '');
    try {
      const availability = await api(`api/local/availability${suffix}`);
      if (stillAsked()) {
        state.localAvailability = availability;
        state.localAvailabilityModel = model;
      }
    } catch (error) {
      if (stillAsked() && !(error?.missed && state.localAvailabilityModel === model)) {
        state.localAvailability = {available: false, reason_code: 'availability_unavailable'};
      }
      throw error;
    } finally {
      renderAll();
    }
  }

  function selectedLocalModelId() {
    return $('localModelSelect')?.value || state.localModels[0]?.name || '';
  }

  function stopInstallPoll() {
    state.installPollGeneration += 1;
    state.installPollLive = false;
  }

  function stopRuntimePoll() {
    state.runtimePollGeneration += 1;
  }

  function stopConfidentialPoll() {
    state.confidentialPollGeneration += 1;
  }

  function applyConfidentialProviders(payload, generation) {
    if (generation !== undefined && generation !== state.confidentialPollGeneration) return false;
    if (payload) applyProvidersState(payload);
    renderAll();
    return true;
  }

  function startConfidentialPoll(initialStatus = null) {
    stopConfidentialPoll();
    const generation = state.confidentialPollGeneration;
    return pollConfidentialUntilTerminal({
      fetchStatus: refreshProvidersPayload,
      sleepFn: sleep,
      applyStatus: (payload) => applyConfidentialProviders(payload, generation),
      isCurrent: () => generation === state.confidentialPollGeneration,
      intervalMs: pollIntervalMs,
      maxElapsedMs: confidentialPollMaxMs,
      initialStatus,
      onMissed: (err) => {
        if (generation !== state.confidentialPollGeneration) return;
        setMessage('confidentialLaneOperation', copy.byo_setup?.chatgpt?.poll_failed || err.message);
      },
    })
      .then((payload) => {
        if (generation !== state.confidentialPollGeneration) return;
        if (payload === null) {
          if (clearConfidentialInProgressOperation(state.providers.active_lane)) {
            renderAll();
          }
          return;
        }
        stopConfidentialPoll();
        // It may have been on before too, with another subscription.
        if (activeBrain().kind === 'confidential') {
          forgetAccess();
          renderAccess();
          readAccess();
        }
        return payload;
      })
      .catch((err) => {
        handleConfidentialPollError({
          generation,
          currentGeneration: () => state.confidentialPollGeneration,
          clearOperation: () => {
            if (clearConfidentialInProgressOperation(state.providers.active_lane)) {
              renderAll();
            }
          },
          stopPoll: stopConfidentialPoll,
          showError: showConfidentialError,
          error: err,
        });
      });
  }

  async function fetchInstallStatus(model = selectedLocalModelId()) {
    if (!model) return null;
    return api(`api/local/bootstrap/status?model=${encodeURIComponent(model)}`);
  }

  async function fetchLocalRuntime() {
    return api('api/local/runtime');
  }

  function applyLocalRuntime(status, generation) {
    if (generation !== undefined && generation !== state.runtimePollGeneration) return false;
    const currentRevision = state.providers.local_runtime?.health_revision;
    const nextRevision = status?.health_revision;
    const currentRetryRevision = state.providers.local_runtime?.retry_revision;
    const nextRetryRevision = status?.retry_revision;
    if (
      (
        Number.isInteger(currentRevision)
        && Number.isInteger(nextRevision)
        && nextRevision < currentRevision
      )
      || (
        Number.isInteger(currentRetryRevision)
        && Number.isInteger(nextRetryRevision)
        && nextRetryRevision < currentRetryRevision
      )
    ) {
      return false;
    }
    state.providers.local_runtime = status || null;
    renderAll();
    return true;
  }

  function startRuntimePoll(initialStatus = state.providers.local_runtime) {
    stopRuntimePoll();
    const generation = state.runtimePollGeneration;
    return pollLocalRuntimeUntilStable({
      fetchStatus: fetchLocalRuntime,
      sleepFn: setupSleep,
      applyStatus: (status) => {
        if (generation === state.runtimePollGeneration) localPollAnswered();
        applyLocalRuntime(status, generation);
      },
      isCurrent: () => generation === state.runtimePollGeneration,
      intervalMs: pollIntervalMs,
      initialStatus,
      onMissed: (err) => {
        if (generation === state.runtimePollGeneration) localPollMissed(err);
      },
    })
      .then(() => {
        if (generation === state.runtimePollGeneration) stopRuntimePoll();
      })
      .catch((err) => {
        if (generation !== state.runtimePollGeneration) return;
        markLocalRuntimeStale();
        showLocalSetupFailure(err);
      });
  }

  function markLocalRuntimeStale() {
    stopRuntimePoll();
    state.providers.local_runtime = {
      status: 'stale',
      phase: 'state-stale',
      reason_code: 'refresh-failed',
      health_revision: null,
      desired_fingerprint_sha256: null,
      retry_revision: null,
      retry_pending: false,
      can_retry: false,
      poll: false,
      updated_at: null,
    };
    renderAll();
  }

  async function refreshLocalRuntime({autoResume = false} = {}) {
    let status;
    try {
      status = await fetchLocalRuntime();
    } catch (err) {
      // What was read before stays when this read got no answer.
      if (!err?.missed || !state.providers.local_runtime) markLocalRuntimeStale();
      else if (autoResume) startRuntimePoll();
      throw err;
    }
    applyLocalRuntime(status);
    if (status?.poll === true && autoResume) {
      startRuntimePoll(status);
    } else {
      stopRuntimePoll();
    }
    return status;
  }

  function applyLocalInstallStatus(status, generation) {
    if (generation !== undefined && generation !== state.installPollGeneration) return false;
    state.install = status || null;
    renderAll();
    return true;
  }

  // What an install that has finished changes besides its own status.
  function readInstalledModel() {
    return Promise.all([
      refreshProviders(),
      refreshLocalAvailability(),
      refreshLocalRuntime({autoResume: true}),
    ]).catch(showLocalSetupFailure);
  }

  function startInstallPoll(initialStatus = null, {afterCancel = false} = {}) {
    const model = selectedLocalModelId();
    if (!model) return null;
    stopInstallPoll();
    state.installPollLive = true;
    const generation = state.installPollGeneration;
    return pollLocalInstallUntilTerminal({
      fetchStatus: () => fetchInstallStatus(model),
      sleepFn: setupSleep,
      applyStatus: (status) => {
        if (generation === state.installPollGeneration) localPollAnswered();
        applyLocalInstallStatus(status, generation);
      },
      isCurrent: () => generation === state.installPollGeneration,
      intervalMs: pollIntervalMs,
      initialStatus,
      onMissed: (err) => {
        if (generation === state.installPollGeneration) localPollMissed(err);
      },
    })
      .then((status) => {
        if (generation !== state.installPollGeneration) return;
        if (installIsTerminal(status)) {
          stopInstallPoll();
          if (afterCancel) {
            clearLocalSetupError();
            renderLocal();
          }
          if (status?.install_state === 'installed') readInstalledModel();
        }
      })
      .catch((err) => {
        handleInstallPollError({
          generation,
          currentGeneration: () => state.installPollGeneration,
          clearInstallStatus: () => applyLocalInstallStatus(null, generation),
          stopPoll: stopInstallPoll,
          showError: () => showLocalSetupFailure(err),
          error: err,
        });
      });
  }

  async function refreshInstallStatus({autoResume = false} = {}) {
    const generation = state.installPollGeneration;
    let status;
    try {
      status = await fetchInstallStatus();
    } catch (err) {
      if (err?.missed && autoResume && generation === state.installPollGeneration && installIsInFlight(state.install)) {
        startInstallPoll(state.install);
      }
      throw err;
    }
    if (!applyLocalInstallStatus(status, generation)) return status;
    if (installIsInFlight(status) && autoResume) {
      startInstallPoll(status);
    } else if (installIsTerminal(status)) {
      stopInstallPoll();
    }
    return status;
  }

  // What the journal answers before it touches the saved choice.
  const providerRefusals = [...settingRefusals, 'chatgpt_sign_in_required', 'chatgpt_not_eligible', 'model_not_found', 'model_missing'];

  // Every choice of what thinks sets the same one thing.
  // `late` is what `change` needs to draw an ending that comes afterwards.
  function chooseProvider(payload, shown, late) {
    return change('api/providers', {
      method: 'PUT',
      body: JSON.stringify(payload),
      subject: 'chosen-provider',
      kind: 'provider',
      repeatable: true,
      refused: providerRefusals,
      read: 'api/providers',
      shown,
      ...late,
    });
  }

  // Answers whether the lane is on by now. It isn't when something else was
  // chosen meanwhile.
  async function switchLane(lane, provider = laneProvider(lane), {finish, ...late} = {}) {
    const payload = {lane};
    if (lane === 'byo') payload.provider = provider;
    const applied = async (end) => {
      const nextProviders = await end;
      if (!nextProviders) return false;
      applyProvidersState(nextProviders);
      renderAll();
      followBrainCheck();
      return true;
    };
    return applied(chooseProvider(payload, (now) => now.active_lane?.lane === lane
      && (lane !== 'byo' || now.active?.provider === provider), {...late, finish: (end) => finish(applied(end))}));
  }

  // The page a press was made on, asked again once its reply is in: an owner
  // who has gone somewhere else since is left there.
  function pageOfPress() {
    const hash = window.location.hash;
    return () => window.location.hash === hash;
  }

  // Tells a failure itself: `fail` puts it on `line`.
  async function activateLane(target, line, fail) {
    const brain = activeBrain();
    if (brain.kind !== 'none' && brain.kind !== target && laneIsUsable(target)) {
      state.pendingSwitchTarget = target;
      renderLaneSwitch();
      showView('lane-switch');
      return;
    }
    const stillHere = pageOfPress();
    if (target === 'local') clearLocalSetupError();
    const finish = async (end) => {
      try {
        if (!await end) return;
      } catch (err) {
        fail(target === 'local' ? localSetupRefusal(err, 'activate') : err);
        return;
      }
      if (target === 'local') {
        clearLocalSetupError();
        // It is on by now; the setup page reads this again and says if it can't.
        await refreshLocalRuntime({autoResume: true}).catch(() => {});
        if (stillHere()) showView('local-setup');
        return;
      }
      if (stillHere()) showView('main');
    };
    const done = () => {
      if (target === 'local') clearLocalSetupError();
      setMessage(line, '');
    };
    await finish(switchLane(target, undefined, {line, done, finish}));
  }

  function turnOnIsOpen() {
    return !confidentialOperationIsTerminal(state.providers.active_lane?.confidential_operation);
  }

  // Reads again what the journal says of a turn-on, and follows one that is open.
  async function followOpenTurnOn() {
    await refreshProviders();
    if (!turnOnIsOpen()) return;
    showConfidentialError('');
    renderAll();
    await followTurnOn();
  }

  // Whether the page may still ask for a check by itself once a turn-on is done.
  // After the PIN was needed, that takes a press.
  let turnOnStill = window.solContinuity.visit();
  async function followTurnOn() {
    const completed = await startConfidentialPoll();
    if (completed && turnOnStill() && confidentialEnableNeedsRecheck(completed.active_lane)) {
      try {
        await refreshConfidentialReadiness();
      } catch (err) {
        showConfidentialError(err.message);
      }
    }
  }

  async function enableConfidential() {
    turnOnStill = window.solContinuity.visit();
    // Whether there is a turn-on to follow.
    const begun = async (end, opens) => {
      let start;
      try {
        start = await end;
      } catch (err) {
        // A turn-on this page didn't know about may be open. Then its own line,
        // its "continue in browser" link and how it ends show instead.
        await refreshProviders().catch(() => {});
        if (turnOnIsOpen()) return true;
        showConfidentialError(err.message);
        return false;
      }
      if (!start) return false;
      showConfidentialError('');
      if (state.providers.active_lane) {
        state.providers.active_lane.confidential_operation = start?.operation || null;
        renderAll();
      }
      if (opens) openConsentTab(start?.operation);
      return true;
    };
    // The press is the turn-on's write and its first draw; the poll that
    // follows it is not, so focus moves when the turn-on has started.
    const started = await pressing($('confidentialEnable'), () => [$('confidentialLaneOperationLink')], async () => {
      showConfidentialError('');
      return begun(change('api/confidential/enable', {
        subject: 'confidential',
        kind: 'turn-on',
        refused: [...settingRefusals, 'service_busy'],
        read: 'api/providers',
        first: () => {},
        shown: (now, was) => Boolean(now.active_lane?.confidential_operation)
          && JSON.stringify(now.active_lane.confidential_operation) !== JSON.stringify(was.active_lane?.confidential_operation),
        made: (now) => ({operation: now.active_lane.confidential_operation}),
        line: 'confidentialLaneOperation',
        show: showConfidentialError,
        // No window opens by itself so long after the press; its link shows.
        finish: async (end) => { if (await begun(end, false)) followTurnOn(); },
        reread: () => followOpenTurnOn().catch(() => {}),
      }), true);
    });
    if (started) await followTurnOn();
  }

  async function recheckConfidential() {
    showConfidentialError('');
    await refreshConfidentialReadiness();
  }

  function formatLocalDownloadSize(bytes) {
    const n = Number(bytes || 0);
    if (!Number.isFinite(n) || n <= 0) return '';
    if (n >= 1e9) return `${window.JournalI18n.decimal(n / 1e9, 1)} GB`;
    if (n >= 1e6) return `${Math.round(n / 1e6)} MB`;
    return '';
  }

  function formatSpeechBytes(bytes) {
    const n = Number(bytes);
    if (!Number.isFinite(n) || n < 0) return '';
    if (n === 0) return '0 MB';
    if (n >= 1e9) return `${window.JournalI18n.decimal(n / 1e9, 1)} GB`;
    if (n >= 1e6) return `${Math.round(n / 1e6)} MB`;
    if (n >= 1e3) return `${Math.round(n / 1e3)} KB`;
    return `${Math.round(n)} B`;
  }

  function providerShortName(provider) {
    if (provider === 'anthropic') return 'Anthropic';
    if (provider === 'openai') return 'OpenAI';
    if (provider === 'google') return 'Google';
    if (provider === 'chatgpt') return 'ChatGPT';
    return providerLabel(provider);
  }

  function renderConfidentialSpeechClause(fallback) {
    const speechState = fallback.local_speech_state;
    const langName = fallback.local_speech_language_autonym || fallback.local_speech_language_tag || '';
    if (speechState === 'ready') {
      if (fallback.local_speech_predecessor_usable && fallback.local_speech_update_status === 'failed' && langName) {
        return window.JournalI18n.render('journal.window.thinking.confidential.off.speech.clause.ready.predecessor.update.failed', [['language', langName]]);
      }
      if (fallback.local_speech_predecessor_usable && langName) {
        return window.JournalI18n.render('journal.window.thinking.confidential.off.speech.clause.ready.predecessor', [['language', langName]]);
      }
      return window.JournalI18n.render('journal.window.thinking.confidential.off.speech.clause.ready');
    }
    if (speechState === 'will_download_on_first_recording') {
      const zeroIncTotal = fallback.local_speech_total_bytes_complete === true
        && typeof fallback.local_speech_download_bytes === 'number'
        && fallback.local_speech_download_bytes === 0;
      if (zeroIncTotal) {
        return window.JournalI18n.render('journal.window.thinking.confidential.off.speech.clause.will.use.installed', [
          ['language', langName],
        ]);
      }
      const totalComplete = fallback.local_speech_total_bytes_complete === true && Number(fallback.local_speech_download_bytes) > 0;
      if (totalComplete) {
        return window.JournalI18n.render('journal.window.thinking.confidential.off.speech.clause.will.download.total', [
          ['language', langName],
          ['total_size', formatSpeechBytes(fallback.local_speech_download_bytes)],
        ]);
      }
      return window.JournalI18n.render('journal.window.thinking.confidential.off.speech.clause.will.download.model.only', [
        ['language', langName],
        ['model_size', formatSpeechBytes(fallback.local_speech_model_bytes || 0)],
      ]);
    }
    if (speechState === 'metered_hold') {
      return window.JournalI18n.render('journal.window.thinking.confidential.off.speech.clause.metered', [['language', langName]]);
    }
    if (speechState === 'manual_install_required') {
      return window.JournalI18n.render('journal.window.thinking.confidential.off.speech.clause.manual', [['language', langName]]);
    }
    if (speechState === 'suppressed_on_host') {
      return window.JournalI18n.render('journal.window.thinking.confidential.off.speech.clause.suppressed', [['language', langName]]);
    }
    if (speechState === 'low_disk' || speechState === 'failed_integrity' || speechState === 'failed_runtime') {
      return window.JournalI18n.render('journal.window.thinking.confidential.off.speech.clause.needs.setup', [['language', langName]]);
    }
    if (speechState === 'unsupported_host') {
      return window.JournalI18n.render('journal.window.thinking.confidential.off.speech.clause.unsupported.host', [['language', langName]]);
    }
    if (speechState === 'unsupported_language' || speechState === 'unsupported_for_language') {
      return window.JournalI18n.render('journal.window.thinking.confidential.off.speech.clause.unsupported.language', [['language', langName]]);
    }
    if (!langName) {
      return window.JournalI18n.render('journal.window.thinking.confidential.off.speech.clause.unknown.generic');
    }
    return window.JournalI18n.render('journal.window.thinking.confidential.off.speech.clause.unknown', [['language', langName]]);
  }

  function confidentialFallbackInfo() {
    const fallback = state.providers?.confidential_fallback || {};
    const provider = fallback.prior_provider || null;
    const localSpeech = fallback.local_speech_available !== false;
    const audioWasConfidential = confidentialAudioSetting(state.providers?.active_lane);
    const hasTypedSpeechState = audioWasConfidential && typeof fallback.local_speech_state === 'string' && fallback.local_speech_state.length > 0;
    const speechClause = hasTypedSpeechState ? renderConfidentialSpeechClause(fallback) : null;
    const speechSuffix = !audioWasConfidential
      ? 'no.speech'
      : (localSpeech ? 'local.speech' : 'pause.speech');
    const shortName = providerShortName(provider);
    if (provider === 'anthropic' || provider === 'openai' || provider === 'google') {
      return {
        provider,
        body: speechClause
          ? window.JournalI18n.render('journal.window.thinking.confidential.off.body.dynamic.key', [['provider', shortName], ['speech_clause', speechClause]])
          : window.JournalI18n.render(`journal.window.thinking.confidential.off.body.key.${speechSuffix}`, [['provider', shortName]]),
        confirmLabel: window.JournalI18n.render(
          'journal.window.thinking.confidential.off.confirm.action.provider',
          [['provider', shortName]],
        ),
      };
    }
    if (provider === 'chatgpt') {
      return {
        provider,
        body: speechClause
          ? window.JournalI18n.render('journal.window.thinking.confidential.off.body.dynamic.chatgpt', [['speech_clause', speechClause]])
          : window.JournalI18n.render(`journal.window.thinking.confidential.off.body.chatgpt.${speechSuffix}`),
        confirmLabel: window.JournalI18n.render(
          'journal.window.thinking.confidential.off.confirm.action.provider',
          [['provider', 'ChatGPT']],
        ),
      };
    }
    if (provider === 'local') {
      if (fallback.prior_local_endpoint_set) {
        return {
          provider,
          body: speechClause
            ? window.JournalI18n.render('journal.window.thinking.confidential.off.body.dynamic.endpoint', [['speech_clause', speechClause]])
            : window.JournalI18n.render(`journal.window.thinking.confidential.off.body.endpoint.${speechSuffix}`),
          confirmLabel: window.JournalI18n.render('journal.window.thinking.confidential.off.confirm.action.endpoint'),
        };
      }
      return {
        provider,
        body: speechClause
          ? window.JournalI18n.render('journal.window.thinking.confidential.off.body.dynamic.local', [['speech_clause', speechClause]])
          : window.JournalI18n.render(`journal.window.thinking.confidential.off.body.local.${speechSuffix}`),
        confirmLabel: window.JournalI18n.render('journal.window.thinking.confidential.off.confirm.action.local'),
      };
    }
    return {
      provider: null,
      body: speechClause
        ? window.JournalI18n.render('journal.window.thinking.confidential.off.body.dynamic.pause', [['speech_clause', speechClause]])
        : window.JournalI18n.render(`journal.window.thinking.confidential.off.body.pause.${speechSuffix}`),
      confirmLabel: window.JournalI18n.render('journal.window.thinking.confidential.off.confirm.action.pause'),
    };
  }

  // Says what thinks now, as the last read has it, and never what was to follow.
  function confidentialOffReceipt() {
    const {lane} = activeLanePayload();
    const provider = state.providers.active?.provider;
    if (!lane || lane === 'unknown') {
      return window.JournalI18n.render('journal.window.thinking.thinking.response.error.or.detail.confidential.processing.is.not.active');
    }
    if (lane === 'none' || !provider) return window.JournalI18n.render('journal.window.thinking.confidential.off.receipt.pause');
    if (provider === 'chatgpt') return window.JournalI18n.render('journal.window.thinking.confidential.off.receipt.chatgpt');
    if (provider === 'local') {
      return userEndpointConfigured()
        ? window.JournalI18n.render('journal.window.thinking.confidential.off.receipt.endpoint')
        : window.JournalI18n.render('journal.window.thinking.confidential.off.receipt.local');
    }
    return window.JournalI18n.render('journal.window.thinking.confidential.off.receipt.key', [['provider', providerShortName(provider)]]);
  }

  function renderConfidentialOffReceipt() {
    const receipt = $('confidentialOffReceipt');
    if (!receipt || receipt.hidden) return;
    if (confidentialProvenancePresent()) writeHidden(receipt, true);
    else setText('confidentialOffReceiptText', confidentialOffReceipt());
  }

  // For when the journal has turned it off. Nothing here goes on calling it
  // active, however long `reads` take and whatever they answer, and until one
  // has said what thinks instead, that isn't known.
  async function confidentialIsOff(reads) {
    forgetAccess();
    const active = activeLanePayload();
    if (!active.confidential_enabled && !active.confidential_provenance_configured) {
      await reads();
      return;
    }
    const attestation = active.confidential_attestation;
    Object.assign(state.providers, {
      active: {},
      brain: {state: 'unknown'},
      // It held the address of confidential processing, not one of the owner's.
      local_override: {},
      active_lane: {
        ...active,
        lane: 'unknown',
        confidential_enabled: false,
        confidential_provenance_configured: false,
        confidential_operation: null,
        confidential_attestation: confidentialOffered(attestation) ? {state: 'off'} : attestation,
      },
    });
    askingLane = true;
    renderAll();
    await reads();
    followLane();
  }

  // Asks what thinks now until a read has said, a limited number of times.
  async function followLane() {
    for (let attempt = 0; attempt < 20 && laneUnknown(); attempt += 1) {
      await sleep(pollIntervalMs * 2);
      if (laneUnknown()) await refreshProviders().catch(() => {});
    }
    askingLane = false;
    if (laneUnknown()) renderAll();
  }

  function chatgptUnlinkBody() {
    const signedIn = Boolean(state.chatgpt.status?.signed_in);
    if (!signedIn) {
      return window.JournalI18n.render('journal.window.thinking.chatgpt.unlink.confirm.body.signed.out');
    }
    const isActive = activeBrain().kind === 'byo' && activeBrain().provider === 'chatgpt';
    return window.JournalI18n.render(
      isActive
        ? 'journal.window.thinking.chatgpt.unlink.confirm.body'
        : 'journal.window.thinking.chatgpt.unlink.confirm.body.inactive',
    );
  }

  function hideAllThinkingConfirms() {
    for (const id of [
      'confidentialDisableConfirm',
      'byoClearKeyConfirm',
      'localEndpointClearConfirm',
      'localEndpointClearLocalConfirm',
      'chatgptSignOutConfirm',
      'chatgptCardUnlinkConfirm',
      'chatgptPanelUnlinkConfirm',
    ]) {
      setHidden(id, true);
    }
  }

  async function disableConfidential() {
    const stillHere = pageOfPress();
    showConfidentialError('');
    const finish = async (end) => {
      if (!await end) return;
      showConfidentialError('');
      await confidentialIsOff(() => Promise.all([refreshProviders(), refreshKeys(), refreshLocalAvailability()].map((read) => read.catch(() => {}))));
      if (stillHere()) showView('main');
      setText('confidentialOffReceiptText', confidentialOffReceipt());
      setHidden('confidentialOffReceipt', false);
    };
    // Nothing is listed as refused: a turn-on still running is stopped before
    // anything else, so an error can follow that.
    await finish(change('api/confidential/disable', {
      subject: 'confidential',
      kind: 'turn-off',
      repeatable: true,
      read: 'api/providers',
      shown: (now) => Boolean(now.active_lane) && !now.active_lane.confidential_enabled
        && !now.active_lane.confidential_provenance_configured,
      line: 'confidentialLaneOperation',
      show: showConfidentialError,
      finish: (end) => finish(end).then(() => setHidden('confidentialDisableConfirm', true), (err) => showConfidentialError(err.message)),
      reread: (made) => {
        const reads = () => followOpenTurnOn().catch(() => {});
        return made ? confidentialIsOff(reads) : reads();
      },
    }));
  }

  async function setConfidentialAudio(enabled) {
    if (confidentialAudio.busy || !confidentialAudio.known) {
      renderConfidentialTrust();
      return;
    }
    showConfidentialError('');
    const active = activeLanePayload();
    const data = {confidential_audio: enabled};
    if (Object.prototype.hasOwnProperty.call(active, 'speech_backend')) {
      data.backend = enabled ? 'confidential'
        : (['parakeet', 'parakeet-cpp'].includes(active.speech_backend) ? active.speech_backend : 'parakeet');
    }
    const finish = async (end) => {
      try {
        if (!await end) return;
      } catch (err) {
        // Show what is saved beside the reason.
        showConfidentialError(err.message);
        try {
          await refreshProviders({confirmAudio: true});
        } catch (readError) {
          confidentialAudio.known = false;
        }
        return;
      }
      showConfidentialError('');
      try {
        await refreshProviders({confirmAudio: true});
      } catch (_err) {
        // It was saved, so the choice is known without this read.
        if (state.providers.active_lane) {
          state.providers.active_lane.confidential_audio = !!enabled;
          if (data.backend) state.providers.active_lane.speech_backend = data.backend;
          confidentialAudio.known = true;
        }
      }
    };
    confidentialAudio.busy = true;
    confidentialAudio.choice = !!enabled;
    confidentialAudio.known = false;
    confidentialAudio.epoch += 1;
    stopConfidentialPoll();
    renderConfidentialTrust();
    try {
      await finish(change('/app/settings/api/config', {
        method: 'PUT',
        body: JSON.stringify({
          section: 'transcribe',
          data,
        }),
        subject: 'confidential-audio',
        kind: 'audio',
        repeatable: true,
        refused: settingRefusals,
        read: 'api/providers',
        shown: (now) => now.active_lane?.confidential_audio === !!enabled
          && (!data.backend || now.active_lane.speech_backend === data.backend),
        line: 'confidentialLaneOperation',
        show: showConfidentialError,
        finish: (end) => finish(end).then(renderConfidentialTrust),
        // The toggle can be used once a read has said where audio goes.
        reread: () => followOpenTurnOn().catch(() => {}),
      }));
    } finally {
      confidentialAudio.busy = false;
      renderConfidentialTrust();
    }
    // A turn-on that was being followed when this was pressed still is.
    if (turnOnIsOpen()) followTurnOn();
  }

  function refreshActiveBrainFromByo(provider, model, still) {
    if (!still()) return;
    requestBrainCheck().catch((err) => {
      if (!state.byoModelStatus[provider]) {
        state.byoModelStatus[provider] = {model, kind: 'error', message: err?.message || ''};
        if (selectedByoProvider() === provider && state.byoMode === 'model') renderByo();
      }
    });
  }

  function matchesActiveByoModel(provider, model) {
    return state.providers?.active?.provider === provider
      && Boolean(model)
      && String(state.providers?.active?.model || '').trim() === model;
  }

  function applyByoModelProbeFailure(provider, model, probe, {allowModeSwitch, still}) {
    delete state.byoModelVerified[provider];
    const reasonCode = probe?.reason_code || '';
    if (reasonCode === 'provider_key_invalid' || reasonCode === 'key_missing') {
      delete state.byoModelStatus[provider];
      state.byoKeyOverride[provider] = {
        reasonCode,
        serverValidationTimestamp: state.keys?.key_validation?.[provider]?.timestamp ?? null,
      };
      if (reasonCode === 'key_missing' && state.keys?.api_keys) {
        state.keys.api_keys[provider] = false;
      }
      if (allowModeSwitch) {
        resetByoDraft();
        state.byoMode = 'paste';
        renderByo();
      }
      return 'key_rejected';
    }
    state.byoModelStatus[provider] = {model, kind: 'reason', reasonCode};
    if (allowModeSwitch) {
      state.byoMode = 'model';
      renderByo();
    }
    if (reasonCode === 'provider_quota_exceeded' && matchesActiveByoModel(provider, model)) {
      refreshActiveBrainFromByo(provider, model, still);
    }
    return 'model_failed';
  }

  // Kept until the next press or provider, so a read's draw doesn't take it away.
  function showKeyFailure(text) {
    state.byoKeyFailure = text ? {provider: selectedByoProvider(), text} : null;
    setMessage('byoKeyStatus', text, text ? 'error' : '');
  }

  function saveByoKey() {
    const provider = laneProvider('byo');
    let value = $('byoKeyInput')?.value || '';
    const mark = markOf(value);
    const goes = chosen(`key:${provider}`, mark);
    const still = window.solContinuity.visit();
    const body = () => {
      const all = JSON.stringify({env_var: providerEnv[provider], value});
      value = '';
      return all;
    };
    return saveKeyOf(provider, value, api, () => (!goes() ? overtaken(provider) : change('api/keys', {
      method: 'PUT',
      body: body(),
      intent: mark,
      choice: mark,
      still,
      subject: `key:${provider}`,
      repeatable: true,
      refused: settingRefusals,
      // The journal asks the provider about the key once more before it saves.
      limitMs: 120000,
      read: 'api/keys',
      first: () => {},
      // A key put in another's place can't be told from it: when a key was
      // checked moves with every check of the one that is there.
      shown: (now, was) => was.api_keys?.[provider] !== true && now.api_keys?.[provider] === true,
      // An earlier press that shows as a key may have been another's.
      again: true,
      line: 'byoKeyStatus',
      show: showKeyFailure,
      done: () => {
        state.byoKeyFailure = null;
        renderByo();
      },
      // The key was checked before it went.
      finish: (end) => saveKeyOf(provider, mark, async () => ({valid: true}), () => end, mark).catch((err) => showKeyFailure(err.message)),
    })));
  }

  async function saveKeyOf(provider, value, checkFn, saveFn, mark = markOf(value)) {
    const envVar = providerEnv[provider];
    const itsStep = () => selectedByoProvider() === provider && state.byoMode === 'paste';
    // An owner who is typing another key by now has gone on too.
    const stillHere = () => itsStep() && markOf($('byoKeyInput')?.value || '') === mark;
    state.byoKeyFailure = null;
    let result;
    try {
      result = await runByoKeyCheckFlow({
        apiFn: checkFn,
        saveFn,
        stillHere,
        applyKeys: async (keys) => {
          state.keys = keys;
          delete state.byoModelStatus[provider];
          delete state.byoModelVerified[provider];
          delete state.byoKeyOverride[provider];
          if (state.providers?.active?.provider === provider) {
            try {
              const providers = await refreshProvidersPayload();
              applyProvidersState(providers);
            } catch (err) {
              state.byoModelStatus[provider] = {
                model: preselectByoModel(provider, state.providers),
                kind: 'error',
                message: err?.message || '',
              };
            }
          }
        },
        provider,
        providerName: providerLabel(provider),
        envVar,
        value,
        text: copy.byo_setup || {},
        providersPayload: state.providers,
        setMode: (mode) => {
          state.byoMode = mode;
        },
        selectModel: (model) => {
          state.byoSelectedModel = model;
        },
        resetDraft: resetByoDraft,
        renderFn: renderByo,
        showStatus: (message, tone) => setMessage('byoKeyStatus', message, tone),
      });
    } catch (err) {
      if (itsStep()) throw err;
      tellElsewhere(providerLabel(provider), err.message);
      return;
    }
    if (result.status === 'moved') {
      // On its step the line says what is saved by now.
      if (itsStep()) renderByo();
      if (result.failure) tellElsewhere(providerLabel(provider), result.failure);
      else if (!itsStep()) tellElsewhere(providerLabel(provider), byoKeyCheckResult(providerLabel(provider), result.validation.timestamp), 'circle-check');
      return;
    }
    if (result.status === 'invalid' && state.byoKeyOverride?.[provider]) {
      state.byoKeyOverride[provider].reasonCode = result.validation?.reason_code || state.byoKeyOverride[provider].reasonCode;
    }
    // Saved or turned down, the key is done with; anything typed since isn't.
    if (result.done && $('byoKeyInput') && markOf($('byoKeyInput').value) === mark) $('byoKeyInput').value = '';
  }

  async function clearByoKey() {
    const provider = laneProvider('byo');
    const stillHere = () => selectedByoProvider() === provider;
    const typed = markOf($('byoKeyInput')?.value || '');
    state.byoKeyFailure = null;
    const finish = async (end) => {
      let result;
      try {
        result = await end;
      } catch (err) {
        if (stillHere()) throw err;
        tellElsewhere(providerLabel(provider), err.message);
        return;
      }
      if (!result) return;
      state.byoKeyFailure = null;
      state.keys = result;
      delete state.byoModelStatus[provider];
      delete state.byoModelVerified[provider];
      delete state.byoKeyOverride[provider];
      if (state.providers.byo_models) delete state.providers.byo_models[provider];
      if (state.providers.confidential_fallback?.prior_provider === provider) {
        state.providers.confidential_fallback.prior_provider = null;
        setHidden('confidentialDisableConfirm', true);
      }
      if (provider === 'google') {
        clearByoModelResolutionTargets();
        state.providers.configuration_guidance = null;
      }
      if (stillHere()) {
        resetByoDraft();
        state.byoMode = 'paste';
        if ($('byoKeyInput') && markOf($('byoKeyInput').value) === typed) $('byoKeyInput').value = '';
      }
      renderAll();
      await refreshProviders().catch(() => {});
    };
    await finish(change('api/keys', {
      method: 'PUT',
      body: JSON.stringify({env_var: providerEnv[provider], value: ''}),
      subject: `key:${provider}`,
      repeatable: true,
      refused: settingRefusals,
      read: 'api/keys',
      shown: (now) => now.api_keys?.[provider] === false,
      line: 'byoKeyStatus',
      show: showKeyFailure,
      finish: (end) => finish(end).then(() => setHidden('byoClearKeyConfirm', true), (err) => showKeyFailure(err.message)),
    }));
  }

  async function recheckByoKey() {
    const provider = laneProvider('byo');
    const providerName = providerLabel(provider);
    const still = window.solContinuity.visit();
    let probedModel = '';
    const stillViewingModel = () => selectedByoProvider() === provider && state.byoMode === 'model';
    state.byoModelStatus[provider] = {
      model: '',
      kind: 'checking',
      message: window.JournalI18n.render('journal.window.thinking.keys.checking.provider', [['provider_name', String(providerName)]]),
    };
    if (stillViewingModel()) renderByo();
    try {
      const result = await api('api/validate-keys', {method: 'POST'});
      state.keys.key_validation = result.key_validation || {};
      delete state.byoKeyOverride[provider];
      const validation = state.keys.key_validation?.[provider] || {};
      if (!byoModelStepAllowed(provider, validation)) {
        delete state.byoModelStatus[provider];
        delete state.byoModelVerified[provider];
        if (stillViewingModel()) {
          resetByoDraft();
          state.byoMode = 'paste';
          renderByo();
        }
        return;
      }
      const model = String((selectedByoProvider() === provider ? state.byoSelectedModel : '') || preselectByoModel(provider, state.providers) || '').trim();
      if (stillViewingModel() && !state.byoSelectedModel) state.byoSelectedModel = model;
      if (validation.probe_reason_code === 'provider_quota_exceeded') {
        delete state.byoModelVerified[provider];
        delete state.byoModelStatus[provider];
        if (stillViewingModel()) renderByo();
        if (matchesActiveByoModel(provider, model)) {
          refreshActiveBrainFromByo(provider, model, still);
        }
        return;
      }
      if (model) {
        probedModel = model;
        state.byoModelStatus[provider] = {
          model,
          kind: 'checking',
          message: window.JournalI18n.render('journal.window.thinking.keys.model.checking', [['model_name', model]]),
        };
        if (stillViewingModel()) renderByo();
        if (!still()) throw new Error(window.SolWrites.unsettledText('not_sent'));
        const probe = await api('api/validate-model', {
          method: 'POST',
          body: JSON.stringify({provider, model}),
        });
        if (probe?.valid !== true) {
          applyByoModelProbeFailure(provider, model, probe, {allowModeSwitch: stillViewingModel(), still});
          return;
        }
        delete state.byoModelStatus[provider];
        delete state.byoKeyOverride[provider];
        state.byoModelVerified[provider] = {
          model,
          validationTimestamp: validation.timestamp ?? null,
          brainObservedAt: state.providers?.brain?.evidence?.observed_at ?? null,
        };
        if (stillViewingModel()) renderByo();
        if (matchesActiveByoModel(provider, model) && state.providers?.brain?.state !== 'ready') {
          refreshActiveBrainFromByo(provider, model, still);
        }
        return;
      }
      delete state.byoModelStatus[provider];
      if (stillViewingModel()) renderByo();
    } catch (err) {
      state.byoModelStatus[provider] = {model: probedModel, kind: 'error', message: err?.message || ''};
      if (stillViewingModel()) renderByo();
    }
  }

  async function saveByoModel() {
    const provider = laneProvider('byo');
    const model = String(state.byoSelectedModel || '').trim();
    if (!model) return;
    const targets = state.byoModelResolutionTargets.slice();
    // With confidential processing on, the model is only kept for afterwards.
    const kept = targets.includes('confidential_prior');
    const choice = JSON.stringify([provider, model]);
    const goes = chosen('chosen-provider', choice, `key:${provider}`);
    const still = window.solContinuity.visit();
    await saveModelOf(provider, model, targets, still, api, (body) => (!goes() ? overtaken(provider) : chooseProvider(body, (now) => now.byo_models?.[provider] === model
      && (kept
        ? !(now.configuration_guidance?.[googleModelResolutionTargetsField] || []).includes('confidential_prior')
        : now.active?.provider === provider && now.active?.model === model), {
      choice,
      still,
      line: 'byoModelStatus',
      show: (text) => {
        if (text) state.byoModelStatus[provider] = {model, kind: 'error', message: text};
        else delete state.byoModelStatus[provider];
        renderByo();
      },
      // Kept for each provider, whichever one shows.
      left: () => state.byoModelStatus[provider]?.message === window.SolWrites.unsettledText('unconfirmed'),
      done: () => {
        delete state.byoModelStatus[provider];
        renderByo();
        tellModelSaved(model);
      },
      // The model was tried before it went.
      finish: (end) => saveModelOf(provider, model, targets, still, async () => ({valid: true}), () => end),
    })));
  }

  // For an owner who isn't taken to the lanes, which show it.
  function tellModelSaved(model) {
    tellElsewhere(model, copy.byo_setup?.tuning?.saved || '', 'circle-check');
  }

  async function saveModelOf(provider, model, googleModelResolutionTargets, still, probeFn, saveFn) {
    const stillViewingModel = () => selectedByoProvider() === provider && state.byoMode === 'model';
    const stillHere = pageOfPress();
    let result;
    try {
      result = await runByoModelSaveFlow({
        apiFn: probeFn,
        saveFn,
        applyProviders: (providers) => {
          delete state.byoModelStatus[provider];
          delete state.byoKeyOverride[provider];
          applyProvidersState(providers);
          state.byoModelVerified[provider] = {
            model,
            validationTimestamp: state.keys?.key_validation?.[provider]?.timestamp ?? null,
            brainObservedAt: providers?.brain?.evidence?.observed_at ?? null,
          };
        },
        onChecking: (message) => {
          state.byoModelStatus[provider] = {model, kind: 'checking', message};
          if (stillViewingModel()) renderByo();
        },
        onProbeFailed: (probe) => applyByoModelProbeFailure(provider, model, probe, {allowModeSwitch: stillViewingModel(), still}),
        onRestored: (message) => {
          state.byoModelStatus[provider] = {model, kind: 'ok', message};
          if (stillViewingModel()) renderByo();
        },
        onSaveFailed: (err) => {
          state.byoModelStatus[provider] = {model, kind: 'error', message: err?.message || ''};
          if (stillViewingModel()) renderByo();
        },
        provider,
        model,
        googleModelResolutionTargets,
        renderFn: renderByo,
      });
    } catch (err) {
      state.byoModelStatus[provider] = {model, kind: 'error', message: err?.message || ''};
      if (stillViewingModel()) renderByo();
      return;
    }
    if (result.status === 'saved') {
      clearByoModelResolutionTargets();
      if (stillHere() && stillViewingModel() && ['', model].includes(state.byoSelectedModel)) showView('main');
      else tellModelSaved(model);
      renderAll();
      followBrainCheck();
    } else if (result.status === 'restored') {
      clearByoModelResolutionTargets();
    } else if (result.status === 'dropped' && !ctx.disposed && state.byoModelStatus[provider]?.model === model) {
      // Something else was chosen, and nothing is being tried here any more.
      delete state.byoModelStatus[provider];
      renderByo();
    }
  }

  // The address as the journal keeps it: trimmed, its scheme in lower case, and
  // without the ending every such service shares.
  function keptEndpointUrl(url) {
    return String(url).trim().replace(/^https?:/i, (scheme) => scheme.toLowerCase())
      .replace(/\/+$/, '').replace(/\/v1$/, '').replace(/\/+$/, '');
  }

  // Whether two spellings of an address are one place, as the journal decides it:
  // the case of the host and a default port that is written out don't count.
  function sameEndpointUrl(left, right) {
    const place = (url) => keptEndpointUrl(url).replace(/^(https?):\/\/([^/?#]*@)?([^/?#]*)/, (_all, scheme, who = '', host) => (
      `${scheme}://${who}${host.toLowerCase().replace(scheme === 'https' ? /:443$/ : /:80$/, '')}`));
    return place(left) === place(right);
  }

  // The address as the journal has it after a save: the same place saved again
  // keeps the spelling it has.
  function storedEndpointUrl(saved) {
    return (url) => (saved && sameEndpointUrl(url, saved) ? saved : keptEndpointUrl(url));
  }

  async function saveLocalEndpoint() {
    const payload = {
      endpoint_url: $('localEndpointUrl')?.value || '',
      served_model_id: $('localEndpointModel')?.value || '',
    };
    const credential = $('localEndpointCredential')?.value || '';
    if (credential) payload.credential = credential;
    const withCredential = credential !== '';
    const mark = markOf(credential);
    const picked = {provider: selectedByoProvider(), mode: state.byoMode};
    const url = keptEndpointUrl(payload.endpoint_url);
    const servedModel = payload.served_model_id.trim();
    // Only the address and the model can be read back, and whether there is a
    // credential. A new credential for the same two can't be told from the old.
    const holds = ({local_override: kept}) => Boolean(kept) && sameEndpointUrl(kept.endpoint_url || '', url) && kept.served_model_id === servedModel
      && (!withCredential || kept.credential_configured === true);
    const endpointSaved = window.JournalI18n.render('journal.window.thinking.window.state.text.endpoint.saved');
    const intent = JSON.stringify({...payload, credential: withCredential && mark});
    const goes = chosen('chosen-provider', intent);
    const still = window.solContinuity.visit();
    // Whether it is still there, as far as this page knows: once it has been
    // cleared, the line is about that.
    const kept = chosen('own-endpoint', intent);
    const there = () => kept() && state.providers.local_override?.enabled !== false;
    const inUse = () => activeLanePayload().lane === 'byo' && state.providers.active?.provider === 'local';
    const stillHere = () => selectedByoProvider() === 'local' && state.byoMode === 'endpoint'
      && ['', url].includes(keptEndpointUrl($('localEndpointUrl')?.value || ''))
      && ['', servedModel].includes(($('localEndpointModel')?.value || '').trim()) && !$('localEndpointCredential')?.value;
    const useIt = async (end, {late = false} = {}) => {
      let result;
      let unlogged = '';
      try {
        result = await end;
        if (!result) return;
      } catch (err) {
        if (err?.reasonCode !== 'settings_saved_unlogged') throw err;
        // The endpoint was saved (and has been read again); finish what saving does
        // and stay here so the owner reads what happened.
        unlogged = err.message;
        result = {local_endpoint: state.providers.local_override};
      }
      if (!kept()) return;
      state.providers.local_override = result.local_endpoint || {};
      if ($('localEndpointCredential') && markOf($('localEndpointCredential').value) === mark) $('localEndpointCredential').value = '';
      if (selectedByoProvider() === picked.provider && state.byoMode === picked.mode) {
        setSelectedByoProvider('local');
        state.byoMode = 'endpoint';
      }
      if (!goes()) {
        tellElsewhere(endpointSaved, window.SolWrites.unsettledText('not_sent'));
        await refreshProviders().catch(() => {});
        return;
      }
      // The endpoint is saved, whatever became of thinking with it.
      const both = (err) => new Error([there() && (unlogged || endpointSaved), err.message].filter(Boolean).join('\n'));
      let used;
      try {
        // Only a press sends something.
        if (late && !inUse()) {
          throw new Error(window.SolWrites.unsettledText('not_sent'));
        }
        used = late || await switchLane('byo', 'local', {
          still,
          line: 'localEndpointStatus',
          finish: async (using) => {
            try {
              if (await using && there()) setMessage('localEndpointStatus', unlogged || endpointSaved, unlogged ? 'error' : 'ok');
            } catch (err) {
              setMessage('localEndpointStatus', both(err).message, 'error');
            }
          },
        });
      } catch (err) {
        throw both(err);
      }
      if (used) await checkLocalEndpoint((result.local_endpoint || {}).served_model_id || '', unlogged, stillHere, there, still);
    };
    await useIt(change('api/local/endpoint', {
      body: JSON.stringify(payload),
      intent,
      choice: intent,
      subject: 'own-endpoint',
      kind: 'endpoint',
      repeatable: true,
      refused: settingRefusals,
      read: 'api/providers',
      first: () => {},
      shown: (now, was) => holds(now) && (!withCredential || !holds(was)),
      made: (now) => ({local_endpoint: now.local_override}),
      // An earlier press that shows may have been another's credential.
      again: withCredential,
      line: 'localEndpointStatus',
      done: () => {
        if (inUse()) setMessage('localEndpointStatus', endpointSaved, 'ok');
        else setMessage('localEndpointStatus', [endpointSaved, window.SolWrites.unsettledText('not_sent')].join('\n'), 'error');
      },
      finish: (end) => useIt(end, {late: true}).catch((err) => setMessage('localEndpointStatus', err.message, 'error')),
    }));
  }

  // The endpoint is saved and in use: what its model can do. Its model isn't
  // asked once the PIN was needed after the press.
  async function checkLocalEndpoint(model, unlogged, stillHere, there, still) {
    await Promise.all([refreshProviders(), refreshLocalAvailability()].map((read) => read.catch(() => {})));
    if (!there()) return;

    // The save is busy as the press; the two clears can't be used while its
    // check is out, and stay where they are (`disabled` would drop focus).
    const clears = [$('localEndpointClear'), $('localEndpointClearFromLocal')];
    clears.forEach((button) => writeAttr(button, 'aria-disabled', 'true'));
    const checkingMessage = window.JournalI18n.render('journal.window.thinking.endpoint.model.image.checking', [['model_name', String(model)]]);
    setMessage('localEndpointStatus', checkingMessage);

    try {
      let checkResult = {image_check: {status: 'unchecked', reason: 'unavailable'}};
      try {
        if (still()) checkResult = await api('api/local/endpoint/check', {method: 'POST'});
      } catch { /* It couldn't be asked. */ }

      if (!there()) return;
      if (viewFromHash() !== 'byo-setup') {
        if ($('localEndpointStatus')?.textContent === checkingMessage) {
          setMessage('localEndpointStatus', '');
        }
        return;
      }

      const check =
        checkResult && typeof checkResult === 'object' ? checkResult.image_check : null;
      const status = check?.status;
      const schemaLine =
        checkResult?.schema_check?.status === 'not_followed'
          ? window.JournalI18n.render('journal.window.thinking.endpoint.model.schema.not.followed', [['model_name', String(model)]])
          : '';

      if ((status === 'read' || status === 'not_applicable') && !schemaLine) {
        if (unlogged) {
          setMessage('localEndpointStatus', unlogged, 'error');
        } else {
          setMessage('localEndpointStatus', window.JournalI18n.render('journal.window.thinking.window.state.text.endpoint.saved'), 'ok');
          if (stillHere()) showView('main');
        }
        return;
      }

      let checkLine = '';
      if (status === 'read' || status === 'not_applicable') {
        checkLine = '';
      } else if (status === 'not_read') {
        checkLine = window.JournalI18n.render('journal.window.thinking.endpoint.model.image.not.read', [['model_name', String(model)]]);
      } else {
        checkLine = window.JournalI18n.render('journal.window.thinking.endpoint.model.image.unchecked', [
          ['reason', status === 'unchecked' && check?.reason || 'other'], ['model_name', model]
        ]);
      }

      const statusText = [unlogged, schemaLine, checkLine].filter(Boolean).join('\n');
      setMessage('localEndpointStatus', statusText, 'error');
      // The line sits at the foot of the form; on a short window it would be cut off.
      $('localEndpointStatus')?.scrollIntoView?.({block: 'nearest'});
    } finally {
      clears.forEach((button) => writeAttr(button, 'aria-disabled', null));
      if ($('localEndpointStatus')?.textContent === checkingMessage) {
        setMessage('localEndpointStatus', '');
      }
    }
  }

  // A failure that comes afterwards goes to `line` by `fail`; `box` asked first.
  async function clearLocalEndpoint(line, fail, box) {
    const inForm = () => markOf(['localEndpointUrl', 'localEndpointModel', 'localEndpointCredential'].map((id) => $(id)?.value || '').join('\n'));
    const typed = inForm();
    const finish = async (end) => {
      let result;
      try {
        result = await end;
      } catch (err) {
        throw localSetupRefusal(err, 'clear');
      }
      if (!result) return;
      if (line === 'localSetupMessage') showLocalSetupError('');
      state.providers.local_override = result.local_endpoint || {};
      if (selectedByoProvider() === 'local' && inForm() === typed) {
        setSelectedByoProvider(defaultByoProvider());
        state.byoMode = 'pick';
      }
      setMessage('localEndpointStatus', window.JournalI18n.render('journal.window.thinking.window.state.text.endpoint.cleared'), 'ok');
      await Promise.all([refreshProviders(), refreshLocalAvailability()].map((read) => read.catch(() => {})));
    };
    await finish(change('api/local/endpoint', {
      method: 'DELETE',
      subject: 'own-endpoint',
      kind: 'endpoint',
      repeatable: true,
      refused: settingRefusals,
      read: 'api/providers',
      shown: (now) => now.local_override?.enabled === false,
      made: (now) => ({local_endpoint: now.local_override}),
      line,
      finish: (end) => finish(end).then(() => setHidden(box, true), fail),
    }));
  }

  function localStartRefusalKind(err) {
    return [err?.reasonCode, err?.answered].includes('install_busy') ? 'busy' : 'start';
  }

  async function localInstallAfterStart({startFn, fetchStatus, previousStatus}) {
    try {
      return await startFn();
    } catch (err) {
      // A refusal before installer admission is already durable. Read that
      // attempt so its known cause reaches the same page as an admitted failure,
      // and setup that is running is followed, whoever started it.
      const latest = await fetchStatus().catch(() => null);
      if (localSetupTaken(latest, previousStatus)) return latest;
      throw localSetupRefusal(err, localStartRefusalKind(err));
    }
  }

  let bootstrapPending = false;
  async function startLocalBootstrap() {
    return pressing($('localBootstrap'), () => [$('localCancel')], startLocalBootstrapNow);
  }

  async function startLocalBootstrapNow() {
    if (bootstrapPending) return;
    bootstrapPending = true;
    clearLocalSetupError();
    stopInstallPoll();
    renderLocal();
    const model = selectedLocalModelId();
    // The setup there was right before this one went.
    let before = null;
    let skipped = false;
    const finish = async (end) => {
      await end.catch(() => {});
      const status = await localInstallAfterStart({
        startFn: () => end,
        fetchStatus: () => fetchInstallStatus(model),
        previousStatus: before,
      });
      if (!status) return;
      if (status?.refused === true) {
        state.localCapability = {
          overall: 'blocked',
          reason_code: status.reason_code || null,
          detail: typeof status.detail === 'string' ? status.detail : '',
        };
        return;
      }
      showLocalSetupError('');
      state.install = status || null;
      renderAll();
      if (installIsInFlight(status)) {
        startInstallPoll(status);
      } else {
        await refreshInstallStatus({autoResume: true});
      }
      await Promise.all([
        refreshProviders(),
        refreshLocalAvailability(),
        refreshLocalRuntime({autoResume: true}),
      ]);
      // The one before it had started after all, and ended as the page shows.
      // This press started none.
      if (skipped && !installIsInFlight(status) && status.install_state !== 'installed') {
        showLocalSetupError(window.SolWrites.unsettledText('not_sent'));
      }
    };
    try {
      await finish(change(`api/local/bootstrap?model=${encodeURIComponent(model)}`, {
        subject: 'local-setup',
        kind: 'local-setup',
        refused: [400, 'install_busy'],
        // The installer may take a minute to say that it has started.
        limitMs: 120000,
        ...(model ? {
          read: `api/local/bootstrap/status?model=${encodeURIComponent(model)}`,
          first: (was) => { before = was; },
          shown: (now) => localSetupTaken(now, before),
          made: (now, earlier) => {
            skipped = earlier;
            return now;
          },
        } : {}),
        line: 'localSetupMessage',
        show: showLocalSetupError,
        finish: (end) => finish(end).catch(showLocalSetupFailure),
        reread: () => refreshInstallStatus({autoResume: true}).catch(() => {}),
      }));
    } finally {
      bootstrapPending = false;
      renderLocal();
    }
  }

  let cancelPending = false;
  async function localInstallAfterCancel({cancelFn, fetchStatus, previousStatus}) {
    try {
      return {status: await cancelFn(), error: null};
    } catch (err) {
      // A response deadline is not a failed cancellation. The retained worker
      // may still be retiring, or its actual terminal status may now be durable.
      let latest = await fetchStatus().catch(() => null);
      if (!latest || (Number.isInteger(latest.revision) && Number.isInteger(previousStatus?.revision)
        && latest.revision < previousStatus.revision)) latest = previousStatus;
      return {status: latest, error: installIsTerminal(latest) ? null : localSetupRefusal(err, 'cancel')};
    }
  }

  async function cancelLocalBootstrap() {
    return pressing($('localCancel'), () => [$('localBootstrap')], cancelLocalBootstrapNow);
  }

  async function cancelLocalBootstrapNow() {
    if (cancelPending) return;
    const attemptId = state.install?.attempt_id || '';
    if (!attemptId) return;
    const model = selectedLocalModelId();
    cancelPending = true;
    clearLocalSetupError();
    stopInstallPoll();
    renderLocal();
    const finish = async (end) => {
      const {status, error} = await localInstallAfterCancel({
        cancelFn: () => end,
        fetchStatus: () => fetchInstallStatus(model),
        previousStatus: state.install,
      });
      showLocalSetupError('');
      state.install = status || null;
      renderAll();
      if (installIsInFlight(status)) {
        startInstallPoll(status, {afterCancel: true});
      } else if (status?.install_state === 'installed') {
        // It finished before the cancel reached it.
        await readInstalledModel();
      }
      if (error) throw error;
    };
    try {
      await finish(change(`api/local/bootstrap/cancel?attempt_id=${encodeURIComponent(attemptId)}`, {
        // It names the attempt, so it can stop no other one.
        subject: `local-setup-cancel:${attemptId}`,
        kind: 'local-setup-cancel',
        repeatable: true,
        refused: [400],
        read: `api/local/bootstrap/status?model=${encodeURIComponent(model)}`,
        // Stopped or ended by itself, the page shows which.
        shown: (now) => Boolean(now) && (now.attempt_id !== attemptId || installIsTerminal(now)),
        line: 'localSetupMessage',
        show: showLocalSetupError,
        finish: (end) => finish(end).catch(showLocalSetupFailure),
        reread: () => refreshInstallStatus({autoResume: true}).catch(() => {}),
      }));
    } finally {
      cancelPending = false;
      renderLocal();
    }
  }

  async function retryLocalRuntime() {
    const runtime = state.providers.local_runtime;
    if (!runtime?.can_retry) return;
    clearLocalSetupError();
    const finish = async (end) => {
      try {
        const status = await end;
        if (!status) return;
        showLocalSetupError('');
        applyLocalRuntime(status);
        startRuntimePoll(status);
      } catch (err) {
        await refreshLocalRuntime({autoResume: true});
        if (err?.unsettled) showLocalSetupError(err.message);
      }
    };
    await finish(change('api/local/runtime/retry', {
      body: JSON.stringify({
        health_revision: runtime.health_revision,
        retry_revision: runtime.retry_revision,
        desired_fingerprint_sha256: runtime.desired_fingerprint_sha256,
      }),
      // It names the revisions it is for, so the journal takes it only once.
      subject: 'local-runtime',
      kind: 'local-retry',
      repeatable: true,
      refused: [400],
      read: 'api/local/runtime',
      shown: (now) => now?.retry_pending === true || now?.retry_revision > runtime.retry_revision,
      line: 'localSetupMessage',
      show: showLocalSetupError,
      finish: (end) => finish(end).catch(showLocalSetupFailure),
      reread: () => refreshLocalRuntime({autoResume: true}).catch(() => {}),
    }));
  }

  async function refreshChatGpt({providers = refreshProviders} = {}) {
    state.chatgpt.refreshGeneration += 1;
    const generation = state.chatgpt.refreshGeneration;

    const [statusResult] = await Promise.allSettled([
      api('api/chatgpt/status'),
      providers(),
    ]);

    if (generation !== state.chatgpt.refreshGeneration) return;

    if (statusResult.status === 'rejected') {
      const err = statusResult.reason;
      if (err?.reasonCode === 'storage_error') {
        state.chatgpt.damaged = true;
        state.chatgpt.screen = 'card';
        setChatGptNotice('storage', { unread: true });
        renderAll();
        return;
      }
      if (err?.reasonCode === 'store_unavailable') {
        // Nobody is known to be signed out, so the view stays as it is.
        if (!state.chatgpt.notice?.owner || state.chatgpt.notice.key === 'store_unavailable') {
          setChatGptNotice('store_unavailable', { unread: true });
        }
      } else if (state.chatgpt.status && !state.chatgpt.notice?.owner) {
        setChatGptNotice('status_failed', { unread: true });
      }
      renderAll();
      return;
    }

    const status = statusResult.value;
    state.chatgpt.status = status;
    state.chatgpt.damaged = false;
    if (state.chatgpt.notice?.unread) clearChatGptNotice(true);

    if (state.chatgpt.screen === 'pending') {
      renderAll();
      return;
    }

    if (!state.chatgpt.notice?.owner && status?.plan_usage_declined) {
      state.chatgpt.screen = 'card';
      setChatGptNotice('plan_usage_not_granted', { tone: 'error' });
      renderAll();
      return;
    }
    if (!state.chatgpt.notice?.owner && status?.client_refused) {
      state.chatgpt.screen = 'card';
      setChatGptNotice('registration_refused', { tone: 'error' });
      renderAll();
      return;
    }

    if (status?.signed_in) {
      if (state.chatgpt.notice?.holdCard) {
        state.chatgpt.screen = 'card';
      } else if (state.chatgpt.notice?.key === 'superseded') {
        clearChatGptNotice(true);
        state.chatgpt.screen = 'panel';
      } else {
        state.chatgpt.screen = 'panel';
        if (!state.chatgpt.notice?.owner) {
          clearChatGptNotice(true);
        }
      }
    } else {
      const wasPanel = state.chatgpt.screen === 'panel';
      state.chatgpt.screen = 'card';
      if (wasPanel && !state.chatgpt.notice?.owner) {
        setChatGptNotice('signed_out', { tone: 'error' });
      }
    }
    renderAll();
  }

  function pollChatGptAgain(attemptId, token) {
    if (
      state.chatgpt.screen === 'pending' &&
      viewFromHash() === 'byo-setup' &&
      document.visibilityState !== 'hidden' &&
      token === state.chatgpt.pollToken &&
      state.chatgpt.attempt?.id === attemptId
    ) {
      state.chatgpt.pollTimer = ctx.setTimeout(() => {
        state.chatgpt.pollTimer = null;
        pollChatGptAttempt(attemptId, token).catch(() => {});
      }, 2000);
    }
  }

  async function pollChatGptAttempt(attemptId, token) {
    if (
      token !== state.chatgpt.pollToken ||
      !state.chatgpt.attempt?.id ||
      state.chatgpt.attempt.id !== attemptId ||
      state.chatgpt.screen !== 'pending' ||
      viewFromHash() !== 'byo-setup' ||
      document.visibilityState === 'hidden' ||
      window.solContinuity.resting() ||
      state.chatgpt.pollInFlight != null
    ) {
      return;
    }
    state.chatgpt.pollInFlight = token;
    let resp;
    try {
      resp = await api(`api/chatgpt/sign-in/${encodeURIComponent(attemptId)}`);
    } catch (_err) {
      if (token !== state.chatgpt.pollToken || state.chatgpt.attempt?.id !== attemptId) return;
      state.chatgpt.liveStatus = 'poll_failed';
      renderAll();
      pollChatGptAgain(attemptId, token);
      return;
    } finally {
      if (state.chatgpt.pollInFlight === token) {
        state.chatgpt.pollInFlight = null;
      }
    }
    if (token !== state.chatgpt.pollToken || state.chatgpt.attempt?.id !== attemptId) return;

    if (resp?.state === 'pending') {
      state.chatgpt.liveStatus = 'pending_status';
      renderAll();
      pollChatGptAgain(attemptId, token);
      return;
    }
    await endChatGptAttempt(resp);
  }

  // What the journal says an attempt came to, told by the poll or by a finish
  // whose own reply was lost.
  async function endChatGptAttempt(resp) {
    stopChatGptPoll();
    window.sessionStorage.removeItem(CHATGPT_ATTEMPT_STORAGE_KEY);
    state.chatgpt.attempt = null;
    state.chatgpt.pendingNotice = null;
    state.chatgpt.screen = 'card';

    if (resp?.state === 'signed_in') {
      if ($('chatgptRedirectUrl')) $('chatgptRedirectUrl').value = '';
      clearChatGptNotice(true);
      await refreshChatGpt();
      if (state.chatgpt.status?.signed_in) {
        state.chatgpt.screen = 'panel';
        noteChatGptRemainder(resp);
        loadChatGptModels().catch(() => {});
      }
      renderAll();
      return;
    }

    if (resp?.state === 'expired') {
      setChatGptNotice('expired', { tone: 'error', holdCard: true });
      await refreshChatGpt();
      return;
    }

    if (resp?.state === 'failed') {
      if (resp.reason === 'cancelled') {
        clearChatGptNotice(true);
        state.chatgpt.screen = 'card';
        await refreshChatGpt();
        return;
      }
      if (resp.reason === 'denied') {
        setChatGptNotice('denied', { tone: 'error', holdCard: true });
        await refreshChatGpt();
        return;
      }
      if (
        resp.reason === 'exchange_failed' ||
        resp.reason === 'callback_invalid' ||
        !resp.reason ||
        ![
          'account_mismatch',
          'registration_refused',
          'plan_usage_not_granted',
          'superseded',
          'busy',
          'storage',
          'store_unavailable',
        ].includes(resp.reason)
      ) {
        setChatGptNotice('unfinished', { tone: 'error', holdCard: true });
        await refreshChatGpt();
        return;
      }
      const holdCard = resp.reason !== 'superseded';
      setChatGptNotice(resp.reason, { tone: 'error', holdCard });
      await refreshChatGpt();
      return;
    }

    setChatGptNotice('unfinished', { tone: 'error', holdCard: true });
    await refreshChatGpt();
  }

  // The solstone app showing the journal catches the browser's return on the owner's
  // computer and hands it back, so a journal reached over the relay still signs in with one
  // click. Resolves true once the app holds the sign-in (or the launch was dropped), false when
  // the app can't catch a ChatGPT return, and rejects when the journal refuses to begin.
  function startBrokeredChatGptSignIn(launch, still) {
    const broker = chatGptBroker();
    if (!broker) return Promise.resolve(false);
    return new Promise((resolve, reject) => {
      let settled = false;
      const settle = (fn, value) => {
        if (settled) return;
        settled = true;
        fn(value);
      };
      broker.run({
        preferences: CHATGPT_BROKER_PREFERENCES,
        allowJournalLoopback: false,
        allowDeviceCode: false,
        start: async ({ redirectUri }) => {
          if (!launchCurrent(launch)) {
            settle(resolve, true);
            return { available: false };
          }
          let response;
          try {
            response = await beginChatGptAttempt({ redirect_uri: redirectUri }, still);
          } catch (err) {
            if (err?.reasonCode === 'redirect_invalid') return { available: false };
            throw err;
          }
          if (!launchCurrent(launch)) {
            settle(resolve, true);
            return { available: false };
          }
          const rawUrl = response?.authorize_url;
          const expectedState = response?.expected_state;
          if (!window.solstoneOutside.allowedUrl(rawUrl) || typeof expectedState !== 'string' || !expectedState) {
            throw new Error('chatgpt_sign_in_failed');
          }
          const attempt = { id: response.attempt_id, authorizeUrl: rawUrl, brokered: true };
          state.chatgpt.attempt = attempt;
          window.sessionStorage.setItem(CHATGPT_ATTEMPT_STORAGE_KEY, JSON.stringify(attempt));
          state.chatgpt.screen = 'pending';
          state.chatgpt.liveStatus = 'pending_status';
          state.byoMode = 'chatgpt';
          setSelectedByoProvider('chatgpt');
          renderAll();
          stopChatGptPoll();
          const token = ++state.chatgpt.pollToken;
          pollChatGptAttempt(attempt.id, token).catch(() => {});
          settle(resolve, true);
          return { authorizeUrl: rawUrl, expectedState, attemptId: attempt.id, timeoutSeconds: 600 };
        },
        finish: async ({ attemptId, callbackUrl }) => {
          if (!attemptId || state.chatgpt.attempt?.id !== attemptId) return null;
          return submitChatGptCallback(callbackUrl, null, still);
        },
      }).then(
        (result) => settle(resolve, !(result && result.ok === false && result.strategy === null)),
        (err) => settle(reject, err),
      );
    });
  }

  // The address that a sign-in opens comes only in its reply. One whose reply
  // was lost is of no use to anybody and the next one replaces it, so it didn't
  // start, and it leaves no question for the next press. For the same reason a
  // new start doesn't wait for one the owner has cancelled.
  let chatGptStarts = 0;
  async function beginChatGptAttempt(body, still) {
    chatGptStarts += 1;
    const subject = `chatgpt-sign-in:${chatGptStarts}`;
    // The window waiting for that address stays open when the owner leaves.
    const within = window.SolWrites.page();
    try {
      return await change('api/chatgpt/sign-in', {
        body: JSON.stringify(body),
        within,
        still,
        subject,
        kind: 'sign-in',
        repeatable: true,
        refused: ['busy', 'storage_error', 'store_unavailable', 'redirect_invalid'],
        reread: () => refreshChatGpt().catch(() => {}),
      });
    } catch (err) {
      if (err?.unsettled) window.SolWrites.settled(within, subject);
      throw err;
    }
  }

  // The status shows that the account is gone from this journal. It doesn't
  // show whether ChatGPT was told, so that is said as it is when it wasn't.
  function signOutOfChatGpt(options, rest) {
    return change('api/chatgpt/sign-out', {
      body: JSON.stringify(options),
      repeatable: true,
      made: () => ({revoked: false}),
      show: (text) => {
        clearChatGptNotice(true);
        if (text) setChatGptFailure(Object.assign(new Error(text), {unsettled: true}), 'sign_out_failed', { tone: 'error', owner: true });
        renderAll();
      },
      reread: () => refreshChatGpt().catch(() => {}),
      ...rest,
    });
  }

  const chatGptForgotten = (status) => Boolean(status) && !status.signed_in && !status.email
    && !status.plan_usage_declined && !status.client_refused;

  async function startChatGptSignIn({ startOver = false } = {}) {
    if (chatGptStartGateOwner) return;
    if (state.chatgpt.activeLaunch) {
      state.chatgpt.activeLaunch.cancelled = true;
      closeChatGptPopup(state.chatgpt.activeLaunch);
    }

    clearChatGptNotice(true);
    state.chatgpt.pendingNotice = null;

    const still = window.solContinuity.visit();
    const launch = {
      popup: null,
      cancelled: false,
    };
    chatGptStartGateOwner = launch;
    state.chatgpt.activeLaunch = launch;

    const reservation = window.solstoneOutside.reserveBlank();

    if (!reservation || reservation.kind === 'blocked') {
      releaseChatGptGate(launch);
      setChatGptNotice('popup_blocked', { tone: 'error', owner: true });
      renderAll();
      return;
    }

    if (reservation.kind === 'popup') {
      launch.popup = reservation.popup;
    }

    stopChatGptPoll();
    window.sessionStorage.removeItem(CHATGPT_ATTEMPT_STORAGE_KEY);
    state.chatgpt.attempt = null;

    try {
      if (startOver) {
        try {
          const resp = await signOutOfChatGpt({ forget: true }, {
            subject: 'chatgpt-forget',
            kind: 'forget',
            refused: ['busy', 'store_unavailable'],
            read: 'api/chatgpt/status',
            // A damaged sign-in has no status to read first, and any that comes
            // after it shows that it was forgotten.
            first: state.chatgpt.damaged ? null : () => {},
            // With nothing left to forget, the status can't show that it was.
            shown: (now, was) => !chatGptForgotten(was) && chatGptForgotten(now),
            line: 'chatgptCardStatus',
            // The window for the sign-in has gone by then, so that takes a press.
            finish: async (end) => {
              try {
                if (!await end) return;
                clearChatGptNotice(true);
              } catch (err) {
                setChatGptFailure(err, 'sign_out_failed', { tone: 'error', owner: true });
              }
              renderAll();
              await refreshChatGpt();
            },
          });
          if (!launchCurrent(launch)) { closeChatGptPopup(launch); return; }
          state.chatgpt.pendingNotice = chatGptWords(chatGptRemainder(resp));
        } catch (err) {
          if (!launchCurrent(launch)) {
            closeChatGptPopup(launch);
            return;
          }
          closeChatGptPopup(launch);
          setChatGptFailure(err, 'sign_out_failed', { tone: 'error', owner: true });
          endStoreNoticeWithARead();
          renderAll();
          return;
        }
      }

      if (await startBrokeredChatGptSignIn(launch, still)) {
        closeChatGptPopup(launch);
        return;
      }
      if (!launchCurrent(launch)) { closeChatGptPopup(launch); return; }

      const response = await beginChatGptAttempt({}, still);
      if (!launchCurrent(launch)) { closeChatGptPopup(launch); return; }

      const rawUrl = response?.authorize_url;
      const allowed = window.solstoneOutside.allowedUrl(rawUrl);

      if (!allowed) {
        closeChatGptPopup(launch);
        state.chatgpt.screen = 'card';
        setChatGptNotice('sign_in_failed', { tone: 'error' });
        renderAll();
        return;
      }

      const attempt = { id: response.attempt_id, authorizeUrl: rawUrl };
      state.chatgpt.attempt = attempt;
      window.sessionStorage.setItem(CHATGPT_ATTEMPT_STORAGE_KEY, JSON.stringify(attempt));

      const navigated = window.solstoneOutside.navigateReserved(reservation, rawUrl, 'assign');

      if (!navigated) {
        closeChatGptPopup(launch);
        if (launchCurrent(launch)) {
          window.sessionStorage.removeItem(CHATGPT_ATTEMPT_STORAGE_KEY);
          state.chatgpt.attempt = null;
          state.chatgpt.screen = 'card';
          setChatGptNotice('sign_in_failed', { tone: 'error' });
          renderAll();
        }
        return;
      }

      state.chatgpt.screen = 'pending';
      state.chatgpt.liveStatus = 'pending_status';
      state.byoMode = 'chatgpt';
      setSelectedByoProvider('chatgpt');
      renderAll();
      stopChatGptPoll();
      const token = ++state.chatgpt.pollToken;
      pollChatGptAttempt(attempt.id, token).catch(() => {});
    } catch (err) {
      closeChatGptPopup(launch);
      if (!launchCurrent(launch)) return;
      state.chatgpt.screen = 'card';
      window.sessionStorage.removeItem(CHATGPT_ATTEMPT_STORAGE_KEY);
      state.chatgpt.attempt = null;
      if ([err?.reasonCode, err?.answered].includes('busy')) {
        setChatGptNotice('busy', { tone: 'error', holdCard: true });
      } else if (err?.reasonCode === 'storage_error') {
        state.chatgpt.damaged = true;
        setChatGptNotice('storage', { tone: 'error', holdCard: true });
      } else if (err?.reasonCode === 'store_unavailable') {
        setChatGptNotice('store_unavailable', { unread: true });
      } else {
        setChatGptNotice('sign_in_failed', { tone: 'error' });
      }
      renderAll();
    } finally {
      releaseChatGptGate(launch);
    }
  }

  function reopenChatGptTab() {
    const url = state.chatgpt.attempt?.authorizeUrl;
    const allowed = window.solstoneOutside.allowedUrl(url);

    if (!allowed) {
      setChatGptNotice('sign_in_failed', { tone: 'error' });
      renderAll();
      return;
    }

    const reservation = window.solstoneOutside.reserveBlank();

    if (!reservation || reservation.kind === 'blocked') {
      setChatGptNotice('popup_blocked', { tone: 'error', owner: true });
      renderAll();
      return;
    }

    let navigated = false;
    try {
      navigated = window.solstoneOutside.navigateReserved(reservation, url, 'assign');
    } catch (_err) {}
    if (!navigated) {
      closeChatGptPopup({ popup: reservation.popup });
      setChatGptNotice('sign_in_failed', { tone: 'error' });
      renderAll();
    }
  }

  function cancelChatGptSignIn() {
    cancelChatGptBroker();
    if (state.chatgpt.activeLaunch) {
      releaseChatGptGate(state.chatgpt.activeLaunch);
      state.chatgpt.activeLaunch.cancelled = true;
      closeChatGptPopup(state.chatgpt.activeLaunch);
    }
    stopChatGptPoll();
    window.sessionStorage.removeItem(CHATGPT_ATTEMPT_STORAGE_KEY);
    state.chatgpt.attempt = null;
    state.chatgpt.pendingNotice = null;
    state.chatgpt.screen = 'card';
    clearChatGptNotice(true);
    refreshChatGpt().catch(() => {});
    renderAll();
  }

  async function finishChatGptSignIn() {
    const input = $('chatgptRedirectUrl');
    const redirectUrl = String(input?.value || state.chatgpt.attempt?.callbackUrl || '');
    if (!redirectUrl) return;
    await submitChatGptCallback(redirectUrl, input);
  }

  // Hand the journal the address the browser came back to, pasted by the owner or caught by
  // the solstone app.
  async function submitChatGptCallback(redirectUrl, input = null, still = window.solContinuity.visit()) {
    const attemptId = state.chatgpt.attempt?.id;
    const url = attemptId
      ? `api/chatgpt/sign-in/${encodeURIComponent(attemptId)}/finish`
      : 'api/chatgpt/sign-in/finish';
    const attempt = state.chatgpt.attempt;
    if (attempt) Object.assign(attempt, {unsettled: '', callbackUrl: ''});
    // The poll, a cancel or a new sign-in can end this one before its answer.
    const stillThis = () => state.chatgpt.attempt?.id === attemptId;
    const finish = async (end) => {
      try {
        const response = await end;
        if (!response || !stillThis()) return;
        if (response.ended) {
          if (input && response.ended.state === 'signed_in') input.value = '';
          cancelChatGptBroker();
          await endChatGptAttempt(response.ended);
          return;
        }
        if (response?.reason === 'signed_in') {
          await refreshChatGpt();
          if (state.chatgpt.status?.signed_in) {
            cancelChatGptBroker();
            stopChatGptPoll();
            window.sessionStorage.removeItem(CHATGPT_ATTEMPT_STORAGE_KEY);
            state.chatgpt.attempt = null;
            state.chatgpt.pendingNotice = null;
            if (input) input.value = '';
            state.chatgpt.screen = 'panel';
            clearChatGptNotice(true);
            noteChatGptRemainder(response);
            loadChatGptModels().catch(() => {});
            renderAll();
          }
          return;
        }
        const leavingReasons = [
          'denied',
          'plan_usage_not_granted',
          'account_mismatch',
          'registration_refused',
          'exchange_failed',
          'superseded',
          'storage',
          'read_failed',
          'store_unavailable',
        ];
        if (response && leavingReasons.includes(response.reason)) {
          stopChatGptPoll();
          window.sessionStorage.removeItem(CHATGPT_ATTEMPT_STORAGE_KEY);
          state.chatgpt.attempt = null;
          state.chatgpt.pendingNotice = null;
          state.chatgpt.screen = 'card';
          const key = ['exchange_failed', 'read_failed'].includes(response.reason) ? 'unfinished' : response.reason;
          const holdCard = key !== 'superseded';
          setChatGptNotice(key, { tone: 'error', holdCard });
          await refreshChatGpt();
          return;
        }
        state.chatgpt.liveStatus = 'finish_refused';
        renderAll();
      } catch (err) {
        if (!attempt || !stillThis()) return;
        // Nobody has turned the address down. It stays, and the poll goes on.
        attempt.unsettled = err.message;
        // One the app caught waits for the owner's press. It works like a
        // password, so it is only held here, and goes with this sign-in.
        if (err.unsettled === 'not_sent' && input?.value !== redirectUrl) attempt.callbackUrl = redirectUrl;
        renderAll();
      }
    };
    await finish(change(url, {
      still,
      body: JSON.stringify({ redirect_url: redirectUrl }),
      intent: markOf(redirectUrl),
      subject: `chatgpt-finish:${attemptId || ''}`,
      kind: 'finish',
      ...(attemptId ? {
        read: `api/chatgpt/sign-in/${encodeURIComponent(attemptId)}`,
        shown: (now) => ['signed_in', 'expired', 'failed'].includes(now?.state),
        made: (now) => ({ ended: now }),
      } : {}),
      line: 'chatgptPendingNotice',
      show: (text) => {
        if (attempt) attempt.unsettled = text;
        renderAll();
      },
      finish: (end) => {
        if (attempt) attempt.unsettled = '';
        return finish(end);
      },
      reread: () => refreshChatGpt().catch(() => {}),
    }));
  }

  async function signOutChatGpt() {
    clearChatGptNotice(true);
    stopChatGptPoll();
    window.sessionStorage.removeItem(CHATGPT_ATTEMPT_STORAGE_KEY);
    state.chatgpt.attempt = null;
    state.chatgpt.pendingNotice = null;

    const finish = async (end) => {
      let resp = null;
      try {
        resp = await end;
        if (!resp) return;
      } catch (err) {
        // Still signed in, as far as anybody knows: the panel stays as it is.
        setChatGptFailure(err, 'sign_out_failed', { tone: 'error', owner: true });
        await refreshChatGpt();
        endStoreNoticeWithARead();
        if (state.chatgpt.status?.signed_in === false) {
          clearChatGptNotice(true);
          renderAll();
        }
        return;
      }
      clearChatGptNotice(true);
      state.chatgpt.models = [];
      state.chatgpt.selectedModel = '';
      state.chatgpt.screen = 'card';
      noteChatGptRemainder(resp, { holdCard: true });
      await refreshChatGpt();
    };
    await finish(signOutOfChatGpt({}, {
      subject: 'chatgpt-sign-out',
      kind: 'sign-out',
      refused: ['busy', 'storage_error', 'store_unavailable'],
      read: 'api/chatgpt/status',
      shown: (now) => now?.signed_in === false,
      line: 'chatgptModelStatus',
      finish,
    }));
  }

  async function loadChatGptModels() {
    state.chatgpt.modelsLoading = true;
    try {
      const response = await api('api/chatgpt/models');
      state.chatgpt.models = response.models || [];
      const listedSlugs = state.chatgpt.models.map((m) => m.slug);
      const activeIsChatGpt = state.providers?.active?.provider === 'chatgpt' || state.providers?.active_lane?.provider === 'chatgpt';
      const activeModel = state.providers?.active?.model || state.providers?.active_lane?.model || '';
      const rememberedModel = state.providers?.byo_models?.chatgpt || '';

      if (activeIsChatGpt) {
        if (activeModel && listedSlugs.includes(activeModel)) {
          state.chatgpt.selectedModel = activeModel;
        } else {
          state.chatgpt.selectedModel = '';
          if (activeModel) {
            setChatGptNotice('model_not_found', { tone: 'error', owner: true });
          }
        }
      } else if (rememberedModel && listedSlugs.includes(rememberedModel)) {
        state.chatgpt.selectedModel = rememberedModel;
      } else {
        state.chatgpt.selectedModel = '';
      }
    } catch (err) {
      // A list the owner may be picking from stays when a read of it got no answer.
      if (!err?.missed) {
        state.chatgpt.models = [];
        state.chatgpt.selectedModel = '';
      }
      await refreshChatGpt();
      const code = err?.reasonCode;
      if (code === 'sign_in_required' || code === 'chatgpt_sign_in_required') {
        if (state.chatgpt.status) {
          state.chatgpt.status.signed_in = false;
        }
        state.chatgpt.screen = 'card';
        setChatGptNotice('signed_out', { tone: 'error' });
      } else if (code === 'not_eligible' || code === 'chatgpt_not_eligible') {
        state.chatgpt.screen = 'panel';
        setChatGptNotice('not_eligible', { tone: 'error', owner: true });
      } else if (!state.chatgpt.notice?.owner && !state.chatgpt.notice?.unread) {
        if (code === 'store_unavailable') setChatGptNotice('store_unavailable', { unread: true });
        else setChatGptNotice('models_failed');
      }
    } finally {
      state.chatgpt.modelsLoading = false;
      renderAll();
    }
  }

  async function saveChatGptModel() {
    const model = state.chatgpt.selectedModel;
    if (!model) {
      setChatGptNotice('model_missing', { tone: 'error', owner: true });
      renderAll();
      return;
    }
    clearChatGptNotice(true);
    state.chatgpt.isSavingModel = true;
    const finish = async (end) => {
      try {
        const providers = await end;
        if (!providers) return;
        clearChatGptNotice(true);
        applyProvidersState(providers);
        await refreshChatGpt();
        renderAll();
        followBrainCheck();
      } catch (err) {
        if (err?.reasonCode === 'settings_saved_unlogged') {
          await refreshChatGpt();
          renderAll();
          return;
        }
        if (err?.reasonCode === 'chatgpt_sign_in_required') {
          state.chatgpt.screen = 'card';
          setChatGptNotice('signed_out', { tone: 'error' });
        } else if (err?.reasonCode === 'chatgpt_not_eligible') {
          setChatGptNotice('not_eligible', { tone: 'error', owner: true });
        } else if (err?.reasonCode === 'model_not_found') {
          setChatGptNotice('model_not_found', { tone: 'error', owner: true });
        } else if (err?.reasonCode === 'model_missing') {
          setChatGptNotice('model_missing', { tone: 'error', owner: true });
        } else {
          setChatGptFailure(err, 'save_refused', { tone: 'error', owner: true });
        }
        renderAll();
        await refreshChatGpt();
      }
    };
    try {
      await finish(chooseProvider({ lane: 'byo', provider: 'chatgpt', model },
        (now) => now.active_lane?.lane === 'byo' && now.active?.provider === 'chatgpt' && now.active.model === model, {
          line: 'chatgptModelStatus',
          show: (text) => {
            clearChatGptNotice(true);
            if (text) setChatGptFailure(Object.assign(new Error(text), {unsettled: true}), 'save_refused', { tone: 'error', owner: true });
            renderAll();
          },
          finish,
          reread: () => refreshChatGpt().catch(() => {}),
        }));
    } finally {
      state.chatgpt.isSavingModel = false;
    }
  }

  async function resumeChatGptAttempt() {
    const pollToken = state.chatgpt.pollToken;
    const raw = window.sessionStorage?.getItem(CHATGPT_ATTEMPT_STORAGE_KEY);
    if (!raw) return false;
    let attempt = null;
    try {
      attempt = JSON.parse(raw);
    } catch (_) {
      window.sessionStorage?.removeItem(CHATGPT_ATTEMPT_STORAGE_KEY);
      return false;
    }
    if (!attempt || typeof attempt !== 'object' || !attempt.id) {
      window.sessionStorage?.removeItem(CHATGPT_ATTEMPT_STORAGE_KEY);
      return false;
    }
    const allowed = attempt.authorizeUrl && window.solstoneOutside.allowedUrl(attempt.authorizeUrl);
    if (!allowed) {
      window.sessionStorage?.removeItem(CHATGPT_ATTEMPT_STORAGE_KEY);
      setChatGptNotice('sign_in_failed', { tone: 'error' });
      renderAll();
      return false;
    }

    // A failed read doesn't say that the sign-in is over. A new one would end
    // it, so it is shown as still open and its poll finds out.
    let resp = { state: 'pending' };
    let liveStatus = 'pending_status';
    try {
      resp = await api(`api/chatgpt/sign-in/${encodeURIComponent(attempt.id)}`);
    } catch (_) {
      liveStatus = 'poll_failed';
    }
    if (state.chatgpt.pollToken !== pollToken
      || window.sessionStorage?.getItem(CHATGPT_ATTEMPT_STORAGE_KEY) !== raw) return false;
    if (resp?.state !== 'pending') return false;
    state.chatgpt.attempt = attempt;
    state.chatgpt.screen = 'pending';
    state.chatgpt.liveStatus = liveStatus;
    state.byoMode = 'chatgpt';
    setSelectedByoProvider('chatgpt');
    if (state.chatgpt.pollInFlight == null && !state.chatgpt.pollTimer) {
      pollChatGptAttempt(attempt.id, state.chatgpt.pollToken).catch(() => {});
    }
    return true;
  }

  async function openLane(lane) {
    if (lane === 'local' && (localCapabilityBlocked() || localCapabilityRefusedUnknown())) {
      return;
    }
    if (lane === 'confidential') {
      showView('confidential-setup');
      return;
    }
    if (lane === 'local' && laneIsUsable(lane) && activeBrain().kind !== lane) {
      activateLane(lane, `${lane}LaneStatus`, (err) => setMessage(`${lane}LaneStatus`, err.message, 'error'));
      return;
    }
    if (lane === 'byo') {
      clearByoModelResolutionTargets();
      const provider = defaultByoProvider();
      setSelectedByoProvider(provider);
      resetByoDraft();
      const validation = effectiveKeyValidation(provider);
      const mode = byoEntryMode(provider, validation);
      if (mode === 'model') state.byoSelectedModel = preselectByoModel(provider, state.providers);
      if (provider === 'chatgpt') {
        state.byoMode = 'chatgpt';
        const pollToken = state.chatgpt.pollToken;
        const resumed = await resumeChatGptAttempt();
        if (state.chatgpt.pollToken !== pollToken) return;
        if (!resumed) {
          if (state.chatgpt.status?.signed_in) {
            state.chatgpt.screen = 'panel';
            if (state.chatgpt.models.length === 0) {
              loadChatGptModels().catch(() => {});
            }
          } else {
            state.chatgpt.screen = 'card';
          }
        }
      } else {
        state.byoMode = mode === 'paste' && configuredProviders().length === 0 && activeBrain().kind !== 'byo' ? 'pick' : mode;
      }
      renderByo();
    }
    showView(`${lane}-setup`);
  }

  function isNestedInteractiveTarget(el, target) {
    if (!target || target === el) return false;
    const interactive = target.closest?.('button, a[href], input, select, textarea, summary');
    return Boolean(interactive && interactive !== el && el.contains(interactive));
  }

  function bindOpenView(el) {
    el.addEventListener('click', (event) => {
      if (isNestedInteractiveTarget(el, event.target)) return;
      event.preventDefault();
      event.stopPropagation();
      const lane = el.dataset.lane || el.closest('[data-lane]')?.dataset.lane;
      if (lane) {
        openLane(lane);
      } else {
        showView(el.dataset.openView || 'main');
      }
    });
    el.addEventListener('keydown', (event) => {
      if (event.key !== 'Enter' && event.key !== ' ') return;
      if (isNestedInteractiveTarget(el, event.target)) return;
      event.preventDefault();
      const lane = el.dataset.lane || el.closest('[data-lane]')?.dataset.lane;
      if (lane) {
        openLane(lane);
      } else {
        showView(el.dataset.openView || 'main');
      }
    });
  }

  function bind() {
    markup().querySelectorAll('[data-open-view]').forEach(bindOpenView);
    $('byoModeKey')?.addEventListener('click', () => {
      if (selectedByoProvider() === 'local') {
        setSelectedByoProvider(configuredProviders()[0] || 'anthropic');
      }
      resetByoDraft();
      state.byoMode = 'pick';
      renderByo();
      renderMainLanes();
    });
    $('byoModeEndpoint')?.addEventListener('click', () => {
      setSelectedByoProvider('local');
      resetByoDraft();
      state.byoMode = 'endpoint';
      renderByo();
      renderMainLanes();
    });
    $('byoThinkingToggle')?.addEventListener('change', (event) => {
      // A change while its write is out is undone by the redraw at its end.
      // Turning thinking on starts at the smallest budget.
      pressing(event.target, null, () => setByoThinkingBudget(event.target.checked ? BYO_THINKING_BUDGETS[0] : 0));
    });
    markup().querySelectorAll('input[name="byoThinkingBudget"]').forEach((input) => {
      input.addEventListener('change', () => pressing(input, null, () => setByoThinkingBudget(Number(input.value))));
    });
    markup().querySelectorAll('[data-byo-provider]').forEach((button) => {
      button.addEventListener('click', () => {
        changeByoProvider(button.dataset.byoProvider);
      });
    });
    markup().querySelectorAll('[data-switch-lane]').forEach((button) => {
      button.addEventListener('click', () => {
        const lane = button.dataset.switchLane;
        if (!lane) return;
        const stillHere = pageOfPress();
        const finish = async (end) => {
          try {
            if (await end && stillHere()) showView('main');
          } catch (err) {
            setMessage('switchStatus', err.message, 'error');
          }
        };
        pressing(button, () => [laneControl(lane)], () => finish(switchLane(lane, undefined, {line: 'switchStatus', finish})));
      });
    });
    $('byoProvider')?.addEventListener('change', () => {
      changeByoProvider($('byoProvider')?.value || defaultByoProvider());
    });
    $('byoBackLink')?.addEventListener('click', () => {
      if (state.byoMode === 'paste' || state.byoMode === 'model' || state.byoMode === 'chatgpt') {
        resetByoDraft();
        state.byoMode = 'pick';
        renderByo();
        return;
      }
      showView('main');
    });
    // Each write's press, with where focus goes if its control has gone (the
    // nearest control, then the part's heading, if it doesn't say).
    const pressed = (id, landing, work, opts) => pressing($(id), landing, work, opts);
    $('byoSaveKey')?.addEventListener('click', () => pressed('byoSaveKey', () => [$('byoModelHeading')], saveByoKey).catch((err) => showKeyFailure(err.message)));
    const isDisabledControl = (id) => $(id)?.getAttribute?.('aria-disabled') === 'true';
    $('byoClearKey')?.addEventListener('click', () => {
      if (isDisabledControl('byoClearKey')) return;
      const provider = laneProvider('byo');
      const isActive = activeBrain().kind === 'byo' && activeBrain().provider === provider;
      const box = $('byoClearKeyConfirm');
      if (isActive && box) {
        const shortName = providerShortName(provider);
        setText('byoClearKeyConfirmTitle', window.JournalI18n.render('journal.window.thinking.byo.clear.key.confirm.title', [['provider', shortName]]));
        setText('byoClearKeyConfirmBody', window.JournalI18n.render('journal.window.thinking.byo.clear.key.confirm.body', [['provider', shortName]]));
        setHidden('byoClearKeyConfirm', false);
        $('byoClearKeyCancelBtn')?.focus?.();
        return;
      }
      pressed('byoClearKey', () => [$('byoKeyInput')], clearByoKey).catch((err) => showKeyFailure(err.message));
    });
    $('byoClearKeyCancelBtn')?.addEventListener('click', () => {
      setHidden('byoClearKeyConfirm', true);
      $('byoClearKey')?.focus?.();
    });
    $('byoClearKeyConfirmBtn')?.addEventListener('click', () => {
      pressed('byoClearKeyConfirmBtn', () => [$('byoKeyInput')], clearByoKey, {hideOnSuccess: 'byoClearKeyConfirm'}).catch((err) => showKeyFailure(err.message));
    });
    $('byoCheckAgain')?.addEventListener('click', () => pressed('byoCheckAgain', () => [$('byoKeyInput')], recheckByoKey));
    $('byoModelInput')?.addEventListener('input', (event) => {
      state.byoSelectedModel = String(event.target.value || '').trim();
      delete state.byoModelStatus[selectedByoProvider()];
      renderByo();
    });
    $('byoModelSave')?.addEventListener('click', () => pressed('byoModelSave', () => [laneControl('byo'), $('byoKeyInput')], saveByoModel).catch((err) => setMessage('byoModelStatus', err.message, 'error')));
    $('byoDifferentKey')?.addEventListener('click', () => {
      resetByoDraft();
      state.byoMode = 'paste';
      const keyInput = $('byoKeyInput');
      if (keyInput) keyInput.value = '';
      renderByo();
    });
    // The sign-in's panel takes the card's place, and its heading says what's next.
    const signingIn = () => [$('chatgptPendingHeading')];
    $('byoLaneChatGptContinue')?.addEventListener('click', (event) => {
      event.stopPropagation();
      pressed('byoLaneChatGptContinue', signingIn, () => {
        setSelectedByoProvider('chatgpt');
        state.byoMode = 'chatgpt';
        showView('byo-setup');
        return startChatGptSignIn({ startOver: false });
      });
    });
    $('thinkingPressureDismiss')?.addEventListener('click', () => {
      dismissPressure(state.pressure?.fingerprint);
    });
    const runPressureAction = (button) => {
      const action = button?.getAttribute?.('data-pressure-action');
      if (action === 'confidential') openLane('confidential');
      else if (action === 'byo') openLane('byo');
      else if (action === 'spare-computer') showView('spare-computer');
      else if (action === 'schedule-off-hours') {
        showView('local-setup');
        $('localScheduleCard')?.scrollIntoView?.({block: 'nearest'});
      }
    };
    ['thinkingPressurePrimary', 'thinkingPressureSecondary', 'thinkingPressureTertiary'].forEach((id) => {
      $(id)?.addEventListener('click', (event) => runPressureAction(event.currentTarget));
    });
    const updateScheduleDraft = (mutate) => {
      if (!state.scheduleDraft) return;
      state.scheduleDirty = true;
      mutate(state.scheduleDraft);
      setMessage('localScheduleStatus', '');
      renderLocalSchedule();
    };
    $('localScheduleRealtime')?.addEventListener('change', (event) => {
      if (event.target.checked) updateScheduleDraft((d) => { d.mode = 'realtime'; });
    });
    $('localScheduleDeferred')?.addEventListener('change', (event) => {
      if (event.target.checked) updateScheduleDraft((d) => { d.mode = 'deferred'; });
    });
    $('localScheduleWindowEnabled')?.addEventListener('change', (event) => {
      updateScheduleDraft((d) => { d.windowEnabled = Boolean(event.target.checked); });
    });
    $('localScheduleWindowStart')?.addEventListener('input', (event) => {
      updateScheduleDraft((d) => { d.start = String(event.target.value || '02:00'); });
    });
    $('localScheduleWindowStart')?.addEventListener('change', (event) => {
      updateScheduleDraft((d) => { d.start = String(event.target.value || '02:00'); });
    });
    $('localScheduleWindowEnd')?.addEventListener('input', (event) => {
      updateScheduleDraft((d) => { d.end = String(event.target.value || '06:00'); });
    });
    $('localScheduleWindowEnd')?.addEventListener('change', (event) => {
      updateScheduleDraft((d) => { d.end = String(event.target.value || '06:00'); });
    });
    $('localScheduleDisplayEnabled')?.addEventListener('change', (event) => {
      updateScheduleDraft((d) => { d.displayEnabled = Boolean(event.target.checked); });
    });
    $('localScheduleUnloadIdle')?.addEventListener('change', (event) => {
      updateScheduleDraft((d) => { d.unloadWhenIdle = Boolean(event.target.checked); });
    });
    $('localSchedulePauseBattery')?.addEventListener('change', (event) => {
      updateScheduleDraft((d) => { d.pauseOnBattery = Boolean(event.target.checked); });
    });
    $('localScheduleSave')?.addEventListener('click', () => {
      pressed('localScheduleSave', null, saveLocalSchedule);
    });
    $('chatgptCardContinue')?.addEventListener('click', () => pressed('chatgptCardContinue', signingIn, () => startChatGptSignIn({ startOver: false })));
    $('chatgptCardStartOver')?.addEventListener('click', () => {
      if (isDisabledControl('chatgptCardStartOver')) return;
      if ($('chatgptCardUnlinkConfirm')) {
        setText('chatgptCardUnlinkBody', chatgptUnlinkBody());
        setHidden('chatgptCardUnlinkConfirm', false);
        $('chatgptCardUnlinkCancelBtn')?.focus?.();
        return;
      }
      pressed('chatgptCardStartOver', signingIn, () => startChatGptSignIn({ startOver: true }));
    });
    $('chatgptCardUnlinkCancelBtn')?.addEventListener('click', () => {
      setHidden('chatgptCardUnlinkConfirm', true);
      $('chatgptCardStartOver')?.focus?.();
    });
    $('chatgptCardUnlinkConfirmBtn')?.addEventListener('click', () => {
      pressed('chatgptCardUnlinkConfirmBtn', signingIn, () => startChatGptSignIn({ startOver: true }), {hideOnSuccess: 'chatgptCardUnlinkConfirm'});
    });
    $('chatgptCardManage')?.addEventListener('click', () => {
      setSelectedByoProvider('chatgpt');
      state.byoMode = 'chatgpt';
      state.chatgpt.screen = 'panel';
      if (state.chatgpt.models.length === 0) loadChatGptModels().catch(() => {});
      renderByo();
    });
    $('chatgptReopen')?.addEventListener('click', reopenChatGptTab);
    $('chatgptCancel')?.addEventListener('click', cancelChatGptSignIn);
    $('chatgptFinish')?.addEventListener('click', () => pressed('chatgptFinish', () => [$('chatgptModelHeading')], finishChatGptSignIn));
    const keepChatGptAddressVisible = () => {
      const address = $('chatgptRedirectUrl');
      if (address && address === document.activeElement) {
        address.scrollIntoView({block: 'center'});
      }
    };
    // Mobile keyboards can resize the layout viewport or just the visual viewport.
    ctx.on(window, 'resize', keepChatGptAddressVisible);
    if (window.visualViewport) ctx.on(window.visualViewport, 'resize', keepChatGptAddressVisible);
    $('chatgptSignOut')?.addEventListener('click', () => {
      if (isDisabledControl('chatgptSignOut')) return;
      const isActive = activeBrain().kind === 'byo' && activeBrain().provider === 'chatgpt';
      if (isActive && $('chatgptSignOutConfirm')) {
        setHidden('chatgptSignOutConfirm', false);
        $('chatgptSignOutCancelBtn')?.focus?.();
        return;
      }
      pressed('chatgptSignOut', () => [$('chatgptCardContinue')], () => signOutChatGpt());
    });
    $('chatgptSignOutCancelBtn')?.addEventListener('click', () => {
      setHidden('chatgptSignOutConfirm', true);
      $('chatgptSignOut')?.focus?.();
    });
    $('chatgptSignOutConfirmBtn')?.addEventListener('click', () => {
      pressed('chatgptSignOutConfirmBtn', () => [$('chatgptCardContinue')], () => signOutChatGpt(), {hideOnSuccess: 'chatgptSignOutConfirm'});
    });
    $('chatgptPanelStartOver')?.addEventListener('click', () => {
      if (isDisabledControl('chatgptPanelStartOver')) return;
      if ($('chatgptPanelUnlinkConfirm')) {
        setText('chatgptPanelUnlinkBody', chatgptUnlinkBody());
        setHidden('chatgptPanelUnlinkConfirm', false);
        $('chatgptPanelUnlinkCancelBtn')?.focus?.();
        return;
      }
      pressed('chatgptPanelStartOver', signingIn, () => startChatGptSignIn({ startOver: true }));
    });
    $('chatgptPanelUnlinkCancelBtn')?.addEventListener('click', () => {
      setHidden('chatgptPanelUnlinkConfirm', true);
      $('chatgptPanelStartOver')?.focus?.();
    });
    $('chatgptPanelUnlinkConfirmBtn')?.addEventListener('click', () => {
      pressed('chatgptPanelUnlinkConfirmBtn', signingIn, () => startChatGptSignIn({ startOver: true }), {hideOnSuccess: 'chatgptPanelUnlinkConfirm'});
    });
    $('chatgptPickOther')?.addEventListener('click', () => {
      state.byoMode = 'pick';
      renderByo();
    });
    $('chatgptUseModel')?.addEventListener('click', () => pressed('chatgptUseModel', null, saveChatGptModel));
    $('chatgptGlanceContinue')?.addEventListener('click', () => pressed('chatgptGlanceContinue', signingIn, () => {
      showView('byo-setup');
      return startChatGptSignIn({ startOver: false });
    }));
    $('chatgptGlanceStartOver')?.addEventListener('click', () => pressed('chatgptGlanceStartOver', signingIn, () => {
      showView('byo-setup');
      return startChatGptSignIn({ startOver: true });
    }));
    $('chatgptGlancePickOther')?.addEventListener('click', () => {
      showView('byo-setup');
      state.byoMode = 'pick';
      renderByo();
    });
    ctx.onReturn(readAfterReturn);
    $('confidentialEnable')?.addEventListener('click', () => {
      setHidden('confidentialOffReceipt', true);
      enableConfidential().catch((err) => showConfidentialError(err.message));
    });
    $('confidentialRecheck')?.addEventListener('click', () => pressed('confidentialRecheck', null, recheckConfidential).catch((err) => showConfidentialError(err.message)));
    $('confidentialDisable')?.addEventListener('click', () => {
      if (isDisabledControl('confidentialDisable')) return;
      const box = $('confidentialDisableConfirm');
      if (box) {
        const info = confidentialFallbackInfo();
        setText('confidentialDisableConfirmTitle', window.JournalI18n.render('journal.window.thinking.confidential.off.confirm.title'));
        setText('confidentialDisableConfirmBody', info.body);
        setButtonText('confidentialDisableConfirmBtn', info.confirmLabel);
        setButtonText('confidentialDisableCancelBtn', window.JournalI18n.render('journal.window.thinking.confidential.off.confirm.keep'));
        setHidden('confidentialDisableConfirm', false);
        $('confidentialDisableCancelBtn')?.focus?.();
        return;
      }
      pressed('confidentialDisable', () => [laneControl('confidential')], () => disableConfidential()).catch((err) => showConfidentialError(err.message));
    });
    $('confidentialDisableCancelBtn')?.addEventListener('click', () => {
      setHidden('confidentialDisableConfirm', true);
      $('confidentialDisable')?.focus?.();
    });
    $('confidentialDisableConfirmBtn')?.addEventListener('click', () => {
      pressed('confidentialDisableConfirmBtn', () => [laneControl('confidential')], disableConfidential, {hideOnSuccess: 'confidentialDisableConfirm'}).catch((err) => showConfidentialError(err.message));
    });
    $('confidentialAudioToggle')?.addEventListener('change', (event) => whileUnderway(() => setConfidentialAudio(event.target.checked)));
    $('localRefresh')?.addEventListener('click', () => {
      clearLocalSetupError();
      stopInstallPoll();
      stopRuntimePoll();
      stopConfidentialPoll();
      Promise.all([
        refreshProviders(),
        refreshLocalAvailability(),
        refreshInstallStatus({autoResume: true}),
        refreshLocalRuntime({autoResume: true}),
        refreshSchedule().catch(() => {}),
        refreshChatGpt(),
      ]).catch((err) => showLocalSetupFailure(err));
    });
    $('localBootstrap')?.addEventListener('click', () => startLocalBootstrap().catch((err) => showLocalSetupFailure(err)));
    $('localCancel')?.addEventListener('click', () => cancelLocalBootstrap().catch((err) => showLocalSetupFailure(err)));
    $('localRuntimeRetry')?.addEventListener('click', () => pressed('localRuntimeRetry', null, retryLocalRuntime).catch((err) => showLocalSetupFailure(err)));
    $('localActivate')?.addEventListener('click', () => pressed('localActivate', null, () => activateLane('local', 'localSetupMessage', showLocalSetupFailure)));
    $('localModelSelect')?.addEventListener('change', () => {
      clearLocalSetupError();
      stopInstallPoll();
      stopRuntimePoll();
      stopConfidentialPoll();
      state.install = null;
      renderAll();
      window.SolFocus.keepAfterPick($('localModelSelect'), ctx);
      Promise.all([
        refreshLocalAvailability(),
        refreshProviders(),
        refreshInstallStatus({autoResume: true}),
        refreshLocalRuntime({autoResume: true}),
      ]).catch((err) => showLocalSetupFailure(err));
    });
    $('localEndpointSave')?.addEventListener('click', () => pressed('localEndpointSave', () => [laneControl('byo')], saveLocalEndpoint).catch((err) => setMessage('localEndpointStatus', err.message, 'error')));
    const endpointFails = (err) => setMessage('localEndpointStatus', err.message, 'error');
    // The chooser's endpoint button is where the owner was once the form goes.
    const endpointIsActive = () => userEndpointConfigured()
      && (activeBrain().kind === 'byo' && activeBrain().provider === 'local' || activeBrain().kind === 'local');
    $('localEndpointClear')?.addEventListener('click', () => {
      if (isDisabledControl('localEndpointClear')) return;
      if (endpointIsActive() && $('localEndpointClearConfirm')) {
        setHidden('localEndpointClearConfirm', false);
        $('localEndpointClearCancelBtn')?.focus?.();
        return;
      }
      pressed('localEndpointClear', () => [$('byoModeEndpoint')], () => clearLocalEndpoint('localEndpointStatus', endpointFails, 'localEndpointClearConfirm')).catch(endpointFails);
    });
    $('localEndpointClearCancelBtn')?.addEventListener('click', () => {
      setHidden('localEndpointClearConfirm', true);
      $('localEndpointClear')?.focus?.();
    });
    $('localEndpointClearConfirmBtn')?.addEventListener('click', () => {
      pressed('localEndpointClearConfirmBtn', () => [$('byoModeEndpoint')], () => clearLocalEndpoint('localEndpointStatus', endpointFails, 'localEndpointClearConfirm'), {hideOnSuccess: 'localEndpointClearConfirm'}).catch(endpointFails);
    });
    $('localEndpointClearFromLocal')?.addEventListener('click', () => {
      if (isDisabledControl('localEndpointClearFromLocal')) return;
      if (endpointIsActive() && $('localEndpointClearLocalConfirm')) {
        setHidden('localEndpointClearLocalConfirm', false);
        $('localEndpointClearLocalCancelBtn')?.focus?.();
        return;
      }
      pressed('localEndpointClearFromLocal', null, () => clearLocalEndpoint('localSetupMessage', showLocalSetupFailure, 'localEndpointClearLocalConfirm')).catch(showLocalSetupFailure);
    });
    $('localEndpointClearLocalCancelBtn')?.addEventListener('click', () => {
      setHidden('localEndpointClearLocalConfirm', true);
      $('localEndpointClearFromLocal')?.focus?.();
    });
    $('localEndpointClearLocalConfirmBtn')?.addEventListener('click', () => {
      pressed('localEndpointClearLocalConfirmBtn', null, () => clearLocalEndpoint('localSetupMessage', showLocalSetupFailure, 'localEndpointClearLocalConfirm'), {hideOnSuccess: 'localEndpointClearLocalConfirm'}).catch(showLocalSetupFailure);
    });
    ctx.on(window, 'hashchange', () => routeThinkingHash('history'));
  }

  // A journal with no paired device has nothing to think about. Point at the
  // network page's devices section, where a device is added. A failed read
  // leaves the line as it is: it is an invitation, not a status.
  async function refreshDevicesInvite() {
    const invite = $('thinkingDevicesInvite');
    if (!invite) return;
    let none = false;
    try {
      const payload = await ctx.read('/app/network/api/clients', {noAuthRedirect: true});
      none = Array.isArray(payload?.clients) && payload.clients.length === 0;
    } catch (err) {
      if (window.readOutcome(err) === 'transient') readMissed = true;
      return;
    }
    const text = copy.devices_invite?.text;
    const link = copy.devices_invite?.link;
    writeHidden(invite, !(none && text && link));
    if (invite.hidden) return;
    setText('thinkingDevicesInviteText', text);
    setText('thinkingDevicesInviteLink', `${link} →`);
  }

  // The reads after the first paint are independent, except that the providers
  // read names the selected local model, so it follows the model list. Each one
  // draws its own part when it answers; the first failure is reported once all
  // have settled.
  async function loadAfterFirstPaint() {
    const loads = [refreshKeys(), refreshChatGpt(), refreshSchedule().catch(() => {})];
    if (bundledLocalUnavailable()) {
      loads.push(refreshProviders());
    } else {
      loads.push(refreshLocalModels().then(() => Promise.all([
        refreshInstallStatus({autoResume: true}),
        refreshLocalRuntime({autoResume: viewFromHash() === 'local-setup'}),
        refreshLocalAvailability(),
        refreshProviders(),
      ])));
    }
    const failed = (await Promise.allSettled(loads)).find((result) => result.status === 'rejected');
    if (failed) throw failed.reason;
  }

  // Thoughts per hour: its own section and a line on the setup glance. The
  // journal does the counting (`/app/thinking/api/pace`); this only draws it.
  function attachPace({onSetup, onPace}) {
    const RANGES = ['day', 'week', 'month'];
    const SVG = 'http://www.w3.org/2000/svg';
    const paceState = {data: null, range: RANGES.includes(kept?.range) ? kept.range : 'day', selected: -1, loading: null, failed: false};
    const $ = (id) => markup().querySelector(`#${id}`); // this view's markup only

    const number = (value) => Math.round(value).toLocaleString(window.JournalI18n?.formatLocale);
    const percent = (part, whole) => {
      if (!whole) return '0%';
      const value = (part / whole) * 100;
      if (value > 0 && value < 1) return window.JournalI18n.render('journal.window.thinking.window.state.text.under');
      return `${Math.round(value)}%`;
    };
    const dayLabel = (day) => window.JournalI18n.dateInSentence(window.JournalFormat.day(day));
    const hourLabel = (start) => {
      const at = new Date(start * 1000);
      const text = window.JournalClock
        ? window.JournalClock.formatInstant(at, {hour: 'numeric'})
        : at.toLocaleString(window.JournalI18n?.formatLocale, {hour: 'numeric'});
      return window.JournalI18n.dateInSentence(text).replace(/ /g, ' ');
    };
    const whenLabel = (bar) => (bar.start === undefined
      ? dayLabel(bar.day)
      : `${dayLabel(bar.day)}, ${hourLabel(bar.start)}`);

    function view() {
      return paceState.data?.views?.find((candidate) => candidate.key === paceState.range) || null;
    }

    function bars(current) {
      if (!current) return [];
      return current.hour_bars?.length ? current.hour_bars : (current.day_bars || []);
    }

    function setText(id, text) {
      const element = $(id);
      if (element) element.textContent = text;
    }

    function show(id, visible) {
      const element = $(id);
      if (element) element.hidden = !visible;
    }

    async function load() {
      if (paceState.loading) return paceState.loading;
      paceState.loading = (async () => {
        if (!paceState.data) {
          paceState.failed = false;
          render();
        }
        try {
          const data = await ctx.read(PACE_URL);
          // Anything but the journal's answer is a failed read, never a drawing.
          if (!Array.isArray(data?.views) || data.views.length !== RANGES.length) throw new Error('pace answer');
          paceState.data = data;
          paceState.failed = false;
        } catch (_err) {
          if (ctx.disposed) return;
          paceState.failed = !paceState.data;
        } finally {
          paceState.loading = null;
        }
        if (!ctx.disposed) {
          render();
          renderGlance();
        }
      })();
      return paceState.loading;
    }

    function renderGlance() {
      const trail = $('thinkingPaceTrail');
      const median = paceState.data?.views?.[0]?.median;
      if (!trail) return;
      trail.hidden = median === null || median === undefined;
      if (!trail.hidden) {
        trail.textContent = window.JournalI18n.render('journal.window.thinking.pace.glance.typical.thoughts', [...countArgs('thoughts', Math.round(median), number(median))]);
      }
    }

    function renderTiles(current) {
      const thinking = current.thinking_hours;
      setText('paceMedian', current.median === null ? '—' : number(current.median));
      setText('paceMedianSub', thinking
        ? window.JournalI18n.render('journal.window.thinking.pace.thinking.hours', [...countArgs('hours', Math.round(current.hours), number(current.hours)), ...countArgs('finished', Math.round(thinking), number(thinking))])
        : window.JournalI18n.render('journal.window.thinking.pace.none.finished.hours', [...countArgs('hours', Math.round(current.hours), number(current.hours))]));
      const busiest = current.busiest;
      setText('paceBusiest', busiest ? number(busiest.thoughts) : '—');
      setText('paceBusiestSub', busiest ? whenLabel(busiest) : window.JournalI18n.render('journal.window.thinking.status.text.no.busy.hour.yet'));
      setText('paceOlder', current.thoughts ? percent(current.older, current.thoughts) : '—');
      setText('paceOlderSub', window.JournalI18n.render('journal.window.thinking.status.text.of.the.thinking.was.about.older'));
      setText('paceUnfinished', number(current.unfinished));
      const ran = current.thoughts + current.unfinished;
      setText('paceUnfinishedSub', ran ? window.JournalI18n.render('journal.window.thinking.pace.unfinished.share', [['share', String(percent(current.unfinished, ran))]]) : '');
    }

    function chartTitle(current) {
      if (current.key === 'month') return window.JournalI18n.render('journal.window.thinking.window.explanation.each.day.of.the.last.by');
      if (current.key === 'week') return window.JournalI18n.render('journal.window.thinking.window.explanation.each.hour.of.the.last.days');
      return window.JournalI18n.render('journal.window.thinking.window.explanation.each.hour.of.the.last');
    }

    function readout(bar) {
      if (!bar) return window.JournalI18n.render('journal.window.thinking.window.explanation.point.at.a.bar.or.select');
      const total = bar.recent + bar.older;
      if (bar.start === undefined) {
        if (!bar.thinking_hours) return window.JournalI18n.render('journal.window.thinking.pace.period.none.finished', [['period', String(whenLabel(bar))]]);
        return window.JournalI18n.render('journal.window.thinking.pace.day.summary', [...countArgs('day', Math.round(total), number(total)), ['period', String(whenLabel(bar))], ...countArgs('thoughts', Math.round(bar.thoughts), number(bar.thoughts)), ...countArgs('hours', Math.round(bar.thinking_hours), number(bar.thinking_hours)), ['older_share', String(percent(bar.older_thoughts, bar.thoughts))]]);
      }
      if (!total) return window.JournalI18n.render('journal.window.thinking.pace.period.none.finished', [['period', String(whenLabel(bar))]]);
      return window.JournalI18n.render('journal.window.thinking.pace.hour.summary', [...countArgs('thoughts', Math.round(total), number(total)), ['period', String(whenLabel(bar))], ...countArgs('older', Math.round(bar.older), number(bar.older))]);
    }

    // The axis top: four round steps that clear the tallest bar.
    function niceMax(value) {
      const raw = value / 4;
      if (raw <= 1) return 4;
      const power = 10 ** Math.floor(Math.log10(raw));
      const step = [1, 2, 2.5, 5, 10].map((factor) => factor * power)
        .find((candidate) => candidate >= raw && Number.isInteger(candidate)) || 10 * power;
      return step * 4;
    }

    function element(name, attributes = {}, parent = null) {
      const node = document.createElementNS(SVG, name);
      for (const [key, value] of Object.entries(attributes)) node.setAttribute(key, String(value));
      if (parent) parent.appendChild(node);
      return node;
    }

    function drawChart(current) {
      const holder = $('paceChart');
      if (!holder) return;
      holder.replaceChildren();
      const list = bars(current);
      const width = Math.max(280, holder.clientWidth || 640);
      const height = width < 520 ? 200 : 240;
      const left = 40;
      const narrow = width < 520;
      const right = narrow ? 24 : 92;
      const top = 12;
      const bottom = 28;
      const plotWidth = width - left - right;
      const plotHeight = height - top - bottom;
      const totals = list.map((bar) => bar.recent + bar.older);
      const max = niceMax(Math.max(current.median || 0, ...totals, 1));
      const y = (value) => top + plotHeight - (value / max) * plotHeight;
      const slot = plotWidth / Math.max(list.length, 1);
      const gap = slot >= 6 ? 2 : 0;
      const barWidth = Math.max(1, slot - gap);
      const svg = element('svg', {width, height, viewBox: `0 0 ${width} ${height}`, 'aria-hidden': 'true'}, holder);
      for (let tick = 0; tick <= 4; tick += 1) {
        const value = (max / 4) * tick;
        element('line', {class: 'pace-grid', x1: left, x2: left + plotWidth, y1: y(value), y2: y(value)}, svg);
        const label = element('text', {class: 'pace-axis', x: left - 6, y: y(value) + 4, 'text-anchor': 'end'}, svg);
        label.textContent = number(value);
      }
      list.forEach((bar, index) => {
        const x = left + index * slot + gap / 2;
        const group = element('g', {class: index === paceState.selected ? 'pace-bar selected' : 'pace-bar'}, svg);
        // Recent days sit on the baseline; older days stack above, past a gap.
        const recentTop = y(bar.recent);
        if (bar.recent > 0) {
          element('rect', {class: 'pace-recent', x, y: recentTop, width: barWidth, height: Math.max(1, y(0) - recentTop)}, group);
        }
        if (bar.older > 0) {
          const base = bar.recent > 0 ? recentTop - (gap ? 2 : 0) : y(0);
          const olderTop = Math.min(base - 1, y(bar.recent + bar.older));
          element('rect', {class: 'pace-older', x, y: olderTop, width: barWidth, height: base - olderTop}, group);
        }
      });
      if (current.median !== null && current.median !== undefined) {
        // The line sits on the number the tiles show.
        const typical = Math.round(current.median);
        element('line', {class: 'pace-median', x1: left, x2: left + plotWidth, y1: y(typical), y2: y(typical)}, svg);
        if (right > 30) {
          const label = element('text', {class: 'pace-axis pace-median-label', x: left + plotWidth + 6, y: y(typical) + 4}, svg);
          label.textContent = window.JournalI18n.render('journal.window.thinking.pace.typical.level', [['level', String(number(typical))]]);
        }
      }
      if (paceState.selected >= 0 && list[paceState.selected]) {
        const x = left + paceState.selected * slot + slot / 2;
        element('line', {class: 'pace-cursor', x1: x, x2: x, y1: top, y2: top + plotHeight}, svg);
      }
      // A handful of time labels along the bottom.
      const labels = current.key === 'month' ? (narrow ? 3 : 5) : (narrow ? 4 : 6);
      const every = Math.max(1, Math.round(list.length / labels));
      let midnights = 0;
      list.forEach((bar, index) => {
        const start = bar.start;
        // A week marks its midnights: every one when wide, every other when narrow.
        const marks = current.key === 'week'
          ? bar.hour === 0 && (!narrow || (midnights++ % 2 === 1))
          : index % every === every - 1;
        if (!marks) return;
        const text = element('text', {class: 'pace-axis', x: left + index * slot + slot / 2, y: height - 8, 'text-anchor': 'middle'}, svg);
        text.textContent = current.key === 'day' && start !== undefined ? hourLabel(start) : dayLabel(bar.day);
      });
      holder.dataset.left = String(left);
      holder.dataset.slot = String(slot);
    }

    function renderTable(current) {
      const body = $('paceTableBody');
      if (!body) return;
      const byDay = current.key === 'month';
      setText('paceTableWhen', window.JournalI18n.render(byDay
        ? 'journal.window.stats.chart.inspection.label'
        : 'journal.window.thinking.column.heading.hour'));
      setText('paceTableUnit', window.JournalI18n.render(byDay
        ? 'journal.window.thinking.status.text.typical.hour'
        : 'journal.window.thinking.column.heading.thoughts'));
      setText('paceTableRecent', byDay ? window.JournalI18n.render('journal.window.thinking.status.text.thoughts.that.day') : window.JournalI18n.render('journal.window.thinking.status.text.recent.days'));
      setText('paceTableOlder', byDay ? window.JournalI18n.render('journal.window.thinking.status.text.about.older.days') : window.JournalI18n.render('journal.window.thinking.status.text.older.days'));
      const rows = bars(current).slice().reverse().map((bar) => {
        const row = document.createElement('tr');
        // A day's row gives its typical hour, then the day's own totals.
        const cells = bar.start === undefined
          ? [whenLabel(bar), number(bar.recent + bar.older), number(bar.thoughts), number(bar.older_thoughts)]
          : [whenLabel(bar), number(bar.recent + bar.older), number(bar.recent), number(bar.older)];
        cells.forEach((text, index) => {
          const cell = document.createElement(index === 0 ? 'th' : 'td');
          if (index === 0) cell.scope = 'row';
          cell.textContent = text;
          row.appendChild(cell);
        });
        return row;
      });
      body.replaceChildren(...rows);
    }

    function render() {
      const current = view();
      const empty = Boolean(paceState.data) && paceState.data.views.every((candidate) => candidate.thoughts === 0);
      show('paceLoading', !paceState.data && !paceState.failed);
      show('paceFailed', paceState.failed);
      show('paceEmpty', empty);
      show('paceBody', Boolean(current) && !empty);
      RANGES.forEach((range) => {
        const button = $(`paceRange-${range}`);
        if (button) button.setAttribute('aria-pressed', String(range === paceState.range));
      });
      if (empty) {
        const now = paceState.data.this_hour;
        setText('paceEmptyText', now
          ? window.JournalI18n.render('journal.window.thinking.pace.first.hour.thoughts', [...countArgs('thoughts', Math.round(now), number(now))])
          : window.JournalI18n.render('journal.window.thinking.status.text.your.journal.hasn.t.finished.any'));
        show('paceEmptySetup', !now);
      }
      if (!current || empty) return;
      renderTiles(current);
      setText('paceChartTitle', chartTitle(current));
      const list = bars(current);
      if (paceState.selected >= list.length) paceState.selected = -1;
      setText('paceReadout', readout(list[paceState.selected]));
      const through = hourLabel(paceState.data.through);
      setText('paceThrough', paceState.data.this_hour
        ? window.JournalI18n.render('journal.window.thinking.pace.counted.through.with.thoughts', [...countArgs('thoughts', Math.round(paceState.data.this_hour), number(paceState.data.this_hour)), ['through_time', String(through)]])
        : window.JournalI18n.render('journal.window.thinking.pace.counted.through', [['through_time', String(through)]]));
      drawChart(current);
      renderTable(current);
    }

    function select(index) {
      const list = bars(view());
      paceState.selected = Math.max(-1, Math.min(index, list.length - 1));
      setText('paceReadout', readout(list[paceState.selected]));
      drawChart(view());
    }

    function pointerIndex(event) {
      const holder = $('paceChart');
      const rect = holder.getBoundingClientRect();
      const left = Number(holder.dataset.left || 0);
      const slot = Number(holder.dataset.slot || 1);
      const index = Math.floor((event.clientX - rect.left - left) / slot);
      return index >= 0 && index < bars(view()).length ? index : -1;
    }

    function bind() {
      RANGES.forEach((range) => {
        $(`paceRange-${range}`)?.addEventListener('click', () => {
          paceState.range = range;
          paceState.selected = -1;
          render();
        });
      });
      const holder = $('paceChart');
      holder?.addEventListener('pointermove', (event) => {
        const index = pointerIndex(event);
        if (index !== paceState.selected) select(index);
      });
      // A tap reads a bar and keeps it: touch has no hover to follow.
      holder?.addEventListener('pointerdown', (event) => {
        if (event.pointerType !== 'mouse') select(pointerIndex(event));
      });
      holder?.addEventListener('pointerleave', (event) => {
        if (event.pointerType === 'mouse' && document.activeElement !== holder) select(-1);
      });
      holder?.addEventListener('blur', () => select(-1));
      holder?.addEventListener('keydown', (event) => {
        const list = bars(view());
        if (!list.length) return;
        let next = paceState.selected;
        if (event.key === 'ArrowLeft') next = paceState.selected <= 0 ? 0 : paceState.selected - 1;
        else if (event.key === 'ArrowRight') next = paceState.selected < 0 ? list.length - 1 : Math.min(list.length - 1, paceState.selected + 1);
        else if (event.key === 'Home') next = 0;
        else if (event.key === 'End') next = list.length - 1;
        else return;
        event.preventDefault();
        select(next);
      });
      $('paceRetry')?.addEventListener('click', () => load());
      $('paceEmptySetup')?.addEventListener('click', () => onSetup());
      $('thinkingPaceTrail')?.addEventListener('click', () => onPace());
      ctx.on(window, 'resize', () => {
        if (!$('thinkingPacePanel')?.hidden && view()) drawChart(view());
      });
      ctx.onReturn(() => { load(); });
    }

    bind();
    return {
      // The panel was opened: draw what is known, then read again.
      show() {
        render();
        return load();
      },
      // The setup glance's line.
      glance: load,
      range: () => paceState.range,
    };
  }

  async function init() {
    const loaded = await loadInitialState();
    if (!loaded) return;
    bind();
    bindThinkingSectionTabs();
    bindThinkingRuns();
    pace = attachPace({
      onSetup: () => navigateThinkingSection('setup', 'pointer'),
      onPace: () => navigateThinkingSection('pace', 'pointer'),
    });
    setSelectedByoProvider(defaultByoProvider());

    await resumeChatGptAttempt();

    renderAll();
    routeThinkingHash('reload');
    reportThinkingReady('content');
    refreshDevicesInvite();
    if (window.location.hash !== PACE_HASH) pace?.glance().catch(() => {});
    await loadTheRest();
  }

  async function followFirstLoad() {
    if (state.chatgpt.status?.signed_in) {
      loadChatGptModels().catch(() => {});
    }
    // A turn-on started before this page loaded is still followed here, so
    // the lane shows how it ends without another reload.
    const confidentialOperation = state.providers.active_lane?.confidential_operation;
    if (confidentialOperation && !confidentialOperationIsTerminal(confidentialOperation)) {
      startConfidentialPoll();
    }
    if (viewFromHash() === 'main') await followLocalConfirmation();
  }

  // Reads what the page shows once more, each address once: what has been asked
  // for since the page came back is left out. Whatever gets no answer stays as
  // it is drawn, until the next return.
  async function readAgain() {
    const unfinished = readMissed;
    readMissed = false;
    const due = (address, read) => (asked.has(address) ? null : read());
    if (unfinished && !bundledLocalUnavailable()) await refreshLocalModels().catch(() => {});
    const providers = () => due('api/providers', refreshProviders);
    const {screen, attempt, pollInFlight, pollTimer, pollToken} = state.chatgpt;
    const signingIn = screen === 'pending' && attempt?.id && viewFromHash() === 'byo-setup';
    const reads = [
      due('api/keys', refreshKeys),
      due('api/schedule', () => refreshSchedule().catch(() => {})),
      signingIn && pollInFlight == null && !pollTimer
        ? Promise.all([
          asked.has(`api/chatgpt/sign-in/${encodeURIComponent(attempt.id)}`)
            ? pollChatGptAgain(attempt.id, pollToken) : pollChatGptAttempt(attempt.id, pollToken),
          providers(),
        ])
        : asked.has('api/chatgpt/status') ? providers() : refreshChatGpt({providers}),
      ...(bundledLocalUnavailable() ? [] : [
        due('api/local/bootstrap/status', () => refreshInstallStatus({autoResume: true})),
        due('api/local/runtime', () => refreshLocalRuntime({autoResume: viewFromHash() === 'local-setup'})),
        due('api/local/availability', refreshLocalAvailability),
      ]),
    ];
    if (unfinished || !$('thinkingDevicesInvite')?.hidden) reads.push(refreshDevicesInvite());
    // The owner may be back from renewing.
    if (activeBrain().kind === 'confidential') readAccess();
    const route = parseThinkingHash();
    if (route && !state.runsInFlight.day) loadThinkingRuns(currentThinkingRunsRoute(route), true, true);
    // A run that has ended doesn't change.
    if (route?.useId && !state.runsInFlight.run && !readThinkingCache('run', thinkingCacheKey('run', {useId: route.useId}))) loadThinkingRun(route);
    const failed = (await Promise.allSettled(reads)).find(({reason}) => reason && !reason.missed);
    if (unfinished) await followFirstLoad();
    if (failed) setMessage('thinkingActiveDetail', failed.reason.message, 'error');
  }

  async function loadTheRest() {
    try {
      await loadAfterFirstPaint();
      await followFirstLoad();
    } catch (err) {
      setMessage('thinkingActiveDetail', err.message, 'error');
    }
  }

  init();
  }
})());
